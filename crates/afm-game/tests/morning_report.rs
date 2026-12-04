//! The morning report (hands-on lane J10): when your staff did something in
//! your name yesterday, one letter from your chief of staff says what, why
//! and where the door is, with the man linked; on a day with nothing done
//! there is no letter; the "Who runs what" list shows the same acts.

mod common;

use afm_engine::world::Stage;
use afm_engine::world::front_office::report::{Act, Door};
use afm_engine::world::front_office::{Duty, Owner};
use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

fn letters(g: &mut Game) -> Vec<Value> {
    let all = ok(g, "mail", json!({}))["rows"].as_array().unwrap().clone();
    all.into_iter().filter(|r| r["subject"].as_str().is_some_and(|s| s.starts_with("Your staff, yesterday"))).collect()
}

#[test]
fn a_morning_letter_tells_what_your_staff_did_and_only_then() {
    let dir = std::env::temp_dir().join(format!("afm-morning-report-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    // Every duty stays yours and the coordinator adds no targets of his
    // own: a staff given the portal really lands the men still in it in
    // February, so the only act on the list is the one this test writes.
    {
        let fo = &mut g.world.as_mut().unwrap().front_office;
        for d in Duty::ALL {
            fo.set_owner(d, Owner::You);
        }
        fo.fill_board = false;
    }

    // A quiet stretch: nothing done, no letter.
    ok(&mut g, "holiday", json!({ "days": 2 }));
    assert!(letters(&mut g).is_empty(), "a day with no acts has no letter");

    // Your staff signs a man in your name, with its reason (written
    // straight to the list, as `front_office::report` writes it).
    let (id, name) = {
        let w = g.world.as_mut().unwrap();
        let p = w.people.iter().find(|p| p.stage == Stage::College).unwrap();
        let (id, name) = (p.player.id, p.name.clone());
        let date = w.today;
        w.front_office.report.acts.push(Act {
            date,
            duty: Duty::Portal,
            who: Some((id, name.clone())),
            what: format!("Landed {name}, LB from Elsewhere State"),
            why: "your staff reads him 71 to 76, at or above the bar for your LB room".into(),
            door: Door::to("portal_desk", "Take the portal back, or let him go from the roster"),
        });
        (id, name)
    };
    ok(&mut g, "holiday", json!({ "days": 2 }));
    let rows = letters(&mut g);
    assert_eq!(rows.len(), 1, "one letter for the one day something was done: {rows:?}");
    assert!(rows[0]["subject"].as_str().unwrap().ends_with("1 move"), "{}", rows[0]);
    let l = ok(&mut g, "letter", json!({ "id": rows[0]["id"] }));
    let table = l["table"].to_string();
    assert!(table.contains(&format!("[[p:{id}|{name}]]")), "the man is linked: {table}");
    assert!(table.contains("Your staff reads him 71 to 76"), "his reason, as a range: {table}");
    assert!(table.contains("[[s:portal_desk|Take the portal back"), "the door: {table}");
    assert!(l["role"].as_str().unwrap().contains("Chief of staff"), "{l}");

    // Further quiet days write no second letter, and the list on the
    // front office's screen carries the act with its reason.
    ok(&mut g, "holiday", json!({ "days": 3 }));
    assert_eq!(letters(&mut g).len(), 1);
    let board = ok(&mut g, "recruit_board", json!({}));
    let acts = board["duties"]["report"].as_array().unwrap();
    assert_eq!(acts.len(), 1, "{board}");
    assert_eq!(acts[0]["screen"], "portal_desk");
    assert_eq!(acts[0]["duty"], "Transfer portal");
    std::fs::remove_dir_all(dir).ok();
}
