//! The offer builder (the trade finder, TF1-TF20): one set of rules for
//! every trade, yours and the AI's (TF20). A buyer's top price is his own
//! value of the player (`trades::player_price`: his read, his
//! position's age curve, his race and his doctors). He aims below it by
//! how hard he bargains and how much the seller must sell (TF9, TF18), he
//! opens below his aim (TF7), and he pays in full packages: any number of
//! picks over three drafts, a player back the seller values more than he
//! does, a conditional pick, a later pick back with the man (TF5, TF6).
//!
//! The sizes are Claude's, proposed, not confirmed: the dealing styles'
//! spread, the bargaining share, the opener, the leverage weights, the
//! doctors' misread and the owner's sign-off odds.

use super::office::{Mode, Power};
use super::price::{self, Moves};
use super::{money, space};
use crate::calendar::Date;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::front_office::deals::{self, Condition, Pick};
use crate::world::season::{key_normal, key_uniform};

/// A GM's hidden dealing style (TF18): how often he trades and how hard he
/// bargains, each 0.15-0.85. Drawn from the man himself, so it stays with
/// him from club to club and needs nothing stored.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub deals: f64,
    pub haggle: f64,
}

pub fn style(w: &World, t: usize) -> Style {
    let gm = &w.clubs[t].office.gm;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in gm.name.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    h ^= gm.since as u64;
    Style { deals: 0.15 + 0.7 * key_uniform(h, 0xDEA1), haggle: 0.15 + 0.7 * key_uniform(h, 0x4A66) }
}

/// A club's chance of the playoffs as a front office reads it (TF10): the
/// record so far and its roster's strength this week, men on injured
/// reserve out of it, for the games left, against the usual cut line (about
/// 56% of the games for 7 of 16 places). Before the season
/// a club goes by its own plan: a contender expects to be in it, a
/// rebuilding club doesn't.
pub fn race(w: &World, t: usize) -> f64 {
    let Some(r) = run(w, t) else { return planned_race(w, t) };
    let left = r.games - r.played;
    let sd = (left * r.p * (1.0 - r.p)).sqrt() + 0.8;
    crate::world::power::phi((r.expect - 0.56 * r.games) / sd)
}

/// The chance of the playoffs a club plans on for a season that hasn't
/// started.
pub(crate) fn planned_race(w: &World, t: usize) -> f64 {
    match w.clubs[t].office.mode {
        Mode::Contend => 0.7,
        Mode::Rebuild => 0.15,
        _ => 0.45,
    }
}

/// A club's season so far as its front office reads it.
pub(crate) struct Run {
    /// Games on its schedule and played.
    pub games: f64,
    pub played: f64,
    /// Its chance in each game left, by its roster this week.
    pub p: f64,
    /// The wins it should finish with, a tie half a win.
    pub expect: f64,
}

/// The season's read for a club, once its season has started.
pub(crate) fn run(w: &World, t: usize) -> Option<Run> {
    let s = w.nfl_season.as_ref().filter(|s| s.year == w.year && s.started && t < s.wins.len())?;
    let games = s.weeks.iter().filter(|wk| wk.iter().any(|g| g.0 == t || g.1 == t)).count().max(1) as f64;
    let played = ((s.wins[t] + s.losses[t] + s.ties[t]) as f64).min(games);
    let z = s.now.get(t).or(s.z.get(t)).copied().unwrap_or(0.0);
    let p = crate::world::power::phi(0.45 * z);
    let expect = s.wins[t] as f64 + 0.5 * s.ties[t] as f64 + p * (games - played);
    Some(Run { games, played, p, expect })
}

/// A club's doctors' read of a player's record (TF15), on the medical
/// grades' scale (0.6 a minor concern, 1.4 major, 2.4 a failed physical):
/// the truth plus their own lasting misread.
pub fn doctors(w: &World, t: usize, i: usize) -> f64 {
    let truth = crate::world::scouting::file::medical_truth(&w.people[i]);
    truth + 0.35 * key_normal(w.options.seed as u64 ^ 0xD0C7_0125 ^ t as u64, w.people[i].player.id as u64)
}

/// What a club takes off a player's worth for his record: nothing for a
/// clean one, up to 30% for a failed one.
pub fn health_cut(read: f64) -> f64 {
    clamp((read - 0.6) * 0.15, 0.0, 0.3)
}

/// The physical (TF15): the buyer's doctors examine him and compare it
/// with what they read before the deal. Most pass; a fresh finding on a
/// bad record has the buyer ask for less, a failed one voids the trade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Exam {
    Passed,
    /// Something new: the buyer wants a pick off.
    Revised,
    Failed,
}

pub fn exam(w: &World, buyer: usize, i: usize, key: u64) -> (Exam, f64) {
    let truth = crate::world::scouting::file::medical_truth(&w.people[i]);
    let now = truth + 0.2 * key_normal(w.options.seed as u64 ^ 0xE8A3 ^ key, w.people[i].player.id as u64);
    let new = now - doctors(w, buyer, i);
    let verdict = if now >= 2.4 && new >= 0.5 {
        Exam::Failed
    } else if now >= 1.4 && new >= 0.3 {
        Exam::Revised
    } else {
        Exam::Passed
    };
    (verdict, now)
}

