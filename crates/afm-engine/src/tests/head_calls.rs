//! Which head coaches call plays (`staff::calls`), whose system goes in,
//! and whose boldness decides fourth downs.

use super::legacy::seat;
use crate::game::roster::{Bold, OffScheme, Staff};
use crate::world::World;
use crate::world::coach::{Employer, Group, Role, Stint};
use crate::world::data::Division;
use crate::world::season::{game_team, play_caller};
use crate::world::staff::calls::{self, Calls};
use crate::world::staff::leave;
use crate::world::systems::Kind;

/// An AI college with a full staff.
fn other(w: &World) -> usize {
    let yours = w.seat.and_then(|s| s.program);
    w.programs
        .iter()
        .position(|p| {
            p.division == Division::FBS
                && Some(p.id) != yours
                && p.head_coach.is_some()
                && p.oc.is_some()
                && p.dc.is_some()
        })
        .unwrap()
}

#[test]
fn a_head_coach_who_settled_on_it_calls_his_side_and_only_his() {
    let mut w = seat("college");
    let q = other(&w);
    let (h, o, d) = (w.programs[q].head_coach.unwrap(), w.programs[q].oc, w.programs[q].dc);
    w.coaches[h].calls = Calls { side: Some(true), season: w.year, changed: 0 };
    assert_eq!(play_caller(&w, o, Some(h), true), Some(h));
    assert_eq!(play_caller(&w, d, Some(h), false), d);
    assert_eq!(calls::calling(&w, h), Some([true, false]));
    assert_eq!(calls::calling(&w, o.unwrap()), Some([false, false]));
    // Out on his doctor's orders, his coordinator calls it.
    let back = w.today.add(30);
    w.folk.life.out.push((h as u32, back));
    assert_eq!(play_caller(&w, o, Some(h), true), o);
    w.folk.life.out.clear();
    // It goes with the job.
    leave(&mut w, h, "left for another job");
    assert_eq!(w.coaches[h].calls, Calls::default());
}

#[test]
fn your_side_is_yours_to_call() {
    // Your own choice as head coach is the only thing read about you.
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let me = w.programs[p].head_coach.unwrap();
    let before = w.coaches[me].calls;
    w.year += 1;
    calls::yearly(&mut w, false);
    assert_eq!(w.coaches[me].calls, before, "nobody settles it for you");
    // As a coordinator you call your side whatever the head coach wants.
    let q = other(&w);
    let h = w.programs[q].head_coach.unwrap();
    w.coaches[h].calls = Calls { side: Some(true), season: w.year, changed: 0 };
    assert_eq!(play_caller(&w, Some(me), Some(h), true), Some(me));
}

#[test]
fn his_system_stays_when_he_hands_the_calls_over() {
    let mut w = seat("college");
    let q = other(&w);
    let (h, o) = (w.programs[q].head_coach.unwrap(), w.programs[q].oc);
    // He came up running offenses.
    w.coaches[h].came_up = Group::QB;
    w.coaches[h].history.clear();
    let none = [None; 3];
    let his = [Some(h), None, None];
    w.coaches[h].calls = Calls::default();
    // Nothing of his in yet: the coordinator puts in his own.
    assert_eq!(calls::installer(&w, o, Some(h), &none, Kind::Offense), o);
    // He calls it: his system.
    w.coaches[h].calls.side = Some(true);
    assert_eq!(calls::installer(&w, o, Some(h), &none, Kind::Offense), Some(h));
    // He hands the calls over with his system in: it stays.
    w.coaches[h].calls.side = None;
    assert_eq!(calls::installer(&w, o, Some(h), &his, Kind::Offense), Some(h));
    // The defense was never his.
    let d = w.programs[q].dc;
    assert_eq!(calls::installer(&w, d, Some(h), &his, Kind::Front), d);
}

#[test]
fn a_season_settles_it_once_and_keeps_most_as_they_were() {
    let mut w = seat("nfl");
    let heads: Vec<usize> = w.nfl.iter().filter_map(|t| t.head_coach).collect();
    calls::yearly(&mut w, true);
    let settled = |w: &World| heads.iter().map(|&h| w.coaches[h].calls).collect::<Vec<_>>();
    let first = settled(&w);
    calls::yearly(&mut w, true);
    assert_eq!(settled(&w), first, "a second look the same season changes nothing");
    // A special teams man calls neither side.
    let h = *heads.iter().find(|&&h| w.coaches[h].yours.is_none()).unwrap();
    w.coaches[h].came_up = Group::Specialists;
    w.coaches[h].history.clear();
    assert_eq!(calls::own_side(&w.coaches[h]), None);
    // The side he last ran counts before the one he came up on.
    w.coaches[h].history.push(Stint {
        employer: Employer::Nfl(0),
        role: Role::DefensiveCoordinator,
        from: w.year - 3,
        to: w.year - 1,
        wins: 0,
        losses: 0,
        titles: 0,
        ended: "left for another job",
    });
    assert_eq!(calls::own_side(&w.coaches[h]), Some(false));
}

#[test]
fn a_file_keeps_it_and_an_old_one_reads_blank() {
    let mut w = seat("college");
    let h = w.programs[other(&w)].head_coach.unwrap();
    w.coaches[h].calls = Calls { side: Some(false), season: 2037, changed: 2036 };
    let text = serde_json::to_string(&w.coaches[h]).unwrap();
    let back: crate::world::coach::Coach = serde_json::from_str(&text).unwrap();
    assert_eq!(back.calls, w.coaches[h].calls);
    w.coaches[h].calls = Calls::default();
    let text = serde_json::to_string(&w.coaches[h]).unwrap();
    assert!(!text.contains("\"calls\""), "a blank one takes no room");
    let back: crate::world::coach::Coach = serde_json::from_str(&text).unwrap();
    assert_eq!(back.calls, Calls::default());
}

#[test]
fn fourth_downs_read_the_head_coach_not_his_play_caller() {
    let mut s = Staff::average(OffScheme::WestCoast);
    s.offense.aggressiveness = 18.0;
    assert_eq!(s.bold().aggressiveness, 18.0, "a staff with no head coach reads its caller");
    s.head = Some(Bold { aggressiveness: 4.0, nerve: -0.5 });
    assert_eq!(s.bold(), Bold { aggressiveness: 4.0, nerve: -0.5 });
    // A world's team carries its head coach's own.
    let mut w = seat("college");
    let q = other(&w);
    let h = w.programs[q].head_coach.unwrap();
    w.coaches[h].personality.ambition = 3.0;
    if let Some(t) = game_team(&w, &w.programs[q]) {
        assert_eq!(t.staff.bold().aggressiveness, 3.0);
    }
}
