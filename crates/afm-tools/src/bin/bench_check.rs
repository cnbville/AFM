//! The bench and the weight room against real (physical study items 4 and
//! 5, minor bug 385): generator boys grown from 14 to 22 (high school, then
//! four college years under a staff of 12 as starters), with each
//! position's test-day lifts at 18 and 22 and the combine bench at 22, all
//! on the top 3% by potential (about Division I's share).
//!
//! Real: Jacobson et al. 2013 (Division I over four years): bench max +34%
//! for receivers and backs, +18% for linemen. The combine (nflverse
//! 2000-2025): bench sd 4.0 to 5.5 reps at a position, 35+ reps about 3.4
//! drafted men a year.
//!
//! Then one national class (`career::simulate_cohort`): the drafted men's
//! strength, upper and lower, and combine bench by position, and the
//! class's 35+ and 40+ benchers against a real draft.
//!
//! Then the weight tables (the strength draw lane, 2026-12-20): inside each
//! position, the strength a man has for 10 lb among the top 3% at 18, and
//! the combine reps and strength among the drafted men, raw, at the same
//! overall and at the same draft slot, against the real combine's reps (`data/real-world/bench_weight.json`,
//! raw and at the same draft slot). Sizing `athlete::STRENGTH_FOR_SIZE`
//! takes 32 classes (about 5 minutes on 4 cores).
//!
//! Then the forty by weight (the forty by weight lane, 2026-12-20): inside
//! each position, the drafted men's combine forty per 10 lb raw, at the
//! same overall and at the same slot, against the real combine's
//! (`data/real-world/forty_weight.json`). Sizing `athlete::SPEED_FOR_SIZE`
//! takes the same 32 classes.
//!
//! `bench_check [boys] [seed] [class size] [classes]`

use afm_engine::attributes::Attr;
use afm_engine::career::{CohortOptions, simulate_cohort};
use afm_engine::development::{SeasonContext, develop_season};
use afm_engine::player::{Level, PlayingTime, ProspectOptions, generate_prospect};
use afm_engine::positions::Position;
use afm_engine::rng::Rng;
use afm_engine::same::Same;
use rayon::prelude::*;

struct Row {
    pos: Position,
    lb18: f64,
    lb22: f64,
    squat18: f64,
    squat22: f64,
    wt18: f64,
    wt22: f64,
    st18: f64,
    st22: f64,
    combine: f64,
    potential: f64,
    ovr18: f64,
}

/// The slope of `y` on `x` (per 10 units of `x`), with `z` held when given:
/// ordinary least squares with one or two predictors.
fn slope(y: &[f64], x: &[f64], z: Option<&[f64]>) -> f64 {
    let n = y.len().max(1) as f64;
    let m = |v: &[f64]| v.iter().sum::<f64>() / n;
    let (my, mx) = (m(y), m(x));
    let cov = |a: &[f64], ma: f64, b: &[f64], mb: f64| a.iter().zip(b).map(|(p, q)| (p - ma) * (q - mb)).sum::<f64>();
    let (sxx, sxy) = (cov(x, mx, x, mx), cov(x, mx, y, my));
    10.0 * match z {
        None => sxy / sxx,
        Some(z) => {
            let mz = m(z);
            let (szz, sxz, szy) = (cov(z, mz, z, mz), cov(x, mx, z, mz), cov(z, mz, y, my));
            (sxy * szz - szy * sxz) / (sxx * szz - sxz * sxz)
        }
    }
}

/// The standard error of `slope(y, x, Some(z))` (per 10 units of `x`):
/// the residual spread over the part of `x` that `z` doesn't carry.
fn slope_se(y: &[f64], x: &[f64], z: &[f64]) -> f64 {
    let n = y.len() as f64;
    let m = |v: &[f64]| v.iter().sum::<f64>() / n;
    let (my, mx, mz) = (m(y), m(x), m(z));
    let cov = |a: &[f64], ma: f64, b: &[f64], mb: f64| a.iter().zip(b).map(|(p, q)| (p - ma) * (q - mb)).sum::<f64>();
    let (sxx, szz, sxz, sxy, szy) =
        (cov(x, mx, x, mx), cov(z, mz, z, mz), cov(x, mx, z, mz), cov(x, mx, y, my), cov(z, mz, y, my));
    let det = sxx * szz - sxz * sxz;
    let (bx, bz) = ((sxy * szz - szy * sxz) / det, (szy * sxx - sxy * sxz) / det);
    let rss: f64 = (0..y.len()).map(|i| ((y[i] - my) - bx * (x[i] - mx) - bz * (z[i] - mz)).same_powi(2)).sum();
    10.0 * (rss / (n - 3.0) * szz / det).sqrt()
}

