//! Where a career's pictures (your photos, your own logos, the drawn
//! heads) are kept, through every way a save is loaded, copied, renamed,
//! written over and deleted.
//!
//! The rule: the pictures belong to the career, not to the file it was
//! opened from. They are in one folder beside the career's own save,
//! `<save>.faces/`, and a career opened from its autosave reads and writes
//! that same folder. Until 2026-12-24 the folder went by the file you
//! opened: an autosave had none, so the photos were gone from the screens
//! once it loaded, the first head the page drew made it an almost empty one,
//! and Save then put that one in the place of the career's own.
//!
//! - Before a career's first save they are in `faces/unsaved/`; its autosave
//!   carries a copy, since there is no save of its own to go to.
//! - Save as copies them. The copy is made in full before the world is
//!   written and takes its place after, so a failed copy or save changes
//!   nothing.
//! - A save written over: an older save of the same world adds the pictures
//!   only it had; another world's go, or they would show on the wrong men.
//! - A save renamed or deleted leaves the folder for as long as its autosave
//!   (which still carries the old name) or the open career needs it.

use std::path::{Path, PathBuf};

use afm_engine::world::World;
use serde_json::Value;

use super::{read_json, write_json};
use crate::career_save::{autosave_of, in_saves, is_autosave, own_of, own_path};
use crate::{Game, setup};

/// The heads the page drew: drawn again when they are missing.
const DRAWN: &str = "drawn";

/// The faces folder that goes with a save file.
pub(crate) fn folder_for(save: &Path) -> PathBuf {
    save.with_extension("faces")
}

fn unsaved(home: &Path) -> PathBuf {
    home.join("faces").join("unsaved")
}

/// The open career's pictures.
pub(crate) fn dir(g: &Game) -> PathBuf {
    match &g.save_path {
        None => unsaved(&g.home),
        Some(p) if autosave_here(g, p) => folder_for(&own_path(g).unwrap_or_else(|| p.clone())),
        Some(p) => folder_for(p),
    }
}

/// Whether a file is an autosave of the saves folder. One opened from
/// elsewhere is read as any save from elsewhere: its pictures are beside it
/// until the career has a save here.
fn autosave_here(g: &Game, p: &Path) -> bool {
    is_autosave(p) && in_saves(&g.home, p)
}

/// Which world a career is in: the ids its pictures go by are that world's.
type WorldKey = (u32, u32, i32);

fn world_key(w: &World) -> WorldKey {
    (w.options.seed, w.options.history_years, w.options.start_year)
}

/// Whether a file on disk is a save in this world. One that can't be read
/// counts as one: when in doubt a picture is kept.
fn in_world(save: &Path, key: WorldKey) -> bool {
    save.exists() && afm_engine::save::read_meta(save).map_or(true, |m| (m.seed, m.history_years, m.start_year) == key)
}

/// One folder under either name (a Mac's disk takes both letter cases).
fn same(a: &Path, b: &Path) -> bool {
    a == b || setup::same_file(a, b)
}

// --- Following the save --------------------------------------------------------------------------

/// A new world or a loaded save: the photos of a career never saved go, and
/// pictures an older version left beside an autosave join the career's own.
pub fn on_open(g: &Game) {
    let _ = std::fs::remove_dir_all(unsaved(&g.home));
    if let (Some(auto), Some(own)) = (g.save_path.as_deref().filter(|p| autosave_here(g, p)), own_path(g)) {
        adopt(g, auto, &own);
    }
}

/// `path` is about to open as a save of its own although the career in it
/// was saved as `was` (a file renamed or copied outside the game, a renamed
/// autosave): it gets a copy of that save's pictures when it has none.
pub fn on_load_as(g: &Game, was: &Path, path: &Path) {
    let (src, dest) = (folder_for(was), folder_for(path));
    let Some(w) = g.world.as_ref() else { return };
    if src.exists() && !dest.exists() && (!was.exists() || in_world(was, world_key(w))) {
        told(copy_whole(&src, &dest, true));
    }
}

/// Pictures beside an autosave whose career has a save of its own: they
/// were set there by a version before 2026-12-24. Each joins the career's
/// own folder, the newer of two winning.
fn adopt(g: &Game, auto: &Path, own: &Path) {
    let (left, dest) = (folder_for(auto), folder_for(own));
    let Some(w) = g.world.as_ref() else { return };
    if !left.exists() || (own.exists() && !in_world(own, world_key(w))) {
        return;
    }
    let done = if dest.exists() {
        merge(&dest, &left, true)
    } else {
        std::fs::rename(&left, &dest).map_err(|e| e.to_string())
    };
    if done.is_ok() {
        let _ = std::fs::remove_dir_all(&left);
    }
    told(done);
}

