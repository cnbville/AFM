//! What moved the class's places (sanity check hands-on, lane J7,
//! `world/front_office/class_places.rs`).

use crate::calendar::Date;
use crate::same::Same;
use crate::world::front_office::class_places::{self as cp, Book, Part, Parts};
use crate::world::{Signed, Stage, World};

use super::legacy;

/// A college seat with a roster small enough that the class has room.
fn seat() -> (World, usize) {
    let mut w = legacy::seat("scholarship");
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
    assert!(b.alert(d.add(10), vec![9], 2), "the class has places again: the yes is your call");
    assert!(!b.alert(d.add(11), vec![9], 2), "said once");
    assert_eq!(b.alerts.len(), 4);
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
    let back: crate::world::front_office::college::CollegeDesk = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.class_places, kept);
    // An old save without the book loads empty.
    let mut old = w.front_office.college.clone();
    old.class_places = Book::default();
    let bytes = rmp_serde::to_vec_named(&old).unwrap();
    let back: crate::world::front_office::college::CollegeDesk = crate::save::from_bytes(&bytes).unwrap();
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

// --- A class over its places (hands-on J16) ----------------------------------------------

/// Commits `n` recruits of the class signing next to `mine`, each with your
/// offer and a big NIL promise on your board in the order committed:
/// unranked qualifiers above the school's bar, so signing day reads them as
/// it reads any commitment of yours that holds.
fn commit(w: &mut World, mine: usize, n: usize) -> Vec<u32> {
    use crate::world::front_office::college::{Source, Target};
    use crate::world::recruiting as rec;
    let year = rec::next_class(w);
    let d = w.today;
    let bar = w.programs[mine].admissions_bar;
    let div = w.programs[mine].division;
    let mut free: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool
                && p.class_of == year
                && p.cal.commit.is_none()
                && p.cal.signed.is_none()
                && p.stars == 0
                && !p.player.position.is_specialist()
                && p.bg.gpa > bar.max(2.6)
                && rec::ncaa_tier(div, rec::eligibility_gpa(p.bg.gpa, p.cal.test_score, year))
                    != rec::Eligibility::NonQualifier
                && !w.front_office.college.board.iter().any(|t| t.id == p.player.id)
        })
        .collect();
    free.sort_by(|&a, &b| w.people[a].player.overall().same_cmp(&w.people[b].player.overall()));
    let mut ids = Vec::new();
    for &i in free.iter().take(n) {
        let id = w.people[i].player.id;
        let p = &mut w.people[i];
        p.cal.commit = Some((mine, d, false));
        p.cal.offers.push(mine);
        w.front_office.college.board.push(Target {
            id,
            added: d,
            by: Source::You,
            offered: Some(d),
            pulled: None,
            priority: false,
            // Your money keeps them yours: another staff's NIL money would
            // flip them, and a flip makes room.
            nil: Some(2.0e6),
            nil_coll: None,
            years: 0,
            why: None,
            seen: crate::world::front_office::college::Standing::CommittedHere,
        });
        ids.push(id);
    }
    assert_eq!(ids.len(), n, "{n} recruits of the class of {year} to commit");
    ids
}

/// A seat whose class is `over` past its places: (world, program, the
/// commitments in board order).
pub(super) fn over_by(over: usize) -> (World, usize, Vec<u32>) {
    // The country's biggest name: its commitments hold.
    let mut w = World::empty(crate::world::WorldOptions {
        scale: 0.001,
        history_years: 0,
        start_year: 2037,
        ..Default::default()
    });
    let top = (0..w.programs.len())
        .filter(|&j| w.programs[j].division == crate::world::data::Division::FBS)
        .max_by(|&a, &b| w.programs[a].prestige.same_cmp(&w.programs[b].prestige))
        .unwrap();
    w.start_career(&legacy::you(), crate::world::seat::Job::College(top), 7);
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    crate::world::front_office::college::ready(&mut w);
    w.add_class_aged(17);
    let year = crate::world::recruiting::next_class(&w);
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool && p.player.age == 17) {
        p.class_of = year;
    }
    // A full roster leaves a few places: the class fills them.
    // A roster that leaves a few places: the class fills them.
    let mut spare = (0..w.people.len())
        .filter(|&i| w.people[i].stage != Stage::HighSchool || w.people[i].class_of < year)
        .collect::<Vec<_>>()
        .into_iter();
    while cp::read(&w, mine).raw() > 4 {
        let i = spare.next().expect("men for the roster");
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.college = Some(mine);
        p.cal = Default::default();
        p.class_of = year - 2;
        w.programs[mine].roster.push(i);
    }
    let d = w.today;
    cp::close_day(&mut w, d);
    let room = cp::read(&w, mine).raw();
    assert!(room > 0 && room <= 4, "the class has room: {room}");
    let ids = commit(&mut w, mine, room as usize + over);
    cp::close_day(&mut w, d.add(1));
    w.today = d.add(1);
    assert_eq!(cp::read(&w, mine).raw(), -(over as i32), "the class is {over} over");
    (w, mine, ids)
}

