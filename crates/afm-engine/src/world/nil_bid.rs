//! The new NIL scheme's market (Cain 2026-11-15, "agree on all"; lane A,
//! items 5-11 and 13; spec `afm/nil-scheme/spec.md`). Every player is
//! priced by bidding, not by a going-rate top: each school that wants him
//! has a top bid, its whole NIL budget × his spot's share × his talent, and
//! he is paid what wins him (`price`): the best rival's top bid, never past
//! his own school's. A school keeps its starters the same way before the
//! January window (`keep_offers`). NIL Go reviews each third-party deal
//! against what similar players cleared (`NilBook`, `review`), and money it
//! denies moves into football's revenue share where the cap leaves room.
//! Freaks are never capped: a talent's bid has no ceiling but the
//! school's own money.

use super::data::Division;
use super::folk::roster_call::{Job, Move, ProgramCalls};
use super::program::Program;
use super::{Person, Stage, World};
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::positions::{POSITION_COUNT, Position};
use crate::same::Same;
use rayon::prelude::*;

/// A median starter's share of a school's whole NIL budget by his spot
/// (item 6): The NIL Standard's 2026 Power 4 starter medians over a $25M
/// roster (QB $2M, EDGE $929K, OT $907K, WR $726K, CB $572K, RB $527K, IOL
/// $525K; defensive tackles from ESPN's and 247Sports' $500K-1M). Safeties,
/// linebackers, tight ends and the specialists are Claude's estimates (no
/// Standard figure), long snappers a punter's. A starting lineup at these
/// shares takes about 62% of a budget.
pub fn spot_share(pos: Position) -> f64 {
    match pos {
        Position::QB => 0.08,
        Position::EDGE => 0.037,
        Position::OT => 0.036,
        Position::WR => 0.029,
        Position::DT => 0.028,
        Position::CB => 0.023,
        Position::RB | Position::IOL => 0.021,
        Position::S | Position::LB => 0.018,
        Position::TE => 0.016,
        Position::K => 0.003,
        Position::P | Position::LS => 0.002,
    }
}

/// A rotation player's and a backup's bid against a starter's at his spot
/// (proposed, not confirmed: fitted so the rotation takes about 11% of a
/// budget, as the scheme's check reads it).
pub const BID_ROTATION: f64 = 0.22;
pub const BID_DEPTH: f64 = 0.04;
/// Each point of play over the level's starter median at his spot moves his
/// price 3% (item 7), with no top: the old +15 clamp is gone, the −15
/// floor stays.
pub const BID_PLAY: f64 = 0.03;
pub const BID_FLOOR: f64 = -15.0;

/// A recruit's talent from his stars (item 8), before the chance he plays
/// in his first two years (proposed, not confirmed: fitted on seed 41's
/// class of 2027 so a No. 1 quarterback at a $50M school draws about $2.4M,
/// a typical five-star $750K-1M, a four-star receiver $100-250K at the top
/// programs and a top class $6-9M; measured, Power 4 five-stars at a median
/// $717K (mean $771K), four-star receivers at the 15 richest $132K, the
/// five-star quarterbacks at Florida State and Tennessee, $46M, $2.5-2.6M,
/// the top class $8.26M).
pub fn star_bid(stars: u8) -> f64 {
    match stars {
        5 => 0.8,
        4 => 0.25,
        3 => 0.07,
        2 => 0.02,
        _ => 0.006,
    }
}

/// [`star_bid`] on a smooth scale (`x` stars, 1 to 5), between the whole
/// stars on a log scale: the talent of a recruit whose stars are read
/// against a school's level (`star_at`).
pub fn star_bid_at(x: f64) -> f64 {
    let x = x.clamp(1.0, 5.0);
    let lo = x.floor();
    let t = x - lo;
    let a = star_bid(lo as u8).same_ln();
    let b = star_bid((lo as u8 + 1).min(5)).same_ln();
    (a + t * (b - a)).same_exp()
}

/// A recruit's stars as a school at money level `l` reads them (the
/// Group of 5 signee fix, 2026-11-18): his stars plus the level's lift,
/// how far its starters' stars sit under the Power 4's
/// ([`NilBook::star_lift`]). [`star_bid`] is a Power 4 scale, a recruit's
/// price against a median Power 4 starter, so read nationally a Group of 5
/// school priced its three-star signee, its future starter, at 7% of its
/// starters' money, where a Power 4 school pays its four-star, its own
/// future starter, 25%: the same mistake 2a fixed for players with a
/// season (`recruiting::bid_lifts`).
pub fn star_at(w: &World, l: usize, stars: u8) -> f64 {
    star_bid_at(stars.max(1) as f64 + w.nil_book.star_lift[l.min(3)])
}

/// Each money level's star lift (`star_at`): the mean recruiting stars of
/// the Power 4's college starters less the level's own, never below 0, on
/// the men the bars read ([`ShareBars::read`]): the ones who started a
/// season at their school (`recruiting::level_starter`).
pub fn star_lifts(w: &World) -> [f64; 4] {
    ShareBars::read(w).lift
}

/// The bars a school's revenue share reads a man against (the NIL split by
/// value, 2026-11-24; `recruiting::share_standing`): at each money level
/// and spot, the play of the men who started there last season and are
/// still at that school, sorted, and each level's star lift on the same men
/// (`star_lifts`' form). A newcomer carries his high school role and play
/// until his first fall camp, and a transfer who landed his old school's,
/// so neither is on a bar. Read each July 1 before the split and kept for
/// the year ([`NilBook::bars`]), so a staff signing its class reads next
/// July's paid set against the last payday's bars.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ShareBars {
    /// Each money level's starters' play at each spot, worst first.
    pub(crate) play: [[Vec<f32>; POSITION_COUNT]; 4],
    /// Each money level's star lift.
    pub(crate) lift: [f64; 4],
}

impl ShareBars {
    pub fn read(w: &World) -> ShareBars {
        let mut bars = ShareBars::default();
        let mut stars = [(0.0f64, 0usize); 4];
        for p in w.people.iter() {
            if super::recruiting::level_starter(p)
                && let (Some(c), Some(play)) = (p.college, p.last_performance.get())
            {
                let prog = &w.programs[c];
                let l = level(prog);
                bars.play[l][p.player.position.index()].push(play as f32);
                let unpaid = prog.collective.budget <= 0.0 && !matches!(prog.division, Division::FBS | Division::FCS);
                if !unpaid && !p.player.position.is_specialist() {
                    stars[l].0 += p.stars.max(1) as f64;
                    stars[l].1 += 1;
                }
            }
        }
        for k in 0..POSITION_COUNT {
            let mut all: Vec<f32> = bars.play.iter().flat_map(|l| l[k].iter().copied()).collect();
            all.sort_by(|a, b| a.same_cmp(b));
            for l in bars.play.iter_mut() {
                // A level with no starter at a spot reads the spot's
                // starters at every level.
                if l[k].is_empty() {
                    l[k] = all.clone();
                }
                l[k].sort_by(|a, b| a.same_cmp(b));
            }
        }
        let mean = |l: usize| (stars[l].1 >= 50).then(|| stars[l].0 / stars[l].1 as f64);
        if let Some(top) = mean(0) {
            for (l, x) in bars.lift.iter_mut().enumerate().skip(1) {
                *x = mean(l).map_or(0.0, |m| (top - m).max(0.0));
            }
        }
        bars
    }

