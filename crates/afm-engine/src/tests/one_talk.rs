//! One talk with a man at a time (Cain 2026-12-10: "if i start a second
//! convo with the same person, the first should be wrapped up, it breaks
//! the immersion of the players/me being somewhere specific"): when a talk
//! begins, every other talk under way with someone in its room wraps up the
//! way a goodbye ends it, with what it came to kept (`wrap::for_new`,
//! `wrap::up`). A talk set for later, a talk with someone else and a room
//! of people are left alone. On the tiny seat worlds, so the quick check
//! runs it.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::world::coach::Role;
use crate::world::folk::building;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::office::sit;
use crate::world::folk::persona::talk::store;
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::talks::{self, Subject};
use crate::world::folk::{Team, bonds, check_in, reach, staffing};
use crate::world::{Stage, World, recruiting};

/// Puts `n` boys of a new class on your college roster at one position.
fn fill(w: &mut World, n: usize) -> Vec<u32> {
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
        q.bg.gpa = 1.8;
        q.cal.academic_sit = false;
        q.cal.fall_ineligible = false;
        q.cal.spring_ineligible = false;
        q.player.position = pos;
        w.programs[j].roster.push(i);
    }
    new.into_iter().map(|i| w.people[i].player.id).collect()
}

fn me(w: &World) -> usize {
    w.career.as_ref().unwrap().coach
}

/// A day of fall camp, with a week of bonds with you for every man.
fn camp(w: &mut World) -> Date {
    let d = w.dates.fall_camp.add(14).on_or_after(Weekday::Tue);
    bonds::week(w, d.on_or_before(Weekday::Mon));
    d
}

/// The first stop from `from` where someone has a moment: the clock
/// stands there and the moment is returned.
fn first_moment(w: &mut World, from: Date) -> building::Moment {
    for k in 0..60 {
        for s in 0..6 {
            let d = from.add(k);
            w.today = d;
            w.played = w.seat_zone().stops(d)[s] + 1;
            if let Some(m) = building::now(w).and_then(|h| h.moments.into_iter().next()) {
                return m;
            }
        }
    }
    panic!("no moment in 60 days");
}

fn says(w: &mut World, sid: u32) {
    let s = w.folk.scenes.iter_mut().find(|s| s.id == sid).unwrap();
    s.you("Coach", "How are you doing?");
}

fn scene_of(w: &World, id: u32) -> &Scene {
    w.folk.scenes.iter().find(|s| s.id == id).unwrap()
}

fn under_way(w: &World, id: u32) -> bool {
    let s = scene_of(w, id);
    s.opened && !s.done
}

fn wrapped(w: &World, id: u32) -> bool {
    let s = scene_of(w, id);
    s.done && s.outcome.first().is_some_and(|o| o.starts_with("You wrapped it up with"))
}

/// An assistant coach on your staff.
fn assistant(w: &World) -> usize {
    let team = Team::seat(w).unwrap();
    (0..w.coaches.len())
        .find(|&c| {
            w.coaches[c].job.is_some_and(|j| Team::from_employer(j.employer) == team && j.role != Role::HeadCoach)
        })
        .expect("an assistant on your staff")
}

#[test]
fn a_check_in_wraps_up_the_talk_in_your_office() {
    let mut w = seat("college");
    fill(&mut w, 40);
    let d = camp(&mut w);
    let m = first_moment(&mut w, d);
    let you = me(&w);
    // You sat down with him in your office and talked.
    let office = talks::start_talk(&mut w, m.id, Subject::Role).unwrap();
    scene::open(&mut w, office).unwrap();
    says(&mut w, office);
    let weeks = bonds::bond(&w, m.id, you).map_or(0, |b| b.extra());
    // Then you stop for him where you are: the check-in is held here, and
    // nothing ends before it begins.
    let sid = check_in::check_in(&mut w, m.id).unwrap();
    assert_ne!(sid, office, "a check-in is held where you are, not in your office");
    assert!(under_way(&w, office));
    scene::open(&mut w, sid).unwrap();
    // The office talk is over, with what it came to kept.
    assert!(wrapped(&w, office), "{:?}", scene_of(&w, office).outcome);
    assert!(scene_of(&w, office).outcome.iter().any(|o| o.contains(" left ")), "his mood landed");
    assert_eq!(bonds::bond(&w, m.id, you).map_or(0, |b| b.extra()), weeks + 1, "a sit-down's week of contact");
    assert!(store::open(&w, office).is_none());
    assert!(under_way(&w, sid) && talks::is_check_in(scene_of(&w, sid)));
}

