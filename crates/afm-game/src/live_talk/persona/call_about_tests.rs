//! A family's call stays on what it's about (Cain 2026-12-20: on the call
//! about Coach Hall leaving, Myshawn Brown's father asked "what it means
//! for his money, since a scholarship is only as good as what comes with
//! it"). Money comes up only when it's really at stake: your offer carries
//! money, or the call is about another school's offer.

use std::sync::Arc;

use afm_ai::Fake;
use afm_engine::calendar::Date;
use afm_engine::calendar::events::Link;
use afm_engine::world::background::Decider;
use afm_engine::world::data::Division;
use afm_engine::world::folk::claims::{Group, Kind as Point};
use afm_engine::world::folk::persona::talk::call_about;
use afm_engine::world::folk::persona::wants::WantKind;
use afm_engine::world::folk::scene::{self, Kind, Scene, Who};
use afm_engine::world::front_office::college as fc;
use afm_engine::world::news::{Channel, NewsItem, NewsKind};
use afm_engine::world::seat::Job;
use afm_engine::world::{Stage, World, WorldOptions};
use serde_json::json;

use super::super::voice::VOICE;
use super::recruit_tests::{act, ear, home, say, scene_of, you};
use crate::Game;

/// A junior's father, who decides for him, calls about a coach who left
/// your staff yesterday: money is what the family wants most, and your
/// offer is the scholarship alone. (the game, the fake, the talk, his place)
pub(super) fn coach_left(name: &str) -> (Game, Arc<Fake>, u32, usize) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    // Not a service academy: its players take no NIL money.
    let mine = w
        .programs
        .iter()
        .position(|p| p.division == Division::FBS && !afm_engine::world::ncaa::service_academy(p))
        .unwrap();
    w.start_career(&you(), Job::College(mine), 7);
    w.add_class_aged(17);
    let i = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].family().decider == Decider::Parent)
        .min_by_key(|&i| (w.people[i].class_of, i))
        .expect("a recruit whose father decides");
    let fam = w.people[i].family_mut();
    for x in [&mut fam.own_wants, &mut fam.decider_wants] {
        x.money = 1.0;
        x.close_to_home = 0.0;
        x.academics = 0.0;
        x.prestige = 0.0;
        x.playing_time = 0.2;
        x.development = 0.2;
    }
    let id = w.people[i].player.id;
    fc::add(&mut w, id).unwrap();
    fc::offer(&mut w, id).unwrap();
    // A coach who left your staff yesterday, in the news.
    let me = w.programs[mine].head_coach;
    let k = (0..w.coaches.len()).find(|&k| Some(k) != me).expect("another coach");
    let last = w.coaches[k].name.split_whitespace().last().unwrap_or("Hall").to_string();
    let today = w.today;
    let text = format!("Coach {last} leaves {}'s staff", w.program_name(mine));
    let item = NewsItem {
        date: Some(Date(today.0 - 1)),
        at: None,
        year: w.year,
        kind: NewsKind::CoachLeft,
        channel: Channel::News,
        program: Some(mine),
        text,
        refs: Vec::new(),
    }
    .link(Link::Coach(k as u32), &format!("Coach {last}"));
    w.news.push(item);
    let mut s = Scene::new(Kind::FamilyCall, today, "His father calls".to_string());
    s.stops = true;
    s.place = "A call from his father".into();
    s.a = id as u64;
    s.b = mine as u64;
    s.f[2] = Point::ALL.iter().position(|&x| x == Point::CoachLeft).unwrap() as f32;
    s.f[3] = Group::People as u8 as f32;
    s.who = vec![Who::Player(id), Who::Group("His father decides".into())];
    let sid = scene::add(&mut w, s);
    let mut g = Game::new(home(name));
    g.world = Some(w);
    let f = Arc::new(Fake::new());
    g.ai.use_fake(f.clone());
    g.call("people_scene", &json!({ "id": sid })).unwrap();
    (g, f, sid, i)
}

/// The voice's card for one plain line.
fn one_line(g: &mut Game, f: &Fake, sid: u32) -> String {
    let reading = ear(vec![act("statement", "", "", "")], vec![]);
    say(g, f, sid, "I hear you. Let me tell you what this means for your son.", reading);
    f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default()
}

fn wants_line(card: &str) -> String {
    card.lines().find(|l| l.contains("What you want from it")).unwrap_or("").to_lowercase()
}

/// The questions the game gives them to put to the coach this line.
fn asks(card: &str) -> String {
    card.lines()
        .skip_while(|l| !(l.contains("put to the coach") || l.contains("What you ask the coach")))
        .skip(1)
        .take_while(|l| l.starts_with("- "))
        .collect::<Vec<_>>()
        .join("\n")
        .to_lowercase()
}

#[test]
fn a_call_about_a_coach_leaving_keeps_to_him_and_leaves_the_money_alone() {
    let (mut g, f, sid, _) = coach_left("coach-left");
    let about = call_about::of(g.world.as_ref().unwrap(), &scene_of(&g, sid)).expect("a family's call");
    assert_eq!(about.change, Point::CoachLeft);
    assert!(!about.money, "no money on your offer and no other school's offer in the call");
    assert!(!about.touches(WantKind::Money) && about.touches(WantKind::Development));
    // Two lines, so the family has the room to raise a want of their own.
    let mut cards = Vec::new();
    for _ in 0..2 {
        cards.push(one_line(&mut g, &f, sid));
    }
    for card in &cards {
        assert!(card.contains("That is what this call is about"), "the call keeps to its subject: {card}");
        assert!(card.contains("leaving"), "the card says what the call is about: {card}");
        assert!(!wants_line(card).contains("money"), "money isn't what this call is about: {card}");
        let a = asks(card);
        assert!(!a.contains("nil") && !a.contains("money"), "they raise no money ask: {card}");
    }
}

#[test]
fn money_on_your_offer_belongs_on_the_call() {
    let (mut g, f, sid, i) = coach_left("coach-left-money");
    let mine = scene_of(&g, sid).b as usize;
    {
        let w = g.world.as_mut().unwrap();
        let id = w.people[i].player.id;
        w.programs[mine].collective.budget = 50_000_000.0;
        fc::set_promise(w, id, Some(60_000.0), None).expect("money on the offer");
    }
    let about = call_about::of(g.world.as_ref().unwrap(), &scene_of(&g, sid)).unwrap();
    assert!(about.money && about.touches(WantKind::Money), "a money deal of yours is at stake");
    let card = one_line(&mut g, &f, sid);
    assert!(wants_line(&card).contains("money"), "the deal on the table may come up: {card}");
}
