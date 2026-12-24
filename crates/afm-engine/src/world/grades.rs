//! Term grades (2026-12-11, thread "Fix too many players failing class").
//!
//! The academic report put about one college player in ten on its watch
//! list, "below a 2.0 last term", by a roll on his professionalism: the
//! world kept one GPA and no term grades, so nothing could say who really
//! had a bad term, and the term checks rolled a chance from the GPA alone.
//! Each college term now has its grades, class by class, around his
//! academic level (`Background::gpa`, which his terms never move), with his
//! work and his school's academic support; his transcript keeps its own
//! cumulative GPA from those terms (`gpa`); and the NCAA's
//! progress-toward-degree rules read the transcript: 6 hours passed in each
//! fall and spring term to play the next, 18 over the fall and spring, 24
//! hours a year toward his degree, and a 1.8, 1.9 and 2.0 cumulative GPA
//! before his second, third and fourth years, the last two fixable in
//! summer school. How it works:
//! `docs/reference/how-it-works/recruiting.md`, "Academics and
//! eligibility". Sizes proposed, not confirmed.

use rayon::prelude::*;

use super::data::Division;
use super::season::{AT_RISK_GPA, key_normal, key_uniform};
use super::{Person, Stage, World};
use crate::player::Trait;
use crate::rng::clamp;

/// Which term a grade report is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TermKind {
    #[default]
    Fall,
    Spring,
    Summer,
}

impl TermKind {
    pub fn name(self) -> &'static str {
        match self {
            TermKind::Fall => "fall",
            TermKind::Spring => "spring",
            TermKind::Summer => "summer",
        }
    }
}

/// His college transcript as the eligibility checks read it: the last
/// term's grades, his cumulative GPA and the hours behind his progress
/// toward a degree. His academic level (`Background::gpa`) is what his
/// terms are drawn around; the transcript is what they came to.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Term {
    /// The academic year of the last term: its fall's year.
    pub season: i16,
    /// The last term.
    pub kind: TermKind,
    /// The last term's GPA.
    pub gpa: f32,
    /// The last term's hours taken and passed.
    pub took: u8,
    pub passed: u8,
    /// Hours passed in this academic year's fall and spring terms (the
    /// 18-hour rule; summer doesn't count).
    pub year: u8,
    /// Hours passed toward his degree on this record.
    pub total: u16,
    /// His first full year in school on this record (1 for a freshman who
    /// started in the fall): the degree's pace counts from it.
    pub first: u8,
    /// His cumulative GPA: every term's grades by their hours, an F's
    /// hours with no points.
    pub cum: f32,
    /// The hours his cumulative GPA stands on.
    pub tried: u16,
    /// What left him short for this fall at the spring check, after summer
    /// school (`SHORT_*`); 0 when nothing did.
    pub short: u8,
    /// The falls he has been ruled out of for grades on this record
    /// (`ruled_out`): a second ruling ends his time at his school.
    #[serde(default)]
    pub sits: u8,
}

impl Term {
    /// Classes he failed in the last term.
    pub fn failed(&self) -> u8 {
        self.took.saturating_sub(self.passed) / HOURS
    }
}

/// Under 6 hours passed in the spring term: out for the fall (summer school
/// can't fix it).
pub const SHORT_TERM: u8 = 1;
/// Under 18 hours passed over the fall and spring terms.
pub const SHORT_YEAR: u8 = 2;
/// Under the GPA line for his next year (summer school can fix it).
pub const SHORT_GPA: u8 = 4;
/// Behind the degree's pace, 24 hours a year (summer school can fix it).
pub const SHORT_PACE: u8 = 8;
/// Academically suspended by his university after the spring term
/// (`suspended`): out of school, so nothing in summer fixes it.
pub const SHORT_SUSPENDED: u8 = 16;
/// What summer school can fix.
const FIXABLE: u8 = SHORT_GPA | SHORT_PACE;
/// Every four-year school's own academic standing (not the NCAA's): a
/// cumulative GPA under this puts a student on probation, and a term under
/// it while on probation, with the cumulative still under it, suspends him.
const GOOD_STANDING: f64 = 2.0;
/// A man who leaves his school for grades goes to a junior college to play
/// on and rebuild his transcript with chance (love of the game / 20) to
/// this power, about one in two; the rest leave football (proposed, not
/// confirmed).
const JUCO_POW: f64 = 1.0;
/// A four-year transfer plays his first junior college fall when his
/// transcript stands at this (the NJCAA's 1.75 after a full-time term, read
/// on the cumulative GPA he brings).
const NJCAA_LINE: f64 = 1.75;

