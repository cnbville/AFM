//! A player's next five seasons, played forward on copies of him (Cain,
//! 2026-12-13: "a forecast" for each of your players, seen only with the
//! sandbox truth switch on).
//!
//! About 200 copies of him each run the yearly growth step
//! (`development::develop_season`) five times on fresh dice of their own,
//! under your staff as it is today, his role and his plan. Each season
//! gives the middle and the range (the 10th to the 90th copy in a hundred)
//! of his overall and his key skills, and the share of copies at or above
//! his level's typical backup and typical starter that season.
//!
//! What the copies read:
//! - The context his last growth step with you used (his strength and
//!   medical staffs, diet, situation, bond, room time, scheme and style),
//!   kept on your career at that step (`Career::forecast_base`). A man who
//!   hasn't had a step with you yet reads the plain context.
//! - Your staff's coaching for his group today (the same mix the yearly
//!   step reads), his mood today and your plan for him (his points of
//!   emphasis and minutes).
//! - His role: the first season his place on your depth chart today, then
//!   each copy's own overall against the level's marks (at or above the
//!   typical starter a starter, at or above the typical backup in the
//!   rotation, else a backup). Proposed, not confirmed.
//!
//! What they don't: real snaps and results (copies grow by expected role),
//! weekly practice and flaw-and-tool work, trouble and real injuries (the
//! step's own yearly roll stands in), a move up a level, teammates and the
//! marks changing. Every season stays at his level under today's staff.
//!
//! It never touches the world: copies are clones with their own random
//! streams (seeded from his id and the day, never a person's or the
//! world's), and the step's why is cleared after each run.

use super::{Stage, World};
use crate::attributes::Attr;
use crate::development::{Focus, SeasonContext, develop_season, take_why};
use crate::player::{Level, Player, PlayingTime};
use crate::positions::Position;
use crate::rng::Rng;
use crate::same::Same;

/// Copies of each player.
pub const COPIES: usize = 200;
/// Seasons played forward.
pub const SEASONS: usize = 5;
/// The range's ends: the 10th and 90th copy in a hundred.
pub const LOW: f64 = 0.10;
pub const HIGH: f64 = 0.90;

/// Everything one player's forecast needs, read from the world on the
/// game's thread so the copies can run beside it.
#[derive(Clone, Debug)]
pub struct Input {
    pub id: u32,
    pub player: Player,
    /// The step's context with today's staff, mood and plan in it.
    pub base: SeasonContext,
    /// His role the first season, from your depth chart today.
    pub first_role: PlayingTime,
    /// The plan's focus for the year that closes first.
    pub focus: Option<Focus>,
    /// The ratings shown beside his overall.
    pub keys: Vec<Attr>,
    /// His level's typical backup and starter at his position (overall).
    pub marks: Option<(f64, f64)>,
    /// The first season the copies play.
    pub first_season: i32,
    /// Seasons he has left with you (college eligibility, high school
    /// falls); None for a pro.
    pub with_you: Option<u32>,
    /// Seeds the copies' dice (the day the forecast is made).
    pub day: i32,
}

/// A middle and a range.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct Band {
    pub low: f32,
    pub mid: f32,
    pub high: f32,
}

/// One season of the forecast.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Season {
    pub year: i32,
    pub age: u32,
    pub overall: Band,
    /// In `Forecast::keys` order.
    pub keys: Vec<Band>,
    /// Share of copies at or above the typical backup and the typical
    /// starter that season (None without marks).
    pub backup: Option<f32>,
    pub starter: Option<f32>,
    /// He'd have left you by this season (eligibility or high school done).
    pub gone: bool,
}

/// One player's forecast.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Forecast {
    pub id: u32,
    pub position: Position,
    /// His true overall and key ratings today.
    pub overall_now: f32,
    pub keys: Vec<Attr>,
    pub keys_now: Vec<f32>,
    pub backup_mark: Option<f32>,
    pub starter_mark: Option<f32>,
    pub seasons: Vec<Season>,
}

/// The context your step kept for him, ready to read forward: the parts
/// of one season only (trouble, a first-year dip, a holdout, a payday,
/// real snaps, results, real injuries) taken out.
pub(crate) fn keepable(mut c: SeasonContext) -> SeasonContext {
    c.trouble = None;
    c.adjustment = 0.0;
    c.missed_camp = 0.0;
    c.payday = false;
    c.snaps = None;
    c.results = None;
    c.hurt = None;
    c.defer = false;
    c
}

/// Keeps your men's step contexts on your career (the yearly step and NFL
/// camp call it with the contexts they just used).
pub(crate) fn keep(w: &mut World, ctxs: Vec<(u32, SeasonContext)>) {
    let Some(c) = w.career.as_mut() else { return };
    for (id, ctx) in ctxs {
        let ctx = keepable(ctx);
        match c.forecast_base.iter_mut().find(|x| x.0 == id) {
            Some(x) => x.1 = ctx,
            None => c.forecast_base.push((id, ctx)),
        }
    }
    // Only men still on your roster stay.
    let mine: std::collections::HashSet<u32> = w.seat_roster().iter().map(|&i| w.people[i].player.id).collect();
    if let Some(c) = w.career.as_mut() {
        c.forecast_base.retain(|x| mine.contains(&x.0));
    }
}

