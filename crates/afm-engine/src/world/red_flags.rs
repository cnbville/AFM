//! What trouble in college costs a man in a draft (2026-12-28). One read of
//! his public record for every board: the public's, the clubs' and the
//! combined grade's (`grade::board`).
//!
//! Before, each of them read one mark on his season and took the same points
//! for it, a size guessed when a suspension meant a season out and never set
//! beside a real draft. Once coaches ruled game by game (`folk::offfield`,
//! 2026-12-23), a man who sat one game over a DUI paid that price: from about
//! pick 30 to 64 and from 100 to 190, where real clubs took suspended men
//! about 25 picks later (`flag_check`).
//!
//! A matter costs by how it ended for him, what it was and how long ago it
//! was, in logs of the pick, since clubs mind by the round and not by the
//! place: the same matter moves a man from 10 to 13 and one from 100 to 130.
//! The sizes are read off real men (`data/real-world/red_flags.json`) and
//! proposed, not confirmed. Nothing here reads who he is: his stories and
//! his seasons are public.

use super::Person;
use super::folk::claims::record::{self, Mark};
use super::grade::size;
use crate::player::DevelopmentEvent as Ev;
use crate::same::Same;

/// What a matter costs by how it ended, in logs of the pick: no games, one
/// or two, up to half a season, more, or sent off.
const NONE: f64 = 0.12;
const SHORT: f64 = 0.25;
const LONG: f64 = 0.35;
const SEASON: f64 = 0.5;
const SENT_OFF: f64 = 0.75;
/// What is left of it a season later.
const FADE: f64 = 0.85;
/// How much of its cost each matter after the worst one adds: the first says
/// most of what the next one would.
const MORE: f64 = 1.0 / 3.0;
/// Points a log of the pick is worth on the boards of a standard career
/// (`grade::board`'s `MARKS` are about its numbers, and from pick 10 on they
/// fall by about this much a log).
const POINTS: f64 = 4.0;

/// One matter on his record from his college years.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Matter {
    pub age: u32,
    /// What it was, in his story's words ("a DUI"); empty when it doesn't say.
    pub what: String,
    /// Games he sat over it.
    pub games: u32,
    pub sent_off: bool,
}

/// How much a matter counts for by what it was, beside a DUI.
fn weight(what: &str) -> f64 {
    match what {
        "an arrest" | "an arrest after a fight" | "a theft case" | "a gambling case" => 1.2,
        "a team rules violation" => 0.8,
        "academic misconduct" => 0.6,
        // Clubs hardly mind who paid for his flight home: A.J. Green sat
        // four games and went fourth, Chase Young two and went second.
        "an NCAA benefits case" => 0.3,
        _ => 1.0,
    }
}

/// His college trouble, oldest first, each matter once however many lines
/// his story has on it.
pub(crate) fn matters(p: &Person) -> Vec<Matter> {
    let seasons = || p.player.history.iter().filter(|h| h.level.is_college());
    let Some(first) = seasons().map(|h| h.age).min() else { return Vec::new() };
    let mut out: Vec<Matter> = Vec::new();
    for (mark, age) in p.notes.iter().filter_map(|n| record::line(n)).filter(|x| x.1 >= first) {
        // The games he sat for it, or that he was sent off, go on the matter
        // they are about.
        let mut ends = |what: Option<&str>, games: u32, sent_off: bool| {
            let same = |m: &&mut Matter| m.age == age && what.is_none_or(|x| x == m.what);
            match out.iter_mut().rev().find(same) {
                Some(m) => {
                    m.games = m.games.max(games);
                    m.sent_off |= sent_off;
                }
                None => out.push(Matter { age, what: what.unwrap_or_default().to_string(), games, sent_off }),
            }
        };
        match mark {
            Mark::Trouble(what) => out.push(Matter { age, what, games: 0, sent_off: false }),
            Mark::Team(games, why) => ends(Some(&why), count(&games), false),
            // "4 games by the NCAA, for a gambling case"; bad grades are no
            // trouble and name no games.
            Mark::Ineligible(what) => {
                if let Some((games, why)) = what.split_once(", ").filter(|x| count(x.0) > 0) {
                    ends(Some(why.trim_start_matches("for ")), count(games), false);
                }
            }
            Mark::SeasonSuspension => ends(None, 12, false),
            Mark::Dismissed => ends(None, 0, true),
            Mark::League(_) | Mark::Yours(_) => {}
        }
    }
    // A season marked with a suspension or a dismissal his story has no
    // games for: a ruling of yours on an arrest, or an older file's.
    for h in seasons() {
        for (e, sent_off) in [(Ev::Suspended, false), (Ev::Dismissed, true)] {
            let told = |m: &&mut Matter| m.age == h.age;
            if !h.events.has(e)
                || out.iter().any(|m| m.age == h.age && if sent_off { m.sent_off } else { m.games > 0 || m.sent_off })
            {
                continue;
            }
            match out.iter_mut().rev().find(told) {
                Some(m) if sent_off => m.sent_off = true,
                Some(m) => m.games = 1,
                None => out.push(Matter { age: h.age, what: String::new(), games: u32::from(!sent_off), sent_off }),
            }
        }
    }
    out
}

/// "2 games" is 2.
fn count(games: &str) -> u32 {
    games.split(' ').next().and_then(|x| x.parse().ok()).unwrap_or(0)
}

/// What his record costs him on a typical board, in logs of the pick: 0 for
/// a clean one.
pub(crate) fn cost(p: &Person) -> f64 {
    let Some(last) = p.player.history.iter().rev().find(|h| h.level.is_college()).map(|h| h.age) else { return 0.0 };
    let mut each: Vec<f64> = matters(p)
        .iter()
        .map(|m| {
            let ended = match m.games {
                _ if m.sent_off => size("FLAG_OFF", SENT_OFF),
                0 => size("FLAG_NONE", NONE),
                1 | 2 => size("FLAG_SHORT", SHORT),
                3..=6 => size("FLAG_LONG", LONG),
                _ => size("FLAG_SEASON", SEASON),
            };
            ended * weight(&m.what) * size("FLAG_FADE", FADE).same_powi(last.saturating_sub(m.age) as i32)
        })
        .collect();
    each.sort_by(|a, b| b.same_cmp(a));
    each.iter().enumerate().map(|(k, x)| if k == 0 { *x } else { MORE * x }).sum()
}

/// The same in points of a standard career's boards.
pub(crate) fn points(p: &Person) -> f64 {
    POINTS * cost(p)
}

/// Whether a college has sent him off.
pub(crate) fn sent_off(p: &Person) -> bool {
    p.player.history.iter().any(|h| h.level.is_college() && h.events.has(Ev::Dismissed))
}

/// The two marks the class sim keeps, a whole season out and sent off, in a
/// standard board's points.
pub(crate) const CLASS_SEASON: f64 = SEASON * POINTS;
pub(crate) const CLASS_SENT_OFF: f64 = SENT_OFF * POINTS;
