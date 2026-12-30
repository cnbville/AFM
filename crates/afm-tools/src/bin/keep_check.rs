//! Who stays with his NFL club from one season to the next, and how the
//! others leave: every man with 60% of a job or more in the season just
//! played, by age, followed on a world played on to opening day (stand-in
//! games). Real, for reading it: `tools/nfl/stays.py`.
//! Usage: keep_check <world file> <springs> [rows.csv] [world file to write on the Super Bowl's eve]

use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::pro::{Status, money};
use afm_engine::world::{Stage, World};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

const AGES: [(u32, u32); 6] = [(0, 24), (25, 26), (27, 28), (29, 30), (31, 32), (33, 60)];
/// Snaps of a whole season for a man who never leaves the field, about.
const FULL: f64 = 1080.0;

struct Man {
    pos: Position,
    age: u32,
    team: usize,
    ends: i32,
    ovr: f64,
    how: String,
    /// The day he signed after he reached the market, and his pay a year (the cap as 1).
    signed: Option<(afm_engine::calendar::Date, f64)>,
}

fn start(w: &World) -> BTreeMap<u32, Man> {
    let year = w.year;
    let mut out = BTreeMap::new();
    for p in w.people.iter().filter(|p| p.stage == Stage::Pro) {
        let Some(c) = p.pro.as_ref() else { continue };
        let (Some(t), Some(s)) = (c.team, c.seasons.last()) else { continue };
        let snaps = f64::from(s.snaps[0] + s.snaps[1]);
        if snaps < 0.6 * FULL || s.year < year - 1 || p.player.position == Position::QB {
            continue;
        }
        let ends = c.contract.as_ref().map_or(0, |k| k.last_year());
        let m = Man {
            pos: p.player.position,
            age: (s.year - p.born.year()) as u32,
            team: t,
            ends,
            ovr: p.player.overall(),
            how: String::new(),
            signed: None,
        };
        out.insert(p.player.id, m);
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read the world");
    w.after_load();
    let springs: u32 = a[2].parse().expect("springs");
    let mut out = a.get(4).cloned();
    let mut rows = a.get(3).map(|f| std::fs::File::create(f).expect("rows"));
    w.options.engine_from = Some(2100);
    w.options.nfl_engine = springs > 1;
    w.options.hs_engine_years = Some(-50_i32 as u32);
    afm_engine::debug::hs_stand_in(&mut w);
    let t0 = std::time::Instant::now();
    for _ in 0..springs {
        while w.today != w.dates.super_bowl.add(-1) {
            w.advance_day();
        }
        if let Some(f) = out.take() {
            afm_engine::save::write_world(&w, Path::new(&f), "keep_check", "keep_check", None).expect("write it");
        }
        let season = w.year;
        let mut men = start(&w);
        let mut was: BTreeMap<u32, Option<usize>> = men.iter().map(|(&id, m)| (id, Some(m.team))).collect();
        println!("{:?}: {} regulars ({:.0} s)", w.today, men.len(), t0.elapsed().as_secs_f64());
        loop {
            let day = w.today;
            let league = w.dates.league_year.date;
            w.advance_day();
            let at: BTreeMap<u32, usize> = w
                .people
                .iter()
                .enumerate()
                .filter(|(_, p)| men.contains_key(&p.player.id))
                .map(|(i, p)| (p.player.id, i))
                .collect();
            for (&id, m) in men.iter_mut() {
                let now = at.get(&id).and_then(|&i| w.people[i].pro.as_ref()).and_then(|c| c.team);
                let old = was[&id];
                if now != old && old == Some(m.team) && m.how.is_empty() {
                    m.how = match now {
                        None if !at.contains_key(&id) || w.people[at[&id]].stage != Stage::Pro => "retired".into(),
                        None if m.ends < w.year.max(season) && day >= league.add(-2) && day <= league.add(2) => {
                            "expired".into()
                        }
                        None if m.ends < day.year() => format!("expired {}", day.month()),
                        None => format!(
                            "cut {}",
                            if day < league {
                                "before March"
                            } else if day < w.dates.cutdown.date.add(-3) {
                                "spring"
                            } else {
                                "cutdown"
                            }
                        ),
                        Some(_) => "traded".into(),
                    };
                }
                if now.is_some() && m.signed.is_none() && (m.how.starts_with("expired") || m.how.starts_with("cut")) {
                    let k = at.get(&id).and_then(|&i| w.people[i].pro.as_ref()).and_then(|c| c.contract.as_ref());
                    let apy = k.map_or(0.0, |k| k.apy()) / money::price_cap(w.year);
                    m.signed = Some((w.today, apy));
                }
                was.insert(id, now);
            }
            for (m, dd) in [(4, 1), (5, 1), (6, 1), (7, 15), (8, 25)] {
                if (w.today.month(), w.today.day()) == (m, dd) {
                    let mut free = [[0u32; 2]; 6];
                    for (id, x) in &men {
                        let k = AGES.iter().position(|a| (a.0..=a.1).contains(&x.age)).unwrap();
                        let Some(c) = at.get(id).and_then(|&i| w.people[i].pro.as_ref()) else { continue };
                        free[k][1] += 1;
                        free[k][0] += u32::from(c.status == Status::FreeAgent);
                    }
                    let v: Vec<String> = free
                        .iter()
                        .map(|x| format!("{:4.0}", 100.0 * f64::from(x[0]) / f64::from(x[1].max(1))))
                        .collect();
                    println!(
                        "  no club on {:?} (month {m}): {} ({:.0} s)",
                        w.today,
                        v.join(" "),
                        t0.elapsed().as_secs_f64()
                    );
                }
            }
            if w.today == w.dates.nfl_kickoff {
                break;
            }
        }
        let mut n: BTreeMap<(usize, String), [u32; 2]> = BTreeMap::new();
        for p in w.people.iter() {
            let Some(m) = men.get(&p.player.id) else { continue };
            let k = AGES.iter().position(|x| (x.0..=x.1).contains(&m.age)).unwrap();
            let c = p.pro.as_ref();
            let team = c.and_then(|c| c.team);
            let deal = c.and_then(|c| c.contract.as_ref());
            let new = deal.is_some_and(|d| d.signed >= m.ends.max(season + 1));
            let end = if m.ends <= season { "deal up" } else { "under contract" };
            let how = match (team == Some(m.team), m.how.as_str()) {
                (true, "") if m.ends <= season => "deal up, signed again before March".to_string(),
                (true, "") if new => "under contract, new deal".into(),
                (true, "") => "under contract, stays".into(),
                (true, h) => format!("{end}, {h}, back"),
                (false, h) => format!("{end}, {h}"),
            };
            if let Some(f) = &mut rows {
                let st = c.map_or("gone".into(), |c| {
                    if c.status == Status::FreeAgent { "free".to_string() } else { format!("{:?}", c.status) }
                });
                writeln!(f, "{season},{},{},{},{:.1},{how},{st}", p.player.id, m.pos, m.age, m.ovr).unwrap();
            }
            n.entry((k, how)).or_default()[0] += 1;
        }
        for (name, cut) in [("deal ran out", false), ("ran out or cut before March", true)] {
            let of = |m: &Man| m.how.starts_with("expired") || cut && m.how == "cut before March";
            let all: Vec<&Man> = men.values().filter(|m| of(m)).collect();
            let y = &w.dates;
            let by = |d: afm_engine::calendar::Date| {
                100.0 * all.iter().filter(|m| m.signed.is_some_and(|s| s.0 <= d)).count() as f64
                    / all.len().max(1) as f64
            };
            let lg = y.league_year.date;
            let mut pay: Vec<f64> = all.iter().filter_map(|m| m.signed.map(|s| s.1 * 100.0)).collect();
            pay.sort_by(|a, b| b.same_cmp(a));
            let q = |x: f64| pay.get((pay.len() as f64 * x) as usize).copied().unwrap_or(0.0);
            println!(
                "  signed, {name} ({} men): week {:.0}, two {:.0}, draft {:.0}, 1 June {:.0}, opening day {:.0}; pay in % of the cap, top tenth {:.1}, quarter {:.1}, half {:.1}, three quarters {:.1}",
                all.len(),
                by(lg.add(7)),
                by(lg.add(14)),
                by(y.draft[0].date),
                by(afm_engine::calendar::Date::ymd(w.today.year(), 6, 1)),
                by(w.today),
                q(0.1),
                q(0.25),
                q(0.5),
                q(0.75)
            );
        }
        println!("springs of {}: in 100 regulars of each age ({:?})", season + 1, AGES);
        let whole: Vec<u32> = (0..6).map(|k| n.iter().filter(|x| x.0.0 == k).map(|x| x.1[0]).sum()).collect();
        let kinds: std::collections::BTreeSet<&String> = n.keys().map(|k| &k.1).collect();
        for h in kinds {
            let v: Vec<String> = (0..6)
                .map(|k| {
                    format!(
                        "{:4.0}",
                        100.0 * f64::from(n.get(&(k, h.clone())).map_or(0, |x| x[0])) / f64::from(whole[k].max(1))
                    )
                })
                .collect();
            println!("  {h:42} {}", v.join(" "));
        }
        println!("  men {whole:?} ({:.0} s)", t0.elapsed().as_secs_f64());
        if let Some(m) = w.market.years.iter().find(|m| m.year == w.year) {
            println!(
                "  re-signed {}, signed {}, extensions {}, cap cuts {}, plan cuts {}, tags {}",
                m.resigned, m.signed_new, m.extensions, m.cap_cuts, m.plan_cuts, m.tags
            );
        }
    }
}
