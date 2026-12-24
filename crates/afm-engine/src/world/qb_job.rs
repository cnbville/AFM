//! Who has the quarterback's job after a benching. A staff ordered its
//! quarterbacks each week by their ratings and their practice alone, so the
//! man it pulled for his play (`game::pull`) came back first the next week,
//! every time. Now the staff decides after the game, and what it decides
//! stands from game to game (`World::qb_jobs`): the man who came in keeps
//! the job until he is pulled himself, is hurt, or the season ends.
//!
//! Sized on the real changes (`data/real-world/pulls.json`, `next_start`;
//! nflverse 2009-2025, cfbfastR 2022-2024), a healthy quarterback pulled in
//! a live game:
//! - in the NFL the new man starts the next game in 74% of them (55 of 74,
//!   a third man's starts left out), in FBS in 63% or more
//!   (only old men who threw again that season can be counted there);
//! - the longer the old man has had the job this season the likelier he
//!   gets it back (NFL: the new man 88% behind one with up to two starts,
//!   59% behind one with seven or more; FBS 68% and 45%), and a good day by
//!   the new man or a win helps him keep it;
//! - once he has it he keeps it: healthy and not pulled, an NFL quarterback
//!   who got the job this way started again in 140 of 148 weeks and the old
//!   man in two.
//!
//! The sizes are proposed, not confirmed. Every draw is keyed, so a world
//! where nobody is pulled plays as it did.

use super::World;
use super::season::{key_normal, key_uniform};
use super::stories::{self, TeamKey};
use super::storylines::detect;
use crate::calendar::{Date, Level, Loudness};
use crate::game::pull::{Span, Today, Why, read};
use crate::game::{GameStats, GameTeam};
use crate::positions::Position;

/// A quarterback who has his team's job because he took it from another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Job {
    pub team: TeamKey,
    pub man: u32,
    /// The man he took it from.
    pub over: u32,
    pub since: Date,
}

/// One team's quarterbacks in one game, as its staff looks back at them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Day {
    /// Everyone who dropped back.
    pub played: Vec<u32>,
    pub change: Option<Change>,
    pub won: bool,
}

/// The starter pulled for his play, and the man who finished in his place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    pub out: u32,
    pub inn: u32,
    /// What the new man did.
    pub today: Today,
}

/// Reads a finished game. `qb`: whether a player is a quarterback.
pub fn day(s: &GameStats, side: usize, qb: &dyn Fn(u32) -> bool) -> Day {
    let mut men: Vec<(u32, Today)> = Vec::new();
    for r in s.plays.iter().filter(|r| r.offense == side) {
        let Some(id) = r.passer else { continue };
        read(r, &mut |who, add| {
            if who != id {
                return;
            }
            let k = men.iter().position(|x| x.0 == id).unwrap_or_else(|| {
                men.push((id, Today::default()));
                men.len() - 1
            });
            add(&mut men[k].1);
        });
    }
    men.retain(|x| x.1.dropbacks > 0);
    // The changes that stood to the end; two in one game run from the
    // starter to the last man in.
    let stood = |n: &&crate::game::pull::Note| {
        n.team as usize == side && n.why == Why::Struggling && n.span == Span::Game && n.back.is_none() && qb(n.out)
    };
    let first = s.subs.iter().find(stood);
    let last = s.subs.iter().rfind(stood);
    let change = first.zip(last.and_then(|n| n.inn)).filter(|(f, inn)| f.out != *inn).map(|(f, inn)| Change {
        out: f.out,
        inn,
        today: men.iter().find(|x| x.0 == inn).map_or_else(Today::default, |x| x.1),
    });
    Day { played: men.into_iter().map(|x| x.0).collect(), change, won: s.score[side] > s.score[1 - side] }
}