/// Your men's ids, in roster order.
pub fn roster_ids(w: &World) -> Vec<u32> {
    w.seat_roster().iter().map(|&i| w.people[i].player.id).collect()
}

/// Your staff's coaching for his group today, as the yearly step mixes it.
fn coaching_now(w: &World, i: usize, kept: Option<&SeasonContext>) -> (Level, f64) {
    use super::coach::Group;
    let p = &w.people[i];
    let group = Group::of(p.player.position);
    match super::folk::Team::seat(w) {
        Some(super::folk::Team::College(c)) => {
            let prog = &w.programs[c];
            (super::division_level(prog.division), super::season::college_coaching(prog, &w.coaches, group))
        }
        Some(super::folk::Team::Nfl(t)) => {
            (Level::NFL, if t < w.nfl.len() { super::staff::nfl_teaching(w, t) } else { 6.0 })
        }
        Some(super::folk::Team::High(h)) => {
            let teach = super::ten::measured_head(super::coach::CoachTier::HighSchool);
            let c = match w.hs_staff_teaching(h, group) {
                Some(staff) => 0.6 * teach + 0.4 * staff,
                None => kept.map_or(teach, |k| k.coaching),
            };
            (Level::HS, c)
        }
        _ => (kept.map_or(Level::FBS, |k| k.level), kept.map_or(10.0, |k| k.coaching)),
    }
}

/// Your team's head coach's Player Development over the level's typical one
/// (`ten::usual`).
fn head_now(w: &World) -> Option<f64> {
    use super::coach::CoachTier;
    Some(match super::folk::Team::seat(w)? {
        super::folk::Team::College(c) => super::ten::usual::develops(
            &w.coaches,
            w.programs[c].head_coach,
            super::staff::tier_of(w.programs[c].division),
        ),
        super::folk::Team::High(h) => {
            super::ten::usual::develops(&w.coaches, w.high_schools[h].coach, CoachTier::HighSchool)
        }
        super::folk::Team::Nfl(t) => super::ten::usual::develops(&w.coaches, w.nfl.get(t)?.head_coach, CoachTier::Nfl),
        _ => return None,
    })
}

/// His mood today, as the step reads it.
fn morale_now(w: &World, i: usize) -> f64 {
    let room = match super::folk::Team::seat(w) {
        Some(super::folk::Team::College(c)) => w.programs[c].team_mood,
        Some(super::folk::Team::Nfl(t)) => w.clubs.get(t).map_or(0.0, |c| c.team_mood),
        Some(super::folk::Team::High(h)) => super::capital::hs::mood_lift(&w.capital, h) as f32,
        _ => 0.0,
    };
    super::people::morale(&w.people[i], room)
}

/// Each of your men's place on your depth chart today, as a role.
fn roles_now(w: &World) -> std::collections::HashMap<usize, PlayingTime> {
    match super::folk::Team::seat(w) {
        Some(super::folk::Team::College(c)) => {
            super::season::program_chart(w, &w.programs[c], &w.seat_order()).into_iter().collect()
        }
        Some(super::folk::Team::High(h)) => super::season::hs_roles(w, &[h]).into_iter().collect(),
        Some(super::folk::Team::Nfl(t)) => {
            let Some(club) = w.clubs.get(t) else { return Default::default() };
            club.roster
                .iter()
                .map(|&i| {
                    let pos = w.people[i].player.position;
                    let squad = w.people[i].pro.as_ref().is_some_and(|c| c.status == super::pro::Status::PracticeSquad);
                    let slot = club.depth[pos.index()].iter().position(|&j| j == i).unwrap_or(usize::MAX);
                    let s = crate::league::depth_slots(pos);
                    let role = if squad {
                        PlayingTime::PracticeSquad
                    } else if slot < s.starters {
                        PlayingTime::Starter
                    } else if slot < s.starters + s.rotation {
                        PlayingTime::Rotation
                    } else {
                        PlayingTime::Backup
                    };
                    (i, role)
                })
                .collect()
        }
        _ => Default::default(),
    }
}

