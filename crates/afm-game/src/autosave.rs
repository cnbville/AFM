//! Autosave (Cain, 2026-11-14): a quick save once an hour of play that
//! never stops the screen (Cain, 2027-01-02: every 10 minutes before).
//!
//! A save takes seconds on a full world, and the game cannot copy the world
//! to write it on the side (a copy is 3 to 4 GB, which an 8 GB Mac does not
//! have). So the save is taken the way a database takes a snapshot: the game
//! forks itself at a safe moment, and the copy of the process, which shares
//! every page of the world with the game until one of them changes it, writes
//! the file and exits. The game goes straight on.
//!
//! - Safe moment: the fork happens inside `autosave_tick`, a command like any
//!   other, so the game is between two commands, never in the middle of a day.
//! - Consistent: the child sees the world exactly as it stood at that moment,
//!   whatever the game does next.
//! - Atomic: the child writes through the same `write_world` as a save by
//!   hand, into `name.partial`, and renames it over the old autosave when it
//!   is whole. A crash or a kill at any point leaves the old file as it was.
//! - One at a time: a second autosave never starts while one runs, and a save
//!   by hand (or a bug pack, or opening another world) ends a running one
//!   first, so two saves never overlap.
//! - Nothing new to remember: the file is `saves/Autosave - <the career's
//!   own save>.afmsave` (`Autosave - <coach>` before its first save), one per
//!   career, replaced each time, listed on the Load page like any save. It
//!   never takes over the career's own save (`career_save.rs`).
//!   The world log, the tallies, the notebook and the depth plan go beside it
//!   as they stand at the same moment; a career's pictures do not.
//! - Quiet: the child runs at a lower priority, and an autosave starts only
//!   when something was done since the last save of any kind, and never while
//!   a world is being built or downloaded.
//! - Never in the way (Cain, 2027-01-02): a command that plays days
//!   (`plays_days`) puts a running autosave off and plays at once
//!   (`make_way`); the old file stays and the autosave tries again
//!   `RETRY` later, as a failed one does. Days don't play beside it: a day
//!   touches about half the world, and every page the game changes while the
//!   child still shares it is copied (one Continue copied 1.9 GB and took
//!   11.7 s on the 30-year world, 2026-11-17), which sends an 8 GB Mac into
//!   swap. Until 2027-01-02 the days waited for the file instead, up to 90
//!   seconds, and then ended it anyway, so on a slow Mac every autosave held
//!   Continue for 90 seconds and failed. Screens that only read change next
//!   to nothing and go on as before.
//!
//! - Waits for nobody: a fork copies only the thread that called it, so a
//!   lock some other thread of the game held at that instant stays shut in
//!   the copy for good, and so does anything another thread was still
//!   making. So the copy takes no lock and makes nothing that is shared
//!   with the game's other threads: its threads are a crew (`crew.rs` in
//!   the engine, which says how the copy once hung and once crashed: the
//!   thread that forked only waits for the crew, never on Rust's parking), the file's card and
//!   the values made once are made before the fork (`start`), and a bug's
//!   message is silenced without touching the hook (`quiet_in_copy`).
//!   Whatever `write_world` comes to read must keep to this.
//! - Says why: a failed autosave answers why and what to do, in plain words
//!   (sanity check seed 402, K5: the sidebar said "Autosave failed" and no
//!   more). The child sends its reason back on a socket before it leaves,
//!   since its exit code alone can't carry one, and how it ended (killed by
//!   the system, crashed) is read from its status (`ended`).
//!
//! The screens call `autosave_tick` about every 30 seconds while a career is
//! open; the game decides whether an hour has passed. Macs and Linux
//! only (`fork`); elsewhere the tick answers `off`.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
#[cfg(unix)]
use std::sync::{
    Once,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};
#[cfg(unix)]
use std::{io::Read, io::Write, os::unix::net::UnixStream};

use serde_json::{Value, json};

use crate::{Game, Reply, lane_faces, papers, setup, tallies, world_log};

