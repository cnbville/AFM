//! Your word on his future, in a one-on-one about the portal, his place
//! behind someone or a lost job (playtest bug 15, Cain 2026-11-13):
//!
//! - **A promise backed by a real strength** (Cain's 2b and 2c: "the
//!   previous coach didn't use you, but this attribute is gonna make me use
//!   you more"): a start or a real role next season, with the reason named.
//!   He knows his own testing numbers and roughly where he ranks at his
//!   spot: a strength in the top third there makes him believe you more, one
//!   that isn't makes it sound like a line (`stay_read::promise_belief`).
//! - **Three layers of "go"** (Cain's 3b: "from 'You have no future' to 'If
//!   you stay, you'll be my last choice', leaving a small window open with
//!   the later one"): no future here; you'd play more elsewhere and I'll help
//!   you find a place; my last choice if you stay. He decides there and
//!   then: most go at the next window, a few stay to fight, more with
//!   competitiveness and loyalty, fewer with a big ego, more when he has
//!   nowhere real to go. He is not cut.
//!
//! Sizes proposed, not confirmed, except the belief steps Cain agreed (+0.1
//! for a real strength, -0.15 for one that isn't).

use super::claims::Kind as K;
use super::scene::{Pick, PickKind};
use super::talks::{self, PromiseKind, PromiseTo};
use crate::attributes::Attr;
use crate::player::Trait;
use crate::positions::Position;
use crate::same::Same;
use crate::world::{Person, Stage, World};

/// The four words, each its own pick code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Word {
    /// A role next season, with a strength of his named as the reason.
    Backed,
    /// "You don't have a future here."
    NoFuture,
    /// "You'd play more somewhere else; I'll help you find the place."
    Elsewhere,
    /// "If you stay, you'll be my last choice."
    LastChoice,
}

const FIRST_CODE: u32 = 950;

impl Word {
    pub const ALL: [Word; 4] = [Word::Backed, Word::NoFuture, Word::Elsewhere, Word::LastChoice];
    pub fn code(self) -> u32 {
        FIRST_CODE + Word::ALL.iter().position(|x| *x == self).unwrap_or(0) as u32
    }
    pub fn of(code: u32) -> Option<Word> {
        code.checked_sub(FIRST_CODE).and_then(|k| Word::ALL.get(k as usize)).copied()
    }
    /// Its name in the ear's schema (live talks v3).
    pub fn key(self) -> &'static str {
        match self {
            Word::Backed => "backed",
            Word::NoFuture => "no_future",
            Word::Elsewhere => "elsewhere",
            Word::LastChoice => "last_choice",
        }
    }
    pub fn of_key(k: &str) -> Option<Word> {
        Word::ALL.iter().copied().find(|w| w.key() == k)
    }
    /// How often he stays anyway, before his traits (Cain's 3b: the last
    /// choice leaves a small window open).
    fn stays(self) -> f64 {
        match self {
            Word::NoFuture => 0.10,
            Word::Elsewhere => 0.20,
            Word::LastChoice => 0.33,
            Word::Backed => 1.0,
        }
    }
    fn event(self) -> &'static str {
        match self {
            Word::NoFuture => NO_FUTURE,
            Word::Elsewhere => ELSEWHERE,
            Word::LastChoice => LAST_CHOICE,
            // A promise leaves no lean event of its own: the day's read reads it.
            Word::Backed => "",
        }
    }
}

/// The lean events your word leaves.
pub const NO_FUTURE: &str = "his head coach told him he has no future here";
pub const ELSEWHERE: &str = "his head coach told him he'd play more somewhere else";
pub const LAST_CHOICE: &str = "his head coach told him he'd be his last choice";
pub const STAYS: &str = "stays to fight for his place";

/// Where he lands his lean once he has decided to go: he enters at the next
/// window (its draw is u < lean x era).
const GOING_LEAN: f64 = 0.98;
/// And once he has decided to stay.
const STAYING_LEAN: f64 = 0.01;

