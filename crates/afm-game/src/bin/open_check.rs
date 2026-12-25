//! Open development measured over whole seasons (Gen 2 player development,
//! `docs/design/gen-2-decisions.md`): one world file, a high school head
//! coach's career started on it and played on, once with the career switch
//! off and once with it on. Every other team is the world's own either way,
//! and a high school desk is the quickest to play a day on. Every January 1
//! it prints how good players are by level and age, how far the men who were
//! there a year before have come, the same for each position, and how good the
//! last draft's picks are, so the two rules can be read side by side. Beside
//! it stands how good everybody takes them to be in their prime (ceilings, or
//! an open career's forecast) and how that moved on the year: people keep a
//! fair picture of a man as long as it holds on average. It counts each
//! level's stars too: the men at or above the mark its best 1% reach on the
//! first day, which is the same day in both arms. The open arm also prints the
//! hours men put in on their own, what they are worth to what they learn and
//! what moves them (`training::hours`).
//!
//! `open_check <world file> <standard|open> <seasons> [csv] [men.csv] [keep]`:
//! one arm; run both, side by side, on the same file. `men.csv` gets every
//! college man and pro of every January 1, July 15 (before the staffs' fresh
//! look at fall camp) and September 1 (`men`): `tools/gen2/risers.py` reads
//! late risers, position changes and small colleges' stars from the two arms'.
//! Games are on the stand-in. The world file is only
//! read. `keep` is a folder: the world as it stands on every fifth January 1
//! and on the last goes there (`<date>.afmworld`), for `match_check` to play
//! its clubs on the engine (`AFM_AB_WORLD`): what a rule does to the games
//! shows only once the whole league grew up under it. An empty name skips a
//! file. A scale 0.05 world holds about 100 draft picks' worth of talent in
//! the real 224, so read the draft against the other arm, never against real.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use afm_engine::Attr;
use afm_engine::athlete::{Eye, fits};
use afm_engine::open_learning::teachable;
use afm_engine::positions::Position;
use afm_engine::training::hours::{self, Cause, Own};
use afm_engine::world::data::Division;
use afm_engine::world::sandbox::Switch;
use afm_engine::world::{Person, Stage, World};
use afm_game::Game;
use serde_json::json;

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// One player on January 1: his position, overall, his taught skills' mean
/// and his body's, and how good everybody takes him to be in his prime
/// before they misread it.
#[derive(Clone, Copy)]
struct Now {
    pos: Position,
    overall: f64,
    skills: f64,
    body: f64,
    prime: f64,
}

/// A level and age's men: each as he is, and as he was a year before if he
/// was there.
type Group = Vec<(Now, Option<Now>)>;

fn level(w: &World, p: &Person) -> Option<&'static str> {
    Some(match p.stage {
        Stage::HighSchool => "HS",
        Stage::College => match w.programs[p.college?].division {
            Division::FBS => "FBS",
            Division::FCS => "FCS",
            _ => "Small",
        },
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

/// Every college man and every pro on a club as he stands today, a row each:
/// where he plays, how he got there, how good he is and is taken to become,
/// what his own hours are worth, where he was drafted (0 and 0 if he wasn't),
/// and the spot his staff would like him best at but for the one he has, with
/// how far that is over his own (rating points, as a head coach of middling
/// skill would read him with that staff's misreads).
fn men(w: &World, f: &mut impl Write) {
    let own = hours::everyone(w);
    let mean = |p: &afm_engine::player::Player, taught: bool| {
        let v: Vec<f64> = Attr::ALL.iter().filter(|&&a| teachable(a) == taught).map(|&a| p.attributes.get(a)).collect();
        v.iter().sum::<f64>() / v.len() as f64
    };
    for (p, own) in w.people.iter().zip(own) {
        let Some(level) = level(w, p).filter(|&l| l != "HS") else { continue };
        let q = &p.player;
        let at = p.college.filter(|_| p.stage == Stage::College);
        let division = at.map_or(level, |c| w.programs[c].division.name());
        let road: Vec<&str> = p.path.iter().map(|&c| w.programs[c].division.name()).collect();
        let (drafted, _, pick, _) = p.pro.as_ref().and_then(|c| c.draft).unwrap_or_default();
        let (mut to, mut over) = (q.position, 0.0);
        if let Some(c) = at.filter(|_| !q.position.is_specialist()) {
            let fit = fits(q, Eye::coach(12.0).staff(0x434F_0000 ^ c as u32));
            let best = Position::ALL
                .into_iter()
                .filter(|s| !s.is_specialist() && *s != q.position)
                .max_by(|a, b| fit[a.index()].total_cmp(&fit[b.index()]))
                .expect("another spot");
            (to, over) = (best, fit[best.index()] - fit[q.position.index()]);
        }
        writeln!(
            f,
            "{},{},{division},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{},{},{},{},{},{:.3},{drafted},{pick},{to},{over:.2}",
            w.today,
            q.id,
            at.unwrap_or_default(),
            q.age,
            p.class_of,
            q.position,
            q.overall(),
            mean(q, true),
            mean(q, false),
            w.truth(q).expect("the truth switch is on").potential(),
            p.stars,
            u8::from(p.walk_on),
            p.transfers,
            p.college_seasons,
            road.join(">"),
            own.map_or(0.0, |o| o.worth()),
        )
        .unwrap();
    }
    f.flush().unwrap();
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
            let now = Now {
                pos: q.position,
                overall: q.overall(),
                skills: mean(q, true),
                body: mean(q, false),
                prime: w.truth(q).expect("the truth switch is on").potential(),
            };
            Some((q.id, (level, q.age, now)))
        })
        .collect()
}

