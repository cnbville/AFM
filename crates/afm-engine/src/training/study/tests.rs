//! A summer class takes hours from a man's own football, as much as he lets
//! it; the men with a free summer gain what the others lose; and both kinds
//! of career feel it, on your team and on every other. On the tiny seat
//! worlds, so the quick check runs it.

use super::*;
use crate::attributes::Attr;
use crate::development::develop_season;
use crate::player::Trait;
use crate::rng::Rng;
use crate::tests::context_for;
use crate::tests::legacy::seat;
use crate::training::family_of;
use crate::world::classes::Going;
use crate::world::folk::Team;

/// Your college's men and another scholarship college's, on session `k`'s
/// first Monday.
fn summer(k: u8) -> (World, Date, [Vec<usize>; 2]) {
    let mut w = seat("scholarship");
    let monday = grades::session(w.year, k).0;
    w.today = monday;
    let Some(Team::College(j)) = Team::seat(&w) else { panic!("a college seat") };
    let paid = |c: usize| ncaa::aid(&w.programs[c], w.year - 1) == Aid::Athletic;
    let full = |c: &usize| *c != j && w.programs[*c].division == w.programs[j].division && paid(*c);
    let other = (0..w.programs.len()).filter(full).max_by_key(|&c| w.programs[c].roster.len()).unwrap();
    let teams = [w.programs[j].roster.clone(), w.programs[other].roster.clone()];
    (w, monday, teams)
}

/// Signs him up for the session `monday` is in, or for none, skipping
/// `skips` days that week.
fn sign(w: &mut World, i: usize, monday: Date, goes: bool, skips: u8) {
    let p = &mut w.people[i];
    p.cal.spring_ineligible = false;
    if let Some(t) = p.cal.term.as_mut() {
        t.nine = 0;
    }
    let sessions = if goes { 1 << grades::session_on(monday).unwrap() } else { 0 };
    let class = [(1u8 << skips) - 1, 0];
    let season = (monday.year() - 1) as i16;
    p.cal.going = Some(Going { season, kind: TermKind::Summer, monday, class, sessions, days: 5, ..Going::default() });
}

fn made(ethic: f64, habits: f64) -> Personality {
    let mut w = seat("scholarship");
    let mut p = w.people.swap_remove(0).player.personality;
    p.work_ethic = ethic;
    p.traits.set(Trait::Professionalism, habits);
    p
}

/// The usual man gives up a third of his own hours for a class he goes to,
/// a driven one less, one who does what's asked more; a second class at the
/// same time takes far more, and never all of it.
#[test]
fn a_class_takes_from_his_own_hours_as_far_as_he_lets_it() {
    let keeps = |p: &Personality, class: f64| squeeze(p, class).same_exp();
    let (usual, driven, coasts) = (made(11.0, 11.0), made(16.0, 14.0), made(6.0, 8.0));
    let one = [&driven, &usual, &coasts].map(|p| keeps(p, CLASS_WEEK));
    println!("own hours kept in class: driven {:.2}, usual {:.2}, coasts {:.2}", one[0], one[1], one[2]);
    assert!((0.62..0.73).contains(&one[1]) && one[0] > one[1] + 0.05 && one[2] < one[1] - 0.05, "{one:?}");
    assert!(keeps(&usual, 0.6 * CLASS_WEEK) > one[1] + 0.05, "a man who skips class has the time");
    let two = keeps(&usual, 2.0 * CLASS_WEEK);
    assert!(two < one[1] - 0.2 && two > 0.1, "{two}");
    assert_eq!(keeps(&usual, 0.0), 1.0);
}

