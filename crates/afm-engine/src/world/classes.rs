//! Going to class: one attendance record a student a term, rolled every
//! Monday for the week ahead (`week`) and read by everything that asks. His
//! term's grades take what he missed (`grades::draw`), the academic adviser
//! tells you of a class only when he really skipped it (`folk::building`),
//! your class checkers and every other coach's report only men the record
//! has missing (`folk::rules`), and a study hall he isn't at gives him
//! nothing. Before, each of those had its own idea of who skipped, and no
//! skipped class reached his grades.
//!
//! - **How often** (`Chance`): football players miss 1.2 (FBS), 1.3 (FCS),
//!   1.4 (Division II) and 0.9 (Division III) classes a week in season for
//!   any reason, travel included, and 8% to 13% of them more than three
//!   (NCAA GOALS study, 2025). About half of that is his own doing: 6% of
//!   his days of class at a usual makeup (`USUAL`), more in some men's terms
//!   and less in others' (`SPREAD`), when he is low, in trouble or something
//!   is wrong at home. In a term he has stopped going (`grades::lost`) he
//!   skips most of them.
//! - **What it costs** (`COST`): a term with every class missed would stand
//!   1.5 grade points under his level. Ten points of attendance move an exam
//!   by 0.17 of a standard deviation (Dobkin, Gil and Marion 2010), about
//!   0.15 of a grade point; attendance and grades go together at 0.44, and
//!   only weakly with who he is (Crede, Roch and Kieszczynka 2010).
//! - **Not charged twice**: how often a man like him usually misses is
//!   already in the level his terms are drawn around, so only what he misses
//!   past that counts; and how a term swings (`grades::TERM_SWING`) already
//!   held the terms he went to class more or less than usual, so that part
//!   comes out of the swing (`Class`). The average term, and how far terms
//!   spread, stay where they were. What home, his mood or trouble add is a
//!   real cost on top. A term he stopped going to class has its own price
//!   (`grades::LOST`), charged alone.
//!
//! - **What gets him back** (`heed`): his head coach's class rule, a warning
//!   or a punishment for skipping, as far as he listens to him, and his own
//!   word that he'll go (`training::word`), as far as he keeps it.
//!
//! - **High schoolers keep the same record** with their own numbers, in
//!   their state's school year (`school`), and in summer school (`summers`).
//!
//! Every team's men follow the same rule, yours and every other. The sizes
//! are Claude's, proposed, not confirmed.

pub mod heed;
pub mod school;
pub mod summers;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use rayon::prelude::*;

use super::folk::Team;
use super::grades::{self, TERM_SWING, TermKind};
use super::season::{key_normal, key_uniform};
use super::{Person, Stage, World};
use crate::calendar::Date;
use crate::player::Trait;
use crate::rng::clamp;
use crate::same::Same;
use crate::training::rules::Tier;

/// The share of his days of class a man of a usual makeup skips.
pub const USUAL: f64 = 0.06;
/// How far one man's terms differ (a standard deviation, on a log scale).
const SPREAD: f64 = 0.9;
/// What trouble at home adds to a day's chance, a point for a point of what
/// it takes from his own hours (`hours::homes`: 0.3 the week a parent dies,
/// fading over three months). First-year men who lose someone close average
/// 2.41 that term against 2.74 (Servaty-Seib and Hamilton 2006).
const HOME: f64 = 1.0;
/// Most he skips while he hasn't stopped going, and what he skips once he has.
const MOST: f64 = 0.6;
const STOPPED: f64 = 0.7;
/// What missing every class takes off a term, in grade points.
const COST: f64 = 1.5;
/// The least a term swings for everything else.
const LEAST_SWING: f64 = 0.1;
/// What one study hall is worth to a man who has to be there, in grade
/// points on his academic level.
pub const HALL: f64 = 0.003;
/// Days of class in a week.
const WEEK: u8 = 5;

