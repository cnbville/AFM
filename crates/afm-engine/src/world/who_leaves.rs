//! Whom a staff expects to lose to the portal before next fall (Cain's gap,
//! 2026-12-22). A class plan counts each man as 1 less his chance of leaving
//! (`recruiting::gone`), and until this his chance through the portal was a
//! flat rate for his role: nothing for a starter or a redshirt, though
//! schools lose starters to money and a bigger stage (`elsewhere`) and small
//! colleges their standouts to the level above, and more than twice what the
//! portal draws for a backup or a rotation player, whose lean most often
//! falls well under his role's rate by December. A staff signed for the
//! wrong men.
//!
//! What a staff goes by, each Monday until the winter window opens:
//! - **what anyone can see**: his role and play, who has room for him, what
//!   they would pay, what his own school pays and would offer to keep him;
//! - **the man, as far as it knows him** ([`clarity`]): his position
//!   coach's and head coach's feel for people, the head coach's time there
//!   and how open the man is with him. It knows that much of his own
//!   chance to go, through the same steady misread a term your staff's read
//!   of a man has (`stay_seen`), and for the rest it goes by how many men in
//!   his role leave its kind of school. So no plan ever holds a man's true
//!   chance, and the classes are still the right size on the whole;
//! - **before fall camp** nobody has this year's role yet: last winter's
//!   share at its kind of school, by the role he had. An FBS starter is read
//!   on his own all year, since what waits for him elsewhere is there to see;
//! - **a standout below FBS** by his play against the level above: the
//!   portal's own flat chance (`recruiting::moves_up`), nothing hidden.
//!
//! The truth it is read from is the portal's own ([`stay_read::chances`]),
//! so what changes who leaves changes what the staffs plan for. Sizes
//! proposed, not confirmed.

use std::sync::Arc;

use rayon::prelude::*;

use crate::calendar::{Date, Weekday};
use crate::player::PlayingTime;

use super::data::Division;
use super::{Person, World, recruiting, stay_read, stay_seen};

/// A chance under this isn't worth a line in the store.
const FLOOR: f64 = 0.005;
/// No staff writes a man off before he has gone.
const TOP: f64 = 0.95;

/// Trial tooling (`debug`): the class plans as they were before the read
/// (flat rates by role, a starter and a redshirt stay), so one build measures both. The game
/// has no switch.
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

/// Every staff's read, by player id in order: his chance to enter the
/// winter window ahead. A man not in it stays, as far as anyone can tell.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(from = "Stored", into = "Stored")]
pub(crate) struct Leaves {
    /// The day it was read; `None` before the first read (and in a file from
    /// before it).
    read: Option<Date>,
    by: Arc<Vec<(u32, f32)>>,
    /// The share of each role that leaves each kind of school, over the
    /// window's flow, as the last season with its roles set had it.
    usual: Usual,
}

type Usual = [[f32; ROLES]; KINDS];

#[derive(serde::Serialize, serde::Deserialize)]
struct Stored(Option<Date>, Vec<(u32, f32)>, Vec<[f32; ROLES]>);

impl From<Stored> for Leaves {
    fn from(s: Stored) -> Leaves {
        let mut usual = Usual::default();
        usual.iter_mut().zip(s.2).for_each(|(a, b)| *a = b);
        Leaves { read: s.0, by: Arc::new(s.1), usual }
    }
}

impl From<Leaves> for Stored {
    fn from(l: Leaves) -> Stored {
        Stored(l.read, l.by.to_vec(), l.usual.to_vec())
    }
}

impl Leaves {
    /// The staff's read of this man, 0 when he isn't in it; None before the
    /// first read.
    pub(crate) fn read_of(&self, id: u32) -> Option<f64> {
        self.read?;
        Some(self.by.binary_search_by_key(&id, |x| x.0).map_or(0.0, |k| self.by[k].1 as f64))
    }
}

/// The morning's read, on Mondays and at fall camp (the roles are new), as
/// long as the winter window is still to come. Once it opens the men decide,
/// and the last read stands for the fall after next.
pub(crate) fn day(w: &mut World, d: Date) {
    let due = d.weekday() == Weekday::Mon || d == w.dates.fall_camp || w.leaves.read.is_none();
    if due && d < w.dates.portal_open {
        refresh(w);
    }
}

/// A file from before the read has none: made when it loads, so its class
/// plans have one from the first day.
pub(crate) fn after_load(w: &mut World) {
    if w.leaves.read.is_none() && w.today < w.dates.portal_open {
        refresh(w);
    }
}