    /// None read yet (a world before its first July 1).
    pub fn is_empty(&self) -> bool {
        self.play.iter().flatten().all(|b| b.is_empty())
    }

    /// A median starter's play at `pos` at money level `l`.
    pub fn median(&self, l: usize, pos: Position) -> Option<f64> {
        let b = &self.play[l.min(3)][pos.index()];
        (!b.is_empty()).then(|| b[b.len() / 2] as f64)
    }

    /// Money level `l`'s lift over its division at `pos`, as the bars read
    /// it (`recruiting::bid_lifts`' form): the median play of the level's
    /// starters less the median of all FBS starters, for the Power 4 and
    /// the rest of FBS; FCS and below read their own division as it is.
    pub fn bid_lift(&self, l: usize, pos: Position) -> f64 {
        if l > 1 {
            return 0.0;
        }
        let k = pos.index();
        let mut fbs: Vec<f32> = self.play[0][k].iter().chain(&self.play[1][k]).copied().collect();
        if fbs.is_empty() || self.play[l][k].is_empty() {
            return 0.0;
        }
        fbs.sort_by(|a, b| a.same_cmp(b));
        self.play[l][k][self.play[l][k].len() / 2] as f64 - fbs[fbs.len() / 2] as f64
    }

    /// A man's stars as a school at money level `l` reads them ([`star_at`]
    /// on the bars' own lift).
    pub fn stars(&self, l: usize, stars: u8) -> f64 {
        star_bid_at(stars.max(1) as f64 + self.lift[l.min(3)])
    }
}

/// The revenue share's bars in force: the book's, or today's own read in a
/// world whose book holds none yet (before its first July 1).
pub fn share_bars(w: &World) -> std::borrow::Cow<'_, ShareBars> {
    if w.nil_book.bars.is_empty() {
        std::borrow::Cow::Owned(ShareBars::read(w))
    } else {
        std::borrow::Cow::Borrowed(&w.nil_book.bars)
    }
}

/// His talent as the market prices it: a recruit's stars (None: no college
/// season yet), else his role and his play over the level's starters at his
/// spot (`edge`, points).
pub fn bid_talent(role: Option<PlayingTime>, stars: u8, edge: f64) -> f64 {
    let play = (BID_PLAY * edge.max(BID_FLOOR)).same_exp();
    match role {
        None => star_bid(stars),
        Some(PlayingTime::Starter) => play,
        Some(PlayingTime::Rotation) => BID_ROTATION * play,
        _ => BID_DEPTH * play,
    }
}

/// A school's top bid for a player (item 6): its whole NIL budget × his
/// spot's share × his talent.
pub fn top_bid(budget: f64, pos: Position, talent: f64) -> f64 {
    budget.max(0.0) * spot_share(pos) * talent
}

/// A man's share of his school's whole NIL budget as the market prices him
/// there (the third party's refit, 2026-11-25): his spot's share × his
/// talent, the unit of a top bid ([`top_bid`]). The one market every third
/// party's dollar reads: July 1's split pays him up to it
/// (`recruiting::roster_split`), and NIL Go's range compares deals by it
/// ([`range_top`]). `role`: None before his first college season, when his
/// stars are his talent as the school's level reads them; `edge`: his play
/// over his division's starters at his spot, moved here to his school's
/// own level by the bars (`bid_lift`), as every bid reads him.
///
/// Before, July 1 and NIL Go read a second market, the collective's
/// payroll weight (a fitted factor by position on 2024's going rates, a
/// rotation player 0.2 of a starter, a newcomer 0.1 of his stars), fitted
/// on top of a revenue share that has since been spread by each man's own
/// value: with a first quarterback's share doubled, Power 4 starting
/// quarterbacks ran $2.73M against The NIL Standard's $2M.
pub fn market_unit_on(bars: &ShareBars, l: usize, p: &Person, role: Option<PlayingTime>, edge: f64) -> f64 {
    let pos = p.player.position;
    let stars = super::recruiting::recruiting_stars(p);
    let talent = match role {
        None => bars.stars(l, stars),
        Some(_) => bid_talent(role, stars, edge - bars.bid_lift(l, pos)),
    };
    spot_share(pos) * talent
}

/// [`market_unit_on`] at program `j` on the book's bars.
pub fn market_unit(w: &World, j: usize, p: &Person, role: Option<PlayingTime>, edge: f64) -> f64 {
    market_unit_on(&w.nil_book.bars, level(&w.programs[j]), p, role, edge)
}

/// What a lone bidder offers against its top bid: with no rival bid in
/// sight a school still pays a man it wants this much of what it would go
/// to (proposed, not confirmed).
pub const BID_OPEN: f64 = 0.5;

/// What wins him (item 5): the best rival's top bid, never past this
/// school's own, and with no rival near it this school's opening.
pub fn price(own: f64, rival: f64) -> f64 {
    own.min(rival.max(BID_OPEN * own))
}

/// [`price`] as the school's coaches bargain it: `factor` of it
/// (`dealing::factor`), never past the school's own top bid.
pub fn talked(own: f64, rival: f64, factor: f64) -> f64 {
    own.min(price(own, rival) * factor)
}

/// The chance a recruit plays in his first two years at a school (item 8),
/// from its depth at his spot: `ahead` players there two years on who are
/// better than he will be, `slots` starting places. A place open: 1; else
/// his share of the places among the men he must beat.
pub fn play_chance(ahead: usize, slots: usize) -> f64 {
    (slots.max(1) as f64 / (ahead as f64 + 1.0)).min(1.0)
}

/// A program's money level for NIL Go's comparisons: the Power 4, the rest
/// of FBS, FCS, below.
pub fn level(prog: &Program) -> usize {
    match prog.division {
        Division::FBS if prog.power_four() => 0,
        Division::FBS => 1,
        Division::FCS => 2,
        _ => 3,
    }
}

/// The share of a level's cleared deals NIL Go's range reaches (item 10):
/// a deal priced past what this share of similar players cleared, per unit
/// of their payroll weight, is denied. Aimed at about 8% of reviewed deals
/// (real May-June 2026: 659 of 8,298 deals, $33.7M of $146.6M); on seed 41
/// it denies 3.7% of the year's reviewed deals and 7% of their dollars
/// (`nil_scheme run`, the year to July 2027): under real. Proposed, not
/// confirmed.
pub const NIL_GO_Q: f64 = 0.92;

/// What NIL Go's range adds for each follower he has (B18): the same $1.20
/// the public NIL value counts (proposed, not confirmed).
pub const NIL_GO_FOLLOWER: f64 = 1.2;

