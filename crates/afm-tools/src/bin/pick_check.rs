//! Which NFL clubs hold which draft picks (2027-01-02: a club with no shot
//! at a title had traded away all but five of its picks over three drafts):
//! every club's picks in the next three drafts on the world's day beside how
//! good it is, the same on every past 1 January (the trades on the books
//! played again), the trades of the clubs with the fewest, and, with a
//! number of days, the same once the world has been played on.
//!
//! Real, every 1 January 2011-2026 (nflverse `trades.csv` and `games.csv`,
//! compensatory picks left out, 512 clubs): a club holds 7.0 picks in the
//! next draft, 2 at the fewest (Seattle 2021) and 12 at the most, one in ten
//! 5 or fewer and one in ten 9 or more; over three drafts 15 at the fewest
//! and 29 at the most, one in ten 19 or fewer and one in ten 23 or more.
//! By the season just played: under .300 7.5 in the next draft and 21.8 over
//! three, .300 to .450 7.3 and 21.3, .450 to .600 6.8 and 20.7, .600 and up
//! 6.6 and 20.5.
//!
//! Usage: pick_check <world file> [days] [clubs to list]
//! Games are on the stand-in.

use afm_engine::calendar::Date;
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::franchise;
use afm_engine::world::pro::trades::{self, Trade};
use std::collections::HashMap;
use std::path::Path;

type Owner = HashMap<(i32, u32, usize), usize>;

fn quant(v: &mut [usize], p: f64) -> usize {
    v.sort_unstable();
    v.get(((p * v.len() as f64) as usize).min(v.len().saturating_sub(1))).copied().unwrap_or(0)
}

/// Picks club `t` holds in draft `y` by round.
fn held(w: &World, o: &Owner, y: i32, t: usize) -> Vec<u32> {
    let mut v = Vec::new();
    for r in 1..=franchise::draft_rounds(y) {
        for orig in franchise::active_teams_in(w, y.min(w.year + 1)) {
            if o.get(&(y, r, orig)).copied().unwrap_or(orig) == t {
                v.push(r);
            }
        }
    }
    v
}

fn apply(o: &mut Owner, t: &Trade) {
    for &p in &t.picks {
        // Draft night's book names the buyer's own pick; he may have given
        // another club's.
        let from = o.get(&p).copied().unwrap_or(p.2);
        let p = if from == t.buyer {
            p
        } else {
            (0..40).map(|k| (p.0, p.1, k)).find(|q| o.get(q).copied().unwrap_or(q.2) == t.buyer).unwrap_or(p)
        };
        o.insert(p, t.seller);
    }
    if let Some(p) = t.change {
        o.insert(p, t.buyer);
    }
}

fn share(w: &World, year: i32, t: usize) -> Option<f64> {
    w.nfl_seasons
        .iter()
        .find(|s| s.year == year && s.team == t)
        .map(|s| (s.wins as f64 + 0.5 * s.ties as f64) / (s.wins + s.losses + s.ties).max(1) as f64)
}

/// The clubs' picks on 1 January of `y`, from `o`: the row printed a year,
/// and each club's (win share, next draft, three drafts, firsts) kept.
fn year_row(w: &World, o: &Owner, y: i32, all: &mut Vec<(f64, [usize; 3], usize)>) {
    let (mut next, mut three) = (Vec::new(), Vec::new());
    for t in franchise::active_teams_in(w, y - 1) {
        let h: Vec<Vec<u32>> = (0..3).map(|k| held(w, o, y + k, t)).collect();
        let n = [h[0].len(), h[1].len(), h[2].len()];
        next.push(n[0]);
        three.push(n.iter().sum::<usize>());
        let firsts = h.iter().flatten().filter(|r| **r == 1).count();
        all.push((share(w, y - 1, t).unwrap_or(-1.0), n, firsts));
    }
    println!(
        "  {y}: next draft fewest {} p10 {} p90 {} most {}; three drafts {} {} {} {}",
        quant(&mut next, 0.0),
        quant(&mut next, 0.1),
        quant(&mut next, 0.9),
        quant(&mut next, 1.0),
        quant(&mut three, 0.0),
        quant(&mut three, 0.1),
        quant(&mut three, 0.9),
        quant(&mut three, 1.0),
    );
}

