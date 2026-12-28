//! The developer's loop, lane DL1: people name the projection
//! (`world/ground/projection.rs`, `leads.rs`, `folk/tips.rs`,
//! `pro/scouts.rs`).

use super::ground_leads::world;
use crate::calendar::Date;
use crate::same::Same;
use crate::world::Stage;
use crate::world::World;
use crate::world::background::Bloodline;
use crate::world::folk::network::Contact;
use crate::world::folk::tips;
use crate::world::ground::leads::{self, How, Lead};
use crate::world::ground::projection::{self, Why};
use crate::world::ground::standing::Level;
use crate::world::ground::{Holder, Memory, Who, people};

fn idx(w: &World, id: u32) -> usize {
    crate::world::scouting::place(w, id).unwrap()
}

/// Your program's memory with a person at a level's points, met long ago.
fn stand(w: &mut World, prog: usize, who: Who, points: f32) {
    let d = w.today;
    let m =
        w.ground.entry(who, Holder::Program(prog as u32), || Memory::new(who, Holder::Program(prog as u32), 0.0, d));
    m.points = points;
    m.contacts = 6;
    m.met = d.add(-6 * 365);
    m.known_since = Some(d.add(-4 * 365));
}

/// Each class's film full of better kids and its ceilings full of worse
/// ones: a kid on his coach's list is there only on what he'll be.
fn raw_classes(w: &mut World, kids: &[u32]) {
    let season = w.dates.season;
    let h = w.people[idx(w, kids[0])].hs;
    let by: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![1.0e9; 1000])).collect();
    let ceil: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![-1.0e9; 1000])).collect();
    let list: Vec<usize> = kids.iter().map(|&id| idx(w, id)).collect();
    let mut map = std::collections::HashMap::new();
    map.insert(h, list);
    w.ground.classes = leads::Classes { day: Some(w.today), by, ceil, kids: map };
}

/// A kicker's ceiling is his film (a leg is found, not projected): the
/// kids here play other spots.
fn no_kickers(w: &mut World, kids: &[u32]) {
    for &id in kids {
        let i = idx(w, id);
        if w.people[i].player.position.kicks() {
            w.people[i].player.position = crate::positions::Position::WR;
        }
    }
}

#[test]
fn the_better_read_makes_the_claim() {
    // FBS: the bar is the top 1.5% of a class, the floor the top 2.25%, a
    // sure thing the top 0.525%.
    assert_eq!(tips::claim_at(0.5, false, 5), None);
    assert_eq!(tips::claim_at(0.98, false, 5), Some(0));
    assert_eq!(tips::claim_at(0.99, false, 5), Some(1));
    assert_eq!(tips::claim_at(0.996, false, 5), Some(2));
    assert_eq!(tips::two_way(0.5, 0.5, false, 5), None);
    assert_eq!(tips::two_way(0.5, 0.996, false, 5), Some((2, true)), "raw: only what he'll be");
    assert_eq!(tips::two_way(0.98, 0.99, false, 5), Some((1, true)), "more to come");
    assert_eq!(tips::two_way(0.99, 0.99, false, 5), Some((1, false)), "the same claim stays the film's");
    assert_eq!(tips::two_way(0.996, 0.5, false, 5), Some((2, false)));
    // Division III's bar is lower: the same kid can play there today.
    assert_eq!(tips::two_way(0.93, 0.5, false, 1), Some((1, false)));
}

#[test]
fn inches_as_people_say_them() {
    assert_eq!(projection::inches_words(1.0), "an inch");
    assert_eq!(projection::inches_words(1.5), "an inch and a half");
    assert_eq!(projection::inches_words(2.1), "two inches");
    assert_eq!(projection::inches_words(2.4), "two and a half inches");
    assert_eq!(projection::inches_words(0.3), "half an inch");
}

