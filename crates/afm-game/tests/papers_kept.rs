//! Your notebook and depth chart plan through every way a save is loaded,
//! copied, renamed, written over and deleted (`papers.rs`): a tiny invented
//! career, the game's own commands and real files in a folder of its own.

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::time::Duration;

use afm_engine::world::data::Division;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{World, WorldOptions};
use afm_game::Game;
use serde_json::{Value, json};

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

fn world(coach: &str) -> World {
    let mut w =
        World::empty(WorldOptions { seed: 5, scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you(coach), job, 7);
    w
}

/// A new career with its own save, as the setup page leaves it.
fn career(home: &Path, coach: &str) -> (Game, PathBuf) {
    let mut g = Game::new(home.to_path_buf());
    g.world = Some(world(coach));
    let own = saved(&mut g, json!({ "new": true }));
    (g, own)
}

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

fn saved(g: &mut Game, args: Value) -> PathBuf {
    PathBuf::from(ok(g, "save", args)["saved"].as_str().unwrap())
}

/// The game started again with this save loaded.
fn loaded(home: &Path, save: &Path) -> Game {
    let mut g = Game::new(home.to_path_buf());
    ok(&mut g, "load", json!({ "path": save.display().to_string() }));
    g
}

/// A due autosave, written.
fn autosave(g: &mut Game) -> PathBuf {
    g.autosave.every = Duration::ZERO;
    g.autosave.touch("day");
    let path = afm_game::autosave::path_for(g).unwrap();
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

/// Runs a test in an empty game folder, on a thread with the room a career's
/// load needs when the engine is built without optimizing.
fn in_home(tag: &str, test: fn(&Path)) {
    let home = std::env::temp_dir().join(format!("afm-save-kept-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let at = home.clone();
    std::thread::Builder::new().stack_size(64 << 20).spawn(move || test(&at)).unwrap().join().unwrap();
    let _ = std::fs::remove_dir_all(&home);
}

fn note(g: &mut Game, text: &str) {
    ok(g, "notebook_add", json!({ "text": text }));
}

/// The notes the game shows, oldest first.
fn notes(g: &mut Game) -> Vec<String> {
    let v = ok(g, "notebook", json!({}));
    v["notes"].as_array().unwrap().iter().rev().map(|n| n["text"].as_str().unwrap().to_string()).collect()
}

/// A position planned for next fall (an open spot is a plan too).
fn plan(g: &mut Game, pos: &str) {
    ok(g, "sb_plan_pos_put", json!({ "pos": pos, "offset": 1, "ids": [] }));
}

/// The positions planned in the open career's file.
fn planned(g: &Game) -> Vec<String> {
    let plan = afm_game::depth_plan::read(&afm_game::papers::file(g, &afm_game::depth_plan::KIND));
    plan.years.values().flat_map(|y| y.keys().cloned()).collect()
}

fn notes_file(save: &Path) -> PathBuf {
    save.with_extension("afmnotes")
}

fn plan_file(save: &Path) -> PathBuf {
    save.with_extension("afmplan")
}

/// A note made on the same day by hand, in a file as an older AFM wrote it.
fn old_file(path: &Path, texts: &[&str]) {
    let notes: Vec<Value> =
        texts.iter().enumerate().map(|(i, t)| json!({ "id": i, "text": t, "made": "Mon 5 Jan 2037" })).collect();
    std::fs::write(path, json!({ "version": 1, "next": texts.len(), "notes": notes }).to_string()).unwrap();
}

/// The loss: load the autosave, press Save, and what you wrote since the
/// autosave was gone.
#[test]
fn notes_after_an_autosave_live_through_loading_it_and_saving() {
    in_home("autosave", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        note(&mut g, "before");
        plan(&mut g, "QB");
        let auto = autosave(&mut g);
        note(&mut g, "after");
        plan(&mut g, "RB");
        drop(g);

        let mut g = loaded(home, &auto);
        assert_eq!(notes(&mut g), ["before", "after"]);
        assert_eq!(planned(&g), ["QB", "RB"]);
        note(&mut g, "from the autosave");
        plan(&mut g, "TE");
        // Closed without saving: a note is kept the moment it is written.
        drop(g);
        let mut g = loaded(home, &own);
        assert_eq!(notes(&mut g), ["before", "after", "from the autosave"]);
        // An autosave after it, then Save from that autosave.
        let auto = autosave(&mut g);
        note(&mut g, "last");
        drop(g);
        let mut g = loaded(home, &auto);
        assert_eq!(saved(&mut g, json!({})), own);
        drop(g);
        let mut g = loaded(home, &own);
        assert_eq!(notes(&mut g), ["before", "after", "from the autosave", "last"]);
        assert_eq!(planned(&g), ["QB", "RB", "TE"]);
    });
}

/// A note deleted or a plan given back after the autosave stays that way.
#[test]
fn what_you_deleted_after_an_autosave_stays_deleted() {
    in_home("deleted", |home| {
        let (mut g, _) = career(home, "Pat Mine");
        note(&mut g, "keep");
        note(&mut g, "drop");
        plan(&mut g, "QB");
        let auto = autosave(&mut g);
        ok(&mut g, "notebook_edit", json!({ "id": 1, "delete": true }));
        ok(&mut g, "sb_plan_pos_put", json!({ "pos": "QB", "offset": 1, "reset": true }));
        drop(g);
        let mut g = loaded(home, &auto);
        assert_eq!(notes(&mut g), ["keep"]);
        assert!(planned(&g).is_empty());
    });
}

/// A fall that has come is still ahead in an earlier save of the career.
#[test]
fn a_plan_for_a_fall_that_has_come_stays_in_the_file() {
    in_home("falls", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        std::fs::write(plan_file(&own), r#"{ "version": 1, "years": { "2030": { "QB": [7] } } }"#).unwrap();
        plan(&mut g, "RB");
        assert_eq!(planned(&g), ["QB", "RB"]);
    });
}

#[test]
fn deleting_the_save_you_are_playing_leaves_your_notes() {
    in_home("delete-open", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        note(&mut g, "mine");
        plan(&mut g, "QB");
        let at = json!({ "path": own.display().to_string() });
        ok(&mut g, "delete_save", at.clone());
        assert_eq!(notes(&mut g), ["mine"]);
        assert_eq!(planned(&g), ["QB"]);
        note(&mut g, "more");
        assert_eq!(saved(&mut g, json!({})), own);
        drop(g);
        let mut g = loaded(home, &own);
        assert_eq!(notes(&mut g), ["mine", "more"]);
        // Deleted, then saved as another: nothing is left under the old name.
        ok(&mut g, "delete_save", at);
        let other = saved(&mut g, json!({ "name": "Other" }));
        assert!(!notes_file(&own).exists() && !plan_file(&own).exists());
        assert_eq!(notes(&mut g), ["mine", "more"]);
        assert!(notes_file(&other).exists() && plan_file(&other).exists());
    });
}

#[test]
fn deleting_a_save_leaves_the_notes_its_autosave_needs() {
    in_home("delete-auto", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        note(&mut g, "one");
        let auto = autosave(&mut g);
        note(&mut g, "two");
        drop(g);
        let mut g = Game::new(home.to_path_buf());
        ok(&mut g, "delete_save", json!({ "path": own.display().to_string() }));
        drop(g);
        let mut g = loaded(home, &auto);
        assert_eq!(notes(&mut g), ["one", "two"]);
        drop(g);
        // With the autosave gone too, nothing of them is left.
        let mut g = Game::new(home.to_path_buf());
        ok(&mut g, "delete_save", json!({ "path": auto.display().to_string() }));
        assert!(!notes_file(&own).exists() && !notes_file(&auto).exists());
    });
}

/// An older AFM deleted the notes with the save: the autosave's copy is all
/// there is.
#[test]
fn the_autosaves_copy_is_used_when_the_careers_own_is_gone() {
    in_home("copy", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        note(&mut g, "one");
        plan(&mut g, "QB");
        let auto = autosave(&mut g);
        drop(g);
        for f in [own.clone(), notes_file(&own), plan_file(&own)] {
            std::fs::remove_file(f).unwrap();
        }
        let mut g = loaded(home, &auto);
        assert_eq!(notes(&mut g), ["one"]);
        assert_eq!(planned(&g), ["QB"]);
    });
}

