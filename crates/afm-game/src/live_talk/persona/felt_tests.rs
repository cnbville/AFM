//! He feels what you just said (talk direction item 8, lane TD4), on the
//! fake: big news on what he wants most shows on his card, sized by what it
//! means to him and how much it surprised him, and fades over three of your
//! lines, half as strong each line; the landing's words read bigger for big
//! news; small talk brings no feeling; a slight hurts or angers him; a
//! feeling opens or closes him on his life while it lasts; a guarded man
//! shows a third of it and an open one all of it.

use afm_engine::same::Same;
use std::sync::Arc;

use afm_ai::Fake;
use afm_ai::fake::body;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::ear::Item;
use afm_engine::world::folk::persona::talk::feel::{self, About, Emotion, Felt};
use afm_engine::world::folk::persona::talk::store;
use serde_json::{Value, json};

use super::super::{cards, ear::EAR, voice::VOICE};
use super::n7_tests::last_cards;
use super::tests as tt;
use crate::Game;

/// One line on the fake: the ear's reading and his words.
fn said(g: &mut Game, f: &Fake, sid: u32, text: &str, hits: Vec<Value>) {
    let r = json!({ "acts": [], "hits": hits, "dodged": false, "not_talk": false });
    f.push(EAR, Ok(body(&r.to_string(), 1200, 120)));
    f.push(VOICE, Ok(tt::voice("Okay, Coach.", "")));
    let t = tt::ok(g, "people_say", json!({ "id": sid, "text": text }))["ticket"].as_u64().unwrap();
    let v = tt::finish(g, t);
    assert_eq!(v["state"], "done", "{text}: {v}");
}

fn hit(tag: &str, how: &str) -> Value {
    json!({ "on": "", "item": tag, "how": how })
}

/// The voice card's line on how he feels, or empty.
fn felt_line(f: &Fake) -> String {
    let card = last_cards(f).1;
    card.lines().find(|l| l.starts_with("How you feel right now")).unwrap_or_default().to_string()
}

/// The voice card's line on how the coach's line landed, or empty.
fn landed_line(f: &Fake) -> String {
    let card = last_cards(f).1;
    card.lines().find(|l| l.starts_with("How the coach's line landed")).unwrap_or_default().to_string()
}

/// The feeling the talk keeps.
fn kept(g: &Game, sid: u32) -> Option<Felt> {
    store::open(g.world.as_ref().unwrap(), sid).and_then(|o| o.felt.clone())
}

/// Your one-on-one with your player, opened.
fn player_talk(name: &str) -> (Game, Arc<Fake>, u32, u32) {
    let (mut g, f, him) = tt::game(name, true);
    let sid = tt::talk(&mut g, him, "role");
    (g, f.unwrap(), sid, him)
}

/// The ear card's tag for an item, and the heaviest want you haven't given
/// him with its weight on `hits::weight`'s scale against his top want.
fn tag_of(g: &Game, sid: u32, of: impl Fn(&Item) -> bool) -> String {
    let w = g.world.as_ref().unwrap();
    let s = tt::scene_of(g, sid);
    let (_, keys) = cards::ear(w, &s, &super::room_of(w, &s), &super::parts_of(s.kind), "");
    keys.items.iter().find(|(_, i)| of(i)).map(|(t, _)| t.clone()).expect("the item on his card")
}

fn top_unmet(g: &Game, sid: u32, him: u32) -> (String, f32) {
    let w = g.world.as_ref().unwrap();
    let s = tt::scene_of(g, sid);
    let parts = super::parts_of(s.kind);
    let wants = parts.wanting.wants(w, Them::Player(him));
    let top = wants.iter().map(|x| x.weight).fold(0.0f32, f32::max).max(1e-3);
    let (_, keys) = cards::ear(w, &s, &super::room_of(w, &s), &parts, "");
    keys.items
        .iter()
        .filter_map(|(tag, item)| match item {
            Item::Want(k) => {
                wants.get(*k as usize).filter(|x| !x.met).map(|x| (tag.clone(), 0.4 + 1.2 * (x.weight / top)))
            }
            _ => None,
        })
        .max_by(|a, b| a.1.same_cmp(&b.1))
        .expect("a want of his you haven't given him, on his card")
}