/// Whether your word decided it this year: Some(true) he goes at the next
/// window, Some(false) he stays. The year's lean starts again at fall camp.
pub fn decided(p: &Person) -> Option<bool> {
    let told = p.cal.lean_events.iter().rposition(|e| matches!(e.1, NO_FUTURE | ELSEWHERE | LAST_CHOICE))?;
    Some(!p.cal.lean_events[told..].iter().any(|e| e.1 == STAYS))
}

/// A college player of yours, as his head coach, whose year your word
/// hasn't decided yet.
fn yours(w: &World, p: &Person) -> bool {
    p.stage == Stage::College
        && p.college.is_some()
        && crate::world::front_office::program(w) == p.college
        && decided(p).is_none()
}

/// Your open word on his role (a start, snaps or his place), if any.
fn role_promise(w: &World, p: &Person) -> Option<usize> {
    (0..w.folk.promises.len()).rev().find(|&k| {
        let pr = &w.folk.promises[k];
        pr.to == PromiseTo::Player(p.player.id)
            && pr.kept.is_none()
            && matches!(pr.kind, PromiseKind::Start | PromiseKind::Snaps | PromiseKind::Place(_))
    })
}

/// The points the four words belong to.
const POINTS: [K; 3] = [K::Portal, K::Buried, K::LostJob];

/// Whether the four words are on the table: a college player of yours, as
/// head coach, on the portal, a lost job or sitting behind someone.
fn offered(w: &World, i: usize, k: K) -> bool {
    let p = &w.people[i];
    POINTS.contains(&k)
        && yours(w, p)
        // A promise lands once: your word on his role is already given.
        && role_promise(w, p).is_none()
}

/// Whether a typed talk can settle your word on his future (live talks v3):
/// the same gates, with the point read from his fact sheet today, since a
/// typed talk is not tied to one point.
pub fn open(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    yours(w, p) && {
        let sheet = super::claims::player(w, i);
        POINTS.iter().any(|&k| sheet.has(k))
    }
}

