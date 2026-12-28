//! Real gaps, not ranks (recruit weights lane RW2): what the development
//! part reads at each FBS program, and where the blue chips sign.
//! Usage: dev_gap_check reads <world file>: every FBS program's pipeline
//!        (round-weighted picks a year) and head coach (standing), with the
//!        development part as the ranks read it and as the gaps read it.
//!        dev_gap_check play <world file> <classes>: plays the world on
//!        (games on the stand-in) to the day after the last of that many
//!        national signing days, then each class's five-stars and blue
//!        chips by school against the real marks (247Sports via
//!        `data/real-world/college_recruiting_classes.csv`, 2018-2026:
//!        five-stars at 13 to 25 schools a year, the top 10 classes 34-45%
//!        of the blue chips, the top 25 60-78%).
//!        `AFM_DEV_GAP=off` reads the ranks, the world before the lane.

use afm_engine::same::Same;
use afm_engine::world::data::Division;
use afm_engine::world::program::GradeCat;
use afm_engine::world::{Person, Stage, World};
use std::collections::BTreeMap;
use std::path::Path;

fn load(path: &str) -> World {
    let mut w = afm_engine::save::read_world(Path::new(path)).expect("read the world");
    w.after_load();
    w.options.engine_from = Some(2100);
    eprintln!("read, {:?}", w.today);
    w
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("reads") => reads(&load(&args[2])),
        Some("play") => {
            let mut w = load(&args[2]);
            let classes: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
            play(&mut w, classes);
        }
        _ => eprintln!("dev_gap_check reads <world> | play <world> <classes>"),
    }
}

fn pct(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(|a, b| a.same_cmp(b));
    if v.is_empty() {
        return 0.0;
    }
    v[((v.len() - 1) as f64 * q).round() as usize]
}

fn reads(w: &World) {
    let ranks = |j: usize| {
        let g = |c: GradeCat| w.programs[j].grades[c as usize] / 100.0;
        (g(GradeCat::ProPipeline) + g(GradeCat::CoachPrestige)) / 2.0
    };
    let mut rows: Vec<(usize, f64, f64, f64, f64)> = (0..w.programs.len())
        .filter(|&j| w.programs[j].division == Division::FBS)
        .map(|j| {
            let p = &w.programs[j];
            let picks = afm_engine::world::fortunes::pipeline(w, j, w.year - 1) / 4.0;
            let gap = afm_engine::world::dev_gap::base(p);
            (j, picks, ranks(j), gap, p.dev_gap[1] as f64)
        })
        .collect();
    rows.sort_by(|a, b| b.3.same_cmp(&a.3));
    println!("== FBS: development part, ranks against gaps ({} programs) ==", rows.len());
    println!("program | picks a year | pipeline gap | coach gap | ranks | gaps");
    for (k, r) in rows.iter().enumerate() {
        if k < 25 || k % 10 == 0 || k + 5 >= rows.len() {
            println!(
                "{:>3} {:<22} {:>5.1} {:>6.2} {:>6.2} | {:.3} | {:.3}",
                k + 1,
                w.program_name(r.0),
                r.1,
                w.programs[r.0].dev_gap[0],
                r.4,
                r.2,
                r.3
            );
        }
    }
    let mut picks: Vec<f64> = rows.iter().map(|r| r.1).collect();
    println!(
        "picks a year: p10 {:.1} p50 {:.1} p90 {:.1} max {:.1}",
        pct(&mut picks, 0.1),
        pct(&mut picks, 0.5),
        pct(&mut picks, 0.9),
        pct(&mut picks, 1.0)
    );
    for (name, k) in [("ranks", 2), ("gaps", 3)] {
        let mut v: Vec<f64> = rows.iter().map(|r| if k == 2 { r.2 } else { r.3 }).collect();
        v.sort_by(|a, b| a.same_cmp(b));
        let (fifth, fifteenth) = (v[v.len() - 5], v[v.len() - 15]);
        println!(
            "{name}: p10 {:.3} p25 {:.3} p50 {:.3} p75 {:.3} p90 {:.3} 5th {:.3} 15th {:.3} max {:.3}",
            pct(&mut v, 0.1),
            pct(&mut v, 0.25),
            pct(&mut v, 0.5),
            pct(&mut v, 0.75),
            pct(&mut v, 0.9),
            fifth,
            fifteenth,
            pct(&mut v, 1.0)
        );
    }
}

fn stars_of(p: &Person) -> u8 {
    if p.player.position.is_specialist() { p.camp_stars } else { p.stars }
}

/// One class's five-stars and blue chips by FBS school.
fn class(w: &World, c: i32) {
    let mut by: BTreeMap<usize, (u32, u32, u32)> = BTreeMap::new();
    let mut fives = 0;
    let mut blue = 0;
    let mut unsigned_blue = 0;
    for p in w.people.iter().filter(|p| p.class_of == c && !p.player.position.is_specialist()) {
        let s = stars_of(p);
        if s < 4 {
            continue;
        }
        // Signed, or already on campus as a January enrollee, as the
        // class rankings count a class (`class_rankings_news`).
        let j = match (p.cal.signed, p.college) {
            (Some(sg), _) if !sg.walk_on => sg.program,
            (None, Some(x)) if p.stage == Stage::College && p.path.len() == 1 && p.college_seasons == 0 => x,
            _ => {
                unsigned_blue += 1;
                continue;
            }
        };
        let e = by.entry(j).or_default();
        e.2 += 1;
        if s == 5 {
            e.0 += 1;
            fives += 1;
        } else {
            e.1 += 1;
        }
        blue += 1;
    }
    let schools5 = by.values().filter(|v| v.0 > 0).count();
    let mut bc: Vec<(u32, usize)> = by.iter().map(|(&j, v)| (v.2, j)).collect();
    bc.sort_by_key(|x| std::cmp::Reverse(x.0));
    let share = |n: usize| bc.iter().take(n).map(|x| x.0).sum::<u32>() as f64 / blue.max(1) as f64;
    println!(
        "class of {c}: five-stars {fives} at {schools5} schools; blue chips {blue} (unsigned {unsigned_blue}) at {} schools; top 10 hold {:.1}%, top 25 {:.1}%",
        bc.len(),
        100.0 * share(10),
        100.0 * share(25)
    );
    let top: Vec<String> =
        bc.iter().take(12).map(|&(n, j)| format!("{} {} ({}x5)", w.program_name(j), n, by[&j].0)).collect();
    println!("  most: {}", top.join("; "));
}

fn play(w: &mut World, classes: usize) {
    let start = w.today;
    let mut printed = 0;
    let mut last_year = 0;
    for _ in 0..(400 * classes + 60) {
        let sd = w.dates.signing_day;
        if w.today > sd && sd > start && sd.year() > last_year {
            // The day after signing day: the class that signed.
            class(w, sd.year());
            last_year = sd.year();
            printed += 1;
            if printed >= classes {
                return;
            }
        }
        w.advance_day();
    }
}
