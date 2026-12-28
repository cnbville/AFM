//! A season's record read against who a program played (the Group of 5's
//! name, Cain 2026-12-09): the share of its division's teams its results
//! say it would beat on a neutral field. It stands for the win share in a
//! season's mark on a program's name (`program::season_score`), so an 11-1
//! in a weak conference builds less name than an 11-1 in a strong one, as
//! the polls and the public read them.
//!
//! - Every played college game of the season is a win or a loss (every
//!   division, bowls and playoffs too). Each program's rating, in logits, is
//!   fitted with one home field on those games: the home side wins with
//!   chance 1 / (1 + e^-(r_home - r_away + home)), and a neutral site has no
//!   home field.
//! - A rating is pulled toward its conference's level by its division's
//!   spread inside a conference (`WITHIN`), and the conference's level toward
//!   its division's by the spread between conferences (`BETWEEN`); an
//!   independent is a conference of its own. So a dozen games can't send an
//!   unbeaten team to infinity, and a conference's level comes from its games
//!   against the others.
//! - The share is its chance against a program of its own division picked at
//!   random, on a neutral field, so a division's shares average one half.
//!
//! The spreads are the real ones: the same fit on every completed game
//! between two NCAA teams of the real seasons (CFBD; FBS and FCS 2005-2025
//! without 2020, Division II 2021-2025, Division III 2022-2025), the median
//! season (`data/real-world/schedule_share.json`, from
//! `data/real-world/scripts/schedule_share.py`). Read that way, the real
//! Power conferences' teams averaged a share of 0.63 on a plain win share of
//! 0.56 and the Group of 5's 0.36 on 0.47; unbeaten Boise State in 2006 read
//! 0.79, unbeaten UCF in 2017 0.84 and Michigan's 15-0 in 2023 0.92. NAIA
//! and the junior colleges take Division II's spreads (proposed, not
//! confirmed).

use crate::same::Same;
use std::collections::BTreeMap;

use super::World;
use super::data::{DIVISION_COUNT, Division};

/// Each division's spread of its programs about their conference's level,
/// in logits (the real median season; NAIA and junior colleges Division
/// II's).
pub const WITHIN: [f64; DIVISION_COUNT] = [1.006, 1.037, 1.316, 1.316, 1.615, 1.316];
/// Each division's spread of its conferences' levels about its own, in
/// logits.
pub const BETWEEN: [f64; DIVISION_COUNT] = [0.948, 0.888, 0.452, 0.452, 0.955, 0.452];
/// A division's level about zero, and the home field's: wide, so only the
/// games place them (it keeps a division that plays nobody outside itself
/// finite).
const LOOSE: f64 = 10.0;

/// A played game: the programs at home and away, a neutral site, and
/// whether the home side won.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Game {
    pub home: usize,
    pub away: usize,
    pub neutral: bool,
    pub home_won: bool,
}

/// A season's fit: each program's rating and share (None: no game) and the
/// home field, in logits.
#[derive(Clone, Debug, Default)]
pub struct Fit {
    pub rating: Vec<Option<f64>>,
    pub share: Vec<Option<f64>>,
    pub home: f64,
}

/// The fit's terms: the programs that played (in id order), their
/// conferences and divisions, and the games between them. The parameters
/// are the programs' ratings, then the conferences' levels, the divisions'
/// levels and the home field.
pub(crate) struct Model {
    /// Program id of each rated program.
    pub ids: Vec<usize>,
    /// Each rated program's conference (an index into `groups`).
    pub group: Vec<usize>,
    /// Each conference's division (`Division as usize`).
    pub groups: Vec<usize>,
    /// Each rated program's division.
    pub division: Vec<usize>,
    /// Home, away (rated indices), 1 for a home field, 1 when the home side won.
    pub games: Vec<(usize, usize, f64, f64)>,
}

fn logistic(z: f64) -> f64 {
    1.0 / (1.0 + (-z).same_exp())
}

/// ln(1 + e^z) without overflow.
fn soft_plus(z: f64) -> f64 {
    if z > 0.0 { z + (-z).same_exp().same_ln_1p() } else { z.same_exp().same_ln_1p() }
}

