//! The catalogue of facts (custom promises, section 5): one entry per fact
//! the world keeps today, each with how to read it on a day, who it can be
//! about and at which seats, who sees it, who controls it, the want of his
//! it touches, how likely it is from the world's own history, and its
//! words. A new promise needs at most a new entry; every entry serves
//! every promise after it. Codes are stable (`Fact::code`): a reordered
//! catalogue keeps old saves.

use super::{About, Ctx, Mark, Part, Shape, When, season_end, season_window};
use crate::calendar::{Date, Level, date_text};
use crate::positions::{POSITION_COUNT, Position};
use crate::same::Same;
use crate::world::capital::rooms::{ROOMS, Room};
use crate::world::coach::{Group, Role};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::wants::WantKind;
use crate::world::folk::promise::{self, Terms};
use crate::world::folk::talks::{self, PromiseKind, PromiseTo};
use crate::world::folk::usage::What;
use crate::world::folk::{Team, terms};
use crate::world::staff::hot_seat;
use crate::world::systems::{FRONTS, Installed, OFFENSES, OPTION, SHELLS};
use crate::world::{Stage, World};

/// A fact the world keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(into = "u16", try_from = "u16")]
pub enum Fact {
    /// He starts (the box shows it), over his games.
    Starts,
    /// His share of the snaps on his side of the ball, over his games.
    Snaps,
    /// A usage measure on the play log (`usage.rs`), over his games.
    Usage,
    /// A season term (`terms.rs`): his line, or the team's wins.
    Season,
    /// He practices with the ones, week by week (`seen::weeks`).
    Practice,
    /// He plays a position.
    Position,
    /// He keeps his place on the team.
    Roster,
    /// He's on scholarship (college).
    Scholarship,
    /// What the school pays him next season (college, the NIL desk).
    SchoolPay,
    /// He's a captain when the room names them.
    Captain,
    /// He graduates (college).
    Graduates,
    /// He stays academically eligible (college).
    Eligible,
    /// He stays out of trouble: no ruling, arrest or case.
    Clean,
    /// Your club drafts him by a round.
    Drafted,
    /// Your club keeps him: no trade (NFL).
    Club,
    /// A named coach keeps his job on your staff.
    CoachJob,
    /// You stay head coach here.
    YouStay,
    /// Your team runs a system (offense, front or coverage).
    System,
    /// Your team's signings at a position.
    Signings,
    /// A room on your campus built to a level (Capital).
    Room,
    /// More touches (carries and targets) than now, over his games (the
    /// built kind `Touches`; custom promises lane PW3).
    Touches,
    /// His place doesn't change (the built kind `Place`): 0 a starter, 1 a
    /// real role, over his games; 2 any place on the team, on its day.
    Place,
    /// A transfer's promise when he came (the built kind `Join`): 0 a
    /// starting job, 1 a real role, over his games for you.
    Join,
    /// A high school recruit's promise when he signed (the built kind
    /// `Recruit`): the pledge kind x 256 + his position then.
    Pledge,
    /// Your NFL club signs a starter at a position (255 any) who starts
    /// next season's opener (the built kind `Help`).
    Help,
    /// His work: a skill project, a body project, a focus or a move (the
    /// built kind `Work`).
    Work,
    /// A new pro contract signed (the built kind `Contract` at a pro
    /// club; a college man's money promise is `SchoolPay`).
    ProContract,
    /// A booster's want (the built kind `Booster`), by the want's index.
    Booster,
    /// A raise or a new title for an assistant (the built kind `Raise`).
    Raise,
}

impl Fact {
    pub const ALL: [Fact; 29] = [
        Fact::Starts,
        Fact::Snaps,
        Fact::Usage,
        Fact::Season,
        Fact::Practice,
        Fact::Position,
        Fact::Roster,
        Fact::Scholarship,
        Fact::SchoolPay,
        Fact::Captain,
        Fact::Graduates,
        Fact::Eligible,
        Fact::Clean,
        Fact::Drafted,
        Fact::Club,
        Fact::CoachJob,
        Fact::YouStay,
        Fact::System,
        Fact::Signings,
        Fact::Room,
        Fact::Touches,
        Fact::Place,
        Fact::Join,
        Fact::Pledge,
        Fact::Help,
        Fact::Work,
        Fact::ProContract,
        Fact::Booster,
        Fact::Raise,
    ];

    /// Its stable code (never reused).
    pub fn code(self) -> u16 {
        entry(self).code
    }

    pub fn of(code: u16) -> Option<Fact> {
        CATALOGUE.iter().find(|e| e.code == code).map(|e| e.fact)
    }
}

impl From<Fact> for u16 {
    fn from(f: Fact) -> u16 {
        f.code()
    }
}

impl TryFrom<u16> for Fact {
    type Error = String;
    fn try_from(c: u16) -> Result<Fact, String> {
        Fact::of(c).ok_or_else(|| format!("no fact {c}"))
    }
}

/// Who sees a fact (a promise is judged only on what he can see).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Anyone,
    Him,
    Room,
}

/// Who controls a fact (blame, section 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    You,
    Shared,
    Outside,
}

impl Control {
    /// The share of a broken promise's cost that lands on you: in your
    /// control all of it, shared 0.6, outside 0.3 (proposed, not confirmed).
    pub fn blame(self) -> f32 {
        match self {
            Control::You => 1.0,
            Control::Shared => 0.6,
            Control::Outside => 0.3,
        }
    }
}

/// Who controls a part: its fact's own control, but a coach you said would
/// be gone is all yours, since nobody else keeps him on your staff.
pub fn control(p: &Part) -> Control {
    if p.fact == Fact::CoachJob && p.mark == Mark::Isnt { Control::You } else { entry(p.fact).control }
}

/// How likely it looks that you let a coach go, or run something else, once
/// you've given your word on it: yours to do, and hard to do (proposed, not
/// confirmed).
const YOUR_CHANGE: f64 = 0.8;

/// One catalogue entry.
pub struct Entry {
    pub fact: Fact,
    pub code: u16,
    pub key: &'static str,
    /// Its name on the builder.
    pub name: &'static str,
    pub when: When,
    pub marks: &'static [Mark],
    pub seen: Seen,
    pub control: Control,
    /// The want of his it touches most.
    pub want: WantKind,
    /// It can be his side.
    pub side: bool,
    /// The builder offers it as a promise (the rest come from the ear).
    pub builder: bool,
}

const IS: &[Mark] = &[Mark::Is];
const LEAST: &[Mark] = &[Mark::AtLeast];
const MOST: &[Mark] = &[Mark::AtMost];
const BOTH: &[Mark] = &[Mark::AtLeast, Mark::AtMost];
const SIGN: &[Mark] = &[Mark::AtMost, Mark::AtLeast];

