//! Fresh load (speed lane SP8, `docs/design/fresh-load.md`): the game in its
//! own process.
//!
//! Loading a save while a career is open freed the old world piece by piece,
//! and on a full Mac that walk read 4.8 GB back from swap only to throw it
//! away. A process that ends is different: the system drops all its memory at
//! once without reading it. So the game runs in a process of its own, the
//! app's own program started again with `--game`, and a fresh one replaces it
//! whenever a world is replaced.
//!
//! - `serve_stdio` is the game process: it reads commands, runs `Game::call`
//!   and writes the answers. It never opens a window.
//! - `Host` is the app's side (and the browser build's, `AFM_FRESH_LOAD=1`):
//!   it starts the process, sends a command, reads the answer and starts a
//!   fresh process before a command that replaces the world.
//!
//! The wire: each message is a kind byte, a 4-byte length (little endian) and
//! the body. A command is JSON `{ "cmd", "args" }`, an answer is the JSON text
//! `Game::call` returned, an error is its plain words. Commands start with
//! `host_` for the ones only the host sends (`INTERNAL`); the page can't.
//!
//! The game moves its standard output onto standard error at start and keeps
//! the original for answers, so a stray print can never break one. A panic
//! writes `logs/crash.log` and ends the process; the host answers that call
//! with `STOPPED` and starts a fresh empty game. A closed pipe (the app
//! quit or crashed) ends the game at once, even in the middle of a command.
//!
//! Macs and Linux only (pipes, `dup`); the game itself builds anywhere.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, BufReader, Read, Write};
use std::os::fd::FromRawFd;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};

use crate::{Game, jobs};

/// What a call answers when the game process stopped on an error. The page
/// goes to the start page on it (`app/ui/app.js`, `gameStopped`).
pub const STOPPED: &str = "The game stopped on an error. Your last save and your autosave are on the Load page.";
/// What every call answers when AFM was updated while it ran and the game
/// had to be started again: the new file on disk is not this app's game.
pub const UPDATED: &str = "The game stopped on an error, and AFM has been updated since it started. Restart AFM to go on. Your last save and your autosave are on the Load page.";
/// How long an old game has to leave before it is ended by force.
const LEAVE: Duration = Duration::from_secs(10);

const CMD: u8 = 1;
const OK: u8 = 2;
const ERR: u8 = 3;

/// The commands only the host sends (the page's `call` refuses them).
const INTERNAL: &str = "host_";

/// Commands that replace the world in the game.
pub fn replaces_world(cmd: &str) -> bool {
    matches!(cmd, "open_world" | "load" | "play_on" | "build_world")
}

fn write_frame(w: &mut impl Write, kind: u8, body: &[u8]) -> io::Result<()> {
    let mut head = [0u8; 5];
    head[0] = kind;
    head[1..].copy_from_slice(&(body.len() as u32).to_le_bytes());
    w.write_all(&head)?;
    w.write_all(body)?;
    w.flush()
}

/// The next message; `None` when the other side closed the pipe between two.
fn read_frame(r: &mut impl Read) -> io::Result<Option<(u8, Vec<u8>)>> {
    let mut head = [0u8; 5];
    match r.read_exact(&mut head) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let len = u32::from_le_bytes([head[1], head[2], head[3], head[4]]) as usize;
    let mut body = vec![0u8; len];
    r.read_exact(&mut body)?;
    Ok(Some((head[0], body)))
}

mod sys {
    unsafe extern "C" {
        pub fn dup(fd: i32) -> i32;
        pub fn dup2(from: i32, to: i32) -> i32;
        pub fn close(fd: i32) -> i32;
    }
}

/// The descriptor answers go out on (`-1` until the game process starts).
/// The autosave's forked copy closes it (`autosave::child`): a copy that
/// outlived the game would hold the pipe open and the host would never see
/// the game's end.
static ANSWER_FD: AtomicI32 = AtomicI32::new(-1);

/// Called by the autosave's forked copy: gives up the answer pipe.
pub fn close_answer_in_copy() {
    let fd = ANSWER_FD.swap(-1, Ordering::SeqCst);
    if fd >= 0 {
        // SAFETY: closes this copy's own descriptor.
        unsafe { sys::close(fd) };
    }
}

// ---------------------------------------------------------------------------
// The game process
// ---------------------------------------------------------------------------

