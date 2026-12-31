//! The saved career's attended practice priorities and one weekly payment.
//! The training code supplies actual instruction and protects physical growth.
//! No player ceiling or career forecast prices a football lesson.

use crate::attributes::{ATTRIBUTE_COUNT, Attr, AttributeGroup, Attributes, MIN_RATING, RATING_BOUND};
use crate::player::Level;
use crate::positions::{POSITION_COUNT, Position, weight};
use crate::roots::Past;
use crate::same::Same;
use std::num::NonZeroU16;

/// The ratings with no ceiling of their own in an open career.
pub fn teachable(a: Attr) -> bool {
    a.profile().group != AttributeGroup::Physical && !matches!(a, Attr::ArmStrength | Attr::KickPower | Attr::PuntPower)
}

/// The six that no drill moves: what he goes through does (Cain,
/// 2026-12-24, topic 4; `training::lived`).
pub fn lived(a: Attr) -> bool {
    use Attr::*;
    matches!(a, Composure | Toughness | Discipline | Motor | Competitiveness | Physicality)
}

/// The skills a coach can drill, and the only ones a focus can go on.
pub fn drilled(a: Attr) -> bool {
    teachable(a) && !lived(a)
}

/// What a spot's games ask of a man beside what his rating counts there
/// (`data/value/inputs.csv`): a receiver blocks on every run and screen and
/// fights off hands on every release, and a passer or a tight end has to run
/// with the ball too.
const BESIDES: [(Position, &[Attr]); 3] = [
    (Position::QB, &[Attr::BallCarrierVision, Attr::LegDrive]),
    (Position::WR, &[Attr::RunBlocking, Attr::HandUse, Attr::LegDrive]),
    (Position::TE, &[Attr::Elusiveness]),
];

/// The skills everyday work teaches at a spot: every one his job uses.
pub fn taught_at(pos: Position, a: Attr) -> bool {
    let besides = || BESIDES.iter().any(|(spot, skills)| *spot == pos && skills.contains(&a));
    drilled(a) && (weight(pos, a) > 0.0 || besides())
}

// What a year teaches (Cain, 2026-12-24, topics 1 and 2). Everyday work
// teaches every skill his job uses at a standard career's average pace, one
// focus takes a skill from 45 to about 70 in four college years, and what
// nobody works on fades. Two players grow apart by their coaches, their
// playing time and the hours they put in on their own (`training::hours`),
// never by dice. All of it is counted in points of work: one buys a rating
// point up to 70, less above it (`cost`). The sizes come from three national
// classes of 250,000 beside the standard ones (`open_class`): every age
// gains what it does there, and as many become stars.

/// One focus's year with every session attended, for a college man of 20
/// with typical coaches and hours of his own.
pub const FOCUS_YEAR: f64 = 4.6;
/// What practice, meetings and film teach the same man in a year, in every
/// skill his job uses. The snaps he starts add about a quarter to it.
pub const EVERYDAY_YEAR: f64 = 4.75;
/// What a spot's everyday year adds to `EVERYDAY_YEAR`, by
/// `Position::index`. A job is made of few skills or many, and each skill
/// already good costs more to raise, so the same work would leave tight ends
/// and corners behind and send kickers and long snappers ahead. Each spot's
/// work is set to where a year adds what it does in a standard career: a
/// world's three seasons under both rules (`open_check`) and two classes of
/// 250,000 (`open_class`). Proposed, not confirmed.
const SPOT_YEAR: [f64; POSITION_COUNT] =
    [0.28, -0.13, 0.09, 0.35, 0.05, -0.13, 0.4, 0.12, 0.28, 0.4, 0.31, -0.55, -1.2, -0.6];

/// What practice, meetings and film teach in a year at a spot
/// (`EVERYDAY_YEAR`).
pub(crate) fn everyday_year(pos: Position, a: Attr) -> f64 {
    (EVERYDAY_YEAR + SPOT_YEAR[pos.index()] + skill_year(pos, a)).max(0.0)
}

/// Trial only (`SNAPS=1`): a man's snaps beside a full season at his own
/// job. The best back of an NFL team plays 64 of 100 snaps and its best
/// tackle 68, a safety 98 (nflverse 2016-2025), so one thousand snaps for
/// everybody read a whole season of a back's work as half of one.
pub(crate) fn own_job(pos: Position) -> f64 {
    use Position::*;
    if crate::tune::get("SNAPS", 0.0) == 0.0 {
        return 1.0;
    }
    0.86 / match pos {
        QB => 0.97,
        RB => 0.64,
        WR => 0.88,
        TE => 0.75,
        OT => 0.99,
        IOL => 1.0,
        EDGE => 0.70,
        DT => 0.68,
        LB => 0.96,
        CB => 0.97,
        S => 0.98,
        K | P | LS => 0.86,
    }
}