/// The market NIL Go reads (item 10): per money level, the top of what
/// similar players cleared from third parties last July, per unit of their
/// market price ([`market_unit`]: his spot's share × his talent, a starter
/// by his play against his level's starters, a newcomer by his stars), the
/// year it was read.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct NilBook {
    pub year: i32,
    pub top: [f64; 4],
    pub n: [u32; 4],
    /// Each money level's star lift (`star_lifts`), read each July 1.
    #[serde(default)]
    pub star_lift: [f64; 4],
    /// The share of a year's money each money level's AI schools paid
    /// their arrivals (signees and transfers on the deals they came on)
    /// last July 1 (`recruiting::nil_payouts`): the room your desk's roster
    /// split keeps for a class and transfers not yet signed
    /// (`front_office::college::splits`).
    #[serde(default)]
    pub new_share: [f64; 4],
    /// Each program's signees holding a deal for next July, not yet
    /// enrolled, as the last signing stage left them
    /// (`recruiting::signed_paid`): the first places in its July paid set,
    /// read by your desk's view of who a school would pay
    /// (`recruiting::pays_recruit`). July 1 starts it again.
    #[serde(default)]
    pub signed_paid: Vec<u16>,
    /// The bars a school's revenue share reads a man against
    /// ([`ShareBars`]), read each July 1 before the split.
    #[serde(default)]
    pub bars: ShareBars,
}

impl NilBook {
    /// Read from (level, cleared third-party money / his payroll weight)
    /// for each deal; a level with too few deals reads its programs' pots.
    fn read(year: i32, deals: Vec<(usize, f64)>, pots: [Vec<f64>; 4]) -> NilBook {
        let mut by: [Vec<f64>; 4] = Default::default();
        for (l, x) in deals {
            if x.is_finite() && x > 0.0 {
                by[l].push(x);
            }
        }
        let mut book = NilBook { year, ..Default::default() };
        for l in 0..4 {
            let v = if by[l].len() >= 200 { &mut by[l] } else { &mut pots[l].clone() };
            v.sort_by(|a, b| a.same_cmp(b));
            book.n[l] = v.len() as u32;
            book.top[l] = if v.is_empty() { 0.0 } else { v[((v.len() - 1) as f64 * NIL_GO_Q).round() as usize] };
        }
        book
    }

    /// The book read from the programs' third-party pots alone (a world
    /// from before the scheme, or NIL Go's first July): each program's pot
    /// over its roster's payroll weight, what its July split pays a unit.
    pub fn from_pots(w: &World) -> NilBook {
        let bars = ShareBars::read(w);
        let pots = pot_rates(w, &bars);
        NilBook { star_lift: bars.lift, bars, ..NilBook::read(w.today.year(), Vec::new(), pots) }
    }
}

/// Each program's third-party pot per unit of its roster's market price
/// ([`market_unit_on`] on `bars`; walk-ons left out), by money level.
fn pot_rates(w: &World, bars: &ShareBars) -> [Vec<f64>; 4] {
    let medians = super::recruiting::nil_medians(w);
    let mut pots: [Vec<f64>; 4] = Default::default();
    for prog in w.programs.iter().filter(|p| p.collective.budget > 0.0) {
        let l = level(prog);
        let units: f64 = prog
            .roster
            .iter()
            .map(|&i| &w.people[i])
            .filter(|p| !p.walk_on)
            .map(|p| {
                let (role, edge) = super::recruiting::nil_read(p, prog.division, &medians);
                market_unit_on(bars, l, p, role, edge)
            })
            .sum();
        if units > 0.0 {
            pots[level(prog)].push((prog.collective.budget - prog.collective.school).max(0.0) / units);
        }
    }
    pots
}

/// The top of NIL Go's range for a third-party deal at program `j` (item
/// 10): what similar players cleared at his level per unit, grown with the
/// market since it was read, × his market price's unit there
/// ([`market_unit`]; `role`: None before his first college season; `edge`:
/// his play over his division's starters at his spot), plus his following. Before NIL Go's first book
/// (its opening weeks in June 2025) it clears every deal.
pub fn range_top(w: &World, j: usize, p: &Person, role: Option<PlayingTime>, edge: f64) -> f64 {
    let book = &w.nil_book;
    let l = level(&w.programs[j]);
    if book.year == 0 || book.top[l] <= 0.0 {
        return f64::INFINITY;
    }
    let grow = super::ncaa::nil_market(w.today.year()) / super::ncaa::nil_market(book.year).max(1e-9);
    book.top[l] * grow.max(1.0) * market_unit(w, j, p, role, edge) + NIL_GO_FOLLOWER * p.followers as f64
}

/// NIL Go on one third-party deal: what clears, what moves into the
/// school's revenue share, and whether it was reviewed and denied.
#[derive(Clone, Copy, Debug, Default)]
pub struct Review {
    pub cleared: f64,
    pub moved: f64,
    pub reviewed: bool,
    pub denied: bool,
}

/// Third-party money NIL Go turned down becomes program `j`'s revenue share
/// (item 11): out of its room under the cap, and on the department's books
/// both ways (`finance::college::share_moved`).
pub(crate) fn moved_in(w: &mut World, j: usize, amount: f64) {
    if amount > 0.0 {
        w.programs[j].collective.moved += amount;
        super::finance::college::share_moved(w, j, amount);
    }
}

/// NIL Go on `coll`, program `j`'s third-party deal with him (B18, items
/// 10 and 11): a reviewed deal past the top of his range is denied and
/// resubmitted at the top; the rest moves into football's revenue share
/// as far as the room under the cap goes (`room`), else it isn't paid
/// that year. `free`: sandbox mode's NIL Go switch.
pub fn review(today: Date, coll: f64, top: f64, room: f64, free: bool) -> Review {
    if free || !super::ncaa::nil_go_reviews(today, coll, coll) {
        return Review { cleared: coll, ..Default::default() };
    }
    let top = top.max(600.0);
    if coll <= top {
        return Review { cleared: coll, reviewed: true, ..Default::default() };
    }
    Review { cleared: top, moved: (coll - top).min(room.max(0.0)), reviewed: true, denied: true }
}

/// Counts one reviewed deal in the year's log (the fit's numbers).
pub fn count(w: &mut World, coll: f64, r: &Review) {
    count_in(&mut w.log, coll, r);
}

/// [`count`] on the log alone.
pub fn count_in(log: &mut super::CalendarLog, coll: f64, r: &Review) {
    if r.reviewed {
        log.nil_go_reviewed += 1;
        log.nil_go_reviewed_money += coll;
        if r.denied {
            log.nil_go_denied += 1;
            log.nil_go_denied_money += coll;
            log.nil_go_moved += r.moved;
        }
    }
}

/// A deal a player has for a coming money year (items 5 and 9): what he
/// signed for as a recruit, landed on as a transfer, or was offered to
/// stay. July 1 pays it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct NilDeal {
    /// The money year (from July 1 of it) it pays next.
    pub year: i32,
    /// What he gets a year: both pots, the third party's part as NIL Go
    /// cleared it.
    pub amount: f64,
    pub kind: DealKind,
    /// A multi-year deal's last money year (item 12); 0 for a one-year
    /// deal. Each July pays a year and moves `year` on until this one.
    #[serde(default)]
    pub through: i32,
}

impl NilDeal {
    /// The last money year it pays.
    pub fn last(&self) -> i32 {
        self.through.max(self.year)
    }

    /// Does it pay money year `y`?
    pub fn pays(&self, y: i32) -> bool {
        self.year <= y && y <= self.last()
    }

