//! Which teams go to which bowls, and the teams that say no.
//!
//! Bowls don't take the best team left. Each has its leagues and its turn;
//! when its turn comes it may take any team within a win of the league's
//! best one left, and it wants a name, a fan base that travels and a short
//! trip, and not the team it had last year or a game its two sides already
//! played this fall (`appeal`). A bowl whose league has run out waits until
//! every league has placed its teams, then takes one of those left; five-win
//! teams come last. The big bowls outside the playoff still go by the
//! committee's order, as their contracts do.
//!
//! A team may say no (`answers`): one whose head coach has just left, one
//! out of men, one that thought it was in the playoff. It was next to
//! unheard of before 2020 and three teams with the wins did it in 2025;
//! seven of the ten five-win teams asked that year said no too. The next
//! team asked plays instead. Yours is asked too, and you have until
//! Tuesday (`choice`, `turn_down`).
//!
//! Every size here is proposed, not confirmed.

use std::collections::{HashMap, HashSet};

use super::World;
use super::college::{CollegeSeason, PollKind};
use super::data::Division;
use super::schedule::{Game, GameKind};
use super::season::{key_normal, key_uniform};
use crate::calendar::Date;
use crate::calendar::data::BOWLS;
use crate::calendar::{Event, Kind, Level, Loudness};

/// A bowl played: who was there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Visit {
    pub year: i16,
    /// The bowl's place in `BOWLS`, as `GameKind::Bowl` keeps it.
    pub bowl: u8,
    pub teams: [u16; 2],
}

/// The first season five-win teams filled bowls by their Academic Progress
/// Rate, and the first in which a bowl's own league may send one of its own
/// before the rate decides.
const RATE_ORDER: i32 = 2015;
const OWN_LEAGUE_FIRST: i32 = 2026;

/// Seasons a bowl's guests are remembered.
const VISITS_KEPT: i32 = 4;

/// Why a team said no.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum No {
    /// Its head coach left.
    Coach,
    /// Too few healthy men.
    Men,
    /// Just missed the playoff.
    Snub,
    /// The 2020 season.
    Covid,
    /// Nothing in particular: the players had had enough.
    Done,
    /// Your own call.
    You,
}

/// A place in a bowl turned down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TurnedDown {
    pub team: u16,
    pub bowl: u8,
    /// Who plays instead, and against whom.
    pub by: u16,
    pub against: u16,
    pub why: No,
}

/// The bowls' guests of the last few seasons, as a new season starts with
/// them: last season's added, the oldest let go.
pub(crate) fn book(w: &World) -> Vec<Visit> {
    let Some(prev) = w.college_prev.as_ref() else { return Vec::new() };
    let mut v = prev.bowl_book.clone();
    v.extend(prev.games.iter().filter_map(|g| match g.kind {
        GameKind::Bowl(k) if g.played.is_some_and(|p| !p.cancelled) => {
            Some(Visit { year: prev.year as i16, bowl: k as u8, teams: [g.home as u16, g.away as u16] })
        }
        _ => None,
    }));
    v.retain(|x| x.year as i32 > w.year - 1 - VISITS_KEPT);
    v
}

// --- Who a bowl wants ---------------------------------------------------------------------

/// What ten places in the committee's order are worth to a bowl.
const RANK_TEN: f64 = 0.2;
/// A full fan base against none.
const FANS: f64 = 0.6;
/// A campus next door against one across the country, for a full fan base:
/// how near a school is counts by how many would come.
const NEAR: f64 = 0.5;
/// The miles over which a trip loses about two thirds of its drivers.
const DRIVE: f64 = 350.0;
/// The bowl's guest last year, and for the last two in a row.
const AGAIN: f64 = -0.4;
const THIRD_TIME: f64 = -1.5;
/// Each visit in the seasons before that.
const BEEN: f64 = -0.1;
/// Two teams that met this season, or met in a bowl last year.
const REMATCH: f64 = -1.5;
const REMATCH_BOWL: f64 = -0.5;
/// A bowl committee's own taste.
const TASTE: f64 = 0.1;
/// A league's team may be passed for one this many wins behind it.
const WITHIN: u32 = 1;

