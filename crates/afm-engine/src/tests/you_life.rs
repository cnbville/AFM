//! Coach life lane CL1 (`world/folk/you.rs`, `docs/design/coach-life.md`):
//! you as a person. Your evenings are one pool your hours fill, your staff
//! can take a night off you for its film hours, your three readings move
//! with the week, and the weekly health roll's episodes take you out while
//! your staff's best man has the games, never ending your career unless you
//! step away yourself. Home reaches work (lane CL5): a good home eases
//! stress and rests you more, being run down or stressed tires your eye on
//! film and on the road, and the stress you carry builds toward the health
//! roll. On the tiny seat worlds, so the quick check runs it.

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
    // The hours reach stress only through a home that misses you (lane
    // CL5): it weighs on you and takes stress off slower.
    assert!(s1 > s0, "a home that misses you weighs: {s0} against {s1}");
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

/// Sets your readings as of tonight, and the household's mood under them.
fn feel(w: &mut World, stress: f32, energy: f32, home: f32) {
    let c = w.career.as_mut().unwrap();
    c.life.set = true;
    c.life.stress = stress;
    c.life.energy = energy;
    c.life.home = home;
    c.family.mood = home;
}

/// Lane CL5, design item 5: a good home takes stress off faster and gives
/// more energy back on the nights at home; a strained one does the
/// opposite and weighs on you itself. Nobody at home: neither.
#[test]
fn home_reaches_your_stress_and_energy() {
    let run = |wed: bool, home: f32| {
        let mut w = seat("college");
        if wed {
            married(&mut w);
        }
        let mon = spring(&w);
        work(&mut w, Work::LockedIn);
        w.today = mon;
        feel(&mut w, 0.8, 0.4, home);
        live(&mut w, mon, 3 * 7);
        you::readings(&w).unwrap()
    };
    let good = run(true, 0.9);
    let hard = run(true, 0.15);
    assert!(good.0 + 0.05 < hard.0, "a good home eases the job: stress {} against {}", good.0, hard.0);
    assert!(good.1 > hard.1 + 0.02, "and rests you more: energy {} against {}", good.1, hard.1);
    // Living alone, the household's mood doesn't reach work.
    let a = run(false, 0.9);
    let b = run(false, 0.15);
    assert!((a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4, "alone: {a:?} against {b:?}");
    assert_eq!(you::home_pull(0.9, true), 0.0);
    assert!(you::home_pull(0.9, false) > 0.7 && you::home_pull(0.1, false) < -0.7);
}

/// Lane CL5, answer 3a: run down, your eye has fewer fresh hours; the job
/// on your mind tires it from the first hour; your eye on the road reads
/// the same; sandbox mode's fresh eye ignores both.
#[test]
fn being_run_down_or_stressed_tires_your_eye() {
    let mut w = seat("college");
    let d = spring(&w);
    w.today = d;
    feel(&mut w, 0.3, you::RESTED, 0.6);
    let rested = time::fresh_hours(&w);
    assert!((rested - (3.0 + 0.1 * (time::ethic(&w) - 10.0))).abs() < 1e-9, "a rested man keeps his ethic's hours");
    assert_eq!(time::tiredness(&w), 0.0, "fresh in the morning");
    assert_eq!(time::tired_why(&w), None);
    time::charge(&mut w, 2.5, None);
    let fine = time::tiredness(&w);
    // Run down: the same hours tire you more.
    feel(&mut w, 0.3, 0.1, 0.6);
    assert!(time::fresh_hours(&w) < 0.5 * rested + 0.2, "run down: {} of {rested}", time::fresh_hours(&w));
    let down = time::tiredness(&w);
    assert!(down > fine + 0.2, "{fine} against {down}");
    assert_eq!(time::tired_why(&w), Some("you're run down: you tire sooner"));
    // The road reads the same eye.
    assert_eq!(crate::world::ground::scenes::your_eye(&w).1, down);
    // The job on your mind: from the first hour of a new day.
    w.today = d.add(1);
    feel(&mut w, 0.95, you::RESTED, 0.6);
    let t = time::tiredness(&w);
    assert!((t - time::MIND_TIRES).abs() < 1e-6, "on your mind from the morning: {t}");
    assert_eq!(time::tired_why(&w), Some("the job's on your mind"));
    w.set_sandbox(true);
    assert_eq!(time::tiredness(&w), 0.0);
    assert_eq!(time::fresh_hours(&w), rested);
}

/// Lane CL5, answer 3b: the health roll reads the stress you have carried
/// over the last weeks, so a season of it builds toward a scare and one bad
/// week barely moves it.
#[test]
fn the_stress_you_carry_builds_toward_the_roll() {
    let mut w = seat("college");
    married(&mut w);
    let mon = spring(&w);
    work(&mut w, Work::Steady);
    w.today = mon;
    feel(&mut w, 0.3, 0.8, 0.6);
    live(&mut w, mon, you::BUILT_WEEKS as i32 * 7);
    let calm = you::built_stress(&w);
    assert!(calm < 0.4, "a calm spring: {calm}");
    // One bad week: today's reading jumps, what you carry barely does.
    w.career.as_mut().unwrap().life.stress = 0.9;
    let spike = you::built_stress(&w);
    assert!(spike < calm + 0.06, "one bad week: {calm} to {spike}");
    // A season of it.
    for wk in w.career.as_mut().unwrap().life.weeks.iter_mut() {
        wk.stress = 0.85;
    }
    assert!(you::built_stress(&w) > 0.8, "a season of it: {}", you::built_stress(&w));
}

/// Lane CL5: run down for weeks, the Friday roll sends you home worn out
/// (the one exhaustion roll: the film room's went into it); a rested coach
/// never is, and the film room's long weeks no longer send you home on
/// their own.
#[test]
fn run_down_for_weeks_sends_you_home_worn_out() {
    let mut w = seat("college");
    let me = me(&w);
    let d = spring(&w);
    w.today = d;
    feel(&mut w, 0.3, you::RESTED, 0.6);
    for k in 0..300 {
        let f = d.add(7 * k).on_or_after(Weekday::Fri);
        w.today = f;
        you::evening(&mut w, f);
        let c = w.career.as_mut().unwrap();
        c.life.out = None;
        c.life.stress = 0.0;
        c.life.weeks.clear();
    }
    let worn = |w: &World| w.career.as_ref().unwrap().life.health.iter().filter(|e| e.kind == you::WORN).count();
    assert_eq!(worn(&w), 0, "rested, never worn out");
    // Run down: about one Friday in six.
    let from = d.add(7 * 400).on_or_after(Weekday::Fri);
    let mut first = None;
    for k in 0..60 {
        let f = from.add(7 * k);
        w.today = f;
        w.career.as_mut().unwrap().life.energy = 0.05;
        work(&mut w, Work::Junkie);
        you::evening(&mut w, f);
        if worn(&w) > 0 {
            first = Some(f);
            break;
        }
    }
    let f = first.expect("weeks run down send you home");
    let o = you::out_now(&w).expect("out");
    assert_eq!(o.back, f.add(you::WORN_DAYS));
    assert_eq!(w.scouting.film.work, Work::Steady, "your week back is a steady one");
    assert!(time::can_watch(&w, Mode::Full).is_err(), "no film while you're home");
    assert!(w.coaches[me].job.is_some());
    // The film room's wear alone sends nobody home.
    let mut w = seat("college");
    w.scouting.film.wear = 1.0;
    work(&mut w, Work::Junkie);
    let mon = spring(&w);
    for k in 0..30 {
        let m = mon.add(7 * k);
        w.today = m;
        time::week(&mut w, m);
        w.scouting.film.wear = 1.0;
    }
    assert!(!time::rested(&w), "the film room sends nobody home on its own");
}

/// The You page (lane CS1): the nights ahead as they stand on a Monday
/// morning are the nights the next two weeks then take, at every work
/// level, and the week's turn as it stands that morning is the turn Sunday
/// night keeps (a spring week, no results). A night your staff took and
/// the late nights already worked count against what the week still owes.
#[test]
fn the_nights_ahead_are_the_nights_the_weeks_take() {
    for k in [Work::Cruising, Work::Steady, Work::LockedIn, Work::Junkie] {
        let mut w = seat("college");
        married(&mut w);
        let mon = spring(&w);
        work(&mut w, k);
        // A week first, so the readings are set and moving.
        live(&mut w, mon.add(-7), 7);
        w.today = mon;
        w.played = 0;
        you::dawn(&mut w, mon);
        let ahead = you::ahead(&w, 14);
        let (week, turn) = you::week_ahead(&w).expect("the readings are set");
        assert_eq!((ahead.len(), week.len()), (14, 7));
        assert_eq!(&ahead[..7], &week[..], "{k:?}: this week from Monday is the week");
        you::night(&mut w, mon);
        live(&mut w, mon.add(1), 13);
        let came: Vec<Night> = nights(&w, mon, mon.add(13));
        assert_eq!(ahead.iter().map(|x| x.1).collect::<Vec<_>>(), came, "{k:?}: the nights as they came");
        let l = &w.career.as_ref().unwrap().life;
        let kept = l.weeks.iter().find(|x| x.monday == mon).copied().expect("the week turned");
        assert_eq!(
            (kept.stress, kept.energy, kept.at_home, kept.office, kept.home),
            (turn.week.stress, turn.week.energy, turn.week.at_home, turn.week.office, turn.week.home),
            "{k:?}: Sunday night's turn as Monday morning saw it"
        );
    }
    // Your staff takes Monday: a steady week owes one late night less, and
    // from Wednesday on, after Tuesday's, it owes none.
    let mut w = seat("college");
    married(&mut w);
    let mon = spring(&w);
    work(&mut w, Work::Steady);
    w.today = mon;
    w.played = 0;
    you::dawn(&mut w, mon);
    you::home_tonight(&mut w).expect("your staff takes tonight");
    let ahead: Vec<Night> = you::ahead(&w, 7).iter().map(|x| x.1).collect();
    assert_eq!(&ahead[..2], &[Night::Freed, Night::Office]);
    assert!(ahead[2..].iter().all(|&x| x == Night::Home), "{ahead:?}");
    you::night(&mut w, mon);
    live(&mut w, mon.add(1), 1);
    let wed = mon.add(2);
    w.today = wed;
    w.played = 0;
    you::dawn(&mut w, wed);
    assert!(you::this_week(&w).iter().all(|x| x.1 == Night::Home), "{:?}", you::this_week(&w));
    assert_eq!(you::this_week(&w).len(), 5, "Wednesday to Sunday");
}

/// The You page's why (lane CS1): where your stress settles is the parts
/// it is made of plus a strained home's weight, and Sunday night's step
/// moves it toward exactly that; a boss losing faith is his part, and
/// between jobs it is the job hunt's.
#[test]
fn why_your_stress_sits_where_it_does() {
    let mut w = seat("college");
    married(&mut w);
    let mon = spring(&w);
    work(&mut w, Work::Steady);
    let key = crate::world::folk::boss::boss(&w, Team::seat(&w).unwrap()).key();
    w.folk.mine.nudge(key, -0.35);
    live(&mut w, mon, 13);
    let sun = mon.add(13);
    w.today = sun;
    w.played = 0;
    you::dawn(&mut w, sun);
    let why = you::stress_why(&w);
    assert!(!why.between && !why.out);
    assert!(why.job > 0.2 && why.boss > 0.05, "the job and a boss losing faith: {why:?}");
    assert_eq!((why.season, why.losing), (0.0, 0.0), "a spring week");
    let settled = (why.job + why.season + why.losing + why.boss).clamp(0.05, 0.95);
    assert!((why.target - (settled + why.home).min(0.95)).abs() < 1e-6, "{why:?}");
    let (s0, _, h0) = you::readings(&w).unwrap();
    you::night(&mut w, sun);
    let (s1, ..) = you::readings(&w).unwrap();
    let step = you::stress_step(s0, settled, you::home_pull(h0, false), 0, 0);
    assert!((s1 - step).abs() < 1e-6, "Sunday's step: {s0} to {s1}, the why says {step}");
    assert!(
        (why.home - you::HOME_WEIGHS * (-you::home_pull(h0, false)).max(0.0)).abs() < 1e-6,
        "home's weight is a strained home's"
    );
    // Between jobs: the job hunt.
    crate::world::staff::step_away(&mut w);
    let why = you::stress_why(&w);
    assert!(why.between && why.job == 0.0 && why.boss == 0.0);
    assert!((why.target - (0.3 + why.home).min(0.95)).abs() < 1e-6);
}
