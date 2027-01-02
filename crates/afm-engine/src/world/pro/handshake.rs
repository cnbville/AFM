//! Trades agreed while no trade can be made (Cain, 2026-12-25). Between the
//! trade deadline and the first day of the new league year two clubs can
//! shake hands on a trade, as real ones do (the Rams and the Lions on
//! Matthew Stafford and Jared Goff on 30 January 2021): the league office
//! books it at 4 PM Eastern when the league year opens, and until then
//! either club can back out.
//!
//! A handshake waits in `Market::handshakes`. Its men and picks are spoken
//! for, so no other trade, cut or new deal of an AI club touches them, and
//! its money counts in both clubs' room (`market::agreed`). It dies when a
//! man in it leaves, runs out of contract, is hurt or fails the physical,
//! when a pick in it is gone, when a club can't fit it under its new cap,
//! and when a GM no longer wants it.

use super::bargain::{Exam, Package};
use super::market::{self, Offer};
use super::{Status, money, trades};
use crate::calendar::{Date, Event, Kind, Level as CalLevel, Loudness, date_words};
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::front_office::deals::{self, Condition, Pick, Proposal, Side};
use crate::world::front_office::{self as fo, Duty};

/// A trade two clubs have agreed that isn't official yet.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Handshake {
    pub id: u32,
    pub date: Date,
    /// The club whose side `p.give` is; `p.other` is the other one.
    pub club: usize,
    pub p: Proposal,
    /// The share of a man's salary `club` pays down (the trade finder's).
    #[serde(default)]
    pub paydown: Option<(u32, f64)>,
    /// A condition on one of the other club's picks, read on a man.
    #[serde(default)]
    pub cond: Option<(Pick, Condition, u32)>,
    /// The new deal the other club signs a man to once he is theirs.
    #[serde(default)]
    pub ext: Option<(u32, Offer)>,
    /// Two AI clubs' trade: the buyer's package (`p.other` is the buyer)
    /// and the other clubs that bid.
    #[serde(default)]
    pub pack: Option<(Package, Vec<usize>)>,
    /// Both GMs who shook hands, and what each gained, in picks: `club`'s,
    /// then the other's.
    pub gms: [String; 2],
    pub gain: [f64; 2],
    /// `gain` is in the points trades are made at. A handshake from before
    /// 2027-01-02 has each GM's own chart's, which say nothing beside
    /// today's.
    #[serde(default)]
    pub in_picks: bool,
    /// The men have had their physicals.
    pub examined: bool,
    /// The GMs have had their last look at it.
    #[serde(default)]
    pub looked: bool,
    /// What your doctors found on a man coming to you: you can walk away
    /// without breaking your word.
    #[serde(default)]
    pub finding: Option<String>,
}

impl Handshake {
    pub fn clubs(&self) -> [usize; 2] {
        [self.club, self.p.other]
    }

    /// The other club to `t`.
    pub fn with(&self, t: usize) -> usize {
        if t == self.club { self.p.other } else { self.club }
    }

    /// Each man in it: his id, the club he leaves and the one he joins.
    pub fn men(&self) -> impl Iterator<Item = (u32, usize, usize)> + '_ {
        let [a, b] = self.clubs();
        let side = move |s: &Side, from, to| s.players.iter().map(|&id| (id, from, to)).collect::<Vec<_>>();
        side(&self.p.give, a, b).into_iter().chain(side(&self.p.get, b, a))
    }

    /// Each pick in it and the club that owns it.
    pub fn picks(&self) -> impl Iterator<Item = (Pick, usize)> + '_ {
        let [a, b] = self.clubs();
        self.p.give.picks.iter().map(move |&p| (p, a)).chain(self.p.get.picks.iter().map(move |&p| (p, b)))
    }

    fn mens(&self, w: &World) -> Vec<usize> {
        self.men().filter_map(|m| fo::index_of(w, m.0)).collect()
    }
}

// --- When a trade counts ----------------------------------------------------------------------------------

/// The day a trade agreed today becomes official, if it can't be made
/// today: the first day of the next league year.
pub fn official(w: &World) -> Option<Date> {
    if deals::window_open(w) {
        return None;
    }
    Some(if past_deadline(w) {
        crate::calendar::anchors::league_year_day(w.dates.season + 1)
    } else {
        w.dates.league_year.date
    })
}

