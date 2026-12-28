//! Your June camp by your name (national recruiting NR9,
//! `world/scouting/camp.rs`): any kid may sign up, a bigger name draws more
//! of them from further, a far trip takes money, every camper is measured
//! and timed, and the walk-ups your coaches stop for are your leads, in one
//! letter.

use crate::same::Same;
use std::collections::BTreeSet;

use crate::world::coach::Group;
use crate::world::ground::leads::{self, How};
use crate::world::scouting::{Kind, camp, dept, place};
use crate::world::times::{At, Event};
use crate::world::{Stage, World, geo};

/// The tiny college seat with three high school classes of its own, spread
/// over the country's schools.
fn seat() -> (World, usize) {
    let mut w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    // The seat's world is made for a career, so its people are college men
    // and pros: the classes that camp are added here.
    for age in [17, 16, 15] {
        w.add_class_aged(age);
    }
    (w, prog)
}

fn miles(w: &World, prog: usize, i: usize) -> f64 {
    let p = &w.programs[prog];
    let h = &w.high_schools[w.people[i].hs];
    geo::miles_between(geo::place(h.state, &h.town), geo::campus(p.state, &p.city))
}

/// A name as big or as small as it gets, the coach's and the program's.
fn name(w: &mut World, prog: usize, prestige: f64) {
    w.programs[prog].prestige = prestige;
}

/// A tiny world's crowd is tiny: more kids, every one of them wants camps,
/// and no other school has a name.
fn crowd(w: &mut World, prog: usize) {
    for age in [17, 17, 17, 16, 16, 16] {
        w.add_class_aged(age);
    }
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool) {
        p.visibility = 1.0;
        p.bg.money = 1.0;
    }
    for (_, p) in w.programs.iter_mut().enumerate().filter(|x| x.0 != prog) {
        p.prestige = 0.0;
        p.head_coach = None;
    }
}

#[test]
fn a_bigger_name_draws_more_kids_from_further_and_far_trips_take_money() {
    let (mut w, prog) = seat();
    let season = w.dates.season;
    let read = |w: &World| {
        let v = camp::odds(w, prog, season);
        let all: f64 = v.iter().map(|x| x.1).sum();
        let far: f64 = v.iter().filter(|x| miles(w, prog, x.0) > 600.0).map(|x| x.1).sum();
        (all, far)
    };
    name(&mut w, prog, 0.1);
    let small = read(&w);
    name(&mut w, prog, 1.0);
    let big = read(&w);
    assert!(big.0 > 1.5 * small.0, "{big:?} {small:?}");
    assert!(big.1 / big.0 > small.1 / small.0, "{big:?} {small:?}");
    // The same kid with nothing doesn't fly in; with everything he may.
    let board = dept::watch(&w, prog);
    let (i, _) = camp::odds(&w, prog, season)
        .into_iter()
        .filter(|x| miles(&w, prog, x.0) > 700.0 && !board.contains(&x.0))
        .max_by(|a, b| a.1.same_cmp(&b.1))
        .expect("a kid from far away");
    let chance = |w: &World| camp::odds(w, prog, season).iter().find(|x| x.0 == i).map_or(0.0, |x| x.1);
    w.people[i].bg.money = 1.0;
    let rich = chance(&w);
    w.people[i].bg.money = 0.0;
    assert!(chance(&w) < 1e-6 && rich > 0.0, "{rich}");
    // On your board (your lead) he is much likelier to come than the kid
    // you never heard of.
    w.people[i].bg.money = 1.0;
    let id = w.people[i].player.id;
    let d = w.today;
    leads::seen(&mut w, None, id, d, "You saw him.".into());
    assert!(chance(&w) > 2.0 * rich, "{} {rich}", chance(&w));
    // Committed elsewhere, he mostly stays away.
    let other = (0..w.programs.len()).find(|&j| j != prog).unwrap();
    w.people[i].cal.commit = Some((other, d, false));
    assert!(chance(&w) < rich);
}