/// The game process: serves commands on standard input and standard output
/// until the pipe closes, then ends the process. `setup` runs on the new
/// game before the first command (the browser build's live talks fake).
pub fn serve_stdio(home: PathBuf, setup: impl FnOnce(&mut Game)) -> ! {
    // SAFETY: the answers keep a copy of descriptor 1 and descriptor 1 itself
    // now points at standard error, so a print can't land in an answer.
    let out = unsafe {
        let fd = sys::dup(1);
        assert!(fd >= 0, "could not keep the answer pipe");
        sys::dup2(2, 1);
        ANSWER_FD.store(fd, Ordering::SeqCst);
        File::from_raw_fd(fd)
    };
    let mut game = Game::new(home.clone());
    setup(&mut game);
    write_crash_log_on_panic(home);
    let code = serve(&mut game, io::stdin(), out);
    std::process::exit(code)
}

/// A panic's words, its place and a backtrace go to `logs/crash.log`.
fn write_crash_log_on_panic(home: PathBuf) {
    let before = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let dir = home.join("logs");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("crash.log");
        // Kept small, as the slow-calls log is.
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > 256 * 1024) {
            let _ = std::fs::rename(&path, dir.join("crash.old.log"));
        }
        let at = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(f, "{at} panic: {info}\n{}\n", std::backtrace::Backtrace::force_capture());
        }
        before(info);
    }));
}

/// Reads commands until the pipe closes (the app quit or crashed: the
/// process ends at once, even in the middle of a command) and answers them
/// one at a time. Returns the exit code when a command panicked.
fn serve(game: &mut Game, input: io::Stdin, mut out: File) -> i32 {
    let (tx, rx) = mpsc::channel::<(String, Value)>();
    std::thread::spawn(move || {
        let mut input = input.lock();
        loop {
            match read_frame(&mut input) {
                Ok(Some((CMD, body))) => {
                    let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                    let cmd = v["cmd"].as_str().unwrap_or("").to_string();
                    if tx.send((cmd, v["args"].clone())).is_err() {
                        return;
                    }
                }
                Ok(Some(_)) => {}
                // The host is gone: nothing is freed piece by piece.
                _ => std::process::exit(0),
            }
        }
    });
    for (cmd, args) in rx {
        let r = panic::catch_unwind(AssertUnwindSafe(|| dispatch(game, &cmd, &args)));
        let sent = match r {
            Ok(Ok(v)) => write_frame(&mut out, OK, v.to_string().as_bytes()),
            Ok(Err(e)) => write_frame(&mut out, ERR, e.as_bytes()),
            Err(_) => return 101,
        };
        if sent.is_err() {
            return 0;
        }
    }
    0
}

/// One command: the host's own (`host_*`) or the game's.
fn dispatch(g: &mut Game, cmd: &str, args: &Value) -> Result<Value, String> {
    if !cmd.starts_with(INTERNAL) {
        return g.call(cmd, args);
    }
    match cmd {
        // The live talks key, handed over at start and again to a fresh game.
        "host_key" => {
            let key = args["key"].as_str().unwrap_or("");
            g.ai.set_key(key)?;
            if args["kept"].as_str() == Some("keychain") {
                g.ai.set_kept("keychain");
            }
            Ok(Value::Null)
        }
        // After the app followed the Keychain (`ai_key_set`, `ai_key_clear`).
        "host_key_status" => Ok(key_status(g, args)),
        // Would a fresh process help before this command? This one, and the
        // career in it, stays when the file to open won't read: the command
        // then runs here and says so.
        "host_fresh" => {
            let cmd = args["cmd"].as_str().unwrap_or("");
            if crate::career_save::needs_it_whole(cmd) {
                crate::career_save::finish(g)?;
            }
            Ok(json!(wants_fresh(g, cmd, &args["args"]) && g.keep_unless_readable(cmd, &args["args"]).is_ok()))
        }
        // The host replaces this game: a save by hand still being written is
        // waited for and an autosave is ended, then the process goes,
        // freeing nothing piece by piece.
        "host_quit" => {
            let _ = crate::career_save::finish(g);
            g.autosave.reset();
            std::process::exit(0)
        }
        // For the tests of this module only.
        "host_sleep" if std::env::var("AFM_HOST_TEST").is_ok() => {
            std::thread::sleep(Duration::from_millis(args["ms"].as_u64().unwrap_or(0)));
            Ok(Value::Null)
        }
        "host_panic" if std::env::var("AFM_HOST_TEST").is_ok() => panic!("a test panic"),
        _ => Err(format!("Unknown command {cmd}.")),
    }
}

