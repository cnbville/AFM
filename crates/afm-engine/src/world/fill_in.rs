//! Who has the job when a hurt starter is healthy again. A chart was made
//! anew every week from ratings and practice alone, so nobody remembered
//! who had played while a starter was out: the better-rated man came back
//! first the day he could play, at every position, however well the man in
//! his place had done. Now the staff remembers (`World::fill_ins`): who
//! fills in for whom, for how long and how he has played, and what it will
//! do when the starter is back (`chance`). What it decides stands from game
//! to game until the staff goes back to the old starter (`goes_back`), one
//! of them is hurt, or the season ends. A quarterback's job goes on in
//! `qb_job` once he has kept it.
//!
//! Sized on the real returns (`data/real-world/job_after_injury.json`, NFL):
//! - a starter back from injury has lost his job in about one of ten (his
//!   second and third games back, 2013-2025), a quarterback in about one of
//!   five (his first game back, 2009-2025);
//! - one game missed 8%, two 11%, three or four 13%, five to eight 18%;
//! - a man with up to three starts this season 15%, over six 7%;
//! - his own play before he was hurt counts most, then who the two men are;
//!   the fill-in's play and the wins with him lean the same way but show
//!   less;
//! - one who lost it gets it back in about 4% of the weeks after.
//!
//! No count of real college or high school injuries exists, so every level
//! goes by the NFL's. The sizes are proposed, not confirmed. Every draw is
//! keyed.

use crate::same::Same;
use std::collections::BTreeMap;

use super::World;
use super::pro::Status;
use super::qb_job::{self, falls};
use super::stories::{self, TeamKey};
use super::storylines::detect;
use crate::calendar::{Date, Loudness};
use crate::game::roster::Depth;
use crate::game::stats::StatLine;
use crate::game::{GameStats, GameTeam};
use crate::positions::Position;

/// A man in a hurt starter's place.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Fill {
    pub team: TeamKey,
    /// The hurt starter, and who starts in his place.
    pub out: u32,
    pub man: u32,
    pub pos: Position,
    /// The first game he missed.
    pub since: Date,
    pub missed: u8,
    /// The new man's games in his place, the wins in them, his snaps and
    /// their film grade.
    pub games: u8,
    pub wins: u8,
    pub snaps: u32,
    pub film: f32,
    /// The staff stays with the new man when the other is back, as it looks
    /// now.
    pub keeps: bool,
    /// The other has been back for a game and sat.
    pub held: bool,
    pub told: bool,
}

/// Every fill-in, and what a starter's snap has graded at each level and
/// position this season (`usual`): snaps and their grade.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Fills {
    /// In team order.
    list: Vec<Fill>,
    season: i32,
    usual: BTreeMap<u16, (f64, f64)>,
}

impl Fills {
    fn of(&self, t: TeamKey) -> &[Fill] {
        let a = self.list.partition_point(|f| f.team < t);
        let n = self.list[a..].partition_point(|f| f.team == t);
        &self.list[a..a + n]
    }

    fn put(&mut self, t: TeamKey, now: Vec<Fill>) {
        let a = self.list.partition_point(|f| f.team < t);
        let n = self.list[a..].partition_point(|f| f.team == t);
        self.list.splice(a..a + n, now);
    }

    pub fn list(&self) -> &[Fill] {
        &self.list
    }
}

/// One team's men at their own positions in one game, as its staff looks
/// back at them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub men: Vec<Seen>,
    pub won: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub id: u32,
    pub pos: Position,
    /// How the staff rates him this week.
    pub rated: f64,
    pub start: bool,
    pub snaps: u32,
    pub film: f32,
}

/// His snaps in a game: a kicker's are the kicking game's.
fn snaps(pos: Position, l: &StatLine) -> u32 {
    if pos.is_specialist() { l.snaps_st } else { l.snaps_off + l.snaps_def }
}

/// Reads a finished game for a team that lined up by `chart`.
pub fn look(s: &GameStats, side: usize, team: &GameTeam, chart: &Depth) -> Look {
    let men = team.players.iter().enumerate().map(|(k, p)| {
        let l = s.players[side].get(&p.id);
        Seen {
            id: p.id,
            pos: p.position,
            rated: p.overall_at(p.position) + p.impression,
            start: chart.list(p.position).iter().take(team.places(p.position).starters).any(|&i| i == k),
            snaps: l.map_or(0, |l| snaps(p.position, l)),
            film: l.map_or(0.0, |l| l.grade_sum as f32),
        }
    });
    Look { men: men.collect(), won: s.score[side] > s.score[1 - side] }
}

