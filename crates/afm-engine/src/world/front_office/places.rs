//! Your place in each race you are in (sanity check hands-on, lane J6;
//! Cain 2026-12-02, "agree on all"): the daily lists and the man's file show
//! where you stand among the schools after him from one read, which way it
//! moved, and the day a school passed you.
//!
//! The race is the one his file reads: a recruit's (`college::race_at`, the
//! schools that offered him) or a transfer's (`portal::race`, every program
//! that wants him), best first. When a day closes (4:00 AM, after the
//! evening's recruiting and the night's portal decisions) your desk keeps
//! where you stood in each race you are in (`close_day`): your place, how
//! many schools, the schools ahead of you, the last day your place moved
//! and the last day a school passed you into his top schools. A screen
//! reads today's race against that close (`read`), so a move or a pass
//! shows the day it happens and keeps its day after.
//!
//! Only your seat's desk keeps it, and nothing in the world reads it: it
//! changes no race and no decision.

use crate::calendar::Date;
use crate::world::{Stage, World};

use super::college::{Standing, race_at, standing};

/// His top schools: as many as his file names under "His top schools". A
/// school that passes you into them is marked on your lists; one that
/// passes you further down shows only in your place.
pub const TOP: usize = 6;

/// Where you stood in one man's race when a day closed.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Place {
    /// The man (a player id).
    pub id: u32,
    /// A transfer's race in the portal, else a recruit's.
    pub portal: bool,
    /// The day that closed.
    pub date: Date,
    /// Your place in his race, from 1, and how many schools were in it.
    pub place: u16,
    pub of: u16,
    /// The programs ahead of you, best first.
    pub ahead: Vec<u16>,
    /// The last close your place moved at: (that day, the place before,
    /// the place after).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moved: Option<(Date, u16, u16)>,
    /// The last close a school passed you into his top schools at, kept
    /// while that school is still ahead of you: (that day, the best placed
    /// of the schools that passed you, how many did).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passed: Option<(Date, u16, u16)>,
}

/// Your place in a race today, read against the last close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// Your place, from 1, and how many schools are in his race.
    pub place: usize,
    pub of: usize,
    /// The last move: (its day, places gained, below zero places lost).
    /// Today's, against the last close; else the last close that moved.
    pub moved: Option<(Date, i32)>,
    /// The last school to pass you into his top schools, while it is still
    /// ahead of you: (its day, the program, how many passed you that day).
    pub passed: Option<(Date, usize, usize)>,
}

/// Program `j`'s place in `race` (best first) on `today`, against the last
/// close kept for him (`last`). None when `j` isn't in his race.
pub fn read(race: &[(usize, f64)], j: usize, last: Option<&Place>, today: Date) -> Option<Now> {
    let k = race.iter().position(|r| r.0 == j)?;
    let mut now = Now { place: k + 1, of: race.len(), moved: None, passed: None };
    let Some(l) = last else { return Some(now) };
    now.moved = if l.place as usize != now.place {
        Some((today, l.place as i32 - now.place as i32))
    } else {
        l.moved.map(|(d, before, after)| (d, before as i32 - after as i32))
    };
    // The schools ahead of you now that were not at the last close (behind
    // you then, or not yet after him), best placed first.
    let mut passers = race[..k].iter().enumerate().filter(|(_, r)| !l.ahead.contains(&(r.0 as u16)));
    let count = passers.clone().count();
    now.passed = match passers.next() {
        Some((n, r)) if n < TOP => Some((today, r.0, count)),
        _ => l
            .passed
            .filter(|p| race[..k].iter().any(|r| r.0 == p.1 as usize))
            .map(|(d, x, n)| (d, x as usize, n as usize)),
    };
    Some(now)
}

