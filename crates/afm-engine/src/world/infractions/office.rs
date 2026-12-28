//! The compliance office (lane IF4, `docs/design/infractions.md`, IN4): a
//! department beside the other support departments, with a director and
//! staff by level and money, at every college and NFL club. It does three
//! things:
//!
//! - It **teaches** (`teach`): a bigger, better office means fewer Level
//!   III mistakes by the staff (and fewer payroll errors in a club's cap
//!   office). It replaces lane IF2's stand-in by level.
//! - It **watches** (`sees`): it reads call logs, visit and hours forms,
//!   NIL deals and certification, and finds some acts at its own place
//!   with nobody telling, most of the staff's mistakes inside a year. A
//!   scheme it brings to light and the school reports stops.
//! - It **reports** (`hear`): a Level III slip right away; anything bigger
//!   after asking the head coach. An AI head coach answers by his makeup and
//!   his own part in it; one who sits on it lies on his yearly
//!   certification, its own Level I act (Bylaw 10.1), and the director who
//!   was overruled knows. At your college, when you are its head coach,
//!   your director brings it to you (lane IF6, `yours::bring`).
//!
//! A lead the school reports goes on to the NCAA as its self-report
//! (`Lead::to_body`): the booster case takes it up, and one on a Level I or
//! II break starts the investigation's year. A high school's office is its
//! athletic director, whom the world doesn't keep: its leads are heard by
//! the same rule, with no office of its own to teach or watch.
//!
//! The director and staff are drawn on keyed draws, so nothing else in the
//! world moves; a year's record of each office is kept for the case's
//! cooperation and head coach responsibility (lane IF5). Every size is
//! proposed, not confirmed.

use super::{Act, Aide, Channel, Gain, Knower, Lead, Org, Part, Party, Verdict};
use crate::calendar::infractions::{self as book, RuleId as R, Weight};
use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::people::{self, Dept, Staffer, Who, Yardstick};
use crate::world::season::key_uniform;

/// How much you back your office (yours to set; every other school's is
/// standard): staff by the money you give it (proposed, not confirmed:
/// six in ten of a standard office, or half again).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Backing {
    Lean,
    #[default]
    Standard,
    Full,
}

impl Backing {
    pub const ALL: [Backing; 3] = [Backing::Lean, Backing::Standard, Backing::Full];

    fn mult(self) -> f64 {
        match self {
            Backing::Lean => 0.6,
            Backing::Standard => 1.0,
            Backing::Full => 1.5,
        }
    }
}

/// One year of an office, kept for the case (lane IF5): a record of
/// teaching and watching rebuts head coach responsibility.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Year {
    pub year: i32,
    /// People on compliance, the director's own time counted.
    pub people: f32,
    pub director: u8,
}

/// A school's or club's compliance office: at a college the athletic
/// department's (every sport, football the biggest load), at an NFL club
/// football administration and the cap office.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Office {
    /// The director (rating 0: not staffed yet).
    pub director: Staffer,
    /// The director's share of his time on compliance: 1, or a half at
    /// Division III, where an associate athletic director does it beside
    /// other work.
    pub time: f32,
    pub staff: Vec<Staffer>,
    pub backing: Backing,
    /// The last years, oldest first (`RECORD` of them).
    pub record: Vec<Year>,
}

impl Office {
    /// People on compliance, the director's own time counted.
    pub fn people(&self) -> f64 {
        if self.director.rating == 0 { 0.0 } else { self.time as f64 + self.staff.len() as f64 }
    }
}

/// Years of record kept.
const RECORD: usize = 8;

// --- Sizes ------------------------------------------------------------------

/// People in 2026 by pay level, low to high with the athletic budget
/// (Power 4, Group of 5, FCS, Division II with the NAIA and junior
/// colleges, Division III, NFL), the director counted (the design's table,
/// IN4; proposed, not confirmed: Division II one or two, Division III one
/// at half time, an NFL club's football administration and cap office
/// three to six).
fn range(lvl: usize) -> (f64, f64) {
    [(6.0, 12.0), (3.0, 6.0), (1.0, 3.0), (1.0, 2.0), (1.0, 1.0), (3.0, 6.0)][lvl.min(5)]
}

