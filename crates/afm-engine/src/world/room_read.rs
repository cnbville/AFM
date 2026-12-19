//! The room he joins (recruit weights lane RW1, item 1 of
//! `docs/design/recruit-weights.md`, agreed by Cain 2026-12-17).
//!
//! A recruit reads the two men he would play for: the position coach at
//! his spot and the coordinator of his side of the ball. Each is read on
//! his own record against the typical man in that job at that level
//! (`Norm`): his draft picks by round in the last ten drafts per season he
//! held that seat (3 a first-rounder, 2 a second or third, 1 later, as the
//! pro pipeline weighs a pick), and how his players grew (`UnitRecord`).
//! A strong one lets a weak one off the hook: the better of the two counts
//! [`BETTER`], the other [`OTHER`] (Cain: "agreed for now, we'll tune if
//! not sufficient"). At a school with great defensive line and back
//! coaches and a spotty linebacker coach, a defensive back reads the room
//! as a plus and a linebacker as a minus.
//!
//! The read sits on each program by group (`Program::room`), from -1 (both
//! men at the bottom of their level) to 1. It is read again for every
//! program the day after each draft and when a world from before this lane
//! loads (`refresh`), and for one program whenever a man joins or leaves
//! its staff (`staff_changed`), so a recruit reads a new position coach on
//! his own record the day he is hired. Recruits and transfers read it in
//! the development part of a school's appeal ([`pull`]); a specialist reads
//! none. Every size here is proposed, not confirmed, until the world
//! measure (lane RW4).

use crate::world::coach::{Employer, GROUP_COUNT, Group, Role};
use crate::world::data::{DIVISION_COUNT, Division};
use crate::world::folk::claims::{Alum, Alumni, AlumniIndex as Index, PICK_YEARS};
use crate::world::{Person, World};

/// What a room two standard deviations above its level's typical room adds
/// to the development part of a school's appeal, on the 0-1 scale its
/// grades read (the pro pipeline and the head coach read 0.55 to 0.99
/// between them; a full developer record adds 0.25). Proposed, not
/// confirmed.
pub const ROOM_READ: f64 = 0.25;
/// The better of his two coaches' reads counts this much, the other
/// [`OTHER`] (Cain 2026-12-17).
pub const BETTER: f64 = 0.6;
pub const OTHER: f64 = 0.4;
/// A man with few seasons in a seat reads toward his level's typical man
/// as if he had this many typical seasons behind him (proposed, not
/// confirmed).
pub const PRIOR_SEASONS: f64 = 2.0;
/// Standard deviations from typical that read as the end of the scale
/// (proposed, not confirmed).
pub const SCALE_SDS: f64 = 2.0;
/// The fewest holders of a seat at a level for a typical man to be read.
const MIN_HOLDERS: usize = 5;

/// The version of the programs' room reads (`World::room_rev`): a file
/// saved before lane RW1 reads 0 and reads every room once when it loads.
pub(crate) const ROOM_REV: u8 = 1;

/// One seat a recruit reads: the position coach at a group, or the
/// coordinator of a side (true for the offense).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seat {
    Room(Group),
    Side(bool),
}

impl Seat {
    /// Its place in a level's [`Norm`] row: the groups, then offense and
    /// defense.
    fn slot(self) -> usize {
        match self {
            Seat::Room(g) => g as usize,
            Seat::Side(true) => GROUP_COUNT,
            Seat::Side(false) => GROUP_COUNT + 1,
        }
    }

    fn role(self) -> Role {
        match self {
            Seat::Room(g) => Role::PositionCoach(g),
            Seat::Side(true) => Role::OffensiveCoordinator,
            Seat::Side(false) => Role::DefensiveCoordinator,
        }
    }

    /// Whether a drafted man's position belongs to the seat.
    fn covers(self, g: Group) -> bool {
        match self {
            Seat::Room(r) => r == g,
            Seat::Side(off) => g != Group::Specialists && g.offense() == off,
        }
    }
}

/// The typical man in one seat at one level: his picks a season (with the
/// spread among the level's holders) and his players' growth.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Norm {
    pub picks: f32,
    pub picks_sd: f32,
    pub growth: f32,
    pub growth_sd: f32,
}

/// Each level's typical men by seat, in `Division::ALL` order, each row the
/// groups then offense and defense.
pub type Norms = Vec<[Norm; GROUP_COUNT + 2]>;

/// The last draft held: this year's once its last day is past.
pub(crate) fn drafts_through(w: &World) -> i32 {
    if w.today >= w.dates.draft[2].date { w.year } else { w.year - 1 }
}