/// The real combine's 3-cone and short shuttle per 10 lb inside a position at
/// the same draft slot, with its band (`data/real-world/agility_weight.json`).
fn real_agility_weight(drill: &str, pos: Position) -> Option<(f64, f64, f64)> {
    static REAL: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../../data/real-world/agility_weight.json"))
            .expect("agility_weight.json")
    });
    let g = &REAL["groups"][format!("{pos:?}")][drill]["held"];
    Some((g["b"].as_f64()?, g["lo"].as_f64()?, g["hi"].as_f64()?))
}

/// The 3-cone and short shuttle by weight inside each position among the
/// drafted, before the day's noise (`body::Drills::expected`): per 10 lb at
/// the same draft slot (log of the pick, as the real is held), with its
/// standard error, against the real combine's at the same slot.
fn agility_table(drafted: &[afm_engine::player::Player], picks: &[f64]) {
    println!("\nInside a position, the 3-cone and short shuttle per 10 lb among the drafted at the same slot");
    println!("(se); real combine at the same slot (95% band)");
    println!("{:<5} {:>4}  {:>15} {:>24}  {:>15} {:>24}", "pos", "n", "cone", "real", "shuttle", "real");
    for pos in Position::ALL {
        if pos.is_specialist() {
            continue;
        }
        let idx: Vec<usize> = (0..drafted.len()).filter(|&i| drafted[i].position == pos).collect();
        if idx.len() < 20 {
            continue;
        }
        let w: Vec<f64> = idx.iter().map(|&i| drafted[i].body.weight).collect();
        let lp: Vec<f64> = idx.iter().map(|&i| picks[i].max(1.0).same_ln()).collect();
        let e: Vec<afm_engine::body::Combine> =
            idx.iter().map(|&i| afm_engine::body::Drills::of(&drafted[i]).expected()).collect();
        let cone: Vec<f64> = e.iter().map(|c| c.cone).collect();
        let shuttle: Vec<f64> = e.iter().map(|c| c.shuttle).collect();
        let real = |d: &str| {
            real_agility_weight(d, pos).map_or("–".to_string(), |(b, lo, hi)| format!("{b:+.4} ({lo:+.4}, {hi:+.4})"))
        };
        println!(
            "{:<5} {:>4}  {:>+8.4} ({:.4}) {:>24}  {:>+8.4} ({:.4}) {:>24}",
            format!("{pos:?}"),
            idx.len(),
            slope(&cone, &w, Some(&lp)),
            slope_se(&cone, &w, &lp),
            real("cone"),
            slope(&shuttle, &w, Some(&lp)),
            slope_se(&shuttle, &w, &lp),
            real("shuttle")
        );
    }
}

/// The real combine's reps per 10 lb inside a position, raw and at the same
/// draft slot (`data/real-world/bench_weight.json`).
fn real_bench_weight(pos: Position) -> Option<(f64, f64)> {
    static REAL: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../../data/real-world/bench_weight.json")).expect("bench_weight.json")
    });
    let g = &REAL["groups"][format!("{pos:?}")];
    Some((g["raw"]["b"].as_f64()?, g["held"]["b"].as_f64()?))
}

/// The least-squares slope of `y` on `x` (per 10 units of `x`) with the
/// columns in `held` held: the normal equations, solved by elimination.
fn slope_held(y: &[f64], x: &[f64], held: &[&[f64]]) -> f64 {
    let k = 2 + held.len();
    let rows: Vec<Vec<f64>> = (0..y.len())
        .map(|i| {
            let mut r = vec![1.0, x[i]];
            r.extend(held.iter().map(|h| h[i]));
            r
        })
        .collect();
    let mut a = vec![vec![0.0; k + 1]; k];
    for (row, &yi) in rows.iter().zip(y) {
        for (ar, &ri) in a.iter_mut().zip(row) {
            for (arc, &ci) in ar.iter_mut().zip(row) {
                *arc += ri * ci;
            }
            ar[k] += ri * yi;
        }
    }
    for p in 0..k {
        let pivot = a[p].clone();
        if pivot[p].abs() < 1e-12 {
            return f64::NAN;
        }
        for (r, row) in a.iter_mut().enumerate() {
            if r != p {
                let f = row[p] / pivot[p];
                for (v, &q) in row.iter_mut().zip(&pivot).skip(p) {
                    *v -= f * q;
                }
            }
        }
    }
    10.0 * a[1][k] / a[1][1]
}

