//! Your staff watches the portal's tape (lane J11, from the hands-on
//! sanity check of seed 402: seventeen portal-day memos over 5,418
//! entrants named one man with a read, and the staff's portal duty signed
//! four men it had never watched).
//!
//! The cause was in two places. Your board's college film reached portal
//! entrants only through a lean that never passes 1 (`dept::watch`), so
//! nobody of yours ever watched one, and the staff's portal duty chose by
//! the market's read of each man's season, not by anything in your file.
//!
//! Now, on each window day and in the week after anyone enters, your
//! personnel staff and your position coaches watch the entrants at the
//! positions the needs map calls thin or a hole in the fall still to come,
//! the best first by your staff's own read where its file has one, else by
//! what the public reads of them (developer's loop DL7), as many as their
//! hours allow. Each look is portal tape in his file (`Kind::PortalFilm`), read
//! the day it is watched (`file::Reader::lag`), so the portal memo, the
//! desk and the staff's portal duty read one file. A staffer's hours
//! follow his work rating and the analysts who cut the tape
//! (`departments::film_budget`); how true his read is follows his eye, as
//! every look's does. The board it keeps
//! is the men its reads call fits: at least halfway from the level's
//! typical backup to its typical starter at their position, with a season
//! to play for you. Your staff's portal duty goes after those men and no
//! one else (`recruiting::suitors`).
//!
//! Sizes proposed, not confirmed until measured.

use super::dept::{self, PortalBoard};
use super::readers::{self, COACH, PERSONNEL, Personnel, Staff};
use super::{Kind, file};
use crate::calendar::Date;
use crate::positions::Position;
use crate::same::Same;
use crate::world::coach::Group;
use crate::world::folk::Team;
use crate::world::needs::{self, Map};
use crate::world::{Stage, World};

/// Men a personnel staffer evaluates on a portal day at work 10: his tape,
/// what the numbers say of him and a written report. Real: TCU's six
/// evaluators are said to get through 500 to 1,000 men a cycle, at the most
/// six or seven a day each over the 25 nights staffs are at it here
/// (proposed, not confirmed).
pub const PERSONNEL_TAPES: f64 = 6.0;

/// Tapes a position coach works through on a portal day at work 10,
/// about three hours beside his recruiting and his players (proposed, not
/// confirmed).
pub const COACH_TAPES: f64 = 4.0;

/// How far below the bar the read the tape goes by (`order_read`) may put
/// a man and still be worth a tape, in the read's own sd: the staff passes
/// over the men it (or, with no read of its own, the public) already rates
/// well below a backup there (proposed, not confirmed).
pub const PASS_SD: f64 = 2.0;

/// A man's hours by his work rating (1-20): about half at 1, one and a
/// half at 20.
fn pace(work: f64) -> f64 {
    0.5 + work.clamp(1.0, 20.0) / 20.0
}

/// The tapes of a day's `n` watched between two parts of it (0 to 1): whole
/// ones, so the parts of a day add up to the day's.
fn tapes(n: f64, part: (f64, f64)) -> usize {
    ((n * part.1).round() - (n * part.0).round()).max(0.0) as usize
}

/// The bar at a position: halfway from the level's typical backup to its
/// typical starter (the portal memo's "fits what we need").
pub fn bar(map: &Map, pos: Position) -> Option<f64> {
    map.marks_at(pos).map(|m| (m.backup + m.starter) / 2.0)
}

/// An entrant at a position of need, as your staff has him.
#[derive(Clone, Debug)]
pub struct Entrant {
    /// His place in the people list.
    pub i: usize,
    pub pos: Position,
    /// Your staff's read of his overall (None: nobody of yours has watched
    /// him yet).
    pub read: Option<(u8, u8)>,
    /// The read the tape goes by (your staff's, else the public's) puts him
    /// close enough to the bar to watch.
    pub worth: bool,
    /// Your staff's read calls him a fit.
    pub fit: bool,
}

impl Entrant {
    /// The middle of your staff's read.
    pub fn mid(&self) -> Option<f64> {
        self.read.map(|(lo, hi)| (lo as f64 + hi as f64) / 2.0)
    }
}

/// One position of need on the board, counted: its weakest spot (an index
/// into `needs::SPOTS`), the verdict, the entrants there, how many your
/// staff has watched and how many it passed over on the public's read.
#[derive(Clone, Debug)]
pub struct Need {
    pub pos: Position,
    pub spot: usize,
    pub verdict: &'static str,
    pub entrants: usize,
    pub watched: usize,
    pub passed: usize,
}

