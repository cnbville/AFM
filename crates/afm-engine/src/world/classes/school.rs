//! Going to class in high school: the attendance record every high schooler
//! keeps for the semester he is in, rolled every Monday beside the college
//! men's (`classes::week`) and read by the same things. Before, a high
//! school kept none, so a boy who skipped all fall had the grades, the
//! eligibility and the scholarship offers of one who never missed a day.
//!
//! - **How often** (`YEARS`): 16% of tenth graders and 35% of twelfth
//!   graders had skipped a whole day in the last 30 (Monitoring the Future
//!   2003), 11% of eighth graders. More than half of what high schoolers
//!   miss is part of a day, nearly all of it their own doing (Liu, Lee and
//!   Gershenson 2021), and athletes miss about a fifth less than their
//!   classmates (Malkus and Hollon 2026, 262,000 Indiana students). That
//!   comes to 2 days of class in 100 for a freshman and 5 for a senior, of
//!   the 5 to 6 in 100 an athlete is absent for any reason.
//! - **In season** (`SEASON`) they are there more: athletes are absent 5.0%
//!   of the days in their season and 5.9% outside it (the same study).
//! - **What it costs** (`COST`): ten of a class missed take 17% to 18% of a
//!   standard deviation off its grade (Liu, Lee and Gershenson 2021), about
//!   0.2 of a grade point, and a day he skipped is a whole one half the time
//!   and a class or two the rest: 1.2 grade points for a semester with every
//!   day on the record skipped.
//! - **Not charged twice**: only days past what is usual for him, at his
//!   age, count, as in college, and what his ups and downs in class do to
//!   his grades comes out of how they drift (`drift`) and how a grading
//!   period swings (`period`).
//! - **Where it lands**: on the grading period his head coach and the
//!   grades rule read (`period`), on the report card his state's
//!   eligibility check reads (`report_card`), and when the semester ends on
//!   his transcript, one semester among those he has done (`finish`). A
//!   senior's last one is on his final transcript (`qualify::certify`).
//! - **And on his credits** (`credit`): past what his state or his school
//!   board lets him miss, he gets no credit for the class unless he makes the
//!   hours up.
//!
//! The school year is his state's (`anchors::hs_semester`). The sizes are
//! Claude's, proposed, not confirmed.

pub mod credit;

use std::collections::HashMap;

use rayon::prelude::*;

use super::{Going, HALL, SPREAD, WEEK, chance, heed, makeup};
use crate::calendar::{Date, anchors};
use crate::rng::clamp;
use crate::same::Same;
use crate::training::rules::Tier;
use crate::world::grades::{TermKind, term_seed};
use crate::world::season::key_uniform;
use crate::world::{Person, Stage, World};

/// The share of his days of class a boy of a usual makeup skips, from his
/// freshman year to his senior one.
pub const YEARS: [f64; 4] = [0.018, 0.022, 0.033, 0.047];
/// The average boy's, over the four classes.
pub const USUAL: f64 = 0.03;
/// In the fall, his season, and in the spring.
const SEASON: [f64; 2] = [0.92, 1.08];
/// What missing every class takes off a semester, in grade points.
pub(super) const COST: f64 = 1.2;
/// A report card is read on four weeks of class at least: a day skipped in
/// the first week isn't a fifth of it.
const REPORT_DAYS: f64 = 20.0;
/// How far a boy's grades drift in a year for everything but class, a
/// standard deviation, with the class in it (`World::life_events`).
const DRIFT: f64 = 0.05;
const LEAST_DRIFT: f64 = 0.02;

/// His semester in class so far, small enough for every high schooler to
/// keep one (`Going` is what everything reads).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(from = "Row", into = "Row")]
pub struct School {
    /// The week rolled last.
    monday: Date,
    /// Days skipped past what is usual for him.
    over: f32,
    /// The semester: its fall's year twice, one more in the spring. 0 before
    /// his first.
    term: i16,
    /// What class cost his last semester, in hundredths of a grade point.
    last: i16,
    class: [u8; 2],
    hall: [u8; 2],
    days: u8,
    missed: u8,
    owes: bool,
}

/// How a file holds it: in order, without names, for a million boys.
type Row = (Date, f32, i16, i16, [u8; 2], [u8; 2], u8, u8, bool);

impl From<Row> for School {
    fn from((monday, over, term, last, class, hall, days, missed, owes): Row) -> School {
        School { monday, over, term, last, class, hall, days, missed, owes }
    }
}

impl From<School> for Row {
    fn from(s: School) -> Row {
        (s.monday, s.over, s.term, s.last, s.class, s.hall, s.days, s.missed, s.owes)
    }
}

fn term(season: i32, kind: TermKind) -> i16 {
    (season * 2 + i32::from(kind != TermKind::Fall)) as i16
}

impl School {
    /// Nothing on it: no high schooler, or one who hasn't started.
    pub fn is_none(&self) -> bool {
        self.term == 0
    }

