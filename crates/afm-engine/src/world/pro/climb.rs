//! Draft-night trades: a club moving up for a man (gap read 12-22, gap 4;
//! topic 11). Real clubs trade picks on the classic chart whatever their own
//! read of what a pick returns: over 430 pick-for-pick trades on draft days
//! 2010-2025 the buyer paid 1.00 of the classic chart's gap at the median in
//! rounds one and two and 0.79 to 0.97 in rounds three to five, at the top
//! of the draft as in the middle (nflverse `trades.csv`,
//! `draft_trade_check`). So the chart is the market's price, and what
//! differs between clubs is who wants to pay it:
//!
//! - The buyer pays up to what the man he wants is worth to him over the
//!   man he'd get by waiting, on his own board and his own chart, times the
//!   chance the man is gone by then.
//! - The seller asks the market's price, and more when the man he'd give up
//!   is worth more to him than that. A GM on the surplus chart finds the
//!   market's price generous for what he gives up, so he sells more and
//!   buys less.
//! - Clubs bid against each other: the price rises toward what the second
//!   club would pay, which is how a quarterback costs more than the chart.
//! - The price is paid in as many picks as it takes: this draft's, next
//!   year's and, for a move into round one, the one after's (`horizon`),
//!   each priced to the seller a round later for every draft further out
//!   (`trades::rounds_a_draft`).
//!
//! Before, one extra pick was all a deal could hold, a GM on the surplus
//! chart sold on it (where pick 1 is worth 1.6 times pick 11, so pick 43
//! moved a club from 11 to 1), next year's pick counted 0.85 of this year's
//! (real 0.40), and the first club to want it got it without a rival's bid.
//! The sizes below are proposed, not confirmed.

use super::trades::{self, chart, chart_at};
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::recruiting::{DraftRun, draft_value};
use crate::world::season::key_uniform;

/// How far down the board a club calls from: a round. In real trades the
/// move is 6 places at the median in round one and 11 to 13 in rounds
/// three to six, with one in ten past 17 and past 29.
const REACH: usize = 32;
/// The most picks a club adds to its own: the biggest real moves (15 to 1 in
/// 2016, 6 to 2 in 2012) took three to five.
const MOST: usize = 5;
/// The least of the price a single added pick may be, and how near the price
/// the picks have to come.
const SMALL: f64 = 0.12;
const CLOSE: f64 = 0.95;
/// What each added pick costs on top, as a share of the price: nobody ties
/// a move up with four sixth-rounders where one third will do.
const BOTHER: f64 = 0.08;
/// What a deal has to be worth over its price before a GM picks up the
/// phone or says yes: trading takes a clear gain, not an even one.
const EDGE: f64 = 0.15;
/// The share of the gap between the price asked and the second club's top
/// that the seller gets.
const BIDDING: f64 = 0.5;
/// The chance a club is on the phone about a pick, by round, times its GM's
/// own appetite for deals (`bargain::style`, 0.15 to 0.85); past 1 every GM
/// but the ones who hate a deal looks at each pick. By the last two rounds
/// clubs mostly sit and wait for the undrafted rush.
const CALLS: [f64; 7] = [2.5, 5.0, 2.5, 0.8, 0.7, 0.25, 0.25];
/// How many places down the chance to call is halved, in round one and
/// after it: the farther down, the more a man has to be worth of their
/// picks.
const FAR: [f64; 2] = [9.0, 14.0];
/// How much of his own chart a GM who prices picks by what they return puts
/// into a deal: the rest is the classic chart, what the pick would fetch.
const OWN_CHART: f64 = 0.35;
/// How far a GM goes by his own board over the market's price, before what
/// his trust in his own grades adds (`OVERTRUST`).
const CONVICTION: f64 = 0.6;
const OVERTRUST: f64 = 0.4;
/// The prices tried, as shares of the chart's gap.
const ASKS: [f64; 12] = [1.0, 1.1, 1.2, 1.35, 1.5, 1.7, 1.9, 2.2, 2.5, 3.0, 3.5, 4.0];

/// A pick moved: the buyer takes the seller's slot and gives his own, plus
/// slots of his in this draft and picks (year, round) in later ones.
#[derive(Clone, Debug, Default)]
pub struct Swap {
    pub buyer: usize,
    pub seller: usize,
    pub their_slot: usize,
    pub slots: Vec<usize>,
    pub futures: Vec<(i32, u32)>,
}

