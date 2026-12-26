//! How bodies age over whole careers, one row a man a season:
//!   age_check class <class size> <classes> <standard|open> <out.csv>
//!     national classes grown from 14 to the end of their pro careers, a
//!     minute or two for eight classes of 250,000;
//!   age_check world <world file> <seasons> <standard|open> <out.csv> [world file to write]
//!     a world played on, the NFL's games on the engine and every college and
//!     high school game on the stand-in, with each pro's ratings as the
//!     season opened and his season line after its last game. About ten
//!     minutes a season on a full-size world.
//! `data/real-world/scripts/nfl_ageing.py read <out.csv>` sets the rows
//! beside real careers (`data/real-world/nfl_ageing.json`).

use afm_engine::attributes::Attr;
use afm_engine::calendar::{Date, Weekday};
use afm_engine::career::{CohortOptions, watch_cohort};
use afm_engine::player::{Level, Player};
use afm_engine::world::{Stage, World};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

fn ratings(p: &Player) -> String {
    let mut s = format!(
        "{},{},{:.2},{:.3},{:.2},{:.1}",
        p.position,
        p.age,
        p.overall(),
        p.longevity,
        p.wear,
        p.body.weight
    );
    for k in Attr::ALL {
        s += &format!(",{:.2}", p.attributes.get(k));
    }
    s
}

fn head(f: &mut BufWriter<File>, more: &str) {
    write!(f, "id,pos,age,overall,longevity,wear,lbs").unwrap();
    for k in Attr::ALL {
        write!(f, ",{k:?}").unwrap();
    }
    writeln!(f, ",{more}").unwrap();
}

fn class(a: &[String]) {
    let size: usize = a[1].parse().expect("class size");
    let classes: usize = a[2].parse().expect("classes");
    let mut f = BufWriter::new(File::create(&a[4]).expect("the csv"));
    head(&mut f, "seasons,role");
    for s in 0..classes {
        let mut o = CohortOptions::new(size, format!("age-{s}"));
        if a[3] == "open" {
            o = o.open();
        }
        watch_cohort(o, &mut |l| {
            if l.level == Level::NFL {
                let id = s * 1_000_000 + l.player.id as usize;
                writeln!(f, "{id},{},{},{:?}", ratings(l.player), l.seasons, l.role).unwrap();
            }
        });
    }
}

/// The NFL's days on the engine: the preseason's, and in season every day
/// but the ones college and high school play on.
fn nfl_day(w: &World) -> bool {
    let (y, d) = (&w.dates, w.today);
    if d < y.cutdown.date {
        return y.preseason.iter().any(|&x| d == x || d.add(1) == x);
    }
    d >= y.nfl_weeks[0].add(-5)
        && (!matches!(d.weekday(), Weekday::Fri | Weekday::Sat) || d.month() == 12 && d.day() > 14)
}

fn world(a: &[String]) {
    let t0 = Instant::now();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read the world");
    let seasons: i32 = a[2].parse().expect("seasons");
    if a[3] == "open" {
        afm_engine::debug::open_career(&mut w);
    }
    w.options.hs_engine_years = None;
    println!("read by {:.0} s, {:?}, {}", t0.elapsed().as_secs_f64(), w.today, a[3]);
    let mut f = BufWriter::new(File::create(&a[4]).expect("the csv"));
    head(&mut f, "year,games,starts,snaps_off,snaps_def,rush,rush_yds,yaco,missed,targets,rec,rec_yds,club,rookie");
    let first = w.today.year();
    for year in first..first + seasons {
        let mut opened: BTreeMap<u32, String> = BTreeMap::new();
        let end = Date::ymd(year + 1, 1, 12);
        while w.today < end {
            w.options.engine_from = if nfl_day(&w) { None } else { Some(2100) };
            w.advance_day();
            if (w.today.month(), w.today.day()) == (9, 5) {
                for p in w.people.iter().filter(|p| p.stage == Stage::Pro) {
                    opened.insert(p.player.id, ratings(&p.player));
                }
                levels(&w, year);
            }
        }
        let (mut points, mut clubs) = (0.0, 0.0);
        for p in w.people.iter() {
            let Some(c) = p.pro.as_ref() else { continue };
            let (Some(s), Some(r)) = (c.seasons.iter().find(|s| s.year == year), opened.get(&p.player.id)) else {
                continue;
            };
            if s.games + s.ps_weeks + s.ir_weeks == 0 {
                continue;
            }
            let l = &s.stats;
            points += 7.0 * (l.pass_td + l.rush_td) as f64;
            clubs += l.rush_yds;
            writeln!(
                f,
                "{},{r},{year},{},{},{},{},{},{:.0},{:.0},{},{},{},{:.0},{},{}",
                p.player.id,
                s.games,
                s.starts,
                s.snaps[0],
                s.snaps[1],
                l.rush,
                l.rush_yds,
                l.yaco,
                l.forced_missed,
                l.targets,
                l.rec,
                l.rec_yds,
                s.team.map_or(-1, |t| t as i64),
                c.first_year
            )
            .unwrap();
        }
        f.flush().unwrap();
        let games = 2.0 * 272.0;
        println!(
            "{year}: {:.1} touchdown points and {:.0} rushing yards a team game, by {:.0} s",
            points / games,
            clubs / games,
            t0.elapsed().as_secs_f64()
        );
    }
    if let Some(out) = a.get(5) {
        afm_engine::save::write_world(&w, Path::new(out), "After the seasons", "age_check", None).expect("write");
    }
}

/// How good each level's men are as the season opens: its best, the usual
/// starter's place and the middle.
fn levels(w: &World, year: i32) {
    let mut by: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for p in &w.people {
        let level = match p.stage {
            Stage::Pro if p.pro.as_ref().is_some_and(|c| c.team.is_some()) => "NFL".to_string(),
            Stage::College => match p.college {
                Some(c) => format!("{:?}", w.programs[c].division),
                None => continue,
            },
            _ => continue,
        };
        by.entry(level).or_default().push(p.player.overall());
    }
    for (level, mut v) in by {
        v.sort_by(|a, b| b.total_cmp(a));
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        println!(
            "  {year} {level}: {} men, mean {mean:.2}, top tenth {:.2}, middle {:.2}",
            v.len(),
            v[v.len() / 10],
            v[v.len() / 2]
        );
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("class") => class(&a),
        Some("world") => world(&a),
        _ => eprintln!("age_check class <size> <classes> <standard|open> <out.csv> | world <file> <seasons> <standard|open> <out.csv> [out world]"),
    }
}
