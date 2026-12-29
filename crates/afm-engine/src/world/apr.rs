//! The NCAA's Academic Progress Rate and what it costs a program
//! (2026-12-25, thread "Penalize programs whose players fail school").
//!
//! Grades were judged man by man only (`grades`): nothing kept what a
//! program's players earned term by term, so a school whose men kept
//! failing or leaving without a degree never answered for it. Division I
//! keeps that count since 2003-04. Each scholarship man can earn his team
//! two points a term, one for staying eligible and one for coming back (or
//! graduating); the points earned over the points possible, times 1,000,
//! is the team's rate, and four years of it decide what the next season
//! holds:
//!
//! - the counting (`census`, `fall_grades`, `spring_grades`,
//!   `commencement`, `camp_grades`): who is on aid at a term's census date,
//!   whether he passed, and at the next census whether he came back;
//! - the ruling each May (`notices`, `rule`) for the season that follows,
//!   by that season's own rules: practice hours, spring practice, the
//!   postseason, and before 2012 scholarships;
//! - the penalties themselves live on the program (`ProgramEra::apr`),
//!   where the standings, the bowls and the practice rules read them.
//!
//! Only Division I has it. Division II's Academic Success Rate carries no
//! team penalty, and Division III, the NAIA and the junior colleges have no
//! such rate. The rules are the Division I Committee on Academics' policies
//! (2024-25 edition) and its yearly trend report (May 2026). How it works:
//! `docs/reference/how-it-works/academic-progress-rate.md`. Sizes marked
//! below are proposed, not confirmed.

use crate::same::Same;
use std::collections::{HashMap, HashSet};

use rayon::prelude::*;

use super::data::Division;
use super::grades::{self, TermKind};
use super::season::key_uniform;
use super::{Person, Stage, World};
use crate::calendar::{Date, Weekday};

/// The first academic year (its fall) the NCAA kept points for.
pub const FIRST_YEAR: i32 = 2003;
/// The line a team must hold over four years.
pub const LINE: u32 = 930;
/// The first season played under today's rules: before it the lines were
/// 925 and 900 (`old_rule`).
const NEW_RULES: i32 = 2012;
/// Years of points a team needs before its rate is judged: a new Division I
/// team answers for its fourth season on.
const YEARS_JUDGED: usize = 3;
/// The best average of the last two years that keeps a repeat team in the
/// postseason and off Level Two (the improvement filter).
const IMPROVED: u32 = 950;
/// Clean years that wipe a team's penalty level.
const CLEAN_YEARS: usize = 3;

/// What became of a man's second point, the one for coming back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kept {
    /// The next term hasn't begun.
    #[default]
    Open,
    /// Back in class at his school, on the team or off it.
    Stayed,
    /// Took his degree in the term: both points, whatever he does next.
    Graduated,
    /// Already had his degree when the term began: only the first point
    /// counts.
    Graduate,
    /// Gone from school.
    Left,
    /// Moved to another school in good standing: the lost point is taken
    /// out of the count.
    Transferred,
    /// Moved to another school without meeting the terms for that.
    TransferLost,
    /// Left for pro football, and not signed yet.
    Pro,
    /// Signed as a pro: the lost point is taken out of the count.
    Signed,
    /// On a mission or in the service: taken out of the count.
    Away,
}

/// One man in one term's count.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Row {
    pub id: u32,
    pub team: u16,
    /// He had his degree before the term.
    pub graduate: bool,
    /// Done playing and in school to finish his degree: his grades are
    /// drawn here, since the team's term grades no longer carry him.
    pub student: bool,
    /// Whether he ended the term eligible, once his grades are in.
    pub eligible: Option<bool>,
    pub kept: Kept,
}

/// A term being counted.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Count {
    /// The academic year, by its fall.
    pub season: i16,
    pub kind: TermKind,
    pub rows: Vec<Row>,
}

/// A man who cost his team points in a year.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Lost {
    pub id: u32,
    pub name: String,
    pub season: i16,
    pub kind: TermKind,
    /// Which points: the grades, the return.
    pub grades: bool,
    pub kept: Kept,
}

impl Lost {
    /// The points he cost.
    pub fn points(&self) -> u32 {
        u32::from(self.grades) + u32::from(costs(self.kept))
    }

    /// Why, in words.
    pub fn why(&self) -> &'static str {
        why(self.grades, self.kept)
    }
}

/// Whether a man's return point was lost.
fn costs(k: Kept) -> bool {
    matches!(k, Kept::Left | Kept::TransferLost | Kept::Pro)
}

/// What cost the points, in words.
pub fn why(grades: bool, kept: Kept) -> &'static str {
    match (grades, kept) {
        (true, Kept::Left) => "Failed the term and left school",
        (true, Kept::TransferLost) => "Transferred out after failing the term",
        (true, Kept::Pro | Kept::Signed) => "Failed the term and left for the draft",
        (true, _) => "Failed the term",
        (false, Kept::TransferLost) => "Transferred out with grades too low to be excused",
        (false, Kept::Pro) => "Left for the draft without a degree and hasn't signed",
        (false, _) => "Left school without a degree",
    }
}

/// A closed academic year's points.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Year {
    pub season: i16,
    /// Eligibility points earned and possible.
    pub grades: (u16, u16),
    /// Return and graduation points earned and possible.
    pub back: (u16, u16),
    /// Men who lost both points of a term, and never came back.
    pub zeros: u16,
    /// Men whose time at the school ended this year with a degree and
    /// without one, transfers and pros in good standing left out.
    pub degrees: u16,
    pub no_degree: u16,
}

impl Year {
    pub fn earned(&self) -> u32 {
        u32::from(self.grades.0) + u32::from(self.back.0)
    }