/// What the staff weighs between the two.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub pos: Position,
    /// Games the starter missed, and his starts this season before them.
    pub missed: f64,
    pub starts: f64,
    /// How each has played, in how far starters at the position differ (0
    /// a usual one): the starter before he was hurt, and the new man.
    pub play: [f64; 2],
    /// The share won with the new man.
    pub won: f64,
    /// How much better the starter is, in rating points, as this coach
    /// reads it.
    pub gap: f64,
}

/// The chance the new man keeps the job when the starter is healthy.
pub fn chance(c: &Case) -> f64 {
    let qb = c.pos == Position::QB;
    let x = if qb { BASE[0] } else { BASE[1] } + 0.5 * c.missed.max(1.0).same_ln()
        - if qb { 0.2 } else { 0.6 } * c.starts.max(1.0).same_ln()
        - 0.7 * c.play[0]
        + 0.35 * c.play[1]
        + if qb { 0.75 } else { 0.0 } * (c.won - 0.5)
        - 0.08 * c.gap;
    1.0 / (1.0 + (-x).same_exp())
}
/// A quarterback's, and every other man's.
const BASE: [f64; 2] = [-0.95, -1.3];

/// The chance in a week that the staff goes back to the old starter.
pub fn goes_back(gap: f64, play: f64) -> f64 {
    1.0 / (1.0 + (3.7 - 0.05 * gap + 0.4 * play).same_exp())
}

/// A man's snaps weigh against this many of a usual starter's: two games.
const SURE: f64 = 120.0;

/// How far a man's play stands from a usual starter's, in how far starters
/// at his position differ over a few games.
pub fn stands(pos: Position, snaps: f64, film: f64, usual: f64) -> f64 {
    ((film - usual * snaps) / (snaps + SURE) / spread(pos)).clamp(-3.0, 3.0)
}

/// How far starters' film grades a snap stand apart, read as `stands`
/// reads them (`pull_check`, a world's NFL clubs).
fn spread(pos: Position) -> f64 {
    use Position as P;
    match pos {
        P::WR | P::S => 0.015,
        P::QB | P::CB | P::K | P::P | P::LS => 0.02,
        P::RB | P::LB => 0.023,
        P::TE => 0.027,
        P::IOL | P::OT => 0.034,
        P::DT | P::EDGE => 0.041,
    }
}

/// An expected point a dropback over the usual, on the same scale.
pub const QB_SPREAD: f64 = 0.14;

fn slot(level: u16, pos: Position) -> u16 {
    level * 16 + pos.index() as u16
}

/// Out of the game hurt, on the day.
fn hurt(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    w.training.hurt_out(p.player.id, w.today)
        || p.pro.as_ref().is_some_and(|c| c.out_weeks > 0 || c.status == Status::Reserve)
}

fn key(w: &World, f: &Fill) -> u64 {
    (w.options.seed as u64) << 32 ^ (f.since.0 as u64) ^ super::storylines::tcode(f.team) << 20
}

/// The new man keeps the job over the other, both able to play today.
fn stays(w: &World, f: &Fill) -> bool {
    let up = |id: u32| super::folk::person(w, id).is_some_and(|i| qb_job::up(w, f.team, i));
    f.keeps && w.season_of(f.since) == w.season_of(w.today) && up(f.out) && up(f.man)
}

/// The men a team's staff has behind their fill-ins today: who is back and
/// sits, and who starts for him.
pub(crate) fn behind(w: &World, t: TeamKey) -> impl Iterator<Item = (u32, u32)> {
    w.fill_ins.of(t).iter().filter(|f| f.pos != Position::QB && stays(w, f)).map(|f| (f.out, f.man))
}

/// The quarterback who keeps the job over the starter he filled in for.
pub(crate) fn quarterback(w: &World, t: TeamKey) -> Option<(u32, u32)> {
    let f = w.fill_ins.of(t).iter().find(|f| f.pos == Position::QB && stays(w, f))?;
    Some((f.out, f.man))
}

/// Puts each starter who sits behind his fill-in right after him on the
/// staff's chart.
pub(crate) fn apply(w: &World, t: TeamKey, team: &mut GameTeam) {
    for (out, man) in behind(w, t) {
        let at = |id: u32| team.players.iter().position(|p| p.id == id);
        let (Some(o), Some(m)) = (at(out), at(man)) else { continue };
        let rated = |k: usize| team.players[k].overall_at(team.players[k].position) + team.players[k].impression;
        let over = rated(o) - rated(m);
        if team.players[o].position == team.players[m].position && over >= 0.0 {
            team.players[o].impression -= over + 0.01;
        }
    }
}

