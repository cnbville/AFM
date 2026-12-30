//! Who goes to school where a boy grows up: the real mix of each town's high
//! schools (`data/real-world/hs_mix.csv`, the federal school census of
//! 2025-26), which his ethnicity is drawn with ([`super::ethnicity`]).
//!
//! Until 2026-12-29 only his state set it, so a Memphis boy was drawn like
//! one from the hills of East Tennessee and every school that recruits a
//! state got the same players from it. In real life the towns of one state
//! are far apart: a tenth of Mississippi's have schools that are 11% Black
//! or less, a tenth 98% or more. On the 2025 FBS and FCS rosters a player's
//! own town says a great deal more about him than his state (some 700
//! points of log likelihood at each level).
//!
//! It only moves boys between the towns of a state. The state's own mix, at
//! every talent and every spot, stays what [`super::ethnicity`] draws: the
//! town's lean is balanced against all the state's schools for each boy
//! ([`Home::lean`]). Nothing reads it but the draw.

use super::high_school::{HighSchool, pool_weight};
use crate::same::Same;
use std::collections::HashMap;
use std::sync::LazyLock;

const MIX_CSV: &str = include_str!("../../../../data/real-world/hs_mix.csv");

/// White, Black, Hispanic, Pacific Islander and Asian.
pub const GROUPS: usize = 5;
type Mix = [f64; GROUPS];

/// How much of his school's mix shows in the boys good enough to play: a
/// group twice as large at his school as in his state is 2^0.72 as likely
/// there. Fitted on the 2025 FBS rosters (13,700 players' hometowns, race
/// estimated from names; FCS 0.75). Proposed, not confirmed.
const TOWN_PULL: f64 = 0.72;
/// The least of a group a school is read with: none in the census is not
/// none in the town.
const LEAST: f64 = 0.004;
/// A state's schools are read in groups of like schools: by their Black
/// boys, then by their Hispanic boys against their white ones. Balanced on
/// these 64 groups in place of the 1,400 schools of the largest state, a
/// state's mix is held to a fifth of a point on average, 1.3 points at the
/// most.
const BINS: (usize, usize) = (8, 8);
/// Rounds of balancing a boy's lean against his state's schools (8 and 25
/// give the same).
const ROUNDS: usize = 8;

#[derive(Default)]
struct StateRows {
    towns: HashMap<&'static str, Vec<Mix>>,
    named: HashMap<&'static str, Mix>,
}

static ROWS: LazyLock<HashMap<&'static str, StateRows>> = LazyLock::new(|| {
    let mut map: HashMap<&'static str, StateRows> = HashMap::new();
    for line in MIX_CSV.lines().skip(1) {
        let c: Vec<&'static str> = line.split(',').collect();
        let [state, town, school, white, black, hispanic, asian, pacific] = c[..] else { continue };
        let mix = [white, black, hispanic, pacific, asian].map(|x| x.parse::<f64>().unwrap_or(0.0) / 1000.0);
        let s = map.entry(state).or_default();
        if school.is_empty() {
            s.towns.entry(town).or_default().push(mix);
        } else {
            s.named.insert(school, mix);
        }
    }
    map
});

/// A state's high schools as its boys' ethnicity reads them.
#[derive(Default)]
pub struct StateMix {
    /// Each school's lean toward each group, by its place in the world's
    /// list; a school the census can't place has none.
    leans: HashMap<usize, Mix>,
    /// Like schools together: their lean and their share of the state's boys.
    bins: Vec<(Mix, f64)>,
}

/// Where a boy goes to school, for [`super::ethnicity::player_ethnicity`].
#[derive(Clone, Copy)]
pub struct Home<'a> {
    lean: &'a Mix,
    bins: &'a [(Mix, f64)],
}

/// Every state's schools, by the state's place in the list, read for one
/// class of boys. The world keeps no copy: a town's schools take its real
/// ones' mixes in the order they were founded, so a school keeps its own as
/// others open.
pub fn all(schools: &[HighSchool], states: &[super::StateInfo]) -> Vec<StateMix> {
    let mut by_state: Vec<Vec<usize>> = vec![Vec::new(); states.len()];
    for (h, s) in schools.iter().enumerate() {
        by_state[s.state].push(h);
    }
    by_state.iter().zip(states).map(|(ids, s)| StateMix::of(&s.code, ids, schools)).collect()
}

