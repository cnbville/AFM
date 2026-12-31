//! AI staffs make and break promises (the promises design,
//! `docs/design/promises.md` section 10, lane P2; Cain agreed 2026-11-13,
//! question 12: "AI staffs make and keep promises by the same rules").
//! Before this lane only you promised, so a rival's word read neutral and
//! no player was ever burned elsewhere.
//!
//! - **Who promises**: an AI program's head coach, at three moments that
//!   are yours too: the sit-down with a high school recruit (his home
//!   visit and the end of an official visit), a transfer he wants (the
//!   staff's call), and a player of his own who might leave (the portal
//!   window's stay meeting). Never your program.
//! - **What his roster allows**: he reads the room at the recruit's spot
//!   against him (`spot_room`: the men staying who have shown more than
//!   the kid has, plus the starts and roles he has already promised this
//!   cycle at that spot), a transfer's role there, or where his own man
//!   ranks among the men coming back. He uses a promise at all as readily
//!   as he sells (`sells`, his recruiting), and then gives the strongest
//!   kind his read says is sure, or a stronger one that reads as a stretch
//!   as far as he isn't careful (`careful`, his relationships; `pick`). His read strays by his recruiting
//!   rating (`case::read_noise`), so a poor reader over-promises without
//!   meaning to. His depth chart never bends to a promise: his games keep
//!   or break it.
//! - **Belief** is P1's six parts with the coach's own name on the trail
//!   in place of yours (`belief`), and pulls as yours does: a recruit's on
//!   the school's case beside its cap (`pledge::PULL`), a transfer's in his
//!   choice (`dialogue::transfer_pull`), a player's in the day's read
//!   (`stay_read`, as your word).
//! - **Judged** once a season, three days after the FBS regular season
//!   ends, on the season's own record (`day`): a start kept in 3 of every
//!   4 games he was healthy for (from week 4 for a freshman), a role as 8
//!   games or 3 starts in a 12-game season, his position, an early chance
//!   (a game), no redshirt (past four games from 2018). A coach gone, a
//!   player gone or hurt most of the term: it lapses.
//! - **What it costs and pays**: P1's sizes. Kept: his trust in the coach
//!   +0.10 x (2 - belief), mood +0.14; broken: trust -0.22 x (0.4 + 0.6 x
//!   belief) x the share missed, mood 1.4x that, his close friends' trust
//!   in the coach -0.04 x it, and he is burned (`burned`): every later
//!   promise from anyone is believed a little less (`promise::past`). A
//!   recruit's or a transfer's promise moves the coach's trail name, +0.04
//!   kept and -0.08 x the broken scale, fading a quarter a year; the name
//!   travels with him. The day's read pushes a player whose current head
//!   coach broke one (`stay_read`, as yours).
//!
//! On the catalogue (custom promises lane PW4, `docs/design/custom-promises.md`
//! section 12): every AI promise is judged on a catalogue fact (`fact`):
//! a recruit's on his pledge, a transfer's on his role when he came, a stay
//! meeting's on his starts. And a head coach sells what the recruit wants
//! most: a kid who weighs his development over his snaps hears that his
//! position coach stays through his first season (`Fact::CoachJob`), when
//! the coach's own read of that man staying is sure, or a stretch he
//! takes. The odds are the world's own (`Odds`, `catalogue::stay`'s rule
//! read once a season); the promise is logged the day he says it and read
//! every day (`watch`): the day that coach leaves, it breaks. Before the
//! kid signs, the school's case turns against it; after, it costs what a
//! broken word costs, by who controls the fact (shared: 0.6), and the day's
//! read pushes him toward the portal, as any broken word from his head
//! coach does.
//!
//! Every size here is Claude's, proposed, not confirmed, except the ones
//! that are P1's (confirmed 2026-11-14).

use crate::same::Same;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};

use super::case;
use super::claims::{Ear, Group};
use super::parts::catalogue::{self, Fact};
use super::persona::wants::WantKind;
use super::pledge::{self, Kind};
use super::promise::{self, Parts};
use super::{Team, person};
use crate::calendar::Date;
use crate::game::talk::normal;
use crate::player::PlayingTime;
use crate::world::coach::Role;
use crate::world::season::key_uniform;
use crate::world::spot_room::{self, Room};
use crate::world::{Stage, World};

/// Where an AI promise was made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum From {
    /// To a high school recruit at a sit-down.
    #[default]
    Recruit,
    /// To a transfer the staff wanted.
    Transfer,
    /// To one of his own players in the portal window: a start next fall.
    Stay,
}

/// One AI head coach's promise to a player who came (or stayed).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct AiPromise {
    /// The player's id.
    pub to: u32,
    /// The program.
    pub prog: u16,
    /// The head coach who gave his word (a coach index).
    pub coach: u32,
    pub from: From,
    /// What he promised, `pledge::Kind as u8`.
    pub kind: u8,
    /// His position when he heard it (`Position as u8`).
    pub pos: u8,
    pub made: Date,
    /// The season whose games judge it.
    pub season: i32,
    /// How far he believed it when he heard it.
    pub belief: f32,
    /// None while open; Some(true) kept, Some(false) broken.
    pub kept: Option<bool>,
    /// The share he missed, when broken.
    pub missed: f32,
    /// Nothing to judge: the coach or the player gone, or hurt all its term.
    pub lapsed: bool,
    /// The catalogue fact it is judged on, by its code (lane PW4); 0 for
    /// one from before, read from where it was made (`fact`).
    pub fact: u16,
    /// The coach a promise that a coach stays is about (a coach index).
    pub about: u32,
    /// The fact's argument: that coach's role (`catalogue::role_code`).
    pub arg: u16,
    /// A fact read every day: its window's last day.
    pub until: Date,
}

