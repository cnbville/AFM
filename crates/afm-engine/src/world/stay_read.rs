//! The day's read (playtest bug 15, Cain 2026-11-13): on the day a college
//! player decides on the portal (a window's day, and at your program the
//! day after his talk with you), he reads his whole situation again, not
//! only the lean his fall camp role set. Cain: "it should look at
//! everything ... it's highly illogical that a young player who's in a
//! starting position and promised playing time decides to leave."
//!
//! The parts, each agreed with Cain on 2026-11-13 (sizes proposed, not
//! confirmed):
//! - his own guess of his place next fall: who ahead of him at his spot
//!   is leaving, against his view of himself (never the depth chart);
//! - after a head coach change, the old staff's role counts half and his
//!   own guess fills the other half (he has had no practice under the new
//!   man before a January window);
//! - your word on his role (an open playing-time promise) replaces both,
//!   by how much he believes it ([`promise_belief`], the hook the promises
//!   lane P1 fills), and holds him on its own;
//! - a young starter with two seasons or more left;
//! - a promise his head coach broke (an AI head coach's too since the
//!   promises lane P2);
//! - trust in his current head coach, his mood today;
//! - his bonds with his head coach and position coach, and being passed
//!   over at camp for the coach's guy (coach and player bonds, 2026-11-17);
//! - bad news from home (a sick parent, a death, homesickness) by how far
//!   home is: it pushes a man far off and holds one near it (gap 10,
//!   2026-12-23);
//! - his NIL pay against the going rate at his level: an underpaid man
//!   leans out, a well-paid one who wants out may stay for the money.
//!
//! The read is a factor on his lean, held to [`READ_MIN`]-[`READ_MAX`]: a
//! strong hold, never a lock. It replaces the previous day's read, so it
//! counts once.
//!
//! An FBS starter then weighs what waits for him elsewhere (Cain
//! 2026-12-22, `elsewhere`): real money or a bigger stage, by who he is.
//! It is a reason of its own, so it is added on top of the read, outside
//! the levelling and the limit.

use crate::same::Same;
use std::collections::HashMap;
use std::sync::OnceLock;

use rayon::prelude::*;

use crate::calendar::Date;
use crate::player::PlayingTime;

use super::data::Division;
use super::elsewhere::{self, BIGGER_STAGE, COACHES_GONE, MORE_MONEY};
use super::folk::talks::{PromiseKind, PromiseTo};
use super::{Stage, World};

/// The read's floor and ceiling (agreed: a strong hold, never a lock).
pub(crate) const READ_MIN: f64 = 0.35;
pub(crate) const READ_MAX: f64 = 2.0;

/// The lean event that takes the previous day's read back out, so a new
/// read replaces it. Screens skip it ([`is_read`]).
pub const READ_UNDO: &str = "his earlier read, replaced";

const OLD_ROLE_HALF: &str = "the old staff's role counts half under a new head coach";
pub(crate) const YOUR_WORD: &str = "his head coach's word on his role";
const SEES_START: &str = "sees himself starting next fall";
const SEES_NEXT: &str = "sees himself next in line next fall";
const YOUNG_STARTER: &str = "a young starter with seasons left";
pub(crate) const PROMISE_OPEN: &str = "a promise from his head coach";
const PROMISE_BROKEN: &str = "his head coach broke a promise";
const TRUSTS: &str = "trusts his head coach";
pub(crate) const DOUBTS: &str = "doesn't trust his head coach";
/// Coach and player bonds (section 7): x (1 - 0.4 x closeness to the head
/// coach) x (1 - 0.25 x closeness to his position coach).
const CLOSE: &str = "close to his coaches";
/// Favoritism (bonds section 8): passed over at camp for a man the head
/// coach is close to.
const PASSED: &str = "passed over for the coach's guy";
const HAPPY: &str = "happy where he is";
pub(crate) const UNHAPPY: &str = "unhappy where he is";
const PAID: &str = "well paid where he is";
pub(crate) const UNDERPAID: &str = "underpaid where he is";
const CONTRACT: &str = "a multi-year NIL deal with a buyout";
pub(crate) const LIMIT: &str = "the day's read held at its limit";
/// The college sports law (`sports_act`): his free transfer is used, so
/// he'd sit his first season anywhere at his level.
pub(crate) const WOULD_SIT: &str = "would sit out his first season at another school";
/// Bad news from home (`Background::news`): what it does to him by how far
/// from home he is.
const ILL_FAR: &str = "a sick parent back home";
const ILL_NEAR: &str = "close to home with a sick parent";
const LOSS_FAR: &str = "far from his family after a loss";
const LOSS_NEAR: &str = "near his family after a loss";
const MISSES_HOME: &str = "homesick";
pub(crate) const LEVEL: &str = "against every player's read at his level";

