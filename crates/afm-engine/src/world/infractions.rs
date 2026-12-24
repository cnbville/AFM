//! One store for infractions (lane IF1, `docs/design/infractions.md`): every
//! rule broken in the world is an act, stored once, and every time one comes
//! out it goes into a case, stored once, at every level. The rule book is
//! `calendar::infractions` (IF0); this is what happens under it.
//!
//! The pieces built before the design write here and read here:
//! - a rogue booster's payments (`ncaa`): one act each, hidden until the
//!   NCAA finds them, then one case with its penalties;
//! - your practice past the rules (`training::seat`): the week's breaches as
//!   one act, and the case when it is found out;
//! - C15 (`folk::backchannel`): going around a school to its star is a
//!   tampering act, a ghost transfer its own act, each with what came of it;
//!   a paid exit is an act where its era's rules make it one (a
//!   collective's premium on his NIL deal before the portal), yours and the
//!   AI's alike (`exit_rule`);
//! - C18: a transfer steered to your high school is an undue influence act,
//!   and the association's ruling a case;
//! - C19: talking terms before the window is a tampering act.
//!
//! Lane IF1 moves them and changes no result: the same rolls on the same
//! keys, the same penalties landing in the same systems (a program's
//! scholarships and postseason, a coach's show-cause, the sideline, the
//! books, the draft). Later lanes replace each flat roll (IF2 acts, IF3
//! knowers, IF5 the college case, IF7 the associations, IF8 the league).
//!
//! Lane IF8 gives the league office its desk (`league`): every lead on a
//! club, its investigation, its ruling by the policy and the commissioner's
//! appeal, and your part in one at your club (`club_seat`).
//!
//! Lane IF2 gives everyone else their acts (`acts`): donors who pay in
//! place of the rogue booster roll, staffs, players, families, agents,
//! NFL front offices and coaches and high school coaches, each by his
//! makeup, the pressure on him and the chance his era gives him.
//!
//! Lane IF3 gives every act its knowers (`knowers`): who did it, the other
//! side, anyone there and whoever was told, each keeping it or telling by
//! his reasons and his ties, and the paper trail, the press and the law
//! beside them. What comes out is a lead (`Lead`), kept here with its day,
//! its channel and who told.
//!
//! Lane IF6 gives you your part (`yours`): your own college acts on the
//! knowers like anyone's, your office's word when it finds a break (report
//! it, handle it inside or sit on it), the investigators' interviews, the
//! path you pick, who coaches your games while you sit, and your job after
//! a finding.
//!
//! Nothing is ever removed, so an act's or a case's number is its place in
//! its list.

pub mod acts;
pub mod arrive;
pub mod association;
pub mod case;
pub mod club_seat;
pub mod commission_seat;
pub mod heard;
pub mod knowers;
pub mod league;
pub mod office;
pub mod refused;
pub mod school_seat;
pub mod yours;

use crate::calendar::Date;
use crate::calendar::infractions::{Body, Pending, RuleId};
use crate::training::rules::Block;
use crate::world::World;
use crate::world::folk::network::Other;

/// Where an act happened and a case is brought: the program, the high
/// school or the club.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Org {
    Program(usize),
    School(usize),
    Club(usize),
}

/// Someone in an act or a case.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Party {
    /// The coach in your seat.
    You,
    /// A coach (`World::coaches`).
    Coach(usize),
    /// A player or a recruit, by his player id.
    Player(u32),
    /// A program's rogue booster (`ProgramEra::rogue`).
    Booster(usize),
    /// Someone from your network (`folk::network::Other`): a former player
    /// who trains kids, an agent, an athletic director.
    Contact(Other),
    /// A club's general manager (`World::nfl`).
    Gm(usize),
    /// A program's collective (`Program::collective`): the booster money
    /// that paid.
    Collective(usize),
    /// A donor who pays (Capital's `donors`, by his id; lane IF2).
    Donor(u32),
    /// A player's family (his parents or whoever decides for him), by the
    /// player's id.
    Family(u32),
    /// An agent (`World::market.agents`).
    Agent(usize),
    /// Someone on a staff the world doesn't keep by name.
    Aide(Org, Aide),
    /// One of your high school assistants (`seat::HsAssistant::key`): the
    /// world keeps him on your own staff only, as no coach of its own.
    Assistant(u64),
}

