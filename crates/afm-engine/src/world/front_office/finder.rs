//! The trade finder (TF1-TF19): shopping one of your players.
//! You set up the shop (quiet to the clubs you pick, or open to the
//! league; your asking price; a pay-down; leave to talk a new deal), the
//! clubs answer together at your next section or privately over a day or two, you
//! counter, play one bidder against another (truly or with a bluff), and an
//! accepted offer closes through the owners, his new deal and the
//! physical. Moving a bad contract and draft night run on the same rules.
//! Every price comes from the other GM's own value (`trades::player_price`)
//! and the shared offer builder (`pro::bargain`), the one the AI's trades
//! use (TF20).
//!
//! Sizes are Claude's, proposed, not confirmed: the days to answer and to
//! hold an offer, the leaks, the 60% floor, the counter's end chance, the
//! bluff's odds, the distrust and the open shop's sting.

use super::deals::{self, Pick, Proposal, Side};
use crate::calendar::{Date, Kind, Loudness};
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::pro::bargain::{self, Exam, Limits, Package};
use crate::world::pro::market::{self, Offer};
use crate::world::pro::{self, DeadWhy, handshake, money, price, trades};

/// Your asking price (TF3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ask {
    /// The best offers that come.
    #[default]
    Best,
    /// A pick in this round of the next draft (or better).
    Round(u32),
    /// A starter back and a pick: his worth to you.
    StarterAndPick,
}

/// Where a club stands in your shop.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum State {
    /// Still thinking: the answer comes by `due`.
    #[default]
    Waiting,
    /// An offer on the table until `until`.
    Offer,
    /// Not interested, with the reason.
    Passed(String),
    /// You let it lapse, or it expired.
    Lapsed,
    /// He dropped out (a rival's price beyond his top).
    Dropped,
    /// Talks ended (he walked, or you did).
    Ended(String),
    /// His offer won: it's closing, or done.
    Won,
}

/// One club in your shop.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Bid {
    pub club: usize,
    pub state: State,
    pub due: Date,
    pub until: Date,
    /// His top, his aim and his bid now, in picks (hidden: the
    /// screens show only the package and your staff's range).
    pub top: f64,
    pub aim: f64,
    pub bid: f64,
    pub package: Option<Package>,
    /// The offer hangs on a new deal with him (TF11).
    pub ext: Option<Offer>,
    /// 0-1: how much more haggling he takes.
    pub patience: f64,
    pub counters: u32,
    /// Their better offer, still open while `package` is the lower one you
    /// asked for.
    #[serde(default)]
    pub earlier: Option<Package>,
}

impl Bid {
    /// The best they have on the table.
    pub fn stood(&self) -> Option<&Package> {
        self.earlier.as_ref().or(self.package.as_ref())
    }
}

/// What you ask for in a counter. The talks start with all of their offer
/// ticked, and you add or take away from there.
#[derive(Clone, Debug, Default)]
pub struct Wanted {
    pub picks: Vec<Pick>,
    /// Their players in the deal (ids).
    pub back: Vec<u32>,
    /// Your later pick still goes with him (`Package::change`).
    pub change: bool,
}

impl Wanted {
    pub fn of(pk: &Package) -> Wanted {
        Wanted { picks: pk.picks.clone(), back: pk.back.clone(), change: pk.change.is_some() }
    }

    /// Ticked exactly as the package stands.
    pub fn is(&self, pk: &Package) -> bool {
        self.change == pk.change.is_some()
            && self.picks.len() == pk.picks.len()
            && self.back.len() == pk.back.len()
            && self.picks.iter().all(|p| pk.picks.contains(p))
            && self.back.iter().all(|id| pk.back.contains(id))
    }
}

/// A counter before it is sent.
#[derive(Clone, Debug)]
pub struct Draft {
    pub package: Package,
    /// What it costs them on their chart over the best they've offered.
    pub extra: f64,
    /// Less to you than the best they've offered: it is asked first
    /// (`big::said::tf_counter`).
    pub less: bool,
}

/// A line in the talks.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Line {
    pub date: Date,
    pub club: Option<usize>,
    pub text: String,
    /// Your own line (else theirs, or news).
    pub you: bool,
}

/// One step of the closing.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Step {
    pub what: String,
    pub due: Date,
    /// None: waiting; Some(true) done; Some(false) failed.
    pub done: Option<bool>,
}

/// An accepted offer on its way to the league office (TF11, TF15, TF16).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Closing {
    pub club: usize,
    pub package: Package,
    pub ext: Option<Offer>,
    /// The owners' sign-off (club, step), his new deal, the physical.
    pub owners: Vec<(usize, Step)>,
    pub deal: Option<Step>,
    pub physical: Step,
    /// The physical found something new: what the buyer offers now.
    pub revised: Option<Package>,
    /// How it ended: done, or why not.
    pub result: Option<String>,
    /// What it did to your cap, once done (his deal is theirs from then on).
    #[serde(default)]
    pub cap: Option<CapEffect>,
}

/// The shop around one of your players. Each man you shop has his own
/// (`TradeDesk::shops`), so several can be on offer at once.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Shop {
    pub player: u32,
    pub opened: Date,
    /// Open to the league (else quiet, to the clubs you picked).
    pub open: bool,
    pub ask: Ask,
    pub paydown: f64,
    /// Leave for the clubs to talk a new deal with his agent.
    pub agent: bool,
    pub bids: Vec<Bid>,
    pub log: Vec<Line>,
    pub closing: Option<Closing>,
    pub closed: bool,
    /// Word got out (quiet shops leak now and then).
    pub leaked: bool,
    /// World day and minute for one league-wide batch. Older shops and
    /// private calls keep the individual dates on their bids.
    #[serde(default)]
    pub replies_at: Option<(Date, u16)>,
    /// Opened between the deadline and the new league year: what comes of it
    /// waits for that year (`pro::handshake`), and the deadline behind it
    /// doesn't end it.
    #[serde(default)]
    pub later: bool,
}

/// Open requests use the next local section, even across midnight.
/// On deadline day everyone answers during the request itself.
pub fn reply_time(w: &World) -> Option<(Date, u16)> {
    (!last_day(w)).then(|| w.next_section_stop())
}

/// Deadline day before the hour strikes: everything happens at once.
pub fn last_day(w: &World) -> bool {
    w.today == w.dates.trade_deadline.date && deals::window_open(w)
}

pub(crate) fn offer_notice(name: &str, offers: usize) -> String {
    match offers {
        0 => format!("No club made an offer for {name}."),
        1 => format!("Trade finder received one offer for {name}."),
        n => format!("Trade finder received {n} offers for {name}."),
    }
}

/// The request you have for this man, open or closed.
pub fn shop(w: &World, id: u32) -> Option<&Shop> {
    w.front_office.trades.shops.iter().find(|s| s.player == id)
}

/// The requests still open, oldest first.
pub fn open_shops(w: &World) -> impl Iterator<Item = &Shop> {
    w.front_office.trades.shops.iter().filter(|s| !s.closed)
}

fn player(w: &World, id: u32) -> Result<(usize, usize, Shop), String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let s = shop(w, id).cloned().ok_or("You aren't shopping him.")?;
    let i = super::index_of(w, s.player).ok_or("He's gone.")?;
    Ok((me, i, s))
}

/// Writes a request back over the one you had for the same man.
fn put(w: &mut World, s: Shop) {
    match w.front_office.trades.shops.iter_mut().find(|x| x.player == s.player) {
        Some(x) => *x = s,
        None => w.front_office.trades.shops.push(s),
    }
}

fn open_ids(w: &World) -> Vec<u32> {
    open_shops(w).map(|s| s.player).collect()
}

fn line(s: &mut Shop, date: Date, club: Option<usize>, you: bool, text: String) {
    s.log.push(Line { date, club, text, you });
}

/// Your asking price in points on your chart (TF3): a round is the league's
/// usual pick of it.
pub fn ask_points(w: &World, me: usize, i: usize, ask: Ask) -> f64 {
    let year = deals::first_draft(w);
    match ask {
        Ask::Best => 0.0,
        Ask::Round(round) => {
            let teams = crate::world::franchise::active_teams_in(w, w.year);
            let n = teams.len().max(1) as f64;
            let worth = |&orig: &usize| trades::pick_value(w, me, &Pick { year, round, orig, comp: false });
            teams.iter().map(worth).sum::<f64>() / n
        }
        Ask::StarterAndPick => trades::player_price(w, me, i).max(0.0),
    }
}

/// Your asking price as club `t` reads it: a round you ask for is the
/// cheapest pick of it the club holds, so a good club's late first comes
/// sooner than the worst club's, and by how long its own GM can wait
/// (`trades::pick_value`).
fn ask_of(w: &World, me: usize, t: usize, i: usize, ask: Ask) -> f64 {
    let year = deals::first_draft(w);
    match ask {
        Ask::StarterAndPick => trades::player_price(w, me, i).max(0.0),
        Ask::Round(round) => deals::picks_of(w, t)
            .iter()
            .filter(|p| p.year == year && p.round == round && !p.comp)
            .map(|p| trades::pick_value(w, t, p))
            .min_by(f64::same_cmp)
            .unwrap_or_else(|| ask_points(w, t, i, ask)),
        Ask::Best => 0.0,
    }
}

