//! Your part (infractions lane IF6, `docs/design/infractions.md`, IN6):
//! what you do when a rule is broken at your college, and when the NCAA
//! comes. Every meeting here is one scene kind, `Kind::Compliance`, its
//! moment in `Scene.b`, played as a live talk with a key (the person across
//! as who they are, `persona::office`) and finished by its own picks.
//!
//! - **When you learn of a break** (`bring`): your director of compliance
//!   brings you what the office found (lane IF4's `Verdict::Yours`). You
//!   report it, report it and act on the man, handle it inside (let him go,
//!   sit him, cut the booster off) or sit on it. Handled inside or sat on,
//!   it is hidden again, you and your director know, and your yearly
//!   certification is its own act (`UnethicalConduct`, `Act::covers`), as
//!   an AI head coach's is; whoever knows can still tell. Not answered in a
//!   week, your director takes it to the athletic director, who reports it.
//! - **In the case** (lane IF5's steps at your program): the notice of
//!   inquiry, where you tell your staff how to meet the interviews; the
//!   investigator's interview with you; your men's interviews, each by his
//!   makeup, his part, his tie to the program and your word (`interviews`);
//!   lying about what investigators can prove is unethical conduct and refusing is
//!   failure to cooperate, each its own Level I act (`after_proof`); the
//!   path at the notice of allegations, agree or contest (`path`,
//!   `reweigh`).
//! - **After and your job** (`decided`): your athletic director, the donors
//!   and the press read the finding by your part in it; your boss decides
//!   whether a Level I or II finding is cause to let you go, and you can
//!   offer back part of your pay first; you name who coaches your games
//!   while you sit. A show-cause shuts college jobs for its years
//!   (`front_office::market::apply`), not high school or NFL ones. The
//!   case's recruiting limits hold for you as for anyone
//!   (`front_office::college::visit_rule`, `folk::reach::call_rule`).
//! - **Before** (`warning`): every pick that breaks a rule says which rule,
//!   who rules on it and how, and who would know.
//!
//! Before the College Sports Commission (from July 2025) the meetings are
//! `commission_seat`'s, with this file's interview and your job after.
//! At an NFL club they are `club_seat`'s (lane IF8), with your owner across.
//! At a high school the same meetings are `school_seat`'s (lane IF7), with
//! your principal across and your state association asking.
//!
//! Every size here is proposed, not confirmed.

use crate::same::Same;
use std::collections::HashSet;

use super::case::{self, Path, Stage};
use super::knowers::{self, Tie};
use super::{Act, Aide, Channel, Knower, Org, Part, Party, Penalty, Verdict, suspension};
use crate::calendar::infractions::{self as book, Body, Grade, RuleId as R};
use crate::calendar::{Date, Event, Kind as CalKind, Level, Loudness};
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::folk::Team;
use crate::world::folk::cast::{self, CastRef};
use crate::world::folk::claims::words::counted;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::knows::{Known, Source, Topic};
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::folk::persona::office::{self as office_talk, rules};
use crate::world::folk::persona::wants::Kind as WhoKind;
use crate::world::folk::scene::{self, Kind, Scene, Who};
use crate::world::season::key_uniform;

/// The moments of `Kind::Compliance` (`Scene.b`).
/// Your director brings you a break the office found (`Scene.a`: the lead).
pub const BRING: u64 = 1;
/// The NCAA opened an investigation: your word to the staff (`Scene.a`: the case).
pub const INQUIRY: u64 = 2;
/// The investigator interviews you (`Scene.a`: the case).
pub const INTERVIEW: u64 = 3;
/// The notice of allegations: agree or contest (`Scene.a`: the case).
pub const ALLEGATIONS: u64 = 4;
/// The decision: your athletic director on your job, and who coaches your
/// games while you sit (`Scene.a`: the case).
pub const DECISION: u64 = 5;

/// Your word to your staff before the interviews.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Word {
    /// Everyone cooperates fully and tells the truth.
    Cooperate,
    /// Get the story straight first: asking them to shade it, its own act.
    Straight,
}

/// What a man said to the investigators.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Said {
    Truth,
    Denied,
    Refused,
}

/// One man's interview: who, about which act, his part in it, whether he
/// was still on your staff or roster, and what he said.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Answer {
    pub who: Party,
    pub act: u32,
    pub part: Part,
    pub inside: bool,
    pub said: Said,
}

/// Your part in a case at your program, kept on its steps.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Yours {
    /// Your word to the staff (none: each man as he would).
    pub word: Option<Word>,
    /// The act your word to get the story straight is, when you gave it.
    pub straight: Option<u32>,
    /// The day the investigator sits down with you, and what you said
    /// (none when you never sat: the school's counsel had you answer).
    pub interview: Option<Date>,
    pub said: Option<Said>,
    /// The path you picked at the notice of allegations.
    pub path: Option<Path>,
    /// Your men's interviews, drawn when the investigation ends.
    pub men: Vec<Answer>,
    pub drawn: bool,
    /// You offered back part of your pay before your boss decided.
    pub gave_back: bool,
    /// Your athletic director let you go for cause: the day of the decision.
    /// In season it waits for the NCAA's December step (`sweep`).
    pub fired: Option<Date>,
    pub out: bool,
    /// At a high school (lane IF7): the day you held the boy out yourself,
    /// before the association ruled; at a college, the day you sat the man
    /// a Commission case is about (`commission_seat`).
    pub sat: Option<Date>,
    /// The players who gave back the money from a deal NIL Go never cleared.
    pub repaid: Vec<u32>,
    /// The day you took the job with the case already open (`arrive`; none:
    /// it opened under you), and whether your boss has raised it.
    pub inherited: Option<Date>,
    pub raised: bool,
}

// --- Sizes (proposed, not confirmed) ------------------------------------------------

/// When the investigator sits down with you: this share of the way through
/// the investigation, two weeks in at the soonest.
const INTERVIEW_AT: f64 = 0.4;
/// A man's lean to the truth in his interview, on the log-odds scale, by
/// his part in it: the man who did it least (he'd incriminate himself), a
/// man who only knew most.
fn truth_base(part: Part) -> f64 {
    match part {
        Part::Did => -0.9,
        Part::Gained => -0.4,
        Part::There => 0.2,
        Part::Knew => 0.4,
        Part::Rival => 1.0,
    }
}
/// The lean by his honesty (per tenth of the 1-20 scale from the middle),
/// and by his loyalty while he is still one of yours.
const HONEST: f64 = 0.6;
const LOYAL: f64 = 0.4;
/// A man who left on bad terms wants to talk; one who moved on is freer to.
const SOUR: f64 = 1.0;
const GONE: f64 = 0.4;
/// Your word to the men still on your staff and roster.
const COOPERATE: f64 = 0.8;
const STRAIGHT: f64 = -1.0;
/// A staff man still with you who won't tell the truth refuses to answer
/// instead of lying this share of the time.
const REFUSE: f64 = 0.06;
/// The Commission's investigator is back this many days after you refused,
/// once your school has to sit you until you answer.
const ASKS_AGAIN: i32 = 7;
/// How much each man's truthful answer firms up an act, by his part: a
/// confession nearly proves it, a man who heard of it adds a little.
fn told(part: Part) -> f64 {
    match part {
        Part::Did => 0.9,
        Part::Gained => 0.7,
        Part::There => 0.5,
        Part::Knew => 0.4,
        Part::Rival => 0.2,
    }
}
/// At a hearing the committee weighs the proof again: an act investigators
/// were less sure of than this can fall, the less sure the likelier.
pub(super) const CONTEST_HOLDS: f64 = 0.8;
/// The share of NCAA enforcement investigators who are women (proposed).
const INVESTIGATOR_WOMEN: f64 = 0.5;
/// Your boss's trust after a finding, by its level, times your part in it;
/// your own report counts for you.
const TRUST_LEVEL_I: f32 = 0.15;
const TRUST_LEVEL_II: f32 = 0.06;
/// The Commission's warning letter (its fine counts as a Level II, a closed
/// postseason as a Level I).
const TRUST_WARNING: f32 = 0.02;
const TRUST_REPORTED: f32 = 0.04;
/// Offering back a tenth of your pay for the rest of your deal (Tennessee
/// cut Bruce Pearl's pay by $1.5 million over five years in 2010; Indiana
/// held back Kelvin Sampson's raise in 2006): your boss's trust, and the
/// read of the finding as cause, times this.
const GIVE_BACK: f64 = 0.1;
const GAVE_TRUST: f32 = 0.05;
const GAVE_READ: f64 = 0.7;

/// The chance your athletic director lets you go for cause after a finding,
/// by your part and the level, before the athletic director's trust in you
/// and your record
/// (sized on real head coaches: Tressel 2011 and Pearl 2011 lied and were
/// out; Sampson 2008 was bought out; head coaches charged only for their
/// staff's breaks mostly kept their jobs, as Michigan kept Harbaugh through
/// his 2023 suspensions).
fn fire_base(p: &YourPart) -> f64 {
    let one = p.level_one;
    if p.lied {
        0.85
    } else if p.own {
        if one { 0.6 } else { 0.3 }
    } else if p.knew {
        if one { 0.45 } else { 0.2 }
    } else if p.charged {
        if one { 0.15 } else { 0.05 }
    } else {
        0.0
    }
}

/// The reason the world gives when your boss lets you go after a finding.
const FIRED: &str = "fired for cause";

// --- Keys ---------------------------------------------------------------------------

fn seed(w: &World, salt: u64) -> u64 {
    w.options.seed as u64 ^ 0x1F6_0000_0000 ^ salt
}

/// The investigator's key: a drawn person keyed by the case.
const INVESTIGATOR: u64 = 0x1A7E_0000_0000_0000;

/// The body asking about a college case, in the middle of a sentence.
pub fn asker(w: &World, c: u32) -> &'static str {
    if super::commission_seat::its(w, c) { "the College Sports Commission" } else { "the NCAA" }
}

/// The body an investigator across from you works for.
pub fn investigator_body(w: &World, who: Them) -> &'static str {
    match who {
        Them::Drawn(WhoKind::Compliance, k) => investigator_case(k).map_or("the NCAA", |c| asker(w, c)),
        _ => "the NCAA",
    }
}

