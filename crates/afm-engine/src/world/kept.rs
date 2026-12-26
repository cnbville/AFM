//! Short lists kept beside the people list (speed lane SP3, "lean
//! Continue"): the few people a reader needs, so it doesn't walk all of
//! `w.people` (1.17 million on the full-size world) after every Continue.
//!
//! Each list is built by one walk the first time it is read and kept up as
//! the world changes, so a later read touches only the people on it. Every
//! list is a superset: the reader still asks each man its own question, in
//! the people list's order, so what it finds is what a walk of everyone
//! found, whether a list is ready or not. Nothing here is saved: a load, a
//! new world or the year's cleanup (which moves people's places) starts the
//! lists again.
//!
//! - `days`: who had an offer, a visit, a commitment, a signing or a portal
//!   entry dated each day (the inbox's recruiting mail, `afm-game`'s
//!   `people_mail`, and who joined your class in the last month,
//!   `claims::Reader::joined`). Every writer of those dates notes the man and the day
//!   (`Kept::note_day`).
//! - `rows`: everyone a row of whose `college_staff` names one program
//!   (the men who know your call words, `plans::knowers`) or one head
//!   coach (the inbox's "your people"). Only the year's development step
//!   writes such rows, and it starts these lists again.
//! - `pros`: everyone with a pro career, for the same read at the NFL.
//!   Every writer that gives a man already on the list one notes him
//!   (`Kept::note_pro`).
//! - `talents`: each person's high school, class and stars, in the people
//!   list's order, so the talent each school controls (Ground's GR27,
//!   `standing::talents`: Rivals, the map, the campaign) adds the same
//!   weights in the same order without reading every person (speed lane
//!   SP4b). Unlike the lists above it holds the values, not who to ask, so
//!   every writer of `hs` or `stars` on a man already read notes him
//!   (`World::note_talent`), and a writer of many (`class_of`'s
//!   reclassifying) starts it again (`World::kept_talents_stale`).
//! - `college`: each program's college players (stage `College` there),
//!   for the NIL desk's market and medians (`nil_bid::Market`,
//!   `recruiting::nil_medians` under a screen's `NilKept::screen`). Every
//!   writer that puts a man already on the people list at a college (he
//!   enrolls, transfers in, walks on, comes back from the draft) notes him
//!   (`Kept::note_college`). A man who leaves stays on his old program's
//!   list, and the reader asks him again.
//! - `signees`: everyone who signed with each program (the cap board's
//!   next fall, `counts::places_next`). Every writer of `cal.signed` notes
//!   the man and the program (`Kept::note_signed`); a man who enrolls,
//!   asks out or signs again stays on the old list, and the reader asks
//!   him again.
//! - `commits`: everyone verbally committed to each program, for the day a
//!   coach leaves it (`recruiting::decommit_after_firing`,
//!   `follow_recruiter::commits_at`). Every writer that commits a man
//!   (`recruiting::commit_now`, `carousel`'s follow) notes him and the
//!   program (`Kept::note_commit`). One who reopened, flipped or enrolled
//!   stays on the old list until it is read, and the reader asks him again.
//!
//! People added to the end of the list since a list was built are read
//! once when the list is next read (`seen`), so a new man needs no note.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::calendar::Date;

use super::World;
use super::desk::KEEP_DAYS;
use super::scan::Row;
use super::staff::moves::Spot;

/// Days kept before the oldest day the inbox writes about (its 30 days).
const DAYS_MARGIN: i32 = 7;

#[derive(Default)]
struct Days {
    by_day: BTreeMap<Date, Vec<u32>>,
    /// People read so far (the list's length when last read).
    seen: usize,
}

#[derive(Default)]
struct Pros {
    men: Vec<u32>,
    seen: usize,
}