/// The pay a pay-down covers (TF12): the share of what is still to come in
/// base salary in the league year the trade counts for.
pub fn paydown_amount(w: &World, i: usize, share: f64) -> f64 {
    let year = handshake::first_year(w);
    let weeks = pro::pay::weeks(w, w.today);
    let weeks = if year > w.year { (0, weeks.1) } else { weeks };
    let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
    k.map_or(0.0, |k| share * k.check_left(year, weeks.1) * (weeks.1 - weeks.0) as f64)
}

/// What he is worth to a club in picks on a new deal it would sign him to
/// (TF11): this season on his deal, then the new years at the new money.
fn ext_price(w: &World, t: usize, i: usize, o: &Offer) -> f64 {
    let year = handshake::first_year(w);
    let Some(k) = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()) else { return 0.0 };
    let pay = |y: i32| if y == year { k.to_come(year) } else { o.apy };
    // The new money he is sure of, paid out first.
    let sure = o.gtd * o.apy * o.years as f64;
    let owed = |y: i32| {
        let paid = o.apy * (y - year - 1).max(0) as f64;
        (sure - paid).max(0.0) + if y == year { k.guaranteed_in(y, w.today) } else { 0.0 }
    };
    price::on_new_deal(w, t, i, &price::Deal { last: year + o.years as i32, pay: &pay, owed: &owed })
}

/// The new deal a club would offer him to make the trade (TF11): only for
/// a man in the last year or two of his deal, two years or more, and never
/// on a rookie deal the rules still hold shut (`pro::reopen`).
fn ext_offer(w: &World, t: usize, i: usize) -> Option<Offer> {
    let k = w.people[i].pro.as_ref()?.contract.as_ref()?;
    if k.last_year() > handshake::first_year(w) + 1 || crate::world::pro::reopen::barred(w, k).is_some() {
        return None;
    }
    let id = market::ideal(w, i, w.today);
    let mut o = market::make_offer(w, t, i, &id, 40, 0.0, market::extension_start(w, i))?;
    o.years = o.years.max(2);
    o.apy = o.apy.min(market::worth(w, t, i).1);
    // The new bonus counts from the day he signs, beside the pay the club
    // takes on.
    let year = handshake::first_year(w);
    let adds = market::trade_extension_adds(w, i, &o, year);
    if adds > 0.0 && !trades::has_room(w, t, i, trades::taken_on(w, k) + adds) {
        return None;
    }
    Some(o)
}

/// A club's top price for him in picks (hidden), with a pay-down
/// counted and, with your leave, on the new deal it would sign him to when
/// that is worth a late pick more to it.
fn top_for(w: &World, me: usize, t: usize, i: usize, paydown: f64, agent: bool) -> (f64, Option<Offer>) {
    let relief = trades::money_price(w, paydown_amount(w, i, paydown));
    let top = |price: f64| {
        let gets = price + relief;
        gets - deals::margin(w, t, me, gets)
    };
    let plain = trades::player_price(w, t, i);
    if agent && let Some(o) = ext_offer(w, t, i) {
        let on_deal = ext_price(w, t, i, &o);
        if on_deal > plain + trades::LATE_PICK {
            return (top(on_deal), Some(o));
        }
    }
    (top(plain), None)
}

/// Why a club won't call back, if it won't (TF2, TF3, TF4).
fn passes(w: &World, me: usize, t: usize, i: usize, top: f64, ask: f64, paydown: f64) -> Option<String> {
    if deals::waives_not(w, i, me, t) {
        return Some("He won't waive his no-trade clause for them".into());
    }
    let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
    let owed = k.map_or(0.0, |k| trades::taken_on(w, k)) - paydown_amount(w, i, paydown);
    if !trades::has_room(w, t, i, owed) {
        let half = owed + paydown_amount(w, i, paydown) - paydown_amount(w, i, 0.5);
        return Some(if paydown < 0.5 && trades::has_room(w, t, i, half) {
            "Short of room: only with a pay-down".into()
        } else {
            "No cap room for him".into()
        });
    }
    if top <= 0.0 {
        return Some("Won't buy".into());
    }
    if top < 0.6 * ask {
        return Some("Below your ask: won't call back".into());
    }
    None
}

/// Your staff's read of one club for the setup (TF4): its need, cap room,
/// window and a range for what he'd fetch there. The club's top stays
/// hidden: the range is your staff's guess at where its offers land.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Read {
    pub club: usize,
    pub need: f64,
    pub room: f64,
    pub fits: bool,
    pub race: f64,
    pub mode: &'static str,
    pub low: f64,
    pub high: f64,
    pub pass: Option<String>,
}

pub fn reads(w: &World, id: u32, ask: Ask, paydown: f64, agent: bool) -> Result<Vec<Read>, String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    if w.people[i].pro.as_ref().and_then(|c| c.team) != Some(me) {
        return Err("He isn't yours to trade.".into());
    }
    let year = w.year;
    let mut out = Vec::new();
    for t in crate::world::franchise::active_teams_in(w, year) {
        if t == me {
            continue;
        }
        let (top, _) = top_for(w, me, t, i, paydown, agent);
        let pass = passes(w, me, t, i, top, ask_of(w, me, t, i, ask), paydown);
        let aim = bargain::aim(w, t, me, i, top.max(0.0));
        let open = bargain::opener(w, t, aim);
        // He pays in picks as he makes of them: what they are worth to you.
        let yours = |v: f64| match package(w, me, t, i, v, paydown, 0.0) {
            Some(pk) if pass.is_none() => pk.worth,
            _ => v,
        };
        let (open, aim) = (yours(open), yours(aim));
        let n1 = super::key_n(w, 0x7F01 ^ t as u64, id as u64 ^ year as u64);
        let n2 = super::key_n(w, 0x7F02 ^ t as u64, id as u64 ^ year as u64);
        let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
        let owed = k.map_or(0.0, |k| trades::taken_on(w, k)) - paydown_amount(w, i, paydown);
        let room = deals::room_for(w, t);
        out.push(Read {
            club: t,
            need: bargain::upgrade(w, t, i),
            room,
            fits: trades::has_room(w, t, i, owed),
            race: bargain::race(w, t),
            mode: match w.clubs[t].office.mode {
                pro::office::Mode::Contend => "Contending",
                pro::office::Mode::Rebuild => "Rebuilding",
                _ => "In the middle",
            },
            low: (open * (1.0 + 0.12 * n1)).min(aim * (1.0 + 0.12 * n2)).max(0.0),
            high: (open * (1.0 + 0.12 * n1)).max(aim * (1.0 + 0.12 * n2)).max(0.0),
            pass,
        });
    }
    out.sort_by(|a, b| b.high.same_cmp(&a.high));
    Ok(out)
}

/// What leverage the league knows about (TF9), for the setup's note.
pub fn leverage(w: &World, id: u32) -> Vec<&'static str> {
    let Some(me) = super::club(w) else { return vec![] };
    super::index_of(w, id).map_or(vec![], |i| bargain::leverage(w, me, i).1)
}

/// The player menu, roster picker and request use the same eligibility rules.
/// A no-trade clause is checked separately for each destination.
pub fn eligible(w: &World, i: usize) -> Result<(), &'static str> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let c = w.people[i].pro.as_ref().ok_or("Not a pro.")?;
    if c.team != Some(me) || c.contract.as_ref().is_none_or(|k| k.team != me || k.last_year() < w.year) {
        return Err("He isn't yours to trade.");
    }
    ready(w, i)
}

/// Whether a man at any club can go in a trade agreed today: not promised
/// elsewhere, on the active roster, healthy and under contract, the last
/// two by the day the trade counts (`pro::handshake`).
pub fn ready(w: &World, i: usize) -> Result<(), &'static str> {
    let c = w.people[i].pro.as_ref().ok_or("Not a pro.")?;
    if handshake::spoken(w, w.people[i].player.id) {
        return Err("He is already in a trade that waits for the new league year.");
    }
    if handshake::fit(w, i) {
        let year = handshake::first_year(w);
        if c.contract.as_ref().is_some_and(|k| k.last_year() < year) {
            return Err("His contract runs out before a trade could become official.");
        }
        return Ok(());
    }
    if c.out_weeks > 0 || c.status == pro::Status::Reserve {
        return Err(if deals::window_open(w) {
            "He's hurt, and no club trades for an injured player."
        } else {
            "He won't be healthy when a trade would become official."
        });
    }
    Err("He needs to be on your active roster.")
}

/// Why no request can go out for him now, if none can.
pub fn can_start(w: &World, i: usize) -> Result<(), String> {
    if shop(w, w.people[i].player.id).is_some_and(|s| !s.closed) {
        return Err(format!("Clubs are already answering about {}.", w.people[i].name));
    }
    eligible(w, i).map_err(String::from)
}

/// What club `t` comes to the shop with: why it passes, or the most he is
/// worth to it, what it aims to pay and its first bid.
#[allow(clippy::too_many_arguments)]
fn quote(w: &World, me: usize, t: usize, i: usize, open: bool, ask: Ask, paydown: f64, agent: bool) -> Bid {
    let (top, ext) = top_for(w, me, t, i, paydown, agent);
    let mut b = Bid { club: t, top, ext, patience: 1.0, ..Default::default() };
    if let Some(why) = passes(w, me, t, i, top, ask_of(w, me, t, i, ask), paydown) {
        b.state = State::Passed(why);
        return b;
    }
    // An open shop tells every buyer there's a market: each keeps less of
    // the gap for himself.
    let k = if open { 0.8 } else { 1.0 };
    let aim = bargain::aim(w, t, me, i, top);
    b.aim = top - (top - aim) * k;
    b.bid = bargain::opener(w, t, b.aim);
    b
}

