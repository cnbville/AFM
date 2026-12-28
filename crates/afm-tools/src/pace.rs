//! How fast men move on a pass and with the ball, read from the frames the
//! way NFL player tracking was (`data/real-world/scripts/route_speed.py`).

use crate::league::test_league;
use crate::schedule::league_pair;
use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::game::stats::PlayType;
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};

/// Tenths of a second after the snap the read stops at.
pub const STEPS: [usize; 8] = [0, 5, 10, 15, 20, 25, 30, 35];

/// The groups, and the route names or jobs of the engine in each. Wide
/// receivers only on routes.
pub const ROUTES: [(&str, &[&str]); 10] = [
    ("go", &["go", "fade", "seam"]),
    ("post", &["post"]),
    ("corner", &["corner"]),
    ("in", &["dig", "in"]),
    ("out", &["out"]),
    ("hitch", &["hitch", "curl", "comeback"]),
    ("cross", &["drag", "over", "crosser"]),
    ("man corner", &["man"]),
    ("deep corner", &["deep"]),
    ("deep safety", &["deep"]),
];

/// One group: the middle man's and the top tenth's yards past the line and
/// speed at each of `STEPS`.
#[derive(Default)]
pub struct Men {
    pub men: usize,
    pub depth: Vec<f64>,
    pub deep: Vec<f64>,
    pub speed: Vec<f64>,
    pub fast: Vec<f64>,
}

pub struct Read {
    pub men: BTreeMap<&'static str, Men>,
    /// Top speeds: the middle and the top tenth, and how many.
    pub tops: Vec<(String, (f64, f64, usize))>,
    /// Seconds to the throw, air yards, the shares 20 and 30 yards and more.
    pub throw: (f64, f64, f64, f64),
    /// Round the catch by yards in the air (`BANDS`): the means of
    /// `route_speed.json`'s `round_the_catch`, in the order of `CATCH`.
    pub catch: Vec<(usize, [f64; 7])>,
}

pub const BANDS: [(&str, f64, f64); 3] = [("0 to 9", 0.0, 10.0), ("10 to 19", 10.0, 20.0), ("20 and more", 20.0, 99.0)];
pub const CATCH: [&str; 7] =
    ["room_at_throw", "room_there", "caught_room", "his_speed", "nearest_speed", "within_5", "yac"];

type Sample = (&'static str, usize, f64, f64);

fn quantile(v: &mut [f64], q: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::same_cmp);
    v[((v.len() - 1) as f64 * q).round() as usize]
}

