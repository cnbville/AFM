//! What happens to a deal NIL Go refused (`docs/design/infractions.md`,
//! IN9): the causes behind the College Sports Commission's cases.
//!
//! NIL Go clears a third party's deal up to the top of the player's range
//! (`nil_bid::review`). The school may move the rest into its revenue share
//! while there is room under the cap; the Power 4 has none. Until this file
//! the rest simply wasn't paid and nobody minded. Now every refusal
//! (`keep`) waits for the next morning, when the people with a reason to
//! want it paid decide (`day`), school by school, the biggest first:
//!
//! 1. **The staff goes around the cap** (`hides`, `CapEvasion`): the pay the
//!    cap leaves no room for, dressed as a deal with the school's marketing
//!    partner. The head coach's decision, by his makeup, his seat, the
//!    rivals who do it and what the compliance office taught him; a school
//!    the Commission just ruled on keeps its head down.
//! 2. **A donor won't take the no** (`donor`, `UnclearedDeal`): one of the
//!    program's own, by his honesty, his want for a say, his bond with the
//!    school and what he can pay.
//! 3. **The player asks the neutral arbiter** (`asks`): by the money he
//!    loses, his greed and his ambition; decided 45 days later (`rules_on`),
//!    and the nearer the deal was to his range the likelier it stands. An
//!    appeal has the Commission reading the school's other deals too.
//! 4. Otherwise he gets what cleared.
//!
//! At your college nothing is done for you: your director of compliance
//! brings you the deals NIL Go refused (`commission_seat::REFUSED`), and
//! the first step is your pick. A donor of yours can still pay behind your
//! back, and a player of yours can appeal on his own.
//!
//! What is known of all this is young (December 2026): five to ten Power 4
//! programs under investigation over the cap and none ruled on, about two
//! refused athletes in a hundred at the arbiter, two published rulings
//! (`data/real-world/infractions.json`, `commission`). Every size is
//! proposed, not confirmed.

use crate::same::Same;
use std::collections::{HashMap, HashSet};

use super::acts::{self, coach_lean, donor_lean};
use super::commission_seat;
use super::{Act, Aide, Channel, Forum, Gain, Org, Party, act, knowers, office};
use crate::calendar::infractions::{self as book, Body, RuleId as R};
use crate::calendar::{Date, Event, Kind as CalKind, Level, Loudness};
use crate::world::folk::claims::words::list;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::front_office::dollars;
use crate::world::nil_bid::Review;
use crate::world::people::Who as Dept;
use crate::world::recruiting::FELL_SHORT;
use crate::world::season::key_uniform;
use crate::world::{Stage, World};

// --- Sizes (proposed, not confirmed) -----------------------------------------------

/// The least a refused part is worth fighting over: NIL Go's own reporting
/// line for the arbiter, more for a donor, and what makes a side deal worth
/// a school's while.
const LEAST: f64 = 600.0;
const DONOR_LEAST: f64 = 5_000.0;
const HIDE_LEAST: f64 = 25_000.0;
/// Whether a staff goes around the cap at all, for an ordinary head coach
/// under no pressure: one temperament for him at that school, not a new
/// roll each time. Only about one power school in three has a deal of that
/// size refused in a year, so few of the men who would ever do.
const HIDES: f64 = 0.3;
/// Each conference rival who did it in the last year (a staff hears what
/// its recruits were offered), up to `PUSH_MOST`.
const RIVAL_PUSH: f64 = 0.15;
const PUSH_MOST: f64 = 1.6;
/// A school the Commission ruled on in the last two years.
const CAUGHT: f64 = 0.2;
const CAUGHT_DAYS: i32 = 730;
/// The men a year an ordinary such staff does it for; more the less the
/// head coach minds.
const MEN: f64 = 3.0;
const MEN_MOST: f64 = 8.0;
/// Whether a donor pays a deal NIL Go refused, for an ordinary donor under
/// no pressure: one temperament, as the staff's. He doesn't see it as the
/// NCAA's bag of cash: it is a deal the player already had.
const COVERS: f64 = 0.0055;
/// An ordinary player's chance to ask the arbiter over $50,000: about two
/// refused athletes in a hundred did in the first year.
const ASKS: f64 = 0.015;
const ASKS_AT: f64 = 50_000.0;
const ASKS_GREED: f64 = 0.7;
const ASKS_AMBITION: f64 = 0.5;
/// Days to the arbiter's ruling (the settlement's own limit).
pub(super) const ARBITER_DAYS: i32 = 45;
/// Whether the deal stands before the arbiter: this at the top of his
/// range, and less the further past it (one of the two published rulings
/// went the athletes' way, over the range).
const WINS: f64 = 0.65;
const WINS_FALL: f64 = 0.75;
/// An appeal at a school has the Commission reading its other deals: the
/// chance each hidden one is seen.
const READS: f64 = 0.12;
/// What makes the refused deals worth a meeting with you: a man's part and
/// the sum of them.
const MEETING_MAN: f64 = 10_000.0;
const MEETING_SUM: f64 = 25_000.0;

