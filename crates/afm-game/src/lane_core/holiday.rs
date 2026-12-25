//! A holiday's open books (the seed 402 sanity check, lane T3): what a
//! holiday would pass, shown before you leave, and what it did, shown in
//! the recap when you are back.
//!
//! Before you leave, the dialog lists every huge date in the span (yours
//! switched on, the rest off) and every open decision that falls due in it
//! with what happens to it. When you are back, the recap says what your
//! staff took in your place, what ended while you were away, and which big
//! days were not yours.
//!
//! The screen watches it, as a long press of Next for you (`for_you`):
//! `holiday` with `run: "start"` plays for `for_you::SLICE` and answers
//! `going` with the clock and the day it has reached; the screen shows it and
//! asks for the next slice (`"on"`) until you are back, or ends it there
//! (`"stop"`).

use std::collections::HashSet;
use std::time::{Duration, Instant};

use afm_engine::calendar::{Date, Moment, date_text};
use afm_engine::world::big_days;
use afm_engine::world::decisions::{self, Source};
use afm_engine::world::desk::Also;
use afm_engine::world::folk::{self, plain};
use afm_engine::world::{Back, Holiday, World};
use serde_json::{Value, json};

/// The dialog's list: the huge dates after today up to `until`, each with
/// whether it is yours, or yours if your team gets there (both switched on
/// by default; `last` is the last day such a round can fall on), and the
/// open decisions that fall due by then with what a holiday does to each.
pub fn preview(w: &World, until: Date) -> Value {
    let big: Vec<Value> = big_days::ahead(w, until)
        .into_iter()
        .map(|b| {
            json!({
                "date": b.date.0, "dateText": date_text(b.date), "text": b.text,
                "mine": b.mine, "maybe": b.maybe, "last": b.last.0,
            })
        })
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

/// A holiday under way: the engine's run, what was on the books as you left
/// and the day you asked for.
pub struct Away {
    run: Holiday,
    days: i32,
    start: Date,
    /// The day it ends: the length you asked for, or the first day you
    /// picked to stop for.
    until: Date,
    cut: Option<(Date, String)>,
    books: Before,
    from: Moment,
    filed: Vec<u64>,
}

impl Away {
    /// `days` long. A meeting you picked to stop for (`stops`) brings you
    /// back the morning it is held (the holiday preview's stops); so does a
    /// huge date you switched on (`stop_dates`), yours or not (T3). The ones
    /// you switched off are in `pass_dates`.
    pub fn new(w: &mut World, args: &Value) -> Away {
        let days = args.get("days").and_then(Value::as_u64).unwrap_or(7) as i32;
        let list = |key: &str| -> Vec<i64> {
            let v = args.get(key).and_then(Value::as_array);
            v.map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default()
        };
        let dates = |key: &str| -> Vec<Date> { list(key).into_iter().map(|x| Date(x as i32)).collect() };
        let (start, end) = (w.today, w.today.add(days));
        let mut cut: Option<(Date, String)> = None;
        let mut consider = |d: Date, what: String| {
            if d > start && d <= end && cut.as_ref().is_none_or(|c| d < c.0) {
                cut = Some((d, what));
            }
        };
        let stops = list("stops");
        for s in w.folk.scenes.iter().filter(|s| !s.done && stops.contains(&(s.id as i64))) {
            consider(s.date, format!("the meeting you picked, {}", plain(&s.title)));
        }
        let stop_dates = dates("stop_dates");
        if !stop_dates.is_empty() {
            for b in big_days::ahead(w, end).into_iter().filter(|b| stop_dates.contains(&b.date)) {
                consider(b.date, format!("a day you picked: {}", b.text));
            }
        }
        let until = cut.as_ref().map_or(end, |c| c.0);
        let (from, filed) = (w.now(), crate::views::desk_ids(w));
        let books = Before::take(w);
        Away { run: w.holiday_start(until, &dates("pass_dates")), days, start, until, cut, books, from, filed }
    }

    /// Whether the clock still stands where the holiday left it.
    pub fn holds(&self, w: &World) -> bool {
        self.run.holds(w)
    }

    /// Plays on, for up to `slice` when there is one. Some once you are
    /// back.
    pub fn play(&mut self, w: &mut World, slice: Option<Duration>) -> Option<Back> {
        let t = Instant::now();
        loop {
            // The inbox is filed at each new day on the way: an entrant who
            // decides inside the stretch is gone from the world by its end,
            // and his day's message is written from the day.
            if let Some(b) = self.run.step(w, &mut |w| crate::lane_core::mail::after_days(w)) {
                return Some(b);
            }
            if slice.is_some_and(|s| t.elapsed() >= s) {
                return None;
            }
        }
    }

    /// You ended it: you are back at the stop it has reached.
    pub fn stop(&self, w: &World) -> Back {
        let why = match (self.start.days_to(w.today), self.start.days_to(self.until)) {
            (0, _) => "You came back the day you left.".to_string(),
            (n, all) => format!("You came back early, after {n} of {all} days."),
        };
        Back { day: w.today, why: vec![why] }
    }

    /// Where it is, for the screen.
    pub fn at(&self, w: &World) -> Value {
        json!({
            "going": true,
            "clock": w.clock_text(),
            "day": self.start.days_to(w.today),
            "days": self.start.days_to(self.until),
        })
    }

    /// The return: the stretch's letters and recap, and what brought you
    /// back first. Every return names one: a decision of yours coming due, a
    /// huge moment of yours, the war room, the day you picked to stop for,
    /// your own word, or the length you asked for.
    pub fn back(self, w: &mut World, back: Back) -> Value {
        crate::lane_core::after_days(w);
        // The recap names what your staff took in your place, what ended
        // without you and the big days that were not yours.
        let rows = self.books.rows(w);
        let now = w.now();
        if let Some(c) = w.career.as_mut() {
            c.desk.add_also(self.books.from(), now, rows);
        }
        let mut r = crate::views::stopped(w, self.from, &self.filed);
        let mut why = back.why;
        if why.is_empty() {
            why.push(reason(self.days, self.cut.as_ref(), w.today));
        }
        if let Some(list) = r["why"].as_array_mut() {
            for (k, text) in why.into_iter().enumerate() {
                list.insert(k, json!({ "text": text, "loud": "Huge", "decision": false, "back": true }));
            }
        }
        r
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
