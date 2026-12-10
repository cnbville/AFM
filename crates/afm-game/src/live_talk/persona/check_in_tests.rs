//! Mentoring day lane CD2 on the fake: a check-in on a moment opens from
//! the stop (`people_check_in`), plays as a typed talk held where you are,
//! costs no talk hour and ends after four of your lines.

use afm_engine::calendar::Date;
use afm_engine::world::folk::{self as folk, building, talks};
use serde_json::json;

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{ear, game, ok, say, scene_of, voice};

/// Stands the clock at the first stop from `from` where he has a moment:
/// his birthday, each day (a birthday always comes up; the sign reaches
/// you by who is there).
fn his_moment(g: &mut crate::Game, him: u32, from: Date) {
    let w = g.world.as_mut().unwrap();
    let i = folk::person(w, him).unwrap();
    for k in 0..60 {
        let d = from.add(k);
        let (y, _, _) = w.people[i].born.parts();
        let (_, m, day) = d.parts();
        w.people[i].born = Date::ymd(y, m, day);
        for s in 0..6 {
            w.today = d;
            w.played = w.seat_zone().stops(d)[s] + 1;
            if building::now(w).is_some_and(|h| h.moments.iter().any(|m| m.id == him)) {
                return;
            }
        }
    }
    panic!("no moment for him in 60 days");
}

#[test]
fn a_check_in_is_four_lines_at_no_talk_hour() {
    let (mut g, f, him) = game("check-in", true);
    let f = f.unwrap();
    let from = g.world.as_ref().unwrap().dates.fall_camp.add(14);
    his_moment(&mut g, him, from);
    let hours = talks::hours_left(g.world.as_ref().unwrap());
    let id = ok(&mut g, "people_check_in", json!({ "id": him }))["scene"].as_u64().unwrap() as u32;
    ok(&mut g, "people_scene", json!({ "id": id }));
    assert!(talks::is_check_in(&scene_of(&g, id)));
    for k in 0..4 {
        assert!(!scene_of(&g, id).done, "over after {k} lines");
        f.push(EAR, Ok(ear(vec![], vec![], false)));
        f.push(VOICE, Ok(voice("Doing alright, Coach.", "")));
        say(&mut g, id, "How are you holding up?");
    }
    assert!(scene_of(&g, id).done, "a check-in runs four lines");
    let w = g.world.as_ref().unwrap();
    assert_eq!(talks::hours_left(w), hours, "a check-in costs no talk hour");
    assert!(w.folk.checks.open.is_empty());
    assert!(w.folk.checks.last.contains_key(&him));
    // A second check-in at the same stop is refused.
    assert!(g.call("people_check_in", &json!({ "id": him })).is_err());
}

/// Mentoring day lane CD3: the stop card carries where you are, each
/// moment with who told you and whether it is yours, and the stop it
/// belongs to; the date opens it again with the moments drawn afresh while
/// the clock stands there (`stop_here`).
#[test]
fn the_stop_card_carries_each_check_in() {
    let (mut g, _, him) = game("stop-card", false);
    let from = g.world.as_ref().unwrap().dates.fall_camp.add(14);
    his_moment(&mut g, him, from);
    let card = {
        let w = g.world.as_ref().unwrap();
        crate::views::stopped(w, w.now(), &[])["card"].clone()
    };
    let his = |here: &serde_json::Value| {
        here["moments"].as_array().and_then(|v| v.iter().find(|m| m["id"] == him).cloned()).expect("his moment")
    };
    assert!(card["here"]["place"].as_str().is_some_and(|p| !p.is_empty()), "{}", card["here"]);
    let m = his(&card["here"]);
    assert_eq!(m["checked"], false, "{m}");
    assert_eq!(m["yours"], false, "a birthday is not a hard moment: {m}");
    assert!(m.get("from").is_some(), "{m}");
    let again = ok(&mut g, "stop_here", json!({}));
    assert_eq!(again["at"], card["at"], "the same stop");
    assert_eq!(again["here"], card["here"], "nothing changed at the stop");
    // After you stop for him, the card opened again says so.
    ok(&mut g, "people_check_in", json!({ "id": him }));
    let after = ok(&mut g, "stop_here", json!({}));
    assert_eq!(after["at"], card["at"]);
    assert_eq!(his(&after["here"])["checked"], true, "{}", after["here"]);
}