// --- The store ----------------------------------------------------------------------

/// The part of a player's deal NIL Go refused and nobody paid.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Refused {
    pub player: u32,
    pub program: usize,
    /// The third party's part as written, and what cleared.
    pub asked: f64,
    pub cleared: f64,
    pub unpaid: f64,
    pub gained: Gain,
    /// The money year is being paid today (July 1); else the deal pays
    /// ahead.
    pub now: bool,
}

/// A refused deal before the neutral arbiter.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Appeal {
    pub deal: Refused,
    pub due: Date,
    /// You put the school behind it.
    pub backed: bool,
}

/// A year's count, for the measure.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Tally {
    pub year: i32,
    pub refused: u32,
    pub appeals: u32,
    pub won: u32,
}

/// What waits (`Infractions::refused`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Store {
    /// Refused since yesterday morning.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub today: Vec<Refused>,
    /// At your college, waiting for your pick.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub yours: Vec<Refused>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub appeals: Vec<Appeal>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub years: Vec<Tally>,
}

impl Store {
    pub fn is_empty(&self) -> bool {
        *self == Store::default()
    }
}

fn tally(w: &mut World) -> &mut Tally {
    let year = w.today.year();
    let v = &mut w.infractions.refused.years;
    if v.last().is_none_or(|t| t.year != year) {
        v.push(Tally { year, ..Default::default() });
    }
    v.last_mut().expect("just added")
}

fn seed(w: &World, salt: u64) -> u64 {
    w.options.seed as u64 ^ 0x1F9_0000_0000 ^ salt
}

/// NIL Go refused part of a player's deal with program `j` and the cap had
/// no room for it: it waits for the morning. `now`: the money year pays
/// today (July 1).
pub(crate) fn keep(w: &mut World, i: usize, j: usize, coll: f64, r: &Review, gained: Gain, now: bool) {
    let unpaid = coll - r.cleared - r.moved;
    if !r.denied || unpaid < LEAST {
        return;
    }
    let player = w.people[i].player.id;
    let x = Refused { player, program: j, asked: coll, cleared: r.cleared + r.moved, unpaid, gained, now };
    w.infractions.refused.today.push(x);
    tally(w).refused += 1;
}

// --- The morning ----------------------------------------------------------------------

/// The arbiter's rulings due today, then yesterday's refusals, school by
/// school.
pub(crate) fn day(w: &mut World) {
    if w.infractions.refused.is_empty() {
        return;
    }
    let today = w.today;
    let (due, later): (Vec<Appeal>, Vec<Appeal>) =
        std::mem::take(&mut w.infractions.refused.appeals).into_iter().partition(|a| a.due <= today);
    w.infractions.refused.appeals = later;
    let mine = acts::your_program(w);
    // A job you left: nobody answers those deals any more but the donors
    // and the players.
    let left: Vec<Refused> = {
        let v = &mut w.infractions.refused.yours;
        let (stay, go) = std::mem::take(v).into_iter().partition(|x: &Refused| Some(x.program) == mine);
        *v = stay;
        go
    };
    let mut new = std::mem::take(&mut w.infractions.refused.today);
    if due.is_empty() && new.is_empty() && left.is_empty() {
        return;
    }
    ruled(w, &due);
    new.sort_by(|a, b| a.program.cmp(&b.program).then(b.unpaid.same_cmp(&a.unpaid)).then(a.player.cmp(&b.player)));
    let mut desk = Desk::read(w);
    for men in new.chunk_by(|a, b| a.program == b.program) {
        let j = men[0].program;
        if Some(j) == mine {
            yours(w, &mut desk, men);
            continue;
        }
        let rest = staff(w, &mut desk, j, men);
        others(w, &mut desk, &rest);
    }
    others(w, &mut desk, &left);
}

