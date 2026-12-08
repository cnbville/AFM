//! Coach life lane CL1 (`world/folk/you.rs`, `docs/design/coach-life.md`):
//! you as a person. Your evenings are one pool your hours fill, your staff
//! can take a night off you for its film hours, your three readings move
//! with the week, and the weekly health roll's episodes take you out while
//! your staff's best man has the games, never ending your career unless you
//! step away yourself. On the tiny seat worlds, so the quick check runs it.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::world::World;
use crate::world::clock::hour;
use crate::world::coach::Employer;
use crate::world::folk::Team;
use crate::world::folk::scene::{self, Kind};
use crate::world::folk::you::{self, Night};
use crate::world::scouting::film::session::Mode;
use crate::world::scouting::film::time::{self, Work};

/// A spring Monday of the seat's year: no games, no camp, no road.
fn spring(w: &World) -> Date {
    Date::ymd(w.year, 3, 10).on_or_after(Weekday::Mon)
}

fn me(w: &World) -> usize {
    w.career.as_ref().unwrap().coach
}

fn work(w: &mut World, k: Work) {
    w.scouting.film.work = k;
    w.scouting.film.week_work = None;
}

/// Plays your part of each day from `from` for `days` days: the morning's
/// plan, the Friday roll, the night.
fn live(w: &mut World, from: Date, days: i32) {
    for k in 0..days {
        let d = from.add(k);
        w.today = d;
        w.played = 0;
        you::dawn(w, d);
        you::night(w, d);
    }
}

fn nights(w: &World, from: Date, to: Date) -> Vec<Night> {
    let l = &w.career.as_ref().unwrap().life;
    l.nights.iter().filter(|x| x.0 >= from && x.0 <= to).map(|x| x.1).collect()
}

fn posted(w: &World, text: &str) -> usize {
    w.calendar.events.values().flatten().filter(|e| e.text.contains(text)).count()
}

fn married(w: &mut World) {
    let p = &mut w.career.as_mut().unwrap().you.profile;
    p.status = "Married".into();
    p.spouse = "Megan".into();
    // Your people are drawn from the profile (lane CL2): again for this one.
    crate::world::folk::your_people::redraw(w);
}

/// Answer 2: the hours you work fill the week's nights, a late night for
/// every five hours past 55, the game plan's nights first.
#[test]
fn the_hours_you_work_fill_the_weeks_late_nights() {
    for (k, late) in [(Work::Cruising, 0), (Work::Steady, 2), (Work::LockedIn, 5), (Work::Junkie, 7)] {
        let mut w = seat("college");
        let mon = spring(&w);
        work(&mut w, k);
        live(&mut w, mon, 7);
        let n = nights(&w, mon, mon.add(6));
        assert_eq!(n.len(), 7, "every night kept");
        let office = n.iter().filter(|&&x| x == Night::Office).count();
        assert_eq!(office, late, "{k:?}: {late} late nights");
        assert_eq!(n.iter().filter(|x| x.home()).count(), 7 - late, "{k:?}: the rest at home");
        if k == Work::Steady {
            assert_eq!(&n[..2], &[Night::Office, Night::Office], "Monday and Tuesday go first");
        }
        let wk = *w.career.as_ref().unwrap().life.weeks.last().expect("the week turned on Sunday night");
        assert_eq!((wk.monday, wk.office as usize, wk.home as usize), (mon, late, 7 - late));
    }
}

/// Answer 2: your staff takes a night's work off you. You go home, and the
/// week's film is five hours less; a night that is gone, or already at
/// home, can't be freed.
#[test]
fn a_night_your_staff_takes_costs_the_weeks_film() {
    let mut w = seat("college");
    let mon = spring(&w);
    work(&mut w, Work::Steady);
    w.today = mon;
    w.played = 0;
    you::dawn(&mut w, mon);
    assert_eq!(you::tonight(&w), Night::Office);
    let (r, p) = time::base(&w);
    assert!(r + p - you::NIGHT_HOURS > 0.4 * (r + p), "the spring's film is above its floor");
    let before = time::budget(&w);
    let said = you::home_tonight(&mut w).expect("your staff can take tonight");
    assert!(said.contains("go home tonight"), "{said}");
    assert_eq!(you::tonight(&w), Night::Freed);
    assert!((before - time::budget(&w) - you::NIGHT_HOURS).abs() < 1e-3, "five film hours less");
    assert!(you::home_tonight(&mut w).is_err(), "once a night");
    you::night(&mut w, mon);
    live(&mut w, mon.add(1), 6);
    let n = nights(&w, mon, mon.add(6));
    assert_eq!(n[0], Night::Freed);
    assert_eq!(n.iter().filter(|&&x| x == Night::Office).count(), 1, "one late night left: Tuesday");
    assert_eq!(n[1], Night::Office);
    // A night already played is gone.
    let tue = mon.add(8);
    w.today = tue;
    w.played = 0;
    you::dawn(&mut w, tue);
    assert_eq!(you::tonight(&w), Night::Office);
    w.played = hour::NIGHT + 1;
    assert!(you::home_tonight(&mut w).is_err(), "tonight is over");
    // A night at home already.
    let mut h = seat("college");
    work(&mut h, Work::Cruising);
    h.today = mon;
    h.played = 0;
    you::dawn(&mut h, mon);
    assert_eq!(you::tonight(&h), Night::Home);
    assert!(you::home_tonight(&mut h).is_err());
}

