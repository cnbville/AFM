//! Rush yards over expected and yards after the catch over expected (Data
//! overhaul items 5 and 6). Next Gen Stats fit both on the NFL's own plays;
//! these are fitted on the match engine's own plays at each level, as the
//! expected-completion model behind CPOE is (`game::stats::XCOMP`), so a
//! level's average back and receiver sit near zero. Refit after engine
//! changes that move runs or the catch and run:
//! `cargo run --release --bin xyards_fit -- 600`.
//!
//! The engine keeps no defenders' positions at the handoff or the catch, so
//! each model reads what the play record keeps: for a designed run, the
//! men in the box, inside or outside, how much field is left and the
//! distance to go; for a catch, how deep it was thrown, the receiver's
//! separation, man or zone coverage and whether he caught it in the middle
//! of the field. Least squares on the engine's plays at each level.
//! Proposed, not confirmed: the features.

// Fitted tables: a refit can land a value near a named constant.
#![allow(clippy::approx_constant)]

use crate::player::Level;
use crate::same::Same;

/// The levels in `XRUSH` and `XYAC` order (as `XCOMP`'s).
fn row(level: Level) -> usize {
    level as usize
}

/// How many terms the expected rush model reads.
pub const XRUSH_TERMS: usize = 8;

/// What the expected rush model reads of a designed run: a constant (an
/// inside run against five or fewer in the box, with room, not short
/// yardage), six, seven and eight or more in the box, an outside run, ten
/// yards or less to the goal line, eleven to twenty, and two yards or less
/// to go.
pub fn xrush_features(box_count: u8, outside: bool, to_goal: f64, togo: f64) -> [f64; XRUSH_TERMS] {
    let on = |b: bool| b as u8 as f64;
    [
        1.0,
        on(box_count == 6),
        on(box_count == 7),
        on(box_count >= 8),
        on(outside),
        on(to_goal <= 10.0),
        on(to_goal > 10.0 && to_goal <= 20.0),
        on(togo <= 2.0),
    ]
}

/// The expected rush model's weights by level (HS, FBS, FCS, small
/// colleges, NFL), from `xyards_fit -- 600` (600 games a level; fitted
/// 2026-11-04 after lane NB5's passing changes, refitted 2026-11-07 after
/// minor bugs batch 9, 2026-11-21 with scheme-fit lane SF10 once the
/// physics lanes were in, the same day with lane SF9b, the open-field
/// tackle, with engine gaps lane EG6, the red zone, 2026-11-22 with lane
/// EG7, the quarterback off script, and 2026-12-08 with the throw's miss
/// lane, which moved no run (the weights had drifted with the run lanes
/// since EG7: FBS designed runs went 4.82 yards a carry, the old weights
/// 4.71), and 2026-12-21 with the separation lane (the run lanes since
/// had left the old weights 0.2 to 0.4 yards a carry short at every level):
/// the NFL's 30,990 designed runs went 4.66 yards a carry, the fit 4.65,
/// the old weights 4.38), and 2026-12-23 with the college scoring lane
/// (tackling read against the level: FBS designed runs went 4.65 yards a
/// carry, the old weights 5.06; the NFL's 4.68 both ways), and 2026-12-24
/// with college long runs (FBS designed runs went 5.13 yards a carry, the
/// old weights 4.96; the NFL's 4.57 against 4.79), and 2026-12-26 with the
/// call that sets the passer's first look (FBS designed runs went 5.28
/// yards a carry, the old weights 5.07; the NFL's 4.37 against 4.46), and
/// again with screens at their real share (FBS 5.37 against 5.27, the NFL's
/// 4.47 against 4.35), 2026-12-27 with receivers and tacklers at a real
/// pace, and 2026-12-31 with men at real speeds in the open field (high
/// school's designed runs went 6.98 yards a carry, the old weights 6.22; the
/// NFL's 4.39 against 4.47).
pub const XRUSH: [[f64; XRUSH_TERMS]; 5] = [
    // High school.
    [6.8848, 0.4989, 0.2860, -0.0793, 3.4190, -4.7125, -2.4405, -1.1362],
    // FBS.
    [5.0530, 0.5154, 0.3897, -0.0631, 2.1606, -3.1809, -0.9514, -0.4641],
    // FCS.
    [6.3951, -0.5466, -0.7815, -1.1959, 3.0796, -3.4716, -1.7093, -0.5779],
    // Small colleges.
    [6.8707, -0.7804, -0.8140, -1.3867, 2.8554, -3.7285, -1.7205, -0.5530],
    // NFL.
    [4.7463, -0.0865, -0.4702, -0.8788, 2.3594, -2.4900, -0.8904, -0.2507],
];