/// Hours a class.
const HOURS: u8 = 3;
/// Hours to pass in each fall and spring term to play in the next.
pub const TERM_HOURS: u8 = 6;
/// Hours to pass over the fall and spring terms.
const YEAR_HOURS: u8 = 18;
/// Hours toward the degree a year: 24 before the second year, then 40%,
/// 60% and 80% of a 120-hour degree before the third, fourth and fifth.
const PACE_HOURS: u16 = 24;

/// Classes a term: football players carry the full-time floor in the
/// season (12 hours) and a full load in the spring (15); a summer is two
/// sessions, more for a man far behind (proposed, not confirmed).
const FALL_CLASSES: u8 = 4;
const SPRING_CLASSES: u8 = 5;
const SUMMER_CLASSES: (u8, u8) = (2, 4);

/// How far a term's grades swing around his GPA, and each class around the
/// term, in grade points (proposed, not confirmed).
const TERM_SWING: f64 = 0.25;
const CLASS_SPREAD: f64 = 0.5;
/// A class graded under this is an F: no points, no hours.
const FAIL_UNDER: f64 = 1.0;
/// The chance the tutors and learning specialists pull a failing class up
/// to a D, at full academic support (proposed, not confirmed).
const SAVE: f64 = 0.5;
/// A term he stops going to class: the typical player's chance in a term
/// at a typical school, the share of his classes he walks away from (each
/// an F) and how far the rest fall. Real players who lose a term's
/// eligibility average a 1.13 term on half their hours (NCAA research,
/// 2008). Sized so about 1% of FBS players miss a postseason and 2% a
/// fall for grades, inside the 3.3% of term points FBS football loses on
/// eligibility, leavers included (APR, 2021-22 to 2024-25). Proposed, not
/// confirmed.
const LOST: f64 = 0.025;
const ABANDON: f64 = 0.6;
const LOST_DROP: f64 = 0.8;
/// A full load's hours in a fall and in a spring term.
const FALL_HOURS: u16 = FALL_CLASSES as u16 * HOURS as u16;
const SPRING_HOURS: u16 = SPRING_CLASSES as u16 * HOURS as u16;
/// A summer class's grade over his GPA: smaller classes, courses picked to
/// get him eligible and the academic staff's full time (proposed, not
/// confirmed).
const SUMMER_LIFT: f64 = 0.6;

/// The GPA he needs before his next year, after `years` years in school:
/// 90%, 95% and 100% of a 2.0 before the second, third and fourth (the
/// freshman's line is his core average, read in recruiting). Division I's
/// rule, read at every level for now (`GAPS.md`).
pub fn line_after(years: i32) -> f64 {
    match years {
        ..=1 => 1.8,
        2 => 1.9,
        _ => 2.0,
    }
}

/// The academic year in progress or just ended, by its fall's year: the
/// football year turns after the Super Bowl, so its spring and summer
/// belong to the year before.
pub fn academic_season(w: &World) -> i32 {
    if w.today < w.dates.fall_camp { w.year - 1 } else { w.year }
}

/// His year in school in the academic year in progress (1 for a first-year
/// man, 0 for an early enrollee's spring before his first fall): the years
/// he has been enrolled, whatever he played, as the NCAA's progress rules
/// read them.
pub fn year_now(w: &World, p: &Person) -> i32 {
    super::eligibility::school_year(p, academic_season(w))
}

/// Whether a college man is in his first term on campus: no term on his
/// record yet, in his first year.
pub fn first_term(w: &World, p: &Person) -> bool {
    p.stage == Stage::College && p.cal.term.is_none() && year_now(w, p) <= 1
}

/// A program's academic support for one student, 0-1: the academic center
/// (Capital lane C2, CP19) and the academic staff's read for him (support
/// departments), as the season step reads it.
pub(crate) fn support_read(room: f64, staff: f64) -> f64 {
    let acad = super::people::Support::zf(staff);
    clamp(0.3 + 0.5 * room + 0.2 * (0.5 + 0.5 * acad), 0.0, 1.0)
}

