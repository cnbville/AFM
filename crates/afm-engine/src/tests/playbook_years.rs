//! What a man knows of the playbook follows the playbook (thread "Reset
//! playbook knowledge for new staffs and transfers", after PR 1288): his
//! years on the team before a new staff's playbook or a new system count
//! at what carried over, a new caller from outside keeps the system but
//! not his words, a man promoted from the staff keeps both, and a high
//! school transfer starts again at his new school.

use crate::rng::Rng;
use crate::world::coach::{CoachTier, Employer, Job, Role, Stint, generate_coach};
use crate::world::ethnicity::Ethnicity;
use crate::world::playbook::{self, Change, HS_NEW_COACH_CARRY, NEW_CALLER_CARRY};
use crate::world::systems::{Installed, Kind, overlap};
use crate::world::{Person, Stage, World, WorldOptions};

fn world() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2026, ..Default::default() })
}

fn coach(w: &mut World) -> usize {
    let id = w.coaches.len();
    let c = generate_coach(id, format!("Coach {id}"), Ethnicity::White, CoachTier::Fbs, 45, &mut Rng::new(id as u32));
    w.coaches.push(c);
    id
}

fn senior(w: &mut World, prog: usize) -> Person {
    w.add_class_aged(21);
    let mut p = w.people.pop().expect("a boy");
    p.stage = Stage::College;
    p.player.position = crate::positions::Position::WR;
    p.college = Some(prog);
    p.college_staff = (2022..=2026).map(|y| (y, prog, None, None)).collect();
    p
}

#[test]
fn a_new_system_counts_the_old_years_at_its_overlap() {
    let mut w = world();
    let oc = coach(&mut w);
    let old = Installed { off: 0, by: [Some(oc), Some(oc), Some(oc)], ..Installed::default() };
    let mut new = Installed { off: 3, ..old };
    playbook::record(&w, &old, &mut new, Employer::College(0), 2026);
    let carry = overlap(Kind::Offense, 0, 3);
    assert_eq!(new.off_known, carry);
    assert_eq!(new.def_known, 1.0, "the defense kept its playbook");
    w.programs[0].installed = new;
    // Four years on the roster before 2026, all in the old playbook.
    let p = senior(&mut w, 0);
    let y = playbook::years(&w, &p, 2026);
    assert!((y - 4.0 * carry).abs() < 1e-6, "{y}");
    // A year on, the year in the new one counts in full.
    assert!((playbook::years(&w, &p, 2027) - (1.0 + 4.0 * carry)).abs() < 1e-6);
    // A defender knows his side's playbook in full.
    let mut d = p.clone();
    d.player.position = crate::positions::Position::CB;
    assert_eq!(playbook::years(&w, &d, 2026), 4.0);
}

#[test]
fn a_new_caller_brings_his_words_and_a_promoted_one_keeps_them() {
    let mut w = world();
    let (old_oc, outsider, insider) = (coach(&mut w), coach(&mut w), coach(&mut w));
    // The insider coached receivers here in 2025.
    w.coaches[insider].job =
        Some(Job { employer: Employer::College(0), role: Role::OffensiveCoordinator, since: 2025, first: 2026 });
    w.coaches[insider].history.push(Stint {
        employer: Employer::College(0),
        role: Role::PositionCoach(crate::world::coach::Group::Receivers),
        from: 2022,
        to: 2025,
        wins: 0,
        losses: 0,
        titles: 0,
        ended: Default::default(),
    });
    let old = Installed { by: [Some(old_oc); 3], ..Installed::default() };
    let mut from_outside = Installed { by: [Some(outsider), Some(old_oc), Some(old_oc)], ..old };
    playbook::record(&w, &old, &mut from_outside, Employer::College(0), 2026);
    assert_eq!(from_outside.off_known, NEW_CALLER_CARRY);
    assert_eq!(from_outside.changes[0][0], Change { season: 2026, carry: NEW_CALLER_CARRY as f32 });
    let mut promoted = Installed { by: [Some(insider), Some(old_oc), Some(old_oc)], ..old };
    playbook::record(&w, &old, &mut promoted, Employer::College(0), 2026);
    assert_eq!(promoted.off_known, 1.0);
    assert_eq!(promoted.changes, old.changes, "nothing changed");
}

#[test]
fn changes_stack_and_a_quiet_spring_keeps_them() {
    let mut w = world();
    let (a, b) = (coach(&mut w), coach(&mut w));
    let first = Installed { off: 0, by: [Some(a); 3], ..Installed::default() };
    let mut second = Installed { off: 1, ..first };
    playbook::record(&w, &first, &mut second, Employer::College(0), 2024);
    let mut third = Installed { off: 1, by: [Some(b), Some(a), Some(a)], ..second };
    playbook::record(&w, &second, &mut third, Employer::College(0), 2026);
    // A spring with nothing new: known in full, the history kept.
    let mut fourth = third;
    playbook::record(&w, &third, &mut fourth, Employer::College(0), 2027);
    assert_eq!((fourth.off_known, fourth.changes), (1.0, third.changes));
    let h = &fourth.changes[0];
    let o = overlap(Kind::Offense, 0, 1);
    assert!((playbook::weight(h, 2023) - o * NEW_CALLER_CARRY).abs() < 1e-6);
    assert!((playbook::weight(h, 2025) - NEW_CALLER_CARRY).abs() < 1e-6);
    assert_eq!(playbook::weight(h, 2026), 1.0);
}

#[test]
fn a_transfer_starts_again_in_his_new_teams_playbook() {
    let mut w = world();
    let mut p = senior(&mut w, 0);
    p.college = Some(5);
    p.college_staff.retain(|s| s.0 < 2026);
    p.college_staff.push((2026, 5, None, None));
    assert_eq!(playbook::years(&w, &p, 2026), 0.0);
}

#[test]
fn a_high_school_transfer_starts_again_and_a_new_coach_resets_the_book() {
    let mut w = world();
    w.add_class_aged(17);
    let mut p = w.people.pop().expect("a boy");
    p.stage = Stage::HighSchool;
    p.player.age = 17;
    let h = p.hs;
    w.high_schools[h].coach = None;
    // Three years at the school since 14.
    assert_eq!(playbook::years(&w, &p, 2026), 3.0);
    // He moved there for this season: none of its playbook yet.
    p.move_school(h, crate::calendar::Date::ymd(2026, 6, 1));
    assert_eq!(playbook::years(&w, &p, 2026), 0.0);
    assert_eq!(playbook::years(&w, &p, 2027), 1.0);
    // A head coach who arrived last season: the years before him carry
    // at his school's new playbook.
    p.hs_since = 0;
    let c = coach(&mut w);
    w.coaches[c].job = Some(Job { employer: Employer::HighSchool(h), role: Role::HeadCoach, since: 2024, first: 2025 });
    w.high_schools[h].coach = Some(c);
    let y = playbook::years(&w, &p, 2026);
    assert!((y - (1.0 + 2.0 * HS_NEW_COACH_CARRY)).abs() < 1e-6, "{y}");
}
