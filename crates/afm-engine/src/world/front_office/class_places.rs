//! What moved the class's places (sanity check hands-on, lane J7; Cain
//! 2026-12-02, "yes"): your board's "places left, your staff's estimate" is
//! worked out fresh each day, so on 20 January it read 18, on the 24th it
//! read 0 with 14 offers out, and six of the 18 could be explained from the
//! screens. Now the number has named parts, your desk keeps what each part
//! was when the day closed, and a dated line says which part moved, by how
//! much and who it was. A yes that waits for a place (`class_room`) is on
//! the needs list, and one letter says so the day it begins.
//!
//! The number is `limit - (men expected back + signees taking a place)`
//! rounded (`room`), less the specialist walk-on places the staff keeps
//! (`held`), held to the yearly signing cap left (`cap_left`), less the
//! scholarship commitments (`committed`). The screens used to cut it off at
//! zero and say nothing of the minus: `Parts::raw` keeps it, so "0 places
//! left" with four commitments held for two places reads "2 over".
//!
//! Each close (4:00 AM, `close_day`) reads the parts and compares them with
//! the last close's, one part at a time in a fixed order (signings,
//! commitments, the men expected to stay or go, the specialists' places,
//! the cap, the limit), so the lines of a day add up to the move of the
//! number exactly. A part that moved writes a line with its men by name:
//! the transfer who signed, the recruit who committed, the men your staff
//! expected to leave who stayed. Lines are kept for the class signing next
//! and dropped when the class rolls over in February.
//!
//! It stays an estimate, since the plan reads each man's chance of leaving
//! (`recruiting::class_chances`). Only your seat's desk keeps it, and
//! nothing in the world reads it: it changes no decision. How it works:
//! `docs/reference/how-it-works/counts.md`, "What moved the class's places".

use crate::calendar::Date;
use crate::world::counts::{self, InClass};
use crate::world::{World, recruiting as rec};

use super::college::{self, class_room, race_ready};

/// Lines kept for one class (proposed, not confirmed).
pub const KEEP_LINES: usize = 60;

/// Men named in one line before "and N more" (proposed, not confirmed).
pub const NAMED: usize = 3;

/// A man's chance of being back moves at least this much (percent points)
/// to count as having moved (proposed, not confirmed).
const MOVED: i32 = 5;

/// Letters kept (the desk keeps a letter 30 days).
const KEEP_ALERTS: usize = 8;

/// The part of the number a line is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Part {
    /// A signing: a transfer or a recruit signed with you and took a place.
    #[default]
    Signed,
    /// A commitment came or went.
    Committed,
    /// Your staff's read of who stays and who goes.
    Stay,
    /// The walk-on places your staff keeps for specialists.
    Held,
    /// The yearly signing cap left.
    Cap,
    /// The roster limit.
    Limit,
}

/// The parts the places are made of at one moment.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Parts {
    /// The class (its fall).
    pub year: i32,
    pub limit: u32,
    /// The men on the roster expected back, a sum of chances.
    pub back: f64,
    /// The signees and signed transfers taking a place, and who they are.
    pub signed: Vec<u32>,
    pub signed_n: u32,
    /// Scholarship commitments, and who they are.
    pub committed: Vec<u32>,
    pub committed_n: u32,
    /// The specialists' walk-on places the plan keeps under the limit.
    pub held: u32,
    /// The yearly signing cap left.
    pub cap_left: u32,
    /// Each man counted in `back` with his chance of being back, percent.
    pub chances: Vec<(u32, u8)>,
}

impl Parts {
    /// The places left, with its minus: the plan's slots less the
    /// commitments held, below zero when the class holds more than it has
    /// places for. Every other count reads this cut off at zero
    /// (`counts::places_left`).
    pub fn raw(&self) -> i32 {
        let room = (self.limit as usize).saturating_sub((self.back + f64::from(self.signed_n)).round() as usize);
        let slots = room.saturating_sub(self.held as usize).min(self.cap_left as usize);
        slots as i32 - self.committed_n as i32
    }

