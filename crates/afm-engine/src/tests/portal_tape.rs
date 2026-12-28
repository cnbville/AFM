//! Your staff watches the portal's tape (lane J11): on a window day your
//! personnel staff and position coaches watch the entrants at the
//! positions the needs map calls thin or a hole, each look a read in your
//! file that day; the portal memo, the desk and your staff's portal duty
//! read that one board, and a smaller staff gets through less tape.

use super::legacy::{seat, you};
use crate::attributes::Attributes;
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::same::Same;
use crate::world::clock::PortalWindow;
use crate::world::data::Division;
use crate::world::front_office::{Duty, Owner};
use crate::world::needs::{self, HOLE};
use crate::world::scouting::own::Hire;
use crate::world::scouting::readers::{COACH, PERSONNEL, Staff};
use crate::world::scouting::{Kind, portal_tape};
use crate::world::seat::Job;
use crate::world::{PortalEntry, Stage, World, WorldOptions, recruiting};

/// A personnel staffer of middling eye and work.
fn hire(k: usize) -> Hire {
    Hire {
        name: format!("Scout {k}"),
        job: (k % 6) as u8,
        judge: 12,
        potential: 12,
        athletic: 12,
        character: 12,
        network: 12,
        work: 10,
        born: 1990,
        since: 2030,
        key: 0x7A9E + k as u64,
        past: Vec::new(),
        held: 0,
        missed: 0,
    }
}

/// Your FBS program with nobody at kicker and `staff` personnel staffers,
/// the portal open, and the high schoolers nobody of yours has looked at
/// (to make college players of) with the other FBS programs.
pub(super) fn world(staff: usize) -> (World, usize, Vec<usize>, Vec<usize>) {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(20);
    // Nobody at kicker for you, on the roster or coming.
    for i in 0..w.people.len() {
        if w.people[i].player.position == Position::K
            && (w.people[i].college == Some(mine) || needs::is_commit(&w, mine, i))
        {
            w.people[i].player.position = Position::P;
        }
    }
    w.scouting.own.personnel = (0..staff).map(|k| Some(hire(k))).collect();
    let free: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool)
        .filter(|&i| !w.scouting.dept.looks.contains_key(&w.people[i].player.id))
        .collect();
    let others: Vec<usize> =
        (0..w.programs.len()).filter(|&q| q != mine && w.programs[q].division == Division::FBS).collect();
    assert!(free.len() >= 105 && others.len() >= 105, "{} people and {} programs to use", free.len(), others.len());
    (w, mine, free, others)
}

/// Makes person `i` a kicker in his third year at program `q`, rated `v`
/// everywhere (`lean` 0: the window doesn't take him on its own).
pub(super) fn kicker(w: &mut World, i: usize, q: usize, v: f64) {
    let year = w.year;
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(q);
    p.path.push(q);
    p.class_of = year - 2;
    p.college_seasons = 2;
    p.last_role = Some(PlayingTime::Backup);
    p.cal.lean = 0.0;
    p.player.position = Position::K;
    p.player.attributes = Attributes::filled(v);
    w.programs[q].roster.push(i);
}

/// Opens the winter window with only the test's own entrants in it. A
/// window nobody enters opens no market, so one man at another FBS program
/// who wants out opens it, then leaves it again with the rest.
pub(super) fn open(w: &mut World) {
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let q = (0..w.programs.len()).rev().find(|&q| q != mine && w.programs[q].division == Division::FBS).unwrap();
    let i = (0..w.people.len()).rev().find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let year = w.year;
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(q);
    p.path.push(q);
    p.class_of = year - 2;
    p.college_seasons = 2;
    p.last_role = Some(PlayingTime::Backup);
    p.cal.lean = 1.0;
    w.programs[q].roster.push(i);
    let close = w.today.add(20);
    recruiting::portal_open(w, PortalWindow::Winter, close);
    assert!(w.portal_market.is_some(), "the window opened a market");
    for k in std::mem::take(&mut w.portal_pending) {
        w.people[k].cal.portal = None;
    }
    w.people[i].cal.lean = 0.0;
}

/// Puts person `i` in the portal from today, deciding in ten days.
pub(super) fn enter(w: &mut World, i: usize) {
    let today = w.today;
    w.people[i].cal.portal = Some(PortalEntry {
        entered: today,
        decide_by: today.add(10),
        why: "playing time",
        held: false,
        looking: false,
    });
    w.portal_pending.push(i);
}

fn staff_read(w: &World, mine: usize, i: usize) -> Option<(u8, u8)> {
    needs::staff_read(w, Staff::Program(mine), i).overall
}