#[test]
fn save_as_copies_them_and_each_save_goes_its_own_way() {
    in_home("save-as", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        note(&mut g, "both");
        plan(&mut g, "QB");
        let second = saved(&mut g, json!({ "name": "Second" }));
        note(&mut g, "second only");
        plan(&mut g, "RB");
        drop(g);
        let mut g = loaded(home, &own);
        assert_eq!(notes(&mut g), ["both"]);
        assert_eq!(planned(&g), ["QB"]);
        note(&mut g, "first only");
        // From an autosave: the save it is named for keeps its own.
        let auto = autosave(&mut g);
        note(&mut g, "later");
        drop(g);
        let mut g = loaded(home, &auto);
        let third = saved(&mut g, json!({ "name": "Third" }));
        note(&mut g, "third only");
        for (save, has) in [
            (&own, vec!["both", "first only", "later"]),
            (&second, vec!["both", "second only"]),
            (&third, vec!["both", "first only", "later", "third only"]),
        ] {
            assert_eq!(notes(&mut loaded(home, save)), has);
        }
        // The same file under another spelling is no copy.
        let odd = home.join("saves").join("..").join("saves").join("Third.afmsave");
        let mut g = loaded(home, &odd);
        saved(&mut g, json!({}));
        assert_eq!(notes(&mut g).len(), 4);
    });
}

