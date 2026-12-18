//! Donors on the mind, the world's side (lane MT1 of
//! `docs/design/talk-understanding.md`, section 9): his money in real terms
//! checked against what he has left, booked once on his own book, money
//! on a recruit held until he signs and freed if he doesn't, the screens
//! reading the same book, the rule book's tie-in, a no kept, and your word
//! about a recruit judged when he signs.

use crate::calendar::Date;
use crate::calendar::infractions::RuleId;
use crate::world::capital::book::{self, State, Way};
use crate::world::capital::gifts::{self, Side};
use crate::world::capital::{self, donors};
use crate::world::folk::cast::{self, CastRef, Role};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::mind::*;
use crate::world::folk::persona::mind_donor as md;
use crate::world::folk::{self, Team};
use crate::world::{Signed, Stage, World};

/// The tiny college seat with its donors built, and one of them seated as
/// the booster you talk with: (world, program, donor id, him).
fn world() -> (World, usize, u32, Them) {
    let mut w = super::legacy::seat("college");
    if w.capital.year == 0 {
        let d = w.today;
        capital::day(&mut w, d);
    }
    let p = w.seat.and_then(|s| s.program).unwrap();
    let r = CastRef::new(Team::College(p), Role::Booster, 0);
    let term = cast::get(&w, r).term;
    let k = donors::of(&w, p)[0];
    for d in w.capital.donors.iter_mut().filter(|d| d.cast == Some((0, term))) {
        d.cast = None;
    }
    let d = &mut w.capital.donors[k];
    d.cast = Some((0, term));
    d.capacity = 4.0e6;
    let id = d.id;
    (w, p, id, Them::Cast(r, term))
}

/// A high school senior of the coming class the program offered.
fn recruit(w: &mut World, p: usize) -> (usize, u32, String) {
    w.add_class_aged(17);
    let class = crate::world::front_office::college::next_class(w);
    let i = (0..w.people.len()).rev().find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let x = &mut w.people[i];
    x.class_of = class;
    x.cal.signed = None;
    x.cal.commit = None;
    x.cal.offers.push(p);
    x.stars = 5;
    (i, x.player.id, x.name.clone())
}

fn sign(w: &mut World, i: usize, program: usize) {
    let today = w.today;
    w.people[i].cal.signed =
        Some(Signed { program, walk_on: false, date: today, early_enrollee: false, flipped: false, committed: None });
}

fn said(amount: f64, way: &str, years: u8, recruit: Option<&str>) -> MoneySaid {
    MoneySaid { amount, way: way.into(), years, room: None, recruit: recruit.map(String::from) }
}

/// His decision booked through the mind's book and carried out.
fn decide(w: &mut World, him: Them, mv: &str, money: Vec<MoneySaid>) -> u32 {
    let f = md::frame(w, him, vec!["Can you help us this year?".into()]).expect("a donor's frame");
    let rec = Record {
        line: "I can help.".into(),
        note: "He asked me straight.".into(),
        decision: Some(Decided {
            mv: mv.into(),
            terms: String::new(),
            reason: "I believe in him".into(),
            wait: None,
            money,
        }),
        ..Record::default()
    };
    let c = check(&f, &rec);
    assert!(c.conflicts.is_empty(), "{:?}", c.conflicts);
    let m = &mut w.folk.live.persona.minds;
    let t = m.ticket();
    let k = m.book(&f, Source::Talk { scene: 1, line: t as u16 }, t, &c).turn();
    let d = m.turns[k].decision.expect("booked");
    md::carry_out(w, d);
    d
}

#[test]
fn a_donor_has_his_means_and_his_moves() {
    let (w, p, id, him) = world();
    assert_eq!(md::donor_of(&w, him), Some((id, p)));
    let f = md::frame(&w, him, Vec::new()).unwrap();
    let m = f.means.as_ref().unwrap();
    assert!(m.left > 0.0 && m.left <= 4.0e6, "{}", m.left);
    assert!(m.collective, "2037 is the NIL era");
    for mv in [Move::Give, Move::GiveYearly, Move::HoldOff, Move::Refuse] {
        assert!(f.moves.contains(&mv), "{mv:?}");
    }
    assert!(f.events.iter().any(|e| e.key.contains("signing")), "{:?}", f.events);
    // A player's frame has no means: his record has no money.
    assert!(md::donor_of(&w, Them::Player(1)).is_none());
}

