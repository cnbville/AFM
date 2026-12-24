//! The saved career's attended practice priorities and one weekly payment.
//! The training code supplies actual instruction and protects physical growth.
//! No player ceiling or career forecast prices a football lesson.

use crate::attributes::{ATTRIBUTE_COUNT, Attr, AttributeGroup, Attributes, MIN_RATING, RATING_BOUND};

pub fn teachable(a: Attr) -> bool {
    a.profile().group != AttributeGroup::Physical && !matches!(a, Attr::ArmStrength | Attr::KickPower | Attr::PuntPower)
}

/// Proposed smoke-build price for one shared annual focus pool. The caller
/// provides the calendar share before carry. For a mixed plan, price the
/// pool at full attendance first. Apply attendance only to each reserved
/// portion. Never sum family budgets.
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
    ConflictingAttendance(Attr),
    NotMonday,
    AlreadySettled,
    OutOfOrder,
    Unavailable,
    MissingEvidence(Attr),
}

/// The fraction is specific to this point's eligible instruction, before
/// the plan splits the player's time. Film and field attendance can differ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusPoint {
    pub skill: Attr,
    pub attended_fraction: f64,
}

/// A single, complete staff focus plan for one player. Use the covered
/// calendar share before carry, and the original Monday even if delivered
/// late. Never turn a later settlement date into a new lesson.
#[derive(Clone, Copy)]
pub struct FocusWeek<'a> {
    /// AFM Date.0, in days from 1970-01-01.
    pub monday: i32,
    pub covered_share: f64,
    pub first: FocusPoint,
    pub second: Option<FocusPoint>,
    pub verified: &'a [Attr],
}

/// Which physical rating AFM's existing strength model may settle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrengthArea {
    Upper,
    Lower,
}

impl StrengthArea {
    pub fn rating(self) -> Attr {
        match self {
            Self::Upper => Attr::Strength,
            Self::Lower => Attr::LowerBody,
        }
    }
}

/// A single day's verified time removed from the practice field. This
/// includes the missed focus slot. Subtract recovery and all other work
/// first. Do not combine separate days or bank unused time.
#[derive(Clone, Copy, Debug)]
pub struct ReleasedPractice(u32);

impl ReleasedPractice {
    pub fn from_day(planned: u32, restricted: u32, removed_field: u32) -> Self {
        Self(removed_field.min(planned.saturating_sub(restricted)))
    }

    pub fn minutes(self) -> u32 {
        self.0
    }
}

/// Supplied by the restricted practice schedule. Counts are additional
/// minutes after required recovery, ordinary work and staff commitments.
/// A missing injury location never implies clearance for lifting.
#[derive(Clone, Copy)]
pub struct InjuryWindow {
    pub injured: Option<StrengthArea>,
    pub available: u8,
    pub film_capacity: u8,
    pub lift_capacity: u8,
}

/// Only completed, explicitly reassigned work. A missed session on its own
/// still takes the ordinary zero-credit path. Film always spends the
/// missed focus allocation. Extra lifting needs verified schedule room.
#[derive(Clone, Copy)]
pub struct Reassignment {
    pub missed_field_skill: Attr,
    pub film_skill: Attr,
    pub film_minutes: u8,
    pub lift_area: StrengthArea,
    pub lift_minutes: u8,
}

pub const FOCUS_MINUTES: f64 = 30.0;

/// Persist one marker with the player's ratings in open careers. It follows
/// the player across transfers and year-end. Do not reset it with Train.
/// This guards one chronological focus stream, not arbitrary event batches.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct FocusHistory(i32);

impl Default for FocusHistory {
    fn default() -> Self {
        Self(i32::MIN)
    }
}

impl FocusHistory {
    pub(crate) fn already_processed(&self, monday: i32) -> bool {
        monday <= self.0
    }