/// His term in class so far: a bit a day, Monday first.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Going {
    /// The term, by its fall's year.
    pub season: i16,
    pub kind: TermKind,
    /// The week rolled last.
    pub monday: Date,
    /// The days he skipped class that week, and the week before.
    pub class: [u8; 2],
    /// The days he wasn't at the study hall he had to be at.
    pub hall: [u8; 2],
    /// Days of class on the record, and how many he skipped.
    pub days: u8,
    pub missed: u8,
    /// Days skipped past what is usual for him.
    pub over: f32,
    /// What his coaches did to how often he skips this week, on a log
    /// scale: their class rule and what he was last told (`heed`).
    pub pull: f32,
    /// The last time he was told off or punished for skipping.
    pub told: Option<heed::Told>,
    /// He has to be at study hall this term.
    pub owes: bool,
    /// Grade points a tutor and study hall of his own have put on this term
    /// so far (`training::word`).
    pub help: f32,
    /// Summer school's sessions he signed up for, a bit each (`summer`).
    pub sessions: u8,
}

impl Going {
    /// The days he skipped (class, study hall) in the week that starts on
    /// `monday`.
    pub fn in_week(&self, monday: Date) -> (u8, u8) {
        match monday.days_to(self.monday) {
            0 => (self.class[0], self.hall[0]),
            7 => (self.class[1], self.hall[1]),
            _ => (0, 0),
        }
    }

    /// The share of his days of class he skipped.
    pub fn share(&self) -> f64 {
        f64::from(self.missed) / f64::from(self.days.max(1))
    }

    /// In words, for his page and the academic staff's report.
    pub fn words(&self) -> String {
        format!("skipped {} of {} days of class{}", self.missed, self.days, self.since())
    }

    /// How he has gone since he was last told off or punished this term.
    fn since(&self) -> String {
        let Some(t) = self.told.filter(|t| t.days > 0 && t.days < self.days && t.missed <= self.missed) else {
            return String::new();
        };
        let how = if t.hard == 0 { "talked to" } else { "punished" };
        let on = crate::calendar::short_text(t.on);
        format!(", {} of {} since he was {how} on {on}", self.missed - t.missed, self.days - t.days)
    }
}

/// His record at the level he is at: a college man's, or a high schooler's
/// (`school`), the one he was in class for last. `now` adds what a high
/// schooler was last told.
pub fn of(p: &Person) -> Option<Going> {
    match (p.stage, p.cal.going) {
        (Stage::HighSchool, None) => p.cal.hs_going.open(),
        (Stage::HighSchool, Some(summer)) => match p.cal.hs_going.open() {
            Some(g) if g.monday >= summer.monday => Some(g),
            _ => Some(summer),
        },
        (_, going) => going,
    }
}

/// His record for a term, when there is one.
pub fn in_term(p: &Person, season: i32, kind: TermKind) -> Option<Going> {
    // A high schooler's summer school doesn't hide the spring behind it.
    let g = match p.stage {
        Stage::HighSchool if kind != TermKind::Summer => p.cal.hs_going.open(),
        _ => p.cal.going,
    };
    g.filter(|g| i32::from(g.season) == season && g.kind == kind && g.days > 0)
}

/// The term in session for him today, at his school.
pub fn term_now(w: &World, p: &Person) -> Option<(i32, TermKind)> {
    match p.stage {
        Stage::HighSchool => school::term_at(w, p.hs, w.today),
        Stage::College => grades::term_on(w.today),
        _ => None,
    }
}

/// His record for the term in session, with what he was last told.
pub fn now(w: &World, p: &Person) -> Option<Going> {
    let (season, kind) = term_now(w, p)?;
    let mut g = in_term(p, season, kind)?;
    if p.stage == Stage::HighSchool {
        let from = school::began(w, p.hs, season, kind);
        g.told = w.folk.school_told.get(&p.player.id).filter(|t| t.on >= from && heed::stands(w, p, t)).copied();
    }
    Some(g)
}

/// Whether he skips enough for the academic staff to call it a problem: 15%
/// of his days in college; in high school, where a tenth of the days makes
/// a student chronically absent, 10%.
pub fn a_lot(p: &Person, g: &Going) -> bool {
    g.share() >= if p.stage == Stage::HighSchool { 0.1 } else { grades::CUTS_A_LOT }
}

/// The daily chance he skips.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Chance {
    /// A man of his makeup's, over his terms.
    usual: f64,
    /// This week.
    now: f64,
}

/// What his makeup does to how often he skips, and to a term he stops
/// going altogether: 1 at a usual work ethic and professionalism.
pub(super) fn makeup(p: &Person) -> f64 {
    let t = &p.player.personality;
    let work = clamp(1.0 - 0.08 * (t.work_ethic - 10.0), 0.4, 1.8);
    work * clamp(1.0 - 0.05 * (t.traits.get(Trait::Professionalism) - 10.0), 0.6, 1.5)
}