/// A staff job the world doesn't keep by name (lane IF2): the people a
/// case names by what they did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Aide {
    /// The recruiting staff (directors and their assistants).
    Recruiting,
    /// An analyst or a quality-control man.
    Analyst,
    /// The compliance office: the certification and the paperwork.
    Compliance,
    /// The equipment room and football operations.
    Equipment,
    /// The strength staff.
    Strength,
    /// An assistant coach on your high school staff, in files from before
    /// `Party::Assistant` named him.
    Assistant,
    /// A club's cap office (football administration).
    CapOffice,
}

/// The coach a party is, when it is one: a coach, or you as your coach
/// record (lane IF6: your acts are your coach's in a case).
pub fn coach_of(w: &World, p: Party) -> Option<usize> {
    match p {
        Party::Coach(c) => Some(c),
        Party::You => crate::world::folk::persona::makeup::your_coach(w),
        _ => None,
    }
}

/// One of your high school assistants is a coach of the world's from now on
/// (a head job elsewhere): what he did is that coach's.
pub(crate) fn now_coach(w: &mut World, who: u64, c: usize) {
    let (was, now) = (Party::Assistant(who), Party::Coach(c));
    for a in w.infractions.acts.iter_mut().filter(|a| a.by == was) {
        a.by = now;
    }
    for l in w.infractions.leads.iter_mut().filter(|l| l.teller == Some(was)) {
        l.teller = Some(now);
    }
}

/// What an act gained (lane IF2); its dollars are the act's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Gain {
    #[default]
    Nothing,
    /// A recruit who signed (or a free agent who agreed).
    Signed,
    /// A transfer who moved.
    Moved,
    /// An agent's client.
    Client,
    /// Practice past the rules.
    Hours,
    /// An edge on the field: signals, a hidden injury.
    Edge,
    /// Money for himself.
    Paid,
}

impl Gain {
    pub fn is_nothing(&self) -> bool {
        *self == Gain::Nothing
    }
}

fn yes() -> bool {
    true
}

fn is_true(b: &bool) -> bool {
    *b
}

/// How an act came out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Channel {
    /// The body's own investigators (the NCAA's enforcement staff, the
    /// association, the league office).
    Enforcement,
    /// Someone who knew went to the body (a player, a parent, a former
    /// assistant).
    Knower,
    /// Your own compliance office heard it.
    Office,
    /// A rival saw it and reported it.
    Rival,
    /// The press.
    Press,
    /// A record: a video, a filing, the portal's own record.
    Paper,
    /// Law enforcement: a criminal case, a state's gaming investigators
    /// (lane IF3).
    Law,
}

/// A knower's part in an act (lane IF3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Part {
    /// He did it, or set it up.
    Did,
    /// The other side, who gained by it: the recruit, his family, the client.
    Gained,
    /// He was there: the trainer who steered a boy, the agent at the table,
    /// a man in the room.
    There,
    /// He knew, or was told later.
    Knew,
    /// The school or club it was done against heard of it.
    Rival,
}

/// Someone who knows of an act beyond the act's own people (lane IF3):
/// drawn when it was kept (the head coach who knew, the rival who heard,
/// the men in the room, a donor's circle) or told by the man who did it or
/// the other side.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Knower {
    pub who: Party,
    pub part: Part,
}

/// An act that came out (lane IF3): the day, how and who told. The
/// bodies' cases take leads on (your office IF4, the college case IF5,
/// the associations IF7, the league office IF8); most die.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Lead {
    pub act: u32,
    pub day: Date,
    pub channel: Channel,
    /// The knower who told, when one did (none: the paper trail, the press
    /// on its own, the law).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teller: Option<Party>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<Part>,
    /// What the school did with a lead its compliance office heard (lane
    /// IF4, `office::hear`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub office: Option<Verdict>,
}

