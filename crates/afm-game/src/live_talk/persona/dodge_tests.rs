//! A direct question gets a direct answer (Cain 2027-01-02: "if I ask a
//! player something, they just tell me"). Before it, what he said was drawn
//! from his trust and how touchy the topic was: a dodge, a half answer, a
//! lie, or "He doesn't know" when the ear's topic held nothing. These prove
//! that the card of everyone you ask carries what a man in his place knows,
//! that no card tells him to hold back or not to know, and that what the
//! card holds passes the filter his words are checked with.

use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::talk::leverage::{self, Respect};
use afm_engine::world::folk::persona::{brief, office};
use afm_engine::world::folk::{Team, cast, facts};

use super::super::{talk, voice};
use super::tests::game;
use crate::live_talk::filter::{Dropped, check};

#[test]
fn a_player_respects_his_head_coach_and_tells_him() {
    let (g, _, him) = game("dodge", false);
    let w = g.world.as_ref().unwrap();
    let them = Them::Player(him);
    assert_eq!(leverage::respect(w, them), Respect::Deep);
    let words = leverage::respect_words(w, them);
    assert!(words.contains("with the deference the college game gives a head coach"), "{words}");
    assert!(words.contains("never a flat refusal, a retort, his own words turned back on him"), "{words}");
    assert!(words.contains("Asked about yourself, you tell him"), "{words}");
    assert!(!words.contains("hold something back") && !words.contains("not ready"), "{words}");
}

#[test]
fn the_rules_every_voice_and_mind_gets_put_the_answer_first() {
    for rules in [voice::VOICE_RULES, crate::live_talk::mind::MIND_RULES] {
        assert!(rules.contains("straight, in your first sentence"));
        for old in
            ["deflect, hold back", "say you don't know, as the card says", "say the lie", "You know nothing else"]
        {
            assert!(!rules.contains(old), "{old}");
        }
    }
}

/// Every line of a man's file can be said: none carries one of the game's
/// own words, which would cost him his whole answer.
fn sayable(w: &afm_engine::world::World, him: Them) {
    let file = brief::of(w, talk::parts().knows, None, him);
    assert!(!file.is_empty(), "{him:?} knows nothing");
    for x in file.iter().filter(|x| !x.starts_with('[')) {
        assert!(!matches!(check(x, x), Err(Dropped::Banned(_) | Dropped::Meta(_))), "{him:?}: {x}");
    }
}

#[test]
fn everyones_file_can_be_said_out_loud() {
    let (g, _, him) = game("dodge-file", false);
    let w = g.world.as_ref().unwrap();
    sayable(w, Them::Player(him));
    let team = Team::seat(w).unwrap();
    for role in [cast::Role::AthleticDirector, cast::Role::Trainer, cast::Role::Academic] {
        sayable(w, office::cast_them(w, cast::CastRef::new(team, role, 0)));
    }
    for (c, _) in facts::assistants(w, team) {
        sayable(w, Them::Coach(c));
    }
    let (g, _, t, id) = super::super::calls::tests::game("dodge-club", false);
    let w = g.world.as_ref().unwrap();
    sayable(w, Them::Player(id));
    for role in [cast::Role::Gm, cast::Role::Owner, cast::Role::Personnel, cast::Role::CapManager] {
        sayable(w, office::cast_them(w, cast::CastRef::new(Team::Nfl(t), role, 0)));
    }
}
