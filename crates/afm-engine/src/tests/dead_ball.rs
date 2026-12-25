//! The clock at the end of a play and where kickoffs and flags sit (NFL
//! drives lane, 2026-12-25): the whistle stops the clock once the man with
//! the ball is down, a kick runs the clock from where its rule starts it, an
//! NFL kick can roll into the end zone, and the officials' typical man is
//! the league's own.

use crate::attributes::Attr;
use crate::game::flow::{one_kickoff, trace_snap_at};
use crate::game::playbook::*;
use crate::game::sim::TACKLE_DOWN;
use crate::game::synthetic::synthetic_league;
use crate::game::{GameSetup, GameTeam, PlayType, Rules, league_men, quick_game};
use crate::player::Level;

/// A fourth down that comes up short runs the clock until the man is down,
/// where the same run on third down leaves it running and the time is in
/// the seconds to the next snap. It used to stop the moment he was held.
#[test]
fn the_whistle_waits_until_he_is_down() {
    let call = OffCall::new(
        Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0),
        PlayKind::Run(RunConcept::InsideZone),
        1.0,
        false,
    );
    let d = DefCall::new(DefPersonnel::Nickel, Coverage::Cover3, Pressure::Four);
    for level in [Level::NFL, Level::FBS, Level::HS] {
        let teams = synthetic_league(level, 2, 7);
        let run = |down: u8, seed: u64| trace_snap_at(&teams[0], &teams[1], level, call, d, 45.0, down, 10.0, seed);
        let mut same = 0;
        for seed in 0..120 {
            let (third, fourth) = (run(3, seed), run(4, seed));
            // The same snap: a run stopped short, in bounds, no flag and no
            // fumble.
            let plain = |r: &crate::game::PlayRecord| {
                r.kind == PlayType::Run && r.penalties.is_empty() && !r.turnover && !r.out_of_bounds
            };
            if !plain(&third) || !plain(&fourth) || third.yards != fourth.yards || third.yards >= 10.0 {
                continue;
            }
            same += 1;
            let more = fourth.duration - third.duration;
            assert!((more - TACKLE_DOWN).abs() < 1e-9, "{level:?} seed {seed}: {more} s more on fourth down");
        }
        assert!(same >= 10, "{level:?}: only {same} snaps played the same on both downs");
    }
}

/// A punt runs the clock from its snap and a kickoff from the touch: a punt
/// takes the time to get it away on top of its hang, a kickoff nobody
/// brings back takes none and one brought back runs until he is down.
#[test]
fn a_kick_runs_the_clock_from_where_its_rule_starts_it() {
    let (mut punts, mut back, mut dead) = (0, 0, 0);
    for level in [Level::NFL, Level::FBS, Level::HS] {
        let teams = synthetic_league(level, 4, 91);
        for g in 0..4u64 {
            let res = quick_game(&teams[g as usize % 2], &teams[2 + g as usize % 2], level, 7_100 + g);
            for p in res.stats.plays.iter().filter(|p| !p.nullified) {
                match p.kind {
                    PlayType::Punt if !p.blocked && p.hang > 0.0 => {
                        punts += 1;
                        assert!(p.duration > p.hang as f64 + 1.0, "{level:?} punt: {} s, hang {}", p.duration, p.hang);
                    }
                    PlayType::Kickoff if p.call == "kickoff" => {
                        if p.touchback && p.returner.is_none() || p.fair_catch {
                            dead += 1;
                            assert_eq!(p.duration, 0.0, "{level:?} kickoff nobody brought back: {}", p.why);
                        } else if p.returner.is_some() && !p.touchdown && !p.out_of_bounds {
                            back += 1;
                            assert!(p.duration > 0.0 && p.duration < 14.0, "{level:?} return: {} s", p.duration);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(punts > 30 && back > 20 && dead > 10, "{punts} punts, {back} returns, {dead} dead kicks");
}

/// Under the NFL's landing zone a kick that gets by the returner rolls into
/// the end zone for a touchback at the 20: now and then from 2024, never
/// under the older book or in college.
#[test]
fn an_nfl_kickoff_can_roll_into_the_end_zone() {
    let at_the_20 = |level: Level, year: i32, n: u64| {
        let teams = synthetic_league(level, 2, 7);
        (0..n)
            .filter(|&seed| {
                let mut s = GameSetup::new(&teams[0], &teams[1], level, seed);
                s.rules = Rules::for_year(level, year, false);
                let r = one_kickoff(&s, 35.0);
                r.touchback && r.tend.start == Some(20.0)
            })
            .count()
    };
    let now = at_the_20(Level::NFL, 2025, 800);
    assert!((4..=60).contains(&now), "{now} of 800 NFL kickoffs rolled into the end zone");
    assert_eq!(at_the_20(Level::NFL, 2023, 200) + at_the_20(Level::FBS, 2025, 200), 0);
}

/// The officials' typical man is the league's own: a league whose men are
/// all 12 points more disciplined draws the flags it drew, where about the
/// league it was it draws fewer: 0.80 of them over 800 games. Sixteen games
/// can land anywhere from 0.63 to 1.01, so the count takes 64: they spread
/// by 0.04, and the limit sits almost four times that above the 0.80.
#[test]
fn flags_sit_about_the_leagues_own_men() {
    let level = Level::NFL;
    let plain: Vec<GameTeam> = synthetic_league(level, 8, 31);
    let mut raised = plain.clone();
    for p in raised.iter_mut().flat_map(|t| t.players.iter_mut()) {
        p.attrs.set(Attr::Discipline, p.attrs.get(Attr::Discipline) + 12.0);
    }
    let men = |teams: &[GameTeam]| {
        let refs: Vec<&GameTeam> = teams.iter().collect();
        std::sync::Arc::new(league_men(&refs, level))
    };
    let (own, raised_own) = (men(&plain), men(&raised));
    let (a, b) = (own.discipline().expect("a table"), raised_own.discipline().expect("a table"));
    assert!((b - a - 12.0).abs() < 1.0, "the typical man's discipline {a:.1} then {b:.1}");
    let flags = |teams: &[GameTeam], league: &std::sync::Arc<crate::game::roster_fit::LeagueMen>| {
        let teams: Vec<GameTeam> = teams
            .iter()
            .map(|t| {
                let mut t = t.clone();
                t.league = Some(league.clone());
                t
            })
            .collect();
        (0..64u64)
            .map(|g| {
                let k = g as usize % 4;
                let res = quick_game(&teams[2 * k], &teams[2 * k + 1], level, 9_300 + g);
                res.stats.plays.iter().map(|p| p.penalties.len()).sum::<usize>()
            })
            .sum::<usize>() as f64
    };
    let base = flags(&plain, &own);
    let same = flags(&raised, &raised_own) / base;
    let fewer = flags(&raised, &own) / base;
    assert!((0.85..=1.15).contains(&same), "about its own men {same:.2} of the flags");
    assert!(fewer < 0.95 && fewer < same, "about the old league's men {fewer:.2} of the flags");
}
