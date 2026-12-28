//! HS1, the pool follows enrollment (`docs/design/high-school-differences.md`):
//! a school's football boys in a class come from its enrollment, a bigger
//! school drawing more boys but a smaller share of them.

use crate::same::Same;
use crate::world::high_school::{MIN_ENROLLMENT, POOL_BEND, pool_weight};
use crate::world::recruiting::boarding;
use crate::world::{Stage, World, WorldOptions};

/// A small world's schools with four classes in them, before any season.
fn schooled() -> World {
    let mut w =
        World::empty(WorldOptions { seed: 467, scale: 0.05, history_years: 0, start_year: 2030, ..Default::default() });
    for age in [17, 16, 15, 14] {
        w.add_class_aged(age);
    }
    w.rebuild_rosters();
    w
}

#[test]
fn a_bigger_school_draws_more_boys_but_a_smaller_share() {
    let mut last = 0.0;
    for e in [MIN_ENROLLMENT, 200, 400, 800, 1600, 3200] {
        let w = pool_weight(e);
        assert!(w > last, "{e}");
        last = w;
    }
    // The share of its boys who come out falls: a 200-student school's
    // weight per student is more than twice a 2,700-student school's.
    let share = |e: u32| pool_weight(e) / f64::from(e);
    assert!(share(200) > 2.0 * share(2700));
}

#[test]
fn every_school_is_big_enough_for_eleven() {
    let w =
        World::empty(WorldOptions { seed: 467, scale: 0.2, history_years: 0, start_year: 2030, ..Default::default() });
    assert!(w.high_schools.iter().all(|h| h.enrollment >= MIN_ENROLLMENT));
}

#[test]
fn a_schools_boys_follow_its_enrollment() {
    let w = schooled();
    let boys = |h: usize| w.high_schools[h].roster.iter().filter(|&&i| w.people[i].stage == Stage::HighSchool).count();
    // The boarding academy gets nobody from the draw: it recruits its classes.
    for h in w.high_schools.iter().filter(|h| boarding(h)) {
        assert_eq!(boys(h.id), 0, "{}", h.name);
    }
    // Inside each state, a school's boys go as its enrollment to the bend:
    // the slope of the log of its boys on the log of its enrollment, each
    // read against its state's mean.
    let (mut sxy, mut sxx) = (0.0, 0.0);
    for st in &w.states {
        let pts: Vec<(f64, f64)> = st
            .schools
            .iter()
            .filter(|&&h| !boarding(&w.high_schools[h]))
            .map(|&h| (f64::from(w.high_schools[h].enrollment).same_ln(), (boys(h) as f64 + 0.5).same_ln()))
            .collect();
        if pts.len() < 3 {
            continue;
        }
        let mx = pts.iter().map(|p| p.0).sum::<f64>() / pts.len() as f64;
        let my = pts.iter().map(|p| p.1).sum::<f64>() / pts.len() as f64;
        for (x, y) in pts {
            sxy += (x - mx) * (y - my);
            sxx += (x - mx) * (x - mx);
        }
    }
    let slope = sxy / sxx;
    assert!((slope - POOL_BEND).abs() < 0.1, "slope {slope:.3}");
    // A school averages about NFHS's 72 boys over four classes.
    let schools: Vec<usize> = (0..w.high_schools.len()).filter(|&h| !boarding(&w.high_schools[h])).collect();
    let mean = schools.iter().map(|&h| boys(h)).sum::<usize>() as f64 / schools.len() as f64;
    assert!((60.0..80.0).contains(&mean), "mean {mean:.1}");
    // The smallest quarter of schools fields more of its boys than the
    // biggest quarter: half again the share or more.
    let mut by_size = schools.clone();
    by_size.sort_by_key(|&h| w.high_schools[h].enrollment);
    let q = by_size.len() / 4;
    let share = |list: &[usize]| {
        list.iter().map(|&h| boys(h) as f64).sum::<f64>()
            / list.iter().map(|&h| f64::from(w.high_schools[h].enrollment)).sum::<f64>()
    };
    let (small, big) = (share(&by_size[..q]), share(&by_size[by_size.len() - q..]));
    assert!(small > 1.5 * big, "small {small:.3}, big {big:.3}");
}
