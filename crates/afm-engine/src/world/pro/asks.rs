//! Trade requests: a pro who wants out, why, how he goes about it and what
//! his club does with it.
//!
//! Before this a player asked out in one place only, deep in a camp holdout
//! (`market::holdouts`), so a full season saw none. Real ones ask for five
//! reasons (`docs/reference/how-it-works/nfl.md`, "Trade requests", with
//! the names): his role (Logan Wilson benched for a rookie in 2025, Elijah
//! Moore and Denzel Mims with the 2022 Jets), the losing (Myles Garrett in
//! 2025), his coach or club (Jalen Ramsey in 2019), his deal (Trey
//! Hendrickson, Kareem Hunt, Budda Baker) and home.
//!
//! Each Tuesday every man on a 53 weighs those reasons from what the world
//! already keeps: his place on the chart against his own view of himself
//! (`people::role_short`), the club's record, his trust in the club and in
//! his head coach, his pay against his market, a sick parent. His mood is
//! read where it is kept (`Person::mood`) and never copied. Past a bar he
//! has his agent ask, if other clubs would play him. The ask is private
//! until he or his agent says it out loud, and a private ask costs his club
//! no price (`ProCareer::shopped`). The club answers: a new deal, a no, or
//! permission for his agent to find a trade (`week`), and his agent then
//! calls every club (`shop`), not only the ones with a hole at his spot. He
//! takes it back when the reason fades. Your own club's asks wait for you
//! (`answer`). Sizes are Claude's, proposed, not confirmed.

use super::market::{self, goals, post};
use super::office::Mode;
use super::trades::{self, Window};
use super::{ProCareer, Status, money};
use crate::calendar::{Date, Kind, Loudness};
use crate::league::depth_slots;
use crate::player::Trait;
use crate::rng::clamp;
use crate::world::World;
use crate::world::front_office::{self as fo, Duty};
use crate::world::season::key_uniform;

/// Why he wants out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Reason {
    /// He thinks he should play and he doesn't.
    Role,
    /// The club loses and he wants to win before it's too late.
    Losing,
    /// He has no trust left in the head coach or the club.
    Coach,
    /// No new deal.
    Pay,
    /// A parent is ill and the club is far from home.
    Home,
}

impl Reason {
    pub const ALL: [Reason; 5] = [Reason::Role, Reason::Losing, Reason::Coach, Reason::Pay, Reason::Home];

    /// The one word for a talk's fact sheet.
    pub fn key(self) -> &'static str {
        match self {
            Reason::Role => "his role",
            Reason::Losing => "the losing",
            Reason::Coach => "lost trust in the coach and the club",
            Reason::Pay => "his contract",
            Reason::Home => "a sick parent back home",
        }
    }

    /// The reason after "He asks for a trade: ".
    pub fn words(self) -> &'static str {
        match self {
            Reason::Role => "he wants to play more than he does here",
            Reason::Losing => "he's tired of losing and wants a club that can win now",
            Reason::Coach => "he has lost trust in the people running the club",
            Reason::Pay => "he wants a new deal and hasn't got one",
            Reason::Home => "a parent is ill and he wants to be closer to home",
        }
    }
}

/// What his club said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Said {
    /// Nothing yet.
    Waiting,
    /// It won't trade him.
    No,
    /// His agent may find a trade.
    Seek,
}

/// One trade request (`ProCareer::ask`), kept after he takes it back so he
/// doesn't ask again at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ask {
    pub why: Reason,
    pub since: Date,
    pub said: Said,
    /// The day the club gave its answer.
    pub said_on: Option<Date>,
    /// He, his agent or a reporter has said it out loud.
    pub public: bool,
    /// The day it ended with him still at the club.
    pub over: Option<Date>,
}

impl ProCareer {
    /// His open request, if he has one (none for one from a file before
    /// the reasons were kept, though he still wants out).
    pub fn open_ask(&self) -> Option<Ask> {
        self.ask.filter(|a| self.wants_out && a.over.is_none())
    }