fn bands(all: &[(f64, [usize; 3], usize)]) {
    for (lo, hi) in [(0.0, 0.3), (0.3, 0.45), (0.45, 0.6), (0.6, 1.1), (-2.0, 1.1)] {
        let v: Vec<_> = all.iter().filter(|x| x.0 >= lo && x.0 < hi).collect();
        let n = v.len().max(1) as f64;
        let m = |k: usize| v.iter().map(|x| x.1[k] as f64).sum::<f64>() / n;
        println!(
            "  won {lo:.2} to {hi:.2}: {} clubs, picks {:.1} {:.1} {:.1}, {:.1} over three, firsts {:.2}; 14 or fewer {:.0}%",
            v.len(),
            m(0),
            m(1),
            m(2),
            m(0) + m(1) + m(2),
            v.iter().map(|x| x.2 as f64).sum::<f64>() / n,
            v.iter().filter(|x| x.1.iter().sum::<usize>() < 15).count() as f64 / n * 100.0
        );
    }
}

fn today(w: &World, list: usize) {
    let first = if w.today < w.dates.draft[0].date { w.year } else { w.year + 1 };
    let o: &Owner = &w.market.picks.owner;
    println!("\n== {:?}: every club, fewest picks first (drafts {first}, {} and {})", w.today, first + 1, first + 2);
    let mut rows: Vec<(usize, usize)> = franchise::active_teams_in(w, w.year)
        .into_iter()
        .map(|t| ((0..3).map(|k| held(w, o, first + k, t).len()).sum(), t))
        .collect();
    rows.sort_unstable();
    for &(n, t) in &rows {
        let h: Vec<String> = (0..3)
            .map(|k| held(w, o, first + k, t).iter().map(|r| r.to_string()).collect::<String>())
            .map(|s| if s.is_empty() { "-".into() } else { s })
            .collect();
        let of = &w.clubs[t].office;
        let s: Vec<String> =
            (1..=3).map(|k| share(w, w.today.year() - k, t).map_or("-".into(), |x| format!("{:.2}", x))).collect();
        println!(
            "{:<14} {n:>3}  {:<12} {:<12} {:<12} {:<8} strength {:>5.1} won {} gm since {} deals {:.2} classic {} trust {:.2}",
            w.nfl[t].name,
            h[0],
            h[1],
            h[2],
            format!("{:?}", of.mode),
            w.nfl[t].strength(),
            s.join(" "),
            of.gm.since,
            afm_engine::world::pro::bargain::style(w, t).deals,
            of.gm.classic_chart,
            of.owner.trust
        );
    }
    for &(_, t) in rows.iter().take(list) {
        println!("\n-- {}: trades that moved a pick in these drafts", w.nfl[t].name);
        for x in w.market.picks.trades.iter().filter(|x| {
            (x.buyer == t || x.seller == t)
                && (x.picks.iter().any(|p| p.0 >= first) || x.change.is_some_and(|p| p.0 >= first))
        }) {
            println!("   {:?} {}", x.date, x.text);
        }
    }
}