/// How much of the seller's own value the league knows it can't hold out
/// for (TF9): a trade request, a holdout, a cap squeeze, his last year.
/// Each named, for the screens.
pub fn leverage(w: &World, seller: usize, i: usize) -> (f64, Vec<&'static str>) {
    let Some(c) = w.people[i].pro.as_ref() else { return (0.0, vec![]) };
    let mut keep = 1.0;
    let mut why = Vec::new();
    // A request he and the club kept to themselves costs nothing.
    if c.shopped() {
        keep *= 0.5;
        why.push("He asked to be traded");
    }
    if c.hold != super::market::Hold::None {
        keep *= 0.7;
        why.push("He's holding out");
    }
    // A trade agreed after the deadline is read for the year it counts from.
    let year = super::handshake::first_year(w);
    if c.contract.as_ref().is_some_and(|k| k.last_year() == year) {
        keep *= 0.75;
        why.push("It's the last year of his deal");
    }
    if money::capped(year) && super::cap_room(w, seller, year) < 0.0 {
        keep *= 0.7;
        why.push("Your club is over the cap");
    }
    (1.0 - keep, why)
}

/// The seller's walk-away price as the league reads it, in picks: his price
/// to the seller less what the seller can't hold out for, and the signing
/// bonus it has just paid him (`sunk_bonus`).
pub fn reservation(w: &World, seller: usize, i: usize) -> f64 {
    let own = super::trades::player_price(w, seller, i);
    let own = if own <= 0.0 { own } else { own * (1.0 - leverage(w, seller, i).0) };
    own + sunk_bonus(w, i)
}

/// The signing bonus of a deal signed this league year that a club would
/// keep on its books for seasons he plays elsewhere, in picks
/// (`trades::money_price`): this season's share still to come and every later
/// year's. A club that has just
/// paid it wants it back in the price, so a one-year deal moves easily and a
/// big new one hardly ever, as in real life. Nothing for a rookie, whose
/// slot sets his bonus, and nothing once the league year turns: an older
/// bonus is spent whatever the club does.
pub fn sunk_bonus(w: &World, i: usize) -> f64 {
    let year = w.year;
    let Some(k) = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()) else { return 0.0 };
    if k.signed != year || k.kind == money::Kind::Rookie || super::handshake::first_year(w) > year {
        return 0.0;
    }
    let left = 1.0 - super::trades::paid_share(w, w.today);
    let share = |y: &money::Year| if y.year == year { left } else { 1.0 };
    let kept: f64 = k.years.iter().filter(|y| y.year >= year).map(|y| y.proration * share(y)).sum();
    super::trades::money_price(w, kept)
}

/// Whether a club would trade a man this soon after he came. One it traded
/// for or claimed this league year stays. One it signed or signed again
/// stays through the spring, and once the veterans have reported to camp he
/// can go like anyone: real clubs traded 11.5 men a year on a veteran deal
/// they had signed that year, nearly all on one-year deals and nearly all
/// from August to the deadline (nflverse trades and contracts, 2016-2025).
pub fn settled(w: &World, i: usize) -> bool {
    let Some(c) = w.people[i].pro.as_ref() else { return false };
    let Some(k) = c.contract.as_ref() else { return false };
    // By next March last spring's men have been there a year.
    if super::handshake::first_year(w) > w.year {
        return true;
    }
    let signed_here = k.signed == w.year && k.kind != money::Kind::Rookie;
    if c.teams.len() > 1 && c.new_team && (!signed_here || traded_since(w, w.people[i].player.id, k.signed)) {
        return false;
    }
    !signed_here || w.today >= w.dates.veterans_report
}

/// Whether a man was traded in league year `year`.
fn traded_since(w: &World, id: u32, year: i32) -> bool {
    w.market.picks.trades.iter().rev().take_while(|t| t.date.year() >= year).any(|t| t.player == id)
}

/// The share of the gap between the seller's walk-away and his own top a
/// GM keeps for his club (0.36-0.64 by his style).
pub fn keeps(s: Style) -> f64 {
    0.3 + 0.4 * s.haggle
}

/// What a buyer aims to pay without a rival pushing him, in picks:
/// the seller's walk-away plus the part of the gap he gives up.
pub fn aim(w: &World, buyer: usize, seller: usize, i: usize, top: f64) -> f64 {
    let r = reservation(w, seller, i).max(0.0);
    let k = keeps(style(w, buyer));
    if top > r { r + (top - r) * (1.0 - k) } else { top * (1.0 - 0.5 * k) }
}

/// His opener (TF7): 70-90% of his aim, the harder bargainer lower.
pub fn opener(w: &World, buyer: usize, aim: f64) -> f64 {
    aim * (0.9 - 0.2 * style(w, buyer).haggle)
}

/// Whether a deal is big enough for an owner's word (TF16): a star
/// (consensus 82+) or a first-round pick in it.
pub fn blockbuster(w: &World, i: usize, picks: &[Pick]) -> bool {
    super::market::consensus(w, i) >= 82.0 || picks.iter().any(|p| p.round == 1)
}

