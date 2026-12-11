//! AI staffs' promises on the catalogue measured on one small world
//! (custom promises lane PW4, `docs/design/custom-promises.md` section 13,
//! "The world"). Builds a world, then prints the AI staffs' promises by
//! catalogue fact (made, kept, broken, lapsed, open), how often a promise
//! that a position coach stays is kept against the world's own rate of
//! position coaches staying a year, the burned and the coaches' trail
//! names, and the portal by year. Run it twice on one seed, once with
//! `AFM_COACH_WORD=off` (no coach-stays sells, the world before PW4's), to
//! read what the sells do to the portal.
//! Usage: promise_check [scale] [history_years] [seed] [engine_from]
//! (defaults 0.05, 3, 587, 2100: games on the stand-in, where a
//! playing-time promise has no games to read and lapses).

use std::collections::BTreeMap;

use afm_engine::world::coach::Role;
use afm_engine::world::folk::ai_promise::{self, From};
use afm_engine::world::folk::parts::catalogue;
use afm_engine::world::{World, WorldOptions};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(587);
    let engine: i32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(2100);
    let t = std::time::Instant::now();
    let w =
        World::new(WorldOptions { seed, scale, history_years: years, engine_from: Some(engine), ..Default::default() });
    let off = std::env::var("AFM_COACH_WORD").is_ok_and(|v| v == "off");
    println!(
        "world: scale {scale}, {years} years of history, seed {seed}, engine from {engine}, coach-stays sells {}, built in {:.0} s",
        if off { "off" } else { "on" },
        t.elapsed().as_secs_f64()
    );
    book(&w);
    portal(&w, years);
}

/// The book by fact and state.
fn book(w: &World) {
    let b = &w.folk.ai_promises;
    // fact key -> [open, kept, broken, lapsed]
    let mut by: BTreeMap<(&str, &str), [u32; 4]> = BTreeMap::new();
    let mut belief: BTreeMap<&str, (f64, u32)> = BTreeMap::new();
    for x in &b.promises {
        let f = catalogue::entry(ai_promise::fact(x)).key;
        let from = match x.from {
            From::Recruit => "recruit",
            From::Transfer => "transfer",
            From::Stay => "stay",
        };
        let k = if x.lapsed {
            3
        } else {
            match x.kept {
                None => 0,
                Some(true) => 1,
                Some(false) => 2,
            }
        };
        by.entry((f, from)).or_default()[k] += 1;
        let e = belief.entry(f).or_default();
        e.0 += x.belief as f64;
        e.1 += 1;
    }
    println!("\n## AI staffs' promises in the book (open, and judged in the last two seasons)");
    println!(
        "{:<14} {:<9} {:>6} {:>6} {:>7} {:>7}  kept of judged",
        "fact", "made at", "open", "kept", "broken", "lapsed"
    );
    for ((f, from), v) in &by {
        let judged = v[1] + v[2];
        let kept = if judged > 0 { format!("{:.0}%", 100.0 * v[1] as f64 / judged as f64) } else { "-".into() };
        println!("{f:<14} {from:<9} {:>6} {:>6} {:>7} {:>7}  {kept}", v[0], v[1], v[2], v[3]);
    }
    for (f, (s, n)) in &belief {
        println!("  {f}: mean belief when said {:.2} ({n})", s / *n as f64);
    }
    // The world's own rate a college position coach keeps his job a year.
    let o = &b.odds;
    let pos: Vec<f32> = o
        .base
        .iter()
        .filter(|(c, _)| matches!(catalogue::role_of(**c), Some(Role::PositionCoach(_))))
        .map(|x| *x.1)
        .collect();
    if !pos.is_empty() {
        println!(
            "\nThe world's college position coaches staying a year (season {} at fall camp): {:.0}% (by group {})",
            o.season,
            100.0 * pos.iter().sum::<f32>() / pos.len() as f32,
            pos.iter().map(|x| format!("{:.0}%", 100.0 * x)).collect::<Vec<_>>().join(" ")
        );
    }
    let coach = by.iter().filter(|((f, _), _)| *f == catalogue::entry(catalogue::Fact::CoachJob).key).fold(
        [0u32; 4],
        |mut a, (_, v)| {
            for k in 0..4 {
                a[k] += v[k];
            }
            a
        },
    );
    if coach[1] + coach[2] > 0 {
        println!(
            "A coach-stays promise kept: {:.0}% of {} judged (the coach reads his man before he sells it, so above the world's rate is expected)",
            100.0 * coach[1] as f64 / (coach[1] + coach[2]) as f64,
            coach[1] + coach[2]
        );
    }
    println!(
        "Coach-stays pitches ended before the kid signed (the coach left first; no burn, no trail): {}",
        b.pitches_ended
    );
    let names: Vec<f32> = b.trail.values().copied().collect();
    let low = names.iter().filter(|&&x| x < -0.05).count();
    let high = names.iter().filter(|&&x| x > 0.05).count();
    println!(
        "Burned players: {}. Coaches with a trail name: {} ({} under -0.05, {} over 0.05, lowest {:.2})",
        b.burned.len(),
        names.len(),
        low,
        high,
        names.iter().copied().fold(0.0f32, f32::min)
    );
}

/// The portal by year.
fn portal(w: &World, years: u32) {
    println!("\n## The portal by year");
    println!("year  entries  landed  FBS entries");
    for log in w.log_history.iter().rev().take(years as usize).rev() {
        println!(
            "{}  {:>7}  {:>6}  {:>11}",
            log.year, log.portal_entries, log.portal_landed, log.portal_by_division[0]
        );
    }
}
