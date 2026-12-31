//! What a man is like, beside the usual man (Cain's personality answer 6,
//! 26 December 2026): his effort, discipline, toughness, composure,
//! concentration, competitiveness and physicality (`LIKE`).
//!
//! Better players also play harder, calmer and cleaner: over a world's men
//! at one level and position each of these climbs about three quarters of a
//! point with each point of overall, as straight at the top as at the
//! bottom. And a position has its own usual man: an NFL quarterback's
//! Composure sits near 60, a tackle's near 20. So one mark a level told a
//! coach only how good a man was and where he lined up, and it stood far
//! over most men: eight in ten in the NFL read as the worst there is, and
//! more below it. Read beside the men as good as he is, a rating tells what
//! his grade doesn't: of two men with one grade, who runs when the play goes
//! away from him, who keeps his head, who draws the flags.
//!
//! The world's own men set the lines, read again each week, since where a
//! level sits drifts with the world. They only pick words and answer the
//! film room's questions: no game, grade or growth reads them.

use std::sync::{Arc, Mutex};

use rayon::prelude::*;

use super::film::words;
use crate::attributes::Attr;
use crate::player::Level;
use crate::positions::Position;
use crate::world::{Person, Stage, World, division_level};

const LEVELS: usize = 5;
const SPOTS: usize = Position::ALL.len();
/// The ratings that say what a man is like, not what he is taught.
const LIKE: [Attr; 7] = [
    Attr::Motor,
    Attr::Discipline,
    Attr::Toughness,
    Attr::Composure,
    Attr::Concentration,
    Attr::Competitiveness,
    Attr::Physicality,
];
/// Fewer men than this at a level and position are read with the position's
/// men at every level (a small world's small colleges). The NFL's 32
/// kickers stand on their own.
const ENOUGH: f64 = 25.0;

/// What men of a level at a position are like, by how good they are.
#[derive(Clone, Copy, Debug)]
struct Line {
    /// The usual man's rating at `at` overall, and how it climbs from there.
    rating: f64,
    at: f64,
    climb: f64,
    /// How far men as good as each other sit apart.
    spread: f64,
}

impl Line {
    /// The usual man's rating among men of `overall`.
    fn usual(&self, overall: f64) -> f64 {
        self.rating + self.climb * (overall - self.at)
    }
}

/// The week's lines, by level, position and rating (`LIKE`).
struct Lines(Vec<[[Line; LIKE.len()]; SPOTS]>);

/// The lines of the week they were read in. Not saved.
#[derive(Default)]
pub(crate) struct Memo(Mutex<Option<(i32, Arc<Lines>)>>);

/// Sums for one line: men, overall, the rating and their products.
type Sums = [f64; 6];
type Table = Vec<[[Sums; LIKE.len()]; SPOTS]>;

fn add(a: &mut Sums, b: &Sums) {
    a.iter_mut().zip(b).for_each(|(x, y)| *x += y);
}

/// The line through `s`, or None for too few men.
fn fit(s: &Sums) -> Option<Line> {
    let [n, x, y, xx, xy, yy] = *s;
    if n < ENOUGH {
        return None;
    }
    let (at, rating) = (x / n, y / n);
    let (vx, vy, c) = (xx / n - at * at, yy / n - rating * rating, xy / n - at * rating);
    let climb = if vx > 1.0 { c / vx } else { 0.0 };
    Some(Line { rating, at, climb, spread: (vy - climb * c).max(0.0).sqrt().max(1.0) })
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

fn read(w: &World) -> Lines {
    const PART: usize = 4096;
    let empty = || -> Table { vec![[[[0.0; 6]; LIKE.len()]; SPOTS]; LEVELS] };
    // Whole parts added up in the people's own order: one world, one line.
    let parts: Vec<Table> = w
        .people
        .par_chunks(PART)
        .map(|people| {
            let mut t = empty();
            for p in people.iter().filter(|p| plays(p)) {
                let x = p.player.overall();
                let at = &mut t[level(w, p) as usize][p.player.position.index()];
                for (s, a) in at.iter_mut().zip(LIKE) {
                    let y = p.player.attributes.get(a);
                    add(s, &[1.0, x, y, x * x, x * y, y * y]);
                }
            }
            t
        })
        .collect();
    let mut sums = empty();
    for part in &parts {
        for (a, b) in sums.iter_mut().flatten().flatten().zip(part.iter().flatten().flatten()) {
            add(a, b);
        }
    }
    // A position hardly anybody plays anywhere reads the level's one mark.
    let bare = |l: usize| {
        let mark = words::level_mark(match l {
            0 => Stage::HighSchool,
            4 => Stage::Pro,
            _ => Stage::College,
        });
        Line { rating: mark, at: mark, climb: 0.0, spread: words::BAND }
    };
    let everywhere = |k: usize, a: usize| {
        let mut all = [0.0; 6];
        sums.iter().for_each(|l| add(&mut all, &l[k][a]));
        fit(&all)
    };
    Lines(
        (0..LEVELS)
            .map(|l| {
                std::array::from_fn(|k| {
                    std::array::from_fn(|a| fit(&sums[l][k][a]).or_else(|| everywhere(k, a)).unwrap_or_else(|| bare(l)))
                })
            })
            .collect(),
    )
}

/// The usual man's line for a rating that says what a man is like, at his
/// level and position; None for a skill or a body rating.
fn line(w: &World, p: &Person, a: Attr) -> Option<Line> {
    let k = LIKE.iter().position(|&x| x == a)?;
    let week = w.today.0.div_euclid(7);
    let memo = || w.usual_men.0.lock().unwrap_or_else(|e| e.into_inner());
    let kept = memo().as_ref().filter(|x| x.0 == week).map(|x| x.1.clone());
    // Read with the lock let go: it is worked out on every core.
    let lines = kept.unwrap_or_else(|| {
        let l = Arc::new(read(w));
        *memo() = Some((week, l.clone()));
        l
    });
    Some(lines.0[level(w, p) as usize][p.player.position.index()][k])
}

/// What the usual man at his level and position who is as good as `overall`
/// has in a rating that says what a man is like; None for a skill or a body
/// rating.
pub(crate) fn usual(w: &World, p: &Person, overall: f64, a: Attr) -> Option<f64> {
    line(w, p, a).map(|l| l.usual(overall))
}

/// How far over the usual man's a rating a look shows is, in spreads
/// (`words::band_at`): what a man is like beside the men as good as he is
/// (`overall`), a skill or a body rating against the level's mark
/// (`words::level_mark`), since how good he is is what those say.
pub(crate) fn over_usual(w: &World, p: &Person, overall: f64, a: Attr, rating: f64) -> f64 {
    match line(w, p, a) {
        Some(l) => (rating - l.usual(overall)) / l.spread,
        None => (rating - words::level_mark(p.stage)) / words::BAND,
    }
}

/// The same for the man in front of you.
pub(crate) fn stands(w: &World, p: &Person, a: Attr, rating: f64) -> f64 {
    over_usual(w, p, p.player.overall(), a, rating)
}
