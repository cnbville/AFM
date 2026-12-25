//! Your notebook and your plan ahead on the depth chart: which file each is
//! in, through every way a save is loaded, copied, renamed, written over and
//! deleted (`notebook.rs` and `depth_plan.rs` hold what is in them).
//!
//! The rule: they belong to the career, not to the file it was opened from.
//! Each is one small file beside the career's own save (`name.afmnotes`,
//! `name.afmplan`), written the moment you change it, and a career opened
//! from its autosave reads and writes those same files. So they don't go back
//! in time with the world: they never did when you loaded your own save.
//!
//! Until 2026-12-24 they went by the file you opened. The autosave carried a
//! copy, so a note written after it was missing once it loaded, and Save then
//! put the old copy over the career's own. Deleting the save of the career you
//! were playing took them too.
//!
//! - `Papers::home` is the save they are beside, set when a career opens and
//!   moved by a save or a rename; none before a career's first save, when they
//!   are in the game folder (`notebook/`, `depthplan/`).
//! - The autosave still carries a copy, marked as one (`snapshot`): for when
//!   the career's own files are gone, and for an older AFM that opens it. A
//!   copy without the mark was written in by a version from before: it joins
//!   the career's own the next time that career opens or autosaves.
//! - An autosave whose own save was since written over by another career keeps
//!   to its copy: the file beside that save is the other career's.
//! - A save renamed or deleted leaves them for as long as its autosave (which
//!   still carries the old name) or the open career needs them.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::career_save::{autosave_of, in_saves, is_autosave, own_of, own_path};
use crate::files::read_meta;
use crate::{Game, setup};

/// One of the two: its file's ending, its folder before a first save, and how
/// a second version of it joins the first (`newer`: the second was written
/// last). Nothing is dropped by a join.
pub struct Kind {
    pub ext: &'static str,
    pub dir: &'static str,
    pub join: fn(into: &Path, from: &Path, newer: bool) -> Result<(), String>,
}

const KINDS: [&Kind; 2] = [&crate::notebook::KIND, &crate::depth_plan::KIND];

/// The mark on an autosave's copy. Any change written to the file drops it.
const SNAPSHOT: &str = "snapshot";

/// Where the open career's papers are.
#[derive(Default)]
pub struct Papers {
    /// The save they are beside.
    home: Option<PathBuf>,
    /// The autosave written this session by a career whose papers aren't
    /// beside a save of its own yet: every change goes to its copy too, since
    /// loading it could find them nowhere else.
    mirror: Option<PathBuf>,
}

/// The file of one kind beside a save.
pub fn beside(save: &Path, kind: &Kind) -> PathBuf {
    save.with_extension(kind.ext)
}

fn unsaved(home: &Path, kind: &Kind) -> PathBuf {
    home.join(kind.dir).join(format!("unsaved.{}", kind.ext))
}

/// The open career's file of one kind.
pub fn file(g: &Game, kind: &Kind) -> PathBuf {
    g.papers.home.as_deref().map_or_else(|| unsaved(&g.home, kind), |s| beside(s, kind))
}

/// The open career's file of one kind was just changed.
pub fn written(g: &Game, kind: &Kind) {
    if let Some(auto) = &g.papers.mirror {
        told(snapshot(&file(g, kind), &beside(auto, kind)));
    }
}

/// Whether anything of a save's is still there, the save itself aside.
pub fn left(save: &Path) -> bool {
    KINDS.iter().any(|k| beside(save, k).exists())
}

// --- Following the save --------------------------------------------------------------------------

/// A new world: what a career never saved wrote goes.
pub fn on_open(g: &mut Game) {
    g.papers = Papers::default();
    for k in KINDS {
        let _ = std::fs::remove_file(unsaved(&g.home, k));
    }
}

/// A save was read from `path`; the career in it was saved as `was` (empty
/// for a file from before careers kept the name).
pub fn on_load(g: &mut Game, was: &str, path: &Path) {
    on_open(g);
    let own =
        Some(setup::file_safe(was)).filter(|n| !n.is_empty()).map(|n| path.with_file_name(format!("{n}.afmsave")));
    let mut home = path.to_path_buf();
    if let Some(own) = own.filter(|o| !same_place(o, path) && same_career(o, path)) {
        if is_autosave(path) {
            // One opened from elsewhere without its own save beside it is on
            // its own.
            if own.exists() || in_saves(&g.home, path) {
                told(adopt(&own, path));
                home = own;
            }
        } else {
            // Renamed or copied outside the game: a copy of its papers.
            for k in KINDS {
                let (src, dest) = (beside(&own, k), beside(path, k));
                if src.exists() && !dest.exists() {
                    told(put(&src, &dest));
                }
            }
        }
    }
    g.papers.home = Some(home);
}

