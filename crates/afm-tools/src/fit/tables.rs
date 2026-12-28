//! The value model's full tables (lane VM1, `docs/design/value-model.md`):
//! the pilot's measure (`worth`) at every level, at the pilot's sizes, split
//! over machines.
//!
//! - `shard`: one machine plays its share of a level's twin pairs and keeps
//!   only their sums (`sums.bin`, `meta.json`): the straight sums by
//!   system, the even sums and the twins' spreads. Sums add.
//! - `read`: adds the machines' sums and reads the level: each input's
//!   worth pooled over the systems, with a system's own number only where
//!   the systems of a kind differ past their noise (lane SF11's pooling,
//!   `values::pool`); each input's bend; each job's worth above the man who
//!   would play instead (the next man up on the level's depth charts, and at
//!   the NFL the typical man just past the 53); every same-side pair; the
//!   rooms read as rooms (a group's same input for the man it serves, and
//!   the room's own spread); and each flaw and tool priced through its owner
//!   rating's worth at the job times how often its own situation comes up.
//! - `second`: every pair and room past its bar gets a second test on new
//!   games: its two moves played all four ways on the same game (both up,
//!   both down, one up and the other down), so the straight worth and the
//!   bends cancel and only how the two work together is left. It counts
//!   only if it holds.
//! - `situations` (the `engine-reads` feature): how often each flaw's or
//!   tool's situation comes up for its man, as a share of the snaps the
//!   engine reads its owner rating of him.
//! - `assemble`: every level's tables into `crates/afm-engine/data/value/`,
//!   each file opening with the engine commit it was measured on.
//!
//! Nothing here changes a game or the world.

use afm_engine::same::Same;
use std::path::{Path, PathBuf};
use std::time::Instant;

use afm_engine::craft;
#[cfg(feature = "engine-reads")]
use afm_engine::craft::Craft;
use afm_engine::game::guide::Guidelines;
use afm_engine::game::roster::{Caller, GameTeam, depth_chart};
use afm_engine::game::synthetic::typical_craft;
use afm_engine::game::{Conditions, Venue, quick_game_in};
use afm_engine::player::Level;
use afm_engine::world::systems::{FRONTS, Kind, OFFENSES, SHELLS};
use rayon::prelude::*;
use serde_json::{Value, json};

use super::values::{chi2_95, sys_name, systems_of};
use super::worth::{
    BARS, HEAD, Input, Layout, Man, PAIR_LIST, Repl, SideRead, SideSums, WEIGHT, bar_for, bend_over, layout, luck,
    move_size, play_pairs, replacement, side_sums, solve_side, worth_over,
};
use super::{Base, base_team, game_seed, league, level_name};
use crate::ab::{Knob, Part, Squad, change_one};

/// The rooms read as rooms: the jobs of each group that serves together.
pub const ROOMS: &[(&str, &[&str])] = &[
    ("line", &["LT", "LG", "C", "RG", "RT"]),
    ("receivers", &["X", "Z", "SLOT"]),
    ("edges", &["EDGE1", "EDGE2"]),
    ("tackles", &["DT1", "DT2"]),
    ("linebackers", &["SAM", "MIKE", "WILL"]),
    ("corners", &["CB1", "CB2", "NCB"]),
    ("safeties", &["FS", "SS"]),
];

/// A second test's reading must stand past this many of its own noises,
/// the same way as the first, to hold; it plays until its noise is the
/// first reading over `SECOND_SHARPER`.
pub const SECOND_HOLD: f64 = 3.0;
pub const SECOND_SHARPER: f64 = 5.0;

fn commits() -> (String, String) {
    let commit = std::env::var("AFM_COMMIT").or_else(|_| std::env::var("GITHUB_SHA")).unwrap_or_default();
    let engine = std::env::var("AFM_ENGINE_COMMIT").unwrap_or_else(|_| commit.clone());
    (commit, engine)
}

fn load_json(p: &Path) -> Result<Value, String> {
    let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))
}

fn write(p: &Path, s: &str) -> Result<(), String> {
    std::fs::write(p, s).map_err(|e| format!("{}: {e}", p.display()))
}

fn distinct_men(lay: &Layout) -> Result<(), String> {
    let mut seen: Vec<usize> = lay.men.iter().map(|m| m.idx).collect();
    seen.sort_unstable();
    seen.dedup();
    if seen.len() != lay.men.len() {
        return Err("the typical team has one man in two watched jobs: no reading".to_string());
    }
    Ok(())
}

/// The level, its team 0 and its watched men, as every machine builds them.
fn setup(level: Level, seed: u32) -> Result<(Vec<Squad>, Base, Layout), String> {
    let (base, _) = league(level, seed);
    let b = base_team(&base[0], level);
    let lay = layout(&b);
    distinct_men(&lay)?;
    Ok((base, b, lay))
}

// ------------------------------------------------------------------ a machine's share

/// Plays twin pairs `shard * pairs / shards` up to the next shard's first
/// (pairs = games / 2) and writes their sums to `out/sums.bin` and what
/// they are to `out/meta.json`.
pub fn shard(level: Level, games: usize, seed: u32, shard: usize, shards: usize, out: &Path) -> Result<(), String> {
    if games < 2 || !games.is_multiple_of(2) {
        return Err(format!("games come in twins: an even count, not {games}"));
    }
    if shards == 0 || shard >= shards {
        return Err(format!("no shard {shard} of {shards}"));
    }
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let (base, b, lay) = setup(level, seed)?;
    let pairs = games / 2;
    let (k0, k1) = (shard * pairs / shards, (shard + 1) * pairs / shards);
    let width = HEAD + lay.width;
    eprintln!(
        "{} seed {seed}: games {} to {} of {games} (shard {} of {shards}); {} inputs on the offense's 12 men, {} on the defense's",
        level_name(level),
        2 * k0,
        2 * k1,
        shard + 1,
        lay.off,
        lay.width - lay.off
    );
    let t0 = Instant::now();
    let rows = play_pairs(&base, &b, &lay, level, seed, k0, k1);
    let play_secs = t0.elapsed().as_secs_f64();
    let t1 = Instant::now();
    let groups = base.len();
    let off = side_sums(&rows, width, HEAD..HEAD + lay.off, true, groups, k0);
    let def = side_sums(&rows, width, HEAD + lay.off..width, false, groups, k0);
    drop(rows);
    let mut bytes = Vec::new();
    off.write(&mut bytes);
    def.write(&mut bytes);
    let tmp = out.join("sums.bin.part");
    std::fs::write(&tmp, &bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, out.join("sums.bin")).map_err(|e| e.to_string())?;
    let (commit, engine) = commits();
    let meta = json!({
        "level": level_name(level),
        "games": games,
        "seed": seed,
        "shard": shard,
        "shards": shards,
        "k0": k0,
        "k1": k1,
        "width": width,
        "inputs_offense": lay.off,
        "inputs_defense": lay.width - lay.off,
        "teams": groups,
        "commit": commit,
        "engine_commit": engine,
        "threads": rayon::current_num_threads(),
        "play_seconds": play_secs,
        "sum_seconds": t1.elapsed().as_secs_f64(),
    });
    write(&out.join("meta.json"), &serde_json::to_string_pretty(&meta).unwrap())?;
    eprintln!("played [{play_secs:.0} s], summed [{:.0} s]", t1.elapsed().as_secs_f64());
    Ok(())
}

// ------------------------------------------------------------------ the read

/// A column on its side: the man and his input.
fn local(lay: &Layout, m: &Man, j: usize) -> usize {
    if m.offense { m.at + j } else { m.at - lay.off + j }
}

fn man_of<'a>(lay: &'a Layout, role: &str) -> Option<(usize, &'a Man)> {
    lay.men.iter().enumerate().find(|(_, m)| m.role == role)
}

/// The column of a side's column number: its man and input.
fn at_col(lay: &Layout, offense: bool, c: usize) -> (&Man, usize) {
    let base = if offense { 0 } else { lay.off };
    let m = lay
        .men
        .iter()
        .find(|m| m.offense == offense && c + base >= m.at && c + base < m.at + m.inputs.len())
        .expect("a column inside a man");
    (m, c + base - m.at)
}

fn col_name(lay: &Layout, offense: bool, c: usize) -> String {
    let (m, j) = at_col(lay, offense, c);
    format!("{} {}", m.role, m.inputs[j].name())
}

/// The typical man just past a 53 at each watched job's position: the
/// level's depth ladder carried one rung past the last man its rosters
/// carry there. Each rating is the last man's on 256 synthetic teams plus
/// his step from the man above him; his body is the last man's.
pub fn past_roster(level: Level, lay: &Layout) -> Vec<Repl> {
    let league = afm_engine::game::synthetic::synthetic_league(level, 256, 0x53_0053);
    let charts: Vec<_> = league.iter().map(|t| depth_chart(t, 99.0)).collect();
    lay.men
        .iter()
        .map(|m| {
            let mut last = [0.0; afm_engine::attributes::ATTRIBUTE_COUNT];
            let mut above = [0.0; afm_engine::attributes::ATTRIBUTE_COUNT];
            let (mut h, mut w, mut arm, mut n, mut depth) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0usize);
            for (t, d) in league.iter().zip(&charts) {
                let l = d.list(m.pos);
                if l.len() < 2 {
                    continue;
                }
                let (pl, pa) = (&t.players[l[l.len() - 1]], &t.players[l[l.len() - 2]]);
                for a in afm_engine::attributes::Attr::ALL {
                    last[a.index()] += pl.attrs.get(a);
                    above[a.index()] += pa.attrs.get(a);
                }
                h += pl.height;
                w += pl.weight;
                arm += pl.arm;
                n += 1.0;
                depth = depth.max(l.len());
            }
            let n = n.max(1.0);
            let mut attrs = [0.0; afm_engine::attributes::ATTRIBUTE_COUNT];
            for (k, v) in attrs.iter_mut().enumerate() {
                let (l, a) = (last[k] / n, above[k] / n);
                *v = l + (l - a);
            }
            Repl { attrs, height: h / n, weight: w / n, arm: arm / n, depth }
        })
        .collect()
}

