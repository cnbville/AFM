//! How hard a man goes when the ball isn't his, beside the usual man
//! (Cain's personality answer 6, 26 December 2026).
//!
//! Better players also play harder: over a world's men at one level and
//! position, Motor climbs about three quarters of a point with each point
//! of overall, as straight at the top as at the bottom. So one mark a level
//! told a coach only how good a man was, and it stood far over most men (six
//! in ten at one school read as the worst there is). Read beside the men as
//! good as he is, it tells what his grade doesn't: of two men with one
//! grade, who runs when the play goes away from him.
//!
//! The world's own men set the line, read again each week, since how hard a
//! level plays drifts with the world.

use std::sync::{Arc, Mutex};

use rayon::prelude::*;

use super::film::words;
use crate::attributes::Attr;
use crate::player::Level;
use crate::positions::Position;
use crate::world::{Person, Stage, World, division_level};

const LEVELS: usize = 5;
const SPOTS: usize = Position::ALL.len();
/// Fewer men than this at a position are read with the rest of their level.
const ENOUGH: f64 = 40.0;

/// What men of a level at a position give, by how good they are.
#[derive(Clone, Copy, Debug)]
struct Line {
    /// The usual man's Motor at `at` overall, and how it climbs from there.
    motor: f64,
    at: f64,
    climb: f64,
    /// How far men as good as each other sit apart.
    spread: f64,
}

/// The week's lines, by level and position.
struct Lines([[Line; SPOTS]; LEVELS]);

/// The lines of the week they were read in. Not saved.
#[derive(Default)]
pub(crate) struct Memo(Mutex<Option<(i32, Arc<Lines>)>>);

/// Sums for one line: men, overall, Motor and their products.
type Sums = [f64; 6];

fn add(a: &mut Sums, b: &Sums) {
    a.iter_mut().zip(b).for_each(|(x, y)| *x += y);
}

/// The line through `s`, or None for too few men.
fn fit(s: &Sums) -> Option<Line> {
    let [n, x, y, xx, xy, yy] = *s;
    if n < ENOUGH {
        return None;
    }
    let (at, motor) = (x / n, y / n);
    let (vx, vy, c) = (xx / n - at * at, yy / n - motor * motor, xy / n - at * motor);
    let climb = if vx > 1.0 { c / vx } else { 0.0 };
    Some(Line { motor, at, climb, spread: (vy - climb * c).max(0.0).sqrt().max(1.0) })
}

/// The level a man plays or played at; a man between teams reads with the
/// level he is looking for a place in.
fn level(w: &World, p: &Person) -> Level {
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => Level::HS,
        Stage::College | Stage::Declared => p.college.map_or(Level::FBS, |c| division_level(w.programs[c].division)),
        _ => Level::NFL,
    }
}

/// A man who plays somewhere today.
fn plays(p: &Person) -> bool {
    match p.stage {
        Stage::HighSchool => true,
        Stage::College => p.college.is_some(),
        Stage::Pro => p.pro.as_ref().is_some_and(|c| c.team.is_some()),
        _ => false,
    }
}

/// A kicker's, a punter's and a snapper's effort is about his own few plays.
fn field(k: usize) -> bool {
    super::nature::on_film(Position::ALL[k])
}

fn read(w: &World) -> Lines {
    const PART: usize = 4096;
    // Whole parts added up in the people's own order: one world, one line.
    let parts: Vec<Vec<[Sums; SPOTS]>> = w
        .people
        .par_chunks(PART)
        .map(|people| {
            let mut t = vec![[[0.0; 6]; SPOTS]; LEVELS];
            for p in people.iter().filter(|p| plays(p)) {
                let (x, y) = (p.player.overall(), p.player.attributes.get(Attr::Motor));
                add(&mut t[level(w, p) as usize][p.player.position.index()], &[1.0, x, y, x * x, x * y, y * y]);
            }
            t
        })
        .collect();
    let mut sums = vec![[[0.0; 6]; SPOTS]; LEVELS];
    for part in &parts {
        for (a, b) in sums.iter_mut().flatten().zip(part.iter().flatten()) {
            add(a, b);
        }
    }
    let stage = |l: usize| match l {
        0 => Stage::HighSchool,
        4 => Stage::Pro,
        _ => Stage::College,
    };
    Lines(std::array::from_fn(|l| {
        let mut all = [0.0; 6];
        (0..SPOTS).filter(|&k| field(k)).for_each(|k| add(&mut all, &sums[l][k]));
        // A level with hardly anybody in it reads the film room's mark.
        let mark = words::mark(stage(l), Attr::Motor);
        let rest = fit(&all).unwrap_or(Line { motor: mark, at: mark, climb: 0.0, spread: words::BAND });
        std::array::from_fn(|k| fit(&sums[l][k]).unwrap_or(rest))
    }))
}

/// How far a Motor of `motor` sits over the usual man's at his level and
/// position who is as good as `overall`, in spreads (`words::band_at`).
pub(crate) fn over_usual(w: &World, p: &Person, overall: f64, motor: f64) -> f64 {
    let week = w.today.0.div_euclid(7);
    let lines = {
        let mut m = w.usual_effort.0.lock().unwrap_or_else(|e| e.into_inner());
        match m.as_ref().filter(|x| x.0 == week) {
            Some((_, l)) => l.clone(),
            None => {
                let l = Arc::new(read(w));
                *m = Some((week, l.clone()));
                l
            }
        }
    };
    let l = lines.0[level(w, p) as usize][p.player.position.index()];
    (motor - l.motor - l.climb * (overall - l.at)) / l.spread
}

/// How far over the usual man's a rating a look shows is, in spreads:
/// effort beside the men as good as he is, the rest against the level's
/// mark (`words::mark`).
pub(crate) fn stands(w: &World, p: &Person, a: Attr, rating: f64) -> f64 {
    if a == Attr::Motor {
        over_usual(w, p, p.player.overall(), rating)
    } else {
        (rating - words::mark(p.stage, a)) / words::BAND
    }
}
