//! An autosave never hangs, whatever the game's other threads are doing when
//! it starts (2026-12-25; GitHub's tests had one stuck for good). The save is
//! written by a forked copy of the game, where a lock held by any other
//! thread at that instant stays shut forever (`autosave.rs`, "Waits for
//! nobody"). So real autosaves here, each begun while other threads start
//! and end. About one in a hundred hung this way before the fix, so this is
//! the whole path in a busy game; the engine's `tests/crew.rs` is what
//! catches the hang itself, thousands of copies at a time.

#![cfg(unix)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use afm_engine::world::data::Division;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{World, WorldOptions};
use afm_game::Game;
use serde_json::json;

/// A tiny invented career, enough for a whole save.
fn world() -> World {
    let mut w =
        World::empty(WorldOptions { seed: 5, scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
    let you: You = serde_json::from_value(json!({
        "name": "Busy Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap();
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you, job, 7);
    w
}

#[test]
fn no_autosave_hangs_while_other_threads_start_and_end() {
    // How long to keep trying: `AFM_COPIES_SECS` for a long hunt by hand.
    let long = std::env::var("AFM_COPIES_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(5);
    let home = std::env::temp_dir().join(format!("afm-copies-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let mut g = Game::new(home.clone());
    g.world = Some(world());
    g.autosave.every = Duration::ZERO;
    let done = AtomicBool::new(false);
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                while !done.load(Ordering::Relaxed) {
                    std::thread::scope(|t| {
                        for _ in 0..4 {
                            t.spawn(|| std::hint::black_box(vec![1u8; 4096]));
                        }
                    });
                }
            });
        }
        let (start, mut saves) = (Instant::now(), 0);
        let mut stuck = None;
        while start.elapsed() < Duration::from_secs(long) {
            g.autosave.touch("day");
            assert_eq!(g.call("autosave_tick", &json!({})).unwrap()["state"], "saving");
            let from = Instant::now();
            let end = loop {
                let now = g.call("autosave_status", &json!({})).unwrap();
                if now["state"] != "saving" || from.elapsed() > Duration::from_secs(30) {
                    break now;
                }
                std::thread::sleep(Duration::from_millis(1));
            };
            if end["state"] != "saved" {
                stuck = Some(end);
                break;
            }
            saves += 1;
        }
        // The others end first, or a failed check would wait for them.
        done.store(true, Ordering::Relaxed);
        g.autosave.cancel();
        println!("{saves} autosaves");
        assert_eq!(stuck, None, "autosave {} didn't end", saves + 1);
    });
    let _ = std::fs::remove_dir_all(&home);
}
