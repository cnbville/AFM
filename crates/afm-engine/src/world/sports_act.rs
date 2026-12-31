//! The Protect College Sports Act (S. 4668): what it changes about
//! transfers, players' money, coaches and tampering.
//!
//! Congress passed it in December 2026 (the Senate's last vote was 71-27
//! on December 19); it waits for the president's signature. [`SIGNED`] is
//! the switch: with no date nothing in the game changes, and with one the
//! law works from that day in every world. Checked against the enrolled
//! text (govinfo.gov, BILLS-119s4668enr) on December 25, 2026. How it works
//! and what is still open: `docs/design/college-sports-act.md`.
//!
//! - **Transfers** ([`sits`]): from the day it is signed an undergraduate
//!   moves once between four-year schools and plays at once; each later
//!   move sits a season, whatever the division. A graduate, a man from a junior
//!   college, one whose head coach left, one whose school dropped football
//!   and one harassed by someone at his school never sit. Moves made before
//!   the law don't count.
//! - **Money** ([`settle`]): a school may pay up to $22.5M a year over the
//!   House cap, only to its own players who finished a season there (the
//!   retention fund), for nine years. From January 1, 2028 the third party's deals
//!   (collectives, boosters, marketing partners) count toward the cap.
//! - **Coaches** ([`coach_held_until`]): the head coach or a coordinator
//!   of an FBS team this season can't do a head coach's work for another FBS school until his own
//!   team's season is over, fired in the middle of it or not. And a buyout
//!   ([`buyout_cap`]), either way, is no more than one year's pay on a deal
//!   signed under the law at a school that takes in over $80M.
//! - **Scholarships** ([`aid_rule`]): never ended for football or a roster
//!   decision.
//! - **Agents** ([`kept_income`], [`binds_agents`]): 5% of an endorsement at
//!   most, and an agent who tampers can be punished.
//! - **Players from abroad**: a fifth of a roster at most from July 1, 2029.
//!   The world has none in college, so it is only shown ([`rules`]).
//!
//! The five-year window it writes into law is the NCAA's own rule since
//! 2026-27 (`eligibility::five_in_five`), so nothing changes there.
//!
//! A program's `Collective::budget` holds all its money for players, the
//! retention fund included (`Collective::retention`, always a part of the
//! school's own pot, `Collective::school`). The fund frees the rest of the
//! money: a school pays the players it has from the fund first. So what
//! holds is the limit on newcomers ([`newcomer_budget`], `Budget::for_new`
//! at your desk): recruits and transfers never take more than the money
//! outside the fund.

use crate::calendar::{ChangeState, Date};

use super::coach::{Contract, Employer, Group, Role};
use super::data::Division;
use super::folk::Team;
use super::front_office::planned;
use super::program::{Collective, Program};
use super::{Person, World, ncaa};

/// The day the president signed it. None: not signed yet (as of December
/// 22, 2026), so nothing here is in force.
pub const SIGNED: Option<Date> = None;

/// The retention fund's limit a school, over the House cap, in a
/// money year: the text gives one figure, and it never grows (sec. 114).
const FUND_LIMIT: f64 = 22.5e6;
/// The fund is open for this many years from the signing (sec. 114).
const FUND_YEARS: i32 = 9;

/// The share of what its athletic department earns that a school puts in
/// the fund, up to the limit: about $10M at a department that earns $100M,
/// all of it from $225M (proposed, not confirmed). The richest dozen or so
/// departments earn that, and more than a dozen schools already spend past
/// $50M on football.
const FUND_SHARE: f64 = 0.10;

/// How much of his lean toward leaving a man keeps when his next school
/// would have him sit a season (proposed, not confirmed). His pull to a
/// better offer has its own size (`elsewhere::SITS`).
const SIT_STAY: f64 = 0.4;
/// The same when the season he sits is the last on his clock.
const SIT_LAST: f64 = 0.1;

/// What a school bids for a man who sits his first season there, against
/// one who plays at once (proposed, not confirmed).
const SIT_BID: f64 = 0.35;

