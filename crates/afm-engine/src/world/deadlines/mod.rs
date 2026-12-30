//! Exploding offers (`docs/design/exploding-offers.md`): an offer with a day
//! on it. A staff tells a recruit that his place, or the extra it put on top
//! (a bigger NIL number, a promise on his role), is his only if he commits by
//! a date.
//!
//! Before it, an offer had no end and waiting cost a recruit nothing: he
//! held every school until his own day. So no staff, yours among them, could
//! turn its last place at a spot into an answer, and no kid ever had to ask
//! himself whether the place would still be there.
//!
//! What he does with a date is weighed, never rolled (`Weighed`):
//! - **The lead.** He only says yes to the school he puts first. A date
//!   lowers the lead that school needs over the next one, by what waiting
//!   now risks: how far he believes the place will be gone, times what he
//!   would lose with it (`need`).
//! - **His belief** reads what his side can see: the places the school has
//!   left at his spot, how far above its usual recruits he is (nobody
//!   believes a small school walks away from a five-star), whether this
//!   coach kept his dates before (`Store::names`), how often this one was
//!   moved, and for you the trust he and his family have in you.
//! - **The push.** Short notice, his pride, a family or a handler that wants
//!   time and a careful kid all raise the lead he needs (`Push`), and so
//!   does what going early costs him: the school next on his list he hasn't
//!   seen, and the weeks before his own day while he hasn't had his official
//!   visit to the school that asks.
//! - **His answer** comes late: nearly half of them wait for the last day
//!   (`answer_day`), and he gets his other visits in first
//!   (`recruiting::plan_visits`).
//! - **A pressed yes is softer** (`held_share`): for two months his word
//!   holds him less, the further he was from giving it on his own.
//!
//! AI staffs put dates on their own offers on the same rules (`staffs`);
//! yours are in `yours`. A date is the head coach's word: it ends with his
//! job, and what he does on the day follows him.
//!
//! Every size here is Claude's: proposed, not confirmed. How it works:
//! `docs/reference/how-it-works/recruiting.md`, "Exploding offers".

pub(crate) mod staffs;
pub(crate) mod talk;
pub mod yours;

use crate::same::Same;
use rayon::prelude::*;

use super::background::Decider;
use super::front_office as fo;
use super::recruiting as rec;
use super::season::key_uniform;
use super::{Person, Stage, World};
use crate::calendar::text::date_words;
use crate::calendar::{Date, Event, Kind, Level, Loudness};

/// Days a school leaves him alone once his place went with the date: it
/// gave the place to the next man on its board.
const BACK_OFF: i32 = 45;
/// Days a pressed yes stays softer, fading evenly.
const SOFT_DAYS: f64 = 60.0;
/// The most of his word's hold a pressed yes costs, on the first day of a
/// yes he was nowhere near giving on his own.
const SOFT_MOST: f64 = 0.5;
/// How pressed a yes has to be before anyone speaks of it as one.
const PRESSED: f32 = 0.35;
/// What choosing before he has seen the school next on his list costs, in
/// appeal points: half of what his official visit there would add
/// (`recruiting::OFFICIAL_PULL`), for he can't know he'd like it. Half of
/// this for a campus he knows already.
const UNSEEN: f64 = 0.01;
/// What a date costs for each week it comes before his own day, eight at
/// most, while he hasn't had his official visit to the school that asks:
/// after it he only waits for his own mind (`recruiting::visited_leader`).
const EARLY_WEEK: f64 = 0.002;
const EARLY_WEEKS: f64 = 8.0;
/// What losing the only offer he has weighs, in appeal points: nothing is
/// behind it.
const FEAR_ALONE: f64 = 0.15;
/// Days a date that ended stays on the books: past his signing day.
const KEEP_DAYS: i32 = 300;
/// What a coach's record with his dates keeps from one class to the next:
/// people forget.
const NAME_KEPT: f32 = 0.7;
/// Days an AI school's best number stays out after its day when its staff
/// left it on the table.
const LEFT_OUT: i32 = 30;

/// What ends when the day passes without his commitment.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Ends {
    /// The offer itself: his place goes to the next man.
    Place,
    /// Only what came with the date: the offer stands at what it was.
    Extra(Extra),
}

/// What came with a date and goes with it. An AI school's is its best
/// number, both fields empty.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Extra {
    /// Your two yearly numbers before the date (the school's, the
    /// collective's): they come back when it passes. None: no money hangs
    /// on the day.
    #[serde(default)]
    pub back: Option<(Option<f64>, Option<f64>)>,
    /// The promise on his case hangs on the day, and lapses with it.
    #[serde(default)]
    pub promise: bool,
}

/// Where a date stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum State {
    /// Running.
    Open,
    /// He committed to the school by it.
    Yes(Date),
    /// It passed, and the place (or the extra) went with it.
    Gone(Date),
    /// It passed, and the staff kept the offer out after all.
    Slid(Date),
    /// It was taken back: called off, pulled before the day, or the coach
    /// who gave it lost the job.
    Off(Date),
    /// He chose another school before it.
    Elsewhere(Date),
}

