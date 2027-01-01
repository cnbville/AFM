//! What a talk with a player is worth (delegation step 2, `talk_worth`,
//! Cain 2027-01-01): a coach's talk by his Relationships and how close the
//! two are, your own by how rare it is, and where a player wants to hear it
//! from you.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::same::Same;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::coming::{Approach, Come};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::talk_worth::{self as tw, TALK_MOOD, TALK_TRUST};
use crate::world::folk::talks::{self, Subject};
use crate::world::folk::{bonds, leave_it};
use crate::world::{Stage, World};

/// Your program with one sophomore on it who trusts you.
fn room() -> (World, usize, u32) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let you = w.career.as_ref().unwrap().coach as u32;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Backup);
    q.trust_in = you;
    q.trust = 0.6;
    q.mood = 0.0;
    w.programs[p].roster.push(i);
    let id = w.people[i].player.id;
    (w, i, id)
}

fn rate(w: &mut World, i: usize, rel: f64) -> usize {
    let c = leave_it::room_coach(w, i).expect("a coach over his room");
    w.coaches[c].ratings_mut().unwrap().relationships = rel;
    c
}

#[test]
fn a_coachs_talk_is_worth_what_the_table_says() {
    // Cain's table: Relationships, a good bond, barely know each other.
    for (rel, good, barely) in [(17.0, 1.0, 0.67), (13.0, 0.75, 0.5), (9.0, 0.33, 0.05), (5.0, 0.0, -0.1)] {
        assert!((tw::by_rating(rel, tw::CLOSE_GOOD) - good).abs() < 1e-6);
        assert!((tw::by_rating(rel, tw::CLOSE_BARELY) - barely).abs() < 1e-6);
    }
    // Better with people and closer is never worth less, and nobody's talk
    // is worth more than yours.
    for r in 1..=20 {
        for k in 0..=20 {
            let (rel, close) = (r as f64, k as f64 / 20.0);
            let x = tw::by_rating(rel, close);
            assert!((-0.25..=1.0).contains(&x));
            assert!(tw::by_rating(rel + 1.0, close) >= x && tw::by_rating(rel, close + 0.05) >= x, "{rel} {close}");
        }
    }
}

#[test]
fn your_talk_weighs_by_how_rare_it_is() {
    let (mut w, _, id) = room();
    assert_eq!(tw::yours(&w, id), 2.0, "the first in two months");
    assert!(tw::rare_words(&w, id).unwrap().contains("about double"));
    bonds::sat_down(&mut w, id);
    assert_eq!(tw::yours(&w, id), 1.0, "the second in a month");
    assert_eq!(tw::rare_words(&w, id), None);
    bonds::sat_down(&mut w, id);
    assert_eq!(tw::yours(&w, id), 0.5, "the third");
    // A hard word hurts no less for having talked a lot, and a first talk
    // after months that goes wrong hurts more.
    assert_eq!(tw::said(&w, id, 0.1), 0.05);
    assert_eq!(tw::said(&w, id, -0.1), -0.1);
    for _ in 0..6 {
        bonds::sat_down(&mut w, id);
    }
    assert_eq!(tw::yours(&w, id), tw::LEAST, "it always adds something");
    // The days go by: full for a month, gone after two.
    let d = w.today;
    w.folk.bonds.sat.clear();
    bonds::sat_down(&mut w, id);
    w.today = d.add(tw::FRESH_DAYS);
    assert_eq!(tw::yours(&w, id), 1.0);
    w.today = d.add(45);
    assert!((1.2..1.6).contains(&tw::yours(&w, id)), "{}", tw::yours(&w, id));
    w.today = d.add(tw::GONE_DAYS);
    assert_eq!(tw::yours(&w, id), 2.0);
    // A word in passing counts half.
    w.folk.bonds.sat.clear();
    bonds::checked_in(&mut w, id, false);
    assert!((tw::yours(&w, id) - std::f32::consts::SQRT_2).abs() < 1e-4);
}

#[test]
fn the_days_you_sat_down_go_into_a_save_and_an_old_one_reads_its_last_talk() {
    let (mut w, _, id) = room();
    bonds::sat_down(&mut w, id);
    bonds::sat_down(&mut w, id);
    let b = rmp_serde::to_vec_named(&w.folk.bonds).unwrap();
    w.folk.bonds = crate::save::from_bytes(&b).unwrap();
    assert_eq!(tw::yours(&w, id), 0.5);
    // A save from before the days were kept knows the last one.
    w.folk.bonds.sat.clear();
    assert_eq!(tw::yours(&w, id), 1.0);
}