/// One person's part of the talent his school controls: his high school,
/// his class and the services' stars, as `standing::talents` reads them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TalentRow {
    /// His high school (`Person::hs`), `u32::MAX` past the u32 range so it
    /// still reads as no school.
    pub hs: u32,
    pub class_of: i32,
    pub stars: u8,
}

impl TalentRow {
    pub(crate) fn of(p: &super::Person) -> Self {
        TalentRow { hs: u32::try_from(p.hs).unwrap_or(u32::MAX), class_of: p.class_of, stars: p.stars }
    }
}

#[derive(Default)]
struct College {
    /// By program: everyone at the college stage there since the list was
    /// built, and maybe some who left.
    by_program: Vec<Vec<u32>>,
    seen: usize,
}

#[derive(Default)]
struct Signees {
    /// By program: everyone noted as signing there, in the order noted.
    by_program: Vec<Vec<u32>>,
    seen: usize,
}

#[derive(Default)]
struct Commits {
    /// By program: everyone committed there since the list was built, and
    /// maybe some who reopened or flipped.
    by_program: Vec<Vec<u32>>,
    seen: usize,
}

#[derive(Default)]
pub struct Kept {
    /// People by the day of a recruiting move (`None` until first read).
    days: Option<Days>,
    /// (whose rows, the men, people read so far), a few kept at once.
    rows: Mutex<Vec<(Rows, Vec<u32>, usize)>>,
    /// Everyone with a pro career.
    pros: Mutex<Option<Pros>>,
    /// Each person's talent row, one a person in the list's order, for
    /// the people read so far (`None` until first read).
    talents: Mutex<Option<Vec<TalentRow>>>,
    /// Each program's college players.
    college: Mutex<Option<College>>,
    /// Everyone who signed with each program.
    signees: Mutex<Option<Signees>>,
    /// Everyone committed to each program.
    commits: Mutex<Option<Commits>>,
    /// How far down each staff's boards the last signing evening's offers
    /// went, by program and position, with the class and whether it was a
    /// summer one. Only says how much to read ahead (world speed lane).
    pub(super) offers_reach: Option<(i32, bool, Vec<[u32; crate::positions::POSITION_COUNT]>)>,
    /// Where each high school is, in the schools' order. A school's town
    /// never changes and a new school joins the end of the list, so only
    /// the ones added since are looked up.
    school_spots: Mutex<Arc<Vec<Spot>>>,
}

/// Whose rows in `college_staff` a list holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rows {
    /// A row at this program (index).
    Program(usize),
    /// A row under this head coach (index).
    Head(usize),
}

impl Rows {
    fn names(self, p: &super::Person) -> bool {
        match self {
            Rows::Program(t) => p.college_staff.iter().any(|s| s.1 == t),
            Rows::Head(c) => p.college_staff.iter().any(|s| s.2 == Some(c)),
        }
    }
}

/// How many row lists are kept at once.
const ROW_LISTS: usize = 4;

/// A day a stretch can read: a portal entry on hold has none yet.
fn dated(d: Date) -> bool {
    d < super::recruiting::HELD
}

/// Every day of a recruiting move of person `p`.
fn moves(p: &super::Person, mut add: impl FnMut(Date)) {
    let c = &p.cal;
    for &(_, d) in &c.early_offers {
        add(d);
    }
    for &(_, d, _) in &c.visits {
        add(d);
    }
    if let Some((_, d, _)) = c.commit {
        add(d);
    }
    if let Some(s) = c.signed {
        add(s.date);
    }
    if let Some(e) = c.portal {
        add(e.entered);
    }
}

impl World {
    /// Where each high school is, by its place in the list (one search for a
    /// high school coach asks it of every school in the state).
    pub(crate) fn school_spots(&self) -> Arc<Vec<Spot>> {
        let mut kept = self.kept.school_spots.lock().unwrap_or_else(|e| e.into_inner());
        if kept.len() < self.high_schools.len() {
            let spots = Arc::make_mut(&mut kept);
            spots.extend(self.high_schools[spots.len()..].iter().map(Spot::of_school));
        }
        Arc::clone(&kept)
    }
}