/// What an AI head coach sold a recruit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sold {
    /// A playing-time promise (`pledge::Kind`).
    Pledge(Kind),
    /// That his position coach (a coach index) stays through his first
    /// season (`Fact::CoachJob`).
    CoachStays(usize),
}

impl Sold {
    /// The playing-time kind, if it is one.
    pub fn pledge(self) -> Option<Kind> {
        match self {
            Sold::Pledge(k) => Some(k),
            Sold::CoachStays(_) => None,
        }
    }
}

/// A recruit's case keeps a coach-stays promise under this code
/// (`Case.promise`; the pledge kinds are 1-6).
pub const CASE_COACH: u8 = 32;

/// The fact an AI promise is judged on: its own, or for one from before
/// lane PW4, a recruit's pledge, a transfer's role when he came or a stay
/// meeting's starts.
pub fn fact(x: &AiPromise) -> Fact {
    if x.fact != 0
        && let Some(f) = Fact::of(x.fact)
    {
        return f;
    }
    match x.from {
        From::Recruit => Fact::Pledge,
        From::Transfer => Fact::Join,
        From::Stay => Fact::Starts,
    }
}

/// The world's own odds of a college coach keeping his job a year, read
/// once a season at fall camp as `catalogue::stay` reads them (the share
/// of men in his role at his kind of employer new this season, less for a
/// hot name), so a sit-down reads them without walking every coach.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Odds {
    /// The season read.
    pub season: i32,
    /// The base rate a year by role code, college employers.
    pub base: BTreeMap<u16, f32>,
    /// Each role's heats at every 5th percentile (21 cuts), every employer.
    pub heats: BTreeMap<u16, Vec<f32>>,
}

/// The AI staffs' promises (one per world).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Book {
    /// Logged promises, open and judged in the last two seasons.
    pub promises: Vec<AiPromise>,
    /// Each AI head coach's name on the recruiting trail for keeping his
    /// word, -1 to 1 (0 neutral), by coach index. It travels with him.
    pub trail: BTreeMap<u32, f32>,
    /// Players any staff broke a promise to (sorted ids): burned.
    pub burned: Vec<u32>,
    /// The starts (1 each) and roles (a half each) a program's head coach
    /// promised recruits at a spot this cycle: `prog << 8 | pos`.
    pub pending: BTreeMap<u32, f32>,
    /// The season `pending` counts.
    pub pending_season: i32,
    /// The last season judged (and the names faded).
    pub judged: i32,
    /// The odds a coach stays, read at fall camp (lane PW4).
    pub odds: Odds,
    /// Coach-stays pitches that ended before the kid signed: the coach
    /// left first, so the pitch is gone, not broken (Cain 2026-12-10).
    pub pitches_ended: u32,
}

// ---------------------------------------------------------------------------
// Sizes (proposed, not confirmed).

/// A read of a promise's chances from here is sure: he promises as readily
/// as he sells.
pub const SURE: f64 = 0.7;
/// From here to `SURE` it's a stretch: he promises only as far as he isn't
/// careful.
pub const STRETCH: f64 = 0.5;
/// How far his read of the room strays: this x `case::read_noise` (0.15
/// of the kid's odds there at recruiting 10, 0.04 at 20, 0.23 at 1).
pub const ROOM_NOISE: f64 = 0.25;
/// His read of his own men coming back strays this many rating points x
/// `case::read_noise` / 0.6 (2 at recruiting 10): he sees them every day.
pub const OWN_NOISE: f64 = 2.0;
/// What each pending promise at a spot adds to the men he reads ahead of
/// the next kid: a start a man, a role half a man, an early chance a
/// quarter.
pub const PENDING: [f32; 5] = [1.0, 0.5, 0.0, 0.25, 0.0];
/// A burned man believes every later promise this much less (x).
pub const BURNED: f64 = 0.88;
/// A coach-stays promise's pull at its fullest, in appeal points: a real
/// role's (`pledge::PULL`).
pub const COACH_PULL: f64 = 0.035;
/// What a coach-stays promise adds to what a recruit expects anyway: most
/// position coaches do stay a year.
pub const COACH_ADDS: f64 = 0.5;
/// The trail name: kept +0.04, broken -0.08 x the broken scale (P1's).
pub const KEPT_NAME: f32 = 0.04;
pub const BROKEN_NAME: f32 = 0.08;
/// The name fades a quarter of the way to neutral a year (P1's).
pub const NAME_FADE: f32 = 0.75;
/// A start a freshman was promised runs from his fourth game.
pub const FRESH_START_FROM: u32 = 3;
/// A role is 8 games or 3 starts in a 12-game season (P1's recruit rule),
/// scaled to the games he was healthy for.
pub const ROLE_GAMES: f64 = 8.0 / 12.0;
pub const ROLE_STARTS: f64 = 3.0 / 12.0;

// ---------------------------------------------------------------------------
// The coach.

/// His name on the trail, -1 to 1.
pub fn trail(w: &World, coach: usize) -> f64 {
    w.folk.ai_promises.trail.get(&(coach as u32)).copied().unwrap_or(0.0) as f64
}

/// How readily he uses a promise to land or keep a man: his negotiation,
/// 0.1-0.9 (0.5 at 10).
pub fn sells(w: &World, coach: usize) -> f64 {
    (0.5 + 0.04 * (w.coaches[coach].measured().negotiation - 10.0)).clamp(0.1, 0.9)
}

/// How careful he is to promise only what his roster allows: his
/// relationships, 0.1-0.9 (0.5 at 10).
pub fn careful(w: &World, coach: usize) -> f64 {
    (0.5 + 0.04 * (w.coaches[coach].measured().relationships - 10.0)).clamp(0.1, 0.9)
}