/// Trial only: what a year of everyday work gives one skill of a spot over
/// the spot's others (`AFM_SKILL_YEAR`: a file of `pos,skill,units` lines, or
/// `SKILL=1` in `AFM_TUNE` for the repo's trial file).
fn skill_year(pos: Position, a: Attr) -> f64 {
    static OFF: std::sync::LazyLock<Vec<[f64; ATTRIBUTE_COUNT]>> = std::sync::LazyLock::new(|| {
        let mut t = vec![[0.0; ATTRIBUTE_COUNT]; POSITION_COUNT];
        let size = crate::tune::get("SKILL", 0.0);
        let rows = match std::env::var("AFM_SKILL_YEAR").ok().filter(|f| !f.is_empty()) {
            Some(f) => std::fs::read_to_string(f).expect("AFM_SKILL_YEAR"),
            None if size > 0.0 => include_str!("../data/trial_skill_year.csv").to_string(),
            None => return t,
        };
        let size = if size > 0.0 { size } else { 1.0 };
        for line in rows.lines().filter(|l| !l.is_empty()) {
            let c: Vec<&str> = line.split(',').collect();
            let pos = Position::ALL.iter().position(|p| p.name() == c[0]).expect("a position");
            let a = Attr::ALL.iter().find(|a| a.key() == c[1]).expect("a skill");
            t[pos][a.index()] = size * c[2].parse::<f64>().expect("a number");
        }
        t
    });
    OFF[pos.index()][a.index()]
}

/// What a skill loses in a year when nobody works on it. The last points
/// took the most work, so they are the slowest to go.
pub const FADE_YEAR: f64 = 2.5;
/// How much more the best staffs of a level teach than its typical one, and
/// how much less the worst.
const COACHES: f64 = 0.2;

/// How fast a college man learns from 19 to 30 on, against one of 20. Read
/// where `SPOT_YEAR` was and on a world played twelve seasons on under both
/// rules. A year adds a little less than in a standard career, most of it
/// from 22 on: colleges sign and clubs draft men who are further along,
/// since nobody pays for a hidden ceiling here. Proposed, not confirmed.
const PACE: [f64; 12] = [1.06, 1.01, 0.89, 0.78, 0.69, 0.65, 0.62, 0.58, 0.53, 0.51, 0.47, 0.44];

/// How fast he learns at his age and level, the same for everybody: full
/// speed through 19, falling fastest from 20 to 24, half of it from 28. A
/// high school's practices are shorter than a college's. The college levels
/// are about even, since each one's coaches count against its own usual
/// staff (`teaching`) and each man's own hours against its usual man's
/// (`training::hours::usual`), and the pros have few practices in pads but
/// nothing else to do. Read on a full-size world played twelve seasons on
/// under both rules, the first three of them on three worlds: every level
/// stays where a standard career's does, once everyone in it grew up this
/// way too.
pub fn pace(age: u32, level: Level) -> f64 {
    let level = match level {
        Level::HS => 0.835,
        Level::FBS => 1.12,
        Level::FCS => 1.07,
        Level::SmallCollege => 1.03,
        Level::NFL => 1.02,
    };
    let at = (age.clamp(19, 30) - 19) as usize;
    PACE[at] * level
}

/// How much more of a pro's learning comes before 24 and a half and less
/// after it at a spot, on top of `PACE`: at 0.30 a man of 21 learns 30 in
/// 100 more than there and one of 28 or older 30 in 100 less. Every spot
/// left out ages like the real one without it (Cain, 2026-12-30: "agreed",
/// each spot its own yes; `docs/trials/gen2-fine-tuning-2.md`). Sized
/// together with `development::OPEN_LATER_YEARS` by the snaps men of 31 and
/// older play, in 100 at their spot:
///
/// | | real | before | with both |
/// | tackle | 15.3 | 27.1 | 14.7 |
/// | guard and center | 13.8 | 22.3 | 14.3 |
/// | tight end | 13.4 | 15.4 | 12.2 |
/// | corner | 7.2 | 11.1 | 8.4 |
const PRO_TILT: [(Position, f64); 4] =
    [(Position::OT, 0.30), (Position::IOL, 0.15), (Position::TE, 0.15), (Position::CB, 0.25)];

/// How fast he learns at his age, level and spot: `pace`, and in the NFL the
/// spot's own years (`PRO_TILT`).
pub(crate) fn pace_at(age: u32, level: Level, pos: Position) -> f64 {
    let tilt = PRO_TILT.iter().find(|(p, _)| *p == pos && level == Level::NFL).map_or(0.0, |x| x.1);
    pace(age, level) * (1.0 + tilt * (24.5 - f64::from(age.clamp(21, 28))) / 3.5)
}

/// Reading the game keeps coming to a man for years after his hands and
/// feet have it, so a quarterback is at his best around 30 and a runner
/// years before: what everyday work teaches a grown man of each skill
/// against the usual one, from how long a standard career lets it grow
/// (`AttributeProfile::growth_window`).
const RIPENS: f64 = 0.2;

/// How much later than the usual skill's its years come, -1 to 1.
pub(crate) fn ripe_late(a: Attr) -> f64 {
    RIPENS * (a.profile().growth_window.1 - 26.0) / 4.0
}

/// How far that shows at an age: not at all through 20, in full from 28.
pub(crate) fn ripe_at(age: u32) -> f64 {
    ((f64::from(age) - 20.0) / 8.0).clamp(0.0, 1.0)
}

/// What everyday work teaches of a skill at his age beside the usual one.
pub(crate) fn ripens(a: Attr, age: u32) -> f64 {
    1.0 + ripe_late(a) * ripe_at(age)
}

/// What his coaches are worth against the typical staff of his level: 1.2
/// from the best, 0.8 from the worst. `boost` is the standard career's
/// growth rate for the same coaches (`GrowthCtx::coaching_boost`), which
/// runs far closer together (sizes read on two worlds' players: the median
/// and the best 2.5% at each level). A Division III staff is measured
/// against its own kind, not against all of college football, which read
/// the small colleges' men as poorly coached.
pub(crate) fn teaching(boost: f64, level: Level) -> f64 {
    let (typical, best) = match level {
        Level::HS => (1.01, 1.137),
        Level::FBS => (1.125, 1.21),
        Level::FCS => (1.09, 1.175),
        Level::SmallCollege => (1.07, 1.145),
        Level::NFL => (1.16, 1.216),
    };
    1.0 + COACHES * ((boost - typical) / (best - typical)).clamp(-1.25, 1.25)
}

