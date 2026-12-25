//! The postseason as one read: what each title, bowl and playoff game is
//! called, where and when it is played, the whole playoff bracket from the
//! day the field is set, and the road of a team still in it. Every screen,
//! letter and talk reads a game's name and place here (through `Fixture`),
//! and `college::advance_brackets` sets its games from the same table
//! (`Bracket::berth`), so a round the bracket hasn't reached is named and
//! dated the way it will be played.

use std::collections::HashMap;

use super::World;
use super::college::{Bracket, CollegeSeason, neutral_site};
use super::data::Division;
use super::schedule::{Game, GameKind, Site};
use super::seat::Fixture;
use crate::calendar::data::BOWLS;
use crate::calendar::{Date, Level};

/// What a college game is in its season.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Regular,
    ConferenceTitle,
    Bowl,
    Playoff,
    /// The game for the national title.
    Title,
}

/// Where a neutral game is played.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub stadium: Option<&'static str>,
    pub town: String,
    pub state: String,
}

impl Place {
    fn of(w: &World, s: Site, year: i32) -> Place {
        Place {
            stadium: super::season_page::site_stadium(s.town, year),
            town: s.town.to_string(),
            state: w.states.get(s.state).map_or(String::new(), |x| x.code.clone()),
        }
    }

    /// "Mercedes-Benz Stadium, Atlanta"; "McKinney, TX" with no stadium known.
    pub fn text(&self) -> String {
        match self.stadium {
            Some(s) => format!("{s}, {}", self.town),
            None if self.state.is_empty() => self.town.clone(),
            None => format!("{}, {}", self.town, self.state),
        }
    }
}

/// A round by the rounds left from it, the final's own included: 1 the
/// final, 2 the semifinals.
pub(super) fn round_word(left: usize, total: usize) -> &'static str {
    match left {
        0 | 1 => "final",
        2 => "semifinal",
        3 => "quarterfinal",
        l if l >= total => "first round",
        l if l + 1 == total => "second round",
        _ => "third round",
    }
}

/// The playoff by its name: the CFP, else the division's.
fn playoff_level(division: Division, state: bool) -> &'static str {
    match division {
        Division::FBS => "CFP",
        _ if state => "CCCAA",
        d => d.name(),
    }
}

/// A playoff game's name: "Sugar Bowl (CFP semifinal)", "FCS second round",
/// "D2 National Championship".
pub(super) fn playoff_name(division: Division, state: bool, left: usize, total: usize, bowl: Option<&str>) -> String {
    let level = playoff_level(division, state);
    match (left, bowl) {
        // A title game's own name, or the bowl that hosts it.
        (0 | 1, Some(n)) if BOWLS.iter().any(|b| b.name == n) => format!("{n} (national championship)"),
        (0 | 1, Some(n)) => n.to_string(),
        (0 | 1, None) => format!("{level} National Championship"),
        (l, Some(n)) => format!("{n} ({level} {})", round_word(l, total)),
        (l, None) => format!("{level} {}", round_word(l, total)),
    }
}

/// California's community college bracket plays three rounds.
const STATE_ROUNDS: usize = 3;

/// The rounds of the bracket a playoff game belongs to, and whether it is
/// California's: from the bracket itself, else (a season kept from before
/// brackets were) from the division's games.
fn bracket_of(cs: &CollegeSeason, g: &Game) -> (usize, bool) {
    if let Some(b) = cs.brackets.iter().find(|b| b.division == g.division && b.seed.contains_key(&g.home)) {
        return (b.dates.len(), b.state);
    }
    let state = g.division == Division::JUCO
        && cs.confs.get(g.home).is_some_and(|c| crate::calendar::rules::cccaa_region(&c.1).is_some());
    if state {
        return (STATE_ROUNDS, true);
    }
    let rounds = cs.games.iter().filter(|x| x.division == g.division).filter_map(|x| match x.kind {
        GameKind::Playoff(n) => Some(n as usize + 1),
        _ => None,
    });
    (rounds.max().unwrap_or(1), false)
}