impl Model {
    pub fn new(games: &[Game], leagues: &[(Division, &str)]) -> Model {
        let n_all = leagues.len();
        let games: Vec<&Game> = games.iter().filter(|g| g.home < n_all && g.away < n_all && g.home != g.away).collect();
        let mut played = vec![false; n_all];
        for g in &games {
            played[g.home] = true;
            played[g.away] = true;
        }
        let ids: Vec<usize> = (0..n_all).filter(|&t| played[t]).collect();
        let mut at = vec![usize::MAX; n_all];
        for (k, &t) in ids.iter().enumerate() {
            at[t] = k;
        }
        // Conferences in order of their first program; an independent is
        // a conference of its own.
        let mut named: BTreeMap<(usize, &str), usize> = BTreeMap::new();
        let mut groups = Vec::new();
        let mut group = Vec::with_capacity(ids.len());
        let mut division = Vec::with_capacity(ids.len());
        for &t in &ids {
            let (d, c) = leagues[t];
            let d = d as usize;
            let own = c.is_empty() || c.contains("Independent");
            let g = if own { None } else { named.get(&(d, c)).copied() };
            let g = g.unwrap_or_else(|| {
                groups.push(d);
                if !own {
                    named.insert((d, c), groups.len() - 1);
                }
                groups.len() - 1
            });
            group.push(g);
            division.push(d);
        }
        let games = games
            .iter()
            .map(|g| (at[g.home], at[g.away], if g.neutral { 0.0 } else { 1.0 }, if g.home_won { 1.0 } else { 0.0 }))
            .collect();
        Model { ids, group, groups, division, games }
    }

    fn n(&self) -> usize {
        self.ids.len()
    }

    /// The number of parameters.
    pub fn size(&self) -> usize {
        self.n() + self.groups.len() + DIVISION_COUNT + 1
    }

    fn conference(&self, g: usize) -> usize {
        self.n() + g
    }

    fn level(&self, d: usize) -> usize {
        self.n() + self.groups.len() + d
    }

    fn home(&self) -> usize {
        self.size() - 1
    }

    /// The log of the fit's posterior at `x`, up to a constant.
    pub fn objective(&self, x: &[f64]) -> f64 {
        let h = self.home();
        let mut sum = 0.0;
        for &(a, b, at_home, y) in &self.games {
            let z = x[a] - x[b] + at_home * x[h];
            sum += y * z - soft_plus(z);
        }
        for k in 0..self.n() {
            let q = 1.0 / WITHIN[self.division[k]].same_powi(2);
            let e = x[k] - x[self.conference(self.group[k])];
            sum -= 0.5 * q * e * e;
        }
        for (g, &d) in self.groups.iter().enumerate() {
            let q = 1.0 / BETWEEN[d].same_powi(2);
            let e = x[self.conference(g)] - x[self.level(d)];
            sum -= 0.5 * q * e * e;
        }
        for d in 0..DIVISION_COUNT {
            sum -= 0.5 * x[self.level(d)].same_powi(2) / (LOOSE * LOOSE);
        }
        sum - 0.5 * x[h].same_powi(2) / (LOOSE * LOOSE)
    }

    /// The posterior's slope at `x`, and each game's weight p (1 - p).
    pub fn gradient(&self, x: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let h = self.home();
        let mut grad = vec![0.0; self.size()];
        let mut weight = Vec::with_capacity(self.games.len());
        for &(a, b, at_home, y) in &self.games {
            let p = logistic(x[a] - x[b] + at_home * x[h]);
            let e = y - p;
            grad[a] += e;
            grad[b] -= e;
            grad[h] += at_home * e;
            weight.push(p * (1.0 - p));
        }
        for k in 0..self.n() {
            let q = 1.0 / WITHIN[self.division[k]].same_powi(2);
            let c = self.conference(self.group[k]);
            let e = q * (x[k] - x[c]);
            grad[k] -= e;
            grad[c] += e;
        }
        for (g, &d) in self.groups.iter().enumerate() {
            let q = 1.0 / BETWEEN[d].same_powi(2);
            let (c, l) = (self.conference(g), self.level(d));
            let e = q * (x[c] - x[l]);
            grad[c] -= e;
            grad[l] += e;
        }
        for d in 0..DIVISION_COUNT {
            let l = self.level(d);
            grad[l] -= x[l] / (LOOSE * LOOSE);
        }
        grad[h] -= x[h] / (LOOSE * LOOSE);
        (grad, weight)
    }

