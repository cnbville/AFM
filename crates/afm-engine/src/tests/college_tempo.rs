//! How fast college teams play (2026-12-30): each coordinator has his own
//! tempo, a college clock starts again after a play out of bounds, and the
//! rule books of earlier seasons keep their own clocks. Real numbers:
//! `data/real-world/college_clock.json`.

use crate::game::guide::{Pace, habit_pace};
use crate::game::synthetic::synthetic_league;
use crate::game::{GameSetup, GameTeam, OffScheme, PlayRecord, PlayType, Rules, play_game};
use crate::player::Level;

/// The plays of `games` games between two teams under a season's book.
fn plays(teams: &[GameTeam], level: Level, year: i32, games: u64) -> Vec<Vec<PlayRecord>> {
    (0..games)
        .map(|g| {
            let mut s = GameSetup::new(&teams[g as usize % 2], &teams[1 - g as usize % 2], level, 4_200 + g);
            s.rules = Rules::for_year(level, year, false);
            play_game(&s).stats.plays
        })
        .collect()
}

/// Mean seconds from snap to snap in normal time, one side's plays that end
/// the way `ends` says.
fn between(games: &[Vec<PlayRecord>], ends: impl Fn(&PlayRecord) -> bool) -> (f64, usize) {
    let (mut sum, mut n) = (0.0, 0);
    for g in games {
        for w in g.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            let plain = matches!(a.kind, PlayType::Run | PlayType::Pass | PlayType::Scramble | PlayType::Sack)
                && a.penalties.is_empty()
                && !a.turnover
                && !a.touchdown
                && a.offense == b.offense
                && a.quarter == b.quarter
                && a.quarter < 4
                && (a.quarter != 2 || a.clock > 180.0);
            if plain && ends(a) {
                sum += a.clock - b.clock;
                n += 1;
            }
        }
    }
    (sum / n.max(1) as f64, n)
}

fn in_bounds(p: &PlayRecord) -> bool {
    !p.out_of_bounds && (p.kind != PlayType::Pass || p.complete)
}

/// A college team snaps the ball about 35 seconds after its last snap, an
/// NFL team about 38; after a man runs out of bounds a college clock starts
/// again on the ready signal since 2008 and waited for the snap before.
#[test]
fn a_college_clock_runs_like_a_real_one() {
    let teams = synthetic_league(Level::FBS, 2, 17);
    let mut teams = teams;
    teams.iter_mut().for_each(|t| t.staff.tempo = 0.0);
    let now = plays(&teams, Level::FBS, 2026, 12);
    let (run, n) = between(&now, in_bounds);
    assert!(n > 500 && (32.0..=37.0).contains(&run), "in bounds: {run:.1} s on {n} plays (real 34.8)");
    let (oob, n) = between(&now, |p| p.out_of_bounds);
    assert!(n > 25 && (26.0..=35.0).contains(&oob), "out of bounds: {oob:.1} s on {n} plays (real 32.1)");
    let (dead, _) = between(&now, |p| p.kind == PlayType::Pass && !p.complete);
    assert!((4.8..=6.8).contains(&dead), "incomplete: {dead:.1} s (real 5.8)");
    let old = plays(&teams, Level::FBS, 2007, 12);
    let (oob, n) = between(&old, |p| p.out_of_bounds);
    assert!(n > 25 && oob < 9.0, "out of bounds in 2007: {oob:.1} s on {n} plays");
    let pros = plays(&synthetic_league(Level::NFL, 2, 17), Level::NFL, 2026, 6);
    let (nfl, _) = between(&pros, in_bounds);
    assert!(nfl > run + 2.0, "the NFL's {nfl:.1} s, college's {run:.1}");
}

/// A coordinator who likes tempo snaps it seconds sooner than one who
/// doesn't, with the same men in the same games, and his team runs more
/// plays.
#[test]
fn a_fast_coordinator_runs_more_plays() {
    let league = synthetic_league(Level::FBS, 2, 23);
    let with = |tempo: f64| {
        let mut t = league.clone();
        t.iter_mut().for_each(|t| {
            t.staff.tempo = tempo;
            t.staff.guide.pace = Default::default();
        });
        let g = plays(&t, Level::FBS, 2026, 12);
        let snaps = g.iter().flatten().filter(|p| matches!(p.kind, PlayType::Run | PlayType::Pass)).count();
        (between(&g, in_bounds).0, snaps as f64 / 24.0)
    };
    let (fast, slow) = (with(1.6), with(-1.6));
    assert!(fast.0 < slow.0 - 5.0, "fast {:.1} s, slow {:.1} s (real 27 and 38)", fast.0, slow.0);
    assert!(fast.1 > slow.1 + 4.0, "fast {:.1} plays a team, slow {:.1}", fast.1, slow.1);
}

/// The share of snaps a play caller hurries: his own in college, wide and
/// by the season; the system's in the NFL and in high school.
#[test]
fn tempo_is_the_coordinators_own() {
    let college = |tempo: f64, year: i32| habit_pace(true, OffScheme::SpreadOption, tempo, year);
    assert!(college(-1.5, 2026) < 0.15 && college(1.5, 2026) > 0.6);
    assert!(college(0.0, 2013) > college(0.0, 2022) && college(0.0, 2022) > college(0.0, 2026));
    assert_eq!(college(0.3, 0), college(0.3, 2030));
    assert!(habit_pace(true, OffScheme::Option, 1.0, 2026) < 0.2, "Army, Navy and Air Force take their time");
    for tempo in [-2.0, 0.0, 2.0] {
        assert_eq!(habit_pace(false, OffScheme::AirRaid, tempo, 2013), 0.35);
        assert_eq!(habit_pace(false, OffScheme::WestCoast, tempo, 2026), 0.06);
    }
    for p in Pace::ALL {
        assert!(p.share(true) > p.share(false));
    }
}

/// Each season's book: out of bounds since 2008, and 2006's own rules, with
/// the clock running from the kick and after the ball changed hands, which
/// took a tenth of the plays away.
#[test]
fn each_season_keeps_its_own_clock() {
    let book = |l: Level, y: i32| Rules::for_year(l, y, false);
    assert!(!book(Level::FBS, 2007).oob_ready && book(Level::FBS, 2008).oob_ready);
    assert!(book(Level::FCS, 2026).oob_ready && Rules::for_level(Level::FBS).oob_ready);
    assert!(book(Level::NFL, 1999).oob_ready && !book(Level::HS, 2026).oob_ready);
    let quick: Vec<i32> = (2000..2030).filter(|&y| book(Level::FBS, y).quick_change).collect();
    assert_eq!(quick, [2006]);
    let teams = synthetic_league(Level::FBS, 2, 29);
    let snaps = |y: i32| plays(&teams, Level::FBS, y, 16).iter().flatten().filter(|p| p.down > 0).count() as f64;
    let share = snaps(2006) / snaps(2005);
    assert!((0.84..=0.97).contains(&share), "2006 ran {share:.2} of 2005's plays (real 0.91)");
}