impl Swap {
    /// What the buyer gives, in words: "pick 9, pick 61 and a 2027 round 1
    /// pick".
    pub fn words(&self) -> String {
        let mut all = vec![format!("pick {}", self.their_slot + 1)];
        all.extend(self.slots.iter().map(|s| format!("pick {}", s + 1)));
        all.extend(self.futures.iter().map(|(y, r)| format!("a {y} round {r} pick")));
        let last = all.pop().unwrap_or_default();
        if all.is_empty() { last } else { format!("{} and {last}", all.join(", ")) }
    }
}

/// A club's call for a pick.
#[derive(Clone, Debug)]
pub(crate) struct Bid {
    pub club: usize,
    pub their_slot: usize,
    /// The man it wants, by his place in the people list.
    pub after: usize,
    /// The most it would pay, as a share of the chart's gap.
    pub top: f64,
    /// What the move is worth to it, on its own chart.
    gain: f64,
}

/// A pick on the table: what the market and each side make of it.
pub(crate) struct Asset {
    pub slot: Option<usize>,
    pub future: (i32, u32),
    /// To the seller at the market's price (the classic chart).
    pub price: f64,
    /// To each side on its own chart.
    pub cost: f64,
    pub worth: f64,
}

/// What a pick is worth to a club on draft night: the classic chart, which
/// is what it would fetch from the others, and for a GM who prices picks by
/// what they return, some of his own flatter chart (`OWN_CHART`).
#[derive(Clone, Copy)]
struct Lens(f64);

impl Lens {
    fn of(w: &World, t: usize) -> Lens {
        Lens(if w.clubs[t].office.gm.classic_chart { 0.0 } else { OWN_CHART })
    }
    fn at(self, pick: f64) -> f64 {
        (1.0 - self.0) * chart(true, pick) + self.0 * trades::flat(pick)
    }
    /// A later draft's pick, by how long the club can wait.
    fn later(self, w: &World, t: usize, year: i32, round: u32, now: i32) -> f64 {
        self.at(later_slot(w, t, year, round, now))
    }
}

/// How a club sees the class at a pick: every man's value on its board, the
/// ones already taken too, best first, and the men left.
struct View {
    chart: Lens,
    class: Vec<f64>,
    /// The men left it would take: value, place in the public order of the
    /// men left, person; its best first.
    left: Vec<(f64, usize, usize)>,
}

impl View {
    /// `gone` men at the top of the public order are taken before the pick
    /// comes up.
    fn new(w: &World, run: &DraftRun, t: usize, pick: u32, gone: usize) -> View {
        let mut left: Vec<(f64, usize, usize)> = run
            .pool
            .iter()
            .take(300)
            .skip(gone)
            .enumerate()
            .filter_map(|(k, x)| draft_value(w, run, t, x.0, pick).map(|v| (v.0, k, x.0)))
            .collect();
        left.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        let taken = run.picked.iter().map(|x| x.0).chain(run.pool.iter().take(gone).map(|x| x.0));
        let mut class: Vec<f64> = left.iter().map(|x| x.0).collect();
        class.extend(taken.filter_map(|i| draft_value(w, run, t, i, pick).map(|v| v.0)));
        class.sort_by(|a, b| b.same_cmp(a));
        View { chart: Lens::of(w, t), class, left }
    }

    /// What a man of this value is worth in this club's chart points: the
    /// slot he'd go at if every club had its board. Its best man is worth
    /// more than pick 1 by how far he stands above the next, which is what
    /// a club without a quarterback pays for one.
    fn points(&self, v: f64) -> f64 {
        let ahead = self.class.partition_point(|&x| x > v);
        let mut p = self.chart.at(ahead as f64 + 1.0);
        if ahead == 0
            && let (Some(&next), Some(&far)) = (self.class.get(1), self.class.get(7))
        {
            let slope = (self.chart.at(2.0) - self.chart.at(8.0)) / (next - far).max(1.0);
            p += slope * (v - next).max(0.0);
        }
        p
    }

