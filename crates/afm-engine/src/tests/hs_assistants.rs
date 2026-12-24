//! Your high school staff (coaching careers gap 4, `world/hs_assistants.rs`):
//! the coordinators are the school's own coaches of the world, you
//! recommend and the principal hires, letting a man go opens his job, and
//! men retire, step away or are hired away.

use crate::calendar::Date;
use crate::world::World;
use crate::world::coach::{Employer, Group, Role};
use crate::world::folk::Team;
use crate::world::hs_assistants::{self as hsa, Who};

fn seat() -> (World, usize) {
    let w = super::legacy::seat("hs");
    let h = match Team::seat(&w) {
        Some(Team::High(h)) => h,
        _ => panic!("a high school seat"),
    };
    (w, h)
}

fn staff(w: &World) -> &Vec<crate::world::seat::HsAssistant> {
    &w.career.as_ref().unwrap().hs_staff
}

#[test]
fn your_coordinators_are_the_schools_own_coaches() {
    let (w, h) = seat();
    let s = &w.high_schools[h];
    for a in staff(&w).iter().filter(|a| a.coordinator.is_some()) {
        let c = a.coach.expect("a coordinator is a coach of the world");
        let seat = if a.coordinator == Some(true) { s.oc } else { s.dc };
        assert_eq!(seat, Some(c), "{} holds the school's seat", a.name);
        assert_eq!(w.coaches[c].job.map(|j| j.employer), Some(Employer::HighSchool(h)));
    }
    // Every seat the school has filled is on your list, once.
    for c in [s.oc, s.dc].into_iter().flatten() {
        assert_eq!(staff(&w).iter().filter(|a| a.coach == Some(c)).count(), 1);
    }
    // Slots are kept apart.
    let mut slots: Vec<u32> = staff(&w).iter().map(|a| a.slot).collect();
    slots.sort();
    slots.dedup();
    assert_eq!(slots.len(), staff(&w).len());
    assert!(staff(&w).len() <= hsa::stipends(&w, h));
}

#[test]
fn letting_a_teacher_go_opens_his_room_and_you_can_fill_it() {
    let (mut w, h) = seat();
    let a = staff(&w).iter().find(|a| a.coach.is_none()).cloned().expect("a position coach");
    let room = Role::PositionCoach(Group::ALL[a.group as usize]);
    let text = hsa::let_go(&mut w, a.slot).unwrap();
    assert!(text.contains(&a.name), "{text}");
    assert!(staff(&w).iter().all(|x| x.slot != a.slot));
    assert!(hsa::openings(&w, h).contains(&room), "his room is open");
    // Who applied: a man the principal can take is hired, a man with no
    // opening in his subject isn't.
    let list = hsa::applicants(&w, room);
    assert!(list.len() >= 4, "teachers and walk-ons apply");
    if let Some(no) = list.iter().find(|x| x.blocked.is_some()) {
        assert!(hsa::hire(&mut w, room, no.who.clone()).is_err(), "no opening, no hire");
    }
    let ok = list.iter().find(|x| x.blocked.is_none()).expect("someone the principal can hire").clone();
    let before = staff(&w).len();
    hsa::hire(&mut w, room, ok.who).unwrap();
    assert_eq!(staff(&w).len(), before + 1);
    let new = staff(&w).last().unwrap();
    assert_eq!(new.name, ok.name);
    assert!(new.coach.is_none(), "a position coach stays a teacher on your list");
    assert!(staff(&w).iter().filter(|x| x.slot == new.slot).count() == 1);
}

#[test]
fn letting_your_coordinator_go_puts_him_on_the_market() {
    let (mut w, h) = seat();
    let Some(a) = staff(&w).iter().find(|a| a.coordinator == Some(true)).cloned() else { return };
    let c = a.coach.unwrap();
    hsa::let_go(&mut w, a.slot).unwrap();
    assert!(w.coaches[c].job.is_none(), "out of work");
    assert_eq!(w.high_schools[h].oc, None);
    assert!(staff(&w).iter().all(|x| x.coach != Some(c)));
    assert!(hsa::openings(&w, h).contains(&Role::OffensiveCoordinator));
}

