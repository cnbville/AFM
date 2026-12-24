//! Your photos and logos through every way a save is loaded, copied,
//! renamed, written over and deleted: a tiny invented career, the game's
//! own commands and real files in a folder of its own.

use std::path::{Path, PathBuf};
use std::time::Duration;

use afm_engine::world::data::Division;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{World, WorldOptions};
use serde_json::{Value, json};

use super::{b64_encode, dir, index, store_photo};
use crate::Game;

fn you(name: &str) -> You {
    let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
    serde_json::from_value(json!({
        "name": name, "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap()
}

fn world(seed: u32, coach: &str) -> World {
    let mut w =
        World::empty(WorldOptions { seed, scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you(coach), job, 7);
    w
}

/// An empty game folder of the test's own.
fn home(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("afm-pictures-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// A new career with its own save, as the setup page leaves it.
fn career(home: &Path) -> (Game, PathBuf) {
    let mut g = Game::new(home.to_path_buf());
    g.world = Some(world(5, "Test Coach"));
    let own = save(&mut g, json!({ "new": true }));
    (g, own)
}

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

fn save(g: &mut Game, args: Value) -> PathBuf {
    PathBuf::from(ok(g, "save", args)["saved"].as_str().unwrap())
}

/// The game started again and this save loaded, on a thread with the room a
/// career's load needs when the engine is built without optimizing.
fn load(home: &Path, save: &Path) -> Game {
    let mut g = Game::new(home.to_path_buf());
    let args = json!({ "path": save.display().to_string() });
    std::thread::scope(|s| {
        let open = || drop(ok(&mut g, "load", args));
        std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, open).unwrap().join().unwrap();
    });
    g
}

/// Lets a due autosave write, and answers its file.
#[cfg(unix)]
fn autosave(g: &mut Game) -> PathBuf {
    g.autosave.every = Duration::ZERO;
    g.autosave.touch("day");
    let path = crate::autosave::path_for(g).unwrap();
    assert_eq!(ok(g, "autosave_tick", json!({}))["state"], "saving");
    for _ in 0..240 {
        let s = ok(g, "autosave_status", json!({}));
        if s["state"] != "saving" {
            assert_eq!(s["state"], "saved", "{s}");
            return path;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("the autosave did not end");
}

fn picture(mark: u8) -> Vec<u8> {
    let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
    b.push(mark);
    b
}

fn data(mark: u8) -> String {
    format!("data:image/png;base64,{}", b64_encode(&picture(mark)))
}

fn set_photo(g: &Game, id: u32, mark: u8) {
    store_photo(g, id, &data(mark), "key", None).unwrap();
}

fn set_logo(g: &mut Game, team: u32) {
    let svg = format!("data:image/svg+xml;base64,{}", b64_encode(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"));
    ok(g, "logos_own_set", json!({ "kind": "college", "id": team, "data": svg }));
}

/// The mark of the photo the game shows for him, read from its file.
fn photo(g: &Game, id: u32) -> Option<u8> {
    let m = index(g);
    let bytes = std::fs::read(dir(g).join("photos").join(m.get(&id.to_string())?["file"].as_str()?)).ok()?;
    bytes.last().copied()
}

fn logo(g: &Game, team: u32) -> bool {
    dir(g).join("logos").join(format!("college-{team}-1.svg")).exists()
        && super::read_json(&dir(g).join("logos").join("own.json"))[format!("college:{team}")].is_object()
}

/// The page keeps a head it drew, as it does within seconds of a career
/// opening: that alone made the old Save throw your photos away.
fn draw_a_head(g: &mut Game) {
    ok(g, "face_drawn_store", json!({ "id": 900, "key": "hs-2036", "data": data(0) }));
}

/// The loss Codex's face plan review found (2026-12-24).
#[cfg(unix)]
#[test]
fn saving_after_an_autosave_loads_keeps_your_pictures() {
    let h = home("autosave");
    let (mut g, own) = career(&h);
    set_photo(&g, 1, 11);
    set_logo(&mut g, 0);
    let auto = autosave(&mut g);
    // Set after the autosave was written: on disk, so never lost either.
    set_photo(&g, 2, 22);
    drop(g);

    let mut g = load(&h, &auto);
    assert_eq!((photo(&g, 1), photo(&g, 2), logo(&g, 0)), (Some(11), Some(22), true), "shown once it loads");
    draw_a_head(&mut g);
    assert_eq!(save(&mut g, json!({})), own);
    assert_eq!((photo(&g, 1), photo(&g, 2), logo(&g, 0)), (Some(11), Some(22), true), "after Save");
    // Set in a career opened from its autosave and closed without a save.
    drop(g);
    let g = load(&h, &auto);
    set_photo(&g, 3, 33);
    drop(g);
    let g = load(&h, &own);
    assert_eq!((photo(&g, 1), photo(&g, 3), logo(&g, 0)), (Some(11), Some(33), true));
    let _ = std::fs::remove_dir_all(&h);
}

/// Saving as a new name from an autosave takes the pictures along and
/// leaves the old save's where they are.
#[cfg(unix)]
#[test]
fn save_as_from_an_autosave_copies_your_pictures() {
    let h = home("save-as");
    let (mut g, own) = career(&h);
    set_photo(&g, 1, 11);
    let auto = autosave(&mut g);
    drop(g);
    let mut g = load(&h, &auto);
    draw_a_head(&mut g);
    save(&mut g, json!({ "name": "Second" }));
    assert_eq!(photo(&g, 1), Some(11));
    // Each save has its own from then on.
    set_photo(&g, 1, 12);
    drop(g);
    assert_eq!(photo(&load(&h, &own), 1), Some(11));
    assert_eq!(photo(&load(&h, &h.join("saves/Second.afmsave")), 1), Some(12));
    let _ = std::fs::remove_dir_all(&h);
}

/// Pictures the old game left beside an autosave (they were set there after
/// it loaded with none) join the career's own when it opens again: the
/// newer picture shows where both have one.
#[cfg(unix)]
#[test]
fn pictures_left_beside_an_autosave_come_home() {
    let h = home("left");
    let (mut g, own) = career(&h);
    set_photo(&g, 1, 11);
    set_photo(&g, 2, 21);
    set_logo(&mut g, 0);
    let auto = autosave(&mut g);
    std::thread::sleep(Duration::from_millis(1100));
    let left = auto.with_extension("faces");
    std::fs::create_dir_all(left.join("photos")).unwrap();
    std::fs::write(left.join("photos/2-9.png"), picture(22)).unwrap();
    std::fs::write(left.join("photos/3-9.png"), picture(33)).unwrap();
    std::fs::write(
        left.join("photos.json"),
        json!({ "2": { "file": "2-9.png", "mode": "photo", "batch": 1 }, "3": { "file": "3-9.png", "mode": "photo" } })
            .to_string(),
    )
    .unwrap();
    std::fs::create_dir_all(left.join("logos")).unwrap();
    std::fs::write(left.join("logos/college-4-1.svg"), b"<svg/>").unwrap();
    std::fs::write(left.join("logos/own.json"), json!({ "college:4": { "file": "college-4-1.svg" } }).to_string())
        .unwrap();
    drop(g);
    for save in [&auto, &own] {
        let g = load(&h, save);
        assert_eq!((photo(&g, 1), photo(&g, 2), photo(&g, 3)), (Some(11), Some(22), Some(33)));
        assert!(logo(&g, 0) && logo(&g, 4));
    }
    assert!(!left.exists(), "one home for a career's pictures");
    let _ = std::fs::remove_dir_all(&h);
}

/// A career's save renamed or deleted: its autosave still has the pictures.
#[cfg(unix)]
#[test]
fn an_autosave_keeps_its_pictures_when_the_save_goes() {
    let h = home("goes");
    let (mut g, own) = career(&h);
    set_photo(&g, 1, 11);
    let auto = autosave(&mut g);
    let renamed = ok(&mut g, "rename_save", json!({ "path": own.display().to_string(), "name": "Renamed" }));
    let renamed = PathBuf::from(renamed["path"].as_str().unwrap());
    assert_eq!(photo(&g, 1), Some(11), "the open career follows its save");
    drop(g);
    assert_eq!(photo(&load(&h, &renamed), 1), Some(11));
    let mut g = load(&h, &auto);
    assert_eq!(photo(&g, 1), Some(11), "the autosave from before the rename");
    draw_a_head(&mut g);
    // Saved under its old name again, then that save deleted.
    assert_eq!(save(&mut g, json!({})), own);
    assert_eq!(photo(&g, 1), Some(11));
    drop(g);
    let mut g = Game::new(h.clone());
    ok(&mut g, "delete_save", json!({ "path": own.display().to_string() }));
    let mut g = load(&h, &auto);
    assert_eq!(photo(&g, 1), Some(11), "the autosave of a deleted save");
    save(&mut g, json!({}));
    assert_eq!(photo(&g, 1), Some(11));

    // An autosave renamed to a save of your own takes them along.
    let kept = ok(&mut g, "rename_save", json!({ "path": auto.display().to_string(), "name": "Kept" }));
    let kept = PathBuf::from(kept["path"].as_str().unwrap());
    drop(g);
    let mut g = load(&h, &kept);
    assert_eq!(photo(&g, 1), Some(11));
    // Every save of the career gone: so are its pictures.
    for s in [&own, &kept, &renamed] {
        g.save_path = None;
        g.world = None;
        ok(&mut g, "delete_save", json!({ "path": s.display().to_string() }));
    }
    let left: Vec<PathBuf> = std::fs::read_dir(h.join("saves")).unwrap().flatten().map(|e| e.path()).collect();
    assert!(left.iter().all(|p| p.extension().is_none_or(|x| x != "faces")), "{left:?}");
    let _ = std::fs::remove_dir_all(&h);
}

/// The open career's save deleted on the Load page, then saved again.
#[test]
fn deleting_the_open_careers_save_keeps_what_is_open() {
    let h = home("open");
    let (mut g, own) = career(&h);
    set_photo(&g, 1, 11);
    ok(&mut g, "delete_save", json!({ "path": own.display().to_string() }));
    assert_eq!(photo(&g, 1), Some(11));
    assert_eq!(save(&mut g, json!({})), own);
    drop(g);
    assert_eq!(photo(&load(&h, &own), 1), Some(11));
    let _ = std::fs::remove_dir_all(&h);
}

/// One file under two spellings of its path (a linked folder; on a Mac also
/// letter case): Save must not clear the folder it copies from.
#[cfg(unix)]
#[test]
fn a_save_reached_by_another_path_keeps_its_pictures() {
    let real = home("real");
    let link = home("link");
    let _ = std::fs::remove_file(&link);
    std::fs::create_dir_all(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let (g, own) = career(&link);
    set_photo(&g, 1, 11);
    drop(g);
    let mut g = load(&link, &own.canonicalize().unwrap());
    save(&mut g, json!({}));
    assert_eq!(photo(&g, 1), Some(11));
    let _ = std::fs::remove_file(&link);
    let _ = std::fs::remove_dir_all(&real);
}

/// Written over another save: the same career's older save adds the
/// pictures only it had; another world's pictures never show on your men.
#[test]
fn a_save_written_over_keeps_only_its_own_worlds_pictures() {
    let h = home("over");
    let (mut g, _) = career(&h);
    set_photo(&g, 1, 11);
    set_photo(&g, 2, 21);
    let second = save(&mut g, json!({ "name": "Second" }));
    set_photo(&g, 2, 22);
    set_photo(&g, 3, 33);
    save(&mut g, json!({ "name": "Third" }));
    set_photo(&g, 2, 23);
    set_photo(&g, 4, 44);
    drop(g);
    let mut g = load(&h, &second);
    assert_eq!(photo(&g, 4), None);
    save(&mut g, json!({ "name": "Third", "confirmed": true }));
    assert_eq!((photo(&g, 1), photo(&g, 2)), (Some(11), Some(22)), "the open career's own win");
    assert_eq!((photo(&g, 3), photo(&g, 4)), (Some(33), Some(44)), "the ones only the old save had stay");
    drop(g);

    for with_pictures in [false, true] {
        let mut other = Game::new(h.clone());
        other.world = Some(world(6, "Other Coach"));
        save(&mut other, json!({ "new": true }));
        if with_pictures {
            set_photo(&other, 9, 99);
        }
        let over = if with_pictures { "Third" } else { "Second" };
        save(&mut other, json!({ "name": over, "confirmed": true }));
        assert_eq!((photo(&other, 1), photo(&other, 9)), (None, with_pictures.then_some(99)));
    }
    let _ = std::fs::remove_dir_all(&h);
}

/// A career with no save of its own yet: its autosave carries a copy.
#[cfg(unix)]
#[test]
fn a_career_never_saved_has_its_pictures_in_its_autosave() {
    let h = home("never");
    let mut g = Game::new(h.clone());
    g.world = Some(world(5, "Test Coach"));
    set_photo(&g, 1, 11);
    set_logo(&mut g, 0);
    let auto = autosave(&mut g);
    assert_eq!(photo(&g, 1), Some(11), "a copy, never a move");
    drop(g);
    let mut g = load(&h, &auto);
    assert!(photo(&g, 1) == Some(11) && logo(&g, 0));
    let own = save(&mut g, json!({ "name": "Mine" }));
    drop(g);
    let g = load(&h, &own);
    assert!(photo(&g, 1) == Some(11) && logo(&g, 0));
    let _ = std::fs::remove_dir_all(&h);
}

/// "Open a save file" from another folder: the pictures beside it come along
/// to the save made here, straight or by way of the autosave.
#[cfg(unix)]
#[test]
fn a_save_opened_from_elsewhere_brings_its_pictures() {
    let (away, h) = (home("away"), home("here"));
    let (g, own) = career(&away);
    set_photo(&g, 1, 11);
    drop(g);
    let mut g = load(&h, &own);
    assert_eq!(photo(&g, 1), Some(11));
    let auto = autosave(&mut g);
    assert!(auto.starts_with(&h));
    let here = save(&mut g, json!({}));
    assert!(here.starts_with(&h) && photo(&g, 1) == Some(11));
    drop(g);
    ok(&mut Game::new(h.clone()), "delete_save", json!({ "path": here.display().to_string() }));
    let mut g = load(&h, &auto);
    assert_eq!(photo(&g, 1), Some(11));
    save(&mut g, json!({}));
    assert_eq!(photo(&g, 1), Some(11));
    let _ = (std::fs::remove_dir_all(&away), std::fs::remove_dir_all(&h));
}

/// The same from an autosave in another folder, under a name another career
/// here has: its own pictures come along, and the other career's stay.
#[cfg(unix)]
#[test]
fn an_autosave_opened_from_elsewhere_keeps_the_careers_apart() {
    let (away, h) = (home("away-auto"), home("here-auto"));
    let (g, mine) = career(&h);
    set_photo(&g, 1, 11);
    drop(g);
    let (mut g, theirs) = career(&away);
    assert_eq!(theirs.file_name(), mine.file_name());
    set_photo(&g, 1, 99);
    let auto = autosave(&mut g);
    drop(g);
    // The autosave alone on the way: a copy with its pictures beside it.
    let sent = away.join("sent").join(auto.file_name().unwrap());
    std::fs::create_dir_all(sent.parent().unwrap()).unwrap();
    std::fs::copy(&auto, &sent).unwrap();
    super::copy_dir(&super::folder_for(&theirs), &super::folder_for(&sent), true).unwrap();
    // Opened twice, with nothing saved the first time: they are still there.
    assert_eq!(photo(&load(&h, &sent), 1), Some(99));
    let mut g = load(&h, &sent);
    assert_eq!(photo(&g, 1), Some(99));
    let by_auto = autosave(&mut g);
    let here = save(&mut g, json!({}));
    assert_ne!(here, mine);
    assert_eq!(photo(&g, 1), Some(99));
    drop(g);
    assert_eq!(photo(&load(&h, &by_auto), 1), Some(99));
    assert_eq!(photo(&load(&h, &mine), 1), Some(11));
    let _ = (std::fs::remove_dir_all(&away), std::fs::remove_dir_all(&h));
}

/// A save that can't be written changes no picture.
#[cfg(unix)]
#[test]
fn a_failed_save_leaves_your_pictures() {
    let h = home("failed");
    let (mut g, _) = career(&h);
    set_photo(&g, 1, 11);
    // A folder where the file would be written.
    std::fs::create_dir_all(h.join("saves/Blocked.partial")).unwrap();
    assert!(g.call("save", &json!({ "name": "Blocked" })).is_err());
    assert_eq!(photo(&g, 1), Some(11));
    let left: Vec<PathBuf> = std::fs::read_dir(h.join("saves")).unwrap().flatten().map(|e| e.path()).collect();
    // Only the career's own: no half-made copy.
    assert_eq!(left.iter().filter(|p| p.to_string_lossy().contains(".faces")).count(), 1, "{left:?}");
    let _ = std::fs::remove_dir_all(&h);
}
