//! Schools that change level after 2026.
//!
//! - Up to the FBS (`to_fbs`): a league outside the power four asks the FCS
//!   school its members read best by the FBS's own read
//!   (`finance::realign::case`), and the school says yes if it can. From
//!   2005 to 2026 one a year moved up, two of them in 2026.
//! - Up below it (`climb`): a big school that wins at its level asks a
//!   league above (Division II's movers to the FCS had about 8,000 students
//!   where the level's middle school has 3,400, and most of them won).
//! - A league short of members calls one up that is ready (`call_up`).
//! - Down or across (`step_down`): a small school that loses finds a level
//!   it can pay for.
//!
//! A move costs its first seasons: the new level keeps a school out of its
//! playoffs until its transition ends (`wait`).

use super::leagues::{self, go, place};
use super::{Fit, Read, closed_league, fit, key, least, members, moving, next_home, takes};
use crate::numbers::num;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::data::{self, Division};
use crate::world::finance::{college, draw, realign};
use crate::world::program::{Program, division_scale};

/// The seasons a school plays without the postseason after a move to a
/// level (`season` its first there), the first and the last:
/// - the FBS: the season it announces the move in, its last in the FCS,
///   and until 2025 its first one up there too. Since June 2026 a school
///   that comes up can play in a bowl at once (the NCAA's Division I
///   Cabinet, 24 June 2026: North Dakota State and Sacramento State);
/// - the FCS: three from January 2025 on, four from Division III (the NCAA
///   cut a year off each then, also for the schools inside one: Stonehill
///   came up in 2022 and finished in 2024, St. Thomas in 2021);
/// - Division II: two (its three-year process starts a year before the move:
///   Roosevelt played 2024 and 2025 up there and became a full member in
///   2026); Division III: three;
/// - the NAIA and the junior colleges: none.
pub fn wait(from: Division, to: Division, season: i32) -> Option<(i32, i32)> {
    let years = match to {
        Division::FBS => return Some((season - 1, season - (season > data::HISTORY_LAST) as i32)),
        Division::FCS if from == Division::FBS => 0,
        Division::FCS if from == Division::D3 => 4 + (season < 2021) as i32,
        Division::FCS => 3 + (season < 2022) as i32,
        Division::D2 => 2,
        Division::D3 => 3,
        Division::NAIA | Division::JUCO => 0,
    };
    (years > 0).then_some((season, season + years - 1))
}

/// The real move whose transition was its first two seasons up there: it
/// played a full FBS schedule in its first year.
const AT_ONCE: [&str; 1] = ["James Madison"];

/// The transition a real move leaves a school in, read at the start of a
/// season: its own move this year, or its last FCS season before the FBS.
pub(crate) fn real_wait(p: &Program, season: i32) -> Option<(i32, i32)> {
    let at = |y: i32| if p.plays(y) { p.real_status(y).map(|s| s.0) } else { None };
    let (was, now, next) = (at(season - 1), at(season)?, at(season + 1));
    let at_once = AT_ONCE.contains(&p.real_name.as_str());
    if now == Division::FCS && next == Some(Division::FBS) && !at_once && season < data::HISTORY_LAST {
        return wait(now, Division::FBS, season + 1);
    }
    let was = was.filter(|&w| w != now)?;
    if now == Division::FBS {
        return at_once.then_some((season, season + 1));
    }
    wait(was, now, season)
}

/// A file from before the transitions were kept: a school still inside a
/// real move's gets its last seasons back.
pub(crate) fn waiting_after_load(w: &mut World) {
    let year = w.year;
    for p in w.programs.iter_mut().filter(|p| p.waiting.is_none()) {
        let running = |s: i32| real_wait(p, s).filter(|x| x.1 >= year);
        p.waiting = (year - 4..=year.min(data::HISTORY_LAST + 1)).rev().find_map(running);
    }
}

/// A school that said so this summer is out of this season's postseason
/// already: the season on reads it now (`CollegeSeason::banned`).
pub(crate) fn close_now(w: &mut World, p: usize) {
    let out = |w: &World, y: i32| w.programs[p].in_transition(y);
    let Some(y) = w.college.as_ref().map(|cs| cs.year).filter(|&y| out(w, y)) else { return };
    if let Some(b) = w.college.as_mut().filter(|cs| cs.year == y).and_then(|cs| cs.banned.get_mut(p)) {
        *b = true;
    }
}

/// Moves the schools had already announced when the data was gathered
/// (December 2026): the first season, the level and the league.
const ANNOUNCED: [(&str, i32, Division, &str); 5] = [
    ("Valdosta State", 2027, Division::D2, "Independent"),
    ("Vermont State Castleton", 2027, Division::D3, "MASCAC"),
    ("Andrew", 2027, Division::NAIA, "Appalachian"),
    ("Faulkner", 2027, Division::NAIA, "Appalachian"),
    ("Texas Wesleyan", 2028, Division::D2, "LSC"),
];

