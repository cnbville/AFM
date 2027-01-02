//! Who bargains for a player's money (delegation step 4,
//! `world/dealing.rs`; how it works in
//! `docs/reference/how-it-works/recruiting.md`, "Who bargains over the money"): a world
//! played on across its January window and signing day, stand-in games, and
//! every deal made on the way: a school's offer to keep a man, a transfer's
//! and a signee's. Play it once with `AFM_NEGOTIATION=off` (every school
//! pays the market's price, as before) and once without, then set the two
//! beside each other.
//! Usage: dealing_check coaches <world file>: every coach's Negotiation by
//!          level and job, and what each FBS pair wins back.
//!        dealing_check play <world file> <days> <out.csv>
//!        dealing_check read <off.csv> <on.csv>

use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::dealing;
use afm_engine::world::nil_bid::{self, DealKind};
use afm_engine::world::{Stage, World};
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::path::Path;

const LEVELS: [&str; 4] = ["Power 4", "other FBS", "FCS", "below"];

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("coaches") => coaches(&open(&a[2])),
        Some("play") => play(open(&a[2]), a[3].parse().expect("days"), &a[4]),
        Some("read") => read(&a[2], &a[3]),
        _ => eprintln!("dealing_check coaches|play|read, see the file's head"),
    }
}

fn open(path: &str) -> World {
    let mut w = afm_engine::save::open_world(Path::new(path)).expect("read the world");
    w.options.engine_from = Some(2100);
    eprintln!("read, {:?}", w.today);
    w
}

/// Mean, spread and the 10th, 50th and 90th in 100.
fn line(name: &str, v: &mut [f64]) {
    if v.is_empty() {
        return;
    }
    v.sort_by(|a, b| a.partial_cmp(b).expect("a number"));
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n).sqrt();
    let at = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    println!(
        "{name:<34} {:>6}  mean {mean:7.3}  sd {sd:6.3}  10% {:7.3}  50% {:7.3}  90% {:7.3}",
        v.len(),
        at(0.1),
        at(0.5),
        at(0.9)
    );
}

fn coaches(w: &World) {
    let mut by: BTreeMap<(usize, &str), Vec<f64>> = BTreeMap::new();
    for c in w.coaches.iter() {
        let Some(j) = c.job else { continue };
        let level = match j.employer {
            Employer::Nfl(_) => 4,
            Employer::College(p) => nil_bid::level(&w.programs[p]),
            Employer::HighSchool(_) => 5,
            Employer::Other(_) => continue,
        };
        let job = match j.role {
            Role::HeadCoach => "head coach",
            Role::OffensiveCoordinator | Role::DefensiveCoordinator => "coordinator",
            Role::PositionCoach(_) => "position coach",
        };
        by.entry((level, job)).or_default().push(c.negotiation());
    }
    println!("Negotiation by level and job");
    for ((l, job), v) in by.iter_mut() {
        line(&format!("{} {job}", ["Power 4", "other FBS", "FCS", "below", "NFL", "high school"][*l]), v);
    }
    println!("\nWhat a pair wins back against an average agent, and a school's best and worst");
    for (l, name) in LEVELS.iter().enumerate().take(3) {
        let mut v = Vec::new();
        for p in w.programs.iter().filter(|p| nil_bid::level(p) == l && p.collective.budget > 0.0) {
            let head = dealing::of_coach(w, p.head_coach);
            v.extend(p.position_coaches.iter().map(|&c| dealing::share(head, dealing::of_coach(w, c), 10.0)));
        }
        line(name, &mut v);
    }
}

