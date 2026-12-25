//! The app's side of the portraits (`docs/design/portraits.md`, step 3): the
//! worker's process and its OpenAI key.
//!
//! The worker (`afm_ai::portraits::serve_stdin`) is this program started
//! again with `--portraits <game folder>`, beside the game's own process. It
//! starts the first time portraits are on, so a player who never turns them
//! on never has it, and it ends by itself when the app does.
//!
//! The key stays in the app and the worker. `portraits_key_set` and
//! `portraits_key_clear` are answered here and never reach the game, and a
//! screen gets only the key's last characters. The Keychain is read once,
//! and only by somebody who has portraits on or has had them on, so nobody
//! else is asked about it.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::SystemTime;

use afm_ai::portraits::{Folder, PaintKey, worker};
use serde_json::{Value, json};

/// Where the key is saved between days: the Keychain on a Mac.
pub trait KeyBox: Send {
    fn get(&self) -> Result<Option<String>, String>;
    fn set(&self, key: &str) -> Result<(), String>;
    fn clear(&self) -> Result<(), String>;
}

/// Nowhere: the key lasts until AFM quits.
pub struct NoBox;

impl KeyBox for NoBox {
    fn get(&self) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn set(&self, _: &str) -> Result<(), String> {
        Err("There is no Keychain here.".into())
    }
    fn clear(&self) -> Result<(), String> {
        Ok(())
    }
}

/// The worker's process, for the app's `main` (`--portraits <game folder>`).
pub fn work(home: &Path) -> ! {
    worker::serve_stdin(home)
}

/// Whether the studio answers this command (it asks the game for the rest).
pub fn owns(cmd: &str) -> bool {
    cmd.starts_with("portraits_")
}

/// The worker's process and the pipe to it.
struct Run {
    child: Child,
    to: ChildStdin,
}

pub struct Studio {
    exe: PathBuf,
    args: Vec<OsString>,
    folder: Folder,
    /// The program file as it was when AFM started. A changed one is another
    /// build, perhaps one that knows no worker, so it is not started.
    stamp: Option<(u64, SystemTime)>,
    keys: Box<dyn KeyBox>,
    key: Option<PaintKey>,
    /// Whether the key is saved for the next time AFM opens.
    kept: bool,
    /// The Keychain was asked.
    looked: bool,
    /// What went wrong with the Keychain, in plain words.
    note: Option<String>,
    run: Option<Run>,
}

fn stamp_of(exe: &Path) -> Option<(u64, SystemTime)> {
    let m = std::fs::metadata(exe).ok()?;
    Some((m.len(), m.modified().ok()?))
}

impl Studio {
    /// The studio for the worker started as `exe args...`; nothing runs yet.
    pub fn new(exe: PathBuf, args: Vec<OsString>, home: &Path, keys: Box<dyn KeyBox>) -> Studio {
        Studio {
            stamp: stamp_of(&exe),
            exe,
            args,
            folder: Folder::of(home),
            keys,
            key: None,
            kept: false,
            looked: false,
            note: None,
            run: None,
        }
    }

    /// The worker's process number (tests).
    pub fn pid(&self) -> Option<u32> {
        self.run.as_ref().map(|r| r.child.id())
    }

    /// One of the studio's commands (`owns`). `game` passes a command to the
    /// game and gives back its answer as JSON text.
    pub fn call(
        &mut self,
        cmd: &str,
        args: &Value,
        game: impl FnOnce(&str, &Value) -> Result<String, String>,
    ) -> Result<String, String> {
        let text = match cmd {
            "portraits_key_set" => {
                self.set_key(args["key"].as_str().unwrap_or(""))?;
                game("portraits_status", &Value::Null)?
            }
            "portraits_key_clear" => {
                self.clear_key();
                game("portraits_status", &Value::Null)?
            }
            _ => game(cmd, args)?,
        };
        // Off, somebody who has had portraits on before is still asked for the
        // key when the portraits' own card is open, so turning them on again
        // doesn't need it pasted a second time.
        if args["card"] == true && !self.folder.settings().agreed.is_empty() {
            self.look();
        }
        match cmd {
            // The pictures and drawn heads go to the page as they came.
            "portraits_due" => return Ok(text),
            "portraits_ask" => {
                self.wake();
                return Ok(text);
            }
            _ => self.wake(),
        }
        let mut v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        v["key"] = json!({
            "set": self.key.is_some(),
            "tail": self.key.as_ref().map(PaintKey::tail),
            "kept": self.kept,
            "note": self.note,
        });
        v["running"] = json!(self.alive());
        Ok(v.to_string())
    }

    fn set_key(&mut self, raw: &str) -> Result<(), String> {
        let key = PaintKey::parse(raw)?;
        let saved = self.keys.set(key.expose());
        self.note = saved
            .as_ref()
            .err()
            .map(|e| format!("The key could not be saved in the Keychain, so it lasts until you quit AFM. ({e})"));
        (self.key, self.kept, self.looked) = (Some(key), saved.is_ok(), true);
        self.tell_key();
        Ok(())
    }

    fn clear_key(&mut self) {
        // The worker loses it first, whatever the Keychain says.
        (self.key, self.kept, self.looked) = (None, false, true);
        self.tell_key();
        self.note =
            self.keys.clear().err().map(|e| format!("The saved key could not be removed from the Keychain. ({e})"));
    }

    /// Starts the worker when portraits are on, or has it look again. The
    /// app calls this once at its start, for portraits still waiting.
    pub fn wake(&mut self) {
        let on = self.folder.settings().on;
        if on {
            self.look();
        }
        if self.alive() {
            self.say(&worker::Word::Look);
        } else if on {
            self.start();
        }
    }

    /// Reads the key from the Keychain, once.
    fn look(&mut self) {
        if self.looked {
            return;
        }
        self.looked = true;
        match self.keys.get() {
            Ok(k) => {
                self.key = k.and_then(|k| PaintKey::parse(&k).ok());
                self.kept = self.key.is_some();
                self.tell_key();
            }
            Err(e) => self.note = Some(format!("The Keychain would not give up the portraits' key. ({e})")),
        }
    }

    fn alive(&mut self) -> bool {
        if self.run.as_mut().is_some_and(|r| !matches!(r.child.try_wait(), Ok(None))) {
            self.run = None;
        }
        self.run.is_some()
    }

    fn start(&mut self) {
        if stamp_of(&self.exe) != self.stamp {
            return;
        }
        let mut c = Command::new(&self.exe);
        c.args(&self.args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        // A group of its own, so what stops the app doesn't stop a picture
        // that is being paid for.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut c, 0);
        let Ok(mut child) = c.spawn() else { return };
        if let Some(to) = child.stdin.take() {
            self.run = Some(Run { child, to });
            self.tell_key();
        }
    }

    fn tell_key(&mut self) {
        let word = worker::Word::Key(self.key.clone());
        self.say(&word);
    }

    fn say(&mut self, word: &worker::Word) {
        if let Some(r) = self.run.as_mut() {
            // A worker that is gone is started again by the next `wake`.
            let _ = r.to.write_all(worker::line(word).as_bytes()).and_then(|()| r.to.flush());
        }
    }
}