/// The college seasons coach `c` held a seat in the ten seasons before the
/// drafts up to `y` (`PICK_YEARS`), at any program.
pub(crate) fn seasons(w: &World, c: usize, seat: Seat, y: i32) -> f64 {
    let (lo, hi) = (y - PICK_YEARS, y - 1);
    let coach = &w.coaches[c];
    let role = seat.role();
    let span = |a: i32, b: i32| (b.min(hi) - a.max(lo) + 1).max(0);
    let mut n = 0;
    for s in coach.history.iter().filter(|s| s.role == role && matches!(s.employer, Employer::College(_))) {
        n += span(s.from + 1, s.to);
    }
    if let Some(j) = coach.job.filter(|j| j.role == role && matches!(j.employer, Employer::College(_))) {
        n += span(j.first_season(), hi);
    }
    n as f64
}

/// The men coach `c` sent to the draft from the seat in the ten drafts up
/// to `y`.
pub(crate) fn drafted<'a>(ix: &'a Index, c: usize, seat: Seat, y: i32) -> Box<dyn Iterator<Item = &'a Alum> + 'a> {
    let fresh = move |a: &&Alum| a.year <= y && a.year > y - PICK_YEARS && seat.covers(Group::of(a.position));
    match seat {
        Seat::Room(_) => Box::new(ix.coached(c).filter(fresh).filter(move |a| a.position_coach == Some(c))),
        Seat::Side(_) => Box::new(ix.coordinated(c).filter(fresh)),
    }
}

/// Coach `c`'s round-weighted picks from the seat in the ten drafts up to
/// `y`.
fn picks(ix: &Index, c: usize, seat: Seat, y: i32) -> f64 {
    drafted(ix, c, seat, y).map(|a| crate::world::fortunes::pick_weight(a.round as u32)).sum()
}

/// How coach `c`'s players grew in the seat: his group's record for a
/// position coach, his side's groups on average for a coordinator.
fn growth(w: &World, c: usize, seat: Seat) -> f64 {
    let units = &w.coaches[c].units;
    match seat {
        Seat::Room(g) => units[g as usize].growth_read(),
        Seat::Side(off) => {
            let gs = Group::ALL.iter().filter(|g| Seat::Side(off).covers(**g));
            let (sum, n) = gs.fold((0.0, 0.0), |(s, n), g| (s + units[*g as usize].growth_read(), n + 1.0));
            if n > 0.0 { sum / n } else { 0.0 }
        }
    }
}

/// One man's record in a seat: (round-weighted picks, seasons, growth).
fn record(w: &World, ix: &Index, c: usize, seat: Seat, y: i32) -> (f64, f64, f64) {
    (picks(ix, c, seat, y), seasons(w, c, seat, y), growth(w, c, seat))
}

/// The man in a seat at program `j` now.
pub(crate) fn holder(w: &World, j: usize, seat: Seat) -> Option<usize> {
    let p = &w.programs[j];
    match seat {
        Seat::Room(g) => p.position_coaches[g as usize],
        Seat::Side(true) => p.oc,
        Seat::Side(false) => p.dc,
    }
    .filter(|&c| w.coaches[c].job.is_some_and(|jb| jb.employer == Employer::College(j) && jb.role == seat.role()))
}

/// His picks a season in a seat, shrunk toward his level's typical man by
/// [`PRIOR_SEASONS`], in the level's spread (standard deviations); none
/// where nobody at the level is drafted.
fn picks_z(n: &Norm, weight: f64, seasons: f64) -> Option<f64> {
    let rate = (weight + PRIOR_SEASONS * n.picks as f64) / (seasons + PRIOR_SEASONS);
    z(rate, n.picks, n.picks_sd)
}

fn z(v: f64, mean: f32, sd: f32) -> Option<f64> {
    if sd > 1e-4 { Some((v - mean as f64) / sd as f64) } else { None }
}

/// A man's read in a seat against his level's typical man, -1 to 1: his
/// picks a season (shrunk toward typical by [`PRIOR_SEASONS`]) and his
/// players' growth, each in the level's spreads, half and half. A level
/// where nobody sends men to the draft reads growth alone.
fn man_read(n: &Norm, (weight, seasons, grown): (f64, f64, f64)) -> f64 {
    let parts: Vec<f64> =
        [picks_z(n, weight, seasons), z(grown, n.growth, n.growth_sd)].into_iter().flatten().collect();
    if parts.is_empty() {
        return 0.0;
    }
    (parts.iter().sum::<f64>() / parts.len() as f64 / SCALE_SDS).clamp(-1.0, 1.0)
}

/// The picks half of a man's read on its own, -1 to 1, as the recruit's
/// file grades him (lane RW5): round-weighted picks from the seat in the
/// last ten drafts per season he held it, against the typical holder at
/// his level. 0 (typical) where the level has no spread to read.
pub fn picks_read(n: &Norm, weight: f64, seasons: f64) -> f64 {
    picks_z(n, weight, seasons).map_or(0.0, |z| (z / SCALE_SDS).clamp(-1.0, 1.0))
}