    pub fn possible(&self) -> u32 {
        u32::from(self.grades.1) + u32::from(self.back.1)
    }

    /// The year's rate.
    pub fn rate(&self) -> Option<u32> {
        rate(self.earned(), self.possible())
    }

    /// Adds a man's term.
    fn add(&mut self, r: &Row) {
        let season = i32::from(self.season);
        let (e, k) = points(r, season);
        self.grades.0 += u16::from(e.0);
        self.grades.1 += u16::from(e.1);
        self.back.0 += u16::from(k.0);
        self.back.1 += u16::from(k.1);
        if e.0 == 0 && k == (0, 1) {
            self.zeros += 1;
        }
        match r.kept {
            Kept::Graduated => self.degrees += 1,
            k if costs(k) => self.no_degree += 1,
            _ => {}
        }
    }
}

/// A rate from its points.
fn rate(earned: u32, possible: u32) -> Option<u32> {
    (possible > 0).then(|| (1000.0 * f64::from(earned) / f64::from(possible)).round() as u32)
}

/// A term's points for one man: the grades point and the return point, each
/// earned and possible. A lost return point the NCAA excuses comes out of
/// both sides, and only for a man who earned the first.
fn points(r: &Row, season: i32) -> ((u8, u8), (u8, u8)) {
    let e = u8::from(r.eligible.unwrap_or(true));
    match r.kept {
        Kept::Graduated => ((1, 1), (1, 1)),
        // A graduate's return isn't counted since 2020-21; before it he had
        // the point.
        Kept::Graduate if season >= 2020 => ((e, 1), (0, 0)),
        Kept::Graduate | Kept::Stayed | Kept::Open => ((e, 1), (1, 1)),
        Kept::Away => ((e, 1), (0, 0)),
        Kept::Transferred | Kept::Signed if e == 1 => ((1, 1), (0, 0)),
        _ => ((e, 1), (0, 1)),
    }
}

/// Why a team below the line kept its postseason, or kept its penalty from
/// growing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Relief {
    #[default]
    None,
    /// The last two years average 950.
    Improvement,
    /// A school with few resources, the first time, that graduates half its
    /// men.
    Mission,
    /// A school with few resources that is getting better.
    Resources,
    /// The NCAA granted the school's request on its newest year.
    Waiver,
    /// The pandemic: no team lost its postseason.
    Pandemic,
}

impl Relief {
    /// Why it kept the postseason, in words.
    pub fn words(self) -> &'static str {
        match self {
            Relief::None => "",
            Relief::Improvement => "its last two years average 950 or better",
            Relief::Mission => "it is a school with few resources and it graduates half its players",
            Relief::Resources => "it is a school with few resources and its rate is getting better",
            Relief::Waiver => "the NCAA granted a waiver on its improvement in the newest year",
            Relief::Pandemic => "the NCAA took no team's postseason away over the pandemic's years",
        }
    }
}

/// One May's ruling for the season that follows.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Notice {
    /// The season it holds for.
    pub season: i16,
    /// The four-year rate, and the average of the last two years.
    pub rate: u16,
    pub two: u16,
    /// Years of points behind it.
    pub years: u8,
    /// The penalty level: 0 none, 1 less practice in season, 2 out of
    /// season too, and no spring practice.
    pub level: u8,
    /// No postseason.
    pub ban: bool,
    /// Scholarships it can't use (2006-2011).
    pub cut: u8,
    /// Years in a row under 900 by the old rules.
    pub step: u8,
    pub relief: Relief,
}

/// One program's record.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Team {
    /// Closed years, oldest first.
    pub years: Vec<Year>,
    /// Rulings, oldest first.
    pub notices: Vec<Notice>,
    /// Who cost points, the last years' (`YEARS_KEPT`).
    pub lost: Vec<Lost>,
}

/// Years of points and names kept: the four that count and the one before.
const YEARS_KEPT: i32 = 5;
/// Rulings kept.
const NOTICES_KEPT: usize = 12;

/// The store.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Apr {
    /// By program.
    pub teams: Vec<Team>,
    /// The terms being counted, oldest first.
    pub open: Vec<Count>,
}

/// A penalty in force in one season, on the program (`ProgramEra::apr`).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ruling {
    pub season: i32,
    pub level: u8,
    pub ban: bool,
    pub cut: u32,
}

/// Whether a division has the rate.
pub fn counts(d: Division) -> bool {
    matches!(d, Division::FBS | Division::FCS)
}

// --- The days -----------------------------------------------------------------------------

/// The census dates: fifteen days into the fall and spring terms, when a
/// university counts who is enrolled.
pub fn fall_census(year: i32) -> Date {
    Date::nth_weekday(year, 8, Weekday::Mon, 4).add(15)
}

pub fn spring_census(year: i32) -> Date {
    Date::ymd(year, 1, 27)
}

/// The day the NCAA publishes the rates and the penalties (its releases
/// come in May; the day is proposed, not confirmed).
pub fn notice_day(year: i32) -> Date {
    Date::nth_weekday(year, 5, Weekday::Tue, 3)
}

/// Every morning: the census dates and the NCAA's release.
pub(crate) fn day(w: &mut World, d: Date) {
    let y = d.year();
    if d == spring_census(y) && y > FIRST_YEAR {
        came_back(w, y - 1, TermKind::Fall);
        open(w, y - 1, TermKind::Spring);
    } else if d == fall_census(y) && y >= FIRST_YEAR {
        came_back(w, y - 1, TermKind::Spring);
        close(w, y - 1);
        open(w, y, TermKind::Fall);
    } else if d == notice_day(y) && y > FIRST_YEAR + 2 {
        notices(w, y);
    }
}

