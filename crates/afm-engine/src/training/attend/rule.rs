//! What a head coach's rule on lifts does. The team rules said they covered
//! lifts ("being on time"), but a break came from a flat weekly roll on his
//! makeup and never from the record of who was there, so a skipped lift
//! could not be punished, and neither the rule nor an answer moved who
//! showed up.
//!
//! - **What counts**: a lift he skipped with no excuse (`Went::skipped`) in
//!   a week his team may require. A summer or an offseason he may choose to
//!   come to never does.
//! - **Who hears of it** (`due`): the strength staff has the roll and deals
//!   with the odd one itself. A strict rule brings the head coach a man's
//!   second in about a month, a firm one his third, a lenient one his
//!   fourth, and one sooner (never his first) for a man he answered in the
//!   last two months.
//!   The lifts he has answered for don't come up again.
//! - **What it changes** (`pull`): how strict the rule is against his
//!   level's typical program, and his coach's last answer, move the lifts he
//!   skips as far as he listens, by the rules for class (`classes::heed`)
//!   and at the same sizes. More lifts made is more strength (`attend`).
//!
//! Every team's men follow the same rule: yours your book, every other
//! team's its head coach's (`rules::ai_book`). Every size is Claude's,
//! proposed, not confirmed.

#[cfg(test)]
mod tests;

use super::super::rules::Tier;
use crate::calendar::Date;
use crate::world::classes::heed::{self, Told};
use crate::world::coach::Employer;
use crate::world::folk::rules::{self, RuleKind};
use crate::world::folk::{self, Team, claims};
use crate::world::{Person, Stage, World};
use std::collections::BTreeMap;

/// How many weeks the record goes back, this one with them.
const WEEKS: usize = 5;
/// Skipped lifts in the last four weeks before the head coach hears of him,
/// by the rule's strictness.
const HEARS: [u32; 4] = [0, 4, 3, 2];
/// One sooner for this long after an answer, but never the odd one
/// (`ODD`): without that a strict coach sat the same few men again and
/// again, about nine games a year on a college team.
const WATCHED: i32 = 60;
const ODD: u32 = 2;

/// What is usual at each level (high school, college, the pros), over every
/// man on a team: how strict its rule on lifts is, his trust in his head
/// coach and his closeness to him (`lift_check world`).
pub const TYPICAL: [(f64, f64, f64); 3] = [(1.65, 0.61, 0.0), (2.45, 0.58, 0.13), (2.95, 0.62, 0.09)];

/// One man's skipped lifts, this week's first, and the last answer he got.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Skips {
    pub weeks: [u8; WEEKS],
    /// Those he hasn't answered for.
    pub open: [u8; WEEKS],
    pub told: Option<Told>,
    /// The day he last answered for them.
    pub answered: Option<Date>,
    /// How many times in a row he has, each within a year of the last.
    pub answers: u8,
}

impl Skips {
    /// Skipped in the four weeks before this one.
    pub fn lately(&self) -> u32 {
        self.weeks[1..].iter().map(|&x| u32::from(x)).sum()
    }
}

/// Every team's men with a skipped lift or an answer on record.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Roll {
    /// The week `Skips::weeks` starts with.
    pub monday: Date,
    pub men: BTreeMap<u32, Skips>,
}

impl Roll {
    pub fn is_empty(&self) -> bool {
        self.men.is_empty()
    }

    /// A new week starts: the old ones move back and the oldest goes.
    pub(crate) fn turn(&mut self, d: Date) {
        let gone = self.monday.days_to(d).div_euclid(7).clamp(0, WEEKS as i32) as usize;
        self.monday = d;
        if gone == 0 {
            return;
        }
        for x in self.men.values_mut() {
            for w in [&mut x.weeks, &mut x.open] {
                w.copy_within(..WEEKS - gone, gone);
                w[..gone].fill(0);
            }
        }
        self.men.retain(|_, x| x.weeks != [0; WEEKS] || x.told.is_some_and(|t| t.on.days_to(d) < heed::YEAR));
    }

    /// The lifts he will skip in the week that just began.
    pub(crate) fn add(&mut self, id: u32, lifts: u8) {
        if lifts > 0 {
            let x = self.men.entry(id).or_default();
            x.weeks[0] = lifts;
            x.open[0] = lifts;
        }
    }
}

fn typical(tier: Tier) -> (f64, f64, f64) {
    TYPICAL[match tier {
        Tier::High => 0,
        Tier::College => 1,
        Tier::Pro => 2,
    }]
}