/// Whether an owner who has the final say signs off (TF16): a splash pulls
/// him in, a rebuild or a shaky GM holds him back. Only clubs whose power
/// sits with the owner ask him. Keyed, so asking again gives one answer.
pub fn owner_yes(w: &World, t: usize, buying: bool, key: u64) -> Option<bool> {
    let o = &w.clubs[t].office;
    if o.power != Power::Owner {
        return None;
    }
    let ow = &o.owner;
    let p = if buying {
        0.55 + 0.25 * ow.pr + 0.2 * (ow.trust - 0.5) - if o.mode == Mode::Rebuild { 0.25 } else { 0.0 }
    } else {
        0.6 + 0.25 * (1.0 - ow.pr) + 0.2 * (ow.trust - 0.5)
    };
    Some(key_uniform(w.options.seed as u64 ^ 0x0E7E_5A55 ^ t as u64, key) < clamp(p, 0.15, 0.95))
}

/// What a buyer gives: picks over three drafts, a player back, a condition
/// on one of the picks, and a later pick of the seller's he gets with the
/// man.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Package {
    pub picks: Vec<Pick>,
    /// Players coming back to the seller (ids).
    pub back: Vec<u32>,
    /// A condition on one of the buyer's picks, read on the player traded:
    /// met, the pick moves up a round.
    pub cond: Option<(Pick, Condition)>,
    /// A later pick of the seller's that goes to the buyer with him, the
    /// change on a pick worth more than he is.
    #[serde(default)]
    pub change: Option<Pick>,
    /// What it costs the buyer, and is worth to the seller.
    pub cost: f64,
    pub worth: f64,
}

/// Limits on what a package may hold.
#[derive(Clone, Copy, Debug, Default)]
pub struct Limits {
    /// Players may come back.
    pub back: bool,
    /// Only picks in this draft (draft night).
    pub draft_only: Option<i32>,
    /// Conditions on picks (they settle after the season).
    pub cond: bool,
    /// A later pick of the seller's may go with him.
    pub change: bool,
    /// The least the seller takes, as it makes of the picks (0: no such line).
    pub least: f64,
    /// The most the buyer pays at all, what he is worth to it (0: no such
    /// line, and only a price near the one asked will do).
    pub top: f64,
}

/// How near to a price the picks for it come: up to 15% short of it.
const SHORT: f64 = 0.85;

/// What each thing more in a deal counts against it, as a share of the price
/// it is off by: a pick more, a pick of the seller's back and a pick of the
/// draft after the next, and a point and a half for every piece past the
/// first, so a man worth a sixth goes for a sixth.
const ANOTHER: f64 = 0.04;
const BACK: f64 = 0.02;
const WAITS: f64 = 0.04;
const BOTHER: f64 = 1.5;

/// The better of two picks for a man is at least this much of the price
/// (one of 55 real pairs for a fourth or more was less), and a pick that goes
/// back with him is worth half of it at the most.
const MAIN: f64 = 0.6;
const GOES_BACK: f64 = 0.5;

/// Past this much against it a deal of one or two picks gives way to three.
const TOO_FAR: f64 = 0.12;

/// Picks that come to a price.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paid {
    pub picks: Vec<Pick>,
    /// The seller's later pick that goes back to the buyer.
    pub change: Option<Pick>,
    /// What they are worth to the buyer, and to the seller.
    pub cost: f64,
    pub worth: f64,
}

