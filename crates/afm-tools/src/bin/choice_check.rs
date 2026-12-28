//! The family's school choice at 14 (high school differences lane HS2,
//! `docs/design/high-school-differences.md`): builds a world's schools
//! with four fresh classes and no history, once with every boy at the
//! school he was drawn to and once with his family's football choice, on
//! the same boys, and prints where each class's best boys go against the
//! ESPN 300 of the class of 2026 (`data/real-world/hs_top_recruits.json`:
//! 300 boys at 248 schools, 38 schools with two or more holding 90 of
//! them, at most 6 at one school, private by name 22%, 26% of the top
//! 100, against 15% of all teams). A class's best are its top 300 × scale
//! by hidden potential (the boys who grow into the real 300's place;
//! tooling only), averaged over the four classes.
//! Usage: choice_check [scale] [seed]   (scale 1 about two minutes on 4 cores)

use afm_engine::same::Same;
use afm_engine::world::school_choice::OFF;
use afm_engine::world::{Person, Stage, World, WorldOptions};
use std::collections::{BTreeSet, HashMap};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let seed: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(479);
    for choice in [false, true] {
        OFF.with(|x| x.set(!choice));
        let mut w =
            World::empty(WorldOptions { seed, scale, history_years: 0, start_year: 2030, ..Default::default() });
        for age in [17, 16, 15, 14] {
            w.add_class_aged(age);
        }
        report(&w, scale, choice);
    }
}

fn moved(p: &Person) -> bool {
    p.notes.iter().any(|n| n.contains("for football"))
}

fn report(w: &World, scale: f64, choice: bool) {
    let n = ((300.0 * scale).round() as usize).max(10);
    let hs: Vec<&Person> = w.people.iter().filter(|p| p.stage == Stage::HighSchool).collect();
    let classes: BTreeSet<i32> = hs.iter().map(|p| p.class_of).collect();
    let k = classes.len() as f64;
    let (mut schools, mut two, mut on_two, mut most, mut private, mut private100, mut top_moved) =
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for c in classes {
        let mut best: Vec<&Person> = hs.iter().copied().filter(|p| p.class_of == c).collect();
        best.sort_by(|a, b| {
            afm_engine::debug::original_potential(&b.player).same_cmp(&afm_engine::debug::original_potential(&a.player))
        });
        best.truncate(n);
        let mut at: HashMap<usize, usize> = HashMap::new();
        for p in &best {
            *at.entry(p.hs).or_default() += 1;
        }
        schools += at.len() as f64 / k;
        two += at.values().filter(|&&v| v >= 2).count() as f64 / k;
        on_two += at.values().filter(|&&v| v >= 2).sum::<usize>() as f64 / k;
        most += *at.values().max().unwrap_or(&0) as f64 / k;
        let priv_of = |list: &[&Person]| {
            list.iter().filter(|p| w.high_schools[p.hs].private).count() as f64 / list.len().max(1) as f64
        };
        private += priv_of(&best) / k;
        private100 += priv_of(&best[..(n / 3).max(1)]) / k;
        top_moved += best.iter().filter(|p| moved(p)).count() as f64 / best.len() as f64 / k;
    }
    let movers: Vec<&Person> = hs.iter().copied().filter(|p| moved(p)).collect();
    let family = movers.iter().filter(|p| p.notes.iter().any(|x| x.contains("moved into"))).count();
    let to_private = movers.iter().filter(|p| w.high_schools[p.hs].private).count();
    let private_schools = w.high_schools.iter().filter(|h| h.private).count() as f64 / w.high_schools.len() as f64;
    let private_boys = hs.iter().filter(|p| w.high_schools[p.hs].private).count() as f64 / hs.len() as f64;
    println!(
        "{}: top {n} a class, {} schools, {} boys",
        if choice { "With the family's choice" } else { "Where they were drawn" },
        w.high_schools.len(),
        hs.len()
    );
    println!(
        "  top {n}: at {schools:.1} schools; {two:.1} schools with two or more holding {on_two:.1}; most at one {most:.1}"
    );
    println!(
        "  private: top {n} {private:.3}, its top third {private100:.3}; all boys {private_boys:.3}, all schools {private_schools:.3}"
    );
    println!(
        "  moved for football: {:.4} of all boys ({} to private, {} family moves, {} public in town); {:.3} of the top {n}",
        movers.len() as f64 / hs.len() as f64,
        to_private,
        family,
        movers.len() - to_private - family,
        top_moved
    );
    // What the schools the families chose look like: boys at the powers
    // (prestige 0.75 or more) and the biggest rosters.
    let mut boys = vec![0usize; w.high_schools.len()];
    for p in &hs {
        boys[p.hs] += 1;
    }
    let powers: Vec<usize> = (0..boys.len()).filter(|&h| w.high_schools[h].is_powerhouse()).collect();
    let mean = |list: &[usize]| list.iter().map(|&h| boys[h]).sum::<usize>() as f64 / list.len().max(1) as f64;
    let mut sorted = boys.clone();
    sorted.sort_unstable();
    let at = |q: f64| sorted[((sorted.len() as f64 * q) as usize).min(sorted.len() - 1)];
    println!(
        "  boys a school over four classes: p50 {}, p90 {}, p99 {}, most {}; the {} powers {:.0} on average",
        at(0.5),
        at(0.9),
        at(0.99),
        sorted[sorted.len() - 1],
        powers.len(),
        mean(&powers)
    );
}