/// How long a career plays between autosaves.
pub const EVERY: Duration = Duration::from_secs(60 * 60);
/// A save that takes longer than this is ended (a child stuck in a lock).
const STUCK: Duration = Duration::from_secs(20 * 60);
/// How long after an autosave was put off or failed the next one is tried.
const RETRY: Duration = Duration::from_secs(5 * 60);
/// The child's niceness: the screens come first.
#[cfg(unix)]
const NICE: i32 = 10;
/// The child's exit codes past 0: the file could not be written (what it
/// sent says why), or a bug stopped it (what it sent is the bug's words).
#[cfg(unix)]
const WROTE_NOTHING: i32 = 1;
#[cfg(unix)]
const PANICKED: i32 = 2;
/// What to do after most failures, and after a bug.
const BY_HAND: &str = "Save by hand.";
#[cfg(unix)]
const BUG: &str = "Report the bug from the sidebar. A save by hand may hit the same bug.";

#[cfg(unix)]
mod sys {
    unsafe extern "C" {
        pub fn fork() -> i32;
        pub fn _exit(code: i32) -> !;
        pub fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
        pub fn kill(pid: i32, sig: i32) -> i32;
        pub fn setpriority(which: i32, who: u32, prio: i32) -> i32;
    }
    pub const SIGKILL: i32 = 9;
    pub const EINTR: i32 = 4;
}

/// Whether a process number names one process. `kill` reads 0 as "my whole
/// group", -1 as "everything this user runs" and any other negative number
/// as another whole group, so only a number above 0 is ever sent to it.
#[cfg(unix)]
fn one_process(pid: i32) -> bool {
    pid > 0
}

/// Ends one process at once; a number that names more than one is left alone.
#[cfg(unix)]
fn end_process(pid: i32) {
    if one_process(pid) {
        // SAFETY: SIGKILL to the one process with this number.
        unsafe { sys::kill(pid, sys::SIGKILL) };
    }
}

/// Where the last autosave stands.
#[derive(Clone, Debug)]
enum Phase {
    /// Nothing yet this career.
    Idle,
    /// The child is writing (its process number, when it started).
    Saving { pid: i32, since: Instant, partial: PathBuf },
    /// You played on while it was writing: it was ended and tries again.
    PutOff { at: Instant },
    /// The file is whole: when, and how long it took.
    Saved { at: Instant, took: f64 },
    /// It failed: when, why and what to do, each a plain sentence.
    Failed { at: Instant, why: String, todo: String },
}

impl Phase {
    /// A failure now. `kept`: the last autosave is still on disk, which the
    /// line says first, since a failed autosave never touches it.
    fn failed(why: impl Into<String>, todo: &str, kept: bool) -> Phase {
        let todo = if kept { format!("Your last autosave is still there. {todo}") } else { todo.to_string() };
        Phase::Failed { at: Instant::now(), why: why.into(), todo }
    }
}

/// Whether the autosave a running one would replace is on disk.
fn kept(partial: &Path) -> bool {
    partial.with_extension("afmsave").exists()
}

/// The phase and the number of the save it belongs to, shared with the
/// thread that waits for the child.
struct Shared {
    phase: Phase,
    token: u64,
}

pub struct Autosave {
    shared: Arc<Mutex<Shared>>,
    /// Play between autosaves (tests shorten it).
    pub every: Duration,
    /// The last save of any kind, or the day the career opened.
    last: Instant,
    /// Commands run so far that may have changed something, and the count
    /// when the last save was taken.
    activity: u64,
    saved_at: u64,
}

impl Default for Autosave {
    fn default() -> Autosave {
        Autosave {
            shared: Arc::new(Mutex::new(Shared { phase: Phase::Idle, token: 0 })),
            every: EVERY,
            last: Instant::now(),
            activity: 0,
            saved_at: 0,
        }
    }
}

/// Commands that play days: they put a running autosave off (module notes).
pub fn plays_days(cmd: &str) -> bool {
    matches!(cmd, "continue" | "day" | "finish_day" | "holiday")
}

/// Commands that change nothing and so don't count as play.
fn is_idle_call(cmd: &str) -> bool {
    cmd.starts_with("autosave_")
        // Portraits are kept outside the save (`lane_portraits`).
        || cmd.starts_with("portraits")
        || matches!(
            cmd,
            "portrait"
                | "hello"
                | "library"
                | "career_saves"
                | "job"
                | "online_worlds"
                | "ai_status"
                | "ai_voice_set"
                | "update_pin_get"
                | "versions_check"
                | "versions_backup"
                // They close the career; the next one's clock starts again.
                | "open_world"
                | "load"
                | "play_on"
        )
}

impl Autosave {
    /// Every command passes here: any but the idle ones count as play.
    pub fn touch(&mut self, cmd: &str) {
        if !is_idle_call(cmd) {
            self.activity += 1;
        }
    }

