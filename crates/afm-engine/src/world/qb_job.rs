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
//! A staff also changes quarterbacks between games. Until 2026-12-24 a man
//! was only ever judged during a game, so nothing he did over a month
//! reached the weekly order and a starter nobody pulled kept the job. Now
//! every staff keeps what its passers have done lately (`Forms`) and looks
//! at its starter after each game he finished healthy (`between`,
//! `weekly_chance`), on the real changes (`pulls.json`, `between_games`).
//!
//! The sizes are proposed, not confirmed. Every draw is keyed.

use crate::same::Same;
use std::collections::BTreeMap;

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
    /// The better man who was out when it was given: the job is his again
    /// the day he can play.
    #[serde(default)]
    pub until: Option<u32>,
}

/// What a passer has done lately for his team, each game counting `FADE`
/// of the one after it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Form {
    pub team: TeamKey,
    pub dropbacks: f32,
    pub epa: f32,
    /// His team's games since he first dropped back in one.
    pub games: u8,
}

/// Every team's passers this season, by player id, and what a dropback has
/// been worth at each level (`grade`): their dropbacks and expected points.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Forms {
    season: i32,
    men: BTreeMap<u32, Form>,
    usual: BTreeMap<u16, (f64, f64)>,
}

/// A game counts this much of the next one: the last four or five are most
/// of what a staff goes by (the real changes fit 0.70 and 0.85 alike).
const FADE: f32 = 0.85;
/// A man's recent games weigh against this many dropbacks of a usual
/// passer: a game and a half.
const FORM_SURE: f64 = 60.0;
/// A level's usual passer starts the season from the last one, weighed as
/// this many dropbacks at most.
const USUAL_KEPT: f64 = 4000.0;

impl Form {
    /// Another game: `today` where he dropped back in it.
    pub fn add(&mut self, today: Option<&Today>) {
        self.dropbacks = self.dropbacks * FADE + today.map_or(0.0, |t| t.dropbacks as f32);
        self.epa = self.epa * FADE + today.map_or(0.0, |t| t.epa);
        self.games = self.games.saturating_add(1);
    }

    /// Expected points a dropback over a usual passer's, as far as he has
    /// shown it.
    pub fn over(&self, usual: f64) -> f64 {
        let n = self.dropbacks as f64;
        (self.epa as f64 - usual * n) / (n + FORM_SURE)
    }
}

impl Forms {
    pub fn of(&self, t: TeamKey, id: u32) -> Option<&Form> {
        self.men.get(&id).filter(|f| f.team == t)
    }

    /// How a passer has played lately, in expected points a dropback over
    /// his level's usual one.
    pub fn play(&self, t: TeamKey, id: u32, level: u16) -> f64 {
        self.of(t, id).map_or(0.0, |f| f.over(self.usual(level)))
    }

    /// What a dropback is worth at a level this season.
    fn usual(&self, grade: u16) -> f64 {
        self.usual.get(&grade).filter(|u| u.0 > 0.0).map_or(USUAL_EPA, |u| u.1 / u.0)
    }

    fn game(&mut self, t: TeamKey, grade: u16, season: i32, d: &Day) {
        if self.season != season {
            self.season = season;
            self.men.clear();
            for u in self.usual.values_mut() {
                let k = (USUAL_KEPT / u.0.max(1.0)).min(1.0);
                *u = (u.0 * k, u.1 * k);
            }
        }
        // A level's first games are read against the prior too.
        let all = self.usual.entry(grade).or_insert((USUAL_KEPT / 4.0, USUAL_KEPT / 4.0 * USUAL_EPA));
        for (_, x) in &d.played {
            all.0 += x.dropbacks as f64;
            all.1 += x.epa as f64;
        }
        for &(id, _) in &d.room {
            let today = d.played.iter().find(|x| x.0 == id).map(|x| &x.1);
            if today.is_none() && self.of(t, id).is_none() {
                continue;
            }
            let f = self.men.entry(id).or_insert(Form { team: t, dropbacks: 0.0, epa: 0.0, games: 0 });
            if f.team != t {
                *f = Form { team: t, dropbacks: 0.0, epa: 0.0, games: 0 };
            }
            f.add(today);
        }
    }
}

