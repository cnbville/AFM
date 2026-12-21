//! Inside his spot a boy's skill leanings say nothing of his frame (the
//! frame tilt lane, 2026-12-20): the spot that suits him reads his skills
//! beside his frame, and `athlete::untilt` takes the tilt that choice left
//! on each leaning back off. Before it a 10 lb heavier edge came out with
//! about 1.2 less Anchor and 0.8 more Zone Coverage at the same overall,
//! and a heavier tight end 2.5 more Catching and 2.7 less Run Blocking.

use crate::athlete::create;
use crate::attributes::Attr;
use crate::positions::{Position, overall_for};
use crate::rng::Rng;

/// Points of `a` per 10 lb of body weight, and per inch of height, at the
/// same overall among a spot's new boys' ceilings.
fn slopes(pos: Position, attrs: &[Attr]) -> Vec<(Attr, f64, f64)> {
    let mut rng = Rng::new("frame-tilt");
    let (mut w, mut h, mut o, mut cs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    while w.len() < 3_000 {
        let talent = 72.0 + 8.0 * rng.normal(0.0, 1.0);
        let (c, body, natural, _) = create(&mut rng, talent);
        if natural == pos {
            w.push(body.weight / 10.0);
            h.push(body.height);
            o.push(overall_for(pos, &c));
            cs.push(c);
        }
    }
    let n = w.len() as f64;
    let m = |v: &[f64]| v.iter().sum::<f64>() / n;
    let c = |a: &[f64], b: &[f64]| {
        let (ma, mb) = (m(a), m(b));
        a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum::<f64>()
    };
    let held =
        |x: &[f64], y: &[f64]| (c(x, y) * c(&o, &o) - c(&o, y) * c(x, &o)) / (c(x, x) * c(&o, &o) - c(x, &o).powi(2));
    attrs
        .iter()
        .map(|&a| {
            let y: Vec<f64> = cs.iter().map(|c| c.get(a)).collect();
            (a, held(&w, &y), held(&h, &y))
        })
        .collect()
}

#[test]
fn a_frame_does_not_tilt_the_skills_at_his_spot() {
    use Attr::*;
    let cases: [(Position, &[Attr]); 5] = [
        (Position::EDGE, &[HandUse, Anchor, BlockShedding, ZoneCoverage, PlayRecognition, Anticipation]),
        (Position::DT, &[Anchor, FinesseRush]),
        (Position::TE, &[Catching, RouteRunning, RunBlocking, PassBlocking]),
        (Position::CB, &[ManCoverage, PlayRecognition]),
        (Position::OT, &[PassBlocking, Toughness]),
    ];
    for (pos, attrs) in cases {
        for (a, by_weight, by_height) in slopes(pos, attrs) {
            assert!(by_weight.abs() < 0.7, "{pos:?} {a:?}: {by_weight:+.2} a 10 lb at the same overall");
            assert!(by_height.abs() < 0.7, "{pos:?} {a:?}: {by_height:+.2} an inch at the same overall");
        }
    }
}
