//! The national power schools (national recruiting NR2,
//! `docs/design/national-recruiting.md`): IMG Academy, Mater Dei, St. John
//! Bosco, St. Thomas Aquinas and the other high schools that draw kids from
//! many states (`high_school::NATIONAL_POWERHOUSES`, `HighSchool::national`).
//!
//! - **A node on your map:** at the February meeting your coordinator reads
//!   each national school as its own node, the talent it sent out at your
//!   level and your pull on its kids (`pull::Read::powers`). One worth a
//!   place on the map, far from campus and in an area your men don't work,
//!   gets a stop: in the spring a man flies there for a day and spends it
//!   at that one school, seeing its prospects at your level
//!   (`week::plan`, `Road::power`).
//! - **Crowded standing:** every staff comes through, so its head coach
//!   knows dozens of programs and his attention is split. Getting to Known
//!   comes as it does anywhere; past Known, a contact counts the share of
//!   his attention a staff gets among the others Known with him (`split`),
//!   for your staff and the AI's alike. The count is the world's, taken on
//!   the first of each month (`count`, `Ai::crowd`).
//! - **Word travels to its kids' homes:** word from a national school
//!   reaches its own area and the home areas of its kids from away, where
//!   their old schools are (`home_areas`, `word::spread_words`), so a find
//!   there opens doors in three states.
//!
//! The sizes are the build's picks (proposed, not confirmed).

use crate::same::Same;
use std::collections::HashMap;

use super::people::{self, Who};
use super::standing::{self, Level};
use crate::world::{Stage, World};

/// Staffs a head coach keeps up with closely: past Known, a contact
/// counts this many over the staffs Known with him, when more are
/// (proposed, not confirmed).
pub const CROWD_REF: f32 = 12.0;
/// The least share of his attention a contact past Known still gets
/// (proposed, not confirmed).
pub const CROWD_MIN: f32 = 0.25;
/// The home areas word from a national school reaches besides its own: its
/// kids from away's old schools, the most kids first (proposed, not
/// confirmed: the design's "three states").
pub const HOME_AREAS: usize = 3;
/// Days before your coordinator sends a man back to a national school whose
/// area your men worked (the metro trip's six weeks, `plan::METRO_GAP`).
pub const STOP_GAP: i32 = 42;
/// The most prospects a man sees in his day at a national school
/// (proposed, not confirmed).
pub const STOP_KIDS: usize = 12;

/// Whether a high school is a national power.
pub fn is_power(w: &World, h: usize) -> bool {
    w.high_schools.get(h).is_some_and(|s| s.national)
}

/// The national school a person coaches at, if any.
pub fn school_of(w: &World, who: Who) -> Option<usize> {
    match who {
        Who::Coach(_) => people::school(w, who).filter(|&h| is_power(w, h)),
        _ => None,
    }
}

/// The college staffs Known or better with a national school's head coach
/// this month (the world's count, your seat's staff left out: it reads its
/// own standing on top).
pub fn crowd(w: &World, h: usize) -> u16 {
    w.ground.ai.crowd.iter().find(|x| x.0 as usize == h).map_or(0, |x| x.1)
}

/// The share of his attention a contact past Known gets: all of it while
/// he knows a dozen staffs or fewer, down to a quarter.
pub fn split(w: &World, who: Who) -> f32 {
    match school_of(w, who) {
        Some(h) => {
            let n = f32::from(crowd(w, h));
            if n <= CROWD_REF { 1.0 } else { (CROWD_REF / n).max(CROWD_MIN) }
        }
        None => 1.0,
    }
}

/// A gain at a crowded school: in full up to Known, the rest at his
/// attention's share.
pub fn crowded(points: f32, by: f32, split: f32) -> f32 {
    if by <= 0.0 || split >= 1.0 {
        return by;
    }
    let floor = Level::Known.floor();
    let below = (floor - points).clamp(0.0, by);
    below + (by - below) * split
}

/// The first of each month: how many college staffs stand Known or better
/// with each national school's head coach, from the world's own standing
/// (day one and the AI's worked ties, `standing::base`). Your seat's
/// program is left out, so a world plays the same with your ground on or
/// off.
pub(crate) fn count(w: &mut World) {
    let seat = super::ai::seat_college(w);
    let mut out: Vec<(u32, u16)> = Vec::new();
    for h in 0..w.high_schools.len() {
        if !is_power(w, h) {
            continue;
        }
        let Some(who) = people::head_coach_of(w, h) else { continue };
        let known = Level::Known.floor();
        let n = (0..w.programs.len())
            .filter(|&p| Some(p) != seat && w.programs[p].plays(w.year))
            .filter(|&p| standing::holders(w, p).into_iter().any(|x| standing::base(w, who, x) >= known))
            .count();
        let n = n.min(u16::MAX as usize) as u16;
        out.push((h as u32, n));
    }
    w.ground.ai.crowd = out;
}

