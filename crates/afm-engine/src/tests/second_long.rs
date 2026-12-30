//! Second and long is a throwing down: the real table read by the yard, the
//! check to a run and the opening script kept to the downs they fit.

use super::gameplan::sit;
use crate::game::calling::{Memory, OffCtx, call_offense, kill_down};
use crate::game::playbook::Coverage;
use crate::game::stats::PlayType;
use crate::game::synthetic::synthetic_league;
use crate::game::tables::{Book, real_pass_rate};
use crate::game::{OffScheme, Staff, quick_game, sheet};
use crate::player::Level;
use crate::rng::Rng;

/// The table is read in the scorer's whole yards, and the distances inside
/// one of its rows part as real ones do (nflverse 2021-25, scrambles as
/// throws).
#[test]
fn the_real_pass_rate_reads_the_yard() {
    let rate = |down, togo| real_pass_rate(down, togo, 0, 1, 1200.0, Book::Nfl);
    println!("second and 9 {:.2}, 10 {:.2}, 12 {:.2}", rate(2, 9.0), rate(2, 10.0), rate(2, 12.0));
    assert!(rate(2, 9.0) > rate(2, 10.0) + 0.08, "second and 10 is run more than second and 9");
    assert!(rate(2, 12.0) > 0.72, "second and 12 is a throwing down");
    assert!(rate(3, 8.0) > 0.94, "third and 8 is a throw");
    for (down, togo) in [(3, 1.3), (2, 10.4), (2, 3.4)] {
        assert_eq!(rate(down, togo), rate(down, togo.round()), "{down} and {togo}");
    }
    assert_eq!(rate(3, 0.2), rate(3, 1.0), "inches are a yard");
}

/// A caller whose quarterback will kill some throws to a run sends in more
/// throws on the downs he can do it, and calls the same on the others.
#[test]
fn the_caller_allows_for_the_kill() {
    let staff = Staff::average(OffScheme::WestCoast);
    let passes = |down, togo, kill| {
        let ctx = OffCtx { kill, ..OffCtx::plain() };
        let (mut rng, mem) = (Rng::new(11), Memory::default());
        let s = sit(down, togo, 60.0);
        (0..6000).filter(|_| !call_offense(&staff, &mem, &s, &ctx, &mut rng).kind.is_run()).count() as f64 / 6000.0
    };
    let first = [passes(1, 10.0, 0.0), passes(1, 10.0, 0.3)];
    println!("first and ten {first:.2?}");
    assert!((first[1] / first[0] - 1.0 / 0.7).abs() < 0.1, "{first:?}");
    assert_eq!(passes(2, 9.0, 0.0), passes(2, 9.0, 0.3), "nobody kills to a run on second and 9");
}

/// Whole games against defenses with two deep on film, so every quarterback
/// has the check to a run on: he makes it on schedule and never on second
/// and long, and the opening scripts wait for the downs they were drawn for.
#[test]
fn nobody_checks_to_a_run_on_second_and_long() {
    let mut teams = synthetic_league(Level::NFL, 8, 33);
    for t in &mut teams {
        t.film.cov = Default::default();
        t.film.cov[Coverage::Cover2 as usize] = 200.0;
        t.film.cov[Coverage::Cover4 as usize] = 200.0;
    }
    let (mut kills, mut scripted) = (0, 0);
    for g in 0..16 {
        let res = quick_game(&teams[g % 8], &teams[(g % 8 + 1 + g / 8) % 8], Level::NFL, 5_100_001 + g as u64);
        for r in &res.stats.plays {
            if r.call_why == "the opening script" {
                scripted += 1;
                assert!(sheet::script_down(r.quarter, r.down, r.togo), "scripted on {} and {}", r.down, r.togo);
            }
            if r.kind == PlayType::Run && r.down <= 2 && r.call.contains("audible") {
                kills += 1;
                assert!(kill_down(&sit(r.down, r.togo, 60.0)), "checked to a run on {} and {}", r.down, r.togo);
            }
        }
    }
    println!("{kills} checks to a run, {scripted} scripted calls in 16 games");
    assert!(kills >= 16 && scripted >= 100);
}
