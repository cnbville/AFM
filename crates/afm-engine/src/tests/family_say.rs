//! A family with wishes of its own (`world/family_say.rs`): what it wants
//! comes from who it is, how much it counts from who decides and the boy, the
//! two sides read his offers apart and the talks say so, and a save keeps
//! both while a file from before gives them to the boys still open.

use super::legacy::seat;
use crate::rng::Rng;
use crate::world::background::{
    self, BackgroundSeed, Decider, Family, FamilyStructure, Wants, generate_background, generate_family,
};
use crate::world::data::Division;
use crate::world::family_say::{self, View};
use crate::world::recruiting;
use crate::world::{Signed, Stage, World};

fn mean(v: impl Iterator<Item = f64>) -> f64 {
    let (s, n) = v.fold((0.0, 0), |a, x| (a.0 + x, a.1 + 1));
    s / n.max(1) as f64
}

fn far(a: &Wants, b: &Wants) -> f64 {
    [
        a.money - b.money,
        a.close_to_home - b.close_to_home,
        a.playing_time - b.playing_time,
        a.academics - b.academics,
        a.development - b.development,
        a.prestige - b.prestige,
    ]
    .iter()
    .map(|x| x.abs())
    .fold(0.0, f64::max)
}

fn families(n: usize) -> Vec<(f64, Family)> {
    let mut rng = Rng::new("a family's wishes");
    (0..n)
        .map(|k| {
            let money = if k % 2 == 0 { 0.15 } else { 0.85 };
            let seed = BackgroundSeed { area_money: money, area_safety: money, school_resources: 0.5, aptitude: 0.0 };
            let (bg, structure) = generate_background(seed, &mut rng);
            let f = generate_family(&bg, Some(structure), &mut rng);
            (bg.money, f)
        })
        .collect()
}

#[test]
fn a_family_wants_what_its_life_makes_it_want() {
    let v = families(6000);
    assert!(v.iter().all(|x| x.1.has_say()));
    // Its wants are its own, not its son's with a little added.
    let apart = mean(v.iter().map(|x| far(&x.1.own_wants, &x.1.family_wants())));
    assert!(apart > 0.1, "{apart}");
    let money = |low: bool| {
        mean(
            v.iter()
                .filter(|x| x.1.decider != Decider::Handler && (x.0 < 0.35) == low)
                .map(|x| x.1.family_wants().money),
        )
    };
    assert!(money(true) > money(false) + 0.05, "short of money: {} against {}", money(true), money(false));
    let home = |s: FamilyStructure| {
        mean(
            v.iter()
                .filter(|x| x.1.decider != Decider::Handler && x.1.structure == s)
                .map(|x| x.1.family_wants().close_to_home),
        )
    };
    assert!(home(FamilyStructure::Grandparents) > home(FamilyStructure::TwoParents));
    // A family that decides counts for more than one that leaves it to him,
    // and in both he still has a say.
    let word = |d: Decider| mean(v.iter().filter(|x| x.1.decider == d).map(|x| x.1.word as f64));
    assert!(word(Decider::Parent) > 0.5 && word(Decider::Himself) < 0.3);
    assert!(v.iter().all(|x| x.1.word < 1.0));
}

#[test]
fn how_much_a_family_counts_moves_the_decision_and_never_what_it_wants() {
    for (_, mut f) in families(200) {
        let theirs = f.family_wants();
        for word in [0.05, 0.5, 0.95] {
            f.set_word(word);
            assert!(far(&f.family_wants(), &theirs) < 1e-5);
            let gap = far(&f.own_wants, &f.decider_wants);
            assert!((gap - word * far(&f.own_wants, &theirs)).abs() < 1e-5);
        }
    }
}

/// Your FBS program and the boys of a class, each with offers from four FBS
/// schools.
fn offered() -> (World, Vec<usize>) {
    let mut w = seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(17);
    let schools: Vec<usize> = (0..w.programs.len())
        .filter(|&j| j != mine && w.programs[j].division == Division::FBS)
        .step_by(9)
        .take(4)
        .collect();
    let boys: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(300).collect();
    for &i in &boys {
        w.people[i].cal.offers = schools.clone();
    }
    (w, boys)
}

