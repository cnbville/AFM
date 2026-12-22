//! A heavier man at one spot is drawn with about as much less feet and bend
//! as real heavier men there run slower 3-cones and shuttles (the bend by
//! size lane, 2026-12-21): his frame chooses his spot but no longer carries
//! the next heavier spot's agility and bend.

use crate::athlete::{BEND_FOR_SIZE, FEET_FOR_SIZE, create, playing_weight};
use crate::attributes::Attr;
use crate::positions::{Position, overall_for};
use crate::rng::Rng;

/// Agility and Flexibility points a 10 lb he plays at, at the same overall,
/// among a spot's new boys' ceilings.
fn slopes(pos: Position) -> (f64, f64) {
    let mut rng = Rng::new("feet-size");
    let (mut w, mut ag, mut fx, mut o) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    while w.len() < 3_000 {
        let talent = 72.0 + 8.0 * rng.normal(0.0, 1.0);
        let (c, body, natural, _) = create(&mut rng, talent);
        if natural == pos {
            w.push(playing_weight(body.frame_weight, pos));
            ag.push(c.get(Attr::Agility));
            fx.push(c.get(Attr::Flexibility));
            o.push(overall_for(pos, &c));
        }
    }
    let n = w.len() as f64;
    let m = |v: &[f64]| v.iter().sum::<f64>() / n;
    let c = |a: &[f64], b: &[f64]| {
        let (ma, mb) = (m(a), m(b));
        a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum::<f64>()
    };
    let held = |s: &[f64]| {
        let (ww, ws, wo, oo, os) = (c(&w, &w), c(&w, s), c(&w, &o), c(&o, &o), c(&o, s));
        10.0 * (ws * oo - os * wo) / (ww * oo - wo * wo)
    };
    (held(&ag), held(&fx))
}

#[test]
fn heavier_linemen_are_drawn_with_less_feet_and_bend() {
    // Before the lane a heavier lineman had about a point a 10 lb more
    // Agility and Flexibility at the same overall.
    for pos in [Position::OT, Position::IOL, Position::DT, Position::TE] {
        let (ag, fx) = slopes(pos);
        let (ka, kf) = (FEET_FOR_SIZE[pos.index()], BEND_FOR_SIZE[pos.index()]);
        assert!(
            ag < -1.0 && (ag - ka).abs() < 2.0,
            "{pos:?}: {ag:+.2} agility a 10 lb at the same overall, set {ka:+.2}"
        );
        assert!(fx < -0.5 && (fx - kf).abs() < 2.0, "{pos:?}: {fx:+.2} bend a 10 lb at the same overall, set {kf:+.2}");
    }
}