// --- The count ----------------------------------------------------------------------------

fn seed(w: &World, season: i32, kind: TermKind, tag: u64) -> u64 {
    w.options.seed as u64 ^ ((season as u64) << 32) ^ ((kind as u64 + 1) << 52) ^ (0xA9_12 << 8) ^ tag
}

/// A term opens at its census: every scholarship man in Division I, the
/// recruited men where a school gives no athletic aid. A man with his
/// degree and no season left is out of the count. The men done playing who
/// stayed to finish (`came_back`) are in it already.
fn open(w: &mut World, season: i32, kind: TermKind) {
    let on_aid = |p: &Person| p.stage == Stage::College && !p.walk_on;
    let mut aided = vec![false; w.programs.len()];
    for p in &w.people {
        if let Some(c) = p.college.filter(|_| on_aid(p)) {
            aided[c] = true;
        }
    }
    let programs = &w.programs;
    let mut rows: Vec<Row> = w
        .people
        .par_iter()
        .filter_map(|p| {
            let c = p.college.filter(|_| p.stage == Stage::College)?;
            let prog = &programs[c];
            if !counts(prog.division) || !prog.plays(season) || (p.walk_on && aided[c]) {
                return None;
            }
            let graduate = p.cal.graduated;
            if graduate && kind == TermKind::Spring && super::college::last_season(p, prog.division, season) {
                return None;
            }
            Some(Row { id: p.player.id, team: c as u16, graduate, student: false, eligible: None, kept: Kept::Open })
        })
        .collect();
    let at = w.apr.open.iter().position(|c| c.season == season as i16 && c.kind == kind);
    match at {
        Some(k) => w.apr.open[k].rows.append(&mut rows),
        None => w.apr.open.push(Count { season: season as i16, kind, rows }),
    }
}

/// Runs `f` over a term's open rows with each man, and keeps what it
/// returns. A man no longer on record comes as None.
fn over(w: &mut World, season: i32, kind: TermKind, f: impl Fn(&World, Option<&Person>, &Row) -> Row) {
    let Some(k) = w.apr.open.iter().position(|c| c.season == season as i16 && c.kind == kind) else { return };
    let mut rows = std::mem::take(&mut w.apr.open[k].rows);
    let place: HashMap<u32, usize> = {
        let ids: HashSet<u32> = rows.iter().map(|r| r.id).collect();
        w.people.iter().enumerate().filter(|(_, p)| ids.contains(&p.player.id)).map(|(i, p)| (p.player.id, i)).collect()
    };
    for r in rows.iter_mut() {
        *r = f(w, place.get(&r.id).map(|&i| &w.people[i]), r);
    }
    w.apr.open[k].rows = rows;
}

/// Every school's academic support (`grades::supports`) beside its
/// division's typical school.
struct Help {
    schools: Vec<[f64; 2]>,
    /// FBS and FCS.
    typical: [f64; 2],
}

impl Help {
    fn of(w: &World) -> Help {
        let schools = grades::supports(w);
        let typical = [Division::FBS, Division::FCS].map(|d| {
            let v: Vec<f64> = (0..w.programs.len())
                .filter(|&j| w.programs[j].division == d && w.programs[j].plays(w.year))
                .map(|j| (schools[j][0] + schools[j][1]) / 2.0)
                .collect();
            v.iter().sum::<f64>() / v.len().max(1) as f64
        });
        Help { schools, typical }
    }

    /// The support one man gets at `team`.
    fn at(&self, team: usize, p: &Person) -> f64 {
        grades::support_for(&self.schools, team, p)
    }

    /// How loosely a man done with football holds on to class, 1 for a B
    /// student at his division's typical school: more with weaker grades,
    /// much more where nobody runs after him, and hardly at a university
    /// that takes only strong students (proposed, not confirmed;
    /// sized on how far apart Division I's teams are).
    fn adrift(&self, w: &World, team: usize, p: &Person) -> f64 {
        let typical = self.typical[usize::from(w.programs[team].division == Division::FCS)];
        let school = (-SCHOOL * (self.at(team, p) - typical)).same_exp().clamp(0.25, 3.0);
        let selective = 1.0 - SELECTIVE * super::program::academic_reach(&w.programs[team]);
        school * selective * (1.0 - 0.6 * (p.bg.gpa - 3.0)).clamp(0.25, 2.2)
    }
}

/// How much a school's support matters there: a school a tenth under its
/// division's typical one loses 1.8 times as many.
const SCHOOL: f64 = 6.0;
/// How much of it a university as selective as Stanford takes away: nearly
/// everyone it admits graduates, whatever athletics spends on tutors
/// (proposed, not confirmed).
const SELECTIVE: f64 = 0.8;

/// A term's grades for a man the team's own no longer carry: passed his
/// level's hours or not, on his academic level, the classes he skipped
/// while he was on it and his school's support.
fn passes(w: &World, help: &Help, team: usize, p: &Person, season: i32, kind: TermKind, seed: u64) -> bool {
    const CLASSES: u8 = 4;
    let ask = super::progress::hours(w.programs[team].division, season);
    let need = if kind == TermKind::Fall { ask.fall } else { ask.spring };
    let went = super::classes::Class::of(p, season, kind, grades::class_days(season, kind));
    grades::draw(p, help.at(team, p), CLASSES, 0.0, seed, false, went).passed >= need
}