/// What the player trades of the years from `from` cost, a season's part at
/// a time: men a year, the price in classic chart points at mid-round (a
/// round later for each draft past the next), picks a man by price, and the
/// drafts the picks are in. A trade with a man back is counted, not priced.
/// The real numbers are in `trade_check`'s head.
fn prices(w: &World, from: i32, to: i32) {
    let parts = ["January to the draft", "draft to kickoff", "season"];
    for (k, name) in parts.iter().enumerate() {
        let (mut paid, mut men, mut back, mut first, mut ahead) = (Vec::new(), 0, 0, 0, [0u32; 3]);
        for x in w.market.picks.trades.iter().filter(|x| x.player != u32::MAX) {
            let (y, md) = (x.date.year(), x.date.month() * 100 + x.date.day());
            let part = if md < 424 { 0 } else { 1 + usize::from(md >= 905) };
            if part != k || !(from..=to).contains(&y) {
                continue;
            }
            let next = if part == 0 { y } else { y + 1 };
            let points =
                |q: &(i32, u32, usize)| trades::chart(true, (q.1 as f64 - 0.5 + (q.0 - next).max(0) as f64) * 32.0);
            men += 1;
            first += u32::from(x.picks.iter().any(|q| q.1 == 1));
            if x.text.split(" for ").skip(1).collect::<String>().contains("(") && !x.text.contains("a round higher") {
                back += 1;
                continue;
            }
            if x.picks.is_empty() {
                continue;
            }
            for q in &x.picks {
                ahead[((q.0 - next).max(0) as usize).min(2)] += 1;
            }
            paid.push((x.picks.iter().map(points).sum::<f64>() - x.change.as_ref().map_or(0.0, points), x.picks.len()));
        }
        let n = (to - from + 1) as f64;
        paid.sort_by(|a, b| a.0.same_cmp(&b.0));
        let at = |q: f64| paid.get((paid.len() as f64 * q) as usize).map_or(0.0, |x| x.0).round();
        let over = |v: f64| paid.iter().filter(|x| x.0 >= v).count() as f64 / n;
        let each: Vec<String> = [(-1e9, 45.0), (45.0, 100.0), (100.0, 300.0), (300.0, 1e9)]
            .iter()
            .map(|&(lo, hi)| {
                let v: Vec<usize> = paid.iter().filter(|x| x.0 >= lo && x.0 < hi).map(|x| x.1).collect();
                format!("{:.2} ({})", v.iter().sum::<usize>() as f64 / v.len().max(1) as f64, v.len())
            })
            .collect();
        let all = ahead.iter().sum::<u32>().max(1) as f64;
        println!(
            "  {from}-{to} {name}: {:.1} men a year, {:.1} with a man back, {:.1} for a first; price {:?}; 100+ {:.1} and 300+ {:.1} a year; picks a man {:.2}, by price {}; drafts {:?}%",
            men as f64 / n,
            back as f64 / n,
            first as f64 / n,
            [0.1, 0.25, 0.5, 0.75, 0.9].map(at),
            over(100.0),
            over(300.0),
            paid.iter().map(|x| x.1).sum::<usize>() as f64 / paid.len().max(1) as f64,
            each.join(" "),
            ahead.map(|x| (x as f64 / all * 100.0).round())
        );
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = afm_engine::save::open_world(Path::new(&a[1])).expect("read the world");
    let days: usize = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(0);
    let list: usize = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(4);
    w.options.engine_from = Some(2100);
    let start = w.today;
    println!("== every past 1 January, the trades on the books played again");
    let mut o: Owner = HashMap::new();
    let trades = w.market.picks.trades.clone();
    let (mut all, mut late) = (Vec::new(), Vec::new());
    let mut k = 0;
    for y in 2000..=start.year() {
        while k < trades.len() && trades[k].date < Date::ymd(y, 1, 1) {
            apply(&mut o, &trades[k]);
            k += 1;
        }
        year_row(&w, &o, y, if y >= 2011 { &mut late } else { &mut all });
    }
    println!("1 January 2011 on:");
    bands(&late);
    let wrong = w.market.picks.owner.iter().filter(|(p, t)| p.0 >= start.year() && o.get(p) != Some(t)).count();
    println!("picks the replay has wrong in the coming drafts: {wrong}");
    prices(&w, start.year() - 10, start.year() - 1);
    today(&w, list);
    let (mut on, mut who) = (Vec::new(), Vec::new());
    for _ in 0..days {
        w.advance_day();
        if (w.today.month(), w.today.day()) == (1, 1) {
            let o = w.market.picks.owner.clone();
            let y = w.today.year();
            year_row(&w, &o, y, &mut on);
            who.extend(franchise::active_teams_in(&w, y - 1).into_iter().map(|t| (y, t)));
            today(&w, list);
        }
    }
    if !on.is_empty() {
        // The season is booked when it is over, some weeks after 1 January.
        for (x, &(y, t)) in on.iter_mut().zip(&who) {
            x.0 = share(&w, y - 1, t).unwrap_or(-1.0);
        }
        println!("\nplayed on:");
        bands(&on);
        // A draft three years off at the start is dealt in under today's rules
        // alone from the third 1 January on.
        let clean: Vec<_> = on.iter().zip(&who).filter(|(_, x)| x.0 >= start.year() + 3).map(|(x, _)| x.1).collect();
        if !clean.is_empty() {
            let mut next: Vec<usize> = clean.iter().map(|n| n[0]).collect();
            let mut three: Vec<usize> = clean.iter().map(|n| n.iter().sum()).collect();
            let sd = |v: &[usize]| {
                let m = v.iter().sum::<usize>() as f64 / v.len() as f64;
                (v.iter().map(|&x| (x as f64 - m) * (x as f64 - m)).sum::<f64>() / v.len() as f64).sqrt()
            };
            println!("from the third 1 January on, {} clubs:", clean.len());
            println!("  next draft sd {:.2} (real 1.44), three drafts sd {:.2}", sd(&next), sd(&three));
            let at = |v: &mut [usize]| [0.0, 0.1, 0.5, 0.9, 1.0].map(|p| quant(v, p));
            println!(
                "  next draft {:?} (real 2 5 7 9 12), three drafts {:?} (real 15 19 21 23 29)",
                at(&mut next),
                at(&mut three)
            );
        }
        prices(&w, start.year(), w.today.year() - 1);
    }
}
