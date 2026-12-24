//! What your staff did in your name (hands-on sanity check J10). A duty you
//! hand to your staff acts inside the daily step and, before this store,
//! left no record: a staff that signed four transfers in six days reached
//! you as four lines under other schools' news. Now every place a staff
//! held duty acts for your team writes one [`Act`]: who it was about, what
//! was done, the staff's reason in its own words (its read of the man as a
//! range, so you can judge its eye) and a door to the screen where you can
//! still do something about it. The morning letter (`lane_core/mail/
//! report.rs`), the duties panel ("Who runs what") and the recap for days
//! away read the one list.
//!
//! Nothing here changes a result: it only watches. No money is named by the
//! game (an NIL move links to the NIL desk). The sizes (the year the list is
//! kept) were agreed by Cain on 2026-12-03.

use super::{Duty, Owner};
use crate::calendar::Date;
use crate::world::World;
use crate::world::needs;
use crate::world::scouting::readers;

/// How long an act stays on the list: a season and a little over (the list
/// is trimmed once a day; agreed by Cain, 2026-12-03).
pub const KEEP_DAYS: i32 = 400;

/// The most acts kept, the oldest dropped first (a busy portal window can
/// write fifty a week).
pub const KEEP_ACTS: usize = 600;

/// Where you can still do something about an act: a screen's name (the
/// sidebar's `go`) and what is there to do.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Door {
    pub screen: String,
    pub text: String,
}

impl Door {
    pub fn to(screen: &str, text: &str) -> Door {
        Door { screen: screen.into(), text: text.into() }
    }
}

/// One thing your staff did for you.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Act {
    pub date: Date,
    pub duty: Duty,
    /// The man it was about (id and name), if one.
    pub who: Option<(u32, String)>,
    /// What was done, in a sentence.
    pub what: String,
    /// His reason: the staff's own read of the man.
    pub why: String,
    pub door: Door,
    /// The man it let go for it (a waiver claim's release), if one; last,
    /// so older saves read with none.
    #[serde(default)]
    pub gone: Option<(u32, String)>,
}

/// The list, oldest first.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Report {
    pub acts: Vec<Act>,
}

impl Report {
    /// The acts dated `d`.
    pub fn on(&self, d: Date) -> impl Iterator<Item = &Act> {
        self.acts.iter().filter(move |a| a.date == d)
    }

    /// The acts dated `from..=to`, oldest first.
    pub fn between(&self, from: Date, to: Date) -> impl Iterator<Item = &Act> {
        self.acts.iter().filter(move |a| a.date >= from && a.date <= to)
    }
}

/// Whether NFL club `t` is your club and `d` is held by your staff.
fn staff_club(w: &World, t: usize, d: Duty) -> bool {
    super::seat_head_club(w, t) && w.front_office.owner(d) == Owner::Staff
}

/// Whether college program `p` is yours and `d` is held by your staff.
fn staff_program(w: &World, p: usize, d: Duty) -> bool {
    w.career.is_some() && w.seat_program(p) && w.seat_head() && w.front_office.owner(d) == Owner::Staff
}

/// Your staff's read of person `i`, in words: "your staff reads him 71 to
/// 76", or that nobody has looked. The range is what the staff's eye makes
/// of him, never his true rating.
pub fn read_words(w: &World, i: usize) -> String {
    let read = readers::seat_staff(w).and_then(|s| needs::staff_read(w, s, i).overall);
    match read {
        Some((lo, hi)) if lo == hi => format!("your staff reads him {lo}"),
        Some((lo, hi)) => format!("your staff reads him {lo} to {hi}"),
        None => "nobody of yours has a read on him yet".to_string(),
    }
}

/// Writes one act, with the person's name taken from the people list.
/// Callers have already shown the duty is your staff's (`club`, `program`).
fn write(w: &mut World, d: Duty, who: Option<usize>, what: String, why: String, door: Door) {
    write_swap(w, d, who, None, what, why, door);
}

