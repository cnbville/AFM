//! NFL trade requests (`world::pro::asks`): builds a small world on the
//! stand-in, plays it on and prints every request with its reason, what
//! the club said and how it ended, then the totals a season beside real
//! ones (about 8 to 12 public requests a year, counted by hand from press
//! reports of 2021-26, an estimate: about half over pay, a third over a
//! role, the rest losing or a falling out; about half end in a trade).
//! Usage: ask_check [scale] [history_years] [seed] [seasons]
//! `AFM_ASK_ROWS=file` writes every eligible man's case each Tuesday (tab
//! separated) for sizing the bar away from the world.

use afm_engine::calendar::{Date, Weekday};
use afm_engine::world::pro::asks::{Ask, Reason};
use afm_engine::world::{World, WorldOptions};
use std::collections::BTreeMap;
use std::io::Write;

struct Open {
    ask: Ask,
    who: String,
    team: usize,
    trust: (f64, f32, f32),
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.02);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(739);
    let seasons: i32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(6);
    let t0 = std::time::Instant::now();
    let mut w =
        World::new(WorldOptions { seed, scale, history_years: years, engine_from: Some(2100), ..Default::default() });
    let first = w.year;
    println!(
        "world: scale {scale}, {years} years of history, seed {seed}, built in {:.0} s",
        t0.elapsed().as_secs_f64()
    );
    let mut rows = std::env::var("AFM_ASK_ROWS").ok().and_then(|p| std::fs::File::create(p).ok());
    if let Some(f) = rows.as_mut() {
        let _ = writeln!(f, "day\tid\tpos\tage\trole\tlosing\tcoach\tpay\thome\twhy\tpush\tsuitors\tmood");
    }
    let mut open: BTreeMap<u32, Open> = BTreeMap::new();
    let mut ends: BTreeMap<(i32, &'static str), u32> = BTreeMap::new();
    let mut days: Vec<i32> = Vec::new();
    while w.year < first + seasons {
        w.advance_day();
        let today = w.today;
        follow(&w, today, &mut open, &mut ends, &mut days);
        if today.weekday() == Weekday::Tue
            && let Some(f) = rows.as_mut()
        {
            for (_, i, c, n) in afm_engine::world::pro::asks::cases(&w) {
                if c.push < 0.2 {
                    continue;
                }
                let p = &w.people[i];
                let x = c.strengths;
                let _ = writeln!(
                    f,
                    "{today}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:?}\t{:.3}\t{n}\t{:.2}",
                    p.player.id,
                    p.player.position.name(),
                    p.player.age,
                    x[0],
                    x[1],
                    x[2],
                    x[3],
                    x[4],
                    c.why,
                    c.push,
                    p.mood
                );
            }
        }
    }
    println!("\nyear  role losing coach pay home | public allowed paid traded dropped | trades of players in the year");
    let mut sum = [0u32; 11];
    for y in first..first + seasons {
        let Some(m) = w.market.years.iter().find(|m| m.year == y) else { continue };
        let trades = w.market.picks.trades.iter().filter(|t| t.date.year() == y).count() as u32;
        let a = m.trade_asks;
        let r = [
            a[0],
            a[1],
            a[2],
            a[3],
            a[4],
            m.asks_public,
            m.asks_allowed,
            m.asks_paid,
            m.asks_traded,
            m.asks_dropped,
            trades,
        ];
        for (s, x) in sum.iter_mut().zip(r) {
            *s += x;
        }
        println!(
            "{y}  {:>4} {:>6} {:>5} {:>3} {:>4} | {:>6} {:>7} {:>4} {:>6} {:>7} | {:>4}",
            r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8], r[9], r[10]
        );
    }
    let n = seasons as f64;
    let asks: u32 = sum[..5].iter().sum();
    println!(
        "a season: {:.1} requests ({}), {:.1} public, {:.1} allowed, {:.1} paid, {:.1} traded, {:.1} taken back; {:.1} trades",
        asks as f64 / n,
        Reason::ALL
            .iter()
            .zip(&sum)
            .map(|(r, x)| format!("{} {:.0}%", r.key(), 100.0 * *x as f64 / asks.max(1) as f64))
            .collect::<Vec<_>>()
            .join(", "),
        sum[5] as f64 / n,
        sum[6] as f64 / n,
        sum[7] as f64 / n,
        sum[8] as f64 / n,
        sum[9] as f64 / n,
        sum[10] as f64 / n,
    );
    println!("how they ended: {ends:?}");
    days.sort_unstable();
    println!("days open: median {:?} of {}", days.get(days.len() / 2), days.len());
}

/// Prints each request as it opens, changes and ends.
fn follow(
    w: &World,
    today: Date,
    open: &mut BTreeMap<u32, Open>,
    ends: &mut BTreeMap<(i32, &'static str), u32>,
    days: &mut Vec<i32>,
) {
    for p in &w.people {
        let Some(c) = p.pro.as_ref() else { continue };
        let id = p.player.id;
        match (c.open_ask(), open.get_mut(&id)) {
            (Some(a), None) => {
                let who =
                    format!("{} {} {}, {:.0}", p.player.position.name(), p.name, p.player.age, p.player.overall());
                let team = c.team.unwrap_or(0);
                println!(
                    "{today}  {who} ({}): asks, {} (public {}, club trust {:.2}, coach trust {:.2}, mood {:.2})",
                    w.nfl[team].name,
                    a.why.key(),
                    a.public,
                    c.trust,
                    p.trust,
                    p.mood
                );
                open.insert(id, Open { ask: a, who, team, trust: (c.trust, p.trust, p.mood) });
            }
            (Some(a), Some(o)) if a != o.ask => {
                if a.said != o.ask.said {
                    println!("{today}    {}: the club says {:?}", o.who, a.said);
                }
                if a.public != o.ask.public {
                    println!("{today}    {}: it comes out", o.who);
                }
                o.ask = a;
            }
            (None, Some(o)) => {
                let how = if c.team.is_some_and(|t| t != o.team) {
                    "traded or moved"
                } else if c.team.is_none() {
                    "no club"
                } else if c.ask.is_some() {
                    "taken back"
                } else {
                    "new deal"
                };
                println!(
                    "{today}    {}: {how} after {} days (asked with trust {:.2}/{:.2}, mood {:.2}){}",
                    o.who,
                    o.ask.since.days_to(today),
                    o.trust.0,
                    o.trust.1,
                    o.trust.2,
                    c.team.map_or(String::new(), |t| format!(", now the {}", w.nfl[t].name))
                );
                *ends.entry((w.year, how)).or_default() += 1;
                days.push(o.ask.since.days_to(today));
                open.remove(&id);
            }
            _ => {}
        }
    }
}