/// Each program's academic support for its students at risk (under
/// `AT_RISK_GPA`), then the rest.
fn supports(w: &World) -> Vec<[f64; 2]> {
    use super::departments::{self as dp, Area};
    use super::people::Who;
    let mut counts = vec![[0usize; 2]; w.programs.len()];
    for p in &w.people {
        if p.stage == Stage::College
            && let Some(e) = p.college.and_then(|c| counts.get_mut(c))
        {
            e[usize::from(p.bg.gpa >= AT_RISK_GPA)] += 1;
        }
    }
    (0..w.programs.len())
        .map(|k| {
            let room = super::capital::rooms::academic(&w.programs[k]);
            let a = dp::tiers(w, Who::Prog(k), Area::Academic, [counts[k][0], counts[k][1], 0]);
            [support_read(room, a[0]), support_read(room, a[1])]
        })
        .collect()
}

fn support_for(sup: &[[f64; 2]], c: usize, p: &Person) -> f64 {
    sup.get(c).map_or(0.5, |s| s[usize::from(p.bg.gpa >= AT_RISK_GPA)])
}

/// A term's draws: the world's seed, the academic year and the term, apart
/// from the low bits each draw's own tag takes.
fn term_seed(w: &World, season: i32, kind: TermKind) -> u64 {
    w.options.seed as u64 ^ ((season as u64) << 32) ^ ((kind as u64 + 1) << 52) ^ (0x7E2A << 24)
}

/// The chance he stops going to class this term: `LOST` for the typical
/// player at a typical school, more with a poor work ethic or
/// professionalism, a low mood or trouble, less with strong support.
fn lost_chance(p: &Person, support: f64, held: bool) -> f64 {
    let t = &p.player.personality;
    let work = clamp(1.0 - 0.08 * (t.work_ethic - 10.0), 0.4, 1.8);
    let business = clamp(1.0 - 0.05 * (t.traits.get(Trait::Professionalism) - 10.0), 0.6, 1.5);
    let mood = 1.0 + (-(p.mood as f64)).max(0.0);
    let trouble = if p.cal.trouble || p.on_notice { 2.0 } else { 1.0 };
    let held = if held { HELD_LOST } else { 1.0 };
    LOST * work * business * mood * trouble * held * (1.3 - support) / 0.8
}

/// A man held out of practice for grades (talk direction TD13) is walked
/// to class and sits in tutoring: half as likely to stop going (proposed,
/// not confirmed).
pub const HELD_LOST: f64 = 0.5;

/// One term's grades, class by class.
struct Grades {
    /// The term's GPA as his transcript shows it.
    gpa: f64,
    took: u8,
    passed: u8,
}

/// One term's grades: each class lands around the term, the term around his
/// academic level (`lift` over it in summer); a class under `FAIL_UNDER` is
/// an F unless the academic staff pulls it up to a D. In a term he stops
/// going to class he walks away from some classes and the rest fall.
fn draw(p: &Person, support: f64, classes: u8, lift: f64, seed: u64, held: bool) -> Grades {
    let id = p.player.id as u64;
    let lost = key_uniform(seed ^ 0x1057, id) < lost_chance(p, support, held);
    let center = p.bg.gpa + lift - if lost { LOST_DROP } else { 0.0 } + TERM_SWING * key_normal(seed ^ 0x5717, id);
    let (mut points, mut passed) = (0.0, 0u8);
    for k in 0..classes as u64 {
        if lost && key_uniform(seed ^ (0xAB << 16) ^ k, id) < ABANDON {
            continue;
        }
        let g = center + CLASS_SPREAD * key_normal(seed ^ (0xC1A5 << 8) ^ k, id);
        if g >= FAIL_UNDER || key_uniform(seed ^ (0x5A7E << 8) ^ k, id) < SAVE * support {
            points += clamp(g, 1.0, 4.0);
            passed += HOURS;
        }
    }
    let n = classes.max(1) as f64;
    Grades { gpa: points / n, took: classes * HOURS, passed }
}

/// The hours of full loads before a term in his `year` in school: what a
/// record that starts after his first term (a world made before term
/// grades) stands in for at his academic level.
fn hours_before(year: i32, kind: TermKind) -> u16 {
    if year < 1 {
        return 0;
    }
    (FALL_HOURS + SPRING_HOURS) * (year - 1) as u16
        + match kind {
            TermKind::Fall => 0,
            TermKind::Spring => FALL_HOURS,
            TermKind::Summer => FALL_HOURS + SPRING_HOURS,
        }
}

