//! Mentoring day lane CD1 (`world/folk/building.rs`,
//! `docs/design/coach-day.md`, items 1 to 3): each stop puts you at the
//! place your seat's real day has you, and the moments come only from what
//! is true, told as a sign by whoever near him notices. On the tiny seat
//! worlds, so the quick check runs it.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::world::folk::Team;
use crate::world::folk::building::{self, Cause, Eye, Place};
use crate::world::folk::life::{Event, Happening};
use crate::world::{Stage, World};

/// Puts `n` boys of a new class on your college roster (the seat worlds
/// have no players), with a middling GPA so school stays quiet.
fn fill(w: &mut World, n: usize) -> Vec<usize> {
    let Some(Team::College(j)) = Team::seat(w) else { panic!("a college seat") };
    let before = w.people.len();
    w.add_class_aged(19);
    let new: Vec<usize> = (before..w.people.len()).take(n).collect();
    for &i in &new {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.college_seasons = 1;
        q.bg.gpa = 3.0;
        q.cal.academic_sit = false;
        q.cal.fall_ineligible = false;
        q.cal.spring_ineligible = false;
        w.programs[j].roster.push(i);
    }
    new
}

fn on(w: &mut World, d: Date) {
    w.today = d;
    w.played = 0;
}

/// A day in the season's first weeks (fall camp's run-up to the opener).
fn camp_day(w: &World) -> Date {
    w.dates.fall_camp.add(14).on_or_after(Weekday::Tue)
}

/// Every stop of `days` days from `from`, with its moments.
fn stops(w: &mut World, from: Date, days: i32) -> Vec<(Date, usize, building::Here)> {
    let mut v = Vec::new();
    for k in 0..days {
        on(w, from.add(k));
        for s in 0..6 {
            if let Some(h) = building::at(w, s) {
                v.push((w.today, s, h));
            }
        }
    }
    v
}

#[test]
fn each_stop_is_a_place_by_seat_and_hour() {
    // College in season: the weight room at 5 AM, the training table at
    // 1 PM, practice and the halls at 8 AM and 4 PM (a morning program swaps
    // them), your phone at 10 PM.
    let mut w = seat("college");
    let d = camp_day(&w);
    on(&mut w, d);
    let day = building::day(&w);
    assert_eq!(day[0], Place::WeightRoom, "{day:?}");
    assert_eq!(day[2], Place::TrainingTable, "{day:?}");
    let mut mid = [day[1], day[3]];
    mid.sort_by_key(|p| *p as u8);
    assert_eq!(mid, [Place::Halls, Place::Practice], "{day:?}");
    assert_eq!(day[5], Place::Phone, "{day:?}");
    for p in day {
        assert!(!p.words().is_empty());
    }
    // A morning practice of your own puts practice at 8 AM.
    w.training.practice_at = Some(9 * 60);
    let day = building::day(&w);
    assert_eq!((day[1], day[3]), (Place::Practice, Place::Halls), "{day:?}");

    // High school in the school year: lifts before school, your classroom,
    // lunch and practice with the parents at the gate.
    let mut w = seat("hs");
    let d = Date::ymd(w.year, 10, 6).on_or_after(Weekday::Tue);
    on(&mut w, d);
    let day = building::day(&w);
    assert_eq!(&day[..3], &[Place::MorningLifts, Place::SchoolDay, Place::Lunch], "{day:?}");
    assert!(matches!(day[3], Place::PracticeGate | Place::AfterSchoolLift), "{day:?}");

    // The NFL in March: the players are away, so only texts reach you.
    let mut w = seat("nfl");
    let d = Date::ymd(w.year, 3, 10).on_or_after(Weekday::Tue);
    on(&mut w, d);
    let day = building::day(&w);
    assert_eq!(building::phase(&w, d), building::Phase::Away);
    assert!(day[..5].iter().all(|&p| p == Place::Away), "{day:?}");
    assert_eq!(Place::Away.eyes(), &[Eye::Himself]);
}

