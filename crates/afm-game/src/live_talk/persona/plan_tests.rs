//! Plans and short answers (talk direction lane TD12, items 15 and 25,
//! agreed by Cain 2026-12-11). What you plan for the team or for his work
//! is what you told him: he expects it, but it is never judged as a promise
//! (TreVaughn's "we'll be blitzing a lot more this year" read as one). A
//! few words right after his line are your reply to it: "everyone" to
//! Sarah Robinson's ask on who sits practice was heard as praise of her
//! pride.

use afm_engine::world::folk::persona::talk::store;
use serde_json::Value;

use super::super::cards::{self, SHORT_REPLY_WORDS};
use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, say, talk, voice};
use crate::Game;
use crate::live_talk::card::Spoken;

fn line(g: &mut Game, f: &afm_ai::Fake, id: u32, reading: Value, said: &str, text: &str) -> Value {
    f.push(EAR, Ok(reading));
    f.push(VOICE, Ok(voice(said, "")));
    let v = say(g, id, text);
    assert_eq!(v["state"], "done", "{v}");
    v
}

fn last(f: &afm_ai::Fake, label: &str) -> String {
    f.asked().into_iter().rev().find(|r| r.label == label).map(|r| r.user).unwrap_or_default()
}

fn settled(g: &Game, id: u32) -> Vec<String> {
    store::open(g.world.as_ref().unwrap(), id).map(|o| o.settled.clone()).unwrap_or_default()
}

fn heard(v: &Value) -> String {
    v["heard"].as_str().unwrap_or_default().to_string()
}

#[test]
fn a_plan_is_what_you_told_him_never_a_promise() {
    let (mut g, f, him) = game("plan-kept", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let promises = g.world.as_ref().unwrap().folk.promises.len();
    let mut plan = act("plan", "", "", "");
    plan["words"] = "blitz a lot more this year".into();
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![plan], vec![], false),
        "Blitzing's where I do my best work.",
        "We'll be blitzing a lot more this year.",
    );
    let h = heard(&v);
    assert!(h.contains("a plan, not a promise"), "{h}");
    assert!(!h.split("; ").any(|p| p == "a promise"), "{h}");
    assert_eq!(g.world.as_ref().unwrap().folk.promises.len(), promises, "nothing on his promise ledger");
    let s = settled(&g, id);
    assert!(s.iter().any(|x| x.contains("his plan: blitz a lot more this year")), "{s:?}");
    // He keeps it as what you told him: the next line's card says it.
    line(&mut g, &f, id, ear(vec![], vec![], false), "Good.", "Sounds good?");
    let card = last(&f, VOICE);
    assert!(card.contains("his plan: blitz a lot more this year") && card.contains("not a promise"), "{card}");
}

#[test]
fn a_few_words_after_his_ask_are_your_answer() {
    let (mut g, f, him) = game("plan-short", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    line(
        &mut g,
        &f,
        id,
        ear(vec![act("question", "", "Football", "")], vec![], false),
        "What I need from you is a say on who sits practice when the grades are behind.",
        "How are the grades looking?",
    );
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![act("answer", "accept", "", "")], vec![], false),
        "Everybody behind sits, then.",
        "everyone",
    );
    let card = last(&f, EAR);
    assert!(card.contains("read it first as the coach's reply to that line"), "{card}");
    let h = heard(&v);
    assert!(h.contains("your yes to his ask"), "{h}");
    let s = settled(&g, id);
    assert!(s.iter().any(|x| x.starts_with("the coach said yes to")), "{s:?}");
}

#[test]
fn a_short_reply_is_one_right_after_his_line() {
    let his = |t: &str| Spoken { who: "Sarah Robinson".into(), text: t.into() };
    let coach = |t: &str| Spoken { who: "Coach".into(), text: t.into() };
    let scene = Spoken { who: "Scene".into(), text: "She sits down.".into() };
    let asked = vec![coach("How did it get so bad?"), his("I need a say on practice.")];
    assert!(cards::short_reply(&asked, "\"everyone\""));
    assert!(cards::short_reply(&[his("Who sits?"), scene.clone()], "Everyone who's behind."));
    // Past the size it's a line of its own.
    let long = "Everyone who is behind sits practice";
    assert!(long.split_whitespace().count() > SHORT_REPLY_WORDS);
    assert!(!cards::short_reply(&asked, long));
    // Nothing of his to reply to.
    assert!(!cards::short_reply(&[coach("Sit down.")], "everyone"));
    assert!(!cards::short_reply(&[scene], "everyone"));
    assert!(!cards::short_reply(&asked, "..."));
}

#[test]
fn the_ear_knows_a_plan_and_a_short_reply() {
    use super::super::ear::{ACT_MEANINGS, EAR_RULES};
    assert!(ACT_MEANINGS.iter().any(|(k, _)| *k == "plan"));
    assert!(EAR_RULES.contains("SHORT REPLIES") && EAR_RULES.contains("A plan is never a promise"));
    assert!(!EAR_RULES.contains("telling a player what he will get (the job, the ball, a role) commits the coach."));
}

/// A vague role the ear hears beside a plan is the plan's, unless the coach
/// gives his word (Cain 2026-12-20: "we'll be running a west-coast system,
/// so he'll get plenty of responsibility" was heard as "a promise; a plan"
/// and held him to a real role).
#[test]
fn a_role_said_inside_a_plan_is_the_plan() {
    let (mut g, f, him) = game("plan-holds-role", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let promises = g.world.as_ref().unwrap().folk.promises.len();
    let mut plan = act("plan", "", "", "");
    plan["words"] = "We'll be running a west-coast system".into();
    let mut role = act("promise", "role", "", "");
    role["words"] = "you'll get plenty of responsibility".into();
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![plan.clone(), role.clone()], vec![], false),
        "That suits me.",
        "We'll be running a west-coast system, so you'll get plenty of responsibility.",
    );
    let h = heard(&v);
    assert!(h.contains("a plan"), "{h}");
    assert!(!h.split("; ").any(|p| p.starts_with("a promise")), "{h}");
    assert_eq!(g.world.as_ref().unwrap().folk.promises.len(), promises, "nothing on his promise ledger");
    // Said as his word, the role is a promise beside the plan.
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![plan, role], vec![], false),
        "I'll hold you to that.",
        "We'll be running a west-coast system, and I promise you'll get plenty of responsibility.",
    );
    let h = heard(&v);
    assert!(h.split("; ").any(|p| p.starts_with("a promise")), "{h}");
}