/// How many times over what sets a pro apart from the usual pro counts: his
/// snaps, his own hours and his mood (Cain 2026-12-26: "Yes, for pros
/// only"). A season of starting or a summer of work moves a real pro two to
/// three points a year either way; at 1 it moved him under one, the draft's
/// order held for good and an undrafted man never passed the men picked
/// ahead of him. What his coaches are worth stays as it is: they are the
/// same for everybody they teach. Settled on eight worlds of twelve seasons
/// (`docs/trials/undrafted-breakouts.md`). Proposed, not confirmed.
const STAKES: f64 = 3.5;

/// What the usual pro's work comes to beside a rotation man's with every
/// other part at 1, so that the league learns as much as before.
pub(crate) const USUAL_PRO: f64 = 1.05;

/// `STAKES` in the NFL, 1 everywhere else.
pub(crate) fn stakes(level: Level) -> f64 {
    if level == Level::NFL { STAKES } else { 1.0 }
}

/// A pro's everyday work once what sets him apart counts `stakes` times:
/// `units` his own, `usual` what the usual man's come to over the same days
/// under the same coaches. At worst he learns nothing.
pub(crate) fn set_apart(units: f64, usual: f64, level: Level) -> f64 {
    let s = stakes(level);
    if s == 1.0 { units } else { (s * units - (s - 1.0) * usual).max(0.0) }
}

/// Everyday work on a skill (`units`), and what the same part of the year
/// (`year_share`) takes from it.
pub(crate) fn everyday(old: f64, units: f64, year_share: f64) -> f64 {
    let net = units - FADE_YEAR * year_share;
    if net == 0.0 { old } else { reached(cost(old) + net).max(MIN_RATING) }
}

/// The price of one shared annual focus pool. The caller provides the
/// calendar share before carry. For a mixed plan, price the pool at full
/// attendance first. Apply attendance only to each reserved portion. Never
/// sum family budgets.
pub fn focus_budget(week_share: f64, attended_fraction: f64) -> Result<f64, WorkError> {
    if !(0.0..=1.0).contains(&week_share) || !(0.0..=1.0).contains(&attended_fraction) {
        return Err(WorkError::BadBudget);
    }
    Ok(FOCUS_YEAR * week_share * attended_fraction)
}

// The same drill pays less and less (Cain's D05). Each week his drill pays
// `fresh_pay / (1 + count / STALE)`, where his count for a skill is the weeks
// he lately gave it: every week takes an eighth off it and adds the part of
// the period he spent on it. So a drill he left for two months is close to
// new, and two drills side by side stay fresher than one. Hitters who mixed
// their extra practice got twice as much better as those who saw one pitch
// (Hall, Domingues and Cavazos, 1994); later reviews find less, so it is
// smaller than his coaches, his hours or his snaps. Proposed, not confirmed.

/// The count at which a drill pays half of what it does fresh.
const STALE: f64 = 16.0;
/// The weeks it takes a count to fall to about a third.
const FORGETS: f64 = 8.0;
/// What a drill pays that is as good as new.
pub const AS_NEW: f64 = 0.95;
/// Where his position coach says it has gone stale: about 16 weeks in a row
/// of nothing else (`training::seat`).
pub const GONE_STALE: f64 = 0.685;
/// How many skills he keeps a count for: his staff drills a handful in turn.
const DRILLS_KEPT: usize = 8;

/// What a drill he never did pays against `FOCUS_YEAR`. Each level's calendar
/// leaves its own gaps in the drill, so each has its own size, all set to
/// what Cain agreed: one focus for four years pays what it always did.
pub(crate) fn fresh_pay(level: Level) -> f64 {
    match level {
        Level::HS => 1.265,
        Level::FBS | Level::FCS | Level::SmallCollege => 1.206,
        Level::NFL => 1.275,
    }
}

/// What a focus that takes this part of the period pays over a whole year of
/// the level's calendar, against one that takes all of it.
pub(crate) fn year_pay(level: Level, part: f64) -> f64 {
    let fresh = fresh_pay(level);
    fresh / (1.0 + (fresh - 1.0) * part.clamp(0.0, 1.0))
}

const KNEE: f64 = 70.0;
const SCALE: f64 = 30.0;

/// The work a rating took: a point each up to 70, then more for every one:
/// two at 90, two and a half at 98. The last steps to the top are what tells
/// a star from a good starter, so they are as rare as in a standard career.
fn cost(rating: f64) -> f64 {
    rating.min(KNEE) + SCALE * ((rating - KNEE).max(0.0) / SCALE).same_exp_m1()
}

/// The rating that much work reaches. Round only at storage.
fn reached(work: f64) -> f64 {
    (work.min(KNEE) + SCALE * ((work - KNEE).max(0.0) / SCALE).same_ln_1p()).min(RATING_BOUND)
}

/// A lesson's work on a rating, which can only raise it.
fn advance(old: f64, units: f64) -> f64 {
    reached(cost(old) + units).max(old)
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
    /// How fast he learns now, against a college man of 19 with typical
    /// coaches and hours of his own (`GrowthCtx::learning`).
    pub learning: f64,
    /// What a drill he never did pays (`fresh_pay`).
    pub fresh: f64,
    pub first: FocusPoint,
    pub second: Option<FocusPoint>,
    pub verified: &'a [Attr],
}

