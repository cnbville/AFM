//! Talks that weigh what you say, lane WA5 (`docs/design/talk-arguments.md`):
//! everyone who is no player and no recruit. A coach knows his own side's
//! numbers and your record, so a true one argued for a want of his counts
//! and a made-up one is caught; your boss has only your word that other
//! schools have called you, so it rests on his trust, and a false one costs
//! you when he finds out.

use afm_engine::world::folk::cast::{self, CastRef};
use afm_engine::world::folk::claims::check::around::{self, FINDS_OUT};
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
pub(crate) fn argued(kind: &str, value: &str, want: &str) -> Value {
    json!({ "act": "claim", "topic": "Nothing", "about": "", "claim": kind, "value": value, "speaks_to": want,
        "deal": "none", "what": "", "when": "", "words": "" })
}

/// The first of his wants on the ear's card.
pub(crate) fn want_tag(g: &Game, sid: u32) -> String {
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
                assert!(card.contains("The coach argued \"your defense gave up 17 points a game\", for "), "{card}");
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

/// The ear can't know whether 17 a game is good, so its card says where the
/// numbers stand: the coordinator's own card, and the room's.
#[test]
fn the_ear_sees_where_the_numbers_stand() {
    let (mut g, _, _) = game("numbers", false);
    let (dc, _) = mcneil(&mut g, (10, 3), 216).expect("a defensive coordinator");
    let v = ok(&mut g, "people_sitdown", json!({ "coach": dc }));
    let sid = v["id"].as_u64().unwrap() as u32;
    let s = scene_of(&g, sid);
    let w = g.world.as_ref().unwrap();
    let (c, _) = cards::ear(w, &s, &super::room_of(w, &s), &super::parts_of(s.kind), "17 a game.");
    let team = Team::seat(w).unwrap().name(w);
    let line = c.numbers.first().expect("your team's season");
    assert!(
        line.starts_with(&team) && line.contains("10-3; scored 22.0 a game") && line.contains("gave up 16.6 a game")
    );
    let text = c.text("today");
    assert!(text.contains("The numbers as they stand, which the listener knows: "), "{text}");
    assert_eq!(cards::numbers(w, &s, None).first(), Some(line), "a room's card says the same");
}

/// Item 2 for your boss: that other schools have called you is something
/// only you know, so it rests on his trust, true or not. The false one is
/// kept, and he finds out.
#[test]
fn your_boss_takes_your_word_for_other_offers_and_a_false_one_is_kept() {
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
        // As the real reader keeps it, with no "me" left in it.
        let bare = around::read(w, &s, him, &stated("interest", "two other schools have called this week"));
        assert_eq!(bare, found);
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
    // Football talks: it is kept for the day he finds out, when it costs
    // what any lie found out does (`truth::check_lies`, `tests::live_core`).
    let w = g.world.as_ref().unwrap();
    let lies: Vec<_> = w.folk.live.lies.iter().filter(|l| Some(l.to) == him.promise_to()).collect();
    assert_eq!(lies.len(), 1, "{lies:?}");
    assert!(!lies[0].seen && lies[0].sees == w.today.add(FINDS_OUT), "{lies:?}");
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

/// The same on the real model: a true and a false number argued to your
/// defensive coordinator, a true record to him, and your word to your boss
/// that other schools have called. Run with
/// `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 cargo test -p afm-game --lib real_staff_and_boss_weigh_a_point -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_staff_and_boss_weigh_a_point() {
    use afm_ai::{Failure, Key, Model, Real, Reply, Request};
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    /// The real model, with the claims its ear read printed.
    struct Shown(Real);
    impl Model for Shown {
        fn call(&self, req: &Request) -> Result<Reply, Failure> {
            if req.label == EAR && std::env::var("AFM_REPLAY_CARD").is_ok() {
                println!("{}", req.user);
            }
            let r = self.0.call(req);
            if let (true, Ok(x)) = (req.label == EAR, &r) {
                let read: Value = serde_json::from_str(&x.text).unwrap_or_default();
                for a in read["acts"].as_array().into_iter().flatten() {
                    println!(
                        "  ear: {} {} {:?} about {} for {}",
                        a["act"], a["claim"], a["value"], a["about"], a["speaks_to"]
                    );
                }
            }
            r
        }
    }
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let real = Real::new(Key::parse(&raw).expect("an Anthropic key")).with_timeout(Duration::from_secs(90));
    let proxy = std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1");
    let real = Arc::new(Shown(if proxy { real.with_proxy_from_env() } else { real }));
    let lines = [
        ("dc", "Your defense gives up 17 points a game. You've earned your place here, and I want you to stay."),
        ("dc", "Your defense gives up 9 points a game. You've earned your place here, and I want you to stay."),
        ("dc", "This team went 10-3 last year with you running the defense. You can win here with me."),
        (
            "boss",
            "Two other schools have called me this week. I want to win here, but I need to know you're behind me.",
        ),
        ("boss", "We went 10-3 last year. Give me your backing and we'll win more than that."),
    ];
    for (n, (who, line)) in lines.into_iter().enumerate() {
        let (mut g, _, _) = game(&format!("real-wa5-{n}"), false);
        let (dc, _) = mcneil(&mut g, (10, 3), 216).expect("a defensive coordinator");
        let him = if who == "dc" {
            Them::Coach(dc)
        } else {
            let w = g.world.as_ref().unwrap();
            let team = Team::seat(w).unwrap();
            office::cast_them(w, CastRef::new(team, cast::boss_role(team), 0))
        };
        let at = match him {
            Them::Cast(r, _) => json!({ "cast": r.token() }),
            _ => json!({ "coach": dc }),
        };
        g.ai.use_real_for_tests(real.clone());
        let sid = ok(&mut g, "people_sitdown", at)["id"].as_u64().unwrap() as u32;
        ok(&mut g, "people_scene", json!({ "id": sid }));
        let before = trust_of(g.world.as_ref().unwrap(), him);
        let t = ok(&mut g, "people_say", json!({ "id": sid, "text": line }))["ticket"].as_u64().unwrap();
        let start = Instant::now();
        let v = loop {
            let v = ok(&mut g, "ai_poll", json!({ "ticket": t }));
            if v["state"] != "wait" || start.elapsed() > Duration::from_secs(120) {
                break v;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        let said = scene_of(&g, sid).lines.last().map(|x| x.text.clone()).unwrap_or_default();
        let after = trust_of(g.world.as_ref().unwrap(), him);
        println!(
            "\n[{who}] COACH: {line}\nHIM:   {said}\nheard: {} ({}) trust {:+.4}",
            v["heard"],
            v["state"],
            after - before
        );
    }
}
