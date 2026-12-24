//! NFL injured reserve against real (`data/real-world/nfl_injured_lists.json`):
//! plays a world on day by day, the NFL's games on the engine and every
//! college and high school game on the stand-in, and follows every man who
//! goes on a club's reserve list: when, how long he was out then, and the
//! week he came back. Prints the injuries by weeks out in camp and season,
//! the list each week, who was placed when and the share back by weeks on
//! the list, each beside nflverse's 2022-2025.
//! Usage: reserve_check <world file> <days> [out world file]
//! From the seed 661 summer world: 185 days end after week 18.

use afm_engine::calendar::Weekday;
use afm_engine::world::pro::Status;
use afm_engine::world::{Stage, World};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

/// One stay on a club's reserve list.
struct Stay {
    /// The season week he was first on it (1: on it as the season opened).
    week: usize,
    /// Days he was still out the morning after he was placed.
    days: u32,
    /// Placed before the cutdown or waived/injured: no return.
    out: bool,
    pup: bool,
    /// Weeks on the list when he came back to the 53, if he did.
    back: Option<usize>,
    /// Weeks on the list when he left it another way.
    gone: Option<usize>,
    seasons: usize,
}

/// Real, nflverse 2022-25: injured reserve a club by week, the four
/// seasons' mean, and with PUP and the other reserve lists.
const REAL_IR: [f64; 18] = [5.6, 5.7, 6.3, 6.9, 7.2, 7.6, 7.8, 8.1, 8.1, 8.6, 8.5, 8.7, 9.0, 9.2, 9.4, 9.9, 10.4, 11.2];
const REAL_ALL: [f64; 18] =
    [7.5, 7.3, 8.0, 8.5, 8.7, 9.0, 9.0, 9.2, 9.2, 9.5, 9.4, 9.5, 9.8, 9.9, 10.2, 10.6, 11.3, 11.9];
