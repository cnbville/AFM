//! Trades at your club (lane 10): offers you make to another club's GM,
//! calls that come in from the AI's own trade windows, shopping a player
//! around the league, your trading block, and conditional picks. Every
//! answer comes from the other GM's own valuation (`trades::player_price`
//! and `pick_value`: his read of the players, his mode, his urgency
//! and the picks he has left), the same numbers his AI trades use, and an executed trade
//! keeps the cap rules the AI's do (the seller keeps the bonus).

use crate::calendar::date_text;
use crate::calendar::{Date, Kind, Loudness};
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::pro::{self, DeadWhy, Status, bargain, handshake, money, price, trades};

/// A draft pick as a trade names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pick {
    pub year: i32,
    pub round: u32,
    /// The club whose pick it was originally (the earner of a comp pick).
    pub orig: usize,
    /// A compensatory pick (tradable from 2017, real).
    #[serde(default)]
    pub comp: bool,
}

/// A condition on a pick (real deals: "a 2027 third that becomes a second
/// if he plays 60% of the snaps"): met, the pick moves up a round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Condition {
    /// He dresses for at least this many games.
    Games(u32),
    /// He starts at least this many games.
    Starts(u32),
    /// He makes the Pro Bowl.
    ProBowl,
    /// A season term (lane N2; `folk::terms`): his snap share, his
    /// numbers, an honor ("60% of the snaps", real deals' favourite).
    Term(crate::world::folk::usage::Usage),
}

impl Condition {
    pub fn words(self) -> String {
        match self {
            Condition::Games(n) => format!("if he plays in {n} {}", crate::world::folk::noun(n, "game")),
            Condition::Starts(n) => format!("if he starts {n} {}", crate::world::folk::noun(n, "game")),
            Condition::ProBowl => "if he makes the Pro Bowl".into(),
            Condition::Term(u) => format!("if he reaches {}", crate::world::folk::terms::words(&u)),
        }
    }
}

/// One side of a trade: players by id and picks, with an optional
/// condition on one pick tied to a player the other side receives.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Side {
    pub players: Vec<u32>,
    pub picks: Vec<Pick>,
}

/// A trade offer between your club and another.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Proposal {
    pub other: usize,
    /// What you send.
    pub give: Side,
    /// What you get.
    pub get: Side,
    /// A condition on one of your picks: (the pick, the condition, the
    /// player it reads, a player you receive).
    #[serde(default)]
    pub conditional: Option<(Pick, Condition, u32)>,
}

/// A conditional pick on the books, settled after the season.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Conditional {
    pub pick: Pick,
    pub from: usize,
    pub to: usize,
    pub player: u32,
    pub cond: Condition,
    /// The season the condition reads.
    pub season: i32,
}

/// A call from another club about one of your players.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Call {
    pub date: Date,
    pub until: Date,
    pub buyer: usize,
    pub player: u32,
    pub picks: Vec<Pick>,
    pub answered: bool,
    /// You turned it down (else a call that is answered and no trade ran out).
    #[serde(default)]
    pub declined: bool,
}

/// Your trade desk.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TradeDesk {
    pub calls: Vec<Call>,
    pub conditionals: Vec<Conditional>,
    /// Your trading block: players you let the league know are available.
    pub block: Vec<u32>,
    /// Trades you made (their text, newest last).
    pub made: Vec<(Date, String)>,
    /// The trade finder: one request for each man you're shopping
    /// (TF1-TF19), oldest first.
    pub shops: Vec<super::finder::Shop>,
    /// Saves from before several men could be shopped at once held one
    /// request here; `World::after_load` moves it into `shops`.
    #[serde(rename = "shop", skip_serializing)]
    pub one_shop: Option<super::finder::Shop>,
    /// GMs who caught you bluffing, until when (TF8).
    pub distrust: Vec<(usize, Date)>,
}

/// The other GM's answer.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Answer {
    pub accept: bool,
    pub text: String,
    /// What he'd want added from your side to say yes.
    pub counter: Option<Vec<Pick>>,
    /// What each side is worth to you (what you give, what you get).
    pub points: (f64, f64),
    /// Not close: he gets less than half of what he gives
    /// (a lowball to a talk, live talks lane N5b).
    #[serde(skip)]
    pub far: bool,
}

/// The trade deadline on the world's clock: its day and day minute (4 PM
/// Eastern).
pub(crate) fn deadline(w: &World) -> (Date, u16) {
    crate::calendar::zone::world_day(w.dates.trade_deadline)
}

/// Whether a trade made now is official now: from the hour the new league
/// year opens (4 PM Eastern) to the hour of the trade deadline. Outside it
/// clubs can still agree one, which waits for the next league year
/// (`pro::handshake`). `played` is the first minute the day hasn't played,
/// so it stands past an hour's own minute once that has struck.
pub fn window_open(w: &World) -> bool {
    let now = (w.today, w.played);
    now > crate::calendar::zone::world_day(w.dates.league_year) && now <= deadline(w)
}

/// The league's cap room a club has for a man it trades for today, in the
/// league year the trade counts for: what it has agreed already is spent
/// while trades wait for that year.
pub fn room_for(w: &World, t: usize) -> f64 {
    let year = handshake::first_year(w);
    let agreed = if window_open(w) { 0.0 } else { pro::market::agreed(w, t, year) };
    pro::cap_room(w, t, year) - agreed
}

/// The first draft whose picks can still be traded.
pub(crate) fn first_draft(w: &World) -> i32 {
    if w.today < w.dates.draft[0].date { w.year } else { w.year + 1 }
}

/// Every pick a club can trade over the next three drafts (comp picks of the
/// coming draft from 2017), without those it has promised in a trade that
/// waits for the league year.
pub fn picks_of(w: &World, t: usize) -> Vec<Pick> {
    let first = first_draft(w);
    let teams = w.nfl.len();
    let mut v = Vec::new();
    for y in first..first + 3 {
        let rounds = crate::world::franchise::draft_rounds(y);
        for round in 1..=rounds {
            for orig in 0..teams {
                if w.market.picks.owner_of(y, round, orig) == t
                    && crate::world::franchise::active_in(w, orig, y.min(w.year + 1))
                {
                    v.push(Pick { year: y, round, orig, comp: false });
                }
            }
        }
    }
    if first >= 2017 {
        for c in w.market.picks.comp.iter().filter(|c| c.owner == t && c.year == first) {
            v.push(Pick { year: c.year, round: c.round, orig: c.team, comp: true });
        }
    }
    if !w.market.handshakes.is_empty() {
        v.retain(|p| !handshake::pledged(w, p));
    }
    v
}

