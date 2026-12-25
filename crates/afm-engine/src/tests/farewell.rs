//! Life after a firing (college pass, piece 7c): the man who let you go
//! tells you himself and may speak for you, the staff you leave are people
//! who know you, the day you were fired is a big moment and not a line of
//! "while you were away", the days ahead are your job hunt's, and each
//! committee asks its own questions.

use super::legacy::seat;
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::folk::scene::{self, Scene};
use crate::world::folk::{Team, dialogue, farewell};
use crate::world::front_office::{market, parting};
use crate::world::staff::{leave, roads, take_job};

fn me(w: &World) -> usize {
    market::me(w).unwrap()
}

fn talk(w: &World) -> Option<Scene> {
    w.folk.scenes.iter().find(|s| farewell::ours(s) && !s.done).cloned()
}

fn fired(level: &str) -> World {
    let mut w = seat(level);
    let c = me(&w);
    leave(&mut w, c, "fired");
    w
}

/// Another FBS program with a head coach.
fn other(w: &World, not: &[usize]) -> usize {
    (0..w.programs.len())
        .find(|p| w.programs[*p].division == Division::FBS && !not.contains(p) && w.programs[*p].head_coach.is_some())
        .unwrap()
}

#[test]
fn the_boss_who_lets_you_go_tells_you_himself() {
    for level in ["college", "nfl", "hs"] {
        let mut w = fired(level);
        let s = talk(&w).unwrap_or_else(|| panic!("a talk at {level}"));
        assert!(s.stops && s.date == w.today, "it stops the clock on the day: {level}");
        assert_ne!(s.team, Team::seat(&w), "he is your old boss, not a new one");
        // Everything you can ask, then you go.
        let s = scene::open(&mut w, s.id).unwrap();
        let codes: Vec<u32> = s.picks.iter().map(|p| p.code).collect();
        assert_eq!(codes, [111, 112, 113, 114, 115], "{level}");
        for code in [111, 112, 113] {
            let s = scene::answer(&mut w, s.id, code).unwrap();
            assert!(!s.done && s.picks.iter().all(|p| p.code != code), "you ask each thing once");
        }
        let s = scene::answer(&mut w, s.id, 114).unwrap();
        assert!(s.done && s.outcome.len() >= 4, "{:?}", s.outcome);
        assert!(w.career.as_ref().unwrap().desk.reveals.iter().any(|r| r.kind == "fired" && !r.news.is_empty()));
    }
    // Your own choice brings no such talk.
    let mut w = seat("college");
    roads::resign(&mut w).unwrap();
    assert!(talk(&w).is_none());
}

/// His word counts with every search for a year: a good one from a boss who
/// still trusted you, a bad one from a proud man you told off.
#[test]
fn what_he_says_about_you_reaches_the_searches() {
    let said = |trust: f32, code: u32| {
        let mut w = fired("college");
        w.career.as_mut().unwrap().market.last_out.as_mut().unwrap().trust = trust;
        let id = talk(&w).unwrap().id;
        scene::open(&mut w, id).unwrap();
        scene::answer(&mut w, id, code).unwrap();
        w
    };
    let good = said(0.9, 113);
    assert!(farewell::word(&good) > 0.0 && farewell::word_said(&good).unwrap().0);
    let none = said(0.0, 113);
    assert!(farewell::word(&none) == 0.0 && farewell::word_said(&none).is_none(), "a no costs nothing");
    // A new job ends the year of his word.
    let mut w = good;
    let q = other(&w, &[]);
    let hc = w.programs[q].head_coach.unwrap();
    leave(&mut w, hc, "retired");
    take_job(&mut w, Employer::College(q), Role::HeadCoach);
    assert_eq!(farewell::word(&w), 0.0);
    assert!(talk(&w).is_none(), "the old boss's door is closed");
}

