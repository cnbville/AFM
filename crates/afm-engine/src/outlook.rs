//! What a man should become in an open career (Cain, 2026-12-24, topic 3).
//! It takes the place of the standard career's hidden ceilings for everybody
//! who judges him: the services, the recruiting staffs, the portal, the
//! clubs and the words on his page.
//!
//! What his coaches drill runs three years at the pace he keeps now, by his
//! age, his coaches, the hours he puts in, the snaps he gets and how much he
//! improved lately, most of it in the skills his plays use
//! (`training::jobs`), then the usual years up to his prime. A boy who began
//! late still catches up (`roots`), and the six ratings no drill moves go as
//! the usual man's do (`training::lived`). His body still has the room bodies
//! his age have, by its own clock. Only what anyone can see goes in, so when
//! one of those changes the forecast moves with it, and everyone who reads it
//! adds an error of his own.

#[cfg(test)]
mod tests;

use crate::attributes::{Attr, Attributes, RATING_BOUND};
use crate::carry::Carried;
use crate::development::{level_growth, playing_time_growth};
use crate::open_learning::{
    FOCUS_YEAR, drilled, everyday, everyday_year, lived, pace_at, ripe_at, ripe_late, ripens, set_apart, stakes,
};
use crate::player::{Level, Player};
use crate::positions::{POSITION_COUNT, Position};
use crate::roots::body;
use crate::same::Same;
use crate::training::Family;
use crate::training::hours::{foreseen, pays, usual_there};
use crate::training::instruction::{drilled_year, drills, lesson_family};
use crate::training::jobs::Uses;
use crate::training::lived::{asks, settles, usual_year};
use crate::training::rules::Tier;

/// The age his work has stopped gaining on what time takes.
const PRIME: u32 = 28;
/// How many football years the pace he keeps now is taken to last, this one
/// included.
const HIS_YEARS: u32 = 3;

/// How much of what a man gained past the usual year since last season began
/// everyone expects of him again in each year his pace is taken to last.
const LATELY: f64 = 0.2;

/// What a year adds to the usual man's overall, by his level and his age as
/// it began (a full-size world played on in an open career, `open_check`).
fn usual_gain(level: Level, age: u32) -> f64 {
    let age = f64::from(age);
    // The first college years teach most.
    let young = 0.075 * (23.0 - age).clamp(0.0, 5.0).same_powi(2);
    match level {
        Level::HS => 1.9,
        Level::NFL => (0.2 * (27.6 - age)).clamp(-0.6, 1.3),
        Level::FBS => 1.95 + young,
        Level::FCS => 1.55 + young,
        Level::SmallCollege => 1.1 + young,
    }
}

/// How far his improvement since last season began stands out from the usual
/// man's, a year: what anyone who follows him has seen. Nobody reads it in a
/// man who changed positions since, or who is in a slump.
fn improved(p: &Player) -> f64 {
    let open = p.train.pending();
    let rows = &p.history;
    let Some(last) = rows.len().checked_sub(1 + usize::from(open)).map(|k| &rows[k]) else { return 0.0 };
    if last.position != p.position || p.slump.is_some() {
        return 0.0;
    }
    let mut usual = usual_gain(last.level, last.age);
    let mut years = 1.0;
    if let Some(now) = rows.last().filter(|_| open) {
        let part = p.train.landed(lesson_family(p));
        usual += part * usual_gain(now.level, now.age);
        years += part;
    }
    ((p.overall() - last.overall_start - usual) / years).clamp(-4.0, 4.0)
}

/// What a man's tests add to his draft grade (Cain, 2026-12-24: clubs judge
/// "his tests and body" too), for each point his body stands over the usual
/// drafted man's at the spot. Nobody can coach speed or size, so of two men
/// as good the better athlete goes first, and a class tests as a standard
/// career's does, which is held to the real combine.
const TESTS: f64 = 0.25;
/// The body a standard class's drafted men bring to each spot (three classes
/// of 250,000, `roots::body`).
const TESTED: [f64; POSITION_COUNT] = [65.3, 78.6, 79.4, 77.8, 80.0, 79.5, 75.9, 78.0, 75.0, 78.8, 79.4, 0.0, 0.0, 0.0];