/// Whether a school has a real move ahead of it past next season.
pub(super) fn promised(name: &str, year: i32) -> bool {
    ANNOUNCED.iter().any(|x| x.0 == name && x.1 > year + 1)
}

/// The real moves already announced for next season, on the summer's day.
pub(crate) fn announced(w: &mut World, year: i32) {
    for (name, season, d, conf) in ANNOUNCED {
        if season != year + 1 {
            continue;
        }
        let Some(p) = w.programs.iter().position(|p| p.real_name == name) else { continue };
        let there = {
            let (at, now) = next_home(w, p);
            at == d && now == conf
        };
        if w.programs[p].fields_games(year + 1) && !moving(w, p) && !there {
            go(w, p, d, conf, String::new());
        }
    }
}

/// The chance an FBS league outside the power four asks an FCS school in a
/// summer: it lost a member this summer or last, it is under a dozen, and
/// otherwise.
pub const STEP_LOST: f64 = 0.8;
pub const STEP_SHORT: f64 = 0.5;
pub const STEP_IDLE: f64 = 0.2;
/// Twelve: two halves of six and a title game, what a league builds back to
/// (CUSA from five schools in 2022 to twelve in 2025).
const STEP_FULL: usize = 12;
/// The members' read an FCS school needs (`realign::case`, 1 an average
/// member of the league).
pub const STEP_BAR: f64 = 0.55;
/// The seats it needs: the smallest stadiums among the schools that came
/// up held about 10,000 (Jacksonville State 24,000, Kennesaw State 10,200).
pub const STEP_SEATS: u32 = 10_000;
/// What the NCAA charges a school for the FBS since October 2023.
pub const STEP_FEE: f64 = 5.0e6;
/// The chance it says yes: the fee, 20 more scholarships and two seasons
/// without a postseason.
pub const STEP_YES: f64 = 0.7;

/// Whether an FCS school could go up at all: its stadium, a league that
/// gives scholarships, and two seasons of games behind it (Charlotte
/// played its first two, 2013 and 2014, before Conference USA).
pub(crate) fn could_step(p: &Program, year: i32) -> bool {
    p.division == Division::FCS
        && (year - 2..year).all(|y| p.fields_games(y))
        && p.stadium >= STEP_SEATS
        && !matches!(p.conference.as_str(), "Ivy" | "PFL" | "SWAC" | "MEAC" | "Patriot")
        && !p.in_transition(year + 1)
}

/// The FBS leagues that are not in need (those under eight already look to
/// the FCS, `realign::realign`) and take the next school up.
pub(crate) fn to_fbs(w: &mut World, year: i32) {
    let next = year + 1;
    let mut leagues: Vec<(usize, String)> = w
        .finance
        .deals
        .iter()
        .map(|d| (realign::roster(w, &d.conference, year).len(), d.conference.clone()))
        .filter(|(n, c)| (8..realign::OTHER_MOST).contains(n) && !realign::power(c, year))
        .collect();
    leagues.sort();
    for (n, c) in leagues {
        let chance = match realign::lost_one(w, &c, year) {
            true => STEP_LOST,
            false if n < STEP_FULL => STEP_SHORT,
            false => STEP_IDLE,
        };
        if draw(w, 0x2EC0, key(Division::FBS, &c), year) >= chance {
            continue;
        }
        let mut best: Option<(f64, usize)> = None;
        for p in 0..w.programs.len() {
            let prog = &w.programs[p];
            if !could_step(prog, year) || !prog.fields_games(next) || moving(w, p) {
                continue;
            }
            let Some(x) = realign::case(w, p, &c, year) else { continue };
            if x.read >= STEP_BAR && best.is_none_or(|b| x.read > b.0) {
                best = Some((x.read, p));
            }
        }
        let Some((_, p)) = best else { continue };
        if draw(w, 0x2EC1, p as u64, year) < STEP_YES {
            college::announce(w, p, &c, true);
        }
    }
}

/// The climbs below the FBS: from, to and the chance in a year of a school
/// of its level's middle size and results.
const UP: [(Division, Division, f64); 6] = [
    (Division::D2, Division::FCS, 0.0030),
    (Division::D3, Division::FCS, 0.0001),
    (Division::NAIA, Division::D2, 0.0050),
    (Division::D3, Division::D2, 0.0016),
    (Division::JUCO, Division::D2, 0.04),
    (Division::JUCO, Division::NAIA, 0.04),
];
/// How the chance grows with a school's size against its level's middle
/// one, and with its results: Division II's movers to the FCS were 2.3
/// times the middle size, and won 60% of their games.
pub const UP_SIZE: f64 = 1.4;
pub const UP_FORM: f64 = 2.5;
/// How fast a college's chance to change level falls for each grade point
/// it asks past its level's ordinary one (`leaves`).
pub const STAYS: f64 = 4.0;
/// The fewest students a school goes up with.
fn floor(to: Division) -> u32 {
    match to {
        Division::FCS => 2_000,
        Division::D2 => 900,
        _ => 400,
    }
}

