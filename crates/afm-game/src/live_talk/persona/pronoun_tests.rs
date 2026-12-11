//! A woman across the table (Cain 2026-12-11: Sarah Robinson, director of
//! academic support, read "What he's after", "what you've seen of him" and
//! "stung on his pride"): the talk screen, the voice's card and "Heard as"
//! say she and her for her, from the one shared read (`pronoun::of`).

use std::sync::Arc;

use afm_ai::Fake;
use afm_ai::fake::body;
use afm_engine::world::folk::Team;
use afm_engine::world::folk::cast::{CastRef, Role};
use afm_engine::world::folk::persona::ear::Turn;
use afm_engine::world::folk::persona::{Them, office};
use serde_json::json;

use super::super::{cards, ear::EAR, voice::VOICE};
use super::tests::{finish, game, ok, scene_of, voice};
use crate::Game;

/// A sit-down with your director of academic support, Sarah Robinson.
fn academic(name: &str) -> (Game, Arc<Fake>, u32) {
    let (mut g, f, _) = game(name, true);
    let r = {
        let w = g.world.as_mut().unwrap();
        let Some(Team::College(p)) = Team::seat(w) else { panic!("a college seat") };
        let a = &mut w.programs[p].support.academic;
        a.name = "Sarah Robinson".into();
        a.she = true;
        let Them::Cast(r, _) = office::cast_them(w, CastRef::new(Team::College(p), Role::Academic, 0)) else {
            panic!("your academic director")
        };
        r
    };
    let id = ok(&mut g, "people_sitdown", json!({ "cast": r.token() }))["id"].as_u64().unwrap() as u32;
    (g, f.unwrap(), id)
}

#[test]
fn a_woman_across_the_table_reads_she_and_her() {
    let (mut g, f, id) = academic("pronoun-academic");
    // The screen: her want, in her words.
    let v = ok(&mut g, "people_scene", json!({ "id": id }));
    assert_eq!(v["talk"]["she"], true, "{v}");
    let left = v["talk"]["left"].as_array().cloned().unwrap_or_default();
    let after = left.iter().find(|x| x["label"] == "What she's after").unwrap_or_else(|| panic!("{v}"));
    let first = after["paras"][0].as_str().unwrap_or_default();
    assert!(first.contains("seen of her and what she"), "{first}");
    // The cards: her pride on the ear's card, and the voice told she is a
    // woman.
    let (pride, text) = {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(&g, id);
        let room = office::room(w, &s).unwrap();
        let parts = office::parts();
        let line = "Thanks for coming by.";
        let (card, keys) = cards::ear(w, &s, &room, &parts, line);
        let pride = card
            .items
            .iter()
            .find(|i| i.text.starts_with("her pride"))
            .map(|i| i.tag.clone())
            .unwrap_or_else(|| panic!("her pride on the card: {:?}", card.items));
        assert!(card.items.iter().all(|i| !i.text.starts_with("his ")), "{:?}", card.items);
        (pride, cards::voice(w, &s, &room, &parts, &Turn::default(), line, &keys).text())
    };
    assert!(text.contains("You are a woman"), "{text}");
    // Heard as: a jab at her pride.
    let reading = json!({ "acts": [], "hits": [{ "on": "", "item": pride, "how": "insulted" }], "dodged": false, "not_talk": false });
    f.push(EAR, Ok(body(&reading.to_string(), 1200, 120)));
    f.push(VOICE, Ok(voice("I see.", "")));
    let t = ok(&mut g, "people_say", json!({ "id": id, "text": "That report is a joke." }))["ticket"].as_u64().unwrap();
    let v = finish(&mut g, t);
    let heard = v["heard"].as_str().unwrap_or_default();
    assert!(heard.contains("on her pride"), "{v}");
    assert!(!heard.contains(" his ") && !heard.contains(" him"), "{v}");
}
