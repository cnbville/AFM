//! The program's bar measure (lane PB0, `docs/design/program-bar.md`; how
//! it reads in `afm_tools::bar`). Measures only.
//!
//! Usage:
//!   bar_check real                          the real ladder by era and the bar
//!                                           replayed on the real paths
//!   bar_check world <world file> [log]      a world's ladders, firing tables and
//!                                           programs' bars beside real; the log
//!                                           folder defaults to the one beside the
//!                                           file (`name.afmlog`), `none` reads
//!                                           the world file alone
//!   bar_check world new [scale] [history_years] [seed]
//!                                           builds a small world with its log first
//!                                           (stand-in games; defaults 0.02, 30, 677),
//!                                           kept in the temp folder with its log

use std::path::{Path, PathBuf};

use afm_engine::world::wlog::WorldLog;
use afm_engine::world::{World, WorldOptions};
use afm_tools::bar;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str).unwrap_or("real") {
        "real" => print!("{}", bar::real_text()),
        "world" => {
            let (w, log) = world(&args[1..]);
            let post = log.map(|l| {
                let t = std::time::Instant::now();
                let p = bar::read_post(&l).expect("the log's college games");
                eprintln!(
                    "read {} FBS postseasons from {} in {:.0} s",
                    p.0.len(),
                    l.display(),
                    t.elapsed().as_secs_f64()
                );
                p
            });
            print!("{}\n{}", bar::world_text(&w, post.as_ref()), bar::real_paths_text(&bar::real_bar()));
        }
        other => {
            eprintln!("unknown part {other}: real or world");
            std::process::exit(2);
        }
    }
}

fn world(args: &[String]) -> (World, Option<PathBuf>) {
    let first = args.first().map(String::as_str).unwrap_or("new");
    if first != "new" {
        let file = Path::new(first);
        let log = match args.get(1).map(String::as_str) {
            Some("none") => None,
            Some(dir) => Some(PathBuf::from(dir)),
            None => Some(file.with_extension(afm_engine::world::wlog::EXT)).filter(|p| p.is_dir()),
        };
        let w = afm_engine::save::read_world(file).expect("a world file");
        if log.is_none() {
            eprintln!("no world log: the postseason's milestones are left out");
        }
        return (w, log);
    }
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.02);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(677);
    let opts = WorldOptions {
        seed,
        scale,
        history_years: years,
        engine_from: Some(2100),
        hs_engine_years: None,
        keep_game_log: false,
        ..Default::default()
    };
    let file = std::env::temp_dir().join(format!("bar_check_{seed}_{years}.afmworld"));
    let dir = file.with_extension(afm_engine::world::wlog::EXT);
    let _ = std::fs::remove_dir_all(&dir);
    let log = WorldLog::create(&dir, &opts, "bar_check", "").expect("the log folder");
    let t = std::time::Instant::now();
    let mut w = World::new_logged(opts, Some(log), |w, _| {
        eprintln!("season {} done, {:.0} s", w.year - 1, t.elapsed().as_secs_f64());
        true
    })
    .expect("never stopped");
    if let Some(log) = w.detach_log() {
        log.close().expect("the log closes");
    }
    eprintln!("built a world: scale {scale}, {years} years, seed {seed}, {:.0} s", t.elapsed().as_secs_f64());
    // Kept with its log, so a later read needs no build.
    match afm_engine::save::write_world(&w, &file, "bar_check", "", None) {
        Ok(()) => eprintln!("kept at {} (read it again with: bar_check world {})", file.display(), file.display()),
        Err(e) => eprintln!("not kept: {e}"),
    }
    (w, Some(dir))
}