/// Writes a term on his record: its hours toward his degree and its grades
/// into his cumulative GPA by their hours. His academic level stays as it
/// is.
fn post(p: &mut Person, season: i32, kind: TermKind, g: Grades) -> Term {
    let year = super::eligibility::school_year(p, season);
    // A record starts at his first term: a spring start counts its year
    // from the next fall. One that starts later puts the terms before it at
    // his academic level.
    let level = p.bg.gpa as f32;
    let start = || {
        let first = if kind == TermKind::Fall { year } else { year + 1 };
        Term { first: first.clamp(1, 255) as u8, cum: level, tried: hours_before(year, kind), ..Default::default() }
    };
    let mut t = p.cal.term.unwrap_or_else(start);
    let (tried, took) = (t.tried as f64, g.took as f64);
    t.cum = ((t.cum as f64 * tried + g.gpa * took) / (tried + took).max(1.0)) as f32;
    t.tried = t.tried.saturating_add(g.took as u16);
    if kind != TermKind::Summer && (kind == TermKind::Fall || t.season != season as i16) {
        t.year = 0;
    }
    if kind == TermKind::Fall {
        t.short = 0;
    }
    t.season = season as i16;
    t.kind = kind;
    t.gpa = g.gpa as f32;
    t.took = g.took;
    t.passed = g.passed;
    if kind != TermKind::Summer {
        t.year = t.year.saturating_add(g.passed);
    }
    t.total = t.total.saturating_add(g.passed as u16);
    p.cal.term = Some(t);
    t
}

/// What leaves him short for next fall on his record after the spring term
/// (`SHORT_*`; only the summer-fixable ones after summer school). A
/// graduate student answers only to the term's hours.
pub(crate) fn verdict(p: &Person, t: &Term, season: i32, had_fall: bool, summer: bool) -> u8 {
    let mut s = 0;
    if !summer {
        if t.passed < TERM_HOURS {
            s |= SHORT_TERM;
        }
        if had_fall && t.year < YEAR_HOURS && !p.cal.graduated {
            s |= SHORT_YEAR;
        }
    }
    let years = super::eligibility::school_year(p, season);
    let on_record = years - t.first as i32 + 1;
    if !p.cal.graduated && years >= 1 {
        if (t.cum as f64) < line_after(years) {
            s |= SHORT_GPA;
        }
        if on_record >= 1 && t.total < PACE_HOURS * on_record as u16 {
            s |= SHORT_PACE;
        }
    }
    s
}

/// His university's own standing after the spring term (every four-year
/// school's rule, not the NCAA's): on probation since the fall, his
/// cumulative GPA under 2.0 after it, a spring term under 2.0 with the
/// cumulative still under 2.0 suspends him from school. A spring term of 2.0
/// or better keeps him enrolled on probation. `t` is his record with the
/// spring term on it.
pub(crate) fn suspended(t: &Term) -> bool {
    let (tried, took) = (t.tried as f64, t.took as f64);
    if t.kind != TermKind::Spring || tried <= took {
        return false;
    }
    let before = (t.cum as f64 * tried - t.gpa as f64 * took) / (tried - took);
    before < GOOD_STANDING && (t.gpa as f64) < GOOD_STANDING && (t.cum as f64) < GOOD_STANDING
}

/// The hours toward his degree he needs by next fall.
fn pace_need(p: &Person, t: &Term, season: i32) -> u16 {
    let on_record = super::eligibility::school_year(p, season) - t.first as i32 + 1;
    PACE_HOURS * on_record.max(0) as u16
}

/// The reasons in plain words, for his notes and the report.
fn reasons(p: &Person, t: &Term, short: u8, season: i32) -> String {
    let mut v: Vec<String> = Vec::new();
    if short & SHORT_TERM != 0 {
        v.push(format!("passed {} of {} hours in the {} term", t.passed, t.took, t.kind.name()));
    }
    if short & SHORT_YEAR != 0 {
        v.push(format!("{} hours over the fall and spring, under {YEAR_HOURS}", t.year));
    }
    if short & SHORT_GPA != 0 {
        let line = line_after(super::eligibility::school_year(p, season));
        v.push(format!("a {:.2} GPA, under the {line:.1} he needs", t.cum));
    }
    if short & SHORT_PACE != 0 {
        v.push(format!("{} hours toward his degree, under the {} he needs", t.total, pace_need(p, t, season)));
    }
    if short & SHORT_SUSPENDED != 0 {
        v.push(format!(
            "suspended by the university: a {:.2} spring term on academic probation, his GPA still under 2.0",
            t.gpa
        ));
    }
    v.join(", ")
}

