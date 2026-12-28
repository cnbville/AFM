//! What the public makes of a prospect's workouts. Real boards and mocks
//! move on the combine and the pro days: Dillon Thieneman went from 40th to
//! 13th on the consensus after the 2026 combine, Tyler Booker from 19th to
//! 32nd in 2025, while most men hardly moved. Before, nothing between
//! December's read and the draft read a workout, so no public board did
//! either.
//!
//! The public reads the published results and nothing else: the six drills
//! and the scale, against the real combine men at his position
//! (`data/real-world/workout_stock.csv`, how each drill has gone with where
//! men were picked, weight allowed for). A man moves by what his day was
//! worth over what men ranked where he was ranked usually run, so a first-
//! rounder who tests like one stays put. A man who skips a drill, or the
//! day, is neither helped nor hurt by it. The clubs don't read this: each
//! files the day itself (`pro::scouts::combine`).

use crate::same::Same;
use std::sync::LazyLock;

use super::Kind;
use crate::body::Combine;
use crate::calendar::Date;
use crate::positions::{POSITION_COUNT, Position};
use crate::world::draft_scale::pro_spot;
use crate::world::{Stage, World};

/// A prospect's published workout, as the public read it that day.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Workout {
    pub date: Date,
    /// At his school's pro day; otherwise at the combine.
    pub pro_day: bool,
    /// Where he worked out: his position to the clubs that day.
    pub pos: Position,
    pub weight: f64,
    pub results: Combine,
    /// What the day was worth over what men the public ranked where it had
    /// him run, in log places (0.69 halves his place).
    pub stock: f64,
}

/// A drill at a position: the average at the position's own weight, what a
/// pound changes, the spread around it, and what a spread better has been
/// worth, in log picks.
#[derive(Clone, Copy, Default)]
struct Norm {
    weight: f64,
    mean: f64,
    per_lb: f64,
    sd: f64,
    worth: f64,
}

/// The drills in the table's order, and whether a lower number is better.
const DRILLS: [(&str, bool); 6] =
    [("forty", true), ("bench", false), ("vertical", false), ("broad_jump", false), ("cone", true), ("shuttle", true)];

static NORMS: LazyLock<[[Norm; 6]; POSITION_COUNT]> = LazyLock::new(|| {
    let mut out = [[Norm::default(); 6]; POSITION_COUNT];
    for line in include_str!("../../../../../data/real-world/workout_stock.csv").lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        let pos = Position::ALL.iter().find(|p| p.name() == f[0]).expect("a position in workout_stock.csv");
        let drill = DRILLS.iter().position(|d| d.0 == f[2]).expect("a drill in workout_stock.csv");
        let num = |k: usize| f[k].parse::<f64>().expect("a number in workout_stock.csv");
        out[pos.index()][drill] = Norm { weight: num(1), mean: num(3), per_lb: num(4), sd: num(5), worth: num(6) };
    }
    out
});

/// What men picked at a place have shown over the average combine man, in
/// log picks: `EXPECTED.0 - EXPECTED.1 * ln(place)` (nflverse, the 2005 to
/// 2025 drafts; `workout_stock.json`).
const EXPECTED: (f64, f64) = (0.939, 0.195);

/// How far the public moves a man for a day's stock, in log places: right
/// after it (the two together), and what is left once the talk settles by
/// the draft. Sized so the top 40's three biggest movers each way go as far
/// as the real boards' (2025 and 2026: a spread of about 0.4 after the
/// combine, workouts and everything else), about half of it kept, as the
/// 2026 risers kept a third to a half. Proposed, not confirmed.
const SETTLED: f64 = 0.5;
const BUZZ: f64 = 0.4;
const BUZZ_DAYS: f64 = 21.0;
/// Points on the public's scale to a log place: how fast its scores fall
/// down its first 100 (3.1 to 3.3 on a full-size class, `workout_check`).
/// Proposed, not confirmed.
const POINTS: f64 = 3.2;
/// The move the public talks about, in log places: about one place in five.
/// Proposed, not confirmed.
const TALKED: f64 = 0.2;

/// Hand times on a pro day's track run quicker than the combine's
/// (`file::tests`), and everyone who reads a pro day adds it back.
const HAND_TIME: f64 = 0.05;

impl Workout {
    /// What each drill was worth, in log picks, over the average combine man
    /// of his position and weight.
    fn drills(&self) -> [f64; 6] {
        let c = &self.results;
        let forty = c.forty + if self.pro_day { HAND_TIME } else { 0.0 };
        let r = [forty, c.bench, c.vertical, c.broad, c.cone, c.shuttle];
        std::array::from_fn(|k| {
            let n = NORMS[self.pos.index()][k];
            if n.sd <= 0.0 || r[k] <= 0.0 {
                return 0.0;
            }
            let z = (r[k] - n.mean - n.per_lb * (self.weight - n.weight)) / n.sd;
            n.worth * if DRILLS[k].1 { -z } else { z }
        })
    }

    /// The whole day against the combine men of his position, whatever his
    /// rank, in log picks.
    pub fn worth(&self) -> f64 {
        self.drills().iter().sum()
    }
}

