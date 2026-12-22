//! The deeper game plan (update 2, lane 5) on a small world: a guideline
//! you set is the one the staff plays to, the staff's drafted sheet is
//! never empty and you can approve it, the standing game rules are the
//! ones game day starts from, and game day changes them for one game only.
//! Home's row of this week's levers (J23) is checked on the way.

mod common;

use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

/// Continue until a game is no more than a week ahead.
fn to_game_week(g: &mut Game) {
    for _ in 0..400 {
        let hub = ok(g, "gameday", json!({}));
        if hub["has_game"] == json!(true) && hub["in"].as_i64().is_some_and(|d| d <= 6) {
            return;
        }
        ok(g, "day", json!({}));
    }
    panic!("no game week came");
}

/// Home's row of this week's levers (J23).
fn levers(g: &mut Game) -> Value {
    ok(g, "dashboard", json!({}))["levers"].clone()
}

fn lever(row: &Value, k: &str) -> Option<Value> {
    row["levers"].as_array()?.iter().find(|l| l["k"] == k).cloned()
}

/// Yours this week (J23): each lever shows while unused and goes when used
/// or handed to your staff; one left to your staff for the season comes
/// off the row until you put it back.
fn levers_this_week(g: &mut Game) {
    let row = levers(g);
    assert!(row.is_object(), "a game week has its row: {row}");
    for k in ["talk", "plan", "rules"] {
        let l = lever(&row, k).unwrap_or_else(|| panic!("no {k} lever: {row}"));
        assert_eq!(l["used"], false, "{l}");
    }
    // Fourth downs, two-point tries and timeouts are set on the standing
    // rules: the four-minute plan and tempo are still the staff's.
    let rules = lever(&row, "rules").unwrap();
    assert_eq!(rules["state"], "2 of 5 still on Staff", "{rules}");

    // Opening the plan is using it.
    ok(g, "dp_week", json!({ "open": true }));
    assert_eq!(lever(&levers(g), "plan").unwrap()["used"], true);
    // The wet sheet, when the week's draft has one, goes once opened.
    if lever(&row, "wet").is_some() {
        ok(g, "dp_sheet", json!({ "side": "offense", "wet": true }));
        assert_eq!(lever(&levers(g), "wet").unwrap()["used"], true);
    }

    // Handed to your staff for the week, then back.
    let r = ok(g, "lever_set", json!({ "k": "talk", "to": "week" }));
    let talk = lever(&r["levers"], "talk").unwrap();
    assert!(talk["used"] == true && talk["handed"] == true, "{talk}");
    let r = ok(g, "lever_set", json!({ "k": "talk", "to": "back" }));
    assert_eq!(lever(&r["levers"], "talk").unwrap()["used"], false);

    // Left to your staff for the season: off the row, named under it, and
    // back on the row when you put it back.
    let r = ok(g, "lever_set", json!({ "k": "rules", "to": "season" }));
    assert!(lever(&r["levers"], "rules").is_none(), "{}", r["levers"]);
    assert_eq!(r["levers"]["season"][0]["k"], "rules");
    let r = ok(g, "lever_set", json!({ "k": "rules", "to": "row" }));
    assert!(lever(&r["levers"], "rules").is_some());
    assert!(g.call("lever_set", &json!({ "k": "nothing", "to": "week" })).is_err());
}

fn row<'a>(id: &'a Value, key: &str) -> &'a Value {
    id["rows"].as_array().unwrap().iter().find(|r| r["key"] == key).unwrap_or_else(|| panic!("no {key} row"))
}

