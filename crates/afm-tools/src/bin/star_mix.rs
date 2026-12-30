//! Squad star mixes and roster sizes (minor bug 17): each group's average
//! college roster by the services' stars, walk-ons and squad size, the
//! signing classes' stars by level, and the scholarship signees from high
//! school the services never rated.
//! Usage: star_mix <world file> [days] | star_mix build <seed> <history years> [scale]
//! (`build` plays the history on the stand-in, as `AFM_ENGINE_FROM=2100`;
//! `AFM_SAVE=path` writes the built world; `days` plays that many days on
//! before counting, to see the fall roster). The speed section (speed
//! update S5-S7) reads the class still in high school: who has a recorded
//! time, and what the fastest 1 in 100 at each position with below-average
//! film got in stars and offers.

use afm_engine::same::Same;
use afm_engine::world::data::{Division, HISTORY_LAST};
use afm_engine::world::program::Program;
use afm_engine::world::{Stage, World, WorldOptions};
use std::collections::BTreeMap;

/// A group of programs by conference and level.
type Group = (&'static str, fn(&Program) -> bool);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let w: World = if args.get(1).map(String::as_str) == Some("build") {
        let seed = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2026);
        let years = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(8);
        let scale = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(1.0);
        World::new(WorldOptions {
            seed,
            history_years: years,
            scale,
            engine_from: Some(2100),
            hs_engine_years: Some(0),
            ..WorldOptions::default()
        })
    } else {
        let mut w = afm_engine::save::open_world(std::path::Path::new(&args[1])).expect("read the world");
        for _ in 0..args.get(2).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0) {
            w.advance_day();
        }
        w
    };
    if let Ok(path) = std::env::var("AFM_SAVE") {
        afm_engine::save::write_world(&w, std::path::Path::new(&path), "star_mix", "star_mix", None).expect("write");
    }
    println!("{:?}, year {}", w.today, w.year);
    let stars = |p: &afm_engine::world::Person| if p.player.position.is_specialist() { p.camp_stars } else { p.stars };
    let groups: [Group; 6] = [
        ("SEC", |p| p.conference == "SEC"),
        ("Big Ten", |p| p.conference == "Big Ten"),
        ("Big 12/ACC", |p| p.conference == "Big 12" || p.conference == "ACC"),
        ("Group of 5", |p| {
            p.division == Division::FBS
                && !afm_engine::world::ncaa::service_academy(p)
                && ["American", "AAC", "Mountain West", "Sun Belt", "MAC", "C-USA", "CUSA"]
                    .contains(&p.conference.as_str())
        }),
        // Army, Navy and Air Force, apart from the Group of 5 they play in:
        // no athletic scholarships, five years of service after.
        ("Academies", afm_engine::world::ncaa::service_academy),
        ("FCS", |p| p.division == Division::FCS),
    ];
    // Per program: [5,4,3,2,0 stars], walk-ons, unrated scholarship players
    // from high school, squad, signed and not enrolled (of them early enrollees).
    let mut rows = vec![[0u32; 10]; w.programs.len()];
    for p in &w.people {
        if p.stage != Stage::College
            && let Some(s) = p.cal.signed
        {
            rows[s.program][8] += 1;
            rows[s.program][9] += s.early_enrollee as u32;
        }
        if p.stage != Stage::College {
            continue;
        }
        let Some(j) = p.college else { continue };
        let r = &mut rows[j];
        let s = stars(p);
        r[match s {
            5 => 0,
            4 => 1,
            3 => 2,
            2 => 3,
            _ => 4,
        }] += 1;
        if p.walk_on {
            r[5] += 1;
        } else if s == 0 && !p.juco && p.transfers == 0 {
            r[6] += 1;
        }
        r[7] += 1;
    }
    println!(
        "{:<12} {:>5} {:>5} {:>5} {:>5} {:>5} {:>8} {:>9} {:>6} {:>6} {:>5}",
        "group", "5*", "4*", "3*", "2*", "0*", "walk-on", "unr.schol", "squad", "signed", "early"
    );
    for (name, f) in groups {
        let teams: Vec<usize> = (0..w.programs.len()).filter(|&j| f(&w.programs[j])).collect();
        let n = teams.len().max(1) as f64;
        let avg = |k: usize| teams.iter().map(|&j| rows[j][k] as f64).sum::<f64>() / n;
        println!(
            "{:<12} {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>8.1} {:>9.1} {:>6.1} {:>6.1} {:>5.1}  ({} teams)",
            name,
            avg(0),
            avg(1),
            avg(2),
            avg(3),
            avg(4),
            avg(5),
            avg(6),
            avg(7),
            avg(8),
            avg(9),
            teams.len()
        );
    }
    for name in ["South Carolina", "Alabama", "Georgia", "Vanderbilt", "Michigan", "Purdue", "Memphis", "Montana"] {
        if let Some(j) = w.programs.iter().position(|p| p.real_name == name) {
            let r = rows[j];
            println!(
                "{:<12} {:>5} {:>5} {:>5} {:>5} {:>5} {:>8} {:>9} {:>6} {:>6} {:>5}",
                &name[..name.len().min(12)],
                r[0],
                r[1],
                r[2],
                r[3],
                r[4],
                r[5],
                r[6],
                r[7],
                r[8],
                r[9]
            );
        }
    }
    // The last four classes' scholarship signees from high school by the
    // group of their first school, a school's average (the composite's
    // counts are signees, not squads).
    println!("\nscholarship signees of the classes {}-{} a school (no specialists):", w.year - 4, w.year - 1);
    println!("{:<12} {:>5} {:>5} {:>5} {:>5} {:>5}", "group", "5*", "4*", "3*", "2*", "0*");
    for (name, f) in groups {
        let teams = (0..w.programs.len()).filter(|&j| f(&w.programs[j])).count();
        let mut c = [0u32; 6];
        for p in &w.people {
            if p.class_of < w.year - 4
                || p.class_of > w.year - 1
                || p.walk_on
                || p.juco
                || p.player.position.is_specialist()
            {
                continue;
            }
            let Some(&j) = p.path.first() else { continue };
            if f(&w.programs[j]) {
                c[stars(p).min(5) as usize] += 1;
            }
        }
        let n = teams.max(1) as f64;
        let a = |k: usize| c[k] as f64 / n;
        println!("{:<12} {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1}", name, a(5), a(4), a(3), a(2), a(0));
    }
    // Where the four-stars signed, and what they turned down (the offers
    // of their last recruiting stage), by the group of their first school.
    let p4 = |j: usize| ["SEC", "Big Ten", "Big 12", "ACC"].contains(&w.programs[j].conference.as_str());
    println!(
        "\nfour-star signees of the classes {}-{}: n, with a Power 4 offer, offers, late (February) deciders, summer commits:",
        w.year - 4,
        w.year - 1
    );
    for (name, f) in groups {
        let (mut n, mut with, mut offers, mut late, mut summer) = (0u32, 0u32, 0usize, 0u32, 0u32);
        for p in &w.people {
            if p.class_of < w.year - 4
                || p.class_of > w.year - 1
                || p.walk_on
                || p.juco
                || p.stars != 4
                || p.player.position.is_specialist()
            {
                continue;
            }
            let Some(&j) = p.path.first() else { continue };
            if !f(&w.programs[j]) {
                continue;
            }
            n += 1;
            with += p.cal.offers.iter().any(|&o| o != j && p4(o)) as u32;
            offers += p.cal.offers.len();
            late += matches!(p.cal.commit_timing, Some(afm_engine::world::CommitTiming::Late)) as u32;
            summer += matches!(p.cal.commit_timing, Some(afm_engine::world::CommitTiming::Summer(_))) as u32;
        }
        println!(
            "{:<12} {:>5} {:>5} {:>6.1} {:>5} {:>5}",
            name,
            n,
            with,
            offers as f64 / n.max(1) as f64,
            late,
            summer
        );
    }
    // The squad by class (seasons since his high school class): real
    // (ESPN 2026) Army and Navy 67 freshmen, 48.5 sophomores, 39 juniors,
    // 37.5 seniors; a Group of 5 school about 41, 20, 20, 29.
    println!("\nsquad a school by seasons since his high school class (0 = freshman):");
    println!("{:<12} {:>5} {:>5} {:>5} {:>5} {:>5}", "group", "0", "1", "2", "3", "4+");
    for (name, f) in groups {
        let teams = (0..w.programs.len()).filter(|&j| f(&w.programs[j])).count();
        let mut c = [0u32; 5];
        for p in &w.people {
            if p.stage != Stage::College {
                continue;
            }
            let Some(j) = p.college else { continue };
            if f(&w.programs[j]) {
                c[(w.year - p.class_of).clamp(0, 4) as usize] += 1;
            }
        }
        let n = teams.max(1) as f64;
        let a = |k: usize| c[k] as f64 / n;
        println!("{:<12} {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1}", name, a(0), a(1), a(2), a(3), a(4));
    }
    // The three-star signees' other offers (the academies' gap of PR 1230):
    // n, offers a man, with another FBS offer (no academy), with a Power 4
    // offer, with an FCS offer, the school's offer his only one.
    println!(
        "\nthree-star signees of the classes {}-{}: n, offers, other FBS, Power 4, FCS, only offer:",
        w.year - 4,
        w.year - 1
    );
    for (name, f) in groups {
        let (mut n, mut offers, mut fbs, mut with, mut fcs, mut only) = (0u32, 0usize, 0u32, 0u32, 0u32, 0u32);
        for p in &w.people {
            if p.class_of < w.year - 4
                || p.class_of > w.year - 1
                || p.walk_on
                || p.juco
                || p.stars != 3
                || p.player.position.is_specialist()
            {
                continue;
            }
            let Some(&j) = p.path.first() else { continue };
            if !f(&w.programs[j]) {
                continue;
            }
            n += 1;
            offers += p.cal.offers.len();
            let other = |o: usize| o != j;
            fbs += p.cal.offers.iter().any(|&o| {
                other(o)
                    && w.programs[o].division == Division::FBS
                    && !afm_engine::world::ncaa::service_academy(&w.programs[o])
            }) as u32;
            with += p.cal.offers.iter().any(|&o| other(o) && p4(o)) as u32;
            fcs += p.cal.offers.iter().any(|&o| other(o) && w.programs[o].division == Division::FCS) as u32;
            only += p.cal.offers.iter().all(|&o| o == j) as u32;
        }
        println!(
            "{:<12} {:>5} {:>6.1} {:>5} {:>5} {:>5} {:>5}",
            name,
            n,
            offers as f64 / n.max(1) as f64,
            fbs,
            with,
            fcs,
            only
        );
    }
    // Why the academies' three-stars with a Power 4 offer chose them: the
    // seven reasons at the academy less at his best Power 4 offer, read
    // today (close, playing time, money, development, name, academics, rest).
    let mut gap = [0.0f64; 7];
    let mut gn = 0u32;
    for (i, p) in w.people.iter().enumerate() {
        if p.class_of < w.year - 4 || p.class_of > w.year - 1 || p.walk_on || p.stars != 3 {
            continue;
        }
        let Some(&j) = p.path.first() else { continue };
        if !afm_engine::world::ncaa::service_academy(&w.programs[j]) {
            continue;
        }
        let r = afm_engine::world::front_office::college::reasons(&w, i, j);
        let best = p
            .cal
            .offers
            .iter()
            .filter(|&&o| o != j && p4(o))
            .map(|&o| afm_engine::world::front_office::college::reasons(&w, i, o))
            .max_by(|a, b| a.iter().map(|x| x.0).sum::<f64>().same_cmp(&b.iter().map(|x| x.0).sum::<f64>()));
        if let Some(b) = best {
            gn += 1;
            for k in 0..7 {
                gap[k] += r[k].0 - b[k].0;
            }
        }
    }
    let g = |k: usize| gap[k] / gn.max(1) as f64;
    println!(
        "\nacademy three-stars with a Power 4 offer ({gn}), academy less Power 4: close {:.2} play {:.2} money {:.2} dev {:.2} name {:.2} acad {:.2} rest {:.2}",
        g(0),
        g(1),
        g(2),
        g(3),
        g(4),
        g(5),
        g(6)
    );
    // Each school's newcomers and leavers a season over the last four
    // seasons, from the coaches they played under: high school signees on
    // scholarship and walk-ons, junior college players and transfers in,
    // and transfers out (the world drops those who left football, so the
    // others who left can't be counted here).
    println!("\nnewcomers and leavers a school a season, {}-{}:", w.year - 4, w.year - 1);
    println!("{:<12} {:>6} {:>6} {:>6} {:>6} {:>6}", "group", "hs sch", "hs w-o", "juco", "tr in", "tr out");
    for (name, f) in groups {
        let teams = (0..w.programs.len()).filter(|&j| f(&w.programs[j])).count();
        let mut c = [0u32; 5];
        for p in &w.people {
            let mut seen: Vec<(usize, i32, i32)> = Vec::new();
            for &(y, j, _, _) in &p.college_staff {
                match seen.iter_mut().find(|s| s.0 == j) {
                    Some(s) => s.2 = s.2.max(y),
                    None => seen.push((j, y, y)),
                }
            }
            for (k, &(j, first, last)) in seen.iter().enumerate() {
                if !f(&w.programs[j]) {
                    continue;
                }
                if (w.year - 4..w.year).contains(&first) {
                    let from_juco = k > 0 && w.programs[seen[k - 1].0].division == Division::JUCO;
                    c[if from_juco || k == 0 && p.juco {
                        2
                    } else if k > 0 {
                        3
                    } else if p.walk_on && p.path.len() == 1 {
                        1
                    } else {
                        0
                    }] += 1;
                }
                if (w.year - 5..w.year - 1).contains(&last) && k + 1 < seen.len() {
                    c[4] += 1;
                }
            }
        }
        let n = 4.0 * teams.max(1) as f64;
        let a = |k: usize| c[k] as f64 / n;
        println!("{:<12} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>6.1}", name, a(0), a(1), a(2), a(3), a(4));
    }
    // The last four signing classes: where each star tier went.
    println!("\nhigh school signees of the classes {}-{} by stars and level:", w.year - 4, w.year - 1);
    let levels = [Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO];
    let mut by = [[0u32; 7]; 6];
    for p in &w.people {
        if p.class_of < w.year - 4 || p.class_of > w.year - 1 || p.player.position.is_specialist() {
            continue;
        }
        let s = p.stars.min(5) as usize;
        let col = p.path.first().map_or(6, |&j| levels.iter().position(|&d| d == w.programs[j].division).unwrap_or(6));
        by[5 - s][col] += 1;
    }
    println!(
        "{:<6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>7}",
        "stars", "FBS", "FCS", "D2", "NAIA", "D3", "JUCO", "none"
    );
    for (k, r) in by.iter().enumerate() {
        println!("{:<6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>7}", 5 - k, r[0], r[1], r[2], r[3], r[4], r[5], r[6]);
    }
    // Dynasties and parity (A6) against real: the most titles in any 15
    // years (real 6, Alabama 2009-2023), the champions of the last 15 years
    // (real 8), and titles by today's group (real 1996-2025: SEC 15).
    let fbs_in = |p: &Program, y: i32| {
        (if y <= HISTORY_LAST { p.real_status(y).map_or(p.division, |s| s.0) } else { p.division }) == Division::FBS
    };
    let champs: BTreeMap<i32, (usize, u32)> = w
        .programs
        .iter()
        .flat_map(|p| {
            p.seasons.iter().filter(|s| s.national_title && fbs_in(p, s.year)).map(move |s| (s.year, (p.id, s.losses)))
        })
        .collect();
    let years: Vec<i32> = champs.keys().copied().collect();
    let mut most = (0usize, 0usize, 0i32);
    for (k, &y0) in years.iter().enumerate() {
        let window: Vec<usize> = years[k..].iter().filter(|&&y| y < y0 + 15).map(|y| champs[y].0).collect();
        for &j in &window {
            let n = window.iter().filter(|&&x| x == j).count();
            if n > most.0 {
                most = (n, j, y0);
            }
        }
    }
    let last15: Vec<(usize, u32)> = champs.values().rev().take(15).copied().collect();
    let mut distinct: Vec<usize> = last15.iter().map(|x| x.0).collect();
    distinct.sort();
    distinct.dedup();
    println!(
        "\ntitles {}-{}: most in any 15 years {} ({} from {}; real 6); champions in the last 15 years {} (real 8); unbeaten {} of {}",
        years.first().copied().unwrap_or(0),
        years.last().copied().unwrap_or(0),
        most.0,
        w.programs[most.1].real_name,
        most.2,
        distinct.len(),
        last15.iter().filter(|x| x.1 == 0).count(),
        last15.len()
    );
    let by_group: Vec<String> = groups
        .iter()
        .map(|(name, f)| {
            let n = champs.values().filter(|c| f(&w.programs[c.0])).count();
            format!("{name} {n}")
        })
        .collect();
    let mut by_team: BTreeMap<&str, usize> = BTreeMap::new();
    for c in champs.values() {
        *by_team.entry(w.programs[c.0].real_name.as_str()).or_default() += 1;
    }
    let mut by_team: Vec<(&str, usize)> = by_team.into_iter().collect();
    by_team.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("by group: {}", by_group.join(", "));
    println!("most titles: {}", by_team.iter().take(8).map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(", "));
    speed(&w);
    // Minor bug 48: the world's trades and comp picks a year (real 2021-25: 86-96 trades, 29-38 comp picks).
    let years: Vec<String> =
        w.market.years.iter().map(|m| format!("{} {} trades, {} comp", m.year, m.trades, m.comp_picks)).collect();
    println!("NFL market: {}", years.join("; "));
}

