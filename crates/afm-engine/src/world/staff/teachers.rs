//! A high school head coach leaves on his own (high school coaches quit
//! coaching, 2026-12-25). He is a teacher first: his salary, his pension and
//! his next step up are the school's, not football's, and the head job adds
//! a stipend and every evening of the fall. So he has three ways out no
//! college coach has, and before this the world gave him none of them:
//!
//! - **The pension**: thirty years in the schools is a full pension, years
//!   before the 60 at which the carousel starts retiring everyone.
//! - **School administration**: assistant principal, principal or the
//!   district's athletic director, the usual next step for a teacher who
//!   leads people well.
//! - **Stepping down to teach**: he keeps his job and his house and gives up
//!   the football part, when the stress and the evenings away from his
//!   children cost more than the stipend is worth to him.
//!
//! Real counts: `data/real-world/hs_coach_changes.json` (Texas 2025: of 235
//! new head coaches at least 33 took over from a man who retired and 18 from
//! one who moved into administration; Georgia 2026). How many step down to
//! teach is not counted anywhere I found. Every size here is proposed, not
//! confirmed.

use super::*;
use crate::same::Same;
use crate::world::coach::{Away, Road, level_ability};
use crate::world::folk::coach_life;

/// Why his stint ended when he moved into the school's or the district's
/// administration, for good.
pub const ADMINISTRATION: &str = "left for a school administration job";

/// What a man who stepped down to teach does now, in words.
pub const TEACHING: &str = "Teaching, not coaching";

/// What a retired coach does now when he left coaching for another job in
/// his school, by why his last stint ended. None for a man who retired
/// outright, or is past a teacher's working years too.
pub fn now(co: &Coach) -> Option<&'static str> {
    if co.age >= 66 {
        return None;
    }
    let last = co.history.last().filter(|s| matches!(s.employer, Employer::HighSchool(_)))?;
    match last.ended {
        ADMINISTRATION => Some("In school administration"),
        w if w.starts_with("stepped away") => Some(TEACHING),
        _ => None,
    }
}

/// Whether he gave up coaching to teach and isn't ready to come back.
pub fn teaching(w: &World, c: usize) -> bool {
    roads::of(w, c).is_some_and(|a| a.road == Road::Teaching) && roads::sitting_out(w, c)
}

/// Years in the schools that earn a teacher a full pension at any age (30
/// in Georgia and most states; Texas adds age and service to 80).
const PENSION_YEARS: i32 = 30;
/// A year's chance he takes it, between then and the carousel's own
/// retirements, which start at 60 with 4%.
const PENSION: f64 = 0.03;

/// A year's chance a head coach at the age it happens most, of typical
/// leadership, moves into administration.
const ADMIN: f64 = 0.017;
/// The age assistant principals and athletic directors are named most, and
/// how far either side of it still counts.
const ADMIN_AGE: f64 = 44.0;
const ADMIN_SPREAD: f64 = 10.0;

/// Stepping down to teach, in logits a year: a man of typical stress and
/// character with nobody at home.
const STEP: f64 = -5.05;
/// The stress he has carried all season (`coach_life::Strain`, 0 to 1): the
/// losing, the seat and his home are in it already.
const STEP_STRESS: f64 = 4.0;
/// The stress a typical high school head coach carries into January.
const TYPICAL_STRESS: f64 = 0.4;
/// Each child of school age at home: he misses their games for his own.
const STEP_CHILD: f64 = 0.3;
/// A point of ambition over 10, and one of temper.
const STEP_AMBITION: f64 = -0.08;
const STEP_TEMPER: f64 = 0.04;
/// Each season in the chair, up to fifteen.
const STEP_SEASON: f64 = 0.03;
/// A job that is a coach's salary, not a stipend on a teacher's
/// (`school::coaching_salary`): stepping down costs him real money.
const STEP_SALARY: f64 = -0.8;
/// Of the men who step down, the share who never coach again; the others
/// take calls again after a season or more, as a fired coach who sits out
/// does.
const FOR_GOOD: f64 = 0.5;

/// Years he has taught: since 23, less the years on college and pro staffs.
fn service(w: &World, c: usize) -> i32 {
    let co = &w.coaches[c];
    let away: i32 = co
        .history
        .iter()
        .filter(|s| !matches!(s.employer, Employer::HighSchool(_)))
        .map(|s| (s.to - s.from).max(1))
        .sum();
    co.age as i32 - 23 - away
}