/// The NCAA's or the Commission's investigator on a case, across from you in the interview.
pub fn investigator(c: u32) -> Them {
    Them::Drawn(WhoKind::Compliance, INVESTIGATOR | c as u64)
}

/// The case an investigator's key is for.
fn investigator_case(k: u64) -> Option<u32> {
    (k & 0xFFFF_0000_0000_0000 == INVESTIGATOR).then_some((k & 0xFFFF_FFFF) as u32)
}

/// An investigator's name and whether she is a woman, drawn from the case
/// (the year it opened fixes her age, so her name holds).
fn investigator_person(w: &World, c: u32) -> (String, bool) {
    let year = w.infractions.cases.get(c as usize).map_or(w.year, |x| x.year);
    let k = INVESTIGATOR | c as u64;
    let mut rng = crate::rng::Rng::new((k ^ k >> 32) as u32 ^ 0x1A7E);
    let eth = crate::world::pro::scouts::staff_ethnicity(&mut rng, year);
    let she = rng.chance(INVESTIGATOR_WOMEN);
    let born = year - rng.int(28, 55);
    (cast::person_name(eth, born, she, &mut rng), she)
}

/// Whether someone across the table is a case's investigator.
pub fn is_investigator(who: Them) -> bool {
    matches!(who, Them::Drawn(WhoKind::Compliance, k) if investigator_case(k).is_some())
}

/// An investigator's name, for the talks (`rules::name`).
pub fn investigator_name(w: &World, who: Them) -> Option<String> {
    let Them::Drawn(WhoKind::Compliance, k) = who else { return None };
    investigator_case(k).map(|c| investigator_person(w, c).0)
}

/// Whether an investigator is a woman (`rules::director_she`).
pub fn investigator_she(w: &World, who: Them) -> Option<bool> {
    let Them::Drawn(WhoKind::Compliance, k) = who else { return None };
    investigator_case(k).map(|c| investigator_person(w, c).1)
}

// --- Whose case -----------------------------------------------------------------------

fn your_coach(w: &World) -> Option<usize> {
    makeup::your_coach(w)
}

/// Whether you are under an NCAA show-cause order: no college hires you
/// or calls about a job while it runs; high school and the NFL are open.
pub fn barred(w: &World) -> bool {
    your_coach(w).is_some_and(|c| w.coaches[c].show_cause.is_some_and(|y| y >= w.year))
}

/// Whether a case runs with your part in it: the NCAA's or the College
/// Sports Commission's at your program, your association's at your high school (lane IF7) or the league office's
/// at your club (lane IF8), on the desks' steps while you are its head coach.
pub fn plays(w: &World, c: u32) -> bool {
    let Some(x) = w.infractions.cases.get(c as usize) else { return false };
    let (bodies, head) = match x.at {
        Org::Program(j) => (&[Body::Ncaa, Body::Commission][..], w.programs.get(j).and_then(|p| p.head_coach)),
        Org::School(h) => (&[Body::Association][..], w.high_schools.get(h).and_then(|s| s.coach)),
        Org::Club(t) => (&[Body::League][..], w.nfl.get(t).and_then(|x| x.head_coach)),
    };
    let ours = matches!(x.forum, super::Forum::Rules(b) if bodies.contains(&b));
    x.yours && ours && x.steps.is_some() && head.is_some() && head == your_coach(w)
}

/// Your part in a case, when it has one.
pub fn yours(w: &World, c: u32) -> Option<&Yours> {
    w.infractions.cases.get(c as usize)?.steps.as_ref()?.yours.as_deref()
}

pub(super) fn yours_mut(w: &mut World, c: u32) -> &mut Yours {
    let s = w.infractions.cases[c as usize].steps.as_mut().expect("a desk's case has steps");
    s.yours.get_or_insert_with(Default::default)
}

/// Your part once your men's interviews are in: what the proof reads.
pub(crate) fn heard(w: &World, c: u32) -> Option<&Yours> {
    yours(w, c).filter(|y| y.drawn)
}

/// Whether you did an act or knew of it: yours, or one your office brought
/// you.
pub fn you_knew(a: &Act) -> bool {
    a.by == Party::You || a.knew.iter().any(|x| x.who == Party::You)
}

/// Whether an act happened while you ran the place: yours, or under you as
/// its head coach (with no head coach on record, since you took the job).
pub(super) fn on_your_watch(w: &World, a: &Act) -> bool {
    a.by == Party::You
        || match a.head {
            Some(h) => Some(h) == your_coach(w),
            None => crate::world::folk::job::this_job(w, knowers::when(a)),
        }
}

/// Whether any act in a case did.
pub(crate) fn any_on_your_watch(w: &World, c: u32) -> bool {
    w.infractions.cases[c as usize].acts.iter().any(|&k| on_your_watch(w, &w.infractions.acts[k as usize]))
}

/// A line said of a case you inherited, with a space after it; empty for one
/// that opened under you.
pub(super) fn before_you(w: &World, c: u32) -> &'static str {
    if yours(w, c).is_some_and(|y| y.inherited.is_some()) {
        "It started before you took over, but the answer is yours now. "
    } else {
        ""
    }
}

/// The men a body's rules bind (the NCAA's Bylaw 10.1: staff and players;
/// the league's, a club's general manager too), whose lie is its own act.
fn bound(p: Party) -> bool {
    matches!(p, Party::Coach(_) | Party::Aide(..) | Party::Assistant(_) | Party::Player(_) | Party::Gm(_))
}

/// A staff man, who can refuse to answer.
fn staff(p: Party) -> bool {
    matches!(p, Party::Coach(_) | Party::Aide(..) | Party::Assistant(_))
}

// --- Words ------------------------------------------------------------------------------

/// Someone in an act, in a few words.
pub fn party_words(w: &World, p: Party) -> String {
    match p {
        Party::You => "You".into(),
        Party::Coach(c) => w.coaches.get(c).map_or_else(|| "A coach".into(), |x| x.name.clone()),
        Party::Player(id) => {
            crate::world::folk::person(w, id).map_or_else(|| "A player".into(), |i| w.people[i].name.clone())
        }
        Party::Booster(_) => "A booster".into(),
        Party::Donor(id) => w.capital.donor(id).map_or_else(|| "A donor".into(), |d| d.name.clone()),
        Party::Collective(_) => "The collective".into(),
        Party::Family(id) => crate::world::folk::person(w, id)
            .map_or_else(|| "A player's family".into(), |i| format!("{}'s family", w.people[i].name)),
        Party::Agent(a) => w.market.agents.get(a).map_or_else(|| "An agent".into(), |x| x.name.clone()),
        Party::Contact(super::Other::Agent(a)) => {
            w.market.agents.get(a).map_or_else(|| "An agent".into(), |x| x.name.clone())
        }
        Party::Contact(_) => "Someone at another school".into(),
        Party::Gm(_) => "The general manager".into(),
        Party::Assistant(who) => w.hs_assistant(who).map_or_else(|| "A former assistant".into(), |a| a.name.clone()),
        Party::Aide(at, x) => match x {
            Aide::Recruiting => "Someone in the recruiting office",
            Aide::Analyst => "An analyst",
            Aide::Compliance if matches!(at, Org::School(_)) => "The athletic office",
            Aide::Compliance => "The compliance office",
            Aide::Assistant => "An assistant coach",
            Aide::Equipment => "Someone in football operations",
            Aide::Strength => "Someone on the strength staff",
            Aide::CapOffice => "The cap office",
        }
        .into(),
    }
}

/// An act in a line: who and what, by the rule's name when its own words
/// are missing.
pub fn act_words(w: &World, a: &Act) -> String {
    if matches!(a.at, Org::School(_))
        && let Some(x) = super::school_seat::act_words(w, a)
    {
        return x;
    }
    if matches!(a.at, Org::Club(_))
        && let Some(x) = super::club_seat::act_words(w, a)
    {
        return x;
    }
    let r = book::rule(a.rule);
    let what =
        a.what.first().map_or_else(|| crate::text::lower(r.what).trim_end_matches('.').to_string(), |x| x.clone());
    let who = party_words(w, a.by);
    let other = match a.other {
        Some(o @ Party::Player(_)) if a.by != o => format!(" ({})", party_words(w, o)),
        _ => String::new(),
    };
    format!("{who}: {}{other}", what.trim_end_matches('.'))
}

/// A case's acts in a line, by their rules.
pub fn case_words(w: &World, c: u32) -> String {
    let x = &w.infractions.cases[c as usize];
    let mut names: Vec<&str> = Vec::new();
    for &k in &x.acts {
        let n = book::rule(w.infractions.acts[k as usize].rule).name;
        if !names.contains(&n) {
            names.push(n);
        }
    }
    let names: Vec<String> = names.iter().map(|n| crate::text::lower(n)).collect();
    crate::world::folk::claims::words::list(&names)
}

/// Who knows of an act, in words: up to four of its people beside you.
pub fn knowers_words(w: &World, a: &Act) -> String {
    let v: Vec<String> =
        knowers::knowers(a).into_iter().filter(|x| x.0 != Party::You).take(4).map(|x| party_words(w, x.0)).collect();
    if v.is_empty() { "nobody else".into() } else { crate::world::folk::claims::words::list(&v) }
}

/// The warning on a pick that breaks a rule (IN6, "Before"): which rule,
/// who rules on it and how it grades it today, and who would know. What a
/// finding costs is the rule book's (its screen comes with IS1).
pub fn warning(w: &World, rule: R, who: &str) -> String {
    let r = book::rule(rule);
    format!("It breaks a rule: {} ({}). Who would know: {who}.", crate::text::lower(r.name), grade_words(w, rule))
}

/// How a rule's body grades a break of it today, in words.
fn grade_words(w: &World, rule: R) -> &'static str {
    match book::rule(rule).grade(w.today) {
        Grade::LevelI => "a Level I violation at the NCAA",
        Grade::LevelII => "a Level II violation at the NCAA",
        Grade::LevelIII => "a Level III violation at the NCAA",
        Grade::Major => "a major violation at the NCAA",
        Grade::Secondary => "a secondary violation at the NCAA",
        Grade::Commission => "a College Sports Commission matter",
        Grade::State => "your state association rules on it",
        Grade::Policy => "the league office rules on it",
    }
}

// --- When you learn of a break ------------------------------------------------------------