    /// The semester on it, by its fall's year.
    fn semester(&self) -> (i32, TermKind) {
        let t = i32::from(self.term);
        (t.div_euclid(2), if t.rem_euclid(2) == 0 { TermKind::Fall } else { TermKind::Spring })
    }

    /// The record as everything reads it.
    pub(super) fn open(&self) -> Option<Going> {
        if self.days == 0 {
            return None;
        }
        let (season, kind) = self.semester();
        Some(Going {
            season: season as i16,
            kind,
            monday: self.monday,
            class: self.class,
            hall: self.hall,
            days: self.days,
            missed: self.missed,
            over: self.over,
            owes: self.owes,
            ..Going::default()
        })
    }

    /// What class is costing him this semester, in grade points, as a
    /// report card out today reads it.
    fn cost(&self) -> f64 {
        COST * f64::from(self.over) / f64::from(self.days).max(REPORT_DAYS)
    }

    /// What class cost his last semester, in grade points.
    pub fn last_cost(&self) -> f64 {
        f64::from(self.last) / 100.0
    }

    #[cfg(test)]
    pub(crate) fn set_over(&mut self, over: f32) {
        self.over = over;
    }

    #[cfg(test)]
    pub(crate) fn set_missed(&mut self, missed: u8) {
        self.missed = missed;
    }
}

/// A high school's state, for its school year.
pub fn code(w: &World, h: usize) -> Option<&str> {
    let s = w.high_schools.get(h)?.state;
    w.states.get(s).map(|s| s.code.as_str())
}

/// The semester in session at a high school on a day.
pub fn term_at(w: &World, h: usize, d: Date) -> Option<(i32, TermKind)> {
    let (season, spring) = anchors::hs_semester(code(w, h), d)?;
    Some((season, if spring { TermKind::Spring } else { TermKind::Fall }))
}

/// The day a semester began there.
pub(super) fn began(w: &World, h: usize, season: i32, kind: TermKind) -> Date {
    if kind == TermKind::Fall { anchors::hs_year_start(code(w, h), season) } else { Date::ymd(season + 1, 1, 6) }
}

/// His year in high school that school year, 0 a freshman.
pub(super) fn year(p: &Person, season: i32) -> usize {
    (3 - (p.class_of - (season + 1))).clamp(0, 3) as usize
}

/// The share of his days of class he usually skips that semester.
pub(super) fn usual(p: &Person, season: i32, kind: TermKind) -> f64 {
    YEARS[year(p, season)] * SEASON[usize::from(kind != TermKind::Fall)] * makeup(p)
}

/// The variance his ups and downs in class put on a semester's grades, for
/// a man who usually skips `u` of `days` days, `part` of them on the record.
pub(super) fn moves(cost: f64, u: f64, part: f64, days: f64) -> f64 {
    let spread = (SPREAD * SPREAD).same_exp() - 1.0;
    cost * cost * (u * u * spread * part * part + u * (1.0 - u) * part / days)
}

/// A state's week: its semester and the days it holds class.
struct Open {
    season: i32,
    kind: TermKind,
    on: Vec<u8>,
    seed: u64,
}

