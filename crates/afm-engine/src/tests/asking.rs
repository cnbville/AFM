//! Finding out what other schools offered (delegation step 6,
//! `docs/design/delegation.md`): a few hours, a range and how sure he is,
//! nobody at another school before the portal, a made-up offer a poor
//! bargainer believes, and a school that hears about it
//! (`front_office/asking.rs`).

use super::legacy::seat;
use crate::same::Same;
use crate::world::coach::Skill;
use crate::world::folk::persona::{Them, deals, terms::Offer};
use crate::world::front_office::asking::{self, Found};
use crate::world::front_office::college as fc;
use crate::world::front_office::errands::{self as er, Answer, Errand, Goal, Kind, State};
use crate::world::{Stage, World, clock, dealing, ncaa, recruiting};

/// Seniors with offers from your school and eight others that pay.
fn class(n: usize) -> (World, usize, Vec<u32>) {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(17);
    fc::ready(&mut w);
    let div = w.programs[mine].division;
    let others: Vec<usize> =
        (0..w.programs.len()).filter(|&k| k != mine && w.programs[k].division == div).take(8).collect();
    for &k in others.iter().chain([&mine]) {
        w.programs[k].collective.budget = 30.0e6;
        w.programs[k].collective.school = 20.0e6;
    }
    let next = recruiting::next_class(&w);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    let ids: Vec<u32> = kids.iter().map(|&i| w.people[i].player.id).collect();
    for &i in &kids {
        w.people[i].class_of = next;
        w.people[i].cal.offers = others.clone();
    }
    (w, mine, ids)
}

fn at(w: &World, id: u32) -> usize {
    w.people.iter().position(|p| p.player.id == id).unwrap()
}

/// One of the other coaches as good (or poor) as this with people and money.
fn set(w: &mut World, c: usize, n: f64) {
    let Skill::His(r) = &mut w.coaches[c].skill else { panic!("one of the other coaches") };
    (r.recruiting, r.relationships) = (n, n);
}

fn last(w: &World) -> Errand {
    w.front_office.errands.list.last().unwrap().clone()
}

#[test]
fn a_few_hours_later_he_texts_you_a_range_and_it_stays_on_the_file() {
    let (mut w, _, ids) = class(12);
    // In the morning.
    (w.today, w.played) = (crate::calendar::Date::ymd(w.year, 9, 8), 8 * 60);
    let id = ids[0];
    let s = asking::sheet(&w, id).unwrap();
    assert!(s.schools.len() == asking::SCHOOLS && s.more == 2, "{s:?}");
    assert!(s.back.0 == w.today && s.back.1 >= w.played + asking::FEW_HOURS, "the same day: {s:?}");
    asking::send(&mut w, id, s.coaches[0].coach).unwrap();
    assert!(asking::sheet(&w, id).unwrap_err().contains("already"));
    // A talk about the same man doesn't wait for it.
    assert_eq!(er::blocked(&w, id), None);
    let e = last(&w);
    er::step_at(&mut w, e.back.0, e.back.1);
    let e = last(&w);
    assert_eq!((e.state, e.text.as_ref().unwrap().kind), (State::Waiting, Kind::Heard));
    let f = asking::found(&w, id).unwrap().clone();
    assert_eq!(f.heard.len() + f.silent.len(), asking::SCHOOLS);
    assert!(f.heard.windows(2).all(|x| x[0].hi >= x[1].hi), "the highest first: {f:?}");
    // A save keeps both.
    let w2 = crate::save::from_bytes(&rmp_serde::to_vec_named(&w).unwrap()).unwrap();
    assert_eq!(format!("{:?}", asking::found(&w2, id)), format!("{:?}", Some(&f)));
    er::answer(&mut w, e.id, Answer::Read).unwrap();
    assert_eq!(last(&w).state, State::Done);
    assert_eq!(last(&w).outcome, e.text.unwrap().body);
    // Asked again the same week, the same coach hears the same.
    let c = e.order.coach;
    asking::send(&mut w, id, c).unwrap();
    let e = last(&w);
    er::step_at(&mut w, e.back.0, e.back.1);
    assert_eq!(asking::found(&w, id).unwrap().heard, f.heard);
    // Nobody opened it: it is on the file all the same.
    asking::read_all(&mut w);
    assert!(last(&w).state == State::Done && er::waiting(&w).is_empty());
}

/// Everything one coach finds out about everybody.
fn all(w: &mut World, mine: usize, ids: &[u32], n: f64) -> Vec<(u32, Found)> {
    let c = asking::sheet(w, ids[0]).unwrap().coaches[0].coach;
    set(w, c, n);
    let order = er::Order { coach: c, goal: Goal::Offers, how: er::How::Around, ..er::Order::default() };
    ids.iter()
        .map(|&id| {
            let e = Errand { player: id, program: mine, order: order.clone(), ..Errand::default() };
            (id, asking::find_out(w, &e, at(w, id), mine))
        })
        .collect()
}