/// One date on one offer.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Deadline {
    /// The recruit's id.
    pub id: u32,
    /// The program.
    pub prog: usize,
    /// The head coach whose word it is.
    pub coach: u32,
    pub set: Date,
    /// The last day he can say yes, to the end of it.
    pub by: Date,
    pub ends: Ends,
    pub state: State,
    /// The day he makes up his mind.
    pub answers: Date,
    /// How often it was moved back.
    #[serde(default)]
    pub more: u8,
    /// The day he or his family asked for more time.
    #[serde(default)]
    pub asked: Option<Date>,
    /// You told him your day stands when he asked.
    #[serde(default)]
    pub stands: bool,
    /// The places left at his spot when it was set, as his side heard it.
    #[serde(default)]
    pub left: u8,
    /// How pressed his yes was, 0 (he would have said it anyway) to 1.
    #[serde(default)]
    pub soft: f32,
    /// A rival's date on a recruit of yours: you have heard of it.
    #[serde(default)]
    pub known: bool,
    /// The next man on that board at his spot when it was set.
    #[serde(default)]
    pub next: Option<u32>,
}

impl Deadline {
    pub fn open(&self) -> bool {
        self.state == State::Open
    }

    /// Days left to the end of its last day.
    pub fn days_left(&self, today: Date) -> i32 {
        today.days_to(self.by)
    }

    /// Only the extra ends with it.
    pub fn is_extra(&self) -> bool {
        matches!(self.ends, Ends::Extra(_))
    }

    /// He said yes because the day was running: what the letters, his story
    /// and the board say of it.
    pub fn was_pressed(&self) -> bool {
        self.soft >= PRESSED
    }

    /// The day it ended, however it did.
    pub fn ended(&self) -> Option<Date> {
        match self.state {
            State::Open => None,
            State::Yes(d) | State::Gone(d) | State::Slid(d) | State::Off(d) | State::Elsewhere(d) => Some(d),
        }
    }
}

/// Every date out on an offer and the ones just past, and what each head
/// coach did with his.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Store {
    /// By recruit, program and the day it was set.
    #[serde(default)]
    pub dates: Vec<Deadline>,
    /// A head coach's record with his dates, by his id: how many he kept
    /// (the place was gone after the day) and how many slid (he left it
    /// out, moved the day or took it back). Fades from class to class.
    #[serde(default)]
    pub names: Vec<(u32, f32, f32)>,
    /// What his side said about a date of yours, by recruit and day: why he
    /// wants more time, why he let it pass (a clause, for your letters).
    #[serde(default)]
    pub told: Vec<(u32, Date, String)>,
}

impl Store {
    /// Every date on one recruit.
    pub fn of(&self, id: u32) -> &[Deadline] {
        let a = self.dates.partition_point(|x| x.id < id);
        let b = a + self.dates[a..].partition_point(|x| x.id == id);
        &self.dates[a..b]
    }

    fn at(&self, id: u32, prog: usize, f: impl Fn(&Deadline) -> bool) -> Option<usize> {
        let a = self.dates.partition_point(|x| x.id < id);
        let n = self.of(id).iter().rposition(|x| x.prog == prog && f(x))?;
        Some(a + n)
    }

    /// Puts a new date in its place in the list; returns where.
    pub(crate) fn put(&mut self, x: Deadline) -> usize {
        let k = self.dates.partition_point(|y| (y.id, y.prog, y.set) <= (x.id, x.prog, x.set));
        self.dates.insert(k, x);
        k
    }

    /// A coach kept a date (`by` in `kept`) or let one slide (in `slid`).
    fn book(&mut self, coach: u32, kept: f32, slid: f32) {
        match self.names.binary_search_by_key(&coach, |x| x.0) {
            Ok(k) => {
                self.names[k].1 += kept;
                self.names[k].2 += slid;
            }
            Err(k) => self.names.insert(k, (coach, kept, slid)),
        }
    }

    /// What his side told you on a day about your date.
    pub fn told(&self, id: u32, d: Date) -> Option<&str> {
        self.told.iter().rev().find(|t| t.0 == id && t.1 == d).map(|t| t.2.as_str())
    }

    /// (kept, slid) of a coach.
    pub fn name(&self, coach: u32) -> (f32, f32) {
        self.names.binary_search_by_key(&coach, |x| x.0).map_or((0.0, 0.0), |k| (self.names[k].1, self.names[k].2))
    }
}

/// How many times as often AI staffs name a day than they do in the game:
/// 1, but for the measure's switch (tooling only): `AFM_DATES=off` builds
/// the world without a date on any AI offer, `AFM_DATES=2` with twice the
/// chance.
pub(crate) fn often() -> f64 {
    static OFTEN: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| match std::env::var("AFM_DATES") {
        Ok(v) if v == "off" => 0.0,
        Ok(v) => v.parse().unwrap_or(1.0),
        Err(_) => 1.0,
    });
    *OFTEN
}

// --- What the rest of recruiting reads -----------------------------------------------------