    /// A multi-year deal (item 12), with years still to pay.
    pub fn contract(&self) -> bool {
        self.through > 0
    }

    /// The money years still to pay from `year` on.
    pub fn years_left(&self) -> i32 {
        (self.last() - self.year + 1).max(0)
    }

    /// What leaving costs (item 12, the Big 12 template): half the fee
    /// still to pay, due within 30 days; nothing on a one-year deal.
    pub fn buyout(&self) -> f64 {
        if self.contract() { BUYOUT * self.amount * self.years_left() as f64 } else { 0.0 }
    }

    /// After July 1 of `paid`: the next year it pays, or None once done.
    pub fn after_payday(self, paid: i32) -> Option<NilDeal> {
        if self.year > paid {
            Some(self)
        } else if self.through > paid {
            Some(NilDeal { year: paid + 1, ..self })
        } else {
            None
        }
    }
}

/// Multi-year deals (the new NIL scheme, item 12; Cain 2026-11-15, "agree
/// on all"). Real since the House settlement (July 2025): most players
/// sign one year at a time (On3), the blue-chips and the top transfers a
/// school most fears losing are offered two to four, and a transfer out
/// owes a buyout (the Big 12's template: half the remaining fee within 30
/// days), which the school that takes him usually pays and counts on its
/// own cap (NCAA guidance). The sizes below are proposed, not confirmed,
/// fitted on seed 41 so about 5% of recruits sign one (`nil_scheme run`).
///
/// A recruit's talent (`star_bid` × his chance to play early) from which a
/// school offers him a term: a five-star who will play, a four-star who
/// starts early.
pub const TERM_TALENT: f64 = 0.15;
/// A transfer a school offers a term: a starter there, this many points
/// over the level's starters at his spot, with two seasons or more left.
pub const TERM_EDGE: f64 = 3.0;
/// No school guarantees small money for years: a term only on a deal of
/// this much a year or more (proposed, not confirmed).
pub const TERM_FLOOR: f64 = 100_000.0;
/// A recruit's term: three money years, to the draft he can first enter.
pub const TERM_RECRUIT: u8 = 3;
/// The longest term a transfer is offered (his seasons left, up to this).
pub const TERM_MOST: u8 = 3;
/// Later budgets are bound: a school's multi-year deals for any coming
/// money year stay under this share of its NIL budget now.
pub const TERM_BOUND: f64 = 0.35;
/// The buyout: half of what the deal still owes him (Big 12 template).
pub const BUYOUT: f64 = 0.5;

/// What each guaranteed year after the first is worth to him now, as a
/// share of a year's money (item 12: he weighs the guarantee by his
/// makeup). A family that needs the money wants it guaranteed, and so does
/// a loyal man who means to stay; an ambitious or vain one wants to sell
/// himself again after he breaks out; parents or a handler deciding lean
/// to the sure money. At or under 0 he signs for one year only. Proposed,
/// not confirmed.
pub fn guarantee(p: &Person) -> f64 {
    let t = &p.player.personality.traits;
    let need = super::background::hardship(&p.bg);
    let family = if p.family.decider == super::background::Decider::Himself { 0.0 } else { GUARANTEE_FAMILY };
    let x = GUARANTEE_BASE + GUARANTEE_NEED * need + GUARANTEE_TRAIT * (t.loyalty as f64 - 10.0)
        - GUARANTEE_TRAIT * (t.ambition as f64 - 10.0)
        - 0.7 * GUARANTEE_TRAIT * (t.ego as f64 - 10.0)
        + family;
    x.min(GUARANTEE_TOP)
}

pub const GUARANTEE_BASE: f64 = -0.06;
pub const GUARANTEE_NEED: f64 = 0.3;
pub const GUARANTEE_TRAIT: f64 = 0.015;
pub const GUARANTEE_FAMILY: f64 = 0.04;
pub const GUARANTEE_TOP: f64 = 0.3;

/// What a deal of `years` weighs with him against one year of the same
/// money: 1 + his guarantee × the years after the first; 1 when he'd
/// rather sign one year (and so he does).
pub fn term_weight(gv: f64, years: u8) -> f64 {
    1.0 + gv.max(0.0) * (years.max(1) - 1) as f64
}

/// The term he signs for when a school offers `offered` years: all of it
/// when he values the guarantee, else one year.
pub fn term_taken(gv: f64, offered: u8) -> u8 {
    if gv > 0.0 && offered >= 2 { offered } else { 1 }
}

/// A recruit's term from a school: `TERM_RECRUIT` years to a talent past
/// `TERM_TALENT`, in two pots only.
pub fn recruit_term(today: Date, talent: f64) -> u8 {
    if super::ncaa::two_pots(today) && talent >= TERM_TALENT { TERM_RECRUIT } else { 1 }
}

/// A transfer's term from a school: a starter there `TERM_EDGE` or more
/// over its level's starters at his spot, his seasons left up to
/// `TERM_MOST`, in two pots only.
pub fn transfer_term(today: Date, role: PlayingTime, edge: f64, left: u32) -> u8 {
    if super::ncaa::two_pots(today) && role == PlayingTime::Starter && edge >= TERM_EDGE && left >= 2 {
        (left as u8).min(TERM_MOST)
    } else {
        1
    }
}

/// Each program's multi-year money already promised for each coming money
/// year from `from` (index 0) on: the deals of the players it holds.
pub fn committed(w: &World, from: i32) -> Vec<[f64; 4]> {
    let mut v = vec![[0.0; 4]; w.programs.len()];
    for p in w.people.iter().filter(|p| p.stage == Stage::College || p.stage == Stage::HighSchool) {
        let (Some(d), Some(j)) =
            (p.cal.nil_deal.filter(|d| d.contract()), p.college.or(p.cal.signed.as_ref().map(|s| s.program)))
        else {
            continue;
        };
        for (k, y) in (from..from + 4).enumerate() {
            if d.pays(y) && j < v.len() {
                v[j][k] += d.amount;
            }
        }
    }
    v
}