/// Item 1: energy follows the hours against the nights at home, home
/// follows the time you give the people you live with, and stress follows
/// the job's weight with a boss losing faith. A long run away says so at
/// home.
#[test]
fn the_readings_move_with_the_week() {
    let run = |k: Work, trust: f32| {
        let mut w = seat("college");
        married(&mut w);
        let mon = spring(&w);
        if trust != 0.0 {
            let key = crate::world::folk::boss::boss(&w, Team::seat(&w).unwrap()).key();
            w.folk.mine.nudge(key, trust);
        }
        work(&mut w, k);
        live(&mut w, mon, 8 * 7);
        w
    };
    let easy = run(Work::Cruising, 0.0);
    let hard = run(Work::Junkie, 0.0);
    let (s0, e0, h0) = you::readings(&easy).unwrap();
    let (s1, e1, h1) = you::readings(&hard).unwrap();
    assert!(e0 > e1 + 0.2, "eight weeks of 95 hours wear you down: {e0} against {e1}");
    assert!(h0 > h1 + 0.1, "and home misses you: {h0} against {h1}");
    assert!((s0 - s1).abs() < 0.02, "the hours alone don't move stress (lane CL5's): {s0} against {s1}");
    assert!(posted(&hard, "hasn't seen you at dinner") >= 1, "home says so");
    assert_eq!(posted(&easy, "hasn't seen you at dinner"), 0);
    let doubted = run(Work::Steady, -0.35);
    let steady = run(Work::Steady, 0.0);
    let (s2, ..) = you::readings(&doubted).unwrap();
    let (s3, ..) = you::readings(&steady).unwrap();
    assert!(s2 > s3 + 0.1, "a boss losing faith weighs: {s2} against {s3}");
    for x in [s0, e0, h0, s1, e1, h1, s2, s3] {
        assert!((0.0..=1.0).contains(&x));
    }
}

/// Topic 13's leave, for you: you're out, your staff's best man has the
/// games, you call nothing and watch no film, and you're back on the day.
#[test]
fn a_leave_takes_you_out_and_your_staff_has_the_games() {
    let mut w = seat("college");
    let me = me(&w);
    let p = w.seat.and_then(|s| s.program).unwrap();
    let d = spring(&w);
    w.today = d;
    assert!(!you::away(&w, me));
    assert_eq!(you::head_for(&w, Employer::College(p), Some(me)), Some(me));
    you::episode(&mut w, d, 1);
    let out = you::out_now(&w).expect("out on your doctor's orders");
    assert!((28..=56).contains(&d.days_to(out.back)), "weeks of leave");
    assert!(you::away(&w, me));
    let stand = crate::world::staff::interim(&w, p);
    assert!(stand.is_some_and(|s| s != me), "a coordinator stands in");
    assert_eq!(you::head_for(&w, Employer::College(p), Some(me)), stand, "he runs the games");
    assert_eq!(crate::world::season::play_caller(&w, Some(me), Some(7), true), Some(7), "you call nothing");
    assert!(w.seat_kickoff(d).is_none() && w.seat_setup_today().is_none(), "no game of yours");
    assert!(time::can_watch(&w, Mode::Quick).is_err() && time::budget(&w) == 0.0, "no film");
    assert_eq!(you::tonight(&w), Night::Resting);
    assert_eq!(posted(&w, "You're on medical leave"), 1);
    assert!(w.folk.life.health.iter().any(|e| e.coach == me), "the world's health log has it");
    assert_eq!(w.coaches[me].job.map(|j| j.employer), Some(Employer::College(p)), "the job is still yours");
    // Back on the day.
    w.today = out.back;
    you::dawn(&mut w, out.back);
    assert!(you::out_now(&w).is_none() && !you::away(&w, me));
    assert_eq!(posted(&w, "You're back at work"), 1);
    assert_eq!(you::head_for(&w, Employer::College(p), Some(me)), Some(me));
}

/// The other seats: an NFL club's better-regarded coordinator, a high
/// school's staff without a head.
#[test]
fn every_seat_has_its_stand_in() {
    let mut w = seat("nfl");
    let me = me(&w);
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let d = spring(&w);
    w.today = d;
    assert_eq!(w.nfl_head(t), Some(me));
    you::episode(&mut w, d, 0);
    let coord = crate::world::folk::takeover::nfl_coordinator(&w, t);
    assert!(coord.is_some());
    assert_eq!(w.nfl_head(t), coord, "a coordinator runs the club's games");
    assert_eq!(d.days_to(you::out_now(&w).unwrap().back), 5, "a few days off");
    let mut h = seat("hs");
    let me = crate::world::front_office::market::me(&h).unwrap();
    let s = h.seat.and_then(|s| s.program).unwrap();
    h.today = d;
    you::episode(&mut h, d, 1);
    assert_eq!(you::head_for(&h, Employer::HighSchool(s), Some(me)), None, "his staff coaches");
}

