//! Your staff works the pile of leads (screen gaps of 2026-12-22, gap 12):
//! every name anyone gives you is a lead, so by your first winter a staff
//! holds two or three thousand of them, most with not one blank filled and
//! many only names from the paper. A real staff doesn't hand that pile to
//! its head coach. Its personnel staff pulls each name's reel and sorts it
//! against your level, the way it skims the film kids send in (NR7,
//! `scouting/reach.rs`), and brings you a short list with a reason for each.
//!
//! - **The sort** (`monday`): each Monday, after the kids who reached out,
//!   your free personnel staffers skim your leads' reels with the time they
//!   have left (`reach::skims`), each read by his own eye the way he reads a
//!   kid who reached out (`reach::sort_one`, by your instruction: the best
//!   now or projection). The vouched-for names go first (a person on your
//!   ground told you), then the rest, the paper's names last, newest first
//!   in each. A sort keeps half a year (`STALE`): then the kid has new film
//!   and goes back in the pile. A reel is online from 2008 (the film rules'
//!   year); before it a lead waits for his tape. Only high schoolers are
//!   sorted: a junior college mover comes with his coach's word.
//! - **The short list** (`short_list`): the leads whose reels cleared your
//!   level, best first by the staff's claim, then (on projection) the
//!   projections, then the ones your next class needs at their spot, then
//!   where the read places him in his class. Each comes with its reasons in
//!   words: the staff's read, who told you and his record, your class's need
//!   at his spot, and the clock before every staff sees him.
//! - **The full tapes**: each Monday the staffers with full tapes left
//!   watch the short list's first names your file has no tape of (a film
//!   look, which fills the lead's tape blank).
//!
//! Your seat only: the AI's ground keeps no leads. Every size is the
//! build's pick, proposed, not confirmed.

use super::leads::{self, How, Lead};
use crate::calendar::{Date, short_text};
use crate::same::Same;
use crate::world::folk::tips;
use crate::world::scouting::reach;
use crate::world::scouting::readers::{self, PERSONNEL};
use crate::world::scouting::{Kind, dept};
use crate::world::{Stage, World, recruiting};

/// The short list's length: about what a coordinator walks his head coach
/// through in one meeting.
pub const SHORT: usize = 12;
/// Days a sort holds before the kid's new film puts him back in the pile.
pub const STALE: i32 = 182;
/// The year a kid's reel is online for any staff to pull (Hudl's, the film
/// rules' year: `dept::college_day`).
pub const REEL_YEAR: i32 = 2008;

/// One lead's sort: who read his reel and when, and the claim his read
/// makes at your level (None: below your level's floor).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Sort {
    pub kid: u32,
    pub on: Date,
    /// The staffer (`PERSONNEL` + his place).
    pub by: u32,
    /// 0 worth a look, 1 can play for you, 2 a sure thing.
    pub claim: Option<u8>,
    /// On what he'll be, not what his film shows today.
    pub projected: bool,
    /// Where the read places him in his class, 0-1.
    pub at: f32,
}

/// The staff's claims in its own words.
pub const CLAIM_WORDS: [&str; 3] = ["worth a look", "can play for you", "a sure thing"];

/// A lead's sort, if your staff has read his reel.
pub fn of(w: &World, kid: u32) -> Option<&Sort> {
    let v = &w.ground.sorts;
    v.binary_search_by_key(&kid, |s| s.kid).ok().map(|k| &v[k])
}

fn put(w: &mut World, s: Sort) {
    let v = &mut w.ground.sorts;
    match v.binary_search_by_key(&s.kid, |x| x.kid) {
        Ok(k) => v[k] = s,
        Err(k) => v.insert(k, s),
    }
}

/// Whether a lead can be sorted: a high schooler, in the years a reel is
/// online.
fn sortable(w: &World, i: usize) -> bool {
    w.year >= REEL_YEAR && matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool)
}

/// Where the pile stands today: open leads, sorted, cleared your level,
/// below it, and waiting (not yet read, or no reel to read).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub open: usize,
    pub sorted: usize,
    pub cleared: usize,
    pub below: usize,
    pub waiting: usize,
    /// Of the waiting, the ones with no reel to sort (a junior college
    /// mover, or before reels were online).
    pub no_reel: usize,
}