    /// The sum in words, a row each: the roster limit, then what is taken
    /// off it, then the places left (a minus said as "over").
    pub fn sum(&self) -> Vec<(String, i32)> {
        let taken = (self.back + f64::from(self.signed_n)).round() as i32;
        let back = taken - self.signed_n as i32;
        let mut v = vec![
            ("Roster limit".to_string(), self.limit as i32),
            ("Men your staff expects back".to_string(), -back),
            ("Signed, not yet on campus".to_string(), -(self.signed_n as i32)),
        ];
        if self.held > 0 {
            v.push(("Kept for specialist walk-ons".to_string(), -(self.held as i32)));
        }
        let room = (self.limit as i32 - taken - self.held as i32).max(0);
        if (self.cap_left as i32) < room {
            v.push(("Held to the yearly signing cap".to_string(), self.cap_left as i32 - room));
        }
        v.push(("Committed to you".to_string(), -(self.committed_n as i32)));
        v
    }
}

/// One dated line: a part of the number moved.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Line {
    pub date: Date,
    pub part: Part,
    /// How many places it moved the number: below zero places lost.
    pub delta: i32,
    /// The men it names (player ids), the most moved first.
    pub ids: Vec<u32>,
    /// How many more men moved than are named.
    pub more: u32,
}

/// A day the class could no longer take every yes you are waiting on, or
/// not as many as before: the letter's day.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Alert {
    pub date: Date,
    /// The men whose yes waits for a place that day, in board order.
    pub waiting: Vec<u32>,
    /// The places left that day, with its minus.
    pub left: i32,
}

/// What your desk keeps of the class's places.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Book {
    /// The class the lines are about.
    pub year: i32,
    /// The parts at the last close, and its day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<(Date, Parts)>,
    pub lines: Vec<Line>,
    /// The men whose yes waits for a place, and the day each began waiting.
    pub waiting: Vec<(u32, Date)>,
    /// The most men waiting the last letter spoke of: a letter comes only
    /// when more wait than that, and it starts again once nobody waits.
    pub told: u32,
    pub alerts: Vec<Alert>,
    /// The commitments the class has no place for (hands-on J16): the last
    /// of your scholarship commitments on your board, as many as the class
    /// is over its places, as of the last read.
    pub over: Vec<u32>,
    /// The day the class went over, while it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub over_since: Option<Date>,
    /// The men whose yes you took yourself past your staff's plan ("Force
    /// Sign", `college::take_yes`), and whether each opened a place of his
    /// own because the class was full. They hold their places like any
    /// commitment: your staff never tells one there is no place for him.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub forced: Vec<(u32, bool)>,
}

impl Book {
    /// Nothing kept yet (a desk that has not closed a day).
    pub fn is_empty(&self) -> bool {
        *self == Book::default()
    }
}

/// The class signing next's parts at program `j` today.
pub fn read(w: &World, j: usize) -> Parts {
    let o = rec::class_outlook(w, j);
    let whole = o.whole_roster;
    let mut signed = Vec::new();
    for (_, p) in w.people_where(|r| crate::world::scan::Row::is(r.signed, j)) {
        if let Some(s) = rec::signed_ahead(p)
            && s.program == j
            && counts::signee_takes_a_place(p, s.walk_on, whole)
        {
            signed.push(p.player.id);
        }
    }
    let committed: Vec<u32> = counts::class_members(w, j, o.sign_year)
        .into_iter()
        .filter(|m| m.1 == InClass::Committed && !m.2)
        .map(|m| w.people[m.0].player.id)
        .collect();
    let chances = rec::class_chances(w, j).into_iter().map(|(id, c)| (id, (c * 100.0).round() as u8)).collect();
    Parts {
        year: o.sign_year,
        limit: o.limit as u32,
        back: o.back,
        signed_n: o.signed_places as u32,
        signed,
        committed_n: committed.len() as u32,
        committed,
        held: o.held as u32,
        cap_left: o.cap_left.min(u32::MAX as usize) as u32,
        chances,
    }
}

