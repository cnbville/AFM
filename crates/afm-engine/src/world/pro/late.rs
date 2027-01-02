//! What a club can still do for a free agent once its money and its places
//! are spoken for, as real clubs do from the first day of free agency to the
//! first game: the
//! draft class's money kept apart in the spring (`class_money`), room for a
//! man who would start here from the season's reserve and a restructure
//! (`reach`, `make_room`), and a place for him by letting the last man at
//! his spot go (`gives_way`). `market::make_offer` and `market::market_day`
//! ask it, so every bid, talk and read of who would bid goes by the same
//! room. Sizes are proposed, not confirmed, unless a comment names the real
//! number.

use super::market::{self, Offer, Pending};
use super::{Status, grade, money, pay, release, squad};
use crate::calendar::Date;
use crate::same::Same;
use crate::world::front_office as fo;
use crate::world::{Stage, World};

/// How much better than the man who makes way a free agent must be on the
/// club's own read: a club doesn't turn its roster over for a point.
pub const CLEARLY: f64 = 3.0;

/// How many agreements past its last free place a club carries at once.
const PAST_FULL: usize = 3;

/// The money a club keeps for its draft class until the draft is made: what
/// the picks it holds will cost this year over the minimum deals they push
/// out of the 51 that count, each at its place in last season's order (the
/// middle of the round before there is one). Real: about 1% to 5% of the
/// cap a club, 3% on average.
pub(crate) fn class_money(w: &World, t: usize, year: i32) -> f64 {
    if year != w.year || w.today > w.dates.draft[2].date || !money::cap_books(year) {
        return 0.0;
    }
    let teams = super::super::franchise::active_teams_in(w, year);
    let n = teams.len().max(1) as u32;
    let order = super::super::nfl_year::draft_order(w).unwrap_or_default();
    let least = money::minimum(year, 0);
    let rounds = super::super::franchise::draft_rounds(year);
    let mut sum = 0.0;
    for round in 1..=rounds {
        for &orig in &teams {
            if w.market.picks.owner_of(year, round, orig) != t {
                continue;
            }
            let slot = order.iter().position(|&x| x == orig).map_or(n / 2, |k| k as u32) + 1;
            let terms = money::rookie_terms(year, (round - 1) * n + slot, round);
            let hit = money::build(t, money::Kind::Rookie, year, &terms).cap_hit(year);
            sum += (hit - least).max(0.0);
        }
    }
    sum
}

/// What a club with money left over pays over its own price in this league
/// year (`year`): nothing until its free room (past the season's reserve and the
/// draft class) is `SPARE` of the cap, up to `OVERPAY` when it is twice
/// `SPARE` more. Real clubs with the most room pay the most over the
/// market: they must spend 90% of their caps in cash over the period, and
/// room they don't use wins nothing.
pub(crate) fn flush(w: &World, t: usize, year: i32) -> f64 {
    if year != w.year || !money::capped(year) {
        return 1.0;
    }
    let cap = money::price_cap(year);
    let free = super::space(w, t, year) / cap;
    if free <= SPARE {
        return 1.0;
    }
    let free = free - class_money(w, t, year) / cap;
    1.0 + OVERPAY * ((free - SPARE) / (2.0 * SPARE)).clamp(0.0, 1.0)
}

/// The free share of the cap past which a club pays over its price
/// (`flush`), and the most it pays over it. Real: New England, with far
/// the most room in 2025, went past Carolina's limit for Milton Williams
/// ($26M a year, the third-highest tackle, on half his old club's snaps).
/// The sizes are proposed, not confirmed.
pub const SPARE: f64 = 0.10;
pub const OVERPAY: f64 = 0.30;

/// Whether the clubs are past the draft and before the first game.
fn summer(w: &World) -> bool {
    w.today > w.dates.draft[2].date && w.today < w.dates.nfl_kickoff
}

/// Whether club `t` finds room in league year `year` for a man who would
/// start: an AI club from the day talks open to the first game. Real clubs
/// restructure in the days around the league year to pay the men they sign
/// then. Before, only a summer signing could count on one, so good starters
/// waited for May. At your club a restructure or a cut is yours to make,
/// whoever runs its free agency.
pub(crate) fn stretches(w: &World, t: usize, year: i32) -> bool {
    let y = &w.dates;
    let opens = y.tampering_open.map_or(y.league_year.date, |m| m.date);
    year == w.year && w.today >= opens && w.today < y.nfl_kickoff && fo::club(w) != Some(t)
}

