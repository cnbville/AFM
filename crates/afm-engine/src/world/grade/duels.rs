//! Who wins once the men across from him are taken out: a season's blocks,
//! man coverage and tackles solved everywhere at once, like a chess rating.
//! A man's edge depends on the edges of the men he met, and theirs on the
//! men they met. Blocks are won or lost and stand on the odds scale, where
//! winning 99 of 100 says more than winning 97; yards stay on a straight
//! line. Every level (the FBS, the FCS, everything below) has its own
//! middle, which the games between levels place; the FBS middle is 0 on
//! both sides.
//!
//! Every solve starts cold, so a board drawn in a loaded career is the
//! board the career would have drawn without the save.

use crate::same::Same;
use rayon::prelude::*;

/// Levels with a middle of their own: the FBS, the FCS, everything below.
pub const LEVELS: usize = 3;

/// All meetings of two men in a season: side a's man, side b's man (each by
/// his row in the side's list), how often they met and the sum of the
/// results.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    pub a: u32,
    pub b: u32,
    pub n: f64,
    pub sum: f64,
}

/// A man's result.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edge {
    pub edge: f64,
    /// His meetings (yards), or what is known of him (blocks): the sum over
    /// his meetings of `p × (1 − p)`, about 0.13 a pass block.
    pub known: f64,
    /// His level's middle.
    pub middle: f64,
}

/// A season's duels of one kind solved: the season's mean and both sides.
#[derive(Clone, Debug, Default)]
pub struct Solved {
    pub m: f64,
    pub a: Vec<Edge>,
    pub b: Vec<Edge>,
    /// How many rounds it took.
    pub rounds: usize,
}

/// When a board is solved, nothing moves by more than this any more.
pub const CLOSE: f64 = 1e-5;
const ROUNDS: usize = 20_000;
/// The least that has to be known of all a level's blocks together
/// (`Edge::known`) before they move its middle. A few men who lost every
/// block they had put it nowhere: the middle would run off for good and take
/// everyone they met along.
const LEVEL_KNOWN: f64 = 1.0;

/// One side's meetings, man by man.
struct Side {
    start: Vec<u32>,
    other: Vec<u32>,
    n: Vec<f64>,
    y: Vec<f64>,
    level: Vec<u8>,
    /// Which levels below the FBS have a man here.
    has: [bool; LEVELS],
    men: [f64; LEVELS],
}

impl Side {
    fn new(pairs: &[Pair], men: usize, level: &[u8], first: bool) -> Side {
        let me = |p: &Pair| if first { p.a as usize } else { p.b as usize };
        let mut start = vec![0u32; men + 1];
        for p in pairs {
            start[me(p) + 1] += 1;
        }
        for i in 0..men {
            start[i + 1] += start[i];
        }
        let mut at = start.clone();
        let k = pairs.len();
        let (mut other, mut n, mut y) = (vec![0u32; k], vec![0.0; k], vec![0.0; k]);
        for p in pairs {
            let slot = at[me(p)] as usize;
            at[me(p)] += 1;
            other[slot] = if first { p.b } else { p.a };
            n[slot] = p.n;
            y[slot] = p.sum;
        }
        let (mut has, mut count) = ([false; LEVELS], [0.0; LEVELS]);
        for i in 0..men {
            if start[i + 1] > start[i] {
                has[level[i] as usize] = true;
                count[level[i] as usize] += 1.0;
            }
        }
        Side { start, other, n, y, level: level.to_vec(), has, men: count }
    }

    fn men(&self) -> usize {
        self.level.len()
    }

    fn met(&self, i: usize) -> bool {
        self.start[i + 1] > self.start[i]
    }

    /// Every man's sum of `f(the other man's row, meetings, result)`, on all
    /// cores; each man's own sum runs in his pairs' order, so the answer is
    /// the same on any machine.
    fn sums(&self, f: impl Fn(usize, f64, f64) -> [f64; 2] + Sync) -> Vec<[f64; 2]> {
        (0..self.men())
            .into_par_iter()
            .with_min_len(256)
            .map(|i| {
                let mut t = [0.0; 2];
                for k in self.start[i] as usize..self.start[i + 1] as usize {
                    let v = f(self.other[k] as usize, self.n[k], self.y[k]);
                    t[0] += v[0];
                    t[1] += v[1];
                }
                t
            })
            .collect()
    }

