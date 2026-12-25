//! The league office (infractions lane IF8, `docs/design/infractions.md`,
//! IN11): what the NFL does with a report on one of its clubs.
//!
//! - **The desk** (`day`, each morning with the college desks): it reads the
//!   new leads on a club and takes most of them up (`holds`): the league has
//!   32 clubs, its own auditors and its own security. An injury report is a
//!   letter in weeks; the rest is an investigation as long as the real ones
//!   under that policy ran (`inquiry_days`).
//! - **The ruling** (`rule`), by the policy: tampering, the cap and the
//!   integrity of the game cost picks (the draft order), fines and, at the
//!   worst, the head coach's games; practice past the CBA costs a week of
//!   offseason practice and fines, and a fourth-round pick for a second one
//!   in a year (CBA Article 21); an injury report costs a fine; a bet costs
//!   the player his games (`bet_games`), and the people system carries his
//!   suspension (`people::league_ruled`).
//! - **The appeal** (`appealed`): a club can go to the commissioner, who
//!   hears it himself within three weeks. He seldom moves: he can make a pick
//!   a round later, cut a fine and halve a coach's games. A player's appeal
//!   is his own (`folk::courts`).
//! - **Personal conduct** (`conduct`): the league's suspensions for trouble
//!   off the field are ruled in `people`; each is kept here as an act and a
//!   case under the policy, so the store holds every league ruling.
//!
//! AI clubs and yours run on the same desk; your own part (your answer to
//! the league, your appeal) is `club_seat`. Every draw is keyed. Every size
//! here is proposed, not confirmed; the real rulings they are set against are
//! in `data/real-world/infractions.json` (`nfl_cases`).

use super::association::{Appeal, Out};
use super::case::{self, Stage, Steps};
use super::{Act, Channel, Forum, Lead, Org, Part, Party, Penalty, coach_of};
use crate::calendar::infractions::{self as book, Body, RuleId as R};
use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::training::rules::Block;
use crate::world::World;
use crate::world::coach::Employer;
use crate::world::folk::Team;
use crate::world::folk::claims::words::{counted, list};
use crate::world::people::Trouble;
use crate::world::season::key_uniform;

// --- What breaks the integrity of the game ---------------------------------------------

/// The ways a club has broken the integrity of the game: what it did (as an
/// act says it), how grave the league calls it (0-1), and how often it is
/// this one (proposed, not confirmed). The real ones: the Patriots' signals
/// in 2007 and 2019, the Saints' pool in 2009-11, the Patriots' balls in
/// 2014, the Falcons' crowd noise in 2013-14, the Browns' texts in 2014 and
/// the Giants' walkie-talkie in 2016.
pub(crate) const EDGES: [(&str, f64, f64); 5] = [
    ("filmed an opponent's signals from the sideline", 0.8, 0.25),
    (POOL, 1.0, 0.08),
    ("let air out of the game balls after the officials checked them", 0.8, 0.12),
    ("piped crowd noise into the stadium", 0.35, 0.2),
    ("sent messages to the sideline during games", 0.1, 0.35),
];
pub(crate) const POOL: &str = "ran a pool that paid players for hits that put a man out of the game";

fn grave(a: &Act) -> f64 {
    a.what.first().and_then(|x| EDGES.iter().find(|e| e.0 == x)).map_or(0.35, |e| e.1)
}

/// What an act says when a club called an underclassman or his family before
/// the league let its scouts speak to him (`scouting::public::may_speak`).
pub(crate) const UNDERCLASSMAN: &str = "a call to an underclassman's family his school hadn't cleared";

/// What an act says when the man was under contract elsewhere.
pub(crate) const UNDER_CONTRACT: &str = "talks while he was under contract with another club";

// --- Sizes (proposed, not confirmed) ------------------------------------------------

/// How long a break can still be taken up, and how long a ruling counts as a
/// repeat: four years, and ten.
const LIMIT_YEARS: i32 = 4;
const REPEAT_YEARS: i32 = 10;

