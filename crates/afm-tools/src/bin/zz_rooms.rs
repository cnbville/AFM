//! Scratch: what becomes of each club's starters between seasons.
use afm_engine::league::depth_slots;
use afm_engine::positions::Position;
use afm_engine::world::World;
use afm_engine::world::pro::{Status, market, money};
use std::path::Path;

struct Row { t: usize, i: usize, pos: Position, exp: bool, good: bool, age: u32 }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let drafts: usize = a[2].parse().unwrap();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read");
    if let Some(k) = a.get(3) { afm_engine::career::set_knobs(k); println!("KNOBS {k}"); }
    w.options.engine_from = Some(2100);
    w.options.nfl_engine = true;
    let mut done = 0;
    let mut rows: Vec<Row> = Vec::new();
    // [pos][expiring][good]: n, stayed, elsewhere, unsigned at the draft, unsigned at kickoff
    let mut tab = [[[[0u32; 5]; 2]; 2]; 14];
    let mut end = false;
    let mut seen: std::collections::HashMap<usize, usize> = Default::default();
    while !end {
        if w.today.add(1) == w.dates.tag_window_open {
            rows.clear();
            for pos in Position::ALL {
                if pos.is_specialist() { continue; }
                let n = depth_slots(pos).starters;
                let men: Vec<(usize, usize)> = (0..w.nfl.len()).flat_map(|t| w.clubs[t].depth.get(pos.index()).into_iter().flatten().take(n).map(move |&i| (t, i)).collect::<Vec<_>>()).collect();
                let mut v: Vec<f64> = men.iter().map(|m| w.people[m.1].player.overall()).collect();
                v.sort_by(|a, b| b.total_cmp(a));
                let mid = v[v.len() / 2];
                for (t, i) in men {
                    let Some(c) = w.people[i].pro.as_ref() else { continue };
                    let Some(k) = c.contract.as_ref() else { continue };
                    let books = w.year;
                    rows.push(Row { t, i, pos, exp: k.last_year() < books, good: w.people[i].player.overall() >= mid, age: w.people[i].player.age });
                }
            }
        }
        w.advance_day();
        for i in 0..w.people.len() {
            if w.people[i].player.position != Position::QB || w.people[i].pro.is_none() { continue; }
            let n = w.people[i].notes.len();
            let was = seen.insert(i, n).unwrap_or(n);
            if n > was && market::qtr(&w, i) { for s in &w.people[i].notes[was..] { println!("N {} {} {s}", w.today, w.people[i].player.id); } }
        }
        let draft = w.today == w.dates.draft[0].date;
        if draft || w.today == w.dates.nfl_kickoff {
            for r in rows.iter().filter(|r| r.age < 35) {
                let x = &mut tab[r.pos.index()][r.exp as usize][r.good as usize];
                let team = w.people[r.i].pro.as_ref().and_then(|c| c.team);
                if draft {
                    x[0] += 1;
                    match team { Some(t) if t == r.t => x[1] += 1, Some(_) => x[2] += 1, None => x[3] += 1 }
                } else if team.is_none() { x[4] += 1; }
            }
        }
        if draft {
            afm_engine::world::growth::read_pros(&w);
            let base = a.get(3).cloned().unwrap_or_default();
            for (name, k) in [("SPOT", "SPOT=1"), ("CONS", "CONS=1"), ("BOTH", "SPOT=1 CONS=1"), ("SHOWN", "SPOT=1 SHOWN=1")] {
                afm_engine::career::set_knobs(&format!("{base} {k}"));
                arm(&mut w, name);
            }
            afm_engine::career::set_knobs(&base);
            morning(&mut w); done += 1; }
        if w.today == w.dates.nfl_kickoff && done > 0 {
            let y = w.market.year_mut(w.year).clone();
            println!("YEAR {} resigned {} ext {} rookie_ext {} tags {} trans {} cuts {} plan {} june1 {} restr {}", w.year, y.resigned, y.extensions, y.rookie_extensions, y.tags, y.transition, y.cap_cuts, y.plan_cuts, y.june1, y.restructures);
            let cap = money::price_cap(w.year);
            let v: Vec<f64> = (0..w.nfl.len()).map(|t| afm_engine::world::pro::cap_room(&w, t, w.year) / cap * 100.0).collect();
            let nx: Vec<f64> = (0..w.nfl.len()).map(|t| afm_engine::world::pro::cap_room(&w, t, w.year + 1) / cap * 100.0).collect();
            println!("CAP {} room avg {:.1} min {:.1} next avg {:.1} min {:.1}", w.year, v.iter().sum::<f64>() / 32.0, v.iter().copied().fold(99.0, f64::min), nx.iter().sum::<f64>() / 32.0, nx.iter().copied().fold(99.0, f64::min));
            for pos in Position::ALL {
                if pos.is_specialist() { continue; }
                for (e, en) in ["held", "expiring"].iter().enumerate() { for (g, gn) in ["low", "good"].iter().enumerate() {
                    println!("TAB {} {pos} {en} {gn} {:?}", w.year, tab[pos.index()][e][g]);
                } }
            }
            end = done >= drafts;
        }
    }
    for p in &w.people {
        let Some(c) = p.pro.as_deref() else { continue };
        if p.player.position != Position::QB { continue; }
        for s in c.seasons.iter().filter(|s| s.year >= 2022 && s.stats.dropbacks > 0) {
            println!("SEASON {} {} {} {} {:.1}", p.player.id, s.year, s.team.map_or(-1, |t| t as i64), s.stats.dropbacks, s.stats.pass_epa);
        }
    }
}

