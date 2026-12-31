//! A promise spoken about with no key (custom promises lane PW5, the spec's
//! section 12): what the promise is about (its family, for the line bank's
//! `promise.<moment>.<family>` parts) and its words in the mouth of whoever
//! says them: his ("I'd start this season"), his family's ("he'd start
//! this season") or yours to him ("that you'd start this season"). The
//! moments are the spec's: he hears your word, asks for it, sees it
//! slipping, sees it kept or broken, hears the real reason or a reason he
//! won't take. Words only: nothing here changes what a promise does.

use super::catalogue::{self, Fact};
use super::{About, Mark, Part, TOLD_FAMILY, TOLD_HIM, When, built, reasons};
use crate::calendar::Date;
use crate::positions::{POSITION_COUNT, Position};
use crate::world::World;
use crate::world::capital::rooms::Room;
use crate::world::coach::Role;
use crate::world::folk::talks::{self, Promise, PromiseKind, PromiseTo};
use crate::world::folk::usage::What;
use crate::world::folk::voice::{Pen, Speaker};
use crate::world::folk::{Team, pledge, terms};

/// What a promise is about, for the bank's parts: the spec's families, split
/// where people speak of the facts in them differently (a position or a
/// captaincy isn't playing time; the draft, his work and a building aren't
/// one future). Health has no fact in the catalogue yet, so no promise is
/// about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// His playing time and how you use him.
    Role,
    Position,
    Captain,
    Place,
    Staff,
    Scheme,
    Money,
    Academics,
    Roster,
    Draft,
    /// The work you put him on: a project or a focus.
    Work,
    /// A room on your campus.
    Building,
    /// Vague words: a promise of care (section 9, rule 1).
    Care,
}

impl Family {
    pub const ALL: [Family; 13] = [
        Family::Role,
        Family::Position,
        Family::Captain,
        Family::Place,
        Family::Staff,
        Family::Scheme,
        Family::Money,
        Family::Academics,
        Family::Roster,
        Family::Draft,
        Family::Work,
        Family::Building,
        Family::Care,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Family::Role => "role",
            Family::Position => "position",
            Family::Captain => "captain",
            Family::Place => "place",
            Family::Staff => "staff",
            Family::Scheme => "scheme",
            Family::Money => "money",
            Family::Academics => "academics",
            Family::Roster => "roster",
            Family::Draft => "draft",
            Family::Work => "work",
            Family::Building => "building",
            Family::Care => "care",
        }
    }

    /// A part's family. None for his side (staying clean) and for promises
    /// that are never a player's (a booster's want, a coach's raise).
    pub fn of(x: &Part) -> Option<Family> {
        Some(match x.fact {
            Fact::Pledge => match pledge::Kind::of((x.arg >> 8) as u8) {
                Some(pledge::Kind::Position) => Family::Position,
                _ => Family::Role,
            },
            Fact::Starts | Fact::Snaps | Fact::Usage | Fact::Season | Fact::Practice | Fact::Touches | Fact::Join => {
                Family::Role
            }
            Fact::Position => Family::Position,
            Fact::Captain => Family::Captain,
            Fact::Roster | Fact::Scholarship | Fact::Place | Fact::Club => Family::Place,
            Fact::CoachJob | Fact::YouStay => Family::Staff,
            Fact::System => Family::Scheme,
            Fact::SchoolPay | Fact::ProContract => Family::Money,
            Fact::Graduates | Fact::Eligible => Family::Academics,
            Fact::Signings | Fact::Help => Family::Roster,
            Fact::Drafted => Family::Draft,
            // A move to another position is a promise about his position.
            Fact::Work if x.arg >= 3 => Family::Position,
            Fact::Work => Family::Work,
            Fact::Room => Family::Building,
            Fact::Clean | Fact::Booster | Fact::Raise => return None,
        })
    }
}

/// Whose mouth a promise's words are in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    /// His, after "you said": "I'd start this season".
    His,
    /// His family's, after "you said": "he'd start this season".
    Kin,
    /// Yours to him, as a chip says it: "that you'd start this season".
    Yours,
}

