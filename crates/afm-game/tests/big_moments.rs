//! The big-moment reveals (screens topic 9, Cain 2026-11-14): the job you
//! are given comes with its facts, a commitment brings his finalists' caps
//! and the why-lines, a walk-on's commitment brings nothing, a reveal is
//! shown once and can be played again, and a job change brings its own.

mod common;

use afm_engine::world::Stage;
use afm_engine::world::front_office::college as fc;
use afm_game::Game;
use afm_game::views::{self, TeamRef};
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

#[test]
fn the_big_moments_carry_their_facts_and_play_again() {
    let dir = std::env::temp_dir().join(format!("afm-big-moments-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));

    // The job you are given: the room's colours, the boss's bar, last season.
    let given = ok(&mut g, "reveals", json!({}));
    assert!(given["recap"].is_null(), "your first stop is no time away: {given}");
    let first = &given["moments"];
    let hire = &first[0];
    assert_eq!(hire["kind"], "hire", "{first}");
    assert_eq!(hire["kicker"], "The job is yours", "{first}");
    assert!(!hire["verdict"].as_str().unwrap().is_empty(), "the boss's bar is the verdict: {first}");
    assert!(hire["facts"].as_array().is_some_and(|f| !f.is_empty()), "last season is a fact: {first}");
    assert_eq!(hire["quiet"], false);

    // It is kept: the list names it, and it plays again on its own.
    let list = ok(&mut g, "reveal_list", json!({}));
    assert_eq!(list.as_array().unwrap().len(), 1, "{list}");
    let again = ok(&mut g, "reveal_again", json!({ "n": list[0]["n"] }));
    assert_eq!(again[0]["name"], hire["name"], "{again}");
    assert_eq!(ok(&mut g, "reveal_again", json!({ "n": 999 })), json!([]));

    ok(&mut g, "continue", json!({ "staff": true }));
    ok(&mut g, "reveals", json!({}));

    // A recruit with three other offers commits to us today, and a walk-on
    // does too: the first gets the hat table, the second gets nothing.
    let (star, walk) = {
        let w = g.world.as_mut().unwrap();
        let Some(TeamRef::College(pi)) = views::mine(w) else { panic!("a college seat") };
        let today = w.today;
        let others: Vec<usize> = (0..w.programs.len()).filter(|&i| i != pi).take(3).collect();
        let free = |k: usize| {
            let p = &w.people[k];
            p.stage == Stage::HighSchool && p.cal.commit.is_none() && p.cal.signed.is_none()
        };
        // The star is under the academic line (lane J17): his reveal says
        // he can't sign as things stand.
        let a = (0..w.people.len())
            .find(|&k| free(k) && fc::short_of_line(w, pi, k).is_some())
            .expect("a high school recruit under the academic line");
        let b = (0..w.people.len()).find(|&k| k != a && free(k)).expect("a second high school recruit");
        w.people[a].stars = 4;
        w.people[a].cal.offers = others;
        w.people[a].cal.commit = Some((pi, today, false));
        w.people[b].stars = 2;
        w.people[b].cal.commit = Some((pi, today, true));
        // Moves written by hand are on none of the kept lists the inbox
        // reads (`world::kept`; the world's own writers note theirs): the
        // lists start again, as a load starts them.
        w.kept = Default::default();
        (w.people[a].name.clone(), w.people[b].name.clone())
    };
    ok(&mut g, "continue", json!({ "staff": true }));
    let got = ok(&mut g, "reveals", json!({}))["moments"].clone();
    let list = got.as_array().unwrap();
    let r = list.iter().find(|r| r["name"] == star.as_str()).unwrap_or_else(|| panic!("his reveal: {got}"));
    assert_eq!(r["kind"], "commit");
    assert!(r["hats"].as_array().unwrap().len() >= 2, "his finalists' caps are on the table: {r}");
    let chosen = r["chosen"].as_u64().unwrap() as usize;
    assert!(chosen < r["hats"].as_array().unwrap().len());
    assert_eq!(r["hats"][chosen]["name"], job_name(&mut g), "the chosen cap is yours: {r}");
    assert!(r["verdict"].as_str().unwrap().contains("over 3 other offers"), "{r}");
    assert!(!r["token"].as_str().unwrap().is_empty(), "his position is the token: {r}");
    assert!(!list.iter().any(|r| r["name"] == walk.as_str()), "a walk-on had no offer, so no reveal: {got}");
    assert_eq!(r["flag"][0], "Can't sign yet", "the academic line is on his reveal: {r}");
    assert!(r["flag"][1].as_str().unwrap().contains("can't sign with you"), "{r}");

    // Away for the rest of the day (sanity check T4): a recruit who commits
    // today comes in the recap of what happened while you were away, not
    // as a show of his own at tomorrow's first stop.
    if g.world.as_ref().unwrap().section() == 5 {
        // From the night's stop a whole day is just the next stop.
        ok(&mut g, "continue", json!({ "staff": true }));
        ok(&mut g, "reveals", json!({}));
    }
    let away = {
        let w = g.world.as_mut().unwrap();
        let Some(TeamRef::College(pi)) = views::mine(w) else { panic!("a college seat") };
        let today = w.today;
        let others: Vec<usize> = (0..w.programs.len()).filter(|&i| i != pi).take(2).collect();
        let p = w
            .people
            .iter_mut()
            .find(|p| p.stage == Stage::HighSchool && p.cal.commit.is_none() && p.cal.signed.is_none())
            .expect("a high school recruit");
        p.stars = 4;
        p.cal.offers = others;
        p.cal.commit = Some((pi, today, false));
        let name = p.name.clone();
        w.kept = Default::default();
        name
    };
    ok(&mut g, "day", json!({}));
    assert!(ok(&mut g, "status", json!({}))["reveals"].as_u64().unwrap() >= 1, "a new recap counts as one to show");
    let back = ok(&mut g, "reveals", json!({}));
    assert!(
        !back["moments"].as_array().unwrap().iter().any(|r| r["name"] == away.as_str()),
        "his commitment is not a show of its own: {back}"
    );
    let recap = &back["recap"];
    assert!(recap["span"].as_str().is_some_and(|s| !s.is_empty()), "{recap}");
    let commits = recap["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["kind"] == "commit")
        .unwrap_or_else(|| panic!("a group of commitments: {recap}"));
    assert_eq!(commits["title"], "Committed to you");
    let row = commits["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == away.as_str())
        .unwrap_or_else(|| panic!("his row: {recap}"));
    assert_eq!(row["about"]["kind"], "player", "his row opens his page: {row}");
    // Handed over once; Big moments keeps it, and it plays on its own.
    assert!(ok(&mut g, "reveals", json!({}))["recap"].is_null());
    let kept = ok(&mut g, "reveal_recap", json!({}));
    assert_eq!(kept["count"], recap["count"], "{kept}");
    let played = ok(&mut g, "reveal_again", json!({ "recap": row["k"] }));
    assert_eq!(played[0]["name"], away.as_str(), "{played}");
    assert!(played[0]["hats"].as_array().unwrap().len() >= 2, "the show is whole: {played}");
    assert!(
        !ok(&mut g, "reveal_list", json!({})).as_array().unwrap().iter().any(|m| m["name"] == away.as_str()),
        "the replay list holds the moments that played"
    );
    std::fs::remove_dir_all(dir).ok();
}

/// The name of your program.
fn job_name(g: &mut Game) -> Value {
    let w = g.world.as_ref().unwrap();
    json!(views::team_name(w, views::mine(w).unwrap()))
}
