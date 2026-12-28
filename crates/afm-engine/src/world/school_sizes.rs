//! How many students each high school has: the real public schools that play
//! 11-player football, state by state and town by town
//! (`data/real-world/hs_sizes.csv`, the federal school census of 2025-26
//! matched to MaxPreps' list of teams).
//!
//! A Texas school is one of Texas's: a fifth of them have fewer than 254
//! students and a fifth more than 2,275, while half of Ohio's sit between
//! 278 and 821. The schools of a state are ranked, by their own town's real
//! schools where the census has them, and each takes the size at its place
//! in the state's real list, so every state's spread is its own whatever the
//! world's scale.

use super::high_school::MIN_ENROLLMENT;
use crate::rng::Rng;
use crate::same::Same;
use std::collections::HashMap;
use std::sync::LazyLock;

const SIZES_CSV: &str = include_str!("../../../../data/real-world/hs_sizes.csv");

/// A private school's students: the typical one and the spread (the
/// deviation of the log). The census of public schools has none; a Catholic
/// high school averages 438 (NCEA 2025-26: 519,563 students at 1,185) and
/// the Christian schools beside them are smaller. Proposed, not confirmed.
const PRIVATE: (f64, f64) = (330.0, 0.6);

/// One state's real public football schools.
#[derive(Default)]
pub struct StateSizes {
    /// Students, smallest school first, without the named top programs.
    all: Vec<u32>,
    /// The same by town, for the towns on the state's list.
    towns: HashMap<&'static str, Vec<u32>>,
    /// The state's named top programs.
    named: HashMap<&'static str, u32>,
}

static SIZES: LazyLock<HashMap<&'static str, StateSizes>> = LazyLock::new(|| {
    let mut map: HashMap<&'static str, StateSizes> = HashMap::new();
    for line in SIZES_CSV.lines().skip(1) {
        let mut c = line.split(',');
        let (Some(state), Some(town), Some(school), Some(n)) = (c.next(), c.next(), c.next(), c.next()) else {
            continue;
        };
        let n = n.parse::<u32>().unwrap_or(0).max(MIN_ENROLLMENT);
        let s = map.entry(state).or_default();
        if !school.is_empty() {
            s.named.insert(school, n);
            continue;
        }
        s.all.push(n);
        if !town.is_empty() {
            s.towns.entry(town).or_default().push(n);
        }
    }
    map.values_mut().for_each(|s| s.all.sort_unstable());
    map
});

/// A state's real sizes, by its code.
pub fn of(code: &str) -> Option<&'static StateSizes> {
    SIZES.get(code)
}

impl StateSizes {
    /// The size at a share of the way up the state's public schools.
    pub fn at(&self, share: f64) -> u32 {
        let x = share.clamp(0.0, 1.0) * (self.all.len() - 1) as f64;
        let (a, b) = (self.all[x.floor() as usize], self.all[x.ceil() as usize]);
        (f64::from(a) + (f64::from(b) - f64::from(a)) * x.fract()).round() as u32
    }

    /// A real top program's students, when the census has it.
    pub fn named(&self, name: &str) -> Option<u32> {
        self.named.get(name).copied()
    }
}

/// A state's towns with their real schools' sizes, in a scrambled order: a
/// town's first school here is any of its real ones.
pub(super) fn town_sizes(code: &str, rng: &mut Rng) -> HashMap<&'static str, Vec<u32>> {
    let Some(s) = of(code) else { return HashMap::new() };
    let mut out = s.towns.clone();
    let mut names: Vec<&'static str> = out.keys().copied().collect();
    names.sort_unstable();
    for t in names {
        let v = out.get_mut(t).expect("listed");
        for i in (1..v.len()).rev() {
            v.swap(i, rng.int(0, i as i32) as usize);
        }
    }
    out
}

/// One school as [`fit`] reads it.
pub(super) struct Rough<'a> {
    pub name: &'a str,
    pub real: bool,
    pub private: bool,
    /// What it reads on its own: its town's real school, its kind of town,
    /// or the size it has.
    pub size: f64,
}

/// One state's schools at their real sizes. What each would read on its own
/// (`Rough::size`) only gives the order: the smallest public school takes
/// the state's smallest real size and so on up. Private schools take theirs
/// from the country's private schools the same way. A real top program has
/// its own number; a private one, or one the census can't be matched to,
/// keeps the size it reads, 1,500 or more: that stands for the boys it draws
/// from far away.
pub(super) fn fit(code: &str, schools: &[Rough]) -> Vec<u32> {
    let real = of(code).filter(|s| !s.all.is_empty());
    let mut out: Vec<u32> = schools
        .iter()
        .map(|s| {
            let own = real.filter(|_| s.real && !s.private).and_then(|r| r.named(s.name));
            own.unwrap_or((s.size as u32).max(if s.real { 1500 } else { MIN_ENROLLMENT }))
        })
        .collect();
    for private in [false, true] {
        let mut order: Vec<usize> =
            (0..schools.len()).filter(|&i| !schools[i].real && schools[i].private == private).collect();
        order.sort_by(|&a, &b| schools[a].size.same_cmp(&schools[b].size).then(a.cmp(&b)));
        let n = order.len() as f64;
        for (rank, &i) in order.iter().enumerate() {
            let share = (rank as f64 + 0.5) / n;
            if private {
                let size = PRIVATE.0 * (PRIVATE.1 * super::finance::probit(share)).same_exp();
                out[i] = (size.round() as u32).max(MIN_ENROLLMENT);
            } else if let Some(r) = real {
                out[i] = r.at(share);
            }
        }
    }
    out
}

/// A file from when every state's schools were drawn at the same sizes:
/// each state's schools keep their order and take its real sizes. Their
/// boys, classes and names stay; the next classes of boys come by the new
/// sizes, and the next realignment reads them.
pub(crate) fn after_load(w: &mut super::World) {
    let mut by_state: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for (h, s) in w.high_schools.iter().enumerate() {
        by_state.entry(s.state).or_default().push(h);
    }
    for (state, ids) in by_state {
        let list: Vec<Rough> = ids
            .iter()
            .map(|&h| {
                let s = &w.high_schools[h];
                Rough { name: &s.name, real: s.real, private: s.private, size: f64::from(s.enrollment) }
            })
            .collect();
        let sizes = fit(&w.states[state].code, &list);
        for (h, n) in ids.into_iter().zip(sizes) {
            w.high_schools[h].enrollment = n;
        }
    }
}