/// A column's systems of one kind pooled as lane SF11 pools them
/// (`values::pool`): None when they don't differ past their noise (a
/// chi-square test at 5%); otherwise each system's own number pulled
/// toward the kind's by its noise (DerSimonian-Laird), with its noise.
pub fn pool_column(b: &[f64], se: &[f64]) -> Option<Vec<(f64, f64)>> {
    let k = b.len();
    if k < 2 {
        return None;
    }
    let v: Vec<f64> = se.iter().map(|s| s.same_powi(2).max(1e-12)).collect();
    let w: Vec<f64> = v.iter().map(|x| 1.0 / x).collect();
    let sw: f64 = w.iter().sum();
    let m = b.iter().zip(&w).map(|(b, w)| b * w).sum::<f64>() / sw;
    let q: f64 = b.iter().zip(&w).map(|(b, w)| w * (b - m).same_powi(2)).sum();
    let df = (k - 1) as f64;
    if q <= chi2_95(df) {
        return None;
    }
    let sw2: f64 = w.iter().map(|w| w * w).sum();
    let tau2 = ((q - df) / (sw - sw2 / sw)).max(0.0);
    if tau2 <= 0.0 {
        return None;
    }
    let ws: Vec<f64> = v.iter().map(|v| 1.0 / (v + tau2)).collect();
    let sws: f64 = ws.iter().sum();
    let ms = b.iter().zip(&ws).map(|(b, w)| b * w).sum::<f64>() / sws;
    Some(
        (0..k)
            .map(|s| {
                let pull = tau2 / (tau2 + v[s]);
                (ms + pull * (b[s] - ms), (pull * v[s]).sqrt())
            })
            .collect(),
    )
}

/// A room reading: a room's input for another man's (`man` set) or the
/// room's own spread on its input.
struct RoomRead {
    offense: bool,
    room: &'static str,
    input: Input,
    man: Option<(&'static str, Input)>,
    lean: f64,
    noise: f64,
}

/// One side's rooms: each room's same input summed over its men against
/// every input of every other man on the side, and each room's spread on
/// each input it shares. Returns every spread and every other reading past
/// `PAIR_LIST`, and how many of each kind were tested.
fn rooms(lay: &Layout, s: &SideSums, sr: &SideRead) -> (Vec<RoomRead>, usize, usize) {
    let p = s.p();
    let r = s.pooled_xx();
    let even = &s.even;
    let sig = sr.sigma_s;
    let idx = |a: usize, b: usize| if a < b { a * p + b } else { b * p + a };
    let term = |a: usize, b: usize| {
        let i = idx(a, b);
        (even.p[i], even.q[i] - r[i] * r[i] / even.n)
    };
    let mut out = Vec::new();
    let (mut n_for, mut n_spread) = (0, 0);
    for &(room, roles) in ROOMS {
        let members: Vec<&Man> = roles.iter().filter_map(|r| man_of(lay, r).map(|x| x.1)).collect();
        if members.len() != roles.len() || members[0].offense != s.offense {
            continue;
        }
        // The inputs every man in the room has (not flaws and tools, which
        // differ by position).
        let shared: Vec<Input> = members[0]
            .inputs
            .iter()
            .copied()
            .filter(|i| !matches!(i, Input::Craft(_)))
            .filter(|i| members.iter().all(|m| m.inputs.contains(i)))
            .collect();
        for inp in shared {
            let cols: Vec<usize> =
                members.iter().map(|m| local(lay, m, m.inputs.iter().position(|x| *x == inp).unwrap())).collect();
            // The room's spread: every two of its men on this input.
            let (mut num, mut den) = (0.0, 0.0);
            for (i, &a) in cols.iter().enumerate() {
                for &b in &cols[i + 1..] {
                    let (pp, qq) = term(a, b);
                    num += pp;
                    den += qq;
                }
            }
            if den > 1e-9 {
                n_spread += 1;
                // Every spread is kept: there are few, and their bar sits
                // below the pairs' list.
                let (lean, noise) = (sr.center * num / den, sr.center * sig / den.sqrt());
                out.push(RoomRead { offense: s.offense, room, input: inp, man: None, lean, noise });
            }
            // The room for each other man's every input.
            for m in lay.men.iter().filter(|m| m.offense == s.offense && !roles.contains(&m.role)) {
                for (j, &mi) in m.inputs.iter().enumerate() {
                    let c = local(lay, m, j);
                    let (mut num, mut den) = (0.0, 0.0);
                    for &a in &cols {
                        let (pp, qq) = term(a, c);
                        num += pp;
                        den += qq;
                    }
                    if den <= 1e-9 {
                        continue;
                    }
                    n_for += 1;
                    let (lean, noise) = (sr.center * num / den, sr.center * sig / den.sqrt());
                    if (lean / noise).abs() >= PAIR_LIST {
                        out.push(RoomRead {
                            offense: s.offense,
                            room,
                            input: inp,
                            man: Some((m.role, mi)),
                            lean,
                            noise,
                        });
                    }
                }
            }
        }
    }
    (out, n_for, n_spread)
}

/// Each flaw's or tool's situation by (role, name): its share of the owner
/// rating's snaps, the snaps it was tagged and the owner rating's snaps.
type Situations = std::collections::HashMap<(String, String), (f64, f64, f64)>;

/// How often each flaw's or tool's situation comes up (`situations.csv`).
fn load_situations(p: &Path) -> Result<Situations, String> {
    let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let mut m = std::collections::HashMap::new();
    for line in t.lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        if f.len() < 7 {
            continue;
        }
        let num = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        m.insert((f[0].to_string(), f[1].to_string()), (num(f[6]), num(f[4]), num(f[5])));
    }
    Ok(m)
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.same_cmp(b));
    if v.is_empty() { 0.0 } else { v[v.len() / 2] }
}

/// Adds the machines' sums in `dirs` and writes the level's tables to
/// `out`: `inputs.csv`, `systems.csv`, `men.csv`, `men_systems.csv`,
/// `crafts.csv`, `pairs.csv`, `rooms.csv`, `passed.json` (the second
/// tests to play), `summary.json` and `report.md`. `situations` is the
/// level's `situations.csv`, for the flaws' and tools' prices.
pub fn read(level: Level, dirs: &[PathBuf], situations: Option<&Path>, out: &Path) -> Result<(), String> {
    if dirs.is_empty() {
        return Err("no machine's sums to read".into());
    }
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let metas: Vec<Value> = dirs.iter().map(|d| load_json(&d.join("meta.json"))).collect::<Result<_, _>>()?;
    let m0 = metas[0].clone();
    for k in ["level", "games", "seed", "width", "inputs_offense", "engine_commit"] {
        if metas.iter().any(|m| m[k] != m0[k]) {
            return Err(format!("the machines' runs differ in {k}"));
        }
    }
    if m0["level"].as_str() != Some(level_name(level)) {
        return Err(format!("these sums are {}, not {}", m0["level"], level_name(level)));
    }
    let games = m0["games"].as_u64().unwrap_or(0) as usize;
    let seed = m0["seed"].as_u64().unwrap_or(0) as u32;
    let width = m0["width"].as_u64().unwrap_or(0) as usize;
    let mut ranges: Vec<(usize, usize)> = metas
        .iter()
        .map(|m| (m["k0"].as_u64().unwrap_or(0) as usize, m["k1"].as_u64().unwrap_or(0) as usize))
        .collect();
    ranges.sort();
    if ranges.windows(2).any(|w| w[1].0 < w[0].1) {
        return Err("two machines played the same games".into());
    }
    let pairs_read: usize = ranges.iter().map(|r| r.1 - r.0).sum();
    if pairs_read < games / 2 {
        // A machine that never finished leaves its games out: read them only
        // when asked to (AFM_PARTIAL=1), never by accident.
        if std::env::var("AFM_PARTIAL").is_err() {
            return Err(format!(
                "only {} of the {games} games are here (a machine's sums are missing); AFM_PARTIAL=1 reads them anyway",
                2 * pairs_read
            ));
        }
        eprintln!("only {} of the {games} games were played: reading those", 2 * pairs_read);
    }
    let t0 = Instant::now();
    let mut sums: Option<(SideSums, SideSums)> = None;
    for d in dirs {
        let bytes = std::fs::read(d.join("sums.bin")).map_err(|e| format!("{}: {e}", d.display()))?;
        let mut at = 0;
        let o = SideSums::read(&bytes, &mut at)?;
        let df = SideSums::read(&bytes, &mut at)?;
        match sums.as_mut() {
            None => sums = Some((o, df)),
            Some((so, sd)) => {
                so.merge(&o);
                sd.merge(&df);
            }
        }
    }
    let (off_s, def_s) = sums.unwrap();
    let (base, b, lay) = setup(level, seed)?;
    if HEAD + lay.width != width {
        return Err("the watched men's inputs changed since these games were played".into());
    }
    let (or, dr) = rayon::join(|| solve_side(&off_s), || solve_side(&def_s));
    eprintln!("added {} machines' sums and solved [{:.0} s]", dirs.len(), t0.elapsed().as_secs_f64());
    drop(base);
    let next = replacement(level, &lay);
    let past = if level == Level::NFL { Some(past_roster(level, &lay)) } else { None };
    let repl: &[Repl] = past.as_deref().unwrap_or(&next);
    let sit = match situations {
        Some(p) => Some(load_situations(p)?),
        None => None,
    };
    let (room_list_o, rfo, rso) = rooms(&lay, &off_s, &or);
    let (room_list_d, rfd, rsd) = rooms(&lay, &def_s, &dr);
    let play_secs: f64 = metas.iter().map(|m| m["play_seconds"].as_f64().unwrap_or(0.0)).sum();
    let threads = m0["threads"].as_u64().unwrap_or(4);
    let cx = Read {
        level,
        games: 2 * pairs_read,
        seed,
        lay: &lay,
        b: &b,
        next: &next,
        repl,
        or: &or,
        dr: &dr,
        sit: sit.as_ref(),
        rooms: room_list_o.into_iter().chain(room_list_d).collect(),
        room_tests: (rfo + rfd, rso + rsd),
        commit: m0["commit"].as_str().unwrap_or("").to_string(),
        engine: m0["engine_commit"].as_str().unwrap_or("").to_string(),
        machines: dirs.len(),
        threads,
        play_secs,
    };
    write_level(&cx, out)
}