/// One entry, in the table's column order.
#[allow(clippy::too_many_arguments)]
const fn e(
    fact: Fact,
    code: u16,
    key: &'static str,
    name: &'static str,
    when: When,
    marks: &'static [Mark],
    seen: Seen,
    control: Control,
    want: WantKind,
    side: bool,
    builder: bool,
) -> Entry {
    Entry { fact, code, key, name, when, marks, seen, control, want, side, builder }
}

use Control::{Outside, Shared, You};
use Seen::{Anyone, Him, Room as InRoom};

pub const CATALOGUE: [Entry; 29] = [
    e(Fact::Starts, 1, "starts", "He starts", When::Games, IS, Anyone, You, WantKind::Role, false, true),
    e(Fact::Snaps, 2, "snaps", "His share of the snaps", When::Games, LEAST, Him, You, WantKind::Role, false, true),
    e(Fact::Usage, 3, "usage", "How you use him", When::Games, BOTH, Anyone, You, WantKind::Role, false, false),
    e(Fact::Season, 4, "season", "A season line", When::Season, BOTH, Anyone, Shared, WantKind::Role, true, true),
    e(
        Fact::Practice,
        5,
        "practice",
        "He practices with the first team",
        When::Games,
        IS,
        Him,
        You,
        WantKind::Role,
        false,
        true,
    ),
    e(
        Fact::Position,
        6,
        "position",
        "He plays a position",
        When::Through,
        IS,
        Anyone,
        You,
        WantKind::Role,
        false,
        true,
    ),
    e(
        Fact::Roster,
        7,
        "roster",
        "He keeps his place on the team",
        When::Through,
        IS,
        Anyone,
        You,
        WantKind::Security,
        false,
        true,
    ),
    e(
        Fact::Scholarship,
        8,
        "scholarship",
        "He's on scholarship",
        When::Through,
        IS,
        Anyone,
        You,
        WantKind::Security,
        false,
        true,
    ),
    e(
        Fact::SchoolPay,
        9,
        "school_pay",
        "What the school pays him next season",
        When::On,
        LEAST,
        Him,
        You,
        WantKind::Money,
        false,
        true,
    ),
    e(Fact::Captain, 10, "captain", "He's a captain", When::On, IS, Anyone, Shared, WantKind::Name, false, true),
    e(Fact::Graduates, 11, "graduates", "He graduates", When::By, IS, Anyone, Shared, WantKind::Academics, true, true),
    e(
        Fact::Eligible,
        12,
        "eligible",
        "He keeps his grades up",
        When::Through,
        IS,
        Him,
        Outside,
        WantKind::Academics,
        true,
        false,
    ),
    e(
        Fact::Clean,
        13,
        "clean",
        "He stays out of trouble",
        When::Through,
        IS,
        Anyone,
        Outside,
        WantKind::Role,
        true,
        false,
    ),
    e(
        Fact::Drafted,
        14,
        "drafted",
        "Your club drafts him",
        When::On,
        MOST,
        Anyone,
        Shared,
        WantKind::Draft,
        false,
        true,
    ),
    e(Fact::Club, 15, "club", "You won't trade him", When::Through, IS, Anyone, You, WantKind::Security, false, true),
    e(
        Fact::CoachJob,
        16,
        "coach_job",
        "A coach stays on your staff",
        When::Through,
        IS,
        Anyone,
        Shared,
        WantKind::Development,
        false,
        true,
    ),
    e(
        Fact::YouStay,
        17,
        "you_stay",
        "You stay head coach here",
        When::Through,
        IS,
        Anyone,
        Shared,
        WantKind::Loyalty,
        false,
        true,
    ),
    e(
        Fact::System,
        18,
        "system",
        "Your team runs a system",
        When::Through,
        IS,
        Anyone,
        Shared,
        WantKind::Scheme,
        false,
        true,
    ),
    e(
        Fact::Signings,
        19,
        "signings",
        "Signings at a position",
        When::Through,
        SIGN,
        Anyone,
        You,
        WantKind::Role,
        false,
        true,
    ),
    e(
        Fact::Room,
        20,
        "room",
        "A room on campus built up",
        When::By,
        LEAST,
        InRoom,
        Shared,
        WantKind::Development,
        false,
        true,
    ),
    // The built kinds' own facts (lane PW3): made in talks, meetings and
    // deals, not on the builder; each read by its kind's own judge.
    e(Fact::Touches, 21, "touches", "More touches", When::Games, LEAST, Anyone, You, WantKind::Role, false, false),
    e(Fact::Place, 22, "place", "His place doesn't change", When::Games, IS, Anyone, You, WantKind::Role, false, false),
    e(Fact::Join, 23, "join", "A transfer's role", When::Games, IS, Anyone, You, WantKind::Role, false, false),
    e(Fact::Pledge, 24, "pledge", "A recruit's promise", When::Games, IS, Anyone, You, WantKind::Role, false, false),
    e(Fact::Help, 25, "help", "Your club signs him help", When::On, IS, Anyone, You, WantKind::Winning, false, false),
    e(Fact::Work, 26, "work", "Your word on his work", When::On, IS, Him, You, WantKind::Development, false, false),
    e(
        Fact::ProContract,
        27,
        "pro_contract",
        "A new contract",
        When::On,
        IS,
        Anyone,
        Shared,
        WantKind::Money,
        false,
        false,
    ),
    e(Fact::Booster, 28, "booster", "A booster's want", When::On, IS, Anyone, Shared, WantKind::Name, false, false),
    e(Fact::Raise, 29, "raise", "A raise or a title", When::On, IS, Him, You, WantKind::Money, false, false),
];

/// A fact's entry.
pub fn entry(f: Fact) -> &'static Entry {
    &CATALOGUE[f as usize]
}

/// Your coach.
fn you(w: &World) -> Option<usize> {
    w.career.as_ref().map(|k| k.coach)
}

/// Where he stands with you: on your team, or a man you are recruiting.
fn his_place(w: &World, c: &Ctx, team: Team) -> (Option<usize>, bool, bool) {
    let PromiseTo::Player(id) = c.to else { return (None, false, false) };
    let Some(i) = crate::world::folk::person(w, id) else { return (None, false, false) };
    let mine = team.roster(w).contains(&i);
    let p = &w.people[i];
    let recruit = !mine
        && matches!(team, Team::College(_))
        && (p.stage == Stage::HighSchool || p.cal.portal.is_some() && p.stage == Stage::College);
    (Some(i), mine, recruit)
}

/// Whether he is a man you are recruiting (a high school recruit, or a
/// college man in the portal), not one of yours.
pub fn recruiting(w: &World, c: &Ctx, team: Team) -> bool {
    his_place(w, c, team).2
}

