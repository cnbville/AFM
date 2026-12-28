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

/// Our own order for decimals (`afm_engine::same::Same`), known by its name.
trait Same {
    fn same_cmp(&self, o: &Self) -> std::cmp::Ordering;
}
impl Same for f64 {
    fn same_cmp(&self, o: &f64) -> std::cmp::Ordering {
        self.partial_cmp(o).unwrap()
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
    c.calm.sort_by(f64::same_cmp);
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
    v.sort_by(f64::same_cmp);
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
            v.sort_by(|a, b| b.same_cmp(a));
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
        v.sort_by(f64::same_cmp);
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

// Ties: two equal items, and the map's order says which comes first.

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Id(u32);

#[derive(Clone)]
struct Man {
    id: Id,
    state: u32,
    score: f64,
}

struct Row {
    who: Id,
    name: String,
    n: u32,
}

fn best_man(m: &HashMap<Id, f64>) -> Option<Id> {
    m.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(k, _)| *k) // BAD
}
fn best_by_key(m: &HashMap<Id, u32>) -> Option<Id> {
    m.iter().max_by_key(|(_, n)| **n).map(|(k, _)| *k) // BAD
}
fn sorted_by_score(m: &HashMap<Id, f64>) -> Vec<(Id, f64)> {
    let mut v: Vec<(Id, f64)> = m.iter().map(|(k, s)| (*k, *s)).collect();
    v.sort_by(|a, b| b.1.same_cmp(&a.1)); // BAD
    v
}
fn sorted_rows(m: &HashMap<Id, u32>) -> Vec<Row> {
    let mut v = Vec::new();
    for (k, n) in m {
        v.push(Row { who: *k, name: String::new(), n: *n });
    }
    v.sort_by_key(|r| std::cmp::Reverse(r.n)); // BAD
    v
}
fn sorted_by_half_the_key(m: &HashMap<(Id, u32), f64>) -> Vec<(Id, u32)> {
    let mut v: Vec<(Id, u32)> = m.keys().copied().collect();
    v.sort_by_key(|x| x.0); // BAD
    v
}
fn sorted_groups_by_score(men: &HashMap<Id, Man>) -> BTreeMap<u32, Vec<(f64, Id)>> {
    let mut by: BTreeMap<u32, Vec<(f64, Id)>> = BTreeMap::new();
    for (id, x) in men {
        by.entry(x.state).or_default().push((x.score, *id));
    }
    for v in by.values_mut() {
        v.sort_by(|a, b| b.0.same_cmp(&a.0)); // BAD
    }
    by
}
fn top(v: &mut Vec<(Id, f64)>) {
    v.sort_by(|a, b| b.1.same_cmp(&a.1));
}
fn sorted_in_a_helper(m: &HashMap<Id, f64>) -> Vec<(Id, f64)> {
    let mut v: Vec<(Id, f64)> = m.iter().map(|(k, s)| (*k, *s)).collect();
    top(&mut v); // BAD
    v
}
fn by_hand(m: &HashMap<Id, f64>) -> Option<Id> {
    let (mut who, mut best) = (None, 0.0);
    for (k, s) in m {
        if *s > best {
            best = *s;
            who = Some(*k); // BAD
        }
    }
    who
}
fn a_pair_by_hand(m: &HashMap<Id, f64>) -> Option<(f64, Id)> {
    let mut best: Option<(f64, Id)> = None;
    for (k, s) in m {
        if best.is_none_or(|(b, _)| *s > b) {
            best = Some((*s, *k)); // BAD
        }
    }
    best
}
fn the_first(m: &HashMap<Id, f64>) -> Option<Id> {
    m.iter().find(|(_, s)| **s > 0.5).map(|(k, _)| *k) // BAD
}
fn any_one(m: &HashSet<Id>) -> Option<Id> {
    m.iter().copied().next() // BAD
}
fn any_ten(m: &HashSet<Id>) -> Vec<Id> {
    m.iter().copied().take(10).collect() // BAD
}
fn returned(m: &HashMap<Id, f64>) -> Option<Id> {
    for (k, s) in m {
        if *s > 0.5 {
            return Some(*k); // BAD
        }
    }
    None
}
fn last_in(m: &HashMap<Id, Man>) -> HashMap<u32, Id> {
    let mut by = HashMap::new();
    for (k, x) in m {
        by.insert(x.state, *k); // BAD
    }
    by
}
fn any_past_three(m: &HashMap<Id, f64>, me: Id) -> Option<Id> {
    let (mut who, mut best) = (None, 0.0);
    for (k, s) in m {
        if k.0 > 3 {
            who = Some(*k); // BAD
        }
        if *k == me {
            continue;
        }
        if *s > best {
            best = *s;
            who = Some(*k); // BAD
        }
    }
    who
}
fn one_state_by_score(m: &HashMap<(u32, Id), f64>, state: u32) -> Vec<(f64, u32, Id)> {
    let mut v: Vec<(f64, u32, Id)> = m.iter().filter(|(k, _)| k.0 == state).map(|(k, s)| (*s, k.0, k.1)).collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1))); // BAD
    v
}
fn one_or_the_other(m: &HashMap<Id, (u32, f64)>) -> Option<Id> {
    m.iter() // BAD
        .map(|(k, x)| if x.0 > 3 { (x.1, k.0) } else { (x.1, x.0) })
        .max_by(|a, b| a.0.same_cmp(&b.0))
        .map(|x| Id(x.1))
}
fn no_reason_for_a_tie(m: &HashMap<Id, f64>) -> Option<Id> {
    // order-ok:
    m.keys().copied().next() // BAD
}
fn first_in_stays(m: &HashMap<Id, Man>) -> BTreeMap<u32, Id> {
    let mut by = BTreeMap::new();
    for (k, x) in m {
        by.entry(x.state).or_insert(*k); // BAD
    }
    by
}
fn collected_by_state(m: &HashMap<Id, Man>) -> BTreeMap<u32, Id> {
    m.iter().map(|(k, x)| (x.state, *k)).collect() // BAD
}
struct Rng(u32);
impl Rng {
    fn draw(&mut self) -> f64 {
        self.0 += 1;
        self.0 as f64
    }
}
fn dice(m: &mut HashMap<Id, f64>, rng: &mut Rng) {
    for x in m.values_mut() {
        *x = rng.draw(); // BAD
    }
}