impl Voice {
    /// He, his, him in this voice.
    fn he(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Voice::His => ("I", "my", "me"),
            Voice::Kin => ("he", "his", "him"),
            Voice::Yours => ("you", "your", "you"),
        }
    }

    /// You, the head coach, in this voice.
    fn coach(self) -> &'static str {
        if self == Voice::Yours { "I" } else { "you" }
    }

    /// Your team in this voice.
    fn team(self) -> &'static str {
        if self == Voice::Kin { "your team" } else { "we" }
    }
}

/// A moment of a promise that he (or his family) speaks to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// He hears your word, believing it this far ("good", "flat", "bad").
    Heard(&'static str),
    /// It isn't happening and time is running out.
    Slipping,
    Kept,
    /// Broken, with no reason he takes.
    Broken,
    /// He hears the real reason and takes it.
    Reason,
    /// He hears a reason he doesn't take.
    Unfair,
}

impl Moment {
    fn name(self) -> &'static str {
        match self {
            Moment::Heard(_) => "heard",
            Moment::Slipping => "slipping",
            Moment::Kept => "kept",
            Moment::Broken => "broken",
            Moment::Reason => "reason",
            Moment::Unfair => "unfair",
        }
    }
}

/// The bank part for a moment of a family: his, or his family's (`kin`,
/// who speak when they hear it and when told the real reason).
pub fn part_key(fam: Family, m: Moment, kin: bool) -> String {
    match (m, kin) {
        (Moment::Heard(b), true) => format!("promise.heard.kin.{b}"),
        (Moment::Heard(b), false) => format!("promise.heard.{}.{b}", fam.key()),
        (m, true) => format!("promise.{}.kin", m.name()),
        (m, false) => format!("promise.{}.{}", m.name(), fam.key()),
    }
}

/// His ask for your word (`parts::asks`): its part.
pub fn ask_key(a: super::asks::Ask) -> &'static str {
    match a {
        super::asks::Ask::CoachStays(_) => "promise.asks.staff",
        super::asks::Ask::NoSigning(_) => "promise.asks.roster",
    }
}

/// The parts a promise is spoken from: its own (a promise of parts), else
/// the built kind's part on the catalogue (`built::part`).
fn parts_of(w: &World, p: &Promise) -> Vec<Part> {
    match p.shape.as_deref() {
        Some(s) if p.kind == PromiseKind::Parts => s.parts.clone(),
        _ => built::part(w, p).into_iter().collect(),
    }
}

/// What promise `p` is about: care for vague words, else its first part
/// that has a family.
pub fn family(w: &World, p: &Promise) -> Option<Family> {
    if p.shape.as_deref().is_some_and(|s| s.care) {
        return Some(Family::Care);
    }
    parts_of(w, p).iter().find_map(Family::of)
}

/// Promise `p` in a voice: its parts that have a family (two at most),
/// joined. None when nothing in it can be said that way.
pub fn words(w: &World, p: &Promise, v: Voice) -> Option<String> {
    let (_, _, o) = v.he();
    let said = if p.shape.as_deref().is_some_and(|s| s.care) {
        format!("{}'d take care of {o}", v.coach())
    } else {
        let xs: Vec<String> = parts_of(w, p)
            .iter()
            .filter(|x| Family::of(x).is_some())
            .filter_map(|x| clause(w, p.to, x, v))
            .take(2)
            .collect();
        if xs.is_empty() {
            return None;
        }
        xs.join(" and ")
    };
    Some(if v == Voice::Yours { format!("that {said}") } else { said })
}

/// One part's words in a voice, after "you said".
pub fn part_words(w: &World, to: PromiseTo, x: &Part, v: Voice) -> Option<String> {
    Family::of(x)?;
    clause(w, to, x, v)
}

/// "I'd ..." in this voice.
fn would(s: &str, rest: &str) -> String {
    format!("{s}'d {rest}")
}

