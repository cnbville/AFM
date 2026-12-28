//! "Develop the young players": how a boss judges it (logic lane L3, the
//! develop goal). Before, its reading was a stand-in that always passed
//! (`Reading::on`), so the goal was met in every review, moved his trust up
//! every season and could never be missed. A real owner, athletic director
//! or principal judges a rebuild by the young men he gave you: did they get
//! better, and faster than young men like them do elsewhere?
//!
//! - **Who you were given**: the young men on your books the eve of the
//!   season's first game (`given_day`), once every man at the level has had
//!   the year's checkpoint (NFL camp, college fall camp, the state's start):
//!   25 or younger at a pro club, in his first two college seasons, a
//!   freshman or a sophomore at a high school, specialists left out
//!   (`young`). A goal set later takes them the next day. Each man is kept
//!   with the overall he started the development year on (his season row's
//!   start) and the position he started it at (`Folk.young`).
//! - **Who grew**: a man's growth this year (his overall now at that
//!   position, less his start) against the middle growth of the men his age
//!   at the level who started the year nearest him (`NEAR` of them): the
//!   league's other clubs, the division's other programs, the state's other
//!   schools (`Peers`). The level's norm is read the same day from their own
//!   season rows, so a man is judged against the same months of the year.
//! - **The verdict**: met when at least half of them grew faster than that
//!   (`MET_SHARE`). A man your team let go (cut, released, dismissed, a
//!   transfer out of a college, claimed by another club) counts as one who
//!   didn't; a man his club traded, one away on a mission or a military
//!   term, one who retired or went up a level, and a high schooler who moved
//!   schools are left out. No young men to judge is nothing to hold against
//!   you, as a season with no rival game is.
//! - **The review keeps its count** (`freeze`), so the board shows what he
//!   judged after his review as it showed it on the day.
//!
//! The boss reads the truth of who grew, as a front office does from its
//! staff's evaluations and the tape over a season; the board shows only the
//! count, never a man's numbers (hidden numbers are gates only). Every size
//! is Claude's (proposed, not confirmed).

use crate::same::Same;
use std::collections::{HashMap, HashSet};

use super::Team;
use super::boss::GoalKind;
use super::leaving;
use super::standing;
use crate::calendar::{Date, day_text};
use crate::player::Level as RowLevel;
use crate::positions::{Position, overall_for};
use crate::world::scoreboard::{Reading, Scale};
use crate::world::{Stage, World};

/// A pro is a young man at 25 or younger: the age a rebuild's core is
/// counted to (rookie deals and second contracts' first years).
pub const PRO_YOUNG: u32 = 25;
/// A college man is young in his first two seasons (seasons used, before
/// the season's eligibility settles): freshmen and sophomores, redshirts
/// included.
pub const COLLEGE_YOUNG: u32 = 1;
/// A high schooler is young as a freshman or a sophomore (his school age).
pub const HS_YOUNG: u32 = 15;
/// The men at the level his age who started the year nearest him: the
/// middle of their growth is his mark.
pub const NEAR: usize = 40;
/// Fewer men his age than this at the level (a year either side at most
/// three away) and there is no mark to read him against.
pub const NEAR_FEWEST: usize = 8;
/// How far in age the peers are looked for when his own age is thin.
const AGE_REACH: u32 = 3;
/// The level's other teams read for the norm, spread across the list.
pub const TEAMS_READ: usize = 60;
/// The share of the young men who must grow faster than their mark.
pub const MET_SHARE: f64 = 0.5;
/// Seasons of the store kept behind the current one.
const KEPT_SEASONS: i32 = 2;

/// One of the young men a season's goal judges: his id, the position he
/// started the development year at and his overall then.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Man {
    pub id: u32,
    pub pos: Position,
    pub start: f64,
}

/// What a season's goal reads: (grew faster than his mark, men counted,
/// of them let go).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Count {
    pub grew: u16,
    pub counted: u16,
    pub let_go: u16,
}

/// The young men you were given for a season at a team, and the review's
/// count once he judged it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Given {
    pub season: i32,
    pub team: Team,
    pub men: Vec<Man>,
    #[serde(default)]
    pub judged: Option<Count>,
}

/// The day a season's young men are taken: the eve of its first game, once
/// every man at the level has had the year's checkpoint. Another league
/// that plays past the NFL's camp takes them after it (its men step there).
pub fn given_day(w: &World, team: Team, season: i32) -> Option<Date> {
    match team {
        Team::Nfl(_) => Some(standing::on_dates(w, season, |y| y.nfl_kickoff.add(-1))),
        Team::College(_) => Some(standing::on_dates(w, season, |y| {
            y.cfb_weeks.first().copied().unwrap_or(y.fall_camp.add(21)).add(-1).max(y.fall_camp.add(1))
        })),
        Team::High(h) => {
            let state = w.high_schools.get(h)?.state;
            let live = if season == w.year { w.hs_season.as_ref().and_then(|s| s.states.get(state)) } else { None };
            Some(match live {
                Some(st) => st.weeks.first().copied().unwrap_or(st.start).add(-1).max(st.start),
                None => standing::on_dates(w, season, |y| y.hs_school_start),
            })
        }
        Team::Other(f) => {
            let k = crate::world::pro::other::league_of(f);
            let (open, _, end) = crate::world::pro::other::season_span(k, season)?;
            let camp = standing::on_dates(w, season, |y| y.veterans_report.add(1));
            Some(if end >= camp { open.add(-1).max(camp) } else { open.add(-1) })
        }
    }
}