// Ties that are settled.

fn best_with_a_key(m: &HashMap<Id, f64>) -> Option<Id> {
    m.iter().max_by(|a, b| a.1.same_cmp(b.1).then(b.0.cmp(a.0))).map(|(k, _)| *k)
}
fn best_with_a_tuple(m: &HashMap<Id, u32>) -> Option<Id> {
    m.iter().max_by_key(|(k, n)| (**n, std::cmp::Reverse(**k))).map(|(k, _)| *k)
}
fn best_by_names(m: &HashMap<Id, f64>) -> Option<Id> {
    m.iter().map(|(k, s)| (*s, k)).max_by(|(a, i), (b, j)| a.same_cmp(b).then_with(|| j.0.cmp(&i.0))).map(|x| *x.1)
}
fn sorted_with_a_key(m: &HashMap<Id, f64>) -> Vec<(Id, f64)> {
    let mut v: Vec<(Id, f64)> = m.iter().map(|(k, s)| (*k, *s)).collect();
    v.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}
fn rows_with_a_key(m: &HashMap<Id, u32>) -> Vec<Row> {
    let mut v = Vec::new();
    for (k, n) in m {
        v.push(Row { who: *k, name: String::new(), n: *n });
    }
    v.sort_by(|a, b| b.n.cmp(&a.n).then_with(|| a.who.cmp(&b.who)));
    v
}
fn both_halves(m: &HashMap<(Id, u32), f64>) -> Vec<(Id, u32)> {
    let mut v: Vec<(Id, u32)> = m.keys().copied().collect();
    v.sort_by_key(|&(a, b)| (b, a));
    v
}
fn all_of_it(m: &HashMap<Id, (u32, u32)>) -> Vec<(u32, u32)> {
    let mut v: Vec<(u32, u32)> = m.values().copied().collect();
    v.sort();
    v.sort_by(|a, b| b.cmp(a));
    v.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    v
}
fn men_by_id(m: &HashMap<Id, Man>) -> Vec<&Man> {
    let mut v: Vec<&Man> = m.values().filter(|x| x.score > 0.2).collect();
    v.sort_by(|a, b| b.score.same_cmp(&a.score).then(a.id.cmp(&b.id)));
    v
}
fn groups_with_a_key(men: &HashMap<Id, Man>) -> BTreeMap<u32, Vec<(f64, Id)>> {
    let mut by: BTreeMap<u32, Vec<(f64, Id)>> = BTreeMap::new();
    for (id, x) in men {
        by.entry(x.state).or_default().push((x.score, *id));
    }
    for v in by.values_mut() {
        v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    }
    by
}
fn by_hand_with_a_key(m: &HashMap<Id, f64>) -> Option<(f64, Id)> {
    let mut best: Option<(f64, Id)> = None;
    for (k, s) in m {
        if best.is_none_or(|(b, i)| *s > b || *s == b && *k < i) {
            best = Some((*s, *k));
        }
    }
    best
}
fn only_the_largest(m: &HashMap<Id, f64>) -> f64 {
    let mut best = 0.0;
    for s in m.values() {
        if *s > best {
            best = *s;
        }
        best = best.max(*s);
    }
    best
}
fn sorted_then_first(m: &HashSet<Id>) -> Option<Id> {
    let mut v: Vec<Id> = m.iter().copied().collect();
    v.sort_unstable();
    v.into_iter().next()
}
fn yes_or_no(m: &HashMap<Id, f64>) -> bool {
    for s in m.values() {
        if *s > 0.5 {
            return true;
        }
    }
    let mut seen = false;
    for s in m.values() {
        if *s < 0.1 {
            seen = true;
        }
    }
    seen
}
fn turned_round(m: &HashMap<Id, Man>) -> HashMap<Id, u32> {
    let mut by = HashMap::new();
    for (k, x) in m {
        by.insert(*k, x.state);
    }
    by
}
fn from_an_ordered_list(v: &mut Vec<(Id, f64)>) -> Option<Id> {
    v.sort_by(|a, b| b.1.same_cmp(&a.1));
    v.iter().max_by(|a, b| a.1.same_cmp(&b.1)).map(|x| x.0)
}
fn one_year(m: &HashMap<(u32, Id), f64>, year: u32) -> Vec<(Id, f64)> {
    let mut v: Vec<(Id, f64)> = m.iter().filter(|(k, _)| k.0 == year).map(|(k, s)| (k.1, *s)).collect();
    v.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}
