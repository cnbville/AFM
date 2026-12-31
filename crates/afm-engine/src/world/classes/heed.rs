//! What gets a man to class: his head coach's class rule and what was said
//! or done the last time he was caught (`classes`). Before, both only
//! changed how likely he was to be written up; the days he went were rolled
//! from his makeup, his mood and home alone, so no rule and no warning ever
//! got anybody back to class.
//!
//! - **How he takes it is the man and the bond** (`listens`): a coachable
//!   man goes because he was told to, a big ego or a hot head less so, and
//!   everybody more for a head coach he trusts and is close to. A coach he
//!   has stopped listening to can write any rule he likes.
//! - **The rule** (`rule`): class checkers and morning running keep men in
//!   class every week, more the stricter the book. It is read against the
//!   typical program's (`TYPICAL_CLASS`), which the usual share of days
//!   already has in it (`USUAL`), so no team gets anything for doing what
//!   everybody does. Students required to be there came to 36 points in a
//!   hundred more of their classes (Dobkin, Gil and Marion 2010), and where
//!   nobody asks, absences double over a term (Marburger 2006); a strict
//!   rule leaves a typical man with half the skipped days of no rule.
//! - **A warning or a punishment** (`Told`, `after`): it works most in the
//!   first weeks and wears off. A talk is words: the second one with nothing
//!   behind it is worth half the first. Running costs him something, and
//!   sitting costs a man who plays more than one who doesn't. A punishment
//!   he finds unfair costs his trust (`rules::carry_out`), and with it how
//!   much he listens.
//! - **His word that he'll go** (`training::word::schoolward`): worth as much
//!   as he lives up to it. Being told and saying yes are one conversation
//!   with himself, so the stronger of the two counts, never both.
//! - **Not on a man with trouble at home**: what home takes stays as it is.
//!
//! Every college and high school team's men follow the same rule: yours your
//! book, every other team's its head coach's (`rules::ai_book`), read
//! against the typical program at its own level (`Usual`). What a high
//! schooler was told is kept with the world's people (`Folk::school_told`),
//! not on a million boys. Every size is Claude's, proposed, not confirmed.

use crate::calendar::Date;
use crate::player::{PlayingTime, Trait};
use crate::rng::clamp;
use crate::same::Same;
use crate::world::coach::Employer;
use crate::world::folk::rules::{self, RuleKind};
use crate::world::folk::{self, Team};
use crate::world::{Person, Stage, World};

/// How much a step of the rule moves a man who listens to every word, on a
/// log scale.
const RULE: f64 = 0.46;
/// What the rule and the bond are read against at a level, over the men on
/// every roster (seed 641, `grades_check`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Usual {
    /// How strict the typical program is on class and on study hall (0 off
    /// to 3 strict).
    pub class: f64,
    pub hall: f64,
    /// A man's trust in his head coach and his closeness to him, on average.
    pub trust: f64,
    pub close: f64,
}

pub const COLLEGE: Usual = Usual { class: 2.5, hall: 2.2, trust: 0.58, close: 0.13 };
/// High school coaches are looser, and no bond is kept between a boy and a
/// coach who isn't you (seed 641, `grades_check`, as college's above).
pub const HIGH: Usual = Usual { class: 1.6, hall: 0.6, trust: 0.61, close: 0.0 };

impl Usual {
    pub fn of(p: &Person) -> Usual {
        if p.stage == Stage::HighSchool { HIGH } else { COLLEGE }
    }
}

/// How a usual man listens, and what moves it.
const LISTENS: f64 = 0.5;
const COACHABLE: f64 = 0.12;
const EGO: f64 = 0.06;
const TEMPER: f64 = 0.04;
const TRUST: f64 = 0.5;
const CLOSE: f64 = 0.4;
/// What an answer is worth the day it lands to a man who listens to every
/// word, by how hard it was (`rules::Response::severity`): a talk, running,
/// the start, a game, more. A warning leaves a usual man with 0.6 of his
/// skipped days, as it leaves his other rule breaks (`rules::risk`).
const ANSWER: [f64; 5] = [1.0, 1.3, 1.6, 2.0, 2.4];
/// Days until it has worn off: a talk's, and more for each step up.
const LASTS: f64 = 60.0;
const LASTS_STEP: f64 = 20.0;
/// What sitting is to a man who plays, one who plays some, and one who
/// doesn't, whatever he thinks of his coach.
const SITS: [f64; 3] = [0.4, 0.25, 0.1];
/// Talks count as the same one within a week, and are forgotten in a year.
const SAME: i32 = 7;
pub const YEAR: i32 = 365;