    /// The league knows he wants out: he said so, or his agent is calling
    /// around. Only then can other clubs use it on the price.
    pub fn shopped(&self) -> bool {
        self.wants_out && self.ask.is_none_or(|a| a.public || a.said == Said::Seek)
    }

    /// His club would let him go: it gave his agent permission (or the ask
    /// is from a file before the answers were kept).
    pub fn may_go(&self) -> bool {
        self.wants_out && self.ask.is_none_or(|a| a.said == Said::Seek)
    }

    /// He has a new club, a new deal or none at all: nothing left to ask.
    pub fn clear_ask(&mut self) {
        self.wants_out = false;
        self.ask = None;
    }
}

/// Whether a man who wants out still waits on his club's word at day `d`:
/// it hasn't given one, or its no is a month old and he wants out all the
/// same.
pub fn wants_answer(c: &ProCareer, d: Date) -> bool {
    c.wants_out
        && c.open_ask().is_none_or(|a| match a.said {
            Said::Waiting => true,
            Said::No => a.said_on.is_none_or(|s| s.days_to(d) >= 30),
            Said::Seek => false,
        })
}

/// The push a man needs before he asks, on `Case::push`'s scale.
const BAR: f64 = 0.6;
/// A week's chance once his push is `FULL` past the bar, before the time
/// of year.
const WEEK: f64 = 0.06;
const FULL: f64 = 0.35;
/// Under this share of the bar the reason has faded and he may take it back.
const CALM: f64 = 0.8;
/// Days before a man who took a request back asks again.
const REST: i32 = 150;
/// Other clubs that would play him before an agent takes it on.
const SUITORS: usize = 3;
/// Days your club has before he takes your silence as an answer.
const YOURS: i32 = 14;
/// Days his agent looks before a club gives up on a trade.
const PATIENCE: i32 = 28;

/// What a man weighs: how strong each reason is, 0-1, and the push they
/// make with his makeup and mood.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub strengths: [f64; 5],
    pub why: Reason,
    pub push: f64,
}

/// What every man at a club shares: the bars at each position, how badly
/// it loses, whether the head coach is new.
pub struct ClubRead {
    bars: [f64; crate::positions::POSITION_COUNT],
    losing: f64,
    far: Option<usize>,
}

pub fn club_read(w: &World, t: usize) -> ClubRead {
    // The last two seasons and, five games in, this one.
    let (mut wins, mut games) = (0.0, 0.0);
    let mut add = |win: f64, all: f64, weight: f64| {
        if all > 0.0 {
            wins += weight * win / all;
            games += weight;
        }
    };
    let mut last_coach = None;
    for s in w.nfl_seasons.iter().rev().take_while(|s| s.year >= w.year - 2).filter(|s| s.team == t) {
        let ago = w.year - s.year;
        add(s.wins as f64 + 0.5 * s.ties as f64, (s.wins + s.losses + s.ties) as f64, if ago <= 1 { 1.0 } else { 0.5 });
        last_coach = last_coach.or(s.coach);
    }
    if let Some(s) = w.nfl_season.as_ref().filter(|s| s.year == w.year && t < s.wins.len())
        && w.nfl_seasons.last().is_none_or(|x| x.year < w.year)
    {
        let g = (s.wins[t] + s.losses[t] + s.ties[t]) as f64;
        if g >= 5.0 {
            add(s.wins[t] as f64 + 0.5 * s.ties[t] as f64, g, 1.3);
        }
    }
    let share = if games > 0.0 { wins / games } else { 0.5 };
    let mut losing = clamp((0.45 - share) / 0.17, 0.0, 1.0);
    // A new head coach is a reason to wait and see.
    if last_coach.is_some() && last_coach != w.nfl[t].head_coach {
        losing *= 0.6;
    }
    ClubRead {
        bars: crate::world::people::starter_bars(w, &w.clubs[t].roster, crate::league::depth_slots),
        losing,
        far: crate::world::franchise::era_in(w, t, w.year).and_then(|e| crate::world::geo::state_index(e.state)),
    }
}