/// His tests' part of his grade at `pos`, for a reader `misread` points off
/// about his body. In a standard career his ceilings already say it.
pub(crate) fn tests(p: &Player, pos: Position, misread: f64) -> f64 {
    if p.learning.is_none() || pos.is_specialist() {
        return 0.0;
    }
    TESTS * (body(pos, &p.attributes) + misread - TESTED[pos.index()])
}

/// How many steps his coaching periods to come are dealt out in, each split
/// as his staff would split it by then (`instruction::drills`).
const PERIODS: u32 = 4;

/// How much of his place this year he still has a year later: most starters
/// keep the job, and a man who sits gets his turn in time (`open_class`).
const KEEPS: f64 = 0.6;
/// What a year at a small college leaves of what experience teaches, less
/// than at a major one (`GrowthCtx::snaps`).
const SMALL_YEAR: f64 = 0.135;

/// The work still ahead of him, in years of a college man of 19.
struct Ahead {
    /// What is left of this year, at his coaches, hours and mood today.
    now: f64,
    /// The years after it, at a rotation man's snaps.
    later: f64,
    /// Of those, the ones his staff's system and his plays are taken to
    /// last (`HIS_YEARS`): the skills he uses now learn faster through them
    /// (`training::jobs`).
    used: f64,
    /// The part of this year still to come.
    left: f64,
    /// The same work before `stakes`, which is what his drills run on.
    drills: f64,
    /// What more or fewer snaps make of those years, for a skill that only
    /// playing teaches.
    snaps: f64,
    /// What they add for a skill that comes late (`open_learning::ripens`).
    ripe: f64,
    /// How many of all these keep his own pace.
    his: f64,
    /// All of it as time, which is what fades run on.
    time: f64,
    /// What a late start still has to catch up, in points (below 0, what an
    /// early one has left to lose).
    catches_up: f64,
    /// The years his makeup still moves, against a full one at 19 in major
    /// college football.
    settles: f64,
    /// The same as his own hours count in it, for his Motor
    /// (`Past::works_as_he_plays`).
    goes_hard: f64,
}

fn tier_of(level: Level) -> Tier {
    match level {
        Level::HS => Tier::High,
        Level::NFL => Tier::Pro,
        _ => Tier::College,
    }
}

/// Where he plays at an age, for a man at `now` today: four college years
/// from 18, then the pros.
fn tier_at(now: Tier, age: u32) -> Tier {
    match now {
        Tier::High if age < 18 => Tier::High,
        Tier::Pro => Tier::Pro,
        _ if age < 22 => Tier::College,
        _ => Tier::Pro,
    }
}

