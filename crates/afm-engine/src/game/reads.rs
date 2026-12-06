//! Which ratings the engine reads on a snap (developer's loop lane DL11):
//! a log of every rating read through `Agent::a` and `GamePlayer::a` while a
//! snap or a kick is played, kept by the play's number, so the tape's cue
//! lists (`world::scouting::film::tape`, `cues_of`) can be checked against
//! what the engine really reads for each man on each kind of snap.
//!
//! A read falls in one of three parts of the play:
//! - before the snap: the call, the alignment and each man's assignment,
//!   the coaches' choices about him (`Part::Before`);
//! - another man's look at him after the snap: the passer weighing a
//!   receiver he may throw to, a defender weighing whom to chase (`look`);
//! - the play: what he does and what happens to him (`Part::Play`).
//!
//! A read is not yet a rating that counts: a check can read a rating and
//! change nothing. So the log can also probe each play (`probe`): it plays
//! the snap again, the same draws, with one of a man's ratings 10 points
//! further from the middle, once for every rating the play read of him
//! (another man's look aside), and marks the ratings that changed what
//! happened (`ManReads::moved`).
//!
//! Only test builds and the `engine-reads` feature (the `tape_check` tool)
//! have it. Logging only watches: nothing it does changes a game. Off until
//! a caller arms it on its own thread.

use std::cell::{Cell, RefCell};
use std::panic::Location;

use crate::attributes::Attr;

/// One man's reads on a play: his id, then the ratings read before the
/// snap, in another man's look and in the play, as bits of `Attr::index`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ManReads {
    pub id: u32,
    pub before: u128,
    pub looked: u128,
    pub play: u128,
    /// The ratings that changed the play when moved (`probe`).
    pub moved: u128,
}

/// Where in the engine a rating was read (for the tool's read-out): his id,
/// the rating, the line of code and whether it was before the snap.
pub type Site = (u32, Attr, &'static Location<'static>, bool);

/// One play's reads: its number, each man's reads and the play's sites.
#[derive(Clone, Debug, Default)]
pub struct PlayReads {
    pub n: u32,
    pub men: Vec<ManReads>,
    pub sites: Vec<Site>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Off,
    Before,
    Play,
}

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static SITES: Cell<bool> = const { Cell::new(false) };
    static PROBE: Cell<bool> = const { Cell::new(false) };
    static NUDGE: Cell<Option<(u32, Attr, f64)>> = const { Cell::new(None) };
    static PART: Cell<Part> = const { Cell::new(Part::Off) };
    static LOOK: Cell<u32> = const { Cell::new(0) };
    static NOW: RefCell<PlayReads> = RefCell::new(PlayReads::default());
    static BOOK: RefCell<Vec<PlayReads>> = const { RefCell::new(Vec::new()) };
}

/// Starts or stops logging on this thread (with the lines of code too when
/// `sites`, and each play probed when `probe`); starting clears the book.
pub fn arm(on: bool, sites: bool, probe: bool) {
    ARMED.with(|a| a.set(on));
    SITES.with(|a| a.set(sites));
    PROBE.with(|a| a.set(probe));
    NUDGE.with(|a| a.set(None));
    PART.with(|o| o.set(Part::Off));
    LOOK.with(|o| o.set(0));
    NOW.with(|n| *n.borrow_mut() = PlayReads::default());
    BOOK.with(|b| b.borrow_mut().clear());
}

/// A play is being set up: from here every rating read is his play's.
pub(crate) fn begin() {
    if ARMED.with(|a| a.get()) {
        NOW.with(|n| *n.borrow_mut() = PlayReads::default());
        LOOK.with(|o| o.set(0));
        PART.with(|o| o.set(Part::Before));
    }
}

/// The ball is snapped (or kicked): the coaches' part is over.
pub(crate) fn snap() {
    PART.with(|o| {
        if o.get() == Part::Before {
            o.set(Part::Play);
        }
    });
}

/// Another man's look at a rating runs while the guard lives.
pub(crate) struct Look;

