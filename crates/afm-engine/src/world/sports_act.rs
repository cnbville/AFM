//! The Protect College Sports Act (S. 4668): what it changes about
//! transfers and players' money.
//!
//! Congress passed it in December 2026 (the Senate's last vote was 71-27
//! on December 19); it waits for the president's signature. [`SIGNED`] is
//! the switch: with no date nothing in the game changes, and with one the
//! law works from that day in every world. How it works and what is still
//! open: `docs/design/college-sports-act.md`.
//!
//! - **Transfers** ([`sits`]): from the day it is signed an undergraduate
//!   moves once between four-year schools and plays at once; each later
//!   move into Division I sits a season. A graduate, a man from a junior
//!   college, one whose head coach left and one whose school dropped
//!   football never sit. Moves made before the law don't count.
//! - **Money** ([`settle`]): a school may pay up to $22.5M a year over the
//!   House cap, only to its own players who finished a season there (the
//!   retention fund). From January 1, 2028 the third party's deals
//!   (collectives, boosters, marketing partners) count toward the cap.
//!
//! The five-year window it writes into law is the NCAA's own rule since
//! 2026-27 (`eligibility::five_in_five`), so nothing changes there.
//!
//! A program's `Collective::budget` holds all its money for players, the
//! retention fund included (`Collective::retention`, always a part of the
//! school's own pot, `Collective::school`). The fund frees the rest of the
//! money: a school pays the players it has from the fund first. So what
//! holds is the limit on newcomers ([`newcomer_budget`], `Budget::for_new`
//! at your desk): recruits and transfers never take more than the money
//! outside the fund.

use crate::calendar::{ChangeState, Date};

use super::data::Division;
use super::program::{Collective, Program};
use super::{Person, World, ncaa};

/// The day the president signed it. None: not signed yet (as of December
/// 22, 2026), so nothing here is in force.
pub const SIGNED: Option<Date> = None;

/// The retention fund's limit a school, over the House cap, for its first
/// year. It is read to grow with the cap (proposed, not confirmed: the
/// reports give no growth of its own).
const FUND_LIMIT: f64 = 22.5e6;

/// The share of what its athletic department earns that a school puts in
/// the fund, up to the limit: about $10M at a department that earns $100M,
/// all of it from $225M (proposed, not confirmed). The richest dozen or so
/// departments earn that, and more than a dozen schools already spend past
/// $50M on football.
const FUND_SHARE: f64 = 0.10;

/// How much of his lean toward leaving a man keeps when his next school
/// would have him sit a season (proposed, not confirmed). His pull to a
/// better offer has its own size (`elsewhere::SITS`).
const SIT_STAY: f64 = 0.4;
/// The same when the season he sits is the last on his clock.
const SIT_LAST: f64 = 0.1;

/// What a school bids for a man who sits his first season there, against
/// one who plays at once (proposed, not confirmed).
const SIT_BID: f64 = 0.35;

/// The day the law was signed in this world: the game's own date, or a
/// test's (`World::act_signed`).
fn signed(w: &World) -> Option<Date> {
    w.act_signed.or(SIGNED)
}

/// Whether the law is in force today.
pub fn in_force(w: &World) -> bool {
    signed(w).is_some_and(|d| w.today >= d)
}

/// The day third-party deals start to count toward the cap.
fn counts_from() -> Date {
    Date::ymd(2028, 1, 1)
}

// --- Transfers -----------------------------------------------------------------------------

/// Whether his head coach left in this cycle: the one coach whose exit
/// frees a player to move again (a coordinator's doesn't).
fn head_coach_left(w: &World, c: usize) -> bool {
    w.programs[c].hc_changed == super::staff::cycle_year(w)
}

/// Whether the law itself lets him move without touching his one free
/// transfer: a graduate, a man from a junior college, a head coach who
/// left, a dropped sport. The fourth, a man harassed or assaulted at his
/// school, isn't in the game.
fn exempt(w: &World, p: &Person) -> bool {
    let Some(c) = p.college else { return true };
    p.cal.graduated
        || w.programs[c].division == Division::JUCO
        || head_coach_left(w, c)
        || !w.programs[c].plays(super::staff::cycle_year(w) + 1)
}

/// Whether the law has him sit his first season at a school of `to`: a
/// later undergraduate move into Division I, with none of its exceptions.
/// Never while the law isn't in force.
pub fn sits(w: &World, p: &Person, to: Division) -> bool {
    in_force(w) && p.roads.act_transfers > 0 && matches!(to, Division::FBS | Division::FCS) && !exempt(w, p)
}

/// He moves to a school of `to` today (read before he moves): his one free
/// transfer is used, unless one of the law's exceptions carried him
/// (proposed, not confirmed: no report says an exception uses it up).
pub(crate) fn moved(w: &mut World, i: usize, to: Division) {
    if in_force(w) && to != Division::JUCO && !exempt(w, &w.people[i]) {
        let n = &mut w.people[i].roads.act_transfers;
        *n = n.saturating_add(1);
    }
}

/// The share of his lean a man keeps on the portal's day when he would sit
/// a season at his own level: None for anyone who wouldn't.
pub(crate) fn sit_hold(w: &World, p: &Person, label: i32) -> Option<f64> {
    let div = w.programs[p.college?].division;
    sits(w, p, div).then(|| if super::eligibility::seasons_after(p, div, label + 1) == 0 { SIT_LAST } else { SIT_STAY })
}