/// The last answer he got for skipping class or study hall, or lifts
/// (`training::attend::rule`).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Told {
    pub on: Date,
    /// The coach it came from: gone, or the man at another school, it is
    /// nothing to him any more.
    pub by: u32,
    /// How hard it was, 0 a talk (`rules::Response::severity`).
    pub hard: u8,
    /// Talks before it that nothing followed.
    pub words: u8,
    /// Days of class on his term's record then, and how many he had skipped
    /// (0 for lifts).
    pub days: u8,
    pub missed: u8,
}

/// What a program does about class: its rule's strictness and study hall's,
/// and its head coach.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Firm {
    pub class: u8,
    pub hall: u8,
    pub coach: Option<usize>,
}

impl Firm {
    pub fn at(w: &World, t: Team) -> Firm {
        let (b, coach) = rules::book_of(w, t);
        Firm { class: b.strict(RuleKind::Class), hall: b.strict(RuleKind::StudyHall), coach }
    }

    /// Every college program's.
    pub fn all(w: &World) -> Vec<Firm> {
        (0..w.programs.len()).map(|c| Firm::at(w, Team::College(c))).collect()
    }

    /// Every high school's.
    pub fn schools(w: &World) -> Vec<Firm> {
        use rayon::prelude::*;
        (0..w.high_schools.len()).into_par_iter().map(|h| Firm::at(w, Team::High(h))).collect()
    }
}

/// How much he listens to a coach, 0-1: himself, and himself with the bond
/// between them.
pub fn listens(w: &World, p: &Person, coach: Option<usize>) -> (f64, f64) {
    let usual = Usual::of(p);
    listens_as(w, p, coach, (usual.trust, usual.close))
}

/// The same against a given usual bond: men's average trust in their head
/// coach and closeness to him.
pub fn listens_as(w: &World, p: &Person, coach: Option<usize>, usual: (f64, f64)) -> (f64, f64) {
    let per = &p.player.personality;
    let z = |t: Trait| per.traits.z(t);
    let own = LISTENS + COACHABLE * clamp((per.coachability - 10.0) / 3.5, -3.0, 3.0)
        - EGO * z(Trait::Ego)
        - TEMPER * z(Trait::Temper);
    let trust = if coach.is_some_and(|c| p.trust_in == c as u32) { f64::from(p.trust) } else { usual.0 };
    let close = f64::from(folk::bonds::close(w, p.player.id, coach));
    let bond = TRUST * (trust - usual.0) + CLOSE * (close - usual.1);
    let least = |x: f64| clamp(x, 0.05, 1.0);
    (least(own), least(own + bond))
}

/// What the rule does to how often he skips, on a log scale: 0 for a usual
/// bond under the typical program's rule.
pub fn rule((own, now): (f64, f64), strict: u8, typical: f64) -> f64 {
    RULE * (typical * own - f64::from(strict) * now)
}

/// What an answer still does on day `d`, on a log scale (0 or less).
pub(crate) fn after(p: &Person, listens: f64, t: &Told, d: Date) -> f64 {
    let hard = usize::from(t.hard).min(ANSWER.len() - 1);
    let gone = f64::from(t.on.days_to(d).max(0)) / (LASTS + LASTS_STEP * hard as f64);
    let sits = match p.last_role {
        _ if hard < 2 => 0.0,
        Some(PlayingTime::Starter) => SITS[0],
        Some(PlayingTime::Rotation) => SITS[1],
        _ => SITS[2],
    };
    let takes = listens + (1.0 - listens) * sits;
    let worn = if hard == 0 { 0.5f64.same_powi(i32::from(t.words.min(8))) } else { 1.0 };
    -ANSWER[hard] * takes * worn * (1.0 - gone).max(0.0)
}