#[test]
fn a_talk_from_his_page_wraps_up_a_check_in() {
    let mut w = seat("college");
    fill(&mut w, 40);
    let d = camp(&mut w);
    let m = first_moment(&mut w, d);
    let sid = check_in::check_in(&mut w, m.id).unwrap();
    scene::open(&mut w, sid).unwrap();
    says(&mut w, sid);
    let office = talks::start_talk(&mut w, m.id, Subject::Role).unwrap();
    assert_ne!(office, sid, "a talk from his page is in your office");
    scene::open(&mut w, office).unwrap();
    assert!(wrapped(&w, sid), "{:?}", scene_of(&w, sid).outcome);
    assert!(w.folk.checks.open.is_empty(), "the stop's check-in is over");
    assert_eq!(bonds::bond(&w, m.id, me(&w)).map(|b| b.half()), Some(true), "half a week, as a check-in");
    assert_eq!(scene_of(&w, office).place, "Your office in the football building");
    assert!(under_way(&w, office));
}

#[test]
fn a_talk_you_never_spoke_in_ends_with_nothing_landed() {
    let mut w = seat("college");
    fill(&mut w, 40);
    let d = camp(&mut w);
    let m = first_moment(&mut w, d);
    let sid = check_in::check_in(&mut w, m.id).unwrap();
    scene::open(&mut w, sid).unwrap();
    let office = talks::start_talk(&mut w, m.id, Subject::Role).unwrap();
    scene::open(&mut w, office).unwrap();
    let s = scene_of(&w, sid);
    assert!(s.done);
    assert!(s.outcome.iter().any(|o| o == "You moved on before you got to talk."), "{:?}", s.outcome);
    let b = bonds::bond(&w, m.id, me(&w)).unwrap();
    assert_eq!((b.extra(), b.half()), (0, false), "nothing landed");
}

#[test]
fn talk_again_is_the_same_talk() {
    let mut w = seat("college");
    let men = fill(&mut w, 2);
    let hours = talks::hours_left(&w);
    let sid = talks::start_talk(&mut w, men[0], Subject::Role).unwrap();
    scene::open(&mut w, sid).unwrap();
    says(&mut w, sid);
    assert_eq!(talks::start_talk(&mut w, men[0], Subject::Team), Ok(sid));
    assert!(under_way(&w, sid));
    assert!((hours - talks::hours_left(&w) - 1.0).abs() < 1e-4, "one talk, one hour");
}

#[test]
fn a_talk_with_someone_else_and_one_set_for_later_stay() {
    let mut w = seat("college");
    fill(&mut w, 40);
    let d = camp(&mut w);
    let m = first_moment(&mut w, d);
    let other = another_man(&w, m.id);
    // A talk with another man under way, and a one-on-one with him set for
    // tomorrow.
    let theirs = talks::start_talk(&mut w, other, Subject::Role).unwrap();
    scene::open(&mut w, theirs).unwrap();
    let mut s = Scene::new(Kind::OneOnOne, w.today.add(1), "One-on-one, tomorrow");
    s.a = u64::from(m.id);
    s.stops = false;
    let later = scene::add(&mut w, s);
    let sid = check_in::check_in(&mut w, m.id).unwrap();
    scene::open(&mut w, sid).unwrap();
    assert!(under_way(&w, theirs), "a talk with someone else goes on");
    let s = scene_of(&w, later);
    assert!(!s.opened && !s.done, "a talk set for later hasn't begun and stays");
}