/// Speed update S5-S7: the senior class still in high school.
fn speed(w: &World) {
    use afm_engine::attributes::Attr;
    use afm_engine::positions::{POSITION_COUNT, Position};
    use afm_engine::world::times::{At, Timed};
    let class = w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.class_of).min().unwrap_or(w.year);
    let kids: Vec<&afm_engine::world::Person> =
        w.people.iter().filter(|p| p.stage == Stage::HighSchool && p.class_of == class).collect();
    let n = kids.len().max(1) as f64;
    let has = |p: &afm_engine::world::Person, f: &dyn Fn(&afm_engine::world::times::Time) -> bool| {
        w.times.of(p.player.id).iter().any(f)
    };
    let track = kids.iter().filter(|p| has(p, &|t| matches!(t.at, At::Meet | At::StateMeet))).count();
    let laser = kids.iter().filter(|p| has(p, &|t| t.timed == Timed::Laser)).count();
    let school = kids.iter().filter(|p| has(p, &|t| t.at == At::School)).count();
    let elec = kids.iter().filter(|p| has(p, &|t| t.timed != Timed::Hand)).count();
    println!(
        "\nspeed, class of {class} ({} kids): track times {:.1}%, laser (camps, showcases) {:.1}%, school forties {:.1}%, any electronic time {:.1}%",
        kids.len(),
        100.0 * track as f64 / n,
        100.0 * laser as f64 / n,
        100.0 * school as f64 / n,
        100.0 * elec as f64 / n
    );
    // The fastest 1 in 100 at each position by his true play speed, with film below his position's median.
    let mut stars = [0u32; 6];
    let (mut fast_n, mut offered, mut timed) = (0, 0, 0);
    for k in 0..POSITION_COUNT {
        let pos = Position::ALL[k];
        if pos.is_specialist() {
            continue;
        }
        let mut at: Vec<(f64, f64, &afm_engine::world::Person)> = kids
            .iter()
            .filter(|p| p.player.position == pos)
            .filter_map(|p| {
                let a = &p.player.attributes;
                let mix = afm_engine::body::play_speed(pos, a.get(Attr::Speed), a.get(Attr::Acceleration))?;
                Some((mix, p.last_performance.get().unwrap_or(p.player.overall()), *p))
            })
            .collect();
        if at.len() < 100 {
            continue;
        }
        let mut films: Vec<f64> = at.iter().map(|x| x.1).collect();
        films.sort_by(|a, b| a.same_cmp(b));
        let median = films[films.len() / 2];
        at.sort_by(|a, b| b.0.same_cmp(&a.0));
        let top = at.len() / 100;
        for &(_, film, p) in at.iter().take(top) {
            if film >= median {
                continue;
            }
            fast_n += 1;
            stars[(p.stars as usize).min(5)] += 1;
            offered +=
                usize::from(!p.cal.offers.is_empty() || !p.cal.early_offers.is_empty() || p.cal.signed.is_some());
            timed += usize::from(has(p, &|t| t.timed != Timed::Hand));
        }
    }
    println!(
        "fastest 1% at their position with below-median film: {fast_n}; timed {timed}; with an offer or signed {offered}; stars 0/2/3/4/5: {}/{}/{}/{}/{}",
        stars[0], stars[2], stars[3], stars[4], stars[5]
    );
}
