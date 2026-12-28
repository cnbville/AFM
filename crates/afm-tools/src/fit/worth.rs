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
//! `fit_check worth <level> [games] [seed] [out]` plays the games on one
//! machine and keeps only their sums (`<out>/sums.bin`, so a second call
//! reads again without playing), then reads them as the full tables do
//! (`tables`, lane VM1, which splits a level's games over machines).
//! `fit_check worth-cost <out>...` reads the levels' summaries and writes
//! the cost of the full tables. Nothing here changes a game or the world.

use afm_engine::same::Same;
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
use serde_json::Value;

use super::values::{MOVED, invert, systems_of};
use super::{Base, game_seed, role};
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
pub const HEAD: usize = 4;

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

/// One input's spread among a level's starters at a position (lane VM2).
pub struct Spread {
    pub pos: Position,
    pub input: Input,
    pub mean: f64,
    pub sd: f64,
    pub men: usize,
}

/// How many men hold the value tables' jobs at a position: the depth
/// chart places before each job's next man up (`repl_depth`), so the
/// nickel corner and the third linebacker count and the fullback doesn't.
pub fn job_men(pos: Position) -> usize {
    match pos {
        Position::WR | Position::IOL | Position::LB | Position::CB => 3,
        Position::OT | Position::EDGE | Position::DT | Position::S => 2,
        _ => 1,
    }
}

/// How far apart the level's starters are in each rating, height, weight
/// and arm length, position by position (value model lane VM2,
/// `docs/value-vs-real.md`): the mean and standard deviation over the men
/// who hold the value tables' jobs there (`job_men` a team) on the same 64
/// teams `replacement` reads. Real charting says how far apart real
/// starters are in what a skill does; a slope times this spread is the
/// engine's same number.
pub fn spreads(level: Level) -> Vec<Spread> {
    use Position as Ps;
    let league = afm_engine::game::synthetic::synthetic_league(level, 64, 0x7E_1CA1);
    let margin = if level == Level::HS { 4.0 } else { 99.0 };
    let charts: Vec<_> = league.iter().map(|t| depth_chart(t, margin)).collect();
    let mut out = Vec::new();
    for pos in [Ps::QB, Ps::RB, Ps::WR, Ps::TE, Ps::OT, Ps::IOL, Ps::EDGE, Ps::DT, Ps::LB, Ps::CB, Ps::S] {
        let men: Vec<_> = league
            .iter()
            .zip(&charts)
            .flat_map(|(t, d)| d.list(pos).iter().take(job_men(pos)).map(|&i| &t.players[i]))
            .collect();
        let n = men.len();
        if n == 0 {
            continue;
        }
        let mut push = |input: Input, v: &dyn Fn(&afm_engine::game::roster::GamePlayer) -> f64| {
            let mean = men.iter().map(|p| v(p)).sum::<f64>() / n as f64;
            let var = men.iter().map(|p| (v(p) - mean).same_powi(2)).sum::<f64>() / n as f64;
            out.push(Spread { pos, input, mean, sd: var.sqrt(), men: n });
        };
        for a in Attr::ALL {
            push(Input::Rating(a), &|p| p.attrs.get(a));
        }
        push(Input::Height, &|p| p.height);
        push(Input::Weight, &|p| p.weight);
        push(Input::Arm, &|p| p.arm);
    }
    out
}

/// Writes `spreads.csv` in `data` for every level (`fit_check worth-spread`).
pub fn write_spreads(data: &Path) -> Result<(), String> {
    use std::fmt::Write as _;
    let mut s = String::from(
        "# Starters' spread by input (lane VM2, docs/value-vs-real.md): the men who hold the value tables' jobs at \
         each position on the 64 teams their replacement reads (synthetic_league seed 0x7E1CA1)\n\
         level,position,input,unit,mean,sd,men\n",
    );
    for (level, name) in [(Level::FBS, "FBS"), (Level::FCS, "FCS"), (Level::NFL, "NFL"), (Level::HS, "HS")] {
        for r in spreads(level) {
            let _ = writeln!(
                s,
                "{name},{:?},{},{},{:.3},{:.3},{}",
                r.pos,
                r.input.name(),
                r.input.unit(),
                r.mean,
                r.sd,
                r.men
            );
        }
    }
    std::fs::create_dir_all(data).map_err(|e| format!("{}: {e}", data.display()))?;
    let f = data.join("spreads.csv");
    std::fs::write(&f, s).map_err(|e| format!("{}: {e}", f.display()))
}

// ------------------------------------------------------------------ playing

