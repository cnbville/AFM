//! Each state's schools have the sizes of its real ones
//! (`world/school_sizes.rs`).

use crate::world::data::STATES;
use crate::world::high_school::{HighSchool, MIN_ENROLLMENT};
use crate::world::{World, WorldOptions, geo, school_sizes};

fn schools() -> World {
    World::empty(WorldOptions { seed: 877, scale: 1.0, history_years: 0, start_year: 2030, ..Default::default() })
}

/// A state's generated public schools, smallest first.
fn public(w: &World, code: &str) -> Vec<u32> {
    let s = geo::state_index(code).expect("a state");
    let plain = |h: &&HighSchool| h.state == s && !h.real && !h.private;
    let mut n: Vec<u32> = w.high_schools.iter().filter(plain).map(|h| h.enrollment).collect();
    n.sort_unstable();
    n
}

#[test]
fn a_states_schools_are_its_real_sizes() {
    let w = schools();
    for r in STATES.iter() {
        let real = school_sizes::of(&r.code).expect("every state has real sizes");
        let n = public(&w, &r.code);
        // Each school has the size at its place in the state's list.
        for (k, &is) in n.iter().enumerate() {
            let want = real.at((k as f64 + 0.5) / n.len() as f64);
            assert_eq!(is, want, "{} school {k} of {}", r.code, n.len());
        }
    }
    // Texas has the country's smallest and biggest football schools side by
    // side (UIL 2024-26: 19% under 254 students, 22% at 2,275 or more).
    let tx = public(&w, "TX");
    let share = |f: &dyn Fn(u32) -> bool| tx.iter().filter(|&&n| f(n)).count() as f64 / tx.len() as f64;
    let (small, big) = (share(&|n| n < 254), share(&|n| n >= 2275));
    assert!((0.16..0.24).contains(&small) && (0.15..0.25).contains(&big), "{small:.3} {big:.3}");
    // A school in Allen is Allen's one school of nearly 7,000.
    assert!(w.high_schools.iter().any(|h| h.real && h.name == "Allen" && h.enrollment > 5000));
}

#[test]
fn an_older_file_takes_the_real_sizes_in_order() {
    let mut w = schools();
    let tx = geo::state_index("TX").expect("Texas");
    // As an older file drew them: one middle for every state.
    let mut order: Vec<usize> = Vec::new();
    for (k, h) in w.high_schools.iter_mut().enumerate() {
        h.enrollment = 300 + (k as u32 * 7919) % 1500;
        if h.state == tx && !h.real && !h.private {
            order.push(h.id);
        }
    }
    order.sort_by_key(|&h| (w.high_schools[h].enrollment, h));
    let named: Vec<String> = w.high_schools.iter().map(|h| h.name.clone()).collect();
    school_sizes::after_load(&mut w);
    let after: Vec<u32> = order.iter().map(|&h| w.high_schools[h].enrollment).collect();
    assert!(after.is_sorted(), "the smaller school stays the smaller one");
    assert_eq!(after, public(&schools(), "TX"), "the same sizes as a new world's");
    assert!(w.high_schools.iter().all(|h| h.enrollment >= MIN_ENROLLMENT));
    assert!(w.high_schools.iter().zip(&named).all(|(h, n)| h.name == *n));
}
