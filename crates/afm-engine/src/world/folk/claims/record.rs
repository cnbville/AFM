//! His record: the trouble on his own story, past and present (Cain's
//! Jalen Brooks talk, 2026-12-16). The fact sheet holds what is true today
//! (a suspension still running, a case still open, a ruling this month),
//! so a season he sat in 2025 was on no sheet: told "you were suspended in
//! 2025", the check found nothing and read it as a lie he knows, and his
//! card had nothing on it, so the voice denied a suspension his own story
//! keeps.
//!
//! The record is read from the lines his story keeps ("Off-field trouble
//! at 18: a failed drug test.", "Suspended for the season at 18.", an NFL
//! suspension, a dismissal, an eligibility ruling) and from your own
//! rulings that sat him. Each is dated by the football year it fell in: a
//! story line keeps his engine age, which is his age on 31 August as that
//! season starts (`calendar::born`), so his birth date gives the year.
//! A man knows his own record, and a season's suspension or a dismissal is
//! public: a claim about it is checked against the whole record, and his
//! card carries it, so he never denies it.

use crate::calendar::{Date, born};
use crate::world::World;
use crate::world::folk::rules::{Broke, Response};

/// What a line of his record is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Off-field trouble, with what it was ("a DUI arrest").
    Trouble(String),
    /// Sat a whole season by his school.
    SeasonSuspension,
    /// Suspended by the NFL, games and why.
    League(String),
    /// Sat games by your ruling.
    Yours(u8),
    /// Games his school gave him, and what for.
    Team(String, String),
    /// Dismissed from his team.
    Dismissed,
    /// Ruled ineligible (grades, a high school transfer rule).
    Ineligible(String),
}

impl Mark {
    /// The marks that kept him off the field.
    pub fn sat(&self) -> bool {
        !matches!(self, Mark::Trouble(_))
    }
}

/// One line of his record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub mark: Mark,
    /// His age then (the engine's age for the season).
    pub age: u32,
    /// The football year it fell in (the season's year), when his birth
    /// date is known or the entry is dated.
    pub year: Option<i32>,
}

impl Entry {
    /// Whether a calendar year said in words is this entry's: a football
    /// year runs from August into the next calendar year, so the season of
    /// 2025 covers what happened in 2025 and early 2026.
    pub fn in_year(&self, y: i32) -> bool {
        self.year.is_none_or(|s| y == s || y == s + 1)
    }

    /// The entry in words, second person or third ("you", "he").
    pub fn words(&self, you: bool) -> String {
        let when = match self.year {
            Some(y) => format!("in {y}, at {}", self.age),
            None => format!("at {}", self.age),
        };
        let was = if you { "you were" } else { "he was" };
        match &self.mark {
            Mark::Trouble(kind) => format!("off-field trouble {when}: {kind}"),
            Mark::SeasonSuspension => match self.year {
                Some(y) => format!("{was} suspended for the {y} season by {}, at {}", school(you), self.age),
                None => format!("{was} suspended for a season by {}, at {}", school(you), self.age),
            },
            Mark::League(what) => format!("{was} suspended by the NFL {when}: {what}"),
            Mark::Team(games, why) => format!("{was} suspended {games} by {} {when}: {why}", school(you)),
            Mark::Yours(0) => format!("{was} suspended by the coach {when}"),
            Mark::Yours(n) => {
                format!("{was} suspended by the coach {when}, {n} game{}", if *n == 1 { "" } else { "s" })
            }
            Mark::Dismissed => format!("{was} dismissed from the team {when}"),
            Mark::Ineligible(why) => format!("{was} ruled ineligible {when}: {why}"),
        }
    }
}

fn school(you: bool) -> &'static str {
    if you { "your school" } else { "his school" }
}

/// The season year of an engine age: his age on 31 August as the season
/// starts (`calendar::born`). None while his birth date is unknown.
fn season_of(born_on: Date, age: u32) -> Option<i32> {
    if born_on == born::UNKNOWN {
        return None;
    }
    let (y, m, _) = born_on.parts();
    Some(y + age as i32 + i32::from(m >= 9))
}

/// The football year a dated thing fell in: August on is that season.
fn season_of_date(d: Date) -> i32 {
    let (y, m, _) = d.parts();
    if m >= 8 { y } else { y - 1 }
}

/// "at 18: a DUI." -> (18, "a DUI"); "at 18 (why)." -> (18, "why").
fn age_and(rest: &str) -> Option<(u32, String)> {
    let rest = rest.trim().trim_end_matches('.');
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    let age = digits.parse().ok()?;
    let tail = rest[digits.len()..].trim();
    let tail = tail.strip_prefix(':').unwrap_or(tail).trim();
    let tail = tail.trim_start_matches('(').trim_end_matches(')').trim();
    Some((age, tail.to_string()))
}

