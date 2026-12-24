//! The summer start's first morning (summer start lane SS5,
//! `docs/design/summer-start.md`, section 3, gap 8): a career taken over
//! three weeks before fall camp 2025. The job, the staff, the welcome, the
//! window, Ground's lock and every screen are read on that morning, then
//! again on report day and after a save and a load.

mod common;

use afm_engine::calendar::Date;
use afm_engine::world::World;
use common::ok;
use serde_json::{Value, json};

/// Your program's staff: both coordinators and the position coaches.
fn staff(w: &World, p: usize) -> Vec<Option<usize>> {
    let prog = &w.programs[p];
    [prog.oc, prog.dc].into_iter().chain(prog.position_coaches.iter().copied()).collect()
}

/// Every string in an answer.
fn texts(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|x| texts(x, out)),
        Value::Object(o) => o.values().for_each(|x| texts(x, out)),
        _ => {}
    }
}

fn said(v: &Value) -> Vec<String> {
    let mut out = Vec::new();
    texts(v, &mut out);
    out
}

/// What a page may answer in place of itself on a first summer morning: the
/// Ground's lock, a page of another seat, a season with no game yet.
const MAY_SAY: [(&str, &str); 7] = [
    ("ground_", "Your coordinator has the Ground until 16 January."),
    ("draft_board", ""),
    ("your_numbers", ""),
    ("next_opponent", ""),
    ("money_data", ""),
    ("career_comps", ""),
    ("concepts", ""),
];

