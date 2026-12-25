//! Next for you, Continue's second gear (lane T2 of the seed 402 sanity
//! check): the game's side. The engine plays the stops and knows what of
//! yours stands at each one (`world::for_you`); the game files each stop's
//! letters as it is reached, as after every press of Continue, you stand
//! only where it stops, and the stop's card says what stopped the gear, or,
//! at a stop with nothing of yours, that nothing needs you and what the
//! next thing of yours is.
//!
//! The screen watches a long press (screen gaps of 2026-12-22, GAPS "a long
//! Next for you press"): `continue` with `until: "yours"` and `run: "start"`
//! plays for `SLICE` and answers `going` with the clock and the stops played
//! so far; the screen shows the day and asks for the next slice (`"on"`)
//! until the gear stands, or ends it there (`"stop"`). Between two slices
//! the game answers the screens as ever. Without `run` the press plays in
//! one call, as the tools and tests ask; the world is the same either way.

use afm_engine::calendar::Moment;
use afm_engine::world::World;
use afm_engine::world::decisions;
use afm_engine::world::for_you::{self, Stop};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// How long one slice of a watched press plays before it shows its day. A
/// slice always finishes the stop it is on (proposed, not confirmed).
pub const SLICE: Duration = Duration::from_millis(250);

/// A press of Next for you under way: the engine's run, and the letters on
/// the desk as you pressed (the card's list of what is new since).
pub struct Going {
    run: for_you::Run,
    pub filed: Vec<u64>,
}

impl Going {
    pub fn new(w: &World, filed: Vec<u64>) -> Going {
        Going { run: for_you::Run::new(w), filed }
    }

    /// When you pressed.
    pub fn from(&self) -> Moment {
        self.run.from
    }

    /// Whether the clock still stands where the run left it: Finish the day,
    /// a holiday or another world ends it.
    pub fn holds(&self, w: &World) -> bool {
        self.run.holds(w)
    }

    /// Plays on for up to `SLICE`. Some once the gear stands.
    pub fn play(&mut self, w: &mut World) -> Option<Stop> {
        let t = Instant::now();
        loop {
            if let Some(stop) = self.run.step(w, &mut each_stop) {
                crate::lane_core::desk::stand(w);
                return Some(stop);
            }
            if t.elapsed() >= SLICE {
                return None;
            }
        }
    }

    /// You ended it: you stand at the stop it reached, told the next thing
    /// that is yours from there.
    pub fn stop(self, w: &mut World) -> Stop {
        let mut stop = self.run.stop();
        if let Some(n) = for_you::next(w) {
            stop.why.push(format!("Next of yours, {}: {}.", w.when_text(n.at), n.what));
        }
        crate::lane_core::desk::stand(w);
        stop
    }

    /// Where it is, for the top bar.
    pub fn at(&self, w: &World) -> Value {
        json!({ "going": true, "clock": w.clock_text(), "passed": self.run.passed })
    }
}

/// What the game does at every stop played: it files the stop's letters, as
/// after every press of Continue, and gives the free pages back.
fn each_stop(w: &mut World) {
    crate::lane_core::file_days(w);
    crate::memory::hand_back();
}

/// One press: Continue to the next stop, or its second gear to the first
/// stop where something is yours (`gear`). Either way the game files every
/// stop it reaches, you stand only where it stops (so the big moments of
/// the stops it played through go into the recap, T4), and what of yours
/// stands there comes back.
pub fn press(w: &mut World, gear: bool) -> Stop {
    let stop = if gear {
        for_you::run(w, &mut each_stop)
    } else {
        let start = for_you::Start::new(w);
        Stop { why: for_you::leg(w, &start, &mut each_stop), passed: 0 }
    };
    crate::lane_core::desk::stand(w);
    stop
}

/// The next thing that is yours, for the top bar's hover and the card: what
/// it is and when, on your clock.
pub fn next(w: &World) -> Value {
    match for_you::next(w) {
        Some(n) => json!({ "what": n.what, "when": w.when_text(n.at) }),
        None => Value::Null,
    }
}

/// The card's lines for what is yours at this stop: after the second gear,
/// what stopped it and how far it played (`gear`); at a stop with nothing of
/// yours, that nothing needs you (or nothing new, with decisions still open
/// on the row under Continue) and the next thing that is yours (`quiet`).
pub fn card(w: &World, r: &mut Value, stop: &Stop, gear: bool, from: Moment) {
    // The morning after your game opens its page, whichever way the clock
    // came to it.
    if for_you::morning_after(w)
        && let Some(a) = crate::lane_gameday::after::open(w)
    {
        r["after"] = a;
    }
    let Some(c) = r.get_mut("card") else { return };
    // The week's plan with parts still to check: its line and its door.
    if let Some(text) = for_you::plan_here(w) {
        c["plan"] = json!({ "text": text });
    }
    if gear {
        let played = match stop.passed {
            0 => format!("From {}: the next stop", w.when_text(from)),
            1 => format!("From {}: 1 quiet stop played through", w.when_text(from)),
            n => format!("From {}: {n} quiet stops played through", w.when_text(from)),
        };
        c["gear"] = json!({ "why": stop.why, "played": played, "passed": stop.passed });
    } else if stop.why.is_empty() {
        let open = !decisions::open(w).is_empty();
        c["quiet"] = json!({
            "text": if open { "Nothing new needs you." } else { "Nothing needs you." },
            "next": next(w),
            "horizon": "month",
        });
    }
}
