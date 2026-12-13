//! Your staff knows your players' NIL (Cain 2026-12-12: "my own fucking
//! coaches not knowing the NIL of our own players"; yes to items 1 to 3):
//! asked about one of your men by name, your coordinator has his deal on
//! his card off the staff's books, even for a man on the other side of the
//! ball, and asked what he makes the answer is the deal itself.

use afm_engine::world::coach::{Group, Role};
use afm_engine::world::folk::Team;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_engine::world::folk::{facts, takeover};
use afm_engine::world::nil_bid::{DealKind, NilDeal, deal_year};

use super::super::{cards, ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, ok, say, voice};
use serde_json::json;

fn last_voice(f: &afm_ai::Fake) -> String {
    f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default()
}

#[test]
fn your_coordinator_knows_what_your_man_makes() {
    let (mut g, f, him) = game("staff-nil", true);
    let f = f.unwrap();
    let w = g.world.as_mut().unwrap();
    let team = Team::seat(w).unwrap();
    let me = w.career.as_ref().unwrap().coach;
    let c = facts::assistants(w, team).into_iter().map(|x| x.0).find(|&c| c != me).expect("a staff coach");
    let i = afm_engine::world::folk::person(w, him).unwrap();
    // The coordinator of the other side of the ball from your man, so the
    // man is no player he coaches.
    let role = if Group::of(w.people[i].player.position).offense() {
        Role::DefensiveCoordinator
    } else {
        Role::OffensiveCoordinator
    };
    w.coaches[c].job.as_mut().unwrap().role = role;
    let money = deal_year(w.today);
    w.people[i].cal.nil_deal =
        Some(NilDeal { year: money, amount: 340_000.0, kind: DealKind::Signed, through: money + 1 });
    w.people[i].cal.nil_school = 120_000.0;
    w.people[i].cal.nil_paid = 200_000.0;
    let name = w.people[i].name.clone();
    let last = name.split_whitespace().last().unwrap().to_string();
    // A holdover's meeting in your office: a one-on-one with your own staff.
    let old = (0..w.coaches.len()).find(|&k| k != me && k != c && w.coaches[k].job.is_none()).unwrap_or(0);
    let today = w.today;
    let t = w.folk.takeover.get_or_insert_with(takeover::Takeover::default);
    t.team = Some(team);
    t.started = Some(today);
    t.old_coach = Some(old);
    w.folk.staff.interviewed.retain(|x| x.0 != c);
    let mut s = Scene::new(Kind::Holdover, today, "Meeting the coordinator");
    s.a = c as u64;
    s.stops = false;
    s.place = "Your office".into();
    let sid = scene::add(w, s);
    ok(&mut g, "people_scene", json!({ "id": sid }));
    let w = g.world.as_ref().unwrap();
    let line = format!("What's {last} making with us right now?");
    let s = w.folk.scenes.iter().find(|x| x.id == sid).unwrap().clone();
    let (card, keys) = cards::ear(w, &s, &super::room_of(w, &s), &super::parts_of(s.kind), &line);
    let tag = keys
        .people
        .iter()
        .find(|(_, x)| *x == Them::Player(him))
        .map(|x| x.0.clone())
        .unwrap_or_else(|| panic!("the man the line names is on the ear's card: {card:?}"));
    f.push(EAR, Ok(ear(vec![act("question", "", "Nil", &tag)], vec![], false)));
    f.push(VOICE, Ok(voice("Three-forty a year, Coach, through next July.", "")));
    let v = say(&mut g, sid, &line);
    assert_eq!(v["state"], "done", "{v}");
    let card = last_voice(&f);
    assert!(card.contains("What you know off your own staff's books"), "{card}");
    assert!(card.contains(&format!("~ {name}: his deal with us: $340,000 a year")), "{card}");
    assert!(card.contains("$120,000 of it the school's revenue share, $80,000 from the collective"), "{card}");
    // Asked outright, the answer is the deal: never "He doesn't know".
    assert!(!card.contains("- He doesn't know."), "{card}");
}