impl FocusWeek<'_> {
    /// What this much of the week's period teaches him.
    fn units(&self, attended_fraction: f64) -> Result<f64, WorkError> {
        if !self.learning.is_finite() || self.learning < 0.0 {
            return Err(WorkError::BadBudget);
        }
        Ok(focus_budget(self.covered_share, attended_fraction)? * self.learning)
    }

    /// The part of the period he spent on each skill of his plan.
    fn parts(&self) -> impl Iterator<Item = (Attr, f64)> {
        let second = self.second.filter(|p| p.skill != self.first.skill);
        let half = if second.is_some() { 0.5 } else { 1.0 };
        std::iter::once(self.first).chain(second).map(move |p| (p.skill, half * p.attended_fraction))
    }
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
#[serde(from = "StoredHistory", into = "(i32, u16, Past, [(u8, u8); DRILLS_KEPT])")]
pub struct FocusHistory {
    monday: i32,
    /// What his own hours were worth that week (`training::hours::worth`),
    /// in thousandths, which is the pace his forecast runs at (`outlook`).
    /// 1 before any week was read. They need twelve bits; the four above
    /// keep what his side of his team runs (`training::jobs::system`).
    own: NonZeroU16,
    /// Where he comes from (`roots`).
    past: Past,
    /// The skills he lately drilled and how much, in sixteenths of a week
    /// (`STALE`), as it stood after `monday`. No work is an empty slot.
    drills: [(u8, u8); DRILLS_KEPT],
}

/// The bits his own hours take in `FocusHistory::own`.
const OWN: u16 = (1 << 12) - 1;

impl Default for FocusHistory {
    fn default() -> Self {
        Self { monday: i32::MIN, own: NonZeroU16::MIN, past: Past::default(), drills: Default::default() }
    }
}

/// The first open careers kept the Monday alone, the next ones no drills:
/// theirs are all fresh.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum StoredHistory {
    Monday(i32),
    Hours(i32, u16, Past),
    All(i32, u16, Past, [(u8, u8); DRILLS_KEPT]),
}

impl From<StoredHistory> for FocusHistory {
    fn from(stored: StoredHistory) -> Self {
        let (monday, own, past, drills) = match stored {
            StoredHistory::Monday(monday) => (monday, 1, Past::default(), Default::default()),
            StoredHistory::Hours(monday, own, past) => (monday, own, past, Default::default()),
            StoredHistory::All(monday, own, past, drills) => (monday, own, past, drills),
        };
        Self { monday, own: NonZeroU16::new(own).unwrap_or(NonZeroU16::MIN), past, drills }
    }
}

impl From<FocusHistory> for (i32, u16, Past, [(u8, u8); DRILLS_KEPT]) {
    fn from(history: FocusHistory) -> Self {
        (history.monday, history.own.get(), history.past, history.drills)
    }
}

impl FocusHistory {
    pub(crate) fn already_processed(&self, monday: i32) -> bool {
        monday <= self.monday
    }

    /// What his own hours were worth when a week was last read.
    pub(crate) fn own(&self) -> Option<f64> {
        let own = self.own.get() & OWN;
        (own > 1).then(|| f64::from(own) / 1000.0)
    }

    /// What his side of his team runs (`training::jobs::system`), 0 before
    /// any week was read.
    pub fn system(&self) -> u8 {
        (self.own.get() >> OWN.count_ones()) as u8
    }

    pub fn set_system(&mut self, system: u8) {
        self.keep(self.own.get() & OWN, system);
    }

    fn keep(&mut self, own: u16, system: u8) {
        let system = u16::from(system) << OWN.count_ones();
        self.own = NonZeroU16::new(own.max(1) | system).unwrap_or(NonZeroU16::MIN);
    }

    /// Where he comes from.
    pub fn past(&self) -> Past {
        self.past
    }

    pub(crate) fn set_past(&mut self, past: Past) {
        self.past = past;
    }

    pub(crate) fn keep_own(&mut self, worth: f64) {
        self.keep((worth * 1000.0).round().clamp(2.0, f64::from(OWN)) as u16, self.system());
    }

    /// The weeks of work he lately gave a skill, on a Monday.
    fn count(&self, a: Attr, monday: i32) -> f64 {
        // The last Monday's week is the one just behind him.
        let since = (i64::from(monday) - i64::from(self.monday)) / 7 - 1;
        let kept = self.drills.iter().find(|x| x.1 > 0 && usize::from(x.0) == a.index());
        kept.map_or(0.0, |x| f64::from(x.1) / 16.0 * (-(since.max(0) as f64) / FORGETS).same_exp())
    }

    /// What drilling a skill pays on a Monday, 1 for one he never did.
    pub fn freshness(&self, a: Attr, monday: i32) -> f64 {
        1.0 / (1.0 + self.count(a, monday) / STALE)
    }

    /// What a skill's drill would pay him next Monday (`freshness`), and
    /// the weeks of rest until it is as good as new.
    pub fn next_week(&self, a: Attr, today: i32) -> (f64, u32) {
        let monday = self.monday.saturating_add(7).max(today);
        let left = self.count(a, monday) / (STALE * (1.0 / AS_NEW - 1.0));
        (self.freshness(a, monday), if left > 1.0 { (FORGETS * left.same_ln()).ceil() as u32 } else { 0 })
    }

    /// More of one drill in a week that is already closed (`training::word`):
    /// what it pays, and it counts like the rest.
    pub(crate) fn also(&mut self, a: Attr, part: f64) -> f64 {
        let pays = self.freshness(a, self.monday);
        self.add(a, part);
        pays
    }