/// Half a team in class: they lose, the rest gain, the level stays where it
/// was, and nobody is touched outside summer school. A cadet's summer isn't
/// his own.
#[test]
fn a_level_works_as_much_as_it_did() {
    let (mut w, monday, teams) = summer(0);
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::College).collect();
    for (k, &i) in men.iter().enumerate() {
        sign(&mut w, i, monday, k % 2 == 0, (k % 3) as u8);
    }
    let study = Study::read(&w, monday.add(2));
    let of = |w: &World, i: usize| study.of(&w.people[i], &w.programs);
    let mut levels = [(0.0_f64, 0.0_f64); 5];
    for (k, &i) in men.iter().enumerate() {
        let prog = &w.programs[w.people[i].college.unwrap()];
        let x = of(&w, i);
        if ncaa::aid(prog, w.year - 1) == Aid::Academy {
            assert_eq!(x, 0.0);
            continue;
        }
        // With none he gains what the usual man's classes take; in class he
        // stands below that, though a driven man may still beat his level.
        let free = -study.usual[crate::world::division_level(prog.division) as usize];
        assert!(free > 0.0 && if k % 2 == 1 { x == free } else { x < free }, "{x} {free}");
        let l = &mut levels[crate::world::division_level(prog.division) as usize];
        *l = (l.0 + x, l.1 + 1.0);
    }
    assert!(levels.iter().all(|l| l.0.abs() < 1e-6 * l.1.max(1.0)), "{levels:?}");
    // A standard career: the film and the field, never the weight room.
    let mut s = [1.0; FAMILIES];
    let i = *teams[0].iter().find(|&&i| of(&w, i) < 0.0).unwrap();
    study.charge(&w.people[i], &w.programs, &mut s);
    for (f, x) in s.iter().enumerate() {
        assert_eq!(*x < 1.0, prep::slows(f), "{s:?}");
    }
    assert!(s.iter().all(|x| *x > 0.8), "{s:?}");
    // Out of session nothing is his classes'.
    assert_eq!(Study::read(&w, grades::session(w.year, 1).1.add(4)), Study::default());
    // Short for the fall, he takes what he needs, on no record.
    let p = &mut w.people[i];
    (p.cal.going, p.cal.spring_ineligible) = (None, true);
    let t = p.cal.term.get_or_insert_default();
    (t.season, t.kind, t.short, t.total) = ((monday.year() - 1) as i16, TermKind::Spring, grades::SHORT_PACE, 40);
    let prog = &w.programs[w.people[i].college.unwrap()];
    assert!(class_hours(&w.people[i], prog, monday) >= CLASS_WEEK);
}

/// The same summer twice, half of each team in class the first time and the
/// other half the second: in class a man learns less, on your team and on
/// another, in a standard career and in an open one, and is as strong.
#[test]
fn a_summer_in_class_teaches_him_less_football() {
    for open in [false, true] {
        let run = |odd: usize| {
            let (mut w, first, teams) = summer(0);
            let all: Vec<usize> = teams.iter().flatten().copied().collect();
            if open {
                w.start_open_development();
            }
            // A year of growth for the summer's weeks to land.
            for (k, &i) in all.iter().enumerate() {
                let mut year = context_for(19);
                year.defer = true;
                develop_season(&mut w.people[i].player, &year, &mut Rng::new(format!("study{k}")));
            }
            let sum = |w: &World, i: usize, skill: bool| -> f64 {
                let p = &w.people[i].player;
                let mine = Attr::ALL.into_iter().filter(|&a| match skill {
                    true => prep::slows(family_of(a) as usize),
                    false => family_of(a) == crate::training::Family::Strength,
                });
                mine.map(|a| p.attributes.get(a)).sum()
            };
            let before: Vec<(f64, f64)> = all.iter().map(|&i| (sum(&w, i, true), sum(&w, i, false))).collect();
            let mut d = first;
            while grades::session_on(d).is_some() {
                w.today = d;
                for team in &teams {
                    for (k, &i) in team.iter().enumerate() {
                        sign(&mut w, i, d, k % 2 == odd, 0);
                    }
                }
                crate::training::week::monday(&mut w, d);
                d = d.add(7);
            }
            // What a team's staff has still to land.
            for &i in &all {
                crate::training::settle(&mut w.people[i].player, None, 7);
            }
            let after = |k: usize, i: usize| (sum(&w, i, true) - before[k].0, sum(&w, i, false) - before[k].1);
            let gains: Vec<(f64, f64)> = all.iter().enumerate().map(|(k, &i)| after(k, i)).collect();
            (gains, teams[0].len())
        };
        let (a, b) = (run(0), run(1));
        for (name, range) in [("yours", 0..a.1), ("another", a.1..a.0.len())] {
            let mut t = [0.0; 4];
            for k in range.clone() {
                let even = (k - range.start) % 2 == 0;
                let (class, none) = if even { (a.0[k], b.0[k]) } else { (b.0[k], a.0[k]) };
                for (x, y) in t.iter_mut().zip([class.0, none.0, class.1, none.1]) {
                    *x += y / range.len() as f64;
                }
            }
            println!(
                "open {open}, {name}: skill points in class {:.3}, without {:.3}; strength {:.3}, {:.3}",
                t[0], t[1], t[2], t[3]
            );
            assert!(t[0] < t[1], "open {open}, {name}: {t:?}");
            assert!((t[2] - t[3]).abs() < 0.05, "open {open}, {name}: {t:?}");
        }
    }
}
