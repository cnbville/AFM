//! Where you stand in a race, read once (sanity check hands-on, lane J6;
//! Cain 2026-12-02, "agree on all"): your staff's words for your margin
//! over the best other school, and your place among the schools after him
//! with which way it moved and the last school that passed you
//! (`front_office::places`). The recruiting board, the portal desk's
//! targets and both files read it, so a list and a file print the same
//! place for the same man on the same day.

use afm_engine::calendar::{Date, short_text};
use afm_engine::world::World;
use afm_engine::world::front_office::places;
use serde_json::{Value, json};

use crate::views::{self, TeamRef};

/// Your staff's words for your margin over the best other school in his
/// race (`gap`, in the race's own points: above zero you lead) and that
/// school's name, with their tone. One copy for recruits and transfers.
pub(crate) fn margin(gap: f64, other: &str) -> (String, &'static str) {
    match gap {
        g if g > 0.08 => ("Leaning your way".to_string(), "good"),
        g if g > 0.025 => ("You lead".to_string(), "good"),
        g if g > -0.025 => (format!("Even with {other}"), "warn"),
        g if g > -0.08 => ("Listening, not leaning".to_string(), "warn"),
        _ => (format!("Behind {other}, for now"), "bad"),
    }
}

/// "16th".
pub(crate) fn ord(n: usize) -> String {
    let s = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{s}")
}

/// A day beside a move: "today", "yesterday", "on 5 Jan".
fn when(d: Date, today: Date) -> String {
    match d.days_to(today) {
        0 => "today".into(),
        1 => "yesterday".into(),
        _ => format!("on {}", short_text(d)),
    }
}

/// Your place in his race today, as your staff tells it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Line {
    pub(crate) place: usize,
    pub(crate) of: usize,
    /// "16th of 232".
    pub(crate) text: String,
    /// "up 4 today", "down 2 on 5 Jan": the last move.
    pub(crate) moved: Option<String>,
    /// Places gained at the last move, below zero places lost.
    pub(crate) dir: i32,
    /// "Michigan passed you today", "Michigan and 2 more passed you
    /// yesterday": the last school to pass you into his top schools, while
    /// it is still ahead of you.
    pub(crate) passed: Option<String>,
    pub(crate) passer: Option<usize>,
}

impl Line {
    /// "16th of 232, up 4 today".
    pub(crate) fn line(&self) -> String {
        match &self.moved {
            Some(m) => format!("{}, {m}", self.text),
            None => self.text.clone(),
        }
    }

    pub(crate) fn json(&self, w: &World) -> Value {
        json!({
            "n": self.place, "of": self.of, "text": self.text, "moved": self.moved, "dir": self.dir,
            "line": self.line(), "passed": self.passed,
            "passer": self.passer.map(|x| views::team_brief(w, TeamRef::College(x))),
        })
    }
}

/// Program `j`'s place today in a man's race (`race`, the one his file
/// reads, best first), against where your desk kept it when the last day
/// closed. None when `j` isn't in his race.
pub(crate) fn line(w: &World, j: usize, id: u32, portal: bool, race: &[(usize, f64)]) -> Option<Line> {
    let now = places::read(race, j, places::last(w, id, portal), w.today)?;
    let (moved, dir) = match now.moved {
        Some((d, n)) if n > 0 => (Some(format!("up {n} {}", when(d, w.today))), n),
        Some((d, n)) if n < 0 => (Some(format!("down {} {}", -n, when(d, w.today))), n),
        _ => (None, 0),
    };
    let passed = now.passed.map(|(d, x, n)| {
        let more = if n > 1 { format!(" and {} more", n - 1) } else { String::new() };
        format!("{}{more} passed you {}", w.program_name(x), when(d, w.today))
    });
    Some(Line {
        place: now.place,
        of: now.of,
        text: format!("{} of {}", ord(now.place), now.of),
        moved,
        dir,
        passed,
        passer: now.passed.map(|p| p.1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_read_as_words() {
        assert_eq!(ord(1), "1st");
        assert_eq!(ord(4), "4th");
        assert_eq!(ord(12), "12th");
        assert_eq!(ord(16), "16th");
        assert_eq!(ord(22), "22nd");
        assert_eq!(ord(113), "113th");
    }

    #[test]
    fn the_margin_reads_the_same_for_every_race() {
        assert_eq!(margin(0.1, "Clemson"), ("Leaning your way".to_string(), "good"));
        assert_eq!(margin(0.03, "Clemson"), ("You lead".to_string(), "good"));
        assert_eq!(margin(0.0, "Clemson"), ("Even with Clemson".to_string(), "warn"));
        assert_eq!(margin(-0.05, "Clemson"), ("Listening, not leaning".to_string(), "warn"));
        assert_eq!(margin(-0.2, "Clemson"), ("Behind Clemson, for now".to_string(), "bad"));
    }

    #[test]
    fn a_move_says_its_day() {
        let today = Date::ymd(2038, 1, 8);
        assert_eq!(when(today, today), "today");
        assert_eq!(when(today.add(-1), today), "yesterday");
        assert_eq!(when(Date::ymd(2038, 1, 5), today), "on 5 Jan");
    }
}