fn ahead(p: &Player, open: bool, age: u32) -> Ahead {
    let g = p.train.ctx(p, None, None);
    // Where he plays and how much: between two football years, last year's.
    let (level, place) = match p.history.last() {
        Some(last) if !open => (last.level, playing_time_growth(last.playing_time)),
        None if !open => (Level::HS, 1.0),
        _ => (g.level, g.snaps_mult / level_growth(g.level)),
    };
    let now = match age {
        _ if open => tier_of(level),
        0..=17 => Tier::High,
        18..=21 => Tier::College,
        _ => Tier::Pro,
    };
    let level_at = |tier| match tier {
        Tier::High => Level::HS,
        Tier::College if level.is_college() => level,
        Tier::College => Level::FBS,
        Tier::Pro => Level::NFL,
    };
    let own = |tier| foreseen(&p.personality, level_at(now), level_at(tier));
    // What moves his hours today, past where his makeup puts them.
    let lately = p.learning.and_then(|l| l.own()).map_or(1.0, |hours| hours / own(now));
    // The usual man of his level puts in fewer hours than the usual one of
    // the next.
    let usual = |tier| usual_there(level_at(now), level_at(tier));
    let past = p.learning.map_or_else(Default::default, |l| l.past());
    let hours = past.works_as_he_plays();
    let mut a = Ahead {
        now: 0.0,
        later: 0.0,
        used: 0.0,
        left: 0.0,
        drills: 0.0,
        snaps: 0.0,
        ripe: 0.0,
        his: 0.0,
        time: 0.0,
        catches_up: 0.0,
        settles: 0.0,
        goes_hard: 0.0,
    };
    // His coaches and his snaps, as this year opened on them.
    let staff = if open { g.learning(age) / (pace_at(age, g.level, g.spot) * g.morale_mult).max(1e-9) } else { 1.0 };
    if open {
        a.time = 1.0 - p.train.landed(lesson_family(p));
        a.now = a.time * g.learning(age) * pays(own(now) * lately, age, g.level);
        a.left = a.time;
        a.his = a.time;
        a.catches_up = a.time * past.catches_up(age);
        a.settles = a.time * settles(age) * asks(g.level);
        a.goes_hard = a.settles * if hours { own(now) * lately } else { 1.0 };
    }
    let mut place = if tier_of(level) == now { (place - 1.0) * KEEPS } else { 0.0 };
    for k in u32::from(open).. {
        let year = age + k;
        if year >= PRIME {
            break;
        }
        let tier = tier_at(now, year);
        let level = level_at(tier);
        let typical = pace_at(year, level, p.position);
        let mut units = typical;
        if k < HIS_YEARS {
            units *= pays(own(tier) * lately, year, level) * if tier == now { staff } else { 1.0 };
            a.his += 1.0;
        } else {
            // What a pro's makeup puts in counts for more (`stakes`) and is
            // his for good; a boy's read of it is not.
            units *= if now == Tier::Pro { own(tier) } else { usual(tier) };
        }
        a.drills += units;
        // Nobody can say yet what will set a man apart as a pro before he is
        // one, so his years there are the usual ones.
        let mut apart = units;
        if now == Tier::Pro {
            let taught = if k < HIS_YEARS { staff } else { 1.0 };
            apart *= stakes(level);
            units = set_apart(units, typical * taught, level);
        }
        if k < HIS_YEARS {
            a.used += units;
        }
        a.later += units;
        a.ripe += units * ripe_at(year);
        let small = if level == Level::SmallCollege { SMALL_YEAR } else { 0.0 };
        a.snaps += apart * (if tier == now { place } else { 0.0 } - small);
        place *= KEEPS;
        a.time += 1.0;
        a.catches_up += past.catches_up(year);
        let settled = settles(year) * asks(level);
        a.settles += settled;
        a.goes_hard += settled * if hours { own(tier) } else { 1.0 };
    }
    a
}

/// The room bodies have left at each age, from 14 on, as a standard world's
/// players show it in February: the legs and the balance and the wind as a
/// share of what they are now, strength on top of 25 points more, and an arm
/// or a leg that throws and kicks.
const LEGS: [f64; 14] =
    [0.425, 0.323, 0.234, 0.165, 0.119, 0.077, 0.049, 0.035, 0.027, 0.027, 0.027, 0.027, 0.025, 0.02];
const STRENGTH: [f64; 14] =
    [0.558, 0.472, 0.4, 0.34, 0.282, 0.21, 0.144, 0.104, 0.075, 0.06, 0.044, 0.031, 0.022, 0.02];
const WIND: [f64; 14] = [0.747, 0.567, 0.403, 0.28, 0.2, 0.125, 0.076, 0.051, 0.034, 0.026, 0.021, 0.014, 0.01, 0.01];
const LIMBS: [f64; 14] = [0.8, 0.66, 0.56, 0.45, 0.36, 0.23, 0.17, 0.11, 0.09, 0.07, 0.04, 0.02, 0.01, 0.0];
/// How much of a speed year is over in February.
const FEBRUARY: f64 = 0.25;

