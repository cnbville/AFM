//! Scratch: every club's quarterback room on each draft morning, and what each arm does.
use afm_engine::positions::Position;
use afm_engine::world::World;
use afm_engine::world::folk::roster_call::{self, LevelMarks};
use afm_engine::world::pro::{Status, market};
use std::collections::BTreeMap;
use std::path::Path;

const ARMS: [(&str, &str); 7] = [
    ("base", ""),
    ("spot", "SPOT=1"),
    ("shown", "SHOWN=0.5"),
    ("gate", "A=0 B=2"),
    ("nocall", "NOCALL=1"),
    ("spot+shown", "SPOT=1 SHOWN=0.5"),
    ("all", "SPOT=1 SHOWN=0.5 A=0 B=2"),
];
const NIGHTS: u32 = 8;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read");
    let drafts: usize = a[2].parse().unwrap();
    w.options.engine_from = Some(2100);
    w.options.nfl_engine = true;
    let mut done = 0;
    while done < drafts {
        w.advance_day();
        if w.today == w.dates.draft[0].date {
            morning(&mut w);
            done += 1;
        }
    }
    // The quarterbacks' seasons.
    for p in &w.people {
        let Some(c) = p.pro.as_deref() else { continue };
        if p.player.position != Position::QB { continue; }
        for s in c.seasons.iter().filter(|s| s.year >= 2022 && s.stats.dropbacks > 0) {
            println!("SEASON {} {} {} {} {:.1}", p.player.id, s.year, s.team.map_or(-1, |t| t as i64), s.stats.dropbacks, s.stats.pass_epa);
        }
    }
}

fn morning(w: &mut World) {
    use afm_engine::career::set_knobs;
    let year = w.year;
    let q = Position::QB.index();
    afm_engine::world::growth::read_pros(w);
    println!("GROWTH {year} QB {}", afm_engine::world::growth::PROS.read().unwrap().iter().filter(|r| r.0.1 == q).map(|r| format!("{}:{:.1}/{:.1}", r.0.0, r.1[2], r.1[3])).collect::<Vec<_>>().join(" "));
    let t = afm_engine::world::growth::cached(w);
    println!("GROWTH {year} all {}", (22..40).map(|a| { let r = afm_engine::world::growth::at(&t, a, 2); format!("{a}:{:.1}/{:.1}", r[2], r[3]) }).collect::<Vec<_>>().join(" "));
    let seeds: Vec<u32> = (0..NIGHTS).map(|k| 7919 + 104_729 * k).collect();
    let mut took: Vec<Vec<f64>> = Vec::new();
    let mut calls: Vec<Vec<f64>> = Vec::new();
    let mut run = None;
    for (name, set) in ARMS {
        set_knobs(set);
        let (_, nights) = afm_engine::debug::draft_replays(w, &seeds);
        let r = w.draft_run.take().unwrap();
        let mut by: BTreeMap<String, [f64; 7]> = BTreeMap::new();
        for p in nights.iter().flatten() {
            by.entry(p.pos.to_string()).or_default()[p.round.clamp(1, 7) as usize - 1] += 1.0 / NIGHTS as f64;
        }
        for (k, v) in &by {
            println!("ARM {name} {year} {k} {}", v.map(|x| format!("{x:.2}")).join(" "));
        }
        let mut n: BTreeMap<String, (u32, f64)> = BTreeMap::new();
        for c in r.called.iter().filter(|c| c.starter) {
            let e = n.entry(c.pos.to_string()).or_default();
            e.0 += 1;
            e.1 += c.need;
        }
        println!("CALLS {name} {year} {}", n.iter().map(|(k, v)| format!("{k}:{}/{:.1}", v.0, v.1)).collect::<Vec<_>>().join(" "));
        took.push((0..w.nfl.len()).map(|t| nights.iter().flatten().filter(|x| x.club == t && x.pos == Position::QB && x.round == 1).count() as f64 / NIGHTS as f64).collect());
        calls.push((0..w.nfl.len()).map(|t| r.called.iter().filter(|c| c.club == t && c.pos == Position::QB && c.starter).map(|c| c.need).fold(0.0, f64::max)).collect());
        if run.is_none() { run = Some(r); }
    }
    set_knobs("");
    let run = run.unwrap();
    let marks = LevelMarks::nfl(w);
    println!("LINE {year} {:.1}", run.lines[q]);
    for t in 0..w.nfl.len() {
        // The man who threw most for the club last season.
        let main = w.people.iter().enumerate().filter(|(_, p)| p.player.position == Position::QB).filter_map(|(i, p)| {
            let s = p.pro.as_ref()?.seasons.iter().find(|s| s.year == year - 1 && s.team == Some(t))?;
            Some((s.stats.dropbacks, i))
        }).max();
        let first = run.board.iter().filter(|b| b.0 == t && b.1 == 1).count();
        println!("ROOM {year} {t} picks {first} fr {} chart {:.2} took {} call {}", run.franchise[t] as u8, run.need(&w.nfl[t], Position::QB),
            took.iter().map(|v| format!("{:.2}", v[t])).collect::<Vec<_>>().join("/"), calls.iter().map(|v| format!("{:.1}", v[t])).collect::<Vec<_>>().join("/"));
        let cs = roster_call::club_calls_at(w, t, Some(&marks));
        let mut men: Vec<usize> = w.nfl[t].depth[q].iter().filter_map(|m| m.id).map(|i| i as usize).collect();
        if let Some((_, i)) = main && !men.contains(&i) { men.push(i); }
        for i in men {
            let p = &w.people[i];
            let c = p.pro.as_ref().unwrap();
            let call = cs.iter().find(|c| c.i == i).map_or("-".into(), |c| format!("{:?}/{:?}/now{:.1}/last{:.1}/yrs{}/bar{:.1}/line{:.1}", c.job, c.mv, c.now, c.last, c.years, c.bar, c.line));
            println!("MAN {year} {t} {} main {} age {} here {} {:?} ovr {:.1} cons {:.1} play {} prod {:?} pb {} draft {:?} left {} {call}",
                p.player.id, (main.map(|m| m.1) == Some(i)) as u8, p.player.age, (c.team == Some(t)) as u8, c.status, p.player.overall(), market::consensus(w, i),
                afm_engine::world::qb_play(w, i).map_or("-".into(), |x| format!("{:.1}@{:.2}", x.0, x.1)),
                afm_engine::debug::production(w, i).map(|x| (x.0.round(), x.1.round())),
                c.seasons.iter().filter(|s| s.year >= year - 2 && (s.pro_bowl || s.all_pro > 0)).count(),
                c.draft.map(|d| (d.0, d.2)), c.contract.as_ref().map_or(0, |k| k.last_year() - year + 1));
        }
    }
    let _ = Status::Roster;
}
