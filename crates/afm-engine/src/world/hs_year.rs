//! Section 4, topic 4: each state's high school year on its own real
//! calendar. A state's season starts on its own Friday (shifted from the
//! 2026 dates with Labor Day), plays its regular season week by week, then
//! its playoffs and finals (shifted with Thanksgiving). Around it: grade
//! checks by each state's rule (A29), SAT and ACT dates (A30), homecoming and
//! senior night (A31), all-state teams (A32), weekly state polls (A33), heat
//! rules on practice days (A35, A36), forfeits and no contests (A39), spring
//! ball as a breakout stage (T4.1) and the January all-star games.
//!
//! High school games run on the match engine for the history's last
//! seasons and every season after it (section 8, choice 2; Cain: the last
//! 12, "for now"): each school's varsity that week against the other, under
//! the state's rules, with its head coach calling both sides. The players'
//! lines go on their record (`HsLine`) and the state's record books. Older
//! history seasons use the stand-in: a game is won by comparing the two
//! teams' starters as they play this year, plus home field and luck.

use crate::same::Same;
use crate::world::ten::field::Bench;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};

use super::coach::TitleKind;
use super::high_school::HsSeason;
use super::idmap::IdMap;
use super::recruiting::film_raw;
use super::season::{self, TeamResult, key_normal, key_uniform, win_chance};
use super::{Stage, World};
use crate::calendar::anchors::{labor_day, thanksgiving};
use crate::calendar::data::{ACT_DATES, GradeCheck, SAT_DATES, hs_calendar};
use crate::calendar::weather::{Severe, weather_at};
use crate::calendar::{Date, Event, Kind, Level, Loudness, Weekday};
use crate::game::{GamePlayer, GameTeam};
use crate::player::PlayingTime;
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::clamp;

/// High school games are close to a coin flip between equal teams: the
/// stand-in's spread in rating points.
const HS_SPREAD: f64 = 3.5;

/// One state's season dates for a year.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct StateSeason {
    pub start: Date,
    pub finals: Date,
    /// Regular-season game days, by week (a bye week has no games).
    pub weeks: Vec<Date>,
    /// The playoff rounds, one a week from the state's first round to its
    /// final (part B 12).
    pub rounds: Vec<Date>,
    pub developed: bool,
    pub done: bool,
    /// The state's own typical men this season (realism audit, the run
    /// lean): its schools' teams as they dress for the first week, worked
    /// out when its season starts (`state_men`), handed to the engine with
    /// each team (`GameTeam::league`). A state's schools play each other,
    /// so a Wyoming staff reads its back's speed about Wyoming's backs.
    #[serde(default)]
    pub men: Option<std::sync::Arc<crate::game::roster_fit::LeagueMen>>,
    /// The regular season's games a storm moved or called off (`storms`), or
    /// lightning stopped for the night.
    #[serde(default)]
    pub later: Vec<Later>,
    /// The playoff rounds a storm moved, from their first day.
    #[serde(default)]
    pub moved: Vec<(u8, super::storms::Storm)>,
}

/// A regular-season game a storm moved off its week's Friday, or lightning
/// stopped: the day it is played or finished, none when it is called off.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Later {
    pub week: u8,
    pub home: u32,
    pub away: u32,
    pub on: Option<Date>,
    /// The storm that moved it; none when only lightning stopped it.
    pub why: Option<Severe>,
    /// The night it began, when its rest is played another day.
    #[serde(default)]
    pub begun: Option<Date>,
}

impl StateSeason {
    /// What a storm did to the week's game between two schools.
    pub(crate) fn storm(&self, k: usize, h: usize, a: usize) -> Option<&Later> {
        self.later.iter().find(|x| x.week as usize == k && x.home as usize == h && x.away as usize == a)
    }

    /// The night a game that lightning stopped began.
    pub(crate) fn begun(&self, k: usize, h: usize, a: usize) -> Option<Date> {
        self.storm(k, h, a).and_then(|x| x.begun)
    }

    /// Lightning stopped the week's game on `d`: its rest is played `on`,
    /// or never.
    fn halt(&mut self, k: usize, h: usize, a: usize, d: Date, on: Option<Date>) {
        let its = |x: &&mut Later| x.week as usize == k && x.home as usize == h && x.away as usize == a;
        match self.later.iter_mut().find(its) {
            Some(x) => (x.on, x.begun) = (on, Some(d)),
            None => {
                self.later.push(Later { week: k as u8, home: h as u32, away: a as u32, on, why: None, begun: Some(d) })
            }
        }
    }

    /// The day a week's game is played: its Friday, or the day a storm
    /// moved it to; none when it is called off.
    pub(crate) fn game_on(&self, k: usize, h: usize, a: usize) -> Option<Date> {
        self.storm(k, h, a).map_or_else(|| self.weeks.get(k).copied(), |x| x.on)
    }

    /// The day of a school's game in week `k` (`game_on`), or the week's
    /// Friday when it has none.
    fn day_of(&self, k: usize, h: usize) -> Option<Date> {
        let its = |x: &&Later| x.week as usize == k && [x.home, x.away].contains(&(h as u32));
        self.later.iter().find(its).map_or_else(|| self.weeks.get(k).copied(), |x| x.on)
    }

    /// The weeks with games on `d`: the one whose Friday it is, and any a
    /// storm moved games from.
    fn weeks_on(&self, d: Date) -> Vec<usize> {
        let mut v: Vec<usize> = self.weeks.iter().enumerate().filter(|x| *x.1 == d).map(|x| x.0).collect();
        v.extend(self.later.iter().filter(|x| x.on == Some(d)).map(|x| x.week as usize));
        v.sort_unstable();
        v.dedup();
        v
    }
}

/// A classification inside a state: its schools play each other.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Group {
    state: usize,
    class: u32,
    schools: Vec<usize>,
    /// Each week's games: (home, away).
    pub(crate) schedule: Vec<Vec<(usize, usize)>>,
}

/// A high school player's counting stats, in the order `HsLine::s` keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HsStat {
    SnapsOff,
    SnapsDef,
    Att,
    Cmp,
    PassYds,
    PassTd,
    Int,
    Rush,
    RushYds,
    RushTd,
    Rec,
    RecYds,
    RecTd,
    /// Solo and assisted.
    Tackles,
    /// Kept in halves.
    Tfl,
    /// Kept in halves.
    Sacks,
    Ints,
    Pbus,
    FgMade,
    FgAtt,
    XpMade,
}

pub const HS_STAT_COUNT: usize = 21;

/// The state record books a season's line can enter, with the college
/// book's list it shares (`records::RECORD_STATS`).
pub(crate) const HS_BOOKS: [(HsStat, usize); 12] = [
    (HsStat::PassYds, 0),
    (HsStat::PassTd, 1),
    (HsStat::RushYds, 2),
    (HsStat::RushTd, 3),
    (HsStat::Rec, 4),
    (HsStat::RecYds, 5),
    (HsStat::RecTd, 6),
    (HsStat::Tackles, 7),
    (HsStat::Sacks, 8),
    (HsStat::Ints, 9),
    (HsStat::Tfl, 10),
    (HsStat::FgMade, 11),
];

/// One high school season on his record (section 8, choice 2): what a
/// player page, a state record book and college scouting read. Compact,
/// since nearly every player in the world has some.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct HsLine {
    pub year: i16,
    pub school: u32,
    pub pos: Position,
    pub games: u8,
    pub s: [i16; HS_STAT_COUNT],
    /// His roster listing that season, height and weight as his school
    /// listed them at its end (national recruiting NR13,
    /// `scouting::file::pack_listing`; 0 on a line from before it). Two
    /// bytes in the line's own padding, so it costs no memory.
    #[serde(default)]
    pub listed: u16,
}

impl HsLine {
    pub fn get(&self, k: HsStat) -> f64 {
        let v = self.s[k as usize] as f64;
        if matches!(k, HsStat::Tfl | HsStat::Sacks) { v / 2.0 } else { v }
    }
}

/// A season's line while it is played, in the same small numbers his filed
/// line keeps (`HsLine::s`): every player in the country has one.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct HsAcc {
    school: u32,
    pos: Position,
    games: u8,
    s: [i16; HS_STAT_COUNT],
}

impl HsAcc {
    fn counts(&self) -> [i32; HS_STAT_COUNT] {
        self.s.map(i32::from)
    }

    /// The line as it goes on his record, with his roster listing.
    fn line(&self, year: i32, listed: u16) -> HsLine {
        HsLine { year: year as i16, school: self.school, pos: self.pos, games: self.games, s: self.s, listed }
    }
}

/// A count as a high school line keeps it.
fn small(v: i32) -> i16 {
    v.clamp(i16::MIN as i32, i16::MAX as i32) as i16
}

/// How many of his school's games so far a quarterback has been its passer,
/// by his share of its quarterbacks' passes (a high school season keeps no
/// starts).
pub(crate) fn passing_share(w: &World, h: usize, i: usize) -> f64 {
    let Some(hs) = w.hs_season.as_ref() else { return 0.0 };
    let line = |j: usize| hs.book.get(&(j as u32)).filter(|e| e.school == h as u32);
    let att = |j: usize| line(j).map_or(0, |e| e.s[HsStat::Att as usize]) as f64;
    let men = w.high_schools[h].roster.iter().filter(|&&j| w.people[j].player.position == Position::QB);
    let all: f64 = men.map(|&j| att(j)).sum();
    let r = &hs.results[h];
    (r.wins + r.losses) as f64 * att(i) / all.max(1.0)
}

/// The season's lines so far in one state, or every state: (person,
/// school, position, games, counts), for the Data pages' season in
/// progress. Only the asked state's lines are copied (memory).
pub(crate) fn running_in(
    w: &World,
    state: Option<usize>,
) -> impl Iterator<Item = (usize, usize, Position, u8, [i32; HS_STAT_COUNT])> + '_ {
    w.hs_season
        .iter()
        .flat_map(|hs| hs.book.iter())
        .filter(move |(_, e)| state.is_none_or(|st| w.high_schools[e.school as usize].state == st))
        .map(|(i, e)| (i as usize, e.school as usize, e.pos, e.games, e.counts()))
}

/// His season so far: his school and counts (the record store's running
/// totals).
pub(crate) fn running(w: &World, i: usize) -> Option<(usize, [i32; HS_STAT_COUNT])> {
    w.hs_season.as_ref()?.book.get(&(i as u32)).map(|e| (e.school as usize, e.counts()))
}

/// His season so far with its position and games, until his state's final
/// files it (`records::season_so_far`).
pub(crate) fn running_line(w: &World, i: usize) -> Option<(Position, u8, [i32; HS_STAT_COUNT])> {
    w.hs_season.as_ref()?.book.get(&(i as u32)).map(|e| (e.pos, e.games, e.counts()))
}

pub(crate) fn hs_counts(l: &crate::game::stats::StatLine) -> [i32; HS_STAT_COUNT] {
    let mut s = [0; HS_STAT_COUNT];
    let mut set = |k: HsStat, v: f64| s[k as usize] = v.round() as i32;
    set(HsStat::SnapsOff, l.snaps_off as f64);
    set(HsStat::SnapsDef, l.snaps_def as f64);
    set(HsStat::Att, l.att as f64);
    set(HsStat::Cmp, l.cmp as f64);
    set(HsStat::PassYds, l.pass_yds);
    set(HsStat::PassTd, l.pass_td as f64);
    set(HsStat::Int, l.int as f64);
    set(HsStat::Rush, l.rush as f64);
    set(HsStat::RushYds, l.rush_yds);
    set(HsStat::RushTd, l.rush_td as f64);
    set(HsStat::Rec, l.rec as f64);
    set(HsStat::RecYds, l.rec_yds);
    set(HsStat::RecTd, l.rec_td as f64);
    set(HsStat::Tackles, (l.tackles + l.assists) as f64);
    set(HsStat::Tfl, 2.0 * l.tfl);
    set(HsStat::Sacks, 2.0 * l.sacks);
    set(HsStat::Ints, l.ints as f64);
    set(HsStat::Pbus, l.pbus as f64);
    set(HsStat::FgMade, l.fg_made.iter().sum::<u32>() as f64);
    set(HsStat::FgAtt, l.fg_att.iter().sum::<u32>() as f64);
    set(HsStat::XpMade, l.xp_made as f64);
    s
}

/// One man's season as an award vote reads it (`prizes`, `all_state`).
pub(crate) struct SeasonMan {
    pub i: usize,
    pub school: usize,
    pub pos: Position,
    pub games: u8,
    pub line: crate::game::stats::StatLine,
    /// How he played in the games the stand-in decided, which keeps no
    /// line; 0 on the engine.
    pub level: f64,
}

/// A season's counts as a stat line again, for the reads every level's
/// awards share.
fn stat_line(s: impl Fn(HsStat) -> f64) -> crate::game::stats::StatLine {
    use HsStat::*;
    let n = |k| s(k).max(0.0) as u32;
    let mut l = crate::game::stats::StatLine {
        snaps_off: n(SnapsOff),
        snaps_def: n(SnapsDef),
        att: n(Att),
        cmp: n(Cmp),
        pass_yds: s(PassYds),
        pass_td: n(PassTd),
        int: n(Int),
        rush: n(Rush),
        rush_yds: s(RushYds),
        rush_td: n(RushTd),
        rec: n(Rec),
        rec_yds: s(RecYds),
        rec_td: n(RecTd),
        tackles: n(Tackles),
        tfl: s(Tfl),
        sacks: s(Sacks),
        ints: n(Ints),
        pbus: n(Pbus),
        xp_made: n(XpMade),
        ..Default::default()
    };
    // The distances aren't kept: every kick counts as one of middle length.
    l.fg_made[1] = n(FgMade);
    l.fg_att[1] = n(FgAtt);
    l
}

/// The seasons of a state's high schoolers this year: the lines still
/// being played and those a finished state has filed, or without the engine
/// how each starter played.
pub(crate) fn season_men(w: &World, s: usize) -> Vec<SeasonMan> {
    let Some(hs) = w.hs_season.as_ref() else { return Vec::new() };
    let mut out: Vec<SeasonMan> = Vec::new();
    let mut roster: Vec<usize> =
        w.states[s].schools.iter().flat_map(|&h| w.high_schools[h].roster.iter().copied()).collect();
    roster.sort_unstable();
    roster.dedup();
    for i in roster {
        let p = &w.people[i];
        if p.stage != Stage::HighSchool {
            continue;
        }
        if !hs.on_engine {
            if p.last_role == Some(PlayingTime::Starter)
                && let Some(level) = p.last_performance.get()
            {
                let (school, pos) = (p.hs, p.player.position);
                let games = hs.results[school].games().min(255) as u8;
                out.push(SeasonMan { i, school, pos, games, line: Default::default(), level });
            }
            continue;
        }
        if let Some(e) = hs.book.get(&(i as u32)) {
            let half = |k: HsStat| {
                let v = e.s[k as usize] as f64;
                if matches!(k, HsStat::Tfl | HsStat::Sacks) { v / 2.0 } else { v }
            };
            let (school, pos, games) = (e.school as usize, e.pos, e.games);
            out.push(SeasonMan { i, school, pos, games, line: stat_line(half), level: 0.0 });
        } else if let Some(l) = p.hs_lines.last().filter(|l| l.year as i32 == w.year) {
            let (school, pos, games) = (l.school as usize, l.pos, l.games);
            out.push(SeasonMan { i, school, pos, games, line: stat_line(|k| l.get(k)), level: 0.0 });
        }
    }
    out
}

impl HsSeasonState {
    /// A state's classifications and their schools.
    pub(crate) fn classes(&self, s: usize) -> Vec<(u32, Vec<usize>)> {
        self.groups.iter().filter(|g| g.state == s).map(|g| (g.class, g.schools.clone())).collect()
    }
}

/// One engine game, kept small: the score, each side's team totals and
/// each player's counts (person index, counts, whether he played).
struct HsPlayed {
    /// Whether lightning stopped it for the night, or for good.
    finish: crate::game::stats::Finish,
    /// The game's injuries, by its team (update 3, A1).
    injuries: Vec<(usize, crate::game::sim::Injury)>,
    /// The players who missed it hurt (`hurt_dressed`).
    hurt: Vec<usize>,
    score: [u32; 2],
    team: [crate::game::stats::TeamStats; 2],
    lines: [Vec<(usize, [i32; HS_STAT_COUNT], bool)>; 2],
    /// The whole game, kept only for your school's game page (with its
    /// setup for watching it back) and your coming opponents' film.
    #[allow(clippy::type_complexity)]
    full: Option<(
        crate::game::stats::GameStats,
        [crate::game::calling::Film; 2],
        Option<Box<crate::game::ReplaySetup>>,
        crate::game::talk::Record,
    )>,
    /// The game on the state's numbers for the game boards (lane 9).
    tally: super::charts::Tally,
    /// A final at a neutral site.
    neutral: bool,
    /// The world reader's game log: the game's row, packed where the game
    /// was played, when a log is open, and its situation totals (for it or
    /// the trial game log).
    log: Option<Vec<u8>>,
    situ: Option<super::game_log::GameSitu>,
    /// The Data section's tallies (lane NB1): the game's facts and boxes.
    data: Option<super::tally::games::Part>,
    /// Growth from results: each man's evidence, and who he is (person,
    /// and his school when it's yours, for the news).
    #[allow(clippy::type_complexity)]
    results: Option<(HashMap<u32, crate::results::Man>, HashMap<u32, (usize, Option<super::stories::TeamKey>)>)>,
    /// The men thrown out for a flagrant hit (coach fire, item 4).
    ejected: Vec<crate::game::stats::HitFlag>,
    /// Each side's quarterbacks, for who has the job after a benching.
    qbs: [super::qb_job::Day; 2],
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct HsSeasonState {
    pub states: Vec<StateSeason>,
    pub results: Vec<TeamResult>,
    pub(crate) groups: Vec<Group>,
    /// Strength lost each week (regular weeks then playoff rounds) to
    /// starters out for grades, by school.
    out: HashMap<usize, Vec<f64>>,
    /// Each school's homecoming and senior night (A31).
    pub marks: Vec<Option<(Date, Date)>>,
    /// The new class of 14-year-olds arrives (before the earliest season).
    pub class_day: Date,
    /// Level ratings and teaching credit, once every state has developed.
    pub ratings_day: Date,
    rated: bool,
    /// This season's games run on the match engine (section 8, choice 2).
    pub on_engine: bool,
    /// The weeks each player misses for grades, as bits (regular weeks then
    /// playoff rounds), by person; a part-season transfer's sit weeks too.
    pub(crate) grade_weeks: HashMap<usize, u32>,
    /// Of those, the weeks a transfer sits (minor bug B21), so the status
    /// line tells the two apart.
    #[serde(default)]
    sat_weeks: HashMap<usize, u32>,
    /// The season's lines so far, by person.
    book: IdMap<HsAcc>,
    /// Each school's district this season (U-d), by school id.
    #[serde(default)]
    district: Vec<u32>,
    /// The regular season's results so far, (winner, loser), for the
    /// states' playoff ratings (U-d).
    #[serde(default)]
    pub(crate) played: Vec<(u32, u32)>,
    /// The playoff brackets, by state as each state's field is set (U-d).
    #[serde(default)]
    pub(crate) brackets: Vec<super::hs_playoffs::Bracket>,
    /// The districts as drawn, school ids in their round-robin order
    /// (update 2, lane 6): the cycle's second year plays the same ones.
    #[serde(default)]
    district_lists: Vec<Vec<u32>>,
    /// The playoff games played so far: (round, host, visitor, winner), for
    /// every school's schedule page (update 2, lane 6).
    #[serde(default)]
    playoff_games: Vec<(u8, u32, u32, u32)>,
}

impl HsSeasonState {
    /// The regular season's results so far among the schools `keep` picks:
    /// (winner, loser) (the schedule page, update 2, lane 6).
    pub(crate) fn winners(&self, keep: &dyn Fn(usize) -> bool) -> HashSet<(u32, u32)> {
        self.played.iter().copied().filter(|&(a, _)| keep(a as usize)).collect()
    }

    /// A school's playoff games so far: (round, host, visitor, winner).
    pub(crate) fn playoff_games_of(&self, h: usize) -> Vec<(usize, usize, usize, usize)> {
        let t = h as u32;
        self.playoff_games
            .iter()
            .filter(|g| g.1 == t || g.2 == t)
            .map(|g| (g.0 as usize, g.1 as usize, g.2 as usize, g.3 as usize))
            .collect()
    }

    /// A district's standing as the playoffs read it (`hs_playoffs::build`):
    /// district record, then the state's own rating, then the school.
    pub(crate) fn district_order(&self, w: &World, state: usize, mut members: Vec<usize>) -> Vec<usize> {
        let f = super::hs_playoffs::format(&w.states[state].code);
        let opps = super::hs_playoffs::opponents(w.high_schools.len(), &self.played);
        let rating: HashMap<usize, f64> =
            members.iter().map(|&h| (h, super::hs_playoffs::rate(f.rating, h, &opps, &self.results))).collect();
        let rec = |h: usize| self.results.get(h).map_or(0, |r| r.conf_wins as i64 - r.conf_losses as i64);
        members.sort_by(|&a, &b| rec(b).cmp(&rec(a)).then(rating[&b].same_cmp(&rating[&a])).then(a.cmp(&b)));
        members
    }

    /// Every school's regular-season games in a state, (home, away), in one
    /// pass over its groups.
    pub(crate) fn fixtures_by_school(&self, state: usize) -> HashMap<usize, Vec<(usize, usize)>> {
        let n = self.states.get(state).map_or(0, |s| s.weeks.len());
        let mut out: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
        for g in self.groups.iter().filter(|g| g.state == state) {
            for week in g.schedule.iter().take(n) {
                for &(a, b) in week {
                    out.entry(a).or_default().push((a, b));
                    out.entry(b).or_default().push((a, b));
                }
            }
        }
        out
    }