fn room(a: Attr, now: f64, clock: f64) -> f64 {
    use Attr::*;
    let (table, on) = match a {
        Strength | LowerBody => (&STRENGTH, now + 25.0),
        Stamina => (&WIND, now),
        ArmStrength | KickPower | PuntPower => (&LIMBS, now),
        _ => (&LEGS, now),
    };
    let at = (clock - 14.0).clamp(0.0, 13.0);
    let k = (at as usize).min(12);
    let grown = clock >= f64::from(PRIME);
    if grown { 0.0 } else { on * (table[k] + (table[k + 1] - table[k]) * (at - k as f64)) }
}

/// Every rating as it should be in his prime. A skill his job doesn't use
/// counts as taught, so the same ratings answer for any position.
pub(crate) fn ratings(p: &Player) -> Attributes {
    let open = p.train.pending();
    // Between two football years the next one is all ahead of him.
    let age = if open { p.age } else { p.age + 1 };
    let a = ahead(p, open, age);
    let g = p.train.ctx(p, None, None);
    let again = LATELY * improved(p) * a.his;
    // Half of how early or late his body runs shows in his growth.
    let legs = if open { p.train.landed(Family::Speed) } else { 0.0 };
    let clock = f64::from(age) + legs - FEBRUARY - 0.5 * p.bloom;
    let uses = Uses::read(p);
    let mut out = p.attributes;
    // What his taught skills start from and the work still to come.
    let mut ahead_of_him: Vec<(Attr, f64, f64, f64, f64)> = Vec::new();
    for key in Attr::ALL {
        let now = p.attributes.get(key);
        // A slump comes back on its own.
        let slump = p.slump.as_deref().map_or(0.0, |s| s.missing(key));
        let then = if drilled(key) {
            let reps = if a.now > 0.0 { g.snaps(key) } else { 1.0 };
            let his = uses.lesson(key).practice;
            let this = set_apart(a.now * reps, a.left * pace_at(age, g.level, g.spot) * g.staff(), g.level) * his;
            let years = this * ripens(key, age) + a.later + a.used * (his - 1.0);
            let work = years + key.profile().experience * a.snaps + ripe_late(key) * a.ripe;
            let work = everyday_year(p.position) * work;
            ahead_of_him.push((key, now + slump, work, a.catches_up + again, a.time));
            everyday(now + slump, work + a.catches_up + again, a.time)
        } else if lived(key) {
            let years = if key == Attr::Motor { a.goes_hard } else { a.settles };
            let work = usual_year(key, p.position) * years;
            if key == Attr::Physicality {
                ahead_of_him.push((key, now + slump, work, 0.0, 0.0));
            }
            everyday(now + slump, work, 0.0)
        } else {
            now + room(key, now, clock)
        };
        out.set(key, then.min(RATING_BOUND));
    }
    // His lessons land by what he brings to them halfway there (`carry`).
    let mut half = p.attributes;
    Attr::ALL.into_iter().for_each(|key| half.set(key, 0.5 * (half.get(key) + out.get(key))));
    let carried = Carried::read(&half, p.position, 0.5 * f64::from(age + age.max(PRIME)), &uses);
    for (key, from, work, more, time) in ahead_of_him {
        out.set(key, everyday(from, work * carried.lands(key) + more, time).min(RATING_BOUND));
    }
    let period = FOCUS_YEAR * (a.now + a.drills) / f64::from(PERIODS);
    let his = f64::from(PERIODS) * (a.now + a.used) / (a.now + a.later).max(1e-9);
    for k in 0..PERIODS {
        // His staff drills what it plays him for while that lasts.
        let uses = if f64::from(k) + 0.5 < his { uses } else { Uses::default() };
        let now = out;
        for (key, share) in drills(p.position, &now, &uses) {
            let units = period * drilled_year(g.level, p.position, share);
            out.set(key, everyday(now.get(key), units * carried.lands(key), 0.0).min(RATING_BOUND));
        }
    }
    // A man who changed positions is still learning the new one.
    if let Some((job, years)) = crate::new_job::learning(p, g.level, age) {
        job.learns(&mut out, years);
    }
    out
}
