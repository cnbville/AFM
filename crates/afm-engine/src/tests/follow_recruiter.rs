//! Talk direction item 19 (lane TD9): recruits follow their recruiter when
//! any coach changes schools (`world/follow_recruiter.rs`), by the rule
//! your own men's commits use (`carousel::reopen_chance`, `follow_to`).

use crate::calendar::Date;
use crate::same::Same;
use crate::world::coach::{Employer, Group, Role};
use crate::world::scouting::dept;
use crate::world::staff;
use crate::world::{Stage, World};

/// The tiny college seat with 240 high school seniors made from pros, all
/// from one state.
fn seat_with_kids() -> (World, usize) {
    let mut w = super::legacy::seat("college");
    let seat = w.seat.and_then(|s| s.program).unwrap();
    let season = w.dates.season;
    let st = w.programs[seat].state;
    let schools: Vec<usize> = (0..w.high_schools.len()).filter(|&h| w.high_schools[h].state == st).collect();
    for (k, p) in w.people.iter_mut().filter(|p| p.stage == crate::world::Stage::Pro).take(240).enumerate() {
        p.stage = Stage::HighSchool;
        p.pro = None;
        p.class_of = season + 1;
        p.player.age = 17;
        p.hs = schools[k % schools.len()];
        p.home_state = st;
        p.stars = 3;
        p.cal.signed = None;
        p.cal.commit = None;
    }
    w.today = Date::ymd(season, 12, 1);
    (w, seat)
}

/// Two other FBS programs, the second at least as big as the first, and
/// the first one's man who recruits the kids' state.
fn two_schools(w: &World, seat: usize) -> (usize, usize, usize) {
    let st = w.programs[seat].state as u8;
    let mut fbs: Vec<usize> = (0..w.programs.len())
        .filter(|&p| p != seat && w.programs[p].division == crate::world::data::Division::FBS)
        .filter(|&p| w.programs[p].position_coaches.iter().flatten().count() >= 2)
        .collect();
    fbs.sort_by(|&a, &b| w.programs[a].prestige.same_cmp(&w.programs[b].prestige));
    let (a, b) = (fbs[fbs.len() / 2], fbs[fbs.len() - 1]);
    let m = dept::default_area_coach(w, a, st).unwrap();
    assert!(w.programs[a].head_coach != Some(m), "an assistant recruits the state");
    (a, b, m)
}

/// The seniors committed to `prog`; every fifth one has signed.
fn commit_all(w: &mut World, prog: usize) -> Vec<u32> {
    let d = w.today;
    let mut ids = Vec::new();
    for (k, p) in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool && p.stars == 3).enumerate() {
        p.cal.commit = Some((prog, d.add(-60), false));
        if k % 5 == 4 {
            p.cal.signed = Some(crate::world::Signed {
                program: prog,
                walk_on: false,
                date: d.add(-10),
                early_enrollee: false,
                flipped: false,
                committed: None,
            });
        }
        ids.push(p.player.id);
    }
    ids
}

fn at(w: &World, id: u32) -> &crate::world::Person {
    &w.people[crate::world::scouting::place(w, id).unwrap()]
}

#[test]
fn an_assistants_commits_reopen_and_some_follow_him_to_his_new_school() {
    let (mut w, seat) = seat_with_kids();
    let (a, b, m) = two_schools(&w, seat);
    let ids = commit_all(&mut w, a);
    staff::leave(&mut w, m, "left for another job");
    staff::hire(&mut w, m, Employer::College(b), Role::PositionCoach(Group::DL));
    let (mut held, mut open, mut followed) = (0, 0, 0);
    for &id in &ids {
        let p = at(&w, id);
        if p.cal.signed.is_some() {
            assert_eq!(p.cal.commit.map(|c| c.0), Some(a), "a kid who signed is held");
            continue;
        }
        match p.cal.commit.map(|c| c.0) {
            Some(x) if x == a => held += 1,
            Some(x) if x == b => {
                followed += 1;
                assert!(p.notes.iter().any(|n| n.contains("followed")), "his story says why");
            }
            None => open += 1,
            other => panic!("committed somewhere else: {other:?}"),
        }
    }
    assert!(open + followed > 0, "some reopen ({held} held)");
    assert!(followed > 0, "some follow him ({open} reopened and wait)");
    assert!(held > open + followed, "most hold: {held} held, {open} open, {followed} followed");
    assert!(w.recruit_weighs.is_empty(), "everyone weighed him");
}

#[test]
fn nobody_follows_a_man_to_the_nfl_or_down_a_level() {
    let (mut w, seat) = seat_with_kids();
    let (a, _, m) = two_schools(&w, seat);
    let ids = commit_all(&mut w, a);
    staff::leave(&mut w, m, "left for another job");
    staff::hire(&mut w, m, Employer::Nfl(0), Role::PositionCoach(Group::DL));
    assert!(ids.iter().all(|&id| at(&w, id).cal.commit.is_none_or(|c| c.0 == a)));
    assert!(ids.iter().any(|&id| at(&w, id).cal.commit.is_none()), "some still reopen");
}

