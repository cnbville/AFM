//! High school summer school. Before, only colleges had one: a high school
//! player who told his coach yes went nowhere, a recruit's yes was never
//! kept, and a signee a course short took it on paper, the same day, always.
//!
//! - **Two sessions of three weeks**, about four hours a day, on his own
//!   state's calendar (`session`): a semester course is 60 hours of class.
//!   One course a session.
//! - **What he takes** (`pick`): the core class he failed (his state's
//!   August grade check reads the same spring, `hs_year::failed_spring`),
//!   then a class he lost credit for by missing it (`school::credit`), then
//!   a low mark he can raise, then a course he'd have in the fall. The
//!   better grade counts, as the NCAA and most schools read a repeat, and it
//!   moves his GPA by one course among all he has done.
//! - **Whether he signs up and goes is the boy** (`training::word`, and
//!   `chance` on the same attendance record). More than two days missed and
//!   there is no credit (`MAY_MISS`: the usual summer school rule).
//! - **What a pass is worth in the fall**: where his state counts summer
//!   school (`counts`), it clears last spring's failed class.
//! - **After graduation** (`Hold`): the NCAA takes one more core course in
//!   Division I, and any number in Division II, finished before he enrolls.
//!   A signee who needs it stays home for the session and comes to campus
//!   the Monday after, certified on what he really did (`qualify`). The
//!   same for every school's signees.
//!
//! About 77% of the boys who failed a class and made it up face to face in
//! a three-week summer got the credit back (Heppen and others 2017, 1,224
//! ninth graders in Chicago). The sizes are Claude's, proposed, not
//! confirmed.

use std::collections::{BTreeMap, HashMap};

use super::school::{self, YEARS};
use super::{Class, Going, SKIPS, STOPPED, WEEK, chance, heed};
use crate::calendar::{Date, Weekday, anchors, date_text};
use crate::rng::clamp;
use crate::same::Same;
use crate::training::word;
use crate::world::grades::{self, CLASS_SPREAD, FAIL_UNDER, SAVE, SUMMER_LIFT, TERM_SWING, TermKind};
use crate::world::season::{key_normal, key_uniform};
use crate::world::{Person, Stage, World, hs_year, qualify, recruiting};

pub const SESSIONS: u8 = 2;
/// Three weeks of class.
const DAYS: i32 = 21;
/// Days missed and still a credit.
pub const MAY_MISS: u8 = 2;
/// Core semester courses a year: English, math, science, social studies,
/// twice.
const A_YEAR: u8 = 8;
/// A mark under this (a C plus) is worth taking again.
const RAISE: f64 = 2.5;
/// How far over the middle of his level and his old mark a class goes the
/// second time.
const AGAIN: f64 = 0.1;
/// How far under it one he failed goes: the hardest one he has.
const HARD: f64 = 0.15;
/// The same for a course he takes early.
const EARLY: f64 = 0.3;
/// The most a failed class was worth, for the second time round.
const FAILED: f64 = 0.8;

/// A state's session `k` in the summer of `y`: its Monday and its last
/// Friday. The first starts five days or more after the last day of school.
fn session_in(code: Option<&str>, y: i32, k: u8) -> (Date, Date) {
    let from = anchors::hs_year_end(code, y).add(5).on_or_after(Weekday::Mon).add(DAYS * i32::from(k));
    (from, from.add(DAYS - 3))
}

fn code<'a>(w: &'a World, p: &Person) -> Option<&'a str> {
    school::code(w, p.hs)
}

/// Summer school's session `k` in year `y` at his school: a high school's,
/// or a college's (`grades::session`).
pub fn session(w: &World, p: &Person, y: i32, k: u8) -> (Date, Date) {
    match p.stage {
        Stage::HighSchool => session_in(code(w, p), y, k),
        _ => grades::session(y, k),
    }
}

/// The session in class there on day `d`.
pub fn session_on(w: &World, p: &Person, d: Date) -> Option<u8> {
    (0..SESSIONS).find(|&k| {
        let (from, to) = session(w, p, d.year(), k);
        (from..=to).contains(&d)
    })
}

/// The sessions there still to start after day `d`: the year and the first
/// of them.
pub fn next(w: &World, p: &Person, d: Date) -> (i32, u8) {
    let y = d.year();
    (0..SESSIONS).find(|&k| session(w, p, y, k).0 > d).map_or((y + 1, 0), |k| (y, k))
}

