//! Football's voice (talk direction lane TD10, items 21 and 22, agreed by
//! Cain 2026-12-11): your players and young coaches answer your ask or
//! order with "yes sir" at their own rate, more from a Southern man, never
//! two lines running and never once it has turned nasty; a man who
//! answers to you owns your ask; the respect line no longer bans football's
//! forms; and his fire reaches his card in what it means in football. On
//! the tiny seat worlds, so the quick check runs it.

use super::legacy::seat;
use crate::player::{PlayingTime, Trait};
use crate::world::folk::Team;
use crate::world::folk::cast::{self, CastRef};
use crate::world::folk::persona::room::{Channel, Place, Present, Room, Seat};
use crate::world::folk::persona::speech;
use crate::world::folk::persona::talk::{leverage, who};
use crate::world::folk::persona::{Them, office};
use crate::world::{Stage, World};

/// Your college program with one level-headed sophomore on it.
fn one_man() -> (World, usize) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Backup);
    q.trust = 0.5;
    q.mood = 0.0;
    for t in Trait::ALL {
        q.player.personality.traits.set(t, 10.0);
    }
    w.programs[p].roster.push(i);
    (w, i)
}

fn state(w: &World, code: &str) -> usize {
    w.states.iter().position(|s| s.code == code).expect(code)
}

fn across(who: Them) -> Room {
    Room {
        channel: Channel::InPerson(Place::Office),
        present: vec![Present { who, seat: Seat::Across, speaks: false }],
    }
}

#[test]
fn yes_sir_comes_at_his_own_rate_more_in_the_south() {
    let (mut w, i) = one_man();
    let him = Them::Player(w.people[i].player.id);
    w.people[i].home_state = state(&w, "GA");
    let south = speech::yes_sir_rate(&w, him);
    w.people[i].home_state = state(&w, "OH");
    let north = speech::yes_sir_rate(&w, him);
    assert!((south - speech::YES_SIR_SOUTH).abs() < 0.08, "{south}");
    assert!((north - speech::YES_SIR_ELSEWHERE).abs() < 0.08, "{north}");
    assert!(south > north);
    // Over many answers the rolls come at his rate.
    let n = 2000;
    let said = (0..n).filter(|&k| speech::yes_sir(&w, him, 7, k, false)).count() as f64 / n as f64;
    assert!((said - north).abs() < 0.05, "{said} against {north}");
    // Never two lines running.
    assert!((0..200).all(|k| !speech::yes_sir(&w, him, 7, k, true)));
    // A pro on the card leans it up, a proud man down.
    w.people[i].player.personality.traits.set(Trait::Professionalism, 18.0);
    assert!(speech::yes_sir_rate(&w, him) > north);
    w.people[i].player.personality.traits.set(Trait::Professionalism, 10.0);
    w.people[i].player.personality.traits.set(Trait::Ego, 18.0);
    assert!(speech::yes_sir_rate(&w, him) < north);
    // Once the relationship is nasty, none.
    w.people[i].trust = 0.1;
    assert_eq!(leverage::respect(&w, him), leverage::Respect::Worn);
    assert_eq!(speech::yes_sir_rate(&w, him), 0.0);
}

#[test]
fn your_boss_never_says_yes_sir() {
    let (w, _) = one_man();
    let team = Team::seat(&w).unwrap();
    let boss = office::cast_them(&w, CastRef::new(team, cast::boss_role(team), 0));
    assert_eq!(speech::yes_sir_rate(&w, boss), 0.0);
}

#[test]
fn the_yes_sir_habit_takes_the_place_of_what_he_calls_you() {
    let mut habits =
        vec!["you call the coach \"Coach\", but only now and then".to_string(), "you say less".to_string()];
    speech::say_yes_sir(&mut habits, false);
    assert!(habits[0].contains("\"Yes sir\""), "{habits:?}");
    assert_eq!(habits.len(), 2);
    let mut rested = vec![speech::REST.to_string()];
    speech::say_yes_sir(&mut rested, true);
    assert!(rested[0].contains("\"Yes ma'am\""), "{rested:?}");
}

#[test]
fn respect_allows_footballs_forms_and_he_owns_your_ask() {
    let (w, i) = one_man();
    let him = Them::Player(w.people[i].player.id);
    let words = leverage::respect_words(&w, him);
    assert!(!words.contains("never by stock courtesy"), "{words}");
    assert!(words.contains("\"yes sir\" only where your way of talking puts them"), "{words}");
    assert!(words.contains("take it and own it"), "{words}");
    assert!(words.contains("it's done his way"), "{words}");
    // Your boss doesn't answer to you.
    let team = Team::seat(&w).unwrap();
    let boss = office::cast_them(&w, CastRef::new(team, cast::boss_role(team), 0));
    assert!(!leverage::respect_words(&w, boss).contains("take it and own it"));
}

#[test]
fn his_fire_reads_as_football_on_his_card() {
    let (mut w, i) = one_man();
    let him = Them::Player(w.people[i].player.id);
    let calm = who::who(&w, him, &across(him)).personality;
    assert!(!calm.iter().any(|x| x.starts_with("driven") || x.starts_with("a competitor")), "{calm:?}");
    let q = &mut w.people[i].player.personality;
    q.traits.set(Trait::Ambition, 20.0);
    q.traits.set(Trait::Ego, 20.0);
    q.traits.set(Trait::Temper, 20.0);
    q.competitiveness = 18.0;
    q.work_ethic = 18.0;
    let fire = who::who(&w, him, &across(him)).personality;
    for line in [who::AMBITION_PLAYER, who::EGO_HIGH, who::TEMPER_HIGH, who::COMPETITOR, who::GRINDER] {
        assert!(fire.iter().any(|x| x == line), "{line} missing from {fire:?}");
    }
}
