//! What moved the class's places (sanity check hands-on, lane J7,
//! `world/front_office/class_places.rs`).

use crate::calendar::Date;
use crate::world::front_office::class_places::{self as cp, Book, Part, Parts};
use crate::world::{Signed, Stage, World};

use super::legacy;

/// A college seat with a roster small enough that the class has room.
fn seat() -> (World, usize) {
    let mut w = legacy::seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    w.programs[mine].roster.truncate(20);
    // Your desk is set up the first time its day runs or it is read.
    crate::world::front_office::college::ready(&mut w);
    (w, mine)
}

/// A man who signed with `mine` as a transfer from `from`.
fn transfer(w: &mut World, mine: usize, from: usize) -> u32 {
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let d = w.today;
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(from);
    p.walk_on = false;
    p.cal.commit = None;
    p.cal.portal = None;
    p.cal.signed =
        Some(Signed { program: mine, walk_on: false, date: d, early_enrollee: false, flipped: false, committed: None });
    p.player.id
}

/// A signed transfer lowers the places by one, and the day's line names him.
#[test]
fn a_signed_transfer_lowers_the_places_by_one_and_writes_a_line_naming_him() {
    let (mut w, mine) = seat();
    let d = w.today;
    cp::close_day(&mut w, d);
    let first = cp::read(&w, mine);
    assert!(first.raw() > 0, "the class has room to lose one: {}", first.raw());
    assert!(cp::book(&w).lines.is_empty(), "the first close has nothing to compare with");
    let from = (0..w.programs.len()).find(|&j| j != mine).unwrap();
    let id = transfer(&mut w, mine, from);
    let next = d.add(1);
    cp::close_day(&mut w, next);
    let after = cp::read(&w, mine);
    assert_eq!(after.raw(), first.raw() - 1, "one place gone");
    let book = cp::book(&w);
    assert_eq!(book.lines.len(), 1, "one part moved: {:?}", book.lines);
    let l = &book.lines[0];
    assert_eq!((l.part, l.delta, l.date), (Part::Signed, -1, next));
    assert_eq!(l.ids, vec![id]);
    let name = w.people.iter().find(|p| p.player.id == id).unwrap().name.clone();
    let text = cp::words(&w, l);
    assert!(text.contains(&name) && text.contains("transfer from") && text.contains("1 place less"), "{text}");
    // The same day closed twice writes nothing more.
    cp::close_day(&mut w, next);
    assert_eq!(cp::book(&w).lines.len(), 1);
}

/// The lines of a day add up to the move of the number, part by part.
#[test]
fn the_lines_add_up_to_the_move_of_the_number() {
    let d = Date::ymd(2038, 1, 20);
    let before = Parts {
        year: 2038,
        limit: 105,
        back: 70.4,
        signed_n: 4,
        signed: vec![1, 2, 3, 4],
        committed_n: 3,
        committed: vec![10, 11, 12],
        held: 3,
        cap_left: 40,
        chances: vec![(20, 40), (21, 90), (22, 100)],
    };
    let mut now = before.clone();
    now.signed_n = 6;
    now.signed = vec![1, 2, 3, 4, 5, 6];
    now.committed_n = 5;
    now.committed = vec![10, 11, 12, 13, 14];
    now.back = 78.1;
    now.chances = vec![(20, 100), (21, 100), (22, 100)];
    now.held = 4;
    let lines = cp::lines(&before, &now, d);
    let total: i32 = lines.iter().map(|l| l.delta).sum();
    assert_eq!(total, now.raw() - before.raw(), "{lines:?}");
    let parts: Vec<Part> = lines.iter().map(|l| l.part).collect();
    assert_eq!(parts, vec![Part::Signed, Part::Committed, Part::Stay, Part::Held]);
    let stay = lines.iter().find(|l| l.part == Part::Stay).unwrap();
    assert_eq!(stay.ids, vec![20, 21], "the man expected to go who stayed first");
    // Nothing moved, no lines.
    assert!(cp::lines(&before, &before, d).is_empty());
}

/// The minus the screens cut off shows: more commitments than places.
#[test]
fn a_class_over_its_places_reads_the_minus() {
    let p = Parts { limit: 105, back: 100.0, signed_n: 0, held: 3, cap_left: 40, committed_n: 4, ..Default::default() };
    assert_eq!(p.raw(), -2, "room 5, less 3 for specialists, less 4 committed");
    let sum = p.sum();
    assert_eq!(sum.first().unwrap().1, 105);
    assert_eq!(sum.last().unwrap(), &("Committed to you".to_string(), -4));
}

/// The letter comes once, not daily, and again only when more wait.
#[test]
fn the_letter_comes_once_not_daily() {
    let mut b = Book::default();
    let d = Date::ymd(2038, 1, 20);
    assert!(b.alert(d, vec![7], 0), "the day a yes first waits");
    assert!(!b.alert(d.add(1), vec![7], 0), "the same wait the next day");
    assert!(!b.alert(d.add(2), vec![7], -1), "still the same one man");
    assert!(b.alert(d.add(3), vec![7, 8], -2), "a second man waits: worse");
    assert!(!b.alert(d.add(4), vec![8], -1), "one wait ended: no letter");
    assert!(!b.alert(d.add(5), vec![8, 9], -1), "back to two is no worse than the letter before");
    assert_eq!(b.alerts.len(), 2);
    assert!(!b.alert(d.add(6), Vec::new(), 2), "nobody waits");
    assert!(b.alert(d.add(9), vec![9], 0), "a new wait writes again");
    assert_eq!(b.alerts.len(), 3);
}

/// The ledger is saved with the desk and loads back the same.
#[test]
fn the_lines_survive_save_and_load() {
    let (mut w, mine) = seat();
    let d = w.today;
    cp::close_day(&mut w, d);
    let from = (0..w.programs.len()).find(|&j| j != mine).unwrap();
    transfer(&mut w, mine, from);
    cp::close_day(&mut w, d.add(1));
    w.front_office.college.class_places.alert(d.add(1), vec![42], -1);
    let kept = w.front_office.college.class_places.clone();
    assert!(!kept.lines.is_empty() && kept.last.is_some());
    let bytes = rmp_serde::to_vec_named(&w.front_office.college).unwrap();
    let back: crate::world::front_office::college::CollegeDesk = rmp_serde::from_slice(&bytes).unwrap();
    assert_eq!(back.class_places, kept);
    // An old save without the book loads empty.
    let mut old = w.front_office.college.clone();
    old.class_places = Book::default();
    let bytes = rmp_serde::to_vec_named(&old).unwrap();
    let back: crate::world::front_office::college::CollegeDesk = rmp_serde::from_slice(&bytes).unwrap();
    assert!(back.class_places.is_empty());
}

/// A new class starts its own account.
#[test]
fn the_class_rolling_over_clears_the_lines() {
    let (mut w, mine) = seat();
    let d = w.today;
    cp::close_day(&mut w, d);
    let from = (0..w.programs.len()).find(|&j| j != mine).unwrap();
    transfer(&mut w, mine, from);
    cp::close_day(&mut w, d.add(1));
    assert!(!cp::book(&w).lines.is_empty());
    w.front_office.college.class_places.year -= 1;
    cp::close_day(&mut w, d.add(2));
    assert!(cp::book(&w).lines.is_empty(), "last year's class's lines are gone");
}