/// What a low mood and trouble do to it.
pub(super) fn lately(p: &Person) -> f64 {
    let trouble = if p.cal.trouble || p.on_notice { 2.0 } else { 1.0 };
    (1.0 + (-f64::from(p.mood)).max(0.0)) * trouble
}

/// `usual` is a man of his makeup's, and `pull` what his coaches do to it
/// (`heed::pull`), on a log scale; what home adds is past their reach.
fn chance(p: &Person, usual: f64, home: f64, held: bool, pull: f64, term: u64) -> Chance {
    let usual = usual * if held { grades::HELD_LOST } else { 1.0 };
    let z = key_normal(term ^ (0xC1A6 << 8), u64::from(p.player.id));
    let this = (SPREAD * z - SPREAD * SPREAD / 2.0).same_exp();
    Chance { usual, now: clamp(usual * this * lately(p) * pull.same_exp() - HOME * home.min(0.0), 0.0, MOST) }
}

/// Monday: every student's days of class for the week ahead.
pub(crate) fn week(w: &mut World, monday: Date) {
    let homes = crate::training::hours::homes(w, monday);
    let held = grades::held_ids(w);
    // College summer school starts while some states' schools are still in.
    match grades::session_on(monday) {
        Some(k) => summer(w, monday, k, &homes),
        None => college(w, monday, &homes, &held),
    }
    school::week(w, monday, &homes, &held);
    summers::week(w, monday, &homes);
}

/// Every college man's.
fn college(w: &mut World, monday: Date, homes: &HashMap<u32, f64>, held: &[u32]) {
    let on: Vec<u8> = (0..WEEK).filter(|&k| grades::term_on(monday.add(k.into())).is_some()).collect();
    let Some((season, kind)) = on.first().and_then(|&k| grades::term_on(monday.add(k.into()))) else { return };
    let seed = grades::term_seed(w, season, kind);
    let week = (monday.0 as u64 & 0xFFFF) << 8;
    let sup = grades::supports(w);
    let firm = heed::Firm::all(w);
    let world: &World = w;
    let pulls: Vec<(f64, f64)> = world.people.par_iter().map(|p| heed::pull(world, &firm, p, monday)).collect();
    let programs = &w.programs;
    w.people.par_iter_mut().zip(pulls).for_each(|(p, pull)| {
        let (Stage::College, Some(c)) = (p.stage, p.college) else { return };
        let id = p.player.id;
        let held = held.binary_search(&id).is_ok();
        let home = homes.get(&id).copied().unwrap_or(0.0);
        let year = super::eligibility::school_year(p, season);
        let first = grades::no_term_yet(p) && year <= 1;
        let owes = crate::training::seat::study_flag(
            Tier::College,
            Some(programs[c].division),
            season,
            grades::gpa(p),
            year,
            first,
        );
        // What he was told goes with him into the next term.
        let told = p.cal.going.and_then(|g| g.told).map(|t| heed::Told { days: 0, missed: 0, ..t });
        let new = Going { season: season as i16, kind, told, ..Going::default() };
        let mut g = in_term(p, season, kind).unwrap_or(new);
        // A man who changed schools keeps his week: one record, wherever he is.
        if g.monday == monday && g.days > 0 {
            return;
        }
        g.pull = pull.0 as f32;
        g.owes = owes;
        p.cal.going = Some(g);
        let usual = USUAL * makeup(p);
        let (mut ch, mut at_hall) =
            (chance(p, usual, home, held, pull.0, seed), chance(p, usual, home, held, pull.1, seed));
        if grades::lost(p, grades::support_for(&sup, c, p), held, seed) {
            (ch.now, at_hall.now) = (STOPPED, STOPPED);
        }
        let last = if g.monday.days_to(monday) == 7 { (g.class[0], g.hall[0]) } else { (0, 0) };
        let (mut class, mut hall) = (0u8, 0u8);
        for &k in &on {
            let key = seed ^ week << 16 ^ u64::from(k);
            if key_uniform(key ^ SKIPS, u64::from(id)) < ch.now {
                class |= 1 << k;
            }
            if owes && key_uniform(key ^ 0x00C1_A800, u64::from(id)) < at_hall.now {
                hall |= 1 << k;
            }
        }
        let n = on.len() as f64;
        g.monday = monday;
        g.class = [class, last.0];
        g.hall = [hall, last.1];
        g.days = g.days.saturating_add(on.len() as u8);
        g.missed = g.missed.saturating_add(class.count_ones() as u8);
        g.over += (f64::from(class.count_ones()) - n * ch.usual) as f32;
        p.cal.going = Some(g);
        if owes {
            let over = f64::from(hall.count_ones()) - n * ch.usual;
            p.bg.gpa = clamp(p.bg.gpa - HALL * over, 0.0, 4.0);
        }
    });
}

