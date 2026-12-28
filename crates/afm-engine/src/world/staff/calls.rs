//! Which head coaches call plays (gap read on game-day coaching, item 1).
//!
//! A real head coach may call one side of the ball himself (plays and
//! tactics topic 6.1): 19 to 22 of the NFL's 32 did in 2025, most of them
//! men who came up as offensive coordinators, and a few change it during a
//! season (Dan Campbell and Dan Quinn took the calls over in 2025, Brian
//! Callahan and DeMeco Ryans gave them up). Before this every AI team's
//! coordinators called both sides for good.
//!
//! - **His side** is the one he last ran as a coordinator, else the one he
//!   came up on ([`own_side`]). A special teams man calls neither.
//! - **Before each season** ([`yearly`]) every AI head coach in college and
//!   the NFL decides whether he calls it: by his own leaning (kept for his
//!   career), his years as a coordinator, whether he was hired straight out
//!   of a coordinator's chair, how much he moulds players to his way, how
//!   green or seasoned his coordinator is, what he did last year, and how
//!   that side played last season against its men (`side_read`). No hidden
//!   rating is read: he goes by what everyone can see.
//! - **During a season** ([`college_week`], [`nfl_week`]) a head coach
//!   whose side plays under its men can take the calls over from his
//!   coordinator, or hand them to him, once a season.
//! - **The system** stays his while he calls the side, and stays when he
//!   hands the calls to a coordinator or loses one ([`installer`]).
//!
//! You are never part of it: as head coach you choose for yourself
//! (`coach::Yours`), and as a coordinator you call your side.
//!
//! The kept decision is on the coach (`Work::calls`) and goes with his job.
//! Every roll is keyed, so no other draw of the world moves. Sizes are
//! proposed, not confirmed, set on a built world against the real counts
//! (`calls_check`).

use super::super::World;
use super::super::coach::{Coach, Employer, Group, Role};
use super::super::data::Division;
use super::super::news::NewsKind;
use super::super::season::{key_normal, key_uniform, play_caller};
use super::super::systems::Kind;
use super::{college_news, hot_seat, side_read, story};
use crate::rng::clamp;
use crate::same::Same;
use crate::world::front_office::market;

/// What a head coach has settled about calling plays in the job he holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Calls {
    /// The side he calls himself (true the offense); None: neither.
    pub side: Option<bool>,
    /// The season he last settled it for; 0 not settled yet in this job.
    pub season: i32,
    /// The season he last changed it with the games under way.
    pub changed: i32,
}

/// The typical man's log odds of calling his side when he first settles it,
/// for an offensive and a defensive head coach.
const NFL: [f64; 2] = [2.0, 0.1];
const FBS: [f64; 2] = [0.0, -1.7];
/// Below FBS a staff is smaller and more head coaches do it themselves.
const SMALL: [f64; 2] = [0.1, -1.2];
/// His own leaning, in one standard deviation.
const OWN: f64 = 0.9;
/// He never ran that side as a coordinator; each year he did, to eight.
const NEVER_RAN: f64 = -1.6;
const YEAR_RAN: f64 = 0.08;
/// His first two seasons in a job he got as that side's coordinator.
const FROM_THE_CHAIR: f64 = 0.7;
/// Each point he moulds players to his way over the typical coach.
const MOULD: f64 = 0.06;
/// His coordinator has never run a side before; has for four years or more.
const GREEN: f64 = 0.6;
const SEASONED: f64 = -0.4;
/// What he did last season, and each spread that side played over or under
/// its men in it (over keeps things as they are, under turns them round).
const STATUS_QUO: f64 = 2.4;
const LAST_SEASON: f64 = 0.7;

/// A week's chance of a change in season at the base: the side a spread
/// under its men, an even record, a man of two minds about it.
const NFL_WEEK: f64 = 0.03;
const COLLEGE_WEEK: f64 = 0.05;
/// The fewest games before anyone moves.
const GAMES: u32 = 4;

/// The side a coordinator's job runs (true the offense).
fn ran(role: Role) -> Option<bool> {
    side_read::side_of(role).map(|side| side == 0)
}

/// His years as a coordinator on one side, high school apart.
fn years_ran(c: &Coach, offense: bool, now: i32) -> i32 {
    let past: i32 = c
        .history
        .iter()
        .filter(|s| ran(s.role) == Some(offense) && !matches!(s.employer, Employer::HighSchool(_)))
        .map(|s| (s.to - s.from).max(1))
        .sum();
    let here = c.job.filter(|j| ran(j.role) == Some(offense)).map_or(0, |j| (now - j.first_season()).max(0));
    past + here
}

