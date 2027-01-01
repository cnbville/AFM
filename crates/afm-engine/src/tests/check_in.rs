//! Mentoring day lane CD2 (`world/folk/check_in.rs`,
//! `docs/design/coach-day.md`, items 4 to 8): a check-in on a moment is a
//! short talk where you are at no talk hour, worth half a week of contact
//! once a man a week, a word on class once a term, men who drop by, and a
//! man you always walk past losing a little trust when no position coach
//! looks after him. On the tiny seat worlds,
//! so the quick check runs it.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::world::coach::Group;
use crate::world::folk::building::{self, Cause, Place};
use crate::world::folk::check_in;
use crate::world::folk::life::{Event, Happening};
use crate::world::folk::scene::{Kind, Scene};
use crate::world::folk::{Team, bonds, leave_it, talks};
use crate::world::{Stage, World};

/// Puts `n` boys of a new class on your college roster (as the building's
/// own tests do), all at one position, so they share a room.
fn fill(w: &mut World, n: usize) -> Vec<usize> {
    let Some(Team::College(j)) = Team::seat(w) else { panic!("a college seat") };
    let before = w.people.len();
    w.add_class_aged(19);
    let new: Vec<usize> = (before..w.people.len()).take(n).collect();
    let pos = w.people[new[0]].player.position;
    for &i in &new {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.college_seasons = 1;
        q.bg.gpa = 3.0;
        q.cal.academic_sit = false;
        q.cal.fall_ineligible = false;
        q.cal.spring_ineligible = false;
        q.player.position = pos;
        w.programs[j].roster.push(i);
    }
    new
}

/// The clock at your stop `s` of day `d`.
fn at_stop(w: &mut World, d: Date, s: usize) {
    w.today = d;
    w.played = w.seat_zone().stops(d)[s] + 1;
    assert_eq!(w.section(), s, "the clock at stop {s}");
}

fn me(w: &World) -> usize {
    w.career.as_ref().unwrap().coach
}

fn camp_day(w: &World) -> Date {
    w.dates.fall_camp.add(14).on_or_after(Weekday::Tue)
}

/// Bonds with you for every man (a Monday's week of them).
fn bond_up(w: &mut World, d: Date) {
    bonds::week(w, d.on_or_before(Weekday::Mon));
}

/// The first stop from `from` where someone has a moment: the clock stands
/// there and the moment is returned.
fn first_moment(w: &mut World, from: Date) -> building::Moment {
    for k in 0..60 {
        for s in 0..6 {
            at_stop(w, from.add(k), s);
            if let Some(m) = building::now(w).and_then(|h| h.moments.into_iter().next()) {
                return m;
            }
        }
    }
    panic!("no moment in 60 days");
}

fn says_something(w: &mut World, sid: u32) {
    let s = w.folk.scenes.iter_mut().find(|s| s.id == sid).unwrap();
    s.you("Coach", "How are you doing?");
}

#[test]
fn a_check_in_is_free_and_held_where_you_are() {
    let mut w = seat("college");
    let men = fill(&mut w, 40);
    let d = camp_day(&w);
    for &i in men.iter().take(12) {
        w.people[i].bg.gpa = 1.8;
    }
    bond_up(&mut w, d);
    let m = first_moment(&mut w, d);
    let hours = talks::hours_left(&w);
    let here = building::now(&w).unwrap();
    let sid = check_in::check_in(&mut w, m.id).expect("a check-in");
    assert_eq!(talks::hours_left(&w), hours, "a check-in costs no talk hour");
    let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
    assert!(talks::is_check_in(s) && s.kind == Kind::OneOnOne);
    let phone = matches!(here.place, Place::Home | Place::Phone | Place::Road | Place::Away);
    assert_eq!(s.place, if phone { "On the phone".to_string() } else { here.words.to_string() });
    // Asking again opens the same talk; the card shows you stopped.
    assert_eq!(check_in::check_in(&mut w, m.id), Ok(sid));
    assert!(building::now(&w).unwrap().moments.iter().any(|x| x.id == m.id && x.checked));
    // A man with no moment here can't be checked in on.
    let quiet =
        men.iter().map(|&i| w.people[i].player.id).find(|id| !here.moments.iter().any(|x| x.id == *id)).unwrap();
    assert!(check_in::check_in(&mut w, quiet).is_err());
}