/// The lines that tell how `before` became `now`, one part at a time in
/// the order of the module's docs, so their deltas add up to the move of
/// the number (`Parts::raw`) exactly.
pub fn lines(before: &Parts, now: &Parts, d: Date) -> Vec<Line> {
    let mut out = Vec::new();
    let mut cur = before.clone();
    let mut at = cur.raw();
    let mut step = |cur: &Parts, part: Part, ids: Vec<u32>, more: u32, out: &mut Vec<Line>| {
        let after = cur.raw();
        if after != at {
            out.push(Line { date: d, part, delta: after - at, ids, more });
        }
        at = after;
    };
    // Signings: the men who joined the signed or left it.
    cur.signed_n = now.signed_n;
    let moved = symmetric(&before.signed, &now.signed);
    step(
        &cur,
        Part::Signed,
        moved.iter().take(NAMED).copied().collect(),
        moved.len().saturating_sub(NAMED) as u32,
        &mut out,
    );
    cur.committed_n = now.committed_n;
    let moved = symmetric(&before.committed, &now.committed);
    step(
        &cur,
        Part::Committed,
        moved.iter().take(NAMED).copied().collect(),
        moved.len().saturating_sub(NAMED) as u32,
        &mut out,
    );
    // The men expected to stay or go: those whose chance of being back
    // moved most, a man who left the count at nothing.
    cur.back = now.back;
    let movers = movers(&before.chances, &now.chances);
    step(
        &cur,
        Part::Stay,
        movers.iter().take(NAMED).copied().collect(),
        movers.len().saturating_sub(NAMED) as u32,
        &mut out,
    );
    cur.held = now.held;
    step(&cur, Part::Held, Vec::new(), 0, &mut out);
    cur.cap_left = now.cap_left;
    step(&cur, Part::Cap, Vec::new(), 0, &mut out);
    cur.limit = now.limit;
    step(&cur, Part::Limit, Vec::new(), 0, &mut out);
    out
}

/// The ids in one list and not the other.
fn symmetric(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut v: Vec<u32> = b.iter().filter(|x| !a.contains(x)).copied().collect();
    v.extend(a.iter().filter(|x| !b.contains(x)).copied());
    v
}

/// The men whose chance of being back moved, the most moved first.
fn movers(before: &[(u32, u8)], now: &[(u32, u8)]) -> Vec<u32> {
    let was: std::collections::HashMap<u32, i32> = before.iter().map(|&(i, c)| (i, i32::from(c))).collect();
    let is: std::collections::HashMap<u32, i32> = now.iter().map(|&(i, c)| (i, i32::from(c))).collect();
    let mut v: Vec<(i32, u32)> = was
        .keys()
        .chain(is.keys())
        .copied()
        .collect::<std::collections::BTreeSet<u32>>()
        .into_iter()
        .filter_map(|id| {
            // A man who was never counted and now is, or the reverse, moved
            // by his whole chance.
            let (a, b) = (was.get(&id).copied().unwrap_or(0), is.get(&id).copied().unwrap_or(0));
            ((a - b).abs() >= MOVED).then_some(((a - b).abs(), id))
        })
        .collect();
    v.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
    v.into_iter().map(|x| x.1).collect()
}

/// Your desk's book, when a college seat has one.
pub fn book(w: &World) -> &Book {
    &w.front_office.college.class_places
}

/// A line in words: "Colby Mayberry (transfer from ULM) signed: 1 place
/// less". The men are read from the world today.
pub fn words(w: &World, l: &Line) -> String {
    words_with(w, l, &|_, name| name.to_string())
}

/// `words` with each man's name written by `name` (a screen links it).
pub fn words_with(w: &World, l: &Line, name: &dyn Fn(u32, &str) -> String) -> String {
    let names: Vec<String> = l.ids.iter().map(|&id| name_of(w, id, name)).collect();
    let who = match (names.len(), l.more) {
        (0, _) => String::new(),
        (_, 0) => join(&names),
        (_, m) => format!("{} and {m} more", names.join(", ")),
    };
    let places = |n: i32| format!("{n} {}", if n == 1 { "place" } else { "places" });
    let n = l.delta.abs();
    match (l.part, l.delta < 0) {
        (Part::Signed, true) => format!("{who} signed: {} less", places(n)),
        (Part::Signed, false) => format!("{who} no longer signed with you: {} more", places(n)),
        (Part::Committed, true) => format!("{who} committed: {} less", places(n)),
        (Part::Committed, false) => {
            format!("{who} no longer committed to you (flipped, released or pulled): {} more", places(n))
        }
        (Part::Stay, true) => {
            format!("Your staff now expects {who} to stay, not to go: {} less", places(n))
        }
        (Part::Stay, false) => format!("Your staff now expects {who} to go: {} more", places(n)),
        (Part::Held, true) => format!("Your staff keeps more walk-on places for specialists: {} less", places(n)),
        (Part::Held, false) => format!("Your staff keeps fewer walk-on places for specialists: {} more", places(n)),
        (Part::Cap, true) => format!("The yearly signing cap now binds: {} less", places(n)),
        (Part::Cap, false) => format!("The yearly signing cap binds less: {} more", places(n)),
        (Part::Limit, true) => format!("The roster limit fell: {} less", places(n)),
        (Part::Limit, false) => format!("The roster limit rose: {} more", places(n)),
    }
}

