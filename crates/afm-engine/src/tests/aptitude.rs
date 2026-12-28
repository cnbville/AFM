//! Hidden learning aptitude (Cain, 2026-12-04): set at 14, partly in his
//! grades and test scores, and up to about 10% faster or slower growth of
//! the logic reads toward their ceilings, never the ceilings. The
//! instinct reads never read it (Cain, 2026-12-06: "don't rule out bad
//! GPAs with good instincts").

use super::{career, mean, prospects};
use crate::attributes::Attr;
use crate::development::aptitude_share;
use crate::player::Traits;
use crate::rng::Rng;
use crate::same::Same;
use crate::world::background::{BackgroundSeed, generate_background};

/// The reads by their share of the aptitude lean.
const FULL: [Attr; 2] = [Attr::FootballIq, Attr::Communication];
const HALF: [Attr; 1] = [Attr::Decisions];
const INSTINCT: [Attr; 2] = [Attr::PlayRecognition, Attr::Anticipation];

/// The same freshmen through three college years at aptitude 1, 10 and
/// 20, on the same dice, and once more as a poor student (aptitude 1)
/// with a strong work ethic (17 against his own): Football IQ and
/// Communication close their gap faster with a higher aptitude, by about
/// a tenth at the ends, Decisions by half that, Play Recognition and
/// Anticipation not at all, no ceiling moves for it, and the hard worker
/// with poor grades still outgrows his own average-aptitude self.
#[test]
fn aptitude_speeds_the_logic_reads_and_never_the_ceiling() {
    let mut rng = Rng::new("aptitude");
    let arms: [(u8, Option<u8>); 4] = [(1, None), (10, None), (20, None), (1, Some(17))];
    let mut full = [(); 4].map(|_| Vec::new());
    let mut half = [(); 4].map(|_| Vec::new());
    let mut instinct = [(); 4].map(|_| Vec::new());
    let mut other = [(); 4].map(|_| Vec::new());
    let mut ceiling = [(); 4].map(|_| Vec::new());
    let mut over = 0;
    let gain = |a: &crate::player::Player, p: &crate::player::Player, set: &[Attr]| {
        set.iter().map(|&s| a.attributes.get(s) - p.attributes.get(s)).sum::<f64>() / set.len() as f64
    };
    let reads: Vec<Attr> = FULL.iter().chain(&HALF).chain(&INSTINCT).copied().collect();
    let mut worked = 0;
    let mut own = Vec::new();
    for mut p in prospects(400, "aptitude", 1.0) {
        p.personality.traits.aptitude = 10;
        career(&mut p, &mut rng, 18, |_| {});
        let hard = p.personality.work_ethic < 13.0;
        for (k, (apt, ethic)) in arms.into_iter().enumerate() {
            if k == 3 && !hard {
                continue;
            }
            let mut a = p.clone();
            a.personality.traits.aptitude = apt;
            if let Some(e) = ethic {
                a.personality.work_ethic = e as f64;
                worked += 1;
            }
            let mut ra = rng.clone();
            career(&mut a, &mut ra, 21, |_| {});
            full[k].push(gain(&a, &p, &FULL));
            if k == 1 && hard {
                own.push(gain(&a, &p, &FULL));
            }
            half[k].push(gain(&a, &p, &HALF));
            instinct[k].push(gain(&a, &p, &INSTINCT));
            other[k].push(
                Attr::ALL
                    .iter()
                    .filter(|s| !reads.contains(s))
                    .map(|&s| a.attributes.get(s) - p.attributes.get(s))
                    .sum::<f64>(),
            );
            ceiling[k].push(reads.iter().map(|&s| a.ceilings.get(s) - p.ceilings.get(s)).sum::<f64>() / 5.0);
            over += reads.iter().filter(|&&s| a.attributes.get(s) > a.ceilings.get(s) + 1e-6).count();
        }
        rng.next();
    }
    assert!(worked > 100, "only {worked} freshmen to test the hard worker on");
    let m = |v: &[Vec<f64>; 4]| [mean(&v[0]), mean(&v[1]), mean(&v[2]), mean(&v[3])];
    let (f, h, i, o, c) = (m(&full), m(&half), m(&instinct), m(&other), m(&ceiling));
    println!(
        "three college years at aptitude 1, 10, 20: Football IQ and Communication +{:.2}, +{:.2}, +{:.2}; \
         Decisions +{:.2}, +{:.2}, +{:.2}; Play Recognition and Anticipation +{:.2}, +{:.2}, +{:.2}; \
         ceilings moved {:.2}, {:.2}, {:.2}; the other skills +{:.1}, +{:.1}, +{:.1}",
        f[0], f[1], f[2], h[0], h[1], h[2], i[0], i[1], i[2], c[0], c[1], c[2], o[0], o[1], o[2]
    );
    let own = mean(&own);
    println!(
        "a poor student with a work ethic of 17 ({worked} of them): the logic reads +{:.2}, \
         against +{own:.2} as himself at aptitude 10",
        f[3]
    );
    assert!(f[3] > own, "the hard worker with poor grades grew +{:.2}, himself at 10 +{own:.2}", f[3]);
    let ratio = |v: [f64; 4], k: usize| v[k] / v[1];
    assert!(ratio(f, 2) > 1.04 && ratio(f, 2) < 1.12, "aptitude 20 grows the logic reads {:.3} as fast", ratio(f, 2));
    assert!(ratio(f, 0) > 0.88 && ratio(f, 0) < 0.96, "aptitude 1 grows the logic reads {:.3} as fast", ratio(f, 0));
    assert!(ratio(h, 2) > 1.015 && ratio(h, 2) < 1.06, "aptitude 20 grows Decisions {:.3} as fast", ratio(h, 2));
    assert!(ratio(h, 0) > 0.94 && ratio(h, 0) < 0.985, "aptitude 1 grows Decisions {:.3} as fast", ratio(h, 0));
    for k in [0, 2] {
        assert!((ratio(i, k) - 1.0).abs() < 0.01, "the instinct reads moved {:.3} at arm {k}", ratio(i, k));
    }
    assert!((c[2] - c[0]).abs() < 0.3, "the ceilings moved {:.2} and {:.2}", c[0], c[2]);
    assert!((o[2] / o[1] - 1.0).abs() < 0.02, "the other skills moved {:.1} and {:.1}", o[1], o[2]);
    assert_eq!(over, 0, "no read passes its ceiling");
    assert_eq!(aptitude_share(Attr::PlayRecognition) + aptitude_share(Attr::Anticipation), 0.0);
}

/// His grades carry part of his aptitude (correlation about 0.5, between
/// Roth et al. 2015's observed 0.44 and corrected 0.54) and their spread stays where it was before aptitude.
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
    let sd = |v: &[f64], m: f64| (v.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / v.len() as f64).sqrt();
    let cov = zs.iter().zip(&gpas).map(|(z, g)| (z - mz) * (g - mg)).sum::<f64>() / zs.len() as f64;
    let r = cov / (sd(&zs, mz) * sd(&gpas, mg));
    println!("GPA mean {mg:.2}, sd {:.2}, correlation with aptitude {r:.2}", sd(&gpas, mg));
    assert!(r > 0.44 && r < 0.56, "GPA reads aptitude at {r:.2}");
    assert!((mg - 3.03).abs() < 0.08, "GPA mean {mg:.2}");
    assert!(sd(&gpas, mg) > 0.38 && sd(&gpas, mg) < 0.5, "GPA sd {:.2}", sd(&gpas, mg));
}