    /// A career opened or began: the clock starts again and nothing is
    /// owed. A save still running is ended.
    pub fn reset(&mut self) {
        self.cancel();
        self.last = Instant::now();
        self.saved_at = self.activity;
        self.set(Phase::Idle);
    }

    /// A save by hand was taken: its moment counts as the last save, and a
    /// failed autosave's word is answered (it asked for this save). Ends a
    /// running autosave first (call `cancel` before writing).
    pub fn saved_by_hand(&mut self) {
        self.last = Instant::now();
        self.saved_at = self.activity;
        if self.unwritten() {
            self.set(Phase::Idle);
        }
    }

    fn set(&self, phase: Phase) {
        if let Ok(mut s) = self.shared.lock() {
            s.phase = phase;
        }
    }

    fn phase(&self) -> Phase {
        self.shared.lock().map_or(Phase::Idle, |s| s.phase.clone())
    }

    /// Ends a running autosave and takes its half-written file away. The
    /// old autosave stays as it was.
    pub fn cancel(&mut self) {
        let Ok(mut s) = self.shared.lock() else { return };
        if let Phase::Saving { pid, partial, .. } = s.phase.clone() {
            // The child this game forked.
            #[cfg(unix)]
            end_process(pid);
            let _ = pid;
            let _ = std::fs::remove_file(partial);
            s.token += 1;
            s.phase = Phase::Idle;
        }
    }

    /// Days are about to play: a running autosave is put off, so they start
    /// at once and never change pages the child still shares (module notes).
    pub fn make_way(&mut self) {
        if matches!(self.phase(), Phase::Saving { .. }) {
            self.cancel();
            self.set(Phase::PutOff { at: Instant::now() });
        }
    }

    /// How long until the next one is due.
    fn due_in(&self) -> Duration {
        let hour = self.every.saturating_sub(self.last.elapsed());
        match self.phase() {
            Phase::PutOff { at } | Phase::Failed { at, .. } => hour.min(RETRY.saturating_sub(at.elapsed())),
            _ => hour,
        }
    }

    /// Whether something was done that no whole save holds yet.
    pub fn owed(&self) -> bool {
        self.activity != self.saved_at || self.unwritten() || matches!(self.phase(), Phase::Saving { .. })
    }

    /// Whether the last autosave never got its file.
    fn unwritten(&self) -> bool {
        matches!(self.phase(), Phase::PutOff { .. } | Phase::Failed { .. })
    }

    /// The answer the screens read.
    pub fn status(&self) -> Value {
        let ago = |t: Instant| t.elapsed().as_secs();
        let due = self.due_in().as_secs();
        match self.phase() {
            Phase::Idle => json!({ "state": "idle", "next_in": due }),
            Phase::Saving { since, .. } => json!({ "state": "saving", "for": ago(since) }),
            Phase::PutOff { at } => json!({ "state": "put_off", "age": ago(at), "next_in": due }),
            Phase::Saved { at, took } => json!({ "state": "saved", "age": ago(at), "took": took, "next_in": due }),
            Phase::Failed { at, why, todo } => {
                json!({ "state": "failed", "age": ago(at), "note": why, "todo": todo, "next_in": due })
            }
        }
    }
}

/// Where this career's autosave is written: beside the career's own save,
/// named for it (`career_save`), so each career has its own; a career not
/// saved yet, by its coach.
pub fn path_for(g: &Game) -> Option<PathBuf> {
    let c = g.world.as_ref()?.career.as_ref()?;
    let name = if c.save_name.is_empty() { &c.you.name } else { &c.save_name };
    let name = setup::file_safe(name);
    let stem = if name.is_empty() { "Autosave".to_string() } else { format!("Autosave - {name}") };
    Some(g.home.join("saves").join(format!("{stem}.afmsave")))
}

/// Whether a world is being built, downloaded or played on beside the game
/// (two worlds in memory: no room for a third copy's pages).
fn job_running(g: &Game) -> bool {
    g.job.lock().ok().and_then(|j| j.as_ref().map(|j| !j.finished)).unwrap_or(false)
}

