//! Lane commands: your front office (docs/final-build/plan.md, lane 10).
//! Each desk answers its own commands and returns None for any other:
//! the NFL desk (contracts, tags, free agency, trades, the 53, the cap),
//! the college desk (board, offers, visits, portal, NIL), the high school
//! seat, the setup's leftovers, and your own contract.

use afm_engine::world::World;
use serde_json::{Value, json};

use crate::{Game, Reply};

#[cfg(test)]
mod cases_tests;
pub mod college;
pub(crate) mod dates;
#[cfg(test)]
mod dates_tests;
pub(crate) mod errands;
pub mod finder;
pub mod nfl;
mod pay_cut;
pub(crate) mod place;
#[cfg(test)]
mod place_tests;
pub(crate) mod pulls;
pub mod school;
pub mod setup;
pub(crate) mod stand;
pub mod your_deal;

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    let reply = dispatch(game, cmd, args)?;
    // You acted on a trade offer: its letter says what stands now.
    if (cmd.starts_with("tf_") && cmd != "tf_view" || cmd == "fo_call")
        && reply.is_ok()
        && let Some(w) = game.world.as_mut()
    {
        crate::lane_core::mail::trade::sync(w, true);
    }
    Some(reply)
}

fn dispatch(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    nfl::call(game, cmd, args)
        .or_else(|| finder::call(game, cmd, args))
        .or_else(|| college::call(game, cmd, args))
        .or_else(|| school::call(game, cmd, args))
        .or_else(|| setup::call(game, cmd, args))
        .or_else(|| your_deal::call(game, cmd, args))
        .or_else(|| pay_cut::call(game, cmd, args))
        .or_else(|| errands::call(game, cmd, args))
}

/// What your staff did in your name, newest first (sanity check J10): each
/// act with the man it was about, the staff's reason and the door to the
/// screen where you can still act. "Who runs what" shows it.
pub(crate) fn report_json(w: &World) -> Value {
    let acts: Vec<Value> = w
        .front_office
        .report
        .acts
        .iter()
        .rev()
        .take(40)
        .map(|a| {
            json!({
                "date": crate::views::date_text(a.date),
                "duty": a.duty.name(),
                "what": a.what,
                "why": a.why,
                "id": a.who.as_ref().map(|x| x.0),
                "screen": a.door.screen,
                "door": a.door.text,
            })
        })
        .collect();
    Value::Array(acts)
}