/// The share of 2026's people a year had (proposed, not confirmed): college
/// offices grew after the 1980s' death penalty and again with NIL and the
/// House settlement's revenue share; the NFL's cap offices came with the
/// cap in 1994.
fn era(year: i32, lvl: usize) -> f64 {
    let ramp = |a: i32, b: i32| clamp((year - a) as f64 / (b - a) as f64, 0.0, 1.0);
    if lvl == 5 { 0.6 + 0.4 * ramp(1994, 2012) } else { 0.4 + 0.3 * ramp(1990, 2010) + 0.3 * ramp(2014, 2024) }
}

/// What a director is paid at each level in 2024 dollars (proposed, not
/// confirmed, from job postings); his staff about half of it.
fn going_rate(lvl: usize) -> f64 {
    [150e3, 85e3, 65e3, 55e3, 50e3, 200e3][lvl.min(5)]
}
const STAFF_PAY: f64 = 0.45;

/// A Division III director's time on compliance.
const D3_TIME: f32 = 0.5;

/// A year's chance a director leaves (another school, a move up to
/// associate athletic director) and a staff member (proposed, not
/// confirmed).
const DIRECTOR_LEAVES: f64 = 0.1;
const STAFF_LEAVES: f64 = 0.15;

/// The share of women in compliance (proposed, not confirmed: about half
/// of the profession).
const WOMEN: f64 = 0.5;

/// A staff member's rating against a fresh director at the same post.
const STAFF_BELOW: f64 = 1.5;

fn seed(w: &World, salt: u64) -> u64 {
    w.options.seed as u64 ^ 0x1F4_0000_0000 ^ salt
}

fn team_key(who: Who) -> u64 {
    match who {
        Who::Prog(k) => k as u64,
        Who::Club(t) => 0x8000 ^ t as u64,
    }
}

/// The office at a team.
pub fn of(w: &World, who: Who) -> &Office {
    &people::support_of(w, who).compliance
}

fn of_mut(w: &mut World, who: Who) -> &mut Office {
    &mut people::support_mut(w, who).compliance
}

/// The team that keeps an office at a place: a college or a club; a high
/// school's is its athletic director, whom the world doesn't keep.
pub fn who_at(w: &World, o: Org) -> Option<Who> {
    match o {
        Org::Program(j) if j < w.programs.len() => Some(Who::Prog(j)),
        Org::Club(t) if t < w.clubs.len() => Some(Who::Club(t)),
        _ => None,
    }
}

/// Where a team's athletic budget stands within its level, 0-1.
fn money(w: &World, who: Who, ys: &Yardstick) -> f64 {
    clamp(0.5 + 0.55 * people::money_ratio(w, who, Dept::Academic, ys).same_ln(), 0.0, 1.0)
}

/// Your office's team, if you hold a college or club seat.
fn yours(w: &World) -> Option<Who> {
    match Team::seat(w)? {
        Team::College(j) => Some(Who::Prog(j)),
        Team::Nfl(t) => Some(Who::Club(t)),
        _ => None,
    }
}

/// How much an office is backed today: what you set at your own team, the
/// standard everywhere else (a team you left goes back to it at its next
/// year).
pub fn backing(w: &World, who: Who) -> Backing {
    if yours(w) == Some(who) { of(w, who).backing } else { Backing::Standard }
}

/// How many people a team's office keeps this year at a backing, the
/// director counted: its level's range by its athletic budget, times the
/// era and the backing, a keyed half-person either way so teams with the
/// same money differ (held from year to year). At least the director.
fn target(w: &World, who: Who, ys: &Yardstick, backing: Backing) -> usize {
    let lvl = crate::world::departments::level(w, who);
    let (lo, hi) = range(lvl);
    let backing = backing.mult();
    let x = (lo + (hi - lo) * money(w, who, ys)) * era(w.year, lvl) * backing;
    let u = key_uniform(seed(w, 0x51) ^ team_key(who), 0);
    (x + 0.9 * (u - 0.5)).round().clamp(1.0, (hi * backing).ceil().max(1.0)) as usize
}