/// Expected yards on a designed run, no more than the field left.
pub fn expected_rush(level: Level, box_count: u8, outside: bool, to_goal: f64, togo: f64) -> f64 {
    let x = xrush_features(box_count, outside, to_goal, togo);
    let y: f64 = XRUSH[row(level)].iter().zip(x).map(|(b, x)| b * x).sum();
    y.clamp(-3.0, to_goal.max(0.0))
}

/// How many terms the expected yards-after-catch model reads.
pub const XYAC_TERMS: usize = 7;

/// What the YAC model reads of a catch: a constant (a short catch, 0-9
/// yards downfield, in zone coverage, outside the middle third, with no
/// separation), caught behind the line, 10-19 yards downfield, 20 or more,
/// the receiver's separation in yards (up to five), man coverage, and
/// caught in the middle third of the field.
pub fn xyac_features(air: f64, sep: f64, man: bool, middle: bool) -> [f64; XYAC_TERMS] {
    let on = |b: bool| b as u8 as f64;
    [1.0, on(air < 0.0), on((10.0..20.0).contains(&air)), on(air >= 20.0), sep.clamp(0.0, 5.0), on(man), on(middle)]
}

/// The YAC model's weights by level, from `xyards_fit -- 600` (2026-11-04,
/// refitted 2026-11-07 after minor bugs batch 9, 2026-11-21 with lanes
/// SF10, SF9b and EG6, 2026-11-22 with lane EG7, 2026-12-08 with the
/// throw's miss lane (the old weights read 0.03 to 0.15 yards a catch more
/// than the catches went: FBS 6.05 against 5.94) and 2026-12-09 when air
/// yards became where the target stood and yards after the catch run from
/// his spot (engine gaps item 26; the old weights read 0.14 yards a catch
/// short at high school to 0.06 over at FBS), and 2026-12-21 when
/// separation became the yards to the defender nearest the receiver, as
/// Next Gen Stats keeps it (the old weights read 0.12 yards a catch over at
/// the NFL and 0.02 to 0.18 short in college); the NFL's 25,084 catches went
/// 4.62 yards after the catch, the fit 4.62, the old weights 4.60), and
/// 2026-12-23 with the college scoring lane (FBS catches went 5.26 yards
/// after the catch, the old weights 6.17; the NFL's 4.75 against 4.82), and
/// 2026-12-24 with college long runs (FBS catches went 5.66 yards after the
/// catch, the old weights 5.39; the NFL's 5.13 against 5.09), and
/// 2026-12-26 with the call that sets the passer's first look (FBS catches
/// went 6.03 yards after the catch, the old weights 5.77; the NFL's 5.22
/// against 5.13), and again with screens at their real share, and
/// 2026-12-27 with receivers and tacklers at a real pace, and 2026-12-28
/// with the moments after a catch (FBS catches went 6.62 yards after the
/// catch, the old weights 5.60; a catch in the end zone counts 0), and
/// 2026-12-29 with throws into the end zone and to covered men, and the same
/// day with balls that get there in time (FBS catches went 5.98 yards after
/// the catch, the old weights 7.37), and 2026-12-31 with men at real speeds
/// in the open field (FBS 5.89, the old weights 6.16).
pub const XYAC: [[f64; XYAC_TERMS]; 5] = [
    // High school.
    [-0.0227, 3.9973, 0.1489, 2.5347, 1.8521, 0.8469, 0.6300],
    // FBS.
    [-0.4697, 3.1538, 0.4837, 3.1705, 1.6248, 0.4214, 0.4796],
    // FCS.
    [-0.2798, 3.1924, 0.2464, 2.8958, 1.6064, 0.4238, 0.8806],
    // Small colleges.
    [-0.3680, 3.6930, 0.3338, 2.0658, 1.5967, 0.7623, 0.6274],
    // NFL.
    [-0.1134, 2.3042, 0.6970, 2.9368, 1.3468, 0.0245, 0.4599],
];