    /// What it expects to get after `n` more picks, without `not`: each man
    /// is still there or not by where the public has him.
    fn waiting(&self, n: usize, not: Option<usize>) -> f64 {
        let mut none = 1.0;
        let mut sum = 0.0;
        for &(v, k, i) in &self.left {
            if Some(i) == not {
                continue;
            }
            let g = gone_by(k, n);
            sum += none * (1.0 - g) * self.points(v);
            none *= g;
            if none < 0.01 {
                break;
            }
        }
        sum
    }
}

/// The chance the man at place `k` of the public order of the men left is
/// taken in the next `n` picks: even for the last of the first `n`.
pub(crate) fn gone_by(k: usize, n: usize) -> f64 {
    let n = n as f64 + 0.5;
    n / (n + k as f64 + 0.5)
}

fn teams(w: &World, year: i32) -> f64 {
    crate::world::franchise::active_teams_in(w, year).len().max(1) as f64
}

/// The slot tonight a later draft's pick is worth to a club: mid-round, a
/// round later for each draft past this one by how long the club can wait.
pub(crate) fn later_slot(w: &World, t: usize, year: i32, round: u32, now: i32) -> f64 {
    let ahead = (year - now).max(0) as f64 * trades::rounds_a_draft(&w.clubs[t].office);
    (round as f64 - 0.5 + ahead) * teams(w, now)
}

/// A later draft's pick on draft night on a club's GM's chart, for its war
/// room.
pub fn future_points(w: &World, t: usize, year: i32, round: u32, now: i32) -> f64 {
    chart(w.clubs[t].office.gm.classic_chart, later_slot(w, t, year, round, now))
}

/// The market's price of a move from slot `k` up to `slot`: the classic
/// chart's gap.
pub(crate) fn gap(slot: usize, k: usize) -> f64 {
    chart_at(&trades::CLASSIC, slot as f64 + 1.0) - chart_at(&trades::CLASSIC, k as f64 + 1.0)
}

/// How many drafts ahead clubs deal for a move up to a pick of this round:
/// two in round one, one after it. The market never pays for a later pick
/// with one two drafts away: of the 610 pick-for-pick trades of April and
/// May 2002-2025 (nflverse `trades.csv`), 3 of the 127 for a first held one
/// and 1 of the 483 for a later pick, a fifth thrown in for a fifth. On the
/// chart alone a first two drafts out is a third today, so a club whose
/// nearer picks didn't fit gave one to move from 96 to 77.
fn horizon(round: u32) -> i32 {
    if round <= 1 { 2 } else { 1 }
}

/// Every pick the buyer could add for `slot`: his slots after `k`, the one he
/// swaps, and his own picks in the coming drafts (`horizon`) that he hasn't
/// promised earlier tonight.
pub(crate) fn assets(w: &World, run: &DraftRun, buyer: usize, seller: usize, slot: usize, k: usize) -> Vec<Asset> {
    let (b, s) = (Lens::of(w, buyer), Lens::of(w, seller));
    let mut out: Vec<Asset> = (k + 1..run.board.len())
        .filter(|&q| run.board[q].0 == buyer)
        .map(|q| {
            let p = q as f64 + 1.0;
            Asset { slot: Some(q), future: (run.year, 0), price: chart(true, p), cost: b.at(p), worth: s.at(p) }
        })
        .collect();
    for year in run.year + 1..=run.year + horizon(run.board[slot].1) {
        for round in 1..=crate::world::franchise::draft_rounds(year) {
            if w.market.picks.owner_of(year, round, buyer) != buyer || run.promised(buyer, year, round) {
                continue;
            }
            out.push(Asset {
                slot: None,
                future: (year, round),
                price: Lens(0.0).later(w, seller, year, round, run.year),
                cost: b.later(w, buyer, year, round, run.year),
                worth: s.later(w, seller, year, round, run.year),
            });
        }
    }
    out
}

/// The picks a deal at `price` takes: the seller asks for ones it can use
/// soonest, so this draft's if they cover it, then next year's with them,
/// and the year after's only when those can't (a move into round one,
/// `horizon`); among those, the ones
/// that cost the buyer least, each extra pick a little more bother. None if
/// he can't cover it.
pub(crate) fn package(assets: &[Asset], price: f64) -> Option<Vec<usize>> {
    // Small change can't be the point of a deal.
    let mut fit: Vec<usize> =
        (0..assets.len()).filter(|&k| assets[k].price >= SMALL * price && assets[k].price <= 1.5 * price).collect();
    fit.sort_by(|&a, &b| assets[b].price.same_cmp(&assets[a].price).then(a.cmp(&b)));
    let now = assets.iter().map(|a| a.future.0).min()?;
    (now..=now + 2).find_map(|year| {
        let near: Vec<(usize, f64, f64)> = fit
            .iter()
            .filter(|&&k| assets[k].future.0 <= year)
            .map(|&k| (k, assets[k].price, assets[k].cost + BOTHER * price))
            .collect();
        let mut best = None;
        cheapest(&near, CLOSE * price, 0.0, &mut Vec::new(), &mut best);
        best.map(|b: (f64, Vec<usize>)| b.1)
    })
}

