//! Kneeling out a half when a side isn't ahead (match rules gap 1,
//! 2026-12-22): only when the kneels run the half out.

use crate::game::flow::kneel_call;
use crate::game::stats::PlayType;
use crate::game::synthetic::{synthetic_league, synthetic_team};
use crate::game::{OffScheme, quick_game};
use crate::player::Level;

/// The call reads the downs left and the other side's timeouts: twelve
/// seconds are out with one timeout to stop them and not with three, a
/// kneel on the last down needs the half to end on it, and with a few
/// seconds left there the ball goes deep.
#[test]
fn a_kneel_counts_the_downs_and_the_timeouts() {
    let level = Level::NFL;
    let a = synthetic_team("A", level, 0.5, OffScheme::WestCoast, 3);
    let b = synthetic_team("B", level, 0.5, OffScheme::WestCoast, 4);
    for q in [2u8, 4] {
        let call = |clock: f64, down: u8, los: f64, tos: u8| kneel_call(&a, &b, level, q, clock, down, los, tos);
        assert_eq!(call(8.0, 1, 25.0, 0), (true, false), "Q{q}: nobody can stop it");
        assert_eq!(call(8.0, 1, 25.0, 1), (true, false), "Q{q}: one timeout doesn't get it back");
        assert_eq!(call(12.0, 1, 10.0, 3), (false, false), "Q{q}: three timeouts and 12 s would");
        assert_eq!(call(8.0, 3, 25.0, 1), (false, false), "Q{q}: nor on third down with a timeout left");
        assert_eq!(call(8.0, 4, 10.0, 0), (false, false), "Q{q}: 8 s on the last down is a punt's time");
        assert_eq!(call(4.0, 4, 10.0, 0), (false, true), "Q{q}: 4 s there is a deep ball's");
        assert_eq!(call(1.0, 4, 10.0, 0), (true, false), "Q{q}: the last second can be knelt out");
        assert_eq!(call(4.0, 1, 0.5, 0), (false, false), "Q{q}: no kneel for a safety");
    }
}

/// In even games no side that isn't ahead kneels the ball over to the other
/// before the half is out (about 1 game in 20 before).
#[test]
fn no_side_kneels_the_ball_away() {
    let mut kneels = 0;
    for level in [Level::NFL, Level::FBS, Level::HS] {
        let teams = synthetic_league(level, 16, 41);
        for g in 0..64usize {
            let t = &teams[g % 16];
            let r = quick_game(t, t, level, 41_000_123 + g as u64);
            let plays: Vec<_> = r.stats.plays.iter().filter(|p| p.kind != PlayType::NoPlay).collect();
            for w in plays.windows(2) {
                let (p, n) = (w[0], w[1]);
                if p.kind != PlayType::Kneel || p.quarter == 4 && p.score[p.offense] > p.score[1 - p.offense] {
                    continue;
                }
                kneels += 1;
                assert!(
                    n.quarter != p.quarter || n.offense == p.offense,
                    "{level:?} game {g}: a kneel on down {} with {:.0} s left in quarter {} gave the ball away",
                    p.down,
                    p.clock,
                    p.quarter
                );
            }
        }
    }
    assert!(kneels >= 20, "the case comes up: {kneels}");
}