/// Expected yards after the catch, never below zero.
pub fn expected_yac(level: Level, air: f64, sep: f64, man: bool, middle: bool) -> f64 {
    let x = xyac_features(air, sep, man, middle);
    let y: f64 = XYAC[row(level)].iter().zip(x).map(|(b, x)| b * x).sum();
    y.max(0.0)
}

/// The run's gap from its call, from the offense's view: 0 left end, 1 left
/// inside, 2 middle, 3 right inside, 4 right end (as the game page's runs
/// by gap read it). An option's handoff reads its run part.
pub fn run_gap(call: &str) -> u8 {
    let c = call.to_lowercase();
    let c = c.split(" with ").next().unwrap_or("");
    let left = c.ends_with("left");
    let right = c.ends_with("right");
    let outside = ["outside zone", "toss", "sweep", "option"].iter().any(|x| c.contains(x));
    let middle = ["draw", "sneak"].iter().any(|x| c.contains(x)) || !(left || right);
    if middle {
        2
    } else if outside {
        if left { 0 } else { 4 }
    } else if left {
        1
    } else {
        3
    }
}

/// The third of the field a ball arrived in, from the offense's view: 0
/// left, 1 middle, 2 right (the offense's left is high y, 0 to 53.3).
pub fn third(y: f64) -> usize {
    let w = 53.33 / 3.0;
    if y > 2.0 * w {
        0
    } else if y >= w {
        1
    } else {
        2
    }
}

/// A throw's depth row: 0 behind the line, 1 short (0-9 yards), 2
/// intermediate (10-19), 3 deep (20 or more).
pub fn depth_row(air: f64) -> usize {
    if air < 0.0 {
        0
    } else if air < 10.0 {
        1
    } else if air < 20.0 {
        2
    } else {
        3
    }
}

/// How many terms the expected pass model reads.
pub const XPASS_TERMS: usize = 13;

/// What the expected pass model reads of a scrimmage snap before it is
/// called, as nflfastR's expected pass rate reads the down, the distance,
/// the field, the score, the clock and the win chance: a constant (first
/// down), second, third and fourth down, the log of the yards to go, two
/// yards or less to go, the yards to the goal line (in hundreds), inside
/// the ten, the score margin in touchdowns (to three either way), the
/// margin times the share of the game gone, the last two minutes of a
/// half, the offense's win chance less a half, and three yards or less on
/// third or fourth down. Proposed, not confirmed: the features.
#[allow(clippy::too_many_arguments)]
pub fn xpass_features(
    level: Level,
    down: u8,
    togo: f64,
    to_goal: f64,
    margin: i32,
    quarter: u8,
    clock: f64,
    wp: f64,
) -> [f64; XPASS_TERMS] {
    let on = |b: bool| b as u8 as f64;
    let qlen = if level == Level::HS { 720.0 } else { 900.0 };
    let gone =
        if quarter >= 5 { 1.0 } else { ((quarter.max(1) - 1) as f64 + (1.0 - clock / qlen).clamp(0.0, 1.0)) / 4.0 };
    let m = (margin as f64 / 7.0).clamp(-3.0, 3.0);
    [
        1.0,
        on(down == 2),
        on(down == 3),
        on(down == 4),
        togo.max(1.0).same_ln(),
        on(togo <= 2.0),
        to_goal / 100.0,
        on(to_goal <= 10.0),
        m,
        m * gone,
        on(matches!(quarter, 2 | 4) && clock <= 120.0),
        wp - 0.5,
        on(down >= 3 && togo <= 3.0),
    ]
}

