//! Who takes summer classes, and why. Until 2026-12-31 only two kinds of men
//! ever went: the ones short for the fall (`grades::summer`) and, on your
//! team, the ones who gave you their word (`training::word`). Nobody else had
//! a decision to make, so on every team in the country nobody took a class to
//! graduate on time, to join the summer workouts or to get ahead.
//!
//! Now every college man has one, on the first Monday of each session, and it
//! is his own situation that makes it (`Case`, `Case::chance`):
//!
//! - **His degree** (`Case::classes`): 120 hours in four years are 30 a year,
//!   and football players carry 12 in the fall and 15 in the spring
//!   (`grades`), so a man falls a class behind each year, more with every
//!   class he fails, and catches up in summer or not at all.
//! - **The summer workouts** (`Case::must`): since 2014 a Division I player
//!   on scholarship may only join the required summer work while he is in
//!   summer school, unless he has 30 hours after his first year, half his
//!   degree after his second, three quarters after his third, and a 2.2 GPA;
//!   a signee and a transfer in his first year have to be in class whatever
//!   their record, and a school that pays signs them up itself (its bridge
//!   program); and a walk-on only has to be eligible (NCAA Division I
//!   Manual 2021-22, Bylaws 13.11.3.10 and 17.1.7.2.1.5.2).
//! - **Who pays** (`Case::pays`): the school for a scholarship man in the FBS;
//!   below it many programs have no summer aid, so there it goes by what the
//!   program puts into its academics; a walk-on and everybody at a school
//!   without athletic aid pay themselves, as far as the family can.
//!   Scholarships took summer enrollment from 34% to 54% (a trial at UC San
//!   Diego, 2022), which is `PAID`.
//! - **Himself**: how he works, how he does in school, how well his school
//!   advises him, and what is going on at home.
//!
//! A man short for the fall takes what he needs (`grades::summer`) and makes
//! no choice here. A cadet's summers are military training.
//!
//! Real numbers: 31% of 5,603 Division I athletes planned summer courses in
//! 2026, all sports; 29% in men's sports, where half the answers were football
//! players': 29% of first-years and sophomores, 36% of juniors, 23% of seniors
//! and later (NCAA SNAP study, April 2026: plans, not enrollments, and a 10%
//! response). About a fifth of all four-year students take a class in their
//! first summer. The sizes are Claude's, proposed, not confirmed.

use std::collections::HashMap;

use rayon::prelude::*;

use super::{Going, SKIPS, STOPPED, USUAL, WEEK, chance, heed, makeup};
use crate::calendar::Date;
use crate::player::Trait;
use crate::same::Same;
use crate::world::data::Division;
use crate::world::grades::{self, SESSIONS, TermKind};
use crate::world::ncaa::{self, Aid};
use crate::world::program::Program;
use crate::world::season::key_uniform;
use crate::world::{Person, Stage, World, eligibility};

/// Hours a year that finish a 120-hour degree in four.
const YEAR_HOURS: i32 = 30;
/// The first summer required workouts asked for summer school or a record.
const WORKOUTS_FROM: i32 = 2014;
/// The GPA that, with his hours, gets a man into them without a class.
const WORKOUTS_GPA: f64 = 2.2;

/// What sends a usual man with nothing to catch up on and his own bill to
/// pay, in log odds.
const BASE: f64 = -2.4;
/// The school pays.
const PAID: f64 = 0.82;
/// Each unit of his family's money when it pays.
const MONEY: f64 = 1.5;
/// A typical football family's money.
const TYPICAL_MONEY: f64 = 0.45;
/// The first class he is behind on his degree; each further one adds less.
const BEHIND: f64 = 0.7;
/// He can't join the summer workouts without a class.
const MUST: f64 = 1.0;
/// A new man whose school pays: its summer bridge program signs him up.
const BRIDGE: f64 = 2.0;
/// A standard deviation of his work habits, and of his grades.
const WORKS: f64 = 0.3;
const SCHOOL: f64 = 0.25;
/// His school's academic support, from none to all of it.
const ADVICE: f64 = 0.8;
/// What a week's worth of trouble at home (`hours::homes`) takes.
const HOME: f64 = 4.0;

/// Why he is in summer school, the reason that weighed the most.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Why {
    /// His word to his head coach.
    #[default]
    Word,
    /// New on campus: he has to be in class to join the summer workouts.
    New,
    /// Short of the hours or the GPA that let him join them without.
    Workouts,
    /// Behind a four-year degree.
    Degree,
    /// Nothing to catch up on.
    Ahead,
}

