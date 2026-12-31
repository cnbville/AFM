//! The portal's opening day (sanity check J8, Cain 2026-12-02: "one live
//! day per window"): the day an era's window opens is a day you play, like
//! signing day. The office hour opens the window (`clock::office`,
//! `recruiting::portal_open`): the men of yours who want out each ask to
//! see you (`recruiting::ask_first`), and the day's entrants are in the
//! pool. The game stands there ([`OPENS`], a live moment of its own), and
//! again at the evening ([`EVENING`]), and the board between them is the
//! game's own (`crates/afm-game/src/lane_portalday.rs`).
//!
//! What this file owns: which days are opening days, the six hours a day
//! has for the men who ask to see you, who means most to the team, and the
//! two moves on the board that change a talk (see him today, let him go).
//! Handing a talk to his position coach is the meeting's own hand-off.
//!
//! Real life: a head coach cannot see thirty-six men in a day, and the
//! hours are the limit: who you see first is the decision. Six talks on the
//! opening day is `ask_first`'s own number (three a day after it, Cain
//! 2026-12-18), and the hours below were agreed by Cain (2026-12-03). The windows come from each era's rule book
//! (`calendar::rules`); the eras with no window (before 2018, 2018-21's
//! open portal) have no opening day. The AI's staffs run the day through
//! the same functions: every one of their players decides on his own day
//! (`recruiting::intents_day`), with no board.

use std::cmp::Reverse;

use crate::calendar::Date;
use crate::calendar::rules::TransferRule;
use crate::player::PlayingTime;

use super::World;
use super::clock::{self, PortalWindow};
use super::folk::scene::{self, Kind, Scene};
use super::folk::talks::Subject;
use super::recruiting;

/// The live moment at the office hour, when the window opens.
pub const OPENS: &str = "The transfer portal opens";
/// The live moment at 7 PM on your clock, when the day closes.
pub const EVENING: &str = "Portal day: the evening";

/// What a talk you let go of says it came to.
pub const LET_GO: &str = "You told him you wouldn't stand in his way. There was no talk.";

/// The six hours a day has for the men who ask to see you, minutes after
/// your local midnight: 11 AM, noon, 2, 3, 4 and 5 PM (agreed by Cain
/// 2026-12-03). The first is an hour after the office hour opens the window
/// anywhere in the country.
pub const HOURS: [u16; 6] = [11 * 60, 12 * 60, 14 * 60, 15 * 60, 16 * 60, 17 * 60];

/// Which window opens, and when it closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opening {
    pub name: &'static str,
    pub close: Date,
}

/// Whether `d` is the first day of a window at your college program: the
/// winter window of the season just played and the spring window of the
/// one before (`clock::office`), in the eras with windows. None for any
/// other seat.
pub fn opening(w: &World, d: Date) -> Option<Opening> {
    super::front_office::program(w)?;
    let on = |season: i32, want: PortalWindow| {
        let rule = clock::transfer_rule_of(w, season);
        if !matches!(rule, TransferRule::Windows | TransferRule::January) {
            return None;
        }
        clock::portal_windows(season, rule).into_iter().find(|x| x.2 == want && x.0 == d).map(|x| Opening {
            name: if want == PortalWindow::Winter { "winter window" } else { "spring window" },
            close: x.1,
        })
    };
    on(w.year, PortalWindow::Winter).or_else(|| on(w.year - 1, PortalWindow::Spring))
}