/// Whether man `i` is one who could ask club `t` for a trade: on its 53
/// with a deal that outlasts this league year's start, at least a season
/// with it, not a rookie earning his place, no request of his resting.
fn may_ask(w: &World, t: usize, i: usize, d: Date) -> bool {
    let Some(c) = w.people[i].pro.as_ref() else { return false };
    let Some(k) = c.contract.as_ref() else { return false };
    c.status == Status::Roster
        && !w.people[i].player.position.is_specialist()
        && k.team == t
        && k.last_year() >= w.year
        && tradable(k, w.year)
        && c.suspended == 0
        && c.exempt == 0
        && !c.wants_out
        && c.ask.and_then(|a| a.over).is_none_or(|o| o.days_to(d) >= REST)
        && c.seasons.iter().any(|s| s.team == Some(t) && s.games > 0 && (s.year < w.year))
}

/// Whether he may ask out of his deal this year: not one he signed this
/// league year, so a man who chose to stay in March doesn't ask out in May,
/// though his club may trade him from camp on (`bargain::settled`). A rookie
/// deal and a tag, which he didn't choose, can.
fn tradable(k: &money::Contract, year: i32) -> bool {
    k.signed < year || matches!(k.kind, money::Kind::Rookie | money::Kind::Franchise | money::Kind::Transition)
}

/// Man `i`'s reasons and push today.
pub fn case(w: &World, t: usize, i: usize, club: &ClubRead) -> Case {
    let p = &w.people[i];
    let tr = &p.player.personality.traits;
    let c = p.pro.as_ref().expect("a pro");
    let pos = p.player.position;
    let g = goals(w, i);
    let slots = depth_slots(pos);
    let place = w.clubs[t].depth[pos.index()].iter().position(|&j| j == i).unwrap_or(99);

    // Role: what he sees he should be against what he is. It hurts most in
    // a man who had the job, then a high pick still waiting for one; an
    // injured man's place isn't a slight.
    let started = c.seasons.iter().rev().find(|s| s.games > 0 && s.year < w.year).is_some_and(|s| s.starts >= 8);
    let high = c.draft.is_some_and(|x| x.1 <= 2) && w.year - c.first_year <= 4;
    let role = if c.out_weeks > 0 {
        0.0
    } else {
        let short = crate::world::people::role_short(p, place, slots, club.bars[pos.index()]);
        let stake = match (started, high) {
            (true, _) => 0.9,
            (false, true) => 0.85,
            (false, false) => 0.6,
        };
        clamp(short / 0.8, 0.0, 1.0) * stake * (0.6 + 0.8 * g.role).min(1.0)
    };

    // Losing: a man who can still play and wants to win, older more so.
    let grade = market::market_grade(w, pos, market::consensus(w, i));
    let good = clamp((grade - 74.0) / 8.0, 0.0, 1.0);
    let old = if p.player.age >= 27 { 1.0 } else { 0.6 };
    let rebuild = if w.clubs[t].office.mode == Mode::Rebuild { 1.15 } else { 1.0 };
    let losing = if place < slots.starters {
        clamp(club.losing * rebuild * good * old * (0.5 + 0.9 * g.winning), 0.0, 1.0)
    } else {
        0.0
    };

    // Coach or club: what he keeps for the head coach and for the club.
    let trust = market::one_trust(w, i, t).min(p.trust as f64);
    let coach = clamp((0.4 - trust) / 0.3, 0.0, 1.0);

    // Pay: paid well under his market with his deal running down.
    let k = c.contract.as_ref();
    let pay = match (k, crate::world::people::pay_and_worth(w, i)) {
        (Some(k), Some((apy, worth)))
            if apy > 0.0
                && worth > 0.02 * money::price_cap(w.year)
                && k.last_year() - w.year <= 2
                && (k.signed < w.year || matches!(k.kind, money::Kind::Franchise | money::Kind::Transition)) =>
        {
            clamp((worth / apy - 1.2) / 0.75, 0.0, 1.0) * clamp(0.4 + 0.8 * g.greed, 0.0, 1.0)
        }
        _ => 0.0,
    };

    // Home: a parent ill in the last three months and the club in another
    // state (`folk::life`).
    let ill = w.folk.life.events.iter().rev().any(|e| {
        e.id == p.player.id
            && e.event == crate::world::folk::life::Event::ParentIll
            && (0..90).contains(&e.date.days_to(w.today))
    });
    let home = if ill && club.far != Some(p.home_state) { 0.45 + 0.5 * g.home } else { 0.0 };

    let strengths = [role, losing, coach, pay, clamp(home, 0.0, 1.0)];
    let (at, top) = strengths.iter().enumerate().fold((0, 0.0), |b, (k, &x)| if x > b.1 { (k, x) } else { b });
    let rest = strengths.iter().sum::<f64>() - top;
    let push = 0.75 * top + 0.25 * rest.min(1.0) + 0.06 * tr.z(Trait::Temper) + 0.05 * tr.z(Trait::Ego)
        - 0.1 * tr.z(Trait::Loyalty)
        - 0.5 * clamp(p.mood as f64, -0.5, 0.5);
    Case { strengths, why: Reason::ALL[at], push }
}