/// Why a club that wants him makes no offer: what it holds comes nowhere near
/// what it would pay.
const NO_PICKS: &str = "Nothing that fits";

/// Every club's answer to an open shop around man `i` of club `me`, with
/// the package it would come with, whoever runs `me` (the tools' measure:
/// `offer_check`).
pub fn quotes(w: &World, me: usize, i: usize, agent: bool) -> Vec<Bid> {
    crate::world::franchise::active_teams_in(w, w.year)
        .into_iter()
        .filter(|&t| t != me)
        .map(|t| {
            let mut b = quote(w, me, t, i, true, Ask::Best, 0.0, agent);
            if b.state == State::Waiting {
                b.package = package(w, me, t, i, b.bid, 0.0, 0.0);
                if b.package.is_none() {
                    b.state = State::Passed(NO_PICKS.into());
                }
            }
            b
        })
        .collect()
}

/// Opens the shop (TF1, TF2). A quiet call leaks one time in
/// ten; an open shop is news, and he hears it (TF19). A man who asked for a
/// trade isn't hurt by it: an open shop is your yes to him.
pub fn start(
    w: &mut World,
    id: u32,
    open: bool,
    ask: Ask,
    clubs: Vec<usize>,
    paydown: f64,
    agent: bool,
) -> Result<(), String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    can_start(w, i)?;
    let paydown = clamp(paydown, 0.0, 0.5);
    let d = w.today;
    let deadline = last_day(w);
    let year = w.year;
    let targets: Vec<usize> = crate::world::franchise::active_teams_in(w, year)
        .into_iter()
        .filter(|&t| t != me && (open || clubs.contains(&t)))
        .collect();
    if targets.is_empty() {
        return Err("Pick the clubs to call.".into());
    }
    let replies_at = if open { reply_time(w) } else { None };
    let mut s = Shop {
        player: id,
        opened: d,
        open,
        ask,
        paydown,
        agent,
        bids: vec![],
        log: vec![],
        closing: None,
        closed: false,
        leaked: false,
        replies_at,
        later: !deals::window_open(w),
    };
    let name = w.people[i].name.clone();
    line(
        &mut s,
        d,
        None,
        true,
        if open {
            format!("You put word out that {name} is available.")
        } else {
            format!("Your calls go out about {name} to {} clubs.", targets.len())
        },
    );
    for t in targets {
        let mut b = quote(w, me, t, i, open, ask, paydown, agent);
        if b.state == State::Waiting {
            b.due = replies_at.map_or_else(
                || bargain::days_on(w, d, 1 + (super::key(w, 0x7F10 ^ t as u64, id as u64) < 0.5) as i32),
                |(due, _)| due,
            );
        }
        if !open && super::key(w, 0x7F11 ^ t as u64, id as u64 ^ d.0 as u64) < 0.1 {
            s.leaked = true;
        }
        s.bids.push(b);
    }
    if !s.bids.iter().any(|b| b.state == State::Waiting) {
        s.replies_at = None;
    }
    let who = pro::describe(w, i);
    let club = w.nfl[me].name;
    let asked = w.people[i].pro.as_ref().is_some_and(|c| c.wants_out);
    if open && asked {
        // Already allowed to look: nothing new to tell him.
        let _ = pro::asks::answer(w, id, true);
    }
    if open || s.leaked {
        if !asked {
            let loyal = market::goals(w, i).loyalty;
            let hit = if open { 0.15 + 0.3 * loyal } else { 0.1 + 0.2 * loyal };
            if let Some(c) = w.people[i].pro.as_mut() {
                c.trust = clamp(c.trust - hit, 0.0, 1.0);
            }
            let age = w.people[i].row_age();
            w.people[i].note(format!("Learned at {age} that the {club} were shopping him."));
        }
        let text = if open {
            format!("The {club} are taking calls on {who}.")
        } else {
            format!("Reports: the {club} have been quietly shopping {who}.")
        };
        market::post(w, d, Some(me), Some(i), Loudness::Medium, Kind::News, text.clone());
        line(&mut s, d, None, false, text);
    }
    // His new request replaces the last one; other men's stay. Closed ones
    // are kept a year.
    w.front_office.trades.shops.retain(|x| x.player != id && (!x.closed || d.0 - x.opened.0 < 365));
    w.front_office.trades.shops.push(s);
    super::note(w, format!("You started shopping {name}."), Some(id));
    if deadline {
        update(w, d, id, false, w.played);
    }
    Ok(())
}

/// A club's package for him at `value` to it, worth `least` or more to
/// you. A player back is only offered while both caps can take him;
/// without that room it is picks.
fn package(w: &World, me: usize, club: usize, i: usize, value: f64, paydown: f64, least: f64) -> Option<Package> {
    let lim = Limits { back: true, draft_only: None, cond: true, change: true, least, top: 0.0 };
    let made = |lim: Limits| bargain::build(w, club, me, i, value, lim).filter(|pk| pk.worth >= least);
    let pk = made(lim)?;
    if pk.back.is_empty() || league_ok(w, me, club, i, &pk, paydown).is_ok() {
        return Some(pk);
    }
    made(Limits { back: false, ..lim })
}

/// What a club offers once it moves up from its offer `was`
/// (`bargain::raise`), when both caps still take it; `None` when it has
/// nothing to add.
fn raised(
    w: &World,
    me: usize,
    i: usize,
    paydown: f64,
    (club, was): (usize, &Package),
    to: bargain::Raise,
) -> Option<Package> {
    let pk = bargain::raise(w, (club, me), i, was, to)?;
    (pk.back.is_empty() || league_ok(w, me, club, i, &pk, paydown).is_ok()).then_some(pk)
}

/// What is left of an offer a club can't make as it stood: the picks it still
/// owns, the man who is still there and healthy, your late pick if you still
/// have it.
fn remains(w: &World, me: usize, club: usize, pk: &Package) -> Package {
    let mut left = pk.clone();
    left.picks.retain(|p| deals::owns(w, club, p));
    left.back.retain(|&id| super::index_of(w, id).is_some_and(|j| bargain::movable(w, club, j)));
    left.change = pk.change.filter(|p| deals::owns(w, me, p));
    let up = |p: &Pick| Pick { round: p.round - 1, ..*p };
    left.cond = pk.cond.filter(|(p, _)| left.picks.contains(p) && deals::owns(w, club, &up(p)));
    left
}

/// A club asked for more that has nothing better to give.
const STANDS: &str = "\"That's the best we can put together. Our offer stands.\"";

/// The league's check of a package, with your pay-down off his salary.
fn league_ok(w: &World, me: usize, club: usize, i: usize, pk: &Package, paydown: f64) -> Result<(), String> {
    let p = proposal(club, w.people[i].player.id, pk);
    let at = super::indices(w, &[&p.give.players[..], &p.get.players[..]].concat());
    deals::check_paid(w, me, &p, &at, Some((i, paydown)))
}

/// Whether a club can still make the offer it made (`remains`).
fn stands(w: &World, me: usize, club: usize, pk: &Package) -> bool {
    remains(w, me, club, pk) == *pk
}

/// The clock also visits the batch minute when it falls outside office hours.
pub(crate) fn step(w: &mut World, d: Date, minute: u16) {
    for id in open_ids(w) {
        if shop(w, id).is_some_and(|s| s.replies_at == Some((d, minute))) {
            update(w, d, id, true, minute);
        }
        if (d, minute) == deals::deadline(w) {
            update(w, d, id, false, minute + 1);
        }
    }
}

/// The shops' day: private answers come in, offers lapse, closings move on.
pub(crate) fn day(w: &mut World, d: Date) {
    for id in open_ids(w) {
        update(w, d, id, false, w.played);
    }
}