/// Days the league looks into a break, by its policy: practice film in weeks
/// (Seattle and the 2021 cases), a bet one to five months, tampering two to
/// seven (the Falcons in 2024 three, the Dolphins in 2022 six), the integrity
/// of the game one to seven (the Patriots in 2020 six), a payroll audit three
/// months to a year (the 49ers' 2022 books ruled in March 2024).
fn inquiry_days(rule: R, u: f64) -> i32 {
    let (lo, hi) = match rule {
        R::NflPracticeLimits => (21.0, 70.0),
        R::NflGambling => (30.0, 150.0),
        R::NflTampering => (60.0, 210.0),
        R::GameIntegrity => (30.0, 210.0),
        R::CapAndContracts => (90.0, 365.0),
        _ => (45.0, 150.0),
    };
    (lo + (hi - lo) * u) as i32
}
/// Days to an injury report's letter: 10 to 40.
fn letter_days(u: f64) -> i32 {
    10 + (30.0 * u) as i32
}
/// Days to file an appeal, and from filing to the commissioner's hearing
/// (New Orleans in 2012: a week).
pub(crate) const APPEAL_WINDOW: i32 = 5;
fn hearing_days(u: f64) -> i32 {
    7 + (14.0 * u) as i32
}
/// How often an AI club appeals a hard ruling (a pick in the first three
/// rounds, the head coach's games) and any other that costs a pick.
const APPEALS_HARD: f64 = 0.4;
const APPEALS: f64 = 0.1;
/// The commissioner moves on an appeal of his own ruling this often, more
/// the thinner the proof (upheld: the Saints in 2012, the Chiefs in 2016;
/// moved: the Texans in 2023).
const COMMISSIONER_CUTS: f64 = 0.15;
const COMMISSIONER_DOUBTS: f64 = 0.3;
/// The share of a fine that stands when he moves.
const FINE_STANDS: f64 = 0.7;
/// A head coach's name after a ruling on what he did or knew: this much
/// standing lost, up to that. The owner's trust in a general manager after
/// his own break, up to this.
const STANDING: (f64, f64) = (0.2, 1.0);
const GM_TRUST: f64 = 0.15;
/// OTA days in a week of them.
const OTA_WEEK: u16 = 3;
/// The league's policy of 29 September 2023: a bet on NFL games a year at
/// least, on other sports at the club's building two games, then six, then a
/// year. Before it, a year and six games.
const POLICY_2023: (i32, u32, u32) = (2023, 9, 29);
const SEASON_GAMES: u32 = 17;

fn seed(w: &World, salt: u64) -> u64 {
    w.options.seed as u64 ^ 0x1F8_0000_0000 ^ salt
}

/// What a fine of today was in an earlier year: three tenths in 1995 rising
/// to all of it by 2015.
fn money_then(year: i32) -> f64 {
    0.3 + 0.7 * ((year - 1995) as f64 / 20.0).clamp(0.0, 1.0)
}

/// How often the league takes a lead up, by where it came from: a club's own
/// report and its own reviews nearly always, a union grievance or the man
/// himself mostly, a rival's complaint half the time (it must file one, and
/// the Eagles were cleared in 2024), a story with no name behind it less.
pub fn holds(l: &Lead) -> f64 {
    match (l.channel, l.part) {
        (Channel::Office | Channel::Law | Channel::Enforcement, _) => 1.0,
        (Channel::Paper, _) => 0.9,
        (_, Some(Part::Did | Part::Gained)) => 0.8,
        (_, Some(Part::There)) => 0.7,
        (Channel::Rival, _) => 0.5,
        _ => 0.4,
    }
}

// --- The desk --------------------------------------------------------------------------

/// Every morning: the league reads the new leads on its clubs. Its open
/// cases move on with the college desks' (`case::day`).
pub(super) fn day(w: &mut World) {
    let n = w.infractions.leads.len() as u32;
    let from = w.infractions.league.unwrap_or(0);
    w.infractions.league = Some(n);
    for k in from..n {
        intake(w, k as usize);
    }
}

/// A case a file from before this desk left waiting for its ruling (a leak
/// of your talk with an agent): the league looks into it from today.
pub(super) fn waiting(w: &mut World) {
    let today = w.today;
    for c in 0..w.infractions.cases.len() as u32 {
        let x = &mut w.infractions.cases[c as usize];
        if x.forum != Forum::Rules(Body::League) || x.ruled || x.steps.is_some() {
            continue;
        }
        x.steps = Some(Box::new(Steps::at(Stage::Investigation, today.add(60))));
        if x.how.is_empty() {
            x.how = "a reporter dug it up".into();
        }
        if let Some(&act) = x.acts.first() {
            let day = x.opened.unwrap_or(today);
            w.infractions.leads.push(Lead {
                act,
                day,
                channel: Channel::Press,
                teller: None,
                part: None,
                office: None,
            });
        }
        w.infractions.open.push(c);
    }
    w.infractions.league = Some(w.infractions.leads.len() as u32);
}

