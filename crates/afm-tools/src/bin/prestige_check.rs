//! Prestige check (logic lane L2, prestige drift): builds a world on the
//! stand-in and prints, after every season, the FBS programs' prestige and
//! each of its parts (`program::prestige_of`) as weighted in it: mean,
//! spread, lowest and highest, for the FBS, the power programs and the
//! Group of 5. A part that climbs or bunches over the years shows here.
//!
//! Usage:
//!   prestige_check <seed> <history years> <scale> [world out]

use afm_engine::same::Same;
use afm_engine::world::data::Division;
use afm_engine::world::{World, WorldOptions};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

/// Each part as it enters `prestige_of`, unweighted, then the weight.
const PARTS: [(&str, f64); 8] = [
    ("prestige", 1.0),
    ("tradition", 0.15),
    ("recent", 0.3),
    ("coach", 0.12),
    ("facilities", 0.12),
    ("boosters", 0.11),
    ("fans", 0.12),
    ("conference", 0.08),
];

fn parts(w: &World) -> Vec<(bool, [f64; 9])> {
    let year = w.year - 1;
    let mut conf: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for p in w.programs.iter().filter(|p| p.division == Division::FBS && p.plays(year)) {
        let e = conf.entry(p.conference.clone()).or_insert((0.0, 0.0));
        e.0 += p.prestige;
        e.1 += 1.0;
    }
    w.programs
        .iter()
        .filter(|p| p.division == Division::FBS && p.plays(year))
        .map(|p| {
            let rep = p.head_coach.map_or(8.0, |c| w.coaches[c].reputation);
            let (s, n) = conf[&p.conference];
            (
                p.power_conference(year),
                [
                    p.prestige,
                    p.tradition,
                    p.recent,
                    (rep / 20.0).clamp(0.0, 1.0),
                    p.facilities,
                    (p.collective.boosters() / 25.0e6).sqrt().min(1.0),
                    p.fans,
                    s / n,
                    p.legacy,
                ],
            )
        })
        .collect()
}

fn stats(v: &[f64]) -> (f64, f64, f64, f64) {
    let n = v.len().max(1) as f64;
    let m = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / n).sqrt();
    let lo = v.iter().copied().fold(f64::MAX, f64::min);
    let hi = v.iter().copied().fold(f64::MIN, f64::max);
    (m, sd, lo, hi)
}

fn print(w: &World) {
    let rows = parts(w);
    let year = w.year - 1;
    for (label, pick) in [("FBS", None), ("P4", Some(true)), ("G5", Some(false))] {
        let set: Vec<&[f64; 9]> = rows.iter().filter(|(p4, _)| pick.is_none_or(|x| x == *p4)).map(|(_, r)| r).collect();
        let mut line = format!("{year} {label:<3} n {:>3}", set.len());
        for (k, (name, _)) in PARTS.iter().enumerate().chain([(8, &("legacy", 0.0))]) {
            let v: Vec<f64> = set.iter().map(|r| r[k]).collect();
            let (m, sd, lo, hi) = stats(&v);
            line += &format!(" | {name} {m:.3} sd {sd:.3} [{lo:.2} {hi:.2}]");
        }
        println!("{line}");
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u32 = a[1].parse().unwrap();
    let years: u32 = a[2].parse().unwrap();
    let scale: f64 = a[3].parse().unwrap();
    let opts = WorldOptions {
        seed,
        history_years: years,
        scale,
        engine_from: Some(2100),
        hs_engine_years: Some(0),
        ..Default::default()
    };
    let t = Instant::now();
    println!("Weights: {}", PARTS.iter().map(|(n, x)| format!("{n} {x}")).collect::<Vec<_>>().join(", "));
    let w = World::new_watched(opts, |w, s| {
        print(w);
        eprintln!("season {} done in {:.0} s ({:.0} s in all)", w.year - 1, s, t.elapsed().as_secs_f64());
    });
    if let Some(out) = a.get(4) {
        afm_engine::save::write_world(&w, Path::new(out), "scratch", "prestige_check", None).expect("write");
    }
}