/// What the staff weighs between the two.
#[derive(Clone, Copy, Debug, Default)]
pub struct Case {
    /// The old man's starts this season, this game's with them, and the new
    /// man's before it.
    pub starts: [f64; 2],
    /// The new man's dropbacks in relief and their expected points.
    pub dropbacks: u16,
    pub epa: f64,
    pub won: bool,
    /// How much better the old man is, in rating points, as this coach
    /// reads it.
    pub gap: f64,
}

/// The chance the new man has the job next week. A logistic fit to the real
/// decisions (NFL 74, FBS 264 with a poor day by the old man): the old
/// man's starts -0.98 (NFL) and -0.44 (FBS) on their log, the new man's
/// expected points 0.01 and 0.13 weighed against 20 dropbacks, 0.2 for one
/// who has started this season, 0.6 for a win (NFL). The gap in rating has
/// no real count. One size for every level: `pull_check` on a world's clubs
/// has the new man at 86%, 72% and 59% behind a man with up to two, three
/// to six and seven or more starts (NFL 88%, 71% and 59%).
pub fn chance(c: &Case) -> f64 {
    let relief = c.epa * 20.0 / (c.dropbacks as f64 + 20.0);
    let x = BASE - 0.7 * c.starts[0].max(1.0).ln()
        + 0.08 * relief
        + if c.starts[1] >= 1.0 { 0.2 } else { 0.0 }
        + if c.won { 0.5 } else { 0.0 }
        - 0.06 * c.gap;
    1.0 / (1.0 + (-x).exp())
}
const BASE: f64 = 2.3;

/// The man with the job after a benching, while the season lasts.
pub fn holder(w: &World, t: TeamKey) -> Option<u32> {
    let k = w.qb_jobs.binary_search_by_key(&t, |j| j.team).ok()?;
    let j = &w.qb_jobs[k];
    (w.season_of(j.since) == w.season_of(w.today)).then_some(j.man)
}

/// Your own order at quarterback decides at your team, unless an interim
/// has its games.
fn your_order(w: &World, t: TeamKey) -> Option<u32> {
    if stories::seat_team(w) != Some(t) || w.seat_interim().is_some() {
        return None;
    }
    w.seat_order().iter().find(|x| x.0 == Position::QB).and_then(|x| x.1.first().copied())
}

/// Puts the man with the job first on a team about to play or practise.
pub(crate) fn apply(w: &World, t: TeamKey, team: &mut GameTeam) {
    if your_order(w, t).is_some() {
        return;
    }
    team.order.retain(|x| x.0 != Position::QB);
    if let Some(id) = holder(w, t).filter(|&id| team.players.iter().any(|p| p.id == id)) {
        team.order.push((Position::QB, vec![id]));
    }
}

/// The job goes back to whoever the staff rates first.
pub(crate) fn clear(w: &mut World, t: TeamKey) {
    w.qb_jobs.retain(|j| j.team != t);
}

fn give(w: &mut World, t: TeamKey, man: u32, over: u32) {
    let since = w.today;
    let season = w.season_of(since);
    let mut jobs = std::mem::take(&mut w.qb_jobs);
    jobs.retain(|j| j.team != t && w.season_of(j.since) == season);
    let k = jobs.partition_point(|j| j.team < t);
    jobs.insert(k, Job { team: t, man, over, since });
    w.qb_jobs = jobs;
}

/// A quarterback's starts for this team this season, today's with them.
fn starts(w: &World, t: TeamKey, i: usize) -> f64 {
    let p = &w.people[i];
    match t {
        TeamKey::College(_) => w.college.as_ref().and_then(|c| c.starts.get(&p.player.id)).copied().unwrap_or(0) as f64,
        TeamKey::Nfl(n) => p.pro.as_ref().map_or(0.0, |c| {
            let here = c.seasons.iter().filter(|s| s.year == w.year && s.team == Some(n as usize));
            here.map(|s| s.starts_all() as f64).sum()
        }),
        TeamKey::Other(f) => p
            .pro
            .as_ref()
            .map_or(0.0, |c| c.other.iter().filter(|s| s.year == w.year && s.team == f).map(|s| s.starts as f64).sum()),
        // High schools keep no count of starts: his share of the passes.
        TeamKey::Hs(h) => super::hs_year::passing_share(w, h as usize, i),
    }
}