/// Plays twin pairs `k0..k1` (games 2k and 2k+1) into rows, in order, a
/// block of games at a time on every core.
#[allow(clippy::too_many_arguments)]
pub fn play_pairs(base: &[Squad], b: &Base, lay: &Layout, level: Level, seed: u32, k0: usize, k1: usize) -> Vec<f32> {
    let width = HEAD + lay.width;
    let games = 2 * (k1 - k0);
    let mut rows = Vec::with_capacity(games * width);
    let t0 = Instant::now();
    let block = 2_000;
    let mut done = 0;
    while done < games {
        let end = (done + block).min(games);
        let part: Vec<Vec<f32>> =
            (done..end).into_par_iter().map(|g| play(base, b, lay, level, seed, 2 * k0 + g)).collect();
        for r in part {
            rows.extend_from_slice(&r);
        }
        done = end;
        if done.is_multiple_of(20_000) || done == games {
            let el = t0.elapsed().as_secs_f64();
            eprintln!(
                "{done} of {games} games [{el:.0} s, eta {:.0} min]",
                el / done as f64 * (games - done) as f64 / 60.0
            );
        }
    }
    rows
}

// ------------------------------------------------------------------ reading

/// Sums over twin pairs for one side's straight fit: x'x (upper triangle),
/// x'y, y'y and the count.
#[derive(Clone)]
pub struct Lin {
    pub xx: Vec<f64>,
    pub xy: Vec<f64>,
    pub yy: f64,
    pub n: f64,
}

