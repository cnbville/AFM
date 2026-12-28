//! NFL pay and the cap on a world played on (`world::pro::pay`): each
//! season's pay to men by the weeks they were on a club, the clubs' cash
//! against their men's seasons, careers against their seasons, and how the
//! clubs stood under the cap through the season.
//! Usage: pay_check new <scale> <history_years> <seed> <out world file>
//!        pay_check <world file> <seasons> [week to write the world at] [out]
//! Games are on the stand-in. Reads the public books only, so the same tool
//! runs on a commit from before the weekly pay (2026-12-24).

use afm_engine::same::Same;
use afm_engine::world::pro::{self, Status, money};
use afm_engine::world::{Stage, World, WorldOptions};
use std::collections::BTreeMap;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t0 = std::time::Instant::now();
    if args[1] == "new" {
        let w = World::new(WorldOptions {
            scale: args[2].parse().expect("scale"),
            history_years: args[3].parse().expect("years"),
            seed: args[4].parse().expect("seed"),
            engine_from: Some(2100),
            ..Default::default()
        });
        books(&w);
        afm_engine::save::write_world(&w, Path::new(&args[5]), "pay_check", "pay_check", None).expect("write it");
        println!("built in {:.0} s, stands {:?}", t0.elapsed().as_secs_f64(), w.today);
        return;
    }
    let mut w = afm_engine::save::read_world(Path::new(&args[1])).expect("read the world");
    let seasons: i32 = args[2].parse().expect("seasons");
    let stop: Option<usize> = args.get(3).and_then(|s| s.parse().ok());
    println!("stands {:?}, year {}", w.today, w.year);
    books(&w);
    for year in w.year - 2..w.year {
        playoffs(&w, year);
    }
    w.options.engine_from = Some(2100);
    let last = w.year + seasons;
    // Regular-season Sundays each man was on a club, and where he began.
    let mut on: BTreeMap<u32, u32> = BTreeMap::new();
    // Men let go off a 53 or a reserve list between the first game and the
    // last: all of them, and the ones with four seasons.
    let mut cut = (0, 0);
    while w.year < last {
        let year = w.year;
        let on_club = |w: &World| -> Vec<u32> {
            let held = |c: &pro::ProCareer| c.team.is_some() && c.status != Status::PracticeSquad && !c.on_waivers;
            w.people.iter().filter(|p| p.pro.as_ref().is_some_and(|c| held(c))).map(|p| p.player.id).collect()
        };
        let season = |w: &World| w.today > w.dates.nfl_weeks[0] && w.today < *w.dates.nfl_weeks.last().unwrap();
        let before = if season(&w) { on_club(&w) } else { Vec::new() };
        w.advance_day();
        if !before.is_empty() {
            let after: std::collections::BTreeSet<u32> = on_club(&w).into_iter().collect();
            for id in before.iter().filter(|id| !after.contains(id)) {
                let Some(c) = w.people.iter().find(|p| p.player.id == *id).and_then(|p| p.pro.as_ref()) else {
                    continue;
                };
                if c.team.is_none() || c.on_waivers {
                    cut.0 += 1;
                    cut.1 += (c.credited >= 4) as u32;
                }
            }
        }
        let d = w.today;
        let weeks = w.dates.nfl_weeks.clone();
        if let Some(k) = weeks.iter().position(|&s| d == s.add(2)) {
            for p in w.people.iter().filter(|p| p.stage == Stage::Pro) {
                if p.pro.as_ref().is_some_and(|c| c.team.is_some()) {
                    *on.entry(p.player.id).or_insert(0) += 1;
                }
            }
            if k % 4 == 1 || k + 1 == weeks.len() {
                room(&w, k + 1);
            }
            if Some(k + 1) == stop {
                let out = args.get(4).expect("a file to write");
                afm_engine::save::write_world(&w, Path::new(out), "pay_check", "pay_check", None).expect("write it");
                println!("written after week {}", k + 1);
                return;
            }
        }
        // The league year turns the day after the Super Bowl.
        if w.year != year {
            println!("\nlet go in season: {} men, {} of them with four credited seasons", cut.0, cut.1);
            cut = (0, 0);
            season_pay(&w, year, &on);
            books(&w);
            on.clear();
        }
    }
    println!("{:.0} s", t0.elapsed().as_secs_f64());
}

/// The league's playoff money in a season: who got it, by how much.
fn playoffs(w: &World, year: i32) {
    let mut n: BTreeMap<u32, u32> = BTreeMap::new();
    for c in w.people.iter().filter_map(|p| p.pro.as_ref()) {
        let Some(s) = c.seasons.iter().rev().find(|s| s.year == year && s.postseason > 0.0) else { continue };
        *n.entry(s.postseason as u32).or_default() += 1;
    }
    let men: u32 = n.values().sum();
    let all: f64 = n.iter().map(|(x, k)| *x as f64 * *k as f64).sum();
    println!("{year} playoff money from the league: {men} men, ${:.1}M", all / 1e6);
    let mut top: Vec<_> = n.into_iter().collect();
    top.sort_by_key(|x| std::cmp::Reverse(x.1));
    let line: Vec<String> = top.iter().take(12).map(|(x, k)| format!("{k} got ${:.1}K", *x as f64 / 1e3)).collect();
    println!("  {}", line.join(", "));
}