/// Every lean event the day's read writes.
const READS: [&str; 28] = [
    READ_UNDO,
    OLD_ROLE_HALF,
    YOUR_WORD,
    SEES_START,
    SEES_NEXT,
    YOUNG_STARTER,
    PROMISE_OPEN,
    PROMISE_BROKEN,
    TRUSTS,
    DOUBTS,
    CLOSE,
    PASSED,
    HAPPY,
    UNHAPPY,
    PAID,
    UNDERPAID,
    CONTRACT,
    LIMIT,
    LEVEL,
    COACHES_GONE,
    WOULD_SIT,
    MORE_MONEY,
    BIGGER_STAGE,
    ILL_FAR,
    ILL_NEAR,
    LOSS_FAR,
    LOSS_NEAR,
    MISSES_HOME,
];

/// Whether a lean event belongs to the day's read.
pub(crate) fn is_read(why: &str) -> bool {
    READS.contains(&why)
}

/// His own guess (3a): sees himself starting next fall ×0.6, next in line
/// ×0.85, with no head coach change (with one, the guess fills the open
/// half of his role instead).
const START_HOLD: f64 = 0.6;
const NEXT_HOLD: f64 = 0.85;
/// A young starter (item 4): two seasons or more left.
const YOUNG_HOLD: f64 = 0.7;
/// An open playing-time promise from his head coach (item 5), times his belief.
const PROMISE_HOLD: f64 = 0.4;
/// A playing-time promise his head coach broke (item 5).
const BROKEN_PUSH: f64 = 1.4;
/// NIL (item 10): his money want, ×6 (six wants sum to 1), held to 0-2.
const PAID_HOLD: f64 = 0.15;
const UNDERPAID_PUSH: f64 = 0.2;
/// A multi-year deal's buyout holds him (the new NIL scheme, item 12): up
/// to this much less lean once the buyout reaches a year at his level's
/// going rate. Courts haven't held these contracts binding (Duke couldn't
/// keep Darian Mensah, January 2026), so it is a cost to leaving, not a
/// lock (proposed, not confirmed).
const CONTRACT_HOLD: f64 = 0.2;

/// Bad news from home by the distance to it: the push on a man a long way
/// off, and what being next door to it takes off that. A sick parent pushes
/// a far man out by half and holds a near one by 15%; a death by 20% and
/// 10%; homesickness only pushes. Each scales with how much home means to
/// him. Proposed, not confirmed (NCAA, May 2022: 27% of the male athletes
/// who weighed the portal named family or personal reasons).
const ILL: (f64, f64) = (0.5, 0.65);
const LOSS: (f64, f64) = (0.2, 0.3);
const HOMESICK: (f64, f64) = (0.5, 0.5);

/// What the news from home does to his lean here, and in what words: None
/// when nothing weighs on him, or nothing worth a word.
pub(crate) fn from_home(w: &World, i: usize) -> Option<(&'static str, f64)> {
    use super::background::HomeNews;
    let p = &w.people[i];
    let ((push, back), far, near) = match p.bg.news {
        HomeNews::ParentIll => (ILL, ILL_FAR, ILL_NEAR),
        HomeNews::Death => (LOSS, LOSS_FAR, LOSS_NEAR),
        HomeNews::Homesick => (HOMESICK, MISSES_HOME, MISSES_HOME),
        // A lost job weighs on his money, not on where he is.
        HomeNews::JobLoss | HomeNews::None => return None,
    };
    let close = super::recruiting::drive(super::folk::life::miles_from_home(w, p)?);
    let want = (6.0 * p.family.own_wants.close_to_home).clamp(0.5, 1.6);
    let f = 1.0 + want * (push - back * close);
    ((f - 1.0).abs() > 0.01).then_some((if f > 1.0 { far } else { near }, f))
}

/// The share of his lean the news from home put there, at his last read: a
/// man leaves for his family that often when he goes (`Why::Home`).
pub(crate) fn home_share(p: &super::Person) -> f64 {
    last_read(p).find(|e| [ILL_FAR, LOSS_FAR, MISSES_HOME].contains(&e.0)).map_or(0.0, |e| (1.0 - 1.0 / e.1).max(0.0))
}

/// His place next fall as he guesses it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Next {
    Start,
    InLine,
    Behind,
}

impl Next {
    fn role(self) -> PlayingTime {
        match self {
            Next::Start => PlayingTime::Starter,
            Next::InLine => PlayingTime::Rotation,
            Next::Behind => PlayingTime::Backup,
        }
    }
}