/// `now` is the first day minute not played yet: past the deadline's own
/// minute, every offer is off and a deal that isn't done falls through.
fn update(w: &mut World, d: Date, id: u32, batch: bool, now: u16) {
    let Ok((me, i, mut s)) = player(w, id) else { return };
    if s.closed {
        return;
    }
    // Office hours can fall between sending the request and its section.
    if !batch && s.replies_at.is_some_and(|(due, _)| d <= due) {
        return;
    }
    s.replies_at = None;
    // The new league year is here: from now on its own deadline counts.
    s.later &= !deals::window_open(w);
    let last = d == w.dates.trade_deadline.date && !s.later;
    let over = !s.later && (d, now) > deals::deadline(w);
    if over && let Some(c) = s.closing.clone().filter(|c| c.result.is_none()) {
        let why = "The trade deadline passed before the deal was done.".to_string();
        line(&mut s, d, Some(c.club), false, why.clone());
        fell_through(w, d, i, s, c, why);
        let Ok(x) = player(w, id) else { return };
        s = x.2;
    }
    let gone = eligible(w, i).err();
    if (over || gone.is_some()) && s.closing.as_ref().is_none_or(|c| c.result.is_some()) {
        for b in s.bids.iter_mut().filter(|b| matches!(b.state, State::Offer | State::Waiting)) {
            b.state = State::Lapsed;
        }
        s.closed = true;
        let why = if over { "The trade deadline passed." } else { gone.unwrap_or_default() };
        line(&mut s, d, None, false, format!("Every offer is off. {why}"));
        put(w, s);
        return;
    }
    let mut news = Vec::new();
    let mut replies = 0;
    let mut changed = 0;
    for k in 0..s.bids.len() {
        let b = s.bids[k].clone();
        match b.state {
            State::Waiting if b.due <= d => {
                replies += 1;
                let t = b.club;
                match package(w, me, t, i, b.bid, s.paydown, 0.0) {
                    Some(pk) => {
                        let hold =
                            if last { 0 } else { 2 + (super::key(w, 0x7F12 ^ t as u64, d.0 as u64) < 0.5) as i32 };
                        let bb = &mut s.bids[k];
                        bb.bid = pk.cost;
                        bb.until = bargain::days_on(w, d, hold);
                        bb.package = Some(pk.clone());
                        bb.state = State::Offer;
                        let deal = if b.ext.is_some() { ", if he signs a new deal with them" } else { "" };
                        news.push((t, format!("The {} offer {}{deal}.", w.nfl[t].name, package_words(w, &pk, t))));
                    }
                    None => {
                        s.bids[k].state = State::Passed(NO_PICKS.into());
                        news.push((t, format!("The {} pass.", w.nfl[t].name)));
                    }
                }
            }
            State::Offer if b.until < d => {
                s.bids[k].state = State::Lapsed;
                news.push((b.club, format!("The {} offer lapsed.", w.nfl[b.club].name)));
            }
            // The league moves on while you think: a pick or a man in the
            // offer can go elsewhere, and their cap room can go too.
            State::Offer => {
                let name = w.nfl[b.club].name;
                if b.earlier.as_ref().is_some_and(|pk| !stands(w, me, b.club, pk)) {
                    s.bids[k].earlier = None;
                }
                if let Some(why) = passes(w, me, b.club, i, b.top, 0.0, s.paydown) {
                    changed += 1;
                    news.push((b.club, format!("The {name} take their offer back. {why}.")));
                    s.bids[k].state = State::Ended(why);
                } else if let Some(was) = b.package.as_ref().filter(|pk| !stands(w, me, b.club, pk)) {
                    changed += 1;
                    let kept = s.bids[k].earlier.take();
                    // What is still there stays in it, and a pick or two make
                    // up for what has gone.
                    let left = remains(w, me, b.club, was);
                    let to = bargain::Raise { to: b.bid, top: b.top, ..Default::default() };
                    let pk = raised(w, me, i, s.paydown, (b.club, &left), to)
                        .or_else(|| package(w, me, b.club, i, b.bid, s.paydown, 0.0))
                        .or(kept.clone());
                    s.bids[k].earlier = kept.filter(|e| pk.as_ref().is_some_and(|pk| e.worth > pk.worth));
                    if let Some(pk) = &pk {
                        let words = package_words(w, pk, b.club);
                        news.push((
                            b.club,
                            format!("The {name} can't make that offer anymore. They now offer {words}."),
                        ));
                    } else {
                        news.push((b.club, format!("The {name} take their offer back.")));
                        s.bids[k].state = State::Ended("They can't make that offer anymore".into());
                    }
                    s.bids[k].bid = pk.as_ref().map_or(b.bid, |pk| pk.cost);
                    s.bids[k].package = pk.or(b.package);
                }
            }
            _ => {}
        }
    }
    let any = !news.is_empty();
    for (t, text) in news {
        line(&mut s, d, Some(t), false, text);
    }
    if any {
        let name = w.people[i].name.clone();
        let text = if replies > 0 && s.open && s.bids.iter().all(|b| b.state != State::Waiting) {
            offer_notice(&name, s.bids.iter().filter(|b| b.state == State::Offer).count())
        } else if replies > 0 {
            format!("Clubs have answered about {name} in Trade finder.")
        } else if changed > 0 {
            format!("Trade offers for {name} have changed in Trade finder.")
        } else {
            format!("Trade offers for {name} have expired.")
        };
        super::tell_about(w, d, text, false, &[i]);
    }
    put(w, s);
    closing_day(w, d, id);
}

/// Picks and players in words.
/// `from` is the club giving them: its own picks read "its".
pub fn package_words(w: &World, pk: &Package, from: usize) -> String {
    let mut v: Vec<String> = pk
        .back
        .iter()
        .filter_map(|&id| super::index_of(w, id))
        .map(|j| format!("{} ({})", w.people[j].name, w.people[j].player.position.name()))
        .collect();
    for p in &pk.picks {
        let c =
            pk.cond.filter(|c| c.0 == *p).map_or(String::new(), |(_, c)| format!(" (a round higher {})", c.words()));
        let pick = if p.orig == from && !p.comp {
            format!("their {} {}-round pick", p.year, deals::round_word(p.round))
        } else {
            deals::pick_words(w, p)
        };
        v.push(format!("{pick}{c}"));
    }
    let list = match v.len() {
        0 => "nothing".into(),
        1 => v[0].clone(),
        _ => {
            let last = v.pop().unwrap();
            format!("{} and {last}", v.join(", "))
        }
    };
    // Your later pick that goes with him.
    pk.change.map_or(list.clone(), |p| {
        let mine = if super::club(w) == Some(p.orig) && !p.comp {
            format!("your {} {}-round pick", p.year, deals::round_word(p.round))
        } else {
            deals::pick_words(w, &p)
        };
        format!("{list} for him and {mine}")
    })
}

fn bid_at(s: &Shop, club: usize) -> Result<usize, String> {
    s.bids.iter().position(|b| b.club == club).ok_or_else(|| "That club isn't in your shop.".into())
}

/// What a counter asking for `want` comes to, without sending it. It is
/// priced as a change to the best they've offered, so asking for that offer,
/// or less of it, never costs them more than they already said.
pub fn draft(w: &World, id: u32, club: usize, want: &Wanted) -> Result<Draft, String> {
    let (me, i, s) = player(w, id)?;
    let b = &s.bids[bid_at(&s, club)?];
    let (Some(now), Some(stood), State::Offer) = (&b.package, b.stood(), &b.state) else {
        return Err("There's no offer from them to counter.".into());
    };
    if want.is(now) {
        return Ok(Draft { package: now.clone(), extra: 0.0, less: false });
    }
    if want.is(stood) {
        return Ok(Draft { package: stood.clone(), extra: 0.0, less: false });
    }
    let theirs = deals::picks_of(w, club);
    if want.picks.iter().enumerate().any(|(k, p)| !theirs.contains(p) || want.picks[..k].contains(p)) {
        return Err("They don't own one of those picks.".into());
    }
    let offered = |id: &u32| now.back.contains(id) || stood.back.contains(id);
    if want.back.iter().enumerate().any(|(k, id)| !offered(id) || want.back[..k].contains(id)) {
        return Err("That player isn't in their offer.".into());
    }
    if want.picks.is_empty() && want.back.is_empty() {
        return Err("Tick at least one pick or player, or walk away.".into());
    }
    let mut pk = stood.clone();
    pk.picks = want.picks.clone();
    pk.back = want.back.clone();
    // Your pick goes back only against a pick of theirs.
    pk.change = now.change.or(stood.change).filter(|_| want.change && !want.picks.is_empty());
    pk.cond = now.cond.or(stood.cond).filter(|c| want.picks.contains(&c.0));
    let read = |pk: &Package| bargain::tally(w, (club, me), i, pk);
    let (was, now) = (read(stood), read(&pk));
    let extra = now.0 - was.0;
    pk.cost = stood.cost + extra;
    pk.worth = stood.worth + now.1 - was.1;
    let less = pk.worth < stood.worth - 0.5;
    Ok(Draft { package: pk, extra, less })
}

