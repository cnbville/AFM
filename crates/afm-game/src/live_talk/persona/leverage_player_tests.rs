//! Leverage for your players (lane LV2, `docs/design/leverage.md`, "Your
//! players"). A backup whose film grades far under a typical starter's
//! reads a weak hand in a talk about his role: his card says so and how a
//! man with it carries himself, a fair challenge on his play hits home and
//! costs no trust, and he respects you as the head coach. A starter whose
//! film is far better keeps a doubt a doubt. A man told he isn't in the
//! plans has his place on the line, and money weighs less to him.

use afm_engine::game::stats::{GameStats, StatLine};
use afm_engine::world::folk::persona::ear::{Hit, How, Item};
use afm_engine::world::folk::persona::makeup;
use afm_engine::world::folk::persona::talk::leverage::{self, Decides, Hand, Respect};
use afm_engine::world::folk::persona::talk::trust_of;
use afm_engine::world::folk::persona::wants::WantKind;
use afm_engine::world::folk::persona::{Them, wanting};
use afm_engine::world::folk::{self, Team, seen};
use afm_engine::world::seat::SeatGame;
use afm_engine::world::{Stage, World};
use serde_json::json;

use super::super::{cards, ear::EAR, voice::VOICE};
use super::tests::{ear, game, say, scene_of, talk, voice};
use crate::Game;

/// Four of your games in the last month with his film at `grade` a game
/// (40 graded plays each) on `snaps` of the side's 60.
fn film(g: &mut Game, him: u32, grade: f64, snaps: u32) {
    let w = g.world.as_mut().unwrap();
    let team = Team::seat(w).unwrap();
    let Team::College(p) = team else { panic!("a college seat") };
    let other = (0..w.programs.len()).find(|&k| k != p).unwrap();
    let pos = w.people[folk::person(w, him).unwrap()].player.position;
    let offense = seen::offense(pos);
    // StatLine::grade: 60 + 95 x the play average x its confidence.
    let graded = 40u32;
    let conf = (f64::from(graded) / (f64::from(graded) + 25.0)).sqrt();
    let sum = (grade - 60.0) / (95.0 * conf) * f64::from(graded);
    let line = |n: u32, sum: f64| {
        let mut l = StatLine::default();
        if offense {
            l.snaps_off = n;
        } else {
            l.snaps_def = n;
        }
        l.graded = graded;
        l.grade_sum = sum;
        l
    };
    for k in 1..=4 {
        let mut stats = GameStats::default();
        stats.players[0].insert(him, line(snaps, sum));
        stats.players[0].insert(u32::MAX - 7, line(60, 0.0));
        let date = w.today.add(-7 * k);
        w.seat_games.push(SeatGame {
            date,
            level: team.games_level(),
            teams: [p, other],
            names: ["Us".into(), "Them".into()],
            stats,
            replay: Vec::new(),
            marks: Vec::new(),
            gone: Vec::new(),
            spread: None,
            neutral: false,
            talks: Default::default(),
            whistle: None,
            mine: Some(0),
            hurt: Vec::new(),
            rested: Vec::new(),
        });
    }
}

fn read(w: &World, sid: Option<u32>, him: u32) -> leverage::Leverage {
    let s = sid.map(|id| w.folk.scenes.iter().find(|s| s.id == id).unwrap().clone());
    leverage::read(w, s.as_ref(), Them::Player(him)).expect("a player of yours has a read")
}

#[test]
fn a_backup_with_poor_film_reads_a_weak_hand_in_a_role_talk() {
    let (mut g, _, him) = game("lv2-weak", false);
    film(&mut g, him, 40.0, 12);
    let sid = talk(&mut g, him, "role");
    let w = g.world.as_ref().unwrap();
    let them = Them::Player(him);
    let l = read(w, Some(sid), him);
    assert_eq!(l.decides, Decides::You);
    assert!(l.on_the_line, "his role is what the talk decides");
    assert_eq!(l.case, Hand::Weak, "{:?}", l.factors);
    assert_eq!(l.hand, Hand::Weak, "{:?}", l.factors);
    let card = l.card(&makeup::makeup(w, them)).join(" | ");
    assert!(card.contains("What rides on this for you: your role and your snaps, and he decides it"), "{card}");
    assert!(card.contains("sophomore"), "{card}");
    assert!(card.contains("you've played in 4 of the team's 4 games this season, starting 0"), "{card}");
    assert!(card.contains("grades 40 a game over 4 games: far under a typical starter's (about 60)"), "{card}");
    assert!(card.contains("Your hand is weak, and you know it: your film doesn't back you"), "{card}");
    assert!(card.contains("You don't make demands or threaten to leave"), "{card}");
    assert!(!card.contains("you'd take less to stay"), "a coach's deal is not a player's: {card}");

    // A doubt on his play, or his role named as on the line, is fair: his
    // film backs it. An insult stays an insult.
    let wants = super::parts_of(scene_of(&g, sid).kind).wanting.wants(w, them);
    let doubt = Hit { on: them, item: Item::Pride, how: How::Doubted };
    assert_eq!(leverage::judge(Some(&l), &wants, &doubt).how, How::Pressed);
    let role = wants.iter().position(|x| x.kind == WantKind::Role).expect("his role among his wants") as u8;
    let threat = Hit { on: them, item: Item::Want(role), how: How::Threatened };
    assert_eq!(leverage::judge(Some(&l), &wants, &threat).how, How::Pressed);
    let insult = Hit { on: them, item: Item::Pride, how: How::Insulted };
    assert_eq!(leverage::judge(Some(&l), &wants, &insult).how, How::Insulted);

    // He respects you the way the college game respects a head coach,
    // worn to the bare minimum only once the relationship turns nasty.
    assert_eq!(leverage::respect(w, them), Respect::Deep);
    assert!(
        leverage::respect_words(w, them)
            .contains("the way people in the college game respect a head coach: you can disagree and say so plainly")
    );
    let w = g.world.as_mut().unwrap();
    let i = folk::person(w, him).unwrap();
    w.people[i].trust = 0.1;
    assert_eq!(leverage::respect(w, them), Respect::Worn);

    // A recruit isn't yours: his read is a recruit's (lane LV3), never a
    // player's.
    let recruit = w.people.iter().find(|p| p.stage == Stage::HighSchool).map(|p| p.player.id).unwrap();
    assert!(leverage::read(w, None, Them::Player(recruit)).is_none_or(|l| leverage::recruit::is(&l)));
}

