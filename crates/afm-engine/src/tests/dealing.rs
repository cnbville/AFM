//! Negotiation, yours times his (delegation step 4): the formula on the
//! spec's own example, a coach's ordinary rating, and another program's
//! money when its pair bargains (`world/dealing.rs`).

use super::legacy::seat;
use crate::world::coach::Skill;
use crate::world::dealing::{self, number, share};
use crate::world::recruiting as rec;
use crate::world::{Stage, World};

/// The spec's example: he asks $230K and his lowest number is $185K.
#[test]
fn the_plan_and_the_room_multiply() {
    let pays = |head: f64, sent: f64| (number(230.0, 185.0, share(head, sent, 10.0))).round();
    assert_eq!(pays(17.0, 18.0), 193.0);
    assert_eq!(pays(17.0, 13.0), 203.0);
    assert_eq!(pays(8.0, 13.0), 210.0);
    assert_eq!(pays(17.0, 6.0), 218.0);
    assert_eq!(pays(8.0, 6.0), 221.0);
    // A good agent wins part of it back, a poor one gives some away, and
    // nobody is talked under his lowest number.
    let at = |agent: f64| number(230.0, 185.0, share(17.0, 18.0, agent));
    assert!(at(18.0) > at(10.0) + 5.0 && at(3.0) < at(10.0) - 2.0);
    for agent in 1..=20 {
        for n in 1..=20 {
            let x = number(230.0, 185.0, share(20.0, n as f64, agent as f64));
            assert!((185.0..=230.0).contains(&x), "{x}");
        }
    }
    // A lowest number over what he asks leaves nothing to win.
    assert_eq!(number(185.0, 230.0, 0.8), 185.0);
}

/// The built world's other coaches have a rating of their own, and only
/// yours is one of the ten.
#[test]
fn every_coach_bargains_and_only_yours_is_one_of_the_ten() {
    let mut w = seat("scholarship");
    let me = w.career.as_ref().unwrap().coach;
    w.coaches[me].ten_mut().unwrap().negotiation = 17.0;
    assert_eq!(w.coaches[me].negotiation(), 17.0);
    let others: Vec<f64> =
        w.coaches.iter().filter(|c| matches!(c.skill, Skill::His(_))).map(|c| c.negotiation()).collect();
    assert!(others.len() > 500, "{}", others.len());
    let n = others.len() as f64;
    let mean = others.iter().sum::<f64>() / n;
    let sd = (others.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n).sqrt();
    assert!((7.0..14.0).contains(&mean) && (2.0..5.0).contains(&sd), "{mean} {sd}");
    assert!(others.iter().all(|x| (1.0..=20.0).contains(x)));
}

fn set(w: &mut World, c: usize, n: f64) {
    // His own part is fixed by who he is, so his recruiting and how he gets
    // on with people carry him as far as they can.
    let Skill::His(r) = &mut w.coaches[c].skill else { panic!("one of the other coaches") };
    (r.recruiting, r.relationships) = (n, n);
}

/// A better pair pays a recruit less, and what it pays is worth as much to
/// him; the best number a school has is the same whoever bargains.
#[test]
fn another_programs_pair_sets_what_it_pays_and_not_what_he_makes_of_it() {
    let mut w = seat("scholarship");
    w.today = crate::calendar::Date::ymd(2025, 8, 1);
    for age in [15, 16, 17] {
        w.add_class_aged(age);
    }
    let mine = crate::world::front_office::program(&w).expect("a college seat");
    let class = rec::next_class(&w);
    let class: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].class_of == class)
        .take(400)
        .collect();
    // Two rich programs, and a four-star worth more to both than the place
    // in their July pay any signee gets (`recruit_bid`'s floor).
    let rich: Vec<usize> = (0..w.programs.len())
        .filter(|&x| x != mine && w.programs[x].division == w.programs[mine].division)
        .filter(|&x| w.programs[x].head_coach.is_some())
        .take(2)
        .collect();
    for &x in &rich {
        w.programs[x].collective.budget = 20.0e6;
        w.programs[x].collective.school = 12.0e6;
    }
    w.nil_book = crate::world::nil_bid::NilBook::from_pots(&w);
    for &i in &class {
        w.people[i].stars = 4;
        w.people[i].cal.commit = None;
        w.people[i].cal.offers.clone_from(&rich);
    }
    let j = rich[0];
    let i = class
        .into_iter()
        .find(|&i| {
            let c = dealing::sent(&w, j, &w.people[i]);
            let (top, floor) = rec::recruit_bid(&w, j, i);
            c.is_some() && c != w.programs[j].head_coach && top > 1.5 * floor && floor > 0.0
        })
        .expect("a recruit it bids for");
    let (head, sent) = (w.programs[j].head_coach.unwrap(), dealing::sent(&w, j, &w.people[i]).unwrap());
    let read = |w: &World| {
        let pays = rec::usual_nil_offer(w, j, i);
        (pays, pays * dealing::said(w, j, i), dealing::factor(w, j, i), rec::recruit_top(w, j, i))
    };
    set(&mut w, head, 3.0);
    set(&mut w, sent, 3.0);
    let poor = read(&w);
    set(&mut w, head, 19.0);
    set(&mut w, sent, 19.0);
    let good = read(&w);
    assert!(good.2 < poor.2 - 0.02, "{good:?} {poor:?}");
    assert!(good.0 < poor.0, "the better pair pays less: {good:?} {poor:?}");
    assert!(good.0 <= good.3 + 1e-6 && poor.0 <= poor.3 + 1e-6, "never past its top bid");
    assert!(good.1 >= poor.1 - 1e-6, "and means as much to him: {good:?} {poor:?}");
    assert_eq!(good.3, poor.3, "the budget is the budget");
    // Your own offers go by your built Negotiation alone.
    assert_eq!(dealing::said(&w, mine, i), crate::world::ten::said(&w, mine));
}