/// Whether a fact fits him at your seat today.
pub fn fits(w: &World, c: &Ctx, team: Team, f: Fact) -> bool {
    let level = team.level();
    let college = level == Level::College;
    let nfl = matches!(team, Team::Nfl(_));
    if let PromiseTo::Coach(k) = c.to {
        let on_staff = w.coaches.get(k).and_then(|x| x.job).is_some_and(|j| j.employer == team.employer());
        return on_staff && matches!(f, Fact::CoachJob | Fact::YouStay | Fact::System);
    }
    let (i, mine, recruit) = his_place(w, c, team);
    let Some(i) = i else { return false };
    let ours = mine || recruit;
    match f {
        Fact::Starts | Fact::Snaps | Fact::Practice | Fact::Position | Fact::Roster | Fact::Season => ours,
        Fact::Usage => false,
        Fact::Scholarship | Fact::Graduates | Fact::Eligible => college && ours,
        // The school pays him at the next July payday: one of yours with no
        // season left by then is off that payroll (`on_payroll`), so no
        // payday comes to hold you to.
        Fact::SchoolPay => match team {
            Team::College(j) if mine => crate::world::front_office::college::on_payroll(w, &w.people[i], j),
            _ => college && recruit,
        },
        Fact::Captain => mine,
        Fact::Clean => ours,
        Fact::Drafted => {
            nfl && matches!(w.people[i].stage, Stage::College | Stage::Declared) && w.people[i].pro.is_none()
        }
        Fact::Club => nfl && mine,
        Fact::CoachJob => ours && !staff(w, team).is_empty(),
        Fact::YouStay => ours,
        Fact::System => ours && installed(w, team).is_some(),
        Fact::Signings => ours && (college || nfl),
        Fact::Room => ours && college,
        // The built kinds' facts come from their own talks (lane PW3).
        Fact::Touches
        | Fact::Place
        | Fact::Join
        | Fact::Pledge
        | Fact::Help
        | Fact::Work
        | Fact::ProContract
        | Fact::Booster
        | Fact::Raise => false,
    }
}

/// The coaches on your staff, you aside, with their roles.
pub fn staff(w: &World, team: Team) -> Vec<(usize, Role)> {
    let me = you(w);
    let emp = team.employer();
    let mut v: Vec<(usize, Role)> = w
        .coaches
        .iter()
        .enumerate()
        .filter(|(k, _)| Some(*k) != me)
        .filter_map(|(k, c)| c.job.filter(|j| j.employer == emp).map(|j| (k, j.role)))
        .collect();
    v.sort_by_key(|x| role_code(x.1));
    v
}

/// A role as a stable code: 0 head coach, 1 offensive and 2 defensive
/// coordinator, 3 and up a position coach by group.
pub fn role_code(r: Role) -> u16 {
    match r {
        Role::HeadCoach => 0,
        Role::OffensiveCoordinator => 1,
        Role::DefensiveCoordinator => 2,
        Role::PositionCoach(g) => 3 + g as u16,
    }
}

pub fn role_of(code: u16) -> Option<Role> {
    match code {
        0 => Some(Role::HeadCoach),
        1 => Some(Role::OffensiveCoordinator),
        2 => Some(Role::DefensiveCoordinator),
        k => Group::ALL.get(k as usize - 3).map(|&g| Role::PositionCoach(g)),
    }
}

/// The systems your team runs today.
pub fn installed(w: &World, team: Team) -> Option<Installed> {
    Some(match team {
        Team::College(p) => w.programs.get(p)?.installed,
        Team::Nfl(t) => w.clubs.get(t)?.installed,
        Team::High(h) => {
            w.plans.hs_install.map(|x| x.1).unwrap_or_else(|| crate::world::hs_year::school_install(w, h, false))
        }
        Team::Other(_) => return None,
    })
}

/// The places at a spot in the systems a team runs (`Installed::places`).
pub(crate) fn places(w: &World, team: Team, pos: Position) -> crate::league::DepthSlots {
    installed(w, team).map_or_else(|| crate::league::depth_slots(pos), |i| i.places(pos))
}

/// The same on your own team.
pub fn your_places(w: &World, pos: Position) -> crate::league::DepthSlots {
    Team::seat(w).map_or_else(|| crate::league::depth_slots(pos), |t| places(w, t, pos))
}

/// A system's code: kind x 8 + its slot (0 offense, 1 front, 2 coverage).
pub fn system_code(kind: u16, slot: usize) -> u16 {
    kind * 8 + slot as u16
}

fn system_slot(inst: &Installed, kind: u16) -> usize {
    match kind {
        0 => inst.off,
        1 => inst.front,
        _ => inst.shell,
    }
}

/// A system's words: "the Air Raid", "a 3-4 front", "Cover 3".
pub fn system_words(code: u16) -> Option<String> {
    let (kind, slot) = (code / 8, (code % 8) as usize);
    Some(match kind {
        0 => format!("the {} offense", OFFENSES.get(slot)?.name()),
        1 => ["a 4-3 front", "a 3-4 front"].get(slot).filter(|_| slot < FRONTS.len())?.to_string(),
        2 => ["Cover 3", "Quarters", "man pressure", "Cover 2"].get(slot).filter(|_| slot < SHELLS.len())?.to_string(),
        _ => return None,
    })
}

/// Every system a team could run, by code.
pub fn systems() -> Vec<(u16, String)> {
    let mut v = Vec::new();
    for (kind, n) in [(0u16, OFFENSES.len()), (1, FRONTS.len()), (2, SHELLS.len())] {
        for s in 0..n {
            let c = system_code(kind, s);
            if let Some(t) = system_words(c) {
                v.push((c, t));
            }
        }
    }
    v
}

/// The year of the season a part's window reads `span` seasons on: this
/// one until its regular season is over, then the coming one.
pub fn season_year(w: &World, span: u8) -> i32 {
    season_of(super::season_end(w, span))
}

/// The season keys the builder offers: the season keys, then the lines.
pub fn season_key(arg: u16) -> Option<&'static str> {
    let a = arg as usize;
    let s = terms::SEASON_KEYS.len();
    if a < s { Some(terms::SEASON_KEYS[a].0) } else { terms::LINES.get(a - s).map(|l| l.key) }
}

fn season_label(arg: u16) -> Option<String> {
    let a = arg as usize;
    let s = terms::SEASON_KEYS.len();
    if a < s {
        Some(
            match terms::SEASON_KEYS[a].0 {
                "starts" => "his games started",
                "games" => "his games played",
                "wins" => "your team's wins",
                "postseason" => "your team's postseason games",
                _ => "a title for your team",
            }
            .into(),
        )
    } else {
        terms::LINES.get(a - s).map(|l| format!("his {}", l.words))
    }
}

/// The next of a date that comes once a year: this year's, or next year's
/// once it passed.
fn next_of(d: Date, today: Date) -> Date {
    if d > today { d } else { d.add(365) }
}