/// What the read needs about the world, worked out once a day.
pub(crate) struct Ctx {
    /// The season the decision belongs to.
    label: i32,
    /// Players coming back next fall, by (program, position): (id, overall).
    returning: HashMap<(usize, usize), Vec<(u32, f64)>>,
    /// The median NIL pay by (level, position, role): the going rate.
    nil_median: HashMap<(u8, usize, u8), f64>,
    nil_era: bool,
    /// Your program, when you are its head coach: the promises in
    /// `folk.promises` are yours there.
    mine: Option<usize>,
    /// The read decides who leaves, not how many (proposed, not
    /// confirmed): each division's reads are divided by their mean,
    /// weighted by the lean they act on.
    level: HashMap<Division, f64>,
    /// The AI staffs' promises by player: an open playing-time one from
    /// his current head coach (role, belief), and whether that coach broke
    /// one (promises lane P2).
    ai: HashMap<u32, (Option<(PlayingTime, f64)>, bool)>,
    /// Your players' money next year as July 1 will pay it: your desk's
    /// deals (`front_office::college::next_year_pay`), by id. Empty when
    /// the desk doesn't pay a program of yours.
    next_deal: HashMap<u32, f64>,
    /// What a starter will hold once his school has offered him what keeps
    /// him, by id, for a read made before the window (`chances`): it makes
    /// that offer the day it opens (`nil_bid::keep_offers`). Empty in the
    /// window's own read, which finds the offers made.
    keeps: HashMap<u32, super::nil_bid::Held>,
    /// Level only this division (your staff's read of your own players,
    /// sanity check J1): its level is the same number, worked out without
    /// every other division's reads. None levels them all.
    only: Option<Division>,
    /// What waits for an FBS starter elsewhere (`elsewhere`), read the
    /// first time one is read.
    board: OnceLock<elsewhere::Board>,
}

/// The money level a program pays at: Power 4, the rest of FBS, FCS, below.
fn money_level(w: &World, c: usize, year: i32) -> u8 {
    let prog = &w.programs[c];
    match prog.division {
        Division::FBS if prog.power_conference(year) => 0,
        Division::FBS => 1,
        Division::FCS => 2,
        _ => 3,
    }
}

fn role_key(r: Option<PlayingTime>) -> u8 {
    r.map_or(9, |x| x as u8)
}

impl Ctx {
    /// His school's offer to keep him and the deal he holds for next year.
    fn held(&self, p: &super::Person) -> super::nil_bid::Held {
        self.keeps.get(&p.player.id).copied().unwrap_or((p.cal.nil_keep, p.cal.nil_deal))
    }

    pub(crate) fn new(w: &World, label: i32) -> Ctx {
        Ctx::build(w, label, None)
    }

    /// The read's context for one division's players (sanity check J1:
    /// your staff's read of your own men, read only). Every number a
    /// player of that division reads is the same as [`Ctx::new`]'s.
    pub(crate) fn of_division(w: &World, label: i32, div: Division) -> Ctx {
        Ctx::build(w, label, Some(div))
    }

    fn build(w: &World, label: i32, only: Option<Division>) -> Ctx {
        let mut returning: HashMap<(usize, usize), Vec<(u32, f64)>> = HashMap::new();
        let mut pay: HashMap<(u8, usize, u8), Vec<f64>> = HashMap::new();
        let nil_era = super::ncaa::nil_era(label);
        for p in w.people.iter() {
            if p.stage != Stage::College {
                continue;
            }
            let Some(c) = p.college else { continue };
            let div = w.programs[c].division;
            let pos = p.player.position.index();
            if nil_era {
                // What schools and collectives pay, apart from his own
                // brand deals (2026-11-18: before, his whole NIL income).
                pay.entry((money_level(w, c, label), pos, role_key(p.last_role))).or_default().push(p.nil_paid());
            }
            if p.cal.portal.is_some()
                || p.cal.declare_plan == Some(true)
                || super::college::no_season_left(p, div, label)
            {
                continue;
            }
            returning.entry((c, pos)).or_default().push((p.player.id, p.player.overall()));
        }
        for v in returning.values_mut() {
            v.sort_by(|a, b| b.1.same_cmp(&a.1));
        }
        let nil_median = pay
            .into_iter()
            .map(|(k, mut v)| {
                v.sort_by(|a, b| a.same_cmp(b));
                (k, v[v.len() / 2])
            })
            .collect();
        let mine = super::front_office::program(w);
        let ai = super::folk::ai_promise::index(w);
        let next_deal = mine.map(|j| super::front_office::college::next_year_pay(w, j)).unwrap_or_default();
        let mut ctx = Ctx {
            label,
            returning,
            nil_median,
            nil_era,
            mine,
            level: HashMap::new(),
            ai,
            next_deal,
            keeps: HashMap::new(),
            only,
            board: OnceLock::new(),
        };
        ctx.levels(w);
        ctx
    }

    /// Each division's level (the reads divided by their mean).
    fn levels(&mut self, w: &World) {
        let ctx = &*self;
        let mut sums: HashMap<Division, (f64, f64)> = HashMap::new();
        for i in readable(w) {
            let p = &w.people[i];
            let div = w.programs[p.college.unwrap()].division;
            if ctx.only.is_some_and(|d| d != div) {
                continue;
            }
            let prev: f64 = p.cal.lean_events.iter().filter(|e| is_read(e.1)).map(|e| e.2).product();
            let lean = p.cal.lean / prev;
            let f: f64 = raw(w, ctx, i, &What::NOW).iter().flatten().map(|x| x.1).product();
            let s = sums.entry(div).or_default();
            s.0 += lean * f;
            s.1 += lean;
        }
        self.level = sums.into_iter().filter(|x| x.1.0 > 0.0).map(|(d, (a, b))| (d, b / a)).collect();
    }