/// What the acts and cases on file say today, read once a morning.
struct Desk {
    /// Dollars each donor paid outside the rules in the last year.
    paid: HashMap<u32, f64>,
    /// Donors a case named: cut off for good.
    cut: HashSet<u32>,
    /// Men each program hid pay for in the last year.
    hid: HashMap<usize, u32>,
    /// Programs the Commission ruled on lately.
    caught: HashSet<usize>,
    payers: HashMap<String, u32>,
}

impl Desk {
    fn read(w: &World) -> Desk {
        let year_ago = w.today.add(-365);
        let mut d = Desk {
            paid: HashMap::new(),
            cut: HashSet::new(),
            hid: HashMap::new(),
            caught: HashSet::new(),
            payers: acts::conference_payers(w),
        };
        for a in &w.infractions.acts {
            let lately = a.date.is_some_and(|x| x > year_ago);
            match (a.by, a.rule, a.at) {
                (Party::Donor(id), R::UnclearedDeal | R::RecruitInducement, _) => {
                    if a.case.is_some() {
                        d.cut.insert(id);
                    }
                    if lately {
                        *d.paid.entry(id).or_default() += a.dollars;
                    }
                }
                (_, R::CapEvasion, Org::Program(j)) if lately => *d.hid.entry(j).or_default() += 1,
                _ => {}
            }
        }
        for c in &w.infractions.cases {
            if let Org::Program(j) = c.at
                && c.forum == Forum::Rules(Body::Commission)
                && c.ruled
                && c.decided.is_some_and(|x| x.days_to(w.today) <= CAUGHT_DAYS)
            {
                d.caught.insert(j);
            }
        }
        d
    }
}

// --- The staff -------------------------------------------------------------------------

/// The chance the head coach at a school goes around the cap.
fn hides_chance(w: &World, d: &Desk, j: usize) -> Option<(usize, f64)> {
    let prog = &w.programs[j];
    // Without a cap of its own a school has nothing to go around.
    if !crate::world::ncaa::shares_revenue(prog, crate::world::nil_bid::deal_year(w.today)) {
        return None;
    }
    let c = prog.head_coach?;
    let rivals = d.hid.keys().filter(|&&k| k != j && w.programs[k].conference == prog.conference).count();
    let push = (1.0 + RIVAL_PUSH * rivals as f64).min(PUSH_MOST);
    let caught = if d.caught.contains(&j) { CAUGHT } else { 1.0 };
    Some((c, HIDES * coach_lean(w, c) * acts::hot(w, Some(c)) * push * caught * office::teach(w, Dept::Prog(j))))
}

/// How many more men a year a school goes around the cap for; none when
/// its head coach doesn't do that.
fn hides(w: &World, d: &Desk, j: usize) -> usize {
    let Some((c, chance)) = hides_chance(w, d, j) else { return 0 };
    if key_uniform(seed(w, 0x1), (c as u64) << 32 | j as u64) >= chance {
        return 0;
    }
    let most = (MEN * coach_lean(w, c).sqrt()).clamp(1.0, MEN_MOST).round() as u32;
    most.saturating_sub(d.hid.get(&j).copied().unwrap_or(0)) as usize
}

/// The staff's way around the cap at a school that isn't yours, the biggest
/// first. Who is left.
fn staff(w: &mut World, d: &mut Desk, j: usize, men: &[Refused]) -> Vec<Refused> {
    let most = if men.iter().any(|x| x.unpaid >= HIDE_LEAST) { hides(w, d, j) } else { 0 };
    let mut rest = Vec::with_capacity(men.len());
    let mut n = 0;
    for x in men {
        if n < most && x.unpaid >= HIDE_LEAST && here(w, x).is_some() {
            n += 1;
            hide(w, x, Party::Aide(Org::Program(j), Aide::Recruiting));
        } else {
            rest.push(*x);
        }
    }
    if n > 0 {
        *d.hid.entry(j).or_default() += n as u32;
    }
    rest
}

