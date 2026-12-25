//! What your own people hold, and what you're waiting on, for the screens
//! (`folk::holds`, `world::waiting_on`): the read behind your talks, on
//! the coach page, the player's People tab, the Boss tab and your
//! contract.

use afm_engine::calendar::text::day_text;
use afm_engine::world::World;
use afm_engine::world::folk::hiring;
use afm_engine::world::folk::holds::{self, Mark, Stand};
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::talks::PromiseTo;
use afm_engine::world::staff_read;
use afm_engine::world::waiting_on;
use serde_json::{Value, json};

use crate::views::date_text;

fn stand(s: Stand) -> Value {
    json!({ "hand": s.hand, "keep": s.keep, "good": s.good, "bad": s.bad, "facts": s.facts })
}

fn mark(m: Mark) -> Value {
    json!({ "date": m.date.map(date_text), "words": m.words, "good": m.good })
}

/// Where your own job stands, from your side.
pub fn you(w: &World) -> Value {
    holds::you(w).map_or(Value::Null, stand)
}

/// What a player of yours holds: his stand and what's between you.
pub fn player(w: &World, id: u32) -> Value {
    let Some(s) = holds::player(w, id) else { return Value::Null };
    let mut v = stand(s);
    v["between"] = json!(holds::between(w, Them::Player(id)).into_iter().map(mark).collect::<Vec<_>>());
    v
}

/// What a coach on your staff holds: his stand, what's between you and
/// your promises to him.
pub fn coach(w: &World, c: usize) -> Value {
    if staff_read::of_coach(w, c).is_none() {
        return Value::Null;
    }
    let mut v = holds::coach(w, c).map_or_else(|| json!({}), stand);
    v["between"] = json!(holds::between(w, Them::Coach(c)).into_iter().map(mark).collect::<Vec<_>>());
    v["promises"] = json!(
        holds::promised(w, PromiseTo::Coach(c))
            .into_iter()
            .map(|k| super::promise_row(w, k, &w.folk.promises[k]).0)
            .chain(hired_on(w, c))
            .collect::<Vec<_>>()
    );
    v
}

/// The promises his hiring rests on, as rows of the same ledger.
fn hired_on(w: &World, c: usize) -> impl Iterator<Item = Value> + '_ {
    w.folk.hiring.promises.iter().filter(move |p| p.coach == c).map(|p| {
        let what = match p.kind {
            hiring::PROMISE_CALLING => "he calls the plays through his first season".to_string(),
            hiring::PROMISE_TITLE => "a bigger title".to_string(),
            hiring::PROMISE_ASSISTANT => "an assistant of his own".to_string(),
            _ => format!("a top recruit in his room ({})", p.group.name()),
        };
        let (state, name) = match p.kept {
            None => ("open", "Open"),
            Some(true) => ("kept", "Kept"),
            Some(false) => ("broken", "Broken"),
        };
        json!({ "what": what, "due": date_text(p.due), "kept": p.kept, "state": state, "stateName": name })
    })
}

/// Everything you're waiting on, the soonest answer first.
pub fn waiting(w: &World) -> Vec<Value> {
    waiting_on::open(w)
        .into_iter()
        .map(|x| {
            json!({
                "who": x.who,
                "what": x.what,
                "since": x.since.map(date_text),
                "by": x.by.map(|m| if m.timed() { w.when_text(m) } else { day_text(m.date) }),
            })
        })
        .collect()
}