/// Reads until the guard drops are another man's look (`ManReads::looked`).
pub(crate) fn look() -> Look {
    LOOK.with(|o| o.set(o.get() + 1));
    Look
}

impl Drop for Look {
    fn drop(&mut self) {
        LOOK.with(|o| o.set(o.get().saturating_sub(1)));
    }
}

/// The play is over: its reads go in the book under its number.
pub(crate) fn end(n: u32) {
    if PART.with(|o| o.replace(Part::Off)) != Part::Off {
        let mut now = NOW.with(|x| std::mem::take(&mut *x.borrow_mut()));
        now.n = n;
        BOOK.with(|b| b.borrow_mut().push(now));
    }
}

/// A rating read for a man.
#[inline]
#[track_caller]
pub(crate) fn note(id: u32, a: Attr) {
    let part = PART.with(|o| o.get());
    if part == Part::Off {
        return;
    }
    let looked = LOOK.with(|o| o.get()) > 0;
    let at = Location::caller();
    NOW.with(|x| {
        let mut x = x.borrow_mut();
        let bit = 1u128 << a.index();
        let k = match x.men.iter().position(|e| e.id == id) {
            Some(k) => k,
            None => {
                x.men.push(ManReads { id, ..Default::default() });
                x.men.len() - 1
            }
        };
        let e = &mut x.men[k];
        match (part, looked) {
            (Part::Before, _) => e.before |= bit,
            (_, true) => e.looked |= bit,
            _ => e.play |= bit,
        }
        let before = part == Part::Before;
        if !looked && SITES.with(|s| s.get()) && !x.sites.iter().any(|s| s.0 == id && s.1 == a && s.2 == at) {
            x.sites.push((id, a, at, before));
        }
    });
}

/// The probe's move on a rating as it is read: 10 points on one man's one
/// rating while a probe plays the snap again, nothing in another man's look.
#[inline]
pub(crate) fn nudged(id: u32, a: Attr) -> f64 {
    match NUDGE.with(|n| n.get()) {
        Some((i, x, d)) if i == id && x == a && LOOK.with(|o| o.get()) == 0 => d,
        _ => 0.0,
    }
}

/// Whether the play being logged is to be probed (`arm` with `probe`).
pub(crate) fn probing() -> bool {
    PROBE.with(|p| p.get()) && PART.with(|o| o.get()) != Part::Off
}

/// Probes the play being logged (`arm` with `probe`): `run` plays it again
/// from the same draws and gives what happened as text; `rating` is a
/// man's stored rating. Each rating the play read of a man is moved 10
/// points toward the far end and the play run again; a different outcome
/// marks it as moved.
pub(crate) fn probe(run: &mut dyn FnMut() -> String, rating: &dyn Fn(u32, Attr) -> Option<f64>) {
    if !PROBE.with(|p| p.get()) {
        return;
    }
    let part = PART.with(|o| o.replace(Part::Off));
    if part == Part::Off {
        return;
    }
    let base = run();
    let men: Vec<(u32, u128)> = NOW.with(|x| x.borrow().men.iter().map(|m| (m.id, m.before | m.play)).collect());
    for (id, mask) in men {
        let mut moved = 0u128;
        for a in Attr::ALL {
            let bit = 1u128 << a.index();
            if mask & bit == 0 {
                continue;
            }
            let Some(v) = rating(id, a) else { continue };
            NUDGE.with(|n| n.set(Some((id, a, if v < 70.0 { 10.0 } else { -10.0 }))));
            let out = run();
            NUDGE.with(|n| n.set(None));
            if out != base {
                moved |= bit;
            }
        }
        NOW.with(|x| {
            if let Some(m) = x.borrow_mut().men.iter_mut().find(|m| m.id == id) {
                m.moved = moved;
            }
        });
    }
    PART.with(|o| o.set(part));
}

/// The book so far, emptied.
pub fn take() -> Vec<PlayReads> {
    BOOK.with(|b| std::mem::take(&mut *b.borrow_mut()))
}
