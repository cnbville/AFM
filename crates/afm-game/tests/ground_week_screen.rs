//! Lane S2, the meeting at the map: the week's board data the screen draws
//! (the campus on the map, the areas of your state, the coordinator, the
//! fronts the plan sends a man to, his one call), on top of lane G3's plan.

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
fn the_week_carries_what_the_board_draws() {
    let dir = std::env::temp_dir().join(format!("afm-ground-week-screen-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 22, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    assert!(g.call("ground_week", &json!({})).is_err(), "no seat, no week");
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));

    let x = ok(&mut g, "ground_week", json!({}));
    // The map's frame: your state, your campus and the state's areas.
    let home = &x["home"];
    assert_eq!(home["state"].as_str().unwrap().len(), 2);
    assert_eq!(home["campus"].as_array().unwrap().len(), 2);
    let areas = home["areas"].as_array().unwrap();
    assert!(!areas.is_empty(), "your state has areas to send a man to");
    for a in areas {
        assert!(a["code"].as_str().unwrap().starts_with(home["state"].as_str().unwrap()));
    }
    assert!(x["today"].is_string() && x["monday"].is_string());
    assert!(x["coordinator"]["name"].is_string(), "a head coach has a recruiting coordinator");

    // A front for every area the plan sends someone to, in the plan's order.
    let roads = x["roads"].as_array().unwrap();
    let fronts = x["fronts"].as_array().unwrap();
    let mut seen: Vec<&Value> = Vec::new();
    for r in roads {
        if !seen.contains(&&r["area"]["code"]) {
            seen.push(&r["area"]["code"]);
        }
    }
    assert_eq!(fronts.len(), seen.len());
    for (k, f) in fronts.iter().enumerate() {
        assert_eq!(f["n"].as_u64().unwrap(), k as u64 + 1);
        assert_eq!(&f["area"]["code"], seen[k]);
        assert!(f["of"].as_u64().unwrap() >= f["known"].as_u64().unwrap());
        assert!(!f["men"].as_array().unwrap().is_empty());
        assert!(["your call", "new door", "the plan"].contains(&f["kind"].as_str().unwrap()));
    }
    // Where the road runs, it names the day it closes.
    if !x["road"].is_null() {
        assert!(x["road"]["closes"].as_str().unwrap() >= x["monday"].as_str().unwrap());
    }
    // His one call is a call on your list this week, with the standing you have there.
    let to_make = x["calls"].as_array().unwrap().iter().filter(|c| c["state"] == "to make").count();
    if to_make == 0 {
        assert!(x["one_call"].is_null());
    } else {
        assert!(x["one_call"]["who"].is_string() && x["one_call"]["level"].is_string());
        assert_eq!(x["one_call"]["more"].as_u64().unwrap() as usize, to_make - 1);
    }
    // A man sent to a front by code lands in it.
    if let Some(m) = x["men"].as_array().unwrap().iter().find(|m| m["rule"].is_null() && m["out"] == false) {
        let code = areas[0]["code"].clone();
        let day = x["road"]["open_days"].as_array().and_then(|d| d.first().cloned());
        if let Some(day) = day {
            let r = ok(&mut g, "ground_road_set", json!({ "man": m["man"], "area": code, "days": [day] }));
            assert!(r["fronts"].as_array().unwrap().iter().any(|f| f["area"]["code"] == code));
        }
    }
    your_day_tells_only_what_has_happened(&mut g);
    a_call_back_has_its_button(&mut g);
    a_coach_who_picks_up_opens_a_talk(&mut g);
    let _ = std::fs::remove_dir_all(dir);
}