    /// The sums of the men of one level (all of them without one), added in
    /// their order.
    fn total(&self, s: &[[f64; 2]], level: Option<usize>) -> [f64; 2] {
        let mut t = [0.0; 2];
        for (v, &l) in s.iter().zip(&self.level) {
            if level.is_none_or(|z| z == l as usize) {
                t[0] += v[0];
                t[1] += v[1];
            }
        }
        t
    }

    /// A whole level moved by `step`; its new middle, the plain average of
    /// its men's edges.
    fn shift(&self, edges: &mut [f64], z: usize, step: f64) -> f64 {
        let mut t = 0.0;
        for i in 0..self.men() {
            if self.level[i] as usize == z && self.met(i) {
                edges[i] += step;
                t += edges[i];
            }
        }
        t / self.men[z].max(1.0)
    }
}

/// `1 / (1 + e^(−x))`.
fn chance(x: f64) -> f64 {
    1.0 / (1.0 + (-x).same_exp())
}

/// Blocks, won or lost: the chance that a wins is
/// `1 / (1 + e^(−(m + a's edge − b's edge)))`. A man is pulled to his
/// level's middle by `1 / spread²`. `level_*` each man's level.
pub fn blocks(pairs: &[Pair], spread: [f64; 2], level_a: &[u8], level_b: &[u8], close: f64) -> Solved {
    if pairs.is_empty() {
        return Solved {
            a: vec![Edge::default(); level_a.len()],
            b: vec![Edge::default(); level_b.len()],
            ..Default::default()
        };
    }
    let sides = [Side::new(pairs, level_a.len(), level_a, true), Side::new(pairs, level_b.len(), level_b, false)];
    let all: f64 = pairs.iter().map(|p| p.n).sum();
    let won = (pairs.iter().map(|p| p.sum).sum::<f64>() / all).clamp(0.5 / all, 1.0 - 0.5 / all);
    let mut m = (won / (1.0 - won)).same_ln();
    let mut e = [vec![0.0; level_a.len()], vec![0.0; level_b.len()]];
    let mut mid = [[0.0; LEVELS]; 2];
    let pull = [1.0 / (spread[0] * spread[0]), 1.0 / (spread[1] * spread[1])];
    // Each man's (results over what was expected, what is known), seen from
    // his own side.
    let sums = |s: usize, m: f64, e: &[Vec<f64>; 2]| -> Vec<[f64; 2]> {
        let (mine, theirs) = (&e[s], &e[1 - s]);
        let side = &sides[s];
        let sign = if s == 0 { 1.0 } else { -1.0 };
        (0..side.men())
            .into_par_iter()
            .with_min_len(256)
            .map(|i| {
                let mut t = [0.0; 2];
                for k in side.start[i] as usize..side.start[i + 1] as usize {
                    let (n, y) = (side.n[k], side.y[k]);
                    let p = chance(m + sign * (mine[i] - theirs[side.other[k] as usize]));
                    t[0] += sign * (y - n * p);
                    t[1] += n * p * (1.0 - p);
                }
                t
            })
            .collect()
    };
    let mut rounds = 0;
    for round in 0..ROUNDS {
        rounds = round + 1;
        let mut far: f64 = 0.0;
        // Every man of one side a step to his own best fit, then the other
        // side.
        for s in 0..2 {
            let t = sums(s, m, &e);
            for (i, [g, q]) in t.into_iter().enumerate() {
                if !sides[s].met(i) {
                    continue;
                }
                let middle = mid[s][sides[s].level[i] as usize];
                let step = ((g - (e[s][i] - middle) * pull[s]) / (q + pull[s])).clamp(-1.0, 1.0);
                e[s][i] += step;
                far = far.max(step.abs());
            }
        }
        // The season's mean.
        let [g, q] = sides[0].total(&sums(0, m, &e), None);
        if q >= LEVEL_KNOWN {
            let step = g / q;
            m += step;
            far = far.max(step.abs());
        }
        // Every level below the FBS as one block: few games between levels
        // are enough to place it.
        for s in 0..2 {
            for z in 1..LEVELS {
                if !sides[s].has[z] {
                    continue;
                }
                let [g, q] = sides[s].total(&sums(s, m, &e), Some(z));
                if q < LEVEL_KNOWN {
                    continue;
                }
                let step = g / q;
                mid[s][z] = sides[s].shift(&mut e[s], z, step);
                far = far.max(step.abs());
            }
        }
        if far < close {
            break;
        }
    }
    let known = [sums(0, m, &e), sums(1, m, &e)];
    let side = |s: usize| {
        (0..sides[s].men())
            .map(|i| Edge { edge: e[s][i], known: known[s][i][1], middle: mid[s][sides[s].level[i] as usize] })
            .collect()
    };
    Solved { m, a: side(0), b: side(1), rounds }
}

