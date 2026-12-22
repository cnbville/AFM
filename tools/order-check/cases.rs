//! What the order check must flag and what it must leave alone. `run.py`
//! reads this file first: every line marked `BAD` must be found and no other
//! line may be. Add a case here before changing a rule.
#![allow(dead_code, unused)]
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Default, Clone)]
struct Line {
    yards: f64,
    snaps: u32,
}

impl Line {
    fn add(&mut self, o: &Line) {
        self.yards += o.yards;
        self.snaps += o.snaps;
    }
    fn count(&mut self) {
        self.snaps += 1;
    }
}

impl std::ops::AddAssign for Line {
    fn add_assign(&mut self, o: Line) {
        self.yards += o.yards;
    }
}

struct Coach {
    ties: HashMap<u32, f64>,
    best: Vec<f64>,
    calm: Vec<f64>,
}

struct Lists {
    random: Vec<f64>,
    rows: Vec<f64>,
}

fn state(k: u32) -> usize {
    (k % 50) as usize
}

// The fault PR #1356 fixed, in the shapes it can take.

fn plain(m: &HashMap<u32, f64>) -> f64 {
    m.values().sum() // BAD
}
fn chain(c: &Coach) -> f64 {
    c.ties.iter().filter(|(k, _)| state(**k) == 3).map(|(_, v)| v * 0.3).sum::<f64>() // BAD
}
fn a_loop(m: &HashMap<u32, f64>) -> f64 {
    let mut t = 0.0;
    for v in m.values() {
        t += v; // BAD
    }
    t
}
fn whole_map(m: HashMap<u32, f64>) -> f64 {
    let mut t = 0.0;
    for (_, v) in m {
        t = t + v; // BAD
    }
    t
}
fn a_set(s: &HashSet<u32>, x: &[f64]) -> f64 {
    s.iter().map(|&i| x[i as usize]).sum() // BAD
}
fn folded(m: &HashMap<u32, f64>) -> (f64, f64) {
    m.values().fold((0.0, 0.0), |a, v| (a.0 + v, 1.0)) // BAD
}
fn folded_in_place(m: &HashMap<u32, f64>) -> f64 {
    m.values().fold(0.0, |mut a, v| {
        a += v; // BAD
        a
    })
}
fn reduced(m: &HashMap<u32, f64>) -> Option<f64> {
    m.values().copied().reduce(|a, b| a + b) // BAD
}
fn reduced_by_name(m: &HashMap<u32, f64>) -> f64 {
    m.values().copied().fold(0.0, std::ops::Add::add) // BAD
}
fn in_a_closure(m: &HashMap<u32, f64>) -> f64 {
    let mut t = 0.0;
    m.values().for_each(|v| t += v); // BAD
    t
}
fn while_dropping(m: &mut HashMap<u32, f64>) -> f64 {
    let mut t = 0.0;
    m.retain(|_, v| {
        t += *v; // BAD
        *v > 0.1
    });
    t
}
fn many_to_one(m: &HashMap<u32, f64>) -> [f64; 50] {
    let mut by = [0.0; 50];
    for (k, v) in m {
        by[state(*k)] += v; // BAD
    }
    by
}
fn many_to_one_map(m: &HashMap<(u32, u32), f64>) -> HashMap<u32, f64> {
    let mut by: HashMap<u32, f64> = HashMap::new();
    for (&(a, _), v) in m {
        *by.entry(a).or_default() += v; // BAD
    }
    by
}
fn through_a_name(m: &HashMap<u32, f64>) -> Vec<f64> {
    let mut by = vec![0.0; 50];
    for (k, v) in m {
        if let Some(t) = by.get_mut(state(*k)) {
            *t += v; // BAD
        }
        let t = &mut by[0];
        *t += v; // BAD
    }
    by
}
fn a_struct(m: &HashMap<u32, Line>) -> Line {
    let mut t = Line::default();
    for l in m.values() {
        t.yards += l.yards; // BAD
        t.snaps += l.snaps;
    }
    t
}
fn by_a_method(m: &HashMap<u32, Line>) -> Line {
    let mut t = Line::default();
    for l in m.values() {
        t.add(l); // BAD
        t.count();
    }
    t
}
fn by_an_operator(m: &HashMap<u32, Line>) -> Line {
    let mut t = Line::default();
    for l in m.values() {
        t += l.clone(); // BAD
    }
    t
}
fn a_list(m: &HashMap<u32, f64>) -> f64 {
    let v: Vec<f64> = m.values().copied().collect();
    v.iter().sum() // BAD
}
fn a_pushed_list(m: &HashMap<u32, f64>) -> f64 {
    let mut v = Vec::new();
    for (k, x) in m {
        if *k > 3 {
            v.push(*x);
        }
    }
    v.iter().map(|x| x * 0.5).sum::<f64>() // BAD
}
fn lists_by_group(m: &HashMap<u32, f64>) -> f64 {
    let mut by: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
    for (k, x) in m {
        by.entry(state(*k)).or_default().push(*x);
    }
    by.values().map(|v| v.iter().sum::<f64>()).fold(0.0, f64::max) // BAD
}
fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}
fn mean_of(v: impl Iterator<Item = f64>) -> f64 {
    let (n, t) = v.fold((0, 0.0), |(n, t), x| (n + 1, t + x));
    t / n as f64
}
fn by_a_helper(m: &HashMap<u32, f64>) -> f64 {
    let v: Vec<f64> = m.values().copied().collect();
    let a = mean(&v); // BAD
    a + mean_of(m.values().copied()) // BAD
}
fn handed_back(m: &HashMap<u32, f64>) -> Vec<f64> {
    m.values().copied().collect()
}
fn hidden(m: &HashMap<u32, f64>) -> impl Iterator<Item = f64> + '_ {
    m.values().copied()
}
fn from_a_helper(m: &HashMap<u32, f64>) -> f64 {
    let a: f64 = handed_back(m).iter().sum(); // BAD
    a + hidden(m).sum::<f64>() // BAD
}
fn in_a_field(m: &HashMap<u32, f64>) -> Coach {
    Coach { ties: m.clone(), best: m.values().copied().collect(), calm: m.values().copied().collect() }
}
fn from_a_field(c: &Coach) -> f64 {
    c.best.iter().sum() // BAD
}
fn calmed(c: &mut Coach) -> f64 {
    c.calm.sort_by(f64::total_cmp);
    c.calm.iter().sum()
}
fn its_neighbour(m: &HashMap<u32, f64>, mut rows: Vec<f64>) -> f64 {
    let l = Lists { random: m.values().copied().collect(), rows };
    l.rows.iter().sum::<f64>()
}
fn the_random_one(l: Lists) -> f64 {
    l.random.iter().sum::<f64>() // BAD
}
fn inside_an_ordered_loop(ms: &[HashMap<u32, f64>]) -> f64 {
    let mut t = 0.0;
    for m in ms {
        for v in m.values() {
            t += v; // BAD
        }
    }
    t
}
fn ordered_inside_a_random_one(m: &HashMap<u32, [f64; 3]>) -> [f64; 3] {
    let mut t = [0.0; 3];
    for v in m.values() {
        for i in 0..3 {
            t[i] += v[i]; // BAD
        }
        for (a, b) in t.iter_mut().zip(v) {
            *a += b; // BAD
        }
    }
    t
}

