//! What each system puts on the field: its groups on first and ten, and how
//! the situation moves them (2026-12-24, "Two tight ends like real
//! offenses").
//!
//! The Air Raid and the spread option had no group with two tight ends at
//! all, no system had 13 personnel, and nobody read the down: first and ten
//! and third and twelve drew from the same groups. So NFL sides had three
//! receivers on the field on 78% of early and middle snaps (real 60%) and
//! two tight ends on 15% (31%).
//!
//! Real NFL (nflverse play-by-play, participation and FTN charting, regular
//! seasons 2022-25; `data/real-world/personnel.json`,
//! `scripts/personnel.py`):
//! - Every system has them. The quarter of team seasons most in the gun
//!   (85% of snaps) has two tight ends on 28% of its snaps, the quarter
//!   least in it (54%) on 29%. Kingsbury's Air Raid (Arizona 2022,
//!   Washington 2024-25, 90% to 95% gun) has 12 personnel on 25% to 29%,
//!   the Eagles' and Colts' spread teams on 18% to 30%.
//! - What moves a team's groups is how likely the snap is to be a throw,
//!   and one read of it holds the down, the distance, the score and the
//!   clock together: 11 personnel is 50% of first and tens, 74% of second
//!   and 11 or more, 85% to 89% of third and three or more, and in the
//!   fourth quarter 78% of a first and ten down two scores and 31% of one
//!   up two.
//!
//! College (no play-level count is public): 12 personnel on 17.6% of FBS
//! snaps in 2016, 24.0% in 2024 and 23.0% in 2025, 12 and 13 together
//! 25.2% (CBS Sports); 10 personnel on 5,750 plays and 11 on 78,343 in
//! 2025 (On3); 13, 21 and 22 together 9.6% in 2022 (StatsBomb).
//!
//! High school: no count exists, so its groups stay as they were.
//!
//! The split over the systems is Claude's, proposed, not confirmed.

use super::calling::{Situation, league_pass};
use super::playbook::Personnel::{self, *};
use super::roster::{OffScheme, Staff};
use super::tables;
use crate::player::Level;
use crate::same::Same;

type Book = &'static [(Personnel, f64)];

/// A system's groups on first and ten in a close game, as weights before
/// the call's own fit (`calling::Groups`).
pub(super) fn book(scheme: OffScheme, level: Level, players: u8) -> Book {
    use OffScheme::*;
    // The CFL and arena football have their own sets, without two tight
    // ends (`Personnel::for_players`).
    if players != 11 && scheme == AirRaid {
        return &[(P10, 0.4), (P11, 6.0)];
    }
    match (level, scheme) {
        // The option lives in the flexbone, with a second back and a tight
        // end in for it now and then (lane OP1; proposed, not confirmed).
        (_, Option) => &[(Flex, 9.0), (P21, 1.0)],
        (_, WingT) => &[(P21, 5.0), (P22, 2.0), (P12, 3.0)],
        (Level::HS, AirRaid) => &[(P10, 4.0), (P11, 6.0)],
        (Level::HS, WestCoast) => &[(P11, 6.0), (P12, 2.5), (P21, 1.5)],
        (Level::HS, WideZone) => &[(P11, 5.0), (P12, 2.5), (P21, 2.5)],
        (Level::HS, PowerGap) => &[(P11, 4.0), (P12, 3.5), (P21, 2.0), (P22, 0.8)],
        (Level::HS, SpreadOption) => &[(P11, 6.0), (P10, 3.0)],
        (Level::NFL, AirRaid) => &[(P11, 5.6), (P12, 2.9), (P13, 0.4), (P21, 0.35), (P10, 0.05)],
        (Level::NFL, SpreadOption) => &[(P11, 5.8), (P12, 2.8), (P13, 0.4), (P21, 0.35), (P10, 0.05), (P22, 0.05)],
        (Level::NFL, WestCoast) => &[(P11, 4.6), (P12, 2.9), (P21, 1.05), (P13, 0.5), (P22, 0.15)],
        (Level::NFL, WideZone) => &[(P11, 3.7), (P12, 2.5), (P21, 2.6), (P13, 0.5), (P22, 0.25)],
        (Level::NFL, PowerGap) => &[(P11, 3.4), (P12, 2.9), (P21, 1.8), (P13, 0.65), (P22, 0.6)],
        (_, AirRaid) => &[(P11, 7.0), (P12, 1.8), (P10, 0.9), (P21, 0.1), (P13, 0.1)],
        (_, SpreadOption) => &[(P11, 6.7), (P12, 2.1), (P10, 0.5), (P21, 0.2), (P13, 0.15)],
        (_, WestCoast) => &[(P11, 6.0), (P12, 2.6), (P21, 0.5), (P10, 0.15), (P13, 0.15), (P22, 0.1)],
        (_, WideZone) => &[(P11, 5.5), (P12, 2.7), (P21, 0.8), (P13, 0.25), (P10, 0.1), (P22, 0.1)],
        (_, PowerGap) => &[(P11, 5.0), (P12, 3.1), (P21, 0.8), (P13, 0.3), (P22, 0.3), (P10, 0.05)],
    }
}