/// Whether this league year's deadline has struck.
pub(crate) fn past_deadline(w: &World) -> bool {
    (w.today, w.played) > deals::deadline(w)
}

/// The first league year a trade agreed today counts for: this one, or the
/// next once the deadline has passed. The books turn the day after the
/// Super Bowl, weeks before the league year opens.
pub fn first_year(w: &World) -> i32 {
    w.year + i32::from(past_deadline(w))
}

/// Whether player `i` can be in a trade agreed today as far as his health
/// goes: healthy, or healthy again by the day it becomes official (real
/// clubs agree on men off a lost season every winter).
pub fn fit(w: &World, i: usize) -> bool {
    let Some(c) = w.people[i].pro.as_ref() else { return false };
    if c.out_weeks == 0 {
        return c.status == Status::Roster || c.status == Status::Reserve && !deals::window_open(w);
    }
    c.held()
        && c.status != Status::PracticeSquad
        && official(w).is_some_and(|day| w.today.days_to(day) >= 7 * c.out_weeks as i32)
}

// --- What is spoken for -----------------------------------------------------------------------------------

/// Whether a man is in a trade that waits for the league year.
pub fn spoken(w: &World, id: u32) -> bool {
    w.market.handshakes.iter().any(|h| h.p.give.players.contains(&id) || h.p.get.players.contains(&id))
}

/// Whether a pick is.
pub(crate) fn pledged(w: &World, p: &Pick) -> bool {
    w.market.handshakes.iter().any(|h| h.p.give.picks.contains(p) || h.p.get.picks.contains(p))
}

/// What the trades club `t` has agreed to do to its books in league year
/// `year`: the men who go (people indices), the cap hits that come and the
/// dead money it keeps.
pub(crate) fn books(w: &World, t: usize, year: i32) -> Option<(Vec<usize>, Vec<f64>, f64)> {
    if w.market.handshakes.is_empty() || year < first_year(w) {
        return None;
    }
    let (mut gone, mut hits, mut kept) = (Vec::new(), Vec::new(), 0.0);
    for h in w.market.handshakes.iter().filter(|h| h.clubs().contains(&t)) {
        for (id, from, _) in h.men() {
            let Some(i) = fo::index_of(w, id) else { continue };
            let Some(k) = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()) else { continue };
            let c = trades::trade_cost(w, k, w.today);
            let now = year == w.year;
            let down = h.paydown.filter(|x| x.0 == id && year == first_year(w));
            let down = down.map_or(0.0, |x| fo::finder::paydown_amount(w, i, x.1));
            let (stays, comes) = if now { (c.seller_now, c.buyer) } else { (c.seller_next, c.buyer_next) };
            if from == t {
                gone.push(i);
                kept += stays + down;
            } else {
                hits.push(comes - down);
            }
        }
    }
    (!gone.is_empty() || !hits.is_empty()).then_some((gone, hits, kept))
}

/// The men on their way to club `t` at a position (people indices).
pub(crate) fn coming(w: &World, t: usize, pos: Position) -> impl Iterator<Item = usize> + '_ {
    let to = w.market.handshakes.iter().flat_map(|h| h.men().collect::<Vec<_>>()).filter(move |m| m.2 == t);
    to.filter_map(|m| fo::index_of(w, m.0)).filter(move |&i| w.people[i].player.position == pos)
}

/// Whether man `i` is still at his club when the next trades count: his
/// deal runs on and he isn't on his way out.
pub(super) fn stays(w: &World, i: usize, year: i32) -> bool {
    let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
    k.is_some_and(|k| k.last_year() >= year) && !spoken(w, w.people[i].player.id)
}

/// A club's men at a position when a trade agreed today counts, best place
/// first: the depth chart without the men who won't be there, and those
/// coming. In a week when trades can be made it is the chart itself.
pub(crate) fn next_depth(w: &World, t: usize, pos: Position) -> Vec<usize> {
    let mut v = w.clubs[t].depth.get(pos.index()).cloned().unwrap_or_default();
    if deals::window_open(w) {
        return v;
    }
    let year = first_year(w);
    v.retain(|&i| stays(w, i, year));
    v.extend(coming(w, t, pos));
    v.sort_by(|&a, &b| super::grade(w, t, b).same_cmp(&super::grade(w, t, a)));
    v
}