#[test]
fn an_unrated_kid_goes_where_he_can_be_found_and_shops_from_his_own_town() {
    let (mut w, prog) = seat();
    let season = w.dates.season;
    let board = dept::watch(&w, prog);
    let i = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].class_of == season + 1)
        .filter(|i| !board.contains(i) && !w.people[*i].player.position.is_specialist())
        .filter(|&i| miles(&w, prog, i) < 240.0)
        .max_by(|&a, &b| miles(&w, prog, a).same_cmp(&miles(&w, prog, b)))
        .expect("a kid a day's drive away");
    w.people[i].cal.offers.clear();
    w.people[i].cal.early_offers.clear();
    w.people[i].cal.commit = None;
    let chance = |w: &World| camp::odds(w, prog, season).iter().find(|x| x.0 == i).map_or(0.0, |x| x.1);
    // What a big name is worth over a small one, to the kid nobody rated
    // and to one the services gave two stars (three put him on your board).
    w.people[i].visibility = 0.0;
    let mut gain = |stars: u8| {
        w.people[i].stars = stars;
        name(&mut w, prog, 0.1);
        let small = chance(&w);
        name(&mut w, prog, 1.0);
        chance(&w) / small
    };
    let (unknown, rated) = (gain(0), gain(2));
    assert!(unknown > 1.0 && rated > 1.1 * unknown, "{unknown} {rated}");
    // The same kid beside another school's campus has a camp down the road.
    w.people[i].stars = 0;
    let h = w.people[i].hs;
    let us = &w.programs[prog];
    let here = geo::campus(us.state, &us.city);
    let (state, city) = w
        .programs
        .iter()
        .enumerate()
        .filter(|(j, p)| *j != prog && crate::world::times::camp_host_ok(p) && p.plays(w.year))
        .map(|(_, p)| (p.state, p.city.clone(), geo::miles_between(geo::campus(p.state, &p.city), here)))
        .filter(|x| x.2 > 150.0 && geo::place(x.0, &x.1) == geo::campus(x.0, &x.1))
        .min_by(|a, b| a.2.same_cmp(&b.2))
        .map(|x| (x.0, x.1))
        .expect("another school's town");
    (w.high_schools[h].state, w.high_schools[h].town) = (state, city);
    let beside = chance(&w);
    // The town as far from you that is furthest from any other camp.
    let far = geo::miles_between(geo::place(state, &w.high_schools[h].town), here);
    let nearest = |t: &str| {
        (w.programs.iter().enumerate())
            .filter(|(j, p)| *j != prog && crate::world::times::camp_host_ok(p) && p.plays(w.year))
            .map(|(_, p)| geo::miles_between(geo::campus(p.state, &p.city), geo::place(state, t)))
            .fold(f64::INFINITY, f64::min)
    };
    let quiet = crate::world::high_school::state_towns(geo::STATE_CENTERS[state].0)
        .iter()
        .filter(|t| (geo::miles_between(geo::place(state, &t.town), here) - far).abs() < 25.0)
        .max_by(|a, b| nearest(&a.town).same_cmp(&nearest(&b.town)))
        .expect("a quiet town");
    w.high_schools[h].town = quiet.town.clone();
    assert!(chance(&w) > beside, "{} {beside}", chance(&w));
}

#[test]
fn a_june_with_more_sign_ups_than_two_saturdays_hold_opens_more_dates() {
    let (mut w, prog) = seat();
    let season = w.dates.season;
    let two = camp::days(season);
    assert_eq!(camp::dates_for(300.0, season), two, "a small school's two Saturdays");
    let five = camp::dates_for(4.5 * camp::SEATS, season);
    assert_eq!(five.len(), 5);
    assert_eq!(camp::dates_for(1e6, season).len(), camp::MOST_DAYS);
    for v in [&five, &camp::dates_for(1e6, season)] {
        assert!(two.iter().all(|d| v.contains(d)) && v.windows(2).all(|x| x[0] < x[1]), "{v:?}");
        assert!(v.iter().all(|d| d.month() == 6), "{v:?}");
    }
    // Your staff opens the dates once and every kid comes to one of them;
    // the kid you invited comes on a Saturday, when you are there.
    crowd(&mut w, prog);
    camp::plan(&mut w, prog, season);
    assert_eq!(camp::dates(&w, prog, season), two, "a tiny world's crowd");
    w.scouting.dept.camps = Some((prog as u32, five.clone()));
    assert_eq!(camp::staff_days(&w, prog, season).len(), 3);
    let mut seen = BTreeSet::new();
    for &d in &five {
        w.today = d;
        for i in camp::campers(&w, prog, d) {
            assert!(seen.insert(i), "he came twice");
        }
    }
    assert!(seen.len() > 20, "{}", seen.len());
    let left = (0..w.people.len())
        .find(|i| w.people[*i].stage == Stage::HighSchool && w.people[*i].class_of == season + 1 && !seen.contains(i))
        .unwrap();
    w.scouting.dept.asks.push((w.people[left].player.id, Kind::Camp, five[0]));
    assert!(!camp::campers(&w, prog, camp::staff_days(&w, prog, season)[0]).contains(&left));
    assert!(camp::campers(&w, prog, two[0]).contains(&left));
}

