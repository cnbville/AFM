//! Your June camp by your name (national recruiting lane NR9,
//! `world/scouting/camp.rs`) measured on a played world: for the programs
//! named (or a spread of them) and for each level, the kids expected on one
//! camp Saturday at full size, how many of them are the program's own
//! board, how many states they come from, how far, and their families'
//! money, beside real camps: Clemson, 3 June 2025, over 500 from 32
//! states; Buffalo, 6 June 2026, 559 from 18 states and Canada; Penn State,
//! June camps of about 300 to 350; Florida A&M, June 2026, nearly 400 from
//! Florida and its neighbours (read in search results).
//! Usage: camp_check <world file | new [scale] [history_years] [seed] [out]> [program ...]
//! (`new` defaults: 0.05, 3, 709; stand-in games, played on to the second
//! Saturday of June and written to `out`)

use std::collections::BTreeMap;

use afm_engine::world::data::Division;
use afm_engine::world::scouting::{camp, dept};
use afm_engine::world::{World, WorldOptions, geo};

const NAMED: [&str; 16] = [
    "Alabama",
    "Ohio State",
    "Texas",
    "Clemson",
    "Penn State",
    "Florida State",
    "Iowa State",
    "Purdue",
    "Vanderbilt",
    "Boise State",
    "Toledo",
    "Buffalo",
    "Akron",
    "North Dakota State",
    "Florida A&M",
    "Montana",
];

/// One camp Saturday's expected crowd at full size.
struct Crowd {
    all: f64,
    board: f64,
    states: f64,
    far: f64,
    money: f64,
    schools: f64,
}

fn crowd(w: &World, prog: usize) -> Crowd {
    let scale = w.options.scale;
    let watch: std::collections::HashSet<usize> = dept::watch(w, prog).into_iter().collect();
    // A small world's board is as big as a full one's, out of fewer kids.
    let board_up = (1.0 / scale).min(320.0 / watch.len().max(1) as f64).max(1.0);
    let home = geo::campus(w.programs[prog].state, &w.programs[prog].city);
    let mut by: BTreeMap<usize, f64> = BTreeMap::new();
    let mut schools: BTreeMap<usize, f64> = BTreeMap::new();
    let mut c = Crowd { all: 0.0, board: 0.0, states: 0.0, far: 0.0, money: 0.0, schools: 0.0 };
    for (i, chance) in camp::odds(w, prog, w.dates.season) {
        let p = &w.people[i];
        let mine = watch.contains(&i);
        // Each kid comes on one of the two Saturdays.
        let n = 0.5 * chance * if mine { board_up } else { 1.0 / scale };
        c.all += n;
        if mine {
            c.board += n;
        }
        let h = &w.high_schools[p.hs];
        *by.entry(h.state).or_default() += n;
        *schools.entry(p.hs).or_default() += n;
        c.money += n * p.family_money();
        if geo::miles_between(geo::place(h.state, &h.town), home) > 250.0 {
            c.far += n;
        }
    }
    c.states = by.values().map(|n| 1.0 - (-n).exp()).sum();
    // Schools that send three or more (Poisson).
    c.schools = schools.values().map(|&n| 1.0 - (-n).exp() * (1.0 + n + n * n / 2.0)).sum();
    let k = c.all.max(1e-9);
    c.money /= k;
    c.far /= k;
    c
}

fn row(name: &str, w: &World, j: usize) {
    let c = crowd(w, j);
    let p = &w.programs[j];
    println!(
        "{name:<22} {:<4} name {:.2} (prestige {:.2}): {:>5.0} a day, {:>4.0} on the board, {:>4.1} states, {:>3.0}% past 250 miles, money {:.2}, {:.0} schools with 3+",
        format!("{:?}", p.division),
        camp::draw(w, p),
        p.prestige,
        c.all,
        c.board,
        c.states,
        100.0 * c.far,
        c.money,
        c.schools
    );
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut w = if args.first().is_some_and(|a| a == "new") {
        let num = |k: usize| args.get(k).and_then(|s| s.parse::<f64>().ok());
        let (scale, years, seed) =
            (num(1).unwrap_or(0.05), num(2).unwrap_or(3.0) as u32, num(3).unwrap_or(709.0) as u32);
        let t = std::time::Instant::now();
        let mut w = World::new(WorldOptions {
            seed,
            scale,
            history_years: years,
            engine_from: Some(2100),
            stop_jan1: true,
            ..Default::default()
        });
        eprintln!("built in {:.0} s, today {:?}", t.elapsed().as_secs_f64(), w.today);
        while w.today < camp::days(w.dates.season.max(w.today.year()))[0] {
            w.advance_day();
        }
        eprintln!("played on to {:?} at {:.0} s", w.today, t.elapsed().as_secs_f64());
        if let Some(out) = args.get(4) {
            afm_engine::save::write_world(&w, std::path::Path::new(out), "camp_check", "camp_check", None)
                .expect("write the world file");
        }
        args.clear();
        w
    } else {
        let path = args.remove(0);
        afm_engine::save::read_world(std::path::Path::new(&path)).expect("read the world file")
    };
    let _ = &mut w;
    println!("World seed {}, scale {}, {:?}, season {}", w.options.seed, w.options.scale, w.today, w.dates.season);
    let named: Vec<String> = if args.is_empty() { NAMED.iter().map(|s| s.to_string()).collect() } else { args };
    for n in &named {
        if let Some(j) = (0..w.programs.len()).find(|&j| w.program_name(j) == *n) {
            row(n, &w, j);
        }
    }
    println!();
    for d in [Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3] {
        let mut v: Vec<(f64, f64, f64)> = (0..w.programs.len())
            .filter(|&j| w.programs[j].division == d && w.programs[j].plays(w.year))
            // Every program at the top level, a fifth of the others.
            .filter(|&j| d == Division::FBS || j % 5 == 0)
            .map(|j| {
                let c = crowd(&w, j);
                (c.all, c.states, c.far)
            })
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let at = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
        let line: Vec<String> = [0.0, 0.1, 0.5, 0.9, 1.0]
            .iter()
            .map(|&q| {
                let x = at(q);
                format!("{:.0} from {:.0}", x.0, x.1)
            })
            .collect();
        println!("{d:?} ({} programs), kids a day and states, least to most: {}", v.len(), line.join(" | "));
    }
}