#[test]
fn his_money_is_checked_part_by_part() {
    let (mut w, p, _, him) = world();
    let (_, _, name) = recruit(&mut w, p);
    let f = md::frame(&w, him, vec!["Would 250k help you, Coach?".into()]).unwrap();
    let left = f.means.as_ref().unwrap().left;
    assert!(md::parts(&f, &[said(250_000.0, "now", 1, None)]).is_ok());
    assert!(matches!(md::parts(&f, &[said(left * 2.0, "now", 1, None)]), Err(Conflict::OverMeans { .. })));
    assert!(matches!(md::parts(&f, &[said(left / 2.0, "yearly", 5, None)]), Err(Conflict::OverMeans { .. })));
    assert!(matches!(md::parts(&f, &[said(50_000.0, "yearly", 1, None)]), Err(Conflict::NoYears)));
    assert!(matches!(md::parts(&f, &[said(50_000.0, "pledge", 3, None)]), Err(Conflict::NoDrive)));
    assert!(matches!(
        md::parts(&f, &[said(50_000.0, "now", 1, Some("Somebody Else"))]),
        Err(Conflict::UnknownRecruit(_))
    ));
    let ok = md::parts(&f, &[said(100_000.0, "now", 1, Some(&name))]).unwrap();
    assert!(ok[0].waits.is_some());
    // Said aloud: his terms, the coach's figure and what he knows hold; a
    // figure his terms don't is a conflict to repair.
    assert_eq!(md::said_money(&f, "I'll put in $100,000 if he signs.", &ok), None);
    assert_eq!(md::said_money(&f, "250k was your number, I can do a hundred thousand.", &ok), None);
    assert_eq!(md::said_money(&f, "I'll give you half a million.", &ok), Some(500_000.0));
    // Before July 2021 the collective takes nothing.
    w.today = Date::ymd(2019, 9, 1);
    let f = md::frame(&w, him, Vec::new()).unwrap();
    assert!(!f.moves.contains(&Move::Give));
    assert!(matches!(md::parts(&f, &[said(50_000.0, "now", 1, None)]), Err(Conflict::NoCollective)));
}

#[test]
fn dollars_said_aloud_are_read() {
    assert_eq!(md::dollars_in("$250,000 now"), vec![250_000.0]);
    assert_eq!(md::dollars_in("250k"), vec![250_000.0]);
    assert_eq!(md::dollars_in("$1.5 million"), vec![1_500_000.0]);
    assert_eq!(md::dollars_in("half a million"), vec![500_000.0]);
    assert_eq!(md::dollars_in("a quarter million"), vec![250_000.0]);
    assert_eq!(md::dollars_in("two million dollars"), vec![2_000_000.0]);
    assert_eq!(md::dollars_in("Two hundred thousand to the collective."), vec![200_000.0]);
    assert_eq!(md::dollars_in("a hundred grand"), vec![100_000.0]);
    assert!(md::dollars_in("we went 9 and 3 in 2036? no, 10 and 2").iter().all(|&x| x >= 1_000.0));
    assert_eq!(md::round_money(343_210.0), 340_000.0);
    assert_eq!(md::round_money(1_234_000.0), 1_200_000.0);
}

#[test]
fn money_now_goes_into_the_collective_once_and_the_screens_see_it() {
    let (mut w, p, id, him) = world();
    let left = book::left(&w, id, p as u32);
    let before = w.programs[p].collective.budget;
    let d = decide(&mut w, him, "give", vec![said(200_000.0, "now", 1, None)]);
    assert!((w.programs[p].collective.budget - before - 200_000.0).abs() < 1.0);
    // Booked once: carrying it out again does nothing.
    md::carry_out(&mut w, d);
    assert!((w.programs[p].collective.budget - before - 200_000.0).abs() < 1.0);
    assert_eq!(w.capital.book.iter().filter(|g| g.donor == id).count(), 1);
    assert!((book::left(&w, id, p as u32) - (left - 200_000.0)).abs() < 1.0);
    // The screens read the same book: his NIL ask is spent this year.
    assert!(gifts::ask(&mut w, p, id, Side::Nil, false).is_err());
    // A yearly gift pays its first year now and the next on the money
    // year's day.
    let d2 = decide(&mut w, him, "give_yearly", vec![said(50_000.0, "yearly", 3, None)]);
    let g = w.capital.book.iter().find(|g| g.from == book::From::Talk(d2)).unwrap();
    assert_eq!((g.part.way, g.paid_years), (Way::Yearly, 1));
    let mid = w.programs[p].collective.budget;
    let july = w.dates.money_year;
    let july = if july > w.today { july } else { crate::calendar::YearDates::new(w.dates.season + 1).money_year };
    w.today = july;
    w.dates.money_year = july;
    book::day(&mut w, july);
    assert!((w.programs[p].collective.budget - mid - 50_000.0).abs() < 1.0);
}

