//! Colleges below the FBS that drop football after 2026.
//!
//! Two things end a program. A small private college runs out of students
//! and money and closes, and its team goes with it; or a school that stays
//! open stops paying for football. Every program is read for both (`risk`),
//! from what its own school looks like: its students and how they have
//! moved, what the school puts into its teams against others its size, its
//! results, and its league. In July some boards put football on their table
//! (`table`), and when the regular season ends they answer (`decide`): most
//! play on, and some schools stop where nobody had said a word. The odds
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
use super::{Read, closed_league, least, members, next_home};
use crate::calendar::{Event, Kind, Level, Loudness};
use crate::numbers::num;
use crate::rng::clamp;
use crate::same::Same;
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
/// what its own case makes of it. With the closings below, a career's
/// first years see the real 5.5 stops a season (`realign_check`,
/// `AFM_READS=1`), and later ones more as the students get fewer.
fn cut_rate(d: Division) -> f64 {
    match d {
        Division::FBS => 0.0,
        Division::FCS => 0.0008,
        Division::D2 => 0.0063,
        Division::NAIA => 0.0049,
        Division::D3 => 0.0026,
        Division::JUCO => 0.0240,
    }
}

/// The yearly chance a private college of 1,000 students closes, and how
/// fast it falls with size: the best fit to the 17 private colleges with
/// four-year teams that closed in 2016-2025, 400 to 2,000 students each
/// (`small_college_moves.json`).
pub const CLOSE: f64 = 0.0096;
pub const CLOSE_SIZE: f64 = 2.0;
/// How fast it falls with how the college picks its students (`choosy`: a
/// selective one has money and more who want in than places), and how much
/// losses in students add past the smaller size.
pub const CLOSE_BAR: f64 = 4.0;
pub const CLOSE_FALL: f64 = 1.0;
/// The parts of a cut: its size against its level's middle school, its
/// students' fall, its results, the crowd at its games against its level's
/// middle one (the FCS schools that stopped, from La Salle to Hofstra, had
/// stadiums half the size of the level's), the miles past its level's
/// reach, what its school pays for its teams against others its size, a
/// year alone and a league short of members.
pub const CUT_SIZE: f64 = 0.4;
pub const CUT_FALL: f64 = 1.5;
pub const CUT_FORM: f64 = 3.0;
pub const CUT_CROWD: f64 = 1.2;
pub const CUT_FAR: f64 = 0.8;
pub const CUT_COST: f64 = 0.35;
pub const CUT_ALONE: f64 = 1.8;
pub const CUT_SHORT: f64 = 1.5;
/// A school of the Ivy League, the NESCAC or Mississippi's community college
/// league: none of the 32 dropped football in 2005-2026, the league plays it
/// together.
pub const CUT_TIED: f64 = 0.1;
/// A program in its first four seasons: its school has just paid for it.
pub const CUT_NEW: f64 = 0.4;

/// How a board comes to it. In July it asks what football costs the school,
/// at `ASKS` times the yearly chance its own case reads (about 27 boards a
/// year below the FBS), and answers when the season is over: about one in
/// eight ends it. `UNSAID` of the stops come where nobody had said a word.
pub const ASKS: f64 = 5.0;
pub const ASKS_MOST: f64 = 0.6;
pub const UNSAID: f64 = 0.4;

/// The chance a board puts football on its table in a summer, by the yearly
/// chance the program stops.
pub fn asks(total: f64) -> f64 {
    (ASKS * total).min(ASKS_MOST)
}

/// How much likelier than its yearly chance a stop is this December: at a
/// board that had it on its table (with the chance that it did), and at one
/// that hadn't. Over both it is the yearly chance again.
fn answer(asked: Option<f64>) -> f64 {
    asked.map_or(UNSAID, |q| (1.0 - UNSAID * (1.0 - q)) / q.max(1e-6))
}

/// The board's own reason when nothing about the school stands out.
const THE_MONEY: &str = "the money is wanted for the rest of the school";

/// What a program's own case reads, with its reasons.
#[derive(Clone, Debug, Default)]
pub struct Risk {
    /// The yearly chance the school closes, and that it only drops football.
    pub closes: f64,
    pub cuts: f64,
    /// Why the school itself would close (None at a public one).
    pub school: Option<String>,
    /// What speaks against its football, with its weight in the chance,
    /// the biggest first.
    pub why: Vec<(f64, String)>,
}

impl Risk {
    pub fn total(&self) -> f64 {
        self.closes + self.cuts
    }

    /// Its two biggest reasons, the school's own first when a closing is
    /// the likelier end.
    pub fn reasons(&self) -> Vec<String> {
        let school = self.school.iter().filter(|_| self.closes > self.cuts).cloned();
        school.chain(self.why.iter().map(|x| x.1.clone())).take(2).collect()
    }
}

/// What the read needs of the whole level: what its schools put into their
/// teams by size (the straight line through both on a log scale: where it
/// starts and how steep it is), and the middle of the crowds.
pub(crate) struct Levels {
    cost: [(f64, f64); data::DIVISION_COUNT],
    crowd: [f64; data::DIVISION_COUNT],
}