/// A college game's name (None for a regular-season game with none of its
/// own) and what it is.
pub(crate) fn billing(w: &World, cs: &CollegeSeason, g: &Game) -> (Option<String>, Stage) {
    match g.kind {
        GameKind::Regular => (g.name.map(str::to_string), Stage::Regular),
        GameKind::ConferenceTitle => {
            // The league as it was that season.
            let conf = cs.confs.get(g.home).map_or(w.programs[g.home].conference.as_str(), |c| c.1.as_str());
            (Some(format!("{} Championship Game", w.conference_name(conf))), Stage::ConferenceTitle)
        }
        GameKind::Bowl(_) | GameKind::Celebration => (g.name.map(str::to_string), Stage::Bowl),
        GameKind::Playoff(n) => {
            let (total, state) = bracket_of(cs, g);
            let left = (total + 1).saturating_sub(n as usize);
            (Some(playoff_name(g.division, state, left, total, g.name)), Stage::Playoff)
        }
        GameKind::Title => (Some(playoff_name(g.division, false, 1, 1, g.name)), Stage::Title),
    }
}

/// A college game's neutral place.
pub(crate) fn place(w: &World, cs: &CollegeSeason, g: &Game) -> Option<Place> {
    g.site.map(|s| Place::of(w, s, cs.year))
}

impl World {
    /// The fixture behind a game where there is one to read: a college
    /// game's, or an NFL game at a neutral site.
    pub fn fixture_of(&self, level: Level, teams: [usize; 2], date: Date) -> Option<Fixture> {
        match level {
            Level::College => self.college_fixture_on(teams[0], date),
            Level::Nfl => self.nfl_neutral_on(teams, date),
            _ => None,
        }
    }

    /// Whether neither side of a game is at home.
    pub fn neutral_game(&self, level: Level, teams: [usize; 2], date: Date) -> bool {
        // A high school's state final: the last day of its state's rounds.
        let hs_final = || {
            let state = self.high_schools.get(teams[0]).map(|s| s.state);
            state.and_then(|s| self.hs_season.as_ref()?.states.get(s)).is_some_and(|st| st.rounds.last() == Some(&date))
        };
        match self.fixture_of(level, teams, date) {
            Some(f) => f.neutral,
            None => match level {
                Level::HighSchool => hs_final(),
                Level::Other => super::pro::other::title_on(self, teams, date),
                _ => false,
            },
        }
    }

    /// The Super Bowl or a game played abroad between these clubs that day.
    fn nfl_neutral_on(&self, teams: [usize; 2], date: Date) -> Option<Fixture> {
        let ours = |a: usize, b: usize| [a, b] == teams || [b, a] == teams;
        [self.nfl_season.as_ref(), self.nfl_prev.as_ref()].into_iter().flatten().find_map(|s| {
            // The Super Bowl: played, or set and waiting on its day.
            let played = s.playoffs.iter().any(|p| p.round == 4 && p.at.date == date && ours(p.home, p.away));
            let due = s.booked
                && s.champion.is_none()
                && date == self.dates.super_bowl
                && s.alive[0].first().zip(s.alive[1].first()).is_some_and(|(&a, &b)| ours(a, b));
            let (name, stage, place) = if played || due {
                let (stadium, town, state, _) = super::season_page::super_bowl_site(s.year);
                let place = Place { stadium: Some(stadium), town: town.into(), state: state.into() };
                (Some("Super Bowl".to_string()), Stage::Title, place)
            } else {
                let site = s.weeks.iter().zip(&s.slots).find_map(|(week, slots)| {
                    let k = week.iter().zip(slots).find(|&(&(h, a), x)| x.at.date == date && ours(h, a))?;
                    k.1.site.clone()
                })?;
                (None, Stage::Regular, Place { stadium: None, town: site, state: String::new() })
            };
            Some(Fixture {
                date,
                kickoff: (18, 30),
                home: teams[0],
                away: teams[1],
                name,
                stage,
                conference: false,
                neutral: true,
                place: Some(place),
                why: Vec::new(),
                score: None,
                cancelled: false,
                line: None,
                attendance: 0,
            })
        })
    }
}

