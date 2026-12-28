//! Each coordinator judged on his own side of the ball (lane PB5 of
//! `docs/design/program-bar.md`, item C).
//!
//! - **The side read.** When a college regular season is booked (and an NFL
//!   one), each team's offense and defense are read against what their men
//!   should produce: the side's production (expected points added a play on
//!   the engine, points a game on the stand-in) set against the side's
//!   starters and the other side of the teams it played, one fit for the
//!   division and the season. What is left over, in the fit's own spread,
//!   is the side's read: 0 is a side doing what its men should, -1 a side a
//!   spread under. Kept on the season (`ProgramSeason::sides`,
//!   `NflTeamSeason::sides`).
//! - **The cut.** A kept head coach lets a coordinator go by his side's read
//!   over his last two seasons there, the last counting two thirds, seen
//!   through the head coach's own eye; by the head coach's heat on the
//!   program's bar (`review::Read::read`), which falls on the weaker side; by
//!   his hot seat; and by who the man is to him (a holdover, a man of his
//!   tree) and his loyalty. No flat chance: a side at its men's level is
//!   seldom changed.
//!
//! - **Position coaches.** Each is judged the same way on his own room
//!   (`rooms`): how his men grew this year against every college player
//!   their age at their level, read against the same room at the
//!   division's other programs, with his side's read as the room's play
//!   (the world keeps no play read room by room), on the room's own cut
//!   ([`ROOM`]).
//!
//! Sizes proposed, not confirmed: measured on a world against real FBS
//! coordinator turnover (about 40% of seats a season, about 10% let go by a
//! head coach who stays; `docs/trials/coordinator-turnover.md`).

use super::super::World;
use super::super::coach::{GROUP_COUNT, Group, Role};
use super::super::data::Division;
use super::super::schedule::GameKind;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;

/// How a kept head coach weighs one kind of assistant (a coordinator on
/// his side, a position coach on his room) on the logistic `let_go_at`
/// reads.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub base: f64,
    pub under: f64,
    pub over: f64,
    pub heat: f64,
    pub hot: f64,
    pub holdover: f64,
    pub his_tree: f64,
    pub loyalty: f64,
}

/// A coordinator on his side of the ball.
pub const COORDINATOR: Cut = Cut {
    base: BASE,
    under: UNDER,
    over: OVER,
    heat: HEAT,
    hot: HOT,
    holdover: HOLDOVER,
    his_tree: HIS_TREE,
    loyalty: LOYALTY,
};

/// A position coach on his room: his room at its men's level, no heat,
/// his own hire about 7% a season (a falling-out, a coordinator who wants
/// his own man, a recruiter who stopped landing kids); a room's read moves him a little less than a side moves
/// a coordinator (a room is a few men, and the head coach knows it), and
/// the head coach's heat falls on his coordinators first, so on a room at
/// a little more than half a side's. Proposed, not confirmed.
pub const ROOM: Cut = Cut {
    base: -2.65,
    under: 1.2,
    over: 0.6,
    heat: 0.8,
    hot: 0.25,
    holdover: HOLDOVER,
    his_tree: HIS_TREE,
    loyalty: LOYALTY,
};

/// A room's read (`room_read`): its growth counts [`ROOM_GROWTH`] and its
/// side's play [`ROOM_SIDE`], the sum put back in spreads.
pub const ROOM_GROWTH: f64 = 0.7;
pub const ROOM_SIDE: f64 = 0.3;
/// The fewest men a room needs for its growth to be read.
const MIN_ROOM: u32 = 2;

/// The fit's intercept: a side at its men's level, no heat, his own hire
/// (about 3% a season: a falling-out, a change of system).
pub const BASE: f64 = -3.4;
/// Per spread his side ran under what its men should do, and over it.
pub const UNDER: f64 = 1.4;
pub const OVER: f64 = 0.7;
/// The head coach's heat on the bar (bent as the firing read's), on the
/// weaker side.
pub const HEAT: f64 = 1.5;
/// A head coach whose seat is hot in public.
pub const HOT: f64 = 0.4;
/// A coordinator the head coach found there, not one he hired.
pub const HOLDOVER: f64 = 0.4;
/// A man of the head coach's own tree.
pub const HIS_TREE: f64 = -0.5;
/// Per point of the head coach's loyalty over 10.
pub const LOYALTY: f64 = -0.04;
/// The head coach's eye on a side's read: its spread at an evaluation of
/// 10, less for a sharper one.
pub const EYE: f64 = 0.5;
/// A fit's rows by division, kind of game (engine or not) and side: the
/// program and its own side, its opponents' other side and its production.
type Groups = std::collections::BTreeMap<(Division, bool, usize), Vec<(usize, (f64, f64, f64))>>;