/// The day the law was signed in this world: the game's own date, or a
/// test's (`World::act_signed`).
fn signed(w: &World) -> Option<Date> {
    w.act_signed.or(SIGNED)
}

/// Whether the law is in force today.
pub fn in_force(w: &World) -> bool {
    signed(w).is_some_and(|d| w.today >= d)
}

/// The day third-party deals start to count toward the cap.
fn counts_from() -> Date {
    Date::ymd(2028, 1, 1)
}

// --- Transfers -----------------------------------------------------------------------------

/// Whether his head coach left in this cycle: the one coach whose exit
/// frees a player to move again (a coordinator's doesn't).
fn head_coach_left(w: &World, c: usize) -> bool {
    w.programs[c].hc_changed == super::staff::cycle_year(w)
}

/// Whether the law itself lets him move without touching his one free
/// transfer: a graduate, a man from a junior college, a head coach who
/// left, a dropped sport, or harassment by someone at his school. The last
/// is a man who filed a complaint against you there: the world keeps no
/// abuse on other staffs, and no assault anywhere.
fn exempt(w: &World, p: &Person) -> bool {
    let Some(c) = p.college else { return true };
    p.cal.graduated
        || w.programs[c].division == Division::JUCO
        || head_coach_left(w, c)
        || !w.programs[c].plays(super::staff::cycle_year(w) + 1)
        || super::folk::persona::manner::abused_at(w, p.player.id, c)
}

/// Whether the law has him sit his first season at a school of `to`: a
/// later undergraduate move to any four-year school (sec. 112 names no
/// division), with none of its exceptions. Never while the law isn't in
/// force.
pub fn sits(w: &World, p: &Person, to: Division) -> bool {
    in_force(w) && p.roads.act_transfers > 0 && to != Division::JUCO && !exempt(w, p)
}

/// He moves to a school of `to` today (read before he moves): his one free
/// transfer is used, unless one of the law's exceptions carried him (they
/// come on top of it, sec. 112).
pub(crate) fn moved(w: &mut World, i: usize, to: Division) {
    if in_force(w) && to != Division::JUCO && !exempt(w, &w.people[i]) {
        let n = &mut w.people[i].roads.act_transfers;
        *n = n.saturating_add(1);
    }
}

/// The share of his lean a man keeps on the portal's day when he would sit
/// a season at a school of `to`, by the NCAA's rules or this law's
/// (`recruiting::would_sit`): None for anyone who wouldn't.
pub(crate) fn sit_hold(w: &World, p: &Person, to: Division, label: i32) -> Option<f64> {
    let div = w.programs[p.college?].division;
    super::recruiting::would_sit(w, p, to)
        .then(|| if super::eligibility::seasons_after(p, div, label + 1) == 0 { SIT_LAST } else { SIT_STAY })
}

/// What a bid for `p` at program `j` is worth against one for a man who
/// plays at once.
pub(crate) fn bid_share(w: &World, j: usize, p: &Person) -> f64 {
    if super::recruiting::would_sit(w, p, w.programs[j].division) { SIT_BID } else { 1.0 }
}

// --- Money ---------------------------------------------------------------------------------

/// The most football can pay from the retention fund in money year `year`:
/// its share of the school's limit, as of the cap (`ncaa::FOOTBALL_SHARE`).
/// Nothing once a money year begins past the fund's nine years.
fn football_limit(w: &World, year: i32) -> f64 {
    let open = signed(w).is_some_and(|d| {
        let (y, m, day) = d.parts();
        Date::ymd(year, 7, 1) < Date::ymd(y + FUND_YEARS, m, day)
    });
    if open { ncaa::FOOTBALL_SHARE * FUND_LIMIT } else { 0.0 }
}

/// Football's part of the fund at a school whose department earns `earned`
/// a year, from its own money.
fn own_fund(w: &World, year: i32, earned: f64) -> f64 {
    (ncaa::FOOTBALL_SHARE * FUND_SHARE * earned.max(0.0)).min(football_limit(w, year))
}

