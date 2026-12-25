//! What a signing day leaves behind (`world/front_office/signing_day.rs`):
//! the day kept for the class page, why a commitment held off, why a man
//! chose another school, and the rules of the day (nobody past your class's
//! total, nobody signed the morning he is first offered).

use super::class_places::{over_by, person};
use crate::world::data::Division;
use crate::world::front_office::signing_day::{self as sd, Kind};
use crate::world::front_office::{class_places as cp, college as desk};
use crate::world::recruiting::{self, SignStage, next_class, signing_stage};
use crate::world::{Stage, World};

/// An FBS school that isn't yours.
fn other(w: &World, mine: usize) -> usize {
    (0..w.programs.len()).find(|&j| j != mine && w.programs[j].division == Division::FBS).unwrap()
}

/// The day is kept: every letter of yours, every commitment who held off
/// with a reason, and the men told there was no place. The next morning it
/// still reads the same, and it survives a save.
#[test]
fn a_signing_day_is_kept_with_a_reason_for_every_man_who_held_off() {
    let (mut w, mine, ids) = over_by(2);
    let season = next_class(&w) - 1;
    let d = w.today;
    signing_stage(&mut w, SignStage::Early, season);
    let day = sd::days(&w).next().expect("the day is kept").clone();
    assert_eq!((day.date, day.class), (d, season + 1));
    let mut seen = 0;
    for &id in &ids {
        let p = person(&w, id);
        if p.cal.signed.is_some_and(|s| s.program == mine) {
            assert!(day.letters.iter().any(|l| l.id == id && l.ours), "{} signed with you", p.name);
        } else if p.cal.signed.is_none() && p.cal.commit.is_some_and(|c| c.0 == mine) {
            let h = day.held.iter().find(|h| h.id == id).expect("a man who held off is on the page");
            assert_eq!(h.name, p.name);
            assert!(h.why.len() > 15, "with his reason: {:?}", h.why);
            seen += 1;
        }
    }
    assert_eq!(day.held.len(), seen, "nobody else held off: {:?}", day.held);
    w.today = d.add(1);
    assert_eq!(sd::days(&w).next(), Some(&day), "the page reads the same the next day");
    let desk = &w.front_office.college.sign_days;
    let back: sd::Book = serde_json::from_str(&serde_json::to_string(desk).unwrap()).unwrap();
    assert_eq!(&back, desk);
}

/// Why he chose another school is the thing that decided it: his grades,
/// the place you didn't have, the flip, and only then his race.
#[test]
fn a_lost_recruit_reads_the_thing_that_decided_it() {
    let (mut w, mine, ids) = over_by(4);
    let to = other(&w, mine);
    let at = |w: &World, id: u32| w.person_at(id).unwrap();
    let d = w.today;
    // A commitment of yours who flips.
    let i = at(&w, ids[0]);
    recruiting::commit_now(&mut w, i, to, d, false);
    let l = sd::loss(&w, ids[0]).unwrap();
    assert_eq!((l.kind, l.to), (Kind::Flipped, to));
    assert!(l.why.contains("committed to you and flipped"), "{}", l.why);
    // He changes his mind: both choices keep their reason, the last speaks.
    let next = (to + 1..w.programs.len()).find(|&j| j != mine && w.programs[j].division == Division::FBS).unwrap();
    recruiting::commit_now(&mut w, i, next, d, false);
    assert_eq!(sd::loss(&w, ids[0]).unwrap().to, next);
    assert_eq!(sd::loss_to(&w, ids[0], to).unwrap().kind, Kind::Flipped);
    // One you told there was no place.
    let last = *ids.last().unwrap();
    assert!(cp::over(&w).contains(&last), "the class is still over");
    desk::pull(&mut w, last).unwrap();
    let i = at(&w, last);
    recruiting::commit_now(&mut w, i, to, d, false);
    assert_eq!(sd::loss(&w, last).unwrap().kind, Kind::NoPlace);
    // One holding your offer whose grades fall short at your school.
    let id = ids[1];
    let i = at(&w, id);
    w.people[i].cal.commit = None;
    w.people[i].bg.gpa = 1.3;
    w.people[i].cal.test_score = None;
    // An NAIA school keeps no line of the NCAA's.
    let small = (0..w.programs.len()).find(|&j| w.programs[j].division == Division::NAIA).unwrap();
    if desk::short_of_line(&w, small, i).is_none() {
        recruiting::commit_now(&mut w, i, small, d, false);
        let l = sd::loss(&w, id).unwrap();
        assert_eq!(l.kind, Kind::CantSign, "{}", l.why);
    }
    // One who only weighed the schools.
    let id = ids[2];
    let i = at(&w, id);
    w.people[i].cal.commit = None;
    recruiting::commit_now(&mut w, i, to, d, false);
    let l = sd::loss(&w, id).unwrap();
    assert_eq!(l.kind, Kind::Race, "{}", l.why);
    // A man you never offered isn't a loss of yours.
    let i = (0..w.people.len())
        .find(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool
                && p.cal.commit.is_none()
                && !p.cal.offers.contains(&mine)
                && !ids.contains(&p.player.id)
                && !w.front_office.college.board.iter().any(|t| t.id == p.player.id)
        })
        .unwrap();
    let id = w.people[i].player.id;
    recruiting::commit_now(&mut w, i, to, d, false);
    assert!(sd::loss(&w, id).is_none());
}