/// What a bid for `p` at program `j` is worth against one for a man who
/// plays at once.
pub(crate) fn bid_share(w: &World, j: usize, p: &Person) -> f64 {
    if sits(w, p, w.programs[j].division) { SIT_BID } else { 1.0 }
}

// --- Money ---------------------------------------------------------------------------------

/// The most football can pay from the retention fund in money year `year`:
/// its share of the school's limit, as of the cap (`ncaa::FOOTBALL_SHARE`).
fn football_limit(rules: &ChangeState, year: i32) -> f64 {
    let growth = match (ncaa::revenue_cap(rules, year), ncaa::revenue_cap(rules, 2026)) {
        (Some(now), Some(first)) => (now / first).max(1.0),
        _ => 1.0,
    };
    ncaa::FOOTBALL_SHARE * FUND_LIMIT * growth
}

/// Football's part of the fund at a school whose department earns `earned`
/// a year, from its own money.
fn own_fund(rules: &ChangeState, year: i32, earned: f64) -> f64 {
    (ncaa::FOOTBALL_SHARE * FUND_SHARE * earned.max(0.0)).min(football_limit(rules, year))
}

/// Puts the law on a program's money for `year`: `own`, the school's own
/// money for the retention fund, and with `counts` the third party's deals
/// under the cap. Money over the cap goes to the fund while it has room
/// (the donors give it to the school instead) and is gone past that. A
/// second pass on the same money changes nothing.
fn put_on(c: &mut Collective, rules: &ChangeState, year: i32, own: f64, counts: bool) {
    let share = (c.school - c.retention).max(0.0);
    let third = (c.budget - c.school).max(0.0);
    let mut fund = c.retention.max(own);
    let mut open = share + third;
    if counts {
        let cap = ncaa::FOOTBALL_SHARE * ncaa::revenue_cap(rules, year).unwrap_or(f64::INFINITY);
        let over = (open - cap).max(0.0);
        open -= over;
        fund = (fund + over).min(football_limit(rules, year).max(fund));
    }
    let part = if share + third > 0.0 { share / (share + third) } else { 1.0 };
    c.retention = fund;
    c.school = fund + open * part;
    c.budget = fund + open;
}

/// Whether the law's money rules reach a program: one that shares the
/// whole House cap already. The rest share a small part of it, so neither
/// the fund nor the count changes what they can pay.
fn reaches(prog: &Program, year: i32) -> bool {
    prog.division == Division::FBS && prog.power_four() && ncaa::shares_revenue(prog, year)
}

/// Every program's money for `year` under the law: called when the money
/// is set each February, on the day the law is signed, on the day
/// third-party deals start to count, and on a file saved before.
pub(crate) fn settle(w: &mut World, year: i32) {
    if !in_force(w) {
        return;
    }
    let counts = year >= counts_from().year();
    for j in 0..w.programs.len() {
        if reaches(&w.programs[j], year) {
            let own = own_fund(&w.changes, year, super::staff::program_earned(w, j));
            put_on(&mut w.programs[j].collective, &w.changes, year, own, counts);
        }
    }
}

/// The day's step: the law takes hold on the money the day it is signed
/// and the day third-party deals start to count.
pub(crate) fn day(w: &mut World) {
    if signed(w) == Some(w.today) || (w.today == counts_from() && in_force(w)) {
        settle(w, w.today.year());
    }
}

/// A file saved before the game knew the signing date, or before this
/// lane: its money under the law.
pub fn after_load(w: &mut World) {
    if in_force(w) && w.programs.iter().all(|p| p.collective.retention <= 0.0) {
        settle(w, w.today.year());
    }
}

/// New third-party money came in during the year (a donor's gift): under
/// the cap once those deals count.
pub(crate) fn gift(w: &mut World, j: usize) {
    let year = w.today.year();
    if in_force(w) && year >= counts_from().year() && reaches(&w.programs[j], year) {
        put_on(&mut w.programs[j].collective, &w.changes, year, 0.0, true);
    }
}

/// The budget program `j` bids for recruits and transfers on. The fund
/// frees the rest of a school's money, so it is the whole budget until
/// newcomers at its level take more of a year's money (what they took last
/// July, `NilBook::new_share`) than the law leaves for them.
pub(crate) fn newcomer_budget(w: &World, j: usize) -> f64 {
    let c = &w.programs[j].collective;
    if c.retention <= 0.0 || c.budget <= 0.0 {
        return c.budget;
    }
    let take = w.nil_book.new_share[super::nil_bid::level(&w.programs[j])] * c.budget;
    if take <= 0.0 {
        return c.budget;
    }
    c.budget * ((c.budget - c.retention) / take).min(1.0)
}

/// What the athletic department pays into the fund for every sport in
/// money year `year`, for its books.
pub(crate) fn department_fund(w: &World, prog: &Program, year: i32, earned: f64) -> f64 {
    let on = signed(w).is_some_and(|d| d <= Date::ymd(year, 7, 1));
    if on && reaches(prog, year) { own_fund(&w.changes, year, earned) / ncaa::FOOTBALL_SHARE } else { 0.0 }
}