/// Your doctor's warning, on a married head coach's tiny college seat:
/// the world, the scene, you, your program and the day.
fn warned() -> (World, u32, usize, usize, Date) {
    let mut w = seat("college");
    married(&mut w);
    let me = me(&w);
    let p = w.seat.and_then(|s| s.program).unwrap();
    let d = spring(&w);
    w.today = d;
    you::night(&mut w, d.add(-1));
    w.today = d;
    you::episode(&mut w, d, 2);
    let sid = w.folk.scenes.iter().find(|s| s.kind == Kind::Family && s.a == you::PUSH).expect("the warning").id;
    scene::open(&mut w, sid).expect("it opens");
    (w, sid, me, p, d)
}

/// Your doctor's warning: rest, keep coaching, or step away. Only the last
/// ends the job, and only because you chose it.
#[test]
fn your_doctors_warning_is_yours_to_answer() {
    let (w, sid, ..) = warned();
    let open = w.folk.scenes.iter().find(|s| s.id == sid).unwrap().clone();
    let codes: Vec<u32> = scene::options(&open).iter().map(|p| p.code).collect();
    assert_eq!(codes, vec![852, 853, 854]);
    let last = scene::options(&open).into_iter().find(|p| p.code == 854).unwrap().clone();
    assert!(scene::asks_first(&open, &last), "stepping away asks first");
    // Rest: two months away in the spring.
    let (mut w, sid, me, p, d) = warned();
    scene::answer(&mut w, sid, 852).unwrap();
    assert!(d.days_to(you::out_now(&w).unwrap().back) >= 56);
    assert_eq!(w.coaches[me].job.map(|j| j.employer), Some(Employer::College(p)));
    // Keep coaching: back when he clears you, home pays for it.
    let (mut w, sid, me, p, d) = warned();
    let home = you::readings(&w).unwrap().2;
    scene::answer(&mut w, sid, 853).unwrap();
    assert_eq!(d.days_to(you::out_now(&w).unwrap().back), 5);
    assert_eq!(w.coaches[me].job.map(|j| j.employer), Some(Employer::College(p)));
    let l = &w.career.as_ref().unwrap().life;
    assert!(l.home < home, "home pays for it");
    assert_eq!(l.health.last().and_then(|e| e.answer.clone()).as_deref(), Some("coach"));
    // Step away: the job is gone, and filled the way any job is.
    let (mut w, sid, me, p, _) = warned();
    w.recording = true;
    scene::answer(&mut w, sid, 854).unwrap();
    assert!(w.coaches[me].job.is_none(), "you left the job");
    assert_ne!(w.programs[p].head_coach, Some(me));
    assert_eq!(w.coaches[me].history.last().map(|s| s.ended), Some(you::STEPPED_AWAY));
    assert!(w.news.iter().any(|n| n.text.contains("for health reasons")), "the news has it");
    // Never answered: back to work.
    let (mut w, sid, me, ..) = warned();
    scene::hand(&mut w, sid).unwrap();
    assert!(w.coaches[me].job.is_some());
    assert_eq!(w.career.as_ref().unwrap().life.health.last().and_then(|e| e.answer.clone()).as_deref(), Some("none"));
}

/// Your health never ends your career by itself: forty years of weekly
/// rolls at 66 under strain leave you in your job, whatever they bring.
#[test]
fn the_roll_never_ends_your_career() {
    let mut w = seat("college");
    let me = me(&w);
    let d = spring(&w);
    w.career.as_mut().unwrap().you.born = Date::ymd(d.year() - 66, 1, 1);
    w.today = d;
    you::night(&mut w, d);
    w.career.as_mut().unwrap().life.stress = 0.95;
    for k in 0..2000 {
        let f = d.add(7 * k).on_or_after(Weekday::Fri);
        w.today = f;
        you::dawn(&mut w, f);
        you::evening(&mut w, f);
        assert!(w.coaches[me].job.is_some(), "still in the job");
    }
    for kind in 0..3 {
        let f = d.add(7 * 2100 + 70 * kind as i32);
        w.today = f;
        you::dawn(&mut w, f);
        you::episode(&mut w, f, kind);
        assert!(w.coaches[me].job.is_some(), "kind {kind}: still in the job");
    }
}

/// The store loads from a career saved before it, and round trips.
#[test]
fn your_life_saves_and_loads() {
    let empty: you::Life = serde_json::from_str("{}").unwrap();
    assert!(!empty.set && empty.nights.is_empty());
    let mut w = seat("college");
    let mon = spring(&w);
    live(&mut w, mon, 7);
    you::episode(&mut w, mon.add(7), 1);
    let l = &w.career.as_ref().unwrap().life;
    let back: you::Life = serde_json::from_str(&serde_json::to_string(l).unwrap()).unwrap();
    assert_eq!((back.set, back.nights.len(), back.weeks.len(), back.health.len()), (true, 7, 1, 1));
    assert_eq!(back.out, l.out);
    assert_eq!((back.stress, back.energy, back.home), (l.stress, l.energy, l.home));
}
