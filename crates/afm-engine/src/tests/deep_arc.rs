//! A passer drops the deep ball over the coverage (the NFL scoring lane,
//! 2026-12-25): a big arm takes speed off it, and a weak one throws all he
//! has.

use crate::attributes::Attr;
use crate::game::scrimmage::ball_speed;
use crate::game::synthetic::typical_starter;
use crate::player::Level;
use crate::positions::Position;

const MPH: f64 = 2.045;

#[test]
fn deep_balls_have_an_arc() {
    let arm = |l| typical_starter(l, Position::QB, Attr::ArmStrength);
    let (nfl, hs) = (arm(Level::NFL), arm(Level::HS));
    // A firm ball at 20 yards, about 50 mph of it left on a 43-yard one.
    let firm = ball_speed(nfl, 20.0) * MPH;
    let deep = ball_speed(nfl, 43.0) * MPH;
    assert!(firm > 53.0, "a 20-yard ball at {firm:.1} mph");
    assert!((49.0..51.5).contains(&deep), "a 43-yard ball at {deep:.1} mph");
    // A high school arm has nothing to take off.
    assert!(ball_speed(hs, 28.0) >= ball_speed(hs, 20.0) - 1e-9);
    // No arm throws it slower than one weaker than his, and it always
    // carries: the least speed for the distance is gravity's.
    for d in 5..70 {
        let d = d as f64;
        let mut last = 0.0;
        for a in 20..100 {
            let v = ball_speed(a as f64, d);
            assert!(v >= last - 1e-9, "arm {a} at {d} yards");
            assert!(v * v >= 9.81 / 0.9144 * d - 1e-6, "arm {a} falls short at {d} yards");
            last = v;
        }
    }
}
