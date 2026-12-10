//! Promises in your own words in a typed talk (custom promises lane PW2):
//! the ear reads a promise none of the kinds names onto one fact of the
//! catalogue, the game checks it and makes it on the parts machine, and a
//! promise on a fact the world doesn't keep stays a talking point that
//! "Heard as" names and the missing facts list counts.

use afm_engine::world::folk::Team;
use afm_engine::world::folk::parts::Fact;
use afm_engine::world::folk::parts::catalogue::staff;
use afm_engine::world::folk::talks::{PromiseKind, PromiseTo};
use serde_json::{Value, json};

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, ok, say, scene_of, talk, voice};

/// A promise act on one fact.
fn fact(key: &str, arg: &str, mark: &str, number: Option<f32>, missing: &str) -> Value {
    let mut a = act("promise", "fact", "none", "");
    a["fact"] = json!({ "key": key, "arg": arg, "mark": mark, "number": number, "times": false,
        "seasons": 0, "side": "none", "written": false, "missing": missing });
    a
}

#[test]
fn a_promise_on_a_fact_the_world_doesnt_keep_is_a_talking_point_on_the_list() {
    let (mut g, f, him) = game("nofact", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let before = g.world.as_ref().unwrap().folk.promises.len();
    for _ in 0..2 {
        f.push(EAR, Ok(ear(vec![fact("no_fact", "", "is", None, "His jersey number.")], vec![], false)));
        f.push(VOICE, Ok(voice("Number one. I like that.", "")));
        let v = say(&mut g, id, "You'll wear number one next year, I promise.");
        assert_eq!(v["state"], "done", "{v}");
        let heard = v["heard"].as_str().unwrap_or_default();
        assert!(heard.contains("the game doesn't keep his jersey number"), "{heard}");
    }
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.folk.promises.len(), before, "nothing to hold you to: no promise");
    let m = ok(&mut g, "people_promise_missing", json!({}));
    assert_eq!(m["missing"][0]["label"], "his jersey number", "{m}");
    assert_eq!(m["missing"][0]["count"], 2, "{m}");
}

#[test]
fn a_promise_on_a_fact_is_made_on_the_parts_machine() {
    let (mut g, f, him) = game("signings", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    f.push(EAR, Ok(ear(vec![fact("signings", "", "at_most", Some(0.0), "")], vec![], false)));
    f.push(VOICE, Ok(voice("Good. That's what I needed to hear.", "")));
    let line = "We won't sign anybody else at your spot. You have my word.";
    let v = say(&mut g, id, line);
    assert_eq!(v["state"], "done", "{v}");
    let w = g.world.as_ref().unwrap();
    let p = w.folk.promises.last().unwrap();
    assert_eq!((p.to, p.kind), (PromiseTo::Player(him), PromiseKind::Parts));
    let s = p.shape.as_deref().unwrap();
    assert_eq!(s.parts[0].fact, Fact::Signings);
    let i = afm_engine::world::folk::person(w, him).unwrap();
    assert_eq!(s.parts[0].arg, w.people[i].player.position as u16, "no position named: his");
    assert_eq!((s.parts[0].mark as u8, s.parts[0].n), (3, 0.0), "at most none");
    assert_eq!(s.words, line, "your own words kept beside it");
    assert!(p.belief > 0.0, "he heard it");
    assert!(
        scene_of(&g, id).outcome.iter().any(|x| x.contains("You gave your word")),
        "{:?}",
        scene_of(&g, id).outcome
    );
}

#[test]
fn a_coach_named_by_his_job_is_the_one_in_it_or_heard_as_why_not() {
    let (mut g, f, him) = game("coachjob", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let w = g.world.as_ref().unwrap();
    let oc = staff(w, Team::seat(w).unwrap())
        .into_iter()
        .find(|x| x.1 == afm_engine::world::coach::Role::OffensiveCoordinator)
        .map(|x| x.0);
    let before = w.folk.promises.len();
    let mut a = fact("coach_job", "oc", "is", None, "");
    a["fact"]["seasons"] = json!(2);
    f.push(EAR, Ok(ear(vec![a], vec![], false)));
    f.push(VOICE, Ok(voice("Alright.", "")));
    let v = say(&mut g, id, "Our OC isn't going anywhere for the next three years.");
    let w = g.world.as_ref().unwrap();
    match oc {
        Some(k) => {
            let p = w.folk.promises.last().unwrap();
            let part = &p.shape.as_deref().unwrap().parts[0];
            assert_eq!(
                (part.fact, part.about),
                (Fact::CoachJob, afm_engine::world::folk::parts::About::Coach(k as u32))
            );
            assert!(part.day > w.today.add(365 * 2), "through the season two from now");
        }
        None => {
            assert_eq!(w.folk.promises.len(), before);
            let heard = v["heard"].as_str().unwrap_or_default();
            assert!(heard.contains("you have no offensive coordinator on your staff"), "{heard}");
        }
    }
}

#[test]
fn a_fact_that_doesnt_fit_your_seat_is_heard_as_why() {
    let (mut g, f, him) = game("nofit", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let before = g.world.as_ref().unwrap().folk.promises.len();
    f.push(EAR, Ok(ear(vec![fact("club", "", "is", None, "")], vec![], false)));
    f.push(VOICE, Ok(voice("Okay.", "")));
    let v = say(&mut g, id, "We'll never trade you.");
    let heard = v["heard"].as_str().unwrap_or_default();
    assert!(heard.contains("you won't trade him isn't something you can promise him"), "{heard}");
    assert_eq!(g.world.as_ref().unwrap().folk.promises.len(), before);
    assert!(ok(&mut g, "people_promise_missing", json!({}))["missing"].as_array().unwrap().is_empty(), "a kept fact");
}

#[test]
fn vague_words_are_a_promise_of_care() {
    let (mut g, f, him) = game("care", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    f.push(EAR, Ok(ear(vec![fact("care", "", "is", None, "")], vec![], false)));
    f.push(VOICE, Ok(voice("Thanks, Coach.", "")));
    assert_eq!(say(&mut g, id, "We're going to take care of you here.")["state"], "done");
    let p = g.world.as_ref().unwrap().folk.promises.last().unwrap();
    assert_eq!(p.kind, PromiseKind::Parts);
    assert!(p.shape.as_deref().unwrap().care);
}