#[test]
fn big_news_shows_on_his_card_and_fades_over_three_lines() {
    let (mut g, f, sid, him) = player_talk("felt-news");
    let (tag, wt) = top_unmet(&g, sid, him);
    said(&mut g, &f, sid, "You've earned it. You're starting Saturday.", vec![hit(&tag, "reassured")]);
    let one = felt_line(&f);
    let o = kept(&g, sid).expect("a feeling kept on the talk");
    assert_eq!(o.feeling, Emotion::Glad, "{o:?}");
    assert!(matches!(o.about, About::Want(_)), "{o:?}");
    // What it means to him: his weight on the want times how hard good news
    // hits (0.8), against `MEANS_TOP`; a want he hasn't got, said fresh,
    // surprises him all the way, so it's felt in full.
    let means = (wt * 0.8 / feel::MEANS_TOP).min(1.0);
    assert!((o.means - means).abs() < 1e-4, "{o:?} against {means}");
    assert!((o.surprise - 1.0).abs() < 1e-6, "{o:?}");
    assert!((o.strength - means).abs() < 1e-4, "{o:?}");
    assert!(one.contains("glad"), "{one}");
    assert!(one.contains("caught you off guard"), "{one}");
    assert!(one.contains("it's about"), "{one}");
    // The landing's words read by what it means to him.
    let landed = landed_line(&f);
    if o.strength >= feel::FELT_BIG && landed.contains("it eases you") {
        panic!("big news read as small talk: {landed}");
    }
    // Small talk after: still with him, then a little of it, then gone.
    said(&mut g, &f, sid, "Get some rest tonight.", vec![]);
    let two = felt_line(&f);
    assert!(two.contains("still"), "{two}");
    assert!(!two.contains("caught you off guard"), "{two}");
    let o2 = kept(&g, sid).unwrap();
    assert!((o2.now - o.strength * feel::FELT_FADE).abs() < 1e-4, "{o2:?}");
    said(&mut g, &f, sid, "See you at practice.", vec![]);
    let three = felt_line(&f);
    if o.strength * 0.25 >= feel::FELT_TRACE {
        assert!(three.contains("still") || three.contains("a little"), "{three}");
    }
    said(&mut g, &f, sid, "Shut the door on your way out.", vec![]);
    assert!(felt_line(&f).is_empty(), "{}", felt_line(&f));
    assert!(kept(&g, sid).is_none());
}

#[test]
fn small_talk_brings_no_feeling() {
    let (mut g, f, sid, _) = player_talk("felt-small");
    said(&mut g, &f, sid, "Grab a seat.", vec![]);
    assert!(felt_line(&f).is_empty(), "{}", felt_line(&f));
    assert!(kept(&g, sid).is_none());
}

#[test]
fn a_slight_hurts_or_angers_him() {
    let (mut g, f, sid, _) = player_talk("felt-slight");
    let pride = tag_of(&g, sid, |i| *i == Item::Pride);
    said(&mut g, &f, sid, "You've been soft all week and everyone sees it.", vec![hit(&pride, "insulted")]);
    let o = kept(&g, sid).expect("a feeling kept on the talk");
    assert!(matches!(o.feeling, Emotion::Hurt | Emotion::Angry), "{o:?}");
    assert!(!o.feeling.good());
    assert!(felt_line(&f).contains("it's about how"), "{}", felt_line(&f));
    // While it lasts, it closes him on his life; good news opens him.
    assert!(o.lift(o.line) < 0.0);
}

#[test]
fn a_feeling_fades_half_each_line_and_shows_by_his_openness() {
    let f = Felt {
        who: Them::Player(1),
        feeling: Emotion::Touched,
        about: About::Item(Item::Family),
        means: 0.8,
        surprise: 1.0,
        strength: 0.8,
        shows: 1.0,
        line: 2,
        now: 0.8,
    };
    assert_eq!(f.at(2), 0.8);
    assert_eq!(f.at(3), 0.4);
    assert_eq!(f.at(4), 0.2);
    assert_eq!(f.at(5), 0.0, "three of your lines, then gone");
    assert!((f.lift(2) - 0.8 * feel::FELT_OPENS).abs() < 1e-6);
    assert_eq!(f.lift(5), 0.0);
    assert!(Felt { feeling: Emotion::Hurt, ..f.clone() }.lift(2) < 0.0);
    assert_eq!(Felt { now: 0.4, ..f.clone() }.age(), 1);
    assert_eq!(Felt { now: 0.2, ..f.clone() }.age(), 2);
    // A small feeling is gone sooner, under the trace.
    let small = Felt { strength: 0.2, now: 0.2, ..f };
    assert_eq!(small.at(4), 0.0);
    // A guarded man shows a third, an open one all of it.
    assert!((feel::shows_of(0.6) - 1.0 / 3.0).abs() < 1e-6);
    assert!((feel::shows_of(1.0) - 2.0 / 3.0).abs() < 1e-6);
    assert!((feel::shows_of(1.4) - 1.0).abs() < 1e-6);
}

#[test]
fn a_slight_after_good_news_takes_the_shine_off() {
    // The slight alone, on the same man.
    let (mut g, f, sid, _) = player_talk("felt-shine");
    let pride = tag_of(&g, sid, |i| *i == Item::Pride);
    let slight = "You've been soft all week and everyone sees it.";
    said(&mut g, &f, sid, slight, vec![hit(&pride, "insulted")]);
    let alone = kept(&g, sid).expect("the slight alone is felt").strength;
    // Good news, then the slight: they offset, so he's left with less of
    // either than each would leave alone.
    let (mut g, f, sid, him) = player_talk("felt-shine");
    let (tag, _) = top_unmet(&g, sid, him);
    said(&mut g, &f, sid, "You're starting Saturday.", vec![hit(&tag, "reassured")]);
    let glad = kept(&g, sid).expect("the good news is felt");
    assert_eq!(glad.feeling, Emotion::Glad, "{glad:?}");
    said(&mut g, &f, sid, slight, vec![hit(&pride, "insulted")]);
    match kept(&g, sid) {
        Some(o) if o.feeling.good() => {
            assert!(o.now < glad.strength * feel::FELT_FADE - 1e-6, "{o:?} against {glad:?}");
            assert_eq!(o.age(), 1, "still the good news, less the slight: {o:?}");
        }
        Some(o) => assert!(o.now < alone, "{o:?} against the slight alone at {alone}"),
        None => {}
    }
}
