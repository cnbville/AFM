//! Who changes FBS conference, measured (big leagues invite the right
//! schools, 2026-12-23): a world on the stand-in played on, then every FBS
//! school whose conference differs from its season before, from 2027, with
//! what it brought from its last three seasons: its record read against who
//! it played (`season_share`), that as a percentile of every FBS school's,
//! its fans against the league it joined. Grouped as `realign_real.py`
//! groups the real moves of 2005-2025 (`data/real-world/realign_real.json`):
//! into a power league from below, power to power, and below the power
//! leagues.
//! Usage: realign_check [seed] [history_years] [future_years] [scale]
//! (`AFM_LOAD=<world file>` reads a world instead, `AFM_PLAY=1` plays it on
//! `future_years`; `AFM_BUILT=<file>` writes the world as built and
//! `AFM_SAVE=<file>` as played; `AFM_READS=1` prints each league's best reads).

use afm_engine::world::data::Division;
use afm_engine::world::program::{Program, season_share};
use afm_engine::world::{World, WorldOptions};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(743);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
    let future: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(10);
    let scale: f64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(0.02);
    let w = match std::env::var("AFM_LOAD") {
        Ok(path) => {
            let mut w = afm_engine::save::read_world(std::path::Path::new(&path)).expect("read the world");
            // AFM_PLAY=1: play the loaded world on `future` seasons.
            if std::env::var("AFM_PLAY").is_ok() {
                for _ in 0..future {
                    w.advance_year();
                    eprintln!("season {} played", w.year - 1);
                }
            }
            w
        }
        Err(_) => {
            let opts = WorldOptions {
                seed,
                history_years: years,
                keep_game_log: false,
                scale,
                engine_from: Some(2100),
                ..Default::default()
            };
            let mut w = World::new_watched(opts, |w, secs| eprintln!("season {} built in {secs:.0}s", w.year - 1));
            // AFM_BUILT=<file>: the world as built, before it plays on.
            if let Ok(path) = std::env::var("AFM_BUILT") {
                afm_engine::save::write_world(&w, std::path::Path::new(&path), "realign_check", "built", None)
                    .expect("write the world");
            }
            for _ in 0..future {
                w.advance_year();
                eprintln!("season {} played", w.year - 1);
            }
            if let Ok(path) = std::env::var("AFM_SAVE") {
                afm_engine::save::write_world(&w, std::path::Path::new(&path), "realign_check", "now", None)
                    .expect("write the world");
            }
            w
        }
    };
    report(&w);
    if std::env::var("AFM_READS").is_ok() {
        reads(&w);
    }
}

/// Each league's best reads today: the five schools its members read
/// best, with the parts (`AFM_READS=1`).
fn reads(w: &World) {
    use afm_engine::world::finance::realign;
    // How the two levels' last three seasons meet: the Group of 5's best
    // against the power leagues' worst.
    let mut g5: Vec<(f64, &str)> = Vec::new();
    let mut p4: Vec<(f64, &str)> = Vec::new();
    for (p, x) in w.programs.iter().enumerate() {
        if x.division != Division::FBS || !x.plays(w.year) {
            continue;
        }
        let f = realign::form(x);
        if afm_engine::world::finance::college::tier(w, p, w.year) == 0 {
            p4.push((f, &x.real_name));
        } else {
            g5.push((f, &x.real_name));
        }
    }
    g5.sort_by(|a, b| b.0.total_cmp(&a.0));
    p4.sort_by(|a, b| a.0.total_cmp(&b.0));
    let show =
        |v: &[(f64, &str)]| v.iter().take(8).map(|x| format!("{} {:.2}", x.1, x.0)).collect::<Vec<_>>().join(", ");
    println!("\nlast three seasons' form, the Group of 5's best: {}", show(&g5));
    println!("the power leagues' worst: {}", show(&p4));
    println!("\nthe leagues' best reads in {}:", w.year);
    for d in &w.finance.deals {
        let mut r: Vec<(f64, usize, realign::Case)> = (0..w.programs.len())
            .filter(|&p| {
                let x = &w.programs[p];
                // As the league shops: a power school only for a power league.
                let power_school = afm_engine::world::finance::college::tier(w, p, w.year) == 0;
                x.division == Division::FBS
                    && x.conference != d.conference
                    && x.plays(w.year)
                    && (!power_school || power(&d.conference, w.year))
            })
            .filter_map(|p| realign::case(w, p, &d.conference, w.year).map(|c| (c.read, p, c)))
            .collect();
        r.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        println!("  {}:", d.conference);
        // A power league's best from below too.
        let below: Vec<&(f64, usize, realign::Case)> = r
            .iter()
            .filter(|x| power(&d.conference, w.year) && afm_engine::world::finance::college::tier(w, x.1, w.year) != 0)
            .take(4)
            .collect();
        for (_, p, c) in r.iter().take(6).chain(below) {
            println!(
                "    {} ({}): read {:.2} bar {:.2}, draw {:.2}, form {:.2}{}, schooling -{:.2}, {:.0} mi, ties {}, turf {}",
                w.programs[*p].real_name,
                w.programs[*p].conference,
                c.read,
                c.bar,
                c.draw,
                c.form,
                if c.above_lowest { "" } else { " (under the lowest)" },
                c.schooling,
                c.miles,
                c.ties,
                c.turf
            );
        }
    }
}