    /// The posterior's curvature (its negative Hessian) times `v`, with the
    /// games' weights at the current point.
    fn curve(&self, weight: &[f64], v: &[f64], out: &mut [f64]) {
        let h = self.home();
        out.iter_mut().for_each(|o| *o = 0.0);
        for (&(a, b, at_home, _), &w) in self.games.iter().zip(weight) {
            let t = w * (v[a] - v[b] + at_home * v[h]);
            out[a] += t;
            out[b] -= t;
            out[h] += at_home * t;
        }
        for k in 0..self.n() {
            let q = 1.0 / WITHIN[self.division[k]].same_powi(2);
            let c = self.conference(self.group[k]);
            let e = q * (v[k] - v[c]);
            out[k] += e;
            out[c] -= e;
        }
        for (g, &d) in self.groups.iter().enumerate() {
            let q = 1.0 / BETWEEN[d].same_powi(2);
            let (c, l) = (self.conference(g), self.level(d));
            let e = q * (v[c] - v[l]);
            out[c] += e;
            out[l] -= e;
        }
        for d in 0..DIVISION_COUNT {
            let l = self.level(d);
            out[l] += v[l] / (LOOSE * LOOSE);
        }
        out[h] += v[h] / (LOOSE * LOOSE);
    }

    /// The curvature's diagonal, for the solver's preconditioner.
    fn diagonal(&self, weight: &[f64]) -> Vec<f64> {
        let h = self.home();
        let mut diag = vec![0.0; self.size()];
        for (&(a, b, at_home, _), &w) in self.games.iter().zip(weight) {
            diag[a] += w;
            diag[b] += w;
            diag[h] += w * at_home * at_home;
        }
        for k in 0..self.n() {
            let q = 1.0 / WITHIN[self.division[k]].same_powi(2);
            diag[k] += q;
            diag[self.conference(self.group[k])] += q;
        }
        for (g, &d) in self.groups.iter().enumerate() {
            let q = 1.0 / BETWEEN[d].same_powi(2);
            diag[self.conference(g)] += q;
            diag[self.level(d)] += q;
        }
        for d in 0..DIVISION_COUNT {
            diag[self.level(d)] += 1.0 / (LOOSE * LOOSE);
        }
        diag[h] += 1.0 / (LOOSE * LOOSE);
        diag
    }

    /// The Newton step: curvature × step = slope, by conjugate gradients
    /// with the diagonal as preconditioner.
    fn step(&self, grad: &[f64], weight: &[f64]) -> Vec<f64> {
        let p = self.size();
        let diag = self.diagonal(weight);
        let mut x = vec![0.0; p];
        let mut r = grad.to_vec();
        let mut z: Vec<f64> = r.iter().zip(&diag).map(|(a, d)| a / d).collect();
        let mut dir = z.clone();
        let mut rz: f64 = r.iter().zip(&z).map(|(a, b)| a * b).sum();
        let scale = grad.iter().fold(0.0f64, |m, g| m.max(g.abs()));
        let mut cd = vec![0.0; p];
        for _ in 0..4 * p {
            if r.iter().fold(0.0f64, |m, g| m.max(g.abs())) <= 1e-13 * scale.max(1e-300) {
                break;
            }
            self.curve(weight, &dir, &mut cd);
            let dcd: f64 = dir.iter().zip(&cd).map(|(a, b)| a * b).sum();
            if dcd <= 0.0 {
                break;
            }
            let alpha = rz / dcd;
            for k in 0..p {
                x[k] += alpha * dir[k];
                r[k] -= alpha * cd[k];
            }
            for k in 0..p {
                z[k] = r[k] / diag[k];
            }
            let next: f64 = r.iter().zip(&z).map(|(a, b)| a * b).sum();
            let beta = next / rz;
            rz = next;
            for k in 0..p {
                dir[k] = z[k] + beta * dir[k];
            }
        }
        x
    }

