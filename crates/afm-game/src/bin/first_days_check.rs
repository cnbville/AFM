//! The first days' talks counted (thread "Spread out the first days' talks"):
//! a college head coach's career started on a Jan 1 world, every scene the
//! game files for you, by the day it is dated for and its kind, as it is
//! filed at the start and as the first days play on (your staff takes what
//! stops Continue, so every scene still lands).
//!
//! `first_days_check <world file | new [scale] [years] [seed]> [days] [team]`
//! (defaults: new 0.03 1 647, 14 days, the third job listed). A built world
//! is kept in the temp folder.

use std::collections::{BTreeMap, BTreeSet};

use afm_game::Game;
use serde_json::json;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let first = a.get(1).cloned().expect("a world file or new");
    let dir = std::env::temp_dir().join(format!("afm-first-days-{}", std::process::id()));
    let (world, rest) = if first == "new" {
        let scale: f64 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(0.03);
        let years: u32 = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(1);
        let seed: u32 = a.get(4).and_then(|x| x.parse().ok()).unwrap_or(647);
        let worlds = std::env::temp_dir().join("afm-first-days-worlds");
        std::fs::create_dir_all(&worlds).expect("worlds folder");
        let name = format!("world-2026-seed{seed}-{years}y-fictional-jan2026.afmworld");
        let path = worlds.join(name);
        if !path.exists() {
            let p = afm_game::jobs::build_world_file_named(&worlds, seed, years, scale, true, true, |n, y| {
                eprintln!("built {n} {y}");
                true
            })
            .expect("build");
            eprintln!("world at {}", p.display());
        }
        (path.to_string_lossy().to_string(), 5)
    } else {
        (first, 2)
    };
    let days: i32 = a.get(rest).and_then(|x| x.parse().ok()).unwrap_or(14);
    let team = a.get(rest + 1).cloned();
    let mut g = Game::new(dir);
    g.call("open_world", &json!({ "path": world })).expect("open");
    let jobs = g.call("jobs", &json!({ "level": "college" })).expect("jobs");
    let job = team
        .and_then(|n| jobs["jobs"].as_array().and_then(|v| v.iter().find(|j| j["name"].as_str() == Some(&n)).cloned()))
        .or_else(|| jobs["jobs"].as_array().and_then(|v| v.get(2).cloned()))
        .expect("a job");
    g.call(
        "start_career",
        &json!({ "name": "Count Tester", "age": 44, "background": "college_assistant", "job": job["ref"], "seed": 3 }),
    )
    .expect("start");
    let begin = g.world.as_ref().unwrap().today;
    println!("{} at {}, started {}", "college", job["name"].as_str().unwrap_or(""), begin.0);
    let mut seen: BTreeSet<u32> = BTreeSet::new();
    // (offset of its date, minute, kind, title, filed on day k)
    let mut rows: Vec<(i32, u16, String, String, i32)> = Vec::new();
    let mut take = |g: &Game, filed: i32, rows: &mut Vec<(i32, u16, String, String, i32)>| {
        let w = g.world.as_ref().unwrap();
        for s in &w.folk.scenes {
            if s.date >= begin && seen.insert(s.id) {
                rows.push((
                    begin.days_to(s.date),
                    s.minute.unwrap_or(0),
                    format!("{:?}", s.kind),
                    s.title.clone(),
                    filed,
                ));
            }
        }
    };
    take(&g, 0, &mut rows);
    let mut filed = 0;
    for _ in 0..days * 12 {
        let w = g.world.as_ref().unwrap();
        if begin.days_to(w.today) >= days {
            break;
        }
        let before = w.today;
        let _ = g.call("continue", &json!({ "until": "", "staff": true }));
        let w = g.world.as_ref().unwrap();
        if w.today != before {
            filed = begin.days_to(w.today);
        }
        take(&g, filed, &mut rows);
    }
    rows.sort();
    for (off, m, k, t, f) in &rows {
        println!("day {off:>2} {:>5} filed d{f:<2} {k:<14} {t}", afm_engine::calendar::clock(*m));
    }
    let mut by_day: BTreeMap<i32, usize> = BTreeMap::new();
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut later: BTreeMap<String, usize> = BTreeMap::new();
    for (off, _, k, _, f) in &rows {
        *by_day.entry(*off).or_default() += 1;
        *by_kind.entry(k.clone()).or_default() += 1;
        if *f > 0 {
            *later.entry(k.clone()).or_default() += 1;
        }
    }
    println!("\nscenes by the day they are dated for: {by_day:?}");
    println!("by kind: {by_kind:?}");
    println!("filed after the start: {later:?}");
    println!("total {}", rows.len());
}