/// The fall term's grades are in (`college::december_graduation`): who
/// passed the hours that keep a man eligible for the spring.
pub(crate) fn fall_grades(w: &mut World) {
    let season = w.year;
    let (s, help) = (seed(w, season, TermKind::Fall, 1), Help::of(w));
    over(w, season, TermKind::Fall, |w, p, r| {
        let Some(p) = p else { return Row { eligible: Some(false), ..*r } };
        let division = w.programs[r.team as usize].division;
        let passed = match p.cal.term.filter(|t| t.season == season as i16 && t.kind == TermKind::Fall) {
            Some(t) => t.passed >= super::progress::hours(division, season).fall,
            None => passes(w, &help, r.team as usize, p, season, TermKind::Fall, s),
        };
        Row { eligible: Some(passed), ..*r }
    });
}

/// The spring term's grades are in (`college::spring_term_check`): who
/// stands eligible for the fall as he is now. Summer school can still
/// change it for a man who is back (`camp_grades`).
pub(crate) fn spring_grades(w: &mut World) {
    let season = w.year - 1;
    let (s, help) = (spring_seed(w), Help::of(w));
    over(w, season, TermKind::Spring, |w, p, r| {
        let Some(p) = p else { return Row { eligible: Some(false), ..*r } };
        let term = p.cal.term.filter(|t| t.season == season as i16 && t.kind == TermKind::Spring);
        // Commencement can come the day before (`commencement`).
        if r.kept != Kept::Open {
            return *r;
        }
        let ok = match term.filter(|_| !r.student) {
            Some(t) => t.short == 0,
            None => passes(w, &help, r.team as usize, p, season, TermKind::Spring, s),
        };
        Row { eligible: Some(ok), ..*r }
    });
}

fn spring_seed(w: &World) -> u64 {
    seed(w, w.year - 1, TermKind::Spring, 1)
}

/// Of the men done playing who end a fourth year in class without a degree,
/// the share back in the fall to finish it (proposed, not confirmed).
const FIFTH_YEAR: f64 = 0.6;

/// Commencement in May (`college::may_graduation`): the men done playing who
/// stayed in school take their degrees at the rate everyone else does. One
/// who ends his fifth year without it earns nothing for the term.
pub(crate) fn commencement(w: &mut World) {
    let (year, s, grades) = (w.year, seed(w, w.year - 1, TermKind::Spring, 2), spring_seed(w));
    let (walk, help) = (super::college::may_seed(w), Help::of(w));
    let mut done: Vec<u32> = Vec::new();
    over(w, year - 1, TermKind::Spring, |w, p, r| {
        let Some(p) = p.filter(|_| r.student) else { return *r };
        let years = super::eligibility::school_year(p, year) - 1;
        let id = u64::from(r.id);
        if key_uniform(s ^ 0x5709, id) < SPRING_STOPS * help.adrift(w, r.team as usize, p) {
            return Row { eligible: Some(false), kept: Kept::Left, ..*r };
        }
        if key_uniform(walk, id) < super::college::may_chance(years, p.bg.gpa) {
            return Row { eligible: Some(true), kept: Kept::Graduated, ..*r };
        }
        if years >= 5 {
            return Row { eligible: Some(false), kept: Kept::Left, ..*r };
        }
        let passed =
            r.eligible.unwrap_or_else(|| passes(w, &help, r.team as usize, p, year - 1, TermKind::Spring, grades));
        let back = passed && key_uniform(s, id) < FIFTH_YEAR;
        Row { eligible: Some(passed), kept: if back { Kept::Stayed } else { Kept::Left }, ..*r }
    });
    if let Some(c) = w.apr.open.iter().find(|c| c.season == (year - 1) as i16 && c.kind == TermKind::Spring) {
        done.extend(c.rows.iter().filter(|r| r.student && r.kept == Kept::Graduated).map(|r| r.id));
    }
    // His own record says so too.
    done.sort_unstable();
    for p in w.people.iter_mut().filter(|p| done.binary_search(&p.player.id).is_ok()) {
        if !p.cal.graduated {
            p.cal.graduated = true;
            let age = p.row_age();
            p.note(format!("Graduated in May at {age}, his playing days there behind him."));
        }
    }
}

/// Fall camp, once summer school's grades are in and before anyone leaves
/// for them (`grades::ruled_out`): the last word on the spring's point for
/// every man still in college football.
pub(crate) fn camp_grades(w: &mut World) {
    over(w, w.year - 1, TermKind::Spring, |_, p, r| match p {
        Some(p) if !r.student && p.stage == Stage::College => Row { eligible: Some(!p.cal.spring_ineligible), ..*r },
        _ => *r,
    });
}

/// The chances a man done with football leaves school without his degree, at
/// `adrift` 1: a man who quit, a senior the pros are looking at who goes to
/// train for the draft, any other senior after his last game, and one who
/// stayed for the spring and stops going to class in it (proposed, not
/// confirmed; same sources).
const QUITS: f64 = 0.35;
const TRAINS: f64 = 0.35;
const DRIFTS: f64 = 0.22;
const SPRING_STOPS: f64 = 0.22;

/// A man who leaves for good without a degree had mostly stopped going to
/// class already, so his last term fails with him; one training for the
/// draft less often, with his school asking him to finish it (proposed, not
/// confirmed).
const LAST_TERM: f64 = 0.85;
const PRO_LAST_TERM: f64 = 0.3;

/// The transfer adjustment: a man who left in good standing for another
/// school costs his old one nothing. From 2020-21 his eligibility is
/// enough; from 2007-08 to 2019-20 he also needed a 2.6. To a junior
/// college he needed a 3.3 until that went with 2025-26.
fn excused(season: i32, gpa: f64, juco: bool) -> bool {
    match (juco, season) {
        (true, 2025..) | (false, 2020..) => true,
        (true, 2016..) => gpa >= 3.3,
        (false, 2007..) => gpa >= 2.6,
        _ => false,
    }
}

