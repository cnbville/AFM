//! The same individual coaching period for a user roster and an AI roster.
//! The assigned drill supplies its subject. The completed schedule supplies
//! its duration. Ordinary practice carry never enters the focus budget.

#[cfg(test)]
mod tests;

use super::plan::{Contact, Gear, Kind, Period, Week};
use super::rules::{Book, check_week};
use super::work::Role;
use super::work::{ratio, share, week_load, week_work};
use super::{FAMILIES, Family};
use crate::attributes::{Attr, AttributeGroup};
use crate::development::Focus;
use crate::game::sim::InjuryKind;
use crate::open_learning::{FOCUS_MINUTES, FocusPoint, FocusWeek, WorkError, teachable};
use crate::open_learning::{InjuryWindow, Reassignment, ReleasedPractice, StrengthArea};
use crate::player::Player;

#[derive(Clone, Copy, Debug, Default)]
pub struct Instruction {
    field: f64,
    film: f64,
    individual: bool,
    stations: bool,
    ball: bool,
    routes: bool,
    paired: bool,
}

impl Instruction {
    /// A role can use a staff slot only if it actually has reps there.
    pub fn from_week(week: &Week, neutral: &Week, role: Role, camp: bool, minutes: (f64, f64)) -> Self {
        let mut a = Self::default();
        for p in week.days.iter().flat_map(|d| &d.periods) {
            if p.min == 0 || super::work::reps(p.who, role, camp) <= 0.0 {
                continue;
            }
            match p.kind {
                Kind::Individual | Kind::Young => a.individual = true,
                Kind::OneOnOnes => a.paired = true,
                Kind::BallSecurity => a.ball = true,
                Kind::KickStations => a.stations = true,
                Kind::OnAir if p.what != 1 => a.routes = true,
                _ => {}
            }
        }
        let fraction = |mental, n: f64| {
            if super::seat::staff_works(neutral, mental) { (n / FOCUS_MINUTES).clamp(0.0, 1.0) } else { 0.0 }
        };
        a.field = fraction(false, minutes.0);
        a.film = fraction(true, minutes.1);
        a
    }

    pub fn restricted(mut self, out: bool, away: bool) -> Self {
        if away {
            return Self::default();
        }
        if out {
            self.field = 0.0;
        }
        self
    }

    /// The original physical model reads the common period *before*
    /// Focus::minutes_on divides it. Classroom work must never fund it.
    /// A separately cleared replacement lift follows Makeup::additional.
    pub(super) fn field_minutes(self) -> f64 {
        self.field * FOCUS_MINUTES
    }

    pub(super) fn point(self, skill: Attr) -> FocusPoint {
        use Attr::*;
        let fraction = if !teachable(skill) {
            0.0
        } else if skill.profile().group == AttributeGroup::Mental {
            self.film
        } else if self.individual
            || self.stations && skill.category() == crate::attributes::Category::KickingAndSnapping
            || self.ball && skill == BallSecurity
            || self.routes && matches!(skill, RouteRunning | Catching | QuickRelease)
            || self.paired
                && matches!(
                    skill,
                    ManCoverage
                        | Press
                        | RouteRunning
                        | Release
                        | FinesseRush
                        | PowerRush
                        | PassBlocking
                        | HandUse
                        | BlockShedding
                )
        {
            self.field
        } else {
            0.0
        };
        FocusPoint { skill, attended_fraction: fraction }
    }
}

/// One day's usable time after treatment, coaches' hours and the week's rules.
/// This is shared by players with the same practice calendar and role.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RecoverySlot {
    day_offset: i32,
    ordinary: Instruction,
    released: ReleasedPractice,
    film_load: f64,
    lift: Option<(f64, f64)>, // additional load and change in the weight room work ratio
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Makeup {
    released: ReleasedPractice,
    injured: Option<StrengthArea>,
    missed: Attr,
    target: StrengthArea,
    lift: u8,
    pub load: f64,
    ratio_delta: f64,
}

