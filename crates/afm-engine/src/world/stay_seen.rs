//! Your staff's read of where your player stands on staying (sanity check
//! J1, Cain 2026-12-02: "agree on all"). One read for the portal desk and
//! the talk page: the reason he gave you, how set he is in words, what
//! pushes him out and what holds him as your staff hears it, and what
//! would keep him.
//!
//! The truth behind it, once he has asked to see you about leaving, is his
//! lean as his own day's read will leave it ([`stay_read::lean_if`], on
//! the day's context kept for the screens, [`kept_ctx`]) against the bar
//! it must stay above on his day (`recruiting::Intent`). For anyone else
//! it is his lean as the last window's read left it and what happened
//! since, read off the man alone (no screen walks the world for it). Your
//! staff sees neither. They see his lean
//! through one steady misread a term (August to January, then February to
//! July), sized by their eye (the talk forecasts' own: his position
//! coach's Relationships, yours and how long you've had the job,
//! `talks::staff_eye`) and by how open he is with you
//! (`talks::openness`), and halved once he has sat down with you. The
//! reason he gave is exact: he said it himself. They hear the loudest
//! reason each way, and a quieter one only when it is loud enough for
//! their eye, never a wrong one. Every size here is proposed, not
//! confirmed.
//!
//! Read only: nothing in the world moves, so every game plays the same.

use crate::same::Same;
use std::cell::OnceCell;
use std::sync::{Arc, Mutex};

use crate::calendar::Date;
use crate::player::PlayingTime;

use super::data::Division;
use super::folk::scene::{Kind, Scene};
use super::folk::talks::{self, PromiseKind};
use super::stay_read::{self, Ctx, What};
use super::{Stage, World};

/// The misread's spread on the log of his lean for a staff that can't read
/// him at all; a perfect read has none.
pub const MISREAD: f64 = 0.5;
/// A quieter reason is heard when the log of its factor reaches this much
/// of what the staff can't see (1 less their clarity).
pub const HEAR: f64 = 0.25;
/// The forecast's spread on the log of a move's effect on his lean, for a
/// staff that can't read him at all.
pub const FORECAST: f64 = 0.15;
/// A lever worth naming takes at least this share off his lean.
pub const LEVER_FLOOR: f64 = 0.05;
/// How set a man who asked to leave is: his lean against his bar, cut at
/// these factors either way (on the fence inside the first).
const SET_CUTS: [f64; 2] = [1.25, 2.0];
/// The desk's words for a man who hasn't asked, by his lean: "Whispers he
/// may leave" over the first (`claims::player::PORTAL_LEAN`, as the fact
/// sheet reads the portal on his mind), "Restless", "Thinking about his
/// role", else settled (the desk's lines before J1).
const RISK: [f64; 3] = [0.25, 0.1, 0.03];
/// Reasons and levers named at most.
const NAMED: usize = 3;

/// The five words for how set a man who asked to leave is, likeliest to go
/// first.
pub const SET_WORDS: [&str; 5] = ["Mind made up", "Leaning out", "On the fence", "Leaning to stay", "Staying"];
/// The desk's words for a man who hasn't asked, likeliest to go first.
pub const RISK_WORDS: [&str; 4] = ["Whispers he may leave", "Restless", "Thinking about his role", "Settled"];

/// What would keep him: the parts of his lean that are yours to change.
pub const ROLE: &str = "A word on his role next fall";
pub const TRUST: &str = "Earning his trust";
pub const MOOD: &str = "Lifting his mood";
pub const MONEY: &str = "A better deal for next year";

