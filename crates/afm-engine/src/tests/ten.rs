//! The ten attributes and the Headhunter (`world::ten`), the parts that need
//! no world: what a point is worth, how a week is learned and what earns
//! the upgrades.

use crate::calendar::Date;
use crate::positions::Position;
use crate::rng::Rng;
use crate::world::coach::{CoachTier, Group, generate_coach};
use crate::world::ten::archetype::{Archetype, plain_start};
use crate::world::ten::growth::{after, split};
use crate::world::ten::headhunter::{At, Came, Hunter, Shake, near, shaken};
use crate::world::ten::{ATTRS, Ability, Attr, sizes};

/// What Cain agreed to at 5, 10 and 16, and that every point between and
/// past them moves it the same way: a number is no wall.
#[test]
fn every_point_counts() {
    type Mark = (fn(f64) -> f64, [f64; 3]);
    let marks: [Mark; 8] = [
        (|v| 10.0 * sizes::misread(v), [15.0, 10.0, 4.0]),
        (sizes::weeks_to_trust, [8.5, 6.0, 3.0]),
        (|v| 100.0 * sizes::price(v), [110.0, 100.0, 88.0]),
        (sizes::answers_at, [50.0, 30.0, 6.0]),
        (sizes::days_over_a_loss, [12.0, 7.0, 1.0]),
        (sizes::starters_that_fit, [7.0, 12.0, 18.0]),
        (|v| 20.0 * sizes::advice_right(v), [8.0, 13.0, 19.0]),
        (sizes::flags_a_game, [8.5, 6.0, 3.0]),
    ];
    for (k, (f, want)) in marks.into_iter().enumerate() {
        for (v, x) in [5.0, 10.0, 16.0].into_iter().zip(want) {
            assert!((f(v) - x).abs() < 1e-9, "{k} at {v}: {} not {x}", f(v));
        }
        let up = f(16.0) > f(5.0);
        for v in 5..16 {
            let step = f(f64::from(v) + 1.0) - f(f64::from(v));
            assert!(step != 0.0 && (step > 0.0) == up, "{k} from {v}: {step}");
        }
    }
}

/// A league of typical coaches plays as it did: no growth, flags or fits
/// moved, and a point over is worth the same at every level.
#[test]
fn a_typical_coach_moves_nothing() {
    assert_eq!(sizes::growth(0.0), 1.0);
    // Every point of Player Development grows a player more, from the worst
    // coach to the best, and none makes him worse.
    for v in 1..20 {
        let v = f64::from(v);
        assert!(sizes::after_two_years(v + 1.0) > sizes::after_two_years(v) + 0.1, "{v}");
    }
    assert!(sizes::after_two_years(1.0) >= 60.0);
    for typical in [9.0, 12.0, 14.0, 15.0] {
        assert_eq!(sizes::flags(typical, typical), 1.0);
        let one = sizes::flags(typical, typical) - sizes::flags(typical + 1.0, typical);
        assert!((one * sizes::FLAGS_TYPICAL - 0.5).abs() < 1e-9);
    }
    // Knowing a room adds nothing over a staff's own rooms together.
    for g in Group::ALL.into_iter().filter(|g| *g != Group::Specialists) {
        let sum: f64 = Group::ALL.into_iter().map(|x| sizes::familiar(g, x)).sum();
        assert!(sum.abs() < 1.5, "{g:?}: {sum}");
    }
}

/// A week is one week: what goes to one attribute is not there for the
/// others, and an attribute worked for three years or so goes from ordinary
/// to rare.
#[test]
fn a_week_is_too_short_for_all_ten() {
    let now = plain_start();
    let mut reps = [0.0f32; ATTRS];
    reps[Attr::Evaluation as usize] = 12.0;
    let one = split(reps, &now);
    let all = split([12.0; ATTRS], &now);
    assert!(one[0] > 3.0 * all[0], "{} and {}", one[0], all[0]);
    assert!((one.iter().sum::<f64>() - all.iter().sum::<f64>()).abs() < 1e-9);
    assert!(one[1] > 0.0, "your staff's work still teaches a little");
    let years = |n: u32| after(10.0, 52 * n, sizes::FORECAST_ON, sizes::FORECAST_REST);
    assert!(years(1) < 13.0 && years(2) < 16.0, "{} {}", years(1), years(2));
    assert!(years(4) >= 16.0, "{}", years(4));
    assert!(after(19.5, 520, 20.0, 0.0) <= 20.0);
}