/// The side a head coach would call: the one he last ran as a coordinator,
/// else the one he came up on. None for a special teams man.
pub fn own_side(c: &Coach) -> Option<bool> {
    let last = c.history.iter().rev().find_map(|s| ran(s.role));
    last.or((c.came_up != Group::Specialists).then(|| c.came_up.offense()))
}

/// The side an AI head coach calls himself now. None: his coordinators
/// call both, or he is you.
pub fn side(w: &World, head: usize) -> Option<bool> {
    let c = &w.coaches[head];
    if c.yours.is_some() || !c.job.is_some_and(|j| j.role == Role::HeadCoach) {
        return None;
    }
    c.calls.side
}

/// The sides whose plays coach `c` calls in the job he holds, for the
/// screens: offense, defense. None outside college, the NFL and high
/// school, or for a man who isn't on the sideline as head coach or
/// coordinator.
pub fn calling(w: &World, c: usize) -> Option<[bool; 2]> {
    let job = w.coaches.get(c)?.job?;
    if matches!(job.role, Role::PositionCoach(_)) {
        return None;
    }
    Some(match job.employer {
        Employer::College(p) => {
            let p = &w.programs[p];
            let head = p.sideline.or(p.head_coach);
            [(p.oc, true), (p.dc, false)].map(|(a, off)| play_caller(w, a, head, off) == Some(c))
        }
        Employer::Nfl(t) => {
            let team = &w.nfl[t];
            [(team.oc, true), (team.dc, false)].map(|(a, off)| play_caller(w, a, team.head_coach, off) == Some(c))
        }
        // A high school head coach calls the side he came up on
        // (`hs_year::team_for`); you call your own varsity.
        Employer::HighSchool(h) => {
            let s = &w.high_schools[h];
            let head = s.coach?;
            if w.coaches[head].yours.is_some() {
                [head == c; 2]
            } else {
                let off = w.coaches[head].came_up.offense();
                [(s.oc, true), (s.dc, false)]
                    .map(|(a, o)| if o == off { Some(head) } else { a.or(Some(head)) } == Some(c))
            }
        }
        Employer::Other(_) => return None,
    })
}

/// Whose system goes in on a side (`systems::spring_install`,
/// `systems::nfl_install`): the head coach's while he calls it, and still
/// his after he hands the calls over, or loses the coordinator who ran it
/// for him; else the coordinator's.
pub(crate) fn installer(
    w: &World,
    coordinator: Option<usize>,
    head: Option<usize>,
    by: &[Option<usize>; 3],
    kind: Kind,
) -> Option<usize> {
    let offense = kind == Kind::Offense;
    let Some(h) = head else { return coordinator };
    if coordinator.is_some_and(|c| market::is_you(w, c)) || w.coaches[h].yours.is_some() {
        return coordinator.or(head);
    }
    let his = own_side(&w.coaches[h]) == Some(offense) && by[kind as usize] == head;
    if side(w, h) == Some(offense) || his { head } else { coordinator.or(head) }
}

/// A head coach's leaning to call side `offense` himself, in log odds,
/// before what he did last year.
fn leaning(w: &World, head: usize, coordinator: Option<usize>, base: [f64; 2], offense: bool, season: i32) -> f64 {
    let c = &w.coaches[head];
    let mut z = base[usize::from(!offense)] + OWN * key_normal(0x7CA1_1ED0, head as u64);
    let years = years_ran(c, offense, season);
    z += if years == 0 { NEVER_RAN } else { YEAR_RAN * f64::from(years.min(8) - 4) };
    let nth = c.job.map_or(1, |j| j.season_no(season));
    if nth <= 2 && c.history.last().is_some_and(|s| ran(s.role) == Some(offense)) {
        z += FROM_THE_CHAIR;
    }
    z += MOULD * (c.style().mould - 10.5);
    if let Some(a) = coordinator {
        z += match years_ran(&w.coaches[a], offense, season) {
            0 => GREEN,
            1..4 => 0.0,
            _ => SEASONED,
        };
    }
    z
}

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).same_exp())
}