#[test]
fn a_poor_bargainer_is_fooled_more_and_leaks_more() {
    let (mut w, mine, ids) = class(200);
    let good = all(&mut w, mine, &ids, 19.0);
    let poor = all(&mut w, mine, &ids, 3.0);
    let doubts = |v: &[(u32, Found)]| v.iter().filter(|f| f.1.doubted.is_some()).count();
    let leaks = |v: &[(u32, Found)]| v.iter().map(|f| f.1.knows.len()).sum::<usize>();
    // How far off the middle of what he says is, over the real number.
    let off = |w: &World, v: &[(u32, Found)]| {
        let (mut sum, mut n) = (0.0, 0);
        for (id, f) in v {
            let i = at(w, *id);
            for h in f.heard.iter().filter(|h| h.hi > 0.0) {
                let real = recruiting::offer_money(w, h.school, i);
                if real >= 1_000.0 {
                    sum += (0.5 * (h.lo + h.hi) / real - 1.0).abs();
                    n += 1;
                }
            }
        }
        assert!(n > 50, "{n} schools with money");
        sum / n as f64
    };
    let (a, b) = (off(&w, &good), off(&w, &poor));
    eprintln!("off {a:.3} {b:.3}, caught {} {}, leaks {} {}", doubts(&good), doubts(&poor), leaks(&good), leaks(&poor));
    assert!(a < b, "a good one is nearer: {a} {b}");
    assert!(doubts(&good) > doubts(&poor), "and catches more made-up offers");
    assert!(leaks(&good) < leaks(&poor), "and keeps it quieter");
}

#[test]
fn a_school_that_hears_about_it_pays_more_and_forgets_in_july() {
    let (mut w, _, ids) = class(1);
    let id = ids[0];
    let k = w.people[at(&w, id)].cal.offers[0];
    assert_eq!(asking::pushed(&w, id, k, 100.0, 300.0), 100.0);
    w.front_office.errands.tipped.push((id, k));
    assert!((asking::pushed(&w, id, k, 100.0, 300.0) - 200.0).abs() < 1e-9);
    assert_eq!(asking::pushed(&w, id, k, 300.0, 300.0), 300.0, "never past its best number");
    assert_eq!(asking::pushed(&w, id + 1, k, 100.0, 300.0), 100.0);
    let i = at(&w, id);
    w.people[i].stage = Stage::College;
    w.front_office.errands.tipped.push((ids[0] + 7_000_000, k));
    let july = crate::calendar::Date::ymd(w.year + 1, 7, 2);
    er::day(&mut w, july);
    assert!(w.front_office.errands.tipped.is_empty());
}

#[test]
fn a_man_at_another_school_is_off_limits_until_the_portal() {
    let (mut w, mine, ids) = class(2);
    let other = w.people[at(&w, ids[0])].cal.offers[0];
    let i = at(&w, ids[0]);
    w.people[i].stage = Stage::College;
    w.people[i].college = Some(other);
    assert!(asking::sheet(&w, ids[0]).unwrap_err().contains("tampering"));
    w.people[i].college = Some(mine);
    assert!(asking::sheet(&w, ids[0]).unwrap_err().contains("portal"));
    // Nobody else after him, and the years before schools paid.
    let i = at(&w, ids[1]);
    w.people[i].cal.offers = vec![mine];
    assert!(asking::sheet(&w, ids[1]).unwrap_err().contains("No other school"));
    w.today = crate::calendar::Date::ymd(2015, 9, 1);
    assert!(asking::sheet(&w, ids[1]).unwrap_err().contains("the same scholarship"));
}

#[test]
fn other_programs_believe_made_up_offers_too() {
    let (w, _, ids) = class(300);
    let men: Vec<&crate::world::Person> = ids.iter().map(|&id| &w.people[at(&w, id)]).collect();
    let said: Vec<f64> = men.iter().filter_map(|p| dealing::claims(p)).collect();
    assert!(!said.is_empty() && said.len() < men.len() / 3, "{} of {}", said.len(), men.len());
    assert!(said.iter().all(|&x| x > 1.2 && x < 1.8));
    let fooled = |sent: f64| (0..2_000u64).filter(|&id| dealing::fooled(3, id, sent)).count();
    assert!(fooled(18.0) < fooled(10.0) && fooled(10.0) < fooled(4.0));
    assert!(dealing::doubts(18.0).same_cmp(&0.8).is_gt());
}

#[test]
fn continue_stops_on_what_he_heard() {
    let (mut w, _, ids) = class(4);
    let s = asking::sheet(&w, ids[0]).unwrap();
    asking::send(&mut w, ids[0], s.coaches[0].coach).unwrap();
    let mut n = 0;
    while last(&w).state == State::Out && n < 12 {
        clock::continue_until_needed(&mut w);
        n += 1;
    }
    assert_eq!(last(&w).state, State::Waiting);
    assert!(w.today.days_to(s.back.0).abs() <= 1);
}

#[test]
fn a_man_other_schools_pay_well_names_a_number_past_the_old_top() {
    let (mut w, mine, ids) = class(200);
    for p in &mut w.programs {
        if p.collective.budget >= 30.0e6 {
            (p.collective.budget, p.collective.school) = (400.0e6, 300.0e6);
        }
    }
    let (mut paid, mut named) = (0, 0);
    for &id in &ids {
        let i = at(&w, id);
        let top = ncaa::position_nil_max(w.people[i].player.position);
        let best = asking::truth(&w, i, mine).into_iter().map(|x| x.1).fold(0.0, f64::max);
        let most = asking::most_named(&w, i, mine);
        assert!(most >= top && most >= 2.0 * best, "{most} for {best}");
        if best > top {
            paid += 1;
            let p = deals::commit_path(&w, Them::Player(id), &Offer::default()).unwrap();
            named += usize::from(p.money.is_some_and(|m| m > top));
        }
    }
    eprintln!("{paid} paid past the old top, {named} name a number past it");
    assert!(paid > 0 && named > 0, "{paid} paid past the old top, {named} named");
}