/// You counter (TF7): with their offer as you changed it, or for more
/// (`None`, or their offer ticked as it is). Less of it, or a price within
/// his aim, is a yes unless you add a pick he keeps for a star
/// (`deals::puts_up`); past it, each counter can end the talks (10-35%, by his
/// patience and the gap), else he moves up. A counter never takes their
/// better offer away: ask for less and it stays open beside the new one.
pub fn counter(w: &mut World, id: u32, club: usize, want: Option<&Wanted>) -> Result<String, String> {
    let (me, i, mut s) = player(w, id)?;
    let k = bid_at(&s, club)?;
    let b = s.bids[k].clone();
    let (Some(now), Some(stood), State::Offer) = (b.package.clone(), b.stood().cloned(), &b.state) else {
        return Err("There's no offer from them to counter.".into());
    };
    let want = want.filter(|x| !x.is(&now));
    let c = want.map(|x| draft(w, id, club, x)).transpose()?;
    let d = w.today;
    let ask_words = c.as_ref().map_or_else(|| "more".to_string(), |c| package_words(w, &c.package, club));
    line(&mut s, d, Some(club), true, format!("You ask the {} for {ask_words}.", w.nfl[club].name));
    let asked = c.as_ref().map_or(b.bid * 1.2, |c| b.bid + c.extra);
    let haggle = bargain::style(w, club).haggle;
    let tires = 0.15 + 0.2 * haggle;
    let words = |pk: &Package| package_words(w, pk, club);
    // A pick you add that he keeps for a star.
    let adds = c.iter().flat_map(|c| &c.package.picks).filter(|p| !stood.picks.contains(p));
    let kept = adds.filter(|p| !deals::puts_up(w, p, asked)).map(|p| p.round).min();
    let mut bb = b.clone();
    let reply = if want.is_some_and(|x| x.is(&stood)) {
        bb.package = bb.earlier.take();
        format!("\"That offer's still there: {}.\"", words(&stood))
    } else if let Some(c) = c.as_ref().filter(|c| kept.is_none() && (c.extra <= 0.0 || asked <= b.aim)) {
        bb.counters += 1;
        bb.bid = b.bid.max(asked);
        bb.earlier = c.less.then(|| stood.clone());
        bb.package = Some(c.package.clone());
        let also = if c.less { " The other offer is still open too." } else { "" };
        format!("\"We can do that: {}.{also}\"", words(&c.package))
    } else {
        let far = asked > b.aim;
        let gap = clamp((asked - b.aim) / b.aim.max(1.0), 0.0, 1.0);
        let end = 0.10 + 0.25 * clamp(0.5 * haggle + 0.5 * gap, 0.0, 1.0);
        let roll = super::key(w, 0x7F20 ^ club as u64, (b.counters as u64) << 32 | d.0 as u64);
        bb.counters += 1;
        if far && (roll < end || b.patience <= 0.0) {
            bb.state = State::Ended("He ended the talks".into());
            "\"We're too far apart. We'll pass.\"".into()
        } else {
            // He moves up from the best he has offered, with as many of the
            // picks you named as he can.
            let to = if far { b.bid + (b.aim - b.bid).max(0.0) * 0.6 } else { asked };
            let named = want.map_or(&[][..], |x| &x.picks);
            let to = bargain::Raise { to, top: b.top, named, over: 0.0 };
            let up = raised(w, me, i, s.paydown, (club, &stood), to);
            if far {
                bb.until = bargain::days_on(w, d, 1).max(bb.until);
            }
            if far || up.is_none() {
                bb.patience = (bb.patience - tires).max(0.0);
            }
            let keeps = kept.map(|r| format!("We don't put a future {}-round pick in for him.", deals::round_word(r)));
            let reply = match (&up, keeps) {
                (Some(pk), Some(why)) => format!("\"{why} We'd go to {}.\"", words(pk)),
                (None, Some(why)) => format!("\"{why} Our offer stands.\""),
                (Some(pk), None) if far => format!("\"The best we can do is {}.\"", words(pk)),
                (Some(pk), None) => format!("\"We can do that: {}.\"", words(pk)),
                (None, None) => STANDS.into(),
            };
            bb.bid = up.as_ref().map_or(b.bid, |pk| pk.cost);
            bb.package = Some(up.unwrap_or(stood));
            bb.earlier = None;
            reply
        }
    };
    s.bids[k] = bb;
    line(&mut s, d, Some(club), false, reply.clone());
    put(w, s);
    Ok(reply)
}

/// Saves from before a counter kept their better offer: one for less replaced
/// it. Where a club said yes to a counter and what it offers now is worth less
/// to you than the offer it opened with, that offer is open again while its
/// days run, also where the talks ended over asking for it back.
pub(crate) fn after_load(w: &mut World) {
    for id in open_ids(w) {
        reopen(w, id);
    }
}

fn reopen(w: &mut World, id: u32) {
    let Ok((me, i, mut s)) = player(w, id) else { return };
    if s.closed || s.closing.as_ref().is_some_and(|c| c.result.is_none()) {
        return;
    }
    let today = w.today;
    let mut back = false;
    for k in 0..s.bids.len() {
        let b = &s.bids[k];
        let ended = matches!(&b.state, State::Ended(why) if why == "He ended the talks");
        let yes = |l: &Line| l.club == Some(b.club) && !l.you && l.text.starts_with("\"We can do that");
        if !(b.state == State::Offer || ended) || b.earlier.is_some() || b.until < today || !s.log.iter().any(yes) {
            continue;
        }
        let value = bargain::opener(w, b.club, b.aim);
        let Some(first) = package(w, me, b.club, i, value, s.paydown, 0.0) else { continue };
        if first.worth <= b.package.as_ref().map_or(0.0, |p| p.worth) + 0.5 {
            continue;
        }
        let bb = &mut s.bids[k];
        bb.bid = bb.bid.max(value);
        if ended {
            bb.state = State::Offer;
            bb.package = Some(first);
        } else {
            bb.earlier = Some(first);
        }
        back = true;
    }
    if back {
        put(w, s);
    }
}

/// How likely a GM believes a rival offers more (TF8): a rival with a
/// need at the spot, the room and a reason to win now is believable; a
/// sharp GM doubts more.
pub fn believable(w: &World, club: usize, rival: usize, i: usize) -> f64 {
    let need = clamp(bargain::upgrade(w, rival, i) / 8.0, 0.0, 1.0);
    let owed = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).map_or(0.0, |k| trades::taken_on(w, k));
    let cap = if trades::has_room(w, rival, i, owed) { 1.0 } else { 0.25 };
    let window = if w.clubs[rival].office.mode == pro::office::Mode::Rebuild { 0.3 } else { 1.0 };
    let skill = w.clubs[club].office.gm.skill;
    clamp(0.1 + 0.55 * need * cap * window - 0.15 * (skill - 10.0) / 10.0, 0.02, 0.9)
}

/// The rival's standing offer as the GM of `club` prices it, when that is
/// at least his own (TF8). Each GM makes his own of the picks (how
/// long he can wait, how many his club has left), so both packages are read
/// as he does, whatever they cost the club that offers them.
pub fn better_offer(w: &World, s: &Shop, i: usize, club: usize, rival: usize) -> Option<f64> {
    let read = |t: usize| {
        let b = s.bids.iter().find(|b| b.club == t && b.state == State::Offer)?;
        Some(bargain::priced(w, club, i, b.stood()?))
    };
    let (his, theirs) = (read(club)?, read(rival)?);
    (theirs >= his).then_some(theirs)
}

/// You tell a bidder a rival offers more (TF8). The truth makes him raise
/// or drop out; a bluff he believes does the same; a bluff he catches
/// costs his trust for a year and his patience now.
pub fn rival(w: &mut World, id: u32, club: usize, rival: usize, bluff: bool) -> Result<String, String> {
    let (me, i, mut s) = player(w, id)?;
    let k = bid_at(&s, club)?;
    let b = s.bids[k].clone();
    if b.state != State::Offer {
        return Err("There's no offer from them to play against.".into());
    }
    if rival == club || rival == me || rival >= w.nfl.len() {
        return Err("Pick another club.".into());
    }
    let d = w.today;
    let true_offer = better_offer(w, &s, i, club, rival);
    if !bluff && true_offer.is_none() {
        return Err("They don't offer more. That would be a bluff.".into());
    }
    let claim = true_offer.filter(|_| !bluff).unwrap_or(b.bid * 1.2);
    line(
        &mut s,
        d,
        Some(club),
        true,
        format!("You tell the {} the {} offer more.", w.nfl[club].name, w.nfl[rival].name),
    );
    let believed =
        !bluff || super::key(w, 0x7F30 ^ club as u64, rival as u64 ^ (d.0 as u64) << 8) < believable(w, club, rival, i);
    let reply = if !believed {
        w.front_office.trades.distrust.retain(|x| x.0 != club);
        w.front_office.trades.distrust.push((club, d.add(365)));
        let bb = &mut s.bids[k];
        bb.patience -= 0.3;
        if bb.patience <= 0.0 {
            bb.state = State::Ended("He caught your bluff".into());
            "\"I don't believe you. We're done here.\"".to_string()
        } else {
            "\"I don't buy that. Our offer stands.\"".to_string()
        }
    } else if claim > b.top {
        s.bids[k].state = State::Dropped;
        "\"Then take theirs. We won't go that high.\"".to_string()
    } else {
        let aim = b.aim.max((claim * 1.03).min(b.top));
        // What he comes with has to beat it.
        let to = bargain::Raise { to: aim, over: claim, top: b.top, named: &[] };
        let pk = b.stood().and_then(|was| raised(w, me, i, s.paydown, (club, was), to));
        let bb = &mut s.bids[k];
        bb.aim = aim;
        bb.until = bargain::days_on(w, d, 1).max(bb.until);
        pk.map_or(STANDS.into(), |pk| {
            let words = package_words(w, &pk, club);
            bb.bid = pk.cost;
            bb.package = Some(pk);
            bb.earlier = None;
            format!("\"All right. We'll go to {words}.\"")
        })
    };
    line(&mut s, d, Some(club), false, reply.clone());
    put(w, s);
    Ok(reply)
}

/// You let an offer lapse, walk away from a club, or close the shop.
pub fn lapse(w: &mut World, id: u32, club: usize, walk: bool) -> Result<(), String> {
    let (_, _, mut s) = player(w, id)?;
    let k = bid_at(&s, club)?;
    if !matches!(s.bids[k].state, State::Offer | State::Waiting) {
        return Err("There's no offer from them to turn down.".into());
    }
    let d = w.today;
    s.bids[k].state = if walk { State::Ended("You walked away".into()) } else { State::Lapsed };
    let verb = if walk { "walk away from" } else { "let lapse" };
    line(&mut s, d, Some(club), true, format!("You {verb} the {} offer.", w.nfl[club].name));
    put(w, s);
    Ok(())
}