/// Papers copied for a save still to be written.
pub struct Staged {
    to: PathBuf,
    /// Per kind, the copy beside its place; none when there is none to copy.
    ready: Vec<(&'static Kind, Option<PathBuf>)>,
}

/// Before a save to `to`: the open career's papers copied for it, out of the
/// way. `place` once the save is written, `drop_staged` if it can't be.
pub fn stage(g: &Game, to: &Path) -> Result<Staged, String> {
    let mut s = Staged { to: to.to_path_buf(), ready: Vec::new() };
    if g.papers.home.as_deref().is_some_and(|h| same_place(h, to)) {
        return Ok(s);
    }
    for k in KINDS {
        let src = file(g, k);
        let copy = src.exists().then(|| beside(to, k).with_extension(format!("{}.staged", k.ext)));
        if let Some(c) = &copy
            && let Err(e) = put(&src, c)
        {
            drop_staged(s);
            return Err(format!("Your notebook and depth chart plan couldn't be copied, so nothing was saved: {e}"));
        }
        s.ready.push((k, copy));
    }
    // What is there now may be another career's, whose autosave needs it.
    if same_career(&autosave_of(to), to) {
        hand_over(to, g.world.as_ref().map(career_in));
    }
    Ok(s)
}

/// The save is written: its papers take their place, and the career's are
/// there from now on.
pub fn place(g: &mut Game, s: Staged) {
    for (k, copy) in s.ready {
        let dest = beside(&s.to, k);
        let done = match copy {
            Some(c) => {
                std::fs::rename(&c, &dest).map_err(|e| format!("could not put {} in place: {e}", dest.display()))
            }
            None => gone(&dest),
        };
        told(done);
    }
    let old = std::mem::take(&mut g.papers).home;
    g.papers.home = Some(s.to);
    match old {
        // A deleted save's, kept only for the career that was open.
        Some(h) => sweep(g, &h),
        None => KINDS.iter().for_each(|k| told(gone(&unsaved(&g.home, k)))),
    }
}

/// The save couldn't be written: nothing changes.
pub fn drop_staged(s: Staged) {
    for c in s.ready.into_iter().filter_map(|(_, c)| c) {
        let _ = std::fs::remove_file(c);
    }
}

/// An autosave is being written to `to`: it carries a copy of the papers as
/// they stand.
pub fn on_autosave(g: &mut Game, to: &Path) {
    let own = own_path(g);
    let Some(home) = g.papers.home.clone() else {
        g.papers.mirror = Some(to.to_path_buf());
        return copy_out(g, to);
    };
    if same_place(&home, to) {
        return;
    }
    if own.is_some_and(|o| same_place(&o, &home)) {
        // What a version from before wrote beside this autosave joins first.
        if to.exists() && same_career(to, &home) {
            told(adopt(&home, to));
        }
    } else {
        g.papers.mirror = Some(to.to_path_buf());
    }
    copy_out(g, to);
}

fn copy_out(g: &Game, to: &Path) {
    for k in KINDS {
        told(snapshot(&file(g, k), &beside(to, k)));
    }
}

/// A save renamed (its file already is).
pub fn on_rename(g: &mut Game, from: &Path, to: &Path) {
    if KINDS.iter().any(|k| setup::same_file(&beside(from, k), &beside(to, k))) {
        // Only its letter case changed.
        for k in KINDS {
            let _ = std::fs::rename(beside(from, k), beside(to, k));
        }
    } else {
        // No save had this name, but a deleted one's autosave may need what
        // is there.
        hand_over(to, career_of(to));
        // An autosave: its career's own, when it has them.
        let own = own_of(from).filter(|o| (o.exists() || in_saves(&g.home, to)) && same_career(o, to));
        if let Some(own) = &own {
            told(adopt(own, from));
        }
        let src = own.as_deref().filter(|o| left(o)).unwrap_or(from);
        let mut whole = true;
        for k in KINDS {
            let (a, b) = (beside(src, k), beside(to, k));
            let done = if a.exists() { put(&a, &b) } else { gone(&b) };
            whole &= done.is_ok();
            told(done);
        }
        if whole && !needed_by_autosave(from) {
            KINDS.iter().for_each(|k| told(gone(&beside(from, k))));
        }
        if let Some(own) = own {
            sweep(g, &own);
        }
    }
    if let Some(h) = g.papers.home.as_mut().filter(|h| same_place(h, from)) {
        *h = h.with_file_name(to.file_name().unwrap_or_default());
    }
    if let Some(m) = g.papers.mirror.as_mut().filter(|m| same_place(m, from)) {
        *m = m.with_file_name(to.file_name().unwrap_or_default());
    }
}

/// Before a save is deleted: whether its papers stay, for the open career or
/// for its autosave.
pub fn needed(g: &Game, save: &Path) -> bool {
    g.papers.home.as_deref().is_some_and(|h| same_place(h, save)) || needed_by_autosave(save)
}

/// A save deleted (its file already is); `needed` as it stood before.
pub fn on_delete(g: &mut Game, save: &Path, needed: bool) {
    if !needed {
        KINDS.iter().for_each(|k| told(gone(&beside(save, k))));
    }
    if g.papers.mirror.as_deref().is_some_and(|m| same_place(m, save)) {
        g.papers.mirror = None;
    }
    if let Some(own) = own_of(save) {
        sweep(g, &own);
    }
}

/// Papers beside a save that is gone go too, once no autosave and no open
/// career needs them.
fn sweep(g: &Game, save: &Path) {
    let open = g.papers.home.as_deref().is_some_and(|h| same_place(h, save));
    if !save.exists() && !open && !autosave_of(save).exists() {
        KINDS.iter().for_each(|k| told(gone(&beside(save, k))));
    }
}

/// Whether a save's autosave is there and the same career's.
fn needed_by_autosave(save: &Path) -> bool {
    !is_autosave(save) && autosave_of(save).exists() && same_career(&autosave_of(save), save)
}

/// The papers beside `save` are about to be replaced by the career `by`'s.
/// An autosave of that name from another career read them there: they go to
/// its own copy, where it finds them from now on.
fn hand_over(save: &Path, by: Option<Who>) {
    let auto = autosave_of(save);
    if is_autosave(save) || !auto.exists() || career_of(&auto).is_none_or(|a| by.is_none_or(|b| a == b)) {
        return;
    }
    for k in KINDS {
        if beside(save, k).exists() {
            told(put(&beside(save, k), &beside(&auto, k)));
        }
    }
}

/// What is beside an autosave joins the career's own: a file an older version
/// wrote in, or the copy when the career's own save and file are both gone.
fn adopt(own: &Path, auto: &Path) -> Result<(), String> {
    for k in KINDS {
        let (copy, dest) = (beside(auto, k), beside(own, k));
        if !copy.exists() {
            continue;
        }
        if is_snapshot(&copy) {
            if !dest.exists() && !own.exists() {
                put(&copy, &dest)?;
            }
            continue;
        }
        if dest.exists() {
            let time = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
            (k.join)(&dest, &copy, time(&copy) > time(&dest))?;
        } else {
            put(&copy, &dest)?;
        }
        snapshot(&dest, &copy)?;
    }
    Ok(())
}

// --- Whose a save is -------------------------------------------------------------------------------

/// A career, as a save's header tells it: the coach and the world.
type Who = (String, u32, u32, i32);

fn career_in(w: &afm_engine::world::World) -> Who {
    let name = w.career.as_ref().map(|c| c.you.name.clone()).unwrap_or_default();
    (name, w.options.seed, w.options.history_years, w.options.start_year)
}

fn career_of(save: &Path) -> Option<Who> {
    let m = read_meta(save).ok()?;
    let coach = m["career"].as_str()?.split(", ").next()?.to_string();
    let n = |k: &str| m[k].as_i64().unwrap_or_default();
    Some((coach, n("seed") as u32, n("history_years") as u32, n("start_year") as i32))
}

/// Whether two saves are one career's. One that is gone or can't be read
/// counts as the same: when in doubt its notes are shown and kept.
fn same_career(a: &Path, b: &Path) -> bool {
    match (career_of(a), career_of(b)) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    }
}