#[test]
fn the_game_plan_from_the_identity_to_game_day() {
    let t = std::time::Instant::now();
    let dir = std::env::temp_dir().join(format!("afm-gameplan-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 13, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    // The best job whose two coordinators are in place: a head coach hired
    // in late January can still be searching for his in February.
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|j| j["ref"].clone())
        .find(|r| {
            let staff = ok(&mut g, "staff", r.clone());
            ["Offensive coordinator", "Defensive coordinator"]
                .iter()
                .all(|role| staff["rows"].as_array().unwrap().iter().any(|x| x["role"] == *role))
        })
        .expect("a college job with both coordinators");
    ok(
        &mut g,
        "start_career",
        json!({ "name": "Test Coach", "age": 46, "background": "college_assistant", "job": job, "seed": 5, "calls": "none" }),
    );
    println!("career started in {:.0}s", t.elapsed().as_secs_f64());

    // The identity: every row, a guideline set firmly and kept.
    let id = ok(&mut g, "dp_identity", json!({}));
    for key in ["front", "man", "pressure", "system", "personnel", "pace", "run", "stick"] {
        let r = row(&id, key);
        assert!(r["name"].is_string() && r["firm_labels"].as_array().is_some_and(|f| f.len() == 3), "{r}");
    }
    assert_eq!(id["coords"].as_array().map(Vec::len), Some(2), "{}", id["coords"]);
    // Calls were set to none: a coordinator calls his side, and a side with
    // no coordinator in the seat shows as an open seat, never as a call you
    // chose to make.
    for c in id["coords"].as_array().unwrap() {
        assert!(c["yours"] != true || c["open"] == true, "calls set to none, yet {c}");
    }
    let id = ok(&mut g, "dp_guide", json!({ "key": "man", "to": 60, "firm": "firm" }));
    assert_eq!(row(&id, "man")["value"], json!(60.0));
    assert_eq!(row(&id, "man")["firm"], "firm");
    let id = ok(
        &mut g,
        "dp_guide",
        json!({ "changes": [{ "key": "front", "to": "4-3", "firm": "lean" }, { "key": "pace", "to": "mixed" }] }),
    );
    assert_eq!(row(&id, "front")["value"], "4-3");
    assert!(g.call("dp_guide", &json!({ "key": "system", "to": "wing_t" })).is_err(), "no wing-T in college");
    ok(&mut g, "dp_talk", json!({}));

    // The standing rules: what game day starts from.
    let rules = ok(&mut g, "dp_rules_set", json!({ "fourth": "aggressive", "two": "chart", "timeouts": "keep_two" }));
    assert_eq!(rules["rules"]["fourth"], "aggressive", "{}", rules["rules"]);
    let rules = ok(&mut g, "dp_rules_set", json!({ "cell": [0, 4, "punt"] }));
    assert_eq!(rules["grid"][0]["cells"][4]["v"], "Punt", "{}", rules["grid"][0]);
    assert_eq!(rules["rules"]["fourth"], "aggressive", "a cell keeps the preset");

    // The week: the drafted sheet is never empty, and you approve it.
    to_game_week(&mut g);
    levers_this_week(&mut g);
    for side in ["offense", "defense"] {
        let sheet = ok(&mut g, "dp_sheet", json!({ "side": side }));
        assert_eq!(sheet["has"], true, "{sheet}");
        assert!(!sheet["script"]["plays"].as_array().unwrap().is_empty(), "{side} has its script");
        for b in sheet["grid"].as_array().unwrap().iter().chain(sheet["extras"].as_array().unwrap()) {
            assert!(!b["plays"].as_array().unwrap().is_empty(), "{side}: {} is empty", b["name"]);
        }
        let done = ok(&mut g, "dp_sheet_review", json!({ "side": side, "approve": true }));
        assert_eq!(done["all_approved"], true, "{}", done["parts"]);
    }
    let w = g.world.as_ref().unwrap();
    assert!(w.plans.draft.as_ref().is_some_and(|d| d.every_box_filled()));

    // Game day starts from the standing rules, and changes them for this
    // game only.
    let hub = ok(&mut g, "gameday", json!({}));
    assert_eq!(hub["rules"]["fourth"], "aggressive", "{}", hub["rules"]);
    assert_eq!(hub["rules"]["timeouts"], "keep_two");
    assert_eq!(hub["rules"]["changed"], false);
    let hub = ok(&mut g, "gameday_rules", json!({ "fourth": "conservative" }));
    assert_eq!(hub["rules"]["fourth"], "conservative");
    assert_eq!(hub["rules"]["changed"], true);
    assert_eq!(hub["rules"]["cells"], true, "a game day preset keeps your cells");
    let rules = ok(&mut g, "dp_rules", json!({}));
    assert_eq!(rules["rules"]["fourth"], "aggressive", "the standing rules stay");
    assert_eq!(rules["week"]["changed"], true);

    // The week plan and the other boards answer.
    let week = ok(&mut g, "dp_week", json!({}));
    assert!(week["answers"].as_array().is_some_and(|a| !a.is_empty()), "{week}");
    assert_eq!(week["week_rules"]["fourth"], "conservative");
    for (cmd, args) in [
        ("dp_scout", json!({ "side": "offense" })),
        ("dp_scout", json!({ "side": "defense" })),
        ("dp_installs", json!({ "unit": "offense" })),
        ("dp_installs", json!({ "unit": "defense" })),
        ("dp_packages", json!({ "board": "Nickel" })),
        ("dp_like_us", json!({ "side": "offense" })),
        ("dp_fit_staff", json!({ "role": "dc" })),
        ("dp_fit_recruits", json!({ "pos": "CB" })),
    ] {
        let v = ok(&mut g, cmd, args);
        let text = v.to_string().to_lowercase();
        for bad in ["nan", "undefined", "infinity"] {
            assert!(!text.contains(&format!("\"{bad}\"")) && !text.contains(&format!(":{bad}")), "{cmd} shows {bad}");
        }
    }
    // The boards read the two-deep the engine dresses: your staff's order
    // where you set none.
    let inst = ok(&mut g, "dp_installs", json!({ "unit": "offense" }));
    assert_eq!(inst["week"], true);
    assert!(inst["rows"].as_array().is_some_and(|r| r.len() >= 8), "{}", inst["rows"]);
    // The week's chart runs to the game's eve, and a projected last bar is
    // the unit's game-day grasp.
    let chart = inst["chart"].as_array().cloned().unwrap_or_default();
    assert!(!chart.is_empty() && chart.len() <= 6, "{}", inst["chart"]);
    if let Some(last) = chart.last().filter(|c| c["proj"] == true) {
        assert_eq!(last["v"], inst["total"]["friday"], "{}", inst["chart"]);
    }
    assert!(week["two_deep"].as_array().is_some_and(|r| !r.is_empty()), "{}", week["two_deep"]);
    assert!(week["orders"][0]["players"].as_array().is_some_and(|r| !r.is_empty()), "{}", week["orders"]);

    // The game is played to this game's rules; the next week is back on
    // the standing ones.
    let before = ok(&mut g, "gameday", json!({}))["date"].clone();
    for _ in 0..20 {
        ok(&mut g, "day", json!({}));
        let hub = ok(&mut g, "gameday", json!({}));
        if hub["date"] != before {
            assert_eq!(hub["rules"]["fourth"], "aggressive", "back on the standing rules: {}", hub["rules"]);
            assert_eq!(hub["rules"]["changed"], false);
            break;
        }
    }
    println!("game plan test in {:.0}s", t.elapsed().as_secs_f64());
    let _ = std::fs::remove_dir_all(dir);
}