/// How much a club needs a position (`career::need`) when a trade agreed
/// today counts: a front office planning its spring counts the men it will
/// have, not those whose deals run out.
pub(crate) fn need(w: &World, t: usize, pos: Position) -> f64 {
    let team = &w.nfl[t];
    if deals::window_open(w) {
        return crate::career::need(team, pos);
    }
    let year = first_year(w);
    let mut team = team.clone();
    let list = &mut team.depth[pos.index()];
    list.retain(|m| m.id.is_none_or(|i| stays(w, i as usize, year)));
    for i in coming(w, t, pos) {
        let p = &w.people[i].player;
        list.push(crate::league::Member {
            id: Some(i as u32),
            ..crate::league::Member::background(super::kicks::seen(w, i), p.age)
        });
    }
    list.sort_by(|a, b| b.rating.same_cmp(&a.rating));
    crate::career::need(&team, pos)
}

// --- Agreeing ---------------------------------------------------------------------------------------------

/// What club `t` gains by a trade as its GM sees it, and the bigger of
/// its two sides.
fn gain(w: &World, h: &Handshake, t: usize) -> (f64, f64) {
    let ids: Vec<u32> = h.men().map(|m| m.0).collect();
    let at = fo::indices(w, &ids);
    let (out, inn) = if t == h.club { (&h.p.give, &h.p.get) } else { (&h.p.get, &h.p.give) };
    let (gives, gets) = (deals::side_points(w, t, out, &at), deals::side_points(w, t, inn, &at));
    (gets - gives, gives.abs().max(gets.abs()))
}

/// A trade agreed by `club` and `p.other`, to be filled in by the caller.
pub(crate) fn between(w: &World, club: usize, p: Proposal) -> Handshake {
    let gm = |t: usize| w.clubs[t].office.gm.name.clone();
    let gms = [gm(club), gm(p.other)];
    Handshake {
        id: 0,
        date: w.today,
        club,
        p,
        paydown: None,
        cond: None,
        ext: None,
        pack: None,
        gms,
        gain: [0.0; 2],
        in_picks: true,
        examined: false,
        looked: false,
        finding: None,
    }
}

/// Two AI clubs' trade of player `i` for `pk`.
pub(crate) fn for_package(
    w: &World,
    buyer: usize,
    seller: usize,
    i: usize,
    pk: &Package,
    others: &[usize],
) -> Handshake {
    let id = w.people[i].player.id;
    let p = Proposal {
        other: buyer,
        give: Side { players: vec![id], picks: pk.change.into_iter().collect() },
        get: Side { players: pk.back.clone(), picks: pk.picks.clone() },
        conditional: None,
    };
    let cond = pk.cond.map(|(p, c)| (p, c, id));
    Handshake { cond, pack: Some((pk.clone(), others.to_vec())), examined: true, ..between(w, seller, p) }
}

/// The two clubs shake hands: the trade waits for the league year, and the
/// league hears of it. Returns the line for the wire.
pub(crate) fn agree(w: &mut World, mut h: Handshake) -> String {
    let d = w.today;
    h.id = w.market.handshakes.iter().map(|x| x.id).max().unwrap_or(0) + 1;
    h.gain = h.clubs().map(|t| gain(w, &h, t).0);
    let day = official(w).unwrap_or(d);
    let deal = deals::words(w, h.club, &h.p);
    let cond = h.cond.map_or(String::new(), |(pk, c, _)| deals::cond_words(&pk, c));
    let text = format!(
        "The {} have agreed to trade {deal}{cond}. It becomes official when the league year opens on {}.",
        w.nfl[h.club].name,
        date_words(day)
    );
    let bid = match h.pack.as_ref().map_or(&[][..], |p| &p.1) {
        [] => String::new(),
        [a] => format!(" The {} bid for him too.", w.nfl[*a].name),
        [a, b, ..] => format!(" The {} and the {} bid for him too.", w.nfl[*a].name, w.nfl[*b].name),
    };
    let men = h.mens(w);
    let big = men.iter().any(|&i| market::consensus(w, i) >= 82.0);
    let loud = if big { Loudness::Big } else { Loudness::Medium };
    post(w, d, &h, loud, format!("{text}{bid}"));
    // Your staff's handshake, for the morning report.
    if let Some(me) = fo::club(w).filter(|t| h.clubs().contains(t) && !fo::yours(w, *t, Duty::Trades)) {
        fo::report::club(
            w,
            me,
            Duty::Trades,
            men.first().copied(),
            format!("Agreed a trade with the {}", w.nfl[h.with(me)].name),
            text.trim_end_matches('.').to_string(),
            fo::report::Door::to("fo_trades", "See what's agreed"),
        );
    }
    w.front_office.trades.block.retain(|id| !h.men().any(|m| m.0 == *id));
    w.market.handshakes.push(h);
    text
}

