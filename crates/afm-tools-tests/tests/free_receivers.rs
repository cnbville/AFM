//! Receivers with nobody within 7 yards when the ball leaves
//! (`docs/match-engine.md`, "Receivers nobody covers"). Real NFL tracking has
//! 9.5 in 100 dropbacks; the game had 37 when zone men guarded spots, 17 since
//! they cover men. `free_check` prints the whole read.

use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::player::Level;
use afm_tools::free::Read;
use afm_tools::league::test_league;
use afm_tools::schedule::league_pair;
use rayon::prelude::*;
use std::collections::HashMap;

fn read(level: Level) -> Read {
    let teams = test_league(level, 32, 11);
    let positions: HashMap<u32, _> = teams.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.position))).collect();
    // 48 games: 12 left the high schools 90 throws to an open man, and a
    // change nowhere near the throw could flip which was caught more.
    let reads: Vec<Read> = (0..48)
        .into_par_iter()
        .map(|g| {
            let (h, v) = league_pair(g, teams.len());
            let mut s = GameSetup::new(&teams[h], &teams[v], level, 5_000 + g as u64);
            s.record = true;
            let mut read = Read::default();
            read.add(&play_game(&s), &positions);
            read
        })
        .collect();
    let mut all = Read::default();
    reads.into_iter().for_each(|r| all.merge(r));
    all
}

#[test]
fn few_receivers_have_nobody_near_them() {
    // NFL 17, FBS 19 and high school 26 on 60 games; 37, 42 and 50 before.
    for (level, most) in [(Level::NFL, 25.0), (Level::FBS, 26.0), (Level::HS, 38.0)] {
        let r = read(level);
        assert!(r.dropbacks > 300, "{} dropbacks at the {}", r.dropbacks, level.name());
        let free = r.free(|_| true);
        assert!((5.0..most).contains(&free), "{free:.1} free receivers in 100 {} dropbacks", level.name());
        // A throw into a crowd stays harder than one to a free man.
        let caught = |lo: f64, hi: f64| {
            let q: Vec<_> = r.throws.iter().filter(|t| t.near >= lo && t.near < hi).collect();
            q.iter().filter(|t| t.caught).count() as f64 / q.len().max(1) as f64
        };
        assert!(caught(5.0, 99.0) > caught(0.0, 2.0) + 0.05, "{level:?}: {} v {}", caught(5.0, 99.0), caught(0.0, 2.0));
    }
}