/// Pay past the cap, dressed as a third party's deal: the marketing partner
/// signs him for what NIL Go refused. By a staff, or by you.
pub(super) fn hide(w: &mut World, x: &Refused, by: Party) {
    let Some(i) = here(w, x) else { return };
    let mut a = Act::new(w, R::CapEvasion, Org::Program(x.program), by);
    a.other = Some(Party::Player(x.player));
    a.there = vec![Party::Collective(x.program)];
    a.head = w.programs[x.program].head_coach;
    a.dollars = x.unpaid;
    a.gained = x.gained;
    a.what.push("pay past the cap, dressed as a deal with the school's marketing partner".into());
    act(w, a);
    pay(w, i, x);
}

/// Where the man is, while the deal is still his: at the program, or signed
/// with it and not there yet.
fn here(w: &World, x: &Refused) -> Option<usize> {
    let i = w.person_at(x.player)?;
    let p = &w.people[i];
    let signed = p.cal.signed.as_ref().is_some_and(|s| s.program == x.program);
    let his = p.stage == Stage::College && p.college == Some(x.program);
    (his || signed && !matches!(p.stage, Stage::Declared | Stage::Pro | Stage::Done)).then_some(i)
}

/// He gets it: on top of the deal that still pays ahead, or today.
fn pay(w: &mut World, i: usize, x: &Refused) {
    let today = w.today;
    let p = &mut w.people[i];
    let ahead = !x.now && (p.cal.nil_deal.is_some() || p.cal.nil_keep.is_some());
    if ahead {
        if let Some(d) = p.cal.nil_deal.as_mut() {
            d.amount += x.unpaid;
        }
        if let Some(k) = p.cal.nil_keep.as_mut() {
            k.0 += x.unpaid;
        }
    } else {
        p.cal.nil_paid = (p.nil_paid() + x.unpaid) as f32;
        p.nil_income += x.unpaid;
        // He got it after all: what the short pay did to him goes with it.
        if let Some(k) = p.cal.lean_events.iter().rposition(|e| e.1 == FELL_SHORT && e.0 > today.add(-60)) {
            let (_, _, by) = p.cal.lean_events.remove(k);
            p.cal.lean /= by;
        }
    }
    if x.gained == Gain::Signed || x.gained == Gain::Moved {
        p.nil_income += if ahead { x.unpaid } else { 0.0 };
    }
}

// --- The donors and the players -------------------------------------------------------------

/// Once the staff has done what it does: a donor pays, or a player asks the
/// arbiter. `men` in one school's order, the biggest first.
fn others(w: &mut World, d: &mut Desk, men: &[Refused]) {
    for v in men.chunk_by(|a, b| a.program == b.program) {
        let mut payer = donor(w, d, v[0].program);
        let mut appeals = Vec::new();
        for x in v {
            if here(w, x).is_none() {
                continue;
            }
            if let Some((id, left)) = payer.as_mut()
                && x.unpaid >= DONOR_LEAST
                && x.unpaid <= *left
            {
                *left -= x.unpaid;
                *d.paid.entry(*id).or_default() += x.unpaid;
                cover(w, x, *id);
            } else if asks(w, x) {
                appeals.push(*x);
            }
        }
        appeal(w, &appeals, false);
    }
}

/// The donor of a program who pays what NIL Go refused, and what he has
/// left to pay this year: the one who already pays its recruits, else the
/// first of its own donors whose makeup and the pressure on the program
/// lead him to it.
fn donor(w: &World, d: &Desk, j: usize) -> Option<(u32, f64)> {
    let year = w.today.year();
    let left = |id: u32, pot: f64| (id, pot - d.paid.get(&id).copied().unwrap_or(0.0));
    let prog = &w.programs[j];
    if let Some((id, pot)) = prog.era.rogue.as_ref().and_then(|x| x.donor.map(|id| (id, x.pot))) {
        return Some(left(id, pot));
    }
    let push = acts::hot(w, prog.head_coach) * acts::rivals_push(w, j, &d.payers);
    let s = seed(w, 0x2);
    w.capital
        .donors
        .iter()
        .filter(|x| x.alive() && x.home as usize == j && !d.cut.contains(&x.id))
        .map(|x| (key_uniform(s, x.id as u64) / (COVERS * donor_lean(x) * push), x))
        .filter(|x| x.0 < 1.0)
        .min_by(|a, b| a.0.same_cmp(&b.0).then(a.1.id.cmp(&b.1.id)))
        .map(|(_, x)| left(x.id, acts::pot_of(x, year)))
}

