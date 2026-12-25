//! Overtime by its real rules: a side behind plays for the points it needs,
//! a score by the defense ends the game, and no try is taken that can't
//! change who wins. Short quarters bring most games to overtime.

use crate::attributes::Attr;
use crate::game::rules::Overtime;
use crate::game::stats::{PlayRecord, PlayType, kick_no_play};
use crate::game::synthetic::synthetic_league;
use crate::game::win_chance::{Params, State, overtime_fourth};
use crate::game::{GameSetup, GameTeam, Rules, play_game};
use crate::player::Level;
use crate::positions::Position;
use rayon::prelude::*;

struct Played {
    score: [i32; 2],
    /// The overtime's plays, flagged ones left out.
    plays: Vec<PlayRecord>,
}

/// Games that went to overtime out of `n` with 90-second quarters.
fn overtimes(rules: Rules, year: i32, playoff: bool, n: usize) -> Vec<Played> {
    overtimes_of(&synthetic_league(rules.level, 8, 5), rules, year, playoff, n)
}

/// The same, between `teams`' own sides.
fn overtimes_of(teams: &[GameTeam], mut rules: Rules, year: i32, playoff: bool, n: usize) -> Vec<Played> {
    let level = rules.level;
    rules.quarter = 90.0;
    (0..n)
        .into_par_iter()
        .filter_map(|g| {
            // A side against itself: even games.
            let t = &teams[g % teams.len()];
            let mut s = GameSetup::new(t, t, level, 7_000 + g as u64);
            s.rules = rules;
            s.playoff = playoff;
            s.year = year;
            let st = play_game(&s).stats;
            let plays: Vec<PlayRecord> = st
                .plays
                .iter()
                .filter(|r| r.quarter > 4 && !r.nullified && r.kind != PlayType::NoPlay && !kick_no_play(r))
                .cloned()
                .collect();
            st.overtime.then_some(Played { score: st.score, plays })
        })
        .collect()
}

fn is_try(r: &PlayRecord) -> bool {
    matches!(r.kind, PlayType::ExtraPoint | PlayType::TwoPoint)
}

fn lead(r: &PlayRecord) -> i32 {
    let d = r.score[0] - r.score[1];
    if r.offense == 0 { d } else { -d }
}

/// The other side scored on this side's play.
fn taken_back(r: &PlayRecord) -> bool {
    r.defense_td || r.safety || r.kind == PlayType::Punt && r.touchdown && !r.turnover
}

/// The level, the year, a playoff game and the state its schools play in.
const BOOKS: [(Level, i32, bool, &str); 8] = [
    (Level::NFL, 2025, false, ""),
    (Level::NFL, 2025, true, ""),
    (Level::NFL, 2018, false, ""),
    (Level::NFL, 2005, false, ""),
    (Level::FBS, 2025, false, ""),
    (Level::FBS, 2016, false, ""),
    (Level::HS, 2025, false, "OH"),
    (Level::HS, 2026, false, "TX"),
];

#[test]
fn overtime_keeps_each_books_rules() {
    let mut returned = 0;
    for (level, year, playoff, state) in BOOKS {
        let rules = match level {
            Level::HS => Rules::high_school(state, year),
            _ => Rules::for_year(level, year, playoff),
        };
        let games = overtimes(rules, year, playoff, 500);
        // About 60 to 90 of them: enough to meet every case.
        assert!(games.len() > 25, "{level:?} {year}: {} overtimes", games.len());
        let untimed = level != Level::NFL;
        for g in &games {
            let at = |r: &PlayRecord| format!("{level:?} {year} {playoff}: {:?} play {} {:?}", g.score, r.n, r.kind);
            for (i, r) in g.plays.iter().enumerate() {
                let last = i + 1 == g.plays.len();
                let behind = lead(r);
                // Behind, nobody punts and nobody kicks for too few points.
                if behind < 0 {
                    assert!(r.kind != PlayType::Punt, "{}: punts behind", at(r));
                    assert!(r.kind != PlayType::FieldGoal || behind >= -3, "{}: kicks down {behind}", at(r));
                }
                assert!(!untimed || r.kind != PlayType::Punt, "{}: a punt from the spot", at(r));
                // A score on the other side's possession ends it. High
                // school's defense can't score one but a safety, save in
                // Texas, on college's overtime.
                if taken_back(r) && !is_try(r) {
                    returned += 1;
                    assert!(last, "{}: the game went on", at(r));
                    assert!(rules.overtime != Overtime::HighSchool || r.safety, "{}: a return in high school", at(r));
                }
                // The last play is a try only when it could change it.
                if is_try(r) && last {
                    assert!((-2..=0).contains(&behind), "{}: a try with the game settled, lead {behind}", at(r));
                    assert!(behind != -2 || r.kind == PlayType::TwoPoint, "{}: kicks for one down two", at(r));
                }
            }
            assert!(playoff || !untimed || g.score[0] != g.score[1], "{level:?} {year}: a tie");
        }
        // The old sudden death: one score.
        if rules.overtime == Overtime::SuddenDeath {
            assert!(games.iter().all(|g| !g.plays.iter().any(is_try)));
        }
    }
    // About eight of them.
    assert!(returned > 0, "no score by the defense to tell from");
}

