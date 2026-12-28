//! Credit that lands (developer's loop lane DL9,
//! `docs/design/developer-loop.md`): a program's record with the kids the
//! world rated low, and where that record reaches.
//!
//! - **The line**: three stars or fewer at FBS, two below it, as a find
//!   reads "the world rates him low at your level" (`ground::finds`).
//! - **The developer record by position**: a program's draft picks at each
//!   position group in the last ten drafts (as the position names read
//!   them, `claims::PICK_YEARS`) who came in at or under its line,
//!   each by its round as the pro pipeline weighs a pick
//!   (`fortunes::pick_weight`). Specialists carry none: the services don't
//!   star them. Read the day after each draft (`after_draft`), and once
//!   when a world from before this lane loads (`after_load`).
//! - **Recruits read it** in the development part of a school's appeal
//!   (`pull`, `recruiting::utility_fit`): its record at his group against
//!   its level's typical program, in full for a kid at or under its line
//!   and in part for one rated above it. High school and junior college
//!   recruits; a transfer doesn't read it yet (`GAPS.md`).
//! - **The press** writes the program that keeps finding them the day
//!   after the draft: at FBS and at the FCS, the program with the most
//!   picks from at or under its line in the last five drafts (`press`).
//!
//! The design named starters from three stars or fewer beside the picks.
//! They are left out of the record: at most Group of 5 and FCS programs
//! nearly every starter came in under the line, so the count reads a
//! program's level, not its staff's eye or teaching (the build's pick,
//! proposed, not confirmed). Your own finds and your name as a finder are
//! Ground's (`ground::finds`). Every size here is proposed, not confirmed:
//! no world has measured it.

use crate::calendar::{Event, Kind, Level, Loudness};
use crate::same::Same;
use crate::world::coach::{GROUP_COUNT, Group};
use crate::world::data::Division;
use crate::world::folk::claims::{Alum, Alumni, AlumniIndex as Index, PICK_YEARS};
use crate::world::program::Program;
use crate::world::{Person, Stage, World};

/// The round-weighted picks from under the line at one group in ten
/// drafts that read as a full record: four second- or third-rounders and
/// four later picks (proposed, not confirmed).
pub const FULL: f64 = 12.0;
/// What a full record above its level's typical program adds to the
/// development part of a school's appeal for a kid at or under its line,
/// on the 0-1 scale its grades read (the pro pipeline and the head coach
/// read 0.55 to 0.99 between them). Proposed, not confirmed.
pub const READ: f64 = 0.25;
/// The share of it a kid rated above the line reads: he expects the
/// league anyway, so who else got there from under the line counts for
/// less (proposed, not confirmed).
pub const ABOVE: f64 = 0.3;
/// The drafts the press counts, and the fewest picks from under the line
/// it writes about (proposed, not confirmed).
pub const PRESS_YEARS: i32 = 5;
pub const PRESS_MIN: u32 = 3;

/// The highest stars a program's level still reads as the world rating a
/// kid low: three stars at FBS, two below it (as a find reads it).
pub fn line(d: Division) -> u8 {
    if d == Division::FBS { 3 } else { 2 }
}

/// The line in words: "three stars", "two stars".
pub fn line_words(d: Division) -> &'static str {
    if line(d) == 3 { "three stars" } else { "two stars" }
}

/// A program's picks over some drafts and what the world rated them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Record {
    /// Every pick.
    pub picks: u32,
    /// Of them, the men who came in at or under the program's line.
    pub low: u32,
    /// Of those, the men nobody else offered (only the men still in the
    /// world's people: the alumni list keeps no offers).
    pub alone: u32,
    /// The picks from under the line by round, as the pro pipeline weighs
    /// a pick: 3 a first-rounder, 2 a second or third, 1 later.
    pub weight: f64,
}

impl Record {
    fn add(&mut self, a: &Alum, line: u8) {
        self.picks += 1;
        if !a.position.is_specialist() && a.stars <= line {
            self.low += 1;
            self.alone += a.alone as u32;
            self.weight += crate::world::fortunes::pick_weight(a.round as u32);
        }
    }
}

/// Program `prog`'s record at a group over the `years` drafts up to `year`.
pub fn record(ix: &Index, w: &World, prog: usize, g: Group, year: i32, years: i32) -> Record {
    let line = line(w.programs[prog].division);
    let mut r = Record::default();
    for a in ix.at(prog, g).filter(|a| a.year <= year && a.year > year - years) {
        r.add(a, line);
    }
    r
}

/// Program `prog`'s record at every position over the `years` drafts up
/// to `year`.
pub fn record_all(ix: &Index, w: &World, prog: usize, year: i32, years: i32) -> Record {
    let line = line(w.programs[prog].division);
    let mut r = Record::default();
    for a in ix.of(prog).filter(|a| a.year <= year && a.year > year - years) {
        r.add(a, line);
    }
    r
}