pub(crate) fn recovery_slot(
    healthy: &Week,
    restricted: &Week,
    neutral: &Week,
    books: &[Book; 7],
    role: Role,
    camp: bool,
) -> Option<RecoverySlot> {
    let mins = |week, film| super::seat::focus_minutes(week, neutral, week, role, camp, film, None);
    let ordinary = Instruction::from_week(healthy, neutral, role, camp, (mins(healthy, false), mins(restricted, true)));
    if ordinary.field < 0.5 || ordinary.film <= 0.0 {
        return None;
    }
    let staff_lift = restricted.days.iter().zip(books).any(|(d, b)| {
        b.coaches
            && d.periods
                .iter()
                .any(|p| p.kind == Kind::WeightRoom && p.min > 0 && super::work::reps(p.who, role, camp) > 0.0)
    });
    let load = |week: &Week| week_load(week, role, camp).0;
    let mut fallback = None;
    for (i, d) in restricted.days.iter().enumerate() {
        if d.game || d.rest() || !books[i].coaches || !d.periods.iter().any(|p| p.kind == Kind::Recovery) {
            continue;
        }
        let original = &healthy.days[i];
        let released =
            ReleasedPractice::from_day(original.minutes(), d.minutes(), original.field().saturating_sub(d.field()));
        if released.minutes() < 15 {
            continue;
        }
        let mut next = restricted.clone();
        next.days[i].periods.push(Period::new(Kind::Film, 15, Gear::None, Contact::Air));
        if !check_week(books, &next).is_empty() {
            continue;
        }
        let film_load = load(&next) - load(restricted);
        let mut slot = RecoverySlot { day_offset: i as i32, ordinary, released, film_load, lift: None };
        fallback.get_or_insert(slot);
        if !staff_lift || released.minutes() < 30 {
            continue;
        }
        next.days[i].periods.push(Period::new(Kind::WeightRoom, 15, Gear::None, Contact::Air));
        if !check_week(books, &next).is_empty() {
            continue;
        }
        let reference = week_work(neutral, role, camp, 1.0);
        let strength = |w| ratio(&week_work(w, role, camp, 1.0), &reference)[Family::Strength as usize];
        let delta = strength(&next) - strength(restricted);
        if delta > 0.0 {
            slot.lift = Some((load(&next) - load(restricted), delta));
            return Some(slot);
        }
    }
    fallback
}

impl RecoverySlot {
    /// An injury ending earlier in the week cannot free a later practice.
    pub(crate) fn before_return(self, monday: crate::calendar::Date, back: crate::calendar::Date) -> bool {
        monday.add(self.day_offset) < back
    }

    pub(crate) fn plan(
        self,
        p: &Player,
        kind: Option<InjuryKind>,
        choice: u8,
        assigned: (Attr, Option<Attr>),
    ) -> Option<Makeup> {
        use InjuryKind::*;
        use StrengthArea::*;
        if !(1..=2).contains(&choice) || matches!(kind, Some(Concussion | Neck)) {
            return None;
        }
        let missed = std::iter::once(assigned.0).chain(assigned.1).find(|&a| {
            a.profile().group == AttributeGroup::Technical
                && self.ordinary.point(a).attended_fraction >= if assigned.1.is_some() { 1.0 } else { 0.5 }
        })?;
        let injured = match kind? {
            AnkleSprain | HighAnkleSprain | Hamstring | Knee | Acl | Foot | Groin | Calf | Hip | Quad | Achilles => {
                Some(Lower)
            }
            Shoulder | Hand => Some(Upper),
            _ => None,
        };
        let target = if injured == Some(Upper) { Lower } else { Upper };
        let lift = self.lift.filter(|_| choice == 2 && injured.is_some() && super::deferred(p, target.rating()));
        let (load, ratio_delta) = lift.unwrap_or((self.film_load, 0.0));
        Some(Makeup {
            released: self.released,
            injured,
            missed,
            target,
            load,
            ratio_delta,
            lift: if lift.is_some() { 15 } else { 0 },
        })
    }
}

impl Makeup {
    /// Amend only the selected physical rating. Keep the same keyed draw and
    /// the ordinary work already included in the original week's landing.
    pub(crate) fn additional(
        self,
        p: &Player,
        base: &[f64; FAMILIES],
        ratios: &[f64; FAMILIES],
        attend: f64,
    ) -> Option<(Attr, f64)> {
        if self.lift == 0 {
            return None;
        }
        let k = Family::Strength as usize;
        let mut revised = *ratios;
        revised[k] += self.ratio_delta;
        let mut gain = [0.0; FAMILIES];
        gain[k] = (share(base, &revised, attend)[k] - share(base, ratios, attend)[k]).max(0.0);
        super::prep::slow(&p.train, &mut gain);
        Some((self.target.rating(), gain[k]))
    }
}

/// A player without a manual plan still receives one explicit coaching
/// assignment. Never select a task by its distance from a hidden ceiling.
pub fn staff_drill(p: &Player) -> Attr {
    let mut choice = None;
    for a in Attr::ALL {
        let w = crate::positions::weight(p.position, a);
        if w < 0.04 || !teachable(a) {
            continue;
        }
        let score = 200.0 * w - p.attributes.get(a);
        if choice.is_none_or(|(_, best)| score > best) {
            choice = Some((a, score));
        }
    }
    choice.map_or(Attr::PlayRecognition, |(a, _)| a)
}

/// In open careers, use both slots for physical growth from snaps.
/// Standard careers keep their first-focus rule.
pub(crate) fn snap_focus(points: &[crate::craft::Point], minutes: f64, open: bool) -> Option<Focus> {
    let first = points.first()?.rating();
    if !open {
        return Some(Focus::new(first, minutes));
    }
    physical_focus(Some(Focus::two(first, points.get(1).map(|p| p.rating()), minutes)))
}

