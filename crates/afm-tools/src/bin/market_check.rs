//! NFL free agency measured on a world played on (`world::pro::market`):
//! on the days that matter from the tag window to opening day, how the
//! clubs stand under the cap and on places, and which good men have no
//! club and why; then what each stretch between them signed, who starts
//! week 1 on a minimum deal, and what each club spent of the cap.
//! Real, for reading it: the most room after the 2026 draft was 21% of the
//! cap (Tennessee), the least nothing (Chicago); a club must spend 89 to
//! 90% of its caps in cash over each bucket of years.
//! Usage: market_check <world file> <days> [rows.tsv] [world file to write on the tag window's morning]
//!        market_check new <scale> <history years> <seed> <out world file>
//! Games are on the stand-in.

use afm_engine::positions::Position;
use afm_engine::world::pro::{self, Status, money};
use afm_engine::world::{Stage, World, WorldOptions};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

/// Good enough to start: the top third of the league's starters at his spot
/// is 80 and up on the market's grade scale.
const GOOD: f64 = 80.0;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t0 = std::time::Instant::now();
    if args[1] == "new" {
        let w = World::new(WorldOptions {
            scale: args[2].parse().expect("scale"),
            history_years: args[3].parse().expect("years"),
            seed: args[4].parse().expect("seed"),
            engine_from: Some(2100),
            stop_jan1: true,
            ..Default::default()
        });
        afm_engine::save::write_world(&w, Path::new(&args[5]), "market_check", "market_check", None).expect("write it");
        println!("built in {:.0} s, stands {:?}", t0.elapsed().as_secs_f64(), w.today);
        return;
    }
    let mut w = afm_engine::save::read_world(Path::new(&args[1])).expect("read the world");
    w.options.engine_from = Some(2100);
    // No high school game matters here, and they are most of a season's time.
    w.options.hs_engine_years = Some(-50_i32 as u32);
    afm_engine::debug::hs_stand_in(&mut w);
    let days: u32 = args[2].parse().expect("days");
    let mut rows = args.get(3).filter(|x| *x != "-").map(|f| std::fs::File::create(f).expect("rows file"));
    println!("stands {:?}, year {}", w.today, w.year);
    clubs(&w);
    // Each man's club and deal when last looked at.
    let mut was = deals(&w);
    let mut kept = args.get(4);
    for _ in 0..days {
        let (y, t) = (w.dates.clone(), w.today);
        let tag = match () {
            _ if t == y.tag_window_open => "tag window",
            _ if t == y.league_year.date => "league year",
            _ if t == y.league_year.date.add(15) => "two weeks in",
            _ if t == y.draft[0].date => "draft day",
            _ if t == y.june_1 => "June 1",
            _ if t == y.veterans_report => "camp opens",
            _ if t == y.veterans_report.add(14) => "two weeks of camp",
            _ if t == y.cutdown.date => "cutdown day",
            _ if t == y.nfl_kickoff => "opening day",
            // Every contract counts from the first game, and every club is
            // under the cap by that night.
            _ if t == y.nfl_kickoff.add(1) => "the day after",
            _ if y.nfl_weeks.get(8).is_some_and(|&g| t == g) => "week 9",
            _ => "",
        };
        if tag == "tag window"
            && let Some(out) = kept.take()
        {
            afm_engine::save::write_world(&w, Path::new(out), "market_check", "market_check", None).expect("write it");
            println!("written on {t:?}");
        }
        if !tag.is_empty() {
            println!("\n== {tag} {:?} ({:.0} s) ==", t, t0.elapsed().as_secs_f64());
            let now = deals(&w);
            signed(&w, &was, &now);
            was = now;
            clubs(&w);
            unsigned(&w, tag, rows.as_mut());
            if tag == "opening day" {
                cheap_starters(&w);
            }
        }
        let year = w.year;
        if t == y.super_bowl {
            spent(&w, year);
        }
        w.advance_day();
    }
    println!("{:.0} s", t0.elapsed().as_secs_f64());
}

type Deal = (Option<usize>, i32, f64, u32, String);

fn deals(w: &World) -> BTreeMap<u32, Deal> {
    w.people
        .iter()
        .filter(|p| p.stage == Stage::Pro)
        .filter_map(|p| {
            let c = p.pro.as_ref()?;
            let k = c.contract.as_ref();
            Some((
                p.player.id,
                (
                    c.team,
                    k.map_or(0, |k| k.signed),
                    k.map_or(0.0, |k| k.apy()),
                    k.map_or(0, |k| k.real_years()),
                    k.map_or(String::new(), |k| format!("{:?}", k.kind)),
                ),
            ))
        })
        .collect()
}

