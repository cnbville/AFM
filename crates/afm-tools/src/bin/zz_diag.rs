//! Scratch: who wants which quarterback on a draft morning.
use afm_engine::positions::Position;
use std::path::Path;
use std::collections::BTreeMap;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read");
    let n: u32 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(40);
    afm_engine::career::set_knobs(&std::env::var("AFM_Q").unwrap_or_default());
    let Some(last) = a.get(3).and_then(|x| x.parse::<i32>().ok()) else { return morning(&mut w, n) };
    // Played on with NFL games on the engine, a read on each draft morning.
    w.options.engine_from = Some(2100);
    w.options.nfl_engine = true;
    loop {
        w.advance_day();
        if w.today == w.dates.draft[0].date {
            morning(&mut w, n);
            if w.year >= last {
                return;
            }
        }
    }
}
const BEFORE: &str = "FIX=0 SPOT=0 SOON=99 OLD=31 SET=0";
const ARMS: [(&str, &str); 8] = [
    ("before", BEFORE),
    ("fix", "SPOT=0 SOON=99 OLD=31 SET=0"),
    ("fix+old", "SPOT=0 SOON=99 SET=0"),
    ("fix+old+set", "SPOT=0 SOON=99"),
    ("all", ""),
    ("all1/4", "A=1"),
    ("all1/3", "A=1 B=3"),
    ("all0", "A=1 MIN=0"),
];
fn morning(w: &mut afm_engine::world::World, n: u32) {
    let seeds: Vec<u32> = (0..n).map(|k| 7919 + 104_729 * k).collect();
    // Each club's best passer's place in the league, his age and whether he is a recent first-rounder.
    let best = |t: usize| w.nfl[t].depth[Position::QB.index()].iter().map(|m| (m.rating, m.age)).max_by(|a, b| a.0.total_cmp(&b.0));
    let mut order: Vec<(f64, u32, usize)> = (0..w.nfl.len()).filter_map(|t| best(t).map(|(r, a)| (r, a, t))).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    let year = w.year;
    let own: Vec<bool> = (0..w.clubs.len()).map(|t| w.clubs[t].roster.iter().any(|&i| w.people[i].player.position == Position::QB && w.people[i].pro.as_ref().and_then(|c| c.draft).is_some_and(|(y, r, _, c)| c == t && r == 1 && year - y <= 2))).collect();
    let pros: Vec<&afm_engine::world::Person> = w.clubs.iter().flat_map(|c| c.roster.iter()).map(|&i| &w.people[i]).collect();
    println!("STALE {year} pros {} declared {} portal {}", pros.len(), pros.iter().filter(|p| p.cal.declare_plan == Some(true)).count(), pros.iter().filter(|p| p.cal.portal.is_some()).count());
    for (name, set) in ARMS {
        afm_engine::career::set_knobs(set);
        let (_, nights) = afm_engine::debug::draft_replays(w, &seeds);
        w.draft_run = None;
        let mut by: BTreeMap<String, [f64; 8]> = BTreeMap::new();
        for p in nights.iter().flatten() { let e = by.entry(p.pos.to_string()).or_default(); e[p.round.min(7) as usize - 1] += 1.0 / n as f64; e[7] += 1.0 / n as f64; }
        for (k, v) in &by { println!("ARM {name} {year} {k} {}", v.map(|x| format!("{x:.2}")).join(" ")); }
        for (k, &(r, a, t)) in order.iter().enumerate() {
            let at = |lo: u32, hi: u32| nights.iter().flatten().filter(|x| x.club == t && x.pos == Position::QB && (lo..=hi).contains(&x.round)).count() as f64 / n as f64;
            println!("CLUB {name} {year} {} {r:.0} {a} {} {:.2} {:.2} {:.2}", k + 1, own[t] as u8, at(1, 1), at(2, 3), at(4, 7));
        }
    }
    println!("ARM full before");
    afm_engine::career::set_knobs(BEFORE);
    full(w, n);
    println!("ARM full after");
    afm_engine::career::set_knobs("");
    full(w, n);
    afm_engine::career::set_knobs(&std::env::var("AFM_Q").unwrap_or_default());
}
fn full(w: &mut afm_engine::world::World, n: u32) {
    let seeds: Vec<u32> = (0..n).map(|k| 7919 + 104_729 * k).collect();
    let pots: BTreeMap<usize, f64> = w.people.iter().enumerate().filter(|(_, p)| p.player.position == Position::QB || p.cal.pro_position == Some(Position::QB)).map(|(i, p)| (i, afm_engine::debug::potential(&p.player))).collect();
    let (slots, nights) = afm_engine::debug::draft_replays(w, &seeds);
    let run = w.draft_run.take().unwrap();
    println!("== {} slots {slots}", w.year);
    let mut by: BTreeMap<String, [f64; 8]> = BTreeMap::new();
    for p in nights.iter().flatten() { let e = by.entry(p.pos.to_string()).or_default(); e[p.round.min(7) as usize - 1] += 1.0 / n as f64; e[7] += 1.0 / n as f64; }
    for (k, v) in &by { println!("  {k:5} {}", v.map(|x| format!("{x:5.2}")).join(" ")); }
    // the board's grades by public rank
    let mut g: Vec<f64> = run.pool.iter().map(|x| x.1).collect();
    g.sort_by(|a, b| b.partial_cmp(a).unwrap());
    println!("board grade at 1,8,16,32,64,96,128,192,256: {}", [1, 8, 16, 32, 64, 96, 128, 192, 256].map(|k: usize| format!("{:.1}", g[k.min(g.len()) - 1])).join(" "));
    let mut qb: Vec<(usize, f64)> = run.pool.iter().copied().filter(|x| w.people[x.0].player.position == Position::QB).collect();
    qb.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    println!("QBs in the pool {}; k name raw pool public_rank overall pot age | board mean, sd, best | taken%, mean pick, r1%", qb.len());
    for (k, &(i, gr)) in qb.iter().take(16).enumerate() {
        let p = &w.people[i];
        let b: Vec<f64> = run.boards.iter().filter_map(|b| b.grade.get(&i).copied()).collect();
        let m = b.iter().sum::<f64>() / b.len().max(1) as f64;
        let sd = (b.iter().map(|x| (x - m).powi(2)).sum::<f64>() / b.len().max(1) as f64).sqrt();
        let t: Vec<u32> = nights.iter().flatten().filter(|x| x.i == i).map(|x| x.pick).collect();
        println!("  {:2} {:22} {:5.1} {:5.1} {:4} {:5.1} {:5.1} {} | {:5.1} {:4.1} {:5.1} | {:3.0} {:5.1} {:3.0}", k + 1, p.name, p.cal.draft_read.map_or(0.0, |r| r.grade), gr, run.public_rank.get(&i).copied().unwrap_or(0), p.player.overall(), pots.get(&i).copied().unwrap_or(0.0), p.player.age, m, sd, b.iter().copied().fold(0.0, f64::max), 100.0 * t.len() as f64 / n as f64, t.iter().sum::<u32>() as f64 / t.len().max(1) as f64, 100.0 * t.iter().filter(|&&x| x <= 32).count() as f64 / n as f64);
    }
    let marks = afm_engine::world::folk::roster_call::LevelMarks::nfl(w);
    println!("clubs: need gate rating age 2nd | line {:.1} franchise called", run.lines.get(Position::QB.index()).copied().unwrap_or(0.0));
    let mut rows: Vec<(f64, String)> = Vec::new();
    for t in 0..w.nfl.len() {
        if !run.board.iter().any(|b| b.0 == t) { continue; }
        let fr = run.franchise.get(t).copied().unwrap_or(false);
        let nd = if fr { -8.0 } else { run.need(&w.nfl[t], Position::QB) };
        let c = run.called.iter().find(|c| c.club == t && c.pos == Position::QB);
        let need = nd + c.map_or(0.0, |c| c.need);
        let gate = ((need + 2.0) / 4.0).clamp(0.2, 1.0);
        let mut v: Vec<(f64, u32)> = w.nfl[t].depth[Position::QB.index()].iter().map(|m| (m.rating, m.age)).collect();
        v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        let r1 = nights.iter().flatten().filter(|x| x.club == t && x.pos == Position::QB && x.round == 1).count() as f64 / n as f64;
        let r = nights.iter().flatten().filter(|x| x.club == t && x.pos == Position::QB).count() as f64 / n as f64;
        let calls: Vec<String> = afm_engine::world::folk::roster_call::club_calls_at(w, t, Some(&marks)).into_iter().filter(|c| c.spot == Position::QB).map(|c| format!("{}@{} {:?} {:?} now {:.1} last {:.1} soon {:.1} yrs {} line {:.1} bar {:.1}", w.people[c.i].name, w.people[c.i].player.age, c.job, c.mv, c.now, c.last, c.soon, c.years, c.line, c.bar)).collect();
        rows.push((need, format!("  {:14} need {need:4.1} (chart {nd:4.1}) gate {gate:.2} {:?} fr {fr} r1 {r1:.2} all {r:.2}\n        {}", w.nfl[t].name, v.iter().take(3).map(|x| format!("{:.0}@{}", x.0, x.1)).collect::<Vec<_>>(), calls.join(" | "))));
    }
    rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for r in rows { println!("{}", r.1); }
    println!("round one last night:");
    for p in nights[0].iter().filter(|p| p.pos == Position::QB) { println!("  pick {} {} {} public {:?}: {}", p.pick, w.nfl[p.club].name, w.people[p.i].name, p.public, p.why); }
}
