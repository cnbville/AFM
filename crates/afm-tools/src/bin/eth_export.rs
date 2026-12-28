// SCRATCH (never merged): every college and NFL player with his race draw's inputs.
use afm_engine::world::{Stage, World, WorldOptions, ethnicity::SCRATCH};
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = std::time::Instant::now();
    let mut o = WorldOptions {
        seed: a[1].parse().unwrap(),
        history_years: a[2].parse().unwrap(),
        engine_from: Some(a[4].parse().unwrap()),
        ..Default::default()
    };
    o.scale = a[3].parse().unwrap();
    let w = World::new(o);
    eprintln!("built in {:.0}s, people {}", t.elapsed().as_secs_f64(), w.people.len());
    let draw: std::collections::HashMap<u32, _> = SCRATCH.lock().unwrap().iter().map(|r| (r.0, *r)).collect();
    let mut f = std::io::BufWriter::new(std::fs::File::create(&a[5]).unwrap());
    writeln!(f, "level,team,tstate,pos,eth,home,state,z,born,knack,class,age,stars,camp,walk,transfers,hs,starter,hist,f0,f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f11,f12,f13").unwrap();
    let mut put = |level: String, team: String, ts: usize, i: usize| {
        let q = &w.people[i];
        let hist: Vec<String> =
            q.player.position_history.iter().map(|h| format!("{}:{}", h.0, h.1.index())).collect();
        let (st, z, born, knack, fits) = match draw.get(&q.player.id) {
            Some(r) => (r.1 as i32, r.2, r.3 as i32, r.4, r.5),
            None => (-1, 0.0, -1, false, [0.0; 14]),
        };
        writeln!(
            f,
            "{level},{team},{ts},{},{},{},{st},{z:.3},{born},{},{},{},{},{},{},{},{},{:.1},{},{}",
            q.player.position.index(),
            q.ethnicity as u8,
            q.home_state,
            knack as u8,
            q.class_of,
            q.player.age,
            q.stars,
            q.camp_stars,
            q.walk_on as u8,
            q.transfers,
            q.hs,
            q.player.overall(),
            hist.join("|"),
            fits.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(",")
        )
        .unwrap();
    };
    for p in &w.programs {
        for &i in &p.roster {
            put(format!("{:?}", p.division), p.id.to_string(), p.state, i);
        }
    }
    for (i, q) in w.people.iter().enumerate() {
        if q.stage == Stage::Pro
            && let Some(t) = q.pro.as_ref().and_then(|c| c.team)
        {
            put("NFL".into(), format!("n{t:?}"), 0, i);
        }
    }
    eprintln!("written {:.0}s", t.elapsed().as_secs_f64());
}