pub fn close(w: &mut World, id: u32) -> Result<(), String> {
    let (_, _, mut s) = player(w, id)?;
    if s.closing.as_ref().is_some_and(|c| c.result.is_none()) {
        return Err("A deal is closing: wait for it, or walk away from it first.".into());
    }
    let d = w.today;
    for b in s.bids.iter_mut().filter(|b| matches!(b.state, State::Offer | State::Waiting)) {
        b.state = State::Lapsed;
    }
    s.closed = true;
    s.replies_at = None;
    line(&mut s, d, None, true, "You closed the shop.".into());
    put(w, s);
    Ok(())
}

/// You accept an offer (TF16, TF11, TF15): the owners sign off on a
/// blockbuster, his agent and the club agree a new deal if it hangs on
/// one, and the buyer's doctors examine him. Each takes a day; on
/// deadline day they all happen at once.
pub fn accept(w: &mut World, id: u32, club: usize) -> Result<(), String> {
    let (me, i, mut s) = player(w, id)?;
    if s.closing.as_ref().is_some_and(|c| c.result.is_none()) {
        return Err("A deal is already closing.".into());
    }
    let k = bid_at(&s, club)?;
    let b = s.bids[k].clone();
    let Some(pk) = b.package.clone().filter(|_| b.state == State::Offer) else {
        return Err("There's no offer from them to accept.".into());
    };
    // Both caps and the rules now, not after a day of closing.
    eligible(w, i)?;
    league_ok(w, me, club, i, &pk, s.paydown)?;
    let d = w.today;
    let deadline = last_day(w);
    let next = if deadline { d } else { d.add(1) };
    let mut owners = Vec::new();
    if bargain::blockbuster(w, i, &pk.picks) {
        for t in [club, me] {
            if w.clubs[t].office.power == pro::office::Power::Owner {
                owners
                    .push((t, Step { what: format!("The {} owner signs off", w.nfl[t].name), due: next, done: None }));
            }
        }
    }
    let deal = b.ext.map(|_| Step { what: "His new deal with them".into(), due: next, done: None });
    let physical = Step { what: "The physical".into(), due: if deadline { d } else { d.add(1).max(next) }, done: None };
    s.bids[k].state = State::Won;
    line(&mut s, d, Some(club), true, format!("You accept the {} offer.", w.nfl[club].name));
    s.closing =
        Some(Closing { club, package: pk, ext: b.ext, owners, deal, physical, revised: None, result: None, cap: None });
    put(w, s);
    closing_day(w, d, id);
    Ok(())
}

/// Barred for a stretch, your front office answers what the shop can't wait
/// for: the buyer's new terms after a physical, and offers on their last day.
/// It takes the best one if it meets what the club asks, as an AI seller would.
pub(crate) fn answer_for_you(w: &mut World) {
    for id in open_ids(w) {
        answer_shop(w, id);
    }
}

fn answer_shop(w: &mut World, id: u32) {
    let Ok((me, i, s)) = player(w, id) else { return };
    if let Some(pk) = s.closing.as_ref().filter(|c| c.result.is_none()).and_then(|c| c.revised.clone()) {
        let yes = trades::would_sell(w, me, i, &pk);
        let _ = revised(w, id, yes);
        return;
    }
    let today = w.today;
    let offers: Vec<&Bid> = s.bids.iter().filter(|b| b.state == State::Offer).collect();
    if s.closing.as_ref().is_some_and(|c| c.result.is_none()) || !offers.iter().any(|b| b.until <= today) {
        return;
    }
    let best = offers
        .iter()
        .filter_map(|b| b.stood().map(|pk| (b.club, pk)))
        .filter(|(_, pk)| trades::would_sell(w, me, i, pk))
        .max_by(|a, b| bargain::priced(w, me, i, a.1).same_cmp(&bargain::priced(w, me, i, b.1)).then(b.0.cmp(&a.0)))
        .map(|(club, _)| club);
    if let Some(club) = best {
        let name = w.people[i].name.clone();
        let buyer = w.nfl[club].name;
        let earlier = w.front_office.trades.shops.iter_mut().find(|s| s.player == id);
        if let Some(bid) = earlier.and_then(|s| s.bids.iter_mut().find(|b| b.club == club))
            && bid.earlier.is_some()
        {
            bid.package = bid.earlier.take();
        }
        if accept(w, id, club).is_ok() {
            let door = super::report::Door::to("fo_finder", "See your trade talks");
            let why = "their offer met what the club asks and was about to lapse".to_string();
            super::report::club(
                w,
                me,
                super::Duty::Trades,
                Some(i),
                format!("Took the {buyer}'s offer for {name}"),
                why,
                door,
            );
        }
    }
}

fn closing_day(w: &mut World, d: Date, id: u32) {
    let Ok((me, i, mut s)) = player(w, id) else { return };
    let Some(mut c) = s.closing.clone().filter(|c| c.result.is_none() && c.revised.is_none()) else { return };
    let mut fail: Option<String> = None;
    for (t, st) in c.owners.iter_mut() {
        if st.done.is_none() && st.due <= d {
            let ok = bargain::owner_yes(w, *t, *t != me, w.people[i].player.id as u64 ^ c.club as u64).unwrap_or(true);
            st.done = Some(ok);
            if !ok {
                fail = Some(format!("The {} owner said no.", w.nfl[*t].name));
            }
        }
    }
    if let (Some(st), Some(o)) = (c.deal.as_mut(), c.ext)
        && st.done.is_none()
        && st.due <= d
    {
        let id = market::ideal(w, i, d);
        let ok = market::score(w, i, &o, &id, Some(c.club)) >= 0.82;
        st.done = Some(ok);
        if !ok {
            fail = fail.or(Some("He and the club couldn't agree a new deal.".into()));
        }
    }
    let ready = c.owners.iter().all(|x| x.1.done == Some(true)) && c.deal.as_ref().is_none_or(|x| x.done == Some(true));
    if fail.is_none() && ready && c.physical.done.is_none() && c.physical.due <= d {
        let (verdict, now) = bargain::exam(w, c.club, i, d.0 as u64 ^ 0x7F40);
        // A man back for him and no pick: nothing they could take off.
        let less = (verdict == Exam::Revised && !c.package.picks.is_empty()).then(|| {
            let lim = Limits { change: true, ..Default::default() };
            bargain::reread(w, (c.club, me), i, &c.package, now, &lim)
        });
        match (verdict, less) {
            (Exam::Failed, _) => {
                c.physical.done = Some(false);
                fail = Some("He failed the physical: the trade is off.".into());
            }
            (_, None) => c.physical.done = Some(true),
            (_, Some(None)) => {
                c.physical.done = Some(false);
                fail = Some("Their doctors found something and they're out: the trade is off.".into());
            }
            (_, Some(Some(pk))) => {
                c.physical.done = Some(false);
                let words = package_words(w, &pk, c.club);
                line(&mut s, d, Some(c.club), false, format!("Their doctors found something. They now offer {words}."));
                c.revised = Some(pk);
                s.closing = Some(c);
                put(w, s);
                let name = w.people[i].name.clone();
                super::tell_about(
                    w,
                    d,
                    format!(
                        "{name}'s physical turned something up: the trade waits on your answer to their new terms."
                    ),
                    true,
                    &[i],
                );
                return;
            }
        }
    }
    if let Some(why) = fail {
        line(&mut s, d, Some(c.club), false, why.clone());
        fell_through(w, d, i, s, c, why);
        return;
    }
    let done = c.physical.done == Some(true);
    s.closing = Some(c);
    put(w, s);
    if done {
        complete(w, d, id);
    }
}

/// The closing ends with no trade: the offer is over and you hear why.
fn fell_through(w: &mut World, d: Date, i: usize, mut s: Shop, mut c: Closing, why: String) {
    if let Some(b) = s.bids.iter_mut().find(|b| b.club == c.club) {
        b.state = State::Ended(why.clone());
    }
    c.result = Some(why.clone());
    s.closing = Some(c);
    put(w, s);
    let name = w.people[i].name.clone();
    super::tell_about(w, d, format!("The trade of {name} fell through: {why}"), false, &[i]);
}

/// Your answer to the buyer's terms after the physical.
pub fn revised(w: &mut World, id: u32, yes: bool) -> Result<(), String> {
    let (_, _, mut s) = player(w, id)?;
    let mut c = s.closing.clone().ok_or("No deal is closing.")?;
    let pk = c.revised.take().ok_or("No new terms to answer.")?;
    let d = w.today;
    if yes {
        c.package = pk;
        c.physical.done = Some(true);
        line(&mut s, d, Some(c.club), true, "You take the new terms.".into());
        s.closing = Some(c);
        put(w, s);
        complete(w, d, id);
    } else {
        c.result = Some("You walked away after the physical.".into());
        if let Some(b) = s.bids.iter_mut().find(|b| b.club == c.club) {
            b.state = State::Ended("You walked after the physical".into());
        }
        line(&mut s, d, Some(c.club), true, "You walk away from the new terms.".into());
        s.closing = Some(c);
        put(w, s);
    }
    Ok(())
}