/// The chance he calls it this season: his leaning, with what he did last
/// season (`before`) and how the side played in it (`read`, in spreads).
fn chance(leaning: f64, before: Option<bool>, read: Option<f64>) -> f64 {
    let kept = before.map_or(0.0, |b| {
        let s = if b { 1.0 } else { -1.0 };
        s * (STATUS_QUO + LAST_SEASON * clamp(read.unwrap_or(0.0), -2.5, 2.5))
    });
    sigmoid(leaning + kept)
}

/// A team whose head coach can call a side.
struct Team {
    employer: Employer,
    head: usize,
    staff: [Option<usize>; 2],
    base: [f64; 2],
}

fn college_teams(w: &World) -> Vec<Team> {
    let mut out = Vec::new();
    for p in w.programs.iter().filter(|p| p.plays(w.year)) {
        let Some(head) = p.head_coach else { continue };
        let base = if p.division == Division::FBS { FBS } else { SMALL };
        out.push(Team { employer: Employer::College(p.id), head, staff: [p.oc, p.dc], base });
    }
    out
}

fn nfl_teams(w: &World) -> Vec<Team> {
    let mut out = Vec::new();
    for (t, team) in w.nfl.iter().enumerate() {
        let Some(head) = team.head_coach else { continue };
        out.push(Team { employer: Employer::Nfl(t), head, staff: [team.oc, team.dc], base: NFL });
    }
    out
}

/// How a team's side played last season against its men (`side_read`).
fn last_read(w: &World, e: Employer, side: usize, season: i32) -> Option<f64> {
    let sides = match e {
        Employer::College(p) => w.programs[p].seasons.iter().rev().find(|s| s.year == season - 1)?.sides,
        Employer::Nfl(t) => w.nfl_seasons.iter().rev().find(|s| s.team == t && s.year == season - 1)?.sides,
        _ => None,
    };
    sides.map(|v| f64::from(v[side]))
}

/// The chance the head coach of `t` settles on calling side `off`, his
/// own, in `season`. A side you coordinate is yours.
fn odds_for(w: &World, t: &Team, off: bool, season: i32) -> f64 {
    let side = usize::from(!off);
    if t.staff[side].is_some_and(|a| market::is_you(w, a)) {
        return 0.0;
    }
    let was = w.coaches[t.head].calls;
    let before = (was.season > 0).then_some(was.side == Some(off));
    let read = before.and_then(|_| last_read(w, t.employer, side, season));
    chance(leaning(w, t.head, t.staff[side], t.base, off, season), before, read)
}

/// Every AI head coach at the college level (or the NFL's) who hasn't
/// settled this season's calls yet settles them: before the staffs install
/// their systems, and again at fall camp for a man hired since.
pub(crate) fn yearly(w: &mut World, nfl: bool) {
    let season = w.year;
    for t in if nfl { nfl_teams(w) } else { college_teams(w) } {
        let was = w.coaches[t.head].calls;
        if w.coaches[t.head].yours.is_some() || was.season >= season {
            continue;
        }
        let now = own_side(&w.coaches[t.head]).filter(|&off| {
            let roll = key_uniform(w.options.seed as u64 ^ 0xCA11_5E77 ^ (season as u64) << 32, t.head as u64);
            roll < odds_for(w, &t, off, season)
        });
        w.coaches[t.head].calls = Calls { side: now, season, changed: was.changed };
        if was.season > 0 && was.side != now {
            let off = now.or(was.side).unwrap_or(true);
            tell(w, t.employer, t.head, t.staff[usize::from(!off)], off, now.is_some(), None);
        }
    }
}

/// The news of a change: he takes the calls over, or hands them on; `games`
/// the record when it comes with the season under way.
fn tell(
    w: &mut World,
    e: Employer,
    head: usize,
    coordinator: Option<usize>,
    offense: bool,
    takes: bool,
    record: Option<(u32, u32)>,
) {
    if !w.recording {
        return;
    }
    let word = if offense { "offensive" } else { "defensive" };
    let name = &w.coaches[head].name;
    let when = record.map_or(" this season".to_string(), |(a, b)| format!(", {} games in ({a}-{b})", a + b));
    let other = coordinator.map(|c| format!("{word} coordinator {}", w.coaches[c].name));
    let what = match (takes, other) {
        (true, Some(o)) => format!("head coach {name} takes over the {word} play calling from {o}{when}."),
        (true, None) => format!("head coach {name} calls the {word} plays himself{when}."),
        (false, Some(o)) => format!("head coach {name} hands the {word} play calling to {o}{when}."),
        (false, None) => format!("head coach {name} gives up the {word} play calling{when}."),
    };
    let named: Vec<usize> = std::iter::once(head).chain(coordinator).collect();
    match e {
        Employer::College(p) if matches!(w.programs[p].division, Division::FBS | Division::FCS) => {
            let text = format!("{}: {what}", w.program_name(p));
            college_news(w, p, &named, NewsKind::PlayCalling, text);
        }
        Employer::Nfl(t) => {
            let text = format!("{}: {what}", w.nfl[t].name);
            let item = story(w, NewsKind::PlayCalling, None, Some(t), &named, text);
            w.news.push(item);
        }
        _ => {}
    }
}

