//! Section 4: the season calendar and pacing. Spec: `docs/design/calendar.md`
//! (the 11 agreed topics), `docs/design/calendar-additions.md` (A1-A46) and
//! the build plan `docs/design/calendar-build-plan.md`.
//!
//! This module holds the pure calendar: dates and real anchors per year, the
//! rule books by era and the 12 agreed off-field changes, the infractions
//! rule book by level and era (`infractions`, lane IF0), events with their
//! loudness, pending answers, weather from climate, and the recruiting
//! periods by season and division (`periods`). The world (`world::clock`) runs on it one day at a time.

pub mod anchors;
pub mod born;
pub mod contact;
pub mod data;
pub mod date;
pub mod events;
pub mod infractions;
pub mod periods;
pub mod rules;
pub mod sky;
pub mod text;
pub mod weather;
pub mod zone;

pub use anchors::{CfbPostseason, YearDates};
pub use date::{Date, Moment, Weekday};
pub use events::{Calendar, Event, Kind, Level, Link, Loudness, Pending, Ref};
pub use periods::{
    Period, counts_road_days, has_calendar, junior_day, junior_days, junior_spans, recruiting_period, transfer_period,
};
pub use rules::{Change, ChangeState, RuleBook};
pub use text::{
    clock, date_text, date_words, date_words_year, day_text, iso, month_name, month_short, month_text, month_words,
    short_text, short_text_from, short_text_year, when_words,
};
pub use zone::Zone;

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
}
