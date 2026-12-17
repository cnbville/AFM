//! The database sweep (Find recruits): your personnel staff search a
//! profile database on a Monday for kids your staff doesn't know, which
//! costs one staffer his film Monday.

use std::collections::HashSet;

use super::assignments::college_world;
use crate::calendar::{Date, Weekday};
use crate::world::front_office::college as desk;
use crate::world::scouting::readers::{self, PERSONNEL};
use crate::world::scouting::sweep::{self, Criteria};
use crate::world::scouting::{Kind, dept};
use crate::world::{Stage, World};

fn monday_of(w: &World) -> Date {
    (0..7).map(|k| Date::ymd(w.dates.season, 9, 7).add(k)).find(|d| d.weekday() == Weekday::Mon).unwrap()
}

/// The world's kids with no stars, no file and no offer: nobody ranks them.
fn unranked(w: &mut World) {
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool) {
        p.stars = 0;
        p.camp_stars = 0;
    }
}

fn board(w: &World) -> HashSet<u32> {
    w.front_office.college.board.iter().map(|t| t.id).collect()
}

/// A question about the seat's own state, for the next class.
fn question(w: &World, st: u8) -> Criteria {
    Criteria { class: desk::next_class(w), state: Some(st), ..Default::default() }
}

#[test]
fn a_sweep_waits_for_monday_then_finds_the_kids_nobody_knows() {
    let (mut w, prog, st) = college_world();
    unranked(&mut w);
    let monday = monday_of(&w);
    w.today = monday.add(-4);
    let c = question(&w, st);
    let known_before: HashSet<u32> = {
        let b = board(&w);
        w.people.iter().filter(|p| sweep::known(&w, prog, p, &b)).map(|p| p.player.id).collect()
    };
    let said = sweep::ask(&mut w, c.clone()).unwrap();
    assert!(said.contains("whole film Monday"), "{said}");
    assert!(sweep::ask(&mut w, c.clone()).is_err(), "the same question twice");
    assert!(w.scouting.dept.swept.is_empty(), "nothing is found before Monday");
    // Monday morning: the sweep runs with the film.
    w.today = monday;
    dept::day(&mut w, monday);
    let done = w.scouting.dept.sweeps[0].done.clone().expect("the sweep ran on Monday");
    let staff = readers::personnel(&w, prog);
    let cap = sweep::names(&w, &c, &staff[(done.who - PERSONNEL) as usize]);
    assert!(done.found > 0, "the database listed kids nobody knew: {done:?}");
    assert_eq!(done.found as usize, (done.new as usize).min(cap), "he gets through his names, or all of them");
    assert_eq!(done.listed, done.had + done.new);
    assert_eq!(w.scouting.dept.swept.len(), done.found as usize);
    for &(id, d) in &w.scouting.dept.swept {
        let p = &w.people[crate::world::scouting::place(&w, id).unwrap()];
        assert!(c.matches(p), "every name fits the question");
        assert!(!known_before.contains(&id), "and nobody knew him");
        assert_eq!(d, monday);
        assert!(!w.scouting.dept.looks.get(&id).is_some_and(|v| !v.is_empty()), "no read of his play, no file");
    }
    // The staffer's Monday went to the sweep: none of his film that day.
    let his_tapes = w
        .scouting
        .dept
        .looks
        .values()
        .flatten()
        .filter(|l| l.who == done.who && l.date == monday && matches!(l.kind, Kind::HsFilm | Kind::CollegeFilm))
        .count();
    assert_eq!(his_tapes, 0, "he spent his Monday on the database");
    let mail = w.career.as_ref().unwrap().desk.mails.iter().any(|m| m.subject.contains("the database"));
    assert!(mail, "his note is in the inbox");
    // A second sweep of the same question finds new names, not the same ones.
    w.today = monday.add(1);
    sweep::ask(&mut w, c).unwrap();
    let next = monday.add(7);
    w.today = next;
    dept::day(&mut w, next);
    let again = w.scouting.dept.sweeps[1].done.clone().expect("the second ran");
    assert!(again.had >= done.had + done.found, "what the first found is known now");
}

#[test]
fn a_question_needs_a_position_or_a_state_and_a_database() {
    let (mut w, _, st) = college_world();
    let next = desk::next_class(&w);
    let none = Criteria { class: next, ..Default::default() };
    assert!(sweep::ask(&mut w, none).unwrap_err().contains("position or a state"));
    let far = Criteria { class: next + 5, state: Some(st), ..Default::default() };
    assert!(sweep::ask(&mut w, far).is_err(), "only the next three classes");
    let q = question(&w, st);
    let year = w.year;
    w.year = 2007;
    assert!(sweep::ask(&mut w, q.clone()).unwrap_err().contains("2008"), "no database before 2008");
    w.year = year;
    assert!(sweep::ask(&mut w, q).is_ok());
}

#[test]
fn only_three_sweeps_wait_at_once() {
    let (mut w, _, _) = college_world();
    let next = desk::next_class(&w);
    for k in 0..sweep::QUEUE_MAX {
        let c = Criteria { class: next, state: Some(k as u8), ..Default::default() };
        assert!(sweep::ask(&mut w, c).is_ok());
    }
    let c = Criteria { class: next, state: Some(9), ..Default::default() };
    assert!(sweep::ask(&mut w, c).unwrap_err().contains("waiting already"));
}

#[test]
fn a_sweep_costs_a_staffer_his_monday_and_a_sharper_eye_gets_through_more() {
    let (w, prog, st) = college_world();
    let staff = readers::personnel(&w, prog);
    let c = question(&w, st);
    let (lo, hi) = staff.iter().fold((f64::MAX, f64::MIN), |a, s| (a.0.min(s.judge), a.1.max(s.judge)));
    let n = |j: f64| {
        let mut s = staff[0].clone();
        s.judge = j;
        sweep::names(&w, &c, &s)
    };
    assert!(n(hi) >= n(lo));
    assert_eq!(n(10.0) + 1, n(11.0));
    // A state you gave an area recruiter gets further.
    let mut w2 = w;
    let coach = w2.programs[prog].head_coach.unwrap();
    dept::set_area(&mut w2, st, Some(coach));
    assert!(sweep::names(&w2, &c, &staff[0]) > sweep::names(&college_world().0, &c, &staff[0]));
    assert!(sweep::costs(&w2, prog) >= 1);
}

#[test]
fn the_question_reads_the_listed_size() {
    let (mut w, _, st) = college_world();
    let c = Criteria { ht: (Some(75.0), None), ..question(&w, st) };
    let kid = w
        .people
        .iter()
        .find(|p| p.stage == Stage::HighSchool && p.class_of == c.class && p.home_state == st as usize)
        .map(|p| p.player.id)
        .unwrap();
    let i = crate::world::scouting::place(&w, kid).unwrap();
    let (h, _) = crate::world::scouting::file::listed(&w.people[i].player);
    let tall = Criteria { ht: (Some(h as f32), None), ..c.clone() };
    let taller = Criteria { ht: (Some(h as f32 + 1.0), None), ..c };
    assert!(tall.matches(&w.people[i]));
    assert!(!taller.matches(&w.people[i]));
    assert!(tall.words(&w).contains("or taller"));
    w.people[i].stage = Stage::College;
    assert!(!tall.matches(&w.people[i]), "a kid who left high school is no sweep's");
}