impl Fixture {
    /// "vs" or "at", as this team says it: a neutral game is "vs" for both.
    pub fn versus(&self, team: usize) -> &'static str {
        if self.neutral || self.home == team { "vs" } else { "at" }
    }

    /// Where it is for this team: "Home", "Away" or the neutral place.
    pub fn ground(&self, team: usize) -> String {
        match &self.place {
            Some(p) => p.text(),
            None if self.neutral => "Neutral site".into(),
            None if self.home == team => "Home".into(),
            None => "Away".into(),
        }
    }

    /// The game as a sentence places it, after the score: "at home", "in the
    /// SEC Championship Game at Mercedes-Benz Stadium, Atlanta".
    pub fn setting(&self, team: usize) -> String {
        let side = if self.home == team { "at home" } else { "on the road" };
        let at = match &self.place {
            Some(p) => format!("at {}", p.text()),
            None if self.neutral => "at a neutral site".into(),
            None => side.into(),
        };
        match &self.name {
            Some(n) if self.stage != Stage::Regular => {
                let sep = if self.neutral { "" } else { "," };
                format!("in the {n}{sep} {at}")
            }
            _ => at,
        }
    }

    /// The game in a line for this team: "vs Georgia · Sugar Bowl (CFP
    /// semifinal)", `opp` the opponent as the reader writes it.
    pub fn line(&self, team: usize, opp: &str) -> String {
        let name = self.name.as_deref().map_or_else(String::new, |n| format!(" · {n}"));
        format!("{} {opp}{name}", self.versus(team))
    }

    /// A playoff game, the title game included.
    pub fn playoff(&self) -> bool {
        matches!(self.stage, Stage::Playoff | Stage::Title)
    }
}

/// A game the bracket sets: its day, kind, name and site.
pub(super) struct Berth {
    /// None when the bracket keeps no date for the round.
    pub date: Option<Date>,
    pub kickoff: (u16, u16),
    pub kind: GameKind,
    pub name: Option<&'static str>,
    pub site: Option<Site>,
}

impl Bracket {
    /// The bracket's `gi`-th game of the round that opens with `slots`
    /// places left, whoever plays it.
    pub(super) fn berth(&self, slots: usize, gi: usize, season: i32) -> Berth {
        // Rounds the bracket skipped (all byes) don't use a date.
        let round = self.dates.len().saturating_sub(slots.trailing_zeros() as usize);
        let dates = self.dates.get(round).map_or(&[][..], |d| d.as_slice());
        // A state bracket's final is a playoff game by name, never the
        // division's national title game.
        let last = slots == 2 && !self.state;
        let neutral = !self.state && round >= self.neutral_from;
        let name = (self.state || neutral).then(|| self.names.get(round).and_then(|n| n.get(gi)).copied()).flatten();
        Berth {
            date: (!dates.is_empty()).then(|| dates[gi % dates.len()]),
            kickoff: if last { (20, 0) } else { (12 + 4 * (gi as u16 % 3), 0) },
            kind: if last { GameKind::Title } else { GameKind::Playoff((round + 1) as u8) },
            name,
            site: neutral.then(|| neutral_site(name, self.division, season)),
        }
    }

    /// The places the bracket opened with, None a bye: its seeds in seed
    /// order, or California's from its first round's games.
    fn opening(&self, cs: &CollegeSeason) -> Vec<Option<usize>> {
        if self.state {
            return cs
                .games
                .iter()
                .filter(|g| {
                    g.division == self.division && g.kind == GameKind::Playoff(1) && self.seed.contains_key(&g.home)
                })
                .flat_map(|g| [Some(g.home), Some(g.away)])
                .collect();
        }
        let mut by: Vec<(usize, usize)> = self.seed.iter().map(|(&t, &s)| (s, t)).collect();
        by.sort_unstable();
        let size = self.seed.len().next_power_of_two().max(2);
        super::college::seed_order(size)
            .into_iter()
            .map(|s| by.binary_search_by_key(&s, |x| x.0).ok().map(|k| by[k].1))
            .collect()
    }
}

/// One side of a bracket game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Team(usize),
    /// The winner of this game of the round before.
    Winner(usize),
    /// Nobody: the other side goes through.
    Bye,
}

/// One game of the bracket, played, set or still waiting for its teams.
#[derive(Clone, Debug)]
pub struct Tie {
    pub sides: [Slot; 2],
    pub date: Date,
    pub kickoff: (u16, u16),
    pub name: String,
    pub place: Option<Place>,
    /// Each side's points, once played.
    pub score: Option<[u32; 2]>,
    /// The side that went through.
    pub won: Option<usize>,
    /// The home team, once both are known and the game is set.
    pub home: Option<usize>,
}

impl Tie {
    pub fn bye(&self) -> bool {
        self.sides.contains(&Slot::Bye)
    }
}

/// One round: "Quarterfinals" and its games, top of the bracket first.
#[derive(Clone, Debug)]
pub struct Round {
    pub name: String,
    pub ties: Vec<Tie>,
}