/// A line about an agreed trade, its men and clubs linked.
fn post(w: &mut World, d: Date, h: &Handshake, loud: Loudness, text: String) {
    let mut e = Event::new(d, CalLevel::Nfl, Kind::Transfer, loud, text).team(h.club);
    for i in h.mens(w) {
        let p = &w.people[i];
        e = e.person(p.player.id, &p.name);
    }
    for (t, club) in w.nfl.iter().enumerate() {
        e = e.club_link(t, club.name);
    }
    w.calendar.post(e);
}

/// What else hangs on a trade that waits, in words for its card: a
/// pay-down, a pick's condition, a new deal.
pub fn terms(w: &World, h: &Handshake) -> Vec<String> {
    let man = |id: u32| fo::index_of(w, id);
    let mut v = Vec::new();
    if let Some((id, share)) = h.paydown
        && let Some(i) = man(id)
    {
        let paid = fo::dollars(fo::finder::paydown_amount(w, i, share));
        v.push(format!("The {} pay {paid} of {}'s salary down", w.nfl[h.club].name, w.people[i].name));
    }
    let on = h.cond.or(h.p.conditional);
    if let Some((pk, c, id)) = on {
        let who = man(id).map_or(String::new(), |i| format!(" ({})", w.people[i].name));
        v.push(format!("The {} round {} pick moves up a round {}{who}", pk.year, pk.round, c.words()));
    }
    if let Some((id, o)) = h.ext
        && let Some(i) = man(id)
    {
        let club = w.nfl[h.p.other].name;
        let (years, pay) = (o.years, fo::dollars(o.apy));
        v.push(format!("{} signs for {years} more years at {pay} a year with the {club}", w.people[i].name));
    }
    v
}

// --- Falling through --------------------------------------------------------------------------------------

/// Why a trade ends before it counts, and the club whose doing it is.
struct Off {
    why: String,
    by: Option<usize>,
}

/// What has become of the men and picks in a trade: `None` while they are
/// all where they were.
fn broken(w: &World, h: &Handshake) -> Option<Off> {
    let year = first_year(w);
    for (id, from, _) in h.men() {
        let Some(i) = fo::index_of(w, id) else {
            return Some(Off { why: "a player in it has left football".into(), by: None });
        };
        let name = &w.people[i].name;
        let club = w.nfl[from].name;
        let Some(c) = w.people[i].pro.as_ref().filter(|_| w.people[i].stage == crate::world::Stage::Pro) else {
            return Some(Off { why: format!("{name} has retired"), by: None });
        };
        if c.team != Some(from) {
            return Some(Off { why: format!("{name} is no longer with the {club}"), by: Some(from) });
        }
        if c.contract.as_ref().is_none_or(|k| k.team != from || k.last_year() < year) {
            return Some(Off { why: format!("{name} has no contract for {year}"), by: None });
        }
    }
    let lost = h.picks().find(|(p, t)| !deals::owns(w, *t, p));
    lost.map(|(p, t)| Off {
        why: format!("the {} no longer hold {}", w.nfl[t].name, deals::pick_words(w, &p)),
        by: Some(t),
    })
}

