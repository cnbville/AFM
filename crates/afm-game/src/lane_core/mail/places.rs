//! The class's places as a letter (sanity check hands-on, lane J7): the day
//! the class can no longer take every yes you are waiting on, your
//! recruiting office writes once, with what took the places and what you
//! can do. It comes again only when more yeses wait than the last letter
//! spoke of (`class_places::close_day`), never daily. It is an estimate by
//! your staff and says so.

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
        let subject = if n == 1 {
            "A yes waits for a place in the class".to_string()
        } else {
            format!("{n} yeses wait for a place in the class")
        };
        let mut m =
            pen.memo(&format!("classplaces|{pi}"), a.date, pen.stamp(a.date, 7 * 60 + 15), Job::Personnel, subject);
        m.body = vec![format!(
            "{}, {} would say yes to us today, and the class has no place for {}: {}.",
            pen.dear,
            if n == 1 { "one recruit".to_string() } else { format!("{n} recruits") },
            if n == 1 { "him" } else { "them" },
            join(&named)
        )];
        m.body.push(match a.left {
            l if l < 0 => format!(
                "Our staff's estimate is that the class holds {} more {} than it has places for. Your staff takes no commitment past the class, so each yes waits and his offer stands.",
                -l,
                if l == -1 { "commitment" } else { "commitments" }
            ),
            0 => "Our staff's estimate is that the class has no place left. Your staff takes no commitment past the class, so each yes waits and his offer stands.".to_string(),
            l => format!(
                "Our staff's estimate is {l} {} left in the class, but none at {}: the commitments you hold there fill our plan at the position. An offer holds no place; a commitment does. Your staff takes no commitment past the plan, so each yes waits and his offer stands.",
                if l == 1 { "place" } else { "places" },
                if n == 1 { "his position" } else { "their positions" }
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
        m.body.push(
            "What you can do: [[s:recruit_board|open your board]] and tell a commitment there is no place by pulling his offer, free a place on the roster with a cut, or wait for a commitment to leave. The estimate moves as men decide to leave. When a place opens, your board's order decides who takes it."
                .to_string(),
        );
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
