//! The college case (infractions lane IF5, `docs/design/infractions.md`,
//! IN5, IN7 and IN9): what a body does with a lead it takes up, step by
//! step, and what its decision costs, landing in the world's own systems.
//!
//! The NCAA's desk: a Level III slip is handled on paper and answered with a
//! letter in about three weeks. Anything bigger is investigated for months
//! (the place is under investigation, so its people talk more: `knowers`),
//! and what can be proven goes into a notice of allegations; most cases
//! close without one. Then the path (a negotiated resolution from 2019, a
//! summary disposition, a written record or a contested hearing), the
//! decision with its level, its class from the factors and the penalties
//! from the guidelines' ranges, and probation. A case decided from July
//! 2025 turns a scholarship cut into a fine of the scholarships' cost and a
//! postseason ban into a fine of the lost postseason money.
//!
//! The College Sports Commission's desk (from July 2025): a deal NIL Go
//! never cleared and cap evasion. Until its participation agreement takes
//! effect (calendar topic 11's item 13, a yearly vote from 2027) it can
//! only hold the player out, warn the school and refer a repeat or a
//! serious case to the NCAA; after, its rulings bind.
//!
//! Your seat's own choices in a case (self-reporting, the interviews, the
//! path) are `yours`'s before the NCAA and `commission_seat`'s before the
//! Commission. Every draw is keyed to the case. Every size is proposed, not
//! confirmed.

pub(crate) mod review;

use super::{Act, Channel, Forum, Lead, Org, Part, Party, Penalty, suspension};
use crate::calendar::infractions::{self as book, Body, Grade, Pending, RuleId as R, Weight};
use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::world::coach::Employer;
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::folk::claims::words::counted;
use crate::world::people::Who;
use crate::world::scan::Row;
use crate::world::season::key_uniform;
use crate::world::{Stage as Life, World};

// --- The case's own record ----------------------------------------------------------

/// Where a case stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stage {
    /// Enforcement interviews people and asks for records.
    Investigation,
    /// The notice of allegations is out; the parties settle on the path.
    Allegations,
    /// On its path to the decision.
    Resolution,
    /// A Level III slip handled on paper: a letter in weeks.
    Letter,
    /// Decided, with its penalties.
    Decided,
    /// Closed without allegations: nothing could be proven.
    Closed,
}

/// How a case is resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Path {
    /// Facts and penalties agreed with enforcement: no appeal, no precedent
    /// (Division I from 2019).
    Negotiated,
    /// The school and enforcement agree on the facts; the committee sets
    /// the penalties.
    Summary,
    /// The committee decides on the written record.
    Written,
    /// A contested hearing before the Committee on Infractions.
    Hearing,
    /// The school accepts the College Sports Commission's finding.
    Accepted,
    /// The school takes the Commission's finding to the House settlement's
    /// neutral arbiter.
    Arbiter,
}

impl Path {
    pub fn words(self) -> &'static str {
        match self {
            Path::Negotiated => "a negotiated resolution",
            Path::Summary => "a summary disposition",
            Path::Written => "a decision on the written record",
            Path::Hearing => "a contested hearing",
            Path::Accepted => "a finding the school accepted",
            Path::Arbiter => "a neutral arbiter",
        }
    }

    /// Whether the school contests it: the proof is weighed again.
    pub fn contests(self) -> bool {
        matches!(self, Path::Hearing | Path::Arbiter)
    }
}

/// A case's class under the penalty guidelines (from August 2013).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Class {
    Aggravated,
    Standard,
    Mitigated,
}

impl Class {
    pub fn words(self) -> &'static str {
        match self {
            Class::Aggravated => "Aggravated",
            Class::Standard => "Standard",
            Class::Mitigated => "Mitigated",
        }
    }
}

/// A factor the committee weighs (Bylaw 19.12.3 and 19.12.4), each read
/// from what happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Factor {
    // Aggravating.
    /// A Level I, II or major decision at the program in the last five
    /// years, or a case while on probation.
    Repeat,
    /// Two or more Level I violations.
    MultipleLevelI,
    /// Lack of institutional control.
    LackOfControl,
    /// Obstruction: someone hid it.
    CoverUp,
    /// Deliberate: a large sum, or a scheme that went on.
    Deliberate,
    /// The head coach did it or knew of it.
    HeadCoach,
    /// Men played while ineligible.
    IneligiblePlay,
    /// A coach in a position of trust did it.
    Authority,
    /// Three or more Level II violations.
    ManyLevelII,
    // Mitigating.
    /// The school found it and reported it itself.
    SelfReport,
    /// The school let the man go or cut the booster off.
    Corrective,
    /// Exemplary cooperation.
    Cooperation,
    /// An established history of reporting its own Level III slips.
    LevelThreeHistory,
    /// A working system to monitor.
    Monitoring,
    /// No Level I, II or major decision in the last ten years.
    NoPrior,
    /// Nobody meant it.
    Inadvertent,
}

impl Factor {
    pub fn aggravating(self) -> bool {
        matches!(
            self,
            Factor::Repeat
                | Factor::MultipleLevelI
                | Factor::LackOfControl
                | Factor::CoverUp
                | Factor::Deliberate
                | Factor::HeadCoach
                | Factor::IneligiblePlay
                | Factor::Authority
                | Factor::ManyLevelII
        )
    }

    pub fn words(self) -> &'static str {
        match self {
            Factor::Repeat => "a repeat case",
            Factor::MultipleLevelI => "more than one Level I violation",
            Factor::LackOfControl => "a lack of institutional control",
            Factor::CoverUp => "a cover-up",
            Factor::Deliberate => "deliberate violations",
            Factor::HeadCoach => "the head coach's part",
            Factor::IneligiblePlay => "men who played while ineligible",
            Factor::Authority => "a coach in a position of trust",
            Factor::ManyLevelII => "several Level II violations",
            Factor::SelfReport => "the school's own report",
            Factor::Corrective => "the school's quick action",
            Factor::Cooperation => "exemplary cooperation",
            Factor::LevelThreeHistory => "a history of reporting its own slips",
            Factor::Monitoring => "a working compliance system",
            Factor::NoPrior => "no case in ten years",
            Factor::Inadvertent => "nobody meant it",
        }
    }
}

/// A case's steps (lane IF5): kept on the cases these desks open.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Steps {
    pub stage: Stage,
    /// The day of the next step (the decision's day once decided).
    pub next: Date,
    /// The notice of allegations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<Date>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<Path>,
    /// The case's level on its body's scale, once decided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grade: Option<Grade>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<Class>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub factors: Vec<Factor>,
    /// What the decision found beyond the acts themselves: head coach
    /// responsibility, failure to monitor, lack of institutional control.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub charges: Vec<R>,
    /// Probation's last day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probation: Option<Date>,
    /// Your part in a case at your program (lane IF6): your word to the
    /// staff, your interview, the path you picked, your men's interviews.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yours: Option<Box<super::yours::Yours>>,
    /// A high school's appeal to its association's board (lane IF7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appeal: Option<super::association::Appeal>,
}

impl Steps {
    pub(crate) fn at(stage: Stage, next: Date) -> Steps {
        Steps {
            stage,
            next,
            notice: None,
            path: None,
            grade: None,
            class: None,
            factors: Vec::new(),
            charges: Vec::new(),
            probation: None,
            yours: None,
            appeal: None,
        }
    }
}

// --- Sizes (proposed, not confirmed) ------------------------------------------------

/// Months of investigation: 4 to 20 (the 2023-24 annual report), about 6
/// at the middle (2025): 4 plus 16 times a draw cubed.
fn investigation_months(u: f64) -> f64 {
    4.0 + 16.0 * u * u * u
}

/// Months from the notice to the path (about 5, 2025): 3 to 8.
fn allegation_months(u: f64) -> f64 {
    3.0 + 5.0 * u
}

/// Months on each path to the decision (2025: negotiated 1, summary 7,
/// written record 6, hearing 10).
fn path_months(p: Path, u: f64) -> f64 {
    let m = match p {
        Path::Negotiated => 1.0,
        Path::Summary => 7.0,
        Path::Written => 6.0,
        Path::Hearing => 10.0,
        // The Commission's own days (`commission_seat`).
        Path::Accepted | Path::Arbiter => 1.0,
    };
    m * (0.7 + 0.6 * u)
}

/// Days to a Level III letter: 8 to 36 (about 22 on average, 2024-25).
fn letter_days(u: f64) -> i32 {
    8 + (28.0 * u) as i32
}

/// Months the Commission looks into a deal, and into a school's way around
/// the cap (proposed: the first ones, opened through 2026, ran past the
/// year's end with none finished).
fn commission_months(u: f64, cap: bool) -> f64 {
    if cap { 8.0 + 8.0 * u } else { 2.0 + 4.0 * u }
}

/// How sure a lead is, by where it came from: the school's own report and
/// a record nearly prove it; the man who did it or gained by it telling
/// usually does; a man who only heard of it, a rival's complaint or a story
/// with no source seldom.
fn strength(l: &Lead) -> f64 {
    match (l.channel, l.part) {
        (Channel::Office, _) => 1.0,
        (Channel::Paper | Channel::Law | Channel::Enforcement, _) => 0.85,
        (_, Some(Part::Did | Part::Gained)) => 0.75,
        (_, Some(Part::There)) => 0.55,
        (Channel::Rival, _) => 0.3,
        (Channel::Press, None) => 0.25,
        _ => 0.35,
    }
}

/// The interviews: one more knower who can still be asked corroborates.
const INTERVIEWS: f64 = 0.3;
/// Tampering before the reasonable-person standard (item 15) is charged
/// only on direct proof: the man who did it, a record or the school's own
/// report. A transfer's, a rival's or a story's word that he was called
/// early is circumstantial and counts half (proposed, not confirmed; the
/// NCAA proposed the standard in 2025 because tampering was so seldom
/// provable).
const CIRCUMSTANTIAL: f64 = 0.5;

/// How much of a lead's strength reaches the staff's part: all of it, but
/// for tampering before the reasonable-person standard on anyone's word but
/// the man who did it, a record or the school's own report. Through a
/// go-between nobody the NCAA can ask (an agent, a trainer, a former
/// teammate) the player's, a rival's or a story's word shows only that
/// someone called, not who sent him, and proves nothing of the staff's part;
/// through the collective, a booster the school answers for, it counts half
/// (proposed, not confirmed; the NCAA proposed presuming the violation in
/// 2026 because a go-between's tampering was so seldom provable).
fn hearsay(w: &World, a: &Act, l: &Lead) -> f64 {
    if !matches!(a.rule, R::Tampering)
        || super::passed(w, Pending::ReasonablePerson, w.today)
        || matches!(l.channel, Channel::Office | Channel::Paper | Channel::Law | Channel::Enforcement)
        || l.part == Some(Part::Did)
    {
        return 1.0;
    }
    if unreached(w, a) && l.part != Some(Part::There) { 0.0 } else { CIRCUMSTANTIAL }
}

