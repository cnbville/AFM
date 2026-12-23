//! A donor's book (live talks with people who think, lane MT1;
//! `docs/design/talk-understanding.md`, section 9).
//!
//! One book for the money a donor gives your program outside a building
//! pledge's own record, tied to the man himself (his donor id, never the
//! booster seat he holds): what he gave and when, what he gives each year
//! and how many years are paid, and what rests on a condition. A pledge to
//! a room in the drive is kept where every pledge is (`pledges`), and the
//! book points to it. The talks and the capital screens read and write the
//! same book, so the same money can't be asked for twice.
//!
//! - **Real terms.** Each gift is an amount in dollars, a way (now, each
//!   year for a number of years, or a pledge to a room) and, when he set
//!   one, a condition: a named recruit signs with the program by a day.
//!   Never changed into other dollars, years or another pot.
//! - **Money on a condition isn't money yet.** A held gift isn't in the
//!   collective, isn't a pledge and doesn't count toward a drive. On the
//!   day the recruit signs with the program it is given; the day he signs
//!   elsewhere, or the day passes, it is freed (`settle`). Nobody broke a
//!   promise when it is freed.
//! - **What he has left** (`left`): what he could truly give over a drive
//!   (`Donor::capacity`), at this school's share of his giving, less what
//!   he gave, owes or holds on a condition here in the last `SPAN_YEARS`.
//!
//! Money to the collective goes into the money the program can pay its
//! players this money year (`Collective::budget`), and a yearly gift pays
//! each of its later years on the money year's day (1 July), as pledges
//! do. Sizes are proposed, not confirmed.

use crate::calendar::{Date, Level, Loudness};
use crate::world::World;

/// How a gift is given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Way {
    /// Money now, into the collective.
    #[default]
    Now,
    /// Money into the collective each year, for its years: the first year
    /// at once, each later year on the money year's day.
    Yearly,
    /// A pledge to a room in the drive (paid over years by `pledges`).
    Pledge,
}

impl Way {
    pub fn key(self) -> &'static str {
        match self {
            Way::Now => "now",
            Way::Yearly => "yearly",
            Way::Pledge => "pledge",
        }
    }

    pub fn parse(s: &str) -> Option<Way> {
        match s.trim().to_lowercase().replace([' ', '-'], "_").as_str() {
            "now" | "once" | "give" => Some(Way::Now),
            "yearly" | "each_year" | "every_year" | "give_yearly" => Some(Way::Yearly),
            "pledge" | "room" | "drive" => Some(Way::Pledge),
            _ => None,
        }
    }
}

/// Where a gift stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum State {
    /// Waiting on its condition: not money yet.
    #[default]
    Held,
    /// Given: in the collective, or a pledge.
    Given,
    /// Its condition failed: nothing changed hands.
    Freed,
}

/// What a gift waits on: the named recruit signs with the program by this
/// day (early signing included).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Waits {
    pub recruit: u32,
    pub by: Date,
}

/// Where a gift came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum From {
    /// His decision in a talk with his own mind (its place in `Minds`).
    Talk(u32),
    /// Your ask on the capital screens (`gifts::ask`).
    Screen,
}

/// One part of a deal, checked: what the world carries out.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Part {
    /// Dollars: the whole for now and a pledge, a year's for yearly.
    pub amount: f64,
    pub way: Way,
    /// Yearly: its years. A pledge: the years he pays it over (0: the
    /// usual years for its size, `gifts::years_for`). Now: 1.
    pub years: u8,
    /// A pledge's room (the spec's CP17 order).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Waits>,
}

impl Part {
    /// All the dollars it commits: a yearly gift's every year.
    pub fn total(&self) -> f64 {
        match self.way {
            Way::Yearly => self.amount * self.years.max(1) as f64,
            _ => self.amount,
        }
    }
}

/// A gift in the book.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Gift {
    pub id: u32,
    pub donor: u32,
    pub program: u32,
    pub made: Date,
    pub part: Part,
    #[serde(default)]
    pub state: State,
    /// The day it was given or freed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settled: Option<Date>,
    /// A yearly gift's years paid in so far.
    #[serde(default)]
    pub paid_years: u8,
    /// The pledge it became.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pledge: Option<u32>,
    /// The coach in the room when he agreed (a pledge ties to him by the
    /// pledges' own rule).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closer: Option<u32>,
    pub from: From,
}

