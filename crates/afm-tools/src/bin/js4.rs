// SCRATCH: where each class's four-stars start, and how far walk-ons come. js4 <seed> <last season>
use afm_engine::world::data::Division;
use afm_engine::world::{World, WorldOptions};
use std::collections::BTreeMap;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let last: i32 = a[2].parse().unwrap();
    let o =
        WorldOptions { seed: a[1].parse().unwrap(), history_years: 3, engine_from: Some(2025), ..Default::default() };
    let _ = World::new_stoppable(o, |w, secs| {
        let mut c: BTreeMap<i32, [u32; 7]> = Default::default();
        let mut walk = [[0u32; 2]; 2];
        for p in &w.people {
            if p.stars == 4
                && let Some(&f) = p.path.first()
            {
                let n = c.entry(p.class_of).or_default();
                n[0] += 1;
                n[match w.programs[f].division {
                    Division::JUCO => 1,
                    Division::FBS if p.walk_on => 2,
                    Division::FBS => 3,
                    Division::FCS if p.walk_on => 4,
                    Division::FCS => 5,
                    _ => 6,
                }] += 1;
            }
        }
        for p in &w.programs {
            let l = match p.division {
                Division::FBS => 0,
                Division::FCS => 1,
                _ => continue,
            };
            for &i in &p.roster {
                let q = &w.people[i];
                if q.walk_on && q.transfers == 0 {
                    walk[l][0] += 1;
                    walk[l][1] += (q.home_state == p.state) as u32;
                }
            }
        }
        println!(
            "{} {secs:.0}s walk-ons FBS {} in-state {:.3} FCS {} {:.3}",
            w.year,
            walk[0][0],
            walk[0][1] as f64 / walk[0][0].max(1) as f64,
            walk[1][0],
            walk[1][1] as f64 / walk[1][0].max(1) as f64
        );
        println!("   class: all juco fbs-walk fbs fcs-walk fcs other {c:?}");
        w.year < last
    });
}