pub(crate) fn owns(w: &World, t: usize, p: &Pick) -> bool {
    if p.comp {
        w.market.picks.comp.iter().any(|c| c.year == p.year && c.round == p.round && c.team == p.orig && c.owner == t)
    } else {
        w.market.picks.owner_of(p.year, p.round, p.orig) == t
    }
}

/// What a pick is worth to club `t` in a trade: its price to the GM
/// (`trades::pick_value`), more when the club has few picks in that draft and
/// less when it has many (`trades::spare`).
///
/// Yours are read at the price alone: what a pick is worth to you beyond what
/// it would fetch is your own call, and your staff's points stay the same
/// whatever you hold.
pub fn pick_points(w: &World, t: usize, p: &Pick) -> f64 {
    PickReader::new(w).points(t, p)
}

/// Picks priced one after another on one day: where a draft's picks are
/// expected to fall, and how many of them a club holds, are worked out once.
pub(crate) struct PickReader<'a> {
    w: &'a World,
    places: pro::pick_place::Places,
    held: std::cell::RefCell<Vec<((usize, i32), usize)>>,
}

impl<'a> PickReader<'a> {
    pub(crate) fn new(w: &'a World) -> Self {
        PickReader { w, places: Default::default(), held: Default::default() }
    }

    /// What a pick is worth to club `t` (`pick_points`).
    pub(crate) fn points(&self, t: usize, p: &Pick) -> f64 {
        let price = trades::value_at(self.w, t, p.year, self.places.number(self.w, p));
        if self.w.seat_club(t) {
            return price;
        }
        // One it doesn't hold would be one more.
        let held = self.held(t, p.year) + usize::from(!owns(self.w, t, p));
        price * trades::spare(held, crate::world::franchise::draft_rounds(p.year))
    }

    /// What the whole league makes of it (`trades::league_pick`).
    pub(crate) fn league(&self, p: &Pick) -> f64 {
        trades::league_at(self.w, p.year, self.places.number(self.w, p))
    }

    fn held(&self, t: usize, year: i32) -> usize {
        let mut known = self.held.borrow_mut();
        if let Some(x) = known.iter().find(|x| x.0 == (t, year)) {
            return x.1;
        }
        let n = trades::picks_held(self.w, t, year);
        known.push(((t, year), n));
        n
    }
}

/// A star's price, in picks.
const STARS: f64 = 800.0;

/// Whether a club puts one of its picks up for what comes to `value`: a first
/// of a later draft than the next one, or a second two drafts further on, goes
/// for a star alone (`STARS`). Whatever a chart takes off it for the wait, the
/// club's owner and its fans see a first gone. Of the trades of one man for
/// picks, 2011-2026, a first of a later draft was in 4 of the 19 for 800 points
/// or more and in one of the 533 for less (Wentz 2021, a second that became a
/// first), and a second two drafts on in none
/// (`data/real-world/trade_offers.json`). Proposed, not confirmed.
///
/// Before, a club with few picks left in the near drafts gave a first two
/// drafts off, a middling third on the chart, for a right tackle.
pub(crate) fn puts_up(w: &World, p: &Pick, value: f64) -> bool {
    p.year - first_draft(w) < p.round as i32 || value >= STARS
}

/// A player's trade value to club `t` (his surplus over his deal).
pub fn player_points(w: &World, t: usize, i: usize) -> f64 {
    trades::player_price(w, t, i)
}

/// How likely a condition is met, as the GM sees it: a starter plays and
/// starts, a backup may not.
pub(crate) fn met_chance(w: &World, t: usize, i: usize, c: Condition) -> f64 {
    let pos = w.people[i].player.position;
    let slots = crate::league::depth_slots(pos);
    let better = w.clubs[t]
        .depth
        .get(pos.index())
        .map_or(0, |d| d.iter().filter(|&&j| j != i && pro::grade(w, t, j) > pro::grade(w, t, i)).count());
    let starter = better < slots.starters.max(1);
    let healthy = 0.85;
    match c {
        Condition::Games(n) => {
            if starter {
                healthy
            } else {
                clamp(0.6 - 0.02 * n as f64, 0.15, 0.6)
            }
        }
        Condition::Starts(n) => {
            if starter {
                healthy * clamp(1.2 - 0.04 * n as f64, 0.3, 1.0)
            } else {
                clamp(0.3 - 0.015 * n as f64, 0.05, 0.3)
            }
        }
        Condition::ProBowl => clamp((crate::world::pro::market::consensus(w, i) - 78.0) / 20.0, 0.02, 0.6),
        Condition::Term(u) => {
            use crate::world::folk::terms;
            terms::likely(w, terms::Who::Player(w.people[i].player.id), &u, w.year) * healthy
        }
    }
}

/// A side's men by their places in the world.
fn men_of(s: &Side, at: &std::collections::HashMap<u32, usize>) -> Vec<usize> {
    s.players.iter().filter_map(|id| at.get(id)).copied().collect()
}

/// What club `t` gives up and what it gets in a deal that takes `out` from it
/// and brings it `inn`, in the one currency both are priced in: its men by
/// what they add to its lineup with the others in the deal moved
/// (`price::leaves`, `price::comes`), its picks by `pick_points`. Three
/// sevenths are 24 points and a man worth a fourth 60, to every GM.
pub(crate) fn sides(
    w: &World,
    t: usize,
    out: &Side,
    inn: &Side,
    at: &std::collections::HashMap<u32, usize>,
) -> (f64, f64) {
    let (gone, here) = (men_of(out, at), men_of(inn, at));
    let read = PickReader::new(w);
    let picks = |s: &Side| s.picks.iter().map(|p| read.points(t, p)).sum::<f64>();
    (price::leaves(w, t, &gone).iter().sum::<f64>() + picks(out), price::comes(w, t, &gone, &here) + picks(inn))
}

/// Checks a proposal against the rules: who owns what, the no-trade
/// clauses, the injured, both caps after the deal. Between the deadline and
/// the new league year a man must be healthy and under contract by the day
/// the trade counts, and nothing in it may be promised elsewhere.
pub(crate) fn check(
    w: &World,
    me: usize,
    p: &Proposal,
    at: &std::collections::HashMap<u32, usize>,
) -> Result<(), String> {
    check_paid(w, me, p, at, None)
}