fn morning(w: &mut World) {
    let year = w.year;
    let q = Position::QB.index();
    let seeds: Vec<u32> = (0..8).map(|k| 7919 + 104_729 * k).collect();
    let (_, nights) = afm_engine::debug::draft_replays(w, &seeds);
    let run = w.draft_run.take().unwrap();
    for pos in Position::ALL {
        let mut n = [0.0f64; 7];
        for p in nights.iter().flatten().filter(|p| p.pos == pos) { n[p.round.clamp(1, 7) as usize - 1] += 1.0 / 8.0; }
        println!("ARM base {year} {pos} {}", n.map(|x| format!("{x:.2}")).join(" "));
    }
    println!("LINE {year} {:.1}", run.lines[q]);
    for t in 0..w.nfl.len() {
        let main = w.people.iter().enumerate().filter(|(_, p)| p.player.position == Position::QB).filter_map(|(i, p)| {
            let s = p.pro.as_ref()?.seasons.iter().find(|s| s.year == year - 1 && s.team == Some(t))?;
            Some((s.stats.dropbacks, i))
        }).max();
        let first = run.board.iter().filter(|b| b.0 == t && b.1 == 1).count();
        let took = nights.iter().flatten().filter(|x| x.club == t && x.pos == Position::QB && x.round == 1).count() as f64 / 8.0;
        let call = run.called.iter().filter(|c| c.club == t && c.pos == Position::QB && c.starter).map(|c| c.need).fold(0.0, f64::max);
        println!("ROOM {year} {t} picks {first} fr {} chart {:.2} took {took:.2} call {call:.1}", run.franchise[t] as u8, run.need(&w.nfl[t], Position::QB));
        let mut men: Vec<usize> = w.nfl[t].depth[q].iter().filter_map(|m| m.id).map(|i| i as usize).collect();
        if let Some((_, i)) = main && !men.contains(&i) { men.push(i); }
        for i in men {
            let p = &w.people[i];
            let Some(c) = p.pro.as_ref() else { continue };
            println!("MAN {year} {t} {} main {} age {} here {} {:?} ovr {:.1} cons {:.1} play {} prod {:?} pb {} draft {:?} left {} -",
                p.player.id, (main.map(|m| m.1) == Some(i)) as u8, p.player.age, (c.team == Some(t)) as u8, c.status, p.player.overall(), market::consensus(w, i),
                afm_engine::world::qb_play(w, i).map_or("-".into(), |x| format!("{:.1}@{:.2}", x.0, x.1)),
                afm_engine::debug::production(w, i).map(|x| (x.0.round(), x.1.round())),
                c.seasons.iter().filter(|s| s.year >= year - 2 && (s.pro_bowl || s.all_pro > 0)).count(),
                c.draft.map(|d| (d.0, d.2)), c.contract.as_ref().map_or(0, |k| k.last_year() - year + 1));
        }
    }
    let _ = Status::Roster;
}

fn arm(w: &mut World, name: &str) {
    let year = w.year;
    let seeds: Vec<u32> = (0..8).map(|k| 7919 + 104_729 * k).collect();
    let (_, nights) = afm_engine::debug::draft_replays(w, &seeds);
    let run = w.draft_run.take().unwrap();
    for pos in Position::ALL {
        let mut n = [0.0f64; 7];
        for p in nights.iter().flatten().filter(|p| p.pos == pos) { n[p.round.clamp(1, 7) as usize - 1] += 1.0 / 8.0; }
        println!("ARX {name} {year} {pos} {}", n.map(|x| format!("{x:.2}")).join(" "));
    }
    let q = Position::QB;
    for t in 0..w.nfl.len() {
        let took = nights.iter().flatten().filter(|x| x.club == t && x.pos == q && x.round == 1).count() as f64 / 8.0;
        let call = run.called.iter().filter(|c| c.club == t && c.pos == q && c.starter).map(|c| c.need).fold(0.0, f64::max);
        println!("ARR {name} {year} {t} chart {:.2} took {took:.2} call {call:.1}", run.need_planned(w, t, q, 0));
    }
}