pub fn count(w: &World) -> Count {
    let mut c = Count::default();
    for l in leads::open(w) {
        let Some(i) = crate::world::scouting::place(w, l.kid) else { continue };
        c.open += 1;
        match of(w, l.kid) {
            Some(s) => {
                c.sorted += 1;
                if s.claim.is_some() {
                    c.cleared += 1;
                } else {
                    c.below += 1;
                }
            }
            None => {
                c.waiting += 1;
                if !sortable(w, i) {
                    c.no_reel += 1;
                }
            }
        }
    }
    c
}

/// Monday: your free personnel staffers sort the pile with the time the
/// kids who reached out left them (`time`: each staffer's place, the reels
/// he has time to skim and the full tapes he has left), then watch the
/// short list's first full tapes.
pub(crate) fn monday(w: &mut World, prog: usize, d: Date, time: &[(usize, usize, usize)]) {
    if leads::seat(w) != Some(prog) || time.is_empty() {
        return;
    }
    let staff = readers::personnel(w, prog);
    // The pile in the order your staff works it.
    let mut todo: Vec<(u8, u8, i32, u32, usize)> = leads::open(w)
        .into_iter()
        .filter_map(|l| {
            let i = crate::world::scouting::place(w, l.kid)?;
            if !sortable(w, i) {
                return None;
            }
            let stale = match of(w, l.kid) {
                None => 0,
                Some(s) if s.on.days_to(d) >= STALE => 1,
                Some(_) => return None,
            };
            Some((stale, order(l), -l.since.0, l.kid, i))
        })
        .collect();
    todo.sort();
    if !todo.is_empty() {
        leads::classes(w);
    }
    let look = w.scouting.dept.reach_look;
    let level = tips::rank(w.programs[prog].division);
    let played = recruiting::hs_played(w);
    let mut left: Vec<(usize, usize)> = time.iter().map(|&(k, s, _)| (k, s)).collect();
    let mut turn = 0usize;
    let mut out = Vec::new();
    for &(_, _, _, kid, i) in &todo {
        let Some(f) = (0..left.len()).map(|x| (turn + x) % left.len()).find(|&f| left[f].1 > 0) else { break };
        turn = f + 1;
        left[f].1 -= 1;
        let k = left[f].0;
        let Some(s) = staff.get(k) else { continue };
        let r = reach::sort_one(w, s, i, look, level, &played);
        out.push(Sort {
            kid,
            on: d,
            by: PERSONNEL + k as u32,
            claim: r.as_ref().map(|r| r.claim),
            projected: r.as_ref().is_some_and(|r| r.projected),
            at: r.as_ref().map_or(0.0, |r| r.at as f32),
        });
    }
    for s in out {
        put(w, s);
    }
    // The short list's first full tapes, by whoever has one left (the one
    // who sorted him first).
    let mut tapes: Vec<(usize, usize)> = time.iter().map(|&(k, _, t)| (k, t)).filter(|x| x.1 > 0).collect();
    if tapes.is_empty() {
        return;
    }
    for p in short_list(w) {
        if tapes.iter().all(|t| t.1 == 0) {
            break;
        }
        if reach::filmed(w, p.kid) {
            continue;
        }
        let by = p.sort.by.saturating_sub(PERSONNEL) as usize;
        let f = tapes.iter().position(|t| t.0 == by && t.1 > 0).or_else(|| tapes.iter().position(|t| t.1 > 0));
        let Some(f) = f else { break };
        tapes[f].1 -= 1;
        dept::add(w, p.kid, PERSONNEL + tapes[f].0 as u32, Kind::HsFilm, d);
    }
}

/// The pile's order: a name a person on your ground gave you first, the
/// one he vouched for most first; the paper's names last.
fn order(l: &Lead) -> u8 {
    if l.how == How::Paper {
        return 9;
    }
    if l.from.is_some() || l.tipper.is_some() {
        return 2 - l.claim.unwrap_or(0).min(2);
    }
    5
}

/// A lead on the short list, with what puts him there.
#[derive(Clone, Debug)]
pub struct Pick {
    pub kid: u32,
    pub i: usize,
    pub sort: Sort,
    /// Your next class's places left at his spot, when he is in it.
    pub need: Option<usize>,
}

/// The leads whose reels cleared your level, best first (`SHORT` of them).
pub fn short_list(w: &World) -> Vec<Pick> {
    let mut v = cleared(w);
    v.truncate(SHORT);
    v
}

