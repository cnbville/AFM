//! What an NFL game still changes, and what a staff does about it: a club
//! whose seed is settled rests its regulars in the last week, and a club
//! out of the race hands its young quarterback the job.
//!
//! The race is read on every game day of the last nine weeks (`read`): the
//! games left are played out many ways and each club keeps the best and
//! the worst seed it can still get. Nothing here looks at hidden strength:
//! every game left is a coin flip, as the real read was made.
//!
//! Sized on the real league, 2015-2025 (`data/real-world/rest_starters.json`,
//! nflverse snap counts, injury reports and results):
//! - in the last week a club with its seed locked holds 56% of its healthy
//!   regulars to less than half their usual snaps (65% since 2020, 44%
//!   before), one whose seed can still move but not its bye or its home
//!   game 31%, and every other club 7% to 9%, as in any week;
//! - clubs differ a lot: some play everybody, some nobody;
//! - before the last week nobody rests (6% and 3%);
//! - a club out of the race doesn't shut its veterans down: 8.6% of its
//!   regulars play short in the last week, 7.9% on clubs still alive;
//! - it does look at its young quarterback: behind a veteran, a first or
//!   second-round pick takes the job in 45% of the weeks he is there to
//!   take it, a third to fifth-rounder in 10%, a later one in 6%.
//!
//! The sizes are proposed, not confirmed.

use super::World;
use super::nfl_year::NflSeason;
use super::pro::games::can_dress;
use super::season::{key_normal, key_uniform};
use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::league::depth_slots;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;

/// The weeks before the end of the season the race is read in.
const WEEKS: usize = 9;
/// Ways the games left are played out for one read.
const DRAWS: u64 = 400;
/// A seed out of the playoffs.
pub const OUT: u8 = 99;

/// What a club still plays for.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Race {
    /// The best and the worst seed it can still get (`OUT` outside).
    pub best: u8,
    pub worst: u8,
    /// The share of the ways the season can still go that put it in.
    pub chance: f32,
    /// Its bye or its home game in the first round can still change.
    pub place_open: bool,
}

impl Race {
    /// In whatever happens.
    pub fn clinched(&self) -> bool {
        self.worst != OUT
    }
    /// Its seed can't change any more.
    pub fn locked(&self) -> bool {
        self.clinched() && self.best == self.worst
    }
    /// Nothing worth a starter is left: in, with its bye and its home game
    /// settled either way.
    pub fn settled(&self) -> bool {
        self.clinched() && !self.place_open
    }
    /// Out of it, or as good as.
    pub fn done(&self) -> bool {
        self.chance < DONE
    }
    /// What is settled, in words a coach would use.
    pub fn words(&self) -> String {
        if self.locked() {
            format!("the {} seed is ours whatever happens", self.best)
        } else if self.settled() {
            format!("we're in, and all that can change is the {} seed or the {}", self.best, self.worst)
        } else if self.clinched() {
            format!("we're in, but we can still finish anywhere from the {} seed to the {}", self.best, self.worst)
        } else if self.best == OUT {
            "we're out of the race".into()
        } else if self.done() {
            "we're as good as out of the race".into()
        } else {
            "we still need this one".into()
        }
    }
}

/// A series or two, in snaps.
pub const SERIES: u16 = 15;

/// Out of the race: fewer than one way in fifty puts it in.
const DONE: f32 = 0.02;

/// A club's men held back in one game: each man's id and the most snaps he
/// plays (0: he sits), and the share of its regulars they are.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Rest {
    pub day: Option<Date>,
    pub men: Vec<(u32, u16)>,
    pub share: f32,
}

/// The season's read of the race and what each club did about it.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Stretch {
    /// The last read, by club, and its day.
    pub day: Option<Date>,
    pub race: Vec<Race>,
    /// The men each club holds back today.
    pub rest: Vec<Rest>,
    /// The young quarterback a beaten club gave the job to, for the rest
    /// of the season.
    pub trial: Vec<Option<u32>>,
}

/// The week a day's games belong to: the first with a game still to play.
fn week_now(s: &NflSeason) -> Option<usize> {
    s.slots.iter().position(|w| w.iter().any(|x| !x.played))
}