fn power(c: &str, y: i32) -> bool {
    match c {
        "SEC" | "Big Ten" | "Big 12" | "ACC" => true,
        "Pac-12" => y <= 2023,
        _ => false,
    }
}

fn season_of(p: &Program, y: i32) -> Option<&afm_engine::world::program::ProgramSeason> {
    p.seasons.iter().find(|s| s.year == y)
}

fn conf_of(p: &Program, y: i32) -> Option<(String, Division)> {
    let s = season_of(p, y)?;
    Some((s.conference.clone()?, s.division?))
}

/// The mean share of its three seasons before `y` (FBS seasons only).
fn last3(p: &Program, y: i32) -> Option<f64> {
    let s: Vec<f64> = (y - 3..y)
        .filter_map(|z| season_of(p, z))
        .filter(|s| s.division == Some(Division::FBS) && s.wins + s.losses > 0)
        .map(season_share)
        .collect();
    (!s.is_empty()).then(|| s.iter().sum::<f64>() / s.len() as f64)
}

/// A group of moves: its name, which moves are in it, the real line.
type Group = (&'static str, Box<dyn Fn(&Move) -> bool>, &'static str);

struct Move {
    year: i32,
    name: String,
    from: String,
    to: String,
    from_power: bool,
    to_power: bool,
    share3: Option<f64>,
    pct3: Option<f64>,
    fans_vs: f64,
    above_low: Option<bool>,
}

