//! The calm first month (`folk::calm`): the men who may leave are one page,
//! your staff takes what is theirs and tells you in a line, nobody loses
//! trust in you for waiting, and Full plays the month as it was.

use super::portal_day::{id, open_window, opening_day};
use crate::world::folk::Team;
use crate::world::folk::calm::{self, Pace};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::{World, portal_day};

/// The portal's opening day in your first week, with nine men who want out.
fn first_week(pace: Pace) -> (World, Vec<usize>) {
    let (mut w, _, _) = opening_day(9);
    w.folk.mine.since = Some(w.today.add(-3));
    calm::set(&mut w, pace);
    assert_eq!(calm::month(&w), pace == Pace::Calm);
    open_window(&mut w);
    let asked = portal_day::asked(&w);
    assert_eq!(asked.len(), 9, "all nine asked, whatever the switch says");
    (w, asked)
}

fn pages(w: &World) -> Vec<Scene> {
    w.folk.scenes.iter().filter(|s| calm::is_page(s) && !s.done).cloned().collect()
}

/// The talks about leaving that stop your day.
fn stopping(w: &World) -> usize {
    w.folk.scenes.iter().filter(|s| portal_day::is_asked(s) && s.stops && !s.done).count()
}

#[test]
fn nine_men_who_may_leave_are_one_page() {
    let (full, _) = first_week(Pace::Full);
    assert_eq!((stopping(&full), pages(&full).len()), (9, 0), "Full: a meeting a man, as before");
    let (w, asked) = first_week(Pace::Calm);
    assert_eq!(stopping(&w), 0, "Calm: none of them stops the day on his own");
    let page = pages(&w);
    assert_eq!(page.len(), 1);
    assert!(page[0].stops && page[0].date == w.today, "and the page does, the same day");
    let men = calm::men(&w, &page[0]);
    // Every man is on it, best first, and he decides on the day he would.
    assert_eq!(men.iter().map(|m| m.id).collect::<Vec<_>>(), asked.iter().map(|&i| id(&w, i)).collect::<Vec<_>>());
    assert!(men.iter().all(|m| m.asked.is_some() && !m.yours));
    let see = men.iter().filter(|m| m.see).count();
    assert_eq!(see, calm::SEE_YOURSELF, "six of them play; your staff would have you see five");
    assert!(men[..see].iter().all(|m| m.see), "the ones who mean most");
}

#[test]
fn you_see_two_let_one_go_and_the_coaches_have_the_rest() {
    let (mut w, asked) = first_week(Pace::Calm);
    let page = pages(&w)[0].id;
    let ids: Vec<u32> = asked.iter().map(|&i| id(&w, i)).collect();
    let trust: Vec<f32> = asked.iter().map(|&i| w.people[i].trust).collect();
    assert!(calm::decide(&mut w, page, &[ids[0]], &[ids[0]]).is_err(), "see him or let him go, not both");
    assert!(calm::decide(&mut w, page, &[u32::MAX], &[]).is_err(), "only men on the list");
    let say = calm::decide(&mut w, page, &ids[..2], &ids[8..]).unwrap();
    assert!(say.contains("You see 2 men yourself") && say.contains("The position coaches have 6 men"), "{say}");
    assert_eq!(stopping(&w), 2, "the two you picked stop the day");
    assert!(portal_day::talk_of(&w, ids[8]).is_none(), "the one you let go has no talk");
    assert!(calm::decide(&mut w, page, &[], &[]).is_err(), "a page is answered once");
    // Their coaches hold the other six on their days, and each is a line.
    let theirs: Vec<u32> = w.folk.scenes.iter().filter(|s| s.with_staff && !s.done).map(|s| s.id).collect();
    assert_eq!(theirs.len(), 6);
    for s in theirs {
        scene::hand(&mut w, s).unwrap();
    }
    assert_eq!(w.folk.calm.settled.len(), 6, "{:?}", w.folk.calm.settled);
    for (k, &i) in asked.iter().enumerate() {
        assert!(w.people[i].trust >= trust[k], "{} lost trust in you for waiting", w.people[i].name);
    }
}

#[test]
fn the_switch_turns_any_day() {
    let (mut w, _) = first_week(Pace::Calm);
    calm::set(&mut w, Pace::Full);
    assert_eq!((stopping(&w), pages(&w).len()), (9, 0), "each has his meeting with you again");
    calm::set(&mut w, Pace::Calm);
    assert_eq!((stopping(&w), pages(&w).len()), (0, 1));
}

#[test]
fn the_month_ends_and_the_wait_costs_again() {
    let (mut w, _) = first_week(Pace::Calm);
    let since = w.folk.mine.since.unwrap();
    assert_eq!(calm::last_day(&w), Some(since.add(calm::MONTH - 1)));
    assert_eq!(calm::waiting_cost(&w, 0.1), 0.0);
    w.today = since.add(calm::MONTH);
    assert!(!calm::month(&w));
    assert_eq!(calm::waiting_cost(&w, 0.1), 0.1);
    // A family's call after the month is yours, as it always was; in it, his
    // position coach's.
    for (day, staff) in [(0, true), (calm::MONTH, false)] {
        w.today = since.add(day);
        let mut s = Scene::new(Kind::ParentCall, w.today, "His family calls");
        s.team = Team::seat(&w);
        s.c = 0;
        let filed = scene::add_taken(&mut w, s);
        let s = w.folk.scenes.iter().find(|s| s.id == filed).unwrap();
        assert_eq!(s.with_staff, staff, "day {day}");
    }
}

#[test]
fn other_seats_have_no_calm_month() {
    let mut w = super::legacy::seat("nfl");
    w.folk.mine.since = Some(w.today);
    calm::set(&mut w, Pace::Calm);
    assert!(!calm::month(&w) && calm::last_day(&w).is_none());
}