pub(super) fn person(w: &World, id: u32) -> &crate::world::Person {
    w.people.iter().find(|p| p.player.id == id).unwrap()
}

/// The day a class goes over, the last of your commitments on your board is
/// named in one item on the list of what needs you, with your board as its
/// door; making room (pulling another commitment) closes it.
#[test]
fn a_class_one_over_names_its_last_commitment_until_you_make_room() {
    use crate::world::decisions::{self, Source};
    let (mut w, _mine, ids) = over_by(1);
    let last = *ids.last().unwrap();
    assert_eq!(cp::over(&w), vec![last], "the last commitment on your board");
    let item = decisions::open(&w).into_iter().find(|d| d.source == Source::ClassOver).expect("on the list");
    assert!(item.what.contains(&person(&w, last).name) && item.what.contains("1 over"), "{item:?}");
    assert!(item.costs && item.by.is_some(), "signing day comes back for it: {item:?}");
    assert!(item.if_not.contains("recruiting coordinator"), "{item:?}");
    // You make room: another commitment's offer pulled.
    crate::world::front_office::college::pull(&mut w, ids[0]).unwrap();
    assert!(cp::over(&w).is_empty(), "room made");
    assert!(!decisions::open(&w).iter().any(|d| d.source == Source::ClassOver), "the item closes");
}

/// Telling the man yourself: his commitment ends with "no place" in his
/// file and the news, never a flip, and the item closes.
#[test]
fn telling_him_there_is_no_place_ends_it_and_closes_the_item() {
    use crate::world::decisions::{self, Source};
    let (mut w, _mine, ids) = over_by(1);
    let last = *ids.last().unwrap();
    let text = crate::world::front_office::college::pull(&mut w, last).unwrap();
    assert!(text.contains("no place"), "{text}");
    let p = person(&w, last);
    assert!(p.cal.commit.is_none(), "his commitment ended");
    assert!(p.notes.iter().any(|n| n.contains("no place left for him")), "{:?}", p.notes);
    assert_eq!(w.log.no_place, 1);
    assert!(cp::over(&w).is_empty());
    assert!(!decisions::open(&w).iter().any(|d| d.source == Source::ClassOver));
    let flips = w.calendar.events.values().flatten().filter(|e| e.text.contains("flip")).count();
    assert_eq!(flips, 0, "no line calls it a flip");
}

