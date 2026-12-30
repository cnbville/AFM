//! Draft-night trades measured (gap read 12-22, gap 4: moving to the top of
//! the draft cost too little): how many there are by round, what a move up
//! costs against the classic chart, how far clubs come up, what they add and
//! whom they take, beside the real ones.
//!
//! Real, nflverse `trades.csv` and `draft_picks.csv`, trades on draft days
//! (22 April to 10 May), picks for picks only, 2010-2025 unless said: a
//! draft has 5.1 in round one, 6.5, 5.1, 4.8, 4.7, 1.9 and 0.9 in rounds two
//! to seven; the top five 0.35 and the top ten 1.2 a year (2006-2025, with
//! the few that sent a player along). What the buyer paid over the seller's
//! pick, as a share of the classic chart's gap between the two swapped
//! picks, a pick a draft further out read a round later: the median is 1.00
//! in rounds one and two, 0.79, 0.97 and 0.86 in rounds three to five, the
//! quartiles in round one 0.81 and 1.20. In round one (2006-2025) a
//! quarterback cost 1.12 of the gap and anyone else 0.96, 10 of 94 moves
//! took a future first, buyers added 1.6 picks to their own, and came up 6
//! places at the median, 17 at the 90th percentile, 24 at most.
//!
//! Usage: draft_trade_check play <world file> <out file>
//!   plays a world on (games on the stand-in) to its next draft's morning.
//! draft_trade_check read <draft morning's world file> [drafts] [list]
//!   makes that morning's draft `drafts` times (40), each with its own calls,
//!   and prints the counts and prices; `list` adds every trade in the top 12.

use afm_engine::debug::{NightTrade, draft_nights};
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::pro::trades::chart;
use std::path::Path;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = Instant::now();
    let mut w = afm_engine::save::open_world(Path::new(&a[2])).expect("read the world");
    eprintln!("read in {:.0} s, {:?}", t0.elapsed().as_secs_f64(), w.today);
    if a[1] == "play" {
        w.options.engine_from = Some(2100);
        w.advance_day();
        while w.today != w.dates.draft[0].date {
            w.advance_day();
            if w.today.day() == 1 {
                eprintln!("{:?} {:.0} s", w.today, t0.elapsed().as_secs_f64());
            }
        }
        afm_engine::save::write_world(&w, Path::new(&a[3]), "Draft morning", "draft_trade_check", None)
            .expect("write the world");
        return;
    }
    let drafts: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(40);
    let seeds: Vec<u32> = (0..drafts).map(|k| 7919 + 104_729 * k).collect();
    let teams = afm_engine::world::franchise::active_teams_in(&w, w.year).len();
    let nights = draft_nights(&mut w, &seeds);
    eprintln!("{drafts} drafts by {:.0} s", t0.elapsed().as_secs_f64());
    let year = w.year;
    let analytics = w.clubs.iter().filter(|c| !c.office.gm.classic_chart).count();
    println!("{year}, {drafts} drafts, {analytics} GMs on the surplus chart");
    let n = drafts as f64;
    let all: Vec<&NightTrade> = nights.iter().flatten().collect();
    let priced: Vec<(&NightTrade, Move)> = all.iter().map(|t| (*t, read(t, year, teams))).collect();
    let per = |f: &dyn Fn(&NightTrade) -> bool| all.iter().filter(|t| f(t)).count() as f64 / n;
    println!(
        "a draft: {:.1} trades (real about 32); top five {:.2} (0.35), top ten {:.2} (1.2)",
        per(&|_| true),
        per(&|t| t.pick <= 5),
        per(&|t| t.pick <= 10)
    );
    println!(
        "round\ta draft\treal\tprice / the classic gap, quartiles\tplaces up 10/50/90/most\tpicks added\tnext firsts"
    );
    const REAL: [f64; 7] = [5.1, 6.5, 5.1, 4.8, 4.7, 1.9, 0.9];
    for r in 1..=7u32 {
        line(&format!("{r}\t{:.1}\t{}", per(&|t| t.round == r), REAL[r as usize - 1]), &priced, &|t| t.round == r);
    }
    println!("inside round one:");
    line("1-5", &priced, &|t| t.pick <= 5);
    line("6-10", &priced, &|t| (6..=10).contains(&t.pick));
    line("11-16", &priced, &|t| (11..=16).contains(&t.pick));
    line("17-32", &priced, &|t| (17..=32).contains(&t.pick));
    let qb = |t: &NightTrade| t.took.is_some_and(|x| x.1 == Position::QB);
    line("QB", &priced, &|t| t.round == 1 && qb(t));
    line("others", &priced, &|t| t.round == 1 && !qb(t));
    let share = |k: usize| all.iter().filter(|t| !t.classic[k]).count() as f64 / all.len().max(1) as f64;
    println!("surplus-chart GMs: {:.0}% of buyers, {:.0}% of sellers", 100.0 * share(0), 100.0 * share(1));
    if a.get(4).is_some() {
        for (t, m) in priced.iter().filter(|x| x.0.pick <= 12) {
            let who = t.took.map_or("traded on".into(), |x| format!("{} {:.0}", x.1, w.people[x.0].player.overall()));
            println!("  to {}: {} ({:.2} of the gap; {who})", t.pick, t.gave, m.price / m.gap.max(1.0));
        }
    }
}

