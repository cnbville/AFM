//! Development checks for the match engine (section 3, topic 10): games
//! between the test league's teams (built as a world builds its own since
//! 2026-12-22, `afm_tools::league`) should land near real football from 2021-25
//! (nflverse and cfbfastR play-by-play, in `data/real-world/`). These are a
//! safeguard for engine changes only; the game never nudges results toward
//! them.
//!
//! The bands are wide on purpose: they catch an engine change that breaks
//! the game, not normal tuning. Where the engine is known to sit off the
//! real figure (see docs/match-engine.md), the band says so.

use afm_engine::game::quick_game;
use afm_engine::player::Level;
use afm_tools::league::test_league;
use rayon::prelude::*;

struct Totals {
    team_games: f64,
    points: f64,
    att: f64,
    cmp: f64,
    x_cmp: f64,
    pass_yds: f64,
    int: f64,
    sacks: f64,
    carries: f64,
    rush_yds: f64,
    third: f64,
    third_conv: f64,
    best_rush_game: f64,
    best_pass_game: f64,
}

fn play(level: Level, games: usize, seed: u32) -> Totals {
    let teams = test_league(level, 32, seed);
    let results: Vec<_> = (0..games)
        .into_par_iter()
        .map(|g| {
            let h = (g * 7) % 32;
            let a = (g * 13 + 5) % 32;
            let a = if a == h { (a + 1) % 32 } else { a };
            quick_game(&teams[h], &teams[a], level, seed as u64 * 1_000_003 + g as u64)
        })
        .collect();
    let mut t = Totals {
        team_games: 0.0,
        points: 0.0,
        att: 0.0,
        cmp: 0.0,
        x_cmp: 0.0,
        pass_yds: 0.0,
        int: 0.0,
        sacks: 0.0,
        carries: 0.0,
        rush_yds: 0.0,
        third: 0.0,
        third_conv: 0.0,
        best_rush_game: 0.0,
        best_pass_game: 0.0,
    };
    for r in &results {
        for side in 0..2 {
            let ts = &r.stats.team[side];
            t.team_games += 1.0;
            t.points += ts.points as f64;
            t.sacks += ts.sacks as f64;
            t.third += ts.third_att as f64;
            t.third_conv += ts.third_conv as f64;
            for l in r.stats.players[side].values() {
                t.att += l.att as f64;
                t.cmp += l.cmp as f64;
                t.x_cmp += l.x_cmp;
                t.pass_yds += l.pass_yds;
                t.int += l.int as f64;
                t.carries += l.rush as f64;
                t.rush_yds += l.rush_yds;
                t.best_rush_game = t.best_rush_game.max(l.rush_yds);
                t.best_pass_game = t.best_pass_game.max(l.pass_yds);
            }
        }
    }
    t
}

fn within(name: &str, value: f64, lo: f64, hi: f64, real: f64) {
    println!("{name:<24} {value:>8.3}   band {lo:.3}-{hi:.3}   real {real:.3}");
    assert!(value >= lo && value <= hi, "{name} = {value:.3}, outside {lo:.3}-{hi:.3} (real {real:.3})");
}

#[test]
fn nfl_games_look_like_the_nfl() {
    let t = play(Level::NFL, 160, 3);
    // The test league and two built worlds' clubs score 23 to 26 (2026-12-22,
    // docs/match-engine.md, "The test league is built like a world").
    within("points per team game", t.points / t.team_games, 20.0, 31.0, 22.5);
    within("completion %", t.cmp / t.att, 0.59, 0.71, 0.645);
    // CPOE centres on zero, as each level's expected completions are fitted
    // on its own throws (minor bug 178; another seed than the fit's).
    within("CPOE, points", 100.0 * (t.cmp - t.x_cmp) / t.att, -2.5, 2.5, 0.0);
    // Upper edge raised from 8.2 after the physics fixes (2026-10-14), when
    // NFL passing ran 8.2-8.6 a throw; since the attribute retune it runs
    // about 7.0-7.3.
    within("yards per attempt", t.pass_yds / t.att, 6.2, 8.8, 7.05);
    within("int rate", t.int / t.att, 0.008, 0.035, 0.023);
    // About 4.8 here and 5.0 to 5.3 on two built worlds' clubs (2026-12-22):
    // over real, and the band's upper edge is the reminder.
    within("yards per carry", t.rush_yds / t.carries.max(1.0), 3.0, 5.2, 4.5);
    within("sacks per team game", t.sacks / t.team_games, 0.9, 3.5, 2.41);
    // Upper edge raised from 0.47 with the throw's miss lane (2026-12-08):
    // long balls are completed at the real rate by depth, and these rosters
    // convert about 47% (43-45% before it), with man coverage completed far
    // above real and few throwaways (GAPS.md, "NFL and FBS passing run over
    // real", "Man coverage is completed too often everywhere").
    within("third down conversion", t.third_conv / t.third, 0.32, 0.49, 0.398);
    // Outliers must happen (topic 10): over a few hundred team games
    // somebody has a big day.
    assert!(t.best_rush_game >= 120.0, "best rushing day only {:.0}", t.best_rush_game);
    assert!(t.best_pass_game >= 330.0, "best passing day only {:.0}", t.best_pass_game);
}

#[test]
fn fbs_games_look_like_fbs() {
    let t = play(Level::FBS, 160, 5);
    // About 26.5 here, 26 to 28 on two built worlds' FBS teams (2026-12-22).
    within("points per team game", t.points / t.team_games, 18.0, 36.0, 27.0);
    // Known gap: a few points under the real 60.6%.
    within("completion %", t.cmp / t.att, 0.52, 0.67, 0.606);
    // Lower edge from -2.5 with the new test league (2026-12-22): the
    // expected completions were fitted on the old one's men, who completed
    // 1.5 points more, so men like a world's sit about 2 points under them
    // (-1.9 on 600 games, `xcomp_fit`). Back to -2.5 once `XCOMP` is refitted.
    within("CPOE, points", 100.0 * (t.cmp - t.x_cmp) / t.att, -4.0, 2.5, 0.0);
    // Upper edge raised from 8.6 with the throw's miss lane (2026-12-08):
    // long balls are completed at the real rate by depth, so these rosters
    // throw about 8.4-8.6 yards an attempt, as the NFL test rosters' 8.2-8.6,
    // on throws deeper than real with few throwaways (GAPS.md, "NFL and FBS
    // passing run over real").
    within("yards per attempt", t.pass_yds / t.att, 6.2, 8.8, 7.29);
    // About 5.6 here, 5.8 to 6.0 on two built worlds' FBS teams
    // (2026-12-22): over real.
    within("yards per carry", t.rush_yds / t.carries.max(1.0), 3.3, 6.2, 5.12);
    // About 0.41 here, as on two built worlds' FBS teams (2026-12-22).
    within("third down conversion", t.third_conv / t.third, 0.29, 0.47, 0.403);
}
