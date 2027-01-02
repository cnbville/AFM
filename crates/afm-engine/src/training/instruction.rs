//! What a week teaches a player in an open career, the same for a user
//! roster and an AI roster: the everyday work on every skill his job uses
//! (`everyday_work`), what fades meanwhile, and the individual coaching
//! period. The assigned drill supplies that period's subject and the
//! completed schedule its duration. Ordinary practice carry never enters
//! the focus budget.

#[cfg(test)]
mod tests;

use super::jobs::{Lesson, Log, SAME, Second, Uses};
use super::plan::{Contact, Gear, Kind, Period, Week};
use super::rules::{Book, check_week};
use super::seat::Place;
use super::work::Role;
use super::work::{ratio, share, week_load, week_work};
use super::{FAMILIES, Family, family_of, hours, lived};
use crate::attributes::{ATTRIBUTE_COUNT, Attr, AttributeGroup, Attributes};
use crate::carry::Carried;
use crate::development::{Focus, GrowthCtx};
use crate::game::sim::InjuryKind;
use crate::open_learning::{
    FOCUS_MINUTES, FocusPoint, FocusWeek, USUAL_PRO, WorkError, drilled, everyday, everyday_year, fresh_pay, pace_at,
    ripens, set_apart, stakes, taught_at, teachable, year_pay,
};
use crate::open_learning::{InjuryWindow, Reassignment, ReleasedPractice, StrengthArea};
use crate::player::{Level, Player};
use crate::positions::{POSITION_COUNT, Position};
use crate::roots::Past;
use crate::same::Same;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Default)]
pub struct Instruction {
    field: f64,
    film: f64,
    individual: bool,
    stations: bool,
    ball: bool,
    routes: bool,
    paired: bool,
    /// His staff chose the drill, not you or his own plan. It moves on by
    /// itself, so it is always a little fresh and pays what it usually does
    /// (`usual_drill`).
    staff: bool,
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
        let fraction = |place, n: f64| {
            if super::seat::staff_works(neutral, place) { (n / FOCUS_MINUTES).clamp(0.0, 1.0) } else { 0.0 }
        };
        a.field = fraction(Place::Field, minutes.0);
        a.film = fraction(Place::Film, minutes.1);
        a
    }

    /// The drill is his staff's own pick.
    pub fn by_staff(mut self, staff: bool) -> Self {
        self.staff = staff;
        self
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

    /// The common period *before* Focus::minutes_on divides it. The body's
    /// minutes are the strength staff's (`seat::Place`), never these.
    pub(super) fn field_minutes(self) -> f64 {
        self.field * FOCUS_MINUTES
    }

    pub(super) fn point(self, skill: Attr) -> FocusPoint {
        use Attr::*;
        let fraction = if !drilled(skill) {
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
    /// The drill he misses, whose minutes the extra film takes. None when
    /// his own period was no football drill: his film was all his already,
    /// and only the practice he misses is free, for the weight room.
    missed: Option<Attr>,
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
    let mins = |week, place| super::seat::focus_minutes(week, neutral, week, role, camp, place, None);
    let minutes = (mins(healthy, Place::Field), mins(restricted, Place::Film));
    let ordinary = Instruction::from_week(healthy, neutral, role, camp, minutes);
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
        });
        let injured = match kind? {
            AnkleSprain | HighAnkleSprain | Hamstring | Knee | Acl | Foot | Groin | Calf | Hip | Quad | Achilles => {
                Some(Lower)
            }
            Shoulder | Hand => Some(Upper),
            _ => None,
        };
        let target = if injured == Some(Upper) { Lower } else { Upper };
        // His injury decides what he can lift, never his position or the
        // drill of the week.
        let lift = self.lift.filter(|_| choice == 2 && injured.is_some() && super::grows(p, target.rating()));
        if missed.is_none() && lift.is_none() {
            return None;
        }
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

/// The skills a staff drills at each spot, with what a point of each counts
/// there.
static DRILLS: LazyLock<[Vec<(Attr, f64)>; POSITION_COUNT]> = LazyLock::new(|| {
    Position::ALL.map(|pos| {
        let counts = |a| (a, crate::positions::weight(pos, a).max(BESIDE));
        Attr::ALL.into_iter().filter(|&a| crate::open_learning::taught_at(pos, a)).map(counts).collect()
    })
});

/// What a skill his games ask of him beside his rating counts in it: a
/// passer's running, a receiver's blocking (proposed, not confirmed).
const BESIDE: f64 = 0.015;

/// How far what he does decides his drills: a skill he uses twice as often as
/// the usual man gets four times the weeks, one he uses half as often a fifth
/// of them (`Uses` to this power; proposed, not confirmed).
const ROLE: i32 = 3;

/// How many rating points a skill is behind another when it gets nearly three
/// times the weeks (e), all else the same: his staff sharpens what it plays
/// him for, and works a little sooner on what lags (proposed, not confirmed).
const BEHIND: f64 = 40.0;

/// How a staff splits a man's own period over the weeks when he has no focus:
/// the skills of his job with their share of the weeks. The more a skill
/// counts at his spot, the more his staff's system and his own plays ask it
/// of him and the further it lags, the more often it comes up. Never by its
/// distance from a hidden ceiling.
pub fn drills(pos: Position, ratings: &Attributes, uses: &Uses) -> impl Iterator<Item = (Attr, f64)> {
    let skills = &DRILLS[pos.index()];
    let mut share = [0.0; ATTRIBUTE_COUNT];
    for (to, &(a, counts)) in share.iter_mut().zip(skills) {
        *to = counts * uses.of(a).same_powi(ROLE) * (-ratings.get(a) / BEHIND).same_exp();
    }
    let all: f64 = share[..skills.len()].iter().sum();
    skills.iter().zip(share).map(move |(&(a, _), x)| (a, if all > 0.0 { x / all } else { 0.0 }))
}

/// What a year of his staff's drills pays the usual man of a level and spot
/// against `FOCUS_YEAR`, a fresh drill at `fresh_pay`: the more skills share
/// the weeks, the fresher each stays (`open_learning::year_pay`). His
/// staff's drills are read against it, so the usual man learns what he did
/// before a drill could go stale and no level moves, and a man drilled on
/// little else than one skill learns a bit less of it than one who mixes.
fn usual_drill(level: Level, pos: Position) -> f64 {
    static USUAL: LazyLock<[[f64; POSITION_COUNT]; 5]> = LazyLock::new(|| {
        [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL].map(|level| {
            Position::ALL.map(|pos| {
                let mut ratings = Attributes::default();
                for a in Attr::ALL {
                    ratings.set(a, crate::game::synthetic::typical_starter(level, pos, a));
                }
                drills(pos, &ratings, &Uses::default()).map(|(_, part)| part * year_pay(level, part)).sum()
            })
        })
    });
    USUAL[level as usize][pos.index()]
}

/// What a skill gets in a year of his staff's drills that gives it this part
/// of the weeks, in whole focuses: `drills`, with how stale it goes.
pub(crate) fn drilled_year(level: Level, pos: Position, part: f64) -> f64 {
    part * year_pay(level, part) / usual_drill(level, pos)
}

/// What his position coach drills with him in the week of `monday`, when he
/// has no plan of his own: his drills in turn, each as often as its share.
/// The golden ratio deals them out evenly, so there is no luck in it.
pub fn staff_drill(p: &Player, monday: i32) -> Attr {
    const TURN: f64 = 0.618_033_988_749_895;
    let at = (f64::from(monday.div_euclid(7)) * TURN + f64::from(p.id % 1009) * TURN * TURN).fract();
    let mut up_to = 0.0;
    let mut pick = Attr::PlayRecognition;
    for (a, share) in drills(p.position, &p.attributes, &Uses::read(p)) {
        if share > 0.0 {
            pick = a;
        }
        up_to += share;
        if at < up_to {
            break;
        }
    }
    pick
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
    match second {
        Some(_) => Some(plan),
        None => Some(Focus::new(first, plan.minutes_on(first))),
    }
}

/// A week of everyday work as he lived it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Days {
    /// The part of each family's year that went by.
    pub passed: [f64; FAMILIES],
    /// The part of its work he did.
    pub worked: [f64; FAMILIES],
    /// What his own hours are worth (`hours::worth`).
    pub own: f64,
    /// What stands around him, for the ratings no drill moves (`lived`).
    pub around: lived::Around,
    /// What his practice snaps teach by who was across from him (`across`):
    /// 1 for the usual week.
    pub across: f64,
}