/// Pictures copied for a save still to be written.
pub struct Staged {
    dest: PathBuf,
    /// The whole copy, beside its place.
    ready: Option<PathBuf>,
    /// The folder of a career never saved, gone once its copy is in place.
    from: Option<PathBuf>,
    /// The save written over was another world's: its pictures go.
    clear: bool,
    /// What is there now is this world's: its pictures join.
    keep: bool,
}

/// Before a save to `to`: the open career's pictures copied for it, in full
/// and out of the way. Call it before the career takes the new save's name;
/// `place` once the save is written, `drop_staged` if it can't be.
pub fn stage(g: &Game, to: &Path) -> Result<Staged, String> {
    let (src, dest) = (dir(g), folder_for(to));
    let mut s = Staged { dest, ready: None, from: None, clear: false, keep: false };
    if same(&src, &s.dest) {
        return Ok(s);
    }
    // What is there now: the save written over, or what its autosave needs.
    let there = if to.exists() { to.to_path_buf() } else { autosave_of(to) };
    s.keep = s.dest.exists() && g.world.as_ref().is_some_and(|w| in_world(&there, world_key(w)));
    fill(g, &mut s, src).map_err(|e| format!("Your photos and logos couldn't be copied, so nothing was saved: {e}"))?;
    Ok(s)
}

/// The career's pictures as they stand, copied beside their place.
fn fill(g: &Game, s: &mut Staged, src: PathBuf) -> Result<(), String> {
    if !src.exists() {
        s.clear = !s.keep;
        return Ok(());
    }
    let tmp = partial(&s.dest);
    let made = copy_fresh(&src, &tmp, true).and_then(|_| if s.keep { merge(&tmp, &s.dest, false) } else { Ok(()) });
    if let Err(e) = made {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }
    (s.ready, s.clear) = (Some(tmp), false);
    s.from = g.save_path.is_none().then_some(src);
    Ok(())
}

/// A save written beside the game is there: pictures changed while it was
/// written are in its copy too.
pub fn again(g: &Game, s: &mut Staged) {
    let src = dir(g);
    if !same(&src, &s.dest) {
        told(fill(g, s, src));
    }
}

/// The save is written: its pictures take their place.
pub fn place(s: Staged) {
    if s.clear {
        let _ = std::fs::remove_dir_all(&s.dest);
    }
    let Some(tmp) = s.ready else { return };
    let done = swap_in(&tmp, &s.dest);
    if let (Ok(()), Some(from)) = (&done, s.from) {
        let _ = std::fs::remove_dir_all(from);
    }
    told(done);
}

/// The save couldn't be written: nothing changes.
pub fn drop_staged(s: Staged) {
    if let Some(tmp) = s.ready {
        let _ = std::fs::remove_dir_all(tmp);
    }
}

/// An autosave is being written to `to`. A career opened from its own save
/// or its autosave keeps its pictures beside that save. One never saved, or
/// opened from a file elsewhere, leaves a copy beside its autosave (without
/// the drawn heads), which joins its own save's when the autosave opens.
pub fn on_autosave(g: &Game, to: &Path) {
    let left = folder_for(to);
    let Some(w) = g.world.as_ref() else { return };
    let own = own_path(g).filter(|o| g.save_path.as_deref().is_some_and(|p| autosave_here(g, p) || same(o, p)));
    if let Some(own) = own {
        if !left.exists() {
            return;
        }
        // The autosave written over is this career's; another world's goes.
        if !to.exists() || in_world(to, world_key(w)) {
            adopt(g, to, &own);
        } else {
            let _ = std::fs::remove_dir_all(&left);
        }
        return;
    }
    let src = dir(g);
    if same(&src, &left) {
        return;
    }
    if src.exists() {
        told(copy_whole(&src, &left, false));
    } else {
        let _ = std::fs::remove_dir_all(&left);
    }
}

/// A save renamed (its file already is): its pictures too. The old folder
/// stays for the autosave that carries the old name.
pub fn on_rename(g: &Game, from: &Path, to: &Path) {
    let (a, b) = (folder_for(from), folder_for(to));
    if same(&a, &b) {
        let _ = std::fs::rename(&a, &b);
        return;
    }
    // An autosave made a save of your own: a copy of its career's.
    let career = own_of(from).filter(|_| is_autosave(from) && !is_autosave(to) && !a.exists());
    let src = career.as_deref().map_or_else(|| a.clone(), folder_for);
    if !src.exists() {
        return;
    }
    let copied = || -> Result<(), String> {
        let tmp = partial(&b);
        copy_fresh(&src, &tmp, true)?;
        // No save had this name, but a deleted one's autosave may.
        if b.exists()
            && let Ok(m) = afm_engine::save::read_meta(to)
            && in_world(&autosave_of(to), (m.seed, m.history_years, m.start_year))
        {
            merge(&tmp, &b, false)?;
        }
        swap_in(&tmp, &b)
    };
    let done = copied();
    if done.is_ok() {
        match &career {
            Some(own) => sweep(g, own),
            None if is_autosave(from) => drop(std::fs::remove_dir_all(&a)),
            None => {
                if !autosave_of(from).exists() {
                    let _ = std::fs::remove_dir_all(&a);
                }
            }
        }
    }
    told(done);
}