/// Each day (`boss::day`): a season with a develop goal takes its young men
/// on its day, once.
pub(crate) fn day(w: &mut World, team: Team, d: Date) {
    let season = w.year;
    if !w.folk.goals.iter().any(|g| g.season == season && g.kind == GoalKind::Develop)
        || w.folk.young.iter().any(|y| y.season == season && y.team == team)
        || given_day(w, team, season).is_none_or(|on| d < on)
    {
        return;
    }
    let men = young_now(w, team, season);
    w.folk.young.retain(|y| y.season >= season - KEPT_SEASONS);
    w.folk.young.push(Given { season, team, men, judged: None });
}

/// The review judged the season (`boss::judge`): its count is kept, so the
/// board after the review shows what he judged.
pub(crate) fn freeze(w: &mut World, team: Team, season: i32) {
    let c = count(w, team, season);
    match w.folk.young.iter_mut().find(|y| y.season == season && y.team == team) {
        Some(y) => {
            y.judged.get_or_insert(c);
        }
        None => w.folk.young.push(Given { season, team, men: Vec::new(), judged: Some(c) }),
    }
}

/// The goal as it stands (`standing::of`): before its day, what he will
/// judge; then how many of the young men are growing faster than their
/// mark; after the review, the count he judged.
pub fn reading(w: &World, team: Team, season: i32) -> Reading {
    let given = w.folk.young.iter().find(|y| y.season == season && y.team == team);
    if let Some(c) = given.and_then(|y| y.judged) {
        return read_count(c);
    }
    let on = given_day(w, team, season);
    if given.is_none() && (season > w.year || on.is_none_or(|d| w.today < d)) {
        let now = on.map_or("The young men you start the season with".into(), |d| {
            format!("The young men you start the season with, from {}", day_text(d))
        });
        return Reading { now, ..Reading::default() };
    }
    read_count(count(w, team, season))
}

fn read_count(c: Count) -> Reading {
    let n = c.counted as u32;
    if n == 0 {
        return Reading::on("No young men to judge");
    }
    let grew = c.grew as u32;
    let mark = mark(n);
    let pass = grew >= mark;
    let gone = if c.let_go > 0 { format!(" · {} let go", c.let_go) } else { String::new() };
    Reading {
        pass,
        heading: pass,
        close: grew == mark || grew + 1 == mark,
        started: true,
        now: format!("{grew} of {n} young men growing faster than most their age{gone}"),
        scale: Some(Scale { have: grew as f64, mark: mark as f64, top: n as f64, low: false }),
        ..Reading::default()
    }
}

/// The men who must grow faster than their mark, of `n`.
pub fn mark(n: u32) -> u32 {
    (MET_SHARE * n as f64).ceil() as u32
}

/// A season's young men counted against the level's norm: the men you were
/// given, or the young men on your books today before they were taken.
pub fn count(w: &World, team: Team, season: i32) -> Count {
    let given = w.folk.young.iter().find(|y| y.season == season && y.team == team);
    let men: Vec<Man> = match given {
        Some(y) => y.men.clone(),
        None => young_now(w, team, season),
    };
    let since = given_day(w, team, season).unwrap_or(w.today);
    let here: Vec<(usize, Man)> = men.iter().filter_map(|m| super::person(w, m.id).map(|i| (i, *m))).collect();
    let ages: Vec<u32> = here.iter().map(|&(i, _)| w.people[i].player.age).collect();
    let peers = Peers::read(w, team, &ages);
    let mut c = Count::default();
    for (i, m) in here {
        if leaving::on_books(w, i, team) {
            let p = &w.people[i].player;
            let Some(mark) = peers.mark(p.age, m.start) else { continue };
            c.counted += 1;
            if overall_for(m.pos, &p.attributes) - m.start > mark {
                c.grew += 1;
            }
        } else if let_go(w, i, team, since) {
            c.counted += 1;
            c.let_go += 1;
        }
    }
    c
}

/// Whether a man is young at a team (specialists never count).
fn young(w: &World, i: usize, team: Team, season: i32) -> bool {
    let p = &w.people[i];
    if p.player.position.is_specialist() {
        return false;
    }
    match team {
        Team::Nfl(_) | Team::Other(_) => p.player.age <= PRO_YOUNG,
        // After the season's eligibility settles, his seasons count one more.
        Team::College(_) => {
            let settled = w.today >= crate::calendar::anchors::eligibility_day(season);
            p.college_seasons <= COLLEGE_YOUNG + settled as u32
        }
        Team::High(_) => p.school_age() <= HS_YOUNG,
    }
}

