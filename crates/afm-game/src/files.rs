//! World and save files (section 8, topic 3). The format is the engine's
//! (`afm_engine::save`, agreed with the world-building thread): an
//! `AFMWORLD` header, a format version, a JSON block about the world, then
//! the world as named MessagePack through zstd, in parts packed and read on
//! every core (format 2, update 3) or as one stream (format 1, still read).
//! Named fields let an older file load into a newer game: what a newer game
//! added fills in at load (`World::after_load`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use afm_engine::world::World;
use serde_json::Value;

pub fn read_world(path: &Path) -> Result<World, String> {
    afm_engine::save::open_world(path).map_err(|e| unreadable(path, e))
}

/// Whether a world file will open, without keeping a second world
/// (`afm_engine::save::check`); the same words as `read_world` when it won't.
pub fn check_world(path: &Path) -> Result<(), String> {
    afm_engine::save::check(path).map_err(|e| unreadable(path, e))
}

/// A file as it stood on disk at a moment: gone from there, or written since
/// by anyone, it is another file.
#[derive(Clone, Debug)]
pub struct Seen {
    pub path: PathBuf,
    size: u64,
    written: SystemTime,
}

impl Seen {
    pub fn now(path: &Path) -> Option<Seen> {
        let m = std::fs::metadata(path).ok()?;
        Some(Seen { path: path.to_path_buf(), size: m.len(), written: m.modified().ok()? })
    }

    /// Whether `path` is still that file, unchanged.
    pub fn still(&self, path: &Path) -> bool {
        Seen::now(path).is_some_and(|n| n.size == self.size && n.written == self.written)
            && (self.path == path || crate::setup::same_file(&self.path, path))
    }
}

/// What the game knows of the files it met since it started, so a file is
/// never read through twice (`Game::keep_unless_readable`): the ones it read
/// or wrote whole, and one that wouldn't read, with why.
#[derive(Default)]
pub struct Known {
    whole: HashMap<PathBuf, Seen>,
    broken: Option<(Seen, String)>,
}

impl Known {
    /// `path` was read or written whole just now.
    pub fn read(&mut self, path: &Path) {
        if let Some(s) = Seen::now(path) {
            self.whole.insert(path.to_path_buf(), s);
        }
    }

    /// Whether `path` opens, read through unless that is known. Why it
    /// didn't is said once more without reading, then forgotten, so asking
    /// again reads again (a disk plugged back in).
    pub fn opens(&mut self, path: &Path) -> Result<(), String> {
        if self.whole.get(path).is_some_and(|s| s.still(path)) {
            return Ok(());
        }
        if let Some((s, why)) = self.broken.take()
            && s.path == path
            && s.still(path)
        {
            return Err(why);
        }
        check_world(path).inspect(|_| self.read(path)).inspect_err(|e| {
            self.broken = Seen::now(path).map(|s| (s, e.clone()));
        })
    }
}

/// Why a world file whose header reads fine won't load, in plain words. A
/// world made by a newer game can hold what this one has never heard of (a
/// new career stage, say): the writer's code time in the header (or, in a
/// file from before it, the date written), later than this engine's code,
/// says so, and the answer is to update the game. The reader's own words
/// come last, short, for a bug report.
fn unreadable(path: &Path, e: std::io::Error) -> String {
    use std::io::ErrorKind::{InvalidData, Other};
    let Ok(meta) = afm_engine::save::read_meta(path) else { return e.to_string() };
    if !matches!(e.kind(), Other | InvalidData) {
        return e.to_string();
    }
    unreadable_why(&meta.written, meta.code.as_deref(), afm_engine::save::CODE_TIME, &e.to_string())
}