fn join(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [a] => a.clone(),
        [a, b] => format!("{a} and {b}"),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A man's name with what he is to the class: a transfer says where from.
pub fn name_of(w: &World, id: u32, name: &dyn Fn(u32, &str) -> String) -> String {
    let Some(i) = super::index_of(w, id) else { return "A player".to_string() };
    let p = &w.people[i];
    let mine = super::program(w);
    match (p.cal.signed, p.college) {
        (Some(s), Some(c)) if p.stage == crate::world::Stage::College && Some(s.program) == mine && Some(c) != mine => {
            format!("{} (transfer from {})", name(id, &p.name), w.programs[c].name(w.options.names))
        }
        _ => name(id, &p.name),
    }
}

/// The men whose yes waits for a place today: a recruit holding your open
/// offer who would say yes (`race_ready`) and has no place in the class
/// (`class_room`), in your board's order.
fn waiting_now(w: &World, j: usize) -> Vec<u32> {
    let room = class_room(w, j);
    // Each school's line and room once for all of them.
    let _paid = rec::PaidScope::open(w);
    w.front_office
        .college
        .board
        .iter()
        .filter(|t| t.offered.is_some() && t.pulled.is_none() && room.get(&t.id) == Some(&false))
        .map(|t| t.id)
        .filter(|&id| race_ready(w, j, id))
        .collect()
}

/// The men whose yes waits for a place, as of now: the last close's list
/// less anyone who has since committed, signed, been pulled or lost his
/// offer (a list read all day, so it closes the moment a man's case does).
/// With the day each began waiting.
pub fn waiting(w: &World) -> Vec<(u32, Date)> {
    let Some(j) = super::program(w).filter(|&j| w.front_office.college.program == Some(j)) else {
        return Vec::new();
    };
    let desk = &w.front_office.college;
    let ids: Vec<u32> = desk.class_places.waiting.iter().map(|x| x.0).collect();
    let at = super::indices(w, &ids);
    desk.class_places
        .waiting
        .iter()
        .copied()
        .filter(|&(id, _)| {
            let Some(&i) = at.get(&id) else { return false };
            let on = desk.board.iter().any(|t| t.id == id && t.offered.is_some() && t.pulled.is_none());
            on && matches!(
                college::standing(&w.programs, &w.people[i], j),
                college::Standing::Open | college::Standing::CommittedElsewhere
            ) && w.people[i].class_of == desk.class_places.year
        })
        .collect()
}

/// 4:00 AM: the class's places as the day closes. Keeps the day's parts,
/// writes a line for each part that moved since the last close, and notes
/// the men whose yes waits for a place (and the day it got worse).
pub(crate) fn close_day(w: &mut World, d: Date) {
    let Some(j) = super::program(w).filter(|&j| w.front_office.college.program == Some(j)) else { return };
    let now = read(w, j);
    let wait = waiting_now(w, j);
    // A yes that waits on a date of yours is on the needs list with the man
    // and the day; the letter is about a full class or a full plan.
    let told: Vec<u32> = if crate::world::deadlines::yours::held(w, j).all == 0 {
        wait.clone()
    } else {
        let places = college::PlacesToday::read(w, j);
        wait.iter().copied().filter(|&id| places.why(w, id) != Some(college::NoPlace::Held)).collect()
    };
    let left = now.raw();
    let over = over_ids(w, &now);
    let forced = forced(w, now.year);
    let book = &mut w.front_office.college.class_places;
    if book.year != now.year {
        // A new class: its places start their own account.
        *book = Book { year: now.year, ..Default::default() };
    }
    book.forced.retain(|f| forced.contains(f));
    let went_over = book.set_over(over, d);
    if let Some((was, before)) = &book.last
        && *was < d
    {
        let mut new = lines(before, &now, d);
        book.lines.append(&mut new);
        let over = book.lines.len().saturating_sub(KEEP_LINES);
        book.lines.drain(..over);
    }
    book.last = Some((d, now));
    // Who waits, and since when.
    let since: std::collections::HashMap<u32, Date> = book.waiting.iter().copied().collect();
    book.waiting = wait.iter().map(|&id| (id, since.get(&id).copied().unwrap_or(d))).collect();
    book.alert(d, told, left);
    if went_over {
        say_over(w, d);
    }
}

impl Book {
    /// The letter's rule (Claude's pick, Cain's to change): one when your
    /// staff doesn't take every yes you are waiting on, and another only
    /// when more men wait than the last letter spoke of, or when a full
    /// class has places again and the men wait on your word. Nobody
    /// waiting clears it, so the next wait writes again. The men waiting
    /// are kept either way, for the needs list. Returns whether it wrote.
    pub fn alert(&mut self, d: Date, wait: Vec<u32>, left: i32) -> bool {
        if wait.is_empty() {
            self.told = 0;
            return false;
        }
        // The class was full in the last letter and now only your staff's
        // plan stops them: that is your call, so it is worth a letter.
        let yours = left > 0 && self.alerts.last().is_some_and(|a| a.left <= 0);
        if wait.len() as u32 <= self.told && !yours {
            return false;
        }
        self.told = wait.len() as u32;
        self.alerts.push(Alert { date: d, waiting: wait, left });
        let over = self.alerts.len().saturating_sub(KEEP_ALERTS);
        self.alerts.drain(..over);
        true
    }
}

// --- A class over its places (hands-on J16) -----------------------------------------------

/// Who told a commitment there was no place for him.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    /// You (or your staff on your word) before signing day: a call to him
    /// and his family, with time left to find another school.
    You,
    /// His school's staff on signing day, the class left over until then:
    /// your recruiting coordinator at your program, the staff at any other.
    SigningDay,
    /// An AI staff whose class had no place left once it landed a transfer
    /// at his spot (`portal_room`): the call comes in the January window,
    /// and it reads to his family and his coach as the transfer's gain.
    Transfer,
    /// An AI staff in the months before signing day, its class over its
    /// places (`recruiting::tells_him`): he has time to find another school.
    InTime,
    /// An AI staff that wanted a clearly better recruit at his spot in his
    /// place (`recruiting`, `portal_room::moves_on`).
    Better,
}

