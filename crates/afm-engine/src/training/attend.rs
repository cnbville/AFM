//! Who was really there: one attendance record a man a week, rolled once on
//! Monday for the week ahead and read by everything that asks. His weekly
//! prep takes the days he missed off his readiness (`prep::read`), the
//! weight room, the speed work, the conditioning and the contact work take
//! them off his growth (`Shape::charge`), and on your team the same record
//! is kept (`SeatTraining::went`), so the lift the strength coach tells you
//! he skipped (`folk::building`) is a lift his training doesn't have, and
//! one nobody noticed costs him the same.
//!
//! - **How often** (`chance`): his work ethic and professionalism, a
//!   staff-run summer he doesn't take seriously, and trouble at home while
//!   it lasts. A lift he makes he can still be late to or go through the
//!   motions in.
//! - **What it costs**: that day's part of the week's work, whole for a day
//!   missed, a part of the lift for one he was late to or sleepwalked
//!   through. How often a man like him usually misses is already in how fast
//!   he grows (his work ethic and professionalism move his yearly rate), so
//!   his work is read against his own usual attendance: over a year his
//!   makeup is paid for once, and what is left is the lift itself. What
//!   home adds is on top. Technique and the mental side have the days he
//!   missed through his prep (`prep::slow`), so they aren't taken here too.
//!
//! - **With no excuse** (`Went::skipped`): sick, a make-up exam and trouble
//!   at home are excused, and nobody can be punished for them. What his work
//!   ethic, his professionalism and a summer he coasts through add is his
//!   own doing: that part his head coach's rule on lifts and his answers
//!   move, and only that part is a break of the rule (`rule`).
//!
//! Every team's men follow the same rule, in standard and Open development
//! careers. The sizes are Claude's, proposed, not confirmed.

pub mod rule;
#[cfg(test)]
mod tests;

use super::offseason::own_effort;
use super::plan::{Kind, Week};
use super::rules::{Block, Tier};
use super::work::{Role, day_load, day_work};
use super::{FAMILIES, Family};
use crate::calendar::Date;
use crate::player::{Player, Trait};
use crate::rng::clamp;
use crate::same::Same;
use crate::world::Person;
use crate::world::season::key_uniform;

/// Late to a lift, or through the motions in one, against missing it: for
/// every ten lifts a man like him misses, five of each.
const LATE: f64 = 0.5;
const LOOSE: f64 = 0.5;
/// What of the lift each costs him.
const LATE_COST: f64 = 0.25;
const LOOSE_COST: f64 = 0.5;
/// Trouble at home: what it takes from a man's own hours (`hours::homes`, up
/// to 0.3 the week a parent falls ill, fading over three months) as a daily
/// chance to miss: up to 6 days in a hundred more.
pub const HOME: f64 = 0.2;
/// What anybody misses with an excuse, as a daily chance: sick, a make-up
/// exam, a doctor.
const EXCUSED: f64 = 0.012;
/// Most a man's week can be missing, so that what he misses, sleepwalks
/// through and comes late to fit in one draw.
const MOST: f64 = 0.5;

/// How a man's week went: a bit a day, Monday first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Went {
    /// Days with the staff he wasn't there for.
    pub missed: u8,
    /// Those of them he had no excuse for.
    pub skipped: u8,
    /// Lifts he was late to.
    pub late: u8,
    /// Lifts he went through the motions in.
    pub loose: u8,
}

impl Went {
    pub fn days_missed(self) -> u8 {
        self.missed.count_ones() as u8
    }

    /// The lifts he skipped with no excuse, of the week's.
    pub fn lifts_skipped(self, lifts: u8) -> u8 {
        (self.skipped & lifts).count_ones() as u8
    }
}

/// The daily chance he misses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chance {
    /// A man of his makeup's, at this time of the year.
    pub usual: f64,
    /// With what goes on at home, and what his head coach does about it.
    pub now: f64,
    /// The part of `now` he has no excuse for.
    pub own: f64,
}

impl Chance {
    fn of(usual: f64, home: f64) -> Chance {
        let own = usual - usual.min(EXCUSED);
        Chance { usual, now: clamp(usual - HOME * home.min(0.0), 0.0, MOST), own }
    }

    /// His head coach's rule on lifts and what he has said or done about
    /// them (`rule::pull`, on a log scale) move what is his own doing.
    pub fn led(self, pull: f64) -> Chance {
        if pull == 0.0 || self.own <= 0.0 {
            return self;
        }
        let own = clamp(self.own * pull.same_exp(), 0.0, MOST);
        Chance { now: clamp(self.now - self.own + own, 0.0, MOST), own, ..self }
    }

    /// A week he may choose to come to: nobody has to account for a day of it.
    pub fn voluntary(self) -> Chance {
        Chance { own: 0.0, ..self }
    }
}