/// Walks the sets of picks (each with its price and cost, dearest first)
/// that add up to `left` for the one that costs least.
fn cheapest(
    picks: &[(usize, f64, f64)],
    left: f64,
    cost: f64,
    held: &mut Vec<usize>,
    best: &mut Option<(f64, Vec<usize>)>,
) {
    if best.as_ref().is_some_and(|b| cost >= b.0) {
        return;
    }
    if left <= 0.0 {
        *best = Some((cost, held.clone()));
        return;
    }
    let room = (MOST - held.len()) as f64;
    for (j, &(k, price, his)) in picks.iter().enumerate() {
        // As many as he may still add, none dearer than this one, have to
        // reach.
        if price * room < left {
            break;
        }
        held.push(k);
        cheapest(&picks[j + 1..], left - price, cost + his, held, best);
        held.pop();
    }
}

/// How much a GM goes by his own board over the market's price: 0.6 to 1 by
/// how far he trusts his own grades.
fn conviction(w: &World, t: usize) -> f64 {
    CONVICTION + OVERTRUST * clamp(w.clubs[t].office.gm.overconfidence, 0.0, 1.0)
}

/// What a move between two slots is worth to a club: the chart's gap, moved
/// toward what its own board says by its GM's conviction.
fn believed(w: &World, t: usize, slot: usize, k: usize, board: f64) -> f64 {
    let c = Lens::of(w, t);
    let m = c.at(slot as f64 + 1.0) - c.at(k as f64 + 1.0);
    m + conviction(w, t) * (board - m)
}

/// The clubs calling about `slot`, each with the most it would pay, the
/// highest first. `skip` is your club, which calls for itself.
pub(crate) fn bids(w: &World, run: &DraftRun, slot: usize, skip: Option<usize>) -> Vec<Bid> {
    let seller = run.board[slot].0;
    let seed = w.options.seed as u64 ^ (run.year as u64) << 20 ^ 0xD7AD;
    let round = run.board[slot].1.clamp(1, 7) as usize;
    let on = CALLS[round - 1];
    let far = FAR[usize::from(round > 1)];
    let gone = (slot + 1).saturating_sub(run.next as usize);
    let mut seen = vec![seller];
    let mut out = Vec::new();
    for k in slot + 1..(slot + 1 + REACH).min(run.board.len()) {
        let c = run.board[k].0;
        if seen.contains(&c) || c >= w.clubs.len() || skip == Some(c) {
            continue;
        }
        seen.push(c);
        if key_uniform(seed ^ (c as u64) << 40, slot as u64) >= on * super::bargain::style(w, c).deals {
            continue;
        }
        if key_uniform(seed ^ 0xFA2 ^ (c as u64) << 40, slot as u64)
            >= 1.0 / (1.0 + ((k - slot) as f64 / far).same_powi(2))
        {
            continue;
        }
        let v = View::new(w, run, c, slot as u32 + 1, gone);
        let Some(&(best, at, who)) = v.left.first() else { continue };
        let n = k - slot;
        let gain = believed(w, c, slot, k, gone_by(at, n) * (v.points(best) - v.waiting(n, Some(who))));
        let a = assets(w, run, c, seller, slot, k);
        let top = ASKS
            .iter()
            .copied()
            .take_while(|&x| {
                package(&a, x * gap(slot, k))
                    .is_some_and(|p| p.iter().map(|&j| a[j].cost).sum::<f64>() * (1.0 + EDGE) <= gain)
            })
            .last();
        if let Some(top) = top {
            out.push(Bid { club: c, their_slot: k, after: who, top, gain });
        }
    }
    out.sort_by(|a, b| b.top.same_cmp(&a.top).then(b.gain.same_cmp(&a.gain)).then(a.club.cmp(&b.club)));
    out
}

