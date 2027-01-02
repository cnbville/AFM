//! The autosave (2026-11-14): a forked copy of the game writes the save while
//! the game goes on. The checks that matter: the file is the world as it stood
//! at the moment of the tick even though the game plays on at once, a running
//! autosave is ended by a save by hand, a killed one leaves the old file as it
//! was, nothing half-written is left in the saves folder, and nothing is saved
//! when nothing was done.

#![cfg(unix)]

mod common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

/// Waits for a running autosave to end and returns the answer.
fn wait(g: &mut Game) -> Value {
    for _ in 0..480 {
        let s = ok(g, "autosave_status", json!({}));
        if s["state"] != "saving" {
            return s;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    panic!("the autosave did not end");
}

fn world_date(path: &Path) -> String {
    afm_game::files::read_meta(path).unwrap()["world_date"].as_str().unwrap().to_string()
}

fn partials(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir.join("saves"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "partial"))
        .collect()
}

#[test]
fn the_autosave_is_the_world_at_the_tick_and_never_in_the_way() {
    let dir = std::env::temp_dir().join(format!("afm-autosave-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 7, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let job = ok(&mut g, "jobs", json!({ "level": "college" }))["jobs"][0]["ref"].clone();
    ok(
        &mut g,
        "start_career",
        json!({ "name": "Test Coach", "age": 41, "background": "college_assistant", "job": job, "seed": 99,
                "archetype": "none", "home_state": "TX", "calls": "defense" }),
    );
    let auto = dir.join("saves").join("Autosave - Test Coach.afmsave");

    // Not yet an hour: nothing happens, however much is done.
    ok(&mut g, "home", json!({}));
    assert_eq!(ok(&mut g, "autosave_tick", json!({}))["state"], "idle");
    assert!(!auto.exists());

    // An hour (shortened): the tick forks and answers at once.
    g.autosave.every = Duration::ZERO;
    ok(&mut g, "home", json!({}));
    let at_tick = g.world.as_ref().unwrap().today.to_string();
    let t = std::time::Instant::now();
    let s = ok(&mut g, "autosave_tick", json!({}));
    assert!(t.elapsed() < Duration::from_secs(2), "the tick answered in {:?}", t.elapsed());
    assert_eq!(s["state"], "saving", "{s}");
    // A second tick while it writes starts nothing more.
    assert_eq!(ok(&mut g, "autosave_tick", json!({}))["state"], "saving");
    // Left to write, it is whole; the days then play on and the file must be
    // the world at the tick.
    let s = wait(&mut g);
    assert_eq!(s["state"], "saved", "{s}");
    for _ in 0..3 {
        ok(&mut g, "day", json!({}));
    }
    let after = g.world.as_ref().unwrap().today.to_string();
    assert_ne!(after, at_tick, "the game moved on");
    assert_eq!(world_date(&auto), at_tick, "the autosave is the world as it stood at the tick");
    assert!(partials(&dir).is_empty());
    // It loads like any save, and plays on.
    let path = auto.display().to_string();
    ok(&mut g, "load", json!({ "path": path }));
    assert_eq!(g.world.as_ref().unwrap().today.to_string(), at_tick);

    // A day pressed while one writes never waits for it (Cain, 2027-01-02):
    // pressed before the copy has set the people aside the autosave is put
    // off and its old file stays; after that the day plays beside it, and the
    // file is the world at its tick. Nothing half-written is left either way.
    g.autosave.every = Duration::ZERO;
    ok(&mut g, "day", json!({}));
    let next_tick = g.world.as_ref().unwrap().today.to_string();
    assert_eq!(ok(&mut g, "autosave_tick", json!({}))["state"], "saving");
    ok(&mut g, "day", json!({}));
    let s = wait(&mut g);
    let kept = match s["state"].as_str() {
        Some("put_off") => &at_tick,
        Some("saved") => &next_tick,
        _ => panic!("{s}"),
    };
    assert_eq!(&world_date(&auto), kept);
    assert!(partials(&dir).is_empty());
    ok(&mut g, "load", json!({ "path": path }));

    // Nothing done since the last save: nothing is saved, even when due.
    g.autosave.every = Duration::ZERO;
    assert_eq!(ok(&mut g, "autosave_tick", json!({}))["state"], "idle");

    // A save by hand ends a running autosave: never two at once.
    ok(&mut g, "day", json!({}));
    let moved = g.world.as_ref().unwrap().today.to_string();
    assert_eq!(ok(&mut g, "autosave_tick", json!({}))["state"], "saving");
    let saved = ok(&mut g, "save", json!({ "name": "by hand" }));
    // The screen's word names the save as the Load page lists it, not its
    // path (sanity check seed 402, K5).
    assert_eq!(saved["name"], "by hand", "{saved}");
    let hand = saved["saved"].as_str().unwrap().to_string();
    assert_eq!(ok(&mut g, "autosave_status", json!({}))["state"], "idle");
    assert_eq!(world_date(Path::new(&hand)), moved);
    std::thread::sleep(Duration::from_secs(1));
    assert!(partials(&dir).is_empty(), "{:?}", partials(&dir));
    // The autosave on disk is still whole, from the earlier moment.
    assert_eq!(&world_date(&auto), kept);

    // An autosave killed while it writes leaves the old file as it was.
    ok(&mut g, "day", json!({}));
    assert_eq!(ok(&mut g, "autosave_tick", json!({}))["state"], "saving");
    g.autosave.cancel();
    std::thread::sleep(Duration::from_secs(1));
    assert!(partials(&dir).is_empty());
    assert_eq!(&world_date(&auto), kept);

    // Opening a world ends it too, and the next career starts its clock over.
    g.autosave.every = Duration::ZERO;
    ok(&mut g, "day", json!({}));
    assert_eq!(ok(&mut g, "autosave_tick", json!({}))["state"], "saving");
    ok(&mut g, "load", json!({ "path": hand }));
    assert_eq!(ok(&mut g, "autosave_status", json!({}))["state"], "idle");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Cain's report (2026-12-13): a new career had no save, his first save by
/// hand was named "autosave", and every Save after it wrote over the
/// autosave. A career has its own save from its first day; Save writes it,
/// whatever was loaded; the autosave keeps a file of its own.
#[test]
fn manual_saves_never_write_the_autosave() {
    let dir = std::env::temp_dir().join(format!("afm-own-save-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 7, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let world = dir.join("saves").join("world.afmsave");
    ok(&mut g, "save", json!({ "name": "world" }));
    let start = |g: &mut Game| {
        let job = ok(g, "jobs", json!({ "level": "college" }))["jobs"][0]["ref"].clone();
        ok(
            g,
            "start_career",
            json!({ "name": "Test Coach", "age": 41, "background": "college_assistant", "job": job, "seed": 99,
                    "archetype": "none", "home_state": "TX", "calls": "defense" }),
        );
    };
    start(&mut g);

    // The career's own save at once, named for the coach, team and season.
    let first = ok(&mut g, "save", json!({ "new": true }));
    let name = first["name"].as_str().unwrap().to_string();
    assert!(name.starts_with("Test Coach - ") && !name.to_lowercase().contains("autosave"), "{name}");
    let own = PathBuf::from(first["saved"].as_str().unwrap());
    assert!(own.exists());
    assert_eq!(ok(&mut g, "status", json!({}))["save_name"], name.as_str());

    // The autosave is a file of its own, named for the career's save.
    g.autosave.every = Duration::ZERO;
    ok(&mut g, "day", json!({}));
    assert_eq!(ok(&mut g, "autosave_tick", json!({}))["state"], "saving");
    assert_eq!(wait(&mut g)["state"], "saved");
    let auto = dir.join("saves").join(format!("Autosave - {name}.afmsave"));
    assert!(auto.exists());
    let auto_day = world_date(&auto);

    // Save (no name) writes the career's own save, never the autosave.
    ok(&mut g, "day", json!({}));
    let saved = ok(&mut g, "save", json!({}));
    assert_eq!(saved["name"], name.as_str());
    let today = g.world.as_ref().unwrap().today.to_string();
    assert_eq!(world_date(&own), today);
    assert_eq!(world_date(&auto), auto_day, "Save wrote over the autosave");

    // The question before a career closes: both files' times and days, and
    // whether the file about to be loaded is the one a save would write over.
    let at = ok(&mut g, "career_saves", json!({ "opening": own.display().to_string() }));
    assert!(at["save"]["modified"].as_u64().unwrap() >= at["autosave"]["modified"].as_u64().unwrap(), "{at}");
    assert_eq!(at["save"]["date"], today.as_str(), "{at}");
    assert_eq!(at["autosave"]["date"], auto_day.as_str(), "{at}");
    assert_eq!(at["reloading"], true, "{at}");
    let at = ok(&mut g, "career_saves", json!({ "opening": auto.display().to_string() }));
    assert_eq!(at["reloading"], false, "{at}");

    // A save that fails says why, and the career and the old file stay.
    let blocked = own.with_extension("partial");
    std::fs::create_dir(&blocked).unwrap();
    ok(&mut g, "day", json!({}));
    let e = g.call("save", &json!({})).unwrap_err();
    assert!(e.starts_with(&format!("Could not save \"{name}\"")), "{e}");
    assert_eq!(ok(&mut g, "status", json!({}))["save_name"], name.as_str());
    assert_eq!(world_date(&own), today);
    std::fs::remove_dir(&blocked).unwrap();

    // A restart, and the autosave loaded (after an update, say): Save still
    // writes the career's own save.
    ok(&mut g, "day", json!({}));
    assert_eq!(ok(&mut g, "autosave_tick", json!({}))["state"], "saving");
    assert_eq!(wait(&mut g)["state"], "saved");
    let auto_day = world_date(&auto);
    drop(g);
    let mut g = Game::new(dir.clone());
    ok(&mut g, "load", json!({ "path": auto.display().to_string() }));
    assert_eq!(ok(&mut g, "status", json!({}))["save_name"], name.as_str());
    ok(&mut g, "day", json!({}));
    let saved = ok(&mut g, "save", json!({}));
    assert_eq!(saved["name"], name.as_str(), "{saved}");
    assert_eq!(world_date(&own), g.world.as_ref().unwrap().today.to_string());
    assert_eq!(world_date(&auto), auto_day, "Save after loading the autosave wrote over it");

    // An autosave's name is never taken by hand, by a save or a rename.
    assert!(g.call("save", &json!({ "name": format!("Autosave - {name}") })).is_err());
    assert!(g.call("save", &json!({ "name": "autosave" })).is_err());
    let r = g.call("rename_save", &json!({ "path": own.display().to_string(), "name": "Autosave 2" }));
    assert!(r.is_err());
    assert_eq!(world_date(&auto), auto_day);

    // Save as: the new save is the career's own from then on; the old stays.
    let copy = ok(&mut g, "save", json!({ "name": "Second try" }));
    assert_eq!(copy["name"], "Second try");
    assert!(own.exists());
    ok(&mut g, "day", json!({}));
    assert_eq!(ok(&mut g, "save", json!({}))["name"], "Second try");

    // Renaming the open career's save: Save follows it.
    let second = dir.join("saves").join("Second try.afmsave");
    ok(&mut g, "rename_save", json!({ "path": second.display().to_string(), "name": "Third try" }));
    assert_eq!(ok(&mut g, "save", json!({}))["name"], "Third try");
    assert!(!second.exists());

    // A save from before careers kept their name, loaded from its own file,
    // adopts it; a second career with the same coach gets a save and an
    // autosave of its own.
    ok(&mut g, "load", json!({ "path": world.display().to_string() }));
    start(&mut g);
    let other = ok(&mut g, "save", json!({ "new": true }));
    assert_ne!(other["name"], name.as_str(), "{other}");
    g.autosave.every = Duration::ZERO;
    ok(&mut g, "day", json!({}));
    assert_eq!(ok(&mut g, "autosave_tick", json!({}))["state"], "saving");
    assert_eq!(wait(&mut g)["state"], "saved");
    assert_eq!(world_date(&auto), auto_day, "a second career's autosave took the first's");
    let _ = std::fs::remove_dir_all(&dir);
}
