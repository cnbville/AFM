//! Team rules and discipline (people topic 8), league discipline on the
//! real scale (final build P2) and rookie rituals (P8).
//!
//! Your rulebook: each rule with how strictly you enforce it. Violations
//! come from personality (professionalism most, then temper and ego), mood,
//! age and the room; a long strict list catches more players and wears on
//! veterans, a loose one lets small things grow into the off-field trouble
//! of topic 7. You hear of a violation only as well as your staff sees it.
//! Your answers stay within each level's real limits (the NFL's CBA
//! Article 42 fine schedule and four-week cap; college coaches can't fine;
//! high school within the school's code). Consistency is tracked: the star
//! held to the backup's rule, or not.
//!
//! AI teams' rules are drawn from their head coach (discipline and style)
//! when needed, never stored. Sizes no source publishes are Claude's picks
//! (proposed, not confirmed).

use super::captain::taken;
use super::scene::{self, Kind, Pick, Scene, Who};
use super::talks::{self, Reason};
use super::{Team, offfield, player_link};
use crate::calendar::{Date, Level, Loudness, Weekday};
use crate::player::{PlayingTime, Trait};
use crate::same::Same;
use crate::training::attend::rule;
use crate::world::classes::heed;
use crate::world::storylines::decided::{self, Why};
use crate::world::{Person, Stage, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RuleKind {
    Curfew,
    OnTime,
    Class,
    StudyHall,
    Weight,
    Dress,
    Phones,
    Social,
    DrugTests,
    Conduct,
    /// Grades and practice (talk direction TD13): a player behind in class
    /// sits practice, and games if you set it so, until academic support
    /// clears him at the weekly grade check (`grades_rule`). A policy, not
    /// a rule a player breaks.
    Grades,
    /// Lifts he has to be at. Broken only by his attendance record
    /// (`training::attend::rule`), never by a roll. Last, since open cases
    /// and scenes keep a rule by its place here.
    Lifts,
}

impl RuleKind {
    pub const ALL: [RuleKind; 12] = [
        RuleKind::Curfew,
        RuleKind::OnTime,
        RuleKind::Class,
        RuleKind::StudyHall,
        RuleKind::Weight,
        RuleKind::Dress,
        RuleKind::Phones,
        RuleKind::Social,
        RuleKind::DrugTests,
        RuleKind::Conduct,
        RuleKind::Grades,
        RuleKind::Lifts,
    ];
    pub fn name(self) -> &'static str {
        match self {
            RuleKind::Curfew => "Curfew",
            RuleKind::OnTime => "Being on time",
            RuleKind::Class => "Going to class",
            RuleKind::StudyHall => "Study hall",
            RuleKind::Weight => "Weight targets",
            RuleKind::Dress => "Dress and travel",
            RuleKind::Phones => "Phones in meetings",
            RuleKind::Social => "Social media",
            RuleKind::DrugTests => "Team drug testing",
            RuleKind::Conduct => "Conduct away from the facility",
            RuleKind::Grades => "Grades and practice",
            RuleKind::Lifts => "Showing up to lifts",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            RuleKind::Curfew => "In the hotel or at home by a set hour the night before games, and in camp.",
            RuleKind::OnTime => "Meetings, treatment and the bus. Five minutes early is on time.",
            RuleKind::Class => "Class checkers in the back row. Miss one, run in the morning.",
            RuleKind::StudyHall => "Required hours for freshmen and anyone under the line.",
            RuleKind::Weight => "Weigh-ins against the target the strength staff set.",
            RuleKind::Dress => "Suits on the road, team gear at the facility, no headphones off the bus.",
            RuleKind::Phones => "Phones away in meetings and the film room.",
            RuleKind::Social => "What players can post. A ban costs players NIL money from 2021.",
            RuleKind::DrugTests => "The program's own testing, beyond the NCAA's.",
            RuleKind::Conduct => "Bars, parties, the people they run with. The rule behind every other rule.",
            RuleKind::Grades => {
                "Behind in class, he sits practice until academic support clears him at the weekly grade check. The time goes to class and tutoring."
            }
            RuleKind::Lifts => {
                "The strength staff takes the roll. Strict brings you a man's second skipped lift in four weeks, firm his third, lenient his fourth, and one sooner (never his first) if you answered him for it lately. Sick, excused and voluntary lifts never count."
            }
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            RuleKind::Curfew => "curfew",
            RuleKind::OnTime => "late",
            RuleKind::Class => "class",
            RuleKind::StudyHall => "studyhall",
            RuleKind::Weight => "weight",
            RuleKind::Dress => "dress",
            RuleKind::Phones => "phones",
            RuleKind::Social => "social",
            RuleKind::DrugTests => "drugs",
            RuleKind::Conduct => "conduct",
            RuleKind::Grades => "grades",
            RuleKind::Lifts => "lifts",
        }
    }
    pub fn from_key(k: &str) -> Option<RuleKind> {
        RuleKind::ALL.iter().copied().find(|r| r.key() == k)
    }
    /// Whether a level has the rule: class and study hall at schools, the
    /// program's own drug testing in college.
    pub fn at(self, level: Level) -> bool {
        match self {
            RuleKind::Class | RuleKind::StudyHall | RuleKind::Grades => level != Level::Nfl,
            RuleKind::DrugTests => level == Level::College,
            _ => true,
        }
    }
    /// Whether a player can break it: the grades rule is a policy the
    /// grade check runs, never a break (TD13).
    pub fn broken(self) -> bool {
        self != RuleKind::Grades
    }
    /// Whether a break of it comes from the weekly roll on his makeup
    /// (`which`): a skipped lift comes from who was there.
    fn rolled(self) -> bool {
        self.broken() && self != RuleKind::Lifts
    }
    /// Class and study hall: what he does about it is on his attendance
    /// record (`world::classes`).
    pub fn school(self) -> bool {
        matches!(self, RuleKind::Class | RuleKind::StudyHall)
    }
    /// How serious a break of it is, 1 (small) to 3.
    fn weight(self) -> u8 {
        match self {
            RuleKind::Conduct | RuleKind::DrugTests => 3,
            RuleKind::Curfew | RuleKind::Class => 2,
            _ => 1,
        }
    }
    /// What a break looks like, in words.
    fn what(self, level: Level) -> &'static str {
        match self {
            RuleKind::Curfew => "missed curfew the night before the game",
            RuleKind::OnTime => "was late to the morning meeting",
            RuleKind::Class if level == Level::HighSchool => "skipped two classes this week",
            RuleKind::Class => "was reported missing from class by the checkers",
            RuleKind::StudyHall => "skipped his study hall hours",
            RuleKind::Weight => "came in over his target at the weigh-in",
            RuleKind::Dress => "showed up for the team flight in sweats",
            RuleKind::Phones => "was on his phone in the film room",
            RuleKind::Social => "posted something about the depth chart",
            RuleKind::DrugTests => "failed the team's drug test",
            RuleKind::Conduct => "was at a party the police broke up",
            RuleKind::Grades => "is behind in class",
            RuleKind::Lifts => "skipped a lift with no excuse",
        }
    }

    /// What he did, said to him across your desk: the idea a discipline
    /// meeting opens on (talk direction TD2; Claude's words, proposed, not
    /// confirmed).
    pub fn to_him(self, level: Level) -> &'static str {
        match self {
            RuleKind::Curfew => "You missed curfew the night before the game",
            RuleKind::OnTime => "You were late to the morning meeting",
            RuleKind::Class if level == Level::HighSchool => "You skipped two classes this week",
            RuleKind::Class => "The class checkers reported you missing",
            RuleKind::StudyHall => "You skipped your study hall hours",
            RuleKind::Weight => "You came in over your target at the weigh-in",
            RuleKind::Dress => "You showed up for the team flight in sweats",
            RuleKind::Phones => "You were on your phone in the film room",
            RuleKind::Social => "You posted something about the depth chart",
            RuleKind::DrugTests => "You failed the team's drug test",
            RuleKind::Conduct => "You were at a party the police broke up",
            RuleKind::Grades => "You're behind in class",
            RuleKind::Lifts => "You skipped a lift and had no excuse for it",
        }
    }
}

/// Your answer to a violation, within the level's limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Response {
    Talk,
    /// NFL only: a fine on the CBA schedule of the year.
    Fine,
    /// Extra conditioning or lost privileges (college and high school).
    Running,
    /// Benched for the first series or the start.
    BenchStart,
    /// Sits one game (an NFL deactivation).
    BenchGame,
    /// A team suspension of several games (NFL: unpaid, up to four weeks).
    Suspend(u8),
    /// Released (NFL) or dismissed (college, high school).
    Dismiss,
    /// The leadership council decides.
    Council,
    /// Out until you take him back or his case is settled (college and high
    /// school; talk facts lane L8).
    Indefinite,
    /// He plays while the courts, or the league, run their course (an
    /// arrest).
    Wait,
    /// Taken back from an indefinite suspension
    /// (`arrests::reinstate`).
    Reinstate,
}

impl Response {
    pub fn words(self, level: Level) -> String {
        match self {
            Response::Talk => "a talk and a warning".into(),
            Response::Fine => "a fine".into(),
            Response::Running => "early-morning running".into(),
            Response::BenchStart => "benched for the start".into(),
            Response::BenchGame if level == Level::Nfl => "deactivated for a game".into(),
            Response::BenchGame => "sat out a game".into(),
            Response::Suspend(n) => format!("suspended {n} game{}", if n == 1 { "" } else { "s" }),
            Response::Dismiss if level == Level::Nfl => "released".into(),
            Response::Dismiss => "dismissed from the team".into(),
            Response::Council => "handed to the leadership council".into(),
            Response::Indefinite => "suspended indefinitely".into(),
            Response::Wait if level == Level::Nfl => "left to the league".into(),
            Response::Wait => "left to the legal process".into(),
            Response::Reinstate => "reinstated".into(),
        }
    }
    /// Severity, 0 to 6.
    pub(crate) fn severity(self) -> u8 {
        match self {
            Response::Talk | Response::Council | Response::Wait | Response::Reinstate => 0,
            Response::Fine | Response::Running => 1,
            Response::BenchStart => 2,
            Response::BenchGame => 3,
            Response::Suspend(n) => 3 + n.min(3),
            Response::Indefinite => 4,
            Response::Dismiss => 6,
        }
    }
}

/// One ruling, kept to judge consistency (topic 8).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Ruling {
    pub date: Date,
    pub id: u32,
    pub kind: RuleKind,
    pub response: Response,
    /// A starter or a star at the time.
    pub star: bool,
    /// Games he had sat when you took him back from an indefinite suspension
    /// (`Response::Reinstate`).
    #[serde(default)]
    pub held: u8,
    /// His captaincy on top of it: 0 none, 1 for a game, 2 for the season
    /// (`captain::taken`).
    #[serde(default)]
    pub captain: u8,
}

/// What an answer of yours was over (`Rulebook::answers`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broke<'a> {
    /// A team rule. `held`: the games he had sat when you took him back
    /// (`Ruling::held`).
    Rule { kind: RuleKind, held: u8 },
    /// An arrest, or its court day. `held`: the games he had sat by then
    /// (`ArrestRuling::held`).
    Arrest { charge: &'a str, case: Date, court: bool, held: u8 },
}

/// One answer of yours to trouble, whichever list keeps it.
#[derive(Clone, Copy, Debug)]
pub struct Answer<'a> {
    pub date: Date,
    pub id: u32,
    pub response: Response,
    pub star: bool,
    pub over: Broke<'a>,
    /// His captaincy on top of it (`Ruling::captain`).
    pub captain: u8,
}

impl Answer<'_> {
    /// What you ruled, in words.
    pub fn words(&self, level: Level) -> String {
        taken::words(self.response, self.captain, level)
    }
}

/// A violation waiting on your answer.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Violation {
    pub id: u32,
    pub kind: RuleKind,
    pub date: Date,
    pub scene: u32,
    pub prior: u8,
}