/// The national schools worth a spring stop for your program (the
/// February meeting, `staff::beats::propose`): far from campus, in an area
/// not on the map (the week's flights or the map's size left it off), and
/// worth as much alone as the last area the map kept, its board need three
/// times over as an area's. The best first.
pub fn stops(
    w: &World,
    prog: usize,
    read: &crate::world::ground::staff::pull::Read,
    kept: &[u16],
    last_kept: f64,
    need_at: impl Fn(usize) -> f64,
) -> Vec<u32> {
    read.powers
        .iter()
        .filter(|x| {
            let s = &w.high_schools[x.0];
            super::areas::trip_to_area(w, prog, s.ground_area).flight() && !kept.contains(&s.ground_area)
        })
        .filter(|x| x.1 > 0.0 && 3.0 * need_at(x.0) + x.1 >= last_kept)
        .map(|x| x.0 as u32)
        .collect()
}

/// The home areas of a school's kids from away, the areas with the most
/// first: each kid's old school (the last school on his high school lines
/// that isn't this one), else, for a boarder who came at 14 from another
/// state with no line elsewhere, the richest area of his home state (the
/// world keeps no hometown for him: the build's pick, proposed, not
/// confirmed).
pub fn home_areas(w: &World, h: usize) -> Vec<u16> {
    let Some(s) = w.high_schools.get(h) else { return Vec::new() };
    let mut by: HashMap<u16, u32> = HashMap::new();
    let mut talent: Option<Vec<f32>> = None;
    for &i in &s.roster {
        let Some(p) = w.people.get(i) else { continue };
        if p.stage != Stage::HighSchool || p.hs != h {
            continue;
        }
        let old = p.hs_lines.iter().rev().map(|l| l.school as usize).find(|&o| o != h);
        let area = match old.and_then(|o| w.high_schools.get(o)) {
            Some(o) => Some(o.ground_area),
            None if p.home_state != s.state => {
                let t = talent.get_or_insert_with(|| area_talent(w));
                super::areas::in_state(p.home_state)
                    .iter()
                    .copied()
                    .max_by(|a, b| t[*a as usize].same_cmp(&t[*b as usize]).then(b.cmp(a)))
            }
            None => None,
        };
        if let Some(a) = area.filter(|&a| a != s.ground_area) {
            *by.entry(a).or_default() += 1;
        }
    }
    let mut v: Vec<(u32, u16)> = by.into_iter().map(|(a, n)| (n, a)).collect();
    v.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
    v.into_iter().take(HOME_AREAS).map(|x| x.1).collect()
}

/// Each area's talent (GR27's weighting, `standing::talents`).
fn area_talent(w: &World) -> Vec<f32> {
    let per = standing::talents(w);
    let mut out = vec![0.0f32; super::areas::table().len()];
    for (h, s) in w.high_schools.iter().enumerate() {
        out[s.ground_area as usize] += per.get(h).copied().unwrap_or(0.0);
    }
    out
}

/// The prospects a man sees in his day at a national school: its kids of
/// the classes still to sign who count at your level (a full kid or more
/// at your level's weight for his stars), the most stars first.
pub fn prospects(w: &World, prog: usize, h: usize) -> Vec<usize> {
    let Some(s) = w.high_schools.get(h) else { return Vec::new() };
    let level = super::ai::class_of(w.programs[prog].division);
    let next = crate::world::front_office::college::next_class(w);
    let mut v: Vec<(u8, u32, usize)> = s
        .roster
        .iter()
        .filter_map(|&i| w.people.get(i).map(|p| (i, p)))
        .filter(|(_, p)| p.stage == Stage::HighSchool && p.hs == h && p.class_of >= next)
        .filter(|(_, p)| p.cal.signed.is_none() && super::ai::talent_weight(level, p.stars) >= 1.0)
        .map(|(i, p)| (p.stars, p.player.id, i))
        .collect();
    v.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
    v.into_iter().take(STOP_KIDS).map(|x| x.2).collect()
}

/// A national school's head coach in your why: "he knows 31 programs, yours
/// since April 2027", or "he knows 31 programs" before you're one of them.
pub fn why_words(w: &World, prog: usize, who: Who) -> Option<String> {
    let h = school_of(w, who)?;
    if people::head_coach_of(w, h) != Some(who) {
        return None;
    }
    let (pts, holder) = standing::staff(w, prog, who);
    let mine = Level::of(pts) >= Level::Known;
    let n = crowd(w, h) as usize + usize::from(mine);
    if n < 2 {
        return None;
    }
    let since = w.ground.get(who, holder).and_then(|m| m.known_since);
    Some(match (mine, since) {
        (true, Some(d)) => {
            format!("he knows {n} programs, yours since {} {}", crate::calendar::month_name(d.month()), d.parts().0)
        }
        (true, None) => format!("he knows {n} programs, yours among them"),
        (false, _) => format!("he knows {n} programs"),
    })
}

/// "Coach Smith is Known with 31 programs, us among them": a stop's line.
pub fn crowd_words(w: &World, prog: usize, h: usize) -> String {
    let Some(who) = people::head_coach_of(w, h) else { return String::new() };
    let mine = standing::level(w, prog, who) >= Level::Known;
    let n = crowd(w, h) as usize + usize::from(mine);
    let name = people::name(w, who);
    let last = crate::world::names::surname_of(&name);
    if mine {
        format!("Coach {last} knows {n} programs, us among them")
    } else {
        format!("Coach {last} knows {n} programs, not us yet")
    }
}
