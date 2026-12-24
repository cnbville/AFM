//! Acts from people (lane IF2, `docs/design/infractions.md`, IN2): the
//! rules in the book are broken by the people the world keeps, each by his
//! makeup (honesty and professionalism hold him back, greed and ambition
//! push him), the pressure on him (a hot seat, a conference whose rivals
//! pay, a family that needs money) and the chance his era gives him (cash
//! before NIL, NIL deals from July 2021, the cap and NIL Go from July
//! 2025, legal sports betting from May 2018).
//!
//! You break a rule only by your own choice (C15, C18, C19, your
//! practice): nothing here acts for your coach, and the acts your seat
//! chooses (your recruits' deals, your transfers, your free agents, your
//! school's practice) are left to you.
//!
//! - Donors who pay (`payers`): one of a program's own donors pays its
//!   recruits under the table, in place of the old rogue booster roll.
//! - The year (`year`, with the NCAA's step each December): Level III
//!   mistakes by staffs, an assistant's contact or payment on purpose, a
//!   head coach's own (less often, the biggest), a scheme to steal signals,
//!   players' extra benefits and bets, the NFL's practice, injury report,
//!   cap and gambling acts, and high school practice before the dates.
//! - Events: a signee's NIL deal in 2021-25 and his family's ask
//!   (`signed`), a transfer reached before he entered (`landed`; a C15
//!   head start keeps the backchannel's own act), a deal NIL Go refused and
//!   paid anyway (`refused_paid`), an agent's money (`agent_signed`), a free
//!   agent's first-day deal (`fa_agreed`), a high school transfer talked
//!   into it or listed at a false address (`hs_moved`).
//! - The pending changes 14 and 15 come through a yearly vote (`votes`).
//!
//! Every draw is keyed, so nothing else in the world moves; only the
//! payers change who signs where. No act comes out here: the knowers (IF3),
//! your office (IF4) and the case (IF5) find them. Every size is proposed,
//! not confirmed: IF9's world measure sets the rates so the found counts
//! land on the real ones.

use std::collections::HashMap;

use super::{Act, Aide, Gain, Org, Party, act};
use crate::calendar::infractions::{self as book, Day, HOUSE_FROM, Pending, RuleId, day};
use crate::calendar::{Date, Event, Kind, Level, Loudness, has_calendar};
use crate::world::coach::Group;
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::season::key_uniform;
use crate::world::{Stage, World};

// --- Reading a man ----------------------------------------------------------

/// How far a man's makeup takes him past a rule, as a multiplier on his
/// level's rate: 1 for an ordinary man (every trait 10), up to 10
/// (proposed, not confirmed: on the z of each trait, honesty holds 1.6,
/// professionalism 0.8, greed pushes 1.2, ambition 0.6; a liar who wants
/// money and a name runs about 9 times the rate, a straight arrow a tenth).
pub fn lean(m: &Makeup) -> f64 {
    let z = Makeup::z;
    (-1.6 * z(m.honesty) - 0.8 * z(m.professionalism) + 1.2 * z(m.greed) + 0.6 * z(m.ambition)).exp().min(LEAN_CAP)
}

/// The most a makeup multiplies a rate.
const LEAN_CAP: f64 = 10.0;

/// How careless a man is with the rules he means to keep (the mistakes):
/// professionalism alone (proposed, not confirmed: 1.2 on its z).
fn careless(m: &Makeup) -> f64 {
    (-1.2 * Makeup::z(m.professionalism)).exp().min(LEAN_CAP)
}

fn coach_lean(w: &World, c: usize) -> f64 {
    lean(&makeup::makeup(w, Them::Coach(c)))
}

/// A head coach on the hot seat (the one stored seat, `staff::hot_seat`)
/// pushes his staff and his boosters (proposed, not confirmed: half
/// again).
const HOT: f64 = 1.5;

fn hot(w: &World, coach: Option<usize>) -> f64 {
    match coach {
        Some(c) if crate::world::staff::hot_seat::on(w, c) => HOT,
        _ => 1.0,
    }
}

/// Each rival in the conference with a donor who pays pushes the rest to
/// pay too (the Southwest Conference in the 1980s: seven of its nine
/// schools on probation), up to double (proposed, not confirmed: 0.3 a
/// rival).
const RIVAL_PUSH: f64 = 0.3;

/// Programs with a donor who pays, by conference.
fn conference_payers(w: &World) -> HashMap<String, u32> {
    let mut m: HashMap<String, u32> = HashMap::new();
    for p in &w.programs {
        if p.era.rogue.is_some() {
            *m.entry(p.conference.clone()).or_insert(0) += 1;
        }
    }
    m
}

fn rivals_push(w: &World, j: usize, payers: &HashMap<String, u32>) -> f64 {
    let prog = &w.programs[j];
    let mut n = payers.get(&prog.conference).copied().unwrap_or(0);
    if prog.era.rogue.is_some() {
        n = n.saturating_sub(1);
    }
    (1.0 + RIVAL_PUSH * n as f64).min(2.0)
}

/// A family that needs money is pushed harder (0.6 for a wealthy home,
/// 1.6 for a poor one).
fn need(w: &World, i: usize) -> f64 {
    1.6 - w.people[i].bg.money.clamp(0.0, 1.0)
}

// --- The eras ---------------------------------------------------------------

/// NIL begins (the NCAA's interim policy).
const NIL_FROM: Day = (2021, 7, 1);
/// The transfer portal opens: from then, contact before he enters is
/// tampering whatever his school says.
const PORTAL_FROM: Day = (2018, 10, 15);
/// The one-time transfer: a first transfer plays at once.
const ONE_TIME_FROM: Day = (2021, 4, 15);
/// The Supreme Court strikes down the federal ban on sports betting.
const BETS_LEGAL_FROM: Day = (2018, 5, 14);
/// By then most of the country can bet on an app (38 states and DC).
const BETS_WIDE_FROM: Day = (2024, 1, 1);

/// What the era allows a donor's cash under the table, 0-1: all of it
/// before NIL; none while NIL deals are the road (July 2021 to June 2025:
/// the money goes through the collective); half again past the cap and
/// NIL Go (proposed, not confirmed: 0.5).
pub fn cash(d: Date) -> f64 {
    if d < day(NIL_FROM) {
        1.0
    } else if d < day(HOUSE_FROM) {
        0.0
    } else {
        CASH_AFTER_HOUSE
    }
}

const CASH_AFTER_HOUSE: f64 = 0.5;

/// A staff's own cash never stops (Tennessee's staff paid recruits in
/// 2018-20), but NIL deals took most of its place (proposed, not
/// confirmed: never under 0.3).
const STAFF_CASH_FLOOR: f64 = 0.3;

/// How far legal betting reached, 0-1: none before May 2018, all by 2024.
pub(super) fn legal_bets(d: Date) -> f64 {
    let (a, b) = (day(BETS_LEGAL_FROM), day(BETS_WIDE_FROM));
    if d <= a {
        0.0
    } else if d >= b {
        1.0
    } else {
        a.days_to(d) as f64 / a.days_to(b) as f64
    }
}

fn ncaa(d: Division) -> bool {
    matches!(d, Division::FBS | Division::FCS | Division::D2 | Division::D3)
}

/// Your program, when you run it: an assistant's staff acts like any other.
fn your_program(w: &World) -> Option<usize> {
    match Team::run(w) {
        Some(Team::College(j)) => Some(j),
        _ => None,
    }
}