/// The date running on program `j`'s offer to a recruit.
pub fn open_on(w: &World, id: u32, j: usize) -> Option<&Deadline> {
    w.deadlines.of(id).iter().rev().find(|x| x.prog == j && x.open())
}

/// The last date program `j` put on its offer to him, running or not.
pub fn last_on(w: &World, id: u32, j: usize) -> Option<&Deadline> {
    w.deadlines.of(id).iter().rev().find(|x| x.prog == j)
}

/// The day of the first date running out on him, whoever set it: he gets
/// his visits in before it.
pub(crate) fn earliest(w: &World, id: u32) -> Option<Date> {
    w.deadlines.of(id).iter().filter(|x| x.open()).map(|x| x.by).min()
}

/// Whether program `j` gave his place away on the day and still leaves him
/// alone.
pub(crate) fn barred(w: &World, id: u32, j: usize, today: Date) -> bool {
    last_on(w, id, j).is_some_and(|x| match x.state {
        State::Gone(d) => x.ends == Ends::Place && d.days_to(today) < BACK_OFF,
        _ => false,
    })
}

/// The programs that gave his place away on their day and leave him alone
/// ([`barred`]), nearly always none.
pub(crate) fn shut(w: &World, id: u32, today: Date) -> Vec<usize> {
    let of = w.deadlines.of(id);
    let mut v: Vec<usize> = of.iter().map(|x| x.prog).filter(|&j| barred(w, id, j, today)).collect();
    v.dedup();
    v
}

/// Whether an AI school's best number is out to him today, for a day it
/// named (or left out after one).
pub(crate) fn raised(w: &World, id: u32, j: usize) -> bool {
    last_on(w, id, j).is_some_and(|x| {
        x.ends == Ends::Extra(Extra::default())
            && match x.state {
                State::Open => true,
                State::Slid(d) => d.days_to(w.today) < LEFT_OUT,
                _ => false,
            }
    })
}

/// How much of his word's hold on him stands (`recruiting::stickiness`): 1,
/// less for two months when he gave it on a date before he was ready.
pub(crate) fn held_share(w: &World, id: u32, j: usize) -> f64 {
    let Some(x) = last_on(w, id, j) else { return 1.0 };
    let State::Yes(d) = x.state else { return 1.0 };
    let fade = 1.0 - d.days_to(w.today).max(0) as f64 / SOFT_DAYS;
    1.0 - SOFT_MOST * x.soft as f64 * fade.clamp(0.0, 1.0)
}

/// Whether a date running or just past makes anything of this recruit
/// different (the signing stage asks once a recruit).
pub(crate) fn touched(w: &World, id: u32) -> bool {
    !w.deadlines.of(id).is_empty()
}

// --- What a date weighs with him -----------------------------------------------------------

/// What being pushed costs a school with him, part by part, in appeal
/// points on the lead it needs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Push {
    /// Under a week is a push; a day or two is an ambush.
    pub notice: f64,
    /// Nobody tells him when to decide.
    pub pride: f64,
    /// Whoever decides at home wants time.
    pub family: f64,
    /// A loyal or careful kid wants to be sure before he gives his word.
    pub sure: f64,
    /// A competitor likes the chase (below nothing).
    pub nerve: f64,
    /// He'd choose without the official visit to the school next on his
    /// list.
    pub unseen: f64,
    /// He'd choose weeks before his own day, and before his official visit
    /// to the school that asks.
    pub early: f64,
}

impl Push {
    pub fn sum(&self) -> f64 {
        (self.notice + self.pride + self.family + self.sure + self.nerve + self.unseen + self.early).max(0.0)
    }
}

/// The push of a date `days` away when he heard of it: what lies in him, his
/// home and the notice ([`weighed`] adds what going early costs him).
pub(crate) fn push_of(p: &Person, days: i32) -> Push {
    let t = &p.player.personality.traits;
    let over = |x: u8| ((x as f64 - 10.0) / 10.0).clamp(0.0, 1.0);
    let under = |x: u8| ((10.0 - x as f64) / 10.0).clamp(0.0, 1.0);
    Push {
        notice: match days {
            ..=2 => 0.025,
            3..=6 => 0.01,
            _ => 0.0,
        },
        pride: 0.02 * over(t.ego),
        family: match p.family.decider {
            Decider::Himself => 0.0,
            Decider::Parent | Decider::Grandparent => 0.008,
            Decider::Handler => 0.015,
        },
        sure: 0.008 * over(t.loyalty) + 0.008 * under(t.adaptability),
        nerve: -0.006 * ((p.player.personality.competitiveness - 10.0) / 10.0).clamp(0.0, 1.0),
        ..Push::default()
    }
}

/// Whether he has had his official visit to a school.
pub(crate) fn had_official(p: &Person, j: usize) -> bool {
    p.cal.visits.iter().any(|v| v.0 == j && v.2 == super::Visit::Official)
}

/// What choosing now costs him with the school next on his list: the
/// weekend there he hasn't had.
fn unseen(w: &World, p: &Person, next: &super::Program) -> f64 {
    match had_official(p, next.id) {
        true => 0.0,
        false if rec::knows_campus(&w.high_schools, p, next) => UNSEEN / 2.0,
        false => UNSEEN,
    }
}

