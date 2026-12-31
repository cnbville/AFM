//! Where NFL starters go from one season to the next: every man with half his
//! side's snaps, followed from the eve of the Super Bowl to opening day: kept,
//! his deal up and signed elsewhere, cut, traded or retired, by his age, and
//! whether he had a deal for the next season (`docs/trials/gen2-starters-kept.md`,
//! with real starters beside it).
//! Usage: keep_check <world file> <open|standard|as-is> <springs> [rows.csv|-] [world file to write on the last Super Bowl's eve]
//! `as-is` keeps the rules of a world this tool wrote. NFL games are played on
//! the engine, the rest on the stand-in: 15 minutes a season on 4 cores.

use afm_engine::positions::Position;
use afm_engine::world::pro::Status;
use afm_engine::world::{Stage, World};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

/// A starter on the eve of the Super Bowl, and how he left his club.
struct Man {
    pos: Position,
    age: i32,
    team: usize,
    /// His deal ends with this season.
    up: bool,
    ovr: f64,
    row: String,
    how: &'static str,
}

/// Every man who played half his side's snaps for the club he is on.
fn start(w: &World) -> BTreeMap<u32, Man> {
    let side: f64 = w
        .people
        .iter()
        .filter_map(|p| p.pro.as_ref()?.seasons.last().filter(|s| s.year == w.year || s.year == w.year - 1))
        .map(|s| f64::from(s.snaps[0]))
        .sum::<f64>()
        / 11.0
        / 32.0;
    let mut out = BTreeMap::new();
    for p in w.people.iter().filter(|p| p.stage == Stage::Pro) {
        let Some(c) = p.pro.as_ref() else { continue };
        let (Some(t), Some(s)) = (c.team, c.seasons.last()) else { continue };
        if s.team != Some(t) || f64::from(s.snaps[0].max(s.snaps[1])) < 0.5 * side || s.year < w.today.year() - 1 {
            continue;
        }
        let ends = c.contract.as_ref().map_or(0, |k| k.last_year());
        let kind = c.contract.as_ref().map_or("none".into(), |k| format!("{:?}", k.kind));
        let m = Man {
            pos: p.player.position,
            age: s.year - p.born.year(),
            team: t,
            up: ends <= s.year,
            ovr: p.player.overall(),
            row: format!("{},{:?},{},{kind}", s.year, w.clubs[t].office.mode, ends - s.year),
            how: "",
        };
        out.insert(p.player.id, m);
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = afm_engine::save::open_world(Path::new(&a[1])).expect("read the world");
    if a[2] == "open" {
        afm_engine::debug::open_career(&mut w);
    }
    let springs: u32 = a[3].parse().expect("springs");
    let mut rows = a.get(4).filter(|f| *f != "-").map(|f| std::fs::File::create(f).expect("rows"));
    if let Some(f) = &mut rows {
        writeln!(f, "season,mode,years_left,deal,id,pos,age,rating,up,how,now").expect("rows");
    }
    w.options.engine_from = Some(2100);
    w.options.nfl_engine = true;
    let t0 = std::time::Instant::now();
    for k in 0..springs {
        while w.today != w.dates.super_bowl.add(-1) {
            w.advance_day();
        }
        if k + 1 == springs
            && let Some(f) = a.get(5)
        {
            afm_engine::save::write_world(&w, Path::new(f), "keep_check", "keep_check", None).expect("write it");
        }
        let mut men = start(&w);
        println!("{:?}: {} starters ({:.0} s)", w.today, men.len(), t0.elapsed().as_secs_f64());
        while w.today != w.dates.nfl_kickoff {
            let before = w.today < w.dates.league_year.date;
            w.advance_day();
            let at: BTreeMap<u32, usize> = w
                .people
                .iter()
                .enumerate()
                .filter(|x| men.contains_key(&x.1.player.id))
                .map(|(i, p)| (p.player.id, i))
                .collect();
            for (id, m) in men.iter_mut().filter(|x| x.1.how.is_empty()) {
                let p = at.get(id).map(|&i| &w.people[i]).filter(|p| p.stage == Stage::Pro);
                let team = p.and_then(|p| p.pro.as_ref()).and_then(|c| c.team);
                if team != Some(m.team) {
                    m.how = match (p.is_none(), team) {
                        (true, _) => "retired",
                        (_, Some(_)) => "traded",
                        _ if m.up => "expired",
                        _ if before => "cut before March",
                        _ if w.today < w.dates.cutdown.date.add(-1) => "cut in the spring",
                        _ => "cut at the cutdown",
                    };
                }
            }
        }
        let mut n: BTreeMap<(usize, String), u32> = BTreeMap::new();
        let mut whole = [0u32; 4];
        let bands = [(0, 26), (27, 29), (30, 32), (33, 60)];
        let at: BTreeMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
        for (id, m) in &men {
            let c = at.get(id).map(|&i| &w.people[i]).filter(|p| p.stage == Stage::Pro).and_then(|p| p.pro.as_ref());
            let now = match c.map(|c| (c.team, c.status)) {
                Some((Some(t), _)) if t == m.team => "here",
                Some((Some(_), _)) => "elsewhere",
                Some((_, Status::FreeAgent)) => "free",
                _ => "gone",
            };
            let how = if m.how.is_empty() { "stays" } else { m.how };
            let b = bands.iter().position(|x| (x.0..=x.1).contains(&m.age)).unwrap();
            whole[b] += 1;
            *n.entry((b, format!("{}, {how}, {now}", if m.up { "deal up" } else { "under contract" }))).or_default() +=
                1;
            if let Some(f) = &mut rows {
                writeln!(f, "{},{id},{},{},{:.1},{},{how},{now}", m.row, m.pos, m.age, m.ovr, m.up).unwrap();
            }
        }
        println!("of 100 starters aged to 26, 27-29, 30-32, 33 on: {whole:?} ({:.0} s)", t0.elapsed().as_secs_f64());
        let kinds: std::collections::BTreeSet<&String> = n.keys().map(|k| &k.1).collect();
        for h in kinds {
            let v: Vec<String> = (0..4)
                .map(|k| {
                    format!(
                        "{:5.1}",
                        100.0 * f64::from(*n.get(&(k, h.clone())).unwrap_or(&0)) / f64::from(whole[k].max(1))
                    )
                })
                .collect();
            println!("  {h:42} {}", v.join(" "));
        }
        if let Some(m) = w.market.years.iter().find(|m| m.year == w.year) {
            println!(
                "  re-signed {}, signed {}, extensions {} and {}, cap cuts {}, plan cuts {}, tags {}",
                m.resigned, m.signed_new, m.extensions, m.rookie_extensions, m.cap_cuts, m.plan_cuts, m.tags
            );
        }
    }
}