/// Your staff's portal board: the positions of need and every entrant
/// there who could play for you, best first by your staff's read where it
/// has one, else the public's.
pub struct Board {
    pub needs: Vec<(Position, usize, &'static str)>,
    pub entrants: Vec<Entrant>,
}

impl Board {
    /// The men your staff's reads call fits, best first by its read.
    pub fn fits(&self) -> Vec<&Entrant> {
        let mut v: Vec<&Entrant> = self.entrants.iter().filter(|e| e.fit).collect();
        v.sort_by(|a, b| b.mid().unwrap_or(0.0).same_cmp(&a.mid().unwrap_or(0.0)).then(a.i.cmp(&b.i)));
        v
    }

    /// Each position of need counted over the entrants `keep` takes (the
    /// portal memo: the day's entrants).
    pub fn tally(&self, keep: impl Fn(&Entrant) -> bool) -> Vec<Need> {
        self.needs
            .iter()
            .map(|&(pos, spot, verdict)| {
                let here: Vec<&Entrant> = self.entrants.iter().filter(|e| e.pos == pos && keep(e)).collect();
                Need {
                    pos,
                    spot,
                    verdict,
                    entrants: here.len(),
                    watched: here.iter().filter(|e| e.read.is_some()).count(),
                    passed: here.iter().filter(|e| e.read.is_none() && !e.worth).count(),
                }
            })
            .collect()
    }
}

/// The read the tape is ordered by (developer's loop DL7): your staff's own
/// read of his overall where its file has a written report on him (from
/// his recruitment, an earlier tape, a look), else the public's. Centre
/// and sd.
pub(crate) fn order_read(w: &World, prog: usize, i: usize) -> (f64, f64) {
    match readers::read(w, Staff::Program(prog), w.people[i].player.id) {
        Some((_, _, f)) => f.now,
        None => file::public_read(w, i),
    }
}

/// The entrants at the map's positions of need who could play for program
/// `prog`: in the portal today and not on hold, from another school, with a
/// season to play at its division, and (below Division I) inside the region
/// its staff works (`recruiting::in_reach`). Each with the centre of the
/// read the tape goes by (`order_read`: your staff's where it has one, else
/// the public's) and whether that read makes him worth a tape; best first.
fn entrants(w: &World, prog: usize, map: &Map) -> Vec<(usize, Position, f64, bool)> {
    let weak = map.weak();
    if weak.is_empty() {
        return Vec::new();
    }
    let div = w.programs[prog].division;
    let mut v: Vec<(usize, Position, f64, bool)> = Vec::new();
    for &i in &w.portal_pending {
        let p = &w.people[i];
        let (Some(e), Some(c)) = (p.cal.portal, p.college) else { continue };
        if p.stage != Stage::College || c == prog || e.entered > w.today || e.on_hold() {
            continue;
        }
        let pos = p.player.position;
        if !weak.iter().any(|x| x.0 == pos)
            || needs::seasons_ahead(w, p, div) == 0
            || !crate::world::recruiting::in_reach(w, prog, i, c)
        {
            continue;
        }
        let (centre, sd) = order_read(w, prog, i);
        let worth = bar(map, pos).is_none_or(|b| centre + PASS_SD * sd >= b);
        v.push((i, pos, centre, worth));
    }
    v.sort_by(|a, b| b.2.same_cmp(&a.2).then(w.people[a.0].player.id.cmp(&w.people[b.0].player.id)));
    v.dedup_by_key(|x| x.0);
    v
}

/// The board on a map, with `read` your staff's read of a man's overall
/// (the screens pass their kept reads, the world its file's). None unless
/// the map is a college's.
pub fn board_on(w: &World, map: &Map, read: &dyn Fn(usize) -> Option<(u8, u8)>) -> Option<Board> {
    let Team::College(prog) = map.team else { return None };
    let entrants = entrants(w, prog, map)
        .into_iter()
        .map(|(i, pos, _, worth)| {
            let r = read(i);
            let mid = r.map(|(lo, hi)| (lo as f64 + hi as f64) / 2.0);
            let fit = mid.zip(bar(map, pos)).is_some_and(|(m, b)| m >= b);
            Entrant { i, pos, read: r, worth, fit }
        })
        .collect();
    Some(Board { needs: map.weak(), entrants })
}

/// Your seat's board as the world draws it: your staff's file, fresh
/// tables. None without a college seat.
pub fn board(w: &World) -> Option<Board> {
    let Some(Staff::Program(prog)) = readers::seat_staff(w) else { return None };
    if !crate::world::ncaa::takes_transfers(&w.programs[prog]) {
        return None;
    }
    let map = needs::seat_map(w)?;
    let staff = readers::seat_staff(w)?;
    board_on(w, &map, &|i| needs::staff_read(w, staff, i).overall)
}

/// College film or portal tape of his: what the tape is for.
fn film(k: Kind) -> bool {
    matches!(k, Kind::CollegeFilm | Kind::PortalFilm)
}

/// Whether your file has his college film or portal tape (anyone of yours,
/// you too).
fn has_film(w: &World, id: u32) -> bool {
    w.scouting.dept.looks.get(&id).is_some_and(|v| v.iter().any(|l| film(l.kind)))
}

/// Whether `who` has watched his college film or portal tape himself.
fn watched_by(w: &World, id: u32, who: u32) -> bool {
    w.scouting.dept.looks.get(&id).is_some_and(|v| v.iter().any(|l| film(l.kind) && l.who == who))
}

/// The coach who watches a position group's portal tape: its position
/// coach, else the side's coordinator.
fn group_coach(w: &World, prog: usize, g: Group) -> Option<usize> {
    let p = &w.programs[prog];
    p.position_coaches.get(g as usize).copied().flatten().or(if g.offense() { p.oc } else { p.dc })
}

/// A man on a staff's list for the portal's tape.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Listed {
    pub(crate) id: u32,
    pub(crate) group: Group,
    /// What the staff knows of him puts him close enough to what it needs
    /// to be worth a tape.
    pub(crate) worth: bool,
    /// Someone there has watched him.
    pub(crate) seen: bool,
}