/// The draw behind a day of class he skips.
const SKIPS: u64 = 0x00C1_A700;

/// Monday in session `k` of summer school: the men who gave their head coach
/// their word to go (`training::word`). Each signs up on a session's first
/// day or doesn't, and one who did goes to class or skips it as in any term,
/// on the same record. A man who only has to make up hours or his GPA takes
/// his classes as before (`grades::summer`) and keeps no record.
fn summer(w: &mut World, monday: Date, k: u8, homes: &HashMap<u32, f64>) {
    let sworn = crate::training::word::summer_men(w, monday);
    if sworn.is_empty() {
        return;
    }
    let season = monday.year() - 1;
    let seed = grades::term_seed(w, season, TermKind::Summer);
    let week = (monday.0 as u64 & 0xFFFF) << 8;
    let sup = grades::supports(w);
    let firm = heed::Firm::all(w);
    for i in sworn {
        let p = &w.people[i];
        let (Stage::College, Some(c)) = (p.stage, p.college) else { continue };
        let last = p.cal.going.filter(|g| i32::from(g.season) == season && g.kind == TermKind::Summer);
        let mut g = last.unwrap_or(Going {
            season: season as i16,
            kind: TermKind::Summer,
            told: p.cal.going.and_then(|g| g.told).map(|t| heed::Told { days: 0, missed: 0, ..t }),
            ..Going::default()
        });
        if g.monday == monday {
            continue;
        }
        if monday == grades::session(monday.year(), k).0 && crate::training::word::signs_up(w, i, monday) {
            g.sessions |= 1 << k;
        }
        let before = if g.monday.days_to(monday) == 7 { g.class[0] } else { 0 };
        (g.monday, g.class, g.hall) = (monday, [0, before], [0, 0]);
        if g.sessions & (1 << k) != 0 {
            let id = u64::from(p.player.id);
            g.pull = heed::pull(w, &firm, p, monday).0 as f32;
            w.people[i].cal.going = Some(g);
            let p = &w.people[i];
            let home = homes.get(&p.player.id).copied().unwrap_or(0.0);
            let mut ch = chance(p, USUAL * makeup(p), home, false, f64::from(g.pull), seed);
            if grades::lost(p, sup.get(c).map_or(0.5, |s| s[0]), false, seed) {
                ch.now = STOPPED;
            }
            for day in 0..WEEK {
                if key_uniform(seed ^ week << 16 ^ u64::from(day) ^ SKIPS, id) < ch.now {
                    g.class[0] |= 1 << day;
                }
            }
            let missed = g.class[0].count_ones() as u8;
            g.days = g.days.saturating_add(WEEK);
            g.missed = g.missed.saturating_add(missed);
            g.over += (f64::from(missed) - f64::from(WEEK) * ch.usual) as f32;
        }
        w.people[i].cal.going = Some(g);
    }
}

/// How many of the summer sessions at the end of academic year `season` he
/// signed up for on his word.
pub(super) fn summer_sessions(p: &Person, season: i32) -> u8 {
    in_term(p, season, TermKind::Summer).map_or(0, |g| g.sessions.count_ones() as u8)
}

/// The share of their days of class a program's men have skipped this term,
/// and the men at its level (a high school's state), for the Rules tab.
/// None out of term.
pub fn skipped(w: &World, team: Team) -> Option<(f64, f64)> {
    let (stage, (season, kind)) = match team {
        Team::College(_) => (Stage::College, grades::term_on(w.today)?),
        Team::High(h) => (Stage::HighSchool, school::term_at(w, h, w.today)?),
        _ => return None,
    };
    // Its place, and the group it is read beside.
    let place = |p: &Person| if stage == Stage::College { p.college } else { Some(p.hs) };
    let group = |k: usize| match team {
        Team::College(_) => w.programs.get(k).map(|x| x.division as usize),
        _ => w.high_schools.get(k).map(|x| x.state),
    };
    let (Team::College(me) | Team::High(me)) = team else { return None };
    let level = group(me)?;
    let (mut own, mut all) = ([0u32; 2], [0u32; 2]);
    for p in w.people.iter().filter(|p| p.stage == stage) {
        let Some(c) = place(p).filter(|&c| group(c) == Some(level)) else { continue };
        let Some(g) = in_term(p, season, kind) else { continue };
        for n in [Some(&mut all), (c == me).then_some(&mut own)].into_iter().flatten() {
            n[0] += u32::from(g.missed);
            n[1] += u32::from(g.days);
        }
    }
    let share = |n: [u32; 2]| f64::from(n[0]) / f64::from(n[1]);
    (own[1] > 0).then(|| (share(own), share(all)))
}