/// A fresh process helps when the command replaces the world and there is a
/// world to throw away: the game holds one, or a played-on one is kept for
/// another file. It does not when the open uses the kept world, or while a
/// world is being built or downloaded beside the game (a fresh process would
/// kill the job): then the command runs in place, as it always has.
pub fn wants_fresh(g: &Game, cmd: &str, args: &Value) -> bool {
    if !replaces_world(cmd) || jobs::running(&g.job) {
        return false;
    }
    let kept = jobs::handoff_path();
    if let (Some(k), Some(p)) = (&kept, args["path"].as_str())
        && matches!(cmd, "open_world" | "load")
        && k == Path::new(p)
    {
        return false;
    }
    g.world.is_some() || kept.is_some()
}

/// The status after the app saved or cleared the key in the Keychain: the
/// game's own, with where the key is kept and, if the Keychain would not take
/// it, its note. A new key reads as kept in the Keychain only when it was
/// saved there and is still the key the game holds.
fn key_status(g: &mut Game, args: &Value) -> Value {
    let key = args["key"].as_str().unwrap_or("").trim();
    if args["cmd"] == "ai_key_set"
        && args["saved"] == true
        && g.ai.key_tail().as_deref() == key.get(key.len().saturating_sub(4)..)
    {
        g.ai.set_kept("keychain");
    }
    let mut status = g.ai.status();
    if let Some(note) = args["note"].as_str() {
        status["keychain_note"] = json!(note);
    }
    status
}

// ---------------------------------------------------------------------------
// The host
// ---------------------------------------------------------------------------

/// One running game process and its two pipes.
struct Run {
    child: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
}

impl Run {
    /// One command and its answer. An I/O error means the process is gone.
    fn exchange(&mut self, cmd: &str, args: &Value) -> io::Result<Result<String, String>> {
        write_frame(&mut self.to, CMD, json!({ "cmd": cmd, "args": args }).to_string().as_bytes())?;
        match read_frame(&mut self.from)? {
            Some((OK, b)) => Ok(Ok(String::from_utf8_lossy(&b).into_owned())),
            Some((ERR, b)) => Ok(Err(String::from_utf8_lossy(&b).into_owned())),
            _ => Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the game's pipe closed")),
        }
    }