/// Steps down and across: from, to and the yearly chance.
const DOWN: [(Division, Division, f64); 6] = [
    (Division::FCS, Division::D2, 0.0005),
    (Division::FCS, Division::D3, 0.0004),
    (Division::D2, Division::NAIA, 0.0005),
    (Division::D2, Division::D3, 0.0007),
    (Division::NAIA, Division::D3, 0.0044),
    (Division::D3, Division::NAIA, 0.0014),
];
pub const DOWN_SIZE: f64 = 1.1;
pub const DOWN_FORM: f64 = 2.5;

/// The middle school of each level in students, as a natural log (2026,
/// `colleges.csv` and `colleges_lower.csv`).
pub(super) fn middle(d: Division) -> f64 {
    let n: f64 = match d {
        Division::FBS => 25_700.0,
        Division::FCS => 7_900.0,
        Division::D2 => 3_430.0,
        Division::NAIA => 1_630.0,
        Division::D3 => 2_480.0,
        Division::JUCO => 3_500.0,
    };
    n.same_ln()
}

/// Whether a school has been at its level long enough to change it: five
/// seasons of games, no transition running and no move in eight years.
fn rooted(w: &World, p: usize, year: i32) -> bool {
    let prog = &w.programs[p];
    (year - 5..=year).all(|y| prog.plays(y))
        && !prog.in_transition(year)
        && !prog.in_transition(year + 1)
        && !w.lower.moved.iter().any(|m| m.program == p && m.season > year - 8)
}

/// The junior colleges that could begin four-year degrees, as Dixie State,
/// Arkansas Baptist, Andrew, Lackawanna and Monroe did: private or state
/// colleges, never a community college its district pays for.
const COULD_GROW: [&str; 6] =
    ["Community Christian (MI)", "Georgia Military", "Hocking", "Louisburg", "Northeastern Oklahoma A&M", "Snow"];

/// A selective college's own part in the chance that it goes to a level
/// (`STAYS`). It plays in Division III because that gives no scholarships,
/// and one from above never picks the schools of Division II or the NAIA,
/// which take nearly all who ask: Birmingham-Southern (2007) and Centenary
/// (2011) left Division I for Division III. A federal academy stays.
pub(crate) fn leaves(p: &Program, to: Division) -> f64 {
    if super::federal(p) {
        return 0.0;
    }
    let held = p.division == Division::D3 || matches!(to, Division::D2 | Division::NAIA);
    if held { (-STAYS * super::choosy(p)).same_exp() } else { 1.0 }
}

/// The chance in a year that a school starts the climb to a level.
fn pull(w: &World, read: &Read, p: usize, to: Division) -> f64 {
    let prog = &w.programs[p];
    let Some(&(_, _, rate)) = UP.iter().find(|u| u.0 == prog.division && u.1 == to) else { return 0.0 };
    if prog.enrollment < floor(to)
        || closed_league(&prog.conference)
        || prog.division == Division::JUCO && !COULD_GROW.contains(&prog.real_name.as_str())
    {
        return 0.0;
    }
    let size = clamp((UP_SIZE * (read.size(p) - middle(prog.division))).same_exp(), 0.05, 6.0);
    rate * size * (UP_FORM * (read.form(p) - 0.5)).same_exp() * leaves(prog, to)
}

/// The schools below that start the climb to a level this summer and find
/// a league there that takes them.
pub(crate) fn climb(w: &mut World, read: &Read, to: Division, year: i32) {
    let next = year + 1;
    for p in 0..w.programs.len() {
        let prog = &w.programs[p];
        if !prog.fields_games(year) || !prog.fields_games(next) || moving(w, p) {
            continue;
        }
        let chance = pull(w, read, p, to);
        if chance <= 0.0 || draw(w, 0x2EC2 + to as u64, p as u64, year) >= chance || !rooted(w, p, year) {
            continue;
        }
        let Some((name, f, n)) = place(w, read, p, to, next, 0.0, &[]) else { continue };
        // A school climbs for a league, not to play alone in one.
        if f.school() < leagues::POOR {
            continue;
        }
        let why = case_for(w, read, p, (n < least(to)).then_some((name.as_str(), n)));
        go(w, p, to, &name, why);
    }
}

/// How ready a school is to come up when a league asks it: `CALLED` times
/// the chance it would start the climb itself, up to `CALL_YES`.
pub const CALLED: f64 = 20.0;
pub const CALL_YES: f64 = 0.7;

