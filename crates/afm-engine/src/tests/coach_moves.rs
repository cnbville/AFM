//! What a move means for a coach by its distance (`world/staff/moves.rs`,
//! local high school hires): his house stays while he can drive to the job,
//! a nearby offer costs him less than one across the state on both roads (a
//! search's and yours), a teacher crossing a state line leaves his license,
//! a high school head coach calls his own men, and walk-ons coach only where
//! the state lets them.

use super::legacy::seat;
use crate::calendar::Date;
use crate::world::World;
use crate::world::coach::{Employer, Group, Role, Stint};
use crate::world::folk::Team;
use crate::world::hs_assistants::{self as hsa, Who};
use crate::world::staff::{self, Opening, moves};

fn mine(w: &World) -> usize {
    match Team::seat(w) {
        Some(Team::High(h)) => h,
        _ => panic!("a high school seat"),
    }
}

/// Puts a high school in a town, before anyone has asked where it is.
fn put(w: &mut World, h: usize, code: &str, town: &str) {
    w.kept = Default::default();
    w.high_schools[h].state = crate::world::geo::state_index(code).unwrap();
    w.high_schools[h].town = town.into();
}

/// Schools the game runs with a head coach and both coordinators.
fn full_schools(w: &World, not: usize) -> Vec<usize> {
    (0..w.high_schools.len())
        .filter(|&s| {
            let h = &w.high_schools[s];
            s != not && h.coach.is_some() && h.oc.is_some() && h.dc.is_some()
        })
        .collect()
}

fn stint(e: Employer, role: Role, from: i32, to: i32) -> Stint {
    Stint { employer: e, role, from, to, wins: 0, losses: 0, titles: 0, ended: "left for another job" }
}

#[test]
fn a_move_costs_by_the_miles() {
    assert_eq!(moves::uprooted(10.0), 0.0);
    assert_eq!(moves::uprooted(25.0), 0.0);
    assert!((moves::uprooted(50.0) - 0.5).abs() < 1e-9);
    assert_eq!(moves::uprooted(300.0), 1.0);
    assert!((moves::cost(0.0) - moves::LEAVING).abs() < 1e-9);
    assert_eq!(moves::cost(1.0), 1.0);
}

#[test]
fn his_house_stays_while_he_can_drive() {
    let mut w = seat("hs");
    let v = full_schools(&w, mine(&w));
    let (a, b, d) = (v[0], v[1], v[2]);
    put(&mut w, a, "TX", "Houston");
    put(&mut w, b, "TX", "Katy");
    put(&mut w, d, "TX", "El Paso");
    let c = w.high_schools[b].oc.unwrap();
    let y = w.year;
    w.coaches[c].history = vec![stint(Employer::HighSchool(a), Role::OffensiveCoordinator, y - 9, y - 3)];
    w.coaches[c].job.as_mut().unwrap().since = y - 3;
    let h = moves::house(&w, c).unwrap();
    assert_eq!((h.job, h.since), (Employer::HighSchool(a), y - 9), "Katy is a drive from his house in Houston");
    let home = crate::world::folk::coach_life::household(&w, c);
    assert_eq!((home.moves, home.since), (0, y - 9));
    assert_eq!(moves::uproots(&w, c, Employer::HighSchool(b)), 0.0);
    assert!(moves::moves_house(&w, c, Employer::HighSchool(d)));
    // The same job across the state moved him.
    put(&mut w, b, "TX", "El Paso");
    assert_eq!(moves::house(&w, c).unwrap().since, y - 3);
}

/// Your offer to the same man for the same job, from schools at three
/// distances: the nearer it is the better it weighs, and the state line
/// costs a teacher something of its own.
#[test]
fn your_offer_weighs_the_miles() {
    let mut w = seat("hs");
    let h = mine(&w);
    let s = full_schools(&w, h)[0];
    let c = w.high_schools[s].oc.unwrap();
    let r = Role::OffensiveCoordinator;
    let mut at = |a: (&str, &str), b: (&str, &str)| {
        put(&mut w, s, a.0, a.1);
        put(&mut w, h, b.0, b.1);
        let pay = hsa::set_pay(&w, h, c, r);
        let t = crate::world::folk::hiring::Terms { salary: pay, years: 1, ..Default::default() };
        crate::world::folk::hiring::weigh(&w, c, r, &t, pay)
    };
    let near = at(("OH", "Cincinnati"), ("OH", "Hamilton"));
    let long = at(("OH", "Cincinnati"), ("OH", "Dayton"));
    let far = at(("OH", "Cincinnati"), ("OH", "Cleveland"));
    assert!(near.score > long.score && long.score > far.score, "{} {} {}", near.score, long.score, far.score);
    assert!(near.score - far.score > 0.15, "a house is worth something: {} {}", near.score, far.score);
    assert!(far.parts.iter().any(|p| p.1.contains("move his home about 200 miles")), "{:?}", far.parts);
    assert!(!near.parts.iter().any(|p| p.1.contains("move his home")));
    // Across the river: no house to move, but his license stays in Ohio.
    let over = at(("OH", "Cincinnati"), ("KY", "Covington"));
    let license = over.parts.iter().find(|p| p.1.contains("license and pension are in Ohio")).expect("his license");
    assert!(license.0 < -0.02);
    assert!(!over.parts.iter().any(|p| p.1.contains("move his home")));
    assert!(!near.parts.iter().any(|p| p.1.contains("license")));
}