#[test]
fn a_position_coach_moves_up_to_coordinator() {
    let (mut w, h) = seat();
    if let Some(a) = staff(&w).iter().find(|a| a.coordinator == Some(true)).cloned() {
        hsa::let_go(&mut w, a.slot).unwrap();
    }
    let me = w.career.as_ref().unwrap().coach;
    let own = hsa::applicants(&w, Role::OffensiveCoordinator)
        .into_iter()
        .find(|x| matches!(x.who, Who::Own(_)))
        .expect("an offensive position coach of yours");
    let Who::Own(slot) = own.who else { unreachable!() };
    let key = staff(&w).iter().find(|a| a.slot == slot).unwrap().key();
    hsa::hire(&mut w, Role::OffensiveCoordinator, own.who.clone()).unwrap();
    let c = w.high_schools[h].oc.expect("the seat is filled");
    assert_eq!(w.coaches[c].name, own.name);
    assert_eq!(w.coaches[c].mentor, Some(me), "he joins your tree");
    let a = staff(&w).iter().find(|a| a.coach == Some(c)).expect("on your list as your coordinator");
    assert_eq!(a.coordinator, Some(true));
    assert_eq!((a.slot, a.key()), (slot, key), "the same man to the screens and the rulings");
}

#[test]
fn the_world_takes_your_coordinator_and_your_list_follows() {
    let (mut w, h) = seat();
    let Some(c) = w.high_schools[h].dc else { return };
    crate::world::staff::leave(&mut w, c, "retired");
    assert!(staff(&w).iter().all(|a| a.coach != Some(c)));
    assert!(hsa::openings(&w, h).contains(&Role::DefensiveCoordinator));
}

#[test]
fn an_old_teacher_retires_in_the_spring() {
    let (mut w, _) = seat();
    let a = staff(&w).iter().find(|a| a.coach.is_none()).cloned().expect("a position coach");
    let year = w.year;
    if let Some(x) = w.career.as_mut().unwrap().hs_staff.iter_mut().find(|x| x.slot == a.slot) {
        x.born = Date::ymd(year - 95, 1, 1);
        x.age = 95;
    }
    hsa::year(&mut w);
    assert!(staff(&w).iter().all(|x| x.slot != a.slot), "a man of 95 retires");
}

#[test]
fn a_school_in_your_state_hires_your_best_man_away() {
    let (mut w, h) = seat();
    let state = w.high_schools[h].state;
    let Some(s) = (0..w.high_schools.len()).find(|&s| s != h && w.high_schools[s].state == state) else { return };
    let a = staff(&w)
        .iter()
        .find(|a| a.coach.is_none() && Group::ALL[a.group as usize].offense() && a.group != Group::Specialists as u8)
        .cloned();
    let Some(a) = a else { return };
    let year = w.year;
    if let Some(x) = w.career.as_mut().unwrap().hs_staff.iter_mut().find(|x| x.slot == a.slot) {
        x.teaching = 20.0;
        x.since = year - 5;
        x.born = Date::ymd(year - 40, 1, 1);
    }
    w.high_schools[s].resources = 0.2;
    let mut hit = None;
    for _ in 0..60 {
        if let Some(i) = hsa::wanted(&w, s, true) {
            hit = Some(i);
            break;
        }
        w.year += 1;
    }
    let i = hit.expect("a good man is called within a few springs");
    if let Some(old) = w.high_schools[s].oc {
        crate::world::staff::leave(&mut w, old, "stepped away");
    }
    hsa::hired_away(&mut w, i, s, true);
    let c = w.high_schools[s].oc.expect("he takes the job");
    assert_eq!(w.coaches[c].name, a.name);
    assert!(staff(&w).iter().all(|x| x.slot != a.slot));
}

/// Another school with a head coach and an offensive coordinator.
fn other_school(w: &World, h: usize) -> usize {
    (0..w.high_schools.len())
        .find(|&s| s != h && w.high_schools[s].coach.is_some() && w.high_schools[s].oc.is_some())
        .expect("a school the game runs")
}