/// What he promises, if anything, from his reads of each kind, strongest
/// first: he uses a promise at all as readily as he sells (`sell`, a
/// roll); then he takes the strongest kind his read says is sure, unless
/// a stronger one reads as a stretch and he isn't careful enough to pass
/// it up (`dare`, a roll for each stretch). None when nothing reads sure
/// or taken.
fn pick<T: Copy>(w: &World, coach: usize, reads: &[(T, f64)], sell: f64, dare: impl Fn(usize) -> f64) -> Option<T> {
    pick_by(w, coach, reads.iter().enumerate().map(|(n, &(k, r))| (k, r, n)), sell, dare)
}

/// `pick` with each read's own roll number (`dare(n)`), so a read put in
/// front keeps the others' rolls.
fn pick_by<T: Copy>(
    w: &World,
    coach: usize,
    reads: impl IntoIterator<Item = (T, f64, usize)>,
    sell: f64,
    dare: impl Fn(usize) -> f64,
) -> Option<T> {
    if sell >= sells(w, coach) {
        return None;
    }
    for (k, r, n) in reads {
        if r >= SURE {
            return Some(k);
        }
        if r >= STRETCH && dare(n) >= careful(w, coach) {
            return Some(k);
        }
    }
    None
}

/// A program's AI head coach (None for your program or a program without one).
fn ai_coach(w: &World, j: usize) -> Option<usize> {
    if Team::seat(w) == Some(Team::College(j)) {
        return None;
    }
    w.programs[j].head_coach.filter(|&c| w.career.as_ref().is_none_or(|y| y.coach != c))
}

/// Whether a player was burned: a staff broke a promise to him.
pub fn burned(w: &World, id: u32) -> bool {
    w.folk.ai_promises.burned.binary_search(&id).is_ok()
}

/// His belief in a promise from AI head coach `coach`: P1's six parts with
/// the coach's trail name in place of yours. `own` reads his trust in his
/// own head coach (a stay); out of the building the trail, the coach's way
/// with people and who decides in his family.
pub fn belief(w: &World, i: usize, coach: usize, ear: Ear, likely: f64, own: bool) -> f64 {
    let p = &w.people[i];
    let name = trail(w, coach);
    let rel = w.coaches[coach].measured().relationships;
    let trust = if own {
        if p.trust_in == coach as u32 { p.trust as f64 } else { 0.5 }
    } else {
        let family = if ear == Ear::Decider { -0.03 } else { 0.0 };
        (0.5 + 0.25 * name + 0.01 * (rel - 10.0) + family).clamp(0.1, 0.9)
    };
    Parts {
        trust,
        record: (0.5 + 0.25 * name).clamp(0.0, 1.0),
        likely: likely.clamp(0.3, 1.0),
        past: promise::past(w, i),
        ear: promise::ear(w, i),
        shape: 1.0,
    }
    .belief()
}

/// The season a promise made today is judged on: the next fall.
fn next_season(w: &World) -> i32 {
    if w.today <= w.dates.fall_camp { w.dates.season } else { w.dates.season + 1 }
}

// ---------------------------------------------------------------------------
// A high school recruit (at a sit-down).

fn spot_key(j: usize, pos: u8) -> u32 {
    (j as u32) << 8 | pos as u32
}

/// The room at his spot as the head coach reads it: the public's
/// (`spot_room::room`: the men staying, each by his chance of being ahead
/// of this kid) plus a man for each start he already promised there this
/// cycle (`PENDING`).
pub fn room(w: &World, i: usize, j: usize) -> Room {
    with_pending(w, i, j, spot_room::room(w, i, j))
}

/// [`room`] from the public's read of the room.
fn with_pending(w: &World, i: usize, j: usize, mut r: Room) -> Room {
    let pos = w.people[i].player.position;
    let b = &w.folk.ai_promises;
    let mut pending = if b.pending_season == w.dates.season {
        b.pending.get(&spot_key(j, pos as u8)).copied().unwrap_or(0.0) as f64
    } else {
        0.0
    };
    while pending > 0.0 {
        r.men.push(pending.min(1.0));
        pending -= 1.0;
    }
    r
}

/// Whether the head coach of program `j` may promise recruit `i` something:
/// an AI staff's man, and nothing promised yet (one a school).
pub(crate) fn may(w: &World, i: usize, j: usize) -> bool {
    ai_coach(w, j).is_some() && case::of(&w.people[i], j).is_none_or(|x| x.promise == 0)
}