/// Careers against their seasons.
fn books(w: &World) {
    let (mut n, mut off, mut more, mut less) = (0, 0, 0.0, 0.0);
    for c in w.people.iter().filter(|p| p.stage == Stage::Pro).filter_map(|p| p.pro.as_ref()) {
        let rows = c.seasons.iter().map(|s| s.pay).sum::<f64>()
            + c.other.iter().map(|s| s.pay as f64).sum::<f64>()
            + c.early.map_or(0.0, |e| e.1);
        n += 1;
        let gap = c.earnings - rows;
        if gap.abs() > 5.0 {
            off += 1;
            if off <= 5 {
                let rows: Vec<_> = c.seasons.iter().map(|s| (s.year, s.pay, s.postseason)).collect();
                println!(
                    "  apart by ${gap:.0}: {:?}, early {:?}, other {}, rows {rows:?}",
                    c.status,
                    c.early,
                    c.other.len()
                );
            }
            if gap > 0.0 { more += gap } else { less -= gap }
        }
    }
    println!(
        "careers against their seasons: {off} of {n} apart (careers over by ${:.1}M, under by ${:.1}M)",
        more / 1e6,
        less / 1e6
    );
}

/// How the clubs stand under the cap after a week.
fn room(w: &World, week: usize) {
    let year = w.year;
    let mut r: Vec<f64> = (0..w.clubs.len())
        .filter(|&t| !w.clubs[t].roster.is_empty())
        .map(|t| pro::cap_room(w, t, year) / money::price_cap(year) * 100.0)
        .collect();
    r.sort_by(f64::same_cmp);
    let n = r.len().max(1);
    let men = |s: Status| {
        let c = w.people.iter().filter_map(|p| p.pro.as_ref()).filter(|c| c.team.is_some() && c.status == s).count();
        c as f64 / n as f64
    };
    println!(
        "{year} week {week:>2}: cap room {:.1}% least, {:.1}% middle, {:.1}% most, {} clubs over; {:.1} on the 53, {:.1} squad, {:.1} reserve",
        r[0],
        r[n / 2],
        r[n - 1],
        r.iter().filter(|x| **x < 0.0).count(),
        men(Status::Roster),
        men(Status::PracticeSquad),
        men(Status::Reserve),
    );
}

/// The season's pay by weeks on a club, once it is over.
fn season_pay(w: &World, year: i32, on: &BTreeMap<u32, u32>) {
    println!("\n== the {year} season's pay ==");
    playoffs(w, year);
    println!("weeks on a club   men   paid nothing   middle pay   what the minimum earns in the middle week count");
    let least = money::minimum(year, 0);
    for (a, b) in [(1u32, 4u32), (5, 9), (10, 14), (15, 17), (18, 18)] {
        let mut v: Vec<(f64, u32)> = Vec::new();
        for p in &w.people {
            let Some(&n) = on.get(&p.player.id).filter(|n| (a..=b).contains(*n)) else { continue };
            let s = p.pro.as_ref().and_then(|c| c.seasons.iter().rev().find(|s| s.year == year));
            v.push((s.map_or(0.0, |s| s.pay), n));
        }
        v.sort_by(|x, y| x.0.same_cmp(&y.0));
        let mid = v.get(v.len() / 2).map_or(0.0, |x| x.0);
        let mut weeks: Vec<u32> = v.iter().map(|x| x.1).collect();
        weeks.sort_unstable();
        let mw = weeks.get(weeks.len() / 2).copied().unwrap_or(0) as f64;
        println!(
            "{a:>2}-{b:<2}            {:>6}   {:>12}   {:>8.0}K   {:>8.0}K",
            v.len(),
            v.iter().filter(|x| x.0 < 1.0).count(),
            mid / 1e3,
            least * mw / 18.0 / 1e3
        );
    }
    let cash: f64 = w.clubs.iter().flat_map(|c| &c.cash).filter(|x| x.0 == year).map(|x| x.1).sum();
    let rows: f64 = w
        .people
        .iter()
        .filter_map(|p| p.pro.as_ref()?.seasons.iter().rev().find(|s| s.year == year))
        .map(|s| s.pay)
        .sum();
    let n = w.clubs.iter().filter(|c| c.cash.iter().any(|x| x.0 == year)).count().max(1) as f64;
    let cap = money::price_cap(year);
    println!(
        "clubs' cash {:.1}% of the cap a club, the men's seasons {:.1}% (fines come off the men's alone; men who left the game aren't in them)",
        100.0 * cash / n / cap,
        100.0 * rows / n / cap
    );
    let mut dead: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for d in w.clubs.iter().flat_map(|c| &c.dead).filter(|d| d.year == year) {
        let e = dead.entry(format!("{:?}", d.why)).or_default();
        *e = (e.0 + d.amount, e.1 + 1);
    }
    let words: Vec<String> =
        dead.iter().map(|(k, v)| format!("{k} {:.2}% ({} men)", 100.0 * v.0 / n / cap, v.1)).collect();
    println!("dead money a club, of the cap: {}", words.join(", "));
    if let Some(y) = w.market.years.iter().find(|y| y.year == year) {
        println!(
            "claims {}, signed up {}, poached {}, settlements {}, cap cuts {}, restructures {}",
            y.waiver_claims, y.signed_up, y.poached, y.settlements, y.cap_cuts, y.restructures
        );
    }
}