/// Who of program `prog`'s staff watches whom in a `part` of the day (from
/// and to: 0 to 1 is a whole one), as (reader code, his id), with the men of
/// its `list` best first: the personnel staff (`people`) on the best men
/// nobody there has watched, each staffer's first tape on the best of them;
/// each position coach (never you) on the best of his groups he hasn't
/// watched himself (`by` answers for a man and a reader), a second look on
/// top of the department's. Every program's staff works these hours, yours
/// (`watch`) and the AI's (`recruiting::portal_files`).
pub(crate) fn hours(
    w: &World,
    prog: usize,
    people: &[Personnel],
    list: &[Listed],
    by: &dyn Fn(u32, u32) -> bool,
    part: (f64, f64),
) -> Vec<(u32, u32)> {
    // The personnel staff, by its hours.
    let budget = crate::world::departments::film_budget(w, prog);
    let each: Vec<usize> = people.iter().map(|h| tapes(PERSONNEL_TAPES * pace(h.work) * budget, part)).collect();
    let mut slots: Vec<u32> = Vec::new();
    for t in 0..each.iter().copied().max().unwrap_or(0) {
        for (k, &n) in each.iter().enumerate() {
            if n > t {
                slots.push(PERSONNEL + k as u32);
            }
        }
    }
    let mut out: Vec<(u32, u32)> =
        slots.into_iter().zip(list.iter().filter(|x| x.worth && !x.seen)).map(|(who, x)| (who, x.id)).collect();
    // The position coaches, each over every group he watches for.
    let you = readers::you(w);
    let mut coaches: Vec<(usize, Vec<Group>)> = Vec::new();
    for g in Group::ALL {
        if !list.iter().any(|x| x.group == g) {
            continue;
        }
        let Some(c) = group_coach(w, prog, g).filter(|&c| Some(c) != you) else { continue };
        match coaches.iter_mut().find(|x| x.0 == c) {
            Some(x) => x.1.push(g),
            None => coaches.push((c, vec![g])),
        }
    }
    for (c, groups) in coaches {
        let who = COACH + c as u32;
        let work = readers::reader(w, Staff::Program(prog), who, groups[0] as usize).map_or(10.0, |r| r.work);
        let n = tapes(COACH_TAPES * pace(work), part);
        out.extend(
            list.iter().filter(|x| x.worth && groups.contains(&x.group) && !by(x.id, who)).take(n).map(|x| (who, x.id)),
        );
    }
    out
}

/// Your staff's watching on the entrants at the map's positions of need
/// (`hours`). Every look is dated `d`. `part` is the part of the day's tape
/// this pass watches.
fn watch(w: &mut World, prog: usize, d: Date, map: &Map, part: (f64, f64)) {
    let list: Vec<Listed> = entrants(w, prog, map)
        .into_iter()
        .map(|(i, pos, _, worth)| {
            let id = w.people[i].player.id;
            Listed { id, group: Group::of(pos), worth, seen: has_film(w, id) }
        })
        .collect();
    if list.is_empty() {
        return;
    }
    let people = readers::personnel(w, prog);
    for (who, id) in hours(w, prog, &people, &list, &|id, who| watched_by(w, id, who), part) {
        dept::add(w, id, who, Kind::PortalFilm, d);
    }
}