    fn prepare(&self, week: FocusWeek<'_>) -> Result<Lessons, WorkError> {
        // Day zero was Thursday. The first Monday was day four.
        if week.monday.rem_euclid(7) != 4 {
            return Err(WorkError::NotMonday);
        }
        if week.monday == self.0 {
            return Err(WorkError::AlreadySettled);
        }
        if week.monday < self.0 {
            return Err(WorkError::OutOfOrder);
        }
        let units = focus_budget(week.covered_share, 1.0)?;
        Lessons::focus_period(units, week.first, week.second, week.verified)
    }

    pub fn preview(&self, current: &Attributes, week: FocusWeek<'_>) -> Result<Attributes, WorkError> {
        self.prepare(week)?.project(current)
    }

    /// Settle the edited plan instead of calling settle twice. The caller
    /// provides a side-effect-free physical projection for the selected
    /// area, including its normal work exactly once. It returns an absolute
    /// rating, never a bonus to add to a second weight-room settlement.
    pub fn settle_reassigned(
        &mut self,
        current: &mut Attributes,
        week: FocusWeek<'_>,
        window: InjuryWindow,
        work: Reassignment,
        project_strength: impl FnOnce(StrengthArea, u8) -> Result<f64, WorkError>,
    ) -> Result<(), WorkError> {
        self.settle_rescheduled(current, week, window, work, None, project_strength)
    }

    /// The optional day budget includes the missed focus slot. Extra time
    /// can fund only additional physical work after a full field absence.
    /// The caller checks schedule rules, clearance and evidence first.
    pub fn settle_rescheduled(
        &mut self,
        current: &mut Attributes,
        week: FocusWeek<'_>,
        window: InjuryWindow,
        work: Reassignment,
        released: Option<ReleasedPractice>,
        project_strength: impl FnOnce(StrengthArea, u8) -> Result<f64, WorkError>,
    ) -> Result<(), WorkError> {
        let mut batch = self.prepare(week)?;
        let source = std::iter::once(week.first)
            .chain(week.second)
            .find(|p| p.skill == work.missed_field_skill)
            .ok_or(WorkError::Unavailable)?;
        if !teachable(source.skill) || source.skill.profile().group != AttributeGroup::Technical {
            return Err(WorkError::Unavailable);
        }
        let split = week.second.is_some_and(|p| p.skill != week.first.skill);
        let reserved = if split { FOCUS_MINUTES / 2.0 } else { FOCUS_MINUTES };
        let lost = reserved * (1.0 - source.attended_fraction);
        let spent = f64::from(work.film_minutes) + f64::from(work.lift_minutes);
        let limit = match released {
            Some(day) if source.attended_fraction == 0.0 => f64::from(day.minutes()),
            Some(day) => lost.min(f64::from(day.minutes())),
            None => lost,
        };
        if f64::from(work.film_minutes) > lost + 1e-9 || spent > limit.min(f64::from(window.available)) + 1e-9 {
            return Err(WorkError::OverBudget);
        }
        if work.film_minutes > window.film_capacity || work.lift_minutes > window.lift_capacity {
            return Err(WorkError::Unavailable);
        }
        if work.film_minutes > 0 {
            let film = work.film_skill;
            if film.profile().group != AttributeGroup::Mental || matches!(film, Attr::Physicality | Attr::Toughness) {
                return Err(WorkError::Unavailable);
            }
            if !week.verified.contains(&film) {
                return Err(WorkError::MissingEvidence(film));
            }
            // Merge with ordinary film before the one rounding step.
            let fraction = f64::from(work.film_minutes) / FOCUS_MINUTES;
            batch.credits[film.index()] += focus_budget(week.covered_share, fraction)?;
        }
        let mut next = batch.project(current)?;
        if work.lift_minutes > 0 {
            if window.injured.is_none_or(|area| area == work.lift_area) {
                return Err(WorkError::Unavailable);
            }
            let target = work.lift_area.rating();
            if !week.verified.contains(&target) {
                return Err(WorkError::MissingEvidence(target));
            }
            let after = project_strength(work.lift_area, work.lift_minutes)?;
            if !(MIN_RATING..=RATING_BOUND).contains(&after) {
                return Err(WorkError::BadRating(target));
            }
            next.set(target, after);
        }
        *current = next;
        self.0 = week.monday;
        Ok(())
    }