/// A new term's census says who came back from the one before. The seniors
/// done playing who stay for the spring to finish go into its count.
fn came_back(w: &mut World, season: i32, kind: TermKind) {
    let (s, help) = (seed(w, season, kind, 3), Help::of(w));
    over(w, season, kind, |w, p, r| {
        if r.kept != Kept::Open {
            return *r;
        }
        let Some(p) = p else { return Row { kept: Kept::Left, ..*r } };
        if r.graduate {
            return Row { kept: Kept::Graduate, ..*r };
        }
        if p.cal.graduated {
            return Row { kept: Kept::Graduated, ..*r };
        }
        let u = key_uniform(s, u64::from(r.id));
        let kept = match p.stage {
            Stage::College if p.college == Some(r.team as usize) => Kept::Stayed,
            Stage::College => {
                let juco = p.college.is_some_and(|c| w.programs[c].division == Division::JUCO);
                if r.eligible != Some(false) && excused(season, grades::gpa(p), juco) {
                    Kept::Transferred
                } else {
                    Kept::TransferLost
                }
            }
            Stage::Away => Kept::Away,
            // Hurt out of football, his school keeps him in class
            // (`career_end`); a man who quit often stays too.
            Stage::Done => {
                let hurt = super::career_end::ended(w, r.id).is_some();
                if u < if hurt { 0.03 } else { QUITS * help.adrift(w, r.team as usize, p) } {
                    Kept::Left
                } else {
                    Kept::Stayed
                }
            }
            _ => {
                let early = p.cal.declare_plan == Some(true);
                let wanted = p.cal.draft_read.is_some_and(|d| d.round <= 7) || p.cal.combine_invite;
                let goes = if early {
                    1.0
                } else if wanted {
                    TRAINS * help.adrift(w, r.team as usize, p)
                } else {
                    DRIFTS * help.adrift(w, r.team as usize, p)
                };
                if u >= goes {
                    Kept::Stayed
                } else if early || wanted {
                    Kept::Pro
                } else {
                    Kept::Left
                }
            }
        };
        let stopped = match kept {
            Kept::Left => LAST_TERM,
            Kept::Pro => PRO_LAST_TERM,
            _ => 0.0,
        };
        let eligible = if key_uniform(s ^ 0x1A57, u64::from(r.id)) < stopped { Some(false) } else { r.eligible };
        Row { kept, eligible, ..*r }
    });
    keep_names(w, season, kind);
    if kind != TermKind::Fall {
        return;
    }
    let Some(c) = w.apr.open.iter().find(|c| c.season == season as i16 && c.kind == kind) else { return };
    // A man who quit is off his aid, and one hurt out of football is a
    // medical exception: neither is in the next count.
    let finishing: HashSet<u32> =
        w.people.iter().filter(|p| matches!(p.stage, Stage::Declared | Stage::Pro)).map(|p| p.player.id).collect();
    let rows: Vec<Row> = c
        .rows
        .iter()
        .filter(|r| r.kept == Kept::Stayed && finishing.contains(&r.id))
        .map(|r| Row { student: true, eligible: None, kept: Kept::Open, ..*r })
        .collect();
    w.apr.open.push(Count { season: season as i16, kind: TermKind::Spring, rows });
}

/// The academic year closes at the next fall's census: the men who left for
/// the pros have signed or not, and every term's points go on the books.
fn close(w: &mut World, season: i32) {
    for kind in [TermKind::Fall, TermKind::Spring] {
        over(w, season, kind, |_, p, r| {
            let signed = p.is_some_and(|p| p.stage == Stage::Pro || p.pro.is_some());
            let clean = r.kept == Kept::Pro && r.eligible != Some(false);
            if clean && signed { Row { kept: Kept::Signed, ..*r } } else { *r }
        });
    }
    let (done, open): (Vec<Count>, Vec<Count>) =
        std::mem::take(&mut w.apr.open).into_iter().partition(|c| i32::from(c.season) <= season);
    w.apr.open = open;
    w.apr.teams.resize_with(w.programs.len(), Team::default);
    let mut years: Vec<Option<Year>> = vec![None; w.programs.len()];
    let mut signed: HashSet<u32> = HashSet::new();
    for c in done.iter().filter(|c| i32::from(c.season) == season) {
        for r in &c.rows {
            years[r.team as usize].get_or_insert(Year { season: season as i16, ..Default::default() }).add(r);
            if r.kept == Kept::Signed {
                signed.insert(r.id);
            }
        }
    }
    let from = (season - YEARS_KEPT) as i16;
    for (team, y) in w.apr.teams.iter_mut().zip(years) {
        team.years.extend(y);
        team.years.retain(|y| y.season > from);
        team.lost.retain(|l| {
            l.season > from
                && !(i32::from(l.season) == season && l.kept == Kept::Pro && !l.grades && signed.contains(&l.id))
        });
    }
    your_year(w, season);
}

/// Who cost points in a term that is over, by name, while he is still on
/// record.
fn keep_names(w: &mut World, season: i32, kind: TermKind) {
    let Some(c) = w.apr.open.iter().find(|c| c.season == season as i16 && c.kind == kind) else { return };
    let rows: Vec<Row> = c.rows.iter().filter(|r| cost(r, season)).copied().collect();
    let names: HashMap<u32, String> = {
        let ids: HashSet<u32> = rows.iter().map(|r| r.id).collect();
        w.people.iter().filter(|p| ids.contains(&p.player.id)).map(|p| (p.player.id, p.name.clone())).collect()
    };
    w.apr.teams.resize_with(w.programs.len(), Team::default);
    for r in rows {
        w.apr.teams[r.team as usize].lost.push(Lost {
            id: r.id,
            name: names.get(&r.id).cloned().unwrap_or_default(),
            season: season as i16,
            kind,
            grades: r.eligible == Some(false) && r.kept != Kept::Graduated,
            kept: r.kept,
        });
    }
}