/// Your rulebook (topic 8).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Rulebook {
    /// Each rule with its strictness: 1 lenient, 2 firm, 3 strict.
    pub rules: Vec<(RuleKind, u8)>,
    /// Your leadership council (player ids).
    pub council: Vec<u32>,
    /// Players you've warned, and when (a warning lowers his risk a while).
    pub warned: Vec<(u32, Date)>,
    pub rulings: Vec<Ruling>,
    /// Set by you at least once (a new job starts from a standard book).
    pub set: bool,
    /// Rookie rituals: 0 banned, 1 within limits, 2 the veterans' call.
    pub rituals: u8,
    /// Players you got help for after trouble, and when (talk facts lane
    /// L4: a little less risk of more trouble for a year).
    pub helped: Vec<(u32, Date)>,
    /// Your rulings on your players' arrests and on their court days (talk
    /// facts lane L8, `arrests.rs`).
    pub arrests: Vec<super::arrests::ArrestRuling>,
    /// The grades rule (TD13): you decide who sits from academic support's
    /// flags (true), or academic support pulls everyone she flags (false,
    /// the default).
    pub grades_you: bool,
    /// The men behind in class at the last grade check and not yet pulled
    /// (you decide who sits).
    pub flagged: Vec<u32>,
    /// The men sitting under the grades rule, and since when.
    pub held: Vec<(u32, Date)>,
    /// What tutoring has added to each held man's grades this term (the
    /// term's key and the lift), so it stops at `grades_rule::TERM_TOP`.
    pub tutored: Vec<(u32, (i32, u8), f64)>,
    /// The rule on lifts has its own line in this book. A book from before
    /// 2026-12-30 had them under being on time and gets one as strict as
    /// that (`after_load`).
    pub lifts: bool,
}

impl Rulebook {
    pub fn add(&mut self, k: RuleKind, strict: u8) {
        match self.rules.iter_mut().find(|x| x.0 == k) {
            Some(x) => x.1 = x.1.max(strict),
            None => self.rules.push((k, strict.clamp(1, 3))),
        }
    }
    pub fn set_rule(&mut self, k: RuleKind, strict: u8) {
        self.rules.retain(|x| x.0 != k);
        if strict > 0 {
            self.rules.push((k, strict.min(3)));
        }
        self.set = true;
        self.lifts |= k == RuleKind::Lifts;
    }
    pub fn strict(&self, k: RuleKind) -> u8 {
        self.rules.iter().find(|x| x.0 == k).map_or(0, |x| x.1)
    }
    /// Every ruling you made, on team rules and on arrests, oldest first.
    /// The two are kept in lists of their own; whoever reads what you ruled
    /// reads both here (before, the Rules tab, his record, his talks and
    /// his family read the team rules' list alone, so a ruling on an arrest
    /// showed nowhere).
    pub fn answers(&self) -> Vec<Answer<'_>> {
        self.answers_where(|_| true)
    }
    /// Your rulings on one man, oldest first.
    pub fn answers_on(&self, id: u32) -> Vec<Answer<'_>> {
        self.answers_where(|x| x == id)
    }
    fn answers_where(&self, who: impl Fn(u32) -> bool) -> Vec<Answer<'_>> {
        let rules = self.rulings.iter().filter(|r| who(r.id)).map(|r| Answer {
            date: r.date,
            id: r.id,
            response: r.response,
            star: r.star,
            over: Broke::Rule { kind: r.kind, held: r.held },
            captain: r.captain,
        });
        let arrests = self.arrests.iter().filter(|r| who(r.id)).map(|r| Answer {
            date: r.date,
            id: r.id,
            response: r.response,
            star: r.star,
            over: Broke::Arrest { charge: &r.charge, case: r.case, court: r.court, held: r.held },
            captain: r.captain,
        });
        let mut v: Vec<Answer> = rules.chain(arrests).collect();
        v.sort_by_key(|x| x.date);
        v
    }
    /// The whole book's weight: number of rules times strictness (the
    /// rules a player can break). Lifts were part of being on time, so their
    /// own line adds nothing.
    pub fn load(&self) -> f32 {
        self.rules.iter().filter(|x| x.0.rolled()).map(|x| x.1 as f32).sum()
    }
}

/// The standard book a new head coach walks in with, by level (the common
/// real set at firm strictness).
pub fn standard(level: Level) -> Rulebook {
    let mut b = Rulebook { rituals: 1, lifts: true, ..Default::default() };
    for k in
        [RuleKind::Curfew, RuleKind::OnTime, RuleKind::Weight, RuleKind::Conduct, RuleKind::Phones, RuleKind::Lifts]
    {
        b.add(k, 2);
    }
    if level != Level::Nfl {
        b.add(RuleKind::Class, 2);
        b.add(RuleKind::StudyHall, 1);
    }
    if level == Level::Nfl {
        b.add(RuleKind::Dress, 1);
    }
    b
}

/// An AI head coach's book (never stored): his discipline sets how many
/// rules and how strict; structure in his style adds more.
pub fn ai_book(w: &World, coach: usize, level: Level) -> Rulebook {
    let co = &w.coaches[coach];
    let d = co.measured().discipline;
    let strict = if d >= 14.0 {
        3
    } else if d >= 9.0 {
        2
    } else {
        1
    };
    let mut b = Rulebook::default();
    for (k, need) in [
        (RuleKind::OnTime, 0.0),
        (RuleKind::Curfew, 4.0),
        (RuleKind::Lifts, 4.0),
        (RuleKind::Conduct, 6.0),
        (RuleKind::Class, 6.0),
        (RuleKind::Weight, 8.0),
        (RuleKind::Phones, 11.0),
        (RuleKind::Dress, 13.0),
        (RuleKind::StudyHall, 12.0),
        (RuleKind::DrugTests, 14.0),
        (RuleKind::Social, 16.0),
    ] {
        if d >= need && k.at(level) {
            b.add(k, strict);
        }
    }
    b
}

/// The rules team `t` plays by and its head coach: yours your book, every
/// other team's its head coach's (`ai_book`), the standard one with nobody
/// in the job. Only the rules, none of what you ruled.
pub(crate) fn book_of(w: &World, t: Team) -> (Rulebook, Option<usize>) {
    let coach = t.head_coach(w).filter(|&c| c < w.coaches.len());
    let (level, yours) = (t.level(), &w.folk.rules);
    let run = Team::run(w) == Some(t);
    let book = match coach {
        _ if run && (yours.set || !yours.rules.is_empty()) => {
            Rulebook { rules: yours.rules.clone(), set: yours.set, lifts: yours.lifts, ..Default::default() }
        }
        Some(c) if !run => ai_book(w, c, level),
        _ => standard(level),
    };
    (book, coach)
}

/// A book from before lifts had their own rule: as strict on them as on
/// being on time, whose line named them.
pub(crate) fn after_load(w: &mut World) {
    let b = &mut w.folk.rules;
    if !b.lifts && !b.rules.is_empty() {
        let strict = b.strict(RuleKind::OnTime);
        if strict > 0 {
            b.add(RuleKind::Lifts, strict);
        }
        b.lifts = true;
    }
}

/// The CBA's fine for small offenses in a league year (Article 42: 2025's
/// $3,089 for being late or missing curfew, rising about 3% a year; before
/// the 2011 CBA the schedule was about $1,700).
pub fn nfl_fine(year: i32, kind: RuleKind) -> f64 {
    let base = 3089.0 * 1.03f64.same_powi(year - 2025);
    let k = match kind {
        RuleKind::Weight => 822.0 / 3089.0 * 3.0,
        RuleKind::Conduct => 4.0,
        // A missed workout, not a late one: $14,650 against $2,745 on the
        // 2020 schedule.
        RuleKind::Lifts => 14650.0 / 2745.0,
        _ => 1.0,
    };
    (base * k).max(1200.0).round()
}

/// Players sitting by your discipline: (player id, through date, why),
/// and a man held for grades when your grades rule covers games (TD13).
pub fn sitting(w: &World, id: u32, d: Date) -> bool {
    w.folk.out.iter().any(|x| x.0 == id && x.1 >= d)
        || w.folk.ai_out.get(&id).is_some_and(|&x| x >= d)
        || super::grades_rule::sits_games(w, id)
}

/// A sit your team gives (a suspension, a rest, an ineligibility at your
/// school): its row, and the team that gave it, so his time there ending
/// ends it (sanity check J4, `leaving::Sat`). A league's, the state's or
/// a family leave's row is pushed on its own: it goes with him.
pub(crate) fn sit(w: &mut World, id: u32, until: Date, why: String, team: Option<Team>) {
    w.folk.out.push((id, until, why));
    if let Some(t) = team.or(Team::seat(w)) {
        w.folk.leaving.sat.push(super::leaving::Sat { id, team: t, until: Some(until), games: 0 });
    }
}

/// Another team's own sit for its player (`ai_out`), with the team that
/// gave it (J4).
pub(crate) fn ai_sit(w: &mut World, id: u32, until: Date, team: Team) {
    w.folk.ai_out.insert(id, until);
    w.folk.leaving.sat.push(super::leaving::Sat { id, team, until: Some(until), games: 0 });
}

/// A club's own games on a pro's suspension count, kept apart from a
/// league's: released or traded, he owes the club none (J4).
pub(crate) fn club_sit(w: &mut World, i: usize, team: Team, games: u32) {
    let id = w.people[i].player.id;
    if let Some(c) = w.people[i].pro.as_mut() {
        c.suspended += games;
    }
    if let Some(x) = w.folk.leaving.sat.iter_mut().find(|x| x.id == id && x.team == team && x.until.is_none()) {
        x.games += games;
    } else {
        w.folk.leaving.sat.push(super::leaving::Sat { id, team, until: None, games });
    }
}

/// The day of a team's n-th next game (for a suspension): on the
/// schedule, or a guess at next season's before there is one.
pub(crate) fn after_games(w: &World, team: Team, n: u8) -> Date {
    super::offfield::last_day(w, team, w.today, n)
}

/// How likely a player is to break a rule this week (topic 8):
/// professionalism most, then temper and ego, his mood, his age and the
/// room; a warning lowers it for a while.
fn risk(w: &World, i: usize, book: &Rulebook, room: f32, base: f32) -> f32 {
    let p = &w.people[i];
    let t = &p.player.personality.traits;
    let z = |x: Trait| t.z(x) as f32;
    let warned = w.folk.rules.warned.iter().any(|x| x.0 == p.player.id && x.1.days_to(w.today) < 60);
    let age = p.player.age as f32;
    let f = (1.0 - 0.55 * z(Trait::Professionalism) + 0.25 * z(Trait::Temper) + 0.15 * z(Trait::Ego)
        - 0.35 * p.mood.min(0.0)
        + 0.25 * (p.mood < -0.3) as u8 as f32
        - 0.2 * room)
        .clamp(0.2, 3.0)
        * (1.0 - 0.03 * (age - 20.0)).clamp(0.6, 1.25)
        * if warned { 0.6 } else { 1.0 };
    // A high-need kid whose father figure left this year (coach and
    // player bonds, section 8).
    base * f * (0.6 + 0.12 * book.load()) * super::bonds::loss_risk(w, p.player.id)
}

/// Whether a team's level is in its rules season (camp to the bowls, and
/// spring practice, below the NFL).
fn rules_season(w: &World, level: Level, d: Date) -> bool {
    match level {
        Level::Nfl => d >= w.dates.veterans_report && d <= w.dates.super_bowl,
        _ => {
            d >= w.dates.fall_camp.add(-30) && d <= w.dates.bowl_season.1
                || (d >= w.dates.spring_practice.0 && d <= w.dates.spring_game)
        }
    }
}

/// Weekly break risk per player by level (proposed, not confirmed).
fn rules_base(level: Level) -> f32 {
    match level {
        Level::Nfl => 0.0016,
        Level::College => 0.0022,
        _ => 0.0026,
    }
}