/// A bowl season being drawn.
pub(crate) struct Draw<'a> {
    w: &'a World,
    cs: &'a CollegeSeason,
    ranked: &'a [usize],
    pos: &'a HashMap<usize, usize>,
    /// Each pair that met this season, lower id first.
    met: HashSet<(usize, usize)>,
    book: Vec<Visit>,
}

fn pair(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

/// Whether a team is in a bowl's pick of `conf`'s teams: its own, and Notre
/// Dame among the ACC's since 2014.
fn in_pool(w: &World, t: usize, conf: &str, year: i32) -> bool {
    let p = &w.programs[t];
    p.conference == conf || conf == "ACC" && year >= 2014 && p.real_name == "Notre Dame"
}

/// Five-win teams, given in the committee's order, as the NCAA asks them:
/// by their four-year Academic Progress Rate (`apr`) since the 2015 season,
/// one without a rate last, and in the committee's order before it. From
/// 2026 the bowl's own league may first send any of its own at 930 or
/// better. Each: the team, whether it is in the bowl's league, its rate.
pub(crate) fn by_rate(year: i32, mut teams: Vec<(usize, bool, Option<u32>)>) -> Vec<usize> {
    if year >= RATE_ORDER {
        teams.sort_by_key(|&(_, league, rate)| {
            let own = year >= OWN_LEAGUE_FIRST && league && rate.is_some_and(|r| r >= super::apr::LINE);
            // The league sends the one it likes, the country goes by rate.
            (!own, (!own).then_some(std::cmp::Reverse(rate)))
        });
    }
    teams.into_iter().map(|t| t.0).collect()
}

impl<'a> Draw<'a> {
    pub(crate) fn new(
        w: &'a World,
        cs: &'a CollegeSeason,
        ranked: &'a [usize],
        pos: &'a HashMap<usize, usize>,
    ) -> Draw<'a> {
        let met = cs
            .games
            .iter()
            .filter(|g| g.division == Division::FBS && g.played.is_some_and(|p| !p.cancelled))
            .map(|g| pair(g.home, g.away))
            .collect();
        // A file from before the book reads last season's games.
        let book = if cs.bowl_book.is_empty() { book(w) } else { cs.bowl_book.clone() };
        Draw { w, cs, ranked, pos, met, book }
    }

    fn free(&self, t: usize, taken: &HashSet<usize>) -> bool {
        !self.cs.banned.get(t).copied().unwrap_or(false) && !taken.contains(&t)
    }

    /// How much bowl `k` wants team `t`, against `opp` when its other side
    /// is known.
    fn appeal(&self, t: usize, k: usize, opp: Option<usize>) -> f64 {
        let (w, year) = (self.w, self.cs.year);
        let p = &w.programs[t];
        let b = &BOWLS[k];
        let state = super::geo::state_index(b.state).unwrap_or(0);
        let miles = super::geo::miles_between(super::geo::campus(p.state, &p.city), super::geo::place(state, b.town));
        let place = self.pos.get(&t).copied().unwrap_or(140) as f64;
        let mut x = -RANK_TEN * place / 10.0 + p.fans * (FANS + NEAR * (-miles / DRIVE).exp());
        let here = |y: i32| {
            self.book.iter().any(|v| v.year as i32 == y && v.bowl as usize == k && v.teams.contains(&(t as u16)))
        };
        x += match (here(year - 1), here(year - 2)) {
            (true, true) => THIRD_TIME,
            (true, false) => AGAIN,
            _ => 0.0,
        };
        x += BEEN * (2..=VISITS_KEPT).filter(|&n| here(year - n)).count() as f64;
        if let Some(o) = opp {
            if self.met.contains(&pair(t, o)) {
                x += REMATCH;
            }
            let last = |v: &&Visit| v.year as i32 == year - 1 && v.teams.contains(&(t as u16));
            if self.book.iter().filter(last).any(|v| v.teams.contains(&(o as u16))) {
                x += REMATCH_BOWL;
            }
        }
        let seed = w.options.seed as u64 ^ ((year as u64) << 20) ^ 0xB0E1;
        x + TASTE * key_normal(seed ^ ((k as u64) << 40), t as u64)
    }

    /// The best team of `conf` bowl `k` can have ("any" is anyone): the one
    /// it wants most among those within a win of the league's best one left.
    /// A big bowl takes the best-ranked, but for a game already played.
    fn league_pick(&self, k: usize, conf: &str, taken: &HashSet<usize>, opp: Option<usize>) -> Option<usize> {
        let (w, year) = (self.w, self.cs.year);
        let other = |t: usize| opp.is_none_or(|o| w.programs[o].conference != w.programs[t].conference);
        let left = |t: &usize| {
            self.free(*t, taken)
                && self.cs.results[*t].wins >= 6
                && (conf == "any" || in_pool(w, *t, conf, year))
                && other(*t)
        };
        if BOWLS[k].major || conf == "any" {
            let fresh = |t: &usize| opp.is_none_or(|o| !self.met.contains(&pair(*t, o)));
            let mut best = self.ranked.iter().copied().filter(left);
            let first = best.next()?;
            // One place down for a new game is as far as a big bowl goes.
            return Some(if fresh(&first) { first } else { best.next().filter(fresh).unwrap_or(first) });
        }
        let pool: Vec<usize> = self.ranked.iter().copied().filter(left).collect();
        let top = pool
            .iter()
            .filter(|&&t| w.programs[t].conference == conf)
            .map(|&t| self.cs.results[t].wins)
            .max()
            .or_else(|| pool.iter().map(|&t| self.cs.results[t].wins).max())?;
        self.wanted(k, pool.into_iter().filter(|&t| self.cs.results[t].wins + WITHIN >= top), opp)
    }

    /// The one of `teams` bowl `k` wants most.
    fn wanted(&self, k: usize, teams: impl Iterator<Item = usize>, opp: Option<usize>) -> Option<usize> {
        teams
            .map(|t| (t, self.appeal(t, k, opp)))
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
            .map(|(t, _)| t)
    }

    /// The five-win teams that could fill a place of `conf`'s, in the order
    /// they are asked (`by_rate`).
    fn short_order(&self, conf: &str) -> Vec<usize> {
        let (w, year) = (self.w, self.cs.year);
        let teams = self.ranked.iter().copied().filter(|&t| self.cs.results[t].wins == 5);
        by_rate(year, teams.map(|t| (t, in_pool(w, t, conf, year), super::apr::public_rate(w, t))).collect())
    }

    /// Anyone left for bowl `k`, whose place was `conf`'s: teams with the
    /// wins, then five-win teams, who may say no.
    fn left_over(&self, k: usize, conf: &str, taken: &HashSet<usize>, opp: Option<usize>) -> Option<usize> {
        let w = self.w;
        let ok = |t: usize, wins: std::ops::RangeInclusive<u32>| {
            self.free(t, taken)
                && wins.contains(&self.cs.results[t].wins)
                && opp.is_none_or(|o| w.programs[o].conference != w.programs[t].conference)
        };
        let full = self.ranked.iter().copied().filter(|&t| ok(t, 6..=u32::MAX));
        self.wanted(k, full, opp).or_else(|| {
            let short = |t: &usize| ok(*t, 5..=5);
            let says_yes = |t: &usize| w.runs_program(*t) || !short_says_no(w, self.cs.year, *t);
            // With no yes left a league leans on the first of them.
            let order = self.short_order(conf);
            order.iter().copied().find(|t| short(t) && says_yes(t)).or_else(|| order.iter().copied().find(short))
        })
    }

    /// The season's bowls outside the playoff: each open bowl's place in
    /// `BOWLS` and its two teams.
    pub(crate) fn fill(&self, open: &[usize], taken: &mut HashSet<usize>) -> Vec<(usize, usize, usize)> {
        let mut slots: Vec<(usize, [Option<usize>; 2])> = Vec::new();
        for &k in open {
            let mut s = [None, None];
            for side in 0..2 {
                s[side] = self.league_pick(k, BOWLS[k].ties[side], taken, s[0]);
                taken.extend(s[side]);
            }
            slots.push((k, s));
        }
        for (k, s) in slots.iter_mut() {
            for side in 0..2 {
                if s[side].is_none() {
                    s[side] = self.left_over(*k, BOWLS[*k].ties[side], taken, s[1 - side]);
                    taken.extend(s[side]);
                }
            }
        }
        // Too few teams: the last bowls lend theirs to the first ones short.
        loop {
            let short = |x: &(usize, [Option<usize>; 2])| x.1.iter().flatten().count() == 1;
            let (Some(a), Some(b)) = (slots.iter().position(short), slots.iter().rposition(short)) else { break };
            if a == b {
                break;
            }
            let t = slots[b].1.iter_mut().find_map(Option::take);
            if let Some(e) = slots[a].1.iter_mut().find(|e| e.is_none()) {
                *e = t;
            }
        }
        let mut out = Vec::new();
        for (k, s) in slots {
            match s {
                [Some(a), Some(b)] => out.push((k, a, b)),
                [Some(t), None] | [None, Some(t)] => {
                    taken.remove(&t);
                }
                _ => {}
            }
        }
        out
    }
}