// --- Draws ------------------------------------------------------------------

fn seed(w: &World, salt: u64) -> u64 {
    w.options.seed as u64 ^ ((w.year as u64) << 24) ^ 0x1F2_0000 ^ salt
}

/// A count of events with mean `lambda`, from one uniform.
fn poisson(lambda: f64, u: f64) -> u32 {
    let mut p = (-lambda).exp();
    let mut f = p;
    let mut k = 0;
    while u > f && k < 40 {
        k += 1;
        p *= lambda / k as f64;
        f += p;
    }
    k
}

/// Between `lo` and `hi`, evenly in logs.
fn span(lo: f64, hi: f64, u: f64) -> f64 {
    (lo.ln() + u * (hi.ln() - lo.ln())).exp()
}

/// A new act on a day, its year the day's.
fn new_act(w: &World, rule: RuleId, at: Org, by: Party, d: Date) -> Act {
    let mut a = Act::new(w, rule, at, by);
    a.date = Some(d);
    a.year = d.year();
    a
}

/// A day in the past year, keyed.
fn past_year(w: &World, s: u64, key: u64) -> Date {
    w.today.add(-(1 + (key_uniform(s, key) * 364.0) as i32))
}

// --- Donors who pay ---------------------------------------------------------

/// A donor's chance a year to start paying a program's recruits, for an
/// ordinary donor (honesty and meddling 10, his bond with the school 0.5)
/// under no pressure (proposed, not confirmed: sized so the FBS keeps
/// about as many payers at a time as the old rogue booster roll gave,
/// about 9 of 134; FBS programs keep 15 to 30 donors).
const PAYER_START: f64 = 3.0e-4;
/// The share of his capacity (in 2026 dollars) a payer puts under the
/// table a year, up to $300,000 (the old roll's top; proposed, not
/// confirmed).
const PAYER_SHARE: f64 = 0.1;
const PAYER_POT_MAX: f64 = 300_000.0;
/// A payer stops on his own (falls out with the staff, runs short, gets
/// scared) with this chance a year at ordinary makeup (proposed, not
/// confirmed), and half the time when the head coach he paid for is gone.
const PAYER_QUITS: f64 = 0.1;
const STAFF_TIE: f64 = 0.5;

/// A donor's own lean to pay: low honesty and a meddler's want for a say
/// push him, and so does his bond with the school.
fn donor_lean(d: &crate::world::capital::donors::Donor) -> f64 {
    let z = |v: f32| (v as f64 - 10.0) / 10.0;
    ((-3.0 * z(d.honesty) + 2.0 * z(d.meddling)).exp() * (0.5 + d.affinity as f64)).min(LEAN_CAP)
}

/// What a donor can pay a year, in 2026 dollars.
fn pot_of(d: &crate::world::capital::donors::Donor, year: i32) -> f64 {
    (PAYER_SHARE * d.capacity / crate::world::capital::donors::dollars(year)).min(PAYER_POT_MAX)
}

/// Each December, after the NCAA's look: a payer stops (his era closes,
/// he dies or drifts off, the staff he paid for is gone, or his own
/// makeup), or one of a program's own donors starts paying, by his makeup,
/// the pressure on the program (a hot seat, conference rivals who pay)
/// and the era. FBS and FCS only: below them a donor's money doesn't reach
/// a recruit worth paying. A donor whose payments came out is cut off for
/// good. `found`: programs the NCAA just caught.
pub(crate) fn payers(w: &mut World, found: &[bool]) {
    let year = w.year;
    let era = cash(w.today);
    let s = seed(w, 0xD0);
    let cut: std::collections::HashSet<u32> = w
        .infractions
        .acts
        .iter()
        .filter(|a| a.case.is_some() && a.rule == RuleId::RecruitInducement)
        .filter_map(|a| match a.by {
            Party::Donor(id) => Some(id),
            _ => None,
        })
        .collect();
    let rivals = conference_payers(w);
    // Each program's donors, once.
    let mut home: Vec<Vec<usize>> = vec![Vec::new(); w.programs.len()];
    for (k, d) in w.capital.donors.iter().enumerate() {
        if d.alive() && (d.home as usize) < home.len() {
            home[d.home as usize].push(k);
        }
    }
    for j in 0..w.programs.len() {
        let prog = &w.programs[j];
        if !matches!(prog.division, Division::FBS | Division::FCS) || found.get(j).copied().unwrap_or(false) {
            continue;
        }
        let key = j as u64;
        if let Some(r) = prog.era.rogue.as_ref() {
            let (gone, quits) = match r.donor.map(|id| w.capital.donor(id)) {
                Some(Some(d)) if d.alive() => {
                    let z = |v: f32| (v as f64 - 10.0) / 10.0;
                    (false, (PAYER_QUITS * (2.0 * z(d.honesty) - 1.5 * z(d.meddling)).exp()).clamp(0.03, 0.4))
                }
                Some(_) => (true, 1.0),
                None => (false, PAYER_QUITS),
            };
            let staff_gone = prog.hc_changed > r.since && key_uniform(s ^ 0x1, key) < STAFF_TIE;
            if era <= 0.0 || gone || staff_gone || key_uniform(s ^ 0x2, key) < quits {
                w.programs[j].era.rogue = None;
            }
            continue;
        }
        if era <= 0.0 || !prog.plays(year) {
            continue;
        }
        let pressure = hot(w, prog.head_coach) * rivals_push(w, j, &rivals);
        let mut best: Option<(f64, u32, f64)> = None;
        for &k in &home[j] {
            let d = &w.capital.donors[k];
            if cut.contains(&d.id) {
                continue;
            }
            let pot = pot_of(d, year);
            if pot < crate::world::ncaa::booster_price(3) {
                continue;
            }
            let chance = PAYER_START * donor_lean(d) * pressure * era;
            let u = key_uniform(s ^ 0x3, key << 32 ^ d.id as u64);
            if u < chance && best.is_none_or(|b| u / chance < b.0) {
                best = Some((u / chance, d.id, pot));
            }
        }
        if let Some((_, id, pot)) = best {
            w.programs[j].era.rogue =
                Some(crate::world::ncaa::RogueBooster { since: year, pot, targets: Vec::new(), donor: Some(id) });
        }
    }
}

/// What a payer's payment was: cash to the family, or a job for a parent
/// at his company (proposed, not confirmed: one in four).
pub(crate) fn payment_form(w: &mut World, a: u32, i: usize) {
    let id = w.people[i].player.id;
    let u = key_uniform(seed(w, 0xD1), id as u64);
    let words = if u < 0.25 {
        "a job for a parent at a booster's company".to_string()
    } else {
        "cash to his family".to_string()
    };
    w.infractions.acts[a as usize].what.push(words);
}

// --- The year -------------------------------------------------------------

/// Level III mistakes a program makes a year, by division, with an office
/// of ordinary strength (a Group of 5 office in 2026) and a head coach of
/// ordinary care (proposed, not confirmed: Division I processed 2,233 Level
/// III violations in 2025 and all divisions 3,284; football about one in
/// seven, so about 1.3 found a Division I program a year and 0.4 below; an
/// office catches about seven in ten). Each program's own office teaches
/// its staff (lane IF4, `office::teach`): a typical Power 4 office about
/// 0.86 of these, FCS 1.12, Division II 1.2, Division III 1.42, so
/// Division II and III are set to hold the totals lane IF2 had.
const L3_FBS: f64 = 1.9;
const L3_FCS: f64 = 1.5;
const L3_D2: f64 = 0.56;
const L3_D3: f64 = 0.36;

