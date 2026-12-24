//! Open development measured over whole seasons (Gen 2 player development,
//! `docs/design/gen-2-decisions.md`): one world file, a college head coach's
//! career started on it and played on, once with the career switch off and
//! once with it on. Every January 1 it prints how good players are by level
//! and age, how far the men who were there a year before have come, and how
//! good the last draft's picks are, so the two rules can be read side by side.
//! It counts each level's stars too: the men at or above the mark its best 1%
//! reach on the first day, which is the same day in both arms. The open arm
//! also prints the hours men put in on their own, what they are worth to what
//! they learn and what moves them (`training::hours`).
//!
//! `open_check <world file> <standard|open> <seasons> [csv] [men.csv]`: one
//! arm; run both, side by side, on the same file. `men.csv` gets every man of
//! every January 1. Games are on the stand-in. The world file is only read. A scale 0.05 world holds about 100 draft picks'
//! worth of talent in the real 224, so read the draft against the other arm,
//! never against real.

use std::collections::BTreeMap;
use std::io::Write;

use afm_engine::Attr;
use afm_engine::open_learning::teachable;
use afm_engine::training::hours::{self, Cause, Own};
use afm_engine::world::data::Division;
use afm_engine::world::{Person, Stage, World};
use afm_game::Game;
use serde_json::json;

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// One player on January 1: overall, his taught skills' mean and his body's.
#[derive(Clone, Copy)]
struct Now {
    overall: f64,
    skills: f64,
    body: f64,
}

/// A level and age's men: each as he is, and as he was a year before if he
/// was there.
type Group = Vec<(Now, Option<Now>)>;

fn level(w: &World, p: &Person) -> Option<&'static str> {
    Some(match p.stage {
        Stage::HighSchool => "HS",
        Stage::College if p.college.is_some_and(|c| w.programs[c].division == Division::FBS) => "FBS",
        Stage::College => "Below",
        Stage::Pro if p.pro.as_ref().is_some_and(|c| c.team.is_some()) => "NFL",
        _ => return None,
    })
}