/// Each position at each level: its share of the men there, how good they
/// are, and what the year added to those who played it a year before.
fn spots(now: &Men, before: &Men) {
    let levels: BTreeSet<&str> = now.values().map(|x| x.0).collect();
    println!("by position: its men in a hundred, their overall, a year's gain");
    println!("      {}", levels.iter().map(|l| format!("{l:<18}")).collect::<Vec<_>>().join(" "));
    for pos in Position::ALL {
        let cells: Vec<String> = levels
            .iter()
            .map(|l| {
                let there = now.values().filter(|x| x.0 == *l).count() as f64;
                let (mut n, mut good, mut stayed, mut up) = (0.0, 0.0, 0.0, 0.0);
                for (id, (_, _, v)) in now.iter().filter(|(_, x)| x.0 == *l && x.2.pos == pos) {
                    (n, good) = (n + 1.0, good + v.overall);
                    if let Some(was) = before.get(id).map(|x| x.2).filter(|was| was.pos == pos) {
                        (stayed, up) = (stayed + 1.0, up + v.overall - was.overall);
                    }
                }
                let (good, up) = (good / f64::max(n, 1.0), up / f64::max(stayed, 1.0));
                format!("{:>4.1} {good:>5.1} {up:>+5.2}  ", 100.0 * n / there)
            })
            .collect();
        println!("{:<5} {}", format!("{pos}"), cells.join(" "));
    }
}

/// Each draft since the first day, on this January 1: how good its men still
/// in the league are by where they went, and how well the order of the picks
/// told the better ones.
fn drafts(w: &World, since: i32) {
    let mut by: BTreeMap<i32, Vec<(f64, f64)>> = BTreeMap::new();
    for p in &w.people {
        let Some(c) = &p.pro else { continue };
        let Some(d) = c.draft.filter(|d| d.0 >= since && c.team.is_some()) else { continue };
        by.entry(d.0).or_default().push((f64::from(d.2), p.player.overall()));
    }
    for (year, v) in by {
        let part = |lo: f64, hi: f64| {
            let of: Vec<f64> = v.iter().filter(|x| x.0 >= lo && x.0 <= hi).map(|x| x.1).collect();
            let n = of.len().max(1) as f64;
            let starters = of.iter().filter(|&&o| o >= STARTER).count() as f64;
            format!(
                "{} at {:.1} ({:.0}% {STARTER} or better)",
                of.len(),
                of.iter().sum::<f64>() / n,
                100.0 * starters / n
            )
        };
        let n = v.len() as f64;
        let mean = |f: &dyn Fn(&(f64, f64)) -> f64| v.iter().map(f).sum::<f64>() / n;
        let (x, y) = (mean(&|a| -a.0.ln()), mean(&|a| a.1));
        let with = mean(&|a| (-a.0.ln() - x) * (a.1 - y));
        let sd = |f: &dyn Fn(&(f64, f64)) -> f64| mean(f).sqrt();
        let told = with / (sd(&|a| (-a.0.ln() - x).powi(2)) * sd(&|a| (a.1 - y).powi(2)));
        println!(
            "draft {year}: first round {}, rounds 2 and 3 {}, later {}; the order told {told:.2}",
            part(1.0, 32.0),
            part(33.0, 100.0),
            part(101.0, 999.0)
        );
    }
}

