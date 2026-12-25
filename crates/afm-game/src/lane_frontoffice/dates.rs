//! A day on an offer, on your college desk (`docs/design/exploding-offers.md`):
//! what a board row, his file and the calendar show of the dates running on
//! him (yours, and the other schools' you have heard of), the coordinator's
//! read of one before you set it, and what the four moves are asked with
//! (set one, give more time, hold him to it, take it off). The rules, the
//! sums and the words are the engine's (`world::deadlines::yours`).

use afm_engine::calendar::{Date, Weekday, day_text, short_text};
use afm_engine::world::deadlines::yours::{self, Ask, Guess};
use afm_engine::world::deadlines::{Deadline, Ends, State};
use afm_engine::world::folk::{case, pledge};
use afm_engine::world::front_office as fo;
use afm_engine::world::{World, ncaa};
use serde_json::{Value, json};

use crate::Reply;
use crate::views::{self, TeamRef};

/// Days another school's date that is over still shows in his file.
const SHOWN: i32 = 30;
/// Every day this far off is on the menu; past it only the Sundays are.
const EVERY_DAY: i32 = 14;

// --- What the moves are asked with ----------------------------------------------------------

fn id_arg(a: &Value) -> Result<u32, String> {
    a.get("id").and_then(Value::as_u64).map(|v| v as u32).ok_or_else(|| "Missing id.".into())
}

/// The day of a move (`date`, the world's day number).
pub(crate) fn day_arg(a: &Value) -> Result<Date, String> {
    a.get("date").and_then(Value::as_i64).map(|d| Date(d as i32)).ok_or_else(|| "Pick a day.".into())
}

/// What the day is on: `what` is "place", "money" (`nil`, `coll`: the new
/// yearly numbers, with a `role` beside them when a talk put both on the
/// day) or "role" (`role`: the promise's key).
pub(crate) fn ask_arg(a: &Value) -> Result<Ask, String> {
    let money = |k: &str| a.get(k).and_then(Value::as_f64).filter(|x| *x > 0.0);
    let role = || {
        let key = a.get("role").and_then(Value::as_str)?;
        pledge::Kind::ALL.into_iter().find(|k| k.key() == key)
    };
    match a.get("what").and_then(Value::as_str) {
        None | Some("place") => Ok(Ask::Place),
        Some("money") => Ok(Ask::More { money: Some((money("nil"), money("coll"))), promise: role() }),
        Some("role") => Ok(Ask::More { money: None, promise: Some(role().ok_or("Pick a promise.")?) }),
        Some(x) => Err(format!("Nothing to put a day on: {x}.")),
    }
}

/// The arguments that set a day, as the screens send them.
pub(crate) fn set_args(id: u32, by: Date, ask: &Ask) -> Value {
    let mut v = json!({ "id": id, "date": by.0, "what": "place" });
    if let Ask::More { money, promise } = ask {
        v["what"] = json!(if money.is_some() { "money" } else { "role" });
        if let Some((nil, coll)) = money {
            v["nil"] = json!(nil);
            v["coll"] = json!(coll);
        }
        if let Some(k) = promise {
            v["role"] = json!(k.key());
        }
    }
    v
}

// --- What the screens show ------------------------------------------------------------------

fn day(w: &World, d: Date) -> Value {
    json!({ "d": d.0, "date": day_text(d), "in": w.today.days_to(d) })
}

/// The days you can name after `from`: each of the next two weeks, then the
/// Sundays, and the last day there is.
fn days(w: &World, from: Date) -> Vec<Value> {
    let last = yours::last_day(w);
    (1..=from.days_to(last))
        .map(|n| from.add(n))
        .filter(|d| from.days_to(*d) <= EVERY_DAY || d.weekday() == Weekday::Sun || *d == last)
        .map(|d| day(w, d))
        .collect()
}

/// The day the menu opens on: the first Sunday with a week's notice.
fn usual_day(w: &World) -> Date {
    w.today.add(yours::FAIR_NOTICE).on_or_after(Weekday::Sun).min(yours::last_day(w))
}