/// What a school did with a lead its compliance office heard (lane IF4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Verdict {
    /// Reported to the body: a Level III slip right away, a bigger break
    /// once the head coach said so.
    Reported,
    /// The head coach sat on it.
    Kept,
    /// At your place: it waits for you (lane IF6).
    Yours,
}

impl Lead {
    /// Whether it reached a body (`office::to_body`).
    pub fn to_body(&self) -> bool {
        office::to_body(self)
    }
}

/// Who judges a case: one of the rule book's bodies, or a court (C15: from
/// 2025 a school can sue over tampering).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Forum {
    Rules(Body),
    Court,
}

/// A rule broken by someone, stored once.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Act {
    pub rule: RuleId,
    /// The world's year (`World::year`) and the day, when it was kept (an
    /// act from an older file has no day).
    pub year: i32,
    pub date: Option<Date>,
    pub at: Org,
    pub by: Party,
    /// The other side: the recruit, the player, the agent.
    pub other: Option<Party>,
    /// Who was there on the staff: the head coach and the man closest to
    /// it (a recruit's position coach).
    pub head: Option<usize>,
    pub staff: Option<usize>,
    /// Anyone else who was in it: the trainer who steered a kid, the agent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub there: Vec<Party>,
    /// What it gained or cost in dollars.
    pub dollars: f64,
    /// What broke the rules, in plain words (practice: each breach).
    pub what: Vec<String>,
    /// How it came out, once it has.
    pub out: Option<Channel>,
    /// The case it is in, once there is one.
    pub case: Option<u32>,
    /// What it gained (lane IF2).
    #[serde(default, skip_serializing_if = "Gain::is_nothing")]
    pub gained: Gain,
    /// Meant, or a mistake (most Level III acts are mistakes). An older
    /// file's acts were all meant.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub willful: bool,
    /// The school or club it was done against: a rival whose player was
    /// contacted, the high school a boy was talked out of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub against: Option<Org>,
    /// An act that goes on (a scheme): whether it still does, and the last
    /// day it went on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub goes_on: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub through: Option<Date>,
    /// Who else knows (lane IF3, `knowers::draw`); the act's own people
    /// (`knowers::knowers`) are read from it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub knew: Vec<Knower>,
    /// The act a cover-up hides: a head coach who sat on what his office
    /// brought him (lane IF4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covers: Option<u32>,
    /// It went through a go-between, off the school's phones and books: a
    /// collective, an agent, a trainer or a former teammate (a transfer
    /// reached before the portal). No record or compliance office of the
    /// school's shows it; only someone in it can.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub go_between: bool,
}

impl Act {
    /// A new act, not found.
    pub fn new(w: &World, rule: RuleId, at: Org, by: Party) -> Act {
        Act {
            rule,
            year: w.year,
            date: Some(w.today),
            at,
            by,
            other: None,
            head: None,
            staff: None,
            there: Vec::new(),
            dollars: 0.0,
            what: Vec::new(),
            out: None,
            case: None,
            gained: Gain::Nothing,
            willful: true,
            against: None,
            goes_on: false,
            through: None,
            knew: Vec::new(),
            covers: None,
            go_between: false,
        }
    }
}