/// A playoff bracket as it stands, every round of it.
#[derive(Clone, Debug)]
pub struct Tree {
    pub division: Division,
    pub season: i32,
    /// California's community college bracket.
    pub state: bool,
    pub seeds: HashMap<usize, usize>,
    pub rounds: Vec<Round>,
    pub champion: Option<usize>,
}

fn tree(w: &World, cs: &CollegeSeason, b: &Bracket) -> Tree {
    let total = b.dates.len();
    let mut now: Vec<Slot> = b.opening(cs).into_iter().map(|t| t.map_or(Slot::Bye, Slot::Team)).collect();
    let mut rounds = Vec::new();
    while now.len() >= 2 {
        let left = now.len().trailing_zeros() as usize;
        let mut gi = 0;
        let mut ties = Vec::with_capacity(now.len() / 2);
        let mut next = Vec::with_capacity(now.len() / 2);
        for (i, pair) in now.chunks(2).enumerate() {
            let sides = [pair[0], pair[1]];
            let berth = b.berth(now.len(), gi, cs.year);
            let game = match sides {
                [Slot::Team(x), Slot::Team(y)] => cs.games.iter().find(|g| {
                    matches!(g.kind, GameKind::Playoff(_) | GameKind::Title)
                        && g.division == b.division
                        && g.involves(x)
                        && g.involves(y)
                }),
                _ => None,
            };
            let through = match sides {
                [t, Slot::Bye] | [Slot::Bye, t] => Some(t),
                _ => {
                    gi += 1;
                    // As `college::advance_brackets` reads it: a game called
                    // off sends the home side on.
                    game.filter(|g| g.played.is_some())
                        .map(|g| Slot::Team(if g.home_won().unwrap_or(true) { g.home } else { g.away }))
                }
            };
            let score = game.and_then(|g| {
                let p = g.played.filter(|p| !p.cancelled)?;
                Some(if sides[0] == Slot::Team(g.home) { p.score } else { [p.score[1], p.score[0]] })
            });
            ties.push(Tie {
                sides,
                date: game.map(|g| g.date).or(berth.date).unwrap_or(w.today.add(7)),
                kickoff: game.map_or(berth.kickoff, |g| g.kickoff),
                name: playoff_name(b.division, b.state, left, total, game.map_or(berth.name, |g| g.name)),
                place: game.map_or(berth.site, |g| g.site).map(|s| Place::of(w, s, cs.year)),
                score,
                won: through.and_then(|t| sides.iter().position(|&s| s == t)),
                home: game.map(|g| g.home),
            });
            next.push(through.unwrap_or(Slot::Winner(i)));
        }
        let name = match round_word(left, total) {
            "final" if b.state => "State championship".to_string(),
            "final" => "National championship".to_string(),
            r @ ("semifinal" | "quarterfinal") => format!("{}s", crate::text::upper_first(r)),
            r => crate::text::upper_first(r),
        };
        rounds.push(Round { name, ties });
        now = next;
    }
    let champion = match now[..] {
        [Slot::Team(t)] if !rounds.is_empty() => Some(t),
        _ => None,
    };
    Tree { division: b.division, season: cs.year, state: b.state, seeds: b.seed.clone(), rounds, champion }
}

/// A team's next playoff game while the bracket hasn't set it: after a bye,
/// or a round won before the round is over.
#[derive(Clone, Debug)]
pub struct Road {
    pub seed: usize,
    pub name: String,
    pub date: Date,
    pub kickoff: (u16, u16),
    pub place: Option<Place>,
    /// Its first game: it had a bye.
    pub bye: bool,
    /// Who it can meet: one team, or the two whose winner it waits for
    /// (none while both of their places are open too).
    pub meets: Vec<usize>,
    /// The day that game is played, while it isn't.
    pub known: Option<Date>,
    /// On campus: whether it hosts, once the seeds say so.
    pub hosts: Option<bool>,
}

impl Road {
    /// The road in a line: "Sugar Bowl (CFP quarterfinal) · the winner of
    /// Texas and Ohio State".
    pub fn line(&self, w: &World) -> String {
        match self.opponent(w) {
            Some(o) => format!("{} · {o}", self.name),
            None => self.name.clone(),
        }
    }

    /// "Home", "Away", the neutral place, or nothing while the seeds don't
    /// say.
    pub fn ground(&self) -> Option<String> {
        match (&self.place, self.hosts) {
            (Some(p), _) => Some(p.text()),
            (None, Some(h)) => Some(if h { "Home".into() } else { "Away".into() }),
            _ => None,
        }
    }

