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
//! In season (the clubs' course, 2026-12-24) it also prints the trades from
//! the kickoff to the deadline by the seller's and the buyer's record that
//! morning, the clubs' courses by record on deadline day and how many turned
//! during the season, and the men traded on a veteran deal signed that year.
//! Real, 2021-2025 (nflverse trades and games): 16 to 26 men a year from
//! the kickoff to the deadline; sellers with four games played had won 25%
//! or less in 39% of the trades, 40% or less in 20%, under half in 2%, 50
//! to 60% in 20%, more in 20% (buyers 13, 17, 5, 15 and 49%; clubs in late
//! October 17, 16, 15, 17 and 35%); the seller's record was below the
//! buyer's in 64%. Traded on a veteran deal signed with the seller that
//! year, 2016-2025: 11.5 a year, 4.4 of them in August and 6.4 from
//! September to November.
//!
//! Usage: trade_check <world file> <days> [engine]
//! Games are on the stand-in unless `engine` is given. With `probe` in
//! place of the days it plays nothing: for every man off his club's
//! starting places, whether some other club's points for him clear the
//! seller's ask today, by drafts since his.

use afm_engine::world::World;
use afm_engine::world::pro::{money, office::Mode};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::time::Instant;

/// The last draft held by day `w.today`.
fn last_draft(w: &World) -> i32 {
    if w.today < w.dates.draft[0].date { w.year - 1 } else { w.year }
}

/// A record's band, as the real trades are split: `None` before four games.
fn band(r: (u32, u32, u32)) -> Option<usize> {
    let g = r.0 + r.1 + r.2;
    let p = (r.0 as f64 + 0.5 * r.2 as f64) / g.max(1) as f64;
    (g >= 4).then_some(match p {
        p if p <= 0.25 => 0,
        p if p <= 0.4 => 1,
        p if p < 0.5 => 2,
        p if p <= 0.6 => 3,
        _ => 4,
    })
}

/// One season from the kickoff to the deadline.
#[derive(Default)]
struct Season {
    trades: u32,
    /// Trades by the seller's and the buyer's record (`band`).
    sellers: [u32; 5],
    buyers: [u32; 5],
    /// Trades where the seller's record was the worse, of those counted.
    worse: (u32, u32),
    /// Clubs on deadline day by record, each as contenders, in between and
    /// rebuilding.
    clubs: [[u32; 3]; 5],
    /// Changes of course from the kickoff to the Super Bowl.
    turns: u32,
    /// Men traded on a veteran deal signed that league year, by month.
    signed: BTreeMap<u32, u32>,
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
    let mut seasons: BTreeMap<i32, Season> = BTreeMap::new();
    let mut inseason: Vec<String> = Vec::new();
    for d in 0..days {
        let year = w.year;
        let records: Vec<(u32, u32, u32)> = (0..w.clubs.len()).map(|t| w.nfl_record(t)).collect();
        let modes: Vec<Mode> = w.clubs.iter().map(|c| c.office.mode).collect();
        let kicked = w.today >= w.dates.nfl_kickoff;
        let playing = kicked && w.today <= w.dates.super_bowl;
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
        let deadline = w.dates.trade_deadline.date;
        w.advance_day();
        if playing && w.year == year {
            let s = seasons.entry(year).or_default();
            s.turns += (0..modes.len()).filter(|&t| w.clubs[t].office.mode != modes[t]).count() as u32;
            if date == deadline {
                for t in afm_engine::world::franchise::active_teams_in(&w, year) {
                    if let Some(b) = band(records[t]) {
                        s.clubs[b][w.clubs[t].office.mode as usize] += 1;
                        eprintln!("deadline {} {:?} {:?}", w.nfl[t].name, records[t], w.clubs[t].office.mode);
                    }
                }
            }
        }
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
            let new = c.contract.as_ref().is_some_and(|k| k.signed == year && k.kind != money::Kind::Rookie);
            if new {
                *seasons.entry(year).or_default().signed.entry(x.date.month()).or_default() += 1;
            }
            if kicked && x.date <= deadline {
                let s = seasons.entry(year).or_default();
                s.trades += 1;
                let (a, b) = (records[x.seller], records[x.buyer]);
                if let (Some(ba), Some(bb)) = (band(a), band(b)) {
                    s.sellers[ba] += 1;
                    s.buyers[bb] += 1;
                    let share = |r: (u32, u32, u32)| (r.0 as f64 + 0.5 * r.2 as f64) / (r.0 + r.1 + r.2) as f64;
                    s.worse.0 += (share(a) < share(b)) as u32;
                    s.worse.1 += 1;
                }
                inseason.push(format!(
                    "{date:?} {a:?} {:?} sell to {b:?} {:?}: {} {} age {} ovr {:.0}{}: {}",
                    modes[x.seller],
                    modes[x.buyer],
                    p.player.position,
                    p.name,
                    p.player.age,
                    p.player.overall(),
                    if new { ", signed this year" } else { "" },
                    x.text
                ));
            }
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
    println!(
        "\nKickoff to the deadline, by record (.250 or less / .400 or less / under .500 / .500-.600 / over .600):"
    );
    for (yr, s) in &seasons {
        println!(
            "{yr}\t{} men traded\tsellers {:?}\tbuyers {:?}\tthe seller's record the worse in {} of {}",
            s.trades, s.sellers, s.buyers, s.worse.0, s.worse.1
        );
        println!("\tclubs on deadline day (contend, middle, rebuild) {:?}\tturns in season {}", s.clubs, s.turns);
        println!("\ttraded on a veteran deal signed that year, by month {:?}", s.signed);
    }
    for b in &inseason {
        println!("{b}");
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
