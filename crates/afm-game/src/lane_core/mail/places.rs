//! The class's places as a letter (sanity check hands-on, lane J7): the day
//! your staff no longer takes every yes you are waiting on, your recruiting
//! office writes once, with the reason (the class is full, or only its plan
//! at a position is and the call is yours), what took the places and what
//! you can do. It comes again only when more yeses wait than the last letter
//! spoke of or a full class has places again (`class_places::close_day`),
//! never daily. It is an estimate by your staff and says so.

use afm_engine::calendar::Date;
use afm_engine::world::front_office::class_places;
use afm_engine::world::front_office::index_of;

use super::super::links;
use super::super::people::Job;
use super::{Pen, RECRUITING};
use crate::views::TeamRef;

/// A letter for each day in `from..=to` the book recorded a worse wait.
pub(super) fn letters(pen: &mut Pen, from: Date, to: Date) {
    let w = pen.w;
    let TeamRef::College(pi) = pen.me else { return };
    let book = class_places::book(w);
    for a in book.alerts.iter().filter(|a| a.date >= from && a.date <= to) {
        let n = a.waiting.len();
        let named: Vec<String> = a
            .waiting
            .iter()
            .filter_map(|&id| {
                let i = index_of(w, id)?;
                let p = &w.people[i];
                Some(format!("{} ({})", links::player(id, &p.name), p.player.position.name()))
            })
            .collect();
        // Places left: only your staff's plan by position stops them.
        let yours = a.left > 0;
        let subject = match (yours, n) {
            (true, 1) => "A recruit would commit: your call".to_string(),
            (true, _) => format!("{n} recruits would commit: your call"),
            (false, 1) => "A yes waits for a place in the class".to_string(),
            (false, _) => format!("{n} yeses wait for a place in the class"),
        };
        let mut m =
            pen.memo(&format!("classplaces|{pi}"), a.date, pen.stamp(a.date, 7 * 60 + 15), Job::Personnel, subject);
        m.body = vec![format!(
            "{}, {} would say yes to us today, {}: {}.",
            pen.dear,
            if n == 1 { "one recruit".to_string() } else { format!("{n} recruits") },
            match (yours, n) {
                (true, 1) => "past our plan at his position",
                (true, _) => "past our plan at their positions",
                (false, 1) => "and the class has no place for him",
                (false, _) => "and the class has no place for them",
            },
            join(&named)
        )];
        m.body.push(match a.left {
            l if l < 0 => format!(
                "Our staff's estimate is that the class holds {} more {} than it has places for. Your staff takes no commitment past the class on its own, so each yes waits and his offer stands.",
                -l,
                if l == -1 { "commitment" } else { "commitments" }
            ),
            0 => "Our staff's estimate is that the class has no place left. Your staff takes no commitment past the class on its own, so each yes waits and his offer stands.".to_string(),
            l => format!(
                "The class has {l} {} left by our staff's estimate. The commitments you hold at {} fill our plan there, so taking {} means one fewer at a spot we still need. The plan is ours; the call is yours.",
                if l == 1 { "place" } else { "places" },
                if n == 1 { "his position" } else { "their positions" },
                if n == 1 { "him" } else { "one" }
            ),
        });
        // What took the places: the latest lines up to this day, newest first.
        let took: Vec<String> = book
            .lines
            .iter()
            .rev()
            .filter(|l| l.date <= a.date)
            .take(5)
            .map(|l| {
                format!(
                    "{}: {}.",
                    afm_engine::calendar::short_text(l.date),
                    class_places::words_with(w, l, &links::player)
                )
            })
            .collect();
        if !took.is_empty() {
            m.body.push("What took the places lately:".to_string());
            m.body.extend(took);
        }
        let force = "Force Sign, in a player's menu under More, takes his yes today";
        m.body.push(if yours {
            format!(
                "What you can do: {force}. Leave it, and his offer stands, but he can still choose another school. [[s:recruit_board|Your board]] has each of them."
            )
        } else {
            format!(
                "What you can do: {force} and opens a place for him, and the roster has to be back under its limit by the season. Or [[s:recruit_board|open your board]] and tell a commitment there is no place by pulling his offer, free a place on the roster with a cut, or wait for a commitment to leave. The estimate moves as men decide to leave. When a place opens, your board's order decides who takes it."
            )
        });
        m.keys |= RECRUITING;
        m.loud = 2;
        m.ids = a.waiting.clone();
        m.count = n as u32;
        pen.out.push(m);
    }
}

fn join(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [a] => a.clone(),
        [a, b] => format!("{a} and {b}"),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
