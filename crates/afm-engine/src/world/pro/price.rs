//! What a man is worth to a club in a trade, in picks: classic-chart points,
//! so 20 is a sixth, 420 a middling second and 3,000 the first pick.
//!
//! A man is worth what he adds to the club's lineup: what the position gives
//! it with him less what it gives without him, season by season, by how good
//! each man there is. So a club whose quarterback is no better than a backup
//! pays a good one's full price, one that has a better man already pays for a
//! backup, and a club that sells its only good one wants all he gives it.
//!
//! How much a season of a man is worth goes by his going rate against what
//! the best at his position are paid, and it climbs steeply: real clubs give
//! two firsts for one of the best, a fourth or a fifth for a middling starter
//! and a sixth or a seventh for everyone below, whom money buys in any March.
//! The sizes are fitted to 452 real trades of one man for picks, 2011-2026
//! (`data/real-world/trade_offers.json`, `docs/trials/trade-offers.md`);
//! proposed, not confirmed.

use super::market::{self, consensus};
use super::office::Mode;
use super::{bargain, handshake, money, trades};
use crate::league::depth_slots;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::{World, character, franchise};

/// What a season of a man at the top of his position's pay is worth, and how
/// it goes with what the position pays and with his place on its ladder
/// (`season`).
///
/// Before, what a man was worth over 5% of the cap counted in full and
/// everything under it at a fifth (`MONEY_BUYS`): the same line for every
/// position, so a quarterback of 7%, the 23rd of the league, looked like a
/// star safety, and the price of a middling starter had no place on it.
const STAR: f64 = 1.42;
const SPOT: f64 = 1.7;
const STEEP: f64 = 3.5;
/// Quarterbacks climb more gently and stand lower at the top: there is one
/// job, and no club can buy a starter for it in March. A club with nobody
/// there gives about 1,500 points for the 10th best of the league, 700 for
/// the 15th, 250 for the 20th, 130 for the 25th and a late pick from the 30th
/// on. Real clubs with nobody that bought a man under 33 to start paid 568 in
/// the middle one of nine trades (226 to 1,034, 2009-2022). Passers traded
/// alone brought a mean of 307 from the 11th to the 20th best and of 118 from
/// the 21st to the 30th, more often a sixth than a second (20 trades,
/// 2002-2026).
const QB_STAR: f64 = 1.2;
const QB_STEEP: f64 = 2.25;
/// What every starter and backup has besides: a hundredth of the cap is
/// worth 3 points a season.
const FLAT: f64 = 0.03;

/// The seasons a club looks ahead for a man at the least, whatever his deal
/// has left, and what one past his deal counts for: who trades for a man can
/// keep him, at his price then. Real prices don't go with the years left
/// (nothing to read in those trades).
const SEASONS: i32 = 4;
const AFTER: f64 = 0.85;

/// What each season further off counts against the one before: about what a
/// pick a draft further off does (`trades::rounds_a_draft`).
const NEXT_SEASON: f64 = 0.65;

/// The seasons a rebuilding club expects to lose, this one among them, and
/// what a man of 27 or more counts for in them: a third.
const REBUILD_SEASONS: usize = 2;
const REBUILD_USE: f64 = 0.35;

/// What money is worth in picks: a fifth of what the same money is worth in a
/// star. The one time a club sold a pick for money alone (Osweiler to
/// Cleveland, March 2017), taking on 9.6% of a cap brought a second a year
/// off for a late fourth, about 200 points of 960. What a man is paid over
/// his going rate comes off his price at this rate; what he is underpaid adds
/// nothing, as it doesn't show in real prices. Proposed, not confirmed.
pub(crate) const MONEY_IN_PICKS: f64 = 0.2;

