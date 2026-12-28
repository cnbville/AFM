//! What fired head coaches do next, on a world against the real ones
//! (`staff::roads`, `data/real-world/coach_after_firing.json`): of the men
//! fired by FBS programs and NFL clubs, the share coaching the next season,
//! out one season, out two or more, and never back, by where they were fired
//! and by age; and what the men out today are doing.
//! Usage: road_check [scale] [history_years] [seed] [first season counted]
//! Defaults 0.02, 14, 797 (stand-in games); the firings of the last four
//! seasons are left out, too young to tell who comes back.

use afm_engine::same::Same;
use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::data::Division;
use afm_engine::world::staff::roads;
use afm_engine::world::{World, WorldOptions};

/// One firing: his age then, and how many seasons he sat out (None: never
/// back).
struct Fired {
    group: &'static str,
    age: i32,
    out: Option<i32>,
}

fn line(name: &str, v: &[&Fired], real: [f64; 4]) {
    let n = v.len().max(1) as f64;
    let share = |f: &dyn Fn(Option<i32>) -> bool| 100.0 * v.iter().filter(|x| f(x.out)).count() as f64 / n;
    println!(
        "{name:<12} {:>4} men: next season {:>4.0}% (real {:.0}), out one {:>4.0}% ({:.0}), two or more {:>4.0}% ({:.0}), not back {:>4.0}% ({:.0})",
        v.len(),
        share(&|o| o.is_some_and(|x| x <= 0)),
        real[0],
        share(&|o| o == Some(1)),
        real[1],
        share(&|o| o.is_some_and(|x| x >= 2)),
        real[2],
        share(&|o| o.is_none()),
        real[3]
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.02);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(14);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(797);
    let t0 = std::time::Instant::now();
    let w =
        World::new(WorldOptions { seed, scale, history_years: years, engine_from: Some(2100), ..Default::default() });
    println!("world: scale {scale}, {years} years, seed {seed}, built in {:.0} s", t0.elapsed().as_secs_f64());
    let first = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(w.year - years as i32 + 1);
    let mut all: Vec<Fired> = Vec::new();
    for c in &w.coaches {
        for (k, s) in c.history.iter().enumerate() {
            if s.role != Role::HeadCoach || !s.ended.starts_with("fired") || s.to < first || s.to > w.year - 4 {
                continue;
            }
            let group = match s.employer {
                Employer::Nfl(_) => "NFL",
                Employer::College(p) if w.programs[p].division == Division::FBS => {
                    if w.programs[p].power_conference(s.to) { "power" } else { "Group of 5" }
                }
                _ => continue,
            };
            // The label of his next job on a staff: the season before his
            // first there, so the same as the firing's for a man who coaches
            // the next season.
            let job = c.history.get(k + 1).map(|x| x.from).or(c.job.map(|j| j.since));
            let post = c.junior.filter(|j| j.since >= s.to).map(|j| j.since);
            let next = [job, post].into_iter().flatten().min();
            all.push(Fired { group, age: s.to - c.born.year(), out: next.map(|n| (n - s.to).max(0)) });
        }
    }
    let of = |g: &str| all.iter().filter(|x| x.group == g).collect::<Vec<_>>();
    let ages = |a: i32, b: i32| all.iter().filter(|x| (a..b).contains(&x.age)).collect::<Vec<_>>();
    line("All", &all.iter().collect::<Vec<_>>(), [64.5, 17.2, 11.5, 6.8]);
    line("Power", &of("power"), [55.3, 18.1, 17.0, 9.6]);
    line("Group of 5", &of("Group of 5"), [77.9, 13.0, 2.6, 6.5]);
    line("NFL", &of("NFL"), [63.0, 19.4, 13.0, 4.6]);
    line("Under 45", &ages(0, 45), [81.6, 8.2, 8.2, 2.0]);
    line("45 to 54", &ages(45, 55), [66.4, 20.0, 10.4, 3.2]);
    line("55 to 59", &ages(55, 60), [59.3, 22.2, 9.3, 9.3]);
    line("60 and over", &ages(60, 99), [49.0, 13.7, 19.6, 17.6]);
    // Head coaches' names, and who is on which road today.
    let mut names: Vec<f64> = w
        .coaches
        .iter()
        .filter(|c| {
            c.job.is_some_and(|j| {
                j.role == Role::HeadCoach
                    && match j.employer {
                        Employer::Nfl(_) => true,
                        Employer::College(p) => w.programs[p].division == Division::FBS,
                        _ => false,
                    }
            })
        })
        .map(|c| c.name_value())
        .collect();
    names.sort_by(f64::same_cmp);
    let at = |q: f64| names.get(((names.len().max(1) - 1) as f64 * q) as usize).copied().unwrap_or(0.0);
    println!(
        "FBS and NFL head coaches' names: 10th {:.1}, middle {:.1}, 90th {:.1}, top {:.1}",
        at(0.1),
        at(0.5),
        at(0.9),
        at(1.0)
    );
    println!("On a road today:");
    for c in &w.coaches {
        if let Some(a) = roads::of(&w, c.id) {
            let last = c.history.last().map_or(0, |s| s.to);
            println!(
                "  {}, {}: {:?} since {}, calls from the {} cycle; name {:.1}, last job to {last}",
                c.name,
                c.age,
                a.road,
                a.since,
                a.back,
                c.name_value()
            );
        }
    }
}