/// The day a part is judged and its window, by its fact.
fn dates(w: &World, team: Team, f: Fact, span: u8) -> (Date, Date, i32) {
    let today = w.today;
    let yrs = 365 * span as i32;
    match f {
        Fact::Starts | Fact::Snaps | Fact::Usage | Fact::Practice => {
            let (a, b) = season_window(w, span);
            (a, b, 0)
        }
        // The season the window reads (this one until its regular season
        // is over, then the coming one), judged the day after the Super
        // Bowl that ends it, once every postseason is played.
        Fact::Season => {
            let (a, end) = season_window(w, span);
            let mut sb = w.dates.super_bowl;
            while sb <= end {
                sb = sb.add(365);
            }
            (a, sb.add(1), season_of(end))
        }
        Fact::Captain => {
            let d =
                super::super::captain::next_naming(w).map_or(today.add(330), |d| d.add(super::super::captain::GRACE));
            (today, d.add(yrs), 0)
        }
        Fact::Drafted => {
            let d = next_of(w.dates.draft[2].date.add(1), today).add(yrs);
            (today, d, d.year())
        }
        Fact::SchoolPay => (today, next_of(w.dates.money_year, today).add(1 + yrs), 0),
        Fact::Signings => {
            let d = match team {
                Team::Nfl(_) => next_of(w.dates.draft[2].date.add(1), today),
                _ => next_of(w.dates.signing_day, today),
            };
            (today, d.add(yrs), 0)
        }
        _ => (today, season_end(w, span), 0),
    }
}

/// Builds a part from the builder's choices, or why it can't be made.
#[allow(clippy::too_many_arguments)]
pub fn part(
    w: &World,
    c: &Ctx,
    team: Team,
    f: Fact,
    about: u32,
    arg: u16,
    mark: Mark,
    n: f32,
    span: u8,
) -> Result<Part, String> {
    let e = entry(f);
    let (i, mine, _) = his_place(w, c, team);
    // A man not on your team yet: what he plays for starts with his first
    // season.
    let span = if !mine && matches!(f, Fact::Starts | Fact::Snaps | Fact::Practice | Fact::Season) {
        span.max(1)
    } else {
        span
    };
    let (from, day, year) = dates(w, team, f, span);
    let mut p = Part {
        fact: f,
        about: About::Him,
        arg,
        mark,
        n,
        when: e.when,
        from,
        day,
        year,
        base: 0.0,
        usage: None,
        weight: 1.0,
        done: None,
        on: None,
    };
    match f {
        Fact::Snaps => p.n = n.clamp(0.05, 1.0),
        Fact::Position => {
            if arg as usize >= POSITION_COUNT {
                return Err("No such position.".into());
            }
            // A new spot is one he plays by the day; his own is one he
            // keeps every day.
            if i.is_some_and(|i| w.people[i].player.position as u16 != arg) {
                p.when = When::By;
            }
        }
        Fact::Season => {
            let key = season_key(arg).ok_or("No such season line.")?;
            // His own line reads his position; the team's (its wins, the
            // postseason, a title) reads none, even promised to him.
            let pos = i.map(|i| w.people[i].player.position).filter(|_| !terms::team_key(key));
            let u = terms::read(pos, key, Some(n.max(0.0)), mark == Mark::AtMost).ok_or("No such season line.")?;
            p.about = if u.team() { About::Team } else { About::Him };
            p.usage = Some(u);
        }
        Fact::SchoolPay => {
            let now = i.map_or(0.0, |i| w.people[i].nil_paid() as f32);
            p.base = now;
            p.n = if n > 0.0 { n } else { now };
        }
        Fact::Drafted => p.n = n.round().clamp(1.0, 7.0),
        Fact::CoachJob => {
            let k = match c.to {
                PromiseTo::Coach(k) => k,
                _ => about as usize,
            };
            let role = staff(w, team).into_iter().find(|x| x.0 == k).map(|x| x.1).ok_or("He isn't on your staff.")?;
            p.about = About::Coach(k as u32);
            p.arg = role_code(role);
        }
        Fact::YouStay => p.about = About::You,
        Fact::System => {
            system_words(arg).ok_or("No such system.")?;
            p.about = About::Team;
        }
        Fact::Signings => {
            if arg as usize >= POSITION_COUNT {
                return Err("No such position.".into());
            }
            p.about = About::Team;
            p.n = n.round().max(0.0);
            p.when = if mark == Mark::AtMost { When::Through } else { When::By };
        }
        Fact::Room => {
            let Team::College(prog) = team else { return Err("Only a college builds rooms.".into()) };
            let r = Room::from_index(arg as u8).filter(|_| (arg as usize) < ROOMS).ok_or("No such room.")?;
            p.about = About::Team;
            p.n = n.round().clamp(1.0, 5.0);
            p.base = w.programs[prog].campus.level(r) as f32;
        }
        _ => {}
    }
    // A fact in your hands that isn't true yet (a walk-on put on scholarship, a recruit who hasn't come): its window
    // opens when there's time to make it so.
    if p.when == When::Through && e.control == Control::You && holds(w, c.to, Some(team), &p) == Some(false) {
        p.from = if span == 0 { w.today.add(21).min(p.day) } else { season_window(w, span).0 };
    }
    Ok(p)
}

