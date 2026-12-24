//! How a head coach builds his class: high schoolers or transfers (Cain,
//! 2026-12-23: staffs may hold some January places back for transfers,
//! depending on the head coach's habits). Until this every staff planned its
//! class alike: it filled every hole with high schoolers and kept January
//! places only for the men it expected to lose, and nearly any recruit could
//! take those too, so transfers got what was left.
//!
//! A staff's habit is the share of its new men on scholarship it means to
//! take from the portal ([`Habits`]), and its class plan holds that many of
//! the class's places for the winter window
//! (`recruiting::ClassPlan::hold`). It comes from:
//! - **the season**: how much of a real class at its level came from the
//!   portal that year (counted off real rosters and commitments, 2022 on;
//!   the last season counted stands for the seasons after). Where nobody has
//!   counted it (earlier seasons, FCS before 2026, the levels below), the men
//!   the staff expects to lose to the window, as before;
//! - **the program**: how far the real school's classes sit from the rest of
//!   its level, over what its head coaches' time there explains
//!   (`transfer_habits.csv`): Stanford and Tennessee build from high
//!   schools, whoever coaches them;
//! - **the head coach's time there**: a man in his first season takes many
//!   more transfers, and each season he stays he takes a few less;
//! - **the head coach himself**: his own lean, and his makeup against the
//!   other head coaches of his level. A better recruiter, a better teacher
//!   and a more loyal man build with high schoolers; an ambitious one wants
//!   men who play now. How far coaches part is counted (what one keeps from
//!   year to year that his successor doesn't); how much each part of his
//!   makeup says is Claude's pick (proposed, not confirmed).
//!
//! Counted by `data/real-world/scripts/transfer_habits.py`.
//!
//! What a held place waits for is read too ([`Habits::brings`]): the typical
//! man the portal brought the level at the position last, by his play this
//! fall. A recruit takes the place only if he would be that good next fall.

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use super::World;
use super::coach::{Coach, GROUP_COUNT};
use super::data::{DIVISION_COUNT, Division};
use super::program::Program;
use super::season::key_normal;
use super::{Person, Stage};
use crate::positions::{POSITION_COUNT, Position};

const REAL_JSON: &str = include_str!("../../../../data/real-world/transfer_habits.json");
const REAL_CSV: &str = include_str!("../../../../data/real-world/transfer_habits.csv");

/// The levels counted: the power conferences, the rest of FBS, FCS.
const LEVELS: [&str; 3] = ["power 4", "rest of FBS", "FCS"];

/// Tenure counts from a head coach's fourth season, up to his 13th
/// (`transfer_habits.py`, `TENURE_MID` and `TENURE_CAP`).
const TENURE_MID: f64 = 3.0;
const TENURE_CAP: f64 = 12.0;

/// How much each part of a head coach says about his habit, in standard
/// deviations of his level's head coaches: his own lean, then his
/// recruiting, his teaching, his loyalty and his ambition. Together one
/// standard deviation (proposed, not confirmed).
const OWN: f64 = 0.7;
const RECRUITING: f64 = -0.4;
const TEACHING: f64 = -0.35;
const LOYALTY: f64 = -0.3;
const AMBITION: f64 = 0.38;

/// The fewest newcomers a level needs at a position before its typical one
/// says anything (proposed, not confirmed).
const NEWCOMERS_MIN: usize = 8;

/// Trial tooling (`debug`): the class plans as they were before the habit,
/// so one build measures both. The game has no switch.
#[cfg(feature = "debug")]
pub(crate) static OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn off() -> bool {
    #[cfg(feature = "debug")]
    {
        OFF.load(std::sync::atomic::Ordering::Relaxed)
    }
    #[cfg(not(feature = "debug"))]
    {
        false
    }
}

#[derive(serde::Deserialize)]
struct Effects {
    new_coach: f64,
    season_in_the_job: f64,
}

#[derive(serde::Deserialize)]
struct Spread {
    coach_sd: f64,
}

/// What the real count gives (`transfer_habits.json`, `transfer_habits.csv`).
#[derive(serde::Deserialize)]
struct Real {
    levels: HashMap<String, BTreeMap<i32, f64>>,
    effects: HashMap<String, Effects>,
    spread: HashMap<String, Spread>,
    #[serde(skip)]
    leans: HashMap<String, f64>,
}

fn real() -> &'static Real {
    static REAL: OnceLock<Real> = OnceLock::new();
    REAL.get_or_init(|| {
        let mut r: Real = serde_json::from_str(REAL_JSON).expect("transfer_habits.json");
        r.leans = REAL_CSV
            .lines()
            .skip(1)
            .filter_map(|l| {
                let (rest, lean) = l.rsplit_once(',')?;
                Some((rest.split(',').next()?.to_string(), lean.parse().ok()?))
            })
            .collect();
        r
    })
}