#[test]
fn half_a_week_of_contact_once_a_man_a_week() {
    let mut w = seat("college");
    let men = fill(&mut w, 40);
    let d = camp_day(&w);
    for &i in men.iter().take(12) {
        w.people[i].bg.gpa = 1.8;
    }
    bond_up(&mut w, d);
    let m = first_moment(&mut w, d);
    let you = me(&w);
    let extra = |w: &World| bonds::bond(w, m.id, you).map_or((0, false), |b| (b.extra(), b.half()));
    assert_eq!(extra(&w), (0, false));
    let sid = check_in::check_in(&mut w, m.id).unwrap();
    says_something(&mut w, sid);
    check_in::leave(&mut w);
    assert!(w.folk.scenes.iter().find(|s| s.id == sid).unwrap().done);
    assert_eq!(extra(&w), (0, true), "a check-in is half a week");
    // The half week owed saves and loads.
    let b = *bonds::bond(&w, m.id, you).unwrap();
    let back: bonds::Bond = crate::save::from_bytes(&rmp_serde::to_vec_named(&b).unwrap()).unwrap();
    assert_eq!(back, b);
    assert!(w.folk.checks.open.is_empty());
    // A second one the same week counts nothing more.
    let mut s = Scene::new(Kind::OneOnOne, w.today, "Checking in");
    s.c |= talks::CHECK_IN;
    check_in::finished(&mut w, &mut s, m.id);
    assert_eq!(extra(&w), (0, true), "once a man a week");
    // A sit-down is still a full week.
    let other = men.iter().map(|&i| w.people[i].player.id).find(|&id| id != m.id).unwrap();
    talks::start_talk(&mut w, other, talks::Subject::Role).unwrap();
    let sid = w.folk.scenes.iter().rev().find(|s| s.a == other as u64).unwrap().id;
    crate::world::folk::scene::leave(&mut w, sid, |w, s| talks::finish_talk(w, s, other));
    assert_eq!(bonds::bond(&w, other, you).map(|b| (b.extra(), b.half())), Some((1, false)));
}

#[test]
fn a_check_in_you_never_spoke_in_counts_nothing() {
    let mut w = seat("college");
    let men = fill(&mut w, 40);
    let d = camp_day(&w);
    for &i in men.iter().take(12) {
        w.people[i].bg.gpa = 1.8;
    }
    bond_up(&mut w, d);
    let m = first_moment(&mut w, d);
    let sid = check_in::check_in(&mut w, m.id).unwrap();
    // The stop passes: the moment is gone.
    check_in::leave(&mut w);
    let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
    assert!(s.done);
    let b = bonds::bond(&w, m.id, me(&w)).unwrap();
    assert_eq!((b.extra(), b.half()), (0, false));
}

#[test]
fn a_check_in_is_being_there_for_a_hard_moment() {
    let mut w = seat("college");
    let men = fill(&mut w, 40);
    let d = camp_day(&w);
    bond_up(&mut w, d);
    // Whether a man shows it is his own openness and the people near him:
    // twelve of them, and the first one somebody notices.
    let hit: Vec<u32> = men[3..15].iter().map(|&i| w.people[i].player.id).collect();
    w.today = d;
    for &id in &hit {
        w.folk.life.events.push(Happening { id, event: Event::Death, date: d, told: false });
        bonds::life_event(&mut w, id, Event::Death);
        assert!(w.folk.bonds.waiting.iter().any(|x| x.id == id));
    }
    // Find a stop where a death shows, and stop for him.
    let mut found = None;
    'days: for k in 0..21 {
        for s in 0..6 {
            at_stop(&mut w, d.add(k), s);
            found = building::now(&w).unwrap().moments.iter().map(|m| m.id).find(|id| hit.contains(id));
            if found.is_some() {
                break 'days;
            }
        }
    }
    let id = found.expect("nobody noticed any of twelve men in three weeks");
    let before = bonds::close(&w, id, Some(me(&w)));
    let sid = check_in::check_in(&mut w, id).unwrap();
    says_something(&mut w, sid);
    check_in::leave(&mut w);
    assert!(!w.folk.bonds.waiting.iter().any(|x| x.id == id), "the hard moment is settled");
    assert!(bonds::close(&w, id, Some(me(&w))) > before, "being there moves the bond");
    // The talk opened on his life: the cause comes out by talking.
    assert_eq!(check_in::topic_of(Cause::Life(Event::Death)), talks::Subject::Life.into());
}

#[test]
fn your_word_on_class_once_a_term() {
    let mut w = seat("college");
    let men = fill(&mut w, 1);
    let i = men[0];
    let id = w.people[i].player.id;
    let year = camp_day(&w).year();
    // At college he goes to class more, and his level stays as it was.
    w.people[i].bg.gpa = 2.25;
    w.today = Date::ymd(year, 8, 2);
    assert!(!check_in::class_word(&mut w, id), "no class to go to in camp");
    w.today = Date::ymd(year, 10, 6);
    assert!(check_in::class_word(&mut w, id));
    let told = w.people[i].cal.going.and_then(|g| g.told).expect("he was told");
    assert_eq!((told.on, told.hard), (w.today, 0));
    assert_eq!(w.people[i].bg.gpa, 2.25);
    assert!(!check_in::class_word(&mut w, id), "once a term");
    // Next term it counts again.
    w.today = Date::ymd(year + 1, 2, 10);
    assert!(check_in::class_word(&mut w, id));
    // In high school the same: he is told, and his level stays as it was.
    w.people[i].stage = Stage::HighSchool;
    w.today = Date::ymd(year + 1, 7, 6);
    assert!(!check_in::class_word(&mut w, id), "no school in July");
    w.today = Date::ymd(year + 1, 10, 6);
    assert!(check_in::class_word(&mut w, id));
    let told = w.folk.school_told.get(&id).expect("he was told");
    assert_eq!((told.on, told.hard), (w.today, 0));
    assert_eq!(w.people[i].bg.gpa, 2.25);
}