/// What a case cost, each landing in the system that carries it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Penalty {
    /// Scholarships and signees taken away, `a_season` each season through
    /// `until` (`ProgramEra::cut`, read by `ncaa::roster_limits`).
    Scholarships { total: u32, a_season: u32, until: i32 },
    /// No postseason through `until` (`ProgramEra::ban_until`).
    Postseason { years: u32, until: i32 },
    /// A show-cause order (`Coach::show_cause`): college jobs shut through
    /// `until`; `head` when he was the head coach.
    ShowCause { coach: usize, years: u32, until: i32, head: bool },
    /// A head coach out for the first `games` of a season, his interim on
    /// the sideline (filled in on September 1 of that season; `back_on`).
    /// An older file's are half a season. The suspension is the man's, as
    /// the NCAA writes it ("should he be employed at a member school"):
    /// `coach` sits where he is a college head coach that season, and a
    /// man who left the program takes it with him, so the coach hired in
    /// his place never sits for it (`suspensions`). None from an older
    /// file: the program's head coach sits, as before.
    Suspension {
        program: usize,
        season: i32,
        interim: Option<usize>,
        #[serde(default = "half_season")]
        games: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        coach: Option<usize>,
    },
    /// A fine: the school or club pays, or the man named.
    Fine { dollars: f64, who: Option<Party> },
    /// A pick forfeited in a draft.
    Pick { year: i32, round: u32 },
    /// Practices taken from a block of a season (`SeatTraining::lost`).
    Practices { block: Block, season: i32, lost: u16 },
    /// A player sits out (a high school transfer ruled undue influence).
    SitOut { player: u32 },
    /// A high school sanctioned by its association.
    Sanction,
    /// What a coach's name lost when it came out, before any ruling
    /// (reputation points).
    Standing { coach: Party, points: f64 },
    /// A lawsuit settled.
    Settlement { dollars: f64 },
    /// The program cuts its booster off.
    Disassociation,
    /// Probation through a day (lane IF5): a new case inside it is a
    /// repeat case.
    Probation { until: Date },
    /// Official visits cut: at most `cap` official visitors from `from` to
    /// `until`, the last year's less the cut (`case::visits_left`).
    Visits { cut: f32, cap: u32, from: Date, until: Date },
    /// No recruiting calls from `from` to `until` (`case::no_calls`).
    Calls { from: Date, until: Date },
    /// Wins vacated from a season (`ProgramSeason::vacated`; at a high
    /// school `HsSeason::vacated`).
    Vacated { season: i32, wins: u32 },
    /// A college or high school player ruled ineligible for games (through a
    /// day).
    Ineligible { player: u32, games: u8, through: Date },
    /// The College Sports Commission's warning letter.
    Warning,
    /// The College Sports Commission referred it to NCAA enforcement.
    Referral,
    /// A high school coach off the sideline through a day, wherever he
    /// coaches, or one of your assistants (lane IF7); ten games are a
    /// season.
    CoachOut { coach: Party, games: u8, until: Date },
    /// Games of this season forfeited: wins that count as losses, and as
    /// wins for the schools they beat (lane IF7).
    Forfeits { season: i32, wins: u32 },
}

fn half_season() -> u8 {
    6
}

/// The day a head coach suspended for a season's first `games` is back:
/// September 1 plus that many weeks (six games: October 12).
pub fn back_on(season: i32, games: u8) -> Date {
    Date::ymd(season, 9, 1).add(7 * games as i32 - 1)
}

/// One case, at any level: the acts in it, how they came out, who judges
/// it, when it opened and was decided, and what it cost.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Case {
    pub forum: Forum,
    pub at: Org,
    /// The world's year it opened, and the day (none from an older file).
    pub year: i32,
    pub opened: Option<Date>,
    /// The day of the ruling; none while it waits (or from an older file:
    /// `ruled` says whether it was ruled).
    pub decided: Option<Date>,
    pub ruled: bool,
    pub acts: Vec<u32>,
    pub channel: Channel,
    /// How it came out and the ruling, in plain words where the piece
    /// writes them.
    pub how: String,
    pub ruling: String,
    pub penalties: Vec<Penalty>,
    /// Against your team, in your seat: from the day it opened, or the day
    /// you took the job with it open (`arrive`).
    pub yours: bool,
    /// Its steps at the college desks (lane IF5): the stage, the path, the
    /// level and class, the factors and probation. None for the built
    /// pieces' own cases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Box<case::Steps>>,
    /// What today's rules made of an old ruling (`case::review`): its
    /// penalties above are what stands of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<Box<case::review::Outcome>>,
}