/// The fewest teams a fit reads.
const MIN_TEAMS: usize = 10;
/// The fewest snaps a side needs for its expected points to be read.
const MIN_PLAYS: u32 = 200;

/// A roster's starters' mean rating on offense and on defense over this
/// season, with how many there were. Games on the stand-in are played on
/// their form too; on the engine what they made of the season is what the
/// coordinator is judged on, so it stays out of the men he had.
fn college_sides(roster: &[usize], people: &[super::super::Person], engine: bool) -> [(f64, u32); 2] {
    let mut out = [(0.0, 0), (0.0, 0)];
    for &i in roster {
        let p = &people[i];
        if p.last_role != Some(PlayingTime::Starter) || p.player.position.is_specialist() {
            continue;
        }
        let row = p.player.history.last();
        let play = match row {
            Some(h) if engine => (h.opened() + h.overall) / 2.0,
            _ => p.last_performance.get().unwrap_or_else(|| row.map_or(p.player.overall(), |h| h.opened())),
        };
        let side = if Group::of(p.player.position).offense() { 0 } else { 1 };
        out[side].0 += play;
        out[side].1 += 1;
    }
    out
}

fn mean(s: (f64, u32)) -> Option<f64> {
    (s.1 >= 6).then(|| s.0 / f64::from(s.1))
}

/// Least squares of `y` on two regressors; the residuals in their own
/// spread (none with too few rows or no spread).
pub(crate) fn fit(rows: &[(f64, f64, f64)]) -> Option<Vec<f64>> {
    let n = rows.len();
    if n < MIN_TEAMS {
        return None;
    }
    let nf = n as f64;
    let (ma, mb, my) = rows.iter().fold((0.0, 0.0, 0.0), |s, r| (s.0 + r.0, s.1 + r.1, s.2 + r.2));
    let (ma, mb, my) = (ma / nf, mb / nf, my / nf);
    let (mut saa, mut sbb, mut sab, mut say, mut sby) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for &(a, b, y) in rows {
        let (a, b, y) = (a - ma, b - mb, y - my);
        saa += a * a;
        sbb += b * b;
        sab += a * b;
        say += a * y;
        sby += b * y;
    }
    let det = saa * sbb - sab * sab;
    let (ka, kb) = if det.abs() > 1e-9 {
        ((say * sbb - sby * sab) / det, (sby * saa - say * sab) / det)
    } else if saa > 1e-9 {
        (say / saa, 0.0)
    } else {
        (0.0, 0.0)
    };
    let res: Vec<f64> = rows.iter().map(|&(a, b, y)| (y - my) - ka * (a - ma) - kb * (b - mb)).collect();
    let sd = (res.iter().map(|r| r * r).sum::<f64>() / (nf - 3.0).max(1.0)).sqrt();
    (sd > 1e-9).then(|| res.iter().map(|r| r / sd).collect())
}

/// What a college program made of its season, or of one still under way:
/// its games, its engine totals and its points scored and allowed.
type Made = (u32, super::super::program::SeasonTotals, [u32; 2]);

