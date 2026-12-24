//! The recruiting calendar by season and division: what a college's coaches
//! may do with a recruit on a day (final college pass, piece 3).
//!
//! - **Division I, August 2021 to December 2027**: the NCAA's published FBS
//!   and FCS football calendars, day by day, from
//!   `data/real-world/recruiting_calendars.csv` (each row with its source),
//!   and the pandemic's shutdown from March 2020 to May 2021.
//! - **Division I after 2027** (`later`): the 2027 calendar carried on, each
//!   date from its anchor (Memorial Day, Labor Day, Thanksgiving).
//! - **Division I before August 2021** (`earlier`): the pattern of the
//!   calendars in the NCAA News Archive (1995, 2002 to 2007, 2013).
//! - **Division II** (`division_two`): its own calendar to July 2024; since
//!   August 2024 a contact period all year but the signing date's two days.
//! - **Division III, the NAIA and junior colleges** have no football
//!   recruiting calendar: a contact period every day.
//!
//! What the files don't settle (the first year of the August and the long
//! summer dead period, the FCS winter from 2013 to 2020, every year after
//! 2027) is proposed, not confirmed: `data/real-world/README.md`.

use std::sync::LazyLock;

use super::anchors::{labor_day, memorial_day, thanksgiving};
use super::{Date, Weekday};
use crate::world::data::Division;

const CALENDARS: &str = include_str!("../../../../data/real-world/recruiting_calendars.csv");

/// The NCAA's recruiting periods (topic 5): what college coaches may do
/// with a recruit on a given day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Period {
    /// In-person contact allowed, on and off campus.
    Contact,
    /// Coaches may watch (practices, games) but not talk off campus.
    Evaluation,
    /// Contact only on the college campus.
    Quiet,
    /// No in-person contact at all.
    Dead,
}

impl Period {
    pub fn name(self) -> &'static str {
        match self {
            Period::Contact => "contact period",
            Period::Evaluation => "evaluation period",
            Period::Quiet => "quiet period",
            Period::Dead => "dead period",
        }
    }
    /// The name with its article: "a contact period", "an evaluation period".
    pub fn a_name(self) -> &'static str {
        match self {
            Period::Contact => "a contact period",
            Period::Evaluation => "an evaluation period",
            Period::Quiet => "a quiet period",
            Period::Dead => "a dead period",
        }
    }
    /// Unofficial visits (paid by the family) happen outside dead periods.
    pub fn unofficial_visits(self) -> bool {
        self != Period::Dead
    }
    /// Official visits (paid by the school) are barred only in dead periods:
    /// a prospect may take one in a contact, evaluation or quiet period. In
    /// the fall evaluation period they fall on the school's home-game
    /// weekends.
    pub fn official_visits(self) -> bool {
        self != Period::Dead
    }
    /// Coaches may watch him at his school: a contact period allows
    /// contacts and evaluations off campus, an evaluation period the second.
    pub fn off_campus(self) -> bool {
        matches!(self, Period::Contact | Period::Evaluation)
    }
    fn parse(s: &str) -> Period {
        match s {
            "contact" => Period::Contact,
            "evaluation" => Period::Evaluation,
            "quiet" => Period::Quiet,
            "dead" => Period::Dead,
            _ => panic!("recruiting_calendars.csv: {s}"),
        }
    }
}

/// A published span of days, first and last included.
#[derive(Clone, Copy, Debug)]
struct Span {
    from: Date,
    to: Date,
    period: Period,
}

/// One subdivision's published spans in order, and the days its calendar
/// opens for transfers who enroll at midyear only.
#[derive(Default)]
struct Published {
    all: Vec<Span>,
    transfers: Vec<Span>,
}

