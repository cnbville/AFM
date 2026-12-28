//! High school staffs and strength programs (high school differences lane
//! HS4, `docs/design/high-school-differences.md`).
//!
//! A real high school's staff grows with its enrollment, its money and its
//! standing: Tennessee's 6A schools report nearly nine football assistants
//! and its 1A schools about half that (TSSAA, as a column on the
//! association's coaching counts read it). A big staff has a coach in every
//! position room; a small one's three or four teachers coach two rooms each,
//! and the room a coordinator didn't come up in gets him stretched.
//!
//! The weight room is its own job. In a 2024 survey of a Southwestern
//! state's athletic directors (245 schools), 62.9% had no dedicated strength
//! coach over the weight room and 9.4% of those who ran it held the CSCS. A
//! school's strength coach (a full-time strength and conditioning teacher, a
//! football assistant who runs the weight room on a stipend, or nobody: the
//! staff lifts the boys in PE) counts in the body's coaching as a college's
//! strength department does.
//!
//! Both are read around the high schools' typical staff and strength
//! program, player by player, so the level's average growth stays where it
//! was and only the spread between schools changes. Every size here is
//! proposed, not confirmed, until lane HS5 measures the world.

use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{GROUP_COUNT, Group};
use crate::world::departments::{Aide, Job};
use crate::world::high_school::HighSchool;
use crate::world::people::era_of;
use crate::world::season::key_uniform;

/// The position rooms a staff fills after its two coordinators, in the
/// order a real staff adds them (line coaches first, the quarterbacks with
/// the seventh man, the kickers last), then a second man in the big rooms.
/// `coach::Group` indices.
pub const ROOMS: [u8; 13] = [3, 4, 6, 5, 2, 1, 0, 7, 3, 4, 6, 2, 5];

/// The fewest and the most assistants a school keeps.
pub const STAFF_MIN: usize = 3;
pub const STAFF_MAX: usize = 15;

/// What a room without its own coach loses when its side's coordinator
/// covers it on top of his own (your own staff's rule,
/// `World::hs_staff_teaching`).
pub const STRETCH: f64 = 1.5;

/// A school's football assistants, coordinators included (proposed, not
/// confirmed): 3.5 + 1.9 ln(enrollment / 150) + 4 (resources - 0.4) + 2
/// (prestige - 0.3), rounded, 3 to 15. A 300-student rural school keeps
/// four, a 2,000-student suburban one nine, a powerhouse of 2,800 twelve or
/// thirteen (TSSAA: 6A nearly nine, 1A about half that).
pub fn staff_size(s: &HighSchool) -> usize {
    let e = (s.enrollment.max(60) as f64 / 150.0).same_ln();
    let n = 3.5 + 1.9 * e + 4.0 * (s.resources - 0.4) + 2.0 * (s.prestige - 0.3);
    (n.round().max(0.0) as usize).clamp(STAFF_MIN, STAFF_MAX)
}

/// Whether a staff of `n` assistants has a coach of its own for a group.
pub fn has_room(n: usize, g: Group) -> bool {
    ROOMS[..n.saturating_sub(2).min(ROOMS.len())].contains(&(g as u8))
}

/// The staff's teaching of a group at an AI school, before the typical
/// staff is read (`coaches` the world's): the room's own coach (the
/// position coaches the world draws, `4 + 12 x resources`) half and half
/// with the side's coordinator, as before; a room with no coach of its own
/// gets the coordinator who came up in it, or the coordinator stretched.
fn staff_raw(s: &HighSchool, coaches: &[crate::world::coach::Coach], n: usize, g: Group) -> (f64, f64) {
    let base = 4.0 + 12.0 * s.resources;
    let coord = if g == Group::Specialists {
        None
    } else if g.offense() {
        s.oc
    } else {
        s.dc
    };
    let teach = |c: usize| coaches[c].teaching(g);
    // Before HS4: every room had its coach.
    let old = coord.map_or(base, |c| 0.5 * teach(c) + 0.5 * base);
    let new = if has_room(n, g) {
        old
    } else {
        match coord {
            Some(c) if coaches[c].came_up == g => teach(c),
            Some(c) => teach(c) - STRETCH,
            None => base - STRETCH,
        }
    };
    (old, new)
}

/// The strength program's work at a school, in a head's points: its
/// strength coach for his share of the time, the football staff for the
/// rest at half its teaching above the floor (the staff lifting the boys in
/// PE), on the support departments' floor (`departments::LOW`).
pub fn strength_work(s: &HighSchool) -> f64 {
    let low = crate::world::departments::LOW;
    let staff = low + 0.5 * (4.0 + 12.0 * s.resources - low);
    match &s.strength {
        Some(a) => a.share as f64 * (a.rating as f64).max(low) + (1.0 - a.share as f64) * staff,
        None => staff,
    }
}

/// The season step's reads for every high school: the staff's teaching of
/// each group (AI schools; yours reads your own assistants), and the
/// strength program in points over the typical school's.
pub(crate) struct Reads {
    pub staff: Vec<[f64; GROUP_COUNT]>,
    pub strength: Vec<f64>,
}

