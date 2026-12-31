//! The summer start's first morning (summer start lane SS5,
//! `docs/design/summer-start.md`, section 3, gap 8): a career taken over
//! three weeks before fall camp 2025. The job, the staff, the welcome, the
//! window, Ground's lock and every screen are read on that morning, then
//! again on report day and after a save and a load.

mod common;

use afm_engine::calendar::Date;
use afm_engine::world::World;
use afm_engine::world::folk::scene::{Kind, Scene};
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
    // left with the seasons he coached (this one isn't played yet), or his
    // name where a summer exit took him before you came.
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let file = &jobs["jobs"][0];
    assert_eq!(file["summer"]["season"], 2025, "{file}");
    assert!(file["summer"]["why"].as_str().is_some_and(|s| !s.is_empty()), "{file}");
    let p = file["ref"]["id"].as_u64().unwrap() as usize;
    let (before, old) = {
        let w = g.world.as_ref().unwrap();
        (staff(w, p), w.programs[p].head_coach)
    };
    match old {
        Some(old) => {
            let first = g.world.as_ref().unwrap().coaches[old].job.unwrap().first_season();
            assert_eq!(file["coach"]["seasons"], json!((2025 - first).max(0)), "{file}");
            assert!(file["summer"]["left"].is_null(), "{file}");
        }
        None => assert!(file["summer"]["left"].as_str().is_some_and(|s| !s.is_empty()), "{file}"),
    }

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
        ("dashboard", json!({})),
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
            // A coach who left before you came left a dated line on the wire
            // that day, and it stays there as the school's past news.
            if wrong == "The search is on" && old.is_none() {
                continue;
            }
            let line = all.iter().find(|s| s.contains(wrong));
            assert!(line.is_none(), "{cmd} says {wrong:?}: {line:?}");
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
        // A man arrested in July waits on your ruling; that is no welcome.
        let ruling = |s: &Scene| s.kind == Kind::Discipline;
        let left: Vec<String> = w
            .folk
            .scenes
            .iter()
            .filter(|s| !s.done && s.date < camp && s.stops && !ruling(s))
            .map(|s| format!("{} {:?} {}", s.date, s.kind, s.title))
            .collect();
        assert!(left.is_empty(), "the welcome's meetings are held or handed over: {left:?}");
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

/// A pro job picked in a summer world (summer start question 4): the job
/// says the day it starts, can't be taken in July, and is taken on 1 January
/// 2026 in the world played on, with the 2025 season behind it.
#[test]
fn a_pro_job_in_a_summer_world_starts_on_new_years_day() {
    let dir = std::env::temp_dir().join(format!("afm-summer-pro-{}", std::process::id()));
    let mut g = afm_game::Game::new(dir.clone());
    common::summer_world(&mut g);
    assert_eq!(ok(&mut g, "setup", json!({}))["pro_start"], "2026-01-01");
    let you = json!({ "name": "Sam Hollis", "age": 46, "background": "college_assistant", "seed": 3 });
    let take = |job: &Value, start: &str| {
        let mut a = you.clone();
        a["job"] = job.clone();
        a["start"] = json!(start);
        a["role"] = json!("oc");
        a
    };
    let club = ok(&mut g, "jobs", json!({ "level": "nfl" }))["jobs"][0]["ref"].clone();
    let other = ok(&mut g, "jobs", json!({ "level": "other" }))["jobs"][0]["ref"].clone();
    let market = ok(&mut g, "gz_jobs", json!({ "level": "nfl" }))["jobs"][0]["ref"].clone();
    for (cmd, a) in [
        ("start_career", take(&club, "head")),
        ("start_career_seat", take(&club, "head")),
        ("start_career_seat", take(&club, "assistant")),
        ("start_career_seat", take(&other, "head")),
        ("start_career_seat", take(&market, "ground")),
    ] {
        let e = g.call(cmd, &a).expect_err("no pro job starts in July");
        assert!(e.contains("Pro clubs hire in the winter"), "{cmd} {a}: {e}");
    }
    assert!(g.world.as_ref().unwrap().career.is_none());

    // The world plays on to 1 January beside the game, as its own world.
    let worlds = dir.join("worlds");
    std::fs::create_dir_all(&worlds).unwrap();
    let summer = worlds.join("world-2025-seed31-1y-takeover.afmworld");
    afm_game::setup::write(g.world.as_ref().unwrap(), &summer).unwrap();
    let r = ok(&mut g, "play_on", json!({ "path": summer.display().to_string() }));
    assert_eq!(r["name"], "world-2025-seed31-1y-takeover-jan2026");
    let done = loop {
        let j = ok(&mut g, "job", json!({}));
        if j["finished"] == true {
            break j;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    };
    assert!(done["error"].is_null(), "{done}");
    ok(&mut g, "open_world", json!({ "path": done["path"] }));
    {
        let w = g.world.as_ref().unwrap();
        assert_eq!(w.today, Date::ymd(2026, 1, 1));
        assert_eq!((w.year, w.options.start_year, w.options.history_years), (2025, 2026, 2));
        assert_eq!(w.history_left(), 0);
    }
    assert!(ok(&mut g, "setup", json!({}))["pro_start"].is_null());
    let jobs = ok(&mut g, "jobs", json!({ "level": "nfl" }));
    let file = jobs["jobs"].as_array().unwrap().iter().find(|j| j["ref"] == club).unwrap();
    let games: u32 = file["record"].as_str().unwrap().split('-').map(|n| n.parse::<u32>().unwrap()).sum();
    assert!(games >= 15, "the 2025 season is on his record: {file}");
    assert_eq!(file["playoffs"], "Season not over", "{file}");
    assert!(file["calendar"].as_str().unwrap().matches("2026").count() == 3, "the offseason ahead: {file}");
    let st = ok(&mut g, "start_career_seat", take(&club, "head"));
    assert_eq!(st["seat"]["role"], "Head coach", "{st}");
    ok(&mut g, "day", json!({}));

    // Played on once: the 1 January world has no summer left to play from.
    let e = g.call("play_on", &json!({ "path": done["path"] })).unwrap_err();
    assert!(e.contains("already stands on 1 January"), "{e}");
    // The summer world is as it was: a college job there still starts in July.
    ok(&mut g, "open_world", json!({ "path": summer.display().to_string() }));
    let college = ok(&mut g, "jobs", json!({ "level": "college" }))["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career_seat", take(&college, "head"));
    let w = g.world.as_ref().unwrap();
    assert_eq!((w.today.year(), w.today.month()), (2025, 7));
    let _ = std::fs::remove_dir_all(&dir);
}