/// Plays the games left many ways and keeps each club's best and worst
/// seed.
pub(crate) fn read(w: &World, s: &NflSeason) -> Vec<Race> {
    use rayon::prelude::*;
    let n = s.wins.len();
    let left: Vec<(usize, usize)> = s
        .weeks
        .iter()
        .zip(&s.slots)
        .flat_map(|(g, x)| g.iter().zip(x).filter(|(_, x)| !x.played).map(|(&g, _)| g))
        .collect();
    let base = NflSeason {
        conf: s.conf.clone(),
        div: s.div.clone(),
        active: s.active.clone(),
        wins: s.wins.clone(),
        losses: s.losses.clone(),
        ties: s.ties.clone(),
        div_wins: s.div_wins.clone(),
        z: vec![0.0; n],
        results: s.results.clone(),
        ..Default::default()
    };
    // Home seeds are the division winners'; the seeds above the bracket's
    // last eight get the bye.
    let per_conf = (w.rules.nfl_playoff_teams / 2) as usize;
    let homes = |c: usize| {
        let mut d: Vec<usize> = (0..n).filter(|&t| s.active[t] && s.conf[t] == c).map(|t| s.div[t]).collect();
        d.sort_unstable();
        d.dedup();
        d.len()
    };
    let homes = [homes(0), homes(1)];
    let byes = 8usize.saturating_sub(per_conf);
    let key = w.options.seed as u64 ^ (s.year as u64) << 24 ^ (s.results.len() as u64) << 40 ^ 0x5EED;
    let seeds: Vec<Vec<Option<usize>>> = (0..DRAWS)
        .into_par_iter()
        .map(|k| {
            let mut sim = base.clone();
            for (g, &(h, a)) in left.iter().enumerate() {
                let home = key_uniform(key ^ k << 8, g as u64) < 0.5;
                let (win, lose) = if home { (h, a) } else { (a, h) };
                sim.wins[win] += 1;
                sim.losses[lose] += 1;
                if s.div[h] == s.div[a] {
                    sim.div_wins[win] += 1;
                }
                sim.results.push((h as u8, a as u8, if home { 1 } else { -1 }));
            }
            super::nfl_year::field(w, &sim).1
        })
        .collect();
    (0..n)
        .map(|t| {
            let got = || seeds.iter().map(|v| v.get(t).copied().flatten());
            let tier = |x: Option<usize>| match x {
                Some(k) if k <= byes => 0,
                Some(k) if k <= homes[s.conf[t].min(1)] => 1,
                Some(_) => 2,
                None => 3,
            };
            let first = tier(got().next().flatten());
            Race {
                best: got().flatten().min().map_or(OUT, |k| k as u8),
                worst: if got().any(|x| x.is_none()) { OUT } else { got().flatten().max().map_or(OUT, |k| k as u8) },
                chance: (got().flatten().count() as f64 / DRAWS as f64) as f32,
                place_open: got().any(|x| tier(x) != first),
            }
        })
        .collect()
}

/// A club's race as last read; none outside the last weeks.
pub fn race(w: &World, t: usize) -> Option<Race> {
    let s = w.nfl_season.as_ref().filter(|s| s.started && !s.booked)?;
    s.stretch.day?;
    s.stretch.race.get(t).copied()
}

/// One season's draws of a kind, in this world.
fn season_key(w: &World, kind: u64) -> u64 {
    (w.options.seed as u64) << 32 ^ (w.year as u64) << 16 ^ kind
}

/// How a head coach feels about resting his men with nothing to gain, for
/// his whole career (spreads of 1): the coach who sits his starters all
/// preseason sits them in January too, and a driven man hates to give a
/// game away.
fn habit(w: &World, coach: Option<usize>) -> f64 {
    let Some(c) = coach else { return 0.0 };
    let id = c as u64;
    // Low there means he doesn't play them (`pro::games::preseason_side`).
    let summer = if key_uniform(0x9E5E, id) < 0.5 { 0.5 } else { -0.5 };
    let nerve = w.coaches.get(c).map_or(0.0, |x| (10.0 - x.personality.ambition) / 5.0);
    0.8 * key_normal(0x9E57, id) + summer + 0.4 * nerve
}

/// The share a typical club holds back with its seed locked, and with only
/// the seed still open: up to 2017, and from 2021 (17 games, one bye).
const LOCKED: [f64; 2] = [0.38, 0.72];
const SEED_ONLY: [f64; 2] = [0.06, 0.18];
/// How far apart coaches are on it: a career habit's spread and a week's.
const SPREAD: [f64; 2] = [0.46, 0.12];