    /// Finalize once, after all evidence for the week is in. A missed week
    /// closes for zero. Validation failures change neither field.
    pub fn settle(&mut self, current: &mut Attributes, week: FocusWeek<'_>) -> Result<(), WorkError> {
        let next = self.preview(current, week)?;
        *current = next;
        self.0 = week.monday;
        Ok(())
    }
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
    pub fn record(&mut self, units: f64, worked: &[Attr], focus: Option<Attr>) -> Result<(), WorkError> {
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

    /// Reserve each point's share before applying its own attendance.
    /// A missing drill or a physical focus cannot donate minutes to the
    /// other point. Identical duplicate points count once.
    pub fn focus_period(
        available: f64,
        first: FocusPoint,
        second: Option<FocusPoint>,
        verified: &[Attr],
    ) -> Result<Self, WorkError> {
        let mut batch = Self::new(available)?;
        let other = second.filter(|&point| point != first);
        if other.is_some_and(|point| point.skill == first.skill) {
            // Conflicting records for a single task need correction.
            return Err(WorkError::ConflictingAttendance(first.skill));
        }
        let each = if other.is_some() { available / 2.0 } else { available };
        for point in std::iter::once(first).chain(other) {
            if !(0.0..=1.0).contains(&point.attended_fraction) {
                return Err(WorkError::BadBudget);
            }
            if verified.contains(&point.skill) && teachable(point.skill) {
                batch.credits[point.skill.index()] = each * point.attended_fraction;
            }
        }
        batch.remaining = 0.0;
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

    fn full(skill: Attr) -> FocusPoint {
        FocusPoint { skill, attended_fraction: 1.0 }
    }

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
            Speed,
            Acceleration,
            Agility,
            Strength,
            Balance,
            Flexibility,
            Jumping,
            Stamina,
            LowerBody,
            ArmStrength,
            KickPower,
            PuntPower,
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
        let run = |second: Option<Attr>, verified: &[Attr]| {
            Lessons::focus_period(1.0, full(RouteRunning), second.map(full), verified)
                .unwrap()
                .project(&before)
                .unwrap()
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
        let run = |fraction, second: Option<Attr>| {
            let point = |skill| FocusPoint { skill, attended_fraction: fraction };
            let week = FocusWeek {
                first: point(RouteRunning),
                second: second.map(point),
                verified: &[RouteRunning, Release],
                ..monday(4)
            };
            FocusHistory::default().preview(&start, week).unwrap()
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

    fn monday(day: i32) -> FocusWeek<'static> {
        FocusWeek {
            monday: day,
            covered_share: 0.025,
            first: full(RouteRunning),
            second: None,
            verified: &[RouteRunning],
        }
    }

    #[test]
    fn mixed_work_uses_each_points_attendance_in_either_order() {
        let field = FocusPoint { skill: ManCoverage, attended_fraction: 0.25 };
        let film = full(PlayRecognition);
        let run = |a, b| {
            let batch = Lessons::focus_period(2.0, a, Some(b), &[ManCoverage, PlayRecognition]).unwrap();
            assert_eq!(batch.remaining(), 0.0);
            batch.project(&Attributes::filled(55.0)).unwrap()
        };
        let result = run(field, film);
        assert_eq!(result, run(film, field));
        assert_eq!(result.get(ManCoverage), 55.25);
        assert_eq!(result.get(PlayRecognition), 56.0);
    }

    #[test]
    fn bad_second_point_cannot_spend_or_close_the_week() {
        let mut history = FocusHistory::default();
        let mut skills = Attributes::filled(55.0);
        let mut week = monday(4);
        week.second = Some(FocusPoint { skill: PlayRecognition, attended_fraction: f64::NAN });
        assert_eq!(history.settle(&mut skills, week), Err(WorkError::BadBudget));
        week.second = Some(FocusPoint { skill: RouteRunning, attended_fraction: 0.5 });
        assert_eq!(history.settle(&mut skills, week), Err(WorkError::ConflictingAttendance(RouteRunning)));
        assert_eq!(skills, Attributes::filled(55.0));
        history.settle(&mut skills, monday(4)).unwrap();
        assert!(skills.get(RouteRunning) > 55.0);
    }

    #[test]
    fn preview_then_new_batch_same_monday_cannot_pay_again() {
        let mut history = FocusHistory::default();
        let mut skills = Attributes::filled(55.0);
        let preview = history.preview(&skills, monday(4)).unwrap();
        assert_eq!(skills.get(RouteRunning), 55.0);
        history.settle(&mut skills, monday(4)).unwrap();
        assert_eq!(skills, preview);
        assert!(skills.get(RouteRunning) > 55.0);
        assert_eq!(history.settle(&mut skills, monday(4)), Err(WorkError::AlreadySettled));
        assert_eq!(history.settle(&mut skills, monday(-3)), Err(WorkError::OutOfOrder));
        assert_eq!(skills, preview);
        history.settle(&mut skills, monday(11)).unwrap();
        assert!(skills.get(RouteRunning) > preview.get(RouteRunning));
    }

    #[test]
    fn missed_weeks_close_but_invalid_records_can_be_corrected() {
        let mut history = FocusHistory::default();
        let mut skills = Attributes::filled(55.0);
        let missed = FocusWeek { first: FocusPoint { skill: RouteRunning, attended_fraction: 0.0 }, ..monday(4) };
        history.settle(&mut skills, missed).unwrap();
        assert_eq!(history.settle(&mut skills, monday(4)), Err(WorkError::AlreadySettled));
        assert_eq!(history.settle(&mut skills, monday(5)), Err(WorkError::NotMonday));
        let bad = FocusWeek { covered_share: f64::NAN, ..monday(11) };
        assert_eq!(history.settle(&mut skills, bad), Err(WorkError::BadBudget));
        assert_eq!(skills, Attributes::filled(55.0));
        skills.set(RouteRunning, 0.0);
        assert_eq!(history.settle(&mut skills, monday(11)), Err(WorkError::BadRating(RouteRunning)));
        skills.set(RouteRunning, 55.0);
        history.settle(&mut skills, monday(11)).unwrap();
        assert!(skills.get(RouteRunning) > 55.0);
    }

    fn injured_edge() -> (FocusWeek<'static>, InjuryWindow, Reassignment) {
        let week = FocusWeek {
            first: FocusPoint { skill: FinesseRush, attended_fraction: 0.0 },
            second: Some(full(PlayRecognition)),
            verified: &[PlayRecognition, Strength],
            ..monday(4)
        };
        let window =
            InjuryWindow { injured: Some(StrengthArea::Lower), available: 15, film_capacity: 15, lift_capacity: 10 };
        let work = Reassignment {
            missed_field_skill: FinesseRush,
            film_skill: PlayRecognition,
            film_minutes: 5,
            lift_area: StrengthArea::Upper,
            lift_minutes: 10,
        };
        (week, window, work)
    }

    #[test]
    fn only_lost_field_time_after_recovery_can_be_reassigned() {
        let (week, window, work) = injured_edge();
        let mut history = FocusHistory::default();
        let mut skills = Attributes::filled(55.0);
        let mut refused =
            |w, time, plan| history.settle_reassigned(&mut skills, w, time, plan, |_, _| panic!("unapproved lift"));
        let partial = FocusWeek { first: FocusPoint { attended_fraction: 0.5, ..week.first }, ..week };
        assert_eq!(refused(partial, window, work), Err(WorkError::OverBudget));
        let recovery = InjuryWindow { available: 12, ..window };
        assert_eq!(refused(week, recovery, work), Err(WorkError::OverBudget));
        let extra = Reassignment { film_minutes: 6, ..work };
        assert_eq!(refused(week, window, extra), Err(WorkError::OverBudget));
        let no_staff = InjuryWindow { film_capacity: 0, ..window };
        assert_eq!(refused(week, no_staff, work), Err(WorkError::Unavailable));
        let no_clearance = InjuryWindow { lift_capacity: 0, ..window };
        assert_eq!(refused(week, no_clearance, work), Err(WorkError::Unavailable));
        let unknown = InjuryWindow { injured: None, ..window };
        assert_eq!(refused(week, unknown, work), Err(WorkError::Unavailable));
        let wrong = Reassignment { lift_area: StrengthArea::Lower, ..work };
        assert_eq!(refused(week, window, wrong), Err(WorkError::Unavailable));
        let no_film = FocusWeek { verified: &[Strength], ..week };
        assert_eq!(refused(no_film, window, work), Err(WorkError::MissingEvidence(PlayRecognition)));
        let no_lift = FocusWeek { verified: &[PlayRecognition], ..week };
        assert_eq!(refused(no_lift, window, work), Err(WorkError::MissingEvidence(Strength)));
        assert_eq!(skills, Attributes::filled(55.0));
        assert_eq!(history, FocusHistory::default());
    }

    #[test]
    fn one_settlement_for_both_channels_and_no_replay() {
        let (week, window, work) = injured_edge();
        let mut history = FocusHistory::default();
        let mut skills = Attributes::filled(55.0);
        let ordinary = history.preview(&skills, week).unwrap();
        let bad = history.settle_reassigned(&mut skills, week, window, work, |_, _| Ok(f64::NAN));
        assert_eq!(bad, Err(WorkError::BadRating(Strength)));
        assert_eq!(skills, Attributes::filled(55.0));
        history
            .settle_reassigned(&mut skills, week, window, work, |area, mins| {
                assert_eq!((area, mins), (StrengthArea::Upper, 10));
                Ok(55.125) // A stub for an absolute physical projection.
            })
            .unwrap();
        assert_eq!(skills.get(Strength), 55.125);
        assert!(skills.get(PlayRecognition) > ordinary.get(PlayRecognition));
        assert_eq!(skills.get(LowerBody), 55.0);
        assert_eq!(skills.get(FinesseRush), 55.0);
        let before = skills;
        let replay = history.settle_reassigned(&mut skills, week, window, work, |_, _| panic!("replay"));
        assert_eq!(replay, Err(WorkError::AlreadySettled));
        assert_eq!(history.settle(&mut skills, week), Err(WorkError::AlreadySettled));
        assert_eq!(skills, before);
    }

    #[test]
    fn film_and_lifting_compete_for_the_same_minutes() {
        let (week, window, work) = injured_edge();
        let mut skills = Attributes::filled(55.0);
        let film = Reassignment { film_minutes: 15, lift_minutes: 0, ..work };
        FocusHistory::default().settle_reassigned(&mut skills, week, window, film, |_, _| panic!("no lift")).unwrap();
        let mut sole = Attributes::filled(55.0);
        let full_film = FocusWeek { first: full(PlayRecognition), second: None, ..week };
        FocusHistory::default().settle(&mut sole, full_film).unwrap();
        assert_eq!(skills, sole);
        let mut mirror = Attributes::filled(55.0);
        let upper_injury = InjuryWindow { injured: Some(StrengthArea::Upper), ..window };
        let leg = Reassignment { lift_area: StrengthArea::Lower, ..work };
        let checked = FocusWeek { verified: &[PlayRecognition, LowerBody], ..week };
        FocusHistory::default()
            .settle_reassigned(&mut mirror, checked, upper_injury, leg, |area, _| {
                assert_eq!(area, StrengthArea::Lower);
                Ok(55.125)
            })
            .unwrap();
        assert!(mirror.get(PlayRecognition) < skills.get(PlayRecognition));
        assert_eq!(mirror.get(Strength), 55.0);
        assert_eq!(mirror.get(LowerBody), 55.125);
    }

    #[test]
    fn extra_lifting_uses_only_real_time_left_after_recovery() {
        let (week, window, work) = injured_edge();
        let mut history = FocusHistory::default();
        let mut skills = Attributes::filled(55.0);
        let room = ReleasedPractice::from_day(120, 90, 75);
        assert_eq!(room.minutes(), 30);
        assert_eq!(ReleasedPractice::from_day(90, 95, 10).minutes(), 0);
        assert_eq!(ReleasedPractice::from_day(120, 15, 20).minutes(), 20);
        let limits = InjuryWindow { available: 30, lift_capacity: 25, ..window };
        let more = Reassignment { lift_minutes: 25, ..work };
        let no = |_, _| panic!("unapproved minutes");
        let err = Err(WorkError::OverBudget);
        assert_eq!(history.settle_reassigned(&mut skills, week, limits, more, no), err);
        assert_eq!(
            history.settle_rescheduled(
                &mut skills,
                week,
                limits,
                more,
                Some(ReleasedPractice::from_day(120, 91, 75)),
                no
            ),
            err
        );
        assert_eq!(
            history.settle_rescheduled(
                &mut skills,
                week,
                InjuryWindow { available: 29, ..limits },
                more,
                Some(room),
                no
            ),
            err
        );
        assert_eq!(
            history.settle_rescheduled(
                &mut skills,
                week,
                limits,
                Reassignment { lift_minutes: 26, ..work },
                Some(room),
                no
            ),
            err
        );
        assert_eq!(
            history.settle_rescheduled(
                &mut skills,
                week,
                limits,
                Reassignment { film_minutes: 16, lift_minutes: 14, ..work },
                Some(room),
                no
            ),
            err
        );
        assert_eq!(
            history.settle_rescheduled(
                &mut skills,
                week,
                InjuryWindow { lift_capacity: 24, ..limits },
                more,
                Some(room),
                no
            ),
            Err(WorkError::Unavailable)
        );
        assert_eq!(
            history.settle_rescheduled(
                &mut skills,
                week,
                InjuryWindow { injured: None, ..limits },
                more,
                Some(room),
                no
            ),
            Err(WorkError::Unavailable)
        );
        assert_eq!(
            history.settle_rescheduled(
                &mut skills,
                week,
                limits,
                Reassignment { lift_area: StrengthArea::Lower, ..more },
                Some(room),
                no
            ),
            Err(WorkError::Unavailable)
        );
        assert_eq!(skills, Attributes::filled(55.0));
        assert_eq!(history, FocusHistory::default());
    }

    #[test]
    fn longer_lifting_cannot_create_a_second_film_or_field_payment() {
        let (week, window, work) = injured_edge();
        let mut history = FocusHistory::default();
        let mut skills = Attributes::filled(55.0);
        let mut usual = skills;
        FocusHistory::default().settle_reassigned(&mut usual, week, window, work, |_, _| Ok(55.05)).unwrap();
        let room = Some(ReleasedPractice::from_day(150, 90, 105));
        let more = Reassignment { lift_minutes: 55, ..work };
        let limits = InjuryWindow { available: 60, lift_capacity: 55, ..window };
        history
            .settle_rescheduled(&mut skills, week, limits, more, room, |area, mins| {
                assert_eq!((area, mins), (StrengthArea::Upper, 55));
                Ok(55.1)
            })
            .unwrap();
        assert_eq!(skills.get(PlayRecognition), usual.get(PlayRecognition));
        assert_eq!(skills.get(FinesseRush), 55.0);
        assert!(skills.get(Strength) > usual.get(Strength));
        let replay = history.settle_rescheduled(&mut skills, week, limits, more, room, |_, _| panic!("replay"));
        assert_eq!(replay, Err(WorkError::AlreadySettled));
        assert_eq!(history.settle(&mut skills, week), Err(WorkError::AlreadySettled));
    }

    #[test]
    fn partial_attendance_never_opens_the_full_day_allowance() {
        let (week, window, work) = injured_edge();
        let room = Some(ReleasedPractice::from_day(180, 90, 100));
        for fraction in [0.5, 1.0] {
            let partial = FocusWeek { first: FocusPoint { attended_fraction: fraction, ..week.first }, ..week };
            let mut skills = Attributes::filled(55.0);
            let result =
                FocusHistory::default()
                    .settle_rescheduled(&mut skills, partial, window, work, room, |_, _| panic!("partial attendance"));
            assert_eq!(result, Err(WorkError::OverBudget));
        }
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
