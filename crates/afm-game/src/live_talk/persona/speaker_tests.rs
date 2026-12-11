//! Talk arguments lane WA2 on the fake: everyone who speaks is played as
//! themselves (item 6), and the card carries real standing (item 7). His
//! parents answer from a card of their own, with whom they speak for; a
//! call his mother makes is hers; his agent speaks for his client; a
//! recruit's card names each offer with its school and level, his
//! ranking, and where your school stands against the best of them,
//! written to whoever speaks.

use afm_engine::world::background::Decider;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::room::{Channel, Place, Present, Room, Seat};
use afm_engine::world::folk::persona::talk::{channels, standing, who};
use afm_engine::world::folk::scene::Kind;
use serde_json::json;

use super::super::voice::VOICE;
use super::recruit_tests::{act, andreas, ear, finish, ok, recruit_talk, say, scene_of, voice};

fn voice_card(f: &afm_ai::Fake) -> String {
    f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default()
}

/// Item 6: in his living room his parents do the talking, and the line is
/// played from their own card: who they are to him, whom they speak for,
/// their say, and his standing in their words. Before this it was his card
/// with "This line is answered by his parents" on top.
#[test]
fn his_parents_speak_from_a_card_of_their_own() {
    let (mut g, f, sid, _, id, _) = recruit_talk("wa2-home", Kind::HomeVisit, Decider::Parent);
    let (parent, kid) = {
        let w = g.world.as_ref().unwrap();
        let i = afm_engine::world::folk::person(w, id).unwrap();
        (channels::name(w, Them::Kin(id, 0)), w.people[i].name.clone())
    };
    let mut q = act("question", "", "", "");
    q["topic"] = json!("Wants");
    f.push(super::super::ear::EAR, Ok(ear(vec![q], vec![])));
    f.push(VOICE, Ok(voice("We want him somewhere he'll grow, Coach.")));
    let t = ok(&mut g, "people_say", json!({ "id": sid, "text": "What matters most to your family?" }))["ticket"]
        .as_u64()
        .unwrap();
    let v = finish(&mut g, t);
    assert_eq!(v["state"], "done", "{v}");
    let s = scene_of(&g, sid);
    let his = s.lines.iter().rev().find(|l| l.by > 1).unwrap();
    assert_eq!(his.name, parent, "{:?}", s.lines);
    let card = voice_card(&f);
    assert!(card.contains(&format!("You are: {parent}.")), "{card}");
    assert!(card.contains(&format!("You speak for: {kid}, ")), "{card}");
    assert!(!card.contains("This line is answered by"), "{card}");
    // Who they are to him and their say, from their own record.
    assert!(card.contains("you have the last word on"), "{card}");
    // His standing in their words, his ranking with it.
    let stands = card.lines().find(|l| l.starts_with("Where you stand")).unwrap_or_default();
    assert!(stands.contains("-star ") || stands.contains("haven't ranked"), "{stands}");
    // He is the one they speak for in the room, never "the man across".
    assert!(card.contains("(the one you speak for)"), "{card}");
}

/// Item 6: a family's call is the caller's (WA1's pick 11 kept the room):
/// when his family decides, the one who called answers from her own card.
#[test]
fn a_call_from_his_family_is_the_callers() {
    let (mut g, f, sid, _, id, _) = recruit_talk("wa2-call", Kind::FamilyCall, Decider::Parent);
    let parent = channels::name(g.world.as_ref().unwrap(), Them::Kin(id, 0));
    {
        let w = g.world.as_ref().unwrap();
        let room = super::room_of(w, &scene_of(&g, sid));
        assert_eq!(room.channel, Channel::Through(Them::Kin(id, 0)), "{room:?}");
        assert_eq!(afm_engine::world::folk::persona::talk::leads(&room), Some(Them::Kin(id, 0)));
    }
    let mut a = act("claim", "", "his program plays freshmen", "");
    a["claim"] = json!("young_players");
    a["speaks_to"] = json!("c1");
    let v = say(&mut g, &f, sid, "We play freshmen here, and he'd get his chance.", ear(vec![a], vec![]));
    assert_eq!(v["state"], "done", "{v}");
    let s = scene_of(&g, sid);
    let theirs = s.lines.iter().rev().find(|l| l.by > 1).unwrap();
    assert_eq!(theirs.name, parent, "{:?}", s.lines);
    let card = voice_card(&f);
    assert!(card.contains(&format!("You are: {parent}.")), "{card}");
    // The weighing is written to them: what is open is open for him.
    if card.contains("Still open") {
        assert!(card.contains("Still open for him"), "{card}");
    }
}

/// Item 7: Andreas's card names his offers by school and level, says he is
/// unranked, and where your school's offer stands; his family's card says
/// the same in their words.
#[test]
fn his_card_names_each_offer_with_its_level_and_his_ranking() {
    let (g, _, sid, i, mine) = andreas("wa2-standing", true);
    let w = g.world.as_ref().unwrap();
    let id = scene_of(&g, sid).a as u32;
    let his = standing::words(w, Them::Player(id)).join(". ");
    assert!(his.contains("The recruiting services haven't ranked you: you're unranked"), "{his}");
    assert!(his.contains("Your 5 other college offers are from "), "{his}");
    assert!(his.contains("(FCS, "), "{his}");
    assert!(his.contains("(Group of 5, ") || his.contains("(Power 4, ") || his.contains("(FBS, "), "{his}");
    assert!(his.contains("you haven't committed anywhere yet"), "{his}");
    let school = w.program_name(mine);
    assert!(his.contains(&format!("{school}'s offer")), "{his}");
    let theirs = standing::words(w, Them::Kin(id, 1)).join(". ");
    let son = channels::son_word(w, i, 1);
    assert!(theirs.contains(&format!("haven't ranked {son}")), "{theirs}");
    assert!(theirs.contains("other college offers are from ") && theirs.contains("he hasn't committed"), "{theirs}");
}

/// Item 6: an agent on the line speaks for his client, from his own card:
/// his agency, his clients, and his client's standing as "your client".
#[test]
fn an_agent_speaks_for_his_client() {
    let (mut g, _, sid, _, _, _) = recruit_talk("wa2-agent", Kind::RecruitCall, Decider::Himself);
    let id = scene_of(&g, sid).a as u32;
    let w = g.world.as_mut().unwrap();
    if w.market.agents.is_empty() {
        w.market.agents.push(afm_engine::world::pro::market::Agent {
            name: "Sam Ortiz".into(),
            agency: "Keystone Sports".into(),
            size: 2,
            skill: 12.0,
            honesty: 0.6,
            clients: 14,
            rel: Vec::new(),
            fired: 0,
            she: false,
        });
    }
    let w = g.world.as_ref().unwrap();
    let agent = Them::Agent(0);
    let room = Room {
        channel: Channel::InPerson(Place::Office),
        present: vec![
            Present { who: Them::Player(id), seat: Seat::Across, speaks: true },
            Present { who: agent, seat: Seat::Agent, speaks: true },
        ],
    };
    let card = who::who(w, agent, &room);
    assert!(card.background.contains(&w.market.agents[0].agency), "{card:?}");
    let to = channels::speaks_for(w, agent, Them::Player(id)).unwrap_or_default();
    assert!(to.contains("your client"), "{to}");
    let stands = standing::spoken(w, agent, Them::Player(id)).join(". ");
    assert!(stands.contains("Your client is"), "{stands}");
    assert!(channels::speaks_for(w, Them::Player(id), Them::Player(id)).is_none());
}
