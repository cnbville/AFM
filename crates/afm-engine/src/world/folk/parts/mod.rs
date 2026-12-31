//! Promises in your own words (custom promises lane PW1,
//! `docs/design/custom-promises.md`; Cain agreed the design 2026-12-06).
//!
//! A promise is one or more parts over one catalogue of facts the world
//! keeps (`catalogue`): who or what it's about, the fact, the mark, when
//! it's judged, his side, in writing, in public and your own words. Each
//! part is read by its fact's own reader and judged on its own day
//! (`judge`); a broken part costs by its weight, by who controls the fact
//! and by the reasons each hearer can see (`reasons`). Vague words are a
//! promise of care: no part to check, broken when you go plainly against
//! it (a cut, a release, a trade, his pay cut, his scholarship pulled).
//! A screen action that would break one names it on its confirm card
//! (`warn`).
//!
//! It rides on lane P1's promise: `PromiseKind::Parts` with its shape on
//! `Promise::shape`. His belief, the Monday read, the ledger and `settle`
//! are P1's. Every size here is proposed, not confirmed (the spec's
//! section 15).

pub mod asks;
pub mod built;
pub mod catalogue;
pub mod heard;
pub mod judge;
pub mod reasons;
pub mod speak;
pub mod warn;

pub use catalogue::Fact;

use super::Team;
use super::promise::{self, By, Hearer, Terms};
use super::scene::{Kind, Who};
use super::talks::{Promise, PromiseKind, PromiseTo};
use super::usage::Usage;
use crate::calendar::Date;
use crate::world::background::Bloodline;
use crate::world::{Stage, World};

/// Your own words kept beside a promise, in characters.
pub const WORDS_MAX: usize = 200;
/// Likely as he reads it = BASE + savvy x (the true odds - BASE)
/// (section 7).
pub const LIKELY_BASE: f64 = 0.85;
/// A high school kid on his own mostly takes your word.
pub const SAVVY_KID: f64 = 0.3;
/// A sharp parent or trainer, or your own player from his third year.
pub const SAVVY_SHARP: f64 = 0.6;
/// A pro, or a man with an agent.
pub const SAVVY_PRO: f64 = 0.9;
/// A promise of care runs while he is with you, this many years at most.
pub const CARE_YEARS: i32 = 5;
/// He was told the real reason (`Shape::told`).
pub const TOLD_HIM: u8 = 1;
/// His family was told it.
pub const TOLD_FAMILY: u8 = 2;

/// Who or what a part is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum About {
    Him,
    /// A named player (a teammate).
    Player(u32),
    /// A named coach, by index.
    Coach(u32),
    /// Your team.
    Team,
    /// You.
    You,
}

/// The mark a fact is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Mark {
    Is,
    Isnt,
    AtLeast,
    AtMost,
}

impl Mark {
    pub const ALL: [Mark; 4] = [Mark::Is, Mark::Isnt, Mark::AtLeast, Mark::AtMost];

    pub fn of(code: u8) -> Option<Mark> {
        Mark::ALL.get(code as usize).copied()
    }

    /// Whether a value meets the mark (a yes-or-no fact reads 1 or 0).
    pub fn test(self, v: f64, n: f32) -> bool {
        let n = n as f64;
        match self {
            Mark::Is => v >= 0.5,
            Mark::Isnt => v < 0.5,
            Mark::AtLeast => v + 1e-9 >= n,
            Mark::AtMost => v <= n + 1e-9,
        }
    }
}

/// When a part is judged (section 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum When {
    /// On its day (the captains' vote, July's money, the draft's last night).
    On,
    /// Every day through its window: it breaks the day it turns false.
    Through,
    /// Over his games, 3 of every 4 he's healthy for (P1's rule).
    Games,
    /// True once by its day.
    By,
    /// On the season's record (N2's season terms).
    Season,
}