/// The same with a share of one man's base this year paid down by you (the
/// trade finder's pay-down): the buyer's cap takes the lower salary, yours
/// keeps the rest.
pub(crate) fn check_paid(
    w: &World,
    me: usize,
    p: &Proposal,
    at: &std::collections::HashMap<u32, usize>,
    paydown: Option<(usize, f64)>,
) -> Result<(), String> {
    let later = handshake::official(w);
    let year = handshake::first_year(w);
    let o = p.other;
    if o == me || !crate::world::franchise::active_in(w, o, w.year) {
        return Err("Pick another club.".into());
    }
    if p.give.players.is_empty() && p.give.picks.is_empty() || p.get.players.is_empty() && p.get.picks.is_empty() {
        return Err("A trade needs something going each way.".into());
    }
    for (side, t) in [(&p.give, me), (&p.get, o)] {
        for id in &side.players {
            let &i = at.get(id).ok_or("A player in the deal is gone.")?;
            let c = w.people[i].pro.as_ref().ok_or("Not a pro.")?;
            if c.team != Some(t) {
                return Err(format!("{} isn't on the {}.", w.people[i].name, w.nfl[t].name));
            }
            if handshake::spoken(w, *id) {
                return Err(format!("{} is already in a trade that waits for the new league year.", w.people[i].name));
            }
            if (c.status == Status::Reserve || c.out_weeks > 0) && !handshake::fit(w, i) {
                return Err(match later {
                    None => format!("{} is hurt: no club takes on an injured player.", w.people[i].name),
                    Some(day) => format!(
                        "{} won't be healthy when the trade would become official on {}.",
                        w.people[i].name,
                        crate::calendar::date_words(day)
                    ),
                });
            }
            if c.contract.as_ref().is_none_or(|k| k.team != t || k.last_year() < year) {
                return Err(match later {
                    None => format!("{} has no contract to trade.", w.people[i].name),
                    Some(_) => format!(
                        "{}'s contract runs out before the trade could become official. Sign him again or tag him first.",
                        w.people[i].name
                    ),
                });
            }
            // Your own player's clause (minor bug 327): he waives it only to
            // go to a better club, the test `evaluate` puts to the other
            // club's man. Here it covers an answered call too.
            if t == me && waives_not(w, i, me, o) {
                return Err(format!(
                    "{} has a no-trade clause and won't waive it to go to the {}.",
                    w.people[i].name, w.nfl[o].name
                ));
            }
        }
        for pk in &side.picks {
            if !owns(w, t, pk) {
                return Err(format!("The {} don't own that pick.", w.nfl[t].name));
            }
            if handshake::pledged(w, pk) {
                return Err(format!("The {} have already promised that pick in a trade.", w.nfl[t].name));
            }
            if pk.comp && pk.year < 2017 {
                return Err("Compensatory picks can't be traded before 2017.".into());
            }
        }
    }
    if let Some((pk, _, pid)) = &p.conditional {
        if !p.give.picks.contains(pk) || !p.get.players.contains(pid) {
            return Err("A condition sits on one of your picks and reads a player you receive.".into());
        }
        if pk.round <= 1 {
            return Err("A first-round pick can't move up a round.".into());
        }
        if pk.year <= year {
            return Err("A conditional pick must be in a later draft than this season.".into());
        }
    }
    // Both caps after the deal, on the books the screen shows (`books`).
    // The league's cap for both, as in the AI's own trades
    // (`trades::cap_fits`): the reserve a staff holds back in the spring is
    // for signings (minor bug 87). Sandbox mode's cap switch lifts your
    // side only: the other GM stays under his cap. A trade that waits for the
    // league year is read on next year's cap: the other GM won't agree to
    // what he can't fit, and you have until then to make room.
    let (sent, got) = (men_of(&p.give, at), men_of(&p.get, at));
    for b in books(w, me, p, at, paydown) {
        if later.is_some() && b.team == me {
            continue;
        }
        // The other club turns salaries into bonuses for a man who would
        // start there (`trades::finds_room`).
        let finds = |short: f64| b.team != me && trades::finds_room(w, o, &got, &sent, short);
        if later.is_some() && year > w.year {
            let after = b.next_room_after - b.agreed;
            if money::capped(year) && !b.lifted && after < -1.0 && !finds(-after) {
                return Err(format!(
                    "The {} would be {} over next year's cap after the deal.",
                    w.nfl[b.team].name,
                    super::dollars(-after)
                ));
            }
            continue;
        }
        let short = b.agreed - b.room_after;
        if b.capped && !b.lifted && short > 1.0 && !finds(short) {
            return Err(format!(
                "The {} would be {} over the cap after the deal.",
                w.nfl[b.team].name,
                super::dollars(short)
            ));
        }
    }
    Ok(())
}

/// One club's cap in a trade, this league year and next (the trade
/// screen's two cap panels, NFL-003). The one reader of what a proposal
/// does to both clubs' books: `check_paid` holds each club to it, and the
/// screen shows it. Each man's share comes from `trades::trade_cost`: the
/// club that sends him keeps what it has paid him this year and his
/// bonus's proration (part of it on next year's cap from 1 June); the club
/// that takes him carries the pay still to come, and next year's pay.
/// While only the 51 biggest hits count, the room after is read on that
/// rule (`pro::payroll_after`), so it isn't always the room less the change.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct Books {
    pub team: usize,
    /// A league year with a cap (not 1993's or 2010's).
    pub capped: bool,
    /// Sandbox mode's cap switch is on for this club (yours only).
    pub lifted: bool,
    /// The cap with this club's carryover.
    pub limit: f64,
    pub carryover: f64,
    /// What counts on its cap today, and the room left.
    pub committed: f64,
    pub room: f64,
    /// Of the men it sends: pay it has handed out that stays on its cap,
    /// and bonus proration that lands on this year's cap.
    pub kept_paid: f64,
    pub kept_bonus: f64,
    /// Of the men it takes: the pay still to come this year.
    pub taken_on: f64,
    /// What counts after the deal, the change and the room left.
    pub committed_after: f64,
    pub change: f64,
    pub room_after: f64,
    /// Next league year: its cap as the league projects it, with what this
    /// season leaves once its books have closed (`pro::carried_into`, inside
    /// `next_limit`), what counts today, the change (next year's pay of the men it takes, less the
    /// men it sends, with any bonus that lands there) and the room after.
    pub next_limit: f64,
    pub next_carryover: f64,
    pub next_committed: f64,
    pub next_kept_bonus: f64,
    pub next_change: f64,
    pub next_room_after: f64,
    /// What this club's other agreed trades and signings will take of the
    /// room in the year this one counts for, while trades wait for the new
    /// league year (nothing once they can be made).
    pub agreed: f64,
}