// --- Saying no ----------------------------------------------------------------------------

fn seed(w: &World, year: i32, salt: u64) -> u64 {
    w.options.seed as u64 ^ ((year as u64) << 20) ^ salt
}

/// How used schools were to saying no: unheard of before 2020, the 2020
/// season's own flood aside, one every year or two to 2024, three in 2025.
fn no_era(year: i32) -> f64 {
    match year {
        ..=2019 => 0.0,
        2020..=2023 => 0.25,
        2024 => 0.6,
        _ => 1.0,
    }
}

/// A five-win team asked to fill a bowl says no: seven of ten did in 2025,
/// few before (Missouri in 2015).
fn short_says_no(w: &World, year: i32, t: usize) -> bool {
    let chance = match year {
        ..=2023 => 0.15,
        2024 => 0.4,
        _ => 0.65,
    };
    key_uniform(seed(w, year, 0xB0E5), t as u64) < chance
}

/// The share of a team's regulars, its 44 most used men, who can't play on
/// `day`.
fn regulars_out(w: &World, cs: &CollegeSeason, t: usize, day: Date) -> f64 {
    let mut men: Vec<(u32, u32)> = w.programs[t]
        .roster
        .iter()
        .map(|&i| w.people[i].player.id)
        .filter_map(|id| cs.snaps.get(&id).map(|s| (s.0 + s.1, id)))
        .collect();
    men.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    men.truncate(44);
    if men.is_empty() {
        return 0.0;
    }
    let out = men.iter().filter(|m| super::availability::college_game_bar(w, cs, m.1, day)).count();
    out as f64 / men.len() as f64
}