/// The share of its regulars a club holds back in its last game.
fn want(w: &World, t: usize, r: &Race, coach: Option<usize>) -> f64 {
    let year = w.year;
    let era = clamp((year - 2017) as f64 / 4.0, 0.0, 1.0);
    let [before, now] = if r.locked() { LOCKED } else { SEED_ONLY };
    let centre = before + (now - before) * era;
    let own = SPREAD[0] * habit(w, coach);
    let week = SPREAD[1] * key_normal(season_key(w, 0x9E58), t as u64);
    clamp(centre + own + week, 0.0, 1.0)
}

/// The share of the men held back who never play; the rest start and come
/// out after a series to a half (`part`).
const SITS: f64 = 0.6;

/// The most snaps of a man who starts and comes out.
fn part(w: &World, id: u32) -> u16 {
    (8.0 + 24.0 * key_uniform(season_key(w, 0x9E59), id as u64)).round() as u16
}

/// A club's healthy regulars: at each spot the men who have played the most
/// this season, as many as start there; on a club with no snaps yet, its
/// chart. And how many healthy men each group has behind them.
pub(crate) fn regulars(w: &World, t: usize) -> (Vec<usize>, Vec<(Position, usize)>) {
    let club = &w.clubs[t];
    let (mut men, mut behind) = (Vec::new(), Vec::new());
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        let mut v: Vec<(usize, u32)> = club
            .depth
            .get(pos.index())
            .map_or(&[][..], |d| d.as_slice())
            .iter()
            .filter(|&&i| can_dress(w, i))
            .map(|&i| {
                let c = w.people[i].pro.as_ref();
                let row = c.and_then(|c| c.seasons.last()).filter(|r| r.year == w.year && r.team == Some(t));
                (i, row.map_or(0, |r| r.snaps[0] + r.snaps[1]))
            })
            .collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        let k = depth_slots(pos).starters.min(v.len());
        behind.push((pos, v.len() - k));
        men.extend(v.into_iter().take(k).map(|x| x.0));
    }
    (men, behind)
}

/// The men a club would hold back at a share of its regulars, the first to
/// sit first: the quarterback and the back, the men playing hurt, the men
/// past their first years, the best ones. A group only rests as many as it
/// has men behind them, the line as one group.
fn held(w: &World, t: usize, share: f64) -> Vec<(u32, u16)> {
    let (men, behind) = regulars(w, t);
    let line = |p: Position| matches!(p, Position::OT | Position::IOL);
    let mut room: Vec<(Position, usize)> = behind;
    let line_room: usize = room.iter().filter(|x| line(x.0)).map(|x| x.1).sum();
    let weak = |i: usize| w.training.weak(w.people[i].player.id, w.today).is_some();
    let mut v: Vec<(usize, f64)> = men
        .iter()
        .map(|&i| {
            let p = &w.people[i].player;
            let spot = match p.position {
                Position::QB => 0.6,
                Position::RB => 0.7,
                Position::LB => 0.2,
                Position::OT | Position::IOL => -0.1,
                _ => 0.0,
            };
            let age = if p.age >= 26 { 0.5 } else { 0.0 };
            let best = clamp((p.overall() - 78.0) / 10.0, -0.5, 0.8);
            let own = 0.45 * key_normal(season_key(w, 0x9E5A), p.id as u64);
            (i, spot + age + best + own + if weak(i) { 0.9 } else { 0.0 })
        })
        .collect();
    v.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    let want = (share * men.len() as f64).round() as usize;
    let mut out: Vec<usize> = Vec::new();
    let mut line_left = line_room;
    for (i, _) in v {
        if out.len() >= want {
            break;
        }
        let pos = w.people[i].player.position;
        let left = if line(pos) {
            &mut line_left
        } else {
            match room.iter_mut().find(|x| x.0 == pos) {
                Some(x) => &mut x.1,
                None => continue,
            }
        };
        if *left == 0 {
            continue;
        }
        *left -= 1;
        out.push(i);
    }
    out.into_iter()
        .map(|i| {
            let id = w.people[i].player.id;
            let sits = SITS + if weak(i) { 0.2 } else { 0.0 };
            let u = key_uniform(season_key(w, 0x9E5C), id as u64);
            (id, if u < sits { 0 } else { part(w, id) })
        })
        .collect()
}