impl Why {
    /// In words, after "He is in summer school".
    pub fn words(self) -> &'static str {
        match self {
            Why::Word => "he gave you his word",
            Why::New => "a new man has to be in class to join the summer workouts",
            Why::Workouts => "without 30 hours a year and a 2.2 GPA he has to be in class to join the summer workouts",
            Why::Degree => "to catch up to a four-year degree",
            Why::Ahead => "to get ahead in school",
        }
    }
}

/// One man's reasons to take summer classes, or not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Case {
    /// Classes he is behind a four-year degree.
    pub classes: u8,
    /// He can't join the summer workouts without one.
    pub must: Option<Why>,
    /// How far the school pays, 0-1.
    pub pays: f64,
    /// His family's money, 0-1.
    pub money: f64,
    /// His work habits and his level in school, in standard deviations.
    pub works: f64,
    pub school: f64,
    /// His school's academic support, 0-1.
    pub support: f64,
    /// Trouble at home, 0 or less (`hours::homes`).
    pub home: f64,
}

impl Case {
    fn of(p: &Person, prog: &Program, season: i32, support: f64, home: f64) -> Case {
        let summer = season + 1;
        let athletic = prog.division != Division::D3 && ncaa::aid(prog, season) == Aid::Athletic;
        let pays = match prog.division {
            _ if p.walk_on || !athletic => 0.0,
            Division::FBS => 1.0,
            _ => crate::world::capital::rooms::academic(prog),
        };
        // His terms on the record; a signee, or a man who came in January,
        // has no full year behind him.
        let t = p.cal.term.unwrap_or_default();
        let years = if p.cal.term.is_some() {
            (eligibility::school_year(p, season) - i32::from(t.first) + 1).max(0)
        } else {
            0
        };
        let ask = YEAR_HOURS * years.min(4);
        let short = if p.cal.graduated { 0 } else { (ask - i32::from(t.total)).max(0) };
        let one = matches!(prog.division, Division::FBS | Division::FCS);
        let must = if !one || summer < WORKOUTS_FROM || p.cal.graduated {
            None
        } else if eligibility::years_on_team(p, summer) == 0 {
            Some(Why::New)
        } else {
            // A fourth-year man only has to be down for the rest of his
            // degree in the fall; a walk-on only has to be eligible.
            let under = short > 0 || f64::from(t.cum) < WORKOUTS_GPA;
            (athletic && !p.walk_on && (1..=3).contains(&years) && under).then_some(Why::Workouts)
        };
        let per = &p.player.personality;
        Case {
            classes: (short as u8).div_ceil(grades::HOURS),
            must,
            pays,
            money: p.bg.money,
            works: (per.work_ethic - 10.0) / 3.5 * 0.7 + 0.3 * (per.traits.get(Trait::Professionalism) - 10.0) / 3.5,
            school: (p.bg.gpa - 3.0) / 0.5,
            support,
            home,
        }
    }

    /// The log odds he takes a class this summer.
    fn odds(&self) -> f64 {
        BASE + PAID * self.pays
            + MONEY * (self.money - TYPICAL_MONEY) * (1.0 - self.pays)
            + self.behind()
            + self.rule()
            + WORKS * self.works
            + SCHOOL * self.school
            + ADVICE * (self.support - 0.5)
            + HOME * self.home
    }

    fn rule(&self) -> f64 {
        match self.must {
            None => 0.0,
            Some(Why::New) => MUST + BRIDGE * self.pays,
            Some(_) => MUST,
        }
    }

    fn behind(&self) -> f64 {
        BEHIND * f64::from(1 + self.classes).same_log2()
    }

    /// The chance he takes a class this summer.
    pub fn chance(&self) -> f64 {
        1.0 / (1.0 + (-self.odds()).same_exp())
    }

    /// What weighed the most.
    pub fn why(&self) -> Why {
        match self.must {
            Some(w) if w == Why::New || MUST >= self.behind() => w,
            _ if self.classes > 0 => Why::Degree,
            _ => Why::Ahead,
        }
    }

    /// The sessions he signs up for, a bit each: a class in both when he is
    /// that far behind or new on campus (the usual bridge summer is six
    /// hours), else in the one that suits him.
    fn sessions(&self, u: f64) -> u8 {
        let both = (1 << SESSIONS) - 1;
        match self.must {
            Some(Why::New) => both,
            _ if self.classes >= SESSIONS => both,
            _ => 1 << ((u * f64::from(SESSIONS)) as u8).min(SESSIONS - 1),
        }
    }
}