/// A program's level in the count; `None` below FCS.
fn level(prog: &Program, season: i32) -> Option<usize> {
    match prog.division {
        Division::FBS if prog.power_conference(season) => Some(0),
        Division::FBS => Some(1),
        Division::FCS => Some(2),
        _ => None,
    }
}

/// The share of a level's new men who came from the portal for a season: the
/// season's own, the last one counted for the seasons after, `None` before
/// the first.
fn usual(level: usize, season: i32) -> Option<f64> {
    real().levels[LEVELS[level]].range(..=season).next_back().map(|x| *x.1)
}

/// What a head coach's makeup is read on: recruiting, teaching, loyalty,
/// ambition.
fn makeup(c: &Coach) -> [f64; 4] {
    let teach = c.ability.teaching.iter().sum::<f64>() / GROUP_COUNT as f64;
    [c.ability.recruiting, teach, c.personality.loyalty, c.personality.ambition]
}

/// How far one staff sits from its level's usual share.
#[derive(Clone, Copy, Debug, Default)]
struct Habit {
    /// The level's usual share that season, where it has been counted.
    usual: Option<f64>,
    /// The program's lean, the head coach's time there and his own.
    lean: f64,
}

/// Every program's habit for the class of one season, by program id.
#[derive(Clone, Debug, Default)]
pub(crate) struct Habits {
    of: Vec<Habit>,
    /// What the portal brings, by tier and position; `None` for a tier the
    /// read left out.
    brings: Vec<Option<[Option<f64>; POSITION_COUNT]>>,
}

/// How many tiers there are: the divisions, and the power conferences.
pub(crate) const TIERS: usize = DIVISION_COUNT + 1;

/// The tier a program's newcomers are read in: its division, the power
/// conferences on their own.
pub(crate) fn tier(prog: &Program, season: i32) -> usize {
    if level(prog, season) == Some(0) { DIVISION_COUNT } else { prog.division as usize }
}

/// Whether a man came to program `j` through the portal and is in his first
/// season there or about to play it.
fn newcomer(p: &Person, j: usize) -> bool {
    p.stage == Stage::College && p.transfers > 0 && p.college_staff.iter().filter(|s| s.1 == j).count() <= 1
}

/// The typical newcomer at each tier's positions, by his play now: `only`
/// one tier's, or every tier's.
fn brought(w: &World, season: i32, only: Option<usize>) -> Vec<Option<[Option<f64>; POSITION_COUNT]>> {
    let mut men: Vec<Vec<Vec<f64>>> = vec![vec![Vec::new(); POSITION_COUNT]; TIERS];
    for (j, prog) in w.programs.iter().enumerate() {
        let t = tier(prog, season);
        if only.is_some_and(|o| o != t) {
            continue;
        }
        let at = &mut men[t];
        for p in prog.roster.iter().map(|&i| &w.people[i]).filter(|p| newcomer(p, j)) {
            at[p.player.position.index()].push(p.player.overall());
        }
    }
    let middle = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        (v.len() >= NEWCOMERS_MIN).then(|| v[v.len() / 2])
    };
    men.iter_mut()
        .enumerate()
        .map(|(t, at)| only.is_none_or(|o| o == t).then(|| std::array::from_fn(|k| middle(&mut at[k]))))
        .collect()
}

