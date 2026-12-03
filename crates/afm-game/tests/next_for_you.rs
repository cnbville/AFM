//! Lane T2 of the seed 402 sanity check: Continue's second gear, "Next for
//! you". Continue still stops at every section (Cain, 2026-10-30); the gear
//! beside it plays the sections through to the next thing that is yours,
//! says what stopped it, and an empty stop says that nothing needs you and
//! what comes next.

mod common;

use afm_engine::calendar::{Moment, zone};
use afm_engine::world::decisions;
use afm_engine::world::desk::Reveal;
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_engine::world::front_office::college::{self, MoneyKind, Mood, Reaction};
use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

/// A college career on the seed-12 world, its takeover's meetings handed on.
fn college_career(tag: &str) -> (Game, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("afm-for-you-{tag}-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    ok(&mut g, "continue", json!({ "staff": true }));
    (g, dir)
}

/// The gear stands when an answer to your NIL number comes back and at a
/// meeting's hour, says why each time, and never passes a meeting that
/// waits.
#[test]
fn next_for_you_stands_at_what_is_yours() {
    let (mut g, dir) = college_career("gear");
    let (meeting, answer_at, hour) = {
        let w = g.world.as_mut().unwrap();
        let z = w.seat_zone();
        let (d1, d2) = (w.today.add(1), w.today.add(2));
        let mut s = Scene::new(Kind::TeamMeeting, d2, "The gear's test meeting");
        s.minute = Some(10 * 60);
        let id = scene::add(w, s);
        // A number you set: his answer comes back at a section stop. The
        // desk is set up first, as the first look at it does (a new job's
        // desk starts empty).
        let answer_at = zone::moment(d1, z.stops(d1)[2]);
        let player = w.people[0].player.id;
        college::ready(w);
        w.front_office.college.reactions.push(Reaction {
            id: player,
            kind: MoneyKind::Deal,
            date: w.today,
            money: 40_000.0,
            mood: Mood::Fine,
            text: String::new(),
            due: Some(answer_at),
        });
        (id, answer_at, z.to_eastern(Moment::at(d2, 10, 0)))
    };
    // The top bar names the next thing that is yours, on your clock.
    let st = ok(&mut g, "status", json!({}));
    assert!(st["for_you"]["what"].as_str().is_some_and(|x| !x.is_empty()), "{}", st["for_you"]);
    assert!(st["for_you"]["when"].as_str().is_some_and(|x| !x.is_empty()), "{}", st["for_you"]);

    let mut stood: Vec<(Moment, Vec<String>)> = Vec::new();
    // Anything but the test's meeting that waits is your staff's here: the
    // next press hands it on and plays on, and where that press stands
    // counts like any other.
    let mut staff = false;
    loop {
        let before = g.world.as_ref().unwrap().now();
        let r = ok(&mut g, "continue", json!({ "until": "yours", "staff": staff }));
        if r.get("blocked").is_some() {
            let w = g.world.as_ref().unwrap();
            if decisions::holding(w).contains(&meeting) {
                assert_eq!(w.now(), hour, "the meeting holds the gear at its hour");
                break;
            }
            staff = true;
            continue;
        }
        staff = false;
        let w = g.world.as_ref().unwrap();
        assert!(w.now() > before, "the gear moved the clock");
        let why: Vec<String> = r["card"]["gear"]["why"]
            .as_array()
            .expect("the card says why it stopped")
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect();
        assert!(!why.is_empty(), "never an empty reason");
        assert!(r["card"]["gear"]["played"].as_str().is_some_and(|x| x.starts_with("From ")), "{}", r["card"]["gear"]);
        assert!(r["card"].get("quiet").is_none(), "a gear stop is never the quiet card");
        stood.push((w.now(), why));
        assert!(stood.len() < 60, "the gear stood at every stop: {stood:?}");
    }
    let at = |m: Moment| stood.iter().find(|x| x.0 == m).map(|x| x.1.join(" | ")).unwrap_or_default();
    assert!(at(answer_at).contains("An answer to your NIL number is back."), "{stood:?}");
    assert!(at(hour).contains("Meeting: The gear's test meeting"), "{stood:?}");
    let _ = std::fs::remove_dir_all(dir);
}

/// The stops the gear plays through are not stops you stand on: a big
/// moment made where you stood when you pressed comes in the recap of what
/// happened while you were away (T4), not full-screen at the gear's stop.
#[test]
fn what_the_gear_plays_through_goes_in_the_recap() {
    let (mut g, dir) = college_career("recap");
    let mut staff = false;
    for _ in 0..80 {
        {
            // A moment made at the stop you stand on, not yet shown.
            let w = g.world.as_mut().unwrap();
            let (today, now) = (w.today, w.now());
            w.career.as_mut().unwrap().desk.reveals.push(Reveal {
                date: today,
                kind: "record".into(),
                name: "The gear's test moment".into(),
                at: Some(now),
                ..Default::default()
            });
        }
        let r = ok(&mut g, "continue", json!({ "until": "yours", "staff": staff }));
        if r.get("blocked").is_some() {
            staff = true;
            continue;
        }
        staff = false;
        if r["card"]["gear"]["passed"].as_u64().unwrap_or(0) > 0 {
            let desk = &g.world.as_ref().unwrap().career.as_ref().unwrap().desk;
            let ours = |v: &[Reveal]| v.iter().any(|x| x.name == "The gear's test moment");
            assert!(desk.fresh_recap().is_some_and(|x| ours(&x.reveals)), "the moment is in the recap");
            assert!(!ours(&desk.reveals), "the moment doesn't play full-screen");
            let _ = std::fs::remove_dir_all(dir);
            return;
        }
    }
    panic!("the gear never played a stop through");
}

/// A stop of Continue with nothing of yours says so on its card and names
/// the next thing that is yours, as the top bar does.
#[test]
fn an_empty_stop_says_nothing_needs_you_and_what_comes_next() {
    let (mut g, dir) = college_career("quiet");
    let mut quiet = None;
    for _ in 0..60 {
        let r = ok(&mut g, "continue", json!({ "staff": true }));
        assert!(r["card"].get("gear").is_none(), "plain Continue is not the gear");
        if r["card"]["quiet"].is_object() {
            quiet = Some(r);
            break;
        }
    }
    let r = quiet.expect("a stop with nothing of yours in ten days");
    let q = &r["card"]["quiet"];
    let text = q["text"].as_str().unwrap();
    assert!(text == "Nothing needs you." || text == "Nothing new needs you.", "{text}");
    assert_eq!(q["next"], r["status"]["for_you"], "the card and the top bar name the same next thing");
    let _ = std::fs::remove_dir_all(dir);
}
