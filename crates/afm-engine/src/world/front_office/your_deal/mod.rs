//! Your own contract, negotiated (coaching careers gap 3; people topics 11,
//! 12 and 14; `docs/design/your-contract.md`). An offer is a whole deal on a
//! table: pay, years, what you're owed if they let you go, what you owe if
//! you leave, the offset, the bonuses, a year added by a good season, money
//! for your staff, a project, and the last word on an NFL roster. You ask,
//! he answers with a number and his words, and what you sign is what you
//! get.
//!
//! - **A table** ([`Table`]) lies with every job offered to you
//!   (`market::Offer`) and, at your own job, when your boss opens one: after
//!   a season past what he asked, when your deal runs out, when you ask for
//!   an extension, at the end of an interim's season, or when you bring him
//!   another team's offer ([`home`]).
//! - **His number** is hidden. He prices the whole deal by what it costs him
//!   a year ([`price`]), so a trade that costs him nothing more is a yes on
//!   the spot, and he climbs a part of the way to what you ask each round
//!   ([`talk`]).
//! - **Your read** of him is in words, from your negotiating or your
//!   agent's ([`agent`]). Nobody shows you his number.
//! - **Signed** ([`kept`]): the deal is written on your coach as every
//!   coach's is (`staff::deals::write`), the bonuses are paid as the season
//!   reaches them, and what he promised beside the pay is done or costs him.
//!
//! Only your seat: an AI coach signs the world's usual deal. Every draw is
//! keyed by the career (`front_office::key`), so nothing else in the world
//! moves. Sizes are proposed, not confirmed, except where a source is named.

pub mod agent;
pub mod home;
pub mod kept;
pub mod price;
pub mod talk;
pub mod words;

use super::market;
use crate::calendar::Date;
use crate::world::World;
use crate::world::coach::{Contract, Employer, Role};
use crate::world::folk::boss::{self, GoalKind};
use crate::world::folk::cast::Cast;
use crate::world::folk::{Team, coach_link};
use crate::world::pronoun::{self, Pro};
use crate::world::staff::deals;

/// A term of a deal you can talk about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Term {
    Salary,
    Years,
    Buyout,
    Exit,
    Offset,
    Bonuses,
    Roll,
    Staff,
    Facility,
    Say,
}

impl Term {
    pub const ALL: [Term; 10] = [
        Term::Salary,
        Term::Years,
        Term::Buyout,
        Term::Exit,
        Term::Offset,
        Term::Bonuses,
        Term::Roll,
        Term::Staff,
        Term::Facility,
        Term::Say,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Term::Salary => "salary",
            Term::Years => "years",
            Term::Buyout => "buyout",
            Term::Exit => "exit",
            Term::Offset => "offset",
            Term::Bonuses => "bonuses",
            Term::Roll => "roll",
            Term::Staff => "staff",
            Term::Facility => "facility",
            Term::Say => "say",
        }
    }

    pub fn from_key(k: &str) -> Option<Term> {
        Term::ALL.into_iter().find(|t| t.key() == k)
    }
}

/// What a season pays you when it reaches a mark, read as your boss's goals
/// are (`folk::standing`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Bonus {
    pub mark: GoalKind,
    pub pays: f64,
}

/// A whole deal as it lies on a table, in this year's dollars.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Package {
    pub salary: f64,
    pub years: u8,
    /// The share of the rest he owes you if he lets you go.
    pub buyout: f64,
    /// The share of the rest you owe if you leave for another job.
    pub exit: f64,
    /// A new job's pay comes off what he owes you.
    pub offset: bool,
    /// Every mark the job can pay for, some at nothing: the same list in the
    /// same order on both sides of one table.
    pub bonuses: Vec<Bonus>,
    /// Wins in a season that add a year to the deal.
    pub roll: Option<u8>,
    /// More money for your staff, as a share of what it gets now (a high
    /// school: one more paid assistant).
    pub staff: f64,
    /// A building project, promised.
    pub facility: bool,
    /// The last word on the roster (NFL).
    pub say: bool,
}

impl Package {
    /// Takes one term from another package.
    pub fn take(&mut self, t: Term, from: &Package) {
        match t {
            Term::Salary => self.salary = from.salary,
            Term::Years => self.years = from.years,
            Term::Buyout => self.buyout = from.buyout,
            Term::Exit => self.exit = from.exit,
            Term::Offset => self.offset = from.offset,
            Term::Bonuses => self.bonuses = from.bonuses.clone(),
            Term::Roll => self.roll = from.roll,
            Term::Staff => self.staff = from.staff,
            Term::Facility => self.facility = from.facility,
            Term::Say => self.say = from.say,
        }
    }

