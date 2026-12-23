//! NFL trades measured on a world played on (gap read 12-22, gap 3: trades
//! priced young backups like stars): every player trade with the man's
//! years since he was drafted, his place on the seller's chart that
//! morning, what went for him and how far ahead each pick was, and draft
//! night's trades apart, against the real counts in nflverse's trades and
//! draft picks 2016-2025 (in the file's head below).
//!
//! Real, 2016-2025 (nflverse `trades.csv` and `draft_picks.csv`, men who
//! were traded, draft-night picks left out): about 75 men a year; 1.0 a
//! year in the league year he was drafted, 5.3 in his second, the rest
//! later or undrafted; a first went for 46 men in ten years, one of them
//! (Minkah Fitzpatrick, 2019) in his first two years. Picks paid in player
//! trades: 54% in the next draft, 38% the one after, 7% the one after that.
//!
//! Usage: trade_check <world file> <days> [engine]
//! Games are on the stand-in unless `engine` is given. With `probe` in
//! place of the days it plays nothing: for every man off his club's
//! starting places, whether some other club's points for him clear the
//! seller's ask today, by drafts since his.

use afm_engine::world::World;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::time::Instant;

/// The last draft held by day `w.today`.
fn last_draft(w: &World) -> i32 {
    if w.today < w.dates.draft[0].date { w.year - 1 } else { w.year }
}

#[derive(Default)]
struct Year {
    trades: u32,
    night: u32,
    /// Men by drafts since his: 0, 1, 2, 3 or more, undrafted.
    men: [u32; 5],
    /// Men a first went for, the same way.
    firsts: [u32; 5],
    /// Picks by drafts past the next one: 0, 1, 2.
    ahead: [u32; 3],
    /// Men off the seller's starting places.
    backups: u32,
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = Instant::now();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read the world");
    eprintln!("read in {:.0} s, {:?}", t0.elapsed().as_secs_f64(), w.today);
    if a.get(3).map(String::as_str) != Some("engine") {
        w.options.engine_from = Some(2100);
    }
    if a[2] == "probe" {
        probe(&w);
        return;
    }
    let days: u32 = a[2].parse().expect("days");
    let mut seen = w.market.picks.trades.len();
    let mut years: BTreeMap<i32, Year> = BTreeMap::new();
    let mut big: Vec<String> = Vec::new();
    for d in 0..days {
        // The morning's charts: each man's club and place.
        let mut place: HashMap<u32, (usize, usize, usize)> = HashMap::new();
        for (t, c) in w.clubs.iter().enumerate() {
            for (k, list) in c.depth.iter().enumerate() {
                for (r, &i) in list.iter().enumerate() {
                    let starters = afm_engine::league::depth_slots(afm_engine::positions::Position::ALL[k]).starters;
                    place.insert(w.people[i].player.id, (t, r, starters));
                }
            }
        }
        let last = last_draft(&w);
        let next = last + 1;
        let date = w.today;
        w.advance_day();
        while seen < w.market.picks.trades.len() {
            let x = w.market.picks.trades[seen].clone();
            seen += 1;
            let y = years.entry(x.date.year()).or_default();
            if x.player == u32::MAX {
                y.night += 1;
                continue;
            }
            y.trades += 1;
            let Some(i) = w.people.iter().position(|p| p.player.id == x.player) else { continue };
            let p = &w.people[i];
            let c = p.pro.as_ref().unwrap();
            let k = match c.draft {
                Some(dr) => ((last - dr.0).max(0) as usize).min(3),
                None => 4,
            };
            y.men[k] += 1;
            let first = x.picks.iter().any(|q| q.1 == 1);
            if first {
                y.firsts[k] += 1;
            }
            for q in &x.picks {
                y.ahead[((q.0 - next).max(0) as usize).min(2)] += 1;
            }
            let (rank, starters) = place.get(&x.player).map_or((99, 1), |&(_, r, s)| (r, s));
            if rank >= starters {
                y.backups += 1;
            }
            if first || k <= 1 {
                let dr = c.draft.map_or("undrafted".to_string(), |dr| format!("drafted {} pick {}", dr.0, dr.2));
                big.push(format!(
                    "{:?} {} {} age {} ovr {:.0}, {dr}, place {} of {starters} starters: {}",
                    date,
                    p.player.position,
                    p.name,
                    p.player.age,
                    p.player.overall(),
                    rank + 1,
                    x.text
                ));
            }
        }
        if d % 60 == 59 {
            eprintln!("day {} {:?} {:.0} s", d + 1, w.today, t0.elapsed().as_secs_f64());
        }
    }
    println!(
        "year\tplayer trades\tdraft night\tmen by drafts since his 0/1/2/3+/undrafted\tfirsts for them\tpicks next/+1/+2\toff the starters"
    );
    for (yr, y) in &years {
        println!("{yr}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{}", y.trades, y.night, y.men, y.firsts, y.ahead, y.backups);
    }
    println!("\nTrades with a first, or for a man in his first two years:");
    for b in &big {
        println!("{b}");
    }
    eprintln!("done {:.0} s", t0.elapsed().as_secs_f64());
}