/// Your director of compliance brings you the `n`th lead (lane IF4's
/// `Verdict::Yours`): a meeting that waits a week for your answer.
pub(crate) fn bring(w: &mut World, n: usize) {
    let l = w.infractions.leads[n];
    let a = &w.infractions.acts[l.act as usize];
    if matches!(a.at, Org::School(_)) {
        return super::school_seat::bring(w, n);
    }
    let Org::Program(j) = a.at else { return };
    let team = Team::College(j);
    let Some(dir) = rules::director(w, team) else { return };
    let name = rules::name(w, dir).unwrap_or_else(|| "Your director of compliance".into());
    let mut s = Scene::new(Kind::Compliance, w.today, format!("{name} brings you a violation"));
    s.b = BRING;
    s.a = n as u64;
    s.stops = false;
    s.team = Some(team);
    s.place = "Your office".into();
    // Who is in it: your director across (as a sit-down with compliance),
    // then the players it is about.
    s.who.push(Who::Group(name));
    for p in [a.by, a.other.unwrap_or(Party::You)] {
        if let Party::Player(id) = p {
            s.who.push(Who::Player(id));
        }
    }
    scene::add(w, s);
}

/// What you could do to the man who did it, at your program: let a coach
/// go, sit a player (his games by the reinstatement guidelines, one at
/// least), cut a booster, a donor or the collective's man off.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act2 {
    LetGo(usize),
    Sit(u32, u8),
    CutOff,
}

fn act_on(w: &World, k: u32, j: usize) -> Option<(Act2, String)> {
    let a = &w.infractions.acts[k as usize];
    match a.by {
        Party::Coach(c)
            if Some(c) != your_coach(w)
                && w.coaches.get(c).and_then(|x| x.job).is_some_and(|x| x.employer == Employer::College(j)) =>
        {
            Some((Act2::LetGo(c), format!("let {} go", w.coaches[c].name)))
        }
        Party::Player(id) => {
            let i = crate::world::folk::person(w, id)?;
            let p = &w.people[i];
            if p.college != Some(j) || p.stage != crate::world::Stage::College {
                return None;
            }
            let games = case::player_sits(w, k).map_or(1, |x| x.1.max(1));
            Some((Act2::Sit(id, games), format!("sit {} {}", p.name, counted(games as u32, "game"))))
        }
        Party::Booster(_) | Party::Donor(_) | Party::Collective(_) => {
            Some((Act2::CutOff, "cut the booster off".into()))
        }
        _ => None,
    }
}

/// The body a college break is reported to today.
fn reports_to(w: &World, a: &Act) -> &'static str {
    match case::body_of(a, w.today) {
        Body::Commission => "the College Sports Commission",
        _ => "the NCAA",
    }
}

fn open_bring(w: &mut World, s: &mut Scene) {
    let n = s.a as usize;
    let Some(l) = w.infractions.leads.get(n).copied() else { return s.end() };
    if l.office != Some(Verdict::Yours) {
        s.narrate("It has been dealt with.");
        return s.end();
    }
    let a = w.infractions.acts[l.act as usize].clone();
    let Org::Program(j) = a.at else { return s.end() };
    let Some(dir) = rules::director(w, Team::College(j)) else { return s.end() };
    let name = rules::name(w, dir).unwrap_or_else(|| "Your director of compliance".into());
    let r = book::rule(a.rule);
    s.narrate(format!(
        "{name}, your director of compliance, closes the door behind {}.",
        crate::world::pronoun::of(w, dir).him()
    ));
    s.them(&name, format!("Coach, the office found something you need to hear about. {}.", act_words(w, &a)), None);
    s.them(
        &name,
        format!(
            "That's {}, {}. We have to decide what we do with it, and as head coach it's your call.",
            crate::text::lower(r.name),
            grade_words(w, a.rule)
        ),
        None,
    );
    s.narrate(format!("Who knows of it: {}, and now the two of you.", knowers_words(w, &a)));
    s.narrate(format!("What it usually costs: {}", r.costs));
    let to = reports_to(w, &a);
    s.pick(
        601,
        if a.by == Party::You { "\"Report it. I'll own it.\"".into() } else { format!("\"Report it to {to}.\"") },
        "Self-report",
        "calm",
        &format!("Your own report: {to} nearly always takes it up, and if a case comes it counts in your favor."),
    );
    if let Some((_, what)) = act_on(w, l.act, j) {
        s.pick(
            602,
            format!("\"Report it, and {what}.\""),
            "Report and act",
            "firm",
            "Your own report, and the man held to account: both count in your favor if a case comes.",
        );
        s.pick(
            603,
            format!("\"We handle it here: {what}. No report.\""),
            "Handle it inside",
            "firm",
            "Not reported: your yearly certification says you know of no violation. If it comes out, that is a cover-up, its own Level I, and a man you let go has a reason to talk.",
        );
    }
    s.pick(
        604,
        "\"Leave it with me.\"",
        "Sit on it",
        "sly",
        "Hidden again, but your director knows and so do you, and so does everyone who already did. If it comes out, the cover-up is its own Level I (Ohio State, 2011).",
    );
}

fn answer_bring(w: &mut World, s: &mut Scene, code: u32) {
    let n = s.a as usize;
    let Some(l) = w.infractions.leads.get(n).copied() else { return s.end() };
    if l.office != Some(Verdict::Yours) {
        return s.end();
    }
    let Org::Program(j) = w.infractions.acts[l.act as usize].at else { return s.end() };
    let on = act_on(w, l.act, j);
    let to = reports_to(w, &w.infractions.acts[l.act as usize]);
    match code {
        601 => {
            report(w, n);
            s.outcome.push(format!("Your director files your report with {to} today."));
        }
        602 => {
            if let Some((x, what)) = on {
                discipline(w, x, j, l.act);
                s.outcome.push(format!("You {what}, and your director files your report with {to} today."));
            }
            report(w, n);
        }
        603 => {
            if let Some((x, what)) = on {
                discipline(w, x, j, l.act);
                s.outcome.push(format!("You {what}. Nothing goes to {to}."));
            }
            cover(w, n);
        }
        _ => {
            cover(w, n);
            s.outcome.push(format!("Nothing goes to {to}. Your director knows it, and so do you."));
        }
    }
    s.end();
}

/// The `n`th lead reported: to the NCAA as the school's own report, a
/// scheme stopped, and the desks read it now.
pub(super) fn report(w: &mut World, n: usize) {
    w.infractions.leads[n].office = Some(Verdict::Reported);
    let k = w.infractions.leads[n].act as usize;
    let today = w.today;
    let a = &mut w.infractions.acts[k];
    if a.goes_on {
        a.goes_on = false;
        a.through = Some(today);
    }
    case::take_up(w, n);
}

/// Handled inside or sat on: hidden from the bodies again, you and your
/// director know, and your yearly certification that you know of no
/// violation is its own act, once (as `office::sit_on` for an AI head
/// coach). A scheme you stopped inside ends today.
pub(super) fn cover(w: &mut World, n: usize) {
    w.infractions.leads[n].office = Some(Verdict::Kept);
    let k = w.infractions.leads[n].act as usize;
    let at = w.infractions.acts[k].at;
    let director = Party::Aide(at, Aide::Compliance);
    {
        let a = &mut w.infractions.acts[k];
        a.out = None;
        let all = knowers::knowers(a);
        for p in [Party::You, director] {
            if !all.iter().any(|x| x.0 == p) {
                a.knew.push(Knower { who: p, part: Part::Knew });
            }
        }
    }
    if w.infractions.acts.iter().any(|x| x.covers == Some(k as u32) && x.by == Party::You) {
        return;
    }
    let mut c = Act::new(w, super::office::hiding(at), at, Party::You);
    c.head = your_coach(w);
    c.there.push(director);
    c.covers = Some(k as u32);
    if matches!(at, Org::School(_)) {
        c.what.push("kept a violation from the state association".into());
        super::act(w, c);
        return;
    }
    let you = crate::world::pronoun::you(w);
    c.what.push(format!(
        "signed the head coach's yearly certification that {} knew of no violation, over one {} office brought {}",
        you.he(),
        you.his(),
        you.him()
    ));
    super::act(w, c);
}

/// What you did to the man: a coach let go (what you owe him, and he left
/// on bad terms), a player sat, a booster's or collective's payments
/// stopped.
fn discipline(w: &mut World, x: Act2, j: usize, k: u32) {
    match x {
        Act2::LetGo(c) => {
            crate::world::folk::staffing::fire(w, c, "let go after a rules violation");
        }
        Act2::Sit(id, games) => {
            let until = case::sit_through(w, j, games);
            crate::world::folk::rules::sit(
                w,
                id,
                until,
                "held out by the program over a rules violation".into(),
                Some(Team::College(j)),
            );
        }
        Act2::CutOff => {
            let today = w.today;
            let a = &mut w.infractions.acts[k as usize];
            if a.goes_on {
                a.goes_on = false;
                a.through = Some(today);
            }
            if matches!(a.by, Party::Booster(_)) {
                w.programs[j].era.rogue = None;
            }
        }
    }
}

// --- The case ----------------------------------------------------------------------------

/// An NCAA investigation opened at your program: the notice of inquiry
/// with your director today, and the investigator's interview with you set
/// for a day inside it.
pub(crate) fn opened(w: &mut World, c: u32) {
    if !plays(w, c) {
        return;
    }
    let Some(st) = w.infractions.cases[c as usize].steps.as_ref() else { return };
    if st.stage != Stage::Investigation {
        return;
    }
    let days = w.today.days_to(st.next).max(15);
    if super::commission_seat::its(w, c) {
        super::commission_seat::opened(w, c, w.today, "The College Sports Commission asks about a deal");
        if super::commission_seat::sits_down(w, c) {
            interview(w, c, days);
        }
        return;
    }
    inquiry(w, c, w.today, "The NCAA opens an investigation");
    interview(w, c, days);
}

