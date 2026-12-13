//! Who leads a talk, on the typed path (talk direction lane TD1, items 3
//! to 5, agreed by Cain 2026-12-10). A player you called in about a rule
//! break waits for you and says what he came in ready to say on his first
//! answer (Cain's discipline meeting, where the player spoke first); so
//! does a holdover you called in about his job. An interview opens with
//! you. The card says who leads and how a man with his power speaks.
//! Pushing your own business past your boss's lead in his meeting costs a
//! little trust, once. He rests what he calls you for two lines after he
//! uses it.

use afm_engine::world::folk::persona::speech;
use afm_engine::world::folk::persona::talk::{channels, lead};
use afm_engine::world::folk::persona::{Them, makeup};
use afm_engine::world::folk::rules::{RuleKind, Violation};
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_engine::world::folk::{Team, staffing};
use serde_json::{Value, json};

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, ok, say, scene_of, talk, voice};
use crate::Game;

/// The voice's card text for the last line said.
fn last_voice(f: &afm_ai::Fake) -> String {
    f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default()
}

/// One line: the ear's reading, the voice's words, and the game's answer.
fn line(g: &mut Game, f: &afm_ai::Fake, id: u32, reading: Value, said: &str, text: &str) -> Value {
    f.push(EAR, Ok(reading));
    f.push(VOICE, Ok(voice(said, "")));
    let v = say(g, id, text);
    assert_eq!(v["state"], "done", "{v}");
    v
}

fn question() -> Value {
    ear(vec![act("question", "", "Mood", "")], vec![], false)
}

/// A curfew break filed on him, and the meeting about it opened on the
/// screen.
pub(super) fn rule_break(g: &mut Game, him: u32) -> u32 {
    let w = g.world.as_mut().unwrap();
    let mut s = Scene::new(Kind::Discipline, w.today, "A break");
    s.a = him as u64;
    s.b = RuleKind::ALL.iter().position(|x| *x == RuleKind::Curfew).unwrap() as u64;
    s.stops = false;
    s.team = Team::seat(w);
    s.place = "Your office".into();
    let sid = scene::add(w, s);
    let today = w.today;
    w.folk.cases.push(Violation { id: him, kind: RuleKind::Curfew, date: today, scene: sid, prior: 0 });
    ok(g, "people_scene", json!({ "id": sid }));
    sid
}

#[test]
fn a_player_you_called_in_speaks_after_you() {
    let (mut g, f, him) = game("lead-discipline", true);
    let f = f.unwrap();
    let id = rule_break(&mut g, him);
    let s = scene_of(&g, id);
    assert!(s.lines.iter().all(|l| l.by != 2), "he waits for you: {:?}", s.lines);
    assert_eq!(s.held.len(), 1, "what he came in ready to say: {:?}", s.held);
    let held = s.held[0].text.clone();
    line(&mut g, &f, id, question(), "I messed up, Coach. It won't happen again.", "Sit down. What happened Friday?");
    let card = last_voice(&f);
    assert!(card.contains("Who leads this talk"), "{card}");
    assert!(card.contains("He called this meeting, so this talk is his to lead"), "{card}");
    assert!(card.contains("what you came in ready to say"), "{card}");
    assert!(card.contains(afm_engine::world::folk::plain(&held).as_str()), "his own words: {card}");
    let s = scene_of(&g, id);
    assert!(s.held.is_empty(), "said on his first answer");
    let mine = s.lines.iter().position(|l| l.by == 1).expect("your line");
    let his = s.lines.iter().position(|l| l.by == 2).expect("his answer");
    assert!(mine < his, "you speak first: {:?}", s.lines);
    assert!(!s.lines.iter().any(|l| l.text == held), "his held line is said in his own words, never twice");
}

#[test]
fn a_holdover_you_called_in_makes_his_case_on_his_first_answer() {
    let (mut g, f, _) = game("lead-holdover", true);
    let f = f.unwrap();
    let (_, id) = super::leverage_tests::mcneil(&mut g, (4, 8), 456).expect("a coordinator to meet");
    ok(&mut g, "people_scene", json!({ "id": id }));
    let s = scene_of(&g, id);
    assert!(s.lines.iter().all(|l| l.by < 2), "his pitch waits for you: {:?}", s.lines);
    assert!(!s.held.is_empty(), "his case is held for his first answer");
    line(&mut g, &f, id, question(), "I know the numbers.", "Thanks for coming in. How do you see last year?");
    let card = last_voice(&f);
    assert!(card.contains("what you came in ready to say"), "{card}");
    assert!(scene_of(&g, id).held.is_empty());
}

