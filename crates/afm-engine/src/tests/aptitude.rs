//! Hidden learning aptitude (Cain, 2026-12-04): set at 14, partly in his
//! grades and test scores, and up to about 10% faster or slower growth of
//! the five learned reads toward their ceilings, never the ceilings.

use super::{career, mean, prospects};
use crate::attributes::Attr;
use crate::development::LEARNED;
use crate::player::Traits;
use crate::rng::Rng;
use crate::world::background::{BackgroundSeed, generate_background};

/// The same freshmen through three college years at aptitude 1, 10 and
/// 20, on the same dice: the learned reads close their gap faster with a
/// higher aptitude, by about a tenth at the ends, and no ceiling moves
/// for it.
#[test]
fn aptitude_speeds_the_learned_reads_and_never_the_ceiling() {
    let mut rng = Rng::new("aptitude");
    let mut gain = [Vec::new(), Vec::new(), Vec::new()];
    let mut other = [Vec::new(), Vec::new(), Vec::new()];
    let mut ceiling = [Vec::new(), Vec::new(), Vec::new()];
    let mut over = 0;
    for mut p in prospects(400, "aptitude", 1.0) {
        p.personality.traits.aptitude = 10;
        career(&mut p, &mut rng, 18, |_| {});
        for (k, apt) in [1u8, 10, 20].into_iter().enumerate() {
            let mut a = p.clone();
            a.personality.traits.aptitude = apt;
            let mut ra = rng.clone();
            career(&mut a, &mut ra, 21, |_| {});
            gain[k].push(LEARNED.iter().map(|&s| a.attributes.get(s) - p.attributes.get(s)).sum::<f64>() / 5.0);
            other[k].push(
                Attr::ALL
                    .iter()
                    .filter(|&&s| !LEARNED.contains(&s))
                    .map(|&s| a.attributes.get(s) - p.attributes.get(s))
                    .sum::<f64>(),
            );
            ceiling[k].push(LEARNED.iter().map(|&s| a.ceilings.get(s) - p.ceilings.get(s)).sum::<f64>() / 5.0);
            over += LEARNED.iter().filter(|&&s| a.attributes.get(s) > a.ceilings.get(s) + 1e-6).count();
        }
        rng.next();
    }
    let (g, o, c) = (gain.map(|v| mean(&v)), other.map(|v| mean(&v)), ceiling.map(|v| mean(&v)));
    println!(
        "three college years, the five reads: +{:.2} at aptitude 1, +{:.2} at 10, +{:.2} at 20; \
         ceilings moved {:.2}, {:.2}, {:.2}; the other skills +{:.1}, +{:.1}, +{:.1}",
        g[0], g[1], g[2], c[0], c[1], c[2], o[0], o[1], o[2]
    );
    let (low, high) = (g[0] / g[1], g[2] / g[1]);
    assert!(high > 1.04 && high < 1.12, "aptitude 20 grows the reads {high:.3} as fast");
    assert!(low > 0.88 && low < 0.96, "aptitude 1 grows the reads {low:.3} as fast");
    assert!((c[2] - c[0]).abs() < 0.3, "the ceilings moved {:.2} and {:.2}", c[0], c[2]);
    assert!((o[2] / o[1] - 1.0).abs() < 0.02, "the other skills moved {:.1} and {:.1}", o[1], o[2]);
    assert_eq!(over, 0, "no read passes its ceiling");
}

/// His grades carry part of his aptitude (correlation about 0.45, Roth
/// et al. 2015) and their spread stays where it was before aptitude.
#[test]
fn grades_carry_part_of_his_aptitude() {
    let mut rng = Rng::new("grades");
    let (mut zs, mut gpas) = (Vec::new(), Vec::new());
    for i in 0..20_000u64 {
        let apt = Traits::draw_aptitude(i * 7919 + 3);
        let z = (apt as f64 - 10.0) / 3.5;
        let money = rng.range(0.1, 0.9);
        let seed = BackgroundSeed {
            area_money: money,
            area_safety: money,
            school_resources: rng.range(0.1, 0.9),
            aptitude: z,
        };
        gpas.push(generate_background(seed, &mut rng).0.gpa);
        zs.push(z);
    }
    let (mz, mg) = (mean(&zs), mean(&gpas));
    let sd = |v: &[f64], m: f64| (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
    let cov = zs.iter().zip(&gpas).map(|(z, g)| (z - mz) * (g - mg)).sum::<f64>() / zs.len() as f64;
    let r = cov / (sd(&zs, mz) * sd(&gpas, mg));
    println!("GPA mean {mg:.2}, sd {:.2}, correlation with aptitude {r:.2}", sd(&gpas, mg));
    assert!(r > 0.38 && r < 0.52, "GPA reads aptitude at {r:.2}");
    assert!((mg - 3.03).abs() < 0.08, "GPA mean {mg:.2}");
    assert!(sd(&gpas, mg) > 0.38 && sd(&gpas, mg) < 0.5, "GPA sd {:.2}", sd(&gpas, mg));
}
