//! What the film room says of men's skills, position by position
//! (`world/scouting/usual.rs`): before 31 December 2026 a skill was read
//! against one mark a level for every position, now beside the men a staff
//! sets him against at his position. For a world as it stands, from a seat
//! at each level: how its starters at each position fall into the tape's
//! five bands, how many of them clear each film question, the best and worst
//! a report picks most often; then the prospects a staff watches, high school
//! seniors by stars from a college seat and the draft's men by rank from an
//! NFL one, and how many college men would turn an NFL coach's head.
//!
//! Usage: film_check <world file> [open]

use std::path::Path;
use std::time::Instant;

use afm_engine::Position;
use afm_engine::attributes::Attr;
use afm_engine::debug as dbg;
use afm_engine::same::Same;
use afm_engine::world::norms::Pool;
use afm_engine::world::scouting::file::matters_here;
use afm_engine::world::scouting::usual::Yard;
use afm_engine::world::{Person, Seat, Stage, World};

const LEVELS: [(&str, Pool, Yard, f64); 5] = [
    ("NFL", Pool::Nfl, Yard::Nfl, 70.0),
    ("FBS", Pool::College(0), Yard::Fbs, 62.0),
    ("FCS", Pool::College(1), Yard::Fcs, 57.0),
    ("Small", Pool::College(2), Yard::Small, 52.0),
    ("HS", Pool::Hs { state: None, class: None, grade: 0 }, Yard::School, 46.0),
];

/// The most common of a list, with its share.
fn top(v: impl Iterator<Item = Attr>) -> String {
    let mut n = [0usize; afm_engine::attributes::ATTRIBUTE_COUNT];
    let mut all = 0;
    v.for_each(|a| (n[a.index()] += 1, all += 1).1);
    let k = (0..n.len()).max_by_key(|&k| (n[k], usize::MAX - k)).unwrap_or(0);
    format!("{:?} {:.0}%", Attr::ALL[k], 100.0 * n[k] as f64 / all.max(1) as f64)
}

/// Your seat at a level: its first team that plays.
fn sit(w: &mut World, k: usize) {
    use afm_engine::calendar::Level;
    use afm_engine::world::norms::tier;
    let at = |t: u8| w.programs.iter().position(|p| p.plays(w.year) && tier(p.division) == t);
    let college = |t: u8| Seat { level: Level::College, nfl_team: None, program: at(t), other: None };
    w.seat = Some(match k {
        0 => Seat { level: Level::Nfl, nfl_team: Some(0), program: None, other: None },
        1..=3 => college(k as u8 - 1),
        _ => Seat { level: Level::HighSchool, nfl_team: None, program: Some(0), other: None },
    });
}

/// How a list of prospects reads: their share in the five bands, old and
/// new, and the questions' answers for a level.
fn prospects(w: &World, name: &str, men: &[usize], yard: Yard, bar: f64) {
    let (mut ans, mut bands) = ([[0usize; 3]; 2], [[0usize; 5]; 2]);
    for &i in men {
        let pos = w.people[i].player.position;
        for (_, old, new) in dbg::film_questions(w, i, yard, bar) {
            for (m, v) in [old, new].into_iter().enumerate() {
                ans[m][if v >= 2.0 {
                    0
                } else if v <= -2.0 {
                    2
                } else {
                    1
                }] += 1;
            }
        }
        for a in Attr::ALL.into_iter().filter(|&a| matters_here(pos, a)) {
            let (old, new) = dbg::film_bands(w, i, a);
            bands[0][old] += 1;
            bands[1][new] += 1;
        }
    }
    let pct = |v: &[usize]| {
        let n = v.iter().sum::<usize>().max(1) as f64;
        v.iter().map(|x| format!("{:3.0}", 100.0 * *x as f64 / n)).collect::<Vec<_>>().join(" ")
    };
    println!(
        "{name:16} {:5} men: bands {} > {}   yes / unsure / no {} > {}",
        men.len(),
        pct(&bands[0]),
        pct(&bands[1]),
        pct(&ans[0]),
        pct(&ans[1])
    );
}