/// What a date costs for the weeks it comes before his own day.
fn early(w: &World, i: usize, j: usize) -> f64 {
    if had_official(&w.people[i], j) {
        return 0.0;
    }
    let own = super::scouting::services::decision_day(w, i);
    let weeks = own.map_or(0.0, |d| (w.today.days_to(d) as f64 / 7.0).clamp(0.0, EARLY_WEEKS));
    EARLY_WEEK * weeks
}

/// The lead a school needs on the day he answers. On his own day he wants
/// `bar`: what seeing the others out is worth to him. With a date, waiting
/// loses him the place `q` of the time, and with it the lead the school has
/// (he falls to the next one, or to nothing when it is `alone`); when only
/// an `extra` ends, he loses that.
pub(crate) fn need(bar: f64, push: f64, q: f64, extra: Option<f64>, alone: bool) -> f64 {
    let asked = bar + push;
    let v = match extra {
        Some(e) => asked - q * e.max(0.0),
        None => (asked - if alone { q * FEAR_ALONE } else { 0.0 }) / (1.0 + q),
    };
    v.max(0.0)
}

/// What a date weighs with him today, and why.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weighed {
    /// The school's lead over his next one, in appeal points (below nothing:
    /// another school is first).
    pub lead: f64,
    /// Nobody else has offered him.
    pub alone: bool,
    /// His best other school.
    pub next: Option<usize>,
    /// The lead it would need today with no date on it.
    pub bar: f64,
    /// The lead it needs on the day he answers.
    pub need: f64,
    /// How far he believes the day means it, 0 to 1.
    pub belief: f64,
    pub push: Push,
    /// What the extra is worth to him (None: the place itself ends).
    pub extra: Option<f64>,
}

impl Weighed {
    /// He would take it today.
    pub fn yes(&self) -> bool {
        self.lead >= self.need
    }

    /// He would have said yes with no date on it.
    pub fn own_yes(&self) -> bool {
        self.lead >= self.bar
    }

    /// How pressed his yes is, 0 to 1.
    fn pressed(&self) -> f64 {
        ((self.bar - self.lead) / self.bar.max(1e-6)).clamp(0.0, 1.0)
    }
}

/// The stars a program's recruits usually have: its men of the last two
/// classes, with a few middling ones so a thin roster reads sanely.
pub(crate) fn usual_stars(w: &World, j: usize) -> f64 {
    let (n, sum) = w.programs[j]
        .roster
        .iter()
        .map(|&x| &w.people[x])
        .filter(|p| p.college_seasons <= 2)
        .fold((0u32, 0u32), |a, p| (a.0 + 1, a.1 + rec::recruiting_stars(p) as u32));
    (sum as f64 + 8.0 * 2.5) / (n as f64 + 8.0)
}

/// A coach's record with his dates as the trail reads it, 0 to 1: about two
/// in three for a man with none.
pub(crate) fn record(w: &World, coach: u32) -> f64 {
    let (kept, slid) = w.deadlines.name(coach);
    record_of(kept, slid)
}

fn record_of(kept: f32, slid: f32) -> f64 {
    (kept as f64 + 2.0) / (kept as f64 + slid as f64 + 3.0)
}

/// How far he believes a date on program `j`'s offer means what it says:
/// what his side can see (`mod` head). `left` the places at his spot as he
/// heard it, `more` how often the day was moved.
pub(crate) fn belief(w: &World, i: usize, j: usize, coach: u32, left: u8, more: u8, extra: bool) -> f64 {
    let p = &w.people[i];
    let gap = rec::recruiting_stars(p) as f64 - usual_stars(w, j);
    let wanted = if gap > 0.0 { -0.12 * gap } else { -0.08 * gap };
    let seen = if extra {
        // Money and a role are the staff's to move: no place to count.
        0.75 + 0.5 * wanted
    } else {
        0.6 + wanted
            + match left {
                0 => 0.25,
                1 => 0.2,
                2 => 0.08,
                _ => -0.1,
            }
    };
    // The dates this school let pass with him before.
    let before = w.deadlines.of(p.player.id).iter().filter(|x| x.prog == j && !x.open()).count().min(2);
    let seen = (seen - 0.1 * more as f64 - 0.15 * before as f64).clamp(0.05, 0.95);
    let name = 0.3 + 0.75 * record(w, coach);
    let trust = if fo::program(w) == Some(j) {
        use super::folk::claims::Ear;
        use super::folk::promise::{Hearer, trust_part};
        0.7 + 0.6 * trust_part(w, i, Hearer::Out(j, Ear::Decider))
    } else {
        1.0
    };
    (seen * name * trust).clamp(0.03, 0.95)
}