/// Men off their club's starting places today whose best buyer's points
/// clear the seller's ask (its walk-away, at least 30, and 5% more), by
/// drafts since his: what the market would sell if every club called.
fn probe(w: &World) {
    use afm_engine::world::front_office::deals;
    use afm_engine::world::pro::{Status, bargain, office::Mode};
    let year = w.year;
    let last = last_draft(w);
    let clubs: Vec<usize> =
        (0..w.clubs.len()).filter(|&t| afm_engine::world::franchise::active_in(w, t, year)).collect();
    let mut men = [0u32; 5];
    let mut sold = [0u32; 5];
    let mut cleared = [0u32; 5];
    let mut first = [0u32; 5];
    let mut ahead = [0u32; 3];
    let mut over = [Vec::<f64>::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for &t in &clubs {
        for (k, list) in w.clubs[t].depth.iter().enumerate() {
            let pos = afm_engine::positions::Position::ALL[k];
            if pos.is_specialist() {
                continue;
            }
            let starters = afm_engine::league::depth_slots(pos).starters;
            for &i in list.iter().skip(starters) {
                let Some(c) = w.people[i].pro.as_ref() else { continue };
                if c.status != Status::Roster || !c.contract.as_ref().is_some_and(|k| k.team == t && !k.no_trade) {
                    continue;
                }
                let g = match c.draft {
                    Some(dr) => ((last - dr.0).max(0) as usize).min(3),
                    None => 4,
                };
                men[g] += 1;
                let ask = bargain::reservation(w, t, i).max(30.0) * 1.05;
                let Some((o, best)) = clubs
                    .iter()
                    .filter(|&&o| o != t && w.clubs[o].office.mode != Mode::Rebuild)
                    .map(|&o| (o, deals::player_points(w, o, i)))
                    .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
                else {
                    continue;
                };
                if best < ask {
                    continue;
                }
                cleared[g] += 1;
                // The package at the middle of the gap, as the window builds
                // it, must be worth 95% of the ask on the seller's chart.
                let lim = bargain::Limits { back: true, draft_only: None, cond: true, swap: true };
                let price = ask + (best - ask) * 0.5;
                let Some(pk) = bargain::build(w, o, t, i, price, lim) else { continue };
                if pk.worth >= ask * 0.95 {
                    sold[g] += 1;
                    over[g].push(best - ask);
                    let firsts = pk.picks.iter().filter(|p| p.round == 1).count();
                    if firsts > 0 {
                        first[g] += 1;
                    }
                    for p in &pk.picks {
                        ahead[((p.year - last - 1).max(0) as usize).min(2)] += 1;
                    }
                }
            }
        }
    }
    println!("men off the starting places by drafts since his 0/1/2/3+/undrafted: {men:?}");
    println!("a buyer's points clear the ask: {cleared:?}");
    println!("and his package is worth 95% of it to the seller: {sold:?}, a first in it: {first:?}");
    println!("the packages' picks by drafts past the next: {ahead:?}");
    for (g, v) in over.iter_mut().enumerate() {
        v.sort_by(f64::total_cmp);
        let med = v.get(v.len() / 2).copied().unwrap_or(0.0);
        println!("  group {g}: {} clear it, median gap {med:.0} points", v.len());
    }
}
