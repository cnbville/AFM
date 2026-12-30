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
//! What went for one man, 2016-2025, in classic chart points at the picks'
//! own slots, a round later for each draft past the next (percentiles 10,
//! 25, 50, 75, 90): 2, 8, 26, 134, 543 before the draft (14.8 a year, 4.2 at
//! a third or more); 1, 2, 8, 20, 40 from the draft to the kickoff (17.6 and
//! 0.9); 1, 7, 17, 55, 270 in season (12.6 and 2.8). Men of 28.5 or more
//! paid within a quarter of their position's top five, 2011-2026: a median
//! of 106 (28 men), half of them 100 or more, one in five 20 or less.
//!
//! Trades agreed between the deadline and the new league year, official once
//! it opens (`pro::handshake`; nflverse `trades.csv`, player trades booked on
//! the league year's first days, with the day they were agreed): 8.5 a year in
//! 2016-2026 (2 to 13), 9.0 in 2022-2026. In five of those years (44 trades)
//! 20 were agreed 1 or 2 days before it, 17 from 3 to 7, 7 from 8 to 15, and
//! none between the November deadline and 30 January; one before that last
//! fortnight every two years. 7 more a year in the 31 days after it opened
//! in 2022-2026, so 16 in all. About one agreed trade in ninety fell through.
//!
//! Usage: trade_check <world file> <days> [engine]
//! `AFM_SNAP=<folder>` writes the world on eight trade windows' mornings (camp,
//! before cutdown, a Tuesday in October, deadline week, deadline day, late
//! January, a week after the Super Bowl, the eve of the league year).
//! Games are on the stand-in unless `engine` is given. With `probe` in
//! place of the days it plays nothing: for every man off his club's
//! starting places, whether some other club's points for him clear the
//! seller's ask today, by drafts since his.
//! `window [n] [deadline|season|offseason]` opens one of today's trade
//! windows, deadline week's unless another is named, n times (6 unless
//! given), the calls drawn again each time, and prints what every man went
//! for: a change of price on a written world in a minute. `winter [n]` plays
//! only the clubs' calls from today to the eve of the league year, n times:
//! how many trades they agree and when. `market` prints
//! each man of 26 or more with his club's ask, how many clubs would bid and
//! what the two best would give.