/// `autosave_tick`: starts an autosave when one is due, and answers where it
/// stands. Cheap when nothing is due.
pub fn tick(g: &mut Game) -> Reply {
    #[cfg(not(unix))]
    {
        let _ = g;
        return Ok(json!({ "state": "off" }));
    }
    #[cfg(unix)]
    {
        // A save that has run too long is ended.
        if let Phase::Saving { since, partial, .. } = g.autosave.phase()
            && since.elapsed() > STUCK
        {
            g.autosave.cancel();
            g.autosave.set(Phase::failed("It ran for over 20 minutes and was stopped.", BY_HAND, kept(&partial)));
        }
        let a = &g.autosave;
        let owed = a.activity != a.saved_at || a.unwritten();
        let due = a.due_in().is_zero();
        let running = matches!(a.phase(), Phase::Saving { .. });
        if running || !due || !owed || job_running(g) || g.world.as_ref().is_none_or(|w| w.career.is_none()) {
            return Ok(g.autosave.status());
        }
        let Some(path) = path_for(g) else { return Ok(g.autosave.status()) };
        if let Err(why) = start(g, &path) {
            g.autosave.set(Phase::failed(why, BY_HAND, path.exists()));
        }
        // The next one counts from now; one that failed or was put off is
        // tried again after `RETRY`.
        g.autosave.last = Instant::now();
        g.autosave.saved_at = g.autosave.activity;
        Ok(g.autosave.status())
    }
}

/// Puts the files that go beside the save in place, then forks. The parent
/// returns at once; the child writes the world and exits. An error is why
/// it could not start, as a sentence.
#[cfg(unix)]
fn start(g: &mut Game, path: &Path) -> Result<(), String> {
    // What goes beside the save is taken at the same moment as the world.
    if let Some(w) = g.world.as_mut() {
        world_log::on_save(w, path);
        tallies::on_save(w, path);
    }
    lane_faces::on_autosave(g, path);
    papers::on_autosave(g, path);

    let w = g.world.as_ref().ok_or("No world is loaded.")?;
    // Made here, not in the copy, which must wait for nobody (module notes).
    let card = crate::cards::card(w);
    afm_engine::save::ready();
    fork_writer(&g.autosave.shared, path, || crate::files::write_world_with(w, path, card))
}

/// Forks; the child runs `write` and leaves, the parent returns at once and
/// a thread of its own waits for the child and sets the phase: saved, or
/// failed with the child's words or how it ended (`ended`).
#[cfg(unix)]
fn fork_writer(
    shared: &Arc<Mutex<Shared>>,
    path: &Path,
    write: impl FnOnce() -> std::io::Result<()>,
) -> Result<(), String> {
    let could_not = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::OutOfMemory => "It couldn't start: there wasn't enough free memory.".to_string(),
        _ => format!("It couldn't start. The system said: {e}."),
    };
    quiet_in_copy();
    // The child's words come back on a socket: its exit code can't say why.
    let (tell, hear) = UnixStream::pair().map_err(could_not)?;
    // SAFETY: the child only writes the world to a file and its words to
    // the socket and leaves with `_exit`, touching no lock another thread
    // of the game could hold (module notes; the system's allocator and its
    // threads are fork-safe on Linux and on a Mac).
    let pid = unsafe { sys::fork() };
    if pid < 0 {
        return Err(could_not(std::io::Error::last_os_error()));
    }
    if pid == 0 {
        drop(hear);
        child(write, tell);
    }
    // The child's end closes only in the child now, so the read below ends
    // when the child does.
    drop(tell);
    let partial = path.with_extension("partial");
    let token = {
        let mut s = shared.lock().map_err(|_| "It couldn't start: an earlier error locked it.".to_string())?;
        s.token += 1;
        s.phase = Phase::Saving { pid, since: Instant::now(), partial: partial.clone() };
        s.token
    };
    let shared = shared.clone();
    let started = Instant::now();
    std::thread::spawn(move || {
        let mut said = String::new();
        let _ = (&hear).read_to_string(&mut said);
        let mut status = 0;
        let left = loop {
            // SAFETY: waits for the child this thread was started for.
            let r = unsafe { sys::waitpid(pid, &mut status, 0) };
            if r == pid {
                break Some(status);
            }
            if r < 0 && std::io::Error::last_os_error().raw_os_error() != Some(sys::EINTR) {
                break None;
            }
        };
        // A cancelled save took its token with it: nothing to say.
        if let Ok(mut s) = shared.lock()
            && s.token == token
        {
            s.phase = match left {
                // Left by itself with code 0.
                Some(0) => Phase::Saved { at: Instant::now(), took: started.elapsed().as_secs_f64() },
                _ => ended(left, &said, kept(&partial)),
            };
        }
    });
    Ok(())
}