/// The longest term up to `years` that keeps program `j`'s multi-year
/// money for each of its years under `TERM_BOUND` of its budget, with
/// `amount` a year more; 1 when even two years don't fit.
pub fn bound_term(budget: f64, held: &[f64; 4], amount: f64, years: u8) -> u8 {
    let bar = TERM_BOUND * budget.max(0.0);
    let mut t = 1u8;
    for n in 2..=years.min(4) {
        if (0..n as usize).all(|k| held[k] + amount <= bar) {
            t = n;
        }
    }
    t
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DealKind {
    Signed,
    Transfer,
    /// December's keep-him offer (item 9): a floor on his July split.
    Keep,
}

/// The money year a deal made today pays: the next July's.
pub fn deal_year(d: Date) -> i32 {
    if d.month() >= 7 { d.year() + 1 } else { d.year() }
}

/// The market for college players (item 9): each program's play at each
/// spot, best first, and the programs that bid (FBS and FCS, with money).
pub(crate) struct Market {
    depth: Vec<[Vec<f64>; POSITION_COUNT]>,
    rivals: Vec<usize>,
    medians: [[f64; POSITION_COUNT]; super::data::DIVISION_COUNT],
    lifts: Lifts,
}

/// Each money level's lift over its division at each spot, by `level`
/// (`recruiting::bid_lifts`): what a bid takes off a man's play.
pub type Lifts = [[f64; POSITION_COUNT]; 4];

impl Market {
    pub(crate) fn new(w: &World) -> Market {
        let pn = w.programs.len();
        let rivals: Vec<usize> = (0..pn)
            .filter(|&k| {
                let p = &w.programs[k];
                matches!(p.division, Division::FBS | Division::FCS) && p.collective.budget > 0.0
            })
            .collect();
        // Only a rival's depth is read (`bid_read`): a screen reads only
        // the rivals' college players from the kept lists, the world walks
        // everyone (`recruiting::college_men`).
        let mut depth: Vec<[Vec<f64>; POSITION_COUNT]> = vec![Default::default(); pn];
        let screen = super::recruiting::screen_read(w);
        let fill = |depth: &mut Vec<[Vec<f64>; POSITION_COUNT]>, men: &mut dyn Iterator<Item = &Person>| {
            for p in men.filter(|p| p.stage == Stage::College) {
                if let (Some(j), Some(x)) = (p.college, season_read(w, p)) {
                    depth[j][p.player.position.index()].push(x);
                }
            }
            for d in depth.iter_mut() {
                for v in d.iter_mut() {
                    v.sort_by(|a, b| b.same_cmp(a));
                }
            }
        };
        if screen {
            let men: Vec<usize> = if super::scan::in_use() {
                // The rivals' college men with a season's play, from the
                // scan table's rows: the men `fill` takes, fewer read.
                let mut on = vec![false; pn];
                for &r in &rivals {
                    on[r] = true;
                }
                w.people_where(|r| {
                    r.college_man() && r.has(super::scan::Row::PLAYED) && r.college().is_some_and(|j| on[j])
                })
                .map(|(i, _)| i)
                .collect()
            } else {
                super::recruiting::college_men(w, &rivals)
            };
            fill(&mut depth, &mut men.into_iter().map(|i| &w.people[i]));
            #[cfg(test)]
            {
                let mut all: Vec<[Vec<f64>; POSITION_COUNT]> = vec![Default::default(); pn];
                fill(&mut all, &mut w.people.iter());
                for &r in &rivals {
                    for (a, b) in depth[r].iter().zip(&all[r]) {
                        assert!(
                            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.same_bits() == y.same_bits()),
                            "a screen's market depth differs from a fresh walk"
                        );
                    }
                }
            }
        } else {
            // Only a college man with a season's play goes in (`fill`).
            fill(
                &mut depth,
                &mut w.people_where(|r| r.college_man() && r.has(super::scan::Row::PLAYED)).map(|(_, p)| p),
            );
        }
        Market { depth, rivals, medians: super::recruiting::nil_medians(w), lifts: super::recruiting::bid_lifts(w) }
    }

    /// What wins college player `i` from the rest of the market (item 9):
    /// (the best rival's top bid, never past his own school's, that rival
    /// bid, his play over his level's starters at his spot). His own
    /// school's top bid reads his role there (last season's, for December's
    /// keep-him offers; a landed transfer's, the place he landed in); a
    /// rival is any FBS or FCS program where he would start or rotate, his
    /// play read at its level. None with no season's play to read or no
    /// bid.
    pub(crate) fn bid(&self, w: &World, i: usize) -> Option<(f64, f64, f64)> {
        self.bid_read(w, i, true, None, 1.0)
    }

    /// [`Market::bid`], with `landed` false reading a landed transfer by his
    /// last role, as December's keep-him offers always have, or by what his
    /// own staff plans for him next fall (`plan`): the role, and how far
    /// over its level's starters at his spot it reads him. `factor`: the
    /// number its coaches talk him to against that price (`dealing::factor`),
    /// never past the school's own top bid.
    fn bid_read(
        &self,
        w: &World,
        i: usize,
        landed: bool,
        plan: Option<(Option<PlayingTime>, f64)>,
        factor: f64,
    ) -> Option<(f64, f64, f64)> {
        let p = &w.people[i];
        // An early or summer enrollee's latest row is still his high
        // school's: no college play to price yet (as `recruiting::nil_read`).
        if landed
            && p.player
                .history
                .iter()
                .rev()
                .find(|h| h.playing_time != PlayingTime::Unsigned)
                .is_none_or(|h| !h.level.is_college())
        {
            return None;
        }
        let c = p.college?;
        let from = w.programs[c].division;
        // His season as the market reads it, tape and all (item 6).
        let perf = season_read(w, p)?;
        let pos = p.player.position;
        let k = pos.index();
        let stars = super::recruiting::recruiting_stars(p);
        let medians = &self.medians;
        // A transfer who hasn't played here yet is read in the place he
        // landed in (`nil_role`, cleared at fall camp).
        let (own_role, own_edge) = match p.cal.nil_role.filter(|_| landed) {
            Some((role, edge)) => (role, edge as f64),
            None => {
                (plan.map_or(p.last_role, |x| x.0).unwrap_or(PlayingTime::Backup), perf - medians[from as usize][k])
            }
        };
        // Each bid reads him against the starters at its school's level.
        let read = plan.map_or(own_edge, |x| x.1);
        let read = if read.is_finite() { read } else { 0.0 };
        let own = top_bid(
            w.programs[c].collective.budget,
            pos,
            bid_talent(Some(own_role), stars, read - self.lifts[level(&w.programs[c])][k]),
        );
        let rival = self.rival(w, p, perf, (c, c));
        let keep = own.min(own.min(rival) * factor);
        (keep > 0.0).then_some((keep, rival, own_edge))
    }

    /// The best top bid for a college man whose season reads `perf`, over
    /// the FBS and FCS programs where he would start or rotate, his own
    /// school and one more (`not`) left out.
    fn rival(&self, w: &World, p: &Person, perf: f64, not: (usize, usize)) -> f64 {
        let Some(c) = p.college else { return 0.0 };
        let from = w.programs[c].division;
        let pos = p.player.position;
        let k = pos.index();
        let stars = super::recruiting::recruiting_stars(p);
        let mut rival = 0.0f64;
        for &r in self.rivals.iter().filter(|&&r| r != not.0 && r != not.1) {
            let prog = &w.programs[r];
            let d = prog.division;
            let at = perf - super::recruiting::competition_discount(from) + super::recruiting::competition_discount(d);
            let ahead = self.depth[r][k].partition_point(|&v| v >= at);
            let role = super::recruiting::role_at(ahead, prog.installed.places(pos).starters);
            if role == PlayingTime::Backup {
                continue;
            }
            let m = self.medians[d as usize][k];
            let edge = if m.is_finite() { at - m } else { 0.0 } - self.lifts[level(prog)][k];
            rival = rival.max(top_bid(prog.collective.budget, pos, bid_talent(Some(role), stars, edge)));
        }
        rival
    }

    /// What a man in the portal goes for (delegation step 6): the best top
    /// bid for him outside his old school and program `j`, as the market
    /// reads his season. Nobody's real offer: the public's guess before you
    /// ask around. None with no season's play to read or no bid.
    pub(crate) fn portal_price(&self, w: &World, i: usize, j: usize) -> Option<f64> {
        let p = &w.people[i];
        let x = self.rival(w, p, season_read(w, p)?, (p.college?, j));
        (x > 0.0).then_some(x)
    }
}