/// How much of the year's asking falls in a week: after the season and
/// before the draft, at camp, and in the weeks to the deadline (real
/// requests cluster there); none once the deadline is past, when there is
/// no trade to get.
fn season_of(w: &World, d: Date) -> f64 {
    let y = &w.dates;
    if d < y.league_year.date.add(-45) {
        0.4
    } else if d < y.draft[0].date {
        1.2
    } else if d < y.veterans_report.add(-7) {
        0.4
    } else if d < y.nfl_kickoff {
        1.4
    } else if d < y.nfl_kickoff.add(21) {
        0.6
    } else if d < y.trade_deadline.date {
        1.6
    } else {
        0.0
    }
}

/// Other clubs that would start or rotate him (his agent's first calls).
fn suitors(w: &World, i: usize, from: usize) -> usize {
    crate::world::franchise::active_teams_in(w, w.year)
        .into_iter()
        .filter(|&b| b != from && plays_there(w, b, i))
        .count()
}

/// Whether club `b` grades him above the last man of its starters and
/// rotation at his spot.
pub(crate) fn plays_there(w: &World, b: usize, i: usize) -> bool {
    let pos = w.people[i].player.position;
    let s = depth_slots(pos);
    let mine = super::grade(w, b, i);
    let above = w.clubs[b].depth[pos.index()].iter().filter(|&&j| super::grade(w, b, j) >= mine).count();
    above < s.starters + s.rotation
}

/// Whether man `i` would go to club `b`: one tired of losing won't join a
/// club that isn't trying to win, and one who asked to come to you
/// (the Headhunter's First Call) goes nowhere else.
pub(crate) fn would_join(w: &World, i: usize, b: usize) -> bool {
    if let Some(t) = crate::world::ten::headhunter::asked_for(w, i) {
        return t == b;
    }
    let losing = w.people[i].pro.as_ref().and_then(|c| c.open_ask()).is_some_and(|a| a.why == Reason::Losing);
    !losing || w.clubs[b].office.mode != Mode::Rebuild
}

/// Every man who could ask today with his club, his case and how many
/// clubs would play him, for the measure (`ask_check`).
pub fn cases(w: &World) -> Vec<(usize, usize, Case, usize)> {
    let d = w.today;
    let mut out = Vec::new();
    for t in crate::world::franchise::active_teams_in(w, w.year) {
        let club = club_read(w, t);
        for &i in &w.clubs[t].roster {
            if may_ask(w, t, i, d) {
                out.push((t, i, case(w, t, i, &club), suitors(w, i, t)));
            }
        }
    }
    out
}