/// How much of its own read above the league's a club pays for in a trade,
/// at a GM with full trust in his own grades (`Gm::overconfidence`, about
/// 0.45 for the typical one, who pays for a fifth of it). A GM who knows
/// that the highest of many bids is mostly the biggest mistake holds his
/// own down (the winner's curse; Massey and Thaler, "The Loser's Curse",
/// 2013, on NFL clubs' overconfidence).
///
/// It is the read that is held down, never the price: before, a club's price
/// was pulled toward the middle club's, and the middle club has a starter
/// there already, so a club without one paid as if it had.
const OWN_READ: f64 = 0.5;

/// What a man behind the starters plays for, as a share of a starter's job:
/// a place in the rotation, and the first man behind it, who plays when one
/// is hurt (a fifth of a season's quarterback starts go to someone other
/// than the week 1 starter, nflverse games 2012-2024).
const ROTATION: f64 = 0.35;
const RESERVE: f64 = 0.2;

/// How sure a club is of a man of its own past his deal.
const KEPT: f64 = 0.5;

/// Jobs at a position at the most: three starters, one in the rotation, one
/// behind them.
const JOBS: usize = 5;

/// What the league makes of a man: the read of the club in the middle of
/// those besides his own, and what its doctors take off him.
#[derive(Clone, Copy, Debug)]
pub struct Word {
    read: f64,
    cut: f64,
}

/// The league's word on man `i` (`Word`).
pub fn word(w: &World, i: usize) -> Word {
    let club = w.people[i].pro.as_ref().and_then(|c| c.team);
    let cons = consensus(w, i);
    let (reads, cuts) = franchise::active_teams_in(w, w.year)
        .into_iter()
        .filter(|&t| Some(t) != club)
        .map(|t| (heard(w, t, i, cons), bargain::health_cut(bargain::doctors(w, t, i))))
        .unzip();
    Word { read: middle(reads), cut: middle(cuts) }
}

