//! Skills that belong together (thread "Link skills that belong together",
//! 2027-01-02; `carry`): how often an open career's pros are great at a skill
//! without what it stands on, and the file that says what the usual man of
//! each spot and age has.
//! Usage: link_check read <world file...>: each spot's skills at 90 or more
//! among NFL men of 24 to 33, how many of them have a part under 55, and how
//! a skill goes with what carries it.
//! link_check fit <world files...>: writes the usual man's leads in
//! `crates/afm-engine/data/skill_carriers.csv` again from worlds with an open
//! past (each skill's parts stay as the file has them); several full-size
//! worlds together, half a minute each.
//! link_check role <world files...>: how many points further ahead of its
//! parts a skill stands at a man who uses it `e` times as often as the usual
//! man of his spot, level and age (`carry::ROLE`).

use afm_engine::attributes::{Attr, Attributes};
use afm_engine::carry;
use afm_engine::open_learning::drilled;
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::training::jobs::Uses;
use afm_engine::world::Stage;
use std::collections::BTreeMap;

const AGES: [f64; 8] = [14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 27.0, 31.0];
const FILE: &str = "crates/afm-engine/data/skill_carriers.csv";

struct Man {
    pos: Position,
    age: f64,
    nfl: bool,
    r: Attributes,
    /// How often he uses each skill, and his level, if he has played lately.
    does: Option<(Uses, Level)>,
}

/// Every man on a club's or a college's roster and one high schooler in 20.
fn men(files: &[String]) -> Vec<Man> {
    let mut v = Vec::new();
    for file in files {
        let w = afm_engine::save::open_world(std::path::Path::new(file)).expect("a world file");
        for p in &w.people {
            let nfl = p.stage == Stage::Pro && p.pro.as_ref().is_some_and(|c| c.team.is_some());
            let college = p.stage == Stage::College && p.college.is_some();
            if nfl || college || (p.stage == Stage::HighSchool && p.player.id % 20 == 0) {
                let q = &p.player;
                let level = afm_engine::training::jobs::level_now(q);
                let does = q.jobs.as_ref().filter(|l| l.snaps() >= 200.0).and(level).map(|l| (Uses::read(q), l));
                v.push(Man { pos: q.position, age: f64::from(q.age), nfl, r: q.attributes, does });
            }
        }
    }
    v
}

/// What carries a skill, its weakest part counting most (as `carry` reads it).
fn package(r: &Attributes, parts: &[(Attr, f64)]) -> f64 {
    let weak: f64 = parts.iter().map(|&(a, w)| w / r.get(a).max(10.0).same_powi(2)).sum();
    1.0 / weak.sqrt()
}

/// Every linked skill, spot by spot, in the file's order of spots.
fn links() -> impl Iterator<Item = (Position, Attr, &'static [(Attr, f64)])> {
    let all = Position::ALL.into_iter().flat_map(|p| Attr::ALL.into_iter().map(move |a| (p, a, carry::parts(p, a))));
    all.filter(|x| !x.2.is_empty())
}

fn read(all: &[Man]) {
    println!("spot   men   at 90+   of those a part under 55   skill and what carries it (r)");
    let mut sum = [0.0; 4];
    for pos in Position::ALL {
        let pros: Vec<&Man> = all.iter().filter(|m| m.nfl && m.pos == pos && (24.0..=33.0).contains(&m.age)).collect();
        let (mut n, mut elite, mut weak, mut r) = (0.0, 0.0, 0.0, Vec::new());
        for (_, a, parts) in links().filter(|x| x.0 == pos && x.1 != Attr::Physicality) {
            let pairs: Vec<(f64, f64)> = pros.iter().map(|m| (m.r.get(a), package(&m.r, parts))).collect();
            n += pairs.len() as f64;
            let great = pros.iter().filter(|m| m.r.get(a) >= 90.0);
            for m in great {
                elite += 1.0;
                weak += f64::from(u8::from(parts.iter().any(|&(p, _)| m.r.get(p) < 55.0)));
            }
            r.push(together(&pairs));
        }
        if r.is_empty() || n == 0.0 {
            continue;
        }
        let mean = r.iter().sum::<f64>() / r.len() as f64;
        let share = 100.0 * weak / f64::max(elite, 1.0);
        println!("{:<5} {:>5} {:>7.1}% {:>12.0}% {:>26.2}", pos.name(), pros.len(), 100.0 * elite / n, share, mean);
        sum = [sum[0] + n, sum[1] + elite, sum[2] + weak, sum[3] + n * mean];
    }
    let [n, elite, weak, r] = sum;
    let share = 100.0 * weak / elite.max(1.0);
    println!("all         {:>7.1}% {:>12.0}% {:>26.2}", 100.0 * elite / n, share, r / n);
}