fn film_today(w: &World, i: usize, who: impl Fn(u32) -> bool) -> bool {
    let id = w.people[i].player.id;
    w.scouting
        .dept
        .looks
        .get(&id)
        .is_some_and(|v| v.iter().any(|l| l.kind == Kind::PortalFilm && l.date == w.today && who(l.who)))
}

/// Five lesser kickers who stay at their schools, then the entrants,
/// rated 85, at the next programs. Returns the entrants.
pub(super) fn kickers(w: &mut World, free: &[usize], others: &[usize], entrants: usize) -> Vec<usize> {
    for k in 0..5 {
        kicker(w, free[k], others[k], 50.0);
    }
    let v: Vec<usize> = (0..entrants).map(|k| free[5 + k]).collect();
    for (k, &i) in v.iter().enumerate() {
        kicker(w, i, others[5 + k], 85.0);
    }
    v
}

#[test]
fn a_hole_at_kicker_gets_its_entrants_watched_and_read() {
    let (mut w, mine, free, others) = world(6);
    let ks = kickers(&mut w, &free, &others, 3);
    open(&mut w);
    for &i in &ks {
        enter(&mut w, i);
    }
    let map = needs::seat_map(&w).unwrap();
    assert!(map.weak().iter().any(|x| x.0 == Position::K && x.2 == HOLE), "no kicker: a hole");
    for &i in &ks {
        assert!(staff_read(&w, mine, i).is_none(), "nobody of yours has watched him yet");
    }
    let before = portal_tape::board(&w).unwrap();
    let k = before.tally(|_| true).into_iter().find(|t| t.pos == Position::K).unwrap();
    assert_eq!((k.entrants, k.watched), (3, 0), "{k:?}");
    assert!(before.fits().is_empty(), "no read, no fit");

    let today = w.today;
    portal_tape::day(&mut w, mine, today);
    for &i in &ks {
        assert!(film_today(&w, i, |_| true), "his tape watched today");
        let r = staff_read(&w, mine, i).expect("a read in the file the day it is watched");
        assert!(r.0 as f64 + r.1 as f64 >= 140.0, "an 85 kicker reads as a good one: {r:?}");
    }
    // The memo's board: the three, watched, read, and fits.
    let b = portal_tape::board(&w).unwrap();
    let k = b.tally(|_| true).into_iter().find(|t| t.pos == Position::K).unwrap();
    assert_eq!((k.entrants, k.watched, k.passed), (3, 3, 0), "{k:?}");
    assert_eq!(k.verdict, HOLE);
    let fits: Vec<usize> = b.fits().iter().map(|e| e.i).collect();
    for &i in &ks {
        assert!(fits.contains(&i), "an 85 kicker fits a hole at kicker: {fits:?}");
    }
    // And the board the duty goes after is the same.
    let kept = &w.scouting.dept.portal;
    assert_eq!(kept.program, Some(mine));
    assert_eq!(kept.date, Some(today));
    for &i in &ks {
        assert!(kept.fits.binary_search(&w.people[i].player.id).is_ok());
    }
    // A second day adds no second look by the same men.
    let looks = w.scouting.dept.looks.values().map(|v| v.len()).sum::<usize>();
    portal_tape::day(&mut w, mine, today);
    assert_eq!(w.scouting.dept.looks.values().map(|v| v.len()).sum::<usize>(), looks);
}

#[test]
fn a_staff_half_the_size_watches_half_the_tape() {
    let watched = |staff: usize| -> (usize, usize) {
        let (mut w, mine, free, others) = world(staff);
        let ks = kickers(&mut w, &free, &others, 100);
        open(&mut w);
        for &i in &ks {
            enter(&mut w, i);
        }
        let today = w.today;
        portal_tape::day(&mut w, mine, today);
        let by_staff = ks.iter().filter(|&&i| film_today(&w, i, |who| (PERSONNEL..COACH).contains(&who))).count();
        let read = ks.iter().filter(|&&i| staff_read(&w, mine, i).is_some()).count();
        (by_staff, read)
    };
    let (full, full_read) = watched(6);
    let (half, half_read) = watched(3);
    assert!(half > 0 && full < 100, "a day's tapes run out before a hundred kickers: {full}");
    assert_eq!(full, 2 * half, "each staffer gets through his own tapes");
    assert!(half_read < full_read, "{half_read} read against {full_read}");
}

