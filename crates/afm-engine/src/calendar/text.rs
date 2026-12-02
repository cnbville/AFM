//! Dates and hours as text: the game's one family of forms (sanity check
//! O1, 2026-12-01), in the form the first playable's design already uses
//! ("Wed 4 Mar"). Every date or hour the game writes for a person goes
//! through here, so no screen, mail or line keeps its own month names.
//!
//! - The day comes before the month: "Wed 4 Mar", "4 March".
//! - Short names on a screen ("Wed 4 Mar", "4 Mar", "Mar 2026"); whole
//!   names in what people say and in a page's title ("4 March", "March
//!   2026").
//! - The year only where it matters: each form comes without it and with
//!   it, and `short_text_from` adds it to a row only outside this year.
//! - Hours on your local clock: "7:30 PM", "7 PM" on the hour. A minute
//!   given here is already local (`World::local`, `Zone::local`); only a
//!   league rule's own hour says "ET" (`Moment::clock`).
//!
//! `Date`'s `Display` is the ISO form ("2026-03-04") that the screens,
//! files and the world log read as data. It is never text for a person.

use super::date::{Date, Moment, Weekday};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// "2026-03-04": the data form a screen parses, a file keeps and the world
/// log writes (`Date`'s `Display`). Never text for a person.
pub fn iso(d: Date) -> String {
    d.to_string()
}

/// "March" for month 3 (1 to 12).
pub fn month_name(m: u32) -> &'static str {
    MONTHS[(m.clamp(1, 12) - 1) as usize]
}

/// "Mar" for month 3 (1 to 12).
pub fn month_short(m: u32) -> &'static str {
    &month_name(m)[..3]
}

impl Weekday {
    /// "Wednesday".
    pub fn name(self) -> &'static str {
        WEEKDAYS[self as usize]
    }

    /// "Wed".
    pub fn short(self) -> &'static str {
        &self.name()[..3]
    }
}

/// "Wed 4 Mar": a day on a screen (the top bar's form).
pub fn day_text(d: Date) -> String {
    let (_, m, day) = d.parts();
    format!("{} {day} {}", d.weekday().short(), month_short(m))
}

/// "Wed 4 Mar 2026": a day with its year.
pub fn date_text(d: Date) -> String {
    let (y, m, day) = d.parts();
    format!("{} {day} {} {y}", d.weekday().short(), month_short(m))
}

/// "4 Mar": a day in a row, on a chart or in a short line.
pub fn short_text(d: Date) -> String {
    let (_, m, day) = d.parts();
    format!("{day} {}", month_short(m))
}

/// "4 Mar 2026".
pub fn short_text_year(d: Date) -> String {
    let (y, m, day) = d.parts();
    format!("{day} {} {y}", month_short(m))
}

/// "4 Mar" in `today`'s year, "4 Mar 2025" outside it: a row's day, with
/// the year only where it matters.
pub fn short_text_from(d: Date, today: Date) -> String {
    if d.year() == today.year() { short_text(d) } else { short_text_year(d) }
}

/// "Mar 2026": a month on a screen.
pub fn month_text(d: Date) -> String {
    let (y, m, _) = d.parts();
    format!("{} {y}", month_short(m))
}

/// "4 March": a day as people say it.
pub fn date_words(d: Date) -> String {
    let (_, m, day) = d.parts();
    format!("{day} {}", month_name(m))
}

/// "4 March 2026": a day in words with its year (a birthday, a day in the
/// past).
pub fn date_words_year(d: Date) -> String {
    let (y, m, day) = d.parts();
    format!("{day} {} {y}", month_name(m))
}

/// "March 2026": a month in words, or a page's title.
pub fn month_words(d: Date) -> String {
    let (y, m, _) = d.parts();
    format!("{} {y}", month_name(m))
}