/// Children of school age who live with him, up to three.
fn at_home(w: &World, c: usize) -> f64 {
    let home = coach_life::household(w, c);
    let season = cycle_year(w);
    let school_age = |b: i32| (5..=17).contains(&(season - b)) && home.at_home(b, season);
    home.kids.iter().filter(|&&b| school_age(b)).count().min(3) as f64
}

/// What the job has taken out of him, in the logits of stepping down: the
/// stress he carries against the typical head coach's, and his seasons in
/// the chair.
fn worn(w: &World, c: usize, job: Job) -> f64 {
    let stress = coach_life::carried(w, &w.coaches[c], job) as f64;
    STEP_STRESS * (stress - TYPICAL_STRESS) + STEP_SEASON * (job.season_no(cycle_year(w)) - 1).min(15) as f64
}

/// The year's chance of each way out for the head coach of school `s`: the
/// pension, administration, stepping down to teach.
pub fn chances(w: &World, c: usize, s: usize, job: Job) -> [f64; 3] {
    let co = &w.coaches[c];
    let school = &w.high_schools[s];
    let taught = service(w, c);
    let pension = if !school.private && co.age < 60 && taught >= PENSION_YEARS { PENSION } else { 0.0 };

    // Districts promote the teacher who runs his building well: discipline,
    // the people in it and the people he knows, against the typical high
    // school coach. A big school has more such posts. The man who wants a
    // college job isn't looking at them.
    let ab = co.measured();
    let typical = level_ability(CoachTier::HighSchool).0;
    let leads = (ab.discipline + ab.relationships + w.coaches[c].contacts) / 3.0 - typical;
    let age = (co.age as f64 - ADMIN_AGE) / ADMIN_SPREAD;
    let administration = ADMIN
        * (-age * age).same_exp()
        * (0.2 * leads).same_exp()
        * clamp((school.enrollment as f64 / 1000.0).same_powf(0.25), 0.6, 1.4)
        * clamp(taught as f64 / 10.0, 0.0, 1.0)
        * (-0.06 * (co.personality.ambition - 10.0)).same_exp();

    let salary = if school::coaching_salary(w, s) { STEP_SALARY } else { 0.0 };
    let x = STEP
        + worn(w, c, job)
        + STEP_CHILD * at_home(w, c)
        + STEP_AMBITION * (co.personality.ambition - 10.0)
        + STEP_TEMPER * (co.personality.temper - 10.0)
        + salary;
    [pension, administration.min(0.25), 1.0 / (1.0 + (-x).same_exp())]
}

/// Whether the head coach of school `s` leaves on his own this winter, and
/// why. Keyed, so no shared draw moves.
pub(super) fn leaves(w: &World, c: usize, s: usize, job: Job) -> Option<&'static str> {
    let [pension, administration, step] = chances(w, c, s, job);
    let seed = w.options.seed as u64 ^ 0x07EA_C4E5 ^ ((w.year as u64) << 32);
    let u = |k: u64| crate::world::season::key_uniform(seed ^ (k << 56), c as u64);
    if u(1) < pension {
        Some(roads::RETIRED)
    } else if u(2) < administration {
        Some(ADMINISTRATION)
    } else if u(3) < step {
        // What weighed most: his children, or the job itself.
        Some(if STEP_CHILD * at_home(w, c) > worn(w, c, job) { SUMMER_FAMILY } else { "stepped away, burned out" })
    } else {
        None
    }
}

/// What a man who has just left on his own does next: retired and
/// administrators are done; one who stepped down teaches, half of them for
/// good and half until they miss it.
pub(crate) fn after(w: &mut World, c: usize, why: &str) {
    let seed = w.options.seed as u64 ^ 0x07EA_C4E6 ^ ((w.year as u64) << 32);
    let u = |k: u64| crate::world::season::key_uniform(seed ^ (k << 56), c as u64);
    let done = why == ADMINISTRATION || why == roads::RETIRED || u(1) < FOR_GOOD;
    if done {
        w.coaches[c].retired = true;
    } else {
        let back = cycle_year(w) + roads::seasons_out(|k| u(2 + k));
        w.coaches[c].away = Some(Away { road: Road::Teaching, since: w.today, back });
    }
}