/// How many of a summer's sessions he can go to: a senior's one course after
/// he graduates, or both.
pub fn sessions_for(p: &Person, y: i32) -> u8 {
    if p.stage == Stage::HighSchool && p.class_of <= y { 1 } else { SESSIONS }
}

/// Independence Day, or the weekday it is kept on.
fn holiday(d: Date) -> bool {
    let (_, m, day) = d.parts();
    m == 7 && (day == 4 || day == 3 && d.weekday() == Weekday::Fri || day == 5 && d.weekday() == Weekday::Mon)
}

/// The summer courses his state's fall grade check counts: none in Iowa and
/// Ohio, one in Missouri, two in Georgia and Alabama and as many elsewhere
/// (each association's handbook where it could be read; the rest assumed).
pub(crate) fn counts(code: &str) -> u8 {
    match code {
        "IA" | "OH" => 0,
        "MO" => 1,
        _ => 2,
    }
}

/// What a course is to him.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum What {
    /// A class he failed, by its place among his semester courses.
    Failed(u8),
    /// One he passed with a low mark.
    Raise(u8),
    /// One he lost credit for by missing too much of it.
    Lost,
    /// One he'd have taken in the fall.
    New,
    /// The core course a signee still needs.
    Core,
}

/// A course in one session of this summer.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Course {
    pub session: u8,
    pub what: What,
    /// What it was worth before, in grade points (0 for a class he failed).
    pub old: f32,
    /// How it ended: his mark, 0 for no credit.
    pub mark: Option<f32>,
    /// Days of it he missed.
    pub missed: u8,
    /// His GPA before it and after.
    pub gpa: (f32, f32),
}

impl Course {
    pub fn passed(&self) -> bool {
        self.mark.is_some_and(|m| m > 0.0)
    }

    /// The class in words: "the math class he failed as a sophomore".
    pub fn words(&self) -> String {
        let of = |k: u8| {
            let subject = ["English", "math", "science", "social studies"][usize::from(k % 4)];
            let year = ["freshman", "sophomore", "junior", "senior"][usize::from(k / A_YEAR).min(3)];
            (subject, year)
        };
        match self.what {
            What::Failed(k) => format!("the {} class he failed as a {}", of(k).0, of(k).1),
            What::Raise(k) => format!("a {} class he had a {} in as a {}", of(k).0, letter(self.old), of(k).1),
            What::Lost => "a class he lost credit for".into(),
            What::New => "a class he'd have in the fall".into(),
            What::Core => "the core course he still needs".into(),
        }
    }

    /// How it went, after his name.
    fn result(&self) -> String {
        let days = if self.missed == 1 { "1 day".to_string() } else { format!("{} days", self.missed) };
        match self.mark {
            Some(m) if m > 0.0 => {
                let (n, l) = (if m >= 3.5 { "an" } else { "a" }, letter(m));
                format!("passed {} with {n} {l}", self.words())
            }
            Some(_) if self.missed > MAY_MISS => format!("missed {days} of {} and got no credit", self.words()),
            Some(_) => format!("failed {}", self.words()),
            None => format!("is in {}", self.words()),
        }
    }
}

/// A mark as a letter.
fn letter(m: f32) -> &'static str {
    const STEPS: [(f32, &str); 10] = [
        (3.85, "A"),
        (3.5, "A-"),
        (3.15, "B+"),
        (2.85, "B"),
        (2.5, "B-"),
        (2.15, "C+"),
        (1.85, "C"),
        (1.5, "C-"),
        (1.15, "D+"),
        (0.95, "D"),
    ];
    STEPS.iter().find(|x| m >= x.0).map_or("F", |x| x.1)
}

/// A signee who has graduated and still needs a course.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hold {
    /// His transcript the day he graduated (`qualify::Before`).
    pub(crate) before: qualify::Before,
    /// The most courses his level still takes from him.
    pub(crate) needs: u8,
    /// The day he is done, passed or not, once that's known.
    pub back: Option<Date>,
}