/// What a team pays its director, or one of his staff, this year.
fn pay(w: &World, who: Who, ys: &Yardstick, director: bool) -> f64 {
    going_rate(crate::world::departments::level(w, who))
        * people::money_ratio(w, who, Dept::Academic, ys).clamp(0.35, 10.0).same_powf(0.8)
        * crate::world::finance::data::coach_index(w.year)
        * if director { 1.0 } else { STAFF_PAY }
}

fn hire(w: &World, who: Who, rng: &mut Rng, ys: &Yardstick, director: bool) -> Staffer {
    let year = w.year;
    let fresh = people::fresh_mean(people::hire_level(w, who), people::era_of(year));
    let eth = crate::world::pro::scouts::staff_ethnicity(rng, year);
    let born = year - if director { rng.int(30, 58) } else { rng.int(23, 50) };
    let she = rng.chance(WOMEN);
    let name = crate::world::folk::cast::person_name(eth, born, she, rng);
    let centre = if director { fresh } else { fresh - STAFF_BELOW };
    let rating = clamp(rng.normal(centre, 2.8), 1.0, 20.0).round() as u8;
    let pay = pay(w, who, ys, director);
    Staffer { name, she, rating, since: year, born, pay: pay as f32, coach: None }
}

/// One team's office this year: who leaves, who steps up, who's hired, and
/// the year's record. A first fill draws its tenures back; without
/// `turnover` nobody leaves (your backing changed).
fn size(w: &mut World, who: Who, ys: &Yardstick, salt: u64, turnover: bool) {
    let year = w.year;
    let lvl = crate::world::departments::level(w, who);
    let mut rng = Rng::new((seed(w, salt) ^ team_key(who) << 20 ^ (year as u64).wrapping_mul(7919)) as u32);
    let first = of(w, who).director.rating == 0;
    let backing = backing(w, who);
    let want = target(w, who, ys, backing).saturating_sub(1);
    let mut o = std::mem::take(of_mut(w, who));
    o.backing = backing;
    o.time = if lvl == 4 { D3_TIME } else { 1.0 };
    let gone = |rng: &mut Rng, s: &Staffer, leaves: f64| {
        let age = year - s.born;
        age >= 67 || (age >= 60 && rng.chance(0.08)) || rng.chance(leaves)
    };
    if !first && turnover {
        o.staff.retain(|s| !gone(&mut rng, s, STAFF_LEAVES));
        if gone(&mut rng, &o.director.clone(), DIRECTOR_LEAVES) {
            // His best man steps up if he's near what the money draws.
            let fresh = hire(w, who, &mut rng, ys, true);
            let best = (0..o.staff.len()).max_by_key(|&k| (o.staff[k].rating, usize::MAX - k));
            o.director = match best {
                Some(k) if o.staff[k].rating as i32 + 2 >= fresh.rating as i32 => {
                    let mut s = o.staff.remove(k);
                    s.pay = fresh.pay;
                    s
                }
                _ => fresh,
            };
        }
    } else if first {
        o.director = hire(w, who, &mut rng, ys, true);
        o.director.since = year - rng.int(0, 8);
    }
    // The staff to the year's size: the weakest go, fresh people come.
    if o.staff.len() > want {
        o.staff.sort_by(|a, b| b.rating.cmp(&a.rating).then(a.since.cmp(&b.since)));
        o.staff.truncate(want);
    }
    while o.staff.len() < want {
        let mut s = hire(w, who, &mut rng, ys, false);
        if first {
            s.since = year - rng.int(0, 5);
        }
        o.staff.push(s);
    }
    o.staff.sort_by(|a, b| b.rating.cmp(&a.rating).then(a.since.cmp(&b.since)));
    if o.record.last().is_none_or(|r| r.year != year) {
        o.record.push(Year { year, people: 0.0, director: 0 });
    }
    let r = o.record.last_mut().unwrap();
    r.people = (o.time as f64 + o.staff.len() as f64) as f32;
    r.director = o.director.rating;
    if o.record.len() > RECORD {
        o.record.remove(0);
    }
    *of_mut(w, who) = o;
}