/// Tampering through a go-between the NCAA can't interview: an agent, a
/// trainer or a former teammate, none of them bound by its rules. The
/// college sports law binds agents from the day it is signed, and most
/// go-betweens are agents: what one says counts half then, as a booster's
/// (proposed, not confirmed).
fn unreached(w: &World, a: &Act) -> bool {
    a.go_between && a.there.is_empty() && !a.date.is_some_and(|d| crate::world::sports_act::binds_agents(w, d))
}

/// The reasonable-person standard (item 15): tampering charged on
/// circumstantial evidence, half the doubt gone.
const REASONABLE: f64 = 0.5;

/// A sum that makes a payment deliberate (proposed): $20,000.
const DELIBERATE: f64 = 20_000.0;
/// A sum that moves a break's level up (the rule book's Money factor).
const MONEY_UP: f64 = 5_000.0;

/// The weeks a season's head coach suspension is read against.
const SEASON_GAMES: f64 = 12.0;

/// A Level III letter suspends the coach who did it for a game this often
/// (93 suspensions in 3,329 Level III cases, 2024-25).
const L3_SUSPENSION: f64 = 0.03;

/// The guidelines' ranges by level and class: probation years, a fine's
/// share of the football budget, scholarships as a share of the limit,
/// official visits cut, weeks without recruiting calls, postseason years,
/// show-cause years for the man who did it and a head coach's suspension
/// as a share of the season. Anchored on the real decisions (Michigan
/// 2025 I-Aggravated: four years' probation, official visits down 25%, 14
/// weeks without calls; Ohio State 2022 I-Standard: four years and a
/// postseason; Iowa 2026 II-Mitigated: one year, $25,000, up to 5% of
/// recruiting and up to three weeks without calls, II-Standard to 12.5%;
/// show-causes 6.1 years at Level I and 1.9 at Level II on average). The
/// table itself (Figure 19-1) couldn't be read from the cloud: the ranges
/// are proposed, not confirmed.
struct Range {
    probation: (f64, f64),
    fine: (f64, f64),
    scholarships: (f64, f64),
    visits: (f64, f64),
    calls: (f64, f64),
    postseason: (f64, f64),
    show_cause: (f64, f64),
    suspension: (f64, f64),
}

fn range(level_one: bool, class: Class) -> Range {
    match (level_one, class) {
        (true, Class::Aggravated) => Range {
            probation: (4.0, 5.0),
            fine: (0.03, 0.05),
            scholarships: (0.25, 0.5),
            visits: (0.25, 0.5),
            calls: (12.0, 26.0),
            postseason: (2.0, 4.0),
            show_cause: (6.0, 10.0),
            suspension: (0.5, 1.0),
        },
        (true, Class::Standard) => Range {
            probation: (2.0, 4.0),
            fine: (0.01, 0.03),
            scholarships: (0.125, 0.25),
            visits: (0.125, 0.25),
            calls: (7.0, 12.0),
            postseason: (1.0, 2.0),
            show_cause: (2.0, 6.0),
            suspension: (0.3, 0.5),
        },
        (true, Class::Mitigated) => Range {
            probation: (1.0, 3.0),
            fine: (0.0, 0.01),
            scholarships: (0.0, 0.125),
            visits: (0.0, 0.125),
            calls: (0.0, 6.0),
            postseason: (0.0, 1.0),
            show_cause: (0.0, 2.0),
            suspension: (0.1, 0.3),
        },
        (false, Class::Aggravated) => Range {
            probation: (2.0, 3.0),
            fine: (0.0, 0.01),
            scholarships: (0.05, 0.1),
            visits: (0.05, 0.125),
            calls: (3.0, 6.0),
            postseason: (0.0, 0.0),
            show_cause: (1.0, 3.0),
            suspension: (0.1, 0.3),
        },
        (false, Class::Standard) => Range {
            probation: (1.0, 2.0),
            fine: (0.0, 0.005),
            scholarships: (0.0, 0.05),
            visits: (0.0, 0.125),
            calls: (0.0, 6.0),
            postseason: (0.0, 0.0),
            show_cause: (0.0, 1.0),
            suspension: (0.0, 0.1),
        },
        (false, Class::Mitigated) => Range {
            probation: (1.0, 1.0),
            fine: (0.0, 0.0),
            scholarships: (0.0, 0.0),
            visits: (0.0, 0.05),
            calls: (0.0, 3.0),
            postseason: (0.0, 0.0),
            show_cause: (0.0, 0.0),
            suspension: (0.0, 0.1),
        },
    }
}

/// The fine's base by era: none before the levels, $5,000 to the January
/// 2024 penalty changes, then $25,000 at Level II and $50,000 at Level I
/// with the share of the budget doubled, up to 10% (proposed reading of
/// "$25,000 to $50,000 plus up to 10%").
fn fine_base(d: Date, level_one: bool) -> (f64, f64) {
    if d < book::day(book::LEVELS_FROM) {
        (0.0, 0.0)
    } else if d < book::day(book::SHOW_CAUSE_FOLLOWS_FROM) {
        (5_000.0, 1.0)
    } else if level_one {
        (50_000.0, 2.0)
    } else {
        (25_000.0, 2.0)
    }
}

/// The Commission's own fine once its rulings bind (proposed): $50,000 and
/// the money paid outside NIL Go, twice it for cap evasion.
const COMMISSION_BASE: f64 = 50_000.0;
/// The Commission's postseason ban (agreed in principle for the worst NIL
/// breaches): cap evasion of this much on purpose (proposed).
const COMMISSION_BAN: f64 = 500_000.0;
/// The Commission's first finding at a school in two years is a warning
/// letter; a repeat is referred to the NCAA.
const COMMISSION_REPEAT_DAYS: i32 = 730;
/// What each thing the school did right takes off its fine, and how many
/// keep a repeat at the lighter ruling (`commission_seat::eased`; the
/// Commission's own word is that a school that reports, cooperates and puts
/// it right can expect less; the sizes are proposed).
const COMMISSION_EASES: f64 = 0.25;
const COMMISSION_FORGIVES: usize = 2;

/// The yearly vote on calendar topic 11's item 13 (the Commission's
/// participation agreement), each 1 July from 2027 (`acts::votes`).
pub const VOTE_AGREEMENT: f64 = 0.2;

// --- The desks' day -----------------------------------------------------------------

fn seed(w: &World, salt: u64) -> u64 {
    w.options.seed as u64 ^ 0x1F5_0000_0000 ^ salt
}

fn months(d: Date, m: f64) -> Date {
    d.add((m * 30.44).round() as i32)
}

/// Every day in the office hours: the desks read the new leads, then each
/// open case whose step is due moves on.
pub(crate) fn day(w: &mut World) {
    // What the people around a deal NIL Go refused do about it.
    super::refused::day(w);
    let n = w.infractions.leads.len() as u32;
    let from = w.infractions.read.unwrap_or(0);
    w.infractions.read = Some(n);
    for k in from..n {
        intake(w, k as usize);
    }
    let today = w.today;
    let due: Vec<u32> = w
        .infractions
        .open
        .iter()
        .copied()
        .filter(|&c| w.infractions.cases[c as usize].steps.as_ref().is_some_and(|s| s.next <= today))
        .collect();
    for c in due {
        step(w, c);
    }
    // The state associations' desks read the same leads (lane IF7), and the
    // league office's (lane IF8).
    super::association::day(w);
    super::league::day(w);
    close_season(w);
}

/// The season on takes its list of closed postseasons from the programs
/// (`CollegeSeason::banned`, read by the standings, the bowls and the
/// brackets) while a ruling can still close it (`next_postseason`), so a ban
/// ruled in season is served in that season. A school in the years after a
/// move between levels is out of it the same way (`Program::shut_out`).
pub(super) fn close_season(w: &mut World) {
    let from = next_postseason(w);
    let programs = &w.programs;
    if let Some(cs) = w.college.as_mut().filter(|cs| cs.year >= from) {
        for (b, p) in cs.banned.iter_mut().zip(programs) {
            *b = p.shut_out(cs.year);
        }
    }
}

/// Whether a lead's act is still one the body can charge: inside the
/// four-year limit, unless it was willful or went on.
pub fn in_time(a: &Act, today: Date) -> bool {
    let last = a.through.or(a.date).map_or(a.year, |d| d.year());
    a.willful || a.goes_on || today.year() - last <= book::process(today).limit_years as i32
}

/// The body that rules on an act today: the Commission's own rules from
/// July 2025, the NCAA's otherwise.
pub(crate) fn body_of(a: &Act, today: Date) -> Body {
    match book::rule(a.rule).body {
        Body::Commission if book::process(today).commission => Body::Commission,
        _ => Body::Ncaa,
    }
}

/// A lead the desks read: one about a college program, to a body, that
/// the body takes up. Most die here.
fn intake(w: &mut World, n: usize) {
    let l = w.infractions.leads[n];
    let a = &w.infractions.acts[l.act as usize];
    let Org::Program(j) = a.at else { return };
    if !matches!(book::rule(a.rule).body, Body::Ncaa | Body::Commission)
        || !l.to_body()
        || a.case.is_some()
        || !in_time(a, w.today)
        || !super::knowers::taken_up(w, n, &l)
    {
        return;
    }
    // A cover-up found brings the act it hid with it.
    let mut acts = vec![l.act];
    if let Some(x) = a.covers
        && w.infractions.acts[x as usize].case.is_none()
    {
        acts.push(x);
    }
    // Investigators pull on the thread: the same man's other breaks at the
    // program that the body can still charge come in with it (a booster's
    // every payment inside the limit, as the old booster case took them).
    // A collective is many men: its thread is the staff member who set the
    // deal up, not every deal it ever paid.
    let (by, staff, today) = (a.by, a.staff, w.today);
    for (k, x) in w.infractions.acts.numbered() {
        if x.by == by
            && (!matches!(by, Party::Collective(_)) || x.staff == staff)
            && x.at == Org::Program(j)
            && x.case.is_none()
            && !acts.contains(&k)
            && matches!(book::rule(x.rule).body, Body::Ncaa | Body::Commission)
            && in_time(x, today)
            && super::knowers::pursued(x, today)
        {
            acts.push(k);
        }
    }
    let body = body_of(a, w.today);
    // The booster stops paying the day investigators come asking.
    if acts.iter().any(|&k| matches!(w.infractions.acts[k as usize].by, Party::Booster(_) | Party::Donor(_))) {
        w.programs[j].era.rogue = None;
    }
    // An open case at the place takes it in, until its notice.
    if let Some(c) = open_at(w, Org::Program(j), body) {
        for &k in &acts {
            let x = &mut w.infractions.acts[k as usize];
            x.case = Some(c);
            x.out.get_or_insert(l.channel);
            w.infractions.cases[c as usize].acts.push(k);
        }
        return;
    }
    let today = w.today;
    let key = n as u64;
    let u = key_uniform(seed(w, 0x1), key);
    let steps = match body {
        Body::Commission => {
            let cap = acts.iter().any(|&k| w.infractions.acts[k as usize].rule == R::CapEvasion);
            Steps::at(Stage::Investigation, months(today, commission_months(u, cap)))
        }
        _ if acts.iter().all(|&k| super::office::level_three(&w.infractions.acts[k as usize])) => {
            Steps::at(Stage::Letter, today.add(letter_days(u)))
        }
        _ => Steps::at(Stage::Investigation, months(today, investigation_months(u))),
    };
    let mut case = super::Case::new(w, Forum::Rules(body), Org::Program(j), l.channel);
    case.how = super::knowers::told(w, &l);
    case.yours = super::your_org(w) == Some(Org::Program(j));
    case.steps = Some(Box::new(steps));
    let id = super::open(w, case, &acts);
    w.infractions.open.push(id);
    // An investigation at your program: your part in it (lane IF6).
    super::yours::opened(w, id);
    super::heard::opened(w, id);
}