    /// Closes a week: the counts fall, and what he drilled is added.
    fn close(&mut self, monday: i32, work: impl IntoIterator<Item = (Attr, f64)>) {
        let weeks = ((i64::from(monday) - i64::from(self.monday)) / 7).max(1) as f64;
        let left = (-weeks / FORGETS).same_exp();
        for x in &mut self.drills {
            // Always at least one, or the smallest counts would never go.
            x.1 = ((f64::from(x.1) * left).round() as u8).min(x.1.saturating_sub(1));
        }
        work.into_iter().for_each(|(a, part)| self.add(a, part));
        self.monday = monday;
    }

    fn add(&mut self, a: Attr, part: f64) {
        let add = (part.clamp(0.0, 1.0) * 16.0).round() as u8;
        if add == 0 || !drilled(a) {
            return;
        }
        let index = a.index() as u8;
        let slot = match self.drills.iter().position(|x| x.1 > 0 && x.0 == index) {
            Some(slot) => slot,
            // A ninth skill takes the place of the one he did least.
            None => (0..DRILLS_KEPT).min_by_key(|&k| self.drills[k].1).unwrap_or(0),
        };
        let had = if self.drills[slot].0 == index { self.drills[slot].1 } else { 0 };
        self.drills[slot] = (index, had.saturating_add(add));
    }

    fn prepare(&self, week: FocusWeek<'_>) -> Result<Lessons, WorkError> {
        // Day zero was Thursday. The first Monday was day four.
        if week.monday.rem_euclid(7) != 4 {
            return Err(WorkError::NotMonday);
        }
        if week.monday == self.monday {
            return Err(WorkError::AlreadySettled);
        }
        if week.monday < self.monday {
            return Err(WorkError::OutOfOrder);
        }
        let units = week.units(1.0)?;
        let mut batch = Lessons::focus_period(units, week.first, week.second, week.verified)?;
        // The same drill pays less and less. What a plan loses is gone, it
        // doesn't go to his other skill.
        for p in std::iter::once(week.first).chain(week.second.filter(|p| p.skill != week.first.skill)) {
            batch.credits[p.skill.index()] *= week.fresh * self.freshness(p.skill, week.monday);
        }
        Ok(batch)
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
        if !drilled(source.skill) || source.skill.profile().group != AttributeGroup::Technical {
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
            if film.profile().group != AttributeGroup::Mental || !drilled(film) {
                return Err(WorkError::Unavailable);
            }
            if !week.verified.contains(&film) {
                return Err(WorkError::MissingEvidence(film));
            }
            // Merge with ordinary film before the one rounding step.
            let fraction = f64::from(work.film_minutes) / FOCUS_MINUTES;
            batch.credits[film.index()] += week.units(fraction)? * week.fresh * self.freshness(film, week.monday);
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
        let film = (work.film_skill, f64::from(work.film_minutes) / FOCUS_MINUTES);
        self.close(week.monday, week.parts().chain([film]));
        Ok(())
    }

    /// Finalize once, after all evidence for the week is in. A missed week
    /// closes for zero. Validation failures change neither field.
    pub fn settle(&mut self, current: &mut Attributes, week: FocusWeek<'_>) -> Result<(), WorkError> {
        let next = self.preview(current, week)?;
        *current = next;
        self.close(week.monday, week.parts());
        Ok(())
    }
}

/// What a slump took from his taught skills and has not come back yet. It
/// is timing and confidence, not something he forgot, so all of it comes
/// back over the year that follows, a little every Monday, whatever he
/// works on. A skill that keeps a ceiling grows back through the room
/// above it instead, as in a standard career.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Slump {
    lost: Vec<(Attr, f32)>,
    /// The part of that year still ahead: 1 on the day it lands.
    left: f32,
}

impl Slump {
    /// Books the slump's losses before they land. A skill near the bottom
    /// of the scale can't lose more than it has, so it can't win more back.
    pub(crate) fn book(current: &Attributes, losses: &Attributes) -> Option<Box<Self>> {
        let lost: Vec<_> = Attr::ALL
            .into_iter()
            .filter(|&a| teachable(a))
            .map(|a| (a, losses.get(a).min(current.get(a) - MIN_RATING) as f32))
            .filter(|&(_, points)| points > 0.0)
            .collect();
        (!lost.is_empty()).then(|| Box::new(Self { lost, left: 1.0 }))
    }

    /// Gives back a week's share of the year, or everything still missing
    /// at the end of it. True once nothing is left.
    pub(crate) fn recover(&mut self, skills: &mut Attributes, year_share: f64) -> bool {
        let left = f64::from(self.left);
        let part = if year_share >= left { 1.0 } else { year_share.max(0.0) / left };
        for (a, lost) in &mut self.lost {
            let back = f64::from(*lost) * part;
            skills.set(*a, (skills.get(*a) + back).min(RATING_BOUND));
            *lost -= back as f32;
        }
        self.left = (left - year_share.max(0.0)).max(0.0) as f32;
        part == 1.0
    }

    /// Points still to come back in one skill.
    pub(crate) fn missing(&self, a: Attr) -> f64 {
        self.lost.iter().find(|&&(skill, _)| skill == a).map_or(0.0, |&(_, points)| f64::from(points))
    }

