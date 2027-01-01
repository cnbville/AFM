//! What a level's coaches usually are, as the ten would say it: the fixed
//! mark your attributes are read against wherever a size moves with the level
//! (how much players grow, how many flags are drawn, how soon a staff has
//! its answers). No other coach has the ten (`world::ten`), so these are
//! their ratings put on your scale once, by level (`ten_check world`), and
//! nothing any of them does moves your mark.

use super::Attr;
use crate::world::coach::{Coach, CoachTier};

/// The usual head coach by level, high school to the NFL (`CoachTier`'s
/// order): Player Development (his teaching over the eight rooms), Scheme,
/// Game Management, Discipline. Read on 8 July 2025 of the seed 661 world.
const HEADS: [[f64; 4]; 5] = [
    [6.2, 5.9, 5.7, 6.0],
    [9.3, 9.3, 8.7, 9.2],
    [9.0, 8.9, 8.4, 9.0],
    [11.3, 11.7, 11.3, 11.8],
    [12.2, 12.3, 11.8, 12.8],
];
/// The usual coordinator, from the same world: Scheme and Game Management.
const CALLERS: [[f64; 2]; 5] = [[5.2, 4.7], [9.1, 8.2], [10.3, 9.9], [12.0, 11.4], [11.0, 10.3]];

/// The level's usual head coach in one of the ten.
pub fn head(tier: CoachTier, a: Attr) -> f64 {
    let [taught, scheme, gm, discipline] = HEADS[tier as usize];
    match a {
        Attr::Scheme | Attr::Preparation => scheme,
        Attr::GameManagement | Attr::Adjustments => gm,
        Attr::Discipline => discipline,
        _ => taught,
    }
}

/// The level's usual coordinator in one of the ten that count on a game day.
pub(crate) fn caller(tier: CoachTier, a: Attr) -> f64 {
    let [scheme, gm] = CALLERS[tier as usize];
    if matches!(a, Attr::GameManagement | Attr::Adjustments) { gm } else { scheme }
}

/// Your Player Development over your level's usual head coach, in points, if
/// you are the head coach; 0 for every other one, who teaches as part of his
/// staff (`season::college_parts`).
pub(crate) fn develops(coaches: &[Coach], head_coach: Option<usize>, tier: CoachTier) -> f64 {
    head_coach.and_then(|c| coaches[c].ten()).map_or(0.0, |t| t.development - head(tier, Attr::Development))
}
