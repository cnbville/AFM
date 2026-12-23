//! Verbal commitments followed day by day (recruiting gap 4, "commitments
//! are frozen until December"): a world file played on, stand-in games,
//! through its next signing days. Every day it reads who is committed
//! where and writes a row for each commitment given, broken, flipped or
//! signed, with the reason on his card; at the end it prints, by the
//! school's level and by his stars, how many commitments broke and in
//! which month, beside the real shares in `data/real-world/decommits.json`.
//!
//! `commit_check <world file> <days> [rows.csv] [world file to write]`.
//! `AFM_LIFT=1` ends the NCAA penalties the world carries first: worlds
//! built 2026-12-11 to 12-21 have nearly every FBS program under a ban.

use afm_engine::calendar::Date;
use afm_engine::world::World;
use afm_engine::world::data::Division;
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::path::Path;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

const LEVELS: [&str; 5] = ["P4", "G5", "FCS", "lower", "none"];

fn level(w: &World, j: Option<usize>) -> usize {
    let Some(j) = j else { return 4 };
    let p = &w.programs[j];
    match p.division {
        Division::FBS if p.power_four() => 0,
        Division::FBS => 1,
        Division::FCS => 2,
        _ => 3,
    }
}

/// A recruit's commitment as last seen: the school, the day he gave it,
/// a walk-on's, and how many notes his card held.
#[derive(Clone, Copy)]
struct Seen {
    at: usize,
    since: Date,
    walk_on: bool,
    notes: usize,
}

struct Row {
    day: Date,
    id: u32,
    stars: u8,
    from: Option<usize>,
    to: Option<usize>,
    /// Days since he gave the commitment that ended.
    held: i32,
    what: &'static str,
    walk_on: bool,
    why: String,
}

fn stars_of(p: &afm_engine::world::Person) -> u8 {
    if p.player.position.is_specialist() { p.camp_stars } else { p.stars }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t = std::time::Instant::now();
    let mut w = afm_engine::save::read_world(Path::new(&args[1])).expect("read the world");
    let days: u32 = args[2].parse().expect("days");
    w.options.engine_from = Some(2100);
    if std::env::var("AFM_LIFT").is_ok() {
        lift(&mut w);
    }
    eprintln!("read in {:.0} s, stands at {}", t.elapsed().as_secs_f64(), afm_engine::calendar::date_text(w.today));
    let mut seen: HashMap<u32, Seen> = HashMap::new();
    let mut rows: Vec<Row> = Vec::new();
    look(&w, &mut seen, &mut rows, true);
    let t = std::time::Instant::now();
    for d in 0..days {
        if std::env::var("AFM_LIFT").is_ok() {
            lift(&mut w);
        }
        w.advance_day();
        look(&w, &mut seen, &mut rows, false);
        if d % 30 == 29 {
            eprintln!("{} ({:.0} s)", afm_engine::calendar::date_text(w.today), t.elapsed().as_secs_f64());
        }
    }
    if let Some(f) = args.get(3).filter(|f| *f != "-") {
        let mut out = std::io::BufWriter::new(std::fs::File::create(f).expect("rows"));
        writeln!(out, "day,id,stars,what,held,walk_on,from,from_level,to,to_level,why").unwrap();
        let name = |j: Option<usize>| j.map_or(String::new(), |j| w.program_name(j).replace(',', " "));
        for r in &rows {
            writeln!(
                out,
                "{}-{:02}-{:02},{},{},{},{},{},{},{},{},{},{}",
                r.day.year(),
                r.day.month(),
                r.day.day(),
                r.id,
                r.stars,
                r.what,
                r.held,
                r.walk_on as u8,
                name(r.from),
                LEVELS[level(&w, r.from)],
                name(r.to),
                LEVELS[level(&w, r.to)],
                r.why.replace(',', ";")
            )
            .unwrap();
        }
    }
    report(&w, &rows);
    if let Some(f) = args.get(4) {
        afm_engine::save::write_world(&w, Path::new(f), "commit_check", "", None).expect("write the world");
    }
}

