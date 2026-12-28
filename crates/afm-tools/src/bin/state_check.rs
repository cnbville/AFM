//! Where the players come from, state by state (`world/state_share.rs`).
//!
//! `state_check [scale] [seed]`: a world's schools with four fresh classes
//! and no history: each state's share of the boys against the NFHS survey
//! (`data/real-world/hs_participation.csv`), boys a school, how good its
//! typical boy is, and its share of the class's best 2.2% and best 0.1% by
//! hidden potential (tooling only) against real Division I players and
//! draft picks; then each state's school sizes against its real ones
//! (`world/school_sizes.rs`). Scale 1 takes about half a minute on 4 cores.
//!
//! `state_check world <world file>`: the same on a built world, with the
//! home states of the men on its FBS and FCS rosters against the 2025 ones
//! (`data/real-world/college_home_states.csv`).

use afm_engine::same::Same;
use afm_engine::world::data::{Division, STATES};
use afm_engine::world::{Person, Stage, World, WorldOptions, geo, school_sizes, state_share};

const ROSTERS: &str = include_str!("../../../../data/real-world/college_home_states.csv");
const N: usize = 51;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "world") {
        let path = args.get(1).expect("a world file");
        let w = afm_engine::save::read_world(std::path::Path::new(path)).expect("the world loads");
        report(&w, true);
        return;
    }
    let scale: f64 = args.first().and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let seed: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(479);
    let mut w = World::empty(WorldOptions { seed, scale, history_years: 0, start_year: 2030, ..Default::default() });
    for age in [17, 16, 15, 14] {
        w.add_class_aged(age);
    }
    report(&w, false);
}

/// Each state's share of a count, in percent.
fn shares(n: &[f64]) -> Vec<f64> {
    let total: f64 = n.iter().sum::<f64>().max(1.0);
    n.iter().map(|x| 100.0 * x / total).collect()
}

