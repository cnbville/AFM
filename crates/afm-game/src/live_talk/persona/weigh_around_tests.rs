//! Talks that weigh what you say, lane WA5 (`docs/design/talk-arguments.md`):
//! everyone who is no player and no recruit. A coach knows his own side's
//! numbers and your record, so a true one argued for a want of his counts
//! and a made-up one is caught; your boss has only your word that other
//! schools have called you, so it rests on his trust, and a false one costs
//! you when he finds out.

use afm_engine::calendar::Date;
use afm_engine::world::folk::cast::{self, CastRef};
use afm_engine::world::folk::claims::check::around::{self, FINDS_OUT};
use afm_engine::world::folk::claims::truth::check_lies;
use afm_engine::world::folk::claims::{Stated, Truth};
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::office::{self, CAP_UP};
use afm_engine::world::folk::persona::talk::trust_of;
use afm_engine::world::folk::{Team, persona};
use serde_json::{Value, json};

use super::super::{cards, ear::EAR, voice::VOICE};
use super::leverage_tests::mcneil;
use super::tests::{ear, game, ok, say, scene_of, voice};
use crate::Game;

/// A claim on the ear's form, said for one of his wants (item 1).
pub(super) fn argued(kind: &str, value: &str, want: &str) -> Value {
    json!({ "act": "claim", "topic": "Nothing", "about": "", "claim": kind, "value": value, "speaks_to": want,
        "deal": "none", "what": "", "when": "", "words": "" })
}

/// The first of his wants on the ear's card.
pub(super) fn want_tag(g: &Game, sid: u32) -> String {
    let w = g.world.as_ref().unwrap();
    let s = scene_of(g, sid);
    let room = super::room_of(w, &s);
    let (c, _) = cards::ear(w, &s, &room, &super::parts_of(s.kind), "");
    let want = c.items.iter().find(|i| i.text.starts_with("what he wants") || i.text.starts_with("what she wants"));
    want.map(|i| i.tag.clone()).unwrap_or_else(|| panic!("{:?}", c.items))
}

fn stated(kind: &str, value: &str) -> Stated {
    Stated { kind: kind.into(), value: value.into(), ..Default::default() }
}

/// Items 2, 3 and 5 for your staff: the same warm words, alone, with a
/// number of his own defense he knows is right, and with one he knows is
/// wrong.
#[test]
fn a_true_number_counts_with_your_coach_and_a_made_up_one_is_caught() {
    let mut lifts = Vec::new();
    for arm in ["words", "true", "lie"] {
        let (mut g, f, _) = game(&format!("wa5-staff-{arm}"), true);
        let f = f.unwrap();
        let (dc, _) = mcneil(&mut g, (10, 3), 216).expect("a defensive coordinator");
        let him = Them::Coach(dc);
        let sid = ok(&mut g, "people_sitdown", json!({ "coach": dc }))["id"].as_u64().unwrap() as u32;
        ok(&mut g, "people_scene", json!({ "id": sid }));
        let want = want_tag(&g, sid);
        let acts = match arm {
            "words" => vec![],
            "true" => vec![argued("stat", "your defense gave up 17 points a game", &want)],
            _ => vec![argued("stat", "your defense gave up 9 points a game", &want)],
        };
        f.push(EAR, Ok(ear(acts, vec![json!({"on": "", "item": want, "how": "reassured"})], false)));
        f.push(VOICE, Ok(voice("Appreciate that, Coach.", "")));
        let before = trust_of(g.world.as_ref().unwrap(), him);
        let v = say(&mut g, sid, "What your defense did last year is why you'll have your pick of jobs.");
        assert_eq!(v["state"], "done", "{v}");
        lifts.push(trust_of(g.world.as_ref().unwrap(), him) - before);
        let heard = v["heard"].as_str().unwrap_or_default().to_string();
        let card = super::n7_tests::last_cards(&f).1;
        match arm {
            "words" => assert!(!card.contains("The coach argued"), "{card}"),
            "true" => {
                assert!(heard.contains("a true argument he knows"), "{heard}");
                assert!(
                    card.contains("The coach argued \"your defense gave up 17 points a game\", for your"),
                    "{card}"
                );
                assert!(card.contains("True, and you know it"), "{card}");
            }
            _ => {
                assert!(heard.contains("a claim he knows is false"), "{heard}");
                assert!(card.contains("That isn't so, and you know it"), "{card}");
            }
        }
    }
    assert!(lifts[1] > lifts[0], "a true number counts more than the words alone: {lifts:?}");
    assert!(lifts[1] <= CAP_UP + 1e-5, "inside the line's cap: {lifts:?}");
    assert!(lifts[2] < 0.0, "a number he knows is wrong costs trust: {lifts:?}");
}

