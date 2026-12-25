//! A holiday's open books (the seed 402 sanity check, lane T3): what a
//! holiday would pass, shown before you leave, and what it did, shown in
//! the recap when you are back.
//!
//! Before you leave, the dialog lists every huge date in the span (yours
//! switched on, the rest off) and every open decision that falls due in it
//! with what happens to it. When you are back, the recap says what your
//! staff took in your place, what ended while you were away, and which big
//! days were not yours.

use std::collections::HashSet;

use afm_engine::calendar::{Date, Moment, date_text};
use afm_engine::world::World;
use afm_engine::world::big_days;
use afm_engine::world::decisions::{self, Source};
use afm_engine::world::desk::Also;
use afm_engine::world::folk::{self, plain};
use serde_json::{Value, json};

/// The dialog's list: the huge dates after today up to `until`, each with
/// whether it is yours (switched on by default), and the open decisions
/// that fall due by then with what a holiday does to each.
pub fn preview(w: &World, until: Date) -> Value {
    let big: Vec<Value> = big_days::ahead(w, until)
        .into_iter()
        .map(|b| json!({ "date": b.date.0, "dateText": date_text(b.date), "text": b.text, "mine": b.mine }))
        .collect();
    let end = afm_engine::calendar::zone::moment(until, afm_engine::calendar::zone::DAY - 1);
    let decisions: Vec<Value> = decisions::open(w)
        .into_iter()
        .filter(|d| d.by.is_some_and(|b| b <= end))
        .map(|d| {
            let by = d.by.map(|b| w.when_text(b)).unwrap_or_default();
            // A man on your staff takes a meeting; the rest lapse on their
            // own, and the ones that cost bring you back on their day.
            let how = match d.source {
                Source::Meeting(_) => "staff",
                _ if d.costs => "stops",
                _ => "lapses",
            };
            json!({ "what": d.what, "kind": d.kind, "by": by, "how": how, "if_not": d.if_not })
        })
        .collect();
    json!({ "big": big, "decisions": decisions })
}

/// What was on the books when the holiday began.
pub struct Before {
    from: Moment,
    /// Each open decision's source, words and what lapsing it does, and
    /// whether something was due on it (a day it lapses on that changes
    /// something): only those are told as lapsed.
    open: Vec<(Source, String, String, bool)>,
    handed: HashSet<u32>,
}

impl Before {
    pub fn take(w: &World) -> Before {
        Before {
            from: w.now(),
            open: decisions::open(w)
                .into_iter()
                .map(|d| {
                    let due = due(&d);
                    (d.source, d.what, d.if_not, due)
                })
                .collect(),
            handed: w.folk.scenes.iter().filter(|s| s.done && s.handed.is_some()).map(|s| s.id).collect(),
        }
    }

    /// The recap's extra lines for the stretch from then to now: the
    /// meetings your staff took (with who and what came of it), the
    /// decisions that ended without you, and the big days that were not
    /// yours.
    pub fn rows(&self, w: &World) -> Vec<Also> {
        let now = w.now();
        let mut rows = Vec::new();
        for s in w.folk.scenes.iter().filter(|s| s.done && !self.handed.contains(&s.id)) {
            // One that closed with your job was taken by nobody: it is no
            // work your staff did for you.
            let Some(who) = s.handed.as_deref().filter(|h| *h != folk::job::LEFT && decisions::is_meeting(s)) else {
                continue;
            };
            let came = s.outcome.iter().map(|x| plain(x)).collect::<Vec<_>>().join(" ");
            // One nobody can take for you (your boss's): you weren't there.
            let taken =
                if who.starts_with("nobody") { "You weren't there.".to_string() } else { format!("Taken by {who}.") };
            let note = if came.is_empty() { taken } else { format!("{taken} {came}") };
            rows.push(Also {
                kind: "staff".into(),
                at: Moment::at(s.date, 12, 0),
                text: plain(&s.title),
                refs: Vec::new(),
                program: None,
                nfl_team: None,
                note,
            });
        }
        let still: HashSet<Source> = decisions::open(w).into_iter().map(|d| d.source).collect();
        for (source, what, if_not, due) in &self.open {
            // A meeting is the staff's row above; the rest that closed
            // without an answer from you lapsed. A letter with nothing due
            // (last month's postgame notes clearing from the inbox) is no
            // news (screen gaps of 2026-12-22, gap 6).
            if matches!(source, Source::Meeting(_)) || still.contains(source) || !due {
                continue;
            }
            rows.push(Also {
                kind: "lapsed".into(),
                at: now,
                text: what.clone(),
                refs: Vec::new(),
                program: None,
                nfl_team: None,
                note: format!("If you don't: {if_not}"),
            });
        }
        rows.extend(big_days::elsewhere(w, self.from, now));
        rows
    }

    pub fn from(&self) -> Moment {
        self.from
    }
}

/// Whether something was due on a decision: a day it lapses on, and for a
/// letter, an answer that changes something.
fn due(d: &decisions::Decision) -> bool {
    d.by.is_some() && (d.costs || !matches!(d.source, Source::Mail(_)))
}

/// Every unmet need to name why a holiday came back: with no moment of
/// yours and no decision due, it is the day you picked, or the day you
/// asked to stop for.
pub fn reason(days: i32, cut: Option<&(Date, String)>, today: Date) -> String {
    match cut {
        Some((d, what)) if *d == today => format!("Back for {what}, {}.", date_text(*d)),
        _ => format!("Your {days}-day holiday ran its length."),
    }
}