/// Finals week (A22): the fall term's grades for every college player.
/// Poor grades put a player behind in class: his lean to leave grows a
/// little.
pub(crate) fn fall_term(w: &mut World) {
    let date = w.today;
    let season = w.year;
    let seed = term_seed(w, season, TermKind::Fall);
    let sup = supports(w);
    let held = held_ids(w);
    w.people.par_iter_mut().for_each(|p| {
        let (Stage::College, Some(c)) = (p.stage, p.college) else { return };
        let support = support_for(&sup, c, p);
        let grades = draw(p, support, FALL_CLASSES, 0.0, seed, held.binary_search(&p.player.id).is_ok());
        let t = post(p, season, TermKind::Fall, grades);
        if (t.gpa < 2.0 || t.passed < t.took) && p.cal.lean > 0.0 {
            p.cal.lean *= 1.1;
            p.cal.lean_events.push((date, "behind in class after finals", 1.1));
        }
    });
}

/// The week after finals (A23): a player who passed under 6 hours in the
/// fall term misses his team's bowl or playoff games and spring practice;
/// the spring term's grades decide the fall. Junior college players are
/// judged by their own rules. The ids flagged, with whether his team is
/// still playing.
pub(crate) fn fall_check(w: &mut World, playing: &[bool]) -> Vec<(u32, bool)> {
    let season = w.year;
    let programs = &w.programs;
    w.people
        .par_iter_mut()
        .filter_map(|p| {
            let (Stage::College, Some(c)) = (p.stage, p.college) else { return None };
            let prog = &programs[c];
            if prog.division == Division::JUCO {
                return None;
            }
            let t = p.cal.term.filter(|t| t.season == season as i16 && t.kind == TermKind::Fall)?;
            if t.passed >= TERM_HOURS {
                return None;
            }
            p.cal.fall_ineligible = true;
            let age = p.row_age();
            let still = playing.get(c).copied().unwrap_or(false);
            let what = match (still, !super::college::last_season(p, prog.division, season)) {
                (true, true) => "for the postseason and spring practice ",
                (true, false) => "for the postseason ",
                (false, true) => "for spring practice ",
                (false, false) => "",
            };
            p.note(format!(
                "Academically ineligible {what}at {age} after the fall term: passed {} of {} hours (a {:.2} term).",
                t.passed, t.took, t.gpa
            ));
            Some((p.player.id, still))
        })
        .collect()
}

/// The spring term ends (A23): the spring term's grades, then the NCAA's
/// progress check for the fall. A player short on the term's or the year's
/// hours sits the fall; one short only on his GPA or his degree's pace has
/// summer school to fix it (`summer`). Junior college players are judged by
/// their own rules. Returns the players out whatever the summer brings.
pub(crate) fn spring_check(w: &mut World) -> u32 {
    let season = w.year - 1;
    let seed = term_seed(w, season, TermKind::Spring);
    let sup = supports(w);
    let held = held_ids(w);
    let programs = &w.programs;
    w.people
        .par_iter_mut()
        .map(|p| {
            // The spring term's grades replace the fall term's verdict.
            p.cal.fall_ineligible = false;
            let (Stage::College, Some(c)) = (p.stage, p.college) else { return 0 };
            let juco = programs[c].division == Division::JUCO;
            if !juco {
                // The old check's roll stays so the rest of his stream does
                // not move.
                let _ = p.rng.next();
            }
            let had_fall = p.cal.term.is_some_and(|t| t.season == season as i16 && t.kind == TermKind::Fall);
            let support = support_for(&sup, c, p);
            let grades = draw(p, support, SPRING_CLASSES, 0.0, seed, held.binary_search(&p.player.id).is_ok());
            let mut t = post(p, season, TermKind::Spring, grades);
            if juco {
                return 0;
            }
            let mut short = verdict(p, &t, season, had_fall, false);
            if had_fall && !p.cal.graduated && suspended(&t) {
                short |= SHORT_SUSPENDED;
            }
            t.short = short;
            p.cal.term = Some(t);
            if short == 0 {
                return 0;
            }
            p.cal.spring_ineligible = true;
            let age = p.row_age();
            let why = reasons(p, &t, short, season);
            if short & !FIXABLE != 0 {
                p.note(format!("Academically ineligible for the fall at {age} after the spring term: {why}."));
                1
            } else {
                p.note(format!(
                    "Short for the fall at {age} after the spring term ({why}): summer school can still fix it."
                ));
                0
            }
        })
        .sum()
}