/// A team's chance to turn its bowl down and what weighs most in it.
fn says_no(w: &World, cs: &CollegeSeason, t: usize, day: Date) -> (f64, No) {
    let (p, r, year) = (&w.programs[t], &cs.results[t], cs.year);
    let mut parts = vec![(0.003, No::Done)];
    if year == 2020 {
        // About a fifth of the teams that could have gone stayed home.
        parts.push((0.8, No::Covid));
    }
    if p.hc_changed == year {
        parts.push((0.12, No::Coach));
    }
    let out = regulars_out(w, cs, t, day);
    parts.push((0.6 * (out - 0.2).max(0.0), No::Men));
    // One of the first four left out, with the record for it.
    let field = cs.brackets.iter().find(|b| b.division == Division::FBS);
    let cfp = cs.polls.iter().rev().find(|q| q.kind == PollKind::Cfp);
    if let (Some(field), Some(cfp)) = (field, cfp)
        && r.losses <= 3
        && cfp.top.iter().filter(|x| !field.seed.contains_key(x)).take(4).any(|&x| x == t)
    {
        parts.push((0.06, No::Snub));
    }
    // A happy room wants one more game together.
    let mood = (1.0 - 0.8 * p.team_mood as f64).clamp(0.4, 1.8);
    let sum: f64 = parts.iter().map(|x| x.0).sum();
    let why = parts.iter().max_by(|a, b| a.0.total_cmp(&b.0)).map_or(No::Done, |x| x.1);
    ((sum * no_era(year) * mood).min(0.9), why)
}

