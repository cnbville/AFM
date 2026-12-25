//! Service academy squads and who leaves them: a world played on a year
//! a day at a time, every cadet who enters the transfer portal from Army,
//! Navy or Air Force by his year at the academy and the portal's reason,
//! every cadet who leaves at fall camp before his obligation, and each
//! squad by class at the end.
//! Usage: academy_check <world file> [days] | academy_check build <seed> <history years> [scale] [days]
//! (`build` plays the history on the stand-in, as `star_mix build`;
//! `days` defaults to 365).
//!
//! The option season by season (option offense OP2):
//! academy_check option build <seed> <history years> [scale] [engine from]
//! | academy_check option <world file> [seasons]
//! prints after each season what each academy ran, whose offense it is and
//! how it played (its games' own totals, when they ran on the engine), the
//! other schools that ran it, and at the end how the academies' head
//! coaches were hired. `engine from` is the first season on the engine
//! (default: none, every game on the stand-in).

use afm_engine::world::coach::Role;
use afm_engine::world::data::Division;
use afm_engine::world::{Stage, World, WorldOptions, option_staff};
use std::collections::{BTreeMap, HashSet};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("option") {
        return option(&args[2..]);
    }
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

/// The academies' head coaches as the seasons pass: who he is, whether he
/// comes from the option, and how often a search hired such a man.
#[derive(Default)]
struct Heads {
    now: BTreeMap<usize, usize>,
    hired: u32,
    from_it: u32,
}

/// The option season by season (`academy_check option`).
fn option(args: &[String]) {
    let num = |i: usize| args.get(i).and_then(|s| s.parse::<f64>().ok());
    let mut heads = Heads::default();
    if args.first().map(String::as_str) == Some("build") {
        let options = WorldOptions {
            seed: num(1).unwrap_or(2026.0) as u32,
            history_years: num(2).unwrap_or(30.0) as u32,
            scale: num(3).unwrap_or(0.05),
            engine_from: Some(num(4).unwrap_or(2100.0) as i32),
            hs_engine_years: Some(0),
            keep_game_log: true,
            ..WorldOptions::default()
        };
        World::new_watched(options, |w, secs| option_season(w, secs, &mut heads));
    } else {
        let mut w = afm_engine::save::read_world(std::path::Path::new(&args[0])).expect("read the world");
        w.after_load();
        w.options.keep_game_log = true;
        // Its next seasons are played on the match engine, as a save's are.
        w.options.engine_from = None;
        option_season(&w, 0.0, &mut heads);
        for _ in 0..num(1).unwrap_or(2.0) as u32 {
            let t = std::time::Instant::now();
            w.advance_year();
            option_season(&w, t.elapsed().as_secs_f64(), &mut heads);
        }
    }
    println!("\nacademy head coaches hired: {}, from the option {}", heads.hired, heads.from_it);
}

/// One season behind the world: each academy's offense and how it played,
/// then every other school that has the option in.
fn option_season(w: &World, secs: f64, heads: &mut Heads) {
    let season = w.game_log.games.iter().map(|g| g.year).max().unwrap_or(w.year);
    // How a program's offense played this season against its own level:
    // games, points for and against, pass plays, runs, rushing yards.
    let played = |j: usize| {
        let mut t = [0.0f64; 6];
        for g in w.game_log.games.iter().filter(|g| g.year == season && g.teams.contains(&j)) {
            let me = (g.teams[1] == j) as usize;
            let s = &g.stats[me];
            t[0] += 1.0;
            t[1] += g.score[me] as f64;
            t[2] += g.score[1 - me] as f64;
            t[3] += (s.att + g.stats[1 - me].sacks) as f64;
            t[4] += s.carries as f64;
            t[5] += s.rush_yards;
        }
        t
    };
    let line = |j: usize| {
        let [n, pf, pa, pass, run, yards] = played(j);
        if n == 0.0 {
            return "no games kept".to_string();
        }
        format!(
            "{:>4.1}-{:<4.1} points, {:>4.1}% passes, {:>5.1} rush yards",
            pf / n,
            pa / n,
            100.0 * pass / (pass + run).max(1.0),
            yards / n
        )
    };
    println!("{:?} (season {season}, {secs:.0} s)", w.today);
    for j in (0..w.programs.len()).filter(|&j| afm_engine::world::ncaa::service_academy(&w.programs[j])) {
        let prog = &w.programs[j];
        let head = prog.head_coach.map_or("no head coach".to_string(), |h| {
            if heads.now.insert(j, h).is_some_and(|old| old != h) {
                heads.hired += 1;
                heads.from_it += option_staff::from_it(w, h) as u32;
            }
            let c = &w.coaches[h];
            let since = c.job.filter(|x| x.role == Role::HeadCoach).map_or(0, |x| x.since);
            format!("{} since {since}{}", c.name, if option_staff::from_it(w, h) { ", from the option" } else { "" })
        });
        println!(
            "  {:<10} {:<13} known {:.2}  {}  ({head})",
            prog.real_name,
            format!("{:?}", prog.installed.offense()),
            prog.installed.off_known,
            line(j)
        );
    }
    let others: Vec<usize> = (0..w.programs.len())
        .filter(|&j| {
            let p = &w.programs[j];
            p.plays(w.year) && option_staff::runs_it(p) && !afm_engine::world::ncaa::service_academy(p)
        })
        .collect();
    let (fbs, small): (Vec<usize>, Vec<usize>) = others.iter().partition(|&&j| w.programs[j].division == Division::FBS);
    for &j in &fbs {
        println!("  also {:<18} {}", w.programs[j].real_name, line(j));
    }
    let names: Vec<&str> = small.iter().map(|&j| w.programs[j].real_name.as_str()).collect();
    println!("  other FBS {}, below FBS {}: {}", fbs.len(), small.len(), names.join(", "));
}