/// A level for `Forms`: each college division and each other league its own.
pub(super) fn grade(w: &World, t: TeamKey) -> u16 {
    match t {
        TeamKey::Hs(_) => 0,
        TeamKey::Nfl(_) => 1,
        TeamKey::College(p) => 10 + w.programs.get(p as usize).map_or(0, |x| x.division as u16),
        TeamKey::Other(f) => 100 + super::pro::other::league_of(f as usize) as u16,
    }
}

/// One team's quarterbacks in one game, as its staff looks back at them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Day {
    /// Everyone who dropped back and his day, the first man first.
    pub played: Vec<(u32, Today)>,
    /// The quarterbacks who dressed and how the staff rates them this week.
    pub room: Vec<(u32, f64)>,
    pub change: Option<Change>,
    pub won: bool,
    /// Everyone who dressed, for the men who filled in (`fill_in`).
    pub look: super::fill_in::Look,
}

/// The starter pulled for his play, and the man who finished in his place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    pub out: u32,
    pub inn: u32,
    /// What the new man did.
    pub today: Today,
}

impl Day {
    /// The quarterback who started it.
    fn starter(&self) -> Option<u32> {
        self.played.iter().map(|x| x.0).find(|&id| self.dressed(id))
    }

    pub(super) fn dressed(&self, id: u32) -> bool {
        self.room.iter().any(|x| x.0 == id)
    }
}

/// Reads a finished game for a team whose quarterbacks were `room`
/// (`GameTeam::quarterbacks`).
pub fn day(s: &GameStats, side: usize, room: &[(u32, f64)]) -> Day {
    let qb = |id: u32| room.iter().any(|x| x.0 == id);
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
    Day { played: men, room: room.to_vec(), change, won: s.score[side] > s.score[1 - side], look: Default::default() }
}

/// [`day`] with everyone who dressed.
pub(crate) fn team_day(s: &GameStats, side: usize, team: &GameTeam, level: crate::player::Level) -> Day {
    let chart = crate::game::roster::depth_chart(team, crate::game::flow::two_way_margin(level));
    Day { look: super::fill_in::look(s, side, team, &chart), ..day(s, side, &team.quarterbacks()) }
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
    let x = BASE - 0.7 * c.starts[0].max(1.0).same_ln()
        + 0.08 * relief
        + if c.starts[1] >= 1.0 { 0.2 } else { 0.0 }
        + if c.won { 0.5 } else { 0.0 }
        - 0.08 * c.gap;
    1.0 / (1.0 + (-x).same_exp())
}
const BASE: f64 = 2.3;

/// A healthy starter the week after a game, against one man behind him.
#[derive(Clone, Copy, Debug, Default)]
pub struct Week {
    pub nfl: bool,
    /// His recent games, in expected points a dropback over a usual passer
    /// (`Form::over`).
    pub form: f64,
    pub lost: bool,
    /// His team's games this season and his own starts in them.
    pub games: f64,
    pub starts: f64,
    /// How much better the starter is, in rating points, as this coach
    /// reads it.
    pub gap: f64,
    /// The starter is a first-round pick in his first three seasons.
    pub first_rounder: bool,
    /// The man behind him is a high pick who hasn't had his chance.
    pub young: bool,
}

/// The chance the staff turns to him this week. A logistic fit to the real
/// weeks (NFL 2009-2025: 4,269 a healthy starter finished, 63 changes, men
/// coming back from injury left out): his recent form -17 a point of
/// expected points a dropback, a loss 1.7, 0.12 for each game of the season
/// gone, -1.4 for a first-round pick in his first three seasons, 1.6 for a
/// high pick waiting behind him. The form is -12 here: the engine's passers
/// swing 1.45 times as far from game to game as real ones, so the same
/// standing among starters reads the same. A man filling in goes a little
/// sooner (0.4), which is the gap to the next man here: 0.08 a rating
/// point. A college staff changes about twice as often on the same shape,
/// less the longer he has had the job.
pub fn weekly_chance(c: &Week) -> f64 {
    let x = if c.nfl { WEEK_BASE[0] } else { WEEK_BASE[1] - 0.4 * c.starts.max(1.0).same_ln() } - 12.0 * c.form
        + if c.lost { 1.7 } else { 0.0 }
        + 0.12 * c.games
        - 0.08 * c.gap
        - if c.first_rounder { 1.4 } else { 0.0 }
        + if c.young { 1.6 } else { 0.0 };
    1.0 / (1.0 + (-x).same_exp())
}
/// The NFL's, and every level's below it.
const WEEK_BASE: [f64; 2] = [-8.2, -6.2];
/// Expected points a usual passer's dropback is worth in the first games a
/// world plays, before the season says.
const USUAL_EPA: f64 = 0.05;

