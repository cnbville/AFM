//! Where a heavier man's ratings sit at the same overall, inside his
//! position (the make-up lane, 2026-12-21): generator boys at 14, each
//! weighted rating's ceiling per 10 lb of his grown weight with his
//! potential held, among every boy at the spot and among the top 3% by
//! potential (about Division I's share). A heavier man is slower for his
//! size, so his skills carry more of his overall; this shows which ones.
//!
//! `weight_skills [boys] [seed] [positions]` (positions as `EDGE,DT`; every
//! field position by default)

use afm_engine::attributes::Attr;
use afm_engine::player::{ProspectOptions, generate_prospect};
use afm_engine::positions::{Position, weight};
use afm_engine::rng::Rng;
use afm_engine::same::Same;
use rayon::prelude::*;

/// The slope of `y` on `x` with `z` held, by least squares, per 10 of `x`.
fn held(y: &[f64], x: &[f64], z: &[f64]) -> f64 {
    let n = y.len().max(1) as f64;
    let m = |v: &[f64]| v.iter().sum::<f64>() / n;
    let (my, mx, mz) = (m(y), m(x), m(z));
    let c = |a: &[f64], ma: f64, b: &[f64], mb: f64| a.iter().zip(b).map(|(p, q)| (p - ma) * (q - mb)).sum::<f64>();
    let (sxx, szz, sxz) = (c(x, mx, x, mx), c(z, mz, z, mz), c(x, mx, z, mz));
    let (sxy, szy) = (c(x, mx, y, my), c(z, mz, y, my));
    10.0 * (sxy * szz - szy * sxz) / (sxx * szz - sxz * sxz)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(400_000);
    let seed: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(733);
    let only: Option<Vec<String>> = args.get(3).map(|s| s.split(',').map(|p| p.to_uppercase()).collect());
    let rows: Vec<(Position, f64, f64, afm_engine::attributes::Attributes)> = (0..n)
        .into_par_iter()
        .map(|i| {
            let mut rng = Rng::new(seed ^ i.wrapping_mul(0x9E37_79B1));
            let p = generate_prospect(&mut rng, ProspectOptions { id: Some(0x0C00_0000 | i), ..Default::default() });
            (p.position, p.body.weight, afm_engine::debug::potential(&p), *afm_engine::debug::ceilings(&p))
        })
        .collect();
    println!("weight_skills: {n} boys, seed {seed}; ceiling points per 10 lb at the same potential");
    for pos in Position::ALL {
        if pos.is_specialist() || only.as_ref().is_some_and(|o| !o.contains(&format!("{pos:?}"))) {
            continue;
        }
        let all: Vec<_> = rows.iter().filter(|r| r.0 == pos).collect();
        if all.len() < 500 {
            continue;
        }
        let mut ps: Vec<f64> = all.iter().map(|r| r.2).collect();
        ps.sort_by(|a, b| a.same_cmp(b));
        let q = ps[ps.len() * 97 / 100];
        let top: Vec<_> = all.iter().copied().filter(|r| r.2 >= q).collect();
        let cols = |g: &[&(Position, f64, f64, afm_engine::attributes::Attributes)], a: Attr| {
            let w: Vec<f64> = g.iter().map(|r| r.1).collect();
            let o: Vec<f64> = g.iter().map(|r| r.2).collect();
            let y: Vec<f64> = g.iter().map(|r| r.3.get(a)).collect();
            held(&y, &w, &o)
        };
        println!("\n{pos:?}: {} boys, {} in the top 3%", all.len(), top.len());
        println!("  {:<18} {:>6} {:>8} {:>8}", "rating", "weight", "all", "top 3%");
        let mut attrs: Vec<Attr> = Attr::ALL.iter().copied().filter(|&a| weight(pos, a) > 0.0).collect();
        attrs.sort_by(|a, b| weight(pos, *b).same_cmp(&weight(pos, *a)));
        for a in attrs {
            println!(
                "  {:<18} {:>6.3} {:>+8.2} {:>+8.2}",
                format!("{a:?}"),
                weight(pos, a),
                cols(&all, a),
                cols(&top, a)
            );
        }
    }
}
