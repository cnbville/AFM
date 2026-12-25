//! Cain 2026-11-14: a pop-up said a player committed, and nothing was in the
//! inbox (or it came hours later). The pop-up (the reveal) and the letter
//! are now one event: the letter is stamped at the stop that shows the news,
//! and the pop-up is held until its letter is filed. Several commitments of
//! one day are one list.

mod common;

use afm_engine::world::Stage;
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
fn a_commitment_pop_up_and_its_letter_arrive_at_the_same_stop() {
    let dir = std::env::temp_dir().join(format!("afm-inbox-commit-sync-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    // Reveals handed over so far (the welcome) are not the ones under test.
    ok(&mut g, "reveals", json!({}));
    ok(&mut g, "continue", json!({ "staff": true }));
    ok(&mut g, "reveals", json!({}));

    // A four-star senior commits to us today, in the middle of the day.
    let (name, id) = {
        let w = g.world.as_mut().unwrap();
        let Some(TeamRef::College(pi)) = views::mine(w) else { panic!("a college seat") };
        let today = w.today;
        let p = w
            .people
            .iter_mut()
            .find(|p| p.stage == Stage::HighSchool && p.cal.commit.is_none() && p.cal.signed.is_none())
            .expect("a high school recruit");
        p.stars = 4;
        p.cal.commit = Some((pi, today, false));
        let him = (p.name.clone(), p.player.id);
        // A move written by hand is on none of the kept lists the inbox
        // reads (`world::kept`; the world's own writers note theirs): the
        // lists start again, as a load starts them.
        w.kept = Default::default();
        him
    };
    ok(&mut g, "continue", json!({ "staff": true }));
    {
        let w = g.world.as_ref().unwrap();
        let l = w.local_now();
        assert_eq!(l.date, w.today, "the stop is on the same day");
        assert!(l.minute < 21 * 60, "a stop before the evening hour the letter used to wait for: {}", l.minute);
    }
    let reveals = ok(&mut g, "reveals", json!({}))["moments"].clone();
    let popped = reveals.as_array().unwrap().iter().any(|r| r["name"] == name.as_str() && r["kind"] == "commit");
    let mail = ok(&mut g, "mail", json!({}));
    let lettered = mail["rows"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["subject"].as_str().is_some_and(|s| s.starts_with("Commitment:") && s.ends_with(&name)));
    assert!(lettered, "the commitment is in the inbox at the stop that shows it (id {id}): {mail}");
    assert!(popped, "the pop-up shows with it: {reveals}");

    // Told once: another stop writes neither again.
    ok(&mut g, "continue", json!({ "staff": true }));
    assert!(
        !ok(&mut g, "reveals", json!({}))["moments"].as_array().unwrap().iter().any(|r| r["name"] == name.as_str()),
        "the pop-up is not shown twice"
    );
    let mail = ok(&mut g, "mail", json!({}));
    let n = mail["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["subject"].as_str().is_some_and(|s| s.starts_with("Commitment:") && s.ends_with(&name)))
        .count();
    assert_eq!(n, 1, "one letter, not two: {mail}");

    // Two more on one day: one list, not a letter each.
    let names: Vec<String> = {
        let w = g.world.as_mut().unwrap();
        let Some(TeamRef::College(pi)) = views::mine(w) else { panic!("a college seat") };
        let today = w.today;
        let names = w
            .people
            .iter_mut()
            .filter(|p| p.stage == Stage::HighSchool && p.cal.commit.is_none() && p.cal.signed.is_none())
            .take(2)
            .map(|p| {
                p.stars = 3;
                p.cal.commit = Some((pi, today, false));
                p.name.clone()
            })
            .collect();
        w.kept = Default::default();
        names
    };
    ok(&mut g, "continue", json!({ "staff": true }));
    let reveals = ok(&mut g, "reveals", json!({}))["moments"].clone();
    for name in &names {
        assert!(
            reveals.as_array().unwrap().iter().any(|r| r["name"] == name.as_str() && r["kind"] == "commit"),
            "each still has his pop-up: {reveals}"
        );
    }
    let mail = ok(&mut g, "mail", json!({}));
    let rows = mail["rows"].as_array().unwrap();
    let lists: Vec<&Value> = rows.iter().filter(|r| r["subject"].as_str() == Some("Commitments: 2 players")).collect();
    assert_eq!(lists.len(), 1, "one list for the two: {mail}");
    for name in &names {
        assert!(
            !rows
                .iter()
                .any(|r| r["subject"].as_str().is_some_and(|s| s.starts_with("Commitment:") && s.ends_with(name))),
            "no letter of his own: {mail}"
        );
    }
    std::fs::remove_dir_all(dir).ok();
}
