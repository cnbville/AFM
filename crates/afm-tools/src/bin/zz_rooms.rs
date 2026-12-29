//! Scratch: what becomes of each club's passer between seasons.
use afm_engine::positions::Position;
use afm_engine::world::{World, WorldOptions};
use afm_engine::world::pro::market;
use std::collections::HashMap;
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let drafts: usize = a[2].parse().unwrap();
    let mut w = if a[1] == "new" {
        let w = World::new(WorldOptions { seed: 1009, scale: 0.02, history_years: 6, engine_from: Some(2100), ..Default::default() });
        if let Some(p) = a.get(3) { afm_engine::save::write_world(&w, Path::new(p), "zz", "", None).expect("write"); }
        w
    } else {
        afm_engine::save::read_world(Path::new(&a[1])).expect("read")
    };
    w.options.engine_from = Some(2100);
    w.options.nfl_engine = a.get(4).is_none_or(|s| s != "standin");
    let mut done = 0;
    let mut seen: HashMap<usize, usize> = HashMap::new();
    let mut mains: Vec<(usize, usize, u64)> = Vec::new();
    while done < drafts {
        w.advance_day();
        for i in 0..w.people.len() {
            if w.people[i].player.position != Position::QB || w.people[i].pro.is_none() { continue; }
            let n = w.people[i].notes.len();
            let was = seen.insert(i, n).unwrap_or(n);
            if n > was && market::qtr(&w, i) {
                for s in &w.people[i].notes[was..] { println!("N {} {} {s}", w.today, w.people[i].player.id); }
            }
        }
        // The regular passers when the season ends, and where they are on
        // draft morning and at kickoff.
        if w.today == w.dates.nfl_kickoff.add(140) {
            mains.clear();
            for t in 0..w.nfl.len() {
                let m = w.people.iter().enumerate().filter(|(_, p)| p.player.position == Position::QB).filter_map(|(i, p)| {
                    let s = p.pro.as_ref()?.seasons.iter().rev().take(2).find(|s| s.year >= w.year - 1 && s.team == Some(t))?;
                    Some((s.year, s.stats.dropbacks, i, s.stats.pass_epa))
                }).max_by_key(|x| (x.0, x.1));
                if let Some((y, n, i, e)) = m { mains.push((t, i, (y as u64) << 32 | n as u64)); println!("PASSER {} t{t} {} age{} ovr{:.1} drop{n} epa{e:.0} y{y}", w.today, w.people[i].player.id, w.people[i].player.age, w.people[i].player.overall()); }
            }
        }
        if w.today == w.dates.draft[0].date || w.today == w.dates.nfl_kickoff {
            let name = if w.today == w.dates.draft[0].date { done += 1; "DRAFT" } else { "KICKOFF" };
            for &(t, i, _) in &mains {
                let p = &w.people[i];
                let c = p.pro.as_ref().unwrap();
                println!("{name} {} t{t} {} age{} ovr{:.1} now{} {:?} {:?}", w.today, p.player.id, p.player.age, p.player.overall(), c.team.map_or(-1, |x| x as i64), c.status, p.stage);
            }
        }
    }
}