/// How a club pays a price: with one pick near it, with a better one and a
/// later pick of the seller's from the same draft back (`lim.change`), or
/// with two, a pick back or not; of all that come near it the one with the
/// least against it, by how far off the price it is and what else there is to
/// it (`ANOTHER`, `BACK`, `WAITS`, `BOTHER`). Three when none of those does
/// (`TOO_FAR`). When nothing comes near it, the two clubs take what lies
/// between them: any one pick, else any two, that the seller takes
/// (`lim.least`) and the buyer still gains by (`lim.top`). `None` when
/// nothing that simple does: a star's price.
///
/// The prices are in picks, each side's as it makes of them
/// (`deals::pick_points`).
///
/// Real clubs, one man for picks, 2011-2026 (564 trades, nflverse
/// `trades.csv`): of the men who brought less than a late fourth 92% went for
/// one pick, a third of them with a late one back; from there to two firsts
/// about half went for one and most others for two, half of them with a pick
/// back (a fourth for him and a sixth, a second and a fourth, a first and a
/// third); four picks in five or six are of the next draft. The sizes give
/// those shares when each real price is paid by clubs with usual picks
/// (`docs/trials/trade-offers.md`); proposed, not confirmed.
pub fn few(w: &World, (buyer, seller): (usize, usize), aim: f64, most: f64, lim: &Limits) -> Option<Paid> {
    if aim <= 0.0 {
        return None;
    }
    // A pick, and its points to the buyer and to the seller.
    type Read = (Pick, f64, f64);
    let first = lim.draft_only.unwrap_or_else(|| deals::first_draft(w));
    let last = lim.draft_only.unwrap_or(first + 1);
    let read = |t: usize| -> Vec<Read> {
        deals::picks_of(w, t)
            .into_iter()
            .filter(|p| (first..=last).contains(&p.year))
            .map(|p| (p, deals::pick_points(w, buyer, &p), deals::pick_points(w, seller, &p)))
            .collect()
    };
    let mine = read(buyer);
    let theirs = if lim.change { read(seller) } else { vec![] };
    let sums = |picks: &[usize], back: Option<usize>| {
        let all = picks.iter().fold((0.0, 0.0), |a, &k| (a.0 + mine[k].1, a.1 + mine[k].2));
        back.map_or(all, |k| (all.0 - theirs[k].1, all.1 - theirs[k].2))
    };
    // The one with the least against it so far: what is, its picks and the
    // one that goes back.
    type Best = Option<(f64, Vec<usize>, Option<usize>)>;
    let put = |best: &mut Best, lo: f64, hi: f64, picks: &[usize], back: Option<usize>| {
        let (cost, worth) = sums(picks, back);
        if !(lo..=hi).contains(&cost) || worth < lim.least {
            return;
        }
        let pieces = (picks.len() - 1) as f64 * ANOTHER + back.map_or(0.0, |_| BACK);
        let bother = (picks.len() - 1 + usize::from(back.is_some())) as f64 * BOTHER / aim;
        let waits = picks.iter().filter(|&&k| mine[k].0.year > first).count() as f64 * WAITS;
        let against = (cost - aim).abs() / aim + pieces + bother + waits;
        if best.as_ref().is_none_or(|b| against < b.0) {
            *best = Some((against, picks.to_vec(), back));
        }
    };
    // The picks that can go back with a man for whom pick `k` is the best.
    let backs = |k: usize| {
        let (p, v, _) = mine[k];
        let fits = move |c: &Read| c.0.year == p.year && c.1 <= GOES_BACK * v;
        theirs.iter().enumerate().filter(move |x| fits(x.1)).map(|x| x.0)
    };
    let soon = |picks: &[usize]| picks.iter().any(|&k| mine[k].0.year == first);
    let pairs = |k: usize| (k + 1..mine.len()).map(move |j| [k, j]).filter(|x| soon(x));
    let main = |&[a, b]: &[usize; 2]| mine[a].1.max(mine[b].1) >= MAIN * (mine[a].1 + mine[b].1);
    let floor = SHORT * aim;
    let mut best: Best = None;
    for k in 0..mine.len() {
        put(&mut best, floor, most, &[k], None);
        for c in backs(k) {
            put(&mut best, floor, most, &[k], Some(c));
        }
        for two in pairs(k).filter(main) {
            put(&mut best, floor, most, &two, None);
            let [a, b] = two;
            for c in backs(if mine[b].1 > mine[a].1 { b } else { a }) {
                put(&mut best, floor, most, &two, Some(c));
            }
        }
    }
    if best.as_ref().is_none_or(|b| b.0 > TOO_FAR) {
        for [a, b] in (0..mine.len()).flat_map(|k| (k + 1..mine.len()).map(move |j| [k, j])) {
            for c in (b + 1..mine.len()).filter(|&c| soon(&[a, b, c])) {
                put(&mut best, floor, most, &[a, b, c], None);
            }
        }
    }
    // Nothing near it: any one pick between the two clubs' lines, or any two.
    if best.is_none() && lim.top > 0.0 {
        for k in 0..mine.len() {
            put(&mut best, 0.0, lim.top, &[k], None);
        }
        if best.is_none() {
            for two in (0..mine.len()).flat_map(pairs) {
                put(&mut best, 0.0, lim.top, &two, None);
            }
        }
    }
    let (_, picks, back) = best?;
    let (cost, worth) = sums(&picks, back);
    Some(Paid { picks: picks.iter().map(|&k| mine[k].0).collect(), change: back.map(|k| theirs[k].0), cost, worth })
}

/// Whether club `t` can trade player `i` today: on its roster, healthy,
/// under contract, no no-trade clause, not the owner's pet, there long
/// enough (`settled`), and in no trade that waits for the league year.
pub fn movable(w: &World, t: usize, i: usize) -> bool {
    let Some(c) = w.people[i].pro.as_ref() else { return false };
    let Some(k) = c.contract.as_ref() else { return false };
    c.team == Some(t)
        && k.team == t
        && !k.no_trade
        && super::handshake::fit(w, i)
        && w.clubs[t].office.owner.pet != Some(i)
        && settled(w, i)
        && k.last_year() >= super::handshake::first_year(w)
        && !super::handshake::spoken(w, w.people[i].player.id)
}

/// The most picks a club gives for one man: two of 110 real one-man trades
/// for a fourth or more brought five or six (2011-2026).
const MOST_PICKS: usize = 5;

/// What is left of a star's price once it is small change, as a share of it:
/// the picks stop there.
const SMALL_CHANGE: f64 = 0.08;