/// Summer school, before fall camp: a player short only on his GPA or his
/// degree's pace takes two to four classes at his school, as many as the
/// hours and the GPA he is short need, and is cleared for the fall if they
/// get him there. Returns the players still short.
pub(crate) fn summer(w: &mut World) -> u32 {
    let season = w.year - 1;
    let seed = term_seed(w, season, TermKind::Summer);
    let sup = supports(w);
    w.people
        .par_iter_mut()
        .map(|p| {
            let (Stage::College, Some(c)) = (p.stage, p.college) else { return 0 };
            if !p.cal.spring_ineligible {
                return 0;
            }
            let Some(t) = p.cal.term.filter(|t| t.season == season as i16 && t.kind == TermKind::Spring) else {
                return 0;
            };
            if t.short == 0 || t.short & !FIXABLE != 0 {
                return 0;
            }
            // Enough classes to make up the hours he is behind and to lift
            // his GPA over the line if they go as summer classes go for him,
            // two at least and four at most.
            let behind = pace_need(p, &t, season).saturating_sub(t.total);
            let (line, cum) = (line_after(super::eligibility::school_year(p, season)), t.cum as f64);
            let lift = if cum < line {
                let hope = (p.bg.gpa + SUMMER_LIFT).min(4.0);
                let hours = t.tried as f64 * (line - cum) / (hope - line).max(0.01);
                (hours / HOURS as f64).ceil().min(9.0) as u16
            } else {
                0
            };
            let classes = (behind.div_ceil(HOURS as u16).max(lift) as u8).clamp(SUMMER_CLASSES.0, SUMMER_CLASSES.1);
            let support = sup.get(c).map_or(0.5, |s| s[0]);
            let grades = draw(p, support, classes, SUMMER_LIFT, seed, false);
            let mut after = post(p, season, TermKind::Summer, grades);
            let short = verdict(p, &after, season, false, true);
            after.short = short;
            p.cal.term = Some(after);
            let age = p.row_age();
            if short == 0 {
                p.cal.spring_ineligible = false;
                p.note(format!(
                    "Summer school got him eligible for the fall at {age}: passed {} of {} hours (a {:.2} summer).",
                    after.passed, after.took, after.gpa
                ));
                0
            } else {
                let why = reasons(p, &after, short, season);
                p.note(format!(
                    "Still short after summer school at {age} ({why}): academically ineligible for the fall."
                ));
                1
            }
        })
        .sum()
}