/// A GM's second thoughts before a trade counts: he is out once it has
/// become this much worse for him than the day he agreed: the whole of the
/// deal's bigger side on his chart. A GM who came after the handshake is
/// quicker to say no. Neither goes back on his word over a fifth-round pick. Real clubs hardly ever back out: about one trade in
/// ninety (nflverse and the league's news, 2016-2026). Proposed, not
/// confirmed.
const COLD: f64 = 1.0;
const COLD_NEW: f64 = 0.4;
const COLD_LEAST: f64 = 40.0;

/// The physicals and the GMs' last look, the day before the league year.
fn doubts(w: &World, h: &Handshake) -> Option<Off> {
    for (k, t) in h.clubs().into_iter().enumerate() {
        if fo::yours(w, t, Duty::Trades) {
            continue;
        }
        let gm = &w.clubs[t].office.gm.name;
        let new = *gm != h.gms[k];
        let (now, size) = gain(w, h, t);
        let share = if new { COLD_NEW } else { COLD };
        let mut lost = if h.in_picks { h.gain[k] - now } else { 0.0 };
        if !h.examined {
            for (id, _, to) in h.men().filter(|m| m.2 == t) {
                let Some(i) = fo::index_of(w, id) else { continue };
                match super::bargain::exam(w, to, i, h.date.0 as u64 ^ 0x7F40).0 {
                    Exam::Passed => {}
                    Exam::Failed => {
                        return Some(Off { why: format!("{} failed his physical", w.people[i].name), by: None });
                    }
                    // Something new: he is worth a little less to them.
                    Exam::Revised => lost += 0.3 * trades::player_price(w, t, i).max(0.0),
                }
            }
        }
        if lost > (share * size).max(COLD_LEAST) {
            let who = if new { format!("their new GM, {gm},") } else { gm.clone() };
            return Some(Off {
                why: format!("the {} backed out: {who} no longer wants it", w.nfl[t].name),
                by: Some(t),
            });
        }
    }
    None
}

/// What your doctors find on the men coming to you.
fn findings(w: &World, h: &Handshake) -> Option<String> {
    let me = fo::club(w).filter(|&t| fo::yours(w, t, Duty::Trades) && !h.examined)?;
    let bad: Vec<&str> = h
        .men()
        .filter(|m| m.2 == me)
        .filter_map(|m| fo::index_of(w, m.0))
        .filter(|&i| super::bargain::exam(w, me, i, h.date.0 as u64 ^ 0x7F40).0 != Exam::Passed)
        .map(|i| w.people[i].name.as_ref())
        .collect();
    (!bad.is_empty()).then(|| bad.join(" and "))
}

/// The trade is off: the men who were told they were leaving stay, and it
/// stings.
fn fall(w: &mut World, d: Date, h: Handshake, off: Off) {
    let deal = deals::words(w, h.club, &h.p);
    let text = format!("The {} won't trade {deal} after all: {}.", w.nfl[h.club].name, off.why);
    post(w, d, &h, Loudness::Medium, text);
    for (id, from, _) in h.men() {
        let Some(i) = fo::index_of(w, id) else { continue };
        let loyal = market::goals(w, i).loyalty;
        if let Some(c) = w.people[i].pro.as_mut().filter(|c| c.team == Some(from) && !c.wants_out) {
            c.trust = clamp(c.trust - 0.1 - 0.2 * loyal, 0.0, 1.0);
            let age = w.people[i].row_age();
            let line = format!("Told at {age} that the {} had traded him, then stayed.", w.nfl[from].name);
            w.people[i].note(line);
        }
    }
    let Some(me) = fo::club(w).filter(|t| h.clubs().contains(t)) else { return };
    let other = h.with(me);
    // A GM remembers a word you broke, for a year.
    let burned = off.by == Some(me);
    if burned {
        w.front_office.trades.distrust.push((other, d.add(365)));
    }
    let note = if burned { " Their GM will want more from you for a year." } else { "" };
    let text = format!("Your agreed trade with the {} is off: {}.{note}", w.nfl[other].name, off.why);
    let who = h.mens(w);
    fo::tell_about(w, d, text, false, &who);
}