/// What a date on an AI school's offer weighs with him today: his race as
/// the school's own staff would read it (`front_office::college::race_at`),
/// answered by the rule he answers yours with. The weeks he meant to wait
/// (`recruiting::WAIT_WEEKS`) are his habit, what the lead he'd need with no
/// date on it grows with; asked for a day, he weighs what waiting is worth
/// ([`early`]) against what it risks.
pub(crate) fn weigh(w: &World, i: usize, x: &Deadline) -> Option<Weighed> {
    let _paid = rec::PaidScope::open(w);
    let race = fo::college::race_at(w, i);
    let mine = race.iter().find(|r| r.0 == x.prog)?.1;
    let next = race.iter().find(|r| r.0 != x.prog);
    let lead = next.map_or(rec::AI_ALONE, |n| mine - n.1);
    let weeks = if rec::visited_leader(&w.people[i], &race) {
        0.0
    } else {
        super::scouting::services::decision_day(w, i).map_or(0.0, |d| (w.today.days_to(d) as f64 / 7.0).max(0.0))
    };
    let own = fo::college::hs_bar(w, i);
    let extra = x.is_extra().then(|| rec::raise_worth(w, x.prog, i));
    let r = weighed(w, i, x, lead, next.map(|n| n.0), own, extra);
    Some(Weighed { bar: own * (1.0 + weeks / rec::WAIT_WEEKS), ..r })
}

/// A date against `bar`, the lead he wants on his own day.
fn weighed(w: &World, i: usize, x: &Deadline, lead: f64, next: Option<usize>, bar: f64, extra: Option<f64>) -> Weighed {
    let p = &w.people[i];
    let push = Push {
        unseen: next.map_or(0.0, |k| unseen(w, p, &w.programs[k])),
        early: early(w, i, x.prog),
        ..push_of(p, x.set.days_to(x.by))
    };
    let q = belief(w, i, x.prog, x.coach, x.left, x.more, extra.is_some());
    let alone = next.is_none();
    Weighed { lead, alone, next, bar, need: need(bar, push.sum(), q, extra, alone), belief: q, push, extra }
}

/// The seed of the draws on one date.
fn seed_of(w: &World, x: &Deadline) -> u64 {
    w.options.seed as u64 ^ (x.prog as u64) << 40 ^ (x.set.0 as u64) << 16
}

/// The day he makes up his mind: people use the time they are given. Nearly
/// half answer on the last day, three in ten the day before, the rest in
/// the second half of it.
pub(crate) fn answer_day(seed: u64, id: u32, set: Date, by: Date) -> Date {
    let n = set.days_to(by);
    let u = key_uniform(seed ^ 0xDA7E, id as u64);
    if n <= 2 || u < 0.45 {
        by
    } else if u < 0.75 {
        by.add(-1)
    } else {
        let back = 2 + ((u - 0.75) / 0.25 * (n / 2 - 1).max(0) as f64) as i32;
        by.add(-back.min(n - 1))
    }
}

/// The day he or his family asks for more time, if they do.
fn ask_day(x: &Deadline, yours: bool) -> Date {
    // Yours leaves you a day to answer.
    x.by.add(if yours && x.set.days_to(x.by) >= 4 { -2 } else { -1 }).max(x.set)
}

/// Whether he or his family asks for more time: this school is in it for
/// him, he isn't there yet, and the people around him want the days. A
/// school he hasn't seen yet near the top of his list is the usual reason.
fn wants_time(w: &World, i: usize, x: &Deadline, r: &Weighed) -> bool {
    if x.asked.is_some() || r.yes() || r.lead < -0.03 {
        return false;
    }
    let p = &w.people[i];
    let t = &p.player.personality.traits;
    let unseen = r.next.is_some_and(|k| !had_official(p, k));
    let chance =
        0.25 + match p.family.decider {
            Decider::Himself => 0.0,
            Decider::Parent | Decider::Grandparent => 0.2,
            Decider::Handler => 0.1,
        } + if unseen { 0.15 } else { 0.0 }
            + if r.lead > 0.0 { 0.1 } else { 0.0 }
            - 0.01 * (t.ego as f64 - 10.0)
            - 0.01 * (t.temper as f64 - 10.0);
    key_uniform(seed_of(w, x) ^ 0xA5C, x.id as u64) < chance
}

// --- When something happens to one ---------------------------------------------------------

/// He gives his word to program `j` (`recruiting::commit_now`, before it is
/// on him): his dates end. The one from `j` was answered, and how pressed
/// that yes was is read now; the others lost him.
pub(crate) fn committed(w: &mut World, i: usize, j: usize, d: Date) {
    let id = w.people[i].player.id;
    if !w.deadlines.of(id).iter().any(Deadline::open) {
        return;
    }
    let soft = open_on(w, id, j).copied().map_or(0.0, |x| {
        let r = if fo::program(w) == Some(j) { yours::weigh(w, i, &x) } else { weigh(w, i, &x) };
        // Before the day he answers, a yes is his own.
        r.map_or(0.0, |r| r.pressed())
    });
    let mut yes = false;
    let a = w.deadlines.dates.partition_point(|x| x.id < id);
    for x in w.deadlines.dates[a..].iter_mut().take_while(|x| x.id == id).filter(|x| x.open()) {
        if x.prog == j {
            x.state = State::Yes(d);
            x.soft = soft as f32;
            yes = true;
        } else {
            x.state = State::Elsewhere(d);
        }
    }
    if yes {
        count(w, j, Counted::Yes);
    }
}