/// A fact's value today: 1 or 0 for a yes-or-no fact, else its number.
/// None when it can't be told yet, or for a fact read over games or on
/// the season's record.
pub fn value(w: &World, to: PromiseTo, team: Option<Team>, p: &Part) -> Option<f64> {
    let team = team?;
    let id = match to {
        PromiseTo::Player(id) => Some(id),
        _ => None,
    };
    let i = id.and_then(|id| crate::world::folk::person(w, id));
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    Some(match p.fact {
        Fact::Position => {
            let i = i?;
            b(team.roster(w).contains(&i) && w.people[i].player.position as u16 == p.arg)
        }
        Fact::Roster => b(team.roster(w).contains(&i?)),
        Fact::Scholarship => {
            let i = i?;
            b(team.roster(w).contains(&i) && !w.people[i].walk_on)
        }
        Fact::SchoolPay => {
            if w.today < p.day.add(-1) {
                return None;
            }
            w.people[i?].nil_paid()
        }
        Fact::Captain => {
            let i = i?;
            b(team.roster(w).contains(&i) && crate::world::folk::captain::is_captain(w, team, i))
        }
        Fact::Graduates => b(w.people[i?].cal.graduated),
        Fact::Eligible => {
            let q = &w.people[i?];
            b(!q.cal.spring_ineligible && !q.cal.fall_ineligible)
        }
        Fact::Clean => b(super::reasons::conduct(w, i?, p.from, w.today).is_empty()),
        // The draft read the way the built draft promise always was (Cain
        // 2026-11-15): kept if your club took him by the round, void if
        // another club took him before your first chance by then or he went
        // back to school, broken otherwise (`talks::draft_call`).
        Fact::Drafted => {
            let i = i?;
            let taken = w.people[i].pro.as_ref().and_then(|c| c.draft).is_some_and(|d| d.0 == p.year);
            if !taken && w.today < p.day.add(-1) {
                return None;
            }
            let r = p.n.round().clamp(1.0, 7.0) as u8;
            match talks::draft_call(w, i, r, p.from) {
                talks::DraftCall::Kept => {
                    w.people[i].pro.as_ref().and_then(|c| c.draft).map_or(r as f64, |d| (d.1 as f64).min(r as f64))
                }
                talks::DraftCall::Broken => 99.0,
                talks::DraftCall::Void => return None,
            }
        }
        Fact::Club => {
            let Team::Nfl(club) = team else { return None };
            b(w.people[i?].pro.as_ref().is_some_and(|x| x.team == Some(club)))
        }
        Fact::CoachJob => {
            let About::Coach(k) = p.about else { return None };
            let job = w.coaches.get(k as usize)?.job;
            b(job.is_some_and(|j| j.employer == team.employer() && role_code(j.role) == p.arg))
        }
        Fact::YouStay => b(Team::seat(w) == Some(team)),
        Fact::System => {
            let inst = installed(w, team)?;
            b(system_slot(&inst, p.arg / 8) == (p.arg % 8) as usize)
        }
        Fact::Signings => signings(w, team, p.arg, p.from, w.today) as f64,
        Fact::Room => {
            let Team::College(prog) = team else { return None };
            w.programs.get(prog)?.campus.level(Room::from_index(p.arg as u8)?)
        }
        Fact::Starts | Fact::Snaps | Fact::Usage | Fact::Practice | Fact::Season | Fact::Touches | Fact::Join => {
            return None;
        }
        // The built kinds' facts read on their day (lane PW3): each kind's
        // own judge, kept as its fact's reader.
        Fact::Place => {
            let i = i?;
            b(team.roster(w).contains(&i) && super::built::place_now(w, i, p.arg as u8))
        }
        Fact::Pledge => {
            let i = i?;
            let (k, pos) = ((p.arg >> 8) as u8, (p.arg & 0xFF) as u8);
            b(team.roster(w).contains(&i) && super::built::pledge_now(w, i, k, pos))
        }
        Fact::Help => b(talks::help_kept(w, p.arg as u8)),
        Fact::Work => {
            let i = i?;
            b(team.roster(w).contains(&i) && talks::work_kept(w, w.people[i].player.id, p.arg as u8))
        }
        Fact::ProContract => {
            let made = p.from;
            b(w.people[i?]
                .pro
                .as_ref()
                .and_then(|c| c.contract.as_ref())
                .is_some_and(|k| k.signed >= w.year && k.signed > made.year() - 1 && made.days_to(w.today) > 0))
        }
        Fact::Booster => {
            let want = crate::world::folk::cast::Want::ALL.get(p.arg as usize).copied()?;
            b(crate::world::folk::backers::kept(w, to, p.from, want))
        }
        Fact::Raise => match to {
            PromiseTo::Coach(c) => b(w.folk.staff.raised_since(c, p.from)),
            _ => 1.0,
        },
    })
}

/// Whether a part holds today (None when it can't be told).
pub fn holds(w: &World, to: PromiseTo, team: Option<Team>, p: &Part) -> Option<bool> {
    value(w, to, team, p).map(|v| p.mark.test(v, p.n))
}

/// A part read every day that is already false the day you say it, with
/// its window open: a lie (section 8).
pub fn false_now(w: &World, to: PromiseTo, team: Option<Team>, p: &Part) -> bool {
    p.when == When::Through && p.from <= w.today && holds(w, to, team, p) == Some(false)
}

/// New men at a position for your team between two days: high school
/// signees and transfers who landed at a college, draft picks at an NFL
/// club.
pub fn signings(w: &World, team: Team, pos: u16, from: Date, to: Date) -> usize {
    let at = |i: usize| w.people[i].player.position as u16 == pos;
    match team {
        Team::College(prog) => {
            let signed = w
                .people
                .iter()
                .enumerate()
                .filter(|(_, p)| p.cal.signed.is_some_and(|s| s.program == prog && s.date >= from && s.date <= to))
                .filter(|(i, _)| at(*i))
                .count();
            let moved = w
                .recruiting_log
                .portal
                .iter()
                .filter(|r| r.to_program == Some(prog) && r.decided >= from && r.decided <= to && !r.fell_through)
                .filter(|r| crate::world::folk::person(w, r.id).is_some_and(at))
                .count();
            signed + moved
        }
        Team::Nfl(club) => {
            let draft = w.dates.draft[0].date;
            if draft < from || draft > to {
                return 0;
            }
            let year = draft.year();
            w.people
                .iter()
                .enumerate()
                .filter(|(_, p)| p.pro.as_ref().and_then(|c| c.draft).is_some_and(|d| d.0 == year && d.3 == club))
                .filter(|(i, _)| at(*i))
                .count()
        }
        _ => 0,
    }
}

/// Men committed to your college at a position who haven't signed: a
/// signing to come, already public.
pub(crate) fn commits(w: &World, team: Team, pos: u16) -> usize {
    let Team::College(prog) = team else { return 0 };
    w.people
        .iter()
        .filter(|p| p.stage == Stage::HighSchool && p.cal.signed.is_none())
        .filter(|p| p.cal.commit.is_some_and(|c| c.0 == prog))
        .filter(|p| p.player.position as u16 == pos)
        .count()
}

/// The world's own rate of a coach keeping his job a year: the share of
/// men in his role at his kind of employer who were in their job before
/// this season, lower for a head coach on the hot seat and for a hot
/// coordinator other teams want (proposed, not confirmed).
pub fn stay(w: &World, c: usize) -> f64 {
    use crate::world::coach::Employer;
    let Some(job) = w.coaches.get(c).and_then(|x| x.job) else { return 0.0 };
    let kind = |e: Employer| std::mem::discriminant(&e);
    let year = w.dates.season;
    let (mut n, mut new) = (0u32, 0u32);
    for x in w.coaches.iter() {
        let Some(j) = x.job else { continue };
        if j.role == job.role && kind(j.employer) == kind(job.employer) {
            n += 1;
            if j.first >= year {
                new += 1;
            }
        }
    }
    let mut rate = if n < 8 { 0.8 } else { 1.0 - new as f64 / n as f64 };
    if job.role == Role::HeadCoach {
        if hot_seat::on(w, c) {
            rate *= 0.6;
        }
    } else {
        rate *= 1.0 - 0.35 * hot_share(w, c);
    }
    rate.clamp(0.05, 0.98)
}