    /// Each school's record going into each regular-season week of a state
    /// (the schedule page, update 2, lane 6): school to (wins, losses)
    /// before week k, and after the last week at the end.
    pub(crate) fn records_by_week(&self, state: usize) -> HashMap<usize, Vec<(u32, u32)>> {
        let won: HashSet<(u32, u32)> = self.played.iter().copied().collect();
        let n = self.states.get(state).map_or(0, |s| s.weeks.len());
        let mut out: HashMap<usize, Vec<(u32, u32)>> = HashMap::new();
        for g in self.groups.iter().filter(|g| g.state == state) {
            for &s in &g.schools {
                out.entry(s).or_insert_with(|| vec![(0, 0); n + 1]);
            }
        }
        for g in self.groups.iter().filter(|g| g.state == state) {
            for (k, week) in g.schedule.iter().enumerate().take(n) {
                for &(h, a) in week {
                    let (x, y) = (h as u32, a as u32);
                    let winner = if won.contains(&(x, y)) {
                        h
                    } else if won.contains(&(y, x)) {
                        a
                    } else {
                        continue;
                    };
                    let loser = if winner == h { a } else { h };
                    for (t, win) in [(winner, true), (loser, false)] {
                        let v = out.entry(t).or_insert_with(|| vec![(0, 0); n + 1]);
                        for r in v.iter_mut().skip(k + 1) {
                            if win {
                                r.0 += 1;
                            } else {
                                r.1 += 1;
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// A state's games in regular week `k`: (home, away).
    pub(crate) fn week_games(&self, state: usize, k: usize) -> impl Iterator<Item = &(usize, usize)> {
        self.groups.iter().filter(move |g| g.state == state).filter_map(move |g| g.schedule.get(k)).flatten()
    }

    /// A school's district this season, if it has one.
    pub(crate) fn district_of(&self, h: usize) -> Option<u32> {
        self.district.get(h).copied().filter(|&d| d != super::hs_playoffs::NONE)
    }
}

/// Whether a season's high school games run on the match engine: every
/// season of a live save (the start year on), and the history's last
/// `hs_engine_years`. `engine_from`, the quick-check knob, holds back every
/// level alike, live seasons included.
pub(crate) fn hs_on_engine(w: &World, year: i32) -> bool {
    let start = w.options.start_year;
    let from = w.options.hs_engine_years.map_or(start, |n| start - n as i32);
    year >= from && w.options.engine_from.is_none_or(|e| year >= e)
}

/// A 2026 date shifted to `year` by the anchor it follows (Labor Day for
/// season starts, Thanksgiving for playoffs and finals), so the weekday stays.
fn shifted(m: u32, d: u32, year: i32, anchor: fn(i32) -> Date) -> Date {
    anchor(year).add(anchor(2026).days_to(Date::ymd(2026, m, d)))
}

/// The year's dates for each state.
fn state_dates(w: &World, year: i32) -> Vec<StateSeason> {
    w.states
        .iter()
        .map(|st| {
            let c = hs_calendar(&st.code);
            let start = shifted(c.start.0, c.start.1, year, labor_day);
            let playoffs = shifted(c.playoffs.0, c.playoffs.1, year, thanksgiving);
            let finals = shifted(c.finals.0, c.finals.1, year, thanksgiving);
            let room = (start.days_to(playoffs) / 7).max(1) as usize;
            let games = (c.games as usize).min(room);
            // Bye weeks go in the middle of the season.
            let byes = room - games;
            let mut weeks = Vec::with_capacity(games);
            let mut k = 0;
            let mut skipped = 0;
            while weeks.len() < games {
                let mid = games / 2 + skipped;
                if skipped < byes && k == mid {
                    skipped += 1;
                } else {
                    weeks.push(start.add(7 * k as i32));
                }
                k += 1;
            }
            // One round a week (part B 12): the weeks between the first
            // round and the final, the final on its own day.
            let span = ((playoffs.days_to(finals) + 3) / 7).max(1);
            let mut rounds: Vec<Date> = (0..span).map(|k| playoffs.add(7 * k)).collect();
            rounds.push(finals);
            StateSeason {
                start,
                finals,
                weeks,
                rounds,
                developed: false,
                done: false,
                men: None,
                later: Vec::new(),
                moved: Vec::new(),
            }
        })
        .collect()
}

/// A new football year: every state's dates and its weekly schedules, built
/// in February from the rosters of the day.
pub(crate) fn new_season(w: &World) -> HsSeasonState {
    let year = w.year;
    let states = state_dates(w, year);
    let seed = w.options.seed as u64 ^ (year as u64) << 32 ^ 0x4853;
    let cycle_seed = w.options.seed as u64 ^ (cycle_start(year) as u64) << 32 ^ 0x4853;
    let mut by: std::collections::BTreeMap<(usize, u32), Vec<usize>> = std::collections::BTreeMap::new();
    for s in &w.high_schools {
        by.entry((s.state, s.classification)).or_default().push(s.id);
    }
    // Groups come out by state, then classification.
    let mut groups: Vec<Group> = by
        .into_iter()
        .map(|((state, class), schools)| Group {
            state,
            class,
            schools,
            schedule: vec![Vec::new(); states[state].weeks.len()],
        })
        .collect();
    let mut marks = vec![None; w.high_schools.len()];
    let mut district = vec![super::hs_playoffs::NONE; w.high_schools.len()];
    let mut n_districts = 0u32;
    // The cycle's second year plays the districts its first year drew.
    let kept: &[Vec<u32>] = match w.hs_season.as_ref() {
        Some(h) if year != cycle_start(year) => &h.district_lists,
        _ => &[],
    };
    let mut district_lists: Vec<Vec<u32>> = Vec::new();
    let mut first = 0;
    while first < groups.len() {
        let state = groups[first].state;
        let end = first + groups[first..].iter().take_while(|g| g.state == state).count();
        let n_weeks = states[state].weeks.len();
        let classes: Vec<(u32, &[usize])> =
            groups[first..end].iter().map(|g| (g.class, g.schools.as_slice())).collect();
        let area = |id: usize| w.high_schools[id].area;
        let power = |id: usize| {
            let h = &w.high_schools[id];
            (h.prestige, h.private && h.is_powerhouse())
        };
        // Districts hold for a two-year cycle (update 2, lane 6): the same
        // schools both years, home and away swapped in the second.
        let cycle = (cycle_seed ^ (state as u64) << 8, year != cycle_start(year));
        let in_state = |id: u32| w.high_schools.get(id as usize).is_some_and(|s| s.state == state);
        let fixed: Vec<Vec<usize>> = kept
            .iter()
            .filter(|d| d.first().is_some_and(|&x| in_state(x)))
            .map(|d| d.iter().map(|&x| x as usize).collect())
            .collect();
        let (weeks, districts) = state_schedule(
            &classes,
            &area,
            &power,
            n_weeks,
            seed ^ (state as u64) << 8,
            cycle,
            (!fixed.is_empty()).then_some(fixed.as_slice()),
        );
        for d in districts {
            for &h in &d {
                district[h] = n_districts;
            }
            n_districts += 1;
            district_lists.push(d.into_iter().map(|h| h as u32).collect());
        }
        // Each game is filed under the home team's classification.
        let mut home_days: Vec<(usize, Date)> = Vec::new();
        for (k, games) in weeks.into_iter().enumerate() {
            for (h, a) in games {
                let class = w.high_schools[h].classification;
                let g = first + groups[first..end].iter().position(|g| g.class == class).unwrap_or(0);
                groups[g].schedule[k].push((h, a));
                home_days.push((h, states[state].weeks[k]));
            }
        }
        // Homecoming: the home game nearest midseason; senior night: the last home game.
        home_days.sort_by_key(|&(h, d)| (h, d));
        let mid = states[state].weeks[n_weeks / 2];
        for days in home_days.chunk_by(|a, b| a.0 == b.0) {
            let hc = days.iter().map(|x| x.1).min_by_key(|d| d.days_to(mid).abs()).unwrap();
            let sn = days.last().unwrap().1;
            marks[days[0].0] = Some((hc, sn));
        }
        first = end;
    }
    let earliest = states.iter().map(|s| s.start).min().unwrap_or(w.dates.hs_school_start);
    let latest = states.iter().map(|s| s.start).max().unwrap_or(w.dates.hs_school_start);
    HsSeasonState {
        states,
        results: vec![TeamResult::default(); w.high_schools.len()],
        groups,
        out: HashMap::new(),
        marks,
        class_day: class_day(w.dates.hs_school_start, earliest),
        ratings_day: latest.add(1),
        rated: false,
        on_engine: hs_on_engine(w, year),
        grade_weeks: HashMap::new(),
        sat_weeks: HashMap::new(),
        book: IdMap::new(),
        district,
        played: Vec::new(),
        brackets: Vec::new(),
        district_lists,
        playoff_games: Vec::new(),
    }
}

/// Shuffles a week's schedule may try before it settles for byes or extra
/// games outside the classification.
const SCHEDULE_TRIES: u64 = 8;

/// Prestige from which a program schedules up (A11): the states' named
/// powerhouses (0.8 and up) and the strongest generated programs (they top
/// out at 0.72; proposed, not confirmed).
const BIG_NAME: f64 = 0.6;

/// The first season of a district cycle: states realign every two years,
/// for the even year and the next (Texas's UIL each February of an even
/// year; update 2, lane 6, proposed, not confirmed for every state).
pub fn cycle_start(year: i32) -> i32 {
    year - year.rem_euclid(2)
}

/// About how many schools make a district (part B 40; real districts run
/// about 5 to 8; proposed, not confirmed: 7, fewer when the season is short).
const DISTRICT_SIZE: usize = 7;

/// Each week's games (home, away), by week.
type WeekPairs = Vec<Vec<(usize, usize)>>;

/// A state's regular season, week by week, as (home, away) games, from its
/// classifications (class number and schools) and each school's area (part
/// B 40). Each classification splits into districts of nearby schools
/// (sorted by area), which play a round robin in the season's last weeks.
/// The first weeks are non-district games, against a school not met yet
/// from the same area first, then a similar classification. A school with a
/// district bye plays another school with one. Two schools never meet twice
/// in a regular season; a playoff rematch is fine. Also returns the
/// districts, as school ids.
///
/// A11, the dynasty leveler: strong programs schedule up, as real ones do.
/// A state's private powerhouses play in one league of their own when there
/// are three or more (California's Trinity League, the Catholic leagues),
/// whatever their class. And a program with a big name (`power`: prestige,
/// and whether it is a private powerhouse) books its non-district games
/// against the biggest names in the state that are free, not the school
/// down the road, so the best teams meet every year.
///
/// `cycle`: the district cycle's own seed, so the districts hold for both
/// of its years, and whether this is its second year (home and away swap).
/// `fixed`: the districts the cycle's first year drew (school ids in their
/// round-robin order), played again in its second year whatever the weeks
/// or the programs' standing now; a school new since gets placed as usual.
pub(crate) fn state_schedule(
    classes: &[(u32, &[usize])],
    area: &dyn Fn(usize) -> usize,
    power: &dyn Fn(usize) -> (f64, bool),
    n_weeks: usize,
    seed: u64,
    cycle: (u64, bool),
    fixed: Option<&[Vec<usize>]>,
) -> (WeekPairs, Vec<Vec<usize>>) {
    const FREE: usize = usize::MAX;
    let ids: Vec<usize> = classes.iter().flat_map(|c| c.1.iter().copied()).collect();
    let class_of: Vec<u32> = classes.iter().flat_map(|c| std::iter::repeat_n(c.0, c.1.len())).collect();
    let area_of: Vec<usize> = ids.iter().map(|&id| area(id)).collect();
    let n = ids.len();
    // --- Districts: nearby schools of one classification ---------------------------
    let size = DISTRICT_SIZE.min(n_weeks.saturating_sub(2)).max(2);
    let mut district = vec![FREE; n];
    let mut districts: Vec<Vec<usize>> = Vec::new();
    let prestige: Vec<f64> = ids.iter().map(|&id| power(id).0).collect();
    // The cycle's districts as drawn in its first year.
    if let Some(lists) = fixed {
        let at: HashMap<usize, usize> = ids.iter().enumerate().map(|(i, &id)| (id, i)).collect();
        for list in lists {
            let part: Vec<usize> = list.iter().filter_map(|id| at.get(id).copied()).collect();
            if part.is_empty() {
                continue;
            }
            for &i in &part {
                district[i] = districts.len();
            }
            districts.push(part);
        }
    }
    // The private powerhouses' league (A11).
    let mut league: Vec<usize> = (0..n).filter(|&i| power(ids[i]).1 && district[i] == FREE).collect();
    if fixed.is_none() && league.len() >= 3 {
        league.sort_by(|&a, &b| prestige[b].same_cmp(&prestige[a]).then(a.cmp(&b)));
        league.truncate(size.max(3));
        for &i in &league {
            district[i] = districts.len();
        }
        districts.push(league);
    }
    let mut at = 0;
    for c in classes {
        let mut idx: Vec<usize> = (at..at + c.1.len()).filter(|&i| district[i] == FREE).collect();
        at += c.1.len();
        if idx.is_empty() {
            continue;
        }
        idx.sort_by(|&a, &b| {
            area_of[a].cmp(&area_of[b]).then(
                key_uniform(cycle.0 ^ 0xD15, ids[a] as u64).same_cmp(&key_uniform(cycle.0 ^ 0xD15, ids[b] as u64)),
            )
        });
        let k = idx.len().div_ceil(size).max(1);
        for j in 0..k {
            let part: Vec<usize> = idx[j * idx.len() / k..(j + 1) * idx.len() / k].to_vec();
            for &i in &part {
                district[i] = districts.len();
            }
            districts.push(part);
        }
    }
    // Round robins by the circle method: a phantom school gives the byes.
    let rounds_of = |m: usize| if m.is_multiple_of(2) { m.saturating_sub(1) } else { m };
    let d_weeks = districts.iter().map(|d| rounds_of(d.len())).max().unwrap_or(0).min(n_weeks);
    let mut weeks: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n_weeks];
    let mut met: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut busy: Vec<Vec<bool>> = vec![vec![false; n]; n_weeks];
    for d in &districts {
        let mut ring: Vec<usize> = d.clone();
        if ring.len() % 2 == 1 {
            ring.push(FREE);
        }
        let m = ring.len();
        for r in 0..rounds_of(d.len()).min(d_weeks) {
            let wk = n_weeks - d_weeks + r;
            for x in 0..m / 2 {
                let (a, b) = (ring[x], ring[m - 1 - x]);
                if a != FREE && b != FREE {
                    weeks[wk].push((a, b));
                    met[a].push(b);
                    met[b].push(a);
                    busy[wk][a] = true;
                    busy[wk][b] = true;
                }
            }
            // Rotate all but the first.
            let last = ring.pop().unwrap();
            ring.insert(1, last);
        }
    }
    // --- Everything else: non-district weeks and district byes -------------------
    for k in 0..n_weeks {
        let mut best: (usize, Vec<(usize, usize)>) = (usize::MAX, Vec::new());
        for t in 0..SCHEDULE_TRIES {
            let key = seed ^ (k as u64) << 20 ^ t << 48;
            let mut order: Vec<usize> = (0..n).filter(|&a| !busy[k][a]).collect();
            let shuffle: Vec<f64> = ids.iter().map(|&id| key_uniform(key, id as u64)).collect();
            order.sort_by(|&a, &b| area_of[a].cmp(&area_of[b]).then(shuffle[a].same_cmp(&shuffle[b])));
            // The big names book first (A11).
            let (mut big, rest): (Vec<usize>, Vec<usize>) = order.iter().partition(|&&a| prestige[a] >= BIG_NAME);
            big.sort_by(|&a, &b| prestige[b].same_cmp(&prestige[a]).then(shuffle[a].same_cmp(&shuffle[b])));
            big.extend(rest);
            let order = big;
            let mut partner = vec![FREE; n];
            let mut pairs: Vec<(usize, usize)> = Vec::new();
            for (x, &a) in order.iter().enumerate() {
                if partner[a] != FREE {
                    continue;
                }
                // The same area first, then the closest classification;
                // the order is by area, so the nearby schools come next.
                let open = |b: &&usize| partner[**b] == FREE && !met[a].contains(*b) && district[**b] != district[a];
                let rank = |b: &&usize| ((area_of[**b] != area_of[a]) as u32, class_of[**b].abs_diff(class_of[a]));
                // A big name books the biggest free name in the state.
                let b = if prestige[a] >= BIG_NAME {
                    order[x + 1..]
                        .iter()
                        .filter(open)
                        .max_by(|&&p, &&q| prestige[p].same_cmp(&prestige[q]).then(shuffle[q].same_cmp(&shuffle[p])))
                } else {
                    let near = order[x + 1..].iter().take(200).filter(open).min_by_key(rank);
                    near.or_else(|| order[x + 1..].iter().filter(open).min_by_key(rank))
                };
                if let Some(&b) = b {
                    (partner[a], partner[b]) = (b, a);
                    pairs.push((a, b));
                }
            }
            let left = order.len() - 2 * pairs.len();
            if left < best.0 {
                best = (left, pairs);
            }
            if best.0 <= order.len() % 2 {
                break;
            }
        }
        for &(a, b) in &best.1 {
            met[a].push(b);
            met[b].push(a);
            weeks[k].push((a, b));
        }
    }
    // Home and away: a district game by its round (so the second year swaps
    // each pairing even when the season's weeks moved), the rest by week.
    let first_round = n_weeks - d_weeks;
    let weeks = weeks
        .into_iter()
        .enumerate()
        .map(|(k, pairs)| {
            pairs
                .into_iter()
                .map(|(a, b)| {
                    let same = district[a] != FREE && district[a] == district[b] && k >= first_round;
                    let even = if same { (k - first_round).is_multiple_of(2) } else { k.is_multiple_of(2) };
                    if even != cycle.1 { (ids[a], ids[b]) } else { (ids[b], ids[a]) }
                })
                .collect()
        })
        .collect();
    (weeks, districts.into_iter().map(|d| d.into_iter().map(|i| ids[i]).collect()).collect())
}

/// A school that opens after the year's season was drawn (SK68, a ground
/// zero start): the season is drawn again with it while no state has
/// started; later it sits out until next season.
pub(crate) fn add_school(w: &mut World, h: usize) {
    let Some(hs) = w.hs_season.as_ref() else { return };
    if hs.states.iter().all(|s| !s.developed && !s.done) && hs.played.is_empty() {
        w.hs_season = Some(new_season(w));
        return;
    }
    let hs = w.hs_season.as_mut().unwrap();
    hs.results.resize(h + 1, TeamResult::default());
    hs.marks.resize(h + 1, None);
    hs.district.resize(h + 1, super::hs_playoffs::NONE);
}

/// The high school day.
/// The day minute (`calendar::zone`) a state's games end: 7 PM local
/// kickoffs about two and a half hours long (proposed, not confirmed).
pub(crate) fn state_final(w: &World, s: usize, d: Date) -> u16 {
    let behind = crate::calendar::Zone::of_state(&w.states[s].code).behind(d) as u16;
    crate::calendar::zone::et(19, 0) + 60 * behind + super::clock::hour::HS_GAME
}

/// Whether state `s` plays on `d` (a week, a playoff round or the finals).
fn plays_on(st: &StateSeason, d: Date) -> bool {
    !st.done
        && (st.weeks.contains(&d)
            || st.rounds.contains(&d)
            || st.finals == d
            || st.later.iter().any(|x| x.on == Some(d)))
}

/// The final whistles of the day's high school games, by state.
pub(crate) fn final_whistles(w: &World, d: Date) -> Vec<u16> {
    let Some(hs) = w.hs_season.as_ref() else { return Vec::new() };
    hs.states.iter().enumerate().filter(|(_, st)| plays_on(st, d)).map(|(s, _)| state_final(w, s, d)).collect()
}

/// The states whose games end at day minute `t`: their weeks, playoff
/// rounds and finals.
pub(crate) fn games_at(w: &mut World, d: Date, t: u16) {
    let Some(hs) = w.hs_season.as_ref() else { return };
    let now: Vec<usize> =
        (0..hs.states.len()).filter(|&s| plays_on(&hs.states[s], d) && state_final(w, s, d) == t).collect();
    let mut played = Played::default();
    for (n, &s) in now.iter().enumerate() {
        if !played.holds(s) {
            super::clock::timed("hs play", || played.play(w, &now[n..], d));
        }
        let st = w.hs_season.as_ref().unwrap().states[s].clone();
        for k in st.weeks_on(d) {
            super::clock::timed("hs week", || play_week(w, s, k, d, &mut played));
        }
        if let Some(r) = st.rounds.iter().position(|&x| x == d) {
            super::clock::timed("hs playoffs", || play_round(w, s, r, d, &mut played));
        }
        if d == st.finals {
            super::clock::timed("hs finish", || finish_state(w, s, d));
        }
    }
}

/// A state's engine games on one day: a regular week, or a playoff round.
struct Bill {
    state: usize,
    /// Regular weeks, then playoff rounds.
    week: usize,
    /// Home, away and the game's key.
    games: Vec<(usize, usize, u64)>,
    /// The state's weather (a final at a neutral site plays in it).
    wx: crate::calendar::weather::Weather,
    final_game: bool,
    seed: u64,
}

/// A high school engine game, or a forfeit: whether the home side wins it.
type HsGame = Result<HsPlayed, bool>;

/// Games enough to play at once: a few hundred keep every core busy to the
/// last one (a big state plays more on its own), and the games held until
/// they are filed stay few.
const AT_ONCE: usize = 400;

/// The engine games of states whose final whistles blow together, played
/// side by side and held until each state files its own. A game reads only
/// its two schools and its state, which no other state's results change,
/// so it is the same game played before them.
#[derive(Default)]
struct Played {
    states: Vec<usize>,
    games: Vec<(usize, usize, Vec<HsGame>)>,
}

impl Played {
    fn holds(&self, s: usize) -> bool {
        self.states.contains(&s)
    }

    /// Plays the first of `states` and as many after it as make a batch.
    fn play(&mut self, w: &World, states: &[usize], d: Date) {
        *self = Played::default();
        let mut bills: Vec<Bill> = Vec::new();
        for &s in states {
            self.states.push(s);
            bills.extend(week_bills(w, s, d));
            bills.extend(round_bill(w, s, d));
            if bills.iter().map(|b| b.games.len()).sum::<usize>() >= AT_ONCE {
                break;
            }
        }
        let played = play_bills(w, &bills, d);
        self.games = bills.iter().map(|b| (b.state, b.week)).zip(played).map(|((s, k), g)| (s, k, g)).collect();
    }

    /// State `s`'s games of week `week`, once.
    fn take(&mut self, s: usize, week: usize) -> Option<Vec<HsGame>> {
        let at = self.games.iter().position(|x| (x.0, x.1) == (s, week))?;
        Some(self.games.swap_remove(at).2)
    }
}

/// 5:00 AM: the new class arrives on its day.
pub(crate) fn dawn(w: &mut World, d: Date) {
    let Some(hs) = w.hs_season.as_ref() else { return };
    if d == hs.class_day {
        super::clock::timed("hs class", || {
            w.add_class();
            w.rebuild_rosters();
            // New schools take their zones' players (SK68).
            if super::new_teams::school::class_day(w) {
                w.rebuild_rosters();
            }
            // The boarding academies take their freshmen (minor bug 126).
            super::recruiting::boarding_freshmen(w);
            w.rebuild_rosters();
        });
    }
}

/// Office hours: the states' seasons start, polls, brackets, ratings and
/// the year's other high school days.
pub(crate) fn office(w: &mut World, d: Date) {
    let Some(_) = w.hs_season.as_ref() else { return };
    let n_states = w.states.len();
    for s in 0..n_states {
        let st = w.hs_season.as_ref().unwrap().states[s].clone();
        if st.done {
            continue;
        }
        if d == st.start.add(-1) && !st.developed {
            heat_days(w, s, st.start);
            super::clock::timed("hs start", || start_state(w, s));
            poll(w, s, d, "Preseason");
        }
        // The grade checks come the day after a week's games, for the next.
        if st.developed {
            let days = st.weeks.iter().chain(&st.rounds);
            for (k, _) in days.enumerate().filter(|(_, g)| g.add(1) == d) {
                super::clock::timed("hs grades", || grade_check(w, s, k + 1));
            }
        }
        if st.weeks.iter().any(|&g| g.add(3) == d) {
            super::clock::timed("hs film", || show(w, s));
            super::clock::timed("hs poll", || poll(w, s, d, "Weekly"));
        }
        if d == st.rounds[0] {
            seed_playoffs(w, s);
        }
    }
    let hs = w.hs_season.as_ref().unwrap();
    if d == hs.ratings_day && !hs.rated {
        super::clock::timed("hs ratings", || {
            season::attach_level_ratings(w);
            super::staff::credit_teaching(w);
        });
        w.hs_season.as_mut().unwrap().rated = true;
    }
    // SAT and ACT Saturdays (A30).
    let (y, m, _) = d.parts();
    if d.weekday() == Weekday::Sat
        && SAT_DATES
            .iter()
            .chain(ACT_DATES.iter())
            .any(|&(mm, n)| mm == m && Date::nth_weekday(y, mm, Weekday::Sat, n) == d)
    {
        super::clock::timed("hs tests", || test_day(w, d));
    }
    // High school spring ball in the states that have it (T4.1): notices
    // early in May, the step by the end of it.
    if (m, d.day()) == (5, 1) {
        super::clock::timed("hs spring", || spring_notices_hs(w, d));
    }
    if d == Date::last_weekday(y, 5, Weekday::Fri) {
        super::clock::timed("hs spring", || spring_jumps_hs(w, d));
    }
    // State all-star games for the graduating seniors, late May.
    if d == Date::last_weekday(y, 5, Weekday::Sat) {
        super::clock::timed("hs allstars", || state_all_stars(w, d));
    }
}

/// Heat on August practice days (A35, A36): in the states with a heat rule,
/// a practice day with a heat index of 104 F or more at 3pm is cut or moved
/// indoors. Logged; the step on players waits for training (section 6b).
fn heat_days(w: &mut World, s: usize, start: Date) {
    let c = hs_calendar(&w.states[s].code);
    if !c.heat_rule {
        return;
    }
    let code = w.states[s].code.clone();
    let mut d = Date::ymd(start.year(), 8, 1).min(start.add(-21));
    let mut days = 0;
    while d < start {
        if d.weekday() != Weekday::Sun && weather_at(w.options.seed as u64, s, &code, d, 15).heat_index() >= 104.0 {
            days += 1;
        }
        d = d.add(1);
    }
    w.log.heat_limited_days += days;
}

/// A state's season starts: staffs set positions and depth charts, the
/// year's development lands, team strength is read, and last semester's
/// grades are checked where they decide (`grade_check`).
fn start_state(w: &mut World, s: usize) {
    let schools: Vec<usize> = w.states[s].schools.clone();
    // Boys the association rules out into this season sit its share of it
    // (infractions lane IF7).
    super::infractions::association::season_sits(w, s);
    // The state's players, read from its schools' rosters (rebuilt on the
    // class day, before any state starts).
    let mut who = vec![false; w.people.len()];
    for &h in &schools {
        for &i in &w.high_schools[h].roster {
            let p = &w.people[i];
            who[i] = p.stage == Stage::HighSchool && p.school_age() > 14;
        }
    }
    super::clock::timed("hs reconsider", || season::reconsider_positions(w, &who));
    let mut roles = super::clock::timed("hs roles", || season::hs_roles(w, &schools));
    // Your JV and freshman players get their own squad's game reps (lane 10).
    super::front_office::school::squad_roles(w, &mut roles);
    super::clock::timed("hs mood", || super::people::hs_camp_mood(w, &schools, &roles));
    // A transfer whose state sits part of a season (minor bug B21), read
    // before the year's development clears his sit.
    let part: HashMap<usize, f64> = schools
        .iter()
        .flat_map(|&h| w.high_schools[h].roster.iter().copied())
        .filter(|&i| {
            let p = &w.people[i];
            p.sit_out > 0.0 && p.sit_out < 1.0 && season::transfer_sits(w.options.seed as u64, w.year as u64, p)
        })
        .map(|i| (i, w.people[i].sit_out))
        .collect();
    super::clock::timed("hs develop", || season::develop(w, &roles));
    // On a season the engine plays his row counts the Fridays he really
    // misses hurt, game by game, and a major camp injury keeps him out of
    // the games it costs (minor bug 315).
    if w.hs_season.as_ref().is_some_and(|hs| hs.on_engine) {
        let fridays = w.hs_season.as_ref().unwrap().states[s].weeks.clone();
        let seat = w.seat_school();
        for &(i, _) in &roles {
            let p = &w.people[i];
            let Some(h) = p.player.history.last() else { continue };
            if p.stage != Stage::HighSchool || h.level != crate::player::Level::HS {
                continue;
            }
            let n = (h.games_missed as usize).max(1);
            let last = fridays.get(n - 1).or(fridays.last()).copied();
            let yours = seat.is_some_and(|x| w.high_schools[x].roster.contains(&i));
            season::camp_injury(w, i, last, yours);
        }
    }
    let people = &w.people;
    let mut res: Vec<(usize, TeamResult)> = Vec::with_capacity(schools.len());
    for &h in &schools {
        let (strength, preseason, incidents) = season::team_strength(&w.high_schools[h].roster, people);
        res.push((
            h,
            TeamResult {
                strength,
                preseason,
                incidents,
                roster: w.high_schools[h].roster.len() as u32,
                ..Default::default()
            },
        ));
    }
    let st = w.hs_season.as_ref().unwrap().states[s].clone();
    let n_weeks = st.weeks.len() + st.rounds.len();
    let mut out: HashMap<usize, Vec<f64>> = HashMap::new();
    let mut grade_weeks: HashMap<usize, u32> = HashMap::new();
    let mut sat_weeks: HashMap<usize, u32> = HashMap::new();
    for &h in &schools {
        let starters = w.high_schools[h]
            .roster
            .iter()
            .filter(|&&i| {
                let p = &w.people[i];
                p.last_role == Some(PlayingTime::Starter) && !p.player.position.is_specialist()
            })
            .count()
            .max(1);
        for &i in &w.high_schools[h].roster.clone() {
            let p = &w.people[i];
            // A transfer whose state sits part of a season misses its first
            // games (minor bug B21): half of them where the rule says half.
            let sat = match part.get(&i) {
                Some(&share) => {
                    let n = ((share * st.weeks.len() as f64).ceil() as usize).min(st.weeks.len());
                    (1u32 << n) - 1
                }
                None => 0,
            };
            if sat != 0 {
                let n = sat.count_ones();
                let age = p.player.age - 1;
                let starter = p.last_role == Some(PlayingTime::Starter) && !p.player.position.is_specialist();
                if starter {
                    let v = out.entry(h).or_insert_with(|| vec![0.0; n_weeks]);
                    for x in v.iter_mut().take(n as usize) {
                        *x += 8.0 / starters as f64;
                    }
                }
                *grade_weeks.entry(i).or_insert(0) |= sat;
                sat_weeks.insert(i, sat);
                w.people[i].note(format!("At {age} he sat the first {n} games of the season as a transfer."));
            }
        }
    }
    let hs = w.hs_season.as_mut().unwrap();
    for (h, r) in res {
        hs.results[h] = r;
    }
    // Head coaches suspended into the season, off the engine.
    let days: Vec<Date> = st.weeks.iter().chain(&st.rounds).copied().collect();
    for &h in &schools {
        let head = w.high_schools[h].coach;
        let v = days.iter().map(|&d| head.is_some_and(|c| w.infractions.held.coach_out(c, d)));
        if v.clone().any(|x| x) {
            let o = out.entry(h).or_insert_with(|| vec![0.0; n_weeks]);
            for (x, gone) in o.iter_mut().zip(v) {
                *x += if gone { super::infractions::association::HEAD_WORTH } else { 0.0 };
            }
        }
    }
    hs.out.extend(out);
    hs.grade_weeks.extend(grade_weeks);
    hs.sat_weeks.extend(sat_weeks);
    hs.states[s].developed = true;
    // Where last semester's grades decide, they do so now.
    grade_check(w, s, 0);
    // And the credits a boy lost for missing class. Texas looks again on
    // the first report card.
    let first = if w.states[s].code == "TX" { TEXAS_REPORT } else { n_weeks };
    let all = if first >= 32 { u32::MAX } else { (1u32 << first) - 1 };
    let short = super::classes::school::credit::opening(w, s);
    let sat = sit_for_school(w, n_weeks, short.into_iter().map(|(h, i, why)| (h, i, all, why)).collect());
    w.log.hs_credit_outs += sat;
    let hs = w.hs_season.as_mut().unwrap();
    // The state's own typical men, once its rosters and grades are set.
    if hs.on_engine {
        let men = state_men(w, s);
        w.hs_season.as_mut().unwrap().states[s].men = men;
    }
}

/// A state's own typical men this season (realism audit, the run lean):
/// the men its schools would dress for the first week at the roster lean's
/// slots, averaged over the state (`game::league_men`). None for a state
/// with no team.
fn state_men(w: &World, s: usize) -> Option<std::sync::Arc<crate::game::roster_fit::LeagueMen>> {
    let level = crate::player::Level::HS;
    let mut sum = crate::game::roster_fit::LeagueSum::default();
    // A batch of schools at a time, so a state of a thousand schools never
    // holds every team at once.
    for batch in w.states[s].schools.chunks(64) {
        let teams: Vec<GameTeam> = batch.par_iter().filter_map(|&h| hs_team(w, h, 0).map(|t| t.0)).collect();
        let refs: Vec<&GameTeam> = teams.iter().collect();
        crate::game::flow::league_add(&mut sum, &refs, level);
    }
    (sum.teams() > 0).then(|| std::sync::Arc::new(sum.finish(level)))
}

/// A save from before the states' typical men (the run lean) works out
/// each state's whose season is under way, the first morning it plays on.
pub(crate) fn ensure_men(w: &mut World) {
    let Some(hs) = w.hs_season.as_ref() else { return };
    if !hs.on_engine {
        return;
    }
    let todo: Vec<usize> = (0..hs.states.len())
        .filter(|&s| hs.states[s].developed && !hs.states[s].done && hs.states[s].men.is_none())
        .collect();
    for s in todo {
        let men = state_men(w, s);
        w.hs_season.as_mut().unwrap().states[s].men = men;
    }
}

/// A state's grade check the day after its week before `k` (A29), or the
/// day its season starts for `k` 0: every boy who fails it sits the games
/// it covers. Each is read on the day it comes, from his grades less what
/// the class he skipped cost them (`classes::school::report_card`). Before,
/// a whole season's checks were drawn on its first morning, so nothing a
/// boy did in the fall could cost him a game.
pub(crate) fn grade_check(w: &mut World, s: usize, k: usize) {
    let hs = w.hs_season.as_ref().unwrap();
    let st = &hs.states[s];
    let regular = st.weeks.len();
    let n_weeks = regular + st.rounds.len();
    let check = hs_calendar(&w.states[s].code).grades;
    let Some((covers, tag, share)) = check_at(check, k, n_weeks, regular) else { return };
    let seed = check_seed(w, w.year);
    let last = check == GradeCheck::Semester;
    let world: &World = w;
    let failed: Vec<(usize, usize)> = w.states[s]
        .schools
        .par_iter()
        .flat_map_iter(|&h| world.high_schools[h].roster.iter().map(move |&i| (h, i)))
        .filter(|&(_, i)| {
            let p = &world.people[i];
            let q = failing(p, super::classes::school::report_card(p, last));
            q > 0.0
                && key_uniform(seed ^ tag, p.player.id as u64) < share * q
                && !(last && super::classes::summers::cleared(world, i))
        })
        .collect();
    let rule = match check {
        GradeCheck::SixWeek => "the state's no pass, no play rule",
        GradeCheck::Weekly => "weekly grade checks",
        GradeCheck::NineWeek => "a failing grading period",
        GradeCheck::Semester => "last semester's grades",
    };
    sit_for_school(w, n_weeks, failed.into_iter().map(|(h, i)| (h, i, covers, rule)).collect());
}

/// Sits boys out for school: each at his school, with the weeks as a bit per
/// week and the rule he fell under. Returns how many miss a game they
/// wouldn't have.
fn sit_for_school(w: &mut World, n_weeks: usize, men: Vec<(usize, usize, u32, &'static str)>) -> u32 {
    let mut out = 0;
    let mut starters: HashMap<usize, usize> = HashMap::new();
    for (h, i, covers, rule) in men {
        let p = &w.people[i];
        let starter = p.last_role == Some(PlayingTime::Starter) && !p.player.position.is_specialist();
        let hs = w.hs_season.as_mut().unwrap();
        let sat = hs.sat_weeks.get(&i).copied().unwrap_or(0);
        let mask = hs.grade_weeks.entry(i).or_insert(0);
        // The games he wasn't out of already.
        let new = covers & !*mask;
        *mask |= covers;
        let games = (*mask & !sat).count_ones();
        if new == 0 {
            continue;
        }
        out += 1;
        if starter {
            // A starter out: his backup plays, about 8 points worse.
            let roster = &w.high_schools[h].roster;
            let n = *starters.entry(h).or_insert_with(|| {
                let first =
                    |p: &super::Person| p.last_role == Some(PlayingTime::Starter) && !p.player.position.is_specialist();
                roster.iter().filter(|&&i| first(&w.people[i])).count().max(1)
            });
            let v = hs.out.entry(h).or_insert_with(|| vec![0.0; n_weeks]);
            for (_, x) in v.iter_mut().enumerate().filter(|(j, _)| new >> j & 1 == 1) {
                *x += 8.0 / n as f64;
            }
        }
        let p = &mut w.people[i];
        if p.cal.hs_grade_out == 0 {
            w.log.hs_grade_outs += 1;
        }
        p.cal.hs_grade_out = games;
        if starter {
            let g = if games == 1 { "1 game".to_string() } else { format!("{games} games") };
            // One line a season: a second check he fails moves its count.
            let starts = format!("At {} he was ruled ineligible for ", p.player.age - 1);
            let ends = format!(" under {rule}.");
            p.notes.retain(|x| !(x.starts_with(&starts) && x.ends_with(&ends)));
            p.note(format!("{starts}{g} under {rule}."));
        }
    }
    out
}

/// The week of Texas's first report card.
const TEXAS_REPORT: usize = 4;

/// The check a state holds before week `k` (regular weeks, then playoff
/// rounds), if it holds one: the weeks a failing boy misses, as a bit per
/// week, the tag of its roll and how much of the chance to fail counts.
fn check_at(check: GradeCheck, k: usize, n_weeks: usize, regular: usize) -> Option<(u32, u64, f64)> {
    let all = if n_weeks >= 32 { u32::MAX } else { (1u32 << n_weeks) - 1 };
    match check {
        // Last semester's grades: out for the season, unless summer school
        // fixed them.
        GradeCheck::Semester => (k == 0).then_some((all, 1, 0.4)),
        // Texas: report cards about every six weeks; a failing grade sits
        // him three games.
        GradeCheck::SixWeek => {
            let tag = [(TEXAS_REPORT, 11u64), (10, 12)].into_iter().find(|x| x.0 == k)?.1;
            Some((all & (7 << k), tag, 1.0))
        }
        // A weekly check: a failing week sits the next game.
        GradeCheck::Weekly => (k > 0 && k < n_weeks).then(|| (1 << k, 100 + k as u64, 0.2)),
        // A nine-week grading period: out for the rest of the fall.
        GradeCheck::NineWeek => (k == (regular * 7 / 10).max(1)).then(|| (all & !((1u32 << k) - 1), 3, 1.0)),
    }
}

/// What a fall's grade checks are drawn on.
fn check_seed(w: &World, year: i32) -> u64 {
    w.options.seed as u64 ^ (year as u64) << 28 ^ 0x6772
}

/// The classes a boy failed last spring as his state's check in the fall of
/// `y` will read them, on that check's own draw: none in a state that reads
/// only the fall, 1, or 2 for about one failing boy in three. Summer school
/// starts with these (`classes::summers`).
pub(crate) fn failed_spring(w: &World, i: usize, y: i32) -> u8 {
    let p = &w.people[i];
    let Some(s) = state_of(w, p).and_then(|s| w.states.get(s)) else { return 0 };
    let Some((_, tag, share)) =
        Some(hs_calendar(&s.code).grades).filter(|c| *c == GradeCheck::Semester).and_then(|c| check_at(c, 0, 1, 1))
    else {
        return 0;
    };
    let q = share * failing(p, super::classes::school::report_card(p, true));
    let u = key_uniform(check_seed(w, y) ^ tag, p.player.id as u64);
    u8::from(u < q) + u8::from(u < q / 3.0)
}

/// The chance a boy fails a check at a GPA: it grows below a 2.6 and with a
/// poor work ethic (proposed, not confirmed: 30% a check at a 2.0 GPA).
fn failing(p: &super::Person, gpa: f64) -> f64 {
    clamp(0.5 * (2.6 - gpa), 0.0, 0.6) * clamp(1.0 - 0.04 * (p.player.personality.work_ethic - 10.0), 0.6, 1.4)
}

fn adj(hs: &HsSeasonState, school: usize, week: usize) -> f64 {
    hs.out.get(&school).and_then(|v| v.get(week)).copied().unwrap_or(0.0)
}

/// Each game (winner, loser) as its two teams' players take it
/// (`folk::season_mood`): their season's feel moves with the result against
/// the chance they had.
fn rooms_feel(w: &mut World, games: &[(usize, usize)], playoff: bool) {
    use super::folk::{Team, season_mood};
    let hs = w.hs_season.as_ref().unwrap();
    let felt: Vec<season_mood::Played> = games
        .iter()
        .map(|&(wn, l)| season_mood::Played {
            teams: [wn, l].map(Team::High),
            won: Some(true),
            chance: win_chance(hs.results[wn].strength, hs.results[l].strength, HS_SPREAD, 0.0),
            margin: None,
            big: playoff,
        })
        .collect();
    for g in &felt {
        season_mood::played(w, g, None);
    }
}

/// How a scheduled game goes: off, forfeited by one side, played on the
/// engine or by the stand-in.
#[derive(Clone, Copy, PartialEq)]
enum Fate {
    /// A school with nobody to play for it.
    Off,
    NoContest,
    /// Whether the away side forfeits it, so the home side wins.
    Forfeit(bool),
    Engine,
    StandIn,
}

/// One Friday of a state's regular season, before anybody plays.
struct Friday {
    seed: u64,
    wx: crate::calendar::weather::Weather,
    seat: Option<usize>,
}

/// A scheduled game's key.
fn week_key(h: usize, a: usize) -> u64 {
    (h as u64) << 20 ^ a as u64
}

impl Friday {
    fn of(w: &World, s: usize, k: usize, d: Date) -> Friday {
        // The games in a storm's way were moved or called off on an earlier
        // morning (`storms`).
        let wx = weather_at(w.options.seed as u64, s, &w.states[s].code, d, 19);
        Friday {
            seed: w.options.seed as u64 ^ (w.year as u64) << 24 ^ (k as u64) << 8 ^ 0x6761,
            wx,
            seat: w.seat_school(),
        }
    }

    /// How the game of school `a` at school `h` goes.
    fn fate(&self, hs: &HsSeasonState, h: usize, a: usize) -> Fate {
        let (seed, key) = (self.seed, week_key(h, a));
        if hs.results[h].roster == 0 || hs.results[a].roster == 0 {
            return Fate::Off;
        }
        if key_uniform(seed ^ 0x52, key) < 0.002 {
            return Fate::NoContest;
        }
        // A forfeit (A39): a short roster can't field a team; it counts
        // as a loss. An ineligible boy who played is found after the
        // games he played (`association::found_ineligible`).
        let short = |r: u32| if r < 22 { 0.02 } else { 0.0 };
        if key_uniform(seed ^ 0x53, key) < short(hs.results[h].roster) {
            return Fate::Forfeit(false);
        }
        if key_uniform(seed ^ 0x54, key) < short(hs.results[a].roster) {
            return Fate::Forfeit(true);
        }
        // Your school's games always run on the engine, so you get their
        // game pages.
        if hs.on_engine || self.seat.is_some_and(|x| x == h || x == a) { Fate::Engine } else { Fate::StandIn }
    }
}

/// The engine games of state `s`'s regular season on `d`, a bill for each
/// week they belong to (a storm can put two weeks' games on one day).
fn week_bills(w: &World, s: usize, d: Date) -> Vec<Bill> {
    let Some(hs) = w.hs_season.as_ref() else { return Vec::new() };
    let st = &hs.states[s];
    let bill = |k: usize| {
        let friday = Friday::of(w, s, k, d);
        let games = hs
            .week_games(s, k)
            .filter(|&&(h, a)| st.game_on(k, h, a) == Some(d) && friday.fate(hs, h, a) == Fate::Engine)
            .map(|&(h, a)| (h, a, week_key(h, a)))
            .collect();
        Bill { state: s, week: k, games, wx: friday.wx, final_game: false, seed: friday.seed ^ 0x55 }
    };
    st.weeks_on(d).into_iter().map(bill).collect()
}

/// One Friday of a state's regular season: every classification plays (or
/// the games of week `k` a storm moved to this day).
fn play_week(w: &mut World, s: usize, k: usize, d: Date, played: &mut Played) {
    // The games a suspended head coach misses are his stand-in's (`led`).
    let suspended = super::led::kickoff(w, crate::calendar::Level::HighSchool);
    let friday = Friday::of(w, s, k, d);
    let seed = friday.seed;
    let hs = w.hs_season.as_mut().unwrap();
    let st = hs.states[s].clone();
    let mut games = 0;
    let mut forfeits = 0;
    let mut no_contests = 0;
    let (mut homecomings, mut senior_nights) = (0, 0);
    let mut outcomes: Vec<(usize, usize)> = Vec::new();
    let mut engine: Vec<(usize, usize, u64)> = Vec::new();
    // Games decided off the engine, for the world reader's game log: home,
    // away, whether the home side won, a forfeit.
    let mut standins: Vec<(usize, usize, bool, bool)> = Vec::new();
    for g in hs.groups.iter().filter(|g| g.state == s) {
        let Some(week) = g.schedule.get(k) else { continue };
        for &(h, a) in week {
            if st.game_on(k, h, a) != Some(d) {
                continue;
            }
            let key = week_key(h, a);
            let fate = friday.fate(hs, h, a);
            match fate {
                Fate::Off => continue,
                Fate::NoContest => {
                    no_contests += 1;
                    continue;
                }
                _ => {}
            }
            // A game stopped last night was counted then.
            if st.begun(k, h, a).is_none() {
                games += 1;
                if let Some((hc, sn)) = hs.marks[h] {
                    homecomings += (hc == d) as u32;
                    senior_nights += (sn == d) as u32;
                }
                let pe = win_chance(hs.results[h].preseason, hs.results[a].preseason, HS_SPREAD, 0.8);
                hs.results[h].expected += pe;
                hs.results[a].expected += 1.0 - pe;
            }
            let home_wins = match fate {
                Fate::Forfeit(home_wins) => {
                    forfeits += 1;
                    home_wins
                }
                Fate::Engine => {
                    engine.push((h, a, key));
                    continue;
                }
                _ => {
                    let p = win_chance(
                        hs.results[h].strength - adj(hs, h, k),
                        hs.results[a].strength - adj(hs, a, k),
                        HS_SPREAD,
                        0.8,
                    );
                    key_uniform(seed ^ 0x55, key) < p
                }
            };
            standins.push((h, a, home_wins, matches!(fate, Fate::Forfeit(_))));
            let (wn, l) = if home_wins { (h, a) } else { (a, h) };
            hs.results[wn].wins += 1;
            hs.results[l].losses += 1;
            outcomes.push((wn, l));
        }
    }
    w.log.hs_games += games;
    w.log.hs_forfeits += forfeits;
    w.log.hs_no_contests += no_contests;
    w.log.hs_homecomings += homecomings;
    w.log.hs_senior_nights += senior_nights;
    if w.logging() {
        for (h, a, home_wins, forfeit) in standins {
            let head = hs_head(w, s, k, d, [h, a], false);
            log_hs_standin(w, head, home_wins, forfeit);
        }
    }
    let bill = Bill { state: s, week: k, games: engine, wx: friday.wx, final_game: false, seed: seed ^ 0x55 };
    let engine_wins = engine_games(w, &bill, d, played);
    let mut all: Vec<(usize, usize)> = outcomes.clone();
    for (&(h, a, _), home_wins) in bill.games.iter().zip(engine_wins) {
        // None: lightning stopped it for the night.
        all.extend(home_wins.map(|home_wins| if home_wins { (h, a) } else { (a, h) }));
    }
    let teams: Vec<usize> = all.iter().flat_map(|&(a, b)| [a, b]).collect();
    rooms_feel(w, &all, false);
    let hs = w.hs_season.as_mut().unwrap();
    // The season so far, for the playoff ratings, and district records (U-d).
    for &(wn, l) in &all {
        hs.played.push((wn as u32, l as u32));
        let dist = |x: usize| hs.district.get(x).copied().unwrap_or(super::hs_playoffs::NONE);
        if dist(wn) != super::hs_playoffs::NONE && dist(wn) == dist(l) {
            hs.results[wn].conf_wins += 1;
            hs.results[l].conf_losses += 1;
        }
    }
    if w.recording {
        for (wn, l) in outcomes {
            super::records::hs_result(w, wn, true);
            super::records::hs_result(w, l, false);
        }
    }
    super::led::played(w, suspended);
    super::infractions::association::found_ineligible(w, &teams, k);
}

/// A school's regular-season wins this season from `from` on, taken back
/// (infractions lane IF7): each game the ineligible boy played (all of them
/// with no boy named; only the latest where the state takes back one)
/// counts as a loss, and as a win for the school it beat, in the standings,
/// the district and the playoff ratings. How many.
pub(crate) fn forfeit(w: &mut World, h: usize, boy: Option<usize>, from: Date, last: bool) -> u32 {
    let today = w.today;
    let st = w.high_schools[h].state;
    let Some(hs) = w.hs_season.as_mut() else { return 0 };
    if hs.states.get(st).is_none_or(|x| x.done) {
        return 0;
    }
    let state = hs.states[st].clone();
    let Some(g) = hs.groups.iter().find(|g| g.state == st && g.schedule.iter().flatten().any(|x| x.0 == h || x.1 == h))
    else {
        return 0;
    };
    // The wins to take back: each against the school the week's schedule
    // names, the first game with it in the results not yet read.
    let sat = |k: usize| boy.is_some_and(|i| hs.grade_weeks.get(&i).is_some_and(|m| m >> k & 1 == 1));
    let mut read: Vec<usize> = Vec::new();
    let mut back: Vec<(usize, Date)> = Vec::new();
    for (k, week) in g.schedule.iter().enumerate() {
        let Some(&(host, visitor)) = week.iter().find(|x| x.0 == h || x.1 == h) else { continue };
        let Some(day) = state.game_on(k, host, visitor).filter(|&x| x < today) else { continue };
        let o = if host == h { visitor } else { host };
        let is = |p: &(u32, u32)| *p == (h as u32, o as u32) || *p == (o as u32, h as u32);
        let Some(at) = hs.played.iter().enumerate().find(|(n, p)| is(p) && !read.contains(n)).map(|x| x.0) else {
            continue;
        };
        read.push(at);
        if hs.played[at].0 == h as u32 && day >= from && !sat(k) {
            back.push((at, day));
        }
    }
    if last {
        back = back.last().copied().into_iter().collect();
    }
    for &(at, _) in &back {
        let o = hs.played[at].1 as usize;
        hs.played[at] = (o as u32, h as u32);
        let d = |x: usize| hs.district.get(x).copied().unwrap_or(super::hs_playoffs::NONE);
        let same = d(h) != super::hs_playoffs::NONE && d(h) == d(o);
        let r = &mut hs.results[h];
        r.wins = r.wins.saturating_sub(1);
        r.losses += 1;
        if same {
            r.conf_wins = r.conf_wins.saturating_sub(1);
            r.conf_losses += 1;
        }
        let r = &mut hs.results[o];
        r.wins += 1;
        r.losses = r.losses.saturating_sub(1);
        if same {
            r.conf_wins += 1;
            r.conf_losses = r.conf_losses.saturating_sub(1);
        }
    }
    let n = back.len() as u32;
    for &(_, day) in &back {
        super::led::forfeited(w, super::coach::Employer::HighSchool(h), w.year, day);
    }
    w.log.hs_forfeits += n;
    w.log.hs_taken_back += n;
    if n > 0 && w.recording {
        // A forfeit ends a winning streak.
        super::records::hs_result(w, h, false);
    }
    n
}

/// A school's game days still to come this season: its state's regular
/// weeks, then the playoff rounds while it can still play them. None once
/// its state is done.
pub(crate) fn days_left(w: &World, h: usize) -> Vec<Date> {
    let today = w.today;
    let Some(st) = w.hs_season.as_ref().and_then(|hs| hs.states.get(w.high_schools[h].state)) else {
        return Vec::new();
    };
    if st.done {
        return Vec::new();
    }
    let rounds = st.rounds.iter().copied().filter(|_| today < st.rounds[0] || w.hs_alive(h));
    (0..st.weeks.len()).filter_map(|k| st.day_of(k, h)).chain(rounds).filter(|&d| d >= today).collect()
}

/// The high school season a ruling today lands on: this one until the
/// state's finals, else the next.
pub(crate) fn season_at(w: &World, h: usize) -> i32 {
    let done = w.hs_season.as_ref().and_then(|hs| hs.states.get(w.high_schools[h].state)).is_none_or(|s| s.done);
    if done { w.year + 1 } else { w.year }
}

/// The first Friday of a school's season `year`, in its state's calendar.
pub(crate) fn opener(w: &World, h: usize, year: i32) -> Date {
    let c = hs_calendar(&w.states[w.high_schools[h].state].code);
    shifted(c.start.0, c.start.1, year, labor_day)
}

/// A starter out, or the head coach off the sideline, from `from` until
/// `until`: what it costs the school in those games off the engine (`adj`),
/// `by` points (less when a ruling is taken back). On the engine the game
/// team is short of him itself. A season not started yet reads who is out
/// when it starts (`start_state`).
pub(crate) fn weaker(w: &mut World, h: usize, from: Date, until: Date, by: f64) {
    let st = w.high_schools[h].state;
    let Some(hs) = w.hs_season.as_mut() else { return };
    let Some(s) = hs.states.get(st).filter(|s| s.developed && !s.done) else { return };
    // A game a storm called off costs nothing.
    let days: Vec<Option<Date>> =
        (0..s.weeks.len()).map(|k| s.day_of(k, h)).chain(s.rounds.iter().copied().map(Some)).collect();
    let v = hs.out.entry(h).or_insert_with(|| vec![0.0; days.len()]);
    for (k, x) in v.iter_mut().enumerate() {
        if days.get(k).copied().flatten().is_some_and(|d| d >= from && d < until) {
            *x += by;
        }
    }
}

/// Fewest players a school can dress for an engine game; with fewer it
/// plays the stand-in (11 a side, two ways: real small schools play with
/// about 20).
const HS_DRESS_MIN: usize = 18;

/// A school's game team this week (section 8, choice 2): every player on
/// the roster but those sitting a transfer or out for grades; freshmen only
/// at a school short of 30 older players (the rest play freshman ball).
/// The head coach calls both sides, in the systems he knows best (a high
/// school runs its coach's system and fits its kids to it). Knowledge and
/// experience grow with his years in the program (proposed, not confirmed).
/// Also returns each player's id and person index.
fn hs_team(w: &World, h: usize, week: usize) -> Option<(GameTeam, Vec<(u32, usize)>)> {
    let school = &w.high_schools[h];
    let ok = |i: usize| can_play(w, i, week);
    let older = school.roster.iter().filter(|&&i| ok(i) && w.people[i].school_age() > 14).count();
    // Your school dresses its varsity squad (lane 10: you or your staff
    // decide who plays varsity, JV and freshman ball).
    let squads = super::front_office::school::varsity_filter(w, h);
    let dressed: Vec<usize> = school
        .roster
        .iter()
        .copied()
        .filter(|&i| {
            ok(i)
                && match &squads {
                    Some(v) => v.contains(&i),
                    None => older < 30 || w.people[i].school_age() > 14,
                }
        })
        .collect();
    squad_team(w, h, dressed, true)
}

/// The players a school would have dressed this week but for an injury
/// (minor bug 315): out hurt today, and otherwise on its game team (its
/// varsity squad at your school, freshmen only at a school short of 30
/// older players, as `hs_team` dresses them).
fn hurt_dressed(w: &World, h: usize, week: usize) -> Vec<usize> {
    let school = &w.high_schools[h];
    let today = w.today;
    let older = school.roster.iter().filter(|&&i| can_play(w, i, week) && w.people[i].school_age() > 14).count();
    let squads = super::front_office::school::varsity_filter(w, h);
    school
        .roster
        .iter()
        .copied()
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool
                && w.training.hurt_out(p.player.id, today)
                && match &squads {
                    Some(v) => v.contains(&i),
                    None => older < 30 || p.school_age() > 14,
                }
        })
        .collect()
}

/// Whether a high schooler may play in week `week` (regular weeks, then
/// playoff rounds): not sitting a transfer, suspended (by the games he
/// owes, `folk::offfield`), out for grades or hurt in your practices.
pub(crate) fn can_play(w: &World, i: usize, week: usize) -> bool {
    let grades = w.hs_season.as_ref().map(|hs| &hs.grade_weeks);
    let p = &w.people[i];
    p.stage == Stage::HighSchool
        && p.last_role != Some(PlayingTime::Redshirt)
        && !super::folk::rules::sitting(w, p.player.id, w.today)
        && !w.training.hurt_out(p.player.id, w.today)
        && grades.is_none_or(|g| g.get(&i).is_none_or(|m| m >> week & 1 == 0))
}

/// A school's systems as its head coach would install them: what he knows
/// best of the common ones, and at your school what your guidelines ask
/// for (G2).
pub(crate) fn school_install(w: &World, h: usize, yours: bool) -> super::systems::Installed {
    use super::systems::{Installed, Kind, SLOTS};
    let coach = w.high_schools[h].coach;
    let know = coach.map_or([0.5; SLOTS], |c| w.coaches[c].systems.know);
    let best = |kind: Kind| {
        let v = kind.common().iter().enumerate();
        v.max_by(|a, b| know[*a.1].same_cmp(&know[*b.1])).map_or(0, |x| x.0)
    };
    let inst = Installed {
        off: best(Kind::Offense),
        front: best(Kind::Front),
        shell: best(Kind::Shell),
        ..Installed::default()
    };
    if !yours {
        return inst;
    }
    let level = crate::calendar::Level::HighSchool;
    let guide = super::guide::team_guidelines(w, coach, coach, coach, level, true);
    super::guide::wanted_install(&guide, inst)
}

/// Your school's summer camp install (update 2, G2 and S5): from August
/// the season's systems are set by your guidelines, once a season; a
/// system changed from last season is known only as far as it shares the
/// old one's playbook. Before camp, last season's stand.
pub(crate) fn camp_install(w: &mut World) {
    use super::systems::{Kind, overlap};
    let Some(h) = w.seat_school() else {
        return;
    };
    let season = w.season_now();
    if w.today.month() < 8 || w.plans.hs_install.is_some_and(|x| x.0 == season) {
        return;
    }
    let mut new = school_install(w, h, true);
    // Your answers at the install meeting (hands-on J18).
    let call = super::folk::install_meet::call_for(w, crate::calendar::Level::HighSchool);
    if let Some(pick) = call {
        let coach = w.high_schools[h].coach;
        new = super::systems::with_call(new, new, pick, [coach; 3]);
    }
    let old = w.plans.hs_install.map(|x| x.1);
    let (off, def) = match w.plans.hs_install {
        Some((_, old)) => (
            overlap(Kind::Offense, old.off, new.off),
            overlap(Kind::Front, old.front, new.front).min(overlap(Kind::Shell, old.shell, new.shell)),
        ),
        None => (1.0, 1.0),
    };
    // Each side's change goes in its history, for what each boy knows of
    // the playbook in the seasons after (`playbook::years`).
    super::playbook::put(&old.unwrap_or_default(), &mut new, [off, def], season);
    w.plans.hs_install = Some((season, new));
    super::folk::install_meet::installed(w, old.unwrap_or(new), new, call.is_some());
}

/// A game team from the players given (a school's varsity, or your JV or
/// freshman squad): the same build for each, with the school's head coach
/// calling both sides. Your order is played only by your varsity.
pub(crate) fn squad_team(
    w: &World,
    h: usize,
    dressed: Vec<usize>,
    varsity: bool,
) -> Option<(GameTeam, Vec<(u32, usize)>)> {
    let school = &w.high_schools[h];
    if dressed.len() < HS_DRESS_MIN {
        return None;
    }
    let ids: Vec<(u32, usize)> = dressed.iter().map(|&i| (w.people[i].player.id, i)).collect();
    // Your varsity's systems as your summer camp installed them (update 2,
    // G2): a change from last season is known only as far as the systems
    // share their playbooks (S5) until a year on.
    let seat = varsity && w.seat_school() == Some(h);
    let season = w.season_now();
    let stored = w.plans.hs_install.filter(|_| seat).map(|(s, mut inst)| {
        if s != season {
            (inst.off_known, inst.def_known) = (1.0, 1.0);
        }
        inst
    });
    // Your feeders that took up your system send freshmen who know its
    // terms (update 2, L14): the playbook learning starts further along.
    let feeders = if w.seat_school() == Some(h) && !w.legacy.hs.feeders.is_empty() {
        super::front_office::school::feeders(w, h)
    } else {
        Vec::new()
    };
    let players: Vec<GamePlayer> = dressed
        .iter()
        .map(|&i| {
            let p = &w.people[i].player;
            let years = p.age.saturating_sub(14) as f64;
            let head = if feeders.is_empty() { 0.0 } else { super::legacy::hs::head_start(w, &feeders, h, i) };
            // His years in this school's playbook (`playbook::years`: since
            // he came, the years before its head coach or your new system
            // at what carried over); his years of football are his
            // experience wherever he played them.
            let book = super::playbook::years(w, &w.people[i], season);
            let know = super::playbook::known(book, 0.0, 0.72 + head, 0.04, 0.9);
            let mut g = GamePlayer::from_player(p, know, 0.7 * years);
            (g.mood, g.belief) = season::game_mind(&w.people[i], seat, w.high_schools[h].coach);
            season::bond_mind(w, w.people[i].player.id, w.high_schools[h].coach, &mut g);
            g
        })
        .collect();
    // A coach his association suspended is off the sideline: his staff
    // coaches (infractions lane IF7). So does it while you're out on your
    // doctor's orders (coach life CL1).
    let coach = if super::infractions::association::head_out(w, h) {
        None
    } else {
        super::folk::you::head_for(w, super::coach::Employer::HighSchool(h), school.coach)
    };
    // Your guidelines pick your varsity's systems (update 2, G2) at camp.
    // An AI school's head coach calls the side he came up on and his
    // coordinator the other (C37); with no coordinator he calls both.
    let off_head = coach.is_none_or(|c| w.coaches[c].came_up.offense());
    let (oc, dc) = if seat {
        (coach, coach)
    } else if off_head {
        (coach, school.dc.or(coach))
    } else {
        (school.oc.or(coach), coach)
    };
    let level = crate::calendar::Level::HighSchool;
    let guide = super::guide::team_guidelines(w, coach, oc, dc, level, seat);
    let inst = stored.unwrap_or_else(|| school_install(w, h, seat));
    let ab = coach.map(|c| w.coaches[c].measured());
    let aware = players.iter().map(|p| p.a(crate::attributes::Attr::FootballIq)).sum::<f64>() / players.len() as f64;
    let bench = Bench { head: coach, oc, dc, tier: super::coach::CoachTier::HighSchool };
    let offense = bench.caller(w, oc, inst.slot(super::systems::Kind::Offense));
    let install = clamp(crate::game::roster::absorb(aware) + 0.01 * (offense.aggressiveness - 10.0), 0.35, 1.0);
    let mut team = GameTeam::new(
        school.name.clone(),
        players,
        crate::game::Staff {
            offense,
            defense: bench.caller(w, dc, inst.slot(super::systems::Kind::Shell)),
            game_management: bench.manages(w),
            strictness: ab.map_or(10.0, |a| a.discipline),
            flags: 1.0,
            advice: bench.advice(w),
            // `Bench::coached` below.
            knows: [0.0; 2],
            answers: [0.0; 2],
            off_scheme: inst.offense(),
            front: inst.front(),
            shell: inst.shell(),
            playbook: 1.0,
            sportsmanship: coach.map_or(10.0, |c| w.coaches[c].sportsmanship),
            nickel: coach.map_or(crate::game::roster::NICKEL_TYPICAL, |c| {
                crate::game::roster::nickel_habit(key_normal(0x41C8, c as u64))
            }),
            dime: coach.map_or(0.0, |c| key_normal(0x41C9, c as u64)),
            tight: coach.map_or(0.0, |c| key_normal(0x41CB, c as u64)),
            tempo: coach.map_or(0.0, super::guide::tempo),
            // The head coach's kickoff habit, kept for his career.
            kick_lean: coach.map_or(0.0, |c| key_normal(0x41CA, c as u64)),
            option: Default::default(),
            year: w.year,
            // His eye, or your Preparation, and what the school's budget buys
            // (proposed, not confirmed), with the film room around the
            // typical one (Capital lane C6).
            film_study: bench.film(w, 7.0 * school.resources, super::capital::hs::film_lift(w, h)),
            install,
            style: coach.map_or_else(Default::default, |c| w.coaches[c].style()),
            guide: Default::default(),
            motivation: ab.map_or(10.0, |a| a.motivation),
            temper: coach.map_or(10.0, |c| w.coaches[c].personality.temper),
            head: coach.map(|c| season::coach_bold(w, c)),
        },
    );
    // Your assistants a ruling keeps off the sideline: fewer eyes on their
    // side, so it adjusts less during the game (infractions lane IF7).
    if seat {
        for (offense, c) in [(true, &mut team.staff.offense), (false, &mut team.staff.defense)] {
            c.adaptation = (c.adaptation - w.hs_staff_missed(h, offense)).max(1.0);
        }
    }
    super::guide::apply(w, &mut team, guide, coach, coach);
    team.give_orders(crate::player::Level::HS);
    if varsity && w.seat_school() == Some(h) {
        team.order = w.seat_order();
        crate::training::seat::sit_hurt(w, &mut team);
        crate::training::seat::prepare(w, &mut team);
    }
    // Your Scheme, Discipline, Preparation and Adjustments.
    bench.coached(w, &mut team, &inst);
    // The man who took the quarterback's job after a benching.
    if varsity {
        super::qb_job::apply(w, super::stories::TeamKey::Hs(h as u32), &mut team);
    }
    // Line chemistry: upperclassmen up front have played together.
    let line_vets = dressed
        .iter()
        .filter(|&&i| {
            let p = &w.people[i];
            matches!(p.player.position, Position::OT | Position::IOL)
                && p.school_age() >= 17
                && p.last_role == Some(PlayingTime::Starter)
        })
        .count()
        .min(5);
    team.line_chem = 0.25 + 0.15 * line_vets as f64;
    // The school's athletic trainer on the sideline, if it has one (the
    // sideline's call).
    team.medical = super::departments::hs_sideline(w, h) as f32;
    // The parts still healing (engine gaps item 17).
    w.training.mark_weak(&mut team, w.today);
    // His word to you: special teams, playing hurt.
    crate::training::word::field::mark(w, &mut team, w.today);
    w.battered.mark(&mut team, w.today);
    super::chemistry::apply(w, &mut team, super::chemistry::Unit::HighSchool);
    // The state's own typical men this season (realism audit, the run lean).
    team.league = w.hs_season.as_ref().and_then(|hs| hs.states.get(school.state)?.men.clone());
    Some((team, ids))
}

/// Your school's game team for its next game (the week after the last one
/// played; the first week before the season), for the depth chart screen.
/// A school's team for its film (update 3, lane 9): the team as it would
/// dress for a game this week, for a tape played on the engine.
pub(crate) fn film_team(w: &World, h: usize) -> Option<(GameTeam, Vec<(u32, usize)>)> {
    hs_team(w, h, this_week(w, h))
}

/// The school's games played so far this season.
fn this_week(w: &World, h: usize) -> usize {
    w.hs_season.as_ref().map_or(0, |hs| {
        let s = w.high_schools[h].state;
        let st = &hs.states[s];
        // A game a storm moved is this week's until it is played.
        let due = st.later.iter().find(|x| {
            (x.home as usize == h || x.away as usize == h)
                && x.on.is_some_and(|c| c >= w.today)
                && st.weeks.get(x.week as usize).is_some_and(|&c| c < w.today)
        });
        due.map_or_else(|| st.weeks.iter().chain(&st.rounds).filter(|&&d| d < w.today).count(), |x| x.week as usize)
    })
}

pub(crate) fn seat_team(w: &World, h: usize) -> Option<GameTeam> {
    hs_team(w, h, this_week(w, h)).map(|t| t.0)
}

/// Whether a high school's home field is artificial turf this season
/// (update 3, F24): richer and bigger schools turf theirs first (proposed,
/// not confirmed).
pub(crate) fn hs_turf(w: &World, h: usize) -> bool {
    let school = &w.high_schools[h];
    let means = 0.5 * school.resources + 0.5 * (school.enrollment as f64 / 2500.0).min(1.0);
    super::season::field_turf(w.options.seed as u64, (1 << 40) | h as u64, &super::season::TURF_HS, w.year, means)
}

/// A Friday night's conditions at a home school: the day's weather, a
/// crowd as loud as the school is big, and the wind along the field.
fn hs_conditions(
    w: &World,
    h: usize,
    wx: &crate::calendar::weather::Weather,
    seed: u64,
    key: u64,
) -> crate::game::Conditions {
    let school = &w.high_schools[h];
    // The crowd: a big school's Friday night is louder (proposed, not confirmed).
    let crowd = clamp(0.2 + 0.3 * (school.enrollment as f64 / 2500.0).sqrt() + 0.1 * school.prestige, 0.1, 0.7);
    let turf = hs_turf(w, h);
    crate::game::Conditions {
        temperature: wx.temperature,
        wind: wx.wind,
        wind_along: key_uniform(seed ^ 0xA10, key) * 2.0 - 1.0,
        rain: wx.rain,
        snow: wx.snow,
        crowd,
        turf,
        ..Default::default()
    }
}

/// How that night's weather turns: when the rain comes and goes, and the
/// lightning delays. A final at a neutral site (`final_game`) reads the
/// state's weather, as its conditions do. A playoff game plays on however
/// late it gets.
pub(crate) fn hs_sky(
    w: &World,
    [h, a]: [usize; 2],
    wx: &crate::calendar::weather::Weather,
    along: f64,
    date: Date,
    final_game: bool,
    playoff: bool,
) -> crate::calendar::sky::Sky {
    use crate::calendar::sky::Resume;
    let school = &w.high_schools[h];
    let slot = crate::calendar::sky::Slot {
        seed: w.options.seed as u64,
        key: week_key(h, a) ^ 2 << 40,
        level: crate::player::Level::HS,
        state: school.state,
        code: &w.states[school.state].code,
        town: (!final_game).then_some(&school.town),
        date,
        hour: 19.0,
        if_late: if playoff { Resume::Tonight } else { Resume::Tomorrow },
    };
    crate::calendar::sky::game_sky(&slot, wx, along)
}

/// The day a school brings into a game (dialogue D4): the crosstown rival
/// is the one game that means more; the playoffs the engine reads itself.
fn hs_day(w: &World, h: usize, opp: usize, dressed: &GameTeam) -> crate::game::talk::Day {
    use super::folk::Team;
    let rival = super::folk::facts::rival(w, Team::High(h)).is_some_and(|r| r.0 == Team::High(opp));
    super::folk::gametalk::day_for(w, Team::High(h), Team::High(opp), 0.0, rival, dressed)
}

/// Your school's game today as the day will play it (section 9): a
/// regular-season Friday or a playoff round.
pub(crate) fn seat_setup(w: &World, me: usize) -> Option<super::live_seat::SeatSetup> {
    let d = w.today;
    let hs = w.hs_season.as_ref()?;
    let s = w.high_schools.get(me)?.state;
    let st = &hs.states[s];
    let code = w.states[s].code.clone();
    let rules = crate::game::Rules::high_school(&code, w.year);
    // (home, away, week index, seed, key, final, playoff)
    let week = st.weeks_on(d).into_iter().find_map(|k| {
        let seed = (w.options.seed as u64 ^ (w.year as u64) << 24 ^ (k as u64) << 8 ^ 0x6761) ^ 0x55;
        let &(h, a) = hs.week_games(s, k).find(|&&(h, a)| (h == me || a == me) && st.game_on(k, h, a) == Some(d))?;
        Some((h, a, k, seed, week_key(h, a), false, false))
    });
    let found = if week.is_some() {
        week
    } else if let Some(r) = st.rounds.iter().position(|&x| x == d) {
        let seed = w.options.seed as u64 ^ (w.year as u64) << 24 ^ (r as u64) << 12 ^ 0x706F;
        let last = st.rounds.len() - 1;
        hs.brackets.iter().filter(|b| b.state as usize == s && !b.done() && b.round as usize == r).find_map(|b| {
            b.games()
                .into_iter()
                .map(|(a, h)| (a as usize, h as usize))
                .find(|&(a, b)| a == me || b == me)
                .map(|(a, b)| (a, b, st.weeks.len() + r, seed, (a as u64) << 20 ^ b as u64, r == last, true))
        })
    } else {
        None
    }?;
    let (h, a, week, seed, key, final_game, playoff) = found;
    let begun = st.begun(week, h, a);
    let night = begun.unwrap_or(d);
    // The home town's own climate (U-e); a neutral-site final, the state's.
    let wx = if final_game {
        weather_at(w.options.seed as u64, s, &code, d, 19)
    } else {
        crate::calendar::weather::weather_in(w.options.seed as u64, s, &code, &w.high_schools[h].town, night, 19)
    };
    let (mut home, _) = hs_team(w, h, week)?;
    let (mut away, _) = hs_team(w, a, week)?;
    home.day = hs_day(w, h, a, &home);
    away.day = hs_day(w, a, h, &away);
    let mut setup = crate::game::GameSetup::new(
        &home,
        &away,
        crate::player::Level::HS,
        seed.wrapping_mul(1_000_003).wrapping_add(key),
    );
    setup.rules = rules;
    setup.cond = hs_conditions(w, h, &wx, seed, key);
    setup.sky = hs_sky(w, [h, a], &wx, setup.cond.wind_along, night, final_game, playoff);
    // The season, as the day's game has it (minor bug 364).
    setup.year = w.year;
    setup.neutral = final_game;
    setup.playoff = playoff;
    setup.kickoff = 19.0;
    let params = crate::game::live::Params::of(&setup);
    Some(super::live_seat::SeatSetup {
        level: Level::HighSchool,
        begun,
        teams: [h, a],
        names: [w.school_name(h).to_string(), w.school_name(a).to_string()],
        home,
        away,
        params,
    })
}

/// The world reader's game log: a high school game's facts (the state,
/// the week, regular or playoff, the teams).
fn hs_head(
    w: &World,
    s: usize,
    week: usize,
    day: Date,
    teams: [usize; 2],
    final_game: bool,
) -> serde_json::Map<String, serde_json::Value> {
    let regular = w.hs_season.as_ref().map_or(usize::MAX, |hs| hs.states[s].weeks.len());
    let mut head = serde_json::Map::new();
    head.insert("level".into(), "hs".into());
    head.insert("season".into(), w.year.into());
    head.insert("state".into(), w.states[s].code.as_str().into());
    head.insert("date".into(), day.to_string().into());
    head.insert("week".into(), (week + 1).into());
    let kind = if final_game {
        "state final"
    } else if week >= regular {
        "playoff"
    } else {
        "regular"
    };
    head.insert("kind".into(), kind.into());
    if week >= regular {
        head.insert("round".into(), (week - regular + 1).into());
    }
    head.insert("teams".into(), serde_json::json!(teams));
    head.insert("neutral".into(), final_game.into());
    head.insert("kickoff".into(), format!("{} local", crate::calendar::clock(19 * 60)).into());
    head
}

/// Logs a high school game decided off the engine (the stand-in, or a
/// forfeit): the winner only.
fn log_hs_standin(w: &mut World, mut head: serde_json::Map<String, serde_json::Value>, home_won: bool, forfeit: bool) {
    if forfeit {
        head.insert("forfeit".into(), true.into());
    }
    let row = super::wlog::games::standin_row(head, home_won, None);
    if let Some(l) = w.wlog.as_deref() {
        l.game("games-hs", "", &row, None);
    }
}

/// Plays the engine games of one or more states' day, side by side, and
/// gives them back state by state, in each bill's order. Each game is played
/// in its home town's weather (U-e: the town's own climate normals, with the
/// state's shared swing for the day); a final at a neutral site plays in the
/// state's weather. A school too short to dress a team forfeits (both short:
/// the home side), as a real one does: `Err` with whether the home side
/// wins; no game falls back to the stand-in.
fn play_bills(w: &World, bills: &[Bill], day: Date) -> Vec<Vec<HsGame>> {
    let seat = w.seat_school();
    let logging = w.logging();
    let trial_log = w.options.keep_game_log && w.recording;
    let tallying = w.tallying();
    let results_on = w.options.results.on;
    let open = w.open_development();
    let world = w;
    // Your game, played live on the game day screens (section 9).
    let yours = seat.is_some_and(|x| bills.iter().any(|b| b.state == world.high_schools[x].state));
    let live = if yours { world.live_result(Level::HighSchool) } else { None };
    let watch = world.tape_watch(Level::HighSchool);
    // Each game draws from its own seeded stream (from its key), so results
    // are the same on any core count.
    let one = |bill: &Bill, (h, a, key): (usize, usize, u64)| -> HsGame {
        let (s, week, final_game, seed) = (bill.state, bill.week, bill.final_game, bill.seed);
        // A game stopped last night is the game that began then.
        let night = world.hs_season.as_ref().and_then(|x| x.states[s].begun(week, h, a)).unwrap_or(day);
        let state_wx = &bill.wx;
        let rules = crate::game::Rules::high_school(&world.states[s].code, world.year);
        let ((mut home, hid), (mut away, aid)) = match (hs_team(world, h, week), hs_team(world, a, week)) {
            (Some(x), Some(y)) => (x, y),
            // A forfeit: the home side wins only if it could dress a team.
            (x, _) => return Err(x.is_some()),
        };
        let school = &world.high_schools[h];
        let code = world.states[s].code.as_str();
        let town_wx;
        let wx = if final_game {
            state_wx
        } else {
            town_wx = crate::calendar::weather::weather_in(world.options.seed as u64, s, code, &school.town, night, 19);
            &town_wx
        };
        let cond = hs_conditions(world, h, wx, seed, key);
        home.day = hs_day(world, h, a, &home);
        away.day = hs_day(world, a, h, &away);
        let mut setup = crate::game::GameSetup::new(
            &home,
            &away,
            crate::player::Level::HS,
            seed.wrapping_mul(1_000_003).wrapping_add(key),
        );
        setup.rules = rules;
        setup.cond = cond;
        setup.year = world.year;
        setup.neutral = final_game;
        setup.playoff = week >= world.hs_season.as_ref().unwrap().states[s].weeks.len();
        setup.sky = hs_sky(world, [h, a], wx, cond.wind_along, night, final_game, setup.playoff);
        // Your school's game keeps its setup for the film; Friday night
        // under the lights (7 pm).
        setup.keep = seat.is_some_and(|x| x == h || x == a);
        setup.kickoff = 19.0;
        let mut r = match &live {
            Some((t, r)) if *t == [h, a] => r.clone(),
            _ => crate::game::play_game(&setup),
        };
        let lines = [(0usize, &hid), (1usize, &aid)].map(|(side, ids)| {
            ids.iter()
                .filter_map(|&(id, i)| {
                    let l = r.stats.players[side].get(&id)?;
                    let on = l.snaps_off + l.snaps_def + l.snaps_st > 0;
                    Some((i, hs_counts(l), on))
                })
                .collect()
        });
        let [ha, hb] = r.stats.score;
        // Your game, and your coming opponents' film.
        let kept =
            seat.is_some_and(|x| x == h || x == a) || watch.as_ref().is_some_and(|o| o.watches(h) || o.watches(a));
        let replay = r.replay.take();
        let full = kept.then(|| (r.stats.clone(), r.film.clone(), replay, r.talks.clone()));
        let mut tally = super::charts::Tally::default();
        tally.add_game(&r.stats);
        let log = logging.then(|| {
            let mut head = hs_head(world, s, week, day, [h, a], final_game);
            head.insert("weather".into(), serde_json::json!(wx));
            head.insert("conditions".into(), serde_json::json!(cond));
            let row = super::wlog::games::game_row(head, super::wlog::games::game_body(&r, Some([&home, &away])));
            super::wlog::pack(&row)
        });
        let log = log.flatten();
        let situ = (logging || trial_log).then(|| super::game_log::game_situations(&r.stats, false));
        let data = tallying.then(|| {
            let kind = if final_game {
                "state final"
            } else if setup.playoff {
                "playoff"
            } else {
                "regular"
            };
            let facts = super::tally::games::Facts {
                level: super::tally::Level::Hs,
                season: world.year,
                date: day,
                kind,
                teams: [h as u32, a as u32],
                group: code.to_string(),
                neutral: final_game,
                conference: false,
                weather: super::tally::games::Weather {
                    temp: setup.cond.temperature as f32,
                    wind: setup.cond.wind as f32,
                    rain: setup.cond.rain,
                    snow: setup.cond.snow,
                    indoor: false,
                },
                ranked: [false, false],
                spread: None,
                lv: Some(crate::player::Level::HS),
            };
            super::tally::games::part(facts, &r.stats, false, &|_, _| None)
        });
        let results = results_on.then(|| {
            let level = crate::player::Level::HS;
            let mut ev = crate::results::evidence(level, &r.stats, [&home, &away], setup.playoff);
            if open {
                crate::results::faced(level, &r.stats, [&home, &away], &mut ev);
            }
            let key = |x: usize| seat.filter(|&s| s == x).map(|s| super::stories::TeamKey::Hs(s as u32));
            let ids: HashMap<u32, (usize, Option<super::stories::TeamKey>)> = hid
                .iter()
                .map(|&(id, i)| (id, (i, key(h))))
                .chain(aid.iter().map(|&(id, i)| (id, (i, key(a)))))
                .collect();
            (ev, ids)
        });
        let injuries = std::mem::take(&mut r.injuries);
        let ejected = r.stats.hit_flags().into_iter().filter(|f| f.ejected).collect();
        let qbs = [(0, &home), (1, &away)]
            .map(|(side, t)| super::qb_job::team_day(&r.stats, side, t, crate::player::Level::HS));
        let hurt = [h, a].into_iter().flat_map(|x| hurt_dressed(world, x, week)).collect();
        Ok(HsPlayed {
            finish: r.stats.finish(),
            results,
            injuries,
            hurt,
            ejected,
            qbs,
            score: [ha.max(0) as u32, hb.max(0) as u32],
            team: r.stats.team.clone(),
            lines,
            full,
            tally,
            neutral: final_game,
            log,
            situ,
            data,
        })
    };
    let list: Vec<(&Bill, (usize, usize, u64))> =
        bills.iter().flat_map(|b| b.games.iter().map(move |&g| (b, g))).collect();
    let mut played: Vec<HsGame> = Vec::with_capacity(list.len());
    list.par_iter().with_max_len(1).map(|&(b, g)| one(b, g)).collect_into_vec(&mut played);
    let mut played = played.into_iter();
    bills.iter().map(|b| played.by_ref().take(b.games.len()).collect()).collect()
}

/// Files a state's engine games of the day, played with the states around it
/// (`Played`): the results and lines. Returns whether each home team won.
fn engine_games(w: &mut World, bill: &Bill, day: Date, played: &mut Played) -> Vec<Option<bool>> {
    let &Bill { state: s, week, final_game, .. } = bill;
    let games = &bill.games;
    if games.is_empty() {
        return Vec::new();
    }
    let seat = w.seat_school();
    let watch = w.tape_watch(Level::HighSchool);
    let played = played.take(s, week).unwrap_or_else(|| play_bills(w, std::slice::from_ref(bill), day).remove(0));
    let mut out = Vec::with_capacity(games.len());
    for (&(h, a, key), g) in games.iter().zip(played) {
        let g = match g {
            Ok(g) => g,
            Err(home_wins) => {
                if w.logging() {
                    let head = hs_head(w, s, week, day, [h, a], final_game);
                    log_hs_standin(w, head, home_wins, true);
                }
                let (wn, l) = if home_wins { (h, a) } else { (a, h) };
                let hs = w.hs_season.as_mut().unwrap();
                hs.results[wn].wins += 1;
                hs.results[l].losses += 1;
                w.log.hs_forfeits += 1;
                if w.recording {
                    super::records::hs_result(w, wn, true);
                    super::records::hs_result(w, l, false);
                }
                out.push(Some(home_wins));
                continue;
            }
        };
        if stopped(w, bill, [h, a], &g, day) {
            out.push(None);
            continue;
        }
        let home_wins = if g.score[0] == g.score[1] { key & 1 == 0 } else { g.score[0] > g.score[1] };
        if let Some((ev, ids)) = g.results {
            crate::results::world_game(w, crate::player::Level::HS, ev, &|id| ids.get(&id).copied());
        }
        if let Some(situ) = g.situ {
            let year = w.year;
            if w.options.keep_game_log && w.recording {
                for (k, v) in &situ.league {
                    let e = w.game_log.level_situations.entry((year, "HS".to_string(), k.clone())).or_default();
                    super::game_log::bump(e, v);
                }
            }
            if let (Some(row), Some(l)) = (g.log, w.wlog.as_mut()) {
                l.add_situations(year, "hs", w.states[s].code.as_str(), [h, a], situ);
                l.put_packed("games-hs", row);
            }
        }
        let (wn, l) = if home_wins { (h, a) } else { (a, h) };
        let hs = w.hs_season.as_mut().unwrap();
        hs.results[wn].wins += 1;
        hs.results[l].losses += 1;
        hs.results[h].totals.add(&g.team[0], &g.team[1]);
        hs.results[a].totals.add(&g.team[1], &g.team[0]);
        for (side, school) in [(0usize, h), (1usize, a)] {
            for &(i, c, on) in &g.lines[side] {
                let pos = w.people[i].player.position;
                let e = hs.book.entry(i as u32).or_insert(HsAcc {
                    school: school as u32,
                    pos,
                    games: 0,
                    s: [0; HS_STAT_COUNT],
                });
                e.games = e.games.saturating_add(on as u8);
                for (x, y) in e.s.iter_mut().zip(c) {
                    *x = small(i32::from(*x) + y);
                }
            }
        }
        // Who missed it hurt (minor bug 315): each school's players it
        // would have dressed but for an injury.
        for &i in &g.hurt {
            if let Some(row) = w.people[i].player.history.last_mut().filter(|r| r.level == crate::player::Level::HS) {
                row.games_missed += 1;
            }
        }
        // Injuries outlast the game (update 3, A1); high schools have no
        // medical staff.
        let side = [h, a].iter().position(|&x| seat == Some(x));
        crate::training::seat::game_injuries(w, day, &g.injuries, [0.0; 2], side);
        // A disqualification sits the next game (coach fire, item 4).
        if !g.ejected.is_empty() {
            use super::folk::Team;
            super::folk::rules::game_flags(
                w,
                Level::HighSchool,
                [Team::High(h), Team::High(a)],
                &g.ejected,
                [&[], &[]],
            );
        }
        // Who has the quarterback's job after a benching.
        for (school, qbs) in [h, a].into_iter().zip(&g.qbs) {
            super::qb_job::after_game(w, super::stories::TeamKey::Hs(school as u32), qbs);
        }
        // The record store's game marks (update 3, lane L20).
        super::marks::hs_game(w, [h, a], g.score, &g.lines, g.neutral);
        let game_key = g.data.and_then(|p| w.tally_game(p));
        // Lane NB11: the prospects' game lines.
        w.tally_hs_lines(day, game_key, [h, a], &g.lines, g.score, g.neutral);
        // Ground lane G4: a big game for a kid your seat follows is news.
        super::ground::news::on_hs_game(w, day, [h, a], &g.lines);
        if let Some((full, film, replay, talks)) = g.full.as_ref() {
            w.keep_seat_game(Level::HighSchool, [h, a], full, replay.as_deref(), talks);
            w.seat_line(Level::HighSchool, [h, a], None, g.neutral);
            if let Some(o) = &watch {
                w.keep_tape(o, Level::HighSchool, [h, a], full, film);
            }
            super::stories::hs_game(w, [h, a], full);
        }
        // The storylines' look after the game (update 2, S2), for the
        // schools people follow.
        let teams = [crate::world::stories::TeamKey::Hs(h as u32), crate::world::stories::TeamKey::Hs(a as u32)];
        if w.recording && (super::storylines::detect::on(w, teams[0]) || super::storylines::detect::on(w, teams[1])) {
            let hs = w.hs_season.as_ref().unwrap();
            let playoff = week >= hs.states[s].weeks.len();
            let played = super::storylines::detect::games::Played {
                level: Level::HighSchool,
                teams,
                score: [g.score[0] as i32, g.score[1] as i32],
                stats: g.full.as_ref().map(|f| &f.0),
                postseason: playoff,
                senior_day: !playoff && hs.marks.get(h).copied().flatten().is_some_and(|m| m.1 == day),
                title: final_game,
                conf_title: false,
                rivalry: super::stories::traditions::hs_rivals(w, h, a),
                playoff,
            };
            super::storylines::detect::games::after(w, &played);
        }
        let year = w.year;
        w.charts.add(year, super::charts::HS + s as u16, &g.tally);
        w.log.hs_engine_games += 1;
        w.log.hs_totals.add(&g.team[0], &g.team[1]);
        w.log.hs_totals.add(&g.team[1], &g.team[0]);
        if w.recording {
            super::records::hs_result(w, wn, true);
            super::records::hs_result(w, l, false);
        }
        out.push(Some(home_wins));
    }
    out
}

/// Whether lightning stopped a regular-season game on its first night: the
/// rest is played the next day (Monday after a Saturday), when its result
/// is filed, or never, when only its injuries stay.
fn stopped(w: &mut World, bill: &Bill, [h, a]: [usize; 2], g: &HsPlayed, day: Date) -> bool {
    use crate::game::stats::Finish;
    let (s, week) = (bill.state, bill.week);
    let st = &w.hs_season.as_ref().unwrap().states[s];
    let off = match g.finish {
        Finish::NextDay => false,
        Finish::NoContest => true,
        _ => return false,
    };
    if week >= st.weeks.len() || st.begun(week, h, a).is_some() {
        return false;
    }
    let next = if day.weekday() == Weekday::Sat { day.add(2) } else { day.add(1) };
    let on = (!off).then_some(next);
    let yours = w.seat_school().is_some_and(|m| m == h || m == a);
    if yours {
        w.live_stopped(Level::HighSchool, [h, a], on);
    }
    w.hs_season.as_mut().unwrap().states[s].halt(week, h, a, day, on);
    if let Some(on) = on {
        super::moved::stopped(w, Level::HighSchool, [h, a], day, on);
    }
    if off {
        // A game nobody won is a no contest, not a game played: it was
        // counted when it kicked off.
        w.log.hs_no_contests += 1;
        w.log.hs_games -= 1;
        let side = [h, a].iter().position(|&x| w.seat_school() == Some(x));
        crate::training::seat::game_injuries(w, day, &g.injuries, [0.0; 2], side);
    }
    if yours {
        let (hn, an) = (w.school_name(h).to_string(), w.school_name(a).to_string());
        let text = super::storms::stopped_words(&hn, &an, on);
        w.calendar.post(
            crate::calendar::Event::new(
                day,
                Level::HighSchool,
                crate::calendar::Kind::Weather,
                crate::calendar::Loudness::Medium,
                text,
            )
            .rule("Your school")
            .hs_link(a, &an)
            .hs_link(h, &hn),
        );
    }
    true
}

/// How a state's writers rate a school (A33; lane 9 review, proposed,
/// not confirmed): only what they can know, as real media polls do. This
/// season's record and scoring margin, and before and early in the season
/// the school's name (prestige), last season's record, playoff run and
/// title, and the starters coming back. That read fades as games are
/// played. Never the team's true strength.
fn poll_score(w: &World, r: &super::season::TeamResult, h: usize) -> f64 {
    let school = &w.high_schools[h];
    let last = school.seasons.iter().rev().find(|x| x.year < w.year);
    let last_pct = last.filter(|x| x.wins + x.losses > 0).map_or(0.5, |x| x.wins as f64 / (x.wins + x.losses) as f64);
    let run = last.map_or(0.0, |x| 0.5 * x.playoff_wins.min(4) as f64 + if x.state_title { 1.0 } else { 0.0 });
    let back = school
        .roster
        .iter()
        .filter(|&&i| w.people.get(i).is_some_and(|p| p.last_role == Some(crate::player::PlayingTime::Starter)))
        .count() as f64;
    let prior = (3.0 * (school.prestige - 0.5) + 2.0 * (last_pct - 0.5) + run + 0.1 * (back - 11.0)).clamp(-4.0, 4.0);
    let g = r.games() as f64;
    let t = &r.totals;
    let margin = if t.games > 0 { (t.points_for - t.points_against) as f64 / t.games as f64 } else { 0.0 };
    r.wins as f64 - r.losses as f64 + 0.1 * margin.clamp(-30.0, 30.0) + prior * 4.0 / (4.0 + g)
}

/// A state's poll (A33): its top five, on what the writers can know.
fn poll(w: &mut World, s: usize, d: Date, which: &str) {
    if !w.recording {
        return;
    }
    let hs = w.hs_season.as_ref().unwrap();
    let mut teams: Vec<(f64, usize)> = w.states[s]
        .schools
        .iter()
        .filter(|&&h| hs.results[h].roster > 0)
        .map(|&h| (poll_score(w, &hs.results[h], h), h))
        .collect();
    teams.sort_by(|a, b| b.0.same_cmp(&a.0));
    let top: Vec<String> = teams
        .iter()
        .take(5)
        .enumerate()
        .map(|(k, &(_, h))| {
            let r = &hs.results[h];
            if r.games() == 0 {
                format!("{}. {}", k + 1, w.school_name(h))
            } else {
                format!("{}. {} ({}-{})", k + 1, w.school_name(h), r.wins, r.losses)
            }
        })
        .collect();
    if top.is_empty() {
        return;
    }
    let text = format!("{which} {} high school poll: {}.", w.states[s].code, top.join(", "));
    let mut e = Event::new(d, Level::HighSchool, Kind::Poll, Loudness::Small, text);
    for &(_, h) in teams.iter().take(5) {
        e = e.hs_link(h, w.school_name(h));
    }
    w.calendar.post(e);
    super::charts::state_poll(w, s, d, which, &teams);
}

/// The playoff field (U-d): each bracket of the state's real format, from
/// its regular season (`hs_playoffs`).
fn seed_playoffs(w: &mut World, s: usize) {
    let hs = w.hs_season.as_ref().unwrap();
    let opps = super::hs_playoffs::opponents(w.high_schools.len(), &hs.played);
    let rounds = hs.states[s].rounds.len();
    let brackets = super::hs_playoffs::build(w, s, &hs.results, &hs.district, &opps, rounds);
    let hs = w.hs_season.as_mut().unwrap();
    hs.brackets.retain(|b| b.state as usize != s);
    for b in &brackets {
        if b.champion != super::hs_playoffs::NONE {
            hs.results[b.champion as usize].state_title = true;
        }
    }
    hs.brackets.extend(brackets);
    // Your school's playoff goals read whether it made the field.
    if let Some(me) = super::front_office::school::your_school(w)
        && w.high_schools[me].state == s
        && w.hs_alive(me)
    {
        w.front_office.school.in_playoffs = true;
    }
}

/// Whether a bracket plays round `r` of state `s`.
fn in_round(b: &super::hs_playoffs::Bracket, s: usize, r: usize) -> bool {
    b.state as usize == s && !b.done() && b.round as usize == r
}

/// A state's playoff round, before anybody plays.
struct Round {
    /// Each game: (bracket, home, away, key).
    pairs: Vec<(usize, usize, usize, u64)>,
    /// Whether the home side goes through, where a side is barred.
    walkover: Vec<Option<bool>>,
    /// Which of `pairs` run on the engine, in the bill's order.
    on: Vec<usize>,
    bill: Bill,
}

impl Round {
    fn of(w: &World, s: usize, r: usize, d: Date) -> Round {
        let hs = w.hs_season.as_ref().unwrap();
        let mut pairs: Vec<(usize, usize, usize, u64)> = Vec::new();
        for (bi, b) in hs.brackets.iter().enumerate().filter(|x| in_round(x.1, s, r)) {
            for (a, h) in b.games() {
                let (a, h) = (a as usize, h as usize);
                pairs.push((bi, a, h, (a as u64) << 20 ^ h as u64));
            }
        }
        // A school its association takes out of the playoffs forfeits its place
        // to the other side (infractions lane IF7).
        let year = w.year;
        let out = |h: usize| w.infractions.held.banned(h, year);
        let walkover: Vec<Option<bool>> = pairs
            .iter()
            .map(|&(_, a, b, _)| match (out(a), out(b)) {
                (true, _) => Some(false),
                (_, true) => Some(true),
                _ => None,
            })
            .collect();
        let seat = w.seat_school();
        let yours = |a: usize, b: usize| seat.is_some_and(|x| a == x || b == x);
        // Your school's playoff game runs on the engine even in a stand-in season.
        let on: Vec<usize> = (0..pairs.len())
            .filter(|&k| walkover[k].is_none() && (hs.on_engine || yours(pairs[k].1, pairs[k].2)))
            .collect();
        let games = on.iter().map(|&k| (pairs[k].1, pairs[k].2, pairs[k].3)).collect();
        let bill = Bill {
            state: s,
            week: hs.states[s].weeks.len() + r,
            games,
            wx: weather_at(w.options.seed as u64, s, &w.states[s].code, d, 19),
            final_game: r == hs.states[s].rounds.len() - 1,
            seed: w.options.seed as u64 ^ (w.year as u64) << 24 ^ (r as u64) << 12 ^ 0x706F,
        };
        Round { pairs, walkover, on, bill }
    }
}

/// The engine games of state `s`'s playoff round on `d`, if it has one.
fn round_bill(w: &World, s: usize, d: Date) -> Option<Bill> {
    let r = w.hs_season.as_ref()?.states[s].rounds.iter().position(|&x| x == d)?;
    Some(Round::of(w, s, r, d).bill)
}

/// A playoff round: the better seed hosts until the final, which is on a
/// neutral field.
fn play_round(w: &mut World, s: usize, r: usize, d: Date, played_now: &mut Played) {
    let suspended = super::led::kickoff(w, crate::calendar::Level::HighSchool);
    let Round { pairs, walkover, on, bill } = Round::of(w, s, r, d);
    let Bill { seed, week, final_game, .. } = bill;
    let mut played: Vec<Option<bool>> = vec![None; pairs.len()];
    for (k, won) in on.iter().zip(engine_games(w, &bill, d, played_now)) {
        played[*k] = won;
    }
    let off_engine: Vec<bool> = played.iter().map(|x| x.is_none()).collect();
    let hs = w.hs_season.as_mut().unwrap();
    let mut outcomes: Vec<(usize, usize)> = Vec::new();
    let mut by_bracket: HashMap<usize, Vec<(u32, u32)>> = HashMap::new();
    let mut kept: Vec<(u8, u32, u32, u32)> = Vec::new();
    for ((&(bi, a, b, key), on), &gone) in pairs.iter().zip(played).zip(&walkover) {
        let a_wins = match on {
            Some(won) => won,
            None => {
                let home = if final_game { 0.0 } else { 0.4 };
                let p = win_chance(
                    hs.results[a].strength - adj(hs, a, week),
                    hs.results[b].strength - adj(hs, b, week),
                    HS_SPREAD,
                    home,
                );
                let won = gone.unwrap_or_else(|| key_uniform(seed, key) < p);
                let (wn, l) = if won { (a, b) } else { (b, a) };
                hs.results[wn].wins += 1;
                hs.results[l].losses += 1;
                outcomes.push((wn, l));
                won
            }
        };
        let (wn, l) = if a_wins { (a, b) } else { (b, a) };
        by_bracket.entry(bi).or_default().push((wn as u32, l as u32));
        kept.push((r as u8, a as u32, b as u32, wn as u32));
    }
    w.log.hs_games += pairs.len() as u32;
    // The world reader's game log: the games the stand-in decided (the
    // engine's games are logged as they are played).
    if w.logging() {
        for ((&(_, a, b, wn), off), gone) in kept.iter().zip(off_engine).zip(&walkover) {
            if off {
                let head = hs_head(w, s, week, d, [a as usize, b as usize], final_game);
                log_hs_standin(w, head, wn == a, gone.is_some());
            }
        }
    }
    let felt: Vec<(usize, usize)> =
        kept.iter().map(|&(_, a, b, wn)| (wn as usize, if wn == a { b } else { a } as usize)).collect();
    rooms_feel(w, &felt, true);
    let hs = w.hs_season.as_mut().unwrap();
    hs.playoff_games.extend(kept);
    for bi in 0..hs.brackets.len() {
        if !in_round(&hs.brackets[bi], s, r) {
            continue;
        }
        let res = by_bracket.remove(&bi).unwrap_or_default();
        hs.brackets[bi].advance(&res);
        let c = hs.brackets[bi].champion;
        if c != super::hs_playoffs::NONE {
            hs.results[c as usize].state_title = true;
        }
    }
    if w.recording {
        for (wn, l) in outcomes {
            super::records::hs_result(w, wn, true);
            super::records::hs_result(w, l, false);
        }
    }
    super::led::played(w, suspended);
}

/// The schools that won or shared their district this season: the best
/// district record among a district's schools that played district games
/// (a tie shares the title, as co-champions do).
fn district_champions(hs: &HsSeasonState, schools: &[usize]) -> HashSet<usize> {
    let mut best: HashMap<u32, i64> = HashMap::new();
    let rec =
        |h: usize| hs.results.get(h).map(|r| (r.conf_wins + r.conf_losses, r.conf_wins as i64 - r.conf_losses as i64));
    for &h in schools {
        if let (Some(d), Some((games, r))) = (hs.district_of(h), rec(h))
            && games > 0
        {
            let e = best.entry(d).or_insert(i64::MIN);
            *e = (*e).max(r);
        }
    }
    schools
        .iter()
        .copied()
        .filter(|&h| match (hs.district_of(h), rec(h)) {
            (Some(d), Some((games, r))) => games > 0 && best.get(&d) == Some(&r),
            _ => false,
        })
        .collect()
}

/// A state's season ends with its finals: the season's book, coaches'
/// records and reputations, all-state teams (A32) and the final poll.
pub(crate) fn finish_state(w: &mut World, s: usize, d: Date) {
    let year = w.year;
    {
        let hs = w.hs_season.as_mut().unwrap();
        hs.states[s].done = true;
        // A bracket still open on finals day (it should not be) crowns its
        // best seed left.
        for b in hs.brackets.iter_mut().filter(|b| b.state as usize == s && !b.done()) {
            if let Some(&c) = b.seeds.iter().find(|&&t| b.alive(t)) {
                b.champion = c;
                hs.results[c as usize].state_title = true;
            }
        }
    }
    show(w, s);
    poll(w, s, d, "Final");
    all_state(w, s, d);
    file_lines(w, s);
    // The row's injury is what kept him out (minor bug 315).
    if w.hs_season.as_ref().is_some_and(|hs| hs.on_engine) {
        let schools = w.states[s].schools.clone();
        for h in schools {
            let roster = w.high_schools[h].roster.clone();
            for i in roster {
                let p = &mut w.people[i];
                if p.stage == Stage::HighSchool
                    && let Some(r) = p.player.history.last_mut().filter(|r| r.level == crate::player::Level::HS)
                {
                    season::mark_real_injury(r, w.training.year_hurt.get_mut(&p.player.id));
                }
            }
        }
    }
    if !w.recording {
        return;
    }
    let schools = w.states[s].schools.clone();
    // Each school's playoff run: wins and whether it reached the last four.
    let mut champs: HashMap<usize, String> = HashMap::new();
    let mut runs: HashMap<usize, (u8, bool, Option<u8>)> = HashMap::new();
    for b in w.hs_season.as_ref().unwrap().brackets.iter().filter(|b| b.state as usize == s) {
        champs.insert(b.champion as usize, b.label.clone());
        for (k, &t) in b.seeds.iter().enumerate() {
            let reached = b.reach.get(k).copied().filter(|&r| r != u8::MAX);
            runs.insert(t as usize, (b.wins[k], b.semi[k], reached));
        }
    }
    let district_champs = district_champions(w.hs_season.as_ref().unwrap(), &schools);
    let sos = schedule_strength(w.hs_season.as_ref().unwrap(), &schools);
    for h in schools {
        let t = w.hs_season.as_ref().unwrap().results[h].clone();
        if t.games() == 0 {
            continue;
        }
        // Under the coach of most of its games; the man in the chair is read
        // on the ones he led (`led`).
        let e = super::coach::Employer::HighSchool(h);
        let coach = super::led::season_coach(w, e, year, (&t).into());
        let rest = super::led::uncredited(w, e);
        let head = w.high_schools[h].coach;
        let his = head.map_or(0.0, |c| super::led::vs_expectation(w, e, year, c, (&t).into()));
        // A state title is the man's who coached the final.
        let last = w.hs_season.as_ref().and_then(|hs| hs.states[s].rounds.last().copied());
        let away = head.zip(last).filter(|&(c, d)| super::led::missed(w, e, year, c, d));
        let title_to = match away {
            Some((_, d)) => super::led::stood_in(w, e, year, d),
            None => head,
        };
        let closed = w.infractions.held.banned(h, year);
        let school = &mut w.high_schools[h];
        school.seasons.push(HsSeason {
            year,
            wins: t.wins,
            losses: t.losses,
            state_title: t.state_title,
            coach,
            points: [t.totals.points_for.max(0) as u32, t.totals.points_against.max(0) as u32],
            playoff_wins: runs.get(&h).map_or(0, |r| r.0),
            semifinal: runs.get(&h).is_some_and(|r| r.1),
            title: if t.state_title { champs.get(&h).cloned() } else { None },
            unit: crate::world::high_school::HsUnit {
                games: t.totals.games.min(255) as u8,
                sacks: t.totals.sacks.min(65_535) as u16,
                sacks_allowed: t.totals.sacks_allowed.min(65_535) as u16,
                takeaways: t.totals.takeaways.min(65_535) as u16,
                turnovers: t.totals.turnovers.min(65_535) as u16,
                yards: t.totals.yards.max(0.0) as u32,
                yards_allowed: t.totals.yards_allowed.max(0.0) as u32,
            },
            sos: sos.get(&h).copied(),
            pass_share: crate::world::high_school::pass_share_of(t.totals.att as f64, t.totals.carries as f64),
            playoffs: runs.contains_key(&h),
            reached: runs.get(&h).and_then(|r| r.2),
            district_title: district_champs.contains(&h),
            vacated: 0,
            closed,
        });
        if t.state_title {
            school.state_titles += 1;
        }
        if let Some(c) = school.coach {
            let stage = w.high_schools[h].prestige;
            // The year's trouble in his room.
            let trouble = super::folk::offfield::incidents(w, &w.high_schools[h].roster);
            let coach = &mut w.coaches[c];
            coach.wins += rest.wins;
            coach.losses += rest.losses;
            let locker = clamp(trouble as f64 / t.roster.max(1) as f64 * 8.0, 0.0, 1.0);
            let seen = super::coach::seen_at(super::coach::CoachTier::HighSchool);
            coach.season_reputation(his, locker, true, seen);
            let won = t.state_title && title_to == Some(c);
            let title = if won { TitleKind::State } else { TitleKind::None };
            coach.title_reputation(title, true, stage, seen);
        }
        if t.state_title
            && let Some(c) = title_to
        {
            super::led::credit(w, c, e, 0, 0, 1);
        }
        // His coordinators' names move with the season too, at an
        // assistant's pace (C37).
        for c in [w.high_schools[h].oc, w.high_schools[h].dc].into_iter().flatten() {
            w.coaches[c].season_reputation(
                t.vs_expectation(),
                0.0,
                false,
                super::coach::seen_at(super::coach::CoachTier::HighSchool),
            );
        }
    }
    super::prizes::state_coaches(w, s, d);
    // Each school's season against its bar (lane PB1).
    super::bar::book_hs(w, s, year);
}

/// These schools' schedule strength this season (minor bug 362): each
/// one's opponents' average team strength, regular season and playoffs,
/// against the average of every high school team that has played, in
/// rating points. MaxPreps and CalPreps rate a schedule by its opponents
/// on one national scale, and the college column reads the same way
/// (`records::SeasonRecord::sos`). Team strength is set before the first
/// game and holds all season, so a state that finishes early reads the
/// same average as one that finishes late.
pub(crate) fn schedule_strength(hs: &HsSeasonState, schools: &[usize]) -> HashMap<usize, f32> {
    let played: Vec<f64> = hs.results.iter().filter(|r| r.games() > 0).map(|r| r.strength).collect();
    if played.is_empty() {
        return HashMap::new();
    }
    let avg = played.iter().sum::<f64>() / played.len() as f64;
    let mine: HashSet<usize> = schools.iter().copied().collect();
    let strength = |t: u32| hs.results.get(t as usize).map_or(avg, |r| r.strength);
    let mut opp: HashMap<usize, (f64, f64)> = HashMap::new();
    let games = hs.played.iter().copied().chain(hs.playoff_games.iter().map(|g| (g.1, g.2)));
    for (a, b) in games {
        for (me, them) in [(a, b), (b, a)] {
            if mine.contains(&(me as usize)) {
                let e = opp.entry(me as usize).or_default();
                e.0 += strength(them);
                e.1 += 1.0;
            }
        }
    }
    opp.into_iter().map(|(h, (sum, n))| (h, (sum / n - avg) as f32)).collect()
}

/// Each varsity player's game reps for his next step (minor bug 247): his
/// offensive and defensive snaps as a share of a full varsity starter's
/// season (`season::HS_STARTER_SNAPS`). Only varsity snaps count: other
/// schools' JV and freshman games aren't played, so your school's aren't
/// read either and it develops as any other (lane 10; a varsity-level
/// player you put on JV reads a JV starter's role that season,
/// `front_office::school::squad_roles`). A school's season counts when its
/// games were on the engine (yours always are). In such a season every
/// game is played there; a forfeit is a game nobody played, so it counts
/// as none (`engine_games`). A transfer who sat the year, a suspension that
/// kept him out of every game and the kicking spots leave it to his depth
/// chart role, and so does a school that played no game.
fn keep_reps(w: &mut World, s: usize, filed: &[(usize, HsLine)]) {
    let year = w.year;
    let Some(hs) = w.hs_season.as_ref() else { return };
    let engine = hs.on_engine;
    let seat = w.seat_school();
    let played: HashSet<usize> = filed.iter().map(|(_, l)| l.school as usize).collect();
    let lines: HashMap<usize, (f64, u32)> =
        filed.iter().map(|(i, l)| (*i, (l.get(HsStat::SnapsOff) + l.get(HsStat::SnapsDef), l.games as u32))).collect();
    let still_out = super::folk::offfield::still_out(w);
    let mut kept: Vec<(usize, Option<super::Reps>)> = Vec::new();
    for &h in &w.states[s].schools {
        let counted = (engine || seat == Some(h)) && played.contains(&h);
        for &i in &w.high_schools[h].roster {
            let p = &w.people[i];
            if p.stage != Stage::HighSchool {
                continue;
            }
            let (n, games) = lines.get(&i).copied().unwrap_or((0.0, 0));
            let sat = season::sat_season(p.last_role, games, still_out.contains(&p.player.id), 0);
            let reps = (counted && !sat && !p.player.position.is_specialist()).then_some(super::Reps {
                year,
                college: false,
                share: (n / season::HS_STARTER_SNAPS as f64) as f32,
            });
            kept.push((i, reps));
        }
    }
    for (i, reps) in kept {
        w.people[i].reps = reps;
    }
}

/// How well a state's men have played so far, from their own games
/// (`production::settle_state`): each Monday of its season, so staffs and
/// the services see it as it happens, and when the season is over.
fn show(w: &mut World, s: usize) {
    let Some(hs) = w.hs_season.as_ref().filter(|hs| hs.on_engine) else { return };
    let st = &hs.states[s];
    let part = if st.done {
        1.0
    } else {
        st.weeks.iter().filter(|&&g| g < w.today).count() as f64 / st.weeks.len().max(1) as f64
    };
    let schools = &w.states[s].schools;
    let men = schools.iter().flat_map(|&h| &w.high_schools[h].roster);
    let lines: Vec<(usize, HsLine)> =
        men.filter_map(|&i| Some((i, hs.book.get(&(i as u32))?.line(w.year, 0)))).collect();
    let sos = schedule_strength(hs, schools);
    super::production::settle_state(w, s, &lines, &sos, part);
}

/// A state's season goes on its players' records: each line to his
/// record, and into the state's record books (single season and career
/// in the state, the best ten; section 8, choice 2).
fn file_lines(w: &mut World, s: usize) {
    use super::records::{Book, RecordEntry, Scope};
    let year = w.year;
    let hs = w.hs_season.as_mut().unwrap();
    let mut mine: Vec<(usize, HsAcc)> = Vec::new();
    let schools = &w.high_schools;
    hs.book.retain(|i, e| {
        if schools[e.school as usize].state == s {
            mine.push((i as usize, e.clone()));
            false
        } else {
            true
        }
    });
    let mut filed: Vec<(usize, HsLine)> = Vec::with_capacity(mine.len());
    for (i, e) in mine {
        if e.games == 0 {
            continue;
        }
        let (ht, wt) = super::scouting::file::listed(&w.people[i].player);
        let line = e.line(year, super::scouting::file::pack_listing(ht, wt));
        w.people[i].hs_lines.reserve_exact(1);
        w.people[i].hs_lines.push(line);
        filed.push((i, line));
    }
    keep_reps(w, s, &filed);
    if !w.recording {
        return;
    }
    // The state's averages first, for the era column (lane L20).
    super::marks::hs_norms(w, s, &filed);
    for (i, line) in &filed {
        let p = &w.people[*i];
        let name = p.name.clone();
        let id = p.player.id;
        let school = line.school as usize;
        let career: Vec<&HsLine> = p.hs_lines.iter().filter(|l| w.high_schools[l.school as usize].state == s).collect();
        let first = career.first().map_or(year, |l| l.year as i32);
        let games: u32 = career.iter().map(|l| l.games as u32).sum();
        let totals: Vec<f64> = HS_BOOKS.iter().map(|&(k, _)| career.iter().map(|l| l.get(k)).sum()).collect();
        let expect = super::marks::hs_expect(w, s, line);
        // Each career line's expectation once; unknown (era 0) when a
        // season has no state norm (one before the store, say).
        let ex: Option<Vec<super::marks::Vals>> =
            career.iter().map(|l| super::marks::hs_expect_known(w, s, l)).collect();
        let cexpect: Vec<f64> =
            HS_BOOKS.iter().map(|&(_, j)| ex.as_ref().map_or(0.0, |ex| ex.iter().map(|x| x[j] as f64).sum())).collect();
        let still = p.stage == Stage::HighSchool;
        let pos = Some(line.pos);
        for (n, &(k, j)) in HS_BOOKS.iter().enumerate() {
            let v = line.get(k);
            if v <= 0.0 {
                continue;
            }
            let e = RecordEntry {
                value: v,
                id,
                name: name.clone(),
                program: school,
                year,
                from: year,
                games: line.games as u16,
                pos,
                era: super::marks::era(v, expect[j] as f64),
                ..Default::default()
            };
            super::records::place_entry(w.stats.books.entry((Scope::State(s), Book::Season(j))).or_default(), e);
            let e = RecordEntry {
                value: totals[n],
                id,
                name: name.clone(),
                program: school,
                year,
                from: first,
                live: still,
                games: games.min(u16::MAX as u32) as u16,
                pos,
                era: super::marks::era(totals[n], cexpect[n]),
                ..Default::default()
            };
            let list = w.stats.books.entry((Scope::State(s), Book::Career(j))).or_default();
            list.retain(|x| x.id != id);
            super::records::place_entry(list, e);
        }
    }
    super::marks::hs_close(w, s, &filed);
}

/// What playing for an unbeaten team is worth beside a winless one to an
/// all-state voter, in spreads of a position's starters: a league voter's
/// share (`honor_teams`; proposed, not confirmed).
const ALL_STATE_TEAM: f64 = 0.4;

/// All-state teams (A32): in each classification, the best season at each
/// spot on the first team, the next on the second. A season is read as the
/// college teams read one: his numbers against the typical starter's at his
/// spot in his classification, and a little for his team's wins. Blockers,
/// punters and snappers have no line at this level, so the coaches who vote
/// go by how good they are. Before, every spot was picked on last camp's
/// draw, whatever he did on Friday nights.
fn all_state(w: &mut World, s: usize, d: Date) {
    let groups: Vec<(u32, Vec<usize>)> = w
        .hs_season
        .as_ref()
        .unwrap()
        .groups
        .iter()
        .filter(|g| g.state == s)
        .map(|g| (g.class, g.schools.clone()))
        .collect();
    let code = w.states[s].code.clone();
    let mut named = 0;
    let men = season_men(w, s);
    let on_engine = w.hs_season.as_ref().unwrap().on_engine;
    for (class, schools) in groups {
        let mut by_pos: [Vec<(f64, usize)>; POSITION_COUNT] = Default::default();
        let mine: HashSet<usize> = schools.iter().copied().collect();
        if on_engine {
            use crate::world::pro::honors::stats_value;
            let hs = w.hs_season.as_ref().unwrap();
            let men: Vec<&SeasonMan> = men
                .iter()
                .filter(|m| mine.contains(&m.school) && m.games as u32 * 2 >= hs.results[m.school].games().max(1))
                .collect();
            let watched = |pos| matches!(pos, Position::OT | Position::IOL | Position::P | Position::LS);
            let seasons: Vec<super::award_vote::SpotSeason> = men
                .iter()
                .map(|m| {
                    let film = w.people[m.i].player.overall();
                    (m.pos, stats_value(&m.line, m.pos), film, if watched(m.pos) { 1.0 } else { 0.0 })
                })
                .collect();
            let reads = super::award_vote::against_spot(&seasons, schools.len());
            for (m, read) in men.iter().zip(reads) {
                let team = ALL_STATE_TEAM * hs.results[m.school].win_pct();
                by_pos[m.pos.index()].push((read + team, m.i));
            }
        }
        for &h in schools.iter().filter(|_| !on_engine) {
            for &i in &w.high_schools[h].roster {
                let p = &w.people[i];
                if p.stage != Stage::HighSchool || p.last_role != Some(PlayingTime::Starter) {
                    continue;
                }
                // Games missed count against him: voters reward a full season.
                let perf = p.last_performance.get().unwrap_or(p.player.overall()) - 0.6 * p.cal.hs_grade_out as f64;
                by_pos[p.player.position.index()].push((perf, i));
            }
        }
        for pos in Position::ALL {
            let list = &mut by_pos[pos.index()];
            list.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
            // A first and a second team per classification, as many at each
            // spot as start; a smaller world names fewer, rounded by a keyed
            // draw so the count is right on average.
            let per_team = crate::league::depth_slots(pos).starters as f64 * w.options.scale;
            let draw = |t: u64| {
                let u = key_uniform(
                    w.options.seed as u64 ^ 0xA115 ^ (s as u64) << 24 ^ (class as u64) << 16 ^ t,
                    pos.index() as u64,
                );
                (per_team + u).floor() as usize
            };
            let (first, second) = (draw(1), draw(2));
            for (rank, &(_, i)) in list.iter().take(first + second).enumerate() {
                let team = if rank < first { 2 } else { 1 };
                let p = &mut w.people[i];
                p.cal.all_state = p.cal.all_state.max(team);
                let age = p.player.age - 1;
                let which = if team == 2 { "first-team" } else { "second-team" };
                let cl = super::hs_playoffs::format(&code)
                    .class_label(class)
                    .map_or_else(|| format!("class {}", class + 1), str::to_string);
                p.note(format!("Named {which} all-state ({code} {cl}) at {age}."));
                named += 1;
            }
        }
    }
    w.log.hs_all_state += named;
    if w.recording {
        let text = format!("{code} all-state teams are named.");
        w.calendar.post(Event::new(d, Level::HighSchool, Kind::Award, Loudness::Small, text));
    }
}

/// SAT points a standard deviation of learning aptitude adds beyond what
/// his grades already carry (Cain, 2026-12-04; proposed, not confirmed).
const TEST_APTITUDE: f64 = 40.0;
/// A sitting's own luck (90 before aptitude; cut so the spread of scores
/// grows only about 3%).
const TEST_LUCK: f64 = 60.0;

/// A test Saturday (A30): juniors and seniors take the SAT or ACT (on the
/// SAT scale), best score kept. Most take it in the spring of junior year
/// and retake in the fall; scores follow grades, work habits and his
/// learning aptitude (proposed, not confirmed: mean 1050 at a 2.9 GPA, 300
/// points per GPA point, 40 a standard deviation of aptitude beyond his
/// grades, 60 a sitting). With the aptitude in his grades, a score reads
/// his aptitude at about 0.55, his grades a little more.
fn test_day(w: &mut World, d: Date) {
    let (y, m, _) = d.parts();
    let seed = w.options.seed as u64 ^ (d.0 as u64) << 16 ^ 0x5341;
    let mut taken = 0;
    for p in w.people.iter_mut() {
        if p.stage != Stage::HighSchool {
            continue;
        }
        // Juniors in the spring, seniors in the fall; seniors still short retake in the spring.
        let junior_spring = m <= 6 && p.class_of == y + 1;
        let senior_fall = m >= 8 && p.class_of == y + 1;
        let senior_retake = m <= 6 && p.class_of == y && p.cal.test_score.is_some_and(|s| s < 1000);
        if !(junior_spring || senior_fall || senior_retake) {
            continue;
        }
        let id = p.player.id as u64;
        let chance = match p.cal.test_score {
            None => 0.3,
            Some(s) if s < 1000 => 0.25,
            Some(_) => 0.05,
        };
        // Through the class of 2020 a score short of the NCAA's sliding scale
        // keeps him out, so the staffs that want him have him sit again.
        let short = p.class_of <= 2020
            && p.cal.test_score.is_some()
            && super::recruiting::eligibility_gpa(p.bg.gpa, p.cal.test_score, p.class_of) < p.bg.gpa;
        let chance = if short { chance + (1.0 - chance) * super::recruiting::pursued(&w.programs, p) } else { chance };
        if key_uniform(seed, id) >= chance {
            continue;
        }
        let raw = 1050.0
            + 300.0 * (p.bg.gpa - 2.9)
            + 20.0 * (p.player.personality.work_ethic - 10.0)
            + TEST_APTITUDE * p.player.personality.traits.aptitude_z()
            + TEST_LUCK * key_normal(seed ^ 1, id);
        let score = (clamp(raw, 400.0, 1600.0) / 10.0).round() as u32 * 10;
        p.cal.test_score = Some(p.cal.test_score.map_or(score, |s| s.max(score)));
        taken += 1;
    }
    if w.recording && taken > 0 {
        let which = if SAT_DATES.iter().any(|&(mm, n)| mm == m && Date::nth_weekday(y, mm, Weekday::Sat, n) == d) {
            "SAT"
        } else {
            "ACT"
        };
        let text = format!("{which} test day: {taken} high school players sit the test.");
        w.calendar.post(Event::new(d, Level::Recruiting, Kind::Academic, Loudness::Small, text));
    }
}

// --- Spring ball as a breakout stage (T4.1) ---------------------------------------------

/// How right the mix is for a spring step (T4.1): work ethic,
/// coachability, a good position coach, open reps on the depth chart, a body
/// still filling out and room under his hidden ceiling. About zero is average.
fn spring_mix(w: &World, i: usize, teaching: f64, open: bool) -> f64 {
    let p = &w.people[i];
    let pers = &p.player.personality;
    let pos = p.player.position;
    let mut room = 0.0;
    let mut n = 0.0;
    let grown = p.player.outlook_ratings();
    for key in crate::attributes::Attr::ALL {
        if crate::positions::weight(pos, key) == 0.0 {
            continue;
        }
        room += (grown.get(key) - p.player.attributes.get(key)).max(0.0);
        n += 1.0;
    }
    let room = room / f64::max(n, 1.0);
    let body = if p.player.age <= 19 { 0.3 } else { 0.0 };
    0.3 * (pers.work_ethic - 10.0) / 3.0
        + 0.2 * (p.player.takes_teaching() - 10.0) / 3.0
        + 0.25 * (teaching - 10.0) / 3.0
        + 0.35 * (room - 8.0) / 4.0
        + if open { 0.35 } else { -0.2 }
        + body
}

/// The share of eligible players who make a real spring step: about the top
/// 3% (proposed, not confirmed).
const SPRING_SHARE: f64 = 0.03;
/// The share of notices that land (T4.1: some don't pan out): about half
/// (the build's pick, proposed, not confirmed). Only a noticed player can
/// step, so a staff tips about twice as many players as step.
const NOTICES_LAND: f64 = 0.5;

/// The age on his latest season row (`Person::row_age`).
fn row_age(p: &super::Person) -> u32 {
    p.row_age()
}

/// An early enrollee in his first college spring (F2): his latest row is
/// still his high school senior season, so a spring step there belongs to
/// his first college row, which opens with it at fall camp.
fn before_first_college_row(p: &super::Person) -> bool {
    p.stage == Stage::College && p.player.history.last().is_none_or(|h| !h.level.is_college())
}

/// The value the top `share` of `values` clear.
fn top_bar(values: &[f64], share: f64) -> f64 {
    if values.is_empty() {
        return f64::INFINITY;
    }
    let mut v = values.to_vec();
    v.sort_by(|a, b| b.same_cmp(a));
    let k = ((share * v.len() as f64).round() as usize).clamp(1, v.len());
    v[k - 1]
}

/// Whether a player's spot is open: no more than one healthy player ahead of
/// him at his position on the roster.
fn open_reps(w: &World, roster: &[usize], i: usize) -> bool {
    let p = &w.people[i];
    let mine = p.player.overall();
    let ahead = roster
        .iter()
        .filter(|&&j| {
            j != i
                && w.people[j].player.position == p.player.position
                && matches!(w.people[j].stage, Stage::College | Stage::HighSchool)
                && w.people[j].player.overall() > mine
        })
        .count();
    ahead <= crate::league::depth_slots(p.player.position).starters
}

/// Spring steps a player has made: at most two in a career (part B 43, Cain's call).
fn spring_steps(p: &super::Person) -> usize {
    p.player.history.iter().filter(|r| r.spring_gain.is_some()).count() + p.cal.spring_gain_ahead.is_some() as usize
}

/// The spring candidates: (person, his position coach's teaching, open reps).
fn college_spring_candidates(w: &World) -> Vec<(usize, f64, bool)> {
    let year = w.year;
    // Read only, so worked out on all cores; the list keeps the people order.
    w.people
        .par_iter()
        .enumerate()
        .filter_map(|(i, p)| {
            // True freshmen (early enrollees), redshirt freshmen and sophomores.
            if p.stage != Stage::College || p.college_seasons > 1 || p.class_of < year - 1 || spring_steps(p) >= 2 {
                return None;
            }
            // Short of the grades after the fall term: no spring practice (A23).
            if p.cal.fall_ineligible {
                return None;
            }
            let c = p.college?;
            let prog = &w.programs[c];
            let group = super::coach::Group::of(p.player.position);
            let teaching =
                prog.position_coaches[group as usize].or(prog.head_coach).map_or(9.0, |c| w.coaches[c].teaching(group));
            Some((i, teaching, open_reps(w, &prog.roster, i)))
        })
        .collect()
}

fn hs_spring_candidates(w: &World) -> Vec<(usize, f64, bool)> {
    w.people
        .par_iter()
        .enumerate()
        .filter_map(|(i, p)| {
            if p.stage != Stage::HighSchool || !(15..=16).contains(&p.school_age()) || spring_steps(p) >= 2 {
                return None;
            }
            let school = &w.high_schools[p.hs];
            if !hs_calendar(&w.states[school.state].code).spring_ball {
                return None;
            }
            let group = super::coach::Group::of(p.player.position);
            let teaching = school.coach.map_or(7.0, |c| w.coaches[c].teaching(group));
            Some((i, teaching, open_reps(w, &school.roster, i)))
        })
        .collect()
}

/// Notices early in spring (T4.1): the staff reads the mix, sharper with a
/// better staff, so some notices don't pan out. A step never comes without
/// one.
fn notices(w: &mut World, cands: &[(usize, f64, bool)], d: Date, college: bool) {
    let seed = w.options.seed as u64 ^ (w.year as u64) << 20 ^ if college { 0x5350 } else { 0x5348 };
    let mut n = 0;
    let reads: Vec<f64> = cands
        .iter()
        .map(|&(i, teaching, open)| {
            let mix = spring_mix(w, i, teaching, open);
            let sd = clamp(0.45 - 0.03 * (teaching - 10.0), 0.2, 0.8);
            mix + sd * key_normal(seed, w.people[i].player.id as u64)
        })
        .collect();
    let bar = top_bar(&reads, SPRING_SHARE / NOTICES_LAND);
    for (&(i, _, _), &read) in cands.iter().zip(&reads) {
        if read < bar {
            continue;
        }
        n += 1;
        let p = &mut w.people[i];
        p.cal.spring_notice = true;
        let first = p.name.split_whitespace().next().unwrap_or("He").to_string();
        let what = match super::coach::Group::of(p.player.position) {
            super::coach::Group::OL | super::coach::Group::DL => {
                "keeps his weight up and keeps winning his one-on-ones"
            }
            super::coach::Group::QB => "keeps reading it this fast and keeps his feet clean",
            _ => "keeps stacking good days and keeps his footwork sharp",
        };
        let age = row_age(p);
        p.note_again(format!("Spring notice at {age}: if {first} {what}, he'll likely make a big step."), || {
            format!("Spring notice again at {age}: if {first} {what}, he'll likely make a big step.")
        });
        if college && p.stars >= 4 {
            let text = format!("Spring practice: {} is turning heads.", p.name);
            let prog = p.college;
            let mut e =
                Event::new(d, Level::College, Kind::Breakout, Loudness::Small, text).person(p.player.id, &p.name);
            if let Some(c) = prog {
                e = e.program(c);
            }
            w.calendar.post(e);
        }
    }
    w.log.spring_notices += n;
}

/// By the spring game the step lands, or the notice fizzles (T4.1). Only a
/// noticed player can step: the better half of the notices by the mix land.
/// The step closes 12-30% of the gap to his ceilings (proposed, not
/// confirmed) and goes on his latest season row, so the row's end runs
/// through it. An early enrollee's first college spring step opens his
/// first college row instead (F2).
fn jumps(w: &mut World, cands: &[(usize, f64, bool)], d: Date, college: bool) {
    let seed = w.options.seed as u64 ^ (w.year as u64) << 20 ^ if college { 0x5347 } else { 0x5346 };
    let (mut breakouts, mut fizzles) = (0, 0);
    let noticed: Vec<(usize, f64, bool)> =
        cands.iter().copied().filter(|&(i, _, _)| w.people[i].cal.spring_notice).collect();
    // The mix is the cause; a little luck in how it lands.
    let lands: Vec<f64> = noticed
        .iter()
        .map(|&(i, teaching, open)| {
            spring_mix(w, i, teaching, open) + 0.25 * key_normal(seed, w.people[i].player.id as u64)
        })
        .collect();
    let bar = top_bar(&lands, NOTICES_LAND);
    for (&(i, _, _), &land) in noticed.iter().zip(&lands) {
        let id = w.people[i].player.id as u64;
        let p = &mut w.people[i];
        p.cal.spring_notice = false;
        let mut gain = 0.0;
        if land >= bar {
            let share = 0.12 + 0.18 * key_uniform(seed ^ 1, id);
            let before = p.player.attributes;
            gain = crate::development::spring_jump(&mut p.player, share, &mut p.rng);
            // Under half a point is no step: he had no room left to make one.
            if gain < 0.5 {
                p.player.attributes = before;
            }
        }
        let age = row_age(p);
        if gain < 0.5 {
            fizzles += 1;
            p.note_again(format!("At {age} the spring step he was tipped for didn't come."), || {
                format!("At {age} the spring step he was tipped for again didn't come.")
            });
            continue;
        }
        if college && before_first_college_row(p) {
            p.cal.spring_gain_ahead = Some(p.cal.spring_gain_ahead.unwrap_or(0.0) + gain);
        } else {
            crate::development::record_spring_step(&mut p.player, gain);
        }
        breakouts += 1;
        let r#where = if college { "spring practice" } else { "spring ball" };
        p.note_again(format!("Broke out in {where} at {age}, as his coaches had hinted."), || {
            format!("Broke out again in {where} at {age}, as his coaches had hinted.")
        });
        if college && (p.stars >= 4 || gain >= 4.0) {
            // In a beat writer's words: how much his rating grew is his
            // staff's read, never the news.
            let text = if gain >= 4.0 {
                format!("{} is the talk of spring practice: a big step up since the winter.", p.name)
            } else {
                format!("{} breaks out in spring practice.", p.name)
            };
            let prog = p.college;
            let mut e =
                Event::new(d, Level::College, Kind::Breakout, Loudness::Medium, text).person(p.player.id, &p.name);
            if let Some(c) = prog {
                e = e.program(c);
            }
            w.calendar.post(e);
        }
    }
    w.log.spring_breakouts += breakouts;
    w.log.spring_fizzles += fizzles;
}

/// College spring practice opens: notices (T4.1).
pub(crate) fn spring_notices(w: &mut World) {
    let d = w.today;
    let cands = college_spring_candidates(w);
    notices(w, &cands, d, true);
}

/// The spring game: the college steps land.
pub(crate) fn spring_game(w: &mut World) {
    let d = w.today;
    let cands = college_spring_candidates(w);
    jumps(w, &cands, d, true);
    if w.recording {
        w.calendar.post(Event::new(
            d,
            Level::College,
            Kind::Practice,
            Loudness::Small,
            "Spring games around the country.",
        ));
    }
}

fn spring_notices_hs(w: &mut World, d: Date) {
    let cands = hs_spring_candidates(w);
    notices(w, &cands, d, false);
}

fn spring_jumps_hs(w: &mut World, d: Date) {
    let cands = hs_spring_candidates(w);
    jumps(w, &cands, d, false);
}

// --- All-star games --------------------------------------------------------------------

/// Places on a January high school all-star game's two rosters by
/// position (part D 6): about a real roster's shape, with one kicker,
/// punter and snapper a side.
const ALL_STAR_PLACES: [(Position, usize); 14] = [
    (Position::QB, 6),
    (Position::RB, 6),
    (Position::WR, 12),
    (Position::TE, 4),
    (Position::OT, 8),
    (Position::IOL, 8),
    (Position::EDGE, 8),
    (Position::DT, 8),
    (Position::LB, 10),
    (Position::CB, 10),
    (Position::S, 8),
    (Position::K, 2),
    (Position::P, 2),
    (Position::LS, 2),
];

/// A January high school all-star game names its rosters in the senior
/// fall (part B 35): the All-American Bowl in mid-October, the Polynesian
/// Bowl from what is left in November. Invitations follow the services'
/// ranking at each position (part D 5), the specialists the camps' stars;
/// the Polynesian Bowl looks first at players of Polynesian heritage.
pub(crate) fn all_star_rosters(w: &mut World, name: &'static str) {
    if w.year < all_star_first_season(name) {
        return;
    }
    let d = w.today;
    let class = w.year + 1;
    let seed = w.options.seed as u64 ^ (class as u64) << 16 ^ name.len() as u64;
    let poly = name.starts_with("Polynesian");
    let scale = w.options.scale;
    let played = super::recruiting::hs_played(w);
    let mut invited = 0u32;
    for (pos, places) in ALL_STAR_PLACES {
        let mut pool: Vec<(f64, usize)> = w
            .people
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.stage == Stage::HighSchool
                    && p.class_of == class
                    && p.player.position == pos
                    && p.cal.hs_all_star.is_none()
                    && (p.stars >= 3 || p.camp_stars >= 3)
            })
            .map(|(i, p)| {
                let stars = if pos.is_specialist() { p.camp_stars } else { p.stars } as f64;
                let read = p.cal.service_read.get().unwrap_or(p.player.overall());
                let mut score = 10.0 * stars
                    + 0.25 * film_raw(p, &played)
                    + 0.75 * read
                    + 0.3 * key_normal(seed, p.player.id as u64);
                if poly && p.ethnicity == super::ethnicity::Ethnicity::Polynesian {
                    score += 15.0;
                }
                (score, i)
            })
            .collect();
        pool.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        let size = ((places as f64 * scale).round() as usize).max(1);
        for &(_, i) in pool.iter().take(size) {
            let p = &mut w.people[i];
            p.cal.hs_all_star = Some(name);
            let age = row_age(p);
            p.note(format!("Invited to the {name} at {age}, in his senior season."));
            invited += 1;
        }
    }
    w.log.all_star_invites += invited;
    if w.recording {
        let text = format!("The {name} names its rosters: {invited} seniors invited.");
        w.calendar.post(Event::new(d, Level::HighSchool, Kind::Signing, Loudness::Small, text));
    }
}

/// The game itself in January: everyone invited plays, early enrollees
/// included (part D 7: they report to campus right after it).
pub(crate) fn all_star_game(w: &mut World, name: &'static str) {
    if w.year < all_star_first_season(name) {
        return;
    }
    let d = w.today;
    let class = w.year + 1;
    let mut played = 0;
    for p in w.people.iter_mut() {
        if p.class_of == class
            && p.cal.hs_all_star == Some(name)
            && matches!(p.stage, Stage::HighSchool | Stage::College)
        {
            // The age on his senior season's row (the game is in its offseason).
            let age = row_age(p);
            p.note(format!("Played in the {name} at {age}."));
            played += 1;
        }
    }
    if w.recording {
        let text = format!("The {name} is played, {played} seniors on its rosters.");
        w.calendar.post(Event::new(d, Level::HighSchool, Kind::Game, Loudness::Medium, text));
    }
}

/// The first football season of a January high school all-star game (from
/// memory, to verify): the All-American Bowl's first game was Dec 30, 2000
/// (the 2000 season), the Polynesian Bowl's in January 2017 (the 2016
/// season).
pub(crate) fn all_star_first_season(name: &str) -> i32 {
    if name.starts_with("Polynesian") { 2016 } else { 2000 }
}

/// Each state's all-star game for its graduating seniors, late May.
fn state_all_stars(w: &mut World, d: Date) {
    let year = w.year;
    let mut states_played = std::collections::BTreeSet::new();
    for p in w.people.iter_mut() {
        if p.stage == Stage::HighSchool && p.class_of == year && p.cal.all_state >= 2 {
            states_played.insert(p.home_state);
            let age = row_age(p);
            p.note(format!("Played in his state's high school all-star game at {age}."));
        }
    }
    if w.recording && !states_played.is_empty() {
        let text = format!("{} states hold their high school all-star games.", states_played.len());
        w.calendar.post(Event::new(d, Level::HighSchool, Kind::Game, Loudness::Small, text));
    }
}

/// The class that are seniors today in a state (none: the country's
/// middle day): the grades move up the day after the state's last day of
/// school (`anchors::hs_year_end`). Every screen and talk reads a high
/// schooler's grade here.
pub fn seniors(w: &World, state: Option<usize>) -> i32 {
    crate::calendar::anchors::hs_seniors(w.today, state.and_then(|s| w.states.get(s)).map(|s| s.code.as_str()))
}

/// The state a high schooler's school is in.
pub fn state_of(w: &World, p: &super::Person) -> Option<usize> {
    w.high_schools.get(p.hs).map(|s| s.state)
}

/// His grade today, 9 to 12, by his school's state.
pub fn grade(w: &World, p: &super::Person) -> u32 {
    grade_of(w, p.class_of, state_of(w, p))
}

/// A class's grade today in a state, 9 to 12.
pub fn grade_of(w: &World, class_of: i32, state: Option<usize>) -> u32 {
    (12 - (class_of - seniors(w, state)).clamp(0, 3)) as u32
}

/// Whether a high school senior's school year is over today, so a college
/// can take him (summer enrollment): after his state's last day of school.
/// Anyone not in a high school is free to come.
pub fn school_out(w: &World, p: &super::Person) -> bool {
    if p.stage != Stage::HighSchool {
        return true;
    }
    let code = state_of(w, p).and_then(|s| w.states.get(s)).map(|s| s.code.as_str());
    w.today > crate::calendar::anchors::hs_year_end(code, w.today.year())
}

/// The day a signed man comes to campus for summer school, whatever day
/// it is: summer enrollment (`enrollment`, the first Monday of June) for
/// everyone, except a senior still in high school, who comes the day after
/// his state's last day of school when that is later (New York, up to the
/// end of June), or once his summer course is over when he needs one to
/// enroll (`classes::summers`). `recruiting::enroll` and `late_enroll_day`
/// bring him on the same day; every screen that says when he joins reads
/// this.
pub fn arrival_day(w: &World, p: &super::Person, enrollment: Date) -> Date {
    if p.stage != Stage::HighSchool {
        return enrollment;
    }
    let code = state_of(w, p).and_then(|s| w.states.get(s)).map(|s| s.code.as_str());
    let day = crate::calendar::anchors::hs_year_end(code, enrollment.year()).add(1).max(enrollment);
    // One who still needs a core course finishes summer school first.
    super::classes::summers::home_until(w, p).map_or(day, |d| d.max(day))
}

/// The men program `j` has signed who are still in high school and come to
/// campus after the first Monday of June, each with his day: the freshmen
/// the roster, the tryout's room and the Calendar's "Freshmen arrive" wait
/// for. Early enrollees are on campus already. Sorted by day.
pub fn late_arrivals(w: &World, j: usize) -> Vec<(usize, Date)> {
    let mut v: Vec<(usize, Date)> = w
        .kept_signees(j)
        .into_iter()
        .filter_map(|i| {
            let p = &w.people[i];
            let s = p.cal.signed?;
            if s.program != j || p.stage != Stage::HighSchool {
                return None;
            }
            let monday = crate::calendar::YearDates::new(p.class_of).summer_enrollment;
            let day = arrival_day(w, p, monday);
            (day > monday).then_some((i, day))
        })
        .collect();
    v.sort_by_key(|&(i, d)| (d, i));
    v
}

/// The days after summer enrollment on which a state's school year has just
/// ended, so its seniors who signed can come to campus (`recruiting::enroll`).
pub fn late_enroll_day(d: Date, enrollment: Date) -> bool {
    d > enrollment
        && d.month() == 6
        && crate::calendar::data::HS_YEAR_END
            .iter()
            .any(|(c, _)| crate::calendar::anchors::hs_year_end(Some(c), d.year()).add(1) == d)
}

/// Whether a state's school year is out for the summer today: after its
/// last day and before its school starts, when the grades are rising ones.
pub fn summer(w: &World, state: Option<usize>) -> bool {
    let code = state.and_then(|s| w.states.get(s)).map(|s| s.code.as_str());
    let end = crate::calendar::anchors::hs_year_end(code, w.today.year());
    w.today > end && w.today < w.dates.hs_school_start
}

/// The day a year's new class joins the high school rosters: the school
/// year's start, or ten days before the earliest state's first game when
/// that is sooner. One rule for the season (`new_season`) and for the
/// Calendar's note on the day (playtest bug 8).
pub fn class_day(school_start: Date, earliest_state_start: Date) -> Date {
    school_start.min(earliest_state_start.add(-10))
}

/// The day June transfers and reclasses happen: after the school year
/// ends, on June 15 of the football year.
pub fn transfer_day(season: i32) -> Date {
    Date::ymd(season, 6, 15)
}

/// The high schools that played on a day: their regular season's week, or a
/// playoff round.
pub(crate) fn played_on(w: &World, d: Date) -> Vec<usize> {
    let Some(hs) = w.hs_season.as_ref() else { return Vec::new() };
    let mut v = Vec::new();
    for g in &hs.groups {
        let st = &hs.states[g.state];
        for k in st.weeks_on(d) {
            let games = g.schedule.get(k).into_iter().flatten();
            v.extend(games.filter(|x| st.game_on(k, x.0, x.1) == Some(d)).flat_map(|&(a, b)| [a, b]));
        }
    }
    for g in &hs.playoff_games {
        let round = w.high_schools.get(g.1 as usize).and_then(|s| hs.states.get(s.state)?.rounds.get(g.0 as usize));
        if round == Some(&d) {
            v.extend([g.1 as usize, g.2 as usize]);
        }
    }
    v
}

/// The year's high school dates in a state, for tests and the screens.
pub fn state_season_dates(code: &str, year: i32) -> (Date, Date, Date) {
    let c = hs_calendar(code);
    (
        shifted(c.start.0, c.start.1, year, labor_day),
        shifted(c.playoffs.0, c.playoffs.1, year, thanksgiving),
        shifted(c.finals.0, c.finals.1, year, thanksgiving),
    )
}

/// A school in its classification's standings: (school, wins, losses).
pub type HsStanding = (usize, u32, u32);

/// A high school game on this season's schedule, for the screens.
#[derive(Clone, Debug)]
pub struct HsFixture {
    /// The day it is played (a storm can move it off its week's Friday).
    pub date: Date,
    /// Its regular week, from 0.
    pub week: usize,
    pub home: usize,
    pub away: usize,
    /// A playoff game (rounds are filled in as the field is set).
    pub playoff: bool,
}

impl World {
    /// The schools still alive with a school in its playoff bracket.
    pub fn hs_playoff_field(&self, h: usize) -> Vec<usize> {
        let Some(hs) = self.hs_season.as_ref() else { return Vec::new() };
        hs.brackets
            .iter()
            .filter(|b| b.alive(h as u32))
            .flat_map(|b| b.seeds.iter().copied().filter(|&t| b.alive(t)))
            .map(|t| t as usize)
            .filter(|&x| x != h)
            .collect()
    }

    /// A school's regular season this year (empty before the schedule is
    /// made in the summer), each game on the day it is played; a game a
    /// storm called off is not in it (`hs_storms`).
    pub fn hs_fixtures(&self, h: usize) -> Vec<HsFixture> {
        let Some(hs) = self.hs_season.as_ref() else { return Vec::new() };
        let Some(state) = self.high_schools.get(h).map(|s| s.state) else { return Vec::new() };
        let mut out = Vec::new();
        // A game is filed under the home team's classification, so a road
        // game at a school of another class is in that class's group.
        for g in hs.groups.iter().filter(|g| g.state == state) {
            let st = &hs.states[g.state];
            for (k, week) in g.schedule.iter().enumerate() {
                if let Some(&(home, away)) = week.iter().find(|&&(a, b)| a == h || b == h)
                    && let Some(date) = st.game_on(k, home, away)
                {
                    out.push(HsFixture { date, week: k, home, away, playoff: false });
                }
            }
        }
        out.sort_by_key(|f| f.date);
        out
    }

    /// What storms did to a school's regular season: each game's first day,
    /// and where it went.
    pub(crate) fn hs_storms(&self, h: usize) -> Vec<(Date, Later)> {
        let Some(st) = self.high_schools.get(h).and_then(|x| self.hs_season.as_ref()?.states.get(x.state)) else {
            return Vec::new();
        };
        st.later
            .iter()
            .filter(|x| x.home as usize == h || x.away as usize == h)
            .filter_map(|x| Some((*st.weeks.get(x.week as usize)?, *x)))
            .collect()
    }

    /// A school's next playoff game once its bracket sets it: (date, home,
    /// away), the better seed hosting.
    pub(crate) fn hs_playoff_next(&self, h: usize) -> Option<(Date, usize, usize)> {
        let hs = self.hs_season.as_ref()?;
        let state = self.high_schools.get(h)?.state;
        let st = hs.states.get(state)?;
        hs.brackets.iter().filter(|b| b.state as usize == state && !b.done()).find_map(|b| {
            let (home, away) = b.games().into_iter().find(|g| g.0 as usize == h || g.1 as usize == h)?;
            Some((*st.rounds.get(b.round as usize)?, home as usize, away as usize))
        })
    }

    /// A school's classification this season: its name and every school's
    /// (school, wins, losses), best first.
    pub fn hs_standings(&self, h: usize) -> Option<(String, Vec<HsStanding>)> {
        let hs = self.hs_season.as_ref()?;
        let g = hs.groups.iter().find(|g| g.schools.contains(&h))?;
        let mut rows: Vec<(usize, u32, u32)> = g
            .schools
            .iter()
            .filter(|&&s| hs.results.get(s).is_some_and(|r| r.roster > 0))
            .map(|&s| (s, hs.results[s].wins, hs.results[s].losses))
            .collect();
        rows.sort_by_key(|&(_, wn, l)| (std::cmp::Reverse(wn), l));
        let f = super::hs_playoffs::format(&self.states[g.state].code);
        let name = f.class_label(g.class).map_or_else(|| format!("class {}", g.class + 1), str::to_string);
        Some((format!("{} {name}", self.states[g.state].code), rows))
    }

    /// Whether a school is in its state's playoff field and still alive.
    pub fn hs_alive(&self, h: usize) -> bool {
        self.hs_season.as_ref().is_some_and(|hs| hs.brackets.iter().any(|b| b.alive(h as u32)))
    }

    /// The date of a school's next playoff game: its round in its state's
    /// bracket (the next one after a bye; a bracket that starts late starts
    /// at its own round), or, before the state draws its brackets (on its
    /// first round's morning), in the field its results will draw
    /// (`hs_playoffs::build`, as `seed_playoffs` draws it). None out of the
    /// field, or crowned without a game.
    pub(crate) fn hs_next_round(&self, h: usize) -> Option<Date> {
        let hs = self.hs_season.as_ref()?;
        let s = self.high_schools.get(h)?.state;
        let st = hs.states.get(s).filter(|st| !st.done)?;
        let me = h as u32;
        let next = |b: &super::hs_playoffs::Bracket| -> Option<Date> {
            if !b.alive(me) {
                return None;
            }
            let plays = b.games().iter().any(|&(x, y)| x == me || y == me);
            st.rounds.get(b.round as usize + usize::from(!plays)).copied()
        };
        if hs.brackets.iter().any(|b| b.state as usize == s) {
            return hs.brackets.iter().filter(|b| b.state as usize == s).find_map(next);
        }
        let opps = super::hs_playoffs::opponents(self.high_schools.len(), &hs.played);
        super::hs_playoffs::build(self, s, &hs.results, &hs.district, &opps, st.rounds.len()).iter().find_map(next)
    }

    /// The day this year's new class joins the high school rosters.
    pub fn hs_class_day(&self) -> Option<Date> {
        self.hs_season.as_ref().map(|hs| hs.class_day)
    }

    /// Whether a high schooler is ruled out for grades for his team's next
    /// game (minor bug B23): a grade bit on the first week or round of his
    /// state's season still to come.
    pub fn hs_grade_out_now(&self, i: usize) -> bool {
        let Some(hs) = self.hs_season.as_ref() else { return false };
        let Some(&mask) = hs.grade_weeks.get(&i) else { return false };
        // The transfer's sit weeks are his sit, not his grades.
        let mask = mask & !hs.sat_weeks.get(&i).copied().unwrap_or(0);
        let Some(h) = self.people.get(i).map(|p| p.hs) else { return false };
        let Some(st) = self.high_schools.get(h).and_then(|x| hs.states.get(x.state)) else { return false };
        if st.done {
            return false;
        }
        let today = self.today;
        st.weeks.iter().chain(st.rounds.iter()).position(|&d| d >= today).is_some_and(|k| k < 32 && mask >> k & 1 == 1)
    }

    /// A school's state season this year: its regular-season Fridays, its
    /// playoff rounds and whether it is over.
    pub fn hs_weeks(&self, h: usize) -> Option<(Vec<Date>, Vec<Date>, bool)> {
        let hs = self.hs_season.as_ref()?;
        let st = hs.states.get(self.high_schools.get(h)?.state)?;
        Some((st.weeks.clone(), st.rounds.clone(), st.done))
    }

    /// A school's record this season, if its season has started. On the
    /// new football year's first day, before that day runs, the season held
    /// is still last year's, which is not this season's record.
    pub fn hs_record(&self, h: usize) -> Option<(u32, u32)> {
        let hs = self.hs_season.as_ref()?;
        let st = hs.states.get(self.high_schools.get(h)?.state)?;
        if st.start.year() < self.year {
            return None;
        }
        let r = hs.results.get(h)?;
        Some((r.wins, r.losses))
    }

    /// The schools whose players have engine lines in the season being
    /// played (their lines are filed at each state's finals).
    pub fn hs_schools_with_lines(&self) -> std::collections::BTreeSet<usize> {
        self.hs_season.as_ref().map_or_else(Default::default, |hs| {
            hs.book.values().filter(|e| e.games > 0).map(|e| e.school as usize).collect()
        })
    }

    /// Games lightning stopped that wait for their last quarters: they
    /// count as games already, and as nobody's result until they end.
    pub fn hs_games_waiting(&self) -> u32 {
        let waits = |x: &Later| x.begun.is_some() && x.on.is_some_and(|d| d >= self.today);
        self.hs_season
            .as_ref()
            .map_or(0, |hs| hs.states.iter().flat_map(|s| &s.later).filter(|x| waits(x)).count() as u32)
    }
}

/// Whether a school won or shared its district this season: the best
/// district record among its district's schools (update 2, lane 2).
pub(crate) fn district_champion(w: &World, h: usize) -> bool {
    let Some(s) = w.hs_season.as_ref() else { return false };
    let Some(&d) = s.district.get(h) else { return false };
    if d == super::hs_playoffs::NONE {
        return false;
    }
    let mut rec: HashMap<u32, (u32, u32)> = HashMap::new();
    for &(win, lose) in &s.played {
        if s.district.get(win as usize) == Some(&d) && s.district.get(lose as usize) == Some(&d) {
            rec.entry(win).or_default().0 += 1;
            rec.entry(lose).or_default().1 += 1;
        }
    }
    let pct = |x: &(u32, u32)| x.0 as f64 / (x.0 + x.1).max(1) as f64;
    let Some(mine) = rec.get(&(h as u32)).map(pct) else { return false };
    rec.values().all(|x| pct(x) <= mine + 1e-9)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WorldOptions;
    use std::collections::BTreeSet;

    #[test]
    fn schedule_strength_reads_the_opponents_not_the_class() {
        // Minor bug 362: a schedule is rated by its opponents against the
        // average high school team (MaxPreps, CalPreps), so a small school
        // that plays strong teams reads harder than a big one that doesn't.
        let w = World::empty(WorldOptions { scale: 1.0, ..Default::default() });
        let mut hs = new_season(&w);
        let classes =
            |s: usize| w.states[s].schools.iter().map(|&h| w.high_schools[h].classification).collect::<BTreeSet<_>>();
        let s =
            (0..w.states.len()).find(|&s| classes(s).len() >= 2 && w.states[s].schools.len() >= 8).expect("a state");
        let schools = w.states[s].schools.clone();
        let class = |h: usize| w.high_schools[h].classification;
        let big = *schools.iter().min_by_key(|&&h| class(h)).unwrap();
        let small = *schools.iter().max_by_key(|&&h| class(h)).unwrap();
        assert!(class(big) < class(small), "class 0 is the biggest");
        let rest: Vec<usize> = schools.iter().copied().filter(|&h| h != big && h != small).collect();
        let (strong, weak, idle) = ([rest[0], rest[1]], [rest[2], rest[3]], rest[4]);
        // Every team 40 but two at 60 and two at 20: the average stays 40.
        for r in hs.results.iter_mut() {
            r.strength = 40.0;
            r.wins = 1;
        }
        for h in strong {
            hs.results[h].strength = 60.0;
        }
        for h in weak {
            hs.results[h].strength = 20.0;
        }
        let t = |h: usize| h as u32;
        hs.played =
            vec![(t(strong[0]), t(small)), (t(small), t(strong[1])), (t(big), t(weak[0])), (t(big), t(weak[1]))];
        hs.playoff_games = vec![(0, t(small), t(strong[0]), t(small))];
        let sos = schedule_strength(&hs, &schools);
        let near = |h: usize, v: f32| (sos[&h] - v).abs() < 1e-4;
        assert!(near(small, 20.0), "the small school met three 60s: {}", sos[&small]);
        assert!(near(big, -20.0), "the big school met two 20s: {}", sos[&big]);
        assert!(near(strong[0], 0.0), "a strong school met an average one twice: {}", sos[&strong[0]]);
        assert!(!sos.contains_key(&idle), "no games, no schedule");
        // Only the state's own schools are read.
        let other = (0..w.high_schools.len()).find(|&h| w.high_schools[h].state != s).unwrap();
        hs.played.push((t(other), t(small)));
        assert!(!schedule_strength(&hs, &schools).contains_key(&other));
    }

    #[test]
    fn high_school_regular_seasons_have_no_rematches() {
        let w = World::empty(WorldOptions { scale: 1.0, ..Default::default() });
        let hs = new_season(&w);
        let mut games = vec![0u32; w.high_schools.len()];
        for (s, st) in hs.states.iter().enumerate() {
            let mut met = BTreeSet::new();
            for k in 0..st.weeks.len() {
                let mut busy = BTreeSet::new();
                for g in hs.groups.iter().filter(|g| g.state == s) {
                    for &(h, a) in &g.schedule[k] {
                        assert!(met.insert((h.min(a), h.max(a))), "{} schools meet twice", w.states[s].code);
                        assert!(busy.insert(h) && busy.insert(a), "a school plays twice in one week");
                        games[h] += 1;
                        games[a] += 1;
                    }
                }
            }
        }
        // Byes come only from odd counts and the tiny states: under 1% of
        // school-weeks, and under 10% even in DC (25 schools in 4 classes).
        let byes = |state: Option<usize>| {
            let (mut slots, mut played) = (0, 0);
            for s in w.high_schools.iter().filter(|s| state.is_none_or(|x| s.state == x)) {
                slots += hs.states[s.state].weeks.len() as u32;
                played += games[s.id];
            }
            1.0 - played as f64 / slots as f64
        };
        assert!(byes(None) < 0.01, "bye share {:.3}", byes(None));
        let dc = w.states.iter().position(|s| s.code == "DC").unwrap();
        assert!(byes(Some(dc)) < 0.1, "DC bye share {:.3}", byes(Some(dc)));
        // The same seed gives the same schedule.
        let again = new_season(&w);
        assert!(hs.groups.iter().zip(&again.groups).all(|(a, b)| a.schedule == b.schedule));
        // Part B 40: most games are inside the classification (district
        // games and nearby non-district games of the same size).
        let (mut inside, mut all) = (0, 0);
        for g in &hs.groups {
            for week in &g.schedule {
                for &(h, a) in week {
                    all += 1;
                    inside += (w.high_schools[h].classification == w.high_schools[a].classification) as u32;
                }
            }
        }
        assert!(inside as f64 / all as f64 > 0.6, "inside share {inside}/{all}");
        // Florida plays in its seven classifications.
        let fl = w.states.iter().position(|s| s.code == "FL").unwrap();
        assert_eq!(hs.groups.iter().filter(|g| g.state == fl).count(), 7);
    }

    /// Every live season plays every high school game on the engine, even
    /// with the history's engine seasons turned off; only the quick-check
    /// knob holds it back.
    #[test]
    fn live_seasons_play_high_school_games_on_the_engine() {
        let mut w = World::empty(WorldOptions { scale: 0.02, hs_engine_years: None, ..Default::default() });
        assert!(hs_on_engine(&w, 2026) && hs_on_engine(&w, 2031));
        assert!(!hs_on_engine(&w, 2025), "history seasons follow hs_engine_years");
        w.options.hs_engine_years = Some(12);
        assert!(hs_on_engine(&w, 2014) && !hs_on_engine(&w, 2013));
        w.options.engine_from = Some(2100);
        assert!(!hs_on_engine(&w, 2026));
    }

    #[test]
    fn january_all_star_games_start_in_their_real_seasons() {
        assert_eq!(all_star_first_season("All-American Bowl"), 2000);
        assert_eq!(all_star_first_season("Polynesian Bowl"), 2016);
    }
}