/// The game a team was asked to and hasn't played: a bowl outside the
/// playoff.
fn bowl_of(cs: &CollegeSeason, t: usize) -> Option<usize> {
    cs.games.iter().position(|g| matches!(g.kind, GameKind::Bowl(_)) && g.played.is_none() && g.involves(t))
}

/// Selection Day's afternoon: the staffs answer. Once the firings are in
/// (from 2027 they come the same Sunday).
pub(crate) fn answers(w: &mut World) {
    let Some(cs) = w.college.as_ref().filter(|cs| cs.started && no_era(cs.year) > 0.0) else { return };
    let year = cs.year;
    let mut nos: Vec<(usize, No)> = Vec::new();
    for g in cs.games.iter().filter(|g| matches!(g.kind, GameKind::Bowl(_)) && g.played.is_none()) {
        for t in [g.home, g.away] {
            // A five-win team answered when it was asked; yours is your call.
            if w.runs_program(t) || cs.results[t].wins < 6 {
                continue;
            }
            let (chance, why) = says_no(w, cs, t, g.date);
            if key_uniform(seed(w, year, 0xB0E2), t as u64) < chance {
                nos.push((t, why));
            }
        }
    }
    for (t, why) in nos {
        // Nobody left to take the place: its league holds it to the game.
        let _ = swap(w, t, why);
    }
}

/// `t` gives its bowl place up and the next team asked takes it. Returns
/// that team.
fn swap(w: &mut World, t: usize, why: No) -> Result<usize, String> {
    let cs = w.college.as_ref().ok_or("No college season.")?;
    let k = bowl_of(cs, t).ok_or("There is no bowl of yours to turn down.")?;
    let (g, year) = (&cs.games[k], cs.year);
    let GameKind::Bowl(bowl) = g.kind else { return Err("That game is not a bowl.".into()) };
    let against = g.opponent(t);
    let ranked = super::college::selection_order(w);
    let pos: HashMap<usize, usize> = ranked.iter().enumerate().map(|(k, &t)| (t, k)).collect();
    let mut taken: HashSet<usize> = cs.bowl_teams.clone();
    taken.extend(cs.brackets.iter().flat_map(|b| b.seed.keys().copied()));
    taken.extend(cs.turned_down.iter().map(|x| x.team as usize));
    taken.insert(t);
    let by = Draw::new(w, cs, &ranked, &pos)
        .left_over(bowl, &w.programs[t].conference, &taken, Some(against))
        .ok_or("No team is left to take the place, so your league holds you to the game.")?;
    let fined = fine(w, t, year);
    let wins = |t: usize| format!("{}-{}", cs.results[t].wins, cs.results[t].losses);
    let link = |t: usize| w.programs[t].real_name.clone();
    let reason = match why {
        No::Coach => " after its head coach left",
        No::Men => " with too many players out",
        No::Snub => " after missing the playoff",
        No::Covid => " and ends its season",
        No::Done | No::You => "",
    };
    let cost = if fined { format!(" The {} fines it $500,000.", w.programs[t].conference) } else { String::new() };
    let text = format!(
        "{} ({}) turns down the {}{reason}. {} ({}) plays {} instead.{cost}",
        link(t),
        wins(t),
        BOWLS[bowl].name,
        link(by),
        wins(by),
        link(against),
    );
    let mut e = Event::new(w.today, Level::College, Kind::News, Loudness::Medium, text);
    for x in [t, by, against] {
        e = e.school_link(x, &w.programs[x].real_name);
    }
    w.calendar.post(e);
    if fined && let Some(d) = w.finance.college.get_mut(t) {
        d.now.l[super::finance::college::OTHER_COSTS] += FINE;
        d.cash_month(w.today.month(), -FINE);
    }
    let better = pos.get(&by) < pos.get(&against);
    let cs = w.college.as_mut().unwrap();
    let g = &mut cs.games[k];
    (g.home, g.away) = if better { (by, against) } else { (against, by) };
    g.line = None;
    cs.bowl_teams.remove(&t);
    cs.bowl_teams.insert(by);
    cs.turned_down.push(TurnedDown { team: t as u16, bowl: bowl as u8, by: by as u16, against: against as u16, why });
    Ok(by)
}