/// What telling a commitment there is no place costs with his family, in
/// Ground's standing points (proposed, not confirmed): told by you before
/// signing day, half a broken word; on signing day, a broken word
/// (`standing::WORD_BROKEN`). His high school coach takes half.
pub const NO_PLACE_TOLD: f32 = -6.0;
pub const NO_PLACE_SIGNING_DAY: f32 = -12.0;

/// What it leaves of the school's pipeline at his high school (proposed,
/// not confirmed): told in time, 0.92; on signing day, 0.85, as a pulled
/// commitment does.
pub const PIPELINE_TOLD: f64 = 0.92;
pub const PIPELINE_SIGNING_DAY: f64 = 0.85;

impl Book {
    /// Keeps the men the class has no place for; returns whether the class
    /// went over today (it held none before).
    fn set_over(&mut self, over: Vec<u32>, d: Date) -> bool {
        let went = self.over.is_empty() && !over.is_empty();
        self.over_since = if over.is_empty() { None } else { self.over_since.or(Some(d)) };
        self.over = over;
        went
    }
}

/// The men whose yes you took past your staff's plan for the class of
/// `year`, while they are yours: committed, signed or on campus.
pub(crate) fn forced(w: &World, year: i32) -> Vec<(u32, bool)> {
    let book = &w.front_office.college.class_places;
    let Some(j) = super::program(w).filter(|_| book.year == year && !book.forced.is_empty()) else {
        return Vec::new();
    };
    let at = super::indices(w, &book.forced.iter().map(|f| f.0).collect::<Vec<_>>());
    book.forced
        .iter()
        .copied()
        .filter(|(id, _)| {
            use college::Standing::{CommittedHere, Enrolled, SignedHere};
            at.get(id).is_some_and(|&i| {
                matches!(college::standing(&w.programs, &w.people[i], j), CommittedHere | SignedHere | Enrolled)
            })
        })
        .collect()
}

/// You took `id`'s yes past your staff's plan; `opened` when the class was
/// full, so he opened a place of his own.
pub(crate) fn force(w: &mut World, id: u32, opened: bool) {
    let year = rec::next_class(w);
    let book = &mut w.front_office.college.class_places;
    if book.year != year {
        *book = Book { year, ..Default::default() };
    }
    book.forced.retain(|f| f.0 != id);
    book.forced.push((id, opened));
    refresh_over(w);
}

