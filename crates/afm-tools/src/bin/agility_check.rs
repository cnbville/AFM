//! Bend and feet by size against real (the bend and balance by size lane,
//! 2026-12-21): national classes (`career::simulate_cohort`), and inside
//! each position the drafted men's 3-cone and short shuttle per 10 lb, raw
//! and at the same overall, against the real combine's at the same draft
//! slot (`data/real-world/agility_weight.json`), with their Agility,
//! Balance and Flexibility per 10 lb at the same overall. Sizing
//! `athlete::FEET_FOR_SIZE` and `BEND_FOR_SIZE` takes 32 classes (about 5
//! minutes on 4 cores).
//!
//! `agility_check [class size] [classes] [seed]`

use afm_engine::attributes::Attr;
use afm_engine::career::{CohortOptions, simulate_cohort};
use afm_engine::player::Player;
use afm_engine::positions::Position;
use afm_engine::rng::Rng;
use afm_engine::same::Same;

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

/// The real combine's groups (`data/real-world/agility_weight.json`).
static REAL_MEANS: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| {
    let all: serde_json::Value = serde_json::from_str(include_str!("../../../../data/real-world/agility_weight.json"))
        .expect("agility_weight.json");
    all["groups"].clone()
});

/// The real combine's seconds per 10 lb inside a position for one drill,
/// raw and at the same draft slot (`data/real-world/agility_weight.json`).
fn real(pos: Position, drill: &str) -> (f64, f64) {
    let g = &REAL_MEANS[format!("{pos:?}")][drill];
    (g["raw"]["b"].as_f64().unwrap_or(f64::NAN), g["held"]["b"].as_f64().unwrap_or(f64::NAN))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let size: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(250_000);
    let classes: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(32);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(385);
    let drafted: Vec<Player> = (0..classes)
        .flat_map(|c| {
            let class = simulate_cohort(CohortOptions::new(size, format!("bench{seed}-{c}").as_str()));
            class
                .records
                .into_iter()
                .filter(|r| r.draft_pick.is_some())
                .map(|r| r.at_draft.map_or(r.player, |b| *b))
                .collect::<Vec<_>>()
        })
        .collect();
    println!("agility_check: {classes} classes of {size}, seed {seed}: {} drafted", drafted.len());
    println!("Inside a position, per 10 lb among the drafted: 3-cone and shuttle seconds raw and at the same");
    println!("overall (real raw / at the same slot), then Agility, Balance and Flexibility at the same overall");
    println!(
        "{:<5} {:>4}  {:>7} {:>7} {:>13}  {:>7} {:>7} {:>13}  {:>6} {:>6} {:>6}  {:>9}",
        "pos",
        "n",
        "cone",
        "at ovr",
        "real raw/held",
        "shuttle",
        "at ovr",
        "real raw/held",
        "agil",
        "bal",
        "flex",
        "flex m/sd"
    );
    for pos in Position::ALL {
        if pos.is_specialist() {
            continue;
        }
        let g: Vec<&Player> = drafted.iter().filter(|p| p.position == pos).collect();
        if g.len() < 20 {
            continue;
        }
        let w: Vec<f64> = g.iter().map(|p| p.body.weight).collect();
        let o: Vec<f64> = g.iter().map(|p| p.overall()).collect();
        let test: Vec<_> = g.iter().map(|p| afm_engine::body::combine(p, &mut Rng::new(p.id ^ 0xC0B))).collect();
        let cone: Vec<f64> = test.iter().map(|t| t.cone).collect();
        let shuttle: Vec<f64> = test.iter().map(|t| t.shuttle).collect();
        let at = |a: Attr| g.iter().map(|p| p.attributes.get(a)).collect::<Vec<f64>>();
        let (ag, ba, fx) = (at(Attr::Agility), at(Attr::Balance), at(Attr::Flexibility));
        let mf = fx.iter().sum::<f64>() / fx.len() as f64;
        let sf = (fx.iter().map(|x| (x - mf).same_powi(2)).sum::<f64>() / fx.len() as f64).sqrt();
        let (cr, ch) = real(pos, "cone");
        let (sr, sh) = real(pos, "shuttle");
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let real_mean = |drill: &str| REAL_MEANS[format!("{pos:?}")][drill]["mean"].as_f64().unwrap_or(f64::NAN);
        println!(
            "{:<5} {:>4}  {:>+7.3} {:>+7.3} {:>+6.3}/{:<+6.3}  {:>+7.3} {:>+7.3} {:>+6.3}/{:<+6.3}  {:>+6.2} {:>+6.2} {:>+6.2}  {:>4.1}/{:<4.1}  {:>5.2}/{:<5.2}  {:>5.2}/{:<5.2}",
            format!("{pos:?}"),
            g.len(),
            slope(&cone, &w, None),
            slope(&cone, &w, Some(&o)),
            cr,
            ch,
            slope(&shuttle, &w, None),
            slope(&shuttle, &w, Some(&o)),
            sr,
            sh,
            slope(&ag, &w, Some(&o)),
            slope(&ba, &w, Some(&o)),
            slope(&fx, &w, Some(&o)),
            mf,
            sf,
            mean(&cone),
            real_mean("cone"),
            mean(&shuttle),
            real_mean("shuttle")
        );
    }
}