#[test]
fn a_game_run_schools_coordinators_join_their_head_coachs_tree() {
    let (mut w, h) = seat();
    let s = other_school(&w, h);
    // Every coordinator in the world is on somebody's tree.
    for x in w.high_schools.iter().filter(|x| x.id != h) {
        for c in [x.oc, x.dc].into_iter().flatten() {
            assert!(w.coaches[c].mentor.is_some_and(|m| m != c), "{} is on a tree", w.coaches[c].name);
        }
    }
    // A new hire joins the man who hired him, and the world grows by him alone.
    let (head, old) = (w.high_schools[s].coach.unwrap(), w.high_schools[s].oc.unwrap());
    crate::world::staff::leave(&mut w, old, "stepped away");
    let n = w.coaches.len();
    let state = w.high_schools[s].state;
    let c = crate::world::staff::new_hs_coach(&mut w, state, 30);
    crate::world::staff::hire(&mut w, c, Employer::HighSchool(s), Role::OffensiveCoordinator);
    assert_eq!(w.coaches[c].mentor, Some(head));
    assert_eq!(w.coaches.len(), n + 1);
    // A second high school job leaves him on it.
    crate::world::staff::leave(&mut w, c, "left for another job");
    let t = (0..w.high_schools.len()).find(|&t| t != s && t != h && w.high_schools[t].coach.is_some()).unwrap();
    if let Some(o) = w.high_schools[t].oc {
        crate::world::staff::leave(&mut w, o, "stepped away");
    }
    crate::world::staff::hire(&mut w, c, Employer::HighSchool(t), Role::OffensiveCoordinator);
    assert_eq!(w.coaches[c].mentor, Some(head), "the first head coach he learned under");
    // The first college head coach he works for takes him onto his tree.
    let p = (0..w.programs.len()).find(|&p| w.programs[p].head_coach.is_some()).unwrap();
    let boss = w.programs[p].head_coach;
    crate::world::staff::leave(&mut w, c, "left for another job");
    crate::world::staff::hire(&mut w, c, Employer::College(p), Role::PositionCoach(Group::QB));
    assert_eq!(w.coaches[c].mentor, boss);
}

#[test]
fn your_man_stays_on_your_tree_when_he_climbs() {
    let (mut w, h) = seat();
    let me = w.career.as_ref().unwrap().coach;
    let state = w.high_schools[h].state;
    let c = crate::world::staff::new_hs_coach(&mut w, state, 30);
    if let Some(o) = w.high_schools[h].oc {
        crate::world::staff::leave(&mut w, o, "stepped away");
    }
    crate::world::staff::hire(&mut w, c, Employer::HighSchool(h), Role::OffensiveCoordinator);
    assert_eq!(w.coaches[c].mentor, Some(me));
    // On your tree once, not once as a coach and once as a name.
    let t = crate::world::legacy::tree::tree(&w).unwrap();
    assert_eq!(t.gen1.iter().filter(|n| n.name == w.coaches[c].name).count(), 1);
    crate::world::staff::leave(&mut w, c, "left for another job");
    let p = (0..w.programs.len()).find(|&p| w.programs[p].head_coach.is_some()).unwrap();
    crate::world::staff::hire(&mut w, c, Employer::College(p), Role::PositionCoach(Group::QB));
    assert_eq!(w.coaches[c].mentor, Some(me));
}

#[test]
fn an_older_files_assistants_join_the_tree_on_load() {
    let (mut w, h) = seat();
    let s = other_school(&w, h);
    let (head, oc) = (w.high_schools[s].coach.unwrap(), w.high_schools[s].oc.unwrap());
    // His head coach in his first season there, from the school's rows.
    w.coaches[oc].mentor = None;
    w.coaches[oc].history.clear();
    let first = w.high_schools[s].seasons.iter().find(|r| r.year >= w.coaches[oc].job.unwrap().since);
    let want = first.map_or(Some(head), |r| r.coach);
    let n = w.coaches.len();
    w.after_load();
    assert_eq!(w.coaches[oc].mentor, want);
    assert_eq!(w.coaches.len(), n, "nobody new is stored");
    // A man with no assistant's job behind him joins nobody's.
    assert!(w.coaches[head].mentor != Some(head));
}