/// Real: the share back on a 53 within so many weeks, men placed from
/// week 2 on and men on the list in week 1 (product-limit read, men still
/// there in week 18 counted as far as they were seen).
const REAL_BACK: [(usize, f64, f64); 6] =
    [(4, 0.10, 0.05), (5, 0.20, 0.09), (6, 0.26, 0.12), (8, 0.40, 0.17), (10, 0.46, 0.20), (14, 0.52, 0.25)];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t0 = Instant::now();
    let mut w = afm_engine::save::read_world(Path::new(&args[1])).expect("read the world");
    let days: u32 = args[2].parse().expect("days");
    eprintln!("read {:?} in {:.0} s, {:?}", args[1], t0.elapsed().as_secs_f64(), w.today);
    let clubs = w.clubs.len() as f64;
    let mut open: BTreeMap<u32, Stay> = BTreeMap::new();
    let mut closed: Vec<Stay> = Vec::new();
    let mut out: BTreeMap<u32, u32> = BTreeMap::new();
    // Injuries by weeks out, in camp and in season.
    let mut hurt = [[0u32; 6]; 2];
    // Men hurt in camp for five weeks or more: his longest days out.
    let mut camp_long: BTreeMap<u32, u32> = BTreeMap::new();
    let band = |d: u32| [7, 28, 42, 70, 126].iter().position(|&x| d < x).unwrap_or(5);
    for _ in 0..days {
        // The NFL's days on the engine: the preseason's, and in season every
        // day but the ones college and high school play on.
        let (y, d) = (&w.dates, w.today);
        let camp = d < y.cutdown.date;
        let nfl = if camp {
            y.preseason.iter().any(|&x| d == x || d.add(1) == x)
        } else {
            d >= y.nfl_weeks[0].add(-5)
                && (!matches!(d.weekday(), Weekday::Fri | Weekday::Sat) || d.month() == 12 && d.day() > 14)
        };
        w.options.engine_from = if nfl { None } else { Some(2100) };
        w.options.hs_engine_years = None;
        w.advance_day();
        let week = w.dates.nfl_weeks.iter().rposition(|&s| w.today >= s).map_or(1, |k| k + 1);
        let on = w.today >= w.dates.nfl_weeks[0].add(-3);
        let mut now: BTreeMap<u32, usize> = BTreeMap::new();
        for (i, p) in w.people.iter().enumerate().filter(|(_, p)| p.stage == Stage::Pro) {
            let Some(c) = p.pro.as_ref().filter(|c| c.team.is_some()) else { continue };
            let id = p.player.id;
            let left = c.out_days.max(c.out_weeks * 7);
            let before = out.insert(id, left).unwrap_or(left);
            if left > before {
                hurt[!camp as usize][band(left)] += 1;
                if camp && left >= 35 {
                    let e = camp_long.entry(id).or_insert(0);
                    *e = left.max(*e);
                }
            }
            if c.status == Status::Reserve {
                now.insert(id, i);
                // Before the cutdown the list is counted as it stands in
                // week 1, as the real files begin.
                if on {
                    open.entry(id).or_insert(Stay {
                        week,
                        days: left,
                        out: c.ir_out,
                        pup: c.pup,
                        back: None,
                        gone: None,
                        seasons: c.seasons.len(),
                    });
                }
            }
        }
        let left: Vec<u32> = open.keys().copied().filter(|id| !now.contains_key(id)).collect();
        for id in left {
            let mut s = open.remove(&id).unwrap();
            let c = w.people.binary_search_by_key(&id, |p| p.player.id).ok().and_then(|i| w.people[i].pro.as_ref());
            if c.is_some_and(|c| c.status == Status::Roster && c.team.is_some()) {
                s.back = Some(week - s.week);
            } else {
                s.gone = Some(week - s.week);
            }
            closed.push(s);
        }
        if w.today == w.dates.cutdown.date.add(1) {
            println!("The morning after the cutdown: {}", list(&w, clubs));
            for (name, lo, hi) in [("5-10", 35, 70), ("10-18", 70, 126), ("18 or more", 126, 9999)] {
                let mut n = [0.0; 5];
                for (id, _) in camp_long.iter().filter(|x| *x.1 >= lo && *x.1 < hi) {
                    let c =
                        w.people.binary_search_by_key(id, |p| p.player.id).ok().and_then(|i| w.people[i].pro.as_ref());
                    let k = match c {
                        Some(c) if c.team.is_some() => match c.status {
                            Status::Reserve if c.ir_out => 0,
                            Status::Reserve => 1,
                            Status::Roster => 2,
                            _ => 3,
                        },
                        _ => 4,
                    };
                    n[k] += 1.0 / clubs;
                }
                println!(
                    "  hurt in camp for {name} weeks, a club: {:.2} on the list for the season, {:.2} on it with a return, {:.2} on the 53, {:.2} on the practice squad, {:.2} let go",
                    n[0], n[1], n[2], n[3], n[4]
                );
            }
        }
        if let Some(k) = w.dates.nfl_weeks.iter().position(|&s| w.today == s) {
            println!(
                "Week {:>2}: {}; real {:.1} on injured reserve, {:.1} with PUP and the rest",
                k + 1,
                list(&w, clubs),
                REAL_IR[k.min(17)],
                REAL_ALL[k.min(17)]
            );
            eprintln!("week {} {:.0} s", k + 1, t0.elapsed().as_secs_f64());
        }
        if w.dates.nfl_weeks.last().is_some_and(|&s| w.today == s.add(1)) {
            break;
        }
    }
    for (k, name) in ["camp and preseason", "season"].iter().enumerate() {
        let v: Vec<String> = hurt[k].iter().map(|&n| format!("{:.2}", n as f64 / clubs)).collect();
        println!("Injuries a club, {name}, out under 1 week, 1-4, 4-6, 6-10, 10-18 and 18 or more: {}", v.join(", "));
    }
    let end: Vec<Stay> = open.into_values().collect();
    let all: Vec<(&Stay, bool)> = closed.iter().map(|s| (s, false)).chain(end.iter().map(|s| (s, true))).collect();
    let last = w.dates.nfl_weeks.len();
    for (name, w1, real) in
        [("placed in weeks 2-18", false, "11.0 a club, 3.1 back"), ("on it in week 1", true, "5.6 a club, 1.3 back")]
    {
        let g: Vec<&(&Stay, bool)> = all.iter().filter(|(s, _)| (s.week == 1) == w1 && !s.pup).collect();
        let n = |f: &dyn Fn(&Stay, bool) -> bool| g.iter().filter(|x| f(x.0, x.1)).count() as f64 / clubs;
        println!(
            "Men {name}: {:.1} a club, {:.1} back on a 53, {:.1} there at the end, {:.1} gone another way, {:.1} with no return (real {real})",
            n(&|_, _| true),
            n(&|s, _| s.back.is_some()),
            n(&|_, e| e),
            n(&|s, _| s.gone.is_some()),
            n(&|s, _| s.out)
        );
        let b: Vec<String> = [(0, 28), (28, 42), (42, 70), (70, 126), (126, 9999)]
            .iter()
            .map(|&(lo, hi)| format!("{:.1}", n(&|s, _| s.days >= lo && s.days < hi)))
            .collect();
        println!("  out when placed under 4 weeks, 4-6, 6-10, 10-18, 18 or more: {}", b.join(", "));
        let e: Vec<String> = (0..7).map(|y| format!("{:.2}", n(&|s, _| s.seasons.min(7) == y + 1))).collect();
        println!("  by seasons (1 to 7 or more): {}", e.join(", "));
        // The product-limit share back by weeks on the list.
        let mut stay = 1.0;
        let mut line = Vec::new();
        for k in 1..last {
            let seen = |s: &Stay| s.back.or(s.gone).unwrap_or(last - s.week + 1);
            let risk = g.iter().filter(|(s, _)| if s.back.is_some() { seen(s) >= k } else { seen(s) > k }).count();
            let ev = g.iter().filter(|(s, _)| s.back == Some(k)).count();
            if risk > 0 {
                stay *= 1.0 - ev as f64 / risk as f64;
            }
            if let Some(r) = REAL_BACK.iter().find(|r| r.0 == k) {
                line.push(format!("{k}: {:.2} ({:.2})", 1.0 - stay, if w1 { r.2 } else { r.1 }));
            }
        }
        println!("  back within weeks (real): {}", line.join(", "));
        if !w1 {
            let by: Vec<String> = (2..=last).map(|k| format!("{:.2}", n(&|s, _| s.week == k))).collect();
            println!(
                "  placed by week 2 to {last}: {} (real 0.4 to 0.7 to week 14, then 0.71, 0.73, 0.93, 0.98)",
                by.join(" ")
            );
        }
    }
    if let Some(o) = args.get(3) {
        afm_engine::save::write_world(&w, Path::new(o), "reserve_check", "reserve_check", None)
            .expect("write the world");
    }
    eprintln!("{:.0} s", t0.elapsed().as_secs_f64());
}