/// What the season will cost a club beyond the 51 deals that count until
/// the first game, whatever happens: the last two of the 53 and the
/// practice squad. The rest of its season reserve (`pro::season_reserve`)
/// is for injuries, and a club spends it on a starter.
pub(crate) fn must_pay(w: &World, t: usize) -> f64 {
    let year = w.year;
    if !money::cap_books(year) {
        return 0.0;
    }
    let two = w.rules.nfl_roster.saturating_sub(super::TOP_51 as u32) as f64 * money::minimum(year, 0);
    two + squad::squad_size(w, t) as f64 * pay::squad_season(w, t)
}

/// The room club `t` can find for a man who would start for it: what is
/// left under the cap itself after its draft class and what the season must
/// cost, and what it could turn into bonuses without filling next year's
/// books (`market::borrowable`, the spring's own test), where his own deal
/// takes `next`.
pub(crate) fn reach(w: &World, t: usize, next: f64) -> f64 {
    unspoken(w, t) + market::borrowable(w, t, w.year, next, &[])
}

/// Club `t`'s room under the cap less what it owes its draft class and its
/// season whatever happens.
fn unspoken(w: &World, t: usize) -> f64 {
    super::free_room(w, t, w.year) - class_money(w, t, w.year) - must_pay(w, t)
}

/// Restructures what a signing with a first-year hit of `hit` needs past
/// the club's room (`reach` counted it when the offer was made).
pub(crate) fn make_room(w: &mut World, t: usize, d: Date, hit: f64) {
    if !money::cap_books(w.year)
        || fo::cap_lifted(w, t)
        || super::space(w, t, w.year) - class_money(w, t, w.year) >= hit
    {
        return;
    }
    let short = hit - unspoken(w, t);
    if short > 0.0 {
        market::restructure_for(w, t, d, short);
    }
}

/// The men on a club's active roster and those on their way to it.
pub(crate) fn held(w: &World, t: usize) -> usize {
    super::count(w, t, Status::Roster)
}

/// The man who makes way at club `t` for free agent `i` when it has no
/// place: the last at his position by the scores the final cuts go by
/// (`keep`, `pro::cut_scores_at`), when the free agent is clearly better on
/// the club's own read (`CLEARLY`) and the release costs the club no room.
/// None when nobody there does.
pub(crate) fn gives_way(w: &World, t: usize, i: usize, keep: &[(usize, f64)]) -> Option<usize> {
    let pos = w.people[i].player.position;
    let split = super::after_june1(w, w.today);
    let his = grade(w, t, i);
    keep.iter()
        .filter(|x| {
            let p = &w.people[x.0];
            p.player.position == pos
                && w.clubs[t].office.owner.pet != Some(x.0)
                && p.pro.as_ref().is_some_and(|c| {
                    c.team == Some(t)
                        && c.status == Status::Roster
                        && c.out_weeks == 0
                        && release::if_cut(w, x.0, w.today, split).is_none_or(|x| x.saves >= 0.0)
                })
        })
        .min_by(|a, b| a.1.same_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|x| x.0)
        .filter(|&j| his >= grade(w, t, j) + CLEARLY)
}

/// The scores each AI club with no free place would cut by today, for the
/// day's market (`gives_way`); empty for every other club, and before the
/// draft, when a full club waits for its class.
pub(crate) fn full_clubs(w: &World, limit: usize) -> Vec<Vec<(usize, f64)>> {
    let mut out = vec![Vec::new(); w.clubs.len()];
    if !summer(w) {
        return out;
    }
    let mut coming = vec![0usize; w.clubs.len()];
    for p in &w.market.pending {
        coming[p.offer.team] += 1;
    }
    let full = |t: usize| {
        super::super::franchise::active_in(w, t, w.year) && stretches(w, t, w.year) && held(w, t) + coming[t] >= limit
    };
    if !(0..w.clubs.len()).any(full) {
        return out;
    }
    let marks = crate::world::folk::roster_call::LevelMarks::nfl(w);
    for t in (0..w.clubs.len()).filter(|&t| full(t)) {
        out[t] = super::cut_scores_at(w, t, Some(&marks));
    }
    out
}

/// Whether club `t` can take one more man today with `coming` on their way:
/// a free place, or a man who makes way for him.
pub(crate) fn place_for(w: &World, t: usize, i: usize, coming: usize, limit: usize, keep: &[(usize, f64)]) -> bool {
    let men = held(w, t) + coming;
    men < limit || (men < limit + PAST_FULL && gives_way(w, t, i, keep).is_some())
}

