//! A class a boy missed too often doesn't count: he is told first, he can
//! make the hours up, the committee hears him, and what he still owes sits
//! him, keeps him from graduating and leaves him short of qualifying until
//! he wins it back.

use super::super::school::credit::{self, Credit};
use super::school::{boys, fall, weeks};
use super::*;
use crate::world::data::Division;
use crate::world::qualify::certify;
use crate::world::recruiting::Eligibility;

/// Texas has one rule for every school, a tenth of the days whatever the
/// reason; elsewhere a school's own board has one or it doesn't.
#[test]
fn the_state_or_the_board_decides() {
    let (mut w, h, _) = fall();
    let texas = credit::rule(&w, h).expect("Texas has a rule");
    assert!(texas.state && texas.other == 1.0 && (8.0..9.5).contains(&texas.may), "{texas:?}");
    let s = w.high_schools[h].state;
    let mut at = |code: &str| {
        w.states[s].code = code.into();
        credit::rule(&w, h)
    };
    assert_eq!(at("WA"), None);
    assert_eq!(at("SC").map(|r| (r.may.round(), r.other)), Some((5.0, 0.0)));
    assert!(at("LA").is_some_and(|r| r.may < texas.may));
    assert!(at("TN").is_some_and(|r| !r.state && [5.0, 8.0, 10.0, 15.0].contains(&r.may)));
    let some = at("OH");
    assert_eq!(some, at("OH"), "a board keeps its rule");
}

/// 18 days skipped by November put a Texan past the tenth he may miss.
/// He hears it before he loses anything; most make it up or are let off, and
/// a boy who was there loses none.
#[test]
fn he_is_told_before_he_loses_credit() {
    let (mut w, h, monday) = fall();
    let team = boys(&mut w, h, 800, 2);
    let (there, cut) = team.split_at(400);
    let turn = Date::ymd(w.year, 11, 9).on_or_after(Weekday::Mon);
    weeks(&mut w, monday, turn);
    w.folk.school_credit.clear();
    for &i in there {
        w.people[i].cal.hs_going.set_missed(1);
    }
    for &i in cut {
        w.people[i].cal.hs_going.set_missed(18);
    }
    let past = |w: &World, who: &[usize]| {
        who.iter().filter(|&&i| credit::look(w, &w.people[i]).is_some_and(|l| l.letter() == 2)).count()
    };
    w.today = turn;
    println!("past the line in November: {} of those there, {} of those not", past(&w, there), past(&w, cut));
    assert!(past(&w, there) < 40 && past(&w, cut) == 400);
    let words = credit::words(&w, &w.people[cut[0]]);
    assert!(words[0].0.contains("no credit unless he makes up"), "{words:?}");
    assert!(cut.iter().all(|i| credit::owed(&w, w.people[*i].player.id).is_none()), "nothing lost yet");
    // Into the spring: the hours he made up, and the committee.
    let spring = Date::ymd(w.year + 1, 1, 12).on_or_after(Weekday::Mon);
    weeks(&mut w, turn, spring);
    let lost = |w: &World, who: &[usize]| {
        who.iter().filter(|&&i| credit::owed(w, w.people[i].player.id).is_some()).count() as f64 / who.len() as f64
    };
    let (a, b) = (lost(&w, there), lost(&w, cut));
    println!("lost credit: {:.1}% of those there, {:.1}% of those not", 100.0 * a, 100.0 * b);
    assert!(a < 0.01 && (0.01..0.2).contains(&b), "{a} {b}");
    let log = &w.log;
    assert!(log.hs_credit_let > 0 && log.hs_credit_lost > 0 && log.hs_credit_over >= log.hs_credit_lost, "{log:?}");
    let i = *cut.iter().find(|&&i| credit::owed(&w, w.people[i].player.id).is_some()).unwrap();
    assert!(w.people[i].notes.iter().any(|n| n.starts_with("Lost credit for ")));
    // Your academic office told you.
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let told: Vec<&String> =
        mails.iter().filter(|m| m.subject == "Class credit and attendance").flat_map(|m| &m.body).collect();
    assert!(told.iter().any(|b| b.contains("Past what they may miss")), "{told:?}");
}

/// What he owes until he wins it back: his season, his diploma, January at
/// college and the NCAA's 16 courses.
#[test]
fn what_he_owes_follows_him() {
    let (mut w, h, _) = fall();
    let s = w.high_schools[h].state;
    let team = boys(&mut w, h, 300, 1);
    let i = team[0];
    let id = w.people[i].player.id;
    let sits = |w: &World| credit::opening(w, s).iter().any(|x| x.1 == i);
    assert!(!sits(&w) && !credit::stays(&w, i) && credit::courses_owed(&w, id) == 0);
    // Four semesters lost leave a Texan the five credits a year he needs.
    w.folk.school_credit.insert(id, Credit::owing(4, 0));
    assert!(!sits(&w) && credit::stays(&w, i) && credit::courses_owed(&w, id) == 2);
    w.folk.school_credit.insert(id, Credit::owing(4, 1));
    assert!(sits(&w));
    // A spare elective costs him no diploma.
    w.folk.school_credit.insert(id, Credit::owing(0, 2));
    assert!(!credit::stays(&w, i) && credit::owed(&w, id).is_some());
    // A course short can be taken in the summer, two can't, unless the
    // staffs that want him have him win one back before June.
    let year = w.year + 1;
    let tiers = |w: &World, owed: u8, wanted: f64, d: Division| {
        let ok = |&&i: &&usize| certify(&w.people[i], d, wanted, owed, year, 9).tier == Eligibility::Qualifier;
        team.iter().filter(ok).count() as f64 / team.len() as f64
    };
    let (none, one, two) =
        (tiers(&w, 0, 0.0, Division::FBS), tiers(&w, 1, 0.0, Division::FBS), tiers(&w, 2, 0.0, Division::FBS));
    println!("qualify at a 2.9: {none:.2} owing nothing, {one:.2} a course, {two:.2} two");
    assert!(none > 0.9 && one > 0.6 && one < none && two == 0.0, "{none} {one} {two}");
    let wanted = tiers(&w, 2, 0.5, Division::FBS);
    assert!((0.4..0.9).contains(&wanted), "{wanted}");
    assert_eq!(tiers(&w, 2, 0.0, Division::D3), 0.0, "no diploma, no college");
}

/// The summer: a class taken again, passed about as often as real credit
/// recovery is, and a boy who left high school is forgotten.
#[test]
fn he_wins_it_back_in_the_summer() {
    let (mut w, h, _) = fall();
    let team = boys(&mut w, h, 800, 3);
    for &i in &team {
        w.folk.school_credit.insert(w.people[i].player.id, Credit::owing(1, 0));
    }
    let gone = w.people[team[0]].player.id;
    w.people[team[0]].stage = Stage::PrepSchool;
    let july = Date::ymd(w.year + 1, 7, 1);
    w.today = july;
    weeks(&mut w, july.on_or_after(Weekday::Mon), july.add(31));
    let left = team.iter().filter(|&&i| credit::owed(&w, w.people[i].player.id).is_some()).count() as f64;
    let won = 1.0 - left / 799.0;
    println!("won back over the summer: {:.0}%", 100.0 * won);
    assert!((0.3..0.6).contains(&won), "{won}");
    assert!(!w.folk.school_credit.contains_key(&gone));
}