/// Everything a level's tables are written from.
struct Read<'a> {
    level: Level,
    games: usize,
    seed: u32,
    lay: &'a Layout,
    b: &'a Base,
    next: &'a [Repl],
    repl: &'a [Repl],
    or: &'a SideRead,
    dr: &'a SideRead,
    sit: Option<&'a Situations>,
    rooms: Vec<RoomRead>,
    room_tests: (usize, usize),
    commit: String,
    engine: String,
    machines: usize,
    threads: u64,
    play_secs: f64,
}

/// An input's number on the typical starter and on a man who would play
/// instead (his tendencies, habits, chemistry and links are the starter's).
fn numbers(gp: &afm_engine::game::roster::GamePlayer, rp: &Repl, inp: Input) -> (f64, f64) {
    match inp {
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
    }
}

/// A job's worth above a man who would play instead, and its noise: the
/// straight part's noise from the fit's own covariance (the inputs read
/// together), plus the bends'.
fn man_worth(cx: &Read, mi: usize, rp: &Repl) -> (f64, f64, Vec<(f64, f64, f64)>) {
    let m = &cx.lay.men[mi];
    let sr = if m.offense { cx.or } else { cx.dr };
    let gp = &cx.b.team.players[m.idx];
    let p = sr.pooled.beta.len();
    let mut g = vec![0.0; p];
    let (mut total, mut curve_var) = (0.0, 0.0);
    let mut each = Vec::with_capacity(m.inputs.len());
    for (j, &inp) in m.inputs.iter().enumerate() {
        let c = local(cx.lay, m, j);
        let (start, other) = numbers(gp, rp, inp);
        let (beta, se) = (sr.pooled.beta[c], sr.pooled.se[c]);
        let (bend, bse) = if inp.switch() { (0.0, 0.0) } else { sr.curve[c] };
        let gap = other - start;
        // How far the moves reached for this input (a weight move is a
        // share of his weight).
        let reach = if inp == Input::Weight { WEIGHT * gp.weight } else { move_size(inp) };
        let k = bend_over(gap, reach);
        let w = worth_over(beta, bend, gap, reach);
        let wse = (gap * gap * se * se + k * k * bse * bse).sqrt();
        g[c] = -gap;
        total += w;
        curve_var += k * k * bse * bse;
        each.push((other, w, wse));
    }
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
    (total, (sr.pooled.s2 * var + curve_var).sqrt(), each)
}