/// What a man learns who is hurt or held off the field: the meetings and
/// the film room, as far as his week keeps him in them, and nothing else.
pub(crate) fn classroom(passed: &[f64; FAMILIES], ratios: &[f64; FAMILIES], attend: f64) -> [f64; FAMILIES] {
    let mut worked = [0.0; FAMILIES];
    let k = Family::Mental as usize;
    worked[k] = passed[k] * ratios[k].min(1.0) * attend;
    worked
}

/// Everyday work teaches every skill his job uses, and the same days take
/// what time takes from each, worked on or not. What no drill teaches comes
/// from what he goes through (`lived`). `age` is his age now.
fn everyday_work(p: &mut Player, g: &GrowthCtx, age: u32, days: &Days) {
    let past = p.learning.unwrap_or_default().past();
    if let Some((job, _)) = crate::new_job::learning(p, g.level, age) {
        job.learns(&mut p.attributes, days.worked[Family::Technique as usize]);
    }
    let uses = Uses::read(p);
    let carried = Carried::read(&p.attributes, p.position, f64::from(age), &uses);
    for a in Attr::ALL {
        skill_week((p.position, past), &mut p.attributes, a, uses.lesson(a), &carried, g, age, days, 0.0);
    }
    second_spots(p, g, age, days);
    lived::week(p, g, age, days);
}