pub(super) fn middle(mut all: Vec<f64>) -> f64 {
    all.sort_by(f64::same_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

/// How good club `t` holds a man for, with what it heard of how he works, his
/// fit in its systems left out.
fn heard(w: &World, t: usize, i: usize, cons: f64) -> f64 {
    market::read_of(w, t, i, 0.0, cons) + character::pro(w, t, i, false)
}

/// Club `t`'s read of man `i` in a trade: its own in full for a man of its
/// own, and for another club's man as far as it believes it (`believes`); his
/// fit in its systems on top.
fn read(w: &World, t: usize, i: usize, word: Option<&Word>) -> f64 {
    let own = heard(w, t, i, consensus(w, i));
    word.map_or(own, |x| believes(w, t, own, x.read)) + market::fit_of(w, t, i)
}

/// What club `t` goes by where it reads a man of another club at `own` and the
/// league at `league`: its own read, held down where it is above the league's
/// (`OWN_READ`).
fn believes(w: &World, t: usize, own: f64, league: f64) -> f64 {
    let trust = OWN_READ * clamp(w.clubs[t].office.gm.overconfidence, 0.0, 1.0);
    own.min(league + trust * (own - league))
}

/// Club `t`'s own read of another club's man, the league's, and what it goes by.
#[cfg(test)]
pub(crate) fn reads_of(w: &World, t: usize, i: usize) -> (f64, f64, f64) {
    let (own, league) = (heard(w, t, i, consensus(w, i)), word(w, i).read);
    (own, league, believes(w, t, own, league))
}

/// What a man of this read costs a year at club `t` before his age, as a
/// share of the cap, and his place on the position's ladder, as the share a
/// man there costs on the one ladder that holds for every position and both
/// kinds of career (`money::market_share`): a trade goes by how good he is
/// beside the others there, whatever his position pays its middling men. A GM
/// who won't pay running backs counts them at what he pays.
fn rate(w: &World, t: Option<usize>, pos: Position, read: f64) -> (f64, f64) {
    let grade = market::market_grade(w, pos, read);
    let (pay, place) =
        (market::going_share(w, w.year, pos, grade), money::market_share(market::top5(w, w.year, pos), grade));
    let stingy = pos == Position::RB && t.is_some_and(|t| !w.clubs[t].office.gm.pays_backs);
    if stingy { (pay.min(0.035), place.min(0.035)) } else { (pay, place) }
}

/// What a season of a starter at position `pos` is worth in picks, by his
/// place on the ladder (`rate`), `a`, where the best are paid `top` of the
/// cap.
fn season(pos: Position, top: f64, a: f64) -> f64 {
    use super::bargain::tune;
    let (star, steep) = if pos == Position::QB {
        (tune("QB_STAR", QB_STAR), tune("QB_STEEP", QB_STEEP))
    } else {
        (tune("STAR", STAR), tune("STEEP", STEEP))
    };
    let flat = tune("FLAT", FLAT);
    10_000.0 * (star * top.same_powf(tune("SPOT", SPOT)) * (a / top.max(1e-4)).same_powf(steep) + flat * a)
}

/// A man as a club counts him at his position: his going rate and his place
/// on the ladder before his age (`rate`), his age, the last year of his deal
/// and the part of the first season he can play.
struct Man {
    pay: f64,
    place: f64,
    age: u32,
    last: i32,
    first: f64,
}

fn man(w: &World, t: Option<usize>, i: usize, read: f64, year: i32) -> Man {
    let p = &w.people[i];
    let pos = p.player.position;
    let last = p.pro.as_ref().and_then(|c| c.contract.as_ref()).map_or(year - 1, |k| k.last_year());
    let (pay, place) = rate(w, t, pos, read);
    Man { pay, place, age: p.player.age, last, first: can_play(w, i, year) }
}

/// The part of what is left of league year `year`'s season a man will be
/// healthy for.
fn can_play(w: &World, i: usize, year: i32) -> f64 {
    let out = w.people[i].pro.as_ref().map_or(0, |c| c.out_weeks);
    if out == 0 {
        return 1.0;
    }
    let back = w.today.add(7 * out as i32);
    let on = 364 * (year - w.year);
    let left = w.dates.nfl_weeks.iter().map(|d| d.add(on)).filter(|&d| d >= w.today);
    let (n, plays) = left.fold((0, 0), |(n, k), d| (n + 1, k + usize::from(d >= back)));
    if n == 0 { 1.0 } else { plays as f64 / n as f64 }
}

/// The men a deal moves besides the one being priced: those who have left
/// the club by then and those who have come.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Moves<'a> {
    pub away: &'a [usize],
    pub here: &'a [usize],
}

/// The men club `t` has at a position once a trade agreed today counts, man
/// `i` left out: those on its books and healthy again some day, those it has
/// agreed with and those coming in a trade that waits, without those on their
/// way out and its practice squad.
fn others(w: &World, t: usize, pos: Position, i: usize, moves: Moves, year: i32) -> Vec<Man> {
    let stays = |&j: &usize| {
        let p = &w.people[j];
        j != i
            && p.player.position == pos
            && !moves.away.contains(&j)
            && p.pro.as_ref().is_some_and(|c| c.status != super::Status::PracticeSquad)
            && !handshake::spoken(w, p.player.id)
    };
    let here = w.clubs[t].roster.iter().copied().filter(stays);
    let coming = market::coming_to(w, t, pos).filter(|&j| j != i && !moves.away.contains(&j));
    let moved = moves.here.iter().copied().filter(|&j| j != i && w.people[j].player.position == pos);
    let held = here.chain(moved).map(|j| man(w, Some(t), j, read(w, t, j, None), year));
    // A man who has agreed to come is signed for the season at least.
    held.chain(coming.map(|j| {
        let m = man(w, Some(t), j, read(w, t, j, None), year);
        Man { last: m.last.max(year), ..m }
    }))
    .collect()
}

/// What the men at a position give in a season, in picks, and man `him`'s
/// part of a starter's job: each takes the best job left for the part of the
/// season he is there, the best man first.
fn fill(pos: Position, top: f64, men: &mut [(f64, f64, bool)]) -> (f64, f64) {
    let slots = depth_slots(pos);
    let behind = if pos.is_specialist() { [0.0; 2] } else { [ROTATION, RESERVE] };
    let (starters, rotation) = (slots.starters, slots.starters + slots.rotation);
    let mut left = [1.0; JOBS];
    let job = |k: usize| match k {
        _ if k < starters => 1.0,
        _ if k < rotation => behind[0],
        _ if k == rotation => behind[1],
        _ => 0.0,
    };
    men.sort_by(|a, b| b.0.same_cmp(&a.0));
    let (mut gives, mut his) = (0.0, 0.0);
    for &(a, there, him) in men.iter() {
        let mut time = there;
        for (k, free) in left.iter_mut().enumerate().take((rotation + 1).min(JOBS)) {
            let takes = time.min(*free);
            if takes <= 0.0 {
                continue;
            }
            gives += season(pos, top, a) * takes * job(k);
            his += if him { takes * job(k) } else { 0.0 };
            *free -= takes;
            time -= takes;
        }
    }
    (gives, his)
}

/// A deal a man can be had on: the last league year it covers, what it pays
/// him in a year, and what he is still owed when he is let go before one.
pub(crate) struct Deal<'a> {
    pub last: i32,
    pub pay: &'a dyn Fn(i32) -> f64,
    pub owed: &'a dyn Fn(i32) -> f64,
}