/// Item 2 for your boss: that other schools have called you is something
/// only you know, so it rests on his trust, true or not. The false one is
/// kept, and he finds out.
#[test]
fn your_boss_takes_your_word_for_other_offers_and_finds_out() {
    let (mut g, f, _) = game("wa5-boss", true);
    let f = f.unwrap();
    let him = {
        let w = g.world.as_ref().unwrap();
        let team = Team::seat(w).unwrap();
        office::cast_them(w, CastRef::new(team, cast::boss_role(team), 0))
    };
    let Them::Cast(r, _) = him else { panic!("your boss") };
    let sid = ok(&mut g, "people_sitdown", json!({ "cast": r.token() }))["id"].as_u64().unwrap() as u32;
    ok(&mut g, "people_scene", json!({ "id": sid }));
    {
        let w = g.world.as_ref().unwrap();
        assert!(w.career.as_ref().unwrap().market.offers.is_empty(), "nobody has called you");
        let s = scene_of(&g, sid);
        let found = around::read(w, &s, him, &stated("interest", "two other schools have called me"));
        assert_eq!((found.truth, found.knows), (Truth::False, false));
    }
    let want = want_tag(&g, sid);
    f.push(EAR, Ok(ear(vec![argued("interest", "two other schools have called me", &want)], vec![], false)));
    f.push(VOICE, Ok(voice("I hear you, Coach.", "")));
    let before = trust_of(g.world.as_ref().unwrap(), him);
    let v = say(&mut g, sid, "Two other schools have called me. I want to do this here.");
    assert_eq!(v["state"], "done", "{v}");
    let after = trust_of(g.world.as_ref().unwrap(), him);
    assert!(after >= before, "he doesn't know it's false: {before} to {after}");
    assert!(after - before <= CAP_UP * before + 1e-5, "no more than his trust in you carries: {before} to {after}");
    let card = super::n7_tests::last_cards(&f).1;
    assert!(card.contains("You can't check that yourself, so it rests on your trust in him"), "{card}");
    // Football talks: he finds out, and it costs what a broken word does.
    let w = g.world.as_mut().unwrap();
    let lies: Vec<_> = w.folk.live.lies.iter().filter(|l| Some(l.to) == him.promise_to()).collect();
    assert_eq!(lies.len(), 1, "{lies:?}");
    let day = Date(w.today.0 + FINDS_OUT);
    w.today = day;
    check_lies(w, day);
    assert!(trust_of(w, him) < before, "found out: {before} to {}", trust_of(w, him));
}

/// What each of them can check, as the game checks it: the public record
/// anyone in football knows; a man's own team is his when you say "your";
/// a record that isn't said whose and is true of neither is unknown, never
/// a lie he caught on a guess.
#[test]
fn what_he_can_check_is_where_he_stands() {
    let (mut g, _, _) = game("wa5-check", false);
    let (dc, _) = mcneil(&mut g, (10, 3), 216).expect("a defensive coordinator");
    let v = ok(&mut g, "people_sitdown", json!({ "coach": dc }));
    let sid = v["id"].as_u64().unwrap() as u32;
    let s = scene_of(&g, sid);
    let w = g.world.as_ref().unwrap();
    let him = Them::Coach(dc);
    let t = |kind: &str, v: &str| around::read(w, &s, him, &stated(kind, v)).truth;
    // 13 games, 286 scored, 216 given up.
    assert_eq!(t("stat", "our offense scored 22 a game"), Truth::True);
    assert_eq!(t("stat", "our offense scored 31 points a game"), Truth::False);
    // A number of his own side that names none.
    assert_eq!(t("stat", "17 points a game"), Truth::True);
    assert_eq!(
        t("stat", "you gave up 216 points last season"),
        t("stat", "your defense allowed 216 points last season")
    );
    assert_eq!(t("stat", "we ran a better meeting"), Truth::Unknown);
    // A coach at another school: "your" is his program's.
    let seat = Team::seat(w).unwrap();
    let other = (0..w.coaches.len()).find(|&c| persona::makeup::coach_team(w, c).is_some_and(|x| x != seat));
    let Some(c) = other else { return };
    let o = |v: &str| around::read(w, &s, Them::Coach(c), &stated("stat", v)).truth;
    assert_eq!(o("our offense scored 22 points a game"), Truth::True);
    assert_eq!(o("the offense scored 61 points a game"), Truth::Unknown);
}
