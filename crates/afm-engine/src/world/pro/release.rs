//! What an NFL club owes a man it cuts (2026-12-24): one reading of a
//! release for every screen and every club's decision (`if_cut`), the
//! termination pay of the labor agreement, and the offset in a deal that
//! lets his next club's pay come off what his old one owes.
//!
//! Termination pay (CBA Article 30; the figures of the 2011 and 2020
//! agreements):
//! - A veteran who has completed four credited seasons, released after his
//!   club's first regular-season game and on its active/inactive list on or
//!   after that day, is due the unpaid balance of the season's base salary.
//! - On a deal signed once the season had begun it is less: what is unpaid
//!   of the first 35% of the salary, or two weeks' salary (at most the
//!   minimum's for seven credited seasons) if that is more; to 2019 25%, or
//!   one week (the minimum's for ten seasons).
//! - He claims it: paid from the day after the regular season to February
//!   1, once in a career. From 2020 a claim worth six weeks' salary or less
//!   leaves him one more in a later season. Never from two clubs for one
//!   season.
//! - Nothing for a man let go over conduct that brought him a suspension of
//!   four games or more, nor when the same club signs him back at no less
//!   before he misses a check.
//! - The club carries it on its cap from the day of the release, and is
//!   relieved of it if he doesn't claim. What his next club pays him
//!   doesn't touch it.
//!
//! Practice squad deals aren't player contracts and carry none.

use super::money::{self, Contract, Kind};
use super::pay::{self, Owed, weeks};
use super::{DeadWhy, ProCareer, Status, market};
use crate::calendar::Date;
use crate::numbers::money as dollars;
use crate::world::World;

/// The share of an in-season deal's salary termination pay covers, and the
/// weeks' salary it is never under (real: 25% and one week in the 2011
/// agreement, 35% and two weeks in 2020's).
pub(crate) fn late_cover(year: i32) -> (f64, usize) {
    if year >= 2020 { (0.35, 2) } else { (0.25, 1) }
}

/// The agreement of 1993 is the first year the world pays it (the terms of
/// the older ones weren't found; proposed, not confirmed).
const FROM: i32 = 1993;

/// The weeks' salary a claim may be worth and still leave him one more
/// (real, 2020 on).
pub const SMALL_CLAIM: f32 = 6.0;

/// A man lets a claim go, and keeps his right for a bigger one, when it is
/// worth less than this many weeks' salary and would use the right up
/// (proposed, not confirmed: the rule leaves the claim to him).
pub const NOT_WORTH_IT: f32 = 2.0;

/// A termination pay claim he made.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Claim {
    pub year: i32,
    pub club: usize,
    pub amount: f64,
    /// What it was worth in weeks of the salary he lost.
    pub weeks: f32,
}

/// The part of an `Owed` row that is termination pay: a week of the salary
/// he lost.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Term {
    pub week: f64,
}

/// What a release does to the club's books, read before it is made. Every
/// screen and every club's decision reads this one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IfCut {
    /// Dead money this league year and next.
    pub now: f64,
    pub later: f64,
    /// What this year's cap gets back.
    pub saves: f64,
    /// Guaranteed salary still owed to him (inside the dead money).
    pub guaranteed: f64,
    /// Termination pay (inside this year's dead money).
    pub termination: f64,
    /// His next club's pay comes off the guaranteed salary.
    pub offsets: bool,
    /// Salary not owed today that will be once the season starts with him
    /// on the roster.
    pub locks: f64,
}

/// Reads a release of player `i` on day `d`: `june1` splits the bonus still
/// to count over two league years. None when he has no contract.
pub fn if_cut(w: &World, i: usize, d: Date, june1: bool) -> Option<IfCut> {
    if_cut_in(w, i, w.year, d, june1)
}

/// `if_cut` on the books of league year `year`, for a cap page that looks
/// ahead: only this year's carries termination pay.
pub fn if_cut_in(w: &World, i: usize, year: i32, d: Date, june1: bool) -> Option<IfCut> {
    let k = w.people[i].pro.as_ref()?.contract.as_ref()?;
    let ours = year == w.year;
    let termination = if ours { termination(w, i, d) } else { 0.0 };
    let (now, later) = k.dead_if_cut(year, d, june1);
    Some(IfCut {
        now: now + termination,
        later,
        saves: k.cap_hit(year) - now - termination,
        guaranteed: k.guaranteed_left(year, d),
        termination,
        offsets: k.offsets,
        locks: if ours { locks(w, i, d) } else { 0.0 },
    })
}

/// Whether he can still claim termination pay this season.
pub fn right_open(c: &ProCareer, year: i32) -> bool {
    match c.claims.as_slice() {
        [] => true,
        [one] => year >= 2020 && one.weeks <= SMALL_CLAIM && one.year < year,
        _ => false,
    }
}