/// A star's price in picks: the biggest that fits over the three drafts (of
/// two alike the nearer draft's), then the biggest that fits what is left,
/// until what is left is small change (`SMALL_CHANGE`).
///
/// So it stands on firsts and seconds, as real ones do: of 110 trades of one
/// man for a fourth or more, 2011-2026 (nflverse `trades.csv`), the best pick
/// was nineteen twentieths of what was given in the middle one and two thirds
/// or more in nine of ten; Ramsey went for two firsts and a fourth, Mack for two
/// firsts, a third and a sixth. Before, it took the nearest draft's biggest,
/// then that draft's next, so two firsts' worth came as a first, a second,
/// a third and a fourth of one draft.
fn pile(w: &World, (buyer, seller): (usize, usize), value: f64, lim: &Limits) -> Option<Paid> {
    let mut avail: Vec<(Pick, f64)> = deals::picks_of(w, buyer)
        .into_iter()
        .filter(|p| lim.draft_only.is_none_or(|y| p.year == y))
        .map(|p| (p, deals::pick_points(w, buyer, &p)))
        .filter(|x| x.1 > 0.0)
        .collect();
    avail.sort_by(|a, b| b.1.same_cmp(&a.1));
    let mut paid = Paid::default();
    while paid.picks.len() < MOST_PICKS {
        let left = value - paid.cost;
        if left < super::trades::LATE_PICK.max(SMALL_CHANGE * value) {
            break;
        }
        let Some(big) = avail.iter().map(|x| x.1).find(|&v| v <= 1.08 * left) else { break };
        let alike = avail.iter().enumerate().filter(|(_, x)| x.1 <= 1.08 * left && x.1 >= 0.85 * big);
        // The biggest comes first, so of one draft's the first is its biggest.
        let Some(k) = alike.min_by_key(|(_, x)| x.0.year).map(|x| x.0) else { break };
        let (p, v) = avail.remove(k);
        paid.cost += v;
        paid.worth += deals::pick_points(w, seller, &p);
        paid.picks.push(p);
    }
    (!paid.picks.is_empty()).then_some(paid)
}

/// The picks that come to a price: as few as do (`few`), or a star's
/// (`pile`), whom no two pay for.
pub(crate) fn in_picks_for(w: &World, clubs: (usize, usize), value: f64, lim: &Limits) -> Option<Paid> {
    few(w, clubs, value, 1.08 * value, lim).or_else(|| pile(w, clubs, value, lim))
}

/// What man `j` coming back in a trade for man `i` costs the buyer, `i` being
/// there by then, and what he is worth to the seller, `i` being gone: a
/// quarterback sent for a better one leaves a club that no longer needs him,
/// for one that has nobody. The buyer counts him at what the other clubs
/// would pay for him where that is more (`trades::parting`).
fn sends_back(w: &World, (buyer, seller): (usize, usize), i: usize, j: usize) -> (f64, f64) {
    let own = price::with_moves(w, buyer, j, None, Moves { away: &[], here: &[i] });
    (super::trades::parting(w, buyer, seller, j, own).max(0.0), gets_back(w, seller, i, j))
}

/// What man `j` is worth to club `t` once it has let man `i` go for him.
fn gets_back(w: &World, t: usize, i: usize, j: usize) -> f64 {
    price::with_moves(w, t, j, None, Moves { away: &[i], here: &[] })
}