#[test]
fn moments_come_only_from_what_is_true() {
    let mut w = seat("college");
    let men = fill(&mut w, 60);
    let d = camp_day(&w);
    // A few true things: a death at home, a homesick freshman, a man behind
    // in class, a new father.
    let ids: Vec<u32> = men.iter().map(|&i| w.people[i].player.id).collect();
    for (k, ev) in [(0, Event::Death), (1, Event::Homesick), (3, Event::Birth)] {
        w.folk.life.events.push(Happening { id: ids[k], event: ev, date: d, told: false });
    }
    w.people[men[2]].bg.gpa = 1.9;
    let all = stops(&mut w, d, 40);
    let mut seen = 0;
    for (day, s, h) in &all {
        assert!(h.moments.len() <= building::MOST, "{day:?} {s}: {}", h.moments.len());
        for m in &h.moments {
            seen += 1;
            let p = &w.people[m.who];
            assert_eq!(p.player.id, m.id);
            // A drop-by comes to your door himself (lane CD2).
            assert!(h.place.eyes().contains(&m.eye) || m.cause == Cause::DropBy, "{:?} not at {:?}", m.eye, h.place);
            let true_now = match m.cause {
                Cause::Life(e) => w.folk.life.events.iter().any(|x| x.id == m.id && x.event == e),
                Cause::Grades => p.bg.gpa < building::BEHIND,
                Cause::Birthday => {
                    let (_, a, b) = p.born.parts();
                    let (_, c, e) = day.parts();
                    (a, b) == (c, e)
                }
                Cause::DropBy => h.place.door().is_some(),
                // Nothing else was set on these men.
                other => panic!("{other:?} was never true"),
            };
            assert!(true_now, "{:?} for {}", m.cause, m.id);
            assert!(m.sign.contains(&format!("[[p:{}|", m.id)), "{}", m.sign);
        }
    }
    assert!(seen > 0, "nothing noticed in 40 days");
}

#[test]
fn a_hard_moment_shows_as_a_sign_not_its_cause() {
    let mut w = seat("college");
    let men = fill(&mut w, 30);
    let d = camp_day(&w);
    let id = w.people[men[5]].player.id;
    w.folk.life.events.push(Happening { id, event: Event::Death, date: d, told: false });
    let all = stops(&mut w, d, 45);
    let his: Vec<&building::Moment> = all.iter().flat_map(|x| x.2.moments.iter()).filter(|m| m.id == id).collect();
    assert!(!his.is_empty(), "nobody noticed him in 45 days");
    // At most once a day.
    let mut days: Vec<Date> = all.iter().filter(|x| x.2.moments.iter().any(|m| m.id == id)).map(|x| x.0).collect();
    let n = days.len();
    days.dedup();
    assert_eq!(days.len(), n, "twice in a day");
    for m in his {
        assert!(m.hard && !m.good, "{m:?}");
        let low = m.sign.to_lowercase();
        for word in ["died", "death", "funeral", "lost", "passed"] {
            assert!(!low.contains(word), "the sign tells the cause: {}", m.sign);
        }
    }
}

#[test]
fn the_same_stop_shows_the_same() {
    let mut w = seat("college");
    let men = fill(&mut w, 40);
    let d = camp_day(&w);
    for &i in men.iter().take(10) {
        w.people[i].bg.gpa = 1.8;
    }
    on(&mut w, d.add(3));
    for s in 0..6 {
        assert_eq!(building::at(&w, s), building::at(&w, s));
    }
}

#[test]
fn a_coach_who_reads_people_sees_more() {
    assert!(building::sign_chance(20.0, 1.0) > building::sign_chance(10.0, 0.5));
    assert!(building::sign_chance(10.0, 0.5) > building::sign_chance(10.0, 0.0));
    assert!((building::sign_chance(20.0, 1.0) - 1.0).abs() < 1e-9);
    // His position coach at 20 against the same man at 1: what the coach
    // notices of a man behind in class, on the same days.
    let count = |rel: f64| {
        let mut w = seat("college");
        let men = fill(&mut w, 1);
        let i = men[0];
        w.people[i].bg.gpa = 1.8;
        let c = crate::world::folk::bonds::coaches_of(&w, i)
            .into_iter()
            .find(|x| x.1 == crate::world::folk::bonds::Seat::Position)
            .map(|x| x.0);
        let c = c.unwrap_or_else(|| {
            let Some(Team::College(j)) = Team::seat(&w) else { unreachable!() };
            let me = w.career.as_ref().unwrap().coach;
            let c = (0..w.coaches.len()).find(|&c| c != me).unwrap();
            let g = crate::world::coach::Group::of(w.people[i].player.position);
            w.programs[j].position_coaches[g as usize] = Some(c);
            c
        });
        w.coaches[c].ratings_mut().unwrap().relationships = rel;
        let d = Date::ymd(w.year, 9, 1);
        stops(&mut w, d, 110).iter().flat_map(|x| x.2.moments.iter()).filter(|m| m.eye == Eye::Coach).count()
    };
    let (hi, lo) = (count(20.0), count(1.0));
    assert!(hi >= lo + 2, "relationships 20: {hi}, 1: {lo}");
}