/// Four completed credited seasons, and a right he hasn't used.
fn covered(c: &ProCareer, k: &Contract, year: i32) -> bool {
    year >= FROM && c.credited >= market::VESTED_SEASONS && k.kind != Kind::PracticeSquad && right_open(c, year)
}

/// Termination pay the club would owe player `i` if it let him go on day
/// `d`, beside the salary it guaranteed him.
pub fn termination(w: &World, i: usize, d: Date) -> f64 {
    let year = w.year;
    let (gone, all) = weeks(w, d);
    if gone == 0 || gone >= all {
        return 0.0;
    }
    let Some(c) = w.people[i].pro.as_ref() else { return 0.0 };
    let Some(k) = c.contract.as_ref().filter(|k| covered(c, k, year)) else { return 0.0 };
    // On the active/inactive list since the opener: a man who has spent it
    // all on a reserve list hasn't been.
    let s = c.seasons.iter().rev().find(|s| s.year == year);
    let (full, reserve) = s.map_or((0, 0), |s| (s.full_pay_weeks, s.ir_weeks));
    if c.status == Status::Reserve && full <= reserve {
        return 0.0;
    }
    // Let go while he sits out a long suspension for his own conduct.
    if c.suspended > 0 && c.case.is_some_and(|x| x.games.is_some_and(|g| g >= 4)) {
        return 0.0;
    }
    let Some(y) = k.year(year).filter(|y| !y.void) else { return 0.0 };
    let paid = k.paid_in(year);
    let left = (y.base - paid.base).max(0.0);
    let cover = match paid.late {
        None => left,
        Some(first) => {
            let (_, least) = late_cover(year);
            let top = money::minimum(year, if year >= 2020 { 7 } else { 10 }) / all as f64;
            (first - paid.base).max(least as f64 * k.check_left(year, all).min(top)).min(left)
        }
    };
    let due = (cover - k.guaranteed_in(year, d)).max(0.0);
    // One club a season: he takes the bigger claim.
    let id = w.people[i].player.id;
    if due < 1.0 || pending(w, id, year).is_some_and(|(t, n)| w.clubs[t].owes[n].amount >= due) { 0.0 } else { due }
}

/// Salary a club can still walk away from on day `d`, before the season,
/// that it owes him once he is on the roster for the first game: why a
/// veteran on the edge of a roster is let go that week, and signed the week
/// after.
pub fn locks(w: &World, i: usize, d: Date) -> f64 {
    let year = w.year;
    if weeks(w, d).0 > 0 {
        return 0.0;
    }
    let Some(c) = w.people[i].pro.as_ref() else { return 0.0 };
    let Some(k) = c.contract.as_ref().filter(|k| covered(c, k, year)) else { return 0.0 };
    let base = k.year(year).filter(|y| !y.void).map_or(0.0, |y| y.base);
    (base - k.guaranteed_in(year, d)).max(0.0)
}

/// The claim he has open for a season: the club and its row.
fn pending(w: &World, id: u32, year: i32) -> Option<(usize, usize)> {
    w.clubs.iter().enumerate().find_map(|(t, c)| {
        c.owes.iter().position(|o| o.player == id && o.year == year && o.term.is_some()).map(|n| (t, n))
    })
}

/// Club `t` let him go and owes him `amount` of termination pay: on its cap
/// at once, paid after the season if he claims it. `week` is a week of the
/// salary he lost. A smaller claim on another club falls away.
pub(crate) fn owe(w: &mut World, i: usize, t: usize, amount: f64, week: f64, d: Date) {
    if amount <= 0.0 {
        return;
    }
    let (year, id) = (w.year, w.people[i].player.id);
    if let Some((from, n)) = pending(w, id, year) {
        w.clubs[from].owes.remove(n);
        relieved(w, from, id);
    }
    let checks = weeks(w, d).0 as u8;
    let term = Some(Term { week });
    w.clubs[t].owes.push(Owed { player: id, year, amount, checks, offsets: false, credit: 0.0, term });
    w.clubs[t].add_dead(year, amount, id, DeadWhy::Termination);
}

/// The club owes no termination pay after all: it comes off its cap.
fn relieved(w: &mut World, t: usize, id: u32) {
    let year = w.year;
    w.clubs[t].dead.retain(|x| !(x.player == id && x.year == year && x.why == DeadWhy::Termination));
}

/// Each morning in season: a club that signed its man back at no less
/// before he missed a check owes him no termination pay.
pub(crate) fn signed_back(w: &mut World) {
    let year = w.year;
    let all = w.dates.nfl_weeks.len();
    for t in 0..w.clubs.len() {
        let back: Vec<u32> = w.clubs[t]
            .owes
            .iter()
            .filter(|o| o.year == year)
            .filter_map(|o| {
                let term = o.term?;
                let i = w.people.binary_search_by_key(&o.player, |p| p.player.id).ok()?;
                let c = w.people[i].pro.as_ref().filter(|c| c.team == Some(t))?;
                let k = c.contract.as_ref().filter(|k| k.kind != Kind::PracticeSquad)?;
                let p = k.paid_in(year);
                (p.begun == o.checks && k.check_left(year, all) >= term.week - 1.0).then_some(o.player)
            })
            .collect();
        for id in back {
            w.clubs[t].owes.retain(|o| !(o.player == id && o.year == year && o.term.is_some()));
            relieved(w, t, id);
        }
    }
}

