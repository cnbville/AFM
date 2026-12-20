//! Walk-on gap W2: the service academies are not scholarship schools. The
//! academy pays every cadet's way, so nobody there is on an athletic
//! scholarship, nobody's family pays, and a walk-on can't be "put on
//! scholarship"; its players are service members, barred from NIL money;
//! and the academies stayed out of the House settlement, so they share no
//! revenue and keep the old scholarship and roster structure.

use crate::world::data::Division;
use crate::world::finance::college as fin;
use crate::world::ncaa::{self, Aid};
use crate::world::seat::Job;
use crate::world::{Stage, World, WorldOptions, front_office as fo};

fn empty() -> World {
    World::empty(WorldOptions { scale: 0.002, ..Default::default() })
}

fn find(w: &World, name: &str) -> usize {
    w.programs.iter().position(|p| p.real_name == name).unwrap_or_else(|| panic!("{name} is in the world"))
}

#[test]
fn academies_give_no_athletic_aid_and_stay_out_of_the_house_settlement() {
    let w = empty();
    for name in ["Army", "Navy", "Air Force"] {
        let prog = &w.programs[find(&w, name)];
        assert_eq!(prog.division, Division::FBS, "{name}");
        for season in [2010, 2024, 2025, 2030] {
            assert_eq!(ncaa::aid(prog, season), Aid::Academy, "{name} {season}");
            assert!(ncaa::no_aid_words(prog, season).is_some(), "{name} {season}");
            // A cadet off the team still has his way paid.
            assert!(ncaa::aid_kept(prog, season), "{name} {season}");
        }
        assert!(ncaa::opted_out(prog));
        // The old structure under the House settlement: no 105-man whole
        // roster, the 85 and the 25 a year, no revenue share, no NIL.
        assert!(!ncaa::whole_roster_limit(prog, 2025) && !ncaa::whole_roster_limit(prog, 2030));
        assert_eq!(ncaa::roster_limits(prog, 2026), (85, 25), "{name}");
        assert!(!ncaa::shares_revenue(prog, 2026));
        assert_eq!(ncaa::revenue_share(prog, 2026, 60.0e6), 0.0);
        assert!(!ncaa::nil_open(prog, 2026) && !ncaa::nil_open(prog, 2021));
        assert_eq!(ncaa::nil_budget(prog, 2026, 60.0e6), 0.0);
    }
    // Every other FBS school is unchanged: athletic aid, the House limit,
    // revenue sharing and NIL.
    let other =
        w.programs.iter().find(|p| p.division == Division::FBS && !ncaa::service_academy(p) && p.plays(2026)).unwrap();
    assert_eq!(ncaa::aid(other, 2026), Aid::Athletic);
    assert!(ncaa::no_aid_words(other, 2026).is_none());
    assert!(!ncaa::opted_out(other) && ncaa::whole_roster_limit(other, 2025) && ncaa::shares_revenue(other, 2026));
    assert_eq!(ncaa::roster_limits(other, 2026).0, 105);
    assert!(ncaa::nil_open(other, 2026));
}

#[test]
fn an_academys_books_carry_no_scholarships_and_no_revenue_share() {
    let mut w = empty();
    let navy = find(&w, "Navy");
    let other = (0..w.programs.len())
        .find(|&j| {
            let p = &w.programs[j];
            p.division == Division::FBS && !ncaa::service_academy(p) && ncaa::aid(p, 2026) == Aid::Athletic
        })
        .unwrap();
    fin::open(&mut w);
    for j in [navy, other] {
        fin::open_year(&mut w, j, 2026);
    }
    let line = |w: &World, j: usize, l: usize| w.finance.college[j].budget.l[l];
    assert_eq!(line(&w, navy, fin::SCHOLARSHIPS), 0.0, "the government pays the cadets' way");
    assert_eq!(line(&w, navy, fin::REV_SHARE), 0.0, "the academies share no revenue");
    assert!(line(&w, other, fin::SCHOLARSHIPS) > 0.0);
    // The Ivy League's books carry no athletic aid either (need-based only).
    if let Some(ivy) = (0..w.programs.len()).find(|&j| w.programs[j].conference == "Ivy") {
        fin::open_year(&mut w, ivy, 2026);
        assert_eq!(line(&w, ivy, fin::SCHOLARSHIPS), 0.0);
    }
}

#[test]
fn an_academy_walk_on_cant_be_put_on_scholarship() {
    let mut w = empty();
    for age in [17, 16, 15] {
        w.add_class_aged(age);
    }
    let navy = find(&w, "Navy");
    w.start_career(&super::assignments::you(), Job::College(navy), 7);
    let err = fo::walk_ons::aid_room(&w, navy).unwrap_err();
    assert!(err.contains("midshipman"), "{err}");
    // A walk-on of his (a pro made into a Navy junior, as a world with no
    // history has no college players): no scholarship to give or settle.
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::Pro).expect("a pro to borrow");
    let class_of = w.year + 1 - 3;
    {
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.pro = None;
        p.class_of = class_of;
        p.college = Some(navy);
        p.walk_on = true;
    }
    w.rebuild_rosters();
    let id = w.people[i].player.id;
    let err = fo::walk_ons::award(&mut w, id).unwrap_err();
    assert!(err.contains("academy pays"), "{err}");
    assert!(w.people[i].walk_on, "still a walk-on: nothing was given");
    let words = fo::college::cut_words(&w, id).unwrap();
    assert!(words.contains("academy still pays his way"), "{words}");
    // His NIL desk makes no deals there.
    let err = fo::college::set_deal(&mut w, id, Some(10_000.0), None).unwrap_err();
    assert!(err.contains("service members"), "{err}");
}