/// A save deleted (its file already is): its pictures go once no save,
/// autosave or open career needs them.
pub fn on_delete(g: &Game, save: &Path) {
    sweep(g, save);
    if is_autosave(save)
        && let Some(own) = own_of(save)
    {
        sweep(g, &own);
    }
}

fn sweep(g: &Game, save: &Path) {
    let folder = folder_for(save);
    if !save.exists() && !autosave_of(save).exists() && !same(&dir(g), &folder) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

// --- Folders ---------------------------------------------------------------------------------------

/// A failure no screen waits for goes to the log.
fn told(done: Result<(), String>) {
    if let Err(e) = done {
        eprintln!("faces: {e}");
    }
}

fn partial(folder: &Path) -> PathBuf {
    folder.with_extension("faces.partial")
}

/// A whole copy of `src` in the place of `dest`.
fn copy_whole(src: &Path, dest: &Path, drawn: bool) -> Result<(), String> {
    let tmp = partial(dest);
    copy_fresh(src, &tmp, drawn).and_then(|_| swap_in(&tmp, dest))
}

/// `src` copied to an empty `dest`; nothing is left there if it fails.
fn copy_fresh(src: &Path, dest: &Path, drawn: bool) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(dest);
    copy_dir(src, dest, drawn).map_err(|e| {
        let _ = std::fs::remove_dir_all(dest);
        format!("could not copy {}: {e}", src.display())
    })
}

/// A folder copied with everything in it; without the drawn heads unless
/// `drawn`.
pub(crate) fn copy_dir(src: &Path, dest: &Path, drawn: bool) -> std::io::Result<()> {
    std::fs::create_dir_all(dest)?;
    for e in std::fs::read_dir(src)? {
        let e = e?;
        let to = dest.join(e.file_name());
        if !e.path().is_dir() {
            std::fs::copy(e.path(), to)?;
        } else if drawn || e.file_name() != DRAWN {
            copy_dir(&e.path(), &to, drawn)?;
        }
    }
    Ok(())
}

/// A finished copy takes the place of `dest`, which comes back if it can't.
fn swap_in(tmp: &Path, dest: &Path) -> Result<(), String> {
    let old = dest.with_extension("faces.old");
    let _ = std::fs::remove_dir_all(&old);
    let had = dest.exists();
    let done = if had { std::fs::rename(dest, &old) } else { Ok(()) }.and_then(|_| {
        std::fs::rename(tmp, dest).inspect_err(|_| {
            if had {
                let _ = std::fs::rename(&old, dest);
            }
        })
    });
    let _ = std::fs::remove_dir_all(if done.is_ok() { old.as_path() } else { tmp });
    done.map_err(|e| format!("could not put {} in place: {e}", dest.display()))
}

/// Your photos and logos in `from` that `into` lacks join it. Where both
/// have one, `into`'s stays, or with `newest` the one set last.
fn merge(into: &Path, from: &Path, newest: bool) -> Result<(), String> {
    for (list, folder) in [("photos.json", "photos"), ("logos/own.json", "logos")] {
        let (Value::Object(theirs), mut ours) =
            (read_json(&from.join(list)), read_json(&into.join(list)).as_object().cloned().unwrap_or_default())
        else {
            continue;
        };
        let file = |e: &Value| e["file"].as_str().filter(|f| !f.contains(['/', '\\'])).map(str::to_string);
        let mut changed = false;
        for (key, mut entry) in theirs {
            let Some(name) = file(&entry) else { continue };
            let src = from.join(folder).join(&name);
            if !src.exists() {
                continue;
            }
            let old = ours.get(&key).and_then(file).map(|f| into.join(folder).join(f)).filter(|p| p.exists());
            let time = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
            if old.as_deref().is_some_and(|o| !newest || time(&src) <= time(o)) {
                continue;
            }
            let to = into.join(folder).join(&name);
            std::fs::create_dir_all(into.join(folder))
                .and_then(|_| std::fs::copy(&src, &to))
                .map_err(|e| format!("could not copy {}: {e}", src.display()))?;
            if let Some(o) = old.filter(|o| *o != to) {
                let _ = std::fs::remove_file(o);
            }
            // Import batches are numbered per folder: no undo reaches it.
            if entry.get("batch").is_some() {
                entry["batch"] = Value::Null;
            }
            ours.insert(key, entry);
            changed = true;
        }
        if changed {
            write_json(&into.join(list), &Value::Object(ours))?;
        }
    }
    Ok(())
}