/// The last day the league can take a break up.
pub fn last_day(a: &Act) -> Date {
    a.through.unwrap_or(super::knowers::when(a)).add(365 * LIMIT_YEARS)
}

fn in_time(a: &Act, today: Date) -> bool {
    last_day(a) >= today
}

/// The `n`th lead, when it is about a club: most start a case.
pub(super) fn intake(w: &mut World, n: usize) {
    let l = w.infractions.leads[n];
    let a = &w.infractions.acts[l.act as usize];
    let Org::Club(t) = a.at else { return };
    if !l.to_body() || a.case.is_some() || !in_time(a, w.today) || !super::knowers::taken_up(w, n, &l) {
        return;
    }
    let today = w.today;
    let (by, rule) = (a.by, a.rule);
    let mut acts = vec![l.act];
    if let Some(x) = a.covers.filter(|&x| w.infractions.acts[x as usize].case.is_none()) {
        acts.push(x);
    }
    // The same man's other breaks of the same policy come in with it: the
    // league asks about the matter, not about everything the club did.
    for (k, x) in w.infractions.acts.numbered().rev() {
        if x.year + LIMIT_YEARS < w.year {
            break;
        }
        if x.rule == rule
            && x.by == by
            && x.at == Org::Club(t)
            && x.case.is_none()
            && !acts.contains(&k)
            && in_time(x, today)
        {
            acts.push(k);
        }
    }
    // The club stops what the league is looking at.
    for &k in &acts {
        let x = &mut w.infractions.acts[k as usize];
        if x.goes_on {
            x.goes_on = false;
            x.through = Some(today);
        }
    }
    let body = Forum::Rules(Body::League);
    // An open case on the same matter takes it in; a player's bets are each
    // man's own.
    let open = w.infractions.open.iter().copied().find(|&c| {
        let x = &w.infractions.cases[c as usize];
        let same = x.acts.first().map(|&k| &w.infractions.acts[k as usize]);
        x.at == Org::Club(t)
            && x.forum == body
            && x.steps.as_ref().is_some_and(|s| s.stage == Stage::Investigation)
            && same.is_some_and(|y| y.rule == rule && (rule != R::NflGambling || y.by == by))
    });
    if let Some(c) = open {
        for &k in &acts {
            let x = &mut w.infractions.acts[k as usize];
            x.case = Some(c);
            x.out.get_or_insert(l.channel);
            w.infractions.cases[c as usize].acts.push(k);
        }
        return;
    }
    let u = key_uniform(seed(w, 0x1), n as u64);
    let steps = if rule == R::InjuryReport {
        Steps::at(Stage::Letter, today.add(letter_days(u)))
    } else {
        Steps::at(Stage::Investigation, today.add(inquiry_days(rule, u)))
    };
    let mut c = super::Case::new(w, body, Org::Club(t), l.channel);
    c.how = super::knowers::told(w, &l);
    c.yours = super::your_org(w) == Some(Org::Club(t));
    c.steps = Some(Box::new(steps));
    let id = super::open(w, c, &acts);
    w.infractions.open.push(id);
    if let (R::NflGambling, Party::Player(p)) = (rule, by) {
        if let Some(i) = w.person_at(p) {
            crate::world::people::league_opened(w, i, Trouble::Gambling, today);
        }
    } else if rule != R::InjuryReport {
        super::club_seat::opened(w, id);
        super::heard::opened(w, id);
    }
}

/// A case's step is due.
pub(super) fn step(w: &mut World, c: u32) {
    let Some(s) = w.infractions.cases[c as usize].steps.as_ref() else { return };
    let (stage, appeal) = (s.stage, s.appeal);
    match stage {
        Stage::Investigation | Stage::Letter => {
            let man = bettor(w, c);
            // At your club each man's own answer (`club_seat`).
            let mine = stage == Stage::Investigation && man.is_none() && super::yours::interviews(w, c);
            let mut acts = case::keep_proven(w, c);
            if mine {
                acts = super::yours::after_proof(w, c, acts);
            }
            if !acts.is_empty() {
                return rule(w, c, &acts);
            }
            case::closed(w, c);
            if let Some(i) = man.and_then(|p| w.person_at(p)) {
                crate::world::people::league_ruled(w, i, 0);
            }
        }
        Stage::Decided if appeal.is_some_and(|x| x.cut.is_none()) => hear(w, c),
        _ => case::close_out(w, c),
    }
}

