//! Section 4: the season calendar and pacing. Spec: `docs/design/calendar.md`
//! (the 11 agreed topics), `docs/design/calendar-additions.md` (A1-A46) and
//! the build plan `docs/design/calendar-build-plan.md`.
//!
//! This module holds the pure calendar: dates and real anchors per year, the
//! rule books by era and the 12 agreed off-field changes, the infractions
//! rule book by level and era (`infractions`, lane IF0), events with their
//! loudness, pending answers, weather from climate, and the recruiting
//! periods. The world (`world::clock`) runs on it one day at a time.

pub mod anchors;
pub mod born;
pub mod contact;
pub mod data;
pub mod date;
pub mod events;
pub mod infractions;
pub mod rules;
pub mod text;
pub mod weather;
pub mod zone;

pub use anchors::{CfbPostseason, YearDates};
pub use date::{Date, Moment, Weekday};
pub use events::{Calendar, Event, Kind, Level, Link, Loudness, Pending, Ref};
pub use rules::{Change, ChangeState, RuleBook};
pub use text::{
    clock, date_text, date_words, date_words_year, day_text, iso, month_name, month_short, month_text, month_words,
    short_text, short_text_from, short_text_year, when_words,
};
pub use zone::Zone;

/// The NCAA's FBS recruiting periods (topic 5): what college coaches may do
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
}

/// The FBS recruiting period on a date of football year `y` (modelled on the
/// 2025-26 calendar: quiet Mar 2-Apr 14, contact Apr 15-30, quiet in May,
/// dead May 24-27, quiet May 28-Jun 21, dead Jun 22-Jul 31; the fall
/// evaluation period, contact from late November, dead around both signing
/// days and over the holidays).
/// The spring from April 15 (minor bug B4). Through 2023 an evaluation
/// period to May 31 (168 evaluation days). From the spring of 2024 (the
/// recruiting model of Proposal 2023-14, from August 1, 2023) a contact
/// period to the Saturday before Memorial Day, then dead from the Sunday
/// before it to the Wednesday after, then quiet.
fn spring_period(s: i32, d: Date) -> Period {
    if s < 2024 {
        return Period::Evaluation;
    }
    let mut memorial = Date::nth_weekday(s, 5, Weekday::Mon, 4);
    if memorial.add(7).month() == 5 {
        memorial = memorial.add(7);
    }
    if d < memorial.add(-1) {
        Period::Contact
    } else if d <= memorial.add(2) {
        Period::Dead
    } else {
        Period::Quiet
    }
}