/// Weekly (update 3, F18): every other team's players break their own head
/// coach's rules (`ai_book`), at the risk yours run; his staff sees them
/// as his discipline lets him, and he answers by his own standard: the
/// fair line for the offense and the record, a notch harder for a strict
/// coach and softer for a loose one, and a loose coach goes easier on a
/// star (proposed, not confirmed).
fn ai_week(w: &mut World, d: Date) {
    let seat = Team::run(w);
    let mut teams: Vec<Team> = Vec::new();
    if rules_season(w, Level::Nfl, d) {
        teams.extend((0..w.clubs.len()).map(Team::Nfl));
    }
    if rules_season(w, Level::College, d) {
        teams.extend((0..w.programs.len()).map(Team::College));
        teams.extend((0..w.high_schools.len()).map(Team::High));
    }
    let year = w.year;
    // Each team's week read on all cores (world speed lane): every roll is
    // keyed and nothing is written until all are read, then the acts go in
    // team order as before.
    use rayon::prelude::*;
    let world: &World = w;
    let mut acts: Vec<(Team, usize, RuleKind, Response)> =
        teams.par_iter().with_min_len(16).flat_map_iter(|&t| team_week(world, t, d, seat, year)).collect();
    // Skipped lifts, all year round: the winter's and the summer's count as
    // much as the season's.
    acts.extend(
        rule::reported(world, d)
            .into_iter()
            .filter(|x| Some(x.1) != seat && !dismissed(world, world.people[x.0].player.id, d))
            .map(|(i, t, _)| (t, i, RuleKind::Lifts, ai_answer(world, t, i, RuleKind::Lifts, year))),
    );
    for (t, i, kind, resp) in acts {
        let id = w.people[i].player.id;
        let level = t.level();
        // Lifts keep their own count (`rule::answers`), so they make no
        // other break's answer harder.
        if kind != RuleKind::Lifts {
            let e = w.folk.ai_priors.entry(id).or_insert((0, year));
            e.0 = if e.1 >= year - 1 { e.0.saturating_add(1) } else { 1 };
            e.1 = year;
        }
        let p = &mut w.people[i];
        p.mood = (p.mood - 0.05 * resp.severity() as f32 / 3.0).max(-1.0);
        if kind.school()
            && let Some(c) = t.head_coach(w)
        {
            heed::told(w, id, resp.severity(), c);
        }
        if kind == RuleKind::Lifts
            && let Some(c) = t.head_coach(w)
        {
            rule::told(w, id, resp.severity(), c);
        }
        let mut until = None;
        match resp {
            Response::Fine => {
                let fine = nfl_fine(year, kind);
                if let Some(c) = w.people[i].pro.as_mut() {
                    c.fined(year, fine);
                }
            }
            Response::BenchGame | Response::Suspend(_) => {
                let n = if let Response::Suspend(n) = resp { n } else { 1 };
                if level == Level::Nfl {
                    club_sit(w, i, t, n.min(4) as u32);
                    // Conduct detrimental to the team: out without pay.
                    if matches!(resp, Response::Suspend(_)) {
                        crate::world::pro::pay::sit_unpaid(w, i, n.min(4) as u32, w.today);
                    }
                    until = Some(after_games(w, t, n.min(4)));
                } else {
                    // His next games; a rule broken in the spring is
                    // answered in the spring.
                    until = offfield::near(w, t).then(|| offfield::sit(w, id, t, n, String::new()));
                }
            }
            Response::Dismiss => dismiss(w, i, t, "a violation of team rules"),
            _ => {}
        }
        // His stories hear it as they hear yours (J3): the public sees a
        // game or more and the start; the rest stays in the building.
        decided::ruled(w, t, id, resp, Why::Rule(kind), until);
        if (3..6).contains(&resp.severity()) {
            let p = &mut w.people[i];
            let age = p.row_age();
            let mut words = resp.words(level);
            if let Some(c) = words.get_mut(0..1) {
                c.make_ascii_uppercase();
            }
            let kind = crate::text::lower(kind.name());
            p.note_again(format!("{words} at {age} for a violation of team rules ({kind})."), || {
                format!("{words} again at {age} for a violation of team rules ({kind}).")
            });
        }
        // A captain may lose that too.
        if resp != Response::Dismiss {
            taken::ai(w, t, i, resp.severity() as i32, false);
        }
    }
    // Old records fade: a break two seasons back no longer counts.
    if d.weekday() == Weekday::Mon && w.folk.ai_priors.len() > 4096 {
        w.folk.ai_priors.retain(|_, x| x.1 >= year - 1);
    }
}

/// One team's week under its head coach's rules (`ai_week`): who broke
/// which rule and his answer, read from the world as it stands.
fn team_week(w: &World, t: Team, d: Date, seat: Option<Team>, year: i32) -> Vec<(Team, usize, RuleKind, Response)> {
    let mut acts = Vec::new();
    if Some(t) == seat {
        return acts;
    }
    let roster = t.roster(w);
    if roster.is_empty() {
        return acts;
    }
    let level = t.level();
    let coach = t.head_coach(w).filter(|&c| c < w.coaches.len());
    let book = coach.map_or_else(|| standard(level), |c| ai_book(w, c, level));
    let kinds: Vec<(RuleKind, u8)> = book.rules.iter().copied().filter(|x| x.0.at(level) && x.0.rolled()).collect();
    if kinds.is_empty() {
        return acts;
    }
    let disc = coach.map_or(10.0, |c| w.coaches[c].measured().discipline);
    let see = (0.45 + 0.025 * disc as f32).clamp(0.4, 0.95);
    let room = talks::team_mood(w, t);
    let base = rules_base(level);
    for i in roster {
        let id = w.people[i].player.id;
        if dismissed(w, id, d) {
            continue;
        }
        if super::roll(w, 0xA17E ^ d.0 as u64, id as u64) as f32 >= risk(w, i, &book, room, base) {
            continue;
        }
        if super::roll(w, 0xA180 ^ d.0 as u64, id as u64) as f32 > see {
            continue;
        }
        let u = super::roll(w, 0xA17F ^ d.0 as u64, id as u64) as f32;
        let Some(kind) = which(&w.people[i], level, &kinds, d, u) else { continue };
        acts.push((t, i, kind, ai_answer(w, t, i, kind, year)));
    }
    acts
}

/// How an AI head coach answers a break: the fair line for the offense and
/// his record, a notch harder for a strict coach and softer for a loose
/// one, and a loose coach goes easier on a star. For a skipped lift his
/// record is the times he has answered for lifts.
fn ai_answer(w: &World, t: Team, i: usize, kind: RuleKind, year: i32) -> Response {
    let level = t.level();
    let disc = t.head_coach(w).and_then(|c| w.coaches.get(c)).map_or(10.0, |c| c.measured().discipline);
    let id = w.people[i].player.id;
    let prior = match kind {
        RuleKind::Lifts => rule::answers(w, id),
        _ => w.folk.ai_priors.get(&id).filter(|x| x.1 >= year - 1).map_or(0, |x| x.0),
    };
    let shift = if disc >= 14.0 {
        1
    } else if disc <= 6.0 {
        -1
    } else {
        0
    };
    let soft = (disc < 12.0 && is_star(w, i)) as i32;
    let sev = (kind.weight() as i32 + prior.min(3) as i32 - 1 + shift - soft).clamp(0, 6);
    let resp = match sev {
        0 => Response::Talk,
        1 if level == Level::Nfl => Response::Fine,
        1 => Response::Running,
        2 => Response::BenchStart,
        3 => Response::BenchGame,
        4 => Response::Suspend(1),
        5 => Response::Suspend(2),
        // Released only for conduct or drugs; otherwise the longest
        // suspension.
        _ if level == Level::Nfl && !matches!(kind, RuleKind::Conduct | RuleKind::DrugTests) => Response::Suspend(3),
        _ => Response::Dismiss,
    };
    in_season(w, t, kind, resp)
}

/// A lift skipped in the winter is run off in the winter: with no game near
/// there is no start or game to take from him. A man who keeps at it is
/// suspended whatever the season.
fn in_season(w: &World, t: Team, kind: RuleKind, resp: Response) -> Response {
    match resp {
        Response::BenchStart | Response::BenchGame
            if kind == RuleKind::Lifts && t.level() != Level::Nfl && !offfield::near(w, t) =>
        {
            Response::Running
        }
        x => x,
    }
}

/// What your staff's standard is for a break of `kind` by a man with
/// `prior` breaks on record.
pub(crate) fn staff_standard(w: &World, team: Option<Team>, kind: RuleKind, prior: u8) -> Response {
    let level = team.map_or(Level::College, |t| t.level());
    let resp = staff_response(w.folk.rules.strict(kind) + prior, level);
    team.map_or(resp, |t| in_season(w, t, kind, resp))
}

/// Whether your staff can rule on this break by your book: what the book
/// gives for it is a talk, a fine or running, so he misses no snap over it
/// (delegation step 3). An arrest never is.
pub(crate) fn by_the_book(w: &World, s: &Scene) -> bool {
    s.kind == Kind::Discipline
        && s.b < super::arrests::ARREST
        && RuleKind::ALL.get(s.b as usize).is_some_and(|&k| {
            matches!(
                staff_standard(w, s.team, k, s.c.max(0) as u8),
                Response::Talk | Response::Fine | Response::Running
            )
        })
}

/// Which rule a man broke in the week before Monday `d`: by how strict the
/// book is on each (strict rules catch more). Class and study hall come
/// from his attendance record (`world::classes`): only a man who
/// skipped them broke those, the more the likelier. None when nothing in the
/// book fits him.
pub(crate) fn which(p: &Person, level: Level, kinds: &[(RuleKind, u8)], d: Date, u: f32) -> Option<RuleKind> {
    let (class, hall) = crate::world::classes::against_usual(p, d.add(-7));
    let weight = |&(k, s): &(RuleKind, u8)| {
        f32::from(s)
            * match k {
                RuleKind::Class if level != Level::Nfl => class as f32,
                RuleKind::StudyHall if level != Level::Nfl => hall as f32,
                _ => 1.0,
            }
    };
    let mut u = u * kinds.iter().map(weight).sum::<f32>();
    let mut last = None;
    for x in kinds.iter().filter(|x| weight(x) > 0.0) {
        last = Some(x.0);
        if u < weight(x) {
            break;
        }
        u -= weight(x);
    }
    last
}

/// A case whose meeting closed with no ruling gets a meeting again: before
/// 2026-12-10 a talk you ended without a ruling closed its meeting and sent
/// the ruling to your team rules, where none can be made (`again`), so the
/// case stayed open for good and held one of the three places that stop
/// your staff from catching a new break. A man dismissed meanwhile is off
/// the team: his case goes.
fn stranded(w: &mut World, team: Team, d: Date) {
    let lost: Vec<usize> = (0..w.folk.cases.len())
        .filter(|&k| {
            let sid = w.folk.cases[k].scene;
            !w.folk.scenes.iter().any(|s| s.id == sid && !s.done)
        })
        .collect();
    for k in lost.into_iter().rev() {
        let v = w.folk.cases[k].clone();
        let Some(i) = super::person(w, v.id).filter(|&i| team.roster(w).contains(&i) && !dismissed(w, v.id, d)) else {
            w.folk.cases.remove(k);
            continue;
        };
        let mut s = Scene::new(Kind::Discipline, d, format!("{} broke a team rule", w.people[i].name));
        s.a = v.id as u64;
        s.b = RuleKind::ALL.iter().position(|x| *x == v.kind).unwrap_or(0) as u64;
        s.c = v.prior as i64;
        s.stops = false;
        s.team = Some(team);
        s.place = "Your office".into();
        w.folk.cases[k].scene = scene::add(w, s);
    }
}

/// The team rules he has broken before on your watch, as your rulings have
/// them: taking a man back is no break of his.
pub(crate) fn breaks(w: &World, id: u32) -> u8 {
    breaks_where(w, id, |_| true)
}

/// `breaks` before a day.
pub(crate) fn breaks_before(w: &World, id: u32, d: Date) -> u8 {
    breaks_where(w, id, |x| x < d)
}

fn breaks_where(w: &World, id: u32, on: impl Fn(Date) -> bool) -> u8 {
    let broke = |r: &&Ruling| r.id == id && r.response != Response::Reinstate && on(r.date);
    w.folk.rules.rulings.iter().filter(broke).count().min(9) as u8
}

/// A ruling on a team rule goes on file (the newest 200).
pub(crate) fn keep(w: &mut World, r: Ruling) {
    let v = &mut w.folk.rules.rulings;
    v.push(r);
    if v.len() > 200 {
        v.remove(0);
    }
}

/// A break your staff saw waits for your ruling, in your office.
pub(crate) fn file_case(w: &mut World, team: Team, i: usize, kind: RuleKind, d: Date) -> u32 {
    let id = w.people[i].player.id;
    let prior = breaks(w, id);
    let name = w.people[i].name.clone();
    let mut s = Scene::new(Kind::Discipline, d, format!("{name} broke a team rule"));
    s.a = id as u64;
    s.b = RuleKind::ALL.iter().position(|x| *x == kind).unwrap_or(0) as u64;
    s.c = prior as i64;
    s.stops = false;
    s.team = Some(team);
    s.place = "Your office".into();
    let sid = scene::add(w, s);
    w.folk.cases.push(Violation { id, kind, date: d, scene: sid, prior });
    sid
}

