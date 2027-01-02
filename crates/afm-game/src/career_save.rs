//! The career's own save (Cain, 2026-12-13): a career has one file of its
//! own on the Load page, as in Football Manager, and the autosave keeps a
//! file of its own beside it.
//!
//! The cause it fixes: the game kept one "current save" (`Game::save_path`)
//! and nothing in the career said which file was its own. A new career had
//! no file until you named one, so after a restart the only file was the
//! autosave; loading it made the autosave the current save and the screens'
//! guess at your save's name ("Autosave - <coach>"), so every Save by hand
//! after that wrote over the autosave.
//!
//! - The career keeps its own save's name (`Career::save_name`), written
//!   into every file, the autosave's included, so a career loaded from its
//!   autosave still knows its own file.
//! - A new career gets its own save at once (`save` with `new`): named for
//!   you, your team and the season, never over another file.
//! - Save writes the career's own file. Save as (a name) makes that the
//!   career's own file from then on; the old one stays on the Load page.
//! - Save writes without a question only over the file this career was read
//!   from or last wrote, as it left it (`Game::ours`). Any other save in the
//!   way is another career's, or a later day of this one: it asks first
//!   (`taken`). A save opened from outside the saves folder gets a name no
//!   save has yet, so neither Save nor its autosave meets another's file.
//! - "Autosave" names belong to the autosave: a save by hand never takes
//!   one, and loading one never makes it the career's own file.
//! - The autosave is per career: `Autosave - <the career's save>`
//!   (`autosave::path_for`), so two careers with the same coach no longer
//!   share one.

use std::path::{Path, PathBuf};

use afm_engine::calendar::text::date_text;
use serde_json::{Value, json};

use crate::files::{Seen, read_meta};
use crate::lane_calendar::parse_day;
use crate::{Game, Reply, autosave, big, lane_faces, memory, papers, setup, tallies, world_log};

/// A save's file in the saves folder, by name.
pub fn path_of(home: &Path, name: &str) -> PathBuf {
    home.join("saves").join(format!("{}.afmsave", setup::file_safe(name)))
}

/// Whether a save is an autosave: its name starts with "Autosave", which
/// only the autosave gives a file (`save` refuses it by hand).
pub fn is_autosave(path: &Path) -> bool {
    path.file_stem().is_some_and(|s| s.to_string_lossy().trim().to_lowercase().starts_with("autosave"))
}

/// The autosave named for a save (`autosave::path_for`).
pub(crate) fn autosave_of(own: &Path) -> PathBuf {
    let stem = own.file_stem().unwrap_or_default().to_string_lossy();
    own.with_file_name(format!("Autosave - {stem}.afmsave"))
}

/// The save an autosave is named for.
pub(crate) fn own_of(auto: &Path) -> Option<PathBuf> {
    let stem = auto.file_stem()?.to_string_lossy().strip_prefix("Autosave - ")?.to_string();
    Some(auto.with_file_name(format!("{stem}.afmsave")))
}

/// The career's own save, once it has one.
pub fn own_path(g: &Game) -> Option<PathBuf> {
    let name = &g.world.as_ref()?.career.as_ref()?.save_name;
    (!name.is_empty()).then(|| path_of(&g.home, name))
}

/// A new career's own save name: "<coach> - <team> <season>", or "<coach>
/// <season>" out of work, with " (2)" and on when a save of that name is
/// already there (another career's file is never written over).
fn new_name(g: &Game) -> Result<String, String> {
    let w = g.w()?;
    let c = w.career.as_ref().ok_or("No career is open.")?;
    let team = crate::views::mine(w).map(|t| crate::views::team_name(w, t)).filter(|t| !t.is_empty());
    let base = match team {
        Some(t) => format!("{} - {t} {}", c.you.name, w.year),
        None => format!("{} {}", c.you.name, w.year),
    };
    Ok(free_name(&g.home, &base))
}

/// `base`, or `base (2)`, `base (3)` … : the first name no save has yet, nor
/// a deleted save's autosave, pictures or notes (the new career's would write
/// over them). Never an autosave's name.
fn free_name(home: &Path, base: &str) -> String {
    let mut base = setup::file_safe(base);
    if base.is_empty() || is_autosave(Path::new(&base)) {
        base = format!("Career {base}").trim().to_string();
    }
    let mut name = base.clone();
    let mut n = 2;
    let taken = |name: &str| {
        let p = path_of(home, name);
        p.exists()
            || lane_faces::folder_for(&p).exists()
            || papers::left(&p)
            || path_of(home, &format!("Autosave - {name}")).exists()
    };
    while taken(&name) {
        name = format!("{base} ({n})");
        n += 1;
    }
    name
}

