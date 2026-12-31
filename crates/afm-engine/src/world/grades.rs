//! Term grades (2026-12-11, thread "Fix too many players failing class").
//!
//! The academic report put about one college player in ten on its watch
//! list, "below a 2.0 last term", by a roll on his professionalism: the
//! world kept one GPA and no term grades, so nothing could say who really
//! had a bad term, and the term checks rolled a chance from the GPA alone.
//! Each college term now has its grades, class by class, around his
//! academic level (`Background::gpa`, which his terms never move), with his
//! work and his school's academic support; his transcript keeps its own
//! cumulative GPA from those terms (`gpa`); and his own level's
//! progress-toward-degree rules read the transcript (`progress`): the hours
//! he passes in a term, over the fall and spring and in the year, and a
//! cumulative GPA line, the year's hours and the GPA fixable in summer
//! school. How it works:
//! `docs/reference/how-it-works/recruiting.md`, "Academics and
//! eligibility". Sizes proposed, not confirmed.

use crate::same::Same;
use rayon::prelude::*;

use super::classes::{self, Class};
use super::data::Division;
use super::progress::{self, GOOD_STANDING, NINE_BACK, NINE_GAMES, NINE_HOURS, NINE_REPAIR};
use super::season::{AT_RISK_GPA, key_normal, key_uniform};
use super::{Person, Stage, World};
use crate::calendar::{Date, Weekday};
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
    /// Games he misses at the start of next season for passing under 9
    /// hours in the fall term (Division I football, `progress`).
    #[serde(default)]
    pub nine: u8,
    /// He has had all four of those games back once: any other time 27
    /// hours give him two.
    #[serde(default)]
    pub nine_back: bool,
}

impl Term {
    /// Classes he failed in the last term.
    pub fn failed(&self) -> u8 {
        self.took.saturating_sub(self.passed) / HOURS
    }
}

/// Under his level's hours in the spring term (Division I's 6): out for the
/// fall (summer school can't fix it).
pub const SHORT_TERM: u8 = 1;
/// Under his level's hours over the fall and spring terms (Division I's 18).
pub const SHORT_YEAR: u8 = 2;
/// Under the GPA line for his next year (summer school can fix it).
pub const SHORT_GPA: u8 = 4;
/// Behind the hours his level asks with summer school's counted: 24 in the
/// year, or a year on his whole record (summer school can fix it).
pub const SHORT_PACE: u8 = 8;
/// Academically suspended by his university after the spring term
/// (`suspended`): out of school, so nothing in summer fixes it.
pub const SHORT_SUSPENDED: u8 = 16;
/// What summer school can fix.
const FIXABLE: u8 = SHORT_GPA | SHORT_PACE;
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
pub(super) const HOURS: u8 = 3;

/// Classes a term: football players carry the full-time floor in the
/// season (12 hours) and a full load in the spring (15); a summer is two
/// sessions, more for a man far behind (proposed, not confirmed).
const FALL_CLASSES: u8 = 4;
const SPRING_CLASSES: u8 = 5;
const SUMMER_CLASSES: (u8, u8) = (2, 4);

/// How far a term's grades swing around his GPA, and each class around the
/// term, in grade points (proposed, not confirmed).
pub(super) const TERM_SWING: f64 = 0.25;
pub(super) const CLASS_SPREAD: f64 = 0.5;
/// A class graded under this is an F: no points, no hours.
pub(super) const FAIL_UNDER: f64 = 1.0;
/// The chance the tutors and learning specialists pull a failing class up
/// to a D, at full academic support (proposed, not confirmed).
pub(super) const SAVE: f64 = 0.5;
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
pub(super) const SUMMER_LIFT: f64 = 0.6;
/// The same for a man who has nothing to make up and takes the course he
/// would have taken anyway: four-week summer courses still bring better
/// grades than a semester's (Austin and Gustafson 2006, 45,000 grades).
/// Proposed, not confirmed.
const SUMMER_OWN: f64 = 0.3;

/// Summer school's sessions, four weeks each over the eight weeks of summer
/// workouts. A man who has nothing to make up takes one class in each.
pub const SESSIONS: u8 = 2;
/// Days of class in a session.
const SESSION_DAYS: f64 = 20.0;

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
    p.stage == Stage::College && no_term_yet(p) && year_now(w, p) <= 1
}

