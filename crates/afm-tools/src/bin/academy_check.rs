//! Service academy squads and who leaves them: a world played on a year
//! a day at a time, every cadet who enters the transfer portal from Army,
//! Navy or Air Force by his year at the academy and the portal's reason,
//! every cadet who leaves at fall camp before his obligation, and each
//! squad by class at the end.
//! Usage: academy_check <world file> [days] | academy_check build <seed> <history years> [scale] [days]
//! (`build` plays the history on the stand-in, as `star_mix build`;
//! `days` defaults to 365).

use afm_engine::world::{Stage, World, WorldOptions};
use std::collections::{BTreeMap, HashSet};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (mut w, days): (World, u32) = if args.get(1).map(String::as_str) == Some("build") {
        let seed = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2026);
        let years = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(5);
        let scale = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(0.25);
        let w = World::new(WorldOptions {
            seed,
            history_years: years,
            scale,
            engine_from: Some(2100),
            hs_engine_years: Some(0),
            ..WorldOptions::default()
        });
        (w, args.get(5).and_then(|s| s.parse().ok()).unwrap_or(365))
    } else {
        let w = afm_engine::save::read_world(std::path::Path::new(&args[1])).expect("read the world");
        (w, args.get(2).and_then(|s| s.parse().ok()).unwrap_or(365))
    };
    let academies: Vec<usize> =
        (0..w.programs.len()).filter(|&j| afm_engine::world::ncaa::service_academy(&w.programs[j])).collect();
    println!("{:?}, year {}; academies {:?}", w.today, w.year, academies);
    squads(&w, &academies);
    // (year at the academy, why) -> entrants; (year) -> left at camp.
    let mut entries: BTreeMap<(i32, String), u32> = BTreeMap::new();
    let mut left: BTreeMap<i32, u32> = BTreeMap::new();
    let mut seen: HashSet<u32> = HashSet::new();
    // (id, class) of each cadet on a roster the day before: the world
    // compacts its people (`World::compact`), so an index can change.
    let mut here: Vec<(u32, i32)> = Vec::new();
    for _ in 0..days {
        if w.today.day() == 1 || w.today.day() == 15 {
            plans(&w, &academies);
        }
        if w.today.month() == 3 && w.today.day() == 1 {
            applicants(&w, &academies);
        }
        here.clear();
        for &j in &academies {
            for &i in &w.programs[j].roster {
                let p = &w.people[i];
                if p.stage == Stage::College && p.college == Some(j) && p.cal.portal.is_none() {
                    here.push((p.player.id, p.class_of));
                }
            }
        }
        w.advance_day();
        let at: std::collections::HashMap<u32, usize> =
            w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
        for &(id, class_of) in &here {
            let Some(&i) = at.get(&id) else { continue };
            let p = &w.people[i];
            // His year at the academy in the football year the window
            // belongs to: the fall's season until the spring.
            let season = if w.today < w.dates.fall_camp { w.year - 1 } else { w.year };
            let year = season - class_of + 1;
            if let Some(e) = p.cal.portal
                && seen.insert(p.player.id)
            {
                *entries.entry((year, e.why.to_string())).or_default() += 1;
            } else if p.stage == Stage::Done
                && p.notes.last().is_some_and(|n| n.contains("before his service obligation"))
            {
                *left.entry(w.year - class_of + 1).or_default() += 1;
            }
        }
    }
    println!("\n{:?}: portal entrants from the academies over {days} days, by year at the academy", w.today);
    let mut by_year: BTreeMap<i32, u32> = BTreeMap::new();
    for ((y, why), n) in &entries {
        println!("  year {y}: {n:>3}  {why}");
        *by_year.entry(*y).or_default() += n;
    }
    let total: u32 = by_year.values().sum();
    println!("  by year {by_year:?}, total {total} ({:.1} an academy)", total as f64 / academies.len() as f64);
    println!("left at fall camp before the obligation, by year at the academy: {left:?}");
    squads(&w, &academies);
}

/// Each academy's class plan as its staff reads it today
/// (`front_office::college::outlook`): the places in the class, the room
/// under its squad, the men it expects back, and the signees it has.
fn plans(w: &World, academies: &[usize]) {
    for &j in academies {
        let o = afm_engine::world::front_office::college::outlook(w, j);
        let signed = w
            .people
            .iter()
            .filter(|p| p.cal.signed.is_some_and(|s| s.program == j && !s.walk_on) && p.college != Some(j))
            .count();
        let walk_ons = w
            .people
            .iter()
            .filter(|p| p.cal.signed.is_some_and(|s| s.program == j && s.walk_on) && p.college != Some(j))
            .count();
        println!(
            "  {:?} {:<10} class {} slots {:>3} room {:>3} back {:>6.1} signed {:>3} walk-ons {:>3}",
            w.today, w.programs[j].real_name, o.sign_year, o.slots, o.room, o.back, signed, walk_ons
        );
    }
}

/// Where the class signing this year went, the boys who applied to the
/// academies apart (`debug::academy_applicant`): by stars, signed at an
/// academy, at another FBS school, at another level, or not signed.
fn applicants(w: &World, academies: &[usize]) {
    use afm_engine::world::data::Division;
    let class = w.year;
    // (applied, stars) -> [academy, other FBS, other level, none]
    let mut at: BTreeMap<(bool, u8), [u32; 4]> = BTreeMap::new();
    for p in &w.people {
        let signed = p.cal.signed.map(|s| s.program).or(if p.stage == Stage::College { p.college } else { None });
        let in_class = p.class_of == class && matches!(p.stage, Stage::HighSchool | Stage::College);
        if !in_class {
            continue;
        }
        let k = match signed {
            Some(j) if academies.contains(&j) => 0,
            Some(j) if w.programs[j].division == Division::FBS => 1,
            Some(_) => 2,
            None => 3,
        };
        at.entry((afm_engine::debug::academy_applicant(p), p.stars)).or_default()[k] += 1;
    }
    println!("\n{:?}: class {class} by applied and stars: [academy, other FBS, other level, unsigned]", w.today);
    for ((applied, stars), n) in &at {
        println!("  applied {applied:<5} {stars} stars {n:?}");
    }
}

/// Each academy's squad by class (first-years to fifth-years).
fn squads(w: &World, academies: &[usize]) {
    let season = if w.today < w.dates.fall_camp { w.year - 1 } else { w.year };
    for &j in academies {
        let mut by: BTreeMap<i32, u32> = BTreeMap::new();
        let mut n = 0;
        for p in &w.people {
            if p.stage == Stage::College && p.college == Some(j) {
                *by.entry(season - p.class_of + 1).or_default() += 1;
                n += 1;
            }
        }
        println!("  {:<10} squad {n:>3}  by year {by:?}", w.programs[j].real_name);
    }
    // The cadets' weight to resign against the typical cadet's
    // (`ncaa::leave_weight`, 1 at the typical call to serve).
    let weights: Vec<f64> = w
        .people
        .iter()
        .filter(|p| p.stage == Stage::College && p.college.is_some_and(|j| academies.contains(&j)))
        .map(afm_engine::world::ncaa::leave_weight)
        .collect();
    if !weights.is_empty() {
        println!("  cadets' mean weight to resign {:.3}", weights.iter().sum::<f64>() / weights.len() as f64);
    }
}