/// The inputs for every man on your roster: `marks` gives his level's
/// typical backup and starter at a position, `keys` the ratings to show.
pub fn inputs(
    w: &World,
    marks: &dyn Fn(Position) -> Option<(f64, f64)>,
    keys: &dyn Fn(Position) -> Vec<Attr>,
) -> Vec<Input> {
    let roster = w.seat_roster();
    if roster.is_empty() {
        return Vec::new();
    }
    let roles = roles_now(w);
    let focus = w.focus_by_person();
    let kept = w.career.as_ref().map(|c| &c.forecast_base[..]).unwrap_or(&[]);
    let first_season = super::counts::next_fall(w);
    roster
        .iter()
        .filter_map(|&i| {
            let p = &w.people[i];
            if !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool | Stage::College | Stage::Pro) {
                return None;
            }
            let id = p.player.id;
            let k = kept.iter().find(|x| x.0 == id).map(|x| x.1);
            let (level, coaching) = coaching_now(w, i, k.as_ref());
            let role = roles.get(&i).copied().unwrap_or(p.last_role.unwrap_or(PlayingTime::Backup));
            let mut base = k.unwrap_or_else(|| SeasonContext::new(level, 10.0, role));
            base.level = level;
            base.coaching = coaching.clamp(1.0, 20.0);
            base.head = head_now(w).unwrap_or(base.head);
            base.morale = morale_now(w, i);
            let f = focus.get(&i).copied();
            base.focus = f.map(|x| x.0);
            base.focus2 = f.and_then(|x| x.1);
            base.focus_minutes = p.player.train.focus_minutes();
            base.seat_plan = true;
            let pos = p.player.position;
            Some(Input {
                id,
                player: p.player.clone(),
                base,
                first_role: role,
                focus: f.map(|x| Focus::two(x.0, x.1, base.focus_minutes)),
                keys: keys(pos),
                marks: marks(pos),
                first_season,
                with_you: match p.stage {
                    Stage::Pro => None,
                    _ => Some(super::folk::roster_call::years_left(w, i).unwrap_or(0)),
                },
                day: w.today.0,
            })
        })
        .collect()
}

/// A copy's role next season from his overall against the level's marks.
fn role_for(overall: f64, marks: Option<(f64, f64)>, fallback: PlayingTime) -> PlayingTime {
    match marks {
        Some((_, starter)) if overall >= starter => PlayingTime::Starter,
        Some((backup, _)) if overall >= backup => PlayingTime::Rotation,
        Some(_) => PlayingTime::Backup,
        None => fallback,
    }
}

fn quantile(sorted: &[f64], q: f64) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let at = q * (sorted.len() - 1) as f64;
    let (lo, hi) = (at.floor() as usize, at.ceil() as usize);
    (sorted[lo] + (sorted[hi] - sorted[lo]) * (at - lo as f64)) as f32
}

fn band(mut v: Vec<f64>) -> Band {
    v.sort_by(f64::same_cmp);
    Band { low: quantile(&v, LOW), mid: quantile(&v, 0.5), high: quantile(&v, HIGH) }
}

/// One player's forecast: `COPIES` copies, `SEASONS` seasons each.
pub fn run(input: &Input) -> Forecast {
    run_with(input, COPIES, SEASONS)
}

pub fn run_with(input: &Input, copies: usize, seasons: usize) -> Forecast {
    let pos = input.player.position;
    let nk = input.keys.len();
    // values[season][copy]: overall, then each key.
    let mut overall = vec![Vec::with_capacity(copies); seasons];
    let mut key_vals = vec![vec![Vec::with_capacity(copies); nk]; seasons];
    let mut ages = vec![0u32; seasons];
    // This year's growth that hasn't landed yet lands first, once, as the
    // next step does (`training::close_year`).
    let mut start = input.player.clone();
    crate::training::close_year(&mut start, input.focus);
    for k in 0..copies {
        let mut q = start.clone();
        let seed = input.id.wrapping_mul(0x9E37_79B9)
            ^ (input.day as u32).wrapping_mul(0x85EB_CA6B)
            ^ (k as u32).wrapping_mul(0xC2B2_AE35)
            ^ 0x00F0_CA57_u32;
        let mut rng = Rng::new(seed);
        let mut role = input.first_role;
        for s in 0..seasons {
            let ctx = SeasonContext { playing_time: role, ..input.base };
            develop_season(&mut q, &ctx, &mut rng);
            let o = q.overall();
            overall[s].push(o);
            for (j, &a) in input.keys.iter().enumerate() {
                key_vals[s][j].push(q.attributes.get(a));
            }
            ages[s] = q.age;
            role = role_for(o, input.marks, role);
        }
    }
    // The step leaves its why for the world log's reader on this thread:
    // a forecast's never reaches it.
    let _ = take_why();
    let share = |v: &[f64], line: f64| (v.iter().filter(|&&x| x >= line).count() as f64 / v.len().max(1) as f64) as f32;
    let seasons_out = (0..seasons)
        .map(|s| Season {
            year: input.first_season + s as i32,
            age: ages[s],
            backup: input.marks.map(|m| share(&overall[s], m.0)),
            starter: input.marks.map(|m| share(&overall[s], m.1)),
            overall: band(std::mem::take(&mut overall[s])),
            keys: key_vals[s].iter_mut().map(|v| band(std::mem::take(v))).collect(),
            gone: input.with_you.is_some_and(|n| s as u32 >= n),
        })
        .collect();
    Forecast {
        id: input.id,
        position: pos,
        overall_now: input.player.overall() as f32,
        keys: input.keys.clone(),
        keys_now: input.keys.iter().map(|&a| input.player.attributes.get(a) as f32).collect(),
        backup_mark: input.marks.map(|m| m.0 as f32),
        starter_mark: input.marks.map(|m| m.1 as f32),
        seasons: seasons_out,
    }
}
