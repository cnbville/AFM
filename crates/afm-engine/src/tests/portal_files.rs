//! Every college staff watches the men in the portal before it offers them
//! (the final college pass, piece 29): its own people's looks, as many as
//! their hours allow, its own grade of each man, and that grade behind who
//! goes after him and the role he is told.

use super::legacy::seat;
use super::portal_tape::{enter, kickers, open, world};
use crate::player::PlayingTime;
use crate::world::data::Division;
use crate::world::recruiting::portal_files::{self, CALL_DAYS};
use crate::world::scouting::readers::{self, COACH, PERSONNEL, Staff};
use crate::world::scouting::{Kind, dept, file, footage, portal_tape};
use crate::world::{Stage, World, ncaa, recruiting};

/// Everyone's portal: `n` kickers whose season read 85 in it from today, and
/// the programs that aren't yours.
fn portal(n: usize) -> (World, usize, Vec<usize>, Vec<usize>) {
    let (mut w, mine, free, others) = world(6);
    let ks = kickers(&mut w, &free, &others, n);
    for &i in &ks {
        w.people[i].last_performance = Some(85.0).into();
    }
    open(&mut w);
    (w, mine, ks, others)
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

/// The programs whose staffs have watched him, with their grades.
fn staffs(w: &World, i: usize) -> Vec<(usize, f64, Vec<u32>)> {
    (0..w.programs.len())
        .filter_map(|j| portal_files::watched(w, j, id(w, i)).map(|(grade, who)| (j, grade, who)))
        .collect()
}

fn after(w: &World, i: usize) -> Vec<usize> {
    recruiting::portal_race(w, i).into_iter().map(|r| r.0).collect()
}

/// The grade is your own file's read, bit for bit: the portal's staffs work
/// with the reads your screens show, not with a second system.
#[test]
fn the_portals_read_of_a_man_is_the_files_own() {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let staff = Staff::Program(mine);
    let coach = COACH + w.programs[mine].head_coach.unwrap() as u32;
    let men: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::College && w.people[i].college.is_some_and(|c| c != mine))
        .step_by(97)
        .take(60)
        .collect();
    assert!(men.len() > 30, "{} college men to read", men.len());
    let today = w.today;
    for (n, &i) in men.iter().enumerate() {
        let id = id(&w, i);
        dept::file(&mut w, id, PERSONNEL, Kind::PortalFilm, today);
        if n % 2 == 0 {
            dept::file(&mut w, id, coach, Kind::PortalFilm, today);
        }
    }
    for &i in &men {
        let (who, looks, _) = readers::evidence(&w, staff, id(&w, i));
        let norms = readers::norms(&w, i);
        let whole = file::read(&w, i, &who, &looks, &norms, 10.0, Some(today));
        let now = file::now_read(&w, i, &footage::footage(&w, i), &who, &looks, &norms);
        assert_eq!(now, whole.now, "{}", w.people[i].name);
    }
}

#[test]
fn every_staff_watches_for_itself_and_makes_its_own_grade() {
    let (mut w, mine, ks, _) = portal(3);
    for &i in &ks {
        enter(&mut w, i);
    }
    let today = w.today;
    assert!(staffs(&w, ks[0]).is_empty(), "no night at the tape yet");
    portal_files::night(&mut w, today);
    for &i in &ks {
        let v = staffs(&w, i);
        assert!(v.len() > 20, "a good kicker is watched all over the country: {}", v.len());
        assert!(v.iter().all(|x| x.0 != mine), "your staff's looks are in your file");
        assert!(v.iter().all(|x| ncaa::takes_transfers(&w.programs[x.0])), "an academy takes no transfers");
        let (lo, hi) = v.iter().fold((99.0f64, 0.0f64), |a, x| (a.0.min(x.1), a.1.max(x.1)));
        assert!(hi - lo > 1.0, "the staffs don't all see the same man: {lo:.1} to {hi:.1}");
        for (j, _, who) in &v {
            assert!((1..=2).contains(&who.len()), "one look or two at program {j}: {who:?}");
        }
    }
    // A second night: whoever hadn't, his position coach too, and never a
    // third look; a man who has left the pool drops out of the files.
    let gone = ks[2];
    w.people[gone].cal.portal = None;
    w.portal_pending.retain(|&i| i != gone);
    w.today = today.add(1);
    portal_files::night(&mut w, today.add(1));
    assert!(staffs(&w, gone).is_empty(), "he is out of the pool");
    let v = staffs(&w, ks[0]);
    assert!(v.iter().all(|x| x.2.len() <= 2));
    assert!(v.iter().any(|x| x.2.len() == 2), "a coach watched him after a staffer did");
}

