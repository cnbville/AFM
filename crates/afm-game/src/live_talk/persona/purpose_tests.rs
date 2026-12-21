//! The ear reads what a line is for (ear purpose items 1 to 15 and 20,
//! Cain 2026-12-20: "I'm motivating them that last season made me sick"):
//! a hard word said to rally lifts the room, a rally's question wants no
//! answer, encouragement is no promise without your word, a tease is a
//! laugh, and each kind has its own words.

use afm_engine::world::folk::persona::ear::{How, Item, Reading};
use afm_engine::world::folk::persona::gameday::group::ROOM;
use afm_engine::world::folk::persona::purpose::{self, Purpose};
use afm_engine::world::folk::persona::{Them, crowd};
use serde_json::{Value, json};

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, game, item_tag, ok, say, scene_of, talk, team_game, trust, voice};

fn ear(acts: Vec<Value>, hits: Vec<Value>, purpose: &str) -> Value {
    let v = json!({ "acts": acts, "hits": hits, "dodged": false, "not_talk": false, "purpose": purpose });
    afm_ai::fake::body(&v.to_string(), 1200, 120)
}

#[test]
fn a_hard_word_said_to_rally_fires_the_room_up() {
    let (mut g, f, ids) = team_game("purpose-rally", 8);
    let sid = ok(&mut g, "people_team_talk", json!({}))["scene"].as_u64().unwrap() as u32;
    ok(&mut g, "people_scene", json!({ "id": sid }));
    let before: Vec<f32> = ids.iter().map(|&id| trust(&g, id)).collect();
    // The ear heard a sting on the room, said to rally them, and a
    // question on their mood that wants no answer.
    let q = act("question", "", "Mood", "p0");
    f.push(EAR, Ok(ear(vec![q], vec![json!({"on": "p0", "item": "c0", "how": "stung"})], "rally")));
    f.push(VOICE, Ok(voice("Let's go, Coach.", "")));
    let v = say(&mut g, sid, "Last season made me sick. Do you want to feel like that again?");
    assert_eq!(v["state"], "done", "{v}");
    let heard = v["heard"].as_str().unwrap();
    assert!(heard.contains("a rally"), "{heard}");
    let w = g.world.as_ref().unwrap();
    let s = scene_of(&g, sid);
    let narrated: Vec<&str> = s.lines.iter().filter(|l| l.by == 0).map(|l| l.text.as_str()).collect();
    assert!(!narrated.iter().any(|l| l.contains("Good, Coach")), "a rally owes no answer: {narrated:?}");
    let t = &w.folk.live.persona.talks.last().unwrap().lines.last().unwrap().reading;
    assert_eq!(t.purpose, Some(Purpose::Rally));
    assert!(t.hits.iter().all(|h| h.how != How::Stung), "{:?}", t.hits);
    let after: Vec<f32> = ids.iter().map(|&id| trust(&g, id)).collect();
    let down = before.iter().zip(&after).filter(|(a, b)| b < a).count();
    assert!(down * 2 < ids.len(), "most of the room isn't hurt by a rally: {before:?} {after:?}");
}