/// The dates running on him, for his row on the board: yours (`due`), and
/// the first one another school gave him that you know of (`rival_due`).
pub(super) fn on_row(w: &World, id: u32, v: &mut Value) {
    if let Some(x) = yours::open(w, id) {
        v["due"] = json!({
            "date": short_text(x.by),
            "in": x.days_left(w.today),
            "what": yours::what(&x.ends),
            "place": x.ends == Ends::Place,
            "asked": yours::waits(w, x),
        });
    }
    if let Some(x) = yours::rivals(w, id).filter(|x| x.open()).min_by_key(|x| (x.by, x.prog)) {
        v["rival_due"] = json!({
            "team": views::team_brief(w, TeamRef::College(x.prog)),
            "date": short_text(x.by),
            "in": x.days_left(w.today),
            "words": yours::rival_words(w, x),
        });
    }
}

/// A school's date in his list of schools: "wants his answer by 14 Jun".
/// Yours, and another school's when you have heard of it.
pub(super) fn school_line(w: &World, id: u32, x: usize, mine: usize) -> Option<String> {
    let d = afm_engine::world::deadlines::open_on(w, id, x).filter(|d| x == mine || d.known)?;
    let by = short_text(d.by);
    Some(match (x == mine, d.is_extra()) {
        (true, _) => format!("your date: {by}"),
        (false, true) => format!("best number good until {by}"),
        (false, false) => format!("wants his answer by {by}"),
    })
}

/// "Commit by a date" in his file: the one running with your moves on it,
/// or what you can put a day on and why not, how your last one ended, and
/// the other schools' dates you know of.
pub(super) fn section(w: &World, j: usize, id: u32) -> Value {
    let rule = yours::set_rule(w, id);
    let open = yours::open(w, id).map(|x| running(w, x));
    let last = yours::last(w, id).filter(|x| !x.open()).and_then(|x| yours::ended_words(w, x));
    let promised =
        views::person_index(w, id).is_some_and(|i| case::of(&w.people[i], j).is_some_and(|c| c.promise != 0));
    let roles: Vec<Value> = views::person_index(w, id).map_or(Vec::new(), |i| {
        let pos = w.people[i].player.position;
        pledge::Kind::ALL
            .into_iter()
            .map(|k| json!({ "key": k.key(), "text": afm_engine::text::upper_first(&k.words(pos)), "hint": k.hint() }))
            .collect()
    });
    let rivals: Vec<Value> = yours::rivals(w, id)
        .filter(|x| x.open() || x.ended().is_some_and(|d| d.days_to(w.today) <= SHOWN))
        .map(|x| {
            json!({
                "team": views::team_brief(w, TeamRef::College(x.prog)),
                "words": yours::rival_words(w, x),
                "date": short_text(x.by),
                "in": x.days_left(w.today),
                "open": x.open(),
            })
        })
        .collect();
    json!({
        "open": open,
        "can": rule.is_ok(),
        "why": rule.as_ref().err(),
        "days": if rule.is_ok() { days(w, w.today) } else { Vec::new() },
        "pick": usual_day(w).0,
        "fair": yours::FAIR_NOTICE,
        "money": ncaa::nil_open(&w.programs[j], w.year),
        "roles": roles,
        "role_off": promised.then_some("He has a promise on his role from you already."),
        "last": last,
        "again": yours::again(w, id).is_some(),
        "name": yours::name_words(w),
        "rivals": rivals,
    })
}

/// Your date running on him: until when, what hangs on it, whether he asked
/// for more time, how it looks to your staff and the days it can move to.
fn running(w: &World, x: &Deadline) -> Value {
    let later = if yours::extend_rule(w, x.id).is_ok() { days(w, x.by) } else { Vec::new() };
    let week = x.by.add(7).min(yours::last_day(w));
    let guess = yours::now(w, x.id);
    json!({
        "d": x.by.0,
        "date": day_text(x.by),
        "in": x.days_left(w.today),
        "set": day_text(x.set),
        "place": x.ends == Ends::Place,
        "what": yours::what(&x.ends),
        "back": back_words(x),
        "asked": yours::waits(w, x).then(|| x.asked.map(day_text)).flatten(),
        "why": x.asked.and_then(|d| w.deadlines.told(x.id, d)),
        "stands": x.stands,
        "moved": x.more,
        "later": later,
        "week": week.0,
        "why_not": yours::extend_rule(w, x.id).err(),
        "read": guess.map(|g| guess_words(g, x)),
        "tone": guess.map(tone),
    })
}