/// The veterans who joined a club since the last look.
fn signed(w: &World, was: &BTreeMap<u32, Deal>, now: &BTreeMap<u32, Deal>) {
    let cap = money::price_cap(w.year);
    let mut good = Vec::new();
    let (mut n, mut one, mut least) = (0, 0, 0);
    for p in w.people.iter().filter(|p| p.stage == Stage::Pro) {
        let (Some(b), Some(a)) = (was.get(&p.player.id), now.get(&p.player.id)) else { continue };
        if b.0 == a.0 || a.0.is_none() || !matches!(a.4.as_str(), "Veteran" | "Minimum") || a.1 != w.year {
            continue;
        }
        n += 1;
        one += (a.3 == 1) as u32;
        least += (a.4 == "Minimum" || a.2 < money::minimum(w.year, 7) * 1.05) as u32;
        let i = w.people.iter().position(|q| q.player.id == p.player.id).unwrap();
        let (g, price, _) = afm_engine::debug::market_read(w, i);
        if g >= GOOD {
            good.push((
                g,
                format!(
                    "{} {} {g:.0} {:.1}%/{:.1}% {}y",
                    p.player.position,
                    p.player.age,
                    a.2 / cap * 100.0,
                    price * 100.0,
                    a.3
                ),
            ));
        }
    }
    good.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!(
        "signed since: {n} veterans ({one} for one year, {least} about the minimum), {} good enough to start",
        good.len()
    );
    if good.len() <= 60 {
        println!(
            "  (position, age, grade, his deal/his price a year, years) {}",
            good.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join("; ")
        );
    }
}

fn spread(mut v: Vec<f64>) -> String {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let q = |x: f64| v[((n - 1) as f64 * x).round() as usize];
    format!(
        "{:.1} least, {:.1} quarter, {:.1} middle, {:.1} three quarters, {:.1}, {:.1}, {:.1} most",
        v[0],
        q(0.25),
        q(0.5),
        q(0.75),
        v[n - 3],
        v[n - 2],
        v[n - 1]
    )
}

fn clubs(w: &World) {
    let year = w.year;
    let cap = money::price_cap(year);
    let on = active(w);
    println!(
        "cap room, % of the cap: {}",
        spread(on.iter().map(|&t| pro::cap_room(w, t, year) / cap * 100.0).collect())
    );
    let next = money::price_cap(year + 1);
    println!(
        "next year's room, %: {}",
        spread(on.iter().map(|&t| pro::cap_room(w, t, year + 1) / next * 100.0).collect())
    );
    println!("dead money, %: {}", spread(on.iter().map(|&t| w.clubs[t].dead_in(year) / cap * 100.0).collect()));
    println!("carried over, %: {}", spread(on.iter().map(|&t| w.clubs[t].carryover / cap * 100.0).collect()));
    println!("men on the books: {}", spread(on.iter().map(|&t| w.clubs[t].roster.len() as f64).collect()));
    let short = on.iter().filter(|&&t| pro::space(w, t, year) < 0.0).count();
    println!("{short} clubs short of the room they keep for the season");
    // The three with the most room: who they are and why they aren't in on
    // the men graded 72 and up who have no club.
    let mut most = on.clone();
    most.sort_by(|&a, &b| pro::cap_room(w, b, year).total_cmp(&pro::cap_room(w, a, year)));
    let free: Vec<Vec<(usize, usize)>> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Pro && p.pro.as_ref().is_some_and(|c| c.status == Status::FreeAgent)
        })
        .map(|i| afm_engine::debug::market_clubs(w, i))
        .filter(|x| x.0 >= 72.0)
        .map(|x| x.2)
        .collect();
    let least = most.iter().rev().take(2).filter(|&&t| pro::cap_room(w, t, year) < 0.0).map(|&t| (t, "over the cap"));
    let shown: Vec<(usize, &str)> = most.iter().take(3).map(|&t| (t, "most room")).chain(least).collect();
    for (t, which) in shown {
        let mut why = [0; 5];
        for x in free.iter().flatten().filter(|x| x.0 == t) {
            why[x.1] += 1;
        }
        let paid = |y: i32| w.clubs[t].cash.iter().filter(|x| x.0 == y).map(|x| x.1).sum::<f64>() / money::price_cap(y);
        println!(
            "  {which}: {} {:.0}% ({:?}, {} men, paid {:.0}%, {:.0}%, {:.0}% of the last three caps): {} no place, {} price, {} no use, {} no room, {} would offer",
            w.nfl[t].name,
            pro::cap_room(w, t, year) / cap * 100.0,
            w.clubs[t].office.mode,
            w.clubs[t].roster.len(),
            paid(year - 3) * 100.0,
            paid(year - 2) * 100.0,
            paid(year - 1) * 100.0,
            why[0],
            why[1],
            why[2],
            why[3],
            why[4]
        );
        let mut hits: Vec<f64> = w.clubs[t]
            .roster
            .iter()
            .filter_map(|&i| w.people[i].pro.as_ref()?.contract.as_ref())
            .map(|k| k.cap_hit(year) / cap * 100.0)
            .collect();
        hits.sort_by(|a, b| b.total_cmp(a));
        let top: Vec<String> = hits.iter().take(8).map(|x| format!("{x:.1}")).collect();
        println!("    its largest cap hits, %: {}; all {:.0}%", top.join(" "), hits.iter().sum::<f64>());
    }
}