/// The people at an ordinary home game: the school's own part of the
/// game's gates (`finance::college`, `crowd`).
fn crowd(p: &Program) -> f64 {
    p.crowd_seats() as f64 * (0.27 + 0.62 * p.fans + 0.12 * p.recent)
}

/// What a school puts into its teams this year out of its own money (0 when
/// its books aren't open).
fn cost(w: &World, p: usize) -> f64 {
    w.finance.college.get(p).map_or(0.0, |d| (d.budget.l[college::SUPPORT] as f64).max(0.0))
}

fn students(p: &Program) -> f64 {
    p.enrollment.max(150) as f64
}

impl Levels {
    pub(crate) fn new(w: &World, season: i32) -> Self {
        let mut lv = Levels { cost: [(0.0, 0.0); data::DIVISION_COUNT], crowd: [0.0; data::DIVISION_COUNT] };
        for d in super::LEVELS {
            let play = |p: &&Program| p.division == d && p.plays(season);
            let mut crowds: Vec<f64> = w.programs.iter().filter(play).map(crowd).filter(|&x| x > 0.0).collect();
            crowds.sort_by(f64::same_cmp);
            lv.crowd[d as usize] = crowds.get(crowds.len() / 2).copied().unwrap_or(0.0);
            // In the order of the programs, so the sums are the same each run.
            let pays: Vec<(f64, f64)> = w
                .programs
                .iter()
                .filter(play)
                .map(|p| (students(p).same_ln(), cost(w, p.id)))
                .filter(|x| x.1 > 0.0)
                .map(|x| (x.0, x.1.same_ln()))
                .collect();
            let n = pays.len().max(1) as f64;
            let (mx, my) = pays.iter().fold((0.0, 0.0), |a, x| (a.0 + x.0 / n, a.1 + x.1 / n));
            let (over, under) =
                pays.iter().fold((0.0, 0.0), |a, x| (a.0 + (x.0 - mx) * (x.1 - my), a.1 + (x.0 - mx).same_powi(2)));
            let steep = if under > 0.0 { over / under } else { 0.0 };
            lv.cost[d as usize] = (my - steep * mx, steep);
        }
        lv
    }