/// The team that has him at its lifts.
fn team(p: &Person) -> Option<(Team, Tier)> {
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => Some((Team::High(p.hs), Tier::High)),
        Stage::College => p.college.map(|c| (Team::College(c), Tier::College)),
        Stage::Pro => p.pro.as_ref().and_then(|c| c.team).map(|t| (Team::Nfl(t), Tier::Pro)),
        _ => None,
    }
}

/// Every program's rule on lifts and its head coach, read once for a pass.
pub struct Firm {
    college: Vec<(u8, Option<usize>)>,
    high: Vec<(u8, Option<usize>)>,
    nfl: Vec<(u8, Option<usize>)>,
}

impl Firm {
    pub fn all(w: &World) -> Firm {
        use rayon::prelude::*;
        let of = |t: Team| {
            let (b, coach) = rules::book_of(w, t);
            (b.strict(RuleKind::Lifts), coach)
        };
        Firm {
            college: (0..w.programs.len()).map(|c| of(Team::College(c))).collect(),
            high: (0..w.high_schools.len()).into_par_iter().map(|c| of(Team::High(c))).collect(),
            nfl: (0..w.clubs.len()).map(|c| of(Team::Nfl(c))).collect(),
        }
    }

    pub fn at(&self, t: Team) -> Option<(u8, Option<usize>)> {
        match t {
            Team::College(c) => self.college.get(c),
            Team::High(c) => self.high.get(c),
            Team::Nfl(c) => self.nfl.get(c),
            Team::Other(_) => None,
        }
        .copied()
    }
}

/// How he listens to a coach about lifts, himself and with the bond.
pub fn listens(w: &World, p: &Person, coach: Option<usize>, tier: Tier) -> (f64, f64) {
    let (_, trust, close) = typical(tier);
    heed::listens_as(w, p, coach, (trust, close))
}

/// What his coaches do to how often he skips a lift in the week from `d`,
/// on a log scale: 0 for a usual man under a typical rule.
pub fn pull(w: &World, firm: &Firm, p: &Person, d: Date) -> f64 {
    team(p).and_then(|(t, tier)| Some((t, tier, firm.at(t)?))).map_or(0.0, |(t, tier, f)| led(w, p, t, tier, f, d))
}

/// `pull` for one of your men, without reading every program.
pub fn pull_one(w: &World, p: &Person, d: Date) -> f64 {
    let Some((t, tier)) = team(p) else { return 0.0 };
    let (b, coach) = rules::book_of(w, t);
    led(w, p, t, tier, (b.strict(RuleKind::Lifts), coach), d)
}

fn led(w: &World, p: &Person, t: Team, tier: Tier, (strict, coach): (u8, Option<usize>), d: Date) -> f64 {
    let ear = listens(w, p, coach, tier);
    let said = last(w, p, t).map_or(0.0, |x| {
        let to = if coach == Some(x.by as usize) { ear.1 } else { listens(w, p, Some(x.by as usize), tier).1 };
        heed::after(p, to, &x, d)
    });
    heed::rule(ear, strict, typical(tier).0) + said
}

/// The last answer he got, while it still comes from his own team's staff.
fn last(w: &World, p: &Person, t: Team) -> Option<Told> {
    let x = w.training.skips.men.get(&p.player.id)?.told?;
    let at = w.coaches.get(x.by as usize)?.job?.employer;
    let his = match t {
        Team::College(c) => Employer::College(c),
        Team::High(c) => Employer::HighSchool(c),
        Team::Nfl(c) => Employer::Nfl(c),
        Team::Other(c) => Employer::Other(c),
    };
    (at == his).then_some(x)
}

/// How many times he has answered for skipped lifts to his team's staff of
/// today in the last year.
pub(crate) fn answers(w: &World, id: u32) -> u8 {
    let Some(x) = w.training.skips.men.get(&id) else { return 0 };
    let fresh = x.answered.is_some_and(|a| a.days_to(w.today) < heed::YEAR);
    let p = folk::person(w, id).map(|i| &w.people[i]);
    let his = p.is_some_and(|p| team(p).is_some_and(|(t, _)| last(w, p, t).is_some()));
    if fresh && his { x.answers } else { 0 }
}

/// Whether what he skipped reaches his head coach on Monday `d`: he skipped
/// one last week, and with the others he hasn't answered for it is as many
/// as the rule takes.
pub fn due(x: &Skips, strict: u8, d: Date) -> bool {
    let need = HEARS[usize::from(strict.min(3))];
    let watched = x.told.is_some_and(|t| t.on.days_to(d) < WATCHED);
    let open: u32 = x.open[1..].iter().map(|&n| u32::from(n)).sum();
    strict > 0 && x.open[1] > 0 && open >= (need - u32::from(watched)).max(ODD)
}

