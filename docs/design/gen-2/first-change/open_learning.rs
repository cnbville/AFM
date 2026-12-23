//! Candidate for the opt-in Gen 2 path. One batch per player per settlement.
//! The caller owns attendance, event identity and pricing. A family name alone
//! is insufficient evidence. No player ceiling or career forecast enters here.

use crate::attributes::{Attr, AttributeGroup, Attributes, ATTRIBUTE_COUNT, MIN_RATING, RATING_BOUND};

pub fn teachable(a: Attr) -> bool {
    a.profile().group != AttributeGroup::Physical
        && !matches!(a, Attr::ArmStrength | Attr::KickPower | Attr::PuntPower)
}

/// Proposed smoke-build price for one shared annual focus pool. The caller
/// supplies the current week's covered share (before any carry) and the
/// fraction of the standard focus time actually attended, each in [0, 1].
/// Do not call once per attribute or once per family.
pub fn focus_budget(week_share: f64, attended_fraction: f64) -> Result<f64, WorkError> {
    const TRIAL_YEAR_UNITS: f64 = 2.70084911;
    if !(0.0..=1.0).contains(&week_share) || !(0.0..=1.0).contains(&attended_fraction) {
        return Err(WorkError::BadBudget);
    }
    Ok(TRIAL_YEAR_UNITS * week_share * attended_fraction)
}

// The provisional Phase 1 curve. Spend in cost units, round only at storage.
fn advance(old: f64, units: f64) -> f64 {
    const KNEE: f64 = 60.0;
    const SCALE: f64 = 32.0;
    let cost = old.min(KNEE) + SCALE * ((old - KNEE).max(0.0) / SCALE).exp_m1();
    let paid = cost + units;
    let level = paid.min(KNEE) + SCALE * ((paid - KNEE).max(0.0) / SCALE).ln_1p();
    level.clamp(old, RATING_BOUND)
}

#[derive(Debug, PartialEq)]
pub enum WorkError {
    BadBudget,
    OverBudget,
    BadRating(Attr),
}

/// Short-lived. No per-player array needs to be added to the save.
pub struct Lessons {
    remaining: f64,
    credits: [f64; ATTRIBUTE_COUNT],
}

impl Lessons {
    pub fn new(available: f64) -> Result<Self, WorkError> {
        if !available.is_finite() || available < 0.0 {
            return Err(WorkError::BadBudget);
        }
        Ok(Self { remaining: available, credits: [0.0; ATTRIBUTE_COUNT] })
    }

    /// One share of an already priced period. Time spent without a verified
    /// teachable task is gone. An unworked focus falls back to ordinary work.
    pub fn record(
        &mut self,
        units: f64,
        worked: &[Attr],
        focus: Option<Attr>,
    ) -> Result<(), WorkError> {
        if !units.is_finite() || units < 0.0 {
            return Err(WorkError::BadBudget);
        }
        if units > self.remaining {
            return Err(WorkError::OverBudget);
        }
        self.remaining -= units;
        if units == 0.0 {
            return Ok(());
        }
        if let Some(a) = focus.filter(|a| teachable(*a) && worked.contains(a)) {
            self.credits[a.index()] += units;
            return Ok(());
        }
        let mut seen = [false; ATTRIBUTE_COUNT];
        let mut count = 0;
        for &a in worked {
            if teachable(a) && !seen[a.index()] {
                seen[a.index()] = true;
                count += 1;
            }
        }
        if count > 0 {
            let each = units / f64::from(count);
            for &a in worked {
                if std::mem::take(&mut seen[a.index()]) {
                    self.credits[a.index()] += each;
                }
            }
        }
        Ok(())
    }

    /// Map an existing AFM one- or two-point plan to an already priced
    /// focus period. Reserve each point's time even if its drill was missed
    /// or it belongs to the physical path. Duplicate points count once.
    pub fn focus_period(
        available: f64,
        first: Attr,
        second: Option<Attr>,
        verified: &[Attr],
    ) -> Result<Self, WorkError> {
        let mut batch = Self::new(available)?;
        let other = second.filter(|&a| a != first);
        let each = if other.is_some() { available / 2.0 } else { available };
        for a in std::iter::once(first).chain(other) {
            let task = if verified.contains(&a) { std::slice::from_ref(&a) } else { &[] };
            batch.record(each, task, None)?;
        }
        Ok(batch)
    }