/// A boy's summer school, kept only for those who went or have to.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Summer {
    /// The core classes he has taken again and passed, a bit each.
    again: u32,
    year: i16,
    /// This summer's.
    pub courses: Vec<Course>,
    pub hold: Option<Hold>,
}

pub type Summers = BTreeMap<u32, Summer>;

/// His courses in the summer of `y`.
pub fn courses(w: &World, id: u32, y: i32) -> &[Course] {
    w.folk.school_summers.get(&id).filter(|s| i32::from(s.year) == y).map_or(&[], |s| &s.courses)
}

fn entry(w: &mut World, id: u32, y: i32) -> &mut Summer {
    let s = w.folk.school_summers.entry(id).or_default();
    if i32::from(s.year) != y {
        s.year = y as i16;
        s.courses.clear();
    }
    s
}

/// The boys whose summer school is played out day by day, by id in order:
/// nothing else says what this summer did for their grades.
pub(crate) fn seen(w: &World) -> Vec<u32> {
    let y = w.today.year();
    let went = w.folk.school_summers.iter().filter(|x| i32::from(x.1.year) == y && !x.1.courses.is_empty());
    let mut ids: Vec<u32> = went.map(|x| *x.0).chain(word::summer_ids(w)).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Whether the classes he passed this summer make up what he failed last
/// spring, as his state reads it.
pub(crate) fn cleared(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    let passed = courses(w, p.player.id, w.today.year()).iter().filter(|c| c.passed()).count() as u8;
    let may = code(w, p).map_or(2, counts);
    passed > 0 && passed.min(may) >= hs_year::failed_spring(w, i, w.today.year())
}

/// His mark in core semester course `k`: around his GPA, as his terms swing.
/// A failing one may have been pulled up to a D.
fn mark(w: &World, p: &Person, k: u8) -> f64 {
    let (seed, id) = (w.options.seed as u64 ^ 0x5C4_01A5 << 24, u64::from(p.player.id));
    let term = TERM_SWING * key_normal(seed ^ u64::from(k / 4) << 8 ^ 0x7E, id);
    let m = clamp(p.bg.gpa + term + CLASS_SPREAD * key_normal(seed ^ u64::from(k) << 16, id), 0.0, 4.0);
    let saved = m < FAIL_UNDER && key_uniform(seed ^ u64::from(k) << 16 ^ 0x5A, id) < SAVE * support(p);
    if saved { 1.0 } else { m }
}

/// How well his school looks after him in class, 0 to 1.
fn support(p: &Person) -> f64 {
    clamp(0.2 + 0.6 * p.bg.school_resources, 0.0, 1.0)
}

/// Semester courses behind him in the summer of `y`.
fn done(p: &Person, y: i32) -> u8 {
    A_YEAR * (school::year(p, y - 1) as u8 + 1)
}

/// The course he takes next in the summer of `y`.
pub(crate) fn pick(w: &World, i: usize, y: i32) -> (What, f64) {
    let p = &w.people[i];
    let id = p.player.id;
    let again = w.folk.school_summers.get(&id).map_or(0, |s| s.again);
    let n = done(p, y);
    let lowest = |from: u8| {
        let open = (from..n).filter(|&k| again & 1 << k == 0).map(|k| (k, mark(w, p, k)));
        open.min_by(|a, b| a.1.same_cmp(&b.1).then(a.0.cmp(&b.0)))
    };
    let passed = courses(w, id, y).iter().filter(|c| c.passed()).count() as u8;
    if hs_year::failed_spring(w, i, y) > passed
        && let Some((k, _)) = lowest(n - 4)
    {
        return (What::Failed(k), 0.0);
    }
    if school::credit::owed(w, id).is_some() {
        return (What::Lost, 0.0);
    }
    match lowest(0) {
        Some((k, m)) if m < FAIL_UNDER => (What::Failed(k), 0.0),
        Some((k, m)) if m < RAISE => (What::Raise(k), m),
        _ => (What::New, 0.0),
    }
}

/// The course he'd take, in words, for the day he gives his word.
pub(crate) fn plan(w: &World, i: usize, y: i32) -> String {
    let p = &w.people[i];
    let (what, old) = if p.class_of <= y { (What::Core, 0.0) } else { pick(w, i, y) };
    if what == What::Core {
        return "the one core course the NCAA takes after he graduates".into();
    }
    Course { session: 0, what, old: old as f32, mark: None, missed: 0, gpa: (0.0, 0.0) }.words()
}

fn seed(w: &World, y: i32, k: u8) -> u64 {
    grades::term_seed(w, y - 1, TermKind::Summer) ^ (u64::from(k) + 1) << 44
}

/// A session is over: his mark in it, and his GPA. More than `MAY_MISS`
/// days missed and there is none.
fn grade(w: &mut World, i: usize, y: i32, c: Course) -> Course {
    let p = &w.people[i];
    let g = p.cal.going.unwrap_or_default();
    let missed = c.missed;
    let days = f64::from(g.days.max(1));
    let held = c.what == What::Core;
    let help = if held { 0.3 + 0.7 * recruiting::pursued(&w.programs, p) } else { support(p) };
    let level = p.bg.gpa;
    let lift = match c.what {
        What::Core => SUMMER_LIFT,
        What::New | What::Lost => EARLY,
        What::Failed(k) => (mark(w, p, k).min(FAILED) - level) / 2.0 - HARD,
        What::Raise(_) => (f64::from(c.old) - level) / 2.0 + AGAIN,
    };
    let went = Class::of(p, y - 1, TermKind::Summer, days);
    let drawn = grades::draw(p, help, 1, lift, seed(w, y, c.session), held, went);
    let new = if missed > MAY_MISS || drawn.passed == 0 { 0.0 } else { drawn.gpa };
    let n = f64::from(done(p, y));
    let p = &mut w.people[i];
    match c.what {
        // The class itself is on his transcript already: he is after the
        // credit.
        What::Core | What::Lost => {}
        // One he walked away from never goes on his transcript.
        What::New if missed > MAY_MISS => {}
        What::New => p.bg.gpa = (level * n + new) / (n + 1.0),
        What::Failed(_) | What::Raise(_) => {
            p.bg.gpa = clamp(level + (new - f64::from(c.old)).max(0.0) / n, 0.0, 4.0);
        }
    }
    Course { mark: Some(new as f32), gpa: (level as f32, p.bg.gpa as f32), ..c }
}

/// The sessions that ended before Monday `d`: their marks, and what they
/// decide for a signee.
fn over(w: &mut World, d: Date) {
    let y = d.year();
    let ids: Vec<u32> = w.folk.school_summers.keys().copied().collect();
    for id in ids {
        let Some(i) = w.person_at(id).filter(|&i| w.people[i].stage == Stage::HighSchool) else {
            w.folk.school_summers.remove(&id);
            continue;
        };
        if i32::from(w.folk.school_summers[&id].year) != y {
            continue;
        }
        let open = |c: &Course| c.mark.is_none() && session(w, &w.people[i], y, c.session).1 < d;
        let Some(at) = w.folk.school_summers[&id].courses.iter().position(open) else { continue };
        let c = grade(w, i, y, w.folk.school_summers[&id].courses[at]);
        let last = sits_out_after(w, i, y, c.session);
        let s = w.folk.school_summers.get_mut(&id).unwrap();
        s.courses[at] = c;
        if let (true, What::Failed(k) | What::Raise(k)) = (c.passed(), c.what) {
            s.again |= 1 << k;
        }
        let regained = c.passed() && c.what == What::Lost;
        if let Some(h) = s.hold.as_mut() {
            let got = s.courses.iter().filter(|c| c.passed()).count() as u8;
            if last || got >= h.needs {
                h.back = Some(d);
            }
        }
        if regained {
            school::credit::regain(w, id);
        }
    }
}

/// Whether session `k` is the last a signee can finish: Division I takes one
/// course, and fall camp waits for nobody.
fn sits_out_after(w: &World, i: usize, y: i32, k: u8) -> bool {
    let p = &w.people[i];
    let two = p.cal.signed.is_some_and(|s| w.programs[s.program].division == crate::world::data::Division::D2);
    !two || k + 1 >= SESSIONS || session(w, p, y, k + 1).1 > Date::ymd(y, 7, 31)
}

/// Monday: the marks of the sessions behind him, then every boy in class for
/// the week ahead. The boys who gave their coach their word, and the signees
/// who need a course to enroll.
pub(super) fn week(w: &mut World, d: Date, homes: &HashMap<u32, f64>) {
    let y = d.year();
    if !(5..=8).contains(&d.month()) {
        return;
    }
    over(w, d);
    word::school_summer_home(w);
    // A signee whose session starts today, before he'd have come to campus.
    let due: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool
                && p.cal.signed.is_some_and(|s| !s.early_enrollee)
                && session(w, p, y, 0).0 == d
                && hs_year::school_out(w, p)
        })
        .collect();
    qualify::hold(w, &due);
    let mut men = word::summer_boys(w, d);
    let mut held: Vec<usize> = Vec::new();
    for (&id, s) in w.folk.school_summers.iter().filter(|x| x.1.hold.is_some_and(|h| h.back.is_none())) {
        held.extend(w.person_at(id).filter(|_| i32::from(s.year) == y));
    }
    held.retain(|&i| session_on(w, &w.people[i], d).is_some());
    // A signee with nothing to make up has no class to take.
    men.retain(|&i| w.people[i].class_of > y || held.contains(&i));
    men.extend(held.iter().filter(|i| !men.contains(i)).copied().collect::<Vec<_>>());
    if men.is_empty() {
        return;
    }
    let firm = heed::Firm::schools(w);
    for i in men {
        let Some(k) = session_on(w, &w.people[i], d) else { continue };
        attend(w, i, k, d, &firm, homes, held.contains(&i));
    }
}

