//! Life after a firing (college pass, piece 7c): the man who let you go
//! tells you himself and may speak for you, the staff you leave are people
//! who know you, the day you were fired is a big moment and not a line of
//! "while you were away", the days ahead are your job hunt's, and each
//! committee asks its own questions.

use super::legacy::seat;
use crate::calendar::Date;
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::decisions::{self, Source};
use crate::world::folk::scene::{self, Scene};
use crate::world::folk::{Team, dialogue, farewell};
use crate::world::front_office::{market, parting};
use crate::world::staff::{holder, leave, roads, take_job};
use crate::world::yours::{From, Weight};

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
    // Let go before a season together, nobody does.
    assert!(fired("college").career.unwrap().known.iter().all(|k| !k.mate));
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
    // Let go in December, that season played.
    w.today = Date::ymd(w.year, 12, 5);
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
    let mut w = seat("college");
    let meetings = |w: &World| w.calendar.all().filter(|e| e.rule == scene::CAL_RULE).count();
    assert!(meetings(&w) > 0, "the first weeks at a new job are set");
    let c = me(&w);
    leave(&mut w, c, "fired");
    assert!(market::hunt_days(&w).is_empty());
    // The old job's meetings are off the calendar with it.
    assert_eq!(meetings(&w), 0);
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

/// An offer is a letter with a last day. Only the best one on your table
/// stops the clock, on the day it comes and on its last day; the rest are
/// letters and lines on your list.
#[test]
fn an_offer_is_a_letter_with_a_last_day() {
    let mut w = fired("college");
    let a = other(&w, &[]);
    let b = other(&w, &[a]);
    let c = other(&w, &[a, b]);
    let offer = |w: &mut World, p: usize, r: Role, prestige: f64| {
        let e = Employer::College(p);
        if let Some(h) = holder(w, e, r) {
            leave(w, h, "fired");
        }
        market::offer(w, e, r, prestige, 0);
    };
    offer(&mut w, a, Role::HeadCoach, 0.5);
    offer(&mut w, b, Role::OffensiveCoordinator, 0.3);
    offer(&mut w, c, Role::HeadCoach, 0.8);
    let told = |w: &World, p: usize| {
        let n = &w.career.as_ref().unwrap().yours.news;
        n.iter().find(|n| n.key.starts_with("job:offer:") && n.team == Some(Team::College(p))).cloned().unwrap()
    };
    for (p, weight, from) in
        [(a, Weight::Stop, From::Boss), (b, Weight::Letter, From::Head), (c, Weight::Stop, From::Boss)]
    {
        let n = told(&w, p);
        let l = n.letter.clone().unwrap();
        assert!(n.weight == weight && l.from == from, "{}", n.text);
        let until = w.career.as_ref().unwrap().market.offers.iter().find(|o| o.employer == Employer::College(p));
        let until = crate::calendar::date_text(until.unwrap().until);
        assert!(l.body.iter().any(|x| x.contains(&until)), "his last day is in it: {:?}", l.body);
        assert!(l.body.iter().all(|x| !x.contains("they ") && !x.contains("They ")), "in his words: {:?}", l.body);
    }
    // One line a job on your list, each with its day; the best one alone
    // costs you something when it goes.
    let open = decisions::open(&w);
    let costs: Vec<(u64, bool)> = open
        .iter()
        .filter_map(|d| match d.source {
            Source::JobOffer(t) => Some((t, d.costs && d.by.is_some())),
            _ => None,
        })
        .collect();
    assert_eq!(costs.len(), 3);
    assert!(costs.iter().all(|x| x.1 == (x.0 == Team::College(c).key())), "{costs:?}");
    assert!(open.iter().all(|d| !matches!(d.source, Source::Posted(..)) || !d.what.contains("offers you")));
    // You turn the best one down: the next best is the one that costs.
    let k = w.career.as_ref().unwrap().market.offers.iter().position(|o| o.employer == Employer::College(c)).unwrap();
    market::decline(&mut w, k).unwrap();
    assert!(market::leads(&w, Employer::College(a)) && !market::leads(&w, Employer::College(b)));
    assert!(w.calendar.all().any(|e| e.rule == "Your career" && e.text.contains("offered you the head coach job")));
}