/// `written` is when the file was written, `writer` the code time of the
/// game that wrote it (none before 2026-11-15) and `ours` this game's.
fn unreadable_why(written: &str, writer: Option<&str>, ours: Option<&str>, detail: &str) -> String {
    // The reader's first clause: "unknown variant `CflPool`", without the
    // list of what it expected.
    let detail = detail.split(", expected").next().unwrap_or(detail);
    // Times are "YYYY-MM-DD HH:MM UTC", so they compare as text.
    let dated = |t: &str| t.len() == 20 && t.ends_with(" UTC") && t.as_bytes()[4] == b'-';
    let newer = |ours: &str| {
        format!(
            "this world was made by a newer version of AFM (written {written}; this app's code is from {ours}). \
             Update the game, then open it again. (What this version can't read: {detail}.)"
        )
    };
    let damaged =
        || format!("this world file is damaged or this version of AFM can't read it (written {written}): {detail}");
    match (writer.filter(|t| dated(t)), ours.filter(|t| dated(t))) {
        // The writer's code against ours: a save from this very game that
        // won't load is a bug, never "update".
        (Some(writer), Some(ours)) => {
            if writer > ours {
                newer(ours)
            } else {
                damaged()
            }
        }
        // A file from before the stamp: when it was written.
        (None, Some(ours)) if dated(written) => {
            if written > ours {
                newer(ours)
            } else {
                damaged()
            }
        }
        _ => format!(
            "this version of AFM can't read this world (written {written}). It was most likely made by a newer \
             version: update the game, then open it again. (What this version can't read: {detail}.)"
        ),
    }
}

/// Writes a save or a world file. The system's error is kept, so a save
/// by hand and the autosave can say why it failed (`write_failed`).
pub fn write_world(w: &World, path: &Path) -> std::io::Result<()> {
    write_world_with(w, path, crate::cards::card(w))
}

/// `write_world` with the file's card already made.
pub fn write_world_with(w: &World, path: &Path, card: Value) -> std::io::Result<()> {
    in_place(path, |tmp| afm_engine::save::write_world(w, tmp, env!("CARGO_PKG_VERSION"), &now_utc(), Some(card)))
}

/// `write_world_with` from a copy of the game (`autosave::fork_writer`),
/// which makes nothing itself and so gets the card made. `people_done` is
/// called once the people are no longer shared with the game
/// (`afm_engine::save::write_world_from_copy`).
///
/// # Safety
/// As there: the copy reads no world after this and leaves without freeing one.
#[cfg(unix)]
pub unsafe fn write_world_from_copy(
    w: &World,
    path: &Path,
    card: Value,
    people_done: &(dyn Fn() + Sync),
) -> std::io::Result<()> {
    let version = env!("CARGO_PKG_VERSION");
    // SAFETY: the caller's promise.
    in_place(path, |tmp| unsafe {
        afm_engine::save::write_world_from_copy(w, tmp, version, &now_utc(), Some(card), people_done)
    })
}

/// A file written beside its place first and moved there once it is whole
/// and on the disk, so neither a failed save nor a Mac that goes down during
/// one breaks the old file.
fn in_place(path: &Path, write: impl FnOnce(&Path) -> std::io::Result<()>) -> std::io::Result<()> {
    use std::io::ErrorKind as K;
    let tmp = path.with_extension("partial");
    write(&tmp)?;
    match std::fs::File::options().write(true).open(&tmp)?.sync_all() {
        // A disk that can't be asked (some network drives) is left to itself.
        Err(e) if !matches!(e.kind(), K::InvalidInput | K::Unsupported) => return Err(e),
        _ => {}
    }
    std::fs::rename(&tmp, path)
}

/// Why a file could not be written, and what to do about it, in plain
/// words (sanity check seed 402, K5): the system's own "No space left on
/// device (os error 28)" says little, and a failed autosave said nothing.
/// The old file is always still there (`write_world` writes beside it).
pub fn write_failed(e: &std::io::Error) -> (String, &'static str) {
    use std::io::ErrorKind as K;
    match e.kind() {
        K::StorageFull | K::QuotaExceeded | K::FileTooLarge => {
            ("the disk is full".into(), "Free some space on the disk, then save again.")
        }
        K::PermissionDenied => (
            "AFM isn't allowed to write to its saves folder".into(),
            "Check the folder's permissions (Get Info in Finder), then save again.",
        ),
        K::ReadOnlyFilesystem => {
            ("the disk holding AFM's saves can't be written to".into(), "Free the disk for writing, then save again.")
        }
        K::OutOfMemory => ("there wasn't enough free memory".into(), "Close other apps, then save again."),
        // Anything else in the system's own words, for a bug report.
        _ => (format!("the system said: {e}"), "Save again; if it fails again, report the bug."),
    }
}