/// The group a system lines up in most.
pub fn base_group(scheme: OffScheme, level: Level) -> Personnel {
    book(scheme, level, 11).iter().fold((P11, 0.0), |a, &x| if x.1 > a.1 { x } else { a }).0
}

/// The heavy groups: high school's short yardage, and the goal line for a
/// coach who drew up his own goal line offense (`Lean::goal_line`). The
/// board only plays with one receiver or none on the field, which the real
/// shares bring out on 13% of goal line snaps; drawing it up asks for it.
const HEAVY: Book = &[(P12, 3.0), (P22, 2.0), (P13, 1.5), (P21, 1.5)];

/// Short yardage and the goal line: real NFL shares (three receivers stay
/// on for half of third and fourth and one, the old table never had them).
/// College reads the NFL's, since no college count exists; high school keeps
/// the heavy groups it had.
pub(super) fn short_book(sit: &Situation, level: Level, board: bool) -> Book {
    if board && sit.yardline_100 <= 3.0 {
        return HEAVY;
    }
    book_short(level, sit.yardline_100 <= 3.0 && sit.down <= 2, sit.togo)
}

fn book_short(level: Level, goal: bool, togo: f64) -> Book {
    if level == Level::HS {
        HEAVY
    } else if goal {
        &[(P11, 4.5), (P12, 2.8), (P13, 0.85), (P21, 0.8), (P22, 0.35)]
    } else if togo <= 1.0 {
        &[(P11, 5.0), (P12, 2.2), (P13, 1.0), (P22, 1.0), (P21, 0.6)]
    } else {
        &[(P11, 7.5), (P12, 1.4), (P13, 0.4), (P21, 0.4), (P22, 0.2)]
    }
}

/// The same with no down to read: a third and one.
pub(super) fn short_book_of(level: Level) -> Book {
    book_short(level, false, 1.0)
}

/// The hurry-up. Real NFL offenses keep three receivers on the field, 85%
/// of those snaps, and go to four on half a percent of them (12,342 snaps
/// in the last two minutes of the first half and behind in the last three of
/// the game). College goes to four more (its share is Claude's, proposed);
/// high school keeps the share it had.
pub(super) fn hurry_book(level: Level) -> Book {
    match level {
        Level::NFL => &[(P11, 0.89), (P12, 0.1), (P10, 0.01)],
        Level::HS => &[(P11, 0.7), (P10, 0.3)],
        _ => &[(P11, 0.82), (P12, 0.08), (P10, 0.1)],
    }
}

/// How much more a group blocks than three receivers and a tight end, for a
/// coordinator's habit and a week's plan to lean on (the log of its weight).
pub(super) fn blockers(p: Personnel) -> f64 {
    match p.base() {
        P10 => -1.0,
        P12 => 1.0,
        P13 => 1.5,
        P21 => 0.5,
        P22 => 1.3,
        _ => 0.0,
    }
}

/// A standard deviation of a play caller's own habit with tight ends
/// (`Staff::tight`), on `blockers`' scale. Real NFL offenses differ by 0.135
/// in 11 personnel's share and by 0.11 in two tight ends' from team to team
/// (one season of 17 games), and a team's own 11 goes with its last season's
/// at 0.3 to 0.75. The systems and rosters give 0.065 of it here, and with
/// this 0.10: the rest is what a career habit doesn't hold (a new
/// coordinator, a hurt tight end). Proposed, not confirmed.
const HABIT: f64 = 0.6;

/// What his habit adds here, less what the head coach's word on personnel
/// takes from it. High school keeps the spread its systems have.
pub(super) fn habit(staff: &Staff, level: Level) -> f64 {
    if level == Level::HS {
        return 0.0;
    }
    HABIT * staff.tight * (1.0 - staff.guide.personnel.pull().map_or(0.0, |x| x.1))
}

/// A group's fit to the situation (`situation`): four receivers answer it
/// about half as much as the heavy groups do (+0.29 on the same read).
pub(super) fn here(p: Personnel, h: f64) -> f64 {
    if p.base() == P10 { 1.0 / h.sqrt() } else { p.heavy_fit(h) }
}

/// How far one point of the log odds of a throw leans a caller to more
/// receivers, on `Personnel::heavy_fit`'s scale. Real NFL: 12 personnel
/// falls by 0.63 on its log odds against 11, 21 by 0.72, 13 and 22 by 0.90
/// (-0.50, -0.58, -0.51 and -0.33 a step of the fit's own scale).
const SITUATION: f64 = 0.5;

/// The situation's lean toward the run's groups, 1 on first and ten in a
/// close game: how likely the league is to throw here. Second down inside
/// ten keeps first down's groups, as real offenses do.
pub(super) fn situation(sit: &Situation) -> f64 {
    let here = if sit.down == 2 && sit.togo < 9.5 { Situation { down: 1, togo: 10.0, ..*sit } } else { *sit };
    let odds = |p: f64| {
        let p = p.clamp(0.02, 0.98);
        (p / (1.0 - p)).same_ln()
    };
    let usual = tables::real_pass_rate(1, 10.0, 0, 1, 1200.0, sit.college);
    (SITUATION * (odds(usual) - odds(league_pass(&here)))).same_exp()
}