/// You took the job with the case open: the meetings its step still has
/// for you, two days in (your boss has the first), and the investigator's
/// interview unless he is about done.
pub(super) fn inherited(w: &mut World, c: u32) {
    if !plays(w, c) {
        return;
    }
    match w.infractions.cases[c as usize].at {
        Org::Club(_) => return super::club_seat::opened(w, c),
        Org::School(_) => return super::school_seat::opened(w, c),
        Org::Program(_) => {}
    }
    let Some(st) = w.infractions.cases[c as usize].steps.as_ref() else { return };
    let (stage, left) = (st.stage, w.today.days_to(st.next));
    let commission = super::commission_seat::its(w, c);
    match stage {
        Stage::Investigation => {
            let said = yours(w, c).is_some_and(|y| y.said.is_some());
            if left > 1 {
                let day = sits_on(w, c);
                if commission {
                    super::commission_seat::opened(w, c, day, "The Commission's questions you walked into");
                } else {
                    inquiry(w, c, day, "The NCAA case you walked into");
                }
            }
            if left > 14 && !said && (!commission || super::commission_seat::sits_down(w, c)) {
                interview(w, c, left);
            }
        }
        Stage::Allegations if commission && left > 0 => super::commission_seat::found(w, c, sits_on(w, c)),
        Stage::Allegations if left > 0 => allegations(w, c, sits_on(w, c)),
        _ => {}
    }
}

/// The day you sit down over a case's step: today, or two days in (your
/// boss has the first) for one you took over with the job, before its step
/// is due.
pub(super) fn sits_on(w: &World, c: u32) -> Date {
    let left = w.infractions.cases[c as usize].steps.as_ref().map_or(0, |s| w.today.days_to(s.next));
    let took = yours(w, c).is_some_and(|y| y.inherited == Some(w.today));
    if took { w.today.add(2.min(left - 1).max(0)) } else { w.today }
}

/// Your director of compliance on the investigation: your word to the staff.
fn inquiry(w: &mut World, c: u32, day: Date, title: &str) {
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return };
    let team = Team::College(j);
    let mut s = Scene::new(Kind::Compliance, day, title);
    s.b = INQUIRY;
    s.a = c as u64;
    s.stops = false;
    s.team = Some(team);
    s.place = "Your office".into();
    s.who.push(director_who(w, team));
    scene::add(w, s);
}

/// The investigator's interview with you, a share of the way through the
/// `days` the investigation has left.
fn interview(w: &mut World, c: u32, days: i32) {
    let day = w.today.add(((days as f64 * INTERVIEW_AT).round() as i32).clamp(14, days - 1));
    sit_down(w, c, day);
}

/// The investigator sits down with you on `day`.
fn sit_down(w: &mut World, c: u32, day: Date) {
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return };
    let team = Team::College(j);
    yours_mut(w, c).interview = Some(day);
    let name = investigator_person(w, c).0;
    let mut s = Scene::new(Kind::Compliance, day, format!("{name} of {} interviews you", asker(w, c)));
    s.b = INTERVIEW;
    s.a = c as u64;
    s.stops = true;
    s.team = Some(team);
    s.place = "A conference room in the athletics building, 10:00 AM".into();
    s.who.push(Who::Group(name));
    scene::add(w, s);
}

/// Your director of compliance as the meeting names them (a sit-down with
/// compliance names the director the same way, `office::sit::start`).
pub(super) fn director_who(w: &World, team: Team) -> Who {
    let name = rules::director(w, team).and_then(|d| rules::name(w, d));
    Who::Group(name.unwrap_or_else(|| "Your director of compliance".into()))
}

fn stage_of(w: &World, c: u32) -> Option<Stage> {
    w.infractions.cases.get(c as usize)?.steps.as_ref().map(|s| s.stage)
}

fn open_inquiry(w: &mut World, s: &mut Scene) {
    let c = s.a as u32;
    if stage_of(w, c) != Some(Stage::Investigation) || !plays(w, c) {
        s.narrate("The investigation has moved on.");
        return s.end();
    }
    let Some(dir) = s.team.and_then(|t| rules::director(w, t)) else { return s.end() };
    let name = rules::name(w, dir).unwrap_or_else(|| "Your director of compliance".into());
    s.them(
        &name,
        match yours(w, c).and_then(|y| y.inherited) {
            Some(_) => format!(
                "Coach, you need to know what you walked into. The NCAA's enforcement staff opened an investigation into {}{}, before you took over. They'll still want to talk to you, the staff and some of our players.",
                case_words(w, c),
                w.infractions.cases[c as usize]
                    .opened
                    .map_or(String::new(), |d| format!(" in {}", crate::calendar::text::month_words(d)))
            ),
            None => format!(
                "Coach, the NCAA's enforcement staff called. They've opened an investigation into {}. They'll want to talk to you, the staff and some of our players over the next few months.",
                case_words(w, c)
            ),
        },
        None,
    );
    s.them(&name, "How do you want the staff to handle it?", None);
    s.pick(
        611,
        "\"Everyone cooperates fully. Tell them the truth.\"",
        "Cooperate",
        "calm",
        "Your men are likelier to tell what they know: it helps prove what happened, and the cooperation counts in your favor.",
    );
    s.pick(
        612,
        "\"Let's get our story straight before they talk.\"",
        "Story straight",
        "sly",
        "Fewer of your men tell the truth, but asking them to shade it is unethical conduct, its own Level I, if one of them tells.",
    );
    s.pick(613, "\"Leave it to the lawyers.\"", "Say nothing", "calm", "Each man answers as he would.");
}

fn answer_inquiry(w: &mut World, s: &mut Scene, code: u32) {
    let c = s.a as u32;
    if stage_of(w, c) != Some(Stage::Investigation) || !plays(w, c) {
        return s.end();
    }
    match code {
        611 => {
            yours_mut(w, c).word = Some(Word::Cooperate);
            s.outcome.push("Your staff hears it from you: everyone cooperates, and everyone tells the truth.".into());
        }
        612 => {
            yours_mut(w, c).word = Some(Word::Straight);
            let k = straight_act(w, c);
            yours_mut(w, c).straight = k;
            s.outcome.push("You sit the staff down and go over what everyone remembers.".into());
        }
        _ => s.outcome.push("You leave it to the school's lawyers.".into()),
    }
    s.end();
}

/// Your word to get the story straight: its own act, known to the staff men
/// in the case's acts who are still with you.
pub(super) fn straight_act(w: &mut World, c: u32) -> Option<u32> {
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return None };
    let mut there: Vec<Party> = Vec::new();
    for &k in &w.infractions.cases[c as usize].acts {
        for (p, _) in knowers::knowers(&w.infractions.acts[k as usize]) {
            let on_staff = match p {
                Party::Coach(x) => {
                    Some(x) != your_coach(w)
                        && w.coaches.get(x).and_then(|co| co.job).is_some_and(|jb| jb.employer == Employer::College(j))
                }
                Party::Aide(o, _) => o == Org::Program(j),
                _ => false,
            };
            if on_staff && !there.contains(&p) {
                there.push(p);
            }
        }
    }
    let mut a = Act::new(w, R::UnethicalConduct, Org::Program(j), Party::You);
    a.head = your_coach(w);
    a.there = there;
    a.what.push(match super::commission_seat::its(w, c) {
        true => "asked the staff to get their story straight before they answered the College Sports Commission".into(),
        false => "asked the staff to get their story straight before the NCAA's interviews".into(),
    });
    Some(super::act(w, a))
}

/// What you did or knew of in a case.
fn your_acts(w: &World, c: u32) -> Vec<u32> {
    w.infractions.cases[c as usize]
        .acts
        .iter()
        .copied()
        .filter(|&k| {
            let a = &w.infractions.acts[k as usize];
            you_knew(a) && a.covers.is_none()
        })
        .collect()
}

fn open_interview(w: &mut World, s: &mut Scene) {
    let c = s.a as u32;
    let said = yours(w, c).and_then(|y| y.said);
    // You refused, and your school sits you until you answer.
    let again = said == Some(Said::Refused) && suspension::must_answer(w, c);
    if stage_of(w, c) != Some(Stage::Investigation) || !plays(w, c) || said.is_some() && !again {
        s.narrate("The investigation moved on before the investigator sat down with you.");
        return s.end();
    }
    let name = investigator_person(w, c).0;
    let commission = super::commission_seat::its(w, c);
    s.narrate(format!(
        "{name}, an investigator from {}, sits across the table. The school's counsel sits beside you.",
        if commission { "the College Sports Commission" } else { "the NCAA's enforcement staff" }
    ));
    if again {
        s.them(&name, "Coach, last time you wouldn't answer. The school has to sit you until you do.", None);
    } else {
        s.them(&name, format!("Coach, thank you for your time. We're looking into {}.", case_words(w, c)), None);
    }
    let mine = your_acts(w, c);
    if mine.is_empty() {
        let (ask, hint) = if any_on_your_watch(w, c) {
            ("Tell me what you knew about any of it, and when.", "You knew nothing of it, and you say so.")
        } else {
            (
                "I know it was before your time. Tell me what you've found since you took over, and what the staff has told you.",
                "It happened before you took over, and you say so.",
            )
        };
        s.them(&name, ask, None);
        s.pick(621, "\"I'll tell you what I know.\"", "Answer", "calm", hint);
    } else {
        s.them(&name, "Tell me what you knew about it, and when you knew it.", None);
        s.pick(
            621,
            "\"I'll tell you what happened.\"",
            "Tell the truth",
            "calm",
            "What you did or knew is proven by your own word, and the cooperation counts in your favor.",
        );
        s.pick(
            622,
            "\"I don't know anything about that.\"",
            "Deny it",
            "sly",
            if commission {
                "If the Commission can prove it anyway, the lie goes to the NCAA as unethical conduct, its own Level I (Tennessee's Bruce Pearl, 2011)."
            } else {
                "If the NCAA can prove it anyway, lying to its investigator is unethical conduct, its own Level I (Tennessee's Bruce Pearl, 2011)."
            },
        );
    }
    s.pick(
        623,
        "\"I won't answer that.\"",
        "Refuse",
        "cold",
        if suspension::must_answer(w, c) {
            "Refusing is failure to cooperate, its own Level I with the NCAA, and the school has to sit you out of games until you answer."
        } else if commission {
            "Refusing is failure to cooperate: it goes to the NCAA as its own Level I."
        } else {
            "Refusing is failure to cooperate: its own Level I, on the record."
        },
    );
}