/// The same days at a spot he plays on the other side of the ball, as much
/// of them as he plays there: what only that spot teaches (`jobs::Second`).
fn second_spots(p: &mut Player, g: &GrowthCtx, age: u32, days: &Days) {
    for there in Second::read(p) {
        let year = everyday_year(there.pos) * g.learning(age) * hours::pays(days.own, age, g.level);
        let carried = Carried::read(&p.attributes, there.pos, f64::from(age), there.uses());
        for (a, lesson) in there.lessons(p.position) {
            let f = family_of(a) as usize;
            let units = year * ripens(a, age) * g.snaps(a) * days.worked[f] * lesson.practice * carried.lands(a);
            p.attributes.set(a, everyday(p.attributes.get(a), units, days.passed[f] * there.practice()));
        }
    }
}

/// The same days for one skill of a man at `pos` with his `past`, a late
/// starter catching up as he works; `lesson` is what the skill gets of his
/// work (`jobs::Uses`), `carried` how it lands on what he brings and `games`
/// what the snaps he played add, as a part of the year
/// (`training::reps_land`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn skill_week(
    (pos, past): (Position, Past),
    ratings: &mut Attributes,
    a: Attr,
    lesson: Lesson,
    carried: &Carried,
    g: &GrowthCtx,
    age: u32,
    days: &Days,
    games: f64,
) {
    let f = family_of(a) as usize;
    if (days.passed[f] > 0.0 || games > 0.0) && taught_at(pos, a) {
        let year = everyday_year(pos) * g.learning(age) * ripens(a, age) * g.snaps(a);
        let usual = everyday_year(pos) * pace_at(age, g.level, g.spot) * g.staff() * ripens(a, age);
        // The usual man's work over the same days under his coaches: what he
        // does beside it counts for more in the NFL (`stakes`).
        let usual = usual * USUAL_PRO * days.passed[f];
        // Who is across changes what his plays teach, not the drills his
        // whole room does together.
        let plays = SAME + (lesson.practice - SAME) * days.across;
        let own = hours::pays(days.own, age, g.level);
        let practice = set_apart(year * days.worked[f] * own, usual, g.level) * plays;
        let games = year * stakes(g.level) * games * lesson.games;
        let units = (practice + games) * carried.lands(a) + past.catches_up(age) * days.worked[f];
        ratings.set(a, everyday(ratings.get(a), units, days.passed[f]));
    }
}

/// A part of a year no calendar plays (`rest` of each family's), as a usual
/// one goes: everyday work, his own hours, and his focus or his staff's
/// drill.
pub(crate) fn usual_work(p: &mut Player, g: &GrowthCtx, age: u32, rest: &[f64; FAMILIES], plan: Option<Focus>) {
    let own = hours::usual_worth(&p.personality, g.level);
    everyday_work(p, g, age, &Days { passed: *rest, worked: *rest, own, around: Default::default(), across: 1.0 });
    let share = rest[lesson_family(p) as usize].clamp(0.0, 1.0);
    let year = crate::open_learning::FOCUS_YEAR * g.learning(age) * hours::pays(own, age, g.level) * share;
    let (now, uses) = (p.attributes, Uses::read(p));
    let carried = Carried::read(&now, p.position, f64::from(age), &uses);
    let mut give = |a: Attr, part: f64| p.attributes.set(a, everyday(now.get(a), year * part * carried.lands(a), 0.0));
    match plan {
        Some(plan) => {
            for a in plan.attrs().filter(|&a| drilled(a)) {
                // A drill of his own goes stale over the year.
                let part = (plan.minutes_on(a) / FOCUS_MINUTES).clamp(0.0, 1.0);
                give(a, part * year_pay(g.level, part));
            }
        }
        None => {
            let pos = p.position;
            drills(pos, &now, &uses).for_each(|(a, part)| give(a, drilled_year(g.level, pos, part)));
        }
    }
}

