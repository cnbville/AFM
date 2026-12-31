//! Warnings on screen actions (custom promises, section 5, "what keeps
//! it"): the confirm card of an action that would break your word names
//! the promise ("Firing Jim Smith breaks your word to Tate, Brooks and
//! Jones"). It reads every open promise at your seat, built kinds and
//! promises of parts alike.

use super::catalogue::{self, Fact};
use super::{About, Mark};
use crate::world::World;
use crate::world::folk::talks::{self, Promise, PromiseKind, PromiseTo};
use crate::world::folk::{Team, person};

/// A screen action that can break a promise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Firing or letting go a coach on your staff.
    Fire(usize),
    /// Cutting, releasing or dismissing a player.
    Cut(u32),
    /// Trading a player away.
    Trade(u32),
    /// Adding a man at his position: a signing, a transfer, a pick; an
    /// offer warns for when he signs.
    Sign(u32),
    /// Moving a player to another position (its index) on his practice plan.
    Move(u32, u8),
    /// Taking another job.
    Leave,
}

/// The man or coach a promise was made to, plain.
fn to_name(w: &World, p: &Promise) -> String {
    match p.to {
        PromiseTo::Player(id) => person(w, id).map_or_else(|| "a player".into(), |i| w.people[i].name.clone()),
        PromiseTo::Coach(c) => w.coaches.get(c).map_or_else(|| "a coach".into(), |x| x.name.clone()),
        PromiseTo::Cast(..) => "a booster".into(),
    }
}

/// What a promise says, plain (promise words carry no links).
fn what(p: &Promise) -> String {
    p.shape.as_deref().map_or_else(|| p.words(), |s| s.plain.clone())
}

/// Whether an open part says a coach stays. One that says he'd be gone is
/// kept by letting him go, never broken.
fn names_coach(p: &Promise, c: usize) -> bool {
    p.shape.as_deref().is_some_and(|s| {
        s.parts.iter().any(|x| {
            x.done.is_none() && x.fact == Fact::CoachJob && x.mark == Mark::Is && x.about == About::Coach(c as u32)
        })
    })
}

/// Whether an open part is about a system the coach installed.
fn names_his_system(w: &World, p: &Promise, c: usize) -> bool {
    let Some(team) = p.team.or(Team::seat(w)) else { return false };
    let Some(inst) = catalogue::installed(w, team) else { return false };
    p.shape.as_deref().is_some_and(|s| {
        s.parts.iter().any(|x| {
            x.done.is_none()
                && x.fact == Fact::System
                && x.mark == Mark::Is
                && inst.by[(x.arg / 8).min(2) as usize] == Some(c)
        })
    })
}

/// Whether adding this man breaks an open signings part ("no other
/// quarterback this class").
fn sign_breaks(w: &World, p: &Promise, pos: u16) -> bool {
    let Some(team) = p.team.or(Team::seat(w)) else { return false };
    p.shape.as_deref().is_some_and(|s| {
        s.parts.iter().any(|x| {
            x.done.is_none()
                && x.fact == Fact::Signings
                && x.mark == Mark::AtMost
                && x.arg == pos
                && x.from <= w.today
                && catalogue::signings(w, team, pos, x.from, w.today) as f32 + 1.0 > x.n
        })
    })
}

/// Whether an open promise is about his place (a built kind of his place,
/// or a promise of parts with a part about it, or care for him).
fn of_his(p: &Promise, id: u32) -> bool {
    talks::of_his_place(p) == Some(id)
        || matches!(p.to, PromiseTo::Player(x) if x == id)
            && p.kind == PromiseKind::Parts
            && p.shape
                .as_deref()
                .is_some_and(|s| s.care || s.parts.iter().any(|x| x.done.is_none() && super::judge::of_place(x.fact)))
}

/// The promises an action would break, in words for its confirm card:
/// "It breaks your word to Marcus Hill: that he starts in the 2027
/// season." At most four, then how many more.
pub fn breaks(w: &World, act: Act) -> Vec<String> {
    let Some(seat) = Team::seat(w) else { return Vec::new() };
    let here = |p: &&Promise| p.kept.is_none() && p.team.is_none_or(|t| t == seat);
    let pos_of = |id: u32| person(w, id).map(|i| w.people[i].player.position as u16);
    let mut hit: Vec<(String, String)> = Vec::new();
    for p in w.folk.promises.iter().filter(here) {
        let lead = match act {
            Act::Fire(c) if names_coach(p, c) => Some(""),
            Act::Fire(c) if names_his_system(w, p, c) => Some("may "),
            Act::Cut(id) | Act::Trade(id) if of_his(p, id) => Some(""),
            // A move he wants breaks nothing (`talks::his_move`).
            Act::Move(id, to)
                if p.to == PromiseTo::Player(id) && talks::names_another_spot(p, to) && !talks::his_move(w, id, to) =>
            {
                Some("")
            }
            Act::Sign(id) if pos_of(id).is_some_and(|pos| sign_breaks(w, p, pos)) => Some(""),
            Act::Leave if p.kind == PromiseKind::Stay || p.shape.as_deref().is_some_and(|s| s.stays()) => Some(""),
            _ => None,
        };
        if let Some(lead) = lead {
            hit.push((lead.to_string(), format!("{}: {}", to_name(w, p), what(p))));
        }
    }
    let mut out: Vec<String> =
        hit.iter().take(4).map(|(lead, t)| format!("It {lead}breaks your word to {t}.")).collect();
    if hit.len() > 4 {
        out.push(format!("And {} more promises.", hit.len() - 4));
    }
    out
}

/// The promises a cut in his NIL deal goes against (the quiet NIL cut,
/// item 6), in words for its question and the morning-before line: a
/// promise of his school pay may break, and every other promise he holds
/// from you is named, since he'll weigh your word against the cut. At
/// most four, then how many more.
pub fn pay_cut(w: &World, id: u32) -> Vec<String> {
    let Some(seat) = Team::seat(w) else { return Vec::new() };
    let mine = |p: &&Promise| {
        p.kept.is_none() && p.team.is_none_or(|t| t == seat) && matches!(p.to, PromiseTo::Player(x) if x == id)
    };
    let pay = |p: &Promise| {
        p.kind == PromiseKind::Contract
            || p.shape.as_deref().is_some_and(|s| s.parts.iter().any(|x| x.done.is_none() && x.fact == Fact::SchoolPay))
    };
    let hit: Vec<String> = w
        .folk
        .promises
        .iter()
        .filter(mine)
        .map(|p| {
            if pay(p) {
                format!("It may break your word to {}: {}.", to_name(w, p), what(p))
            } else {
                format!("He holds your word: {}.", what(p))
            }
        })
        .collect();
    let mut out: Vec<String> = hit.iter().take(4).cloned().collect();
    if hit.len() > 4 {
        out.push(format!("And {} more promises.", hit.len() - 4));
    }
    out
}