/// Both clubs' books after a proposal: yours first, then the other
/// club's. `paydown` is the trade finder's share of one man's base you pay.
pub fn books(
    w: &World,
    me: usize,
    p: &Proposal,
    at: &std::collections::HashMap<u32, usize>,
    paydown: Option<(usize, f64)>,
) -> [Books; 2] {
    let (year, d) = (w.year, w.today);
    let first = handshake::first_year(w);
    let o = p.other;
    let men = |s: &Side| -> Vec<(usize, trades::TradeCost, f64)> {
        s.players
            .iter()
            .filter_map(|id| at.get(id).copied())
            .filter_map(|i| {
                let k = w.people[i].pro.as_ref()?.contract.as_ref()?;
                let down = paydown.filter(|x| x.0 == i).map_or(0.0, |x| super::finder::paydown_amount(w, i, x.1));
                Some((i, trades::trade_cost(w, k, d), down))
            })
            .collect()
    };
    let (mine, theirs) = (men(&p.give), men(&p.get));
    let one = |t: usize, out: &[(usize, trades::TradeCost, f64)], inn: &[(usize, trades::TradeCost, f64)]| {
        let gone: Vec<usize> = out.iter().map(|x| x.0).collect();
        // A trade that counts from the next league year leaves this one's
        // books alone.
        let now: &[usize] = if first > year { &[] } else { &gone };
        let down: f64 = out.iter().map(|x| x.2).sum();
        let (down_now, down_next) = if first > year { (0.0, down) } else { (down, 0.0) };
        let off: f64 = inn.iter().map(|x| x.2).sum();
        let kept_paid: f64 = out.iter().map(|x| x.1.seller_now - x.1.seller_bonus).sum::<f64>() + down_now;
        let kept_bonus: f64 = out.iter().map(|x| x.1.seller_bonus).sum();
        let next_kept_bonus: f64 = out.iter().map(|x| x.1.seller_next).sum::<f64>() + down_next;
        let hits: Vec<f64> = if first > year { vec![] } else { inn.iter().map(|x| x.1.buyer - x.2).collect() };
        let mut next_hits: Vec<f64> = inn.iter().map(|x| x.1.buyer_next).collect();
        if let Some(h) = next_hits.first_mut().filter(|_| first > year) {
            *h -= off;
        }
        let committed = pro::payroll(w, t, year);
        let room = pro::cap_room(w, t, year);
        let limit = committed + room;
        let committed_after = pro::payroll_after(w, t, year, now, &hits) + kept_paid + kept_bonus;
        let next_committed = pro::payroll(w, t, year + 1);
        let next_room = pro::cap_room(w, t, year + 1);
        let next_after = pro::payroll_after(w, t, year + 1, &gone, &next_hits) + next_kept_bonus;
        Books {
            team: t,
            capped: money::capped(year),
            lifted: super::cap_lifted(w, t),
            limit,
            carryover: pro::carried_into(w, t, year),
            committed,
            room,
            kept_paid,
            kept_bonus,
            taken_on: hits.iter().sum(),
            committed_after,
            change: committed_after - committed,
            room_after: limit - committed_after,
            next_limit: next_committed + next_room,
            next_carryover: pro::carried_into(w, t, year + 1),
            next_committed,
            next_kept_bonus,
            next_change: next_after - next_committed,
            next_room_after: next_committed + next_room - next_after,
            agreed: if handshake::official(w).is_some() { pro::market::agreed(w, t, first) } else { 0.0 },
        }
    };
    [one(me, &mine, &theirs), one(o, &theirs, &mine)]
}

/// The trade screen's read of a proposal as it's built: both clubs' books
/// and, if the rules stop it today, why (a hurt man, a clause, a cap). Nothing is asked of the other GM.
pub fn read(w: &World, p: &Proposal) -> Result<([Books; 2], Option<String>), String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    if p.other == me || p.other >= w.nfl.len() {
        return Err("Pick another club.".into());
    }
    let at = super::indices(w, &ids(p));
    let stop = check(w, me, p, &at).err();
    Ok((books(w, me, p, &at, None), stop))
}

/// A player with a no-trade clause at club `from` who won't waive it to go
/// to club `to`: he waives it only for a club two points stronger. A man
/// who asked out waives it for any club, or, tired of losing, for a
/// stronger one.
pub(crate) fn waives_not(w: &World, i: usize, from: usize, to: usize) -> bool {
    let Some(c) = w.people[i].pro.as_ref() else { return false };
    if !c.contract.as_ref().is_some_and(|k| k.no_trade) {
        return false;
    }
    if crate::world::ten::headhunter::asked_for(w, i) == Some(to) {
        return false;
    }
    let better = w.nfl[to].strength() - w.nfl[from].strength();
    if c.wants_out {
        return c.open_ask().is_some_and(|a| a.why == pro::asks::Reason::Losing) && better <= 0.0;
    }
    better < 2.0
}

fn ids(p: &Proposal) -> Vec<u32> {
    p.give.players.iter().chain(p.get.players.iter()).copied().collect()
}

/// What the other GM needs in a deal where he gives `gives`, in picks: he
/// wants to come out ahead by a tenth of it, 40 points at the most (a GM
/// fleeced by you before asks more, a GM who fleeced you less).
///
/// Before, it was a quarter of a deal under 160 points and never less than
/// 8, the whole of a seventh and half of a sixth, which is what most real
/// men bring: nobody could offer you one for a backup. Proposed, not
/// confirmed.
pub(crate) fn margin(w: &World, o: usize, me: usize, gives: f64) -> f64 {
    let fleece = w.market.fleece.get(o).and_then(|v| v.get(me)).copied().unwrap_or(0.0);
    // A GM who caught you bluffing (TF8), or whose agreed trade you backed
    // out of, wants more from you for a year, each time.
    let times = w.front_office.trades.distrust.iter().filter(|&&(t, until)| t == o && w.today <= until).count();
    let burned = 60.0 * times as f64;
    (40.0 + (fleece / 5000.0).clamp(0.0, 0.3) * 400.0 + burned) * clamp(gives / 400.0, 0.0, 1.0)
}

