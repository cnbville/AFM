//! Who calls the plays on a built world's teams, beside the real counts
//! (`world/staff/calls.rs`): how many head coaches call a side by level and
//! by the side they came up on, how bold head coaches are beside their
//! coordinators, and, played on with every NFL and college game on the
//! engine, who takes the calls over or hands them on during each season.
//! Real: 22 of the NFL's 32 head coaches called one side to open 2025, 19
//! by mid-November; two to four changes in an NFL season.
//! Usage: calls_check <world file> [seasons to play, 1]

use std::collections::BTreeMap;
use std::path::Path;

use afm_engine::world::World;
use afm_engine::world::coach::Employer;
use afm_engine::world::infractions::Penalty;
use afm_engine::world::news::NewsKind;
use afm_engine::world::staff::calls;

/// A level's teams: name, head coach, coordinators.
fn teams(w: &World) -> Vec<(String, Option<usize>, [Option<usize>; 2])> {
    let mut v = Vec::new();
    for t in &w.nfl {
        v.push(("NFL".to_string(), t.head_coach, [t.oc, t.dc]));
    }
    for p in w.programs.iter().filter(|p| p.plays(w.year)) {
        v.push((format!("{:?}", p.division), p.head_coach, [p.oc, p.dc]));
    }
    v
}

fn who_calls(w: &World) {
    // Head coaches by level and own side: how many, how many call it.
    let mut n: BTreeMap<(String, &str), [u32; 2]> = BTreeMap::new();
    let mut bold: BTreeMap<String, [(f64, u32); 3]> = BTreeMap::new();
    for (level, head, staff) in teams(w) {
        let Some(h) = head else { continue };
        let own = calls::own_side(&w.coaches[h]);
        let key = own.map_or("no side", |o| if o { "offense" } else { "defense" });
        let e = n.entry((level.clone(), key)).or_default();
        e[0] += 1;
        e[1] += u32::from(calls::side(w, h).is_some());
        let b = bold.entry(level).or_default();
        for (k, c) in [Some(h), staff[0], staff[1]].into_iter().enumerate() {
            if let Some(c) = c {
                b[k].0 += w.coaches[c].personality.ambition;
                b[k].1 += 1;
            }
        }
    }
    println!("{:?}: head coaches who call a side", w.today);
    for ((level, side), [all, call]) in &n {
        println!("  {level:5} {side:8} {call:4} of {all:4} ({:.0}%)", 100.0 * f64::from(*call) / f64::from(*all));
    }
    println!("  ambition: head coach, offensive coordinator, defensive coordinator");
    for (level, b) in &bold {
        let m: Vec<String> = b.iter().map(|x| format!("{:.2}", x.0 / f64::from(x.1.max(1)))).collect();
        println!("  {level:5} {}", m.join("  "));
    }
}

/// One day on. The cuts on official visitors come off first: nobody here
/// reads them, and each one costs a visit day a pass over every person.
fn day(w: &mut World) {
    for c in &mut w.infractions.cases {
        c.penalties.retain(|p| !matches!(p, Penalty::Visits { .. }));
    }
    w.advance_day();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("a world file");
    let seasons: i32 = args.get(2).map_or(1, |x| x.parse().expect("seasons"));
    let mut w = afm_engine::save::read_world(Path::new(path)).expect("read the world");
    // High school games on the stand-in: no head coach here reads them, and
    // they are most of a season's time (the engine starts them this many
    // years before the start year; a negative count is years after it).
    w.options.hs_engine_years = Some(-50_i32 as u32);
    afm_engine::debug::hs_stand_in(&mut w);
    let first = w.year;
    while w.year < first + seasons {
        // After fall camp every head coach has settled it.
        while w.today < w.dates.nfl_weeks[0] {
            day(&mut w);
        }
        who_calls(&w);
        let (year, from) = (w.year, w.today);
        let end = w.dates.nfl_weeks[w.dates.nfl_weeks.len() - 1].add(2);
        while w.today < end {
            day(&mut w);
        }
        let mut by: BTreeMap<String, [u32; 2]> = BTreeMap::new();
        for n in w.news.iter().filter(|n| n.kind == NewsKind::PlayCalling && n.date.is_some_and(|d| d >= from)) {
            let level = n.program.map_or("NFL".to_string(), |p| format!("{:?}", w.programs[p].division));
            by.entry(level).or_default()[usize::from(n.text.contains("hands"))] += 1;
            println!("  {:?} {}", n.date.unwrap(), n.text);
        }
        for (level, [takes, gives]) in by {
            println!("{year} {level}: {takes} took the calls over during the season, {gives} handed them on");
        }
        let fired = |c: &Employer| matches!(c, Employer::Nfl(_));
        let out = w
            .coaches
            .iter()
            .flat_map(|c| &c.history)
            .filter(|s| s.to == year && s.ended == "fired during the season" && fired(&s.employer))
            .count();
        println!("{year} NFL: {out} coaches fired during the season");
        while w.year == year {
            day(&mut w);
        }
    }
}