static PUBLISHED: LazyLock<[Published; 2]> = LazyLock::new(|| {
    let day = |s: &str| {
        let mut n = s.split('-').map(|x| x.parse::<i32>().expect("a date in recruiting_calendars.csv"));
        let mut next = || n.next().expect("a date in recruiting_calendars.csv");
        Date::ymd(next(), next() as u32, next() as u32)
    };
    let mut out: [Published; 2] = Default::default();
    for line in CALENDARS.lines().skip(1).filter(|l| !l.is_empty()) {
        let f: Vec<&str> = line.splitn(6, ',').collect();
        let sub = &mut out[usize::from(f[0] == "FCS")];
        let span = Span { from: day(f[1]), to: day(f[2]), period: Period::parse(f[3]) };
        if f[4] == "transfers" { sub.transfers.push(span) } else { sub.all.push(span) }
    }
    for sub in &mut out {
        sub.all.sort_by_key(|x| x.from);
        sub.transfers.sort_by_key(|x| x.from);
    }
    out
});

fn span_on(v: &[Span], d: Date) -> Option<Period> {
    let k = v.partition_point(|x| x.from <= d).checked_sub(1)?;
    (v[k].to >= d).then_some(v[k].period)
}

/// Whether a division has a football recruiting calendar at all: Division
/// III, the NAIA and junior colleges have none.
pub fn has_calendar(division: Division) -> bool {
    matches!(division, Division::FBS | Division::FCS | Division::D2)
}

/// Whether a division limits its staffs' days off campus to watch recruits
/// (`scouting::dept::eval_limits`): Division I only.
pub fn counts_road_days(division: Division) -> bool {
    matches!(division, Division::FBS | Division::FCS)
}

/// The recruiting period on a day for a college of `division`. A Division I
/// program's home game in August or on September 1 or 2 opens its campus
/// inside the dead period: `World::period` knows its games.
pub fn recruiting_period(division: Division, d: Date) -> Period {
    match division {
        Division::FBS | Division::FCS => {
            let fbs = division == Division::FBS;
            if let Some(p) = span_on(&PUBLISHED[usize::from(!fbs)].all, d) {
                p
            } else if d >= Date::ymd(2028, 1, 1) {
                later(fbs, d)
            } else {
                earlier(fbs, d)
            }
        }
        Division::D2 => division_two(d),
        Division::D3 | Division::NAIA | Division::JUCO => Period::Contact,
    }
}

/// The period for a transfer who would enroll at midyear: Division I's
/// winter dead period opens a few January days for him alone.
pub fn transfer_period(division: Division, d: Date) -> Period {
    let own = match division {
        Division::FBS => span_on(&PUBLISHED[0].transfers, d),
        Division::FCS => span_on(&PUBLISHED[1].transfers, d),
        _ => None,
    };
    own.unwrap_or_else(|| recruiting_period(division, d))
}

/// Whether a day is one of a division's junior days, when programs host
/// juniors on campus: a Saturday from January to March its calendar leaves
/// open. Division I hosts them in January's contact days and in March,
/// since its February went dead in 2020.
pub fn junior_day(division: Division, d: Date) -> bool {
    d.weekday() == Weekday::Sat && d.month() <= 3 && recruiting_period(division, d).unofficial_visits()
}

/// The junior days of one spring, January to March of `year`, in order.
pub fn junior_days(division: Division, year: i32) -> Vec<Date> {
    let first = Date::ymd(year, 1, 1).on_or_after(Weekday::Sat);
    (0..14).map(|k| first.add(7 * k)).filter(|&d| junior_day(division, d)).collect()
}

/// The junior days inside one football year (`YearDates`), as the first and
/// last of each stretch: the spring's, then January's for the next class.
pub fn junior_spans(division: Division, season: i32) -> Vec<(Date, Date)> {
    let mut spring = junior_days(division, season);
    spring.retain(|d| d.month() >= 2);
    let mut january = junior_days(division, season + 1);
    january.retain(|d| d.month() == 1);
    [spring, january].iter().filter_map(|v| Some((*v.first()?, *v.last()?))).collect()
}