impl Case {
    /// A new case on the day, not yet ruled.
    pub fn new(w: &World, forum: Forum, at: Org, channel: Channel) -> Case {
        Case {
            forum,
            at,
            year: w.year,
            opened: Some(w.today),
            decided: None,
            ruled: false,
            acts: Vec::new(),
            channel,
            how: String::new(),
            ruling: String::new(),
            penalties: Vec::new(),
            yours: false,
            steps: None,
            review: None,
        }
    }

    /// Whether a review set its finding aside: it never counts as an
    /// earlier case.
    pub fn set_aside(&self) -> bool {
        self.review.as_ref().is_some_and(|r| r.set_aside)
    }

    /// Ruled today with these penalties.
    pub fn ruled(mut self, w: &World, penalties: Vec<Penalty>) -> Case {
        self.decided = Some(w.today);
        self.ruled = true;
        self.penalties = penalties;
        self
    }

    /// The main rule broken: the first act's.
    pub fn rule(&self, w: &World) -> Option<RuleId> {
        self.acts.first().map(|&a| w.infractions.acts[a as usize].rule)
    }

    /// Scholarships taken away in all.
    pub fn scholarships(&self) -> u32 {
        self.penalties.iter().map(|p| if let Penalty::Scholarships { total, .. } = p { *total } else { 0 }).sum()
    }

    /// Postseason years taken away.
    pub fn postseason_years(&self) -> u32 {
        self.penalties.iter().map(|p| if let Penalty::Postseason { years, .. } = p { *years } else { 0 }).sum()
    }

    /// The show-cause order: the coach, its years and whether he was the
    /// head coach.
    pub fn show_cause(&self) -> Option<(usize, u32, bool)> {
        self.penalties.iter().find_map(|p| match *p {
            Penalty::ShowCause { coach, years, head, .. } => Some((coach, years, head)),
            _ => None,
        })
    }

    /// Dollars in all its acts.
    pub fn dollars(&self, w: &World) -> f64 {
        self.acts.iter().map(|&a| w.infractions.acts[a as usize].dollars).sum()
    }
}

/// Every act and every case in the world.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Infractions {
    pub acts: Vec<Act>,
    pub cases: Vec<Case>,
    /// The pending real changes adopted (calendar topic 11's items 14 and
    /// 15, lane IF2; 13, lane IF5), each with the day it holds from.
    pub passed: Vec<(Pending, Date)>,
    /// Every act that came out through a knower, the paper trail, the press
    /// or the law, in the order it did (lane IF3).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub leads: Vec<Lead>,
    /// The leads the college desks have read (lane IF5); none in an older
    /// file, whose leads they leave as they were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read: Option<u32>,
    /// The cases still on their way (lanes IF5 and IF7).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub open: Vec<u32>,
    /// The leads the state associations have read (lane IF7); none in an
    /// older file, whose leads they leave as they were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heard: Option<u32>,
    /// The leads the league office has read (lane IF8); none in an older
    /// file, whose leads it leaves as they were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league: Option<u32>,
    /// What the associations' and the league's rulings hold today: coaches
    /// off the sideline, schools out of the playoffs, boys ineligible
    /// (lanes IF7 and IF8).
    pub held: association::Held,
    /// The deals NIL Go refused that someone still wants paid, and those
    /// before the neutral arbiter (`refused`).
    #[serde(skip_serializing_if = "refused::Store::is_empty")]
    pub refused: refused::Store,
    /// The rules its college cases were heard under (`case::review::RULES`);
    /// 0 in a file from before the number was kept.
    pub rules: u8,
    /// What the review of a world's old cases did, once it ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviewed: Option<case::review::Reviewed>,
}

impl Infractions {
    /// A new world's: every case under today's rules.
    pub fn new() -> Infractions {
        Infractions { rules: case::review::RULES, ..Default::default() }
    }
}

/// Whether a pending change was adopted and holds on a day.
pub fn passed(w: &World, p: Pending, d: Date) -> bool {
    w.infractions.passed.iter().any(|&(x, from)| x == p && from <= d)
}

