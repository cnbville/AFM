//! Once a boy is good enough to play college football at his spot, talent at
//! 14 says nothing about his height; below that he is shorter, as real lower
//! levels are (2026-12-22, `docs/trials/speed-for-size-trace.md`,
//! `data/real-world/level_heights.json`).

use super::{mean, prospects};
use crate::athlete::{create, fits, frame_height_after_load};
use crate::body::Body;
use crate::positions::Position;
use crate::rng::Rng;
use crate::same::Same;

fn boy(k: u32, talent: f64) -> (Position, Body) {
    let (_, body, natural, _) = create(&mut Rng::new(9_000 + k), talent);
    (natural, body)
}

#[test]
fn talent_does_not_set_a_college_players_height() {
    for k in 0..400 {
        // The same boy drawn at three talents: before, 60 to 78 was 1.7 in.
        let (pos, body) = boy(k, 60.0);
        for talent in [70.0, 80.0] {
            let (p, b) = boy(k, talent);
            assert_eq!((p, b.height), (pos, body.height));
        }
        // The frame the placement reads has no talent in it at any level.
        assert_eq!(boy(k, 45.0).1.frame_height, body.frame_height);
        assert!(boy(k, 45.0).1.height <= body.height);
    }
}

/// Listed varsity seniors stand 1 to 4 in under drafted men, linemen and
/// quarterbacks most and backs least, and their heights run wider.
#[test]
fn lower_levels_are_shorter_and_run_wider() {
    let of = |talent: f64, spot: &[Position]| -> Vec<f64> {
        (0..6_000).map(|k| boy(k, talent)).filter(|(p, _)| spot.contains(p)).map(|(_, b)| b.height).collect()
    };
    let sd = |v: &[f64]| {
        let m = mean(v);
        (v.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / v.len() as f64).sqrt()
    };
    let gap = |spot: &[Position]| mean(&of(70.0, spot)) - mean(&of(45.0, spot));
    let line = [Position::OT, Position::IOL];
    let (tall, small) = (gap(&line), gap(&[Position::RB, Position::CB]));
    assert!((3.6..5.0).contains(&tall), "linemen {tall:.2}");
    assert!((1.4..2.3).contains(&small), "backs and corners {small:.2}");
    assert!(sd(&of(45.0, &line)) > sd(&of(70.0, &line)) + 0.4);
}

/// A file from before the frame kept its own height: how tall he is stays,
/// and the staffs that place him see the same man.
#[test]
fn an_old_files_man_keeps_his_height() {
    let mut p = prospects(1, "height-frame-old", 1.0).remove(0);
    p.original_potential = 45.0;
    p.body.height = 72.0;
    p.body.frame_height = 0.0;
    frame_height_after_load(&mut p);
    assert_eq!(p.body.height, 72.0);
    // At 45 the old rule had taken 2.52 in off him.
    assert!((p.body.frame_height - 74.52).abs() < 0.01, "{}", p.body.frame_height);
    let eye = crate::athlete::Eye { staff: 1, noise: 0.0, insight: 1.0 };
    let before = fits(&p, eye);
    p.body.frame_height += 6.0;
    assert_ne!(before, fits(&p, eye), "the placement reads his frame's height");
}