/// February's national signing day in a year: the first Wednesday.
fn signing_day(year: i32) -> Date {
    Date::nth_weekday(year, 2, Weekday::Wed, 1)
}

/// The Monday of the football coaches' convention in January of a year: the
/// second Monday from 2014 (2019's was the first), the one in the days from
/// January 6 before.
fn convention(year: i32) -> Date {
    match year {
        ..=2013 | 2019 => Date::ymd(year, 1, 6).on_or_after(Weekday::Mon),
        _ => Date::nth_weekday(year, 1, Weekday::Mon, 2),
    }
}

/// Division I after its last published calendar: 2027's, each date from the
/// anchor it falls on in 2026 and 2027.
fn later(fbs: bool, d: Date) -> Period {
    let y = d.year();
    let memorial = memorial_day(y);
    let after = thanksgiving(y).add(4);
    match d.month() {
        1 if d.day() <= 13 => Period::Quiet,
        1 => Period::Contact,
        2 => Period::Dead,
        3 if d < Date::last_weekday(y, 3, Weekday::Mon) => Period::Quiet,
        3..=6 if d < memorial.add(-7) => Period::Contact,
        3..=6 if d <= memorial.add(2) => Period::Dead,
        3..=7 if !fbs || d < Date::nth_weekday(y, 6, Weekday::Mon, 4) => Period::Quiet,
        3..=7 => Period::Dead,
        8.. if d >= after => match (fbs, after.days_to(d)) {
            (false, 4..=17) => Period::Contact,
            (false, 18..=20) => Period::Quiet,
            _ => Period::Dead,
        },
        8.. if fbs => {
            if d.month() == 8 {
                Period::Dead
            } else {
                Period::Evaluation
            }
        }
        _ if d < labor_day(y).add(-14) => Period::Dead,
        _ => Period::Contact,
    }
}

/// Division I before August 2021: the pattern the archive's calendars share.
fn earlier(fbs: bool, d: Date) -> Period {
    let (y, m, _) = d.parts();
    let within = |a: Date, b: Date| d >= a && d <= b;
    match m {
        // August went dead with the long summer dead period.
        8 => {
            if y >= 2018 {
                Period::Dead
            } else {
                Period::Quiet
            }
        }
        // The staff's evaluation days, to the Saturday after Thanksgiving.
        9..=11 if d <= thanksgiving(y).add(2) => Period::Evaluation,
        9..=12 => {
            let dead = winter_dead(fbs, y);
            if d >= dead {
                Period::Dead
            } else if d == dead.add(-1) {
                Period::Quiet
            } else {
                Period::Contact
            }
        }
        1 | 2 if d < signing_day(y).add(-2) => {
            let sunday = signing_day(y).add(-3);
            let c = convention(y);
            if d == sunday {
                return Period::Quiet;
            }
            if long_winter(fbs, y - 1) {
                return if d <= c.add(3) { Period::Dead } else { Period::Contact };
            }
            // The holidays' dead days end on the first Thursday when it
            // comes by the 4th, with a quiet weekend before the convention.
            let thursday = Date::ymd(y, 1, 1).on_or_after(Weekday::Thu);
            let short = thursday.day() <= 4;
            let holidays = if short { thursday } else { Date::ymd(y, 1, 1) };
            if d <= holidays || within(c, c.add(3)) {
                Period::Dead
            } else if d == c.add(-1) || within(c.add(4), c.add(5)) || (short && within(c.add(-3), c)) {
                Period::Quiet
            } else {
                Period::Contact
            }
        }
        // Signing week, Monday to Thursday; FBS's whole month from 2020.
        1 | 2 => {
            if (fbs && y >= 2020) || d <= signing_day(y).add(1) {
                Period::Dead
            } else {
                Period::Quiet
            }
        }
        4 | 5 if d >= Date::ymd(y, 4, 15) => Period::Evaluation,
        6 | 7 if fbs && y >= 2014 => {
            let from = Date::nth_weekday(y, 6, Weekday::Mon, 4);
            let to = if y >= 2018 { Date::ymd(y, 7, 24) } else { from.add(13) };
            if within(from, to) { Period::Dead } else { Period::Quiet }
        }
        _ => Period::Quiet,
    }
}

