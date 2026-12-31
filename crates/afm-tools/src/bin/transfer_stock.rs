//! How many of a college roster's men came from another school, fall by fall,
//! beside real rosters (`data/real-world/transfer_stock.json`, from
//! `scripts/transfer_stock.py`; 2026-12-30).
//!
//! `transfer_stock new <scale> <history years> <seed> <first fall> <last fall> [rows.csv] [world file to write]`
//! builds a world to the first fall's February and plays it on, games on the
//! stand-in; `transfer_stock <world file> <last fall> [rows.csv]` plays a
//! world file on. Every September 1 each level's rosters are read: the men
//! who were on another college's roster before, by the highest level they
//! came from and by their years since high school, and where the last year's
//! new transfers came from.
//!
//! A real roster shows only the schools whose rosters are listed: Division I
//! nearly all, junior colleges never and the rest rarely. So `listed` counts
//! the men who came from another Division I school, the number to set beside
//! a real one; `any` counts everybody.

use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

use afm_engine::calendar::Date;
use afm_engine::world::data::Division;
use afm_engine::world::{Stage, World, WorldOptions, ncaa};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

const TIERS: [&str; 5] = ["Power 4", "rest of FBS", "FCS", "below", "junior college"];

fn tier(w: &World, j: usize) -> usize {
    let p = &w.programs[j];
    match p.division {
        Division::FBS if p.power_four() => 0,
        Division::FBS => 1,
        Division::FCS => 2,
        Division::JUCO => 4,
        _ => 3,
    }
}

/// Where everyone played last fall: his school.
type Last = HashMap<u32, usize>;

fn read(w: &World, last: &Last, rows: &mut Option<impl Write>) -> Last {
    let fall = w.today.year();
    let mut now = Last::new();
    let mut schools = [0usize; 5];
    // By tier and years since high school: men, from Division I, from anywhere.
    let mut by = [[[0usize; 3]; 6]; 5];
    // By tier, the highest level he came from.
    let mut from = [[0usize; 5]; 5];
    // By tier, where last year's roster had this year's new transfers.
    let mut new = [[0usize; 5]; 5];
    for (j, prog) in w.programs.iter().enumerate() {
        if !prog.plays(fall) {
            continue;
        }
        let t = tier(w, j);
        let academy = ncaa::service_academy(prog);
        if !academy {
            schools[t] += 1;
        }
        for &i in &prog.roster {
            let p = &w.people[i];
            if p.stage != Stage::College || p.cal.portal.is_some() {
                continue;
            }
            let id = p.player.id;
            now.insert(id, j);
            if academy {
                continue;
            }
            let since = (fall - p.class_of + 1).clamp(1, 6) as usize;
            let high = p.path.iter().filter(|&&s| s != j).map(|&s| tier(w, s)).min();
            let row = &mut by[t][since - 1];
            row[0] += 1;
            if let Some(h) = high {
                row[1] += (h < 3) as usize;
                row[2] += 1;
                from[t][h] += 1;
            }
            let was = last.get(&id).copied().filter(|&s| s != j);
            if let Some(s) = was {
                new[t][tier(w, s)] += 1;
            }
            if let Some(f) = rows {
                let path: Vec<String> = p.path.iter().map(|&s| tier(w, s).to_string()).collect();
                writeln!(
                    f,
                    "{fall},{j},{t},{since},{},{},{},{},{},{:.1},{:?},{}",
                    path.join("-"),
                    p.transfers,
                    p.college_seasons,
                    p.walk_on as u8,
                    p.stars,
                    p.player.overall(),
                    p.last_role,
                    was.map_or("-".into(), |s| tier(w, s).to_string()),
                )
                .expect("write the rows");
            }
        }
    }
    println!("\n== September 1, {fall} ==");
    for t in 0..4 {
        let n = schools[t].max(1) as f64;
        let men: usize = by[t].iter().map(|r| r[0]).sum();
        let of = |k: usize| 100.0 * by[t].iter().map(|r| r[k]).sum::<usize>() as f64 / men.max(1) as f64;
        println!(
            "{}: {} schools of {:.1} men; from another school: listed {:.1}%, any {:.1}%",
            TIERS[t],
            schools[t],
            men as f64 / n,
            of(1),
            of(2)
        );
        let years: Vec<String> = by[t]
            .iter()
            .enumerate()
            .map(|(k, r)| {
                let s = |x: usize| x as f64 / r[0].max(1) as f64;
                format!("{}: {:.1} men, {:.2} listed, {:.2} any", k + 1, r[0] as f64 / n, s(r[1]), s(r[2]))
            })
            .collect();
        println!("  by years since high school: {}", years.join("; "));
        let a = |r: &[usize; 5]| {
            r.iter().zip(TIERS).map(|(x, l)| format!("{l} {:.1}", *x as f64 / n)).collect::<Vec<_>>().join(", ")
        };
        println!("  men a school by the highest level they came from: {}", a(&from[t]));
        if !last.is_empty() {
            println!(
                "  new this year from another roster {:.1} a school: {}",
                new[t].iter().sum::<usize>() as f64 / n,
                a(&new[t])
            );
        }
    }
    std::io::stdout().flush().expect("print");
    now
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t = std::time::Instant::now();
    let num = |k: usize| args[k].parse::<i32>().expect("a number");
    let (mut w, first, end, csv, out) = if args[1] == "new" {
        let first = num(5);
        let w = World::new(WorldOptions {
            seed: num(4) as u32,
            scale: args[2].parse().expect("the scale"),
            history_years: num(3) as u32,
            start_year: first,
            engine_from: Some(2100),
            ..Default::default()
        });
        (w, first, num(6), args.get(7), args.get(8))
    } else {
        let mut w = afm_engine::save::open_world(Path::new(&args[1])).expect("read the world");
        w.options.engine_from = Some(2100);
        let y = w.today.year() + (w.today > Date::ymd(w.today.year(), 9, 1)) as i32;
        (w, y, num(2), args.get(3), None)
    };
    println!("the world stands on {:?} after {:.0} s", w.today.parts(), t.elapsed().as_secs_f64());
    let mut rows = csv.map(|p| std::io::BufWriter::new(std::fs::File::create(p).expect("make the rows' file")));
    if let Some(f) = &mut rows {
        writeln!(f, "fall,school,tier,since,path,transfers,seasons,walk_on,stars,overall,role,was").expect("write");
    }
    let mut last = Last::new();
    for y in first..=end {
        while w.today < Date::ymd(y, 9, 1) {
            w.advance_day();
        }
        last = read(&w, &last, &mut rows);
        eprintln!("{y} read after {:.0} s", t.elapsed().as_secs_f64());
    }
    if let Some(p) = out {
        afm_engine::save::write_world(&w, Path::new(p), "local", "", None).expect("write the world");
    }
}
