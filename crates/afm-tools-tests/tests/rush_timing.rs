//! The pass rush (`docs/match-engine.md`, "The rush gets there when a real
//! one does"): the passer drops as deep as real ones do and holds the ball
//! about as long, the rush is there when a real one is, and a man with hold
//! of him still has to bring him down. `rush_check` prints the whole read.

use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::player::Level;
use afm_tools::league::test_league;
use afm_tools::rush_timing::Read;
use afm_tools::schedule::league_pair;
use rayon::prelude::*;

#[test]
fn the_rush_gets_there_when_a_real_one_does() {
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
        // Real NFL dropbacks (`rush_timing.json`): 7.5 yards deep after two
        // seconds and still holding it on 29% after three (18% before).
        let deep = all.mean(3, 0);
        assert!(deep > 7.0 && deep < 8.5, "{level:?}: the passer {deep:.1} yards deep after 2 s");
        let held = all.held(5);
        assert!(held > 0.22 && held < 0.45, "{level:?}: {:.1}% still hold the ball after 3 s", 100.0 * held);
        // The nearest rusher after two and a half seconds: real 3.2 yards.
        let near = all.mean(4, 2);
        assert!(near > 2.6 && near < 3.9, "{level:?}: the nearest rusher {near:.1} yards off after 2.5 s");
        // The middle sack: real 4.1 seconds, 2.4 before; he goes down 1.3
        // seconds after a rusher gets within a yard and a half.
        let sack = all.sack_time();
        assert!(sack > 3.4 && sack < 5.4, "{level:?}: the middle sack after {sack:.1} s");
        let (down, thrown, until) = all.on_him();
        assert!(until > 0.8 && until < 2.4, "{level:?}: down {until:.1} s after a rusher gets there");
        assert!(down > 0.25 && down < 0.62, "{level:?}: sacked {down:.2} of the time a rusher gets there");
        assert!(thrown > 0.25, "{level:?}: still thrown {thrown:.2} of the time");
    }
}
