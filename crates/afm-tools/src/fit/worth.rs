//! The value measure's pilot (value model lane VM0,
//! `docs/design/value-model.md`): what every input of every man is worth in
//! team points a game, his worth above the man who would play instead, how
//! each input's worth bends along its range, and which two inputs on the
//! same side make each other worth more or less.
//!
//! Team 0 of the league is the level's typical team (`base_team`), as in
//! lane SF11's `values`. On each game it runs one offense, one front and one
//! coverage family (all 40 combinations in turn), and each of its 24
//! watched men (`values::MOVED`) has every input moved about his own:
//!
//! - all 67 ratings, up to `RATING` points either way;
//! - his height, weight and arms (`HEIGHT`, `WEIGHT`, `ARM`); a game player
//!   carries no hand size, and the forty's pieces are his Speed,
//!   Acceleration, Agility and Flexibility, so the ratings price them;
//! - his 15 tendencies (`TEND`), his chemistry with his unit (`CHEM`) and
//!   his consistency, temperament and recovery (`TRAIT`);
//! - each Dynamic Link switched on in one game and off in its twin, or left
//!   as his body gives it (`LINK_P` of the time switched), and each flaw or
//!   tool his position can carry switched the same way (about `CRAFT_ON` of
//!   them a game, at most `craft::SLOTS`).
//!
//! Games come in twins: the same game (seed, opponent, field, systems)
//! with every move turned the other way. Half the twins' difference keeps
//! only what turns with the move, so each input's straight worth (its
//! slope) comes from one least-squares fit of the differences, as SF11's,
//! now on every input at once. Half their sum keeps only what does not
//! turn: an input's bend (a 95 is not an 85 plus ten more of the same) is
//! the sum's lean on the square of its move, and two inputs that work
//! together show as the sum's lean on the product of their two moves. Every
//! move is drawn on its own, so each bend and each pair reads on its own
//! from every game.
//!
//! A man's worth is read against the typical starter (the moves sit about
//! him) and above the man who would play instead: the typical next man up
//! at his job on the level's depth charts (`replacement`), from the same 64
//! teams the level's typical men come from (`synthetic::typical_at`).
//!
//! `fit_check worth <level> [games] [seed] [out]` plays the games into
//! `<out>/rows.f32` (kept, so a second call reads again without playing)
//! and writes `inputs.csv`, `systems.csv`, `men.csv`, `pairs.csv`,
//! `summary.json` and `report.md`. `fit_check worth-cost <out>...` reads
//! the levels' summaries and writes the cost of the full tables (lane VM1).
//! Nothing here changes a game or the world.

use std::io::{BufWriter, Read as _, Write as _};
use std::path::Path;
use std::time::Instant;

use afm_engine::attributes::Attr;
use afm_engine::craft::{self, Craft};
use afm_engine::game::guide::Guidelines;
use afm_engine::game::roster::{Caller, GameTeam, depth_chart};
use afm_engine::game::{Conditions, Venue, quick_game_in};
use afm_engine::links::Link;
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::tendencies::Tend;
use afm_engine::world::systems::{FRONTS, OFFENSES, SHELLS};
use rayon::prelude::*;
use serde_json::{Value, json};

use super::values::{MOVED, invert, sys_name, systems_of};
use super::{Base, base_team, game_seed, league, role};
use crate::ab::{Knob, Part, Squad, change_one};

/// How far a game moves each kind of input, either way.
pub const RATING: f64 = 20.0;
pub const HEIGHT: f64 = 2.5;
pub const WEIGHT: f64 = 0.08;
pub const ARM: f64 = 1.0;
pub const TEND: f64 = 6.0;
pub const CHEM: f64 = 0.25;
pub const TRAIT: f64 = 6.0;
/// The share of games each Dynamic Link is switched (on in one twin, off
/// in the other).
pub const LINK_P: f64 = 0.2;
/// About how many of a man's flaws and tools are switched in a game.
pub const CRAFT_ON: f64 = 2.5;

/// One thing about a man the engine may read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    Rating(Attr),
    Height,
    Weight,
    Arm,
    Tend(Tend),
    Chem,
    Consistency,
    Temperament,
    Recovery,
    Link(Link),
    Craft(Craft),
}

impl Input {
    pub fn name(self) -> String {
        match self {
            Input::Rating(a) => format!("{a:?}"),
            Input::Height => "Height".into(),
            Input::Weight => "Weight".into(),
            Input::Arm => "Arm".into(),
            Input::Tend(t) => format!("tend:{t:?}"),
            Input::Chem => "Chemistry".into(),
            Input::Consistency => "Consistency".into(),
            Input::Temperament => "Temperament".into(),
            Input::Recovery => "Recovery".into(),
            Input::Link(l) => format!("link:{l:?}"),
            Input::Craft(c) => format!("{}:{c:?}", if c.is_flaw() { "flaw" } else { "tool" }),
        }
    }

    pub fn kind(self) -> &'static str {
        match self {
            Input::Rating(_) => "rating",
            Input::Height | Input::Weight | Input::Arm => "body",
            Input::Tend(_) => "tendency",
            Input::Chem => "chemistry",
            Input::Consistency | Input::Temperament | Input::Recovery => "hidden trait",
            Input::Link(_) => "Dynamic Link",
            Input::Craft(_) => "flaw or tool",
        }
    }

    /// On or off, not a number along a range.
    pub fn switch(self) -> bool {
        matches!(self, Input::Link(_) | Input::Craft(_))
    }

    /// The unit a slope is read per, in words.
    pub fn unit(self) -> &'static str {
        match self {
            Input::Rating(_) => "point",
            Input::Height | Input::Arm => "inch",
            Input::Weight => "pound",
            Input::Tend(_) | Input::Consistency | Input::Temperament | Input::Recovery => "step of 20",
            Input::Chem => "whole range",
            Input::Link(_) | Input::Craft(_) => "on against off",
        }
    }
}

/// Every input of a man at `pos`.
pub fn inputs(pos: Position) -> Vec<Input> {
    let mut v: Vec<Input> = Attr::ALL.iter().map(|&a| Input::Rating(a)).collect();
    v.extend([Input::Height, Input::Weight, Input::Arm]);
    v.extend(Tend::ALL.iter().map(|&t| Input::Tend(t)));
    v.extend([Input::Chem, Input::Consistency, Input::Temperament, Input::Recovery]);
    v.extend(Link::ALL.iter().map(|&l| Input::Link(l)));
    v.extend(Craft::for_position(pos).map(Input::Craft));
    v
}