    /// The part of the year it takes that is still ahead.
    pub(crate) fn left(&self) -> f64 {
        f64::from(self.left)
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
        if let Some(a) = focus.filter(|a| drilled(*a) && worked.contains(a)) {
            self.credits[a.index()] += units;
            return Ok(());
        }
        let mut seen = [false; ATTRIBUTE_COUNT];
        let mut count = 0;
        for &a in worked {
            if drilled(a) && !seen[a.index()] {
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
            if verified.contains(&point.skill) && drilled(point.skill) {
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
    fn what_sets_a_pro_apart_counts_more_and_nowhere_else() {
        let usual = 0.1;
        for level in [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege] {
            assert_eq!(set_apart(0.13, usual, level), 0.13);
        }
        let pro = |units| set_apart(units, usual, Level::NFL);
        assert!((pro(usual) - usual).abs() < 1e-12, "the usual pro learns what he did");
        assert!((pro(0.12) - usual - STAKES * 0.02).abs() < 1e-12);
        assert!((pro(0.08) - usual + STAKES * 0.02).abs() < 1e-12);
        assert_eq!(pro(0.01), 0.0, "at worst he learns nothing");
    }

    #[test]
    fn a_slump_gives_back_what_it_took_over_its_year() {
        let mut before = Attributes::filled(40.0);
        before.set(Press, MIN_RATING + 1.5);
        let mut losses = Attributes::filled(0.0);
        for (a, points) in [(RouteRunning, 5.0), (Press, 4.0), (ArmStrength, 3.0)] {
            losses.set(a, points);
        }
        let mut slump = Slump::book(&before, &losses).unwrap();
        // A skill pays only what it has, and arm strength keeps its ceiling.
        assert_eq!([RouteRunning, Press, ArmStrength].map(|a| slump.missing(a)), [5.0, 1.5, 0.0]);
        let mut skills = before;
        for a in [RouteRunning, Press] {
            skills.add(a, -slump.missing(a));
        }
        for week in 1..=26 {
            assert!(!slump.recover(&mut skills, 1.0 / 52.0), "week {week}");
        }
        assert!((skills.get(RouteRunning) - 37.5).abs() < 1e-3);
        assert!((slump.left() - 0.5).abs() < 1e-3);
        // The year's end gives back the rest, once.
        assert!(slump.recover(&mut skills, 1.0));
        assert!(slump.recover(&mut skills, 1.0));
        for a in Attr::ALL {
            assert!((skills.get(a) - before.get(a)).abs() < 1e-3, "{a:?}");
        }
        assert!(Slump::book(&before, &Attributes::filled(0.0)).is_none());
    }

    #[test]
    fn everybody_learns_slower_with_age_and_shorter_practices() {
        let share = |age| pace(age, Level::SmallCollege) / pace(19, Level::SmallCollege);
        let at = |age, share_of_19: f64| (share(age) - share_of_19).abs() < 1e-9;
        assert!(at(14, 1.0) && at(30, 0.44 / 1.06) && at(38, 0.44 / 1.06));
        for age in 19..30 {
            assert!(pace(age + 1, Level::FBS) < pace(age, Level::FBS));
        }
        assert!(pace(17, Level::HS) < pace(17, Level::FCS));
        assert!(pace(24, Level::NFL) < pace(24, Level::FBS));
    }

    /// Cain, 2026-12-30: tackles, the inside line, corners and tight ends
    /// have their own years in the NFL, and nobody else.
    #[test]
    fn four_spots_learn_early_in_the_nfl() {
        for pos in Position::ALL {
            let at = |age| pace_at(age, Level::NFL, pos) / pace(age, Level::NFL);
            let own = PRO_TILT.iter().find(|x| x.0 == pos).map_or(0.0, |x| x.1);
            assert!((at(21) - 1.0 - own).abs() < 1e-9 && (at(28) - 1.0 + own).abs() < 1e-9, "{pos:?}");
            assert_eq!((at(19), at(35)), (at(21), at(28)), "{pos:?}");
            if own > 0.0 {
                assert!(at(24) > 1.0 && at(25) < 1.0, "{pos:?}");
            }
            for level in [Level::HS, Level::SmallCollege, Level::FCS, Level::FBS] {
                for age in 14..30 {
                    assert_eq!(pace_at(age, level, pos), pace(age, level), "{pos:?} {level:?} {age}");
                }
            }
        }
        let tilted: Vec<Position> = Position::ALL.into_iter().filter(|p| PRO_TILT.iter().any(|x| x.0 == *p)).collect();
        assert_eq!(tilted, [Position::TE, Position::OT, Position::IOL, Position::CB]);
    }

    #[test]
    fn reading_the_game_comes_to_a_man_late() {
        for a in Attr::ALL.into_iter().filter(|&a| drilled(a)) {
            assert_eq!([14, 20, 40].map(|age| ripens(a, age)), [1.0, 1.0, ripens(a, 28)], "{a:?}");
        }
        let [reads, routes, cuts] = [Decisions, RouteRunning, Elusiveness].map(|a| ripens(a, 28));
        assert!(reads > 1.1 && reads > routes && routes > cuts && cuts < 0.9, "{reads} {routes} {cuts}");
    }

    #[test]
    fn the_best_coaches_teach_a_fifth_more() {
        for (level, typical, best) in [
            (Level::HS, 1.01, 1.137),
            (Level::FBS, 1.125, 1.21),
            (Level::FCS, 1.09, 1.175),
            (Level::SmallCollege, 1.07, 1.145),
            (Level::NFL, 1.16, 1.216),
        ] {
            assert!((teaching(typical, level) - 1.0).abs() < 1e-9);
            assert!((teaching(best, level) - 1.2).abs() < 1e-9);
            assert!((teaching(2.0 * typical - best, level) - 0.8).abs() < 1e-9);
            // Nobody's coaches are worth more than a quarter either way.
            assert_eq!([0.5, 1.5].map(|b| teaching(b, level)), [0.75, 1.25]);
        }
    }

    #[test]
    fn everyday_work_outpaces_the_fading_at_any_rating() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} against {b}");
        let year = |old, units| everyday(old, units, 1.0) - old;
        // Nobody works on it: it fades, slowest near the top, and never
        // through the floor.
        near(year(55.0, 0.0), -FADE_YEAR);
        assert!(year(90.0, 0.0) > 0.7 * -FADE_YEAR && year(90.0, 0.0) < 0.0);
        near(everyday(MIN_RATING + 1.0, 0.0, 1.0), MIN_RATING);
        // Everyday work lifts a young man's skill, less the higher it is,
        // and never costs a man who does all of it.
        near(year(45.0, EVERYDAY_YEAR), EVERYDAY_YEAR - FADE_YEAR);
        assert!(year(90.0, EVERYDAY_YEAR) > 0.0 && year(90.0, EVERYDAY_YEAR) < year(45.0, EVERYDAY_YEAR));
        near(year(90.0, FADE_YEAR), 0.0);
        // The same year in 52 parts comes to the same.
        for old in [45.0, 59.0, 80.0] {
            let weeks = (0..52).fold(old, |x, _| everyday(x, EVERYDAY_YEAR / 52.0, 1.0 / 52.0));
            near(weeks - old, year(old, EVERYDAY_YEAR));
        }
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
            let expected = match a {
                _ if protected.contains(&a) => 55.0,
                // Nobody can drill these: he has to go through something.
                Composure | Toughness | Discipline | Motor | Competitiveness | Physicality => 55.0,
                _ => 56.0,
            };
            assert!((after.get(a) - expected).abs() < 1e-4, "{a:?}");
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
        let mut skills = Attributes::filled(KNEE - 1.0);
        let mut batch = Lessons::new(2.0).unwrap();
        for _ in 0..1024 {
            batch.record(2.0 / 1024.0, &[Catching], None).unwrap();
        }
        batch.settle(&mut skills).unwrap();
        assert_eq!(skills, lesson(KNEE - 1.0, 2.0, &[Catching], None));
        assert!((skills.get(Catching) - 70.98369).abs() < 0.00001);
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
        assert!((single.get(RouteRunning) - 55.0 - FOCUS_YEAR / 40.0).abs() < 0.00001);
        assert!((split.get(RouteRunning) - 55.0 - FOCUS_YEAR / 80.0).abs() < 0.00001);
        assert_eq!(split.get(Release), split.get(RouteRunning));
        assert_eq!(run(0.5, None).get(RouteRunning), split.get(RouteRunning));
        assert!(focus_budget(1.1, 0.5).is_err());
        assert!(focus_budget(0.5, f64::NAN).is_err());
    }

    /// The first open careers kept a Monday, the next ones his hours and his
    /// past too, and his team's system shares their room: every save loads.
    #[test]
    fn an_older_career_still_loads() {
        let past = crate::roots::Past::default();
        let read = |bytes: Vec<u8>| crate::save::from_bytes::<FocusHistory>(&bytes).unwrap();
        let first = read(rmp_serde::to_vec_named(&11).unwrap());
        assert_eq!((first.monday, first.own(), first.system()), (11, None, 0));
        let before = read(rmp_serde::to_vec_named(&(18, 1250u16, past)).unwrap());
        assert_eq!((before.monday, before.own(), before.system()), (18, Some(1.25), 0));
        let mut now = before;
        for system in [0, 3, 8] {
            now.set_system(system);
            now.keep_own(0.875);
            let kept = read(rmp_serde::to_vec_named(&now).unwrap());
            assert_eq!((kept.own(), kept.system(), kept), (Some(0.875), system, now));
        }
        // The longest hours anyone puts in still leave his system alone.
        now.keep_own(crate::training::hours::worth(100.0));
        assert_eq!((now.own().map(|x| x > 1.7), now.system()), (Some(true), 8));
        let mut new = FocusHistory::default();
        new.set_system(5);
        assert_eq!((new.own(), new.system()), (None, 5));
        // A career from before drills went stale starts with every one fresh;
        // one saved in the middle of a season goes on where it was.
        assert!(Attr::ALL.iter().all(|&a| before.freshness(a, 25) == 1.0));
        let mut skills = Attributes::filled(55.0);
        for day in [11, 18, 25] {
            new.settle(&mut skills, monday(day)).unwrap();
        }
        let mut loaded = read(rmp_serde::to_vec_named(&new).unwrap());
        assert_eq!(loaded, new);
        let mut other = skills;
        new.settle(&mut skills, monday(32)).unwrap();
        loaded.settle(&mut other, monday(32)).unwrap();
        assert_eq!((skills, new), (other, loaded));
    }

    /// Cain's D05: the same drill week after week pays less and less.
    #[test]
    fn the_same_drill_pays_less_every_week_and_rest_brings_it_back() {
        let mut history = FocusHistory::default();
        let mut skills = Attributes::filled(45.0);
        let mut day = 4;
        let mut weeks = |history: &mut FocusHistory, n: i32, plan: FocusWeek<'static>| {
            for _ in 0..n {
                history.settle(&mut skills, FocusWeek { monday: day, ..plan }).unwrap();
                day += 7;
            }
            history.freshness(RouteRunning, day)
        };
        let one = monday(4);
        let rest = FocusWeek { first: FocusPoint { skill: RouteRunning, attended_fraction: 0.0 }, ..one };
        let pays = [1, 7, 12, 20, 60].map(|n| weeks(&mut history, n, one));
        assert!(pays.is_sorted_by(|a, b| a >= b) && pays[0] > 0.93 && pays[1] < 0.78, "{pays:?}");
        // It never falls below two thirds of a new one: a drill still works.
        assert!((0.64..0.67).contains(&pays[4]), "{pays:?}");
        let rested = weeks(&mut history, 8, rest);
        assert!((0.82..0.86).contains(&rested), "{rested}");
        assert!(weeks(&mut history, 30, rest) > 0.98);
        // Two drills side by side share the time, so both stay fresher.
        let two = FocusWeek { second: Some(full(Release)), verified: &[RouteRunning, Release], ..one };
        let both = weeks(&mut history, 100, two);
        assert!((0.77..0.81).contains(&both), "{both}");
        // Weeks nobody booked count as rest too, and the page says how many.
        let last = history.monday;
        let (now, rest) = history.next_week(Release, last + 2);
        assert_eq!(now, history.freshness(Release, last + 7));
        let after = |weeks: u32| history.freshness(Release, last + 7 * (weeks as i32 + 1));
        assert!(after(rest) >= AS_NEW && after(rest - 1) < AS_NEW, "{rest}");
        assert_eq!(history.next_week(Catching, last), (1.0, 0));
    }

    /// Swapping drills is no trick: four years of turns of any length between
    /// two skills end within half a point of both side by side. Three or four
    /// skills in turns stay fresher and win up to an eighth in all, so each
    /// of them gets three quarters at most of what a skill in a pair does.
    #[test]
    fn swapping_drills_wins_nothing_over_two_side_by_side() {
        const SKILLS: [Attr; 4] = [RouteRunning, Release, Catching, HandUse];
        // Four years with the months nobody is there to coach him.
        let away = |week: i32| matches!(week % 52, 0..4 | 18..22 | 30..34);
        let years = |plan: &dyn Fn(i32) -> (Attr, Option<Attr>)| -> f64 {
            let mut history = FocusHistory::default();
            let mut skills = Attributes::filled(40.0);
            for week in 0..208 {
                let there = if away(week) { 0.0 } else { 1.0 };
                let point = |skill| FocusPoint { skill, attended_fraction: there };
                let (first, second) = plan(week);
                let lesson = FocusWeek {
                    covered_share: 1.0 / 52.0,
                    fresh: fresh_pay(Level::FBS),
                    first: point(first),
                    second: second.map(point),
                    verified: &SKILLS,
                    ..monday(4 + 7 * week)
                };
                history.settle(&mut skills, lesson).unwrap();
            }
            SKILLS.iter().map(|&a| skills.get(a) - 40.0).sum()
        };
        let one = years(&|_| (SKILLS[0], None));
        let halves = years(&|_| (SKILLS[0], Some(SKILLS[1])));
        // What one focus pays over four years of the real calendar is held by
        // `open_development_four_college_years_of_focus`.
        for turn in [1, 2, 4, 8, 13, 26] {
            for n in [2, 3, 4] {
                let turns = years(&|week| (SKILLS[(week / turn) as usize % n], None));
                println!("{n} skills, {turn} weeks each: {turns:.2}, side by side {halves:.2}, one {one:.2}");
                assert!(turns < 1.125 * halves, "{n} skills in turns of {turn}: {turns:.2} beside {halves:.2}");
                assert!(n > 2 || turns < halves + 0.5, "turns of {turn}: {turns:.2} beside {halves:.2}");
            }
        }
    }

    /// A year of one focus pays what Cain agreed at every level; one that
    /// shares the period stays fresher.
    #[test]
    fn a_whole_year_of_one_focus_pays_what_it_always_did() {
        for level in [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL] {
            assert!((year_pay(level, 1.0) - 1.0).abs() < 1e-9);
            let half = year_pay(level, 0.5);
            assert!((1.08..1.13).contains(&half) && half < fresh_pay(level), "{level:?} {half}");
        }
    }

    /// He keeps a count for eight skills; a ninth takes the least one's place.
    #[test]
    fn a_ninth_drill_takes_the_place_of_the_one_he_did_least() {
        let mut history = FocusHistory::default();
        let mut skills = Attributes::filled(45.0);
        let nine = [
            Catching,
            Release,
            RouteRunning,
            BallTracking,
            Footwork,
            HandUse,
            PlayRecognition,
            ContestedCatch,
            Elusiveness,
        ];
        for (k, a) in nine.into_iter().enumerate() {
            let plan = FocusWeek { first: full(a), verified: &[], ..monday(4 + 7 * k as i32) };
            history.settle(&mut skills, plan).unwrap();
        }
        let day = 4 + 7 * nine.len() as i32;
        assert_eq!(history.freshness(Catching, day), 1.0);
        assert!(nine[1..].iter().all(|&a| history.freshness(a, day) < 1.0));
        // Speed work is not a drill: his body has its own limits.
        let plan = FocusWeek { first: full(Speed), verified: &[], ..monday(day) };
        history.settle(&mut skills, plan).unwrap();
        assert_eq!(history.freshness(Speed, day + 7), 1.0);
    }

    fn monday(day: i32) -> FocusWeek<'static> {
        FocusWeek {
            monday: day,
            covered_share: 0.025,
            learning: 1.0,
            fresh: 1.0,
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