/// The chance he misses a session day (late, sick, academics, a family
/// matter), by work ethic and professionalism.
fn makeup(p: &Player) -> f64 {
    let t = &p.personality.traits;
    clamp(EXCUSED + 0.008 * (10.0 - p.personality.work_ethic).max(0.0) - 0.012 * t.z(Trait::Professionalism), 0.0, 0.14)
}

/// What a staff-run summer adds, by how hard he works when football is
/// optional in all but name (`offseason::own_effort`). Real college summers
/// run at 90 to 100% attendance; a high school's at about 85%, with jobs,
/// trips and other sports (80% is the mark many programs reward).
fn summer(tier: Tier, effort: f64) -> f64 {
    match tier {
        Tier::College => 0.3 * (1.0 - effort).max(0.0),
        Tier::High => 0.05 + 0.8 * (1.05 - effort).max(0.0),
        Tier::Pro => 0.0,
    }
}

/// His daily chance in week `d` of `block`, with `home` as `hours::homes`
/// reads it (0 or less).
pub fn chance(p: &Person, tier: Tier, block: Block, home: f64, year: i32, d: Date) -> Chance {
    let off = if block == Block::Summer { summer(tier, own_effort(p, year, d)) } else { 0.0 };
    Chance::of(clamp(makeup(&p.player) + off, 0.0, MOST), home)
}

/// His makeup's chance on an ordinary week.
pub fn ordinary(p: &Player) -> Chance {
    Chance::of(makeup(p), 0.0)
}

/// Rolls his week: one draw a day, on the week's key (`prep::key`) and the
/// man, so every reader of the week sees the same days. The worst comes
/// first, so more going on never makes a day better, and a day he had an
/// excuse for before one he hadn't, so no rule cures a fever. `on` are the
/// days with the staff and `lifts` those with a lift.
pub fn roll(id: u32, c: Chance, on: u8, lifts: u8, key: u64) -> Went {
    let mut out = Went::default();
    let (chance, excused) = (c.now, c.now - c.own);
    for (k, day) in (0..7).filter(|day| on & 1 << day != 0).enumerate() {
        let u = key_uniform(key ^ 0x9E9 ^ (k as u64) << 40, id as u64);
        let bit = 1 << day;
        if u < chance {
            out.missed |= bit;
            if u >= excused {
                out.skipped |= bit;
            }
        } else if lifts & bit == 0 {
        } else if u < chance * (1.0 + LOOSE) {
            out.loose |= bit;
        } else if u < chance * (1.0 + LOOSE + LATE) {
            out.late |= bit;
        }
    }
    out
}

/// Where a week's work is for one role: which days have what, and each
/// day's part of the week.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    /// Days with the staff.
    pub on: u8,
    /// Days with a lift.
    pub lifts: u8,
    /// Days with his position's meeting, an install or film.
    pub room: u8,
    work: [[f32; FAMILIES]; 7],
    load: [f32; 7],
}

impl Shape {
    pub fn of(wk: &Week, role: Role, camp: bool, absorb: f64) -> Shape {
        let mut out = Shape::default();
        let mut work = [[0.0; FAMILIES]; 7];
        let mut load = [0.0; 7];
        for (k, d) in wk.days.iter().enumerate().take(7) {
            let has = |f: &dyn Fn(Kind) -> bool| (d.periods.iter().any(|p| p.counted() && f(p.kind)) as u8) << k;
            out.on |= has(&|_| true);
            out.lifts |= has(&|x| x == Kind::WeightRoom);
            out.room |= has(&|x| matches!(x, Kind::Meeting | Kind::Install | Kind::Film));
            work[k] = day_work(d, role, camp, absorb);
            load[k] = day_load(d, role, camp).0;
        }
        // The week's ratio has a little under every family (`work::ratio`).
        for f in 0..FAMILIES {
            let all: f64 = work.iter().map(|x| x[f]).sum::<f64>() + 1.0;
            for k in 0..7 {
                out.work[k][f] = (work[k][f] / all) as f32;
            }
        }
        let all: f64 = load.iter().sum();
        for k in 0..7 {
            out.load[k] = if all > 0.0 { (load[k] / all) as f32 } else { 0.0 };
        }
        out
    }

    /// The part of a family's week that isn't there when each day counts
    /// for `day` of itself and each lift for `lift`.
    fn part(&self, f: usize, day: impl Fn(u8) -> f64, lift: impl Fn(u8) -> f64) -> f64 {
        let strength = f == Family::Strength as usize;
        (0..7u8)
            .map(|k| {
                let less = day(k) + if strength && self.lifts & 1 << k != 0 { lift(k) } else { 0.0 };
                if self.on & 1 << k != 0 { less * self.work[k as usize][f] as f64 } else { 0.0 }
            })
            .sum()
    }

    /// What a family's week keeps, against a week with his usual
    /// attendance: 1 on average for a man with nothing going on at home.
    pub fn keeps(&self, f: usize, went: Went, usual: f64) -> f64 {
        let on = |mask: u8, k: u8, x: f64| if mask & 1 << k != 0 { x } else { 0.0 };
        let gone =
            self.part(f, |k| on(went.missed, k, 1.0), |k| on(went.late, k, LATE_COST) + on(went.loose, k, LOOSE_COST));
        let used = self.part(f, |_| usual, |_| usual * (LATE * LATE_COST + LOOSE * LOOSE_COST));
        (1.0 - gone) / (1.0 - used)
    }