/// A lead the school reported after the desks had read it (your own
/// report, lane IF6): the desks read it now.
pub(crate) fn take_up(w: &mut World, n: usize) {
    match w.infractions.acts[w.infractions.leads[n].act as usize].at {
        Org::School(_) => super::association::intake(w, n),
        Org::Club(_) => super::league::intake(w, n),
        _ => intake(w, n),
    }
}

/// The open case at a place before its notice, at a body.
fn open_at(w: &World, at: Org, body: Body) -> Option<u32> {
    w.infractions.open.iter().copied().find(|&c| {
        let x = &w.infractions.cases[c as usize];
        x.at == at && x.forum == Forum::Rules(body) && x.steps.as_ref().is_some_and(|s| s.stage == Stage::Investigation)
    })
}

/// A case's step is due.
fn step(w: &mut World, c: u32) {
    let Some(s) = w.infractions.cases[c as usize].steps.as_ref().map(|s| s.stage) else { return };
    let forum = w.infractions.cases[c as usize].forum;
    if forum == Forum::Rules(Body::Association) {
        return super::association::step(w, c);
    }
    if forum == Forum::Rules(Body::League) {
        return super::league::step(w, c);
    }
    let commission = forum == Forum::Rules(Body::Commission);
    match s {
        Stage::Investigation if commission => commission_finds(w, c),
        Stage::Allegations if commission => commission_rules(w, c),
        Stage::Resolution if commission => arbiter(w, c),
        Stage::Investigation => investigated(w, c),
        Stage::Allegations => path(w, c),
        Stage::Resolution => decide(w, c),
        Stage::Letter => letter(w, c),
        Stage::Decided | Stage::Closed => close_out(w, c),
    }
}

pub(crate) fn steps_mut(w: &mut World, c: u32) -> &mut Steps {
    w.infractions.cases[c as usize].steps.as_mut().expect("a desk's case has steps")
}

pub(crate) fn close_out(w: &mut World, c: u32) {
    w.infractions.open.retain(|&x| x != c);
}

// --- Proof ----------------------------------------------------------------------------

/// Whether investigators can prove an act: how sure its leads are, one
/// more knower to ask, and the reasonable-person standard for tampering
/// once it passed. Keyed to the act.
fn proven(w: &World, k: u32) -> bool {
    key_uniform(seed(w, 0x2), k as u64) < sure(w, k)
}

/// How sure investigators are of an act, 0-1: its leads' strength, the
/// interviews (at your program each man's own answer and yours, lane IF6;
/// elsewhere one more knower to ask), and the reasonable-person standard
/// for tampering once it passed.
pub(crate) fn sure(w: &World, k: u32) -> f64 {
    sure_on(w, k, |x| on_record(w, x))
}

/// The same, with what each act's leads prove read by `record`.
fn sure_on(w: &World, k: u32, record: impl Fn(u32) -> f64) -> f64 {
    let a = &w.infractions.acts[k as usize];
    let mut e = record(k);
    // What a cover-up hid comes out with it: the record or the man that
    // shows the lie shows what it was told to hide.
    if let Some(c) = a.case {
        for &x in &w.infractions.cases[c as usize].acts {
            if w.infractions.acts[x as usize].covers == Some(k) {
                let s = record(x);
                e = 1.0 - (1.0 - e) * (1.0 - s);
            }
        }
    }
    // Any other act with no lead of its own was pulled in on the thread (the
    // same man's other breaks at the place): nothing on paper and nobody who
    // came forward, so only the interviews below can prove it. The NCAA has
    // no subpoena and charges only what someone with first-hand knowledge or
    // a record backs (the 84% of 2025's Division I cases closed without
    // allegations).
    match a.case.and_then(|c| super::yours::heard(w, c)) {
        Some(y) => e = super::yours::sure(w, y, k, e),
        // The men asked about tampering, other than the one who did it,
        // can only say what they saw or heard: circumstantial too, and
        // nothing of the staff's part when the go-between is out of reach.
        None if super::knowers::knowers(a).len() >= 2 => {
            let doubt = matches!(a.rule, R::Tampering) && !super::passed(w, Pending::ReasonablePerson, w.today);
            let weight = match () {
                _ if !doubt => 1.0,
                _ if unreached(w, a) => 0.0,
                _ => CIRCUMSTANTIAL,
            };
            e += (1.0 - e) * INTERVIEWS * weight;
        }
        None => {}
    }
    if matches!(a.rule, R::Tampering) && super::passed(w, Pending::ReasonablePerson, w.today) {
        e += (1.0 - e) * REASONABLE;
    }
    e
}

/// What the act's own leads prove, each lead by its strength, a
/// circumstantial one at half.
fn on_record(w: &World, k: u32) -> f64 {
    record_of(w, k, w.infractions.leads.iter().filter(|l| l.act == k))
}

fn record_of<'a>(w: &World, k: u32, leads: impl Iterator<Item = &'a Lead>) -> f64 {
    let a = &w.infractions.acts[k as usize];
    leads.map(|l| strength(l) * hearsay(w, a, l)).fold(0.0, |acc, s| 1.0 - (1.0 - acc) * (1.0 - s))
}

/// Drops the acts that can't be proven from a case, and those its body no
/// longer charges (the NCAA stopped its NIL recruiting cases with the
/// February 2024 injunction, open ones too): they stay out, in no case.
/// What is left.
pub(crate) fn keep_proven(w: &mut World, c: u32) -> Vec<u32> {
    let acts = w.infractions.cases[c as usize].acts.clone();
    let today = w.today;
    let (keep, drop): (Vec<u32>, Vec<u32>) = acts
        .into_iter()
        .partition(|&k| super::knowers::pursued(&w.infractions.acts[k as usize], today) && proven(w, k));
    for k in drop {
        w.infractions.acts[k as usize].case = None;
    }
    w.infractions.cases[c as usize].acts = keep.clone();
    keep
}

/// Drops the acts its body no longer charges from a case. What is left.
fn drop_stopped(w: &mut World, c: u32) -> Vec<u32> {
    let acts = w.infractions.cases[c as usize].acts.clone();
    let today = w.today;
    let (keep, drop): (Vec<u32>, Vec<u32>) =
        acts.into_iter().partition(|&k| super::knowers::pursued(&w.infractions.acts[k as usize], today));
    for k in drop {
        w.infractions.acts[k as usize].case = None;
    }
    w.infractions.cases[c as usize].acts = keep.clone();
    keep
}

/// Nothing proven: closed without allegations.
pub(crate) fn closed(w: &mut World, c: u32) {
    let today = w.today;
    let s = steps_mut(w, c);
    let from = std::mem::replace(&mut s.stage, Stage::Closed);
    s.next = today;
    close_out(w, c);
    suspension::dropped(w, c);
    super::heard::closed(w, c, from);
}

// --- The NCAA's steps ------------------------------------------------------------------

/// The investigation ends: what can be proven goes into a notice of
/// allegations; a case of slips alone is handled on paper.
fn investigated(w: &mut World, c: u32) {
    // At your program the interviews are each man's own (lane IF6).
    let mine = super::yours::interviews(w, c);
    let mut acts = keep_proven(w, c);
    if mine {
        acts = super::yours::after_proof(w, c, acts);
    }
    if acts.is_empty() {
        closed(w, c);
        return;
    }
    let today = w.today;
    let u = key_uniform(seed(w, 0x3), c as u64);
    if acts.iter().all(|&k| level(w, k, &acts) == Weight::Minor) {
        let s = steps_mut(w, c);
        s.stage = Stage::Letter;
        s.next = today.add(letter_days(u));
        return;
    }
    let s = steps_mut(w, c);
    s.stage = Stage::Allegations;
    s.notice = Some(today);
    s.next = months(today, allegation_months(u));
    notice_news(w, c);
    // Its head coach charged, a school may sit him before the ruling.
    if let Org::Program(j) = w.infractions.cases[c as usize].at {
        let v = verdict(w, c, j, &acts, &School::today(w, c, j));
        if let Some(h) = v.hc_charged {
            let (lo, hi) = range(v.level_one, v.class).suspension;
            suspension::charged(w, c, h, 0.5 * (lo + hi) * SEASON_GAMES);
        }
    }
    if mine {
        super::yours::noticed(w, c);
    }
    super::heard::noticed(w, c);
}

/// The parties settle on a path.
fn path(w: &mut World, c: u32) {
    let today = w.today;
    let p = choose_path(w, c);
    let u = key_uniform(seed(w, 0x5), c as u64);
    let s = steps_mut(w, c);
    s.stage = Stage::Resolution;
    s.path = Some(p);
    s.next = months(today, path_months(p, u));
}

/// The path (proposed, not confirmed): before 2019 a summary disposition
/// half the time, a hearing the rest; from 2019 nearly every case is
/// negotiated (2025: 39 of 44), and a coach still working who faces a Level
/// I finding contests it a third of the time (Michigan 2025).
fn choose_path(w: &World, c: u32) -> Path {
    // At your program the path is yours to pick (lane IF6).
    if let Some(p) = super::yours::path(w, c) {
        return p;
    }
    let u = key_uniform(seed(w, 0x4), c as u64);
    let case = &w.infractions.cases[c as usize];
    if !book::process(w.today).negotiated {
        return if u < 0.5 { Path::Summary } else { Path::Hearing };
    }
    let fights = case.acts.iter().any(|&k| {
        let a = &w.infractions.acts[k as usize];
        level(w, k, &case.acts) == Weight::Serious
            && matches!(a.by, Party::Coach(x) if w.coaches.get(x).is_some_and(|co| co.job.is_some()))
    });
    if fights && u < 0.35 {
        return Path::Hearing;
    }
    let v = key_uniform(seed(w, 0x6), c as u64);
    if v < 0.92 {
        Path::Negotiated
    } else if v < 0.95 {
        Path::Summary
    } else if v < 0.98 {
        Path::Written
    } else {
        Path::Hearing
    }
}

