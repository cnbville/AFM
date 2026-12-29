//! The scheme-fit check (lane SF0, `docs/design/scheme-fit.md`): the audit's
//! measuring tool, so every scheme-fit lane measures its items the same way.
//! Team 0 of a 32-team league is set to the level's typical team; each arm
//! changes one thing on it and replays the same games as its context's
//! typical arm (`afm_tools::fit`).
//!
//! Usage:
//!   fit_check list [fbs|nfl|hs|fcs] [arms]
//!   fit_check run <fbs|nfl|hs|fcs> [games] [seed] [out] [arms]
//!   fit_check read <run folder>
//!   fit_check repeat <label=folder> <label=folder> ...
//!   fit_check values <fbs|nfl|hs|fcs> [games] [seed] [out] [men]
//!   fit_check backers play <fbs|nfl|hs|fcs> <games> <seed> <out>
//!   fit_check backers table <data file> <folders...>
//!   fit_check option <fbs|nfl|hs|fcs> [games] [seed] [out]
//!   fit_check worth <fbs|nfl|hs|fcs> [games] [seed] [out]
//!   fit_check worth-cost <worth folder> ...
//!   fit_check worth-shard <fbs|nfl|hs|fcs> <games> <seed> <shard> <shards> <out>
//!   fit_check worth-read <fbs|nfl|hs|fcs> <out> <shard folder> ... [situations=<file>]
//!   fit_check worth-second <fbs|nfl|hs|fcs> <read folder> [seed] [games a test] [games a part] [part] [parts]
//!   fit_check worth-second-join <read folder>
//!   fit_check worth-situations <fbs|nfl|hs|fcs> [games] [seed] [out]   (feature engine-reads; with the engine's reads by position, `engine_reads.csv`)
//!   fit_check worth-engine-reads <fbs|nfl|hs|fcs> [games] [seed] [out]   (feature engine-reads)
//!   fit_check worth-tables <data folder> <read folder> ...
//!   fit_check worth-prints <fbs|nfl|hs|fcs> [games] [seed] [out]
//!   fit_check world [scale] [history_years] [seed]
//!
//! `run` plays the arms into a folder (default `fit-out/<level>-<seed>`; an
//! arm already there is kept, so a stopped run picks up where it was).
//! Defaults are the audit's: FBS 3,000 games an arm on seed 151, the NFL
//! 2,400 on seed 161, high school and FCS 3,000 on seed 151; games must be a
//! multiple of 40, so every block holds as many. `arms` is a
//! comma-separated list of words: an arm is picked when its id holds any of
//! them, `bases` picks the typical arms, `draws` the as-recruited ones and
//! `repeat` the audit's repeat set (the arms it played again on FBS seed 171
//! and the world's NFL rosters); each picked arm's typical arm comes too.
//! With none, every arm plays.
//!
//! `read` writes the report's tables into `<run folder>/report/`. `repeat`
//! prints the repeat table (the headline claims in every run) and each later
//! run against the first on points, arm by arm.
//!
//! `backers` makes the depth chart's ratings of the Mike, the Will and the
//! Sam from games where only the linebackers change
//! (`afm_tools::fit::backers`): `play` each level (120,000 games about 40
//! minutes on 4 cores), then `table` writes
//! `crates/afm-engine/data/spot_values.csv` from their folders.
//!
//! `values` (lane SF11) prices every watched rating in every system, job by
//! job, for the world's fit scores (`afm_tools::fit::values`): defaults
//! 100,000 games on seed 151 at FBS (161 at the NFL) into
//! `fit-out/values-<level>-<seed>`; copy its `fit_values.csv` to
//! `crates/afm-engine/data/`. With men named (`FB`, or several with commas)
//! only they move, for a man on the field too seldom to read in a run that
//! moves everybody: his rows go in the table in place of that run's. `option` prices the triple option alone the
//! same way and writes its rows, `option_values.csv`, for the end of that
//! table (the common offenses keep theirs). `world` (lane SF11) builds a small world on
//! the stand-in games (defaults scale 0.25, 6 years, seed 301) and prints how
//! its FBS programs install and recruit by fit (`afm_tools::fit::world`).
//!
//! `worth` (value model lane VM0, `docs/design/value-model.md`) moves every
//! input of every watched man in every game, each game with its flipped
//! twin, and reads each input's worth, its bend, every same-side pair and
//! each job's worth above the next man up (`afm_tools::fit::worth`):
//! defaults 200,000 games on seed 151 at FBS (161 at the NFL) into
//! `fit-out/worth-<level>-<seed>`. `worth-cost` reads the levels' pilot
//! folders and writes `worth-cost.md`, the full tables' cost.
//!
//! The full tables (value model lane VM1) split `worth` across machines:
//! `worth-shard` plays shard `shard` of `shards` (its own twin pairs) and
//! keeps only its sums (`sums.bin`, `meta.json`); `worth-read` adds every
//! shard's sums, pools the systems, prices the flaws and tools (from
//! `worth-situations`' `situations.csv`, which needs the `engine-reads`
//! feature) and writes the level's tables and report; `worth-second` plays
//! the second tests on new games for every pair and room that passed (its
//! part of them, so parts run side by side) and `worth-second-join` adds
//! the parts to the level's tables; `worth-tables` writes the levels'
//! tables into the engine's data folder (`afm_tools::fit::tables`). On
//! GitHub, the Value check workflow.
//!
//! `worth-prints` (lane VM3, the nightly run) prints what the tables read
//! from the engine and the tool at a level: the setup (every watched man's
//! inputs, the men who would play instead, the measure's own reading) and
//! the measure's first games, bit for bit (default 4,000 on the level's
//! seed), into `<out>/prints.json`. Two builds that print the same give the
//! same tables, so the nightly measures again only a level whose prints
//! (or whose flaws' and tools' situations) changed.
//!
//! AFM_AB_WORLD: a world file whose 32 NFL clubs replace the synthetic league
//! (NFL only, like `ab_check`); team 0 is still set to the typical team.