/// One line to him in a fresh talk on the fake: his trust after it and
/// the promises booked.
fn one_line(name: &str, acts: Vec<Value>, how: &str, purpose: &str, words: &str) -> (f32, f32, usize, String) {
    let (mut g, f, him) = game(name, true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let pride = item_tag(&g, id, "his pride");
    let before = g.world.as_ref().unwrap().folk.promises.len();
    f.push(EAR, Ok(ear(acts, vec![json!({"on": "", "item": pride, "how": how})], purpose)));
    f.push(VOICE, Ok(voice("Yes sir. I'll show you.", "")));
    let t0 = trust(&g, him);
    let v = say(&mut g, id, words);
    assert_eq!(v["state"], "done", "{v}");
    let booked = g.world.as_ref().unwrap().folk.promises.len() - before;
    (t0, trust(&g, him), booked, v["heard"].as_str().unwrap_or_default().to_string())
}

#[test]
fn encouragement_is_no_promise_without_your_word() {
    let mut p = act("promise", "start", "none", "");
    p["when"] = json!("midseason");
    let line = "I know you're better than this. Keep stacking days and you'll start.";
    // The same sting on his pride, heard plainly and heard as a challenge
    // with belief behind it, on the same draw of his day.
    let (_, plain, _, _) = one_line("purpose-plain", vec![], "stung", "", line);
    let (_, belief, booked, heard) = one_line("purpose-belief", vec![p.clone()], "stung", "challenge", line);
    assert!(heard.contains("a challenge with belief"), "{heard}");
    assert_eq!(booked, 0, "encouragement books no promise");
    assert!(belief > plain, "belief behind it lands better than the sting: {plain} against {belief}");
    // Said as your word, it is one.
    let (_, _, booked, _) =
        one_line("purpose-word", vec![p], "respected", "challenge", "Keep it up and you start. You have my word.");
    assert_eq!(booked, 1, "your word is a promise");
}

#[test]
fn the_purpose_reshapes_the_hits_before_the_room_shares_them() {
    let (mut g, _, ids) = team_game("purpose-recast", 4);
    let sid = ok(&mut g, "people_team_talk", json!({}))["scene"].as_u64().unwrap() as u32;
    let w = g.world.as_ref().unwrap();
    let s = scene_of(&g, sid);
    let room = super::room_of(w, &s);
    let man = Them::Player(ids[0]);
    let hit = |on, item, how| afm_engine::world::folk::persona::ear::Hit { on, item, how };
    let read = |p: Purpose, hits| Reading { purpose: Some(p), hits, ..Reading::default() };
    // A dare: the doubt on the room is a dare.
    let r = purpose::recast(w, &room, "x", read(Purpose::Dare, vec![hit(ROOM, Item::Room, How::Doubted)]));
    assert_eq!(r.hits[0].how, How::Dared);
    // Honest gloom: candor, not a sting.
    let r = purpose::recast(w, &room, "x", read(Purpose::Gloom, vec![hit(ROOM, Item::Room, How::Stung)]));
    assert_eq!(r.hits[0].how, How::Candid);
    // A tease: a laugh, on him as one of the room, once.
    let r = purpose::recast(
        w,
        &room,
        "x",
        read(Purpose::Tease, vec![hit(man, Item::Pride, How::Insulted), hit(man, Item::Room, How::Reassured)]),
    );
    assert!(r.joke && r.hits.iter().filter(|h| h.how == How::Teased).count() == 1, "{:?}", r.hits);
    // Sincere praise isn't flattery.
    let r = purpose::recast(w, &room, "x", read(Purpose::Praise, vec![hit(ROOM, Item::Room, How::Flattered)]));
    assert_eq!(r.hits[0].how, How::Respected);
    // Comfort hurts nobody it's said to.
    let r = purpose::recast(w, &room, "x", read(Purpose::Console, vec![hit(ROOM, Item::Room, How::Stung)]));
    assert!(r.hits.is_empty(), "{:?}", r.hits);
    // Owning it spares the room and the staff you brought.
    let staff: Vec<usize> = crowd::staff(&room).collect();
    let mut hits = vec![hit(ROOM, Item::Room, How::Stung)];
    hits.extend(staff.iter().map(|&c| hit(Them::Coach(c), Item::Pride, How::Stung)));
    let r = purpose::recast(w, &room, "It's on the coaches.", read(Purpose::OwnIt, hits));
    assert!(
        r.hits.iter().all(|h| matches!(h.on, Them::Coach(c) if crowd::tied_to_old(w, c))),
        "only the old staff's men are hit: {:?}",
        r.hits
    );
    // A joke at his own expense, owning it and an apology go at no
    // listener, whatever aim the ear heard (EP2, item 16).
    use afm_engine::world::folk::persona::manner::{AIM, Manner};
    for p in [Purpose::Joke, Purpose::OwnIt, Purpose::Apologize] {
        let at = Reading {
            manner: Some(Manner::from_words("even", "clean", "man", "neutral", "tell")),
            ..read(p, Vec::new())
        };
        let r = purpose::recast(w, &room, "I know I'm not much to look at.", at);
        assert!(r.manner.unwrap().aim <= AIM[1].1, "{p:?}");
    }
    let tease = Reading {
        manner: Some(Manner::from_words("even", "clean", "man", "neutral", "tell")),
        ..read(Purpose::Tease, Vec::new())
    };
    assert_eq!(purpose::recast(w, &room, "x", tease).manner.unwrap().aim, AIM[2].1, "a tease is at him");
    // With no purpose, nothing changes.
    let plain = Reading { hits: vec![hit(ROOM, Item::Room, How::Stung)], ..Reading::default() };
    assert_eq!(purpose::recast(w, &room, "x", plain.clone()), plain);
}

#[test]
fn a_rallys_question_is_answered_as_it_was_asked() {
    let rally = Reading { purpose: Some(Purpose::Rally), ..Reading::default() };
    assert_eq!(crowd::calls("Do you want to feel like last November again?", &rally), Some(crowd::Call::No));
    assert_eq!(crowd::calls("Who in here wants to win?", &rally), Some(crowd::Call::Yes));
    assert_eq!(crowd::calls("How are we feeling?", &Reading::default()), Some(crowd::Call::Feeling));
}

#[test]
fn your_word_is_read_as_whole_words() {
    assert!(purpose::word_given("You have my word."));
    assert!(purpose::word_given("I promise you that."));
    assert!(purpose::word_given("It's a lock, son."));
    assert!(!purpose::word_given("See you in the locker room."));
    assert!(!purpose::word_given("Keep blocking like that and the job is yours."));
}

#[test]
fn the_ear_card_says_how_the_coach_talks() {
    let (mut g, _, him) = game("purpose-style", true);
    {
        let w = g.world.as_mut().unwrap();
        w.career.as_mut().unwrap().you.profile.manner = "firebreather".into();
    }
    let id = talk(&mut g, him, "role");
    let w = g.world.as_ref().unwrap();
    let s = scene_of(&g, id);
    let room = afm_engine::world::folk::persona::talk::channels::one_on_one(&s);
    let (c, _) = super::super::cards::ear(w, &s, &room, &super::parts(), "");
    let text = c.text("today");
    assert!(text.contains("How the coach talks: known by reputation: talks as a Firebreather"), "{text}");
}