/// One story line read as a record entry, or none.
pub(crate) fn line(note: &str) -> Option<(Mark, u32)> {
    if let Some(r) = note.strip_prefix("Off-field trouble at ") {
        let (age, kind) = age_and(r)?;
        return Some((Mark::Trouble(kind), age));
    }
    if let Some(r) = note.strip_prefix("Suspended for the season at ") {
        return Some((Mark::SeasonSuspension, age_and(r)?.0));
    }
    // "Suspended 4 games by the NFL at 27 for a failed drug test."
    if let Some(r) = note.strip_prefix("Suspended ")
        && let Some((games, rest)) = r.split_once(" by the NFL at ")
    {
        let (age, why) = age_and(rest)?;
        let why = why.trim_start_matches("for ").to_string();
        return Some((
            Mark::League(if why.is_empty() { games.to_string() } else { format!("{games} for {why}") }),
            age,
        ));
    }
    // "Suspended 2 games by his team at 20 for a DUI."
    if let Some(r) = note.strip_prefix("Suspended ")
        && let Some((games, rest)) = r.split_once(" by his team at ")
    {
        let (age, why) = age_and(rest)?;
        return Some((Mark::Team(games.to_string(), why.trim_start_matches("for ").to_string()), age));
    }
    // "Ruled ineligible for 4 games by the NCAA at 20 for a gambling case."
    if let Some(r) = note.strip_prefix("Ruled ineligible for ")
        && let Some((games, rest)) = r.split_once(" at ")
    {
        let (age, why) = age_and(rest)?;
        return Some((Mark::Ineligible(format!("{games}, {why}")), age));
    }
    for head in ["Dismissed from his team at ", "Dismissed from the team at ", "Dismissed at "] {
        if let Some(r) = note.strip_prefix(head) {
            return Some((Mark::Dismissed, age_and(r)?.0));
        }
    }
    if let Some(r) = note.strip_prefix("Academically ineligible for the fall at ") {
        let (age, why) = age_and(r)?;
        let why = why.trim_start_matches("after the spring term").trim_start_matches(':').trim().to_string();
        return Some((Mark::Ineligible(if why.is_empty() { "grades".into() } else { format!("grades, {why}") }), age));
    }
    // "At 16 he was ruled ineligible for 5 games under the transfer rule."
    if let Some(r) = note.strip_prefix("At ")
        && let Some((age, rest)) = r.split_once(" he was ruled ineligible ")
    {
        return Some((Mark::Ineligible(rest.trim_end_matches('.').to_string()), age.trim().parse().ok()?));
    }
    None
}

/// His record, oldest first: his story's lines and your rulings that sat
/// him.
pub fn record(w: &World, i: usize) -> Vec<Entry> {
    let Some(p) = w.people.get(i) else { return Vec::new() };
    let mut out: Vec<Entry> = p
        .notes
        .iter()
        .filter_map(|n| line(n))
        .map(|(mark, age)| Entry { mark, age, year: season_of(p.born, age) })
        .collect();
    let id = p.player.id;
    let rulings = w.folk.rules.answers_on(id);
    for (k, r) in rulings.iter().enumerate() {
        // The games he had already sat by the ruling.
        let (Broke::Arrest { held: sat, .. } | Broke::Rule { held: sat, .. }) = r.over;
        // An indefinite suspension you ended is the entry you ended it on,
        // with the games it came to.
        let ended = rulings[k + 1..].iter().any(|x| {
            x.response == Response::Reinstate
                && match (x.over, r.over) {
                    (Broke::Arrest { case: a, .. }, Broke::Arrest { case: b, .. }) => a == b,
                    (Broke::Rule { kind: a, .. }, Broke::Rule { kind: b, .. }) => a == b,
                    _ => false,
                }
        });
        let games = match r.response {
            Response::BenchGame => sat.max(1),
            Response::Suspend(n) => sat.max(n),
            Response::Indefinite if ended => continue,
            Response::Indefinite => 0,
            Response::Reinstate => sat,
            _ if sat > 0 => sat,
            _ => continue,
        };
        out.push(Entry { mark: Mark::Yours(games), age: p.age_on(r.date), year: Some(season_of_date(r.date)) });
    }
    out
}

/// His record in words for a card: one line, or none when it is clean.
pub fn words(w: &World, i: usize, you: bool) -> Option<String> {
    let r = record(w, i);
    (!r.is_empty()).then(|| r.iter().map(|e| e.words(you)).collect::<Vec<_>>().join("; "))
}