/// Whether summer school is something he decides on: not a man who needs it
/// for the fall or to win games back, one his university suspended, or a
/// cadet.
fn free(p: &Person, prog: &Program, season: i32) -> bool {
    ncaa::aid(prog, season) != Aid::Academy && !barred(p) && grades::makes_up(p, prog.division, season).is_none()
}

/// His university suspended him: he can't enroll.
pub(crate) fn barred(p: &Person) -> bool {
    p.cal.term.is_some_and(|t| t.short & grades::SHORT_SUSPENDED != 0)
}

/// What he makes of summer school this year, on his own: the sessions he
/// wants, and why.
fn wants(p: &Person, prog: &Program, season: i32, support: f64, home: f64, seed: u64) -> Option<(u8, Why)> {
    if !free(p, prog, season) {
        return None;
    }
    let (case, id) = (Case::of(p, prog, season, support, home), u64::from(p.player.id));
    (key_uniform(seed ^ (0x5C_4001 << 8), id) < case.chance())
        .then(|| (case.sessions(key_uniform(seed ^ (0x5C_4002 << 8), id)), case.why()))
}

/// Monday in session `k` of summer school. On a session's first day each man
/// signs up or doesn't: on his own (`wants`), or because he gave his head
/// coach his word (`training::word`). One who did goes to class or skips it
/// as in any term, on the same record. A man who only has to make up hours
/// or his GPA takes his classes as before (`grades::summer`) and keeps no
/// record.
pub(super) fn monday(w: &mut World, monday: Date, k: u8, homes: &HashMap<u32, f64>) {
    let season = monday.year() - 1;
    let opens = monday == grades::session(monday.year(), k).0;
    let seed = grades::term_seed(w, season, TermKind::Summer);
    let week = (monday.0 as u64 & 0xFFFF) << 8;
    let sup = grades::supports(w);
    let firm = heed::Firm::all(w);
    let mut sworn = crate::training::word::summer_men(w, monday);
    sworn.sort_unstable();
    let world: &World = w;
    let one = |(i, p): (usize, &Person)| -> Option<(usize, Going)> {
        let (Stage::College, Some(c)) = (p.stage, p.college) else { return None };
        let word = sworn.binary_search(&i).is_ok();
        let last = p.cal.going.filter(|g| i32::from(g.season) == season && g.kind == TermKind::Summer);
        if last.is_some_and(|g| g.monday == monday) {
            return None;
        }
        let home = homes.get(&p.player.id).copied().unwrap_or(0.0);
        let support = grades::support_for(&sup, c, p);
        let own = opens.then(|| wants(p, &world.programs[c], season, support, home, seed)).flatten();
        let own = own.filter(|x| x.0 & (1 << k) != 0);
        // Nobody he promised, nothing he wants and no session behind him.
        if !word && own.is_none() && last.is_none() {
            return None;
        }
        let mut g = last.unwrap_or(Going {
            season: season as i16,
            kind: TermKind::Summer,
            told: p.cal.going.and_then(|g| g.told).map(|t| heed::Told { days: 0, missed: 0, ..t }),
            ..Going::default()
        });
        if let Some((_, why)) = own {
            (g.sessions, g.why) = (g.sessions | 1 << k, why);
        } else if word && opens && crate::training::word::signs_up(world, i, monday) {
            (g.sessions, g.why) = (g.sessions | 1 << k, Why::Word);
        }
        let before = if g.monday.days_to(monday) == 7 { g.class[0] } else { 0 };
        (g.monday, g.class, g.hall) = (monday, [0, before], [0, 0]);
        if g.sessions & (1 << k) != 0 {
            let id = u64::from(p.player.id);
            g.pull = heed::pull(world, &firm, p, monday).0 as f32;
            let mut ch = chance(p, USUAL * makeup(p), home, false, f64::from(g.pull), seed);
            if grades::lost_under(p, f64::from(g.pull), support, false, seed) {
                ch.now = STOPPED;
            }
            for day in 0..WEEK {
                if key_uniform(seed ^ week << 16 ^ u64::from(day) ^ SKIPS, id) < ch.now {
                    g.class[0] |= 1 << day;
                }
            }
            let missed = g.class[0].count_ones() as u8;
            g.days = g.days.saturating_add(WEEK);
            g.missed = g.missed.saturating_add(missed);
            g.over += (f64::from(missed) - f64::from(WEEK) * ch.usual) as f32;
        }
        Some((i, g))
    };
    let new: Vec<(usize, Going)> = world.people.par_iter().enumerate().filter_map(one).collect();
    for (i, g) in new {
        w.people[i].cal.going = Some(g);
    }
}
