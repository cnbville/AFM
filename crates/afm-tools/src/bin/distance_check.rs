//! How interest falls with the miles from home (recruit weights lane RW4,
//! `docs/design/recruit-weights.md`): a world played on, stand-in games, then
//! where each signee and each transfer lived and the school he went to, as
//! rows that `tools/national/distance.py` sets beside real
//! (`data/real-world/distance_pull.json`).
//!
//! `distance_check <world file> <last day YYYY-MM-DD> <out folder>`
//!
//! From 1 January to 15 February of the next year a full-size world plays a
//! whole class and the winter window after it: about 20 minutes on 4 cores.
//! A last day the world has reached reads it as it stands. A world with a
//! short history reads its first classes far too local: judge one that has
//! played at least a year on the code you measure.

use afm_engine::calendar::{Date, date_text};
use afm_engine::world::data::Division;
use afm_engine::world::{World, geo};
use std::collections::HashMap;
use std::io::{BufWriter, Write};
use std::path::Path;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Where a boy of this high school lives: its town, or his state's center.
fn town(w: &World, hs: usize, state: usize) -> (f64, f64) {
    match w.high_schools.get(hs) {
        Some(h) => geo::place(h.state, &h.town),
        None => {
            let (_, lat, lon) = geo::STATE_CENTERS[state.min(50)];
            (lat, lon)
        }
    }
}

fn main() -> std::io::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let [_, world, until, out] = &a[..] else {
        eprintln!("distance_check <world file> <last day YYYY-MM-DD> <out folder>");
        std::process::exit(2);
    };
    let mut w = afm_engine::save::open_world(Path::new(world)).expect("a world file");
    w.options.engine_from = Some(2100);
    afm_engine::debug::hs_stand_in(&mut w);
    let q: Vec<i32> = until.split('-').map(|x| x.parse().expect("a day as YYYY-MM-DD")).collect();
    let end = Date::ymd(q[0], q[1] as u32, q[2] as u32);
    let from = w.year;
    let clock = std::time::Instant::now();
    let mut days = 0;
    while w.today < end {
        w.advance_day();
        days += 1;
        if days % 30 == 0 {
            eprintln!("{} after {:.0} s", date_text(w.today), clock.elapsed().as_secs_f64());
        }
    }
    std::fs::create_dir_all(out)?;
    let file = |name: &str| std::fs::File::create(Path::new(out).join(name)).map(BufWriter::new);

    let mut f = file("programs.csv")?;
    writeln!(f, "id,name,division,power,state,lat,lon")?;
    for p in &w.programs {
        let (lat, lon) = geo::campus(p.state, &p.city);
        let (power, state) = (u8::from(p.power_conference(w.year)), &w.states[p.state].code);
        writeln!(f, "{},{},{:?},{power},{state},{lat:.4},{lon:.4}", p.id, p.real_name.replace(',', ""), p.division)?;
    }
    let mut f = file("signees.csv")?;
    writeln!(f, "class,id,stars,home,lat,lon,program,walk_on,juco")?;
    for p in w.people.iter().filter(|p| (from - 4..=w.year + 1).contains(&p.class_of)) {
        let signed = p.cal.signed.map(|s| (s.program, s.walk_on));
        let Some((j, walk_on)) = signed.or_else(|| p.path.first().map(|&j| (j, p.walk_on))) else { continue };
        if !matches!(w.programs[j].division, Division::FBS | Division::FCS) {
            continue;
        }
        let (lat, lon) = town(&w, p.hs, p.home_state);
        let home = &w.states[p.home_state].code;
        let (walk_on, juco) = (u8::from(walk_on), u8::from(p.juco));
        writeln!(f, "{},{},{},{home},{lat:.4},{lon:.4},{j},{walk_on},{juco}", p.class_of, p.player.id, p.stars)?;
    }
    let by: HashMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    let mut f = file("moves.csv")?;
    writeln!(f, "year,id,stars,home,lat,lon,from,to,walk_on")?;
    for r in &w.recruiting_log.portal {
        let (Some(&i), Some(to)) = (by.get(&r.id), r.to_program) else { continue };
        let p = &w.people[i];
        let (lat, lon) = town(&w, p.hs, p.home_state);
        let (home, from, walk_on) = (&w.states[p.home_state].code, r.from_program, u8::from(p.walk_on));
        writeln!(f, "{},{},{},{home},{lat:.4},{lon:.4},{from},{to},{walk_on}", r.year, r.id, p.stars)?;
    }
    eprintln!("{} after {:.0} s, rows in {out}", date_text(w.today), clock.elapsed().as_secs_f64());
    Ok(())
}