/// A staff gets to as many men as its people's hours allow, whatever the
/// portal holds.
#[test]
fn a_crowded_day_is_more_than_a_staff_can_watch() {
    let (mut w, _, ks, others) = portal(100);
    for &i in &ks {
        enter(&mut w, i);
    }
    let today = w.today;
    portal_files::night(&mut w, today);
    let seen = |w: &World, j: usize| ks.iter().filter(|&&i| portal_files::watched(w, j, id(w, i)).is_some()).count();
    let first: Vec<usize> = others.iter().map(|&j| seen(&w, j)).collect();
    assert!(first.iter().any(|&n| n > 0));
    assert!(first.iter().all(|&n| n < ks.len()), "nobody gets through a hundred in a day: {first:?}");
    w.today = today.add(1);
    portal_files::night(&mut w, today.add(1));
    let second: usize = others.iter().map(|&j| seen(&w, j)).sum();
    assert!(second > first.iter().sum(), "the next night they get to more of them");
}

#[test]
fn after_his_first_days_only_a_staff_that_watched_him_is_after_him() {
    let (mut w, mine, ks, others) = portal(2);
    let (a, b) = (ks[0], ks[1]);
    enter(&mut w, a);
    let today = w.today;
    portal_files::night(&mut w, today);
    // He enters after the night's tape: nobody has watched him.
    enter(&mut w, b);
    assert!(!after(&w, a).is_empty());
    assert!(!after(&w, b).is_empty(), "his first days, staffs call on the season everyone saw");
    w.today = today.add(CALL_DAYS);
    let still = after(&w, a);
    assert!(!still.is_empty());
    for j in still {
        assert!(portal_files::watched(&w, j, id(&w, a)).is_some(), "program {j} is after a man it never watched");
    }
    assert!(after(&w, b).is_empty(), "nobody offers a man it never watched");
    // A coach he follows knows him.
    let home = w.people[b].college;
    let old = others.iter().copied().find(|&j| {
        Some(j) != home && j != mine && ncaa::takes_transfers(&w.programs[j]) && w.programs[j].plays(w.year + 1)
    });
    let who = id(&w, b);
    w.coach_follows.push((who, old.unwrap(), 0.5));
    assert_eq!(after(&w, b), vec![old.unwrap()]);
}

#[test]
fn a_staffs_grade_sets_his_role_and_whether_it_calls() {
    let (mut w, _, ks, _) = portal(1);
    let i = ks[0];
    enter(&mut w, i);
    let today = w.today;
    portal_files::night(&mut w, today);
    let who = id(&w, i);
    let j = after(&w, i).into_iter().find(|&j| w.programs[j].division == Division::FBS).unwrap();
    portal_files::regrade(&mut w, j, who, 99.0);
    let role = |w: &World| recruiting::portal_place(w, i, j).unwrap().0;
    assert_eq!(role(&w), PlayingTime::Starter, "nobody there is better than its staff thinks he is");
    assert!(after(&w, i).contains(&j));
    portal_files::regrade(&mut w, j, who, 20.0);
    assert_ne!(role(&w), PlayingTime::Starter);
    assert!(!after(&w, i).contains(&j), "its tape told it no, whatever his season says");
}

#[test]
fn an_older_save_catches_up_and_a_new_job_takes_the_looks() {
    let (mut w, _, ks, _) = portal(1);
    let i = ks[0];
    enter(&mut w, i);
    let today = w.today;
    w.today = today.add(2);
    portal_files::forget(&mut w);
    recruiting::market_after_load(&mut w);
    portal_files::after_load(&mut w);
    let v = staffs(&w, i);
    assert!(!v.is_empty(), "the nights since he entered are worked as the file loads");
    let (j, _, looks) = v[0].clone();
    portal_files::hand_over(&mut w, j);
    assert!(portal_files::watched(&w, j, id(&w, i)).is_none());
    let kept: Vec<u32> = w.scouting.dept.looks[&id(&w, i)]
        .iter()
        .filter(|l| l.kind == Kind::PortalFilm)
        .map(|l| l.who)
        .collect();
    assert_eq!(kept, looks, "your new staff's looks are in your file");
}

/// Staffs are at the tape on window days, the week after anyone enters and
/// Mondays while anyone is still looking.
#[test]
fn the_nights_staffs_are_at_the_tape() {
    use crate::calendar::Weekday;
    let (mut w, _, ks, _) = portal(1);
    enter(&mut w, ks[0]);
    let today = w.today;
    assert!(portal_tape::works(&w, today));
    let windows = crate::world::front_office::college::windows(&w);
    let quiet = |d: crate::calendar::Date| !windows.iter().any(|x| x.0 <= d && d <= x.1);
    let later: Vec<_> = (10..60).map(|k| today.add(k)).filter(|&d| quiet(d)).collect();
    assert!(!later.is_empty());
    for d in later {
        assert_eq!(portal_tape::works(&w, d), d.weekday() == Weekday::Mon, "{d}");
    }
    w.portal_pending.clear();
    assert!((10..60).map(|k| today.add(k)).filter(|&d| quiet(d)).all(|d| !portal_tape::works(&w, d)));
}