/// Turns this year's salary still to come into a bonus you pay (TF12):
/// `share` of it stays on your cap as dead money and is your cash. The
/// checks he has had are the trade's to split (`trades::keep_paid`).
pub(crate) fn pay_down(w: &mut World, me: usize, i: usize, share: f64) {
    let d = w.today;
    pro::pay::settle(w, i, d);
    let cut = paydown_amount(w, i, share);
    if cut <= 0.0 {
        return;
    }
    let year = w.year;
    let id = w.people[i].player.id;
    let Some(c) = w.people[i].pro.as_mut() else { return };
    let Some(y) = c.contract.as_mut().and_then(|k| k.years.iter_mut().find(|y| y.year == year && !y.void)) else {
        return;
    };
    y.base -= cut;
    y.guaranteed = y.guaranteed.min(y.base);
    w.clubs[me].add_dead(year, cut, id, DeadWhy::PaidDown);
    pro::pay::book(w, i, me, cut);
}

/// What a deal does to your cap in the league year it counts for.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct CapEffect {
    /// His cap hit today, and what of it stays with you: the bonus, the
    /// checks he has had and your pay-down.
    pub hit: f64,
    pub dead: f64,
    pub paydown: f64,
    /// What the man who comes back counts.
    pub back: f64,
    pub saved: f64,
}

/// How far over the cap you'd be if he went for nothing on your books: the
/// bonus you keep can cost more than his pay frees.
pub fn over_cap(w: &World, i: usize, paydown: f64) -> Option<f64> {
    let year = handshake::first_year(w);
    let me = super::club(w).filter(|&t| money::capped(year) && !super::cap_lifted(w, t))?;
    let c = cap_effect(w, i, &Package::default(), paydown);
    Some(-c.saved - deals::room_for(w, me)).filter(|&x| x > 1.0)
}

pub fn cap_effect(w: &World, i: usize, pk: &Package, paydown: f64) -> CapEffect {
    let year = handshake::first_year(w);
    let deal = |j: usize| w.people[j].pro.as_ref().and_then(|c| c.contract.as_ref());
    let Some(k) = deal(i) else { return CapEffect::default() };
    let hit = k.cap_hit(year);
    let (kept, paid) = stays_here(w, k);
    let paydown = paydown_amount(w, i, paydown);
    let dead = kept + paid + paydown;
    let back =
        pk.back.iter().filter_map(|&id| super::index_of(w, id)).filter_map(deal).map(|k| trades::taken_on(w, k)).sum();
    CapEffect { hit, dead, paydown, back, saved: hit - dead - back }
}

/// What of a man's deal stays on his old club's cap in the league year a
/// trade today counts for: the bonus, and the checks he has had.
fn stays_here(w: &World, k: &money::Contract) -> (f64, f64) {
    let c = trades::trade_cost(w, k, w.today);
    let year = handshake::first_year(w);
    if year > w.year {
        return (c.seller_next, 0.0);
    }
    let june1 = pro::after_june1(w, w.today);
    (trades::kept_bonus(k, year, june1).0, trades::paid_so_far(k, year, trades::paid_share(w, w.today)))
}

fn proposal(club: usize, id: u32, pk: &Package) -> Proposal {
    let give = Side { players: vec![id], picks: pk.change.into_iter().collect() };
    let get = Side { players: pk.back.clone(), picks: pk.picks.clone() };
    Proposal { other: club, give, get, conditional: None }
}

/// The deal goes through: the pay-down, the trade, the condition on his
/// pick, his new deal with them.
fn complete(w: &mut World, d: Date, id: u32) {
    let Ok((me, i, mut s)) = player(w, id) else { return };
    let Some(mut c) = s.closing.clone() else { return };
    if let Err(why) = league_ok(w, me, c.club, i, &c.package, s.paydown) {
        line(&mut s, d, Some(c.club), false, format!("The league office turned it down: {why}"));
        fell_through(w, d, i, s, c, why);
        return;
    }
    let p = proposal(c.club, id, &c.package);
    c.cap = Some(cap_effect(w, i, &c.package, s.paydown));
    if let Some(day) = handshake::official(w) {
        let h = handshake::Handshake {
            paydown: Some((id, s.paydown)).filter(|x| x.1 > 0.0),
            cond: c.package.cond.map(|(pk, cond)| (pk, cond, id)),
            ext: c.ext.map(|o| (id, o)),
            examined: true,
            ..handshake::between(w, me, p)
        };
        handshake::agree(w, h);
        c.result = Some(AGREED.into());
        let text = format!(
            "The trade is agreed: {} to the {}. It becomes official on {}.",
            w.people[i].name,
            w.nfl[c.club].name,
            crate::calendar::date_words(day)
        );
        shut(w, d, s, c, text);
        return;
    }
    pay_down(w, me, i, s.paydown);
    deals::execute(w, me, &p);
    if let Some((pk, cond)) = c.package.cond {
        w.front_office.trades.conditionals.push(deals::Conditional {
            pick: pk,
            from: c.club,
            to: me,
            player: id,
            cond,
            season: w.year,
        });
    }
    if let Some(o) = c.ext {
        market::extend(w, i, &o, d);
        trades::settle_cap(w, c.club, d);
    }
    c.result = Some(DONE.into());
    let text = format!("The trade is done: {} to the {}.", w.people[i].name, w.nfl[c.club].name);
    shut(w, d, s, c, text);
}

/// How a closing that worked ends: on the books, or agreed for the new
/// league year.
pub const DONE: &str = "Done";
pub const AGREED: &str = "Agreed";

/// Closes the shop on the trade that came of it.
fn shut(w: &mut World, d: Date, mut s: Shop, c: Closing, text: String) {
    line(&mut s, d, Some(c.club), false, text);
    for b in s.bids.iter_mut().filter(|b| matches!(b.state, State::Offer | State::Waiting)) {
        b.state = State::Lapsed;
    }
    s.closing = Some(c);
    s.closed = true;
    put(w, s);
}

// --- Moving a bad contract (TF13) -----------------------------------------------------------------

/// One way to move a contract nobody takes as it is.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Dump {
    pub club: usize,
    /// "picks", "paydown" or "swap".
    pub kind: String,
    /// What you send with him.
    pub picks: Vec<Pick>,
    pub paydown: f64,
    /// Their bad deal you take back (id).
    pub back: Option<u32>,
    /// What it costs you, as you make of the picks.
    pub cost: f64,
    /// Your dead money this year, and the cap you save this year.
    pub dead: f64,
    pub saved: f64,
}

/// What it costs to move him, club by club (TF13): the cheapest of picks
/// alone, a half pay-down and picks, or their bad deal back and picks,
/// each sorted by what it costs you.
pub fn dumps(w: &World, id: u32) -> Result<(f64, Vec<Dump>), String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    if w.people[i].pro.as_ref().and_then(|c| c.team) != Some(me) {
        return Err("He isn't yours to trade.".into());
    }
    let year = handshake::first_year(w);
    let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).ok_or("He has no contract.")?;
    let hit = k.cap_hit(year);
    let owes = trades::taken_on(w, k);
    let (kept, paid) = stays_here(w, k);
    let mine = deals::picks_of(w, me);
    let mut out = Vec::new();
    for t in crate::world::franchise::active_teams_in(w, w.year) {
        if t == me || deals::waives_not(w, i, me, t) {
            continue;
        }
        // What it takes to have him off your books, in picks.
        let price = trades::player_price(w, t, i);
        let need = deals::margin(w, t, me, (-price).max(0.0)) - price;
        let mut opts: Vec<Dump> = Vec::new();
        let add = |need: f64, kind: &str, paydown: f64, back: Option<(u32, f64, f64, f64)>, out: &mut Vec<Dump>| {
            let pd = paydown_amount(w, i, paydown);
            // Their deal back leaves its bonus on their cap (b.3).
            let owed = owes - pd - back.map_or(0.0, |b| b.2 - b.3);
            if !trades::has_room(w, t, i, owed) {
                return;
            }
            // Your own cap after it, as the league reads it: his pay to
            // come leaves, the bonus you keep and the pay-down stay, a deal
            // back arrives.
            let mine_after =
                -(owes + k.year(year).map_or(0.0, |x| x.proration)) + kept + pd + back.map_or(0.0, |b| b.2);
            // A trade that waits can go over: you have until then to make room.
            let waits = handshake::official(w).is_some();
            if money::capped(year) && !waits && mine_after > pro::cap_room(w, me, year) + 1.0 {
                return;
            }
            let (picks, cost) = if need <= 0.0 {
                (vec![], 0.0)
            } else {
                match cheapest(w, me, t, &mine, need) {
                    Some(x) => x,
                    None => return,
                }
            };
            let dead = kept + paid + pd;
            out.push(Dump {
                club: t,
                kind: kind.into(),
                picks,
                paydown,
                back: back.map(|b| b.0),
                cost: cost + back.map_or(0.0, |b| -b.1),
                dead,
                saved: hit - dead - back.map_or(0.0, |b| b.2),
            });
        };
        add(need, "picks", 0.0, None, &mut opts);
        let relief = trades::money_price(w, paydown_amount(w, i, 0.5));
        add(need - relief, "paydown", 0.5, None, &mut opts);
        // Their worst deal you'd take back: what it saves them less what it
        // costs you.
        let mut best: Option<(u32, f64, f64, f64)> = None;
        for &j in &w.clubs[t].roster {
            if !bargain::movable(w, t, j) {
                continue;
            }
            // A man others would pay for isn't a contract to be rid of.
            if trades::player_price(w, t, j) + bargain::sunk_bonus(w, j) >= 0.0 {
                continue;
            }
            let theirs = trades::parting_price(w, t, me, j);
            if theirs >= 0.0 {
                continue;
            }
            let yours = trades::player_price(w, me, j);
            let gain = -theirs + yours.min(0.0);
            if best.is_none_or(|b| gain > b.3) {
                let kj = w.people[j].pro.as_ref().unwrap().contract.as_ref().unwrap();
                best = Some((w.people[j].player.id, yours, trades::taken_on(w, kj), gain));
            }
        }
        if let Some((bid, yours, his_pay, _)) = best
            && let Some(j) = super::index_of(w, bid)
        {
            let theirs = trades::parting_price(w, t, me, j);
            let kj = w.people[j].pro.as_ref().and_then(|c| c.contract.as_ref());
            let net = kj.map_or(0.0, |kj| stays_here(w, kj).0 - kj.year(year).map_or(0.0, |x| x.proration));
            add(need + theirs, "swap", 0.0, Some((bid, yours, his_pay, net)), &mut opts);
        }
        if let Some(b) = opts.into_iter().min_by(|a, b| {
            let full = |x: &Dump| x.cost + trades::money_price(w, x.dead - kept - paid);
            full(a).same_cmp(&full(b))
        }) {
            out.push(b);
        }
    }
    out.sort_by(|a, b| a.cost.same_cmp(&b.cost));
    let worth = trades::player_price(w, me, i);
    Ok((worth, out))
}