/// The player a gambling case is about.
fn bettor(w: &World, c: u32) -> Option<u32> {
    let k = *w.infractions.cases[c as usize].acts.first()?;
    match &w.infractions.acts[k as usize] {
        Act { rule: R::NflGambling, by: Party::Player(id), .. } => Some(*id),
        _ => None,
    }
}

// --- The ruling --------------------------------------------------------------------------

/// The policy a case is under: the first act's that isn't a lie about it.
fn policy(w: &World, acts: &[u32]) -> R {
    let rules = acts.iter().map(|&k| w.infractions.acts[k as usize].rule);
    rules.clone().find(|&r| r != R::NflFalseAnswer).or(rules.last()).unwrap_or(R::NflFalseAnswer)
}

/// The club's rulings under a policy in the days before today, this case
/// apart.
fn before(w: &World, c: u32, t: usize, rule: R, days: i32) -> usize {
    let since = w.today.add(-days);
    w.infractions
        .cases
        .iter()
        .enumerate()
        .filter(|&(k, x)| {
            k as u32 != c
                && x.at == Org::Club(t)
                && x.ruled
                && x.decided.is_some_and(|d| d >= since)
                && x.rule(w) == Some(rule)
        })
        .count()
}

/// How bad a case is, 0-1: what was done, whether it was meant and the head
/// coach's part, a repeat, a lie about it, the club's own report, and the
/// commissioner's own read of it.
fn bad(w: &World, c: u32, t: usize, acts: &[u32], rule: R) -> f64 {
    let of = |k: &u32| &w.infractions.acts[*k as usize];
    let mine = || acts.iter().map(of).filter(|a| a.rule == rule);
    let mut x: f64 = match rule {
        R::GameIntegrity => mine().map(grave).fold(0.0, f64::max),
        R::CapAndContracts => {
            let most = mine().map(|a| a.dollars).fold(0.0, f64::max);
            0.15 + 0.3 * (most / 10.0e6).min(1.0) + 0.25 * f64::from(mine().any(|a| a.willful))
        }
        // A college underclassman costs a fine, seldom more (proposed, not
        // confirmed: the league hasn't published one).
        R::NflTampering if mine().all(|a| a.what.first().is_some_and(|x| x == UNDERCLASSMAN)) => 0.05,
        // A man under contract is the policy's gravest: Miami in 2022.
        R::NflTampering => 0.3 + 0.3 * f64::from(mine().any(|a| a.what.first().is_some_and(|x| x == UNDER_CONTRACT))),
        _ => 0.25,
    };
    x += 0.1 * mine().count().saturating_sub(1).min(3) as f64;
    x += 0.2 * f64::from(before(w, c, t, rule, 365 * REPEAT_YEARS) > 0);
    x += 0.35 * f64::from(acts.iter().map(of).any(|a| a.rule == R::NflFalseAnswer));
    x -= 0.1 * f64::from(w.infractions.cases[c as usize].channel == Channel::Office);
    let u = key_uniform(seed(w, 0x10), c as u64);
    (0.7 * x + 0.3 * u).clamp(0.02, 1.0)
}

/// The picks a ruling costs, by round (this many drafts on).
fn picks(rule: R, bad: f64, pool: bool, again: bool) -> Vec<(u32, i32)> {
    match rule {
        // New Orleans, 2012: two second-rounders.
        R::GameIntegrity if pool => vec![(2, 0), (2, 1)],
        R::GameIntegrity | R::NflTampering => match bad {
            ..0.25 => vec![],
            ..0.33 => vec![(6, 0)],
            ..0.5 => vec![(5, 0)],
            ..0.65 => vec![(3, 0)],
            ..0.8 => vec![(1, 0)],
            _ => vec![(1, 0), (4, 1)],
        },
        R::CapAndContracts => match bad {
            ..0.22 => vec![],
            ..0.3 => vec![(7, 0)],
            ..0.5 => vec![(5, 0)],
            _ => vec![(3, 0)],
        },
        // The CBA's own: a second violation in a year.
        R::NflPracticeLimits if again => vec![(4, 0)],
        _ => vec![],
    }
}

