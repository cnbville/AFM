//! His word to you (talk direction lane TD8, items 18 and 20 of
//! `docs/design/talk-direction.md`): a deal that asks something back is
//! weighed as one and kept as his word on its fact; a coach you hire who
//! said he'd bring his recruits pushes each one toward following him.

use crate::calendar::Date;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Employer, Group, Role};
use crate::world::folk::persona::his_word;
use crate::world::folk::persona::talk::{back_weighed, between};
use crate::world::folk::persona::terms::{DealKind, Give, Offer, Request, Weighed};
use crate::world::folk::persona::{Them, asks::Asks};
use crate::world::scouting::dept;
use crate::world::{Stage, staff};

/// The tiny college seat with 240 high school seniors made from pros, all
/// from one state (as lane TD9's tests).
fn seat_with_kids() -> (World, usize) {
    let mut w = super::legacy::seat("college");
    let seat = w.seat.and_then(|s| s.program).unwrap();
    let season = w.dates.season;
    let st = w.programs[seat].state;
    let schools: Vec<usize> = (0..w.high_schools.len()).filter(|&h| w.high_schools[h].state == st).collect();
    for (k, p) in w.people.iter_mut().filter(|p| p.stage == Stage::Pro).take(240).enumerate() {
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

/// An FBS program in the middle, your school lifted to its level, and its
/// assistant who recruits the kids' state, with every kid committed to it
/// since the spring.
fn their_man(w: &mut World, seat: usize) -> (usize, usize, Vec<u32>) {
    let st = w.programs[seat].state as u8;
    let mut fbs: Vec<usize> = (0..w.programs.len())
        .filter(|&p| p != seat && w.programs[p].division == crate::world::data::Division::FBS)
        .filter(|&p| w.programs[p].position_coaches.iter().flatten().count() >= 2)
        .collect();
    fbs.sort_by(|&a, &b| w.programs[a].prestige.same_cmp(&w.programs[b].prestige));
    let a = fbs[fbs.len() / 2];
    let m = dept::default_area_coach(w, a, st).unwrap();
    w.programs[seat].prestige = w.programs[seat].prestige.max(w.programs[a].prestige);
    let d = w.today;
    let mut ids = Vec::new();
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool && p.stars == 3) {
        p.cal.commit = Some((a, d.add(-240), false));
        ids.push(p.player.id);
    }
    (a, m, ids)
}

fn came(w: &World, ids: &[u32], seat: usize) -> usize {
    ids.iter()
        .filter(|&&id| {
            crate::world::scouting::place(w, id).is_some_and(|i| w.people[i].cal.commit.is_some_and(|c| c.0 == seat))
        })
        .count()
}

fn hire(w: &mut World, m: usize, seat: usize) {
    staff::leave(w, m, "left for another job");
    staff::hire(w, m, Employer::College(seat), Role::PositionCoach(Group::DL));
}

#[test]
fn a_deal_that_asks_back_is_weighed_as_one() {
    let (mut w, seat) = seat_with_kids();
    let (_, m, ids) = their_man(&mut w, seat);
    let him = Them::Coach(m);
    let job = Offer {
        kind: DealKind::Staff,
        gives: vec![Give::StaffJob(None), Give::Money(1.5e6)],
        back: vec![Request::Bring(Some(ids[0]))],
        ..Offer::default()
    };
    // A driven man with no loyalty to his school takes the job and gives
    // his word on the kid.
    w.coaches[m].personality.ambition = 20.0;
    w.coaches[m].personality.loyalty = 1.0;
    let (wd, words) = back_weighed(&Asks, &w, him, &job, Weighed::Yes);
    assert_eq!(wd, Weighed::Yes);
    assert!(words.is_some_and(|x| x.contains("his word")));
    // A loyal one takes the job, not the condition: his counter is the
    // deal alone.
    w.coaches[m].personality.ambition = 3.0;
    w.coaches[m].personality.loyalty = 19.0;
    match back_weighed(&Asks, &w, him, &job, Weighed::Yes).0 {
        Weighed::Counter(c) => {
            assert_eq!(c.gives, job.gives);
            assert!(c.asks[0].contains("not the condition"), "{:?}", c.asks);
        }
        x => panic!("{x:?}"),
    }
    // A deal he wants more for is answered on the deal itself.
    let more = Weighed::Later(w.today.add(3));
    assert_eq!(back_weighed(&Asks, &w, him, &job, more.clone()).0, more);
}

#[test]
fn his_push_brings_more_of_his_kids() {
    let (mut plain, seat) = seat_with_kids();
    let (_, m, ids) = their_man(&mut plain, seat);
    plain.coaches[m].ability = crate::world::ten::Ability::all(20.0);
    hire(&mut plain, m, seat);
    let without = came(&plain, &ids, seat);
    let (mut w, _) = seat_with_kids();
    assert_eq!(their_man(&mut w, seat).1, m, "the same world");
    w.coaches[m].ability = crate::world::ten::Ability::all(20.0);
    // His word as the deal's condition (no early start), then the hire.
    his_word::give(&mut w, m, &Request::Bring(None), true);
    hire(&mut w, m, seat);
    let with = came(&w, &ids, seat);
    assert!(with > without, "his push brings more: {with} against {without}");
    // His word is judged: he delivered, and his card says so.
    let x = w.folk.live.persona.words.iter().find(|x| x.coach == m as u32).expect("kept");
    assert_eq!(x.kept, Some(true));
    assert_eq!(x.landed.len(), with);
    assert!(between::words(&w, Them::Coach(m)).iter().any(|l| l.contains("you delivered")));
}

#[test]
fn a_named_kid_who_signs_elsewhere_breaks_his_word() {
    let (mut w, seat) = seat_with_kids();
    let (a, m, ids) = their_man(&mut w, seat);
    // Nobody follows: a school far below his old one's level.
    w.programs[seat].prestige = 0.0;
    let kid = ids[0];
    his_word::give(&mut w, m, &Request::Bring(Some(kid)), true);
    hire(&mut w, m, seat);
    assert!(w.folk.live.persona.words.iter().any(|x| x.coach == m as u32 && x.kept.is_none()), "open");
    let i = crate::world::scouting::place(&w, kid).unwrap();
    w.people[i].cal.signed = Some(crate::world::Signed {
        program: a,
        walk_on: false,
        date: w.today,
        early_enrollee: false,
        flipped: false,
        committed: None,
    });
    his_word::day(&mut w);
    let x = w.folk.live.persona.words.iter().find(|x| x.coach == m as u32).unwrap();
    assert_eq!(x.kept, Some(false));
    assert!(between::words(&w, Them::Coach(m)).iter().any(|l| l.contains("didn't deliver")));
}

#[test]
fn a_word_with_no_hire_lapses() {
    let (mut w, seat) = seat_with_kids();
    let (_, m, _) = their_man(&mut w, seat);
    his_word::give(&mut w, m, &Request::Bring(None), true);
    w.today = w.today.add(his_word::PENDING_DAYS + 1);
    his_word::day(&mut w);
    assert!(w.folk.live.persona.words.is_empty());
}

#[test]
fn a_driven_disloyal_man_may_start_early_and_be_let_go() {
    let (mut w, seat) = seat_with_kids();
    let (_, _, _) = their_man(&mut w, seat);
    let men: Vec<usize> = (0..w.coaches.len())
        .filter(|&c| {
            w.coaches[c]
                .job
                .is_some_and(|j| j.role != Role::HeadCoach && matches!(j.employer, Employer::College(p) if p != seat))
        })
        .take(80)
        .collect();
    let (mut early, mut gone) = (0, 0);
    for &c in &men {
        w.coaches[c].personality.ambition = 20.0;
        w.coaches[c].personality.loyalty = 1.0;
        his_word::give(&mut w, c, &Request::Bring(None), false);
        early += usize::from(w.folk.live.persona.words.last().is_some_and(|x| x.early));
        gone += usize::from(w.coaches[c].job.is_none());
    }
    assert!(early > 0 && gone > 0 && gone < early, "{early} started early, {gone} let go");
    let (mut loyal, _) = seat_with_kids();
    their_man(&mut loyal, seat);
    for &c in &men {
        loyal.coaches[c].personality.ambition = 3.0;
        loyal.coaches[c].personality.loyalty = 19.0;
        his_word::give(&mut loyal, c, &Request::Bring(None), false);
    }
    assert!(loyal.folk.live.persona.words.iter().all(|x| !x.early), "a loyal man waits");
}