impl Habits {
    /// Read today, for the class of fall `season`: every program's habit,
    /// and what the portal brings `only` one tier ([`tier`]), or every one.
    ///
    /// What the portal brings walks every roster of its tiers, so a read for
    /// one school goes through `recruiting::habits_of`, which keeps it while
    /// the world stands still.
    pub(crate) fn read(w: &World, season: i32, only: Option<usize>) -> Habits {
        if off() {
            return Habits::default();
        }
        #[cfg(test)]
        w.paid_memo.habit_reads.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // Each level's typical head coach and how far its men part (the
        // levels below FCS together), added up in program order.
        let group = |p: &Program| level(p, season).unwrap_or(LEVELS.len());
        let head = |p: &Program| p.head_coach.map(|c| &w.coaches[c]);
        let mut sums = [[[0.0f64; 3]; 4]; LEVELS.len() + 1];
        for p in &w.programs {
            let Some(c) = head(p) else { continue };
            for (s, v) in sums[group(p)].iter_mut().zip(makeup(c)) {
                *s = [s[0] + 1.0, s[1] + v, s[2] + v * v];
            }
        }
        let z = |g: usize, c: &Coach| -> [f64; 4] {
            let mut z = makeup(c);
            for (v, [n, a, b]) in z.iter_mut().zip(sums[g]) {
                let mean = a / n;
                let sd = (b / n - mean * mean).max(0.0).sqrt();
                *v = if sd > 1e-6 { (*v - mean) / sd } else { 0.0 };
            }
            z
        };
        let r = real();
        let read = |p: &Program| {
            let at = level(p, season);
            // Below the FBS nobody has counted what a coach's time does;
            // those levels take the smaller programs' (proposed, not
            // confirmed).
            let like = LEVELS[at.unwrap_or(1).min(1)];
            let mut lean = r.leans.get(&p.real_name).copied().unwrap_or(0.0);
            if let Some(c) = head(p) {
                if let Some(job) = &c.job {
                    let e = &r.effects[like];
                    let seasons = (season - job.first_season()).max(0) as f64;
                    lean += e.season_in_the_job * (seasons.min(TENURE_CAP) - TENURE_MID);
                    if seasons < 1.0 {
                        lean += e.new_coach;
                    }
                }
                let [recruiting, teaching, loyalty, ambition] = z(group(p), c);
                lean += r.spread[like].coach_sd
                    * (OWN * key_normal(0x007A_B17E, c.id as u64)
                        + RECRUITING * recruiting
                        + TEACHING * teaching
                        + LOYALTY * loyalty
                        + AMBITION * ambition);
            }
            Habit { usual: at.and_then(|l| usual(l, season)), lean }
        };
        Habits { of: w.programs.iter().map(read).collect(), brings: brought(w, season, only) }
    }

    /// The share of its new men program `j` means to take from the portal;
    /// `expected` is the share of the class its expected losses there make,
    /// for a level and season nobody has counted. `None` where the plan reads
    /// no habit.
    pub(crate) fn share(&self, j: usize, expected: f64) -> Option<f64> {
        self.of.get(j).map(|h| (h.usual.unwrap_or(expected) + h.lean).clamp(0.0, 1.0))
    }

    /// How good a man program `prog` can expect the portal to bring it at
    /// `pos`: the typical one its level's programs took last. `None` where
    /// they took too few to say.
    pub(crate) fn brings(&self, prog: &Program, season: i32, pos: Position) -> Option<f64> {
        let at = self.brings.get(tier(prog, season))?;
        debug_assert!(at.is_some(), "{} asks a read of another tier", prog.real_name);
        at.as_ref().and_then(|at| at[pos.index()])
    }
}

/// `n` places spread over the positions by how much each wants an older man
/// (`want`), one at a time to the one shortest of its share, at most `most`
/// at each.
pub(crate) fn spread<const N: usize>(n: usize, want: &[f64; N], most: &[usize; N]) -> [usize; N] {
    let mut given = [0usize; N];
    for _ in 0..n {
        let next = (0..N)
            .filter(|&k| given[k] < most[k])
            .map(|k| (k, want[k] / (given[k] + 1) as f64))
            .fold(None, |best: Option<(usize, f64)>, x| if best.is_none_or(|b| x.1 > b.1) { Some(x) } else { best });
        let Some((k, _)) = next else { break };
        given[k] += 1;
    }
    given
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_real_count_reads_by_level_season_and_school() {
        assert_eq!(usual(0, 2021), None, "nobody counted 2021");
        let p4 = |y| usual(0, y).unwrap();
        assert!(p4(2022) < p4(2024) && p4(2024) < p4(2026), "more of a class came from the portal each year");
        assert_eq!(usual(0, 2040), usual(0, 2026), "the last season counted stands");
        assert_eq!(usual(2, 2025), None, "FCS is counted from 2026");
        let lean = |s: &str| real().leans[s];
        assert!(lean("Stanford") < -0.05 && lean("Tennessee") < -0.05 && lean("Georgia") < -0.05);
        assert!(lean("Colorado") > 0.03, "{}", lean("Colorado"));
        assert!(real().leans.len() > 200);
        for l in &LEVELS[..2] {
            assert!(real().effects[*l].new_coach > 0.0 && real().effects[*l].season_in_the_job < 0.0);
        }
        // A coach's parts together part coaches by one standard deviation.
        let sd: f64 = [OWN, RECRUITING, TEACHING, LOYALTY, AMBITION].iter().map(|x| x * x).sum::<f64>().sqrt();
        assert!((sd - 1.0).abs() < 0.02, "{sd}");
    }

    #[test]
    fn places_spread_by_want_within_each_positions_places() {
        assert_eq!(spread(6, &[4.0, 2.0, 0.0], &[9, 9, 9]), [4, 2, 0]);
        assert_eq!(spread(6, &[4.0, 2.0, 0.1], &[3, 1, 9]), [3, 1, 2], "a full position passes its places on");
        assert_eq!(spread(9, &[1.0, 1.0], &[1, 2]), [1, 2], "never more than there are");
    }
}