    /// How a term here compares with another package's for you: above zero
    /// is better for you.
    pub fn better(&self, t: Term, than: &Package) -> f64 {
        let flag = |a: bool, b: bool| f64::from(a as i8 - b as i8);
        match t {
            Term::Salary => self.salary - than.salary,
            Term::Years => f64::from(self.years) - f64::from(than.years),
            Term::Buyout => self.buyout - than.buyout,
            Term::Exit => than.exit - self.exit,
            Term::Offset => flag(than.offset, self.offset),
            Term::Bonuses => self.bonus_sum() - than.bonus_sum(),
            // Fewer wins to earn the year is better, none at all the worst.
            Term::Roll => {
                let of = |x: Option<u8>| x.map_or(0.0, |n| f64::from(30 - n.min(29)));
                of(self.roll) - of(than.roll)
            }
            Term::Staff => self.staff - than.staff,
            Term::Facility => flag(self.facility, than.facility),
            Term::Say => flag(self.say, than.say),
        }
    }

    pub fn bonus_sum(&self) -> f64 {
        self.bonuses.iter().map(|b| b.pays).sum()
    }

    pub fn contract(&self, through: i32) -> Contract {
        Contract { through, salary: self.salary, buyout_share: self.buyout, exit_share: self.exit, offset: self.offset }
    }
}

/// Why a table is open.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Why {
    /// A job offered to you.
    Job,
    /// A season past what he asked of you.
    Season,
    /// Your deal has run out.
    Expired,
    /// You asked for an extension and he said yes to talking.
    Asked,
    /// The interim tag comes off.
    Tag,
    /// You brought him another team's offer.
    Offer(String),
}

/// Why a kept head coach's review puts a new deal in front of him.
pub(crate) fn why_kept(expired: bool) -> Why {
    if expired { Why::Expired } else { Why::Season }
}

/// What he made of an ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Answer {
    /// Yes to all of it.
    Yes,
    /// He came part of the way.
    Moved,
    /// He gave nothing.
    Held,
    /// Your ask was out of this world.
    Wild,
    /// He ended it.
    Walked,
}

/// One round: what you asked, what he came to, and how he said it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Round {
    pub asked: Package,
    pub now: Package,
    pub lead: Option<Term>,
    pub answer: Answer,
    /// He called it his last number.
    pub last: bool,
    pub said: String,
    /// What you saw while he said it.
    pub tell: String,
    /// Your agent did the talking.
    #[serde(default)]
    pub agent: bool,
}

/// A deal under talk.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Table {
    pub employer: Employer,
    pub role: Role,
    pub why: Why,
    pub opened: Date,
    /// The last day it can be signed.
    pub until: Date,
    /// At your own job: the season before the new deal's first one. A new
    /// job's deal starts with your first season there.
    pub base: Option<i32>,
    /// What lies on the table now, and what he opened with.
    pub now: Package,
    pub first: Package,
    /// What you asked for last.
    #[serde(default)]
    pub asked: Option<Package>,
    #[serde(default)]
    pub rounds: Vec<Round>,
    /// He has said his last number, or shaken on yours.
    #[serde(default)]
    pub last: bool,
    #[serde(default)]
    pub agreed: bool,
    /// How much further than his first offer he would go, a year, all of it
    /// counted (hidden: it never reaches a screen).
    pub(crate) room: f64,
    /// How much he wants you, 0 to 1 (hidden).
    pub(crate) want: f64,
    /// His last number was not his last (hidden).
    #[serde(default)]
    pub(crate) bluff: bool,
}

impl Table {
    /// The last round he said this to you in.
    fn said_at(&self, line: &str) -> Option<usize> {
        self.rounds.iter().rposition(|r| r.said.contains(line))
    }
}

/// Which table: the offer at this place in your market, or the one at home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Offer(usize),
    Home,
}

/// Your own contract's state, kept on your career.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Mine {
    /// The table open at your own job.
    pub home: Option<Table>,
    /// What your deal carries beside its pay and length.
    pub live: Option<kept::Live>,
    pub agent: Option<agent::YourAgent>,
    /// The deals you worked under before this one.
    pub past: Vec<kept::Past>,
    /// The last time you took another team's offer to your boss.
    pub shopped: Option<Date>,
}

