//! The coaching carousel's minor bugs before the world rebuild: a coach's
//! jobs close on the season he last coached (128). A staff seat waits for
//! its team's next head coach, and your start holds the jobs your team
//! filled since its last season (Cain 2026-12-09).

use crate::world::coach::{Employer, Role};
use crate::world::folk::{Team, facts};
use crate::world::front_office::market;
use crate::world::seat::Job;
use crate::world::staff::{
    LET_GO_FOR_YOU, Opening, REPLACED_BEFORE_A_GAME, college_roles, college_searches_day, fill_now, hire, holder,
    leave, prestige_of, schedule_search, searches,
};
use crate::world::{World, WorldOptions};

fn tiny() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

/// A head coach of a program (the first, or the first other than `not`).
fn head_of(w: &World, not: Option<usize>) -> (usize, usize) {
    (0..w.programs.len())
        .filter(|&p| Some(p) != not)
        .find_map(|p| w.programs[p].head_coach.map(|c| (p, c)))
        .expect("a staffed program")
}

/// 128: a move between the Super Bowl and fall camp closes the old job with
/// the season he last coached, the year his new job begins, so the two never
/// overlap by a season; a high school head coach moving to a college staff
/// the same spring does the same. Once fall camp opens, the season under way
/// is his.
#[test]
fn a_spring_move_closes_the_old_job_with_the_season_he_last_coached() {
    let mut w = tiny();
    let year = w.year;
    w.today = w.dates.fall_camp.add(-60);
    let (p, c) = head_of(&w, None);
    let (q, d) = head_of(&w, Some(p));
    leave(&mut w, d, "fired");
    leave(&mut w, c, "left for another job");
    hire(&mut w, c, Employer::College(q), Role::HeadCoach);
    let old = w.coaches[c].history.last().unwrap().clone();
    assert_eq!(old.employer, Employer::College(p));
    assert_eq!(old.to, year - 1, "his last season was last fall's");
    assert_eq!(w.coaches[c].job.unwrap().since, old.to, "the new job begins the year the old one ends");

    let h = (0..w.high_schools.len()).find(|&h| w.high_schools[h].coach.is_some()).unwrap();
    let k = w.high_schools[h].coach.unwrap();
    leave(&mut w, k, "left for another job");
    hire(&mut w, k, Employer::College(p), Role::HeadCoach);
    let hs = w.coaches[k].history.last().unwrap().clone();
    assert_eq!(hs.employer, Employer::HighSchool(h));
    assert_eq!(hs.to, w.coaches[k].job.unwrap().since);

    // In the season, the year is the season's.
    w.today = w.dates.fall_camp.add(30);
    leave(&mut w, k, "fired during the season");
    assert_eq!(w.coaches[k].history.last().unwrap().to, year);
}

fn searching(w: &World, e: Employer, r: Role) -> bool {
    searches(w).iter().any(|s| s.0 == e && s.1 == r)
}

/// Cain 2026-12-09: no school hires a coordinator for a head coach it
/// hasn't hired yet. A seat that opens with the head job empty starts no
/// search and nobody fills it; the new head coach's arrival opens it, and
/// a head coach who leaves takes his searches with him.
#[test]
fn a_staff_seat_waits_for_the_new_head_coach() {
    let mut w = tiny();
    w.today = w.dates.fbs_regular_end.add(3);
    let (p, head) = head_of(&w, None);
    let e = Employer::College(p);
    let prestige = prestige_of(&w, e);
    let oc = w.programs[p].oc.expect("an offensive coordinator");
    leave(&mut w, head, "fired");
    leave(&mut w, oc, "left for another job");
    schedule_search(&mut w, Opening { employer: e, role: Role::OffensiveCoordinator, prestige });
    assert!(!searching(&w, e, Role::OffensiveCoordinator), "a search started with no head coach");
    fill_now(&mut w, e, Role::OffensiveCoordinator, prestige);
    assert!(holder(&w, e, Role::OffensiveCoordinator).is_none(), "the athletic director hired his coordinator");

    fill_now(&mut w, e, Role::HeadCoach, prestige);
    assert!(holder(&w, e, Role::HeadCoach).is_some(), "the head job was filled");
    for r in college_roles().skip(1) {
        assert!(holder(&w, e, r).is_some() || searching(&w, e, r), "{r:?}: neither his man nor his search");
    }
    college_searches_day(&mut w, true);
    for r in college_roles() {
        assert!(holder(&w, e, r).is_some(), "{r:?} empty after the searches decided");
    }

    let pos = college_roles().last().unwrap();
    let man = holder(&w, e, pos).unwrap();
    leave(&mut w, man, "left for another job");
    schedule_search(&mut w, Opening { employer: e, role: pos, prestige });
    assert!(searching(&w, e, pos), "a head coach searches for his own staff");
    let head = holder(&w, e, Role::HeadCoach).unwrap();
    leave(&mut w, head, "left for another job");
    assert!(
        searches(&w).iter().all(|s| s.0 != e || s.1 == Role::HeadCoach),
        "his searches outlived him: {:?}",
        searches(&w)
    );
}