/// The overall a pro who starts has (`career::NFL_LEVELS`), a little under
/// it so a young man counts.
const STARTER: f64 = 72.0;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let usage = "open_check <world file> <standard|open> <seasons> [csv] [men.csv] [keep]";
    let world = std::path::Path::new(a.get(1).expect(usage));
    let open = match a.get(2).map(String::as_str) {
        Some("open") => true,
        Some("standard") => false,
        _ => panic!("{usage}"),
    };
    let seasons: usize = a.get(3).and_then(|s| s.parse().ok()).expect(usage);
    let out = |n: usize| a.get(n).filter(|to| !to.is_empty());
    let mut csv = out(4).map(|to| std::fs::File::create(to).expect("the csv"));
    if let Some(f) = &mut csv {
        writeln!(
            f,
            "arm,date,level,age,n,overall,p90,p99,skills,body,stayed,up_overall,up_skills,up_body,ahead,up_prime"
        )
        .unwrap();
    }
    let mut each = out(5).map(|to| std::io::BufWriter::new(std::fs::File::create(to).expect("the men's csv")));
    if let Some(f) = &mut each {
        writeln!(
            f,
            "date,id,level,program,age,class,pos,overall,skills,body,prime,stars,walk_on,transfers,seasons,road,hours,\
             drafted,pick,best_other,over"
        )
        .unwrap();
    }
    let keep = out(6).map(std::path::PathBuf::from);
    if let Some(dir) = &keep {
        std::fs::create_dir_all(dir).expect("the folder to keep worlds in");
    }
    let arm = if open { "open" } else { "standard" };
    let dir = std::env::temp_dir().join(format!("afm-open-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let mut g = Game::new(dir.clone());
    g.world = Some(afm_engine::save::read_world(world).unwrap_or_else(|e| panic!("{e}")));
    let job = g.call("jobs", &json!({"level": "hs"})).expect("jobs")["jobs"][0]["ref"].clone();
    g.call(
        "start_career_seat",
        &json!({"name": "Test Coach", "age": 41, "background": "hs_coach", "job": job,
                "start": "head", "seed": 99, "open_development": open}),
    )
    .expect("start");
    let w = g.world.as_mut().unwrap();
    assert_eq!(w.open_development(), open);
    w.set_sandbox_switch(Switch::Truth, true);
    w.options.engine_from = Some(2100);
    let year0 = w.today.year();
    let mut before = read(w);
    let marks = star_marks(&before);
    let mut left = seasons;
    let start = std::time::Instant::now();
    let mut first = true;
    while left > 0 {
        let year = w.today.year();
        if !first {
            w.advance_day();
            if w.today.day() == 1 {
                eprintln!("{} after {:.0} s", w.today, start.elapsed().as_secs_f64());
            }
        }
        if !first && w.today.year() == year {
            if matches!((w.today.month(), w.today.day()), (7, 15) | (9, 1))
                && let Some(f) = &mut each
            {
                men(w, f);
            }
            continue;
        }
        let now = read(w);
        println!("== {arm}, {}", w.today);
        println!("(Small: D2, NAIA, D3 and the junior colleges)");
        println!(
            "level age     n  overall   p90   p99 skills  body | stayed  overall skills  body, up on the year | \
             his prime: points ahead, moved on the year"
        );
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
            let prime = [of(|x| x.prime) - r[0], up(|x| x.prime)];
            let who = if *age == 0 { "all".to_string() } else { age.to_string() };
            println!(
                "{level:<7} {who:>3} {:>5} {:>7.2} {:>5.1} {:>5.1} {:>6.2} {:>5.2} | {:>5} {:>+7.2} {:>+6.2} {:>+5.2} \
                 | {:>5.2} {:>+5.2}",
                v.len(),
                r[0],
                r[1],
                r[2],
                r[3],
                r[4],
                stayed.len(),
                u[0],
                u[1],
                u[2],
                prime[0],
                prime[1]
            );
            if let Some(f) = &mut csv {
                writeln!(
                    f,
                    "{arm},{},{level},{who},{},{:.3},{:.2},{:.2},{:.3},{:.3},{},{:.3},{:.3},{:.3},{:.3},{:.3}",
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
                    u[2],
                    prime[0],
                    prime[1]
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
        spots(&now, &before);
        if let Some(f) = &mut each {
            men(w, f);
        }
        drafts(w, year0);
        if open {
            own_hours(w);
        }
        if !first {
            left -= 1;
        }
        if let Some(dir) = &keep
            && !first
            && (left == 0 || (seasons - left).is_multiple_of(5))
        {
            let to = dir.join(format!("{}.afmworld", w.today));
            afm_engine::save::write_world(w, &to, "open_check", "open_check", None).expect("write the world");
        }
        first = false;
        before = now;
    }
    drop(g);
    std::fs::remove_dir_all(dir).ok();
}