/// Another man on your roster.
fn another_man(w: &World, not: u32) -> u32 {
    let team = Team::seat(w).unwrap();
    team.roster(w).into_iter().map(|i| w.people[i].player.id).find(|&id| id != not).unwrap()
}

#[test]
fn a_room_of_people_is_no_one_mans_talk() {
    let mut w = seat("college");
    let men = fill(&mut w, 2);
    let sid = talks::start_talk(&mut w, men[0], Subject::Role).unwrap();
    scene::open(&mut w, sid).unwrap();
    let team = talks::start_team_talk(&mut w).unwrap();
    scene::open(&mut w, team).unwrap();
    assert!(under_way(&w, sid), "a team talk doesn't end a one-on-one");
}

#[test]
fn a_second_sit_down_with_him_wraps_up_the_first() {
    let mut w = seat("college");
    let c = assistant(&w);
    let first = sit::start(&mut w, Them::Coach(c), None).unwrap();
    scene::open(&mut w, first).unwrap();
    let second = sit::start(&mut w, Them::Coach(c), None).unwrap();
    assert_ne!(first, second);
    assert!(under_way(&w, first));
    scene::open(&mut w, second).unwrap();
    assert!(wrapped(&w, first), "{:?}", scene_of(&w, first).outcome);
    assert!(store::open(&w, first).is_none());
    assert!(under_way(&w, second));
}

#[test]
fn a_meeting_that_holds_your_decision_keeps_it_for_you() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let c = assistant(&w);
    let firing = staffing::start_firing(&mut w, c).unwrap();
    scene::open(&mut w, firing).unwrap();
    let sid = sit::start(&mut w, Them::Coach(c), None).unwrap();
    scene::open(&mut w, sid).unwrap();
    let s = scene_of(&w, firing);
    assert!(s.done);
    assert!(s.outcome.first().is_some_and(|o| o.contains("is still your call")), "{:?}", s.outcome);
    assert!(w.coaches[c].job.is_some_and(|j| Team::from_employer(j.employer) == team), "he still works for you");
    assert!(under_way(&w, sid));
}

#[test]
fn a_message_to_a_recruit_wraps_up_your_call_with_him() {
    let mut w = seat("college");
    w.add_class_aged(17);
    let next = recruiting::next_class(&w);
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    w.people[i].class_of = next;
    let id = w.people[i].player.id;
    let call = reach::call(&mut w, id).unwrap();
    scene::open(&mut w, call).unwrap();
    let text = reach::message(&mut w, id).unwrap();
    assert!(under_way(&w, call));
    scene::open(&mut w, text).unwrap();
    // A recruit's talk ends by its own rule: nothing said, nothing added.
    let was = scene_of(&w, call);
    assert!(was.done && was.handed.as_deref() == Some("nobody"), "{:?}", was.outcome);
    assert!(was.outcome.iter().any(|o| o == "You listened and left it there."), "{:?}", was.outcome);
    assert!(under_way(&w, text));
}

#[test]
fn a_call_that_rings_already_open_wraps_up_the_talk_under_way() {
    let mut w = seat("college");
    let men = fill(&mut w, 2);
    let sid = talks::start_talk(&mut w, men[0], Subject::Role).unwrap();
    scene::open(&mut w, sid).unwrap();
    says(&mut w, sid);
    // As an agent's call back is made: open the moment it rings.
    let mut s = Scene::new(Kind::OneOnOne, w.today, "He calls");
    s.a = u64::from(men[0]);
    s.stops = false;
    s.place = "On the phone".into();
    s.opened = true;
    let call = scene::add(&mut w, s);
    assert!(wrapped(&w, sid), "{:?}", scene_of(&w, sid).outcome);
    assert!(under_way(&w, call));
}