/// The most cases your staff has waiting on you before it stops bringing
/// new ones.
const OPEN_CASES: usize = 3;

/// The men whose skipped lifts reach you this Monday, by how strict your
/// rule is (`training::attend::rule`), all year round.
fn your_lifts(w: &mut World, team: Team, d: Date) {
    for (i, t, _) in rule::reported(w, d) {
        let id = w.people[i].player.id;
        if w.folk.cases.len() >= OPEN_CASES {
            break;
        }
        if t == team && !dismissed(w, id, d) && w.folk.cases.iter().all(|v| v.id != id) {
            file_case(w, team, i, RuleKind::Lifts, d);
        }
    }
}

/// Whether you can take a man's skipped lift up under your team rules on
/// your own, before your staff would bring it to you: your team, a rule on
/// lifts in your book, a lift he skipped with no excuse and hasn't answered
/// for, and no case of his open.
pub fn can_take_up(w: &World, id: u32) -> Result<(Team, usize), String> {
    let team = Team::to_run(w, "The team's rules")?;
    let i = super::person(w, id)
        .filter(|&i| team.roster(w).contains(&i) && !dismissed(w, id, w.today))
        .ok_or("He isn't on your team.")?;
    if w.folk.rules.strict(RuleKind::Lifts) == 0 {
        return Err("Your rulebook has no rule on lifts.".into());
    }
    if w.folk.cases.iter().any(|v| v.id == id) {
        return Err("He already has a case waiting on your ruling.".into());
    }
    if !rule::unanswered(w, id) {
        return Err("He has no skipped lift left to answer for.".into());
    }
    Ok((team, i))
}

/// Takes it up: his discipline meeting, in your office.
pub fn take_up(w: &mut World, id: u32) -> Result<u32, String> {
    let (team, i) = can_take_up(w, id)?;
    let d = w.today;
    Ok(file_case(w, team, i, RuleKind::Lifts, d))
}

/// Weekly: your players break your rules, and your staff sees some of them.
fn your_week(w: &mut World, d: Date) {
    let Some(team) = Team::run(w) else { return };
    let level = team.level();
    if !w.folk.rules.set && w.folk.rules.rules.is_empty() {
        w.folk.rules = Rulebook { council: std::mem::take(&mut w.folk.rules.council), ..standard(level) };
    }
    stranded(w, team, d);
    your_lifts(w, team, d);
    if !rules_season(w, level, d) {
        return;
    }
    // Weekly base per player (proposed, not confirmed): about one break a
    // month on a hundred-man college roster with a firm standard book.
    let base = rules_base(level);
    let room = talks::team_mood(w, team);
    let book = w.folk.rules.clone();
    let roster = team.roster(w);
    // How much your staff sees (topic 8): your discipline and the position
    // coaches' relationships.
    let you =
        w.career.as_ref().map(|c| c.coach).and_then(|c| w.coaches.get(c)).map_or(10.0, |c| c.measured().discipline);
    let see = (0.45 + 0.025 * you as f32).clamp(0.4, 0.95);
    if w.folk.cases.len() >= OPEN_CASES {
        return;
    }
    for i in roster {
        let id = w.people[i].player.id;
        if dismissed(w, id, d) {
            continue;
        }
        let r = risk(w, i, &book, room, base);
        if super::roll(w, 0x7B1E ^ d.0 as u64, id as u64) as f32 >= r {
            continue;
        }
        // Which rule: weighted by the book (strict rules catch more).
        let kinds: Vec<(RuleKind, u8)> = book.rules.iter().copied().filter(|x| x.0.at(level) && x.0.rolled()).collect();
        let u = super::roll(w, 0x7B1F ^ d.0 as u64, id as u64) as f32;
        let Some(kind) = which(&w.people[i], level, &kinds, d, u) else { continue };
        let seen = super::roll(w, 0x7B20 ^ d.0 as u64, id as u64) as f32 <= see;
        if !seen {
            // Your staff missed it, but the teammates who were there know
            // (live talks v3, 3.1). Kept only: no roll and no number moves.
            super::persona::stores::record_unseen(w, i, kind, d);
            continue;
        }
        file_case(w, team, i, kind, d);
        if w.folk.cases.len() >= OPEN_CASES {
            break;
        }
    }
    // A long strict list wears on veterans (topic 8).
    if level == Level::Nfl && book.load() > 18.0 {
        for &i in &team.roster(w) {
            if w.people[i].player.age >= 28 {
                let p = &mut w.people[i];
                p.mood = (p.mood - 0.01 * (book.load() - 18.0) / 6.0).max(-1.0);
            }
        }
    }
    // A social media ban costs players NIL money from 2021 (topic 8/9).
    if level == Level::College
        && w.year >= 2021
        && book.strict(RuleKind::Social) >= 3
        && d.weekday() == Weekday::Mon
        && d.day() <= 7
    {
        for &i in &team.roster(w) {
            if w.people[i].player.personality.traits.get(Trait::Greed) >= 13.0 {
                talks::mood_event(w, w.people[i].player.id, Reason::Discipline, -0.04);
            }
        }
    }
}

fn violation_open(w: &mut World, s: &mut Scene) {
    let id = s.a as u32;
    let Some(i) = super::person(w, id) else {
        s.end();
        return;
    };
    let level = s.team.map_or(Level::College, |t| t.level());
    let kind = RuleKind::ALL[s.b as usize % RuleKind::ALL.len()];
    s.who.push(Who::Player(id));
    let p = &w.people[i];
    let star = is_star(w, i);
    // A skipped lift by the record: which one, and how many it makes.
    let lift = (kind == RuleKind::Lifts).then(|| rule::words(w, id, s.date)).flatten();
    s.narrate(format!(
        "Your staff tells you {} {}. {}",
        player_link(w, i),
        lift.as_deref().unwrap_or(kind.what(level)),
        match s.c {
            0 if lift.is_some() => "He hasn't been in your office for a broken rule before.".to_string(),
            1 if lift.is_some() => "He has been in your office for a broken rule once before.".to_string(),
            n if lift.is_some() => format!("He has been in your office for a broken rule {n} times before."),
            0 => "It's the first time.".to_string(),
            1 => "It's the second time this year.".to_string(),
            n => format!("It's the {} time.", ordinal(n as usize + 1)),
        }
    ));
    // The precedent: how you handled the same rule before, in this room
    // (a ruling at an earlier job is that room's, `job::this_job`).
    let before = |r: &&Ruling| {
        r.kind == kind && r.id != id && r.response != Response::Reinstate && super::job::this_job(w, r.date)
    };
    if let Some(r) = w.folk.rules.rulings.iter().rev().find(before) {
        let who = super::person(w, r.id).map_or_else(|| "a player".into(), |j| player_link(w, j));
        s.narrate(format!(
            "Last time someone broke it, {who} got {}. The room remembers.",
            taken::words(r.response, r.captain, level)
        ));
    }
    if star {
        s.narrate(format!(
            "He's a {} {}; the room is watching what you do.",
            if p.last_role == Some(PlayingTime::Starter) { "starter" } else { "big name" },
            p.player.position.name()
        ));
    }
    // Your own book's standard, as your staff would rule it (what handing
    // it to them does).
    let prior = s.c.max(0) as u8;
    let standard = staff_standard(w, s.team, kind, prior);
    s.narrate(format!("Your staff's standard for it: {}.", standard.words(level)));
    // He speaks before you rule (talk facts lane L8): he explains, plays
    // it down, denies it or owns it.
    speak_first(w, s, i);
    let due = rule_due(kind, prior);
    let fit = |r: Response, hint: &str| format!("{hint} {}", fit_words(r.severity() as i32 - due));
    let council = !w.folk.rules.council.is_empty();
    s.pick(500, "Talk to him and warn him", "Warn", "firm", &fit(Response::Talk, "The lightest touch."));
    match level {
        Level::Nfl => {
            // The schedule's fine, doubled for each break before (`apply`).
            let fine = nfl_fine(w.year, kind) * (1.0 + prior as f64);
            s.pick(
                501,
                format!("Fine him ({}, the CBA schedule)", crate::numbers::money_full(fine, 0)),
                "Fine",
                "firm",
                &fit(Response::Fine, "The standard answer in the league; warning letters come first for small things."),
            );
            s.pick(
                503,
                "Deactivate him for a game",
                "Bench",
                "firm",
                &fit(Response::BenchGame, "Counts as discipline under the CBA. The union is told."),
            );
            s.pick(
                504,
                "Suspend him two weeks for conduct detrimental",
                "Suspend",
                "fiery",
                &fit(Response::Suspend(2), "Unpaid. Inside the four-week cap."),
            );
            s.pick(
                507,
                "Suspend him six weeks",
                "Suspend",
                "fiery",
                &fit(
                    Response::Suspend(6),
                    "Past the CBA's four weeks: he files a grievance and an arbitrator may overturn it.",
                ),
            );
            s.pick(
                505,
                "Release him",
                "Dismiss",
                "fiery",
                &fit(Response::Dismiss, "Section 5's cap rules apply. Gone."),
            );
        }
        _ => {
            s.pick(
                502,
                "Five a.m. running and lost privileges",
                "Running",
                "firm",
                &fit(Response::Running, "The college and high school standard."),
            );
            s.pick(
                506,
                "Bench him for the start",
                "Bench",
                "firm",
                &fit(Response::BenchStart, "He plays, but everyone sees him on the sideline first."),
            );
            s.pick(503, "Sit him for the next game", "Bench", "firm", &fit(Response::BenchGame, "Real games missed."));
            s.pick(
                504,
                "Suspend him for two games",
                "Suspend",
                "fiery",
                &fit(Response::Suspend(2), "A real price; the media hears 'violation of team rules'."),
            );
            s.pick(
                505,
                "Dismiss him from the team",
                "Dismiss",
                "fiery",
                &fit(
                    Response::Dismiss,
                    if level == Level::College {
                        "He can transfer. The room learns where the line is."
                    } else {
                        "He's off the team. His parents will call the principal."
                    },
                ),
            );
        }
    }
    if council {
        s.pick(
            508,
            "Let the leadership council decide",
            "Council",
            "calm",
            "The players own it; they're often harder on teammates than you are.",
        );
    }
}

/// How a ruling sits against what the offense and his record call for
/// (both public: the rule, the charge, his earlier rulings), in the hint
/// under each option (talk facts lane L8: the options read what he did and
/// his record).
pub(crate) fn fit_words(gap: i32) -> &'static str {
    match gap {
        g if g >= 3 => "Far past what he did and his record call for: he and the room will call it unfair.",
        2 => "Heavy for what he did and his record.",
        -2 => "Light for what he did and his record.",
        g if g <= -3 => "Far under what he did and his record call for: the room will notice.",
        _ => "Fits what he did and his record.",
    }
}

/// He speaks before you rule (talk facts lane L8): on his trouble point
/// (the break waiting on your ruling, or his open case) in his stance from
/// the one-on-ones, with the tell your read catches. His words come from
/// the bank: `rules.speak.<stance>` for a team rule, the one-on-one's
/// `talk.point.open.arrest.<stance>` for an arrest (the same conduct
/// gates: a guilty man's denial denies nothing outright).
pub(crate) fn speak_first(w: &mut World, s: &mut Scene, i: usize) {
    use super::claims::Kind as K;
    use super::talk_points as tp;
    let sheet = super::claims::player(w, i);
    let arrest = s.b == super::arrests::ARREST;
    let court = s.b == super::arrests::COURT;
    let kind = match (arrest, court) {
        (true, _) => K::Arrest,
        (_, true) => K::CaseClosed,
        _ => K::RuleBreak,
    };
    let Some(pt) = sheet.get(kind).cloned() else { return };
    let st = tp::stance(w, i, &pt, s.id as u64 ^ 0x5EA4);
    let mut f = tp::point_facts(&talks::player_facts(w, i), &pt, Some(st));
    tp::conduct(&sheet, Some(&pt), Some(st), &mut f);
    let id = w.people[i].player.id;
    let lift = kind == K::RuleBreak && w.folk.cases.iter().any(|v| v.id == id && v.kind == RuleKind::Lifts);
    if lift {
        f = f.with("lift", "yes");
    }
    let spk = super::voice::Speaker::player(w, i);
    let key = match (arrest, court) {
        (true, _) => format!("talk.point.open.arrest.{}", st.key()),
        (_, true) => format!("rules.court.{}", if tp::did(&pt) { "guilty" } else { "cleared" }),
        _ => format!("rules.speak.{}", st.key()),
    };
    let mut pen = scene::pen(w, s, 9);
    let line = pen.line(&[&key], &spk, &f);
    pen.put(w);
    let line = match (line.is_empty(), court) {
        (false, _) => line,
        (true, true) if tp::did(&pt) => "It's done, Coach. I'll take whatever comes with the team.".to_string(),
        (true, true) => "It's over, Coach. I just want to get back to football.".to_string(),
        (true, false) => speak_fallback(st, arrest, lift).to_string(),
    };
    let tell = tp::stance_tell(&pt, st, talks::sharpness(w));
    let name = w.people[i].name.clone();
    let from = s.lines.len();
    s.them(&name, line, tell);
    // You called him in, so you speak first (talk direction lane TD1, Cain's
    // discipline meeting): in a talk you can type in, this is what he came
    // in ready to say, on his first answer.
    scene::hold_first(w, s, from);
}