/// The windows of the season just played and the seasons around it at your
/// college program: each one's first and last day and its name, in the eras
/// with windows.
fn windows(w: &World) -> Vec<(Date, Date, &'static str)> {
    if super::front_office::program(w).is_none() {
        return Vec::new();
    }
    let mut v: Vec<(Date, Date, &'static str)> = (w.year - 1..=w.year + 1)
        .map(|s| (s, clock::transfer_rule_of(w, s)))
        .filter(|(_, rule)| matches!(rule, TransferRule::Windows | TransferRule::January))
        .flat_map(|(s, rule)| clock::portal_windows(s, rule))
        .filter_map(|(open, close, which)| match which {
            PortalWindow::Winter => Some((open, close, "winter window")),
            PortalWindow::Spring => Some((open, close, "spring window")),
            _ => None,
        })
        .collect();
    v.sort();
    v
}

/// The next opening day after today (or today's own), up to a year or so
/// ahead: its date and the window's name.
pub fn next_opening(w: &World) -> Option<(Date, &'static str)> {
    windows(w).into_iter().find(|x| x.0 >= w.today && x.0 < w.today.add(400)).map(|x| (x.0, x.2))
}

/// The window open today past its opening day: the day it opened, its last
/// day and its name. The opening day itself has the board (`opening`).
pub fn open_now(w: &World) -> Option<(Date, Opening)> {
    let x = windows(w).into_iter().find(|x| x.0 < w.today && w.today <= x.1)?;
    Some((x.0, Opening { name: x.2, close: x.1 }))
}

/// The men of yours who asked to see you about leaving and have not
/// decided, best first by what they mean to the team (their talks are
/// booked in that order, `recruiting::ask_first`).
pub fn asked(w: &World) -> Vec<usize> {
    let mut v: Vec<usize> = w.portal_intents.iter().filter_map(|t| super::folk::person(w, t.id())).collect();
    v.sort_by_key(|&i| (worth(w, i), i));
    v
}

/// The day of his talk with you, while it waits.
pub fn talk_day(w: &World, id: u32) -> Option<Date> {
    recruiting::intent_days(w, id).map(|x| x.0)
}

/// How many of your men decide on `d`: in or staying.
pub fn deciding_on(w: &World, d: Date) -> usize {
    w.portal_intents.iter().filter(|t| recruiting::intent_days(w, t.id()).is_some_and(|x| x.1 == d)).count()
}

/// The steps of a window's first day the staffs' tape is watched in, three
/// quarters of the day's hours: 1 PM, 4 PM and 6 PM Eastern. The night's
/// own step keeps the last quarter (`portal_tape::night_part`). Agreed by
/// Cain 2026-12-03.
pub const TAPE_STEPS: [u16; 3] = [clock::hour::AFTERNOON, clock::hour::DEADLINE, clock::hour::AWARDS];
/// What each of those steps watches, of a whole day's tape.
pub const TAPE_SHARE: f64 = 0.25;

/// The day's own steps on an opening day: your staff's tape comes in
/// through the afternoon, so the board fills as the day goes
/// (`portal_tape::slice`), and so does everyone else's
/// (`recruiting::portal_files`).
pub(crate) fn step(w: &mut World, d: Date, t: u16) {
    let Some(k) = TAPE_STEPS.iter().position(|&x| x == t).filter(|_| opening(w, d).is_some()) else { return };
    let part = (k as f64 * TAPE_SHARE, (k + 1) as f64 * TAPE_SHARE);
    super::scouting::portal_tape::slice(w, d, part);
    recruiting::portal_files::slice(w, d, part);
}

/// What a man means to the team, best first (a starter before a backup, the
/// better known first): the order his talk is booked in and the board's
/// rank. Public facts only: his place last season and his stars.
pub fn worth(w: &World, i: usize) -> (u8, Reverse<u8>) {
    let p = &w.people[i];
    let role = match p.last_role {
        Some(PlayingTime::Starter) => 0,
        Some(PlayingTime::Rotation) => 1,
        Some(PlayingTime::Backup) => 2,
        _ => 3,
    };
    (role, Reverse(p.stars))
}

/// His stay-or-go talk, while it waits: the meeting `ask_first` booked.
pub fn talk_of(w: &World, id: u32) -> Option<&Scene> {
    w.folk.scenes.iter().find(|s| {
        !s.done && s.kind == Kind::OneOnOne && s.a == id as u64 && s.b == Subject::Future as u64 && is_asked(s)
    })
}

/// Whether a meeting is the one a man books when he wants to leave
/// (`talks::portal_ask`'s title).
pub fn is_asked(s: &Scene) -> bool {
    s.title.ends_with("wants to talk about his future")
}

/// One of the six hours: when it is, who holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    /// Minutes after your local midnight.
    pub at: u16,
    /// The man whose talk is at this hour today.
    pub id: Option<u32>,
    /// Whether the hour has passed on your clock.
    pub past: bool,
}

/// Today's six hours at your seat, with the man who holds each.
pub fn slots(w: &World) -> Vec<Slot> {
    let local = w.local_now().minute;
    HOURS
        .iter()
        .map(|&at| {
            let held = w.folk.scenes.iter().find(|s| {
                !s.done && s.date == w.today && s.minute == Some(at) && s.kind == Kind::OneOnOne && is_asked(s)
            });
            Slot { at, id: held.map(|s| s.a as u32), past: local > at }
        })
        .collect()
}