fn active(w: &World) -> Vec<usize> {
    (0..w.clubs.len()).filter(|&t| !w.clubs[t].roster.is_empty()).collect()
}

/// The good men with no club, and why no club is in on them.
fn unsigned(w: &World, tag: &str, rows: Option<&mut std::fs::File>) {
    let cap = money::price_cap(w.year);
    let mut men = Vec::new();
    let mut why = [0u32; 5];
    let mut rows = rows;
    for (i, p) in w.people.iter().enumerate() {
        let Some(c) = p.pro.as_ref().filter(|c| p.stage == Stage::Pro && c.status == Status::FreeAgent) else {
            continue;
        };
        let (g, price, x) = afm_engine::debug::market_read(w, i);
        if g < 72.0 {
            continue;
        }
        let ideal = c.ideal.map_or(0.0, |k| k.apy / cap);
        if let Some(f) = rows.as_mut() {
            writeln!(
                f,
                "{tag}\t{}\t{}\t{}\t{}\t{:.1}\t{g:.1}\t{:.4}\t{ideal:.4}\t{x:?}",
                w.year,
                p.player.id,
                p.player.position,
                p.player.age,
                p.player.overall(),
                price
            )
            .unwrap();
        }
        men.push((g, p.player.position, p.player.age, price, ideal));
        if g >= GOOD {
            for k in 0..5 {
                why[k] += x[k];
            }
        }
    }
    men.sort_by(|a, b| b.0.total_cmp(&a.0));
    let good: Vec<_> = men.iter().filter(|m| m.0 >= GOOD).collect();
    let old = good.iter().filter(|m| m.2 >= 30).count();
    println!("no club: {} graded 72+, {} graded 80+ ({old} of them 30 or older)", men.len(), good.len());
    let n = good.len().max(1) as f64;
    let y = why.map(|x| x as f64 / n);
    println!(
        "  clubs a good man: {:.1} no place, {:.1} price under his ask, {:.1} no use for him, {:.1} no room, {:.1} would offer",
        y[0], y[1], y[2], y[3], y[4]
    );
    let show = |q: bool| {
        good.iter()
            .filter(|m| (m.1 == Position::QB) == q)
            .take(25)
            .map(|m| format!("{} {} {:.0} {:.1}% asks {:.1}%", m.1, m.2, m.0, m.3 * 100.0, m.4 * 100.0))
            .collect::<Vec<_>>()
            .join("; ")
    };
    println!("  quarterbacks: {}", show(true));
    println!("  others: {}", show(false));
}

/// Opening day's listed starters on a one-year minimum whose price is five
/// times it or more.
fn cheap_starters(w: &World) {
    let cap = money::price_cap(w.year);
    let mut out = Vec::new();
    for t in active(w) {
        for pos in Position::ALL {
            let n = afm_engine::league::depth_slots(pos).starters;
            for &i in w.clubs[t].depth[pos.index()].iter().take(n) {
                let c = w.people[i].pro.as_ref().unwrap();
                let Some(k) = c.contract.as_ref().filter(|k| k.signed == w.year && k.real_years() == 1) else {
                    continue;
                };
                if k.apy() > money::minimum(w.year, c.credited) * 1.05 {
                    continue;
                }
                let (g, price, _) = afm_engine::debug::market_read(w, i);
                if price * cap >= 5.0 * money::minimum(w.year, c.credited) {
                    out.push(format!("{pos} {} {g:.0} {:.1}%", w.people[i].player.age, price * 100.0));
                }
            }
        }
    }
    println!("starters on a one-year minimum priced five times it or more: {} ({})", out.len(), out.join("; "));
}

/// What each club paid out of the season's cap.
fn spent(w: &World, year: i32) {
    let cap = money::price_cap(year);
    let v = active(w)
        .into_iter()
        .map(|t| w.clubs[t].cash.iter().filter(|x| x.0 == year).map(|x| x.1).sum::<f64>() / cap * 100.0)
        .collect();
    println!("\ncash paid in {year}, % of the cap: {}", spread(v));
}