/// His words when the bank has none his voice can say: nothing in them
/// denies or admits anything outright.
fn speak_fallback(st: super::talk_points::Stance, arrest: bool, lift: bool) -> &'static str {
    use super::talk_points::Stance as S;
    match (st, arrest) {
        (S::Owns, _) => "I'm not going to make excuses, Coach. Whatever you decide, I'll take it.",
        (S::PlaysDown, false) if lift => "Coach, it was a lift. I'll make it up.",
        (S::PlaysDown, false) => "Coach, it was a few minutes. It's not a big deal.",
        (S::PlaysDown, true) => "It's not as big as it sounds, Coach. It'll get handled.",
        (S::Denies, false) => "That's not how it went, Coach.",
        (S::Denies, true) => "There's more to it than what's in the report, Coach.",
        (S::Defiant, _) => "Do what you've got to do, Coach.",
        (S::Shaken, _) => "Coach, I don't know what happens now.",
        _ => "I know why I'm here, Coach.",
    }
}

fn ordinal(n: usize) -> &'static str {
    match n {
        1 => "first",
        2 => "second",
        3 => "third",
        4 => "fourth",
        _ => "latest",
    }
}

pub(crate) fn is_star(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    p.last_role == Some(PlayingTime::Starter)
        && (p.stars >= 4
            || p.player.position == crate::positions::Position::QB
            || p.pro.as_ref().is_some_and(|c| c.seasons.iter().any(|s| s.pro_bowl)))
}

fn violation_answer(w: &mut World, s: &mut Scene, code: u32) {
    let id = s.a as u32;
    let kind = RuleKind::ALL[s.b as usize % RuleKind::ALL.len()];
    let resp = match code {
        500 => Response::Talk,
        501 => Response::Fine,
        502 => Response::Running,
        506 => Response::BenchStart,
        503 => Response::BenchGame,
        504 => Response::Suspend(2),
        507 => Response::Suspend(6),
        505 => Response::Dismiss,
        _ => Response::Council,
    };
    let resp = if resp == Response::Council { council_call(w, id, kind, s.c as u8) } else { resp };
    apply(w, s, id, kind, resp, false);
}

/// What the council hands down: players are often harder on a teammate
/// than the coach is, softer on a captain (proposed, not confirmed).
fn council_call(w: &World, id: u32, kind: RuleKind, prior: u8) -> Response {
    let star = super::person(w, id).is_some_and(|i| is_star(w, i));
    let sev = kind.weight() + prior + if star { 0 } else { 1 };
    match sev {
        0..=1 => Response::Running,
        2 => Response::BenchStart,
        3 => Response::BenchGame,
        4 => Response::Suspend(2),
        _ => Response::Suspend(3),
    }
}

/// Carries out a ruling on a team-rule break.
fn apply(w: &mut World, s: &mut Scene, id: u32, kind: RuleKind, resp: Response, staff: bool) {
    let prior = s.c.max(0) as u8;
    let due = rule_due(kind, prior);
    carry_out(w, s, id, &Over::Rule(kind, prior), resp, staff, due, due);
}

/// What a ruling answers: a team rule he broke (with his earlier breaks),
/// or an arrest, on the night it opened or on its court day (talk facts
/// lane L8). `held`: the games he sat while your staff held him out for
/// your ruling (hands-on J19); they count toward it.
#[derive(Clone, Debug)]
pub(crate) enum Over {
    Rule(RuleKind, u8),
    Arrest { charge: String, case: Date, court: bool, held: u8 },
}

/// What a break of a team rule calls for, on the 0-6 severity scale: the
/// rule's weight and his record (topic 8).
pub(crate) fn rule_due(kind: RuleKind, prior: u8) -> i32 {
    (kind.weight() + prior.min(3)) as i32 - 1
}

/// Consistency: how many of your past answers to the same offense treated a
/// star and a backup differently from this one, as this room saw it
/// (`job::this_job`: your rulings at an earlier job were that room's). An
/// arrest counts once, by what it came to: a man you took back early sat
/// the games he sat, and so did one you took back over a team rule.
pub(crate) fn uneven(w: &World, over: &Over, id: u32, star: bool, sev: i32) -> i32 {
    let here = |d: Date| super::job::this_job(w, d);
    let past: Vec<(bool, i32)> = match over {
        Over::Rule(kind, _) => {
            // Taken back: the suspension before it is the games he sat.
            let mut back: Vec<u32> = Vec::new();
            let mine = w.folk.rules.rulings.iter().rev().filter(|r| here(r.date)).take(30);
            mine.filter(|r| r.kind == *kind && r.id != id)
                .filter_map(|r| match r.response {
                    Response::Reinstate => {
                        back.push(r.id);
                        Some((r.star, super::arrests::games_sev(r.held as i32)))
                    }
                    Response::Indefinite if back.contains(&r.id) => {
                        back.retain(|&x| x != r.id);
                        None
                    }
                    x => Some((r.star, taken::with(r.captain, x.severity() as i32))),
                })
                .collect()
        }
        Over::Arrest { court, .. } => {
            let mut seen: Vec<(u32, Date)> = Vec::new();
            w.folk
                .rules
                .arrests
                .iter()
                .rev()
                .filter(|r| here(r.date))
                .take(30)
                .filter(|r| r.id != id && r.court == *court)
                .filter(|r| {
                    let first = !seen.contains(&(r.id, r.case));
                    seen.push((r.id, r.case));
                    first
                })
                .map(|r| {
                    let was = match r.response {
                        Response::Reinstate => super::arrests::games_sev(r.held as i32),
                        x => taken::with(r.captain, x.severity() as i32),
                    };
                    (r.star, was)
                })
                .collect()
        }
    };
    past.into_iter()
        .filter(|&(was_star, was)| (star && !was_star && sev < was) || (!star && was_star && sev > was))
        .count() as i32
}

/// Out until you reinstate him or his court day ends it: the one row an
/// indefinite suspension writes, whether you ruled it in your office or
/// said it to the press (`podium.rs`).
fn out_indefinitely(w: &mut World, id: u32, team: Option<Team>, reason: &str) {
    offfield::lift(w, id);
    w.folk.out.retain(|x| x.0 != id);
    let until = w.today.add(super::arrests::INDEFINITE_DAYS);
    sit(w, id, until, format!("{} for {reason}", super::arrests::INDEFINITELY), team);
    talks::mood_event(w, id, Reason::Benched, -0.12);
}