/// How a part came out.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Done {
    Kept,
    /// Broken, by the share missed (0-1].
    Broken(f32),
    /// He missed his side: you're released.
    Released,
    /// Nothing to judge (hurt all its term, he left on his own).
    Lapsed,
}

/// One part of a promise.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Part {
    pub fact: Fact,
    pub about: About,
    /// The fact's own argument: a position, a role, a system, a room.
    #[serde(default)]
    pub arg: u16,
    pub mark: Mark,
    /// The number for at least and at most.
    #[serde(default)]
    pub n: f32,
    pub when: When,
    /// The window's first day (the day made, else its season's start).
    pub from: Date,
    /// The day it is judged, or its window's last.
    pub day: Date,
    /// A season term's season.
    #[serde(default)]
    pub year: i32,
    /// The fact's value the day it was made (his pay, a room's level).
    #[serde(default)]
    pub base: f32,
    /// A usage measure or a season term.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
    /// Its share of the promise's cost.
    #[serde(default = "one")]
    pub weight: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done: Option<Done>,
    /// The day it was judged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Date>,
}

fn one() -> f32 {
    1.0
}

/// A promise's shape: its parts, his side, your words and the plain words
/// the card and the ledger show.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Shape {
    pub parts: Vec<Part>,
    /// His side: a part he fails releases you (P1's conditions, made general).
    pub side: Vec<Part>,
    /// Your own words, kept to about 200 characters.
    pub words: String,
    /// The promise in plain words, from its parts.
    pub plain: String,
    /// Vague words: a promise of care (section 9, rule 1).
    pub care: bool,
    /// His family heard it: their promise too (section 9, rule 2).
    pub family: bool,
    /// Who was told the real reason (`TOLD_HIM`, `TOLD_FAMILY`).
    pub told: u8,
    /// A part was already false the day you said it: a lie.
    pub lie: bool,
    /// A care promise's mark of what he had: his pay and walk-on place.
    pub pay: f32,
    pub walk_on: bool,
    /// Made to a man you were recruiting: if he never comes, it was his to
    /// take up and closes quietly (P1's `talks::lapsed`).
    pub recruit: bool,
}

impl Shape {
    /// The last day any part is judged.
    pub fn last_day(&self) -> Option<Date> {
        self.parts.iter().map(|p| p.day).max()
    }

    /// Whether a part says you stay (`job_taken` judges it the day you
    /// start somewhere else).
    pub fn stays(&self) -> bool {
        self.parts.iter().any(|p| p.fact == Fact::YouStay && p.done.is_none())
    }
}

/// Who hears a promise you make on the builder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ctx {
    pub to: PromiseTo,
    /// His family is in the room or on the call.
    pub family: bool,
}

impl Ctx {
    /// The person across from you in an open meeting: a player first (his
    /// family hears it in a family call, a home visit or a parents'
    /// meeting), else a coach.
    pub fn of_scene(w: &World, scene: u32) -> Option<Ctx> {
        let s = w.folk.scenes.iter().find(|s| s.id == scene && !s.done)?;
        let family = matches!(
            s.kind,
            Kind::Parents | Kind::ParentCall | Kind::FamilyCall | Kind::Family | Kind::HomeVisit | Kind::OfficialTalk
        );
        if let Some(id) = s.who.iter().find_map(|x| if let Who::Player(id) = x { Some(*id) } else { None }) {
            return Some(Ctx { to: PromiseTo::Player(id), family });
        }
        s.who
            .iter()
            .find_map(|x| if let Who::Coach(c) = x { Some(*c) } else { None })
            .map(|c| Ctx { to: PromiseTo::Coach(c), family: false })
    }
}

/// A promise as the builder sends it (codes from `catalogue::offers`).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Draft {
    /// The fact's code; 0 is a promise of care (vague words).
    pub fact: u16,
    /// A named coach (by index), when the fact is about one.
    pub about: u32,
    pub arg: u16,
    /// `Mark::of`'s code.
    pub mark: u8,
    pub n: f32,
    /// 0 this season, 1 next season, 2 through the season after, and on.
    pub span: u8,
    /// His side: a side fact's code, 0 for none.
    pub side: u16,
    pub written: bool,
    pub public: bool,
    pub words: String,
}

