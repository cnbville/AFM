//! Whom a staff expects to lose, and what its class plan makes of
//! it (Cain's gap, 2026-12-22): a man drawn elsewhere frees part of his
//! place, a content one keeps his, and no staff ever holds a man's true
//! chance.

use super::legacy::seat;
use crate::player::{PlayingTime, Trait};
use crate::positions::Position;
use crate::same::Same;
use crate::world::recruiting::{class_chances, class_outlook};
use crate::world::{Signed, Stage, World, recruiting, stay_read, who_leaves};

/// Your program with these men, the only ones in the FBS: (role, greed and
/// ambition, loyalty), each after one season, in October.
fn room(men: &[(PlayingTime, f64, f64)]) -> (World, usize, Vec<usize>) {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    super::rosters::clear_all(&mut w);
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
    let truth: Vec<f64> = stay_read::chances(&w, w.year).into_iter().filter_map(|x| x.1).collect();
    assert!(truth[0] > truth[1] + 0.1, "{truth:?}");
    who_leaves::refresh(&mut w);
    let seen: Vec<f64> = men.iter().map(|&i| w.leaves.read_of(w.people[i].player.id).unwrap()).collect();
    assert!(seen[0] < truth[0] && seen[1] > truth[1], "each read is pulled to the usual man: {truth:?} read {seen:?}");
}

#[test]
fn the_read_stops_when_the_window_opens_and_is_saved() {
    let (mut w, mine, men) = room(&[HUNGRY]);
    let id = w.people[men[0]].player.id;
    w.today = w.dates.portal_open;
    let today = w.today;
    who_leaves::day(&mut w, today);
    assert_eq!(w.leaves.read_of(id), None, "the men are deciding now");
    w.today = w.dates.portal_open.add(-8);
    let today = w.today;
    who_leaves::day(&mut w, today);
    let kept = w.leaves.read_of(id).unwrap();
    assert!(kept > 0.0);
    let file = serde_json::to_string(&w.leaves).expect("saved");
    let back: who_leaves::Leaves = serde_json::from_str(&file).expect("read");
    assert_eq!(back.read_of(id).unwrap().same_bits(), kept.same_bits());
    // His place is his own again once the window is behind him and he stayed.
    w.today = w.dates.portal_open.add(20);
    let c = class_chances(&w, mine);
    assert!(c.iter().any(|x| x.0 == id && x.1 > 0.9), "{c:?}");
}

/// A backup and a redshirt are read by what each is likely to do, as a
/// starter is.
#[test]
fn every_role_is_read_as_the_portal_draws_it() {
    let backup = (PlayingTime::Backup, 10.0, 10.0);
    let (mut w, mine, men) = room(&[backup, backup, (PlayingTime::Redshirt, 10.0, 10.0)]);
    let back = |w: &World, k: usize| {
        let id = w.people[men[k]].player.id;
        class_chances(w, mine).into_iter().find(|x| x.0 == id).expect("on the roster").1
    };
    // With no read, his role's own rate: neither is sure to be back.
    assert_eq!(back(&w, 0), back(&w, 1));
    assert!(back(&w, 2) < 0.9 && back(&w, 2) > 0.4, "{}", back(&w, 2));
    // One has every reason to go by October, the other none.
    w.people[men[0]].cal.lean = 0.2;
    w.people[men[1]].cal.lean = 0.01;
    w.people[men[2]].cal.lean = 0.02;
    who_leaves::refresh(&mut w);
    assert!(back(&w, 0) < back(&w, 1), "{} against {}", back(&w, 0), back(&w, 1));
}

/// In the summer nobody has played this year's role yet: each man counts at
/// what the role today's chart gives him lost last winter, whatever he was
/// last season, this summer's arrival too.
#[test]
fn a_summer_read_goes_by_the_season_to_come() {
    let (mut w, mine, men) = room(&[(PlayingTime::Backup, 10.0, 10.0); 13]);
    men.iter().for_each(|&i| w.people[i].player.position = Position::WR);
    who_leaves::refresh(&mut w);
    let id = |w: &World, i: usize| w.people[i].player.id;
    let winter = men.iter().map(|&i| w.leaves.read_of(id(&w, i)).unwrap()).sum::<f64>() / 13.0;
    assert!(winter > 0.01, "{winter}");
    // The last one is on his way from high school.
    w.today = w.dates.fall_camp.add(-30);
    let (new, today) = (men[12], w.today);
    let q = &mut w.people[new];
    (q.stage, q.college, q.college_seasons, q.last_role) = (Stage::HighSchool, None, 0, None);
    q.cal.signed = Some(Signed {
        program: mine,
        walk_on: false,
        date: today,
        early_enrollee: false,
        flipped: false,
        committed: None,
    });
    w.programs[mine].roster.retain(|&i| i != new);
    w.kept.note_signed(new, mine);
    who_leaves::refresh(&mut w);
    let roles = recruiting::roles_ahead(&w, Some(mine));
    assert!(roles.iter().any(|x| x.0 == new), "the arrival is on the chart: {roles:?}");
    let mut backups = 0;
    for &(i, _, role) in &roles {
        let read = w.leaves.read_of(id(&w, i)).unwrap();
        if role == PlayingTime::Backup {
            backups += 1;
            assert!((read - winter).abs() < 0.01, "a backup to come: {read} against {winter}");
        } else {
            assert_eq!(read, 0.0, "no {role:?} was here last winter to go by");
        }
    }
    assert!(backups > 0 && backups < roles.len(), "{roles:?}");
}