/// The head coach of AI program `j` at a sit-down with recruit `i` (said to
/// `ear`): he sells what the kid wants most. A kid who weighs his
/// development over his snaps hears first that his position coach stays
/// through his first season, when the head coach reads that man staying as
/// sure, or a stretch he takes (lane PW4); then, as before, a start, a real
/// role or an early chance by the room he reads. One a school, on its
/// case. Returns what he sold. `seen` is the public's read of the room
/// (`spot_room::room`), which no promise changes, so a day's sit-downs read
/// theirs together (`reach::sit_downs`); what he already promised at the
/// spot is counted here.
pub(crate) fn recruit_in(w: &mut World, i: usize, j: usize, ear: Ear, seed: u64, seen: Room) -> Option<Sold> {
    let c = ai_coach(w, j).filter(|_| may(w, i, j))?;
    let p = &w.people[i];
    let (stars, id, pos) = (p.stars, p.player.id as u64, p.player.position as u8);
    let truth = with_pending(w, i, j, seen).odds();
    let noise = case::read_noise(w, Some(c));
    let read = truth.stray(ROOM_NOISE * noise * normal(seed ^ 0x9A00, id));
    let mut reads: Vec<(Sold, f64, usize)> = Vec::new();
    // His position coach staying, read first when his development weighs
    // more with him than his snaps.
    let coach = his_coach(w, i, j).filter(|_| coach_word_on() && development_first(w, i));
    let mut coach_truth = 0.0;
    if let Some(k) = coach {
        coach_truth = coach_odds(w, j, k, first_season_end(w, i));
        let r = (coach_truth + ROOM_NOISE * noise * normal(seed ^ 0x9A30, id)).clamp(0.0, 1.0);
        reads.push((Sold::CoachStays(k), r, 16));
    }
    for (n, k) in [Kind::Start, Kind::Role, Kind::Early].into_iter().enumerate() {
        reads.push((Sold::Pledge(k), pledge::likely(k, read, stars), n));
    }
    let sold = pick_by(w, c, reads, key_uniform(seed ^ 0x9A10, id), |n| key_uniform(seed ^ 0x9A20 ^ n as u64, id))?;
    let k = match sold {
        Sold::Pledge(k) => k,
        Sold::CoachStays(k) => {
            coach_stays(w, i, j, c, k, ear, coach_truth);
            return Some(sold);
        }
    };
    let care = super::claims::group_cares(&w.people[i], ear)[Group::PlayingTime as usize] as f64;
    let b = belief(w, i, c, ear, pledge::likely(k, truth, stars), false);
    let pull = pledge::PULL[k as usize] * care * pledge::ADDS[k as usize] * b;
    let today = w.today;
    let x = case::case_mut(w, i, j);
    x.promise = k as u8 + 1;
    x.pledge = pull as f32;
    x.pos = pos;
    x.promised = today;
    x.belief = b as f32;
    let season = w.dates.season;
    let book = &mut w.folk.ai_promises;
    if book.pending_season != season {
        book.pending.clear();
        book.pending_season = season;
    }
    *book.pending.entry(spot_key(j, pos)).or_insert(0.0) += PENDING[k as usize];
    Some(sold)
}

/// The measure's switch (tooling only, `promise_check`):
/// `AFM_COACH_WORD=off` sells no coach-stays promise, the world before
/// lane PW4's sells.
fn coach_word_on() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("AFM_COACH_WORD").map_or(true, |v| v != "off"));
    *ON
}

/// The position coach of program `j` for recruit `i`'s spot.
fn his_coach(w: &World, i: usize, j: usize) -> Option<usize> {
    let g = crate::world::coach::Group::of(w.people[i].player.position);
    w.programs.get(j)?.position_coaches[g as usize].filter(|&k| w.coaches.get(k).is_some_and(|x| x.job.is_some()))
}

/// His development weighs more with him (and whoever decides with him)
/// than his snaps.
fn development_first(w: &World, i: usize) -> bool {
    let wants = super::persona::wanting::own(w, super::persona::Them::Player(w.people[i].player.id));
    let of = |k: WantKind| wants.iter().filter(|x| x.0 == k).map(|x| x.1).sum::<f32>();
    of(WantKind::Development) > of(WantKind::Role)
}

/// The end of a recruit's first college season: his class's fall.
fn first_season_end(w: &World, i: usize) -> Date {
    let ahead = (w.people[i].class_of - w.dates.season).max(0);
    w.dates.fbs_regular_end.add(3 + 365 * ahead)
}

/// The world's odds that coach `k` at program `j` is still in his job on
/// `until` (`catalogue::stay`'s rule from the season's `Odds`, a year at a
/// time), less when the head coach above him is on the hot seat or his job is
/// talked about.
pub fn coach_odds(w: &World, j: usize, k: usize, until: Date) -> f64 {
    let years = (w.today.days_to(until).max(30) as f64 / 365.0).clamp(0.1, 6.0);
    let head = w.programs.get(j).and_then(|p| p.head_coach);
    coach_year(w, k).same_powf(years) * head.map_or(1.0, |h| seat_odds(w, h, 0.8, 0.9))
}

/// What head coach `h`'s seat takes off the odds: `on` when his boss has put
/// him on it, `talk` when people only talk about his job after a season
/// that left him in heat (`hot_seat::talked`).
fn seat_odds(w: &World, h: usize, on: f64, talk: f64) -> f64 {
    use crate::world::staff::hot_seat;
    if hot_seat::on(w, h) {
        on
    } else if hot_seat::talked(w, h) {
        talk
    } else {
        1.0
    }
}

/// A coach's odds of keeping his job a year, from the season's `Odds`.
pub fn coach_year(w: &World, k: usize) -> f64 {
    let Some(job) = w.coaches.get(k).and_then(|x| x.job) else { return 0.0 };
    let code = catalogue::role_code(job.role);
    let o = &w.folk.ai_promises.odds;
    let base = o.base.get(&code).copied().map_or(0.8, |x| x as f64);
    let rate = if job.role == Role::HeadCoach {
        base * seat_odds(w, k, 0.6, 0.8)
    } else {
        let cuts = o.heats.get(&code).map(Vec::as_slice).unwrap_or(&[]);
        if cuts.is_empty() {
            base
        } else {
            let h = crate::world::staff::hotness(w, k, crate::world::staff::employer_seen(w, job.employer));
            let below = cuts.iter().filter(|&&x| (x as f64) < h).count() as f64 / cuts.len() as f64;
            base * (1.0 - 0.35 * ((below - 0.5) * 2.0).clamp(0.0, 1.0))
        }
    };
    rate.clamp(0.05, 0.98)
}