/// A move up read from the draft's own words.
struct Move {
    /// The classic chart's gap between the two swapped picks, and what was
    /// added on it.
    gap: f64,
    price: f64,
    places: u32,
    added: u32,
    firsts: u32,
}

fn read(t: &NightTrade, year: i32, teams: usize) -> Move {
    let mut m = Move { gap: 0.0, price: 0.0, places: 0, added: 0, firsts: 0 };
    let words: Vec<&str> = t.gave.split([' ', ',']).filter(|s| !s.is_empty()).collect();
    let mut first = true;
    for k in 0..words.len() {
        let num = |k: usize| words.get(k).and_then(|s| s.parse::<u32>().ok());
        if words[k] == "pick"
            && let Some(p) = num(k + 1)
        {
            if first {
                m.gap = chart(true, t.pick as f64) - chart(true, p as f64);
                m.places = p - t.pick;
                first = false;
            } else {
                m.price += chart(true, p as f64);
                m.added += 1;
            }
        }
        if words[k] == "round"
            && let (Some(y), Some(r)) = (num(k - 1), num(k + 1))
        {
            let ahead = (y as i32 - year) as f64;
            m.price += chart(true, (r as f64 - 0.5 + ahead) * teams as f64);
            m.added += 1;
            m.firsts += (r == 1) as u32;
        }
    }
    m
}

fn line(name: &str, all: &[(&NightTrade, Move)], f: &dyn Fn(&NightTrade) -> bool) {
    let s: Vec<&Move> = all.iter().filter(|x| f(x.0)).map(|x| &x.1).collect();
    if s.is_empty() {
        println!("{name}\tnone");
        return;
    }
    let mut p: Vec<f64> = s.iter().map(|m| m.price / m.gap.max(0.1)).collect();
    p.sort_by(f64::same_cmp);
    let mut d: Vec<u32> = s.iter().map(|m| m.places).collect();
    d.sort_unstable();
    let at = |q: f64| ((s.len() - 1) as f64 * q).round() as usize;
    let mean = |g: &dyn Fn(&Move) -> f64| s.iter().map(|m| g(m)).sum::<f64>() / s.len() as f64;
    println!(
        "{name}\t{:.2} {:.2} {:.2}\t{} {} {} {}\t{:.1}\t{:.0}% ({} trades)",
        p[at(0.25)],
        p[at(0.5)],
        p[at(0.75)],
        d[at(0.1)],
        d[at(0.5)],
        d[at(0.9)],
        d[s.len() - 1],
        mean(&|m| m.added as f64),
        100.0 * mean(&|m| (m.firsts > 0) as u8 as f64),
        s.len()
    );
}