impl Kept {
    /// A recruiting move of person `i` dated `d` (an offer, a visit, a
    /// commitment, a signing or a portal entry).
    pub(crate) fn note_day(&mut self, d: Date, i: usize) {
        if let Some(days) = self.days.as_mut()
            && dated(d)
        {
            days.by_day.entry(d).or_default().push(i as u32);
        }
    }

    /// Person `i`'s high school, class or stars changed (`p` is him).
    pub(crate) fn note_talent(&mut self, i: usize, p: &super::Person) {
        if let Some(rows) = self.talents.get_mut().unwrap_or_else(|e| e.into_inner()).as_mut()
            && let Some(r) = rows.get_mut(i)
        {
            *r = TalentRow::of(p);
        }
    }

    /// Person `i`, already on the people list, is now a college player at
    /// program `j` (stage `College` there).
    pub(crate) fn note_college(&mut self, i: usize, j: usize) {
        if let Some(c) = self.college.get_mut().unwrap_or_else(|e| e.into_inner()).as_mut() {
            if c.by_program.len() <= j {
                c.by_program.resize_with(j + 1, Vec::new);
            }
            let v = &mut c.by_program[j];
            if !v.contains(&(i as u32)) {
                v.push(i as u32);
            }
        }
    }

    /// Person `i` signed with program `j` (`cal.signed`).
    pub(crate) fn note_signed(&mut self, i: usize, j: usize) {
        if let Some(v) = self.signees.get_mut().unwrap_or_else(|e| e.into_inner()).as_mut() {
            if v.by_program.len() <= j {
                v.by_program.resize_with(j + 1, Vec::new);
            }
            v.by_program[j].push(i as u32);
        }
    }

    /// Person `i`, already on the people list, committed to program `j`
    /// (`cal.commit`).
    pub(crate) fn note_commit(&mut self, i: usize, j: usize) {
        if let Some(v) = self.commits.get_mut().unwrap_or_else(|e| e.into_inner()).as_mut() {
            if v.by_program.len() <= j {
                v.by_program.resize_with(j + 1, Vec::new);
            }
            v.by_program[j].push(i as u32);
        }
    }

    /// Person `i`, already on the people list, was given a pro career.
    pub(crate) fn note_pro(&mut self, i: usize) {
        if let Some(v) = self.pros.get_mut().unwrap_or_else(|e| e.into_inner()).as_mut() {
            v.men.push(i as u32);
        }
    }
}

impl World {
    /// Someone may have a new row in `college_staff`: the row lists start
    /// again.
    pub(crate) fn kept_rows_stale(&mut self) {
        self.kept.rows.get_mut().unwrap_or_else(|e| e.into_inner()).clear();
    }

    /// Person `i`'s high school, class or stars changed: his talent row
    /// follows.
    pub(crate) fn note_talent(&mut self, i: usize) {
        self.kept.note_talent(i, &self.people[i]);
    }