/// The confirm card (section 6): the promise in plain words, what it's
/// judged on and when, whether he can see it, your staff's read of how he
/// takes it and what breaking it would cost, in words.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Card {
    pub title: String,
    pub plain: String,
    pub words: String,
    pub judged: Vec<String>,
    pub sees: Vec<String>,
    pub read: String,
    pub cost: String,
    pub warn: Vec<String>,
}

/// Your words, kept to `WORDS_MAX` characters.
pub fn trim_words(s: &str) -> String {
    let s = s.trim();
    if s.chars().count() <= WORDS_MAX {
        return s.to_string();
    }
    let cut: String = s.chars().take(WORDS_MAX).collect();
    format!("{}...", cut.trim_end())
}

/// The end of the season `span` seasons from now, as the built promises
/// read it (`talks::promise_due`): an NFL season's Black Monday, another
/// league's title week, else three days after the college regular season.
/// A season ending within two weeks is next season's.
pub fn season_end(w: &World, span: u8) -> Date {
    promise::season_ahead_end(w, w.today).add(365 * span as i32)
}

/// A season's window: from today (this season) or its season's start.
fn season_window(w: &World, span: u8) -> (Date, Date) {
    let end = season_end(w, span);
    let from = if span == 0 {
        w.today
    } else {
        let next = promise::opens(w, w.today, By::NextSeason);
        next.add(365 * (span as i32 - 1))
    };
    (from.min(end), end)
}

/// His savvy (section 7): how close to the true odds he reads a promise.
pub fn savvy(w: &World, i: usize) -> f64 {
    let p = &w.people[i];
    if matches!(p.stage, Stage::Pro | Stage::Declared) || p.pro.as_ref().is_some_and(|c| c.agent.is_some()) {
        return SAVVY_PRO;
    }
    let own = Team::seat(w).is_some_and(|t| t.roster(w).contains(&i));
    let sharp = p.family.bloodline != Bloodline::None;
    if (own && p.college_seasons >= 2) || sharp { SAVVY_SHARP } else { SAVVY_KID }
}

/// The true odds as he reads them.
pub fn read_likely(w: &World, i: usize, odds: f64) -> f64 {
    (LIKELY_BASE + savvy(w, i) * (odds - LIKELY_BASE)).clamp(0.05, 1.0)
}

/// His belief in a shape, P1's formula with the catalogue's likely (the
/// parts' odds as he reads them, multiplied) and P1's shape read from it.
pub fn belief(w: &World, to: PromiseTo, team: Option<Team>, shape: &Shape, written: bool) -> f64 {
    belief_parts(w, to, team, shape, written).map_or(0.0, |(_, _, p)| p.belief())
}

/// Why he doubts a shape, in words for his card: the part of `belief`
/// that holds it down most (`doubt::why_own`). None when nothing does.
pub fn doubt(w: &World, to: PromiseTo, team: Option<Team>, shape: &Shape, written: bool) -> Option<String> {
    let (i, t, p) = belief_parts(w, to, team, shape, written)?;
    let likely = || "from what he can see, the odds are against it".to_string();
    Some(match super::doubt::holds_back(&p)? {
        super::doubt::Part::Likely => likely(),
        super::doubt::Part::Shape => super::doubt::shape_words(w, i, PromiseKind::Parts, &t, 0),
        part => super::doubt::part_words(w, i, Hearer::Own, part, "", super::doubt::Said::Him),
    })
}

