//! A save is never written over without asking, and a career never lost to a
//! file that won't open (PR 1453's leftovers, 2026-12-24): a tiny invented
//! career, the game's own commands and real files in a folder of its own.

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::time::Duration;

use afm_engine::world::data::Division;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{World, WorldOptions};
use afm_game::Game;
use afm_game::host::Host;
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

/// The question a save asks instead of writing over a file.
fn asked(g: &mut Game, args: Value) -> Value {
    let e = g.call("save", &args).unwrap_err();
    let v: Value = serde_json::from_str(&e).unwrap_or_else(|_| panic!("not a question: {e}"));
    v["confirm"].clone()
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

/// The coach in a save's header.
fn coach_in(save: &Path) -> String {
    let m = afm_game::files::read_meta(save).unwrap();
    m["career"].as_str().unwrap().split(", ").next().unwrap().to_string()
}

/// A save as if written at `written` ("YYYY-MM-DD HH:MM UTC").
fn write_at(g: &Game, to: &Path, written: &str) {
    afm_engine::save::write_world(g.world.as_ref().unwrap(), to, "test", written, None).unwrap();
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

#[test]
fn a_save_opened_from_elsewhere_never_takes_another_careers_file() {
    in_home("elsewhere", |home| {
        // Another career's save, opened from a folder outside the saves,
        // under the name one of yours has.
        let (_, mine) = career(&home.join("game"), "Pat Mine");
        let (_, theirs) = career(&home.join("other"), "Lee Other");
        let name = mine.file_stem().unwrap().to_string_lossy().to_string();
        let outside = home.join("Downloads").join(format!("{name}.afmsave"));
        std::fs::create_dir_all(outside.parent().unwrap()).unwrap();
        std::fs::copy(&theirs, &outside).unwrap();
        let before = std::fs::read(&mine).unwrap();

        let mut g = Game::new(home.join("game"));
        open(&mut g, &outside);
        assert_eq!(ok(&mut g, "status", json!({}))["save_name"], format!("{name} (2)"));
        // Its autosave and Save both keep clear of yours.
        assert_eq!(autosave(&mut g).file_stem().unwrap().to_string_lossy(), format!("Autosave - {name} (2)"));
        let to = saved(&mut g, json!({}));
        assert_eq!(to.file_stem().unwrap().to_string_lossy(), format!("{name} (2)"));
        assert_eq!(coach_in(&to), "Lee Other");
        assert_eq!(std::fs::read(&mine).unwrap(), before, "your save was written over");
        // From then on it is the career's own, written without a question.
        assert_eq!(saved(&mut g, json!({})), to);

        // A name nobody has is kept as it is.
        let alone = outside.with_file_name("Lee alone.afmsave");
        std::fs::copy(&theirs, &alone).unwrap();
        open(&mut g, &alone);
        assert_eq!(saved(&mut g, json!({})).file_stem().unwrap(), "Lee alone");
    });
}

#[test]
fn save_as_asks_before_it_replaces_another_save() {
    in_home("replace", |home| {
        let (_, other) = career(home, "Lee Other");
        let (mut g, own) = career(home, "Pat Mine");
        let name = other.file_stem().unwrap().to_string_lossy().to_string();
        let q = asked(&mut g, json!({ "name": name }));
        assert_eq!(q["title"], format!("Replace \"{name}\"?"), "{q}");
        assert!(q["what"].as_str().unwrap().contains("Lee Other"), "{q}");
        assert_eq!(coach_in(&other), "Lee Other");
        // Nothing changed: Save still writes the career's own save.
        assert_eq!(saved(&mut g, json!({})), own);
        // With your yes it is replaced, and is this career's from then on.
        assert_eq!(saved(&mut g, json!({ "name": name, "confirmed": true })), other);
        assert_eq!(coach_in(&other), "Pat Mine");
        assert_eq!(saved(&mut g, json!({})), other);
        // The save it left behind is no longer the one it writes.
        asked(&mut g, json!({ "name": own.file_stem().unwrap().to_string_lossy() }));

        // The career's own file changed by someone else since: it asks.
        open(&mut g, &other);
        std::fs::remove_file(&other).unwrap();
        std::fs::copy(&own, &other).unwrap();
        asked(&mut g, json!({}));
        // Renamed on the Load page it is still the career's own.
        open(&mut g, &own);
        ok(&mut g, "rename_save", json!({ "path": own.display().to_string(), "name": "Pat again" }));
        assert_eq!(saved(&mut g, json!({})).file_stem().unwrap(), "Pat again");
    });
}

#[test]
fn an_older_autosave_asks_before_it_replaces_a_newer_save() {
    in_home("older", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        let auto = afm_game::autosave::path_for(&g).unwrap();
        // The usual way: the autosave came after the save it replaces.
        write_at(&g, &own, "2026-12-24 10:00 UTC");
        write_at(&g, &auto, "2026-12-24 10:09 UTC");
        open(&mut g, &auto);
        assert_eq!(saved(&mut g, json!({})), own);
        // The save is the newer of the two: days in it that the autosave lacks.
        write_at(&g, &own, "2026-12-24 10:12 UTC");
        write_at(&g, &auto, "2026-12-24 10:09 UTC");
        open(&mut g, &auto);
        let q = asked(&mut g, json!({}));
        let what = q["what"].as_str().unwrap();
        assert!(what.contains("Pat Mine") && what.contains(" in the game, saved "), "{q}");
        // Its own autosave goes on being written, which changes nothing.
        autosave(&mut g);
        asked(&mut g, json!({}));
        assert_eq!(saved(&mut g, json!({ "confirmed": true })), own);
        // Another coach's save under the name the autosave carries.
        let mut other = Game::new(home.to_path_buf());
        other.world = Some(world("Lee Other"));
        write_at(&other, &own, "2026-12-24 09:00 UTC");
        write_at(&g, &auto, "2026-12-24 10:09 UTC");
        open(&mut g, &auto);
        assert!(asked(&mut g, json!({}))["what"].as_str().unwrap().contains("Lee Other"));
    });
}

/// Files that won't open: missing, cut short (a copy that broke off) and
/// damaged in one list.
fn broken(home: &Path, good: &Path) -> Vec<PathBuf> {
    let b = std::fs::read(good).unwrap();
    let dir = home.join("broken");
    std::fs::create_dir_all(&dir).unwrap();
    let (cut, bad) = (dir.join("cut.afmsave"), dir.join("bad.afmsave"));
    std::fs::write(&cut, &b[..b.len() * 9 / 10]).unwrap();
    let mut damaged = b.clone();
    let n = b.len() / 2;
    damaged[n..n + 64].fill(0xA5);
    std::fs::write(&bad, damaged).unwrap();
    vec![dir.join("missing.afmsave"), cut, bad]
}

#[test]
fn a_damaged_file_never_opens() {
    in_home("damaged", |home| {
        // Wherever the damage lies past the header: most of a file's bytes
        // still unpack when they are changed, into other names and numbers.
        let (_, own) = career(home, "Pat Mine");
        let b = std::fs::read(&own).unwrap();
        let bad = home.join("bad.afmsave");
        for k in 1..20 {
            let mut damaged = b.clone();
            let n = b.len() * k / 20;
            damaged[n..n + 16].fill(0xA5);
            std::fs::write(&bad, damaged).unwrap();
            assert!(afm_engine::save::check(&bad).is_err(), "damage at {n} of {} bytes opens", b.len());
        }
    });
}

#[test]
fn a_file_that_wont_open_leaves_days_not_saved_open() {
    in_home("broken", |home| {
        let (mut g, own) = career(home, "Pat Mine");
        // A good save elsewhere, never met: read through, then opened.
        let good = home.join("saves").join("good.afmsave");
        std::fs::copy(&own, &good).unwrap();
        afm_engine::save::check(&good).unwrap();
        for bad in broken(home, &own) {
            for cmd in ["load", "open_world", "play_on"] {
                g.autosave.touch("day");
                let e = g.call(cmd, &json!({ "path": bad.display().to_string() })).unwrap_err();
                assert!(e.ends_with(". Your career is still open."), "{cmd}: {e}");
                assert_eq!(ok(&mut g, "status", json!({}))["you"], "Pat Mine");
            }
        }
        // Still the career's own save, and it saves.
        assert_eq!(saved(&mut g, json!({})), own);
        g.autosave.touch("day");
        open(&mut g, &good);
        assert_eq!(ok(&mut g, "status", json!({}))["save_name"], "good");
    });
}

#[test]
fn the_game_in_its_own_process_keeps_the_career_too() {
    in_home("host", |home| {
        let (_, own) = career(home, "Pat Mine");
        let exe = PathBuf::from(env!("CARGO_BIN_EXE_afm_play"));
        let mut h = Host::new(exe, vec!["--game".into(), home.into()], home.to_path_buf());
        h.start().unwrap();
        let path = |p: &Path| json!({ "path": p.display().to_string() });
        h.call("load", &path(&own)).unwrap();
        let game = h.pid();
        // Something done since the save.
        h.call("home", &json!({})).unwrap();
        for bad in broken(home, &own) {
            assert!(h.call("load", &path(&bad)).unwrap_err().ends_with("Your career is still open."));
            assert_eq!(h.pid(), game, "the career's own process stays");
            assert!(h.call("status", &json!({})).unwrap().contains("Pat Mine"));
        }
        // A save that opens still gets a fresh game.
        h.call("load", &path(&own)).unwrap();
        assert_ne!(h.pid(), game);
    });
}