/// How far above the middle of his peers a coach's name is, 0-1. Each man
/// as his own level's market reads him, as the pay market ranks them
/// (coach standing reads the résumé).
fn hot_share(w: &World, c: usize) -> f64 {
    let Some(job) = w.coaches.get(c).and_then(|x| x.job) else { return 0.0 };
    let heat = |k: usize, e| crate::world::staff::hotness(w, k, crate::world::staff::employer_seen(w, e));
    let h = heat(c, job.employer);
    let peers: Vec<f64> = w
        .coaches
        .iter()
        .enumerate()
        .filter_map(|(k, x)| x.job.filter(|j| j.role == job.role).map(|j| heat(k, j.employer)))
        .collect();
    if peers.len() < 8 {
        return 0.0;
    }
    let below = peers.iter().filter(|&&x| x < h).count() as f64 / peers.len() as f64;
    ((below - 0.5) * 2.0).clamp(0.0, 1.0)
}

/// How likely a part is, from the world's own history and today's state
/// (section 7): the true odds, before he reads them.
pub fn likely(w: &World, to: PromiseTo, team: Option<Team>, p: &Part) -> f64 {
    let id = match to {
        PromiseTo::Player(id) => Some(id),
        _ => None,
    };
    let i = id.and_then(|id| crate::world::folk::person(w, id));
    let years = (w.today.days_to(p.day).max(30) as f64 / 365.0).clamp(0.1, 6.0);
    let you_hot = you(w).is_some_and(|c| hot_seat::on(w, c));
    let plain = Terms::default();
    let k = match p.fact {
        Fact::Starts | Fact::Practice => i.map_or(0.6, |i| promise::likely_own(w, i, PromiseKind::Start, &plain)),
        Fact::Snaps => i.map_or(0.7, |i| {
            let now = promise::share_now(w, i);
            let base = promise::likely_own(w, i, PromiseKind::Snaps, &plain);
            if p.n as f64 <= now { base.max(0.85) } else { base - 0.8 * (p.n as f64 - now) }
        }),
        Fact::Usage => match (i, p.usage) {
            (Some(i), Some(u)) => crate::world::folk::usage::likely(w, i, &u),
            _ => 0.6,
        },
        Fact::Season => match (p.usage, id, team) {
            (Some(u), _, Some(t)) if u.team() => terms::likely(w, terms::Who::Team(t), &u, p.year),
            (Some(u), Some(id), _) => terms::likely(w, terms::Who::Player(id), &u, p.year),
            _ => 0.5,
        },
        Fact::Position | Fact::Club => 0.92,
        Fact::Roster | Fact::Scholarship => 0.95,
        Fact::SchoolPay => {
            if w.today < Date::ymd(2025, 7, 1) {
                0.2
            } else {
                let r = p.n as f64 / (p.base as f64).max(1.0);
                if r <= 1.0 { 0.92 } else { (0.92 - 0.35 * (r - 1.0)).clamp(0.2, 0.92) }
            }
        }
        Fact::Captain => i.map_or(0.4, |i| super::super::captain::likely(w, i)),
        Fact::Graduates | Fact::Eligible => i.map_or(0.7, |i| ((w.people[i].bg.gpa - 1.8) / 1.4).clamp(0.15, 0.97)),
        Fact::Clean => 0.85,
        Fact::Drafted => i.map_or(0.5, |i| promise::likely_own(w, i, PromiseKind::Draft(p.n as u8), &plain)),
        Fact::CoachJob | Fact::System if p.mark == Mark::Isnt => YOUR_CHANGE,
        Fact::CoachJob => match p.about {
            About::Coach(c) => stay(w, c as usize).same_powf(years) * if you_hot { 0.8 } else { 1.0 },
            _ => 0.5,
        },
        Fact::YouStay => you(w).map_or(0.6, |c| stay(w, c).same_powf(years)),
        Fact::System => {
            let Some(inst) = team.and_then(|t| installed(w, t)) else { return 0.5 };
            if system_slot(&inst, p.arg / 8) != (p.arg % 8) as usize {
                0.6
            } else {
                let by = inst.by[(p.arg / 8).min(2) as usize];
                let base = match by {
                    Some(c) if Some(c) == you(w) => 0.9 * stay(w, c).same_powf(years),
                    Some(c) => stay(w, c).same_powf(years),
                    None => 0.8,
                };
                base * if you_hot { 0.8 } else { 1.0 }
            }
        }
        Fact::Signings => {
            let Some(t) = team else { return 0.5 };
            if p.mark == Mark::AtMost {
                let have = signings(w, t, p.arg, p.from, w.today) + commits(w, t, p.arg);
                if have as f32 > p.n { 0.1 } else { 0.9 }
            } else {
                0.75
            }
        }
        // The built kinds' facts: P1's odds for their kind as he reads
        // them (lane PW3).
        Fact::Touches
        | Fact::Place
        | Fact::Join
        | Fact::Pledge
        | Fact::Help
        | Fact::Work
        | Fact::ProContract
        | Fact::Booster
        | Fact::Raise => match (i, super::built::kind_of(p)) {
            (Some(i), Some(kind)) => promise::likely_own(w, i, kind, &plain),
            _ => 0.6,
        },
        Fact::Room => {
            let short = (p.n - p.base).max(0.0);
            if short <= 0.0 {
                0.97
            } else {
                ((0.75 - 0.2 * (short as f64 - 1.0)) * (0.8 * years).min(1.0)).clamp(0.05, 0.9)
            }
        }
    };
    k.clamp(0.02, 0.99)
}

/// How much he cares about a part, 0.6-1.5 (the pull and the cost,
/// section 7): his want for what it touches against his top want; a coach
/// staying reads his bond with that coach, more for his own position coach
/// or coordinator. Proposed, not confirmed.
pub fn care(w: &World, to: PromiseTo, p: &Part) -> f64 {
    let PromiseTo::Player(id) = to else { return 1.0 };
    let wants = crate::world::folk::persona::wanting::raw(w, Them::Player(id));
    let top = wants.iter().map(|x| x.1).fold(0.0f32, f32::max).max(1e-3);
    // Put on scholarship touches a walk-on's own want for one (walk-on gap
    // W3); keeping one is a scholarship man's security.
    let walk_on = p.fact == Fact::Scholarship
        && crate::world::folk::person(w, id)
            .is_some_and(|i| crate::world::folk::persona::talk::standing::pays_own_way(w, i));
    let want = if walk_on { WantKind::Scholarship } else { entry(p.fact).want };
    let mine = wants.iter().filter(|x| x.0 == want).map(|x| x.1).fold(0.0f32, f32::max) / top;
    let mut k = 0.7 + 0.6 * mine as f64;
    if let About::Coach(c) = p.about {
        k += 0.5 * crate::world::folk::bonds::close(w, id, Some(c as usize)) as f64;
        let his = crate::world::folk::person(w, id).map(|i| w.people[i].player.position);
        let role = w.coaches.get(c as usize).and_then(|x| x.job).map(|j| j.role);
        let near = match (his, role) {
            (Some(pos), Some(Role::PositionCoach(g))) => Group::of(pos) == g,
            (Some(pos), Some(r)) => r.offense().is_some_and(|o| o == Group::of(pos).offense()),
            _ => false,
        };
        if near {
            k += 0.2;
        }
    }
    k.clamp(0.6, 1.5)
}