#[test]
fn his_coach_names_his_raw_kid_on_what_hell_be_and_says_why() {
    let (mut w, prog, h, kids) = world();
    no_kickers(&mut w, &kids);
    let who = people::head_coach_of(&w, h).unwrap();
    stand(&mut w, prog, who, 30.0);
    raw_classes(&mut w, &kids);
    // A true reason for each: his father played in the league.
    for &id in &kids {
        let i = idx(&w, id);
        w.people[i].family.bloodline = Bloodline::NflPlayer;
    }
    let d = w.today;
    leads::coach_list(&mut w, prog, None, h, d);
    let named: Vec<&Lead> = kids.iter().filter_map(|&id| leads::lead(&w, id)).collect();
    assert!(!named.is_empty(), "a raw kid with the best ceiling in his class makes the list");
    for l in &named {
        println!("{}", l.said);
        assert_eq!(l.how, How::List);
        assert!(l.projected, "his film alone wouldn't: it's a projection");
        assert_eq!(l.claim, Some(2), "the top of the class's ceilings is a sure thing");
        // His words say why, from what is true of him.
        let i = idx(&w, l.kid);
        let eye = people::makeup(&w, who).eye as f64;
        let why = projection::why(&w, i, eye, projection::teller_key(Some(who), 0));
        assert!(why.contains(&Why::Blood { nfl: true }) || why.len() == projection::REASONS, "{why:?}");
        assert!(l.said.len() > 60, "{}", l.said);
    }
    // A kid with his film below the floor and no ceiling above it isn't named.
    let (mut w, prog, h, kids) = world();
    let who = people::head_coach_of(&w, h).unwrap();
    stand(&mut w, prog, who, 30.0);
    raw_classes(&mut w, &kids);
    let season = w.dates.season;
    for x in &mut w.ground.classes.ceil {
        *x = (x.0, vec![1.0e9; 1000]);
    }
    assert!(w.ground.classes.ceil.iter().all(|x| x.0 > season));
    leads::coach_list(&mut w, prog, None, h, d);
    assert!(kids.iter().all(|&id| leads::lead(&w, id).is_none()), "below the floor both ways: no call");
}

#[test]
fn the_kids_worth_noticing_in_person_read_both_ways() {
    let (mut w, prog, _, kids) = world();
    raw_classes(&mut w, &kids);
    let i = idx(&w, kids[0]);
    assert_eq!(leads::worth(&mut w, prog, i), Some(1.0), "his ceiling tops his class");
    for x in &mut w.ground.classes.ceil {
        x.1 = vec![1.0e9; 1000];
    }
    assert_eq!(leads::worth(&mut w, prog, i), None, "neither read clears the floor");
}

/// A lead from his coach, claimed long ago.
fn old_lead(w: &mut World, kid: u32, who: Who, claim: u8, projected: bool, since: Date) {
    leads::add(
        w,
        Lead {
            kid,
            since,
            how: How::List,
            from: Some(who),
            tipper: None,
            man: None,
            level: Level::Known as u8,
            said: String::new(),
            height: None,
            forty: None,
            clock: None,
            claim: Some(claim),
            projected,
            news: Vec::new(),
            word: None,
            dropped: false,
            closed: None,
            again: None,
        },
    );
}

#[test]
fn a_tellers_word_settles_on_the_kids_road_and_a_projection_reaches_your_desk() {
    let (mut w, prog, h, kids) = world();
    let who = people::head_coach_of(&w, h).unwrap();
    let today = w.today;
    let then = today.add(-3 * 365);
    old_lead(&mut w, kids[0], who, 1, true, then);
    old_lead(&mut w, kids[1], who, 1, true, then);
    old_lead(&mut w, kids[2], who, 1, false, then);
    // Kid 0 played two seasons at your level; kid 1 left football; kid 2 is
    // still in high school (his road hasn't shown). None is a pro.
    for &id in &kids {
        let i = idx(&w, id);
        let p = &mut w.people[i];
        p.pro = None;
        p.college_seasons = 0;
        p.college_snaps = 0;
    }
    let (i0, i1) = (idx(&w, kids[0]), idx(&w, kids[1]));
    {
        let p = &mut w.people[i0];
        p.stage = Stage::College;
        p.college = Some(prog);
        p.college_seasons = 2;
        p.college_snaps = 600;
    }
    {
        let p = &mut w.people[i1];
        p.stage = Stage::Done;
        p.college = None;
        p.college_seasons = 0;
        p.college_snaps = 0;
    }
    let (y, _, _) = today.parts();
    let sep1 = Date::ymd(if today < Date::ymd(y, 9, 1) { y } else { y + 1 }, 9, 1);
    // Only on September 1.
    projection::settle(&mut w, prog, sep1.add(-1));
    assert_eq!(leads::record(&w, who), (0, 0));
    projection::settle(&mut w, prog, sep1);
    assert_eq!(leads::lead(&w, kids[0]).unwrap().word, Some(true));
    assert_eq!(leads::lead(&w, kids[1]).unwrap().word, Some(false));
    assert_eq!(leads::lead(&w, kids[2]).unwrap().word, None, "his road hasn't shown");
    assert_eq!(leads::record(&w, who), (1, 2));
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let n0 = &w.people[i0].name;
    let n1 = &w.people[i1].name;
    assert!(mails.iter().any(|m| m.subject.contains("was right about") && m.subject.contains(n0.as_str())));
    let miss = mails.iter().find(|m| m.subject.contains("wasn't what") && m.subject.contains(n1.as_str()));
    let miss = miss.expect("a projection that didn't hold reaches your desk");
    println!("{}: {:?}", miss.subject, miss.body);
    assert!(miss.body.iter().any(|b| b.contains("1 of his 2")), "his record with you");
}