/// Reads the season's odds (at fall camp): each role's share of college
/// men new in the job this season and every role's heats, as
/// `catalogue::stay` reads them.
pub(crate) fn read_odds(w: &mut World) {
    use crate::world::coach::Employer;
    let year = w.dates.season;
    let mut n: BTreeMap<u16, (u32, u32)> = BTreeMap::new();
    let mut heats: BTreeMap<u16, Vec<f64>> = BTreeMap::new();
    for (k, x) in w.coaches.iter().enumerate() {
        let Some(j) = x.job else { continue };
        let code = catalogue::role_code(j.role);
        if matches!(j.employer, Employer::College(_)) {
            let e = n.entry(code).or_default();
            e.0 += 1;
            e.1 += u32::from(j.first >= year);
        }
        if j.role != Role::HeadCoach {
            let h = crate::world::staff::hotness(w, k, crate::world::staff::employer_seen(w, j.employer));
            heats.entry(code).or_default().push(h);
        }
    }
    let base = n.into_iter().map(|(c, (n, new))| (c, if n < 8 { 0.8 } else { 1.0 - new as f32 / n as f32 })).collect();
    let heats = heats
        .into_iter()
        .filter(|x| x.1.len() >= 8)
        .map(|(c, mut v)| {
            v.sort_by(f64::same_cmp);
            let cuts = (0..=20).map(|q| v[(q * (v.len() - 1)) / 20] as f32).collect();
            (c, cuts)
        })
        .collect();
    w.folk.ai_promises.odds = Odds { season: year, base, heats };
}

/// The head coach of program `j` tells recruit `i` that his position
/// coach `k` stays through his first season: it pulls on the school's
/// case by how much his development means to him and how far he believes
/// it, and goes in the book today, read every day (`watch`).
fn coach_stays(w: &mut World, i: usize, j: usize, c: usize, k: usize, ear: Ear, truth: f64) {
    let p = &w.people[i];
    let (id, pos) = (p.player.id, p.player.position as u8);
    let wants = super::persona::wanting::own(w, super::persona::Them::Player(id));
    let top = wants.iter().map(|x| x.1).fold(0.0f32, f32::max).max(1e-3);
    let dev = wants.iter().filter(|x| x.0 == WantKind::Development).map(|x| x.1).sum::<f32>() / top;
    let b = belief(w, i, c, ear, super::parts::read_likely(w, i, truth), false);
    let pull = COACH_PULL * (dev as f64).clamp(0.0, 1.0) * COACH_ADDS * b;
    let until = first_season_end(w, i);
    let season = w.people[i].class_of.max(w.dates.season);
    let role = w.coaches[k].job.map_or(0, |x| catalogue::role_code(x.role));
    let today = w.today;
    let x = case::case_mut(w, i, j);
    x.promise = CASE_COACH;
    x.pledge = pull as f32;
    x.pos = pos;
    x.promised = today;
    x.belief = b as f32;
    x.logged = true;
    w.folk.ai_promises.promises.push(AiPromise {
        to: id,
        prog: j as u16,
        coach: c as u32,
        from: From::Recruit,
        kind: CASE_COACH - 1,
        pos,
        made: today,
        season,
        belief: b as f32,
        fact: Fact::CoachJob.code(),
        about: k as u32,
        arg: role,
        until,
        ..Default::default()
    });
}

/// The catalogue part an AI promise read every day stands for.
fn daily_part(x: &AiPromise) -> super::parts::Part {
    super::parts::Part {
        fact: fact(x),
        about: super::parts::About::Coach(x.about),
        arg: x.arg,
        mark: super::parts::Mark::Is,
        n: 0.0,
        when: super::parts::When::Through,
        from: x.made,
        day: x.until,
        year: x.season,
        base: 0.0,
        usage: None,
        weight: 1.0,
        done: None,
        on: None,
    }
}

/// Whether an AI promise is read every day (a coach who stays).
fn daily(x: &AiPromise) -> bool {
    x.fact == Fact::CoachJob.code()
}

/// What a promise read every day comes to today, by the catalogue's own
/// reader at the school: he went elsewhere or the head coach who said it
/// is gone, it lapses; false today, it breaks; true through its window,
/// it's kept.
fn daily_verdict(w: &World, x: &AiPromise, d: Date) -> Option<promise::Verdict> {
    use promise::Verdict as V;
    let Some(i) = person(w, x.to) else { return Some(V::Lapsed) };
    let p = &w.people[i];
    let j = x.prog as usize;
    let here = match p.stage {
        Stage::HighSchool => p.cal.signed.is_none_or(|s| s.program == j),
        Stage::College => p.college == Some(j),
        _ => false,
    };
    if !here || w.programs.get(j).and_then(|q| q.head_coach) != Some(x.coach as usize) {
        return Some(V::Lapsed);
    }
    let team = Team::College(j);
    match catalogue::holds(w, super::talks::PromiseTo::Player(x.to), Some(team), &daily_part(x)) {
        Some(false) => Some(V::Broken(1.0)),
        _ if d >= x.until => Some(V::Kept),
        _ => None,
    }
}

/// Every day: each open promise read every day is read by its fact.
pub(crate) fn watch(w: &mut World, d: Date) {
    // Only read here, on every core and in the book's order.
    let now = &*w;
    let verdicts: Vec<(usize, promise::Verdict)> = (now.folk.ai_promises.promises.par_iter().enumerate())
        .filter(|(_, x)| x.kept.is_none() && !x.lapsed && daily(x))
        .filter_map(|(k, x)| daily_verdict(now, x, d).map(|v| (k, v)))
        .collect();
    for (k, v) in verdicts {
        if matches!(v, promise::Verdict::Broken(_)) && unsigned(w, w.folk.ai_promises.promises[k].to) {
            pitch_ends(w, k);
        } else {
            settle(w, k, v);
        }
    }
}