/// The year his individual period is counted against.
pub(crate) fn lesson_family(p: &Player) -> Family {
    if p.position.is_specialist() { Family::Kicking } else { Family::Technique }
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
    days: &Days,
    mut shares: [f64; FAMILIES],
    focus: Option<Focus>,
    key: u64,
    assigned: (Attr, Option<Attr>),
    instruction: Instruction,
    makeup: Option<Makeup>,
    lifts: &[(Attr, f64)],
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
    super::land_adjusted(p, &shares, &done, physical_focus(focus), key, lifts);
    match apply(p, monday, days, assigned, instruction, makeup) {
        Ok(receipt) => Ok((receipt, p.overall() - before)),
        Err(error) => {
            (p.train, p.attributes, p.ceilings, p.learning) = old;
            Err(error)
        }
    }
}

/// His lesson, then the week's everyday work and fading, once a Monday. Use
/// the calendar's new share, before any unlanded physical work. Both sides
/// of a mixed plan keep their own attendance, including zero.
pub(crate) fn apply(
    p: &mut Player,
    monday: i32,
    days: &Days,
    assigned: (Attr, Option<Attr>),
    instruction: Instruction,
    makeup: Option<Makeup>,
) -> Result<Receipt, WorkError> {
    let mut history = p.learning.unwrap_or_default();
    let passed = days.passed[lesson_family(p) as usize];
    let g = p.train.ctx(p, None, None);
    let age = p.train.age_now();
    let first = instruction.point(assigned.0);
    let second = assigned.1.filter(|&a| a != first.skill).map(|a| instruction.point(a));
    let mut evidence = [first.skill; 4];
    let mut count = 0;
    let mut assignments = [(None, 0); 2];
    let reserved = if second.is_some() { FOCUS_MINUTES / 2.0 } else { FOCUS_MINUTES };
    for (i, point) in std::iter::once(first).chain(second).enumerate() {
        // Protected ratings can occupy a real coaching slot. Report its
        // attended time without spending any teachable credit on it.
        let attendance = if drilled(point.skill) { point.attended_fraction } else { instruction.field };
        let minutes = (reserved * attendance).round() as u8;
        assignments[i] = (Some(point.skill), minutes);
        if point.attended_fraction > 0.0 {
            evidence[count] = point.skill;
            count += 1;
        }
    }
    let mut replacements = [(None, 0); 2];
    if let Some(m) = makeup {
        if m.missed.is_some() {
            evidence[count] = Attr::PlayRecognition;
            count += 1;
            replacements[0] = (Some(Attr::PlayRecognition), 15);
        }
        if m.lift > 0 {
            evidence[count] = m.target.rating();
            count += 1;
            replacements[1] = (Some(m.target.rating()), m.lift);
        }
    }
    let learning = g.learning(age) * hours::pays(days.own, age, g.level);
    let usual = if instruction.staff { usual_drill(g.level, p.position) } else { 1.0 };
    let fresh = fresh_pay(g.level) / usual;
    let verified = &evidence[..count];
    let carried = &Carried::read(&p.attributes, p.position, f64::from(age), &Uses::read(p));
    let lesson = FocusWeek { monday, covered_share: passed, learning, fresh, first, second, verified, carried };
    if let Some((m, missed_field_skill)) = makeup.and_then(|m| Some((m, m.missed?))) {
        let window =
            InjuryWindow { injured: m.injured, available: 15 + m.lift, film_capacity: 15, lift_capacity: m.lift };
        let work = Reassignment {
            missed_field_skill,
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
    history.keep_own(days.own);
    p.learning = Some(history);
    everyday_work(p, &g, age, days);
    Log::week(&mut p.jobs);
    // The week also gives back its share of a slump, whether he practiced
    // or not: the time does it, not the lesson.
    if p.slump.as_mut().is_some_and(|s| s.recover(&mut p.attributes, passed)) {
        p.slump = None;
    }
    Ok(Receipt { id: p.id, monday, assignments, replacements })
}