/// Physical development stays on its original path. A mixed plan
/// reserves the physical rating's share once.
pub fn physical_focus(plan: Option<Focus>) -> Option<Focus> {
    let plan = plan?;
    let mut physical = plan.attrs().filter(|&a| !teachable(a));
    let first = physical.next()?;
    let second = physical.next();
    Some(Focus::two(first, second, if second.is_some() { plan.minutes } else { plan.minutes_on(first) }))
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Receipt {
    pub id: u32,
    pub monday: i32,
    pub assignments: [(Option<Attr>, u8); 2],
    pub replacements: [(Option<Attr>, u8); 2],
}

pub fn given(p: &Player, monday: i32) -> bool {
    p.learning.is_some_and(|history| history.already_processed(monday))
}

/// Stage an immediate landing with the lesson, including any old physical
/// balance only once. The caller has already accounted for load and prep.
#[allow(clippy::too_many_arguments)]
pub(crate) fn land_week(
    p: &mut Player,
    monday: i32,
    staged: super::Train,
    base: &[f64; FAMILIES],
    mut shares: [f64; FAMILIES],
    focus: Option<Focus>,
    key: u64,
    assigned: (Attr, Option<Attr>),
    instruction: Instruction,
    makeup: Option<Makeup>,
    lift: Option<(Attr, f64)>,
) -> Result<(Receipt, f64), WorkError> {
    let before = p.overall();
    let old = (p.train, p.attributes, p.ceilings, p.learning);
    p.train = staged;
    p.learning.get_or_insert_default();
    for (s, due) in shares.iter_mut().zip(p.train.due) {
        *s += f64::from(due) / 2000.0;
    }
    p.train.due = [0; FAMILIES];
    let done = std::array::from_fn(|f| p.train.landed(Family::ALL[f]) - shares[f]);
    super::land_adjusted(p, &shares, &done, physical_focus(focus), key, lift);
    match apply(p, monday, base, assigned, instruction, makeup) {
        Ok(receipt) => Ok((receipt, p.overall() - before)),
        Err(error) => {
            (p.train, p.attributes, p.ceilings, p.learning) = old;
            Err(error)
        }
    }
}

/// Use the calendar's new share, before any unlanded physical work.
/// Both sides of a mixed plan keep their own attendance, including zero.
pub(crate) fn apply(
    p: &mut Player,
    monday: i32,
    base: &[f64; FAMILIES],
    assigned: (Attr, Option<Attr>),
    instruction: Instruction,
    makeup: Option<Makeup>,
) -> Result<Receipt, WorkError> {
    let mut history = p.learning.unwrap_or_default();
    let source = if p.position.is_specialist() { Family::Kicking } else { Family::Technique };
    let first = instruction.point(assigned.0);
    let second = assigned.1.filter(|&a| a != first.skill).map(|a| instruction.point(a));
    let mut evidence = [first.skill; 4];
    let mut count = 0;
    let mut assignments = [(None, 0); 2];
    let reserved = if second.is_some() { FOCUS_MINUTES / 2.0 } else { FOCUS_MINUTES };
    for (i, point) in std::iter::once(first).chain(second).enumerate() {
        // Protected ratings can occupy a real coaching slot. Report its
        // attended time without spending any teachable credit on it.
        let attendance = if teachable(point.skill) { point.attended_fraction } else { instruction.field };
        let minutes = (reserved * attendance).round() as u8;
        assignments[i] = (Some(point.skill), minutes);
        if point.attended_fraction > 0.0 {
            evidence[count] = point.skill;
            count += 1;
        }
    }
    let mut replacements = [(None, 0); 2];
    if let Some(m) = makeup {
        evidence[count] = Attr::PlayRecognition;
        count += 1;
        replacements[0] = (Some(Attr::PlayRecognition), 15);
        if m.lift > 0 {
            evidence[count] = m.target.rating();
            count += 1;
            replacements[1] = (Some(m.target.rating()), m.lift);
        }
    }
    let lesson =
        FocusWeek { monday, covered_share: base[source as usize], first, second, verified: &evidence[..count] };
    if let Some(m) = makeup {
        let window =
            InjuryWindow { injured: m.injured, available: 15 + m.lift, film_capacity: 15, lift_capacity: m.lift };
        let work = Reassignment {
            missed_field_skill: m.missed,
            film_skill: Attr::PlayRecognition,
            film_minutes: 15,
            lift_area: m.target,
            lift_minutes: m.lift,
        };
        let strength = p.attributes.get(m.target.rating());
        history.settle_rescheduled(&mut p.attributes, lesson, window, work, Some(m.released), |_, _| Ok(strength))?;
    } else {
        history.settle(&mut p.attributes, lesson)?;
    }
    p.learning = Some(history);
    Ok(Receipt { id: p.id, monday, assignments, replacements })
}