/// `save`: `new` gives a new career its own save; a `name` saves as that
/// name, which becomes the career's own save; neither writes the career's
/// own save (Save in the sidebar and ⌘S). With `background` the answer comes
/// at once and a copy of the game writes the file while you play on
/// (`autosave::start_by_hand`): `autosave_tick` says when it is whole, and
/// `save_finish` waits for it. Without, the save is whole when this answers
/// ("Save and close").
pub fn save(g: &mut Game, args: &Value) -> Reply {
    let path = if args.get("new").and_then(Value::as_bool) == Some(true) {
        path_of(&g.home, &new_name(g)?)
    } else if let Some(n) = args.get("name").and_then(Value::as_str) {
        if setup::file_safe(n).is_empty() {
            return Err("Give the save a name.".into());
        }
        let p = path_of(&g.home, n);
        if is_autosave(&p) {
            return Err(format!(
                "\"{}\" is a name only the autosave uses, so it never takes your own save. Give your save another name.",
                setup::save_name(&p)
            ));
        }
        p
    } else {
        match own_path(g) {
            Some(p) => p,
            // A world with no career, or a career saved before careers kept
            // their own save's name: the file you opened, unless it is an
            // autosave.
            None => g.save_path.clone().filter(|p| !is_autosave(p)).ok_or("Name the save first.")?,
        }
    };
    g.w()?;
    if !big::confirmed(args)
        && let Some(asks) = taken(g, &path)
    {
        return Err(asks);
    }
    // One by hand still being written: this one has all it has, so to the
    // same file it takes its place. Another file is finished first.
    if g.saving.as_ref().is_some_and(|s| s.path == path) {
        g.autosave.cancel();
        drop_saving(g);
    } else {
        finish(g)?;
    }
    // Your photos and logos, copied before the career takes the new name.
    let pictures = lane_faces::stage(g, &path)?;
    // And your notebook and depth chart plan.
    let papers = match papers::stage(g, &path) {
        Ok(p) => p,
        Err(e) => {
            lane_faces::drop_staged(pictures);
            return Err(e);
        }
    };
    let s = Saving { path, pictures, papers };
    // The file records itself as the career's own save, so the autosave
    // made from this career knows it too.
    let was = set_name(g, &s.path);
    #[cfg(unix)]
    if args.get("background").and_then(Value::as_bool) == Some(true) {
        let started = autosave::start_by_hand(g, &s.path);
        // The career takes the name once the file is there (`settle`).
        put_name(g, was);
        if let Err(why) = started {
            drop_staged(s);
            return Err(why);
        }
        let name = setup::save_name(&s.path);
        g.saving = Some(s);
        return Ok(json!({ "saving": true, "name": name }));
    }
    // A save by hand ends an autosave still writing: never two at once.
    g.autosave.cancel();
    if let Err(e) = setup::write(g.w()?, &s.path) {
        put_name(g, was);
        drop_staged(s);
        return Err(e);
    }
    g.autosave.saved_by_hand();
    world_log::on_save(g.wm()?, &s.path);
    tallies::on_save(g.wm()?, &s.path);
    let path = s.path.clone();
    placed(g, s);
    // The write's buffers go back, as after a Continue.
    memory::hand_back();
    // The name as the Load page lists it, for the screen's word.
    Ok(json!({ "saved": path.display().to_string(), "name": setup::save_name(&path) }))
}

/// A save by hand on its way: where to, and what goes beside it once the
/// file is there.
pub struct Saving {
    path: PathBuf,
    pictures: lane_faces::Staged,
    papers: papers::Staged,
}

fn drop_staged(s: Saving) {
    lane_faces::drop_staged(s.pictures);
    papers::drop_staged(s.papers);
}

/// The file is written: its pictures and papers take their place, and it is
/// the career's own save from now on.
fn placed(g: &mut Game, s: Saving) {
    lane_faces::place(s.pictures);
    papers::place(g, s.papers);
    g.ours = Seen::now(&s.path);
    g.known.read(&s.path);
    g.save_path = Some(s.path);
}

/// The save under way was ended or failed: nothing of it stays.
fn drop_saving(g: &mut Game) {
    if let Some(s) = g.saving.take() {
        #[cfg(unix)]
        autosave::drop_aside(&s.path);
        drop_staged(s);
    }
}

/// Before every command: a save by hand written meanwhile becomes the
/// career's own, and one that failed leaves everything as it was. Pictures,
/// notes and plans changed while it was written go with it.
pub(crate) fn settle(g: &mut Game) {
    if g.saving.is_none() || g.autosave.saving_by_hand() {
        return;
    }
    if !g.autosave.saved() || g.world.is_none() {
        return drop_saving(g);
    }
    let Some(mut s) = g.saving.take() else { return };
    lane_faces::again(g, &mut s.pictures);
    if let Ok(now) = papers::stage(g, &s.path) {
        // Under the same names, so nothing of the first copy is left.
        s.papers = now;
    }
    set_name(g, &s.path);
    placed(g, s);
}

