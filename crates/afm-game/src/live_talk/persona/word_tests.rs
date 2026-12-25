//! His word on his own work (Cain 2026-12-25, a hurt running back who said
//! "he'll make it happen": "so how can i trust that he actually does it"),
//! on Cain's own two lines: the first holds nobody, the second starts real
//! sessions and hangs the coach's side on them.

use afm_engine::attributes::Attr;
use afm_engine::training::word::On;
use afm_engine::world::folk::person;
use serde_json::Value;

use super::super::ear::{EAR, condition};
use super::super::voice::VOICE;
use super::tests::{act, ear, game, say, talk, voice};

#[test]
fn his_own_work_is_a_condition_of_its_own() {
    for w in [
        "if you promise to work on that tirelessly and i see that progress",
        "if his upper body gets stronger",
        "if you put in the work on your own",
    ] {
        assert_eq!(condition(w), "work", "{w}");
    }
    assert_eq!(condition("if you show me in practice"), "practice");
    assert_eq!(condition("if you get to 225 pounds"), "body");
}

#[test]
fn a_yes_to_his_own_work_starts_real_sessions() {
    let (mut g, f, him) = game("own-word", true);
    let f = f.unwrap();
    {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        w.people[i].trust = 0.8;
    }
    let id = talk(&mut g, him, "role");
    let mut said = |asks: &str, text: &str| -> Value {
        let mut a = act("request", "own_work", "", "");
        a["words"] = asks.into();
        f.push(EAR, Ok(ear(vec![a], vec![], false)));
        f.push(VOICE, Ok(voice("Yes sir.", "")));
        say(&mut g, id, text)
    };
    let v = said("promise me one thing", "I got big plans for you, but only if you can promise me one thing.");
    assert!(v.to_string().contains("haven't told him to what"), "{v}");
    let v = said("work on your upper body tirelessly", "Promise me you'll work on your upper body tirelessly.");
    assert!(v.to_string().contains("He gave you his word to lift for his upper body on his own"), "{v}");
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.words.len(), 1);
    assert_eq!(w.training.words[0].on, On::Skill(Attr::Strength));
    let i = person(w, him).unwrap();
    let page = crate::lane_training::word::tab(w, i);
    assert_eq!(page["list"][0]["state"], "Just started", "{page}");
}