/// Who sees a part's fact, in words for the card.
pub fn seen_words(f: Fact) -> String {
    match entry(f).seen {
        Seen::Anyone => "Anyone can see it, him included.",
        Seen::Him => "He sees it for himself.",
        Seen::Room => "He sees it walking in the building.",
    }
    .into()
}

/// Against the era's or the level's rules (section 12): still a promise
/// to him; the card says so.
pub fn rules_note(w: &World, p: &Part) -> Option<String> {
    match p.fact {
        Fact::SchoolPay if w.today < Date::ymd(2025, 7, 1) => Some(
            "Against the rules today: schools can't pay players until July 2025. It's still your word to him, and nothing else finds it yet.".into(),
        ),
        _ => None,
    }
}

fn spot(pos: u16) -> String {
    let p = Position::ALL[pos as usize % POSITION_COUNT];
    crate::world::folk::claims::words::spot(p).to_string()
}

fn plural(n: f32, one: &str) -> String {
    if (n - 1.0).abs() < 0.01 { format!("1 {one}") } else { format!("{} {one}s", n.round() as i32) }
}

/// A season's year from its last day: a January or February end is the
/// season before's.
fn season_of(d: Date) -> i32 {
    if d.month() <= 2 { d.year() - 1 } else { d.year() }
}

/// A part's window, in words.
fn window(p: &Part) -> String {
    match p.when {
        When::Through => format!("every day through {}", date_text(p.day)),
        When::Games => format!("in the {} season", season_of(p.day)),
        When::By => format!("by {}", date_text(p.day)),
        When::On => format!("on {}", date_text(p.day)),
        When::Season => format!("in the {} season", p.year),
    }
}

/// A part in plain words, about the man it's promised to ("he", or the
/// coach himself).
pub fn part_words(w: &World, to: PromiseTo, p: &Part) -> String {
    let win = window(p);
    match p.fact {
        Fact::Starts => format!("he starts {win}"),
        Fact::Snaps => {
            format!("he plays at least {}% of the snaps on his side of the ball {win}", (p.n * 100.0).round())
        }
        Fact::Usage => {
            p.usage.map_or_else(|| format!("you use him as you said {win}"), |u| format!("{} {win}", u.words()))
        }
        // The team's season or his line, said once: the window names the
        // season, not the term's own "this season".
        Fact::Season => match p.usage {
            Some(u) => {
                let t = terms::words(&u);
                let t = t.trim_end_matches(" this season");
                match u.what {
                    What::Wins => format!("the team wins {} {win}", t.replace(" wins", " games")),
                    What::Postseason => format!("the team makes {t} {win}"),
                    What::Title => format!("the team wins {t} {win}"),
                    What::Rank => format!("the team is {t} {win}"),
                    What::Honor => format!("he {t} {win}"),
                    _ => format!("he has {t} {win}"),
                }
            }
            None => format!("a season line {win}"),
        },
        Fact::Practice => format!("he practices with the first team {win}"),
        Fact::Position => format!("he plays {} {win}", spot(p.arg)),
        Fact::Roster => format!("he keeps his place on the team {win}"),
        Fact::Scholarship => format!("he's on scholarship {win}"),
        Fact::SchoolPay if p.n < 1000.0 => {
            format!("the school pays him in the money year that starts {}", date_text(p.day.add(-1)))
        }
        Fact::SchoolPay => format!(
            "the school pays him at least {} in the money year that starts {}",
            crate::numbers::money(p.n as f64),
            date_text(p.day.add(-1))
        ),
        Fact::Captain => "he's a captain when your room names them".into(),
        Fact::Graduates => format!("he graduates {win}"),
        Fact::Eligible => format!("he keeps his grades up {win}"),
        Fact::Clean => format!("he stays out of trouble {win}"),
        Fact::Drafted => match p.n.round() as i32 {
            1 => format!("your club takes him in the first round of the {} draft", p.year),
            r if r >= 7 => format!("your club drafts him in {}", p.year),
            r => format!("your club takes him by round {r} of the {} draft", p.year),
        },
        Fact::Club => format!("you won't trade him {win}"),
        Fact::CoachJob => {
            let About::Coach(c) = p.about else { return String::new() };
            let name = w.coaches.get(c as usize).map_or_else(|| "the coach".into(), |x| x.name.clone());
            let role = role_of(p.arg).map_or("coach", |r| r.name());
            if p.mark == Mark::Isnt {
                return format!("{name} is no longer your {role} {win}");
            }
            if to == PromiseTo::Coach(c as usize) {
                format!("he stays your {role} {win}")
            } else {
                format!("{name} stays your {role} {win}")
            }
        }
        Fact::YouStay => format!("you stay head coach here {win}"),
        Fact::System if p.mark == Mark::Isnt => {
            format!("your team stops running {} {win}", system_words(p.arg).unwrap_or_default())
        }
        Fact::System => format!("your team runs {} {win}", system_words(p.arg).unwrap_or_default()),
        Fact::Signings => {
            let pos = spot(p.arg);
            match (p.mark, p.n.round() as i32) {
                (Mark::AtMost, 0) => format!("you sign no {pos} {win}"),
                (Mark::AtMost, _) => format!("you sign no more than {} {win}", plural(p.n, &pos)),
                _ => format!("you sign at least {} {win}", plural(p.n, &pos)),
            }
        }
        Fact::Room => format!(
            "your {} is built to level {} {win}",
            Room::from_index(p.arg as u8).map_or("room", |r| r.words()),
            p.n.round() as i32
        ),
        // The built kinds' facts in their kind's own words (lane PW3).
        Fact::Touches
        | Fact::Place
        | Fact::Join
        | Fact::Pledge
        | Fact::Help
        | Fact::Work
        | Fact::ProContract
        | Fact::Booster
        | Fact::Raise => super::built::kind_of(p).map_or_else(String::new, |k| format!("{} {win}", k.words())),
    }
}