fn answer_interview(w: &mut World, s: &mut Scene, code: u32) {
    let c = s.a as u32;
    if stage_of(w, c) != Some(Stage::Investigation) || !plays(w, c) {
        return s.end();
    }
    let said = match code {
        622 => Said::Denied,
        623 => Said::Refused,
        _ => Said::Truth,
    };
    yours_mut(w, c).said = Some(said);
    let p = crate::world::pronoun::of(w, investigator(c));
    s.outcome.push(match said {
        Said::Truth => format!("You answer every question {} asks.", p.he()),
        Said::Denied => format!("You tell {} you knew nothing of it.", p.him()),
        Said::Refused => format!("You refuse to answer, and {} writes that down.", p.he()),
    });
    if said != Said::Refused {
        suspension::answered(w, c);
    } else if let (true, Some(h)) = (suspension::must_answer(w, c), your_coach(w)) {
        suspension::until_he_answers(w, c, h);
        s.outcome.push("The school sits you until you answer.".into());
        let left = w.infractions.cases[c as usize].steps.as_ref().map_or(0, |x| w.today.days_to(x.next));
        if left > ASKS_AGAIN {
            sit_down(w, c, w.today.add(ASKS_AGAIN));
        }
    }
    s.end();
}

/// What a man says in his interview: the truth by his part, his honesty,
/// his loyalty while he is `inside` and what else leans on him, else a
/// denial, or now and then a staff man's refusal.
fn answers(m: &Makeup, part: Part, inside: bool, lean: f64, staff: bool, (s, key): (u64, u64)) -> Said {
    let loyal = if inside { LOYAL * Makeup::z(m.loyalty) } else { 0.0 };
    let z = truth_base(part) + HONEST * Makeup::z(m.honesty) + lean - loyal;
    if key_uniform(s, key) < 1.0 / (1.0 + (-z).same_exp()) {
        Said::Truth
    } else if staff && key_uniform(s ^ 0x1, key) < REFUSE {
        Said::Refused
    } else {
        Said::Denied
    }
}

/// Whether another school's coach, still there, refuses the investigators.
pub(super) fn refuses(w: &World, who: Party, part: Part, s: u64) -> bool {
    answers(&knowers::makeup_of(w, who), part, true, 0.0, true, (s, knowers::key_of(who))) == Said::Refused
}

/// The investigation ends at your program: every man who knows of an act
/// and can be found answers by his part, his makeup, his tie to the program
/// and, while he is still one of yours, your word (keyed to the case, the
/// act and the man). True when the case runs with your part.
pub(crate) fn interviews(w: &mut World, c: u32) -> bool {
    if !plays(w, c) {
        return false;
    }
    let today = w.today;
    let men = {
        let w: &World = w;
        let x = &w.infractions.cases[c as usize];
        let word = yours(w, c).and_then(|y| y.word);
        let me = your_coach(w);
        let s = seed(w, 0x10);
        let none = HashSet::new();
        let mut men: Vec<Answer> = Vec::new();
        for &k in &x.acts {
            let a = &w.infractions.acts[k as usize];
            for (p, part) in knowers::knowers(a) {
                if p == Party::You
                    || matches!(p, Party::Coach(x) if Some(x) == me)
                    || matches!(p, Party::Agent(_) | Party::Contact(_))
                {
                    continue;
                }
                let t = if part == Part::Rival { Tie::Outside } else { knowers::tie(w, p, a, today, &none) };
                if t == Tie::Dead {
                    continue;
                }
                let m = knowers::makeup_of(w, p);
                let inside = t == Tie::Inside;
                let mut lean = match t {
                    Tie::Sour => SOUR,
                    Tie::Gone => GONE,
                    _ => 0.0,
                };
                if inside {
                    lean += match word {
                        Some(Word::Cooperate) => COOPERATE,
                        Some(Word::Straight) => STRAIGHT,
                        None => 0.0,
                    };
                }
                let key = (c as u64) << 40 ^ (k as u64) << 16 ^ knowers::key_of(p);
                let said = answers(&m, part, inside, lean, inside && staff(p), (s, key));
                men.push(Answer { who: p, act: k, part, inside, said });
            }
        }
        men
    };
    // The Commission never asked you: a deal you knew nothing of, answered
    // on paper.
    let asked = !super::commission_seat::its(w, c)
        || yours(w, c).is_some_and(|y| y.interview.is_some())
        || !your_acts(w, c).is_empty();
    let y = yours_mut(w, c);
    y.men = men;
    y.drawn = true;
    // Never sat down: you answered what was asked with the school's counsel.
    if y.said.is_none() && asked {
        y.said = Some(Said::Truth);
    }
    true
}

/// How sure investigators are of an act at your program: your own word on
/// what you did or knew proves it; each man's truthful answer firms it up
/// by his part.
pub(crate) fn sure(w: &World, y: &Yours, k: u32, mut e: f64) -> f64 {
    let a = &w.infractions.acts[k as usize];
    if y.said == Some(Said::Truth) && you_knew(a) {
        return 1.0;
    }
    for m in y.men.iter().filter(|m| m.act == k && m.said == Said::Truth) {
        e += (1.0 - e) * told(m.part);
    }
    e
}

/// After the proof at your program: a lie about an act that stands is its
/// own act (yours, or a man's the rules bind), a refusal is failure to
/// cooperate, and your word to get the story straight joins the case when
/// a man still with you told the truth. Each comes into the case proven.
/// The acts the case holds now.
pub(crate) fn after_proof(w: &mut World, c: u32, mut acts: Vec<u32>) -> Vec<u32> {
    let Some(y) = yours(w, c).cloned() else { return acts };
    let at = w.infractions.cases[c as usize].at;
    let (head, asked) = match at {
        Org::Program(j) if super::commission_seat::its(w, c) => {
            (w.programs[j].head_coach, "the College Sports Commission")
        }
        Org::Program(j) => (w.programs[j].head_coach, "NCAA investigators"),
        Org::School(h) => (w.high_schools[h].coach, "the state association"),
        Org::Club(t) => (w.nfl[t].head_coach, "the league's investigators"),
    };
    let mut new: Vec<Act> = Vec::new();
    // What a man hides or won't answer stays with the head coach he broke
    // the rule under: the old staff's lies about their own time are no
    // break under you. Your own answer is yours.
    let over = |w: &World, who: Party, k: u32| {
        if who == Party::You { head } else { w.infractions.acts[k as usize].head }
    };
    let lie = |w: &World, who: Party, k: u32| {
        let mut a = Act::new(w, super::office::hiding(at), at, who);
        a.head = over(w, who, k);
        a.covers = Some(k);
        a.what.push(format!(
            "told {asked} nothing of {}",
            crate::text::lower(book::rule(w.infractions.acts[k as usize].rule).name)
        ));
        a
    };
    let refusal = |w: &World, who: Party, head: Option<usize>| {
        // The league's own rules hold a refusal and a lie in one.
        let rule = if matches!(at, Org::Club(_)) { R::NflFalseAnswer } else { R::FailureToCooperate };
        let mut a = Act::new(w, rule, at, who);
        a.head = head;
        a.what.push(format!(
            "refused to answer {}",
            if matches!(at, Org::School(_)) { "the NCAA's investigators" } else { asked }
        ));
        a
    };
    match y.said {
        Some(Said::Denied) => {
            for &k in &acts {
                if you_knew(&w.infractions.acts[k as usize]) && w.infractions.acts[k as usize].covers.is_none() {
                    new.push(lie(w, Party::You, k));
                }
            }
        }
        Some(Said::Refused) => new.push(refusal(w, Party::You, head)),
        _ => {}
    }
    let on_paper = super::commission_seat::its(w, c) && !super::commission_seat::sits_down(w, c);
    let mut refused: Vec<Party> = Vec::new();
    let mut lied: Vec<(Party, u32)> = Vec::new();
    for m in &y.men {
        // An association takes a school's word and its papers, not sworn
        // interviews: only the school's own answer is a false report. The
        // Commission does too over an ordinary deal, and what a man says
        // of it is his own.
        if !acts.contains(&m.act) || matches!(at, Org::School(_)) || on_paper {
            continue;
        }
        match m.said {
            Said::Denied if bound(m.who) && !lied.contains(&(m.who, m.act)) => {
                lied.push((m.who, m.act));
                new.push(lie(w, m.who, m.act));
            }
            Said::Refused if !refused.contains(&m.who) => {
                refused.push(m.who);
                new.push(refusal(w, m.who, over(w, m.who, m.act)));
            }
            _ => {}
        }
    }
    for a in new {
        let k = super::act(w, a);
        attach(w, c, k);
        acts.push(k);
    }
    if let Some(k) = y.straight
        && w.infractions.acts[k as usize].case.is_none()
        && y.men.iter().any(|m| m.inside && m.said == Said::Truth)
    {
        attach(w, c, k);
        acts.push(k);
    }
    acts
}

/// An act into a case, out through it.
fn attach(w: &mut World, c: u32, k: u32) {
    let a = &mut w.infractions.acts[k as usize];
    a.case = Some(c);
    a.out.get_or_insert(Channel::Enforcement);
    w.infractions.cases[c as usize].acts.push(k);
}

/// The notice of allegations at your program: you pick the path.
pub(crate) fn noticed(w: &mut World, c: u32) {
    if plays(w, c) {
        allegations(w, c, w.today);
    }
}

fn allegations(w: &mut World, c: u32, day: Date) {
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return };
    let team = Team::College(j);
    let mut s = Scene::new(Kind::Compliance, day, "The NCAA's notice of allegations");
    s.b = ALLEGATIONS;
    s.a = c as u64;
    s.stops = false;
    s.team = Some(team);
    s.place = "Your office".into();
    s.who.push(director_who(w, team));
    scene::add(w, s);
}

/// The path that agrees to the facts in the era: a negotiated resolution
/// from 2019, a summary disposition before.
fn agree(w: &World) -> Path {
    if book::process(w.today).negotiated { Path::Negotiated } else { Path::Summary }
}

/// The path at your program: the one you picked, else the school agrees to
/// the facts.
pub(crate) fn path(w: &World, c: u32) -> Option<Path> {
    let its = super::commission_seat::its(w, c);
    // The road a school took before the Commission stands, yours or not.
    let taken = w.infractions.cases[c as usize].steps.as_ref().and_then(|s| s.path).filter(|_| its);
    if !plays(w, c) {
        return taken;
    }
    let agrees = if its { taken.unwrap_or(Path::Accepted) } else { agree(w) };
    Some(yours(w, c).and_then(|y| y.path).unwrap_or(agrees))
}

