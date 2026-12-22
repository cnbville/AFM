//! Which starters a staff expects to lose, and what its class plan makes of
//! it (Cain's gap, 2026-12-22): a man drawn elsewhere frees part of his
//! place, a content one keeps his, and no staff ever holds a man's true
//! chance.

use super::legacy::seat;
use crate::player::{PlayingTime, Trait};
use crate::world::recruiting::{class_chances, class_outlook};
use crate::world::{Stage, World, stay_read, who_leaves};

/// Your program with these men and nobody else: (role, greed and ambition,
/// loyalty), each after one season, in October.
fn room(men: &[(PlayingTime, f64, f64)]) -> (World, usize, Vec<usize>) {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    w.programs[mine].roster.clear();
    let pool: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(men.len()).collect();
    assert_eq!(pool.len(), men.len());
    w.today = w.dates.fall_camp.add(60);
    for (&i, &(role, hunger, loyalty)) in pool.iter().zip(men) {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(mine);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(role);
        q.walk_on = false;
        q.cal.lean = 0.07 / 3.0;
        q.cal.lean_events = vec![(w.today, "a starter at fall camp", 0.07 / 3.0)];
        q.mood = 0.0;
        let t = &mut q.player.personality.traits;
        t.set(Trait::Greed, hunger);
        t.set(Trait::Ambition, hunger);
        t.set(Trait::Ego, hunger);
        t.set(Trait::Loyalty, loyalty);
        t.set(Trait::Adaptability, 10.0);
        w.programs[mine].roster.push(i);
    }
    (w, mine, pool)
}

const HUNGRY: (PlayingTime, f64, f64) = (PlayingTime::Starter, 20.0, 1.0);
const CONTENT: (PlayingTime, f64, f64) = (PlayingTime::Starter, 1.0, 20.0);

#[test]
fn a_class_plan_counts_the_starters_likely_to_leave() {
    let (mut w, mine, men) = room(&[HUNGRY, CONTENT]);
    let id = |w: &World, k: usize| w.people[men[k]].player.id;
    let back = |w: &World, k: usize| {
        let id = id(w, k);
        class_chances(w, mine).into_iter().find(|x| x.0 == id).expect("on the roster").1
    };
    assert_eq!((back(&w, 0), back(&w, 1)), (1.0, 1.0), "no read yet");
    let before = class_outlook(&w, mine).back;
    who_leaves::refresh(&mut w);
    let (hungry, content) = (back(&w, 0), back(&w, 1));
    assert!(hungry < content, "the man who wants more is less sure to be back: {hungry} against {content}");
    assert!(content < 1.0, "no starter is certain: {content}");
    let after = class_outlook(&w, mine).back;
    assert!((after - hungry - content).abs() < 1e-9 && after < before, "{before} then {after}");
}

#[test]
fn a_staff_never_holds_a_mans_true_chance() {
    let (mut w, _, men) = room(&[HUNGRY, CONTENT]);
    let truth: Vec<f64> = stay_read::starters(&w, w.year).into_iter().map(|x| x.1).collect();
    assert!(truth[0] > truth[1] + 0.1, "{truth:?}");
    who_leaves::refresh(&mut w);
    let seen: Vec<f64> = men.iter().map(|&i| w.leaves.of(w.people[i].player.id)).collect();
    assert!(seen[0] < truth[0] && seen[1] > truth[1], "each read is pulled to the usual man: {truth:?} read {seen:?}");
}

#[test]
fn the_read_stops_when_the_window_opens_and_is_saved() {
    let (mut w, mine, men) = room(&[HUNGRY]);
    let id = w.people[men[0]].player.id;
    w.today = w.dates.portal_open;
    let today = w.today;
    who_leaves::day(&mut w, today);
    assert_eq!(w.leaves.of(id), 0.0, "the men are deciding now");
    w.today = w.dates.portal_open.add(-8);
    let today = w.today;
    who_leaves::day(&mut w, today);
    let kept = w.leaves.of(id);
    assert!(kept > 0.0);
    let file = serde_json::to_string(&w.leaves).expect("saved");
    let back: who_leaves::Leaves = serde_json::from_str(&file).expect("read");
    assert_eq!(back.of(id).to_bits(), kept.to_bits());
    // His place is his own again once the window is behind him and he stayed.
    w.today = w.dates.portal_open.add(20);
    let c = class_chances(&w, mine);
    assert!(c.iter().any(|x| x.0 == id && x.1 > 0.9), "{c:?}");
}

#[test]
fn a_redshirt_may_leave_as_the_portal_draws_him() {
    let (w, mine, men) = room(&[(PlayingTime::Redshirt, 10.0, 10.0)]);
    let id = w.people[men[0]].player.id;
    let back = class_chances(&w, mine).into_iter().find(|x| x.0 == id).expect("on the roster").1;
    assert!(back < 0.9 && back > 0.4, "{back}");
}