/// Day `d` closes on one race: where program `j` stands in `race`, the
/// move since the last close and the schools that passed it. None when `j`
/// isn't in his race.
pub fn close(id: u32, portal: bool, race: &[(usize, f64)], j: usize, last: Option<&Place>, d: Date) -> Option<Place> {
    let now = read(race, j, last, d)?;
    let place = now.place as u16;
    let moved = match last {
        Some(l) if l.place != place => Some((d, l.place, place)),
        Some(l) => l.moved,
        None => None,
    };
    // Today's pass, else the last one while that school is still ahead.
    let passed = now.passed.map(|(day, x, n)| (day, x as u16, n.min(u16::MAX as usize) as u16));
    Some(Place {
        id,
        portal,
        date: d,
        place,
        of: now.of.min(u16::MAX as usize) as u16,
        ahead: race[..now.place - 1].iter().map(|r| r.0.min(u16::MAX as usize) as u16).collect(),
        moved,
        passed,
    })
}

/// The last close kept for a man's race on your desk.
pub fn last(w: &World, id: u32, portal: bool) -> Option<&Place> {
    w.front_office.college.places.iter().find(|p| p.id == id && p.portal == portal)
}

/// The race his file reads while it is live: a recruit's until he signs
/// (open, or committed to you or elsewhere), a transfer's while he shops.
fn live_race(w: &World, j: usize, i: usize, portal: bool) -> Option<Vec<(usize, f64)>> {
    let p = &w.people[i];
    if portal {
        let shopping = p.stage == Stage::College && p.cal.portal.is_some_and(|e| !e.on_hold() && e.entered <= w.today);
        return shopping.then(|| super::portal::race(w, i));
    }
    matches!(standing(&w.programs, p, j), Standing::Open | Standing::CommittedHere | Standing::CommittedElsewhere)
        .then(|| race_at(w, i))
}