/// How the starter had played this season before he was hurt.
fn before(w: &World, t: TeamKey, i: usize, pos: Position, level: u16) -> f64 {
    let p = &w.people[i];
    let id = p.player.id;
    if pos == Position::QB {
        return w.qb_forms.play(t, id, level) / QB_SPREAD;
    }
    let (snaps, film) = match t {
        TeamKey::Nfl(n) => {
            let here = p.pro.as_ref().and_then(|c| c.seasons.last());
            let Some(s) = here.filter(|s| s.year == w.year && s.team == Some(n as usize)) else { return 0.0 };
            (snaps(pos, &s.stats), s.stats.grade_sum)
        }
        TeamKey::College(_) => {
            let Some(cs) = w.college.as_ref() else { return 0.0 };
            match (cs.snaps.get(&id), cs.lines.get(&id)) {
                (Some(n), Some(l)) if !pos.is_specialist() => (n.0, l.grade_sum),
                _ => return 0.0,
            }
        }
        // No film grades are kept there.
        TeamKey::Hs(_) | TeamKey::Other(_) => return 0.0,
    };
    let Some(u) = w.fill_ins.usual.get(&slot(level, pos)) else { return 0.0 };
    stands(pos, snaps as f64, film, u.1 / u.0.max(1.0))
}

/// After a game, once its lines and injuries are booked: who filled in for
/// whom, and what the staff would do if the starter were back next week.
pub(crate) fn after_game(w: &mut World, t: TeamKey, level: u16, l: &Look) {
    if l.men.is_empty() {
        return;
    }
    let season = w.season_of(w.today);
    if w.fill_ins.season != season {
        w.fill_ins = Fills { season, ..Default::default() };
    }
    for m in l.men.iter().filter(|m| m.start) {
        let u = w.fill_ins.usual.entry(slot(level, m.pos)).or_default();
        u.0 += m.snaps as f64;
        u.1 += m.film as f64;
    }
    let old = w.fill_ins.of(t).to_vec();
    let seen = |id: u32| l.men.iter().find(|m| m.id == id);
    let started = |id: u32| seen(id).is_some_and(|m| m.start);
    let mut now: Vec<Fill> = Vec::new();
    // The starters who were back: the staff stayed with the new man, or the
    // job is theirs again.
    for f in old.iter().filter(|f| seen(f.out).is_some()) {
        if f.keeps && started(f.man) && !started(f.out) {
            if f.pos == Position::QB {
                qb_job::keep(w, t, f.man, f.out);
            } else {
                now.push(credit(Fill { held: true, ..*f }, l));
            }
        }
    }
    // One who sat behind him already and is hurt again: nothing changes.
    let sat = |f: &&Fill| f.held && seen(f.out).is_none() && started(f.man);
    now.extend(old.iter().filter(sat).map(|f| credit(*f, l)));
    // The starters who missed it hurt, the best first, each in place of the
    // weakest man who started at his position.
    let mut out: Vec<(f64, usize)> = super::counts::roster(w, super::storylines::folk_team(t))
        .into_iter()
        .filter(|&i| seen(w.people[i].player.id).is_none() && hurt(w, i))
        .map(|i| (super::qb_job::rated(&w.people[i].player), i))
        .collect();
    out.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (rated, i) in out {
        let (id, pos) = (w.people[i].player.id, w.people[i].player.position);
        if now.iter().any(|f| f.out == id) {
            continue;
        }
        let weakest = l
            .men
            .iter()
            .filter(|m| m.pos == pos && m.start && !now.iter().any(|f| f.man == m.id))
            .min_by(|a, b| a.rated.same_cmp(&b.rated).then(b.id.cmp(&a.id)));
        let Some(man) = weakest.filter(|m| m.rated < rated) else { continue };
        let last = old.iter().find(|f| f.out == id && !f.held);
        let fresh = Fill {
            team: t,
            out: id,
            man: man.id,
            pos,
            since: last.map_or(w.today, |f| f.since),
            missed: last.map_or(0, |f| f.missed),
            games: 0,
            wins: 0,
            snaps: 0,
            film: 0.0,
            keeps: false,
            held: false,
            told: false,
        };
        let f = last.filter(|f| f.man == man.id).copied().unwrap_or(fresh);
        now.push(credit(Fill { missed: f.missed.saturating_add(1), ..f }, l));
    }
    let mut back = Vec::new();
    for f in now.iter_mut().filter(|f| !f.held || seen(f.out).is_some()) {
        decide(w, f, level);
        if f.held && !f.keeps {
            back.push(*f);
        }
    }
    now.retain(|f| f.keeps || !f.held);
    w.fill_ins.put(t, now);
    if let TeamKey::Nfl(n) = t
        && !back.is_empty()
    {
        super::pro::order_depth(w, n as usize);
        super::pro::mirror(w);
    }
    for f in back {
        tell(w, &f, false);
    }
}

/// Another game in his place.
fn credit(mut f: Fill, l: &Look) -> Fill {
    if let Some(m) = l.men.iter().find(|m| m.id == f.man) {
        f.games = f.games.saturating_add(1);
        f.wins = f.wins.saturating_add(l.won as u8);
        f.snaps += m.snaps;
        f.film += m.film;
    }
    f
}

