//! The scoreboard on screen (sanity check J14): Your legacy carries the
//! whole board, Home's card only what needs you, and each screen a goal's
//! door opens carries that goal's row.

use afm_engine::world::data::Division;
use afm_engine::world::folk::boss::{Goal, GoalKind};
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{World, WorldOptions};
use serde_json::{Value, json};

use crate::Game;

fn you() -> You {
    let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
    serde_json::from_value(json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap()
}

/// A tiny world with your career at a college and three goals from your AD.
fn game() -> Game {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you(), job, 7);
    let (year, today) = (w.year, w.today);
    w.folk.goals.clear();
    for kind in [GoalKind::Wins(8), GoalKind::Grades, GoalKind::Clean] {
        w.folk.goals.push(Goal { kind, season: year, deal: 0, met: None, set_on: today, talk: false, tier: 0 });
    }
    let dir = std::env::temp_dir().join(format!("afm-scoreboard-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = Game::new(dir);
    g.world = Some(w);
    g
}

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

const LIGHTS: [&str; 7] = ["off", "risk", "on", "met", "missed", "not", "coming"];

/// Words a screen must never show.
fn whole(s: &str) -> bool {
    !s.contains(['{', '}'])
        && !s.split(|c: char| !c.is_alphanumeric()).any(|t| ["NaN", "inf", "undefined", "null"].contains(&t))
}

fn rows(v: &Value) -> Vec<Value> {
    v["rows"].as_array().cloned().unwrap_or_default()
}

#[test]
fn the_board_sits_on_your_legacy_and_each_row_reads_whole() {
    let mut g = game();
    let page = ok(&mut g, "legacy_page", json!({}));
    let b = &page["board"];
    assert!(b.is_object(), "the board on Your legacy: {page}");
    let groups = b["groups"].as_array().expect("groups");
    assert_eq!(groups[0]["key"], "boss", "your boss first: {b}");
    assert!(groups[0]["title"].as_str().unwrap().starts_with("Your AD · "), "{}", groups[0]["title"]);
    let all: Vec<Value> = groups.iter().flat_map(rows).collect();
    assert_eq!(b["total"].as_u64().unwrap() as usize, all.len());
    let counted: u64 = b["counts"].as_array().unwrap().iter().map(|c| c["n"].as_u64().unwrap()).sum();
    assert_eq!(counted as usize, all.len(), "every row counted once");
    for r in &all {
        let key = r["light"]["key"].as_str().unwrap();
        assert!(LIGHTS.contains(&key), "{r}");
        for f in ["goal", "sub", "now", "judged", "when"] {
            assert!(whole(r[f].as_str().unwrap_or("")), "{f}: {r}");
        }
        assert!(!r["goal"].as_str().unwrap().is_empty(), "{r}");
        // Every door names its screen and the words on the link.
        if !r["door"].is_null() {
            assert!(r["door"]["screen"].as_str().is_some_and(|s| !s.is_empty()), "{r}");
            assert!(r["door"]["label"].as_str().is_some_and(|s| !s.is_empty()), "{r}");
        }
    }
    // The AD's three goals, each where you act on it.
    let door = |goal: &str| {
        all.iter()
            .find(|r| r["goal"].as_str().unwrap().to_lowercase().contains(goal))
            .map(|r| r["door"]["screen"].clone())
    };
    assert_eq!(door("win at least 8"), Some(json!("schedule")), "{all:?}");
    assert_eq!(door("grades").or_else(|| door("academic")), Some(json!("training")), "{all:?}");
}

#[test]
fn home_shows_what_needs_you_and_each_screen_its_own_goals() {
    let mut g = game();
    let home = ok(&mut g, "legacy_strip", json!({}));
    let total = home["total"].as_u64().unwrap();
    assert!(total > 0, "{home}");
    for r in rows(&home) {
        let key = r["light"]["key"].as_str().unwrap();
        assert!(["off", "risk", "coming"].contains(&key), "Home shows only what needs you: {r}");
    }
    let page = ok(&mut g, "legacy_page", json!({}));
    let all: Vec<Value> = page["board"]["groups"].as_array().unwrap().iter().flat_map(rows).collect();
    // Each screen's strip is exactly the goals whose door opens it.
    for screen in ["schedule", "training", "people", "recruit_board", "standings"] {
        let strip = rows(&ok(&mut g, "legacy_strip", json!({ "screen": screen })));
        let want = all.iter().filter(|r| r["door"]["screen"] == screen).count();
        assert_eq!(strip.len(), want, "{screen}: {strip:?}");
        assert!(strip.iter().all(|r| r["door"]["screen"] == screen), "{screen}");
    }
    let schedule = rows(&ok(&mut g, "legacy_strip", json!({ "screen": "schedule" })));
    assert!(!schedule.is_empty(), "the wins goal on the schedule");
}