#[test]
fn your_camp_measures_everyone_and_flags_a_few() {
    let (mut w, prog) = seat();
    name(&mut w, prog, 1.0);
    let season = w.dates.season;
    crowd(&mut w, prog);
    let [one, two] = camp::days(season);
    w.today = one;
    let a = camp::campers(&w, prog, one);
    assert_eq!(a, camp::campers(&w, prog, one), "keyed: the same crowd twice");
    assert!(a.len() > 10, "{} campers", a.len());
    let board = dept::watch(&w, prog);
    assert!(a.iter().any(|i| !board.contains(i)), "kids who signed up on their own");
    let states: BTreeSet<usize> = a.iter().map(|&i| w.high_schools[w.people[i].hs].state).collect();
    let ids: Vec<u32> = a.iter().map(|&i| w.people[i].player.id).collect();
    assert_eq!(camp::from_states(&w, prog, ids.iter().copied()).0, states.len());
    assert!(states.len() > 3, "{} states", states.len());
    dept::day(&mut w, one);
    for &i in &a {
        let p = &w.people[i];
        let look = w.scouting.dept.looks[&p.player.id].iter().any(|l| l.kind == Kind::Camp && l.date == one);
        assert!(look, "{} has a camp look", p.name);
        let timed = w.times.of(p.player.id).iter().any(|t| t.event == Event::Forty && t.at == At::Camp(prog as u16));
        assert!(timed || p.player.position.is_specialist(), "{} was timed", p.name);
    }
    // Your coaches' few are leads with a measured size; the rest are not.
    let found: Vec<&leads::Lead> = w.ground.leads.iter().filter(|l| l.how == How::Camp && l.since == one).collect();
    let walked = a.iter().filter(|i| !board.contains(i)).count();
    assert!(found.len() <= camp::FLAGS && found.len() < walked, "{} of {walked}", found.len());
    assert!(found.iter().all(|l| l.height.is_some() && l.claim.is_some() && ids.contains(&l.kid)));
    let kids: Vec<u32> = found.iter().map(|l| l.kid).collect();
    // One letter: how many came, from how many states, and the kids.
    let mails: Vec<_> = w
        .career
        .as_ref()
        .unwrap()
        .desk
        .mails
        .iter()
        .filter(|m| m.date == one && m.subject.starts_with("Camp:"))
        .collect();
    assert_eq!(mails.len(), 1);
    println!("{}\n{}", mails[0].subject, mails[0].body.join("\n"));
    assert!(
        mails[0].body[0].contains(&format!("{} kids", crate::numbers::num(a.len() as i64))),
        "{}",
        mails[0].body[0]
    );
    assert!(mails[0].body[0].contains(&format!("from {} states", states.len())), "{}", mails[0].body[0]);
    let mut said = mails[0].ids.clone();
    let mut kids_sorted = kids.clone();
    said.sort_unstable();
    kids_sorted.sort_unstable();
    assert_eq!(said, kids_sorted);
    // Nobody comes twice.
    w.today = two;
    let b = camp::campers(&w, prog, two);
    assert!(!b.is_empty() && b.iter().all(|i| !a.contains(i)));
}

#[test]
fn a_kid_you_invite_comes_and_you_see_part_of_a_big_camp() {
    let (mut w, prog) = seat();
    let season = w.dates.season;
    let one = camp::days(season)[0];
    w.today = one;
    let far = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].class_of == season + 1)
        .max_by(|&a, &b| miles(&w, prog, a).same_cmp(&miles(&w, prog, b)))
        .unwrap();
    let id = w.people[far].player.id;
    w.scouting.dept.asks.push((id, Kind::Camp, one));
    assert!(camp::campers(&w, prog, one).contains(&far), "he was invited");
    // In your hour you see so many kids: all of a small camp, a keyed part
    // of a big one, the kids you work first where your staff puts them.
    let ids: Vec<u32> =
        w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.player.id).take(400).collect();
    assert_eq!(camp::in_sight(&w, &ids[..50], 60, 1, true), ids[..50]);
    leads::seen(&mut w, None, ids[399], one, "You saw him.".into());
    let v = camp::in_sight(&w, &ids, 60, 1, true);
    assert_eq!(v.len(), 60);
    assert!(v.contains(&ids[399]));
    assert_eq!(v, camp::in_sight(&w, &ids, 60, 1, true));
    let g = Group::of(w.people[place(&w, ids[399]).unwrap()].player.position);
    let group = camp::your_group(&w, &ids, g);
    assert!(group.len() <= camp::GROUP_SEEN && group.contains(&ids[399]));
}
