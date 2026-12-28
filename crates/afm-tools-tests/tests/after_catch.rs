//! The moments after a catch (`docs/match-engine.md`, "The moments after a
//! catch"): real NFL tracking has a receiver up a second with his nearest man
//! 1.25 to 1.75 yards away as he catches it. The game had him down in the
//! tick he caught it. `catch_check` prints the whole read.

use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::player::Level;
use afm_tools::catches::{Read, summary};
use afm_tools::league::test_league;
use afm_tools::schedule::league_pair;
use rayon::prelude::*;

#[test]
fn a_tackler_has_to_get_to_him_after_the_catch() {
    for level in [Level::NFL, Level::FBS, Level::HS] {
        let teams = test_league(level, 32, 11);
        let reads: Vec<Read> = (0..60)
            .into_par_iter()
            .map(|g| {
                let (h, v) = league_pair(g, teams.len());
                let mut s = GameSetup::new(&teams[h], &teams[v], level, 7_000 + g as u64);
                s.record = true;
                let mut read = Read::default();
                read.add(&play_game(&s));
                read
            })
            .collect();
        let mut all = Read::default();
        reads.into_iter().for_each(|r| all.merge(r));
        let near = |lo: f64, hi: f64| all.of(|c| c.air >= 0.0 && c.near >= lo && c.near < hi);
        let (by_him, a_step_off, free) = (near(0.0, 1.0), near(1.5, 2.5), near(5.0, 99.0));
        assert!(a_step_off.len() > 80, "{level:?}: {} catches a step off", a_step_off.len());
        // Before: down within a fifth of a second 83% of the time at the NFL.
        let (_, down, yac) = summary(&a_step_off);
        assert!(down < DOWN, "{level:?}: {down:.2} down at once with a man a step off");
        // Room still pays: the nearer his man, the less he gains.
        let (tight, open) = (summary(&by_him).2, summary(&free).2);
        assert!(tight < yac && yac < open, "{level:?}: {tight:.1}, {yac:.1}, {open:.1} yards after the catch");
        // A catch in the end zone gains nothing after it, never a loss.
        let lost = all.catches.iter().filter(|c| c.yac < -5.0).count() as f64 / all.catches.len() as f64;
        assert!(lost < 0.01, "{level:?}: {lost:.3} of catches lose five yards");
    }
}

const DOWN: f64 = 0.62;