/// The commitments the class has no place for at these parts: as many as
/// the places are below zero (`Parts::raw`), the last of the scholarship
/// commitments in your board's order, the order your staff fills the class
/// in on signing day (commitments first, then your order). A commitment off
/// your board counts after the board's. A man you took past the plan
/// (`forced`) keeps his place, and the place he opened costs no other
/// commitment his.
fn over_ids(w: &World, now: &Parts) -> Vec<u32> {
    let forced = forced(w, now.year);
    let opened = forced.iter().filter(|f| f.1).count() as i32;
    let n = (-now.raw() - opened).max(0) as usize;
    if n == 0 {
        return Vec::new();
    }
    let board = &w.front_office.college.board;
    let mut ids = now.committed.clone();
    ids.retain(|id| !forced.iter().any(|f| f.0 == *id));
    ids.sort_by_key(|id| board.iter().position(|t| t.id == *id).unwrap_or(usize::MAX));
    let cut = ids.len().saturating_sub(n);
    ids.split_off(cut)
}

/// The commitments your class has no place for, as of now: the last read's
/// men still committed to you (a man told, flipped or signed is out of it
/// the moment he is). Empty without a college seat with a desk.
pub fn over(w: &World) -> Vec<u32> {
    let Some(j) = super::program(w).filter(|&j| w.front_office.college.program == Some(j)) else {
        return Vec::new();
    };
    let book = &w.front_office.college.class_places;
    let at = super::indices(w, &book.over);
    book.over
        .iter()
        .copied()
        .filter(|id| {
            at.get(id).is_some_and(|&i| {
                college::standing(&w.programs, &w.people[i], j) == college::Standing::CommittedHere
                    && w.people[i].class_of == book.year
            })
        })
        .collect()
}

/// Reads the men without a place again now (after a commitment ends by your
/// hand: telling one man, or pulling another, makes room).
pub(crate) fn refresh_over(w: &mut World) {
    let Some(j) = super::program(w).filter(|&j| w.front_office.college.program == Some(j)) else { return };
    let now = read(w, j);
    let over = over_ids(w, &now);
    let d = w.today;
    let book = &mut w.front_office.college.class_places;
    if book.year != now.year {
        return;
    }
    if book.set_over(over, d) {
        say_over(w, d);
    }
}

/// The inbox's line the day the class goes over, naming the men.
fn say_over(w: &mut World, d: Date) {
    let ids = w.front_office.college.class_places.over.clone();
    let at = super::indices(w, &ids);
    let mut who = Vec::new();
    let mut names = Vec::new();
    for id in &ids {
        if let Some(&i) = at.get(id) {
            who.push(i);
            let p = &w.people[i];
            names.push(format!("{} ({})", p.name, p.player.position.name()));
        }
    }
    if names.is_empty() {
        return;
    }
    let n = names.len();
    let text = format!(
        "Your class is {n} over its places, your staff's estimate: {} {} no place. It's yours to settle: make room, or tell {}. Left to signing day, your recruiting coordinator tells {}.",
        join(&names),
        if n == 1 { "has" } else { "have" },
        if n == 1 { "him yourself" } else { "them yourself" },
        if n == 1 { "him" } else { "them" },
    );
    super::tell_about(w, d, text, false, &who);
}

/// A signing morning with your class over its places (J16): your recruiting
/// coordinator tells the men without a place, the last of your commitments
/// on your board (`over_ids` on today's read), before the letters land.
/// Returns their ids for your desk (`college::after_stage`). Nothing when
/// the class signing that day isn't the one your board shows.
pub(crate) fn tell_the_last(w: &mut World, sign_year: i32) -> Vec<u32> {
    let Some(j) = super::program(w).filter(|&j| w.front_office.college.program == Some(j)) else {
        return Vec::new();
    };
    if rec::next_class(w) != sign_year {
        return Vec::new();
    }
    let now = read(w, j);
    let ids = over_ids(w, &now);
    let at = super::indices(w, &ids);
    let d = w.today;
    let mut told = Vec::new();
    for id in ids {
        let Some(&i) = at.get(&id) else { continue };
        if w.people[i].cal.commit.is_some_and(|c| c.0 == j) {
            no_place(w, i, j, d, Told::SigningDay);
            // His offer is off your board before the letters land, so the
            // day doesn't offer him again.
            if let Some(t) = w.front_office.college.board.iter_mut().find(|t| t.id == id) {
                t.pulled = Some(d);
                t.priority = false;
                t.seen = college::Standing::Open;
            }
            told.push(id);
        }
    }
    told
}

