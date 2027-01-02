//! Ask anyone anything and he tells you (Cain 2027-01-02: "if I ask someone
//! something, they just tell me"). These prove that whoever answers carries
//! a file of what a man in his place knows today (`persona::brief`), that
//! an opinion has real names and reasons to come from (who to trade, who to
//! move on from), that it holds no rating and nothing hidden, and that a
//! man's lead or his mood never costs you for asking.

use super::legacy::seat;
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::cast::{CastRef, Role};
use crate::world::folk::persona::ear::{Act, Reading, Resolving};
use crate::world::folk::persona::knows::Topic;
use crate::world::folk::persona::people::People;
use crate::world::folk::persona::room::{Channel, Place, Present, Room, Seat};
use crate::world::folk::persona::talk::{Conversation, Parts, Said};
use crate::world::folk::persona::{Them, brief, office};

fn file(w: &World, him: Them) -> String {
    brief::of(w, &People, None, him).join("\n")
}

fn head_of(w: &World, team: Team) -> Them {
    let role = match team {
        Team::Nfl(_) => Role::Gm,
        Team::High(_) => Role::Principal,
        _ => Role::AthleticDirector,
    };
    office::cast_them(w, CastRef::new(team, role, 0))
}

#[test]
fn everyone_in_your_building_knows_every_man_on_the_roster() {
    for level in ["college", "hs", "nfl"] {
        let mut w = seat(level);
        let team = Team::seat(&w).unwrap();
        // The seat worlds have no boys at high school: give the school some.
        if let Team::High(h) = team {
            let before = w.people.len();
            w.add_class_aged(17);
            let boys: Vec<usize> = (before..w.people.len()).take(30).collect();
            for &i in &boys {
                let home = w.people[i].hs;
                w.high_schools[home].roster.retain(|&x| x != i);
                w.people[i].hs = h;
            }
            w.high_schools[h].roster = boys;
        }
        let f = file(&w, head_of(&w, team));
        let roster = team.roster(&w);
        assert!(!roster.is_empty(), "{level}");
        for &i in &roster {
            assert!(f.contains(&w.people[i].name), "{level}: {} isn't in the file:\n{f}", w.people[i].name);
        }
        for word in ["overall", "potential", "ceiling", "rating"] {
            assert!(!f.to_lowercase().contains(word), "{level}: {word} in the file:\n{f}");
        }
        // The same all day: a talk pays for it once.
        assert_eq!(f, file(&w, head_of(&w, team)), "{level}");
    }
}

#[test]
fn a_player_knows_his_own_room_and_who_starts() {
    for level in ["college", "nfl"] {
        let w = seat(level);
        let team = Team::seat(&w).unwrap();
        let roster = team.roster(&w);
        let me = roster[0];
        let pos = w.people[me].player.position;
        let f = file(&w, Them::Player(w.people[me].player.id));
        assert!(f.contains("[Your room, "), "{level}:\n{f}");
        for &i in roster.iter().filter(|&&i| w.people[i].player.position == pos) {
            assert!(f.contains(&w.people[i].name), "{level}: {}", w.people[i].name);
        }
    }
}

#[test]
fn a_question_is_answered_and_asking_again_costs_nothing() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let i = team.roster(&w)[0];
    w.people[i].trust = 0.15;
    let him = Them::Player(w.people[i].player.id);
    let room = Room {
        channel: Channel::InPerson(Place::Office),
        present: vec![Present { who: him, seat: Seat::Across, speaks: true }],
    };
    let ask = || Reading {
        acts: vec![Act::Question { topic: Topic::Portal, about: None, words: "are you leaving?".into() }],
        ..Reading::default()
    };
    for _ in 0..3 {
        let conv = Conversation {
            parts: Parts::today(),
            said: Said { scene: 0, words: "Are you leaving?".into(), reading: ask(), ..Said::default() },
        };
        let t = conv.turn(&w, &room, &conv.said.reading);
        assert!(t.say.question && !t.past_lead);
        assert!(t.hits.iter().all(|h| h.trust >= 0.0), "{:?}", t.hits);
        for bad in ["doesn't know", "isn't ready", "rather not", "ask him yourself"] {
            assert!(!t.say.released.iter().any(|x| x.to_lowercase().contains(bad)), "{:?}", t.say.released);
        }
    }
}

/// The roster meeting had nobody in it, so a nameless "former player"
/// answered "which players should we trade?" (Cain's Lions, 2027-01-02).
#[test]
fn the_roster_meeting_has_your_own_people_in_it() {
    use crate::world::folk::scene::{Kind, Scene};
    for level in ["college", "nfl"] {
        let w = seat(level);
        let team = Team::seat(&w).unwrap();
        let mut s = Scene::new(Kind::StaffReport, w.today, "Roster calls");
        s.team = Some(team);
        let room = office::room(&w, &s).unwrap_or_else(|| panic!("{level}: nobody in the roster meeting"));
        assert!(room.present.len() > 1, "{level}: {:?}", room.present);
        assert!(!room.present.iter().any(|p| matches!(p.who, Them::Player(_))), "{level}: {:?}", room.present);
        if level == "nfl" {
            assert_eq!(room.present[0].who, head_of(&w, team));
        }
        // Whoever speaks first can answer about the whole roster.
        let f = file(&w, room.present[0].who);
        for &i in &team.roster(&w) {
            assert!(f.contains(&w.people[i].name), "{level}: {} isn't in the file", w.people[i].name);
        }
    }
}

#[test]
fn your_boss_can_say_what_he_expects_before_the_goals_are_set() {
    use crate::world::folk::cast;
    for level in ["college", "hs", "nfl"] {
        let mut w = seat(level);
        w.folk.goals.clear();
        let team = Team::seat(&w).unwrap();
        let f = file(&w, office::cast_them(&w, CastRef::new(team, cast::boss_role(team), 0)));
        assert!(f.contains("What you expect of the coach in "), "{level}:\n{f}");
        assert!(f.to_lowercase().contains("win"), "{level}:\n{f}");
    }
}
