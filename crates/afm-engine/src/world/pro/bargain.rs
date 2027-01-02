//! The offer builder (the trade finder, TF1-TF20): one set of rules for
//! every trade, yours and the AI's (TF20). A buyer's top price is his own
//! value of the player (`trades::player_points`: his read, his chart, his
//! position's age curve, his race and his doctors). He aims below it by
//! how hard he bargains and how much the seller must sell (TF9, TF18), he
//! opens below his aim (TF7), and he pays in full packages: any number of
//! picks over three drafts, a player back the seller values more than he
//! does, a conditional pick, a later pick back with the man (TF5, TF6).
//!
//! The sizes are Claude's, proposed, not confirmed: the dealing styles'
//! spread, the bargaining share, the opener, the leverage weights, the
//! doctors' misread and the owner's sign-off odds.

use super::trades::knob;
use super::office::{Mode, Power};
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

/// What a buyer aims to pay without a rival pushing him, on his own chart:
/// the seller's walk-away plus the part of the gap he gives up.
pub fn aim(w: &World, buyer: usize, seller: usize, i: usize, top: f64) -> f64 {
    let r = super::trades::read_by(w, buyer, reservation(w, seller, i).max(0.0));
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
    /// What it costs the buyer on his chart, and is worth to the seller on his.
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
    /// The least the seller takes, on its own chart (0: no such line).
    pub least: f64,
    /// The most he is worth to the buyer, on its own chart (0: no such line).
    pub top: f64,
}

/// From a late fourth on (classic points) a price is counted out: the picks
/// come within 8% of it. For a cheaper man a pick 15% short of it does.
const COUNTED: f64 = 45.0;

/// The pick that goes back with a man is of a draft's last three rounds (98
/// of 102 real ones).
const CHANGE_ROUNDS: u32 = 3;

/// Picks that come to a price.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paid {
    pub picks: Vec<Pick>,
    /// The seller's later pick that goes back to the buyer.
    pub change: Option<Pick>,
    /// Points on the buyer's chart, and on the seller's.
    pub cost: f64,
    pub worth: f64,
}

/// What picks come to on club `t`'s chart, from its points for each, once a
/// pick of its trade partner's goes back. The best of them and the one back
/// are read as the one pick they come to: a fourth for a man and a sixth is a
/// late fourth to every GM. More picks are added up as his chart has them.
///
/// Before, the points of the pick back came off on each chart. On the flat
/// one a fourth less a sixth is 96, near a seventh's 84, so its GMs, two in
/// three, gave a fourth and took a sixth back for a man worth a seventh.
fn less_back(w: &World, t: usize, picks: &[f64], back: Option<f64>) -> f64 {
    use super::trades::{in_picks, read_by};
    let all: f64 = picks.iter().sum();
    let best = picks.iter().copied().fold(0.0, f64::max);
    back.map_or(all, |c| all - best + read_by(w, t, in_picks(w, t, best) - in_picks(w, t, c)))
}