/// The other GM's answer to your offer, without making it.
///
/// One who finds that you ask for too much says what he would do: which of
/// his picks to leave out (`within`), or what he would give instead, a first of
/// a later draft only for a star (`puts_up`). Before, he only ever asked for
/// more of your picks, and past twice what he was getting he said "That isn't
/// close" and no more.
pub fn evaluate(w: &World, p: &Proposal) -> Result<Answer, String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let at = super::indices(w, &ids(p));
    check(w, me, p, &at)?;
    let o = p.other;
    let (asked, sent) = (men_of(&p.get, &at), men_of(&p.give, &at));
    let read = PickReader::new(w);
    let value = |x: &Pick| read.points(o, x);
    let mut gets = price::comes(w, o, &asked, &sent) + p.give.picks.iter().map(value).sum::<f64>();
    // A conditional pick is worth what it's likely to become.
    if let Some((pk, cond, pid)) = p.conditional
        && let Some(&i) = at.get(&pid)
    {
        let up = Pick { round: pk.round - 1, ..pk };
        let chance = met_chance(w, me, i, cond);
        gets += chance * (value(&up) - value(&pk));
    }
    // A man you ask for costs what the other clubs would pay for him when
    // that is more than his own club makes of him, and the signing bonus it
    // has just paid him.
    let men: Vec<(usize, f64, f64)> = asked
        .iter()
        .zip(price::leaves(w, o, &asked))
        .map(|(&i, own)| (i, trades::parting(w, o, me, i, own), own + bargain::sunk_bonus(w, i)))
        .collect();
    let picks: f64 = p.get.picks.iter().map(value).sum();
    let lost = men.iter().map(|m| m.1).sum::<f64>();
    let gives = picks + lost;
    let own = picks + men.iter().map(|m| m.2).sum::<f64>();
    let need = margin(w, o, me, gives);
    let yours = sides(w, me, &p.give, &p.get, &at);
    // No-trade clauses: a player can waive his for a better club.
    for id in &p.get.players {
        let i = at[id];
        if waives_not(w, i, o, me) {
            return Ok(Answer {
                accept: false,
                text: format!("{} has a no-trade clause and won't waive it to come to you.", w.people[i].name),
                counter: None,
                points: yours,
                far: false,
            });
        }
    }
    let gm = &w.clubs[o].office.gm;
    let team = w.nfl[o].name;
    let says = |text: String| format!("{}, the {team} GM: \"{text}\"", gm.name);
    // A pick he keeps for a star, whatever it comes to on his chart.
    let kept = p.get.picks.iter().filter(|x| !puts_up(w, x, gets)).min_by_key(|x| (x.round, x.year));
    // What their own call offers for him, or less of it, is a yes: a counter
    // never loses you what they already offered.
    if kept.is_none() && gets - gives >= need || called(w, p) {
        let text = says("We can do that.".into());
        return Ok(Answer { accept: true, text, counter: None, points: yours, far: false });
    }
    // Short: the cheapest of your picks (to you) that closes the gap.
    let short = need - (gets - gives);
    let left = picks_of(w, me).into_iter().filter(|x| !p.give.picks.contains(x));
    let mine: Vec<(Pick, f64, f64)> = left.map(|x| (x, value(&x), read.points(me, &x))).collect();
    let mut best: Option<(Vec<Pick>, f64)> = None;
    for (k, &(a, va, ca)) in mine.iter().enumerate() {
        if va >= short && best.as_ref().is_none_or(|x| ca < x.1) {
            best = Some((vec![a], ca));
        }
        for &(b, vb, cb) in &mine[k + 1..] {
            if va + vb >= short && best.as_ref().is_none_or(|x| ca + cb < x.1) {
                best = Some((vec![a, b], ca + cb));
            }
        }
    }
    let far = gives > 0.0 && gets < gives * 0.5;
    let best = best.filter(|_| !far && kept.is_none()).map(|b| b.0);
    // Your offer beats his own price, not the other clubs': he says so.
    let others = men.iter().max_by(|a, b| (a.1 - a.2).same_cmp(&(b.1 - b.2))).filter(|_| gets - own >= need).map_or(
        String::new(),
        |m| {
            let name = &w.people[m.0].name;
            format!("Other clubs would give us more for {name}. ")
        },
    );
    // The same deal with fewer of his picks.
    let fewer = within(w, (o, me), p, lost, gets).map(|keeps| {
        let out: Vec<&Pick> = p.get.picks.iter().filter(|x| !keeps.contains(x)).collect();
        listed(out.iter().map(|x| his_words(w, o, x)))
    });
    let adds = best.as_ref().map(|extra| listed(extra.iter().map(|x| pick_words(w, x))));
    let why = match kept {
        Some(x) => format!("We don't put a future {}-round pick in for that. ", round_word(x.round)),
        None if others.is_empty() => "That's more than we can give you. ".into(),
        None => others.clone(),
    };
    let text = match (adds, fewer) {
        (Some(add), Some(out)) => format!("{others}Add {add}, or leave out {out}, and we have a deal."),
        (Some(add), None) => format!("{others}Add {add} and we have a deal."),
        (None, Some(out)) => format!("{why}Leave out {out} and we have a deal."),
        (None, None) => match instead(w, (o, me), p, gets) {
            Some(picks) => format!("{why}We'd do it for {picks}."),
            None if kept.is_some() => why.trim_end().into(),
            None if far => format!("{others}That isn't close. We'd be giving you a lot more than we get."),
            None => format!("{others}We'd need more than you can put together in picks."),
        },
    };
    Ok(Answer { accept: false, text: says(text), counter: best, points: yours, far })
}

/// The picks you ask for that the other GM (`o`) would still send when all of
/// them are too many, or one is a pick he keeps for a star: of every choice of
/// them that leaves him his margin, the one worth the most to you. `lost` is
/// what the men he sends are worth to him, `gets` all you send. `None` when no
/// such deal has anything in it for you, or when none of his picks is in the
/// way.
fn within(w: &World, (o, me): (usize, usize), p: &Proposal, lost: f64, gets: f64) -> Option<Vec<Pick>> {
    if p.get.picks.is_empty() {
        return None;
    }
    let up = p.get.picks.iter().filter(|x| puts_up(w, x, gets));
    let read = PickReader::new(w);
    let mut all: Vec<(Pick, f64, f64)> = up.map(|x| (*x, read.points(o, x), read.points(me, x))).collect();
    // Of a longer list than this its best picks count.
    all.sort_by(|a, b| b.1.same_cmp(&a.1));
    all.truncate(12);
    let least = usize::from(p.get.players.is_empty());
    let chosen = |set: usize| all.iter().enumerate().filter(move |(k, _)| set >> k & 1 == 1).map(|(_, x)| x);
    let fits = (least..1 << all.len()).filter_map(|set| {
        let (his, yours) = chosen(set).fold((lost, 0.0), |a, x| (a.0 + x.1, a.1 + x.2));
        (gets - his >= margin(w, o, me, his)).then_some((set, yours))
    });
    let (set, _) = fits.max_by(|a, b| a.1.same_cmp(&b.1).then(b.0.cmp(&a.0)))?;
    Some(chosen(set).map(|x| x.0).collect())
}