/// Whether a man's term cost his team a point.
fn cost(r: &Row, season: i32) -> bool {
    let (e, k) = points(r, season);
    e.0 < e.1 || k.0 < k.1
}

// --- The ruling ---------------------------------------------------------------------------

/// What a team's rate is judged on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Numbers {
    /// The four-year rate, and with fewer than four years or a small squad
    /// behind it the upper bound the NCAA judges on (`squad_size`).
    pub four: u32,
    pub judged: u32,
    pub two: u32,
    pub last: u32,
    pub before: u32,
    pub years: usize,
    pub zeros: u32,
    /// The share of the men whose time ended who had their degree.
    pub degrees: f64,
}

/// Points possible over the four years of a squad of thirty men: about two
/// years each, four points a year.
const SMALL_SQUAD: u32 = 240;

/// Fewer than four years of points, or a squad of fewer than thirty men
/// over the four (`SMALL_SQUAD`), can't say how good a team is: it is
/// judged on the upper edge of what its rate could be (95%, the NCAA's
/// squad-size adjustment).
fn squad_size(earned: u32, possible: u32) -> u32 {
    let (e, n) = (f64::from(earned), f64::from(possible.max(1)));
    let p = e / n;
    (1000.0 * (p + 1.96 * (p * (1.0 - p) / n).sqrt()).min(1.0)).round() as u32
}

/// A team's numbers for the season it would be ruled on (`served`): the four
/// academic years up to two falls before it.
pub fn numbers(team: &Team, served: i32) -> Option<Numbers> {
    let last = served - 2;
    let years: Vec<&Year> =
        team.years.iter().filter(|y| (last - 3..=last).contains(&i32::from(y.season)) && y.possible() > 0).collect();
    let newest = years.last().filter(|y| i32::from(y.season) == last)?;
    let sum = |v: &[&Year]| v.iter().fold((0, 0), |a, y| (a.0 + y.earned(), a.1 + y.possible()));
    let (e, n) = sum(&years);
    let two = sum(&years[years.len().saturating_sub(2)..]);
    let four = rate(e, n)?;
    let (d, left) = years.iter().fold((0u32, 0u32), |a, y| (a.0 + u32::from(y.degrees), a.1 + u32::from(y.no_degree)));
    Some(Numbers {
        four,
        judged: if years.len() < 4 || n < SMALL_SQUAD { squad_size(e, n) } else { four },
        two: rate(two.0, two.1)?,
        last: newest.rate()?,
        before: years.len().checked_sub(2).and_then(|k| years[k].rate()).unwrap_or(0),
        years: years.len(),
        zeros: u32::from(newest.zeros),
        degrees: f64::from(d) / f64::from((d + left).max(1)),
    })
}

/// The penalty level a team carries into a new ruling: the last one it had,
/// wiped by three clean years. The pandemic's years, which ruled nobody,
/// don't count either way.
fn carried(past: &[Notice]) -> u8 {
    let mut clean = 0;
    for n in past.iter().rev().filter(|n| i32::from(n.season) >= NEW_RULES && !suspended(i32::from(n.season))) {
        if n.level > 0 {
            return n.level;
        }
        clean += 1;
        if clean == CLEAN_YEARS {
            return 0;
        }
    }
    0
}

/// Seasons with no penalties at all: the pandemic's years of data (2019-20
/// to 2021-22).
fn suspended(season: i32) -> bool {
    (2021..=2023).contains(&season)
}

/// Whether the numbers miss the season's line. The line came in steps: 900,
/// or 930 over the last two years, for 2012 and 2013; 930 or 940 over two
/// years for 2014; 930 since.
fn below(n: &Numbers, season: i32) -> bool {
    match season {
        ..=2013 => n.judged < 900 && n.two < LINE,
        2014 => n.judged < LINE && n.two < 940,
        _ => n.judged < LINE,
    }
}

/// The newest year that gets a school's waiver request granted, and how much
/// better than the year before it must be: the NCAA weighs the improvement
/// in the last year (proposed, not confirmed; Akron in March 2026).
const WAIVER_YEAR: u32 = 945;
const WAIVER_GAIN: u32 = 10;

/// The ruling for `season` on a team's numbers and its past rulings. `poor`:
/// one of the schools with the fewest resources, never an FBS one.
pub fn rule(n: &Numbers, season: i32, past: &[Notice], fbs: bool, poor: bool) -> Notice {
    let mut out = Notice {
        season: season as i16,
        rate: n.four as u16,
        two: n.two as u16,
        years: n.years as u8,
        ..Default::default()
    };
    if season < NEW_RULES {
        return old_rule(n, season, past, fbs, out);
    }
    if n.years < YEARS_JUDGED || suspended(season) || !below(n, season) {
        return out;
    }
    let had = carried(past);
    let used = |r: Relief| past.iter().filter(|x| x.relief == r && season - i32::from(x.season) < 5).count();
    let poor = poor && !fbs;
    let resources =
        used(Relief::Resources) < 2 && (n.judged >= 920 || n.two >= 940 || (n.last >= LINE && n.last > n.before));
    out.relief = if had > 0 && n.two >= IMPROVED {
        Relief::Improvement
    } else if poor && had == 0 && used(Relief::Mission) == 0 && n.degrees >= 0.5 {
        Relief::Mission
    } else if poor && resources {
        Relief::Resources
    } else if season == 2020 || season == 2024 {
        Relief::Pandemic
    } else if used(Relief::Waiver) == 0 && n.last >= WAIVER_YEAR && n.last >= n.before + WAIVER_GAIN {
        Relief::Waiver
    } else {
        Relief::None
    };
    out.ban = out.relief == Relief::None;
    out.level = match (had, out.relief) {
        (0, _) | (_, Relief::Improvement) => 1,
        _ => 2,
    };
    out
}

