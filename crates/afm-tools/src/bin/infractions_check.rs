//! The infractions measure (lane IF0, `docs/design/infractions.md`, "The
//! measure"; how it reads in `afm_tools::infractions`). Measures only.
//!
//! Usage:
//!   infractions_check book [YYYY-MM-DD]   the rule book on a day (default 2026-12-09)
//!   infractions_check eras                every day the book or the NCAA's process changes
//!   infractions_check real                the real targets (`data/real-world/infractions.json`)
//!   infractions_check world <world file>  a world's found cases beside the real ones
//!   infractions_check world new [scale] [history_years] [seed]
//!                                         builds a small world first (stand-in games;
//!                                         defaults 0.02, 30, 467; ask Cain before a
//!                                         run, it is a world build)
//!
//! `AFM_ROWS=<dir>` also writes every act, lead and case as CSV rows
//! (`acts.csv`, `leads.csv`, `cases.csv`; lane IF9); `AFM_SAVE=<file>` writes
//! the world a `world new` built, to read again with `world <file>`.

use afm_engine::calendar::Date;
use afm_engine::world::{World, WorldOptions};
use afm_tools::infractions as inf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str).unwrap_or("book") {
        "book" => {
            let d = args.get(1).map(|s| parse(s)).unwrap_or(Date::ymd(2026, 12, 9));
            print!("{}", inf::book_text(d));
        }
        "eras" => print!("{}", inf::eras_text()),
        "real" => print!("{}", inf::real_text(&inf::real())),
        "world" => {
            let w = world(&args[1..]);
            if let Ok(path) = std::env::var("AFM_SAVE") {
                afm_engine::save::write_world(&w, std::path::Path::new(&path), "", "", None).expect("the world file");
            }
            if let Ok(dir) = std::env::var("AFM_ROWS") {
                inf::write_rows(&w, std::path::Path::new(&dir)).expect("the rows");
            }
            let real = inf::real();
            print!("{}", inf::review_text(&w));
            print!("{}", inf::commission_text(&w, &real));
            print!("{}\n{}", inf::world_text(&inf::measure(&w), &real), inf::real_text(&real));
        }
        other => {
            eprintln!("unknown part {other}: book, eras, real or world");
            std::process::exit(2);
        }
    }
}

fn parse(s: &str) -> Date {
    let p: Vec<u32> = s.split('-').filter_map(|x| x.parse().ok()).collect();
    assert!(p.len() == 3, "a date as YYYY-MM-DD");
    Date::ymd(p[0] as i32, p[1], p[2])
}

fn world(args: &[String]) -> World {
    let first = args.first().map(String::as_str).unwrap_or("new");
    if first != "new" {
        return afm_engine::save::read_world(std::path::Path::new(first)).expect("a world file");
    }
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.02);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(467);
    let t = std::time::Instant::now();
    let w = World::new(WorldOptions {
        seed,
        scale,
        history_years: years,
        engine_from: Some(2100),
        hs_engine_years: None,
        stop_jan1: true,
        ..Default::default()
    });
    eprintln!("built a world: scale {scale}, {years} years, seed {seed}, {:.0} s", t.elapsed().as_secs_f64());
    w
}