/// Whether he claims it: nearly always, but not a week's money that would
/// use up his one right.
fn takes(c: &ProCareer, year: i32, n: f32) -> bool {
    let last = year < 2020 || n > SMALL_CLAIM || !c.claims.is_empty();
    !last || n >= NOT_WORTH_IT
}

/// He claims club `t`'s termination pay: on his books and its cash.
pub(crate) fn claimed(w: &mut World, i: usize, t: usize, amount: f64, week: f64) {
    let year = w.year;
    let name = w.nfl[t].name;
    pay::book(w, i, t, amount);
    let p = &mut w.people[i];
    let age = p.row_age();
    if let Some(c) = p.pro.as_mut() {
        c.claims.push(Claim { year, club: t, amount, weeks: (amount / week.max(1.0)) as f32 });
    }
    p.note(format!("Collected {} of termination pay from the {name} at {age}.", dollars(amount)));
}

/// The day after the regular season: the men let go this year claim their
/// termination pay, or keep the right and their old club gets the room
/// back. Before the books close, so that room carries over.
pub(crate) fn claim_day(w: &mut World) {
    let year = w.year;
    for t in 0..w.clubs.len() {
        let mut due: Vec<Owed> = Vec::new();
        w.clubs[t].owes.retain(|o| {
            if o.term.is_some() {
                due.push(*o);
            }
            o.term.is_none()
        });
        for o in due.into_iter().filter(|o| o.year == year) {
            let week = o.term.map_or(0.0, |x| x.week);
            let Ok(i) = w.people.binary_search_by_key(&o.player, |p| p.player.id) else {
                pay::club_cash(w, t, o.amount);
                continue;
            };
            let n = (o.amount / week.max(1.0)) as f32;
            let yes = w.people[i].pro.as_ref().is_some_and(|c| takes(c, year, n));
            if yes {
                claimed(w, i, t, o.amount, week);
            } else {
                relieved(w, t, o.player);
            }
            if crate::world::front_office::club(w) == Some(t) {
                let (name, sum) = (w.people[i].name.clone(), dollars(o.amount));
                let text = if yes {
                    format!("{name} claimed his termination pay: {sum}, already on your cap.")
                } else {
                    format!("{name} didn't claim his termination pay: {sum} comes back to your cap.")
                };
                crate::world::front_office::note(w, text, Some(o.player));
            }
        }
    }
}

// --- What the clubs make of it ---------------------------------------------------------------

/// The money that weighs one point of rating when a club picks who to let
/// go for a roster place, as a share of the cap, and the most it weighs. A
/// veteran on the minimum let go in week 4 (about $1M left in 2026) costs
/// two thirds of a point, in week 15 next to nothing: it settles two men
/// alike, and only a big salary keeps a veteran who is plainly the worse
/// player (sizes proposed, not confirmed; the men at the end of a roster are
/// a point or two apart, and at a point and a half clubs let one such
/// veteran go in two seasons, against eight when he cost nothing and five
/// at this).
pub const POINT: f64 = 0.005;
pub const MOST_POINTS: f64 = 2.0;

/// What letting him go on day `d` throws away this season, in points of
/// rating: the salary owed to him for nothing.
pub(crate) fn costs(w: &World, i: usize, d: Date) -> f64 {
    let Some(k) = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()) else { return 0.0 };
    points(w, k.guaranteed_in(w.year, d) + termination(w, i, d))
}

pub(crate) fn points(w: &World, amount: f64) -> f64 {
    (amount / (POINT * money::price_cap(w.year))).clamp(0.0, MOST_POINTS)
}

/// A veteran who isn't a starter, at the cutdown: the most his unguaranteed
/// salary, owed whole from the first game, costs him against a younger man
/// who plays as well (proposed, not confirmed).
pub const LOCK_AT_CUT: f64 = 1.0;

pub(crate) fn lock_cost(w: &World, i: usize, d: Date) -> f64 {
    points(w, locks(w, i, d)) / MOST_POINTS * LOCK_AT_CUT
}

/// How much better a free agent with four seasons must be for a club to
/// sign him to the end of its roster between the final cuts and the first
/// game, when his whole season's salary would be owed, and not a week
/// later (proposed, not confirmed).
pub const WAIT: f64 = 2.0;

/// Whether clubs wait a week with free agent `i` for that.
pub(crate) fn waits(w: &World, i: usize, d: Date) -> bool {
    d >= w.dates.cutdown.date
        && weeks(w, d).0 == 0
        && w.year >= FROM
        && w.people[i].pro.as_ref().is_some_and(|c| c.credited >= market::VESTED_SEASONS && right_open(c, w.year))
}