/// Your club, with the lineup your call: you are its head coach and no
/// other man runs it.
fn yours(w: &World, t: usize) -> bool {
    w.seat_club(t) && w.seat_acting().is_none() && w.seat_head()
}

/// The men a club holds back in the game of the day: the AI's as it
/// decided this morning, yours from the week's plan. Empty when nobody
/// rests.
pub(crate) fn men(w: &World, t: usize) -> Vec<(u32, u16)> {
    if yours(w, t) {
        let wk = &w.plans.week;
        return if wk.game.is_some_and(|d| d >= w.today) { wk.rest.clone() } else { Vec::new() };
    }
    w.nfl_season
        .as_ref()
        .and_then(|s| s.stretch.rest.get(t))
        .filter(|r| r.day == Some(w.today))
        .map_or(Vec::new(), |r| r.men.clone())
}

/// Whether club `t` held man `id` back in its game today, so a short day
/// says nothing about his place (`season_mood`).
pub(crate) fn held_back(w: &World, t: usize, id: u32) -> bool {
    w.nfl_season
        .as_ref()
        .and_then(|s| s.stretch.rest.get(t))
        .is_some_and(|r| r.day == Some(w.today) && r.men.iter().any(|m| m.0 == id))
}

/// What holding them back costs a club on day `d`, in points on the line.
pub(crate) fn cost(s: &NflSeason, t: usize, d: Date) -> f64 {
    COST * s.stretch.rest.get(t).filter(|r| r.day == Some(d)).map_or(0.0, |r| r.share as f64)
}
/// The whole first team held back: about 12.7 points on the closing line
/// (2015-2025).
const COST: f64 = 12.7;

/// That cost in the league table's strength: a spread of it is worth about
/// 4.4 points on the line (`nfl_year::win_prob`, `finance::lines::nfl`).
pub(crate) fn weaker(s: &NflSeason, t: usize, d: Date) -> f64 {
    cost(s, t, d) / 4.4
}

/// Books who a club holds back today, and moves the line of its game by
/// what that costs.
fn book(w: &mut World, t: usize, men: Vec<(u32, u16)>, d: Date) {
    let share = men.len() as f32 / regulars(w, t).0.len().max(1) as f32;
    let Some(s) = w.nfl_season.as_mut() else { return };
    if t >= s.stretch.rest.len() {
        return;
    }
    let before = cost(s, t, d);
    s.stretch.rest[t] = Rest { day: Some(d), men, share };
    let more = cost(s, t, d) - before;
    for (k, week) in s.weeks.iter().enumerate() {
        for (g, &(h, a)) in week.iter().enumerate() {
            let x = &mut s.slots[k][g];
            if x.at.date != d || x.played || (h != t && a != t) {
                continue;
            }
            // The spread is negative when the home side is favoured.
            if let Some(l) = x.line.as_mut() {
                let v = l[0] as f64 + if h == t { more } else { -more };
                l[0] = ((2.0 * v).round() / 2.0) as f32;
            }
        }
    }
}

/// You changed who sits this week: on game day the line hears it.
pub fn changed(w: &mut World) {
    let Some((Level::Nfl, t)) = w.seat_team() else { return };
    let d = w.today;
    let day = w.nfl_season.as_ref().is_some_and(|s| {
        s.weeks
            .iter()
            .zip(&s.slots)
            .any(|(g, x)| g.iter().zip(x).any(|(&(h, a), x)| x.at.date == d && !x.played && (h == t || a == t)))
    });
    if day && yours(w, t) {
        let men = men(w, t);
        book(w, t, men, d);
    }
}

/// The young quarterback with the job at a beaten club, while the season
/// lasts.
pub(crate) fn trial(w: &World, t: usize) -> Option<u32> {
    w.nfl_season.as_ref().filter(|s| !s.booked).and_then(|s| s.stretch.trial.get(t).copied().flatten())
}