/// Keeps the board's fits for the portal duty.
fn keep(w: &mut World, prog: usize, board: &Board) {
    let mut fits: Vec<u32> = board.entrants.iter().filter(|e| e.fit).map(|e| w.people[e.i].player.id).collect();
    fits.sort_unstable();
    fits.dedup();
    w.scouting.dept.portal = PortalBoard { program: Some(prog), date: Some(w.today), fits };
}

/// How many days after a man enters staffs still get to the tape they had
/// no hours for, once the window has closed.
const CATCH_UP: i32 = 7;

/// Whether staffs, yours and everyone's (`recruiting::portal_files`), are at
/// the portal's tape on day `d`: each window day, the week after anyone
/// enters, and Mondays while anyone is still in it, for the rooms the
/// spring opens.
pub(crate) fn works(w: &World, d: Date) -> bool {
    let since = d.add(-CATCH_UP);
    let entered = |i: usize| w.people[i].cal.portal.is_some_and(|e| e.entered >= since && e.entered <= d);
    (d.weekday() == crate::calendar::Weekday::Mon && !w.portal_pending.is_empty())
        || crate::world::front_office::college::windows(w).iter().any(|x| x.0 <= d && d <= x.1)
        || w.portal_pending.iter().any(|&i| entered(i))
}

/// The part of a day's tape the night watches: all of it, but the last
/// quarter of a window's opening day at your program, the rest of which was
/// watched through the afternoon (`portal_day::step`).
pub(crate) fn night_part(w: &World, d: Date) -> (f64, f64) {
    if crate::world::portal_day::opening(w, d).is_some() {
        (crate::world::portal_day::TAPE_STEPS.len() as f64 * crate::world::portal_day::TAPE_SHARE, 1.0)
    } else {
        (0.0, 1.0)
    }
}

/// Your program's night on the portal's tape (`dept::college_day`): while
/// the portal is open, on the nights staffs are at it (`works`), your staff
/// watches, then redraws its board.
pub(crate) fn day(w: &mut World, prog: usize, d: Date) {
    if w.portal_market.is_some() && works(w, d) {
        pass(w, prog, d, night_part(w, d));
    }
}

/// One pass of the day's watching and the board drawn after it.
fn pass(w: &mut World, prog: usize, d: Date, part: (f64, f64)) {
    // A service academy takes no transfers (`ncaa::takes_transfers`): its
    // staff spends no hours on the portal's tape.
    if !crate::world::ncaa::takes_transfers(&w.programs[prog]) {
        return;
    }
    let Some(map) = needs::seat_map(w) else { return };
    watch(w, prog, d, &map, part);
    let staff = Staff::Program(prog);
    let board = board_on(w, &map, &|i| needs::staff_read(w, staff, i).overall);
    if let Some(b) = board {
        keep(w, prog, &b);
    }
}

/// A part of an opening day's tape, watched in the afternoon
/// (`portal_day::step`): the same watching `day` does, over a `part` of its
/// hours, while the window is open and men are in the pool.
pub(crate) fn slice(w: &mut World, d: Date, part: (f64, f64)) {
    let Some(Staff::Program(prog)) = readers::seat_staff(w) else { return };
    if w.portal_market.is_none() {
        return;
    }
    pass(w, prog, d, part);
}

/// A save from before lane J11, or a new job while the portal is open
/// (`World::start_career_as`, `market::hired`): the staff's looks at the men
/// in the portal come with the job, and the board is drawn from the file.
pub(crate) fn after_load(w: &mut World) {
    let Some(Staff::Program(prog)) = readers::seat_staff(w) else { return };
    if w.portal_market.is_none()
        || w.scouting.dept.portal.program == Some(prog)
        || !crate::world::ncaa::takes_transfers(&w.programs[prog])
    {
        return;
    }
    crate::world::recruiting::portal_files::hand_over(w, prog);
    if let Some(b) = board(w) {
        keep(w, prog, &b);
    }
}

/// The board's fits for your program's portal duty: (program, sorted ids).
/// Empty until your staff has watched for this program; None without a
/// college seat.
pub(crate) fn fits_for(w: &World) -> Option<(usize, &[u32])> {
    let Some(Staff::Program(prog)) = readers::seat_staff(w) else { return None };
    let b = &w.scouting.dept.portal;
    Some((prog, if b.program == Some(prog) { &b.fits[..] } else { &[] }))
}