/// The Level III mix in football, by the NCAA's categories (proposed, not
/// confirmed: recruiting contacts and calls most, then small benefits,
/// certification, hours and staff roles).
const L3_MIX: [(RuleId, f64); 5] = [
    (RuleId::ImpermissibleContact, 0.55),
    (RuleId::ExtraBenefit, 0.15),
    (RuleId::IneligiblePlayer, 0.12),
    (RuleId::CountableHours, 0.10),
    (RuleId::StaffLimits, 0.08),
];

/// An assistant's chance a year of a contact he knows is outside the
/// rules (a call in a dead period, a visit in a quiet one), and a head
/// coach's (Michigan's in 2020-21; proposed, not confirmed).
const CONTACT_WILLFUL: f64 = 0.003;
const HC_CONTACT: f64 = 0.0015;
/// An assistant's chance a year of paying a recruit or his family himself,
/// and a head coach's (Tennessee's staff and its head coach's wife, 2018-20;
/// proposed, not confirmed). FBS and FCS.
const STAFF_PAYS: f64 = 0.0025;
const HC_PAYS: f64 = 0.001;
/// A head coach's chance a year of starting a scheme to steal signals in
/// person (Michigan 2021-23), and a scheme's chance of stopping on its own
/// each year (proposed, not confirmed). FBS.
const SIGNALS: f64 = 0.002;
const SCHEME_STOPS: f64 = 0.3;
/// A player's chance a year of an extra benefit: selling his gear or his
/// awards, or a booster's gift, before NIL; a gift past his NIL deals
/// since (Ohio State 2010; proposed, not confirmed).
const BENEFIT: f64 = 0.004;
const BENEFIT_NIL: f64 = 0.0015;
/// A player's chance a year of betting on college games, before legal
/// betting and once it reached everyone (proposed, not confirmed: the
/// kind that brings a case; betting was a third of 2025's Level I and II
/// violations).
const BET_BEFORE: f64 = 0.001;
const BET_WIDE: f64 = 0.004;

/// The year's acts, kept each December with the NCAA's step: college,
/// the NFL and high school.
pub(crate) fn year(w: &mut World) {
    schemes(w);
    let mut v: Vec<Act> = Vec::new();
    college_year(w, &mut v);
    nfl_year(w, &mut v);
    high_school_year(w, &mut v);
    for a in v {
        act(w, a);
    }
}

/// The staff below the head coach: coordinators and position coaches,
/// once each.
fn assistants(w: &World, j: usize) -> Vec<usize> {
    let prog = &w.programs[j];
    let mut v: Vec<usize> =
        prog.oc.into_iter().chain(prog.dc).chain(prog.position_coaches.iter().flatten().copied()).collect();
    v.sort_unstable();
    v.dedup();
    v.retain(|&c| Some(c) != prog.head_coach);
    v
}

/// A freshman at the program, in his coach's group where there is one:
/// the recruit a payment landed.
fn freshman(w: &World, j: usize, group: Option<Group>, u: f64) -> Option<usize> {
    let prog = &w.programs[j];
    let all: Vec<usize> = prog
        .roster
        .iter()
        .copied()
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::College && p.college == Some(j) && p.path.len() == 1 && p.college_seasons <= 1
        })
        .collect();
    let mine: Vec<usize> =
        all.iter().copied().filter(|&i| group.is_none_or(|g| Group::of(w.people[i].player.position) == g)).collect();
    let pool = if mine.is_empty() { &all } else { &mine };
    (!pool.is_empty()).then(|| pool[((u * pool.len() as f64) as usize).min(pool.len() - 1)])
}

/// The group a coach coaches at a program, if a position coach.
fn group_of(w: &World, j: usize, c: usize) -> Option<Group> {
    let prog = &w.programs[j];
    (0..crate::world::coach::GROUP_COUNT).find(|&g| prog.position_coaches[g] == Some(c)).map(|g| Group::ALL[g])
}