/// The veteran who starts and the young man behind him worth a look: a
/// quarterback in his first three years with fewer than sixteen starts, the
/// highest pick first. Real clubs do it with a veteran in his fourth year
/// or later (7% of the weeks, 1% behind a young starter).
pub(crate) fn young_qb(w: &World, t: usize) -> Option<(usize, usize)> {
    let list: Vec<usize> = w.clubs.get(t)?.depth.get(Position::QB.index())?.to_vec();
    let mut ok: Vec<usize> = list.into_iter().filter(|&i| can_dress(w, i)).collect();
    // The engine starts the best man of the ones who dress, the one you put
    // first, or the one who took the job after a benching.
    let order = if yours(w, t) { w.seat_order() } else { Vec::new() };
    let mine = order
        .iter()
        .find(|x| x.0 == Position::QB)
        .and_then(|x| x.1.first().copied())
        .or_else(|| super::qb_job::holder(w, super::stories::TeamKey::Nfl(t as u16)));
    ok.sort_by(|&a, &b| {
        let p = |i: usize| &w.people[i].player;
        let first = |i: usize| Some(p(i).id) == mine;
        let rated = |i: usize| super::pro::rated_qb(w, t, i);
        first(b).cmp(&first(a)).then(rated(b).same_cmp(&rated(a)))
    });
    let (&first, rest) = ok.split_first()?;
    let years = |i: usize| w.people[i].pro.as_ref().map_or(0, |c| w.year - c.first_year);
    if years(first) < 3 {
        return None;
    }
    let starts = |i: usize| w.people[i].pro.as_ref().map_or(0, |c| c.seasons.iter().map(|s| s.starts).sum::<u32>());
    let round = |i: usize| w.people[i].pro.as_ref().and_then(|c| c.draft).map_or(8, |d| d.1);
    rest.iter()
        .copied()
        .filter(|&i| years(i) <= 2 && starts(i) < 16)
        .min_by(|&a, &b| {
            let r = |i: usize| w.people[i].player.overall();
            round(a).cmp(&round(b)).then(r(b).same_cmp(&r(a)))
        })
        .map(|y| (first, y))
}

/// Who starts next week at club `t` isn't a matter of today's starter: it
/// held a quarterback back today, or it is out of the race and its young
/// one has the job or his own chance at it (`trial_chance`).
pub(crate) fn decides_quarterback(w: &World, t: usize) -> bool {
    let held = w.clubs[t]
        .roster
        .iter()
        .any(|&i| w.people[i].player.position == Position::QB && held_back(w, t, w.people[i].player.id));
    let race = w.nfl_season.as_ref().and_then(|s| s.stretch.race.get(t));
    held || trial(w, t).is_some() || (race.is_some_and(|r| r.done()) && young_qb(w, t).is_some())
}

/// A week's chance the young quarterback gets the job, picked in the first
/// two rounds, the third to the fifth, and later or never.
const TRIAL: [f64; 3] = [0.44, 0.10, 0.06];

/// The chance a beaten club gives him the job this week, by where it
/// picked him; a coach fighting for his job plays the man who wins now, one
/// with a new roster to build looks.
fn trial_chance(w: &World, t: usize, young: usize) -> f64 {
    let base = match w.people[young].pro.as_ref().and_then(|c| c.draft).map_or(8, |d| d.1) {
        1 | 2 => TRIAL[0],
        3..=5 => TRIAL[1],
        _ => TRIAL[2],
    };
    let hot = w.nfl[t].head_coach.is_some_and(|c| super::staff::hot_seat::on(w, c));
    base * if hot { 0.6 } else { 1.1 }
}

/// Dawn on a game day, and each Wednesday, in the last weeks: the race is
/// read, and every AI club playing today decides who it holds back and
/// whether its young quarterback gets the job.
pub(crate) fn day(w: &mut World, d: Date) {
    let Some(s) = w.nfl_season.as_ref().filter(|s| s.started && !s.booked) else { return };
    let Some(k) = week_now(s) else { return };
    let n_weeks = s.weeks.len();
    if k + WEEKS < n_weeks {
        return;
    }
    let playing: Vec<(usize, usize)> = s
        .slots
        .iter()
        .enumerate()
        .flat_map(|(k, v)| v.iter().enumerate().map(move |(g, x)| (k, g, x)))
        .filter(|(_, _, x)| x.at.date == d && !x.played)
        .flat_map(|(k, g, _)| [(k, s.weeks[k][g].0), (k, s.weeks[k][g].1)])
        .collect();
    // Read each Wednesday, and on the last week's game days, when a
    // Saturday result settles a Sunday's stakes.
    let wed = d.weekday() == crate::calendar::Weekday::Wed;
    if playing.is_empty() && !wed {
        return;
    }
    let fresh = wed || k + 1 == n_weeks || s.stretch.race.is_empty();
    let race = if fresh { read(w, s) } else { s.stretch.race.clone() };
    let n = race.len();
    let s = w.nfl_season.as_mut().unwrap();
    s.stretch.race = race.clone();
    s.stretch.day = Some(d);
    s.stretch.rest.resize_with(n, Rest::default);
    s.stretch.trial.resize(n, None);
    for (k, t) in playing {
        if t >= w.clubs.len() {
            continue;
        }
        // Yours: what your plan holds back, for the line and the books.
        if yours(w, t) {
            let men = men(w, t);
            book(w, t, men, d);
            continue;
        }
        let r = race[t];
        if k + 1 == n_weeks && r.settled() {
            let share = want(w, t, &r, w.nfl_head(t));
            let men = held(w, t, share);
            if !men.is_empty() {
                told_rest(w, t, &r, &men, d);
            }
            book(w, t, men, d);
        }
        if r.done()
            && trial(w, t).is_none()
            && let Some((vet, young)) = young_qb(w, t)
            && key_uniform(season_key(w, 0x9E5B) ^ (k as u64) << 8, t as u64) < trial_chance(w, t, young)
        {
            start_young(w, t, vet, young, d);
        }
    }
    if wed {
        super::folk::staffing::late_season(w, d);
    }
}