/// Cain 2026-12-09 ("postpone the new hiring to when i start"): a school
/// changed its head coach after its season and hired a coordinator under
/// him; you start there in its place. Both men it brought in leave before
/// you arrive (no buyout on your books), the coordinator who coached its
/// season stays until you decide, its searches end, and the man you
/// replaced is the one who coached its players.
#[test]
fn your_start_holds_the_jobs_filled_since_the_last_season() {
    let mut w = tiny();
    w.today = w.dates.fbs_regular_end.add(20);
    let (p, old) = head_of(&w, None);
    let e = Employer::College(p);
    let dc = w.programs[p].dc.expect("a defensive coordinator");
    let (q, h) = head_of(&w, Some(p));
    leave(&mut w, old, "fired");
    leave(&mut w, h, "left for another job");
    hire(&mut w, h, e, Role::HeadCoach);
    let oc = w.programs[p].oc.expect("an offensive coordinator");
    leave(&mut w, oc, "left for another job");
    let new_oc = (0..w.programs.len()).filter(|&x| x != p && x != q).find_map(|x| w.programs[x].oc).unwrap();
    leave(&mut w, new_oc, "left for another job");
    hire(&mut w, new_oc, e, Role::OffensiveCoordinator);
    let pos = college_roles().last().unwrap();
    if let Some(c) = holder(&w, e, pos) {
        leave(&mut w, c, "left for another job");
    }
    let prestige = prestige_of(&w, e);
    schedule_search(&mut w, Opening { employer: e, role: pos, prestige });
    assert!(searching(&w, e, pos), "the new head coach's search is under way");

    let you = w.start_career(&crate::tests::legacy::you(), Job::College(p), 7);
    assert_eq!(holder(&w, e, Role::HeadCoach), Some(you));
    assert_eq!(w.coaches[h].history.last().unwrap().ended, REPLACED_BEFORE_A_GAME);
    assert_eq!(w.coaches[new_oc].history.last().unwrap().ended, LET_GO_FOR_YOU);
    assert!(holder(&w, e, Role::OffensiveCoordinator).is_none(), "the seat is yours to fill");
    assert_eq!(holder(&w, e, Role::DefensiveCoordinator), Some(dc), "the men who coached its season stay");
    assert!(searches(&w).iter().all(|s| s.0 != e), "a search at your school outlived your start");
    let before = facts::predecessor(&w, Team::College(p), you).map(|x| x.0);
    assert_eq!(before, Some(w.coaches[old].id), "the man you replaced is the one who coached its season");
}

/// The same at an NFL club: a coordinator hired after Black Monday leaves
/// before you start, the one who coached its season stays.
#[test]
fn an_nfl_start_holds_the_coordinator_hired_since_the_season() {
    let mut w = tiny();
    w.today = w.dates.black_monday.add(20);
    let t = (0..w.nfl.len())
        .find(|&t| {
            crate::world::franchise::active_in(&w, t, w.year)
                && w.nfl[t].head_coach.is_some()
                && w.nfl[t].oc.is_some()
                && w.nfl[t].dc.is_some()
        })
        .expect("a staffed club");
    let e = Employer::Nfl(t);
    let dc = w.nfl[t].dc.unwrap();
    let oc = w.nfl[t].oc.unwrap();
    leave(&mut w, oc, "fired");
    let new_oc = (0..w.programs.len()).find_map(|x| w.programs[x].oc).unwrap();
    leave(&mut w, new_oc, "left for another job");
    hire(&mut w, new_oc, e, Role::OffensiveCoordinator);

    let you = w.start_career(&crate::tests::legacy::you(), Job::Nfl(t), 7);
    assert_eq!(holder(&w, e, Role::HeadCoach), Some(you));
    assert_eq!(w.coaches[new_oc].history.last().unwrap().ended, LET_GO_FOR_YOU);
    assert!(holder(&w, e, Role::OffensiveCoordinator).is_none(), "the seat is yours to fill");
    assert_eq!(holder(&w, e, Role::DefensiveCoordinator), Some(dc));
}

/// Your name in for a coordinator's job at a school with no head coach
/// waits for its new head coach: nobody is hired today and the job stays
/// on your market with your name in.
#[test]
fn an_application_waits_for_the_new_head_coach() {
    let mut w = crate::tests::legacy::seat("college");
    let yours = w.seat.as_ref().and_then(|s| s.program);
    let (q, h) = head_of(&w, yours);
    let e = Employer::College(q);
    let oc = w.programs[q].oc.expect("an offensive coordinator");
    leave(&mut w, h, "fired");
    leave(&mut w, oc, "left for another job");
    let said = market::apply(&mut w, e, Role::OffensiveCoordinator).expect("the job is open");
    assert!(said.contains("waits for their new head coach"), "{said}");
    assert!(holder(&w, e, Role::OffensiveCoordinator).is_none(), "hired before the head coach");
    assert!(
        market::openings(&w).iter().any(|o| o.employer == e && o.role == Role::OffensiveCoordinator && o.applied),
        "the job left your market"
    );
}
