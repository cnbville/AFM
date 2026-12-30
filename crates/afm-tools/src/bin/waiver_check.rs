//! Waiver claims measured on a world's league: plays a world file on day
//! by day (games on the stand-in) and counts every claim, on the day after
//! the final cutdown and over the rest of the run, with the man each
//! claiming club let go for it: his true rating against the new man's, his
//! spot, and whether he was a starter or a captain. Real: 33 claims the day
//! after the 2026 final cuts (Pro Football Network), "relatively few"
//! every year (Pro Football Rumors).
//! Usage: waiver_check <world file> <days> [out world file]

use afm_engine::league::depth_slots;
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::pro::Status;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

/// A man on a 53 the morning before a day: his club, spot, true rating,
/// and whether he started or was a captain there.
struct Before {
    team: usize,
    pos: String,
    ovr: f64,
    starter: bool,
    captain: bool,
}

fn morning(w: &World) -> BTreeMap<usize, Before> {
    let mut m = BTreeMap::new();
    for (t, c) in w.clubs.iter().enumerate() {
        for (k, list) in c.depth.iter().enumerate() {
            let pos = afm_engine::positions::Position::ALL[k];
            let s = depth_slots(pos);
            for (n, &i) in list.iter().enumerate() {
                let Some(pro) = w.people[i].pro.as_ref() else { continue };
                if pro.status != Status::Roster || pro.team != Some(t) {
                    continue;
                }
                m.insert(
                    i,
                    Before {
                        team: t,
                        pos: pos.name().to_string(),
                        ovr: w.people[i].player.overall(),
                        starter: n < s.starters,
                        captain: c.captains.contains(&i),
                    },
                );
            }
        }
    }
    m
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t0 = Instant::now();
    let mut w = afm_engine::save::open_world(Path::new(&args[1])).expect("read the world");
    eprintln!("read {:?} in {:.0} s, {:?}", args[1], t0.elapsed().as_secs_f64(), w.today);
    w.options.engine_from = Some(2100);
    let days: u32 = args[2].parse().expect("days");
    let claims = |w: &World| w.market.years.iter().map(|m| m.waiver_claims).sum::<u32>();
    let mut by_day: BTreeMap<String, u32> = BTreeMap::new();
    // The day after the final cutdown, and the rest.
    let (mut cut_day, mut rest) = (0u32, 0u32);
    let mut drops = 0u32;
    let mut better = 0u32;
    let mut same_spot = 0u32;
    let mut starters = 0u32;
    let mut captains = 0u32;
    let mut most: BTreeMap<usize, u32> = BTreeMap::new();
    let mut gap = Vec::new();
    let mut again = 0u32;
    for _ in 0..days {
        let before = morning(&w);
        let notes: Vec<usize> = w.people.iter().map(|p| p.notes.len()).collect();
        let n0 = claims(&w);
        let claim_day = w.today == w.dates.waiver_claims.date.add(-1) || w.today == w.dates.waiver_claims.date;
        w.advance_day();
        let n = claims(&w) - n0;
        if n == 0 {
            continue;
        }
        *by_day.entry(format!("{}-{:02}-{:02}", w.today.year(), w.today.month(), w.today.day())).or_default() += n;
        if claim_day {
            cut_day += n;
        } else {
            rest += n;
        }
        // Who each club took and who it let go for him.
        let mut came: BTreeMap<usize, Vec<(String, f64)>> = BTreeMap::new();
        let mut went: BTreeMap<usize, Vec<&Before>> = BTreeMap::new();
        for (i, p) in w.people.iter().enumerate() {
            let new = &p.notes[notes.get(i).copied().unwrap_or(0).min(p.notes.len())..];
            // A man claimed and let go again the same day has no club.
            if new.iter().any(|s| s.starts_with("Claimed off waivers")) {
                match p.pro.as_ref().and_then(|c| c.team) {
                    Some(t) => {
                        came.entry(t).or_default().push((p.player.position.name().to_string(), p.player.overall()));
                        *most.entry(t).or_default() += 1;
                    }
                    None => again += 1,
                }
            }
            if new.iter().any(|s| s.contains("let go after a waiver claim"))
                && let Some(b) = before.get(&i)
            {
                went.entry(b.team).or_default().push(b);
            }
        }
        for (t, gone) in &went {
            for b in gone {
                drops += 1;
                starters += b.starter as u32;
                captains += b.captain as u32;
                let took = came.get(t).map(|v| v.as_slice()).unwrap_or(&[]);
                if took.iter().any(|x| x.0 == b.pos) {
                    same_spot += 1;
                }
                // Against the best man the club took that day.
                let best = took.iter().map(|x| x.1).fold(f64::MIN, f64::max);
                if best > f64::MIN {
                    gap.push(best - b.ovr);
                    if b.ovr > best {
                        better += 1;
                    }
                }
            }
        }
    }
    println!("waiver claims, the day after the final cutdown: {cut_day} (real 2026: 33)");
    println!("waiver claims, the rest of the run: {rest}");
    println!(
        "men let go for a claim: {drops}; at the claimed man's spot {same_spot}; starters {starters}; captains {captains}"
    );
    println!("men claimed and let go again the same day: {again}");
    println!("men let go who were better (true rating) than the best man their club claimed that day: {better}");
    if !gap.is_empty() {
        gap.sort_by(f64::same_cmp);
        let mean = gap.iter().sum::<f64>() / gap.len() as f64;
        println!("claimed minus let go, true rating: mean {mean:+.1}, median {:+.1}", gap[gap.len() / 2]);
    }
    let mut clubs: Vec<(u32, usize)> = most.iter().map(|(&t, &n)| (n, t)).collect();
    clubs.sort_by(|a, b| b.cmp(a));
    let top: Vec<String> = clubs.iter().take(5).map(|&(n, t)| format!("{} {n}", w.nfl[t].name)).collect();
    println!("most claims by a club: {}", top.join(", "));
    println!("clubs that claimed anyone: {}", clubs.len());
    println!("claims by day: {by_day:?}");
    eprintln!("played {days} days in {:.0} s", t0.elapsed().as_secs_f64());
    if let Some(out) = args.get(3) {
        afm_engine::save::write_world(&w, Path::new(out), "waiver_check", "waiver_check", None)
            .expect("write the world");
    }
}