/// An act's weight in its case: the rule's own, moved up by what the rule
/// book says moves it, past meaning it. A slip meant, with one more of its
/// rule's factors (a pattern, the head coach, many people), is Level II; a
/// Level II break meant, with two more, is Level I. A mistake stays where
/// it is.
fn level(w: &World, k: u32, case: &[u32]) -> Weight {
    let a = &w.infractions.acts[k as usize];
    let r = book::rule(a.rule);
    if super::office::reinstatement(a) {
        return Weight::Minor;
    }
    let up = factors_on(w, a, k, case);
    if !a.willful {
        // Inadvertent and no more than a minimal advantage is Level III
        // (Bylaw 19.1.3); more than minimal (the money or a pattern) keeps
        // the rule's own weight.
        let more = up.iter().any(|f| matches!(f, book::Factor::Money | book::Factor::Pattern));
        return match r.weight {
            x if more => x,
            Weight::Serious => Weight::Middle,
            _ => Weight::Minor,
        };
    }
    let n = r.up.iter().filter(|&&f| f != book::Factor::Intent && up.contains(&f)).count();
    match r.weight {
        Weight::Minor if n >= 1 => Weight::Middle,
        Weight::Middle if n >= 2 => Weight::Serious,
        x => x,
    }
}

/// The rule book's factors present on an act.
fn factors_on(w: &World, a: &Act, k: u32, case: &[u32]) -> Vec<book::Factor> {
    use book::Factor as F;
    let acts = &w.infractions.acts;
    let mut v = Vec::new();
    if a.dollars >= MONEY_UP {
        v.push(F::Money);
    }
    if a.willful {
        v.push(F::Intent);
    }
    let same = case.iter().filter(|&&x| acts[x as usize].rule == a.rule).count();
    if a.goes_on || a.through.is_some() || same >= 3 {
        v.push(F::Pattern);
    }
    if head_part(w, a) {
        v.push(F::HeadCoach);
    }
    if case.iter().any(|&x| acts[x as usize].covers == Some(k)) {
        v.push(F::CoverUp);
    }
    if doers(w, case).len() >= 3 {
        v.push(F::Many);
    }
    v
}

/// Whether the head coach did it or knew: you, in your seat, as your coach
/// (lane IF6).
pub(crate) fn head_part(w: &World, a: &Act) -> bool {
    let Some(h) = a.head else { return false };
    let him = |p: Party| super::coach_of(w, p) == Some(h);
    him(a.by) || a.knew.iter().any(|x| him(x.who))
}

/// The men who broke the rules in a case.
fn doers(w: &World, case: &[u32]) -> Vec<Party> {
    let mut v: Vec<Party> = Vec::new();
    for &k in case {
        let by = w.infractions.acts[k as usize].by;
        if !v.contains(&by) {
            v.push(by);
        }
    }
    v
}

/// The program's decided Level I, II and major cases at the NCAA, with
/// their days and probation.
fn priors(w: &World, j: usize, before: u32) -> Vec<(Date, Option<Date>)> {
    w.infractions
        .cases
        .iter()
        .enumerate()
        .filter(|(k, c)| (*k as u32) != before && c.at == Org::Program(j) && c.forum == Forum::Rules(Body::Ncaa))
        .filter(|(_, c)| c.ruled && !c.set_aside() && c.decided.is_none_or(|d| d <= w.today))
        .filter(|(_, c)| {
            c.steps.as_ref().is_none_or(|s| {
                s.stage == Stage::Decided && !matches!(s.grade, Some(Grade::LevelIII | Grade::Secondary))
            })
        })
        .map(|(_, c)| {
            (c.decided.unwrap_or_else(|| Date::ymd(c.year, 12, 1)), c.steps.as_ref().and_then(|s| s.probation))
        })
        .collect()
}

/// Whether an earlier decision makes a new case a repeat: one in the last
/// five years, or probation still running.
fn repeats(prior: &[(Date, Option<Date>)], today: Date) -> bool {
    prior.iter().any(|(d, p)| d.days_to(today) <= 5 * 365 || p.is_some_and(|p| p >= today))
}

/// Whether the program has had no Level I, II or major decision in ten years.
fn clean(prior: &[(Date, Option<Date>)], today: Date) -> bool {
    !prior.iter().any(|(d, _)| d.days_to(today) <= 10 * 365)
}

/// An office's strength from which the school's cooperation reads as
/// exemplary, and from which its watching counts as a working system.
const COOPERATES: f64 = 0.0;
const MONITORS: f64 = 0.5;
/// The Level III reports in four years that make a history of reporting.
const HISTORY: usize = 2;

/// The chance a head coach who knew nothing shows he promoted compliance
/// and watched his staff (Bylaw 11.1.1.1), by his office's strength.
fn rebuts(office: f64) -> f64 {
    (0.3 + 0.25 * office).clamp(0.05, 0.8)
}

/// What a school's own record would bring to a case that opened today,
/// whatever the break (`verdict` reads the same marks).
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    /// The factors its past and its office already hold.
    pub factors: Vec<Factor>,
    /// Its own Level III reports in the last four years.
    pub reports: usize,
    /// The chance its head coach answers for a staff member's break he
    /// knew nothing of.
    pub answers: f64,
}

pub fn record(w: &World, j: usize) -> Record {
    let today = w.today;
    let office = super::office::score(w, Who::Prog(j));
    let prior = priors(w, j, u32::MAX);
    let reports = own_reports(w, Org::Program(j), today);
    let factors = [
        (Factor::Repeat, repeats(&prior, today)),
        (Factor::Cooperation, office >= COOPERATES),
        (Factor::LevelThreeHistory, reports >= HISTORY),
        (Factor::Monitoring, office >= MONITORS),
        (Factor::NoPrior, clean(&prior, today)),
    ];
    Record {
        factors: factors.into_iter().filter(|x| x.1).map(|x| x.0).collect(),
        reports,
        answers: 1.0 - rebuts(office),
    }
}

/// The school's own Level III reports in the last four years.
fn own_reports(w: &World, at: Org, today: Date) -> usize {
    w.infractions
        .leads
        .iter()
        .filter(|l| l.channel == Channel::Office && l.to_body() && l.day.days_to(today) <= 4 * 365)
        .filter(|l| {
            let a = &w.infractions.acts[l.act as usize];
            a.at == at && super::office::level_three(a)
        })
        .count()
}

/// Whether a coach is still on the program's staff.
fn on_staff(w: &World, c: usize, j: usize) -> bool {
    w.coaches.get(c).and_then(|co| co.job).is_some_and(|jb| jb.employer == Employer::College(j))
}

/// The decision: level, the charges beyond the acts, the factors and the
/// class, then the penalties, each landing where it lands.
fn decide(w: &mut World, c: u32) {
    let today = w.today;
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return };
    // A case you contested: the committee weighs the proof again (lane IF6).
    if !super::yours::reweigh(w, c) {
        closed(w, c);
        super::yours::cleared(w, c);
        return;
    }
    // A break its body stopped charging after the notice is dropped too
    // (the NCAA's NIL recruiting cases at the February 2024 injunction).
    let acts = drop_stopped(w, c);
    if acts.is_empty() {
        closed(w, c);
        return;
    }
    let school = School::today(w, c, j);
    let v = verdict(w, c, j, &acts, &school);
    let penalties = penalties(w, c, j, &v);
    let penalties = suspension::joined(w, c, penalties);
    {
        let s = steps_mut(w, c);
        s.stage = Stage::Decided;
        s.next = today;
        s.grade = Some(v.grade);
        s.class = v.class_named.then_some(v.class);
        s.factors = v.factors;
        s.charges = v.charges;
        s.probation = penalties.iter().find_map(|p| match p {
            Penalty::Probation { until } => Some(*until),
            _ => None,
        });
    }
    let case = &mut w.infractions.cases[c as usize];
    case.decided = Some(today);
    case.ruled = true;
    case.penalties = penalties;
    let words = ruling(w, c);
    w.infractions.cases[c as usize].ruling = words;
    close_out(w, c);
    decision_news(w, c, j);
    // Your job, your boss, the donors, the sideline (lane IF6).
    super::yours::decided(w, c);
    super::heard::ruled(w, c);
}

/// What the committee finds in a case.
struct Verdict {
    /// Each act's weight.
    levels: Vec<(u32, Weight)>,
    grade: Grade,
    level_one: bool,
    class: Class,
    /// Whether the process of the day names a class (from August 2013).
    class_named: bool,
    factors: Vec<Factor>,
    charges: Vec<R>,
    /// The head coach charged with head coach responsibility.
    hc_charged: Option<usize>,
    /// Exemplary cooperation.
    exemplary: bool,
    repeat: bool,
    /// Lack of institutional control or a cover-up: what a postseason ban
    /// needs.
    worst: bool,
    /// The men who played while ineligible, and their seasons.
    played: Vec<(u32, Vec<i32>)>,
}

/// What the school itself brings to a ruling.
struct School {
    /// It may charge a head coach for his staff: always today, and on a
    /// review only when the ruling did.
    head: bool,
    /// He showed that he promoted compliance and watched.
    rebutted: bool,
    /// A compliance office weaker than the typical one.
    weak: bool,
    /// A working system to monitor.
    monitors: bool,
    self_report: bool,
    /// A history of reporting its own slips.
    slips: bool,
    /// Whether the coaches in it are gone, when the ruling's own day said
    /// so; read from the staff otherwise.
    let_go: Option<bool>,
}

impl School {
    /// The school as it stands today.
    fn today(w: &World, c: u32, j: usize) -> School {
        let office = super::office::score(w, Who::Prog(j));
        School {
            head: true,
            rebutted: key_uniform(seed(w, 0x10), c as u64) < rebuts(office),
            weak: office < COOPERATES,
            monitors: office >= MONITORS,
            self_report: w.infractions.cases[c as usize].channel == Channel::Office,
            slips: own_reports(w, Org::Program(j), w.today) >= HISTORY,
            let_go: None,
        }
    }
}

/// The willful Level I and II breaks in a case by a head coach's staff,
/// which he answers for (Bylaw 11.1.1.1).
fn staff_broke(w: &World, levels: &[(u32, Weight)]) -> Vec<u32> {
    levels
        .iter()
        .filter(|(k, wt)| {
            let a = &w.infractions.acts[*k as usize];
            let staff = match super::coach_of(w, a.by) {
                Some(x) => Some(x) != a.head,
                None => matches!(a.by, Party::Aide(..)),
            };
            *wt != Weight::Minor && a.willful && staff
        })
        .map(|x| x.0)
        .collect()
}