/// The clock at your stop `s` of day `d`.
fn at_stop(w: &mut World, d: Date, s: usize) {
    w.today = d;
    w.played = w.seat_zone().stops(d)[s] + 1;
    assert_eq!(w.section(), s, "the clock at stop {s}");
}

/// Lane CD3: Next for you skips the building's moments except a hard one
/// of a man who trusts you or is closer, until you have been there for it.
#[test]
fn next_for_you_stops_for_a_close_mans_hard_moment() {
    use crate::world::folk::bonds;
    use crate::world::for_you::{Start, here};
    let mut w = seat("college");
    let men = fill(&mut w, 30);
    let d = camp_day(&w);
    bonds::week(&mut w, d.on_or_before(Weekday::Mon));
    let you = w.career.as_ref().unwrap().coach as u32;
    // A close man and one who just met you both lose someone at home; a
    // second close man has good news.
    let [close, far, glad] = [men[3], men[4], men[5]].map(|i| w.people[i].player.id);
    for (id, c, t) in [(close, 0.6, 0.9), (far, 0.05, 0.3), (glad, 0.6, 0.9)] {
        let b = w.folk.bonds.by.get_mut(&id).and_then(|v| v.iter_mut().find(|b| b.coach == you));
        let b = b.expect("a bond with you");
        b.close = c;
        b.trust = t;
    }
    for (id, event) in [(close, Event::Death), (far, Event::Death), (glad, Event::Birth)] {
        w.folk.life.events.push(Happening { id, event, date: d, told: false });
    }
    // Walks the stops of `days` days from `from`: each stop's moments with
    // the gear's reasons there, reached from the stop before and again from
    // the same stop (a live moment later in its section).
    let walk = |w: &mut World, from: Date, days: i32| {
        let mut v = Vec::new();
        for k in 0..days {
            for s in 0..6 {
                at_stop(w, from.add(k), s);
                let h = building::now(w).unwrap();
                let start = Start::new(w);
                let why = here(w, &start, w.now().add_minutes(-180));
                let again = here(w, &start, w.now());
                v.push((h.moments, why, again));
            }
        }
        v
    };
    let mut stopped = 0;
    for (moments, why, again) in walk(&mut w, d, 45) {
        for m in &moments {
            let gear = why.contains(&m.told());
            assert_eq!(m.yours, m.hard && m.trusts_you && !m.checked, "{m:?}");
            assert!(!(m.yours && [far, glad].contains(&m.id)), "{m:?}");
            assert_eq!(gear, m.yours, "the gear stops only for a close man's hard moment: {m:?} {why:?}");
            assert!(!again.contains(&m.told()), "the same stop twice: {m:?}");
            if m.yours && m.id == close {
                assert!(m.told().starts_with(&format!("[[p:{close}|")), "{}", m.told());
                stopped += 1;
            }
        }
    }
    assert!(stopped > 0, "his loss never stopped the gear in 45 days");
    // A check-in or a one-on-one since it began: you were there, and the
    // gear stops for it no more. The card still shows it where you are.
    w.folk.bonds.talked.insert(close, d.add(1));
    let mut shown = 0;
    for (moments, why, _) in walk(&mut w, d.add(2), 40) {
        for m in moments.iter().filter(|m| m.id == close && m.hard) {
            shown += 1;
            assert!(!m.yours, "{m:?}");
            assert!(!why.contains(&m.told()), "{why:?}");
        }
    }
    assert!(shown > 0, "nobody noticed him after you talked");
}