/// A league short of members asks the schools below that are ready to come
/// up, the ones its members read best first. How many said yes.
pub(crate) fn call_up(w: &mut World, read: &Read, to: Division, name: &str, year: i32, room: usize) -> usize {
    let next = year + 1;
    let seat = |w: &World, p: usize| -> Option<Fit> {
        let m = members(w, to, name, next);
        fit(w, read, p, &m, to, name, next).filter(|f| f.members() >= leagues::bar(to, m.len()))
    };
    let mut ready: Vec<(f64, usize)> = Vec::new();
    for p in 0..w.programs.len() {
        let prog = &w.programs[p];
        if prog.division <= to || !prog.fields_games(year) || !prog.fields_games(next) || moving(w, p) {
            continue;
        }
        let yes = (CALLED * pull(w, read, p, to)).min(CALL_YES);
        if yes < 0.05 || !takes(w, read, name, to, p) || !rooted(w, p, year) {
            continue;
        }
        if let Some(f) = seat(w, p).filter(|f| f.school() >= leagues::POOR) {
            ready.push((f.members(), p));
        }
    }
    ready.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut took = 0;
    for (_, p) in ready.into_iter().take(3 * room) {
        if took >= room {
            break;
        }
        let yes = (CALLED * pull(w, read, p, to)).min(CALL_YES);
        let Some(f) = seat(w, p) else { continue };
        if draw(w, 0x2ECA, p as u64, year) >= yes {
            continue;
        }
        let (home, _, n) = leagues::best_of(w, read, p, to, name, f, next);
        let why = case_for(w, read, p, (n < least(to) || home == name).then_some((home.as_str(), n)));
        go(w, p, to, &home, why);
        took += usize::from(home == name);
    }
    took
}

/// Why it goes up: the league's need, its students and its results.
fn case_for(w: &World, read: &Read, p: usize, need: Option<(&str, usize)>) -> String {
    let students = num(w.programs[p].enrollment as i64);
    let mine = match read.form(p) {
        f if f >= 0.6 => format!("It has {students} students and has been one of its level's better teams."),
        f if f >= 0.45 => format!("It has {students} students and has held its own at its level."),
        _ => format!("It has {students} students and wants a bigger stage for them."),
    };
    match need {
        Some((name, k)) => format!("The {name} is down to {k} members and needs schools. {mine}"),
        None => mine,
    }
}

/// The schools that can't keep up at their level and find one they can pay
/// for: small ones that lose, far from their league or without one.
pub(crate) fn step_down(w: &mut World, read: &Read, year: i32) {
    let next = year + 1;
    for p in 0..w.programs.len() {
        let prog = &w.programs[p];
        let from = prog.division;
        if !prog.fields_games(year) || !prog.fields_games(next) || moving(w, p) || closed_league(&prog.conference) {
            continue;
        }
        for &(d, to, rate) in DOWN.iter().filter(|x| x.0 == from) {
            // Division III's football pays no scholarships: the ones that go
            // there are private colleges that live on tuition.
            if to == Division::D3 && (super::stops::public(prog) || read.black[p]) {
                continue;
            }
            let small = clamp((DOWN_SIZE * (middle(d) - read.size(p))).same_exp(), 0.1, 6.0);
            let losing = (DOWN_FORM * (0.5 - read.form(p))).same_exp();
            let chance = rate * small * losing * leaves(prog, to);
            if draw(w, 0x2ECB + to as u64, p as u64, year) >= chance || !rooted(w, p, year) {
                continue;
            }
            let Some((name, _, _)) = place(w, read, p, to, next, leagues::ASKING, &[]) else { continue };
            let why = if read.form(p) < 0.35 {
                "It has lost most of its games there for three seasons.".to_string()
            } else if read.size(p) < middle(d) - 0.5 {
                format!(
                    "With {} students it is one of the level's smaller schools.",
                    num(w.programs[p].enrollment as i64)
                )
            } else {
                "The school wants a level its budget can carry.".to_string()
            };
            go(w, p, to, &name, why);
            break;
        }
    }
}

/// A move takes effect: the school's level, what goes with it, and the
/// record. A school goes up after building for it: its facilities and
/// crowds take a step toward the new level, as in the real history
/// (`program::apply_history`).
pub(crate) fn settle(w: &mut World, p: usize, from: Division, to: Division, season: i32) {
    let (overflow, year) = (w.overflow, w.year);
    let prog = &mut w.programs[p];
    prog.division = to;
    if (to as usize) < from as usize {
        let step = (division_scale(to) / division_scale(from)).sqrt();
        prog.facilities = clamp(prog.facilities * step, 0.0, 1.0);
        prog.fans = clamp(prog.fans * step, 0.0, 1.0);
    }
    crate::world::program::new_level(prog, &overflow, year);
    w.lower.moved.push(super::Moved { program: p, season, from, to });
}