fn report(w: &World) {
    let last = w.programs.iter().flat_map(|p| p.seasons.iter().map(|s| s.year)).max().unwrap_or(0);
    let mut moves: Vec<Move> = Vec::new();
    for y in 2027..=last {
        let all3: Vec<f64> = w
            .programs
            .iter()
            .filter(|p| conf_of(p, y - 1).is_some_and(|c| c.1 == Division::FBS))
            .filter_map(|p| last3(p, y))
            .collect();
        for p in &w.programs {
            let (Some((was, wd)), Some((now, nd))) = (conf_of(p, y - 1), conf_of(p, y)) else { continue };
            if was == now || nd != Division::FBS {
                continue;
            }
            let mates: Vec<&Program> = w
                .programs
                .iter()
                .filter(|q| q.id != p.id)
                .filter(|q| conf_of(q, y).is_some_and(|c| c.0 == now) && conf_of(q, y - 1).is_some_and(|c| c.0 == now))
                .collect();
            let share3 = last3(p, y);
            let pct3 = share3.map(|s| all3.iter().filter(|&&a| a <= s).count() as f64 / all3.len().max(1) as f64);
            let low = mates.iter().filter_map(|q| last3(q, y)).fold(f64::INFINITY, f64::min);
            let fans = mates.iter().map(|q| q.fans).sum::<f64>() / mates.len().max(1) as f64;
            moves.push(Move {
                year: y,
                name: p.real_name.clone(),
                from: if wd == Division::FBS { was.clone() } else { format!("{was} ({wd:?})") },
                to: now.clone(),
                from_power: wd == Division::FBS && power(&was, y - 1),
                to_power: power(&now, y),
                share3,
                pct3,
                fans_vs: p.fans / fans.max(0.01),
                above_low: share3.filter(|_| low.is_finite()).map(|s| s >= low),
            });
        }
    }
    let seasons = (last - 2026).max(1);
    println!(
        "FBS moves {} over {seasons} seasons: {:.2} a season (real 2005-2025: 4.14)",
        moves.len(),
        moves.len() as f64 / seasons as f64
    );
    let groups: [Group; 3] = [
        (
            "into a power league from below",
            Box::new(|m| m.to_power && !m.from_power),
            "real 14 in 21 seasons, share3 0.717, pct 0.826, under half 0.071, under the league's lowest 0.0, crowd vs league 0.70",
        ),
        (
            "power to power",
            Box::new(|m| m.to_power && m.from_power),
            "real 21 in 21 seasons, share3 0.549, pct 0.570, under half 0.381, under the lowest 0.19, crowd 0.88",
        ),
        (
            "below the power leagues",
            Box::new(|m| !m.to_power),
            "real 50 in 21 seasons, share3 0.414, pct 0.368, under half 0.64, under the lowest 0.26, crowd 0.77",
        ),
    ];
    for (name, f, real) in groups.iter() {
        let ms: Vec<&Move> = moves.iter().filter(|m| f(m)).collect();
        let mean = |v: Vec<f64>| if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 };
        let share = mean(ms.iter().filter_map(|m| m.share3).collect());
        let pcts: Vec<f64> = ms.iter().filter_map(|m| m.pct3).collect();
        let pct = mean(pcts.clone());
        let under = mean(pcts.iter().map(|&p| if p < 0.5 { 1.0 } else { 0.0 }).collect());
        let low = mean(ms.iter().filter_map(|m| m.above_low).map(|a| if a { 0.0 } else { 1.0 }).collect());
        let mut fans: Vec<f64> = ms.iter().map(|m| m.fans_vs).collect();
        fans.sort_by(f64::total_cmp);
        let fans = fans.get(fans.len() / 2).copied().unwrap_or(f64::NAN);
        println!(
            "{name}: {} ({:.2} a season), share3 {share:.3}, pct {pct:.3}, under half {under:.3}, under the league's lowest {low:.3}, fans vs league {fans:.2}",
            ms.len(),
            ms.len() as f64 / seasons as f64
        );
        println!("  {real}");
    }
    println!("\nevery move:");
    for m in &moves {
        println!(
            "  {} {}: {} -> {} (share3 {}, pct {}, fans {:.2})",
            m.year,
            m.name,
            m.from,
            m.to,
            m.share3.map_or("-".into(), |s| format!("{s:.2}")),
            m.pct3.map_or("-".into(), |s| format!("{s:.2}")),
            m.fans_vs
        );
    }
    let mut confs: Vec<(String, usize)> = Vec::new();
    for p in w.programs.iter().filter(|p| p.division == Division::FBS && p.plays(w.year)) {
        match confs.iter_mut().find(|c| c.0 == p.conference) {
            Some(c) => c.1 += 1,
            None => confs.push((p.conference.clone(), 1)),
        }
    }
    confs.sort();
    println!("\nFBS leagues now: {}", confs.iter().map(|c| format!("{} {}", c.0, c.1)).collect::<Vec<_>>().join(", "));
    let dead: Vec<&str> = w
        .finance
        .deals
        .iter()
        .filter(|d| {
            !w.programs.iter().any(|p| p.conference == d.conference && p.division == Division::FBS && p.plays(w.year))
        })
        .map(|d| d.conference.as_str())
        .collect();
    println!("deals with no team playing: {}", if dead.is_empty() { "none".to_string() } else { dead.join(", ") });
}
