//! The morning report (hands-on lane J10): when your staff did something in
//! your name yesterday, one letter from your chief of staff says what, why
//! and where the door is, with the man linked; on a day with nothing done
//! there is no letter; the "Who runs what" list shows the same acts.
//!
//! The world's own days can bring acts of their own: an arrest the clock
//! passes while you are away is held for your ruling, and the hold is on
//! the list (hands-on J19). So the letters are counted against the days
//! with acts, and the test's own act is found by its man.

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

/// The days with something done in your name whose letter is due: each
/// has its one letter at 7:30 the next morning, filed once that has come.
fn act_days(g: &Game) -> usize {
    use afm_engine::calendar::Moment;
    let w = g.world.as_ref().unwrap();
    let due = |d: afm_engine::calendar::Date| {
        w.has_come(w.seat_zone().to_eastern(Moment { date: d.add(1), minute: 7 * 60 + 30 }))
    };
    let days: std::collections::BTreeSet<i32> =
        w.front_office.report.acts.iter().filter(|a| due(a.date)).map(|a| a.date.0).collect();
    days.len()
}

#[test]
fn a_morning_letter_tells_what_your_staff_did_and_only_then() {
    let dir = std::env::temp_dir().join(format!("afm-morning-report-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    // Every letter of its own: a calm first month puts them behind the staff note.
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3, "pace": "full" }));
    // Every duty stays yours and the coordinator adds no targets of his
    // own: a staff given the portal really lands the men still in it in
    // February, so the acts on the list are the one this test writes and
    // what the world's own days bring (a held arrest, J19).
    {
        let fo = &mut g.world.as_mut().unwrap().front_office;
        for d in Duty::ALL {
            fo.set_owner(d, Owner::You);
        }
        fo.fill_board = false;
    }

    // A quiet stretch: a letter only for a day something was done.
    ok(&mut g, "holiday", json!({ "days": 2 }));
    let quiet = letters(&mut g);
    assert_eq!(quiet.len(), act_days(&g), "a day with no acts has no letter: {quiet:?}");

    // Your staff signs a man in your name, with its reason (written
    // straight to the list, as `front_office::report` writes it).
    let (id, name, date) = {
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
            gone: None,
        });
        (id, name, date)
    };
    ok(&mut g, "holiday", json!({ "days": 2 }));
    let rows = letters(&mut g);
    assert_eq!(rows.len(), act_days(&g), "one letter for each day something was done: {rows:?}");
    let link = format!("[[p:{id}|{name}]]");
    let (row, l) = rows
        .iter()
        .find_map(|r| {
            let l = ok(&mut g, "letter", json!({ "id": r["id"] }));
            l["table"].to_string().contains(&link).then(|| (r.clone(), l))
        })
        .unwrap_or_else(|| panic!("the man is linked in a letter: {rows:?}"));
    let n = g.world.as_ref().unwrap().front_office.report.on(date).count();
    let moves = if n == 1 { "1 move".to_string() } else { format!("{n} moves") };
    assert!(row["subject"].as_str().unwrap().ends_with(&moves), "{row}");
    let table = l["table"].to_string();
    assert!(table.contains("Your staff reads him 71 to 76"), "his reason, as a range: {table}");
    assert!(table.contains("[[s:portal_desk|Take the portal back"), "the door: {table}");
    assert!(l["role"].as_str().unwrap().contains("Chief of staff"), "{l}");

    // Further quiet days write no second letter, and the list on the
    // front office's screen carries the act with its reason.
    ok(&mut g, "holiday", json!({ "days": 3 }));
    assert_eq!(letters(&mut g).len(), act_days(&g));
    let board = ok(&mut g, "recruit_board", json!({}));
    let acts = board["duties"]["report"].as_array().unwrap();
    assert_eq!(acts.len(), g.world.as_ref().unwrap().front_office.report.acts.len().min(40), "{board}");
    let ours = acts.iter().find(|a| a["screen"] == "portal_desk").unwrap_or_else(|| panic!("{board}"));
    assert_eq!(ours["duty"], "Transfer portal");
    std::fs::remove_dir_all(dir).ok();
}