/// The head coach a charge of head coach responsibility names: the man over
/// the breaks, wherever he is now (Chip Kelly after Oregon in 2013, Harbaugh
/// after Michigan in 2024), never whoever holds the job at the hearing. The
/// one who did it or knew comes first (what he knew is no other man's
/// charge), else the head coach of his staff's latest break.
fn head_over(w: &World, acts: &[u32], staff_broke: &[u32]) -> Option<usize> {
    let latest = |v: &mut dyn Iterator<Item = u32>| {
        v.filter_map(|k| {
            let a = &w.infractions.acts[k as usize];
            Some((a.date, k, a.head?))
        })
        .max()
        .map(|x| x.2)
    };
    let knew = |k: &u32| head_part(w, &w.infractions.acts[*k as usize]);
    latest(&mut acts.iter().copied().filter(knew)).or_else(|| latest(&mut staff_broke.iter().copied()))
}

/// The head coach a decided case charged with head coach responsibility.
pub(crate) fn charged_head(w: &World, c: u32) -> Option<usize> {
    let x = &w.infractions.cases[c as usize];
    if !x.steps.as_ref()?.charges.contains(&R::HeadCoachResponsibility) {
        return None;
    }
    let levels: Vec<(u32, Weight)> = x.acts.iter().map(|&k| (k, level(w, k, &x.acts))).collect();
    head_over(w, &x.acts, &staff_broke(w, &levels))
}

/// The level, the charges beyond the acts, the factors and the class of a
/// case over these acts, by today's process.
fn verdict(w: &World, c: u32, j: usize, acts: &[u32], school: &School) -> Verdict {
    let today = w.today;
    let process = book::process(today);
    let levels: Vec<(u32, Weight)> = acts.iter().map(|&k| (k, level(w, k, acts))).collect();
    let serious = levels.iter().filter(|x| x.1 == Weight::Serious).count();
    let middle = levels.iter().filter(|x| x.1 == Weight::Middle).count();
    let mut charges = Vec::new();
    // Head coach responsibility (Bylaw 11.1.1.1, from 2013): presumed for his
    // staff's Level I and II breaks unless he shows he promoted compliance
    // and watched; a stronger office makes that case, and a head coach who
    // knew can't.
    let staff_broke = staff_broke(w, &levels);
    let knew = acts.iter().any(|&k| head_part(w, &w.infractions.acts[k as usize]));
    let hc = head_over(w, acts, &staff_broke);
    let mut hc_charged = None;
    if process.levels && school.head && hc.is_some() && (!staff_broke.is_empty() || knew) && (knew || !school.rebutted)
    {
        charges.push(R::HeadCoachResponsibility);
        hc_charged = hc;
    }
    // Failure to monitor: several Level II breaks by the staff and an office
    // weaker than the typical one.
    if middle >= 2 && school.weak {
        charges.push(R::FailureToMonitor);
    }
    // Lack of institutional control: Level I or II breaks by three or more
    // people across two years or more, or a head coach's cover-up.
    let years: Vec<i32> = acts.iter().map(|&k| w.infractions.acts[k as usize].year).collect();
    let span = years.iter().max().unwrap_or(&0) - years.iter().min().unwrap_or(&0);
    let hc_cover = acts.iter().any(|&k| {
        let a = &w.infractions.acts[k as usize];
        a.covers.is_some() && a.head.is_some_and(|h| super::coach_of(w, a.by) == Some(h))
    });
    if (serious + middle >= 3 && doers(w, acts).len() >= 3 && span >= 2) || hc_cover {
        charges.push(R::InstitutionalControl);
    }
    let charge_weight = charges.iter().map(|&r| book::rule(r).weight).max();
    let top = levels.iter().map(|x| x.1).chain(charge_weight).max().unwrap_or(Weight::Minor);
    let grade = book::grade(Body::Ncaa, top, today);
    let level_one = top == Weight::Serious;
    // The factors.
    let prior = priors(w, j, c);
    let mut f = Vec::new();
    if repeats(&prior, today) {
        f.push(Factor::Repeat);
    }
    if serious >= 2 {
        f.push(Factor::MultipleLevelI);
    }
    if charges.contains(&R::InstitutionalControl) {
        f.push(Factor::LackOfControl);
    }
    if acts.iter().any(|&k| w.infractions.acts[k as usize].covers.is_some()) {
        f.push(Factor::CoverUp);
    }
    if acts.iter().any(|&k| {
        let a = &w.infractions.acts[k as usize];
        a.willful && (a.dollars >= DELIBERATE || a.goes_on || a.through.is_some())
    }) {
        f.push(Factor::Deliberate);
    }
    if knew {
        f.push(Factor::HeadCoach);
    }
    let played = ineligible_men(w, j, acts);
    if !played.is_empty() {
        f.push(Factor::IneligiblePlay);
    }
    if levels
        .iter()
        .any(|(k, wt)| *wt != Weight::Minor && super::coach_of(w, w.infractions.acts[*k as usize].by).is_some())
    {
        f.push(Factor::Authority);
    }
    if middle >= 3 {
        f.push(Factor::ManyLevelII);
    }
    if school.self_report {
        f.push(Factor::SelfReport);
    }
    let coaches_gone =
        levels.iter().filter(|x| x.1 != Weight::Minor).all(|(k, _)| match w.infractions.acts[*k as usize].by {
            p @ (Party::Coach(_) | Party::You) => {
                super::coach_of(w, p).is_none_or(|x| school.let_go.unwrap_or_else(|| !on_staff(w, x, j)))
            }
            Party::Booster(_) | Party::Donor(_) | Party::Collective(_) => true,
            _ => false,
        });
    if coaches_gone {
        f.push(Factor::Corrective);
    }
    let covered = f.contains(&Factor::CoverUp);
    let exemplary = !covered && (school.self_report || !school.weak);
    if exemplary {
        f.push(Factor::Cooperation);
    }
    if school.slips {
        f.push(Factor::LevelThreeHistory);
    }
    if school.monitors {
        f.push(Factor::Monitoring);
    }
    if clean(&prior, today) {
        f.push(Factor::NoPrior);
    }
    if acts.iter().all(|&k| !w.infractions.acts[k as usize].willful) {
        f.push(Factor::Inadvertent);
    }
    let agg = f.iter().filter(|x| x.aggravating()).count() as i32;
    let mit = f.len() as i32 - agg;
    let class = if mit - agg >= 2 {
        Class::Mitigated
    } else if mit - agg <= -1 {
        Class::Aggravated
    } else {
        Class::Standard
    };
    let repeat = f.contains(&Factor::Repeat);
    let worst = f.contains(&Factor::LackOfControl) || f.contains(&Factor::CoverUp);
    Verdict {
        levels,
        grade,
        level_one,
        class,
        class_named: process.classes,
        factors: f,
        charges,
        hc_charged,
        exemplary,
        repeat,
        worst,
        played,
    }
}

/// The men who played while ineligible: a player who took money or
/// benefits, bet or played uncertified, and still played for the program
/// after it (the stat book's seasons there). His id and the seasons.
fn ineligible_men(w: &World, j: usize, acts: &[u32]) -> Vec<(u32, Vec<i32>)> {
    let mut v: Vec<(u32, Vec<i32>)> = Vec::new();
    for &k in acts {
        let a = &w.infractions.acts[k as usize];
        let id = match (a.rule, a.by, a.other) {
            (
                R::RecruitInducement | R::NilInducement | R::AgentBenefits | R::UnclearedDeal,
                _,
                Some(Party::Player(id)),
            ) => id,
            (R::ExtraBenefit | R::Betting | R::AgentBenefits, Party::Player(id), _) => id,
            (R::ExtraBenefit, _, Some(Party::Player(id))) => id,
            _ => continue,
        };
        let seasons: Vec<i32> = w
            .stats
            .career(id)
            .iter()
            .filter(|r| r.program as usize == j && r.games > 0 && r.year as i32 >= a.year)
            .map(|r| r.year as i32)
            .collect();
        if !seasons.is_empty() && !v.iter().any(|x| x.0 == id) {
            v.push((id, seasons));
        }
    }
    v
}

/// A uniform keyed to the case and a part of it, placed in a range.
fn pick(w: &World, c: u32, salt: u64, (lo, hi): (f64, f64)) -> f64 {
    lo + (hi - lo) * key_uniform(seed(w, 0x20 ^ salt), c as u64)
}

/// The first season not yet played: this one before its games start,
/// else the next.
pub(super) fn next_season(w: &World) -> i32 {
    let s = w.dates.season;
    if w.today < Date::ymd(s, 8, 25) { s } else { s + 1 }
}

/// The first postseason still to come.
pub(super) fn next_postseason(w: &World) -> i32 {
    let s = w.dates.season;
    if w.today < Date::ymd(s, 12, 1) { s } else { s + 1 }
}