/// Where he stands on staying, as your staff reads it. Words only: his
/// lean and his bar stay hidden.
#[derive(Clone, Debug, PartialEq)]
pub struct Stay {
    /// He asked to see you about leaving: the day of his talk with you.
    pub asked: Option<Date>,
    /// The reason he gave you, from the day of his talk.
    pub told: Option<&'static str>,
    /// How set he is, in your staff's words ([`SET_WORDS`] once he has
    /// asked to see you, else [`RISK_WORDS`]).
    pub word: &'static str,
    /// "bad", "warn" or "" (the screens' tones).
    pub tone: &'static str,
    /// The desk's order: 1 the likeliest to go, 4 settled.
    pub rank: u8,
    /// How sure your staff is (`talks::sure_words`).
    pub sure: &'static str,
    /// The man who reads him (a coach index), else your staff.
    pub adviser: Option<usize>,
    /// His role at fall camp, the base his lean grew from.
    pub base: Option<&'static str>,
    /// What pushes him out and what holds him, loudest first, as your
    /// staff hears them.
    pub pushes: Vec<&'static str>,
    pub holds: Vec<&'static str>,
    /// What would keep him, the biggest first ([`ROLE`], [`TRUST`],
    /// [`MOOD`], [`MONEY`]). Empty when nothing of yours would.
    pub keep: Vec<&'static str>,
}

/// How clearly your staff reads him, 0 to 1, and who reads him.
#[derive(Clone, Copy, Debug)]
struct Eye {
    clarity: f64,
    adviser: Option<usize>,
}

/// Your staff's eye on him: their eye times how open he is with you,
/// sharper once he has sat down with you (half of what they missed).
fn eye(w: &World, i: usize, sat: bool) -> Eye {
    let (q, adviser) = talks::staff_eye(w, i);
    let k = knows(w, i, q as f64);
    Eye { clarity: if sat { 1.0 - (1.0 - k) / 2.0 } else { k }, adviser }
}

/// How clearly a staff with this eye for people reads him: he shows a
/// guarded coach half of what an open book would.
pub(crate) fn knows(w: &World, i: usize, eye: f64) -> f64 {
    eye * (0.5 + 0.5 * (talks::openness(w, i) as f64).clamp(0.05, 1.0))
}

/// How clearly your staff reads your player `i` today, 0 to 1, for its
/// class plan (`who_leaves`): the desk's own eye on him.
pub(crate) fn clarity(w: &World, i: usize) -> f64 {
    let talk = super::recruiting::intent_of(w, w.people[i].player.id).map(|x| x.0);
    eye(w, i, sat_down(w, i, talk)).clarity
}

/// A staff's misread of his lean, on its log: steady for him through a
/// term, from the people's own stream (never the world's).
pub(crate) fn misread(w: &World, id: u32, clarity: f64) -> f64 {
    let term = (2..=7).contains(&w.today.month()) as u64;
    let key = 0x57A7_5EE0 ^ ((super::staff::cycle_year(w) as u64) << 8) ^ (term << 4);
    super::folk::roll_n(w, key, id as u64) * MISREAD * (1.0 - clarity)
}

/// Whether he has sat down with you about it: his talk is over, or he
/// decided to stay after one this year.
fn sat_down(w: &World, i: usize, talk: Option<Date>) -> bool {
    let p = &w.people[i];
    let id = p.player.id as u64;
    talk.is_some_and(|d| {
        w.today > d || w.folk.scenes.iter().any(|s| s.kind == Kind::OneOnOne && s.a == id && s.done && s.date >= d)
    }) || p.cal.lean_events.iter().any(|e| e.1 == super::recruiting::STAYED)
}

