//! A boy's weight comes from his frame, not from his talent at 14, and his
//! programs feed him to the level he turns out to be (Cain, 2026-12-22;
//! `docs/trials/speed-for-size-trace.md`).

use super::{mean, prospects};
use crate::athlete::{create, frame_after_load, playing_weight, program_weight};
use crate::development::{SeasonContext, develop_season};
use crate::player::{Level, PlayingTime};
use crate::positions::Position;
use crate::rng::Rng;

#[test]
fn talent_at_14_does_not_set_a_boys_weight() {
    for k in 0..400u32 {
        let boy = |talent: f64| {
            let (_, body, natural, _) = create(&mut Rng::new(7_000 + k), talent);
            (natural, body.weight, body.frame_weight)
        };
        // The same boy drawn at three talents: before, 60 to 78 was 27 lb.
        assert_eq!(boy(60.0), boy(78.0));
        assert_eq!(boy(60.0), boy(45.0));
    }
}

#[test]
fn a_better_prospect_plays_no_heavier_and_a_lower_level_is_lighter() {
    for pos in [Position::WR, Position::LB, Position::DT, Position::OT] {
        let wm = crate::body::combine_size(pos).2;
        // Nearly every drafted man is past where the size stops moving.
        assert_eq!(program_weight(pos, 72.0, wm), program_weight(pos, 95.0, wm));
        assert_eq!(program_weight(pos, 80.0, wm), playing_weight(wm, pos));
        assert!(program_weight(pos, 60.0, wm) < program_weight(pos, 72.0, wm) - 5.0);
        assert!(program_weight(pos, 50.0, wm) < program_weight(pos, 60.0, wm) - 5.0);
    }
}

/// The weight room reads his potential as it stands this year: two boys who
/// were the same at 14, and one has turned out a much better prospect.
#[test]
fn a_boy_who_turns_out_better_is_fed_up() {
    let (mut same, mut better) = (Vec::new(), Vec::new());
    for p in prospects(400, "weight-frame-bloom", 1.0) {
        if p.position.is_specialist() {
            continue;
        }
        let grow = |lift: f64| {
            let mut p = p.clone();
            for a in crate::attributes::Attr::ALL {
                p.ceilings.add(a, lift);
            }
            p.age = 18;
            let mut rng = Rng::new("weight-frame-year");
            for _ in 0..4 {
                develop_season(&mut p, &SeasonContext::new(Level::FBS, 12.0, PlayingTime::Starter), &mut rng);
            }
            p.body.weight
        };
        same.push(grow(0.0));
        better.push(grow(15.0));
    }
    assert!(mean(&better) > mean(&same) + 8.0, "same {:.1}, better {:.1}", mean(&same), mean(&better));
}

#[test]
fn an_old_files_frame_loses_its_talent_pounds() {
    let frame = |talent: f64| {
        let mut p = prospects(1, "weight-frame-old", 1.0).remove(0);
        p.original_potential = talent;
        p.body.frame_weight = 240.0;
        let weighs = p.body.weight;
        frame_after_load(&mut p);
        assert_eq!(p.body.weight, weighs, "what he weighs today stays");
        p.body.frame_weight
    };
    // A 78 carried 13 lb of talent, a 45 was 37 lb short.
    assert!((frame(78.0) - 226.7).abs() < 0.1, "{}", frame(78.0));
    assert!((frame(45.0) - 276.8).abs() < 0.3, "{}", frame(45.0));
}