/// Carries out a ruling: games missed, money, and how he and the room take
/// it (fairness and consistency, topic 8). `due` is what the offense and
/// his record call for as the room sees them; `his_due` what he thinks he
/// has coming (lower for a man who knows he didn't do it).
#[allow(clippy::too_many_arguments)]
pub(crate) fn carry_out(
    w: &mut World,
    s: &mut Scene,
    id: u32,
    over: &Over,
    resp: Response,
    staff: bool,
    due: i32,
    his_due: i32,
) {
    let Some(i) = super::person(w, id) else {
        s.end();
        return;
    };
    let team = s.team.or(Team::seat(w));
    let level = team.map_or(Level::College, |t| t.level());
    let star = is_star(w, i);
    let name = w.people[i].name.clone();
    // The games he sat while held for your ruling count toward it (J19): a
    // lighter ruling still weighs what he has already missed.
    let held = match over {
        Over::Arrest { held, .. } => *held,
        Over::Rule(..) => 0,
    };
    let sat = if held > 0 && resp != Response::Dismiss && resp != Response::Indefinite {
        (resp.severity() as i32).max(super::arrests::games_sev(held as i32))
    } else {
        resp.severity() as i32
    };
    // His captaincy, when the ruling takes it too.
    let captain = taken::pending(w, s, i, resp);
    let sev = taken::with(captain, sat);
    let (due, his_due) = taken::dues(w, s, captain, due, his_due);
    // Fair: severity near what the offense and his record call for.
    let gap = sev - his_due;
    let room_gap = sev - due;
    let uneven = uneven(w, over, id, star, sev);
    let p = &w.people[i];
    let tr = &p.player.personality.traits;
    let ego = tr.z(Trait::Ego) as f32;
    let temper = tr.z(Trait::Temper) as f32;
    let coachable = tr.z(Trait::Professionalism) as f32 + 0.5 * tr.z(Trait::Adaptability) as f32;
    let fair = -(gap.abs() as f32) * 0.05;
    let harsh = gap.max(0) as f32;
    let dt = 0.03 + fair - harsh * 0.03 * (ego + temper).max(0.0) + 0.02 * coachable;
    let dm = -0.05 * sev as f32 / 3.0 - harsh * 0.04 * ego.max(0.0);
    let pp = &mut w.people[i];
    pp.trust = (pp.trust + dt).clamp(0.0, 1.0);
    if matches!(over, Over::Rule(..)) {
        crate::training::lived::ruled(&mut pp.player, taken::with(captain, resp.severity() as i32) as u8);
    }
    talks::mood_event(w, id, Reason::Discipline, dm);
    // You stood by him with a fair punishment: the bond's hard moment
    // (coach and player bonds, section 6). A dismissal leaves him.
    // (An assistant's head coach ruled: the moment is his. One he heard
    // from the TV, `podium.rs`, is no standing by him.)
    let ruler = heed::ruler(w);
    if let Some(me) = ruler {
        if resp == Response::Dismiss {
            super::bonds::left_him(w, id, Some(me), super::bonds::What::Cut);
        } else if gap.abs() <= 1 && room_gap.abs() <= 1 && s.kind == Kind::Discipline {
            super::bonds::stood_by(w, id, me);
        }
    }
    // A firm, fair answer from a respected coach raises professionalism
    // over time (topic 1).
    if room_gap.abs() <= 1
        && sev >= 1
        && super::roll(w, 0xF41E, id as u64 ^ w.today.0 as u64) < 0.25 + 0.1 * coachable as f64
    {
        w.people[i].player.personality.traits.shift(Trait::Professionalism, 0.5);
    }
    // The room (topic 8): fair and consistent lifts trust across the roster;
    // a double standard costs it.
    if let Some(t) = team {
        let roster = t.roster(w);
        let room_dt = if uneven > 0 {
            -0.015 * uneven.min(3) as f32
        } else if room_gap.abs() <= 1 {
            0.006
        } else {
            -0.004
        };
        for j in roster {
            if j != i {
                w.people[j].trust = (w.people[j].trust + room_dt).clamp(0.0, 1.0);
            }
        }
    }
    if Team::run(w).is_some() {
        w.folk.mine.hard = (w.folk.mine.hard + 0.04 * (sev - 2) as f32).clamp(-1.0, 1.0);
    }
    // An arrest you sat him for is on his season, where scouts read it.
    if matches!(over, Over::Arrest { .. }) && (3..6).contains(&sat) && level != Level::Nfl {
        offfield::mark(w, i, crate::player::DevelopmentEvent::Suspended);
    }
    let reason = match over {
        Over::Rule(kind, _) => crate::text::lower(kind.name()),
        Over::Arrest { charge, .. } => charge.clone(),
    };
    // Games and money.
    let mut extra = String::new();
    // The day he is back from a sit of a game or more, for his stories.
    let mut until: Option<Date> = None;
    match resp {
        Response::Fine => {
            if let Over::Rule(kind, prior) = over {
                let fine = nfl_fine(w.year, *kind) * (1.0 + *prior as f64);
                let year = w.year;
                if let Some(c) = w.people[i].pro.as_mut() {
                    c.fined(year, fine);
                }
                extra = format!(" ({})", crate::numbers::money_full(fine, 0));
            }
        }
        Response::BenchStart => {
            w.folk.benched.push((id, after_games(w, team.unwrap_or(Team::College(0)), 1)));
        }
        Response::BenchGame | Response::Suspend(_) => {
            let n = match resp {
                Response::Suspend(n) => n,
                _ => 1,
            };
            // What is left once the games he sat while held come off (J19).
            let left = n.saturating_sub(held);
            if left == 0 {
                if held > 0 {
                    extra = format!(
                        " (served: he sat {} while held for your ruling)",
                        crate::world::news::count(held, "game")
                    );
                }
            } else if level == Level::Nfl {
                if let Some(t) = team
                    && w.people[i].pro.is_some()
                {
                    // Over the four-week cap the player grieves (Article 42).
                    let left = left.min(4);
                    club_sit(w, i, t, left as u32);
                    if matches!(resp, Response::Suspend(_)) {
                        crate::world::pro::pay::sit_unpaid(w, i, left as u32, w.today);
                    }
                    until = Some(after_games(w, t, left));
                    if n > 4 {
                        super::courts::grievance(w, id, n as u32);
                        extra = " (he filed a grievance with the union)".into();
                    }
                }
            } else if let Some(t) = team {
                // His team's next games, whenever they are.
                w.folk.out.retain(|x| x.0 != id);
                until = Some(offfield::sit(w, id, t, left, format!("{} for {reason}", resp.words(level))));
            }
            talks::mood_event(w, id, Reason::Benched, -0.06 * left as f32);
        }
        Response::Indefinite => {
            // Out until you reinstate him (`arrests::reinstate`), or the
            // court day ends it.
            out_indefinitely(w, id, team, &reason);
        }
        Response::Dismiss => {
            if let Some(t) = team {
                let what = match over {
                    Over::Rule(..) => "a violation of team rules",
                    Over::Arrest { charge, .. } => charge.as_str(),
                };
                dismiss(w, i, t, what);
            }
        }
        _ => {}
    }
    // The ruling reaches his stories (sanity check J3): a dated beat with
    // what you decided, and his off-field story moves on.
    let why = match over {
        Over::Rule(kind, _) => Why::Rule(*kind),
        Over::Arrest { court: false, .. } => Why::Arrest,
        Over::Arrest { case, court: true, .. } => Why::Court {
            out: w
                .folk
                .rules
                .arrests
                .iter()
                .rev()
                .find(|r| r.id == id && r.case == *case)
                .is_some_and(|r| r.response == Response::Indefinite),
        },
    };
    let told = team.is_some_and(|t| decided::ruled(w, t, id, resp, why, until));
    match over {
        Over::Rule(kind, _) => {
            let (date, kind) = (w.today, *kind);
            // Back to class or to the lifts, as far as he listens
            // (`classes::heed`): his captaincy is more than a talk.
            let hard = taken::with(captain, resp.severity() as i32) as u8;
            if kind.school()
                && let Some(by) = ruler
            {
                heed::told(w, id, hard, by);
            }
            if kind == RuleKind::Lifts
                && let Some(by) = ruler
            {
                rule::told(w, id, hard, by);
            }
            keep(w, Ruling { date, id, kind, response: resp, star, held: 0, captain });
        }
        Over::Arrest { charge, case, court, held } => {
            super::arrests::keep(
                w,
                super::arrests::ArrestRuling {
                    id,
                    case: *case,
                    charge: charge.clone(),
                    response: resp,
                    date: w.today,
                    star,
                    court: *court,
                    held: *held,
                    captain,
                },
            );
        }
    }
    w.folk.cases.retain(|v| v.id != id || v.scene != s.id);
    let yours = Team::run(w).is_some();
    let words = taken::words(resp, captain, level);
    s.outcome.push(format!(
        "{name}: {words}{extra}{}.{}",
        match (staff, yours) {
            (false, _) => "",
            (true, true) => ", by your staff's standard",
            (true, false) => ", by the program's standard",
        },
        match (uneven > 0, yours) {
            (false, _) => "",
            (true, true) => " The room noticed you didn't treat it the way you treated the last one.",
            (true, false) => " The room noticed it wasn't treated the way the last one was.",
        }
    ));
    // What he says to it is about what hurts most.
    let says = (captain > 0).then(|| taken::says(w, i, gap));
    if captain > 0
        && let Some(t) = team
    {
        let why = match over {
            Over::Rule(..) => "for a violation of team rules",
            Over::Arrest { court: false, .. } => "following his arrest",
            Over::Arrest { court: true, .. } => "now that his case is settled",
        };
        let seen = taken::take(w, t, i, &taken::Take { captain, his: gap, room: room_gap, why });
        s.outcome.extend(seen);
    }
    let mut pen = scene::pen(w, s, 3);
    let spk = super::voice::Speaker::player(w, i);
    let f = super::voice::Facts::new().with("coach", format!("Coach {}", scene::your_last(w)));
    let key = if let Some((key, _)) = says {
        key
    } else if gap > 1 {
        "rules.react.harsh"
    } else if gap < -1 {
        "rules.react.soft"
    } else {
        "rules.react.fair"
    };
    let line = pen.line(&[key], &spk, &f);
    pen.put(w);
    if !staff && resp != Response::Dismiss {
        s.them(
            &name,
            if line.is_empty() {
                match says {
                    Some((_, plain)) => plain,
                    None if gap > 1 => "That's a lot for what I did, Coach.",
                    None => "Understood, Coach.",
                }
                .to_string()
            } else {
                line
            },
            None,
        );
    }
    // A public suspension reaches the news: through his story when he has
    // one the public follows, as loud as its heat (J3), or on its own.
    if sat >= 3 && team.is_some() && !told {
        let why = match over {
            Over::Rule(..) => "for a violation of team rules",
            Over::Arrest { court: false, .. } => "following his arrest",
            Over::Arrest { court: true, .. } => "now that his case is settled",
        };
        let text = format!(
            "{name} {} {why}.",
            match resp {
                Response::BenchGame if level == Level::Nfl => "is deactivated",
                Response::Indefinite => "is suspended indefinitely",
                Response::Dismiss if level == Level::Nfl => "is released",
                Response::Dismiss => "is dismissed from the team",
                _ => "is suspended",
            }
        );
        super::post_mine(w, w.today, Loudness::Small, false, "people: discipline", &text);
    }
    s.end();
}

/// Days a dismissed college or high school player is off the team: the
/// rest of the season, bowls and playoffs too, until his next school takes
/// him (minor bug 116: dismissed players kept playing, and were dismissed
/// again).
const DISMISSED_DAYS: i32 = 200;

/// Whether he is off his team for good this season (a dismissal, never the
/// games of a suspension, however far off they are; a dismissal from before
/// the games were counted reads by its length).
fn dismissed(w: &World, id: u32, d: Date) -> bool {
    if !w.folk.ai_out.contains_key(&id) {
        return false;
    }
    if let Some(x) = offfield::owed(w, id) {
        return x.off;
    }
    w.folk.ai_out.get(&id).is_some_and(|&x| d.days_to(x) > DISMISSED_DAYS / 2)
}

/// `dismissed`, for the leaver's file (J4: an old save's dismissed man).
pub(crate) fn is_dismissed(w: &World, id: u32, d: Date) -> bool {
    dismissed(w, id, d)
}

/// His team dismisses him: off it for the season, until his next school
/// takes him (that school's books end the sit, `leaving`); what is keyed
/// to him there closes tonight (sanity check J4). An NFL club releases
/// him.
/// `what` is the reason in words ("a DUI"). While transfers are looking for
/// a school he joins them at once (`recruiting::dismissed_enters`).
pub(crate) fn dismiss(w: &mut World, i: usize, team: Team, what: &str) {
    let d = w.today;
    let level = team.level();
    let id = w.people[i].player.id;
    if level != Level::Nfl {
        let until = d.add(DISMISSED_DAYS);
        ai_sit(w, id, until, team);
        offfield::dismissed(w, id, team, until);
        super::leaving::dismissed(w, id, team);
    }
    match level {
        Level::Nfl => {
            crate::world::pro::release(w, i, d, "released for a violation of team rules");
        }
        Level::College => {
            let p = &mut w.people[i];
            p.on_notice = true;
            p.cal.trouble = true;
            p.cal.lean = (p.cal.lean + 0.6).min(0.98);
            p.cal.lean_events.push((d, "dismissed from the team", 3.0));
            p.note(format!("Dismissed from the team at {} for {what}.", p.row_age()));
            offfield::mark(w, i, crate::player::DevelopmentEvent::Dismissed);
            crate::world::recruiting::dismissed_enters(w, i);
        }
        _ => {
            let p = &mut w.people[i];
            p.cal.trouble = true;
            p.note(format!("Removed from the team at {}.", p.player.age));
        }
    }
}

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    match s.kind {
        Kind::Ritual => ritual_open(w, s),
        _ if s.b >= super::arrests::ARREST => super::arrests::open(w, s),
        _ => violation_open(w, s),
    }
    if s.kind == Kind::Discipline {
        taken::offer(w, s);
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32, picked: &Pick) {
    let _ = picked;
    let code = match s.kind {
        Kind::Discipline => match taken::answer(w, s, code) {
            Some(c) => c,
            None => return,
        },
        _ => code,
    };
    match s.kind {
        Kind::Ritual => ritual_answer(w, s, code),
        _ if s.b >= super::arrests::ARREST => super::arrests::answer(w, s, code),
        _ => violation_answer(w, s, code),
    }
}

/// Whether a discipline meeting's ruling is still to be made: its rule
/// break's case is open, or its arrest (or court day) has no ruling of
/// yours yet.
pub fn unruled(w: &World, s: &Scene) -> bool {
    match s.kind {
        Kind::Discipline if s.b >= super::arrests::ARREST => super::arrests::unruled(w, s),
        Kind::Discipline => w.folk.cases.iter().any(|v| v.scene == s.id),
        _ => false,
    }
}

/// A discipline meeting you ended without a ruling (`persona::talk::wrap`,
/// thread "Fix 'still your call' staff reminders", 2026-12-10): the ruling
/// is still yours, so you see him again tomorrow about the same break or
/// arrest, and its case moves to that meeting. Left alone, it goes the way
/// any of these meetings does: your staff's standard on a team rule, and
/// on an arrest he is held for your ruling (J19). Before this the talk's
/// end closed the meeting and pointed you to your team rules, where no
/// ruling can be made, so the case stayed open for good (and three such
/// cases stopped your staff from catching any new break). Proposed, not
/// confirmed.
pub(crate) fn again(w: &mut World, s: &Scene) -> u32 {
    let mut n = Scene::new(Kind::Discipline, w.today.add(1), s.title.clone());
    n.a = s.a;
    n.b = s.b;
    n.c = s.c;
    n.f = s.f;
    n.team = s.team;
    n.stops = s.stops;
    n.place = s.place.clone();
    let sid = scene::add(w, n);
    for v in w.folk.cases.iter_mut().filter(|v| v.scene == s.id) {
        v.scene = sid;
    }
    sid
}

/// Your staff applies your book's standard: firm rules a step up from a
/// talk, strict ones a game.
pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    match s.kind {
        Kind::Ritual => {
            s.handed = Some("the veterans".into());
            s.outcome.push("You left it to the veterans. Rituals ran the way they always have.".into());
            w.folk.rules.rituals = 2;
            ritual_risk(w, s);
        }
        _ if s.b >= super::arrests::ARREST => super::arrests::hand(w, s),
        _ => {
            let id = s.a as u32;
            let kind = RuleKind::ALL[s.b as usize % RuleKind::ALL.len()];
            let resp = staff_standard(w, s.team, kind, s.c.max(0) as u8);
            s.handed = Some("your staff".into());
            apply(w, s, id, kind, resp, true);
        }
    }
}

/// How your staff rules on a break when you leave it to them: the rule's
/// strictness plus his earlier breaks.
pub(crate) fn staff_response(n: u8, level: Level) -> Response {
    match (n, level) {
        (0..=1, _) => Response::Talk,
        (2, Level::Nfl) => Response::Fine,
        (2, _) => Response::Running,
        (3, Level::Nfl) => Response::Fine,
        (3, _) => Response::BenchStart,
        _ => Response::BenchGame,
    }
}

// ---------------------------------------------------------------------------
// P8: rookie rituals, and where they cross the line.