/// Coach `c`'s picks read in a seat at level `d` today (lane RW5), on the
/// norms of the last refresh.
pub(crate) fn file_read(w: &World, ix: &Index, c: usize, seat: Seat, d: Division) -> f64 {
    let Some(level) = Division::ALL.iter().position(|&x| x == d) else { return 0.0 };
    let Some(norms) = w.room_norms.get(level) else { return 0.0 };
    let y = drafts_through(w);
    picks_read(&norms[seat.slot()], picks(ix, c, seat, y), seasons(w, c, seat, y))
}

/// The room at one group: the position coach and the coordinator of the
/// group's side, the better at [`BETTER`] and the other at [`OTHER`]. An
/// empty seat reads as its level's typical man. A specialist's room is
/// none.
pub fn combine(position_coach: f64, coordinator: f64) -> f64 {
    BETTER * position_coach.max(coordinator) + OTHER * position_coach.min(coordinator)
}

/// Program `j`'s room at every group from the norms on hand.
fn read_program(w: &World, ix: &Index, j: usize, y: i32) -> [f32; GROUP_COUNT] {
    let mut out = [0f32; GROUP_COUNT];
    let Some(level) = Division::ALL.iter().position(|&d| d == w.programs[j].division) else { return out };
    let Some(norms) = w.room_norms.get(level) else { return out };
    let read =
        |seat: Seat| holder(w, j, seat).map_or(0.0, |c| man_read(&norms[seat.slot()], record(w, ix, c, seat, y)));
    let sides = [read(Seat::Side(true)), read(Seat::Side(false))];
    for g in Group::ALL.into_iter().filter(|&g| g != Group::Specialists) {
        let coord = sides[if g.offense() { 0 } else { 1 }];
        out[g as usize] = combine(read(Seat::Room(g)), coord) as f32;
    }
    out
}

/// Every level's typical men from the holders today, then every program's
/// room.
pub(crate) fn refresh(w: &mut World) {
    let y = drafts_through(w);
    let ix = Alumni::get(w);
    let mut norms: Norms = vec![[Norm::default(); GROUP_COUNT + 2]; DIVISION_COUNT];
    let seats: Vec<Seat> =
        Group::ALL.into_iter().map(Seat::Room).chain([Seat::Side(true), Seat::Side(false)]).collect();
    for (level, d) in Division::ALL.into_iter().enumerate() {
        let ids: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == d).collect();
        for &seat in &seats {
            let recs: Vec<(f64, f64, f64)> =
                ids.iter().filter_map(|&j| holder(w, j, seat)).map(|c| record(w, &ix, c, seat, y)).collect();
            if recs.len() < MIN_HOLDERS {
                continue;
            }
            let rates: Vec<f64> = recs.iter().filter(|r| r.1 > 0.0).map(|r| r.0 / r.1).collect();
            let grown: Vec<f64> = recs.iter().map(|r| r.2).collect();
            let (pm, ps) = mean_sd(&rates);
            let (gm, gs) = mean_sd(&grown);
            norms[level][seat.slot()] =
                Norm { picks: pm as f32, picks_sd: ps as f32, growth: gm as f32, growth_sd: gs as f32 };
        }
    }
    w.room_norms = norms;
    for j in 0..w.programs.len() {
        w.programs[j].room = read_program(w, &ix, j, y);
    }
}

fn mean_sd(v: &[f64]) -> (f64, f64) {
    if v.len() < 2 {
        return (v.first().copied().unwrap_or(0.0), 0.0);
    }
    let m = v.iter().sum::<f64>() / v.len() as f64;
    let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() - 1) as f64;
    (m, var.sqrt())
}

/// A man joined or left college program `j`'s staff: its room read again
/// on the levels' norms from the last refresh.
pub(crate) fn staff_changed(w: &mut World, j: usize) {
    if w.room_norms.is_empty() || j >= w.programs.len() {
        return;
    }
    let ix = Alumni::get(w);
    let y = drafts_through(w);
    w.programs[j].room = read_program(w, &ix, j, y);
}

/// The day after the draft: every level's typical men and every room.
pub(crate) fn after_draft(w: &mut World) {
    refresh(w);
    // The pipeline's new picks (lane RW2).
    crate::world::dev_gap::refresh(w);
}

/// A world from before this lane reads every room once.
pub(crate) fn after_load(w: &mut World) {
    if w.room_rev < ROOM_REV {
        refresh(w);
        w.room_rev = ROOM_REV;
    }
}

/// What the room at his position adds to the development part of a
/// school's appeal: its read × [`ROOM_READ`]. Every recruit and transfer
/// reads it; a specialist reads none.
pub(crate) fn pull(p: &Person, prog: &crate::world::program::Program) -> f64 {
    if p.player.position.is_specialist() {
        return 0.0;
    }
    ROOM_READ * prog.room[Group::of(p.player.position) as usize] as f64
}