impl Lin {
    pub fn new(p: usize) -> Lin {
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

    pub fn merge(&mut self, o: &Lin) {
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
    pub fn solve(&self) -> Option<Fit> {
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

pub struct Fit {
    pub beta: Vec<f64>,
    pub se: Vec<f64>,
    pub inv: Vec<f64>,
    pub s2: f64,
}

/// Sums over twin pairs for one side's bends and pairs: the twins' sum
/// (less its opponent-and-systems mean) against each product of moves.
#[derive(Clone)]
pub struct Even {
    /// sum of s * h_a * h_b (upper triangle)
    pub p: Vec<f64>,
    /// sum of h_a^2 * h_b^2
    pub q: Vec<f64>,
    pub ss: f64,
    pub n: f64,
}

impl Even {
    pub fn new(p: usize) -> Even {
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

    pub fn merge(&mut self, o: &Even) {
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

/// One side's sums over a share of a level's twin pairs (one machine's):
/// the straight sums by cell (the offense's 5 systems, the defense's 8
/// fronts by coverage families), the even sums and the twins' raw spreads.
/// Machines' sums add (`merge`). Each machine centers the twins' sum on its
/// own games' mean for each opponent and set of systems, which only takes
/// out what a pair of moves can't explain.
#[derive(Clone)]
pub struct SideSums {
    pub offense: bool,
    pub lin: Vec<Lin>,
    pub even: Even,
    /// The twins' half difference squared, half sum (centered) squared,
    /// and their two points' sums for the correlation: d2, s2, sa, sb,
    /// saa, sbb, sab and the twin pairs.
    pub raw: [f64; 8],
    /// The opponent-and-systems groups the twins' sum was centered on
    /// (each machine centers its own pairs, so each spends its own).
    pub groups: f64,
}

/// Bytes that open a sums file, and its version.
const SUMS_MAGIC: f64 = 7_312_027.0;

impl SideSums {
    pub fn p(&self) -> usize {
        self.even.p.len().isqrt()
    }

    pub fn merge(&mut self, o: &SideSums) {
        for (a, b) in self.lin.iter_mut().zip(&o.lin) {
            a.merge(b);
        }
        self.even.merge(&o.even);
        for (a, b) in self.raw.iter_mut().zip(&o.raw) {
            *a += b;
        }
        self.groups += o.groups;
    }

    /// The pooled straight sums' x'x (the sum of h_a h_b, upper triangle).
    pub fn pooled_xx(&self) -> Vec<f64> {
        let p = self.p();
        let mut m = vec![0.0; p * p];
        for l in &self.lin {
            for (a, b) in m.iter_mut().zip(&l.xx) {
                *a += b;
            }
        }
        m
    }

    /// The sums as little-endian numbers: the upper triangles only.
    pub fn write(&self, out: &mut Vec<u8>) {
        let p = self.p();
        let mut put = |v: f64| out.extend_from_slice(&v.to_le_bytes());
        put(SUMS_MAGIC);
        put(if self.offense { 1.0 } else { 0.0 });
        put(p as f64);
        put(self.lin.len() as f64);
        let tri = |m: &Vec<f64>, put: &mut dyn FnMut(f64)| {
            for a in 0..p {
                for b in a..p {
                    put(m[a * p + b]);
                }
            }
        };
        for l in &self.lin {
            tri(&l.xx, &mut put);
            for &v in &l.xy {
                put(v);
            }
            put(l.yy);
            put(l.n);
        }
        tri(&self.even.p, &mut put);
        tri(&self.even.q, &mut put);
        put(self.even.ss);
        put(self.even.n);
        for &v in &self.raw {
            put(v);
        }
        put(self.groups);
    }

    /// Reads what `write` wrote from `at` on, moving `at` past it.
    pub fn read(bytes: &[u8], at: &mut usize) -> Result<SideSums, String> {
        let mut get = || -> Result<f64, String> {
            let s = bytes.get(*at..*at + 8).ok_or("the sums file ends early")?;
            *at += 8;
            Ok(f64::from_le_bytes(s.try_into().unwrap()))
        };
        if get()? != SUMS_MAGIC {
            return Err("not a sums file of this version".into());
        }
        let offense = get()? == 1.0;
        let p = get()? as usize;
        let cells = get()? as usize;
        let tri = |get: &mut dyn FnMut() -> Result<f64, String>| -> Result<Vec<f64>, String> {
            let mut m = vec![0.0; p * p];
            for a in 0..p {
                for b in a..p {
                    m[a * p + b] = get()?;
                }
            }
            Ok(m)
        };
        let mut lin = Vec::with_capacity(cells);
        for _ in 0..cells {
            let xx = tri(&mut get)?;
            let xy = (0..p).map(|_| get()).collect::<Result<Vec<_>, _>>()?;
            let yy = get()?;
            let n = get()?;
            lin.push(Lin { xx, xy, yy, n });
        }
        let ep = tri(&mut get)?;
        let eq = tri(&mut get)?;
        let even = Even { p: ep, q: eq, ss: get()?, n: get()? };
        let mut raw = [0.0; 8];
        for v in raw.iter_mut() {
            *v = get()?;
        }
        let groups = get()?;
        Ok(SideSums { offense, lin, even, raw, groups })
    }
}

/// One side's reading.
pub struct SideRead {
    /// Pooled over every system.
    pub pooled: Fit,
    /// Each system of the side's kinds: (kind, system, fit).
    pub systems: Vec<(&'static str, usize, Fit)>,
    /// The bend of each column and its noise (a switch reads none).
    pub curve: Vec<(f64, f64)>,
    /// Every pair above `PAIR_LIST` of its noise: (a, b, lean, noise).
    pub pairs: Vec<Pair>,
    /// How many pairs past each bar in `BARS`, and how many were tested.
    pub past: Vec<usize>,
    pub tested: usize,
    /// The spread of the twins' half difference and half sum (points),
    /// before any fit, the twins' points' correlation, and the spread of
    /// the twins' sum the pairs read against.
    pub sd_diff: f64,
    pub sd_sum: f64,
    pub rho: f64,
    pub sigma_s: f64,
    /// What a bend's or pair's reading is multiplied by for the groups
    /// taken out of the twins' sum (n / (n - groups)).
    pub center: f64,
}

/// A pair of columns, its lean and its noise.
pub type Pair = (usize, usize, f64, f64);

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
            .same_exp();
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

/// One side's sums over a block of rows: twin pair `k` of the block is the
/// level's pair `k0 + k` (its systems), `groups` the league's teams.
pub fn side_sums(
    rows: &[f32],
    width: usize,
    cols: std::ops::Range<usize>,
    offense: bool,
    groups: usize,
    k0: usize,
) -> SideSums {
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
        let (o, f, s) = systems_of(k0 + k);
        if offense { o } else { f * 4 + s }
    };
    // The opponent-and-systems group for the twins' sum.
    let group_of = |k: usize| ((k0 + k) % 40) * groups + row(2 * k)[2] as usize;
    let gcount = 40 * groups;
    let mut gsum = vec![0.0; gcount];
    let mut gn = vec![0.0; gcount];
    for k in 0..pairs_n {
        gsum[group_of(k)] += s_of(k);
        gn[group_of(k)] += 1.0;
    }
    let gmean: Vec<f64> = gsum.iter().zip(&gn).map(|(s, n)| if *n > 0.0 { s / n } else { 0.0 }).collect();
    // Twins' raw spreads and correlation.
    let mut raw = [0.0; 8];
    for k in 0..pairs_n {
        let (a, b) = (row(2 * k), row(2 * k + 1));
        let c = if offense { 0 } else { 1 };
        let (ya, yb) = (a[c] as f64, b[c] as f64);
        raw[0] += y_of(k).same_powi(2);
        raw[1] += (s_of(k) - gmean[group_of(k)]).same_powi(2);
        raw[2] += ya;
        raw[3] += yb;
        raw[4] += ya * ya;
        raw[5] += yb * yb;
        raw[6] += ya * yb;
    }
    raw[7] = pairs_n as f64;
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
    let groups = gn.iter().filter(|&&n| n > 0.0).count() as f64;
    SideSums { offense, lin, even, raw, groups }
}

/// Reads one side from its sums: the pooled straight fit and each
/// system's, every column's bend and every pair.
pub fn solve_side(s: &SideSums) -> SideRead {
    let offense = s.offense;
    let p = s.p();
    let lin = &s.lin;
    let even = &s.even;
    let nn = s.raw[7];
    let cov = s.raw[6] / nn - s.raw[2] / nn * s.raw[3] / nn;
    let rho = cov
        / ((s.raw[4] / nn - (s.raw[2] / nn).same_powi(2)).sqrt()
            * (s.raw[5] / nn - (s.raw[3] / nn).same_powi(2)).sqrt());
    // The straight fits: pooled, then each system.
    let mut pooled = Lin::new(p);
    for l in lin {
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
    let r = &s.pooled_xx();
    // Each group's mean was taken out of the twins' sum, so a bend's or
    // pair's reading keeps (n - groups) / n of its size: it and its noise
    // are given that back (the spread is kept as it was left, so a pure-luck
    // reading stays as far past its noise as luck puts it).
    let sigma_s = (even.ss / (even.n - 1.0)).sqrt();
    let center = even.n / (even.n - s.groups).max(1.0);
    let mut curve = vec![(0.0, 0.0); p];
    let mut past = vec![0usize; BARS.len()];
    let mut tested = 0;
    let mut list = Vec::new();
    for a in 0..p {
        let rr = r[a * p + a];
        let qq = even.q[a * p + a];
        let den = qq - rr * rr / even.n;
        if den > 0.0 {
            curve[a] = (center * even.p[a * p + a] / den, center * sigma_s / den.sqrt());
        }
        for b in a + 1..p {
            let rr = r[a * p + b];
            let den = even.q[a * p + b] - rr * rr / even.n;
            if den <= 1e-9 {
                continue;
            }
            tested += 1;
            let lean = center * even.p[a * p + b] / den;
            let se = center * sigma_s / den.sqrt();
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
        sd_diff: (s.raw[0] / nn).sqrt(),
        sd_sum: (s.raw[1] / nn).sqrt(),
        rho,
        sigma_s,
        center,
    }
}

// ------------------------------------------------------------------ the run

/// What a job's typical starter is worth above the next man up, input by
/// input: the straight worth and the bend over the gap between them.
pub fn worth_over(beta: f64, curve: f64, gap: f64, reach: f64) -> f64 {
    // His number is the starter's; the next man's is starter + gap. The
    // worth curve about the starter is beta*d + curve*d^2, so the starter
    // is worth 0 - (beta*gap + curve*gap^2) above him; past the moves'
    // reach the bend goes on straight (`bend_over`).
    -(beta * gap + curve * bend_over(gap, reach))
}

/// What a bend adds over a gap: the gap squared inside the moves' reach
/// (where the bend was read), and past it the square's tangent at the
/// reach, so a bend read inside the moves is never carried further than its
/// own slope at their edge.
pub fn bend_over(gap: f64, reach: f64) -> f64 {
    let a = gap.abs();
    if reach <= 0.0 || a <= reach { gap * gap } else { reach * (2.0 * a - reach) }
}

/// The whole measure on one machine (the pilot's way): plays every game as
/// one shard into `out`, then reads it there (`tables::shard`,
/// `tables::read`). A folder that already holds the games' sums is read
/// again without playing.
pub fn run(level: Level, games: usize, seed: u32, out: &Path) -> Result<(), String> {
    if !out.join("sums.bin").exists() {
        super::tables::shard(level, games, seed, 0, 1, out)?;
    }
    super::tables::read(level, &[out.to_path_buf()], None, out)
}

/// How far a second test would move a column's input either way (a switch
/// is its whole on against off).
pub fn move_size(inp: Input) -> f64 {
    match inp {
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

/// How sure a table should be (confirmed by Cain 2026-12-07): a job's whole
/// worth above the next man up to a tenth of a point a game, and a
/// 10-point rating move to two hundredths.
pub const MAN_TARGET: f64 = 0.1;
pub const MOVE_TARGET: f64 = 0.02;

pub fn games_for(games: f64, noise: f64, target: f64) -> f64 {
    if target <= 0.0 { 0.0 } else { games * (noise / target).same_powi(2) }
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
            let seeds = (3.0 * sd * (1.0 - rho).max(0.05).sqrt() / 2.0 / effect).same_powi(2);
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