/// Lane J8: on a window's first day the tape comes in through the
/// afternoon, a quarter of the day's hours at each of three steps and the
/// last quarter at night, so the board fills as the day goes; the day's
/// total is a day's, to the tape.
#[test]
fn an_opening_days_tape_comes_in_through_the_afternoon() {
    use crate::world::clock;
    use crate::world::portal_day;
    let run = |opening: bool| -> (Vec<usize>, usize) {
        let (mut w, mine, free, others) = world(6);
        if opening {
            let rule = clock::transfer_rule_of(&w, w.year);
            w.today = clock::portal_windows(w.year, rule).into_iter().find(|x| x.2 == PortalWindow::Winter).unwrap().0;
            assert!(portal_day::opening(&w, w.today).is_some());
        }
        let ks = kickers(&mut w, &free, &others, 100);
        open(&mut w);
        for &i in &ks {
            enter(&mut w, i);
        }
        let today = w.today;
        let read = |w: &World| ks.iter().filter(|&&i| staff_read(w, mine, i).is_some()).count();
        let mut seen = vec![read(&w)];
        if opening {
            for t in portal_day::TAPE_STEPS {
                portal_day::step(&mut w, today, t);
                seen.push(read(&w));
            }
        }
        portal_tape::day(&mut w, mine, today);
        seen.push(read(&w));
        (seen, w.scouting.dept.looks.values().map(|v| v.len()).sum())
    };
    let (ordinary, whole) = run(false);
    let (day, parts) = run(true);
    assert_eq!(parts, whole, "four parts of a day are a day's tapes: {day:?}");
    assert_eq!(ordinary[0], 0);
    assert_eq!(day[0], 0, "nothing is watched before the afternoon");
    assert!(day[1] > 0, "the first afternoon step watched some: {day:?}");
    assert!(day.windows(2).all(|x| x[0] < x[1]), "every step adds tape: {day:?}");
    let (a, b) = (*day.last().unwrap(), *ordinary.last().unwrap());
    assert!(a.abs_diff(b) <= 8, "the day's total is a day's ({a} against {b}): {day:?}");
}

#[test]
fn the_staffs_portal_duty_goes_after_the_men_it_watched() {
    let (mut w, mine, free, others) = world(6);
    let ks = kickers(&mut w, &free, &others, 2);
    w.front_office.set_owner(Duty::Portal, Owner::Staff);
    open(&mut w);
    let (a, b) = (ks[0], ks[1]);
    enter(&mut w, a);
    let today = w.today;
    portal_tape::day(&mut w, mine, today);
    // He enters after the day's tape: nobody of yours has watched him.
    enter(&mut w, b);
    assert!(staff_read(&w, mine, b).is_none());
    let wants = |w: &World, i: usize| recruiting::portal_race(w, i).iter().any(|r| r.0 == mine);
    assert!(wants(&w, a), "your staff goes after the kicker it watched and reads as a fit");
    assert!(!wants(&w, b), "and not after one it hasn't watched, whatever the market reads of his season");
    // His tape the next day puts him on the board too.
    let tomorrow = today.add(1);
    w.today = tomorrow;
    portal_tape::day(&mut w, mine, tomorrow);
    assert!(staff_read(&w, mine, b).is_some());
    assert!(wants(&w, b));
    // With the duty yours, your staff calls nobody on its own.
    w.front_office.set_owner(Duty::Portal, Owner::You);
    assert!(!wants(&w, a));
}