/// After a game, once its lines and injuries are booked: the staff that
/// pulled its quarterback decides who has the job, and a man who had it and
/// missed the game hurt has lost it.
pub(crate) fn after_game(w: &mut World, t: TeamKey, d: &Day) {
    let Some(c) = d.change else {
        let hurt = holder(w, t).filter(|id| !d.played.contains(id)).and_then(|id| super::folk::person(w, id));
        if hurt.is_some_and(|i| {
            let p = &w.people[i];
            w.training.hurt_out(p.player.id, w.today) || p.pro.as_ref().is_some_and(|c| c.out_weeks > 0)
        }) {
            clear(w, t);
            reorder(w, t);
        }
        return;
    };
    let (Some(old), Some(new)) = (super::folk::person(w, c.out), super::folk::person(w, c.inn)) else { return };
    let key = (w.options.seed as u64) << 32 ^ (w.today.0 as u64) ^ super::storylines::tcode(t) << 20;
    let gm = detect::head(w, t).map_or(9.0, |c| w.coaches[c].ability().game_management);
    let gap = w.people[old].player.overall() - w.people[new].player.overall();
    let case = Case {
        starts: [starts(w, t, old), starts(w, t, new)],
        dropbacks: c.today.dropbacks,
        epa: c.today.epa as f64,
        won: d.won,
        // The same misread of the gap as during the game (`pull::qb_score`).
        gap: gap + 3.0 * (1.4 - gm / 20.0) * key_normal(key ^ 0x9B0B_6A90, 0),
    };
    let stays = key_uniform(key ^ 0x9B0B_57A7, c.inn as u64) < chance(&case);
    let yours = your_order(w, t);
    if yours.is_none() {
        // The man who was pulled may have had the job himself: he keeps it
        // when the staff goes back to him.
        if stays {
            give(w, t, c.inn, c.out);
        }
        reorder(w, t);
    }
    told(w, t, old, new, stays, yours);
}

/// The NFL's own depth chart follows.
fn reorder(w: &mut World, t: TeamKey) {
    if let TeamKey::Nfl(n) = t {
        super::pro::order_depth(w, n as usize);
        super::pro::mirror(w);
    }
}

/// The news of it, and at your team what your staff thinks.
fn told(w: &mut World, t: TeamKey, old: usize, new: usize, stays: bool, yours: Option<u32>) {
    let mine = stories::seat_team(w) == Some(t);
    if !w.recording || !detect::on(w, t) || (!stays && !mine) {
        return;
    }
    let (o, n, team) = (w.people[old].name.clone(), w.people[new].name.clone(), detect::tname(w, t));
    let first = yours.and_then(|id| super::folk::person(w, id));
    let text = match (first, stays) {
        // Your own order holds: the staff only says what it would do.
        (Some(i), true) if i != new => format!(
            "Your staff would stay with {n} at quarterback after he came in for {o}. Your depth chart has {} first.",
            w.people[i].name
        ),
        (Some(i), false) if i != old => format!(
            "Your staff would go back to {o} at quarterback after {n} came in for him. Your depth chart has {} first.",
            w.people[i].name
        ),
        (Some(_), _) => return,
        (None, true) => {
            let yours =
                if mine { " Your staff has him first on the depth chart; you can change it there." } else { "" };
            format!("{n} came in for {o} and keeps the quarterback job for {team}.{yours}")
        }
        (None, false) => format!("Your staff goes back to {o} at quarterback after {n} came in for him."),
    };
    let loud = if mine { Loudness::Medium } else { Loudness::Small };
    let level = match t.level() {
        Level::Other => Level::Nfl,
        l => l,
    };
    let name = w.people[new].name.clone();
    let e = stories::news(w, level, loud, Some(t), text).person(w.people[new].player.id, &name);
    w.calendar.post(e);
}