/// The men whose skipped lifts reach their head coach on Monday `d`, in the
/// order of their ids: his place in the people list, his team and how strict
/// its rule is.
pub(crate) fn reported(w: &World, d: Date) -> Vec<(usize, Team, u8)> {
    if w.training.skips.monday != d {
        return Vec::new();
    }
    let firm: std::cell::OnceCell<Firm> = std::cell::OnceCell::new();
    w.training
        .skips
        .men
        .iter()
        .filter(|(_, x)| due(x, 3, d))
        .filter_map(|(&id, x)| {
            let i = folk::person(w, id)?;
            let t = claims::team_of(w, i)?;
            let (strict, _) = firm.get_or_init(|| Firm::all(w)).at(t)?;
            due(x, strict, d).then_some((i, t, strict))
        })
        .collect()
}

/// He is told off or punished for skipping lifts by coach `by`: `hard` as
/// `rules::Response::severity` counts it. What he skipped until today is
/// answered.
pub(crate) fn told(w: &mut World, id: u32, hard: u8, by: usize) {
    let d = w.today;
    let Some(i) = folk::person(w, id) else { return };
    let p = &w.people[i];
    let Some((t, tier)) = team(p) else { return };
    let new = heed::answered(p, listens(w, p, Some(by), tier).1, last(w, p, t), hard, by, d);
    let roll = &w.training.skips;
    // This week's still to come. Your staff's roll has them day by day;
    // other teams answer on a Monday, with the whole week ahead.
    let mut mine = w.training.lifts_skipped(id, roll.monday.add(6));
    mine.retain(|x| *x >= roll.monday);
    let to_come = if mine.is_empty() && roll.monday == d {
        roll.men.get(&id).map_or(0, |x| x.open[0])
    } else {
        mine.iter().filter(|x| **x > d).count() as u8
    };
    let x = w.training.skips.men.entry(id).or_default();
    x.open = [0; WEEKS];
    x.open[0] = to_come;
    let again = x.answered.is_some_and(|a| a.days_to(d) < heed::YEAR);
    x.answers = if again { x.answers.saturating_add(1) } else { 1 };
    x.answered = Some(d);
    if new.is_some() {
        x.told = new;
    }
}

/// What a break of the rule looks like: the day of his last skipped lift and
/// how many it makes, from your staff's roll ("skipped Tuesday's lift with
/// no excuse, his third in four weeks").
pub fn words(w: &World, id: u32, d: Date) -> Option<String> {
    let v = w.training.lifts_skipped(id, d);
    let day = v.last()?.weekday().name();
    Some(match v.len() {
        1 => format!("skipped {day}'s lift with no excuse"),
        n => format!("skipped {day}'s lift with no excuse, his {} in four weeks", nth(n)),
    })
}

fn nth(n: usize) -> String {
    const NTH: [&str; 7] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh"];
    NTH.get(n.wrapping_sub(1)).map_or_else(|| format!("{n}th"), |x| x.to_string())
}

/// Skipped lifts a man over the last four weeks on team `t` and across its
/// level, for the Rules tab. None before there is a record.
pub fn a_man(w: &World, t: Team) -> Option<(u32, f64, f64)> {
    let level = |x: Team| match x {
        Team::College(c) => w.programs.get(c).map(|p| 10 + p.division as usize),
        x => Some(x.level() as usize),
    };
    let at = level(t);
    let (mut own, mut all) = ([0u32; 2], [0u32; 2]);
    for p in &w.people {
        let Some((his, _)) = team(p).filter(|x| level(x.0) == at) else { continue };
        let n = w.training.skips.men.get(&p.player.id).map_or(0, Skips::lately);
        for x in [Some(&mut all), (his == t).then_some(&mut own)].into_iter().flatten() {
            x[0] += n;
            x[1] += 1;
        }
    }
    let per = |x: [u32; 2]| f64::from(x[0]) / f64::from(x[1].max(1));
    (all[0] > 0 && own[1] > 0).then(|| (own[0], per(own), per(all)))
}

/// Whether he skipped a lift he hasn't answered for, this week up to today
/// or in the four weeks before.
pub fn unanswered(w: &World, id: u32) -> bool {
    let roll = &w.training.skips;
    let Some(x) = roll.men.get(&id) else { return false };
    let now = |d: &Date| *d >= roll.monday && x.answered.is_none_or(|a| *d > a);
    x.open[1..].iter().any(|&n| n > 0) || w.training.lifts_skipped(id, w.today).iter().any(now)
}