/// The games the league's policy of the day takes for a bet: on NFL games a
/// year; on other sports at the club's building by how many times he has
/// been ruled on before.
pub(crate) fn bet_games(a: &Act, prior: usize, today: Date) -> u32 {
    let nfl = a.what.first().is_some_and(|x| x.contains("NFL"));
    let now = today >= Date::ymd(POLICY_2023.0, POLICY_2023.1, POLICY_2023.2);
    match (nfl, now, prior) {
        (true, ..) | (_, true, 2..) | (_, false, 1..) => SEASON_GAMES,
        (_, true, 0) => 2,
        _ => 6,
    }
}

/// The ruling on what was proven, each penalty landing where it is felt.
fn rule(w: &mut World, c: u32, acts: &[u32]) {
    let Org::Club(t) = w.infractions.cases[c as usize].at else { return };
    let today = w.today;
    let rule = policy(w, acts);
    let bad = bad(w, c, t, acts, rule);
    let mut v: Vec<Penalty> = Vec::new();
    if let (R::NflGambling, Some(id)) = (rule, bettor(w, c)) {
        let me = Party::Player(id);
        let prior = w
            .infractions
            .cases
            .iter()
            .filter(|x| x.ruled && x.rule(w) == Some(rule) && w.infractions.acts[x.acts[0] as usize].by == me)
            .count();
        let games = acts.iter().map(|&k| bet_games(&w.infractions.acts[k as usize], prior, today)).max().unwrap_or(0);
        if let Some(i) = w.person_at(id) {
            crate::world::people::league_ruled(w, i, games);
        }
        v.push(Penalty::Ineligible { player: id, games: games as u8, through: back_after(w, t, games as u8).add(-1) });
    } else {
        club(w, c, t, acts, rule, bad, &mut v);
    }
    {
        let x = &mut w.infractions.cases[c as usize];
        x.decided = Some(today);
        x.ruled = true;
        x.penalties = v;
    }
    let text = ruling(w, c);
    w.infractions.cases[c as usize].ruling = text;
    let s = case::steps_mut(w, c);
    s.stage = Stage::Decided;
    s.next = today;
    if rule == R::NflGambling {
        // The people system tells it, and the appeal is his own.
        return case::close_out(w, c);
    }
    news(w, c, t);
    let hard = severity(w, c);
    if w.infractions.cases[c as usize].yours && super::yours::plays(w, c) && hard > 0 {
        case::steps_mut(w, c).next = today.add(APPEAL_WINDOW + 1);
        super::club_seat::decided(w, c);
        super::heard::ruled(w, c);
        return;
    }
    super::club_seat::trust(w, c);
    let p = match hard {
        0 => 0.0,
        1 => APPEALS,
        _ => APPEALS_HARD,
    };
    if !w.infractions.cases[c as usize].yours && key_uniform(seed(w, 0x20), c as u64) < p {
        appealed(w, c);
    } else {
        case::close_out(w, c);
    }
    super::heard::ruled(w, c);
}

/// Dollars to the nearest five thousand, in the year's money.
fn dollars(w: &World, x: f64) -> f64 {
    ((x * money_then(w.year)) / 5_000.0).round() * 5_000.0
}

