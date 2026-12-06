//! The public signs that a kid may grow into more than he is (national
//! recruiting NR14, with NR13): what a staff sees on his profile before
//! anyone has a file on him. Young for his class, a frame taller than his
//! spot's typical high school player, tall and still light, another sport
//! that rewards length and feet, and a parent who played. Each is only a
//! sign: a staff on a projection hunt looks at these kids first, and the
//! look decides. No hidden number is read: the listed size is the one his
//! profile shows (`file::listed`), the sport is the one the meets and box
//! scores show, the bloodline is the family's own word.
//!
//! Sizes are proposed, not confirmed. NR13 adds "grew since last year" when
//! it keeps last year's listing.

use crate::game::synthetic::typical_body;
use crate::player::Level;
use crate::training::offseason::{Sport, other_sport};
use crate::world::World;
use crate::world::background::Bloodline;

/// How young for his class counts: on 1 September of his senior year the
/// class runs from about 17.0 to 18.0, so each quarter year under 17.5 is
/// half a point, up to 1.5.
const YOUNG_MID: f64 = 17.5;
const YOUNG_PER_YEAR: f64 = 2.0;
const YOUNG_MAX: f64 = 1.5;
/// Half a point an inch over his spot's typical high school player,
/// counted from where a kid his class should be (three quarters of an inch
/// a year short of a senior), from -1 to 2.
const FRAME_PER_INCH: f64 = 0.5;
const GROW_PER_YEAR: f64 = 0.75;
/// Tall for his spot and 10 lb or more under its typical weight.
const LIGHT_LB: f64 = 10.0;
const LIGHT: f64 = 0.5;

/// A kid's signs of growth, in points (0 to about 6). `None` for a man past
/// high school.
pub fn projection(w: &World, i: usize) -> Option<f64> {
    let q = &w.people[i];
    if !matches!(q.stage, crate::world::Stage::HighSchool | crate::world::Stage::PrepSchool) {
        return None;
    }
    let pos = q.player.position;
    let mut s = 0.0;
    // Young for his class.
    if q.born != crate::calendar::born::UNKNOWN {
        let start = crate::calendar::Date::ymd(q.class_of - 1, 9, 1);
        let age = (start.0 - q.born.0) as f64 / 365.25;
        s += ((YOUNG_MID - age) * YOUNG_PER_YEAR).clamp(0.0, YOUNG_MAX);
    }
    // His frame as listed, against his spot at his class's age.
    let (ht, wt) = super::file::listed(&q.player);
    let (th, tw, _) = typical_body(Level::HS, pos);
    let seniors = if w.today < w.dates.hs_school_start { w.year } else { w.year + 1 };
    let years_short = (q.class_of - seniors).clamp(0, 3) as f64;
    let over = ht - (th - GROW_PER_YEAR * years_short);
    s += (FRAME_PER_INCH * over).clamp(-1.0, 2.0);
    if over >= 0.0 && wt <= tw - LIGHT_LB {
        s += LIGHT;
    }
    // Another sport: length and feet (track, basketball), leverage
    // (wrestling), hands and hips (baseball).
    s += match other_sport(&q.player) {
        Some(Sport::Track | Sport::Basketball) => 0.75,
        Some(Sport::Wrestling) => 0.5,
        Some(Sport::Baseball) => 0.25,
        None => 0.0,
    };
    // A parent who played.
    s += match q.family.bloodline {
        Bloodline::NflPlayer => 1.0,
        Bloodline::CollegePlayer => 0.5,
        Bloodline::None => 0.0,
    };
    Some(s)
}

/// The signs in words, the strongest first (for an assignment's reason).
pub fn words(w: &World, i: usize) -> Vec<&'static str> {
    let q = &w.people[i];
    let mut v = Vec::new();
    let (ht, wt) = super::file::listed(&q.player);
    let (th, tw, _) = typical_body(Level::HS, q.player.position);
    if ht >= th + 1.0 {
        v.push(if wt <= tw - LIGHT_LB { "long and still light" } else { "long for his spot" });
    }
    if q.born != crate::calendar::born::UNKNOWN {
        let age = (crate::calendar::Date::ymd(q.class_of - 1, 9, 1).0 - q.born.0) as f64 / 365.25;
        if age < 17.25 {
            v.push("young for his class");
        }
    }
    match other_sport(&q.player) {
        Some(Sport::Track) => v.push("runs track"),
        Some(Sport::Basketball) => v.push("plays basketball"),
        Some(Sport::Wrestling) => v.push("wrestles"),
        _ => {}
    }
    if q.family.bloodline != Bloodline::None {
        v.push("a parent who played");
    }
    v
}
