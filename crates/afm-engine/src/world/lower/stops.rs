//! Colleges below the FBS that drop football after 2026.
//!
//! Two things end a program. A small private college runs out of students
//! and money and closes, and its team goes with it; or a school that stays
//! open stops paying for football. Once a year, when the regular season
//! ends, every program is read for both (`risk`), from what its own school
//! looks like: its students and how they have moved, what the school puts
//! into its teams for each of them, its results, and its league. The odds
//! follow the real ones (2005-2026: 5.9 programs a year stopped below the
//! FBS, about half of the recent ones because the whole school closed;
//! `data/real-world/small_college_moves.json`).
//!
//! The day a school says so, its commitments and signees are free, its
//! players can transfer and play at once (`recruiting`, `Why::ProgramDropped`),
//! its later games are off, and its staff is let go when the football year
//! turns. A school that stays open can bring football back
//! (`new_teams::college`); one that closed can't.

use super::leagues::worth;
use super::{Read, closed_league, least, members};
use crate::calendar::{Event, Kind, Level, Loudness};
use crate::rng::clamp;
use crate::world::World;
use crate::world::data::{self, Division};
use crate::world::finance::{college, draw};
use crate::world::program::Program;

/// A program that stopped: its last season and why.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Stop {
    pub program: usize,
    /// Its level and league in its last season.
    pub division: Division,
    pub conference: String,
    pub last: i32,
    /// The whole school closes: football never comes back.
    pub closes: bool,
    /// Why, the biggest reason first, each a plain sentence's end ("its
    /// students have fallen from 1,240 to 930 since 2026").
    pub why: Vec<String>,
}

/// The yearly chance a middle school of each level drops football, before
/// what its own case makes of it.
fn cut_rate(d: Division) -> f64 {
    match d {
        Division::FBS => 0.0,
        Division::FCS => 0.0020,
        Division::D2 => 0.0045,
        Division::NAIA => 0.0038,
        Division::D3 => 0.0020,
        Division::JUCO => 0.0095,
    }
}

/// The yearly chance a private college of 1,000 students closes.
pub const CLOSE: f64 = 0.013;
/// How fast that falls with its size and with how it picks its students
/// (`choosy`: a selective college has money and more who want in than
/// places), and how much losses in students add.
pub const CLOSE_SIZE: f64 = 2.5;
pub const CLOSE_BAR: f64 = 4.0;
pub const CLOSE_FALL: f64 = 3.0;
/// The parts of a cut: its size against its level's middle school, its
/// students' fall, its results, the miles past its level's reach, what its
/// school pays for each student against its level, a year alone and a
/// league short of members.
pub const CUT_SIZE: f64 = 0.4;
pub const CUT_FALL: f64 = 2.5;
pub const CUT_FORM: f64 = 3.0;
pub const CUT_FAR: f64 = 0.8;
pub const CUT_COST: f64 = 0.7;
pub const CUT_ALONE: f64 = 1.8;
pub const CUT_SHORT: f64 = 1.5;
/// A program in its first four seasons: its school has just paid for it.
pub const CUT_NEW: f64 = 0.4;

/// What a program's own case reads, with its reasons.
#[derive(Clone, Debug, Default)]
pub struct Risk {
    /// The yearly chance the school closes, and that it only drops football.
    pub closes: f64,
    pub cuts: f64,
    /// Its reasons with their weight in the chance, the biggest first.
    pub why: Vec<(f64, String)>,
}

impl Risk {
    pub fn total(&self) -> f64 {
        self.closes + self.cuts
    }
}

/// What the read needs of the whole level: the middle of what a school
/// puts into its teams for each student.
pub(crate) struct Levels {
    cost: [f64; crate::world::data::DIVISION_COUNT],
}

/// What a school puts into its teams for each student this year (0 when
/// its books aren't open).
fn cost(w: &World, p: usize) -> f64 {
    let n = w.programs[p].enrollment.max(200) as f64;
    w.finance.college.get(p).map_or(0.0, |d| (d.budget.l[college::SUPPORT] as f64).max(0.0) / n)
}

