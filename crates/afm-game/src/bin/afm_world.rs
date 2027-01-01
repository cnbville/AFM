//! Builds a full world as a world file, the way the game's "Build a world"
//! button does: `afm_world <seed> <years> <folder> [scale]`. The "Build a
//! world" workflow runs it to publish worlds on the worlds page; a scale
//! under 1 makes a smaller world for checks. `AFM_STOP=jan1` stops its last
//! history season on Jan 1 of the start year, the day before the January
//! portal (the Jan 1 start), instead of the morning after the Super Bowl.
//! `AFM_START=<year>` sets the world's first season (default 2026): the
//! summer start (lane SS1) builds a 2025 world with 29 years of history,
//! stopped on Jan 1 2025, for `afm_dated takeover` to play on to July.
//!
//! `AFM_OPEN=1` plays the whole history on Open development (Gen 2,
//! `world/open_past.rs`): every career from that world is an open one.
//!
//! With `AFM_PAUSE_AFTER=<minutes>` (over 0, and the world log off) the build stops
//! at the first season's end after that many minutes and writes the world
//! so far as `name.afmworld.half`, beside its tallies so far
//! (`name.afmdata.part`); `afm_world resume <folder>/name.afmworld.half`
//! carries it on, on this machine or another, and pauses the same way
//! (NB13: a GitHub job may run six hours, and a 30-year world runs more).
//! The seasons come out as in a build that never paused.
//!
//! After each season a `LEVELS` line says how good the players of each level
//! are, so a history whose players drift shows while it builds.
//!
//! With `AFM_PRINTS=<file>` each season's end appends a line to `file`: the
//! season and two fingerprints of every store of the world
//! (`fp::field_prints`, as print/loose print). Two builds of one seed must
//! write the same loose prints, and the same prints for every store that
//! holds no `HashSet` (the world speed lane's proof); the time they take is
//! left out of the times printed.
//! `afm_world prints <world file>` prints a written world's store prints.

use std::time::Instant;

use afm_engine::same::Same;
use afm_engine::world::data::Division;
use afm_engine::world::{Stage, World};
use afm_game::jobs::{self, Part};

/// A faster allocator for the world build (world speed lane): the match
/// engine makes and drops many small buffers every snap, on every core.
/// Results don't depend on it (the trial tools have used it all along).
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = Instant::now();
    // Minutes; empty or 0 never pauses.
    let pause_after = std::env::var("AFM_PAUSE_AFTER")
        .ok()
        .and_then(|m| m.trim().parse::<f64>().ok())
        .filter(|&m| m > 0.0)
        .map(|m| m * 60.0);
    let prints = std::env::var_os("AFM_PRINTS").map(std::path::PathBuf::from);
    let mut printing = 0.0;
    let pause = |w: &afm_engine::world::World| {
        let jan1 = w.options.stop_jan1 && w.history_left() == 0;
        let year = if jan1 { w.year } else { w.year - 1 };
        if let Some(to) = &prints {
            let p = Instant::now();
            let line: Vec<String> = afm_engine::world::wlog::fp::field_prints(w)
                .iter()
                .map(|(k, v, l)| format!("{k}={v:016x}/{l:016x}"))
                .collect();
            let line = format!("{year} {}\n", line.join(" "));
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(to).expect("AFM_PRINTS file");
            std::io::Write::write_all(&mut f, line.as_bytes()).expect("AFM_PRINTS write");
            printing += p.elapsed().as_secs_f64();
        }
        let s = t.elapsed().as_secs_f64() - printing;
        eprintln!("season {year} {}, {s:.0}s, {} left", if jan1 { "to Jan 1" } else { "done" }, w.history_left());
        eprintln!("LEVELS {year}: {}", levels(w));
        pause_after.is_some_and(|p| s >= p)
    };
    // `afm_world prints <world file>`: the store prints of a written world.
    if a.get(1).map(String::as_str) == Some("prints") {
        let path = std::path::PathBuf::from(a.get(2).expect("afm_world prints <world file>"));
        let w = afm_engine::save::read_world(&path).unwrap_or_else(|e| panic!("{e}"));
        for (k, v, l) in afm_engine::world::wlog::fp::field_prints(&w) {
            println!("{k}={v:016x}/{l:016x}");
        }
        return;
    }
    let part = if a.get(1).map(String::as_str) == Some("resume") {
        let half = std::path::PathBuf::from(a.get(2).expect("afm_world resume <folder>/name.afmworld.half"));
        jobs::resume_world_file(&half, pause)
    } else {
        let seed = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(2026);
        let years = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(30);
        let dir = std::path::PathBuf::from(a.get(3).map_or(".", String::as_str));
        let scale = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(1.0);
        // AFM_STOP=jan1 stops the history on Jan 1 of the start year (the
        // Jan 1 start); empty or feb9 the morning after the Super Bowl.
        let jan1 = std::env::var("AFM_STOP").is_ok_and(|v| v.trim() == "jan1");
        // AFM_START=<year>: the world's first season (the summer start).
        let start = std::env::var("AFM_START")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(afm_engine::world::WorldOptions::default().start_year);
        // AFM_OPEN=1: its past on Open development.
        let open = std::env::var("AFM_OPEN").is_ok_and(|v| matches!(v.trim(), "1" | "yes"));
        jobs::build_world_in_parts(&dir, start, seed, years, scale, jan1, open, pause)
    };
    match part.unwrap_or_else(|e| panic!("{e}")) {
        Part::Done(to) => eprintln!("{} written in {:.0}s", to.display(), t.elapsed().as_secs_f64()),
        Part::Half(half) => eprintln!("paused: {} written in {:.0}s", half.display(), t.elapsed().as_secs_f64()),
    }
}

/// How good the players of each level are after a season, its average and
/// what its best hundredth reach: a long history whose players keep getting
/// better shows here while it still builds.
fn levels(w: &World) -> String {
    let mut men: [(&str, Vec<f64>); 4] = [("NFL", vec![]), ("FBS", vec![]), ("FCS", vec![]), ("HS", vec![])];
    for p in &w.people {
        let at = match p.stage {
            Stage::Pro if p.pro.as_ref().is_some_and(|c| c.team.is_some()) => 0,
            Stage::College => match p.college.map(|c| w.programs[c].division) {
                Some(Division::FBS) => 1,
                Some(Division::FCS) => 2,
                _ => continue,
            },
            Stage::HighSchool => 3,
            _ => continue,
        };
        men[at].1.push(p.player.overall());
    }
    let mut line = vec![];
    for (name, v) in &mut men {
        if v.is_empty() {
            continue;
        }
        v.sort_by(f64::same_cmp);
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        line.push(format!("{name} {mean:.2} top {:.1} of {}", v[(v.len() - 1) * 99 / 100], v.len()));
    }
    line.join(", ")
}