/// The numbers that come back once the date passes, in words; None when no
/// money hangs on it.
fn back_words(x: &Deadline) -> Option<String> {
    let Ends::Extra(e) = x.ends else { return None };
    let (nil, coll) = e.back?;
    let sum = nil.unwrap_or(0.0) + coll.unwrap_or(0.0);
    Some(if sum > 0.0 {
        format!("After it he is back to {} a year from you.", fo::dollars(sum))
    } else {
        "After it he has no number from you again.".to_string()
    })
}

/// How a date looks, in the coordinator's words, while it runs.
fn guess_words(g: Guess, x: &Deadline) -> &'static str {
    match (g, x.is_extra()) {
        (Guess::Takes, _) => "Your staff expects a yes.",
        (Guess::CoinFlip, _) => "Your staff has it as a coin flip.",
        (Guess::Leans, false) => "Your staff thinks he lets it pass, and his place with it.",
        (Guess::Leans, true) => "Your staff thinks he lets it pass.",
        (Guess::LetsItGo, _) => "Your staff doesn't see him saying yes by then.",
    }
}

fn tone(g: Guess) -> &'static str {
    match g {
        Guess::Takes => "good",
        Guess::CoinFlip => "warn",
        Guess::Leans | Guess::LetsItGo => "bad",
    }
}

/// `recruit_date_read`: a date before you set it, as your recruiting
/// coordinator sees it; `not` when it can't be set like this, with why.
pub(super) fn read(w: &World, _j: usize, a: &Value) -> Reply {
    let id = id_arg(a)?;
    let p = day_arg(a).and_then(|by| yours::preview(w, id, by, ask_arg(a)?));
    Ok(match p {
        Ok(p) => json!({
            "words": p.words, "tone": tone(p.guess), "good": p.good, "bad": p.bad, "cost": p.cost,
        }),
        Err(e) => json!({ "not": e }),
    })
}

// --- The calendar ---------------------------------------------------------------------------

/// A date that runs out on a day, as a line of your calendar.
pub(crate) struct DayLine {
    pub(crate) id: u32,
    pub(crate) short: String,
    pub(crate) full: String,
    pub(crate) sub: String,
}

/// The dates still running, for the board's list of key dates: the day and
/// whose it is, yours and the other schools' you know of.
pub(super) fn ahead(w: &World) -> Vec<(Date, String)> {
    let Some(mine) = fo::program(w) else { return Vec::new() };
    w.deadlines
        .dates
        .iter()
        .filter(|x| x.open() && x.by >= w.today && (x.prog == mine || x.known))
        .filter_map(|x| {
            let name = &w.people[views::person_index(w, x.id)?].name;
            Some((
                x.by,
                if x.prog == mine {
                    format!("Your date for {name} runs out")
                } else {
                    format!("{}'s date for {name} runs out", w.program_name(x.prog))
                },
            ))
        })
        .collect()
}

/// The dates that run out on `d`, or ran to it: yours, and the ones you
/// know of at other schools. One he answered or a staff took off before its
/// day is no longer on it.
pub(crate) fn on_day(w: &World, d: Date) -> Vec<DayLine> {
    let Some(mine) = fo::program(w) else { return Vec::new() };
    w.deadlines
        .dates
        .iter()
        .filter(|x| x.by == d && (x.prog == mine || x.known))
        .filter(|x| matches!(x.state, State::Open | State::Gone(_) | State::Slid(_)))
        .filter_map(|x| {
            let p = &w.people[views::person_index(w, x.id)?];
            let last = p.name.split_whitespace().last().unwrap_or(&p.name);
            let link = format!("[[p:{}|{}]]", x.id, p.name);
            Some(if x.prog == mine {
                DayLine {
                    id: x.id,
                    short: format!("{last}'s date"),
                    full: format!("{link}: your date runs out"),
                    sub: match x.state {
                        State::Open => {
                            let what = afm_engine::text::upper_first(yours::what(&x.ends));
                            format!("{what} is there for him to the end of this day.")
                        }
                        _ => yours::ended_words(w, x).unwrap_or_default(),
                    },
                }
            } else {
                let school = w.program_name(x.prog);
                DayLine {
                    id: x.id,
                    short: format!("{last}: {school}'s date"),
                    full: format!("{link}: {school}'s date runs out"),
                    sub: yours::rival_words(w, x),
                }
            })
        })
        .collect()
}