fn ritual_open(w: &mut World, s: &mut Scene) {
    let Some(team) = s.team.or(Team::seat(w)) else {
        s.end();
        return;
    };
    let leaders = super::takeover::captains_of(w, team);
    if let Some(&c) = leaders.first() {
        s.who.push(Who::Player(w.people[c].player.id));
        s.narrate(format!("{} stops by with the veterans' plans for the rookies.", player_link(w, c)));
    }
    let (what, line) = match team.level() {
        Level::Nfl => (
            "Rookies carry the veterans' pads off the field, sing their college fight songs at dinner, bring breakfast on Saturdays, and the rookie dinner: the veterans order, the rookies pay. Last year's bill was over $40,000.",
            "It's tradition, Coach. Everybody went through it. It's how the young guys become part of this.",
        ),
        Level::College => (
            "Freshmen carry equipment, sing in front of the team and get the freshman haircut before the first game. Some of the older players want a night of their own on top of it.",
            "It's how it's always been. The freshmen expect it.",
        ),
        _ => (
            "Freshmen and sophomores carry the water and the bags, and the seniors want a night at the lake for 'team bonding'.",
            "Everybody did it when we were freshmen.",
        ),
    };
    s.narrate(what.to_string());
    if let Some(&c) = leaders.first() {
        let n = w.people[c].name.clone();
        s.them(&n, line, None);
    }
    s.pick(
        600,
        "Fine, within limits: no money, no hands, nothing off campus",
        "Set limits",
        "firm",
        "The bonding without the risk; a few veterans grumble.",
    );
    s.pick(
        601,
        "It's your room. Keep it reasonable.",
        "Give something",
        "calm",
        "The veterans love it. Where it crosses the line depends on who's leading.",
    );
    s.pick(602, "None of it. Not on my team.", "Warn", "firm", "No risk at all. The veterans think you don't get it.");
}

fn ritual_answer(w: &mut World, s: &mut Scene, code: u32) {
    let Some(team) = s.team.or(Team::seat(w)) else {
        s.end();
        return;
    };
    let roster = team.roster(w);
    let (rule, vets, kids, words) = match code {
        600 => (1, 0.0, 0.01, "Rituals within limits."),
        601 => (2, 0.03, 0.0, "The veterans run the rituals."),
        _ => (0, -0.04, 0.02, "No rituals."),
    };
    w.folk.rules.rituals = rule;
    for i in roster {
        let p = &mut w.people[i];
        let rookie = p.player.age <= 22 && p.pro.as_ref().is_none_or(|c| c.seasons.is_empty());
        p.mood = (p.mood + if rookie { kids } else { vets }).clamp(-1.0, 1.0);
    }
    s.outcome.push(words.into());
    if rule == 2 {
        ritual_risk(w, s);
    }
    s.end();
}

/// Where a ritual crosses the line (P8): left to the veterans, a room led
/// by loose, big-ego leaders can turn tradition into hazing (the 2013
/// Dolphins case; Northwestern 2023). Rare (proposed, not confirmed: about
/// one in twelve such rooms a year).
fn ritual_risk(w: &mut World, s: &mut Scene) {
    let Some(team) = s.team.or(Team::seat(w)) else { return };
    let leaders = super::takeover::captains_of(w, team);
    let bad = leaders
        .iter()
        .map(|&i| {
            let t = &w.people[i].player.personality.traits;
            (t.z(Trait::Ego) - t.z(Trait::Professionalism)) as f32
        })
        .sum::<f32>()
        / leaders.len().max(1) as f32;
    let chance = (0.08 + 0.12 * bad).clamp(0.01, 0.3);
    if (super::roll(w, 0x4A21, w.year as u64) as f32) < chance {
        let rookie =
            team.roster(w).into_iter().find(|&i| w.people[i].player.age <= 21 && w.people[i].bg.stability < 9.0);
        if let Some(r) = rookie {
            let id = w.people[r].player.id;
            talks::mood_event(w, id, Reason::Room, -0.4);
            w.people[r].trust = (w.people[r].trust - 0.2).max(0.0);
            let text = format!(
                "A rookie ritual crossed the line: {} told the trainers what the veterans put him through.",
                w.people[r].name
            );
            s.outcome.push(text.clone());
            super::post_mine(w, w.today.add(9), Loudness::Big, false, "people: hazing", &text);
            let boss = super::cast::boss_role(team);
            let b = super::cast::get(w, super::cast::CastRef::new(team, boss, 0));
            w.folk.mine.nudge(b.key(), -0.08);
        }
    }
}

// ---------------------------------------------------------------------------
// P2: league discipline on the real scale.

/// A league or association ruling on the field: a fine for a hit, an
/// ejection, a suspension for repeat hits.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Fine {
    pub date: Date,
    pub id: u32,
    pub level: Level,
    pub what: String,
    /// Dollars (NFL), 0 for an ejection.
    pub amount: u32,
    pub games: u8,
    pub appealed: bool,
    pub reduced: bool,
}

/// League discipline (P2): the season's rulings (newest 300 kept) and the
/// year's counts.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct LeagueBook {
    pub recent: Vec<Fine>,
    /// (year, NFL fines, NFL suspensions for hits, college targeting
    /// ejections, high school ejections).
    pub years: Vec<(i32, u32, u32, u32, u32)>,
    /// The week's flagged hits from games on the engine (coach fire, item
    /// 4), for the league office's Tuesday.
    pub flagged: Vec<Flagged>,
    /// Games on the engine since the last Tuesday, NFL and college: the
    /// rulings read their flags; a week of stand-in games keeps the old
    /// draw.
    pub engine: (bool, bool),
    /// College players who sit their next college game's first half for
    /// targeting, with the day: to 2025 anyone thrown out in a second half
    /// (dropped after 400 days unserved: he left college football), from
    /// 2026 a man's second foul of a season, in either half, and only
    /// within that season (`carries_half`).
    pub half_out: Vec<(u32, Date)>,
    /// College targeting fouls this season: (year, player, count). From
    /// 2019 a third sits his next game, from 2026 every one after it too.
    pub strikes: Vec<(i32, u32, u8)>,
}

/// A hit flagged in a game on the engine (coach fire, item 4).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Flagged {
    pub date: Date,
    pub id: u32,
    pub team: Team,
    pub level: Level,
    pub kind: crate::game::sim::FoulKind,
    pub ejected: bool,
    pub defenseless: bool,
}

/// Whether a college targeting ejection also sits the man's next game's
/// first half (NCAA rule 9-1). To 2025 one in the second half did. From
/// 2026 the first of a season costs him only the game he is in, his second
/// the next game's first half whichever half it came in, and a third or
/// later the whole next game (`league_week`). `before`: his targeting fouls
/// already this season.
fn carries_half(year: i32, second_half: bool, before: usize) -> bool {
    if year >= 2026 { before == 1 } else { second_half }
}

/// A player's targeting fouls this season before today's: the ones the
/// Tuesdays counted and the week's still waiting.
fn fouls_so_far(book: &LeagueBook, year: i32, id: u32) -> usize {
    let counted = book.strikes.iter().find(|x| x.0 == year && x.1 == id).map_or(0, |x| x.2 as usize);
    let waiting = book
        .flagged
        .iter()
        .filter(|f| f.id == id && f.level == Level::College && f.kind == crate::game::sim::FoulKind::Targeting)
        .count();
    counted + waiting
}

/// After a game on the engine (coach fire, item 4): who sat a first half
/// has served it, a college player thrown out for targeting sits the next
/// game's first half where the season's rule carries it (`carries_half`),
/// and the flagged hits wait for the league office's Tuesday
/// (`GameStats::hit_flags`). `served`: each side's first-half sitters.
pub(crate) fn game_flags(
    w: &mut World,
    level: Level,
    teams: [Team; 2],
    flags: &[crate::game::stats::HitFlag],
    served: [&[u32]; 2],
) {
    let today = w.today;
    let year = w.season_of(today);
    let book = &mut w.folk.discipline;
    for s in served {
        book.half_out.retain(|x| !s.contains(&x.0));
    }
    match level {
        Level::Nfl => book.engine.0 = true,
        Level::College => book.engine.1 = true,
        _ => {}
    }
    for &f in flags {
        if level == Level::College
            && f.ejected
            && carries_half(year, f.second_half, fouls_so_far(book, year, f.id))
            && !book.half_out.iter().any(|x| x.0 == f.id)
        {
            book.half_out.push((f.id, today));
        }
        // High school has no fines: only a disqualification counts.
        if level == Level::HighSchool && !f.ejected {
            continue;
        }
        book.flagged.push(Flagged {
            date: today,
            id: f.id,
            team: teams[f.team as usize],
            level,
            kind: f.kind,
            ejected: f.ejected,
            defenseless: f.defenseless,
        });
    }
}

/// The share of flagged hits the NFL fines (coach fire, item 4): a hit on a
/// defenseless man, roughing the passer and unnecessary roughness most of
/// the time, a face mask less often, an ejection always. Fitted so the
/// league fines about 250 to 350 hits a season (the real record); proposed,
/// not confirmed.
fn fine_share(f: &Flagged) -> f64 {
    use crate::game::sim::FoulKind as K;
    if f.ejected {
        return 1.0;
    }
    match f.kind {
        _ if f.defenseless => 0.9,
        K::RoughingPasser => 0.8,
        K::FaceMask => 0.4,
        _ => 0.7,
    }
}

/// The NFL's fine for an on-field foul (the league's schedule: 2025 first
/// offense $11,817 for unnecessary roughness or a face mask, $16,883 for
/// roughing the passer, $25,325 for a hit on a defenseless player or use of
/// the helmet; about 3% a year, and half as much before the 2011 CBA).
fn hit_fine(year: i32, kind: u8) -> u32 {
    let base = match kind {
        0 => 11817.0,
        1 => 16883.0,
        _ => 25325.0,
    };
    let scale = 1.03f64.same_powi(year - 2025) * if year < 2011 { 0.55 } else { 1.0 };
    (base * scale).round() as u32
}

