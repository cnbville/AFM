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