/// Puts the law on a program's money for `year`: `own`, the school's own
/// money for the retention fund, and with `counts` the third party's deals
/// under the cap. Money over the cap goes to the fund while it has room
/// (the donors give it to the school instead) and is gone past that. A
/// second pass on the same money changes nothing. `limit` is the most the
/// fund holds (`football_limit`).
fn put_on(c: &mut Collective, rules: &ChangeState, year: i32, limit: f64, own: f64, counts: bool) {
    let share = (c.school - c.retention).max(0.0);
    let third = (c.budget - c.school).max(0.0);
    let mut fund = c.retention.max(own);
    let mut open = share + third;
    if counts {
        let cap = ncaa::FOOTBALL_SHARE * ncaa::revenue_cap(rules, year).unwrap_or(f64::INFINITY);
        let over = (open - cap).max(0.0);
        open -= over;
        fund = (fund + over).min(limit.max(fund));
    }
    let part = if share + third > 0.0 { share / (share + third) } else { 1.0 };
    c.retention = fund;
    c.school = fund + open * part;
    c.budget = fund + open;
}

/// Whether the law's money rules reach a program: one that shares the
/// whole House cap already. The rest share a small part of it, so neither
/// the fund nor the count changes what they can pay.
fn reaches(prog: &Program, year: i32) -> bool {
    prog.division == Division::FBS && prog.power_four() && ncaa::shares_revenue(prog, year)
}

/// Every program's money for `year` under the law: called when the money
/// is set each February, on the day the law is signed, on the day
/// third-party deals start to count, and on a file saved before.
pub(crate) fn settle(w: &mut World, year: i32) {
    if !in_force(w) {
        return;
    }
    let counts = year >= counts_from().year();
    let limit = football_limit(w, year);
    for j in 0..w.programs.len() {
        if reaches(&w.programs[j], year) {
            let own = own_fund(w, year, super::staff::program_earned(w, j));
            put_on(&mut w.programs[j].collective, &w.changes, year, limit, own, counts);
        }
    }
}

/// The day's step: the law takes hold on the money the day it is signed
/// and the day third-party deals start to count.
pub(crate) fn day(w: &mut World) {
    if signed(w) == Some(w.today) {
        note_deals(w);
        tell(w);
    }
    if signed(w) == Some(w.today) || (w.today == counts_from() && in_force(w)) {
        settle(w, w.today.year());
    }
}

/// A file saved before the game knew the signing date, or before this
/// lane: its money under the law.
pub fn after_load(w: &mut World) {
    if in_force(w) && w.act.before.is_none() {
        note_deals(w);
    }
    if in_force(w) && w.programs.iter().all(|p| p.collective.retention <= 0.0) {
        settle(w, w.today.year());
    }
}

/// New third-party money came in during the year (a donor's gift): under
/// the cap once those deals count.
pub(crate) fn gift(w: &mut World, j: usize) {
    let year = w.today.year();
    if in_force(w) && year >= counts_from().year() && reaches(&w.programs[j], year) {
        let limit = football_limit(w, year);
        put_on(&mut w.programs[j].collective, &w.changes, year, limit, 0.0, true);
    }
}

/// The budget program `j` bids for recruits and transfers on. The fund
/// frees the rest of a school's money, so it is the whole budget until
/// newcomers at its level take more of a year's money (what they took last
/// July, `NilBook::new_share`) than the law leaves for them.
pub(crate) fn newcomer_budget(w: &World, j: usize) -> f64 {
    let c = &w.programs[j].collective;
    if c.retention <= 0.0 || c.budget <= 0.0 {
        return c.budget;
    }
    let take = w.nil_book.new_share[super::nil_bid::level(&w.programs[j])] * c.budget;
    if take <= 0.0 {
        return c.budget;
    }
    c.budget * ((c.budget - c.retention) / take).min(1.0)
}

/// What the athletic department pays into the fund for every sport in
/// money year `year`, for its books.
pub(crate) fn department_fund(w: &World, prog: &Program, year: i32, earned: f64) -> f64 {
    let on = signed(w).is_some_and(|d| d <= Date::ymd(year, 7, 1));
    if on && reaches(prog, year) { own_fund(w, year, earned) / ncaa::FOOTBALL_SHARE } else { 0.0 }
}