/// The day's read context for your division, kept for the screens (one
/// world open at a time, as `growth::cached` keeps its table): built the
/// first time a screen reads a man who asked to see you in a part of the
/// day, and again when your desk's deals for next year change. Building it
/// walks every person, so no screen builds it twice while the clock
/// stands; the world's own steps run only when the clock moves, so what it
/// holds is fresh but for your own moves since, and those it reads live
/// (his trust, his mood, your word); an editor's edit keys it again
/// (`World::moment`). The world's own reads build theirs
/// fresh, so no game ever reads a kept one. The key names the world too
/// (its place in memory): two worlds open at once on the same seed and
/// day, as tests running side by side are, never read each other's.
pub(crate) fn kept_ctx(w: &World, div: Division) -> Arc<Ctx> {
    type Key = (usize, u32, (i32, u64), u16, usize, Option<usize>, Division, u64);
    static KEPT: Mutex<Option<(Key, Arc<Ctx>)>> = Mutex::new(None);
    let desk = &w.front_office.college;
    let deals = desk.deals.iter().chain(&desk.coll_deals).fold(0xCBF2_9CE4_8422_2325u64, |h, &(id, x)| {
        ((h ^ id as u64).wrapping_mul(0x100_0000_01B3) ^ x.same_bits()).wrapping_mul(0x100_0000_01B3)
    });
    // A quiet cut kept from him reads his old deal (`next_year_pay`).
    let deals = desk.quiet.iter().filter(|q| q.heard.is_none()).fold(deals, |h, q| {
        ((h ^ q.id as u64 ^ 0x51).wrapping_mul(0x100_0000_01B3) ^ (q.was.0 + q.was.1).same_bits())
            .wrapping_mul(0x100_0000_01B3)
    });
    let world = std::ptr::from_ref(w) as usize;
    let key =
        (world, w.options.seed, w.moment(), w.played, w.people.len(), super::front_office::program(w), div, deals);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((k, ctx)) = kept.as_ref()
        && *k == key
    {
        return ctx.clone();
    }
    let ctx = Arc::new(Ctx::of_division(w, super::staff::cycle_year(w), div));
    *kept = Some((key, ctx.clone()));
    ctx
}

/// Your staff's read of your own players, for a screen. Only a man who
/// asked to see you needs the day's read context ([`kept_ctx`]), fetched
/// the first time one does.
pub struct Seer {
    mine: Option<usize>,
    div: Option<Division>,
    ctx: OnceCell<Arc<Ctx>>,
    /// He is deciding today (J2): read him though his portal row may be
    /// set already (a man held through a playoff run).
    leaving: bool,
}

impl Seer {
    /// Reads nobody when you are not a college head coach.
    pub fn new(w: &World) -> Seer {
        let mine = super::front_office::program(w);
        Seer { mine, div: mine.map(|j| w.programs[j].division), ctx: OnceCell::new(), leaving: false }
    }

    /// Your staff's read of a man of yours on the day he decides (sanity
    /// check J2), on the day's read context his own read uses when there is
    /// one (`recruiting::intents_day`), so the world's step never reads a
    /// kept one.
    pub(crate) fn leaving(w: &World, ctx: Option<Arc<Ctx>>) -> Seer {
        let s = Seer { leaving: true, ..Seer::new(w) };
        if let Some(ctx) = ctx {
            let _ = s.ctx.set(ctx);
        }
        s
    }

    /// The day's read context for your division.
    fn ctx(&self, w: &World) -> Option<&Ctx> {
        let div = self.div?;
        Some(self.ctx.get_or_init(|| kept_ctx(w, div)))
    }

    /// Where player `i` stands, as your staff reads it today. None for a
    /// man who isn't a college player of yours, or is in the portal.
    pub fn read(&self, w: &World, i: usize) -> Option<Stay> {
        self.read_in(w, i, 0.0, false)
    }

    /// Whether your staff thinks the portal is on his mind: he asked to see
    /// you about leaving, or their read puts him among those likeliest to
    /// go (a whisper about him is the public's, not their read).
    pub fn thinks_portal(&self, w: &World, i: usize) -> bool {
        self.how_set(w, i, 0.0, false).is_some_and(|x| x.asked || x.at_risk)
    }

    /// The read with the mood a talk under way will leave him in still to
    /// land, and whether he is sitting down with you now.
    fn read_in(&self, w: &World, i: usize, mood: f32, now: bool) -> Option<Stay> {
        let set = self.how_set(w, i, mood, now)?;
        let p = &w.people[i];
        let what = What { mood, ..What::NOW };
        let ctx = if set.asked { self.ctx(w) } else { None };
        let parts = parts(w, ctx, i, &what);
        let hear = HEAR * (1.0 - set.eye.clarity);
        let pushes = heard(parts.iter().filter(|x| x.1 > 1.0).map(|x| (x.0, x.1.same_ln())).collect(), hear);
        let holds = heard(parts.iter().filter(|x| x.1 < 1.0).map(|x| (x.0, -x.1.same_ln())).collect(), hear);
        let keep = heard(levers(w, ctx, i, &what, &parts, set.lean, set.asked), hear);
        let base = p.cal.lean_events.first().map(|e| e.1).filter(|e| super::college::CAMP_ROLES.contains(e));
        Some(Stay {
            asked: set.talk,
            told: super::recruiting::intent_words(w, p.player.id, w.today),
            word: set.word,
            tone: set.tone,
            rank: set.rank,
            sure: talks::sure_words(set.eye.clarity as f32),
            adviser: set.eye.adviser,
            base,
            pushes,
            holds,
            keep,
        })
    }