/// The expected pass model's weights by level (HS, FBS, FCS, small
/// colleges, NFL), from `xpass_fit -- 600 7` (2026-11-04, refitted
/// 2026-11-07 after minor bugs batch 9, and 2026-11-21 with scheme-fit lane
/// SF10, whose roster lean moves play calling, again the same day with
/// lane SF9b's rebuilt tables, with engine gaps lane EG6, the red zone,
/// whose short field moves the call, and 2026-11-22 with lane EG7's rebuilt
/// tables: every down-and-distance band within 2.4 points of the engine's
/// own rate, the lead and deficit bands within 3.2), and 2026-12-26 with
/// the call that sets the passer's first look (`xpass_fit -- 600`: high
/// schools dropped back on 48.4% of snaps, the old weights 45.7%) and again
/// with screens at their real share, and 2026-12-27 with receivers at a
/// real pace, and 2026-12-29 with throws into the end zone and to covered
/// men, and 2026-12-30 with college coaches who pass where real ones pass or
/// scramble (FBS teams dropped back on 52.3% of snaps, the old weights 49.1%),
/// and 2026-12-31 the high schools' row with coaches who run as often as
/// real ones (dropbacks on 41.6% of snaps, the old weights 48.2%).
pub const XPASS: [[f64; XPASS_TERMS]; 5] = [
    // High school.
    [-1.7699, 0.4190, 1.2732, 1.0722, 0.5219, -0.0340, -0.2186, -0.1122, 0.3298, -0.3138, 1.1560, -1.2966, -0.9854],
    // FBS.
    [-1.6356, 0.5092, 1.6689, 1.4502, 0.6040, -0.0942, -0.0664, -0.1478, 0.3475, -0.3063, 1.1256, -1.1675, -1.1320],
    // FCS.
    [-1.5795, 0.5019, 1.6721, 1.5096, 0.6094, -0.0614, -0.1406, -0.1397, 0.3711, -0.2918, 1.0708, -1.3624, -1.1491],
    // Small colleges.
    [-1.5580, 0.4830, 1.6567, 1.4433, 0.5761, -0.0965, -0.0358, -0.2077, 0.3238, -0.3364, 1.1432, -0.9830, -1.1933],
    // NFL.
    [-1.8566, 0.7893, 2.4371, 2.1304, 0.8338, -0.0287, -0.1424, 0.0349, 0.4790, -0.6188, 1.0765, -1.1206, -1.0004],
];

/// The chance a snap is a dropback (a throw, a sack or a scramble) by the
/// level's own play calling in that situation.
pub fn pass_chance(level: Level, x: &[f64; XPASS_TERMS]) -> f64 {
    let z: f64 = XPASS[row(level)].iter().zip(x).map(|(b, x)| b * x).sum();
    1.0 / (1.0 + (-z).same_exp())
}

/// A scrimmage snap's expected pass rate, from the situation it was called
/// in (the offense's view).
pub fn expected_pass(level: Level, p: &crate::game::stats::PlayRecord) -> f64 {
    pass_chance(level, &pass_features_of(level, p))
}

/// A snap's expected pass features.
pub fn pass_features_of(level: Level, p: &crate::game::stats::PlayRecord) -> [f64; XPASS_TERMS] {
    let o = p.offense.min(1);
    xpass_features(level, p.down, p.togo, p.yardline_100, p.score[o] - p.score[1 - o], p.quarter, p.clock, p.wp_before)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The expected pass rate reads the situation as play callers do:
    /// third and long throws, third and short runs more, and a team far
    /// behind late throws more than one far ahead.
    #[test]
    fn the_expected_pass_rate_reads_the_situation() {
        for level in [Level::HS, Level::FBS, Level::NFL] {
            let x = |down, togo, margin, quarter, clock, wp| {
                pass_chance(level, &xpass_features(level, down, togo, 60.0, margin, quarter, clock, wp))
            };
            let first = x(1, 10.0, 0, 1, 600.0, 0.5);
            let long = x(3, 9.0, 0, 1, 600.0, 0.5);
            let short = x(3, 1.0, 0, 1, 600.0, 0.5);
            assert!(long > first + 0.15 && short < long - 0.2, "{level:?}: {first} {long} {short}");
            assert!((0.3..0.7).contains(&first), "{level:?}: first and ten {first}");
            let (behind, ahead) = (x(1, 10.0, -17, 4, 300.0, 0.05), x(1, 10.0, 17, 4, 300.0, 0.95));
            assert!(behind > ahead + 0.15, "{level:?}: behind {behind} ahead {ahead}");
        }
    }
}
