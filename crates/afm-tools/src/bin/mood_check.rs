//! Morale through a season (people gaps 2 and 8, `folk::season_mood`): a
//! world plays on from its file to 1 March of the next year, and the mood of
//! its players and rooms is read in August, October, December and January
//! by how their teams did, with who lost a job, the "lost the locker room"
//! stories, the portal and the head coaches who changed.
//!
//! `mood_check build <file> [scale] [history years] [seed]` makes a world
//! and stops on 1 July; `mood_check run <file>` plays it on, its
//! college and NFL games on the engine.

use afm_engine::calendar::Date;
use afm_engine::player::PlayingTime;
use afm_engine::world::folk::season_mood;
use afm_engine::world::storylines::K;
use afm_engine::world::{World, WorldOptions};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::time::Instant;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// A room on a day: its team (its level and number), level, wins and losses, team mood and men.
struct Room {
    team: (&'static str, usize),
    level: &'static str,
    won: f64,
    mood: f64,
    men: Vec<usize>,
}

fn rooms(w: &World) -> Vec<Room> {
    let mut out = Vec::new();
    let share = |a: u32, b: u32| if a + b > 0 { a as f64 / (a + b) as f64 } else { 0.5 };
    for (k, p) in w.programs.iter().enumerate().filter(|(_, p)| p.plays(w.year) && !p.roster.is_empty()) {
        let level = if p.division.name() == "FBS" { "FBS" } else { "other college" };
        let (mood, r) = (p.team_mood as f64, w.college_record(k));
        out.push(Room { team: (level, k), level, won: share(r.wins, r.losses), mood, men: p.roster.clone() });
    }
    for (t, c) in w.clubs.iter().enumerate().filter(|x| !x.1.roster.is_empty()) {
        let r = w.nfl_record(t);
        out.push(Room {
            team: ("NFL", t),
            level: "NFL",
            won: share(r.0, r.1),
            mood: c.team_mood as f64,
            men: c.roster.clone(),
        });
    }
    // A school keeps no room of its own: the mean of its boys.
    for (h, s) in w.high_schools.iter().enumerate().filter(|x| !x.1.roster.is_empty()) {
        let (a, b) = w.hs_record(h).unwrap_or((0, 0));
        let mood = mean(&s.roster.iter().map(|&i| w.people[i].mood as f64).collect::<Vec<_>>());
        out.push(Room {
            team: ("high school", h),
            level: "high school",
            won: share(a, b),
            mood,
            men: s.roster.clone(),
        });
    }
    out
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// How closely two lists move together.
fn corr(a: &[f64], b: &[f64]) -> f64 {
    let (x, y) = (mean(a), mean(b));
    let (mut n, mut p, mut q) = (0.0, 0.0, 0.0);
    for (i, j) in a.iter().zip(b) {
        n += (i - x) * (j - y);
        p += (i - x).powi(2);
        q += (j - y).powi(2);
    }
    n / (p * q).sqrt().max(1e-9)
}

fn show(w: &World, rooms: &[Room], first: &HashMap<u32, f32>) {
    println!("\n{:?}", w.today);
    println!(
        "level          record          teams  mood   change  trust  unhappy  very   same   room mood (low, mean, high)"
    );
    for level in ["FBS", "other college", "NFL", "high school"] {
        let of: Vec<&Room> = rooms.iter().filter(|r| r.level == level).collect();
        for (name, lo, hi) in
            [("a quarter or less", -1.0, 0.25), ("between", 0.25, 0.75), ("three quarters+", 0.75, 2.0)]
        {
            let v: Vec<&&Room> = of
                .iter()
                .filter(|r| {
                    if hi > 1.0 {
                        r.won >= lo
                    } else if lo < 0.0 {
                        r.won <= hi
                    } else {
                        r.won > lo && r.won < hi
                    }
                })
                .collect();
            if v.is_empty() {
                continue;
            }
            let men: Vec<usize> = v.iter().flat_map(|r| r.men.iter().copied()).collect();
            let moods: Vec<f64> = men.iter().map(|&i| w.people[i].mood as f64).collect();
            let n = moods.len().max(1) as f64;
            let then: Vec<f64> = men
                .iter()
                .filter_map(|&i| first.get(&w.people[i].player.id).map(|m| w.people[i].mood as f64 - *m as f64))
                .collect();
            let same = then.iter().filter(|x| x.abs() < 1e-6).count() as f64 / then.len().max(1) as f64;
            let room: Vec<f64> = v.iter().map(|r| r.mood).collect();
            println!(
                "{level:<14} {name:<18} {:>4} {:>6.3} {:>7.3} {:>6.3} {:>6.1}% {:>5.1}% {:>5.1}%   {:.2} {:.2} {:.2}",
                v.len(),
                mean(&moods),
                mean(&then),
                mean(&men.iter().map(|&i| w.people[i].trust as f64).collect::<Vec<_>>()),
                100.0 * moods.iter().filter(|&&m| m < -0.15).count() as f64 / n,
                100.0 * moods.iter().filter(|&&m| m < -0.3).count() as f64 / n,
                100.0 * same,
                room.iter().copied().fold(9.0, f64::min),
                mean(&room),
                room.iter().copied().fold(-9.0, f64::max),
            );
        }
        let (a, b): (Vec<f64>, Vec<f64>) = of.iter().map(|r| (r.won, r.mood)).unzip();
        println!("{level:<14} record and room mood move together: {:.2}", corr(&a, &b));
    }
    // The men whose games changed their place.
    let mut by: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    let mut kept: BTreeMap<&str, usize> = BTreeMap::new();
    for r in rooms {
        for &i in &r.men {
            let Some((base, now)) = season_mood::place(w, i) else { continue };
            let Some(m) = first.get(&w.people[i].player.id) else { continue };
            let d = (w.people[i].mood - m) as f64;
            if base == PlayingTime::Starter && now == PlayingTime::Starter {
                *kept.entry(r.level).or_default() += 1;
            } else if base == PlayingTime::Starter {
                by.entry(r.level).or_default().push(d);
            }
        }
    }
    for (l, v) in by {
        println!(
            "{l}: {} started the season and lost the job ({} kept it), their mood moved {:.3} since August",
            v.len(),
            kept.get(l).copied().unwrap_or(0),
            mean(&v)
        );
    }
    // The men unhappy at the first look and still there: whether anyone got
    // through to them (`folk::talks::ai_talks`).
    for level in ["FBS", "other college", "NFL", "high school"] {
        let v: Vec<(f64, f64, f64)> = rooms
            .iter()
            .filter(|r| r.level == level)
            .flat_map(|r| r.men.iter())
            .filter_map(|&i| {
                let p = &w.people[i];
                let m = first.get(&p.player.id).filter(|m| **m < -0.3)?;
                Some((*m as f64, p.mood as f64, p.trust as f64))
            })
            .collect();
        let of = |f: fn(&(f64, f64, f64)) -> f64| mean(&v.iter().map(f).collect::<Vec<_>>());
        println!(
            "{level}: {} unhappy in August still there, mood {:.3} then, {:.3} now, trust {:.3}, {:.0}% still under -0.3",
            v.len(),
            of(|x| x.0),
            of(|x| x.1),
            of(|x| x.2),
            100.0 * v.iter().filter(|x| x.1 < -0.3).count() as f64 / v.len().max(1) as f64
        );
    }
    let left = &w.folk.ties.gone;
    println!("a close friend lost in the last four weeks: {} men", {
        let mut ids: Vec<u32> = left.iter().map(|g| g.0).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.len()
    });
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let num = |k: usize, d: f64| args.get(k).and_then(|s| s.parse().ok()).unwrap_or(d);
    let file = Path::new(args.get(2).expect("a world file"));
    let t = Instant::now();
    if args[1] == "build" {
        let mut w = World::new(WorldOptions {
            seed: num(5, 733.0) as u32,
            scale: num(3, 0.03),
            history_years: num(4, 1.0) as u32,
            engine_from: Some(2100),
            hs_engine_years: Some(0),
            ..Default::default()
        });
        let to = Date::ymd(if w.today.month() >= 7 { w.today.year() + 1 } else { w.today.year() }, 7, 1);
        // The season to come is set up in spring, on the engine.
        w.options.engine_from = Some(to.year());
        while w.today < to {
            w.advance_day();
        }
        afm_engine::save::write_world(&w, file, "mood_check", "", None).expect("the world file");
        println!("built to {:?} in {:.0} s", w.today, t.elapsed().as_secs_f64());
        return;
    }
    let mut w: World = afm_engine::save::read_world(file).expect("a world file");
    let year = w.today.year();
    let heads = |w: &World| -> Vec<Option<usize>> {
        w.programs.iter().map(|p| p.head_coach).chain(w.nfl.iter().map(|t| t.head_coach)).collect()
    };
    let was = heads(&w);
    let looks = [(year, 8, 28), (year, 10, 1), (year, 12, 3), (year + 1, 1, 5), (year + 1, 3, 1)];
    let mut first: HashMap<u32, f32> = HashMap::new();
    let mut rifts: BTreeMap<u32, String> = BTreeMap::new();
    let mut last: HashMap<(&str, usize), f64> = HashMap::new();
    for (k, &(y, m, d)) in looks.iter().enumerate() {
        while w.today < Date::ymd(y, m, d) {
            w.advance_day();
            for s in w.storylines.open.iter().filter(|s| s.kind == K::RoomRift.id()) {
                rifts.entry(s.id).or_insert_with(|| format!("{:?} from {:?}", s.team, s.opened));
            }
        }
        if k == 0 {
            first = w.people.iter().map(|p| (p.player.id, p.mood)).collect();
        }
        let mut now = rooms(&w);
        // Once the books close the records reset: the season's stay.
        if k > 2 {
            for r in &mut now {
                r.won = last.get(&r.team).copied().unwrap_or(r.won);
            }
        }
        show(&w, &now, &first);
        if k == 2 {
            last = now.iter().map(|r| (r.team, r.won)).collect();
        }
        println!("{:.0} s", t.elapsed().as_secs_f64());
    }
    println!("\nlost the locker room: {} stories", rifts.len());
    for r in rifts.values() {
        println!("  {r}");
    }
    let portal: Vec<_> = w.recruiting_log.portal.iter().filter(|r| r.year >= year).collect();
    let fbs = portal.iter().filter(|r| r.from.name() == "FBS").count();
    println!("portal entries: {} ({fbs} from FBS)", portal.len());
    let now = heads(&w);
    let n = w.programs.len();
    let gone = |a: &[Option<usize>], b: &[Option<usize>]| a.iter().zip(b).filter(|(x, y)| x != y).count();
    println!("head coaches changed: college {}, NFL {}", gone(&was[..n], &now[..n]), gone(&was[n..], &now[n..]));
}