fn the_one(m: &HashMap<Id, f64>, me: Id) -> Option<f64> {
    for (k, s) in m {
        if *k != me {
            continue;
        }
        return Some(*s);
    }
    m.iter().find(|(k, _)| **k == me).map(|(_, s)| *s)
}
fn each_man_once(m: &HashMap<Id, f64>, out: &mut [f64]) {
    let ids: Vec<Id> = m.iter().filter(|(_, s)| **s > 0.5).map(|(k, _)| *k).collect();
    for id in ids {
        out[id.0 as usize] = m[&id];
    }
}
fn files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().collect();
    v.sort_by_key(|e| e.path());
    v.into_iter().map(|e| e.path()).collect()
}
fn a_question_mark(m: &HashMap<Id, f64>, x: &[f64]) -> Option<u32> {
    let mut n = 0;
    for k in m.keys() {
        n += *x.get(k.0 as usize)? as u32;
    }
    Some(n)
}
fn a_reason_for_a_tie(m: &HashMap<Id, f64>) -> Option<Id> {
    // order-ok: the map holds one
    m.keys().copied().next()
}
fn its_own_dice(m: &mut HashMap<Id, f64>) {
    for (k, x) in m.iter_mut() {
        let mut rng = Rng(k.0);
        *x = rng.draw();
    }
}
fn collected_by_place(m: &HashMap<usize, f64>, men: &[Man]) -> HashMap<Id, f64> {
    m.iter().map(|(&i, s)| (men[i].id, *s)).collect()
}
fn collected_by_id(m: &HashMap<Id, Man>, year: u32) -> BTreeMap<(u32, Id), f64> {
    let mut n: BTreeMap<u32, u32> = BTreeMap::new();
    for x in m.values() {
        *n.entry(x.state).or_insert(0) += 1;
    }
    m.iter().map(|(k, x)| ((year, *k), x.score)).collect()
}