/// What going to class, and help with it, did to a term: grade points off
/// his level (under 0 on top of it), and how
/// far the term still swings for everything else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Class {
    pub(super) cost: f64,
    pub(super) swing: f64,
}

impl Class {
    /// Nothing on the record: a summer term he only makes up hours in, a save
    /// from before it.
    pub(super) const NONE: Class = Class { cost: 0.0, swing: TERM_SWING };

    /// His record in a term of `days` days of class. The days not on it
    /// (the rest of a term in progress) stand at his usual.
    pub(super) fn of(p: &Person, season: i32, kind: TermKind, days: f64) -> Class {
        let Some(g) = in_term(p, season, kind) else { return Class::NONE };
        let days = days.max(1.0);
        let part = f64::from(g.days) / days;
        // How much of a term's swing his own ups and downs in class are.
        let (each, u) = match p.stage {
            Stage::HighSchool => (school::COST, school::usual(p, season, kind)),
            _ => (COST, USUAL * makeup(p)),
        };
        let moves = school::moves(each, u, part, days);
        let swing = (TERM_SWING * TERM_SWING - moves).max(LEAST_SWING * LEAST_SWING).sqrt();
        Class { cost: each * f64::from(g.over) / days - f64::from(g.help), swing }
    }
}

/// What a senior's last semester of high school did to its grades, once it
/// is over: the courses his final transcript still waits for
/// (`qualify::certify`).
pub(super) fn last_semester(p: &Person) -> Class {
    let season = p.class_of - 1;
    let days = in_term(p, season, TermKind::Spring).map_or(0.0, |g| f64::from(g.days));
    Class::of(p, season, TermKind::Spring, days)
}

/// How a day of his fell short in school.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// No class since Monday, midweek or later.
    Week,
    /// Class and study hall.
    Both,
    Class,
    Hall,
}

/// What he skipped on day `d`.
pub fn cut_on(p: &Person, d: Date) -> Option<Cut> {
    let g = of(p).filter(|_| matches!(p.stage, Stage::College | Stage::HighSchool))?;
    let k = g.monday.days_to(d);
    if !(0..i32::from(WEEK)).contains(&k) {
        return None;
    }
    let (bit, so_far) = (1u8 << k, (2u8 << k) - 1);
    match (g.class[0] & bit != 0, g.hall[0] & bit != 0) {
        (true, _) if k >= 2 && g.class[0] & so_far == so_far => Some(Cut::Week),
        (true, true) => Some(Cut::Both),
        (true, false) => Some(Cut::Class),
        (false, true) => Some(Cut::Hall),
        _ => None,
    }
}

/// Days he skipped class or study hall this week, up to day `d`, and last.
pub fn lately_cut(p: &Person, d: Date) -> u32 {
    let Some(g) = of(p) else { return 0 };
    let k = g.monday.days_to(d);
    if !(0..7).contains(&k) {
        return 0;
    }
    ((g.class[0] | g.hall[0]) & ((2u16 << k) - 1) as u8).count_ones() + (g.class[1] | g.hall[1]).count_ones()
}

/// How often he skipped class, and study hall, in the week that starts on
/// `monday`, against a usual man's week: 1 on average, 0 for a man who was
/// there. None outside a term.
pub fn against_usual(p: &Person, monday: Date) -> (f64, f64) {
    let (class, hall) = of(p).map_or((0, 0), |g| g.in_week(monday));
    let usual = f64::from(WEEK) * if p.stage == Stage::HighSchool { school::USUAL } else { USUAL };
    (f64::from(class.count_ones()) / usual, f64::from(hall.count_ones()) / usual)
}
