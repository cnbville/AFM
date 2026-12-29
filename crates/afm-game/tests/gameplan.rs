//! The deeper game plan (update 2, lane 5) on a small world: a guideline
//! you set is the one the staff plays to, the staff's drafted sheet is
//! never empty and you can approve it, the standing game rules are the
//! ones game day starts from, and game day changes them for one game only.
//! Home's row of this week's levers (J23) is checked on the way. A
//! coordinator plans his own side of it (the coordinator's desk, lane DK1).

mod common;

use afm_engine::game::week::Part;
use afm_engine::world::plan_back::Kind;
use afm_engine::world::{plans, side_plan};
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

/// How far your team leans to each of the week's five things on game day.
fn dressed(g: &Game) -> [i8; 5] {
    let w = g.world.as_ref().unwrap();
    let plan = plans::our_team(w).unwrap().prep.week.expect("the week's plan is on the team");
    Part::ALL.map(|p| plan.level(p))
}

/// Your coordinators' changes for this opponent: each says why, and each is
/// yours to take, move or drop for this game. Your last pick stays on.
fn the_weeks_changes(g: &mut Game, change: &Value) {
    let rows = change["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 5, "{change}");
    assert_eq!(change["yours"], false);
    let staff: Vec<i64> = rows.iter().map(|r| r["staff"].as_i64().unwrap()).collect();
    for (r, lean) in rows.iter().zip(dressed(g)) {
        println!("{}: {} ({}) {} {}", r["name"], r["staff"], r["who"], r["why"], r["notes"]);
        assert!(r["why"].as_str().is_some_and(|t| t.ends_with('.')), "{r}");
        assert_eq!(r["staff"], json!(lean), "the team plays what the row says: {r}");
        assert_eq!(r["yours"], Value::Null);
    }
    let identity = ok(g, "dp_identity", json!({}))["rows"].clone();
    let sheet = ok(g, "dp_sheet", json!({ "side": "defense" }))["grid"].clone();
    for k in 0..5usize {
        // The other way round, or a change where there is none.
        let to = if staff[k] > 0 { -1 } else { 2 };
        let x = ok(g, "dp_week_set", json!({ "show": { "k": k, "to": to } }));
        assert_eq!(x["change"]["rows"][k]["yours"], json!(to), "{}", x["change"]["rows"][k]);
        assert_eq!(x["change"]["rows"][k]["staff"], json!(staff[k]), "still told what they had");
        assert_eq!(dressed(g)[k] as i64, to);
        // Dropped, then theirs again.
        ok(g, "dp_week_set", json!({ "show": { "k": k, "to": 0 } }));
        assert_eq!(dressed(g)[k], 0);
        let x = ok(g, "dp_week_set", json!({ "show": { "k": k, "to": null } }));
        assert_eq!(x["change"]["yours"], false, "{}", x["change"]);
        assert_eq!(dressed(g)[k] as i64, staff[k]);
    }
    assert!(g.call("dp_week_set", &json!({ "show": { "k": 9, "to": 1 } })).is_err());
    // The parts you approved keep their plays, and your identity stands.
    assert!(change["kept"][1].as_u64().is_some_and(|n| n > 0), "{}", change["kept"]);
    let blitz = if staff[4] == -2 { -1 } else { -2 };
    ok(g, "dp_week_set", json!({ "show": { "k": 4, "to": blitz } }));
    assert_eq!(ok(g, "dp_sheet", json!({ "side": "defense" }))["grid"], sheet);
    assert_eq!(ok(g, "dp_identity", json!({}))["rows"], identity);
}

/// The option on your screens (option offense lane OP3): you ask for it on
/// the identity page, put it on the sheet and order it, and the week says
/// who has what when a team that runs it is next.
fn the_option(g: &mut Game) {
    let id = ok(g, "dp_identity", json!({}));
    let has = |id: &Value, key: &str, v: &str| row(id, key)["options"].as_array().unwrap().iter().any(|o| o["v"] == v);
    assert!(has(&id, "system", "option"), "{}", row(&id, "system"));
    assert!(!has(&id, "personnel", "flexbone"), "the flexbone is the option's");
    let id = ok(g, "dp_guide", json!({ "key": "system", "to": "option", "firm": "firm" }));
    assert!(has(&id, "personnel", "flexbone"), "{}", row(&id, "personnel"));
    let id = ok(g, "dp_guide", json!({ "key": "personnel", "to": "flexbone" }));
    assert_eq!(row(&id, "personnel")["value"], "flexbone");
    let id = ok(g, "dp_guide", json!({ "key": "system", "to": null }));
    assert_eq!(row(&id, "personnel")["value"], Value::Null, "the wish goes with the option");

    to_game_week(g);
    let sheet = ok(g, "dp_sheet", json!({ "side": "offense" }));
    let menu = &sheet["add"];
    let k = menu["runs"].as_array().unwrap().iter().find(|r| r["name"] == "triple option").unwrap()["i"].clone();
    let play = |group: &str, order: &str| json!({ "kind": "run", "k": k, "personnel": group, "backfield": "under center", "set": "doubles", "order": order });
    let add = |group: &str, order: &str| json!({ "side": "offense", "i": 0, "act": "add", "play": play(group, order) });
    assert!(g.call("dp_sheet_edit", &add("12", "")).is_err(), "12 personnel has no pitch man");
    assert!(g.call("dp_sheet_edit", &add("flexbone", "punt")).is_err(), "no such order");
    let sheet = ok(g, "dp_sheet_edit", add("flexbone", "pitch"));
    let mine = |s: &Value| {
        let boxes =
            [&s["script"]].into_iter().chain(s["grid"].as_array().unwrap()).chain(s["extras"].as_array().unwrap());
        let mut plays = boxes.flat_map(|b| b["plays"].as_array().unwrap());
        plays.find(|p| p["orders"] == json!(["give", "keep", "pitch"])).cloned()
    };
    let p = mine(&sheet).expect("the triple option on the sheet");
    assert_eq!(p["order"], "pitch", "{p}");
    let sheet = ok(g, "dp_sheet_edit", json!({ "side": "offense", "i": p["i"], "act": "order", "order": "read" }));
    assert_eq!(mine(&sheet).unwrap()["order"], Value::Null);

    // An option team is next.
    let week = ok(g, "dp_week", json!({}));
    let answers = week["answers"].as_array().unwrap().len();
    assert_eq!(week["option"], Value::Null, "{}", week["option"]);
    let w = g.world.as_mut().unwrap();
    let opp = plans::next_game(w).unwrap().opp;
    w.programs[opp].installed.off = afm_engine::world::systems::OPTION;
    let week = ok(g, "dp_week", json!({}));
    let jobs = week["option"]["jobs"].as_array().unwrap();
    assert_eq!(jobs.len(), 3, "{}", week["option"]);
    assert!(jobs.iter().all(|j| !j["men"].as_array().unwrap().is_empty()), "{}", week["option"]);
    assert_eq!(week["answers"].as_array().unwrap().len(), answers + 1, "your answer to the flexbone");
    assert_eq!(ok(g, "gameday", json!({}))["option"], week["option"]);
}

#[test]
fn the_game_plan_from_the_identity_to_game_day() {
    let t = std::time::Instant::now();
    let dir = std::env::temp_dir().join(format!("afm-gameplan-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 13, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    // The best job whose two coordinators are in place and coached last
    // season there: a head coach hired in late January can still be searching
    // for his in February, and the men he brought in this winter leave the
    // day you start (`staff::held_for_you`), so their seats would be empty.
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|j| j["ref"].clone())
        .find(|r| {
            let staff = ok(&mut g, "staff", r.clone());
            ["Offensive coordinator", "Defensive coordinator"].iter().all(|role| {
                staff["rows"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|x| x["role"] == *role && x["since"].as_i64().is_some_and(|y| y < 2026))
            })
        })
        .expect("a college job with both coordinators from last season");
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
    // Your say on the week before you approve: the coordinator draws that
    // side's open parts up again to it, and every box stays filled.
    ok(&mut g, "dp_sheet", json!({ "side": "offense" }));
    let drafted = |g: &Game| g.world.as_ref().unwrap().plans.draft.clone().expect("a drafted sheet");
    let before = drafted(&g);
    let first = ok(&mut g, "dp_week", json!({}));
    let to = if first["change"]["rows"][0]["staff"].as_i64().unwrap() > 0 { -2 } else { 2 };
    ok(&mut g, "dp_week_set", json!({ "show": { "k": 0, "to": to } }));
    let after = drafted(&g);
    assert!(after.every_box_filled());
    let plays = |list: &[plans::Entry]| list.iter().map(|e| (e.k, e.play)).collect::<Vec<_>>();
    assert!(plays(&after.off) != plays(&before.off), "the offense is drawn up again to your say");
    assert!(plays(&after.def) == plays(&before.def), "the defense isn't touched");
    let back = ok(&mut g, "dp_week_set", json!({ "show": { "all": "staff" } }));
    assert_eq!(back["change"]["yours"], false, "{}", back["change"]);
    assert!(plays(&drafted(&g).off) == plays(&before.off), "theirs again, and so is the sheet");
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
    // What your coordinators change this week: yours to take, move or drop.
    the_weeks_changes(&mut g, &week["change"]);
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
    let next = |g: &Game| plans::next_game(g.world.as_ref().unwrap()).expect("a game ahead").date;
    let (mut before, mut due) = (ok(&mut g, "gameday", json!({}))["date"].clone(), next(&g));
    let mut kept_back = false;
    for _ in 0..60 {
        let played = g.world.as_ref().unwrap().seat_games().len();
        ok(&mut g, "day", json!({}));
        let hub = ok(&mut g, "gameday", json!({}));
        let w = g.world.as_ref().unwrap();
        if hub["date"] != before && w.seat_games().len() == played {
            let to = w.plans.moved.iter().find(|m| m.due == due && m.to >= w.today).map(|m| m.to);
            if let Some(to) = to {
                // A storm moved the game: the work goes with it.
                assert_eq!(w.plans.draft.as_ref().map(|d| d.game), Some(to));
                assert_eq!(hub["rules"]["fourth"], "conservative", "{}", hub["rules"]);
                assert_eq!(hub["rules"]["changed"], true);
                let same = ok(&mut g, "dp_week", json!({}));
                assert_eq!(same["change"]["yours"], true, "{}", same["change"]);
                for side in ["offense", "defense"] {
                    assert_eq!(ok(&mut g, "dp_sheet", json!({ "side": side }))["all_approved"], true, "{side}");
                }
            } else {
                // No snaps to keep anything with: a small world's opponent
                // was short of men, so the game was a stand-in's, or it was
                // called off. The same work for the next one.
                assert!(w.today > due, "the game went nowhere: {} on {:?}", before, w.today);
                println!("no snaps on {before}");
                assert_eq!(hub["rules"]["fourth"], "aggressive", "back on the standing rules: {}", hub["rules"]);
                to_game_week(&mut g);
                for side in ["offense", "defense"] {
                    ok(&mut g, "dp_sheet_review", json!({ "side": side, "approve": true }));
                }
                ok(&mut g, "gameday_rules", json!({ "fourth": "conservative" }));
                let week = ok(&mut g, "dp_week", json!({}));
                the_weeks_changes(&mut g, &week["change"]);
                due = next(&g);
            }
            before = ok(&mut g, "gameday", json!({}))["date"].clone();
        } else if hub["date"] != before {
            assert_eq!(hub["rules"]["fourth"], "aggressive", "back on the standing rules: {}", hub["rules"]);
            assert_eq!(hub["rules"]["changed"], false);
            // Your say was for that game: it comes back with it, and the
            // next opponent's plan is your coordinators' again.
            let next = ok(&mut g, "dp_week", json!({}));
            assert_eq!(next["change"]["yours"], false, "{}", next["change"]);
            let kept = &g.world.as_ref().unwrap().plans.back.last().expect("the changes are kept").changes;
            assert!(kept.iter().any(|c| matches!(c.kind, Kind::Show(s) if s.part == Part::Rush)), "{kept:?}");
            kept_back = true;
            break;
        }
    }
    assert!(kept_back, "the game was played");
    the_option(&mut g);
    println!("game plan test in {:.0}s", t.elapsed().as_secs_f64());
    let _ = std::fs::remove_dir_all(dir);
}

/// A coordinator plans his own side (the coordinator's desk, lane DK1): the
/// screens open on it and it is his to change, the other side and the head
/// coach's keys aren't, his mornings stand on the plan's card, and what his
/// head coach wants in it is answered from there. A position coach only sees
/// the plan.
#[test]
fn a_coordinator_plans_his_own_side() {
    let t = std::time::Instant::now();
    let dir = std::env::temp_dir().join(format!("afm-gameplan-side-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 13, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let fresh = ok(&mut g, "save", json!({ "name": "fresh" }))["saved"].as_str().unwrap().to_string();
    let staffs = ok(&mut g, "assistant_jobs", json!({ "level": "college" }));
    let team = staffs["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["coach"].is_object() && j["roles"].as_array().is_some_and(|r| r.len() == 10))
        .expect("a staff with a head coach")["ref"]
        .clone();
    let start = |g: &mut Game, role: &str| {
        let you = json!({
            "name": "Test Coach", "age": 44, "background": "college_assistant", "seed": 5,
            "start": "assistant", "role": role, "job": team,
        });
        ok(g, "start_career_seat", you);
    };

    // A position coach sees the plan and changes none of it.
    start(&mut g, "pc0");
    let no = g.call("dp_sheet_review", &json!({ "side": "offense", "approve": true })).unwrap_err();
    assert!(no.contains("coach your room to it"), "{no}");
    for cmd in ["plans_install", "plans_sheet", "dp_side_wish"] {
        assert!(g.call(cmd, &json!({ "design": 0, "sit": 0, "part": 0, "say": "his" })).is_err(), "{cmd}");
    }

    // The defensive coordinator, in a game week.
    ok(&mut g, "load", json!({ "path": fresh }));
    start(&mut g, "dc");
    to_game_week(&mut g);
    println!("a game week after {:.0}s", t.elapsed().as_secs_f64());
    let x = ok(&mut g, "dp_sheet", json!({}));
    assert_eq!(x["side"], "defense", "his own side opens first");
    assert_eq!(x["may"], json!({ "offense": false, "defense": true }));
    assert_eq!(x["head"], false);
    assert!(x["parts"].as_array().unwrap().iter().any(|p| p["state"] == "To check"), "{}", x["parts"]);
    common::nothing_hidden("dp_sheet", &x, "");

    // The card: his three mornings, the one his head coach reads it on, and
    // where he stands with him.
    let card = &x["plan"];
    assert_eq!(card["side"], "defense", "{card}");
    let days = card["days"].as_array().unwrap();
    assert_eq!(days.len(), 4, "{card}");
    assert!(days[3]["name"].as_str().unwrap().ends_with("signs off"), "{card}");
    assert!(days[..3].iter().all(|d| d["calls"].as_u64().is_some_and(|n| n > 0) && d["part"].is_u64()), "{card}");
    assert!(card["coach"]["words"].is_string() && card["coach"]["link"].is_string(), "{card}");
    let row = levers(&mut g);
    let plan = lever(&row, "plan").unwrap_or_else(|| panic!("no plan lever: {row}"));
    assert_eq!(plan["used"], false, "{plan}");
    assert!(lever(&row, "rules").is_none(), "the game rules are the head coach's: {row}");

    // A morning marked ready, a part drafted again, and the other side shut.
    ok(&mut g, "dp_sheet_review", json!({ "day": 0, "approve": true }));
    let x = ok(&mut g, "dp_sheet", json!({}));
    assert_eq!(x["plan"]["days"][0]["state"], "ready", "{}", x["plan"]["days"]);
    assert_eq!(x["parts"][0]["state"], "Ready", "{}", x["parts"]);
    let x = ok(&mut g, "dp_sheet_review", json!({ "part": 2, "approve": false, "notes": [6] }));
    assert_eq!(x["side"], "defense");
    assert_eq!(x["parts"][2]["state"], "Redrafted", "{}", x["parts"]);
    let refused = |g: &mut Game, cmd: &str, args: Value| {
        let e = g.call(cmd, &args).expect_err(cmd);
        assert!(!e.is_empty() && e.ends_with('.'), "{cmd}: {e}");
    };
    refused(&mut g, "dp_sheet_review", json!({ "side": "offense", "approve": true }));
    refused(&mut g, "dp_sheet_edit", json!({ "side": "offense", "i": 0, "act": "up" }));
    refused(&mut g, "dp_study", json!({ "side": "offense" }));
    refused(&mut g, "dp_guide", json!({ "key": "man", "to": 60, "firm": "firm" }));
    refused(&mut g, "dp_rules_set", json!({ "fourth": "aggressive" }));
    refused(&mut g, "dp_like_us_add", json!({ "name": "mesh", "look": "11 gun doubles" }));

    // The week's plan by its side of the ball.
    let wk = ok(&mut g, "dp_week", json!({}));
    assert_eq!(wk["plan"]["side"], "defense");
    ok(&mut g, "dp_week_set", json!({ "answer": { "k": 0, "pkg": "nickel" } }));
    ok(&mut g, "dp_week_set", json!({ "show": { "k": Part::Rush as usize, "to": 1 } }));
    for no in [
        json!({ "show": { "k": Part::Heavy as usize, "to": 1 } }),
        json!({ "check": { "k": 0, "on": true } }),
        json!({ "teams": { "kick": 1 } }),
        json!({ "lock": true }),
    ] {
        refused(&mut g, "dp_week_set", no);
    }
    let man = |side: &str, may: bool| {
        let two = wk["two_deep"].as_array().unwrap();
        two.iter().find(|p| p["may"] == may).unwrap_or_else(|| panic!("nobody on the {side}"))["id"].clone()
    };
    ok(&mut g, "dp_week_set", json!({ "limit": { "id": man("defense", true), "n": 30 } }));
    refused(&mut g, "dp_week_set", json!({ "limit": { "id": man("offense", false), "n": 30 } }));

    // What his head coach wants, asked on two parts and answered both ways.
    let wants = |g: &mut Game, part: Part| {
        let w = g.world.as_mut().unwrap();
        let (_, hc) = side_plan::yours(w).expect("a head coach over his side");
        let n = plans::next_game(w).unwrap();
        let from = plans::week_plan(w, &plans::our_team(w).unwrap(), &n).level(part);
        let want = if from < 2 { from + 1 } else { from - 1 };
        let due = side_plan::days(w, &n).sign.max(w.today.add(1));
        w.plans.asks.clear();
        w.plans.asks.push(side_plan::Asked {
            game: n.date,
            opp: n.opp,
            by: hc,
            wishes: vec![side_plan::Wish {
                part,
                from,
                want,
                to: want,
                asked: w.today,
                due,
                why: vec!["I like us better that way.".into()],
                late: false,
                answer: None,
                kept: false,
                end: None,
                usual: None,
                letter: 0,
            }],
            signed: None,
            behind: Vec::new(),
            words: Vec::new(),
        });
        want
    };
    let now = |g: &Game, part: Part| {
        let w = g.world.as_ref().unwrap();
        plans::week_plan(w, &plans::our_team(w).unwrap(), &plans::next_game(w).unwrap()).level(part)
    };
    let want = wants(&mut g, Part::Man);
    let x = ok(&mut g, "dp_week", json!({}));
    let wish = &x["plan"]["wishes"][0];
    assert!(wish["title"].as_str().unwrap().contains(" wants "), "{wish}");
    assert!(wish["his"].is_string() && wish["case"].is_string() && wish["keep"].is_null(), "{wish}");
    assert!(wish["weigh"]["points"].as_array().is_some_and(|p| !p.is_empty()), "{wish}");
    assert_eq!(lever(&levers(&mut g), "plan").unwrap()["state"], wish["title"], "Home names it first");
    let r = ok(&mut g, "dp_side_wish", json!({ "part": Part::Man as usize, "say": "his" }));
    assert_eq!(now(&g, Part::Man), want, "the plan goes his way");
    assert!(r["side"]["wishes"][0]["his"].is_null(), "nothing left to answer: {}", r["side"]);
    // Your case is heard once, and a no leaves you two ways.
    let want = wants(&mut g, Part::Rush);
    let r = ok(&mut g, "dp_side_wish", json!({ "part": Part::Rush as usize, "say": "case" }));
    assert!(r["said"].as_str().is_some_and(|s| !s.is_empty()), "{r}");
    refused(&mut g, "dp_side_wish", json!({ "part": Part::Rush as usize, "say": "case" }));
    if r["side"]["wishes"][0]["keep"].is_string() {
        assert_ne!(now(&g, Part::Rush), want, "a no changes nothing on its own");
        ok(&mut g, "dp_side_wish", json!({ "part": Part::Rush as usize, "say": "keep" }));
    }

    // Left to his staff, and taken back.
    ok(&mut g, "lever_set", json!({ "k": "plan", "to": "week" }));
    assert_eq!(ok(&mut g, "dp_sheet", json!({}))["plan"]["handed"], "week");
    ok(&mut g, "lever_set", json!({ "k": "plan", "to": "back" }));
    assert!(ok(&mut g, "dp_sheet", json!({}))["plan"]["handed"].is_null());

    // Another man leads the team: the card says who and keeps his days, and
    // nobody asks for anything or signs the plan off.
    let p = team["id"].as_u64().unwrap() as usize;
    let w = g.world.as_mut().unwrap();
    w.programs[p].sideline = w.programs[p].oc;
    let card = &ok(&mut g, "dp_sheet", json!({}))["plan"];
    assert_eq!(card["days"].as_array().unwrap().len(), 3, "{card}");
    assert!(card["coach"].is_null() && card["wishes"].as_array().unwrap().is_empty(), "{card}");
    assert!(card["leads"].as_str().is_some_and(|s| s.contains("leads the team while")), "{card}");
    println!("done in {:.0}s", t.elapsed().as_secs_f64());
    std::fs::remove_dir_all(dir).ok();
}