fn write_level(cx: &Read, out: &Path) -> Result<(), String> {
    let lay = cx.lay;
    let side = |m: &Man| if m.offense { cx.or } else { cx.dr };
    // Each job's worth, above the level's replacement and above his
    // backup (the same man below the NFL).
    let mut men =
        vec!["role,position,replacement_depth,worth,noise,backup_depth,worth_above_backup,backup_noise".to_string()];
    let mut men_json = Vec::new();
    let mut per_input: Vec<Vec<(f64, f64, f64)>> = Vec::new();
    let mut backup_num: Vec<Vec<f64>> = Vec::new();
    for (mi, m) in lay.men.iter().enumerate() {
        let (w, n, each) = man_worth(cx, mi, &cx.repl[mi]);
        let (wb, nb, eb) = man_worth(cx, mi, &cx.next[mi]);
        men.push(format!(
            "{},{:?},{},{:.3},{:.3},{},{:.3},{:.3}",
            m.role, m.pos, cx.repl[mi].depth, w, n, cx.next[mi].depth, wb, nb
        ));
        men_json.push(json!({"role": m.role, "worth": w, "noise": n, "worth_above_backup": wb, "backup_noise": nb}));
        per_input.push(each);
        backup_num.push(eb.iter().map(|e| e.0).collect());
    }
    // Each input: the starter's number, the backup's and the replacement's,
    // the straight worth, the bend, and the starter's worth above the
    // replacement there.
    let mut inputs = vec![
        "side,role,position,input,kind,unit,starter,backup,replacement,slope,noise,bend,bend_noise,worth,worth_noise"
            .to_string(),
    ];
    let mut by_kind: std::collections::BTreeMap<&str, Vec<f64>> = Default::default();
    let (mut curves_n, mut curve_list) = (0usize, Vec::new());
    for (mi, m) in lay.men.iter().enumerate() {
        let sr = side(m);
        let gp = &cx.b.team.players[m.idx];
        for (j, &inp) in m.inputs.iter().enumerate() {
            let c = local(lay, m, j);
            let (start, _) = numbers(gp, &cx.repl[mi], inp);
            let (other, w, wse) = per_input[mi][j];
            let (beta, se) = (sr.pooled.beta[c], sr.pooled.se[c]);
            let (bend, bse) = if inp.switch() { (0.0, 0.0) } else { sr.curve[c] };
            if !inp.switch() && bse > 0.0 {
                curves_n += 1;
                curve_list.push((m.role, inp, bend, bse));
            }
            // A typical move of each kind: a 10-point rating move, an inch,
            // 10 pounds, 4 steps of a habit, a fifth of chemistry's range,
            // a switch on against off.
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
                "{},{},{:?},{},{},{},{:.3},{:.3},{:.3},{:.7},{:.7},{:.8},{:.8},{:.4},{:.4}",
                if m.offense { "offense" } else { "defense" },
                m.role,
                m.pos,
                inp.name(),
                inp.kind(),
                inp.unit(),
                start,
                backup_num[mi][j],
                other,
                beta,
                se,
                bend,
                bse,
                w,
                wse
            ));
        }
    }
    write(&out.join("inputs.csv"), &(inputs.join("\n") + "\n"))?;
    write(&out.join("men.csv"), &(men.join("\n") + "\n"))?;
    // The systems: a kind's systems share the pooled number unless they
    // differ past their noise; then each system has its own.
    let mut sys = vec!["kind,system,role,input,slope,noise".to_string()];
    let mut sys_count: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
    let mut shift = vec!["role,kind,system,shift".to_string()];
    for (mi, m) in lay.men.iter().enumerate() {
        let sr = side(m);
        let kinds: &[&str] = if m.offense { &["offense"] } else { &["front", "shell"] };
        for &kind in kinds {
            let mut fits: Vec<(usize, &super::worth::Fit)> =
                sr.systems.iter().filter(|x| x.0 == kind).map(|x| (x.1, &x.2)).collect();
            fits.sort_by_key(|x| x.0);
            let want = match kind {
                "offense" => Kind::Offense.common().len(),
                "front" => FRONTS.len(),
                _ => SHELLS.len(),
            };
            let mut moved = vec![0.0; want];
            let e = sys_count.entry(kind).or_default();
            if fits.len() != want {
                continue;
            }
            for (j, &inp) in m.inputs.iter().enumerate() {
                let c = local(lay, m, j);
                let bs: Vec<f64> = fits.iter().map(|f| f.1.beta[c]).collect();
                let ses: Vec<f64> = fits.iter().map(|f| f.1.se[c]).collect();
                e.0 += 1;
                let Some(own) = pool_column(&bs, &ses) else { continue };
                e.1 += 1;
                let gp = &cx.b.team.players[m.idx];
                let (start, other) = numbers(gp, &cx.repl[mi], inp);
                for (s, &(v, n)) in own.iter().enumerate() {
                    sys.push(format!(
                        "{kind},{},{},{},{:.7},{:.7}",
                        sys_name(kind, fits[s].0),
                        m.role,
                        inp.name(),
                        v,
                        n
                    ));
                    moved[s] += (v - sr.pooled.beta[c]) * (start - other);
                }
            }
            for (s, v) in moved.iter().enumerate() {
                shift.push(format!("{},{kind},{},{:.4}", m.role, sys_name(kind, fits[s].0), v));
            }
        }
    }
    write(&out.join("systems.csv"), &(sys.join("\n") + "\n"))?;
    write(&out.join("men_systems.csv"), &(shift.join("\n") + "\n"))?;
    // Flaws and tools: priced through the owner rating's worth at the job
    // and how often the situation comes up, beside the direct reading.
    let mut crafts = vec![
        "role,position,craft,kind,owner,typical_points,owner_slope,owner_noise,situation_share,situation_note,price,price_noise,direct,direct_noise"
            .to_string(),
    ];
    let (mut sdp, mut spp, mut off3, mut chi, mut priced, mut count) = (0.0, 0.0, 0usize, 0.0, 0usize, 0usize);
    let (mut untagged, mut outside) = (Vec::new(), 0usize);
    for m in &lay.men {
        let sr = side(m);
        for (j, &inp) in m.inputs.iter().enumerate() {
            let Input::Craft(cr) = inp else { continue };
            count += 1;
            let c = local(lay, m, j);
            let owner = cr.owner();
            let jr = m.inputs.iter().position(|x| *x == Input::Rating(owner)).unwrap();
            let cr_col = local(lay, m, jr);
            let (bo, so) = (sr.pooled.beta[cr_col], sr.pooled.se[cr_col]);
            let (d, sd) = (sr.pooled.beta[c], sr.pooled.se[c]);
            // A flaw or tool the tape never tagged has no situation to
            // price it by (the engine can still use it: the direct reading
            // stands alone); one tagged more often than its owner rating is
            // read works outside that rating, and counts at most every snap.
            let seen = cx.sit.and_then(|s| s.get(&(m.role.to_string(), inp.name()))).copied();
            let note = match seen {
                None => "not measured",
                Some((_, tags, _)) if tags <= 0.0 => "never tagged",
                Some((sh, _, _)) if sh > 1.0 => "outside its rating",
                _ => "",
            };
            let share = seen.filter(|x| x.1 > 0.0 && x.0.is_finite()).map(|x| x.0.min(1.0));
            match note {
                "never tagged" => untagged.push(format!("{} {}", m.role, inp.name())),
                "outside its rating" => outside += 1,
                _ => {}
            }
            let sign = if cr.is_flaw() { -1.0 } else { 1.0 };
            let (price, pn) = match share {
                Some(sh) => (sign * bo * craft::FULL * sh, craft::FULL * sh * so),
                None => (f64::NAN, f64::NAN),
            };
            if price.is_finite() && sd > 0.0 {
                priced += 1;
                let w = 1.0 / (sd * sd);
                sdp += d * price * w;
                spp += price * price * w;
                let tot = sd * sd + pn * pn;
                chi += (d - price).same_powi(2) / tot;
                if (d - price).abs() > 3.0 * tot.sqrt() {
                    off3 += 1;
                }
            }
            let fmt = |v: f64, p: usize| if v.is_finite() { format!("{v:.p$}") } else { String::new() };
            crafts.push(format!(
                "{},{:?},{:?},{},{:?},{:.3},{:.6},{:.6},{},{},{},{},{:.5},{:.5}",
                m.role,
                m.pos,
                cr,
                if cr.is_flaw() { "flaw" } else { "tool" },
                owner,
                typical_craft(cx.level, m.pos, cr),
                bo,
                so,
                share.map_or(String::new(), |s| format!("{s:.4}")),
                note,
                fmt(price, 5),
                fmt(pn, 5),
                d,
                sd
            ));
        }
    }
    write(&out.join("crafts.csv"), &(crafts.join("\n") + "\n"))?;
    // Pairs past `PAIR_LIST`, both sides, most past their noise first.
    let mut both: Vec<(bool, &super::worth::Pair)> =
        cx.or.pairs.iter().map(|x| (true, x)).chain(cx.dr.pairs.iter().map(|x| (false, x))).collect();
    both.sort_by(|a, b| (b.1.2 / b.1.3).abs().same_cmp(&(a.1.2 / a.1.3).abs()));
    let mut pairs = vec!["side,first,second,lean,noise,times_noise".to_string()];
    for (o, (a, c, lean, se)) in &both {
        pairs.push(format!(
            "{},{},{},{:.8},{:.8},{:.2}",
            if *o { "offense" } else { "defense" },
            col_name(lay, *o, *a),
            col_name(lay, *o, *c),
            lean,
            se,
            lean / se
        ));
    }
    write(&out.join("pairs.csv"), &(pairs.join("\n") + "\n"))?;
    let tested = cx.or.tested + cx.dr.tested;
    let bar = bar_for(tested);
    // Rooms past `PAIR_LIST`.
    let (bar_for_room, bar_spread) = (bar_for(cx.room_tests.0), bar_for(cx.room_tests.1));
    let mut rl: Vec<&RoomRead> = cx.rooms.iter().collect();
    rl.sort_by(|a, b| (b.lean / b.noise).abs().same_cmp(&(a.lean / a.noise).abs()));
    let mut rooms = vec!["kind,side,room,input,man,man_input,lean,noise,times_noise".to_string()];
    for r in &rl {
        rooms.push(format!(
            "{},{},{},{},{},{},{:.8},{:.8},{:.2}",
            if r.man.is_some() { "for" } else { "spread" },
            if r.offense { "offense" } else { "defense" },
            r.room,
            r.input.name(),
            r.man.map_or("", |x| x.0),
            r.man.map_or(String::new(), |x| x.1.name()),
            r.lean,
            r.noise,
            r.lean / r.noise
        ));
    }
    write(&out.join("rooms.csv"), &(rooms.join("\n") + "\n"))?;
    // The second tests to play: every pair and room past its bar.
    let mut passed = Vec::new();
    for (o, (a, c, lean, se)) in both.iter().filter(|x| (x.1.2 / x.1.3).abs() >= bar) {
        let (ma, ja) = at_col(lay, *o, *a);
        let (mb, jb) = at_col(lay, *o, *c);
        passed.push(json!({
            "kind": "pair", "side": if *o { "offense" } else { "defense" },
            "a": [[ma.role, ma.inputs[ja].name()]], "b": [[mb.role, mb.inputs[jb].name()]],
            "lean": lean, "noise": se, "z": lean / se,
        }));
    }
    for r in rl.iter().filter(|r| (r.lean / r.noise).abs() >= if r.man.is_some() { bar_for_room } else { bar_spread }) {
        let roles = ROOMS.iter().find(|x| x.0 == r.room).unwrap().1;
        let a: Vec<Value> = roles.iter().map(|x| json!([x, r.input.name()])).collect();
        let bpart: Vec<Value> = r.man.iter().map(|x| json!([x.0, x.1.name()])).collect();
        passed.push(json!({
            "kind": if r.man.is_some() { "room" } else { "spread" },
            "side": if r.offense { "offense" } else { "defense" },
            "room": r.room, "a": a, "b": bpart,
            "lean": r.lean, "noise": r.noise, "z": r.lean / r.noise,
        }));
    }
    write(&out.join("passed.json"), &serde_json::to_string_pretty(&passed).unwrap())?;
    // Bends past the bar for their count.
    let bend_bar = bar_for(curves_n);
    let bends_past: Vec<Value> = curve_list
        .iter()
        .filter(|x| (x.2 / x.3).abs() >= bend_bar)
        .map(|x| json!({"role": x.0, "input": x.1.name(), "bend": x.2, "noise": x.3, "z": x.2 / x.3}))
        .collect();
    let past3 = curve_list.iter().filter(|x| (x.2 / x.3).abs() >= 3.0).count();
    let past4 = curve_list.iter().filter(|x| (x.2 / x.3).abs() >= 4.0).count();
    // The summary.
    let kinds: Value = by_kind
        .iter()
        .map(|(k, v)| {
            let mut v = v.clone();
            (k.to_string(), json!({"median_noise": median(&mut v), "count": v.len()}))
        })
        .collect::<serde_json::Map<_, _>>()
        .into();
    let mut backup_noise: Vec<f64> = men_json.iter().map(|m| m["backup_noise"].as_f64().unwrap()).collect();
    let worst_backup = backup_noise.iter().copied().fold(0.0, f64::max);
    let worst_repl = men_json.iter().map(|m| m["noise"].as_f64().unwrap()).fold(0.0, f64::max);
    let room_past = |spread: bool, z: f64| {
        cx.rooms.iter().filter(|r| r.man.is_none() == spread && (r.lean / r.noise).abs() >= z).count()
    };
    let summary = json!({
        "level": level_name(cx.level),
        "games": cx.games,
        "seed": cx.seed,
        "commit": cx.commit,
        "engine_commit": cx.engine,
        "machines": cx.machines,
        "threads": cx.threads,
        "play_seconds": cx.play_secs,
        "inputs_offense": lay.off,
        "inputs_defense": lay.width - lay.off,
        "kinds": kinds,
        "men": men_json,
        "man_noise_median": median(&mut backup_noise),
        "man_noise_worst": worst_backup,
        "man_noise_worst_replacement": worst_repl,
        "replacement": if cx.level == Level::NFL { "the typical man just past the 53" } else { "the typical next man up" },
        "sd_diff": [cx.or.sd_diff, cx.dr.sd_diff],
        "sd_sum": [cx.or.sd_sum, cx.dr.sd_sum],
        "sigma_s": [cx.or.sigma_s, cx.dr.sigma_s],
        "center": [cx.or.center, cx.dr.center],
        "rho": [cx.or.rho, cx.dr.rho],
        "curves": {"tested": curves_n, "past3": past3, "past4": past4, "bar": bend_bar, "passed": bends_past},
        "pairs": {
            "tested": tested,
            "bars": BARS,
            "past": BARS.iter().enumerate().map(|(k, _)| cx.or.past[k] + cx.dr.past[k]).collect::<Vec<_>>(),
            "bar": bar,
            "passed": passed.iter().filter(|p| p["kind"] == "pair").count(),
            "passed_list": passed.iter().filter(|p| p["kind"] == "pair").take(200).map(|p| {
                let (ra, ia) = (p["a"][0][0].as_str().unwrap(), p["a"][0][1].as_str().unwrap());
                let (rb, ib) = (p["b"][0][0].as_str().unwrap(), p["b"][0][1].as_str().unwrap());
                json!({"side": p["side"], "first": format!("{ra} {ia}"), "second": format!("{rb} {ib}"),
                       "lean": p["lean"], "noise": p["noise"],
                       "moves": [move_of(lay, ra, ia), move_of(lay, rb, ib)]})
            }).collect::<Vec<_>>(),
        },
        "rooms": {
            "tested_for": cx.room_tests.0, "tested_spread": cx.room_tests.1,
            "bar_for": bar_for_room, "bar_spread": bar_spread,
            "for_past": BARS.iter().map(|&z| room_past(false, z)).collect::<Vec<_>>(),
            "spread_past": BARS.iter().map(|&z| room_past(true, z)).collect::<Vec<_>>(),
            "passed": passed.iter().filter(|p| p["kind"] != "pair").count(),
        },
        "systems": sys_count.iter().map(|(k, v)| (k.to_string(), json!({"inputs": v.0, "differ": v.1, "luck": v.0 as f64 * 0.05}))).collect::<serde_json::Map<_, _>>(),
        "crafts": {
            "count": count, "priced": priced, "never_tagged": untagged, "outside_rating": outside,
            "slope": if spp > 0.0 { sdp / spp } else { f64::NAN },
            "slope_noise": if spp > 0.0 { 1.0 / spp.sqrt() } else { f64::NAN },
            "off3": off3, "chi2": chi,
        },
    });
    write(&out.join("summary.json"), &serde_json::to_string_pretty(&summary).unwrap())?;
    write(&out.join("report.md"), &report(&summary))?;
    eprintln!("wrote {}", out.display());
    Ok(())
}