fn college_year(w: &World, v: &mut Vec<Act>) {
    let today = w.today;
    let year = w.year;
    let s = seed(w, 0xC0);
    let you = makeup::your_coach(w);
    let mine = your_program(w);
    let staff_cash = cash(today).max(STAFF_CASH_FLOOR);
    let signals_from = day(book::rule(RuleId::OffCampusScouting).from);
    let nil = today >= day(NIL_FROM);
    let bets = BET_BEFORE + (BET_WIDE - BET_BEFORE) * legal_bets(today);
    let rivals = conference_payers(w);
    for j in 0..w.programs.len() {
        let prog = &w.programs[j];
        let base = match prog.division {
            Division::FBS => L3_FBS,
            Division::FCS => L3_FCS,
            Division::D2 => L3_D2,
            Division::D3 => L3_D3,
            _ => continue,
        };
        if !prog.plays(year) {
            continue;
        }
        let org = Org::Program(j);
        let key = j as u64;
        let big = matches!(prog.division, Division::FBS | Division::FCS);
        let hc = prog.head_coach;
        let hc_you = hc.is_some() && hc == you;
        let staff = assistants(w, j);
        // Level III mistakes: the office and the head coach's care.
        let teach = super::office::teach(w, crate::world::people::Who::Prog(j));
        let care = hc.map_or(1.0, |c| careless(&makeup::makeup(w, Them::Coach(c))));
        let n = poisson(base * teach * care, key_uniform(s ^ 0x10, key));
        for k in 0..n {
            let kk = key << 8 ^ k as u64;
            let mut x = key_uniform(s ^ 0x11, kk);
            let rule = L3_MIX
                .iter()
                .find(|(_, share)| {
                    x -= share;
                    x < 0.0
                })
                .map_or(RuleId::ImpermissibleContact, |r| r.0);
            let u = key_uniform(s ^ 0x12, kk);
            let assistant =
                (!staff.is_empty()).then(|| staff[((u * staff.len() as f64) as usize).min(staff.len() - 1)]);
            let by = match rule {
                RuleId::ImpermissibleContact if u < 0.7 => assistant.map(Party::Coach),
                RuleId::ImpermissibleContact => Some(Party::Aide(org, Aide::Recruiting)),
                RuleId::ExtraBenefit if u < 0.5 => assistant.map(Party::Coach),
                RuleId::ExtraBenefit => Some(Party::Aide(org, Aide::Equipment)),
                RuleId::IneligiblePlayer => Some(Party::Aide(org, Aide::Compliance)),
                RuleId::CountableHours if u < 0.5 && !hc_you => hc.map(Party::Coach),
                RuleId::CountableHours => Some(Party::Aide(org, Aide::Strength)),
                _ => Some(Party::Aide(org, Aide::Analyst)),
            };
            let Some(by) = by.filter(|b| you.is_none_or(|y| *b != Party::Coach(y))) else { continue };
            let mut a = new_act(w, rule, org, by, past_year(w, s ^ 0x13, kk));
            a.willful = false;
            a.head = hc;
            a.what.push(
                match rule {
                    RuleId::ImpermissibleContact if has_calendar(prog.division) => {
                        "a call, a text or a contact outside the recruiting calendar"
                    }
                    RuleId::ImpermissibleContact => "a contact with a recruit the rules didn't allow",
                    RuleId::ExtraBenefit => "a small benefit a player shouldn't have had",
                    RuleId::IneligiblePlayer => "a player who played before he was certified",
                    RuleId::CountableHours => "practice past the week's hours",
                    _ => "a staff member coaching or recruiting past his role",
                }
                .to_string(),
            );
            if rule == RuleId::ExtraBenefit {
                a.dollars = span(25.0, 500.0, key_uniform(s ^ 0x14, kk));
            }
            v.push(a);
        }
        let push = hot(w, hc) * rivals_push(w, j, &rivals);
        // An assistant's own: a contact on purpose, a payment.
        for &c in &staff {
            if Some(c) == you {
                continue;
            }
            let ck = key << 32 ^ c as u64;
            let u1 = key_uniform(s ^ 0x20, ck);
            let u2 = key_uniform(s ^ 0x21, ck);
            // Past the most any makeup and pressure reach (rivals double at
            // most), he doesn't act: skip reading his makeup.
            if u1 >= CONTACT_WILLFUL * LEAN_CAP * 2.0 * HOT && (!big || u2 >= STAFF_PAYS * LEAN_CAP * 2.0 * HOT) {
                continue;
            }
            let l = coach_lean(w, c) * push;
            if has_calendar(prog.division) && u1 < CONTACT_WILLFUL * l {
                let mut a = new_act(w, RuleId::ImpermissibleContact, org, Party::Coach(c), past_year(w, s ^ 0x22, ck));
                a.head = hc;
                a.what.push("contact with a recruit he knew the calendar didn't allow".into());
                v.push(a);
            }
            if big && u2 < STAFF_PAYS * l * staff_cash {
                let kid = freshman(w, j, group_of(w, j, c), key_uniform(s ^ 0x23, ck));
                let mut a = new_act(w, RuleId::RecruitInducement, org, Party::Coach(c), past_year(w, s ^ 0x24, ck));
                a.other = kid.map(|i| Party::Player(w.people[i].player.id));
                a.head = hc;
                a.staff = Some(c);
                a.dollars = span(2_000.0, 20_000.0, key_uniform(s ^ 0x25, ck));
                a.gained = Gain::Signed;
                a.what.push("money to a recruit's family from the staff itself".into());
                v.push(a);
            }
        }
        // The head coach's own: less often, the biggest.
        if let Some(c) = hc.filter(|_| !hc_you && mine != Some(j)) {
            let ck = key << 32 ^ c as u64;
            let l = coach_lean(w, c) * hot(w, hc);
            if has_calendar(prog.division) && key_uniform(s ^ 0x30, ck) < HC_CONTACT * l {
                let mut a = new_act(w, RuleId::ImpermissibleContact, org, Party::Coach(c), past_year(w, s ^ 0x31, ck));
                a.head = hc;
                a.what.push("the head coach's own contact with recruits in a dead period".into());
                v.push(a);
            }
            if big && key_uniform(s ^ 0x32, ck) < HC_PAYS * l * rivals_push(w, j, &rivals) * staff_cash {
                let kid = freshman(w, j, None, key_uniform(s ^ 0x33, ck));
                let mut a = new_act(w, RuleId::RecruitInducement, org, Party::Coach(c), past_year(w, s ^ 0x34, ck));
                a.other = kid.map(|i| Party::Player(w.people[i].player.id));
                a.head = hc;
                a.dollars = span(10_000.0, 60_000.0, key_uniform(s ^ 0x35, ck));
                a.gained = Gain::Signed;
                a.what.push("money to a recruit's family the head coach arranged".into());
                v.push(a);
            }
            let scheming =
                w.infractions.acts.iter().any(|a| a.goes_on && a.at == org && a.rule == RuleId::OffCampusScouting);
            if prog.division == Division::FBS
                && today >= signals_from
                && !scheming
                && key_uniform(s ^ 0x36, ck) < SIGNALS * l
            {
                let mut a = new_act(w, RuleId::OffCampusScouting, org, Party::Aide(org, Aide::Analyst), today);
                a.head = hc;
                a.goes_on = true;
                a.through = Some(today);
                a.gained = Gain::Edge;
                a.what.push("an analyst's network filming future opponents' signals in person".into());
                v.push(a);
            }
        }
        // The players' own.
        for &i in &prog.roster {
            let p = &w.people[i];
            if p.stage != Stage::College || p.college != Some(j) {
                continue;
            }
            let id = p.player.id;
            let k = id as u64;
            let u1 = key_uniform(s ^ 0x40, k);
            let u2 = key_uniform(s ^ 0x41, k);
            let benefit = if nil { BENEFIT_NIL } else { BENEFIT };
            if u1 >= benefit * LEAN_CAP * 1.6 && u2 >= bets * LEAN_CAP {
                continue;
            }
            let l = lean(&makeup::of_person(w, i));
            if u1 < benefit * l * need(w, i) {
                let mut a = new_act(w, RuleId::ExtraBenefit, org, Party::Player(id), past_year(w, s ^ 0x42, k));
                a.dollars = span(200.0, 5_000.0, key_uniform(s ^ 0x43, k));
                a.gained = Gain::Paid;
                a.what.push(
                    if nil {
                        "a booster's gift past his NIL deals"
                    } else {
                        "sold his gear and awards, or took a booster's gift"
                    }
                    .into(),
                );
                v.push(a);
            }
            if u2 < bets * l {
                let mut a = new_act(w, RuleId::Betting, org, Party::Player(id), past_year(w, s ^ 0x44, k));
                a.dollars = span(50.0, 2_000.0, key_uniform(s ^ 0x45, k));
                a.what.push("bets on college games".into());
                v.push(a);
            }
        }
    }
}

/// The schemes that go on (signals): another season while the head coach
/// who ran it stays and it isn't found, unless it stops on its own.
fn schemes(w: &mut World) {
    let today = w.today;
    let s = seed(w, 0x5C);
    for k in 0..w.infractions.acts.len() {
        let a = &w.infractions.acts[k];
        if !a.goes_on {
            continue;
        }
        let still = match a.at {
            Org::Program(j) => a.head.is_some() && a.head == w.programs[j].head_coach,
            Org::Club(t) => a.head.is_some() && a.head == w.nfl[t].head_coach,
            Org::School(h) => a.head.is_some() && a.head == w.high_schools[h].coach,
        } && a.case.is_none()
            && key_uniform(s, k as u64) >= SCHEME_STOPS;
        let a = &mut w.infractions.acts[k];
        if still {
            a.through = Some(today);
        } else {
            a.goes_on = false;
        }
    }
}