/// A season row kept at the team's level.
fn fits(team: Team, l: RowLevel) -> bool {
    match team {
        Team::Nfl(_) | Team::Other(_) => l == RowLevel::NFL,
        Team::College(_) => l.is_college(),
        Team::High(_) => l == RowLevel::HS,
    }
}

/// The young men on a team's books today, each with his start.
fn young_now(w: &World, team: Team, season: i32) -> Vec<Man> {
    team.roster(w)
        .into_iter()
        .filter(|&i| young(w, i, team, season))
        .map(|i| {
            let p = &w.people[i].player;
            match p.history.last().filter(|h| fits(team, h.level)) {
                Some(h) => Man { id: p.id, pos: h.position, start: h.overall_start },
                // On the books since the checkpoint from another level: from
                // the day he came.
                None => Man { id: p.id, pos: p.position, start: p.overall() },
            }
        })
        .collect()
}

/// How a man off your books left, for the goal: true when your team let him
/// go (he counts as one who didn't grow), false when it is no one's
/// development (left out).
fn let_go(w: &World, i: usize, team: Team, since: Date) -> bool {
    let p = &w.people[i];
    if matches!(p.stage, Stage::Done | Stage::Away) {
        return false;
    }
    match team {
        Team::Nfl(c) => {
            let id = p.player.id;
            !w.market.picks.trades.iter().rev().take_while(|t| t.date >= since).any(|t| t.player == id && t.seller == c)
        }
        Team::College(_) => !matches!(p.stage, Stage::Declared | Stage::Pro | Stage::CflPool),
        // A high school move is mostly the family's; another league's
        // club keeps no book of why a man left.
        Team::High(_) | Team::Other(_) => false,
    }
}

/// The level's men by age this year: (start, growth), read from their own
/// season rows on up to `TEAMS_READ` of the level's other teams.
struct Peers {
    by_age: HashMap<u32, Vec<(f64, f64)>>,
}

impl Peers {
    fn read(w: &World, team: Team, ages: &[u32]) -> Peers {
        let want: HashSet<u32> = ages.iter().flat_map(|&a| a.saturating_sub(AGE_REACH)..=a + AGE_REACH).collect();
        let mut by_age: HashMap<u32, Vec<(f64, f64)>> = HashMap::new();
        if want.is_empty() {
            return Peers { by_age };
        }
        for t in level_teams(w, team) {
            for i in t.roster(w) {
                let p = &w.people[i].player;
                if p.position.is_specialist() || !want.contains(&p.age) {
                    continue;
                }
                let Some(h) = p.history.last().filter(|h| fits(team, h.level)) else { continue };
                let grew = overall_for(h.position, &p.attributes) - h.overall_start;
                by_age.entry(p.age).or_default().push((h.overall_start, grew));
            }
        }
        Peers { by_age }
    }

    /// His mark: the middle growth of the `NEAR` men his age who started the
    /// year nearest him (a year either side and further while his own age
    /// is thin); None with fewer than `NEAR_FEWEST` to read.
    fn mark(&self, age: u32, start: f64) -> Option<f64> {
        let mut pool: Vec<(f64, f64)> = Vec::new();
        for d in 0..=AGE_REACH {
            let mut add = |a: u32| {
                if let Some(v) = self.by_age.get(&a) {
                    pool.extend_from_slice(v);
                }
            };
            add(age + d);
            if d > 0 && age >= d {
                add(age - d);
            }
            if pool.len() >= NEAR {
                break;
            }
        }
        if pool.len() < NEAR_FEWEST {
            return None;
        }
        pool.sort_by(|a, b| (a.0 - start).abs().same_cmp(&(b.0 - start).abs()));
        pool.truncate(NEAR);
        let mut grew: Vec<f64> = pool.into_iter().map(|x| x.1).collect();
        Some(crate::world::growth::quantile(&mut grew, 0.5))
    }
}

/// The level's other teams the norm reads: the league's active clubs, the
/// division's programs, the state's schools, another league's clubs; every
/// k-th of them past `TEAMS_READ`, so the read is spread across the list.
fn level_teams(w: &World, team: Team) -> Vec<Team> {
    let all: Vec<Team> = match team {
        Team::Nfl(t) => (0..w.clubs.len())
            .filter(|&x| x != t && crate::world::franchise::active_in(w, x, w.year))
            .map(Team::Nfl)
            .collect(),
        Team::College(p) => {
            let div = w.programs[p].division;
            (0..w.programs.len())
                .filter(|&q| q != p && w.programs[q].division == div && !w.programs[q].roster.is_empty())
                .map(Team::College)
                .collect()
        }
        Team::High(h) => {
            let state = w.high_schools[h].state;
            w.states[state].schools.iter().copied().filter(|&x| x != h).map(Team::High).collect()
        }
        Team::Other(f) => {
            let k = crate::world::pro::other::league_of(f);
            (0..w.others.teams.len())
                .filter(|&g| g != f && crate::world::pro::other::league_of(g) == k)
                .map(Team::Other)
                .collect()
        }
    };
    let step = all.len().div_ceil(TEAMS_READ).max(1);
    all.into_iter().step_by(step).collect()
}