/// Each college program's sides read against their men (`college`), from
/// what `made` says each made of its games: one fit a division, side and
/// kind of game (the engine's expected points, or the stand-in's points).
fn college_reads(w: &World, made: impl Fn(usize) -> Option<Made>) -> Vec<[Option<f32>; 2]> {
    let n = w.programs.len();
    let mut out: Vec<[Option<f32>; 2]> = vec![[None; 2]; n];
    let Some(cs) = w.college.as_ref() else { return out };
    let sides: Vec<[Option<f64>; 2]> = w
        .programs
        .iter()
        .map(|p| {
            let s = college_sides(&p.roster, &w.people, cs.on_engine);
            [mean(s[0]), mean(s[1])]
        })
        .collect();
    // The other side of the teams each program played in the regular season.
    let mut opp = vec![[(0.0, 0u32); 2]; n];
    for g in cs.games.iter().filter(|g| g.kind == GameKind::Regular && g.played.is_some()) {
        for (us, them) in [(g.home, g.away), (g.away, g.home)] {
            for side in 0..2 {
                if let Some(v) = sides[them][1 - side] {
                    opp[us][side].0 += v;
                    opp[us][side].1 += 1;
                }
            }
        }
    }
    // Rows by (division, engine or not, side): program, own, opponents', production.
    let mut groups: Groups = Default::default();
    for (p, prog) in w.programs.iter().enumerate() {
        let Some((games, t, points)) = made(p) else { continue };
        if games == 0 || prog.roster.len() < super::super::season::DRESS {
            continue;
        }
        let engine = t.plays >= MIN_PLAYS && t.plays_allowed >= MIN_PLAYS;
        for side in 0..2 {
            let (sum, count) = opp[p][side];
            let (Some(own), true) = (sides[p][side], count > 0) else { continue };
            let o = sum / f64::from(count);
            let y = match (engine, side) {
                (true, 0) => t.epa / f64::from(t.plays),
                (true, _) => -t.epa_allowed / f64::from(t.plays_allowed),
                (false, 0) => f64::from(points[0]) / f64::from(games),
                (false, _) => -f64::from(points[1]) / f64::from(games),
            };
            if !engine && points == [0, 0] {
                continue;
            }
            groups.entry((prog.division, engine, side)).or_default().push((p, (own, o, y)));
        }
    }
    for ((_, _, side), list) in groups {
        let rows: Vec<(f64, f64, f64)> = list.iter().map(|x| x.1).collect();
        if let Some(z) = fit(&rows) {
            for (k, &(p, _)) in list.iter().enumerate() {
                out[p][side] = Some(z[k] as f32);
            }
        }
    }
    out
}

/// The same reads with the season under way, for a head coach who weighs
/// who calls his plays (`calls::college_week`).
pub(crate) fn college_so_far(w: &World) -> Vec<[Option<f32>; 2]> {
    college_reads(w, |p| {
        let r = w.college.as_ref()?.results.get(p)?;
        Some((r.games(), r.totals, r.points))
    })
}

/// The side reads of every college program's season just booked
/// (`college::record_regular_season`).
pub(crate) fn college(w: &mut World) {
    let Some(year) = w.college.as_ref().map(|cs| cs.year) else { return };
    let out = college_reads(w, |p| {
        let s = w.programs[p].seasons.last().filter(|s| s.year == year)?;
        Some((s.wins + s.losses, s.totals, s.points))
    });
    let rooms = rooms(w);
    for (p, prog) in w.programs.iter_mut().enumerate() {
        if let Some(s) = prog.seasons.last_mut().filter(|s| s.year == year) {
            if let [Some(a), Some(b)] = out[p] {
                s.sides = Some([a, b]);
            }
            s.rooms = rooms[p];
        }
    }
}