/// The buyer's package worth `value` to him, built from what the
/// seller values most for what it costs him: a player back he values less
/// than the seller would (`sends_back`) at a spot the seller needs or the one
/// it empties, then his picks (`in_picks_for`), then a condition for what's
/// left.
pub fn build(w: &World, buyer: usize, seller: usize, i: usize, value: f64, lim: Limits) -> Option<Package> {
    if value <= 0.0 {
        return None;
    }
    let year = super::handshake::first_year(w);
    let mut left = value;
    let mut pk = Package::default();
    if lim.back {
        // Both caps are read as in any trade, on the rule of 51 with the bonus
        // each club keeps (`trades::room_after`). Your own cap is the
        // league's; an AI seller doesn't go into its reserve for the man
        // coming back.
        let yours = crate::world::front_office::club(w) == Some(seller);
        let reserve = if yours { 0.0 } else { super::cap_room(w, seller, year) - space(w, seller, year) };
        let least = reserve.min(super::cap_room(w, seller, year)) - 1.0;
        let fits = |j: usize| {
            super::trades::room_after(w, w.today, seller, &[i], &[j]) >= least
                && super::trades::makes_room(w, w.today, buyer, &[j], &[i])
        };
        let opens = w.people[i].player.position;
        let mut best: Option<(usize, f64, f64)> = None;
        for &j in &w.clubs[buyer].roster {
            if j == i || !movable(w, buyer, j) {
                continue;
            }
            let pos = w.people[j].player.position;
            if pos.is_specialist() || pos != opens && crate::career::need(&w.nfl[seller], pos) < 1.0 {
                continue;
            }
            if money::capped(year) && !fits(j) {
                continue;
            }
            // Worth a late pick more to the seller than he costs the buyer.
            let here = Moves { away: &[], here: &[i] };
            let own = price::with_moves(w, buyer, j, None, here) + sunk_bonus(w, j);
            if own < -20.0 || own > 0.6 * value {
                continue;
            }
            let vs = gets_back(w, seller, i, j);
            if vs - own.max(0.0) < super::trades::LATE_PICK {
                continue;
            }
            // The buyer counts him at what the others would pay for him, and
            // the seller must want him at that price.
            let (vb, vs) = sends_back(w, (buyer, seller), i, j);
            if vb > 0.6 * value || vs < vb {
                continue;
            }
            if best.is_none_or(|b| vs - vb > b.2 - b.1) {
                best = Some((j, vb, vs));
            }
        }
        if let Some((j, vb, vs)) = best {
            pk.back.push(w.people[j].player.id);
            left -= vb;
            pk.cost += vb;
            pk.worth += vs;
        }
    }
    // A man coming back can be the whole price.
    let owes = pk.back.is_empty() || left >= super::trades::LATE_PICK || pk.worth < lim.least;
    let rest = Limits { least: lim.least - pk.worth, top: (lim.top - pk.cost).max(0.0), ..lim };
    if owes && let Some(p) = in_picks_for(w, (buyer, seller), left, &rest) {
        left -= p.cost;
        pk.cost += p.cost;
        pk.worth += p.worth;
        (pk.picks, pk.change) = (p.picks, p.change);
    }
    // A condition on one of his later picks: what it's likely to become.
    if lim.cond && left > super::trades::LATE_PICK {
        let held = deals::picks_of(w, buyer);
        let mut best: Option<(Pick, Condition, f64)> = None;
        for p in pk.picks.iter().filter(|p| p.round >= 2 && p.year > year && !p.comp) {
            let up = Pick { round: p.round - 1, ..*p };
            // The higher pick must still be theirs after this package goes out.
            if !held.contains(&up) || pk.picks.contains(&up) {
                continue;
            }
            let gain = deals::pick_points(w, buyer, &up) - deals::pick_points(w, buyer, p);
            for c in [Condition::Games(12), Condition::Starts(10), Condition::ProBowl] {
                let exp = deals::met_chance(w, buyer, i, c) * gain;
                if exp <= left * 1.1 && exp >= 0.3 * left && best.is_none_or(|b| exp > b.2) {
                    best = Some((*p, c, exp));
                }
            }
        }
        if let Some((p, c, exp)) = best {
            pk.cond = Some((p, c));
            pk.cost += exp;
            pk.worth += moves_up(w, seller, i, (p, c));
        }
    }
    (!pk.picks.is_empty() || !pk.back.is_empty()).then_some(pk)
}

/// What a condition on a pick is worth to club `t`: the round it may move up,
/// by how likely man `i` meets it.
fn moves_up(w: &World, t: usize, i: usize, (p, c): (Pick, Condition)) -> f64 {
    let up = Pick { round: p.round - 1, ..p };
    deals::met_chance(w, t, i, c) * (deals::pick_points(w, t, &up) - deals::pick_points(w, t, &p))
}

/// What a package's picks come to for club `t`, its condition with them.
fn picks_in(w: &World, t: usize, i: usize, pk: &Package) -> f64 {
    let pts = |p: &Pick| deals::pick_points(w, t, p);
    pk.picks.iter().map(pts).sum::<f64>() - pk.change.as_ref().map_or(0.0, pts)
        + pk.cond.map_or(0.0, |c| moves_up(w, t, i, c))
}

/// The men coming back in a package, by their places in the world.
fn men_back<'a>(w: &'a World, pk: &'a Package) -> impl Iterator<Item = usize> + 'a {
    pk.back.iter().filter_map(|&id| crate::world::front_office::index_of(w, id))
}

/// What a package for player `i` costs the buyer and is worth to the seller,
/// as both read it today.
fn tally(w: &World, (buyer, seller): (usize, usize), i: usize, pk: &Package) -> (f64, f64) {
    let men = men_back(w, pk).map(|j| sends_back(w, (buyer, seller), i, j));
    men.fold((picks_in(w, buyer, i, pk), picks_in(w, seller, i, pk)), |a, b| (a.0 + b.0, a.1 + b.1))
}

/// What a package for player `i` comes to for club `t`, by what it makes of
/// the picks and the players: what the seller gets, `i` being gone, or how a
/// rival GM who hears of it reads it, who has no place for a man sent back
/// and counts him at what the league would pay (`price::league`).
pub fn priced(w: &World, t: usize, i: usize, pk: &Package) -> f64 {
    let sells = w.people[i].pro.as_ref().and_then(|c| c.team) == Some(t);
    let back = |j: usize| if sells { gets_back(w, t, i, j) } else { price::league(w, j) };
    picks_in(w, t, i, pk) + men_back(w, pk).map(|j| back(j).max(0.0)).sum::<f64>()
}

/// How far a club that raises its offer goes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Raise<'a> {
    /// What it means to pay now, what the new offer must come to at the least
    /// (a rival's, when it is told of one) and the most he is worth to it.
    pub to: f64,
    pub over: f64,
    pub top: f64,
    /// The picks the seller asked for.
    pub named: &'a [Pick],
}

