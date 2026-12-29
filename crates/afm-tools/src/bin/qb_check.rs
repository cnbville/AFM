//! Quarterbacks and tackles through their pro careers, a row a man a season:
//!   qb_check <world file> <seasons to play on> <out.csv> [world file to write]
//! The rows hold the seasons already in the file too, so 0 seasons reads a
//! world's history in a minute. Each opening day played on prints the league's
//! starters and backups by position, and the end the points of each season, so
//! two runs show what a change did to the whole league.
use afm_engine::attributes::Attr;
use afm_engine::calendar::Date;
use afm_engine::league::depth_slots;
use afm_engine::player::{Level, Player};
use afm_engine::positions::Position;
use afm_engine::world::World;
use afm_engine::world::pro::ProCareer;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// What he was on 5 September of a season: his age by date, overall,
/// potential, place on the chart, club and every QB rating.
type Opened = HashMap<(i32, u32), String>;

fn opened(w: &World, o: &mut Opened) {
    for (i, p) in w.people.iter().enumerate() {
        let Some(c) = p.pro.as_deref() else { continue };
        let q = &p.player;
        if !matches!(q.position, Position::QB | Position::OT) {
            continue;
        }
        let t = c.team.unwrap_or(usize::MAX);
        let depth = w.clubs.get(t).and_then(|x| x.depth.get(q.position.index())?.iter().position(|&j| j == i));
        let mut s = format!(
            "{:.2},{:.2},{},{t},{:?}",
            q.overall(),
            afm_engine::debug::potential(q),
            depth.map_or(-1, |d| d as i64),
            c.status
        )
        .replace(',', ";");
        for k in Attr::ALL {
            s += &format!(";{:.1}", q.attributes.get(k));
        }
        o.insert((w.year, q.id), s);
    }
}

/// The clubs' starters at each position on opening day, and the men behind
/// them, by overall: what a change to one position does to the rest.
fn lines(w: &World) {
    let mut s = format!("Starters {}:", w.year);
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        let n = depth_slots(pos).starters;
        let (mut first, mut rest) = (Vec::new(), Vec::new());
        for c in &w.clubs {
            for (k, &i) in c.depth[pos.index()].iter().enumerate() {
                if k < n { &mut first } else { &mut rest }.push(w.people[i].player.overall());
            }
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        s += &format!(" {pos} {:.2}/{:.2}", mean(&first), mean(&rest));
    }
    println!("{s}");
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read the world");
    let seasons: i32 = a[2].parse().expect("seasons");
    w.options.engine_from = Some(2100);
    w.options.nfl_engine = true;
    let mut o = Opened::new();
    let first = w.today.year();
    if seasons > 0 {
        let end = Date::ymd(first + seasons, 2, 20);
        while w.today < end {
            w.advance_day();
            if (w.today.month(), w.today.day()) == (9, 5) {
                opened(&w, &mut o);
                lines(&w);
                eprintln!("{}", w.today);
            }
        }
    }
    for year in first..w.today.year() {
        let x: Vec<_> = w.nfl_units.iter().filter(|x| x.0 == year).collect();
        let (games, points) = x.iter().fold((0, 0), |a, x| (a.0 + x.2 as u32, a.1 + x.3 as u32));
        if games > 0 {
            println!("Points a team game {year}: {:.2}", points as f64 / games as f64);
        }
    }
    let mut f = BufWriter::new(File::create(&a[3]).expect("the csv"));
    writeln!(
        f,
        "id,name,pos,born,entry,round,pick,club,year,team,games,starts,field_starts,snaps,weeks,dropbacks,epa,start_ovr,end_ovr,open"
    )
    .unwrap();
    let mut row = |name: &str, born: i32, left: Option<i32>, q: &Player, c: &ProCareer| {
        if !matches!(q.position, Position::QB | Position::OT) {
            return;
        }
        let (d, round, pick, club) =
            c.draft.map_or((left.unwrap_or(c.first_year), 0, 0, -1), |d| (d.0, d.1, d.2, d.3 as i64));
        // His pro seasons in the growth record, last one last: the world
        // keeps a row a year there and one here.
        let rows: Vec<_> = q.history.iter().filter(|r| r.level == Level::NFL).collect();
        for s in &c.seasons {
            let r = rows.iter().find(|r| (r.age as i32) - (s.year - born) == 1 || (r.age as i32) == s.year - born);
            writeln!(
                f,
                "{},{},{},{born},{d},{round},{pick},{club},{},{},{},{},{},{},{},{},{:.2},{:.2},{:.2},{}",
                q.id,
                name.replace(',', " "),
                q.position,
                s.year,
                s.team.map_or(-1, |t| t as i64),
                s.games,
                s.starts,
                s.field_starts.map_or(-1, |n| n as i64),
                s.snaps[0],
                s.full_pay_weeks,
                s.stats.dropbacks,
                s.stats.pass_epa,
                r.map_or(0.0, |r| r.overall_start),
                r.map_or(0.0, |r| r.overall),
                o.get(&(s.year, q.id)).map_or("", |x| x.as_str())
            )
            .unwrap();
        }
    };
    let mut seen = std::collections::HashSet::new();
    for p in &w.people {
        if let Some(c) = p.pro.as_deref() {
            seen.insert(p.player.id);
            row(&p.name, p.born.year(), None, &p.player, c);
        }
    }
    for a in &w.alumni {
        if let (Some(c), Some(k)) = (a.pro.as_deref(), a.player.as_ref())
            && seen.insert(k.id)
        {
            let k = k.get();
            row(&a.name, a.born.year(), Some(a.year), &k, c);
        }
    }
    f.flush().unwrap();
    if let Some(out) = a.get(4) {
        afm_engine::save::write_world(&w, Path::new(out), "qb", "qb_check", None).expect("write");
    }
}