/// What a deal is worth in picks, season by season: each `gives` the club
/// (points, the man's part of a starter's job and his going rate for the
/// season), less what he is paid over his worth in the job. A later season's
/// pay is mostly not guaranteed, so a club keeps him only while he is worth
/// more than what it would owe him.
fn seasons(w: &World, deal: &Deal, gives: impl Fn(usize) -> (f64, f64, f64)) -> f64 {
    let year = handshake::first_year(w);
    let left = if year > w.year { 1.0 } else { 1.0 - trades::paid_share(w, w.today) };
    let points = |dollars: f64, y: i32| 10_000.0 * MONEY_IN_PICKS * dollars / money::price_cap(y);
    let n = (deal.last - year + 1).max(SEASONS) as usize;
    (0..n).rev().fold(0.0, |later, on| {
        let y = year + on as i32;
        let part = if on == 0 { left } else { 1.0 };
        let (pts, job, rate) = gives(on);
        let pts = pts * part;
        if y > deal.last {
            return AFTER * pts + NEXT_SEASON * later;
        }
        let over = ((deal.pay)(y) / money::price_cap(y) - rate * job * part).max(0.0);
        let keeps = pts - 10_000.0 * MONEY_IN_PICKS * over + NEXT_SEASON * later;
        keeps.max(-points((deal.owed)(y), y))
    })
}

/// What man `i` is worth to club `t` on a deal, in picks, on the evidence of
/// how he plays: what he adds to its lineup in each season (`others`,
/// `fill`), by the use the club has for it. This season counts only for the
/// part still to play and more for a club in the race (half again at even
/// odds, half at none); a rebuilding club gets little from a veteran before
/// it wins again (`REBUILD_USE`), so it sells one with a year or two left
/// cheaply; and each year further off counts less (`NEXT_SEASON`).
pub(crate) fn on_deal(w: &World, t: usize, i: usize, deal: &Deal, word: Option<&Word>, moves: Moves) -> f64 {
    let pos = w.people[i].player.position;
    let o = &w.clubs[t].office;
    let read = read(w, t, i, word);
    let pts = seasons(w, deal, adds(w, t, i, read, moves));
    if pts <= 0.0 {
        return pts;
    }
    // 3.10 a pet position; 3.15 an owner who wants a splash after a bad
    // year; and what a recent off-field case takes off his price.
    let rel = market::market_grade(w, pos, read);
    let pet = if o.gm.fixation == Some(pos) { 1.1 } else { 1.0 };
    let splash = if o.fans < -0.3 && rel >= 82.0 { 1.0 + 0.1 * o.owner.pr } else { 1.0 };
    pts * pet * splash * (1.0 - market::case_cut(w, t, i, rel))
}