/// You go back on a trade you agreed. The other GM trusts you less for a
/// year, unless your doctors found something on a man coming to you.
pub fn back_out(w: &mut World, id: u32) -> Result<String, String> {
    let me = fo::club(w).ok_or("You don't run an NFL club.")?;
    let k = w.market.handshakes.iter().position(|h| h.id == id && h.clubs().contains(&me));
    let h = w.market.handshakes.remove(k.ok_or("That trade isn't waiting anymore.")?);
    let other = w.nfl[h.with(me)].name;
    let free = h.finding.is_some();
    let mine = w.nfl[me].name;
    let off = match &h.finding {
        Some(who) => Off { why: format!("the {mine} didn't pass {who} on the physical"), by: None },
        None => Off { why: format!("the {mine} backed out"), by: Some(me) },
    };
    let d = w.today;
    fall(w, d, h, off);
    Ok(if free {
        format!("You walk away from the trade with the {other} over the physical.")
    } else {
        format!("You back out of the trade with the {other}. Their GM will want more from you for a year.")
    })
}

// --- The calendar -----------------------------------------------------------------------------------------

/// The morning's look at the trades that wait: a man or a pick that is gone
/// ends one at once; the day before the league year come the physicals and
/// the GMs' last look; and you hear in time if your cap can't take yours.
pub(crate) fn day(w: &mut World, d: Date) {
    if w.market.handshakes.is_empty() {
        return;
    }
    let left = official(w).map_or(0, |y| d.days_to(y));
    let mut keep = Vec::new();
    for mut h in std::mem::take(&mut w.market.handshakes) {
        let off = broken(w, &h).or_else(|| if left <= 1 { last_look(w, d, &mut h) } else { None });
        match off {
            Some(off) => fall(w, d, h, off),
            None => keep.push(h),
        }
    }
    w.market.handshakes = keep;
    if left == 5 || left == 1 {
        warn(w, d);
    }
}

/// The physicals and second thoughts, once a trade.
fn last_look(w: &mut World, d: Date, h: &mut Handshake) -> Option<Off> {
    if h.looked {
        return None;
    }
    if let Some(off) = doubts(w, h) {
        return Some(off);
    }
    h.finding = findings(w, h);
    (h.examined, h.looked) = (true, true);
    if let Some(who) = h.finding.clone() {
        let me = fo::club(w)?;
        let text = format!(
            "Your doctors don't like what they found on {who}. The trade with the {} still stands: you can walk away from it on the Trades screen until the league year opens, and nobody will hold it against you.",
            w.nfl[h.with(me)].name
        );
        let men = h.mens(w);
        fo::tell_about(w, d, text, true, &men);
    }
    None
}

/// Your cap in the new league year with what you have agreed, when it is
/// short: the league won't book a trade that puts a club over.
pub fn short_of_room(w: &World) -> Option<f64> {
    let me = fo::club(w)?;
    let year = first_year(w);
    if !money::capped(year) || fo::cap_lifted(w, me) || !w.market.handshakes.iter().any(|h| h.clubs().contains(&me)) {
        return None;
    }
    Some(-super::free_room(w, me, year)).filter(|&x| x > 1.0)
}

fn warn(w: &mut World, d: Date) {
    let Some(short) = short_of_room(w) else { return };
    let text = format!(
        "With the trades you have agreed you are {} over next year's cap. The league books a trade only if both clubs fit under the cap when the league year opens on {}: make room before then, or it is off.",
        fo::dollars(short),
        date_words(official(w).unwrap_or(d))
    );
    fo::tell_about(w, d, text, false, &[]);
}

/// The league year has opened: the league office books the agreed trades in
/// the order they were agreed.
pub(crate) fn complete(w: &mut World, d: Date) {
    let list = std::mem::take(&mut w.market.handshakes);
    for (n, mut h) in list.iter().cloned().enumerate() {
        // This one and those still to come stay spoken for while it's read.
        w.market.handshakes = list[n..].to_vec();
        let off = broken(w, &h).or_else(|| hurt(w, &h)).or_else(|| last_look(w, d, &mut h));
        let off = off.or_else(|| over_the_cap(w, d, &h));
        w.market.handshakes.remove(0);
        match off {
            Some(off) => fall(w, d, h, off),
            None => book(w, d, h),
        }
    }
}

/// A man hurt since the handshake: no club takes on an injured player.
fn hurt(w: &World, h: &Handshake) -> Option<Off> {
    let i = h.men().filter_map(|m| fo::index_of(w, m.0)).find(|&i| !fit(w, i))?;
    Some(Off { why: format!("{} is hurt", w.people[i].name), by: None })
}