/// A search's offer to a sitting head coach at a school like his own: more
/// say yes across town than across the state.
#[test]
fn a_search_across_town_gets_more_yeses() {
    let mut w = seat("hs");
    let h = mine(&w);
    let v = full_schools(&w, h);
    let s = v[0];
    let men: Vec<usize> = v[1..].iter().copied().take(60).collect();
    let mut yes = |town: &str| {
        let mut n = 0;
        for &q in &men {
            put(&mut w, q, "TX", town);
        }
        put(&mut w, s, "TX", "Houston");
        for &q in &men {
            let c = w.high_schools[q].coach.unwrap();
            w.coaches[c].history.clear();
            w.coaches[c].job.as_mut().unwrap().since = w.year - 4;
            let prestige = staff::employer_prestige(&w, Employer::HighSchool(q)) + 0.02;
            let o = Opening { employer: Employer::HighSchool(s), role: Role::HeadCoach, prestige };
            n += (0..20).filter(|_| staff::weigh_offer(&mut w, c, o).is_some()).count();
        }
        n
    };
    let (near, far) = (yes("Katy"), yes("El Paso"));
    assert!(near as f64 > 1.3 * far as f64, "{near} near, {far} far, of {}", 20 * men.len());
    assert!(far > 0, "some still go");
}

/// A high school head coach calls the man who learned under him, wherever
/// he lives in the state, before a stranger across it.
#[test]
fn a_high_school_head_coach_calls_his_own_men() {
    let mut w = seat("hs");
    let h = mine(&w);
    let v = full_schools(&w, h);
    let (s, a, b) = (v[0], v[1], v[2]);
    put(&mut w, s, "TX", "Houston");
    put(&mut w, a, "TX", "El Paso");
    put(&mut w, b, "TX", "El Paso");
    let head = w.high_schools[s].coach.unwrap();
    let (his, other) = (w.high_schools[a].oc.unwrap(), w.high_schools[b].oc.unwrap());
    // Nobody else in the state is out of work.
    for c in 0..w.coaches.len() {
        if w.coaches[c].job.is_none() {
            w.coaches[c].retired = true;
        }
    }
    let g = |w: &mut World, c: usize| {
        w.coaches[c].came_up = Group::QB;
        w.coaches[c].born = Date::ymd(w.year - 40, 1, 1);
        w.coaches[c].age = 40;
        staff::leave(w, c, "let go by the new head coach");
    };
    g(&mut w, his);
    g(&mut w, other);
    w.coaches[his].mentor = Some(head);
    w.coaches[other].reputation = w.coaches[his].reputation + 6.0;
    // Every other seat stays filled; his is open.
    for q in [a, b] {
        w.high_schools[q].coach = None;
    }
    let oc = w.high_schools[s].oc.unwrap();
    staff::leave(&mut w, oc, "retired");
    w.coaches[oc].retired = true;
    for _ in 0..40 {
        if let Some(x) = w.high_schools[s].oc {
            assert_ne!(x, other, "his own man first");
            if x == his {
                return;
            }
            staff::leave(&mut w, x, "retired");
            w.coaches[x].retired = true;
        }
        staff::hs_staff_year(&mut w);
    }
    panic!("he never called his own man");
}

/// Texas has no walk-ons, most states do, and New York takes one only when
/// no certified teacher can have the job.
#[test]
fn walk_ons_coach_only_where_the_state_lets_them() {
    let mut w = seat("hs");
    let h = mine(&w);
    w.high_schools[h].private = false;
    w.today = Date::ymd(w.year, 3, 2);
    let rooms: Vec<Role> = Group::ALL.into_iter().map(Role::PositionCoach).collect();
    // The drawn applicants over some springs: (walk-ons, those blocked by the state).
    let mut drawn = |code: &str| {
        w.high_schools[h].state = crate::world::geo::state_index(code).unwrap();
        let y = w.year;
        let (mut n, mut no) = (0, 0);
        for k in 0..12 {
            w.year = y + k;
            for &r in &rooms {
                for a in hsa::applicants(&w, r) {
                    if matches!(a.who, Who::Drawn(_)) && a.subject.is_none() {
                        n += 1;
                        no += usize::from(a.blocked.is_some_and(|b| b.contains("teaching certificate")));
                    }
                }
            }
        }
        w.year = y;
        let staff = w.hire_hs_staff(h).iter().filter(|a| a.coach.is_none() && a.subject.is_none()).count();
        (n, no, staff)
    };
    assert_eq!(drawn("TX"), (0, 0, 0), "school employees only");
    let ga = drawn("GA");
    assert!(ga.0 > 0 && ga.1 == 0, "Georgia's community coaches: {ga:?}");
    let ny = drawn("NY");
    assert!(ny.1 > 0 && ny.1 <= ny.0 && ny.2 == 0, "New York's last resort: {ny:?}");
    // A coach of the world with no certificate, by the same rule.
    let c = w.programs.iter().find_map(|p| p.oc).unwrap();
    w.coaches[c].history.clear();
    staff::leave(&mut w, c, "fired");
    w.high_schools[h].state = crate::world::geo::state_index("TX").unwrap();
    let no = hsa::barred(&w, h, c).expect("he can't walk on in Texas");
    assert!(no.contains("Texas lets a public school's team have only full-time school employees"), "{no}");
}