/// The lists as they stand: injured reserve (healed men and men with no
/// return among it), PUP, the 53's men out hurt, returns used and games
/// missed a man on a 53 or a list.
fn list(w: &World, clubs: f64) -> String {
    let (mut ir, mut pup, mut healed, mut out, mut hurt53) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut missed, mut men) = (0.0, 0.0);
    for p in w.people.iter().filter(|p| p.stage == Stage::Pro) {
        let Some(c) = p.pro.as_ref().filter(|c| c.team.is_some()) else { continue };
        let h = c.out_days > 0 || c.out_weeks > 0;
        match c.status {
            Status::Reserve if c.pup => pup += 1.0,
            Status::Reserve => {
                ir += 1.0;
                healed += !h as u32 as f64;
                out += c.ir_out as u32 as f64;
            }
            Status::Roster => hurt53 += h as u32 as f64,
            _ => continue,
        }
        men += 1.0;
        missed +=
            p.player.history.last().filter(|h| h.level == afm_engine::player::Level::NFL).map_or(0, |h| h.games_missed)
                as f64;
    }
    let used = w.clubs.iter().map(|c| c.ir_used).sum::<u32>() as f64;
    format!(
        "{:.1} a club on injured reserve ({:.1} healed, {:.1} with no return), {:.1} on PUP, {:.1} out hurt on the 53, {:.1} returns used, {:.2} games missed a man",
        ir / clubs,
        healed / clubs,
        out / clubs,
        pup / clubs,
        hurt53 / clubs,
        used / clubs,
        missed / men
    )
}