/// The two-point shootout is decided by the score: a round that leaves a side
/// ahead ends the game, also when its lead is the two points for a turnover
/// it ran back.
#[test]
fn a_shootout_counts_the_defenses_two() {
    let mut rules = Rules::for_year(Level::FBS, 2025, false);
    // Into the shootout after one series each.
    rules.overtime = Overtime::CollegeEra { two_from: 1, shootout_from: 2 };
    // Even teams run back about 1 in 100 turnovers on a try, one in some
    // 10,000 games like these. So the defenses here have the hands and the
    // speed to take one all the way, from passers who miss: about 14 of
    // them in 2,000 games.
    let mut teams = synthetic_league(Level::FBS, 8, 5);
    for p in teams.iter_mut().flat_map(|t| &mut t.players) {
        use Attr::*;
        if matches!(p.position, Position::EDGE | Position::DT | Position::LB | Position::CB | Position::S) {
            for a in [Speed, Acceleration, Catching, BallTracking, Anticipation, Elusiveness] {
                p.attrs.set(a, 99.0);
            }
        } else {
            for a in [Speed, Acceleration, ShortAccuracy, Touch, Decisions, Tackling, Pursuit] {
                p.attrs.set(a, 25.0);
            }
        }
    }
    let games = overtimes_of(&teams, rules, 2025, false, 2_000);
    let mut returned = 0;
    for g in &games {
        assert!(g.score[0] != g.score[1], "{:?}: a tie", g.score);
        for r in g.plays.iter().filter(|r| r.why.starts_with("Overtime shootout")) {
            returned += r.defense_td as u32;
            // Level, or down the two the other side made this round: run
            // back on the round's first try, it has ended the game.
            assert!(matches!(lead(r), -2 | 0), "play {}: a try with the game settled, lead {}", r.n, lead(r));
        }
    }
    assert!(returned > 0, "no turnover run back in {} overtimes", games.len());
}

/// No try after a winning touchdown at 0:00 of the fourth quarter, and one
/// the NFL still took until 2018.
#[test]
fn a_touchdown_at_the_gun_needs_no_try() {
    let teams = synthetic_league(Level::NFL, 8, 5);
    let tries = |year: i32| {
        let mut rules = Rules::for_year(Level::NFL, year, false);
        rules.quarter = 60.0;
        (0..2000u64)
            .into_par_iter()
            .map(|g| {
                let t = &teams[g as usize % 8];
                let mut s = GameSetup::new(t, t, Level::NFL, 90_000 + g);
                s.rules = rules;
                s.year = year;
                let st = play_game(&s).stats;
                let last = st.plays.last().unwrap();
                let settled = !(-2..=0).contains(&lead(last));
                (last.quarter == 4 && is_try(last) && last.clock <= 0.0 && settled) as u32
            })
            .sum::<u32>()
    };
    assert_eq!(tries(2025), 0);
    assert!(tries(2010) > 0);
}

/// The win chances behind an overtime fourth down.
#[test]
fn an_overtime_fourth_down_knows_what_it_needs() {
    let st = |lead: f64, answering: bool| State {
        quarter: 5,
        clock: 400.0,
        lead,
        down: 4,
        togo: 2.0,
        yl: 4.0,
        timeouts: [1, 1],
        spread: 0.0,
        answering,
    };
    for level in [Level::NFL, Level::FBS, Level::HS] {
        let p = Params::for_level(level);
        let at = |lead: f64, answering: bool| overtime_fourth(&p, &st(lead, answering), 0.6, 0.9, [90.0, 88.0, 80.0]);
        // Down a touchdown: a kick or a punt has lost.
        let [go, punt, fg] = at(-7.0, true);
        assert!(go > 0.15 && go < 0.6 && punt == 0.0 && fg == 0.0, "{level:?} down 7: {go:.2} {punt:.2} {fg:.2}");
        // Down three the kick ties; down two it wins.
        let [_, punt, fg] = at(-3.0, true);
        assert!(punt == 0.0 && (0.28..0.6).contains(&fg), "{level:?} down 3: {punt:.2} {fg:.2}");
        assert!((at(-2.0, true)[2] - 0.9).abs() < 0.01, "{level:?} down 2");
        // Level and answering, the kick all but wins it.
        let [go, _, fg] = at(0.0, true);
        assert!(fg > 0.9 && fg > go, "{level:?} level: {go:.2} {fg:.2}");
    }
}
