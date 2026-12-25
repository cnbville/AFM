//! A day in a recruit's talk (`docs/design/exploding-offers.md`, "In a
//! talk"): you tell him when you need his answer. The ear hears a deadline;
//! here it becomes what the button in his file is, waiting on your confirm:
//!
//! - a day on the place he holds from you, or on something more in the same
//!   line (a bigger number, a promise on his role), good until then;
//! - a day on an offer you make in the same breath: his until then;
//! - on a day he has from you already, more time, or word that it stands.
//!
//! The desk's own rules say whether it can be set (`deadlines::yours`), and
//! he answers the day as he hears it (`deadlines::talk`), never with his
//! word: asked to commit by Sunday, he answers for Sunday, not for tonight.
//! A transfer has no such day, since his window is his clock: his talks read
//! a deadline as before (`deals::pressing`).
//!
//! Before this a deadline said to a recruit only moved his bar by a hair for
//! a proud kid and forced his family's answer into the same minute; nothing
//! ended on the day.

use super::super::Them;
use super::super::deals;
use super::super::ear::{Act, Confirm, Reading, Turn};
use super::super::terms::{Give, Offer, Request};
use super::super::wants::Willing;
use super::recruit;
use crate::calendar::Date;
use crate::calendar::text::date_words;
use crate::world::World;
use crate::world::deadlines::Deadline;
use crate::world::deadlines::talk::{Heard, hear, of_yours};
use crate::world::deadlines::yours::{self, Ask};
use crate::world::folk::pitch::{self, With};
use crate::world::folk::pledge;
use crate::world::folk::scene::{PromiseRead, Scene};
use crate::world::front_office::college;

/// What a day in your line comes to once you confirm it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dated {
    /// A day on the offer he holds (`yours::set`).
    Set(Date, Ask),
    /// The offer in the same line is his until the day ([`with_offer`]).
    With(Date),
    /// The day he has from you, moved back (`yours::extend`).
    Move(Date),
    /// They asked for more time, and the day stands (`yours::stand`).
    Stand,
}

impl Dated {
    /// Its part of "Heard as".
    pub fn heard(&self) -> String {
        match self {
            Dated::Set(d, Ask::Place) => format!("a date on his place, {}", date_words(*d)),
            Dated::Set(d, Ask::More { money, promise }) => {
                let what = match (money.is_some(), promise.is_some()) {
                    (true, true) => "a bigger number and a promise",
                    (true, false) => "a bigger number",
                    _ => "a promise on his role",
                };
                format!("{what}, good until {}", date_words(*d))
            }
            Dated::With(d) => format!("a date on it, {}", date_words(*d)),
            Dated::Move(d) => format!("more time, until {}", date_words(*d)),
            Dated::Stand => "the date stands".into(),
        }
    }

    /// What the coach just told them, for whoever answers.
    fn told(&self) -> String {
        match self {
            Dated::Set(d, Ask::Place) | Dated::With(d) => format!(
                "The coach needs an answer by {}: after that day the offer is gone and the place goes to another recruit",
                date_words(*d)
            ),
            Dated::Set(d, Ask::More { .. }) => format!(
                "What the coach adds is good until {}: without a yes by then it's off the table, and the offer stands at what it was",
                date_words(*d)
            ),
            Dated::Move(d) => format!("The coach gives you more time, until {}", date_words(*d)),
            Dated::Stand => "The coach says the day stands".into(),
        }
    }

    /// The promise it carries, made with the date and not before it.
    fn promise(&self) -> Option<pledge::Kind> {
        match self {
            Dated::Set(_, Ask::More { promise, .. }) => *promise,
            _ => None,
        }
    }
}

/// The day a line to a high school recruit names, if it names one.
pub(super) fn day(w: &World, s: Option<&Scene>, reading: &Reading) -> Option<Date> {
    recruit::with(w, s?).filter(|x| !x.transfer)?;
    reading.acts.iter().rev().find_map(|a| if let Act::Deadline(d) = a { Some(*d) } else { None })
}

/// An offer as he hears it in a line that names a day the desk can put on
/// it: his until then, and his word asked for by then, not in return
/// tonight.
pub(super) fn on_offer(w: &World, s: Option<&Scene>, reading: &Reading, o: &mut Offer) {
    let Some(by) = day(w, s, reading) else { return };
    let Some(x) = s.and_then(|s| recruit::with(w, s)) else { return };
    let ok = if college::offered_here(w, x.id) {
        yours::check(w, x.id, by, &Ask::Place)
    } else {
        yours::check_new(w, x.id, by)
    };
    if ok.is_ok() {
        o.until = Some(by);
        o.back.retain(|r| *r != Request::Commit);
    }
}