/// The fewest picks with which a club pays a price: one that comes near it,
/// the next draft's or else the one's after; else the smallest better pick
/// that does with a late one of the seller's in the same draft back; else
/// two, one of them in the next draft. For a man worth a fourth or more
/// (`COUNTED`) the nearer of those last two. `None` when nothing that simple
/// comes to it: a star's price.
///
/// `aim`, and `most` it pays at the most, are prices in picks, so near is the
/// same thing to every GM: on the flat chart a sixth is a third more than a
/// seventh, 116 and 84, and it goes for two and a half times as much, 20 and
/// 8. The seller's least is on its own chart.
///
/// Real clubs, one man for picks from July to the deadline, 2016-2025 (277
/// trades, nflverse `trades.csv`): of 232 men worth less than a fourth 62%
/// went for one pick, 31% for one with a late one back (mostly a sixth for
/// him and a seventh) and 6% for two; of 45 worth more 31%, 13% and 56%.
/// Together 1.17 picks a man, 63% of them in the next draft, 33% in the one
/// after and 4% in the third. The sizes are proposed, not confirmed
/// (2026-12-25). Before, every price was made up of the biggest pick that fit
/// under it, then the next, up to five: 2.3 a man, a third of them in the
/// third draft, so buyers ran out of near picks and one paid for a backup
/// quarterback with a first two drafts on.
pub fn few(w: &World, (buyer, seller): (usize, usize), aim: f64, most: f64, lim: &Limits) -> Option<Paid> {
    // A pick, and its points on the buyer's chart and on the seller's.
    type Read = (Pick, f64, f64);
    let first = deals::first_draft(w);
    let years = lim.draft_only.map_or(vec![first, first + 1], |y| vec![y]);
    let read = |t: usize| -> Vec<Read> {
        deals::picks_of(w, t)
            .into_iter()
            .filter(|p| years.contains(&p.year))
            .map(|p| (p, deals::pick_points(w, buyer, &p), deals::pick_points(w, seller, &p)))
            .collect()
    };
    let paid = |picks: &[&Read], back: Option<&Read>| {
        let (costs, worths): (Vec<f64>, Vec<f64>) = picks.iter().map(|x| (x.1, x.2)).unzip();
        Paid {
            picks: picks.iter().map(|x| x.0).collect(),
            change: back.map(|x| x.0),
            cost: less_back(w, buyer, &costs, back.map(|x| x.1)),
            worth: less_back(w, seller, &worths, back.map(|x| x.2)),
        }
    };
    let counted = aim >= COUNTED;
    let floor = aim * if counted { 0.92 } else { 0.85 };
    let price = |p: &Paid| super::trades::in_picks(w, buyer, p.cost);
    let off = |p: &Paid| (price(p) - aim).abs();
    let nearest = |all: &mut dyn Iterator<Item = Paid>| {
        all.filter(|p| (floor..=most).contains(&price(p)) && p.worth >= lim.least)
            .min_by(|a, b| off(a).same_cmp(&off(b)))
    };
    let mut mine = read(buyer);
    mine.sort_by(|a, b| a.1.same_cmp(&b.1));
    let of = |y: i32| mine.iter().filter(move |x| x.0.year == y);
    let one = years.iter().find_map(|&y| nearest(&mut of(y).map(|x| paid(&[x], None))));
    if one.is_some() {
        return one;
    }
    let theirs = if lim.change { read(seller) } else { vec![] };
    let late = |p: &Pick| p.round + CHANGE_ROUNDS > crate::world::franchise::draft_rounds(p.year);
    let changed = years.iter().find_map(|&y| {
        let back = || theirs.iter().filter(|c| c.0.year == y && late(&c.0));
        of(y).find_map(|x| nearest(&mut back().filter(|c| c.1 < x.1).map(|c| paid(&[x], Some(c)))))
    });
    if changed.is_some() && !counted {
        return changed;
    }
    let pairs = mine.iter().enumerate().flat_map(|(k, a)| mine[k + 1..].iter().map(move |b| (a, b)));
    let soon = pairs.filter(|(a, b)| a.0.year == years[0] || b.0.year == years[0]);
    let two = nearest(&mut soon.map(|(a, b)| paid(&[a, b], None)));
    let near = match (changed, two) {
        (Some(a), Some(b)) => Some(if off(&a) <= off(&b) { a } else { b }),
        (a, b) => a.or(b),
    };
    if near.is_some() || knob("PT_ANY", 1.0) <= 0.0 {
        return near;
    }
    let between = |all: &mut dyn Iterator<Item = Paid>| {
        all.filter(|p| lim.top > 0.0 && p.cost <= lim.top && p.worth >= lim.least).min_by(|a, b| off(a).same_cmp(&off(b)))
    };
    let pairs = || mine.iter().enumerate().flat_map(|(k, a)| mine[k + 1..].iter().map(move |b| (a, b)));
    let soon = || pairs().filter(|(a, b)| a.0.year == years[0] || b.0.year == years[0]);
    let any = years
        .iter()
        .find_map(|&y| between(&mut of(y).map(|x| paid(&[x], None))))
        .or_else(|| between(&mut soon().map(|(a, b)| paid(&[a, b], None))));
    if any.is_some() {
        return any;
    }
    let all = &mine[..];
    let mut three = all.iter().enumerate().flat_map(move |(k, a)| {
        let rest = &all[k + 1..];
        rest.iter().enumerate().flat_map(move |(j, b)| rest[j + 1..].iter().map(move |c| (a, b, c)))
    });
    nearest(&mut three.by_ref().map(|(a, b, c)| paid(&[a, b, c], None)))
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

/// The buyer's package worth `value` on his own chart, built from what the
/// seller values most for what it costs him: a player back he values less
/// than the seller would at a spot the seller needs, priced at no less than
/// the rest of the league would pay (`trades::parting_price`), then his
/// picks, as few as come to the rest (`few`), or for a star, whom no two
/// picks pay for, the nearest draft's biggest that fits and the next, then a
/// condition for what's left.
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
                && super::trades::room_after(w, w.today, buyer, &[j], &[i]) >= -1.0
        };
        let mut best: Option<(usize, f64, f64)> = None;
        for &j in &w.clubs[buyer].roster {
            if j == i || !movable(w, buyer, j) {
                continue;
            }
            let pos = w.people[j].player.position;
            if pos.is_specialist() || crate::career::need(&w.nfl[seller], pos) < 1.0 {
                continue;
            }
            if money::capped(year) && !fits(j) {
                continue;
            }
            let read = |price: f64| super::trades::read_by(w, buyer, price);
            let own = super::trades::player_price(w, buyer, j) + sunk_bonus(w, j);
            if own < -20.0 || read(own) > 0.6 * value {
                continue;
            }
            // Worth a late pick more to the seller than he costs the buyer.
            let vs = super::trades::player_price(w, seller, j);
            if vs - own.max(0.0) < super::trades::LATE_PICK {
                continue;
            }
            // The buyer counts him at what the others would pay for him, and
            // the seller must want him at that price.
            let vb = super::trades::parting_price(w, buyer, seller, j);
            if read(vb) > 0.6 * value || vs < vb {
                continue;
            }
            if best.is_none_or(|b| vs - vb > b.2 - b.1) {
                best = Some((j, vb, vs));
            }
        }
        if let Some((j, vb, vs)) = best {
            pk.back.push(w.people[j].player.id);
            let costs = super::trades::read_by(w, buyer, vb.max(0.0));
            left -= costs;
            pk.cost += costs;
            pk.worth += super::trades::read_by(w, seller, vs);
        }
    }
    let mut avail: Vec<(Pick, f64)> = deals::picks_of(w, buyer)
        .into_iter()
        .filter(|p| lim.draft_only.is_none_or(|y| p.year == y))
        .map(|p| {
            let v = deals::pick_points(w, buyer, &p);
            (p, v)
        })
        .collect();
    avail.sort_by(|a, b| b.1.same_cmp(&a.1));
    // A man coming back can be the whole price.
    let owes = pk.back.is_empty()
        || left >= super::trades::read_by(w, buyer, super::trades::LATE_PICK)
        || pk.worth < lim.least;
    let rest = Limits { least: lim.least - pk.worth, ..lim };
    let price = super::trades::in_picks(w, buyer, left);
    let simple = if owes { few(w, (buyer, seller), price, 1.08 * price, &rest) } else { None };
    if let Some(p) = &simple {
        avail.retain(|x| !p.picks.contains(&x.0));
        left -= p.cost;
        pk.cost += p.cost;
        pk.worth += p.worth;
        pk.picks = p.picks.clone();
        pk.change = p.change;
    }
    while simple.is_none() && owes && pk.picks.len() < 5 {
        // The nearest draft with a pick that fits, its biggest (gap 3: a
        // seller asks for picks it can use soonest; real player trades
        // 2016-2025 paid 54% of their picks in the next draft, 38% in the
        // one after and 7% in the third, nflverse `trades.csv`; the biggest
        // fitting pick of any draft paid half of them in the third).
        let fits = |x: &(Pick, f64)| x.1 <= left * 1.08 && x.1 > 0.0;
        let Some(near) = avail.iter().filter(|x| fits(x)).map(|x| x.0.year).min() else { break };
        let Some(k) = avail.iter().position(|x| fits(x) && x.0.year == near) else { break };
        let (p, v) = avail.remove(k);
        left -= v;
        pk.cost += v;
        pk.worth += deals::pick_points(w, seller, &p);
        pk.picks.push(p);
        let smallest = avail.iter().map(|x| x.1).fold(f64::MAX, f64::min);
        if left < super::trades::LATE_PICK || left < 0.35 * smallest {
            break;
        }
    }
    // A condition on one of his later picks: what it's likely to become.
    if lim.cond && left > super::trades::LATE_PICK {
        let mut best: Option<(Pick, Condition, f64)> = None;
        for p in pk.picks.iter().filter(|p| p.round >= 2 && p.year > year && !p.comp) {
            let up = Pick { round: p.round - 1, ..*p };
            // The higher pick must still be theirs after this package goes out.
            if !avail.iter().any(|(held, _)| *held == up) {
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
            let up = Pick { round: p.round - 1, ..p };
            pk.worth += deals::met_chance(w, seller, i, c)
                * (deals::pick_points(w, seller, &up) - deals::pick_points(w, seller, &p));
        }
    }
    (!pk.picks.is_empty() || !pk.back.is_empty()).then_some(pk)
}