/// Results in yards (man coverage, after contact):
/// `result = m + a's edge − b's edge`. A man is pulled to his level's middle
/// by `worth` meetings.
pub fn yards(pairs: &[Pair], worth: [f64; 2], level_a: &[u8], level_b: &[u8], close: f64) -> Solved {
    if pairs.is_empty() {
        return Solved {
            a: vec![Edge::default(); level_a.len()],
            b: vec![Edge::default(); level_b.len()],
            ..Default::default()
        };
    }
    let sides = [Side::new(pairs, level_a.len(), level_a, true), Side::new(pairs, level_b.len(), level_b, false)];
    let n: f64 = pairs.iter().map(|p| p.n).sum();
    let mut m = pairs.iter().map(|p| p.sum).sum::<f64>() / n;
    let mut e = [vec![0.0; level_a.len()], vec![0.0; level_b.len()]];
    let mut mid = [[0.0; LEVELS]; 2];
    let met: [Vec<f64>; 2] =
        [0, 1].map(|s: usize| sides[s].sums(|_, n, _| [n, 0.0]).into_iter().map(|t| t[0]).collect());
    // Each man's results left over once the season's mean and both edges are
    // taken off, seen from side a.
    let left = |s: usize, m: f64, e: &[Vec<f64>; 2]| -> Vec<[f64; 2]> {
        let (mine, theirs) = (&e[s], &e[1 - s]);
        let side = &sides[s];
        let sign = if s == 0 { 1.0 } else { -1.0 };
        (0..side.men())
            .into_par_iter()
            .with_min_len(256)
            .map(|i| {
                let mut t = [0.0; 2];
                for k in side.start[i] as usize..side.start[i + 1] as usize {
                    t[0] += side.y[k] - side.n[k] * (m + sign * (mine[i] - theirs[side.other[k] as usize]));
                    t[1] += side.n[k];
                }
                t
            })
            .collect()
    };
    let mut rounds = 0;
    for round in 0..ROUNDS {
        rounds = round + 1;
        let mut far: f64 = 0.0;
        for s in 0..2 {
            let theirs = &e[1 - s];
            let t = if s == 0 {
                sides[0].sums(|b, n, y| [y - n * (m - theirs[b]), 0.0])
            } else {
                sides[1].sums(|a, n, y| [n * (m + theirs[a]) - y, 0.0])
            };
            for (i, [t, _]) in t.into_iter().enumerate() {
                if !sides[s].met(i) {
                    continue;
                }
                let v = (t + worth[s] * mid[s][sides[s].level[i] as usize]) / (met[s][i] + worth[s]);
                far = far.max((v - e[s][i]).abs());
                e[s][i] = v;
            }
        }
        let [g, _] = sides[0].total(&left(0, m, &e), None);
        let step = g / n;
        m += step;
        far = far.max(step.abs());
        for z in 1..LEVELS {
            for s in 0..2 {
                if !sides[s].has[z] {
                    continue;
                }
                let [g, k] = sides[s].total(&left(s, m, &e), Some(z));
                let step = if s == 0 { g / k } else { -g / k };
                mid[s][z] = sides[s].shift(&mut e[s], z, step);
                far = far.max(step.abs());
            }
        }
        if far < close {
            break;
        }
    }
    let side = |s: usize| {
        (0..sides[s].men())
            .map(|i| Edge { edge: e[s][i], known: met[s][i], middle: mid[s][sides[s].level[i] as usize] })
            .collect()
    };
    Solved { m, a: side(0), b: side(1), rounds }
}

/// An edge as a rate: the pull toward his level's middle taken off again
/// (the grade pulls it by its own chances). `worth` the pull in meetings, or
/// `1 / spread²` for blocks. The typical FBS man still has to come off.
pub fn rate(e: &Edge, worth: f64) -> f64 {
    (e.edge * (e.known + worth) - e.middle * worth) / e.known.max(0.5)
}

