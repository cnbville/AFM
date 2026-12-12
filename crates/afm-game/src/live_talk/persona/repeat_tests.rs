//! A promise said again (2026-12-12, Hayden Sowder II's transfer call: "I
//! can promise you, you'll be starting" a second time read as "a question"
//! alone): to a recruit, to your player and on a fact, it is the promise he
//! holds, "Heard as" says so and nothing new is logged.

use afm_engine::world::background::Decider;
use afm_engine::world::folk::pledge;
use afm_engine::world::folk::scene::Kind;
use serde_json::{Value, json};

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, say, talk, voice};

fn heard(v: &Value) -> String {
    v["heard"].as_str().unwrap_or_default().to_string()
}

#[test]
fn a_promise_said_again_to_a_recruit_is_one_youve_already_made() {
    use super::recruit_tests as r;
    let (mut g, f, sid, i, _, mine) = r::recruit_talk("repeat", Kind::RecruitCall, Decider::Himself);
    let p = || r::ear(vec![r::act("promise", "early_chance", "", "")], vec![]);
    r::say(&mut g, &f, sid, "You'll get your shot on the field as a freshman.", p());
    assert_eq!(pledge::on_case(g.world.as_ref().unwrap(), i, mine), Some(pledge::Kind::Early));
    let v = r::say(&mut g, &f, sid, "I promise you, you'll get your shot early. How does that sound?", p());
    assert!(heard(&v).contains("a promise you've already made: an early chance to play"), "{v}");
    assert_eq!(pledge::on_case(g.world.as_ref().unwrap(), i, mine), Some(pledge::Kind::Early));
    let card = f.asked().into_iter().rev().find(|x| x.label == VOICE).map(|x| x.user).unwrap_or_default();
    assert!(card.contains("again: he made you that promise already"), "{card}");
    // Another kind on top of it: the game can't hold you to it, and says why.
    let v = r::say(&mut g, &f, sid, "And you'll start.", r::ear(vec![r::act("promise", "start", "", "")], vec![]));
    assert!(heard(&v).contains("can't hold you to (he holds your promise of an early chance to play)"), "{v}");
}

#[test]
fn a_promise_said_again_to_your_player_is_the_one_he_holds() {
    let (mut g, f, him) = game("repeat-own", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    f.push(EAR, Ok(ear(vec![act("promise", "start", "none", "")], vec![], false)));
    f.push(VOICE, Ok(voice("We'll see.", "")));
    say(&mut g, id, "You'll start.");
    let (n, made) = {
        let w = g.world.as_ref().unwrap();
        (w.folk.promises.len(), w.folk.promises.last().unwrap().made)
    };
    f.push(EAR, Ok(ear(vec![act("promise", "start", "none", "")], vec![], false)));
    f.push(VOICE, Ok(voice("You said that.", "")));
    let v = say(&mut g, id, "I promise you, you'll be starting.");
    assert!(heard(&v).contains("a promise you've already made"), "{v}");
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.folk.promises.len(), n, "nothing new logged");
    assert_eq!(w.folk.promises.last().unwrap().made, made, "its day stands");
    let card = f.asked().into_iter().rev().find(|x| x.label == VOICE).map(|x| x.user).unwrap_or_default();
    assert!(card.contains("You've told him that before"), "{card}");
}

#[test]
fn a_promise_on_a_fact_said_again_is_not_a_second_one() {
    let (mut g, f, him) = game("repeat-fact", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let fact = || {
        let mut a = act("promise", "fact", "none", "");
        a["fact"] = json!({ "key": "signings", "arg": "", "mark": "at_most", "number": 0.0, "times": false,
            "seasons": 0, "side": "none", "written": false, "missing": "" });
        a
    };
    f.push(EAR, Ok(ear(vec![fact()], vec![], false)));
    f.push(VOICE, Ok(voice("Good.", "")));
    say(&mut g, id, "We won't sign anybody else at your spot. You have my word.");
    let n = g.world.as_ref().unwrap().folk.promises.len();
    f.push(EAR, Ok(ear(vec![fact()], vec![], false)));
    f.push(VOICE, Ok(voice("I heard you.", "")));
    let v = say(&mut g, id, "Nobody else at your spot, I promise.");
    assert!(heard(&v).contains("a promise you've already made"), "{v}");
    assert_eq!(g.world.as_ref().unwrap().folk.promises.len(), n, "one promise, not two");
}
