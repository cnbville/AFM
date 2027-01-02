//! Coach development and the archetype step on a small world: a career
//! started as a Headhunter, what you do in a week counting on Monday, a
//! career without an archetype picking one once, and what the page says at a
//! high school and in the NFL.

mod common;

use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

fn start(g: &mut Game, level: &str, archetype: &str) {
    let jobs = ok(g, "jobs", json!({ "level": level }));
    let job = jobs["jobs"].as_array().and_then(|j| j.first()).unwrap_or_else(|| panic!("a job: {jobs}"))["ref"].clone();
    ok(
        g,
        "start_career",
        json!({
            "name": "Cody Marsh", "age": 41, "background": "hs_coach", "job": job, "seed": 5, "archetype": archetype,
        }),
    );
}

fn value(page: &Value, key: &str) -> f64 {
    page["ten"].as_array().unwrap().iter().find(|x| x["key"] == key).unwrap()["now"].as_f64().unwrap()
}

#[test]
fn coach_development_at_every_seat() {
    let mut g = Game::new(std::env::temp_dir().join(format!("afm-coach-dev-{}", std::process::id())));
    common::build_world(&mut g, json!({ "seed": 7, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let fresh = ok(&mut g, "save", json!({ "name": "fresh world" }))["saved"].as_str().unwrap().to_string();

    // The setup page has the ten and every archetype in words.
    let setup = ok(&mut g, "setup", json!({}));
    assert_eq!(setup["attributes"].as_array().map(Vec::len), Some(10), "{setup}");
    let hunter = &setup["archetypes"][0];
    assert_eq!(hunter["key"], "headhunter");
    assert_eq!(hunter["gifts"].as_array().map(Vec::len), Some(2));

    // College, a Headhunter.
    start(&mut g, "college", "headhunter");
    let page = ok(&mut g, "coach_dev", json!({}));
    assert_eq!(page["ten"].as_array().map(Vec::len), Some(10));
    assert_eq!(page["archetype"]["name"], "Headhunter");
    assert!(page["choices"].as_array().unwrap().is_empty() && page["archetype"]["waits"].is_null());
    assert!(value(&page, "evaluation") > 12.0 && value(&page, "scheme") < 9.0, "{page}");
    for t in page["ten"].as_array().unwrap() {
        assert!(t["says"].as_str().is_some_and(|s| !s.is_empty()) && t["waits"].is_null(), "{t}");
    }
    assert!(g.call("coach_archetype", &json!({ "key": "headhunter" })).is_err(), "you pick once");

    // The archetype's page: its two abilities and what they are doing, and
    // the sidebar's line carries its name.
    let hh = ok(&mut g, "archetype_page", json!({}));
    assert_eq!(hh["archetype"]["gifts"].as_array().map(Vec::len), Some(2), "{hh}");
    assert!(hh["counts"]["reach"].as_u64().is_some_and(|n| n > 0), "First Call reaches somebody: {}", hh["counts"]);
    for k in ["first", "listen", "turned", "came", "won", "log"] {
        assert!(hh[k].is_array(), "{k}: {hh}");
    }
    assert_eq!(ok(&mut g, "status", json!({}))["archetype"], "Headhunter");

    // A rule you set yourself counts this week and is learned on Monday.
    let before = value(&page, "discipline");
    ok(&mut g, "people_rules_set", json!({ "key": "curfew", "strict": 3 }));
    let page = ok(&mut g, "coach_dev", json!({}));
    assert!(page["this_week"].as_array().unwrap().iter().any(|x| x["key"] == "discipline"), "{}", page["this_week"]);
    for _ in 0..8 {
        ok(&mut g, "day", json!({}));
    }
    let page = ok(&mut g, "coach_dev", json!({}));
    assert!(value(&page, "discipline") > before && page["last_week"].is_object());

    // The NFL, without an archetype: ordinary in all ten, and the pick.
    ok(&mut g, "load", json!({ "path": fresh }));
    start(&mut g, "nfl", "none");
    let page = ok(&mut g, "coach_dev", json!({}));
    assert!(page["archetype"].is_null() && page["choices"].as_array().is_some_and(|c| !c.is_empty()));
    assert!((value(&page, "scheme") - 10.0).abs() < 1e-9);
    assert!(ok(&mut g, "archetype_page", json!({}))["choices"].as_array().is_some_and(|c| !c.is_empty()));
    ok(&mut g, "coach_archetype", json!({ "key": "headhunter" }));
    let page = ok(&mut g, "coach_dev", json!({}));
    assert_eq!(page["archetype"]["name"], "Headhunter");
    assert!((value(&page, "evaluation") - 10.0).abs() < 1e-9, "your ten stay where they are");

    // A high school signs nobody: the abilities wait, and the page says so.
    ok(&mut g, "load", json!({ "path": fresh }));
    start(&mut g, "hs", "headhunter");
    let page = ok(&mut g, "coach_dev", json!({}));
    assert!(page["archetype"]["waits"].is_string());
    let hh = ok(&mut g, "archetype_page", json!({}));
    assert!(hh["archetype"]["waits"].is_string() && hh["first"].as_array().is_some_and(Vec::is_empty));
}