fn club(w: &mut World, c: u32, t: usize, acts: &[u32], rule: R, bad: f64, v: &mut Vec<Penalty>) {
    let again = before(w, c, t, rule, 365) > 0;
    let pool = acts.iter().any(|&k| w.infractions.acts[k as usize].what.first().is_some_and(|x| x == POOL));
    let lied = |w: &World, co: usize| {
        acts.iter().any(|&k| {
            let a = &w.infractions.acts[k as usize];
            a.rule == R::NflFalseAnswer && coach_of(w, a.by) == Some(co)
        })
    };
    for (round, on) in picks(rule, bad, pool, again) {
        let Some((year, round)) = held(w, t, next_draft(w) + on, round) else { continue };
        crate::world::pro::trades::forfeit_pick(w, t, year, round);
        v.push(Penalty::Pick { year, round });
    }
    // The club's fine, the head coach's and the general manager's, by the
    // policy's real sizes.
    let (club, head, gm) = match rule {
        R::InjuryReport => (20_000.0 + 100_000.0 * bad, if bad > 0.35 { 25_000.0 } else { 0.0 }, 0.0),
        R::NflPracticeLimits if again => (400_000.0, 200_000.0, 0.0),
        R::NflPracticeLimits if bad > 0.4 => (200_000.0, 100_000.0, 0.0),
        R::NflPracticeLimits => (100_000.0, 50_000.0, 0.0),
        _ => (100_000.0 + 900_000.0 * bad * bad, 25_000.0 + 475_000.0 * bad * bad, 25_000.0 + 125_000.0 * bad * bad),
    };
    let fine = dollars(w, club);
    v.push(Penalty::Fine { dollars: fine, who: None });
    pay(w, t, fine);
    // The head coach, for what he did or knew. The books are the front
    // office's: no coach has answered for a cap case he only heard of.
    let knew = acts.iter().any(|&k| {
        let a = &w.infractions.acts[k as usize];
        case::head_part(w, a) && (rule != R::CapAndContracts || coach_of(w, a.by) == a.head)
    });
    if knew && let Some(co) = acts.iter().find_map(|&k| w.infractions.acts[k as usize].head) {
        let you = crate::world::folk::persona::makeup::your_coach(w) == Some(co);
        let him = if you { Party::You } else { Party::Coach(co) };
        let fine = dollars(w, head);
        if fine > 0.0 {
            v.push(Penalty::Fine { dollars: fine, who: Some(him) });
        }
        // His games: only the pool that paid for injuries, a repeat of the
        // worst of it or a lie has cost a head coach a week.
        let games = match () {
            _ if pool => (6.0 + 11.0 * ((bad - 0.6) / 0.3).clamp(0.0, 1.0)).round() as u8,
            _ if lied(w, co) => 2 + (6.0 * bad).round() as u8,
            _ if rule == R::GameIntegrity && bad > 0.8 => 4,
            _ => 0,
        };
        if games > 0
            && let Some(Employer::Nfl(at)) = w.coaches[co].job.map(|j| j.employer)
        {
            let until = back_after(w, at, games);
            w.infractions.held.coaches.push(Out { coach: co, from: w.today, until, games, case: c });
            v.push(Penalty::CoachOut { coach: him, games, until });
        }
        if rule != R::InjuryReport {
            let lost = STANDING.0 + (STANDING.1 - STANDING.0) * bad;
            crate::world::staff::nudge_standing(w, co, -lost);
            v.push(Penalty::Standing { coach: him, points: lost });
        }
    }
    // The general manager who did it, while he still has the job.
    let since = w.clubs.get(t).map_or(i32::MAX, |x| x.office.gm.since);
    let his = |a: &Act| matches!(a.by, Party::Gm(_)) && since <= a.year;
    if gm > 0.0 && acts.iter().any(|&k| his(&w.infractions.acts[k as usize])) {
        v.push(Penalty::Fine { dollars: dollars(w, gm), who: Some(Party::Gm(t)) });
        if let Some(x) = w.clubs.get_mut(t) {
            x.office.owner.trust = (x.office.owner.trust - GM_TRUST * bad).max(0.0);
        }
    }
    if rule == R::NflPracticeLimits {
        // A week of the next offseason program the club still has ahead.
        let (y, m, d) = w.today.parts();
        let season = if (m, d) < (5, 20) { y } else { y + 1 };
        if super::your_org(w) == Some(Org::Club(t)) {
            w.training.lost.push((Block::Otas, season, OTA_WEEK));
        }
        v.push(Penalty::Practices { block: Block::Otas, season, lost: OTA_WEEK });
    }
}

/// The club's money.
fn pay(w: &mut World, t: usize, dollars: f64) {
    if let Some(x) = w.finance.nfl.get_mut(t) {
        x.now.l[crate::world::finance::nfl::BUSINESS] += dollars as f32;
    }
}

/// The next draft not yet held.
pub fn next_draft(w: &World) -> i32 {
    let (y, m, _) = w.today.parts();
    if m < 4 { y } else { y + 1 }
}

/// The pick a club gives up when the league asks for one in a round: that
/// round if it still holds a pick there, else the same round a draft on,
/// else the next round down.
fn held(w: &World, t: usize, year: i32, round: u32) -> Option<(i32, u32)> {
    let has = |y: i32, r: u32| {
        crate::world::franchise::active_teams_in(w, y).iter().any(|&o| w.market.picks.owner_of(y, r, o) == t)
    };
    let last = crate::world::franchise::draft_rounds(year);
    (round..=last).flat_map(|r| [(year, r), (year + 1, r)]).find(|&(y, r)| has(y, r))
}