    /// Ends the process by force and waits for it.
    fn kill(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Asks the game to leave and waits until it has (up to `LEAVE`, then by
    /// force): the next game opens files the old one wrote in.
    fn leave(mut self) {
        let _ = write_frame(&mut self.to, CMD, json!({ "cmd": "host_quit", "args": {} }).to_string().as_bytes());
        let t = std::time::Instant::now();
        while t.elapsed() < LEAVE {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        self.kill();
    }
}

/// The app's side of the game process.
pub struct Host {
    exe: PathBuf,
    args: Vec<OsString>,
    home: PathBuf,
    /// The program file as it was when this app started: a changed file is
    /// another build (an update installed over this one).
    stamp: Option<(u64, SystemTime)>,
    /// The live talks key and whether the Keychain holds it: kept here so a
    /// fresh game gets it too.
    key: Option<(String, bool)>,
    run: Option<Run>,
    /// Why no game could be started, once one couldn't.
    down: Option<String>,
}

fn stamp_of(exe: &Path) -> Option<(u64, SystemTime)> {
    let m = std::fs::metadata(exe).ok()?;
    Some((m.len(), m.modified().ok()?))
}

impl Host {
    /// A host for the game started as `exe args...`; nothing runs yet.
    pub fn new(exe: PathBuf, args: Vec<OsString>, home: PathBuf) -> Host {
        let stamp = stamp_of(&exe);
        Host { exe, args, home, stamp, key: None, run: None, down: None }
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    /// The game process number (tests).
    pub fn pid(&self) -> Option<u32> {
        self.run.as_ref().map(|r| r.child.id())
    }

    /// Remembers the live talks key for every game this host starts. Call
    /// before `start` for the Keychain's key.
    pub fn set_key(&mut self, key: &str, in_keychain: bool) {
        self.key = Some((key.trim().to_string(), in_keychain));
    }

    /// Starts the first game.
    pub fn start(&mut self) -> Result<(), String> {
        self.run = Some(self.spawn()?);
        self.down = None;
        Ok(())
    }

    /// Starts a game and checks that it is this app's: it answers, holds no
    /// world and the program file is the one this app started from.
    fn spawn(&self) -> Result<Run, String> {
        if stamp_of(&self.exe) != self.stamp {
            return Err(UPDATED.into());
        }
        let mut child = Command::new(&self.exe)
            .args(&self.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("The game could not be started: {e}"))?;
        let (Some(to), Some(from)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            return Err("The game could not be started: no pipes.".into());
        };
        let mut run = Run { child, to, from: BufReader::new(from) };
        let started = (|| {
            if let Some((key, kept)) = &self.key {
                let kept = if *kept { "keychain" } else { "memory" };
                // A key the game won't take is not a reason to stay down: the
                // settings card shows the status as it stands.
                run.exchange("host_key", &json!({ "key": key, "kept": kept })).map_err(|e| e.to_string())?.ok();
            }
            let hello = run.exchange("hello", &json!({})).map_err(|e| e.to_string())??;
            let hello: Value = serde_json::from_str(&hello).map_err(|e| e.to_string())?;
            if hello["game"] != "AFM" || hello["loaded"] != false {
                return Err("It did not answer as a new game.".to_string());
            }
            Ok(())
        })();
        match started {
            Ok(()) => Ok(run),
            Err(e) => {
                run.kill();
                Err(format!("The game could not be started: {e}"))
            }
        }
    }

    /// One command to the game, answered as the JSON text `Game::call`
    /// returned (the page gets it as it came). A command that replaces the
    /// world first moves to a fresh game when that helps.
    pub fn call(&mut self, cmd: &str, args: &Value) -> Result<String, String> {
        if cmd.starts_with(INTERNAL) {
            return Err(format!("Unknown command {cmd}."));
        }
        if self.run.is_none() {
            self.start().inspect_err(|e| self.down = Some(e.clone()))?;
        }
        if replaces_world(cmd) {
            self.fresh_for(cmd, args);
        }
        self.send(cmd, args)
    }

    /// One command, the host's own included (the tests' door; the page's
    /// `call` refuses a `host_` command).
    #[doc(hidden)]
    pub fn raw(&mut self, cmd: &str, args: &Value) -> Result<String, String> {
        self.send(cmd, args)
    }

    /// The status after the app followed the Keychain for `ai_key_set` or
    /// `ai_key_clear`; remembers the key for a fresh game.
    pub fn key_status(&mut self, cmd: &str, args: &Value, saved: Result<(), String>) -> Result<String, String> {
        let key = args["key"].as_str().unwrap_or("").trim().to_string();
        if cmd == "ai_key_set" {
            self.key = Some((key.clone(), saved.is_ok()));
        } else {
            self.key = None;
        }
        let note = saved.as_ref().err().cloned();
        self.send("host_key_status", &json!({ "cmd": cmd, "key": key, "saved": saved.is_ok(), "note": note }))
    }

    fn send(&mut self, cmd: &str, args: &Value) -> Result<String, String> {
        let Some(run) = self.run.as_mut() else {
            return Err(self.down.clone().unwrap_or_else(|| STOPPED.into()));
        };
        match run.exchange(cmd, args) {
            Ok(r) => r,
            Err(_) => Err(self.crashed()),
        }
    }

    /// The game's process ended on its own: a fresh empty one takes its
    /// place, and the call that was running answers with the note.
    fn crashed(&mut self) -> String {
        if let Some(run) = self.run.take() {
            run.kill();
        }
        match self.spawn() {
            Ok(run) => {
                self.run = Some(run);
                self.down = None;
                STOPPED.into()
            }
            Err(e) => {
                self.down = Some(if e == UPDATED { e.clone() } else { format!("{STOPPED} {e}") });
                self.down.clone().unwrap_or_default()
            }
        }
    }

    /// Replaces the game with a fresh one when it would free a world the
    /// slow way. Anything that goes wrong leaves the old game, and the
    /// command runs in it, as it did before.
    fn fresh_for(&mut self, cmd: &str, args: &Value) {
        let asked = json!({ "cmd": cmd, "args": args });
        let Some(run) = self.run.as_mut() else { return };
        if !matches!(run.exchange("host_fresh", &asked), Ok(Ok(t)) if t == "true") {
            return;
        }
        let Ok(next) = self.spawn() else { return };
        if let Some(old) = self.run.replace(next) {
            old.leave();
        }
    }
}

impl Drop for Host {
    /// Closing the pipe ends the game at once.
    fn drop(&mut self) {
        if let Some(run) = self.run.take() {
            run.kill();
        }
    }
}
