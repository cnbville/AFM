//! Your lead, on the typed path (talk direction lane TD3, items 1, 2, 6 and
//! 7, agreed by Cain 2026-12-10). The ear reads where you take the talk,
//! the talk keeps it, and his own business waits for its moment: the
//! floor, the subject you set, the wrap-up, or something that can't wait.
//! Before it the game queued his heaviest want from your second line on,
//! so asked about himself Malcolm Finley turned to "the room or the scheme"
//! in the same breath (Cain: "it's why he talks about scheme after i
//! specifically told him i want to focus on private first").

use afm_engine::world::folk::persona::talk::direction::{Kept, Subject};
use afm_engine::world::folk::persona::talk::store;
use afm_engine::world::folk::persona::wants::WantKind;
use afm_engine::world::folk::talks;
use serde_json::{Value, json};

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, say, scene_of, talk, voice};
use crate::Game;

fn last_voice(f: &afm_ai::Fake) -> String {
    f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default()
}

fn line(g: &mut Game, f: &afm_ai::Fake, id: u32, reading: Value, text: &str) -> Value {
    f.push(EAR, Ok(reading));
    f.push(VOICE, Ok(voice("Sure, Coach.", "")));
    let v = say(g, id, text);
    assert_eq!(v["state"], "done", "{v}");
    v
}

/// An ear reading with a direction.
fn steered(acts: Vec<Value>, now: &str, later: &[&str], closed: &[&str]) -> Value {
    let v = json!({ "acts": acts, "hits": [], "dodged": false, "not_talk": false,
        "direction": { "now": now, "later": later, "closed": closed } });
    afm_ai::fake::body(&v.to_string(), 1200, 120)
}

fn kept(g: &Game, id: u32) -> Kept {
    store::open(g.world.as_ref().unwrap(), id).map(|o| o.direction.clone()).unwrap_or_default()
}

fn raised(g: &Game, id: u32) -> Vec<WantKind> {
    store::open(g.world.as_ref().unwrap(), id).map(|o| o.raised.clone()).unwrap_or_default()
}

/// A backup whose role weighs on him: a want he'd raise.
fn wants_snaps(g: &mut Game, him: u32) {
    let w = g.world.as_mut().unwrap();
    let i = afm_engine::world::folk::person(w, him).unwrap();
    w.people[i].trust = 0.55;
    w.people[i].mood = -0.2;
}

#[test]
fn your_direction_is_kept_and_his_business_waits_for_the_floor() {
    let (mut g, f, him) = game("dir-kept", true);
    let f = f.unwrap();
    wants_snaps(&mut g, him);
    let id = talk(&mut g, him, "life");
    // "Tell me a bit about you before we get to football": a question on
    // him, and the talk's course.
    let v = line(
        &mut g,
        &f,
        id,
        steered(vec![act("question", "", "Home", "")], "him", &["football"], &[]),
        "Tell me a bit about you before we get to football.",
    );
    let heard = v["heard"].as_str().unwrap_or_default().to_string();
    assert!(heard.contains("your lead: him now, football later"), "{heard}");
    let k = kept(&g, id);
    assert_eq!(k.now, Some(Subject::Him));
    assert_eq!(k.later, vec![Subject::Football]);
    let card = last_voice(&f);
    assert!(card.contains("Where the coach is taking the talk"), "{card}");
    assert!(card.contains("put off football for later"), "{card}");
    assert!(card.contains("What this talk is to you:"), "the card no longer says to play toward it: {card}");
    assert!(raised(&g, id).is_empty(), "he answers inside it");
    // Still on him: a remark with no question is no moment for football.
    line(&mut g, &f, id, ear(vec![], vec![], false), "That's a good family you've got.");
    assert!(
        !raised(&g, id).iter().any(|k| talk_subject(*k) == Subject::Football),
        "football waits while the talk is on him: {:?}",
        raised(&g, id)
    );
    // The floor: what's on his mind comes up.
    line(&mut g, &f, id, ear(vec![act("question", "", "Nothing", "")], vec![], false), "Anything you want to ask me?");
    assert!(!raised(&g, id).is_empty(), "given the floor, he asks");
}

fn talk_subject(k: WantKind) -> Subject {
    afm_engine::world::folk::persona::talk::direction::of_want(k)
}

#[test]
fn moving_on_yourself_opens_what_you_put_off() {
    let (mut g, f, him) = game("dir-move", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "life");
    line(
        &mut g,
        &f,
        id,
        steered(vec![act("question", "", "Home", "")], "him", &["football"], &[]),
        "Tell me about you first.",
    );
    line(&mut g, &f, id, ear(vec![act("question", "", "Football", "")], vec![], false), "How's practice going?");
    let k = kept(&g, id);
    assert_eq!(k.now, Some(Subject::Football), "you moved the talk on");
    assert!(k.later.is_empty(), "{k:?}");
}

#[test]
fn a_subject_you_closed_stays_closed_even_on_the_floor() {
    let (mut g, f, him) = game("dir-closed", true);
    let f = f.unwrap();
    wants_snaps(&mut g, him);
    let id = talk(&mut g, him, "life");
    line(
        &mut g,
        &f,
        id,
        steered(vec![act("question", "", "Home", "")], "him", &[], &["football"]),
        "No football today. How's your mom?",
    );
    assert!(last_voice(&f).contains("doesn't want to talk about football today"));
    line(&mut g, &f, id, ear(vec![act("question", "", "Nothing", "")], vec![], false), "Anything on your mind?");
    assert!(
        !raised(&g, id).iter().any(|k| talk_subject(*k) == Subject::Football),
        "a closed subject stays closed: {:?}",
        raised(&g, id)
    );
}

#[test]
fn with_no_direction_he_answers_your_question_before_his_own_business() {
    let (mut g, f, him) = game("dir-none", true);
    let f = f.unwrap();
    wants_snaps(&mut g, him);
    let id = talk(&mut g, him, "life");
    line(&mut g, &f, id, ear(vec![act("question", "", "Mood", "")], vec![], false), "How are you doing?");
    line(&mut g, &f, id, ear(vec![act("question", "", "Home", "")], vec![], false), "How's the family?");
    assert!(raised(&g, id).is_empty(), "a talk you called: he answers what you ask");
    line(&mut g, &f, id, ear(vec![act("question", "", "Nothing", "")], vec![], false), "What's on your mind?");
    assert!(!raised(&g, id).is_empty(), "his moment");
}

#[test]
fn what_he_came_in_with_waits_for_his_moment_in_a_talk_you_called() {
    let (mut g, f, him) = game("dir-held", true);
    let f = f.unwrap();
    // Last year's starter, benched this week: the lost job is on his mind.
    {
        let w = g.world.as_mut().unwrap();
        let i = afm_engine::world::folk::person(w, him).unwrap();
        w.people[i].last_role = Some(afm_engine::player::PlayingTime::Starter);
        talks::mood_event(w, him, talks::Reason::Benched, -0.1);
    }
    let id = talk(&mut g, him, "life");
    let s = scene_of(&g, id);
    assert!(s.lines.iter().all(|l| l.by != 2), "you called him in, so you speak first: {:?}", s.lines);
    assert!(!s.held.is_empty(), "what he came in with is held");
    line(&mut g, &f, id, ear(vec![act("question", "", "Home", "")], vec![], false), "How's everything at home?");
    assert!(!scene_of(&g, id).held.is_empty(), "he answers your question first");
    line(&mut g, &f, id, ear(vec![], vec![], false), "Good to hear.");
    assert!(last_voice(&f).contains("what you came in ready to say"), "a pause is his moment");
    assert!(scene_of(&g, id).held.is_empty());
}