#[test]
fn the_staff_you_leave_know_you() {
    let mut w = seat("college");
    let c = me(&w);
    let Some(Team::College(p)) = Team::seat(&w) else { panic!("a college seat") };
    // A season on the job with them.
    if let Some(j) = w.coaches[c].job.as_mut() {
        j.first = w.year;
    }
    let staff: Vec<usize> = w
        .coaches
        .iter()
        .filter(|k| {
            k.id != c && k.job.is_some_and(|j| j.employer == Employer::College(p) && j.first_season() <= w.year)
        })
        .map(|k| k.id)
        .collect();
    leave(&mut w, c, "fired");
    let known = &w.career.as_ref().unwrap().known;
    for id in &staff {
        assert!(known.iter().any(|k| k.coach == *id && k.mate), "{} coached with you", w.coaches[*id].name);
    }
    // An older save fills them in on load.
    w.career.as_mut().unwrap().known.retain(|k| !k.mate);
    market::known_after_load(&mut w);
    let known = &w.career.as_ref().unwrap().known;
    assert!(staff.iter().all(|id| known.iter().any(|k| k.coach == *id)));
}

/// Fired while the clock runs: the day is told by its own card, and the
/// "while you were away" page doesn't tell it again.
#[test]
fn the_firing_is_a_big_moment_not_something_you_missed() {
    let mut w = seat("college");
    let c = me(&w);
    let start = w.today;
    crate::world::clock::holiday_to_with(&mut w, start.add(6), &mut |w| {
        if w.today == start.add(2) && w.coaches[c].job.is_some() {
            leave(w, c, "fired");
        }
    });
    let desk = &w.career.as_ref().unwrap().desk;
    let r = desk.reveals.iter().find(|r| r.kind == "fired").expect("its own card");
    assert!(r.news.starts_with(parting::KEY));
    let told = desk.fresh_recap().map(|r| format!("{r:?}")).unwrap_or_default();
    assert!(!told.contains("You're out at"), "told twice: {told}");
}

#[test]
fn out_of_work_the_days_ahead_are_your_job_hunt() {
    let mut w = fired("college");
    assert!(market::hunt_days(&w).is_empty());
    // No team, no team's days: signing day and the portal stop nobody.
    for k in 1..400 {
        let d = w.today.add(k);
        let stop = w.morning_stop(d);
        assert!(stop.is_none(), "{d:?}: {stop:?}");
    }
    let q = other(&w, &[]);
    let on = w.today.add(9);
    dialogue::interview_set(&mut w, Employer::College(q), Role::HeadCoach, Some(on)).unwrap();
    let days = market::hunt_days(&w);
    assert!(days.iter().any(|d| d.0 > w.today && d.1.starts_with("Interview: ")), "{days:?}");
}

/// Six committees don't ask the same three things in the same order, and
/// each asks a man who was just let go about it.
#[test]
fn each_committee_asks_its_own_questions() {
    let mut w = fired("college");
    let mut orders: Vec<Vec<u32>> = Vec::new();
    let mut seen = Vec::new();
    for _ in 0..10 {
        let q = other(&w, &seen);
        seen.push(q);
        let on = w.today.add(9);
        dialogue::interview_set(&mut w, Employer::College(q), Role::HeadCoach, Some(on)).unwrap();
        let id = w.folk.scenes.last().unwrap().id;
        let mut s = scene::open(&mut w, id).unwrap();
        let mut order = Vec::new();
        while !s.done {
            assert!(!s.lines.last().unwrap().text.is_empty(), "a question in words");
            order.push(s.picks[0].code);
            s = scene::answer(&mut w, id, s.picks[0].code).unwrap();
        }
        assert_eq!(order.len(), 3, "three questions");
        assert!(order.contains(&941), "they ask why you were let go: {order:?}");
        assert!(!order.contains(&937), "in place of your record");
        orders.push(order);
    }
    orders.sort();
    orders.dedup();
    assert!(orders.len() >= 4, "ten schools, {} ways to ask: {orders:?}", orders.len());
}