/// Least squares inside each skill, spot, level and two years of age.
fn role(all: &[Man]) {
    let mut by: BTreeMap<u8, [f64; 3]> = BTreeMap::new();
    for (pos, a, parts) in links().filter(|x| drilled(x.1)) {
        let mut groups: BTreeMap<(u8, u32), Vec<(f64, f64)>> = BTreeMap::new();
        for m in all.iter().filter(|m| m.pos == pos) {
            if let Some((uses, level)) = &m.does {
                let x = uses.times(a).clamp(0.25, 4.0).same_ln();
                let g = groups.entry((*level as u8, m.age as u32 / 2)).or_default();
                g.push((x, m.r.get(a) - package(&m.r, parts)));
            }
        }
        for ((level, _), v) in groups {
            let n = v.len() as f64;
            let (x, y) = (v.iter().map(|p| p.0).sum::<f64>() / n, v.iter().map(|p| p.1).sum::<f64>() / n);
            let s = by.entry(level).or_default();
            s[0] += n;
            s[1] += v.iter().map(|p| (p.0 - x) * (p.1 - y)).sum::<f64>();
            s[2] += v.iter().map(|p| (p.0 - x).same_powi(2)).sum::<f64>();
        }
    }
    for (level, [n, xy, xx]) in by {
        println!("level {level}: {:+.1} points a log of use, {n:.0} skills", xy / xx);
    }
}

fn together(v: &[(f64, f64)]) -> f64 {
    let n = v.len().max(1) as f64;
    let (x, y) = (v.iter().map(|p| p.0).sum::<f64>() / n, v.iter().map(|p| p.1).sum::<f64>() / n);
    let of = |f: &dyn Fn(&(f64, f64)) -> f64| v.iter().map(f).sum::<f64>();
    let (a, b) = (of(&|p| (p.0 - x).same_powi(2)), of(&|p| (p.1 - y).same_powi(2)));
    of(&|p| (p.0 - x) * (p.1 - y)) / (a * b).sqrt().max(1e-9)
}

/// The usual man's lead at each of `AGES`, straight between them: least
/// squares over every man, one of 22 or more counting four times.
fn leads(all: &[Man], pos: Position, a: Attr, parts: &[(Attr, f64)]) -> [f64; 8] {
    let mut m = [[0.0; 9]; 8];
    for man in all.iter().filter(|m| m.pos == pos) {
        let age = man.age.clamp(AGES[0], AGES[7]);
        let k = AGES[1..7].iter().filter(|&&x| age >= x).count();
        let t = (age - AGES[k]) / (AGES[k + 1] - AGES[k]);
        let w = if man.age >= 22.0 { 4.0 } else { 1.0 };
        let lead = man.r.get(a) - package(&man.r, parts);
        for (i, x) in [(k, 1.0 - t), (k + 1, t)] {
            for (j, y) in [(k, 1.0 - t), (k + 1, t)] {
                m[i][j] += w * x * y;
            }
            m[i][8] += w * x * lead;
        }
    }
    for i in 0..8 {
        let row = m[i];
        for (j, other) in m.iter_mut().enumerate() {
            if j != i {
                let by = other[i] / row[i];
                other.iter_mut().zip(row).for_each(|(x, y)| *x -= by * y);
            }
        }
    }
    std::array::from_fn(|i| m[i][8] / m[i][i])
}

fn fit(all: &[Man], worlds: usize) {
    let old = std::fs::read_to_string(FILE).expect("run it from the repository's folder");
    let mut out: Vec<String> = old.lines().filter(|l| l.starts_with('#')).map(str::to_string).collect();
    // The file's own order, so a fit shows only what moved.
    for line in old.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(',').collect();
        let (pos, a, parts) =
            links().find(|x| x.0.name() == f[0] && x.1.key() == f[1]).expect("a skill the engine links");
        let now = leads(all, pos, a, parts).map(|x| format!("{x:.1}"));
        out.push(format!("{},{},{},{}", f[0], f[1], f[2], now.join(",")));
    }
    std::fs::write(FILE, out.join("\n") + "\n").expect("the file");
    println!("{FILE}: {} skills from {} men on {worlds} worlds", links().count(), all.len());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("read") if args.len() > 1 => read(&men(&args[1..])),
        Some("fit") if args.len() > 1 => fit(&men(&args[1..]), args.len() - 1),
        Some("role") if args.len() > 1 => role(&men(&args[1..])),
        _ => eprintln!("Usage: link_check read|fit|role <world file...>"),
    }
}