    /// "Texas", "the winner of Texas and Ohio State", or nothing yet.
    pub fn opponent(&self, w: &World) -> Option<String> {
        match self.meets[..] {
            [t] => Some(w.program_name(t).to_string()),
            [a, b] => Some(format!("the winner of {} and {}", w.program_name(a), w.program_name(b))),
            _ => None,
        }
    }
}

/// Whether a team lost its playoff game this season.
fn knocked_out(cs: &CollegeSeason, t: usize) -> bool {
    cs.games.iter().any(|g| {
        matches!(g.kind, GameKind::Playoff(_) | GameKind::Title)
            && g.involves(t)
            && g.played.is_some()
            && g.home_won().unwrap_or(true) != (g.home == t)
    })
}

/// The undecided bracket a team is still in.
pub(crate) fn alive(cs: &CollegeSeason, t: usize) -> Option<&Bracket> {
    cs.brackets.iter().find(|b| b.champion.is_none() && b.slots.contains(&Some(t))).filter(|_| !knocked_out(cs, t))
}

/// Whether a team's season goes on after the regular season: a bowl or a
/// place in a playoff, its first-round bye included.
pub(crate) fn picked(cs: &CollegeSeason, t: usize) -> bool {
    cs.bowl_teams.contains(&t) || cs.brackets.iter().any(|b| b.seed.contains_key(&t))
}

/// Whether a team's league title sends it to the Celebration Bowl (the
/// SWAC's and the MEAC's champions), which selection day sets.
pub(crate) fn celebration(w: &World, cs: &CollegeSeason, t: usize) -> bool {
    let pr = &w.programs[t];
    cs.year >= crate::calendar::data::CELEBRATION_BOWL.2
        && pr.division == Division::FCS
        && matches!(pr.conference.as_str(), "SWAC" | "MEAC")
        && cs.results.get(t).is_some_and(|r| r.auto_bid)
        && !cs.banned.get(t).copied().unwrap_or(false)
}

/// The last day a team can play in a season: its last game's, or its
/// bracket's final while it is still in it.
pub(crate) fn last_day(w: &World, t: usize, season: i32) -> Option<Date> {
    let cs = [w.college.as_ref(), w.college_prev.as_ref()].into_iter().flatten().find(|cs| cs.year == season)?;
    let played =
        cs.games.iter().filter(|g| g.involves(t) && g.played.is_none_or(|p| !p.cancelled)).map(|g| g.date).max();
    alive(cs, t).and_then(|b| b.dates.last()?.last().copied()).max(played)
}

impl World {
    /// The playoff brackets of a division this season, or last season's
    /// (`prev`): the national one first, California's community colleges'
    /// beside the junior colleges'.
    pub fn playoff_trees(&self, division: Division, prev: bool) -> Vec<Tree> {
        let cs = if prev { self.college_prev.as_ref() } else { self.college.as_ref() };
        cs.map_or(Vec::new(), |cs| {
            cs.brackets.iter().filter(|b| b.division == division).map(|b| tree(self, cs, b)).collect()
        })
    }

    /// A college team's next playoff game while it isn't set (`Road`). None
    /// once it is on the schedule, or the team is out.
    pub fn playoff_road(&self, t: usize) -> Option<Road> {
        let cs = self.college.as_ref()?;
        let b = alive(cs, t)?;
        let tree = tree(self, cs, b);
        let me = Slot::Team(t);
        let (r, tie) = tree
            .rounds
            .iter()
            .enumerate()
            .flat_map(|(r, x)| x.ties.iter().map(move |t| (r, t)))
            .find(|(_, x)| x.sides.contains(&me) && x.won.is_none())?;
        if tie.home.is_some() {
            return None;
        }
        let other = if tie.sides[0] == me { tie.sides[1] } else { tie.sides[0] };
        let from = match other {
            Slot::Winner(i) if r > 0 => tree.rounds[r - 1].ties.get(i),
            _ => None,
        };
        let team = |s: &Slot| if let Slot::Team(x) = s { Some(*x) } else { None };
        let meets: Vec<usize> = match (other, from) {
            (Slot::Team(o), _) => vec![o],
            (_, Some(f)) => {
                let v: Vec<usize> = f.sides.iter().filter_map(team).collect();
                if v.len() == 2 { v } else { Vec::new() }
            }
            _ => Vec::new(),
        };
        let seed = b.seed.get(&t).copied().unwrap_or(0);
        let hosts = (tie.place.is_none() && !meets.is_empty()).then(|| {
            let s = |x: &usize| b.seed.get(x).copied().unwrap_or(99);
            let (lo, hi) = (meets.iter().map(s).min().unwrap_or(99), meets.iter().map(s).max().unwrap_or(99));
            if seed <= lo {
                Some(true)
            } else if seed > hi {
                Some(false)
            } else {
                None
            }
        });
        Some(Road {
            seed,
            name: tie.name.clone(),
            date: tie.date,
            kickoff: tie.kickoff,
            place: tie.place.clone(),
            bye: r > 0 && tree.rounds[r - 1].ties.iter().any(|x| x.bye() && x.sides.contains(&me)),
            meets,
            known: from.map(|f| f.date),
            hosts: hosts.flatten(),
        })
    }