/// Every lead whose reel cleared your level, in the short list's order.
pub fn cleared(w: &World) -> Vec<Pick> {
    let Some(prog) = leads::seat(w) else { return Vec::new() };
    let outlook = crate::world::front_office::college::outlook(w, prog);
    let next = outlook.sign_year;
    let projection = w.scouting.dept.reach_look == dept::Look::Projection;
    let mut v: Vec<Pick> = leads::open(w)
        .into_iter()
        .filter_map(|l| {
            let s = of(w, l.kid)?.clone();
            s.claim?;
            let i = crate::world::scouting::place(w, l.kid)?;
            let p = &w.people[i];
            let need = (p.class_of == next).then(|| outlook.need[p.player.position.index()]);
            Some(Pick { kid: l.kid, i, sort: s, need })
        })
        .collect();
    v.sort_by(|a, b| {
        let claim = |p: &Pick| p.sort.claim.unwrap_or(0);
        let proj = |p: &Pick| (projection && p.sort.projected) as u8;
        // A kid in your next class at a spot it has filled goes after the
        // rest of his claim.
        let fits = |p: &Pick| match p.need {
            Some(0) => 0u8,
            Some(_) => 2,
            None => 1,
        };
        claim(b)
            .cmp(&claim(a))
            .then(proj(b).cmp(&proj(a)))
            .then(fits(b).cmp(&fits(a)))
            .then(b.sort.at.same_cmp(&a.sort.at))
            .then(a.kid.cmp(&b.kid))
    });
    v
}

/// Why he is on the short list, in your staff's words, most telling first:
/// the read of his reel, who told you, your class's need at his spot, and
/// how long before every staff sees him.
pub fn reasons(w: &World, p: &Pick) -> Vec<String> {
    let mut out = Vec::new();
    let q = &w.people[p.i];
    let prog = leads::seat(w);
    let staff = prog.map(|j| readers::personnel(w, j)).unwrap_or_default();
    let who = staff
        .get(p.sort.by.saturating_sub(PERSONNEL) as usize)
        .map_or("Your personnel staff".to_string(), |s| s.name.clone());
    let claim = CLAIM_WORDS[p.sort.claim.unwrap_or(0).min(2) as usize];
    out.push(if p.sort.projected {
        format!("{who} read his reel: {claim} on what he'll be ({}).", short_text(p.sort.on))
    } else {
        format!("{who} read his reel: {claim} ({}).", short_text(p.sort.on))
    });
    if let Some(l) = leads::lead(w, p.kid) {
        let told = l.claim.map(|c| tips::CLAIMS[c.min(2) as usize].to_lowercase());
        let line = match (l.from, &l.tipper) {
            (Some(t), _) => {
                let rec = leads::record_words(w, t);
                match told {
                    Some(c) => format!("{} told you {c}; {rec}.", super::people::name(w, t)),
                    None => format!("{} gave you his name; {rec}.", super::people::name(w, t)),
                }
            }
            (None, Some(t)) => format!("{t}'s tip: {}.", told.unwrap_or_else(|| "worth a look".into())),
            _ if l.how == How::Paper => "Only a name from the paper so far: every staff has it.".into(),
            _ => format!("He {}.", l.how.words()),
        };
        out.push(line);
    }
    let pos = q.player.position.name();
    match p.need {
        Some(0) => out.push(format!("Your {} class has its {pos} places filled.", q.class_of)),
        Some(n) => out.push(format!(
            "Your {} class has {n} {} left at {pos}.",
            q.class_of,
            if n == 1 { "place" } else { "places" }
        )),
        None => {}
    }
    if let Some(c) = super::window::read(w, p.kid)
        && let (Some(e), Some(days)) = (c.next(), c.days())
    {
        let place = super::window::place(w, e);
        out.push(if days <= 0 {
            format!("Every staff has what {place} showed today.")
        } else {
            format!("Every staff sees him at {place}: {days} {} left.", if days == 1 { "day" } else { "days" })
        });
    }
    out
}

/// A sort in words, for the table: "Can play for you", "Below your level",
/// "Not sorted yet", "No reel to sort".
pub fn words(w: &World, kid: u32) -> (&'static str, &'static str) {
    match of(w, kid) {
        Some(s) => match s.claim {
            Some(2) => ("sure", "A sure thing"),
            Some(1) => ("play", "Can play for you"),
            Some(_) => ("look", "Worth a look"),
            None => ("below", "Below your level"),
        },
        None => match crate::world::scouting::place(w, kid) {
            Some(i) if sortable(w, i) => ("waiting", "Not sorted yet"),
            _ => ("none", "No reel to sort"),
        },
    }
}