// --- Coaches -------------------------------------------------------------------------------

/// What the law keeps on the world.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Book {
    /// The FBS and FCS coaches' deals the day it took hold: these keep
    /// their own buyouts (`buyout_cap`).
    before: Option<Vec<OldDeal>>,
    /// Head coaches hired who still finish their own team's season.
    agreed: Vec<Agreed>,
}

/// A deal signed before the law: whose, where, for which job and through
/// which season. More years, a new job or a new school is a new deal.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct OldDeal {
    coach: u32,
    at: Employer,
    role: Role,
    through: i32,
}

/// A head job settled with a man who can't start yet.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Agreed {
    at: Employer,
    pub(crate) coach: usize,
    /// Where he works while he waits (None: already let go).
    from: Option<Employer>,
    /// What he signs for, and why he said yes, as the search left it.
    pub(crate) price: Option<f64>,
    pub(crate) why: String,
}

/// The cap on buyouts reaches schools whose athletic department earned
/// more than this in a year.
const CAP_EARNED: f64 = 80.0e6;

/// The cap: a buyout can't pass one year of the base salary in the deal.
/// Today's head coaches have a small base (often under a tenth) and the
/// rest in other pay. A new deal under the law is read to put it all in
/// the base, since that alone protects the coach, so the cap is one year's
/// whole pay (proposed, not confirmed).
const CAP_YEARS: f64 = 1.0;

fn fbs(w: &World, e: Employer) -> Option<usize> {
    match e {
        Employer::College(p) if w.programs[p].division == Division::FBS => Some(p),
        _ => None,
    }
}

/// The first morning program `p`'s season is behind it, as the law reads a
/// season (its bowl or playoff included): None when no season is under way
/// or it is over. While a postseason place may still come it is the day
/// after the title game, the latest it can be.
fn season_until(w: &World, p: usize) -> Option<Date> {
    let on = w.college.as_ref().is_some_and(|c| c.started && !c.finished && c.year == w.dates.season);
    let team = Team::College(p);
    if !on || w.today > w.dates.title_game || planned::season_over(w, team, w.today) {
        return None;
    }
    let last = planned::games(w, team).into_iter().max()?.add(1);
    let sure = last > w.today && planned::season_over(w, team, last);
    Some(if sure { last } else { w.dates.title_game.add(1) })
}

/// The staff the law names: the head coach and the coordinators, special
/// teams' included (his room is the specialists').
fn leads(r: Role) -> bool {
    !matches!(r, Role::PositionCoach(g) if g != Group::Specialists)
}

/// The first day coach `c` may work as head coach at `e`, when the law
/// makes him wait: he is another FBS team's head coach or coordinator, or
/// was at any point this season (its interim head coach counts), and that
/// team still plays. A position coach, an assistant's job, the NFL, a
/// smaller college and a promotion at his own school aren't covered
/// (sec. 110). His new team's own bowl stays its interim's.
pub fn coach_held_until(w: &World, c: usize, e: Employer, role: Role) -> Option<Date> {
    if role != Role::HeadCoach || !in_force(w) {
        return None;
    }
    fbs(w, e)?;
    let co = &w.coaches[c];
    let led = |x: Employer, r: Role| {
        leads(r) || fbs(w, x).is_some_and(|p| super::infractions::suspension::interim_hire(w, p) == Some(c))
    };
    let now = co.job.filter(|j| led(j.employer, j.role)).map(|j| j.employer);
    let season = |s: &&super::coach::Stint| s.to >= w.dates.season;
    let earlier = co.history.iter().rev().take_while(season).filter(|s| led(s.employer, s.role)).map(|s| s.employer);
    now.into_iter().chain(earlier).filter(|&x| x != e).filter_map(|x| season_until(w, fbs(w, x)?)).max()
}

/// A search settled on a man the law still holds: the job is his, he
/// coaches his own team to the end of its season first.
pub(crate) fn agree(w: &mut World, c: usize, e: Employer, price: Option<f64>, why: String) {
    let from = w.coaches[c].job.map(|j| j.employer);
    w.act.agreed.retain(|a| a.at != e);
    w.act.agreed.push(Agreed { at: e, coach: c, from, price, why });
}

