//! How a club reads the quarterback it has when it drafts: his rating and
//! how he has played, not the rating alone.
//!
//! Real clubs whose passer was among the league's best 16 the season before,
//! under 35, took a quarterback in round one in 1 draft of 225 (nflverse,
//! `data/real-world/qb_careers.json`), whatever he was thought to be. A club
//! that read only the rating drafted over a 79 who had just led the league
//! (`docs/trials/good-quarterbacks-kept.md`).

use crate::career::{NEED_CAP, NEED_FLOOR, NEED_STEP, old_at};
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use std::collections::BTreeMap;

/// Expected points a dropback one point of overall is worth, across the
/// passers of three full-size worlds. Proposed, not confirmed.
const EPA_A_POINT: f64 = 0.0173;
/// The dropbacks after which his play counts as much as his rating: about a
/// season's. Proposed, not confirmed.
const PLAY_HALF: f64 = 600.0;
/// What last season, the one before and the one before that count.
const SEASONS: [f64; 3] = [1.0, 0.7, 0.5];

/// The league's expected points a dropback each season.
fn league(w: &World) -> BTreeMap<i32, f64> {
    let mut sums: BTreeMap<i32, (f64, f64)> = BTreeMap::new();
    for p in w.people.iter().filter(|p| p.player.position == Position::QB) {
        for s in p.pro.iter().flat_map(|c| c.seasons.iter()).filter(|s| s.year >= w.year - 3) {
            let x = sums.entry(s.year).or_default();
            x.0 += f64::from(s.stats.dropbacks);
            x.1 += s.stats.pass_epa;
        }
    }
    sums.into_iter().filter(|(_, x)| x.0 > 0.0).map(|(y, x)| (y, x.1 / x.0)).collect()
}

/// Passer `i` on the rating scale with his play in it: `rating` moved
/// toward what his last three seasons showed against the league's middle
/// starter (`usual`), the further the more he has thrown.
fn as_played(w: &World, league: &BTreeMap<i32, f64>, i: usize, rating: f64, usual: f64) -> f64 {
    let Some(c) = w.people.get(i).and_then(|p| p.pro.as_ref()) else { return rating };
    let (mut n, mut over) = (0.0, 0.0);
    for s in &c.seasons {
        // A draft comes in the spring after the last season played.
        let back = (w.year - s.year).max(1) as usize - 1;
        let (Some(k), Some(mean)) = (SEASONS.get(back), league.get(&s.year)) else { continue };
        let d = f64::from(s.stats.dropbacks);
        n += k * d;
        over += k * (s.stats.pass_epa - d * mean);
    }
    if n <= 0.0 {
        return rating;
    }
    let shown = usual + over / n / EPA_A_POINT;
    rating + n / (n + PLAY_HALF) * (shown - rating)
}

/// Each club's need at quarterback for the man it has, on the need's own
/// step (`career::need_planned`), against the league's middle passer read
/// the same way. None where nobody is there.
pub fn needs(w: &World) -> Vec<Option<f64>> {
    let middle = |mut v: Vec<f64>| {
        v.sort_by(f64::same_cmp);
        v.get(v.len() / 2).copied()
    };
    let qb = Position::QB.index();
    let Some(usual) =
        middle(w.nfl.iter().filter_map(|c| c.weakest_starter(Position::QB)).map(|x| x.0).collect::<Vec<_>>())
    else {
        return vec![None; w.nfl.len()];
    };
    let league = league(w);
    let best: Vec<Option<(f64, u32)>> = w
        .nfl
        .iter()
        .map(|c| {
            c.depth[qb]
                .iter()
                .map(|m| (m.id.map_or(m.rating, |i| as_played(w, &league, i as usize, m.rating, usual)), m.age))
                .max_by(|a, b| a.0.same_cmp(&b.0).then(b.1.cmp(&a.1)))
        })
        .collect();
    let Some(line) = middle(best.iter().flatten().map(|x| x.0).collect()) else { return vec![None; w.nfl.len()] };
    best.into_iter()
        .map(|b| {
            b.map(|(r, age)| {
                clamp((line - r) / NEED_STEP, NEED_FLOOR, NEED_CAP)
                    + if age >= old_at(Position::QB) { 1.0 } else { 0.0 }
            })
        })
        .collect()
}