/// The gap between two men as this head coach reads it: a sharper one is
/// closer to the truth (`pull::qb_score`).
pub fn seen_gap(gap: f64, game_management: f64, key: u64, who: u64) -> f64 {
    gap + 3.0 * (1.4 - game_management / 20.0) * key_normal(key ^ 0x9B0B_6A90, who)
}

/// A keyed draw: whether something with this chance happens.
pub fn falls(key: u64, who: u64, chance: f64) -> bool {
    key_uniform(key, who) < chance
}

/// The man with the job after a change, while the season lasts, or the one
/// who keeps it from the starter he filled in for (`fill_in`).
pub fn holder(w: &World, t: TeamKey) -> Option<u32> {
    let kept = || super::fill_in::quarterback(w, t);
    let Some(j) = w.qb_jobs.binary_search_by_key(&t, |j| j.team).ok().map(|k| &w.qb_jobs[k]) else {
        return kept().map(|x| x.1);
    };
    let back = || j.until.and_then(|id| super::folk::person(w, id)).is_some_and(|i| up(w, t, i));
    if w.season_of(j.since) == w.season_of(w.today) && !back() {
        return Some(j.man);
    }
    kept().map(|x| x.1)
}

/// Healthy, on the roster and free to play for this team today.
pub(super) fn up(w: &World, t: TeamKey, i: usize) -> bool {
    let id = w.people[i].player.id;
    match t {
        TeamKey::College(p) => {
            w.people[i].college == Some(p as usize)
                && w.college.as_ref().is_none_or(|cs| !super::availability::college_game_bar(w, cs, id, w.today))
        }
        TeamKey::Nfl(n) => w.clubs[n as usize].roster.contains(&i) && super::pro::games::can_dress(w, i),
        TeamKey::Hs(_) | TeamKey::Other(_) => {
            !w.training.hurt_out(id, w.today)
                && !super::folk::rules::sitting(w, id, w.today)
                && w.people[i].pro.as_ref().is_none_or(|c| c.out_weeks == 0)
        }
    }
}

/// Your own order at quarterback decides at your team, unless an interim
/// has its games.
fn your_order(w: &World, t: TeamKey) -> Option<u32> {
    if stories::seat_team(w) != Some(t) || w.seat_interim().is_some() {
        return None;
    }
    w.seat_order().iter().find(|x| x.0 == Position::QB).and_then(|x| x.1.first().copied())
}

