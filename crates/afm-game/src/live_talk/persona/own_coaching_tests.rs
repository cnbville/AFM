//! Talk direction lane TD6 (item 14, agreed by Cain 2026-12-10): a coach
//! knows his own coaching. Asked "What do you feel like your weakest point
//! is?" in Cain's interview, Kentucky's receivers coach said "Truthfully,
//! I don't know yet": the ear reads the question as his character (or, once
//! in the replays, his football), and the game's answer for a coach was "He
//! doesn't know".

use afm_engine::world::coach::Role;
use afm_engine::world::folk::persona::makeup;
use afm_engine::world::folk::persona::talk::own_coaching;
use afm_engine::world::folk::{Team, staffing};
use serde_json::json;

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, finish, game, ok, talk, voice};
use crate::Game;

/// A position coach at another college who has never run a side of the
/// ball, as Finley, interviewing for offensive coordinator: (the talk's
/// id, the coach).
fn interview(g: &mut Game) -> (u32, usize) {
    let w = g.world.as_mut().unwrap();
    let team = Team::seat(w).unwrap();
    let ran = |r: Role| !matches!(r, Role::PositionCoach(_));
    let c = (0..w.coaches.len())
        .find(|&c| {
            matches!(makeup::coach_team(w, c), Some(t @ Team::College(_)) if t != team)
                && w.coaches[c].job.is_some_and(|j| matches!(j.role, Role::PositionCoach(_)))
                && !w.coaches[c].history.iter().any(|s| ran(s.role))
        })
        .expect("a position coach at another college");
    let id = staffing::start_interview(w, c, Role::OffensiveCoordinator).unwrap();
    ok(g, "people_scene", json!({ "id": id }));
    (id, c)
}

fn last(f: &afm_ai::Fake, label: &str) -> String {
    f.asked().into_iter().rev().find(|r| r.label == label).map(|r| r.user).unwrap_or_default()
}

/// One line on the fakes, read as a question on `topic`.
fn ask(g: &mut Game, f: &afm_ai::Fake, id: u32, topic: &str, said: &str, text: &str) {
    f.push(EAR, Ok(ear(vec![act("question", "", topic, "")], vec![], false)));
    f.push(VOICE, Ok(voice(said, "")));
    let t = ok(g, "people_say", json!({ "id": id, "text": text }))["ticket"].as_u64().unwrap();
    assert_eq!(finish(g, t)["state"], "done");
}

#[test]
fn asked_his_weakest_point_a_candidate_answers_from_his_own_coaching() {
    let (mut g, f, _) = game("td6-weakest", true);
    let f = f.unwrap();
    let (id, c) = interview(&mut g);
    ask(
        &mut g,
        &f,
        id,
        "Character",
        "Calling a game. I haven't done it yet, Coach.",
        "I watched your film, and i'm curious. What do you feel like your weakest point is ?",
    );
    let card = last(&f, VOICE);
    // The game's answer is his own coaching, never "He doesn't know".
    assert!(!card.contains("- He doesn't know."), "{card}");
    assert!(card.contains("- His strengths as a coach: "), "{card}");
    assert!(card.contains("- His weak spot as a coach: "), "{card}");
    assert!(card.contains("- He has never been a coordinator"), "{card}");
    // And his own read is on his card, against the job he's up for.
    assert!(card.contains("Your own coaching, as you see it"), "{card}");
    assert!(card.contains("against the offensive coordinators at FBS programs"), "{card}");
    // Under his answer, your staff's read of each thing he named.
    let w = g.world.as_ref().unwrap();
    let name = w.coaches[c].name.clone();
    let said = own_coaching::read(w, c).unwrap().said();
    let v = ok(&mut g, "people_scene", json!({ "id": id }));
    let note = v["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| l["text"].as_str())
        .find(|t| t.starts_with(&format!("Your staff's read of what {name} told you: ")))
        .unwrap_or_else(|| panic!("the note under his answer: {v}"))
        .to_string();
    for f in said {
        assert!(note.contains(&own_coaching::facet_words(f)), "{note}");
    }
    // Asked his best next, the same read isn't said again.
    ask(&mut g, &f, id, "Character", "Teaching receivers.", "And what are you best at?");
    let v = ok(&mut g, "people_scene", json!({ "id": id }));
    let notes = v["lines"].as_array().unwrap().iter().filter_map(|l| l["text"].as_str()).filter(|t| *t == note).count();
    assert_eq!(notes, 1, "{v}");
}

#[test]
fn read_as_football_the_question_still_gets_his_own_coaching() {
    // The real ear read Cain's line as his football in two of seven replays
    // (the TD6 replays): in an interview his football is his coaching.
    let (mut g, f, _) = game("td6-football", true);
    let f = f.unwrap();
    let (id, _) = interview(&mut g);
    ask(
        &mut g,
        &f,
        id,
        "Football",
        "I've never called a game, Coach.",
        "I watched your film, and i'm curious. What do you feel like your weakest point is ?",
    );
    let card = last(&f, VOICE);
    assert!(!card.contains("- He doesn't know."), "{card}");
    assert!(card.contains("- His strengths as a coach: "), "{card}");
    assert!(card.contains("- His weak spot as a coach: "), "{card}");
    assert!(card.contains("- He has never been a coordinator"), "{card}");
}

#[test]
fn a_players_card_carries_no_coaching_of_his_own() {
    let (mut g, f, him) = game("td6-player", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    ask(&mut g, &f, id, "Character", "I work hard, Coach.", "What do you think your weakest point is?");
    let card = last(&f, VOICE);
    assert!(!card.contains("Your own coaching, as you see it"), "{card}");
    assert!(!card.contains("His strengths as a coach"), "{card}");
}