/// What the other GM would give for what you send when nothing on your list
/// of his picks fits, in his own picks.
fn instead(w: &World, (o, me): (usize, usize), p: &Proposal, gets: f64) -> Option<String> {
    if !p.get.players.is_empty() {
        return None;
    }
    let most = gets - margin(w, o, me, gets);
    if most < trades::LATE_PICK {
        return None;
    }
    // The price the picks come near is a little under the most he can give.
    let lim = bargain::Limits { top: most, ..Default::default() };
    let paid = bargain::in_picks_for(w, (o, me), most / 1.08, &lim)?;
    Some(listed(paid.picks.iter().map(|x| his_words(w, o, x))))
}

/// A pick as the GM of club `o` names it: "our 2027 second-round pick".
fn his_words(w: &World, o: usize, p: &Pick) -> String {
    if p.orig == o && !p.comp { format!("our {} {}-round pick", p.year, round_word(p.round)) } else { pick_words(w, p) }
}

/// "a, b and c".
fn listed(all: impl Iterator<Item = String>) -> String {
    let mut v: Vec<String> = all.collect();
    match v.pop() {
        Some(last) if !v.is_empty() => format!("{} and {last}", v.join(", ")),
        last => last.unwrap_or_default(),
    }
}

/// "the Bears' 2027 round 2 pick", "your own 2027 round 4 pick".
pub fn pick_words(w: &World, p: &Pick) -> String {
    let whose = format!("{} ", pro::possessive(w.nfl[p.orig].name));
    format!("the {whose}{} {}-round {}pick", p.year, round_word(p.round), if p.comp { "compensatory " } else { "" })
}

/// A draft round as the wire writes it ("fourth").
pub fn round_word(r: u32) -> &'static str {
    ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "11th", "12th"]
        .get(r.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("late")
}

/// A trade that asks no more than a call of theirs already offers: the man
/// they called about for picks out of that call, whatever else you add.
fn called(w: &World, p: &Proposal) -> bool {
    p.get.players.is_empty()
        && !p.get.picks.is_empty()
        && p.conditional.is_none()
        && w.front_office.trades.calls.iter().any(|c| {
            !c.answered
                && c.buyer == p.other
                && p.give.players == [c.player]
                && p.get.picks.iter().all(|pk| c.picks.contains(pk))
        })
}

/// Makes the trade if the other GM says yes: at once while trades can be
/// made, else as a handshake that waits for the new league year.
pub fn propose(w: &mut World, p: &Proposal) -> Result<Answer, String> {
    let a = evaluate(w, p)?;
    if !a.accept {
        return Ok(a);
    }
    let me = super::club(w).unwrap();
    // Their doctors had him in before they called (`trades::close_deal`).
    let h = handshake::between(w, me, p.clone());
    let h = handshake::Handshake { examined: h.examined || called(w, p), ..h };
    // Every call about a man who goes is over.
    for c in w.front_office.trades.calls.iter_mut() {
        c.answered |= p.give.players.contains(&c.player);
    }
    make(w, h);
    Ok(a)
}

/// Books a trade both clubs said yes to, or agrees it for the new league
/// year when none can be made today. Returns the wire's line.
pub(crate) fn make(w: &mut World, h: handshake::Handshake) -> String {
    if handshake::official(w).is_some() {
        let id = h.p.give.players.first().or(h.p.get.players.first()).copied();
        let text = handshake::agree(w, h);
        super::note(w, text.clone(), id);
        return text;
    }
    execute(w, h.club, &h.p);
    w.front_office.trades.made.last().map(|x| x.1.clone()).unwrap_or_default()
}

/// A condition on a pick as the wire writes it.
pub(crate) fn cond_words(pk: &Pick, c: Condition) -> String {
    format!(
        " (the {} {}-round pick becomes a {}-round pick {})",
        pk.year,
        round_word(pk.round),
        round_word(pk.round - 1),
        c.words()
    )
}

/// A trade as the league wire writes it, from `club`'s side: "quarterback
/// Jared Goff and a 2022 first-round pick to the Rams for ...".
pub(crate) fn words(w: &World, club: usize, p: &Proposal) -> String {
    let at = super::indices(w, &ids(p));
    let side = |s: &Side, giver: usize| -> String {
        let mut v: Vec<String> = s.players.iter().filter_map(|id| at.get(id)).map(|&i| pro::describe(w, i)).collect();
        v.extend(s.picks.iter().map(|x| {
            if x.orig == giver {
                format!("a {} {}-round {}pick", x.year, round_word(x.round), if x.comp { "compensatory " } else { "" })
            } else {
                pick_words(w, x)
            }
        }));
        match v.len() {
            0 => "nothing".to_string(),
            1 => v[0].clone(),
            _ => {
                let last = v.pop().unwrap();
                format!("{} and {last}", v.join(", "))
            }
        }
    };
    let cond = p.conditional.map_or(String::new(), |(pk, c, _)| cond_words(&pk, c));
    format!("{} to the {} for {}{cond}", side(&p.give, club), w.nfl[p.other].name, side(&p.get, p.other))
}

/// Executes a trade between your club and another: players move with
/// their contracts, the seller keeps each player's bonus on its cap, picks
/// change hands, a conditional pick goes on the books.
///
/// Private on purpose: every trade of yours goes through `propose` or an
/// answered call, so the other GM's yes and both caps always hold (minor
/// bug 323: the cutdown swap called this directly).
pub(crate) fn execute(w: &mut World, me: usize, p: &Proposal) {
    book(w, me, p, false);
}

/// The same for a trade that waited for the league year: the league heard of
/// it the day the clubs shook hands.
pub(crate) fn execute_agreed(w: &mut World, me: usize, p: &Proposal) {
    book(w, me, p, true);
}