fn key(w: &World, salt: u64, d: Date, i: usize) -> f64 {
    key_uniform(w.options.seed as u64 ^ 0xA5C0_0000 ^ salt << 40 ^ d.0 as u64, w.people[i].player.id as u64)
}

/// He asks: `public` when it comes out at once.
pub(crate) fn open(w: &mut World, i: usize, d: Date, why: Reason, public: bool) {
    let Some(c) = w.people[i].pro.as_mut() else { return };
    c.wants_out = true;
    c.ask = Some(Ask { why, since: d, said: Said::Waiting, said_on: None, public: false, over: None });
    let year = w.year;
    let my = w.market.year_mut(year);
    my.trade_asks[why as usize] += 1;
    if public {
        tell(w, i, d);
    }
}

/// He asks to be traded to you (the Headhunter's First Call), and his club
/// lets him: between the two clubs and him, so no news and no other club.
pub(crate) fn for_you(w: &mut World, i: usize, d: Date, why: Reason) {
    open(w, i, d, why, false);
    if let Some(a) = w.people[i].pro.as_mut().and_then(|c| c.ask.as_mut()) {
        a.said = Said::Seek;
        a.said_on = Some(d);
    }
}

/// It comes out: the news, and a line on his page.
fn tell(w: &mut World, i: usize, d: Date) {
    let Some(a) = w.people[i].pro.as_ref().and_then(|c| c.open_ask()) else { return };
    if a.public {
        return;
    }
    let Some(t) = w.people[i].pro.as_ref().and_then(|c| c.team) else { return };
    let name = w.nfl[t].name;
    let who = super::describe(w, i);
    let p = &mut w.people[i];
    let age = p.row_age();
    p.note(format!("Asked the {name} for a trade at {age}: {}.", a.why.words()));
    if let Some(a) = p.pro.as_mut().and_then(|c| c.ask.as_mut()) {
        a.public = true;
    }
    w.market.year_mut(w.year).asks_public += 1;
    post(w, d, Some(t), Some(i), Loudness::Medium, Kind::News, format!("{who} requests a trade: {}.", a.why.words()));
}

/// The club's answer. A no costs his trust in the club, more for a proud
/// man; permission is news, since every club hears from his agent.
fn say(w: &mut World, t: usize, i: usize, d: Date, seek: bool) {
    let ego = w.people[i].player.personality.traits.z(Trait::Ego).max(0.0);
    let name = w.nfl[t].name;
    let who = super::describe(w, i);
    let year = w.year;
    let Some(c) = w.people[i].pro.as_mut() else { return };
    let Some(a) = c.ask.as_mut() else { return };
    a.said = if seek { Said::Seek } else { Said::No };
    a.said_on = Some(d);
    let public = a.public;
    c.trust = clamp(c.trust + if seek { 0.05 } else { -0.05 - 0.04 * ego }, 0.0, 1.0);
    if seek {
        w.market.year_mut(year).asks_allowed += 1;
        let text = format!("The {name} give {who} permission to seek a trade.");
        post(w, d, Some(t), Some(i), Loudness::Medium, Kind::News, text);
    } else if public {
        let text = format!("The {name} say they won't trade {who}.");
        post(w, d, Some(t), Some(i), Loudness::Small, Kind::News, text);
    }
}