/// What the staff would do next week. One draw a time out, so a man who
/// plays better only gets nearer to keeping it.
fn decide(w: &World, f: &mut Fill, level: u16) {
    let (Some(o), Some(m)) = (super::folk::person(w, f.out), super::folk::person(w, f.man)) else {
        f.keeps = false;
        return;
    };
    let t = f.team;
    let key = key(w, f);
    let gm = detect::head(w, t).map_or(9.0, |c| w.coaches[c].ability().game_management);
    // The owner's favorite is safer than his rating (`pro::order_depth`).
    let pet = matches!(t, TeamKey::Nfl(n) if w.clubs[n as usize].office.owner.pet == Some(o));
    let gap = qb_job::rated(&w.people[o].player) - qb_job::rated(&w.people[m].player) + if pet { 4.0 } else { 0.0 };
    let gap = qb_job::seen_gap(gap, gm, key, f.man as u64);
    let new = if f.pos == Position::QB {
        w.qb_forms.play(t, f.man, level) / QB_SPREAD
    } else {
        let u = w.fill_ins.usual.get(&slot(level, f.pos)).copied().unwrap_or_default();
        stands(f.pos, f.snaps as f64, f.film as f64, u.1 / u.0.max(1.0))
    };
    // You gave him your word.
    let word = stories::seat_team(w) == Some(t) && super::folk::promise::starts(w, f.out);
    // Out of the race, the club has its own plan at quarterback.
    let plan = matches!(t, TeamKey::Nfl(n) if f.pos == Position::QB && super::rest::decides_quarterback(w, n as usize));
    f.keeps = !word
        && !plan
        && if f.held {
            !falls(key ^ 0x9B0B_BAC4 ^ (w.today.0 as u64) << 8, f.out as u64, goes_back(gap, new))
        } else {
            let c = Case {
                pos: f.pos,
                missed: f.missed as f64,
                starts: match t {
                    // High schools keep no count of starts: their games so far.
                    TeamKey::Hs(h) => {
                        let r = w.hs_season.as_ref().and_then(|s| s.results.get(h as usize));
                        r.map_or(0.0, |r| (r.wins + r.losses) as f64 - f.missed as f64)
                    }
                    _ => qb_job::starts(w, t, o),
                },
                play: [before(w, t, o, f.pos, level), new],
                won: f.wins as f64 / f.games.max(1) as f64,
                gap,
            };
            falls(key ^ 0x9B0B_F111, f.out as u64, chance(&c))
        };
}

/// The day a starter can play again and his staff stays with the new man.
pub(crate) fn day(w: &mut World) {
    let due: Vec<Fill> = w.fill_ins.list.iter().filter(|f| f.keeps && !f.told && stays(w, f)).copied().collect();
    for f in due {
        if let Some(x) = w.fill_ins.list.iter_mut().find(|x| x.team == f.team && x.out == f.out) {
            x.told = true;
        }
        if let TeamKey::Nfl(n) = f.team {
            super::pro::order_depth(w, n as usize);
            super::pro::mirror(w);
        }
        tell(w, &f, true);
    }
}

/// The news of it, and at your team where to change it.
fn tell(w: &mut World, f: &Fill, stays: bool) {
    let t = f.team;
    if !w.recording || !detect::on(w, t) {
        return;
    }
    let (Some(o), Some(m)) = (super::folk::person(w, f.out), super::folk::person(w, f.man)) else { return };
    let mine = detect::mine(w, t);
    let (old, new, team) = (w.people[o].name.clone(), w.people[m].name.clone(), detect::tname(w, t));
    let job = super::folk::claims::words::spot(f.pos);
    // Your own order holds: the staff only says what it would do.
    let yours = w.seat_order().into_iter().find(|x| x.0 == f.pos && !x.1.is_empty()).filter(|_| mine);
    let games = if f.missed == 1 { "a game".into() } else { format!("{} games", f.missed) };
    let text = match (stays, mine, yours.is_some()) {
        (true, true, true) => format!(
            "{old} is healthy after missing {games}. Your staff would stay with {new} at {job}. Your depth chart decides."
        ),
        (true, true, false) => format!(
            "{old} is healthy after missing {games}, but your staff stays with {new} at {job}. You can change it on the depth chart."
        ),
        (true, false, _) => {
            format!("{old} is healthy after missing {games}, but {new} keeps the {job} job for {team}.")
        }
        (false, true, true) => return,
        (false, true, false) => format!("Your staff goes back to {old} at {job}. {new} sits again."),
        (false, false, _) => return,
    };
    let loud = if mine || (f.pos == Position::QB && matches!(t, TeamKey::Nfl(_))) {
        Loudness::Medium
    } else {
        Loudness::Small
    };
    qb_job::post(w, t, if stays { m } else { o }, text, loud);
}