/// Each program's rooms this year (`ProgramSeason::rooms`): the growth its
/// men's year landed at fall camp (`season::develop`), each man against
/// every college player his age at his level (as the teaching record reads
/// it, `staff::credit_teaching`), a room's mean against the same room at
/// the division's other programs, in their spread. A room of fewer than
/// [`MIN_ROOM`] men this year is NaN; a program in a division with fewer
/// than ten such rooms, or none at all, reads none.
fn rooms(w: &World) -> Vec<Option<[f32; GROUP_COUNT]>> {
    use super::super::Stage;
    use std::collections::HashMap;
    fn year_step(p: &super::super::Person) -> Option<&crate::player::SeasonRecord> {
        p.player.history.last().filter(|h| h.age + 1 == p.player.age && h.performance.is_some())
    }
    // The year's growth of every college player, by (level, age).
    let mut norm: HashMap<(u8, u32), (f64, f64)> = HashMap::new();
    for p in w.people.iter().filter(|p| p.stage == Stage::College) {
        if let Some(h) = year_step(p) {
            let e = norm.entry((h.level as u8, h.age)).or_default();
            e.0 += h.overall - h.overall_start;
            e.1 += 1.0;
        }
    }
    let n = w.programs.len();
    let mut mean = vec![[None::<f64>; GROUP_COUNT]; n];
    for (j, prog) in w.programs.iter().enumerate() {
        let mut sum = [(0.0, 0u32); GROUP_COUNT];
        for &i in &prog.roster {
            let p = &w.people[i];
            let Some(h) = year_step(p).filter(|_| p.stage == Stage::College) else { continue };
            let (s, k) = norm[&(h.level as u8, h.age)];
            let g = Group::of(h.position) as usize;
            sum[g].0 += h.overall - h.overall_start - s / k;
            sum[g].1 += 1;
        }
        for (m, &(s, k)) in mean[j].iter_mut().zip(&sum) {
            if k >= MIN_ROOM {
                *m = Some(s / f64::from(k));
            }
        }
    }
    // Each room against the same room across its division.
    let mut out: Vec<Option<[f32; GROUP_COUNT]>> = vec![None; n];
    for d in Division::ALL {
        let progs: Vec<usize> = (0..n).filter(|&j| w.programs[j].division == d).collect();
        for g in 0..GROUP_COUNT {
            let vals: Vec<f64> = progs.iter().filter_map(|&j| mean[j][g]).collect();
            if vals.len() < MIN_TEAMS {
                continue;
            }
            let m = vals.iter().sum::<f64>() / vals.len() as f64;
            let sd = (vals.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (vals.len() as f64 - 1.0)).sqrt();
            if sd < 1e-9 {
                continue;
            }
            for &j in &progs {
                let Some(v) = mean[j][g] else { continue };
                let row = out[j].get_or_insert([f32::NAN; GROUP_COUNT]);
                row[g] = ((v - m) / sd) as f32;
            }
        }
    }
    out
}

/// A room's read in one season: its growth ([`ROOM_GROWTH`]) and its side
/// of the ball's play ([`ROOM_SIDE`]; the kicking room has none), in
/// spreads. None when the season has neither; either alone reads alone.
pub fn room_read(season: &super::super::program::ProgramSeason, g: Group) -> Option<f64> {
    let grew = season.rooms.map(|r| f64::from(r[g as usize])).filter(|v| v.is_finite());
    let side = match g {
        Group::Specialists => None,
        g => season.sides.map(|v| f64::from(v[usize::from(!g.offense())])),
    };
    match (grew, side) {
        (Some(a), Some(b)) => {
            let spread = (ROOM_GROWTH * ROOM_GROWTH + ROOM_SIDE * ROOM_SIDE).sqrt();
            Some((ROOM_GROWTH * a + ROOM_SIDE * b) / spread)
        }
        (a, b) => a.or(b),
    }
}

/// An NFL roster's starters' mean rating on one side.
fn nfl_side(t: &crate::league::Team, offense: bool) -> Option<f64> {
    let mut sum = 0.0;
    let mut n = 0;
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist() && Group::of(*p).offense() == offense) {
        for (rating, _) in t.roster_ratings(pos).into_iter().take(crate::league::depth_slots(pos).starters) {
            sum += rating;
            n += 1;
        }
    }
    (n > 0).then(|| sum / f64::from(n))
}