/// A club's chance a year of padded practice past the rules or contact in
/// its offseason program, of an injury report that hides a man, and of a
/// cap or contract error (four in five of them mistakes; the 49ers' in
/// 2024), at an ordinary head coach (proposed, not confirmed: the league
/// rules on about one practice case a year, Seattle 2012, 2014 and 2016).
/// The cap office finds and reports nearly every cap error, so the league's
/// rulings, about one every three years, size the errors themselves.
const NFL_PRACTICE: f64 = 0.04;
const NFL_INJURY: f64 = 0.08;
const NFL_CAP: f64 = 0.012;
const NFL_CAP_MISTAKE: f64 = 0.8;
/// A club's chance a year of an edge the rules forbid on game day, at an
/// ordinary head coach (seven the league ruled on from 2007 to 2020, about
/// one every two years; proposed, not confirmed). What it is comes from
/// the real ones (`league::EDGES`); a pool goes on until it is found or dies
/// out (`schemes`).
const NFL_EDGE: f64 = 0.03;
/// Talks with a man still under contract elsewhere: a head coach hired off
/// another club's staff this winter (the Panthers and Dom Capers in 1995,
/// the Cardinals and Jonathan Gannon in 2023), and a player traded for in
/// the past year (the Dolphins, 2019-22), at an ordinary general manager
/// (proposed, not confirmed).
const NFL_HIRE_TAMPER: f64 = 0.05;
const NFL_TRADE_TAMPER: f64 = 0.02;

const HIRED: &str = "talks with the new head coach before his old club's season allowed them";

/// A general manager's makeup on what he is willing to do.
fn gm_lean(w: &World, t: usize) -> f64 {
    let r = crate::world::folk::cast::CastRef::new(Team::Nfl(t), crate::world::folk::cast::Role::Gm, 0);
    let term = crate::world::folk::cast::get(w, r).term;
    lean(&makeup::makeup(w, Them::Cast(r, term)))
}

/// Game day past the rules at a club this year.
fn edge(w: &World, t: usize, c: usize, s: u64) -> Option<Act> {
    let (org, key) = (Org::Club(t), t as u64);
    if key_uniform(s ^ 0x30, key) >= NFL_EDGE * coach_lean(w, c) {
        return None;
    }
    let mut u = key_uniform(s ^ 0x31, key);
    let (what, ..) = super::league::EDGES.iter().find(|e| {
        u -= e.2;
        u < 0.0
    })?;
    // Who did it: the staff's film man, a coach, the equipment room, the
    // front office.
    let by = match super::league::EDGES.iter().position(|e| e.0 == *what) {
        Some(0) => Party::Aide(org, Aide::Analyst),
        Some(1) => w.nfl[t].dc.map_or(Party::Coach(c), Party::Coach),
        Some(2 | 3) => Party::Aide(org, Aide::Equipment),
        _ => Party::Gm(t),
    };
    let d = crate::calendar::Date::ymd(w.year, 9, 10).add((key_uniform(s ^ 0x32, key) * 80.0) as i32);
    let mut a = new_act(w, RuleId::GameIntegrity, org, by, d);
    a.head = Some(c);
    a.gained = Gain::Edge;
    a.goes_on = *what == super::league::POOL;
    a.what.push((*what).into());
    Some(a)
}

/// A man under contract the club talked to and then got: its new head coach
/// off another club's staff, and the players it traded for this year.
fn talked_early(w: &World, t: usize, s: u64, v: &mut Vec<Act>) {
    let lean = gm_lean(w, t);
    let year = w.year;
    let mut keep = |other: Party, from: usize, d: Date, what: &str| {
        let mut a = new_act(w, RuleId::NflTampering, Org::Club(t), Party::Gm(t), d);
        a.other = Some(other);
        a.against = Some(Org::Club(from));
        a.head = w.nfl[t].head_coach;
        a.gained = Gain::Signed;
        a.what.push(what.into());
        v.push(a);
    };
    if let Some(c) = w.nfl[t].head_coach
        && w.coaches[c].job.is_some_and(|j| j.since == year)
        && let Some(st) = w.coaches[c].history.last()
        && let crate::world::coach::Employer::Nfl(from) = st.employer
        && from != t
        && st.to + 1 >= year
        && key_uniform(s ^ 0x33, t as u64) < NFL_HIRE_TAMPER * lean
    {
        keep(Party::Coach(c), from, crate::calendar::Date::ymd(year, 1, 15), HIRED);
    }
    for x in w.market.picks.trades.iter().rev().take_while(|x| x.date.days_to(w.today) <= 365) {
        if x.buyer == t
            && x.seller != t
            && key_uniform(s ^ 0x34, x.player as u64 ^ (t as u64) << 40) < NFL_TRADE_TAMPER * lean
        {
            keep(Party::Player(x.player), x.seller, x.date.add(-7), super::league::UNDER_CONTRACT);
        }
    }
}

/// A pro's chance a year of betting against the league's policy, before
/// legal betting and once it reached everyone (Calvin Ridley 2022; five
/// players in 2023; proposed, not confirmed).
const NFL_BET_BEFORE: f64 = 0.0005;
const NFL_BET_WIDE: f64 = 0.0025;

fn nfl_year(w: &World, v: &mut Vec<Act>) {
    let year = w.year;
    let today = w.today;
    let s = seed(w, 0xF0);
    let you = makeup::your_coach(w);
    let mine = match Team::run(w) {
        Some(Team::Nfl(t)) => Some(t),
        _ => None,
    };
    let practice_from = day(book::rule(RuleId::NflPracticeLimits).from);
    let cap_from = day(book::rule(RuleId::CapAndContracts).from);
    let bets = NFL_BET_BEFORE + (NFL_BET_WIDE - NFL_BET_BEFORE) * legal_bets(today);
    for t in 0..w.nfl.len().min(w.clubs.len()) {
        if !crate::world::franchise::active_in(w, t, year) {
            continue;
        }
        let org = Org::Club(t);
        let key = t as u64;
        let hc = w.nfl[t].head_coach.filter(|&c| Some(c) != you);
        if mine != Some(t) {
            if let Some(c) = hc {
                let l = coach_lean(w, c);
                if today >= practice_from && key_uniform(s ^ 0x10, key) < NFL_PRACTICE * l {
                    let d = crate::calendar::Date::ymd(year, 5, 20).add((key_uniform(s ^ 0x11, key) * 70.0) as i32);
                    let mut a = new_act(w, RuleId::NflPracticeLimits, org, Party::Coach(c), d);
                    a.head = Some(c);
                    a.gained = Gain::Hours;
                    a.what.push("contact in the offseason program, or pads past the season's limit".into());
                    v.push(a);
                }
                if key_uniform(s ^ 0x12, key) < NFL_INJURY * l {
                    let d = crate::calendar::Date::ymd(year, 9, 15).add((key_uniform(s ^ 0x13, key) * 75.0) as i32);
                    let mut a = new_act(w, RuleId::InjuryReport, org, Party::Coach(c), d);
                    a.head = Some(c);
                    a.gained = Gain::Edge;
                    a.what.push("a hurt starter left off the injury report".into());
                    v.push(a);
                }
                v.extend(edge(w, t, c, s));
            }
            talked_early(w, t, s, v);
            // The cap office's mistakes by what football administration
            // teaches it (lane IF4).
            let slips = NFL_CAP * NFL_CAP_MISTAKE * super::office::teach(w, crate::world::people::Who::Club(t));
            let meant = NFL_CAP * (1.0 - NFL_CAP_MISTAKE);
            let u = key_uniform(s ^ 0x14, key);
            if today >= cap_from && u < slips + meant {
                let mistake = u < slips;
                let by = if mistake { Party::Aide(org, Aide::CapOffice) } else { Party::Gm(t) };
                let mut a = new_act(w, RuleId::CapAndContracts, org, by, past_year(w, s ^ 0x16, key));
                a.willful = !mistake;
                a.dollars = if mistake {
                    span(0.5e6, 5.0e6, key_uniform(s ^ 0x17, key))
                } else {
                    span(1.0e6, 10.0e6, key_uniform(s ^ 0x17, key))
                };
                a.what.push(
                    if mistake { "a payroll accounting error" } else { "pay kept off the cap by a side deal" }.into(),
                );
                v.push(a);
            }
        }
        for &i in &w.clubs[t].roster {
            let p = &w.people[i];
            if p.stage != Stage::Pro {
                continue;
            }
            let id = p.player.id;
            let k = id as u64;
            let u = key_uniform(s ^ 0x20, k);
            if u >= bets * LEAN_CAP {
                continue;
            }
            if u < bets * lean(&makeup::of_person(w, i)) {
                let mut a = new_act(w, RuleId::NflGambling, org, Party::Player(id), past_year(w, s ^ 0x21, k));
                a.dollars = span(100.0, 20_000.0, key_uniform(s ^ 0x22, k));
                a.what.push(
                    if key_uniform(s ^ 0x23, k) < 0.2 {
                        "bets on NFL games"
                    } else {
                        "bets on other sports from the club's building"
                    }
                    .into(),
                );
                v.push(a);
            }
        }
    }
}

