//! What a level's coaches usually are in each of the ten. A size that would
//! move a whole league (how much players grow, how many flags are drawn,
//! what a caller sees) is read against the men who hold those jobs today,
//! so no level's games drift because its coaches got better or worse, and
//! one more point is worth the same anywhere.

use super::{ATTRS, Attr, sizes};
use crate::world::World;
use crate::world::coach::{Coach, CoachTier, Role};

const TIERS: usize = 5;

/// The average head coach and the average coordinator of every level,
/// counted on the first of each month.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Usual {
    heads: Vec<[f32; ATTRS]>,
    callers: Vec<[f32; ATTRS]>,
    /// What a level's head coaches make of a year's learning on average.
    #[serde(default)]
    lessons: Vec<f32>,
}

/// Who a level's men are until a world has been counted: its norm in the
/// match engine, a coordinator a point under his head coach.
fn norm(tier: CoachTier, a: Attr) -> f64 {
    sizes::from_measured(a, super::measured_head(tier))
}

impl Usual {
    pub(crate) fn head(&self, tier: CoachTier, a: Attr) -> f64 {
        self.heads.get(tier as usize).map_or_else(|| norm(tier, a), |x| x[a as usize] as f64)
    }

    pub(crate) fn caller(&self, tier: CoachTier, a: Attr) -> f64 {
        self.callers.get(tier as usize).map_or_else(|| norm(tier, a) - 1.0, |x| x[a as usize] as f64)
    }

    /// A head coach's Player Development over his level's usual one, in
    /// points; a team with nobody in charge counts one point under.
    pub(crate) fn develops(&self, coaches: &[Coach], head: Option<usize>, tier: CoachTier) -> f64 {
        let mut points = head.map_or(-1.0, |c| coaches[c].ability.development - self.head(tier, Attr::Development));
        // Trial only (`HSG=0.5`): half as much a point at a high school.
        if tier == CoachTier::HighSchool {
            points *= crate::tune::get("HSG", 1.0);
        }
        // Trial only (`NORM=1`): a level's average man learns what he would
        // under the usual coach, however far apart its coaches are.
        let mean = self.lessons.get(tier as usize).map_or(1.0, |&x| x as f64);
        if crate::tune::get("NORM", 0.0) == 0.0 || mean <= 0.0 {
            return points;
        }
        sizes::points_for(sizes::growth(points) / mean)
    }
}

/// Counts every level's coaches again.
pub(crate) fn count(w: &mut World) {
    let mut sums = [[[0.0f64; ATTRS]; TIERS]; 2];
    let mut n = [[0u32; TIERS]; 2];
    for c in &w.coaches {
        // You are read against the others, not against yourself.
        let Some(j) = c.job.filter(|_| !c.is_yours()) else { continue };
        let k = match j.role {
            Role::HeadCoach => 0,
            Role::OffensiveCoordinator | Role::DefensiveCoordinator => 1,
            _ => continue,
        };
        let t = crate::world::staff::employer_tier(w, j.employer) as usize;
        n[k][t] += 1;
        for (s, v) in sums[k][t].iter_mut().zip(c.ability.parts()) {
            *s += v;
        }
    }
    let tiers = [CoachTier::HighSchool, CoachTier::SmallCollege, CoachTier::Fcs, CoachTier::Fbs, CoachTier::Nfl];
    let mean = |k: usize| {
        tiers
            .into_iter()
            .map(|t| {
                std::array::from_fn(|a| {
                    // A handful of men says little about a level.
                    if n[k][t as usize] < 8 {
                        (norm(t, Attr::ALL[a]) - k as f64) as f32
                    } else {
                        (sums[k][t as usize][a] / n[k][t as usize] as f64) as f32
                    }
                })
            })
            .collect()
    };
    let mut usual = Usual { heads: mean(0), callers: mean(1), lessons: Vec::new() };
    let mut made = [[0.0f64; 4]; TIERS];
    for c in &w.coaches {
        let Some(j) = c.job.filter(|j| !c.is_yours() && j.role == Role::HeadCoach) else { continue };
        let t = crate::world::staff::employer_tier(w, j.employer);
        let part = if t == CoachTier::HighSchool { crate::tune::get("HSG", 1.0) } else { 1.0 };
        let points = part * (c.ability.development - usual.head(t, Attr::Development));
        let x = &mut made[t as usize];
        x[0] += 1.0;
        x[1] += sizes::growth(points);
        x[2] += points * points;
        x[3] = x[3].max(points);
    }
    usual.lessons = made.iter().map(|x| if x[0] < 8.0 { 1.0 } else { (x[1] / x[0]) as f32 }).collect();
    if w.today.parts().1 == 1 {
        for t in tiers {
            let x = made[t as usize];
            println!(
                "head coaches {} {t:?}: Player Development {:.1}, spread {:.2}, best {:.1} over, a year's learning x{:.3}",
                w.today,
                usual.head(t, Attr::Development),
                (x[2] / x[0].max(1.0)).sqrt(),
                x[3],
                x[1] / x[0].max(1.0)
            );
        }
    }
    w.usual = usual;
}

/// Every day: the count on the first of the month.
pub(crate) fn day(w: &mut World, d: crate::calendar::Date) {
    if d.parts().2 == 1 {
        count(w);
    }
}

/// A world from before the count.
pub(crate) fn after_load(w: &mut World) {
    if w.usual == Usual::default() {
        count(w);
    }
}
