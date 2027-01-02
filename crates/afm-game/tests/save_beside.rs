//! A save by hand is written beside the game (2027-01-02, Cain: saving "just
//! makes me unable to do anything for 2 minutes"): the file is the career at
//! the moment of the press whatever is done meanwhile, a save that fails or
//! is taken over leaves the old file whole, and what closes the career waits
//! until the file is there. A tiny invented career and real files.

#![cfg(unix)]

use std::path::{Path, PathBuf};

use afm_engine::world::data::Division;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{World, WorldOptions};
use afm_game::Game;
use serde_json::{Value, json};

fn you(name: &str) -> You {
    serde_json::from_value(json!({
        "name": name, "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "ability": afm_engine::world::ten::Ability::all(12.0), "contacts": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 }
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

fn open(g: &mut Game, save: &Path) {
    ok(g, "load", json!({ "path": save.display().to_string() }));
}

/// Runs a test in an empty game folder, on a thread with the room a career's
/// load needs when the engine is built without optimizing.
fn in_home(tag: &str, test: fn(&Path)) {
    let home = std::env::temp_dir().join(format!("afm-save-beside-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let at = home.clone();
    std::thread::Builder::new().stack_size(64 << 20).spawn(move || test(&at)).unwrap().join().unwrap();
    let _ = std::fs::remove_dir_all(&home);
}

/// Save as the sidebar presses it: answers at once.
fn press(g: &mut Game, mut args: Value) -> String {
    args["background"] = json!(true);
    let r = ok(g, "save", args);
    assert_eq!(r["saving"], true, "{r}");
    r["name"].as_str().unwrap().to_string()
}

fn finish(g: &mut Game) {
    let s = ok(g, "save_finish", json!({}));
    assert_eq!((&s["state"], &s["hand"]), (&json!("saved"), &json!(true)), "{s}");
}

/// Every store of a save, as prints.
fn stores(save: &Path) -> Vec<(&'static str, String)> {
    afm_engine::world::wlog::why::fingerprints(&afm_engine::save::open_world(save).unwrap())
}

fn news(g: &Game) -> usize {
    g.world.as_ref().unwrap().news.len()
}

/// A change to the career that a save would hold.
fn change(g: &mut Game, name: &str) {
    g.world.as_mut().unwrap().career.as_mut().unwrap().you.name = name.to_string();
}

fn coach(save: &Path) -> String {
    afm_engine::save::open_world(save).unwrap().career.unwrap().you.name
}

/// Nothing half-written or set aside is left in the saves folder.
fn tidy(home: &Path) {
    for e in std::fs::read_dir(home.join("saves")).unwrap().flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        assert!(!n.contains(".partial") && !n.contains(".saving.") && !n.contains(".staged"), "{n} is left");
    }
}

#[test]
fn the_file_is_the_career_at_the_press() {
    in_home("moment", |home| {
        let (mut g, own) = career(home, "Pat Own");
        saved(&mut g, json!({}));
        let (whole, had) = (stores(&own), news(&g));
        press(&mut g, json!({}));
        // Play on at once.
        change(&mut g, "Pat Later");
        finish(&mut g);
        assert_eq!(stores(&own), whole, "the save by the copy holds what a save in the game holds");
        assert_eq!(news(&g), had);
        // The next one has the change, and Save knows the file as its own.
        press(&mut g, json!({}));
        finish(&mut g);
        assert_eq!(coach(&own), "Pat Later");
        saved(&mut g, json!({}));
        tidy(home);
    });
}

#[test]
fn pressed_again_it_starts_over_with_everything() {
    in_home("again", |home| {
        let (mut g, own) = career(home, "Pat Own");
        press(&mut g, json!({}));
        change(&mut g, "Pat Later");
        press(&mut g, json!({}));
        finish(&mut g);
        assert_eq!(coach(&own), "Pat Later");
        tidy(home);
    });
}

#[test]
fn one_that_fails_says_so_and_leaves_the_old_save() {
    in_home("fails", |home| {
        let (mut g, own) = career(home, "Pat Own");
        let before = std::fs::read(&own).unwrap();
        // Nothing can be written where the half-written file goes.
        std::fs::create_dir(own.with_extension("partial")).unwrap();
        press(&mut g, json!({}));
        let e = g.call("save_finish", &json!({})).unwrap_err();
        assert!(
            e.starts_with("Your career could not be saved.") && e.contains("Your last save is still there."),
            "{e}"
        );
        // Asked again a moment later it is still the answer.
        assert_eq!(g.call("save_finish", &json!({})).unwrap_err(), e);
        assert_eq!(std::fs::read(&own).unwrap(), before);
        let s = ok(&mut g, "autosave_status", json!({}));
        assert_eq!((&s["state"], &s["hand"]), (&json!("failed"), &json!(true)), "{s}");
        assert!(g.autosave.owed());
        // And the next one goes through.
        std::fs::remove_dir(own.with_extension("partial")).unwrap();
        change(&mut g, "Pat Later");
        press(&mut g, json!({}));
        finish(&mut g);
        assert_eq!(coach(&own), "Pat Later");
        tidy(home);
    });
}

#[test]
fn a_save_as_takes_the_name_once_it_is_written() {
    in_home("as", |home| {
        let (mut g, own) = career(home, "Pat Own");
        let old = own.file_stem().unwrap().to_string_lossy().to_string();
        let note = json!({ "text": "before" });
        ok(&mut g, "notebook_add", note);
        assert_eq!(press(&mut g, json!({ "name": "Second" })), "Second");
        // Written in the same breath: it goes with the new save.
        ok(&mut g, "notebook_add", json!({ "text": "meanwhile" }));
        finish(&mut g);
        assert_eq!(ok(&mut g, "status", json!({}))["save_name"], "Second");
        let second = own.with_file_name("Second.afmsave");
        for p in [&second, &own] {
            assert!(p.exists(), "{}", p.display());
        }
        let notes = std::fs::read_to_string(second.with_extension("afmnotes")).unwrap();
        assert!(notes.contains("before") && notes.contains("meanwhile"), "{notes}");
        assert_eq!(afm_engine::save::open_world(&second).unwrap().career.unwrap().save_name, "Second");
        assert_eq!(afm_engine::save::open_world(&own).unwrap().career.unwrap().save_name, old);
        tidy(home);
    });
}

#[test]
fn closing_the_career_waits_for_it() {
    in_home("close", |home| {
        let (_, other) = career(home, "Lee Other");
        let (mut g, own) = career(home, "Pat Own");
        change(&mut g, "Pat Later");
        press(&mut g, json!({}));
        ok(&mut g, "load", json!({ "path": other.display().to_string() }));
        assert_eq!(coach(&own), "Pat Later");
        // Saved at once after it ("Save and close"): whole when it answers.
        press(&mut g, json!({}));
        change(&mut g, "Lee Later");
        assert_eq!(saved(&mut g, json!({})), other);
        assert_eq!(coach(&other), "Lee Later");
        tidy(home);
    });
}

#[test]
fn the_file_is_finished_even_if_the_game_ends_first() {
    in_home("ends", |home| {
        let (mut g, own) = career(home, "Pat Own");
        change(&mut g, "Pat Later");
        press(&mut g, json!({}));
        // The game is gone without a word: only the copy is left.
        std::mem::forget(g);
        for _ in 0..400 {
            if !own.with_extension("partial").exists() && coach(&own) == "Pat Later" {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        panic!("the copy never finished the file");
    });
}