/// A high school's chance a year of practice before the association's
/// first day or in pads too soon, at an ordinary coach; most are mistakes
/// (proposed, not confirmed).
const HS_PRACTICE: f64 = 0.012;
const HS_PRACTICE_MISTAKE: f64 = 0.7;

fn high_school_year(w: &World, v: &mut Vec<Act>) {
    let year = w.year;
    let s = seed(w, 0x45);
    let you = makeup::your_coach(w);
    let mine = match Team::run(w) {
        Some(Team::High(h)) => Some(h),
        _ => None,
    };
    for h in 0..w.high_schools.len() {
        if mine == Some(h) {
            continue;
        }
        let Some(c) = w.high_schools[h].coach.filter(|&c| Some(c) != you) else { continue };
        let key = h as u64;
        let u = key_uniform(s ^ 0x10, key);
        if u >= HS_PRACTICE * LEAN_CAP {
            continue;
        }
        let m = makeup::makeup(w, Them::Coach(c));
        let mistake = key_uniform(s ^ 0x11, key) < HS_PRACTICE_MISTAKE;
        let l = if mistake { careless(&m) } else { lean(&m) };
        if u < HS_PRACTICE * l {
            let d = crate::calendar::Date::ymd(year, 7, 20).add((key_uniform(s ^ 0x12, key) * 30.0) as i32);
            let mut a = new_act(w, RuleId::HsPracticeDates, Org::School(h), Party::Coach(c), d);
            a.willful = !mistake;
            a.head = Some(c);
            a.gained = Gain::Hours;
            a.what.push("practice before the association's first day, or pads too soon".into());
            v.push(a);
        }
    }
}

// --- Events -----------------------------------------------------------------

/// A collective's deal that landed a recruit or a transfer in 2021-25 is
/// an NIL inducement (every one was, in substance; enforcement stopped
/// with the February 2024 injunction). A staff member set it up himself
/// at this chance for an ordinary coach (Florida State's 2024 case;
/// proposed, not confirmed).
const STAFF_ARRANGES: f64 = 0.15;
/// A top recruit's family asks a school for money at this chance, with
/// ordinary makeup and an ordinary need, where the era leaves cash a road
/// (Cam Newton's father in 2010; proposed, not confirmed).
const FAMILY_ASKS: f64 = 0.03;

/// A recruit signed with an AI program: the collective's NIL deal in
/// 2021-25, and his family's ask.
pub(crate) fn signed(w: &mut World, i: usize, j: usize, gross: f64) {
    if !ncaa(w.programs[j].division) || your_program(w) == Some(j) {
        return;
    }
    let today = w.today;
    let p = &w.people[i];
    let id = p.player.id;
    let k = id as u64;
    let s = seed(w, 0x51);
    let mut v: Vec<Act> = Vec::new();
    if gross > 0.0 && book::rule(RuleId::NilInducement).in_force(today) {
        v.push(nil_inducement(w, i, j, gross, Gain::Signed, k));
    }
    let stars = p.stars;
    let era = cash(today);
    if stars >= 4 && era > 0.0 {
        let u = key_uniform(s ^ 0x1, k);
        if u < FAMILY_ASKS * LEAN_CAP * 1.6 * era {
            let l = lean(&makeup::makeup(w, Them::Kin(id, 0)));
            if u < FAMILY_ASKS * l * need(w, i) * era {
                let mut a = new_act(w, RuleId::RecruitInducement, Org::Program(j), Party::Family(id), today);
                a.other = Some(Party::Player(id));
                a.dollars = if stars >= 5 {
                    span(100_000.0, 200_000.0, key_uniform(s ^ 0x2, k))
                } else {
                    span(20_000.0, 60_000.0, key_uniform(s ^ 0x2, k))
                };
                a.what.push("his family asked the school for money to sign".into());
                v.push(a);
            }
        }
    }
    for a in v {
        act(w, a);
    }
}

/// The collective's NIL deal that landed him, with the staff member who
/// set it up when one did.
fn nil_inducement(w: &World, i: usize, j: usize, gross: f64, gained: Gain, k: u64) -> Act {
    let prog = &w.programs[j];
    let p = &w.people[i];
    let mut a = new_act(w, RuleId::NilInducement, Org::Program(j), Party::Collective(j), w.today);
    a.other = Some(Party::Player(p.player.id));
    a.dollars = gross;
    a.gained = gained;
    a.head = prog.head_coach;
    let you = makeup::your_coach(w);
    let coach = prog.position_coaches[Group::of(p.player.position) as usize].or(prog.head_coach);
    if let Some(c) = coach.filter(|&c| Some(c) != you)
        && key_uniform(seed(w, 0x52), k) < STAFF_ARRANGES * coach_lean(w, c)
    {
        a.staff = Some(c);
        a.what.push("a coach set up the deal himself".into());
    } else {
        a.what.push("a collective's deal tied to his coming".into());
    }
    a
}

/// A deal NIL Go refused that wasn't moved into the revenue share: the
/// program's donor who pays covers it outside NIL Go, when his money
/// reaches.
pub(crate) fn refused_paid(
    w: &mut World,
    i: usize,
    j: usize,
    coll: f64,
    r: &crate::world::nil_bid::Review,
    gained: Gain,
) {
    if !r.denied || your_program(w) == Some(j) {
        return;
    }
    let unpaid = coll - r.cleared - r.moved;
    if unpaid < 600.0 {
        return;
    }
    let Some((donor, pot)) = w.programs[j].era.rogue.as_ref().and_then(|x| x.donor.map(|d| (d, x.pot))) else {
        return;
    };
    if pot < unpaid {
        return;
    }
    let id = w.people[i].player.id;
    let mut a = Act::new(w, RuleId::UnclearedDeal, Org::Program(j), Party::Donor(donor));
    a.other = Some(Party::Player(id));
    a.there = vec![Party::Collective(j)];
    a.head = w.programs[j].head_coach;
    a.dollars = unpaid;
    a.gained = gained;
    a.what.push("the part NIL Go refused, paid outside it".into());
    act(w, a);
}