/// How likely an AI club is to let his agent look for a trade: it keeps a
/// man it starts and still wants, and lets go of one it doesn't play, an
/// older one while it rebuilds, one its GM didn't bring in, one in his last
/// year.
fn lets_go(w: &World, t: usize, i: usize) -> f64 {
    let p = &w.people[i];
    let Some(c) = p.pro.as_ref() else { return 0.0 };
    let o = &w.clubs[t].office;
    if o.owner.pet == Some(i) {
        return 0.0;
    }
    let pos = p.player.position;
    let place = w.clubs[t].depth[pos.index()].iter().position(|&j| j == i).unwrap_or(99);
    let own = c.draft.is_some_and(|x| x.3 == t && o.gm.drafted(x.0));
    let mut x = if place < depth_slots(pos).starters { 0.12 } else { 0.6 };
    if o.mode == Mode::Rebuild && p.player.age >= 27 {
        x += 0.35;
    }
    if o.mode == Mode::Contend && place < depth_slots(pos).starters {
        x -= 0.08;
    }
    if !own {
        x += 0.25 * o.gm.not_my_guy;
    }
    if c.contract.as_ref().is_some_and(|k| k.last_year() == w.year) {
        x += 0.12;
    }
    if trades::player_points(w, t, i) < 0.0 {
        x += 0.2;
    }
    clamp(x, 0.03, 0.95)
}

/// Each Tuesday: new requests, the clubs' answers, and the ones that come
/// out, are thought over again or taken back.
pub(crate) fn week(w: &mut World, d: Date) {
    let year = w.year;
    let weight = season_of(w, d);
    for t in 0..w.clubs.len() {
        if !crate::world::franchise::active_in(w, t, year) || w.clubs[t].roster.is_empty() {
            continue;
        }
        let club = club_read(w, t);
        for i in w.clubs[t].roster.clone() {
            let Some(c) = w.people[i].pro.as_ref() else { continue };
            if c.wants_out {
                if c.open_ask().is_some() {
                    follow(w, t, i, d, &club);
                }
                continue;
            }
            if weight <= 0.0 || !may_ask(w, t, i, d) {
                continue;
            }
            let x = case(w, t, i, &club);
            let odds = WEEK * weight * clamp((x.push - BAR) / FULL, 0.0, 1.5);
            if odds <= 0.0 || key(w, 1, d, i) >= odds || suitors(w, i, t) < SUITORS {
                continue;
            }
            // Out loud from the start: a hot temper, or a star the
            // reporters follow.
            let loud = 0.25 + 0.15 * w.people[i].player.personality.traits.z(Trait::Temper);
            open(w, i, d, x.why, key(w, 2, d, i) < loud);
        }
    }
}

/// One open request's week.
fn follow(w: &mut World, t: usize, i: usize, d: Date, club: &ClubRead) {
    let Some(a) = w.people[i].pro.as_ref().and_then(|c| c.open_ask()) else { return };
    let days = a.since.days_to(d);
    let yours = fo::yours(w, t, Duty::Trades);
    let past = d > w.dates.trade_deadline.date;
    // He takes it back: the reason has faded, or the club said no and
    // there is no trade to get until spring.
    let now = case(w, t, i, club);
    let holding = w.people[i].pro.as_ref().is_some_and(|c| c.hold != market::Hold::None);
    let back = if holding || days < 7 {
        0.0
    } else if now.push < BAR * CALM {
        0.4
    } else if a.said == Said::No {
        0.04 + if past { 0.08 } else { 0.0 }
    } else if past {
        0.05
    } else {
        0.0
    };
    if key(w, 3, d, i) < back {
        take_back(w, t, i, d);
        return;
    }
    match a.said {
        Said::Waiting if yours => {
            if days >= YOURS {
                say(w, t, i, d, false);
                let name = w.people[i].name.clone();
                let text =
                    format!("{name} asked you for a trade two weeks ago and has no answer. He takes it as a no.");
                fo::tell_about(w, d, text, false, &[i]);
            }
        }
        Said::Waiting if days >= 6 => {
            // The deal he wants, when the deal is the reason and the club
            // and he can agree on one (`market::extend` closes the ask).
            if a.why == Reason::Pay
                && market::extendable(w, i, d, true)
                && !fo::yours(w, t, Duty::Contracts)
                && !fo::nfl::talking(w, t, i)
                && market::extend_talk(w, d, true, t, i)
            {
                w.market.year_mut(w.year).asks_paid += 1;
                return;
            }
            let seek = key(w, 4, d, i) < lets_go(w, t, i);
            say(w, t, i, d, seek);
            report(w, t, i, seek);
        }
        // No club takes his deal at any price: before the season his own
        // lets him go if that saves it room, and he finds a new one himself.
        Said::Seek
            if days >= PATIENCE
                && !yours
                && !fo::yours(w, t, Duty::Cap)
                && fo::deals::window_open(w)
                && d < w.dates.nfl_kickoff
                && w.clubs[t].office.owner.pet != Some(i)
                && w.people[i].pro.as_ref().is_some_and(|c| c.out_weeks == 0) =>
        {
            let x = calls(w, d, t, i);
            if x.top <= 0.0 && market::no_taker(w, t, i, d) {
                return;
            }
        }
        Said::No if !yours => {
            // Clubs do come around (the Browns on Kareem Hunt in 2022): in
            // the spring and as the deadline nears.
            let near = (0..=14).contains(&d.days_to(w.dates.trade_deadline.date));
            let spring = d < w.dates.draft[0].date;
            if days >= 21 && (near || spring) && key(w, 5, d, i) < 0.35 * lets_go(w, t, i) {
                say(w, t, i, d, true);
                report(w, t, i, true);
            }
        }
        _ => {}
    }
    // Left with a no or with silence, a hot head says it out loud.
    let a = w.people[i].pro.as_ref().and_then(|c| c.open_ask());
    if a.is_some_and(|a| !a.public && a.said != Said::Seek) && days >= 7 {
        let temper = w.people[i].player.personality.traits.z(Trait::Temper);
        if key(w, 6, d, i) < clamp(0.1 + 0.08 * temper, 0.02, 0.3) {
            tell(w, i, d);
        }
    }
}