/// Whether you may still see him today, and what it would do: the hour he
/// would take, and the man who gives it up (his talk moves to the day
/// before the man who now holds it was booked, so nobody loses a talk).
pub struct Seeing {
    pub at: u16,
    /// The man whose hour it is, moving to the day of this one's talk.
    pub bumps: Option<u32>,
}

pub fn seeing(w: &World, id: u32) -> Result<Seeing, String> {
    let s = talk_of(w, id).ok_or("He hasn't asked to see you.")?;
    let (talk, _) = recruiting::intent_days(w, id).ok_or("He hasn't asked to see you.")?;
    let slots = slots(w);
    if s.date == w.today && s.minute.is_some_and(|m| slots.iter().any(|x| x.at == m && !x.past)) {
        return Err("He is on today's list already.".into());
    }
    if s.date < w.today || talk < w.today {
        return Err("His talk is past.".into());
    }
    if let Some(x) = slots.iter().find(|x| !x.past && x.id.is_none()) {
        return Ok(Seeing { at: x.at, bumps: None });
    }
    // Every hour left is held: the man who means least to the team of those
    // not yet seen gives his up and takes this man's day.
    let mut held: Vec<(usize, &Slot)> = slots
        .iter()
        .filter(|x| !x.past)
        .filter_map(|x| x.id.and_then(|h| super::folk::person(w, h)).map(|k| (k, x)))
        .collect();
    held.sort_by_key(|&(k, x)| (Reverse(worth(w, k)), Reverse(x.at)));
    let (_, x) = held.first().copied().ok_or("No hour is left today.")?;
    Ok(Seeing { at: x.at, bumps: x.id })
}

/// Sees him today: his talk takes a free hour of today's six, or the hour
/// of the man who means least to the team of those still to come, whose
/// talk then moves to the day this man's was booked for.
pub fn see_today(w: &mut World, id: u32) -> Result<String, String> {
    let how = seeing(w, id)?;
    let (old_date, old_minute) = {
        let s = talk_of(w, id).ok_or("He hasn't asked to see you.")?;
        (s.date, s.minute)
    };
    let sid = talk_of(w, id).map(|s| s.id).ok_or("He hasn't asked to see you.")?;
    super::folk::calm::yours(w, sid);
    let today = w.today;
    if let Some(other) = how.bumps {
        let osid = talk_of(w, other).map(|s| s.id).ok_or("No such talk.")?;
        scene::reschedule(w, osid, old_date, old_minute);
        recruiting::intent_retime(w, other, old_date);
    }
    scene::reschedule(w, sid, today, Some(how.at));
    recruiting::intent_retime(w, id, today);
    Ok(match how.bumps {
        Some(o) => format!(
            "He is on today's list at {}. {}'s talk moves to {}.",
            crate::calendar::zone::clock(how.at),
            super::folk::person(w, o).map_or("His", |k| w.people[k].name.as_str()),
            crate::calendar::date_text(old_date)
        ),
        None => format!("He is on today's list at {}.", crate::calendar::zone::clock(how.at)),
    })
}

/// Lets him go: you won't hold his talk. He decides the next morning, and
/// his lean has had nothing said to it. He asked for your time and had
/// none of it: a hundredth of his trust.
pub fn let_go(w: &mut World, id: u32) -> Result<String, String> {
    let sid = talk_of(w, id).map(|s| s.id).ok_or("He hasn't asked to see you.")?;
    let i = super::folk::person(w, id).ok_or("No such man.")?;
    let name = w.people[i].name.clone();
    scene::leave(w, sid, |_, s| s.outcome.push(LET_GO.into()));
    recruiting::intent_release(w, id);
    let cost = super::folk::calm::waiting_cost(w, 0.01);
    w.people[i].trust = (w.people[i].trust - cost).max(0.0);
    // The day after today, never before the day he comes out of the pool.
    let on = recruiting::intent_days(w, id).map_or(w.today.add(1), |x| x.1);
    Ok(if on == w.today.add(1) {
        format!("{name} decides tomorrow, with no talk.")
    } else {
        format!("{name} decides on {}, with no talk.", crate::calendar::date_text(on))
    })
}
