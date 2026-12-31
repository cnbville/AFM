//! How bodies age over whole careers, one row a man a season:
//!   age_check class <class size> <classes> <standard|open> <out.csv>
//!     national classes grown from 14 to the end of their pro careers, a
//!     minute or two for eight classes of 250,000;
//!   age_check world <world file> <seasons> <standard|open> <out.csv> [world file to write]
//!     a world played on, college and NFL games on the engine and every
//!     high school game on the stand-in, with each pro's ratings as the
//!     season opened and his season line after its last game. About half
//!     an hour a season on a full-size world.
//! `data/real-world/scripts/nfl_ageing.py read <out.csv>` sets the rows
//! beside real careers (`data/real-world/nfl_ageing.json`).

use afm_engine::attributes::Attr;
use afm_engine::body::Drills;
use afm_engine::calendar::Date;
use afm_engine::career::{CohortOptions, watch_cohort};
use afm_engine::lasting;
use afm_engine::player::{DevelopmentEvent, Level, Player, Trait};
use afm_engine::same::Same;
use afm_engine::world::{Stage, World};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

fn ratings(p: &Player) -> String {
    let mut s =
        format!("{},{},{:.2},{:.3},{:.2},{:.1}", p.position, p.age, p.overall(), p.longevity, p.wear, p.body.weight);
    let d = Drills::of(p).expected();
    // How he is built, how he looks after himself and what has happened to
    // his body, for who lasts (`nfl_longevity.py`).
    let hurt = |e| p.history.iter().filter(|h| h.events.has(e)).count();
    s += &format!(
        ",{:.1},{:.3},{:.1},{:.1},{:.2},{},{},{:.1},{},{},{},{},{:.2},{:.2}",
        p.body.height,
        d.forty,
        d.vertical,
        d.broad,
        d.cone,
        p.personality.work_ethic,
        p.personality.traits.get(Trait::Professionalism),
        p.injury_proneness,
        lasting::lost_seasons(p),
        hurt(DevelopmentEvent::MajorInjury),
        hurt(DevelopmentEvent::LostBurst),
        hurt(DevelopmentEvent::WeightGain),
        lasting::years(p),
        lasting::care(p)
    );
    for k in Attr::ALL {
        s += &format!(",{:.2}", p.attributes.get(k));
    }
    s
}

fn head(f: &mut BufWriter<File>, more: &str) {
    write!(
        f,
        "id,pos,age,overall,longevity,wear,lbs,inches,forty,vertical,broad,cone,ethic,pro,prone,lost,majors,lost_burst,gained,lasts,cared"
    ).unwrap();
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

fn world(a: &[String]) {
    let t0 = Instant::now();
    let mut w = afm_engine::save::open_world(Path::new(&a[1])).expect("read the world");
    let seasons: i32 = a[2].parse().expect("seasons");
    if a[3] == "open" {
        afm_engine::debug::open_career(&mut w);
    }
    // An Open career's draft reads college film, so college games play too.
    w.options.engine_from = None;
    w.options.hs_engine_years = Some(-1000_i32 as u32);
    println!("read by {:.0} s, {:?}, {}", t0.elapsed().as_secs_f64(), w.today, a[3]);
    let mut f = BufWriter::new(File::create(&a[4]).expect("the csv"));
    head(
        &mut f,
        "year,games,starts,snaps_off,snaps_def,rush,rush_yds,yaco,missed,targets,rec,rec_yds,club,rookie,age_on_day",
    );
    let first = w.today.year();
    for year in first..first + seasons {
        let mut opened: BTreeMap<u32, (String, u32)> = BTreeMap::new();
        let end = Date::ymd(year + 1, 1, 12);
        while w.today < end {
            w.advance_day();
            if (w.today.month(), w.today.day()) == (9, 5) {
                for p in w.people.iter().filter(|p| p.stage == Stage::Pro) {
                    opened.insert(p.player.id, (ratings(&p.player), p.age_on(w.today)));
                }
                levels(&w, year);
            }
        }
        let (mut points, mut clubs) = (0.0, 0.0);
        for p in w.people.iter() {
            let Some(c) = p.pro.as_ref() else { continue };
            let (Some(s), Some((r, born))) = (c.seasons.iter().find(|s| s.year == year), opened.get(&p.player.id))
            else {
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
                "{},{r},{year},{},{},{},{},{},{:.0},{:.0},{},{},{},{:.0},{},{},{born}",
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
        v.sort_by(|a, b| b.same_cmp(a));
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
        _ => eprintln!(
            "age_check class <size> <classes> <standard|open> <out.csv> | world <file> <seasons> <standard|open> <out.csv> [out world]"
        ),
    }
}