/// The JSON block at the front of a world file, read without loading it.
pub fn read_meta(path: &Path) -> Result<Value, String> {
    let mut m = afm_engine::save::read_meta(path).map_err(|e| e.to_string())?;
    // Files written before the readable date carry the date's raw day count.
    if let Some(n) = m.world_date.strip_prefix("Date(").and_then(|x| x.strip_suffix(')')).and_then(|x| x.parse().ok()) {
        m.world_date = afm_engine::calendar::Date(n).to_string();
    }
    serde_json::to_value(m).map_err(|e| e.to_string())
}

/// Copies a world file into the library folder and checks it opens. A world
/// split into parts (`name.afmworld.001`, `.002`, ...) is joined back into
/// `name.afmworld` when the first part, or the folder holding them, is given.
pub fn import_world(path: &Path, worlds: &Path) -> Result<PathBuf, String> {
    // A folder holding the world (whole or in parts) imports as its world file.
    if path.is_dir() {
        let mut found: Vec<PathBuf> = std::fs::read_dir(path)
            .map_err(|e| format!("Could not read the folder: {e}"))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.to_str().is_some_and(|s| s.ends_with(".afmworld") || s.ends_with(".afmworld.001")))
            .collect();
        found.sort();
        let file = found.into_iter().next().ok_or("No world file in that folder.")?;
        return import_world(&file, worlds);
    }
    let name = path.file_name().and_then(|n| n.to_str()).ok_or("Not a file.")?;
    // Written beside the library first and moved in whole, so a world it
    // replaces (a newer build of the same world) is never left half written.
    let whole = name.strip_suffix(".001").unwrap_or(name);
    let to = worlds.join(whole);
    if to == path {
        return read_meta(path).map(|_| to);
    }
    let part = to.with_extension("afmworld.part");
    let made = (|| -> Result<(), String> {
        if whole == name {
            read_meta(path)?;
            std::fs::copy(path, &part).map_err(|e| format!("Could not copy the world: {e}"))?;
            return Ok(());
        }
        let mut out = std::fs::File::create(&part).map_err(|e| format!("Could not write the world: {e}"))?;
        for i in 1.. {
            let piece = path.with_file_name(format!("{whole}.{i:03}"));
            if !piece.exists() {
                break;
            }
            let mut f = std::fs::File::open(&piece).map_err(|e| format!("Could not read {}: {e}", piece.display()))?;
            std::io::copy(&mut f, &mut out).map_err(|e| format!("Could not join the world: {e}"))?;
        }
        drop(out);
        read_meta(&part).map(|_| ())
    })()
    .and_then(|_| std::fs::rename(&part, &to).map_err(|e| format!("Could not add the world: {e}")));
    if let Err(e) = made {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    // The world's log (world reader) comes along when it sits beside the
    // world; one from an older build of the same world goes.
    let (log, to_log) = (crate::world_log::beside(&path.with_file_name(whole)), crate::world_log::beside(&to));
    if to_log.exists() {
        let _ = std::fs::remove_dir_all(&to_log);
    }
    if log.join("meta.json").exists()
        && let Err(e) = afm_engine::world::wlog::mirror(&log, &to_log)
    {
        eprintln!("world log: not imported ({e})");
    }
    // Its tallies (lane NB1): the folder beside it, or the worlds page's tar.
    crate::tallies::import(&path.with_file_name(whole), &to);
    Ok(to)
}

/// The time now as `YYYY-MM-DD HH:MM UTC`.
pub fn now_utc() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // A day count from 1970, as the calendar's dates are.
    let day = afm_engine::calendar::Date(days as i32);
    format!("{day} {:02}:{:02} UTC", rem / 3600, rem % 3600 / 60)
}

#[cfg(test)]
mod tests {
    use super::{import_world, read_meta, unreadable_why};
    use std::path::Path;