/// `write` with the man let go for it.
fn write_swap(w: &mut World, d: Duty, who: Option<usize>, gone: Option<usize>, what: String, why: String, door: Door) {
    let who = who.map(|i| (w.people[i].player.id, w.people[i].name.clone()));
    let gone = gone.map(|i| (w.people[i].player.id, w.people[i].name.clone()));
    let date = w.today;
    let log = &mut w.front_office.report.acts;
    // The same thing is told once a day.
    if log.iter().rev().take(60).any(|a| a.date == date && a.duty == d && a.what == what && a.who == who) {
        return;
    }
    log.push(Act { date, duty: d, who, gone, what, why, door });
    if log.len() > KEEP_ACTS {
        let cut = log.len() - KEEP_ACTS;
        log.drain(..cut);
    }
}

/// Your staff acted for NFL club `t` on duty `d`; nothing is written unless
/// `t` is your club and the duty is your staff's.
pub(crate) fn club(w: &mut World, t: usize, d: Duty, who: Option<usize>, what: String, why: String, door: Door) {
    if staff_club(w, t, d) {
        write(w, d, who, what, why, door);
    }
}

/// The same with the man your staff let go for it, so the letter names who
/// came and who left side by side (a waiver claim at a full 53).
#[allow(clippy::too_many_arguments)]
pub(crate) fn club_swap(
    w: &mut World,
    t: usize,
    d: Duty,
    who: Option<usize>,
    gone: Option<usize>,
    what: String,
    why: String,
    door: Door,
) {
    if staff_club(w, t, d) {
        write_swap(w, d, who, gone, what, why, door);
    }
}

/// The same for college program `p`.
pub(crate) fn program(w: &mut World, p: usize, d: Duty, who: Option<usize>, what: String, why: String, door: Door) {
    if staff_program(w, p, d) {
        write(w, d, who, what, why, door);
    }
}

/// The same for an act your standing word asks of your staff whoever holds
/// the duty (the coordinator's fill switch on the board).
pub(crate) fn program_standing(
    w: &mut World,
    p: usize,
    d: Duty,
    who: Option<usize>,
    what: String,
    why: String,
    door: Door,
) {
    if w.career.is_some() && w.seat_program(p) && w.seat_head() {
        write(w, d, who, what, why, door);
    }
}

/// The same for your high school: the squads duty has no club or program.
pub(crate) fn school(w: &mut World, d: Duty, who: Option<usize>, what: String, why: String, door: Door) {
    if w.career.is_some() && w.seat_head() && w.front_office.owner(d) == Owner::Staff {
        write(w, d, who, what, why, door);
    }
}

/// A word you left to your staff from a letter ("Leave it to the position
/// coaches", hands-on J13): written whenever you have a seat, since the
/// answer was yours that day, not a standing duty.
pub(crate) fn players(w: &mut World, i: usize, what: String, why: String, door: Door) {
    if w.career.is_some() {
        write(w, Duty::Players, Some(i), what, why, door);
    }
}

/// What your staff installed for the season when your answers at the
/// install meeting didn't cover it (hands-on J18): written whenever you
/// hold a head coach's seat, since the install is no standing duty.
pub(crate) fn install(w: &mut World, what: String, why: String, door: Door) {
    if w.career.is_some() && w.seat_head() {
        write(w, Duty::Install, None, what, why, door);
    }
}

/// Drops what is past its keep (once a day, from the front office's day).
pub(crate) fn trim(w: &mut World, today: Date) {
    let cut = today.add(-KEEP_DAYS);
    w.front_office.report.acts.retain(|a| a.date >= cut);
}

/// Why your staff took a transfer: its read of him, and whether he stood
/// on its portal board (the men its own tape calls fits at the positions of
/// need, `portal_tape`).
pub fn portal_why(w: &World, i: usize, id: u32) -> String {
    let on_board =
        crate::world::scouting::portal_tape::fits_for(w).is_some_and(|(_, ids)| ids.binary_search(&id).is_ok());
    let pos = w.people[i].player.position.name();
    if on_board {
        format!("{}, at or above the bar for your {pos} room, and he was on its portal board", read_words(w, i))
    } else {
        format!("{} and your {pos} room has a place for him", read_words(w, i))
    }
}

/// Why your staff had a recruit visit: its read of him and where he stands
/// with you (your offer out, or only the staff's interest).
pub fn visit_why(w: &World, i: usize, j: usize) -> String {
    let offered = w.people[i].cal.offers.contains(&j);
    let tail = if offered {
        "and your offer is already out to him"
    } else {
        "and he is on your staff's list of recruits worth a visit"
    };
    format!("{} {tail}", read_words(w, i))
}
