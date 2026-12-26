//! When a rookie contract may be opened again: one rule for everyone who
//! asks (your desk, the clubs' extension talks, how a man reads his own
//! pay, and every talk with him).
//!
//! The collective bargaining agreement since 2011 (article 7, section
//! 3(k)): a drafted rookie's contract can't be renegotiated or extended
//! until the last regular-season game of its third year has been played,
//! an undrafted rookie's until the last of its second. It counts contract
//! years, not the seasons he got into a game. Before 2011 no rule of the
//! kind stood in the way.

use super::money::{Contract, Kind};
use crate::world::World;

/// The first class whose contracts the rule covers.
pub const SINCE: i32 = 2011;

/// The last season a rookie contract must play before it may be reopened,
/// or None for a deal the rule doesn't touch.
fn held_through(k: &Contract) -> Option<i32> {
    if k.signed < SINCE {
        return None;
    }
    match k.kind {
        Kind::Rookie => Some(k.signed + 2),
        Kind::Undrafted => Some(k.signed + 1),
        _ => None,
    }
}

/// Whether a season's last regular-season game is behind the world.
fn played(w: &World, season: i32) -> bool {
    if w.year == season {
        return w.today >= w.dates.black_monday;
    }
    // In January the world is a year on while that season still finishes.
    w.year > season && w.prev_dates.as_ref().filter(|d| d.season == season).is_none_or(|d| w.today >= d.black_monday)
}

/// The season a contract is still held through today: until it is over,
/// nobody may talk about a new deal. None once he is free to.
pub fn barred(w: &World, k: &Contract) -> Option<i32> {
    held_through(k).filter(|&s| !played(w, s))
}

/// [`barred`], for a player by his place in the world.
pub fn barred_man(w: &World, i: usize) -> Option<i32> {
    barred(w, w.people[i].pro.as_ref()?.contract.as_ref()?)
}