/// What a package for player `i` comes to for club `t`, by its own chart
/// and its own read of the players: the buyer's cost, what the seller gets
/// or how a rival GM who hears of it reads it.
pub fn priced(w: &World, t: usize, i: usize, pk: &Package) -> f64 {
    let pts = |p: &Pick| deals::pick_points(w, t, p);
    let picks = less_back(w, t, &pk.picks.iter().map(pts).collect::<Vec<_>>(), pk.change.as_ref().map(pts));
    let back: f64 = pk
        .back
        .iter()
        .filter_map(|&id| crate::world::front_office::index_of(w, id))
        .map(|j| super::trades::player_points(w, t, j).max(0.0))
        .sum();
    let cond = pk.cond.map_or(0.0, |(p, c)| {
        let up = Pick { round: p.round - 1, ..p };
        deals::met_chance(w, t, i, c) * (pts(&up) - pts(&p))
    });
    picks + back + cond
}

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
            less_back(w, t, &pk.picks.iter().map(pts).collect::<Vec<_>>(), pk.change.as_ref().map(pts))
        };
        let (cost, worth) = (at(buyer), at(seller));
        // His price falls by what the new read takes off him.
        let keeps = (1.0 - health_cut(now)) / (1.0 - health_cut(doctors(w, buyer, i)));
        let price = |points: f64| super::trades::in_picks(w, buyer, points);
        let rest = Limits { least: lim.least - (pk.worth - worth), ..*lim };
        let aim = price(cost) - price(pk.cost) * (1.0 - keeps);
        let p = few(w, (buyer, seller), aim, 0.98 * price(cost), &rest)?;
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
