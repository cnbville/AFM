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
use super::tests::{act, ear, game, ok, say, talk, voice};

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

/// A yes to class and to a tutor, read by the ear: two words of his, each on
/// his sheet.
#[test]
fn a_yes_to_class_and_a_tutor_are_his_word() {
    let (mut g, f, him) = game("class-word", true);
    let f = f.unwrap();
    let college = {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        w.people[i].trust = 0.8;
        w.people[i].stage == afm_engine::world::Stage::College
    };
    assert!(college);
    let id = talk(&mut g, him, "role");
    let class = act("request", "class", "", "");
    let mut tutor = act("request", "own_work", "", "");
    tutor["words"] = "see the tutor twice a week".into();
    f.push(EAR, Ok(ear(vec![class, tutor], vec![], false)));
    f.push(VOICE, Ok(voice("Yes sir.", "")));
    let v = say(&mut g, id, "I need you in class every day, and you see the tutor twice a week.").to_string();
    assert!(v.contains("He gave you his word to go to class"), "{v}");
    assert!(v.contains("He gave you his word to see a tutor for his classes"), "{v}");
    assert!(!v.contains("holds him to it"), "{v}");
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.words.iter().map(|x| x.on).collect::<Vec<_>>(), [On::Class, On::Tutor]);
    let page = crate::lane_training::word::tab(w, person(w, him).unwrap());
    assert!(page["list"][0]["first"].as_str().unwrap().contains("first full week of class"), "{page}");
}

/// A yes to special teams and to playing hurt, read by the ear: two words of
/// his on his sheet; camp is no choice of a college man's, and you are told.
#[test]
fn a_yes_to_the_units_and_to_playing_hurt_are_his_word() {
    let (mut g, f, him) = game("field-word", true);
    let f = f.unwrap();
    {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        w.people[i].trust = 1.0;
        w.people[i].stage = afm_engine::world::Stage::College;
        let p = &mut w.people[i].player;
        afm_engine::athlete::set_position(p, afm_engine::positions::Position::RB);
        p.attributes.set(Attr::Toughness, 85.0);
        p.personality.competitiveness = 16.0;
        p.personality.traits.set(afm_engine::player::Trait::Greed, 3.0);
    }
    let id = talk(&mut g, him, "role");
    let acts = ["special_teams", "play_hurt", "report"].map(|x| act("request", x, "", ""));
    f.push(EAR, Ok(ear(acts.to_vec(), vec![], false)));
    f.push(VOICE, Ok(voice("Yes sir.", "")));
    let line = "I want you on special teams, playing through it when you're banged up, and at camp on time.";
    let v = say(&mut g, id, line).to_string();
    assert!(!v.contains("talk_confirm"), "his word needs no click of yours: {v}");
    assert!(v.contains("He gave you his word to play special teams"), "{v}");
    assert!(v.contains("He gave you his word to play hurt"), "{v}");
    assert!(v.contains("camp isn't a choice at this level"), "{v}");
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.words.iter().map(|x| x.on).collect::<Vec<_>>(), [On::Units, On::Hurt]);
    let page = crate::lane_training::word::tab(w, person(w, him).unwrap());
    assert!(page["list"][0]["first"].as_str().unwrap().contains("first game week"), "{page}");
    assert_eq!(page["list"][0]["state"], "Not started yet", "{page}");
}

/// On the ear and the voice your side of it is an offer: once you make it,
/// more snaps than he plays now hang on the work he promised.
#[test]
fn an_offer_of_more_snaps_hangs_on_his_work() {
    use afm_engine::world::folk::{promise, talks::PromiseTo};
    let (mut g, f, him) = game("own-word-offer", true);
    let f = f.unwrap();
    let now = {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        w.people[i].trust = 0.8;
        promise::share_now(w, i) as f32
    };
    let id = talk(&mut g, him, "role");
    let mut offer = act("offer", "", "", "");
    offer["deal"] = "Promise".into();
    offer["words"] = "if you work on that and I see progress, I'll get you more snaps".into();
    let mut ask = act("request", "own_work", "", "");
    ask["words"] = "work on your upper body tirelessly".into();
    f.push(EAR, Ok(ear(vec![offer, ask], vec![], false)));
    f.push(VOICE, Ok(voice("Yes sir, I'll be in there.", "")));
    let line = "Work on your upper body tirelessly. If you work on that and I see progress, I'll get you more snaps.";
    let v = say(&mut g, id, line);
    let c = v["confirm"].as_array().and_then(|c| c.first()).cloned().unwrap_or_else(|| panic!("a card: {v}"));
    assert_eq!(c["cmd"], "talk_confirm");
    let mut args = c["args"].clone();
    args["yes"] = true.into();
    ok(&mut g, "talk_confirm", args);
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.words.len(), 1, "one word, not two");
    let p = w.folk.promises.iter().find(|p| p.to == PromiseTo::Player(him)).expect("on the ledger");
    let u = p.terms.usage.expect("a share");
    assert!(u.share && !u.most && u.n > now, "{now}: {u:?}");
    assert_eq!(p.terms.cond, promise::Cond::Work, "{}", p.words());
    assert_eq!(afm_engine::training::word::stakes(w, him).len(), 1);
}