/// The watched men and their columns: the offense's men first, then the
/// defense's, as `MOVED`.
pub struct Layout {
    pub men: Vec<Man>,
    /// Columns on the offense's side; the defense's follow.
    pub off: usize,
    pub width: usize,
}

pub struct Man {
    pub role: &'static str,
    pub idx: usize,
    pub pos: Position,
    pub inputs: Vec<Input>,
    /// His first column.
    pub at: usize,
    pub offense: bool,
}

pub fn layout(b: &Base) -> Layout {
    let edge = MOVED.iter().position(|r| *r == "EDGE1").unwrap();
    let mut men = Vec::new();
    let mut at = 0;
    let mut off = 0;
    for (k, &r) in MOVED.iter().enumerate() {
        let idx = b.at[role(r)];
        let pos = b.team.players[idx].position;
        let inputs = inputs(pos);
        if k == edge {
            off = at;
        }
        let n = inputs.len();
        men.push(Man { role: r, idx, pos, inputs, at, offense: k < edge });
        at += n;
    }
    Layout { men, off, width: at }
}

/// A small stream of its own for each game's moves (the game keeps the
/// engine's): the same in both twins.
struct Draw(u64);

impl Draw {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn pm(&mut self) -> f64 {
        2.0 * self.u() - 1.0
    }
}

/// Team 0 for twin pair `k`, `sign` the twin: its systems, a typical staff,
/// and every input of every watched man moved. Returns the team and every
/// column's move (a switch is +0.5 in the twin that has it on, -0.5 in the
/// one that has it off, 0 when left alone).
pub fn moved_team(
    base: &[Squad],
    b: &Base,
    lay: &Layout,
    level: Level,
    seed: u32,
    k: usize,
    sign: f64,
) -> (GameTeam, Vec<f32>) {
    let mut t = b.team.clone();
    let (o, f, s) = systems_of(k);
    t.staff.off_scheme = OFFENSES[o];
    t.staff.front = FRONTS[f];
    t.staff.shell = SHELLS[s];
    t.staff.guide = Guidelines::default();
    t.staff.offense = Caller::average();
    t.staff.defense = Caller::average();
    let mut r = Draw(game_seed(seed, k) ^ 0x7A1E_0000_5EED_0000);
    let mut dev = vec![0f32; lay.width];
    for m in &lay.men {
        let before = t.players[m.idx].clone();
        let crafts = m.inputs.iter().filter(|i| matches!(i, Input::Craft(_))).count().max(1);
        let craft_p = (CRAFT_ON / crafts as f64).min(1.0);
        let mut switched_crafts = 0;
        let mut knobs = Vec::with_capacity(m.inputs.len());
        let mut chem = before.chem as f64;
        let mut temper = before.traits.temperament;
        let mut recov = before.traits.recovery;
        let mut sw: Vec<(usize, f32)> = Vec::new();
        for (j, &inp) in m.inputs.iter().enumerate() {
            let (u1, u2) = (r.pm(), r.u());
            match inp {
                Input::Rating(a) => knobs.push(Knob::Rating(a, sign * RATING * u1)),
                Input::Height => knobs.push(Knob::Set(Part::Height, before.height + sign * HEIGHT * u1)),
                Input::Weight => knobs.push(Knob::Set(Part::Weight, before.weight * (1.0 + sign * WEIGHT * u1))),
                Input::Arm => knobs.push(Knob::Set(Part::Arm, before.arm + sign * ARM * u1)),
                Input::Tend(x) => knobs.push(Knob::Tend(x, before.tend.get(x) + sign * TEND * u1)),
                Input::Chem => chem = (chem + sign * CHEM * u1).clamp(0.0, 1.0),
                Input::Consistency => {
                    knobs.push(Knob::Consistency((before.traits.consistency + sign * TRAIT * u1).clamp(1.0, 20.0)))
                }
                Input::Temperament => temper = (temper + sign * TRAIT * u1).clamp(1.0, 20.0),
                Input::Recovery => recov = (recov + sign * TRAIT * u1).clamp(1.0, 20.0),
                Input::Link(l) => {
                    // Switched in LINK_P of games: on in the twin the draw
                    // picks, off in the other.
                    if (u1 + 1.0) / 2.0 < LINK_P {
                        let on = (u2 < 0.5) == (sign > 0.0);
                        knobs.push(Knob::Link(l, if on { 1.0 } else { 0.0 }));
                        sw.push((j, if on { 0.5 } else { -0.5 }));
                    }
                }
                Input::Craft(c) => {
                    if (u1 + 1.0) / 2.0 < craft_p && switched_crafts < craft::SLOTS {
                        switched_crafts += 1;
                        let on = (u2 < 0.5) == (sign > 0.0);
                        if on {
                            knobs.push(Knob::Craft(c, 1.0));
                        }
                        sw.push((j, if on { 0.5 } else { -0.5 }));
                    }
                }
            }
        }
        change_one(&mut t.players[m.idx], &base[0].people[m.idx], &knobs, level);
        let gp = &mut t.players[m.idx];
        gp.chem = chem as f32;
        gp.traits.temperament = temper;
        gp.traits.recovery = recov;
        let gp = &t.players[m.idx];
        for (j, &inp) in m.inputs.iter().enumerate() {
            let d = match inp {
                Input::Rating(a) => gp.attrs.get(a) - before.attrs.get(a),
                Input::Height => gp.height - before.height,
                Input::Weight => gp.weight - before.weight,
                Input::Arm => gp.arm - before.arm,
                Input::Tend(x) => gp.tend.get(x) - before.tend.get(x),
                Input::Chem => (gp.chem - before.chem) as f64,
                Input::Consistency => gp.traits.consistency - before.traits.consistency,
                Input::Temperament => gp.traits.temperament - before.traits.temperament,
                Input::Recovery => gp.traits.recovery - before.traits.recovery,
                Input::Link(_) | Input::Craft(_) => 0.0,
            };
            dev[m.at + j] = d as f32;
        }
        for (j, v) in sw {
            dev[m.at + j] = v;
        }
    }
    (t, dev)
}

/// The leading columns of a row: team 0's points for and against, the
/// opponent, home.
const HEAD: usize = 4;