/// Puts the quarterback with the job first on a team about to play or
/// practise, and at every other position the man who kept his (`fill_in`).
pub(crate) fn apply(w: &World, t: TeamKey, team: &mut GameTeam) {
    super::fill_in::apply(w, t, team);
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

/// The quarterback who would start if he could play: out of today's game,
/// better than the man who has the job now or the starter before him, and
/// not benched himself.
fn waiting(w: &World, t: TeamKey, over: u32, d: &Day) -> Option<u32> {
    let last = w.qb_jobs.iter().find(|j| j.team == t && w.season_of(j.since) == w.season_of(w.today));
    if let Some(id) = last.and_then(|j| j.until) {
        return Some(id);
    }
    let o = super::folk::person(w, over)?;
    let rate = |i: usize| match t {
        TeamKey::Nfl(n) => super::pro::rated_qb(w, n as usize, i),
        _ => w.people[i].player.overall(),
    };
    let (rated, had) = (rate(o), starts(w, t, o));
    super::counts::roster(w, super::storylines::folk_team(t))
        .into_iter()
        .filter(|&i| w.people[i].player.position == Position::QB)
        .filter(|&i| !d.dressed(w.people[i].player.id) && !up(w, t, i))
        .filter(|&i| last.is_none_or(|j| j.over != w.people[i].player.id))
        .filter(|&i| rate(i) > rated || starts(w, t, i) > had)
        .max_by(|&a, &b| rate(a).same_cmp(&rate(b)).then(b.cmp(&a)))
        .map(|i| w.people[i].player.id)
}

fn give(w: &mut World, t: TeamKey, man: u32, over: u32, d: &Day) {
    let since = w.today;
    let until = waiting(w, t, over, d).filter(|&id| id != man && id != over);
    let season = w.season_of(since);
    let mut jobs = std::mem::take(&mut w.qb_jobs);
    jobs.retain(|j| j.team != t && w.season_of(j.since) == season);
    let k = jobs.partition_point(|j| j.team < t);
    jobs.insert(k, Job { team: t, man, over, since, until });
    w.qb_jobs = jobs;
}

/// The man who filled in keeps the job over the starter who is back.
pub(super) fn keep(w: &mut World, t: TeamKey, man: u32, over: u32) {
    if your_order(w, t).is_none() {
        give(w, t, man, over, &Day::default());
    }
}

/// How a staff rates a man at his own position this week, as its team is
/// read in a game (`GameTeam::quarterbacks`).
pub(super) fn rated(w: &World, t: TeamKey, i: usize) -> f64 {
    let p = &w.people[i].player;
    let ovr = match t {
        TeamKey::Nfl(n) => super::pro::rated_qb(w, n as usize, i),
        _ => p.overall(),
    };
    ovr + crate::training::impression(&p.train)
}

/// A man's starts for this team this season, today's with them.
pub(super) fn starts(w: &World, t: TeamKey, i: usize) -> f64 {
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
    let (level, season) = (grade(w, t), w.season_of(w.today));
    w.qb_forms.game(t, level, season, d);
    super::battered::after_game(w, t, d);
    super::fill_in::after_game(w, t, level, &d.look);
    let Some(c) = d.change else {
        let hurt =
            holder(w, t).filter(|&id| !d.played.iter().any(|x| x.0 == id)).and_then(|id| super::folk::person(w, id));
        if hurt.is_some_and(|i| {
            let p = &w.people[i];
            w.training.hurt_out(p.player.id, w.today) || p.pro.as_ref().is_some_and(|c| c.out_weeks > 0)
        }) {
            clear(w, t);
            reorder(w, t);
        } else {
            between(w, t, d);
        }
        return;
    };
    let (Some(old), Some(new)) = (super::folk::person(w, c.out), super::folk::person(w, c.inn)) else { return };
    let key = (w.options.seed as u64) << 32 ^ (w.today.0 as u64) ^ super::storylines::tcode(t) << 20;
    let gm = detect::head(w, t).map_or(9.0, |c| w.coaches[c].measured().game_management);
    let rated = |i: usize| match t {
        TeamKey::Nfl(n) => super::pro::rated_qb(w, n as usize, i),
        _ => w.people[i].player.overall(),
    };
    let gap = rated(old) - rated(new);
    let case = Case {
        starts: [starts(w, t, old), starts(w, t, new)],
        dropbacks: c.today.dropbacks,
        epa: c.today.epa as f64,
        won: d.won,
        // The same misread of the gap as during the game (`pull::qb_score`).
        gap: seen_gap(gap, gm, key, 0),
    };
    let stays = falls(key ^ 0x9B0B_57A7, c.inn as u64, chance(&case));
    let yours = your_order(w, t);
    if yours.is_none() {
        // The man who was pulled may have had the job himself: he keeps it
        // when the staff goes back to him.
        if stays {
            give(w, t, c.inn, c.out, d);
        }
        reorder(w, t);
    }
    told(w, t, old, new, stays, yours);
}

/// The week after: the staff looks at the man who started, what he has done
/// lately and who is behind him, and may turn to another.
fn between(w: &mut World, t: TeamKey, d: &Day) {
    let Some(id) = d.starter() else { return };
    let Some(old) = super::folk::person(w, id).filter(|&i| up(w, t, i)) else { return };
    let yours = your_order(w, t);
    // Somebody else is first on your own order, or you gave him your word.
    if yours.is_some_and(|x| x != id) || (stories::seat_team(w) == Some(t) && super::folk::promise::starts(w, id)) {
        return;
    }
    // A starter it held out today plays next week, and a beaten club's
    // young man has his own count (`world::rest`).
    if let TeamKey::Nfl(n) = t
        && super::rest::decides_quarterback(w, n as usize)
    {
        return;
    }
    let Some(lately) = w.qb_forms.of(t, id).copied() else { return };
    let form = lately.over(w.qb_forms.usual(grade(w, t)));
    let key = (w.options.seed as u64) << 32 ^ (w.today.0 as u64) ^ super::storylines::tcode(t) << 20;
    let gm = detect::head(w, t).map_or(9.0, |c| w.coaches[c].measured().game_management);
    let rated = |id: u32| d.room.iter().find(|x| x.0 == id).map_or(0.0, |x| x.1);
    // The owner's favorite is safer than his rating (`pro::order_depth`).
    let pet = matches!(t, TeamKey::Nfl(n) if w.clubs[n as usize].office.owner.pet == Some(old));
    let of_team = |f: &(u32, f64)| w.qb_forms.of(t, f.0).map_or(0, |f| f.games);
    let week = Week {
        nfl: matches!(t, TeamKey::Nfl(_)),
        form,
        lost: !d.won,
        games: d.room.iter().map(of_team).max().unwrap_or(0) as f64,
        // A high school's games since he first dropped back (`starts` has
        // only his share there).
        starts: if matches!(t, TeamKey::Hs(_)) { lately.games as f64 } else { starts(w, t, old) },
        gap: if pet { 4.0 } else { 0.0 },
        first_rounder: high_pick(w, old, 1),
        young: false,
    };
    let best = d
        .room
        .iter()
        .filter(|x| x.0 != id)
        .filter_map(|x| super::folk::person(w, x.0).map(|i| (i, x.0)))
        .filter(|&(i, _)| up(w, t, i))
        .map(|(i, man)| {
            let gap = rated(id) - rated(man);
            let c = Week {
                gap: week.gap + seen_gap(gap, gm, key, man as u64),
                young: high_pick(w, i, 2) && starts(w, t, i) < 4.0,
                ..week
            };
            (weekly_chance(&c), i, man, c.young)
        })
        .max_by(|a, b| a.0.same_cmp(&b.0).then(b.2.cmp(&a.2)));
    let Some((chance, new, man, young)) = best else { return };
    if !falls(key ^ 0x9B0B_7EE4, id as u64, chance) || !plays_again(w, t) {
        return;
    }
    if yours.is_none() {
        give(w, t, man, id, d);
        reorder(w, t);
    }
    let why = match (form < -0.06, young) {
        (true, _) => "after a run of poor games",
        (false, true) => "to see what the young man can do",
        (false, false) if !d.won => "after the loss",
        _ => "to try something new",
    };
    told_between(w, t, old, new, why, yours.is_some());
}

/// Drafted by this round and in his first three NFL seasons.
fn high_pick(w: &World, i: usize, round: u32) -> bool {
    let c = w.people[i].pro.as_ref();
    c.is_some_and(|c| w.year - c.first_year <= 2 && c.draft.is_some_and(|x| x.1 <= round))
}

/// Another game is on this team's schedule.
fn plays_again(w: &World, t: TeamKey) -> bool {
    let today = w.today;
    super::folk::facts::team_games(w, super::storylines::folk_team(t)).iter().any(|g| g.0 > today)
}

/// The news of a change between games.
fn told_between(w: &mut World, t: TeamKey, old: usize, new: usize, why: &str, yours: bool) {
    if !w.recording || !detect::on(w, t) {
        return;
    }
    let mine = stories::seat_team(w) == Some(t);
    let (o, n, team) = (w.people[old].name.clone(), w.people[new].name.clone(), detect::tname(w, t));
    let text = if yours {
        format!("Your staff would turn to {n} at quarterback {why}. Your depth chart has {o} first.")
    } else if mine {
        format!(
            "Your staff turns to {n} at quarterback {why}. {o} sits. {n} is first on the depth chart; you can change it there."
        )
    } else {
        format!("{n} takes over from {o} at quarterback for {team} {why}.")
    };
    let nfl = matches!(t, TeamKey::Nfl(_));
    post(w, t, new, text, if mine || nfl { Loudness::Medium } else { Loudness::Small });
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
    post(w, t, new, text, if mine { Loudness::Medium } else { Loudness::Small });
}

pub(super) fn post(w: &mut World, t: TeamKey, new: usize, text: String, loud: Loudness) {
    let level = match t.level() {
        Level::Other => Level::Nfl,
        l => l,
    };
    let name = w.people[new].name.clone();
    let e = stories::news(w, level, loud, Some(t), text).person(w.people[new].player.id, &name);
    w.calendar.post(e);
}
