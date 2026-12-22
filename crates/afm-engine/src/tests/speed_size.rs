//! A heavier man at one spot is drawn about as much slower for his size as
//! real heavier men there run (the forty by weight lane, 2026-12-20): his
//! frame chooses his spot but no longer carries the next spot's speed.

use crate::athlete::{SPEED_FOR_SIZE, create, playing_weight};
use crate::attributes::Attr;
use crate::positions::{Position, overall_for};
use crate::rng::Rng;

/// The forty's speed mix (0.75 speed + 0.25 burst) per 10 lb of the weight
/// his frame plays at, at the same overall, among a spot's new boys' ceilings.
fn slope(pos: Position) -> f64 {
    let mut rng = Rng::new("speed-size");
    let (mut w, mut s, mut o) = (Vec::new(), Vec::new(), Vec::new());
    while w.len() < 3_000 {
        let talent = 72.0 + 8.0 * rng.normal(0.0, 1.0);
        let (c, body, natural, _) = create(&mut rng, talent);
        if natural == pos {
            w.push(playing_weight(body.frame_weight, pos));
            s.push(0.75 * c.get(Attr::Speed) + 0.25 * c.get(Attr::Acceleration));
            o.push(overall_for(pos, &c));
        }
    }
    let n = w.len() as f64;
    let m = |v: &[f64]| v.iter().sum::<f64>() / n;
    let (mw, ms, mo) = (m(&w), m(&s), m(&o));
    let c = |a: &[f64], ma: f64, b: &[f64], mb: f64| a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum::<f64>();
    let (ww, ws, wo, oo, os) =
        (c(&w, mw, &w, mw), c(&w, mw, &s, ms), c(&w, mw, &o, mo), c(&o, mo, &o, mo), c(&o, mo, &s, ms));
    10.0 * (ws * oo - os * wo) / (ww * oo - wo * wo)
}

#[test]
fn heavier_men_run_their_spots_speed_for_size() {
    // Before the lane the frame's likeness to other spots set speed inside
    // a spot, so a heavier linebacker or defensive tackle was drawn faster
    // for his size, not slower.
    for pos in [Position::LB, Position::DT, Position::TE, Position::S] {
        let got = slope(pos);
        let want = SPEED_FOR_SIZE[pos.index()];
        assert!((got - want).abs() < 1.5, "{pos:?}: {got:+.2} speed a 10 lb at the same overall, set {want:+.2}");
    }
}