/// The rules of 2006 to 2011. Under 925, a man who failed out took his
/// scholarship with him for a year, up to a tenth of the limit. Under 900
/// the penalties grew each year in a row: a public warning, then
/// scholarships and practice, then the postseason.
fn old_rule(n: &Numbers, season: i32, past: &[Notice], fbs: bool, mut out: Notice) -> Notice {
    if season < 2006 {
        return out;
    }
    if n.judged < 925 {
        out.cut = n.zeros.min(if fbs { 9 } else { 6 }) as u8;
    }
    if season >= 2007 && n.judged < 900 {
        let before = past.last().filter(|x| i32::from(x.season) == season - 1).map_or(0, |x| x.step);
        out.step = before + 1;
        out.level = u8::from(out.step >= 2);
        out.ban = out.step >= 3;
    }
    out
}

/// The share of a season's FCS programs read as short of resources, the
/// least money first: the NCAA names Division I's bottom 15%, and no FBS
/// school is among them (proposed, not confirmed).
const FEW_RESOURCES: f64 = 0.2;

/// Who has the fewest resources.
fn poor(w: &World) -> Vec<bool> {
    let mut v: Vec<(f64, usize)> = (0..w.programs.len())
        .filter(|&j| w.programs[j].division == Division::FCS && w.programs[j].plays(w.year))
        .map(|j| {
            let money = w.finance.college.get(j).map_or(0.0, |d| super::finance::college::Dept::revenue(&d.budget));
            (if money > 0.0 { money } else { w.programs[j].prestige }, j)
        })
        .collect();
    v.sort_by(|a, b| a.0.same_cmp(&b.0).then(a.1.cmp(&b.1)));
    let n = (v.len() as f64 * FEW_RESOURCES).round() as usize;
    let mut out = vec![false; w.programs.len()];
    for x in &v[..n] {
        out[x.1] = true;
    }
    out
}

/// The NCAA's release in May: every Division I team's four-year rate and
/// what it means for the season ahead.
fn notices(w: &mut World, season: i32) {
    w.apr.teams.resize_with(w.programs.len(), Team::default);
    let poor = poor(w);
    let mut events = Vec::new();
    for j in 0..w.programs.len() {
        let division = w.programs[j].division;
        if !counts(division) || !w.programs[j].plays(season) {
            continue;
        }
        let team = &mut w.apr.teams[j];
        let Some(n) = numbers(team, season) else { continue };
        let r = rule(&n, season, &team.notices, division == Division::FBS, poor[j]);
        team.notices.push(r);
        let extra = team.notices.len().saturating_sub(NOTICES_KEPT);
        team.notices.drain(..extra);
        if r.level > 0 || r.ban || r.cut > 0 {
            let ruling = Ruling { season, level: r.level, ban: r.ban, cut: u32::from(r.cut) };
            w.programs[j].era.apr.push(ruling);
            events.push((j, r));
        }
    }
    for (j, r) in events {
        news(w, j, &r);
    }
    your_notice(w, season);
}

// --- The words ----------------------------------------------------------------------------

/// What a ruling takes away, one line each.
pub fn costs_words(r: &Notice) -> Vec<String> {
    let mut v = Vec::new();
    if r.ban {
        v.push(format!("No postseason in {}: no conference title, bowl or playoff.", r.season));
    }
    if r.level > 0 {
        v.push("In season, 16 hours of football a week instead of 20, and two days off instead of one.".to_string());
    }
    if r.level > 1 {
        v.push(format!(
            "No spring practice and no spring game in {}, and 4 hours a week in winter instead of 8.",
            r.season + 1
        ));
    }
    if r.cut > 0 {
        let s = if r.cut == 1 { "" } else { "s" };
        v.push(format!("{} scholarship{s} it can't use in {}.", r.cut, r.season));
    }
    v
}

fn news(w: &mut World, j: usize, r: &Notice) {
    use crate::calendar::{Event, Kind, Level, Loudness};
    let p = &w.programs[j];
    let name = p.real_name.clone();
    let what = match (r.ban, r.level) {
        (true, _) => format!("is barred from the {} postseason", r.season),
        (false, 1..) => "loses practice time".to_string(),
        _ => "loses scholarships".to_string(),
    };
    let line = if i32::from(r.season) < NEW_RULES { 925 } else { LINE };
    let text = format!("{name} {what}: its Academic Progress Rate is {}, under the NCAA's {line}.", r.rate);
    let loud = if r.ban && p.division == Division::FBS { Loudness::Medium } else { Loudness::Small };
    let e = Event::new(w.today, Level::College, Kind::Academic, loud, text).program(j).school_link(j, &name);
    w.calendar.post(e);
}

/// A rate this close to the line gets you a letter in the fall.
const CLOSE: u32 = 940;

/// Your program's year is counted: a letter when the next ruling is close,
/// otherwise a line.
fn your_year(w: &mut World, season: i32) {
    let Some(j) = your_program(w) else { return };
    let served = season + 2;
    let Some(n) = numbers(&w.apr.teams[j], served) else { return };
    use super::yours::{Desk, From, Group, Letter, News, Weight};
    let year = academic(season);
    let text = format!("Your Academic Progress Rate for {year} is {}", n.last);
    let line = format!("The four-year rate the NCAA rules on next May stands at {}. The line is {LINE}.", n.four);
    let close = n.four < CLOSE;
    let mut body = vec![format!("{text}. {line}")];
    if n.judged < LINE {
        body.push(format!(
            "That is under the line. If nothing is granted, the {served} season starts with a penalty. The points that cost us are on the Compliance screen."
        ));
    } else if close {
        body.push("That is close. Every man who fails a term or leaves school without his degree costs us.".into());
    }
    let news = News::new(w, format!("apr:year:{season}"), Group::Job, text)
        .note(line)
        .weight(if close { Weight::Letter } else { Weight::Recap })
        .letter(Letter {
            from: From::Office(Desk::Academics),
            subject: format!("Our Academic Progress Rate for {year}"),
            body,
        });
    super::yours::tell(w, news);
}

