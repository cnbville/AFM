//! What each level asks of a college man's transcript before he plays on
//! (2026-12-24, thread "Fix small-college grades and eligibility").
//!
//! Every four-year school was read by Division I's progress-toward-degree
//! rules, whatever its division. The rules, each level's own:
//!
//! - **Division I** (Bylaw 14.4.3): 6 hours passed in each fall and spring
//!   term to play in the next, 18 over the fall and spring, a pace of 24
//!   hours a year toward the degree, and a 1.8, 1.9 and 2.0 cumulative GPA
//!   before the second, third and fourth years. Football's own rule on top,
//!   from 1 August 2011 (Bylaw 14.4.3.1.6): a man who passes under 9 hours
//!   in the fall term misses the first four games of the next season; 27
//!   hours by that fall, summer school's included, give him all four back
//!   once in his career and two of them any other time.
//! - **Division II** since its "Path to Graduation" package (read from
//!   2016-17): 9 hours in each full-time term, 24 hours a year with summer
//!   school's, 18 of them in the fall and spring until that part went on
//!   1 August 2025 (Proposal 2025-3), and a flat 2.0 every year. Before the
//!   package it is read as Division I's.
//! - **The NAIA**: 24 hours over the last two terms, the summer's counted,
//!   and 24 a year on the whole record; 9 hours in a freshman's first term
//!   to play in his second; a 2.0 from junior standing, and since 1 May 2022
//!   from his second season.
//! - **Division III**: the NCAA has no hours or GPA rule there. He has to be
//!   in good standing by his school's own rules, which reads as a 2.0
//!   cumulative GPA (`GOOD_STANDING`), and his school can still suspend him
//!   (`grades::suspended`).
//! - **Junior colleges** answer to the NJCAA and are not judged here
//!   (`GAPS.md`).
//!
//! The years a rule started that no source here dates to the day (Division
//! II's package) are proposed, not confirmed.

use super::data::Division;

/// Every four-year school's own academic standing (not the NCAA's): a
/// cumulative GPA under this puts a student on probation, and a term under
/// it while on probation, with the cumulative still under it, suspends him.
pub(crate) const GOOD_STANDING: f64 = 2.0;

/// The first academic year (its fall) under Division II's own package.
const D2_PACKAGE: i32 = 2016;
/// The first fall Division II no longer asks 18 of the 24 hours outside
/// summer school.
const D2_ANY_24: i32 = 2025;
/// The first fall the NAIA asks a 2.0 of every man past his first year.
const NAIA_GPA_FROM: i32 = 2022;
/// The first fall term Division I football's 9-hour rule reads.
const NINE_FROM: i32 = 2011;

/// Hours of the fall term under which a Division I football player owes
/// games next season.
pub(crate) const NINE_HOURS: u8 = 9;
/// The games he owes: the first four of the season.
pub(crate) const NINE_GAMES: u8 = 4;
/// The hours from one fall to the next, summer school's included, that win
/// games back: all of them once in his career, `NINE_BACK` any other time.
pub(crate) const NINE_REPAIR: u8 = 27;
pub(crate) const NINE_BACK: u8 = 2;

/// What a level asks of a man's hours in an academic year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Hours to pass in the fall term to play in the spring term and the
    /// postseason, and the same for a man in his first year.
    pub fall: u8,
    pub fall_first: u8,
    /// Hours to pass in the spring term to play the next fall.
    pub spring: u8,
    /// Hours to pass over the fall and spring, which summer school can't add
    /// to.
    pub year: u8,
    /// Hours to pass over the year with summer school's.
    pub year_all: u8,
    /// Hours a year on his whole record toward his degree.
    pub pace: u16,
}

/// The hours a level asks in the academic year that starts in the fall of
/// `season`.
pub fn hours(division: Division, season: i32) -> Progress {
    let d1 = Progress { fall: 6, fall_first: 6, spring: 6, year: 18, year_all: 0, pace: 24 };
    match division {
        Division::FBS | Division::FCS => d1,
        Division::D2 if season < D2_PACKAGE => d1,
        // The year is certified for the next fall, by that fall's rules.
        Division::D2 => Progress {
            fall: 9,
            fall_first: 9,
            spring: 9,
            year: if season + 1 < D2_ANY_24 { 18 } else { 0 },
            year_all: 24,
            pace: 0,
        },
        Division::NAIA => Progress { fall: 0, fall_first: 9, spring: 0, year: 0, year_all: 24, pace: 24 },
        Division::D3 | Division::JUCO => Progress::default(),
    }
}

/// The cumulative GPA he needs before his next year at a level, after
/// `years` years in school, at the end of the academic year `season` (the
/// freshman's line is his core average, read in recruiting).
pub fn line_after(division: Division, season: i32, years: i32) -> f64 {
    match division {
        Division::D2 if season >= D2_PACKAGE => 2.0,
        Division::NAIA => {
            if years >= 2 || season + 1 >= NAIA_GPA_FROM {
                2.0
            } else {
                0.0
            }
        }
        Division::D3 => GOOD_STANDING,
        _ => match years {
            ..=1 => 1.8,
            2 => 1.9,
            _ => 2.0,
        },
    }
}

/// Whether football's 9-hour rule reads the fall term of `season` there.
pub fn nine_hour_rule(division: Division, season: i32) -> bool {
    season >= NINE_FROM && matches!(division, Division::FBS | Division::FCS)
}
