//! The built promise kinds as catalogue entries (custom promises lane
//! PW3, `docs/design/custom-promises.md`, section 11; Cain agreed one
//! machine for every promise 2026-12-06).
//!
//! Every kind lane P1 and the lanes after it built (a start, snaps,
//! touches, his place, a transfer's and a recruit's promises, his
//! position, how you'll use him, the draft, help, a captaincy, his work,
//! that you'd stay, money, a booster's want, a raise) is a part over one
//! catalogue fact. Its window and day are P1's; its terms (who he's ahead
//! of, his condition, his base) stay on the promise, where its reader
//! reads them. Judging goes through one door (`verdict`): a promise of
//! his place he left on his own lapses and one your club cut or traded is
//! broken, as before; a kind read over his games is P1's judge over its
//! games; a captaincy is the room's vote with his condition; the rest are
//! read on their day by their fact's reader through the parts' own judge
//! (`judge::verdict`). What he sees today (`now`) reads the same facts.
//! `tests::built_promises` plays every kind through this door and the
//! old one on a small world and checks each comes out the same.
//!
//! The one kind that changes: a money promise to a college man is no
//! longer a pro contract he can never sign. It is what the school pays him
//! next season (PW1's `SchoolPay`), kept with his pay when you said it, so
//! it can be kept.

use super::catalogue::{self, Fact};
use super::{About, Ctx, Done, Mark, Part, Shape, When, judge};
use crate::world::folk::cast::Want;
use crate::world::folk::promise::{self, ROLE_SHARE, Verdict};
use crate::world::folk::talks::{self, Promise, PromiseKind, PromiseTo};
use crate::world::folk::{Team, person, pledge, seen};
use crate::world::{Stage, World};

/// A college money promise: next season the school pays him at least this
/// share of what it pays him now (any pay at all when he has none).
/// Proposed, not confirmed.
pub const MONEY_RAISE: f32 = 1.10;

/// The team a promise was made at (the seat, for one from before P1
/// kept it).
fn team_of(w: &World, p: &Promise) -> Option<Team> {
    p.team.or(Team::seat(w))
}

/// A money promise to a college man: what the school pays him next
/// season, not a pro contract.
pub fn school_pay(w: &World, p: &Promise) -> bool {
    p.kind == PromiseKind::Contract && matches!(team_of(w, p), Some(Team::College(_)))
}

/// The catalogue fact a built kind is judged on.
pub fn fact_of(w: &World, p: &Promise) -> Option<Fact> {
    Some(match p.kind {
        PromiseKind::Start => Fact::Starts,
        PromiseKind::Snaps => Fact::Snaps,
        PromiseKind::Touches => Fact::Touches,
        PromiseKind::Place(_) => Fact::Place,
        PromiseKind::Join(_) => Fact::Join,
        PromiseKind::Recruit(..) => Fact::Pledge,
        PromiseKind::Position(_) | PromiseKind::Move(_) => Fact::Position,
        PromiseKind::Usage => Fact::Usage,
        PromiseKind::Draft(_) => Fact::Drafted,
        PromiseKind::Help(_) => Fact::Help,
        PromiseKind::Captain => Fact::Captain,
        PromiseKind::Work(_) => Fact::Work,
        PromiseKind::Stay => Fact::YouStay,
        PromiseKind::Contract if school_pay(w, p) => Fact::SchoolPay,
        PromiseKind::Contract => Fact::ProContract,
        PromiseKind::Booster(_) => Fact::Booster,
        PromiseKind::Raise => Fact::Raise,
        PromiseKind::Parts => return None,
    })
}

/// The built kind a part stands for, its argument read back.
pub fn kind_of(part: &Part) -> Option<PromiseKind> {
    let a = part.arg;
    Some(match part.fact {
        Fact::Starts => PromiseKind::Start,
        Fact::Snaps => PromiseKind::Snaps,
        Fact::Touches => PromiseKind::Touches,
        Fact::Place => PromiseKind::Place(a as u8),
        Fact::Join => PromiseKind::Join(a as u8),
        Fact::Pledge => PromiseKind::Recruit((a >> 8) as u8, (a & 0xFF) as u8),
        // A new spot is one he plays by its day, his own one he keeps.
        Fact::Position if part.when == When::By => PromiseKind::Move(a as u8),
        Fact::Position => PromiseKind::Position(a as u8),
        Fact::Usage => PromiseKind::Usage,
        Fact::Drafted => PromiseKind::Draft(part.n.round().clamp(1.0, 7.0) as u8),
        Fact::Help => PromiseKind::Help(a as u8),
        Fact::Captain => PromiseKind::Captain,
        Fact::Work => PromiseKind::Work(a as u8),
        Fact::YouStay => PromiseKind::Stay,
        Fact::SchoolPay | Fact::ProContract => PromiseKind::Contract,
        Fact::Booster => PromiseKind::Booster(*Want::ALL.get(a as usize)?),
        Fact::Raise => PromiseKind::Raise,
        _ => return None,
    })
}