/// The day a man out `games` of a club's games is back.
fn back_after(w: &World, t: usize, games: u8) -> Date {
    if games == 0 {
        return w.today;
    }
    let left: Vec<Date> =
        crate::world::folk::facts::team_games(w, Team::Nfl(t)).iter().map(|g| g.0).filter(|&d| d >= w.today).collect();
    let n = games as usize;
    if let Some(&d) = left.get(n - 1) {
        return d.add(1);
    }
    // The rest from the next season's first weekend.
    let (y, m, _) = w.today.parts();
    let y = if m >= 9 { y + 1 } else { y };
    Date::ymd(y, 9, 8).add(7 * (n - left.len()) as i32)
}

/// How hard a ruling is to a club: 0 nothing the commissioner could cut, 1 a
/// late pick, 2 a pick in the first three rounds or the head coach's games.
pub(crate) fn severity(w: &World, c: u32) -> u8 {
    let of = |p: &Penalty| match p {
        Penalty::Pick { round, .. } => 1 + u8::from(*round <= 3),
        Penalty::CoachOut { .. } => 2,
        _ => 0,
    };
    w.infractions.cases[c as usize].penalties.iter().map(of).max().unwrap_or(0)
}

// --- The appeal ----------------------------------------------------------------------------

/// The club appeals to the commissioner.
pub(super) fn appealed(w: &mut World, c: u32) {
    let today = w.today;
    let hearing = today.add(hearing_days(key_uniform(seed(w, 0x21), c as u64)));
    let s = case::steps_mut(w, c);
    s.appeal = Some(Appeal { filed: today, hearing, cut: None });
    s.next = hearing;
}

/// The chance the commissioner moves: more the thinner its proof.
pub(crate) fn moves(w: &World, c: u32) -> f64 {
    let acts = &w.infractions.cases[c as usize].acts;
    let sure = acts.iter().map(|&k| case::sure(w, k)).sum::<f64>() / acts.len().max(1) as f64;
    COMMISSIONER_CUTS + COMMISSIONER_DOUBTS * (1.0 - sure.min(1.0))
}

/// The commissioner hears it: he upholds his ruling, or eases it.
fn hear(w: &mut World, c: u32) {
    let cut = key_uniform(seed(w, 0x22), c as u64) < moves(w, c);
    if let Some(a) = case::steps_mut(w, c).appeal.as_mut() {
        a.cut = Some(cut);
    }
    let what = if cut { ease(w, c) } else { Vec::new() };
    let words = if what.is_empty() {
        "The commissioner upheld it on appeal.".to_string()
    } else {
        format!("On appeal the commissioner eased it: {}.", list(&what))
    };
    let x = &mut w.infractions.cases[c as usize];
    x.ruling = format!("{} {words}", x.ruling);
    case::close_out(w, c);
    super::heard::appeal(w, c, &words);
}

/// What the commissioner eases: the first pick a round later, a coach's
/// games still ahead halved, the club's fine cut. Each in a few words.
fn ease(w: &mut World, c: u32) -> Vec<String> {
    let Org::Club(t) = w.infractions.cases[c as usize].at else { return Vec::new() };
    let today = w.today;
    let mut out: Vec<String> = Vec::new();
    let mut pens = std::mem::take(&mut w.infractions.cases[c as usize].penalties);
    if let Some(Penalty::Pick { year, round }) = pens.iter_mut().find(|p| matches!(p, Penalty::Pick { .. }))
        && *year >= next_draft(w)
        && let Some((y, r)) = held(w, t, *year, *round + 1)
        && crate::world::pro::trades::restore_pick(w, t, *year, *round)
    {
        crate::world::pro::trades::forfeit_pick(w, t, y, r);
        out.push(format!("a {y} {} pick in place of its {}", round_words(r), round_words(*round)));
        (*year, *round) = (y, r);
    }
    let mut held = std::mem::take(&mut w.infractions.held);
    for x in held.coaches.iter_mut().filter(|x| x.case == c && x.until > today) {
        let games = x.games.div_ceil(2);
        let until = back_after(w, t, games).min(x.until);
        for p in &mut pens {
            if let Penalty::CoachOut { games: g, until: u, .. } = p
                && *u == x.until
            {
                (*g, *u) = (games, until);
            }
        }
        (x.games, x.until) = (games, until);
        out.push(format!("{} out {}", w.coaches[x.coach].name, counted(games as u32, "game")));
    }
    w.infractions.held = held;
    if let Some(Penalty::Fine { dollars, .. }) = pens.iter_mut().find(|p| matches!(p, Penalty::Fine { who: None, .. }))
    {
        let less = ((*dollars * FINE_STANDS) / 5_000.0).round() * 5_000.0;
        pay(w, t, less - *dollars);
        *dollars = less;
        out.push(format!("the fine down to {}", crate::world::front_office::dollars(less)));
    }
    w.infractions.cases[c as usize].penalties = pens;
    out
}