    /// Takes the sessions he wasn't at off the growth his week lands, in the
    /// families his prep doesn't already slow. A lift costs its whole part of
    /// what the weight room drives (`work::PRACTICE_DRIVEN`), the second one
    /// as much as the first: a plan's reach (`work::PLAN_REACH`) is about how
    /// a staff splits its hours, not about a man who isn't there.
    pub fn charge(&self, s: &mut [f64; FAMILIES], went: Went, usual: f64) {
        for (f, x) in s.iter_mut().enumerate() {
            if !super::prep::slows(f) {
                *x *= 1.0 + super::work::PRACTICE_DRIVEN[f] * (self.keeps(f, went, usual) - 1.0);
            }
        }
    }

    /// The part of the week's load he took.
    pub fn load(&self, went: Went) -> f64 {
        1.0 - (0..7).filter(|k| went.missed & self.on & 1 << k != 0).map(|k| self.load[k] as f64).sum::<f64>()
    }
}

/// How a man's day on your team fell short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Miss {
    /// He wasn't there: the day had a lift, or a meeting.
    Away {
        lift: bool,
        room: bool,
        /// He had an excuse for it.
        excused: bool,
    },
    Late,
    Loose,
    /// Class or study hall (`world::classes`).
    School(crate::world::classes::Cut),
}

/// One of your men's week on the record, when it wasn't a full one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Short {
    pub id: u32,
    #[serde(flatten)]
    pub went: Went,
}

/// Your team's week as its men lived it.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TeamWent {
    pub monday: Date,
    /// The days with a lift and with a meeting.
    pub lifts: u8,
    pub room: u8,
    /// Everyone who missed something; the rest were there.
    pub short: Vec<Short>,
}

/// How many weeks your staff's record goes back.
const KEEP: i32 = 28;

/// Keeps your team's week.
pub(super) fn keep(all: &mut Vec<TeamWent>, week: TeamWent) {
    all.retain(|x| x.monday < week.monday && x.monday.days_to(week.monday) <= KEEP);
    all.push(week);
}

impl TeamWent {
    fn of(&self, id: u32) -> Went {
        self.short.iter().find(|x| x.id == id).map_or(Went::default(), |x| x.went)
    }

    fn day(&self, id: u32, k: i32) -> Option<Miss> {
        let (went, bit) = (self.of(id), 1u8 << k);
        if went.missed & bit != 0 {
            let excused = went.skipped & bit == 0;
            let miss = Miss::Away { lift: self.lifts & bit != 0, room: self.room & bit != 0, excused };
            Some(miss)
        } else if went.late & bit != 0 {
            Some(Miss::Late)
        } else {
            (went.loose & bit != 0).then_some(Miss::Loose)
        }
    }
}

impl super::seat::SeatTraining {
    /// His week on the record, when your staff kept it (None before the
    /// Monday pass, and in a save from before the record).
    pub fn week_of(&self, id: u32, monday: Date) -> Option<Went> {
        self.went.iter().find(|x| x.monday == monday).map(|x| x.of(id))
    }

    /// What he missed on day `d`.
    pub fn missed_on(&self, id: u32, d: Date) -> Option<Miss> {
        self.went.iter().find(|x| (0..7).contains(&x.monday.days_to(d))).and_then(|x| x.day(id, x.monday.days_to(d)))
    }

    /// The lifts he skipped with no excuse in the last four weeks, up to and
    /// with day `d`, oldest first.
    pub fn lifts_skipped(&self, id: u32, d: Date) -> Vec<Date> {
        let from = d.add(1 - KEEP);
        let days = self.went.iter().flat_map(|x| {
            let bits = x.of(id).skipped & x.lifts;
            (0..7).filter(move |k| bits & 1 << k != 0).map(|k| x.monday.add(k))
        });
        let mut v: Vec<Date> = days.filter(|x| *x >= from && *x <= d).collect();
        v.sort();
        v
    }

    /// Whether he skipped anything on the record before day `d`.
    pub fn skips_before(&self, id: u32, d: Date) -> bool {
        self.went.iter().any(|x| (0..7).any(|k| x.monday.add(k) < d && x.day(id, k).is_some()))
    }

    /// Lifts he missed, and lifts there were, in the weeks on the record
    /// that began before `d`. None without one.
    pub fn lifts_missed(&self, id: u32, d: Date) -> Option<(u32, u32)> {
        let mut out = None;
        for x in self.went.iter().filter(|x| x.monday < d && x.lifts != 0) {
            let (missed, all) = out.unwrap_or((0, 0));
            out = Some((missed + (x.of(id).missed & x.lifts).count_ones(), all + x.lifts.count_ones()));
        }
        out
    }
}