/// Fall camp, once summer school is done: every man still out for the fall
/// for grades. Real men rarely sit for grades twice at one school: one his
/// university has suspended (`suspended`) can't enroll, and a man ruled
/// out a second time on his record has used up his school's patience (it
/// may cancel his aid once he renders himself ineligible, NCAA Bylaw
/// 15.3.4.1). Either leaves: to a junior college to play on and rebuild his
/// transcript by his love of the game and the seasons he has left there,
/// or out of football. Everyone else ruled out stays and sits the fall.
/// Junior college players answer to their own rules. Returns the men who
/// left for a junior college and those who left football; the season step
/// that follows reads who sits.
pub(crate) fn ruled_out(w: &mut World) -> (u32, u32) {
    let season = w.year;
    let seed = term_seed(w, season - 1, TermKind::Summer) ^ 0x0BAD_0000;
    let out: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::College
                && p.cal.spring_ineligible
                && p.college.is_some_and(|c| w.programs[c].division != Division::JUCO)
        })
        .collect();
    let mut room: Vec<isize> = w
        .programs
        .iter()
        .map(|prog| {
            if prog.division == Division::JUCO && prog.plays(season) {
                super::ncaa::roster_limits(prog, season).0 as isize - prog.roster.len() as isize
            } else {
                0
            }
        })
        .collect();
    let (mut juco, mut done) = (0, 0);
    let mut events = Vec::new();
    for i in out {
        let Some(c) = w.people[i].college else { continue };
        let Some(mut t) = w.people[i].cal.term else { continue };
        t.sits = t.sits.saturating_add(1);
        w.people[i].cal.term = Some(t);
        let suspended = t.short & SHORT_SUSPENDED != 0;
        if !suspended && t.sits < 2 {
            continue;
        }
        let p = &w.people[i];
        let id = p.player.id;
        let love = (p.player.personality.love_of_game / 20.0).clamp(0.0, 1.0);
        let left = super::eligibility::juco_open(p) && !super::college::no_season_left(p, Division::JUCO, season - 1);
        let go = left && key_uniform(seed, id as u64) < love.powf(JUCO_POW);
        // The junior college nearest home with room: one in his home state
        // first, then the one whose region reaches him most.
        let home = p.home_state;
        let to = go
            .then(|| {
                (0..w.programs.len()).filter(|&j| room[j] > 0).max_by(|&a, &b| {
                    let key = |j: usize| {
                        let q = &w.programs[j];
                        (u8::from(q.state == home), q.footprint.get(home).copied().unwrap_or(0.0))
                    };
                    let (ka, kb) = (key(a), key(b));
                    ka.0.cmp(&kb.0).then(ka.1.total_cmp(&kb.1)).then(b.cmp(&a))
                })
            })
            .flatten();
        super::front_office::college::drop_deals(w, id);
        let from = w.program_name(c).to_string();
        let why = if suspended {
            "after the university suspended him for grades"
        } else {
            "after a second year ruled out for grades"
        };
        let loud = w.people[i].stars >= 4 || w.people[i].last_role == Some(crate::player::PlayingTime::Starter);
        let to_name = to.map(|j| w.program_name(j).to_string());
        let p = &mut w.people[i];
        let age = p.row_age();
        p.cal.nil_deal = None;
        p.cal.nil_keep = None;
        p.nil_income = p.brand as f64;
        let text = match (to, to_name) {
            (Some(j), Some(to_name)) => {
                room[j] -= 1;
                p.college = Some(j);
                p.path.push(j);
                p.transfers += 1;
                p.juco = true;
                // He plays his first fall there if the transcript he brings
                // meets the NJCAA's line; otherwise he sits it in class.
                p.cal.spring_ineligible = (t.cum as f64) < NJCAA_LINE;
                let sits = if p.cal.spring_ineligible { " He sits his first fall there in class." } else { "" };
                p.note(format!(
                    "Left {from} at {age} {why} and enrolled at {to_name} (JUCO) to rebuild his grades.{sits}"
                ));
                juco += 1;
                w.kept.note_college(i, j);
                format!("{} ({}) leaves {from} {why} and enrolls at {to_name}.", p.name, p.player.position)
            }
            _ => {
                p.cal.spring_ineligible = false;
                p.stage = Stage::Done;
                p.note(format!("Left {from} at {age} {why} and walked away from football."));
                done += 1;
                format!("{} ({}) leaves {from} {why}.", p.name, p.player.position)
            }
        };
        if loud || w.seat_program(c) {
            let p = &w.people[i];
            let e = crate::calendar::Event::new(
                w.today,
                crate::calendar::Level::College,
                crate::calendar::Kind::Academic,
                crate::calendar::Loudness::Small,
                text,
            )
            .program(c)
            .person(p.player.id, &p.name)
            .school_link(c, &w.programs[c].real_name);
            events.push(e);
        }
    }
    for e in events {
        w.calendar.post(e);
    }
    w.rebuild_rosters();
    (juco, done)
}

/// The men your grades rule holds, sorted (TD13).
fn held_ids(w: &World) -> Vec<u32> {
    let mut v: Vec<u32> = w.folk.rules.held.iter().map(|x| x.0).collect();
    v.sort_unstable();
    v
}

/// One program's academic support for one of its students (`supports`
/// for a single program, as the grade check reads it).
fn support_at(w: &World, c: usize, p: &Person) -> f64 {
    use super::departments::{self as dp, Area};
    use super::people::Who;
    let Some(prog) = w.programs.get(c) else { return 0.5 };
    let mut n = [0usize; 2];
    for &i in &prog.roster {
        if let Some(q) = w.people.get(i).filter(|q| q.stage == Stage::College) {
            n[usize::from(q.bg.gpa >= AT_RISK_GPA)] += 1;
        }
    }
    let room = super::capital::rooms::academic(prog);
    let a = dp::tiers(w, Who::Prog(c), Area::Academic, [n[0], n[1], 0]);
    support_read(room, a[usize::from(p.bg.gpa >= AT_RISK_GPA)])
}

/// The college term in class on day `d`, by its fall's year: the fall term
/// from the fourth Monday of August to finals week (the second Monday of
/// December), the spring term from the spring semester's first day (12
/// January) to the spring term's end (the second Friday of May), the same
/// days the calendar keeps (`calendar::anchors`), read from the day itself
/// since the calendar's year turns after the Super Bowl. None between terms
/// and in summer (TD13's weekly grade check runs only in term).
pub fn term_on(d: crate::calendar::Date) -> Option<(i32, TermKind)> {
    use crate::calendar::{Date, Weekday};
    let y = d.year();
    if d >= Date::ymd(y, 1, 12) && d < Date::nth_weekday(y, 5, Weekday::Fri, 2) {
        return Some((y - 1, TermKind::Spring));
    }
    (d >= Date::nth_weekday(y, 8, Weekday::Mon, 4) && d < Date::nth_weekday(y, 12, Weekday::Mon, 2))
        .then_some((y, TermKind::Fall))
}