/// A donor pays it himself, outside NIL Go.
fn cover(w: &mut World, x: &Refused, donor: u32) {
    let Some(i) = here(w, x) else { return };
    let mut a = Act::new(w, R::UnclearedDeal, Org::Program(x.program), Party::Donor(donor));
    a.other = Some(Party::Player(x.player));
    a.there = vec![Party::Collective(x.program)];
    a.head = w.programs[x.program].head_coach;
    a.dollars = x.unpaid;
    a.gained = x.gained;
    a.what.push("the part NIL Go refused, paid outside it".into());
    act(w, a);
    // His own money, in hand: no deal on file says so.
    w.people[i].nil_income += x.unpaid;
}

/// Whether he takes it to the arbiter himself.
fn asks(w: &World, x: &Refused) -> bool {
    let m = makeup::makeup(w, Them::Player(x.player));
    let lean = (ASKS_GREED * Makeup::z(m.greed) + ASKS_AMBITION * Makeup::z(m.ambition)).same_exp();
    let money = (x.unpaid / ASKS_AT).sqrt().clamp(0.1, 3.0);
    let key = (x.player as u64) << 16 ^ w.today.year() as u64;
    key_uniform(seed(w, 0x3), key) < ASKS * lean * money
}

// --- The arbiter --------------------------------------------------------------------------------

/// Deals from one school go to the neutral arbiter, and the Commission
/// reads the school's other deals while it answers. `backed`: you put the
/// school behind them.
pub(super) fn appeal(w: &mut World, men: &[Refused], backed: bool) {
    let men: Vec<Refused> = men.iter().filter(|x| here(w, x).is_some()).copied().collect();
    let Some(j) = men.first().map(|x| x.program) else { return };
    let due = w.today.add(ARBITER_DAYS);
    tally(w).appeals += men.len() as u32;
    w.infractions.refused.appeals.extend(men.iter().map(|&deal| Appeal { deal, due, backed }));
    if !backed && acts::your_program(w) == Some(j) {
        super::heard::appealed(w, j, &names(w, &men), due);
    }
    let (s, today) = (seed(w, 0x4), w.today);
    let seen: Vec<u32> = w
        .infractions
        .acts
        .numbered()
        .filter(|&(k, a)| {
            a.at == Org::Program(j)
                && a.out.is_none()
                && a.case.is_none()
                && book::rule(a.rule).body == Body::Commission
                && super::case::in_time(a, today)
                && key_uniform(s ^ today.0 as u64, k as u64) < READS
        })
        .map(|x| x.0)
        .collect();
    for k in seen {
        knowers::lead(w, k, Channel::Paper, None);
    }
}

/// The chance the arbiter lets a refused deal stand, by how far past his
/// range it was written.
pub fn stands_chance(x: &Refused) -> f64 {
    WINS * (-WINS_FALL * (x.asked / x.cleared.max(LEAST) - 1.0).max(0.0)).same_exp()
}