fn move_of(lay: &Layout, role: &str, input: &str) -> f64 {
    man_of(lay, role)
        .and_then(|(_, m)| m.inputs.iter().find(|i| i.name() == input))
        .map(|&i| move_size(i))
        .unwrap_or(0.0)
}

/// The level's numbers as a page (for the run's summary; the plain report
/// is written from these).
pub fn report(s: &Value) -> String {
    let mut o = String::new();
    let games = s["games"].as_f64().unwrap_or(0.0);
    o += &format!(
        "# Value tables: {} ({} games, seed {}, engine {})\n\n",
        s["level"].as_str().unwrap_or(""),
        games,
        s["seed"],
        s["engine_commit"].as_str().unwrap_or("")
    );
    o += "## Each input's noise\n\nOne noise, in points a game, for a typical move of each kind: a 10-point rating move, an inch, 10 pounds, 4 steps of a habit or hidden trait, a fifth of chemistry's range, a switch on against off.\n\n";
    if let Some(k) = s["kinds"].as_object() {
        for (k, v) in k {
            o += &format!("- {k}: {:.4} ({} inputs)\n", v["median_noise"].as_f64().unwrap_or(0.0), v["count"]);
        }
    }
    o += &format!(
        "\n## Each job's worth ({} as replacement)\n\n| Job | Above replacement | Noise | Above his backup | Noise |\n| --- | --- | --- | --- | --- |\n",
        s["replacement"].as_str().unwrap_or("")
    );
    for m in s["men"].as_array().into_iter().flatten() {
        o += &format!(
            "| {} | {:+.2} | {:.3} | {:+.2} | {:.3} |\n",
            m["role"].as_str().unwrap_or(""),
            m["worth"].as_f64().unwrap_or(0.0),
            m["noise"].as_f64().unwrap_or(0.0),
            m["worth_above_backup"].as_f64().unwrap_or(0.0),
            m["backup_noise"].as_f64().unwrap_or(0.0)
        );
    }
    o += &format!(
        "\nWorst job's noise above his backup: {:.3} (target {}).\n\n",
        s["man_noise_worst"].as_f64().unwrap_or(0.0),
        super::worth::MAN_TARGET
    );
    o += "## Systems\n\nInputs whose systems differ past their noise (a chi-square test at 5%, so about 1 in 20 by luck):\n\n";
    if let Some(k) = s["systems"].as_object() {
        for (k, v) in k {
            o += &format!(
                "- {k}: {} of {} (luck about {:.0})\n",
                v["differ"],
                v["inputs"],
                v["luck"].as_f64().unwrap_or(0.0)
            );
        }
    }
    let c = &s["curves"];
    let ct = c["tested"].as_f64().unwrap_or(0.0);
    o += &format!(
        "\n## Bends\n\n{ct} inputs read along a range; {} past 3 of their noise (luck about {:.0}), {} past 4 (luck about {:.1}); past the bar ({:.2}): {}.\n",
        c["past3"],
        ct * luck(3.0),
        c["past4"],
        ct * luck(4.0),
        c["bar"].as_f64().unwrap_or(0.0),
        c["passed"].as_array().map_or(0, |v| v.len())
    );
    let p = &s["pairs"];
    let tested = p["tested"].as_f64().unwrap_or(0.0);
    o += &format!(
        "\n## Pairs\n\n{tested} pairs tested.\n\n| Past this many noises | Pairs | Luck alone |\n| --- | --- | --- |\n"
    );
    for (k, bar) in BARS.iter().enumerate() {
        o += &format!("| {bar} | {} | {:.1} |\n", p["past"][k], tested * luck(*bar));
    }
    o += &format!("\nBar {:.2}: {} passed.\n", p["bar"].as_f64().unwrap_or(0.0), p["passed"]);
    let r = &s["rooms"];
    let (tf, ts) = (r["tested_for"].as_f64().unwrap_or(0.0), r["tested_spread"].as_f64().unwrap_or(0.0));
    o += &format!(
        "\n## Rooms\n\nA room's input for another man: {tf} tested; past 4 noises {} (luck {:.1}), past 5 {} (luck {:.1}). A room's spread: {ts} tested; past 3 {} (luck {:.1}), past 4 {} (luck {:.1}). Passed their bars: {}.\n",
        r["for_past"][1],
        tf * luck(4.0),
        r["for_past"][3],
        tf * luck(5.0),
        r["spread_past"][0],
        ts * luck(3.0),
        r["spread_past"][1],
        ts * luck(4.0),
        r["passed"]
    );
    let k = &s["crafts"];
    o += &format!(
        "\n## Flaws and tools\n\n{} priced of {}. The direct readings against the prices: slope {:.2} (noise {:.2}); {} off past 3 noises; chi-square {:.0} on {}. Tagged more often than their owner rating is read: {}. Never tagged on the tape: {}.\n",
        k["priced"],
        k["count"],
        k["slope"].as_f64().unwrap_or(f64::NAN),
        k["slope_noise"].as_f64().unwrap_or(f64::NAN),
        k["off3"],
        k["chi2"].as_f64().unwrap_or(f64::NAN),
        k["priced"],
        k["outside_rating"],
        k["never_tagged"]
            .as_array()
            .map_or(String::from("none"), |v| { v.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ") })
    );
    if let Some(sec) = s["second"].as_array() {
        o += &format!(
            "\n## Second tests\n\n{} games on seed {}.\n\n| What | First | Second | Games | Holds |\n| --- | --- | --- | --- | --- |\n",
            s["second_games"], s["second_seed"]
        );
        for t in sec {
            let played = t["played"].as_bool().unwrap_or(false);
            o += &format!(
                "| {} | {:.6} ± {:.6} | {} | {} | {} |\n",
                t["what"].as_str().unwrap_or(""),
                t["first"].as_f64().unwrap_or(0.0),
                t["first_noise"].as_f64().unwrap_or(0.0),
                if played {
                    format!(
                        "{:.6} ± {:.6}",
                        t["second"].as_f64().unwrap_or(0.0),
                        t["second_noise"].as_f64().unwrap_or(0.0)
                    )
                } else {
                    String::new()
                },
                t["games"].as_u64().unwrap_or(0),
                if !played {
                    "not played"
                } else if t["holds"].as_bool().unwrap_or(false) {
                    "yes"
                } else {
                    "no"
                }
            );
        }
    }
    o
}

// ------------------------------------------------------------------ second tests

/// Sets inputs of one man on a team: each (input, move about him) with the
/// move as the main run makes it (a weight move a share of his weight, a
/// switch on when the move is above 0). Returns each move as it landed.
fn set_man(
    t: &mut GameTeam,
    person: &afm_engine::player::Player,
    m: &Man,
    sets: &[(usize, f64)],
    level: Level,
) -> Vec<f64> {
    let before = t.players[m.idx].clone();
    let mut knobs = Vec::new();
    let (mut chem, mut temper, mut recov) = (before.chem as f64, before.traits.temperament, before.traits.recovery);
    for &(j, d) in sets {
        match m.inputs[j] {
            Input::Rating(a) => knobs.push(Knob::Rating(a, d)),
            Input::Height => knobs.push(Knob::Set(Part::Height, before.height + d)),
            Input::Weight => knobs.push(Knob::Set(Part::Weight, before.weight * (1.0 + d))),
            Input::Arm => knobs.push(Knob::Set(Part::Arm, before.arm + d)),
            Input::Tend(x) => knobs.push(Knob::Tend(x, before.tend.get(x) + d)),
            Input::Chem => chem = (chem + d).clamp(0.0, 1.0),
            Input::Consistency => knobs.push(Knob::Consistency((before.traits.consistency + d).clamp(1.0, 20.0))),
            Input::Temperament => temper = (temper + d).clamp(1.0, 20.0),
            Input::Recovery => recov = (recov + d).clamp(1.0, 20.0),
            Input::Link(l) => knobs.push(Knob::Link(l, if d > 0.0 { 1.0 } else { 0.0 })),
            Input::Craft(c) => {
                if d > 0.0 {
                    knobs.push(Knob::Craft(c, 1.0));
                }
            }
        }
    }
    change_one(&mut t.players[m.idx], person, &knobs, level);
    let gp = &mut t.players[m.idx];
    gp.chem = chem as f32;
    gp.traits.temperament = temper;
    gp.traits.recovery = recov;
    let gp = &t.players[m.idx];
    sets.iter()
        .map(|&(j, d)| match m.inputs[j] {
            Input::Rating(a) => gp.attrs.get(a) - before.attrs.get(a),
            Input::Height => gp.height - before.height,
            Input::Weight => gp.weight - before.weight,
            Input::Arm => gp.arm - before.arm,
            Input::Tend(x) => gp.tend.get(x) - before.tend.get(x),
            Input::Chem => (gp.chem - before.chem) as f64,
            Input::Consistency => gp.traits.consistency - before.traits.consistency,
            Input::Temperament => gp.traits.temperament - before.traits.temperament,
            Input::Recovery => gp.traits.recovery - before.traits.recovery,
            Input::Link(_) | Input::Craft(_) => {
                if d > 0.0 {
                    0.5
                } else {
                    -0.5
                }
            }
        })
        .collect()
}

/// The main run's move for an input, as a second test plays it either way
/// (a weight move is a share of his weight).
fn test_move(inp: Input) -> f64 {
    match inp {
        Input::Weight => super::worth::WEIGHT,
        _ => move_size(inp),
    }
}

/// One second test: the inputs it moves (man, input), and its arms: each
/// arm's move direction for every input and its sign in the reading.
struct Test {
    what: String,
    offense: bool,
    cells: Vec<(usize, usize)>,
    arms: Vec<(Vec<f64>, f64)>,
    /// How the reading's product is made from one arm's moves.
    form: Form,
    first: f64,
    first_noise: f64,
}

#[derive(Clone, Copy)]
enum Form {
    /// The first `n` inputs' moves summed, times the last's (a pair: n = 1).
    For(usize),
    /// Every two of the inputs' moves, summed.
    Spread,
}

fn form_value(form: Form, h: &[f64]) -> f64 {
    match form {
        Form::For(n) => h[..n].iter().sum::<f64>() * h[n],
        Form::Spread => {
            let mut s = 0.0;
            for i in 0..h.len() {
                for j in i + 1..h.len() {
                    s += h[i] * h[j];
                }
            }
            s
        }
    }
}

/// "the line's", "the corners'".
fn whose(room: &str) -> String {
    if room.ends_with('s') { format!("the {room}'") } else { format!("the {room}'s") }
}

fn parse_tests(lay: &Layout, passed: &Value) -> Result<Vec<Test>, String> {
    let find = |x: &Value| -> Result<(usize, usize), String> {
        let (r, i) = (x[0].as_str().unwrap_or(""), x[1].as_str().unwrap_or(""));
        let (mi, m) = man_of(lay, r).ok_or(format!("no job {r}"))?;
        let j = m.inputs.iter().position(|inp| inp.name() == i).ok_or(format!("{r} has no {i}"))?;
        Ok((mi, j))
    };
    let mut tests = Vec::new();
    for p in passed.as_array().into_iter().flatten() {
        let a: Vec<(usize, usize)> = p["a"].as_array().into_iter().flatten().map(find).collect::<Result<_, _>>()?;
        let bb: Vec<(usize, usize)> = p["b"].as_array().into_iter().flatten().map(find).collect::<Result<_, _>>()?;
        let kind = p["kind"].as_str().unwrap_or("");
        let name = |x: &(usize, usize)| format!("{} {}", lay.men[x.0].role, lay.men[x.0].inputs[x.1].name());
        let (cells, arms, form, what) = match kind {
            "pair" | "room" => {
                let n = a.len();
                let mut cells = a.clone();
                cells.extend(&bb);
                let arm = |da: f64, db: f64| {
                    let mut v = vec![da; n];
                    v.push(db);
                    v
                };
                let arms =
                    vec![(arm(1.0, 1.0), 1.0), (arm(1.0, -1.0), -1.0), (arm(-1.0, 1.0), -1.0), (arm(-1.0, -1.0), 1.0)];
                let what = if kind == "pair" {
                    format!("{} with {}", name(&a[0]), name(&bb[0]))
                } else {
                    format!(
                        "{} {} for {}",
                        whose(p["room"].as_str().unwrap_or("")),
                        lay.men[a[0].0].inputs[a[0].1].name(),
                        name(&bb[0])
                    )
                };
                (cells, arms, Form::For(n), what)
            }
            "spread" => {
                let n = a.len();
                let alt = |first: f64| (0..n).map(|i| if i % 2 == 0 { first } else { -first }).collect::<Vec<_>>();
                let arms = vec![(vec![1.0; n], 1.0), (vec![-1.0; n], 1.0), (alt(1.0), -1.0), (alt(-1.0), -1.0)];
                let what = format!(
                    "{} spread in {}",
                    whose(p["room"].as_str().unwrap_or("")),
                    lay.men[a[0].0].inputs[a[0].1].name()
                );
                (a.clone(), arms, Form::Spread, what)
            }
            _ => continue,
        };
        tests.push(Test {
            what,
            offense: p["side"].as_str() == Some("offense"),
            cells,
            arms,
            form,
            first: p["lean"].as_f64().unwrap_or(0.0),
            first_noise: p["noise"].as_f64().unwrap_or(0.0),
        });
    }
    tests.sort_by(|x, y| (y.first / y.first_noise).abs().same_cmp(&(x.first / x.first_noise).abs()));
    Ok(tests)
}

/// Team 0 for one arm of a test: the typical team with the test's inputs
/// moved, and each move as it landed.
fn arm_team(base: &[Squad], b: &Base, lay: &Layout, level: Level, t: &Test, dir: &[f64]) -> (GameTeam, Vec<f64>) {
    let mut team = b.team.clone();
    let mut landed = vec![0.0; t.cells.len()];
    let mut men: Vec<usize> = t.cells.iter().map(|c| c.0).collect();
    men.sort_unstable();
    men.dedup();
    for mi in men {
        let m = &lay.men[mi];
        let which: Vec<usize> = (0..t.cells.len()).filter(|&k| t.cells[k].0 == mi).collect();
        let sets: Vec<(usize, f64)> =
            which.iter().map(|&k| (t.cells[k].1, dir[k] * test_move(m.inputs[t.cells[k].1]))).collect();
        let got = set_man(&mut team, &base[0].people[m.idx], m, &sets, level);
        for (q, &k) in which.iter().enumerate() {
            landed[k] = got[q];
        }
    }
    (team, landed)
}

/// Plays the pairs and rooms in `out/passed.json` again on new games (seed
/// `seed2`): this part's share of them (`part` of `parts`, taken in turn
/// from the most past its noise down), each until its noise is its first
/// reading over `SECOND_SHARPER` or it has played `cap_test` games, and
/// the part at most `cap_part`. Writes `out/second-<part>.json`;
/// `second_join` adds the parts to the level's tables.
pub fn second(
    level: Level,
    out: &Path,
    seed2: u32,
    cap_test: usize,
    cap_part: usize,
    part: usize,
    parts: usize,
) -> Result<(), String> {
    if parts == 0 || part >= parts {
        return Err(format!("no part {part} of {parts}"));
    }
    let summary = load_json(&out.join("summary.json"))?;
    let passed = load_json(&out.join("passed.json"))?;
    let seed = summary["seed"].as_u64().unwrap_or(0) as u32;
    let (base, b, lay) = setup(level, seed)?;
    let tests = parse_tests(&lay, &passed)?;
    let n = base.len();
    let mut used = 0usize;
    let mut list = Vec::new();
    for (order, t) in tests.iter().enumerate().filter(|(i, _)| i % parts == part) {
        let mut entry = json!({"order": order, "what": t.what, "side": if t.offense { "offense" } else { "defense" },
                               "first": t.first, "first_noise": t.first_noise, "played": false});
        // A game's points that the four arms don't share: the twins' half
        // difference is that over the square root of two.
        let side = if t.offense { 0 } else { 1 };
        let sigma_e = summary["sd_diff"][side].as_f64().unwrap_or(10.0) * std::f64::consts::SQRT_2;
        let teams: Vec<(GameTeam, Vec<f64>)> =
            t.arms.iter().map(|(dir, _)| arm_team(&base, &b, &lay, level, t, dir)).collect();
        let z: f64 = t.arms.iter().zip(&teams).map(|((_, coef), (_, h))| coef * form_value(t.form, h)).sum();
        let room = cap_test.min(cap_part.saturating_sub(used)) / t.arms.len();
        if z.abs() < 1e-9 || t.first == 0.0 || room < 200 {
            list.push(entry);
            continue;
        }
        let target = (t.first / SECOND_SHARPER).abs();
        let need = ((2.0 * sigma_e / (z.abs() * target)).same_powi(2)).ceil() as usize;
        let mut seeds_done = 0usize;
        let (mut sc, mut scc) = (0.0, 0.0);
        let chunk = 1_000;
        let t0 = Instant::now();
        while seeds_done < need.max(200).min(room) {
            let end = (seeds_done + chunk).min(room);
            let cs: Vec<f64> = (seeds_done..end)
                .into_par_iter()
                .map(|k| {
                    let (o, f, s) = systems_of(k);
                    let opp = 1 + (k / 2) % (n - 1);
                    let home = k.is_multiple_of(2);
                    let mut c = 0.0;
                    for ((_, coef), (team, _)) in t.arms.iter().zip(&teams) {
                        let mut t0 = team.clone();
                        t0.staff.off_scheme = OFFENSES[o];
                        t0.staff.front = FRONTS[f];
                        t0.staff.shell = SHELLS[s];
                        t0.staff.guide = Guidelines::default();
                        t0.staff.offense = Caller::average();
                        t0.staff.defense = Caller::average();
                        let (h, a) = if home { (&t0, &base[opp].team) } else { (&base[opp].team, &t0) };
                        let venue = Venue {
                            cond: Conditions { crowd: 0.65, ..Conditions::default() },
                            wear: [0.0, 0.012],
                            ..Venue::default()
                        };
                        let res = quick_game_in(h, a, level, game_seed(seed2, k), Default::default(), venue);
                        let sc = res.stats.score;
                        let (pf, pa) = if home { (sc[0], sc[1]) } else { (sc[1], sc[0]) };
                        let y = if t.offense { pf as f64 } else { -(pa as f64) };
                        c += coef * y;
                    }
                    c
                })
                .collect();
            for c in cs {
                sc += c;
                scc += c * c;
            }
            seeds_done = end;
            let s = seeds_done as f64;
            let noise = ((scc / s - (sc / s).same_powi(2)).max(0.0) / s).sqrt() / z.abs();
            if seeds_done >= 200 && noise <= target {
                break;
            }
        }
        used += seeds_done * t.arms.len();
        let s = seeds_done.max(1) as f64;
        let est = sc / s / z;
        let noise = ((scc / s - (sc / s).same_powi(2)).max(0.0) / s).sqrt() / z.abs();
        // A move that never changes a game (a defensive tackle's kicking)
        // reads none at no noise: that holds nothing.
        let holds = est != 0.0 && est.same_signum() == t.first.same_signum() && est.abs() >= SECOND_HOLD * noise;
        eprintln!(
            "{}: first {:.6} ± {:.6}, second {est:.6} ± {noise:.6} on {} games [{:.0} s]: {}",
            t.what,
            t.first,
            t.first_noise,
            seeds_done * t.arms.len(),
            t0.elapsed().as_secs_f64(),
            if holds { "holds" } else { "does not hold" }
        );
        entry["played"] = json!(true);
        entry["second"] = json!(est);
        entry["second_noise"] = json!(noise);
        entry["games"] = json!(seeds_done * t.arms.len());
        entry["holds"] = json!(holds);
        list.push(entry);
    }
    let doc = json!({"seed": seed2, "part": part, "parts": parts, "games": used, "tests": list});
    write(&out.join(format!("second-{part}.json")), &serde_json::to_string_pretty(&doc).unwrap())
}

/// Adds the second tests' parts in `out` (`second-*.json`) to the level's
/// tables: `second.csv`, `summary.json` and `report.md`.
pub fn second_join(out: &Path) -> Result<(), String> {
    let mut summary = load_json(&out.join("summary.json"))?;
    let mut tests: Vec<Value> = Vec::new();
    let mut seed2 = None;
    let mut games = 0u64;
    let mut files: Vec<PathBuf> = std::fs::read_dir(out)
        .map_err(|e| format!("{}: {e}", out.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("second-") && n.ends_with(".json"))
        })
        .collect();
    files.sort();
    for f in &files {
        let d = load_json(f)?;
        seed2 = seed2.or(d["seed"].as_u64());
        games += d["games"].as_u64().unwrap_or(0);
        tests.extend(d["tests"].as_array().cloned().unwrap_or_default());
    }
    tests.sort_by_key(|t| t["order"].as_u64().unwrap_or(u64::MAX));
    let mut rows = vec!["what,side,first,first_noise,second,second_noise,games,holds".to_string()];
    for t in &tests {
        let played = t["played"].as_bool().unwrap_or(false);
        let num = |k: &str| t[k].as_f64().map_or(String::new(), |v| format!("{v:.8}"));
        rows.push(format!(
            "\"{}\",{},{},{},{},{},{},{}",
            t["what"].as_str().unwrap_or(""),
            t["side"].as_str().unwrap_or(""),
            num("first"),
            num("first_noise"),
            if played { num("second") } else { String::new() },
            if played { num("second_noise") } else { String::new() },
            t["games"].as_u64().unwrap_or(0),
            if !played {
                "not played"
            } else if t["holds"].as_bool().unwrap_or(false) {
                "yes"
            } else {
                "no"
            }
        ));
    }
    write(&out.join("second.csv"), &(rows.join("\n") + "\n"))?;
    summary["second"] = json!(tests);
    summary["second_seed"] = json!(seed2);
    summary["second_games"] = json!(games);
    write(&out.join("summary.json"), &serde_json::to_string_pretty(&summary).unwrap())?;
    write(&out.join("report.md"), &report(&summary))?;
    eprintln!("{}: {} second tests from {} parts", out.display(), tests.len(), files.len());
    Ok(())
}

// ------------------------------------------------------------------ situations

/// How often each watched man's flaws and tools come up (`situations.csv`):
/// `games` games of team 0 as the main run plays it, every man carrying six
/// of his position's flaws and tools in full at a time, in turn. For each:
/// the games he carried it, the snaps it was in play for him, and the
/// snaps in those games the engine read its owner rating of him (before
/// the snap or in the play); its share is the one over the other.
#[cfg(feature = "engine-reads")]
pub fn situations(level: Level, games: usize, seed: u32, out: &Path) -> Result<(), String> {
    use afm_engine::game::reads;
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let (base, b, lay) = setup(level, seed)?;
    let n = base.len();
    let crafts: Vec<Vec<(usize, Craft)>> = lay
        .men
        .iter()
        .map(|m| {
            m.inputs
                .iter()
                .enumerate()
                .filter_map(|(j, i)| if let Input::Craft(c) = i { Some((j, *c)) } else { None })
                .collect()
        })
        .collect();
    // Per man and craft: games on, snaps tagged, owner reads.
    type Counts = Vec<Vec<[f64; 3]>>;
    let zero: Counts = crafts.iter().map(|c| vec![[0.0; 3]; c.len()]).collect();
    let t0 = Instant::now();
    let total = (0..games)
        .into_par_iter()
        .fold(
            || zero.clone(),
            |mut acc, g| {
                let mut t = b.team.clone();
                let (o, f, s) = systems_of(g);
                t.staff.off_scheme = OFFENSES[o];
                t.staff.front = FRONTS[f];
                t.staff.shell = SHELLS[s];
                t.staff.guide = Guidelines::default();
                t.staff.offense = Caller::average();
                t.staff.defense = Caller::average();
                let mut on: Vec<Vec<usize>> = Vec::with_capacity(lay.men.len());
                for (mi, m) in lay.men.iter().enumerate() {
                    let list = &crafts[mi];
                    let k = list.len();
                    let take = craft::SLOTS.min(k);
                    let first = if k > 0 { (g * craft::SLOTS) % k } else { 0 };
                    let idx: Vec<usize> = (0..take).map(|q| (first + q) % k).collect();
                    for &q in &idx {
                        t.players[m.idx].craft.set(list[q].1, 1.0);
                    }
                    on.push(idx);
                }
                let opp = 1 + (g / 2) % (n - 1);
                let home = g.is_multiple_of(2);
                let (h, a) = if home { (&t, &base[opp].team) } else { (&base[opp].team, &t) };
                let venue = Venue {
                    cond: Conditions { crowd: 0.65, ..Conditions::default() },
                    wear: [0.0, 0.012],
                    ..Venue::default()
                };
                reads::arm(true, false, false);
                let res = quick_game_in(h, a, level, game_seed(seed, g) ^ 0x5171_0000, Default::default(), venue);
                let book = reads::take();
                reads::arm(false, false, false);
                for (mi, m) in lay.men.iter().enumerate() {
                    let id = t.players[m.idx].id;
                    for &q in &on[mi] {
                        let (_, c) = crafts[mi][q];
                        let bit = 1u128 << c.owner().index();
                        let reads_n = book
                            .iter()
                            .filter(|pr| pr.men.iter().any(|x| x.id == id && (x.before | x.play) & bit != 0))
                            .count();
                        let tags = res
                            .stats
                            .plays
                            .iter()
                            .filter(|r| r.craft.iter().any(|&(tid, code, _)| tid == id && code == c as u8))
                            .count();
                        let e = &mut acc[mi][q];
                        e[0] += 1.0;
                        e[1] += tags as f64;
                        e[2] += reads_n as f64;
                    }
                }
                acc
            },
        )
        .reduce(
            || zero.clone(),
            |mut a, b2| {
                for (x, y) in a.iter_mut().zip(&b2) {
                    for (p, q) in x.iter_mut().zip(y) {
                        for k in 0..3 {
                            p[k] += q[k];
                        }
                    }
                }
                a
            },
        );
    let mut rows = vec!["role,craft,owner,games_on,tags,owner_reads,share".to_string()];
    for (mi, m) in lay.men.iter().enumerate() {
        for (q, &(j, c)) in crafts[mi].iter().enumerate() {
            let e = total[mi][q];
            let share = if e[2] > 0.0 { e[1] / e[2] } else { f64::NAN };
            rows.push(format!(
                "{},{},{:?},{},{},{},{}",
                m.role,
                m.inputs[j].name(),
                c.owner(),
                e[0],
                e[1],
                e[2],
                if share.is_finite() { format!("{share:.5}") } else { String::new() }
            ));
        }
    }
    write(&out.join("situations.csv"), &(rows.join("\n") + "\n"))?;
    eprintln!("{games} games, {} [{:.0} s]", level_name(level), t0.elapsed().as_secs_f64());
    Ok(())
}

// ------------------------------------------------------------------ the nightly's prints (lane VM3)

/// The games a print plays a level: the measure's first 2,000 twin pairs.
/// A change that alters fewer than about one game in this many moves no
/// table past a thousandth of a point a game.
pub const PRINT_GAMES: usize = 4_000;

/// The measure's own reading, as written: a change to how the sums are
/// read, pooled, tested a second time or priced changes the tables with
/// the same games.
const MEASURE_SOURCES: [&str; 3] = [include_str!("worth.rs"), include_str!("tables.rs"), include_str!("values.rs")];

/// FNV-1a over bytes, as the engine's own prints (`wlog::fp`).
struct Print(u64);

impl Print {
    fn new() -> Print {
        Print(0xcbf2_9ce4_8422_2325)
    }

    fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 = (self.0 ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn word(&mut self, w: u64) {
        self.bytes(&w.to_le_bytes());
    }

    fn num(&mut self, x: f64) {
        self.word(x.same_bits());
    }

    fn text(&mut self, s: &str) {
        self.bytes(s.as_bytes());
        self.word(s.len() as u64);
    }
}

/// What the tables read from the engine and the tool, as two prints a
/// level, so the nightly run (lane VM3) can tell whether measuring again
/// would change anything:
///
/// - `setup`: every watched man's every input as the read takes it (his
///   own number, the next man up's and at the NFL the man past the 53's,
///   each flaw's and tool's typical points, each move's size), and the
///   measure's own reading as written (`MEASURE_SOURCES`);
/// - `rows`: the measure's first `games` games as the machines play them,
///   bit for bit: team 0's points for and against, the opponent, home and
///   every input's move (`play_pairs`, the shards' own code).
///
/// The flaws' and tools' situations (`situations`) are printed from their
/// file by the workflow. Same prints, same tables: the measure plays the
/// same games on the same seeds and reads them the same way. Writes
/// `out/prints.json`.
pub fn prints(level: Level, games: usize, seed: u32, out: &Path) -> Result<(), String> {
    if games < 2 || !games.is_multiple_of(2) {
        return Err(format!("games come in twins: an even count, not {games}"));
    }
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let t0 = Instant::now();
    let (base, b, lay) = setup(level, seed)?;
    let next = replacement(level, &lay);
    let past = if level == Level::NFL { Some(past_roster(level, &lay)) } else { None };
    let mut s = Print::new();
    for src in MEASURE_SOURCES {
        s.text(src);
    }
    s.word(lay.off as u64);
    s.word(lay.width as u64);
    for (mi, m) in lay.men.iter().enumerate() {
        let gp = &b.team.players[m.idx];
        s.text(m.role);
        s.text(&format!("{:?}", m.pos));
        s.word(m.at as u64);
        s.word(next[mi].depth as u64);
        if let Some(p) = &past {
            s.word(p[mi].depth as u64);
        }
        for &inp in &m.inputs {
            s.text(&inp.name());
            let (own, n) = numbers(gp, &next[mi], inp);
            s.num(own);
            s.num(n);
            if let Some(p) = &past {
                s.num(numbers(gp, &p[mi], inp).1);
            }
            if let Input::Craft(c) = inp {
                s.num(typical_craft(level, m.pos, c));
            }
            s.num(move_size(inp));
        }
    }
    let rows = play_pairs(&base, &b, &lay, level, seed, 0, games / 2);
    let mut r = Print::new();
    for x in &rows {
        r.bytes(&x.same_bits().to_le_bytes());
    }
    let (commit, engine) = commits();
    let p = json!({
        "level": level_name(level),
        "games": games,
        "seed": seed,
        "setup": format!("{:016x}", s.0),
        "rows": format!("{:016x}", r.0),
        "width": HEAD + lay.width,
        "commit": commit,
        "engine_commit": engine,
    });
    write(&out.join("prints.json"), &serde_json::to_string_pretty(&p).unwrap())?;
    eprintln!(
        "{} seed {seed}: setup {:016x}, rows {:016x} ({games} games) [{:.0} s]",
        level_name(level),
        s.0,
        r.0,
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

// ------------------------------------------------------------------ the data files

/// Every level's tables in `dirs` into `data` (`crates/afm-engine/data/value/`):
/// `inputs.csv`, `systems.csv`, `men.csv`, `men_systems.csv`,
/// `crafts.csv` and `second.csv`, each with a level column and opening
/// with a line that names the engine commit, the games and the seeds.
pub fn assemble(data: &Path, dirs: &[PathBuf]) -> Result<(), String> {
    std::fs::create_dir_all(data).map_err(|e| format!("{}: {e}", data.display()))?;
    let sums: Vec<Value> = dirs.iter().map(|d| load_json(&d.join("summary.json"))).collect::<Result<_, _>>()?;
    let mut engines: Vec<String> = sums.iter().map(|s| s["engine_commit"].as_str().unwrap_or("").to_string()).collect();
    engines.dedup();
    let date = std::env::var("AFM_DATE").unwrap_or_default();
    let runs: Vec<String> = sums
        .iter()
        .map(|s| {
            format!(
                "{} {} games seed {}{}",
                s["level"].as_str().unwrap_or(""),
                s["games"],
                s["seed"],
                s["second_seed"].as_u64().map_or(String::new(), |x| format!(" (second tests seed {x})"))
            )
        })
        .collect();
    let head = format!(
        "# Value model tables (lane VM1, docs/design/value-model.md): engine {}{}; {}",
        engines.join(" and "),
        if date.is_empty() { String::new() } else { format!(", measured {date}") },
        runs.join(", ")
    );
    for name in ["inputs", "systems", "men", "men_systems", "crafts", "second"] {
        let mut out = vec![head.clone()];
        let mut header_done = false;
        for (d, s) in dirs.iter().zip(&sums) {
            let p = d.join(format!("{name}.csv"));
            let Ok(t) = std::fs::read_to_string(&p) else { continue };
            let mut lines = t.lines();
            let Some(h) = lines.next() else { continue };
            if !header_done {
                out.push(format!("level,{h}"));
                header_done = true;
            }
            let level = s["level"].as_str().unwrap_or("");
            out.extend(lines.filter(|l| !l.is_empty()).map(|l| format!("{level},{l}")));
        }
        if header_done {
            write(&data.join(format!("{name}.csv")), &(out.join("\n") + "\n"))?;
        }
    }
    eprintln!("wrote {}", data.display());
    Ok(())
}

/// The engine's own reads beside the tables (value model step 6, the
/// Attributes tab's "why"): the games each level's read plays.
pub const ENGINE_READS_GAMES: usize = 96;

/// For every position at a level, how often the match engine read each
/// rating for him on his side's snaps (kicks for everyone) and how often
/// moving it 10 points changed how the snap ended (`reads::probe`), on the
/// tape check's own games (`world::scouting::film::cue_check::table`).
/// Written as `engine_reads.csv` in `out`, one row a position and rating
/// the engine read for him at all.
#[cfg(feature = "engine-reads")]
pub fn engine_reads(level: Level, games: usize, seed: u32, out: &Path) -> Result<(), String> {
    use afm_engine::attributes::Attr;
    use afm_engine::positions::Position;
    use afm_engine::world::scouting::film::cue_check;
    use std::fmt::Write as _;
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let t0 = Instant::now();
    let rows = cue_check::table(level, games, seed, false, true);
    let mut by: Vec<(Position, u32, Vec<u32>, Vec<u32>)> = Vec::new();
    for r in &rows {
        let k = match by.iter().position(|x| x.0 == r.pos) {
            Some(k) => k,
            None => {
                by.push((r.pos, 0, vec![0; Attr::ALL.len()], vec![0; Attr::ALL.len()]));
                by.len() - 1
            }
        };
        by[k].1 += r.snaps;
        for i in 0..Attr::ALL.len() {
            by[k].2[i] += r.read[i];
            by[k].3[i] += r.moved[i];
        }
    }
    by.sort_by_key(|x| x.0 as u8);
    let name = level_name(level);
    let mut s = String::from("level,position,input,snaps,read,moved\n");
    for (pos, snaps, read, moved) in &by {
        if *snaps == 0 {
            continue;
        }
        for a in Attr::ALL {
            let i = a.index();
            if read[i] == 0 {
                continue;
            }
            let _ = writeln!(
                s,
                "{name},{},{a:?},{snaps},{:.4},{:.4}",
                pos.name(),
                read[i] as f64 / *snaps as f64,
                moved[i] as f64 / *snaps as f64
            );
        }
    }
    let p = out.join("engine_reads.csv");
    std::fs::write(&p, s).map_err(|e| format!("{}: {e}", p.display()))?;
    eprintln!("engine reads at {name}: {games} games in {:.0} s", t0.elapsed().as_secs_f64());
    Ok(())
}