/// One game's men, top speeds, throws (time and depth) and the room round
/// each catch.
type OneGame = (Vec<Sample>, Vec<(&'static str, f64)>, Vec<(f64, f64)>, Vec<(usize, [f64; 7])>);

pub fn read(level: Level, games: usize, seed: u32) -> Read {
    let teams = test_league(level, 32, seed);
    let positions: HashMap<u32, Position> =
        teams.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.position))).collect();
    let all: Vec<OneGame> = (0..games)
        .into_par_iter()
        .map(|g| {
            let (h, v) = league_pair(g, teams.len());
            let mut s = GameSetup::new(&teams[h], &teams[v], level, 77_000 + g as u64);
            s.record = true;
            s.routes = true;
            let r = play_game(&s);
            let (mut men, mut tops, mut throws, mut catch) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for (n, frames) in &r.frames {
                let Some(p) = r.stats.plays.iter().find(|p| p.n == *n) else { continue };
                if p.nullified || frames.len() < 6 {
                    continue;
                }
                let line = 100.0 - p.yardline_100;
                let at = |f: usize, id: u32| {
                    frames.get(f)?.players.iter().find(|q| q.0 == id).map(|q| (q.1 as f64, q.2 as f64))
                };
                // Speed at a frame: how far he goes over the tenth on each
                // side of it, as tracking smooths it.
                let speed = |f: usize, id: u32| {
                    let (a, b) = (at(f.saturating_sub(1), id)?, at(f + 1, id)?);
                    let dt = frames[f + 1].t - frames[f.saturating_sub(1)].t;
                    (dt > 0.05).then(|| (b.0 - a.0).same_hypot(b.1 - a.1) / dt)
                };
                let top = |id: u32, from: usize, to: usize| {
                    (from..to.min(frames.len().saturating_sub(1))).filter_map(|f| speed(f, id)).fold(0.0, f64::max)
                };
                let runs = p.kind == PlayType::Run;
                if let Some(id) = p.carrier.filter(|_| runs && !p.call.to_lowercase().contains("kneel")) {
                    let name = match p.yards {
                        y if (10.0..20.0).contains(&y) => "runner, 10 to 19 yards",
                        y if (20.0..40.0).contains(&y) => "runner, 20 to 39 yards",
                        y if y >= 40.0 => "runner, 40 yards or more",
                        _ => "",
                    };
                    if !name.is_empty() {
                        tops.push((name, top(id, 0, frames.len())));
                    }
                    if p.yards >= 20.0 {
                        for &d in &p.on_field[1] {
                            if matches!(positions.get(&d), Some(Position::CB | Position::S)) {
                                tops.push(("back chasing a run of 20 or more", top(d, 0, frames.len())));
                            }
                        }
                    }
                }
                let call = p.call.to_lowercase();
                if p.kind != PlayType::Pass
                    || p.throw_away
                    || p.target.is_none()
                    || ["screen", "bubble", "tunnel", "rpo", "hail mary"].iter().any(|s| call.contains(s))
                {
                    continue;
                }
                throws.push((p.time_to_throw, p.air_yards));
                if let (Some(id), Some(b)) = (p.target, BANDS.iter().position(|b| (b.1..b.2).contains(&p.air_yards))) {
                    let out = (p.time_to_throw * 10.0).round() as usize + 1;
                    let there = (out..frames.len()).find(|&f| frames[f].ball_mode != frames[out].ball_mode);
                    // The nearest defender, how many are within 5 yards, and
                    // who he is.
                    let near = |f: usize| {
                        let me = at(f, id)?;
                        let room = |d: &u32| at(f, *d).map(|q| ((q.0 - me.0).same_hypot(q.1 - me.1), *d));
                        let all: Vec<(f64, u32)> = p.on_field[1].iter().filter_map(room).collect();
                        let n = all.iter().filter(|q| q.0 < 5.0).count() as f64;
                        all.into_iter().min_by(|a, b| a.0.same_cmp(&b.0)).map(|q| (q.0, q.1, n))
                    };
                    if let Some(f) = there
                        && let (Some(a), Some(c)) = (near(out - 1), near(f))
                    {
                        let mut row = [a.0, c.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN];
                        if p.complete {
                            row[2..].copy_from_slice(&[
                                c.0,
                                speed(f, id).unwrap_or(f64::NAN),
                                speed(f, c.1).unwrap_or(f64::NAN),
                                c.2,
                                p.yac,
                            ]);
                        }
                        catch.push((b, row));
                    }
                }
                if !(1.5..=4.5).contains(&p.time_to_throw) {
                    continue;
                }
                let gone = (p.time_to_throw * 10.0).round() as usize;
                for &(id, job) in &p.pass_jobs {
                    let pos = positions.get(&id).copied();
                    let Some(&(name, _)) = ROUTES.iter().find(|(name, jobs)| {
                        jobs.contains(&job)
                            && match *name {
                                "man corner" | "deep corner" => pos == Some(Position::CB),
                                "deep safety" => pos == Some(Position::S),
                                _ => pos == Some(Position::WR),
                            }
                    }) else {
                        continue;
                    };
                    for (n, &k) in STEPS.iter().enumerate() {
                        if k > gone {
                            break;
                        }
                        if let (Some(a), Some(v)) = (at(k, id), speed(k, id)) {
                            men.push((name, n, a.0 - line, v));
                        }
                    }
                }
                let Some(id) = p.target else { continue };
                if p.air_yards >= 20.0 && positions.get(&id) == Some(&Position::WR) {
                    let end = (0..frames.len())
                        .skip(gone + 1)
                        .find(|&f| frames[f].ball_mode != frames[gone + 1].ball_mode)
                        .unwrap_or(frames.len());
                    tops.push(("receiver under a ball of 20 or more", top(id, 0, end)));
                    for d in p.pass_jobs.iter().filter(|j| j.1 == "man" && positions.get(&j.0) == Some(&Position::CB)) {
                        if p.man_routes.iter().any(|r| r.receiver == id && r.man == d.0) {
                            tops.push(("corner on him in man", top(d.0, 0, end)));
                        }
                    }
                }
                if p.complete && p.yards >= 25.0 && p.air_yards < 15.0 {
                    tops.push(("catch and run of 25 or more", top(id, 0, frames.len())));
                }
            }
            (men, tops, throws, catch)
        })
        .collect();
    let mut by: BTreeMap<&'static str, Vec<[Vec<f64>; 2]>> =
        ROUTES.iter().map(|r| (r.0, vec![Default::default(); STEPS.len()])).collect();
    let mut tops: BTreeMap<&'static str, Vec<f64>> = BTreeMap::new();
    let mut throws = Vec::new();
    let mut catch = vec![(0, [(0.0, 0usize); 7]); BANDS.len()];
    for (men, t, th, c) in all {
        for (b, row) in c {
            catch[b].0 += 1;
            for (sum, x) in catch[b].1.iter_mut().zip(row).filter(|(_, x)| !x.is_nan()) {
                *sum = (sum.0 + x, sum.1 + 1);
            }
        }
        for (name, n, depth, speed) in men {
            let v = &mut by.get_mut(name).expect("a group")[n];
            v[0].push(depth);
            v[1].push(speed);
        }
        t.into_iter().for_each(|(name, v)| tops.entry(name).or_default().push(v));
        throws.extend(th);
    }
    let n = throws.len().max(1) as f64;
    let share = |lo: f64| throws.iter().filter(|t| t.1 >= lo).count() as f64 / n;
    Read {
        men: by
            .into_iter()
            .map(|(name, mut v)| {
                let mut m = Men { men: v[0][0].len(), ..Men::default() };
                for q in &mut v {
                    m.depth.push(quantile(&mut q[0], 0.5));
                    m.deep.push(quantile(&mut q[0], 0.9));
                    m.speed.push(quantile(&mut q[1], 0.5));
                    m.fast.push(quantile(&mut q[1], 0.9));
                }
                (name, m)
            })
            .collect(),
        tops: tops
            .into_iter()
            .map(|(k, mut v)| (k.to_string(), (quantile(&mut v, 0.5), quantile(&mut v, 0.9), v.len())))
            .collect(),
        throw: (
            throws.iter().map(|t| t.0).sum::<f64>() / n,
            throws.iter().map(|t| t.1).sum::<f64>() / n,
            share(20.0),
            share(30.0),
        ),
        catch: catch.into_iter().map(|(n, v)| (n, v.map(|(x, k)| x / k.max(1) as f64))).collect(),
    }
}
