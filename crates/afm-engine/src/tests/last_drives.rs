//! A one-score game's last drive (`Game::plays_for_kick`,
//! `tables::last_drive_pass`, `last_drive_timeout`, `last_drive_kneel`): the
//! calls and the clock read what a field goal does and where the ball is.

use crate::game::flow::last_drive;
use crate::game::stats::{PlayRecord, PlayType};
use crate::game::synthetic::synthetic_league;
use crate::game::tables::{last_drive_kneel, last_drive_pass, last_drive_timeout};
use crate::game::{GameSetup, GameTeam};
use crate::player::Level;

const DRIVES: usize = 120;

/// The same teams' last drive from `x` with `clock` left, many times.
fn drives(level: Level, x: f64, clock: f64, points: [i32; 2], timeouts: [u8; 2]) -> Vec<(Vec<PlayRecord>, [u8; 2])> {
    let teams: Vec<GameTeam> = synthetic_league(level, 8, 71);
    (0..DRIVES)
        .map(|i| {
            let (a, b) = (&teams[i % 8], &teams[(i + 3) % 8]);
            last_drive(&GameSetup::new(a, b, level, 71_000 + i as u64), x, clock, points, timeouts)
        })
        .collect()
}

/// The dropbacks' share of the runs, passes and kneels at least `from`
/// yards out, and the kick that ends each drive with one (its clock at the
/// snap).
fn read(d: &[(Vec<PlayRecord>, [u8; 2])], from: f64) -> (f64, Vec<f64>) {
    let (mut pass, mut all) = (0.0, 0.0);
    let mut kicks = Vec::new();
    for (plays, _) in d {
        for p in plays {
            match p.kind {
                PlayType::Run | PlayType::Kneel | PlayType::Pass | PlayType::Sack | PlayType::Scramble
                    if p.yardline_100 < from => {}
                PlayType::Pass | PlayType::Sack | PlayType::Scramble => (pass, all) = (pass + 1.0, all + 1.0),
                PlayType::Run | PlayType::Kneel => all += 1.0,
                PlayType::FieldGoal => kicks.push(p.clock),
                _ => {}
            }
        }
    }
    (pass / all, kicks)
}

/// Tied or down a point on the other side's 24 with 1:10 left, the offense
/// keeps the ball on the ground and kicks with the clock at its last
/// seconds, so there is no time to answer (it threw for the end zone and
/// scored a touchdown with the clock still going).
#[test]
fn a_side_in_range_plays_for_the_winning_kick() {
    for level in [Level::NFL, Level::FBS] {
        for points in [[20, 20], [20, 21]] {
            let (pass, kicks) = read(&drives(level, 76.0, 70.0, points, [2, 0]), 0.0);
            assert!(pass < 0.35, "{level:?} {points:?}: {pass:.2} of its plays are dropbacks");
            assert!(kicks.len() * 10 >= DRIVES * 7, "{level:?} {points:?}: {} kicks", kicks.len());
            let late = kicks.iter().filter(|&&c| c <= 6.0).count();
            assert!(
                late * 10 >= kicks.len() * 7,
                "{level:?} {points:?}: {late} of {} kicks at 0:06 or less",
                kicks.len()
            );
        }
    }
}

/// From its own 30 the same side has to throw until it is in range (real
/// tied sides there with 0:20 to 1:20 left: 92% dropbacks in the NFL, 67%
/// in the FBS), and down four, where a field goal is no use, it throws in
/// range too (88% and 66%) and hardly ever kicks: the fourth-down call leaves
/// the real coaches' one in fifty (`tables::real_fourth_go`, fourth and 10
/// from the 24 in the last minute).
#[test]
fn a_side_that_needs_yards_or_a_touchdown_throws() {
    for (level, bar) in [(Level::NFL, 0.75), (Level::FBS, 0.5)] {
        let (own, _) = read(&drives(level, 30.0, 70.0, [20, 20], [2, 0]), 50.0);
        assert!(own > bar, "{level:?}: tied on its own 30 it throws {own:.2}");
        let (four, kicks) = read(&drives(level, 76.0, 70.0, [20, 24], [2, 0]), 0.0);
        assert!(four > bar, "{level:?}: down four it throws {four:.2}");
        assert!(kicks.len() * 25 < DRIVES, "{level:?}: down four it kicks {} times in {DRIVES} drives", kicks.len());
    }
}

/// A defense about to be beaten by a field goal spends its timeouts to get
/// the ball back, ahead by a point too (the table of margins held no row
/// for a defense in front, so it never called one).
#[test]
fn a_defense_stops_the_clock_on_a_side_in_range() {
    for points in [[20, 20], [20, 21]] {
        let near = drives(Level::NFL, 76.0, 100.0, points, [2, 3]);
        let used = near.iter().map(|(_, t)| 3 - t[1] as usize).sum::<usize>();
        assert!(used >= DRIVES, "{points:?}: {used} timeouts in {DRIVES} drives in range");
        let far = drives(Level::NFL, 20.0, 100.0, points, [2, 3]);
        let first = far.iter().filter(|(p, t)| p.len() <= 3 && t[1] < 3).count();
        assert!(first * 5 < DRIVES, "{points:?}: {first} drives stopped at once on its own 20");
    }
}

/// The fits read the way real sides play: more runs the nearer the winning
/// kick and the later it is, more kneels when nobody can stop the clock.
#[test]
fn the_fits_read_the_spot() {
    for college in [false, true] {
        for lead in [0, -1] {
            assert!(last_drive_pass(lead, 70.0, 15.0, college) < last_drive_pass(lead, 70.0, 50.0, college) - 1.0);
            assert!(last_drive_pass(lead, 70.0, 15.0, college) < last_drive_pass(lead, 250.0, 15.0, college));
        }
        assert!(last_drive_pass(-7, 70.0, 15.0, college) > last_drive_pass(0, 70.0, 15.0, college) + 1.0);
    }
    assert!(last_drive_timeout(-1, 90.0, 15.0) > last_drive_timeout(-1, 90.0, 70.0));
    assert!(last_drive_kneel(false, 30.0, 15.0) > last_drive_kneel(true, 100.0, 40.0));
}
