//! HS2, the family picks his school at 14 (`docs/design/high-school-differences.md`):
//! football steers a few families' choice of school, so the best boys
//! bunch at the strong programs, the private powers among them.

use crate::same::Same;
use crate::world::recruiting::boarding;
use crate::world::school_choice::{OFF, ROOM_MIN, ROOM_SHARE, football_name};
use crate::world::{Stage, World, WorldOptions};

/// A small world's schools with four classes in them, before any season,
/// with or without the family's football choice.
fn schooled(seed: u32, scale: f64, choice: bool) -> World {
    OFF.with(|x| x.set(!choice));
    let mut w = World::empty(WorldOptions { seed, scale, history_years: 0, start_year: 2030, ..Default::default() });
    for age in [17, 16, 15, 14] {
        w.add_class_aged(age);
    }
    OFF.with(|x| x.set(false));
    w.rebuild_rosters();
    w
}

/// Each class's best 1% by hidden potential (the boys who grow into the
/// best recruits; tooling only): the share at a powerhouse and at a
/// private school, averaged over the classes.
fn top(w: &World) -> (f64, f64) {
    let classes: std::collections::BTreeSet<i32> =
        w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.class_of).collect();
    let k = classes.len() as f64;
    let (mut power, mut private) = (0.0, 0.0);
    for c in classes {
        let mut best: Vec<&crate::world::Person> =
            w.people.iter().filter(|p| p.stage == Stage::HighSchool && p.class_of == c).collect();
        best.sort_by(|a, b| b.player.original_potential.same_cmp(&a.player.original_potential));
        best.truncate(best.len() / 100);
        let share = |f: &dyn Fn(&crate::world::high_school::HighSchool) -> bool| {
            best.iter().filter(|p| f(&w.high_schools[p.hs])).count() as f64 / best.len() as f64 / k
        };
        power += share(&|h| h.is_powerhouse());
        private += share(&|h| h.private);
    }
    (power, private)
}

fn movers(w: &World) -> Vec<&crate::world::Person> {
    w.people.iter().filter(|p| p.notes.iter().any(|n| n.contains("for football"))).collect()
}

#[test]
fn the_best_boys_bunch_at_the_strong_schools() {
    let (seed, scale) = (473, 0.1);
    let off = schooled(seed, scale, false);
    let on = schooled(seed, scale, true);
    // The same boys either way: the choice draws on keys of its own.
    assert_eq!(off.people.len(), on.people.len());
    assert!(off.people.iter().zip(&on.people).all(|(a, b)| a.player.id == b.player.id && a.home_state == b.home_state));
    assert!(movers(&off).is_empty());
    let (a, b) = (top(&off), top(&on));
    assert!(b.0 > 1.5 * a.0, "the best 1% at a powerhouse: {:.3} to {:.3}", a.0, b.0);
    assert!(b.1 > a.1, "the best 1% at a private school: {:.3} to {:.3}", a.1, b.1);
    // A few move, all of them boys who look good at 13, never out of state
    // and never to a boarding academy (it recruits its own classes).
    let moved = movers(&on);
    let hs = on.people.iter().filter(|p| p.stage == Stage::HighSchool).count();
    let share = moved.len() as f64 / hs as f64;
    assert!(share > 0.005 && share < 0.05, "movers {share:.4}");
    for p in &moved {
        let to = &on.high_schools[p.hs];
        assert_eq!(to.state, p.home_state, "{}", p.name);
        assert!(!boarding(to), "{}", p.name);
    }
    let mean = |w: &World, list: &[&crate::world::Person]| {
        list.iter().map(|p| p.player.overall()).sum::<f64>() / list.len().max(1) as f64
            - w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.player.overall()).sum::<f64>()
                / hs as f64
    };
    assert!(mean(&on, &moved) > 3.0, "movers over their classes {:.1}", mean(&on, &moved));
    // No school takes more than its room over its class as drawn.
    let mut drawn = vec![0usize; on.high_schools.len()];
    let mut came = vec![0usize; on.high_schools.len()];
    for (p, q) in off.people.iter().zip(&on.people) {
        if p.class_of == q.class_of && p.stage == Stage::HighSchool {
            drawn[p.hs] += 1;
            if p.hs != q.hs {
                came[q.hs] += 1;
            }
        }
    }
    let classes = 4.0;
    for h in 0..drawn.len() {
        let most = classes * ROOM_MIN as f64 + ROOM_SHARE * drawn[h] as f64 + classes;
        assert!((came[h] as f64) <= most, "{}: {} came, {} drawn", on.high_schools[h].name, came[h], drawn[h]);
    }
    // A mover's school is stronger in football than the one he was drawn to.
    for (p, q) in off.people.iter().zip(&on.people) {
        if p.hs != q.hs {
            assert!(football_name(&on, q.hs) > football_name(&on, p.hs), "{}", q.name);
        }
    }
}