/// The day's part of a recruit's turn, once his offers are weighed. True
/// when his answer for the day is his answer to the ask to commit too.
pub(super) fn turn(w: &World, s: &Scene, x: &With, reading: &Reading, promises: &[PromiseRead], t: &mut Turn) -> bool {
    let Some(by) = day(w, Some(s), reading) else { return false };
    // Committed to you, he has given his answer; ready to, he gives it now
    // and needs no day.
    if recruit::committed_to_you(w, Them::Player(x.id)) || recruit::ready(w, x) {
        return false;
    }
    if let Some(o) = yours::open(w, x.id).copied() {
        if !again(w, &o, by, t) {
            return false;
        }
    } else if let Some(k) = t.confirm.iter().position(|c| matches!(c, Confirm::Offer(_))) {
        if !on_line_offer(w, s, x, k, by, t) {
            return false;
        }
    } else if !t.weighed.is_empty() {
        // He turned the offer down or asked for more: a day on it moves
        // nothing.
        t.say.released.push("The day doesn't change his answer to that offer.".into());
        return false;
    } else if !on_his(w, s, x, reading, promises, by, t) {
        return false;
    }
    not_tonight(w, s, t);
    if let Some(d) = &t.dated {
        t.say.heard.push(d.told());
    }
    t.settled.push(format!("the coach asked for your answer by {}", date_words(by)));
    true
}

/// Asked to commit by a day, his "not yet" to committing tonight is no
/// answer to it, and he has refused nothing.
fn not_tonight(w: &World, s: &Scene, t: &mut Turn) {
    let commit = |r: &Request| *r == Request::Commit;
    if !t.asked.iter().any(|(r, wl, _)| commit(r) && *wl == Willing::No) {
        return;
    }
    t.asked.retain(|(r, wl, _)| !(commit(r) && *wl == Willing::No));
    let no = recruit::willing(w, s, &Request::Commit).map(|x| x.1);
    for words in no.into_iter().chain([recruit::WONT.to_string()]) {
        if let Some(k) = t.say.released.iter().position(|x| *x == words) {
            t.say.released.remove(k);
        }
    }
}

/// A day on the offer in the same line, which he would take up. False when
/// the day falls away: he commits on it today, or the desk can't set one.
fn on_line_offer(w: &World, s: &Scene, x: &With, k: usize, by: Date, t: &mut Turn) -> bool {
    let him = Them::Player(x.id);
    let Some(Confirm::Offer(o)) = t.confirm.get(k).cloned() else { return false };
    // On this one he commits today, once you confirm it.
    if deals::commit_path(w, him, &o).is_some_and(|p| p.read.commits()) {
        return undated(t, k);
    }
    let held = college::offered_here(w, x.id);
    let (dated, heard) = match extra(w, x, &o).filter(|_| held) {
        // The desk makes what you add and its day real together.
        Some(ask) => match yours::check(w, x.id, by, &ask) {
            Ok(_) => (Dated::Set(by, ask), hear(w, x.id, by, ask, None)),
            Err(why) => {
                no_day(t, &why);
                return undated(t, k);
            }
        },
        None => {
            let ok = if held { yours::check(w, x.id, by, &Ask::Place) } else { yours::check_new(w, x.id, by) };
            if let Err(why) = ok {
                no_day(t, &why);
                return undated(t, k);
            }
            let stands = deals::offer_stands(w, him, &o).map(|r| r.1);
            (Dated::With(by), hear(w, x.id, by, Ask::Place, stands))
        }
    };
    // "He'd take that" is said of an offer with no day on it.
    t.say.released.retain(|x| x != recruit::TAKES);
    if matches!(dated, Dated::Set(..)) {
        t.confirm.remove(k);
    }
    t.dated = Some(dated);
    says(w, s, x, &o, heard, t);
    true
}

/// A day on the offer he holds, with the promise that hangs on it when the
/// line asks for his word in return. False when the desk can't set it.
fn on_his(w: &World, s: &Scene, x: &With, reading: &Reading, promises: &[PromiseRead], by: Date, t: &mut Turn) -> bool {
    if !college::offered_here(w, x.id) {
        t.notes.push("He holds no offer from you, so there is nothing to put a date on.".into());
        return false;
    }
    let ask = match in_return(reading, promises) {
        Some(k) => Ask::More { money: None, promise: Some(k) },
        None => Ask::Place,
    };
    if let Err(why) = yours::check(w, x.id, by, &ask) {
        no_day(t, &why);
        return false;
    }
    if ask != Ask::Place {
        // Made with the date on your confirm, not as you say it.
        t.pledged.clear();
    }
    t.dated = Some(Dated::Set(by, ask));
    says(w, s, x, &recruit::standing_offer(w, x), hear(w, x.id, by, ask, None), t);
    true
}