/// How the men of each level work on their own today.
fn own_hours(w: &World) {
    let start = std::time::Instant::now();
    let all = hours::everyone(w);
    println!("own hours a week, read in {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
    println!("level       n  p10  p50  p90  mean | worth, mean and spread | spread by cause (log hours)");
    let mut levels: BTreeMap<&str, Vec<Own>> = BTreeMap::new();
    for (p, own) in w.people.iter().zip(all) {
        if let (Some(l), Some(own)) = (level(w, p), own) {
            levels.entry(l).or_default().push(own);
        }
    }
    let spread = |v: &[f64]| {
        let n = v.len() as f64;
        let mean = v.iter().sum::<f64>() / n;
        (mean, (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt())
    };
    for (l, men) in &levels {
        let mut h: Vec<f64> = men.iter().map(Own::hours).collect();
        h.sort_by(f64::total_cmp);
        let at = |q: f64| h[((h.len() - 1) as f64 * q) as usize];
        let (worth, worth_sd) = spread(&men.iter().map(Own::worth).collect::<Vec<_>>());
        let by: Vec<String> = Cause::ALL
            .iter()
            .map(|&c| (c, spread(&men.iter().map(|m| m.parts[c as usize]).collect::<Vec<_>>())))
            .filter(|(_, (mean, sd))| mean.abs() + sd > 0.0)
            .map(|(c, (mean, sd))| format!("{c:?} {mean:+.2} ({sd:.2})"))
            .collect();
        println!(
            "{l:<7} {:>5} {:>4.1} {:>4.1} {:>4.1} {:>5.1} | {worth:>5.2} {worth_sd:>5.2} | {}",
            men.len(),
            at(0.1),
            at(0.5),
            at(0.9),
            spread(&h).0,
            by.join(", ")
        );
    }
}

type Men = BTreeMap<u32, (&'static str, u32, Now)>;

/// The overall a level's best 1% reach.
fn star_marks(men: &Men) -> BTreeMap<&'static str, f64> {
    let mut levels: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for &(level, _, v) in men.values() {
        levels.entry(level).or_default().push(v.overall);
    }
    let mark = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[(v.len() - 1) * 99 / 100]
    };
    levels.into_iter().map(|(l, v)| (l, mark(v))).collect()
}

fn read(w: &World) -> Men {
    let mean = |p: &afm_engine::player::Player, taught: bool| {
        let v: Vec<f64> = Attr::ALL.iter().filter(|&&a| teachable(a) == taught).map(|&a| p.attributes.get(a)).collect();
        v.iter().sum::<f64>() / v.len() as f64
    };
    w.people
        .iter()
        .filter_map(|p| {
            let level = level(w, p)?;
            let q = &p.player;
            let now = Now { overall: q.overall(), skills: mean(q, true), body: mean(q, false) };
            Some((q.id, (level, q.age, now)))
        })
        .collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let usage = "open_check <world file> <standard|open> <seasons> [csv] [men.csv]";
    let world = std::path::Path::new(a.get(1).expect(usage));
    let open = match a.get(2).map(String::as_str) {
        Some("open") => true,
        Some("standard") => false,
        _ => panic!("{usage}"),
    };
    let seasons: usize = a.get(3).and_then(|s| s.parse().ok()).expect(usage);
    let mut csv = a.get(4).map(|to| std::fs::File::create(to).expect("the csv"));
    if let Some(f) = &mut csv {
        writeln!(f, "arm,date,level,age,n,overall,p90,p99,skills,body,stayed,up_overall,up_skills,up_body").unwrap();
    }
    let mut each = a.get(5).map(|to| std::io::BufWriter::new(std::fs::File::create(to).expect("the men's csv")));
    if let Some(f) = &mut each {
        writeln!(f, "date,id,level,age,pos,overall,skills,body").unwrap();
    }
    let arm = if open { "open" } else { "standard" };
    let dir = std::env::temp_dir().join(format!("afm-open-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let mut g = Game::new(dir.clone());
    g.world = Some(afm_engine::save::read_world(world).unwrap_or_else(|e| panic!("{e}")));
    let job = g.call("jobs", &json!({"level": "college"})).expect("jobs")["jobs"][0]["ref"].clone();
    g.call(
        "start_career_seat",
        &json!({"name": "Test Coach", "age": 41, "background": "college_assistant", "job": job,
                "start": "head", "seed": 99, "open_development": open}),
    )
    .expect("start");
    let w = g.world.as_mut().unwrap();
    assert_eq!(w.open_development(), open);
    w.options.engine_from = Some(2100);
    let mut before = read(w);
    let marks = star_marks(&before);
    let mut left = seasons;
    let mut first = true;
    while left > 0 {
        let year = w.today.year();
        if !first {
            w.advance_day();
        }
        if !first && w.today.year() == year {
            continue;
        }
        let now = read(w);
        println!("== {arm}, {}", w.today);
        println!("(Below: the colleges under FBS)");
        println!("level age     n  overall   p90   p99 skills  body | stayed  overall skills  body, up on the year");
        let mut groups: BTreeMap<(&str, u32), Group> = BTreeMap::new();
        for (id, &(level, age, v)) in &now {
            let was = before.get(id).map(|x| x.2);
            groups.entry((level, age)).or_default().push((v, was));
            groups.entry((level, 0)).or_default().push((v, was));
        }
        for ((level, age), v) in &groups {
            let n = v.len() as f64;
            if n < 20.0 {
                continue;
            }
            let of = |f: fn(&Now) -> f64| v.iter().map(|x| f(&x.0)).sum::<f64>() / n;
            let stayed: Vec<(Now, Now)> = v.iter().filter_map(|x| x.1.map(|was| (x.0, was))).collect();
            let up =
                |f: fn(&Now) -> f64| stayed.iter().map(|(b, a)| f(b) - f(a)).sum::<f64>() / stayed.len().max(1) as f64;
            let mut top: Vec<f64> = v.iter().map(|x| x.0.overall).collect();
            top.sort_by(f64::total_cmp);
            let best = |per_cent: usize| top[(top.len() - 1) * per_cent / 100];
            let r = [of(|x| x.overall), best(90), best(99), of(|x| x.skills), of(|x| x.body)];
            let u = [up(|x| x.overall), up(|x| x.skills), up(|x| x.body)];
            let who = if *age == 0 { "all".to_string() } else { age.to_string() };
            println!(
                "{level:<7} {who:>3} {:>5} {:>7.2} {:>5.1} {:>5.1} {:>6.2} {:>5.2} | {:>5} {:>+7.2} {:>+6.2} {:>+5.2}",
                v.len(),
                r[0],
                r[1],
                r[2],
                r[3],
                r[4],
                stayed.len(),
                u[0],
                u[1],
                u[2]
            );
            if let Some(f) = &mut csv {
                writeln!(
                    f,
                    "{arm},{},{level},{who},{},{:.3},{:.2},{:.2},{:.3},{:.3},{},{:.3},{:.3},{:.3}",
                    w.today,
                    v.len(),
                    r[0],
                    r[1],
                    r[2],
                    r[3],
                    r[4],
                    stayed.len(),
                    u[0],
                    u[1],
                    u[2]
                )
                .unwrap();
            }
        }
        let stars: Vec<String> = marks
            .iter()
            .map(|(l, mark)| {
                let n = now.values().filter(|(level, _, v)| level == l && v.overall >= *mark).count();
                format!("{l} {n} at {mark:.1} or better")
            })
            .collect();
        println!("stars: {}", stars.join(", "));
        if let Some(f) = &mut each {
            for p in &w.people {
                if let Some((level, age, v)) = now.get(&p.player.id) {
                    let (id, pos) = (p.player.id, p.player.position);
                    writeln!(f, "{},{id},{level},{age},{pos},{:.2},{:.2},{:.2}", w.today, v.overall, v.skills, v.body)
                        .unwrap();
                }
            }
            f.flush().unwrap();
        }
        // The last draft's picks on this January 1, by where they went.
        let mut picks: Vec<(u32, f64)> = w
            .people
            .iter()
            .filter_map(|p| {
                let d = p.pro.as_ref()?.draft?;
                (d.0 == w.today.year() - 1).then(|| (d.2, p.player.overall()))
            })
            .collect();
        picks.sort_by_key(|p| p.0);
        if !picks.is_empty() {
            let mean = |v: &[(u32, f64)]| v.iter().map(|p| p.1).sum::<f64>() / v.len().max(1) as f64;
            println!(
                "last draft: {} picks still pros, first 32 {:.2}, all {:.2}",
                picks.len(),
                mean(&picks[..picks.len().min(32)]),
                mean(&picks)
            );
        }
        if open {
            own_hours(w);
        }
        if !first {
            left -= 1;
        }
        first = false;
        before = now;
    }
    drop(g);
    std::fs::remove_dir_all(dir).ok();
}