fn play(mut w: World, days: u32, out: &str) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).expect("the rows"));
    writeln!(f, "day,kind,id,pos,stars,level,program,from,money,years,factor").unwrap();
    // The deal each man held yesterday, so each new one is written once.
    let mut held: HashMap<u32, (i32, f64, bool)> = HashMap::new();
    let mut first = true;
    for _ in 0..=days {
        let mut rows = Vec::new();
        for (i, p) in w.people.iter().enumerate() {
            if p.stage != Stage::College && p.stage != Stage::HighSchool {
                continue;
            }
            let signed = p.cal.signed.as_ref().filter(|_| p.stage == Stage::HighSchool).map(|s| s.program);
            let now = p.cal.nil_deal.map_or((0, 0.0, signed.is_some()), |d| (d.year, d.amount, signed.is_some()));
            if held.insert(p.player.id, now).unwrap_or((0, 0.0, false)) != now && !first {
                rows.push((i, signed));
            }
        }
        first = false;
        for (i, signed) in rows {
            let p = &w.people[i];
            let Some(j) = p.college.filter(|_| signed.is_none()).or(signed) else { continue };
            let d = p.cal.nil_deal;
            let kind = match d.map(|d| d.kind) {
                Some(DealKind::Keep) => "keep",
                Some(DealKind::Transfer) => "transfer",
                _ if signed.is_some() => "signee",
                _ => continue,
            };
            let from = p.path.iter().rev().nth(1).filter(|_| kind == "transfer").map_or(-1, |&c| c as i64);
            writeln!(
                f,
                "{:?},{kind},{},{},{},{},{j},{from},{:.0},{},{:.4}",
                w.today,
                p.player.id,
                p.player.position.name(),
                p.stars,
                nil_bid::level(&w.programs[j]),
                d.map_or(0.0, |d| d.amount),
                d.map_or(0, |d| (d.through - d.year + 1).max(1)),
                dealing::factor(&w, j, i)
            )
            .unwrap();
        }
        eprintln!("{:?}", w.today);
        w.advance_day();
    }
}

struct Deal {
    level: usize,
    program: usize,
    money: f64,
    factor: f64,
    stars: usize,
}

/// Each man's last deal of each kind.
fn rows(path: &str) -> BTreeMap<(String, u32), Deal> {
    let text = std::fs::read_to_string(path).expect("the rows");
    let mut out = BTreeMap::new();
    for l in text.lines().skip(1) {
        let v: Vec<&str> = l.split(',').collect();
        let id = v[2].parse().expect("an id");
        let n = |k: usize| v[k].parse::<f64>().expect("a number");
        out.insert(
            (v[1].to_string(), id),
            Deal { level: n(5) as usize, program: n(6) as usize, money: n(8), factor: n(10), stars: n(4) as usize },
        );
    }
    out
}

fn read(off: &str, on: &str) {
    let (a, b) = (rows(off), rows(on));
    println!(
        "{:<10}{:<11}{:>7}{:>7}{:>10}{:>10}{:>8}",
        "deal", "level", "before", "now", "$M before", "$M now", "change"
    );
    for kind in ["keep", "transfer", "signee"] {
        for (l, name) in LEVELS.iter().enumerate() {
            let sum = |x: &BTreeMap<(String, u32), Deal>| {
                let v: Vec<f64> = x.iter().filter(|d| d.0.0 == kind && d.1.level == l).map(|d| d.1.money).collect();
                (v.len(), v.iter().sum::<f64>() / 1.0e6)
            };
            let (x, y) = (sum(&a), sum(&b));
            if x.1 > 0.0 {
                println!(
                    "{kind:<10}{name:<11}{:>7}{:>7}{:>10.1}{:>10.1}{:>7.1}%",
                    x.0,
                    y.0,
                    x.1,
                    y.1,
                    100.0 * (y.1 / x.1 - 1.0)
                );
            }
        }
    }
    println!("\nPrice over the market's, weighed by money");
    for kind in ["keep", "transfer", "signee"] {
        for (l, name) in LEVELS.iter().enumerate() {
            let v: Vec<&Deal> = b.iter().filter(|d| d.0.0 == kind && d.1.level == l).map(|d| d.1).collect();
            let m: f64 = v.iter().map(|d| d.money).sum();
            if m > 0.0 {
                let mut f: Vec<f64> = v.iter().filter(|d| d.money > 0.0).map(|d| d.factor).collect();
                println!("{kind} {name}: {:.3}", v.iter().map(|d| d.money * d.factor).sum::<f64>() / m);
                line("", &mut f);
            }
        }
    }
    let mut same: HashMap<(&str, usize), (usize, usize)> = HashMap::new();
    for (k, d) in &a {
        if let Some(e) = b.get(k) {
            let s = same.entry((k.0.as_str(), if k.0 == "signee" { d.stars } else { 0 })).or_default();
            s.0 += 1;
            s.1 += (e.program == d.program) as usize;
        }
    }
    let mut keys: Vec<_> = same.into_iter().collect();
    keys.sort();
    println!("\nThe same school in both: {keys:?}");
}