    /// What a school pays for its teams against the others of its level and
    /// size (1 the usual).
    fn heavy(&self, w: &World, p: usize) -> f64 {
        let prog = &w.programs[p];
        let (at, steep) = self.cost[prog.division as usize];
        let mine = cost(w, p);
        if mine > 0.0 && at != 0.0 { mine / (at + steep * students(prog).same_ln()).same_exp() } else { 1.0 }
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
/// school that isn't read: the FBS, a federal academy, one in its build
/// year, one that has said its last season already.
pub(crate) fn risk(w: &World, read: &Read, lv: &Levels, p: usize, season: i32) -> Option<Risk> {
    let prog = &w.programs[p];
    let d = prog.division;
    if d == Division::FBS || super::federal(prog) || !prog.fields_games(season) || !prog.plays(season + 1) {
        return None;
    }
    let mut out = Risk::default();
    let students = students(prog);
    let then = w.lower.students.get(p).copied().unwrap_or(prog.enrollment).max(150) as f64;
    let fall = (then / students).same_ln().max(0.0);
    // Every count to the nearest ten.
    let number = |n: f64| num((n / 10.0).round() as i64 * 10);
    let fell = (fall > 0.08).then(|| {
        format!("its students have fallen from {} to {} since {}", number(then), number(students), w.lower.since)
    });

    // The school itself.
    if !public(prog) {
        let small = (CLOSE_SIZE * (1000f64.same_ln() - students.same_ln())).same_exp().min(5.0);
        out.closes = CLOSE * small * (CLOSE_FALL * fall).same_exp() * (-CLOSE_BAR * super::choosy(prog)).same_exp();
        out.school = Some(match &fell {
            Some(f) => f.clone(),
            None if students < 1500.0 => format!("it has only {} students", number(students)),
            None => format!("its {} students no longer pay for what it owes", number(students)),
        });
    }

    // Football alone.
    let mut parts: Vec<(f64, String)> = Vec::new();
    let small = clamp((CUT_SIZE * (super::levels::middle(d) - students.same_ln())).same_exp(), 0.5, 2.5);
    parts.push((small, format!("it is a small school for its level, with {} students", number(students))));
    if let Some(f) = fell {
        parts.push(((CUT_FALL * fall).same_exp().min(3.0), f));
    }
    let form = read.form(p);
    let recent: Vec<_> = prog.seasons.iter().rev().filter(|s| s.wins + s.losses > 0).take(3).collect();
    let (won, lost) = recent.iter().fold((0, 0), |a, s| (a.0 + s.wins, a.1 + s.losses));
    let losing = (CUT_FORM * (0.5 - form)).same_exp();
    parts.push((losing, format!("it has won {won} of its last {} games", won + lost)));
    let (mid, mine) = (lv.crowd[d as usize], crowd(prog));
    if mid > 0.0 && mine > 0.0 {
        let few = clamp((mid / mine).same_powf(CUT_CROWD), 0.3, 2.5);
        parts.push((few, format!("only {} people come to an ordinary home game", number(mine))));
    }
    // Its league next season, with the moves already announced.
    let (at, conf) = next_home(w, p);
    let alone = conf.contains("Independent");
    if alone {
        parts.push((CUT_ALONE, "it has no league and a schedule to fill every year".to_string()));
    } else if !closed_league(conf) {
        let n = members(w, at, conf, season + 1).len();
        if n < least(at) {
            parts.push((CUT_SHORT, format!("the {conf} is down to {n} members")));
        }
        if let (_, Some(f)) = worth(w, read, p, season + 1)
            && f.far > 0.3
        {
            parts.push((
                (CUT_FAR * f.far).same_exp(),
                format!("its league mates are {} miles away on average", number(f.miles)),
            ));
        }
    }
    let heavy = clamp(lv.heavy(w, p).same_powf(CUT_COST), 0.5, 2.0);
    parts.push((heavy, "the school pays more for its teams than others its size".to_string()));
    // A winner with a name at its level has friends on the board.
    let name = 1.3 - 0.8 * clamp(prog.prestige_rel, 0.0, 1.0);
    let new = if running(prog, season) <= 4 { CUT_NEW } else { 1.0 };
    let tied = if matches!(prog.conference.as_str(), "Ivy" | "NESCAC" | "MACCC") { CUT_TIED } else { 1.0 };
    out.cuts = (cut_rate(d) * name * new * tied * parts.iter().map(|x| x.0).product::<f64>()).min(0.25);
    out.why = parts.into_iter().filter(|x| x.0 > 1.15).map(|(x, text)| (out.cuts * x.same_ln(), text)).collect();
    out.why.sort_by(|a, b| b.0.same_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    Some(out)
}

/// The boards that put football on their table this summer. Your own
/// school's says so to you.
pub(crate) fn table(w: &mut World, read: &Read, year: i32) {
    let lv = Levels::new(w, year);
    let mut asked: Vec<(usize, f64)> = Vec::new();
    let mut yours: Option<(usize, Vec<String>)> = None;
    for p in 0..w.programs.len() {
        let Some(r) = risk(w, read, &lv, p, year) else { continue };
        let chance = asks(r.total());
        if draw(w, 0x2ED2, p as u64, year) >= chance {
            continue;
        }
        asked.push((p, chance));
        if super::at_yours(w, p) {
            let why = r.reasons();
            yours = Some((p, if why.is_empty() { vec![THE_MONEY.to_string()] } else { why }));
        }
    }
    w.lower.table = asked;
    if let Some((p, why)) = yours {
        super::tell_you_asked(w, p, &why);
    }
}

/// The boards that meet once the regular season is over: which schools
/// stop after it. They are dark from next season; `farewell` says so the
/// same day.
pub(crate) fn decide(w: &mut World, season: i32) {
    let read = Read::new(w);
    let lv = Levels::new(w, season);
    let mut stops: Vec<Stop> = Vec::new();
    let table = std::mem::take(&mut w.lower.table);
    let mut kept: Option<(usize, Vec<String>)> = None;
    for p in 0..w.programs.len() {
        let Some(r) = risk(w, &read, &lv, p, season) else { continue };
        let asked = table.iter().find(|x| x.0 == p).map(|x| x.1);
        if draw(w, 0x2ED0, p as u64, season) >= 1.0 - (-r.total() * answer(asked)).same_exp() {
            if asked.is_some() && super::at_yours(w, p) {
                kept = Some((p, r.reasons()));
            }
            continue;
        }
        let closes = draw(w, 0x2ED1, p as u64, season) * r.total() < r.closes;
        let prog = &w.programs[p];
        // A closing is about the school, a cut about its football.
        let mut why: Vec<String> =
            if closes { r.school.into_iter().collect() } else { r.why.into_iter().take(2).map(|x| x.1).collect() };
        if why.is_empty() {
            why.push(THE_MONEY.to_string());
        }
        stops.push(Stop {
            program: p,
            division: prog.division,
            conference: prog.conference.clone(),
            last: season,
            closes,
            why,
        });
    }
    for s in stops {
        w.programs[s.program].dark.push((s.last + 1, i32::MAX));
        // A move it had announced is off.
        w.realign.retain(|r| r.0 != s.program);
        w.lower.level.retain(|r| r.0 != s.program);
        w.finance.move_up.retain(|&p| p != s.program);
        w.lower.stops.push(s);
    }
    if let Some((p, why)) = kept {
        super::tell_you_kept(w, p, &why);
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
                crate::text::list(&s.why)
            ),
            Some(s) => format!(
                "{name} drops football after this season: {}. Its players are free to transfer.",
                crate::text::list(&s.why)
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
