//! College careers an injury ends, against real (`world/career_end.rs`):
//! plays a world on day by day, college games on the engine, and counts
//! every college injury with its chance to end the career, then the careers
//! that ended: by division a school a year, by injury, by role, by month,
//! with examples.
//! Real: WSJ 2010 found at least 25 medical scholarships in three years at
//! 12 SEC football programs, 12 of them Alabama's (0.7 a school a year, a
//! floor); 82% of Division I football players came back from an ACL, 95% of
//! starters, 88% of the rotation and 73% of those who rarely played
//! (Daruwalla 2014, seniors counted among those who didn't); 2.9% of 1,832
//! concussed college athletes were medically disqualified (CARE 2020).
//! Usage: career_end_check <world file | new:<scale>:<history years>:<seed>> <days>

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use afm_engine::game::sim::InjuryKind;
use afm_engine::world::{Stage, World, WorldOptions, career_end};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t = Instant::now();
    let mut w = if let Some(spec) = args[1].strip_prefix("new:") {
        let v: Vec<f64> = spec.split(':').map(|x| x.parse().expect("new:<scale>:<years>:<seed>")).collect();
        World::new(WorldOptions {
            scale: v[0],
            history_years: v[1] as u32,
            seed: v[2] as u32,
            engine_from: Some(2100),
            stop_jan1: true,
            ..Default::default()
        })
    } else {
        afm_engine::save::read_world(Path::new(&args[1])).expect("read the world")
    };
    w.options.engine_from = None;
    eprintln!("ready in {:.0} s, {:?}", t.elapsed().as_secs_f64(), w.today);
    let days: u32 = args[2].parse().expect("days");
    let start = w.today;
    // Injuries seen, and the chance summed: by kind, by division, by role
    // (the ACLs) and by concussions before.
    let mut kinds: BTreeMap<&str, [f64; 2]> = BTreeMap::new();
    let mut divs: BTreeMap<String, [f64; 4]> = BTreeMap::new();
    let mut acls: BTreeMap<String, [f64; 2]> = BTreeMap::new();
    let mut heads: BTreeMap<u8, [f64; 2]> = BTreeMap::new();
    let mut seen: BTreeMap<u32, afm_engine::calendar::Date> = BTreeMap::new();
    for p in &w.programs {
        divs.entry(format!("{:?}", p.division)).or_default()[0] += 1.0;
    }
    for k in 0..days {
        w.advance_day();
        for (&id, h) in &w.training.healing {
            if h.from < start || seen.get(&id) == Some(&h.from) {
                continue;
            }
            seen.insert(id, h.from);
            let Some(i) = w.person_at(id) else { continue };
            let p = &w.people[i];
            let (Stage::College, Some(j)) = (p.stage, p.college) else { continue };
            let c = career_end::case(&w, i, h);
            let x = career_end::chance(&c);
            let add = |v: &mut [f64; 2]| {
                v[0] += 1.0;
                v[1] += x;
            };
            add(kinds.entry(h.kind.name()).or_default());
            if h.kind == InjuryKind::Acl {
                add(acls.entry(format!("{:?}", c.role)).or_default());
            }
            if h.kind == InjuryKind::Concussion {
                add(heads.entry(c.heads).or_default());
            }
            let v = divs.entry(format!("{:?}", w.programs[j].division)).or_default();
            v[1] += 1.0;
            v[2] += x;
        }
        if k % 30 == 29 {
            eprintln!("day {} {:?} {:.0} s", k + 1, w.today, t.elapsed().as_secs_f64());
        }
    }
    let years = days as f64 / 365.0;
    let ended: Vec<_> = w.training.ends.ended.iter().filter(|e| e.date >= start).collect();
    for e in &ended {
        divs.get_mut(&format!("{:?}", w.programs[e.program as usize].division)).unwrap()[3] += 1.0;
    }
    println!("DIVISION   schools, injuries a school a year, expected ends, careers ended");
    for (d, v) in &divs {
        println!(
            "{d:8} {:4} {:6.1} {:6.2} {:6.2}",
            v[0],
            v[1] / v[0] / years,
            v[2] / v[0] / years,
            v[3] / v[0] / years
        );
    }
    println!("INJURY     seen, mean chance to end it, expected ends, ended");
    for (k, v) in &kinds {
        let n = ended.iter().filter(|e| e.kind.name() == *k).count();
        println!("{k:22} {:6} {:6.3} {:6.1} {n:4}", v[0], v[1] / v[0], v[1]);
    }
    println!("ACL BY ROLE {:?}", acls.iter().map(|(k, v)| (k, v[0], v[1] / v[0])).collect::<Vec<_>>());
    println!("CONCUSSIONS BEFORE {:?}", heads.iter().map(|(k, v)| (k, v[0], v[1] / v[0])).collect::<Vec<_>>());
    let mut months: BTreeMap<u32, u32> = BTreeMap::new();
    for e in &ended {
        *months.entry(e.date.month()).or_default() += 1;
    }
    println!("ENDED {} by month {months:?}, waiting {}", ended.len(), w.training.ends.pending.len());
    println!("doctors {}", ended.iter().filter(|e| e.doctors).count());
    // The latest ones: a man out of football is dropped from the world within the year.
    for e in ended.iter().rev().take(30) {
        let Some(i) = w.person_at(e.id) else { continue };
        let (p, prog) = (&w.people[i], &w.programs[e.program as usize]);
        let note = p.notes.last().map(|n| format!("{n:?}")).unwrap_or_default();
        println!("{:?} {} {} ({}, {:?}): {note}", e.date, p.name, p.player.position, prog.real_name, p.last_role);
    }
}