/// Every program's developer read by group (`Program::developer`): its
/// record in the ten drafts up to `year` against [`FULL`] (at most 1),
/// less its division's mean, so 0 is its level's typical program.
pub(crate) fn refresh(w: &mut World, year: i32) {
    let ix = Alumni::get(w);
    let n = w.programs.len();
    let mut read = vec![[0f32; GROUP_COUNT]; n];
    for (j, row) in read.iter_mut().enumerate() {
        for g in Group::ALL.into_iter().filter(|&g| g != Group::Specialists) {
            row[g as usize] = (record(&ix, w, j, g, year, PICK_YEARS).weight / FULL).min(1.0) as f32;
        }
    }
    for division in Division::ALL {
        let ids: Vec<usize> = (0..n).filter(|&j| w.programs[j].division == division).collect();
        if ids.is_empty() {
            continue;
        }
        for g in 0..GROUP_COUNT {
            let mean = ids.iter().map(|&j| read[j][g]).sum::<f32>() / ids.len() as f32;
            for &j in &ids {
                w.programs[j].developer[g] = read[j][g] - mean;
            }
        }
    }
}

/// What a school's developer record at his position adds to the
/// development part of his appeal: its read against its level's typical
/// program × [`READ`], in full for a kid at or under its line and at
/// [`ABOVE`] for one rated above it. High school and junior college
/// recruits only; a specialist reads none.
pub(crate) fn pull(p: &Person, prog: &Program) -> f64 {
    let recruit = matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
        || (p.stage == Stage::College && p.juco && p.cal.signed.is_none());
    if !recruit || p.player.position.is_specialist() {
        return 0.0;
    }
    let speaks = if p.stars <= line(prog.division) { 1.0 } else { ABOVE };
    READ * speaks * prog.developer[Group::of(p.player.position) as usize] as f64
}

/// The day after the draft (`scouting::after_draft`): every program's
/// developer read, then the press.
pub(crate) fn after_draft(w: &mut World) {
    let year = w.year;
    // The index is stamped by the day, not the pick: one built earlier on
    // the last draft day (a talk during it) misses the last night's picks.
    w.folk.alumni = Alumni::default();
    refresh(w, year);
    press(w, year);
}

/// The version of the developer records (`World::developer_rev`): a file
/// saved before lane DL9 reads 0.
pub(crate) const DEVELOPER_REV: u8 = 1;

/// A world from before this lane reads every program's record once, as of
/// its last draft. A newer one keeps what it saved, so a loaded world
/// recruits as the one in memory did.
pub(crate) fn after_load(w: &mut World) {
    if w.developer_rev < DEVELOPER_REV {
        let held = w.today >= w.dates.draft[2].date;
        let year = if held { w.year } else { w.year - 1 };
        refresh(w, year);
        w.developer_rev = DEVELOPER_REV;
    }
}

/// "an unrated recruit", "a two-star".
fn stars_words(s: u8) -> String {
    match s {
        0 => "an unrated recruit".into(),
        s => format!("a {}-star", crate::world::folk::count_words(s as usize)),
    }
}

/// The press the day after the draft: at FBS and at the FCS, the program
/// with the most picks from at or under its line in the last
/// [`PRESS_YEARS`] drafts, at least [`PRESS_MIN`] (ties: the heavier
/// picks, then the higher share of its picks), with this spring's best
/// such pick.
fn press(w: &mut World, year: i32) {
    let ix = Alumni::get(w);
    let d = w.today.add(1);
    for division in [Division::FBS, Division::FCS] {
        let mut best: Option<(Record, usize)> = None;
        for j in (0..w.programs.len()).filter(|&j| w.programs[j].division == division) {
            let r = record_all(&ix, w, j, year, PRESS_YEARS);
            if r.low < PRESS_MIN {
                continue;
            }
            let better = best.as_ref().is_none_or(|(b, _)| {
                r.low.cmp(&b.low).then(r.weight.same_cmp(&b.weight)).then(b.picks.cmp(&r.picks)).is_gt()
            });
            if better {
                best = Some((r, j));
            }
        }
        let Some((r, j)) = best else { continue };
        let school = w.program_name(j).to_string();
        let line = line(division);
        let words = line_words(division);
        let lead = match (year + division as i32).rem_euclid(4) {
            0 => format!("{school} keeps finding them"),
            1 => format!("Nobody turns overlooked kids into draft picks like {school}"),
            2 => format!("{school} has an eye for the kids everyone else passed on"),
            _ => format!("The draft's developers start at {school}"),
        };
        let mut text = format!(
            "{lead}: {} of its {} draft picks in the last five drafts were rated {words} or fewer as recruits.",
            crate::world::folk::count_words(r.low as usize),
            crate::world::folk::count_words(r.picks as usize),
        );
        let mut e_person: Option<(u32, String)> = None;
        if let Some(a) = ix.class(j, year).find(|a| !a.position.is_specialist() && a.stars <= line) {
            let nobody = if a.alone { " with no other offer" } else { "" };
            text.push_str(&format!(
                " This spring {}, {}{nobody}, went in the {} round.",
                a.name,
                stars_words(a.stars),
                crate::world::folk::claims::words::round_word(a.round as u32)
            ));
            e_person = a.id.map(|id| (id, a.name.clone()));
        }
        let mine = w.seat_college() == Some(j);
        let loud = if mine { Loudness::Medium } else { Loudness::Small };
        let mut e = Event::new(d, Level::College, Kind::News, loud, text).program(j);
        if let Some((id, name)) = &e_person {
            e = e.person(*id, name);
        }
        w.calendar.post(e);
    }
}