/// The parts of `belief`, with the man and the terms they were read on.
fn belief_parts(
    w: &World,
    to: PromiseTo,
    team: Option<Team>,
    shape: &Shape,
    written: bool,
) -> Option<(usize, Terms, promise::Parts)> {
    let PromiseTo::Player(id) = to else { return None };
    let i = super::person(w, id)?;
    let likely = if shape.care {
        1.0
    } else {
        shape.parts.iter().map(|p| read_likely(w, i, catalogue::likely(w, to, team, p))).product::<f64>()
    };
    let long = shape.parts.iter().any(|p| p.day > season_end(w, 0));
    let t = Terms {
        dated: !shape.care,
        written,
        fair: if shape.side.is_empty() { 0 } else { 1 },
        by: if long { By::NextSeason } else { By::Now },
        ..Terms::default()
    };
    let parts = promise::Parts {
        trust: promise::trust_part(w, i, Hearer::Own),
        record: promise::record(w, i, Hearer::Own),
        likely: likely.clamp(0.3, 1.0),
        past: promise::past(w, i),
        ear: promise::ear(w, i),
        shape: promise::shape(w, i, PromiseKind::Parts, &t, 0),
    };
    Some((i, t, parts))
}

/// The shape a draft makes at your seat today, or why it can't be made.
pub fn build(w: &World, c: &Ctx, d: &Draft) -> Result<Shape, String> {
    let team = Team::seat(w).ok_or("You have no team.")?;
    let words = trim_words(&d.words);
    let mut shape = Shape { words, family: c.family, ..Shape::default() };
    if let PromiseTo::Player(id) = c.to
        && let Some(i) = super::person(w, id)
    {
        shape.pay = w.people[i].nil_paid() as f32;
        shape.walk_on = w.people[i].walk_on;
        shape.recruit = catalogue::recruiting(w, c, team);
    }
    if d.fact == 0 {
        let PromiseTo::Player(_) = c.to else { return Err("A promise of care is made to a player.".into()) };
        shape.care = true;
        shape.plain = "that you'd take care of him".into();
        return Ok(shape);
    }
    let fact = Fact::of(d.fact).ok_or("No such fact.")?;
    let e = catalogue::entry(fact);
    if !catalogue::fits(w, c, team, fact) {
        return Err(format!("{} doesn't fit him at your seat today.", e.name));
    }
    let mark = Mark::of(d.mark).filter(|m| e.marks.contains(m)).unwrap_or(e.marks[0]);
    let part = catalogue::part(w, c, team, fact, d.about, d.arg, mark, d.n, d.span)?;
    if d.side != 0 {
        let sf = Fact::of(d.side).filter(|f| catalogue::entry(*f).side).ok_or("That can't be his side.")?;
        let side = catalogue::part(w, c, team, sf, 0, 0, Mark::Is, 0.0, d.span)?;
        shape.side.push(Part { from: part.from, day: part.day.max(side.day), ..side });
    }
    shape.lie = catalogue::false_now(w, c.to, Some(team), &part);
    shape.parts.push(part);
    shape.plain = catalogue::plain(w, c.to, &shape);
    Ok(shape)
}

/// Your staff's read of how he takes it, in words (section 6).
fn read_words(b: f64) -> &'static str {
    match promise::band(b) {
        "good" => "Your staff thinks he believes you.",
        "flat" => "Your staff thinks he isn't sure.",
        _ => "Your staff thinks he doesn't believe it.",
    }
}

