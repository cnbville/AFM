//! The summer takeover (summer start lane SS2, `docs/design/summer-start.md`):
//! a start after spring ball keeps the staff the old coach hired in the
//! winter (gap 1), a hire's coaching-change window follows the rule of its
//! day (gap 2, question 13), and AI programs lose a head coach between
//! spring ball and the season with an interim for the season (question 12).

use crate::calendar::Date;
use crate::world::coach::{Employer, Role};
use crate::world::seat::Job;
use crate::world::staff::{
    SUMMER_FAMILY, SUMMER_FOR_CAUSE, SUMMER_HEALTH, SUMMER_RESIGNED, SUMMER_RETIRED, college_searches_day, hire,
    hire_window_days, holder, leave, searches, summer_exits,
};
use crate::world::{World, WorldOptions};

/// A tiny world standing in `season`'s football year (an empty world's
/// clock starts its spin-up years before its start year).
fn tiny(season: i32) -> World {
    let start_year = season + crate::world::SPIN_UP_YEARS as i32;
    let w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year, ..Default::default() });
    assert_eq!(w.dates.season, season);
    w
}

fn summer_reason(why: &str) -> bool {
    [SUMMER_FOR_CAUSE, SUMMER_RESIGNED, SUMMER_RETIRED, SUMMER_HEALTH, SUMMER_FAMILY].contains(&why)
}

/// A head coach of a program (the first, or the first other than those in `not`).
fn head_of(w: &World, not: &[usize]) -> (usize, usize) {
    (0..w.programs.len())
        .filter(|p| !not.contains(p))
        .find_map(|p| w.programs[p].head_coach.map(|c| (p, c)))
        .expect("a staffed program")
}

/// Gap 2 and question 13: the window a hire opens reads the rule in force
/// on the hire's day. A July 2025 hire still falls under the windows era's
/// 30 days; from the 2026 cycle only a hire between 2 January and 30 June
/// opens one, 15 days.
#[test]
fn a_hires_window_follows_the_rule_of_its_day() {
    let mut w = tiny(2025);
    for (d, want) in [
        (Date::ymd(2025, 3, 10), Some(30)),
        (Date::ymd(2025, 7, 14), Some(30)),
        (Date::ymd(2025, 12, 1), None),
        (Date::ymd(2026, 1, 1), None),
        (Date::ymd(2026, 1, 2), Some(15)),
        (Date::ymd(2026, 1, 20), Some(15)),
    ] {
        w.today = d;
        assert_eq!(hire_window_days(&w), want, "a hire on {d:?}");
    }
    let mut w = tiny(2026);
    for (d, want) in
        [(Date::ymd(2026, 6, 30), Some(15)), (Date::ymd(2026, 7, 1), None), (w.dates.fbs_regular_end.add(3), None)]
    {
        w.today = d;
        assert_eq!(hire_window_days(&w), want, "a hire on {d:?}");
    }
}

/// Question 13 for the AI side: from the 2026 cycle the carousel opens no
/// December window; a December hire's players wait for the January window,
/// and a hire after 2 January opens his players' own fifteen days.
#[test]
fn ai_hires_open_windows_only_between_january_and_june() {
    let mut w = tiny(2030);
    w.today = w.dates.fbs_regular_end.add(3);
    let (p, a) = head_of(&w, &[]);
    let (q, b) = head_of(&w, &[p]);
    let (_, c) = head_of(&w, &[p, q]);
    leave(&mut w, a, "fired");
    leave(&mut w, b, "fired");
    assert!(w.late_windows.iter().any(|x| x.0 == p && x.1.is_none()), "the change waits for its hire");
    // A December hire: no window of his own.
    leave(&mut w, c, "left for another job");
    hire(&mut w, c, Employer::College(p), Role::HeadCoach);
    assert!(!w.late_windows.iter().any(|x| x.0 == p), "a December hire opened a window");
    // A January hire: his players' fifteen days, five days on.
    w.today = Date::ymd(w.year + 1, 1, 10);
    hire(&mut w, a, Employer::College(q), Role::HeadCoach);
    let open = w.today.add(5);
    assert!(w.late_windows.contains(&(q, Some((open, open.add(14))))), "{:?}", w.late_windows);
}