fn wouldnt(s: &str, rest: &str) -> String {
    format!("{s} wouldn't {rest}")
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A season's year from its last day (as the catalogue reads it).
fn season(d: Date) -> i32 {
    if d.month() <= 2 { d.year() - 1 } else { d.year() }
}

/// A season as said: this season, next season, or its year.
fn season_said(w: &World, y: i32) -> String {
    let now = season(w.today);
    match y - now {
        0 => "this season".into(),
        1 => "next season".into(),
        _ => format!("in {y}"),
    }
}

/// A day as said: "October 4" this year, else "May 2028".
fn day_said(w: &World, d: Date) -> String {
    let m = MONTHS[(d.month() as usize).clamp(1, 12) - 1];
    if d.year() == w.today.year() { format!("{m} {}", d.day()) } else { format!("{m} {}", d.year()) }
}

/// A part's window as said.
fn window(w: &World, x: &Part) -> String {
    match x.when {
        When::Games => season_said(w, season(x.day)),
        When::Season => season_said(w, x.year),
        When::Through => format!("through {}", day_said(w, x.day)),
        When::By => format!("by {}", day_said(w, x.day)),
        When::On => format!("by {}", day_said(w, x.day)),
    }
}

/// A position as people say it ("receiver").
fn spot(pos: u16) -> String {
    crate::world::folk::claims::words::spot(Position::ALL[pos as usize % POSITION_COUNT]).to_string()
}

/// Third-person words about him ("of his pass snaps") in a voice.
fn about_him(t: &str, v: Voice) -> String {
    let (s, his, him) = v.he();
    t.split(' ')
        .map(|x| match x {
            "his" => his.to_string(),
            "him" => him.to_string(),
            "he" => s.to_string(),
            _ => x.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A season term (`terms::words`) in a voice: his line or the team's.
fn season_term(u: &crate::world::folk::usage::Usage, v: Voice) -> Option<String> {
    let t = terms::words(u);
    if t.is_empty() {
        return None;
    }
    let (s, _, _) = v.he();
    let team = v.team();
    Some(match u.what {
        What::Honor => would(s, &t.replacen("makes ", "make ", 1)),
        What::Wins => would(team, &format!("get {t}")),
        What::Postseason => would(team, "make the postseason this season"),
        What::Title => would(team, "win a title this season"),
        What::Rank => would(team, &format!("finish {t}")),
        _ => would(s, &format!("have {}", about_him(&t, v))),
    })
}

fn clause(w: &World, to: PromiseTo, x: &Part, v: Voice) -> Option<String> {
    let (s, his, him) = v.he();
    let c = v.coach();
    let win = window(w, x);
    Some(match x.fact {
        Fact::Starts => would(s, &format!("start {win}")),
        Fact::Snaps => would(
            s,
            &format!("play at least {} percent of the snaps on {his} side of the ball {win}", (x.n * 100.0).round()),
        ),
        Fact::Usage => match x.usage {
            Some(u) => would(s, &format!("get {} {win}", about_him(&u.words(), v))),
            None => would(c, &format!("use {him} the way {c} said {win}")),
        },
        Fact::Season => season_term(x.usage.as_ref()?, v)?,
        Fact::Practice => would(s, &format!("practice with the first team {win}")),
        Fact::Position if x.when == When::By => would(s, &format!("move to {} {win}", spot(x.arg))),
        Fact::Position => would(s, &format!("stay at {} {win}", spot(x.arg))),
        Fact::Roster => would(s, &format!("keep {his} place on the team {win}")),
        Fact::Scholarship => would(s, &format!("keep {his} scholarship {win}")),
        Fact::SchoolPay => {
            let when = if x.day.year() > w.today.year() { "next year" } else { "this year" };
            if x.n < 1000.0 {
                format!("the school would pay {him} {when}")
            } else {
                format!("the school would pay {him} at least {} {when}", crate::numbers::money_said(x.n as f64))
            }
        }
        Fact::Captain => would(s, &format!("be a captain {win}")),
        Fact::Graduates => would(s, &format!("graduate {win}")),
        Fact::Eligible => would(s, &format!("stay eligible {win}")),
        Fact::Drafted => match x.n.round() as i32 {
            1 => would(c, &format!("take {him} in the first round")),
            r if r >= 7 => would(c, &format!("draft {him}")),
            r => would(c, &format!("take {him} by round {r}")),
        },
        Fact::Club => wouldnt(c, &format!("trade {him} {win}")),
        Fact::CoachJob => {
            let About::Coach(k) = x.about else { return None };
            if to == PromiseTo::Coach(k as usize) {
                return None;
            }
            let name = w.coaches.get(k as usize)?.name.clone();
            let last = crate::world::names::surname_of(&name).to_string();
            let role = match catalogue::role_of(x.arg) {
                Some(Role::PositionCoach(_)) | None => "position coach",
                Some(r) => r.name(),
            };
            if x.mark == Mark::Isnt {
                return Some(format!("Coach {last} wouldn't be the {role} {win}"));
            }
            format!("Coach {last} would still be {his} {role} {win}")
        }
        Fact::YouStay => would(c, &format!("still be head coach here {win}")),
        Fact::System if x.mark == Mark::Isnt => {
            would(v.team(), &format!("be out of {} {win}", catalogue::system_words(x.arg)?))
        }
        Fact::System => would(v.team(), &format!("run {} {win}", catalogue::system_words(x.arg)?)),
        Fact::Signings => {
            let pos = spot(x.arg);
            match (x.mark, x.n.round() as i32) {
                (Mark::AtMost, 0) => wouldnt(c, &format!("sign another {pos} {win}")),
                (Mark::AtMost, n) => would(c, &format!("sign no more than {n} {pos}s {win}")),
                (_, n) if n <= 1 => would(c, &format!("sign a {pos} {win}")),
                (_, n) => would(c, &format!("sign at least {n} {pos}s {win}")),
            }
        }
        Fact::Room => {
            let room = Room::from_index(x.arg as u8).map_or("new building", |r| r.words());
            format!("the new {room} would be built {win}")
        }
        Fact::Touches => would(s, &format!("get more touches {win}")),
        Fact::Place => match x.arg {
            0 => would(s, &format!("keep {his} starting job {win}")),
            1 => would(s, &format!("keep {his} role {win}")),
            _ => would(s, &format!("keep {his} place on the team {win}")),
        },
        Fact::Join => match x.arg {
            0 => would(s, "have a starting job here"),
            _ => would(s, "have a real role here"),
        },
        Fact::Pledge => {
            let pos = x.arg & 0xFF;
            match pledge::Kind::of((x.arg >> 8) as u8)? {
                pledge::Kind::Start => would(s, &format!("start in {his} first season")),
                pledge::Kind::Role => would(s, &format!("have a real role in {his} first season")),
                pledge::Kind::Position => would(s, &format!("play {}", spot(pos))),
                pledge::Kind::Early => would(s, "get an early chance to play"),
                pledge::Kind::NoRedshirt => wouldnt(s, "redshirt"),
                pledge::Kind::Usage => would(c, &format!("use {him} the way {c} said")),
            }
        }
        Fact::Help => match x.arg {
            255 => would(c, "bring in help"),
            p => would(c, &format!("bring in a starter at {}", spot(p))),
        },
        Fact::Work => match x.arg {
            0 => would(c, &format!("put {him} on a skill project")),
            1 => would(c, &format!("put {him} on a body project")),
            2 => would(c, &format!("give {him} a focus in practice")),
            k => would(c, &format!("move {him} to {}", spot(k - 3))),
        },
        Fact::ProContract => would(c, &format!("sign {him} to a new contract")),
        Fact::Clean | Fact::Booster | Fact::Raise => return None,
    })
}

/// His line (or his family's) at a moment of promise `p`: a version of the
/// family's part, or "" while the part has none this speaker can say.
pub fn line(w: &World, pen: &mut Pen, i: usize, p: &Promise, m: Moment, kin: bool) -> String {
    let Some(fam) = family(w, p) else { return String::new() };
    let Some(said) = words(w, p, if kin { Voice::Kin } else { Voice::His }) else { return String::new() };
    let spk = if kin { Speaker::parent(w, i) } else { Speaker::player(w, i) };
    let mut f = talks::player_facts(w, i);
    f.set("promise", said);
    pen.line(&[&part_key(fam, m, kin)], &spk, &f)
}

/// A reason he (or his family) takes: it takes at least this much off the
/// cost for them (as `judge`'s words read it: "He knows why").
const TAKEN: f32 = 0.6;

/// You told him (or his family) the real reason behind promise `p`.
fn told(w: &World, p: &Promise, id: u32, kin: bool) -> bool {
    let bits = p.shape.as_deref().map_or(0, |s| s.told);
    if kin {
        bits & TOLD_FAMILY != 0
    } else {
        bits & TOLD_HIM != 0 || w.folk.mine.told_straight.iter().any(|x| x.0 == id && x.1 >= p.made)
    }
}

/// What he (or his family) makes of promise `p` broken on day `d`: the
/// real reason taken, a reason told and not taken, or no reason at all.
pub fn after(w: &World, p: &Promise, i: usize, d: Date, kin: bool) -> Moment {
    if !reasons::found(w, i, p.made, d).any() {
        return Moment::Broken;
    }
    let x = reasons::weigh(w, p, i, d);
    let share = if kin { x.family } else { x.him };
    if share < TAKEN {
        Moment::Reason
    } else if told(w, p, w.people[i].player.id, kin) {
        Moment::Unfair
    } else {
        Moment::Broken
    }
}

/// His answer when you tell him (or his family) the real reason now.
pub fn told_now(w: &World, p: &Promise, i: usize, kin: bool) -> Moment {
    let x = reasons::weigh(w, p, i, w.today);
    if (if kin { x.family } else { x.him }) < TAKEN { Moment::Reason } else { Moment::Unfair }
}

/// His words at a moment of promise `k` for a note (kept, broken, the real
/// reason from the ledger): `Name: "..."`, when he is still on your team
/// and the part has a version he can say.
pub fn note_line(w: &mut World, k: usize, m: Moment, kin: bool) -> Option<String> {
    let p = w.folk.promises.get(k)?.clone();
    let PromiseTo::Player(id) = p.to else { return None };
    let i = crate::world::folk::person(w, id)?;
    if !Team::seat(w).is_some_and(|t| t.roster(w).contains(&i)) {
        return None;
    }
    let seed = 0x9_0000_0000 ^ (k as u64) << 12 ^ (w.today.days_to(p.made).unsigned_abs() as u64) << 32;
    let mut pen = Pen::take(w, seed);
    let line = line(w, &mut pen, i, &p, m, kin);
    pen.put(w);
    if line.is_empty() {
        return None;
    }
    let who = if kin {
        format!("His {}", talks::parent_word(w, i))
    } else {
        w.people[i].name.split_whitespace().next().unwrap_or("He").to_string()
    };
    Some(format!("{who}: \"{line}\""))
}

/// His first words on a promise point (`talks::one_on_one_open`): slipping
/// on an open one; on a broken one, what he makes of it. "" when the
/// promise or the part has nothing to say.
pub fn on_point(w: &World, pen: &mut Pen, i: usize, broken: bool) -> String {
    let id = w.people[i].player.id;
    if broken {
        let Some(k) = broken_of(w, id) else { return String::new() };
        let p = &w.folk.promises[k];
        let m = after(w, p, i, p.due, false);
        line(w, pen, i, p, m, false)
    } else {
        let Some(k) = talks::slipped(w, id) else { return String::new() };
        line(w, pen, i, &w.folk.promises[k], Moment::Slipping, false)
    }
}

/// The promise to him that broke last (the fact sheet's broken promise
/// point reads the last four months).
pub fn broken_of(w: &World, id: u32) -> Option<usize> {
    (0..w.folk.promises.len()).rev().find(|&k| {
        let p = &w.folk.promises[k];
        p.to == PromiseTo::Player(id) && p.kept == Some(false) && p.due.days_to(w.today) <= 120
    })
}