impl Gift {
    /// What it adds to the collective's money so far.
    pub fn paid(&self) -> f64 {
        match (self.state, self.part.way) {
            (State::Given, Way::Now) => self.part.amount,
            (State::Given, Way::Yearly) => self.part.amount * self.paid_years as f64,
            _ => 0.0,
        }
    }
}

/// The years a donor's giving counts against what he could give: a drive's
/// span (his capacity is what he could truly give over one). Proposed, not
/// confirmed.
pub const SPAN_YEARS: i32 = 5;

/// A school's share of his giving (CP28).
pub fn share_to(d: &super::Donor, p: u32) -> f64 {
    d.schools().into_iter().find(|s| s.0 == p).map_or(0.0, |s| s.1 as f64)
}

/// What he gave, owes or holds on a condition at program `p` within the
/// span, in dollars: his pledges there (a pulled one only what it paid),
/// and the book's gifts that aren't pledges or freed (a held pledge
/// counts; a given one is in his pledges).
pub fn committed(w: &World, donor: u32, p: u32) -> f64 {
    let since = w.today.add(-365 * SPAN_YEARS);
    let pledges: f64 = w
        .capital
        .pledges
        .iter()
        .filter(|x| x.donor == donor && x.program == p && x.made.is_none_or(|m| m >= since))
        .map(|x| x.paid + x.left())
        .sum();
    let book: f64 = w
        .capital
        .book
        .iter()
        .filter(|g| g.donor == donor && g.program == p && g.made >= since && g.state != State::Freed)
        .filter(|g| !(g.part.way == Way::Pledge && g.pledge.is_some()))
        .map(|g| g.part.total())
        .sum();
    pledges + book
}

/// What he has left to give program `p` (section 9, point 3): his capacity
/// at this school's share, less what is given, owed or held here.
pub fn left(w: &World, donor: u32, p: u32) -> f64 {
    let Some(d) = w.capital.donor(donor) else { return 0.0 };
    (d.capacity * share_to(d, p) - committed(w, donor, p)).max(0.0)
}

/// His gifts at program `p`, oldest first.
pub fn of(w: &World, donor: u32, p: u32) -> Vec<&Gift> {
    w.capital.book.iter().filter(|g| g.donor == donor && g.program == p).collect()
}

/// Puts a checked part in the book and, with no condition, gives it at
/// once. Returns the gift's id.
pub fn add(w: &mut World, donor: u32, p: u32, part: Part, closer: Option<u32>, from: From) -> u32 {
    let id = w.capital.id();
    w.capital.book.push(Gift {
        id,
        donor,
        program: p,
        made: w.today,
        part,
        state: State::Held,
        settled: None,
        paid_years: 0,
        pledge: None,
        closer,
        from,
    });
    // The same money can't be asked for again on the screens this year
    // (`gifts::ask` reads `nil_asks`; a pledge marks its drive).
    if matches!(part.way, Way::Now | Way::Yearly) {
        mark_nil_ask(w, donor);
    }
    if part.waits.is_none() {
        let k = w.capital.book.len() - 1;
        give(w, k);
    }
    id
}

/// The screens' NIL ask this year is spent for him.
pub fn mark_nil_ask(w: &mut World, donor: u32) {
    let y = w.year;
    w.capital.nil_asks.retain(|a| a.1 >= y);
    if !w.capital.nil_asks.contains(&(donor, y)) {
        w.capital.nil_asks.push((donor, y));
    }
}

/// Carries a gift out (its condition met, or none): money into this money
/// year's collective, or the pledge to the drive (or to the program's next
/// drive when none is open, as an estate's waits).
fn give(w: &mut World, k: usize) {
    let g = w.capital.book[k].clone();
    if g.state != State::Held {
        return;
    }
    let p = g.program as usize;
    let today = w.today;
    match g.part.way {
        Way::Now | Way::Yearly => {
            if p < w.programs.len() {
                w.programs[p].collective.budget += g.part.amount;
                crate::world::sports_act::gift(w, p);
            }
            w.capital.book[k].paid_years = 1;
        }
        Way::Pledge => {
            let id = match super::drive::open_drive(&w.capital, p) {
                Some(dk) => {
                    let drive = w.capital.drives[dk].id;
                    super::gifts::give(w, drive, p, g.donor, g.part.amount, g.closer, false, g.part.room)
                }
                None => {
                    let years = if g.part.years == 0 {
                        let cap = w.capital.donor(g.donor).map_or(g.part.amount, |d| d.capacity);
                        super::gifts::years_for(g.part.amount, cap)
                    } else {
                        g.part.years
                    };
                    super::pledges::make(w, g.donor, g.program, g.part.amount, years, g.closer, g.part.room, today)
                }
            };
            if g.part.years > 0
                && let Some(x) = w.capital.pledges.iter_mut().rev().find(|x| x.id == id)
            {
                x.years = g.part.years.clamp(1, 5);
            }
            w.capital.book[k].pledge = Some(id);
        }
    }
    w.capital.book[k].state = State::Given;
    w.capital.book[k].settled = Some(today);
    if let Some(wt) = g.part.waits {
        inducement(w, &g, wt);
    }
}

