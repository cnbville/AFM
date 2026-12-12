//! Your own staff knows your players' NIL (Cain 2026-12-12, items 1 to 3):
//! the head coach, the coordinators and the director of player personnel
//! know every man's deal off the books, a position coach his own room's,
//! another school's staff none of it, and a staff man asked about one of
//! your men has his deal on hand.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::world::coach::{Group, Role};
use crate::world::folk::Team;
use crate::world::folk::cast::{CastRef, Role as CastRole};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::knowing;
use crate::world::folk::persona::knows::{Knows, Source, Topic};
use crate::world::folk::persona::makeup;
use crate::world::folk::persona::people::People;
use crate::world::nil_bid::{DealKind, NilDeal, deal_year};
use crate::world::{Stage, World};

/// Your college program with one sophomore on a three-year deal.
fn signed_man() -> (World, usize, usize) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let money = deal_year(w.today);
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Starter);
    q.cal.nil_deal = Some(NilDeal { year: money, amount: 250_000.0, kind: DealKind::Signed, through: money + 2 });
    q.cal.nil_school = 100_000.0;
    q.cal.nil_paid = 180_000.0;
    w.programs[p].roster.push(i);
    (w, p, i)
}

/// A coach in `role` at `team`, put there if the world has none.
fn coach_at(w: &mut World, team: Team, role: Role) -> usize {
    let found = (0..w.coaches.len())
        .find(|&c| makeup::coach_team(w, c) == Some(team) && w.coaches[c].job.is_some_and(|j| j.role == role));
    if let Some(c) = found {
        return c;
    }
    let c = (0..w.coaches.len())
        .find(|&c| {
            w.coaches[c].job.is_some_and(|j| j.role == role)
                && makeup::coach_team(w, c).is_some_and(|t| matches!(t, Team::College(_)) && t != team)
        })
        .expect("a coach in that role somewhere");
    let Team::College(p) = team else { unreachable!() };
    let mut j = w.coaches[c].job.unwrap();
    j.employer = crate::world::coach::Employer::College(p);
    w.coaches[c].job = Some(j);
    c
}

fn other_college(w: &World, p: usize) -> Team {
    Team::College((0..w.programs.len()).find(|&x| x != p).unwrap())
}

#[test]
fn the_coordinator_knows_the_deal_to_the_dollar() {
    let (mut w, p, i) = signed_man();
    let about = Some(Them::Player(w.people[i].player.id));
    let oc = coach_at(&mut w, Team::College(p), Role::OffensiveCoordinator);
    let k = People.knows(&w, Them::Coach(oc), Topic::Nil, about);
    let words: Vec<&str> = k.iter().map(|x| x.words.as_str()).collect();
    assert!(words.iter().any(|x| x.contains("$250,000 a year") && x.contains("multi-year")), "{words:?}");
    assert!(
        words.iter().any(|x| x.contains("$180,000") && x.contains("$100,000") && x.contains("$80,000")),
        "{words:?}"
    );
    assert!(k.iter().all(|x| x.from == Source::Job && x.sure >= 0.99), "{k:?}");
    // The defensive coordinator sees the whole roster's books too.
    let dc = coach_at(&mut w, Team::College(p), Role::DefensiveCoordinator);
    assert!(!People.knows(&w, Them::Coach(dc), Topic::Nil, about).is_empty());
}

#[test]
fn a_position_coach_knows_his_own_room_only() {
    let (mut w, p, i) = signed_man();
    let about = Some(Them::Player(w.people[i].player.id));
    let g = Group::of(w.people[i].player.position);
    let other = [Group::QB, Group::OL, Group::DB].into_iter().find(|x| *x != g).unwrap();
    let his = coach_at(&mut w, Team::College(p), Role::PositionCoach(g));
    let not = coach_at(&mut w, Team::College(p), Role::PositionCoach(other));
    assert!(!People.knows(&w, Them::Coach(his), Topic::Nil, about).is_empty());
    assert!(People.knows(&w, Them::Coach(not), Topic::Nil, about).is_empty());
}

#[test]
fn the_front_office_knows_and_another_school_does_not() {
    let (mut w, p, i) = signed_man();
    let about = Some(Them::Player(w.people[i].player.id));
    let gm = Them::Cast(CastRef::new(Team::College(p), CastRole::Personnel, 0), 0);
    assert!(!People.knows(&w, gm, Topic::Nil, about).is_empty());
    // The strength coach works with him every day but never sees the books.
    let strength = Them::Cast(CastRef::new(Team::College(p), CastRole::Strength, 0), 0);
    assert!(People.knows(&w, strength, Topic::Nil, about).is_empty());
    let away = other_college(&w, p);
    let rival = coach_at(&mut w, away, Role::OffensiveCoordinator);
    assert!(People.knows(&w, Them::Coach(rival), Topic::Nil, about).is_empty());
    // He himself still knows only what he did before.
    let own: Vec<String> =
        People.knows(&w, Them::Player(w.people[i].player.id), Topic::Nil, about).into_iter().map(|x| x.words).collect();
    assert!(own.iter().all(|x| !x.contains("deal with us")), "{own:?}");
}

#[test]
fn a_man_with_no_deal_is_known_to_have_none() {
    let (mut w, p, i) = signed_man();
    w.people[i].cal.nil_deal = None;
    w.people[i].cal.nil_school = 0.0;
    w.people[i].cal.nil_paid = 0.0;
    w.people[i].nil_income = 0.0;
    w.people[i].brand = 0.0;
    let oc = coach_at(&mut w, Team::College(p), Role::OffensiveCoordinator);
    let k = knowing::deal_known(&w, Them::Coach(oc), i);
    assert_eq!(k, vec!["no deal with us: nothing from the revenue share or the collective".to_string()]);
}

#[test]
fn a_signee_is_ours_from_the_day_he_signs() {
    let (mut w, p, i) = signed_man();
    let today = w.today;
    let q = &mut w.people[i];
    q.stage = Stage::HighSchool;
    q.college = None;
    q.cal.signed = Some(crate::world::Signed {
        program: p,
        walk_on: false,
        date: today,
        early_enrollee: false,
        flipped: false,
        committed: None,
    });
    w.programs[p].roster.retain(|&x| x != i);
    let hc = coach_at(&mut w, Team::College(p), Role::HeadCoach);
    let k = knowing::deal_known(&w, Them::Coach(hc), i);
    assert!(k.iter().any(|x| x.contains("signed as a recruit")), "{k:?}");
}