#[test]
fn a_talk_with_you_moves_him_by_what_it_weighs() {
    // The same talk, said after two months without one and the day after
    // one: twice as much.
    let moved = |again: bool| {
        let (mut w, i, id) = room();
        if again {
            bonds::sat_down(&mut w, id);
        }
        let sid = talks::start_talk(&mut w, id, Subject::Role).unwrap();
        scene::open(&mut w, sid).unwrap();
        let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap().clone();
        let code = s
            .picks
            .iter()
            .filter(|p| p.code != 900)
            .max_by(|a, b| {
                let x = |c| talks::expect_parts(&w, &s, c).map_or(-9.0, |e| e.dt + e.dm);
                x(a.code).same_cmp(&x(b.code))
            })
            .unwrap()
            .code;
        let seen = talks::expect_parts(&w, &s, code).unwrap();
        let t = w.people[i].trust;
        scene::answer(&mut w, sid, code).unwrap();
        let f = w.folk.scenes.iter().find(|s| s.id == sid).unwrap().f;
        assert!((f[0] - seen.dt).abs() < 1e-5, "what his staff expects is what it weighs: {} {}", f[0], seen.dt);
        assert!((w.people[i].trust - t - f[0]).abs() < 1e-5);
        (f[0], f[1])
    };
    let (rare, again) = (moved(false), moved(true));
    assert!(again.0 > 0.0);
    assert!((rare.0 - 2.0 * again.0).abs() < 1e-5 && (rare.1 - 2.0 * again.1).abs() < 1e-5, "{rare:?} {again:?}");
}

#[test]
fn sending_his_coach_is_worth_what_the_coach_is() {
    let hand = |rel: f64, close: f32| {
        let (mut w, i, id) = room();
        let c = rate(&mut w, i, rel);
        if close > 0.0 {
            w.folk.bonds.by.entry(id).or_default().push(bonds::Bond {
                coach: c as u32,
                close,
                best: close,
                trust: 0.6,
                fit: 1.0,
                met: bonds::Met::Inherited,
                flags: 0,
                weeks: 40,
            });
        }
        let sid = talks::start_talk(&mut w, id, Subject::Role).unwrap();
        let s = scene::hand(&mut w, sid).unwrap();
        (w.people[i].trust - 0.6, w.people[i].mood, s.outcome.join(" "))
    };
    // Great with people and close to him: as much as you.
    let (t, m, words) = hand(18.0, 0.5);
    assert!((t - TALK_TRUST).abs() < 1e-4 && (m - TALK_MOOD).abs() < 1e-4, "{t} {m}");
    assert!(words.contains("as much as a talk with you would"), "{words}");
    // Bad with people and a stranger to him: it hurts a little.
    let (t, m, words) = hand(4.0, 0.0);
    assert!(t < 0.0 && m < 0.0 && t > -0.05, "{t} {m}");
    assert!(words.contains("put him off"), "{words}");
    assert!(!words.contains("not the same as hearing it from you"), "no fixed cost: {words}");
}

#[test]
fn he_wants_you_only_where_it_is_yours() {
    let (mut w, _, id) = room();
    let ask = |why| Approach { who: Them::Player(id), about: id, why, urgent: false, words: String::new() };
    for why in [Come::Future, Come::TradeRequest, Come::FamilyCrisis] {
        assert!(tw::wants_you(&w, &ask(why)), "{why:?}");
    }
    for why in [Come::Snaps, Come::Bowl, Come::ParentTime, Come::RivalOffer] {
        assert!(!tw::wants_you(&w, &ask(why)), "{why:?}");
    }
    // You gave him your own word: his snaps are yours to answer for.
    let sid = talks::start_talk(&mut w, id, Subject::Role).unwrap();
    scene::open(&mut w, sid).unwrap();
    let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
    let promise = s.picks.iter().find(|p| p.mv.to_lowercase().contains("promise")).map(|p| p.code);
    scene::answer(&mut w, sid, promise.expect("a promise is on the table")).unwrap();
    if w.folk.promises.iter().any(|p| p.kept.is_none() && p.to == talks::PromiseTo::Player(id)) {
        assert!(tw::wants_you(&w, &ask(Come::Snaps)));
    }
}

/// A call from his family handed on costs nothing of itself any more: what
/// it does for his trust is the coach's who calls them back.
#[test]
fn a_parents_call_handed_on_is_his_coachs() {
    let hand = |rel: f64| {
        let (mut w, i, id) = room();
        rate(&mut w, i, rel);
        let mut s = Scene::new(Kind::ParentCall, w.today, "A call".to_string());
        s.a = id as u64;
        let sid = scene::add(&mut w, s);
        let s = scene::hand(&mut w, sid).unwrap();
        assert!(!s.outcome.iter().any(|o| o.contains("wanted you")), "{:?}", s.outcome);
        w.people[i].trust - 0.6
    };
    assert!(hand(17.0) > 0.01);
    assert!(hand(4.0) < 0.0);
}