    /// A world file's header with `commit`, and some body after it.
    fn fake(path: &Path, commit: &str, body: &[u8]) {
        let meta = serde_json::json!({ "seed": 2026, "history_years": 30, "start_year": 2026, "commit": commit,
            "written": "2026-10-23 20:55 UTC", "world_date": "2026-02-09" })
        .to_string();
        let mut b = afm_engine::save::MAGIC.to_vec();
        b.extend(afm_engine::save::FORMAT_VERSION.to_le_bytes());
        b.extend((meta.len() as u32).to_le_bytes());
        b.extend(meta.as_bytes());
        b.extend(body);
        std::fs::write(path, b).unwrap();
    }

    #[test]
    fn a_newer_build_replaces_the_library_world_whole() {
        let dir = std::env::temp_dir().join(format!("afm-import-{}", std::process::id()));
        let (from, worlds) = (dir.join("download"), dir.join("worlds"));
        std::fs::create_dir_all(&from).unwrap();
        std::fs::create_dir_all(&worlds).unwrap();
        fake(&worlds.join("w.afmworld"), "old", b"old body");
        // A single file replaces the library's copy.
        fake(&from.join("w.afmworld"), "new", b"new body");
        let to = import_world(&from.join("w.afmworld"), &worlds).unwrap();
        assert_eq!(to, worlds.join("w.afmworld"));
        assert_eq!(read_meta(&to).unwrap()["commit"], "new");
        // A world in parts is joined, then replaces it.
        fake(&dir.join("whole"), "parts", &[7u8; 5000]);
        let whole = std::fs::read(dir.join("whole")).unwrap();
        let (a, b) = whole.split_at(1000);
        std::fs::write(from.join("w.afmworld.001"), a).unwrap();
        std::fs::write(from.join("w.afmworld.002"), b).unwrap();
        import_world(&from.join("w.afmworld.001"), &worlds).unwrap();
        assert_eq!(std::fs::read(worlds.join("w.afmworld")).unwrap(), whole);
        // Something that isn't a world leaves the library's copy as it was.
        std::fs::write(from.join("x.afmworld"), b"not a world").unwrap();
        std::fs::copy(from.join("x.afmworld"), from.join("w.afmworld")).unwrap();
        assert!(import_world(&from.join("w.afmworld"), &worlds).is_err());
        assert_eq!(std::fs::read(worlds.join("w.afmworld")).unwrap(), whole);
        assert!(!worlds.join("w.afmworld.part").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Seed 121's world on app 0.2.492: written after the app's code, so
    /// the answer is to update the game, not a reader's error.
    #[test]
    fn a_world_from_a_newer_game_says_update() {
        let detail = "unknown variant `CflPool`, expected one of `HighSchool`, `PrepSchool`, `College`";
        let (app, later, earlier) = (Some("2026-11-14 22:30 UTC"), "2026-11-15 18:40 UTC", "2026-11-01 09:00 UTC");
        // A file from before the stamp, written after this code.
        let m = unreadable_why(later, None, app, detail);
        assert!(m.starts_with("this world was made by a newer version of AFM"), "{m}");
        assert!(m.contains("Update the game") && m.contains("unknown variant `CflPool`"), "{m}");
        assert!(!m.contains("expected one of"), "{m}");
        // Written before this code: not a newer game, so no update advice.
        let m = unreadable_why(earlier, None, app, detail);
        assert!(m.contains("damaged") && !m.contains("Update the game"), "{m}");
        // The writer's stamp decides when there is one: a newer writer...
        let m = unreadable_why(earlier, Some(later), app, detail);
        assert!(m.contains("Update the game"), "{m}");
        // ...and a save this game wrote itself, today, that won't load is a bug.
        let m = unreadable_why(later, app, app, detail);
        assert!(m.contains("damaged") && !m.contains("Update the game"), "{m}");
        // No code time (a build without git) or an odd date: most likely newer.
        for (w, c) in [(later, None), ("someday", app)] {
            let m = unreadable_why(w, None, c, detail);
            assert!(m.contains("most likely made by a newer version"), "{m}");
        }
    }

    /// The engine knows when its code is from (its build script).
    #[test]
    fn the_engine_knows_its_code_time() {
        let t = afm_engine::save::CODE_TIME.expect("built with git");
        assert!(t.len() == 20 && t.ends_with(" UTC"), "{t}");
    }
}