fn open_allegations(w: &mut World, s: &mut Scene) {
    let c = s.a as u32;
    if stage_of(w, c) != Some(Stage::Allegations) || !plays(w, c) {
        s.narrate("The path is set.");
        return s.end();
    }
    let Some(dir) = s.team.and_then(|t| rules::director(w, t)) else { return s.end() };
    let name = rules::name(w, dir).unwrap_or_else(|| "Your director of compliance".into());
    let x = &w.infractions.cases[c as usize];
    let lines: Vec<String> = x.acts.iter().map(|&k| act_words(w, &w.infractions.acts[k as usize])).collect();
    // One that came before you took over is still the school's to answer.
    let came = x.steps.as_ref().and_then(|t| t.notice);
    let before = yours(w, c).and_then(|y| y.inherited).zip(came).filter(|(mine, came)| came <= mine).map(|x| x.1);
    s.them(
        &name,
        match before {
            Some(d) => format!(
                "Coach, the NCAA's notice of allegations came in on {}, before you took over. We still have to answer it.",
                crate::calendar::text::date_words_year(d)
            ),
            None => "Coach, the NCAA's notice of allegations came in today.".to_string(),
        },
        None,
    );
    for l in lines.iter().take(6) {
        s.narrate(format!("{l}."));
    }
    let agreed = agree(w);
    s.them(
        &name,
        if agreed == Path::Negotiated {
            "We can agree to the facts and negotiate the penalties with enforcement, or contest it before the Committee on Infractions."
        } else {
            "We can agree to the facts and let the committee set the penalties, or contest it at a hearing."
        },
        None,
    );
    s.pick(
        631,
        if agreed == Path::Negotiated {
            "\"We agree to the facts. Negotiate it.\""
        } else {
            "\"We agree to the facts.\""
        },
        "Agree",
        "calm",
        "A decision in months, not a year: what the notice holds stands.",
    );
    s.pick(
        632,
        "\"We contest it at a hearing.\"",
        "Contest",
        "firm",
        "Months longer before the committee. What rests on thin proof can fall; what the investigators proved, and any lie, stands.",
    );
}

fn answer_allegations(w: &mut World, s: &mut Scene, code: u32) {
    let c = s.a as u32;
    if stage_of(w, c) != Some(Stage::Allegations) || !plays(w, c) {
        return s.end();
    }
    let p = if code == 632 { Path::Hearing } else { agree(w) };
    yours_mut(w, c).path = Some(p);
    s.outcome.push(
        if p == Path::Hearing {
            "The school contests it: a hearing before the Committee on Infractions."
        } else {
            "The school agrees to the facts."
        }
        .into(),
    );
    s.end();
}

/// How an allegation would fare at a contested hearing, as the school's
/// counsel reads the record (the Case screen, lane IS2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Firm {
    /// You told the investigators yourself: it stands.
    Told,
    /// A lie or a refusal on the record: it stands.
    OnRecord,
    /// A cover-up: it stands or falls with what it hid.
    WithHidden,
    /// The proof holds at a hearing.
    Firm,
    /// A hearing could drop it.
    Fair,
    /// A hearing would likely drop it.
    Thin,
}

/// The acts a hearing never weighs again: what you told them yourself, a
/// lie or refusal on the record, and a cover-up (it falls only with what it
/// hid).
fn stands(w: &World, y: &Yours, acts: &[u32], k: u32) -> Option<Firm> {
    let a = &w.infractions.acts[k as usize];
    if y.said == Some(Said::Truth) && you_knew(a) {
        return Some(Firm::Told);
    }
    if matches!(a.rule, R::UnethicalConduct | R::FailureToCooperate) && a.covers.is_none_or(|x| !acts.contains(&x)) {
        return Some(Firm::OnRecord);
    }
    a.covers.is_some().then_some(Firm::WithHidden)
}

/// How firm an act in a case is, read as `reweigh` weighs it: below
/// `CONTEST_HOLDS` a hearing can drop it, more often the thinner it is.
pub fn firm(w: &World, c: u32, k: u32) -> Firm {
    let y = yours(w, c).cloned().unwrap_or_default();
    let acts = &w.infractions.cases[c as usize].acts;
    if let Some(f) = stands(w, &y, acts, k) {
        return f;
    }
    match case::sure(w, k) {
        e if e >= CONTEST_HOLDS => Firm::Firm,
        e if e >= CONTEST_HOLDS / 2.0 => Firm::Fair,
        _ => Firm::Thin,
    }
}

/// A case you contested, before its decision: the committee weighs the
/// proof again, and an act investigators were less sure of can fall (a lie
/// about it with it). What you told them yourself and anything you or your
/// men did to the case stand. False when nothing is left.
pub(crate) fn reweigh(w: &mut World, c: u32) -> bool {
    if !path(w, c).is_some_and(Path::contests) {
        return true;
    }
    let y = yours(w, c).cloned().unwrap_or_default();
    let acts = w.infractions.cases[c as usize].acts.clone();
    let s = seed(w, 0x30);
    let mut fall: Vec<u32> = Vec::new();
    for &k in &acts {
        if stands(w, &y, &acts, k).is_some() {
            continue;
        }
        let e = case::sure(w, k);
        if e < CONTEST_HOLDS && key_uniform(s, k as u64) < (CONTEST_HOLDS - e) / CONTEST_HOLDS {
            fall.push(k);
        }
    }
    for &k in &acts {
        if w.infractions.acts[k as usize].covers.is_some_and(|x| fall.contains(&x)) {
            fall.push(k);
        }
    }
    for &k in &fall {
        w.infractions.acts[k as usize].case = None;
    }
    w.infractions.cases[c as usize].acts.retain(|k| !fall.contains(k));
    !w.infractions.cases[c as usize].acts.is_empty()
}

/// A case you contested and won: nothing held up.
pub(crate) fn cleared(w: &mut World, c: u32) {
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return };
    let name = w.program_name(j).to_string();
    let e = Event::new(
        w.today,
        Level::College,
        CalKind::News,
        Loudness::Medium,
        if super::commission_seat::its(w, c) {
            format!("A neutral arbiter clears {name} of the College Sports Commission's finding.")
        } else {
            format!(
                "The Committee on Infractions finds the allegations against {name} weren't proven; the case is closed."
            )
        },
    )
    .program(j);
    w.calendar.post(e);
}

// --- After the decision: your job ---------------------------------------------------------------

/// Your part in a decided case.
#[derive(Clone, Copy, Debug, Default)]
struct YourPart {
    /// You lied to investigators, covered it up or refused to answer.
    lied: bool,
    /// An act of your own, meant.
    own: bool,
    /// You knew of one.
    knew: bool,
    /// Charged with head coach responsibility.
    charged: bool,
    level_one: bool,
}

impl YourPart {
    /// How much of the finding is yours, 0-1.
    fn weight(&self) -> f32 {
        if self.lied {
            1.0
        } else if self.own {
            0.8
        } else if self.knew {
            0.6
        } else if self.charged {
            0.35
        } else {
            0.0
        }
    }
}

fn your_part(w: &World, c: u32) -> YourPart {
    let x = &w.infractions.cases[c as usize];
    let Some(st) = x.steps.as_ref() else { return YourPart::default() };
    // Only breaks under you are yours to answer for: a case ruled after you
    // took the job on your predecessor's staff charges him (`case::decide`).
    let me = w.career.as_ref().map(|k| k.coach);
    let under_you = |k: u32| me.is_some() && w.infractions.acts[k as usize].head == me;
    let mut p = YourPart {
        // The Commission has no levels: a closed postseason is its worst.
        level_one: matches!(st.grade, Some(Grade::LevelI | Grade::Major))
            || st.grade == Some(Grade::Commission)
                && x.penalties.iter().any(|p| matches!(p, Penalty::Postseason { .. })),
        // The charge names one man: his staff's breaks, when he was their
        // head coach. A charge on your predecessor is none of yours, though
        // a break under you is in the same case.
        charged: me.is_some() && case::charged_head(w, c) == me,
        ..YourPart::default()
    };
    for &k in &x.acts {
        let a = &w.infractions.acts[k as usize];
        if a.by == Party::You {
            if matches!(a.rule, R::UnethicalConduct | R::FailureToCooperate) {
                p.lied = true;
            } else if a.willful {
                p.own = true;
            }
        }
        if under_you(k) && case::head_part(w, a) {
            p.knew = true;
        }
    }
    p
}

/// A show-cause order the case put on you: its years and last year.
pub(super) fn your_show_cause(w: &World, c: u32) -> Option<(u32, i32)> {
    let me = your_coach(w)?;
    w.infractions.cases.get(c as usize)?.penalties.iter().find_map(|p| match *p {
        Penalty::ShowCause { coach, years, until, .. } if coach == me => Some((years, until)),
        _ => None,
    })
}