/// Game `g`'s row (twin pairs are games 2k and 2k+1).
fn play(base: &[Squad], b: &Base, lay: &Layout, level: Level, seed: u32, g: usize) -> Vec<f32> {
    let k = g / 2;
    let sign = if g.is_multiple_of(2) { 1.0 } else { -1.0 };
    let (t0, dev) = moved_team(base, b, lay, level, seed, k, sign);
    let n = base.len();
    let opp = 1 + (k / 2) % (n - 1);
    let home = k.is_multiple_of(2);
    let (h, a) = if home { (&t0, &base[opp].team) } else { (&base[opp].team, &t0) };
    let venue =
        Venue { cond: Conditions { crowd: 0.65, ..Conditions::default() }, wear: [0.0, 0.012], ..Venue::default() };
    let res = quick_game_in(h, a, level, game_seed(seed, k), Default::default(), venue);
    let s = res.stats.score;
    let (pf, pa) = if home { (s[0], s[1]) } else { (s[1], s[0]) };
    let mut row = Vec::with_capacity(HEAD + dev.len());
    row.extend([pf as f32, pa as f32, opp as f32, home as u8 as f32]);
    row.extend(dev);
    row
}

// ------------------------------------------------------------------ replacement

/// The typical man who would play instead at each watched job: the next
/// man up on the level's depth charts past the men who hold the position's
/// watched jobs, from the 64 teams the level's typical men come from
/// (`synthetic::typical_at`'s league). His ratings, height, weight, arms.
pub struct Repl {
    pub attrs: [f64; afm_engine::attributes::ATTRIBUTE_COUNT],
    pub height: f64,
    pub weight: f64,
    pub arm: f64,
    /// His place on the position's depth chart (0 the first).
    pub depth: usize,
}

/// The depth chart place of the next man up for a job at `pos`.
pub fn repl_depth(role: &str, pos: Position) -> usize {
    match role {
        "QB1" | "RB1" | "TE1" => 1,
        "FB" => 2,
        "X" | "Z" | "SLOT" => 3,
        "LT" | "RT" | "EDGE1" | "EDGE2" | "DT1" | "DT2" | "FS" | "SS" => 2,
        "LG" | "C" | "RG" | "SAM" | "MIKE" | "WILL" | "CB1" | "CB2" | "NCB" => 3,
        _ => afm_engine::game::roster::starters(pos),
    }
}

pub fn replacement(level: Level, lay: &Layout) -> Vec<Repl> {
    let league = afm_engine::game::synthetic::synthetic_league(level, 64, 0x7E_1CA1);
    let margin = if level == Level::HS { 4.0 } else { 99.0 };
    let charts: Vec<_> = league.iter().map(|t| depth_chart(t, margin)).collect();
    lay.men
        .iter()
        .map(|m| {
            let depth = repl_depth(m.role, m.pos);
            let men: Vec<_> = league
                .iter()
                .zip(&charts)
                .filter_map(|(t, d)| {
                    let l = d.list(m.pos);
                    l.get(depth).or(l.last()).map(|&i| &t.players[i])
                })
                .collect();
            let n = men.len().max(1) as f64;
            let mut attrs = [0.0; afm_engine::attributes::ATTRIBUTE_COUNT];
            for a in Attr::ALL {
                attrs[a.index()] = men.iter().map(|p| p.attrs.get(a)).sum::<f64>() / n;
            }
            Repl {
                attrs,
                height: men.iter().map(|p| p.height).sum::<f64>() / n,
                weight: men.iter().map(|p| p.weight).sum::<f64>() / n,
                arm: men.iter().map(|p| p.arm).sum::<f64>() / n,
                depth,
            }
        })
        .collect()
}

// ------------------------------------------------------------------ playing

/// Plays the games into `out/rows.f32` (kept if there), in blocks, in order.
fn play_all(
    base: &[Squad],
    b: &Base,
    lay: &Layout,
    level: Level,
    games: usize,
    seed: u32,
    out: &Path,
) -> Result<f64, String> {
    let path = out.join("rows.f32");
    let tmp = out.join("rows.f32.part");
    let f = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
    let mut w = BufWriter::with_capacity(1 << 22, f);
    let t0 = Instant::now();
    let block = 2_000;
    let mut done = 0;
    while done < games {
        let end = (done + block).min(games);
        let rows: Vec<Vec<f32>> = (done..end).into_par_iter().map(|g| play(base, b, lay, level, seed, g)).collect();
        for r in rows {
            for x in r {
                w.write_all(&x.to_le_bytes()).map_err(|e| e.to_string())?;
            }
        }
        done = end;
        if done.is_multiple_of(10_000) || done == games {
            let el = t0.elapsed().as_secs_f64();
            eprintln!("{done} games [{el:.0} s, eta {:.0} min]", el / done as f64 * (games - done) as f64 / 60.0);
        }
    }
    w.flush().map_err(|e| e.to_string())?;
    drop(w);
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(t0.elapsed().as_secs_f64())
}

fn read_rows(path: &Path) -> Result<Vec<f32>, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect())
}

// ------------------------------------------------------------------ reading

/// Sums over twin pairs for one side's straight fit: x'x (upper triangle),
/// x'y, y'y and the count.
#[derive(Clone)]
struct Lin {
    xx: Vec<f64>,
    xy: Vec<f64>,
    yy: f64,
    n: f64,
}

impl Lin {
    fn new(p: usize) -> Lin {
        Lin { xx: vec![0.0; p * p], xy: vec![0.0; p], yy: 0.0, n: 0.0 }
    }

    /// Adds a batch of rows (`xs` holds them one after another): each row
    /// of x'x is updated by the whole batch while it sits in the cache.
    fn add_batch(&mut self, xs: &[f64], ys: &[f64]) {
        let p = self.xy.len();
        let nb = ys.len();
        for a in 0..p {
            let row = &mut self.xx[a * p + a..a * p + p];
            for i in 0..nb {
                let x = &xs[i * p..(i + 1) * p];
                let xa = x[a];
                if xa == 0.0 {
                    continue;
                }
                for (r, &xb) in row.iter_mut().zip(&x[a..]) {
                    *r += xa * xb;
                }
                self.xy[a] += xa * ys[i];
            }
        }
        for &y in ys {
            self.yy += y * y;
        }
        self.n += nb as f64;
    }

    fn merge(&mut self, o: &Lin) {
        for (a, b) in self.xx.iter_mut().zip(&o.xx) {
            *a += b;
        }
        for (a, b) in self.xy.iter_mut().zip(&o.xy) {
            *a += b;
        }
        self.yy += o.yy;
        self.n += o.n;
    }

    /// The slopes, their noise, the inverse and the leftover spread.
    fn solve(&self) -> Option<Fit> {
        let p = self.xy.len();
        if self.n < (p + 10) as f64 {
            return None;
        }
        let mut m = self.xx.clone();
        for a in 0..p {
            for b in 0..a {
                m[a * p + b] = m[b * p + a];
            }
        }
        // A column that never moved (a switch never drawn) reads nothing.
        for a in 0..p {
            if m[a * p + a] <= 0.0 {
                m[a * p + a] = 1.0;
            }
        }
        let inv = invert(&m, p);
        let beta: Vec<f64> = (0..p).map(|a| (0..p).map(|c| inv[a * p + c] * self.xy[c]).sum()).collect();
        let fit: f64 = (0..p).map(|a| beta[a] * self.xy[a]).sum();
        let s2 = ((self.yy - fit) / (self.n - p as f64)).max(0.0);
        let se = (0..p).map(|a| (s2 * inv[a * p + a]).sqrt()).collect();
        Some(Fit { beta, se, inv, s2 })
    }
}