#[test]
fn a_coach_calls_about_his_raw_kid_and_his_tape_comes_as_a_projection() {
    let (mut w, prog, h, kids) = world();
    assert!(tips::rank(w.programs[prog].division) >= 1);
    no_kickers(&mut w, &kids);
    let season = w.dates.season;
    let Who::Coach(c) = people::head_coach_of(&w, h).unwrap() else { unreachable!() };
    let c = c as usize;
    // Only kid 0 is a recruit at his school: the others are years from it.
    for &id in &kids[1..] {
        let i = idx(&w, id);
        w.people[i].class_of = season + 5;
    }
    let i = idx(&w, kids[0]);
    // His class is full of kids with better film than his: raw today.
    let mut more = 0;
    for j in 0..w.people.len() {
        if more >= 200 {
            break;
        }
        if j != i && !kids.contains(&w.people[j].player.id) && !w.people[j].player.position.kicks() {
            let q = &mut w.people[j];
            q.stage = Stage::HighSchool;
            q.class_of = season + 1;
            q.hs = (h + 1) % w.high_schools.len();
            q.last_performance = Some(80.0).into();
            more += 1;
        }
    }
    {
        let p = &mut w.people[i];
        p.last_performance = Some(10.0).into();
        p.family.bloodline = Bloodline::NflPlayer;
        p.pro = None;
    }
    // ... and his ceiling the best in his class (the day's table).
    let by: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![1.0e9; 1000])).collect();
    let ceil: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![-1.0e9; 1000])).collect();
    w.ground.classes = leads::Classes { day: Some(w.today), by, ceil, kids: Default::default() };
    let d = w.today;
    w.folk.network.contacts.push(Contact {
        coach: c,
        warmth: 0.6,
        met: d.add(-400),
        how: "a clinic".into(),
        last: None,
        recent: Vec::new(),
        balance: 0,
        other: None,
        sent: 0,
        record: (0, 0),
    });
    let (kid, cl, how, said) = tips::ask_kid(&mut w, c).expect("he calls about his kid");
    assert_eq!(kid, kids[0]);
    println!("claim {cl}, how {how}: {said:?}");
    assert_eq!(how, 2, "his claim is on what the kid will be, and he's raw today");
    assert_eq!(cl, 2, "the best ceiling in his class is a sure thing");
    assert!(said.is_some_and(|x| !x.is_empty()), "he says why");
    let text = tips::from_ask(&mut w, c, kids[0], cl, how).expect("his tape comes");
    println!("{text}");
    let l = leads::lead(&w, kids[0]).expect("a lead on your ground");
    assert_eq!(l.how, How::Tip);
    assert!(l.projected);
    assert_eq!(l.from, Some(Who::Coach(c as u32)));
}

#[test]
fn an_area_scout_reads_the_man_at_24() {
    let w = super::legacy::seat("college");
    let mut p = w.people.first().expect("a man").player.clone();
    let now = p.overall();
    // A senior at 21 1/2 with 20 points of room closes a third of it by 24.
    p.age = 21;
    p.grow = 0.5;
    for a in crate::attributes::Attr::ALL {
        let v = p.attributes.get(a);
        p.ceilings.set(a, v);
    }
    assert!((crate::world::pro::scouts::at_24(&p) - now).abs() < 1e-9, "no room: he is what he is");
    for a in crate::attributes::Attr::ALL {
        let v = p.attributes.get(a);
        p.ceilings.set(a, (v + 20.0).min(crate::attributes::RATING_BOUND));
    }
    let room = p.potential() - now;
    let at = crate::world::pro::scouts::at_24(&p);
    let share = (at - now) / room;
    println!("room {room:.1}, at 24 {at:.1} from {now:.1}: {share:.3}");
    assert!((share - (1.0 - 0.85f64.same_powf(2.5))).abs() < 1e-6);
    // At 24 or older he is what he is.
    p.age = 25;
    assert!((crate::world::pro::scouts::at_24(&p) - now).abs() < 1e-9);
}