/// Reads every school's staff and strength program around the typical
/// ones, weighted by the boys who develop this year (`role_of`), so the
/// high schools' mean growth stays where it was.
pub(crate) fn reads(w: &World, developing: &[bool]) -> Reads {
    let seat = w.seat_school();
    let mut staff = Vec::with_capacity(w.high_schools.len());
    let mut old = Vec::with_capacity(w.high_schools.len());
    for s in &w.high_schools {
        let n = staff_size(s);
        let mut a = [0.0; GROUP_COUNT];
        let mut b = [0.0; GROUP_COUNT];
        for g in Group::ALL {
            let (o, x) = staff_raw(s, &w.coaches, n, g);
            a[g as usize] = x;
            b[g as usize] = o;
        }
        staff.push(a);
        old.push(b);
    }
    let strength: Vec<f64> = w.high_schools.iter().map(strength_work).collect();
    // The typical staff and strength program, boy by boy.
    let (mut shift, mut n_staff, mut sum_str, mut n_str) = (0.0, 0.0, 0.0, 0.0);
    for (p, &on) in w.people.iter().zip(developing) {
        if !on || p.stage != crate::world::Stage::HighSchool {
            continue;
        }
        let Some(s) = staff.get(p.hs) else { continue };
        sum_str += strength[p.hs];
        n_str += 1.0;
        if seat != Some(p.hs) {
            let g = Group::of(p.player.position) as usize;
            shift += old[p.hs][g] - s[g];
            n_staff += 1.0;
        }
    }
    let shift = if n_staff > 0.0 { shift / n_staff } else { 0.0 };
    let typ = if n_str > 0.0 { sum_str / n_str } else { 0.0 };
    for row in staff.iter_mut() {
        for x in row.iter_mut() {
            *x += shift;
        }
    }
    Reads { staff, strength: strength.into_iter().map(|x| x - typ).collect() }
}

/// What the strength program adds to the body's coaching, a share of its
/// points over typical: the college step's strength share (0.4).
pub const STRENGTH_SHARE: f64 = 0.4;

/// What a point of the strength program adds to his own physical read:
/// a college strength department's slope (0.6 x `Support::zf`).
pub const STRENGTH_PHYSICAL: f64 = 0.06;

/// The share of a school's strength coach's time on football: 1 for a
/// full-time strength and conditioning teacher, a half for a football
/// assistant who runs the weight room on a stipend, 0 for none. A school's
/// place in line is its own (keyed); richer and bigger schools come first,
/// and the share of schools with one grows with the era (proposed, not
/// confirmed: 4% full-time and 17% in all in 1996, 12% and 37% from 2026,
/// the survey's 37.1% with a dedicated strength coach).
pub fn strength_share(s: &HighSchool, year: i32) -> f32 {
    let u = key_uniform(0x57E1_C0AC, s.id as u64);
    let big = (s.enrollment as f64 / 2500.0).min(1.0);
    // Centered on the world's typical school (resources about 0.38, a
    // third of the way to 2,500 students), so the shares hold nationally.
    let score = clamp(u - 0.35 * (s.resources - 0.38) - 0.25 * (big - 0.33), 0.0, 1.0);
    let era = era_of(year);
    let (full, any) = (0.04 + 0.08 * era, 0.17 + 0.20 * era);
    if score < full {
        1.0
    } else if score < any {
        0.5
    } else {
        0.0
    }
}

/// Each year's strength coaches (with the support market, `departments`):
/// a school keeps its man unless his post changes, he retires or he moves
/// on; a new man is drawn around what the school's money buys and the era
/// (proposed, not confirmed). Its own stream, so no other draw moves.
pub(crate) fn strength_coaches(w: &mut World) {
    let year = w.year;
    let mut rng = Rng::new(w.options.seed ^ 0x57E1_C0AC ^ (year as u32).wrapping_mul(7919));
    for h in 0..w.high_schools.len() {
        let share = strength_share(&w.high_schools[h], year);
        let keep = w.high_schools[h].strength.as_ref().is_some_and(|a| {
            let age = year - a.born;
            a.share == share && !(age >= 68 || (age >= 58 && rng.chance(0.08)) || rng.chance(0.1))
        });
        if share == 0.0 {
            w.high_schools[h].strength = None;
        } else if !keep {
            let res = w.high_schools[h].resources;
            let eth = crate::world::pro::scouts::staff_ethnicity(&mut rng, year);
            let born = year - rng.int(23, 55);
            let she = rng.chance(0.1);
            let name = crate::world::folk::cast::person_name(eth, born, she, &mut rng);
            let rating = clamp(rng.normal(7.5 + 3.5 * res + 1.5 * era_of(year), 2.8), 1.0, 20.0).round() as u8;
            // A teacher's salary for the full-time man, a coaching stipend
            // for the assistant who runs it.
            let pay = (if share >= 1.0 { 55_000.0 } else { 6_000.0 }) * crate::world::finance::data::coach_index(year);
            w.high_schools[h].strength = Some(Aide {
                job: Job::StrengthAssistant,
                name,
                she,
                rating,
                born,
                since: year,
                pay: pay as f32,
                share,
            });
        }
    }
}

/// Whether any school has its strength program drawn (an older file has
/// none until its first market).
pub(crate) fn drawn(w: &World) -> bool {
    w.high_schools.iter().any(|s| s.strength.is_some())
}
