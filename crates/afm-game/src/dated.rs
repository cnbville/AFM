//! The mornings a 1 January world is played on to, for the worlds that start
//! a career past January (`bin/afm_dated.rs`) and the screen tests' summer
//! world (`tests/common`, `summer_world`).

use afm_engine::calendar::{Date, YearDates};

/// The summer start's day: days before fall camp (summer start question 3,
/// three weeks).
const TAKEOVER_LEAD: i32 = 21;

/// The morning a world of `kind` stands on in `year`: "spring" the first day
/// of spring practice, "summer" the first day of fall camp, "season" the
/// Monday of week 1, "takeover" the summer start's day. None for any other
/// word.
pub fn day(kind: &str, year: i32) -> Option<Date> {
    let d = YearDates::new(year);
    Some(match kind {
        "spring" => d.spring_practice.0,
        "summer" => d.fall_camp,
        "season" => d.cfb_weeks[1].add(-5),
        "takeover" => d.fall_camp.add(-TAKEOVER_LEAD),
        _ => return None,
    })
}