/// Whether the head job at `e` is promised to a man who hasn't started.
pub(crate) fn promised(w: &World, e: Employer, role: Role) -> bool {
    role == Role::HeadCoach && w.act.agreed.iter().any(|a| a.at == e)
}

/// Who the head job at `e` is promised to.
#[cfg(test)]
pub(crate) fn promised_to(w: &World, e: Employer) -> Option<usize> {
    w.act.agreed.iter().find(|a| a.at == e).map(|a| a.coach)
}

/// The same, while the law still holds him.
pub(crate) fn waits(w: &World, e: Employer, role: Role) -> bool {
    role == Role::HeadCoach && w.act.agreed.iter().any(|a| a.at == e && coach_held_until(w, a.coach, e, role).is_some())
}

/// The man the head job at `e` was promised to, free to start today. None
/// when nobody was, or he has retired or taken another job since: the
/// search goes on.
pub(crate) fn starts(w: &mut World, e: Employer, role: Role) -> Option<Agreed> {
    if role != Role::HeadCoach {
        return None;
    }
    let k = w.act.agreed.iter().position(|a| a.at == e)?;
    let a = w.act.agreed.remove(k);
    let co = &w.coaches[a.coach];
    let job = co.job.map(|j| j.employer);
    (!co.retired && (job.is_none() || job == a.from)).then_some(a)
}

/// The head job at `e` is filled: nobody waits for it any more.
pub(crate) fn filled(w: &mut World, e: Employer) {
    w.act.agreed.retain(|a| a.at != e);
}

/// The men who agreed to a head job and wait: off every other search.
pub(crate) fn spoken_for(w: &World) -> impl Iterator<Item = usize> + '_ {
    w.act.agreed.iter().map(|a| a.coach)
}

/// The deals signed before the law, kept the day it takes hold (or, in a
/// file from before this rule, the day it is loaded).
fn note_deals(w: &mut World) {
    let old = (0..w.coaches.len())
        .filter_map(|c| {
            let (k, j) = (super::staff::deals::of(w, c)?, w.coaches[c].job?);
            let Employer::College(p) = j.employer else { return None };
            matches!(w.programs[p].division, Division::FBS | Division::FCS).then_some(OldDeal {
                coach: c as u32,
                at: j.employer,
                role: j.role,
                through: k.through,
            })
        })
        .collect();
    w.act.before = Some(old);
}

/// The most a buyout can come to on coach `c`'s deal `k` at `at`, whoever
/// would owe it: one year's pay on a deal signed under the law, at a school
/// that shares revenue and takes in over $80M. None where the law doesn't
/// reach.
pub(crate) fn buyout_cap(w: &World, c: usize, at: Employer, role: Role, k: &Contract) -> Option<f64> {
    let years = cap_years(w, at)?;
    let old = OldDeal { coach: c as u32, at, role, through: k.through };
    w.act.before.as_ref().is_none_or(|v| !v.contains(&old)).then_some(years * k.salary)
}

/// The most a buyout on a deal signed today at `at` can come to, in years of
/// its pay. None where the law doesn't reach.
pub fn cap_years(w: &World, at: Employer) -> Option<f64> {
    if !in_force(w) {
        return None;
    }
    let Employer::College(p) = at else { return None };
    let reached =
        ncaa::shares_revenue(&w.programs[p], w.dates.season) && super::staff::program_earned(w, p) > CAP_EARNED;
    reached.then_some(CAP_YEARS)
}

// --- Players' scholarships, agents and tampering -------------------------------------------

/// The rule that keeps a cut or hurt player's athletic aid at program `j`
/// while he stays in school, by its name. None: his school may end it. The
/// law says so for every school that gives athletic aid; Division I has it
/// already (`ncaa::aid_rule`).
pub fn aid_rule(w: &World, j: usize) -> Option<&'static str> {
    let (prog, season) = (&w.programs[j], w.dates.season);
    if in_force(w) && ncaa::no_aid_words(prog, season).is_none() {
        return Some("the college sports law");
    }
    ncaa::aid_rule(prog, season)
}

