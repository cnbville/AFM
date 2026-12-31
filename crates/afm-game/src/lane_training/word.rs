//! His word to you on his own work, for the Progress sub-tab of his
//! Development tab: what he gave you his word to do, your staff's sheet
//! week by week, his test number then and now, and what you put up for it.
//! The engine keeps the sheet (`afm_engine::training::word`).

use afm_engine::calendar::date_text;
use afm_engine::training::word::{self, End, On, Pace, Word};
use afm_engine::world::World;
use serde_json::{Value, json};

/// The most words shown, the newest first.
const SHOWN: usize = 4;

/// Where it stands, in a word or two, and its colour.
fn state(x: &Word) -> (&'static str, &'static str) {
    match (x.end.map(|e| e.0), x.pace()) {
        (Some(End::Kept), _) => ("Kept", "good"),
        (Some(End::Partly), _) => ("Half kept", "warn"),
        (Some(End::Broken), _) => ("Not kept", "bad"),
        (Some(End::Closed), _) if x.on == On::Hurt => ("Never came up", "plain"),
        (Some(End::Closed), _) if x.on.school() || x.on.with_team() => ("Too short to say", "plain"),
        (Some(End::Closed), _) => ("Hurt too long", "plain"),
        (None, Pace::New) if x.summer_from().is_some() || x.on.with_team() => ("Not started yet", "plain"),
        (None, Pace::New) => ("Just started", "plain"),
        (None, Pace::Keeping) => ("Doing it", "good"),
        (None, Pace::Slipping) => ("Letting it slip", "warn"),
        (None, Pace::NotDoing) => ("Not doing it", "bad"),
    }
}

pub(crate) fn tab(w: &World, i: usize) -> Value {
    let id = w.people[i].player.id;
    let mine = w.training.words.iter().rev().filter(|x| x.id == id).take(SHOWN);
    let list: Vec<Value> = mine
        .map(|x| {
            let (done, due) = x.total();
            let (state, tone) = state(x);
            let now = x.end.map_or_else(|| x.now(w, i), |e| e.2);
            let test = x.on.test().zip(x.then).zip(now).map(|((test, then), now)| {
                json!({ "test": test, "then": x.on.number_words(then), "now": x.on.number_words(now) })
            });
            json!({
                "what": x.on.what("his"),
                "sessions": x.on.sessions(),
                "day": date_text(x.day),
                "until": date_text(x.end.map_or(x.until, |e| e.1)),
                "over": x.end.is_some(),
                "state": state,
                "tone": tone,
                "done": done,
                "due": due,
                "test": test,
                "first": match x.summer_from() {
                    Some(from) => format!("The sheet starts with his first week of summer school, on {}", date_text(from)),
                    None if x.on == On::Units => "The sheet starts with his first game week".into(),
                    None if x.on == On::Hurt => "Nothing yet: it counts the games he is hurt for".into(),
                    None if x.on == On::Report => "The sheet starts with the first voluntary week".into(),
                    None if x.on.school() => "The sheet starts with his first full week of class".into(),
                    None => "His first week goes on the sheet on Monday".into(),
                },
                // Playing hurt is counted by the game, the rest by the week.
                "by": if x.on == On::Hurt { "Game on" } else { "Week to" },
                "weeks": x.weeks.iter().map(|y| json!({
                    "monday": date_text(y.monday), "done": y.done, "due": y.due,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({ "list": list, "yours": word::stakes(w, id) })
}