/// The era's rules on what really happened (section 9, point 7): a
/// booster's money for the collective that rode on a named recruit
/// signing, while the NCAA enforced its rule against NIL as a recruiting
/// inducement (from July 2021 until the February 2024 injunction), is an
/// act of that rule, kept with the people who know of it (IF2, IF3). A
/// pledge to a building on the same condition pays the school, not the
/// boy, and breaks no rule; from July 2025 the Commission reviews the
/// collective's deals with players, not a donor's gift to it.
fn inducement(w: &mut World, g: &Gift, wt: Waits) {
    use crate::calendar::infractions::RuleId;
    use crate::world::infractions::{Act, Gain, Org, Party};
    if g.part.way == Way::Pledge {
        return;
    }
    let today = w.today;
    let held = crate::calendar::infractions::rule(RuleId::NilInducement).enforced(today);
    if !held {
        return;
    }
    let p = g.program as usize;
    let mut a = Act::new(w, RuleId::NilInducement, Org::Program(p), Party::Donor(g.donor));
    a.other = Some(Party::Player(wt.recruit));
    a.there = vec![Party::Collective(p)];
    a.head = w.programs.get(p).and_then(|x| x.head_coach);
    a.dollars = g.part.total();
    a.gained = Gain::Signed;
    a.what.push("a booster's money for the collective that waited on the recruit signing".into());
    crate::world::infractions::act(w, a);
}

/// The book's day (called with the capital store's): a held gift whose
/// recruit signed with the program is given; one whose recruit signed
/// elsewhere, or whose day passed, is freed. On the money year's day each
/// yearly gift pays its next year.
pub(crate) fn day(w: &mut World, d: Date) {
    if w.capital.book.is_empty() {
        return;
    }
    for k in 0..w.capital.book.len() {
        let g = &w.capital.book[k];
        if g.state != State::Held {
            continue;
        }
        let Some(wt) = g.part.waits else { continue };
        let p = g.program as usize;
        let signed = crate::world::folk::person(w, wt.recruit).and_then(|i| w.people[i].cal.signed);
        match signed {
            Some(s) if s.program == p && s.date <= wt.by => give(w, k),
            Some(s) if s.program != p => free(w, k, d),
            _ if d > wt.by => free(w, k, d),
            _ => {}
        }
    }
    if d == w.dates.money_year {
        pay(w);
    }
}

fn free(w: &mut World, k: usize, d: Date) {
    let g = &mut w.capital.book[k];
    g.state = State::Freed;
    g.settled = Some(d);
    let (donor, p) = (g.donor, g.program as usize);
    if w.seat_program(p) {
        let name = w.capital.donor(donor).map_or_else(String::new, |x| x.name.clone());
        let pro = crate::world::pronoun::Pro::of_she(w.capital.donor(donor).is_some_and(|x| x.she));
        let text = pro.say(&format!("{name}'s money that waited on a signing is his again: the condition wasn't met."));
        let e = crate::world::finance::story(w, Level::College, Loudness::Small, text).program(p);
        crate::world::finance::post(w, e);
    }
}

/// Each July a given yearly gift pays its next year into the collective.
fn pay(w: &mut World) {
    for k in 0..w.capital.book.len() {
        let g = &w.capital.book[k];
        if g.state != State::Given || g.part.way != Way::Yearly || g.paid_years >= g.part.years {
            continue;
        }
        let (p, amount) = (g.program as usize, g.part.amount);
        if w.capital.donor(g.donor).is_none_or(|d| !d.alive()) {
            continue;
        }
        if p < w.programs.len() {
            w.programs[p].collective.budget += amount;
            crate::world::sports_act::gift(w, p);
        }
        w.capital.book[k].paid_years += 1;
    }
}

/// The next February signing day from today: the day a condition on a
/// recruit signing is judged by.
pub fn signing_by(w: &World) -> Date {
    let y = &w.dates;
    if w.today <= y.signing_day {
        y.signing_day
    } else {
        crate::calendar::anchors::YearDates::new(y.season + 1).signing_day
    }
}