/// One boy's week of session `k`.
fn attend(w: &mut World, i: usize, k: u8, d: Date, firm: &[heed::Firm], homes: &HashMap<u32, f64>, held: bool) {
    let (y, p) = (d.year(), &w.people[i]);
    let id = p.player.id;
    let season = y - 1;
    let last = p.cal.going.filter(|g| i32::from(g.season) == season && g.kind == TermKind::Summer);
    let mut g = last.unwrap_or(Going { season: season as i16, kind: TermKind::Summer, ..Going::default() });
    if g.monday == d {
        return;
    }
    if d == session(w, p, y, k).0 {
        // Each session is a class of its own, with its own days.
        (g.days, g.missed, g.over) = (0, 0, 0.0);
        let goes = if held { signee_goes(w, i, d) } else { word::signs_up(w, i, d) };
        if goes {
            g.sessions |= 1 << k;
            let (what, old) = if held { (What::Core, 0.0) } else { pick(w, i, y) };
            let gpa = p.bg.gpa as f32;
            let new = Course { session: k, what, old: old as f32, mark: None, missed: 0, gpa: (gpa, gpa) };
            entry(w, id, y).courses.push(new);
        } else if held && let Some(h) = entry(w, id, y).hold.as_mut() {
            h.back = Some(d);
        }
    }
    let before = if g.monday.days_to(d) == 7 { g.class[0] } else { 0 };
    (g.monday, g.class, g.hall) = (d, [0, before], [0, 0]);
    if g.sessions & 1 << k != 0 {
        let p = &w.people[i];
        g.pull = heed::school_pull(w, firm, p, d).0 as f32;
        w.people[i].cal.going = Some(g);
        let p = &w.people[i];
        let seed = seed(w, y, k);
        let usual = YEARS[school::year(p, season)] * super::makeup(p);
        let home = homes.get(&id).copied().unwrap_or(0.0);
        let mut ch = chance(p, usual, home, held, f64::from(g.pull), seed);
        if grades::lost(p, support(p), held, seed) {
            ch.now = STOPPED;
        }
        let week = (d.0 as u64 & 0xFFFF) << 8;
        let on: Vec<u8> = (0..WEEK).filter(|&x| !holiday(d.add(x.into()))).collect();
        for &x in &on {
            if key_uniform(seed ^ week << 16 ^ u64::from(x) ^ SKIPS, u64::from(id)) < ch.now {
                g.class[0] |= 1 << x;
            }
        }
        let missed = g.class[0].count_ones() as u8;
        g.days += on.len() as u8;
        g.missed += missed;
        g.over += (f64::from(missed) - on.len() as f64 * ch.usual) as f32;
        let mine = entry(w, id, y).courses.iter_mut().find(|c| c.session == k);
        if let Some(c) = mine {
            c.missed = g.missed;
        }
    }
    w.people[i].cal.going = Some(g);
}