/// The confirm card for a draft.
pub fn preview(w: &World, c: &Ctx, d: &Draft) -> Result<Card, String> {
    let team = Team::seat(w);
    let shape = build(w, c, d)?;
    let name = match c.to {
        PromiseTo::Player(id) => super::person(w, id).map_or_else(|| "him".into(), |i| w.people[i].name.clone()),
        PromiseTo::Coach(k) => w.coaches.get(k).map_or_else(|| "him".into(), |x| x.name.clone()),
        PromiseTo::Cast(..) => "them".into(),
    };
    let b = belief(w, c.to, team, &shape, d.written);
    let mut card = Card {
        title: format!("Give {name} your word?"),
        plain: crate::text::upper_first(&shape.plain),
        words: shape.words.clone(),
        ..Card::default()
    };
    if shape.care {
        card.judged.push(
            "Nothing to check day by day. Going plainly against it later (a cut, a release, a trade, his pay or his scholarship cut) breaks it, weighed by the reasons each person can see.".into(),
        );
        card.sees.push("He sees anything you do against it.".into());
    }
    for p in shape.parts.iter() {
        card.judged.push(judge::test_words(w, p));
        card.sees.push(catalogue::seen_words(p.fact));
    }
    for s in shape.side.iter() {
        card.judged.push(format!("His side: {} (if he fails it, you're released).", catalogue::part_words(w, c.to, s)));
    }
    if matches!(c.to, PromiseTo::Player(_)) {
        card.read = read_words(b).into();
    }
    let blame = shape.parts.iter().map(catalogue::control).max_by_key(|x| *x as u8);
    card.cost = match (shape.care, blame) {
        (true, _) => "Broken with no reason, it costs what any broken promise costs: his trust, his mood, the room and your name. A good reason he can see makes it cost less, never nothing.".into(),
        (_, Some(catalogue::Control::You)) => "It's in your hands: broken, it costs in full (his trust, his mood, the room and your name), less for a reason he can see.".into(),
        (_, Some(catalogue::Control::Shared)) => "It's partly out of your hands: broken, it costs a little more than half.".into(),
        _ => "It's out of your hands: broken, it costs about a third of a promise you control.".into(),
    };
    if d.written {
        card.cost.push_str(" In writing, he holds you to the letter.");
    }
    if d.public {
        card.cost.push_str(" Said in public, it costs double.");
    }
    if shape.lie {
        card.warn.push("It isn't true today. He'll find out, and a lie costs what a broken promise costs.".into());
    }
    if let Some(x) = shape.parts.iter().find_map(|p| catalogue::rules_note(w, p)) {
        card.warn.push(x);
    }
    Ok(card)
}

/// The open promise of parts to the same man in the same plain words: said
/// again in a talk, it is the promise he holds, never a second one judged
/// and broken beside it (the repeat traced on 2026-12-12).
pub fn repeat(w: &World, c: &Ctx, shape: &Shape) -> Option<usize> {
    w.folk.promises.iter().position(|x| {
        x.to == c.to
            && x.kind == PromiseKind::Parts
            && x.kept.is_none()
            && x.shape.as_deref().is_some_and(|s| s.plain == shape.plain)
    })
}

/// Makes a promise from a draft: logged on P1's ledger as a promise of
/// parts, heard (his belief now) and spread as any promise is. Returns its
/// index.
pub fn make(w: &mut World, c: &Ctx, d: &Draft) -> Result<usize, String> {
    let shape = build(w, c, d)?;
    log(w, c, shape, d.written, d.public)
}

/// Logs a promise of parts already built (`make`; a yes to your star,
/// `star`), heard and spread. Returns its index.
pub(crate) fn log(w: &mut World, c: &Ctx, shape: Shape, written: bool, public: bool) -> Result<usize, String> {
    let today = w.today;
    let due = if shape.care { today.add(365 * CARE_YEARS) } else { shape.last_day().unwrap_or(today).max(today) };
    let who = match c.to {
        PromiseTo::Player(id) => super::person(w, id).map_or_else(|| "a player".into(), |i| super::player_link(w, i)),
        PromiseTo::Coach(k) => super::coach_link(w, k),
        PromiseTo::Cast(..) => return Err("The builder makes promises to players and coaches.".into()),
    };
    if w.folk.promises.len() >= 120
        && let Some(k) = w.folk.promises.iter().position(|p| p.kept.is_some())
    {
        w.folk.promises.remove(k);
    }
    let team = Team::seat(w);
    let words = shape.plain.clone();
    let mut p = Promise { made: today, due, who, team, public, ..Promise::blank(c.to, PromiseKind::Parts) };
    p.terms.written = written;
    p.terms.dated = !shape.care;
    // Your newest word on where he plays replaces a yes to another spot.
    let spot = shape.parts.iter().find(|x| x.fact == catalogue::Fact::Position).map(|x| x.arg as u8);
    if let (PromiseTo::Player(id), Some(to)) = (c.to, spot) {
        super::talks::newest_yes(w, id, to);
    }
    p.shape = Some(Box::new(shape));
    w.folk.promises.push(p);
    let k = w.folk.promises.len() - 1;
    let story = match c.to {
        PromiseTo::Player(id) => Some(crate::world::storylines::Who::Player(id)),
        PromiseTo::Coach(x) => Some(crate::world::storylines::Who::Coach(x as u32)),
        PromiseTo::Cast(..) => None,
    };
    if let Some(s) = story {
        crate::world::storylines::decided::promised(w, s, &words);
    }
    hear(w, k);
    if let PromiseTo::Player(_) = c.to {
        for x in promise::spread(w, k) {
            super::note(w, "talk", "Your promises".into(), x, None);
        }
    }
    Ok(k)
}