    /// How set he is, as your staff reads it: the words, and what the rest
    /// of the read needs.
    fn how_set(&self, w: &World, i: usize, mood: f32, now: bool) -> Option<Set> {
        let p = w.people.get(i)?;
        if p.stage != Stage::College
            || p.college.is_none()
            || p.college != self.mine
            || (p.cal.portal.is_some() && !self.leaving)
        {
            return None;
        }
        let id = p.player.id;
        let intent = super::recruiting::intent_of(w, id);
        let talk = intent.map(|x| x.0);
        let eye = eye(w, i, now || sat_down(w, i, talk));
        // Once he has asked, his lean as his own day's read will leave it;
        // else his lean as it stands.
        let lean = match intent.and_then(|_| self.ctx(w)) {
            Some(ctx) => stay_read::lean_if(w, ctx, i, &What { mood, ..What::NOW }),
            None => p.cal.lean,
        };
        let off = misread(w, id, eye.clarity);
        let (word, tone, rank, at_risk) = match intent {
            Some((_, bar)) => {
                let x = if lean <= 0.0 {
                    f64::NEG_INFINITY
                } else if bar <= 0.0 {
                    f64::INFINITY
                } else {
                    (lean / bar).same_ln() + off
                };
                let k = if x > SET_CUTS[1].same_ln() {
                    0
                } else if x > SET_CUTS[0].same_ln() {
                    1
                } else if x > -SET_CUTS[0].same_ln() {
                    2
                } else if x > -SET_CUTS[1].same_ln() {
                    3
                } else {
                    4
                };
                (SET_WORDS[k], ["bad", "bad", "warn", "", ""][k], [1, 1, 1, 2, 3][k], k <= 2)
            }
            None => {
                let seen = lean * off.same_exp();
                let k = RISK.iter().position(|&c| seen > c).unwrap_or(RISK.len());
                // A whisper about him is out: the public says it, whatever
                // your staff reads.
                let shown = if p.cal.whispered { 0 } else { k };
                (RISK_WORDS[shown], ["bad", "warn", "warn", ""][shown], shown as u8 + 1, k == 0)
            }
        };
        Some(Set { asked: intent.is_some(), talk, eye, lean, word, tone, rank, at_risk })
    }
}

/// How set he is (`Seer::how_set`).
struct Set {
    asked: bool,
    talk: Option<Date>,
    eye: Eye,
    lean: f64,
    word: &'static str,
    tone: &'static str,
    rank: u8,
    at_risk: bool,
}

/// The reasons in his lean today, each once (the same reason twice is
/// multiplied): his dated events and the day's read, as his own day will
/// read him when there is a context for it (he asked to see you), else as
/// the last one was written. The fall camp base (a rate, not a factor) and
/// the read's bookkeeping are left out.
fn parts(w: &World, ctx: Option<&Ctx>, i: usize, what: &What) -> Vec<(&'static str, f64)> {
    let p = &w.people[i];
    let mut out: Vec<(&'static str, f64)> = Vec::new();
    let mut add = |why: &'static str, f: f64| match out.iter_mut().find(|x| x.0 == why) {
        Some(x) => x.1 *= f,
        None => out.push((why, f)),
    };
    let camp = p.cal.lean_events.first().is_some_and(|e| super::college::CAMP_ROLES.contains(&e.1));
    for (k, e) in p.cal.lean_events.iter().enumerate() {
        if (k == 0 && camp) || stay_read::is_read(e.1) {
            continue;
        }
        add(e.1, e.2);
    }
    let read = match ctx {
        Some(ctx) => stay_read::read_if(w, ctx, i, what),
        None => stay_read::last_read(p).collect(),
    };
    for (why, f) in read {
        if why != stay_read::LEVEL && why != stay_read::LIMIT {
            add(why, f);
        }
    }
    out.retain(|x| (x.1 - 1.0).abs() > 1e-6);
    out
}