/// Your staff's answer, for the morning report when it holds your trades.
fn report(w: &mut World, t: usize, i: usize, seek: bool) {
    let name = w.people[i].name.clone();
    let (what, why) = if seek {
        (format!("Let {name}'s agent look for a trade"), "he asked out, and the club can do without him".to_string())
    } else {
        (format!("Told {name} no on his trade request"), "the club still counts on him".to_string())
    };
    fo::report::club(w, t, Duty::Trades, Some(i), what, why, fo::report::Door::to("fo_trades", "Take trades back"));
}

fn take_back(w: &mut World, t: usize, i: usize, d: Date) {
    let who = super::describe(w, i);
    let year = w.year;
    let Some(c) = w.people[i].pro.as_mut() else { return };
    let public = c.shopped();
    c.wants_out = false;
    if let Some(a) = c.ask.as_mut() {
        a.over = Some(d);
    }
    w.market.year_mut(year).asks_dropped += 1;
    if public {
        let text = format!("{who} takes back his trade request.");
        post(w, d, Some(t), Some(i), Loudness::Small, Kind::News, text);
    } else if fo::club(w) == Some(t) {
        let text = format!("{} no longer wants a trade.", w.people[i].name);
        fo::tell_about(w, d, text, false, &[i]);
    }
}

/// What his agent hears when he calls every club about man `i`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Calls {
    /// What his club wants for him, in picks (`trades::player_price`).
    pub ask: f64,
    /// Clubs that would start or rotate him, that he would join.
    pub want: usize,
    /// Of those, clubs that can't fit his deal, or whose trade his own
    /// club couldn't fit.
    pub no_room: usize,
    /// Of the rest, clubs that value him with his deal under the ask.
    pub under: usize,
    /// The most any club with room values him, and the club that meets the
    /// ask by the most.
    pub top: f64,
    pub best: Option<(usize, f64)>,
}