    /// A college team's seed in this season's playoff, and the teams with a
    /// first-round bye in it.
    pub fn playoff_seed(&self, t: usize) -> Option<usize> {
        self.college.as_ref()?.brackets.iter().find_map(|b| b.seed.get(&t).copied())
    }

    /// Whether a team's season has a day still to come: a game on the
    /// schedule, a playoff round it waits for, or, before the field and the
    /// bowls are picked, a record that can still be picked.
    pub fn college_season_open(&self, t: usize) -> bool {
        let Some(cs) = self.college.as_ref() else { return false };
        let d = self.today;
        if cs.games.iter().any(|g| g.involves(t) && g.played.is_none() && g.date >= d) || alive(cs, t).is_some() {
            return true;
        }
        self.awaiting_pick(t)
    }

    /// Whether a team's regular season is over and it waits to be picked for
    /// a bowl or the playoff: an FBS team with the wins for a bowl, or a
    /// champion on its way to the Celebration Bowl, until the picks are made
    /// on selection day (that afternoon a team left out is done).
    pub fn awaiting_pick(&self, t: usize) -> bool {
        let Some(cs) = self.college.as_ref() else { return false };
        let y = &self.dates;
        // The smaller divisions' fields are set weeks before the bowls.
        let made = cs.brackets.iter().any(|b| b.division == Division::FBS)
            || cs.games.iter().any(|g| g.division == Division::FBS && matches!(g.kind, GameKind::Bowl(_)));
        if made || self.today > y.selection_day {
            return false;
        }
        if celebration(self, cs, t) {
            return true;
        }
        self.programs[t].division == Division::FBS
            && cs.started
            && self.today >= y.fbs_regular_end
            && !cs.banned.get(t).copied().unwrap_or(false)
            && cs.results.get(t).is_some_and(|r| r.wins >= super::folk::standing::BOWL_WINS)
    }

    /// A kept game of yours as a sentence places it (`Fixture::setting`),
    /// `side` yours: 0 its home side, 1 its away side.
    pub fn game_setting(&self, g: &super::seat::SeatGame, side: usize) -> String {
        match self.game_fixture(g) {
            Some(f) => f.setting(g.teams[side]),
            None if self.game_neutral(g) => "at a neutral site".into(),
            None if side == 0 => "at home".into(),
            None => "on the road".into(),
        }
    }

    /// A kept game's own fixture (`fixture_of`): its name, place and what it
    /// was. None for seasons before the last.
    pub fn game_fixture(&self, g: &super::seat::SeatGame) -> Option<Fixture> {
        self.fixture_of(g.level, g.teams, g.date)
    }

    /// Whether neither side of a kept game was at home.
    pub fn game_neutral(&self, g: &super::seat::SeatGame) -> bool {
        g.neutral || self.neutral_game(g.level, g.teams, g.date)
    }

    /// A kept game's score line: "Tennessee 12 at Alabama 1", or with "vs"
    /// at a neutral site.
    pub fn game_line(&self, g: &super::seat::SeatGame) -> String {
        let at = if self.game_neutral(g) { "vs" } else { "at" };
        format!("{} {} {at} {} {}", g.names[1], g.stats.score[1], g.names[0], g.stats.score[0])
    }

    /// A team's game on a day, for a page that keeps only its day: this
    /// season's, else last season's.
    pub fn college_fixture_on(&self, t: usize, d: Date) -> Option<Fixture> {
        [false, true]
            .into_iter()
            .find_map(|prev| self.college_fixtures_in(Some(t), prev).into_iter().find(|f| f.date == d && !f.cancelled))
    }
}