/// A coach you left a message with rings at his hour: the day stops, the
/// stop's card, the week and his page say he's on the line, and taking it
/// opens the talk.
fn a_call_back_has_its_button(g: &mut Game) {
    // His hour is in the school day: the morning's first stop comes before.
    let first = |g: &mut Game| {
        for _ in 0..40 {
            let day = ok(g, "ground_day", json!({}));
            if day["clock"].as_str().unwrap().contains("5 AM") || day["clock"].as_str().unwrap().contains("5:00 AM") {
                return;
            }
            press(g);
        }
        panic!("no morning");
    };
    let mut coaches = Vec::new();
    for school in 0..60 {
        let x = ok(g, "ground_school_people", json!({ "id": school }));
        for p in x["people"].as_array().unwrap() {
            if p["key"]["kind"] == "coach" {
                coaches.push(format!("coach:{}", p["key"]["id"]));
            }
        }
    }
    first(g);
    // The first of them whose call matters enough to stop your day.
    let who = coaches
        .into_iter()
        .find(|who| {
            let _ = g.call("ground_call", &json!({ "who": who }));
            let x = ok(g, "ground_week", json!({}));
            x["waiting"].as_array().unwrap().iter().any(|c| &c["who"] == who)
        })
        .expect("a coach whose call matters");
    let id: u64 = who.split(':').nth(1).unwrap().parse().unwrap();
    let person = ok(g, "ground_person", json!({ "kind": "coach", "id": id }));
    assert_eq!(person["waiting"]["on"], false, "his hour is ahead: {}", person["waiting"]);
    let mut card = Value::Null;
    for _ in 0..20 {
        card = press(g)["card"].clone();
        if !card["caller"].is_null() {
            break;
        }
    }
    assert_eq!(card["caller"]["who"], json!(who), "the day stops for his call");
    assert_eq!(ok(g, "stop_here", json!({}))["caller"]["who"], json!(who));
    let week = ok(g, "ground_week", json!({}));
    let c = week["waiting"].as_array().unwrap().iter().find(|c| c["who"] == json!(who)).unwrap().clone();
    assert!(c["on"] == true && c["again"].is_boolean() && c["time"].is_string(), "{c}");
    let person = ok(g, "ground_person", json!({ "kind": "coach", "id": id }));
    assert_eq!(person["waiting"]["on"], true);
    let r = ok(g, "ground_take", json!({ "id": c["id"] }));
    let s = ok(g, "people_scene", json!({ "id": r["scene"] }));
    assert_eq!(s["kindName"], "A coach's call");
    assert!(!s["picks"].as_array().unwrap().is_empty(), "his talk has its picks");
    assert!(ok(g, "ground_week", json!({}))["waiting"].as_array().unwrap().iter().all(|c| c["who"] != json!(who)));
}

/// One Continue; a meeting that waits goes to your staff first.
fn press(g: &mut Game) -> Value {
    for _ in 0..60 {
        let r = ok(g, "continue", json!({}));
        let Some(id) = r["blocked"]["meeting"].as_u64() else { return r };
        ok(g, "people_hand", json!({ "id": id }));
    }
    panic!("Continue stays blocked");
}

/// The map's "Your day": who moved with why, the calls you missed, the road
/// and the day so far, nothing before its hour.
fn your_day_tells_only_what_has_happened(g: &mut Game) {
    for _ in 0..12 {
        let d = ok(g, "ground_day", json!({}));
        for m in d["moved"].as_array().unwrap() {
            assert!(m["name"].is_string() && m["from"] != m["to"] && m["why"].is_string(), "{m}");
            assert_eq!(m["to"], m["level"], "the morning's level is where he stands: {m}");
        }
        assert!(d["missed"].is_array() && d["today"].is_array() && d["in_flight"].is_array(), "{d}");
        for r in d["road"].as_array().unwrap().iter().chain(d["road_today"].as_array().unwrap()) {
            assert!(r["schools"].as_u64().unwrap() > 0 && r["area"]["name"].is_string(), "{r}");
        }
        let clock = d["clock"].as_str().unwrap().to_string();
        if clock.contains(" 5 AM") || clock.contains("5:00 AM") {
            assert!(d["road_today"].as_array().unwrap().is_empty(), "nobody has been out by 5 AM: {d}");
            assert!(d["today"].as_array().unwrap().is_empty(), "nothing has happened by 5 AM: {d}");
        }
        press(g);
    }
}

/// You ring a head coach at an hour he picks up: it opens as the talk his
/// call back opens as.
fn a_coach_who_picks_up_opens_a_talk(g: &mut Game) {
    let mut coaches = Vec::new();
    for school in 60..160 {
        let Ok(x) = g.call("ground_school_people", &json!({ "id": school })) else { break };
        for p in x["people"].as_array().unwrap() {
            if p["key"]["kind"] == "coach" {
                coaches.push(format!("coach:{}", p["key"]["id"]));
            }
        }
    }
    // The evening, after practice: every coach picks up.
    for _ in 0..12 {
        let clock = ok(g, "ground_day", json!({}))["clock"].as_str().unwrap().to_string();
        if ["7 PM", "7:00 PM", "8 PM", "8:00 PM"].iter().any(|t| clock.contains(t)) {
            break;
        }
        press(g);
    }
    let r = coaches
        .iter()
        .find_map(|who| g.call("ground_call", &json!({ "who": who })).ok().filter(|r| !r["scene"].is_null()))
        .expect("a head coach picks up");
    let s = ok(g, "people_scene", json!({ "id": r["scene"] }));
    assert_eq!(s["kindName"], "A coach's call");
    assert!(!s["picks"].as_array().unwrap().is_empty(), "his talk has its picks");
}
