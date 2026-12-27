//! Open development keeps every position alive: as many high school seniors
//! line up at each spot as in a standard career, and a year teaches each spot
//! what it does there (`open_learning::SPOT_YEAR`, `athlete::OPEN_FIT`).

use crate::career::{CohortOptions, watch_cohort};
use crate::player::Level;
use crate::positions::{POSITION_COUNT, Position};
use std::collections::HashMap;

/// A class under one rule: the share of its seniors at each spot, and what a
/// year of high school adds to the men who stay at one.
fn class(open: bool) -> [(f64, f64); POSITION_COUNT] {
    let opts = CohortOptions::new(30_000, "open spots");
    let mut seniors = [0.0; POSITION_COUNT];
    let mut gained = [(0.0, 0.0); POSITION_COUNT];
    let mut last: HashMap<u32, (Position, f64)> = HashMap::new();
    watch_cohort(if open { opts.open() } else { opts }, &mut |l| {
        if l.level != Level::HS {
            return;
        }
        let (pos, now) = (l.player.position, l.player.overall());
        if l.player.age == 17 {
            seniors[pos.index()] += 1.0;
        }
        if let Some((_, before)) = last.insert(l.player.id, (pos, now)).filter(|b| b.0 == pos) {
            let g = &mut gained[pos.index()];
            *g = (g.0 + now - before, g.1 + 1.0);
        }
    });
    let all: f64 = seniors.iter().sum();
    std::array::from_fn(|k| (100.0 * seniors[k] / all, gained[k].0 / f64::max(gained[k].1, 1.0)))
}

#[test]
fn every_spot_keeps_its_boys_and_its_pace() {
    let (standard, open) = (class(false), class(true));
    let field: Vec<Position> = Position::ALL.into_iter().filter(|p| !p.is_specialist()).collect();
    for pos in field {
        let ((had, taught), (has, teaches)) = (standard[pos.index()], open[pos.index()]);
        // Nobody in a class has a role, and `OPEN_FIT` is set halfway between
        // that and one where everybody does: a class of a million has 8.5
        // backs of 100 seniors where a standard one has 9.45.
        assert!((has - had).abs() < 1.25, "{pos}: {has:.1} of 100 seniors, {had:.1} in a standard class");
        assert!((teaches - taught).abs() < 0.35, "{pos}: {teaches:+.2} a year, {taught:+.2} in a standard class");
    }
}