/// The offers of these programs to him are gone for another reason (an
/// injury, trouble): a day on one of them has nothing left to end.
pub(crate) fn offers_ended(w: &mut World, id: u32, from: &[usize], d: Date) {
    let a = w.deadlines.dates.partition_point(|x| x.id < id);
    for x in w.deadlines.dates[a..].iter_mut().take_while(|x| x.id == id) {
        if x.open() && from.contains(&x.prog) {
            x.state = State::Off(d);
        }
    }
}

/// Program `j` drops football (`recruiting::release_class`): the days on its
/// offers end with it, and nobody answers one any more.
pub(crate) fn school_ends(w: &mut World, j: usize, d: Date) {
    for x in w.deadlines.dates.iter_mut().filter(|x| x.prog == j && x.open()) {
        x.state = State::Off(d);
    }
}

/// What the season's log counts of a program's dates (`CalendarLog::
/// offer_dates`), by division.
#[derive(Clone, Copy)]
pub(crate) enum Counted {
    Set = 0,
    Yes,
    Gone,
    Slid,
    More,
}

pub(crate) fn count(w: &mut World, j: usize, what: Counted) {
    let k = w.programs[j].division as usize;
    w.log.offer_dates[k][what as usize] += 1;
}

/// What a due date comes to tonight, read before anything changes.
enum Tonight {
    /// The coach who gave it is gone, or he is.
    Void,
    Yes,
    /// He asks for more time, and the staff gives it (or not).
    Asks(bool, Weighed),
    /// The day is over: the staff keeps its word (or doesn't), and his
    /// reason.
    Over(bool, Weighed),
}

/// 8:00 PM, after the day's commitments: the dates that end tonight, the
/// ones answered today and the calls for more time.
pub(crate) fn evening(w: &mut World, d: Date) {
    if w.deadlines.dates.is_empty() {
        return;
    }
    if d == w.dates.signing_day.add(1) {
        for n in &mut w.deadlines.names {
            n.1 *= NAME_KEPT;
            n.2 *= NAME_KEPT;
        }
        w.deadlines.names.retain(|n| n.1 + n.2 > 0.1);
    }
    w.deadlines.dates.retain(|x| x.by.days_to(d) < KEEP_DAYS);
    w.deadlines.told.retain(|t| t.1.days_to(d) < KEEP_DAYS);
    let wr: &World = w;
    let mine = fo::program(wr);
    // The ones whose mind is made up and who announce in a few days.
    let told: std::collections::HashMap<u32, usize> = wr.announcements.iter().map(|a| (a.2, a.3)).collect();
    let due: Vec<(usize, usize)> = wr
        .deadlines
        .dates
        .iter()
        .enumerate()
        .filter(|(_, x)| {
            // He answers yours any evening once his mind is made up, for you
            // may still add to it; an AI school's on that day and the last.
            let yours = mine == Some(x.prog);
            x.open()
                && (if yours { d >= x.answers } else { d == x.answers }
                    || d >= x.by
                    || d == ask_day(x, yours)
                    || coach_of(wr, x.prog) != Some(x.coach))
        })
        .filter_map(|(k, x)| Some((k, wr.person_at(x.id)?)))
        .collect();
    if due.is_empty() {
        return;
    }
    // Read together while the world stands still, on all cores: the races
    // of one evening share the same schools' lines.
    let paid = rec::PaidScope::open(wr);
    let read: Vec<(Deadline, usize, Tonight)> = due
        .par_iter()
        .filter_map(|&(k, i)| {
            let x = wr.deadlines.dates[k];
            let p = &wr.people[i];
            let yours = mine == Some(x.prog);
            if coach_of(wr, x.prog) != Some(x.coach) || p.stage != Stage::HighSchool || p.cal.signed.is_some() {
                return Some((x, i, Tonight::Void));
            }
            // His mind is made up: his own day tells it, unless it was for
            // another school and this day comes first.
            match told.get(&x.id) {
                Some(&j) if j == x.prog && x.by.days_to(d) < 8 => return None,
                _ => {}
            }
            let Some(r) = (if yours { yours::weigh(wr, i, &x) } else { weigh(wr, i, &x) }) else {
                // The school is out of his race: nothing is left to end.
                return (d >= x.by).then_some((x, i, Tonight::Void));
            };
            if d >= x.answers && r.yes() && !told.contains_key(&x.id) {
                return Some((x, i, Tonight::Yes));
            }
            if d == ask_day(&x, yours) && !told.contains_key(&x.id) && wants_time(wr, i, &x, &r) {
                return Some((x, i, Tonight::Asks(!yours && staffs::gives_time(wr, i, &x), r)));
            }
            (d >= x.by).then(|| (x, i, Tonight::Over(yours || staffs::keeps(wr, i, &x), r)))
        })
        .collect();
    drop(paid);
    for (x, i, what) in read {
        // An answer tonight may have ended this one already.
        let Some(k) = w.deadlines.at(x.id, x.prog, Deadline::open) else { continue };
        let yours = mine == Some(x.prog);
        match what {
            // He signed first, or the word went with the coach who gave it.
            Tonight::Void => {
                w.deadlines.dates[k].state = match w.people[i].cal.signed.map(|s| s.program) {
                    Some(j) if j == x.prog => State::Yes(d),
                    Some(_) => State::Elsewhere(d),
                    None => State::Off(d),
                }
            }
            Tonight::Yes if yours => {
                yours::says_yes(w, &x, d);
            }
            Tonight::Yes => staffs::says_yes(w, i, &x, d),
            Tonight::Asks(given, r) => {
                w.deadlines.dates[k].asked = Some(d);
                if yours {
                    let why = why_time(w, i, &r);
                    w.deadlines.told.push((x.id, d, why));
                }
                if given {
                    more_time(w, k, x.by.add(7));
                }
            }
            Tonight::Over(kept, r) => over(w, i, &x, d, kept, &r),
        }
    }
}