/// The offices' year at the support market (NFL camp): every college's and
/// club's office loses and replaces people and comes to the year's size.
pub(crate) fn yearly(w: &mut World, ys: &Yardstick) {
    for who in people::teams(w) {
        size(w, who, ys, 0x52, true);
    }
}

/// Fills any office never staffed (an older file, a new team).
pub(crate) fn ensure(w: &mut World) {
    let open: Vec<Who> = people::teams(w).into_iter().filter(|&who| of(w, who).director.rating == 0).collect();
    if open.is_empty() {
        return;
    }
    let ys = people::yardstick(w);
    for who in open {
        size(w, who, &ys, 0x53, true);
    }
}

/// Sets how much you back your office; it comes to its new size now.
pub fn back(w: &mut World, b: Backing) {
    let Some(who) = yours(w) else { return };
    of_mut(w, who).backing = b;
    let ys = people::yardstick(w);
    let (y, m, d) = w.today.parts();
    let salt = 0x54 ^ ((y as u64) * 400 + m as u64 * 32 + d as u64) << 8;
    size(w, who, &ys, salt, false);
}

/// One way to back your office: the people it would keep, the director
/// counted, what they cost the department a year beside a standard office
/// (less than nothing for a lean one), and its strength (`score`) under
/// the director you have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub backing: Backing,
    pub people: usize,
    pub extra: f64,
    pub score: f64,
}

/// The three ways to back your office, as they stand this year. None
/// without a college or club seat.
pub fn plans(w: &World) -> Option<[Plan; 3]> {
    let who = yours(w)?;
    let ys = people::yardstick(w);
    let at = |b| target(w, who, &ys, b);
    let (standard, each) = (at(Backing::Standard) as f64, pay(w, who, &ys, false));
    let o = of(w, who);
    Some(Backing::ALL.map(|b| {
        let people = at(b);
        Plan {
            backing: b,
            people,
            extra: (people as f64 - standard) * each,
            score: strength(o.time as f64 + people as f64 - 1.0, o.director.rating as f64),
        }
    }))
}

/// What your backing adds to your college's books a year beside a standard
/// office, whose cost the budget's administration line already holds.
pub(crate) fn extra_cost(w: &World) -> Option<(usize, f64)> {
    let Some(Who::Prog(j)) = yours(w) else { return None };
    let b = of(w, Who::Prog(j)).backing;
    if b == Backing::Standard {
        return None;
    }
    plans(w)?.iter().find(|p| p.backing == b).map(|p| (j, p.extra))
}

// --- What it does ------------------------------------------------------------

/// The people and director an office of ordinary size and pay has at a
/// level, a G5 office in 2026 (the reads' centre).
const REF_PEOPLE: f64 = 4.5;
const REF_DIRECTOR: f64 = 10.0;

/// An office's strength, about -2 to 1: each doubling of its people half a
/// point, each 4 points of its director's rating half a point, around a
/// Group of 5 office in 2026 (proposed, not confirmed). An office not
/// staffed yet reads as its level's typical one.
pub fn score(w: &World, who: Who) -> f64 {
    let o = of(w, who);
    let (people, rating) = if o.director.rating == 0 {
        let lvl = crate::world::departments::level(w, who);
        let (lo, hi) = range(lvl);
        let t = if lvl == 4 { D3_TIME as f64 } else { 1.0 };
        (
            ((lo + hi) / 2.0 * era(w.year, lvl) - 1.0).max(0.0) + t,
            people::fresh_mean(people::hire_level(w, who), people::era_of(w.year)),
        )
    } else {
        (o.people(), o.director.rating as f64)
    };
    strength(people, rating)
}

fn strength(people: f64, rating: f64) -> f64 {
    clamp(0.5 * (people.max(0.25) / REF_PEOPLE).same_log2() + 0.5 * (rating - REF_DIRECTOR) / 4.0, -2.5, 2.5)
}

