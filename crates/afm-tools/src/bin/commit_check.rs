//! Verbal commitments followed day by day (recruiting gap 4, "commitments
//! are frozen until December"): a world file played on, stand-in games,
//! through its next signing days. Every day it reads who is committed
//! where and writes a row for each commitment given, broken, flipped or
//! signed, with the reason on his card; at the end it prints, by the
//! school's level and by his stars, how many commitments broke and in
//! which month, beside the real shares in `data/real-world/decommits.json`.
//! Then the days staffs put on their offers (exploding offers,
//! `world/deadlines`): how many a program set, what came of each, and how
//! the commitments given under one held beside the rest.
//!
//! `commit_check <world file> <days> [rows.csv] [world file to write]`.
//! `AFM_DATES=off` plays the world without a day on any AI offer;
//! `AFM_PROFILE=1` prints what each step of the days cost.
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
    afm_engine::debug::clock_profile(&w);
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
    let mut on: BTreeMap<(&str, i32, u32), u32> = BTreeMap::new();
    for r in rows.iter().filter(|r| !r.walk_on && matches!(r.what, "commit" | "flip")) {
        *on.entry((LEVELS[level(w, r.to)], r.day.year(), r.day.month())).or_default() += 1;
    }
    println!("\ngiven by month:");
    for ((at, y, m), n) in &on {
        println!("  {at} {y}-{m:02}: {n}");
    }
    dates(w, rows);
}

/// The days staffs put on their offers in the window, and what they came to.
fn dates(w: &World, rows: &[Row]) {
    use afm_engine::world::deadlines::{Deadline, State};
    let all: Vec<&Deadline> = w.deadlines.dates.iter().collect();
    println!("\ndays on offers: {} kept in the world", all.len());
    if all.is_empty() {
        return;
    }
    let playing = |k: usize| w.programs.iter().filter(|p| p.plays(w.year) && level(w, Some(p.id)) == k).count();
    println!(
        "  level: programs, set (a program), of them for the extra, yes, gone, slid, off, elsewhere, still open; moved back; days given; pressed yeses"
    );
    for (k, name) in LEVELS.iter().enumerate().take(4) {
        let v: Vec<&&Deadline> = all.iter().filter(|x| level(w, Some(x.prog)) == k).collect();
        if v.is_empty() {
            continue;
        }
        let n = |f: &dyn Fn(&Deadline) -> bool| v.iter().filter(|x| f(x)).count();
        let progs = playing(k).max(1);
        println!(
            "  {name}: {progs}, {} ({:.1}), {}, {}, {}, {}, {}, {}, {}; {}; {:.1}; {}",
            v.len(),
            v.len() as f64 / progs as f64,
            n(&|x| x.is_extra()),
            n(&|x| matches!(x.state, State::Yes(_))),
            n(&|x| matches!(x.state, State::Gone(_))),
            n(&|x| matches!(x.state, State::Slid(_))),
            n(&|x| matches!(x.state, State::Off(_))),
            n(&|x| matches!(x.state, State::Elsewhere(_))),
            n(&|x| x.open()),
            n(&|x| x.more > 0),
            v.iter().map(|x| x.set.days_to(x.by) as f64).sum::<f64>() / v.len() as f64,
            n(&|x| x.soft >= 0.35),
        );
    }
    let at: HashMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    let mut stars = [[0u32; 3]; 6];
    let mut months: BTreeMap<(i32, u32), u32> = BTreeMap::new();
    for x in all.iter().filter(|x| level(w, Some(x.prog)) < 2) {
        *months.entry((x.set.year(), x.set.month())).or_default() += 1;
        let Some(&i) = at.get(&x.id) else { continue };
        let s = &mut stars[stars_of(&w.people[i]).min(5) as usize];
        s[0] += 1;
        s[1] += matches!(x.state, State::Yes(_)) as u32;
        s[2] += matches!(x.state, State::Gone(_)) as u32;
    }
    println!("  FBS by stars: set, yes, gone");
    for (k, s) in stars.iter().enumerate().filter(|(_, s)| s[0] > 0) {
        println!("    {k}-star: {}, {}, {}", s[0], s[1], s[2]);
    }
    println!(
        "  FBS set by month: {}",
        months.iter().map(|((y, m), n)| format!("{y}-{m:02} {n}")).collect::<Vec<_>>().join(", ")
    );
    // The commitments that ended, by whether he gave his word under a day.
    let under = |r: &Row| {
        r.from.is_some_and(|j| w.deadlines.of(r.id).iter().any(|x| x.prog == j && matches!(x.state, State::Yes(_))))
    };
    println!("  scholarship commitments ended, broken (share), by whether he gave his word under a day:");
    for (k, name) in LEVELS.iter().enumerate().take(4) {
        for (dated, what) in [(true, "under a day"), (false, "on his own")] {
            let v: Vec<&Row> = rows
                .iter()
                .filter(|r| !r.walk_on && r.from.is_some() && level(w, r.from) == k && under(r) == dated)
                .collect();
            if v.is_empty() {
                continue;
            }
            let broke = v.iter().filter(|r| r.what != "signed").count();
            println!("    {name} {what}: {}, {broke} ({:.1}%)", v.len(), 100.0 * broke as f64 / v.len() as f64);
        }
    }
    println!("  examples:");
    for x in all.iter().filter(|x| level(w, Some(x.prog)) < 2).step_by((all.len() / 25).max(1)).take(25) {
        let Some(&i) = at.get(&x.id) else { continue };
        let p = &w.people[i];
        println!(
            "    {} ({}-star {}) {}: {} to {}{}, {:?}; {}",
            p.name,
            stars_of(p),
            p.player.position,
            w.program_name(x.prog),
            afm_engine::calendar::date_text(x.set),
            afm_engine::calendar::date_text(x.by),
            if x.is_extra() { " (its best number)" } else { "" },
            x.state,
            p.notes
                .iter()
                .rev()
                .find(|n| n.contains(w.program_name(x.prog)))
                .map(|n| n.to_string())
                .unwrap_or_default()
        );
    }
}