/// Whether what he was told still comes from his own school's staff.
pub(super) fn stands(w: &World, p: &Person, t: &Told) -> bool {
    let at = w.coaches.get(t.by as usize).and_then(|c| c.job).map(|j| j.employer);
    let his = match p.stage {
        Stage::HighSchool => Some(Employer::HighSchool(p.hs)),
        _ => p.college.map(Employer::College),
    };
    his.is_some() && at == his
}

/// What his coaches do to how often he skips class and study hall in the
/// week from `d`, on a log scale.
pub(super) fn pull(w: &World, firm: &[Firm], p: &Person, d: Date) -> (f64, f64) {
    let (Stage::College, Some(f)) = (p.stage, p.college.and_then(|c| firm.get(c))) else { return (0.0, 0.0) };
    pulled(w, *f, p, p.cal.going.and_then(|g| g.told), d)
}

/// The same for a high schooler, by his school's place.
pub(super) fn school_pull(w: &World, firm: &[Firm], p: &Person, d: Date) -> (f64, f64) {
    let (Stage::HighSchool, Some(f)) = (p.stage, firm.get(p.hs)) else { return (0.0, 0.0) };
    pulled(w, *f, p, w.folk.school_told.get(&p.player.id).copied(), d)
}

fn pulled(w: &World, f: Firm, p: &Person, told: Option<Told>, d: Date) -> (f64, f64) {
    let usual = Usual::of(p);
    let ear = listens(w, p, f.coach);
    let said = told.filter(|t| stands(w, p, t)).map_or(0.0, |t| {
        let to = if f.coach == Some(t.by as usize) { ear.1 } else { listens(w, p, Some(t.by as usize)).1 };
        after(p, to, &t, d)
    });
    let word = crate::training::word::schoolward(w, p, d);
    (rule(ear, f.class, usual.class) + said.min(word.0), rule(ear, f.hall, usual.hall) + said.min(word.1))
}

/// A student is told off or punished for skipping class or study hall
/// by coach `by`: `hard` as `rules::Response::severity` counts it. A talk
/// never takes the edge off a harder answer still working on him.
pub(crate) fn told(w: &mut World, id: u32, hard: u8, by: usize) {
    let d = w.today;
    let student = |i: &usize| matches!(w.people[*i].stage, Stage::College | Stage::HighSchool);
    let Some(i) = folk::person(w, id).filter(student) else { return };
    let p = &w.people[i];
    let school = p.stage == Stage::HighSchool;
    let last = if school { w.folk.school_told.get(&id).copied() } else { p.cal.going.and_then(|g| g.told) };
    let old = last.filter(|t| stands(w, p, t));
    let (days, missed) = super::of(p).map_or((0, 0), |g| (g.days, g.missed));
    let Some(new) = answered(p, listens(w, p, Some(by)).1, old, hard, by, d) else { return };
    let new = Told { days, missed, ..new };
    if school {
        w.folk.school_told.insert(id, new);
    } else {
        w.people[i].cal.going.get_or_insert_default().told = Some(new);
    }
}

/// What an answer from coach `by` leaves him with on day `d`, after the
/// last one `old`. None when the harder one still works on him more.
pub(crate) fn answered(p: &Person, ear: f64, old: Option<Told>, hard: u8, by: usize, d: Date) -> Option<Told> {
    let old = old.filter(|t| t.on.days_to(d) < YEAR);
    let words = match old {
        Some(t) if hard == 0 && t.hard == 0 => t.words.saturating_add(u8::from(t.on.days_to(d) >= SAME)),
        _ => 0,
    };
    let new = Told { on: d, by: by as u32, hard, words, days: 0, missed: 0 };
    let kept = old.is_some_and(|t| t.hard > hard && after(p, ear, &t, d) < after(p, ear, &new, d));
    (!kept).then_some(new)
}

/// The coach whose word a ruling at your seat is: your head coach when you
/// are an assistant, else you.
pub(crate) fn ruler(w: &World) -> Option<usize> {
    w.your_boss().or(w.career.as_ref().map(|k| k.coach))
}