#[test]
fn men_close_to_you_drop_by_your_office() {
    let mut w = seat("college");
    let men = fill(&mut w, 40);
    let d = Date::ymd(w.year, 10, 5).on_or_before(Weekday::Mon);
    bond_up(&mut w, d);
    let you = me(&w);
    let ids: Vec<u32> = men.iter().map(|&i| w.people[i].player.id).collect();
    let count = |w: &World, close: bool| {
        let mut n = 0;
        for k in 0..56 {
            let day = d.add(k);
            for &i in &men {
                let c = if close { 0.5 } else { 0.0 };
                if building::drop_by(w, i, day, c) {
                    n += 1;
                }
            }
        }
        n
    };
    assert_eq!(count(&w, false), 0, "a man with no bond with you doesn't drop by");
    let n = count(&w, true);
    // About 0.15 a week each at middling openness: 40 men over 8 weeks.
    assert!((15..=90).contains(&n), "{n} drop-bys");
    // On the stops, a drop-by is only where you have a door.
    for &id in &ids {
        if let Some(b) = w.folk.bonds.by.get_mut(&id).and_then(|v| v.iter_mut().find(|b| b.coach == you as u32)) {
            b.close = 0.6;
            b.trust = 0.9;
        }
    }
    let mut seen = 0;
    for k in 0..28 {
        for s in 0..6 {
            at_stop(&mut w, d.add(k), s);
            let h = building::now(&w).unwrap();
            for m in h.moments.iter().filter(|m| m.cause == Cause::DropBy) {
                seen += 1;
                assert!(h.place.door().is_some(), "a drop-by at {:?}", h.place);
                assert!(m.good && !m.hard);
            }
        }
    }
    assert!(seen > 0, "nobody dropped by in four weeks");
}

#[test]
fn a_man_you_always_walk_past_loses_trust_only_with_nobody_looking_after_him() {
    let mut w = seat("college");
    let men = fill(&mut w, 6);
    let his = leave_it::room_coach(&w, men[0]).expect("a coach over the room");
    w.coaches[his].ratings_mut().unwrap().relationships = 4.0;
    let d = Date::ymd(w.year, 10, 5).on_or_before(Weekday::Mon);
    bond_up(&mut w, d);
    let you = me(&w);
    for &i in &men {
        let id = w.people[i].player.id;
        w.people[i].trust_in = you as u32;
        w.people[i].trust = 0.6;
        if let Some(b) = w.folk.bonds.by.get_mut(&id).and_then(|v| v.iter_mut().find(|b| b.coach == you as u32)) {
            b.weeks = 30;
        }
    }
    let ids: Vec<u32> = men.iter().map(|&i| w.people[i].player.id).collect();
    assert!(men.iter().all(|&i| Group::of(w.people[i].player.position) == Group::of(w.people[men[0]].player.position)));
    // Counting began ten weeks ago; you stop for the first man every week.
    w.folk.checks.since = Some(d.add(-70));
    let mut monday = d;
    for _ in 0..12 {
        w.folk.checks.last.insert(ids[0], (monday.add(-3), 2));
        check_in::week(&mut w, monday);
        monday = monday.add(7);
    }
    assert!((w.people[men[0]].trust - 0.6).abs() < 1e-6, "the man you stop for keeps his trust");
    for &i in &men[1..] {
        let lost = 0.6 - w.people[i].trust;
        assert!(lost > 0.0, "walked past for weeks and nothing");
        assert!(lost <= check_in::WALKED_SEASON + 1e-6, "{lost} past the season's cap");
    }
    // A position coach who looks after them: nobody loses anything
    // (delegation step 2, Cain 2027-01-01).
    w.coaches[his].ratings_mut().unwrap().relationships = 15.0;
    let before: Vec<f32> = men.iter().map(|&i| w.people[i].trust).collect();
    w.folk.checks.last.insert(ids[0], (monday.add(-3), 2));
    check_in::week(&mut w, monday);
    assert!(men.iter().zip(&before).all(|(&i, &t)| (w.people[i].trust - t).abs() < 1e-6));
    // Nobody in his room got a stop: nothing is lost.
    let mut w2 = seat("college");
    let men2 = fill(&mut w2, 4);
    bond_up(&mut w2, d);
    w2.folk.checks.since = Some(d.add(-70));
    for &i in &men2 {
        w2.people[i].trust_in = me(&w2) as u32;
        w2.people[i].trust = 0.6;
    }
    check_in::week(&mut w2, d);
    assert!(men2.iter().all(|&i| (w2.people[i].trust - 0.6).abs() < 1e-6));
}
