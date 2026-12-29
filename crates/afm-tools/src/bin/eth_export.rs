// SCRATCH (never merged): every college and NFL player, for the race checks.
use afm_engine::world::{Stage, World, WorldOptions};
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
    let mut f = std::io::BufWriter::new(std::fs::File::create(&a[5]).unwrap());
    writeln!(
        f,
        "level,team,tstate,pos,eth,home,state,z,born,knack,class,age,stars,camp,walk,transfers,hs,starter,hist,name"
    )
    .unwrap();
    let mut put = |level: String, team: String, ts: usize, i: usize, name: &str| {
        let q = &w.people[i];
        let hist: Vec<String> = q.player.position_history.iter().map(|h| format!("{}:{}", h.0, h.1.index())).collect();
        let pos = q.player.position.index();
        writeln!(
            f,
            "{level},{team},{ts},{pos},{},{},{},0,{pos},0,{},{},{},{},{},{},{},{:.1},{},{name}",
            q.ethnicity as u8,
            q.home_state,
            q.home_state,
            q.class_of,
            q.player.age,
            q.stars,
            q.camp_stars,
            q.walk_on as u8,
            q.transfers,
            q.hs,
            q.player.overall(),
            hist.join("|"),
        )
        .unwrap();
    };
    for p in &w.programs {
        for &i in &p.roster {
            put(format!("{:?}", p.division), p.id.to_string(), p.state, i, &p.real_name.replace(',', " "));
        }
    }
    for (i, q) in w.people.iter().enumerate() {
        if q.stage == Stage::Pro
            && let Some(t) = q.pro.as_ref().and_then(|c| c.team)
        {
            put("NFL".into(), format!("n{t:?}"), 0, i, "");
        }
    }
    eprintln!("written {:.0}s", t.elapsed().as_secs_f64());
}