/// A decided case at your program: a Level I or II finding reaches your
/// boss, the donors and you. The boss's trust falls by the level and your
/// part in it (your own report counts for you); the donors split, the
/// honest ones cooling on you and the loyal ones rallying against the NCAA;
/// and when you had a part, your athletic director calls you in. A
/// show-cause order on you decides your job instead, as it does an AI
/// coach's (`case::let_go`): you're out now and the job market tells you,
/// or in season you coach it out and leave at the NCAA's December step.
pub(crate) fn decided(w: &mut World, c: u32) {
    // An order on you decides your job itself, and is told wherever you
    // work by now (`heard`).
    if your_show_cause(w, c).is_some() {
        return;
    }
    if !plays(w, c) {
        return;
    }
    let x = &w.infractions.cases[c as usize];
    let Org::Program(j) = x.at else { return };
    let Some(st) = x.steps.as_ref() else { return };
    let has = |f: fn(&Penalty) -> bool| x.penalties.iter().any(f);
    let commission = st.grade == Some(Grade::Commission);
    let fined = has(|p| matches!(p, Penalty::Fine { .. }));
    // What the Commission sends on is read when the NCAA rules.
    if !commission && !matches!(st.grade, Some(Grade::LevelI | Grade::LevelII | Grade::Major))
        || commission && !fined && has(|p| matches!(p, Penalty::Referral))
    {
        return;
    }
    let reported = x.channel == Channel::Office;
    let p = your_part(w, c);
    let team = Team::College(j);
    let level = match p.level_one {
        true => TRUST_LEVEL_I,
        false if commission && !fined => TRUST_WARNING,
        false => TRUST_LEVEL_II,
    };
    // A finding on your program costs you something even with no part in it,
    // but not one from before you took over.
    let ran_it = any_on_your_watch(w, c);
    let mut d = -level * if ran_it { p.weight().max(0.25) } else { p.weight() };
    if reported && ran_it {
        d += TRUST_REPORTED;
    }
    let boss = crate::world::folk::boss::boss(w, team).key();
    w.folk.mine.nudge(boss, d);
    // The donors split (IN8): by honesty, and the loyal by their bond.
    if let Some(me) = your_coach(w) {
        let sev = p.weight() * if p.level_one { 1.0 } else { 0.5 };
        if sev > 0.0 {
            for k in crate::world::capital::donors::of(w, j) {
                let dn = &mut w.capital.donors[k];
                let delta = if dn.honesty >= 12.0 {
                    -0.06 * sev
                } else if dn.affinity >= 0.7 && dn.honesty < 10.0 {
                    0.03 * sev
                } else {
                    -0.02 * sev
                };
                let b = dn.bond_mut(me as u32);
                b.warmth = (b.warmth + delta).clamp(0.0, 1.0);
            }
        }
    }
    // A warning letter alone is no cause to call you in.
    if p.weight() <= 0.0 || commission && !fined {
        return;
    }
    let mut s = Scene::new(Kind::Compliance, w.today, "Your athletic director wants to see you");
    s.b = DECISION;
    s.a = c as u64;
    s.stops = true;
    s.team = Some(team);
    s.place = "The athletic director's office, 4:00 PM".into();
    s.who.push(Who::Cast(CastRef::new(team, cast::boss_role(team), 0).token()));
    scene::add(w, s);
}

/// The coaches who could coach your games while you sit: your
/// coordinators, then your best position coach.
fn candidates(w: &World, j: usize) -> Vec<usize> {
    let prog = &w.programs[j];
    let mut v: Vec<usize> = [prog.oc, prog.dc].into_iter().flatten().collect();
    if let Some(b) = prog
        .position_coaches
        .iter()
        .copied()
        .flatten()
        .filter(|c| !v.contains(c))
        .max_by(|&a, &b| w.coaches[a].reputation.same_cmp(&w.coaches[b].reputation))
    {
        v.push(b);
    }
    v.retain(|&c| !crate::world::folk::you::away(w, c));
    v.truncate(3);
    v
}

/// The ruling's suspension of you in a case: its place in the penalties
/// and the games.
fn your_games(w: &World, c: u32) -> Option<(usize, u8)> {
    let me = your_coach(w);
    w.infractions.cases[c as usize].penalties.iter().enumerate().find_map(|(n, p)| match p {
        // One that names no man (an older file) sits the head coach.
        Penalty::Suspension { games, coach, by: suspension::By::Ruling, .. } if coach.is_none() || *coach == me => {
            Some((n, *games))
        }
        _ => None,
    })
}

fn open_decision(w: &mut World, s: &mut Scene) {
    let c = s.a as u32;
    let Some(team) = s.team else { return s.end() };
    let Team::College(j) = team else { return s.end() };
    if w.programs[j].head_coach != your_coach(w) {
        s.narrate("You are no longer its head coach.");
        return s.end();
    }
    let boss = office_talk::cast_them(w, CastRef::new(team, cast::boss_role(team), 0));
    let bname = crate::world::folk::persona::talk::channels::name(w, boss);
    let ruling = w.infractions.cases[c as usize].ruling.clone();
    let whose = if super::commission_seat::its(w, c) { "the Commission's ruling" } else { "the committee's decision" };
    s.them(&bname, format!("Coach, you've seen {whose}. {ruling}"), None);
    let p = your_part(w, c);
    let words = if p.lied {
        "It says you misled the investigators. That goes to the heart of your contract."
    } else if p.own {
        "It names you for what you did yourself. Our contracts call a finding like that cause."
    } else if p.knew {
        "It says you knew. Our contracts call a finding like that cause."
    } else {
        "It holds you responsible for your staff. The president and I have to decide where we go from here."
    };
    s.them(&bname, words, None);
    let ad = crate::world::pronoun::of(w, boss);
    s.pick(
        641,
        "\"I'll give back a tenth of my pay for the rest of my deal.\"",
        "Give back pay",
        "calm",
        &format!("It costs you a tenth of your salary from here on, and it shows {} you own it.", ad.him()),
    );
    s.pick(
        642,
        "\"I'll stand on my record.\"",
        "Stand on your record",
        "firm",
        &format!("{} decides on what's in front of {}.", ad.he_cap(), ad.him()),
    );
}

fn answer_decision(w: &mut World, s: &mut Scene, code: u32) {
    let c = s.a as u32;
    let Some(Team::College(j)) = s.team else { return s.end() };
    if (651..=653).contains(&code) {
        let list = candidates(w, j);
        if let Some(&man) = list.get((code - 651) as usize)
            && let Some((n, _)) = your_games(w, c)
            && let Penalty::Suspension { interim, .. } = &mut w.infractions.cases[c as usize].penalties[n]
        {
            *interim = Some(man);
            s.outcome.push(format!("{} coaches your games while you sit.", w.coaches[man].name));
        }
        return s.end();
    }
    if code == 659 {
        s.outcome.push("Your athletic director names the interim.".into());
        return s.end();
    }
    let gave = code == 641;
    if gave {
        give_back(w, c);
        s.outcome.push("You give back a tenth of your pay for the rest of your deal.".into());
    }
    let team = Team::College(j);
    let boss = office_talk::cast_them(w, CastRef::new(team, cast::boss_role(team), 0));
    let bname = crate::world::folk::persona::talk::channels::name(w, boss);
    match ad_read(w, c) {
        Read::Fired => {
            s.them(&bname, "I'm sorry, Coach. We're letting you go for cause.", None);
            s.outcome.push("You are fired for cause: the school owes you nothing on your deal.".into());
            return s.end();
        }
        Read::AtSeasonEnd => {
            s.them(&bname, "Finish the season. After it, we're parting ways, for cause.", None);
            s.outcome.push("You coach out the season; then you are out, for cause.".into());
            return s.end();
        }
        Read::Kept => {
            s.them(&bname, "You keep your job. Don't make me regret it.", None);
        }
    }
    let list = candidates(w, j);
    match your_games(w, c) {
        Some((_, games)) if !list.is_empty() => {
            s.them(
                &bname,
                format!("Who coaches your {} while you sit?", crate::world::folk::noun(games as i64, "game")),
                None,
            );
            for (i, &man) in list.iter().enumerate() {
                let role = w.coaches[man].job.map_or("coach", |jb| jb.role.name());
                s.pick(
                    651 + i as u32,
                    format!("\"{}, our {}.\"", w.coaches[man].name, crate::text::lower(role)),
                    "Name him",
                    "calm",
                    "He calls your games and runs the week while you are out.",
                );
            }
            s.pick(659, "\"Your call.\"", "Leave it to the AD", "calm", "Your athletic director names the interim.");
        }
        _ => s.end(),
    }
}

/// A tenth of your pay back for the rest of your deal: your boss's trust.
fn give_back(w: &mut World, c: u32) {
    let Some(me) = your_coach(w) else { return };
    if let Some(k) = w.coaches[me].contract.as_mut() {
        k.salary *= 1.0 - GIVE_BACK;
    }
    yours_mut(w, c).gave_back = true;
    if let Some(t) = Team::seat(w) {
        let boss = crate::world::folk::boss::boss(w, t).key();
        w.folk.mine.nudge(boss, GAVE_TRUST);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Read {
    Kept,
    Fired,
    AtSeasonEnd,
}

/// Your athletic director's read of a finding as cause: by your part and
/// the level, their trust in you and your last season, and the pay you gave
/// back (keyed to the case). In season the firing waits for the NCAA's
/// December step, as a show-caused man's does.
fn ad_read(w: &mut World, c: u32) -> Read {
    let Some(me) = your_coach(w) else { return Read::Kept };
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return Read::Kept };
    if w.programs[j].head_coach != Some(me) || yours(w, c).is_some_and(|y| y.fired.is_some()) {
        return Read::Kept;
    }
    let p = your_part(w, c);
    let mut x = fire_base(&p);
    if x <= 0.0 {
        return Read::Kept;
    }
    let t = crate::world::folk::boss::trust(w, Team::College(j)) as f64;
    let wp = w.programs[j].seasons.last().map_or(0.5, |s| s.wins as f64 / (s.wins + s.losses).max(1) as f64);
    x *= (1.6 - 1.2 * t).clamp(0.4, 1.6) * (1.3 - 0.6 * wp).clamp(0.7, 1.3);
    if yours(w, c).is_some_and(|y| y.gave_back) {
        x *= GAVE_READ;
    }
    if key_uniform(seed(w, 0x40), c as u64) >= x.min(0.95) {
        return Read::Kept;
    }
    let today = w.today;
    yours_mut(w, c).fired = Some(today);
    let y = &w.dates;
    if today >= y.fall_camp && today < y.fbs_regular_end {
        return Read::AtSeasonEnd;
    }
    fire(w, c);
    Read::Fired
}

/// You are let go for cause: no buyout, the job opens.
fn fire(w: &mut World, c: u32) {
    let Some(me) = your_coach(w) else { return };
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return };
    yours_mut(w, c).out = true;
    if w.programs[j].head_coach != Some(me) || crate::world::front_office::market::spared(w, me, FIRED) {
        return;
    }
    let name = w.coaches[me].name.clone();
    let school = w.program_name(j).to_string();
    crate::world::staff::leave(w, me, FIRED);
    let prestige = crate::world::staff::employer_prestige(w, Employer::College(j));
    crate::world::staff::schedule_search(
        w,
        crate::world::staff::Opening { employer: Employer::College(j), role: Role::HeadCoach, prestige },
    );
    let e = Event::new(
        w.today,
        Level::College,
        CalKind::News,
        Loudness::Medium,
        format!("{school} fires head coach {name} for cause after {}'s findings.", asker(w, c)),
    )
    .program(j);
    w.calendar.post(e);
}