/// When a day was or will be, as someone would say it today: "today",
/// "yesterday", "tomorrow", "on Saturday" inside a week either way, "last
/// week", then "on 3 March".
pub fn when_words(d: Date, today: Date) -> String {
    match d.days_to(today) {
        0 => "today".into(),
        1 => "yesterday".into(),
        -1 => "tomorrow".into(),
        2..=6 | -6..=-2 => format!("on {}", d.weekday().name()),
        7..=13 => "last week".into(),
        _ => format!("on {}", date_words(d)),
    }
}

/// "4 PM" on the hour and "4:30 PM" off it, for a minute after midnight
/// (your local clock, unless the line says whose). The one hour form: a
/// section's start and a moment inside it read alike ("5 AM to 7 AM").
pub fn clock(minute: u16) -> String {
    let h = minute / 60 % 24;
    let m = minute % 60;
    let (h12, ap) = match h {
        0 => (12, "AM"),
        1..=11 => (h, "AM"),
        12 => (12, "PM"),
        _ => (h - 12, "PM"),
    };
    if m == 0 { format!("{h12} {ap}") } else { format!("{h12}:{m:02} {ap}") }
}

impl Moment {
    /// "4 PM ET": a league rule's own hour, Eastern ("all day" when it
    /// has no hour). Your own day's hours go through `World::local` and
    /// `clock` instead.
    pub fn clock(self) -> String {
        if !self.timed() {
            return "all day".to_string();
        }
        format!("{} ET", clock(self.minute))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_family_of_forms() {
        let d = Date::ymd(2026, 3, 4);
        assert_eq!(d.weekday().name(), "Wednesday");
        assert_eq!(d.weekday().short(), "Wed");
        assert_eq!(month_name(9), "September");
        assert_eq!(month_short(9), "Sep");
        assert_eq!(day_text(d), "Wed 4 Mar");
        assert_eq!(date_text(d), "Wed 4 Mar 2026");
        assert_eq!(short_text(d), "4 Mar");
        assert_eq!(short_text_year(d), "4 Mar 2026");
        assert_eq!(short_text_from(d, Date::ymd(2026, 12, 31)), "4 Mar");
        assert_eq!(short_text_from(d, Date::ymd(2027, 1, 1)), "4 Mar 2026");
        assert_eq!(month_text(d), "Mar 2026");
        assert_eq!(date_words(d), "4 March");
        assert_eq!(date_words_year(d), "4 March 2026");
        assert_eq!(month_words(d), "March 2026");
        assert_eq!(d.to_string(), "2026-03-04");
    }

    #[test]
    fn when_words_read_from_today() {
        let today = Date::ymd(2026, 3, 4);
        assert_eq!(when_words(today, today), "today");
        assert_eq!(when_words(today.add(-1), today), "yesterday");
        assert_eq!(when_words(today.add(1), today), "tomorrow");
        assert_eq!(when_words(today.add(-3), today), "on Sunday");
        assert_eq!(when_words(today.add(3), today), "on Saturday");
        assert_eq!(when_words(today.add(-9), today), "last week");
        assert_eq!(when_words(today.add(-20), today), "on 12 February");
    }

    #[test]
    fn hours_on_the_clock() {
        assert_eq!(clock(0), "12 AM");
        assert_eq!(clock(6 * 60 + 35), "6:35 AM");
        assert_eq!(clock(12 * 60 + 5), "12:05 PM");
        assert_eq!(clock(16 * 60), "4 PM");
        assert_eq!(clock(19 * 60), "7 PM");
        assert_eq!(clock(19 * 60 + 30), "7:30 PM");
        assert_eq!(clock(24 * 60 + 5 * 60), "5 AM", "past midnight wraps");
        let d = Date::ymd(2026, 3, 11);
        assert_eq!(Moment::at(d, 16, 0).clock(), "4 PM ET");
        assert_eq!(Moment { date: d, minute: Moment::ALL_DAY }.clock(), "all day");
    }
}