/// Both clubs under the new cap with the trade on the books, or the one
/// that isn't. An AI club, or yours when your staff runs the cap, turns
/// salaries into bonuses to make it fit.
fn over_the_cap(w: &mut World, d: Date, h: &Handshake) -> Option<Off> {
    let ids: Vec<u32> = h.men().map(|m| m.0).collect();
    let at = fo::indices(w, &ids);
    let down = h.paydown.and_then(|(id, x)| at.get(&id).map(|&i| (i, x)));
    for k in 0..2 {
        let read = |w: &World| deals::books(w, h.club, &h.p, &at, down)[k];
        let mut b = read(w);
        if b.capped && !b.lifted && b.room_after < -1.0 && !fo::yours(w, b.team, Duty::Cap) {
            market::restructure_for(w, b.team, d, -b.room_after);
            b = read(w);
        }
        if b.capped && !b.lifted && b.room_after < -1.0 {
            let why =
                format!("it would have put the {} {} over the cap", w.nfl[b.team].name, fo::dollars(-b.room_after));
            return Some(Off { why, by: Some(b.team) });
        }
    }
    None
}

/// The trade goes on the books.
fn book(w: &mut World, d: Date, h: Handshake) {
    if let Some((pk, others)) = &h.pack {
        let Some(i) = h.p.give.players.first().and_then(|&id| fo::index_of(w, id)) else { return };
        trades::execute(w, d, h.p.other, h.club, i, pk, trades::Window::Agreed, others);
    } else {
        if let Some((id, share)) = h.paydown
            && let Some(i) = fo::index_of(w, id)
        {
            fo::finder::pay_down(w, h.club, i, share);
        }
        deals::execute_agreed(w, h.club, &h.p);
        if let Some((pick, cond, player)) = h.cond {
            w.front_office.trades.conditionals.push(deals::Conditional {
                pick,
                from: h.p.other,
                to: h.club,
                player,
                cond,
                season: w.year,
            });
        }
        if let Some((id, o)) = h.ext
            && let Some(i) = fo::index_of(w, id)
        {
            market::extend(w, i, &o, d);
        }
    }
    if let Some(t) = w.market.picks.trades.last_mut() {
        t.agreed = Some(h.date);
    }
    if let Some(me) = fo::club(w).filter(|t| h.clubs().contains(t)) {
        let text = format!("Your trade with the {} is official.", w.nfl[h.with(me)].name);
        let who = h.mens(w);
        fo::tell_about(w, d, text, false, &who);
    }
}

// --- How often AI clubs agree one -------------------------------------------------------------------------

/// How many days before the league year clubs start to agree trades: nobody
/// did between the November deadline and late January in 2016-2026.
const FIRST_DAY: i32 = 45;

/// How often clubs call each other on a day `left` days before the league
/// year, beside a day of the trade windows after it (`trades::trade_window`).
///
/// Real clubs agreed 8.5 trades of players a year between the deadline and
/// the new league year (2 to 13 in 2016-2026, 9.0 in 2022-2026; nflverse
/// `trades.csv`). In the five years with the day of the handshake (44
/// trades) 24 came in the last three days, 16 in the six before, 4 in the
/// week before that; the first one came on 30 January, one earlier than
/// that week every two years. The sizes are proposed, not confirmed.
pub(crate) fn calls(left: i32) -> f64 {
    match left {
        1..=3 => 0.09,
        4..=9 => 0.022,
        10..=15 => 0.006,
        16..=FIRST_DAY => 0.0015,
        _ => 0.0,
    }
}

/// The AI clubs' calls on a day between the deadline and the league year.
/// Whether any could have been made.
pub(crate) fn window(w: &mut World, d: Date) {
    let Some(day) = official(w).filter(|&day| calls(d.days_to(day)) > 0.0) else { return };
    trades::trade_window(w, d, trades::Window::Agreed);
    // The agents of the men allowed to look for a trade, each Tuesday.
    if d.weekday() == crate::calendar::Weekday::Tue && d.days_to(day) <= 15 {
        super::asks::shop(w, d, trades::Window::Agreed);
    }
}
