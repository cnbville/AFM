//! Lane 8, the Handbook (H8-H15): every page answers at each level with
//! your level first, the guided week's card and your No. 2's first memo,
//! a task ticking, and Help set to Off ending the week and the warnings.
//! Home's first week (the seed 402 sanity check, H2): the path at any Help
//! level, and gone after the week.

mod common;

use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

#[test]
fn the_handbook_and_the_first_week_at_each_level() {
    let dir = std::env::temp_dir().join(format!("afm-handbook-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 13, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let fresh = ok(&mut g, "save", json!({ "name": "fresh" }))["saved"].as_str().unwrap().to_string();

    for (level, bg, extra) in
        [("hs", "hs_coach", "twoway"), ("college", "college_assistant", "board"), ("nfl", "nfl_assistant", "cut")]
    {
        ok(&mut g, "load", json!({ "path": fresh }));
        let jobs = ok(&mut g, "jobs", json!({ "level": level }));
        let job = jobs["jobs"][0]["ref"].clone();
        ok(
            &mut g,
            "start_career",
            json!({ "name": "Test Coach", "age": 44, "background": bg, "job": job, "seed": 3, "help": "full" }),
        );

        // Every page answers, your level first; examples are staff reads.
        for p in afm_game::lane_handbook::PAGES {
            let v = ok(&mut g, "l8_page", json!({ "page": p }));
            assert_eq!(v["order"][0], level, "{p}: {v}");
            assert!(v["live"].is_object() || v["live"].is_null(), "{p}: {v}");
        }
        assert_eq!(ok(&mut g, "l8_help", json!({}))["read"].as_array().unwrap().len(), 14);

        // The card: six tasks, the three every level starts with, then the level's.
        let card = ok(&mut g, "l8_started", json!({}));
        assert_eq!(card["show"], true, "{level}: {card}");
        let keys: Vec<&str> = card["tasks"].as_array().unwrap().iter().map(|t| t["key"].as_str().unwrap()).collect();
        assert_eq!(keys.len(), 6, "{keys:?}");
        assert_eq!(&keys[..3], ["depth", "plan", "training"], "{level}");
        assert!(keys.contains(&extra), "{level}: {keys:?}");

        // Day one's memo from your No. 2 is in, with its two links.
        let mail = ok(&mut g, "mail", json!({}));
        let memo =
            mail["rows"].as_array().unwrap().iter().find(|r| r["head"] == "memo" && r["subject"] == "The depth chart");
        let id = memo.unwrap_or_else(|| panic!("{level}: no first memo in {mail}"))["id"].clone();
        let letter = ok(&mut g, "letter", json!({ "id": id })).to_string();
        assert!(letter.contains("Day 1 of 6") && letter.contains("handbook?page=ratings"), "{level}: {letter}");

        // A task ticks; Off ends the week and the warnings.
        let card = ok(&mut g, "l8_task", json!({ "key": "depth", "done": true }));
        assert_eq!(card["done"], 1, "{card}");
        let h = ok(&mut g, "l8_help_set", json!({ "level": "off" }));
        assert_eq!(h["level"], "off", "{h}");
        assert_eq!(ok(&mut g, "l8_started", json!({}))["show"], false);
        assert!(!afm_game::lane_handbook::warnings_on(g.world.as_ref().unwrap()));
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Home's first week (the seed 402 sanity check, H2): a path of your first
/// seven days at the job at any Help level, the week's meetings at their
/// hours with their buttons, everything that waits on you on it, your No.
/// 2's tasks only with Help on Full, and gone after the week together with
/// "People to know first".
#[test]
fn home_shows_your_first_week_as_a_path() {
    let dir = std::env::temp_dir().join(format!("afm-first-week-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 13, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let fresh = ok(&mut g, "save", json!({ "name": "fresh" }))["saved"].as_str().unwrap().to_string();

    for help in ["hints", "full"] {
        ok(&mut g, "load", json!({ "path": fresh }));
        let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
        let job = jobs["jobs"][0]["ref"].clone();
        ok(
            &mut g,
            "start_career",
            json!({ "name": "Test Coach", "age": 44, "background": "college_assistant", "job": job, "seed": 3, "help": help }),
        );
        let first = g.world.as_ref().unwrap().today;

        let home = ok(&mut g, "dashboard", json!({}));
        let p = home["first_week"].clone();
        assert!(p.is_object(), "{help}: no first week on day one: {home}");
        assert_eq!((p["day"].as_i64(), p["of"].as_i64()), (Some(1), Some(7)), "{help}: {p}");
        assert_eq!(p["days"][0]["today"], true, "{help}: today first: {p}");
        assert!(
            home["know"].as_array().is_some_and(|k| k.len() <= 3),
            "{help}: People to know first, three at most: {}",
            home["know"]
        );
        let rows: Vec<Value> =
            p["days"].as_array().unwrap().iter().flat_map(|d| d["rows"].as_array().unwrap().clone()).collect();

        // The welcome meetings, each at its hour (or first thing, when it
        // has none) with its button to the meeting's page.
        let meetings: Vec<&Value> = rows.iter().filter(|r| r["type"] == "meeting").collect();
        assert!(!meetings.is_empty(), "{help}: no meetings on the path: {p}");
        let w = g.world.as_ref().unwrap();
        for m in &meetings {
            assert_eq!(m["go"], "people_scene", "{m}");
            assert!(m["button"].is_string() && m["text"].is_string(), "{m}");
            let s = w.folk.scenes.iter().find(|s| m["id"] == json!(s.id)).unwrap_or_else(|| panic!("no scene: {m}"));
            assert!(m["at"].is_string() || !s.stops, "a meeting that stops the clock has its hour: {m}");
        }
        // Everything that waits on you is on it: a meeting's row or its own.
        let waiting = rows
            .iter()
            .filter(|r| r["type"] == "decision" || (r["type"] == "meeting" && r["if_not"].is_string()))
            .count();
        assert_eq!(Some(waiting as u64), p["open"].as_u64(), "{help}: {p}");

        // Your No. 2's tasks only with Help on Full.
        let tasks = rows.iter().filter(|r| r["type"] == "task").count();
        if help == "full" {
            assert!(tasks > 0 && p["from"].is_string() && p["help"].is_string(), "{help}: {p}");
        } else {
            assert!(tasks == 0 && p["from"].is_null() && p["help"].is_null(), "{help}: {p}");
        }

        // After the week: no path, and no "People to know first".
        for _ in 0..10 {
            if g.world.as_ref().unwrap().today >= first.add(7) {
                break;
            }
            ok(&mut g, "holiday", json!({ "days": 7 }));
        }
        assert!(g.world.as_ref().unwrap().today >= first.add(7), "the holiday never got past the week");
        let home = ok(&mut g, "dashboard", json!({}));
        assert!(home["first_week"].is_null() && home["know"].is_null(), "{help}: still on Home after the week: {home}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
