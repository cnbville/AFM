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
//! NR13 adds his growth over the year: his school's roster listing about a
//! year ago against today's, read against what the median boy his age
//! grows (`growth`). Sizes are proposed, not confirmed.

use crate::game::synthetic::typical_body;
use crate::player::Level;
use crate::training::sports::Sport;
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
/// Half a point an inch he grew past a boy his age in the year, up to 1.5
/// (NR13).
const GREW_PER_INCH: f64 = 0.5;
const GREW_MAX: f64 = 1.5;
/// An inch past a boy his age reads as a sign in words (NR13): a listing
/// is to the inch.
pub const GREW_PAST: f64 = 1.0;

/// His year on the rosters (NR13): his listing about a year ago against
/// today's, and what the median boy grows between the same two ages.
#[derive(Clone, Copy, Debug)]
pub struct Growth {
    pub ago: super::file::YearAgo,
    /// Inches and pounds since, on the two listings.
    pub inches: f64,
    pub pounds: f64,
    /// What the median boy grows over the same months (the CDC curve).
    pub typical: f64,
}

impl Growth {
    /// Inches past a boy his age.
    pub fn past(&self) -> f64 {
        self.inches - self.typical
    }
}

/// His growth since his roster listing about a year ago (NR13): public,
/// read off two listings, so no file is needed. None for a man past high
/// school or a kid with no high school season that old.
pub fn growth(w: &World, i: usize) -> Option<Growth> {
    let q = &w.people[i];
    if !matches!(q.stage, crate::world::Stage::HighSchool | crate::world::Stage::PrepSchool) {
        return None;
    }
    let ago = super::file::listed_year_ago(q, w.today)?;
    let (ht, wt) = super::file::listed(&q.player);
    let now = crate::body::age_now(&q.player);
    let then = now - (w.today.0 - ago.day.0) as f64 / 365.25;
    Some(Growth { inches: ht - ago.ht, pounds: wt - ago.wt, typical: crate::body::typical_growth(then, now), ago })
}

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
    let seniors = crate::world::hs_year::seniors(w, crate::world::hs_year::state_of(w, q));
    let years_short = (q.class_of - seniors).clamp(0, 3) as f64;
    let over = ht - (th - GROW_PER_YEAR * years_short);
    s += (FRAME_PER_INCH * over).clamp(-1.0, 2.0);
    if over >= 0.0 && wt <= tw - LIGHT_LB {
        s += LIGHT;
    }
    // Another sport: length and feet (track, basketball), leverage and
    // power (wrestling, the throws), hands and hips (baseball).
    // The one that says most counts, so a second sport adds nothing.
    s += q
        .sports
        .all()
        .map(|x| match x {
            Sport::Track | Sport::Basketball => 0.75,
            Sport::Wrestling | Sport::Throws => 0.5,
            Sport::Baseball => 0.25,
        })
        .fold(0.0, f64::max);
    // Grown past a boy his age in the year (NR13).
    if let Some(g) = growth(w, i) {
        s += (GREW_PER_INCH * g.past()).clamp(0.0, GREW_MAX);
    }
    // A parent who played.
    s += match q.family.bloodline {
        Bloodline::NflPlayer => 1.0,
        Bloodline::CollegePlayer => 0.5,
        Bloodline::None => 0.0,
    };
    Some(s)
}

/// The signs in words, the strongest first (for an assignment's reason and
/// Find recruits' "Signs of growth" view).
pub fn words(w: &World, i: usize) -> Vec<String> {
    let q = &w.people[i];
    let mut v: Vec<String> = Vec::new();
    if let Some(g) = growth(w, i).filter(|g| g.past() >= GREW_PAST) {
        v.push(format!("grew {} in in a year (a boy his age, about {:.1})", g.inches.round(), g.typical));
    }
    let (ht, wt) = super::file::listed(&q.player);
    let (th, tw, _) = typical_body(Level::HS, q.player.position);
    if ht >= th + 1.0 {
        v.push(if wt <= tw - LIGHT_LB { "long and still light" } else { "long for his spot" }.into());
    }
    if q.born != crate::calendar::born::UNKNOWN {
        let age = (crate::calendar::Date::ymd(q.class_of - 1, 9, 1).0 - q.born.0) as f64 / 365.25;
        if age < 17.25 {
            v.push("young for his class".into());
        }
    }
    for x in q.sports.all() {
        match x {
            Sport::Track => v.push("runs track".into()),
            Sport::Throws => v.push("throws the shot".into()),
            Sport::Basketball => v.push("plays basketball".into()),
            Sport::Wrestling => v.push("wrestles".into()),
            Sport::Baseball => {}
        }
    }
    match q.family.bloodline {
        Bloodline::NflPlayer => v.push("father played in the NFL".into()),
        Bloodline::CollegePlayer => v.push("father played in college".into()),
        Bloodline::None => {}
    }
    v
}
