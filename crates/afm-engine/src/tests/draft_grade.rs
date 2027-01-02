//! The combined draft grade in the game (Cain's yes, 2026-12-25;
//! `world::grade`): Open development careers draft by it and no other
//! career does, a save from before takes it up after its next draft, and at
//! an NFL seat your own scouts' files read what a man's record says of him,
//! never his ratings, his ceilings or his potential.

use super::legacy::seat;
use crate::attributes::Attr;
use crate::positions::Position;
use crate::world::grade::{self, skills};
use crate::world::scouting::{file, readers};
use crate::world::{Stage, World};

#[test]
fn an_open_career_drafts_by_the_grade_and_a_standard_one_never() {
    let mut w = seat("college");
    assert!(!w.open_development() && !grade::on(&w));
    // A standard career's draft leaves it off.
    grade::draft_over(&mut w);
    assert!(!grade::on(&w));
    w.start_open_development();
    assert!(grade::on(&w));
}

#[test]
fn a_career_from_before_takes_the_grade_up_after_its_next_draft() {
    let mut w = seat("nfl");
    w.start_open_development();
    // The file of an open career from before the grade: no word of it.
    let mut old = serde_json::to_value(&w.options).unwrap();
    old.as_object_mut().unwrap().remove("observed_draft").expect("the switch is in the file");
    w.options = serde_json::from_value(old).unwrap();
    assert!(w.open_development() && !grade::on(&w));
    grade::draft_over(&mut w);
    assert!(grade::on(&w));
}

/// An NFL seat with one college junior on a campus, and his place.
fn a_prospect() -> (World, usize) {
    let mut w = seat("nfl");
    w.add_class_aged(21);
    let c = w.programs.iter().position(|p| p.division == crate::world::data::Division::FBS).unwrap();
    let year = w.year;
    let i = (0..w.people.len())
        .find(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].player.position == Position::EDGE)
        .expect("an edge");
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(c);
    q.class_of = year - 3;
    q.college_seasons = 3;
    w.programs[c].roster.push(i);
    (w, i)
}

/// All your staff's file says of his football and his body (who he is they
/// ask the people around him), and what your own eye makes out.
fn page(w: &World, i: usize) -> String {
    let staff = readers::seat_staff(w).expect("a staff of yours");
    let (who, looks, _) = readers::evidence(w, staff, w.people[i].player.id);
    let norms = readers::norms(w, staff, i);
    let f = file::read(w, i, &who, &looks, &norms, 10.0, Some(w.today));
    let hints: Vec<_> = file::hints(w, i, &who, &looks).into_iter().map(|h| h.0).collect();
    let eye: Vec<f64> = Attr::ALL.iter().map(|&a| skills::yours(w, i, a)).collect();
    format!("{:?} {:?} {:?} {:?} {hints:?} {eye:?}", f.now, f.ceiling, f.centres, f.medical)
}

#[test]
fn your_own_scouts_files_never_read_a_hidden_number() {
    let (mut w, i) = a_prospect();
    let other = |w: &World| {
        let mut p = w.people[i].player.clone();
        // His effort is no hidden number: whoever watches him sees it
        // (`file::shown_by_effort`, tests/nature.rs).
        for a in Attr::ALL.into_iter().filter(|&a| a != Attr::Motor) {
            p.attributes.set(a, 99.0 - p.attributes.get(a));
            p.ceilings.set(a, 99.0 - p.ceilings.get(a));
        }
        p.injury_proneness = 20.0 - p.injury_proneness;
        p.longevity = 20.0 - p.longevity;
        p.original_potential = 99.0 - p.original_potential;
        p
    };
    // A career without the grade: his file is a scout's look at the man.
    let was = page(&w, i);
    let him = w.people[i].player.clone();
    w.people[i].player = other(&w);
    assert_ne!(page(&w, i), was);
    w.people[i].player = him;
    // With it: another man with the same record has the same file.
    w.start_open_development();
    let was = page(&w, i);
    w.people[i].player = other(&w);
    assert_eq!(page(&w, i), was);
}

/// The film room's usual men ask about every starter in college on every
/// core at once: one reading has everybody in, and it says of each man what
/// reading him alone says.
#[test]
fn everybody_in_college_is_read_at_once() {
    use rayon::prelude::*;
    let (mut w, i) = a_prospect();
    let c = w.people[i].college;
    let more: Vec<usize> = (0..w.people.len()).filter(|&j| w.people[j].stage == Stage::HighSchool).take(300).collect();
    for &j in &more {
        let class_of = w.year - 2;
        let q = &mut w.people[j];
        (q.stage, q.college, q.class_of) = (Stage::College, c, class_of);
    }
    w.start_open_development();
    // Nobody reads any of them: the public hasn't got to them yet.
    for &j in &more {
        w.people[j].cal.draft_read = None;
    }
    let alone: Vec<[f64; crate::attributes::ATTRIBUTE_COUNT]> = more[..5]
        .iter()
        .map(|&j| {
            skills::forget(&w);
            skills::all_yours(&w, j)
        })
        .collect();
    skills::forget(&w);
    skills::yours(&w, more[0], Attr::Speed);
    assert!(skills::is_read(&w, more[0]) && !skills::is_read(&w, more[9]));
    // The second man brings in the rest, from any core.
    let all: Vec<_> = more.par_iter().map(|&j| skills::all_yours(&w, j)).collect();
    assert!(more.iter().all(|&j| skills::is_read(&w, j)));
    assert_eq!(all[..5], alone[..]);
    assert_eq!(all[0][Attr::Speed.index()], skills::yours(&w, more[0], Attr::Speed));
}

#[test]
fn every_position_has_lines_for_every_record() {
    let sets = skills::shipped();
    for set in ["book", "book, tested", "film", "film, tested"] {
        let all = sets.get(set).unwrap_or_else(|| panic!("no lines for {set}"));
        for pos in Position::ALL {
            let lines = all.get(&format!("{pos:?}")).unwrap_or_else(|| panic!("{set}: no lines for {pos:?}"));
            for name in Attr::ALL.iter().map(|a| format!("{a:?}")).chain([skills::NOW.into(), skills::LATER.into()]) {
                let l = lines.get(&name).unwrap_or_else(|| panic!("{set}, {pos:?}: no {name}"));
                assert!(l.start.is_finite() && l.miss >= 0.0, "{set}, {pos:?}, {name}");
            }
        }
    }
}