/// At a high school the staff's money is one more paid assistant.
pub const SCHOOL_STAFF: f64 = 0.1;
/// The most a deal adds to the staff's money elsewhere, and the step it is
/// talked in.
pub const STAFF_MOST: f64 = 0.3;
pub const STAFF_STEP: f64 = 0.05;

/// A draw of these talks, keyed by your career.
pub(crate) fn draw(w: &World, what: u64, id: u64) -> f64 {
    super::key(w, 0xDEA1_0000 ^ what, id)
}

/// Your coach and your job, when you have one.
pub(crate) fn your_job(w: &World) -> Option<(usize, Employer, Role)> {
    let me = market::me(w)?;
    let j = w.coaches.get(me)?.job?;
    Some((me, j.employer, j.role))
}

/// The terms open to talk at a job. Pay at a high school is the district's
/// scale, and an NFL deal is owed in full by the league's custom, so those
/// aren't up for talk.
pub fn open_terms(w: &World, e: Employer, role: Role) -> Vec<Term> {
    use Term::*;
    let head = role == Role::HeadCoach;
    match e {
        Employer::HighSchool(_) if head => vec![Staff, Facility],
        Employer::HighSchool(_) => Vec::new(),
        Employer::College(_) if head => vec![Salary, Years, Buyout, Exit, Offset, Bonuses, Roll, Staff, Facility],
        Employer::College(_) => vec![Salary, Years, Buyout, Exit, Offset, Bonuses],
        Employer::Nfl(t) if head => {
            use crate::world::pro::office::Power;
            let mut v = vec![Salary, Years, Bonuses, Staff, Facility];
            // Where the owner keeps the last word himself, or the coach has
            // it already, there is nothing to ask for.
            if w.clubs.get(t).is_some_and(|c| c.office.power == Power::Gm) {
                v.push(Say);
            }
            v
        }
        Employer::Nfl(_) => vec![Salary, Years, Bonuses],
        Employer::Other(_) => vec![Salary, Years],
    }
}

/// The longest deal a job gets: ten years at the top of the college game
/// (Kirby Smart, Dabo Swinney), seven elsewhere in the FBS and for an NFL
/// head coach, three to five below.
pub fn longest(w: &World, e: Employer, role: Role) -> u8 {
    use crate::world::data::Division;
    let head = role == Role::HeadCoach;
    match e {
        Employer::HighSchool(_) => 1,
        Employer::College(p) => {
            let prog = &w.programs[p];
            let power = prog.division == Division::FBS && prog.power_conference(w.year);
            match (head, prog.division) {
                (true, _) if power => 10,
                (true, Division::FBS) => 7,
                (true, Division::FCS | Division::D2) => 5,
                (true, _) => 3,
                (false, Division::FBS) if !matches!(role, Role::PositionCoach(_)) => 4,
                (false, Division::FBS) => 3,
                _ => 2,
            }
        }
        Employer::Nfl(_) => {
            if head {
                7
            } else {
                4
            }
        }
        Employer::Other(_) => 4,
    }
}

/// The games a season there has: the most wins a year can hang on.
pub fn games(w: &World, e: Employer) -> u8 {
    boss::goal_games(w, Team::from_employer(e)).clamp(4.0, 17.0) as u8
}

/// The man across the table: your boss at a head coach's table, the head
/// coach who hires you at an assistant's, with the money side of his
/// school's or club's boss behind him.
#[derive(Clone, Debug)]
pub struct Across {
    pub name: String,
    pub link: String,
    pub title: String,
    pub she: bool,
    pub honesty: f64,
    pub temper: f64,
    pub patience: f64,
    pub warmth: f64,
    pub tight: f64,
    pub meddling: f64,
    /// Whose trust in you moves.
    pub(crate) key: u64,
}

impl Across {
    pub fn pro(&self) -> Pro {
        Pro::of_she(self.she)
    }
}

pub fn across(w: &World, e: Employer, role: Role) -> Across {
    let team = Team::from_employer(e);
    let b: Cast = boss::boss(w, team);
    let hc = team.head_coach(w).filter(|&h| role != Role::HeadCoach && market::me(w) != Some(h));
    match hc {
        Some(h) => {
            let co = &w.coaches[h];
            let p = &co.personality;
            Across {
                name: co.name.clone(),
                link: coach_link(w, h),
                title: "Head coach".into(),
                she: pronoun::coach(w, h).she,
                // A coach's honesty at a table is what his loyalty says of him.
                honesty: 6.0 + 0.6 * p.loyalty,
                temper: p.temper,
                patience: 21.0 - p.temper,
                warmth: p.loyalty,
                tight: b.tight,
                meddling: b.meddling,
                key: crate::world::folk::coach_key(h),
            }
        }
        None => Across {
            link: b.link(),
            title: b.title.clone(),
            she: b.she,
            honesty: b.honesty,
            temper: b.temper,
            patience: b.patience,
            warmth: b.warmth,
            tight: b.tight,
            meddling: b.meddling,
            key: b.key(),
            name: b.name,
        },
    }
}