/// The job is the young man's for the rest of the season.
fn start_young(w: &mut World, t: usize, vet: usize, young: usize, d: Date) {
    let id = w.people[young].player.id;
    w.nfl_season.as_mut().unwrap().stretch.trial[t] = Some(id);
    super::qb_job::clear(w, super::stories::TeamKey::Nfl(t as u16));
    super::pro::order_depth(w, t);
    super::pro::mirror(w);
    let text = format!(
        "Out of the race, the {} turn to {} at quarterback. {} sits.",
        w.nfl[t].name, w.people[young].name, w.people[vet].name
    );
    let club = w.nfl[t].name;
    w.calendar.post(Event::new(d, Level::Nfl, Kind::News, Loudness::Medium, text).team(t).club_link(t, club));
}

/// The morning's word on a club that rests its men.
fn told_rest(w: &mut World, t: usize, r: &Race, men: &[(u32, u16)], d: Date) {
    let qb = men.iter().find_map(|x| {
        let i = super::folk::person(w, x.0)?;
        (w.people[i].player.position == Position::QB).then_some((i, x.1))
    });
    let others = men.len() - usize::from(qb.is_some());
    // A man or two held out is a line on the inactives, not news.
    if men.len() < 5 {
        return;
    }
    let club = w.nfl[t].name;
    let why = if r.locked() {
        format!("With the {} seed locked", r.best)
    } else {
        "With their place in the playoffs settled".to_string()
    };
    let text = match qb {
        Some((i, 0)) => format!("{why}, the {club} rest {} and hold back {others} more regulars.", w.people[i].name),
        Some((i, _)) => {
            format!("{why}, the {club} give {} a series or two and hold back {others} more regulars.", w.people[i].name)
        }
        None => format!("{why}, the {club} hold back {others} of their regulars."),
    };
    w.calendar.post(Event::new(d, Level::Nfl, Kind::News, Loudness::Medium, text).team(t).club_link(t, club));
}

/// What your staff says about your next game, when nothing worth a starter
/// rides on it.
#[derive(Clone, Debug)]
pub struct Advice {
    pub race: Race,
    /// The coordinator who gives it.
    pub by: Option<usize>,
    /// Your staff would rest them (else it would play the game out).
    pub rest: bool,
    /// The men it would hold back if you rest them: id and snaps (0 sits).
    pub men: Vec<(u32, u16)>,
}

/// Your staff's advice for your club's last game of the season; none while
/// the game still matters.
pub fn advice(w: &World) -> Option<Advice> {
    let Some((Level::Nfl, t)) = w.seat_team() else { return None };
    let r = race(w, t).filter(|r| r.settled())?;
    let s = w.nfl_season.as_ref()?;
    let last = s.weeks.len().checked_sub(1)?;
    let mine = |k: usize| s.weeks[k].iter().position(|&(h, a)| h == t || a == t).map(|g| &s.slots[k][g]);
    if (0..last).any(|k| mine(k).is_some_and(|x| !x.played)) || mine(last).is_none_or(|x| x.played) {
        return None;
    }
    let by = w.nfl[t].oc.or(w.nfl[t].dc);
    let share = want(w, t, &r, by);
    Some(Advice { race: r, by, rest: share >= 0.4, men: held(w, t, share.max(0.8)) })
}