/// Whether he keeps his aid, or a cadet his paid way (`ncaa::aid_kept`).
pub fn aid_kept(w: &World, j: usize) -> bool {
    aid_rule(w, j).is_some() || ncaa::aid_kept(&w.programs[j], w.dates.season)
}

/// What an agent takes of an endorsement without the law, and the most he
/// may take with it. The first is proposed, not confirmed: reports give 10%
/// to 20%, and more in the worst cases.
const AGENT_FEE: f64 = 0.15;
const FEE_CAP: f64 = 0.05;

/// A college player's yearly money as he weighs it against leaving: his
/// own endorsements are worth a little more to him once the law caps what
/// an agent takes of them.
pub(crate) fn kept_income(w: &World, p: &Person) -> f64 {
    if !in_force(w) {
        return p.nil_income;
    }
    p.nil_income + (p.brand as f64).min(p.nil_income) * ((1.0 - FEE_CAP) / (1.0 - AGENT_FEE) - 1.0)
}

/// Whether agents were bound by the tampering rules on day `d`: the law
/// lets the associations fine and decertify them, so one can be made to
/// say who sent him.
pub(crate) fn binds_agents(w: &World, d: Date) -> bool {
    signed(w).is_some_and(|s| d >= s)
}

// --- Telling you ---------------------------------------------------------------------------

/// One of the law's rules in plain words, for the Compliance screen.
pub struct Rule {
    pub name: &'static str,
    pub what: &'static str,
    pub costs: &'static str,
    pub binds: &'static str,
}

/// The law's rules for you, once it is signed (empty before).
pub fn rules(w: &World) -> Vec<Rule> {
    if !in_force(w) {
        return Vec::new();
    }
    vec![
        Rule {
            name: "One free transfer",
            what: "An undergraduate moves once between four-year schools and plays at once. After that he sits a season, unless he graduated, his head coach left, his school dropped football or he was harassed there.",
            costs: "He sits out his first season at the new school.",
            binds: "players",
        },
        Rule {
            name: "Head coaches finish the season",
            what: "An FBS head coach or coordinator does no head coach's work for another FBS school until his team's last game, its bowl or playoff included. It holds a man fired during the season too. Position coaches are free.",
            costs: "He can't be a head coach for the rest of the season and all of the next.",
            binds: "head coaches, coordinators and schools",
        },
        Rule {
            name: "Buyouts capped at a year's pay",
            what: "On deals signed since the law, at schools that take in over $80M a year. It holds both ways: what a school owes a coach it fires, and what he owes when he leaves.",
            costs: "Money past the cap can't be paid.",
            binds: "coaches, general managers and schools",
        },
        Rule {
            name: "Scholarships are safe",
            what: "A school can't end or cut a scholarship over how a man plays, an injury or a roster decision. It ends if he transfers or breaks team or school rules.",
            costs: "The school keeps paying it.",
            binds: "schools",
        },
        Rule {
            name: "Agents take 5% at most",
            what: "Of a player's endorsement money. Agents register, and they answer for tampering too.",
            costs: "A fine, or the agent loses his right to work with college players.",
            binds: "agents",
        },
        Rule {
            name: "Players from abroad",
            what: "From July 1, 2029 at most a fifth of a team's roster. Citizens and green card holders don't count.",
            costs: "The men over the limit can't be on the roster.",
            binds: "schools",
        },
    ]
}

/// The day it is signed: what changes for you, in your inbox.
fn tell(w: &mut World) {
    if !matches!(Team::seat(w), Some(Team::College(_))) {
        return;
    }
    let text = "The president signed the college sports law. From today a player gets one free transfer and sits a \
                season after the next. A head coach can't start at another school until his season is over, and new \
                buyouts stop at a year's pay. Your Compliance page has every rule.";
    super::folk::post_mine(w, w.today, crate::calendar::Loudness::Big, false, "The college sports law", text);
}
