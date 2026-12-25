//! The team's testing records (Cain 2026-11-15): a coach who takes over a
//! team finds the numbers the staff before him kept, runs his own baseline
//! in his first week, and can call a testing day that costs that day's
//! training.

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
fn a_new_coach_inherits_the_teams_testing_and_can_call_his_own() {
    let t = std::time::Instant::now();
    let dir = std::env::temp_dir().join(format!("afm-testing-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 13, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    println!("world built in {:.0}s", t.elapsed().as_secs_f64());
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(
        &mut g,
        "start_career",
        json!({ "name": "Test Coach", "age": 45, "background": "college_assistant", "job": job, "seed": 3, "home_state": "TX" }),
    );
    // Day one: the staff before yours kept the team's testing days.
    let n = ok(&mut g, "practice", json!({}))["numbers"].clone();
    assert!(n["date"].is_string(), "the team's records: {n}");
    assert_eq!(n["previous"], true, "{n}");
    assert!(!n["rows"].as_array().unwrap().is_empty(), "{n}");
    let inherited = n["date"].as_str().unwrap().to_string();
    let id = n["rows"][0]["id"].as_u64().unwrap();
    // Your staff's first week: its own baseline, with the old days behind it.
    let mut n = n;
    for _ in 0..40 {
        if n["baseline"] == true {
            break;
        }
        ok(&mut g, "continue", json!({ "staff": true }));
        n = ok(&mut g, "practice", json!({}))["numbers"].clone();
    }
    assert_eq!(n["baseline"], true, "{n}");
    assert_eq!(n["previous"], false, "{n}");
    assert!(n["older"].as_array().unwrap().iter().any(|d| d.as_str() == Some(inherited.as_str())), "{n}");
    // His page lists both, newest first.
    let body = ok(&mut g, "sb_body", json!({ "id": id }));
    let tests = body["tests"].as_array().unwrap();
    assert!(tests.len() >= 2, "{body}");
    assert_eq!(tests[0]["who"], "Your baseline", "{tests:?}");
    assert!(tests.iter().any(|x| x["who"] == "Previous staff"), "{tests:?}");
    // Call a testing day: it shows as called, and once the week has run the
    // day's numbers are your staff's.
    let calls = n["calls"].as_array().cloned().unwrap_or_default();
    let pick = calls.iter().find(|c| c["called"] == false).expect("a day to call").clone();
    let n = ok(&mut g, "practice_testing", json!({ "day": pick["day"] }))["numbers"].clone();
    assert!(n["calls"].as_array().unwrap().iter().any(|c| c["day"] == pick["day"] && c["called"] == true), "{n}");
    let day = pick["text"].as_str().unwrap().to_string();
    let mut n = n;
    for _ in 0..60 {
        if n["date"].as_str() == Some(day.as_str()) {
            break;
        }
        ok(&mut g, "continue", json!({ "staff": true }));
        n = ok(&mut g, "practice", json!({}))["numbers"].clone();
    }
    assert_eq!(n["date"].as_str(), Some(day.as_str()), "{n}");
    assert_eq!(n["baseline"], false, "{n}");
    assert_eq!(n["previous"], false, "{n}");
    practice_days_report(&mut g);
    let _ = std::fs::remove_dir_all(&dir);
}

/// What each practice gave back (training topic 8; the hands-on sanity
/// check's 3.5), on the same career: on to spring practice, each practice
/// reports on the Training page once it is over, the week's grades wait
/// for its last practice, and the stop after a practice carries its line.
fn practice_days_report(g: &mut Game) {
    // A day at a time, so a stop falls after a practice is over.
    // Each step's card lists what came since the last stop, so the step
    // that first shows a practice over also carries its Practice row.
    let mut x = ok(g, "practice", json!({}));
    let mut row = None;
    for _ in 0..150 {
        if !x["practice_days"].as_array().unwrap().is_empty() {
            break;
        }
        let r = ok(g, "holiday", json!({ "days": 1 }));
        if let Some(i) = r["card"]["items"].as_array().and_then(|v| v.iter().find(|i| i["k"] == "Practice")) {
            row = Some(i.clone());
        }
        x = ok(g, "practice", json!({}));
    }
    let days = x["practice_days"].as_array().unwrap().clone();
    let weeks: Vec<String> = x["log"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| format!("{} {} snaps, {} days", l["monday"], l["snaps"], l["days"].as_array().map_or(0, |d| d.len())))
        .collect();
    assert!(!days.is_empty(), "no practice reported by {}: {weeks:?}", x["monday"]);
    for d in &days {
        assert!(d["team"]["snaps"].as_u64().unwrap() > 0, "{d}");
        assert!(d["periods"].as_array().is_some_and(|p| !p.is_empty()), "{d}");
    }
    a_period_gives_back(g, &x, &days);
    let week = &x["log"][0];
    assert_eq!(week["monday"], x["monday"], "{week}");
    let charted: u64 = week["days"].as_array().unwrap().iter().map(|d| d["team"]["snaps"].as_u64().unwrap()).sum();
    assert!(charted <= week["snaps"].as_u64().unwrap(), "{week}");
    if week["over"] == false {
        assert!(
            week["best"].as_array().unwrap().is_empty() && week["battles"].as_array().unwrap().is_empty(),
            "{week}"
        );
    }
    let row = row.expect("the stop after a practice says what it gave back");
    assert!(row["x"].as_str().unwrap().starts_with("Practice over:"), "{row}");
}

/// A period of a practice that is over shows its own summary, its film
/// plays, and the week's installs count its reps.
fn a_period_gives_back(g: &mut Game, x: &Value, days: &[Value]) {
    for d in days {
        let team = d["team"]["snaps"].as_u64().unwrap() + d["scrimmage"]["snaps"].as_u64().unwrap_or(0);
        let sum: u64 =
            d["periods"].as_array().unwrap().iter().filter_map(|p| p["gave"]["line"]["snaps"].as_u64()).sum();
        assert_eq!(sum, team, "the periods add up to the day: {d}");
    }
    let (day, p) = days
        .iter()
        .flat_map(|d| d["periods"].as_array().unwrap().iter().map(move |p| (d["day"].clone(), p.clone())))
        .find(|(_, p)| p["gave"]["film"] == true)
        .expect("a period on film");
    let args = json!({ "day": day, "period": p["at"] });
    let f = ok(g, "film_practice", args.clone());
    let plays = f["plays"].as_array().unwrap();
    // One-on-ones are no team snaps: their reps are counted by station.
    let ones = &p["gave"]["ones"];
    let charted = p["gave"]["line"]["snaps"].as_u64().unwrap()
        + ones["rush"].as_u64().unwrap_or(0)
        + ones["routes"].as_u64().unwrap_or(0);
    assert_eq!(plays.len() as u64, charted, "every charted snap is on film: {p}");
    assert!(f["practice"]["title"].as_str().is_some_and(|t| !t.is_empty()), "{f}");
    assert!(plays.iter().all(|s| s["unit"].as_str().is_some_and(|u| !u.is_empty())), "each snap names its unit");
    let mut one = args.clone();
    one["n"] = json!([plays[0]["n"]]);
    let clips = ok(g, "film_practice_plays", one);
    assert_eq!(clips.as_array().unwrap().len(), 1);
    ok(g, "film_practice_grades", args);
    // A practice that isn't over has no film.
    let later = json!({ "day": day.as_i64().unwrap() + 700, "period": 0 });
    assert!(g.call("film_practice", &later).is_err(), "film of a practice to come");
    let rows = x["installed"]["rows"].as_array().expect("the week's installs");
    assert!(rows.iter().any(|r| r["reps"].as_u64().unwrap() > 0), "{rows:?}");
}