/// Whether the winter of a fall runs dead from mid-December through the
/// coaches' convention: FBS from 2013, both from the first early signing
/// period in 2017.
fn long_winter(fbs: bool, fall: i32) -> bool {
    fall >= if fbs { 2013 } else { 2017 }
}

/// The Monday Division I's December goes dead: the week of the third
/// Wednesday (the midyear junior college signing date, then the early
/// signing period) in a long winter, the week before Christmas otherwise.
fn winter_dead(fbs: bool, fall: i32) -> Date {
    if long_winter(fbs, fall) {
        Date::nth_weekday(fall, 12, Weekday::Wed, 3).add(-2)
    } else {
        Date::ymd(fall, 12, 17).on_or_after(Weekday::Mon)
    }
}

/// Division II's calendar.
fn division_two(d: Date) -> Period {
    let (y, m, _) = d.parts();
    let sign = signing_day(y);
    // Monday 7 am to Wednesday 7 am of signing week.
    if d == sign.add(-2) || d == sign.add(-1) {
        return Period::Dead;
    }
    if d >= Date::ymd(2024, 8, 1) {
        return Period::Contact;
    }
    // The contact period opened on December 1, and by 2022 on the Monday
    // after Thanksgiving; it closed 33 days after signing day.
    let opens = |fall: i32| if fall >= 2022 { thanksgiving(fall).add(4) } else { Date::ymd(fall, 12, 1) };
    let c = convention(y);
    match m {
        1 if d >= c && d <= c.add(2) => Period::Dead,
        1..=3 if d <= sign.add(33) => Period::Contact,
        4 | 5 if d >= Date::ymd(y, 4, 15) => Period::Evaluation,
        8..=12 if d >= opens(y) => Period::Contact,
        // The high school season, from its first practice.
        8..=12 => Period::Evaluation,
        _ => Period::Quiet,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(division: Division, y: i32, m: u32, d: u32) -> Period {
        recruiting_period(division, Date::ymd(y, m, d))
    }

    /// The days a calendar changes over a stretch, as (month, day, period).
    fn changes(f: impl Fn(Date) -> Period, from: Date, to: Date) -> Vec<(u32, u32, Period)> {
        let mut v = Vec::new();
        let mut last = None;
        let mut d = from;
        while d <= to {
            let p = f(d);
            if last != Some(p) {
                v.push((d.month(), d.day(), p));
                last = Some(p);
            }
            d = d.add(1);
        }
        v
    }

    /// The published 2026-27 FBS and FCS calendars, and 2027's fall.
    #[test]
    fn division_one_follows_the_published_calendars() {
        use Period::*;
        let year = |div| changes(|d| recruiting_period(div, d), Date::ymd(2026, 8, 1), Date::ymd(2027, 12, 31));
        assert_eq!(
            year(Division::FBS),
            [
                (8, 1, Dead),
                (9, 1, Evaluation),
                (11, 30, Dead),
                (1, 1, Quiet),
                (1, 14, Contact),
                (2, 1, Dead),
                (3, 1, Quiet),
                (3, 29, Contact),
                (5, 24, Dead),
                (6, 3, Quiet),
                (6, 28, Dead),
                (9, 1, Evaluation),
                (11, 29, Dead),
            ]
        );
        assert_eq!(
            year(Division::FCS),
            [
                (8, 1, Dead),
                (9, 1, Evaluation),
                (11, 30, Dead),
                (12, 4, Contact),
                (12, 18, Quiet),
                (12, 21, Dead),
                (1, 1, Quiet),
                (1, 14, Contact),
                (2, 1, Dead),
                (3, 1, Quiet),
                (3, 29, Contact),
                (5, 24, Dead),
                (6, 3, Quiet),
                (8, 1, Dead),
                (8, 23, Contact),
                (11, 29, Dead),
                (12, 3, Contact),
                (12, 17, Quiet),
                (12, 20, Dead),
            ]
        );
        // The game's own first summer and winter: 2025-26.
        assert_eq!(on(Division::FBS, 2025, 7, 8), Dead);
        assert_eq!(on(Division::FCS, 2025, 7, 8), Quiet);
        assert_eq!(on(Division::FBS, 2025, 12, 10), Dead);
        assert_eq!(on(Division::FCS, 2025, 12, 10), Contact);
        assert_eq!(on(Division::FBS, 2026, 1, 13), Dead, "the coaches' convention");
        assert_eq!(on(Division::FBS, 2026, 5, 23), Contact);
        assert_eq!(on(Division::FBS, 2026, 5, 27), Dead);
        assert_eq!(on(Division::FBS, 2026, 5, 28), Quiet);
    }

    /// The rows cover every day of their stretch once, for both.
    #[test]
    fn the_published_rows_leave_no_gap() {
        for sub in PUBLISHED.iter() {
            let v: Vec<Span> = sub.all.iter().copied().filter(|x| x.from >= Date::ymd(2021, 8, 1)).collect();
            assert_eq!(v[0].from, Date::ymd(2021, 8, 1));
            assert_eq!(v[v.len() - 1].to, Date::ymd(2027, 12, 31));
            assert!(v.windows(2).all(|x| x[0].to.add(1) == x[1].from));
        }
    }

    /// The years to come carry 2027's calendar on: its rule for later years
    /// gives 2027's own published days.
    #[test]
    fn later_years_carry_2027_on() {
        let mut d = Date::ymd(2027, 1, 1);
        while d <= Date::ymd(2027, 12, 31) {
            assert_eq!(later(true, d), recruiting_period(Division::FBS, d), "FBS {d:?}");
            assert_eq!(later(false, d), recruiting_period(Division::FCS, d), "FCS {d:?}");
            d = d.add(1);
        }
        let mut d = Date::ymd(2026, 9, 1);
        while d <= Date::ymd(2026, 12, 31) {
            assert_eq!(later(true, d), recruiting_period(Division::FBS, d), "FBS {d:?}");
            d = d.add(1);
        }
        assert_eq!(on(Division::FBS, 2031, 2, 14), Period::Dead);
        assert_eq!(on(Division::FCS, 2031, 9, 14), Period::Contact);
    }

    /// The archive's calendars for 2004-05, 2006-07 and FBS's 2013-14 winter.
    #[test]
    fn the_years_before_follow_the_archive() {
        use Period::*;
        let run = |a, b| changes(|d| recruiting_period(Division::FBS, d), a, b);
        assert_eq!(
            run(Date::ymd(2004, 8, 1), Date::ymd(2005, 7, 31)),
            [
                (8, 1, Quiet),
                (9, 1, Evaluation),
                (11, 28, Contact),
                (12, 19, Quiet),
                (12, 20, Dead),
                (1, 2, Contact),
                (1, 9, Quiet),
                (1, 10, Dead),
                (1, 14, Quiet),
                (1, 16, Contact),
                (1, 30, Quiet),
                (1, 31, Dead),
                (2, 4, Quiet),
                (4, 15, Evaluation),
                (6, 1, Quiet),
            ]
        );
        assert_eq!(
            run(Date::ymd(2006, 12, 1), Date::ymd(2007, 2, 28)),
            [
                (12, 1, Contact),
                (12, 17, Quiet),
                (12, 18, Dead),
                (1, 5, Quiet),
                (1, 8, Dead),
                (1, 12, Quiet),
                (1, 14, Contact),
                (2, 4, Quiet),
                (2, 5, Dead),
                (2, 9, Quiet),
            ]
        );
        assert_eq!(on(Division::FBS, 2013, 12, 16), Dead);
        assert_eq!(on(Division::FBS, 2014, 1, 15), Dead);
        assert_eq!(on(Division::FCS, 2014, 1, 9), Contact, "the FCS kept the old winter");
        assert_eq!(on(Division::FBS, 2014, 6, 23), Dead);
        assert_eq!(on(Division::FBS, 2014, 7, 7), Quiet);
        assert_eq!(on(Division::FBS, 2019, 7, 24), Dead);
        assert_eq!(on(Division::FBS, 2019, 2, 20), Quiet);
        assert_eq!(on(Division::FBS, 2020, 2, 20), Dead);
        // The pandemic's shutdown.
        assert_eq!(on(Division::FBS, 2020, 10, 3), Dead);
        assert_eq!(on(Division::FCS, 2021, 5, 31), Dead);
        assert_eq!(on(Division::FBS, 2021, 6, 1), Quiet);
    }

    /// Division II's own calendar, and the levels that have none.
    #[test]
    fn small_colleges_have_their_own() {
        use Period::*;
        assert_eq!(
            changes(|d| recruiting_period(Division::D2, d), Date::ymd(2022, 8, 1), Date::ymd(2023, 7, 31)),
            [
                (8, 1, Evaluation),
                (11, 28, Contact),
                (1, 9, Dead),
                (1, 12, Contact),
                (1, 30, Dead),
                (2, 1, Contact),
                (3, 7, Quiet),
                (4, 15, Evaluation),
                (6, 1, Quiet),
            ]
        );
        assert_eq!(on(Division::D2, 2025, 2, 3), Dead);
        assert_eq!(on(Division::D2, 2025, 2, 5), Contact);
        assert_eq!(on(Division::D2, 2025, 7, 4), Contact);
        for div in [Division::D3, Division::NAIA, Division::JUCO] {
            assert!(!has_calendar(div));
            assert!((0..400).all(|k| recruiting_period(div, Date::ymd(2026, 1, 1).add(k)) == Contact));
        }
    }

    /// Official visits are barred only in dead periods, so the senior fall
    /// (an evaluation period) has them.
    #[test]
    fn official_visits_are_barred_only_in_dead_periods() {
        assert!(on(Division::FBS, 2026, 10, 2).official_visits(), "fall evaluation period");
        assert!(on(Division::FBS, 2026, 4, 20).official_visits(), "spring contact period");
        assert!(on(Division::FBS, 2026, 6, 10).official_visits(), "June quiet period");
        assert!(!on(Division::FBS, 2026, 7, 4).official_visits(), "summer dead period");
    }

    /// A transfer who enrolls at midyear visits in the first January days a
    /// high school recruit can't.
    #[test]
    fn midyear_transfers_get_january_days_of_their_own() {
        let d = Date::ymd(2026, 1, 3);
        assert_eq!(recruiting_period(Division::FBS, d), Period::Dead);
        assert_eq!(transfer_period(Division::FBS, d), Period::Quiet);
        assert_eq!(transfer_period(Division::FBS, Date::ymd(2026, 1, 13)), Period::Dead);
        assert_eq!(transfer_period(Division::D3, d), Period::Contact);
    }

    /// Junior days ask the calendar: none in a Division I February.
    #[test]
    fn junior_days_ask_the_calendar() {
        let days = |div, y| junior_days(div, y).iter().map(|d| (d.month(), d.day())).collect::<Vec<_>>();
        assert_eq!(days(Division::FBS, 2026), [(1, 10), (1, 17), (1, 24), (1, 31), (3, 7), (3, 14), (3, 21), (3, 28)]);
        assert!(days(Division::D3, 2026).contains(&(2, 14)));
        assert!(days(Division::FBS, 2015).contains(&(2, 14)), "February was open then");
    }
}