/// The world measure (`--ignored`): a small world from its Jan 1 morning
/// through January, your career at a middle FBS program with your staff on
/// the portal. Each day: the men in the portal, those who entered that day,
/// the entrants at your positions of need, how many of them are worth a
/// tape, read and fits, and the tapes your staff watched; then each need
/// man's first read against the day he entered, your staff's hours, and
/// every man it signed with whether it had watched him first. Printed for
/// the lane's doc; it asserts only that every signing had a read.
/// `AFM_SCALE` sets the world's size (0.02 by default).
#[test]
#[ignore]
fn measure_the_portal_tape_through_january() {
    let scale: f64 = std::env::var("AFM_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(0.02);
    let mut w = World::new(WorldOptions {
        seed: 417,
        scale,
        history_years: 1,
        engine_from: Some(2100),
        hs_engine_years: None,
        stop_jan1: true,
        ..Default::default()
    });
    let mut fbs: Vec<usize> = (0..w.programs.len())
        .filter(|&p| w.programs[p].division == Division::FBS && w.programs[p].plays(w.year + 1))
        .collect();
    fbs.sort_by(|&a, &b| w.programs[a].prestige.same_cmp(&w.programs[b].prestige).then(a.cmp(&b)));
    let mine = fbs[fbs.len() / 2];
    w.start_career(&you(), Job::College(mine), 7);
    w.front_office.set_owner(Duty::Portal, Owner::Staff);
    // The staff's hours, as `portal_tape::watch` reads them.
    let pace = |work: f64| 0.5 + work.clamp(1.0, 20.0) / 20.0;
    let budget = crate::world::departments::film_budget(&w, mine);
    let people = crate::world::scouting::readers::personnel(&w, mine);
    let tapes: f64 =
        people.iter().map(|h| (portal_tape::PERSONNEL_TAPES * pace(h.work) * budget).round().max(0.0)).sum();
    println!(
        "{} ({:?}), world scale {scale}: {} personnel staffers, {tapes} tapes a day between them (film budget {budget:.2})",
        w.programs[mine].real_name,
        w.programs[mine].division,
        people.len()
    );
    println!("date          in portal  entered | at our needs  worth  read  fits | tapes");
    // Each need man: the day he entered and the day of his first read.
    let mut need: std::collections::HashMap<usize, (Date, Option<Date>)> = std::collections::HashMap::new();
    let mut signed: Vec<(String, bool)> = Vec::new();
    let mut entered_all = 0usize;
    let end = Date::ymd(2026, 2, 1);
    while w.today < end {
        let outside: Vec<(usize, u32)> = w
            .portal_pending
            .iter()
            .filter(|&&i| w.people[i].college.is_some_and(|c| c != mine))
            .map(|&i| (i, w.people[i].player.id))
            .collect();
        let day = w.today;
        w.advance_day();
        for (i, id) in outside {
            if w.people.get(i).is_some_and(|p| p.player.id == id && p.college == Some(mine)) {
                let looked = w
                    .scouting
                    .dept
                    .looks
                    .get(&id)
                    .is_some_and(|v| v.iter().any(|l| l.kind == Kind::PortalFilm && l.date <= day));
                let p = &w.people[i];
                signed.push((format!("{} ({})", p.name, p.player.position.name()), looked));
            }
        }
        let entered =
            w.portal_pending.iter().filter(|&&i| w.people[i].cal.portal.is_some_and(|e| e.entered == day)).count();
        entered_all += entered;
        let Some(b) = portal_tape::board(&w) else { continue };
        for e in &b.entrants {
            let came = w.people[e.i].cal.portal.map_or(day, |x| x.entered);
            let r = need.entry(e.i).or_insert((came, None));
            if r.1.is_none() && e.read.is_some() {
                r.1 = Some(day);
            }
        }
        let tapes_today: usize = w
            .scouting
            .dept
            .looks
            .values()
            .map(|v| v.iter().filter(|l| l.kind == Kind::PortalFilm && l.date == day).count())
            .sum();
        println!(
            "{}  {:>9}  {:>7} | {:>12}  {:>5}  {:>4}  {:>4} | {:>5}",
            crate::calendar::date_text(day),
            w.portal_pending.len(),
            entered,
            b.entrants.len(),
            b.entrants.iter().filter(|e| e.worth).count(),
            b.entrants.iter().filter(|e| e.read.is_some()).count(),
            b.entrants.iter().filter(|e| e.fit).count(),
            tapes_today
        );
    }
    let read = need.values().filter(|x| x.1.is_some()).count();
    let by_next = need.values().filter(|x| x.1.is_some_and(|r| r.0 <= x.0.add(1).0)).count();
    println!(
        "entrants in January: {entered_all}; at your needs: {}, read by your staff: {read}, by the day after they entered: {by_next}",
        need.len()
    );
    for (name, looked) in &signed {
        println!("signed by your staff: {name}, watched first: {looked}");
    }
    assert!(signed.iter().all(|s| s.1), "every man your staff signs it watched first");
}

/// Developer's loop DL7: the portal's tape goes best first by your staff's
/// own read where its file has a written report on a man (from his
/// recruitment, an earlier tape), else by the public's.
#[test]
fn the_tape_goes_by_your_staffs_read_where_it_has_one() {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let i = (0..w.people.len())
        .find(|&i| !w.scouting.dept.looks.contains_key(&w.people[i].player.id))
        .expect("a man nobody of yours has looked at");
    let id = w.people[i].player.id;
    assert_eq!(
        portal_tape::order_read(&w, mine, i),
        crate::world::scouting::file::public_read(&w, i),
        "no report: the public's read"
    );
    let man = w.programs[mine].head_coach.unwrap();
    let today = w.today;
    crate::world::scouting::dept::add(&mut w, id, COACH + man as u32, Kind::CollegeFilm, today.add(-40));
    let (_, _, f) = crate::world::scouting::readers::read(&w, Staff::Program(mine), id).expect("his report is written");
    assert_eq!(portal_tape::order_read(&w, mine, i), f.now, "your staff's own read");
}