/// One state's schools.
pub fn state(schools: &[HighSchool], states: &[super::StateInfo], s: usize) -> StateMix {
    let ids: Vec<usize> = (0..schools.len()).filter(|&h| schools[h].state == s).collect();
    StateMix::of(&states[s].code, &ids, schools)
}

impl StateMix {
    fn of(code: &str, ids: &[usize], schools: &[HighSchool]) -> StateMix {
        let Some(rows) = ROWS.get(code) else { return StateMix::default() };
        let mut seen: HashMap<&str, usize> = HashMap::new();
        let mut read: Vec<(usize, Mix, f64)> = Vec::with_capacity(ids.len());
        for &h in ids {
            let s = &schools[h];
            let weight = pool_weight(s.enrollment);
            let town = rows.towns.get(s.town.as_str());
            let own = if s.real && !s.private { rows.named.get(s.name.as_str()).copied() } else { None };
            let mix = own.or_else(|| {
                let town = town?;
                if s.private {
                    // The census has no private schools: the town's boys.
                    let n = town.len() as f64;
                    return Some(std::array::from_fn(|g| town.iter().map(|m| m[g]).sum::<f64>() / n));
                }
                let k = seen.entry(s.town.as_str()).or_insert(0);
                *k += 1;
                Some(town[(*k - 1) % town.len()])
            });
            if let Some(mix) = mix {
                read.push((h, mix.map(|x| x.max(LEAST).same_powf(TOWN_PULL)), weight));
            }
        }
        let total: f64 = read.iter().map(|r| r.2).sum();
        if total <= 0.0 {
            return StateMix::default();
        }
        // Against the state's own schools, so 1 is the typical one.
        let mean: Mix = std::array::from_fn(|g| read.iter().map(|r| r.1[g] * r.2).sum::<f64>() / total);
        for r in read.iter_mut() {
            r.1 = std::array::from_fn(|g| r.1[g] / mean[g]);
        }
        let mut order: Vec<usize> = (0..read.len()).collect();
        let by = |key: fn(&Mix) -> f64| {
            let read = &read;
            move |a: &usize, b: &usize| key(&read[*a].1).same_cmp(&key(&read[*b].1)).then(a.cmp(b))
        };
        order.sort_by(by(|lean| lean[1]));
        let mut bins = Vec::new();
        for part in order.chunks_mut(read.len().div_ceil(BINS.0)) {
            part.sort_by(by(|lean| lean[2] / lean[0]));
            for like in part.chunks(part.len().div_ceil(BINS.1)) {
                let weight: f64 = like.iter().map(|&i| read[i].2).sum();
                let lean =
                    std::array::from_fn(|g| like.iter().map(|&i| read[i].1[g] * read[i].2).sum::<f64>() / weight);
                bins.push((lean, weight / total));
            }
        }
        StateMix { leans: read.into_iter().map(|r| (r.0, r.1)).collect(), bins }
    }

    /// A boy at school `h`, or None where the census can't place it.
    pub fn home(&self, h: usize) -> Option<Home<'_>> {
        self.leans.get(&h).map(|lean| Home { lean, bins: &self.bins })
    }
}

impl Home<'_> {
    /// How much likelier each group is at his school than in his state, for a
    /// boy whose state would draw him by `weights`. Balanced so that such
    /// boys at all the state's schools together come out at `weights`.
    pub fn lean(&self, weights: Mix) -> Mix {
        let total: f64 = weights.iter().sum();
        let want = weights.map(|x| x / total);
        let mut hold = [1.0; GROUPS];
        for _ in 0..ROUNDS {
            let mut got = [0.0; GROUPS];
            for (lean, share) in self.bins {
                let here: Mix = std::array::from_fn(|g| want[g] * hold[g] * lean[g]);
                let scale = share / here.iter().sum::<f64>();
                for g in 0..GROUPS {
                    got[g] += here[g] * scale;
                }
            }
            for g in 0..GROUPS {
                if got[g] > 0.0 {
                    hold[g] *= want[g] / got[g];
                }
            }
        }
        std::array::from_fn(|g| hold[g] * self.lean[g])
    }
}