/// A change to an offer.
#[derive(Clone, Copy, Debug)]
enum Change {
    Add(usize),
    /// A pick in it for a better one.
    Better(usize, usize),
    /// The seller's late pick stays with the seller.
    Keep,
}

/// A buyer's next offer for man `i`: the one it made, `was`, with the fewest
/// changes that come near what it means to pay (`Raise::to`): a pick more, one
/// of its picks for a better one, or the seller's late pick no longer asked
/// for; two of them only where no single one comes near. Everything else in
/// it stays, so its best pick is never gone for a few small ones, and it is
/// worth a late pick more to the seller at the least. Of the picks the seller
/// named it gives as many as it can: first those alone that come near, then
/// the changes that bring one of them. `None` when it has nothing to add
/// before he costs more than he is worth to it.
///
/// Before, it made a new offer from nothing at the new price, so a club asked
/// for more could take back its first and come with five later picks: of 107
/// asks on 13 March 2026 it moved 28 times, nine of them without the best
/// pick it had offered.
pub fn raise(w: &World, clubs: (usize, usize), i: usize, was: &Package, r: Raise) -> Option<Package> {
    let (buyer, seller) = clubs;
    let (cost, worth) = tally(w, clubs, i, was);
    let least = worth + super::trades::LATE_PICK;
    let over = r.over.max(cost);
    let most = r.top.min(1.08 * r.to.max(over));
    let fits = |x: &(f64, f64)| x.0 >= over && x.0 <= most && x.1 >= least;
    let off = |x: &(f64, f64)| (x.0 - r.to).abs();
    // The picks he named, those he can give.
    let men = tally(w, clubs, i, &Package { back: was.back.clone(), ..Default::default() });
    let pts = |p: &Pick| (deals::pick_points(w, buyer, p), deals::pick_points(w, seller, p));
    let named: Vec<(Pick, (f64, f64))> = r.named.iter().take(NAMED).map(|p| (*p, pts(p))).collect();
    let sets = (1..1usize << named.len()).filter_map(|set| {
        let all = named.iter().enumerate().filter(|(k, _)| set >> k & 1 == 1);
        let sum = all.fold(men, |a, (_, x)| (a.0 + x.1.0, a.1 + x.1.1));
        fits(&sum).then_some((set, sum))
    });
    if let Some((set, (cost, worth))) = sets.min_by(|a, b| off(&a.1).same_cmp(&off(&b.1))) {
        let picks = named.iter().enumerate().filter(|(k, _)| set >> k & 1 == 1).map(|(_, x)| x.0).collect();
        return Some(Package { picks, back: was.back.clone(), cost, worth, ..Default::default() });
    }
    // One change, or two.
    let held: Vec<(Pick, (f64, f64))> =
        deals::picks_of(w, buyer).into_iter().filter(|p| !was.picks.contains(p)).map(|p| (p, pts(&p))).collect();
    let mine: Vec<(f64, f64)> = was.picks.iter().map(pts).collect();
    let cond = was.cond.map(|c| (c.0, (moves_up(w, buyer, i, c), moves_up(w, seller, i, c))));
    // What a change adds to the cost and to the worth.
    let adds = |c: &Change| match *c {
        Change::Add(n) => held[n].1,
        Change::Better(k, n) => {
            let (a, b) = (mine[k], held[n].1);
            let gone = cond.filter(|x| x.0 == was.picks[k]).map_or((0.0, 0.0), |x| x.1);
            (b.0 - a.0 - gone.0, b.1 - a.1 - gone.1)
        }
        Change::Keep => was.change.as_ref().map_or((0.0, 0.0), pts),
    };
    let mut one: Vec<Change> = (0..held.len()).filter(|&n| held[n].1.0 > 0.0).map(Change::Add).collect();
    for k in 0..mine.len() {
        let better = |n: &usize| held[*n].1.0 > mine[k].0 && held[*n].1.1 > mine[k].1;
        one.extend((0..held.len()).filter(better).map(|n| Change::Better(k, n)));
    }
    if was.change.is_some() {
        one.push(Change::Keep);
    }
    let apart = |a: &Change, b: &Change| {
        let (pick, place) = (|c: &Change| match *c {
            Change::Add(n) | Change::Better(_, n) => Some(n),
            Change::Keep => None,
        }, |c: &Change| match *c {
            Change::Better(k, _) => Some(k),
            _ => None,
        });
        let keep = |c: &Change| matches!(c, Change::Keep);
        pick(a) != pick(b) && (place(a).is_none() || place(a) != place(b)) && !(keep(a) && keep(b))
    };
    // How many of the picks he named are in it, then how near the price it is.
    let asked = |cs: &[Change]| {
        cs.iter().filter(|c| matches!(c, Change::Add(n) | Change::Better(_, n) if r.named.contains(&held[*n].0))).count()
    };
    let read = |cs: &[Change]| {
        let more = cs.iter().filter(|c| matches!(c, Change::Add(_))).count();
        let sum = cs.iter().map(adds).fold((cost, worth), |a, b| (a.0 + b.0, a.1 + b.1));
        (was.picks.len() + more <= MOST_PICKS && fits(&sum)).then_some((cs.to_vec(), sum))
    };
    type Next = (Vec<Change>, (f64, f64));
    let best = |all: &mut dyn Iterator<Item = Next>| {
        all.min_by(|a, b| asked(&b.0).cmp(&asked(&a.0)).then(off(&a.1).same_cmp(&off(&b.1))))
    };
    let mut next = best(&mut one.iter().filter_map(|c| read(&[*c])));
    if next.as_ref().is_none_or(|x| off(&x.1) > SMALL_CHANGE * r.to) {
        let all = one.iter().enumerate().flat_map(|(k, a)| one[k + 1..].iter().map(move |b| (*a, *b)));
        let two = best(&mut all.filter(|(a, b)| apart(a, b)).filter_map(|(a, b)| read(&[a, b])));
        next = next.into_iter().chain(two).min_by(|a, b| off(&a.1).same_cmp(&off(&b.1)));
    }
    let (changes, (cost, worth)) = next?;
    let mut pk = Package { cost, worth, ..was.clone() };
    for c in changes {
        match c {
            Change::Add(n) => pk.picks.push(held[n].0),
            Change::Better(k, n) => {
                pk.cond = pk.cond.filter(|x| x.0 != was.picks[k]);
                pk.picks[k] = held[n].0;
            }
            Change::Keep => pk.change = None,
        }
    }
    Some(pk)
}