/// The whole promise in plain words: its parts, then his side.
pub fn plain(w: &World, to: PromiseTo, s: &Shape) -> String {
    let parts: Vec<String> = s.parts.iter().map(|p| part_words(w, to, p)).collect();
    let mut t = format!("that {}", parts.join(", and "));
    if !s.side.is_empty() {
        let side: Vec<String> = s.side.iter().map(|p| part_words(w, to, p)).collect();
        t.push_str(&format!(", as long as {}", side.join(" and ")));
    }
    t
}

/// One fact the builder offers him at your seat, with its choices.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Offer {
    pub code: u16,
    pub key: &'static str,
    pub name: &'static str,
    /// How it's judged, in words.
    pub note: String,
    pub marks: Vec<(u8, String)>,
    /// What it's about or its argument: (value, words).
    pub args: Vec<(u32, String)>,
    /// Where the menu's value goes: "about" (a coach), "arg", or "".
    pub arg_is: &'static str,
    /// The number, when it takes one: its words, value, low, high and step.
    pub n: Option<(String, f32, f32, f32, f32)>,
    pub spans: Vec<(u8, String)>,
}

/// His side's choices: a side fact that fits him.
pub fn sides(w: &World, c: &Ctx) -> Vec<(u16, String)> {
    let Some(team) = Team::seat(w) else { return Vec::new() };
    if !matches!(c.to, PromiseTo::Player(_)) {
        return Vec::new();
    }
    let mut v = vec![(0u16, "Nothing asked of him".to_string())];
    for f in [Fact::Clean, Fact::Eligible] {
        if fits(w, c, team, f) {
            v.push((f.code(), entry(f).name.to_string()));
        }
    }
    v
}

/// The facts the builder offers at your seat today, with their choices.
pub fn offers(w: &World, c: &Ctx) -> Vec<Offer> {
    let Some(team) = Team::seat(w) else { return Vec::new() };
    let (i, _, _) = his_place(w, c, team);
    let mark_words = |m: Mark, f: Fact| -> String {
        match (m, f) {
            (Mark::Is, _) => "It's so".into(),
            (Mark::Isnt, _) => "It isn't so".into(),
            (Mark::AtLeast, _) => "At least".into(),
            (Mark::AtMost, Fact::Drafted) => "By round".into(),
            (Mark::AtMost, _) => "At most".into(),
        }
    };
    let mut out = Vec::new();
    for e in CATALOGUE.iter().filter(|e| e.builder) {
        if !fits(w, c, team, e.fact) {
            continue;
        }
        let spans: Vec<(u8, String)> = match e.when {
            When::On => (0..3u8)
                .map(|s| {
                    let (_, d, _) = dates(w, team, e.fact, s);
                    (
                        s,
                        if s == 0 {
                            format!("The next one ({})", date_text(d))
                        } else {
                            format!("The one after ({})", date_text(d))
                        },
                    )
                })
                .take(2)
                .collect(),
            _ => (0..4u8)
                .map(|s| {
                    let (_, d, _) = dates(w, team, e.fact, s);
                    let t = match (e.when, s) {
                        (When::Games, 0) | (When::Season, 0) => "This season".into(),
                        (When::Games, 1) | (When::Season, 1) => "Next season".into(),
                        (When::Games, k) | (When::Season, k) => format!("The season {k} from now"),
                        _ => format!("Through {}", date_text(d)),
                    };
                    (s, t)
                })
                .collect(),
        };
        let (args, arg_is): (Vec<(u32, String)>, &'static str) = match e.fact {
            Fact::Position | Fact::Signings => {
                let now = i.map(|i| w.people[i].player.position as usize);
                let mut v: Vec<(u32, String)> =
                    (0..POSITION_COUNT).map(|k| (k as u32, crate::text::upper_first(&spot(k as u16)))).collect();
                if let Some(k) = now {
                    v.rotate_left(k);
                }
                (v, "arg")
            }
            Fact::CoachJob => match c.to {
                PromiseTo::Coach(_) => (Vec::new(), ""),
                _ => (
                    staff(w, team)
                        .into_iter()
                        .map(|(k, r)| (k as u32, format!("{}, {}", w.coaches[k].name, r.name())))
                        .collect(),
                    "about",
                ),
            },
            Fact::System => {
                let inst = installed(w, team);
                // No pro staff puts the option in.
                let pro = matches!(team, Team::Nfl(_));
                let mut v: Vec<(u32, String)> = systems()
                    .into_iter()
                    .filter(|x| !(pro && x.0 == system_code(0, OPTION)))
                    .map(|(c, t)| (c as u32, crate::text::upper_first(&t)))
                    .collect();
                if let Some(inst) = inst {
                    let now = [system_code(0, inst.off), system_code(1, inst.front), system_code(2, inst.shell)];
                    v.sort_by_key(|x| !now.contains(&(x.0 as u16)));
                }
                (v, "arg")
            }
            Fact::Season => {
                let him_keys = terms::SEASON_KEYS.len() + terms::LINES.len();
                (
                    (0..him_keys as u16)
                        .filter_map(|a| season_label(a).map(|t| (a as u32, crate::text::upper_first(&t))))
                        .collect(),
                    "arg",
                )
            }
            Fact::Room => (Room::ALL.iter().map(|r| (*r as u32, crate::text::upper_first(r.words()))).collect(), "arg"),
            _ => (Vec::new(), ""),
        };
        let n = match e.fact {
            Fact::Snaps => {
                let now = i.map_or(0.5, |i| promise::share_now(w, i) as f32);
                Some(("Share of the snaps".into(), ((now.max(0.25) * 20.0).round() / 20.0).min(1.0), 0.05, 1.0, 0.05))
            }
            Fact::Season => Some(("The number".into(), 1.0, 0.0, 6000.0, 1.0)),
            Fact::SchoolPay => {
                let now = i.map_or(0.0, |i| w.people[i].nil_paid() as f32);
                Some(("Dollars a year".into(), (now / 1000.0).round() * 1000.0, 0.0, 5_000_000.0, 1000.0))
            }
            Fact::Drafted => Some(("Round".into(), 1.0, 1.0, 7.0, 1.0)),
            Fact::Signings => Some(("How many".into(), 0.0, 0.0, 12.0, 1.0)),
            Fact::Room => Some(("Level".into(), 3.0, 1.0, 5.0, 1.0)),
            _ => None,
        };
        let note = match e.when {
            When::Games => "Judged over his games: kept in 3 of every 4 he's healthy for.".into(),
            When::Through => "Judged every day: it breaks the day it isn't so.".into(),
            When::By => "Kept once it's so by its day.".into(),
            When::On => "Judged on its day.".into(),
            When::Season => "Judged on the season's record.".into(),
        };
        out.push(Offer {
            code: e.code,
            key: e.key,
            name: e.name,
            note,
            marks: e.marks.iter().map(|&m| (m as u8, mark_words(m, e.fact))).collect(),
            args,
            arg_is,
            n,
            spans,
        });
    }
    out
}