#[test]
fn an_interview_opens_with_you_and_his_card_says_so() {
    use afm_engine::world::coach::Role;
    let (mut g, f, _) = game("lead-interview", true);
    let f = f.unwrap();
    let (c, id) = {
        let w = g.world.as_mut().unwrap();
        let team = Team::seat(w).unwrap();
        let c = (0..w.coaches.len())
            .find(|&c| w.coaches[c].job.is_none_or(|j| Team::from_employer(j.employer) != team))
            .unwrap();
        (c, staffing::start_interview(w, c, Role::OffensiveCoordinator).unwrap())
    };
    ok(&mut g, "people_scene", json!({ "id": id }));
    assert!(scene_of(&g, id).lines.iter().all(|l| l.by == 0), "the interview opens with you");
    line(&mut g, &f, id, question(), "Sure. I grew up in Ohio.", "Tell me a bit about you first.");
    let card = last_voice(&f);
    assert!(card.contains("He's interviewing you, so this talk is his to lead"), "{card}");
    assert!(card.contains("bring up your own business when he gives you room"), "{card}");
    // What he calls you: "Coach" or your last name, never your first name.
    let w = g.world.as_ref().unwrap();
    let you = afm_engine::world::folk::scene::your_name(w);
    let first = you.split_whitespace().next().unwrap_or("");
    let calls = card.lines().find(|l| l.contains("call the coach") || l.contains("address the coach")).unwrap_or("");
    assert!(!calls.contains(&format!("\"{first}\"")), "a candidate never calls you by your first name: {calls}");
    assert_eq!(
        speech::call(w, Them::Coach(c), makeup::kind(w, Them::Coach(c))),
        speech::Call::Title,
        "a candidate calls you Coach"
    );
}

#[test]
fn pushing_past_your_boss_in_his_meeting_costs_a_little_once() {
    let (mut g, f, _) = game("lead-past", true);
    let f = f.unwrap();
    let id = {
        let w = g.world.as_mut().unwrap();
        let mut s = Scene::new(Kind::BossFirst, w.today, "Meeting the athletic director");
        s.team = Team::seat(w);
        s.stops = false;
        s.place = "His office".into();
        scene::add(w, s)
    };
    ok(&mut g, "people_scene", json!({ "id": id }));
    // He's in the middle of his own business: his last line asked you
    // nothing.
    let boss = {
        let w = g.world.as_mut().unwrap();
        let s = w.folk.scenes.iter().find(|s| s.id == id).unwrap().clone();
        let room = channels::room_of(w, &s).expect("his office");
        let boss = afm_engine::world::folk::persona::talk::across(&room).expect("the athletic director");
        let name = channels::name(w, boss);
        let sc = w.folk.scenes.iter_mut().find(|s| s.id == id).unwrap();
        sc.them(&name, "Here's where I need this program to be by the end of the year.", None);
        let s = sc.clone();
        let l = lead::read(w, &s, &room, boss).expect("a read");
        assert!(l.over_you(), "the boss leads his meeting, and he is your boss: {l:?}");
        boss
    };
    let before = afm_engine::world::folk::persona::talk::trust_of(g.world.as_ref().unwrap(), boss);
    let mut ask = act("request", "money", "", "");
    ask["value"] = json!("a bigger recruiting budget");
    let v = line(&mut g, &f, id, ear(vec![ask.clone()], vec![], false), "We'll get there.", "I need a bigger budget.");
    let heard = v["heard"].as_str().unwrap_or_default().to_string();
    assert!(heard.contains("you pushed past his lead"), "{heard}");
    assert!(last_voice(&f).contains("pushed his own business before you were done with yours"), "he feels it");
    let after = afm_engine::world::folk::persona::talk::trust_of(g.world.as_ref().unwrap(), boss);
    assert!(after < before, "a little trust: {before} -> {after}");
    // Once a talk.
    let sc = g.world.as_mut().unwrap().folk.scenes.iter_mut().find(|s| s.id == id).unwrap();
    let name = sc.lines.iter().rev().find(|l| l.by == 2).map(|l| l.name.clone()).unwrap_or_default();
    sc.them(&name, "And the academic numbers have to come up.", None);
    let v = line(&mut g, &f, id, ear(vec![ask], vec![], false), "We'll see.", "And the budget.");
    assert!(!v["heard"].as_str().unwrap_or_default().contains("pushed past"), "{v}");
}

#[test]
fn he_rests_what_he_calls_you_for_two_lines() {
    let (mut g, f, him) = game("lead-address", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    line(&mut g, &f, id, question(), "Fair enough, Coach.", "How are you doing?");
    line(&mut g, &f, id, question(), "I'm good.", "How's school going?");
    assert!(last_voice(&f).contains(speech::REST), "one of his last two lines called you Coach");
    assert!(!last_voice(&f).contains("you call the coach"), "the rest takes the place of what he calls you");
    line(&mut g, &f, id, question(), "Classes are fine.", "And your family?");
    line(&mut g, &f, id, question(), "They're good.", "Glad to hear it.");
    assert!(!last_voice(&f).contains(speech::REST), "two lines on, he may again");
}