    pub fn remaining(&self) -> f64 {
        self.remaining
    }

    pub fn project(&self, current: &Attributes) -> Result<Attributes, WorkError> {
        let mut result = *current;
        for a in Attr::ALL {
            let units = self.credits[a.index()];
            if units == 0.0 {
                continue;
            }
            let old = current.get(a);
            if !(MIN_RATING..=RATING_BOUND).contains(&old) {
                return Err(WorkError::BadRating(a));
            }
            result.set(a, advance(old, units));
        }
        Ok(result)
    }

    /// Consuming the batch prevents a second settlement of the same object.
    pub fn settle(self, current: &mut Attributes) -> Result<(), WorkError> {
        *current = self.project(current)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Attr::*;

    fn lesson(start: f64, units: f64, worked: &[Attr], focus: Option<Attr>) -> Attributes {
        let mut skills = Attributes::filled(start);
        let mut batch = Lessons::new(units).unwrap();
        batch.record(units, worked, focus).unwrap();
        batch.settle(&mut skills).unwrap();
        skills
    }

    #[test]
    fn one_budget_for_each_of_the_fourteen_position_examples() {
        let cases = [
            ("QB", QuickRelease, Footwork),
            ("RB", BallCarrierVision, Elusiveness),
            ("WR", RouteRunning, Release),
            ("TE", Catching, BallTracking),
            ("OT", PassBlocking, Footwork),
            ("IOL", RunBlocking, HandUse),
            ("EDGE", HandUse, Anticipation),
            ("DT", BlockShedding, Anchor),
            ("LB", Tackling, Pursuit),
            ("CB", ManCoverage, Press),
            ("S", ZoneCoverage, PlayRecognition),
            ("K", LongKickAccuracy, KickTrajectory),
            ("P", PuntPlacement, GetOff),
            ("LS", LongSnapping, PassBlocking),
        ];
        for (role, a, b) in cases {
            let after = lesson(55.0, 1.0, &[a, a, b], None);
            for key in Attr::ALL {
                let expected = if key == a || key == b { 55.5 } else { 55.0 };
                assert_eq!(after.get(key), expected, "{role} {key:?}");
            }
        }
    }

    #[test]
    fn coverage_without_a_jam_earns_only_coverage() {
        let after = lesson(55.0, 1.0, &[ManCoverage], Some(Press));
        assert_eq!(after.get(ManCoverage), 56.0);
        assert_eq!(after.get(Press), 55.0);
    }

    #[test]
    fn focus_redistributes_only_the_selected_time() {
        let mut batch = Lessons::new(1.0).unwrap();
        let tasks = [RouteRunning, Release];
        batch.record(0.5, &tasks, None).unwrap();
        batch.record(batch.remaining(), &tasks, Some(Release)).unwrap();
        assert_eq!(batch.record(0.1, &tasks, None), Err(WorkError::OverBudget));
        let mut skills = Attributes::filled(55.0);
        let preview = batch.project(&skills).unwrap();
        assert_eq!(skills.get(Release), 55.0);
        batch.settle(&mut skills).unwrap();
        assert_eq!(skills, preview);
        assert_eq!(skills.get(Release), 55.75);
        assert_eq!(skills.get(RouteRunning), 55.25);
    }

    #[test]
    fn a_hold_cannot_be_banked_as_a_punt() {
        let mut batch = Lessons::new(1.0).unwrap();
        batch.record(1.0, &[], Some(PuntPlacement)).unwrap();
        assert_eq!(batch.remaining(), 0.0);
        let mut skills = Attributes::filled(55.0);
        batch.settle(&mut skills).unwrap();
        assert_eq!(skills, Attributes::filled(55.0));
    }

    #[test]
    fn physical_and_raw_power_never_receive_open_credit() {
        let protected = [
            Speed, Acceleration, Agility, Strength, Balance, Flexibility, Jumping,
            Stamina, LowerBody, ArmStrength, KickPower, PuntPower,
        ];
        for a in Attr::ALL {
            let after = lesson(55.0, 1.0, &[a], Some(a));
            let expected = if protected.contains(&a) { 55.0 } else { 56.0 };
            assert_eq!(after.get(a), expected, "{a:?}");
        }
        let mixed = lesson(55.0, 1.0, &[ArmStrength, Touch], Some(ArmStrength));
        assert_eq!(mixed.get(Touch), 56.0);
        assert_eq!(mixed.get(ArmStrength), 55.0);
    }

    #[test]
    fn high_ratings_cost_more_but_display_99_is_no_wall() {
        let gain = |r| lesson(r, 1.0, &[Catching], None).get(Catching) - r;
        assert!(gain(55.0) > gain(80.0));
        assert!(gain(80.0) > gain(99.0));
        assert!(gain(99.0) > 0.0);
        assert_eq!(gain(RATING_BOUND), 0.0);
        assert_eq!(lesson(59.0, f64::MAX, &[Catching], None).get(Catching), RATING_BOUND);
    }

    #[test]
    fn many_small_credits_cross_the_knee_like_one_period() {
        let mut skills = Attributes::filled(59.0);
        let mut batch = Lessons::new(2.0).unwrap();
        for _ in 0..1024 {
            batch.record(2.0 / 1024.0, &[Catching], None).unwrap();
        }
        batch.settle(&mut skills).unwrap();
        assert_eq!(skills, lesson(59.0, 2.0, &[Catching], None));
        assert!((skills.get(Catching) - 60.98469).abs() < 0.00001);
    }

    #[test]
    fn two_point_plan_reserves_time_even_when_one_drill_is_missed() {
        let before = Attributes::filled(55.0);
        let run = |second, verified: &[Attr]| {
            Lessons::focus_period(1.0, RouteRunning, second, verified)
                .unwrap().project(&before).unwrap()
        };
        let both = run(Some(Release), &[RouteRunning, Release]);
        let missed = run(Some(Release), &[RouteRunning]);
        assert_eq!(both.get(RouteRunning), 55.5);
        assert_eq!(both.get(Release), 55.5);
        assert_eq!(missed.get(RouteRunning), 55.5);
        assert_eq!(missed.get(Release), 55.0);
        assert_eq!(run(Some(Release), &[]), before);
        assert_eq!(run(Some(Speed), &[RouteRunning, Speed]), missed);
        assert_eq!(run(Some(RouteRunning), &[RouteRunning]), run(None, &[RouteRunning]));
        assert_eq!(run(None, &[RouteRunning]).get(RouteRunning), 56.0);
    }

    #[test]
    fn one_week_spends_a_fraction_of_one_pool() {
        let start = Attributes::filled(55.0);
        let run = |fraction, second| {
            let units = focus_budget(1.0 / 40.0, fraction).unwrap();
            let mut player = start;
            Lessons::focus_period(units, RouteRunning, second, &[RouteRunning, Release])
                .unwrap().settle(&mut player).unwrap();
            player
        };
        let single = run(1.0, None);
        let split = run(1.0, Some(Release));
        assert_eq!(run(0.0, Some(Release)), start);
        assert_eq!(single.get(Release), 55.0);
        assert!((single.get(RouteRunning) - 55.067521).abs() < 0.00001);
        assert!((split.get(RouteRunning) - 55.033761).abs() < 0.00001);
        assert_eq!(split.get(Release), split.get(RouteRunning));
        assert_eq!(run(0.5, None).get(RouteRunning), split.get(RouteRunning));
        assert!(focus_budget(1.1, 0.5).is_err());
        assert!(focus_budget(0.5, f64::NAN).is_err());
    }

    #[test]
    fn no_work_and_bad_input_cannot_change_ratings() {
        assert_eq!(lesson(59.0, 0.0, &[Catching], None), Attributes::filled(59.0));
        let mut batch = Lessons::new(1.0).unwrap();
        for bad in [-1.0, f64::INFINITY, f64::NAN] {
            assert!(Lessons::new(bad).is_err());
            assert_eq!(batch.record(bad, &[Touch], None), Err(WorkError::BadBudget));
        }
        assert_eq!(batch.remaining(), 1.0);
        batch.record(1.0, &[Touch, Catching], None).unwrap();
        let mut skills = Attributes::filled(55.0);
        skills.set(Catching, 0.0);
        let before = skills;
        assert_eq!(batch.settle(&mut skills), Err(WorkError::BadRating(Catching)));
        assert_eq!(skills, before);
    }
}