fn book(w: &mut World, me: usize, p: &Proposal, agreed: bool) {
    let d = w.today;
    let year = w.year;
    let june1 = pro::after_june1(w, d);
    let o = p.other;
    let at = super::indices(w, &ids(p));
    // The text, as the league wire runs it, written before anyone moves
    // (each player with the club he leaves).
    let text = format!("The {} trade {}.", w.nfl[me].name, words(w, me, p));
    let mut moved: Vec<(usize, usize, usize)> = Vec::new();
    for (side, from, to) in [(&p.give, me, o), (&p.get, o, me)] {
        for id in &side.players {
            moved.push((at[id], from, to));
        }
    }
    for &(i, from, to) in &moved {
        move_player(w, i, from, to, d, june1);
    }
    for (side, to) in [(&p.give, o), (&p.get, me)] {
        for pk in &side.picks {
            move_pick(w, pk, to);
        }
    }
    trades::settle_cap(w, o, d);
    if let Some((pk, cond, pid)) = p.conditional {
        w.front_office.trades.conditionals.push(Conditional {
            pick: pk,
            from: me,
            to: o,
            player: pid,
            cond,
            season: year,
        });
    }
    let big = moved.iter().any(|&(i, _, _)| pro::market::consensus(w, i) >= 82.0);
    let (loud, line) = if agreed {
        (Loudness::Small, format!("Official with the new league year: {}", crate::text::lower_first(&text)))
    } else {
        (if big { Loudness::Big } else { Loudness::Medium }, text.clone())
    };
    let mut e = crate::calendar::Event::new(d, crate::calendar::Level::Nfl, Kind::Transfer, loud, line).team(me);
    for &(i, _, _) in &moved {
        let p = &w.people[i];
        e = e.person(p.player.id, &p.name);
    }
    for (t, club) in w.nfl.iter().enumerate() {
        e = e.club_link(t, club.name);
    }
    w.calendar.post(e);
    let my = w.market.year_mut(year);
    my.trades += 1;
    my.picks_traded += (p.give.picks.len() + p.get.picks.len()) as u32;
    if d > w.dates.nfl_kickoff {
        w.market.year_mut(year).season_trades += 1;
    }
    // `player` goes from seller to buyer: you are the buyer when a man
    // comes to you, the seller when you only send one away.
    let sells = p.get.players.is_empty() && !p.give.players.is_empty();
    let (buyer, seller, paid, got) = if sells { (o, me, &p.get, &p.give) } else { (me, o, &p.give, &p.get) };
    let player = got.players.first().copied().unwrap_or(u32::MAX);
    let list = |v: &[Pick]| v.iter().map(|x| (x.year, x.round, x.orig)).collect::<Vec<_>>();
    let men = moved.iter().map(|&(i, _, to)| (w.people[i].player.id, to)).filter(|&(id, _)| id != player).collect();
    w.market.picks.trades.push(trades::Trade {
        date: d,
        buyer,
        seller,
        player,
        picks: list(&paid.picks),
        change: None,
        text: text.clone(),
        agreed: None,
        got: list(&got.picks),
        men,
    });
    w.front_office.trades.made.push((d, text.clone()));
    if w.front_office.trades.made.len() > 60 {
        w.front_office.trades.made.remove(0);
    }
    w.front_office.trades.block.retain(|id| !p.give.players.contains(id));
    super::note(w, text, Some(player).filter(|&x| x != u32::MAX));
}

/// One player changes clubs in a trade: the club he leaves keeps his bonus
/// and the pay it has handed him; he carries the rest of his deal.
pub(crate) fn move_player(w: &mut World, i: usize, from: usize, to: usize, d: Date, june1: bool) {
    let year = w.year;
    let (now, later) = w.people[i]
        .pro
        .as_ref()
        .and_then(|c| c.contract.as_ref())
        .map_or((0.0, 0.0), |k| trades::kept_bonus(k, year, june1));
    let id = w.people[i].player.id;
    w.clubs[from].add_dead(year, now, id, DeadWhy::Traded);
    w.clubs[from].add_dead(year + 1, later, id, DeadWhy::Traded);
    trades::keep_paid(w, i, from, d);
    if let Some(k) = w.people[i].pro.as_mut().unwrap().contract.as_mut() {
        for y in k.years.iter_mut().filter(|y| y.year >= year) {
            y.proration = 0.0;
        }
    }
    let hurt = trades::trade_hurt(w, i, from);
    pro::club_lets_go(w, i);
    pro::transfer(w, i, to, "traded");
    // Both clubs' stories hear it today (sanity check J3).
    crate::world::storylines::decided::traded(w, i, from, to);
    crate::world::people::grudge(&mut w.people[i], from, hurt);
    let c = w.people[i].pro.as_mut().unwrap();
    c.clear_ask();
    c.hold = pro::market::Hold::None;
    c.status = Status::Roster;
}

pub(crate) fn move_pick(w: &mut World, pk: &Pick, to: usize) {
    if pk.comp {
        if let Some(c) =
            w.market.picks.comp.iter_mut().find(|c| c.year == pk.year && c.round == pk.round && c.team == pk.orig)
        {
            c.owner = to;
        }
    } else {
        w.market.picks.owner.insert((pk.year, pk.round, pk.orig), to);
    }
}

/// What each club would give for one of your players, in picks: the
/// package worth most to you that costs the other club no more than he is
/// worth to it. Shopping a player leaks now and then (he hears it).
pub fn shop(w: &mut World, id: u32) -> Result<Vec<(usize, Vec<Pick>, f64)>, String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    if handshake::spoken(w, id) {
        return Err("He is already in a trade that waits for the new league year.".into());
    }
    let mut out = Vec::new();
    for o in crate::world::franchise::active_teams_in(w, w.year) {
        // A club he won't waive his no-trade clause for can't take him
        // (minor bug 327).
        if o == me || waives_not(w, i, me, o) {
            continue;
        }
        let gets = player_points(w, o, i);
        let worth = gets - margin(w, o, me, gets);
        if worth <= 0.0 {
            continue;
        }
        let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
        if !trades::has_room(w, o, i, k.map_or(0.0, |k| trades::taken_on(w, k))) {
            continue;
        }
        let theirs = picks_of(w, o);
        let mut best: Option<(Vec<Pick>, f64)> = None;
        for a in 0..theirs.len() {
            let ca = pick_points(w, o, &theirs[a]);
            let va = pick_points(w, me, &theirs[a]);
            if ca <= worth && best.as_ref().is_none_or(|b| va > b.1) {
                best = Some((vec![theirs[a]], va));
            }
            for b in a + 1..theirs.len() {
                let cb = ca + pick_points(w, o, &theirs[b]);
                let vb = va + pick_points(w, me, &theirs[b]);
                if cb <= worth && best.as_ref().is_none_or(|x| vb > x.1) {
                    best = Some((vec![theirs[a], theirs[b]], vb));
                }
            }
        }
        if let Some((picks, v)) = best {
            out.push((o, picks, v));
        }
    }
    out.sort_by(|a, b| b.2.same_cmp(&a.2));
    out.truncate(8);
    trades::shopping_rumor(w, i, me, w.today);
    Ok(out)
}