/// Whether a signee signs up for the course his place in college hangs on:
/// nearly every one does, a hard worker more surely, one half the country
/// wanted with a staff on the phone about it. His word to you is another
/// try.
fn signee_goes(w: &World, i: usize, d: Date) -> bool {
    let p = &w.people[i];
    let own = 0.015 * (p.player.personality.work_ethic - 10.0);
    let goes = clamp(0.88 + 0.08 * recruiting::pursued(&w.programs, p) + own, 0.6, 0.99);
    let key = w.options.seed as u64 ^ (d.0 as u64) << 20 ^ 0x51_6E7;
    key_uniform(key, u64::from(p.player.id)) < goes || word::signs_up(w, i, d)
}

/// A signee who still needs a course and isn't done with it.
pub(crate) fn held(w: &World, p: &Person) -> Option<Hold> {
    let s = w.folk.school_summers.get(&p.player.id)?;
    s.hold.filter(|_| p.stage == Stage::HighSchool && i32::from(s.year) == w.today.year())
}

/// The day he comes to campus with his course behind him.
pub(crate) fn home_until(w: &World, p: &Person) -> Option<Date> {
    let h = held(w, p)?;
    let y = w.today.year();
    let k = session_on(w, p, w.today).unwrap_or(next(w, p, w.today.add(-1)).1);
    h.back.or(Some(session(w, p, y, k).1.add(3)))
}