/// What man `i` of this read adds to club `t`'s lineup in each season from the
/// first a trade agreed today counts for, in picks, with his part of a
/// starter's job and his going rate then (`seasons`).
fn adds(w: &World, t: usize, i: usize, read: f64, moves: Moves) -> impl Fn(usize) -> (f64, f64, f64) {
    let p = &w.people[i].player;
    let pos = p.position;
    let year = handshake::first_year(w);
    let top = market::top5(w, w.year, pos);
    let him = man(w, Some(t), i, read, year);
    let men = others(w, t, pos, i, moves, year);
    let rebuild = w.clubs[t].office.mode == Mode::Rebuild && p.age >= 27;
    let race = if year > w.year { bargain::planned_race(w, t) } else { bargain::race(w, t) };
    let ahead = (year - w.year) as u32;
    let holds = move |m: &Man, on: usize| market::decline(pos, m.age + on as u32 + ahead);
    let there = move |m: &Man, on: usize| {
        let signed = if year + on as i32 <= m.last { 1.0 } else { KEPT };
        signed * if on == 0 { m.first } else { 1.0 }
    };
    move |on| {
        let mut list: Vec<(f64, f64, bool)> =
            men.iter().map(|m| (m.place * holds(m, on), there(m, on), false)).collect();
        let without = fill(pos, top, &mut list).0;
        let still = holds(&him, on);
        list.push((him.place * still, if on == 0 { him.first } else { 1.0 }, true));
        let (with, job) = fill(pos, top, &mut list);
        let used = if rebuild && on < REBUILD_SEASONS {
            REBUILD_USE
        } else if on == 0 {
            0.5 + race
        } else {
            1.0
        };
        ((with - without) * used, job, him.pay * still)
    }
}

/// The deal a man has: this league year's pay still to come, every later
/// year's in full.
fn his_deal(w: &World, i: usize, f: impl FnOnce(&Deal) -> f64) -> f64 {
    let Some(k) = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()) else { return 0.0 };
    let pay = |y: i32| {
        if y == w.year {
            k.to_come(y)
        } else {
            k.year(y).map_or(0.0, |x| x.base + x.roster_bonus + x.workout + x.per_game)
        }
    };
    let owed = |y: i32| k.guaranteed_left(y, w.today);
    f(&Deal { last: k.last_year(), pay: &pay, owed: &owed })
}

/// What club `t`'s doctors take off a man's price for his record. A cut
/// smaller than the league's is held toward it like the read: the club that
/// sees least wrong with him is the one that would win him.
fn health(w: &World, t: usize, i: usize, word: Option<&Word>) -> f64 {
    let own = bargain::health_cut(bargain::doctors(w, t, i));
    let Some(league) = word.map(|x| x.cut).filter(|&c| own < c) else { return own };
    let trust = OWN_READ * clamp(w.clubs[t].office.gm.overconfidence, 0.0, 1.0);
    league - trust * (league - own)
}

/// What man `i` is worth to club `t` in a trade with other men in it, in
/// picks: on the deal he has, what the league has seen of him against where
/// he was drafted (`trades::unproven`), less what its doctors read in his
/// record. `word` is the league's on him, for a caller who asks more clubs
/// than one; a man of the club's own goes by its own read alone.
pub(crate) fn with_moves(w: &World, t: usize, i: usize, word: Option<&Word>, moves: Moves) -> f64 {
    let ours = w.people[i].pro.as_ref().and_then(|c| c.team) == Some(t);
    let own = if ours || word.is_some() { None } else { Some(self::word(w, i)) };
    let word = if ours { None } else { word.or(own.as_ref()) };
    let shown = his_deal(w, i, |d| on_deal(w, t, i, d, word, moves));
    less_health(mixed(w, i, shown, || trades::draft_read(w, t, i)), health(w, t, i, word))
}

/// The same for him alone.
pub(crate) fn price(w: &World, t: usize, i: usize, word: Option<&Word>) -> f64 {
    with_moves(w, t, i, word, Moves::default())
}

