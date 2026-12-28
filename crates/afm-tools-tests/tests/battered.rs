//! A battered passer (Gen 2 decision D07) against the real ones: what his
//! next dropback looks like after a sack and after a hit as he threw,
//! within the same passer, defense, down and distance
//! (`afm_tools::battered`; `AFM_BATTERED=1 match_check` prints it all).

use afm_engine::game::quick_game;
use afm_engine::player::Level;
use afm_engine::same::Same;
use afm_tools::battered::{read, rows};
use afm_tools::league::test_league;
use rayon::prelude::*;

/// A sack shows on the next dropback about as it does with real passers
/// and is gone two later. The bands are the build's own widened by the luck
/// of this many games.
#[test]
fn battered_passers_match_the_real_ones() {
    let teams = test_league(Level::NFL, 32, 21);
    let games = 1_360;
    let sides: Vec<(usize, usize)> = (0..games)
        .map(|g| {
            let round = 1 + (g / 32) % 31;
            (g % 32, (g % 32 + round) % 32)
        })
        .collect();
    let results: Vec<_> = sides
        .par_iter()
        .enumerate()
        .map(|(g, &(h, a))| quick_game(&teams[h], &teams[a], Level::NFL, 21_000_063 + g as u64))
        .collect();
    let read = read(&rows(&results, &sides));
    for e in &read {
        println!(
            "{:38} after a sack {:+.3} ({:.3}), two later {:+.3} | after a hit {:+.3}",
            e.what, e.sack[0].0, e.sack[0].1, e.sack[2].0, e.hit[0].0
        );
    }
    let [air, _, deep, out, _, screens, _] = &read[..] else { panic!("{} rows", read.len()) };
    // Real passers: -0.60 yards, -1.7 points, -0.056 seconds, +2.1 points.
    for (e, lo, hi) in [(air, -0.85, -0.35), (deep, -2.4, -1.0), (out, -0.08, -0.03), (screens, 1.0, 3.5)] {
        let (v, luck) = e.sack[0];
        assert!((lo - 2.0 * luck..=hi + 2.0 * luck).contains(&v) && v * lo.same_signum() > 0.0, "{}: {v}", e.what);
        // Two dropbacks later nothing is left of it.
        let (v, luck) = e.sack[2];
        assert!(v.abs() < 3.0 * luck, "{} two later: {v}", e.what);
    }
}