use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::pro::{money, office::Mode, trades};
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
    let mut w = afm_engine::save::open_world(Path::new(&a[1])).expect("read the world");
    eprintln!("read in {:.0} s, {:?}", t0.elapsed().as_secs_f64(), w.today);
    if a.get(3).map(String::as_str) != Some("engine") {
        w.options.engine_from = Some(2100);
    }
    if a[2] == "probe" {
        probe(&w);
        return;
    }
    if a[2] == "market" {
        market(&w);
        return;
    }
    if a[2] == "winter" {
        winter(&mut w, a.get(3).and_then(|n| n.parse().ok()).unwrap_or(6));
        return;
    }
    if a[2] == "window" {
        window(&mut w, a.get(3).and_then(|n| n.parse().ok()).unwrap_or(6), a.get(4).map_or("deadline", |k| k.as_str()));
        return;
    }
    let days: u32 = a[2].parse().expect("days");
    // Every trade agreed for a new league year: the day, the days left to it
    // and the line on the wire once it is official.
    let mut agreed: Vec<(afm_engine::calendar::Date, i32)> = Vec::new();
    let mut official: Vec<String> = Vec::new();
    let mut fell: Vec<String> = Vec::new();
    let mut seen = w.market.picks.trades.len();
    let mut years: BTreeMap<i32, Year> = BTreeMap::new();
    let mut big: Vec<String> = Vec::new();
    let mut seasons: BTreeMap<i32, Season> = BTreeMap::new();
    let mut inseason: Vec<String> = Vec::new();
    let mut paid_by: [Vec<f64>; 3] = Default::default();
    let mut forms: [Form; 3] = Default::default();
    for d in 0..days {
        if let Some(dir) = std::env::var_os("AFM_SNAP") {
            // The trade windows' mornings, to open the same window again
            // on other code.
            let y = &w.dates;
            let on = [
                y.veterans_report.add(21),
                y.cutdown.date.add(-2),
                y.nfl_kickoff.add(33),
                y.trade_deadline.date.add(-4),
                y.trade_deadline.date,
                // The weeks clubs agree trades for the new league year in
                // (the dates turn to the new season after the Super Bowl).
                y.trade_deadline.date.add(80),
                y.league_year.date.add(-16),
            ];
            if on.contains(&w.today) {
                let to = Path::new(&dir).join(format!("{:?}.afmworld", w.today));
                afm_engine::save::write_world(&w, &to, "trade_check", "", None).expect("the world file");
                eprintln!("wrote {to:?}");
            }
        }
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
        for h in w.market.handshakes.iter().filter(|h| h.date == date) {
            let left = afm_engine::world::pro::handshake::official(&w).map_or(0, |y| date.days_to(y));
            agreed.push((h.date, left));
        }
        for e in w.calendar.events.get(&date).into_iter().flatten().filter(|e| e.text.contains(" after all: ")) {
            fell.push(format!("off {date:?}: {}", e.text));
        }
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
            if let Some(day) = x.agreed {
                official.push(format!("agreed {day:?}, official {:?}: {}", x.date, x.text));
            }
            let y = years.entry(x.date.year()).or_default();
            if x.player == u32::MAX {
                y.night += 1;
                continue;
            }
            y.trades += 1;
            let part = if !kicked && x.date < w.dates.draft[0].date { 0 } else { 1 + kicked as usize };
            paid_by[part].push(net(&x, next));
            forms[part].count(&x, next);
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
    println!(
        "\nPicks paid for a man, in classic chart points (10th, 25th, 50th, 75th, 90th percentile; 100+, 300+, 590+):"
    );
    for ((name, v), form) in ["spring", "draft to kickoff", "season"].iter().zip(paid_by.iter_mut()).zip(&forms) {
        v.sort_by(f64::same_cmp);
        let at = |q: f64| v.get((v.len() as f64 * q) as usize).copied().unwrap_or(0.0).round();
        let over = |x: f64| v.iter().filter(|&&p| p >= x).count();
        println!(
            "{name}\t{} men\t{:?}\t{} / {} / {}",
            v.len(),
            [0.1, 0.25, 0.5, 0.75, 0.9].map(at),
            over(100.0),
            over(300.0),
            over(590.0)
        );
        form.print();
    }
    println!("\nAgreed before a league year opened: {} trades, {} of them official", agreed.len(), official.len());
    println!("days before it: {:?}", agreed.iter().map(|x| x.1).collect::<Vec<_>>());
    fell.iter().for_each(|x| println!("{x}"));
    for b in &official {
        println!("{b}");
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

/// The winter's calls `n` times over, drawn again each time.
fn winter(w: &mut World, n: u32) {
    let own = w.options.seed;
    let day = afm_engine::world::pro::handshake::official(w).expect("a morning when no trade can be made");
    println!("{} days to the league year", w.today.days_to(day));
    let mut when = [0u32; 5];
    for s in 0..n {
        w.options.seed = own ^ (s << 16);
        let (all, fell) = afm_engine::debug::winter_calls(w);
        let mut left: Vec<i32> = all.iter().map(|h| h.date.days_to(day)).collect();
        left.sort_unstable();
        for &l in &left {
            when[[2, 7, 15, 30].iter().position(|&x| l <= x).unwrap_or(4)] += 1;
        }
        println!("{} agreed, {fell} fell through, days before: {left:?}", all.len());
        for h in &all {
            let i = afm_engine::world::front_office::index_of(w, h.p.give.players[0]).expect("the man");
            let p = &w.people[i];
            println!(
                "  {:?}\t{:?} {}\t{:.0}\t{} to {} for {:?} and {} men",
                h.date,
                p.player.position,
                p.player.age,
                p.player.overall(),
                w.nfl[h.club].name,
                w.nfl[h.p.other].name,
                h.p.get.picks.iter().map(|x| (x.year, x.round)).collect::<Vec<_>>(),
                h.p.get.players.len()
            );
        }
    }
    w.options.seed = own;
    let per = when.map(|x| x as f64 / n as f64);
    println!("a year: {:.1}; 1-2 days before / 3-7 / 8-15 / 16-30 / earlier {per:.1?}", per.iter().sum::<f64>());
    println!("real, 2022-2026: 9.0; 4.0 / 3.4 / 1.4, and one a fortnight or more before every two years");
}

/// Men off their club's starting places today whose best buyer's points
/// clear the seller's ask (its walk-away, at least 30, and 5% more), by
/// drafts since his: what the market would sell if every club called.
fn probe(w: &World) {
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
                let ask = bargain::reservation(w, t, i).max(8.0) * 1.05;
                let Some((o, best)) = clubs
                    .iter()
                    .filter(|&&o| o != t && w.clubs[o].office.mode != Mode::Rebuild)
                    .map(|&o| (o, trades::player_price(w, o, i)))
                    .max_by(|a, b| a.1.same_cmp(&b.1).then(b.0.cmp(&a.0)))
                else {
                    continue;
                };
                if best < ask {
                    continue;
                }
                cleared[g] += 1;
                // The package at the middle of the gap, as the window builds
                // it, must be worth 95% of the ask on the seller's chart.
                let lim = bargain::Limits { back: true, cond: true, change: true, ..Default::default() };
                let read = |c: usize, price: f64| trades::on_chart(w.clubs[c].office.gm.classic_chart, price);
                let price = ask + (best - ask) * 0.5;
                let Some(pk) = bargain::build(w, o, t, i, read(o, price), lim) else { continue };
                if pk.worth >= read(t, ask) * 0.95 {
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
        v.sort_by(f64::same_cmp);
        let med = v.get(v.len() / 2).copied().unwrap_or(0.0);
        println!("  group {g}: {} clear it, median gap {med:.0} points", v.len());
    }
}

/// What the league would give today for each club's best and dearest men:
/// his club's points, then every other club that would play him, most first.
fn market(w: &World) {
    use afm_engine::world::pro::bargain;
    let clubs = afm_engine::world::franchise::active_teams_in(w, w.year);
    for &t in &clubs {
        for &i in &w.clubs[t].roster {
            let p = &w.people[i];
            let (Some(c), pos) = (p.pro.as_ref(), p.player.position) else { continue };
            let Some(k) = c.contract.as_ref() else { continue };
            if pos.is_specialist() || p.player.age < 26 || !bargain::movable(w, t, i) {
                continue;
            }
            let bids = trades::shopped(w, w.today, usize::MAX, t, i);
            let cap = money::price_cap(w.year);
            println!(
                "{pos:?}\t{}\t{}\t{:.0}\t{:.4}\t{}\t{:?}\t{}\t{:.0}\t{:.0}\t{}\t{:.0}\t{:.0}\t{:.0}\t{}",
                p.name,
                p.player.age,
                p.player.overall(),
                k.apy() / cap,
                k.last_year() - w.year,
                w.clubs[t].office.mode,
                w.clubs[t].office.gm.classic_chart,
                trades::player_price(w, t, i),
                bargain::reservation(w, t, i),
                bids.len(),
                bids.first().map_or(0.0, |b| b.top),
                bids.first().map_or(0.0, |b| b.best.worth),
                bids.get(1).map_or(0.0, |b| b.best.worth),
                w.clubs[t].depth[pos.index()].iter().position(|&j| j == i).unwrap_or(99),
            );
        }
    }
}

/// What went for a man in picks, less the pick that went with him, on the
/// classic chart at mid-round, a round later for each draft past the next, as
/// the real trades in the file's head are priced.
fn net(x: &trades::Trade, next: i32) -> f64 {
    let points = |q: &(i32, u32, usize)| trades::chart(true, (q.1 as f64 - 0.5 + (q.0 - next).max(0) as f64) * 32.0);
    x.picks.iter().map(points).sum::<f64>() - x.change.as_ref().map_or(0.0, points)
}

/// How many picks a man costs: (for him, with him) and the drafts they are
/// in, next, the one after, later. Real, July to the deadline, 2016-2025
/// (277 trades): 1-0 57%, 1-1 28%, 2-0 7%, 2-1 4%; 1.17 a man; 63% / 33% /
/// 4%. A trade for a man alone is left out, as there.
#[derive(Default)]
struct Form {
    kinds: BTreeMap<(usize, usize), u32>,
    ahead: [u32; 3],
}

impl Form {
    fn count(&mut self, x: &trades::Trade, next: i32) {
        if x.picks.is_empty() {
            return;
        }
        *self.kinds.entry((x.picks.len(), x.change.is_some() as usize)).or_default() += 1;
        for q in &x.picks {
            self.ahead[((q.0 - next).max(0) as usize).min(2)] += 1;
        }
    }

    fn print(&self) {
        let n = self.kinds.values().sum::<u32>().max(1) as f64;
        let of = |f: &dyn Fn(&(usize, usize)) -> usize| {
            self.kinds.iter().map(|(k, c)| f(k) as f64 * *c as f64).sum::<f64>() / n
        };
        let kinds: Vec<String> = self.kinds.iter().map(|((a, b), c)| format!("{a}-{b} {c}")).collect();
        println!(
            "\tpicks for him - with him: {}; {:.2} a man, {:.2} back; next/+1/+2 {:?}",
            kinds.join(", "),
            of(&|k| k.0),
            of(&|k| k.1),
            self.ahead
        );
    }
}

/// One of today's windows opened `n` times over, the calls drawn again each
/// time, and what the men went for.
fn window(w: &mut World, n: u32, kind: &str) {
    let own = w.options.seed;
    let next = last_draft(w) + 1;
    let from = w.market.picks.trades.len();
    for s in 0..n {
        w.options.seed = own ^ (s << 16);
        afm_engine::debug::trade_window(w, kind);
    }
    w.options.seed = own;
    let all = w.market.picks.trades[from..].to_vec();
    let mut paid: Vec<f64> = Vec::new();
    let mut form = Form::default();
    let mut back = 0;
    for x in &all {
        let v = net(x, next);
        let men = x.text.split(" for ").skip(1).collect::<String>().contains("(");
        if men && !x.text.contains("a round higher") {
            back += 1;
        } else {
            paid.push(v);
            form.count(x, next);
        }
        let (rs, rb) = (w.nfl_record(x.seller), w.nfl_record(x.buyer));
        let i = w.people.iter().position(|p| p.player.id == x.player).unwrap();
        println!("  {v:.0}\t{rs:?} {rb:?}\t{} {:.0}\t{}", w.people[i].player.age, w.people[i].player.overall(), x.text);
    }
    paid.sort_by(f64::same_cmp);
    let at = |q: f64| paid.get((paid.len() as f64 * q) as usize).copied().unwrap_or(0.0).round();
    println!(
        "{} trades, {back} with a man back; picks alone {:?}, 100+/300+/590+ {:?}",
        all.len(),
        [0.1, 0.25, 0.5, 0.75, 0.9].map(at),
        [100.0, 300.0, 590.0].map(|x| paid.iter().filter(|&&p| p >= x).count())
    );
    form.print();
}