/// A man who left you and then left that school too is open again: the
/// signing day that finds him so no longer counts him as lost, and an
/// earlier day still does.
#[test]
fn a_man_who_is_open_again_is_no_longer_lost() {
    let (mut w, mine, ids) = over_by(0);
    let to = other(&w, mine);
    let d = w.today;
    let (gone, back) = (ids[0], ids[1]);
    for id in [gone, back] {
        let i = w.person_at(id).unwrap();
        recruiting::commit_now(&mut w, i, to, d, false);
    }
    let stood = |w: &World, id: u32, d| sd::loss(w, id).unwrap().stood(d);
    assert!(stood(&w, gone, d) && stood(&w, back, d));
    let i = w.person_at(back).unwrap();
    w.people[i].cal.commit = None;
    w.today = d.add(3);
    let class = next_class(&w);
    sd::close(&mut w, class, &[], &[]);
    assert!(stood(&w, gone, w.today), "he is still with them");
    assert!(!stood(&w, back, w.today), "he is open again");
    assert!(stood(&w, back, d), "he was theirs on the earlier day");
}

/// Your coordinator, filling the board on signing morning, offers new men
/// and signs none of them that day; and the class never goes past its
/// total.
#[test]
fn the_coordinators_new_offers_dont_sign_the_same_morning() {
    let (mut w, mine, ids) = over_by(0);
    // Two of the class's places open again.
    for &id in &ids[..2] {
        let i = w.person_at(id).unwrap();
        w.people[i].cal.commit = None;
        w.people[i].cal.offers.retain(|&j| j != mine);
        w.front_office.college.board.retain(|t| t.id != id);
    }
    let d = w.today;
    cp::close_day(&mut w, d);
    let room = cp::read(&w, mine).raw();
    assert!(room >= 2);
    w.front_office.fill_board = true;
    let before: Vec<u32> = w.front_office.college.board.iter().map(|t| t.id).collect();
    let season = next_class(&w) - 1;
    signing_stage(&mut w, SignStage::Early, season);
    for t in w.front_office.college.board.iter().filter(|t| !before.contains(&t.id) && t.offered == Some(d)) {
        let p = person(&w, t.id);
        assert!(p.cal.signed.is_none_or(|s| s.program != mine), "{} was offered and signed the same morning", p.name);
    }
    assert!(cp::read(&w, mine).raw() >= 0, "never past the class's total");
}