struct Fit {
    beta: Vec<f64>,
    se: Vec<f64>,
    inv: Vec<f64>,
    s2: f64,
}

/// Sums over twin pairs for one side's bends and pairs: the twins' sum
/// (less its opponent-and-systems mean) against each product of moves.
#[derive(Clone)]
struct Even {
    /// sum of s * h_a * h_b (upper triangle)
    p: Vec<f64>,
    /// sum of h_a^2 * h_b^2
    q: Vec<f64>,
    ss: f64,
    n: f64,
}

impl Even {
    fn new(p: usize) -> Even {
        Even { p: vec![0.0; p * p], q: vec![0.0; p * p], ss: 0.0, n: 0.0 }
    }

    /// Adds a batch of rows, as `Lin::add_batch`: `x2s` the squares.
    fn add_batch(&mut self, xs: &[f64], x2s: &[f64], ss: &[f64]) {
        let p = self.p.len().isqrt();
        let nb = ss.len();
        for a in 0..p {
            let pr = &mut self.p[a * p + a..a * p + p];
            for i in 0..nb {
                let x = &xs[i * p..(i + 1) * p];
                let xa = x[a];
                if xa == 0.0 {
                    continue;
                }
                let sa = ss[i] * xa;
                for (r, &xb) in pr.iter_mut().zip(&x[a..]) {
                    *r += sa * xb;
                }
            }
            let qr = &mut self.q[a * p + a..a * p + p];
            for i in 0..nb {
                let x2 = &x2s[i * p..(i + 1) * p];
                let qa = x2[a];
                if qa == 0.0 {
                    continue;
                }
                for (r, &yb) in qr.iter_mut().zip(&x2[a..]) {
                    *r += qa * yb;
                }
            }
        }
        for &s in ss {
            self.ss += s * s;
        }
        self.n += nb as f64;
    }

    fn merge(&mut self, o: &Even) {
        for (a, b) in self.p.iter_mut().zip(&o.p) {
            *a += b;
        }
        for (a, b) in self.q.iter_mut().zip(&o.q) {
            *a += b;
        }
        self.ss += o.ss;
        self.n += o.n;
    }
}

/// A pair of columns, its lean and its noise.
type Pair = (usize, usize, f64, f64);