/// The penalties, by the guidelines' ranges, each landing in its system.
fn penalties(w: &mut World, c: u32, j: usize, found: &Verdict) -> Vec<Penalty> {
    let &Verdict { level_one, class, exemplary, repeat, worst, hc_charged, ref levels, ref played, .. } = found;
    let today = w.today;
    let year = w.year;
    let process = book::process(today);
    let r = range(level_one, class);
    let mut v = Vec::new();
    let budget = crate::world::folk::backchannel::football_budget(w, j);
    let books =
        w.finance.college.get(j).map(|d| (d.budget.l[fin::POSTSEASON] as f64, d.budget.l[fin::SCHOLARSHIPS] as f64));
    let (post_money, sch_money) = books.unwrap_or((0.0, 0.0));
    let mut fines = 0.0;
    // Probation.
    let years = pick(w, c, 0x1, r.probation).round().max(1.0);
    let until = today.add((years * 365.25) as i32);
    v.push(Penalty::Probation { until });
    // The fine.
    let (base, times) = fine_base(today, level_one);
    let share = (pick(w, c, 0x2, r.fine) * times).min(0.1);
    let fine = if base > 0.0 { base + share * budget } else { 0.0 };
    if fine > 0.0 {
        v.push(Penalty::Fine { dollars: fine, who: None });
        fines += fine;
    }
    // Scholarships: cut over the probation's seasons, or since July 2025 a
    // fine of their cost.
    let sch = pick(w, c, 0x3, r.scholarships);
    if sch > 0.005 {
        if process.house_conversions {
            let d = sch * sch_money;
            if d > 0.0 {
                v.push(Penalty::Fine { dollars: d, who: None });
                fines += d;
            }
        } else {
            let season = next_season(w);
            let prog = &w.programs[j];
            let limit = crate::world::ncaa::roster_limits(prog, season).0 + prog.era.cut_in(season) as usize;
            let total = (sch * limit as f64).round() as u32;
            if total > 0 {
                let seasons = (years as u32).clamp(1, 5);
                let a_season = total.div_ceil(seasons);
                let last = season + seasons as i32 - 1;
                let era = &mut w.programs[j].era;
                if era.cut_until >= season {
                    era.cut = era.cut.max(a_season);
                } else {
                    era.cut = a_season;
                }
                era.cut_until = era.cut_until.max(last);
                v.push(Penalty::Scholarships { total, a_season, until: last });
            }
        }
    }
    // The postseason: the committee keeps a ban for the worst Level I cases,
    // a program that lost control of its football (lack of institutional
    // control, USC 2010 and Ole Miss 2017) or hid it (Ohio State 2011), and
    // even then exemplary cooperation lifts it from August 2024 unless the
    // case is aggravated or a repeat. Without either it bans none, however
    // aggravated: Tennessee 2023 and Michigan 2025 (both I-Aggravated) kept
    // their postseasons, and the annual reports count one ban in 15 Level I
    // decisions in 2023-25. Since July 2025 a fine of the lost money.
    let ban_years = if level_one && worst {
        let may = class == Class::Aggravated || repeat || !(exemplary && process.cooperation_lifts_ban);
        if may { pick(w, c, 0x4, r.postseason).round() as u32 } else { 0 }
    } else {
        0
    };
    if ban_years > 0 {
        if process.house_conversions {
            let floor = match w.programs[j].division {
                Division::FBS => 1_000_000.0,
                _ => 100_000.0,
            };
            let d = ban_years as f64 * post_money.max(floor);
            v.push(Penalty::Fine { dollars: d, who: None });
            fines += d;
        } else {
            let first = next_postseason(w);
            let until = first + ban_years as i32 - 1;
            let era = &mut w.programs[j].era;
            era.ban_until = era.ban_until.max(until);
            v.push(Penalty::Postseason { years: ban_years, until });
        }
    }
    // Recruiting: official visits cut against the last year's, and weeks
    // without recruiting calls.
    let cut = pick(w, c, 0x5, r.visits);
    if cut >= 0.01 {
        let hosted = officials_since(w, &[(j, today.add(-365))])[0];
        let cap = ((1.0 - cut) * hosted as f64).floor() as u32;
        v.push(Penalty::Visits { cut: cut as f32, cap, from: today, until: today.add(365) });
    }
    let weeks = pick(w, c, 0x6, r.calls).round() as i32;
    if weeks > 0 {
        v.push(Penalty::Calls { from: today, until: today.add(7 * weeks) });
    }
    // Show-cause orders: each coach who broke a Level I or II rule on
    // purpose, by his own part (a Level I break of his own is aggravated
    // for him), and a head coach who hid it.
    let acts: Vec<u32> = levels.iter().map(|x| x.0).collect();
    let mut named: Vec<(usize, f64)> = Vec::new();
    for &(k, wt) in levels {
        let a = &w.infractions.acts[k as usize];
        let man = match super::coach_of(w, a.by) {
            Some(x) if a.willful && wt != Weight::Minor => x,
            _ => continue,
        };
        let own = if wt == Weight::Serious { range(true, Class::Aggravated).show_cause } else { r.show_cause };
        let y = pick(w, c, 0x7 ^ (man as u64) << 8, own).round();
        if y >= 1.0 && !named.iter().any(|n| n.0 == man) {
            named.push((man, y));
        }
    }
    for (man, y) in named {
        let years = y as u32;
        let until = year + years as i32;
        let head = w.programs[j].head_coach == Some(man);
        let co = &mut w.coaches[man];
        co.show_cause = Some(co.show_cause.map_or(until, |x| x.max(until)));
        crate::world::staff::nudge_standing(w, man, -(years as f64).min(5.0));
        v.push(Penalty::ShowCause { coach: man, years, until, head });
        let_go(w, man, j);
    }
    // The charged head coach's suspension: his own, sat wherever he is a
    // college head coach that season (`Penalty::Suspension`).
    if let Some(h) = hc_charged {
        let games = (pick(w, c, 0x8, r.suspension) * SEASON_GAMES).round().clamp(1.0, SEASON_GAMES) as u8;
        v.push(suspension::ruled(w, j, h, games));
        crate::world::staff::nudge_standing(w, h, -0.5 * games as f64 / 6.0);
    }
    // Wins come off when ineligible men played.
    for (id, seasons) in played {
        for &s in seasons {
            let games = w
                .stats
                .career(*id)
                .iter()
                .filter(|r| r.year as i32 == s && r.program as usize == j)
                .map(|r| r.games as u32)
                .sum::<u32>();
            if let Some(ps) = w.programs[j].seasons.iter_mut().find(|x| x.year == s) {
                let team = (ps.wins + ps.losses).max(1);
                let left = ps.wins.saturating_sub(ps.vacated);
                let wins = ((ps.wins as f64 * (games as f64 / team as f64).min(1.0)).round() as u32).min(left);
                if wins > 0 {
                    ps.vacated += wins;
                    v.push(Penalty::Vacated { season: s, wins });
                }
            }
        }
    }
    // The men still at the program sit out and repay.
    v.extend(sit_out(w, j, levels));
    // A booster or collective in it is cut off.
    if acts.iter().any(|&k| {
        matches!(w.infractions.acts[k as usize].by, Party::Booster(_) | Party::Donor(_) | Party::Collective(_))
    }) {
        v.push(Penalty::Disassociation);
    }
    if fines > 0.0
        && let Some(d) = w.finance.college.get_mut(j)
    {
        d.now.l[fin::OTHER_COSTS] += fines as f32;
    }
    v
}

use crate::world::finance::college as fin;

/// The men a case's acts name who are still at the program sit out and
/// repay.
fn sit_out(w: &mut World, j: usize, levels: &[(u32, Weight)]) -> Vec<Penalty> {
    let mut v = Vec::new();
    for &(k, _) in levels {
        if let Some((id, games)) = player_sits(w, k)
            && let Some(i) = crate::world::folk::person(w, id)
            && w.people[i].stage == Life::College
            && w.people[i].college == Some(j)
        {
            let through = sit_through(w, j, games);
            crate::world::folk::rules::ai_sit(w, id, through, Team::College(j));
            w.people[i].note(format!(
                "The NCAA ruled him ineligible for {} over {}.",
                counted(games as u32, "game"),
                crate::text::lower(book::rule(w.infractions.acts[k as usize].rule).name)
            ));
            v.push(Penalty::Ineligible { player: id, games, through });
        }
    }
    v
}

/// A man's games out under the reinstatement guidelines (proposed, not
/// confirmed): a bet on college games 30% of a season; money or benefits
/// by the sum (to $700 10%, to $2,000 20%, to $5,000 30%, more 50%; a
/// recruit's family paid $20,000 or more a whole season).
pub(crate) fn player_sits(w: &World, k: u32) -> Option<(u32, u8)> {
    let a = &w.infractions.acts[k as usize];
    let (id, share) = match (a.rule, a.by, a.other) {
        (R::Betting, Party::Player(id), _) => (id, 0.3),
        (R::RecruitInducement, _, Some(Party::Player(id))) if a.dollars >= 20_000.0 => (id, 1.0),
        (
            R::RecruitInducement | R::NilInducement | R::AgentBenefits | R::UnclearedDeal | R::ExtraBenefit,
            _,
            Some(Party::Player(id)),
        )
        | (R::ExtraBenefit | R::AgentBenefits, Party::Player(id), _) => {
            let d = a.dollars;
            let s = if d < 200.0 {
                0.0
            } else if d < 700.0 {
                0.1
            } else if d < 2_000.0 {
                0.2
            } else if d < 5_000.0 {
                0.3
            } else {
                0.5
            };
            (id, s)
        }
        _ => return None,
    };
    let games = (share * SEASON_GAMES).round() as u8;
    (games > 0).then_some((id, games))
}

/// The day of a man's last game out: his team's next `games`, on the
/// schedule or a guess at next season's (an open week isn't one).
pub(crate) fn sit_through(w: &World, j: usize, games: u8) -> Date {
    crate::world::folk::rules::after_games(w, Team::College(j), games)
}

/// Official visitors each program in `since` hosted since its own day: one
/// walk of everyone however many programs are asked about, and none when
/// nobody is.
fn officials_since(w: &World, since: &[(usize, Date)]) -> Vec<u32> {
    let mut n = vec![0; since.len()];
    if since.is_empty() {
        return n;
    }
    // Which programs are asked about, so a visit anywhere else costs one look.
    let mut asked = vec![false; w.programs.len()];
    for &(j, _) in since {
        if let Some(a) = asked.get_mut(j) {
            *a = true;
        }
    }
    for (_, p) in w.people_where(|r| r.has(Row::VISITS)) {
        for v in &p.cal.visits {
            if v.2 == crate::world::Visit::Official && asked.get(v.0) == Some(&true) {
                for (k, _) in since.iter().enumerate().filter(|(_, s)| s.0 == v.0 && v.1 >= s.1) {
                    n[k] += 1;
                }
            }
        }
    }
    n
}

/// A show-caused man's college job ends: now in the offseason (his school
/// lets him go and searches), at the NCAA's December step in season
/// (`sweep`).
fn let_go(w: &mut World, man: usize, j: usize) {
    let y = &w.dates;
    let in_season = w.today >= y.fall_camp && w.today < y.fbs_regular_end;
    if in_season || !on_staff(w, man, j) {
        return;
    }
    leave(w, man);
}

const WHY: &str = "left under an NCAA show-cause order";

fn leave(w: &mut World, man: usize) {
    let Some(job) = w.coaches[man].job else { return };
    if !matches!(job.employer, Employer::College(_)) || crate::world::front_office::market::spared(w, man, WHY) {
        return;
    }
    crate::world::staff::leave(w, man, WHY);
    let prestige = crate::world::staff::employer_prestige(w, job.employer);
    crate::world::staff::schedule_search(
        w,
        crate::world::staff::Opening { employer: job.employer, role: job.role, prestige },
    );
}

/// At the NCAA's December step: every college coach under a show-cause
/// order still in a college job leaves (the carousel fills his seat).
pub(crate) fn sweep(w: &mut World) {
    let year = w.year;
    let under: Vec<usize> = (0..w.coaches.len())
        .filter(|&c| {
            let co = &w.coaches[c];
            co.show_cause.is_some_and(|u| u >= year)
                && co.job.is_some_and(|j| matches!(j.employer, Employer::College(_)))
        })
        .collect();
    for c in under {
        if !crate::world::front_office::market::spared(w, c, WHY) {
            crate::world::staff::leave(w, c, WHY);
        }
    }
    // Your athletic director's firing for cause that waited for the
    // season's end (lane IF6).
    super::yours::sweep(w);
}

// --- Level III ---------------------------------------------------------------------------