    /// The window's day at the AI programs (promises lane P2): each head
    /// coach's stay meeting may give a non-starter coming back his word on
    /// a start next fall (`ai_promise::stay`); then the read sees it.
    fn ai_stays(&mut self, w: &mut World) {
        let mut asks: Vec<(usize, usize, Vec<f64>)> = Vec::new();
        let open = super::folk::ai_promise::open_ids(w);
        for i in readable(w) {
            let p = &w.people[i];
            let Some(c) = p.college else { continue };
            if Some(c) == self.mine || p.last_role == Some(PlayingTime::Starter) {
                continue;
            }
            let id = p.player.id;
            if open.contains(&id) {
                continue;
            }
            let Some(back) = self.returning.get(&(c, p.player.position.index())) else { continue };
            if !back.iter().any(|x| x.0 == id) {
                continue;
            }
            asks.push((i, c, back.iter().filter(|x| x.0 != id).map(|x| x.1).collect()));
        }
        let mut made = false;
        for (i, c, others) in asks {
            made |= super::folk::ai_promise::stay(w, i, c, &others).is_some();
        }
        if made {
            self.ai = super::folk::ai_promise::index(w);
            self.levels(w);
        }
    }
}

/// The college players the read reads: a lean, not in the portal, not at
/// a junior college.
fn readable(w: &World) -> impl Iterator<Item = usize> + '_ {
    (0..w.people.len()).filter(|&i| {
        let p = &w.people[i];
        p.stage == Stage::College
            && p.cal.lean > 0.0
            && p.cal.portal.is_none()
            && p.college.is_some_and(|c| w.programs[c].division != Division::JUCO)
    })
}

/// The lean base of a role (the fall camp lean's own: `college::lean_checkpoint`).
fn base(role: PlayingTime) -> f64 {
    let rates = crate::career::PIPELINE.portal_entry;
    match role {
        PlayingTime::Starter => rates.rotation / 3.0,
        PlayingTime::Rotation => rates.rotation,
        _ => rates.backup,
    }
}

/// What seeing himself in a role next fall holds him by (3a).
fn hold(role: PlayingTime) -> f64 {
    match role {
        PlayingTime::Starter => START_HOLD,
        PlayingTime::Rotation => NEXT_HOLD,
        _ => 1.0,
    }
}

/// His guess at his place next fall (3a): the returning men at his spot
/// he thinks he is better than, by his own view of himself against what he
/// sees of them every day. Never the depth chart.
pub(crate) fn next_fall(w: &World, ctx: &Ctx, i: usize) -> Next {
    let p = &w.people[i];
    let Some(c) = p.college else { return Next::Behind };
    let pos = p.player.position;
    let view = super::people::self_view(p);
    let ahead = ctx
        .returning
        .get(&(c, pos.index()))
        .map_or(0, |v| v.iter().filter(|x| x.0 != p.player.id && x.1 > view).count());
    let slots = w.programs[c].installed.places(pos);
    if ahead < slots.starters {
        Next::Start
    } else if ahead < slots.starters + slots.rotation.max(1) {
        Next::InLine
    } else {
        Next::Behind
    }
}

/// How much he believes his head coach's promise, 0.2-1: the promise's
/// own belief (the promises design, section 4; lane P1), which moves each
/// week with what he sees and what you say. A promise not heard yet is
/// heard now. Held to 0.2-1 as before, since the day's read multiplies
/// by it.
pub(crate) fn promise_belief(w: &World, _ctx: &Ctx, i: usize, pr: &super::folk::talks::Promise) -> f64 {
    let b = if pr.belief > 0.0 {
        pr.belief as f64
    } else {
        super::folk::promise::belief_own(w, i, pr.kind, &pr.terms, pr.backed)
    };
    b.clamp(0.2, 1.0)
}

/// The role a playing-time promise gives him.
pub(crate) fn promised_role(kind: PromiseKind) -> Option<PlayingTime> {
    match kind {
        PromiseKind::Start | PromiseKind::Join(0) => Some(PlayingTime::Starter),
        PromiseKind::Snaps | PromiseKind::Join(_) => Some(PlayingTime::Rotation),
        PromiseKind::Place(r) => Some(match r {
            0 => PlayingTime::Starter,
            1 => PlayingTime::Rotation,
            _ => PlayingTime::Backup,
        }),
        _ => None,
    }
}

