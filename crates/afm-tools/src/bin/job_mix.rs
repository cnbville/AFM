//! What the usual man does on the field, by level and spot, and what each
//! system asks of him (`training/jobs.rs`, `docs/reference/how-it-works/
//! open-development.md`, "What he does is what he becomes"). An open
//! career's lessons follow a man's own plays against these numbers, so they
//! are read again when the engine's plays change.
//! Usage: job_mix fit [leagues] [seed] [file] [men.csv]
//!        job_mix world <world file>
//!
//! `fit` plays test leagues of 32 teams through a year at every level, its
//! games and the practices a world runs on the engine, and writes
//! `crates/afm-engine/data/job_mix.csv`: the numbers at which the men of a
//! level learn as much of every skill on average as when everybody learned
//! the same. `leagues` of them play eight more years with every team in
//! another system, for what each system asks, and three times as many more
//! play as they are. Then it prints how far the regulars differ. The usual 6
//! leagues take about 35 minutes on 4 cores; two fits of 3 still lie 1 to 2%
//! apart on average. `men.csv` keeps a row for each regular: how often a
//! snap of his log he did each kind of work. `AFM_LEVEL=HS` fits one level
//! and keeps the file's rows for the others, for a change only it plays.
//! `world` reads an open career's world: what its men's own plays make of
//! their lessons, by level and spot. The averages should stand at 1.

use afm_engine::attributes::Attr;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::training::jobs::{self, JOBS, Uses};
use afm_tools::usual_man::{LEVELS, fit};
use std::collections::BTreeMap;

/// What an open career's men learn of each skill for what they do, by level
/// and spot: everybody, and the men with a season's snaps behind them.
fn world(file: &str) {
    let w = afm_engine::save::open_world(std::path::Path::new(file)).unwrap_or_else(|e| panic!("{e}"));
    let mut rows: BTreeMap<(usize, usize, usize), Vec<(f64, bool)>> = BTreeMap::new();
    for p in &w.people {
        let p = &p.player;
        let Some(level) = p.learning.and(jobs::level_now(p)) else { continue };
        let uses = Uses::read(p);
        let regular = p.jobs.as_ref().is_some_and(|l| l.snaps() >= 200.0);
        for (a, _) in jobs::trains(p.position, &[0.0; JOBS], 1.0) {
            rows.entry((level as usize, p.position.index(), a.index())).or_default().push((uses.of(a), regular));
        }
    }
    println!(
        "{:<13} {:<5} {:<18} {:>6} {:>5} | {:>6} {:>5} {:>5} {:>5}",
        "", "", "", "men", "mean", "reg.", "mean", "10%", "90%"
    );
    for ((l, pos, a), v) in &rows {
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        let all: Vec<f64> = v.iter().map(|x| x.0).collect();
        let mut own: Vec<f64> = v.iter().filter(|x| x.1).map(|x| x.0).collect();
        own.sort_by(f64::same_cmp);
        let at = |q: usize| own.get(own.len().saturating_sub(1) * q / 100).copied().unwrap_or(0.0);
        println!(
            "{:<13} {:<5} {:<18} {:>6} {:>5.2} | {:>6} {:>5.2} {:>5.2} {:>5.2}",
            LEVELS[*l].name(),
            Position::ALL[*pos].name(),
            Attr::ALL[*a].key(),
            all.len(),
            mean(&all),
            own.len(),
            mean(&own),
            at(10),
            at(90)
        );
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("world") => world(a.get(2).expect("job_mix world <world file>")),
        Some("fit") => {
            let num = |k: usize, d: u32| a.get(k).map_or(d, |s| s.parse().expect("a number"));
            let file = a.get(4).map_or("crates/afm-engine/data/job_mix.csv", String::as_str);
            let mut csv = String::from(
                "level,spot,system (0 the usual man; 1 + OffScheme or 1 + 4 x front + shell),jobs a snap or work a \
                 snap on each skill (job_mix fit)\n",
            );
            let mut rows = String::from("level,spot,system,snaps a game,jobs a snap\n");
            let only = std::env::var("AFM_LEVEL").ok();
            let kept = only.as_ref().map(|_| std::fs::read_to_string(file).expect("the csv to keep"));
            for level in LEVELS {
                match &kept {
                    Some(old) if only.as_deref() != Some(level.name()) => {
                        let own = |l: &&str| l.split(',').next() == Some(level.name());
                        old.lines().filter(own).for_each(|l| csv.extend([l, "\n"]));
                    }
                    _ => fit(level, num(2, 6), num(3, 20261), &mut csv, &mut rows),
                }
            }
            std::fs::write(file, csv).expect("the csv");
            if let Some(men) = a.get(5) {
                std::fs::write(men, rows).expect("the men's rows");
            }
        }
        _ => panic!("job_mix fit [leagues] [seed] [file] [men.csv] | world <world file>"),
    }
}
