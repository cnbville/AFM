//! What a level's coaches usually are, as the ten would say it: the fixed
//! mark your attributes are read against wherever a size moves with the level
//! (how much players grow, how many flags are drawn, how soon a staff has
//! its answers). No other coach has the ten (`world::ten`), so these are
//! their ratings put on your scale once, by level (`ten_check usual`), and
//! nothing any of them does moves your mark.

use super::{Attr, sizes};
use crate::world::coach::{Coach, CoachTier};

/// Head coaches' average ratings by level, high school to the NFL
/// (`CoachTier`'s order): teaching over the eight rooms, scheme, game
/// management and discipline.
const HEADS: [[f64; 4]; 5] = [
    [10.9, 10.9, 10.9, 10.9],
    [14.2, 14.2, 14.2, 14.2],
    [14.0, 14.0, 14.0, 14.0],
    [16.7, 16.7, 16.7, 16.7],
    [17.2, 17.2, 17.2, 17.2],
];
/// Coordinators': scheme and game management.
const CALLERS: [[f64; 2]; 5] = [[9.9, 9.9], [13.2, 13.2], [13.0, 13.0], [15.7, 15.7], [16.2, 16.2]];

/// The level's usual head coach in one of the ten.
pub fn head(tier: CoachTier, a: Attr) -> f64 {
    let [taught, scheme, gm, discipline] = HEADS[tier as usize];
    sizes::from_measured(
        a,
        match a {
            Attr::Scheme | Attr::Preparation => scheme,
            Attr::GameManagement | Attr::Adjustments => gm,
            Attr::Discipline => discipline,
            _ => taught,
        },
    )
}

/// The level's usual coordinator in one of the ten that count on a game day.
pub(crate) fn caller(tier: CoachTier, a: Attr) -> f64 {
    let [scheme, gm] = CALLERS[tier as usize];
    sizes::from_measured(a, if matches!(a, Attr::GameManagement | Attr::Adjustments) { gm } else { scheme })
}

/// Your Player Development over your level's usual head coach, in points, if
/// you are the head coach; 0 for every other one, who teaches as part of his
/// staff (`season::college_parts`).
pub(crate) fn develops(coaches: &[Coach], head_coach: Option<usize>, tier: CoachTier) -> f64 {
    head_coach.and_then(|c| coaches[c].ten()).map_or(0.0, |t| t.development - head(tier, Attr::Development))
}