pub(crate) fn refresh(w: &mut World) {
    w.leaves = read(w);
}

/// The kinds of school a staff compares itself with: the money levels at
/// FBS (`elsewhere`'s own gap), the divisions below.
const KINDS: usize = 2 + super::data::DIVISION_COUNT;

fn kind(w: &World, j: usize) -> usize {
    let prog = &w.programs[j];
    match prog.division {
        Division::FBS => !prog.power_conference(w.year) as usize,
        d => 2 + d as usize,
    }
}

/// Starter, rotation, backup, redshirt.
const ROLES: usize = 4;

/// The role his staff reads him in. A newcomer has none until fall camp,
/// and most first-year men sit.
fn role(p: &Person) -> usize {
    match p.last_role {
        Some(PlayingTime::Starter) => 0,
        Some(PlayingTime::Rotation) => 1,
        Some(PlayingTime::Backup) => 2,
        _ => 3,
    }
}

fn read(w: &World) -> Leaves {
    let label = w.year;
    let era = recruiting::era_factor(label, w.changes.rules(label).transfer);
    // Each man's own chance as the portal would draw him.
    let truth = stay_read::chances(w, label);
    let at = |i: usize| (kind(w, w.people[i].college.expect("a college man")), role(&w.people[i]));
    let shares = |of: &dyn Fn(usize, Option<f64>) -> Option<f64>| {
        let mut sums = [[(0.0f64, 0.0f64); ROLES]; KINDS];
        for &(i, p) in &truth {
            let (k, r) = at(i);
            if let Some(p) = of(i, p) {
                sums[k][r].0 += p;
                sums[k][r].1 += 1.0;
            }
        }
        sums.map(|k| k.map(|(sum, n)| (n > 0.0).then(|| sum / n)))
    };
    let mean = shares(&|_, p| p);
    // How many of each role leave: this season's once its roles are set, and
    // until the next fall camp. A file from before the read has none to go
    // by until then, so last season's leans stand in.
    let camp = w.today >= w.dates.fall_camp;
    let mut usual = w.leaves.usual;
    if camp || w.leaves.read.is_none() {
        let leans = shares(&|i, _| Some(w.people[i].cal.lean * era).filter(|x| *x > 0.0));
        let now = if camp { &mean } else { &leans };
        for (u, m) in usual.iter_mut().flatten().zip(now.iter().flatten()) {
            *u = m.map_or(*u, |m| (m / era.max(1e-6)) as f32);
        }
    }
    let mut by: Vec<(u32, f32)> = truth
        .par_iter()
        .map(|&(i, p)| {
            let (k, r) = at(i);
            let Some(p) = p else { return (i, f64::from(usual[k][r]) * era) };
            let clear = clarity(w, i, w.people[i].college.expect("a college man"));
            // The misread is a log-normal factor: held to a mean of one.
            let sd = stay_seen::MISREAD * (1.0 - clear);
            let off = (stay_seen::misread(w, w.people[i].player.id, clear) - 0.5 * sd * sd).exp();
            (i, clear * (p * off).min(1.0) + (1.0 - clear) * mean[k][r].unwrap_or(p))
        })
        .chain(recruiting::moves_up_all(w, label).into_par_iter())
        .map(|(i, x)| (w.people[i].player.id, x.min(TOP) as f32))
        .filter(|x| f64::from(x.1) >= FLOOR)
        .collect();
    // A small college's standout is in both: the higher stands, as the
    // portal draws him once for both.
    by.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
    by.dedup_by_key(|x| x.0);
    by.shrink_to_fit();
    Leaves { read: Some(w.today), by: Arc::new(by), usual }
}

/// How well his staff knows what he will do, 0 to 1. Yours is the read the
/// portal desk has of him; an AI staff's is made of the same parts.
fn clarity(w: &World, i: usize, c: usize) -> f64 {
    if super::front_office::program(w) == Some(c) {
        return stay_seen::clarity(w, i);
    }
    let prog = &w.programs[c];
    let feel = |c: Option<usize>, none: f64| c.map_or(none, |c| w.coaches[c].ability().relationships);
    let room = prog.position_coaches[super::coach::Group::of(w.people[i].player.position) as usize];
    let years =
        prog.head_coach.and_then(|h| w.coaches[h].job.as_ref()).map_or(0.0, |j| f64::from((w.year - j.since).max(0)));
    let q = (0.45 * feel(room, 9.0) / 20.0 + 0.35 * feel(prog.head_coach, 10.0) / 20.0 + 0.2 * years.min(1.0))
        .clamp(0.1, 1.0);
    stay_seen::knows(w, i, q)
}