#[test]
fn a_fair_challenge_on_his_film_hits_home_and_costs_no_trust() {
    let (mut g, f, him) = game("lv2-home", true);
    let f = f.unwrap();
    film(&mut g, him, 40.0, 12);
    let sid = talk(&mut g, him, "role");
    let them = Them::Player(him);
    let pride = {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(&g, sid);
        let room = super::room_of(w, &s);
        let (c, _) = cards::ear(w, &s, &room, &super::parts_of(s.kind), "");
        c.items.iter().find(|i| i.text.starts_with("his pride")).map(|i| i.tag.clone()).expect("his pride on the card")
    };
    f.push(EAR, Ok(ear(vec![], vec![json!({"on": "", "item": pride, "how": "doubted"})], false)));
    f.push(VOICE, Ok(voice("Yes, Coach. The film's been bad. What do I have to do?", "")));
    let before = trust_of(g.world.as_ref().unwrap(), them);
    let v = say(&mut g, sid, "Your film's graded a 40 every week. Why should you get more snaps?");
    assert_eq!(v["state"], "done", "{v}");
    let heard = v["heard"].as_str().unwrap();
    assert!(heard.contains("a fair challenge on"), "{heard}");
    assert!(heard.contains("it hit home"), "{heard}");
    let after = trust_of(g.world.as_ref().unwrap(), them);
    assert!(after >= before - 1e-6, "a fair question costs no trust: {before} -> {after}");
    // The voice had his hand, his film and his respect for you.
    let asked = f.asked();
    let vo = &asked.iter().rev().find(|r| r.label == VOICE).unwrap().user;
    assert!(vo.contains("Your leverage (true"), "{vo}");
    assert!(vo.contains("Your hand is weak, and you know it: your film doesn't back you"), "{vo}");
    assert!(vo.contains("far under a typical starter's"), "{vo}");
    assert!(
        vo.contains("Respect: You respect him and his job the way people in the college game respect a head coach"),
        "{vo}"
    );
}

#[test]
fn a_starter_with_strong_film_keeps_a_doubt_a_doubt() {
    let (mut g, _, him) = game("lv2-strong", false);
    film(&mut g, him, 78.0, 60);
    let sid = talk(&mut g, him, "role");
    let w = g.world.as_ref().unwrap();
    let them = Them::Player(him);
    let l = read(w, Some(sid), him);
    assert_eq!(l.case, Hand::Strong, "{:?}", l.factors);
    let card = l.card(&makeup::makeup(w, them)).join(" | ");
    assert!(card.contains("you're a starter"), "{card}");
    assert!(card.contains("you've started 4 of the team's 4 games this season"), "{card}");
    assert!(card.contains("far better than a typical starter's"), "{card}");
    assert!(!card.contains("Your hand is weak"), "{card}");
    let wants = super::parts_of(scene_of(&g, sid).kind).wanting.wants(w, them);
    let doubt = Hit { on: them, item: Item::Pride, how: How::Doubted };
    assert_eq!(leverage::judge(Some(&l), &wants, &doubt).how, How::Doubted, "his film doesn't back it");
}

#[test]
fn told_he_isnt_in_the_plans_his_place_is_on_the_line_and_money_weighs_less() {
    let (mut g, _, him) = game("lv2-told", false);
    film(&mut g, him, 40.0, 12);
    let them = Them::Player(him);
    let money = |w: &World| wanting::raw(w, them).iter().filter(|x| x.0 == WantKind::Money).map(|x| x.1).sum::<f32>();
    let off = money(g.world.as_ref().unwrap());
    let w = g.world.as_mut().unwrap();
    let today = w.today;
    w.folk.told.insert(him, today);
    let w = g.world.as_ref().unwrap();
    let l = read(w, None, him);
    assert!(l.on_the_line);
    assert!(l.stake.starts_with("your place here"), "{}", l.stake);
    assert_eq!(l.hand, Hand::Weak, "{:?}", l.factors);
    let on = money(w);
    assert!(off > 0.0, "money is among his wants");
    assert!(on < off, "money weighs less while his place is on the line: {on} against {off}");
}