/// A high school kid who hasn't signed anywhere yet.
fn unsigned(w: &World, id: u32) -> bool {
    person(w, id).is_some_and(|i| w.people[i].stage == Stage::HighSchool && w.people[i].cal.signed.is_none())
}

/// The coach left before the kid signed (Cain 2026-12-10, "No burn before
/// signing"): the pitch is gone, so the school's case turns against it,
/// but nobody is burned and the head coach's trail name doesn't move. A
/// kid whose recruiter leaves before signing day reopens his recruitment;
/// he doesn't call the head coach a liar.
fn pitch_ends(w: &mut World, k: usize) {
    let x = w.folk.ai_promises.promises[k];
    w.folk.ai_promises.promises[k].lapsed = true;
    w.folk.ai_promises.pitches_ended += 1;
    if let Some(i) = person(w, x.to)
        && let Some(c) = w.people[i].cal.cases.iter_mut().find(|c| c.prog == x.prog)
    {
        c.pledge = -c.pledge.abs();
    }
}

/// He enrolls at an AI program that promised him something: the promise
/// goes in the book, judged on his first season there.
pub(crate) fn log_recruit(w: &mut World, i: usize, j: usize) {
    let Some(c) = ai_coach(w, j) else { return };
    let Some(x) = case::of(&w.people[i], j).filter(|x| x.promise != 0 && !x.logged).copied() else { return };
    let season = next_season(w);
    w.folk.ai_promises.promises.push(AiPromise {
        to: w.people[i].player.id,
        prog: j as u16,
        coach: c as u32,
        from: From::Recruit,
        kind: x.promise - 1,
        pos: x.pos,
        made: x.promised,
        season,
        belief: if x.belief > 0.0 { x.belief } else { 0.5 },
        ..Default::default()
    });
}

// ---------------------------------------------------------------------------
// A transfer (the staff's call).

/// The likely look of a promise to a transfer from the role he'd have:
/// a start a starter's 0.9, a rotation man's 0.65, a backup's 0.45; a role
/// 0.95, a backup's 0.65.
fn transfer_likely(k: Kind, role: PlayingTime) -> f64 {
    match (k, role) {
        (Kind::Start, PlayingTime::Starter) => 0.9,
        (Kind::Start, PlayingTime::Rotation) => 0.65,
        (Kind::Start, _) => 0.45,
        (_, PlayingTime::Starter | PlayingTime::Rotation) => 0.95,
        _ => 0.65,
    }
}

/// What the head coach of AI program `j` promises transfer `i` with the
/// role he'd have there: a start (sure for a starter, a stretch for a
/// rotation man) or else a real role (sure for a rotation man, a stretch
/// for a backup). Pure, so the portal reads it while it ranks his schools
/// and again the day he lands. Returns (kind, pull, belief).
pub(crate) fn transfer(w: &World, i: usize, j: usize, role: PlayingTime) -> Option<(Kind, f64, f64)> {
    let c = ai_coach(w, j)?;
    let id = w.people[i].player.id as u64;
    let seed = w.options.seed as u64 ^ (j as u64) << 40 ^ (w.dates.season as u64) << 24 ^ 0x7A11;
    let reads = |k: Kind| match (k, role) {
        (Kind::Start, PlayingTime::Starter) | (Kind::Role, PlayingTime::Rotation | PlayingTime::Starter) => SURE,
        (Kind::Start, PlayingTime::Rotation) | (Kind::Role, _) => STRETCH,
        _ => 0.0,
    };
    let reads = [(Kind::Start, reads(Kind::Start)), (Kind::Role, reads(Kind::Role))];
    let k = pick(w, c, &reads, key_uniform(seed, id), |n| key_uniform(seed ^ 0x10 ^ n as u64, id))?;
    let b = belief(w, i, c, Ear::Himself, transfer_likely(k, role), false);
    let pull = super::dialogue::transfer_pull(w, i, k as u8, role, b);
    Some((k, pull, b))
}

/// He lands at an AI program: what its head coach promised him goes in
/// the book, judged on his first season there.
pub(crate) fn log_transfer(w: &mut World, i: usize, j: usize, role: PlayingTime) {
    let Some((k, _, b)) = transfer(w, i, j, role) else { return };
    let Some(c) = ai_coach(w, j) else { return };
    let season = next_season(w);
    let p = &w.people[i];
    w.folk.ai_promises.promises.push(AiPromise {
        to: p.player.id,
        prog: j as u16,
        coach: c as u32,
        from: From::Transfer,
        kind: k as u8,
        pos: p.player.position as u8,
        made: w.today,
        season,
        belief: b as f32,
        ..Default::default()
    });
}

// ---------------------------------------------------------------------------
// One of his own (the portal window's stay meeting).

/// The players with an open AI promise (the stay meeting gives none to a
/// man who holds one).
pub fn open_ids(w: &World) -> std::collections::HashSet<u32> {
    w.folk.ai_promises.promises.iter().filter(|x| x.kept.is_none() && !x.lapsed).map(|x| x.to).collect()
}