// --- Files -----------------------------------------------------------------------------------------

/// Whether two paths name one place, the file there or not.
fn same_place(a: &Path, b: &Path) -> bool {
    let dir = |p: &Path| p.parent().and_then(|d| d.canonicalize().ok());
    a == b || setup::same_file(a, b) || (a.file_name() == b.file_name() && dir(a).is_some() && dir(a) == dir(b))
}

/// A failure no screen waits for goes to the log.
fn told(done: Result<(), String>) {
    if let Err(e) = done {
        eprintln!("papers: {e}");
    }
}

fn gone(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("could not remove {}: {e}", path.display())),
        _ => Ok(()),
    }
}

fn parsed(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn is_snapshot(path: &Path) -> bool {
    parsed(path).is_some_and(|v| v[SNAPSHOT] == true)
}

/// A copy of `src` at `dest` in one step, as a file of its own.
fn put(src: &Path, dest: &Path) -> Result<(), String> {
    copy(src, dest, false)
}

/// The autosave's copy of `src`; none when there is none.
fn snapshot(src: &Path, dest: &Path) -> Result<(), String> {
    if src.exists() { copy(src, dest, true) } else { gone(dest) }
}

fn copy(src: &Path, dest: &Path, mark: bool) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("could not copy {} to {}: {e}", src.display(), dest.display());
    let mut bytes = std::fs::read(src).map_err(failed)?;
    if let Ok(Value::Object(mut v)) = serde_json::from_slice(&bytes) {
        v.remove(SNAPSHOT);
        if mark {
            v.insert(SNAPSHOT.into(), true.into());
        }
        bytes = serde_json::to_vec_pretty(&v).map_err(|e| e.to_string())?;
    }
    let mut part = dest.as_os_str().to_owned();
    part.push(".partial");
    std::fs::write(&part, bytes).and_then(|_| std::fs::rename(&part, dest)).map_err(failed)
}