#[test]
fn a_man_you_hire_brings_commits_to_your_class_and_tells_you() {
    let (mut w, seat) = seat_with_kids();
    let (a, _, m) = two_schools(&w, seat);
    // Your school at the other's level, so the kids would come.
    w.programs[seat].prestige = w.programs[seat].prestige.max(w.programs[a].prestige);
    let ids = commit_all(&mut w, a);
    let mails = w.career.as_ref().unwrap().desk.mails.len();
    staff::leave(&mut w, m, "left for another job");
    staff::hire(&mut w, m, Employer::College(seat), Role::PositionCoach(Group::DL));
    let came = ids.iter().filter(|&&id| at(&w, id).cal.commit.is_some_and(|c| c.0 == seat)).count();
    assert!(came > 0, "some follow him to you");
    let desk = &w.career.as_ref().unwrap().desk.mails;
    let memo = desk[mails..].iter().find(|x| x.subject.contains("follow")).expect("his word in your inbox");
    assert!(memo.body.iter().any(|l| l.contains("follows him here")), "{:?}", memo.body);
}

#[test]
fn your_own_mans_commits_keep_their_week_and_your_call() {
    let (mut w, seat) = seat_with_kids();
    let (_, b, _) = two_schools(&w, seat);
    let ids = commit_all(&mut w, seat);
    let st = w.programs[seat].state as u8;
    let Some(m) = dept::recruiter_for(&w, seat, crate::world::scouting::place(&w, ids[0]).unwrap()) else { return };
    if w.programs[seat].head_coach == Some(m) || dept::area_coach(&w, seat, st) != Some(m) {
        return;
    }
    staff::leave(&mut w, m, "left for another job");
    staff::hire(&mut w, m, Employer::College(b), Role::PositionCoach(Group::DL));
    assert!(ids.iter().all(|&id| at(&w, id).cal.commit.is_some_and(|c| c.0 == seat)), "they wait for your call");
}

#[test]
fn a_head_coachs_class_reopens_by_the_firing_rule_and_some_follow_him() {
    let (mut w, seat) = seat_with_kids();
    let (a, b, _) = two_schools(&w, seat);
    let ids = commit_all(&mut w, a);
    let hc = w.programs[a].head_coach.unwrap();
    staff::leave(&mut w, hc, "left for another job");
    assert!(w.recruit_weighs.is_empty(), "a head coach's class waits for the firing rule");
    let reopened = crate::world::recruiting::decommit_after_firing(&mut w, a);
    assert!(!reopened.is_empty());
    crate::world::follow_recruiter::head_left(&mut w, hc, a, reopened.clone());
    staff::hire(&mut w, hc, Employer::College(b), Role::HeadCoach);
    let followed = ids.iter().filter(|&&id| at(&w, id).cal.commit.is_some_and(|c| c.0 == b)).count();
    assert!(followed > 0 && followed < reopened.len(), "{followed} of {} followed", reopened.len());
    assert!(ids.iter().all(|&id| at(&w, id).cal.signed.is_none() || at(&w, id).cal.commit.is_some_and(|c| c.0 == a)));
}

/// Each program's commits list (`World::kept_commits`) holds who a walk of
/// everyone finds, built before the moves and read again after each: a
/// kid reopens, follows a coach, commits anew.
#[test]
fn the_commits_list_finds_what_a_walk_finds() {
    let (mut w, seat) = seat_with_kids();
    let (a, b, m) = two_schools(&w, seat);
    let ids = commit_all(&mut w, a);
    let same = |w: &World, when: &str| {
        for j in [a, b, seat] {
            let walk: Vec<usize> =
                (0..w.people.len()).filter(|&i| w.people[i].cal.commit.is_some_and(|c| c.0 == j)).collect();
            assert_eq!(w.kept_commits(&[j]), walk, "program {j} {when}");
        }
    };
    same(&w, "as built");
    staff::leave(&mut w, m, "left for another job");
    staff::hire(&mut w, m, Employer::College(b), Role::PositionCoach(Group::DL));
    assert!(!w.kept_commits(&[b]).is_empty(), "some follow him");
    same(&w, "after an assistant's move");
    let hc = w.programs[a].head_coach.unwrap();
    staff::leave(&mut w, hc, "left for another job");
    let reopened = crate::world::recruiting::decommit_after_firing(&mut w, a);
    assert!(!reopened.is_empty());
    same(&w, "after the head coach left");
    // One who reopened commits back to the school he left.
    let i = crate::world::scouting::place(&w, reopened[0]).unwrap();
    let today = w.today;
    crate::world::recruiting::commit_now(&mut w, i, a, today, false);
    same(&w, "after he came back");
    assert!(ids.contains(&reopened[0]) && w.kept_commits(&[a]).contains(&i));
}