/// Files one published workout for each man, against where the public had
/// him that morning. Kickers, punters and snappers have no drills to read.
fn publish(w: &mut World, men: &[usize], date: Date, kind: Kind) {
    if men.is_empty() {
        return;
    }
    let ranks = super::board::public_ranks(w);
    let scale = w.options.scale;
    let year = w.year;
    for &i in men {
        let p = &w.people[i];
        let (id, pos) = (p.player.id, pro_spot(p));
        let Some(&rank) = ranks.get(&id) else { continue };
        if pos.is_specialist() {
            continue;
        }
        let results = super::file::tests(&p.player, kind, year);
        let weight = crate::body::body_now(&p.player).weight;
        let mut day = Workout { date, pro_day: kind == Kind::ProDay, pos, weight, results, stock: 0.0 };
        // A small world's class is a share of a real one.
        let place = ((rank + 1) as f64 / scale).max(1.0);
        day.stock = day.worth() - (EXPECTED.0 - EXPECTED.1 * place.same_ln());
        w.scouting.predraft.workouts.insert(id, day);
    }
}

/// The combine's results come out: everyone there who worked out. Nobody
/// in a year its workouts were called off.
pub(crate) fn combine(w: &mut World, invited: &[usize]) {
    let men: Vec<usize> = invited.iter().copied().filter(|&i| at_combine(w, i)).collect();
    publish(w, &men, w.today, Kind::Combine);
}

/// A school's pro day comes out: the men the combine didn't test.
pub(crate) fn pro_day(w: &mut World, program: usize, date: Date) {
    let men: Vec<usize> = super::public::prospects(w)
        .into_iter()
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Declared && p.college.is_some_and(|c| w.programs[c].id == program) && !at_combine(w, i)
        })
        .collect();
    publish(w, &men, date, Kind::ProDay);
}

/// Whether he worked out at the combine this spring.
fn at_combine(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    p.cal.combine_invite
        && !crate::calendar::anchors::cancelled("combine workouts", w.dates.season)
        && !w.scouting.predraft.has(p.player.id, super::predraft::SKIP_COMBINE)
}

/// His published workout this spring.
pub fn of(w: &World, id: u32) -> Option<&Workout> {
    w.scouting.predraft.workouts.get(&id)
}

/// How far a workout has moved him by today, in log places.
fn moved(w: &World, x: &Workout) -> f64 {
    let days = (w.today.0 - x.date.0).max(0) as f64;
    x.stock * (SETTLED + BUZZ * (-days / BUZZ_DAYS).same_exp())
}

/// What his workout is worth with the public today, in grade points: up for
/// a good one, down for a poor one, nothing without one.
pub fn lift(w: &World, id: u32) -> f64 {
    of(w, id).map_or(0.0, |x| POINTS * moved(w, x))
}

/// A result as it's written down.
fn told(drill: usize, c: &Combine) -> String {
    match DRILLS[drill].0 {
        "forty" => format!("{:.2} in the 40", c.forty),
        "bench" => format!("{:.0} reps on the bench", c.bench),
        "vertical" => format!("a {}-inch vertical", c.vertical),
        "broad_jump" => format!("a {:.0}-inch broad jump", c.broad),
        "cone" => format!("{:.2} in the 3-cone", c.cone),
        _ => format!("{:.2} in the shuttle", c.shuttle),
    }
}

/// The two results that said the most, best first for a good day and worst
/// first for a poor one: "4.38 in the 40 and a 41-inch vertical at 220
/// pounds".
pub(crate) fn headline(x: &Workout, good: bool) -> String {
    let d = x.drills();
    let mut order: Vec<usize> = (0..6).filter(|&k| if good { d[k] > 0.0 } else { d[k] < 0.0 }).collect();
    order.sort_by(|&a, &b| d[b].abs().same_cmp(&d[a].abs()).then(a.cmp(&b)));
    let said: Vec<String> = order.iter().take(2).map(|&k| told(k, &x.results)).collect();
    if said.is_empty() {
        return format!("tested at {:.0} pounds", x.weight);
    }
    format!("{} at {:.0} pounds", said.join(" and "), x.weight)
}

/// The men the public talks about over their workouts, the furthest moved
/// first, up or down.
pub fn movers(w: &World) -> Vec<(u32, bool)> {
    let mut v: Vec<(f64, u32)> = w
        .scouting
        .predraft
        .workouts
        .iter()
        .map(|(&id, x)| (moved(w, x), id))
        .filter(|(m, _)| m.abs() >= TALKED)
        .collect();
    v.sort_by(|a, b| b.0.abs().same_cmp(&a.0.abs()).then(a.1.cmp(&b.1)));
    v.into_iter().map(|(m, id)| (id, m > 0.0)).collect()
}

/// What the public says of his workout, when it moved him enough to talk
/// about, and whether it moved him up. None for most men.
pub fn words(w: &World, id: u32) -> Option<(bool, String)> {
    let x = of(w, id)?;
    let m = moved(w, x);
    if m.abs() < TALKED {
        return None;
    }
    let day = if x.pro_day { "his pro day" } else { "the combine" };
    let results = headline(x, m > 0.0);
    let said = if m > 0.0 {
        format!("Up after {day}: {results}, better than men ranked where he was usually test.")
    } else {
        format!("Down after {day}: {results}, short of what men ranked where he was usually test.")
    };
    Some((m > 0.0, said))
}