/// The program's head coach, by his id: whose word a date is.
pub(crate) fn coach_of(w: &World, j: usize) -> Option<u32> {
    w.programs.get(j)?.head_coach.map(|c| w.coaches[c].id as u32)
}

/// The day moves back to `to`, and he takes his time again.
fn more_time(w: &mut World, k: usize, to: Date) {
    let seed = w.options.seed as u64;
    let today = w.today;
    let x = &mut w.deadlines.dates[k];
    x.by = to;
    x.more = x.more.saturating_add(1);
    x.answers = answer_day(seed ^ (x.prog as u64) << 40 ^ (x.more as u64) << 8, x.id, today, to);
    let j = x.prog;
    count(w, j, Counted::More);
}

/// The day is over without his word: the place (or the extra) goes with it
/// when the staff keeps its word, and stays out when it doesn't.
fn over(w: &mut World, i: usize, x: &Deadline, d: Date, kept: bool, r: &Weighed) {
    let why = why_not(w, i, x.prog, r);
    if fo::program(w) == Some(x.prog) {
        w.deadlines.told.push((x.id, d, why.clone()));
        yours::passed(w, i, x, d, &why);
    } else if kept {
        gone(w, i, x, d, Some(&why));
    } else {
        staffs::slides(w, i, x, d, &why);
    }
}

/// Ends a date with his place (or the extra) gone. `why` is the clause on
/// why he let it pass, for his story; None when he called to say yes and the
/// place had been filled, which is nobody's word to keep.
fn gone(w: &mut World, i: usize, x: &Deadline, d: Date, why: Option<&str>) {
    let Some(k) = w.deadlines.at(x.id, x.prog, Deadline::open) else { return };
    w.deadlines.dates[k].state = State::Gone(d);
    if why.is_some() {
        w.deadlines.book(x.coach, 1.0, 0.0);
    }
    count(w, x.prog, Counted::Gone);
    let j = x.prog;
    let school = w.program_name(j).to_string();
    let place = x.ends == Ends::Place;
    let by = date_words(x.by);
    let seed = seed_of(w, x);
    w.kept.note_day(d, i);
    let p = &mut w.people[i];
    if place {
        p.cal.offers.retain(|&o| o != j);
        p.cal.early_offers.retain(|o| o.0 != j);
    }
    let (age, stars) = (p.row_age(), rec::recruiting_stars(p));
    let (id, name, pos) = (p.player.id, p.name.clone(), p.player.position);
    let line = pick(seed ^ 0x11, id, 3);
    let note = match (why, place) {
        (None, _) if line == 0 => {
            format!("At {age} he called {school} to say yes inside its date of {by}, and his place had been filled.")
        }
        (None, _) => {
            format!(
                "At {age} he was ready to say yes to {school} by {by}, but another recruit had taken the last place first."
            )
        }
        (Some(why), true) => match line {
            0 => format!("At {age} he let {school}'s date of {by} pass, and his place went with it: {why}."),
            1 => format!(
                "At {age} {school} wanted his word by {by} and gave the place to its next man when it didn't come: {why}."
            ),
            _ => format!("At {age} an offer from {school} ran out on {by}: {why}."),
        },
        (Some(why), false) => match line {
            0 => format!("At {age} {school} put its best number on the table until {by}. He let it go: {why}."),
            1 => format!("At {age} {school}'s bigger NIL number ran out on {by} without his word: {why}."),
            _ => format!(
                "At {age} he wouldn't be bought by a date: {school}'s best number was gone after {by}, and {why}."
            ),
        },
    };
    p.note(note);
    if place && stars >= 4 {
        let text = match (why, line) {
            (None, _) => {
                format!("{stars}-star {pos} {name} wanted to say yes to {school}, but his place there was gone.")
            }
            (_, 0) => format!("{school} moves on from {stars}-star {pos} {name}: its date passed without his word."),
            (_, 1) => format!("{stars}-star {pos} {name} lets {school}'s deadline pass, and the offer is gone."),
            _ => {
                format!("No answer from {stars}-star {pos} {name} by {by}, so {school} takes its offer off the table.")
            }
        };
        w.calendar.post(
            Event::new(d, Level::Recruiting, Kind::Commitment, Loudness::Small, text)
                .program(j)
                .person(id, &name)
                .school_link(j, &school),
        );
    }
}