/// The NCAA's December step: a firing for cause your athletic director
/// decided in season takes effect.
pub(crate) fn sweep(w: &mut World) {
    let due: Vec<u32> = (0..w.infractions.cases.len() as u32)
        .filter(|&c| yours(w, c).is_some_and(|y| y.fired.is_some() && !y.out))
        .collect();
    for c in due {
        fire(w, c);
    }
}

// --- The scenes ---------------------------------------------------------------------------------

/// Who is across the table: your director of compliance, the investigator,
/// or your athletic director.
pub fn across(w: &World, s: &Scene) -> Option<Them> {
    let team = s.team.or(Team::seat(w))?;
    if super::school_seat::mine(s.b) {
        return Some(super::school_seat::principal(w, team));
    }
    if super::club_seat::mine(s.b) {
        return Some(super::club_seat::owner(w, team));
    }
    match s.b {
        INTERVIEW => Some(investigator(s.a as u32)),
        DECISION => Some(office_talk::cast_them(w, CastRef::new(team, cast::boss_role(team), 0))),
        _ => rules::director(w, team),
    }
}

/// The picks that can't be undone (a report, a word to the staff, your
/// answers, the path, your offer): a typed line that reaches one is asked
/// about first.
const FINAL: [u32; 25] = [
    601, 602, 603, 604, 612, 621, 622, 623, 631, 632, 641, 642, 701, 702, 703, 704, 711, 712, 713, 721, 722, 811, 812,
    821, 822,
];

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    match s.b {
        b if super::school_seat::mine(b) => super::school_seat::open(w, s),
        b if super::club_seat::mine(b) => super::club_seat::open(w, s),
        b if super::commission_seat::mine(b) => super::commission_seat::open(w, s),
        BRING => open_bring(w, s),
        INQUIRY => open_inquiry(w, s),
        INTERVIEW => open_interview(w, s),
        ALLEGATIONS => open_allegations(w, s),
        _ => open_decision(w, s),
    }
    for p in &mut s.picks {
        if FINAL.contains(&p.code) || super::commission_seat::FINAL.contains(&p.code) {
            p.kind = scene::PickKind::Final;
        }
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32) {
    match s.b {
        b if super::school_seat::mine(b) => super::school_seat::answer(w, s, code),
        b if super::club_seat::mine(b) => super::club_seat::answer(w, s, code),
        b if super::commission_seat::mine(b) => super::commission_seat::answer(w, s, code),
        BRING => answer_bring(w, s, code),
        INQUIRY => answer_inquiry(w, s, code),
        INTERVIEW => answer_interview(w, s, code),
        ALLEGATIONS => answer_allegations(w, s, code),
        _ => answer_decision(w, s, code),
    }
}

/// Handed on or not answered in time: your director takes the break to the
/// athletic director, who reports it; nobody tells the staff anything; you
/// sit for the interview with the school's counsel and answer what is
/// asked; the school agrees to the facts; your boss decides on the
/// findings alone and names the interim.
pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    let c = s.a as u32;
    match s.b {
        b if super::school_seat::mine(b) => super::school_seat::hand(w, s),
        b if super::club_seat::mine(b) => super::club_seat::hand(w, s),
        b if super::commission_seat::mine(b) => super::commission_seat::hand(w, s),
        BRING => {
            let n = s.a as usize;
            if w.infractions.leads.get(n).is_some_and(|l| l.office == Some(Verdict::Yours)) {
                let to = reports_to(w, &w.infractions.acts[w.infractions.leads[n].act as usize]);
                report(w, n);
                s.outcome.push(format!("Your director took it to the athletic director, who reported it to {to}."));
            }
        }
        INQUIRY => s.outcome.push("Nobody tells the staff anything: each man answers as he would.".into()),
        INTERVIEW => {
            let said = yours(w, c).and_then(|y| y.said);
            let again = said == Some(Said::Refused) && suspension::must_answer(w, c);
            if stage_of(w, c) == Some(Stage::Investigation) && plays(w, c) && (said.is_none() || again) {
                yours_mut(w, c).said = Some(Said::Truth);
                suspension::answered(w, c);
                s.outcome.push("You sat for it with the school's counsel and answered what was asked.".into());
            }
        }
        ALLEGATIONS => {
            if stage_of(w, c) == Some(Stage::Allegations) && plays(w, c) && yours(w, c).is_none_or(|y| y.path.is_none())
            {
                let p = agree(w);
                yours_mut(w, c).path = Some(p);
                s.outcome.push("The school agrees to the facts.".into());
            }
        }
        _ => {
            if s.step == 0 && plays(w, c) {
                match ad_read(w, c) {
                    Read::Fired => s.outcome.push("You are fired for cause.".into()),
                    Read::AtSeasonEnd => {
                        s.outcome.push("You coach out the season; then you are out, for cause.".into())
                    }
                    Read::Kept => s.outcome.push("You keep your job.".into()),
                }
            }
        }
    }
    s.handed = Some("nobody".into());
}

/// Whether a meeting whose talk you end without an answer waits for you
/// once more: one you hadn't answered at all, the first time (`Scene.c`
/// marks the second). Proposed, not confirmed.
pub fn can_wait(s: &Scene) -> bool {
    s.step == 0 && s.c == 0
}

/// You ended the talk without an answer: the same meeting tomorrow, once.
/// A question put off for good would leave the lead, the interview or the
/// path without an answer, so the next one unanswered goes as a meeting
/// you never held does (`hand`). False when it won't wait.
pub(crate) fn put_off(w: &mut World, s: &Scene) -> bool {
    if !can_wait(s) {
        return false;
    }
    let mut n = Scene::new(Kind::Compliance, w.today.add(1), s.title.clone());
    (n.a, n.b, n.c, n.team, n.stops) = (s.a, s.b, 1, s.team, s.stops);
    (n.place, n.who) = (s.place.clone(), s.who.clone());
    if s.b == INTERVIEW {
        yours_mut(w, s.a as u32).interview = Some(n.date);
    }
    scene::add(w, n);
    true
}

/// The words a handoff shows (`handoff::label`): the button, what happens
/// if you don't, what holding it gets you, and its word and line.
pub fn hand_words(b: u64) -> [&'static str; 5] {
    match b {
        b if super::school_seat::mine(b) => super::school_seat::hand_words(b),
        b if super::club_seat::mine(b) => super::club_seat::hand_words(b),
        b if super::commission_seat::mine(b) => super::commission_seat::hand_words(b),
        BRING => [
            "Let your director take it to the AD",
            "Your director takes it to the athletic director, who reports it.",
            "The call on what happens to it, and to the man who did it.",
            "Your call",
            "Report it, handle it inside or sit on it: as head coach, it's yours.",
        ],
        INQUIRY => [
            "Leave it to the lawyers",
            "Nobody tells the staff anything: each man answers as he would.",
            "What your staff hears from you before the interviews.",
            "Your word",
            "What you tell your staff before the interviews.",
        ],
        INTERVIEW => [
            "Sit with the school's counsel",
            "You answer the investigator's questions with the school's counsel beside you.",
            "Your own answers, face to face with the investigator.",
            "Your answers",
            "What you tell the investigators is yours to say.",
        ],
        ALLEGATIONS => [
            "Let the school agree",
            "The school agrees to the facts.",
            "The path: agree to the facts, or contest them at a hearing.",
            "Your path",
            "Agree, or contest it at a hearing.",
        ],
        _ => [
            "Let the AD decide",
            "Your athletic director decides on the findings alone and names the interim.",
            "Your case to your boss, and who coaches your games while you sit.",
            "Your say",
            "What you offer first, and who coaches your games while you sit.",
        ],
    }
}

/// What the people across know of the case (live talks: `Topic::Case`):
/// the investigator, the case they're on; your director, the case open at
/// your program or the last break the office brought you.
pub fn knows(w: &World, him: Them, topic: Topic) -> Vec<Known> {
    if topic != Topic::Case {
        return Vec::new();
    }
    let case_of = |him: Them| match him {
        Them::Drawn(WhoKind::Compliance, k) => investigator_case(k),
        _ => None,
    };
    let team = Team::seat(w);
    let (body, place) = match team {
        Some(Team::High(_)) => ("the state association", "program"),
        Some(Team::Nfl(_)) => ("the league office", "club"),
        _ => ("the NCAA", "program"),
    };
    // A high school's principal knows what its athletic office found, a
    // club's owner what the league called about.
    let office = match team {
        Some(t @ Team::High(_)) => super::school_seat::principal(w, t) == him,
        Some(t @ Team::Nfl(_)) => super::club_seat::owner(w, t) == him,
        t => rules::director(w, t.unwrap_or(Team::College(usize::MAX))) == Some(him),
    };
    // An athletic director hears from the NCAA too.
    let ad = matches!(team, Some(t @ Team::College(_))
        if office_talk::cast_them(w, CastRef::new(t, cast::boss_role(t), 0)) == him);
    let words = if let Some(c) = case_of(him) {
        w.infractions.cases.get(c as usize).map(|_| format!("{} is looking into {}", asker(w, c), case_words(w, c)))
    } else if office || ad {
        let at = super::your_org(w);
        let open = w.infractions.open.iter().copied().rev().find(|&c| Some(w.infractions.cases[c as usize].at) == at);
        match open {
            Some(c) => Some(format!(
                "{} has a case open at the {place}: {}",
                if super::commission_seat::its(w, c) { asker(w, c) } else { body },
                case_words(w, c)
            )),
            // What the office found is the director's to bring you.
            None if ad => None,
            None => w
                .infractions
                .leads
                .iter()
                .rev()
                .find(|l| l.office.is_some() && Some(w.infractions.acts[l.act as usize].at) == at)
                .map(|l| format!("the office found this: {}", act_words(w, &w.infractions.acts[l.act as usize]))),
        }
    } else {
        None
    };
    words
        .map(|words| {
            vec![Known {
                topic,
                about: None,
                from: Source::Job,
                eye: 16.0,
                point: None,
                says: Vec::new(),
                words,
                sure: 0.9,
                day: None,
            }]
        })
        .unwrap_or_default()
}