/// The current head coach's playing-time promises to him at your program:
/// (the best open one, any broken). An AI head coach's are in `Ctx::ai`
/// (lane P2). Only the current head coach's count (Cain, item 5): a new job
/// clears the old ones (`takeover::begin`).
fn promises<'a>(w: &'a World, ctx: &Ctx, i: usize) -> (Option<&'a super::folk::talks::Promise>, bool) {
    let p = &w.people[i];
    if ctx.mine.is_none() || p.college != ctx.mine {
        return (None, false);
    }
    let id = p.player.id;
    let mut open: Option<&super::folk::talks::Promise> = None;
    let mut broken = false;
    for pr in &w.folk.promises {
        if pr.to != PromiseTo::Player(id) {
            continue;
        }
        let Some(role) = promised_role(pr.kind) else { continue };
        match pr.kept {
            None => {
                if open.and_then(|o| promised_role(o.kind)).is_none_or(|r| (role as u8) < (r as u8)) {
                    open = Some(pr);
                }
            }
            Some(false) => broken = true,
            Some(true) => {}
        }
    }
    (open, broken)
}

/// The day's read on player `i`: the parts and their product, levelled
/// against his division's and held to the floor and ceiling. Empty when
/// he has no lean to read.
pub(crate) fn read(w: &World, ctx: &Ctx, i: usize) -> Vec<(&'static str, f64)> {
    read_if(w, ctx, i, &What::NOW)
}

/// A what-if on the day's read (sanity check J1, read only: nothing in
/// the world moves): his trust in his head coach and his mood moved by
/// these, and a word on his role as he would hear it now (the role and
/// his belief). [`What::NOW`] reads him as he is, so `read` is unchanged.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct What {
    pub trust: f32,
    pub mood: f32,
    pub word: Option<(PlayingTime, f64)>,
}

impl What {
    pub(crate) const NOW: What = What { trust: 0.0, mood: 0.0, word: None };
}

/// The day's read as it would be with `what` (see [`What`]).
pub(crate) fn read_if(w: &World, ctx: &Ctx, i: usize, what: &What) -> Vec<(&'static str, f64)> {
    let Some(mut parts) = raw(w, ctx, i, what) else { return Vec::new() };
    let div = w.programs[w.people[i].college.unwrap()].division;
    if let Some(&k) = ctx.level.get(&div)
        && (k - 1.0).abs() > 0.01
    {
        parts.push((LEVEL, k));
    }
    let total: f64 = parts.iter().map(|x| x.1).product();
    let held = total.clamp(READ_MIN, READ_MAX);
    if (held - total).abs() > 1e-9 {
        parts.push((LIMIT, held / total));
    }
    // A rule, not a feeling: outside the levelling and the limit, so the
    // men it holds don't push the rest of the division out.
    let mut held = held;
    if let Some(f) = super::sports_act::sit_hold(w, &w.people[i], div, ctx.label) {
        parts.push((WOULD_SIT, f));
        held *= f;
    }
    let away = pull(w, ctx, i, &parts, held);
    parts.extend(away);
    parts
}