/// Every college player's market price today (`Market::bid`), for the
/// tools: (his index, the price, his play over his level's starters at his
/// spot), for each player at an FBS or FCS program
/// with money who has a season left and isn't leaving (the draft, the
/// portal, a cut).
pub fn market_all(w: &World) -> Vec<(usize, f64, f64)> {
    let market = Market::new(w);
    let label = if w.today < w.dates.fall_camp { w.year - 1 } else { w.year };
    (0..w.people.len())
        .into_par_iter()
        .filter_map(|i| {
            let p = &w.people[i];
            let c = p.college?;
            let prog = &w.programs[c];
            if p.stage != Stage::College
                || !matches!(prog.division, Division::FBS | Division::FCS)
                || prog.collective.budget <= 0.0
                || p.cal.portal.is_some()
                || p.cut_here().is_some()
                || p.cal.declare_plan == Some(true)
                || super::college::no_season_left(p, prog.division, label)
            {
                return None;
            }
            market.bid(w, i).map(|b| (i, b.0, b.2))
        })
        .collect()
}

/// The middle starter at each division and spot as a staff rates its own
/// men, the ratings side of `recruiting::nil_medians` (NaN with none).
fn starters_level(w: &World) -> [[f64; POSITION_COUNT]; super::data::DIVISION_COUNT] {
    let mut all: Vec<Vec<f64>> = vec![Vec::new(); super::data::DIVISION_COUNT * POSITION_COUNT];
    for p in &w.people {
        if p.stage == Stage::College
            && p.last_role == Some(PlayingTime::Starter)
            && let Some(c) = p.college
        {
            all[w.programs[c].division as usize * POSITION_COUNT + p.player.position.index()].push(p.player.overall());
        }
    }
    let mut out = [[f64::NAN; POSITION_COUNT]; super::data::DIVISION_COUNT];
    for (at, mut v) in all.into_iter().enumerate() {
        v.sort_by(|a, b| a.same_cmp(b));
        if !v.is_empty() {
            out[at / POSITION_COUNT][at % POSITION_COUNT] = v[v.len() / 2];
        }
    }
    out
}

/// December's keep-him offers before the January window (item 9): each AI
/// program prices every player it wants back (one with a season left who
/// isn't leaving) at the best rival's top bid for him and offers up to its
/// own top bid in the role he has there. Only a man it will pay at all
/// (2026-11-25): one next July's paid set takes as its staff reads it
/// today (`recruiting::PaidLine`, the gate a recruit's money has), or one
/// who played in its two-deep. A school doesn't pay to keep a deep backup
/// it pays nothing; while deal holders filled the paid set first every
/// keep-him offer bought its own place, and once the set fills by standing
/// the offers to men outside it would be paid on top of it (95% of a
/// Power 4 roster paid something on seed 1's July 2027 payday, real about
/// 75%). Every role, not only starters
/// (2026-11-18): before, a rotation player or backup a rival would start
/// or rotate was left on the split, never his market price; the offer
/// still stands only where it beats his split (`recruiting::NilHeld`). A
/// rival is any FBS or FCS program where he would start or rotate, his
/// play read at its level. The offer is his floor on July 1
/// (`DealKind::Keep`), and his stay read weighs it (`stay_read`).
/// Your program's money is yours alone (Cain 2026-11-08), so it makes none.
pub(crate) fn keep_offers(w: &mut World, label: i32, calls: &[ProgramCalls]) {
    if !super::ncaa::two_pots(w.today) {
        return;
    }
    let yours = super::front_office::college::paying(w);
    let market = Market::new(w);
    let today = w.today;
    let year = deal_year(today);
    // Who each school will pay at all next July, as its staff reads it.
    let lines = super::recruiting::paid_lines(w);
    let share = share_bars(w).into_owned();
    let wr: &World = w;
    let staff = StaffRead::new(wr, calls);
    let offers: Vec<(usize, f64, f64, f64, Option<PlayingTime>)> = (0..wr.people.len())
        .into_par_iter()
        .filter_map(|i| {
            let p = &wr.people[i];
            let c = p.college?;
            if p.stage != Stage::College
                || p.last_role.is_none()
                || p.cal.portal.is_some()
                || p.cut_here().is_some()
                || p.cal.declare_plan == Some(true)
                || Some(c) == yours
                || wr.programs[c].collective.budget <= 0.0
            {
                return None;
            }
            if super::college::no_season_left(p, wr.programs[c].division, label) {
                return None;
            }
            // A school pays to keep only a man it will pay at all: one its
            // July paid set takes, or one who played in its two-deep, whom
            // the third party pays whatever the set says (`roster_split`).
            let two_deep = matches!(p.last_role, Some(PlayingTime::Starter | PlayingTime::Rotation));
            if !two_deep && !lines[c].takes(p, &share) {
                return None;
            }
            staff.keep(wr, &market, i).map(|(keep, rival, edge, role)| (i, keep, rival, edge, role))
        })
        .collect();
    let free = super::recruiting::nil_go_free(w);
    for (i, keep, rival, edge, role) in offers {
        let Some((amount, coll, r)) = keep_pays(w, &w.people[i], keep, (role, edge), free, year) else { continue };
        let j = w.people[i].college.expect("a college player");
        count(w, coll, &r);
        moved_in(w, j, r.moved);
        let p = &mut w.people[i];
        let raised = p.cal.nil_deal.is_some_and(|d| d.contract() && d.pays(year) && amount > d.amount);
        (p.cal.nil_keep, p.cal.nil_deal) = after_offer(p, year, amount, rival);
        if raised {
            let age = p.row_age();
            p.note(format!("At {age} his school raised his multi-year NIL deal to keep him from the portal."));
        }
        super::infractions::refused::keep(w, i, j, coll, &r, super::infractions::Gain::Paid, false);
    }
}

/// What each staff makes of its men when it prices what keeps them: its
/// calls (`folk::roster_call`) and its own level's middle starters.
struct StaffRead {
    levels: [[f64; POSITION_COUNT]; super::data::DIVISION_COUNT],
    plans: std::collections::HashMap<usize, (Move, Job)>,
}

impl StaffRead {
    fn new(w: &World, calls: &[ProgramCalls]) -> StaffRead {
        StaffRead {
            levels: starters_level(w),
            plans: calls.iter().flat_map(|x| x.1.iter().map(|c| (c.i, (c.mv, c.job)))).collect(),
        }
    }