/// The draft a promise made on a day is for: this year's until its last
/// night, then next year's (`talks::draft_call`).
fn draft_year(w: &World, made: crate::calendar::Date) -> i32 {
    let d = w.dates.draft[2].date;
    if d >= made { d.year() } else { d.year() + 1 }
}

/// A built promise as a part over the catalogue: its kind's fact and
/// argument, its window (from the day its terms open, over his games;
/// else from the day you said it) and its day (P1's).
pub fn part(w: &World, p: &Promise) -> Option<Part> {
    if p.kind != PromiseKind::Parts
        && let Some(x) = p.shape.as_deref().and_then(|s| s.parts.first())
    {
        return Some(Part { day: p.due, ..x.clone() });
    }
    let fact = fact_of(w, p)?;
    let games = promise::over_games(p.kind);
    let base = p.terms.base;
    let arg = match p.kind {
        PromiseKind::Place(r)
        | PromiseKind::Join(r)
        | PromiseKind::Work(r)
        | PromiseKind::Position(r)
        | PromiseKind::Move(r) => r as u16,
        PromiseKind::Help(pos) => pos as u16,
        PromiseKind::Recruit(k, pos) => (k as u16) << 8 | pos as u16,
        PromiseKind::Booster(x) => Want::ALL.iter().position(|y| *y == x).unwrap_or(0) as u16,
        _ => 0,
    };
    let n = match p.kind {
        PromiseKind::Draft(r) => r as f32,
        PromiseKind::Snaps => (ROLE_SHARE as f32).max(base + 0.1).min(0.6),
        PromiseKind::Touches => (1.25 * base).max(4.0),
        PromiseKind::Contract if fact == Fact::SchoolPay => money_mark(base),
        _ => 0.0,
    };
    let e = catalogue::entry(fact);
    Some(Part {
        fact,
        about: if p.kind == PromiseKind::Stay { About::You } else { About::Him },
        arg,
        mark: if fact == Fact::Drafted { Mark::AtMost } else { e.marks[0] },
        n,
        when: match p.kind {
            _ if games => When::Games,
            PromiseKind::Move(_) => When::By,
            _ => When::On,
        },
        from: if games { promise::opens(w, p.made, p.terms.by) } else { p.made },
        day: p.due,
        year: if fact == Fact::Drafted { draft_year(w, p.made) } else { 0 },
        base,
        usage: p.terms.usage,
        weight: 1.0,
        done: None,
        on: None,
    })
}

/// Next season's pay a money promise holds you to, from his pay now.
fn money_mark(now: f32) -> f32 {
    (MONEY_RAISE * now).max(now + 1.0)
}

/// The money promise to a college man, made today (`talks::promise`): one
/// part, what the school pays him in the money year after next July, held
/// to `MONEY_RAISE` of what it pays him now.
pub fn money_shape(w: &World, to: PromiseTo) -> Option<Shape> {
    let team @ Team::College(_) = Team::seat(w)? else { return None };
    let PromiseTo::Player(id) = to else { return None };
    let now = w.people[person(w, id)?].nil_paid() as f32;
    let c = Ctx { to, family: false };
    let part = catalogue::part(w, &c, team, Fact::SchoolPay, 0, 0, Mark::AtLeast, money_mark(now), 0).ok()?;
    let mut s = Shape { pay: now, ..Shape::default() };
    s.parts.push(part);
    s.plain = catalogue::plain(w, to, &s);
    Some(s)
}

/// His place as he sees it, against the place you promised: 0 a starter,
/// 1 a real role, 2 any other place on the team.
pub(crate) fn place_now(w: &World, i: usize, r: u8) -> bool {
    let seen = if seen::starter(w, i) {
        0
    } else if promise::share_now(w, i) >= ROLE_SHARE {
        1
    } else {
        2
    };
    r >= 2 || seen <= r
}

/// His games and starts for your college this season (the tally he sees).
fn college_line(w: &World, id: u32) -> (u32, u32) {
    let mine = Team::seat(w).and_then(|t| match t {
        Team::College(c) => Some(c as u32),
        _ => None,
    });
    w.tallies
        .players
        .get(crate::world::tally::Level::College, id)
        .filter(|s| Some(s.team) == mine && w.tallies.season == w.dates.season)
        .map_or((0, 0), |s| (s.games as u32, s.starts as u32))
}