/// The head coach of AI program `j` and one of his non-starters who might
/// leave, with the men coming back at the spot (`others`: their overalls,
/// him left out): he reads where the man ranks next fall (his overall with
/// the coach's stray against theirs) and promises him a start when the
/// read is sure (he is among the starters) or, as a stretch, next in line.
/// Logs it and returns its belief. The caller skips a man who holds an
/// open promise already (`open_ids`).
pub(crate) fn stay(w: &mut World, i: usize, j: usize, others: &[f64]) -> Option<f64> {
    let c = ai_coach(w, j)?;
    let p = &w.people[i];
    let id = p.player.id;
    let pos = p.player.position;
    let seed = w.options.seed as u64 ^ (w.dates.season as u64) << 24 ^ 0x57A1;
    let sd = OWN_NOISE * case::read_noise(w, Some(c)) / 0.6;
    let read = p.player.overall() + sd * normal(seed, id as u64);
    let ahead = others.iter().filter(|&&o| o > read).count();
    let starters = w.programs[j].installed.places(pos).starters.max(1);
    let r = if ahead < starters {
        SURE
    } else if ahead == starters {
        STRETCH
    } else {
        0.0
    };
    pick(w, c, &[(Kind::Start, r)], key_uniform(seed ^ 1, id as u64), |_| key_uniform(seed ^ 2, id as u64))?;
    // How likely it looks to him: the man he must pass (the last starter
    // he'd beat) against his own view of himself.
    let mut sorted: Vec<f64> = others.to_vec();
    sorted.sort_by(|a, b| b.same_cmp(a));
    let bar = sorted.get(starters - 1).copied();
    let me = crate::world::people::self_view(p);
    let likely = bar.map_or(1.0, |b| 0.65 + 0.06 * (me - b - 1.0));
    let b = belief(w, i, c, Ear::Himself, likely, true);
    let season = next_season(w);
    w.folk.ai_promises.promises.push(AiPromise {
        to: id,
        prog: j as u16,
        coach: c as u32,
        from: From::Stay,
        kind: Kind::Start as u8,
        pos: pos as u8,
        made: w.today,
        season,
        belief: b as f32,
        ..Default::default()
    });
    Some(b)
}

/// The day's read (`stay_read`): each player's open playing-time promise
/// from his current head coach at an AI program (the role and his belief),
/// and whether that coach broke one to him.
pub(crate) fn index(w: &World) -> HashMap<u32, (Option<(PlayingTime, f64)>, bool)> {
    let mut m: HashMap<u32, (Option<(PlayingTime, f64)>, bool)> = HashMap::new();
    for x in &w.folk.ai_promises.promises {
        if x.lapsed || w.programs.get(x.prog as usize).and_then(|p| p.head_coach) != Some(x.coach as usize) {
            continue;
        }
        // A coach-stays promise he broke counts as any broken word (lane
        // PW4); it holds no role.
        if daily(x) {
            if x.kept == Some(false) {
                m.entry(x.to).or_default().1 = true;
            }
            continue;
        }
        let role = match Kind::of(x.kind) {
            Some(Kind::Start) => PlayingTime::Starter,
            Some(Kind::Role) => PlayingTime::Rotation,
            _ => continue,
        };
        let e = m.entry(x.to).or_default();
        match x.kept {
            None => {
                if e.0.is_none_or(|o| (role as u8) < (o.0 as u8)) {
                    e.0 = Some((role, x.belief as f64));
                }
            }
            Some(false) => e.1 = true,
            Some(true) => {}
        }
    }
    m
}

// ---------------------------------------------------------------------------
// Judging (once a season).

/// What a promise came to over the season's record.
fn verdict(w: &World, x: &AiPromise) -> promise::Verdict {
    use promise::Verdict as V;
    let Some(i) = person(w, x.to) else { return V::Lapsed };
    let p = &w.people[i];
    let j = x.prog as usize;
    // He left on his own (or never came), or the man who said it is gone:
    // the new head coach isn't bound.
    if p.stage != Stage::College || p.college != Some(j) || w.programs[j].head_coach != Some(x.coach as usize) {
        return V::Lapsed;
    }
    let Some(cs) = w.college.as_ref().filter(|c| c.on_engine && c.year == x.season) else { return V::Lapsed };
    let id = p.player.id;
    let team = cs.results.get(j).map_or(0, |r| r.games());
    let missed = p.player.history.last().filter(|h| h.level.is_college()).map_or(0, |h| h.games_missed);
    let healthy = team.saturating_sub(missed);
    if team == 0 || 3 * healthy < team || healthy < 2 {
        return V::Lapsed;
    }
    let played = cs.snaps.get(&id).map_or(0, |s| s.1);
    let starts = cs.starts.get(&id).copied().unwrap_or(0);
    let kind = Kind::of(x.kind);
    let r = match kind {
        Some(Kind::Start) => {
            let from = if x.from == From::Recruit { FRESH_START_FROM } else { 0 };
            let open = healthy.saturating_sub(from).max(1);
            (starts.min(open) as f64 / open as f64) / promise::KEPT_SHARE
        }
        Some(Kind::Role) => {
            let h = healthy as f64;
            (played as f64 / (ROLE_GAMES * h)).max(starts as f64 / (ROLE_STARTS * h))
        }
        Some(Kind::Position) => f64::from(p.player.position as u8 == x.pos),
        Some(Kind::Early) => f64::from(played >= 1),
        Some(Kind::NoRedshirt) => {
            let division = w.programs[j].division;
            f64::from(played > crate::world::eligibility::free_games_of(p, x.season, division))
        }
        // AI staffs never make one (`pledge::Kind::Usage`).
        Some(Kind::Usage) | None => return V::Lapsed,
    };
    if r >= 1.0 { V::Kept } else { V::Broken((1.0 - r).clamp(0.0, 1.0)) }
}

/// Three days after the FBS regular season ends: every open promise for
/// this season is judged and paid out, the names fade a quarter, and
/// promises judged more than two seasons ago go.
pub(crate) fn day(w: &mut World, d: Date) {
    if d == w.dates.fall_camp && w.folk.ai_promises.odds.season < w.dates.season {
        read_odds(w);
    }
    watch(w, d);
    if d != w.dates.fbs_regular_end.add(3) || w.folk.ai_promises.judged >= w.dates.season {
        return;
    }
    judge(w);
}