/// A physical number he knows from testing: its word and how to read it.
type Measure = (&'static str, fn(&Person) -> f64);

/// The numbers he knows at his spot.
fn measures(pos: Position) -> Vec<Measure> {
    let big = matches!(pos, Position::OT | Position::IOL | Position::DT | Position::EDGE);
    let mut list: Vec<Measure> = vec![
        ("speed", |q| q.player.attributes.get(Attr::Speed)),
        ("burst", |q| q.player.attributes.get(Attr::Acceleration)),
        ("feet", |q| q.player.attributes.get(Attr::Agility)),
        ("strength", |q| q.player.attributes.get(Attr::Strength)),
        ("leaping ability", |q| q.player.attributes.get(Attr::Jumping)),
    ];
    if big {
        list.push(("size", |q| q.player.body.weight));
    } else {
        list.push(("length", |q| q.player.body.height));
    }
    if pos == Position::QB {
        list.push(("arm", |q| q.player.attributes.get(Attr::ArmStrength)));
    }
    list
}

/// Every word the ear may name a strength by (live talks v3), against the
/// measure's own word.
pub const STRENGTHS: [(&str, &str); 8] = [
    ("speed", "speed"),
    ("burst", "burst"),
    ("feet", "feet"),
    ("strength", "strength"),
    ("leaping", "leaping ability"),
    ("size", "size"),
    ("length", "length"),
    ("arm", "arm"),
];

/// His share of the men at his spot on your roster at or below him on a
/// measure. Alone at his spot, it counts as real.
fn share(w: &World, i: usize, f: fn(&Person) -> f64) -> f64 {
    let p = &w.people[i];
    let pos = p.player.position;
    let others: Vec<&Person> = w
        .people
        .iter()
        .filter(|q| {
            q.stage == Stage::College
                && q.college == p.college
                && q.player.position == pos
                && q.player.id != p.player.id
        })
        .collect();
    if others.is_empty() {
        return 1.0;
    }
    let me = f(p);
    others.iter().filter(|q| f(q) <= me).count() as f64 / others.len() as f64
}

/// His best physical number against the other men at his spot on your
/// roster, as he knows it from testing: (the word for it, whether it is in
/// the top third there). Alone at his spot, it counts as real.
pub fn strength(w: &World, i: usize) -> (&'static str, bool) {
    let mut best = ("speed", -1.0);
    for (word, f) in measures(w.people[i].player.position) {
        let s = share(w, i, f);
        if s > best.1 {
            best = (word, s);
        }
    }
    (best.0, best.1 >= 2.0 / 3.0)
}

/// The strength you named, as he knows it: (its word, whether it is in the
/// top third at his spot). None when it isn't a number he has at his spot
/// (an arm, named to a guard).
pub fn named(w: &World, i: usize, key: &str) -> Option<(&'static str, bool)> {
    let word = STRENGTHS.iter().find(|x| x.0 == key)?.1;
    let (word, f) = measures(w.people[i].player.position).into_iter().find(|m| m.0 == word)?;
    Some((word, share(w, i, f) >= 2.0 / 3.0))
}

/// The promise the backed word logs: a start when he can see one coming,
/// else a real role.
fn backed_kind(w: &World, i: usize) -> PromiseKind {
    let year = crate::world::staff::cycle_year(w);
    let ctx = crate::world::stay_read::Ctx::new(w, year);
    match crate::world::stay_read::next_fall(w, &ctx, i) {
        crate::world::stay_read::Next::Behind => PromiseKind::Snaps,
        _ => PromiseKind::Start,
    }
}

/// The picks your word adds to a point (none already decided).
pub fn picks(w: &World, i: usize, k: K) -> Vec<Pick> {
    if !offered(w, i, k) {
        return Vec::new();
    }
    let (word, real) = strength(w, i);
    let role = match backed_kind(w, i) {
        PromiseKind::Start => "a start next season",
        _ => "a real role next season",
    };
    let backed_hint = if real {
        format!("Logged: {role}. His {word} really is among the best at his spot, so he believes it more.")
    } else {
        format!("Logged: {role}. His {word} isn't really above the others at his spot: it may sound like a line.")
    };
    let mk = |w: Word, label: String, mv: &str, tone: &str, hint: String| {
        Pick { label, mv: mv.into(), tone: tone.into(), hint, code: w.code(), ..Pick::default() }
            .on(k.key())
            .of(PickKind::Final)
    };
    vec![
        mk(
            Word::Backed,
            format!("\"The last staff didn't use you right. Your {word} is why you'll play for me.\""),
            "Promise",
            "warm",
            backed_hint,
        ),
        mk(
            Word::LastChoice,
            "\"If you stay, you'll be my last choice. Earn your way back.\"".into(),
            "Tell it straight",
            "firm",
            "Most go at the next window; a few stay and can win their way back in practice.".into(),
        ),
        mk(
            Word::Elsewhere,
            "\"You'd play more somewhere else, and I'll help you find the place.\"".into(),
            "Tell it straight",
            "warm",
            "Most go at the next window. Honest and helpful: it costs you no trust.".into(),
        ),
        mk(
            Word::NoFuture,
            "\"I'll be honest with you. You don't have a future here.\"".into(),
            "Tell it straight",
            "firm",
            "He goes at the next window, nearly always; one who stays has little trust left in you. His friends hear it."
                .into(),
        ),
    ]
}

/// Whether he has anywhere real to go: under the lower quarter of the depth
/// at his spot one level down (what a staff there asks of a transfer,
/// `recruiting::DepthBars`), nobody will want him.
fn nowhere(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    let Some(c) = p.college else { return true };
    let div = w.programs[c].division;
    let below = match div {
        crate::world::data::Division::FBS => crate::world::data::Division::FCS,
        crate::world::data::Division::FCS => crate::world::data::Division::D2,
        d => d,
    };
    let mut v: Vec<f64> = w
        .people
        .iter()
        .filter(|q| {
            q.stage == Stage::College
                && q.player.position == p.player.position
                && matches!(
                    q.last_role,
                    Some(crate::player::PlayingTime::Backup | crate::player::PlayingTime::Rotation)
                )
                && q.college.is_some_and(|x| w.programs[x].division == below)
        })
        .map(|q| q.player.overall())
        .collect();
    if v.is_empty() {
        return false;
    }
    v.sort_by(|a, b| a.same_cmp(b));
    p.player.overall() < v[v.len() / 4]
}

/// Sets his lean to `to`, the day's read taken out first so it isn't
/// undone later; the event carries the step so the lean's dated product
/// still holds.
fn set_lean(p: &mut Person, date: crate::calendar::Date, why: &'static str, to: f64) {
    crate::world::stay_read::apply(p, date, &[]);
    if p.cal.lean <= 0.0 || p.cal.lean_events.is_empty() {
        p.cal.lean_events.clear();
        p.cal.lean = to;
        p.cal.lean_events.push((date, why, to));
    } else {
        let f = to / p.cal.lean;
        p.cal.lean = to;
        p.cal.lean_events.push((date, why, f));
    }
}

/// What your word does: (his answer, the outcome lines).
pub fn answer(w: &mut World, i: usize, word: Word) -> (String, Vec<String>) {
    if word == Word::Backed {
        let (strong, real) = strength(w, i);
        let kind = backed_kind(w, i);
        let id = w.people[i].player.id;
        talks::promise(w, PromiseTo::Player(id), kind, 0);
        let k = (0..w.folk.promises.len()).rev().find(|&k| {
            let x = &w.folk.promises[k];
            x.to == PromiseTo::Player(id) && x.kind == kind && x.kept.is_none()
        });
        let out = back(w, i, k, strong, real);
        let line = if real {
            format!("You noticed my {strong}? Alright, Coach. I'm listening.")
        } else {
            format!("Coach, I've seen the numbers. My {strong} isn't what gets me on the field here.")
        };
        return (line, out);
    }
    let stays = stays(w, i, word);
    settle(w, i, word, stays)
}

/// Backs promise `k` with a strength of his: he hears it again with what
/// you backed it with (its shape), and his trust moves a little either way.
fn back(w: &mut World, i: usize, k: Option<usize>, strong: &str, real: bool) -> Vec<String> {
    let name = w.people[i].name.clone();
    let you = w.programs[w.people[i].college.unwrap_or(0)].head_coach.map(|c| c as u32);
    let mut out = Vec::new();
    if let Some(k) = k {
        w.folk.promises[k].backed = if real { 1 } else { -1 };
        super::promise::hear(w, k);
        out.push(format!("You promised {name} {} and named his {strong} as the reason.", w.folk.promises[k].words()));
    }
    let p = &mut w.people[i];
    if Some(p.trust_in) == you {
        p.trust = (p.trust + if real { 0.03 } else { -0.03 }).clamp(0.0, 1.0);
    }
    out
}

/// Whether he stays to fight after one of the three ways to tell him to go:
/// the same draw for the same word on the same day, so the game's turn
/// can say it before it is made real.
pub fn stays(w: &World, i: usize, word: Word) -> bool {
    if word == Word::Backed {
        return true;
    }
    let today = w.today;
    let id = w.people[i].player.id;
    let p = &w.people[i];
    let pers = p.player.personality;
    let t = pers.traits;
    let comp = (pers.competitiveness - 10.0) / 10.0;
    let lift = (1.0 + 0.4 * comp + 0.25 * t.z(Trait::Loyalty) - 0.2 * t.z(Trait::Ego)).clamp(0.5, 1.6);
    let room = if nowhere(w, i) { 1.5 } else { 1.0 };
    let chance = (word.stays() * lift * room).clamp(0.02, 0.6);
    super::roll(w, 0xF07E_0000 ^ word.code() as u64, id as u64 ^ (today.0 as u64) << 32) < chance
}

/// What one of the three ways to tell him to go does, once you know
/// whether he stays: (his answer, the outcome lines).
fn settle(w: &mut World, i: usize, word: Word, stays: bool) -> (String, Vec<String>) {
    let today = w.today;
    let id = w.people[i].player.id;
    let name = w.people[i].name.clone();
    let you = w.programs[w.people[i].college.unwrap_or(0)].head_coach.map(|c| c as u32);
    let mut out = Vec::new();
    let mine = Some(w.people[i].trust_in) == you;
    {
        let p = &mut w.people[i];
        set_lean(p, today, word.event(), GOING_LEAN);
        if stays {
            let f = STAYING_LEAN / p.cal.lean;
            p.cal.lean = STAYING_LEAN;
            p.cal.lean_events.push((today, STAYS, f));
        }
        if mine {
            p.trust = match (word, stays) {
                (Word::NoFuture, true) => 0.2,
                (Word::NoFuture, false) => (p.trust - 0.15).max(0.0),
                (Word::LastChoice, true) => (p.trust - 0.1).max(0.0),
                (Word::LastChoice, false) => (p.trust - 0.05).max(0.0),
                _ => p.trust,
            };
        }
    }
    // His friends hear it (no future here; the last choice a little).
    let friends_cost = match word {
        Word::NoFuture => 0.03,
        Word::LastChoice => 0.015,
        _ => 0.0,
    };
    let college = w.people[i].college;
    if friends_cost > 0.0 {
        for f in super::ties::friends(w, id) {
            if let Some(j) = super::person(w, f) {
                let q = &mut w.people[j];
                if q.college == college && Some(q.trust_in) == you {
                    q.trust = (q.trust - friends_cost as f32).max(0.0);
                }
            }
        }
        // A captain told he has no future: the room hears it.
        let c = w.people[i].college.unwrap_or(0);
        if word == Word::NoFuture && w.programs[c].captains.contains(&i) {
            let roster: Vec<usize> =
                (0..w.people.len()).filter(|&j| j != i && w.people[j].college == Some(c)).collect();
            for j in roster {
                let q = &mut w.people[j];
                if q.stage == Stage::College && Some(q.trust_in) == you {
                    q.trust = (q.trust - 0.01).max(0.0);
                }
            }
            out.push("He's a captain: the room heard what you told him.".into());
        }
    }
    let line = match (word, stays) {
        (Word::NoFuture, false) => "Then I'm gone. I'll put my name in.",
        (Word::NoFuture, true) => "You're wrong about me, Coach. I'm not going anywhere. Watch me.",
        (Word::Elsewhere, false) => "I appreciate you being straight with me. I'll look around.",
        (Word::Elsewhere, true) => "I hear you, Coach. I still want to try it here.",
        (Word::LastChoice, false) => "Last choice? Then I'm out.",
        (Word::LastChoice, true) => "Then I'll make you change your mind.",
        _ => "",
    };
    out.push(if stays {
        format!("{name} stays to fight for his place.")
    } else {
        format!("{name} will enter the transfer portal at the next window.")
    });
    (line.into(), out)
}

/// What a typed word on his future will do (live talks v3: the ear hears
/// it as a `future` act, the game's turn decides this before anything is
/// made real, and `run` makes it real). The same outcomes and odds as the
/// picks; the gates are the picks' too, with the point read from his
/// sheet today (`open`).
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    /// One of the three ways to tell him to go, settled: whether he stays,
    /// and whether it takes back your open word on his role first (you
    /// can't tell a man you promised a role that he has no future here and
    /// keep the promise). Proposed, not confirmed.
    Settle { word: Word, stays: bool, takes_back: bool },
    /// "You'd play more somewhere else, I'll help you find the place" when
    /// your word on his role has slipped: section 6's help (it ends the
    /// promise and he leans out).
    Help,
    /// A strength of his named as the reason for a role: the promise this
    /// line made, else your open word on his role, else a new one (the
    /// pick's start or real role).
    Back { strong: &'static str, real: bool },
    /// Nothing for the game to settle: the reason, in words (empty when
    /// your words alone carry it, through the hits).
    Nothing(&'static str),
}

impl Plan {
    /// What the game releases to the voice.
    pub fn words(&self) -> &'static str {
        match self {
            Plan::Settle { stays: false, .. } => "He'll put his name in the transfer portal at the next window.",
            Plan::Settle { stays: true, .. } => "He's staying to fight for his place.",
            Plan::Help => "He'll take your help finding a new school.",
            Plan::Back { real: true, .. } => "He knows that strength is real at his spot, so he believes you more.",
            Plan::Back { real: false, .. } => "He knows that number isn't above the others at his spot.",
            Plan::Nothing(why) => why,
        }
    }
    /// Whether it ends the talk (the picks ended it on a word to go).
    pub fn ends(&self) -> bool {
        matches!(self, Plan::Settle { .. } | Plan::Help)
    }
}

/// The plan for a typed word on his future. `strong` is the strength the
/// ear heard named for a backed word (`STRENGTHS`' keys), empty for none.
pub fn plan(w: &World, i: usize, word: Word, strong: &str) -> Plan {
    let p = &w.people[i];
    if crate::world::front_office::program(w) != p.college || p.college.is_none() || p.stage != Stage::College {
        return Plan::Nothing("Only his head coach can settle his future here.");
    }
    if decided(p).is_some() {
        return Plan::Nothing("He has already made up his mind about next year.");
    }
    if !open(w, i) {
        return Plan::Nothing("");
    }
    let promised = role_promise(w, p);
    match word {
        Word::Backed => match named(w, i, strong) {
            Some((strong, real)) => Plan::Back { strong, real },
            None => Plan::Nothing(""),
        },
        Word::Elsewhere if promised.is_some() && talks::slipped(w, p.player.id) == promised => Plan::Help,
        _ => Plan::Settle { word, stays: stays(w, i, word), takes_back: promised.is_some() },
    }
}

/// Makes a plan real: the outcome lines. A backed word backs the promise
/// on his role made today (this line's own, logged first), else your open
/// one not yet backed, else it logs one.
pub fn run(w: &mut World, i: usize, plan: &Plan) -> Vec<String> {
    let id = w.people[i].player.id;
    match *plan {
        Plan::Settle { word, stays, takes_back } => {
            let mut out = Vec::new();
            if takes_back && let Some(k) = role_promise(w, &w.people[i]) {
                talks::rework(w, i, k, talks::PAct::TakeBack, None);
                out.push(format!("Your word on his role is gone: {}.", w.people[i].name));
            }
            out.extend(settle(w, i, word, stays).1);
            out
        }
        Plan::Help => match talks::slipped(w, id) {
            Some(k) => talks::rework(w, i, k, talks::PAct::Help, None).outcome,
            None => Vec::new(),
        },
        Plan::Back { strong, real } => {
            let today = w.today;
            let now = (0..w.folk.promises.len()).rev().find(|&k| {
                let x = &w.folk.promises[k];
                x.to == PromiseTo::Player(id)
                    && x.kept.is_none()
                    && x.made == today
                    && matches!(x.kind, PromiseKind::Start | PromiseKind::Snaps | PromiseKind::Place(_))
            });
            let k = now.or_else(|| role_promise(w, &w.people[i]).filter(|&k| w.folk.promises[k].backed == 0));
            let k = match k {
                Some(k) => Some(k),
                None if role_promise(w, &w.people[i]).is_none() => {
                    let kind = backed_kind(w, i);
                    talks::promise(w, PromiseTo::Player(id), kind, 0);
                    Some(w.folk.promises.len() - 1)
                }
                None => None,
            };
            if k.is_none() {
                return Vec::new();
            }
            back(w, i, k, strong, real)
        }
        Plan::Nothing(_) => Vec::new(),
    }
}