/// The arbiter's rulings: a deal that stands is paid, one that doesn't can
/// still find a donor.
fn ruled(w: &mut World, due: &[Appeal]) {
    let mine = acts::your_program(w);
    let (mut won, mut lost, mut again) = (Vec::new(), Vec::new(), Vec::new());
    for a in due {
        let x = a.deal;
        // He left, or the season he was paid for is over: withdrawn.
        let Some(i) = here(w, &x) else { continue };
        let key = (x.player as u64) << 32 ^ a.due.0 as u64;
        let stands = key_uniform(seed(w, 0x5), key) < stands_chance(&x);
        let (age, sum) = (w.people[i].row_age(), dollars(x.unpaid));
        if stands {
            tally(w).won += 1;
            pay(w, i, &x);
            w.people[i].note(format!("At {age} a neutral arbiter let the {sum} NIL Go had refused him stand."));
        } else {
            w.people[i].note(format!("At {age} a neutral arbiter agreed with NIL Go and refused him {sum}."));
        }
        if Some(x.program) == mine {
            if stands { won.push(x) } else { lost.push(x) }
        } else {
            let (who, school) = (w.people[i].name.clone(), w.program_name(x.program).to_string());
            let text = if stands {
                format!("A neutral arbiter lets {school}'s {who} keep a deal NIL Go had refused.")
            } else {
                format!("A neutral arbiter agrees with NIL Go and refuses {school}'s {who} his deal.")
            };
            let e = Event::new(w.today, Level::College, CalKind::News, Loudness::Small, text);
            w.calendar.post(e.program(x.program).person(x.player, &who));
        }
        if !stands {
            again.push(x);
        }
    }
    if let Some(j) = won.first().or(lost.first()).map(|x| x.program) {
        super::heard::arbitrated(w, j, &names(w, &won), &names(w, &lost));
    }
    let mut desk = Desk::read(w);
    again.sort_by(|a: &Refused, b| a.program.cmp(&b.program).then(b.unpaid.same_cmp(&a.unpaid)));
    for v in again.chunk_by(|a, b| a.program == b.program) {
        let Some((id, mut left)) = donor(w, &desk, v[0].program) else { continue };
        for x in v.iter().filter(|x| x.unpaid >= DONOR_LEAST) {
            if x.unpaid <= left {
                left -= x.unpaid;
                *desk.paid.entry(id).or_default() += x.unpaid;
                cover(w, x, id);
            }
        }
    }
}

// --- At your college ---------------------------------------------------------------------------------

/// Your deals NIL Go refused: a meeting with your director of compliance
/// when the money is worth one, else each goes on to the donors and the
/// player as if you let it go.
fn yours(w: &mut World, d: &mut Desk, men: &[Refused]) {
    let (big, small): (Vec<Refused>, Vec<Refused>) =
        men.iter().copied().filter(|x| here(w, x).is_some()).partition(|x| x.unpaid >= MEETING_MAN);
    let sum: f64 = big.iter().map(|x| x.unpaid).sum();
    if sum >= MEETING_SUM && w.infractions.refused.yours.is_empty() {
        w.infractions.refused.yours = big;
        others(w, d, &small);
        commission_seat::refused(w);
    } else {
        others(w, d, men);
    }
}

/// The deals waiting for your pick, while their men are still yours.
pub(super) fn waiting(w: &World) -> Vec<Refused> {
    w.infractions.refused.yours.iter().copied().filter(|x| here(w, x).is_some()).collect()
}

/// You let them go: a donor may pay on his own, a player may appeal.
pub(super) fn let_go(w: &mut World) {
    let men = std::mem::take(&mut w.infractions.refused.yours);
    let mut d = Desk::read(w);
    others(w, &mut d, &men);
}

/// The men of a list, by name, biggest first and at most five by name.
pub(super) fn names(w: &World, men: &[Refused]) -> String {
    let mut v: Vec<String> =
        men.iter().filter_map(|x| w.person_at(x.player)).map(|i| w.people[i].name.clone()).collect();
    if v.len() > 5 {
        let more = v.len() - 4;
        v.truncate(4);
        v.push(format!("{more} more"));
    }
    list(&v)
}

/// A program as the measure and the tests read it today.
#[cfg(any(test, feature = "debug"))]
pub struct Would {
    pub program: usize,
    /// It shares revenue and has no room left under the cap.
    pub share: bool,
    /// The chance its head coach is a man who goes around the cap, and
    /// whether he is.
    pub chance: f64,
    pub hides: bool,
    /// Whether a donor of its own would pay a refused deal.
    pub donor: bool,
}

/// Who would do what about a refused deal at every FBS program today.
#[cfg(any(test, feature = "debug"))]
pub fn who_would(w: &World) -> Vec<Would> {
    let d = Desk::read(w);
    let year = crate::world::nil_bid::deal_year(w.today);
    (0..w.programs.len())
        .filter(|&j| w.programs[j].division == crate::world::data::Division::FBS)
        .map(|j| {
            let chance = hides_chance(w, &d, j);
            let u = chance.map(|(c, x)| key_uniform(seed(w, 0x1), (c as u64) << 32 | j as u64) < x);
            Would {
                program: j,
                share: chance.is_some()
                    && crate::world::ncaa::share_room(&w.programs[j], year, &w.changes) < HIDE_LEAST,
                chance: chance.map_or(0.0, |x| x.1),
                hides: u == Some(true),
                donor: donor(w, &d, j).is_some(),
            }
        })
        .collect()
}