/// The table you mean.
pub fn table(w: &World, which: Which) -> Option<Table> {
    let c = w.career.as_ref()?;
    match which {
        Which::Home => c.deal.home.clone(),
        Which::Offer(k) => c.market.offers.get(k).map(|o| laid(w, o)),
    }
}

/// The table an offer lies on. One from a save before talks is laid out
/// from its pay and its years.
pub fn laid(w: &World, o: &market::Offer) -> Table {
    o.table.clone().unwrap_or_else(|| {
        let first = price::opening(w, o.employer, o.role, o.pay, Some(o.years));
        table_for(w, o.employer, o.role, first, 0, o.made, o.until)
    })
}

/// A new job's table: his opening terms, and how far he'd go for the man at
/// this place on his list (0 his first name).
pub(crate) fn table_for(
    w: &World,
    e: Employer,
    role: Role,
    first: Package,
    rank: usize,
    opened: Date,
    until: Date,
) -> Table {
    let want = price::want(w, e, role, rank);
    let room = price::room(w, e, role, &first, want);
    Table {
        employer: e,
        role,
        why: Why::Job,
        opened,
        until,
        base: None,
        now: first.clone(),
        first,
        asked: None,
        rounds: Vec::new(),
        last: false,
        agreed: false,
        room,
        want,
        bluff: false,
    }
}

/// Puts a table back after a round, with the offer's own line kept in step.
pub(crate) fn put(w: &mut World, which: Which, t: Table) {
    let Some(c) = w.career.as_mut() else { return };
    match which {
        Which::Home => c.deal.home = Some(t),
        Which::Offer(k) => {
            if let Some(o) = c.market.offers.get_mut(k) {
                o.pay = t.now.salary;
                o.years = t.now.years;
                o.table = Some(t);
            }
        }
    }
}

/// The last season a table's deal covers at `years` seasons.
pub fn through(w: &World, t: &Table, years: u8) -> i32 {
    let first = t.base.map_or_else(|| crate::world::staff::first_season_at(w, t.employer), |b| b + 1);
    first + i32::from(years) - 1
}

/// Your table is right before you're up: one whose last day has passed is
/// settled.
pub(crate) fn morning(w: &mut World, d: Date) {
    home::morning(w, d);
}

/// Your deal's day, after the world's own: one that ran out with nothing
/// said gets a new one on the table, and the season's marks pay.
pub(crate) fn day(w: &mut World, d: Date) {
    home::run_out(w, d);
    kept::day(w, d);
}

/// Your job changed hands (`seat::job_changed`): a table at the old one is
/// gone with it.
pub(crate) fn job_changed(w: &mut World) {
    let job = your_job(w);
    if let Some(c) = w.career.as_mut()
        && c.deal.home.as_ref().is_some_and(|t| job.is_none_or(|j| j.1 != t.employer || j.2 != t.role))
    {
        c.deal.home = None;
    }
}

/// Signs what lies on a table.
pub fn sign(w: &mut World, which: Which) -> Result<String, String> {
    match which {
        Which::Offer(k) => market::accept(w, k),
        Which::Home => home::sign(w),
    }
}

/// Leaves a table: a job offered to you is turned down, a talk at home ends
/// and your old deal runs on.
pub fn leave(w: &mut World, which: Which) -> Result<String, String> {
    match which {
        Which::Offer(k) => market::decline(w, k),
        Which::Home => home::leave(w),
    }
}

/// You took the job today on these terms: the deal the world wrote for the
/// hire becomes the one you agreed, and what goes with it starts.
pub(crate) fn signed_new(w: &mut World, o: &market::Offer) {
    let t = laid(w, o);
    let Some((me, e, role)) = your_job(w) else { return };
    if e != t.employer || role != t.role {
        return;
    }
    let first = w.coaches[me].job.map_or(w.year, |j| j.first_season());
    let through = first + i32::from(t.now.years.max(1)) - 1;
    // A high school pays by the year: a stipend, never a contract.
    if !matches!(e, Employer::HighSchool(_)) {
        deals::write(w, me, t.now.contract(through));
    }
    kept::start(w, e, role, t.now, first);
}