/// The least the club at `slot` takes to move down to `k`, as a share of the
/// chart's gap: the market's price, or more when the man it would give up is
/// worth more to it. `after` is the man the caller takes. None if nothing
/// the buyer has is enough.
fn least(
    w: &World,
    run: &DraftRun,
    seller: usize,
    slot: usize,
    k: usize,
    after: Option<usize>,
    a: &[Asset],
) -> Option<f64> {
    let gone = (slot + 1).saturating_sub(run.next as usize);
    let v = View::new(w, run, seller, slot as u32 + 1, gone);
    let &(best, ..) = v.left.first()?;
    let loss = believed(w, seller, slot, k, v.points(best) - v.waiting(k - slot, after));
    ASKS.iter().copied().find(|&x| {
        package(a, x * gap(slot, k)).is_some_and(|p| p.iter().map(|&j| a[j].worth).sum::<f64>() >= loss * (1.0 + EDGE))
    })
}

/// A deal at `ask` times the chart's gap.
fn deal(w: &World, run: &DraftRun, buyer: usize, slot: usize, k: usize, ask: f64) -> Option<Swap> {
    let seller = run.board[slot].0;
    let a = assets(w, run, buyer, seller, slot, k);
    let mut s = Swap { buyer, seller, their_slot: k, ..Default::default() };
    for j in package(&a, ask * gap(slot, k))? {
        match a[j].slot {
            Some(q) => s.slots.push(q),
            None => s.futures.push(a[j].future),
        }
    }
    s.slots.sort_unstable();
    s.futures.sort_unstable();
    Some(s)
}

/// Where the bidding ends for a club that would pay `top` when the next one
/// would pay `next` (nothing without a rival).
pub(crate) fn bid_to(top: f64, next: Option<f64>) -> f64 {
    1.0 + BIDDING * (next.map_or(1.0, |n| n.min(top)) - 1.0)
}

/// A trade on the clock between two AI clubs: the club that would pay most
/// moves up, at a price between the chart's and what the next would pay, if
/// the club on the clock takes it.
pub(crate) fn on_clock(w: &World, run: &DraftRun, slot: usize, skip: Option<usize>) -> Option<Swap> {
    let seller = run.board[slot].0;
    if seller >= w.clubs.len() || skip == Some(seller) {
        return None;
    }
    let b = bids(w, run, slot, skip);
    b.iter().enumerate().find_map(|(j, x)| {
        let a = assets(w, run, x.club, seller, slot, x.their_slot);
        let ask = least(w, run, seller, slot, x.their_slot, Some(x.after), &a)?;
        if ask > x.top {
            return None;
        }
        let rival = b.iter().enumerate().find(|y| y.0 != j).map(|y| y.1.top);
        deal(w, run, x.club, slot, x.their_slot, ask.max(bid_to(x.top, rival)))
    })
}

/// What clubs offer you for the pick you're on the clock with, the best
/// three, and the man each is after.
pub(crate) fn offers(w: &World, run: &DraftRun, slot: usize) -> Vec<(Swap, usize)> {
    let b = bids(w, run, slot, None);
    b.iter()
        .enumerate()
        .filter_map(|(j, x)| {
            let rival = b.iter().enumerate().find(|y| y.0 != j).map(|y| y.1.top);
            Some((deal(w, run, x.club, slot, x.their_slot, bid_to(x.top, rival))?, x.after))
        })
        .take(3)
        .collect()
}

/// What the club at `slot` asks you to move up to it from your next pick:
/// its own least, and past what another club on the phone has bid.
pub(crate) fn quote(w: &World, run: &DraftRun, buyer: usize, slot: usize) -> Option<Swap> {
    let seller = run.board[slot].0;
    if seller == buyer || seller >= w.clubs.len() {
        return None;
    }
    let k = (slot + 1..run.board.len()).find(|&q| run.board[q].0 == buyer)?;
    let a = assets(w, run, buyer, seller, slot, k);
    let ask = least(w, run, seller, slot, k, None, &a)?;
    let rival = bids(w, run, slot, Some(buyer)).first().map(|b| bid_to(b.top, Some(b.top)));
    deal(w, run, buyer, slot, k, ask.max(rival.unwrap_or(1.0)))
}