/// Gap 1: a start after spring ball keeps the men the old coach hired in
/// the winter (they coached spring ball with the players), and the man you
/// replace leaves for a summer exit's reason. Gap 6: your job counts from
/// the season you coach.
#[test]
fn a_summer_start_keeps_the_staff_hired_in_the_winter() {
    let mut w = tiny(2030);
    w.today = w.dates.spring_practice.0.add(-20);
    let (p, old) = head_of(&w, &[]);
    let e = Employer::College(p);
    let (q, h) = head_of(&w, &[p]);
    leave(&mut w, old, "fired");
    leave(&mut w, h, "left for another job");
    hire(&mut w, h, e, Role::HeadCoach);
    let oc = w.programs[p].oc.expect("an offensive coordinator");
    leave(&mut w, oc, "left for another job");
    let new_oc = (0..w.programs.len()).filter(|&x| x != p && x != q).find_map(|x| w.programs[x].oc).unwrap();
    leave(&mut w, new_oc, "left for another job");
    hire(&mut w, new_oc, e, Role::OffensiveCoordinator);

    w.today = w.dates.fall_camp.add(-21);
    let you = w.start_career(&crate::tests::legacy::you(), Job::College(p), 7);
    assert_eq!(holder(&w, e, Role::HeadCoach), Some(you));
    assert_eq!(holder(&w, e, Role::OffensiveCoordinator), Some(new_oc), "the winter's hire is a holdover");
    let ended = w.coaches[h].history.last().unwrap().ended;
    assert!(summer_reason(ended), "the man you replaced left as {ended:?}");
    let job = w.coaches[you].job.unwrap();
    assert_eq!(job.first, w.year, "your first season is this fall's");
    assert_eq!(job.since, w.year - 1, "hired in the offseason, as a winter hire is");
}

/// Question 12: AI programs lose a head coach between spring ball and the
/// season, at about one in 130 programs a summer; the staff's best
/// coordinator coaches the season as the interim, and the search waits for
/// the regular season's end, even through fall camp.
#[test]
fn ai_programs_lose_head_coaches_in_the_summer_with_an_interim_for_the_season() {
    let mut w = tiny(2030);
    w.recording = true;
    let heads: Vec<Option<usize>> = w.programs.iter().map(|p| p.head_coach).collect();
    let staffed = heads.iter().flatten().count();
    let mut d = w.dates.spring_game.add(1);
    while d < w.dates.fall_camp {
        w.today = d;
        summer_exits(&mut w);
        d = d.add(1);
    }
    let gone: Vec<usize> =
        (0..w.programs.len()).filter(|&p| heads[p].is_some() && w.programs[p].head_coach.is_none()).collect();
    let expect = staffed as f64 / 130.0;
    assert!(!gone.is_empty() && (gone.len() as f64) < 4.0 * expect + 3.0, "{} of {staffed} left", gone.len());
    for &p in &gone {
        let i = w.programs[p].sideline.expect("an interim for the season");
        let role = w.coaches[i].job.unwrap().role;
        assert!(w.coaches[i].job.unwrap().employer == Employer::College(p) && role != Role::HeadCoach);
        let last = w.coaches[heads[p].unwrap()].history.last().unwrap();
        assert!(last.employer == Employer::College(p) && summer_reason(last.ended), "{:?}", last.ended);
    }
    let p = gone[0];
    w.today = w.dates.fall_camp;
    college_searches_day(&mut w, true);
    assert!(w.programs[p].head_coach.is_none(), "fall camp filled the job over its interim");
    let s = searches(&w).into_iter().find(|s| s.0 == Employer::College(p) && s.1 == Role::HeadCoach).unwrap();
    assert!(s.2 > w.dates.fbs_regular_end, "the search decides after the regular season");
}
