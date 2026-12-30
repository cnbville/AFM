//! Throws (`docs/match-engine.md`, "The ball gets there in time"): the ball
//! is in the air as long as real ones are, so defenders get no more time to
//! close on the receiver than real ones do, a covered man holds fewer than an
//! open one, and flats are caught at the line. `throw_check` prints the whole
//! read.

use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::player::Level;
use afm_tools::league::test_league;
use afm_tools::schedule::league_pair;
use afm_tools::throws::{Read, mean, share};
use rayon::prelude::*;

#[test]
fn the_ball_gets_there_in_time() {
    // Arms are weaker below the NFL, so the ball takes longer there: seconds
    // in the air at 10 to 20 yards along the ground, and the share of throws
    // that get there with a man on the receiver.
    for (level, longest, most) in [(Level::NFL, 0.8, 0.14), (Level::FBS, 0.9, 0.17), (Level::HS, 1.12, 0.195)] {
        let teams = test_league(level, 32, 11);
        let reads: Vec<Read> = (0..60)
            .into_par_iter()
            .map(|g| {
                let (h, v) = league_pair(g, teams.len());
                let mut s = GameSetup::new(&teams[h], &teams[v], level, 7_000 + g as u64);
                (s.record, s.routes) = (true, true);
                let mut read = Read::default();
                read.add(&play_game(&s));
                read
            })
            .collect();
        let mut all = Read::default();
        reads.into_iter().for_each(|r| all.merge(r));
        // Real NFL passes: 0.71 seconds. The throwing motion used to count
        // twice, another 0.28.
        let short = mean(&all.of(|t| t.thrown >= 10.0 && t.thrown < 20.0), |t| t.flight);
        assert!(short > 0.5 && short < longest, "{level:?}: {short:.2} s in the air at 10 to 20 yards");
        // With a man on him as it gets there: real NFL 8.5%, 18% before.
        let tight = share(&all.throws, |t| t.near < 0.75);
        assert!(tight < most, "{level:?}: {:.1}% of throws get there with a man on him", 100.0 * tight);
        // The nearer his man, the less he catches: real 32%, 63% and 86%.
        let caught = |lo: f64, hi: f64| share(&all.of(|t| t.near >= lo && t.near < hi), |t| t.caught);
        let (on_him, a_step, free) = (caught(0.0, 0.75), caught(1.5, 2.25), caught(4.0, 99.0));
        assert!(
            on_him + 0.08 < a_step && a_step + 0.08 < free,
            "{level:?}: caught {on_him:.2} with a man on him, {a_step:.2} a step off, {free:.2} free"
        );
        assert!(on_him < 0.5, "{level:?}: {on_him:.2} caught with a man on him");
        // Flats: real ones are caught at the line, 3% past 5 yards.
        let flat = all.of(|t| t.flat);
        assert!(flat.len() > 60, "{level:?}: {} flats", flat.len());
        let deep = share(&flat, |t| t.air > 5.0);
        assert!(deep < 0.12, "{level:?}: {:.0}% of flats go past 5 yards", 100.0 * deep);
    }
}
