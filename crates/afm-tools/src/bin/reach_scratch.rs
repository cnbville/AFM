//! SCRATCH (never merged). reach_scratch <world> <until YYYY-MM-DD> <out dir>
use afm_engine::calendar::Date;
use afm_engine::same::Same;
use afm_engine::world::data::Division;
use afm_engine::world::{World, geo};
use std::io::Write;
use std::path::Path;
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
fn town(w: &World, hs: usize, st: usize) -> (f64, f64) {
    match w.high_schools.get(hs) {
        Some(h) => geo::place(h.state, &h.town),
        None => {
            let (_, a, b) = geo::STATE_CENTERS[st.min(50)];
            (a, b)
        }
    }
}
fn list(v: &[usize]) -> String {
    v.iter().map(|j| j.to_string()).collect::<Vec<_>>().join(";")
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = match a[1].strip_prefix("new:") {
        Some(x) => {
            let v: Vec<f64> = x.split(':').map(|q| q.parse().unwrap()).collect();
            let mut o = afm_engine::world::WorldOptions {
                seed: v[0] as _,
                history_years: v[1] as _,
                engine_from: Some(2100),
                ..Default::default()
            };
            o.scale = v[2];
            World::new(o)
        }
        None => afm_engine::save::read_world(Path::new(&a[1])).expect("read the world"),
    };
    w.options.engine_from = Some(2100);
    afm_engine::debug::hs_stand_in(&mut w);
    let q: Vec<i32> = a[2].split('-').map(|x| x.parse().unwrap()).collect();
    let end = Date::ymd(q[0], q[1] as u32, q[2] as u32);
    let dir = Path::new(&a[3]);
    std::fs::create_dir_all(dir).unwrap();
    let t = std::time::Instant::now();
    let first = w.year;
    let mut n = 0;
    while w.today < end {
        w.advance_day();
        n += 1;
        if n % 30 == 0 {
            eprintln!("{} {:.0}s", afm_engine::calendar::date_text(w.today), t.elapsed().as_secs_f64());
        }
    }
    let mut f = std::io::BufWriter::new(std::fs::File::create(dir.join("prog.psv")).unwrap());
    writeln!(f, "id|name|div|power|state|lat|lon|prestige|rel").unwrap();
    for p in &w.programs {
        let (la, lo) = geo::campus(p.state, &p.city);
        writeln!(
            f,
            "{}|{}|{:?}|{}|{}|{la:.4}|{lo:.4}|{:.4}|{:.4}",
            p.id,
            p.real_name,
            p.division,
            p.power_conference(w.year) as u8,
            w.states[p.state].code,
            p.prestige,
            p.prestige_rel
        )
        .unwrap();
    }
    let mut f = std::io::BufWriter::new(std::fs::File::create(dir.join("signees.csv")).unwrap());
    writeln!(f, "class,id,stars,camp,pos,home,lat,lon,prog,walk,juco,close,stay,child,transfers,offers,early").unwrap();
    for p in &w.people {
        if p.class_of < first - 4 || p.class_of > w.year + 1 {
            continue;
        }
        let Some((j, walk)) =
            p.cal.signed.map(|x| (x.program, x.walk_on)).or_else(|| p.path.first().map(|&j| (j, p.walk_on)))
        else {
            continue;
        };
        if !matches!(w.programs[j].division, Division::FBS | Division::FCS) {
            continue;
        }
        let (la, lo) = town(&w, p.hs, p.home_state);
        let early: Vec<usize> = p.cal.early_offers.iter().map(|x| x.0).collect();
        writeln!(
            f,
            "{},{},{},{},{},{},{la:.4},{lo:.4},{j},{},{},{:.3},{:.3},{},{},{},{}",
            p.class_of,
            p.player.id,
            p.stars,
            p.camp_stars,
            p.player.position,
            w.states[p.home_state].code,
            walk as u8,
            p.juco as u8,
            p.family().decider_wants.close_to_home,
            p.stay_home,
            p.childhood_team.map_or(-1, |x| x as i32),
            p.transfers,
            list(&p.cal.offers),
            list(&early)
        )
        .unwrap();
    }
    let by: std::collections::HashMap<u32, usize> =
        w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    let mut f = std::io::BufWriter::new(std::fs::File::create(dir.join("moves.csv")).unwrap());
    writeln!(f, "year,id,stars,pos,home,lat,lon,fr,to,walk,overall,first,why").unwrap();
    for r in &w.recruiting_log.portal {
        let Some(&i) = by.get(&r.id) else { continue };
        let p = &w.people[i];
        let (la, lo) = town(&w, p.hs, p.home_state);
        writeln!(
            f,
            "{},{},{},{},{},{la:.4},{lo:.4},{},{},{},{:.1},{},{}",
            r.year,
            r.id,
            p.stars,
            p.player.position,
            w.states[p.home_state].code,
            r.from_program,
            r.to_program.map_or(-1, |x| x as i64),
            p.walk_on as u8,
            p.player.overall(),
            p.path.first().map_or(-1, |&x| x as i64),
            format!("{:?}", r.why).replace(',', ";")
        )
        .unwrap();
    }
    let _ = 1.0f64.same_exp();
    eprintln!("done {} {:.0}s", afm_engine::calendar::date_text(w.today), t.elapsed().as_secs_f64());
}
