//! The red zone lane (2026-12-30): everybody plays the field that is left.

use crate::game::calling::near_goal;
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

/// A dig runs to the goal line near it, not to its midfield depth; a post runs
/// on into the end zone, and a short out keeps its few yards.
#[test]
fn breaking_routes_shorten_on_a_short_field() {
    let depth = |r: Route, y: f64| short_field(r, from(y)).depth();
    assert!(depth(Route::In(14.0), 60.0) > 13.5);
    assert!(depth(Route::In(14.0), 18.0) < 12.0);
    assert!(depth(Route::In(14.0), 8.0) <= 7.5);
    assert!(depth(Route::Curl(12.0), 13.0) < 10.0);
    assert_eq!(depth(Route::Post(12.0), 8.0), 12.0);
    assert_eq!(depth(Route::Out(5.0), 8.0), depth(Route::Out(5.0), 3.0));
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