/// Puts a player on (or takes him off) your trading block: the AI's
/// buyers in each trade window treat him as available.
pub fn set_block(w: &mut World, id: u32, on: bool) {
    w.front_office.trades.block.retain(|&x| x != id);
    if on {
        w.front_office.trades.block.push(id);
    }
}

/// Whether a player of your club is on your block (read by the AI's trade window).
pub(crate) fn on_block(w: &World, t: usize, i: usize) -> bool {
    super::club(w) == Some(t) && w.front_office.trades.block.contains(&w.people[i].player.id)
}

/// An AI club's call about one of your players, from its own trade window:
/// it waits for your answer for two days (the deadline's the same day).
pub(crate) fn call_in(w: &mut World, d: Date, buyer: usize, _seller: usize, i: usize, picks: Vec<Pick>) {
    let id = w.people[i].player.id;
    if w.front_office.trades.calls.iter().any(|c| c.player == id && c.buyer == buyer && !c.answered) {
        return;
    }
    let last = w.dates.trade_deadline.date;
    let until = if d <= last { d.add(2).min(last) } else { d.add(2) };
    let words: Vec<String> = picks.iter().map(|p| pick_words(w, p)).collect();
    let name = w.people[i].name.clone();
    let text = format!(
        "The {} call about {name}: they offer {}. Answer by {}.",
        w.nfl[buyer].name,
        words.join(" and "),
        date_text(until)
    );
    w.front_office.trades.calls.push(Call {
        date: d,
        until,
        buyer,
        player: id,
        picks,
        answered: false,
        declined: false,
    });
    // The call runs out at the end of its day (`day`).
    let by = crate::calendar::zone::moment(until, crate::calendar::zone::DAY - 1);
    super::tell_due(w, d, text, &[i], by, format!("The call lapses and {name} stays with you."));
}

/// Your answer to a call: yes makes the trade as offered.
pub fn answer_call(w: &mut World, k: usize, yes: bool) -> Result<String, String> {
    let me = super::club(w).ok_or("You don't run an NFL club.")?;
    let call = w.front_office.trades.calls.get(k).cloned().ok_or("No such call.")?;
    if call.answered {
        return Err("You answered that call already.".into());
    }
    w.front_office.trades.calls[k].answered = true;
    if !yes {
        w.front_office.trades.calls[k].declined = true;
        return Ok(format!("You turned the {} down.", w.nfl[call.buyer].name));
    }
    let p = Proposal {
        other: call.buyer,
        give: Side { players: vec![call.player], picks: Vec::new() },
        get: Side { players: Vec::new(), picks: call.picks.clone() },
        conditional: None,
    };
    let at = super::indices(w, &ids(&p));
    check(w, me, &p, &at)?;
    if !call.picks.iter().all(|pk| owns(w, call.buyer, pk)) {
        return Err("They no longer have those picks.".into());
    }
    // Their doctors had him in before they called (`trades::close_deal`).
    let h = handshake::Handshake { examined: true, ..handshake::between(w, me, p) };
    Ok(make(w, h))
}

/// Your front office answers, on their last day, the calls you left open
/// while a suspension keeps you off the job: yes when the picks are worth what
/// the club asks.
pub(crate) fn answer_for_you(w: &mut World) {
    let Some(me) = super::club(w) else { return };
    let open: Vec<usize> = (0..w.front_office.trades.calls.len())
        .filter(|&k| !w.front_office.trades.calls[k].answered && w.front_office.trades.calls[k].until == w.today)
        .collect();
    for k in open {
        let call = w.front_office.trades.calls[k].clone();
        let Some(i) = super::index_of(w, call.player) else { continue };
        let pk = bargain::Package { picks: call.picks.clone(), ..Default::default() };
        let yes = trades::would_sell(w, me, i, &pk);
        let text = answer_call(w, k, yes).unwrap_or_else(|e| e);
        let name = w.people[i].name.clone();
        let what = if yes {
            format!("Traded {name} to the {}", w.nfl[call.buyer].name)
        } else {
            format!("Turned down the {}'s call about {name}", w.nfl[call.buyer].name)
        };
        let why =
            if yes { "their picks met what the club asks for him" } else { "their picks fell short of his price" };
        let why = format!("{why}; {}", crate::text::lower_first(text.trim_end_matches('.')));
        let door = super::report::Door::to("fo_trades", "See your trade desk");
        super::report::club(w, me, super::Duty::Trades, Some(i), what, why, door);
    }
}

/// The desk's day: calls that ran out, conditional picks settled once
/// their season is over.
pub(crate) fn day(w: &mut World, d: Date) {
    for c in w.front_office.trades.calls.iter_mut() {
        if !c.answered && d > c.until {
            c.answered = true;
        }
    }
    w.front_office.trades.calls.retain(|c| c.date.days_to(d) < 120);
}

/// Conditional picks settle after the season they read, every club's
/// (TF20: the AI's trades carry conditions too), before any career check.
pub(crate) fn settle(w: &mut World, d: Date) {
    let year = w.year;
    let due: Vec<Conditional> =
        w.front_office.trades.conditionals.iter().copied().filter(|c| c.season < year).collect();
    w.front_office.trades.conditionals.retain(|c| c.season >= year);
    for c in due {
        let met = super::index_of(w, c.player)
            .and_then(|i| w.people[i].pro.as_ref())
            .and_then(|p| p.seasons.iter().find(|s| s.year == c.season))
            .is_some_and(|s| match c.cond {
                Condition::Games(n) => s.games >= n,
                Condition::Starts(n) => s.starts >= n,
                Condition::ProBowl => s.pro_bowl,
                Condition::Term(u) => {
                    use crate::world::folk::terms;
                    terms::met(w, terms::Who::Player(c.player), &u, c.season) == Some(true)
                }
            });
        if !met {
            continue;
        }
        // Met: the pick moves up a round (the giver's own pick in that
        // round, or one it holds), and the lower one comes back.
        let up = Pick { round: c.pick.round - 1, ..c.pick };
        if owns(w, c.to, &c.pick) && owns(w, c.from, &up) {
            move_pick(w, &up, c.to);
            move_pick(w, &c.pick, c.from);
        } else if owns(w, c.to, &c.pick) {
            trades::give_pick(w, c.from, c.to, up.year, up.round);
        }
        let text = format!(
            "A condition was met: the {} {} {}-round pick to the {} becomes a {}-round pick.",
            pro::possessive(w.nfl[c.from].name),
            c.pick.year,
            round_word(c.pick.round),
            w.nfl[c.to].name,
            round_word(up.round)
        );
        if super::club(w).is_some_and(|me| me == c.from || me == c.to) {
            super::tell(w, d, text, false);
        }
    }
}