/// What he is worth on a deal he could sign with club `t`, in picks.
pub(crate) fn on_new_deal(w: &World, t: usize, i: usize, deal: &Deal) -> f64 {
    let word = word(w, i);
    less_health(on_deal(w, t, i, deal, Some(&word), Moves::default()), health(w, t, i, Some(&word)))
}

/// What the league shows of a man and what it still reads from his draft
/// slot, by how much of a season it has seen (`trades::unproven`).
fn mixed(w: &World, i: usize, shown: f64, slot: impl FnOnce() -> f64) -> f64 {
    let q = trades::unproven(w, i);
    if q > 0.0 { q * slot() + (1.0 - q) * shown } else { shown }
}

fn less_health(pts: f64, cut: f64) -> f64 {
    if pts > 0.0 { pts * (1.0 - cut) } else { pts }
}

/// What a man would fetch at a club that has nobody at his position, by the
/// league's word on him: the book of who got the better of whom is kept in
/// it (`trades::execute`).
pub(crate) fn league(w: &World, i: usize) -> f64 {
    let word = word(w, i);
    let p = &w.people[i].player;
    let pos = p.position;
    let top = market::top5(w, w.year, pos);
    let year = handshake::first_year(w);
    let him = man(w, None, i, word.read, year);
    let shown = his_deal(w, i, |d| {
        seasons(w, d, |on| {
            let still = market::decline(pos, him.age + on as u32 + (year - w.year) as u32);
            (season(pos, top, him.place * still) * if on == 0 { him.first } else { 1.0 }, 1.0, him.pay * still)
        })
    });
    less_health(mixed(w, i, shown, || trades::slot_read(w, i)), word.cut)
}

/// What each of the men `out` leaves club `t` short of in one deal, in picks:
/// each as if those before him had gone, so two men at one position count for
/// what they are worth together.
pub(crate) fn leaves(w: &World, t: usize, out: &[usize]) -> Vec<f64> {
    (0..out.len()).map(|k| with_moves(w, t, out[k], None, Moves { away: &out[..k], here: &[] })).collect()
}

/// What the men `inn` bring club `t` together in a deal that takes `out`
/// from it.
pub(crate) fn comes(w: &World, t: usize, out: &[usize], inn: &[usize]) -> f64 {
    (0..inn.len()).map(|k| with_moves(w, t, inn[k], None, Moves { away: out, here: &inn[..k] })).sum()
}

/// How a club comes to its price for a man, for the trial tools: its read and
/// the league's, his going rate and place on the ladder at its read and the
/// position's top five's, what he adds in each season, what he is paid over
/// his going rate in all of them together, and the doctors' cut.
#[cfg(feature = "debug")]
#[derive(Clone, Debug)]
pub struct Why {
    pub read: f64,
    pub league: f64,
    pub pay: f64,
    pub place: f64,
    pub top: f64,
    pub adds: Vec<f64>,
    pub over: f64,
    pub cut: f64,
}

#[cfg(feature = "debug")]
pub fn why(w: &World, t: usize, i: usize) -> Why {
    let pos = w.people[i].player.position;
    let all = word(w, i);
    let ours = w.people[i].pro.as_ref().and_then(|c| c.team) == Some(t);
    let word = (!ours).then_some(&all);
    let read = read(w, t, i, word);
    let (pay, place) = rate(w, Some(t), pos, read);
    let year = handshake::first_year(w);
    let by = adds(w, t, i, read, Moves::default());
    let each: Vec<(f64, f64, f64)> = (0..SEASONS as usize).map(by).collect();
    let over = his_deal(w, i, |d| {
        each.iter()
            .enumerate()
            .map(|(on, x)| {
                let y = year + on as i32;
                if y > d.last { 0.0 } else { ((d.pay)(y) / money::price_cap(y) - x.1 * x.2).max(0.0) }
            })
            .sum::<f64>()
    });
    Why {
        read,
        league: all.read,
        pay,
        place,
        top: market::top5(w, w.year, pos),
        adds: each.iter().map(|x| x.0).collect(),
        over,
        cut: health(w, t, i, word),
    }
}