/// Monday: every high schooler's days of class for the week ahead, and the
/// semester behind him on his transcript once it is over.
pub(super) fn week(w: &mut World, monday: Date, homes: &HashMap<u32, f64>, held: &[u32]) {
    let open: Vec<Option<Open>> = w
        .states
        .iter()
        .map(|s| {
            let code = Some(s.code.as_str());
            let on: Vec<u8> = (0..WEEK).filter(|&k| anchors::hs_class_on(code, monday.add(k.into()))).collect();
            let (season, spring) = anchors::hs_semester(code, monday.add((*on.first()?).into()))?;
            let kind = if spring { TermKind::Spring } else { TermKind::Fall };
            Some(Open { season, kind, on, seed: term_seed(w, season, kind) })
        })
        .collect();
    let state: Vec<usize> = w.high_schools.iter().map(|h| h.state).collect();
    let pulls: Vec<(f64, f64)> = if open.iter().all(Option::is_none) {
        Vec::new()
    } else {
        // A year on, what he was told is forgotten.
        w.folk.school_told.retain(|_, t| t.on.days_to(monday) < heed::YEAR);
        let firm = heed::Firm::schools(w);
        let world: &World = w;
        world.people.par_iter().map(|p| heed::school_pull(world, &firm, p, monday)).collect()
    };
    let rules: Vec<_> = (0..w.high_schools.len()).map(|h| credit::rule(w, h)).collect();
    let now: Vec<Option<i16>> = open.iter().map(|t| t.as_ref().map(|t| term(t.season, t.kind))).collect();
    credit::week(w, monday, &rules, &now, &pulls, homes);
    let seed = w.options.seed;
    let week = (monday.0 as u64 & 0xFFFF) << 8;
    w.people.par_iter_mut().enumerate().for_each(|(i, p)| {
        if p.stage != Stage::HighSchool {
            if !p.cal.hs_going.is_none() {
                p.cal.hs_going = School::default();
            }
            return;
        }
        let now = state.get(p.hs).and_then(|&s| open.get(s)).and_then(Option::as_ref);
        let mut r = p.cal.hs_going;
        if r.days > 0 && now.is_none_or(|t| term(t.season, t.kind) != r.term) {
            finish(p, now.is_some());
            r = p.cal.hs_going;
        }
        let Some(t) = now else { return };
        let this = term(t.season, t.kind);
        if r.term == this && r.monday == monday && r.days > 0 {
            return;
        }
        if r.term != this {
            r = School { term: this, last: r.last, ..School::default() };
        }
        let id = p.player.id;
        let home = homes.get(&id).copied().unwrap_or(0.0);
        let held = held.binary_search(&id).is_ok();
        let mut pull = pulls.get(i).copied().unwrap_or_default();
        pull.0 += credit::nudge(p, &r, rules[p.hs], seed);
        let usual = usual(p, t.season, t.kind);
        let class_day = chance(p, usual, home, held, pull.0, t.seed);
        let hall_day = chance(p, usual, home, held, pull.1, t.seed);
        r.owes = crate::training::seat::study_flag(Tier::High, None, t.season, p.bg.gpa, 0, false);
        let (mut class, mut hall) = (0u8, 0u8);
        for &k in &t.on {
            let key = t.seed ^ week << 16 ^ u64::from(k);
            if key_uniform(key ^ 0x00C1_A700, u64::from(id)) < class_day.now {
                class |= 1 << k;
            }
            if r.owes && key_uniform(key ^ 0x00C1_A800, u64::from(id)) < hall_day.now {
                hall |= 1 << k;
            }
        }
        let last = if r.monday.days_to(monday) == 7 { (r.class[0], r.hall[0]) } else { (0, 0) };
        let n = t.on.len() as f64;
        r.monday = monday;
        r.class = [class, last.0];
        r.hall = [hall, last.1];
        r.days = r.days.saturating_add(t.on.len() as u8);
        r.missed = r.missed.saturating_add(class.count_ones() as u8);
        r.over += (f64::from(class.count_ones()) - n * class_day.usual) as f32;
        if r.owes {
            let over = f64::from(hall.count_ones()) - n * hall_day.usual;
            p.bg.gpa = clamp(p.bg.gpa - HALL * over, 0.0, 4.0);
        }
        p.cal.hs_going = r;
    });
}

/// The semester is over: what class cost it goes on his transcript, one
/// semester among those he has done. A senior's last stays open for his
/// final transcript (`qualify::certify`), unless a new school year began
/// for him (`more`).
fn finish(p: &mut Person, more: bool) {
    let r = p.cal.hs_going;
    let (season, kind) = r.semester();
    let done = 2 * year(p, season) + if kind == TermKind::Fall { 1 } else { 2 };
    if done == 8 && !more {
        return;
    }
    let cost = COST * f64::from(r.over) / f64::from(r.days.max(1));
    p.bg.gpa = clamp(p.bg.gpa - cost / done as f64, 0.0, 4.0);
    let last = (100.0 * cost).round() as i16;
    p.cal.hs_going = School { term: r.term, last, ..School::default() };
}

/// What class costs a boy's grading period in progress, and how far the
/// period still swings around his level for everything else, of `swing`.
pub(crate) fn period(p: &Person, swing: f64) -> (f64, f64) {
    let r = &p.cal.hs_going;
    if p.stage != Stage::HighSchool || r.days == 0 {
        return (0.0, swing);
    }
    let (season, kind) = r.semester();
    let days = f64::from(r.days);
    let ups = moves(COST, usual(p, season, kind), (days / REPORT_DAYS).min(1.0), days.max(REPORT_DAYS));
    (r.cost(), (swing * swing - ups).max(0.0).sqrt())
}

/// The GPA his state's eligibility check reads: his level less what class
/// cost the grades on it, this semester's on a report card in season, last
/// semester's where those decide (`last`).
pub(crate) fn report_card(p: &Person, last: bool) -> f64 {
    let r = &p.cal.hs_going;
    p.bg.gpa - if last { r.last_cost() } else { r.cost() }
}

/// How far his grades drift in the year after `season`'s fall for
/// everything but class, whose part his semesters already took (`finish`).
pub(crate) fn drift(p: &Person, season: i32) -> f64 {
    let done = 2 * year(p, season);
    let class = |kind: TermKind, n: usize| {
        let n = n as f64;
        moves(COST, usual(p, season, kind), 1.0, 88.0) / (n * n)
    };
    let took = class(TermKind::Fall, done + 1) + class(TermKind::Spring, done + 2);
    (DRIFT * DRIFT - took).max(LEAST_DRIFT * LEAST_DRIFT).sqrt()
}