pub fn calls(w: &World, d: Date, seller: usize, i: usize) -> Calls {
    let mut x = Calls { ask: super::bargain::reservation(w, seller, i).max(1.0), top: f64::MIN, ..Calls::default() };
    for b in crate::world::franchise::active_teams_in(w, w.year) {
        if b == seller
            || fo::yours(w, b, Duty::Trades)
            || !would_join(w, i, b)
            || !plays_there(w, b, i)
            // His no-trade clause lets him pick among them.
            || fo::deals::waives_not(w, i, seller, b)
        {
            continue;
        }
        x.want += 1;
        if !trades::cap_fits(w, d, b, seller, i) {
            x.no_room += 1;
            continue;
        }
        let v = trades::player_price(w, b, i);
        x.top = x.top.max(v);
        if v < x.ask {
            x.under += 1;
        } else if x.best.is_none_or(|y| v > y.1) {
            x.best = Some((b, v));
        }
    }
    x
}

/// His agent's calls, each Tuesday a trade can be made and on deadline day:
/// every club that would play him is asked, not only the ones whose biggest
/// hole is his spot, and the one that values him most talks to his club,
/// which wants its own price for him less what the league knows it can't
/// hold out for. A man tired of losing says no to a club that isn't trying
/// to win. Whether a deal was struck.
pub(crate) fn shop(w: &mut World, d: Date, window: Window) -> bool {
    if window != Window::Agreed && !fo::deals::window_open(w) {
        return false;
    }
    let mut moved = false;
    let teams = crate::world::franchise::active_teams_in(w, w.year);
    for &seller in &teams {
        for i in w.clubs[seller].roster.clone() {
            let Some(c) = w.people[i].pro.as_ref() else { continue };
            if c.open_ask().is_none_or(|a| a.said != Said::Seek) {
                continue;
            }
            let Some(k) = c.contract.as_ref().filter(|k| k.team == seller) else { continue };
            if !super::handshake::fit(w, i) || w.clubs[seller].office.owner.pet == Some(i) {
                continue;
            }
            if !tradable(k, super::handshake::first_year(w)) || super::handshake::spoken(w, w.people[i].player.id) {
                continue;
            }
            // Talks take weeks; the deadline makes everyone decide.
            if key(w, 7, d, i) >= if d == w.dates.trade_deadline.date { 0.8 } else { 0.35 } {
                continue;
            }
            let calls = calls(w, d, seller, i);
            let Some((buyer, _)) = calls.best else { continue };
            moved |= trades::close_deal(w, d, window, buyer, seller, i, calls.ask);
        }
    }
    moved
}

/// Your answer to one of your own players: `seek` lets his agent find a
/// trade (the calls come to you), else you tell him no.
pub fn answer(w: &mut World, id: u32, seek: bool) -> Result<String, String> {
    let t = fo::club(w).ok_or("You don't run an NFL club.")?;
    let i = fo::index_of(w, id).ok_or("No such player.")?;
    let c = w.people[i].pro.as_ref().filter(|c| c.team == Some(t)).ok_or("He isn't your player.")?;
    if !c.wants_out {
        return Err("He isn't asking for a trade.".into());
    }
    if c.ask.is_none() {
        // A request from a file before the reasons were kept came out of a
        // contract holdout.
        let d = w.today;
        let ask = Ask { why: Reason::Pay, since: d, said: Said::Waiting, said_on: None, public: true, over: None };
        w.people[i].pro.as_mut().unwrap().ask = Some(ask);
    }
    let want = if seek { Said::Seek } else { Said::No };
    let a = w.people[i].pro.as_ref().and_then(|c| c.open_ask()).ok_or("He isn't asking for a trade.")?;
    let name = w.people[i].name.clone();
    if a.said == want {
        return Err(if seek { "His agent is already looking.".into() } else { "You already told him no.".into() });
    }
    let d = w.today;
    say(w, t, i, d, seek);
    let text = if seek {
        format!("You let {name}'s agent look for a trade. Offers come to you, and you still decide.")
    } else {
        format!("You told {name} he isn't being traded.")
    };
    fo::note(w, text.clone(), Some(id));
    crate::world::folk::persona::coming::trade_answered(w, id, &text);
    Ok(text)
}