/// What waits for him elsewhere (`elsewhere`), on top of his read `parts`
/// (their product `held`): the days here that move his lean move it too,
/// his trust, his bonds, his mood, a promise broken, a talk with you.
fn pull(w: &World, ctx: &Ctx, i: usize, parts: &[(&'static str, f64)], held: f64) -> Vec<(&'static str, f64)> {
    let Some((best, felt, lean)) = weighed(w, ctx, i, parts) else { return Vec::new() };
    let era = ctx.board.get().map_or(1.0, elsewhere::Board::era);
    elsewhere::parts(&best, era, lean * held, felt)
}

/// His best place elsewhere, how far his days here move it, and his lean
/// without the last read.
fn weighed(w: &World, ctx: &Ctx, i: usize, parts: &[(&'static str, f64)]) -> Option<(elsewhere::Best, f64, f64)> {
    const FELT: [&str; 9] = [PROMISE_OPEN, PROMISE_BROKEN, TRUSTS, DOUBTS, CLOSE, PASSED, HAPPY, UNHAPPY, CONTRACT];
    let p = &w.people[i];
    if w.programs[p.college?].division != Division::FBS || p.last_role != Some(PlayingTime::Starter) {
        return None;
    }
    let board = ctx.board.get_or_init(|| elsewhere::Board::new(w, ctx.label));
    let best = elsewhere::best(w, board, ctx.label, i, (money_next(w, ctx, i), buyout_next(ctx, p)))?;
    let read: f64 = parts.iter().filter(|x| FELT.contains(&x.0)).map(|x| x.1).product();
    let (mut lean, mut since) = (p.cal.lean, 1.0);
    for e in &p.cal.lean_events {
        if is_read(e.1) {
            lean /= e.2;
        } else if !super::college::CAMP_ROLES.contains(&e.1) && !elsewhere::NOT_FELT.contains(&e.1) {
            since *= e.2;
        }
    }
    Some((best, (read * since).clamp(FELT_MIN, FELT_MAX), lean))
}

/// Every FBS starter's best place elsewhere today (`debug::elsewhere`).
#[cfg(feature = "debug")]
pub(crate) fn elsewhere_rows(w: &World, label: i32) -> Vec<crate::debug::Elsewhere> {
    let ctx = Ctx::new(w, label);
    readable(w)
        .filter_map(|i| {
            let parts = raw(w, &ctx, i, &What::NOW)?;
            let (b, felt, _) = weighed(w, &ctx, i, &parts)?;
            Some(crate::debug::Elsewhere {
                person: i,
                school: b.school,
                money: b.money,
                place: b.place,
                call: b.call,
                hold: b.hold,
                gone: b.gone,
                chance: b.chance(),
                felt,
            })
        })
        .collect()
}

/// Every college man with a season left after `label` and his chance to
/// enter its winter window, as that window would draw him from today
/// (`recruiting::portal_open`): his lean, with the day's read of it at FBS.
/// Before fall camp nobody's lean is this season's yet: an FBS starter is his
/// role's own rate and what waits elsewhere, and there is none to give for
/// anyone else. For his staff's class plan (`who_leaves`), which sees it only
/// through its own eye. In roster order.
pub(crate) fn chances(w: &World, label: i32) -> Vec<(usize, Option<f64>)> {
    let men: Vec<usize> = (0..w.programs.len())
        .flat_map(|j| w.programs[j].roster.iter().map(move |&i| (j, i)))
        .filter(|&(j, i)| {
            let (p, prog) = (&w.people[i], &w.programs[j]);
            p.stage == Stage::College
                && p.college == Some(j)
                && prog.division != Division::JUCO
                && !super::ncaa::service_academy(prog)
                && p.cal.portal.is_none()
                && p.cut_here().is_none()
                && p.cal.declare_plan != Some(true)
                && !super::college::no_season_left(p, prog.division, label)
        })
        .map(|x| x.1)
        .collect();
    let fbs = |i: usize| w.people[i].college.is_some_and(|j| w.programs[j].division == Division::FBS);
    let starts = |i: usize| w.people[i].last_role == Some(PlayingTime::Starter);
    let mut ctx = Ctx::of_division(w, label, Division::FBS);
    let top: Vec<usize> = men.iter().copied().filter(|&i| fbs(i) && starts(i)).collect();
    ctx.keeps = super::nil_bid::keeps_ahead(w, &top);
    let camp = w.today >= w.dates.fall_camp;
    let era = super::recruiting::era_factor(label, w.changes.rules(label).transfer);
    men.into_par_iter()
        .map(|i| {
            let p = &w.people[i];
            let chance = if camp {
                Some(if fbs(i) { lean_if(w, &ctx, i, &What::NOW) } else { p.cal.lean } * era)
            } else if fbs(i) && starts(i) {
                let board = ctx.board.get_or_init(|| elsewhere::Board::new(w, label));
                let here = (money_next(w, &ctx, i), buyout_next(&ctx, p));
                let away = elsewhere::best(w, board, label, i, here).map_or(0.0, |b| b.chance());
                Some(base(PlayingTime::Starter) * era + away)
            } else {
                None
            };
            (i, chance.map(|x| x.clamp(0.0, 1.0)))
        })
        .collect()
}

/// How far his days here move what waits elsewhere (proposed, not
/// confirmed): never closed, never more than twice.
const FELT_MIN: f64 = 0.2;
const FELT_MAX: f64 = 2.0;

/// His money for next year where he is, the year he would leave for: at
/// your program the deal your desk has him on for next July (a raise in the
/// spring holds him in the spring window, a cut pushes him), elsewhere what
/// his school and collective paid him (never his own brand deals, which go
/// with him) or a deal he holds for next year (2026-11-18: before, last
/// July's whole NIL income, brand money in). His school's keep-him offer
/// (the new NIL scheme, item 9) stands in place of last July's money, and a
/// multi-year deal (item 12) counts too.
fn money_next(w: &World, ctx: &Ctx, i: usize) -> f64 {
    let p = &w.people[i];
    let year = super::nil_bid::deal_year(w.today);
    let (keep, deal) = ctx.held(p);
    let base = match ctx.next_deal.get(&p.player.id) {
        Some(&x) if p.college == ctx.mine => x,
        // Once his school has made its offer, last year's one-year money is
        // over: the offer is what it says he is worth.
        _ => {
            let next = deal.filter(|d| d.pays(year)).map_or(0.0, |d| d.amount);
            if keep.is_some() { next } else { next.max(p.nil_paid()) }
        }
    };
    let held = base.max(keep.map_or(0.0, |k| k.0)).max(deal.filter(|d| d.contract()).map_or(0.0, |d| d.amount));
    // An offer to keep him does for him what his market price would: his
    // head coach and his position coach talked him to it (`dealing`,
    // delegation step 4).
    match keep.filter(|k| k.0 >= held && p.college != ctx.mine) {
        Some(_) => held * p.college.map_or(1.0, |c| super::dealing::said(w, c, i)),
        None => held,
    }
}

/// What leaving would cost him, or the school that takes him, on the deal he
/// holds for next year (item 12).
fn buyout_next(ctx: &Ctx, p: &super::Person) -> f64 {
    ctx.held(p).1.map_or(0.0, |d| d.buyout())
}

/// The read's own parts, before levelling and the limit; none for a man there
/// is nothing to read of. A man with nothing on his mind has an empty list
/// and is read like anyone: his level's average and what waits elsewhere
/// still count (until 2026-12-24 an empty list skipped both).
fn raw(w: &World, ctx: &Ctx, i: usize, what: &What) -> Option<Vec<(&'static str, f64)>> {
    let p = &w.people[i];
    let mut parts: Vec<(&'static str, f64)> = Vec::new();
    if p.stage != Stage::College || p.cal.lean <= 0.0 {
        return None;
    }
    let c = p.college?;
    // Your word decided it (no future here, play elsewhere, last choice):
    // nothing more to read this year (`folk::future`).
    if super::folk::future::decided(p).is_some() {
        return None;
    }
    let div = w.programs[c].division;
    // The fall camp base: the first event when it is a role.
    let camp = p.cal.lean_events.first().filter(|e| super::college::CAMP_ROLES.contains(&e.1) && e.2 > 0.0);
    let next = next_fall(w, ctx, i);
    let changed = p.cal.lean_events.iter().any(|e| e.1 == super::college::COACH_GONE);
    let (word, broken) = if Some(c) == ctx.mine {
        let (open, broken) = promises(w, ctx, i);
        (open.and_then(|pr| promised_role(pr.kind).map(|r| (r, promise_belief(w, ctx, i, pr)))), broken)
    } else {
        // An AI head coach's word (promises lane P2), as yours.
        ctx.ai.get(&p.player.id).map_or((None, false), |x| (x.0.map(|(r, b)| (r, b.clamp(0.2, 1.0))), x.1))
    };
    // A word not said yet (a what-if): it stands where it promises as much
    // as the open one or more, as a new promise of a kind replaces the old.
    let word = match (word, what.word) {
        (Some(old), Some(new)) if (new.0 as u8) > (old.0 as u8) => Some(old),
        (_, Some((r, b))) => Some((r, b.clamp(0.2, 1.0))),
        (old, None) => old,
    };
    let trust = (p.trust + what.trust).clamp(0.0, 1.0);
    let mood = (p.mood + what.mood).clamp(-1.0, 1.0);
    if let Some(b0) = camp.map(|e| e.2) {
        // 2a: a new head coach hasn't seen him practice; the old staff's
        // role counts half, his own guess the other half.
        let own = if changed { 0.5 * b0 + 0.5 * base(next.role()) } else { b0 };
        if changed && (own - b0).abs() > 1e-9 {
            parts.push((OLD_ROLE_HALF, own / b0));
        }
        // 3a: with no change, his own guess of next fall holds him.
        let mut own = own;
        if !changed {
            match next {
                Next::Start => parts.push((SEES_START, START_HOLD)),
                Next::InLine => parts.push((SEES_NEXT, NEXT_HOLD)),
                Next::Behind => {}
            }
            own *= hold(next.role());
        }
        // 2b: your word on his place next fall wins where you said it, by
        // how much he believes it; it agrees with his guess when they match.
        if let Some((role, belief)) = word {
            let now = belief * base(role) * hold(role) + (1.0 - belief) * own;
            if (now / own - 1.0).abs() > 1e-9 {
                parts.push((YOUR_WORD, now / own));
            }
        }
    }
    // 4: a young starter, now or as he reads next fall (or as you told him).
    let starts = p.last_role == Some(PlayingTime::Starter)
        || next == Next::Start
        || word.is_some_and(|x| x.0 == PlayingTime::Starter);
    if starts && super::eligibility::seasons_left(p, div, ctx.label + 1) >= 2 {
        parts.push((YOUNG_STARTER, YOUNG_HOLD));
    }
    // 5: the promise holds him on its own; a broken one pushes him.
    if let Some((_, belief)) = word {
        parts.push((PROMISE_OPEN, 1.0 - PROMISE_HOLD * belief));
    }
    if broken {
        parts.push((PROMISE_BROKEN, BROKEN_PUSH));
    }
    // 6: trust in his current head coach only.
    if w.programs[c].head_coach.is_some_and(|h| h as u32 == p.trust_in) {
        let f = (1.0 - (trust as f64 - 0.5)).clamp(0.7, 1.3);
        if (f - 1.0).abs() > 0.01 {
            parts.push((if f < 1.0 { TRUSTS } else { DOUBTS }, f));
        }
    }
    // 7: his bonds with his head coach and position coach, and a man
    // passed over for the coach's guy (coach and player bonds).
    let f = super::folk::bonds::stay_factor(w, i);
    if f < 0.99 {
        parts.push((CLOSE, f));
    }
    let f = super::folk::bonds::passed_over(w, p.player.id);
    if f > 1.0 {
        parts.push((PASSED, f));
    }
    // 8: his mood today.
    let f = (1.0 - 0.5 * mood as f64).clamp(0.75, 1.4);
    if (f - 1.0).abs() > 0.01 {
        parts.push((if f < 1.0 { HAPPY } else { UNHAPPY }, f));
    }
    // 9: what is going on at home, and how far it is.
    parts.extend(from_home(w, i));
    // 10: NIL against the going rate at his level. A well-paid man stays
    // for the money only if he wants out for other reasons (Cain: "if they
    // have reasons to stay, don't add more NIL on top of it").
    if ctx.nil_era
        && let Some(&rate) =
            ctx.nil_median.get(&(money_level(w, c, ctx.label), p.player.position.index(), role_key(p.last_role)))
        && rate > 0.0
    {
        let m = (6.0 * p.family.own_wants.money).clamp(0.0, 2.0);
        let wants_out = parts.iter().map(|x| x.1).product::<f64>() > 1.0 || mood < -0.15;
        // His school's keep-him offer is his money now (the new NIL scheme,
        // item 9); a richer school's top bid well past it pulls him out as
        // being underpaid does (proposed, not confirmed: past 1.5 times).
        let rival = ctx.held(p).0.map_or(0.0, |k| k.1);
        // A multi-year deal is his money now; a school taking him pays its
        // buyout out of what it would give him (item 12).
        let buyout = buyout_next(ctx, p);
        let money = money_next(w, ctx, i);
        if money < 0.5 * rate || rival - buyout > 1.5 * money.max(1.0) {
            parts.push((UNDERPAID, 1.0 + UNDERPAID_PUSH * m));
        } else if money >= rate && wants_out && m > 0.0 {
            parts.push((PAID, 1.0 - PAID_HOLD * m));
        }
        if buyout > 0.0 {
            parts.push((CONTRACT, 1.0 - CONTRACT_HOLD * (buyout / rate).min(1.0)));
        }
    }
    Some(parts)
}

/// Writes the day's read into his lean, taking the previous read back out
/// first, so the read counts once and `lean_on` still sees each day's.
pub(crate) fn apply(p: &mut super::Person, date: Date, parts: &[(&'static str, f64)]) {
    let prev: f64 = p.cal.lean_events.iter().filter(|e| is_read(e.1)).map(|e| e.2).product();
    let now: f64 = parts.iter().map(|x| x.1).product();
    if (now / prev - 1.0).abs() < 1e-9 {
        return;
    }
    if (prev - 1.0).abs() > 1e-9 {
        p.cal.lean *= 1.0 / prev;
        p.cal.lean_events.push((date, READ_UNDO, 1.0 / prev));
    }
    for &(why, f) in parts {
        p.cal.lean *= f;
        p.cal.lean_events.push((date, why, f));
    }
    // A year's events run to about 60 a man, so a list that doubles its room
    // kept a third of it empty for every college player in the country.
    p.cal.lean_events.shrink_to_fit();
}

/// The parts of the read written last (sanity check J1: your staff's read
/// of a man whose day isn't coming): the read's events since the one
/// before was taken back out.
pub(crate) fn last_read(p: &super::Person) -> impl Iterator<Item = (&'static str, f64)> + '_ {
    let ev = &p.cal.lean_events;
    let from = ev.iter().rposition(|e| e.1 == READ_UNDO).map_or(0, |k| k + 1);
    ev[from..].iter().filter(|e| is_read(e.1)).map(|e| (e.1, e.2))
}

/// His lean as his own day's read would leave it today (sanity check J1,
/// read only): the lean with the last read taken out and this one in, as
/// [`apply`] writes it, with `what` moved (see [`What`]).
pub(crate) fn lean_if(w: &World, ctx: &Ctx, i: usize, what: &What) -> f64 {
    let p = &w.people[i];
    let prev: f64 = p.cal.lean_events.iter().filter(|e| is_read(e.1)).map(|e| e.2).product();
    let now: f64 = read_if(w, ctx, i, what).iter().map(|x| x.1).product();
    if (now / prev - 1.0).abs() < 1e-9 {
        return p.cal.lean;
    }
    p.cal.lean / prev * now
}

/// Reads every college player with a lean today (a window's day).
pub(crate) fn read_all(w: &mut World, label: i32) {
    let mut ctx = Ctx::new(w, label);
    ctx.ai_stays(w);
    let today = w.today;
    let wr: &World = w;
    let men: Vec<usize> = readable(wr).collect();
    // Every starter weighs every school's room (`elsewhere::best`): read
    // each room's men once while the world stands still.
    let paid = super::recruiting::PaidScope::open(wr);
    let reads: Vec<(usize, Vec<(&'static str, f64)>)> = men.into_par_iter().map(|i| (i, read(wr, &ctx, i))).collect();
    drop(paid);
    for (i, parts) in reads {
        apply(&mut w.people[i], today, &parts);
    }
}

/// Reads one player again on his own day (your player, the day after his
/// talk with you).
pub(crate) fn read_one(w: &mut World, ctx: &Ctx, i: usize) {
    let today = w.today;
    let parts = read(w, ctx, i);
    apply(&mut w.people[i], today, &parts);
}