fn from_other_threads(r: std::sync::mpsc::Receiver<f64>) -> f64 {
    r.iter().sum() // BAD
}

// Right as they are.

fn whole_numbers(m: &HashMap<u32, u32>) -> f64 {
    let n: u32 = m.values().sum();
    let mut t = 0.0;
    for v in m.values() {
        t += *v as f64;
        t += 1.0;
        let half = if *v > 2 { 0.5 } else { 1.0 };
        t += half;
    }
    t + n as f64 + m.values().map(|v| *v as f64).sum::<f64>()
}
fn sorted_first(m: &HashMap<u32, f64>) -> f64 {
    let mut v: Vec<(&u32, &f64)> = m.iter().collect();
    v.sort_by_key(|(k, _)| **k);
    v.iter().map(|(_, x)| **x).sum()
}
fn put_in_order(v: &mut Vec<f64>) {
    v.sort_by(f64::total_cmp);
}
fn sorted_by_a_helper(m: &HashMap<u32, f64>) -> f64 {
    let mut v: Vec<f64> = m.values().copied().collect();
    put_in_order(&mut v);
    v.iter().sum()
}
fn best_ten(m: &HashMap<u32, f64>) -> Vec<f64> {
    let mut by: [Vec<f64>; 2] = Default::default();
    for (k, x) in m {
        by[(k % 2) as usize].push(*x);
    }
    by.iter_mut()
        .map(|v| {
            v.sort_by(|a, b| b.total_cmp(a));
            let top = &v[..v.len().min(10)];
            top.iter().sum::<f64>()
        })
        .collect()
}
fn sorted_groups(m: &HashMap<u32, f64>) -> f64 {
    let mut by: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
    for (k, x) in m {
        by.entry(state(*k)).or_default().push(*x);
    }
    for v in by.values_mut() {
        v.sort_by(f64::total_cmp);
    }
    by.values().map(|v| v.iter().sum::<f64>()).sum()
}
fn an_ordered_map(m: &BTreeMap<u32, f64>) -> f64 {
    m.values().sum()
}
fn into_an_ordered_map(m: &HashMap<u32, f64>) -> f64 {
    let b: BTreeMap<u32, f64> = m.iter().map(|(k, v)| (*k, *v)).collect();
    b.values().sum()
}
fn one_add_a_key(m: &HashMap<u32, f64>, out: &mut [f64], by: &mut HashMap<u32, f64>) {
    for (k, v) in m {
        out[*k as usize] += v;
        *by.entry(*k).or_default() += v;
        if let Some(t) = by.get_mut(k) {
            *t += v;
        }
    }
}
fn each_its_own(m: &mut HashMap<u32, f64>) {
    for v in m.values_mut() {
        *v += 0.1;
    }
    for (k, v) in m.iter_mut() {
        let mut t = 0.0;
        for i in 0..*k {
            t += 0.1 * i as f64;
        }
        *v = t;
    }
}
fn largest(m: &HashMap<u32, f64>) -> f64 {
    m.values().copied().fold(f64::MIN, f64::max)
}
fn largest_by_hand(m: &HashMap<u32, f64>) -> f64 {
    m.values().fold(0.0, |a: f64, v| a.max(v * 1.5))
}
fn looked_up(m: &HashMap<u32, f64>, order: &[u32]) -> f64 {
    order.iter().filter_map(|k| m.get(k)).sum()
}
fn a_sum_for_each(m: &HashMap<u32, Vec<f64>>) -> HashMap<u32, f64> {
    m.iter().map(|(k, v)| (*k, v.iter().sum::<f64>())).collect()
}
fn excused(m: &HashMap<u32, f64>) -> f64 {
    // order-ok: only printed to one decimal
    m.values().sum()
}
fn no_reason_given(m: &HashMap<u32, f64>) -> f64 {
    // order-ok:
    m.values().sum() // BAD
}