/// Waits for a save by hand still being written, and says why if it failed:
/// before the career closes, and before its file is renamed, deleted or
/// copied.
pub fn finish(g: &mut Game) -> Result<(), String> {
    if g.saving.is_none() {
        return Ok(());
    }
    g.autosave.finish_hand();
    settle(g);
    ended(g).map(|_| ())
}

/// `save_finish`: how the last save ended; one by hand that failed, just now
/// or a moment ago, is an error that says why.
pub(crate) fn ended(g: &Game) -> Reply {
    let end = g.autosave.status();
    match (end["hand"].as_bool(), end["note"].as_str(), end["todo"].as_str()) {
        (Some(true), Some(why), Some(todo)) => Err(format!("Your career could not be saved. {why} {todo}")),
        _ => Ok(end),
    }
}

/// Commands that close the career, or move or copy saves: a save by hand is
/// finished first (`Game::call`).
pub(crate) fn needs_it_whole(cmd: &str) -> bool {
    matches!(
        cmd,
        "save_finish"
            | "load"
            | "open_world"
            | "play_on"
            | "build_world"
            | "rename_save"
            | "delete_save"
            | "versions_backup"
            | "bug"
    )
}

/// The question before a save is written over a file that isn't the one this
/// career was read from or last wrote (`Game::ours`); none when nothing is
/// lost.
fn taken(g: &Game, path: &Path) -> Option<String> {
    // A career begun from a saved world hasn't written that file.
    let begun = g.world.as_ref().and_then(|w| w.career.as_ref()).is_some_and(|c| c.save_name.is_empty());
    if !path.exists() || (!begun && g.ours.as_ref().is_some_and(|s| s.still(path))) {
        return None;
    }
    let meta = read_meta(path).unwrap_or(Value::Null);
    let who = meta["career"].as_str().unwrap_or_default();
    let day = meta["world_date"].as_str().and_then(parse_day).map(date_text);
    let what = match day {
        Some(day) if !who.is_empty() => {
            format!("There is a save of that name already: {who}, {day} in the game, saved {}.", written_ago(path))
        }
        _ => "There is a save of that name already.".to_string(),
    };
    Some(big::asked(
        "save",
        "file",
        &big::Said {
            title: format!("Replace \"{}\"?", setup::save_name(path)),
            what,
            cost: "Saving writes over it, and what is in it now is lost.".into(),
            back: "It can't be taken back. To keep both, cancel and save under another name (⇧⌘S).".into(),
            ok: "Replace it".into(),
            word: Vec::new(),
        },
    ))
}

/// How long ago a file was written: "just now", "3 hours ago".
fn written_ago(path: &Path) -> String {
    let secs =
        path.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(0, |d| d.as_secs());
    let (n, unit) = match secs {
        0..60 => return "just now".into(),
        60..3_600 => (secs / 60, "minute"),
        3_600..86_400 => (secs / 3_600, "hour"),
        _ => (secs / 86_400, "day"),
    };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
}

/// The career's own save is `path` from now on; the old name back.
fn set_name(g: &mut Game, path: &Path) -> String {
    put_name(g, setup::save_name(path))
}

fn put_name(g: &mut Game, name: String) -> String {
    match g.world.as_mut().and_then(|w| w.career.as_mut()) {
        Some(c) => std::mem::replace(&mut c.save_name, name),
        None => String::new(),
    }
}

/// `career_saves`: when the open career's own save and its autosave were last
/// written, read from the files, for the question before it closes. A career
/// opened from a file elsewhere reads that file until it has a save of its
/// own. `reloading`: the file about to be loaded (`opening`) is the one
/// "Save and close" would write over.
pub fn saves(g: &Game, args: &Value) -> Reply {
    g.w()?;
    let own = own_path(g);
    let file = own.clone().filter(|p| p.exists()).or_else(|| g.save_path.clone().filter(|p| !is_autosave(p)));
    let written = |p: PathBuf| -> Value {
        let Ok(at) = std::fs::metadata(&p).and_then(|m| m.modified()) else { return Value::Null };
        let secs = at.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let date = crate::files::read_meta(&p).ok().map_or(Value::Null, |m| m["world_date"].clone());
        json!({ "modified": secs, "date": date })
    };
    let same = |a: &Path, b: &Path| matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b);
    let reloading = args
        .get("opening")
        .and_then(Value::as_str)
        .is_some_and(|o| own.or_else(|| file.clone()).is_some_and(|p| same(Path::new(o), &p)));
    Ok(json!({
        "save": file.map_or(Value::Null, written),
        "autosave": autosave::path_for(g).map_or(Value::Null, written),
        "reloading": reloading,
    }))
}