/// A promise you hung on work of his own ("if you work on that and I see
/// the progress"): his word is the condition, as on a promise of a built
/// kind (`Promise::words` says so).
pub fn hang_on_work(w: &mut World, k: usize) {
    let Some(p) = w.folk.promises.get_mut(k) else { return };
    (p.terms.cond, p.terms.fair) = (promise::Cond::Work, 1);
}

/// The portal meeting's pull of a promise of parts: P1's cap x how much
/// he cares about its open parts (the most) x his belief. Vague words pull
/// no more than a pitch.
pub fn pull(w: &World, p: &Promise) -> f64 {
    let Some(s) = p.shape.as_deref() else { return 0.0 };
    let care = if s.care {
        0.3
    } else {
        s.parts
            .iter()
            .filter(|x| x.done.is_none())
            .map(|x| (catalogue::care(w, p.to, x) - 0.6) / 0.9)
            .fold(0.0, f64::max)
    };
    (promise::PULL_CAP * care * p.belief as f64).clamp(0.0, promise::PULL_CAP)
}

/// He hears a promise of parts: his belief now and when you said it.
pub fn hear(w: &mut World, k: usize) -> f64 {
    let p = &w.folk.promises[k];
    let Some(shape) = p.shape.as_deref() else { return 0.0 };
    let b = belief(w, p.to, p.team, shape, p.terms.written) as f32;
    let x = &mut w.folk.promises[k];
    x.belief = b;
    x.said = b;
    b as f64
}

/// You tell him (or his family) the real reason behind a promise you
/// can't keep, before it breaks: each weighs it when it does (section 9,
/// rule 4; P1's "the real reason", made general).
pub fn tell(w: &mut World, k: usize, family: bool) -> Result<String, String> {
    let mut text = told(w, k, family)?;
    // What he (or his family) makes of it, in their words (lane PW5).
    if let PromiseTo::Player(id) = w.folk.promises[k].to
        && let Some(i) = super::person(w, id)
    {
        let p = w.folk.promises[k].clone();
        let m = speak::told_now(w, &p, i, family);
        if let Some(said) = speak::note_line(w, k, m, family) {
            text.push_str(&format!(" {said}"));
        }
    }
    Ok(text)
}

/// `tell` without their answer: records who was told and gives what you
/// told them (a talk that answers in its own line, `talks::rework`).
pub fn told(w: &mut World, k: usize, family: bool) -> Result<String, String> {
    let p = w.folk.promises.get(k).ok_or("No such promise.")?;
    if p.kept.is_some() {
        return Err("That promise is closed.".into());
    }
    let PromiseTo::Player(id) = p.to else { return Err("That promise isn't to a player.".into()) };
    let i = super::person(w, id).ok_or("He's gone.")?;
    let found = reasons::found(w, i, p.made, w.today);
    if found.words.is_empty() {
        return Err("Your staff has no reason on him to tell.".into());
    }
    let today = w.today;
    let name = w.people[i].name.clone();
    let bit = if family { TOLD_FAMILY } else { TOLD_HIM };
    let x = &mut w.folk.promises[k];
    match x.shape.as_deref_mut() {
        Some(s) => s.told |= bit,
        None if family => return Err("Only a promise in your own words keeps who you told.".into()),
        None => {}
    }
    if !family {
        w.folk.mine.told_straight.retain(|x| x.1.days_to(today) < 120 && x.0 != id);
        w.folk.mine.told_straight.push((id, today));
    }
    let who = if family { format!("{name}'s family") } else { name };
    Ok(format!("You told {who} the real reason: {}.", found.words.join("; ")))
}