fn level(w: &World, (name, pool, yard, bar): (&str, Pool, Yard, f64)) {
    println!("\n## {name}\n");
    println!(
        "Starters' share in the bands (liability / poor / ordinary / good / standout), the ratings that matter there;"
    );
    println!("stuck = ratings with 80% of the starters in the two bands at one end.\n");
    let (mut stuck, mut cells) = ([0usize; 2], 0usize);
    let mut asked = [[0usize; 3]; 2];
    for pos in Position::ALL {
        let mut men = dbg::film_starters(w, pool, pos);
        // Every tenth team is plenty at the high schools.
        if men.len() > 4000 {
            let step = men.len() / 4000 + 1;
            men = men.into_iter().step_by(step).collect();
        }
        if men.is_empty() {
            continue;
        }
        let n = men.len() as f64;
        let mut sum = [[0.0f64; 5]; 2];
        let mut worst: [(f64, Option<Attr>); 2] = [(0.0, None); 2];
        let mut here = [0usize; 2];
        let mut kinds = 0;
        for a in Attr::ALL.into_iter().filter(|&a| matters_here(pos, a)) {
            let mut b = [[0.0f64; 5]; 2];
            for &i in &men {
                let (old, new) = dbg::film_bands(w, i, a);
                b[0][old] += 1.0 / n;
                b[1][new] += 1.0 / n;
            }
            kinds += 1;
            for k in 0..2 {
                (0..5).for_each(|x| sum[k][x] += b[k][x]);
                here[k] += usize::from(b[k][0] + b[k][1] >= 0.8 || b[k][3] + b[k][4] >= 0.8);
                if b[k][0] > worst[k].0 {
                    worst[k] = (b[k][0], Some(a));
                }
            }
        }
        cells += kinds;
        let show = |k: usize| {
            let s: Vec<String> = sum[k].iter().map(|x| format!("{:3.0}", 100.0 * x / kinds as f64)).collect();
            let w = worst[k].1.map_or(String::new(), |a| format!("{a:?} {:.0}%", 100.0 * worst[k].0));
            format!("{} stuck {:2} worst {w:22}", s.join(" "), here[k])
        };
        println!("{:5} {:5} men {kinds:2} ratings  old {}  new {}", pos.to_string(), men.len(), show(0), show(1));
        (0..2).for_each(|k| stuck[k] += here[k]);
        // The questions, for a staff at this level.
        let mut q: Vec<(&str, [[usize; 3]; 2])> = Vec::new();
        for &i in &men {
            for (k, (key, old, new)) in dbg::film_questions(w, i, yard, bar).into_iter().enumerate() {
                if q.len() <= k {
                    q.push((key, [[0; 3]; 2]));
                }
                for (m, v) in [old, new].into_iter().enumerate() {
                    q[k].1[m][if v >= 2.0 {
                        0
                    } else if v <= -2.0 {
                        2
                    } else {
                        1
                    }] += 1;
                }
            }
        }
        let line: Vec<String> = q
            .iter()
            .map(|(key, t)| {
                (0..2).for_each(|m| (0..3).for_each(|x| asked[m][x] += t[m][x]));
                format!("{key} {:.0}>{:.0}", 100.0 * t[0][0] as f64 / n, 100.0 * t[1][0] as f64 / n)
            })
            .collect();
        println!("      yes % (old>new): {}", line.join(", "));
        let bw: Vec<[(Attr, Attr); 2]> = men.iter().map(|&i| dbg::film_best_worst(w, i)).collect();
        println!(
            "      report's best: {} > {}; worst: {} > {}",
            top(bw.iter().map(|x| x[0].0)),
            top(bw.iter().map(|x| x[1].0)),
            top(bw.iter().map(|x| x[0].1)),
            top(bw.iter().map(|x| x[1].1))
        );
    }
    println!("\n{name}: stuck ratings {} of {cells} before, {} now", stuck[0], stuck[1]);
    let share = |t: [usize; 3]| t.map(|x| (100.0 * x as f64 / t.iter().sum::<usize>().max(1) as f64).round());
    println!("{name}: starters' answers yes / not sure / no: {:?} before, {:?} now", share(asked[0]), share(asked[1]));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut w = afm_engine::save::open_world(Path::new(&args[0])).expect("read the world");
    if args.iter().any(|a| a == "open") {
        dbg::open_career(&mut w);
    }
    let t = Instant::now();
    dbg::film_bands(&w, 0, Attr::ALL[0]);
    println!(
        "# {}, {} people, the week's yardsticks read in {:.2} s",
        w.today.year(),
        w.people.len(),
        t.elapsed().as_secs_f64()
    );
    for (k, l) in LEVELS.into_iter().enumerate() {
        sit(&mut w, k);
        level(&w, l);
    }
    sit(&mut w, 0);

    println!("\n## College men who would turn an NFL coach's head at practice, share of the seniors\n");
    for pos in Position::ALL {
        let mut t = [[0usize; 3]; 4];
        for (i, p) in w.people.iter().enumerate() {
            let (Stage::College, Some(c)) = (p.stage, p.college) else { continue };
            if p.player.position != pos || p.class_of > w.today.year() - 4 {
                continue;
            }
            let k = match w.programs[c].division {
                afm_engine::world::data::Division::FBS => 0,
                afm_engine::world::data::Division::FCS => 1,
                _ => 2,
            };
            let (old, new) = dbg::film_turns_heads(&w, i);
            t[k][0] += usize::from(old);
            t[k][1] += usize::from(new);
            t[k][2] += 1;
        }
        let show = |t: [usize; 3]| {
            let p = |x: usize| 100.0 * x as f64 / t[2].max(1) as f64;
            format!("{:3.0} > {:3.0}", p(t[0]), p(t[1]))
        };
        println!("{:5} FBS {}   FCS {}   below {}", pos.to_string(), show(t[0]), show(t[1]), show(t[2]));
    }

    println!("\n## The coming draft's men from an NFL seat, by how good they are at any position\n");
    let mut class: Vec<(f64, usize)> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            !p.player.position.is_specialist()
                && (p.stage == Stage::Declared
                    || p.stage == Stage::College && p.college.is_some() && p.class_of <= w.today.year() - 4)
        })
        .map(|i| (w.people[i].player.overall(), i))
        .collect();
    class.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (name, from, to) in
        [("1 to 32", 0, 32), ("33 to 100", 32, 100), ("101 to 250", 100, 250), ("251 to 600", 250, 600)]
    {
        let men: Vec<usize> = class[from.min(class.len())..to.min(class.len())].iter().map(|x| x.1).collect();
        prospects(&w, name, &men, Yard::Nfl, 70.0);
    }

    for (k, (level, _, yard, bar)) in LEVELS.into_iter().enumerate().skip(1).take(3) {
        sit(&mut w, k);
        println!("\n## High school seniors by stars, from a seat at {level}\n");
        for stars in (1..=5u8).rev() {
            let seen = |p: &Person| if p.player.position.is_specialist() { p.camp_stars } else { p.stars };
            let seniors =
                w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.class_of).min().unwrap_or(0);
            let men: Vec<usize> = (0..w.people.len())
                .filter(|&i| {
                    let p = &w.people[i];
                    p.stage == Stage::HighSchool && p.class_of == seniors && seen(p) == stars
                })
                .take(4000)
                .collect();
            prospects(&w, &format!("{stars} stars"), &men, yard, bar);
        }
    }
}