/// How far the office's teaching moves the staff's mistakes (proposed, not
/// confirmed): on the tiny test world's offices about 0.86 at Power 4, 0.95
/// at the Group of 5, 1.12 at the FCS, 1.2 in Division II and 1.42 in
/// Division III (lane IF2's stand-in was 0.85, 1, 1.1, 1.15, 1.15).
const TEACH: f64 = 0.2;
/// How far its watching moves what it finds (proposed, not confirmed): a
/// typical Power 4 office 1.4 times a Group of 5's, Division III half.
const WATCH: f64 = 0.4;

/// The staff's mistakes at a team, times this.
pub fn teach(w: &World, who: Who) -> f64 {
    (-TEACH * score(w, who)).same_exp()
}

/// What an office of ordinary strength finds itself in a year at its own
/// place (proposed, not confirmed): most of the staff's mistakes (with
/// the man who owns up and the paper trail, about seven in ten inside a
/// year); of what's meant, what its logs and forms show: a player played
/// before he was certified, hours and staff roles on the forms, calls and
/// visits on the logs; cash, a coach's own early call to another school's
/// player, a scheme off campus or an agent's money seldom; a staff member's
/// NIL arrangement or tampering through a go-between never (2021-25). At an NFL club the cap
/// office's own review catches a payroll error.
pub const SLIP: f64 = 0.5;

fn base(a: &Act) -> f64 {
    if matches!(a.at, Org::Club(_)) {
        return if a.rule == R::CapAndContracts && !a.willful { 0.4 } else { 0.0 };
    }
    if !a.willful {
        return SLIP;
    }
    // What went off the books the office never sees: a collective's deal
    // shows the collective, not the coach who set it up, and a go-between's
    // calls are on no phone it logs. It hears of them only when someone in
    // it tells.
    if a.go_between { 0.0 } else { meant(a.rule) }
}

/// What a college's office of ordinary strength finds in a year of a rule
/// broken on purpose.
fn meant(rule: R) -> f64 {
    match rule {
        R::IneligiblePlayer => 0.3,
        R::CountableHours | R::StaffLimits => 0.1,
        R::NilInducement => 0.0,
        R::ImpermissibleContact => 0.08,
        R::UnclearedDeal | R::CapEvasion => 0.05,
        R::ExtraBenefit => 0.04,
        R::OffCampusScouting | R::Betting => 0.03,
        R::RecruitInducement | R::Tampering | R::AgentBenefits => 0.02,
        _ => 0.0,
    }
}

/// The office's chance a year to find an act at its own place.
pub fn sees(w: &World, a: &Act) -> f64 {
    let Some(who) = who_at(w, a.at) else { return 0.0 };
    let b = base(a);
    if b <= 0.0 { 0.0 } else { watched(score(w, who), b) }
}

fn watched(score: f64, b: f64) -> f64 {
    (b * (WATCH * score).same_exp()).min(0.95)
}

/// The chance a year a college's office of a strength (`score`) finds a
/// mistake on its own staff (no rule), or a rule broken on purpose: what
/// its screen says it watches.
pub fn finds(score: f64, rule: Option<R>) -> f64 {
    watched(score, rule.map_or(SLIP, meant))
}

// --- Reporting ---------------------------------------------------------------

/// An AI head coach's chance to report a break of the middle weight or more
/// that his office brought him, by his own part in it (proposed, not
/// confirmed): nine in ten with no part; seven in ten when it was a man on
/// his staff; a third when he knew; one in ten when he did it.
fn reports_by_part(part: Option<Part>, staff: bool) -> f64 {
    match part {
        Some(Part::Did) => 0.1,
        Some(_) => 0.35,
        None if staff => 0.7,
        None => 0.9,
    }
}