/// Left to signing day: your recruiting coordinator tells the last of your
/// commitments on your board there is no place, the morning report says so
/// for each, their offers come off your board, and nothing calls it a flip,
/// a signature elsewhere included. A commitment who takes another school's
/// offer that day opens a place for the next man, as a real flip does, so
/// the class is four over and the test reads who was told, not how many.
#[test]
fn left_to_signing_day_the_coordinator_tells_the_last_men() {
    use crate::world::recruiting::{SignStage, next_class, signing_stage};
    let (mut w, mine, ids) = over_by(4);
    let season = next_class(&w) - 1;
    signing_stage(&mut w, SignStage::Final, season);
    let told: Vec<usize> = (0..ids.len())
        .filter(|&k| {
            person(&w, ids[k]).notes.iter().any(|n| n.contains("on signing day") && n.contains("no place left"))
        })
        .collect();
    assert!(!told.is_empty(), "the class was four over");
    assert_eq!(w.log.no_place as usize, told.len());
    // The last on your board: every man told comes after every man who
    // signed with you.
    let signed: Vec<usize> =
        (0..ids.len()).filter(|&k| person(&w, ids[k]).cal.signed.is_some_and(|s| s.program == mine)).collect();
    assert!(!signed.is_empty(), "the class's places were filled");
    assert!(told.iter().all(|t| signed.iter().all(|s| s < t)), "told {told:?} after signed {signed:?}");
    for &k in &told {
        let p = person(&w, ids[k]);
        assert!(p.cal.commit.is_none(), "his commitment ended");
        assert!(p.cal.signed.is_none_or(|s| !s.flipped && s.program != mine), "a signature elsewhere is no flip");
        assert!(!p.notes.iter().any(|n| n.contains("Flipped")), "{:?}", p.notes);
        let act = w.front_office.report.acts.iter().find(|a| a.who.as_ref().is_some_and(|x| x.0 == ids[k]));
        assert!(act.is_some_and(|a| a.what.contains("no place")), "the morning report names him: {act:?}");
        let t = w.front_office.college.board.iter().find(|t| t.id == ids[k]).unwrap();
        assert!(t.pulled.is_some(), "his offer is off your board");
    }
    let flips = w
        .calendar
        .events
        .values()
        .flatten()
        .filter(|e| e.text.contains("flip") && told.iter().any(|&k| e.text.contains(&person(&w, ids[k]).name)));
    assert_eq!(flips.count(), 0, "no news line calls a man told a flip");
}

/// Force Sign (Cain 2026-12-23): a man you took past a full class keeps his
/// place through signing day. The class two over, one of them yours by
/// force, names only the last of the others, and signing day's call never
/// goes to the man you took, last on your board or not.
#[test]
fn a_man_you_forced_past_a_full_class_is_never_told_there_is_no_place() {
    use crate::world::recruiting::{SignStage, next_class, signing_stage};
    let (mut w, _mine, ids) = over_by(2);
    let last = *ids.last().unwrap();
    cp::force(&mut w, last, true);
    assert_eq!(cp::over(&w), vec![ids[ids.len() - 2]], "the one the class was over without him");
    let season = next_class(&w) - 1;
    signing_stage(&mut w, SignStage::Final, season);
    let told = |w: &World, id: u32| person(w, id).notes.iter().any(|n| n.contains("no place left"));
    assert!(!told(&w, last), "{:?}", person(&w, last).notes);
    assert!(told(&w, ids[ids.len() - 2]), "the coordinator told the other");
    assert_eq!(w.log.no_place, 1);
}

/// A new world's empty rosters fill over the classes a roster is made of,
/// whoever fills them, so no later class finds them all full at once.
#[test]
fn an_opening_roster_fills_a_class_at_a_time() {
    use crate::world::data::Division;
    use crate::world::ncaa::roster_limits;
    use crate::world::recruiting::class_outlook;
    let mut w = World::empty(crate::world::WorldOptions { scale: 0.001, ..Default::default() });
    let first = w.year;
    w.programs.iter_mut().for_each(|p| p.opens = first);
    let at = |d: Division| {
        let of = |p: &crate::world::program::Program| p.division == d && p.plays(w.year + 1);
        w.programs.iter().position(|p| of(p) && !crate::world::ncaa::service_academy(p)).unwrap()
    };
    let (fbs, juco) = (at(Division::FBS), at(Division::JUCO));
    let falls = |j: usize| (1..=5).map(|k| roster_limits(&w.programs[j], w.year + k).0).collect::<Vec<_>>();
    assert_eq!(falls(fbs), [24, 48, 72, 95, 95], "the FBS limit before 1992");
    assert_eq!(falls(juco), [43, 85, 85, 85, 85]);
    let o = class_outlook(&w, fbs);
    assert_eq!((o.room, o.limit), (24, 24), "the first class");
    assert!((22..=24).contains(&o.slots), "the class and its kicker's walk-on place: {}", o.slots);
}