/// His answer to the day, and what he'd still want from you before it when
/// he wouldn't say yes as it stands.
fn says(w: &World, s: &Scene, x: &With, o: &Offer, heard: Heard, t: &mut Turn) {
    t.say.released.extend(heard.lines);
    if heard.yes {
        return;
    }
    let (wants, counter) = recruit::wants_by(w, s, x, o);
    if wants.is_empty() {
        return;
    }
    t.say.released.push("Before that day he'd still want some things from you:".into());
    t.say.released.extend(wants);
    t.path_told = true;
    if t.counter.is_none() {
        t.counter = counter;
    }
}

/// He has a day from you already: more time, or your word that it stands.
/// False when the desk can't move it.
fn again(w: &World, x: &Deadline, by: Date, t: &mut Turn) -> bool {
    let waits = yours::waits(w, x);
    let has = date_words(x.by);
    if by > x.by {
        let last = yours::last_day(w);
        let why = match yours::extend_rule(w, x.id) {
            Ok(_) if by <= last => {
                t.dated = Some(Dated::Move(by));
                let new = date_words(by);
                t.say.released.push(if waits {
                    format!("It's the time they asked you for: he's grateful, and you'll have his answer by {new}.")
                } else {
                    format!("He didn't ask for more time, and he takes it: you'll have his answer by {new}.")
                });
                return true;
            }
            Ok(_) => format!("The last day you can name today is {}.", date_words(last)),
            Err(why) => why,
        };
        no_day(t, &why);
        return false;
    }
    if by < x.by {
        t.say.released.push(format!("He reminds you that you gave him until {has}."));
        t.notes.push("A date on his offer can move back, never forward.".into());
    } else if waits {
        t.dated = Some(Dated::Stand);
        t.say.released.push("They asked you for more time, and he hears that the day stands.".into());
    } else {
        t.say.released.push(format!("He knows the day you gave him: {has}."));
    }
    t.say.released.extend(of_yours(w, x).lines);
    true
}

/// The date can't be set: he hears why, and your staff's note says so.
fn no_day(t: &mut Turn, why: &str) {
    t.say.released.push(format!("The game can't put that day on it: {why}"));
    t.notes.push(format!("No date on it: {why}"));
}

/// The offer waits on your confirm without the day.
fn undated(t: &mut Turn, k: usize) -> bool {
    if let Some(Confirm::Offer(o)) = t.confirm.get_mut(k) {
        o.until = None;
    }
    false
}

/// What an offer adds to the one he holds, as a day can carry it: a bigger
/// number, a promise on his role. None when it adds neither, or something a
/// day can't carry (then the day is on his place).
fn extra(w: &World, x: &With, o: &Offer) -> Option<Ask> {
    if !o.terms.is_empty() {
        return None;
    }
    let has = college::money_from(w, x.j, x.i).unwrap_or(0.0);
    let (mut money, mut promise) = (None, None);
    for g in &o.gives {
        match g {
            Give::Money(m) if *m > has => money = Some((Some(*m), None)),
            Give::Money(_) | Give::Scholarship(None) => {}
            Give::Role(0) => promise = Some(pledge::Kind::Start),
            Give::Role(_) => promise = Some(pledge::Kind::Role),
            Give::NoRedshirt => promise = Some(pledge::Kind::NoRedshirt),
            _ => return None,
        }
    }
    (money.is_some() || promise.is_some()).then_some(Ask::More { money, promise })
}

/// The one promise on his role your line makes in return for his word by
/// the day ("commit by Sunday and you start"). None when the line asks for
/// nothing back: a promise made outright is made as you say it.
fn in_return(reading: &Reading, promises: &[PromiseRead]) -> Option<pledge::Kind> {
    let [p] = promises else { return None };
    let asks = reading.acts.iter().any(|a| matches!(a, Act::Request(Request::Commit)));
    if p.fact.is_some() || (!asks && p.condition.is_empty() && p.condition_words.is_empty()) {
        return None;
    }
    pitch::hs_kind(&p.kind).filter(|k| *k != pledge::Kind::Position)
}

/// Whether the date your line sets carries this promise, so it isn't made
/// on its own too.
pub(super) fn carries(t: &Turn, p: &PromiseRead) -> bool {
    let on = t.dated.as_ref().and_then(Dated::promise);
    on.is_some() && pitch::hs_kind(&p.kind) == on
}

/// The offer you confirmed is on his file: the day goes on it. None when it
/// had no day, or he committed on it.
pub fn with_offer(w: &mut World, him: Them, o: &Offer) -> Option<String> {
    let (Them::Player(id), Some(by)) = (him, o.until) else { return None };
    let i = w.person_at(id)?;
    if w.people[i].stage != crate::world::Stage::HighSchool || recruit::committed_to_you(w, him) {
        return None;
    }
    Some(yours::set(w, id, by, Ask::Place).unwrap_or_else(|why| format!("No date on it: {why}")))
}