#[test]
fn money_on_a_recruit_waits_for_him_to_sign() {
    let (mut w, p, id, him) = world();
    let (i, _, name) = recruit(&mut w, p);
    let before = w.programs[p].collective.budget;
    let d = decide(&mut w, him, "give", vec![said(300_000.0, "now", 1, Some(&name))]);
    let k = w.capital.book.iter().position(|g| g.from == book::From::Talk(d)).unwrap();
    assert_eq!(w.capital.book[k].state, State::Held);
    assert_eq!(w.programs[p].collective.budget, before, "money on a condition isn't money yet");
    // It still counts against what he has left: he can't give it twice.
    assert!(book::left(&w, id, p as u32) < 4.0e6 - 300_000.0 + 1.0);
    let today = w.today;
    book::day(&mut w, today);
    assert_eq!(w.capital.book[k].state, State::Held);
    sign(&mut w, i, p);
    book::day(&mut w, today);
    assert_eq!(w.capital.book[k].state, State::Given);
    assert!((w.programs[p].collective.budget - before - 300_000.0).abs() < 1.0);

    // Signed elsewhere: freed, and nobody broke a promise.
    let (mut w, p, id, him) = world();
    let (i, _, name) = recruit(&mut w, p);
    let other = (0..w.programs.len()).find(|&q| q != p).unwrap();
    let d = decide(&mut w, him, "give", vec![said(300_000.0, "now", 1, Some(&name))]);
    let left = book::left(&w, id, p as u32);
    sign(&mut w, i, other);
    let today = w.today;
    book::day(&mut w, today);
    let g = w.capital.book.iter().find(|g| g.from == book::From::Talk(d)).unwrap();
    assert_eq!(g.state, State::Freed);
    assert!((book::left(&w, id, p as u32) - left - 300_000.0).abs() < 1.0, "his money is his again");
}

#[test]
fn collective_money_on_a_recruit_breaks_the_rule_only_while_it_held() {
    let count = |w: &World| w.infractions.acts.iter().filter(|a| a.rule == RuleId::NilInducement).count();
    for (day, breaks) in [(Date::ymd(2022, 10, 1), true), (Date::ymd(2024, 10, 1), false)] {
        let (mut w, p, _, him) = world();
        w.today = day;
        let (i, _, name) = recruit(&mut w, p);
        let before = count(&w);
        decide(&mut w, him, "give", vec![said(100_000.0, "now", 1, Some(&name))]);
        sign(&mut w, i, p);
        book::day(&mut w, day);
        assert_eq!(count(&w) > before, breaks, "{day}");
    }
}

#[test]
fn a_no_is_kept_so_the_screens_dont_ask_again() {
    let (mut w, p, id, him) = world();
    decide(&mut w, him, "refuse", Vec::new());
    assert!(gifts::ask(&mut w, p, id, Side::Nil, false).is_err());
    assert!(w.capital.book.iter().all(|g| g.donor != id));
}

#[test]
fn your_word_about_a_recruit_is_judged_when_he_signs() {
    for kept in [true, false] {
        let (mut w, p, id, him) = world();
        let (i, _, name) = recruit(&mut w, p);
        let you = w.career.as_ref().unwrap().coach as u32;
        let f = md::frame(&w, him, vec![format!("You have my word, {name} signs with us.")]).unwrap();
        let rec = Record {
            line: "I'll hold you to that.".into(),
            note: "He gave me his word.".into(),
            coach_word: Some(CoachWord {
                quote: format!("You have my word, {name} signs with us."),
                terms: String::new(),
                condition: "recruit_signs".into(),
                recruit: Some(name.clone()),
            }),
            ..Record::default()
        };
        let c = check(&f, &rec);
        assert!(c.conflicts.is_empty(), "{:?}", c.conflicts);
        let m = &mut w.folk.live.persona.minds;
        let t = m.ticket();
        let k = m.book(&f, Source::Talk { scene: 1, line: 0 }, t, &c).turn();
        let wk = m.turns[k].word.expect("his word booked") as usize;
        assert!(m.words[wk].recruit.is_some());
        let other = (0..w.programs.len()).find(|&q| q != p).unwrap();
        sign(&mut w, i, if kept { p } else { other });
        md::day(&mut w);
        assert_eq!(w.folk.live.persona.minds.words[wk].judged, Some(kept));
        let b = w.capital.donor(id).unwrap().bond(you).unwrap();
        assert_eq!((b.kept, b.broken), (kept as u8, !kept as u8));
        // Judged once.
        md::day(&mut w);
        let b = w.capital.donor(id).unwrap().bond(you).unwrap();
        assert_eq!(b.kept + b.broken, 1);
    }
    let _ = folk::person;
}