/// How his classes stand this week (TD13's grade check): the term in
/// progress as it would land today, from his academic level as it is now
/// (tutoring lifts it) and his school's support, on the term's own draws,
/// so the professors' reports say how it is really going. The term's GPA
/// so far and the classes he is failing. None out of term.
pub fn pace(w: &World, p: &Person, held: bool) -> Option<(f64, u8)> {
    let (Stage::College, Some(c)) = (p.stage, p.college) else { return None };
    let (season, kind) = term_on(w.today)?;
    let classes = if kind == TermKind::Fall { FALL_CLASSES } else { SPRING_CLASSES };
    let g = draw(p, support_at(w, c, p), classes, 0.0, term_seed(w, season, kind), held);
    Some((g.gpa, (g.took - g.passed) / HOURS))
}

/// His GPA as his school has it: a college player's cumulative GPA on his
/// transcript once he has a term on it, otherwise his academic level (a
/// high schooler's transcript is his level). Every read of his grades as
/// they stand goes through this; his terms are drawn around the level.
pub fn gpa(p: &Person) -> f64 {
    match p.cal.term {
        Some(t) if p.stage == Stage::College => t.cum as f64,
        _ => p.bg.gpa,
    }
}

/// His line in the academic report (lane 13's takeover, `academic`): out
/// for grades and why, or at risk of it, from his term grades and the
/// line he must meet by next fall. None when his grades are no worry.
pub fn report_line(w: &World, p: &Person) -> Option<String> {
    let season = academic_season(w);
    match p.stage {
        Stage::College => {
            let t = p.cal.term;
            if p.cal.fall_ineligible {
                return Some(match t.filter(|t| t.kind == TermKind::Fall) {
                    Some(t) => {
                        format!("academically ineligible: passed {} of {} hours in the fall term", t.passed, t.took)
                    }
                    None => "academically ineligible after the fall term".into(),
                });
            }
            if p.cal.spring_ineligible {
                let Some(t) = t else { return Some("academically ineligible for the fall".into()) };
                let why = reasons(p, &t, t.short, t.season as i32);
                return Some(if t.short & !FIXABLE == 0 && t.kind == TermKind::Spring {
                    format!("short for the fall unless summer school fixes it: {why}")
                } else if why.is_empty() {
                    "academically ineligible for the fall".into()
                } else {
                    format!("academically ineligible for the fall: {why}")
                });
            }
            // A transfer sitting out his year sits under the transfer rules,
            // not for grades.
            if p.cal.academic_sit && !p.cal.sitting_transfer {
                return Some(if w.today >= w.dates.fall_camp {
                    "academically ineligible this season".into()
                } else {
                    "sat last season for grades".into()
                });
            }
            let mut v: Vec<String> = Vec::new();
            let years = super::eligibility::school_year(p, season);
            let gpa = gpa(p);
            if !p.cal.graduated && years >= 1 && gpa < line_after(years) {
                v.push(format!("a {gpa:.2} GPA, under the {:.1} he needs by next fall", line_after(years)));
            }
            if let Some(t) = t.filter(|t| t.season as i32 >= season - 1) {
                let failed = t.failed();
                if t.gpa < 2.0 || failed > 0 {
                    let mut s = format!("a {:.2} {} term", t.gpa, t.kind.name());
                    if failed > 0 {
                        let n = t.took / HOURS;
                        s.push_str(&format!(", failed {failed} of {n} classes"));
                    }
                    v.push(s);
                }
            }
            if v.is_empty() {
                return None;
            }
            Some(format!("{}: on the watch list", v.join("; ")))
        }
        Stage::HighSchool => {
            if p.cal.hs_grade_out > 0 {
                let n = p.cal.hs_grade_out;
                return Some(format!("missed {n} game{} for grades this season", if n == 1 { "" } else { "s" }));
            }
            let line = crate::training::seat::eligibility_line(crate::training::rules::Tier::High, 0);
            (p.bg.gpa < line)
                .then(|| format!("a {:.2} GPA, under the {line:.1} to play: at risk at the next grade check", p.bg.gpa))
        }
        _ => None,
    }
}