/// A Level III letter (the August 2026 standard penalties, sized as
/// proposed): a fine for a man played before he was certified ($500 a
/// contest and a man, to $5,000), $500 for a contact a third of the time
/// (a signed prospect's), and now and then a game for the coach who did it.
fn letter(w: &mut World, c: u32) {
    let acts = keep_proven(w, c);
    if acts.is_empty() {
        closed(w, c);
        return;
    }
    let today = w.today;
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return };
    let mut v = Vec::new();
    let mut fine = 0.0;
    for &k in &acts {
        let a = &w.infractions.acts[k as usize];
        let u = key_uniform(seed(w, 0x30), k as u64);
        match a.rule {
            R::IneligiblePlayer => fine += 1_000.0 + (4_000.0 * u).round(),
            R::ImpermissibleContact if u < 1.0 / 3.0 => fine += 500.0,
            _ => {}
        }
        if key_uniform(seed(w, 0x31), k as u64) < L3_SUSPENSION
            && let Some(h) = w.programs[j].head_coach
            && a.head == Some(h)
            && a.by == Party::Coach(h)
        {
            v.push(suspension::ruled(w, j, h, 1));
        }
    }
    if fine > 0.0 {
        v.push(Penalty::Fine { dollars: fine, who: None });
        if let Some(d) = w.finance.college.get_mut(j) {
            d.now.l[fin::OTHER_COSTS] += fine as f32;
        }
    }
    // A player's own break: the reinstatement staff holds him out.
    let own: Vec<(u32, Weight)> = acts
        .iter()
        .filter(|&&k| super::office::reinstatement(&w.infractions.acts[k as usize]))
        .map(|&k| (k, Weight::Minor))
        .collect();
    v.extend(sit_out(w, j, &own));
    {
        let s = steps_mut(w, c);
        s.stage = Stage::Decided;
        s.next = today;
        s.grade = Some(book::grade(Body::Ncaa, Weight::Minor, today));
    }
    let v = suspension::joined(w, c, v);
    let case = &mut w.infractions.cases[c as usize];
    case.decided = Some(today);
    case.ruled = true;
    case.penalties = v;
    case.ruling = "A letter from the NCAA's staff and the conference.".into();
    close_out(w, c);
    super::heard::ruled(w, c);
}

// --- The Commission's desk --------------------------------------------------------------

/// The Commission's look ends: closed when it can prove nothing, else its
/// finding. At your program you answer it first (`commission_seat`);
/// elsewhere the school accepts it and the ruling comes that day.
fn commission_finds(w: &mut World, c: u32) {
    let mine = super::yours::interviews(w, c);
    let mut acts = keep_proven(w, c);
    if mine {
        acts = super::yours::after_proof(w, c, acts);
    }
    if acts.is_empty() {
        closed(w, c);
        return;
    }
    let today = w.today;
    if !mine {
        if suspension::holds_out(w, c, &acts) {
            return;
        }
        // A school with something to lose and a finding on thin proof takes
        // it to the arbiter; the rest accept it.
        if contests(w, c) {
            let s = steps_mut(w, c);
            s.stage = Stage::Resolution;
            s.path = Some(Path::Arbiter);
            s.notice = Some(today);
            s.next = today.add(super::refused::ARBITER_DAYS);
            return;
        }
        return commission_rules(w, c);
    }
    let s = steps_mut(w, c);
    s.stage = Stage::Allegations;
    s.notice = Some(today);
    s.next = today.add(super::commission_seat::ANSWER_DAYS);
    super::commission_seat::found(w, c, today);
    super::heard::noticed(w, c);
}

/// How readily a school contests a finding with no proof at all behind it
/// (proposed, not confirmed).
const CONTESTS: f64 = 0.8;

/// Whether a school that isn't yours takes a finding to the arbiter: only
/// one that costs more than a warning letter, and the thinner its weakest
/// proof the likelier.
fn contests(w: &World, c: u32) -> bool {
    if commission_would(w, c) == Commission::Warns {
        return false;
    }
    let weakest = w.infractions.cases[c as usize].acts.iter().map(|&k| sure(w, k)).fold(1.0, f64::min);
    let thin = (1.0 - weakest / super::yours::CONTEST_HOLDS).max(0.0);
    key_uniform(seed(w, 0x41), c as u64) < CONTESTS * thin
}

/// The neutral arbiter decides: what he finds thin falls, and what is left
/// is ruled on.
fn arbiter(w: &mut World, c: u32) {
    if !super::yours::reweigh(w, c) {
        closed(w, c);
        super::yours::cleared(w, c);
        return;
    }
    commission_rules(w, c);
}

/// What the Commission does to a school over a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Commission {
    Warns,
    Refers,
    Fines,
    Bans,
}

/// What it would do today: until its participation agreement takes effect,
/// a first finding at a school in two years is a warning letter and a repeat
/// or cap evasion goes to the NCAA; after, it fines the school itself and
/// bans the worst from the postseason. A repeat over a deal the school did
/// right by twice over (`commission_seat::eased`) stays at the lighter one.
pub(crate) fn commission_would(w: &World, c: u32) -> Commission {
    let x = &w.infractions.cases[c as usize];
    let acts = || x.acts.iter().map(|&k| &w.infractions.acts[k as usize]);
    let evasion = acts().any(|a| a.rule == R::CapEvasion);
    let earlier = w.infractions.cases.iter().enumerate().any(|(n, o)| {
        n as u32 != c
            && o.at == x.at
            && o.forum == Forum::Rules(Body::Commission)
            && o.ruled
            && !o.set_aside()
            && o.decided.is_some_and(|d| d.days_to(w.today) <= COMMISSION_REPEAT_DAYS)
    });
    let repeat = earlier && super::commission_seat::eased(w, c).len() < COMMISSION_FORGIVES;
    let binds = super::passed(w, Pending::CommissionAgreement, w.today);
    let dollars: f64 = acts().map(|a| a.dollars).sum();
    match binds {
        true if repeat || evasion && dollars >= COMMISSION_BAN => Commission::Bans,
        true => Commission::Fines,
        false if repeat || evasion => Commission::Refers,
        false => Commission::Warns,
    }
}

/// The Commission rules. What it proved holds the player out (a fifth of a
/// season, proposed) unless he gave the money back, and the school gets what
/// `commission_would` says. At your program a lie, a refusal or a story got
/// straight goes to the NCAA beside it.
fn commission_rules(w: &mut World, c: u32) {
    let acts = w.infractions.cases[c as usize].acts.clone();
    let today = w.today;
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return };
    let mut v = Vec::new();
    for &k in &acts {
        let a = &w.infractions.acts[k as usize];
        if let Some(Party::Player(id)) = a.other
            && let Some(i) = crate::world::folk::person(w, id)
            && w.people[i].stage == Life::College
            && w.people[i].college == Some(j)
        {
            let games = super::commission_seat::owes(w, c, id, (0.2 * SEASON_GAMES).round() as u8);
            if games == 0 || v.iter().any(|p| matches!(p, Penalty::Ineligible { player, .. } if *player == id)) {
                continue;
            }
            let through = sit_through(w, j, games);
            crate::world::folk::rules::ai_sit(w, id, through, Team::College(j));
            w.people[i].note(
                "The College Sports Commission found he was paid outside NIL Go: he sits until it's repaid."
                    .to_string(),
            );
            v.push(Penalty::Ineligible { player: id, games, through });
        }
    }
    let dollars: f64 = acts.iter().map(|&k| w.infractions.acts[k as usize].dollars).sum();
    let evasion = acts.iter().any(|&k| w.infractions.acts[k as usize].rule == R::CapEvasion);
    let would = commission_would(w, c);
    let eased = super::commission_seat::eased(w, c);
    // How someone met its questions is the NCAA's to rule on.
    let conduct: Vec<u32> =
        acts.iter().copied().filter(|&k| super::commission_seat::conduct(&w.infractions.acts[k as usize])).collect();
    let mut ruling;
    let mut refer = Vec::new();
    if matches!(would, Commission::Fines | Commission::Bans) {
        let fine = (COMMISSION_BASE + dollars * if evasion { 2.0 } else { 1.0 })
            * (1.0 - COMMISSION_EASES * eased.len() as f64);
        v.push(Penalty::Fine { dollars: fine, who: None });
        if let Some(d) = w.finance.college.get_mut(j) {
            d.now.l[fin::OTHER_COSTS] += fine as f32;
        }
        if would == Commission::Bans {
            let first = next_postseason(w);
            let era = &mut w.programs[j].era;
            era.ban_until = era.ban_until.max(first);
            v.push(Penalty::Postseason { years: 1, until: first });
        }
        ruling = "The College Sports Commission's ruling, binding under its participation agreement.".to_string();
    } else if would == Commission::Refers {
        v.push(Penalty::Referral);
        refer = acts.clone();
        ruling = "The College Sports Commission referred it to NCAA enforcement.".to_string();
    } else {
        v.push(Penalty::Warning);
        ruling = "A warning letter from the College Sports Commission.".to_string();
    }
    if refer.is_empty() && !conduct.is_empty() {
        v.push(Penalty::Referral);
        ruling.push_str(" How its questions were answered goes to NCAA enforcement.");
        refer = conduct;
    }
    if !eased.is_empty() && would != Commission::Refers {
        let why: Vec<String> = eased.iter().map(|f| f.words().to_string()).collect();
        ruling.push_str(&format!(" It counted {} for the school.", crate::world::folk::claims::words::list(&why)));
    }
    {
        let s = steps_mut(w, c);
        s.stage = Stage::Decided;
        s.next = today;
        s.grade = Some(Grade::Commission);
        s.factors = eased;
    }
    let v = suspension::joined(w, c, v);
    let case = &mut w.infractions.cases[c as usize];
    case.decided = Some(today);
    case.ruled = true;
    case.penalties = v;
    case.ruling = ruling;
    close_out(w, c);
    super::yours::decided(w, c);
    super::heard::ruled(w, c);
    if !refer.is_empty() {
        // The NCAA charges it: its notice comes with the referral's facts.
        let u = key_uniform(seed(w, 0x40), c as u64);
        let mut n = super::Case::new(w, Forum::Rules(Body::Ncaa), Org::Program(j), Channel::Enforcement);
        n.how = "the College Sports Commission referred it".into();
        n.yours = w.infractions.cases[c as usize].yours;
        let mut s = Steps::at(Stage::Allegations, months(today, allegation_months(u)));
        s.notice = Some(today);
        // What you and your men told the Commission goes with it.
        s.yours = super::yours::yours(w, c)
            .map(|y| Box::new(super::yours::Yours { path: None, interview: None, sat: None, ..y.clone() }));
        n.steps = Some(Box::new(s));
        let id = super::open(w, n, &refer);
        w.infractions.open.push(id);
        // At your program the path is yours to pick (lane IF6).
        super::yours::noticed(w, id);
        super::heard::noticed(w, id);
    }
}