/// How his makeup moves the odds, on each trait's z (proposed, not
/// confirmed): honesty most, professionalism, greed against; a hot seat
/// makes a man hide more.
const HONEST: f64 = 2.0;
const PRO: f64 = 1.0;
const GREED: f64 = 0.8;
const HOT: f64 = 0.6;
/// No head coach to ask (a vacancy): the athletic director reports.
const NO_HEAD: f64 = 0.95;
/// A break that landed the program a man, a signing or a transfer, costs it
/// the man as well as the penalty, so he reports it at a fifth of the odds
/// (proposed, not confirmed: self-reports are a fifth of the NCAA's cases,
/// 2025, and most of them are slips and staff benefits, not recruiting
/// wins).
const LANDED: f64 = 0.2;

/// The head coach's part in an act: his own, as a knower, or none.
fn his_part(a: &Act, hc: usize) -> Option<Part> {
    let me = Party::Coach(hc);
    if a.by == me || (a.rule == R::NilInducement && a.staff == Some(hc)) {
        return Some(Part::Did);
    }
    super::knowers::knowers(a).into_iter().find(|x| x.0 == me).map(|x| x.1)
}

/// The chance a head coach reports it.
pub fn reports(w: &World, a: &Act, hc: Option<usize>) -> f64 {
    let Some(hc) = hc else { return NO_HEAD };
    let staff = matches!(a.by, Party::Coach(c) if c != hc)
        || matches!(a.by, Party::Aide(..) | Party::Assistant(_))
        || a.staff.is_some();
    let p = reports_by_part(his_part(a, hc), staff);
    let m: Makeup = makeup::makeup(w, Them::Coach(hc));
    let hot = if crate::world::staff::hot_seat::on(w, hc) { HOT } else { 1.0 };
    let odds = p / (1.0 - p)
        * (HONEST * Makeup::z(m.honesty) + PRO * Makeup::z(m.professionalism) - GREED * Makeup::z(m.greed)).same_exp()
        * hot
        * if matches!(a.gained, Gain::Signed | Gain::Moved) { LANDED } else { 1.0 };
    odds / (1.0 + odds)
}

/// Whether an old report of a break that landed a man, made before `LANDED`
/// was read, would still be made: as often as today's odds are of the old
/// ones, keyed to the lead (`case::review`). Any other report stands.
pub(crate) fn still_reported(w: &World, n: usize, l: &Lead, a: &Act) -> bool {
    if l.channel != Channel::Office || !matches!(a.gained, Gain::Signed | Gain::Moved) || level_three(a) {
        return true;
    }
    let p = reports(w, a, a.head);
    let odds = p / (1.0 - p) / LANDED;
    key_uniform(seed(w, 0x61), n as u64) < p / (odds / (1.0 + odds))
}

/// The place's head coach, who answers for it.
fn head_of(w: &World, o: Org) -> Option<usize> {
    match o {
        Org::Program(j) => w.programs.get(j)?.head_coach,
        Org::School(h) => w.high_schools.get(h)?.coach,
        Org::Club(t) => w.nfl.get(t)?.head_coach,
    }
}

/// Whether a place is your seat's.
fn your_place(w: &World, o: Org) -> bool {
    matches!(
        (Team::seat(w), o),
        (Some(Team::College(a)), Org::Program(b)) | (Some(Team::Nfl(a)), Org::Club(b)) | (Some(Team::High(a)), Org::School(b)) if a == b
    )
}