#[test]
fn a_family_and_its_son_put_different_schools_first_and_say_so() {
    let (mut w, boys) = offered();
    let split: Vec<usize> = boys.iter().copied().filter(|&i| family_say::split(&w, i).is_some()).collect();
    assert!(split.len() * 10 > boys.len() && split.len() * 10 < boys.len() * 7, "{} of {}", split.len(), boys.len());
    for &i in &split {
        let s = family_say::split(&w, i).unwrap();
        assert_ne!(s.his, s.theirs);
        let (a, b) = (w.program_name(s.his).to_string(), w.program_name(s.theirs).to_string());
        let him = s.his_words(&w, i);
        let home = s.their_words(&w, i, "Marcus");
        assert!(him.contains(&a) && him.contains(&b) && home.contains(&a) && home.contains(&b), "{him} / {home}");
        // The file and the plain lines name no school.
        let file = family_say::file_words(&w, i).unwrap();
        assert!(!file.contains(&a) && !file.contains(&b), "{file}");
        // Each side's own first is what it says.
        let schools = [s.his, s.theirs];
        let his = recruiting::appeals_by(&w, i, &schools, View::His);
        let theirs = recruiting::appeals_by(&w, i, &schools, View::Theirs);
        assert!(his[0] > his[1] && theirs[1] > theirs[0]);
    }
    // Nothing to disagree about with one offer, once he has signed, or in a
    // file from before.
    let i = split[0];
    let kept = w.people[i].clone();
    w.people[i].cal.offers.truncate(1);
    assert!(family_say::split(&w, i).is_none());
    w.people[i] = kept.clone();
    w.people[i].cal.signed = Some(Signed {
        program: kept.cal.offers[0],
        walk_on: false,
        date: w.today,
        early_enrollee: false,
        flipped: false,
        committed: None,
    });
    assert!(family_say::split(&w, i).is_none());
    w.people[i] = kept;
    w.people[i].family.word = 0.0;
    assert!(family_say::split(&w, i).is_none());
    let schools = w.people[i].cal.offers.clone();
    assert_eq!(
        recruiting::appeals_by(&w, i, &schools, View::His).len(),
        recruiting::appeals_by(&w, i, &schools, View::Both).len()
    );
}

#[test]
fn a_parents_old_school_pulls_the_family_and_him_by_its_word() {
    let (mut w, boys) = offered();
    // A trainer who decides has no old school in it.
    let i = boys.into_iter().find(|&i| w.people[i].family.decider != Decider::Handler).unwrap();
    let schools = w.people[i].cal.offers.clone();
    w.people[i].family.past = None;
    w.people[i].family.set_word(0.5);
    let read = |w: &World, v| recruiting::appeals_by(w, i, &schools, v);
    let before = [View::His, View::Theirs, View::Both].map(|v| read(&w, v));
    w.people[i].family.past = Some(schools[2] as u16);
    let after = [View::His, View::Theirs, View::Both].map(|v| read(&w, v));
    let up = |k: usize, j: usize| after[k][j] - before[k][j];
    assert!(up(0, 2).abs() < 1e-9, "not his");
    assert!(up(1, 2) > 0.05, "{}", up(1, 2));
    assert!((up(2, 2) - 0.5 * up(1, 2)).abs() < 1e-6);
    assert!(up(1, 0).abs() < 1e-9);
}

#[test]
fn a_save_keeps_a_familys_wishes_and_an_older_file_gets_them() {
    let (mut w, boys) = offered();
    let (kept, old, committed) = (boys[0], boys[1], boys[2]);
    w.people[kept].family.past = Some(7);
    for i in [old, committed] {
        // As a file from before reads.
        w.people[i].family.word = 0.0;
        w.people[i].family.past = None;
    }
    w.people[committed].cal.commit = Some((w.people[committed].cal.offers[0], w.today, false));
    let was = w.people[kept].family.clone();
    let settled = w.people[committed].family.decider_wants;
    let f = std::env::temp_dir().join(format!("afm-family-say-{}.afmworld", std::process::id()));
    crate::save::write_world(&w, &f, "test", "", None).unwrap();
    let r = crate::save::read_world(&f).unwrap();
    std::fs::remove_file(&f).ok();
    let now = &r.people[kept].family;
    assert_eq!((now.word, now.past), (was.word, was.past));
    assert!(far(&now.decider_wants, &was.decider_wants) < 1e-6);
    // The boy still open has a family of his own now, his own wants as they
    // were; the committed one keeps what he decided on.
    let open = &r.people[old].family;
    assert!(open.has_say());
    assert!(far(&open.own_wants, &w.people[old].family.own_wants) < 1e-6);
    let done = &r.people[committed].family;
    assert!(!done.has_say());
    assert!(far(&done.decider_wants, &settled) < 1e-6);
}

#[test]
fn a_boy_who_listens_gives_his_family_more_weight() {
    let (_, f) = families(1).remove(0);
    let word = |coachability: f64, loyalty: u8, ego: u8| {
        let (w, boys) = offered();
        let mut p = w.people[boys[0]].player.personality;
        p.coachability = coachability;
        (p.traits.loyalty, p.traits.ego) = (loyalty, ego);
        let mut f = f.clone();
        background::listens(&mut f, &p);
        f.word
    };
    assert!(word(18.0, 18, 4) > word(4.0, 4, 18) + 0.1);
}