/// The picks a seller names that a buyer weighs one against another.
const NAMED: usize = 10;

/// What the buyer pays once his doctors found something new (`exam`, their
/// read `now`): the cheapest of several picks comes off; a single pick turns
/// into a later one, or one with more back, by what the new read takes off
/// him (`health_cut`). A man coming back stays in it. `None` when nothing
/// smaller is left that the seller takes (`lim.least`). Before, a pick that
/// was the whole price could only stay or go.
pub fn reread(
    w: &World,
    (buyer, seller): (usize, usize),
    i: usize,
    pk: &Package,
    now: f64,
    lim: &Limits,
) -> Option<Package> {
    let mut less = pk.clone();
    if pk.picks.len() > 1 {
        let on = |t: usize, k: usize| deals::pick_points(w, t, &pk.picks[k]);
        let k = (0..pk.picks.len()).min_by(|&a, &b| on(buyer, a).same_cmp(&on(buyer, b)))?;
        less.cost -= on(buyer, k);
        less.worth -= on(seller, k);
        let off = less.picks.remove(k);
        less.cond = pk.cond.filter(|c| c.0 != off);
    } else {
        let at = |t: usize| {
            let pts = |p: &Pick| deals::pick_points(w, t, p);
            pk.picks.iter().map(pts).sum::<f64>() - pk.change.as_ref().map_or(0.0, pts)
        };
        let (cost, worth) = (at(buyer), at(seller));
        // His price falls by what the new read takes off him.
        let keeps = (1.0 - health_cut(now)) / (1.0 - health_cut(doctors(w, buyer, i)));
        let rest = Limits { least: lim.least - (pk.worth - worth), top: 0.0, ..*lim };
        let p = few(w, (buyer, seller), cost - pk.cost * (1.0 - keeps), 0.98 * cost, &rest)?;
        less.cost += p.cost - cost;
        less.worth += p.worth - worth;
        (less.picks, less.change, less.cond) = (p.picks, p.change, None);
    }
    (less.worth >= lim.least).then_some(less)
}

/// A date a few days on, never past the deadline (offers on deadline day
/// come within hours).
pub fn days_on(w: &World, d: Date, n: i32) -> Date {
    let dl = w.dates.trade_deadline.date;
    if d >= dl { d } else { d.add(n).min(dl) }
}

/// A club's record this season (wins, losses, ties), once it has started.
pub fn record(w: &World, t: usize) -> Option<(u32, u32, u32)> {
    let s = w.nfl_season.as_ref().filter(|s| s.year == w.year && s.started && t < s.wins.len())?;
    Some((s.wins[t], s.losses[t], s.ties[t]))
}

/// The bonus you keep on this year's cap if you trade player `i` today.
pub fn kept_now(w: &World, i: usize) -> f64 {
    let june1 = super::after_june1(w, w.today);
    w.people[i]
        .pro
        .as_ref()
        .and_then(|c| c.contract.as_ref())
        .map_or(0.0, |k| super::trades::kept_bonus(k, w.year, june1).0)
}

/// How much player `i` would lift club `t` at his spot: his grade there
/// less its weakest man among its usual starters (him left out). 2+ is the
/// upgrade a buyer calls about.
pub fn upgrade(w: &World, t: usize, i: usize) -> f64 {
    let pos = w.people[i].player.position;
    let n = crate::league::depth_slots(pos).starters.max(1);
    let there = super::handshake::next_depth(w, t, pos);
    let worst = there.iter().filter(|&&j| j != i).take(n).map(|&j| super::grade(w, t, j)).fold(f64::MAX, f64::min);
    let worst = if worst == f64::MAX { 40.0 } else { worst };
    super::grade(w, t, i) - worst
}