fn report(w: &World, colleges: bool) {
    let boys: Vec<&Person> = w.people.iter().filter(|p| p.stage == Stage::HighSchool).collect();
    let mut here = vec![0.0; N];
    let mut sum = vec![0.0; N];
    let mut by_class: std::collections::BTreeMap<i32, Vec<(f64, usize)>> = Default::default();
    let mut at = vec![0u32; w.high_schools.len()];
    for p in &boys {
        let v = afm_engine::debug::original_potential(&p.player);
        here[p.home_state] += 1.0;
        sum[p.home_state] += v;
        at[p.hs] += 1;
        by_class.entry(p.class_of).or_default().push((v, p.home_state));
    }
    let at_school = at.clone();
    let (mut best, mut top) = (vec![0.0; N], vec![0.0; N]);
    for class in by_class.values_mut() {
        class.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        let k = |share: f64| ((class.len() as f64 * share).round() as usize).max(1);
        class[..k(0.022)].iter().for_each(|x| best[x.1] += 1.0);
        class[..k(0.001)].iter().for_each(|x| top[x.1] += 1.0);
    }
    let mut roster = vec![0.0; N];
    if colleges {
        for p in w.people.iter().filter(|p| p.stage == Stage::College) {
            if p.college.is_some_and(|c| matches!(w.programs[c].division, Division::FBS | Division::FCS)) {
                roster[p.home_state] += 1.0;
            }
        }
    }
    let mut real = vec![0.0; N];
    for line in ROSTERS.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        if let Some(s) = geo::state_index(c[0]) {
            real[s] = c[1].parse::<f64>().unwrap_or(0.0) + c[2].parse::<f64>().unwrap_or(0.0);
        }
    }
    let programs: f64 = STATES.iter().map(|r| f64::from(r.programs)).sum();
    let survey: f64 = STATES.iter().map(|r| f64::from(r.boys)).sum();
    let average = sum.iter().sum::<f64>() / boys.len().max(1) as f64;
    let men: f64 = roster.iter().sum();
    let (here_p, best_p, top_p, roster_p, real_p) =
        (shares(&here), shares(&best), shares(&top), shares(&roster), shares(&real));
    println!("{} boys at {} schools; {men:.0} men on FBS and FCS rosters", boys.len(), w.high_schools.len());
    println!(
        "state | boys %: world survey (by programs) | boys a school: world survey | potential over average | top 2.2% %: world, DI real | top 0.1% %: world, draft real | DI rosters %: world real ratio"
    );
    let mut order: Vec<&afm_engine::world::data::StateRow> = STATES.iter().collect();
    order.sort_by_key(|a| std::cmp::Reverse(a.boys));
    for r in order {
        let Some(s) = geo::state_index(&r.code) else { continue };
        println!(
            "{:5} | {:5.2} {:5.2} ({:5.2}) | {:4.0} {:4.0} | {:+5.1} | {:5.2} {:5.2} | {:5.2} {:5.2} | {:5.2} {:5.2} {:.2}",
            r.code,
            here_p[s],
            100.0 * f64::from(r.boys) / survey,
            100.0 * f64::from(r.programs) / programs,
            here[s] / w.states[s].schools.len().max(1) as f64,
            f64::from(r.boys) / f64::from(r.surveyed.max(1)),
            sum[s] / here[s].max(1.0) - average,
            best_p[s],
            real_p[s],
            top_p[s],
            100.0 * state_share::of(s).pros,
            roster_p[s],
            real_p[s],
            roster_p[s] / real_p[s].max(0.01),
        );
    }
    let off = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f64>() / 2.0;
    println!("best 2.2% against real DI players: {:.1} points in the wrong state", off(&best_p, &real_p));
    if colleges {
        println!("DI rosters against real: {:.1} points in the wrong state", off(&roster_p, &real_p));
    }
    println!(
        "students a school (public, not a named top program): world 10th 50th 90th mean, real | boys of ten who play at schools under 254, 254-1,314, 1,315 and more"
    );
    let mut order: Vec<&afm_engine::world::data::StateRow> = STATES.iter().collect();
    order.sort_by_key(|a| std::cmp::Reverse(a.boys));
    for r in order {
        let Some(s) = geo::state_index(&r.code) else { continue };
        let mut n: Vec<u32> = w.states[s]
            .schools
            .iter()
            .map(|&h| &w.high_schools[h])
            .filter(|h| !h.private && !h.real)
            .map(|h| h.enrollment)
            .collect();
        n.sort_unstable();
        let (Some(real), false) = (school_sizes::of(&r.code), n.is_empty()) else { continue };
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        let world: Vec<f64> = n.iter().map(|&x| f64::from(x)).collect();
        let steps: Vec<f64> = (0..200).map(|k| f64::from(real.at((f64::from(k) + 0.5) / 200.0))).collect();
        let share = |lo: u32, hi: u32| {
            let list: Vec<usize> = w.states[s]
                .schools
                .iter()
                .copied()
                .filter(|&h| (lo..hi).contains(&w.high_schools[h].enrollment))
                .collect();
            let boys: f64 = list.iter().map(|&h| f64::from(at_school[h])).sum();
            let students: f64 = list.iter().map(|&h| f64::from(w.high_schools[h].enrollment)).sum();
            if list.is_empty() { "   -".to_string() } else { format!("{:4.1}", 20.0 * boys / students) }
        };
        let q = |f: f64| n[((n.len() - 1) as f64 * f) as usize];
        println!(
            "{:5} | {:4} {:4} {:4} {:4.0} | {:4} {:4} {:4} {:4.0} | {} {} {}",
            r.code,
            q(0.1),
            q(0.5),
            q(0.9),
            mean(&world),
            real.at(0.1),
            real.at(0.5),
            real.at(0.9),
            mean(&steps),
            share(0, 254),
            share(254, 1315),
            share(1315, u32::MAX),
        );
    }
    at.sort_unstable();
    let q = |f: f64| at[((at.len() - 1) as f64 * f) as usize];
    println!(
        "boys a school at the 1st, 10th, 50th, 90th, 99th: {} {} {} {} {}; under 18: {:.1}% of schools",
        q(0.01),
        q(0.1),
        q(0.5),
        q(0.9),
        q(0.99),
        100.0 * at.iter().filter(|&&n| n < 18).count() as f64 / at.len().max(1) as f64
    );
}