/// One dropback for a quarterback's own pressures: how many of the rushers
/// somebody blocked should have come free against their best blockers, and
/// whether he was pressured.
#[derive(Clone, Copy, Debug)]
pub struct Dropback {
    pub passer: u32,
    pub pressured: bool,
    pub free: f64,
}

/// The chance of a rusher to beat his best blocker, from the solved pass
/// blocks.
pub fn comes_free(m: f64, blocker: f64, rusher: f64) -> f64 {
    chance(rusher - blocker - m)
}

/// A quarterback's own pressures: how often he is pressured once what his
/// line and the rush explain is taken out. The slope of the season's
/// pressures on the rushers who should have come free, and each passer's
/// measure (good is up) with his dropbacks, by his row.
pub fn own_pressures(dropbacks: &[Dropback], passers: usize) -> (f64, Vec<[f64; 2]>) {
    let mut out = vec![[0.0; 2]; passers];
    if dropbacks.is_empty() {
        return (0.0, out);
    }
    let k = dropbacks.len() as f64;
    let ms = dropbacks.iter().map(|d| d.free).sum::<f64>() / k;
    let mp = dropbacks.iter().filter(|d| d.pressured).count() as f64 / k;
    let (mut xy, mut xx) = (0.0, 0.0);
    for d in dropbacks {
        let x = d.free - ms;
        xy += x * (f64::from(u8::from(d.pressured)) - mp);
        xx += x * x;
    }
    let slope = if xx > 0.0 { xy / xx } else { 0.0 };
    for d in dropbacks {
        let t = &mut out[d.passer as usize];
        t[0] += f64::from(u8::from(d.pressured)) - slope * (d.free - ms);
        t[1] += 1.0;
    }
    for t in &mut out {
        if t[1] > 0.0 {
            t[0] = -t[0] / t[1];
        }
    }
    (slope, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Forty blockers against forty rushers, twenty blocks a pair, the
    /// better blockers winning more.
    fn season() -> Vec<Pair> {
        let won = |a: u32, b: u32| (17.0 + f64::from(a % 5) * 0.5 - f64::from(b % 7) * 0.5).round();
        (0..40).flat_map(|a| (0..40).map(move |b| Pair { a, b, n: 20.0, sum: won(a, b) })).collect()
    }

    /// Three men of a level nobody else on film plays at, each beaten on his
    /// only block (a full season had four such men on 25 December and lost
    /// every pass block to them).
    #[test]
    fn a_few_men_who_lost_every_block_spoil_nobody() {
        let spread = [0.8, 0.7];
        let plain = blocks(&season(), spread, &[0; 40], &[0; 40], CLOSE);
        let mut pairs = season();
        pairs.extend((0..3).map(|k| Pair { a: k, b: 40 + k, n: 1.0, sum: 1.0 }));
        pairs.sort_by_key(|p| (p.a, p.b));
        let mut level = vec![0; 40];
        level.extend([2; 3]);
        let with = blocks(&pairs, spread, &[0; 40], &level, CLOSE);
        assert!(with.rounds < 1000, "settles: {} rounds", with.rounds);
        assert!(with.a.iter().chain(&with.b).all(|e| e.edge.is_finite() && e.known > 0.0));
        for (x, y) in plain.a.iter().zip(&with.a).chain(plain.b.iter().zip(&with.b)) {
            assert!((x.edge - y.edge).abs() < 0.02, "{} and {}", x.edge, y.edge);
        }
        // The three are read as beaten men, not as hopeless ones.
        assert!(with.b[40..].iter().all(|e| e.edge < 0.0 && e.edge > -1.5));
    }

    /// The first game of a season in which nobody lost a block.
    #[test]
    fn a_day_without_a_lost_block_settles() {
        let pairs: Vec<Pair> = (0..5).map(|k| Pair { a: k, b: k, n: 6.0, sum: 6.0 }).collect();
        let s = blocks(&pairs, [0.8, 0.7], &[0; 5], &[0, 0, 0, 1, 1], CLOSE);
        assert!(s.m.is_finite() && s.a.iter().chain(&s.b).all(|e| e.edge.is_finite()));
    }
}
