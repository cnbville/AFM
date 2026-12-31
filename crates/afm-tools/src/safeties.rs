//! How deep the safeties stand and how they come down on a run, by yards to
//! the goal line, read from the frames the way NFL player tracking was
//! (`data/real-world/red_zone.json`, `docs/match-engine.md`, "The short
//! field").

use crate::league::test_league;
use crate::schedule::league_pair;
use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::game::stats::PlayType;
use afm_engine::player::Level;
use afm_engine::positions::Position;
use rayon::prelude::*;
use std::collections::BTreeMap;

/// Yards to the goal line, as the real table is cut.
pub const FROM: [(&str, f64, f64); 7] = [
    ("1-5", 0.0, 5.5),
    ("6-10", 5.5, 10.5),
    ("11-15", 10.5, 15.5),
    ("16-20", 15.5, 20.5),
    ("21-35", 20.5, 35.5),
    ("36-60", 35.5, 60.5),
    ("61-85", 60.5, 85.5),
];
/// Which snaps to read: called runs, or dropbacks by the coverage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Snaps {
    Runs,
    Man,
    Zone,
}

/// Tenths of a second after the snap.
pub const STEPS: [usize; 6] = [0, 5, 10, 15, 20, 25];

/// One line of the table: safeties read at the snap, and their mean depth
/// past the line of scrimmage at each step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Row {
    pub men: usize,
    pub depth: [f64; 6],
}

/// Every defender of these positions at least `least` yards deep at the snap,
/// on called runs or on dropbacks in man or zone.
pub fn read(level: Level, games: usize, seed: u32, at_spot: &[Position], least: f64, snaps: Snaps) -> [Row; 7] {
    let teams = test_league(level, 32, seed);
    let positions: BTreeMap<u32, Position> =
        teams.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.position))).collect();
    let all: Vec<[([f64; 6], [f64; 6]); 7]> = (0..games)
        .into_par_iter()
        .map(|g| {
            let (h, v) = league_pair(g, teams.len());
            let mut s = GameSetup::new(&teams[h], &teams[v], level, 55_000 + g as u64);
            s.record = true;
            let r = play_game(&s);
            let mut sums = [([0.0; 6], [0.0; 6]); 7];
            for (n, frames) in &r.frames {
                let Some(p) = r.stats.plays.iter().find(|p| p.n == *n) else { continue };
                let dropback = matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble);
                let wanted = match snaps {
                    Snaps::Runs => p.kind == PlayType::Run,
                    Snaps::Man => dropback && p.coverage_man,
                    Snaps::Zone => dropback && !p.coverage_man,
                };
                if !wanted || p.nullified || p.call.to_lowercase().contains("kneel") {
                    continue;
                }
                let Some(b) = FROM.iter().position(|f| p.yardline_100 >= f.1 && p.yardline_100 < f.2) else { continue };
                let line = 100.0 - p.yardline_100;
                for &d in p.on_field.iter().flatten().filter(|d| positions.get(d).is_some_and(|p| at_spot.contains(p)))
                {
                    let at = |k: usize| frames.get(k)?.players.iter().find(|q| q.0 == d).map(|q| f64::from(q.1) - line);
                    if at(0).is_none_or(|x| x < least) {
                        continue;
                    }
                    for (n, &k) in STEPS.iter().enumerate() {
                        if let Some(x) = at(k) {
                            sums[b].0[n] += x;
                            sums[b].1[n] += 1.0;
                        }
                    }
                }
            }
            sums
        })
        .collect();
    std::array::from_fn(|b| {
        let n: [f64; 6] = std::array::from_fn(|k| all.iter().map(|s| s[b].1[k]).sum());
        Row {
            men: n[0] as usize,
            depth: std::array::from_fn(|k| all.iter().map(|s| s[b].0[k]).sum::<f64>() / n[k].max(1.0)),
        }
    })
}