    /// What his school would pay to keep player `i`: (the price, the best
    /// rival's bid, his play over his level's starters, the role his staff
    /// plans for him). None for a man it is moving on from, or with no bid.
    fn keep(&self, w: &World, market: &Market, i: usize) -> Option<(f64, f64, f64, Option<PlayingTime>)> {
        let p = &w.people[i];
        // His staff is moving on from him: nothing to keep him. It wants
        // a man over him: he's worth to it what he'd be behind that man.
        let plan = match self.plans.get(&i) {
            Some((Move::MoveOn, _)) => return None,
            Some((Move::Over, Job::Starter)) if p.last_role == Some(PlayingTime::Starter) => {
                Some(PlayingTime::Rotation)
            }
            Some((Move::Over, Job::Depth)) => Some(PlayingTime::Backup),
            _ => p.last_role,
        };
        // The rivals price the season they watched. His own staff sees
        // him every day, and pays for the player it reads.
        let k = p.player.position.index();
        let c = p.college?;
        let read = super::folk::roster_call::ai_read(w, i) + super::character::college_money(w, c, p)
            - self.levels[w.programs[c].division as usize][k];
        // His head coach and position coach talk him to a number under the
        // price or end up over it (`dealing`, delegation step 4).
        let factor = super::dealing::factor(w, c, i);
        let (keep, rival, edge) = market.bid_read(w, i, false, Some((plan, read)), factor)?;
        Some((keep, rival, edge, plan))
    }
}

/// His school's offer to keep him, against the best rival's bid, and the
/// deal he holds for next year.
pub(crate) type Held = (Option<(f64, f64)>, Option<NilDeal>);

/// What he holds once his school has offered him `amount` for money year
/// `year` against a rival's `rival`. A man under a multi-year deal (item 12)
/// is kept by raising it, as schools renegotiate: past his deal it pays the
/// raise for the rest of the term, and his buyout grows with it; at or under
/// it he stays on his deal as written.
fn after_offer(p: &Person, year: i32, amount: f64, rival: f64) -> Held {
    let offer = Some((amount, rival));
    match p.cal.nil_deal.filter(|d| d.contract() && d.pays(year)) {
        Some(d) if amount > d.amount => (offer, Some(NilDeal { amount, ..d })),
        Some(_) => (p.cal.nil_keep, p.cal.nil_deal),
        None => (offer, Some(NilDeal { year, amount, kind: DealKind::Keep, through: 0 })),
    }
}

/// What a keep-him offer of `keep` to `p` comes to at his school for money
/// year `year` (`keep_offers`), in the role it plans for him and at his play
/// over his level's starters: the school's own part, the collective's as
/// NIL Go clears it and what the school takes over, with the collective's
/// review. None under a multi-year deal at or past it: nothing to offer.
fn keep_pays(
    w: &World,
    p: &Person,
    keep: f64,
    (role, edge): (Option<PlayingTime>, f64),
    free: Option<usize>,
    year: i32,
) -> Option<(f64, f64, Review)> {
    if p.cal.nil_deal.is_some_and(|d| d.contract() && d.pays(year) && d.amount >= keep) {
        return None;
    }
    let j = p.college?;
    let (today, prog) = (w.today, &w.programs[j]);
    let b = prog.collective.budget;
    let s = if b > 0.0 { (super::ncaa::school_pot(prog, today) / b).clamp(0.0, 1.0) } else { 0.0 };
    let top = range_top(w, j, p, role, edge.max(-99.0));
    let room = super::ncaa::share_room(prog, year, &w.changes);
    let coll = keep * (1.0 - s);
    let r = review(today, coll, top, room, free == Some(j));
    Some((keep * s + r.cleared + r.moved, coll, r))
}

/// What each of these AI schools' starters will hold once his school has
/// made its offer to keep him, by id: the offers it will make when the
/// winter window opens (`keep_offers`), which its staff knows it will make
/// when it plans its class before then, by the calls it would make on its
/// men today. Nothing is offered or written.
pub(crate) fn keeps_ahead(w: &World, men: &[usize]) -> std::collections::HashMap<u32, Held> {
    if !super::ncaa::two_pots(w.dates.portal_open) {
        return Default::default();
    }
    let yours = super::front_office::college::paying(w);
    let market = Market::new(w);
    let staff = StaffRead::new(w, &super::folk::roster_call::fbs_window_calls(w));
    let free = super::recruiting::nil_go_free(w);
    let year = deal_year(w.dates.portal_open);
    men.par_iter()
        .filter_map(|&i| {
            let p = &w.people[i];
            p.college.filter(|&c| Some(c) != yours && w.programs[c].collective.budget > 0.0)?;
            let (keep, rival, edge, role) = staff.keep(w, &market, i)?;
            let amount = keep_pays(w, p, keep, (role, edge), free, year)?.0;
            Some((p.player.id, after_offer(p, year, amount, rival)))
        })
        .collect()
}

/// A world from before the new NIL scheme (`NIL_REV`): this money year's
/// budgets and revenue shares worked out again on the new pots, and NIL
/// Go's book read from them.
pub fn ensure(w: &mut World) {
    if w.nil_rev >= NIL_REV {
        return;
    }
    let book = w.nil_rev >= 2;
    if !book {
        refit(w);
    }
    // 3 and 4: recruits' stars read at the school's level (`star_at`) and
    // the revenue share's bars (`ShareBars`); 5: both on the men who
    // started a season at their school.
    w.nil_book.bars = ShareBars::read(w);
    w.nil_book.star_lift = w.nil_book.bars.lift;
    // 5: NIL Go's book in the market's units (`market_unit`): the year it
    // was read stays, its tops are read again from the pots.
    if book && super::ncaa::two_pots(w.today) && w.nil_book.year != 0 {
        let fresh = NilBook::read(w.nil_book.year, Vec::new(), pot_rates(w, &w.nil_book.bars));
        w.nil_book.top = fresh.top;
        w.nil_book.n = fresh.n;
    }
    w.nil_rev = NIL_REV;
}

/// The money year a program's NIL budget is for on a day: the book on
/// February's signing day sets the coming one's (`staff::update_programs`).
pub fn budget_year(d: Date) -> i32 {
    if d.month() > 2 || (d.month() == 2 && d.day() >= 8) { d.year() } else { d.year() - 1 }
}

/// `ensure` before version 2: the money year's pots again and the book.
fn refit(w: &mut World) {
    let d = w.today;
    let year = budget_year(d);
    if super::ncaa::nil_era(year) {
        let athletic: Vec<f64> = (0..w.programs.len()).map(|p| super::staff::program_earned(w, p)).collect();
        for (p, prog) in w.programs.iter_mut().enumerate() {
            prog.collective.budget = super::ncaa::nil_budget(prog, year, athletic[p], &w.changes);
            prog.collective.school = super::ncaa::revenue_share(prog, year, athletic[p], &w.changes);
        }
    }
    if super::ncaa::two_pots(d) {
        w.nil_book = NilBook::from_pots(w);
    }
}

/// The new NIL scheme's version of a world's money (`ensure`).
/// 2: the Group of 5's money refit to real payments (2b, 2026-11-18).
/// 3: recruits' stars read at the school's level (2026-11-18).
/// 4: the revenue share split by each man's own value (2026-11-24).
/// 5: one market for the third party's money and the starters' bars on
/// the men who started a season at their school (2026-11-25).
pub(crate) const NIL_REV: u8 = 5;

