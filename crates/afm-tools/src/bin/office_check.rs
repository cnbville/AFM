//! Scratch measure for the front office gap read (research only, never
//! merged): reads a world file, writes its pro careers, contracts, clubs,
//! trades and market years as TSV, then plays it on day by day and writes
//! every pro's moves, notes and dated snapshots.
//! Usage: office_check <world> <days> <out dir> [stand]
use afm_engine::positions::Position;
use afm_engine::world::pro::{self, Status, market, money};
use afm_engine::world::{Stage, World};
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

type Out = std::io::BufWriter<std::fs::File>;

fn file(dir: &str, name: &str) -> Out {
    std::io::BufWriter::new(std::fs::File::create(format!("{dir}/{name}.tsv")).unwrap())
}

fn day(d: afm_engine::calendar::Date) -> String {
    format!("{}-{:02}-{:02}", d.year(), d.month(), d.day())
}

fn career(o: &mut Out, id: u32, pos: Position, ovr: f64, c: &pro::ProCareer, age: i32, retired: bool) {
    let d = c.draft.map_or("0\t0\t0\t-1".into(), |d| format!("{}\t{}\t{}\t{}", d.0, d.1, d.2, d.3));
    for s in &c.seasons {
        writeln!(
            o,
            "{id}\t{pos}\t{ovr:.1}\t{age}\t{}\t{d}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.5}\t{}\t{}\t{}",
            retired as u8,
            c.first_year,
            s.year,
            s.team.map_or(-1, |t| t as i32),
            s.games,
            s.starts,
            s.snaps[0] + s.snaps[1],
            s.ps_weeks,
            s.ir_weeks,
            s.pay / money::price_cap(s.year),
            s.pro_bowl as u8,
            s.all_pro,
            c.tags,
        )
        .unwrap();
    }
}