impl Levels {
    pub(crate) fn new(w: &World, season: i32) -> Self {
        let mut cost_of = [0.0; crate::world::data::DIVISION_COUNT];
        for d in super::LEVELS {
            let mut v: Vec<f64> = (0..w.programs.len())
                .filter(|&p| w.programs[p].division == d && w.programs[p].plays(season))
                .map(|p| cost(w, p))
                .filter(|&c| c > 0.0)
                .collect();
            v.sort_by(f64::total_cmp);
            cost_of[d as usize] = v.get(v.len() / 2).copied().unwrap_or(0.0);
        }
        Levels { cost: cost_of }
    }
}

/// The junior colleges that aren't public.
const PRIVATE_JUNIOR: [&str; 2] = ["Community Christian (MI)", "Louisburg"];

/// A school the state or its district pays for: it doesn't close.
pub(crate) fn public(p: &Program) -> bool {
    match p.division {
        Division::JUCO => !PRIVATE_JUNIOR.contains(&p.real_name.as_str()),
        _ => data::state_college(&p.real_name),
    }
}

/// Seasons it has played football without a break, to `season`.
fn running(p: &Program, season: i32) -> i32 {
    (0..60).take_while(|k| p.plays(season - k)).count() as i32
}

/// How likely a program is to stop after this season, and why. None at a
/// school that isn't read: the FBS, one in its build year, one that has
/// said its last season already.
pub(crate) fn risk(w: &World, read: &Read, lv: &Levels, p: usize, season: i32) -> Option<Risk> {
    let prog = &w.programs[p];
    let d = prog.division;
    if d == Division::FBS || !prog.fields_games(season) || !prog.plays(season + 1) {
        return None;
    }
    let mut out = Risk::default();
    let students = prog.enrollment.max(150) as f64;
    let then = w.lower.students.get(p).copied().unwrap_or(prog.enrollment).max(150) as f64;
    let fall = (then / students).ln().max(0.0);
    let number = |n: f64| {
        let n = (n / 10.0).round() as u32 * 10;
        if n >= 1000 { format!("{},{:03}", n / 1000, n % 1000) } else { n.to_string() }
    };
    let fell = (fall > 0.08).then(|| {
        format!("its students have fallen from {} to {} since {}", number(then), number(students), w.lower.since)
    });

    // The school itself.
    if !public(prog) {
        let small = (CLOSE_SIZE * (1000f64.ln() - students.ln())).exp().min(5.0);
        out.closes = CLOSE * small * (CLOSE_FALL * fall).exp() * (-CLOSE_BAR * super::choosy(prog)).exp();
        let why = match &fell {
            Some(f) => f.clone(),
            None if students < 1500.0 => format!("it has only {} students", number(students)),
            None => format!("its {} students no longer pay for what it owes", number(students)),
        };
        out.why.push((out.closes, why));
    }

    // Football alone.
    let mut parts: Vec<(f64, String)> = Vec::new();
    let small = clamp((CUT_SIZE * (super::levels::middle(d) - students.ln())).exp(), 0.5, 2.5);
    parts.push((small, format!("it is a small school for its level, with {} students", number(students))));
    if let Some(f) = fell {
        parts.push(((CUT_FALL * fall).exp().min(3.0), f));
    }
    let form = read.form(p);
    let recent: Vec<_> = prog.seasons.iter().rev().filter(|s| s.wins + s.losses > 0).take(3).collect();
    let (won, lost) = recent.iter().fold((0, 0), |a, s| (a.0 + s.wins, a.1 + s.losses));
    let losing = (CUT_FORM * (0.5 - form)).exp();
    parts.push((losing, format!("it has won {won} of its last {} games", won + lost)));
    let alone = prog.conference.contains("Independent");
    if alone {
        parts.push((CUT_ALONE, "it has no league and a schedule to fill every year".to_string()));
    } else if !closed_league(&prog.conference) {
        let n = members(w, d, &prog.conference, season).len();
        if n < least(d) {
            parts.push((CUT_SHORT, format!("the {} is down to {n} members", prog.conference)));
        }
        if let (_, Some(f)) = worth(w, read, p, season)
            && f.far > 0.3
        {
            let miles = ((f.miles / 10.0).round() * 10.0) as i64;
            parts.push(((CUT_FAR * f.far).exp(), format!("its league mates are {miles} miles away on average")));
        }
    }
    let typical = lv.cost[d as usize];
    let mine = cost(w, p);
    if typical > 0.0 && mine > 0.0 {
        let heavy = clamp((mine / typical).powf(CUT_COST), 0.5, 3.0);
        parts.push((heavy, "the school pays more for its teams than others its size".to_string()));
    }
    // A winner with a name at its level has friends on the board.
    let name = 1.3 - 0.8 * clamp(prog.prestige_rel, 0.0, 1.0);
    let new = if running(prog, season) <= 4 { CUT_NEW } else { 1.0 };
    out.cuts = (cut_rate(d) * name * new * parts.iter().map(|x| x.0).product::<f64>()).min(0.25);
    for (x, text) in parts {
        if x > 1.15 && !out.why.iter().any(|y| y.1 == text) {
            out.why.push((out.cuts * x.ln(), text));
        }
    }
    out.why.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    Some(out)
}