/// Everything he brought and won counts toward the next upgrade, nothing
/// else.
#[test]
fn upgrades_are_earned() {
    let mut h = Hunter::default();
    assert_eq!((h.first(), h.second()), (0, 0));
    for id in 0..sizes::CAME as u32 {
        h.came.push(Came { id, year: 2026, had: 0, made: false });
    }
    assert_eq!(h.first(), 1);
    h.came.iter_mut().take(sizes::MADE).for_each(|c| c.made = true);
    assert_eq!(h.first(), 2);
    h.won = (0..sizes::WON as u32).map(|id| (id, false)).collect();
    assert_eq!(h.second(), 1);
    h.won[0].1 = true;
    assert_eq!(h.second(), 2);
    assert_eq!(h.next(), [None, None]);
}

/// A man listens to what went wrong after his yes, never to his own yes,
/// which is noted as a new man at his position the same day.
#[test]
fn his_own_yes_is_nothing_gone_wrong() {
    let mut h = Hunter::default();
    let day = Date(1000);
    h.shakes.push(Shake { college: true, team: 3, at: Some(At::Spot(Position::QB)), day });
    assert!(shaken(&h, true, 3, Position::QB, day).is_none());
    assert!(shaken(&h, true, 3, Position::QB, Date(999)).is_some());
}

/// The states around a state are around it both ways.
#[test]
fn neighbors_are_neighbors() {
    assert!(near("SC", "SC") && near("SC", "GA") && near("SC", "NC") && !near("SC", "TX"));
    const ALL: &str = "AL AK AZ AR CA CO CT DE DC FL GA HI ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR PA RI SC SD TN TX UT VT VA WA WV WI WY";
    for a in ALL.split(' ').filter(|a| !matches!(*a, "AK" | "HI")) {
        for b in ALL.split(' ').filter(|b| !matches!(*b, "AK" | "HI")) {
            assert_eq!(near(a, b), near(b, a), "{a} {b}");
        }
    }
}

/// The Headhunter starts high in three, low in two; without an archetype
/// you are ordinary in all ten.
#[test]
fn where_you_start() {
    let h = Archetype::Headhunter.start();
    let plain = plain_start();
    for a in [Attr::Evaluation, Attr::Relationships, Attr::Negotiation] {
        assert!(h.get(a) > plain.get(a) + 2.0, "{a:?}");
    }
    for a in [Attr::Scheme, Attr::GameManagement] {
        assert!(h.get(a) < plain.get(a) - 2.0, "{a:?}");
    }
    assert!(plain.parts().iter().all(|v| *v == sizes::ORDINARY));
    // Recruiting is no attribute: it follows from three of them.
    let mut a = plain;
    a.set(Attr::Relationships, 20.0);
    assert!(a.recruiting() > plain.recruiting() && Ability::from(a.parts()) == a);
}

/// The two scales are one scale moved: there and back is the same man, and
/// a man rated higher is higher on both.
#[test]
fn the_two_scales_agree() {
    for a in Attr::ALL {
        for k in 10..=200 {
            let v = f64::from(k) / 10.0;
            assert!((sizes::from_measured(a, sizes::measured(a, v)) - v).abs() < 1e-9, "{a:?} {v}");
            assert!(sizes::measured(a, v + 0.1) > sizes::measured(a, v));
        }
        assert!((sizes::from_file(a, 1.0) - 1.0).abs() < 1e-9 && sizes::from_file(a, 20.0) <= 20.0);
    }
}

/// Another coach has ratings, never the ten, and ages in them as coaches
/// always did.
#[test]
fn another_coach_has_ratings() {
    let mut rng = Rng::new(5);
    let white = crate::world::ethnicity::Ethnicity::White;
    let mut c = generate_coach(0, "A".into(), white, CoachTier::Fbs, 45, &mut rng);
    assert!(c.ten().is_none());
    let r = c.measured();
    assert!(r.teaching.iter().chain([&r.scheme, &r.recruiting]).all(|v| (1.0..=20.0).contains(v)));
    c.age = 66;
    (0..6).for_each(|_| c.age_one_year(None, &mut rng));
    assert!(c.ten().is_none() && c.measured().motivation < r.motivation);
}

/// What your ten are read against stands still: your level's usual head
/// coach, higher the higher the level.
#[test]
fn your_marks_rise_with_the_level() {
    let tiers = [CoachTier::HighSchool, CoachTier::SmallCollege, CoachTier::Fcs, CoachTier::Fbs, CoachTier::Nfl];
    for a in Attr::ALL {
        let v = tiers.map(|t| crate::world::ten::usual::head(t, a));
        assert!(v.iter().all(|x| (1.0..=20.0).contains(x)), "{a:?}: {v:?}");
        assert!(v[0] < v[3] && v[3] <= v[4] + 0.5, "{a:?}: {v:?}");
    }
}