/// What your staff hears of a list (each with its size, a log): the
/// loudest always, a quieter one when it reaches `hear`, at most
/// [`NAMED`].
fn heard(mut v: Vec<(&'static str, f64)>, hear: f64) -> Vec<&'static str> {
    v.sort_by(|a, b| b.1.same_cmp(&a.1));
    v.iter().enumerate().filter(|(k, x)| *k == 0 || x.1 >= hear).take(NAMED).map(|(_, x)| x.0).collect()
}

/// The parts of his lean that are yours to change, each with what it would
/// take off his lean (on its log): your word on his role next fall (a
/// start, at the belief he would give it today, with the meeting's own
/// pull once he has asked to leave; read only with the day's context, so
/// only for a man who asked), his trust in you, his mood and his money,
/// each where it pushes him out. Only those worth [`LEVER_FLOOR`].
fn levers(
    w: &World,
    ctx: Option<&Ctx>,
    i: usize,
    what: &What,
    parts: &[(&'static str, f64)],
    lean: f64,
    asked: bool,
) -> Vec<(&'static str, f64)> {
    let mut v: Vec<(&'static str, f64)> = Vec::new();
    if let Some(ctx) = ctx
        && lean > 0.0
        && !promised_start(w, i)
    {
        let b = super::folk::promise::belief_if(w, i, PromiseKind::Start);
        let mut after = stay_read::lean_if(w, ctx, i, &What { word: Some((PlayingTime::Starter, b)), ..*what });
        if asked {
            after *= 1.0 - super::folk::promise::pull_if(w, i, PromiseKind::Start, b);
        }
        v.push((ROLE, -(after / lean).same_ln()));
    }
    // His money is one lever, whether he is short of the going rate here or
    // drawn by what another school would pay (`elsewhere`).
    let money: f64 = parts
        .iter()
        .filter(|x| [stay_read::UNDERPAID, super::elsewhere::MORE_MONEY].contains(&x.0))
        .map(|x| x.1.max(1.0).same_ln())
        .sum();
    v.push((MONEY, money));
    for (why, lever) in [(stay_read::DOUBTS, TRUST), (stay_read::UNHAPPY, MOOD)] {
        if let Some(x) = parts.iter().find(|x| x.0 == why && x.1 > 1.0) {
            v.push((lever, x.1.same_ln()));
        }
    }
    v.retain(|x| x.1 >= -(1.0 - LEVER_FLOOR).same_ln());
    v
}

/// Whether he has your open word on a start already.
fn promised_start(w: &World, i: usize) -> bool {
    let id = w.people[i].player.id;
    w.folk.promises.iter().any(|p| {
        p.to == super::folk::talks::PromiseTo::Player(id)
            && p.kept.is_none()
            && stay_read::promised_role(p.kind) == Some(PlayingTime::Starter)
    })
}

/// Whether a talk is a stay-or-go talk: he asked to see you about leaving.
pub fn stay_talk(w: &World, s: &Scene) -> bool {
    s.kind == Kind::OneOnOne && super::recruiting::intent_of(w, s.a as u32).is_some()
}

/// The mood a talk under way will leave him in, still to land
/// (`talks::finish_talk`, through `mood_event`).
fn mood_to_come(s: &Scene) -> f32 {
    if s.done || s.f[1].abs() < 0.005 { 0.0 } else { s.f[1] }
}

/// Where the man in a stay-or-go talk stands, as your staff reads it while
/// you talk (he is sitting down with you): None for any other talk.
pub fn in_talk(w: &World, s: &Scene) -> Option<Stay> {
    if !stay_talk(w, s) {
        return None;
    }
    let i = super::folk::person(w, s.a as u32)?;
    Seer::new(w).read_in(w, i, mood_to_come(s), true)
}

/// Your staff's read after a stay-or-go talk, for its closing line: "Your
/// staff's read now: leaning to stay (fairly sure)."
pub(crate) fn after_talk(w: &World, s: &Scene, i: usize) -> Option<String> {
    if !stay_talk(w, s) {
        return None;
    }
    let st = Seer::new(w).read_in(w, i, 0.0, true)?;
    Some(format!("Your staff's read now: {} ({}).", crate::text::lower(st.word), crate::text::lower(st.sure)))
}

/// What his coach brings back from a handed stay-or-go talk you wanted to
/// find out from (sanity check J12, `folk::aim`): the reason he gave, your
/// staff's read of how set he is now that he has sat down, and what would
/// keep him. The reason is his own and exact; the rest is your staff's
/// read, words only.
pub(crate) fn found_out(w: &World, i: usize) -> Vec<String> {
    let id = w.people[i].player.id;
    let mut out = Vec::new();
    // He told the coach today, whatever day his talk with you was set for.
    let on = super::recruiting::intent_of(w, id).map_or(w.today, |x| x.0.max(w.today));
    if let Some(why) = super::recruiting::intent_words(w, id, on) {
        let why = crate::text::lower_first(why);
        out.push(format!("The reason he gave: {why}."));
    }
    if let Some(st) = Seer::new(w).read_in(w, i, 0.0, true) {
        out.push(format!("Your staff's read now: {} ({}).", crate::text::lower(st.word), crate::text::lower(st.sure)));
        out.push(if st.keep.is_empty() {
            "What would keep him: nothing of yours, as they read it.".to_string()
        } else {
            let keep: Vec<String> = st.keep.iter().map(|k| crate::text::lower(k)).collect();
            format!("What would keep him: {}.", keep.join(", "))
        });
    }
    out
}

/// What a move does to his staying, as your staff reads it, for the move's
/// forecast in a stay-or-go talk: a range in 100 of his lean to leave,
/// steady for this move in this talk and as wide as their eye is poor.
pub(crate) fn forecast(w: &World, s: &Scene, i: usize, code: u32, e: &talks::Expected) -> Option<String> {
    if !stay_talk(w, s) {
        return None;
    }
    let seer = Seer::new(w);
    let ctx = seer.ctx(w)?;
    let p = &w.people[i];
    if p.stage != Stage::College || p.college != seer.mine || p.cal.portal.is_some() || p.cal.lean <= 0.0 {
        return None;
    }
    let pending = mood_to_come(s);
    let now = stay_read::lean_if(w, ctx, i, &What { mood: pending, ..What::NOW });
    if now <= 0.0 {
        return None;
    }
    let (direct, what) = talks::lean_move(w, s, i, code, e);
    let after = stay_read::lean_if(w, ctx, i, &what) * direct;
    let eye = eye(w, i, true);
    let spread = FORECAST * (1.0 - eye.clarity);
    let key = 0x57A7_F0CA ^ s.id as u64 ^ ((code as u64) << 16);
    let mid = (after / now).same_ln() + super::folk::roll_n(w, key, p.player.id as u64) * spread;
    let (lo, hi) = (mid - spread, mid + spread);
    let pct = |x: f64| ((x.same_exp() - 1.0).abs() * 100.0).round() as i32;
    Some(if hi < -0.01 {
        format!(" On staying: his lean to leave eases by {} to {} in 100.", pct(hi), pct(lo))
    } else if lo > 0.01 {
        format!(" On staying: his lean to leave grows by {} to {} in 100.", pct(lo), pct(hi))
    } else {
        " On staying: it may not move his lean to leave at all.".to_string()
    })
}

/// How a man of yours came to leave, for what might have kept him (sanity
/// check J2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Gone {
    /// He chose to go: your staff's read says what might have kept him.
    Chose,
    /// A graduate's last year somewhere else.
    LastYear,
    /// A move up a level after standing out below.
    LevelUp,
    /// The program sent him on: dismissed, cut or told he had no future.
    Sent,
    /// His school dropped football.
    Dropped,
}

/// What might have kept a man of yours who left, as your staff read it on
/// the day he decided (sanity check J2), kept at your seat for good: the
/// portal memo, the news of his entry and his page read it, nothing in the
/// world does. Words only, as codes into [`SET_WORDS`] and [`RISK_WORDS`]
/// (one list) and [`KEEPS`].
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Left {
    pub id: u32,
    pub program: usize,
    /// The day he decided.
    pub date: Date,
    pub gone: Gone,
    /// How set your staff read him that day.
    pub word: Option<u8>,
    /// What would have kept him, the biggest first.
    pub keep: Vec<u8>,
}

/// The levers, in [`Left::keep`]'s codes.
pub const KEEPS: [&str; 4] = [ROLE, TRUST, MOOD, MONEY];

impl Left {
    /// The record for a man of yours deciding today, from your staff's read
    /// of him (a man who chose to go) or how he came to leave.
    pub(crate) fn new(w: &World, i: usize, program: usize, gone: Gone, read: Option<&Stay>) -> Left {
        let read = read.filter(|_| gone == Gone::Chose);
        let word = read.and_then(|r| SET_WORDS.iter().chain(RISK_WORDS.iter()).position(|x| *x == r.word));
        let keep = read.map_or_else(Vec::new, |r| {
            r.keep.iter().filter_map(|k| KEEPS.iter().position(|x| x == k)).map(|k| k as u8).collect()
        });
        Left { id: w.people[i].player.id, program, date: w.today, gone, word: word.map(|k| k as u8), keep }
    }

    /// Your staff's words for how set he was the day he decided.
    pub fn word(&self) -> Option<&'static str> {
        self.word.and_then(|k| SET_WORDS.iter().chain(RISK_WORDS.iter()).nth(k as usize).copied())
    }

    /// What might have kept him, in a few words: "A word on his role next
    /// fall, or earning his trust", or why nothing of yours would have.
    pub fn kept(&self) -> String {
        match self.gone {
            Gone::Chose if self.keep.is_empty() => "Nothing of yours, as your staff read it".into(),
            Gone::Chose => {
                let v: Vec<&str> = self.keep.iter().filter_map(|&k| KEEPS.get(k as usize).copied()).collect();
                crate::text::upper_first(&crate::text::lower(&v.join(", or ")))
            }
            Gone::LastYear => "Nothing of yours: he wanted his last year somewhere else".into(),
            Gone::LevelUp => "Nothing of yours: he wanted to play a level up".into(),
            Gone::Sent => "Nothing to keep: the program sent him on".into(),
            Gone::Dropped => "Nothing of yours: his school dropped football".into(),
        }
    }

    /// The whole line: your staff's read that day and what might have kept
    /// him.
    pub fn line(&self) -> String {
        let kept = self.kept();
        match (self.gone, self.word()) {
            (Gone::Chose, Some(word)) => format!(
                "Your staff's read the day he decided: {}. What might have kept him: {}.",
                crate::text::lower(word),
                crate::text::lower_first(&kept)
            ),
            (Gone::Chose, None) => format!("What might have kept him: {}.", crate::text::lower(&kept)),
            _ => format!("{kept}."),
        }
    }
}

/// Keeps what might have kept a man of yours who is entering the portal
/// today (J2): `read` is your staff's read before his own day's read ran
/// (a man who asked to see you), else it is read now. Nothing for another
/// program's man.
pub(crate) fn note_left(w: &mut World, i: usize, program: usize, gone: Gone, read: Option<Stay>) {
    if super::front_office::program(w) != Some(program) || w.career.is_none() {
        return;
    }
    let read = match (gone, read) {
        (Gone::Chose, None) => Seer::leaving(w, None).read(w, i),
        (_, r) => r,
    };
    let left = Left::new(w, i, program, gone, read.as_ref());
    if let Some(c) = w.career.as_mut() {
        c.left.push(left);
    }
}

/// What your staff read of a man of yours who left `program`, from the last
/// time he decided to go on or before `on`.
pub fn left_of(w: &World, id: u32, program: usize, on: Date) -> Option<&Left> {
    w.career.as_ref()?.left.iter().rev().find(|l| l.id == id && l.program == program && l.date <= on)
}