/// The season's judging (`day`).
pub(crate) fn judge(w: &mut World) {
    let season = w.dates.season;
    w.folk.ai_promises.judged = season;
    // The names fade a quarter of the way to neutral a year.
    let trail = &mut w.folk.ai_promises.trail;
    for v in trail.values_mut() {
        *v *= NAME_FADE;
    }
    trail.retain(|_, v| v.abs() >= 0.005);
    let open: Vec<usize> = (0..w.folk.ai_promises.promises.len())
        .filter(|&k| {
            let x = &w.folk.ai_promises.promises[k];
            x.kept.is_none() && !x.lapsed && x.season <= season && !daily(x)
        })
        .collect();
    let verdicts: Vec<(usize, promise::Verdict)> =
        open.into_iter().map(|k| (k, verdict(w, &w.folk.ai_promises.promises[k]))).collect();
    for (k, v) in verdicts {
        settle(w, k, v);
    }
    // Two seasons of judged promises are kept (the record a recruit hears);
    // the burned are kept while they are still in football.
    w.folk.ai_promises.promises.retain(|x| (x.kept.is_none() && !x.lapsed) || x.season + 2 > season);
    let burned = std::mem::take(&mut w.folk.ai_promises.burned);
    w.folk.ai_promises.burned =
        burned.into_iter().filter(|&id| person(w, id).is_some_and(|i| w.people[i].stage != Stage::Done)).collect();
}

/// He left the program (sanity check J4, `leaving::close`): its open
/// promises to him close today, not at the season's judging. He left on
/// his own: it lapses, as the judging reads a man gone (`verdict`). His
/// staff let him go (cut or dismissed): broken in full, as yours is.
pub(crate) fn he_left(w: &mut World, id: u32, prog: usize, sent: bool) {
    let open: Vec<usize> = (0..w.folk.ai_promises.promises.len())
        .filter(|&k| {
            let x = &w.folk.ai_promises.promises[k];
            x.to == id && x.prog as usize == prog && x.kept.is_none() && !x.lapsed
        })
        .collect();
    for k in open {
        settle(w, k, if sent { promise::Verdict::Broken(1.0) } else { promise::Verdict::Lapsed });
    }
}

/// Pays a verdict out: his trust and mood, his friends', the coach's name
/// and the burned list.
fn settle(w: &mut World, k: usize, v: promise::Verdict) {
    use promise::Verdict as V;
    let x = w.folk.ai_promises.promises[k];
    let trail_heard = matches!(x.from, From::Recruit | From::Transfer);
    let Some(i) = person(w, x.to) else {
        w.folk.ai_promises.promises[k].lapsed = true;
        return;
    };
    match v {
        V::Lapsed | V::Released(_) => w.folk.ai_promises.promises[k].lapsed = true,
        V::Kept => {
            w.folk.ai_promises.promises[k].kept = Some(true);
            let p = &mut w.people[i];
            if p.trust_in == x.coach {
                p.trust = (p.trust + promise::kept_trust(x.belief)).clamp(0.0, 1.0);
            }
            p.mood = (p.mood + 0.1 * 1.4).clamp(-1.0, 1.0);
            if trail_heard {
                let t = w.folk.ai_promises.trail.entry(x.coach).or_insert(0.0);
                *t = (*t + KEPT_NAME).clamp(-1.0, 1.0);
            }
        }
        V::Broken(share) => {
            // A fact read every day costs by who controls it (lane PW4: a
            // coach can leave on his own, shared 0.6); the playing-time
            // kinds keep P1's cost.
            let blame = if daily(&x) { catalogue::entry(fact(&x)).control.blame() } else { 1.0 };
            let scale = promise::broken_scale(x.belief, share) * blame;
            {
                let e = &mut w.folk.ai_promises.promises[k];
                e.kept = Some(false);
                e.missed = share as f32;
            }
            let dt = -0.22 * scale;
            let prog = w.program_name(x.prog as usize).to_string();
            let p_pos = w.people[i].player.position;
            let what = if daily(&x) {
                let name =
                    w.coaches.get(x.about as usize).map_or_else(|| "his position coach".into(), |c| c.name.clone());
                format!("that {name} would stay as his position coach")
            } else {
                Kind::of(x.kind).map_or_else(String::new, |kind| {
                    kind.words(crate::positions::Position::ALL.get(x.pos as usize).copied().unwrap_or(p_pos))
                })
            };
            // Before he signs, the school's case turns against it: its
            // pull counts the other way.
            if w.people[i].stage == Stage::HighSchool
                && let Some(c) = w.people[i].cal.cases.iter_mut().find(|c| c.prog == x.prog)
            {
                c.pledge = -c.pledge.abs();
            }
            let p = &mut w.people[i];
            if p.trust_in == x.coach {
                p.trust = (p.trust + dt).clamp(0.0, 1.0);
            }
            p.mood = (p.mood + 1.4 * dt).clamp(-1.0, 1.0);
            let age = p.row_age();
            p.note(format!("At {age} he felt let down at {prog}: his head coach had promised him {what}."));
            let id = p.player.id;
            for f in super::ties::friends(w, id) {
                if let Some(j) = person(w, f)
                    && w.people[j].trust_in == x.coach
                {
                    w.people[j].trust = (w.people[j].trust - 0.04 * scale).max(0.0);
                }
            }
            if trail_heard {
                let t = w.folk.ai_promises.trail.entry(x.coach).or_insert(0.0);
                *t = (*t - BROKEN_NAME * scale).clamp(-1.0, 1.0);
            }
            let b = &mut w.folk.ai_promises.burned;
            if let Err(at) = b.binary_search(&id) {
                b.insert(at, id);
            }
        }
    }
}