/// One of `n` ways to say it, the same each time it is asked.
pub(crate) fn pick(seed: u64, id: u32, n: usize) -> usize {
    ((key_uniform(seed ^ 0x3A17, id as u64) * n as f64) as usize).min(n - 1)
}

/// Why he wants more time, a clause as his side puts it tonight: a school
/// he hasn't seen yet, his people at home, or himself.
fn why_time(w: &World, i: usize, r: &Weighed) -> String {
    let p = &w.people[i];
    let id = p.player.id;
    let seed = w.options.seed as u64 ^ (w.today.0 as u64) << 20 ^ 0x71;
    let say = |v: &[&str]| v[pick(seed, id, v.len())].to_string();
    let home = p.family.decider != Decider::Himself;
    match r.next.filter(|&k| !had_official(p, k)) {
        Some(k) if !home || key_uniform(seed ^ 0x72, id as u64) < 0.55 => {
            let o = w.program_name(k);
            match (rec::knows_campus(&w.high_schools, p, &w.programs[k]), pick(seed, id, 3)) {
                (false, 0) => format!("he hasn't seen {o} yet and wants to before he decides"),
                (false, 1) => format!("he owes {o} a visit first"),
                (false, _) => format!("he won't tell {o} no without having been there"),
                (true, 0) => format!("he wants his official visit to {o} first"),
                (true, 1) => format!("he hasn't had his weekend with the staff at {o} yet"),
                (true, _) => format!("he won't tell {o} no before his official visit there"),
            }
        }
        _ => match p.family.decider {
            Decider::Handler if r.alone => say(&[
                "he's sure more schools will call, and wants to hear them first",
                "he doesn't believe yours stays the only offer",
            ]),
            Decider::Handler => say(&[
                "other schools are still calling, and he wants to hear them out",
                "he isn't done listening to the other schools",
            ]),
            Decider::Parent | Decider::Grandparent => say(&[
                "they want to talk it through at home first",
                "nobody at home wants to rush this",
                "it's four years of his life, and they want to be sure",
            ]),
            Decider::Himself => say(&[
                "he wants to be sure before he gives his word",
                "he needs a few more days to think it through",
                "he wants to talk to his high school coach first",
            ]),
        },
    }
}

/// Why he let program `j`'s date pass, a clause: what weighed most.
pub(crate) fn why_not(w: &World, i: usize, j: usize, r: &Weighed) -> String {
    let p = &w.people[i];
    let seed = w.options.seed as u64 ^ (w.today.0 as u64) << 20;
    let say = |v: &[&str]| v[pick(seed, p.player.id, v.len())].to_string();
    if r.lead < 0.0
        && let Some(k) = r.next
    {
        let other = w.program_name(k);
        return match pick(seed, p.player.id, 3) {
            0 => format!("{other} was still first with him"),
            1 => format!("he liked {other} better"),
            _ => format!("he wasn't giving up on {other}"),
        };
    }
    let parts = [
        (r.push.family / 0.012, 0),
        (r.push.pride / 0.016, 1),
        (r.push.notice / 0.02, 2),
        ((0.45 - r.belief) / 0.3, 3),
        (r.push.unseen / 0.012, 4),
        (r.push.early / 0.016, 5),
        (0.4, 6),
    ];
    let top = parts.iter().max_by(|a, b| a.0.same_cmp(&b.0).then(b.1.cmp(&a.1))).map_or(6, |x| x.1);
    match top {
        0 if p.family.decider == Decider::Handler && r.alone => say(&[
            "his trainer was sure more offers would come",
            "his trainer wouldn't let him take the first offer he got",
        ]),
        0 if p.family.decider == Decider::Handler => {
            say(&["his trainer wasn't done shopping him", "his trainer wanted to hear every other school"])
        }
        0 => say(&[
            "his family wanted more time",
            "his family wouldn't be rushed",
            "they weren't ready to decide at home",
        ]),
        1 => say(&[
            "he wouldn't be told when to decide",
            "he took the date as an insult",
            "nobody sets his clock for him",
        ]),
        2 => say(&["it came too fast for him", "a few days weren't enough for him"]),
        3 => say(&["he never believed the place would be gone", "he thought they were bluffing"]),
        4 => {
            let other = r.next.map_or("his other schools", |k| w.program_name(k));
            match pick(seed, p.player.id, 2) {
                0 => format!("he wanted his weekend at {other} first"),
                _ => format!("he still had a visit to {other} on his mind"),
            }
        }
        5 => {
            let school = w.program_name(j);
            match pick(seed, p.player.id, 2) {
                0 => format!("he hadn't had his official visit to {school} yet"),
                _ => format!("he meant to decide after an official visit to {school}"),
            }
        }
        _ => say(&["he wanted to be sure", "he wasn't ready to give his word", "he meant to see his recruitment out"]),
    }
}