/// Keeps an act with whoever else knows of it (lane IF3); its number.
pub fn act(w: &mut World, mut a: Act) -> u32 {
    let id = w.infractions.acts.len() as u32;
    a.knew = knowers::draw(w, &a, id);
    w.infractions.acts.push(a);
    id
}

/// Keeps a case over its acts: each goes into it, and one not out yet comes
/// out by the case's channel (a lead keeps its own). The case's number.
pub fn open(w: &mut World, mut c: Case, acts: &[u32]) -> u32 {
    let id = w.infractions.cases.len() as u32;
    for &a in acts {
        let x = &mut w.infractions.acts[a as usize];
        x.case = Some(id);
        x.out.get_or_insert(c.channel);
    }
    c.acts = acts.to_vec();
    w.infractions.cases.push(c);
    id
}

/// The acts of a rule at a place that are not in a case yet, in the order
/// they were kept.
pub fn hidden(w: &World, at: Org, rule: RuleId) -> impl Iterator<Item = (u32, &Act)> {
    w.infractions
        .acts
        .iter()
        .enumerate()
        .filter(move |(_, a)| a.at == at && a.rule == rule && a.case.is_none())
        .map(|(k, a)| (k as u32, a))
}

/// The cases at a place, in the order they opened.
pub fn cases_at(w: &World, at: Org) -> impl Iterator<Item = (u32, &Case)> {
    w.infractions.cases.iter().enumerate().filter(move |(_, c)| c.at == at).map(|(k, c)| (k as u32, c))
}

/// The NCAA's booster cases at a program (the rogue boosters', `ncaa`), in
/// the order they came.
pub fn booster_cases(w: &World, j: usize) -> impl Iterator<Item = &Case> {
    cases_at(w, Org::Program(j)).filter(|(_, c)| is_booster_case(w, c)).map(|(_, c)| c)
}

/// Whether a case is the NCAA's over a booster's payments.
pub fn is_booster_case(w: &World, c: &Case) -> bool {
    c.forum == Forum::Rules(Body::Ncaa) && c.rule(w) == Some(RuleId::RecruitInducement)
}

/// Whether an act is about practice past the rules, at any level.
pub fn practice_rule(r: RuleId) -> bool {
    matches!(r, RuleId::CountableHours | RuleId::HsPracticeDates | RuleId::NflPracticeLimits)
}

/// Your practice cases in every seat you held, in the order they came.
pub fn your_practice_cases(w: &World) -> impl Iterator<Item = &Case> {
    let you = |c: &Case| c.acts.first().is_some_and(|&k| w.infractions.acts[k as usize].by == Party::You);
    w.infractions.cases.iter().filter(move |c| c.yours && c.rule(w).is_some_and(practice_rule) && you(c))
}

/// The practice rule your level's book uses: the NCAA's countable hours,
/// the association's practice dates, the CBA's limits.
pub fn practice_rule_at(level: crate::calendar::Level) -> RuleId {
    match level {
        crate::calendar::Level::Nfl => RuleId::NflPracticeLimits,
        crate::calendar::Level::HighSchool => RuleId::HsPracticeDates,
        _ => RuleId::CountableHours,
    }
}

/// Where your seat is, as a place.
pub fn your_org(w: &World) -> Option<Org> {
    let s = w.seat?;
    match s.level {
        crate::calendar::Level::Nfl => s.nfl_team.map(Org::Club),
        crate::calendar::Level::HighSchool => s.program.map(Org::School),
        _ => s.program.map(Org::Program),
    }
}

/// The head coach suspensions for a season, each with the case, the
/// penalty's place in it, the program he sits at, the interim and the
/// games. A suspended man sits where he is a college head coach today; one
/// who is no college head coach sits nowhere (`Penalty::Suspension`).
pub fn suspensions(w: &World, season: i32) -> Vec<(usize, usize, usize, Option<usize>, u8)> {
    let mut v = Vec::new();
    for (k, c) in w.infractions.cases.iter().enumerate() {
        for (n, p) in c.penalties.iter().enumerate() {
            if let Penalty::Suspension { program, season: s, interim, games, coach } = *p
                && s == season
                && let Some(at) = coach.map_or(Some(program), |c| head_at(w, c))
            {
                v.push((k, n, at, interim, games));
            }
        }
    }
    v
}