extern crate afm_tools;
use std::path::{Path, PathBuf};

use afm_engine::player::Level;
use afm_tools::fit::{self, Setup, read};

fn level_of(s: &str) -> Option<Level> {
    match s {
        "fbs" => Some(Level::FBS),
        "fcs" => Some(Level::FCS),
        "nfl" => Some(Level::NFL),
        "hs" => Some(Level::HS),
        _ => None,
    }
}

fn words(s: Option<&String>) -> Vec<String> {
    s.map(|s| s.split(',').map(str::trim).filter(|x| !x.is_empty()).map(str::to_string).collect()).unwrap_or_default()
}

fn usage() -> ! {
    eprintln!(
        "usage:\n  fit_check list [fbs|nfl|hs|fcs] [arms]\n  fit_check run <fbs|nfl|hs|fcs> [games] [seed] [out] [arms]\n  \
         fit_check read <run folder>\n  fit_check repeat <label=folder> <label=folder> ...\n  \
         fit_check values <fbs|nfl|hs|fcs> [games] [seed] [out] [men]\n  \
         fit_check backers play <fbs|nfl|hs|fcs> <games> <seed> <out>\n  \
         fit_check backers table <data file> <folders...>\n  \
         fit_check option <fbs|nfl|hs|fcs> [games] [seed] [out]\n  \
         fit_check worth <fbs|nfl|hs|fcs> [games] [seed] [out]\n  fit_check worth-cost <folder> ...\n  \
         fit_check worth-shard <fbs|nfl|hs|fcs> <games> <seed> <shard> <shards> <out>\n  \
         fit_check worth-read <fbs|nfl|hs|fcs> <out> <shard folder> ... [situations=<file>]\n  \
         fit_check worth-second <fbs|nfl|hs|fcs> <read folder> [seed] [games a test] [games a part] [part] [parts]\n  \
         fit_check worth-second-join <read folder>\n  \
         fit_check worth-situations <fbs|nfl|hs|fcs> [games] [seed] [out]\n  \
         fit_check worth-engine-reads <fbs|nfl|hs|fcs> [games] [seed] [out]\n  \
         fit_check worth-tables <data folder> <read folder> ...\n  fit_check worth-spread <data folder>\n  \
         fit_check worth-prints <fbs|nfl|hs|fcs> [games] [seed] [out]\n  \
         fit_check world [scale] [history_years] [seed]"
    );
    std::process::exit(2)
}

