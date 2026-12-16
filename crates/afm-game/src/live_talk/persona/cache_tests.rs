//! The live talk card is cached (2026-12-16): the parts of his card that
//! stay the same from line to line come first, then the talk so far a line
//! to a block, then this turn's parts. A test of a talk on the fake: every
//! line's card starts with the last line's card up to its last cached
//! block, byte for byte, so the API reads all of it from the cache; what
//! you offered and promised mid-talk still reaches him, in the talk so far
//! and in this turn's parts; and the text sent is the card's whole text.

use afm_ai::{Fake, Request};
use afm_engine::world::background::Decider;
use afm_engine::world::folk::scene::Kind;
use serde_json::json;

use super::super::voice::VOICE;
use super::recruit_tests::{act, ear, recruit_talk, say};
use super::tests as pt;

/// The voice calls asked so far.
fn voices(f: &Fake) -> Vec<Request> {
    f.asked().into_iter().filter(|r| r.label == VOICE).collect()
}

/// Where a call's cached blocks end: the card's steady parts, then the
/// talk so far.
fn marks(r: &Request) -> Vec<usize> {
    r.cuts.iter().filter(|c| c.cache).map(|c| c.at).collect()
}

/// The first line that differs between two texts, for a failure's message.
fn first_change(a: &str, b: &str) -> String {
    a.lines().zip(b.lines()).find(|(x, y)| x != y).map(|(x, y)| format!("was: {x}\nnow: {y}")).unwrap_or_default()
}

/// Every voice call's blocks are its text, marked twice past the rules';
/// each call starts with the one before up to the end of its talk so far;
/// and the steady part is the same on every line.
fn caches_line_to_line(calls: &[Request]) {
    assert!(calls.len() >= 3, "a talk of a few lines: {}", calls.len());
    for r in calls {
        let body = r.body();
        let blocks = body["messages"][0]["content"].as_array().cloned().unwrap_or_default();
        let joined: String = blocks.iter().filter_map(|b| b["text"].as_str()).collect();
        assert_eq!(joined, r.user, "the blocks are the card's whole text");
        let marked = blocks.iter().filter(|b| b.get("cache_control").is_some()).count();
        assert_eq!(marked, marks(r).len().min(3), "{:?}", r.cuts);
        assert_eq!(body["system"][0]["cache_control"]["type"], "ephemeral", "the rules stay cached");
        assert!(r.user.starts_with("<card>\n") && r.user.ends_with("</coach_line>"));
    }
    for w in calls.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let (ma, mb) = (marks(a), marks(b));
        let steady = ma[0];
        assert_eq!(
            &b.user[..mb[0]],
            &a.user[..steady],
            "his steady card moved between lines:\n{}",
            first_change(&a.user[..steady], &b.user[..mb[0]])
        );
        // The last line's talk so far is a prefix of this one's, ending on a
        // block edge, so the API finds the last line's cache.
        let talk = *ma.last().unwrap();
        assert!(b.user.starts_with(&a.user[..talk]), "{}", first_change(&a.user, &b.user));
        assert!(b.cuts.iter().any(|c| c.at == talk), "the last line's cache ends on one of this line's blocks");
        assert!(mb.last().unwrap() > &talk, "the talk so far grew");
    }
}

/// The talk so far of a call: between its steady part and its last cached
/// block.
fn talk_so_far(r: &Request) -> &str {
    let m = marks(r);
    &r.user[m[0]..*m.last().unwrap()]
}

/// This turn's parts and your line: after the last cached block.
fn this_turn(r: &Request) -> &str {
    &r.user[*marks(r).last().unwrap()..]
}

#[test]
fn a_recruits_call_reads_his_card_from_the_cache_and_keeps_the_offer_and_the_promise() {
    let (mut g, f, sid, ..) = recruit_talk("cache", Kind::RecruitCall, Decider::Himself);
    let promise = "You'll get your shot on the field as a freshman.";
    let offer = "We can do forty thousand a year in NIL.";
    say(&mut g, &f, sid, "How's your senior season going?", ear(vec![act("question", "", "", "")], vec![]));
    say(&mut g, &f, sid, promise, ear(vec![act("promise", "early_chance", "", "")], vec![]));
    let mut o = act("offer", "", "", "");
    o["deal"] = json!("Nil");
    o["words"] = json!("forty thousand a year in NIL");
    o["gives"] = json!([{ "give": "money", "number": 40000, "who": "" }]);
    say(&mut g, &f, sid, offer, ear(vec![o], vec![]));
    say(&mut g, &f, sid, "What do you want to know about us?", ear(vec![act("question", "", "", "")], vec![]));
    let calls = voices(&f);
    assert_eq!(calls.len(), 4, "a voice call a line");
    caches_line_to_line(&calls);
    // The promise: weighed on his card on its own line, then in the talk so
    // far on every line after.
    assert!(this_turn(&calls[1]).contains("The coach promised you"), "{}", this_turn(&calls[1]));
    for r in &calls[2..] {
        assert!(talk_so_far(r).contains(promise), "{}", talk_so_far(r));
    }
    // The offer: your line on its own turn, then the talk so far.
    assert!(this_turn(&calls[2]).contains(offer), "{}", this_turn(&calls[2]));
    assert!(talk_so_far(&calls[3]).contains(offer), "{}", talk_so_far(&calls[3]));
}

#[test]
fn a_players_talk_reads_his_card_from_the_cache_and_keeps_the_promise() {
    let (mut g, f, him) = pt::game("cache-player", true);
    let f = f.unwrap();
    let id = pt::talk(&mut g, him, "role");
    let line = |g: &mut crate::Game, text: &str, a: serde_json::Value| {
        f.push(super::super::ear::EAR, Ok(pt::ear(vec![a], vec![], false)));
        f.push(VOICE, Ok(pt::voice("Alright, Coach.", "")));
        assert_eq!(pt::say(g, id, text)["state"], "done");
    };
    let promise = "You'll start by midseason.";
    line(&mut g, "How are you holding up?", pt::act("question", "", "Mood", ""));
    line(&mut g, promise, pt::act("promise", "start", "none", ""));
    line(&mut g, "Anything else on your mind?", pt::act("question", "", "Mood", ""));
    let calls = voices(&f);
    assert_eq!(calls.len(), 3);
    caches_line_to_line(&calls);
    assert!(this_turn(&calls[1]).contains(promise), "{}", this_turn(&calls[1]));
    assert!(talk_so_far(&calls[2]).contains(promise), "{}", talk_so_far(&calls[2]));
    // Settled on his card from the line after: kept as this turn's part.
    let turn = this_turn(&calls[2]);
    assert!(turn.contains("Settled so far") || turn.contains("promised"), "{turn}");
}
