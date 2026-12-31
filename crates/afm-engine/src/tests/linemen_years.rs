//! A standard career's offensive linemen (`docs/trials/old-tackles.md`): they
//! learn the pro game in their first seasons, are at their best in the middle
//! twenties and go when the men across from them do. An open career's fade
//! earlier (`docs/trials/gen2-fine-tuning-2.md`).

use super::mean;
use crate::attributes::Attr;
use crate::development::{SeasonContext, develop_season, usual_decline_age};
use crate::player::{Level, PlayingTime, ProspectOptions, generate_prospect};
use crate::positions::Position;
use crate::rng::Rng;
use crate::same::Same;

/// The overall of 500 starters as each season from 22 to 36 opens.
pub(super) fn years(position: Position) -> Vec<f64> {
    let mut rng = Rng::new("linemen-years");
    let men: Vec<Vec<f64>> = (1..=500)
        .map(|id| {
            let who = ProspectOptions { id: Some(id), position: Some(position), ..Default::default() };
            let mut p = generate_prospect(&mut rng, who);
            let mut by = Vec::new();
            while p.age < 37 {
                let level = match p.age {
                    ..18 => Level::HS,
                    18..22 => Level::FBS,
                    _ => Level::NFL,
                };
                if level == Level::NFL {
                    // Who makes it works like the usual pro (`pro_year`).
                    p.personality.work_ethic = crate::development::USUAL_PRO_ETHIC;
                    by.push(p.overall());
                }
                develop_season(&mut p, &SeasonContext::new(level, 12.0, PlayingTime::Starter), &mut rng);
            }
            by
        })
        .collect();
    (0..15).map(|y| mean(&men.iter().map(|m| m[y]).collect::<Vec<_>>())).collect()
}

#[test]
fn linemen_learn_early_and_fade_with_the_men_across_from_them() {
    for position in [Position::OT, Position::IOL] {
        let by = years(position);
        for (y, v) in by.iter().enumerate() {
            println!("{position:?} {}: {v:.2}", 22 + y);
        }
        let gain = |a: usize, b: usize| by[b - 22] - by[a - 22];
        assert!(gain(22, 24) > 2.0 * gain(24, 26), "{position:?}: the first two seasons teach most");
        let best = 22 + (0..by.len()).max_by(|&a, &b| by[a].same_cmp(&by[b])).unwrap();
        assert!((25..=28).contains(&best), "{position:?}: best at {best}");
        assert!(gain(best, 30) > -2.0, "{position:?}: still a starter at 30: {:.2}", gain(best, 30));
        assert!(gain(30, 34) < -2.0, "{position:?}: a clear fall after it: {:.2}", gain(30, 34));
    }
}

#[test]
fn a_lineman_fades_at_his_careers_own_ages() {
    for position in [Position::OT, Position::IOL] {
        for (a, usual) in [(Attr::PassBlocking, 32.0), (Attr::Strength, 31.0)] {
            // An open career's, agreed 2026-12-30 (`OPEN_LATER_YEARS`).
            assert_eq!(usual_decline_age(position, a, true), usual - 1.5);
            // A tight end's half year, not a year and a half.
            assert_eq!(usual_decline_age(position, a, false), usual + 0.5);
            assert_eq!(usual_decline_age(Position::TE, a, false), usual + 0.5);
            assert_eq!(usual_decline_age(Position::EDGE, a, false), usual + 0.5);
            assert_eq!(usual_decline_age(Position::EDGE, a, true), usual);
        }
    }
}