/// Why a child ended without its file, from how it left (`status` as
/// `waitpid` gives it, none when it couldn't be read) and what it said.
#[cfg(unix)]
fn ended(status: Option<i32>, said: &str, kept: bool) -> Phase {
    let Some(status) = status else { return Phase::failed("It didn't finish.", BY_HAND, kept) };
    let (signal, code) = (status & 0x7f, (status >> 8) & 0xff);
    // What it wrote: why, then on the next line what to do.
    let (why, todo) = said.split_once('\n').unwrap_or((said, BY_HAND));
    match (signal, code) {
        (0, WROTE_NOTHING) if !why.is_empty() => Phase::failed(format!("It couldn't be written: {why}."), todo, kept),
        (0, PANICKED) => Phase::failed(format!("A bug stopped it while it wrote the world ({why})."), BUG, kept),
        (0, _) => Phase::failed("It didn't finish.", BY_HAND, kept),
        // SIGKILL from anyone but the game (a cancel leaves no word): the
        // system freeing memory, on a Mac and on Linux alike.
        (9, _) => Phase::failed(
            "The system stopped it before it finished, most likely to free memory.",
            "Close other apps if you can, then save by hand.",
            kept,
        ),
        (n, _) => Phase::failed(format!("It crashed before it finished (signal {n})."), BUG, kept),
    }
}

/// Whether this process is an autosave's copy of the game.
#[cfg(unix)]
static IN_COPY: AtomicBool = AtomicBool::new(false);

/// Makes a bug's message silent in the copy: writing it takes locks the
/// game's other threads use, and so does setting a hook there, so the hook
/// is set once, in the game, and only asks where it runs.
#[cfg(unix)]
fn quiet_in_copy() {
    static SET: Once = Once::new();
    SET.call_once(|| {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !IN_COPY.load(Ordering::Relaxed) {
                before(info);
            }
        }));
    });
}

