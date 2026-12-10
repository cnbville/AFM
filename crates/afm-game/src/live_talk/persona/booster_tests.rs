//! A booster's talk carries his hand (leverage lane LV7,
//! `docs/design/leverage.md`): a sit-down with your program's top booster
//! puts his leverage on the voice's card (what rides on it, his case with
//! you, how he carries himself) beside the college game's respect for you.

use afm_engine::world::folk::Team;
use afm_engine::world::folk::cast::{CastRef, Role};
use afm_engine::world::folk::persona::ear::Turn;
use afm_engine::world::folk::persona::{Them, office};
use serde_json::json;

use super::super::cards;
use super::tests::{game, ok, scene_of};

#[test]
fn a_booster_talks_from_his_hand() {
    let (mut g, _, _) = game("booster-hand", false);
    let him = {
        let w = g.world.as_ref().unwrap();
        office::cast_them(w, CastRef::new(Team::seat(w).unwrap(), Role::Booster, 0))
    };
    let Them::Cast(r, _) = him else { panic!("your top booster") };
    let id = ok(&mut g, "people_sitdown", json!({ "cast": r.token() }))["id"].as_u64().unwrap() as u32;
    let s = scene_of(&g, id);
    let w = g.world.as_ref().unwrap();
    let room = office::room(w, &s).unwrap();
    let parts = office::parts();
    let line = "Thanks for coming by. What's on your mind?";
    let (_, keys) = cards::ear(w, &s, &room, &parts, line);
    let vc = cards::voice(w, &s, &room, &parts, &Turn::default(), line, &keys);
    let hand = vc.leverage.join(" | ");
    assert!(hand.contains("What rides on this for you: your money"), "{hand}");
    assert!(hand.contains("Your case with him, as it stands: you gave "), "{hand}");
    assert!(hand.contains("never how to coach"), "{hand}");
    let text = vc.text();
    assert!(text.contains("Your leverage (true"), "{text}");
    assert!(
        text.contains("Respect: You respect him and his job the way people in the college game respect a head coach"),
        "{text}"
    );
}