#[test]
fn a_copy_that_fails_saves_nothing() {
    in_home("fails", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        note(&mut g, "mine");
        let (_, other) = career(&home.join("x"), "Pat Mine");
        let there = home.join("saves").join("Second.afmsave");
        std::fs::copy(other, &there).unwrap();
        old_file(&notes_file(&there), &["older"]);
        let before = std::fs::read(&there).unwrap();
        // Something in the way of the copy.
        std::fs::create_dir_all(home.join("saves").join("Second.afmnotes.staged")).unwrap();
        let e = g.call("save", &json!({ "name": "Second", "confirmed": true })).unwrap_err();
        assert!(e.contains("nothing was saved"), "{e}");
        assert_eq!(std::fs::read(&there).unwrap(), before);
        assert_eq!(notes(&mut loaded(home, &there)), ["older"]);
        // The career is still its own save's.
        note(&mut g, "more");
        assert_eq!(saved(&mut g, json!({})), own);
        assert_eq!(notes(&mut loaded(home, &own)), ["mine", "more"]);
    });
}

#[test]
fn a_renamed_save_keeps_them_and_so_does_its_autosave() {
    in_home("rename", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        note(&mut g, "one");
        plan(&mut g, "QB");
        let auto = autosave(&mut g);
        note(&mut g, "two");
        let to = |p: &Path, n: &str| json!({ "path": p.display().to_string(), "name": n });
        ok(&mut g, "rename_save", to(&own, "New name"));
        let new = own.with_file_name("New name.afmsave");
        note(&mut g, "three");
        drop(g);
        let mut g = loaded(home, &new);
        assert_eq!(notes(&mut g), ["one", "two", "three"]);
        assert_eq!(planned(&g), ["QB"]);
        drop(g);
        assert_eq!(notes(&mut loaded(home, &auto)), ["one", "two"]);
        // The autosave made a save of its own takes them; nothing is left
        // under the old names.
        let mut g = Game::new(home.to_path_buf());
        ok(&mut g, "rename_save", to(&auto, "From autosave"));
        let kept = auto.with_file_name("From autosave.afmsave");
        assert_eq!(notes(&mut loaded(home, &kept)), ["one", "two"]);
        assert!(!notes_file(&own).exists() && !notes_file(&auto).exists() && !plan_file(&auto).exists());
        // Renamed outside the game: they are found under its last name.
        let mut g = loaded(home, &kept);
        let last = saved(&mut g, json!({ "name": "Last" }));
        drop(g);
        let moved = own.with_file_name("Moved.afmsave");
        std::fs::rename(&last, &moved).unwrap();
        assert_eq!(notes(&mut loaded(home, &moved)), ["one", "two"]);
    });
}