/// Your cheapest picks that are worth `need` to them.
fn cheapest(w: &World, me: usize, t: usize, mine: &[Pick], need: f64) -> Option<(Vec<Pick>, f64)> {
    let read = deals::PickReader::new(w);
    let mut v: Vec<(Pick, f64, f64)> = mine.iter().map(|p| (*p, read.points(t, p), read.points(me, p))).collect();
    let single = v.iter().filter(|x| x.1 >= need).min_by(|a, b| a.2.same_cmp(&b.2)).map(|x| (vec![x.0], x.2));
    v.sort_by(|a, b| b.1.same_cmp(&a.1));
    let mut pair: Option<(Vec<Pick>, f64)> = None;
    for a in 0..v.len().min(40) {
        for b in a + 1..v.len().min(40) {
            if v[a].1 + v[b].1 >= need && pair.as_ref().is_none_or(|p| v[a].2 + v[b].2 < p.1) {
                pair = Some((vec![v[a].0, v[b].0], v[a].2 + v[b].2));
            }
        }
    }
    match (single, pair) {
        (Some(s), Some(p)) => Some(if s.1 <= p.1 { s } else { p }),
        (s, p) => s.or(p),
    }
}

/// Makes one of those offers: priced at the other club's walk-away, it
/// says yes.
pub fn dump(w: &mut World, id: u32, club: usize) -> Result<String, String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let (_, list) = dumps(w, id)?;
    let o = list.into_iter().find(|x| x.club == club).ok_or("They won't take him on any terms.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let p = Proposal {
        other: club,
        give: Side { players: vec![id], picks: o.picks.clone() },
        get: Side { players: o.back.into_iter().collect(), picks: vec![] },
        conditional: None,
    };
    // A pure salary dump: a seventh-round pick swap is how the league books
    // it (real: "for a conditional seventh" or nothing at all).
    eligible(w, i)?;
    if !p.get.players.is_empty() {
        let at = super::indices(w, &[&p.give.players[..], &p.get.players[..]].concat());
        deals::check_paid(w, me, &p, &at, Some((i, o.paydown)))?;
    }
    if handshake::official(w).is_some() {
        let paydown = Some((id, o.paydown)).filter(|x| x.1 > 0.0);
        let h = handshake::between(w, me, p);
        return Ok(deals::make(w, handshake::Handshake { paydown, ..h }));
    }
    pay_down(w, me, i, o.paydown);
    if p.get.players.is_empty() && p.get.picks.is_empty() {
        let d = w.today;
        let june1 = pro::after_june1(w, d);
        for pk in &p.give.picks {
            deals::move_pick(w, pk, club);
        }
        deals::move_player(w, i, me, club, d, june1);
        trades::settle_cap(w, club, d);
        let text = format!(
            "The {} trade {}{} to the {} for nothing back.",
            w.nfl[me].name,
            w.people[i].name,
            if p.give.picks.is_empty() {
                String::new()
            } else {
                format!(
                    " and {}",
                    p.give.picks.iter().map(|x| deals::pick_words(w, x)).collect::<Vec<_>>().join(" and ")
                )
            },
            w.nfl[club].name
        );
        let e =
            crate::calendar::Event::new(d, crate::calendar::Level::Nfl, Kind::Transfer, Loudness::Medium, text.clone())
                .team(me);
        w.calendar.post(e);
        w.market.year_mut(w.year).trades += 1;
        w.market.picks.trades.push(trades::Trade {
            date: d,
            buyer: club,
            seller: me,
            player: id,
            picks: vec![],
            change: None,
            text: text.clone(),
            agreed: None,
            got: p.give.picks.iter().map(|x| (x.year, x.round, x.orig)).collect(),
            men: Vec::new(),
        });
        w.front_office.trades.made.push((d, text.clone()));
        super::note(w, text.clone(), Some(id));
        return Ok(text);
    }
    deals::execute(w, me, &p);
    Ok(w.front_office.trades.made.last().map(|x| x.1.clone()).unwrap_or_default())
}

// --- Draft night (TF17) ---------------------------------------------------------------------------

/// A club's offer of tonight's picks for one of your players.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Night {
    pub club: usize,
    /// Slots on the board (index from 0).
    pub slots: Vec<usize>,
    pub worth: f64,
    pub cost: f64,
}

/// What each club would give in this draft's picks for one of your
/// players tonight: its slots still to come, the biggest that fits its
/// price first.
pub fn night_offers(w: &World, id: u32) -> Result<Vec<Night>, String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    if w.people[i].pro.as_ref().and_then(|c| c.team) != Some(me) {
        return Err("He isn't yours to trade.".into());
    }
    let l = w.scouting.live.as_ref().ok_or("The draft isn't live.")?;
    let at = l.run.next as usize - 1;
    let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
    let owed = k.map_or(0.0, |k| trades::taken_on(w, k));
    let mut out = Vec::new();
    for t in crate::world::franchise::active_teams_in(w, w.year) {
        if t == me || !bargain::movable(w, me, i) || deals::waives_not(w, i, me, t) {
            continue;
        }
        if !trades::has_room(w, t, i, owed) {
            continue;
        }
        let gets = trades::player_price(w, t, i);
        let top = gets - deals::margin(w, t, me, gets);
        if top <= 0.0 {
            continue;
        }
        let aim = bargain::aim(w, t, me, i, top);
        let mut left = aim;
        let mut slots = Vec::new();
        let (mut cost, mut worth) = (0.0, 0.0);
        for s in at..l.run.board.len() {
            if l.run.board[s].0 != t || slots.len() >= 2 {
                continue;
            }
            let v = trades::slot_value(w, t, s as f64 + 1.0);
            if v <= left * 1.08 {
                slots.push(s);
                left -= v;
                cost += v;
                worth += trades::slot_value(w, me, s as f64 + 1.0);
            }
        }
        if !slots.is_empty() && cost >= 0.5 * aim {
            out.push(Night { club: t, slots, worth, cost });
        }
    }
    out.sort_by(|a, b| b.worth.same_cmp(&a.worth));
    Ok(out)
}

/// Takes a club's picks tonight for him: he joins them, their slots are yours.
pub fn night_accept(w: &mut World, id: u32, club: usize) -> Result<String, String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let o = night_offers(w, id)?.into_iter().find(|x| x.club == club).ok_or("That offer is gone.")?;
    let d = w.today;
    let june1 = pro::after_june1(w, d);
    deals::move_player(w, i, me, club, d, june1);
    trades::settle_cap(w, club, d);
    let mut l = w.scouting.live.take().ok_or("The draft isn't live.")?;
    let draft_year = l.run.year;
    let picks = o
        .slots
        .iter()
        .filter_map(|&s| w.market.picks.slot(draft_year, s as u32 + 1))
        .map(|(r, orig)| (draft_year, r, orig))
        .collect();
    for &s in &o.slots {
        l.run.board[s].0 = me;
    }
    let slots: Vec<String> = o.slots.iter().map(|s| format!("pick {}", s + 1)).collect();
    let text = format!(
        "Trade: the {} send {} to the {} for {}.",
        w.nfl[me].name,
        w.people[i].name,
        w.nfl[club].name,
        slots.join(" and ")
    );
    l.feed.push(crate::world::scouting::live::Feed {
        pick: o.slots[0] as u32 + 1,
        round: l.run.board[o.slots[0]].1,
        team: me,
        player: None,
        text: text.clone(),
    });
    w.scouting.live = Some(l);
    let e = crate::calendar::Event::new(d, crate::calendar::Level::Nfl, Kind::Transfer, Loudness::Medium, text.clone())
        .team(me);
    w.calendar.post(e);
    w.market.year_mut(w.year).trades += 1;
    w.market.picks.trades.push(trades::Trade {
        date: d,
        buyer: club,
        seller: me,
        player: id,
        picks,
        change: None,
        text: text.clone(),
        agreed: None,
        got: Vec::new(),
        men: Vec::new(),
    });
    w.front_office.trades.made.push((d, text.clone()));
    super::note(w, text.clone(), Some(id));
    Ok(text)
}