/// No fall or spring term on his record: nothing at all, or only a summer
/// class before his first fall.
pub(super) fn no_term_yet(p: &Person) -> bool {
    p.cal.term.is_none_or(|t| t.kind == TermKind::Summer && i32::from(t.season) < p.class_of)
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
pub(super) fn supports(w: &World) -> Vec<[f64; 2]> {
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

pub(super) fn support_for(sup: &[[f64; 2]], c: usize, p: &Person) -> f64 {
    sup.get(c).map_or(0.5, |s| s[usize::from(p.bg.gpa >= AT_RISK_GPA)])
}

/// A term's draws: the world's seed, the academic year and the term, apart
/// from the low bits each draw's own tag takes.
pub(super) fn term_seed(w: &World, season: i32, kind: TermKind) -> u64 {
    w.options.seed as u64 ^ ((season as u64) << 32) ^ ((kind as u64 + 1) << 52) ^ (0x7E2A << 24)
}

/// The chance he stops going to class this term: `LOST` for the typical
/// player at a typical school, more with a poor work ethic or
/// professionalism, a low mood or trouble, less with strong support, and
/// what his coaches' class rule and their last word on it did to how he goes
/// this week (`classes::Going::pull`).
fn lost_chance(p: &Person, pull: f64, support: f64, held: bool) -> f64 {
    let held = if held { HELD_LOST } else { 1.0 };
    LOST * classes::makeup(p) * classes::lately(p) * held * pull.same_exp() * (1.3 - support) / 0.8
}

/// Whether this is a term he stops going to class, as he stands today. The
/// attendance record (`classes`) has him missing for it.
pub(super) fn lost(p: &Person, support: f64, held: bool, seed: u64) -> bool {
    lost_under(p, p.cal.going.map_or(0.0, |g| f64::from(g.pull)), support, held, seed)
}

/// The same with what his coaches do to how he goes this week (`pull`) not
/// yet on his record.
pub(super) fn lost_under(p: &Person, pull: f64, support: f64, held: bool, seed: u64) -> bool {
    key_uniform(seed ^ 0x1057, p.player.id as u64) < lost_chance(p, pull, support, held)
}

/// A man held out of practice for grades (talk direction TD13) is walked
/// to class and sits in tutoring: half as likely to stop going (proposed,
/// not confirmed).
pub const HELD_LOST: f64 = 0.5;

/// One term's grades, class by class.
pub(super) struct Grades {
    /// The term's GPA as his transcript shows it.
    pub(super) gpa: f64,
    took: u8,
    pub(super) passed: u8,
    /// His lowest mark in a class he passed (4.0 with none).
    pub(super) low: f64,
}

/// One term's grades: each class lands around the term, the term around his
/// academic level (`lift` over it in summer); a class under `FAIL_UNDER` is
/// an F unless the academic staff pulls it up to a D. The days of class he
/// skipped past his usual come off the term (`went`). In a term he stops
/// going to class he walks away from some classes and the rest fall instead.
pub(super) fn draw(p: &Person, support: f64, classes: u8, lift: f64, seed: u64, held: bool, went: Class) -> Grades {
    let id = p.player.id as u64;
    let lost = lost(p, support, held, seed);
    let off = if lost { LOST_DROP } else { went.cost };
    let center = p.bg.gpa + lift - off + went.swing * key_normal(seed ^ 0x5717, id);
    let (mut points, mut passed, mut low) = (0.0, 0u8, 4.0f64);
    for k in 0..classes as u64 {
        if lost && key_uniform(seed ^ (0xAB << 16) ^ k, id) < ABANDON {
            continue;
        }
        let g = center + CLASS_SPREAD * key_normal(seed ^ (0xC1A5 << 8) ^ k, id);
        if g >= FAIL_UNDER || key_uniform(seed ^ (0x5A7E << 8) ^ k, id) < SAVE * support {
            let mark = clamp(g, 1.0, 4.0);
            points += mark;
            passed += HOURS;
            low = low.min(mark);
        }
    }
    let n = classes.max(1) as f64;
    Grades { gpa: points / n, took: classes * HOURS, passed, low }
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
        t.nine = 0;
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
/// by his level's rules (`SHORT_*`; only the summer-fixable ones after
/// summer school). A graduate student answers only to the term's hours.
pub(crate) fn verdict(p: &Person, t: &Term, division: Division, season: i32, had_fall: bool, summer: bool) -> u8 {
    let ask = progress::hours(division, season);
    let mut s = 0;
    if !summer {
        if t.passed < ask.spring {
            s |= SHORT_TERM;
        }
        if had_fall && t.year < ask.year && !p.cal.graduated {
            s |= SHORT_YEAR;
        }
    }
    let years = super::eligibility::school_year(p, season);
    if !p.cal.graduated && years >= 1 {
        if (t.cum as f64) < progress::line_after(division, season, years) {
            s |= SHORT_GPA;
        }
        let (has, need) = behind(p, t, division, season);
        if has < need {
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

/// The hours his level reads with summer school's counted, and the hours it
/// asks by next fall: his whole record's or the year's, whichever leaves
/// him shorter.
fn behind(p: &Person, t: &Term, division: Division, season: i32) -> (u16, u16) {
    let ask = progress::hours(division, season);
    let on_record = (super::eligibility::school_year(p, season) - t.first as i32 + 1).max(0) as u16;
    if on_record == 0 {
        return (t.total, 0);
    }
    let record = (t.total, ask.pace * on_record);
    let summer = if t.kind == TermKind::Summer { t.passed } else { 0 };
    let year = ((t.year + summer) as u16, ask.year_all as u16);
    let short = |x: (u16, u16)| x.1.saturating_sub(x.0);
    if short(year) > short(record) { year } else { record }
}

/// The reasons in plain words, for his notes and the report.
fn reasons(p: &Person, t: &Term, short: u8, division: Division, season: i32) -> String {
    let mut v: Vec<String> = Vec::new();
    if short & SHORT_TERM != 0 {
        v.push(format!("passed {} of {} hours in the {} term", t.passed, t.took, t.kind.name()));
    }
    if short & SHORT_YEAR != 0 {
        v.push(format!("{} hours over the fall and spring, under {}", t.year, progress::hours(division, season).year));
    }
    if short & SHORT_GPA != 0 {
        let line = progress::line_after(division, season, super::eligibility::school_year(p, season));
        v.push(format!("a {:.2} GPA, under the {line:.1} he needs", t.cum));
    }
    if short & SHORT_PACE != 0 {
        let (has, need) = behind(p, t, division, season);
        v.push(format!("{has} hours toward his degree, under the {need} he needs"));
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
    let days = class_days(season, TermKind::Fall);
    let sup = supports(w);
    let held = held_ids(w);
    w.people.par_iter_mut().for_each(|p| {
        let (Stage::College, Some(c)) = (p.stage, p.college) else { return };
        let support = support_for(&sup, c, p);
        let went = Class::of(p, season, TermKind::Fall, days);
        let grades = draw(p, support, FALL_CLASSES, 0.0, seed, held.binary_search(&p.player.id).is_ok(), went);
        let t = post(p, season, TermKind::Fall, grades);
        if (t.gpa < 2.0 || t.passed < t.took) && p.cal.lean > 0.0 {
            p.cal.lean *= 1.1;
            p.cal.lean_events.push((date, "behind in class after finals", 1.1));
        }
    });
}

/// The week after finals (A23): a player who passed under his level's hours
/// in the fall term (6 at Division I, `progress`) misses his team's bowl or
/// playoff games and spring practice; the spring term's grades decide the
/// fall. At Division I one under 9 hours also owes the first four games of
/// next season, unless 27 hours by then win them back (`summer`). Junior
/// college players are judged by their own rules. The ids flagged, with
/// whether his team is still playing.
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
            let mut t = p.cal.term.filter(|t| t.season == season as i16 && t.kind == TermKind::Fall)?;
            let ask = progress::hours(prog.division, season);
            let first = super::eligibility::school_year(p, season) <= 1;
            let age = p.row_age();
            let nine = progress::nine_hour_rule(prog.division, season)
                && t.passed < NINE_HOURS
                && !super::college::last_season(p, prog.division, season);
            if nine {
                t.nine = NINE_GAMES;
                p.cal.term = Some(t);
            }
            if t.passed >= if first { ask.fall_first } else { ask.fall } {
                if nine {
                    p.note(format!(
                        "Passed {} of {} hours in the fall term at {age}: under football's 9-hour rule he misses the first {NINE_GAMES} games of next season unless summer school brings him to {NINE_REPAIR} hours.",
                        t.passed, t.took
                    ));
                }
                return None;
            }
            p.cal.fall_ineligible = true;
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

/// The spring term ends (A23): the spring term's grades, then his level's
/// progress check for the fall (`progress`). A player short on the term's or the year's
/// hours sits the fall; one short only on his GPA or his degree's pace has
/// summer school to fix it (`summer`). Junior college players are judged by
/// their own rules. Returns the players out whatever the summer brings.
pub(crate) fn spring_check(w: &mut World) -> u32 {
    let season = w.year - 1;
    let seed = term_seed(w, season, TermKind::Spring);
    let days = class_days(season, TermKind::Spring);
    let sup = supports(w);
    let held = held_ids(w);
    let programs = &w.programs;
    w.people
        .par_iter_mut()
        .map(|p| {
            // The spring term's grades replace the fall term's verdict.
            p.cal.fall_ineligible = false;
            let (Stage::College, Some(c)) = (p.stage, p.college) else { return 0 };
            let division = programs[c].division;
            let juco = division == Division::JUCO;
            if !juco {
                // The old check's roll stays so the rest of his stream does
                // not move.
                let _ = p.rng.next();
            }
            let had_fall = p.cal.term.is_some_and(|t| t.season == season as i16 && t.kind == TermKind::Fall);
            let support = support_for(&sup, c, p);
            let went = Class::of(p, season, TermKind::Spring, days);
            let grades = draw(p, support, SPRING_CLASSES, 0.0, seed, held.binary_search(&p.player.id).is_ok(), went);
            let mut t = post(p, season, TermKind::Spring, grades);
            if juco {
                return 0;
            }
            let mut short = verdict(p, &t, division, season, had_fall, false);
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
            let why = reasons(p, &t, short, division, season);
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

/// His record after the spring term when summer school has something to make
/// up for him: his GPA or his hours for the fall, or the first games of next
/// season (`Term::nine`), with nothing on it a summer can't fix.
pub(super) fn makes_up(p: &Person, division: Division, season: i32) -> Option<Term> {
    let t = p.cal.term.filter(|t| t.season == season as i16 && t.kind == TermKind::Spring)?;
    let short = p.cal.spring_ineligible;
    let owes = t.nine > 0 && progress::nine_hour_rule(division, season);
    ((short || owes) && !(t.short == 0 && short) && t.short & !FIXABLE == 0).then_some(t)
}

/// The classes he takes for it: enough to make up the hours he is behind and
/// to lift his GPA over the line if they go as summer classes go for him, two
/// at least and four at most.
fn repairs(p: &Person, t: &Term, division: Division, season: i32) -> u8 {
    let owes = t.nine > 0 && progress::nine_hour_rule(division, season);
    let (has, need) = behind(p, t, division, season);
    let repair = if owes { NINE_REPAIR.saturating_sub(t.year) as u16 } else { 0 };
    let hours = need.saturating_sub(has).max(repair);
    let years = super::eligibility::school_year(p, season);
    let (line, cum) = (progress::line_after(division, season, years), t.cum as f64);
    let lift = if cum < line && p.cal.spring_ineligible {
        let hope = (p.bg.gpa + SUMMER_LIFT).min(4.0);
        let hours = t.tried as f64 * (line - cum) / (hope - line).max(0.01);
        (hours / HOURS as f64).ceil().min(9.0) as u16
    } else {
        0
    };
    (hours.div_ceil(HOURS as u16).max(lift) as u8).clamp(SUMMER_CLASSES.0, SUMMER_CLASSES.1)
}

/// The classes a man short for the fall takes this summer; none when he has
/// nothing to make up.
pub(crate) fn to_make_up(p: &Person, division: Division, season: i32) -> Option<u8> {
    makes_up(p, division, season).map(|t| repairs(p, &t, division, season))
}

/// Summer school, before fall camp: a player short only on his GPA or his
/// degree's pace takes two to four classes at his school, as many as the
/// hours and the GPA he is short need, and is cleared for the fall if they
/// get him there. A Division I player who owes next season's first games
/// for his fall term (`Term::nine`) takes what he needs for 27 hours. A man
/// who signed up on his own or gave his head coach his word to go
/// (`classes::summer`) takes a class in each session he signed up for, and
/// his days in class count. His hours and grades go on his transcript as
/// any others. Returns the players still short.
pub(crate) fn summer(w: &mut World) -> u32 {
    let season = w.year - 1;
    let seed = term_seed(w, season, TermKind::Summer);
    let sup = supports(w);
    let mine = w.programs.iter().position(|x| w.seat_program(x.id));
    let programs = &w.programs;
    let still = w
        .people
        .par_iter_mut()
        .map(|p| {
            let (Stage::College, Some(c)) = (p.stage, p.college) else { return 0 };
            let division = programs[c].division;
            let short_now = p.cal.spring_ineligible;
            let owes = p.cal.term.is_some_and(|t| t.nine > 0) && progress::nine_hour_rule(division, season);
            let signed = classes::summer_sessions(p, season);
            if !short_now && !owes && signed == 0 {
                return 0;
            }
            // The classes he signed up for, and how he went to them.
            let went = match signed {
                0 => Class::NONE,
                n => Class::of(p, season, TermKind::Summer, SESSION_DAYS * f64::from(n)),
            };
            let support = sup.get(c).map_or(0.5, |s| s[0]);
            let Some(t) = makes_up(p, division, season) else {
                if signed > 0 {
                    let g = draw(p, support_for(&sup, c, p), signed, SUMMER_OWN, seed, false, went);
                    extra(p, division, season, g, mine == Some(c));
                }
                return 0;
            };
            let classes = repairs(p, &t, division, season);
            let grades = draw(p, support, classes, SUMMER_LIFT, seed, false, went);
            let mut after = post(p, season, TermKind::Summer, grades);
            let short = verdict(p, &after, division, season, false, true);
            after.short = short;
            let age = p.row_age();
            if owes {
                let hours = after.year + after.passed;
                if hours < NINE_REPAIR {
                    p.note(format!(
                        "{hours} hours since the fall at {age}, under the {NINE_REPAIR} that win games back: he misses the first {} games of the season.",
                        after.nine
                    ));
                } else if after.nine_back {
                    after.nine = after.nine.saturating_sub(NINE_BACK);
                    p.note(format!(
                        "Summer school brought him to {hours} hours at {age}: he misses the first {} games of the season, not four.",
                        after.nine
                    ));
                } else {
                    after.nine = 0;
                    after.nine_back = true;
                    p.note(format!(
                        "Summer school brought him to {hours} hours at {age} and gave him the season's first games back, the one time the 9-hour rule allows it."
                    ));
                }
            }
            p.cal.term = Some(after);
            if short == 0 && !short_now {
                0
            } else if short == 0 {
                p.cal.spring_ineligible = false;
                p.note(format!(
                    "Summer school got him eligible for the fall at {age}: passed {} of {} hours (a {:.2} summer).",
                    after.passed, after.took, after.gpa
                ));
                0
            } else {
                p.cal.spring_ineligible = true;
                let why = reasons(p, &after, short, division, season);
                p.note(format!(
                    "Still short after summer school at {age} ({why}): academically ineligible for the fall."
                ));
                1
            }
        })
        .sum();
    crate::training::word::summer_home(w);
    still
}

/// A summer term for a man it can't make eligible or who needs nothing from
/// it: his hours and grades, and what they do to his line for the fall. A
/// bad enough summer takes a man under his GPA line as any term does; what
/// already has him out for the fall stays. A third of all college men go
/// each year, so only your own team's (`noted`) get a line in their notes;
/// everybody has it on his transcript.
fn extra(p: &mut Person, division: Division, season: i32, grades: Grades, noted: bool) {
    let mut t = post(p, season, TermKind::Summer, grades);
    let age = p.row_age();
    if noted {
        p.note(format!(
            "Went to summer school at {age}: passed {} of {} hours (a {:.2} summer).",
            t.passed, t.took, t.gpa
        ));
    }
    if !p.cal.spring_ineligible && division != Division::JUCO {
        t.short = verdict(p, &t, division, season, false, true);
        if t.short != 0 {
            p.cal.spring_ineligible = true;
            let why = reasons(p, &t, t.short, division, season);
            p.note(format!(
                "His summer classes left him short at {age} ({why}): academically ineligible for the fall."
            ));
        }
        p.cal.term = Some(t);
    }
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
    let mut room = juco_room(w, season);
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
        let go = left && key_uniform(seed, id as u64) < love.same_powf(JUCO_POW);
        let to = go.then(|| nearest_juco(w, &room, p.home_state)).flatten();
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

/// Each junior college's open places by its roster limit in `season`, and
/// none at every other program.
pub(super) fn juco_room(w: &World, season: i32) -> Vec<isize> {
    w.programs
        .iter()
        .map(|prog| {
            if prog.division == Division::JUCO && prog.plays(season) {
                super::ncaa::roster_limits(prog, season).0 as isize - prog.roster.len() as isize
            } else {
                0
            }
        })
        .collect()
}

/// The junior college nearest home with room: one in his home state first,
/// then the one whose region reaches him most.
pub(super) fn nearest_juco(w: &World, room: &[isize], home: usize) -> Option<usize> {
    (0..w.programs.len()).filter(|&j| room[j] > 0).max_by(|&a, &b| {
        let key = |j: usize| {
            let q = &w.programs[j];
            (u8::from(q.state == home), q.footprint.get(home).copied().unwrap_or(0.0))
        };
        let (ka, kb) = (key(a), key(b));
        ka.0.cmp(&kb.0).then(ka.1.same_cmp(&kb.1)).then(b.cmp(&a))
    })
}

/// The season starts: a Division I player who passed under 9 hours last
/// fall and didn't win them all back in summer school owes his team's first
/// games (`Term::nine`), as the NCAA's own rulings are owed
/// (`folk::offfield`): they go down only when his team plays. A man who
/// sits the fall for grades misses them anyway, and a man below Division I
/// owes nothing.
pub(crate) fn nine_hour_games(w: &mut World) {
    let mut owe = Vec::new();
    for p in w.people.iter_mut() {
        let Some(t) = p.cal.term.filter(|t| t.nine > 0) else { continue };
        p.cal.term = Some(Term { nine: 0, ..t });
        let Some(c) = p.college.filter(|_| p.stage == Stage::College && !p.cal.academic_sit) else { continue };
        if progress::nine_hour_rule(w.programs[c].division, w.year - 1) {
            owe.push((p.player.id, c, t.nine));
        }
    }
    let from = w.today;
    for (id, c, n) in owe {
        let why = if w.seat_program(c) {
            format!("ruled ineligible for {n} games for passing under {NINE_HOURS} hours last fall")
        } else {
            String::new()
        };
        super::folk::offfield::add(w, id, super::folk::Team::College(c), 0, n, from, why);
        w.log.nine_hour_sits += 1;
    }
}

/// The men your grades rule holds, sorted (TD13).
pub(super) fn held_ids(w: &World) -> Vec<u32> {
    let mut v: Vec<u32> = w.folk.rules.held.iter().map(|x| x.0).collect();
    v.sort_unstable();
    v
}

/// One program's academic support for one of its students (`supports`
/// for a single program, as the grade check reads it).
pub(crate) fn support_at(w: &World, c: usize, p: &Person) -> f64 {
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
pub fn term_on(d: Date) -> Option<(i32, TermKind)> {
    let y = d.year();
    if d >= Date::ymd(y, 1, 12) && d < Date::nth_weekday(y, 5, Weekday::Fri, 2) {
        return Some((y - 1, TermKind::Spring));
    }
    (d >= Date::nth_weekday(y, 8, Weekday::Mon, 4) && d < Date::nth_weekday(y, 12, Weekday::Mon, 2))
        .then_some((y, TermKind::Fall))
}

/// Summer school's session `k` in year `y`: its Monday and its last Friday.
pub fn session(y: i32, k: u8) -> (Date, Date) {
    let from = Date::nth_weekday(y, 6, Weekday::Mon, 1).add(28 * i32::from(k));
    (from, from.add(25))
}

/// The session in class on day `d`, if summer school is on.
pub fn session_on(d: Date) -> Option<u8> {
    (0..SESSIONS).find(|&k| {
        let (from, to) = session(d.year(), k);
        d >= from && d <= to
    })
}

/// The sessions of summer school still to start after day `d`: the year and
/// the first of them.
pub fn next_summer(d: Date) -> (i32, u8) {
    let y = d.year();
    (0..SESSIONS).find(|&k| session(y, k).0 > d).map_or((y + 1, 0), |k| (y, k))
}

/// The days of class in a fall or spring term (`term_on`).
pub(super) fn class_days(season: i32, kind: TermKind) -> f64 {
    let from = if kind == TermKind::Fall { Date::ymd(season, 8, 1) } else { Date::ymd(season + 1, 1, 1) };
    let on = |d: Date| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun) && term_on(d) == Some((season, kind));
    (0..160).filter(|&k| on(from.add(k))).count() as f64
}

/// How his classes stand this week (TD13's grade check): the term in
/// progress as it would land today, from his academic level as it is now
/// (tutoring lifts it), the days of class he has skipped and his school's
/// support, on the term's own draws,
/// so the professors' reports say how it is really going. The term's GPA
/// so far and the classes he is failing. None out of term.
pub fn pace(w: &World, p: &Person, held: bool) -> Option<(f64, u8)> {
    let (Stage::College, Some(c)) = (p.stage, p.college) else { return None };
    let (season, kind) = term_on(w.today)?;
    let classes = if kind == TermKind::Fall { FALL_CLASSES } else { SPRING_CLASSES };
    let went = Class::of(p, season, kind, class_days(season, kind));
    let g = draw(p, support_at(w, c, p), classes, 0.0, term_seed(w, season, kind), held, went);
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
            let division = super::eligibility::division_of(p, &w.programs);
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
                let why = reasons(p, &t, t.short, division, t.season as i32);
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
            let line = progress::line_after(division, season, years);
            if !p.cal.graduated && years >= 1 && gpa < line {
                v.push(format!("a {gpa:.2} GPA, under the {line:.1} he needs by next fall"));
            }
            if let Some(t) = t.filter(|t| t.nine > 0) {
                v.push(format!(
                    "under 9 hours in the fall term: he misses next season's first {} games unless he reaches {NINE_REPAIR} hours by the fall",
                    t.nine
                ));
            }
            if let Some(t) = t.filter(|t| t.season as i32 >= season - 1) {
                let failed = t.failed();
                if t.gpa < 2.0 || failed > 0 {
                    let mut s = format!("a {:.2} {} term", t.gpa, t.kind.name());
                    if failed > 0 {
                        let n = t.took / HOURS;
                        s.push_str(&format!(", failed {failed} of {n} classes"));
                    }
                    if let Some(g) = classes::in_term(p, t.season.into(), t.kind).filter(|g| g.share() >= CUTS_A_LOT) {
                        s.push_str(&format!(", {}", g.words()));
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
            // Ruled out by the grade checks so far this season.
            if p.cal.hs_grade_out > 0 {
                let n = p.cal.hs_grade_out;
                return Some(format!("missed {n} game{} for grades this season", if n == 1 { "" } else { "s" }));
            }
            // Past what he may miss, or short of credit from before.
            if let Some((words, _)) =
                classes::school::credit::words(w, p).into_iter().rev().find(|x| x.1 == Some(false))
            {
                return Some(crate::text::lower_first(&words));
            }
            let line = crate::training::seat::eligibility_line(crate::training::rules::Tier::High, None, 0, 0);
            let cut = classes::now(w, p)
                .filter(|g| g.days >= 10 && classes::a_lot(p, g))
                .map(|g| format!("{} this semester", g.words()));
            if p.bg.gpa < line {
                let cut = cut.map_or(String::new(), |c| format!(", {c}"));
                let gpa = p.bg.gpa;
                return Some(format!(
                    "a {gpa:.2} GPA, under the {line:.1} to play{cut}: at risk at the next grade check"
                ));
            }
            cut.map(|c| format!("{c}: his grades are paying for it"))
        }
        _ => None,
    }
}

/// The share of his days of class skipped that the academic staff calls a
/// problem.
pub const CUTS_A_LOT: f64 = 0.15;

/// One line of a player's grades for his page.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetLine {
    pub what: &'static str,
    pub words: String,
    /// Fine, a worry, or neither.
    pub ok: Option<bool>,
}

/// A player's grades as his school's academic staff would lay them out for
/// his head coach: his last term, the one he's in, his transcript against
/// the line he needs, his hours this year and toward his degree, and where
/// that leaves him. Every number is on his record already; his academic
/// level, which his terms are drawn around, never shows. Empty past school.
pub fn sheet(w: &World, p: &Person) -> Vec<SheetLine> {
    use super::folk::grades_rule;
    let mut out: Vec<SheetLine> = Vec::new();
    let mut add = |what, words: String, ok| out.push(SheetLine { what, words, ok });
    let now = grades_rule::standing(w, p, grades_rule::held(w, p.player.id));
    let count = |n: u8| if n == 1 { "1 class".to_string() } else { format!("{n} classes") };
    let so_far = |(g, failing): (f64, u8)| match failing {
        0 => (format!("A {g:.2} GPA so far"), Some(true)),
        n => (format!("A {g:.2} GPA so far, failing {}", count(n)), Some(false)),
    };
    if p.stage == Stage::HighSchool {
        if let Some((words, ok)) = now.map(so_far) {
            add("This grading period", words, ok);
        }
        if let Some(g) = classes::now(w, p) {
            let words = format!("{} this semester", crate::text::upper_first(&g.words()));
            add("Going to class", words, Some(!classes::a_lot(p, &g)));
        }
        if let Some((words, ok)) = classes::summers::line(w, p) {
            add("Summer school", words, ok);
        }
        for (words, ok) in crate::training::word::at_school(w, p.player.id) {
            add("His word to you", words, ok);
        }
        for (words, ok) in classes::school::credit::words(w, p) {
            add("Class credit", words, ok);
        }
        return out;
    }
    if p.stage != Stage::College {
        return out;
    }
    let season = academic_season(w);
    let division = super::eligibility::division_of(p, &w.programs);
    let years = super::eligibility::school_year(p, season);
    match p.cal.term {
        Some(t) => {
            let year = t.season as i32 + i32::from(t.kind != TermKind::Fall);
            let failed = match t.failed() {
                0 => String::new(),
                n => format!(", {} failed", count(n)),
            };
            let name = crate::text::upper_first(t.kind.name());
            let cut =
                classes::in_term(p, t.season.into(), t.kind).map_or(String::new(), |g| format!(", {}", g.words()));
            let words =
                format!("{name} {year}: a {:.2} GPA, {} of {} hours passed{failed}{cut}", t.gpa, t.passed, t.took);
            add("Last term", words, Some(t.failed() == 0));
        }
        None => add("Last term", "No college term finished yet".into(), None),
    }
    if let Some((words, ok)) = now.map(so_far) {
        add("This term", words, ok);
    }
    // Summer school, from the day he signs up until its grades are in.
    if let Some(n) = Some(classes::summer_sessions(p, season)).filter(|&n| n > 0)
        && p.cal.term.is_none_or(|t| (i32::from(t.season), t.kind) != (season, TermKind::Summer))
        && let Some(g) = p.cal.going
    {
        let mut words =
            format!("Signed up for {} ({} hours), {}; {} so far", count(n), n * HOURS, g.why.words(), g.words());
        if let Some(takes) = crate::training::study::words(w, p) {
            words += &format!(". It takes {takes}, some of it from his own football");
        }
        add("Summer school", words, Some(g.share() < CUTS_A_LOT));
    }
    if let Some(g) = classes::now(w, p) {
        let ok = Some(!classes::a_lot(p, &g));
        add("Going to class", format!("{} this term", crate::text::upper_first(&g.words())), ok);
    }
    for (words, ok) in crate::training::word::at_school(w, p.player.id) {
        add("His word to you", words, ok);
    }
    if p.cal.graduated {
        add("Degree", "He has his degree: only the term's hours count now".into(), Some(true));
    } else if let Some(t) = p.cal.term {
        let line = progress::line_after(division, season, years);
        let words = if years >= 1 && line > 0.0 {
            format!("A {:.2} GPA; he needs {line:.1} by next fall", t.cum)
        } else {
            format!("A {:.2} GPA", t.cum)
        };
        add("Transcript", words, Some(years < 1 || t.cum as f64 >= line));
    }
    let ask = progress::hours(division, season);
    if let Some(t) = p.cal.term {
        if t.season as i32 == season && ask.year > 0 {
            // Short only once the year's two terms are in.
            let ok = if t.year >= ask.year { Some(true) } else { (t.kind != TermKind::Fall).then_some(false) };
            let words = format!("{} of the {} hours he has to pass over the fall and spring", t.year, ask.year);
            add("This year", words, ok);
        }
        let on_record = (years - t.first as i32 + 1).max(0) as u16;
        let need = ask.pace * on_record;
        if need > 0 && !p.cal.graduated {
            // After a fall term the spring is still to come: no worry while
            // another load like it gets him there.
            let spring = if t.kind == TermKind::Fall { t.took.max(12) as u16 } else { 0 };
            let ok = if t.total >= need { Some(true) } else { (t.total + spring < need).then_some(false) };
            add("Toward his degree", format!("{} hours; he needs {need} by next fall", t.total), ok);
        } else if !p.cal.graduated {
            add("Toward his degree", format!("{} hours", t.total), None);
        }
        if t.sits > 0 {
            add(
                "Ruled out before",
                "Once for grades here: a second time ends his time at his school".into(),
                Some(false),
            );
        }
    }
    match report_line(w, p) {
        Some(x) => add("Where it leaves him", crate::text::upper_first(&x), Some(false)),
        None => add("Where it leaves him", "Nothing stands against him".into(), Some(true)),
    }
    out
}