/// The real combine's forty per 10 lb inside a position, raw and at the
/// same draft slot (`data/real-world/forty_weight.json`).
fn real_forty_weight(pos: Position) -> Option<(f64, f64)> {
    static REAL: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../../data/real-world/forty_weight.json")).expect("forty_weight.json")
    });
    let g = &REAL["groups"][format!("{pos:?}")];
    Some((g["raw"]["b"].as_f64()?, g["held"]["b"].as_f64()?))
}

/// The forty by weight inside each position among the drafted (the forty
/// by weight lane, 2026-12-20): the combine forty per 10 lb raw, at the
/// same overall and at the same draft slot (log of the pick, as the real
/// fit holds it), and the speed-and-burst mix per 10 lb at the same
/// overall, against the real combine (`forty_weight.json`).
fn forty_table(drafted: &[afm_engine::player::Player], picks: &[f64]) {
    println!("\nInside a position, forty per 10 lb among the drafted: raw, at the same overall, at the same");
    println!("slot; the forty's speed mix (0.75 speed + 0.25 burst) points per 10 lb at the same overall; real");
    println!("combine forty raw / at the same slot");
    println!(
        "{:<5} {:>4}  {:>7} {:>7} {:>7}  {:>8}  {:>5} {:>6}  {:>15}",
        "pos", "n", "raw", "at ovr", "at slot", "mix ovr", "wt", "forty", "real raw/held"
    );
    for pos in Position::ALL {
        if pos.is_specialist() {
            continue;
        }
        let idx: Vec<usize> = (0..drafted.len()).filter(|&i| drafted[i].position == pos).collect();
        if idx.len() < 20 {
            continue;
        }
        let g: Vec<&afm_engine::player::Player> = idx.iter().map(|&i| &drafted[i]).collect();
        let w: Vec<f64> = g.iter().map(|p| p.body.weight).collect();
        let o: Vec<f64> = g.iter().map(|p| p.overall()).collect();
        let lp: Vec<f64> = idx.iter().map(|&i| picks[i].max(1.0).same_ln()).collect();
        let f: Vec<f64> = g.iter().map(|p| afm_engine::body::combine(p, &mut Rng::new(p.id ^ 0xC0B)).forty).collect();
        let mix: Vec<f64> = g
            .iter()
            .map(|p| 0.75 * p.attributes.get(Attr::Speed) + 0.25 * p.attributes.get(Attr::Acceleration))
            .collect();
        let (rr, rh) = real_forty_weight(pos).unwrap_or((f64::NAN, f64::NAN));
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        println!(
            "{:<5} {:>4}  {:>+7.4} {:>+7.4} {:>+7.4}  {:>+8.2}  {:>5.0} {:>6.3}  {:>+7.4}/{:<+7.4}",
            format!("{pos:?}"),
            g.len(),
            slope_held(&f, &w, &[]),
            slope_held(&f, &w, &[&o]),
            slope_held(&f, &w, &[&lp]),
            slope_held(&mix, &w, &[&o]),
            mean(&w),
            mean(&f),
            rr,
            rh
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(40_000);
    let seed: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(385);
    let rows: Vec<Row> = (0..n)
        .into_par_iter()
        .map(|i| {
            let id = 0x0B00_0000 | i;
            let mut rng = Rng::new(seed ^ i.wrapping_mul(0x9E37_79B1));
            let mut p = generate_prospect(&mut rng, ProspectOptions { id: Some(id), ..Default::default() });
            let mut at18 = None;
            while p.age < 22 {
                let ctx = if p.age < 18 {
                    SeasonContext::new(Level::HS, 9.0, PlayingTime::Rotation)
                } else {
                    SeasonContext::new(Level::FBS, 12.0, PlayingTime::Starter)
                };
                develop_season(&mut p, &ctx, &mut rng);
                if p.age == 18 {
                    at18 = Some((
                        afm_engine::training::seat::test_row(&p, 18),
                        p.attributes.get(Attr::Strength),
                        p.overall(),
                    ));
                }
            }
            let (t18, st18, ovr18) = at18.unwrap();
            let t22 = afm_engine::training::seat::test_row(&p, 22);
            let combine = afm_engine::body::combine(&p, &mut Rng::new(id ^ 0xC0B)).bench;
            Row {
                pos: p.position,
                lb18: t18.bench as f64,
                lb22: t22.bench as f64,
                squat18: t18.squat as f64,
                squat22: t22.squat as f64,
                wt18: t18.weight as f64,
                wt22: t22.weight as f64,
                st18,
                st22: p.attributes.get(Attr::Strength),
                combine,
                potential: afm_engine::debug::potential(&p),
                ovr18,
            }
        })
        .collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let sd = |v: &[f64]| {
        let m = mean(v);
        (v.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / v.len().max(1) as f64).sqrt()
    };
    println!("bench_check: {n} boys, seed {seed}");
    println!(
        "{:<5} {:>5}  {:>14} {:>6}  {:>14} {:>6}  {:>11}  {:>11}  {:>22}",
        "pos", "n", "bench 18>22", "gain", "squat 18>22", "gain", "wt 18>22", "str 18>22", "combine sd/p99"
    );
    let mut forty_plus = 0usize;
    let mut thirty_five = 0usize;
    let mut top_n = 0usize;
    for pos in Position::ALL {
        if pos.is_specialist() {
            continue;
        }
        let all: Vec<&Row> = rows.iter().filter(|r| r.pos == pos).collect();
        if all.len() < 50 {
            continue;
        }
        // The lifts read on the top 3% by potential: about the share of
        // high school players who reach a Division I program, as Jacobson's
        // players did.
        let mut ps: Vec<f64> = all.iter().map(|r| r.potential).collect();
        ps.sort_by(|a, b| a.same_cmp(b));
        let q = ps[ps.len() * 97 / 100];
        let g: Vec<&Row> = all.iter().copied().filter(|r| r.potential >= q).collect();
        let f = |k: fn(&Row) -> f64| g.iter().map(|r| k(r)).collect::<Vec<f64>>();
        let (b18, b22, s18, s22) =
            (mean(&f(|r| r.lb18)), mean(&f(|r| r.lb22)), mean(&f(|r| r.squat18)), mean(&f(|r| r.squat22)));
        let mut top: Vec<f64> = g.iter().map(|r| r.combine).collect();
        top.sort_by(|a, b| a.same_cmp(b));
        let p99 = top[((top.len() as f64 * 0.99) as usize).min(top.len() - 1)];
        // About 1 in 100 of a class is drafted: the top 4% of the quarter.
        let mut best: Vec<&Row> = all.to_vec();
        best.sort_by(|a, b| b.potential.same_cmp(&a.potential));
        let drafted = (best.len() / 100).max(1);
        top_n += drafted;
        thirty_five += best[..drafted].iter().filter(|r| r.combine >= 35.0).count();
        forty_plus += best[..drafted].iter().filter(|r| r.combine >= 40.0).count();
        println!(
            "{:<5} {:>5}  {:>6.0} > {:<6.0} {:>+5.0}%  {:>6.0} > {:<6.0} {:>+5.0}%  {:>4.0} > {:<4.0}  {:>4.1} > {:<4.1}  {:>10.1} / {:<8.0}",
            format!("{pos:?}"),
            g.len(),
            b18,
            b22,
            100.0 * (b22 / b18 - 1.0),
            s18,
            s22,
            100.0 * (s22 / s18 - 1.0),
            mean(&f(|r| r.wt18)),
            mean(&f(|r| r.wt22)),
            mean(&f(|r| r.st18)),
            mean(&f(|r| r.st22)),
            sd(&top),
            p99
        );
    }
    println!("\nInside a position, strength points per 10 lb at 18 (the top 3% by potential), raw and at the");
    println!("same overall");
    println!("{:<5} {:>5}  {:>9} {:>9}", "pos", "n", "str raw", "at ovr");
    for pos in Position::ALL {
        if pos.is_specialist() {
            continue;
        }
        let all: Vec<&Row> = rows.iter().filter(|r| r.pos == pos).collect();
        if all.len() < 50 {
            continue;
        }
        let mut ps: Vec<f64> = all.iter().map(|r| r.potential).collect();
        ps.sort_by(|a, b| a.same_cmp(b));
        let q = ps[ps.len() * 97 / 100];
        let g: Vec<&Row> = all.iter().copied().filter(|r| r.potential >= q).collect();
        let f = |k: fn(&Row) -> f64| g.iter().map(|r| k(r)).collect::<Vec<f64>>();
        let (w, st, o) = (f(|r| r.wt18), f(|r| r.st18), f(|r| r.ovr18));
        println!(
            "{:<5} {:>5}  {:>+9.2} {:>+9.2}",
            format!("{pos:?}"),
            g.len(),
            slope(&st, &w, None),
            slope(&st, &w, Some(&o))
        );
    }
    println!(
        "the top 1% by potential ({top_n} men, about a draft's share): 35+ reps {thirty_five}, 40+ {forty_plus} (real a draft: 3.4 and 0.7 of 257)"
    );
    let size: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(250_000);
    let classes: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(4);
    let (drafted, picks): (Vec<afm_engine::player::Player>, Vec<f64>) = (0..classes)
        .flat_map(|c| {
            let class = simulate_cohort(CohortOptions::new(size, format!("bench{seed}-{c}").as_str()));
            class
                .records
                .into_iter()
                .filter_map(|r| {
                    let pick = r.draft_pick? as f64;
                    Some((r.at_draft.map_or(r.player, |b| *b), pick))
                })
                .collect::<Vec<_>>()
        })
        .unzip();
    println!("\n{classes} classes of {size}: {} drafted", drafted.len());
    println!(
        "{:<5} {:>4}  {:>11}  {:>11}  {:>16}  {:>5}",
        "pos", "n", "upper m/sd", "lower m/sd", "bench m/sd (real)", "p99"
    );
    let (mut c35, mut c40) = (0usize, 0usize);
    for pos in Position::ALL {
        if pos.is_specialist() {
            continue;
        }
        let g: Vec<&afm_engine::player::Player> = drafted.iter().filter(|p| p.position == pos).collect();
        if g.is_empty() {
            continue;
        }
        let up: Vec<f64> = g.iter().map(|p| p.attributes.get(Attr::Strength)).collect();
        let lo: Vec<f64> = g.iter().map(|p| p.attributes.get(Attr::LowerBody)).collect();
        let mut b: Vec<f64> =
            g.iter().map(|p| afm_engine::body::combine(p, &mut Rng::new(p.id ^ 0xC0B)).bench).collect();
        c35 += b.iter().filter(|&&x| x >= 35.0).count();
        c40 += b.iter().filter(|&&x| x >= 40.0).count();
        b.sort_by(|a, b| a.same_cmp(b));
        let p99 = b[((b.len() as f64 * 0.99) as usize).min(b.len() - 1)];
        println!(
            "{:<5} {:>4}  {:>5.1}/{:<4.1}  {:>5.1}/{:<4.1}  {:>5.1}/{:<3.1} ({:>4.1})  {:>5.0}",
            format!("{pos:?}"),
            g.len(),
            mean(&up),
            sd(&up),
            mean(&lo),
            sd(&lo),
            mean(&b),
            sd(&b),
            afm_engine::body::combine_bench_mean(pos),
            p99
        );
    }
    println!("\nInside a position, per 10 lb among the drafted: combine bench raw, at the same overall and at");
    println!("the same slot (log of the pick, as the real is held), strength raw and at the same overall; real");
    println!("combine bench raw / at the same slot");
    println!(
        "{:<5} {:>4}  {:>9} {:>9} {:>13}  {:>9} {:>9}  {:>9}  {:>13}",
        "pos", "n", "bench raw", "at ovr", "at slot (se)", "str raw", "at ovr", "wt m/sd", "real raw/held"
    );
    for pos in Position::ALL {
        if pos.is_specialist() {
            continue;
        }
        let idx: Vec<usize> = (0..drafted.len()).filter(|&i| drafted[i].position == pos).collect();
        let g: Vec<&afm_engine::player::Player> = idx.iter().map(|&i| &drafted[i]).collect();
        if g.len() < 20 {
            continue;
        }
        let w: Vec<f64> = g.iter().map(|p| p.body.weight).collect();
        let o: Vec<f64> = g.iter().map(|p| p.overall()).collect();
        let lp: Vec<f64> = idx.iter().map(|&i| picks[i].max(1.0).same_ln()).collect();
        let st: Vec<f64> = g.iter().map(|p| p.attributes.get(Attr::Strength)).collect();
        let b: Vec<f64> = g.iter().map(|p| afm_engine::body::combine(p, &mut Rng::new(p.id ^ 0xC0B)).bench).collect();
        let (rr, rh) = real_bench_weight(pos).unwrap_or((f64::NAN, f64::NAN));
        println!(
            "{:<5} {:>4}  {:>+9.2} {:>+9.2} {:>+7.2} ({:.2})  {:>+9.2} {:>+9.2}  {:>4.0}/{:<4.1}  {:>+6.2}/{:<+6.2}",
            format!("{pos:?}"),
            g.len(),
            slope(&b, &w, None),
            slope(&b, &w, Some(&o)),
            slope(&b, &w, Some(&lp)),
            slope_se(&b, &w, &lp),
            slope(&st, &w, None),
            slope(&st, &w, Some(&o)),
            mean(&w),
            sd(&w),
            rr,
            rh
        );
    }
    forty_table(&drafted, &picks);
    agility_table(&drafted, &picks);
    let per = 257.0 / drafted.len().max(1) as f64;
    println!(
        "35+ reps {c35} ({:.1} a 257-man draft), 40+ {c40} ({:.1}); real 3.4 and 0.7",
        c35 as f64 * per,
        c40 as f64 * per
    );
}