/// Weekly in season (Tuesdays): the league office's rulings on last week's
/// games. Rates from the real record (proposed where none is published):
/// the NFL fined about 250 to 350 hits a season, suspended two to four
/// players for repeat hits; FBS calls about 0.2 targeting ejections a game;
/// high school ejections sit the next game under NFHS rules, at every school.
fn league_week(w: &mut World, d: Date) {
    if d.weekday() != Weekday::Tue {
        return;
    }
    // The Tuesday after a regular-season Sunday (the playoffs' few fines
    // aside: every club's roster is read, playing or not).
    let nfl_season = w.dates.nfl_weeks.iter().any(|&s| d > s && d <= s.add(6));
    let cfb_season = w.dates.cfb_weeks.first().is_some_and(|&k| d > k) && d <= w.dates.bowl_season.1.add(2);
    let year = w.year;
    let mut entries: Vec<Fine> = Vec::new();
    let mut counts = (0u32, 0u32, 0u32, 0u32);
    let seat = Team::seat(w);
    let mine: Vec<u32> = seat.map_or(Vec::new(), |t| t.roster(w).iter().map(|&i| w.people[i].player.id).collect());
    // The week's flagged hits from games on the engine (coach fire, item
    // 4): the rulings read them where the week's games ran there.
    let flagged = std::mem::take(&mut w.folk.discipline.flagged);
    let engine = std::mem::take(&mut w.folk.discipline.engine);
    // From 2026 the first half he owes goes with the season it came in.
    let new_season = w.football_year_start(year);
    w.folk.discipline.half_out.retain(|x| x.1.add(400) > d && (year < 2026 || x.1 >= new_season));
    if nfl_season && engine.0 {
        // The league office reviews the week's flagged hits: most are fined
        // on the schedule, doubled for a repeat, and a third hit on a
        // defenseless man in a year costs a game.
        for (k, f) in flagged.iter().filter(|f| f.level == Level::Nfl).enumerate() {
            if super::roll(w, 0x41E2 ^ d.0 as u64, (f.id as u64) << 8 | k as u64) >= fine_share(f) {
                continue;
            }
            use crate::game::sim::FoulKind as K;
            let kind: u8 = if f.defenseless || f.ejected {
                2
            } else if f.kind == K::RoughingPasser {
                1
            } else {
                0
            };
            let prior = w
                .folk
                .discipline
                .recent
                .iter()
                .filter(|x| x.id == f.id && x.level == Level::Nfl && x.date.year() >= year - 1)
                .count();
            let amount = hit_fine(year, kind) * (1 + prior as u32).min(2);
            let games = if prior >= 2 && kind == 2 { 1 } else { 0 };
            let what = match kind {
                0 if f.kind == K::FaceMask => "a face mask",
                0 if f.kind == K::RoughingKicker => "roughing the kicker",
                0 if f.kind == K::RoughingSnapper => "roughing the snapper",
                0 => "unnecessary roughness",
                1 => "roughing the passer",
                _ if f.ejected => "the hit that got him ejected",
                _ => "a hit on a defenseless player",
            };
            entries.push(Fine {
                date: d,
                id: f.id,
                level: Level::Nfl,
                what: what.into(),
                amount,
                games,
                appealed: false,
                reduced: false,
            });
            counts.0 += 1;
            if games > 0 {
                counts.1 += 1;
            }
        }
    } else if nfl_season {
        // About 16 hits fined a week across the league.
        for t in 0..w.clubs.len() {
            for &i in &w.clubs[t].roster.clone() {
                let p = &w.people[i];
                let Some(c) = p.pro.as_ref() else { continue };
                if c.status != crate::world::pro::Status::Roster || c.out_weeks > 0 {
                    continue;
                }
                let pos = p.player.position;
                let hitter = matches!(
                    pos,
                    crate::positions::Position::S
                        | crate::positions::Position::CB
                        | crate::positions::Position::LB
                        | crate::positions::Position::EDGE
                        | crate::positions::Position::DT
                );
                if !hitter {
                    continue;
                }
                let temper = p.player.personality.traits.z(Trait::Temper);
                // About 16 a week from some 830 rostered defenders (minor bug
                // 151: 0.0055 gave about 82 a season against 250-350).
                let r = 0.019 * (1.0 + 0.6 * temper).max(0.3);
                if super::roll(w, 0x41E0 ^ d.0 as u64, p.player.id as u64) >= r {
                    continue;
                }
                let kind = (super::roll(w, 0x41E1 ^ d.0 as u64, p.player.id as u64) * 3.0) as u8;
                let prior = w
                    .folk
                    .discipline
                    .recent
                    .iter()
                    .filter(|f| f.id == p.player.id && f.date.year() >= year - 1)
                    .count();
                let amount = hit_fine(year, kind) * (1 + prior as u32).min(2);
                let games = if prior >= 2 && kind == 2 { 1 } else { 0 };
                let what = match kind {
                    0 => "unnecessary roughness",
                    1 => "roughing the passer",
                    _ => "a hit on a defenseless player",
                };
                entries.push(Fine {
                    date: d,
                    id: p.player.id,
                    level: Level::Nfl,
                    what: what.into(),
                    amount,
                    games,
                    appealed: false,
                    reduced: false,
                });
                counts.0 += 1;
                if games > 0 {
                    counts.1 += 1;
                }
            }
        }
    }
    if cfb_season && engine.1 {
        // Targeting from the games (coach fire, item 4): every ejection on
        // the record; one that carries already sits the next game's first
        // half (`game_flags`). From 2019 a third targeting foul in a season
        // sits his next game, from 2026 every later one too (NCAA rule).
        for f in flagged.iter().filter(|f| f.level == Level::College && f.kind == crate::game::sim::FoulKind::Targeting)
        {
            let n = match w.folk.discipline.strikes.iter_mut().find(|x| x.0 == year && x.1 == f.id) {
                Some(x) => {
                    x.2 = x.2.saturating_add(1);
                    x.2
                }
                None => {
                    w.folk.discipline.strikes.push((year, f.id, 1));
                    1
                }
            };
            let third = year >= 2019 && n == 3 || year >= 2026 && n > 3;
            if !f.ejected && !third {
                continue;
            }
            if third {
                let until = after_games(w, f.team, 1);
                if mine.contains(&f.id) {
                    let why = if n == 3 {
                        "suspended a game: a third targeting foul this season"
                    } else {
                        "suspended a game: another targeting foul this season"
                    };
                    w.folk.out.push((f.id, until, why.into()));
                } else {
                    w.folk.ai_out.insert(f.id, until);
                }
            }
            entries.push(Fine {
                date: d,
                id: f.id,
                level: Level::College,
                what: if n > 3 && third {
                    "suspended a game for another targeting foul".into()
                } else if third {
                    "suspended a game for a third targeting foul".into()
                } else {
                    "ejected for targeting".into()
                },
                amount: 0,
                games: third as u8,
                appealed: false,
                reduced: false,
            });
            if f.ejected {
                counts.2 += 1;
            }
        }
        w.folk.discipline.strikes.retain(|x| x.0 >= year);
    } else if cfb_season {
        // Targeting: about 0.2 ejections a game.
        let seat_prog = match seat {
            Some(Team::College(p)) => Some(p),
            _ => None,
        };
        for p in 0..w.programs.len() {
            if w.programs[p].division != crate::world::data::Division::FBS && Some(p) != seat_prog {
                continue;
            }
            if super::roll(w, 0x7A60 ^ d.0 as u64, p as u64) >= 0.2 {
                continue;
            }
            let pool: Vec<usize> = w.programs[p]
                .roster
                .iter()
                .copied()
                .filter(|&i| {
                    let pp = &w.people[i];
                    pp.stage == Stage::College
                        && pp.last_role == Some(PlayingTime::Starter)
                        && matches!(
                            pp.player.position,
                            crate::positions::Position::S
                                | crate::positions::Position::CB
                                | crate::positions::Position::LB
                        )
                })
                .collect();
            if pool.is_empty() {
                continue;
            }
            let k = (super::roll(w, 0x7A61 ^ d.0 as u64, p as u64) * pool.len() as f64) as usize;
            let id = w.people[pool[k.min(pool.len() - 1)]].player.id;
            entries.push(Fine {
                date: d,
                id,
                level: Level::College,
                what: "ejected for targeting".into(),
                amount: 0,
                games: 0,
                appealed: false,
                reduced: false,
            });
            counts.2 += 1;
        }
    }
    // High school ejections: the next game out by rule, at every school
    // (B2: only your own team's sat out before). Yours make the news and
    // the record; an AI school's player sits his school's next game.
    if d >= w.dates.hs_school_start && d <= w.dates.december_graduation {
        let yours = match seat {
            Some(Team::High(h)) => Some(h),
            _ => None,
        };
        for h in 0..w.high_schools.len() {
            if Some(h) == yours || super::roll(w, 0x4E5 ^ d.0 as u64, h as u64) >= 0.08 {
                continue;
            }
            let r = &w.high_schools[h].roster;
            if r.is_empty() {
                continue;
            }
            let k = (super::roll(w, 0x4E6 ^ d.0 as u64, h as u64) * r.len() as f64) as usize;
            let id = w.people[r[k.min(r.len() - 1)]].player.id;
            let until = after_games(w, Team::High(h), 1);
            w.folk.ai_out.insert(id, until);
        }
    }
    // High school disqualifications from the games (coach fire, item 4:
    // NFHS targeting, a flagrant one): out the next game by rule, at every
    // school; yours make the news.
    for f in flagged.iter().filter(|f| f.level == Level::HighSchool && f.ejected) {
        if mine.contains(&f.id) {
            entries.push(Fine {
                date: d,
                id: f.id,
                level: Level::HighSchool,
                what: "ejected for a flagrant hit".into(),
                amount: 0,
                games: 1,
                appealed: false,
                reduced: false,
            });
            counts.3 += 1;
        } else {
            let until = after_games(w, f.team, 1);
            w.folk.ai_out.insert(f.id, until);
        }
    }
    if let Some(Team::High(h)) = seat
        && d >= w.dates.hs_school_start
        && d <= w.dates.december_graduation
        && super::roll(w, 0x4E5 ^ d.0 as u64, h as u64) < 0.08
    {
        let r = Team::High(h).roster(w);
        if !r.is_empty() {
            let k = (super::roll(w, 0x4E6 ^ d.0 as u64, h as u64) * r.len() as f64) as usize;
            let id = w.people[r[k.min(r.len() - 1)]].player.id;
            entries.push(Fine {
                date: d,
                id,
                level: Level::HighSchool,
                what: "ejected for fighting".into(),
                amount: 0,
                games: 1,
                appealed: false,
                reduced: false,
            });
            counts.3 += 1;
        }
    }
    let year = w.year;
    for f in entries {
        let Some(i) = super::person(w, f.id) else { continue };
        if f.level == Level::Nfl
            && let Some(c) = w.people[i].pro.as_mut()
        {
            c.fined(year, f.amount as f64);
            c.suspended += f.games as u32;
        }
        if f.level == Level::HighSchool
            && f.games > 0
            && let Some(t) = seat
        {
            let until = after_games(w, t, 1);
            w.folk.out.push((f.id, until, "ejected last week: out the next game by state rule".into()));
        }
        if mine.contains(&f.id) {
            let text = if f.amount > 0 {
                format!(
                    "The league fined {} {} for {}{}.",
                    w.people[i].name,
                    crate::numbers::money_full(f.amount as f64, 0),
                    f.what,
                    if f.games > 0 { format!(" and suspended him {} game", f.games) } else { String::new() }
                )
            } else {
                format!("{} was {}.", w.people[i].name, f.what)
            };
            super::post_mine(w, d, Loudness::Small, false, "league: discipline", &text);
            // Your players' fines can be appealed (P2; the hearing officers
            // reduce about a third of the fines appealed).
            if f.amount > 0 {
                super::courts::fine_appeal(w, f.id, f.amount, d);
            }
        }
        w.folk.discipline.recent.push(f);
    }
    let len = w.folk.discipline.recent.len();
    if len > 300 {
        w.folk.discipline.recent.drain(..len - 300);
    }
    if counts != (0, 0, 0, 0) {
        match w.folk.discipline.years.iter_mut().find(|y| y.0 == year) {
            Some(y) => {
                y.1 += counts.0;
                y.2 += counts.1;
                y.3 += counts.2;
                y.4 += counts.3;
            }
            None => w.folk.discipline.years.push((year, counts.0, counts.1, counts.2, counts.3)),
        }
        if w.folk.discipline.years.len() > 40 {
            w.folk.discipline.years.remove(0);
        }
    }
}

// ---------------------------------------------------------------------------

pub(crate) fn day(w: &mut World, d: Date) {
    // Yesterday's games come off what men owe before the rows run out.
    offfield::day(w, d);
    w.folk.out.retain(|x| x.1 >= d);
    w.folk.benched.retain(|x| x.1 >= d);
    w.folk.ai_out.retain(|_, x| *x >= d);
    league_week(w, d);
    if d.weekday() == Weekday::Mon {
        ai_week(w, d);
    }
    if w.seat.is_some() {
        // Live talks v3, lane N5b: your pros' agents calling back.
        super::persona::negotiate::day::day(w);
    }
    if w.seat.is_some() && d.weekday() == Weekday::Mon {
        // Live talks v3's stores: old rows go, lies due are checked.
        super::persona::stores::week(w);
        your_week(w, d);
        // The weekly grade check (TD13).
        super::grades_rule::week(w, d);
    }
    // Rookie rituals at camp (P8).
    if let Some(team) = Team::run(w) {
        let camp = match team.level() {
            Level::Nfl => w.dates.rookies_report.add(3),
            Level::College => w.dates.fall_camp.add(2),
            _ => w.dates.hs_school_start.add(-14),
        };
        if d == camp && w.folk.rules.rituals != 0 {
            let mut s = Scene::new(Kind::Ritual, d, "The rookies and the veterans");
            s.stops = false;
            s.team = Some(team);
            s.place = "The locker room".into();
            scene::add(w, s);
        }
    }
}

/// How your rules change the off-field trouble risk of topic 7 for your
/// players, read by every night's roll (`offfield::rules_factor`): firm, fair rules lower it, a loose book raises it (proposed,
/// not confirmed: up to 25% either way).
pub fn trouble_factor(w: &World) -> f64 {
    let fair = {
        let n = w.folk.rules.rulings.len().max(1) as f64;
        let stars = w.folk.rules.rulings.iter().filter(|r| r.star && r.response.severity() >= 2).count() as f64;
        (stars / n).min(0.3)
    };
    (book_factor(&w.folk.rules) - 0.3 * fair).clamp(0.75, 1.25)
}

/// What a rulebook's weight does to that risk, yours and every other head
/// coach's (`offfield::rules_factor`).
pub(crate) fn book_factor(b: &Rulebook) -> f64 {
    1.15 - 0.02 * (b.load() as f64).min(20.0)
}