#[test]
fn the_first_summer_morning() {
    let dir = std::env::temp_dir().join(format!("afm-summer-{}", std::process::id()));
    let mut g = afm_game::Game::new(dir.clone());
    common::summer_world(&mut g);
    let (camp, today) = {
        let w = g.world.as_ref().unwrap();
        (w.dates.fall_camp, w.today)
    };
    assert_eq!(today, camp.add(-21), "the world stands three weeks before camp");
    assert_eq!((today.year(), g.world.as_ref().unwrap().year), (2025, 2025));

    // The job's file, before you take it: why it is open, and the man who
    // left with the seasons he coached (this one isn't played yet).
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let file = &jobs["jobs"][0];
    assert_eq!(file["summer"]["season"], 2025, "{file}");
    assert!(file["summer"]["why"].as_str().is_some_and(|s| !s.is_empty()), "{file}");
    let p = file["ref"]["id"].as_u64().unwrap() as usize;
    let (before, old) = {
        let w = g.world.as_ref().unwrap();
        (staff(w, p), w.programs[p].head_coach.unwrap())
    };
    let first = g.world.as_ref().unwrap().coaches[old].job.unwrap().first_season();
    assert_eq!(file["coach"]["seasons"], json!((2025 - first).max(0)), "{file}");

    let st = ok(
        &mut g,
        "start_career",
        json!({ "name": "Sam Hollis", "age": 46, "background": "college_assistant", "job": file["ref"], "seed": 3 }),
    );
    assert_eq!(st["ground_winter"], "locked");
    assert_eq!(st["season"], 2025);

    // You: the interim for 2025, a deal through it, and every screen that
    // names your job says so.
    {
        let w = g.world.as_ref().unwrap();
        let me = w.career.as_ref().unwrap().coach;
        assert_eq!(w.career.as_ref().unwrap().interim, Some((p as u32, 2025)));
        assert!(afm_engine::world::staff::interim::is_interim(w, me));
        assert_eq!(w.coaches[me].job.unwrap().first_season(), 2025);
        assert_eq!(w.coaches[me].contract.unwrap().through, 2025);
        // Gap 1: the staff you inherit is the one he left.
        assert_eq!(staff(w, p), before, "the staff stays");
        assert!(before.iter().filter(|c| c.is_some()).count() >= 6, "{before:?}");
    }
    assert_eq!(st["seat"]["role"], "Interim head coach", "{}", st["seat"]);
    let me = g.world.as_ref().unwrap().career.as_ref().unwrap().coach;
    for (cmd, args) in [
        ("market", json!({})),
        ("career_page", json!({})),
        ("life_page", json!({})),
        ("team_page", json!({})),
        ("coach_page", json!({ "id": me })),
    ] {
        let v = ok(&mut g, cmd, args);
        let all = said(&v);
        assert!(all.iter().any(|s| s.to_lowercase().contains("interim head coach")), "{cmd} says interim: {v:#}");
        for wrong in ["Head coach since", "its head coach.", "The search is on", "first day as head coach"] {
            assert!(!all.iter().any(|s| s.contains(wrong)), "{cmd} says {wrong:?}");
        }
    }
    // Nobody searched for you, so no story asks who they will hire, and
    // nothing waits on you this morning.
    assert_eq!(st["stories_need"], 0, "{st}");
    let feed = said(&ok(&mut g, "feed", json!({ "kind": "national" })));
    assert!(!feed.iter().any(|s| s.starts_with("Who will") && s.ends_with("hire?")), "{feed:?}");
    let mail = ok(&mut g, "mail", json!({}));
    let letter =
        mail["rows"].as_array().unwrap().iter().find(|m| m["subject"].as_str().unwrap().starts_with("Welcome to"));
    let letter = letter.unwrap_or_else(|| panic!("a welcome letter: {mail:#}"));
    assert!(letter["preview"].as_str().unwrap().contains("interim head coach"), "{letter}");

    // The transfer window your hire opens runs 30 days in July 2025, and the
    // list of what's due counts them.
    let agenda = ok(&mut g, "people_agenda", json!({}));
    {
        let w = g.world.as_ref().unwrap();
        let (_, open, close) = w.folk.window.expect("a summer hire's window");
        assert_eq!(open.days_to(close) + 1, 30, "{open} to {close}");
        assert!(open > today && close > camp);
    }
    let due = said(&agenda["due"]);
    assert!(due.iter().any(|s| s.ends_with("window opens for your players (30 days)")), "{due:?}");

    // The welcome: nothing on the first day, the staff before the captains,
    // the whole team last, on report day, and no December signees' calls.
    {
        let w = g.world.as_ref().unwrap();
        let t = w.folk.takeover.as_ref().expect("a takeover");
        let scenes: Vec<(Date, String, String)> = t
            .scenes
            .iter()
            .filter_map(|id| w.folk.scenes.iter().find(|s| s.id == *id))
            .map(|s| (s.date, format!("{:?}", s.kind), s.title.clone()))
            .collect();
        assert!(scenes.len() >= 10, "{scenes:?}");
        assert!(scenes.iter().all(|s| s.0 > today && s.0 <= camp), "{scenes:?}");
        let on = |kind: &str| -> Vec<Date> { scenes.iter().filter(|s| s.1 == kind).map(|s| s.0).collect() };
        assert_eq!(on("TeamMeeting"), vec![camp], "{scenes:?}");
        assert!(on("Holdover").iter().max() < on("Leaders").iter().min(), "{scenes:?}");
        assert!(scenes.iter().any(|s| s.2.ends_with("'s interim head coach")), "{scenes:?}");
        let mut days: Vec<Date> = scenes.iter().map(|s| s.0).collect();
        days.sort();
        let most = days.chunk_by(|a, b| a == b).map(|c| c.len()).max().unwrap();
        assert!(most <= 4, "{most} meetings on one day: {scenes:?}");
        // Gap 7: every man on the roster still has a season to play.
        assert!(w.programs[p].roster.len() > 80);
        for &k in &w.programs[p].roster {
            let who = &w.people[k];
            assert!(!afm_engine::world::eligibility::out_of_eligibility(w, who), "{} has no season left", who.name);
        }
    }

    // Ground: the lock page answers with the day it opens, its own pages wait.
    let lock = ok(&mut g, "ground_winter", json!({}));
    assert_eq!(lock["opens"], "2026-01-16", "{lock:#}");
    ok(&mut g, "ground_carousel", json!({}));

    // Planned moves: a man's cut and a coach's release can be filed, and
    // each lands this season.
    let roster = ok(&mut g, "sb_roster", json!({}));
    let man = roster["rows"].as_array().unwrap().last().unwrap()["id"].clone();
    let coach = before.iter().flatten().next().copied().unwrap();
    ok(&mut g, "plan_cut", json!({ "confirmed": true, "id": man, "when": "season" }));
    ok(&mut g, "plan_release", json!({ "confirmed": true, "coach": coach, "when": "regular" }));
    // Cut player on his page has the plan, and doesn't offer it twice.
    let b = ok(&mut g, "profile", json!({ "id": man }))["cut_button"].clone();
    assert!(b["rows"][1]["why"].is_string() && b["rows"][2]["t"] == "His planned cut", "{b:#}");
    let plans = ok(&mut g, "planned", json!({}));
    assert!(plans.to_string().contains("2025"), "{plans:#}");
    ok(&mut g, "plan_take_off", json!({ "confirmed": true, "id": man }));
    ok(&mut g, "plan_take_off", json!({ "confirmed": true, "coach": coach }));

    // Every screen opens, or says why it can't on this morning.
    let calls = common::screens(&mut g);
    let drawn = common::draw(&mut g, &calls);
    let read = |calls: &[(&'static str, Value)], drawn: &[Value], day: &str| {
        for ((cmd, args), v) in calls.iter().zip(drawn) {
            if let Some(e) = v["error"].as_str() {
                let known = MAY_SAY.iter().any(|(c, says)| cmd.starts_with(c) && (says.is_empty() || e == *says));
                assert!(known, "{day}: {cmd} {args}: {e}");
            }
        }
    };
    read(&calls, &drawn, "the first morning");

    // On to report day: the welcome has been held, your staff has worked the
    // Ground, and the lock still holds.
    let mut turns = 0;
    while g.world.as_ref().unwrap().today <= camp && turns < 40 {
        ok(&mut g, "day", json!({}));
        turns += 1;
    }
    {
        let w = g.world.as_ref().unwrap();
        assert!(w.today > camp && w.today < camp.add(7), "{}", w.today);
        assert!(afm_engine::world::staff::interim::is_interim(w, me));
        let left = w.folk.scenes.iter().filter(|s| !s.done && s.date < camp && s.stops).count();
        assert_eq!(left, 0, "the welcome's meetings are held or handed over");
    }
    let lock = ok(&mut g, "ground_winter", json!({}));
    assert_eq!(lock["phase"], "locked", "{lock:#}");
    assert!(lock["people"].as_u64().is_some_and(|n| n > 0), "your staff worked the Ground: {lock:#}");

    // Saved and loaded, it is the same career.
    let kept = ok(&mut g, "save", json!({ "name": "summer" }));
    let path = kept["saved"].as_str().unwrap().to_string();
    let one = ok(&mut g, "status", json!({}));
    let mut h = afm_game::Game::new(dir.clone());
    ok(&mut h, "load", json!({ "path": path }));
    let two = ok(&mut h, "status", json!({}));
    for key in ["today", "season", "seat", "ground_winter", "next"] {
        assert_eq!(one[key], two[key], "{key} after a load");
    }
    let calls = common::screens(&mut h);
    let drawn = common::draw(&mut h, &calls);
    read(&calls, &drawn, "report day, loaded");
    let _ = std::fs::remove_dir_all(&dir);
}