/// Signs a deal agreed on the open market. An AI club makes the room it
/// counted on and opens a place if it has none (`stretches`).
pub(crate) fn close(w: &mut World, i: usize, o: &Offer, d: Date, why: &str) {
    let t = o.team;
    if stretches(w, t, w.year) {
        let hit = market::first_hit(w, i, o, w.year);
        let hit = hit - market::pushed_off(w, t, i, hit, w.year);
        make_room(w, t, d, hit);
        if held(w, t) >= super::roster_limit(w, d) {
            let keep = super::cut_scores(w, t);
            if let Some(j) = gives_way(w, t, i, &keep).or_else(|| last_man(w, t, &keep)) {
                super::cut_by_club(w, j, d, "cut to make room for a free agent");
            }
        }
    }
    // Camp opens the new season's row on his page (`Person::row_age`), and
    // a deal signed after it stands on that row beside next spring's: the
    // note says when it was signed, so the two don't read as one summer.
    let late = if d > w.dates.nfl_kickoff {
        format!("during the season, {why}")
    } else if d >= w.dates.veterans_report {
        format!("in camp, {why}")
    } else {
        why.to_string()
    };
    market::sign_offer(w, i, o, d, money::Kind::Veteran, &late);
    w.market.year_mut(w.year).signed_new += 1;
}

/// The last man on the club's active roster by its own cut scores.
fn last_man(w: &World, t: usize, keep: &[(usize, f64)]) -> Option<usize> {
    keep.iter()
        .rev()
        .map(|x| x.0)
        .find(|&j| w.people[j].pro.as_ref().is_some_and(|c| c.team == Some(t) && c.status == Status::Roster))
}

/// Signs the agreements whose week has run out (verbal ones once the league
/// year is open). Run each market day, and each Tuesday in season so no man
/// is left holding an offer after the market has closed.
pub(crate) fn settle_due(w: &mut World, d: Date) {
    let open = d >= w.dates.league_year.date;
    let due = |p: &Pending| if p.verbal { open } else { p.until <= d };
    let list: Vec<Pending> = w.market.pending.iter().copied().filter(due).collect();
    w.market.pending.retain(|p| !due(p));
    for p in list {
        if w.people[p.person].pro.as_ref().is_some_and(|c| c.status == Status::FreeAgent && !c.on_waivers) {
            let why = if p.verbal { "agreed in the tampering window" } else { "after a week to weigh it" };
            close(w, p.person, &p.offer, d, why);
        }
    }
}

/// The unsigned man at a position a club fills a hole with today, and what
/// he costs a year: the best by the league's read whose price the club can
/// and would pay. A man who still asks more than the minimum isn't had for
/// it (`pro::ask`); when everyone left does, the one who asks least takes
/// it. None when the street has nobody.
pub(crate) fn off_the_street(w: &World, t: usize, pos: crate::positions::Position, d: Date) -> Option<(usize, f64)> {
    use rayon::prelude::*;
    let year = w.year;
    let left = pay::share_left(w, d);
    let mut men: Vec<(usize, f64, f64, f64)> = (0..w.people.len())
        .into_par_iter()
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Pro
                && p.player.position == pos
                && p.pro.as_ref().is_some_and(|c| c.status == Status::FreeAgent && !c.on_waivers)
                && !w.market.pending.iter().any(|x| x.person == i)
        })
        .map(|i| {
            let credited = w.people[i].pro.as_ref().map_or(0, |c| c.credited);
            // Before the first game a club waits a week with a veteran
            // unless he is clearly better (`release::waits`).
            let wait = if release::waits(w, i, w.today) { release::WAIT } else { 0.0 };
            (i, super::kicks::seen(w, i) - wait, super::ask(w, i, year, d).0, money::minimum(year, credited))
        })
        .collect();
    // The best first, the later one on a tie.
    men.sort_by(|a, b| b.1.same_cmp(&a.1).then(b.0.cmp(&a.0)));
    let room = super::free_room(w, t, year);
    let pays =
        |x: &&(usize, f64, f64, f64)| x.2 <= x.3 * 1.05 || (room >= x.2 * left && market::worth(w, t, x.0).1 >= x.2);
    if let Some(x) = men.iter().find(pays) {
        return Some((x.0, if x.2 <= x.3 * 1.05 { x.3 } else { x.2 }));
    }
    men.iter().min_by(|a, b| (a.2 / a.3).same_cmp(&(b.2 / b.3)).then(a.0.cmp(&b.0))).map(|x| (x.0, x.3))
}