/// The May ruling on your program: a letter, which stops the clock when it
/// takes something away.
fn your_notice(w: &mut World, season: i32) {
    let Some(j) = your_program(w) else { return };
    let Some(r) = w.apr.teams[j].notices.last().copied().filter(|r| i32::from(r.season) == season) else { return };
    use super::yours::{Desk, From, Group, Letter, News, Weight};
    let costs = costs_words(&r);
    let (text, weight) = if r.ban {
        (format!("The NCAA barred your program from the {season} postseason for its players' grades"), Weight::Stop)
    } else if !costs.is_empty() {
        ("The NCAA took practice time from your program for its players' grades".to_string(), Weight::Stop)
    } else if u32::from(r.rate) < CLOSE {
        (format!("Your four-year Academic Progress Rate is {}", r.rate), Weight::Letter)
    } else {
        (format!("Your four-year Academic Progress Rate is {}", r.rate), Weight::Recap)
    };
    let mut body = vec![format!(
        "Our four-year Academic Progress Rate is {}. The NCAA's line is {LINE}, and the last two years average {}.",
        r.rate, r.two
    )];
    body.extend(costs.iter().cloned());
    if r.relief != Relief::None {
        body.push(format!("We keep the postseason: {}.", r.relief.words()));
    }
    if !costs.is_empty() {
        body.push(
            "The way out is players who pass and stay until they graduate. Three clean years wipe the penalty level."
                .into(),
        );
    }
    let n = News::new(w, format!("apr:notice:{season}"), Group::Job, text)
        .note(costs.first().cloned().unwrap_or_else(|| format!("The line is {LINE}. No penalty.")))
        .weight(weight)
        .letter(Letter {
            from: From::Office(Desk::Academics),
            subject: format!("The NCAA's ruling on our grades for {season}"),
            body,
        });
    super::yours::tell(w, n);
}

fn your_program(w: &World) -> Option<usize> {
    (0..w.programs.len()).find(|&j| w.seat_program(j)).filter(|&j| counts(w.programs[j].division))
}

/// An academic year by its fall, in words: "2024-25".
pub fn academic(season: i32) -> String {
    format!("{season}-{:02}", (season + 1).rem_euclid(100))
}

// --- Reading it ---------------------------------------------------------------------------

/// The ruling on a program for a season.
pub fn notice(w: &World, j: usize, season: i32) -> Option<&Notice> {
    w.apr.teams.get(j)?.notices.iter().rev().find(|n| i32::from(n.season) == season)
}

/// Whether a Level Two penalty takes program `j`'s spring practice and
/// spring game in a football year.
pub fn loses_spring(w: &World, j: usize, season: i32) -> bool {
    w.programs.get(j).is_some_and(|p| p.era.practice_cut(season - 1) >= 2)
}

/// A program's newest four-year rate as the public has it: the last May's.
pub fn public_rate(w: &World, j: usize) -> Option<u32> {
    w.apr.teams.get(j)?.notices.last().map(|n| u32::from(n.rate))
}

/// The academic year being counted, as its points stand today.
pub fn running(w: &World, j: usize) -> Vec<(Year, Vec<(Row, TermKind)>)> {
    let mut out: Vec<(Year, Vec<(Row, TermKind)>)> = Vec::new();
    for c in &w.apr.open {
        let at = match out.iter().position(|x| x.0.season == c.season) {
            Some(k) => k,
            None => {
                out.push((Year { season: c.season, ..Default::default() }, Vec::new()));
                out.len() - 1
            }
        };
        for r in c.rows.iter().filter(|r| r.team as usize == j && r.eligible.is_some()) {
            out[at].0.add(r);
            if cost(r, i32::from(c.season)) {
                out[at].1.push((*r, c.kind));
            }
        }
    }
    out.retain(|x| x.0.possible() > 0);
    out
}

/// The next May ruling as it stands: the numbers with the terms counted so
/// far, and what they would bring. None before a year is behind them.
pub fn forecast(w: &World, j: usize) -> Option<(Numbers, Notice)> {
    let served = w.today.year() + i32::from(w.today >= notice_day(w.today.year()));
    let division = w.programs.get(j)?.division;
    if !counts(division) {
        return None;
    }
    let mut team = w.apr.teams.get(j).cloned().unwrap_or_default();
    team.years.extend(running(w, j).into_iter().map(|x| x.0));
    let n = numbers(&team, served)?;
    Some((n, rule(&n, served, &team.notices, division == Division::FBS, poor(w)[j])))
}

/// The first May that can rule on program `j`: three years after its points
/// begin.
pub fn first_ruling(w: &World, j: usize) -> i32 {
    let kept = w.apr.teams.get(j).and_then(|t| t.years.first()).map(|y| i32::from(y.season));
    let open = w.apr.open.iter().find(|c| c.rows.iter().any(|r| r.team as usize == j)).map(|c| i32::from(c.season));
    let y = w.today.year();
    // The next census opens a year's spring count in January, a new year's in
    // September.
    let next = if w.today < spring_census(y) { y - 1 } else { y };
    kept.or(open).unwrap_or(next) + YEARS_JUDGED as i32 + 1
}