/// The marks of the core courses he passed this summer.
pub(crate) fn marks(w: &World, p: &Person) -> Vec<f64> {
    let mine = courses(w, p.player.id, w.today.year()).iter();
    mine.filter(|c| c.passed()).filter_map(|c| c.mark).map(f64::from).collect()
}

/// Whether he is still at it today: he can't enroll yet.
pub fn waiting(w: &World, p: &Person) -> bool {
    held(w, p).is_some_and(|h| h.back.is_none_or(|d| d > w.today))
}

/// Puts a signee in summer school at home for the core courses he needs.
pub(crate) fn hold(w: &mut World, i: usize, before: qualify::Before, needs: u8) {
    let (id, y) = (w.people[i].player.id, w.today.year());
    entry(w, id, y).hold = Some(Hold { before, needs, back: None });
}

/// Whether a session is still to come for him that ends before fall camp.
pub(crate) fn in_time(w: &World, p: &Person) -> bool {
    let y = w.today.year();
    let (from, to) = session(w, p, y, 0);
    from >= w.today && to <= Date::ymd(y, 7, 31)
}

/// Whether a signee's course ended today.
pub(crate) fn back_on(w: &World, d: Date) -> bool {
    w.folk.school_summers.values().any(|s| s.hold.is_some_and(|h| h.back == Some(d)))
}

/// What this summer did, for your staff's note when his word is up.
pub(crate) fn told(w: &World, id: u32, y: i32) -> String {
    let mine = courses(w, id, y);
    if mine.is_empty() {
        return String::new();
    }
    let what: Vec<String> = mine.iter().map(Course::result).collect();
    let (from, to) = (mine[0].gpa.0, mine[mine.len() - 1].gpa.1);
    let moved = if (to - from).abs() >= 0.005 {
        format!(", which takes his GPA from {from:.2} to {to:.2}")
    } else {
        String::new()
    };
    format!(" He {}{moved}.", what.join(" and "))
}

/// This summer in a line for his School tab: whether it went well, None
/// while he's in it.
pub(crate) fn line(w: &World, p: &Person) -> Option<(String, Option<bool>)> {
    let y = w.today.year();
    let mine = courses(w, p.player.id, y);
    if mine.is_empty() {
        let k = held(w, p)?;
        let from = session(w, p, y, next(w, p, w.today).1).0;
        return k
            .back
            .is_none()
            .then(|| (format!("Needs one more core course to enroll: it starts on {}", date_text(from)), Some(false)));
    }
    let words: Vec<String> = mine.iter().map(Course::result).collect();
    let ok = mine.iter().all(|c| c.mark.is_some()).then(|| mine.iter().all(Course::passed));
    let here = mine.iter().find(|c| c.mark.is_none());
    let so_far = here.and(p.cal.going).map_or(String::new(), |g| format!("; {}", g.words()));
    Some((format!("He {}{so_far}", words.join(" and ")), ok))
}