fn snapshot(w: &World, o: &mut Out, cl: &mut Out, tag: &str) {
    let y = w.year;
    let cap = money::price_cap(y);
    let mut rank: HashMap<usize, usize> = HashMap::new();
    for c in &w.clubs {
        for l in &c.depth {
            for (k, &i) in l.iter().enumerate() {
                rank.insert(i, k + 1);
            }
        }
    }
    for (i, p) in w.people.iter().enumerate() {
        if p.stage != Stage::Pro {
            continue;
        }
        let Some(c) = p.pro.as_ref() else { continue };
        let k = c.contract.as_ref();
        let last = c.seasons.iter().rev().find(|s| s.year < y || w.today > w.dates.super_bowl);
        let cons = market::consensus(w, i);
        let mg = market::market_grade(w, p.player.position, cons);
        let mp = market::market_price(w, p.player.position, mg, c.credited, p.player.age) / cap;
        writeln!(
            o,
            "{tag}\t{}\t{}\t{}\t{}\t{:.1}\t{cons:.1}\t{mg:.1}\t{mp:.5}\t{:?}\t{}\t{}\t{}\t{}\t{:.5}\t{}\t{:.3}\t{}\t{:.5}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{}\t{:?}\t{}\t{}\t{:.2}\t{}",
            day(w.today),
            p.player.id,
            p.player.position,
            p.player.age,
            p.player.overall(),
            c.status,
            c.team.map_or(-1, |t| t as i32),
            rank.get(&i).copied().unwrap_or(0),
            k.map_or("-".into(), |k| format!("{:?}", k.kind)),
            k.map_or(0, |k| k.signed),
            k.map_or(0.0, |k| k.apy() / money::price_cap(k.signed)),
            k.map_or(0, |k| k.real_years()),
            k.map_or(0.0, |k| k.guaranteed() / k.total().max(1.0)),
            k.map_or(0, |k| k.last_year()),
            k.map_or(0.0, |k| k.cap_hit(y) / cap),
            k.map_or(0, |k| k.years.iter().filter(|x| x.void).count()),
            k.is_some_and(|k| k.no_trade) as u8,
            c.accrued,
            c.draft.map_or("0:0".into(), |d| format!("{}:{}", d.0, d.2)),
            c.draft.map_or(-1, |d| d.3 as i32),
            c.tags,
            c.out_weeks,
            c.sharpness,
            c.wants_out as u8,
            c.hold,
            last.map_or(0, |s| s.starts),
            last.map_or(0, |s| s.games),
            c.trust,
            c.weeks_unsigned,
        )
        .unwrap();
    }
    for (t, c) in w.clubs.iter().enumerate() {
        let of = &c.office;
        let g = &of.gm;
        let s = w.nfl_seasons.iter().rev().find(|s| s.team == t);
        let picks = {
            let b = &w.market.picks;
            let first = if w.today < w.dates.draft[0].date { y } else { y + 1 };
            (first..first + 3)
                .map(|yy| {
                    (1..=7)
                        .map(|r| (0..w.clubs.len()).filter(|&o| b.owner_of(yy, r, o) == t).count().to_string())
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join(",")
        };
        let need = Position::ALL
            .iter()
            .map(|&p| format!("{p}:{:.1}", afm_engine::career::need(&w.nfl[t], p)))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(
            cl,
            "{tag}\t{}\t{t}\t{}\t{:?}\t{}\t{:?}\t{}\t{:.1}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.2}\t{}\t{}\t{picks}\t{need}\t{}",
            day(w.today),
            w.nfl[t].name,
            of.mode,
            of.why,
            of.power,
            g.since,
            g.skill,
            g.early_extensions,
            g.restructures,
            of.owner.trust,
            of.owner.meddling,
            of.fans,
            g.classic_chart as u8,
            g.pays_backs as u8,
            pro::space(w, t, y) / cap,
            pro::cap_room(w, t, y) / cap,
            c.dead_in(y) / cap,
            c.dead_in(y + 1) / cap,
            c.carryover / cap,
            w.nfl[t].strength(),
            s.map_or(0, |s| s.wins),
            s.map_or(0, |s| s.losses),
            c.roster.len(),
        )
        .unwrap();
    }
}

#[derive(Clone, PartialEq)]
struct Was {
    team: Option<usize>,
    status: Status,
    deal: String,
    notes: usize,
}

fn deal(c: &pro::ProCareer) -> String {
    c.contract.as_ref().map_or("-".into(), |k| {
        format!(
            "{:?}|{}|{}|{:.5}|{:.3}|{}",
            k.kind,
            k.signed,
            k.real_years(),
            k.apy() / money::price_cap(k.signed),
            k.guaranteed() / k.total().max(1.0),
            k.last_year()
        )
    })
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = std::time::Instant::now();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read");
    eprintln!("read in {:.0} s, {}, engine from {:?}", t0.elapsed().as_secs_f64(), day(w.today), w.options.engine_from);
    if a.get(4).is_some_and(|x| x == "stand") {
        w.options.engine_from = Some(2100);
    }
    let days: u32 = a[2].parse().unwrap();
    let dir = &a[3];
    std::fs::create_dir_all(dir).unwrap();
    let mut o = file(dir, "careers");
    for p in &w.people {
        if p.stage == Stage::Pro
            && let Some(c) = p.pro.as_ref()
        {
            career(&mut o, p.player.id, p.player.position, p.player.overall(), c, p.player.age as i32, false);
        }
    }
    for (k, x) in w.alumni.iter().enumerate() {
        if let Some(c) = x.pro.as_ref() {
            career(&mut o, 1_000_000_000 + k as u32, x.position, x.overall, c, x.born.year(), true);
        }
    }
    drop(o);
    let mut o = file(dir, "years");
    for m in &w.market.years {
        writeln!(o, "{m:?}").unwrap();
    }
    drop(o);
    let mut o = file(dir, "nfl_seasons");
    for s in &w.nfl_seasons {
        writeln!(o, "{}\t{}\t{}\t{}", s.year, s.team, s.wins, s.losses).unwrap();
    }
    drop(o);
    let mut sn = file(dir, "snap");
    let mut cl = file(dir, "clubs");
    let mut ev = file(dir, "events");
    snapshot(&w, &mut sn, &mut cl, "start");
    let mut was: HashMap<u32, Was> = HashMap::new();
    let read = |w: &World| -> HashMap<u32, Was> {
        w.people
            .iter()
            .filter(|p| p.stage == Stage::Pro)
            .filter_map(|p| {
                let c = p.pro.as_ref()?;
                Some((p.player.id, Was { team: c.team, status: c.status, deal: deal(c), notes: p.notes.len() }))
            })
            .collect()
    };
    was.extend(read(&w));
    for d in 0..days {
        let y = w.dates.clone();
        let t = w.today;
        // The mornings before and after the calls.
        let tag = if t == y.nfl_kickoff {
            "kickoff"
        } else if t == y.trade_deadline.date.add(1) {
            "deadline"
        } else if t == y.super_bowl.add(1) {
            "after_sb"
        } else if t == y.tag_window_open {
            "tagopen"
        } else if t == y.league_year.date {
            "leagueyear"
        } else if t == y.league_year.date.add(1) {
            "leagueyear1"
        } else if t == y.league_year.date.add(14) {
            "leagueyear14"
        } else if t == y.draft[0].date {
            "draft"
        } else if t == y.draft[2].date.add(4) {
            "afterdraft"
        } else if t == y.veterans_report {
            "report"
        } else if t == y.cutdown.date {
            "cutdown"
        } else if t == y.cutdown.date.add(2) {
            "aftercut"
        } else {
            ""
        };
        if !tag.is_empty() {
            snapshot(&w, &mut sn, &mut cl, &format!("{tag}{}", w.year));
        }
        w.advance_day();
        let now = read(&w);
        for (i, p) in w.people.iter().enumerate() {
            let id = p.player.id;
            let Some(n) = now.get(&id) else { continue };
            let old = was.get(&id);
            if old == Some(n) {
                continue;
            }
            let from = old.map_or("new".to_string(), |x| {
                format!("{}\t{:?}\t{}", x.team.map_or(-1, |t| t as i32), x.status, x.deal)
            });
            let from = if from == "new" { "-9\tNew\t-".to_string() } else { from };
            let k = old.map_or(p.notes.len().saturating_sub(1), |x| x.notes.min(p.notes.len()));
            writeln!(
                ev,
                "{}\t{}\t{id}\t{}\t{}\t{}\t{:.1}\t{:.1}\t{from}\t{}\t{:?}\t{}\t{}",
                day(t),
                w.year,
                p.name,
                p.player.position,
                p.player.age,
                p.player.overall(),
                market::consensus(&w, i),
                n.team.map_or(-1, |t| t as i32),
                n.status,
                n.deal,
                p.notes[k..].join(" // ").replace(['\t', '\n'], " "),
            )
            .unwrap();
        }
        for p in w.people.iter().filter(|p| p.stage != Stage::Pro && was.contains_key(&p.player.id)) {
            writeln!(
                ev,
                "{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t0\t-9\tOut\t-\t-9\tOut\t-\t{}",
                day(t),
                w.year,
                p.player.id,
                p.name,
                p.player.position,
                p.player.age,
                p.player.overall(),
                p.notes.last().map_or(String::new(), |x| x.replace(['\t', '\n'], " "))
            )
            .unwrap();
        }
        was = now;
        if d % 30 == 29 {
            eprintln!("day {} {} {:.0} s", d + 1, day(w.today), t0.elapsed().as_secs_f64());
            ev.flush().unwrap();
            sn.flush().unwrap();
            cl.flush().unwrap();
        }
    }
    let mut o = file(dir, "trades");
    for x in &w.market.picks.trades {
        writeln!(o, "{}\t{}\t{}\t{}\t{:?}\t{}", day(x.date), x.buyer, x.seller, x.player, x.picks, x.text).unwrap();
    }
    let mut o = file(dir, "years_end");
    for m in &w.market.years {
        writeln!(o, "{m:?}").unwrap();
    }
    let mut o = file(dir, "nfl_seasons");
    for s in &w.nfl_seasons {
        writeln!(o, "{}\t{}\t{}\t{}", s.year, s.team, s.wins, s.losses).unwrap();
    }
    eprintln!("done {:.0} s", t0.elapsed().as_secs_f64());
}