#[cfg(feature = "engine-reads")]
fn situations(level: Level, games: usize, seed: u32, out: &Path) {
    if let Err(e) = fit::tables::situations(level, games, seed, out)
        .and_then(|_| fit::tables::engine_reads(level, fit::tables::ENGINE_READS_GAMES, seed, out))
    {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(feature = "engine-reads")]
fn engine_reads(level: Level, games: usize, seed: u32, out: &Path) {
    if let Err(e) = fit::tables::engine_reads(level, games, seed, out) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(not(feature = "engine-reads"))]
fn engine_reads(_: Level, _: usize, _: u32, _: &Path) {
    eprintln!("worth-engine-reads reads which snaps the engine read a rating: build with --features engine-reads");
    std::process::exit(2);
}

#[cfg(not(feature = "engine-reads"))]
fn situations(_: Level, _: usize, _: u32, _: &Path) {
    eprintln!("worth-situations reads which snaps the engine read a rating: build with --features engine-reads");
    std::process::exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("list") => {
            let level = args.get(2).and_then(|s| level_of(s)).unwrap_or(Level::FBS);
            let list = fit::pick(&fit::arms(level), &words(args.get(3)));
            for a in &list {
                println!("{}\t{}\t{}", a.id, a.ctx.name(), a.label);
            }
            eprintln!("{} arms", list.len());
        }
        Some("run") => {
            let Some(level) = args.get(2).and_then(|s| level_of(s)) else { usage() };
            let nfl = level == Level::NFL;
            let games: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(if nfl { 2400 } else { 3000 });
            let seed: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(if nfl { 161 } else { 151 });
            let out: PathBuf =
                args.get(5).map(PathBuf::from).unwrap_or_else(|| format!("fit-out/{}-{seed}", args[2]).into());
            let list = fit::pick(&fit::arms(level), &words(args.get(6)));
            if list.is_empty() {
                eprintln!("no arm matches {:?}", args.get(6));
                std::process::exit(1);
            }
            if let Err(e) = fit::run(&Setup { level, games, seed }, &out, &list) {
                eprintln!("{e}");
                std::process::exit(1);
            }
            eprintln!("next: fit_check read {}", out.display());
        }
        Some("read") => {
            let Some(dir) = args.get(2) else { usage() };
            let run = read::Run::load(Path::new(dir)).unwrap_or_else(|e| {
                eprintln!("{e}");
                std::process::exit(1)
            });
            match read::report(&run) {
                Ok(files) => {
                    for f in files {
                        println!("{f}");
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
        Some("option") => {
            let Some(level) = args.get(2).and_then(|s| level_of(s)) else { usage() };
            let games: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(100_000);
            let seed: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(151);
            let out: PathBuf =
                args.get(5).map(PathBuf::from).unwrap_or_else(|| format!("fit-out/option-{}-{seed}", args[2]).into());
            if let Err(e) = fit::values::run_option(level, games, seed, &out) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("values") => {
            let Some(level) = args.get(2).and_then(|s| level_of(s)) else { usage() };
            let nfl = level == Level::NFL;
            let games: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(100_000);
            let seed: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(if nfl { 161 } else { 151 });
            let out: PathBuf =
                args.get(5).map(PathBuf::from).unwrap_or_else(|| format!("fit-out/values-{}-{seed}", args[2]).into());
            let men: Vec<String> =
                args.get(6).map(|m| m.split(',').map(|r| r.trim().to_string()).collect()).unwrap_or_default();
            if let Err(e) = fit::values::run(level, games, seed, &out, &men) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("backers") => {
            let ok = match args.get(2).map(String::as_str) {
                Some("play") => {
                    let Some(level) = args.get(3).and_then(|s| level_of(s)) else { usage() };
                    let num =
                        |i: usize| -> usize { args.get(i).and_then(|s| s.parse().ok()).unwrap_or_else(|| usage()) };
                    let Some(out) = args.get(6) else { usage() };
                    fit::backers::play(level, num(4), num(5) as u32, Path::new(out))
                }
                Some("table") if args.len() > 4 => {
                    let dirs: Vec<PathBuf> = args[4..].iter().map(PathBuf::from).collect();
                    fit::backers::table(Path::new(&args[3]), &dirs)
                }
                _ => usage(),
            };
            if let Err(e) = ok {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("worth") => {
            let Some(level) = args.get(2).and_then(|s| level_of(s)) else { usage() };
            let nfl = level == Level::NFL;
            let games: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(200_000);
            let seed: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(if nfl { 161 } else { 151 });
            let out: PathBuf =
                args.get(5).map(PathBuf::from).unwrap_or_else(|| format!("fit-out/worth-{}-{seed}", args[2]).into());
            if let Err(e) = fit::worth::run(level, games, seed, &out) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("worth-cost") => {
            let dirs: Vec<PathBuf> = args[2..].iter().map(PathBuf::from).collect();
            if dirs.is_empty() {
                usage();
            }
            if let Err(e) = fit::worth::cost(&dirs, Path::new("worth-cost.md")) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("worth-shard") => {
            let Some(level) = args.get(2).and_then(|s| level_of(s)) else { usage() };
            let num = |i: usize| -> usize { args.get(i).and_then(|s| s.parse().ok()).unwrap_or_else(|| usage()) };
            let (games, seed, shard, shards) = (num(3), num(4) as u32, num(5), num(6));
            let Some(out) = args.get(7) else { usage() };
            if let Err(e) = fit::tables::shard(level, games, seed, shard, shards, Path::new(out)) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("worth-read") => {
            let Some(level) = args.get(2).and_then(|s| level_of(s)) else { usage() };
            let Some(out) = args.get(3) else { usage() };
            let mut dirs = Vec::new();
            let mut situations = None;
            for a in &args[4..] {
                match a.strip_prefix("situations=") {
                    Some(f) => situations = Some(PathBuf::from(f)),
                    None => dirs.push(PathBuf::from(a)),
                }
            }
            if dirs.is_empty() {
                usage();
            }
            if let Err(e) = fit::tables::read(level, &dirs, situations.as_deref(), Path::new(out)) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("worth-second") => {
            let Some(level) = args.get(2).and_then(|s| level_of(s)) else { usage() };
            let Some(out) = args.get(3) else { usage() };
            let nfl = level == Level::NFL;
            let seed: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(if nfl { 661 } else { 651 });
            let cap_test: usize = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(160_000);
            let cap_part: usize = args.get(6).and_then(|s| s.parse().ok()).unwrap_or(400_000);
            let part: usize = args.get(7).and_then(|s| s.parse().ok()).unwrap_or(0);
            let parts: usize = args.get(8).and_then(|s| s.parse().ok()).unwrap_or(1);
            if let Err(e) = fit::tables::second(level, Path::new(out), seed, cap_test, cap_part, part, parts) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("worth-second-join") => {
            let Some(out) = args.get(2) else { usage() };
            if let Err(e) = fit::tables::second_join(Path::new(out)) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("worth-situations") => {
            let Some(level) = args.get(2).and_then(|s| level_of(s)) else { usage() };
            let nfl = level == Level::NFL;
            let games: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(4_000);
            let seed: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(if nfl { 161 } else { 151 });
            let out: PathBuf = args
                .get(5)
                .map(PathBuf::from)
                .unwrap_or_else(|| format!("fit-out/situations-{}-{seed}", args[2]).into());
            situations(level, games, seed, &out);
        }
        Some("worth-engine-reads") => {
            let Some(level) = args.get(2).and_then(|s| level_of(s)) else { usage() };
            let nfl = level == Level::NFL;
            let games: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(fit::tables::ENGINE_READS_GAMES);
            let seed: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(if nfl { 161 } else { 151 });
            let out: PathBuf = args
                .get(5)
                .map(PathBuf::from)
                .unwrap_or_else(|| format!("fit-out/engine-reads-{}-{seed}", args[2]).into());
            engine_reads(level, games, seed, &out);
        }
        Some("worth-tables") => {
            let Some(data) = args.get(2) else { usage() };
            let dirs: Vec<PathBuf> = args[3..].iter().map(PathBuf::from).collect();
            if dirs.is_empty() {
                usage();
            }
            if let Err(e) = fit::tables::assemble(Path::new(data), &dirs) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("worth-prints") => {
            let Some(level) = args.get(2).and_then(|s| level_of(s)) else { usage() };
            let nfl = level == Level::NFL;
            let games: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(fit::tables::PRINT_GAMES);
            let seed: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(if nfl { 161 } else { 151 });
            let out: PathBuf =
                args.get(5).map(PathBuf::from).unwrap_or_else(|| format!("fit-out/prints-{}-{seed}", args[2]).into());
            if let Err(e) = fit::tables::prints(level, games, seed, &out) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("worth-spread") => {
            let Some(data) = args.get(2) else { usage() };
            if let Err(e) = fit::worth::write_spreads(Path::new(data)) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("world") => {
            let scale: f64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.25);
            let years: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(6);
            let seed: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(301);
            fit::world::run(scale, years, seed);
        }
        Some("repeat") => {
            let mut runs = Vec::new();
            for a in &args[2..] {
                let (label, dir) = a.split_once('=').unwrap_or((a.as_str(), a.as_str()));
                match read::Run::load(Path::new(dir)) {
                    Ok(r) => runs.push((label.to_string(), r)),
                    Err(e) => {
                        eprintln!("{e}");
                        std::process::exit(1);
                    }
                }
            }
            if runs.is_empty() {
                usage();
            }
            print!("{}", read::repeat(&runs));
        }
        _ => usage(),
    }
}
