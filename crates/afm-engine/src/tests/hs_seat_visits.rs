//! A high school seat keeps its school's index in `Seat::program`, which is
//! no college's. Every read that means a college goes through
//! `Seat::college`, so the colleges' recruiting around a high school coach
//! runs on: an AI college's sit-down at the end of an official visit read
//! the recruit's wants through your talk's hand, which read the school's
//! index as a college's and ended the game on a visit weekend (DeSoto High,
//! Friday 4 September 2026). And an AI staff weighs a recruit's wants as
//! its own talk has them, never through your hand with him.

use super::legacy::you;
use crate::world::folk::persona::wants::WantKind;
use crate::world::folk::persona::{Them, talk::leverage, wanting};
use crate::world::folk::{case, reach};
use crate::world::seat::Job;
use crate::world::{Stage, World, WorldOptions, recruiting};

/// A tiny world with your career at its last high school (the index
/// furthest past the colleges'), and its seniors of the class signing next
/// holding three college offers each.
fn hs_world() -> (World, Vec<usize>) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let h = w.high_schools.len() - 1;
    w.start_career(&you(), Job::HighSchool(h), 7);
    assert_eq!(w.seat_school(), Some(h));
    assert_eq!(w.seat_college(), None, "a high school seat holds no college");
    w.add_class_aged(17);
    let next = recruiting::next_class(&w);
    let colleges: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].head_coach.is_some()).collect();
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(300).collect();
    for (k, &i) in kids.iter().enumerate() {
        w.people[i].class_of = next;
        w.people[i].cal.offers = (1..=3).map(|x| colleges[(k * 7 + x * 41) % colleges.len()]).collect();
    }
    (w, kids)
}

#[test]
fn colleges_recruit_around_a_high_school_seat() {
    let (mut w, kids) = hs_world();
    // Your talk's hand with a recruit is a college staff's: none here, and
    // his money weighs in full.
    for &i in &kids {
        let him = Them::Player(w.people[i].player.id);
        if w.people[i].hs == w.seat_school().unwrap() {
            continue;
        }
        assert!(leverage::read(&w, None, him).is_none(), "no college seat, no recruit's hand");
        assert_eq!(leverage::money_share(&w, him), 1.0);
        assert_eq!(wanting::raw(&w, him), wanting::own(&w, him));
    }
    // Every official visit's sit-down, with its promise, on a Friday.
    let mut d = w.today;
    while d.weekday() != crate::calendar::Weekday::Fri {
        d = d.add(1);
    }
    w.today = d;
    for &i in &kids {
        let j = w.people[i].cal.offers[0];
        reach::sit_downs(&mut w, &[(i, j, reach::SitDown::Official)], d);
        assert!(case::of(&w.people[i], j).is_some(), "the visit's sit-down is on his case");
    }
    // And the recruiting days around them: the calls, the visits, the
    // living rooms, through a fall and a winter.
    for k in 0..200 {
        let day = d.add(k);
        w.today = day;
        recruiting::recruiting_day(&mut w, day);
    }
}

/// With a college seat, your hand with a recruit you haven't offered weighs
/// his money down in your talk (leverage lane LV3), and only there: another
/// school's staff, which has offered him, weighs it in full.
#[test]
fn an_ai_staff_weighs_his_money_without_your_hand() {
    let mut w = super::legacy::seat("scholarship");
    let mine = w.seat_college().unwrap();
    w.add_class_aged(17);
    let next = recruiting::next_class(&w);
    let money = |v: &[(WantKind, f32)]| v.iter().filter(|x| x.0 == WantKind::Money).map(|x| x.1).sum::<f32>();
    let mut lower = 0;
    for i in (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(300).collect::<Vec<_>>() {
        w.people[i].class_of = next;
        assert!(!w.people[i].cal.offers.contains(&mine));
        let him = Them::Player(w.people[i].player.id);
        let (yours, theirs) = (money(&wanting::raw(&w, him)), money(&wanting::own(&w, him)));
        assert!(yours <= theirs + 1e-6, "your hand only ever weighs his money down");
        if yours + 1e-4 < theirs {
            lower += 1;
        }
    }
    assert!(lower > 0, "a recruit you haven't offered haggles less over money with you");
}