/// July 1's book (item 10): NIL Go's comparisons for the coming year,
/// read from the third-party money each player cleared today. The bars
/// the day's split read stay with it.
pub(crate) fn read_book(w: &mut World, deals: Vec<(usize, f64)>, new_share: [f64; 4]) {
    let pots = pot_rates(w, &w.nil_book.bars);
    let bars = std::mem::take(&mut w.nil_book.bars);
    w.nil_book = NilBook { star_lift: bars.lift, new_share, bars, ..NilBook::read(w.today.year(), deals, pots) };
}

/// How much of his tape the college market adds to his season's play
/// (negotiation item 6), the NFL consensus's own share of production over
/// his rating (`pro::market::consensus`). Proposed, not confirmed.
pub const TAPE_W: f64 = 0.3;
/// The most his tape can move the read, either way (rating points), as at
/// the NFL. Proposed, not confirmed.
pub const TAPE_CAP: f64 = 6.0;

/// What his engine games showed of him this season over his ratings
/// (negotiation item 6), on the rating scale: each read of the results
/// ledger (`results::Ledger`), its season's shown level over his rating
/// shrunk by what the season keeps of it (`Fit::weight` on his game
/// trials, so a few snaps or a noisy read count little), averaged over
/// the reads he was tried at. The ledger is his season's from fall camp
/// to the next, so December's keep offers and the January window see the
/// whole season. Practice trials sit in the same sums; their weight comes
/// from his game trials alone, so a man who never played shows nothing.
/// None with no ledger for this season (a season on the stand-in, or
/// growth from results off).
pub fn tape(w: &World, p: &Person) -> Option<f64> {
    use crate::results::{self, Read};
    let j = p.college.filter(|_| p.stage == Stage::College)?;
    let label = if w.today < w.dates.fall_camp { w.year - 1 } else { w.year };
    let l = w.results.ledgers.get(&p.player.id).filter(|l| l.year == label)?;
    let level = super::division_level(w.programs[j].division);
    let pos = p.player.position;
    let (mut sum, mut reads) = (0.0, 0u32);
    for e in l.reads.iter().filter(|e| e.n > e.np) {
        let f = results::fit(level, Read::from_index(e.read as usize), pos);
        let keep = f.weight((e.n - e.np) as f64, results::CHANGE, e.v as f64);
        if keep <= 0.0 {
            continue;
        }
        sum += keep * e.centred() / e.n as f64;
        reads += 1;
    }
    (reads > 0).then_some(sum / reads as f64)
}

/// His season as the college market reads it for a price (negotiation
/// item 6): his season's play (`last_performance`) moved by his tape
/// (`tape`, `TAPE_W` of it, at most `TAPE_CAP` either way), so a season
/// his games showed below his ratings lowers what other schools would pay.
/// The stars and the portal keep reading `last_performance`.
pub fn season_read(w: &World, p: &Person) -> Option<f64> {
    let perf = p.last_performance.get()?;
    Some(perf + TAPE_W * tape(w, p).unwrap_or(0.0).clamp(-TAPE_CAP, TAPE_CAP))
}

/// The fewest men a stars group needs before its first season is used
/// (`Unproven`). Proposed, not confirmed.
const UNPROVEN_MIN: usize = 5;

/// What the college market expects of a man it has never seen play in
/// college (Cain 2026-12-12, "use what's visible"): the middle first season
/// of play of the men with his stars at his division and spot this year,
/// widened to his spot at his division when too few. Stars are the
/// services' (a kicker's, punter's or snapper's the camps'). Read from the
/// season reads the market already sees, never anyone's ratings.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Unproven {
    /// The middle by division, spot and stars (0 to 5), and by division and
    /// spot with every star (index 6); None with too few men.
    by: Vec<Option<f32>>,
}

const STAR_SLOTS: usize = 7;

impl Unproven {
    fn slot(d: usize, k: usize, s: usize) -> usize {
        (d * POSITION_COUNT + k) * STAR_SLOTS + s
    }

    /// The table from today's college rosters.
    pub fn read(w: &World) -> Self {
        use super::data::DIVISION_COUNT;
        let mut lists: Vec<Vec<f64>> = vec![Vec::new(); DIVISION_COUNT * POSITION_COUNT * STAR_SLOTS];
        for (j, prog) in w.programs.iter().enumerate() {
            let d = prog.division as usize;
            for &i in &prog.roster {
                let p = &w.people[i];
                if p.stage != Stage::College || p.college != Some(j) || !first_shown(p) {
                    continue;
                }
                let Some(r) = season_read(w, p) else { continue };
                let k = p.player.position.index();
                lists[Self::slot(d, k, shown_stars(p))].push(r);
                lists[Self::slot(d, k, STAR_SLOTS - 1)].push(r);
            }
        }
        let by = lists
            .into_iter()
            .map(|mut v| {
                (v.len() >= UNPROVEN_MIN).then(|| {
                    v.sort_by(|a, b| a.same_cmp(b));
                    v[v.len() / 2] as f32
                })
            })
            .collect();
        Unproven { by }
    }

    /// What the market expects of `p` at his division (None: nothing to
    /// read, an empty table from an older save).
    fn at(&self, w: &World, p: &Person) -> Option<f64> {
        let d = w.programs.get(p.college?)?.division as usize;
        let k = p.player.position.index();
        let get = |s: usize| self.by.get(Self::slot(d, k, s)).copied().flatten();
        get(shown_stars(p)).or_else(|| get(STAR_SLOTS - 1)).map(f64::from)
    }
}

/// His stars as the public has them: the camps' for a kicker, punter or
/// long snapper, the services' for everyone else.
fn shown_stars(p: &Person) -> usize {
    let s = if p.player.position.kicks() { p.camp_stars.max(p.stars) } else { p.stars };
    (s as usize).min(5)
}

/// Whether his last season is the first college season he played.
fn first_shown(p: &Person) -> bool {
    let mut rows = p.player.history.iter().filter(|h| h.level.is_college());
    rows.next_back().is_some_and(|h| h.performance.get().is_some()) && !rows.any(|h| h.performance.get().is_some())
}

/// The last college season he played, as it showed (None: none yet).
fn last_shown(p: &Person) -> Option<f64> {
    p.player.history.iter().rev().filter(|h| h.level.is_college()).find_map(|h| h.performance.get())
}

/// What his own college seasons have shown of him (None: he has never played
/// in college).
pub(crate) fn shown(w: &World, p: &Person) -> Option<f64> {
    season_read(w, p).or_else(|| last_shown(p))
}

/// A college player as everyone outside his staff can read him (Cain
/// 2026-12-12, "use what's visible"): his season as the market reads it
/// (`season_read`); a man with no games last season by the last college
/// season he played; a man who has never played in college by what men of
/// his stars showed in their first season (`Unproven`). Never his ratings,
/// which nobody outside his staff sees; only a world with no season read
/// anywhere (an older save's empty table) falls back to them.
pub fn market_read(w: &World, p: &Person, u: &Unproven) -> f64 {
    shown(w, p).or_else(|| u.at(w, p)).unwrap_or(p.player.overall())
}

/// [`market_read`] for one man, reading the stars table only when he has
/// never played in college.
pub fn market_read_one(w: &World, p: &Person) -> f64 {
    shown(w, p).unwrap_or_else(|| market_read(w, p, &Unproven::read(w)))
}