/// Each NFL club's sides read against their men, from the season's games
/// so far on the engine (the stand-in draws only winners, so none).
pub(crate) fn nfl_reads(w: &World) -> Option<Vec<[Option<f32>; 2]>> {
    let s = w.nfl_season.as_ref()?;
    let n = w.nfl.len();
    let sides: Vec<[Option<f64>; 2]> = w.nfl.iter().map(|t| [nfl_side(t, true), nfl_side(t, false)]).collect();
    let mut opp = vec![[(0.0, 0u32); 2]; n];
    let mut pts = vec![[0u32; 2]; n];
    let mut games = vec![0u32; n];
    let (mut scored, mut all) = (0, 0);
    for (wk, week) in s.weeks.iter().enumerate() {
        for (i, &(h, a)) in week.iter().enumerate() {
            let Some(slot) = s.slots.get(wk).and_then(|x| x.get(i)) else { continue };
            if !slot.played {
                continue;
            }
            all += 1;
            let Some(sc) = slot.score else { continue };
            scored += 1;
            for (us, them, k) in [(h, a, 0), (a, h, 1)] {
                pts[us][0] += sc[k];
                pts[us][1] += sc[1 - k];
                games[us] += 1;
                for side in 0..2 {
                    if let Some(v) = sides[them][1 - side] {
                        opp[us][side].0 += v;
                        opp[us][side].1 += 1;
                    }
                }
            }
        }
    }
    // Most of the season on the stand-in: nothing to read.
    if all == 0 || 5 * scored < 4 * all {
        return None;
    }
    let mut out: Vec<[Option<f32>; 2]> = vec![[None; 2]; n];
    for side in 0..2 {
        let list: Vec<(usize, (f64, f64, f64))> = (0..n)
            .filter(|&t| s.active.get(t).copied().unwrap_or(false) && games[t] > 0)
            .filter_map(|t| {
                let own = sides[t][side]?;
                let o = (opp[t][side].1 > 0).then(|| opp[t][side].0 / f64::from(opp[t][side].1))?;
                let per = f64::from(pts[t][side]) / f64::from(games[t]);
                Some((t, (own, o, if side == 0 { per } else { -per })))
            })
            .collect();
        let rows: Vec<(f64, f64, f64)> = list.iter().map(|x| x.1).collect();
        if let Some(z) = fit(&rows) {
            for (k, &(t, _)) in list.iter().enumerate() {
                out[t][side] = Some(z[k] as f32);
            }
        }
    }
    Some(out)
}

/// The side reads of the NFL regular season just booked.
pub(crate) fn nfl(w: &mut World) {
    let Some(year) = w.nfl_season.as_ref().map(|s| s.year) else { return };
    let Some(out) = nfl_reads(w) else { return };
    for rec in w.nfl_seasons.iter_mut().rev().take_while(|r| r.year == year) {
        if let [Some(a), Some(b)] = out[rec.team] {
            rec.sides = Some([a, b]);
        }
    }
}

/// A side's read over a coordinator's last two seasons in the seat: the
/// last two thirds, the one before a third, from his seasons' reads, newest
/// last. None when none of his seasons has a read.
pub fn two_seasons(reads: &[f64]) -> Option<f64> {
    match reads {
        [] => None,
        [one] => Some(*one),
        [.., a, b] => Some(a / 3.0 + 2.0 * b / 3.0),
    }
}

/// Who a coordinator is to the head coach who reviews him.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ties {
    /// The head coach found him there.
    pub holdover: bool,
    /// He came up under the head coach.
    pub his_tree: bool,
    /// The head coach's loyalty, 1-20.
    pub loyalty: f64,
}

/// The chance a kept head coach lets a coordinator go after the season:
/// `seen` his side's read as the head coach sees it (none: no read, taken
/// as at his men's level), `heat` the head coach's own read on the bar.
pub fn let_go(seen: Option<f64>, heat: f64, hot: bool, ties: Ties) -> f64 {
    let_go_at(&COORDINATOR, seen, heat, hot, ties)
}

/// The same for any assistant on his own read, on `cut`'s weights: a
/// position coach on his room (`ROOM`, his room's read as `room_read`).
pub fn let_go_at(cut: &Cut, seen: Option<f64>, heat: f64, hot: bool, ties: Ties) -> f64 {
    let s = seen.unwrap_or(0.0);
    let bend = 1.0 - (-heat.max(0.0) / super::review::HEAT_SCALE).same_exp();
    let weaker = clamp(0.5 - 0.5 * s, 0.0, 1.0);
    let mut z = cut.base + cut.under * (-s).max(0.0) - cut.over * s.max(0.0) + cut.heat * bend * weaker;
    if hot {
        z += cut.hot * weaker;
    }
    if ties.holdover {
        z += cut.holdover;
    }
    if ties.his_tree {
        z += cut.his_tree;
    }
    z += cut.loyalty * (ties.loyalty - 10.0);
    1.0 / (1.0 + (-z).same_exp())
}

/// The head coach's eye on a side's read: the spread of his error, from
/// his evaluation (1-20).
pub fn eye_spread(evaluation: f64) -> f64 {
    clamp(EYE - 0.02 * (evaluation - 10.0), 0.3, 0.7)
}

/// Whether `role` is judged on a side here.
pub fn side_of(role: Role) -> Option<usize> {
    match role {
        Role::OffensiveCoordinator => Some(0),
        Role::DefensiveCoordinator => Some(1),
        _ => None,
    }
}