/// A week's chance that a head coach turns the calls of his side round:
/// how far the side plays under its men, the losses, a hot seat, and how
/// far he leans the other way anyway.
fn week_chance(base: f64, read: f64, share: f64, hot: bool, toward: f64) -> f64 {
    let under = clamp(-read, 0.0, 2.5);
    let losing = 0.5 + clamp((0.6 - share) / 0.2, 0.0, 2.0);
    base * under * losing * if hot { 1.6 } else { 1.0 } * 2.0 * sigmoid(toward)
}

/// One week's look: every AI head coach whose side has a read this far into
/// the season and a coordinator to take the calls from or hand them to.
fn week(w: &mut World, teams: Vec<Team>, base: f64, reads: &[[Option<f32>; 2]], record: impl Fn(usize) -> [u32; 3]) {
    let season = w.year;
    let day = w.today.0 as u64;
    for t in teams {
        let k = match t.employer {
            Employer::College(p) => p,
            Employer::Nfl(n) => n,
            _ => continue,
        };
        let c = &w.coaches[t.head];
        let [wins, losses, ties] = record(k);
        let games = wins + losses + ties;
        let Some(off) = own_side(c) else { continue };
        let side = usize::from(!off);
        if games < GAMES || c.yours.is_some() || c.calls.season != season || c.calls.changed == season {
            continue;
        }
        let (Some(a), Some(read)) = (t.staff[side], reads.get(k).and_then(|r| r[side])) else { continue };
        if market::is_you(w, a) || crate::world::folk::you::away(w, t.head) || crate::world::folk::you::away(w, a) {
            continue;
        }
        let takes = c.calls.side != Some(off);
        let z = leaning(w, t.head, Some(a), t.base, off, season);
        let share = (f64::from(wins) + 0.5 * f64::from(ties)) / f64::from(games);
        let toward = if takes { z } else { -z };
        let p = week_chance(base, f64::from(read), share, hot_seat::on(w, t.head), toward);
        if key_uniform(w.options.seed as u64 ^ 0xCA11_0EEC ^ day << 32, t.head as u64) >= p {
            continue;
        }
        w.coaches[t.head].calls = Calls { side: takes.then_some(off), season, changed: season };
        tell(w, t.employer, t.head, Some(a), off, takes, Some((wins, losses)));
    }
}

/// The college Sundays, after the firings.
pub(super) fn college_week(w: &mut World) {
    let teams: Vec<Team> = college_teams(w)
        .into_iter()
        .filter(|t| matches!(t.employer, Employer::College(p) if w.programs[p].sideline.is_none()))
        .collect();
    let reads = side_read::college_so_far(w);
    let Some(cs) = w.college.as_ref() else { return };
    let records: Vec<[u32; 3]> = cs.results.iter().map(|r| [r.wins, r.losses, 0]).collect();
    week(w, teams, COLLEGE_WEEK, &reads, |p| records.get(p).copied().unwrap_or_default());
}

/// The NFL Mondays, after the firings.
pub(super) fn nfl_week(w: &mut World) {
    let Some(reads) = side_read::nfl_reads(w) else { return };
    let Some(s) = w.nfl_season.as_ref() else { return };
    let records: Vec<[u32; 3]> = (0..w.nfl.len()).map(|t| [s.wins[t], s.losses[t], s.ties[t]]).collect();
    let interim: Vec<usize> = w.folk.staff.interims.iter().map(|x| x.1 as usize).collect();
    let teams = nfl_teams(w).into_iter().filter(|t| !interim.contains(&t.head)).collect();
    week(w, teams, NFL_WEEK, &reads, |t| records.get(t).copied().unwrap_or_default());
}