/// What the Big 12 fined Iowa State and Kansas State in December 2025.
const FINE: f32 = 500_000.0;

/// Whether a team's league fines it for leaving its bowl a place short: the
/// power leagues, from 2025.
fn fine(w: &World, t: usize, year: i32) -> bool {
    year >= 2025 && w.programs[t].power_four() && w.programs[t].real_name != "Notre Dame"
}

// --- Your own call ------------------------------------------------------------------------

/// Your bowl, while you may still turn it down.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub bowl: &'static str,
    pub against: usize,
    pub day: Date,
    /// Your league would fine the school.
    pub fined: bool,
    /// The share of your regulars who couldn't play today.
    pub out: f64,
    /// Your staff would stay home.
    pub staff_no: bool,
}

/// The last day to answer: the Tuesday after Selection Day.
pub fn answer_by(w: &World) -> Date {
    w.dates.selection_day.add(2)
}

/// Whether your team may still turn its bowl down, and what there is to
/// weigh.
pub fn choice(w: &World, p: usize) -> Option<Choice> {
    let cs = w.college.as_ref()?;
    if w.today < w.dates.selection_day || w.today > answer_by(w) || !w.runs_program(p) {
        return None;
    }
    let g = &cs.games[bowl_of(cs, p)?];
    let GameKind::Bowl(k) = g.kind else { return None };
    let out = regulars_out(w, cs, p, g.date);
    Some(Choice {
        bowl: BOWLS[k].name,
        against: g.opponent(p),
        day: g.date,
        fined: fine(w, p, cs.year),
        out,
        staff_no: out > 0.4,
    })
}

/// You turn your bowl down: the next team asked plays instead. Your men lose
/// the game and its practices; the seniors take it hardest. Returns the team
/// that plays.
pub fn turn_down(w: &mut World, p: usize) -> Result<usize, String> {
    if choice(w, p).is_none() {
        return Err("The day to turn a bowl down has passed.".into());
    }
    let year = w.college.as_ref().map_or(w.year, |c| c.year);
    let by = swap(w, p, No::You)?;
    // No game left to sit out.
    if let Some(cs) = w.college.as_mut() {
        cs.bowl_doubts.clear();
    }
    let men: Vec<(u32, bool)> = w.programs[p]
        .roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|q| !q.cal.opted_out && q.cal.portal.is_none())
        .map(|q| (q.player.id, super::college::no_season_left(q, w.programs[p].division, year)))
        .collect();
    for (id, last) in men {
        let hit = if last { SENIOR_HURT } else { ROOM_HURT };
        super::folk::talks::mood_event(w, id, super::folk::talks::Reason::BowlOff, hit);
    }
    Ok(by)
}

/// What a bowl you turned down does to a man in his last season, and to the
/// rest of the room.
const SENIOR_HURT: f32 = -0.12;
const ROOM_HURT: f32 = -0.04;

/// The place a team was given after somebody else said no, or the new
/// opponent it was given: the latest of the two, for the team's own word.
pub(crate) fn changed(cs: &CollegeSeason, p: usize) -> Option<TurnedDown> {
    cs.turned_down.iter().rev().find(|x| x.by as usize == p || x.against as usize == p).copied()
}

/// The bowls' games at Selection Day, made by `mk`.
pub(crate) fn games(
    draw: &Draw,
    open: &[usize],
    taken: &mut HashSet<usize>,
    mk: impl Fn(usize, usize, usize) -> Game,
) -> Vec<Game> {
    draw.fill(open, taken).into_iter().map(|(k, a, b)| mk(k, a, b)).collect()
}