/// The day closes (the 4:00 AM step): your desk keeps where you stand in
/// every race you are in, each recruit on your board holding your offer
/// and each transfer shopping with it. A man out of every race (an offer
/// pulled, signed, gone, settled) leaves the store.
pub(crate) fn close_day(w: &mut World, d: Date) {
    let Some(j) = super::program(w).filter(|&j| w.front_office.college.program == Some(j)) else { return };
    let desk = &w.front_office.college;
    if desk.board.is_empty() && desk.portal.is_empty() && desk.places.is_empty() {
        return;
    }
    let mut men: Vec<(u32, bool)> =
        desk.board.iter().filter(|t| t.offered.is_some() && t.pulled.is_none()).map(|t| (t.id, false)).collect();
    men.extend(
        desk.portal.iter().filter(|t| !t.settled && t.offered.is_some() && t.committed.is_none()).map(|t| (t.id, true)),
    );
    let ids: Vec<u32> = men.iter().map(|m| m.0).collect();
    let at = super::indices(w, &ids);
    let mut out = Vec::with_capacity(men.len());
    // Every race is read on the same morning: each school's line and room
    // once for all of them (`PaidScope`).
    let paid = crate::world::recruiting::PaidScope::open(w);
    for (id, portal) in men {
        let Some(&i) = at.get(&id) else { continue };
        let Some(race) = live_race(w, j, i, portal) else { continue };
        if let Some(p) = close(id, portal, &race, j, last(w, id, portal), d) {
            out.push(p);
        }
    }
    drop(paid);
    w.front_office.college.places = out;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A race of `n` schools in the order given, best first.
    fn race(order: &[usize]) -> Vec<(usize, f64)> {
        order.iter().enumerate().map(|(k, &j)| (j, 1.0 - 0.01 * k as f64)).collect()
    }

    const YOU: usize = 7;

    #[test]
    fn the_first_close_has_a_place_and_nothing_moved() {
        let d = Date::ymd(2038, 1, 5);
        let r = race(&[1, 2, YOU, 3, 4]);
        let now = read(&r, YOU, None, d).unwrap();
        assert_eq!((now.place, now.of, now.moved, now.passed), (3, 5, None, None));
        let p = close(9, true, &r, YOU, None, d).unwrap();
        assert_eq!((p.place, p.of, p.ahead.clone(), p.moved, p.passed), (3, 5, vec![1, 2], None, None));
        assert!(read(&race(&[1, 2]), YOU, None, d).is_none(), "out of his race: no place");
    }

    #[test]
    fn a_move_shows_the_day_it_happens_and_keeps_its_day_after() {
        let d1 = Date::ymd(2038, 1, 5);
        let d2 = d1.add(1);
        let d3 = d1.add(2);
        let first = close(9, false, &race(&[1, 2, 3, 4, YOU, 5]), YOU, None, d1).unwrap();
        // Up three today (5th to 2nd), read before the day closes.
        let today = race(&[1, YOU, 2, 3, 4, 5]);
        let now = read(&today, YOU, Some(&first), d2).unwrap();
        assert_eq!(now.place, 2);
        assert_eq!(now.moved, Some((d2, 3)), "5th to 2nd is up three, today");
        // The day closes on it; the next day nothing moves and the move keeps its day.
        let second = close(9, false, &today, YOU, Some(&first), d2).unwrap();
        assert_eq!(second.moved, Some((d2, 5, 2)));
        let next = read(&today, YOU, Some(&second), d3).unwrap();
        assert_eq!(next.moved, Some((d2, 3)), "the last move, with its day");
        // A fall reads as places lost.
        let worse = read(&race(&[1, 2, 3, YOU, 4, 5]), YOU, Some(&second), d3).unwrap();
        assert_eq!(worse.moved, Some((d3, -2)));
    }

    #[test]
    fn a_school_that_passes_you_into_his_top_schools_is_marked() {
        let d1 = Date::ymd(2038, 1, 5);
        let d2 = d1.add(1);
        let d3 = d1.add(2);
        let first = close(9, true, &race(&[1, 2, YOU, 3, 4]), YOU, None, d1).unwrap();
        // School 4 jumps from behind you to second, school 3 to fourth: two passed you.
        let today = race(&[1, 4, 2, 3, YOU]);
        let now = read(&today, YOU, Some(&first), d2).unwrap();
        assert_eq!(now.passed, Some((d2, 4, 2)), "the best placed of the two, and how many");
        let second = close(9, true, &today, YOU, Some(&first), d2).unwrap();
        assert_eq!(second.passed, Some((d2, 4, 2)));
        // Next day nothing new: the mark keeps its day while school 4 is ahead of you.
        assert_eq!(read(&today, YOU, Some(&second), d3).unwrap().passed, Some((d2, 4, 2)));
        // You pass it back: the mark goes.
        let back = race(&[1, YOU, 4, 2, 3]);
        assert_eq!(read(&back, YOU, Some(&second), d3).unwrap().passed, None);
        // A school that comes into his race ahead of you passed you too.
        let new_school = race(&[11, 1, 4, 2, 3, YOU]);
        assert_eq!(read(&new_school, YOU, Some(&second), d3).unwrap().passed, Some((d3, 11, 1)));
    }

    #[test]
    fn a_pass_below_his_top_schools_shows_only_in_your_place() {
        let d1 = Date::ymd(2038, 1, 5);
        let order: Vec<usize> = (100..120).collect();
        let mut before = order.clone();
        before.insert(12, YOU);
        let first = close(9, true, &race(&before), YOU, None, d1).unwrap();
        assert_eq!(first.place, 13);
        // School 115 moves from behind you to 10th: you are 14th, no mark.
        let mut after: Vec<usize> = order.iter().copied().filter(|&x| x != 115).collect();
        after.insert(9, 115);
        after.insert(13, YOU);
        let now = read(&race(&after), YOU, Some(&first), d1.add(1)).unwrap();
        assert_eq!(now.place, 14);
        assert_eq!(now.moved, Some((d1.add(1), -1)));
        assert_eq!(now.passed, None, "10th is not among his top schools");
    }
}