/// Files as AFM left them until now: a full copy beside the autosave, with
/// what was written while that autosave was open.
#[test]
fn notes_an_older_version_left_beside_the_autosave_join_yours() {
    in_home("older", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        let auto = autosave(&mut g);
        drop(g);
        old_file(&notes_file(&own), &["one", "after the autosave"]);
        old_file(&notes_file(&auto), &["one", "in the autosave"]);
        for _ in 0..2 {
            let mut g = loaded(home, &auto);
            assert_eq!(notes(&mut g), ["one", "after the autosave", "in the autosave"]);
        }
        // The career's own save opened first: its next autosave brings them.
        old_file(&notes_file(&own), &["one"]);
        old_file(&notes_file(&auto), &["one", "in the autosave"]);
        let mut g = loaded(home, &own);
        assert_eq!(notes(&mut g), ["one"]);
        autosave(&mut g);
        assert_eq!(notes(&mut g), ["one", "in the autosave"]);
    });
}

#[test]
fn another_career_over_the_save_never_mixes_the_two() {
    in_home("others", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        note(&mut g, "Pat's");
        plan(&mut g, "QB");
        let auto = autosave(&mut g);
        note(&mut g, "Pat's later one");
        drop(g);
        let (mut g, lee) = career(home, "Lee Other");
        assert_ne!(lee, own);
        assert_eq!(notes(&mut g), Vec::<String>::new(), "a new career starts with none");
        note(&mut g, "Lee's");
        let name = own.file_stem().unwrap().to_string_lossy().to_string();
        assert!(g.call("save", &json!({ "name": name })).is_err());
        saved(&mut g, json!({ "name": name, "confirmed": true }));
        note(&mut g, "Lee's later one");
        drop(g);
        // Pat's autosave still has Pat's notes, all of them, and Lee's save Lee's.
        let mut g = loaded(home, &auto);
        assert_eq!(notes(&mut g), ["Pat's", "Pat's later one"]);
        assert_eq!(planned(&g), ["QB"]);
        note(&mut g, "Pat again");
        drop(g);
        let mut g = loaded(home, &own);
        assert_eq!(notes(&mut g), ["Lee's", "Lee's later one"]);
        assert!(planned(&g).is_empty());
        drop(g);
        // Lee's save deleted: Lee's notes go, Pat's stay.
        let mut g = Game::new(home.to_path_buf());
        ok(&mut g, "delete_save", json!({ "path": own.display().to_string() }));
        assert!(!notes_file(&own).exists());
        assert_eq!(notes(&mut loaded(home, &auto)), ["Pat's", "Pat's later one", "Pat again"]);
    });
}

#[test]
fn a_save_opened_from_another_folder_keeps_its_notes_through_its_autosave() {
    in_home("elsewhere", |home| {
        let (mut g, theirs) = career(&home.join("other"), "Pat Mine");
        note(&mut g, "one");
        drop(g);
        let game = home.join("game");
        let mut g = loaded(&game, &theirs);
        assert_eq!(notes(&mut g), ["one"]);
        let auto = autosave(&mut g);
        note(&mut g, "two");
        drop(g);
        let mut g = loaded(&game, &auto);
        assert_eq!(notes(&mut g), ["one", "two"]);
        let own = saved(&mut g, json!({}));
        assert_eq!(notes(&mut loaded(&game, &own)), ["one", "two"]);
        assert_eq!(notes(&mut loaded(home, &theirs)), ["one", "two"]);
    });
}