pub fn recruiting_period(y: &YearDates, d: Date) -> Period {
    let (yr, m, day) = d.parts();
    let s = y.season;
    let in_dead = |a: Date, b: Date| d >= a && d <= b;
    // Dead around signing days.
    let nsd_prev = Date::nth_weekday(s, 2, Weekday::Wed, 1);
    if in_dead(nsd_prev.add(-3), nsd_prev) || in_dead(y.signing_day.add(-3), y.signing_day) {
        return Period::Dead;
    }
    if let Some(esp) = y.early_signing
        && in_dead(esp.add(-2), esp.add(2))
    {
        return Period::Dead;
    }
    if yr == s {
        match (m, day) {
            (2, _) | (3, _) => Period::Quiet,
            (4, 1..=14) => Period::Quiet,
            (4, _) | (5, _) => spring_period(s, d),
            // The Memorial Day dead days can run into June.
            (6, 1..=2) if s >= 2024 => spring_period(s, d),
            (6, 1..=21) => Period::Quiet,
            (6, _) | (7, _) => Period::Dead,
            (8, _) => Period::Quiet,
            (9, _) | (10, _) => Period::Evaluation,
            (11, 1..=29) => Period::Evaluation,
            (11, _) => Period::Contact,
            (12, 1..=14) => Period::Contact,
            (12, _) => Period::Dead,
            _ => Period::Quiet,
        }
    } else {
        match (m, day) {
            (1, 1) => Period::Dead,
            (1, _) => Period::Contact,
            _ => Period::Quiet,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grades_move_up_after_each_states_last_day_of_school() {
        use anchors::{hs_seniors, hs_year_end};
        // Every state has its day, from late May to late June.
        for (code, _) in data::HS_YEAR_END {
            let end = hs_year_end(Some(code), 2026);
            assert!(end >= Date::ymd(2026, 5, 20) && end <= Date::ymd(2026, 6, 30), "{code}: {end:?}");
            // Seniors on the last day, rising seniors the day after.
            assert_eq!(hs_seniors(end, Some(code)), 2026, "{code}");
            assert_eq!(hs_seniors(end.add(1), Some(code)), 2027, "{code}");
            assert_eq!(hs_seniors(Date::ymd(2026, 11, 1), Some(code)), 2027, "{code}");
            assert_eq!(hs_seniors(Date::ymd(2027, 1, 15), Some(code)), 2027, "{code}");
        }
        assert_eq!(hs_year_end(Some("GA"), 2026), Date::ymd(2026, 5, 22));
        assert_eq!(hs_year_end(Some("NY"), 2026), Date::ymd(2026, 6, 26));
        // A July start (the summer start) sees the turned grades on its first day.
        assert_eq!(hs_seniors(Date::ymd(2025, 7, 8), Some("SC")), 2026);
        // The new freshman class comes after every state's year has ended,
        // so it is never read as a class still to come.
        for year in 1996..=2045 {
            let y = YearDates::new(year);
            let earliest = data::HS_CALENDARS
                .iter()
                .map(|c| crate::world::hs_year::state_season_dates(c.state, year).0)
                .min()
                .unwrap();
            let class_day = crate::world::hs_year::class_day(y.hs_school_start, earliest);
            let latest = data::HS_YEAR_END.iter().map(|(c, _)| hs_year_end(Some(c), year)).max().unwrap();
            assert!(class_day > latest, "{year}: {class_day:?} before {latest:?}");
        }
    }

    #[test]
    fn recruiting_periods_follow_the_2025_26_calendar() {
        let y = YearDates::new(2026);
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 3, 10)), Period::Quiet);
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 4, 20)), Period::Contact);
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 5, 25)), Period::Dead);
        // B4: contact to the Saturday before Memorial Day, dead Sunday to
        // Wednesday around it (2026: May 23; May 24-27), and the dead days
        // move with it (2025: May 25-28); before 2024 an evaluation period
        // to May 31.
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 5, 23)), Period::Contact);
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 5, 24)), Period::Dead);
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 5, 27)), Period::Dead);
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 5, 28)), Period::Quiet);
        let y25 = YearDates::new(2025);
        assert_eq!(recruiting_period(&y25, Date::ymd(2025, 5, 24)), Period::Contact);
        assert_eq!(recruiting_period(&y25, Date::ymd(2025, 5, 28)), Period::Dead);
        let y22 = YearDates::new(2022);
        assert_eq!(recruiting_period(&y22, Date::ymd(2022, 4, 20)), Period::Evaluation);
        assert_eq!(recruiting_period(&y22, Date::ymd(2022, 5, 26)), Period::Evaluation);
        assert_eq!(recruiting_period(&y22, Date::ymd(2022, 6, 1)), Period::Quiet);
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 6, 10)), Period::Quiet);
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 7, 4)), Period::Dead);
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 10, 2)), Period::Evaluation);
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 12, 2)), Period::Dead, "early signing");
        assert_eq!(recruiting_period(&y, Date::ymd(2026, 12, 25)), Period::Dead);
        assert_eq!(recruiting_period(&y, Date::ymd(2027, 1, 12)), Period::Contact);
        assert_eq!(recruiting_period(&y, Date::ymd(2027, 2, 3)), Period::Dead, "signing day");
    }

    /// Official visits are barred only in dead periods, so the senior fall
    /// (an evaluation period) has them.
    #[test]
    fn official_visits_are_barred_only_in_dead_periods() {
        let y = YearDates::new(2026);
        assert!(recruiting_period(&y, Date::ymd(2026, 10, 2)).official_visits(), "fall evaluation period");
        assert!(recruiting_period(&y, Date::ymd(2026, 4, 20)).official_visits(), "spring contact period");
        assert!(recruiting_period(&y, Date::ymd(2026, 6, 10)).official_visits(), "June quiet period");
        assert!(!recruiting_period(&y, Date::ymd(2026, 7, 4)).official_visits(), "summer dead period");
    }
}
