//! Next for you, Continue's second gear (lane T2 of the seed 402 sanity
//! check): the game's side. The engine plays the stops and knows what of
//! yours stands at each one (`world::for_you`); the game files each stop's
//! letters as it is reached, as after every press of Continue, you stand
//! only where it stops, and the stop's card says what stopped the gear, or,
//! at a stop with nothing of yours, that nothing needs you and what the
//! next thing of yours is.

use afm_engine::calendar::Moment;
use afm_engine::world::World;
use afm_engine::world::decisions;
use afm_engine::world::for_you::{self, Stop};
use serde_json::{Value, json};

/// One press: Continue to the next stop, or its second gear to the first
/// stop where something is yours (`gear`). Either way the game files every
/// stop it reaches, you stand only where it stops (so the big moments of
/// the stops it played through go into the recap, T4), and what of yours
/// stands there comes back.
pub fn press(w: &mut World, gear: bool) -> Stop {
    let mut each = |w: &mut World| {
        crate::lane_core::file_days(w);
        // As after every press of Continue: the free pages go back.
        crate::memory::hand_back();
    };
    let stop = if gear {
        for_you::run(w, &mut each)
    } else {
        let start = for_you::Start::new(w);
        Stop { why: for_you::leg(w, &start, &mut each), passed: 0 }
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
    let Some(c) = r.get_mut("card") else { return };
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