/// Ends every penalty a program carries.
fn lift(w: &mut World) {
    for g in w.programs.iter_mut() {
        g.era.cut = 0;
        g.era.cut_until = 0;
        g.era.ban_until = 0;
    }
}

/// Today's commitments against yesterday's.
fn look(w: &World, seen: &mut HashMap<u32, Seen>, rows: &mut Vec<Row>, first: bool) {
    let day = w.today;
    for p in &w.people {
        let id = p.player.id;
        let now = p.cal.commit;
        let signed = p.cal.signed;
        let old = seen.get(&id).copied();
        if old.is_none() && (now.is_none() || signed.is_some()) {
            continue;
        }
        let why = |from: usize| p.notes.get(from..).and_then(|n| n.last()).map(|n| n.to_string()).unwrap_or_default();
        let mut push = |what, from, to, held, walk_on, why| {
            rows.push(Row { day, id, stars: stars_of(p), from, to, held, what, walk_on, why })
        };
        match (old, now, signed) {
            (Some(o), _, Some(s)) => {
                let held = o.since.days_to(day);
                push(
                    if s.program == o.at { "signed" } else { "signed elsewhere" },
                    Some(o.at),
                    Some(s.program),
                    held,
                    o.walk_on,
                    why(o.notes),
                );
                seen.remove(&id);
            }
            (Some(o), None, None) => {
                push("broken", Some(o.at), None, o.since.days_to(day), o.walk_on, why(o.notes));
                seen.remove(&id);
            }
            (Some(o), Some(c), None) if c.0 != o.at => {
                push("flip", Some(o.at), Some(c.0), o.since.days_to(day), o.walk_on, why(o.notes));
                seen.insert(id, Seen { at: c.0, since: c.1, walk_on: c.2, notes: p.notes.len() });
            }
            (None, Some(c), None) => {
                if !first {
                    push("commit", None, Some(c.0), 0, c.2, String::new());
                }
                seen.insert(id, Seen { at: c.0, since: c.1, walk_on: c.2, notes: p.notes.len() });
            }
            (Some(o), Some(_), None) if o.notes != p.notes.len() => {
                seen.insert(id, Seen { notes: p.notes.len(), ..o });
            }
            _ => {}
        }
    }
}

fn report(w: &World, rows: &[Row]) {
    println!("world seed {}, to {}", w.options.seed, afm_engine::calendar::date_text(w.today));
    let mut by_what: BTreeMap<(&str, &str), u32> = BTreeMap::new();
    // Broken scholarship commitments by month, by group.
    let mut months: BTreeMap<(&str, i32, u32), u32> = BTreeMap::new();
    let mut given: BTreeMap<String, (u32, u32, u32)> = BTreeMap::new();
    for r in rows.iter().filter(|r| !r.walk_on) {
        let at = LEVELS[level(w, r.from.or(r.to))];
        *by_what.entry((at, r.what)).or_default() += 1;
        let ended = r.from.is_some();
        let broke = ended && r.what != "signed";
        if broke {
            *months.entry((at, r.day.year(), r.day.month())).or_default() += 1;
        }
        if ended {
            for g in [at.to_string(), format!("{}-star", r.stars)] {
                let e = given.entry(g).or_default();
                e.0 += 1;
                e.1 += broke as u32;
                e.2 += (r.what == "flip" || r.what == "signed elsewhere") as u32;
            }
        }
    }
    println!("\nscholarship commitments ended, by group: ended, broken (share), of them straight to another school");
    for (g, (n, b, f)) in &given {
        println!("  {g}: {n}, {b} ({:.1}%), {f}", 100.0 * *b as f64 / (*n).max(1) as f64);
    }
    println!("\nwhat happened, by level:");
    for ((at, what), n) in &by_what {
        println!("  {at} {what}: {n}");
    }
    println!("\nbroken by month:");
    for ((at, y, m), n) in &months {
        println!("  {at} {y}-{m:02}: {n}");
    }
}