    /// Many people's classes may have changed (reclassifying): the talent
    /// rows start again.
    pub(crate) fn kept_talents_stale(&mut self) {
        *self.kept.talents.get_mut().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// The people list changed places (the year's cleanup): every list
    /// starts again.
    pub(crate) fn kept_reset(&mut self) {
        self.kept = Kept::default();
    }

    /// The days list, built from one walk if it isn't yet, with the days
    /// no stretch reads any more dropped. The inbox calls it before it
    /// writes.
    pub fn kept_days_ready(&mut self) {
        let oldest = self.today.add(-(KEEP_DAYS + DAYS_MARGIN));
        let days = self.kept.days.get_or_insert_with(Days::default);
        days.by_day = days.by_day.split_off(&oldest);
        let by_day = &mut days.by_day;
        for (i, p) in self.people.iter().enumerate().skip(days.seen) {
            moves(p, |d| {
                if d >= oldest && dated(d) {
                    by_day.entry(d).or_default().push(i as u32);
                }
            });
        }
        days.seen = self.people.len();
    }

    /// Everyone with a recruiting move dated from `from` to `to`, in the
    /// people list's order; `None` when the list isn't ready
    /// (`kept_days_ready`), and the reader walks everyone.
    pub fn kept_days(&self, from: Date, to: Date) -> Option<Vec<usize>> {
        let days = self.kept.days.as_ref()?;
        if days.seen != self.people.len() {
            return None;
        }
        if from > to {
            return Some(Vec::new());
        }
        let mut out: Vec<usize> =
            days.by_day.range(from..=to).flat_map(|(_, v)| v.iter().map(|&i| i as usize)).collect();
        out.sort_unstable();
        out.dedup();
        Some(out)
    }

    /// Everyone with a row in `college_staff` that `key` names (at a
    /// program, under a head coach), in the people list's order.
    pub fn kept_rows(&self, key: Rows) -> Vec<usize> {
        let mut g = self.kept.rows.lock().unwrap_or_else(|e| e.into_inner());
        let n = self.people.len();
        let k = match g.iter().position(|x| x.0 == key) {
            Some(k) => {
                let (_, men, seen) = &mut g[k];
                men.extend((*seen..n).filter(|&i| key.names(&self.people[i])).map(|i| i as u32));
                *seen = n;
                k
            }
            None => {
                if g.len() >= ROW_LISTS {
                    g.remove(0);
                }
                let men = (0..n).filter(|&i| key.names(&self.people[i])).map(|i| i as u32).collect();
                g.push((key, men, n));
                g.len() - 1
            }
        };
        g[k].1.iter().map(|&i| i as usize).collect()
    }

    /// Everyone with a pro career, in the people list's order.
    pub fn kept_pros(&self) -> Vec<usize> {
        let mut g = self.kept.pros.lock().unwrap_or_else(|e| e.into_inner());
        let v = g.get_or_insert_with(Pros::default);
        let n = self.people.len();
        match self.scan_rows() {
            Some(s) => v.men.extend((v.seen..n).filter(|&i| s.rows()[i].has(Row::PRO)).map(|i| i as u32)),
            None => v.men.extend((v.seen..n).filter(|&i| self.people[i].pro.is_some()).map(|i| i as u32)),
        }
        v.seen = n;
        v.men.sort_unstable();
        v.men.dedup();
        v.men.iter().map(|&i| i as usize).collect()
    }

    /// Every person's talent row in the people list's order, built from
    /// one walk the first time and read on for people added since; `read`
    /// gets them while the list is held.
    pub fn kept_talents<R>(&self, read: impl FnOnce(&[TalentRow]) -> R) -> R {
        let mut g = self.kept.talents.lock().unwrap_or_else(|e| e.into_inner());
        let rows = g.get_or_insert_with(Vec::new);
        let n = self.people.len();
        if rows.len() < n {
            rows.extend(self.people[rows.len()..].iter().map(TalentRow::of));
        }
        read(&rows[..n.min(rows.len())])
    }

    /// Everyone at the college stage at one of `programs` (a college
    /// player there, cut or not), in the people list's order: what a walk
    /// of everyone asking `stage == College && college == Some(j)` finds,
    /// reading only the men on those programs' lists.
    pub fn kept_college(&self, programs: &[usize]) -> Vec<usize> {
        let mut g = self.kept.college.lock().unwrap_or_else(|e| e.into_inner());
        let c = g.get_or_insert_with(College::default);
        let n = self.people.len();
        let room = self.programs.len();
        if c.by_program.len() < room {
            c.by_program.resize_with(room, Vec::new);
        }
        // The scan table's rows when walks read it: the same men, without
        // reading each one (`world/scan.rs`).
        let seen = c.seen;
        let mut note = |i: usize, j: usize| {
            if c.by_program.len() <= j {
                c.by_program.resize_with(j + 1, Vec::new);
            }
            c.by_program[j].push(i as u32);
        };
        if let Some(s) = self.scan_rows() {
            for (i, r) in s.rows().iter().enumerate().skip(seen) {
                if r.stage == super::Stage::College && r.college != Row::NONE {
                    note(i, usize::from(r.college));
                }
            }
        } else {
            for i in seen..n {
                let p = &self.people[i];
                if p.stage == super::Stage::College
                    && let Some(j) = p.college
                {
                    note(i, j);
                }
            }
        }
        c.seen = n;
        let mut out: Vec<usize> = Vec::new();
        for &j in programs {
            let Some(v) = c.by_program.get_mut(j) else { continue };
            // Drop the men who left (read here anyway), so a list holds
            // about one roster.
            v.retain(|&i| {
                let p = &self.people[i as usize];
                p.stage == super::Stage::College && p.college == Some(j)
            });
            out.extend(v.iter().map(|&i| i as usize));
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Everyone whose signing names program `j` (`cal.signed`), in the
    /// people list's order; it may hold men whose signing is gone or
    /// changed, so the reader asks each man again.
    pub fn kept_signees(&self, j: usize) -> Vec<usize> {
        let mut g = self.kept.signees.lock().unwrap_or_else(|e| e.into_inner());
        let v = g.get_or_insert_with(Signees::default);
        let n = self.people.len();
        let seen = v.seen;
        let mut note = |i: usize, j: usize| {
            if v.by_program.len() <= j {
                v.by_program.resize_with(j + 1, Vec::new);
            }
            v.by_program[j].push(i as u32);
        };
        if let Some(s) = self.scan_rows() {
            for (i, r) in s.rows().iter().enumerate().skip(seen) {
                if r.signed != Row::NONE {
                    note(i, usize::from(r.signed));
                }
            }
        } else {
            for (i, p) in self.people.iter().enumerate().skip(seen) {
                if let Some(s) = p.cal.signed {
                    note(i, s.program);
                }
            }
        }
        v.seen = n;
        let Some(men) = v.by_program.get_mut(j) else { return Vec::new() };
        men.sort_unstable();
        men.dedup();
        men.iter().map(|&i| i as usize).collect()
    }

    /// Everyone verbally committed to one of `programs` (`cal.commit`,
    /// signed or not, at any stage), in the people list's order: what a
    /// walk of everyone finds, reading only the men on those programs'
    /// lists.
    pub fn kept_commits(&self, programs: &[usize]) -> Vec<usize> {
        let mut g = self.kept.commits.lock().unwrap_or_else(|e| e.into_inner());
        let v = g.get_or_insert_with(Commits::default);
        let n = self.people.len();
        let seen = v.seen;
        let mut note = |i: usize, j: usize| {
            if v.by_program.len() <= j {
                v.by_program.resize_with(j + 1, Vec::new);
            }
            v.by_program[j].push(i as u32);
        };
        if let Some(s) = self.scan_rows() {
            for (i, r) in s.rows().iter().enumerate().skip(seen) {
                if r.commit != Row::NONE {
                    note(i, usize::from(r.commit));
                }
            }
        } else {
            for (i, p) in self.people.iter().enumerate().skip(seen) {
                if let Some(c) = p.cal.commit {
                    note(i, c.0);
                }
            }
        }
        v.seen = n;
        let mut out: Vec<usize> = Vec::new();
        for &j in programs {
            let Some(men) = v.by_program.get_mut(j) else { continue };
            // Drop the ones who reopened or flipped (read here anyway).
            men.retain(|&i| self.people[i as usize].cal.commit.is_some_and(|c| c.0 == j));
            men.sort_unstable();
            men.dedup();
            out.extend(men.iter().map(|&i| i as usize));
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}