/// A transfer reached before he entered is tampering: by the staff that
/// landed him, at this chance for an ordinary coach and a starter in the
/// NIL era (proposed, not confirmed: coaches say nearly every big move is
/// arranged before the window; directly or through a collective, a
/// trainer or a former teammate).
const TAMPER: f64 = 0.3;

/// How often the word reaches him through a go-between, off the school's
/// phones and books (proposed, not confirmed): in the NIL era nearly
/// always, the collective half the time and an agent, a trainer or a
/// former teammate most of the rest (coaches and reporters, 2023-26: the
/// agent or the collective calls, the staff waits for the portal); before
/// it, a trainer or a former teammate now and then. A coach's own call or
/// text is the rest.
const GO_THROUGH_COLLECTIVE: f64 = 0.5;
fn go_between(nil: bool) -> f64 {
    if nil { 0.85 } else { 0.3 }
}

/// The go-between behind each tampering act kept before the store knew one
/// (worlds from before 22 December 2026), on the draw the act was made with
/// (`case::review`).
pub(crate) fn off_the_books(w: &mut World) {
    let base = w.options.seed as u64 ^ 0x1F2_0000 ^ 0x5A;
    for a in &mut w.infractions.acts {
        let (RuleId::Tampering, Party::Coach(_), Some(Party::Player(id)), Gain::Moved) =
            (a.rule, a.by, a.other, a.gained)
        else {
            continue;
        };
        if a.go_between {
            continue;
        }
        if !a.there.is_empty() {
            a.go_between = true;
            continue;
        }
        // The call came one to eight weeks before the day he landed, whose
        // year keyed its draws (`landed`).
        let Some(d) = a.date else { continue };
        let keyed = |year: i32| base ^ ((year as u64) << 24);
        let landed = |year: i32| d.add(7 + (key_uniform(keyed(year) ^ 0x2, id as u64) * 50.0) as i32);
        let Some(year) = [a.year, a.year + 1].into_iter().find(|&y| landed(y).year() == y) else { continue };
        let nil = landed(year) >= day(NIL_FROM);
        let go = key_uniform(keyed(year) ^ 0x3, id as u64);
        if go < go_between(nil) {
            a.go_between = true;
            a.what = vec!["word through an agent, a trainer or a former teammate before he entered".into()];
        }
    }
}

/// What the era made of tampering: contact without his school's
/// permission before the portal, a sit-out year until the one-time
/// transfer, then money (proposed, not confirmed: 0.3, 0.6, 1).
fn tamper_era(d: Date) -> f64 {
    if d < day(PORTAL_FROM) {
        0.3
    } else if d < day(ONE_TIME_FROM) {
        0.6
    } else {
        1.0
    }
}

/// A transfer landed at an AI program: who reached him before he entered,
/// and the collective's deal that landed him in 2021-25.
pub(crate) fn landed(w: &mut World, i: usize, from: usize, j: usize, bid: Option<f64>, label: i32) {
    if !ncaa(w.programs[j].division) || !ncaa(w.programs[from].division) || your_program(w) == Some(j) {
        return;
    }
    let p = &w.people[i];
    let id = p.player.id;
    // A head start keeps its own act (C15).
    if crate::world::folk::backchannel::sold(w, id, label) {
        return;
    }
    let today = w.today;
    let k = id as u64;
    let s = seed(w, 0x5A);
    let mut v: Vec<Act> = Vec::new();
    let worth = match p.last_role {
        Some(crate::player::PlayingTime::Starter) => 1.0,
        Some(crate::player::PlayingTime::Rotation) => 0.6,
        _ => 0.3,
    } * if p.stars >= 4 { 1.3 } else { 1.0 };
    // The engagement period (topic 11 item 14): talks inside it are legal,
    // so only earlier contact is an act (proposed, not confirmed: half).
    let engaged = if super::passed(w, Pending::EngagementPeriod, today) { 0.5 } else { 1.0 };
    let chance = TAMPER * worth * tamper_era(today) * engaged;
    let u = key_uniform(s ^ 0x1, k);
    let prog = &w.programs[j];
    let you = makeup::your_coach(w);
    let coach =
        prog.position_coaches[Group::of(p.player.position) as usize].or(prog.head_coach).filter(|&c| Some(c) != you);
    if let Some(c) = coach
        && u < chance * LEAN_CAP
        && u < chance * coach_lean(w, c)
    {
        let mut a = new_act(
            w,
            RuleId::Tampering,
            Org::Program(j),
            Party::Coach(c),
            today.add(-(7 + (key_uniform(s ^ 0x2, k) * 50.0) as i32)),
        );
        a.other = Some(Party::Player(id));
        a.against = Some(Org::Program(from));
        a.head = prog.head_coach;
        a.staff = Some(c);
        a.gained = Gain::Moved;
        let go = key_uniform(s ^ 0x3, k);
        let nil = today >= day(NIL_FROM);
        if nil && go < GO_THROUGH_COLLECTIVE {
            a.there.push(Party::Collective(j));
            a.go_between = true;
            a.what.push("word through the collective before he entered".into());
        } else if go < go_between(nil) {
            a.go_between = true;
            a.what.push("word through an agent, a trainer or a former teammate before he entered".into());
        } else {
            a.what.push("contact before he entered the portal".into());
        }
        v.push(a);
    }
    if let Some(g) = bid.filter(|&g| g > 0.0)
        && book::rule(RuleId::NilInducement).in_force(today)
    {
        v.push(nil_inducement(w, i, j, g, Gain::Moved, k ^ 0x7A));
    }
    for a in v {
        act(w, a);
    }
}

/// An agent's money to a player before his eligibility ran out, by his
/// draft round, the agent's makeup and the player's (USC's Reggie Bush,
/// North Carolina 2010; proposed, not confirmed: a first-rounder one in
/// four at ordinary makeup, the second and third rounds one in eight, the
/// rest one in sixteen, an undrafted man one in fifty).
pub(crate) fn agent_signed(w: &mut World, i: usize, a: usize) {
    let p = &w.people[i];
    let Some(c) = p.pro.as_ref() else { return };
    let rookie = match c.draft {
        Some(d) => d.0 == w.year,
        None => c.first_year >= w.year,
    };
    let Some(&j) = p.path.last() else { return };
    if !rookie || p.college.is_none() || j >= w.programs.len() || !ncaa(w.programs[j].division) {
        return;
    }
    let round = c.draft.map_or(9, |d| d.1);
    let (base, lo, hi) = match round {
        1 => (0.25, 20_000.0, 100_000.0),
        2 | 3 => (0.12, 10_000.0, 40_000.0),
        4..=7 => (0.06, 3_000.0, 15_000.0),
        _ => (0.02, 2_000.0, 8_000.0),
    };
    let id = p.player.id;
    let k = id as u64;
    let s = seed(w, 0xA6);
    let u = key_uniform(s ^ 0x1, k);
    if u >= base * LEAN_CAP {
        return;
    }
    let l = lean(&makeup::makeup(w, Them::Agent(a))) * lean(&makeup::of_person(w, i)).sqrt();
    if u >= base * l.min(LEAN_CAP) {
        return;
    }
    // In his last college season.
    let d = Date::ymd(w.year - 1, 9, 1).add((key_uniform(s ^ 0x2, k) * 150.0) as i32);
    let mut x = new_act(w, RuleId::AgentBenefits, Org::Program(j), Party::Agent(a), d);
    x.other = Some(Party::Player(id));
    x.dollars = span(lo, hi, key_uniform(s ^ 0x3, k));
    x.gained = Gain::Client;
    x.what.push("an agent's money to him and his family before his last game".into());
    act(w, x);
}