/// A save was loaded from `path`: a file of your own in the saves folder is
/// the career's own save from now on (a save renamed on the Load page, or one
/// from before careers kept the name, included). An autosave keeps the name it
/// carries, and that save is this career's to write over unless it is another
/// coach's or was written after the autosave. A file from anywhere else takes
/// a name no save has yet.
pub fn on_load(g: &mut Game, path: &Path) {
    g.ours = None;
    let here = in_saves(&g.home, path);
    let own = own_path(g);
    let was = own.as_deref().map(setup::save_name).unwrap_or_default();
    papers::on_load(g, &was, path);
    if here && is_autosave(path) {
        if let Some(own) = own.filter(|own| comes_before(own, path)) {
            g.ours = Seen::now(&own);
        }
        return;
    }
    // Before the career takes its new name: the pictures of the save it was.
    if let Some(was) = &own {
        lane_faces::on_load_as(g, was, path);
    }
    if here {
        set_name(g, path);
        g.ours = Seen::now(path);
        return;
    }
    let stem = setup::save_name(path);
    let name = if is_autosave(path) { was } else { stem };
    if !name.is_empty() {
        let to = path_of(&g.home, &free_name(&g.home, &name));
        set_name(g, &to);
    }
}

/// Whether a file is in the saves folder itself.
pub(crate) fn in_saves(home: &Path, path: &Path) -> bool {
    let dir = |p: Option<&Path>| p.and_then(|p| p.canonicalize().ok());
    dir(path.parent()).is_some_and(|d| Some(d) == dir(Some(&home.join("saves"))))
}

/// Whether a save is the same coach's as the autosave and written no later:
/// everything in it is behind what the autosave holds.
fn comes_before(own: &Path, auto: &Path) -> bool {
    let (Ok(a), Ok(b)) = (read_meta(own), read_meta(auto)) else { return false };
    let coach = |m: &Value| m["career"].as_str().map(|c| c.split(", ").next().unwrap_or(c).to_string());
    // "YYYY-MM-DD HH:MM UTC" compares as text.
    coach(&a) == coach(&b) && a["written"].as_str() <= b["written"].as_str()
}

/// A save renamed on the Load page (every save is in the saves folder, so
/// its file name says which): the open career follows its own save, and
/// the screens' current file too.
pub fn on_rename(g: &mut Game, from: &Path, to: &Path) {
    if g.save_path.as_deref().and_then(Path::file_name) == from.file_name() && g.save_path.is_some() {
        g.save_path = Some(g.home.join("saves").join(to.file_name().unwrap_or_default()));
    }
    if let Some(s) = g.ours.as_mut().filter(|s| s.path.file_name() == from.file_name()) {
        s.path = g.home.join("saves").join(to.file_name().unwrap_or_default());
    }
    let own = g.world.as_ref().and_then(|w| w.career.as_ref()).is_some_and(|c| c.save_name == setup::save_name(from));
    if own && !is_autosave(to) {
        set_name(g, to);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autosave_names_are_the_autosaves_own() {
        assert!(is_autosave(Path::new("/x/saves/Autosave - Cain Smith.afmsave")));
        assert!(is_autosave(Path::new("/x/saves/Autosave.afmsave")));
        assert!(is_autosave(Path::new("autosave - Cain Smith - Alabama 2026")));
        assert!(!is_autosave(Path::new("/x/saves/Cain Smith - Alabama 2026.afmsave")));
        assert!(!is_autosave(Path::new("/x/saves/My autosave.afmsave")));
    }

    #[test]
    fn a_new_name_never_takes_a_file_that_is_there() {
        let home = std::env::temp_dir().join(format!("afm-career-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join("saves")).unwrap();
        assert_eq!(free_name(&home, "Cain Smith - Alabama 2026"), "Cain Smith - Alabama 2026");
        std::fs::write(path_of(&home, "Cain Smith - Alabama 2026"), b"x").unwrap();
        assert_eq!(free_name(&home, "Cain Smith - Alabama 2026"), "Cain Smith - Alabama 2026 (2)");
        std::fs::write(path_of(&home, "Cain Smith - Alabama 2026 (2)"), b"x").unwrap();
        assert_eq!(free_name(&home, "Cain Smith - Alabama 2026"), "Cain Smith - Alabama 2026 (3)");
        // A deleted career's autosave keeps its name.
        std::fs::write(path_of(&home, "Autosave - Dee Ray 2030"), b"x").unwrap();
        assert_eq!(free_name(&home, "Dee Ray 2030"), "Dee Ray 2030 (2)");
        // A coach called Autosave still gets a save of his own.
        assert_eq!(free_name(&home, "Autosave 2026"), "Career Autosave 2026");
        let _ = std::fs::remove_dir_all(&home);
    }
}