/// The boards that meet once the regular season is over: which schools
/// stop after it. They are dark from next season; `farewell` says so the
/// same day.
pub(crate) fn decide(w: &mut World, season: i32) {
    let read = Read::new(w);
    let lv = Levels::new(w, season);
    let mut stops: Vec<Stop> = Vec::new();
    for p in 0..w.programs.len() {
        let Some(r) = risk(w, &read, &lv, p, season) else { continue };
        if draw(w, 0x2ED0, p as u64, season) >= 1.0 - (-r.total()).exp() {
            continue;
        }
        let closes = draw(w, 0x2ED1, p as u64, season) * r.total() < r.closes;
        let prog = &w.programs[p];
        // A closing is about the school; a cut is about its football too.
        let school = |t: &str| t.contains("students");
        let mut why: Vec<String> = r.why.iter().filter(|x| !closes || school(&x.1)).map(|x| x.1.clone()).collect();
        why.dedup();
        why.truncate(if closes { 1 } else { 2 });
        if why.is_empty() {
            why.push("the school no longer wants to pay for it".to_string());
        }
        stops.push(Stop { program: p, division: prog.division, conference: prog.conference.clone(), last: season, closes, why });
    }
    for s in stops {
        w.programs[s.program].dark.push((s.last + 1, i32::MAX));
        // A move it had announced is off.
        w.realign.retain(|r| r.0 != s.program);
        w.lower.level.retain(|r| r.0 != s.program);
        w.finance.move_up.retain(|&p| p != s.program);
        w.lower.stops.push(s);
    }
}

/// The word on every program that plays its last season, on the day its
/// school says so (the real ones to 2026, the world's own after): the news
/// with its reasons, and everyone who was only on the way is free.
pub(crate) fn farewell(w: &mut World) {
    let season = w.year;
    let today = w.today;
    for p in 0..w.programs.len() {
        let prog = &w.programs[p];
        if !prog.plays(season) || prog.plays(season + 1) || prog.roster.is_empty() && prog.head_coach.is_none() {
            continue;
        }
        let name = prog.real_name.clone();
        let fbs = prog.division == Division::FBS;
        let stop = w.lower.stop(p).filter(|s| s.last == season).cloned();
        // Nobody knows yet whether it comes back (UAB did, two years later).
        let text = match &stop {
            Some(s) if s.closes => format!(
                "{name} closes after this school year, and its football team with it: {}. Its players are free to transfer.",
                super::leagues::and_list(&s.why)
            ),
            Some(s) => format!(
                "{name} drops football after this season: {}. Its players are free to transfer.",
                super::leagues::and_list(&s.why)
            ),
            None => format!("{name} drops football after this season. Its players are free to transfer."),
        };
        let loud = if fbs { Loudness::Big } else { Loudness::Medium };
        w.programs[p].story.push((season, text.clone()));
        w.calendar.post(Event::new(today, Level::College, Kind::RuleChange, loud, text).program(p));
        crate::world::recruiting::release_class(w, p);
        let off: Vec<i32> = crate::world::deals::call_off(w, p, season).into_iter().map(|x| x.0).collect();
        super::tell_you_off(w, p, &off);
        super::tell_you_stop(w, p, stop.as_ref());
    }
}