/// Your word given in an open meeting (section 6): your line (your own
/// words, or "You have my word"), the promise in plain words as the
/// scene tells it, and his answer by how far he believes you: his own
/// words on what it is about (`speak`, lane PW5), else the bank's
/// `talk.reply.promise` parts (his family's `parents.reply.promise` in
/// front of them), else plain lines.
pub fn in_scene(w: &mut World, scene: u32, k: usize) {
    let Some(mut s) = w.folk.scenes.iter().find(|s| s.id == scene && !s.done).cloned() else { return };
    let Some(p) = w.folk.promises.get(k) else { return };
    let Some(shape) = p.shape.as_deref() else { return };
    let (to, band) = (p.to, promise::band(p.belief as f64));
    let (words, plain, family) = (shape.words.clone(), shape.plain.clone(), shape.family);
    let text = if words.is_empty() { "You have my word.".to_string() } else { words.clone() };
    let typed = (!words.is_empty()).then_some(words);
    s.lines.push(super::scene::Said { by: 1, name: super::scene::your_name(w), text, typed, ..Default::default() });
    let (name, him) = match to {
        PromiseTo::Player(id) => {
            let i = super::person(w, id);
            (i.map_or_else(|| "him".into(), |i| w.people[i].name.clone()), i)
        }
        PromiseTo::Coach(c) => (w.coaches.get(c).map_or_else(|| "him".into(), |x| x.name.clone()), None),
        PromiseTo::Cast(..) => ("them".into(), None),
    };
    s.lines.push(super::scene::Said {
        by: 0,
        text: format!("You gave {name} your word {plain}."),
        ..Default::default()
    });
    match (to, him) {
        (PromiseTo::Player(_), Some(i)) => {
            let (speaker, who, key, fallback) = if family {
                (
                    super::voice::Speaker::parent(w, i),
                    super::talks::parent_word(w, i).to_string(),
                    "parents.reply.promise".to_string(),
                    match band {
                        "good" => "Then we'll hold you to that, Coach.",
                        "flat" => "We'll see how it goes.",
                        _ => "We've heard promises before.",
                    },
                )
            } else {
                (
                    super::voice::Speaker::player(w, i),
                    name.clone(),
                    format!("talk.reply.promise.{band}"),
                    match band {
                        "good" => "Alright. I'm going to hold you to that.",
                        "flat" => "We'll see, Coach.",
                        _ => "I've heard that before.",
                    },
                )
            };
            // His own words on what he heard, by what it is about (lane
            // PW5), else the stock answer by how far he believes it.
            let f = super::talks::player_facts(w, i);
            let p = w.folk.promises[k].clone();
            let mut pen = super::scene::pen(w, &s, 0xC0F + k as u64);
            let own = speak::line(w, &mut pen, i, &p, speak::Moment::Heard(band), family);
            let line = if own.is_empty() { pen.line(&[&key], &speaker, &f) } else { own };
            pen.put(w);
            s.them(&who, if line.is_empty() { fallback.to_string() } else { line }, None);
        }
        (PromiseTo::Coach(_), _) => s.them(&name, "Good to hear. I'll take you at your word.", None),
        _ => {}
    }
    if let Some(slot) = w.folk.scenes.iter_mut().find(|x| x.id == scene) {
        *slot = s;
    }
}