/// The forked copy: writes the world as it stands, tells the game why if
/// it couldn't, and leaves.
#[cfg(unix)]
fn child(write: impl FnOnce() -> std::io::Result<()>, mut tell: UnixStream) -> ! {
    // The game's answer pipe is not this copy's to hold open: the host must
    // see the game end even while a copy still writes (fresh load).
    crate::host::close_answer_in_copy();
    IN_COPY.store(true, Ordering::Relaxed);
    // SAFETY: lowers this process's own priority.
    unsafe { sys::setpriority(0, 0, NICE) };
    let (code, said) = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(write)) {
        Ok(Ok(())) => (0, String::new()),
        Ok(Err(e)) => {
            let (why, todo) = crate::files::write_failed(&e);
            (WROTE_NOTHING, format!("{why}\n{todo}"))
        }
        Err(p) => {
            let words = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned());
            (PANICKED, words.unwrap_or_else(|| "no words".into()))
        }
    };
    let _ = tell.write_all(said.as_bytes());
    // SAFETY: ends this process without running the game's destructors.
    unsafe { sys::_exit(code) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_play_makes_an_autosave_owed() {
        let mut a = Autosave::default();
        for c in ["autosave_tick", "autosave_status", "hello", "library", "job"] {
            a.touch(c);
        }
        assert_eq!(a.activity, a.saved_at);
        a.touch("continue");
        assert_ne!(a.activity, a.saved_at);
        a.saved_by_hand();
        assert_eq!(a.activity, a.saved_at);
    }

    /// A process number nothing has: a test's save that no child writes.
    const NOBODY: i32 = i32::MAX;

    #[cfg(unix)]
    #[test]
    fn only_a_number_of_one_process_is_ever_ended() {
        for whole_groups in [0, -1, -4242, i32::MIN] {
            assert!(!one_process(whole_groups), "{whole_groups}");
        }
        assert!(one_process(4242) && one_process(NOBODY));
    }

    /// Cain, 2027-01-02: an autosave never keeps you from playing on.
    #[test]
    fn days_never_wait_for_an_autosave() {
        let mut a = Autosave::default();
        // Nothing running: nothing to put off.
        a.make_way();
        assert_eq!(a.status()["state"], "idle");
        a.saved_by_hand();
        a.set(Phase::Saving { pid: NOBODY, since: Instant::now(), partial: PathBuf::new() });
        let t = Instant::now();
        a.make_way();
        assert!(t.elapsed() < Duration::from_millis(100), "{:?}", t.elapsed());
        let s = a.status();
        assert_eq!(s["state"], "put_off");
        // It is still owed, and comes again in minutes, not in an hour.
        assert!(a.owed());
        assert!(s["next_in"].as_u64().unwrap() <= RETRY.as_secs(), "{s}");
        // So does one that failed.
        a.set(Phase::failed("It didn't finish.", BY_HAND, true));
        assert!(a.status()["next_in"].as_u64().unwrap() <= RETRY.as_secs());
        // A save by hand answers both.
        a.saved_by_hand();
        assert!(!a.owed());
        assert!(plays_days("continue") && plays_days("holiday") && !plays_days("dashboard"));
    }

    #[test]
    fn the_status_says_where_it_stands() {
        let a = Autosave::default();
        assert_eq!(a.status()["state"], "idle");
        a.set(Phase::Saved { at: Instant::now(), took: 12.5 });
        assert_eq!(a.status()["state"], "saved");
        a.set(Phase::failed("It didn't finish.", BY_HAND, false));
        assert_eq!(a.status()["note"], "It didn't finish.");
        assert_eq!(a.status()["todo"], "Save by hand.");
        a.set(Phase::failed("It didn't finish.", BY_HAND, true));
        assert_eq!(a.status()["todo"], "Your last autosave is still there. Save by hand.");
        a.set(Phase::Saving { pid: NOBODY, since: Instant::now(), partial: PathBuf::new() });
        assert_eq!(a.status()["state"], "saving");
    }

    /// Runs `write` in a forked child as an autosave does and answers
    /// where it ended (sanity check seed 402, K5: a failed autosave says
    /// why and what to do).
    #[cfg(unix)]
    fn forked(write: impl FnOnce() -> std::io::Result<()>, kill: bool) -> Value {
        let dir = std::env::temp_dir().join(format!("afm-autosave-why-{}-{kill}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let a = Autosave::default();
        fork_writer(&a.shared, &dir.join("Autosave - Test.afmsave"), write).unwrap();
        if kill && let Phase::Saving { pid, .. } = a.phase() {
            // The system, not the game: the token stays, so it is told.
            std::thread::sleep(Duration::from_millis(100));
            end_process(pid);
        }
        for _ in 0..400 {
            if !matches!(a.phase(), Phase::Saving { .. }) {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        let _ = std::fs::remove_dir_all(&dir);
        a.status()
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_autosave_says_why_and_what_to_do() {
        use std::io::{Error, ErrorKind};
        assert_eq!(forked(|| Ok(()), false)["state"], "saved");

        let full = forked(|| Err(Error::from(ErrorKind::StorageFull)), false);
        assert_eq!(full["state"], "failed", "{full}");
        assert_eq!(full["note"], "It couldn't be written: the disk is full.");
        assert_eq!(full["todo"], "Free some space on the disk, then save again.");

        let barred = forked(|| Err(Error::from(ErrorKind::PermissionDenied)), false);
        assert!(barred["note"].as_str().unwrap().contains("isn't allowed to write"), "{barred}");

        let bug = forked(|| panic!("a list ran out"), false);
        assert_eq!(bug["note"], "A bug stopped it while it wrote the world (a list ran out).");
        assert_eq!(bug["todo"], BUG);

        let killed = forked(
            || {
                std::thread::sleep(Duration::from_secs(30));
                Ok(())
            },
            true,
        );
        assert_eq!(killed["note"], "The system stopped it before it finished, most likely to free memory.", "{killed}");
    }

    #[test]
    fn a_write_that_fails_says_why_in_plain_words() {
        use std::io::{Error, ErrorKind};
        let words = |k| crate::files::write_failed(&Error::from(k));
        assert_eq!(words(ErrorKind::StorageFull).0, "the disk is full");
        assert_eq!(words(ErrorKind::QuotaExceeded).0, "the disk is full");
        assert!(words(ErrorKind::ReadOnlyFilesystem).0.contains("can't be written"));
        // The system's own error codes land on the same words.
        assert_eq!(crate::files::write_failed(&Error::from_raw_os_error(28)).0, "the disk is full");
        assert!(crate::files::write_failed(&Error::from_raw_os_error(13)).0.contains("isn't allowed"));
        // Anything else keeps the system's words, for a bug report.
        assert!(words(ErrorKind::Interrupted).0.starts_with("the system said: "));
    }
}