/// One side's reading.
struct SideRead {
    /// Pooled over every system.
    pooled: Fit,
    /// Each system of the side's kinds: (kind, system, fit).
    systems: Vec<(&'static str, usize, Fit)>,
    /// The bend of each column and its noise (a switch reads none).
    curve: Vec<(f64, f64)>,
    /// Every pair above `PAIR_LIST` of its noise: (a, b, lean, noise).
    pairs: Vec<Pair>,
    /// How many pairs past each bar in `BARS`, and how many were tested.
    past: Vec<usize>,
    tested: usize,
    /// The spread of the twins' half difference and half sum (points),
    /// before any fit, and the twins' points' correlation.
    sd_diff: f64,
    sd_sum: f64,
    rho: f64,
}

/// Rows added to the sums at a time.
const BATCH: usize = 32;

pub const BARS: [f64; 5] = [3.0, 4.0, 4.5, 5.0, 5.5];
/// Pairs listed in `pairs.csv`.
pub const PAIR_LIST: f64 = 4.0;

/// Two-sided chance a pure-luck reading lands past `z` of its noise.
pub fn luck(z: f64) -> f64 {
    erfc(z / std::f64::consts::SQRT_2)
}

fn erfc(x: f64) -> f64 {
    // Abramowitz and Stegun 7.1.26 is too coarse in the far tail; this is
    // the continued fraction's tail form (Numerical Recipes' erfc).
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let r = t
        * (-z * z - 1.265_512_23
            + t * (1.000_023_68
                + t * (0.374_091_96
                    + t * (0.096_784_18
                        + t * (-0.186_288_06
                            + t * (0.278_868_07
                                + t * (-1.135_203_98
                                    + t * (1.488_515_87 + t * (-0.822_152_23 + t * 0.170_872_77)))))))))
            .exp();
    if x >= 0.0 { r } else { 2.0 - r }
}

/// The bar for `m` tests that leaves about one pass to luck.
pub fn bar_for(m: usize) -> f64 {
    let mut z = 2.0;
    while luck(z) * m as f64 > 1.0 && z < 9.0 {
        z += 0.01;
    }
    z
}

fn read_side(rows: &[f32], width: usize, cols: std::ops::Range<usize>, offense: bool, groups: usize) -> SideRead {
    let n = rows.len() / width;
    let pairs_n = n / 2;
    let p = cols.len();
    let threads = rayon::current_num_threads().max(1);
    let row = |g: usize| &rows[g * width..(g + 1) * width];
    let y_of = |k: usize| {
        let (a, b) = (row(2 * k), row(2 * k + 1));
        if offense { (a[0] as f64 - b[0] as f64) / 2.0 } else { -(a[1] as f64 - b[1] as f64) / 2.0 }
    };
    let s_of = |k: usize| {
        let (a, b) = (row(2 * k), row(2 * k + 1));
        if offense { (a[0] as f64 + b[0] as f64) / 2.0 } else { -(a[1] as f64 + b[1] as f64) / 2.0 }
    };
    let h_of = |k: usize, x: &mut Vec<f64>| {
        let (a, b) = (row(2 * k), row(2 * k + 1));
        x.clear();
        x.extend(cols.clone().map(|c| (a[c] as f64 - b[c] as f64) / 2.0));
    };
    // The cell a pair's systems put it in: the offense's 5, the defense's
    // 8 (front by shell).
    let cells = if offense { 5 } else { 8 };
    let cell_of = |k: usize| {
        let (o, f, s) = systems_of(k);
        if offense { o } else { f * 4 + s }
    };
    // The opponent-and-systems group for the twins' sum.
    let group_of = |k: usize| (k % 40) * groups + row(2 * k)[2] as usize;
    let gcount = 40 * groups;
    let mut gsum = vec![0.0; gcount];
    let mut gn = vec![0.0; gcount];
    for k in 0..pairs_n {
        gsum[group_of(k)] += s_of(k);
        gn[group_of(k)] += 1.0;
    }
    let gmean: Vec<f64> = gsum.iter().zip(&gn).map(|(s, n)| if *n > 0.0 { s / n } else { 0.0 }).collect();
    // Twins' raw spreads and correlation.
    let (mut d2, mut s2, mut sa, mut sb, mut saa, mut sbb, mut sab) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for k in 0..pairs_n {
        let (a, b) = (row(2 * k), row(2 * k + 1));
        let c = if offense { 0 } else { 1 };
        let (ya, yb) = (a[c] as f64, b[c] as f64);
        d2 += y_of(k).powi(2);
        s2 += (s_of(k) - gmean[group_of(k)]).powi(2);
        sa += ya;
        sb += yb;
        saa += ya * ya;
        sbb += yb * yb;
        sab += ya * yb;
    }
    let nn = pairs_n as f64;
    let cov = sab / nn - sa / nn * sb / nn;
    let rho = cov / ((saa / nn - (sa / nn).powi(2)).sqrt() * (sbb / nn - (sb / nn).powi(2)).sqrt());
    // One pass, split by thread: each thread's straight sums by cell and
    // its even sums.
    let parts: Vec<(Vec<Lin>, Even)> = (0..threads)
        .into_par_iter()
        .map(|t| {
            let mut lin = vec![Lin::new(p); cells];
            let mut even = Even::new(p);
            // Rows wait in batches (one a cell for the straight sums, one
            // for the even sums) and are added a batch at a time.
            let mut cx: Vec<Vec<f64>> = vec![Vec::with_capacity(BATCH * p); cells];
            let mut cy: Vec<Vec<f64>> = vec![Vec::with_capacity(BATCH); cells];
            let mut ex = Vec::with_capacity(BATCH * p);
            let mut ex2 = Vec::with_capacity(BATCH * p);
            let mut es = Vec::with_capacity(BATCH);
            let mut x = Vec::with_capacity(p);
            let mut k = t;
            while k < pairs_n {
                h_of(k, &mut x);
                let c = cell_of(k);
                cx[c].extend_from_slice(&x);
                cy[c].push(y_of(k));
                if cy[c].len() == BATCH {
                    lin[c].add_batch(&cx[c], &cy[c]);
                    cx[c].clear();
                    cy[c].clear();
                }
                ex.extend_from_slice(&x);
                ex2.extend(x.iter().map(|v| v * v));
                es.push(s_of(k) - gmean[group_of(k)]);
                if es.len() == BATCH {
                    even.add_batch(&ex, &ex2, &es);
                    ex.clear();
                    ex2.clear();
                    es.clear();
                }
                k += threads;
            }
            for c in 0..cells {
                if !cy[c].is_empty() {
                    lin[c].add_batch(&cx[c], &cy[c]);
                }
            }
            if !es.is_empty() {
                even.add_batch(&ex, &ex2, &es);
            }
            (lin, even)
        })
        .collect();
    let mut it = parts.into_iter();
    let (mut lin, mut even) = it.next().unwrap();
    for (l, e) in it {
        for (a, b) in lin.iter_mut().zip(&l) {
            a.merge(b);
        }
        even.merge(&e);
    }
    // The straight fits: pooled, then each system.
    let mut pooled = Lin::new(p);
    for l in &lin {
        pooled.merge(l);
    }
    let systems_list: Vec<(&'static str, usize, Vec<usize>)> = if offense {
        (0..5).map(|o| ("offense", o, vec![o])).collect()
    } else {
        let mut v: Vec<(&'static str, usize, Vec<usize>)> =
            (0..2).map(|f| ("front", f, (0..4).map(|s| f * 4 + s).collect())).collect();
        v.extend((0..4).map(|s| ("shell", s, (0..2).map(|f| f * 4 + s).collect())));
        v
    };
    let systems: Vec<(&'static str, usize, Fit)> = systems_list
        .into_par_iter()
        .filter_map(|(kind, sys, cs)| {
            let mut l = Lin::new(p);
            for c in cs {
                l.merge(&lin[c]);
            }
            l.solve().map(|f| (kind, sys, f))
        })
        .collect();
    let pooled = pooled.solve().expect("more twin pairs than inputs");
    // The R sums (sum of h_a h_b) are the pooled straight sums' x'x.
    let r = &pooled_xx(&lin, p);
    let sigma_s = (even.ss / (even.n - 1.0)).sqrt();
    let mut curve = vec![(0.0, 0.0); p];
    let mut past = vec![0usize; BARS.len()];
    let mut tested = 0;
    let mut list = Vec::new();
    for a in 0..p {
        let rr = r[a * p + a];
        let qq = even.q[a * p + a];
        let den = qq - rr * rr / even.n;
        if den > 0.0 {
            curve[a] = (even.p[a * p + a] / den, sigma_s / den.sqrt());
        }
        for b in a + 1..p {
            let rr = r[a * p + b];
            let den = even.q[a * p + b] - rr * rr / even.n;
            if den <= 1e-9 {
                continue;
            }
            tested += 1;
            let lean = even.p[a * p + b] / den;
            let se = sigma_s / den.sqrt();
            let z = (lean / se).abs();
            for (k, &bar) in BARS.iter().enumerate() {
                if z >= bar {
                    past[k] += 1;
                }
            }
            if z >= PAIR_LIST {
                list.push((a, b, lean, se));
            }
        }
    }
    SideRead {
        pooled,
        systems,
        curve,
        pairs: list,
        past,
        tested,
        sd_diff: (d2 / nn).sqrt(),
        sd_sum: (s2 / nn).sqrt(),
        rho,
    }
}

fn pooled_xx(lin: &[Lin], p: usize) -> Vec<f64> {
    let mut m = vec![0.0; p * p];
    for l in lin {
        for (a, b) in m.iter_mut().zip(&l.xx) {
            *a += b;
        }
    }
    m
}

// ------------------------------------------------------------------ the run

/// What a job's typical starter is worth above the next man up, input by
/// input: the straight worth and the bend over the gap between them.
fn worth_over(beta: f64, curve: f64, gap: f64) -> f64 {
    // His number is the starter's; the next man's is starter + gap. The
    // worth curve about the starter is beta*d + curve*d^2, so the starter
    // is worth 0 - (beta*gap + curve*gap^2) above him.
    -(beta * gap + curve * gap * gap)
}

pub fn run(level: Level, games: usize, seed: u32, out: &Path) -> Result<(), String> {
    if games < 2 || !games.is_multiple_of(2) {
        return Err(format!("games come in twins: an even count, not {games}"));
    }
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let (base, _) = league(level, seed);
    let b = base_team(&base[0], level);
    let lay = layout(&b);
    let mut seen: Vec<usize> = lay.men.iter().map(|m| m.idx).collect();
    seen.sort_unstable();
    seen.dedup();
    if seen.len() != lay.men.len() {
        return Err("the typical team has one man in two watched jobs: no reading".to_string());
    }
    let width = HEAD + lay.width;
    let schema = format!("worth {} games {} seed {} width {}", super::level_name(level), games, seed, width);
    let sp = out.join("schema.txt");
    let path = out.join("rows.f32");
    let mut play_secs = None;
    if path.exists() {
        let old = std::fs::read_to_string(&sp).unwrap_or_default();
        if old.trim() != schema {
            return Err(format!("{} holds another run ({}): use a new folder", out.display(), old.trim()));
        }
    } else {
        eprintln!(
            "{games} games, {} seed {seed}: {} inputs on the offense's 12 men, {} on the defense's",
            super::level_name(level),
            lay.off,
            lay.width - lay.off
        );
        let secs = play_all(&base, &b, &lay, level, games, seed, out)?;
        eprintln!("played [{secs:.0} s]");
        std::fs::write(&sp, &schema).map_err(|e| e.to_string())?;
        std::fs::write(out.join("timing.txt"), format!("{secs:.1} {}\n", rayon::current_num_threads()))
            .map_err(|e| e.to_string())?;
        play_secs = Some(secs);
    }
    if play_secs.is_none()
        && let Ok(t) = std::fs::read_to_string(out.join("timing.txt"))
    {
        play_secs = t.split_whitespace().next().and_then(|s| s.parse().ok());
    }
    let t1 = Instant::now();
    let rows = read_rows(&path)?;
    let n = rows.len() / width;
    if n * width != rows.len() || n < 4 {
        return Err("rows.f32 is damaged".to_string());
    }
    let groups = base.len();
    let off = read_side(&rows, width, HEAD..HEAD + lay.off, true, groups);
    let def = read_side(&rows, width, HEAD + lay.off..width, false, groups);
    drop(rows);
    eprintln!("read [{:.0} s]", t1.elapsed().as_secs_f64());
    let repl = replacement(level, &lay);
    write_all(level, games, seed, out, &b, &lay, &repl, &off, &def, play_secs)
}

#[allow(clippy::too_many_arguments)]
fn write_all(
    level: Level,
    games: usize,
    seed: u32,
    out: &Path,
    b: &Base,
    lay: &Layout,
    repl: &[Repl],
    off: &SideRead,
    def: &SideRead,
    play_secs: Option<f64>,
) -> Result<(), String> {
    let side = |m: &Man| if m.offense { off } else { def };
    let col = |m: &Man, j: usize| if m.offense { m.at + j } else { m.at - lay.off + j };
    // Each input: the starter's number, the next man's, the straight worth,
    // the bend, and the starter's worth above the next man there.
    let mut inputs = vec![
        "side,role,position,input,kind,unit,starter,next_man,slope,slope_noise,bend,bend_noise,worth_above_next,worth_noise"
            .to_string(),
    ];
    let mut men = vec!["role,position,next_man_depth,worth_above_next,noise".to_string()];
    let mut men_json = Vec::new();
    let mut by_kind: std::collections::BTreeMap<&str, Vec<f64>> = Default::default();
    let mut curves_past = [0usize; 2];
    let mut curves_n = 0usize;
    for (mi, m) in lay.men.iter().enumerate() {
        let sr = side(m);
        let gp = &b.team.players[m.idx];
        let rp = &repl[mi];
        let p = sr.pooled.beta.len();
        let mut g = vec![0.0; p];
        let mut total = 0.0;
        let mut curve_var = 0.0;
        for (j, &inp) in m.inputs.iter().enumerate() {
            let c = col(m, j);
            let (start, next) = match inp {
                Input::Rating(a) => (gp.attrs.get(a), rp.attrs[a.index()]),
                Input::Height => (gp.height, rp.height),
                Input::Weight => (gp.weight, rp.weight),
                Input::Arm => (gp.arm, rp.arm),
                Input::Tend(t) => (gp.tend.get(t), gp.tend.get(t)),
                Input::Chem => (gp.chem as f64, gp.chem as f64),
                Input::Consistency => (gp.traits.consistency, gp.traits.consistency),
                Input::Temperament => (gp.traits.temperament, gp.traits.temperament),
                Input::Recovery => (gp.traits.recovery, gp.traits.recovery),
                Input::Link(l) => (gp.links.get(l), gp.links.get(l)),
                Input::Craft(_) => (0.0, 0.0),
            };
            let (beta, se) = (sr.pooled.beta[c], sr.pooled.se[c]);
            let (bend, bse) = if inp.switch() { (0.0, 0.0) } else { sr.curve[c] };
            if !inp.switch() {
                curves_n += 1;
                if bse > 0.0 && (bend / bse).abs() >= 3.0 {
                    curves_past[0] += 1;
                }
                if bse > 0.0 && (bend / bse).abs() >= 4.0 {
                    curves_past[1] += 1;
                }
            }
            let gap = next - start;
            let w = worth_over(beta, bend, gap);
            let wse = (gap * gap * se * se + gap.powi(4) * bse * bse).sqrt();
            g[c] = -gap;
            total += w;
            curve_var += gap.powi(4) * bse * bse;
            // Noise of a 10-point move for ratings, a whole step otherwise.
            let unit = match inp {
                Input::Rating(_) => 10.0,
                Input::Height | Input::Arm => 1.0,
                Input::Weight => 10.0,
                Input::Tend(_) | Input::Consistency | Input::Temperament | Input::Recovery => 4.0,
                Input::Chem => 0.2,
                _ => 1.0,
            };
            by_kind.entry(inp.kind()).or_default().push(se * unit);
            inputs.push(format!(
                "{},{},{:?},{},{},{},{:.3},{:.3},{:.6},{:.6},{:.7},{:.7},{:.4},{:.4}",
                if m.offense { "offense" } else { "defense" },
                m.role,
                m.pos,
                inp.name(),
                inp.kind(),
                inp.unit(),
                start,
                next,
                beta,
                se,
                bend,
                bse,
                w,
                wse
            ));
        }
        // The man's total: the straight part's noise from the fit's own
        // covariance (the inputs read together), plus the bends'.
        let inv = &sr.pooled.inv;
        let mut var = 0.0;
        for a in 0..p {
            if g[a] == 0.0 {
                continue;
            }
            for c in 0..p {
                if g[c] != 0.0 {
                    var += g[a] * inv[a * p + c] * g[c];
                }
            }
        }
        let noise = (sr.pooled.s2 * var + curve_var).sqrt();
        men.push(format!("{},{:?},{},{:.3},{:.3}", m.role, m.pos, rp.depth, total, noise));
        men_json.push(json!({"role": m.role, "worth": total, "noise": noise}));
    }
    std::fs::write(out.join("inputs.csv"), inputs.join("\n") + "\n").map_err(|e| e.to_string())?;
    std::fs::write(out.join("men.csv"), men.join("\n") + "\n").map_err(|e| e.to_string())?;
    // Each system's own slopes.
    let mut sys = vec!["kind,system,role,input,slope,noise".to_string()];
    for m in &lay.men {
        let sr = side(m);
        for (kind, s, fit) in &sr.systems {
            for (j, &inp) in m.inputs.iter().enumerate() {
                let c = col(m, j);
                sys.push(format!(
                    "{kind},{},{},{},{:.6},{:.6}",
                    sys_name(kind, *s),
                    m.role,
                    inp.name(),
                    fit.beta[c],
                    fit.se[c]
                ));
            }
        }
    }
    std::fs::write(out.join("systems.csv"), sys.join("\n") + "\n").map_err(|e| e.to_string())?;
    // The pairs past `PAIR_LIST` of their noise.
    let name_of = |offense: bool, c: usize| -> String {
        let base = if offense { 0 } else { lay.off };
        let m = lay
            .men
            .iter()
            .find(|m| m.offense == offense && c + base >= m.at && c + base < m.at + m.inputs.len())
            .unwrap();
        format!("{} {}", m.role, m.inputs[c + base - m.at].name())
    };
    let mut pairs = vec!["side,first,second,lean,noise,times_noise".to_string()];
    let mut both: Vec<(bool, &Pair)> =
        off.pairs.iter().map(|x| (true, x)).chain(def.pairs.iter().map(|x| (false, x))).collect();
    both.sort_by(|a, b| (b.1.2 / b.1.3).abs().total_cmp(&(a.1.2 / a.1.3).abs()));
    for (o, (a, c, lean, se)) in &both {
        pairs.push(format!(
            "{},{},{},{:.7},{:.7},{:.2}",
            if *o { "offense" } else { "defense" },
            name_of(*o, *a),
            name_of(*o, *c),
            lean,
            se,
            lean / se
        ));
    }
    std::fs::write(out.join("pairs.csv"), pairs.join("\n") + "\n").map_err(|e| e.to_string())?;
    // The summary the cost read uses.
    let tested = off.tested + def.tested;
    let bar = bar_for(tested);
    let passed: Vec<&(bool, &Pair)> = both.iter().filter(|x| (x.1.2 / x.1.3).abs() >= bar).collect();
    let median = |v: &mut Vec<f64>| {
        v.sort_by(|a, b| a.total_cmp(b));
        if v.is_empty() { 0.0 } else { v[v.len() / 2] }
    };
    let kinds: Value = by_kind
        .iter()
        .map(|(k, v)| {
            let mut v = v.clone();
            (k.to_string(), json!({"median_noise": median(&mut v), "count": v.len()}))
        })
        .collect::<serde_json::Map<_, _>>()
        .into();
    let worst_man = men_json.iter().map(|m| m["noise"].as_f64().unwrap()).fold(0.0, f64::max);
    let mut man_noise: Vec<f64> = men_json.iter().map(|m| m["noise"].as_f64().unwrap()).collect();
    let summary = json!({
        "level": super::level_name(level),
        "games": games,
        "seed": seed,
        "commit": std::env::var("AFM_COMMIT").or_else(|_| std::env::var("GITHUB_SHA")).unwrap_or_default(),
        "threads": rayon::current_num_threads(),
        "play_seconds": play_secs,
        "inputs_offense": lay.off,
        "inputs_defense": lay.width - lay.off,
        "kinds": kinds,
        "men": men_json,
        "man_noise_median": median(&mut man_noise),
        "man_noise_worst": worst_man,
        "sd_diff": [off.sd_diff, def.sd_diff],
        "sd_sum": [off.sd_sum, def.sd_sum],
        "rho": [off.rho, def.rho],
        "curves": {"tested": curves_n, "past3": curves_past[0], "past4": curves_past[1]},
        "pairs": {
            "tested": tested,
            "bars": BARS,
            "past": BARS.iter().enumerate().map(|(k, _)| off.past[k] + def.past[k]).collect::<Vec<_>>(),
            "bar": bar,
            "passed": passed.len(),
            "passed_list": passed.iter().take(200).map(|(o, (a, c, lean, se))| json!({
                "side": if *o { "offense" } else { "defense" },
                "first": name_of(*o, *a), "second": name_of(*o, *c),
                "lean": lean, "noise": se,
                "moves": [move_size(lay, *o, *a), move_size(lay, *o, *c)],
            })).collect::<Vec<_>>(),
        },
    });
    std::fs::write(out.join("summary.json"), serde_json::to_string_pretty(&summary).unwrap())
        .map_err(|e| e.to_string())?;
    std::fs::write(out.join("report.md"), level_report(&summary)).map_err(|e| e.to_string())?;
    eprintln!("wrote {}", out.display());
    Ok(())
}

/// How far a second test would move a column's input either way (a switch
/// is its whole on against off).
fn move_size(lay: &Layout, offense: bool, c: usize) -> f64 {
    let base = if offense { 0 } else { lay.off };
    let m =
        lay.men.iter().find(|m| m.offense == offense && c + base >= m.at && c + base < m.at + m.inputs.len()).unwrap();
    match m.inputs[c + base - m.at] {
        Input::Rating(_) => RATING,
        Input::Height => HEIGHT,
        Input::Weight => WEIGHT * 250.0,
        Input::Arm => ARM,
        Input::Tend(_) => TEND,
        Input::Chem => CHEM,
        Input::Consistency | Input::Temperament | Input::Recovery => TRAIT,
        Input::Link(_) | Input::Craft(_) => 0.5,
    }
}

// ------------------------------------------------------------------ the reports

/// How sure a table should be (proposed, not confirmed): a job's whole
/// worth above the next man up to a tenth of a point a game, and a
/// 10-point rating move to two hundredths.
pub const MAN_TARGET: f64 = 0.1;
pub const MOVE_TARGET: f64 = 0.02;

fn games_for(games: f64, noise: f64, target: f64) -> f64 {
    if target <= 0.0 { 0.0 } else { games * (noise / target).powi(2) }
}

fn level_report(s: &Value) -> String {
    let mut o = String::new();
    let games = s["games"].as_f64().unwrap();
    o += &format!(
        "# Value measure pilot: {} ({} games, seed {}, engine {})\n\n",
        s["level"].as_str().unwrap(),
        games,
        s["seed"],
        s["commit"].as_str().unwrap_or("")
    );
    o += &format!(
        "Inputs moved: {} on the offense's 12 men, {} on the defense's 12.\n\n",
        s["inputs_offense"], s["inputs_defense"]
    );
    o += "## Each input's noise\n\nHow far a reading can be off by luck (one noise), for a typical move of each kind: a 10-point rating move, an inch, 10 pounds, 4 steps of a tendency or hidden trait, a fifth of chemistry's range, a switch on against off. In points a game.\n\n";
    for (k, v) in s["kinds"].as_object().unwrap() {
        o += &format!("- {k}: {:.3} ({} inputs)\n", v["median_noise"].as_f64().unwrap(), v["count"]);
    }
    o += &format!(
        "\nA job's typical starter above the next man up: noise {:.3} points a game for the middle job, {:.3} for the worst.\n\n",
        s["man_noise_median"].as_f64().unwrap(),
        s["man_noise_worst"].as_f64().unwrap()
    );
    o += "| Job | Worth above the next man up | Noise |\n| --- | --- | --- |\n";
    for m in s["men"].as_array().unwrap() {
        o += &format!(
            "| {} | {:+.2} | {:.2} |\n",
            m["role"].as_str().unwrap(),
            m["worth"].as_f64().unwrap(),
            m["noise"].as_f64().unwrap()
        );
    }
    let rating = s["kinds"]["rating"]["median_noise"].as_f64().unwrap_or(0.0);
    o += &format!(
        "\n## Games a table needs\n\nAt this level, one table for every system together: {:.0} games for every job's worth to ±{MAN_TARGET} points, {:.0} for a middle rating's 10-point move to ±{MOVE_TARGET}.\n\n",
        games_for(games, s["man_noise_worst"].as_f64().unwrap(), MAN_TARGET),
        games_for(games, rating, MOVE_TARGET)
    );
    let c = &s["curves"];
    o += &format!(
        "## Bends\n\n{} inputs read along a range; {} bend past 3 of their noise (luck alone gives about {:.0}), {} past 4 (luck about {:.1}).\n\n",
        c["tested"],
        c["past3"],
        c["tested"].as_f64().unwrap() * luck(3.0),
        c["past4"],
        c["tested"].as_f64().unwrap() * luck(4.0)
    );
    let p = &s["pairs"];
    let tested = p["tested"].as_f64().unwrap();
    o += &format!(
        "## Pairs\n\n{} pairs tested on the same side.\n\n| Past this many noises | Pairs | Luck alone |\n| --- | --- | --- |\n",
        tested
    );
    for (k, bar) in BARS.iter().enumerate() {
        o += &format!("| {bar} | {} | {:.1} |\n", p["past"][k], tested * luck(*bar));
    }
    o += &format!(
        "\nThe bar that leaves about one pass to luck: {:.2}. Passed: {}.\n",
        p["bar"].as_f64().unwrap(),
        p["passed"]
    );
    o
}

/// The cost of the full tables (lane VM1) from each level's pilot summary.
pub fn cost(dirs: &[std::path::PathBuf], out: &Path) -> Result<(), String> {
    let mut sums = Vec::new();
    for d in dirs {
        let t = std::fs::read_to_string(d.join("summary.json")).map_err(|e| format!("{}: {e}", d.display()))?;
        sums.push(serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())?);
    }
    let mut o = String::from("# Value measure pilot: what the full tables cost\n\n");
    o += "| Level | Games run | Seconds a game (4 cores) | Games: every job to ±0.1 | Games: a rating's 10 points to ±0.02 | Games: one table per offense | Hours on 4 cores |\n| --- | --- | --- | --- | --- | --- | --- |\n";
    let mut total_h = 0.0;
    for s in &sums {
        let games = s["games"].as_f64().unwrap();
        let threads = s["threads"].as_f64().unwrap_or(4.0);
        let secs = s["play_seconds"].as_f64().unwrap_or(0.0) * threads / 4.0;
        let per = secs / games;
        let man = games_for(games, s["man_noise_worst"].as_f64().unwrap(), MAN_TARGET);
        let mv = games_for(games, s["kinds"]["rating"]["median_noise"].as_f64().unwrap_or(0.0), MOVE_TARGET);
        let need = man.max(mv);
        // Each offense's own table sees a fifth of the games.
        let per_sys = need * 5.0;
        let h = per_sys * per / 3600.0;
        total_h += h;
        o += &format!(
            "| {} | {:.0} | {:.4} | {:.0} | {:.0} | {:.0} | {:.1} |\n",
            s["level"].as_str().unwrap(),
            games,
            per,
            man,
            mv,
            per_sys,
            h
        );
    }
    o += &format!("\nAll levels, a table per system: about {total_h:.1} hours on 4 cores.\n\n");
    // Second tests: each pass on its own games, both moved, each alone and
    // neither, four games a seed; enough games that a pair at half its
    // first reading stands past 3 of its noise.
    for s in &sums {
        let list = s["pairs"]["passed_list"].as_array().unwrap();
        if list.is_empty() {
            continue;
        }
        let rho = (s["rho"][0].as_f64().unwrap() + s["rho"][1].as_f64().unwrap()) / 2.0;
        let sd =
            (s["sd_sum"][0].as_f64().unwrap() + s["sd_sum"][1].as_f64().unwrap()) / 2.0 * (2.0 / (1.0 + rho)).sqrt();
        let per = s["play_seconds"].as_f64().unwrap_or(0.0) * s["threads"].as_f64().unwrap_or(4.0)
            / 4.0
            / s["games"].as_f64().unwrap();
        let mut g = 0.0;
        for p in list {
            let h = p["lean"].as_f64().unwrap().abs() / 2.0;
            let (ma, mb) = (p["moves"][0].as_f64().unwrap(), p["moves"][1].as_f64().unwrap());
            let effect = h * ma * mb;
            // One seed's four games read the pair with noise sd*sqrt(1-rho)/2.
            let seeds = (3.0 * sd * (1.0 - rho).max(0.05).sqrt() / 2.0 / effect).powi(2);
            g += 4.0 * seeds.ceil();
        }
        o += &format!(
            "{}: {} pairs passed; their second tests need about {:.0} games, {:.1} hours on 4 cores.\n",
            s["level"].as_str().unwrap(),
            list.len(),
            g,
            g * per / 3600.0
        );
    }
    std::fs::write(out, &o).map_err(|e| e.to_string())?;
    println!("{o}");
    Ok(())
}