/// A commitment ended for want of a place in program `j`'s class (J16):
/// he hears it from the school, his commitment and its offer end, and he is
/// free to sign elsewhere. Every program runs on it: you before signing day
/// (`college::pull` on a man without a place), and every staff, yours
/// included, on signing day (`recruiting::run_signing_stage`). The news
/// says the school had no place for him, never that he flipped; his family
/// and his high school coach remember how and when they heard it (Ground's
/// standing, your seat only), and the school's pipeline at his high school
/// cools.
pub(crate) fn no_place(w: &mut World, i: usize, j: usize, d: Date, told: Told) {
    use crate::calendar::{Event, Kind, Level, Loudness};
    use crate::world::ground::{people as gp, standing};
    let school = w.program_name(j).to_string();
    let p = &mut w.people[i];
    let stars = rec::recruiting_stars(p);
    p.cal.commit = None;
    p.cal.offers.retain(|&x| x != j);
    p.cal.early_offers.retain(|o| o.0 != j);
    let age = p.row_age();
    let (id, name, pos, hs) = (p.player.id, p.name.clone(), p.player.position, p.hs);
    p.note(match told {
        Told::You => format!(
            "At {age} {school}'s head coach called him and his family: the class had no place left for him, and his commitment ended."
        ),
        Told::SigningDay => {
            format!("At {age}, on signing day, {school} told him its class had no place left for him, and his commitment ended.")
        }
        Told::Transfer => format!(
            "At {age} {school} told him it no longer had a place for him: it had taken a transfer at his position, and his commitment ended."
        ),
        Told::InTime => format!(
            "At {age} {school}'s staff called: its class had no place left for him, and his commitment ended with time to find another school."
        ),
        Told::Better => format!(
            "At {age} {school}'s staff told him to look around: it wanted another recruit at his position, and his commitment ended."
        ),
    });
    w.log.decommits += 1;
    w.log.no_place += 1;
    w.log.blue_broken += (stars >= 4) as u32;
    let keep = match told {
        Told::You | Told::InTime => PIPELINE_TOLD,
        Told::SigningDay | Told::Transfer | Told::Better => PIPELINE_SIGNING_DAY,
    };
    if let Some(e) = w.programs[j].hs_pipeline.get_mut(&hs) {
        e.0 *= keep;
    }
    if stars >= 3 {
        w.calendar.post(
            Event::new(
                d,
                Level::Recruiting,
                Kind::Commitment,
                Loudness::Small,
                match told {
                    Told::Transfer => format!(
                        "{school} tells {stars}-star {pos} commit {name} it has no place for him after landing a transfer at his position."
                    ),
                    Told::Better => {
                        format!("{school} moves on from {stars}-star {pos} commit {name} for another recruit at his position.")
                    }
                    _ => format!("{school} has no place in its class for {stars}-star {pos} commit {name}."),
                },
            )
            .program(j)
            .person(id, &name),
        );
    }
    if super::program(w) == Some(j) {
        super::signing_day::told(w, id, d);
    }
    if standing::seat_program(w) == Some(j) {
        let (by, words) = match told {
            Told::You | Told::InTime => {
                (NO_PLACE_TOLD, format!("You told us yourself there was no place for {name}, and left us time."))
            }
            Told::SigningDay => (
                NO_PLACE_SIGNING_DAY,
                format!("You had no place for {name} on signing day, and sent your coordinator to say it."),
            ),
            Told::Transfer => {
                (NO_PLACE_SIGNING_DAY, format!("You dropped {name} the day a transfer at his position said yes."))
            }
            Told::Better => (NO_PLACE_SIGNING_DAY, format!("You dropped {name} for another recruit at his position.")),
        };
        let fam = gp::family_of(w, i);
        standing::grant(w, j, fam, by, Some(words.clone()), d);
        if let Some(c) = gp::head_coach_of(w, hs) {
            standing::grant(w, j, c, by / 2.0, Some(words), d);
        }
    }
}