/// The college program coach `c` is head coach of today.
pub(crate) fn head_at(w: &World, c: usize) -> Option<usize> {
    let j = w.coaches.get(c)?.job.as_ref()?;
    let super::coach::Employer::College(p) = j.employer else { return None };
    (j.role == super::coach::Role::HeadCoach && w.programs[p].head_coach == Some(c)).then_some(p)
}

/// A suspended head coach's games at a college pass on: from a stand-in who
/// left to the next man, or, with the head coach himself gone (`from` none),
/// to the interim for good, with nobody left to come back.
pub(crate) fn pass_games(w: &mut World, p: usize, from: Option<usize>, to: Option<usize>) {
    let season = w.dates.season;
    for (k, n, prog, i, games) in suspensions(w, season) {
        if prog == p
            && i.is_some()
            && (from.is_none() || i == from)
            && w.today < back_on(season, games)
            && let Penalty::Suspension { interim, .. } = &mut w.infractions.cases[k].penalties[n]
        {
            *interim = to;
        }
    }
}

/// A file from before the one store: what the built pieces kept in their
/// own lists moves here, in the order they kept it, so the world plays on
/// as it would have.
pub(crate) fn ensure(w: &mut World) {
    use crate::world::ncaa;
    // A file from before the college desks (lane IF5): its leads were read
    // by the pieces of their day, so the desks start after them.
    if w.infractions.read.is_none() {
        w.infractions.read = Some(w.infractions.leads.len() as u32);
    }
    // And one from before the state associations' desk (lane IF7).
    if w.infractions.heard.is_none() {
        w.infractions.heard = Some(w.infractions.leads.len() as u32);
    }
    // And one from before the league office's (lane IF8).
    let before_league = w.infractions.league.is_none();
    if before_league {
        w.infractions.league = Some(w.infractions.leads.len() as u32);
    }
    // The rogue boosters' payments not yet found, and their cases.
    for j in 0..w.programs.len() {
        let paid = std::mem::take(&mut w.programs[j].era.old_paid);
        let old = std::mem::take(&mut w.programs[j].era.old_cases);
        for c in old {
            let mut penalties = vec![Penalty::Scholarships {
                total: c.scholarships,
                a_season: c.scholarships.div_ceil(3),
                until: c.year + 3,
            }];
            if c.postseason_years > 0 {
                let years = c.postseason_years;
                penalties.push(Penalty::Postseason { years, until: c.year + years as i32 });
            }
            if let Some((coach, years, head)) = c.show_cause {
                penalties.push(Penalty::ShowCause { coach, years, until: c.year + years as i32, head });
            }
            penalties.push(Penalty::Disassociation);
            // The acts the case found: its money over its players.
            let n = c.players.max(1);
            let acts: Vec<u32> = (0..n)
                .map(|_| {
                    act(
                        w,
                        Act {
                            rule: RuleId::RecruitInducement,
                            year: c.year,
                            date: None,
                            at: Org::Program(j),
                            by: Party::Booster(j),
                            other: None,
                            head: None,
                            staff: None,
                            there: Vec::new(),
                            dollars: c.money / n as f64,
                            what: Vec::new(),
                            out: None,
                            case: None,
                            gained: Gain::Signed,
                            willful: true,
                            against: None,
                            goes_on: false,
                            through: None,
                            knew: Vec::new(),
                            covers: None,
                            go_between: false,
                        },
                    )
                })
                .collect();
            let case = Case {
                forum: Forum::Rules(Body::Ncaa),
                at: Org::Program(j),
                year: c.year,
                opened: None,
                decided: None,
                ruled: true,
                acts: Vec::new(),
                channel: Channel::Enforcement,
                how: String::new(),
                ruling: String::new(),
                penalties,
                yours: false,
                steps: None,
                review: None,
            };
            open(w, case, &acts);
        }
        for p in paid {
            ncaa::keep_payment(
                w,
                j,
                Party::Booster(j),
                p.year,
                None,
                p.player,
                p.amount,
                p.head_coach,
                p.position_coach,
            );
        }
    }
    // A booster's payment kept before lane IF2 gained a signee.
    for a in &mut w.infractions.acts {
        if a.rule == RuleId::RecruitInducement && matches!(a.by, Party::Booster(_)) && a.gained == Gain::Nothing {
            a.gained = Gain::Signed;
        }
    }
    // Your practice cases.
    let old = std::mem::take(&mut w.training.old_cases);
    if !old.is_empty() {
        let at = your_org(w).unwrap_or(Org::Program(usize::MAX));
        let rule = w.seat.map_or(RuleId::CountableHours, |s| practice_rule_at(s.level));
        for c in old {
            let mut a = Act::new(w, rule, at, Party::You);
            a.year = c.date.year();
            a.date = Some(c.week);
            a.what = c.what;
            let id = act(w, a);
            let mut case = Case::new(w, practice_forum(rule), at, Channel::Knower);
            case.year = c.date.year();
            case.opened = Some(c.date);
            case.decided = Some(c.date);
            case.ruled = true;
            case.how = c.how;
            case.ruling = c.penalty;
            case.yours = true;
            open(w, case, &[id]);
        }
    }
    // C19's leaks waiting on the league.
    let leaks = std::mem::take(&mut w.folk.backchannel.old_cases);
    for (t, year) in leaks {
        let mut a = Act::new(w, RuleId::NflTampering, Org::Club(t), Party::You);
        a.year = year;
        a.date = None;
        let id = act(w, a);
        let mut case = Case::new(w, Forum::Rules(Body::League), Org::Club(t), Channel::Press);
        case.year = year;
        case.opened = None;
        case.yours = true;
        open(w, case, &[id]);
    }
    // A leak that waited for the old June ruling goes to the league's desk.
    if before_league {
        league::waiting(w);
    }
    let suspended = std::mem::take(&mut w.folk.backchannel.old_suspended);
    for (j, season, interim) in suspended {
        let mut a = Act::new(w, RuleId::GhostTransfer, Org::Program(j), Party::You);
        a.year = season - 1;
        a.date = None;
        let id = act(w, a);
        let mut case = Case::new(w, Forum::Rules(Body::Ncaa), Org::Program(j), Channel::Paper);
        case.year = season - 1;
        case.opened = None;
        case.ruled = true;
        case.yours = true;
        let coach = w.career.as_ref().map(|k| k.coach);
        case.penalties = vec![Penalty::Suspension { program: j, season, interim, games: half_season(), coach }];
        open(w, case, &[id]);
    }
}

/// Your week of practice past the rules, found out: the act (each breach
/// in plain words) and the case with its ruling, both kept on day `d`.
#[allow(clippy::too_many_arguments)]
pub fn keep_practice(
    w: &mut World,
    rule: RuleId,
    d: Date,
    what: Vec<String>,
    channel: Channel,
    how: String,
    ruling: String,
    penalties: Vec<Penalty>,
) -> u32 {
    let at = your_org(w).unwrap_or(Org::Program(usize::MAX));
    let mut a = Act::new(w, rule, at, Party::You);
    a.date = Some(d);
    a.what = what;
    let id = act(w, a);
    let mut case = Case::new(w, practice_forum(rule), at, channel);
    case.opened = Some(d);
    case.decided = Some(d);
    case.ruled = true;
    case.how = how;
    case.ruling = ruling;
    case.penalties = penalties;
    case.yours = true;
    open(w, case, &[id])
}

/// Who rules on a practice case: the body whose book holds the rule.
pub fn practice_forum(rule: RuleId) -> Forum {
    Forum::Rules(crate::calendar::infractions::rule(rule).body)
}