/// A recruit's promise as it stands today (`pledge::kept`).
pub(crate) fn pledge_now(w: &World, i: usize, k: u8, pos: u8) -> bool {
    let (games, starts) = college_line(w, w.people[i].player.id);
    pledge::kept(w, i, k, pos, games, starts)
}

/// A transfer's promise as it stands today: a start (or the ones in
/// practice) for a starting job, else 8 games or 3 starts.
fn join_now(w: &World, id: u32, r: u8) -> bool {
    let (games, starts) = college_line(w, id);
    if r == 0 { starts > 0 || seen::with_the_ones(w, id) } else { games >= 8 || starts >= 3 }
}

/// Whether a built promise holds today, as he sees it (never your chart):
/// read off its fact, a kind read over his games by where he stands now.
/// A man gone, or done playing, holds you to nothing (P1's rule).
pub fn now(w: &World, p: &Promise) -> bool {
    let i = match p.to {
        PromiseTo::Player(id) => match person(w, id) {
            Some(i) if w.people[i].stage != Stage::Done => Some(i),
            _ => return true,
        },
        _ => None,
    };
    let Some(part) = part(w, p) else { return true };
    let seat = Team::seat(w);
    let here = |i: usize| seat.is_some_and(|t| t.roster(w).contains(&i));
    match (part.fact, i) {
        (Fact::Starts, Some(i)) => seen::starter(w, i),
        (Fact::Snaps | Fact::Touches, Some(i)) => seen::starter(w, i) || promise::share_now(w, i) >= ROLE_SHARE,
        (Fact::Join, Some(i)) => here(i) && join_now(w, w.people[i].player.id, part.arg as u8),
        (Fact::Usage, _) => true,
        _ => catalogue::holds(w, p.to, team_of(w, p), &part) == Some(true),
    }
}

/// What a built promise comes to on its day, through the catalogue (see
/// the module's note). None for a promise of parts, or one already closed.
pub fn verdict(w: &World, p: &Promise, d: crate::calendar::Date) -> Option<Verdict> {
    if p.kind == PromiseKind::Parts || p.kept.is_some() {
        return None;
    }
    // A promise of his place he left on his own (or a draft you never had
    // the chance at) lapses; one your club cut or traded him on is broken.
    if talks::lapsed(w, p) {
        return Some(Verdict::Lapsed);
    }
    if talks::sent_away(w, p) {
        return Some(Verdict::Broken(1.0));
    }
    if let PromiseTo::Player(id) = p.to {
        match person(w, id) {
            Some(i) if w.people[i].stage != Stage::Done => {}
            _ => return Some(Verdict::Kept),
        }
    }
    let Some(part) = part(w, p) else { return Some(Verdict::Kept) };
    if part.when == When::Games {
        return Some(promise::judge(w, p).unwrap_or(Verdict::Lapsed));
    }
    if part.fact == Fact::Captain {
        let PromiseTo::Player(id) = p.to else { return Some(Verdict::Kept) };
        return Some(person(w, id).map_or(Verdict::Kept, |i| crate::world::folk::captain::verdict(w, p, i)));
    }
    // Read against the team it was made at (the seat, for one from before).
    let mut q = p.clone();
    q.team = team_of(w, p);
    let done = match judge::verdict(w, &q, &part, d.max(part.day)) {
        Some(x) => x,
        // A move under way: its day waits for it (`judge::verdict`).
        None if part.when == When::By => return None,
        None => Done::Lapsed,
    };
    let him = if let PromiseTo::Player(id) = p.to { person(w, id) } else { None };
    if let (Done::Broken(_), Some(i)) = (done, him) {
        // The spot you gave your word on is the one he is learning.
        if p.kind.spot().is_some_and(|pos| talks::learning(w, w.people[i].player.id, pos)) {
            return None;
        }
        // His own side of it, as a promise read over his games has it: he
        // missed what it hung on, so you're released.
        if p.terms.cond != promise::Cond::None && promise::cond_now(w, i, p) == Some(false) {
            return Some(Verdict::Released(0.0));
        }
    }
    Some(match done {
        Done::Kept => Verdict::Kept,
        Done::Broken(s) => Verdict::Broken(s as f64),
        Done::Released => Verdict::Released(0.0),
        Done::Lapsed => Verdict::Lapsed,
    })
}
