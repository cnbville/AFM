//! The red zone lane (2026-12-30): everybody plays the field that is left.

use crate::game::calling::{near_goal, over_the_line};
use crate::game::playbook::{PASS_CONCEPTS, Route};
use crate::game::scrimmage::{FIT_ROOM, STAND_ROOM, room_behind, short_field};

/// The line this many yards from the goal line (the field starts at the back
/// of the offense's own end zone in the engine's coordinates).
fn from(yards: f64) -> f64 {
    crate::game::geom::goal() - yards
}

/// The deep men stand and wait shallower with every yard nearer the goal, and
/// as ever from the 25 out.
#[test]
fn deep_men_come_up_with_the_goal() {
    for share in [&STAND_ROOM, &FIT_ROOM] {
        let at: Vec<f64> = [3.0, 8.0, 13.0, 18.0, 25.0, 60.0].iter().map(|&y| room_behind(share, from(y))).collect();
        assert!(at.windows(2).all(|w| w[0] <= w[1]), "{at:?}");
        assert!(at[1] < 0.75 && at[3] < 0.95, "{at:?}");
        assert_eq!((at[4], at[5]), (1.0, 1.0));
    }
}

/// Near it a dig, a curl or a sit runs to the goal line and breaks just past it,
/// not at its midfield depth nor a few yards short; a post runs on into the end
/// zone, and a short out keeps its few yards.
#[test]
fn breaking_routes_shorten_on_a_short_field() {
    let depth = |r: Route, y: f64| short_field(r, from(y)).depth();
    assert!(depth(Route::In(14.0), 60.0) > 13.5);
    assert!(depth(Route::In(14.0), 18.0) < 12.0);
    for y in 4..=14 {
        let y = y as f64;
        for r in [Route::In(14.0), Route::Curl(12.0), Route::Out(y - 2.0), Route::Sit(y - 1.0)] {
            let d = depth(r, y);
            assert!(d > y && d < y + 3.0, "{} breaks at {d} from the {y}", r.name());
        }
    }
    assert_eq!(depth(Route::Post(12.0), 8.0), 12.0);
    assert_eq!(depth(Route::Out(5.0), 8.0), depth(Route::Out(5.0), 3.0));
}

/// Staffs call plays that put men over the goal line when it is in reach of
/// them, college staffs more than the pros, and from midfield it says nothing.
#[test]
fn calls_near_the_goal_send_men_over_it() {
    let pc = |name: &str| PASS_CONCEPTS.iter().find(|p| p.name == name).unwrap();
    let at = |name: &str, y: f64, college: bool| over_the_line(pc(name), y, college);
    for y in [8.0, 13.0, 18.0] {
        assert!(at("four verticals", y, false) > at("slant-flat", y, false), "from the {y}");
        assert!(at("four verticals", y, true) > at("four verticals", y, false), "from the {y}");
    }
    assert!(at("curl-flat", 8.0, false) > at("curl-flat", 18.0, false));
    for p in PASS_CONCEPTS {
        assert_eq!(over_the_line(p, 60.0, true), 1.0, "{}", p.name);
    }
}

/// The calls near the goal follow the routes real passers throw there, and
/// away from it the lean is gone, the end zone fade apart.
#[test]
fn calls_near_the_goal_read_their_routes() {
    let pc = |name: &str| PASS_CONCEPTS.iter().find(|p| p.name == name).unwrap();
    for p in PASS_CONCEPTS.iter().filter(|p| p.name != "fades") {
        assert_eq!(near_goal(p, 40.0), 1.0, "{}", p.name);
        for y in 1..=22 {
            assert!(near_goal(p, y as f64) > 0.0, "{} from the {y}", p.name);
        }
    }
    let lean = |name: &str, y: f64| near_goal(pc(name), y) / near_goal(pc(name), 40.0);
    assert!(lean("flood", 6.0) > 1.0, "corners and outs, {}", lean("flood", 6.0));
    assert!(lean("curl-flat", 6.0) < lean("flood", 6.0));
    assert!(lean("four verticals", 6.0) < 1.0, "deep shots, {}", lean("four verticals", 6.0));
    assert!(lean("fades", 4.0) > lean("four verticals", 4.0));
}