/// The office hears the `n`th lead: a Level III slip it reports right away;
/// at a club, the payroll error its review found, to the league. Anything
/// bigger goes to the head coach: at your place, when you are its head
/// coach, your director brings it to you (lane IF6, `yours::bring`); an AI
/// head coach reports it or sits on it (`reports`, keyed to the
/// act and the man, so he answers the same each time it comes back).
/// Reported, a scheme stops. Sat on, the act is hidden from the bodies
/// again, the head coach and the director know of it, and the head coach's
/// yearly certification that he knows of no violation is its own act
/// (`R::UnethicalConduct`), once.
pub(crate) fn hear(w: &mut World, n: usize) {
    let l = w.infractions.leads[n];
    let k = l.act as usize;
    let a = &w.infractions.acts[k];
    let minor = level_three(a) || matches!(a.at, Org::Club(_));
    let hc = head_of(w, a.at);
    let verdict = if minor {
        Verdict::Reported
    } else if your_place(w, a.at) && hc.is_some() && hc == crate::world::folk::persona::makeup::your_coach(w) {
        Verdict::Yours
    } else {
        let key = (k as u64) << 24 ^ hc.map_or(0xFF_FFFF, |c| c as u64);
        if key_uniform(seed(w, 0x60), key) < reports(w, a, hc) { Verdict::Reported } else { Verdict::Kept }
    };
    w.infractions.leads[n].office = Some(verdict);
    match verdict {
        Verdict::Reported => {
            let today = w.today;
            let a = &mut w.infractions.acts[k];
            if a.goes_on {
                a.goes_on = false;
                a.through = Some(today);
            }
        }
        Verdict::Kept => sit_on(w, k, hc),
        // Your director brings it to you (lane IF6).
        Verdict::Yours => super::yours::bring(w, n),
    }
}

/// What hiding a break is: at a college the NCAA's unethical conduct, at a
/// high school a false report to its association (lane IF7), at a club a
/// false answer to the league (lane IF8).
pub(super) fn hiding(at: Org) -> R {
    match at {
        Org::School(_) => R::HsFalseReport,
        Org::Club(_) => R::NflFalseAnswer,
        Org::Program(_) => R::UnethicalConduct,
    }
}

/// A head coach sits on an act his office brought him (with no head coach,
/// the athletic director, whom the world keeps by job only: no act of his).
fn sit_on(w: &mut World, k: usize, hc: Option<usize>) {
    let at = w.infractions.acts[k].at;
    let director = Party::Aide(at, Aide::Compliance);
    {
        let a = &mut w.infractions.acts[k];
        a.out = None;
        let all = super::knowers::knowers(a);
        for p in hc.map(Party::Coach).into_iter().chain([director]) {
            if !all.iter().any(|x| x.0 == p) {
                a.knew.push(Knower { who: p, part: Part::Knew });
            }
        }
    }
    let Some(hc) = hc else { return };
    let me = Party::Coach(hc);
    if w.infractions.acts.iter().any(|x| x.covers == Some(k as u32) && x.by == me) {
        return;
    }
    let mut c = Act::new(w, hiding(at), at, me);
    c.head = Some(hc);
    c.there.push(director);
    c.covers = Some(k as u32);
    c.what.push(
        if matches!(at, Org::School(_)) {
            "kept a violation his athletic director brought him from the state association"
        } else {
            "signed his yearly certification that he knew of no violation, over one his office brought him"
        }
        .into(),
    );
    super::act(w, c);
}

/// A Level III slip: a minor rule, or anything nobody meant (an
/// inadvertent, isolated, minimal break; a small benefit given by mistake).
/// A player's own matter is handled the same way, reported at once and
/// never investigated (`reinstatement`).
pub fn level_three(a: &Act) -> bool {
    !a.willful || book::rule(a.rule).weight == Weight::Minor || reinstatement(a)
}

/// A player's own benefit, bet or agent's money that nobody on the staff
/// knew of is the reinstatement staff's matter, not a case against the
/// school: he is held out and repays (`player_sits`), and the school's part
/// is a Level III report. A staff member who knew makes it the school's
/// (Ohio State 2011, where the head coach knew of the players' sales).
pub fn reinstatement(a: &Act) -> bool {
    let staff = |p: &Party| match *p {
        Party::Coach(c) => Some(c) == a.head || Some(c) == a.staff,
        Party::Aide(..) | Party::Assistant(_) | Party::You => true,
        _ => false,
    };
    matches!(a.by, Party::Player(_))
        && matches!(a.rule, R::ExtraBenefit | R::Betting | R::AgentBenefits)
        && !super::knowers::knowers(a).iter().any(|(p, part)| *part == Part::Knew && staff(p))
}

/// Whether a lead reached a body: every channel but the office, and the
/// office's when the school reported it.
pub fn to_body(l: &Lead) -> bool {
    l.channel != Channel::Office || l.office == Some(Verdict::Reported)
}
