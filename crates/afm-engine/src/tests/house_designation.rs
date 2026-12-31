//! The House settlement's designated walk-ons (audit item 20, the FCS
//! lane's findings): a program names only as many walk-ons as its 2024-25
//! roster runs over the limit, the best first, and the flag is stored on
//! the man, in world files too.

use crate::world::data::Division;
use crate::world::{Person, Signed, Stage, World, WorldOptions, counts, ncaa, recruiting};

fn world() -> (World, usize) {
    let mut w = World::empty(WorldOptions { scale: 0.002, ..Default::default() });
    for age in [17, 16, 15] {
        w.add_class_aged(age);
    }
    let j = w
        .programs
        .iter()
        .position(|p| p.division == Division::FBS && p.plays(2024) && ncaa::whole_roster_limit(p, ncaa::HOUSE_START))
        .unwrap();
    (w, j)
}

/// Puts high schooler `i` on program `j`'s roster, class of `class_of`,
/// one season played.
fn enroll(w: &mut World, i: usize, j: usize, class_of: i32, walk_on: bool) {
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(j);
    p.path = vec![j];
    p.class_of = class_of;
    p.college_seasons = 1;
    p.walk_on = walk_on;
}

#[test]
fn only_the_excess_is_designated_best_first() {
    let (mut w, j) = world();
    let limit = ncaa::roster_limits(&w.programs[j], ncaa::HOUSE_START).0;
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    assert!(kids.len() > limit + 20, "enough people to fill a roster");
    let mut it = kids.into_iter();
    // A roster of the limit less five on aid, ten walk-ons with a 2025
    // season ahead, one in his last season (2024) and one with none left.
    let aid = limit - 5;
    for i in it.by_ref().take(aid) {
        enroll(&mut w, i, j, 2022, false);
    }
    let walk_ons: Vec<usize> = it.by_ref().take(10).collect();
    for &i in &walk_ons {
        enroll(&mut w, i, j, 2022, true);
    }
    let last = it.next().unwrap();
    enroll(&mut w, last, j, 2020, true);
    let gone = it.next().unwrap();
    enroll(&mut w, gone, j, 2019, true);
    // Three walk-on signees for the 2024 class.
    let signees: Vec<usize> = it.by_ref().take(3).collect();
    for &i in &signees {
        let today = w.today;
        w.people[i].cal.signed = Some(Signed {
            program: j,
            walk_on: true,
            date: today,
            early_enrollee: false,
            flipped: false,
            committed: None,
        });
    }
    w.rebuild_rosters();
    // Next fall: the aid men, the ten, the man in his last season and the
    // signees (the man with no season left is going).
    let over = aid + 10 + 1 + 3 - limit;
    counts::designate(&mut w);
    assert!(w.house_designated);
    let named: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].designated).collect();
    assert_eq!(named.len(), over, "as many as the roster runs over");
    assert!(!w.people[last].designated && !w.people[gone].designated, "only men here in 2025");
    // The best first, among the walk-ons and the walk-on signees.
    let pool: Vec<usize> = walk_ons.iter().chain(&signees).copied().collect();
    let worst_named = named.iter().map(|&i| w.people[i].player.overall()).fold(f64::INFINITY, f64::min);
    let best_left = pool
        .iter()
        .filter(|&&i| !w.people[i].designated)
        .map(|&i| w.people[i].player.overall())
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(worst_named >= best_left, "named {worst_named:.1}, left {best_left:.1}");
    // The rule: a designated walk-on takes no place under the House limit;
    // any other walk-on takes one; on scholarship he stays exempt (the
    // NCAA's questions and answers, 29 May 2026, C42), and at a new school
    // that signs him on scholarship too (C14).
    let season = ncaa::HOUSE_START;
    let d = *named.iter().find(|&&i| w.people[i].stage == Stage::College).expect("a rostered man named");
    let u = *walk_ons.iter().find(|&&i| !w.people[i].designated).unwrap();
    assert!(!recruiting::takes_a_place(&w.people[d], true, season));
    assert!(recruiting::takes_a_place(&w.people[u], true, season));
    assert!(!recruiting::takes_a_place(&w.people[u], false, season), "outside a scholarship limit");
    w.people[d].walk_on = false;
    assert!(!recruiting::takes_a_place(&w.people[d], true, season), "exempt on scholarship too");
    assert!(recruiting::takes_a_place(&w.people[d], false, season), "a scholarship limit counts him");
    assert!(!counts::signee_takes_a_place(&w.people[d], false, true));
    w.people[d].walk_on = true;
    // A signee named takes no place at his school; one not named does.
    for &i in &signees {
        let p = &w.people[i];
        assert_eq!(counts::signee_takes_a_place(p, true, true), !p.designated);
    }
}

#[test]
fn the_flag_is_kept_in_files_and_old_files_keep_their_rule() {
    let (mut w, j) = world();
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(3).collect();
    for &i in &kids {
        enroll(&mut w, i, j, 2023, true);
    }
    // Written only when it is true, and read back as it was written.
    w.people[kids[0]].designated = true;
    for (k, &i) in kids.iter().enumerate() {
        let bytes = rmp_serde::to_vec_named(&w.people[i]).unwrap();
        let has = bytes.windows(10).any(|b| b == b"designated");
        assert_eq!(has, k == 0, "the key only when designated");
        let back: Person = crate::save::from_bytes(&bytes).unwrap();
        assert_eq!(back.designated, k == 0);
        assert!(back.walk_on);
    }
    // A file from before the flag, past the designation day: every walk-on
    // from the 2025 class or before stays outside the limit.
    w.people[kids[0]].designated = false;
    w.people[kids[2]].class_of = ncaa::HOUSE_START + 1;
    w.house_designated = false;
    w.year = ncaa::HOUSE_START + 1;
    w.prev_dates = None;
    assert!(recruiting::next_class(&w) >= ncaa::HOUSE_START);
    let kept = |w: &World| w.people.iter().filter(|p| p.later.stored().is_some()).count();
    let before = kept(&w);
    counts::designations_after_load(&mut w);
    assert_eq!(kept(&w), before, "nobody gains a college part from it");
    assert!(w.house_designated);
    assert!(w.people[kids[0]].designated && w.people[kids[1]].designated);
    assert!(!w.people[kids[2]].designated, "a later class is never designated");
}