// --- Words and news ------------------------------------------------------------------------

/// The ruling in plain words.
fn ruling(w: &World, c: u32) -> String {
    let case = &w.infractions.cases[c as usize];
    let Some(s) = case.steps.as_ref() else { return String::new() };
    let level = match (s.grade, s.class) {
        (Some(g), Some(k)) => format!("{}-{}", g.name(), k.words()),
        (Some(g), None) => g.name().to_string(),
        _ => String::new(),
    };
    let path = s.path.map_or(String::new(), |p| format!(" through {}", p.words()));
    let parts = penalty_words(w, case);
    format!("{level}{path}: {}.", parts.join(", "))
}

/// Each penalty in a few words.
pub fn penalty_words(w: &World, case: &super::Case) -> Vec<String> {
    let mut v: Vec<String> = case.penalties.iter().filter_map(|p| penalty_word(w, case, p)).collect();
    if v.is_empty() {
        v.push("a public reprimand".into());
    }
    v
}

/// One penalty in a few words, when it has any.
fn penalty_word(w: &World, case: &super::Case, p: &Penalty) -> Option<String> {
    Some(match p {
        Penalty::Probation { until } => {
            let years = case.decided.map_or(0, |d| ((d.days_to(*until) as f64) / 365.25).round() as i32);
            format!("{} of probation", counted(years as u32, "year"))
        }
        Penalty::Fine { dollars, .. } => format!("a {} fine", crate::world::front_office::dollars(*dollars)),
        Penalty::Scholarships { total, .. } => counted(*total, "scholarship"),
        Penalty::Postseason { years, .. } => {
            format!("{} without a postseason", counted(*years, "year"))
        }
        Penalty::Visits { cut, .. } => format!("official visits down {:.0}%", cut * 100.0),
        Penalty::Calls { from, until } => {
            format!("{} without recruiting calls", counted((from.days_to(*until) / 7) as u32, "week"))
        }
        Penalty::ShowCause { coach, years, .. } => {
            format!("a {}-year show-cause order for {}", years, w.coaches[*coach].name)
        }
        Penalty::Suspension { games, by, .. } => suspension::words(*games, *by),
        Penalty::Vacated { season, wins } => {
            format!("{} vacated from {season}", counted(*wins, "win"))
        }
        Penalty::Ineligible { games, .. } => {
            format!("a player out {}", counted(*games as u32, "game"))
        }
        Penalty::Disassociation => "the booster cut off".to_string(),
        _ => return None,
    })
}

/// What a file from before 23 December 2026 kept for a penalty whose count
/// was lost ("years of probation"), with today's words.
fn numberless(p: &Penalty, now: String) -> Option<(String, String)> {
    let one = match p {
        Penalty::Probation { .. } | Penalty::Postseason { .. } => "year",
        Penalty::Calls { .. } => "week",
        Penalty::Suspension { .. } | Penalty::Ineligible { .. } => "game",
        Penalty::Vacated { .. } => "win",
        _ => return None,
    };
    // The count is the word before the noun: "four years of probation".
    let at = now.find(&format!(" {one}"))?;
    let from = now[..at].rfind(' ').map_or(0, |k| k + 1);
    Some((format!("{}{}", &now[..from], &now[at + 1..]), now))
}

/// The rulings and stories a file kept without their numbers get them back,
/// from the penalties themselves: the case, the program's story, the news
/// and the letters on your desk.
pub(super) fn renumber(w: &mut World) {
    for c in 0..w.infractions.cases.len() {
        let x = &w.infractions.cases[c];
        let Org::Program(j) = x.at else { continue };
        if !x.ruled || !x.ruling.contains(": year of probation") && !x.ruling.contains(": years of probation") {
            continue;
        }
        let old = x.ruling.clone();
        let Some((head, rest)) = old.split_once(": ") else { continue };
        let mut parts: Vec<String> = rest.trim_end_matches('.').split(", ").map(str::to_string).collect();
        for p in &x.penalties {
            let Some((was, now)) = penalty_word(w, x, p).and_then(|now| numberless(p, now)) else { continue };
            if let Some(part) = parts.iter_mut().find(|t| **t == was) {
                *part = now;
            }
        }
        let new = format!("{head}: {}.", parts.join(", "));
        if new == old {
            continue;
        }
        w.infractions.cases[c].ruling = new.clone();
        for (_, line) in w.programs[j].story.iter_mut().filter(|x| x.1.contains(&old)) {
            *line = line.replace(&old, &new);
        }
        for n in w.news.iter_mut().filter(|n| n.program == Some(j) && n.text.contains(&old)) {
            n.text = n.text.replace(&old, &new);
        }
        for e in w.calendar.events.values_mut().flatten().chain(&mut w.calendar.history) {
            if e.text.contains(&old) {
                e.text = e.text.replace(&old, &new);
            }
        }
        let Some(career) = w.career.as_mut() else { continue };
        for line in career.desk.mails.iter_mut().flat_map(|m| &mut m.body) {
            if line.contains(&old) {
                *line = line.replace(&old, &new);
            }
        }
    }
}

/// A notice of allegations at an FBS program is news.
fn notice_news(w: &mut World, c: u32) {
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return };
    if w.programs[j].division != Division::FBS {
        return;
    }
    let name = w.program_name(j).to_string();
    let text = format!("{name} receives an NCAA notice of allegations.");
    w.calendar.post(Event::new(w.today, Level::College, Kind::News, Loudness::Small, text).program(j));
}

/// A decision at the FBS or FCS is news; a Level I one loud. It goes on the
/// program's story too.
fn decision_news(w: &mut World, c: u32, j: usize) {
    if !matches!(w.programs[j].division, Division::FBS | Division::FCS) {
        return;
    }
    let case = &w.infractions.cases[c as usize];
    let loud = case.steps.as_ref().is_some_and(|s| matches!(s.grade, Some(Grade::LevelI | Grade::Major)));
    let name = w.program_name(j).to_string();
    let what = case.rule(w).map_or("rules violations".to_string(), |r| crate::text::lower(book::rule(r).name));
    let text = format!("The NCAA penalizes {name} for {what}: {} It came out when {}.", case.ruling, case.how);
    let line = format!("NCAA penalties for {what}: {}", case.ruling);
    let year = w.year;
    w.programs[j].story.push((year, line));
    let e = Event::new(
        w.today,
        Level::College,
        Kind::News,
        if loud { Loudness::Big } else { Loudness::Small },
        text.clone(),
    );
    w.calendar.post(e.program(j));
    if w.recording {
        w.news.push(
            crate::world::news::NewsItem {
                date: None,
                at: None,
                year,
                kind: crate::world::news::NewsKind::NcaaPenalty,
                channel: crate::world::news::Channel::News,
                program: Some(j),
                text,
                refs: Vec::new(),
            }
            .link(crate::calendar::Link::Program(j as u32), &name),
        );
    }
}

// --- What the rest of the world reads -----------------------------------------------------

/// A program's probation's last day, if it is on probation.
pub fn on_probation(w: &World, j: usize) -> Option<Date> {
    let today = w.today;
    w.infractions
        .cases
        .iter()
        .filter(|c| c.at == Org::Program(j))
        .filter_map(|c| c.steps.as_ref().and_then(|s| s.probation))
        .filter(|&d| d >= today)
        .max()
}

/// The programs under a recruiting call ban today.
pub fn no_calls(w: &World, d: Date) -> Vec<bool> {
    let mut v = vec![false; w.programs.len()];
    for case in limited(w) {
        let Org::Program(j) = case.at else { continue };
        if case.penalties.iter().any(|p| matches!(p, Penalty::Calls { from, until } if *from <= d && d < *until))
            && let Some(x) = v.get_mut(j)
        {
            *x = true;
        }
    }
    v
}

/// The official visitors each program may still host today under a case's
/// cut: its cap less those hosted since the cut began.
pub fn visits_left(w: &World, d: Date) -> Vec<Option<u32>> {
    let mut v: Vec<Option<u32>> = vec![None; w.programs.len()];
    let (since, caps) = cuts(w, d, |j| j < w.programs.len());
    for ((&(j, _), cap), n) in since.iter().zip(caps).zip(officials_since(w, &since)) {
        let left = cap.saturating_sub(n);
        v[j] = Some(v[j].map_or(left, |x| x.min(left)));
    }
    v
}

thread_local! {
    /// The last count for one program, kept while nobody on the people list
    /// changes (`People::stamp`): a recruit's file asks about every Friday
    /// ahead of him, and the visitors hosted are the same for each.
    static HOSTED: std::cell::RefCell<Option<Hosted>> = const { std::cell::RefCell::new(None) };
}

/// The people list's stamp, the program with the day its cut began (one a
/// cut), and the visitors hosted since.
type Hosted = ((u64, u64), Vec<(usize, Date)>, Vec<u32>);

/// `visits_left` for one program: other programs' cuts are never counted.
pub fn visits_left_at(w: &World, j: usize, d: Date) -> Option<u32> {
    let (since, caps) = cuts(w, d, |k| k == j);
    if since.is_empty() {
        return None;
    }
    let stamp = w.people.stamp();
    let hosted = HOSTED.with(|h| {
        let mut h = h.borrow_mut();
        match &*h {
            Some((at, asked, n)) if *at == stamp && *asked == since => n.clone(),
            _ => {
                let n = officials_since(w, &since);
                *h = Some((stamp, since, n.clone()));
                n
            }
        }
    });
    caps.iter().zip(hosted).map(|(cap, n)| cap.saturating_sub(n)).min()
}

/// The visit cuts in force on `d` at the programs `at` takes: (program, the
/// day it began) and its cap, a row a cut.
fn cuts(w: &World, d: Date, at: impl Fn(usize) -> bool) -> (Vec<(usize, Date)>, Vec<u32>) {
    let mut rows = (Vec::new(), Vec::new());
    for case in limited(w) {
        let Org::Program(j) = case.at else { continue };
        for p in case.penalties.iter().filter(|_| at(j)) {
            if let Penalty::Visits { cap, from, until, .. } = *p
                && from <= d
                && d < until
            {
                rows.0.push((j, from));
                rows.1.push(cap);
            }
        }
    }
    rows
}

/// The cases with recruiting limits: decided ones whose penalties hold a
/// visit cut or a call ban.
fn limited(w: &World) -> impl Iterator<Item = &super::Case> {
    w.infractions
        .cases
        .iter()
        .filter(|c| c.penalties.iter().any(|p| matches!(p, Penalty::Visits { .. } | Penalty::Calls { .. })))
}

/// Whether a lead's act is at a program and the NCAA's or the
/// Commission's (the desks read these leads).
pub fn college_rule(a: &Act) -> bool {
    matches!(a.at, Org::Program(_)) && matches!(book::rule(a.rule).body, Body::Ncaa | Body::Commission)
}