    /// The most likely ratings: Newton's method from an even start, each
    /// step halved until the posterior rises (the log of the posterior is
    /// concave, so it climbs to its one peak).
    pub fn solve(&self) -> Vec<f64> {
        let mut x = vec![0.0; self.size()];
        if self.games.is_empty() {
            return x;
        }
        let mut value = self.objective(&x);
        for _ in 0..100 {
            let (grad, weight) = self.gradient(&x);
            let step = self.step(&grad, &weight);
            // What the full step promises: under 1e-20 the peak is reached;
            // under 1e-12 the rise hides in rounding, so the step stands.
            let promise: f64 = grad.iter().zip(&step).map(|(g, s)| g * s).sum();
            if promise.is_nan() || promise <= 1e-20 {
                break;
            }
            if promise < 1e-12 {
                x.iter_mut().zip(&step).for_each(|(a, s)| *a += s);
                value = self.objective(&x);
                continue;
            }
            let mut t = 1.0;
            let mut moved = false;
            for _ in 0..50 {
                let next: Vec<f64> = x.iter().zip(&step).map(|(a, s)| a + t * s).collect();
                let v = self.objective(&next);
                if v > value {
                    x = next;
                    value = v;
                    moved = true;
                    break;
                }
                t *= 0.5;
            }
            if !moved {
                break;
            }
        }
        x
    }

    /// Each rated program's share: its chance against each other program
    /// of its division on a neutral field, averaged.
    pub fn shares(&self, x: &[f64]) -> Vec<f64> {
        let mut out = vec![0.5; self.n()];
        for d in 0..DIVISION_COUNT {
            let members: Vec<usize> = (0..self.n()).filter(|&k| self.division[k] == d).collect();
            if members.len() < 2 {
                continue;
            }
            for &k in &members {
                let beat: f64 = members.iter().filter(|&&j| j != k).map(|&j| logistic(x[k] - x[j])).sum();
                out[k] = beat / (members.len() - 1) as f64;
            }
        }
        out
    }
}

/// A season's fit from its games: `leagues` holds each program's division
/// and conference that season, by program id.
pub fn fit(games: &[Game], leagues: &[(Division, &str)]) -> Fit {
    let model = Model::new(games, leagues);
    let x = model.solve();
    let shares = model.shares(&x);
    let mut out = Fit {
        rating: vec![None; leagues.len()],
        share: vec![None; leagues.len()],
        home: x.last().copied().unwrap_or(0.0),
    };
    for (k, &t) in model.ids.iter().enumerate() {
        out.rating[t] = Some(x[k]);
        out.share[t] = Some(shares[k]);
    }
    out
}

/// Each program's share in `season` (None: no game, or the season's games
/// are no longer kept), from the college season that holds it.
pub(crate) fn season(w: &World, season: i32) -> Vec<Option<f64>> {
    let cs = match (&w.college, &w.college_prev) {
        (Some(c), _) if c.year == season => c,
        (_, Some(c)) if c.year == season => c,
        _ => return vec![None; w.programs.len()],
    };
    let games: Vec<Game> = cs
        .games
        .iter()
        .filter_map(|g| {
            let p = g.played.filter(|p| !p.cancelled)?;
            Some(Game { home: g.home, away: g.away, neutral: g.site.is_some(), home_won: p.home_won })
        })
        .collect();
    // The leagues it played in that season (programs move), else today's.
    let leagues: Vec<(Division, &str)> = w
        .programs
        .iter()
        .enumerate()
        .map(|(i, p)| match cs.confs.get(i) {
            Some((d, c)) => (*d, c.as_str()),
            None => (p.division, p.conference.as_str()),
        })
        .collect();
    fit(&games, &leagues).share
}
