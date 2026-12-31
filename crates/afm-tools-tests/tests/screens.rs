//! Screens against the real ones (`data/real-world/screens.json`, NFL
//! 2022-25): how often they are called, who they go to and what they gain.

use afm_engine::game::GameResult;
use afm_engine::game::stats::PlayType;
use afm_engine::game::{playbook::PASS_CONCEPTS, quick_game};
use afm_engine::player::Level;
use afm_engine::same::Same;
use afm_tools::league::test_league;
use rayon::prelude::*;

fn games(level: Level, n: usize) -> Vec<GameResult> {
    let teams = test_league(level, 32, 21);
    (0..n)
        .into_par_iter()
        .map(|g| {
            let (h, a) = (g % 32, (g % 32 + 1 + (g / 32) % 31) % 32);
            quick_game(&teams[h], &teams[a], level, 26_120_000 + g as u64)
        })
        .collect()
}

/// Plays, yards and squared yards of one kind of dropback.
#[derive(Clone, Copy, Default)]
struct Kind(f64, f64, f64);

impl Kind {
    fn add(&mut self, y: f64) {
        self.0 += 1.0;
        self.1 += y;
        self.2 += y * y;
    }
    fn mean(&self) -> f64 {
        self.1 / self.0
    }
    fn luck(&self) -> f64 {
        ((self.2 / self.0 - self.mean().same_powi(2)) / self.0).sqrt()
    }
}

#[test]
fn screens_are_called_and_gain_like_the_real_ones() {
    for level in [Level::NFL, Level::FBS] {
        let (mut all, mut screens) = (0.0, 0.0);
        let (mut caught, mut behind) = (0.0, 0.0);
        // To a back, a tight end and a receiver; straight, off a fake.
        let mut kinds = [[Kind::default(); 2]; 3];
        // Caught, caught for nothing or less, caught for 20 or more.
        let (mut caught, mut nothing, mut long) = (0.0, 0.0, 0.0);
        // College tight ends get about 100 screens off a fake in 640 games, and
        // their average is only sure to 1.6 yards; it is sure to 0.5 in these.
        for r in games(level, if level == Level::FBS { 2560 } else { 640 }) {
            for p in &r.stats.plays {
                if p.nullified || p.down == 0 || !matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)
                {
                    continue;
                }
                all += 1.0;
                if p.kind == PlayType::Pass && p.complete {
                    caught += 1.0;
                    behind += (p.air_yards.round() <= 0.0) as u8 as f64;
                }
                if p.call.contains("RPO bubble") {
                    screens += 1.0;
                }
                let Some(c) = PASS_CONCEPTS.iter().find(|c| c.name.ends_with("screen") && p.call.contains(c.name))
                else {
                    continue;
                };
                screens += 1.0;
                let to = match c.name {
                    "RB screen" => 0,
                    "TE screen" => 1,
                    _ => 2,
                };
                if p.complete {
                    caught += 1.0;
                    nothing += (p.yards <= 0.0) as u8 as f64;
                    long += (p.yards >= 20.0) as u8 as f64;
                }
                kinds[to][p.call.contains("play-action") as usize].add(p.yards);
            }
        }
        let share = 100.0 * screens / all;
        let to = |k: usize| 100.0 * (kinds[k][0].0 + kinds[k][1].0) / all;
        println!("{level:?}: {share:.1} of 100 dropbacks are screens, {:.1} to backs, {:.1} to ends", to(0), to(1));
        for (who, k) in ["back", "tight end", "receiver"].iter().zip(&kinds) {
            println!("  {who}: {:.1} yards straight, {:.1} off a fake", k[0].mean(), k[1].mean());
        }
        println!("  {:.1}% of catches at or behind the line", 100.0 * behind / caught);
        if level == Level::FBS {
            // No open count of college screens. What is counted is where the
            // balls are caught: 28.8% of FBS catches come at or behind the
            // line (cfbfastR 2025, `fbs_depth.json`), and a tag on a run
            // gives many of them. The game's were 21% before first downs and
            // are 26% since.
            assert!((0.23..=0.34).contains(&(behind / caught)), "{behind} of {caught} catches");
        } else {
            // Real: 8.8 of 100.
            assert!((7.0..=11.5).contains(&share), "{level:?}: {share} of 100");
            // Real: 3.3 and 1.1 without the ones tagged on runs.
            assert!((2.5..=4.2).contains(&to(0)) && (0.7..=1.6).contains(&to(1)), "{} and {}", to(0), to(1));
        }
        // Real: 18 of 100 catches go for nothing or less and 5 for 20 or more
        // (`screen_timing.json` for why). The rush and the men in coverage
        // were no part of a screen until 2026-12-31: 15 and 8 in FBS games.
        // (Counted on yards that aren't rounded, about 3 fewer go for nothing.)
        let (nothing, long) = (100.0 * nothing / caught, 100.0 * long / caught);
        println!("  {nothing:.0} of 100 catches for nothing or less, {long:.0} for 20 or more");
        assert!((13.0..=26.0).contains(&nothing) && long <= 8.0, "{level:?}: {nothing} and {long}");
        // No screen is the best play in the game: the real ones gain 5.0 to
        // 7.4 yards. A bubble off a fake gained 9.0 in FBS games.
        for k in kinds.iter().flatten() {
            assert!((3.0 - k.luck()..=8.0 + 2.0 * k.luck()).contains(&k.mean()), "{level:?}: {} yards", k.mean());
        }
    }
}
