//! What every roster carries by position: each college level's, the NFL's
//! and the high schools', as shares of the roster beside the real ones, and
//! how many college men changed position group this fall beside the real
//! rate (`data/real-world/scripts/roster_counts.py`: ESPN rosters 2022-25;
//! the NFL's from nflverse's weekly rosters, week 10 of 2022-25, practice
//! squads in).
//! Usage: roster_shares <world file>
//!        roster_shares new [scale] [history_years] [seed] [out file]
//! `new` builds a small world on the stand-in first (defaults 0.05, 1, 761;
//! about 25 minutes on 4 cores alone). Measures only.

use afm_engine::positions::{POSITION_COUNT, Position};
use afm_engine::world::data::Division;
use afm_engine::world::{Stage, World, WorldOptions};
use std::path::Path;

const GROUPS: [&str; 11] = ["QB", "RB", "WR", "TE", "OL", "DL", "LB", "DB", "K", "P", "LS"];

/// Real shares of a roster in percent, in `GROUPS`' order: FBS and FCS
/// 2025, and an NFL club's men, practice squad in, 2022-25 (the rosters list
/// most edge rushers of a 3-4 as linebackers, so the front seven is split as
/// `draft_demand.json` splits it).
const FBS: [f64; 11] = [4.7, 6.8, 13.2, 6.2, 16.9, 15.5, 11.6, 18.7, 2.7, 1.7, 2.0];
const FCS: [f64; 11] = [5.1, 7.1, 13.7, 5.8, 16.6, 15.3, 12.1, 18.8, 3.0, 1.2, 1.8];
const NFL: [f64; 11] = [4.5, 7.5, 12.3, 6.7, 17.4, 19.1, 9.2, 18.9, 1.6, 1.5, 1.5];

/// Returning college men who are listed in another group (specialists as
/// one) a year later, in percent: 4.6 to 5.4 in FBS, 4.4 to 6.3 in FCS.
const REAL_CHANGED: &str = "4.6-5.4 in FBS, 4.4-6.3 in FCS";

fn group(p: Position) -> usize {
    match p {
        Position::QB => 0,
        Position::RB => 1,
        Position::WR => 2,
        Position::TE => 3,
        Position::OT | Position::IOL => 4,
        Position::EDGE | Position::DT => 5,
        Position::LB => 6,
        Position::CB | Position::S => 7,
        Position::K => 8,
        Position::P => 9,
        Position::LS => 10,
    }
}

fn row(name: &str, teams: usize, n: &[usize; POSITION_COUNT], real: Option<&[f64; 11]>) {
    let all: usize = n.iter().sum();
    let mut g = [0usize; 11];
    for p in Position::ALL {
        g[group(p)] += n[p.index()];
    }
    print!("{name:5} {teams:5} teams {:6.1} men:", all as f64 / teams.max(1) as f64);
    for (k, x) in g.iter().enumerate() {
        print!("  {} {:.1}", GROUPS[k], 100.0 * *x as f64 / all.max(1) as f64);
        if let Some(r) = real {
            print!(" ({:.1})", r[k]);
        }
    }
    println!();
    let share = |p: Position| 100.0 * n[p.index()] as f64 / all.max(1) as f64;
    println!(
        "      OT {:.1} IOL {:.1} EDGE {:.1} DT {:.1} CB {:.1} S {:.1}",
        share(Position::OT),
        share(Position::IOL),
        share(Position::EDGE),
        share(Position::DT),
        share(Position::CB),
        share(Position::S)
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let first = args.get(1).expect("a world file, or new");
    let w = if first == "new" {
        let scale: f64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.05);
        let history_years: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
        let seed: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(761);
        let w = World::new(WorldOptions { seed, scale, history_years, engine_from: Some(2100), ..Default::default() });
        if let Some(out) = args.get(5) {
            afm_engine::save::write_world(&w, Path::new(out), "roster_shares", "roster_shares", None)
                .expect("write the world file");
        }
        w
    } else {
        afm_engine::save::read_world(Path::new(first)).expect("read the world file")
    };
    println!("{:?}; shares of the roster in percent, (real)", w.today);
    let (mut men, mut changed, mut spot) = (0usize, 0usize, 0usize);
    let season = w.season_of(w.today);
    let mut moves = std::collections::BTreeMap::new();
    for d in [Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO] {
        let mut n = [0; POSITION_COUNT];
        let mut teams = 0;
        for p in w.programs.iter().filter(|p| p.division == d && !p.roster.is_empty()) {
            teams += 1;
            for &i in &p.roster {
                let q = &w.people[i].player;
                n[q.position.index()] += 1;
                // Men back from the season before, as the real count reads.
                if w.people[i].class_of >= season {
                    continue;
                }
                men += 1;
                // Moved at this fall's look: he turned a year older right
                // after it, with the season's development.
                if let [.., (_, from), (age, to)] = q.position_history[..]
                    && age + 1 == q.age
                {
                    spot += 1;
                    if group(from) != group(to) {
                        changed += 1;
                        *moves.entry((GROUPS[group(from)], GROUPS[group(to)])).or_insert(0usize) += 1;
                    }
                }
            }
        }
        let real = match d {
            Division::FBS => Some(&FBS),
            Division::FCS => Some(&FCS),
            _ => None,
        };
        row(d.name(), teams, &n, real);
    }
    let (mut nfl, mut hs) = ([0; POSITION_COUNT], [0; POSITION_COUNT]);
    for p in &w.people {
        if p.stage == Stage::HighSchool {
            hs[p.player.position.index()] += 1;
        }
        if p.stage == Stage::Pro && p.pro.as_ref().is_some_and(|c| c.team.is_some()) {
            nfl[p.player.position.index()] += 1;
        }
    }
    row("NFL", 32, &nfl, Some(&NFL));
    row("HS", w.high_schools.len(), &hs, None);
    let pct = |k: usize| 100.0 * k as f64 / men.max(1) as f64;
    println!(
        "returning college men moved to another spot this fall: {:.1}%, to another group {:.1}% (real {REAL_CHANGED})",
        pct(spot),
        pct(changed)
    );
    let mut top: Vec<_> = moves.into_iter().collect();
    top.sort_by_key(|m| (std::cmp::Reverse(m.1), m.0));
    let top: Vec<String> = top.iter().take(12).map(|((a, b), n)| format!("{a} to {b} {n}")).collect();
    println!("  {}", top.join(", "));
}