/// A free agent's deal agreed on the first day talks were allowed came out
/// of talks before them, at this chance for an ordinary general manager
/// (the Falcons and Kirk Cousins, 2024; proposed, not confirmed). The
/// caller leaves out a club whose free agency is yours.
const FA_TAMPER: f64 = 0.2;

/// `former`: the club he played for, whose man he still was.
pub(crate) fn fa_agreed(w: &mut World, i: usize, t: usize, apy: f64, former: Option<usize>) {
    let id = w.people[i].player.id;
    let k = id as u64;
    let s = seed(w, 0xFA);
    let u = key_uniform(s, k ^ (t as u64) << 40);
    if u >= FA_TAMPER * LEAN_CAP {
        return;
    }
    if u >= FA_TAMPER * gm_lean(w, t) {
        return;
    }
    let mut a = Act::new(w, RuleId::NflTampering, Org::Club(t), Party::Gm(t));
    a.other = Some(Party::Player(id));
    a.head = w.nfl[t].head_coach;
    if let Some(ag) = w.people[i].pro.as_ref().and_then(|c| c.agent) {
        a.there.push(Party::Agent(ag));
    }
    a.dollars = apy;
    a.gained = Gain::Signed;
    a.against = former.filter(|&f| f != t).map(Org::Club);
    a.what.push("terms talked before the window opened".into());
    act(w, a);
}

/// A high school transfer for football: the new school's coach talked him
/// into it at this chance for an ordinary coach, by why he moved (a
/// private power that hunted him most; Turlock and Millard South, 2025;
/// proposed, not confirmed), and an athletic move his family made "into
/// the district" was on paper only at this chance for an ordinary family.
const HS_HUNTED: f64 = 0.6;
const HS_NATIONAL: f64 = 0.35;
const HS_FOLLOW: f64 = 0.25;
const HS_UP: f64 = 0.15;
const HS_FALSE_ADDRESS: f64 = 0.1;

/// An assistant's share of a head coach's chance to talk a boy into a move,
/// at your school (proposed, not confirmed).
const HS_ASSISTANT: f64 = 0.4;

pub(crate) fn hs_moved(w: &mut World, i: usize, from: usize, to: usize, why: HsWhy, family: bool, out_of_state: bool) {
    let mine = match Team::run(w) {
        Some(Team::High(h)) => Some(h),
        _ => None,
    };
    let base = match why {
        HsWhy::Hunted => HS_HUNTED,
        HsWhy::National => HS_NATIONAL,
        HsWhy::Follow => HS_FOLLOW,
        HsWhy::Up => HS_UP,
        HsWhy::Other => return,
    };
    let id = w.people[i].player.id;
    let k = id as u64;
    let s = seed(w, 0x45);
    let you = makeup::your_coach(w);
    let coach = w.high_schools[to].coach.filter(|&c| Some(c) != you);
    let today = w.today;
    let mut v: Vec<Act> = Vec::new();
    // At your school you talk to a family yourself (`scouting::pitch`); an
    // assistant now and then does it without you.
    let staff = if mine == Some(to) { w.career.as_ref().map_or(&[][..], |c| &c.hs_staff[..]) } else { &[] };
    if !staff.is_empty() && key_uniform(s ^ 0x1, k) < base * HS_ASSISTANT {
        let who = &staff[((key_uniform(s ^ 0x4, k) * staff.len() as f64) as usize).min(staff.len() - 1)];
        let by = Party::Assistant(who.key());
        let mut a = new_act(
            w,
            RuleId::UndueInfluence,
            Org::School(to),
            by,
            today.add(-(10 + (key_uniform(s ^ 0x2, k) * 120.0) as i32)),
        );
        a.other = Some(Party::Player(id));
        a.against = Some(Org::School(from));
        a.head = you;
        a.gained = Gain::Moved;
        a.what.push("talked him into the move".into());
        v.push(a);
    }
    if let Some(c) = coach
        && key_uniform(s ^ 0x1, k) < base * coach_lean(w, c)
    {
        let mut a = new_act(
            w,
            RuleId::UndueInfluence,
            Org::School(to),
            Party::Coach(c),
            today.add(-(10 + (key_uniform(s ^ 0x2, k) * 120.0) as i32)),
        );
        a.other = Some(Party::Player(id));
        a.against = Some(Org::School(from));
        a.head = Some(c);
        a.gained = Gain::Moved;
        a.what.push("talked him into the move".into());
        v.push(a);
    }
    if family && !out_of_state && why != HsWhy::Follow {
        let l = lean(&makeup::makeup(w, Them::Kin(id, 0)));
        if key_uniform(s ^ 0x3, k) < HS_FALSE_ADDRESS * l {
            let mut a = new_act(w, RuleId::ResidencyFraud, Org::School(to), Party::Family(id), today);
            a.other = Some(Party::Player(id));
            a.against = Some(Org::School(from));
            a.head = coach.or(you.filter(|_| mine == Some(to)));
            a.gained = Gain::Moved;
            a.what.push("an address in the district the family doesn't live at".into());
            v.push(a);
        }
    }
    for a in v {
        act(w, a);
    }
}

/// Why a high school boy moved, as the acts read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HsWhy {
    Up,
    National,
    Hunted,
    Follow,
    Other,
}

// --- The pending changes ----------------------------------------------------

/// Each summer from 2027, the chance the NCAA adopts each pending change
/// it hasn't yet (calendar topic 11's items 14 and 15; proposed, not
/// confirmed): the engagement period went back to the task force in August
/// 2026, the reasonable-person standard was tabled in October 2026. Each
/// holds from the day it passes. Item 13, the Commission's participation
/// agreement, comes the same way from lane IF5 (`case::VOTE_AGREEMENT`).
const VOTE_ENGAGEMENT: f64 = 0.35;
const VOTE_STANDARD: f64 = 0.3;

pub(crate) fn votes(w: &mut World) {
    if w.year < 2027 {
        return;
    }
    let s = w.options.seed as u64 ^ 0x1F2_7073;
    for (p, chance, text) in [
        (
            Pending::EngagementPeriod,
            VOTE_ENGAGEMENT,
            "The NCAA adopts an engagement period before each portal window: talks with players who can enter become legal in a set window, and earlier contact is still tampering.",
        ),
        (
            Pending::ReasonablePerson,
            VOTE_STANDARD,
            "The NCAA adopts the reasonable-person standard for tampering: enforcement can charge it on circumstantial evidence.",
        ),
        (
            Pending::CommissionAgreement,
            super::case::VOTE_AGREEMENT,
            "All 68 power schools have signed the College Sports Commission's participation agreement: its rulings now bind them, with postseason bans for the worst NIL breaches.",
        ),
    ] {
        if w.infractions.passed.iter().any(|x| x.0 == p) {
            continue;
        }
        if key_uniform(s ^ p.item() as u64, w.year as u64) < chance {
            let today = w.today;
            w.infractions.passed.push((p, today));
            w.log.rule_changes.push(text.to_string());
            w.calendar.post(Event::new(today, Level::College, Kind::RuleChange, Loudness::Big, text.to_string()));
        }
    }
}