// --- Personal conduct ------------------------------------------------------------------------

/// The league suspended a player under the personal conduct policy
/// (`people`): kept as an act and its ruled case.
pub(crate) fn conduct(w: &mut World, i: usize, what: &str, opened: Date, games: u32) {
    let id = w.people[i].player.id;
    let Some(t) = w.people[i].pro.as_ref().and_then(|c| c.team) else { return };
    let today = w.today;
    if !book::rule(R::PersonalConduct).in_force(today) {
        return;
    }
    let from = if opened == Date::default() { today } else { opened };
    let mut a = Act::new(w, R::PersonalConduct, Org::Club(t), Party::Player(id));
    a.date = Some(from);
    a.year = from.year();
    a.what.push(what.to_string());
    // The arrest was public: nobody carries it, so no knowers are drawn.
    let k = w.infractions.acts.push(a);
    let mut c = super::Case::new(w, Forum::Rules(Body::League), Org::Club(t), Channel::Law);
    c.opened = Some(from);
    c.how = "a police case brought it out".into();
    c.yours = super::your_org(w) == Some(Org::Club(t));
    c.ruling = format!("{} suspended for {}.", w.people[i].name, counted(games, "game"));
    let through = back_after(w, t, games.min(60) as u8).add(-1);
    let pens = vec![Penalty::Ineligible { player: id, games: games.min(60) as u8, through }];
    let c = c.ruled(w, pens);
    super::open(w, c, &[k]);
}

// --- Words and news ------------------------------------------------------------------------

pub fn round_words(r: u32) -> &'static str {
    ["first-round", "second-round", "third-round", "fourth-round", "fifth-round", "sixth-round", "seventh-round"]
        .get(r.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("late-round")
}

/// The ruling in plain words: each penalty in a few.
fn ruling(w: &World, c: u32) -> String {
    let v = words(w, &w.infractions.cases[c as usize]);
    let v = if v.is_empty() { vec!["a warning".to_string()] } else { v };
    format!("{}.", crate::text::upper_first(&list(&v)))
}

/// A ruling's penalties, each in a few words.
pub fn words(w: &World, x: &super::Case) -> Vec<String> {
    let coach = |p: Party| coach_of(w, p).map_or("a coach".to_string(), |k| w.coaches[k].name.clone());
    let mut v = Vec::new();
    for p in &x.penalties {
        v.push(match *p {
            Penalty::Pick { year, round } => format!("a {year} {} pick forfeited", round_words(round)),
            Penalty::Fine { dollars, who } => {
                let d = crate::world::front_office::dollars(dollars);
                match who {
                    None => format!("the club fined {d}"),
                    Some(Party::Gm(_)) => format!("the general manager fined {d}"),
                    Some(p) => format!("{} fined {d}", coach(p)),
                }
            }
            Penalty::CoachOut { coach: p, games, .. } if games >= SEASON_GAMES as u8 => {
                format!("{} suspended for a season", coach(p))
            }
            Penalty::CoachOut { coach: p, games, .. } => {
                format!("{} suspended for {}", coach(p), counted(games as u32, "game"))
            }
            Penalty::Practices { season, .. } => format!("a week of {season} offseason practices taken away"),
            Penalty::Ineligible { player, games, .. } => {
                let name = w.person_at(player).map_or("a player".to_string(), |i| w.people[i].name.clone());
                format!("{name} suspended for {}", counted(games as u32, "game"))
            }
            _ => continue,
        });
    }
    v
}

/// A ruling is news across the league: a pick or a coach's games louder than
/// a fine.
fn news(w: &mut World, c: u32, t: usize) {
    let x = &w.infractions.cases[c as usize];
    let Some(&k) = x.acts.first() else { return };
    let what = crate::text::lower(book::rule(w.infractions.acts[k as usize].rule).name);
    let text =
        format!("The league rules on the {} for {what}: {} It came out when {}.", w.nfl[t].name, x.ruling, x.how);
    let loud = if severity(w, c) == 2 { Loudness::Medium } else { Loudness::Small };
    w.calendar.post(Event::new(w.today, Level::Nfl, Kind::News, loud, text).team(t));
}
