//! Section 4: the college schedule (topic 3, A27, A28). Each season's games
//! sit on their real Saturdays: conference games by each conference's era
//! rules and rotation (`league_rota.rs`), rivalries in their slot with their trophy, non-conference games
//! (most FBS teams buy one FCS opponent), then every date dealt again over
//! each school's whole season (`season_dates.rs`), senior day and homecoming. The
//! postseason games are added once the season decides who plays
//! (`college.rs`).
//!
//! Every listed rivalry outside a league is played in its real years (part B
//! 28), and every year after 2025 unless it has ended; one inside a league
//! when the league's schedule has it, which is every year too unless the
//! real league lets it rotate.
//!
//! The opponents and sites the real schools have published for 2026 and
//! later (`future_games.csv`) are played as published: the contracts through
//! the books (`deals::publish`), the league games through the rotation
//! (`league_rota::Form::published`). Their dates are the world's own.

use crate::same::Same;
use std::collections::{BTreeMap, HashMap, HashSet};

use super::World;
use super::data::Division;
use super::geo;
use super::season::key_uniform;
use crate::calendar::anchors::{STANDARD_START_FBS, STANDARD_START_FCS_D2, long_fall};
use crate::calendar::data::{RIVALRIES, RivalrySlot, et_offset};
use crate::calendar::{Date, Loudness, YearDates};

/// What a game is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GameKind {
    Regular,
    ConferenceTitle,
    /// A bowl outside the playoff, by index into `calendar::data::BOWLS`.
    Bowl(usize),
    /// The SWAC-MEAC Celebration Bowl (FCS, since 2015).
    Celebration,
    /// A playoff round for the division's title (1 = the first round played).
    Playoff(u8),
    /// The game for the national title.
    Title,
}

/// Why a game matters beyond the standings (A40, A41).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tag {
    /// A listed rivalry, with its trophy and all-time record.
    Rivalry,
    /// A player facing the program he left.
    Revenge,
    /// A head coach facing a program he used to coach.
    CoachReturn,
    /// A player playing near home with his family there.
    Hometown,
    /// A career or season record within reach.
    Milestone,
    /// Both teams ranked in the latest poll.
    Ranked,
    /// A playoff or title-game place on the line.
    PlayoffSpot,
    /// The head coach's job on the line.
    HotSeat,
}

impl Tag {
    pub fn name(self) -> &'static str {
        match self {
            Tag::Rivalry => "rivalry",
            Tag::Revenge => "revenge game",
            Tag::CoachReturn => "coach's return",
            Tag::Hometown => "hometown game",
            Tag::Milestone => "milestone",
            Tag::Ranked => "ranked matchup",
            Tag::PlayoffSpot => "playoff spot on the line",
            Tag::HotSeat => "job on the line",
        }
    }
}

/// A neutral site.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Site {
    pub state: usize,
    #[serde(deserialize_with = "crate::save::leaked")]
    pub town: crate::save::Text,
    pub indoor: bool,
}

/// What happened in a game.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Played {
    pub score: [u32; 2],
    pub home_won: bool,
    pub temperature: f64,
    pub wind: f64,
    pub rain: bool,
    pub snow: bool,
    pub indoor: bool,
    /// Minutes of lightning delay (A37).
    pub delay: u32,
    /// Whether that delay ended the game early or put its rest off a day.
    #[serde(default)]
    pub finish: crate::game::stats::Finish,
    /// Moved from its first date by severe weather (A38).
    pub moved: bool,
    /// Never played (a no contest).
    pub cancelled: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Game {
    pub date: Date,
    /// Kickoff on Eastern time (hour, minute).
    pub kickoff: (u16, u16),
    pub home: usize,
    pub away: usize,
    pub division: Division,
    pub site: Option<Site>,
    pub kind: GameKind,
    pub conference: bool,
    /// Index into `calendar::data::RIVALRIES`.
    pub rivalry: Option<usize>,
    /// The home side's last home game (A27).
    pub senior_day: bool,
    /// The home side's homecoming (A27).
    pub homecoming: bool,
    /// A bowl or playoff game's name.
    #[serde(deserialize_with = "crate::save::leaked")]
    pub name: Option<crate::save::Text>,
    pub tags: Vec<Tag>,
    pub loud: Loudness,
    /// Each side's own stakes (T8.1): home, away. A game can be huge for one
    /// team (a sixth win for a bowl, a coach's job) and not for the nation.
    pub huge_for: [bool; 2],
    /// Why the game is loud, in plain words (part B 22).
    #[serde(deserialize_with = "crate::save::leaked")]
    pub why: Vec<&'static str>,
    pub played: Option<Played>,
    /// The betting line when it closed (C8): the home side's spread
    /// (negative when favoured) and the total. Information only.
    #[serde(default)]
    pub line: Option<[f32; 2]>,
    /// The crowd (later extras topic 1), once played.
    #[serde(default)]
    pub attendance: u32,
    /// What the game paid once played (update 2, lane 6): 0 nothing, 1 the
    /// host's guarantee to the visitor, 2 a neutral site's payout to each
    /// side, with the dollars. Last season's page reads it as booked.
    #[serde(default)]
    pub paid: Option<(u8, f32)>,
    /// The storm that moved it or called it off (`storms`).
    #[serde(default)]
    pub storm: Option<super::storms::Storm>,
    /// The night it began and its kickoff then, when lightning stopped it
    /// and its rest is played on `date`.
    #[serde(default)]
    pub begun: Option<(Date, (u16, u16))>,
}

impl Game {
    pub fn new(date: Date, home: usize, away: usize, division: Division, kind: GameKind) -> Game {
        Game {
            date,
            kickoff: (15, 30),
            home,
            away,
            division,
            site: None,
            kind,
            conference: false,
            rivalry: None,
            senior_day: false,
            homecoming: false,
            name: None,
            tags: Vec::new(),
            loud: Loudness::Small,
            huge_for: [false; 2],
            why: Vec::new(),
            played: None,
            line: None,
            attendance: 0,
            paid: None,
            storm: None,
            begun: None,
        }
    }
    pub fn involves(&self, p: usize) -> bool {
        self.home == p || self.away == p
    }
    pub fn opponent(&self, p: usize) -> usize {
        if self.home == p { self.away } else { self.home }
    }
    /// Whether the home side won; None until played (or if cancelled).
    pub fn home_won(&self) -> Option<bool> {
        self.played.filter(|p| !p.cancelled).map(|p| p.home_won)
    }
}

/// Regular-season games per team (topic 3): 12 in the FBS from 2006, and
/// at both Division I levels in a fall with 14 Saturdays from 2002 (FCS
/// teams really averaged 11.5 to 11.9 games in 2013, 2014, 2019, 2024 and
/// 2025 and 10.8 to 11.0 between); every year in the FCS from 2026.
pub fn games_target(d: Division, season: i32) -> u32 {
    match d {
        Division::FBS if season >= 2006 || (season >= 2002 && long_fall(season)) => 12,
        Division::FCS if season >= STANDARD_START_FCS_D2 || (season >= 2002 && long_fall(season)) => 12,
        Division::FBS | Division::FCS | Division::D2 => 11,
        // NAIA teams play 10 or 11, Division III 10 (proposed, not confirmed: 10 for both).
        Division::NAIA | Division::D3 => 10,
        Division::JUCO => 9,
    }
}

/// The Saturday a division's regular season ends. Below the FBS its playoff
/// field is picked the day after (`clock::afternoon`).
pub fn regular_end(d: Division, y: &YearDates) -> Date {
    match d {
        Division::FBS => y.fbs_regular_end,
        Division::FCS => y.fcs_regular_end,
        Division::D2 | Division::NAIA | Division::D3 => y.d2_regular_end,
        Division::JUCO => y.juco_regular_end,
    }
}

/// The day a division picks its playoff field: selection day for the FBS,
/// below it the Sunday its regular season ends.
pub fn field_day(d: Division, y: &YearDates) -> Date {
    match d {
        Division::FBS => y.selection_day,
        d => regular_end(d, y).add(1),
    }
}

/// The last regular-season Saturday a division plays, as an index into `cfb_weeks`.
pub fn last_week(d: Division, y: &YearDates) -> usize {
    let end = regular_end(d, y);
    y.cfb_weeks.iter().rposition(|&w| w <= end).unwrap_or(y.cfb_weeks.len() - 1)
}

/// The first Saturday a division's teams are all free to play, as an index
/// into `cfb_weeks`: Labor Day weekend (1), or the one before it (0) once
/// the season starts for everyone 13 weeks before rivalry week
/// (`STANDARD_START_FBS`). A Week 0 game before that takes an exception
/// (`EARLY_GAMES`). Division III has 11 Saturdays to its mid-November end
/// every year, so in a fall with 14 it starts a week after Labor Day
/// weekend (nine teams in ten really did in 2024 and 2025).
pub fn first_week(d: Division, season: i32) -> usize {
    let from = match d {
        Division::FBS => STANDARD_START_FBS,
        Division::FCS | Division::D2 => STANDARD_START_FCS_D2,
        Division::D3 => return 1 + long_fall(season) as usize,
        _ => return 1,
    };
    (season < from || long_fall(season)) as usize
}

/// The games really played on the Saturday before Labor Day weekend while
/// it took an exception (a preseason classic, Hawai'i and the teams that
/// visit it, a game abroad, a waiver), by season: an FBS side in it, and
/// between FCS schools. 2001-2026 from the sportsdataverse schedules
/// (`data/real-world/schedule_runs.json`, `week_zero`); 2020, which the
/// world plays in full, reads as its neighbours. Before 2001 from memory:
/// the Kickoff Classic from 1983, the Pigskin Classic from 1990, two more
/// from 1997. Proposed, not confirmed.
const EARLY_GAMES: &[(i32, u32, u32)] = &[
    (1983, 1, 0),
    (1990, 2, 0),
    (1997, 4, 0),
    (2001, 7, 0),
    (2003, 2, 0),
    (2005, 0, 0),
    (2014, 0, 1),
    (2016, 1, 1),
    (2017, 5, 3),
    (2018, 4, 1),
    (2019, 2, 2),
    (2020, 4, 2),
    (2021, 5, 2),
    (2022, 11, 3),
    (2023, 7, 3),
    (2024, 4, 3),
    (2025, 5, 3),
    (2026, 8, 0),
];

/// The Week 0 games of an FBS school by kind, through 2004 (18 real games)
/// and since 2016 (52): two Power 4 schools outside a league and in one, a
/// Power 4 and a Group of 5 school, two Group of 5 schools outside a league
/// and in one, an FCS visitor at a Power 4 and at a Group of 5 school.
const EARLY_KINDS: [[f64; 7]; 2] = [[8.0, 0.0, 6.0, 1.0, 1.0, 0.0, 2.0], [3.0, 4.0, 16.0, 11.0, 6.0, 2.0, 10.0]];

/// A kickoff time on Eastern clocks: noon, 3:30 or 7:30, with West Coast
/// night games at 10:30 Eastern (7:30 local).
pub fn kickoff(state_code: &str, key: f64, big: bool) -> (u16, u16) {
    let late_zone = et_offset(state_code) >= 2;
    let slot = if big {
        if key < 0.5 { 1 } else { 2 }
    } else if key < 0.38 {
        0
    } else if key < 0.68 {
        1
    } else {
        2
    };
    match (slot, late_zone) {
        (0, _) => (12, 0),
        (1, _) => (15, 30),
        (_, false) => (19, 30),
        (_, true) => (22, 30),
    }
}

/// The most games an FCS school plays, one that sells a trip included.
const MOST_GAMES: u32 = 12;

struct Builder<'a> {
    w: &'a World,
    y: &'a YearDates,
    season: i32,
    seed: u64,
    busy: Vec<Vec<bool>>,
    opp: Vec<HashSet<usize>>,
    count: Vec<u32>,
    home: Vec<u32>,
    games: Vec<Game>,
    /// The neutral sites of the games the real schools published this
    /// season, by pair (the lower id first).
    sites: HashMap<(usize, usize), Site>,
}

impl Builder<'_> {
    /// The first week a program's own rules let it play.
    fn first(&self, p: usize) -> usize {
        first_week(self.w.programs[p].division, self.season)
    }
    fn free(&self, p: usize, wk: usize) -> bool {
        !self.busy[p][wk]
    }
    fn key(&self, a: u64, b: u64) -> f64 {
        key_uniform(self.seed ^ a.wrapping_mul(0x9E37), b)
    }
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        a: usize,
        b: usize,
        wk: Option<usize>,
        date: Date,
        home_first: bool,
        conf: bool,
        rivalry: Option<usize>,
    ) {
        let (home, away) = if home_first { (a, b) } else { (b, a) };
        let division = self.w.programs[a].division;
        let mut g = Game::new(date, home, away, division, GameKind::Regular);
        g.conference = conf;
        g.rivalry = rivalry;
        if let Some(k) = rivalry {
            g.tags.push(Tag::Rivalry);
            if let Some((st, town)) = RIVALRIES[k].neutral {
                g.site = Some(Site {
                    state: geo::state_index(st).unwrap_or(0),
                    town,
                    // The Bayou Classic is in the Superdome.
                    indoor: town == "New Orleans",
                });
            }
        }
        if let Some(&site) = self.sites.get(&(a.min(b), a.max(b))) {
            g.site = Some(site);
        }
        let code = self.w.states[self.w.programs[home].state].code.clone();
        g.kickoff = kickoff(&code, self.key(home as u64 ^ 0x4B1C, date.0 as u64), rivalry.is_some());
        if let Some(wk) = wk {
            self.busy[a][wk] = true;
            self.busy[b][wk] = true;
        }
        self.opp[a].insert(b);
        self.opp[b].insert(a);
        self.count[a] += 1;
        self.count[b] += 1;
        self.home[home] += 1;
        self.games.push(g);
    }
    /// A week for a contract whose two sides have none open in common: the
    /// games in the way that week (not a rivalry, which keeps its date, nor
    /// a neutral site) move to weeks their own sides have open, latest
    /// first. A week that needs one move is tried before one that needs two.
    fn make_room(&mut self, a: usize, c: usize) -> Option<usize> {
        let last_of = |p: usize| last_week(self.w.programs[p].division, self.y);
        let lim = last_of(a).min(last_of(c));
        for need in 1..=2 {
            for wk in self.first(a).max(self.first(c))..=lim {
                let sides: Vec<usize> = [a, c].into_iter().filter(|&p| !self.free(p, wk)).collect();
                if sides.len() != need {
                    continue;
                }
                let date = self.y.cfb_weeks[wk];
                // (game, side, its opponent, the week it moves to)
                let mut plan: Vec<(usize, usize, usize, usize)> = Vec::new();
                for &side in &sides {
                    let Some(k) = self.games.iter().position(|g| {
                        g.date == date && (g.home == side || g.away == side) && g.rivalry.is_none() && g.site.is_none()
                    }) else {
                        break;
                    };
                    let other = if self.games[k].home == side { self.games[k].away } else { self.games[k].home };
                    let to_lim = last_of(side).min(last_of(other));
                    let from = self.first(side).max(self.first(other));
                    let Some(to) =
                        (from..=to_lim).rev().find(|&x| x != wk && self.free(side, x) && self.free(other, x))
                    else {
                        break;
                    };
                    plan.push((k, side, other, to));
                }
                if plan.len() != need {
                    continue;
                }
                for (k, side, other, to) in plan {
                    self.busy[side][wk] = false;
                    self.busy[other][wk] = false;
                    self.busy[side][to] = true;
                    self.busy[other][to] = true;
                    self.redate(k, to);
                }
                return Some(wk);
            }
        }
        None
    }
    /// The week a game under contract goes in: the first in `order` both have
    /// open. A contract is played, so with none free for both the games in
    /// the way move to weeks their own sides have open.
    fn contract_week(&mut self, order: Vec<usize>, home: usize, away: usize, last: usize) -> Option<usize> {
        let both = |wk: &usize| *wk < self.y.cfb_weeks.len() && self.free(home, *wk) && self.free(away, *wk);
        let open = order.into_iter().find(both);
        open.or_else(|| self.make_room(home, away)).or_else(|| self.swap_weeks(home, away, last))
    }
    /// Moves a game to another week, with a kickoff time of its own there.
    fn redate(&mut self, k: usize, to: usize) {
        let date = self.y.cfb_weeks[to];
        let home = self.games[k].home;
        let code = self.w.states[self.w.programs[home].state].code.clone();
        let kick = kickoff(&code, self.key(home as u64 ^ 0x4B1C, date.0 as u64), false);
        let g = &mut self.games[k];
        g.date = date;
        g.kickoff = kick;
    }
    /// A week for a league game or a contract when moving one or two games in the way
    /// doesn't open one: two weeks change places along a chain of games
    /// (its opponent's opponent, and so on), as a league whose members play
    /// nearly every one of its weeks needs (the NSIC). Rivalries keep their
    /// dates.
    fn swap_weeks(&mut self, a: usize, c: usize, last: usize) -> Option<usize> {
        let from_week = self.first(a).max(self.first(c));
        let open = |b: &Self, p: usize| (from_week..=last).filter(|&wk| b.free(p, wk)).collect::<Vec<usize>>();
        for (from, to) in [(a, c), (c, a)] {
            for &x in &open(self, from) {
                for &y in &open(self, to) {
                    // `to` gives up week x: its game then goes to week y, the
                    // game that was in the way there to x, and on down.
                    let (mut chain, mut at, mut week) = (Vec::new(), to, x);
                    let blocked = loop {
                        if self.free(at, week) {
                            break false;
                        }
                        let date = self.y.cfb_weeks[week];
                        let on = |g: &Game| g.date == date && g.involves(at) && g.rivalry.is_none() && g.site.is_none();
                        let Some(k) = self.games.iter().position(on) else { break true };
                        chain.push((k, week));
                        at = self.games[k].opponent(at);
                        if at == from {
                            break true;
                        }
                        week = x + y - week;
                    };
                    if blocked {
                        continue;
                    }
                    for &(k, week) in &chain {
                        for p in [self.games[k].home, self.games[k].away] {
                            self.busy[p][week] = false;
                        }
                    }
                    for &(k, week) in &chain {
                        let to = x + y - week;
                        for p in [self.games[k].home, self.games[k].away] {
                            self.busy[p][to] = true;
                        }
                        self.redate(k, to);
                    }
                    return Some(x);
                }
            }
        }
        None
    }
    /// An FCS visitor for an FBS school that has none under contract: the
    /// nearest with a date, one trip to the FBS each and seldom a second.
    fn buy_fcs(&mut self, i: usize, fcs: &[usize], last: usize) -> bool {
        let w = self.w;
        let trips = |j: usize| self.opp[j].iter().filter(|&&q| w.programs[q].division == Division::FBS).count();
        let mut cands: Vec<(f64, usize)> = fcs
            .iter()
            .copied()
            .filter(|&j| trips(j) < 2 && self.count[j] < MOST_GAMES && !self.opp[i].contains(&j))
            .map(|j| {
                let miles = geo::miles(w.programs[i].state, w.programs[j].state);
                let noise = self.key(i as u64 * 31 + j as u64, self.season as u64);
                (miles + 900.0 * noise + 2000.0 * trips(j) as f64, j)
            })
            .collect();
        cands.sort_by(|x, y| x.0.same_cmp(&y.0));
        for (_, j) in cands.into_iter().take(12) {
            let order = self.week_order(i, j, false, last);
            if let Some(wk) = order.into_iter().find(|&wk| self.free(i, wk) && self.free(j, wk)) {
                self.add(i, j, Some(wk), self.y.cfb_weeks[wk], true, false, None);
                return true;
            }
        }
        false
    }
    /// Whether a Power 4 school is short of the playoff's qualifying standard
    /// so far (`rules::QUALIFYING_GAMES`: league games, Power 4 schools and
    /// Notre Dame).
    fn qualifying_short(&self, p: usize) -> bool {
        let counts = |q: &&usize| super::finance::college::tier(self.w, **q, self.season) == 0;
        super::deals::qualifying_need(self.w, p, self.season) > 0
            && (self.opp[p].iter().filter(counts).count() as u32) < crate::calendar::rules::QUALIFYING_GAMES
    }
    /// Whether a program has a full season of home games (`deals::home_most`).
    fn home_full(&self, p: usize) -> bool {
        self.w.programs[p].division == Division::FBS && self.home[p] >= super::deals::home_most(self.w, p, self.season)
    }
    /// Who hosts a non-conference game: the bigger program, which buys the
    /// game (realism audit item 19: a Power 4 school doesn't go to a Group
    /// of 5 school's stadium without a return game, and the late fill has
    /// none), unless it has a full season of home games already; else the
    /// side with fewer home games against its road games so far, a coin
    /// flip on a tie.
    fn host_first(&self, a: usize, b: usize) -> bool {
        use super::finance::college::tier;
        let (ta, tb) = (tier(self.w, a, self.season), tier(self.w, b, self.season));
        if ta != tb {
            let (big, small) = if ta < tb { (a, b) } else { (b, a) };
            let full = self.home_full(big) && self.home[small] < self.home[big];
            return (big == a) != full;
        }
        let full = |p: usize| self.home_full(p);
        if full(a) != full(b) {
            return full(b);
        }
        let ahead = |p: usize| 2 * self.home[p] as i32 - self.count[p] as i32;
        if ahead(a) != ahead(b) {
            return ahead(a) < ahead(b);
        }
        self.key(a as u64 * 7919 + b as u64, self.season as u64) < 0.5
    }
    /// The weeks a game prefers, best first. Conference play fills the fall;
    /// non-conference games come early, a few in November (FBS buy games).
    /// Only a first date for it: `deal_dates` settles the season's.
    fn week_order(&self, a: usize, b: usize, conf: bool, last: usize) -> Vec<usize> {
        let jitter = |wk: usize| self.key((a * 1009 + b) as u64, wk as u64);
        let first = self.first(a).max(self.first(b));
        let mut early: Vec<usize> = (first..=(first + 2).min(last)).collect();
        let mut late: Vec<usize> = (first + 3..=last).collect();
        early.sort_by(|&x, &y| jitter(x).same_cmp(&jitter(y)));
        late.sort_by(|&x, &y| jitter(x).same_cmp(&jitter(y)));
        // A few small-college and junior college teams open a week early
        // (no real schedules on file); Division I's are picked once the
        // season's games are known (`open_early`).
        let small = |p: usize| matches!(self.w.programs[p].division, Division::NAIA | Division::JUCO);
        let week0 = small(a) && small(b) && self.key(a.min(b) as u64 ^ 0x77, self.season as u64) < 0.12;
        let mut out = Vec::new();
        if conf {
            out.extend(late);
            out.extend(early);
        } else {
            out.extend(early);
            if week0 {
                out.push(0);
            }
            out.extend(late);
        }
        out
    }
    /// A non-conference game in the first week both have open.
    fn place(&mut self, a: usize, b: usize, last: usize) -> bool {
        if self.opp[a].contains(&b) {
            return false;
        }
        let order = self.week_order(a, b, false, last);
        let Some(wk) = order.into_iter().find(|&wk| self.free(a, wk) && self.free(b, wk)) else { return false };
        let date = self.y.cfb_weeks[wk];
        let home_first = self.host_first(a, b);
        self.add(a, b, Some(wk), date, home_first, false, None);
        true
    }
    /// The week of each game in a league whose members meet once each over
    /// every week it has (the GAC's 12 schools in 11 weeks): one game at a
    /// time paints itself into a corner there, so the weeks are the rounds
    /// of a round robin, seated around the rivalries that have their dates.
    fn round_robin(&self, games: &[(usize, usize)], last: usize) -> Option<HashMap<(usize, usize), usize>> {
        let pair = |a: usize, b: usize| (a.min(b), a.max(b));
        let mut seats: Vec<usize> = games.iter().flat_map(|&(h, a)| [h, a]).collect();
        seats.sort_unstable();
        seats.dedup();
        let n = seats.len();
        if n % 2 == 1 || n != last + 1 || games.len() != n * last / 2 {
            return None;
        }
        let mut fixed: Vec<((usize, usize), usize)> = Vec::new();
        for g in self.games.iter().filter(|g| seats.iter().any(|&p| g.involves(p))) {
            fixed.push((pair(g.home, g.away), self.y.cfb_weeks.iter().position(|&w| w == g.date)?));
        }
        // Seat 0 stays put and the rest turn: in round `r` it meets seat `r`
        // and the others meet the seat as far on the other side of it.
        let round = |i: usize, j: usize| match (i.min(j), i.max(j)) {
            (0, j) => j - 1,
            (i, j) => ((i + j - 2) * n / 2) % last,
        };
        for attempt in 0..500u64 {
            seats.sort_by_key(|&p| (self.key(p as u64 ^ 0x5EA7, attempt).same_bits(), p));
            let at: HashMap<usize, usize> = seats.iter().enumerate().map(|(i, &p)| (p, i)).collect();
            let mut week_of = vec![0; last];
            let mut taken = vec![false; last + 1];
            let fits = fixed.iter().all(|&((a, b), wk)| {
                let (Some(&i), Some(&j)) = (at.get(&a), at.get(&b)) else { return false };
                let r = round(i, j);
                if week_of[r] == 0 && wk > 0 && !taken[wk] {
                    week_of[r] = wk;
                    taken[wk] = true;
                }
                week_of[r] == wk && wk > 0
            });
            if !fits {
                continue;
            }
            let mut left = (1..=last).filter(|&wk| !taken[wk]);
            for wk in week_of.iter_mut().filter(|wk| **wk == 0) {
                *wk = left.next()?;
            }
            return Some(games.iter().map(|&(h, a)| (pair(h, a), week_of[round(at[&h], at[&a])])).collect());
        }
        None
    }
    /// A league game at its host's: with no week open for both, a league
    /// game in the way moves.
    fn place_league(&mut self, home: usize, away: usize, rivalry: Option<usize>, last: usize) {
        if self.opp[home].contains(&away) {
            return;
        }
        let order = self.week_order(home.min(away), home.max(away), true, last);
        let open = order.into_iter().find(|&wk| self.free(home, wk) && self.free(away, wk));
        if let Some(wk) = open.or_else(|| self.make_room(home, away)).or_else(|| self.swap_weeks(home, away, last)) {
            self.add(home, away, Some(wk), self.y.cfb_weeks[wk], true, true, rivalry);
        }
    }
}

impl Builder<'_> {
    /// The season's dates, dealt over every school's whole season
    /// (`season_dates`): one game at a time, each in a week its two sides
    /// have open, can't see that a team has just played three on the road.
    /// Rivalries, neutral sites and Week 0's exceptions keep their dates.
    fn deal_dates(&mut self) {
        use super::finance::college::tier;
        use super::season_dates::{self as dates, Fixture, Side};
        let sides: Vec<Side> = (self.w.programs.iter())
            .map(|p| Side {
                first: first_week(p.division, self.season),
                last: last_week(p.division, self.y)
                    - (p.division == Division::FBS && early_finish(&p.conference, self.season)) as usize,
                habits: match (p.division, tier(self.w, p.id, self.season)) {
                    (_, 0) => &dates::POWER,
                    (Division::FBS, _) => &dates::GROUP,
                    (Division::FCS, _) => &dates::FCS,
                    (Division::D3, _) => &dates::D3,
                    _ => &dates::SMALL,
                },
            })
            .collect();
        // Army and Navy's game has a day of its own, outside the weeks.
        let (mut on, mut list): (Vec<usize>, Vec<Fixture>) = Default::default();
        for (k, g) in self.games.iter().enumerate() {
            let Some(week) = self.y.cfb_weeks.iter().position(|&d| d == g.date) else { continue };
            if g.rivalry.is_some_and(|r| RIVALRIES[r].slot == RivalrySlot::ArmyNavy) {
                continue;
            }
            let neutral = g.site.is_some();
            // Before its sides' first week: a Week 0 game by exception.
            let early = week < sides[g.home].first.max(sides[g.away].first);
            let fixed = neutral || g.rivalry.is_some() || early;
            on.push(k);
            list.push(Fixture { home: g.home, away: g.away, week, fixed, neutral, league: g.conference });
        }
        let was: Vec<usize> = list.iter().map(|f| f.week).collect();
        dates::deal(&mut list, &sides, self.y.cfb_weeks.len(), self.seed ^ 0xDA7E5);
        for ((&k, f), was) in on.iter().zip(&list).zip(was) {
            if f.week != was {
                self.redate(k, f.week);
            }
        }
    }
}

impl Builder<'_> {
    /// The season's Week 0 games while opening then takes an exception, as
    /// many as there really were (`EARLY_GAMES`): a kind of game first, by
    /// how often each really was one, then a game of that kind. Hawai'i,
    /// whose own exception lets it and its hosts start early, plays in one
    /// every season since 2016. Nobody else plays before Labor Day weekend.
    fn open_early(&mut self) {
        use super::finance::college::tier;
        let Some(&(_, fbs, fcs)) = EARLY_GAMES.iter().rev().find(|e| e.0 <= self.season) else { return };
        let fbs =
            if first_week(Division::FBS, self.season) == 0 || self.season >= STANDARD_START_FBS { 0 } else { fbs };
        let fcs = if self.season >= STANDARD_START_FCS_D2 { 0 } else { fcs };
        let since = (self.season >= 2005) as usize;
        let kind = |b: &Self, g: &Game| -> Option<usize> {
            let t = |p: usize| match b.w.programs[p].division {
                Division::FBS => Some(tier(b.w, p, b.season).min(1)),
                Division::FCS => Some(2),
                _ => None,
            };
            let (h, a) = (t(g.home)?, t(g.away)?);
            Some(match (h.min(a), h.max(a), g.conference) {
                (0, 0, league) => league as usize,
                (0, 1, _) => 2,
                (1, 1, league) => 3 + league as usize,
                (0, _, _) => 5,
                (1, _, _) => 6,
                _ => 7,
            })
        };
        let hawaii = |b: &Self, g: &Game| [g.home, g.away].iter().any(|&p| b.w.programs[p].real_name == "Hawaii");
        for n in 0..(fbs + fcs) as u64 {
            // Nobody opens twice, and a listed rivalry keeps its week.
            let can: Vec<(usize, usize)> = (0..self.games.len())
                .filter(|&k| {
                    let g = &self.games[k];
                    g.rivalry.is_none() && self.free(g.home, 0) && self.free(g.away, 0)
                })
                .filter_map(|k| Some((k, kind(self, &self.games[k])?)))
                .collect();
            let of: Vec<usize> = if n >= fbs as u64 {
                can.iter().filter(|c| c.1 == 7 && !self.games[c.0].conference).map(|c| c.0).collect()
            } else {
                let his = can.iter().filter(|c| hawaii(self, &self.games[c.0]) && !self.games[c.0].conference);
                let his: Vec<usize> = his.map(|c| c.0).collect();
                if n == 0 && self.season >= 2016 && !his.is_empty() {
                    his
                } else {
                    let odds = EARLY_KINDS[since];
                    let mut at = self.key(0x0FE2 ^ n, 1) * odds.iter().sum::<f64>();
                    let pick = (0..odds.len()).find(|&k| {
                        at -= odds[k];
                        at < 0.0
                    });
                    can.iter().filter(|c| Some(c.1) == pick).map(|c| c.0).collect()
                }
            };
            if of.is_empty() {
                continue;
            }
            let k = of[((self.key(0x0FE2 ^ n, 2) * of.len() as f64) as usize).min(of.len() - 1)];
            let (home, away, date) = (self.games[k].home, self.games[k].away, self.games[k].date);
            let Some(was) = self.y.cfb_week(date) else { continue };
            for p in [home, away] {
                self.busy[p][was] = false;
                self.busy[p][0] = true;
            }
            self.redate(k, 0);
        }
    }
}

/// Whether a league's members end their regular season a week early to
/// play its title game on the last Saturday (the Group of 6 from 2027).
pub(crate) fn early_finish(conf: &str, season: i32) -> bool {
    crate::calendar::anchors::cfb_postseason(season) == crate::calendar::CfbPostseason::TwentyFourTeam
        && !crate::calendar::rules::power_four(conf)
        && !independent(conf)
        && super::league_rules::has_title_game(conf, season)
}

fn independent(conf: &str) -> bool {
    conf.contains("Independent")
}

/// Builds a season's regular-season schedule for every division.
pub(crate) fn build(w: &World, season: i32, y: &YearDates) -> Vec<Game> {
    let np = w.programs.len();
    let nw = y.cfb_weeks.len();
    let seed = w.options.seed as u64 ^ ((season as u64) << 24) ^ 0x5C4E_D01E;
    let by_name: HashMap<&str, usize> = w.programs.iter().map(|p| (p.real_name.as_str(), p.id)).collect();
    let sites = super::data::published(season).iter().filter_map(|g| {
        let (a, c) = (*by_name.get(g.home)?, *by_name.get(g.away)?);
        let s = &super::deals::SITES[super::deals::site_of(g)? as usize];
        Some(((a.min(c), a.max(c)), Site { state: geo::state_index(s.state)?, town: s.town, indoor: s.indoor }))
    });
    let mut b = Builder {
        w,
        y,
        season,
        seed,
        busy: vec![vec![false; nw]; np],
        opp: vec![HashSet::new(); np],
        count: vec![0; np],
        home: vec![0; np],
        games: Vec::new(),
        sites: sites.collect(),
    };
    // From 2027 a Group of 6 league that keeps its title game plays it on
    // the regular season's last Saturday, so its members finish a week
    // early: each gives up one of its two open weeks (Cain 2026-12-10).
    if crate::calendar::anchors::cfb_postseason(season) == crate::calendar::CfbPostseason::TwentyFourTeam {
        let last = last_week(Division::FBS, y);
        for p in w.programs.iter().filter(|p| p.division == Division::FBS && p.fields_games(season)) {
            if early_finish(&p.conference, season) {
                b.busy[p.id][last] = true;
            }
        }
    }

    // --- Each league's opponents and home sites (`league_rota`) --------------------------
    let met = super::league_rota::meetings(w, season);
    let mut leagues: Vec<(Division, Vec<(usize, usize)>)> = Vec::new();
    for division in Division::ALL {
        let mut confs: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for p in w.programs.iter().filter(|p| p.division == division && p.fields_games(season)) {
            confs.entry(p.conference.as_str()).or_default().push(p.id);
        }
        for (name, list) in confs.iter().filter(|(name, list)| !independent(name) && list.len() >= 2) {
            let cseed = seed ^ (name.len() as u64 * 131 + name.bytes().map(|x| x as u64).sum::<u64>());
            let mut games = super::league_rota::schedule(w, name, list, season, &met, cseed);
            games.sort_by(|x, y| {
                let key = |g: &(usize, usize)| key_uniform(cseed ^ 3, (g.0.min(g.1) * 4099 + g.0.max(g.1)) as u64);
                key(x).same_cmp(&key(y)).then(x.cmp(y))
            });
            leagues.push((division, games));
        }
    }
    let host: HashMap<(usize, usize), usize> =
        leagues.iter().flat_map(|l| &l.1).map(|&(h, a)| ((h.min(a), h.max(a)), h)).collect();

    // --- Rivalries in their slots (A28) ----------------------------------------------
    let mut rivalry_week_taken = vec![false; np];
    let mut flex: Vec<(bool, usize, usize, usize)> = Vec::new();
    // The ones outside a league whose week is taken (USC meets UCLA that
    // weekend, not Notre Dame): played on another, once the leagues are in.
    let mut moved: Vec<(usize, usize, usize)> = Vec::new();
    for (k, r) in RIVALRIES.iter().enumerate() {
        let (Some(&a), Some(&c)) = (by_name.get(r.a), by_name.get(r.b)) else { continue };
        let (pa, pc) = (&w.programs[a], &w.programs[c]);
        if pa.division != pc.division || !pa.fields_games(season) || !pc.fields_games(season) {
            continue;
        }
        // Only in its real years: starts, pauses and ends (part B 28).
        if super::data::rivalry_past(r.a, r.b).is_some_and(|h| !h.played(season)) {
            continue;
        }
        let last = last_week(pa.division, y);
        let same_conf =
            pa.conference == pc.conference && !independent(&pa.conference) && r.slot != RivalrySlot::ArmyNavy;
        // A league's rivalry is played when its schedule has it, where it
        // says; the others alternate as they really do.
        let home_first = match host.get(&(a.min(c), a.max(c))) {
            Some(&h) if same_conf => h == a,
            None if same_conf => continue,
            _ => super::league_rota::rivalry_host(r.a, r.b, season) == r.a,
        };
        match r.slot {
            RivalrySlot::ArmyNavy => {
                if !b.opp[a].contains(&c) {
                    b.add(a, c, None, y.army_navy, home_first, false, Some(k));
                }
            }
            RivalrySlot::RivalryWeek => {
                if rivalry_week_taken[a] || rivalry_week_taken[c] || !b.free(a, last) || !b.free(c, last) {
                    if same_conf {
                        flex.push((home_first, a, c, k));
                    } else {
                        moved.push(if home_first { (a, c, k) } else { (c, a, k) });
                    }
                    continue;
                }
                rivalry_week_taken[a] = true;
                rivalry_week_taken[c] = true;
                b.add(a, c, Some(last), y.cfb_weeks[last], home_first, same_conf, Some(k));
            }
            RivalrySlot::Week(n) => {
                let wk = n.min(last);
                if b.opp[a].contains(&c) {
                    continue;
                }
                if b.free(a, wk) && b.free(c, wk) {
                    b.add(a, c, Some(wk), y.cfb_weeks[wk], home_first, same_conf, Some(k));
                } else if same_conf {
                    flex.push((home_first, a, c, k));
                } else {
                    moved.push(if home_first { (a, c, k) } else { (c, a, k) });
                }
            }
        }
    }
    for (home_first, a, c, k) in flex {
        let last = last_week(w.programs[a].division, y);
        let (home, away) = if home_first { (a, c) } else { (c, a) };
        b.place_league(home, away, Some(k), last);
    }
    // --- Conference games -------------------------------------------------------------
    // The leagues set their schedules first, around the rivalries: a
    // league schedule is never short for a member's contracts (update 2,
    // lane 6, R7; the contracts going first left about one FBS team in
    // twelve one or two league games short).
    for (division, games) in leagues {
        let last = last_week(division, y);
        let rounds = b.round_robin(&games, last);
        for (home, away) in games {
            match rounds.as_ref().map(|r| r[&(home.min(away), home.max(away))]) {
                Some(wk) if !b.opp[home].contains(&away) => {
                    b.add(home, away, Some(wk), y.cfb_weeks[wk], true, true, None);
                }
                Some(_) => {}
                None => b.place_league(home, away, None, last),
            }
        }
    }
    // A contract or booking goes in only with room left: a season never
    // runs past its games (a school that changed conferences since signing
    // plays its new league's schedule and drops what doesn't fit).
    let room = |b: &Builder, x: usize| -> bool { b.count[x] < games_target(w.programs[x].division, season) };
    for (home, away, k) in moved {
        if b.opp[home].contains(&away) || !room(&b, home) || !room(&b, away) {
            continue;
        }
        let last = last_week(w.programs[home].division, y).min(last_week(w.programs[away].division, y));
        if let Some(wk) = b.contract_week(b.week_order(home, away, true, last), home, away, last) {
            b.add(home, away, Some(wk), y.cfb_weeks[wk], true, false, Some(k));
        }
    }
    // Non-conference games you booked years ahead (update 2, L10); a
    // neutral-site one is a contract below.
    for (home, away) in super::legacy::college::booked_games(w, season) {
        if home >= np || away >= np || b.opp[home].contains(&away) {
            continue;
        }
        if !w.programs[home].fields_games(season) || !w.programs[away].fields_games(season) {
            continue;
        }
        if !room(&b, home) || !room(&b, away) {
            continue;
        }
        let last = last_week(w.programs[home].division, y).min(last_week(w.programs[away].division, y));
        let order = b.week_order(home, away, false, last);
        if let Some(wk) = b.contract_week(order, home, away, last) {
            b.add(home, away, Some(wk), y.cfb_weeks[wk], true, false, None);
        }
    }
    // The world's non-conference contracts (update 2, lane 6): signed years
    // ago, played now. A neutral-site kickoff game opens the season; the
    // rest go where both have the date.
    let mut deals: Vec<&super::deals::Deal> = super::deals::for_season(w, season).collect();
    deals.sort_by_key(|d| (d.kind != super::deals::DealKind::Neutral, !d.published, d.home, d.away));
    for d in deals {
        let (home, away) = (d.home, d.away);
        if home >= np || away >= np || b.opp[home].contains(&away) {
            continue;
        }
        let (ph, pa) = (&w.programs[home], &w.programs[away]);
        if !ph.fields_games(season) || !pa.fields_games(season) {
            continue;
        }
        if !room(&b, home) || !room(&b, away) {
            continue;
        }
        let last = last_week(ph.division, y).min(last_week(pa.division, y));
        let order = match d.site {
            Some(_) => vec![1, 2],
            None => b.week_order(home, away, false, last),
        };
        if let Some(wk) = b.contract_week(order, home, away, last) {
            // A series the rivals took up again after years apart.
            let rival = |r: &crate::calendar::data::Rivalry| {
                (r.a == ph.real_name && r.b == pa.real_name) || (r.a == pa.real_name && r.b == ph.real_name)
            };
            b.add(home, away, Some(wk), y.cfb_weeks[wk], true, false, RIVALRIES.iter().position(rival));
            if let Some(s) = d.site.and_then(|k| super::deals::SITES.get(k as usize)) {
                let g = b.games.last_mut().unwrap();
                g.site = Some(Site { state: geo::state_index(s.state).unwrap_or(0), town: s.town, indoor: s.indoor });
            }
        }
    }

    for division in Division::ALL {
        let last = last_week(division, y);
        let target = games_target(division, season);
        let members: Vec<usize> =
            w.programs.iter().filter(|p| p.division == division && p.fields_games(season)).map(|p| p.id).collect();
        // --- FBS buy games: most FBS teams host one FCS opponent ------------------------
        let visits = |p: &&super::program::Program| p.division == Division::FCS && p.fields_games(season);
        let fcs: Vec<usize> = w.programs.iter().filter(visits).map(|p| p.id).collect();
        if division == Division::FBS {
            // The FCS schools' league games are already in, so a buy game
            // never pushes one past 12 games (one FBS opponent each, rarely two).
            for &i in &members {
                let wants = super::deals::hosts_fcs(w, i, season);
                if b.count[i] >= target || !wants || b.home[i] >= super::deals::home_most(w, i, season) {
                    continue;
                }
                // Already hosting an FCS school under contract.
                if b.opp[i].iter().any(|&j| w.programs[j].division == Division::FCS) {
                    continue;
                }
                b.buy_fcs(i, &fcs, last);
            }
        }
        // --- Non-conference games, then a last fill ---------------------------------------
        for pass in 0..2 {
            let mut order: Vec<usize> = members.iter().copied().filter(|&i| b.count[i] < target).collect();
            // An independent has the most dates to fill and picks first,
            // while the others still have theirs; then the Power 4 schools
            // short of the qualifying standard, before a smaller school
            // takes the date they need.
            let alone = |p: usize| !independent(&w.programs[p].conference);
            order.sort_by(|&x, &y| {
                let key = |p: usize| b.key(p as u64 ^ pass, 11);
                let met = |p: usize| !b.qualifying_short(p);
                alone(x).cmp(&alone(y)).then(met(x).cmp(&met(y))).then(key(x).same_cmp(&key(y)))
            });
            for i in order {
                while b.count[i] < target {
                    let mut cands: Vec<(f64, usize)> = members
                        .iter()
                        .copied()
                        .filter(|&j| {
                            j != i
                                && b.count[j] < target
                                && !b.opp[i].contains(&j)
                                && (w.programs[i].conference != w.programs[j].conference
                                    || independent(&w.programs[i].conference)
                                    || pass == 1)
                        })
                        .map(|j| {
                            use super::finance::college::tier;
                            let miles = geo::miles(w.programs[i].state, w.programs[j].state);
                            // A date filled late is a bought game, rarely
                            // two Power 4 schools (realism audit item 19);
                            // from 2027 a Power 4 school short of the
                            // qualifying standard looks for Power 4 schools
                            // and Notre Dame first.
                            let power = tier(w, i, season) == 0 && tier(w, j, season) == 0;
                            let short = b.qualifying_short(i);
                            let far = match (short, tier(w, j, season) == 0) {
                                (true, true) => -3000.0,
                                (true, false) => 3000.0,
                                _ if power && pass == 0 => 1500.0,
                                _ => 0.0,
                            };
                            // One of the two has to host it.
                            let full = if b.home_full(i) && b.home_full(j) { 4000.0 } else { 0.0 };
                            (miles + far + full + 1500.0 * b.key(i as u64 * 131 + j as u64, season as u64 ^ pass), j)
                        })
                        .collect();
                    cands.sort_by(|x, y| x.0.same_cmp(&y.0));
                    let mut placed = false;
                    for (_, j) in cands.into_iter().take(if pass == 0 { 25 } else { usize::MAX }) {
                        if b.place(i, j, last) {
                            placed = true;
                            break;
                        }
                    }
                    if !placed {
                        break;
                    }
                }
            }
        }
        // An FBS school no other has a date for hosts an FCS school. With
        // its home games full it plays one game short rather, never two.
        if division == Division::FBS {
            for &i in &members {
                while b.count[i] + u32::from(b.home_full(i)) < target && b.buy_fcs(i, &fcs, last) {}
            }
        }
    }

    b.open_early();
    b.deal_dates();

    let mut games = b.games;
    weeknights(&mut games, w, season, y, seed);
    // --- Senior day and homecoming (A27) ------------------------------------------------
    games.sort_by(|x, y| x.date.cmp(&y.date).then(x.home.cmp(&y.home)));
    for p in 0..np {
        let home: Vec<usize> = (0..games.len()).filter(|&k| games[k].home == p && games[k].site.is_none()).collect();
        if let Some(&k) = home.last() {
            games[k].senior_day = true;
        }
        // Homecoming: an October home game, usually against a beatable opponent.
        let oct: Vec<usize> = home.iter().copied().filter(|&k| games[k].date.month() == 10).collect();
        let pick = oct
            .iter()
            .copied()
            .min_by(|&x, &z| w.programs[games[x].away].prestige.same_cmp(&w.programs[games[z].away].prestige))
            .or_else(|| home.get(home.len() / 2).copied());
        if let Some(k) = pick {
            games[k].homecoming = true;
        }
    }
    games
}

/// Each pair's spans of years: first, last, Thanksgiving (true) or the day after.
type Spans = &'static [(i32, i32, bool)];

/// Rivalry-week games played on Thanksgiving (true) or the day after
/// (false), by years (part B 31; minor bug 46): the real 2001-2025
/// schedules (`data/real-world/memory_checks.json`, `college_holiday_games`
/// `by_pair`), earlier years from memory, and from 2026 each pair keeps its
/// 2025 day. Years not listed stay on Saturday or the MAC's weeknights.
const HOLIDAY_GAMES: &[(&str, &str, Spans)] = &[
    ("Texas", "Texas A&M", &[(1984, 2000, true), (2001, 2007, false), (2008, 2011, true), (2025, 9999, false)]),
    (
        "Ole Miss",
        "Mississippi State",
        &[
            (2001, 2003, true),
            (2007, 2008, false),
            (2013, 2013, true),
            (2017, 2019, true),
            (2021, 2023, true),
            (2024, 9999, false),
        ],
    ),
    ("Nebraska", "Iowa", &[(2011, 9999, false)]),
    ("Missouri", "Arkansas", &[(2014, 2019, false), (2021, 2023, false)]),
    ("LSU", "Arkansas", &[(1992, 2008, false), (2011, 2013, false)]),
    (
        "Washington",
        "Washington State",
        &[(2012, 2013, false), (2015, 2016, false), (2018, 2019, false), (2021, 2021, false)],
    ),
    (
        "Oregon",
        "Oregon State",
        &[
            (2006, 2006, false),
            (2013, 2013, false),
            (2015, 2015, false),
            (2018, 2018, false),
            (2020, 2020, false),
            (2023, 2023, false),
        ],
    ),
    ("Toledo", "Bowling Green", &[(2001, 2001, false), (2007, 2009, false)]),
    ("UCF", "South Florida", &[(2013, 2014, false), (2015, 2015, true), (2017, 2021, false)]),
    ("Virginia", "Virginia Tech", &[(2014, 2014, false), (2017, 2019, false)]),
    ("Pittsburgh", "West Virginia", &[(2000, 2000, false), (2004, 2005, true), (2008, 2011, false)]),
];

/// College games off Saturday (part B 31). Proposed, not confirmed, sized
/// from memory of the TV schedules: FBS Thursday nights from 1990 (one a
/// week, two from 2000, three from 2010) and Friday nights from 1995 (one
/// a week, three from 2005), more on opening weekend; a Labor Day Monday
/// game from 1997; the MAC's November weeknights from 2006; Thanksgiving
/// and Black Friday games in rivalry week. A team moved to a weeknight had
/// a bye before (Thursday and midweek) or played the Saturday before (Friday).
fn weeknights(games: &mut [Game], w: &World, season: i32, y: &YearDates, seed: u64) {
    let key = |a: u64, b: u64| key_uniform(seed ^ 0x3EEC, a.wrapping_mul(7919) ^ b);
    let thursdays = match season {
        ..=1989 => 0,
        1990..=1999 => 1,
        2000..=2009 => 2,
        _ => 3,
    };
    let fridays = match season {
        ..=1994 => 0,
        1995..=2004 => 1,
        _ => 3,
    };
    let last = last_week(Division::FBS, y);
    let night = |w: &World, home: usize| {
        if et_offset(&w.states[w.programs[home].state].code) >= 2 { (22, 30) } else { (19, 30) }
    };
    // Each team's game dates, kept current as games move.
    let mut dates: HashMap<usize, Vec<Date>> = HashMap::new();
    for g in games.iter() {
        dates.entry(g.home).or_default().push(g.date);
        dates.entry(g.away).or_default().push(g.date);
    }
    // At least `days` between the moved game and each of the team's other games.
    let rested = |dates: &HashMap<usize, Vec<Date>>, t: usize, this: Date, to: Date, days: i32| {
        dates[&t].iter().filter(|&&d| d != this).all(|&d| d.days_to(to).abs() >= days)
    };
    for wk in 0..=last {
        let sat = y.cfb_weeks[wk];
        // The few Week 0 games by exception have Saturday to themselves.
        if wk < first_week(Division::FBS, season) {
            continue;
        }
        let mut list: Vec<usize> = (0..games.len())
            .filter(|&k| {
                let g = &games[k];
                g.division == Division::FBS && g.kind == GameKind::Regular && g.date == sat && g.site.is_none()
            })
            .collect();
        list.sort_by(|&a, &b| key(a as u64, wk as u64).same_cmp(&key(b as u64, wk as u64)));
        let mut moves: Vec<(usize, Date, (u16, u16))> = Vec::new();
        let opening = wk <= 1;
        let rivalry_week = wk == last;
        // Thanksgiving and Black Friday.
        if rivalry_week && season >= 1990 {
            for &k in &list {
                let g = &games[k];
                let (h, a) = (w.programs[g.home].real_name.as_str(), w.programs[g.away].real_name.as_str());
                let hit = HOLIDAY_GAMES
                    .iter()
                    .filter(|x| (x.0 == h && x.1 == a) || (x.0 == a && x.1 == h))
                    .find_map(|x| x.2.iter().find(|r| (r.0..=r.1).contains(&season)).map(|r| r.2));
                if let Some(thanksgiving) = hit {
                    let day = if thanksgiving { y.thanksgiving } else { y.thanksgiving.add(1) };
                    let ko = if thanksgiving { night(w, g.home) } else { (12, 0) };
                    moves.push((k, day, ko));
                }
            }
        }
        let mut n_thu = if opening { 3 * thursdays } else { thursdays };
        let mut n_fri = if opening { 2 * fridays } else { fridays };
        // A Labor Day Monday night game on opening weekend.
        let mut monday = season >= 1997 && sat.add(2) == y.labor_day;
        let mac_midweek = season >= 2006 && sat.month() == 11;
        for &k in &list {
            if moves.iter().any(|m| m.0 == k) {
                continue;
            }
            let g = &games[k];
            if g.rivalry.is_some() && rivalry_week {
                continue;
            }
            let (h, a) = (g.home, g.away);
            if mac_midweek && g.conference && w.programs[h].conference == "MAC" {
                let day = sat.add(if key(k as u64, 0x3ED) < 0.5 { -4 } else { -3 });
                if rested(&dates, h, sat, day, 6) && rested(&dates, a, sat, day, 6) {
                    moves.push((k, day, (19, 0)));
                    continue;
                }
            }
            if monday && !g.conference {
                moves.push((k, sat.add(2), (20, 0)));
                monday = false;
                continue;
            }
            if n_thu > 0 && rested(&dates, h, sat, sat.add(-2), 9) && rested(&dates, a, sat, sat.add(-2), 9) {
                moves.push((k, sat.add(-2), night(w, h)));
                n_thu -= 1;
                continue;
            }
            if n_fri > 0 && rested(&dates, h, sat, sat.add(-1), 6) && rested(&dates, a, sat, sat.add(-1), 6) {
                moves.push((k, sat.add(-1), night(w, h)));
                n_fri -= 1;
            }
        }
        for (k, day, ko) in moves {
            let g = &mut games[k];
            for t in [g.home, g.away] {
                if let Some(v) = dates.get_mut(&t) {
                    for d in v.iter_mut().filter(|d| **d == g.date) {
                        *d = day;
                    }
                }
            }
            g.date = day;
            g.kickoff = ko;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WorldOptions;

    /// Realism audit item 19: ten years of the athletic directors' books,
    /// then a season's non-conference games by kind, a team a season,
    /// against real FBS 2021-2025 (`deals::MIX`): a Power 4 school 0.83
    /// FCS visitors, 1.23 Power 4 opponents, 1.17 Group of 5 visitors and
    /// 0.33 games away to one; a Group of 5 school 0.98 FCS visitors, 1.22
    /// games at a Power 4 school, 0.31 at home to one and 2.03 with its
    /// own kind. On world seed 321 before: Power 4 0.62, 1.98, 0.71 and
    /// 0.30; Group of 5 0.58, 0.71, 0.30 and 2.73.
    #[test]
    fn non_conference_seasons_look_real() {
        use crate::world::finance::college::tier;
        let mut w = World::empty(WorldOptions {
            scale: 0.01,
            history_years: 0,
            start_year: 2026 + crate::world::SPIN_UP_YEARS as i32,
            ..Default::default()
        });
        w.deals.clear();
        for now in 2016..=2025 {
            w.year = now;
            crate::world::deals::top_up(&mut w);
        }
        w.year = 2026;
        let games = build(&w, 2026, &YearDates::new(2026));
        // [FCS, Power 4, Group of 5 at home, Group of 5 away] for a Power 4
        // school; [FCS, Power 4 away, Power 4 at home, Group of 5] for a
        // Group of 5 school; and the teams.
        let mut mix = [[0.0f64; 4]; 2];
        let mut teams = [0.0f64; 2];
        for p in w.programs.iter().filter(|p| p.division == Division::FBS && p.fields_games(2026)) {
            let me = tier(&w, p.id, 2026);
            teams[me as usize] += 1.0;
            for g in games.iter().filter(|g| g.involves(p.id) && !g.conference) {
                let q = g.opponent(p.id);
                let home = g.home == p.id && g.site.is_none();
                let them = tier(&w, q, 2026);
                let k = match (me, them) {
                    (_, 2..) => 0,
                    (0, 0) => 1,
                    (0, _) => 2 + !home as usize,
                    (_, 0) => 1 + home as usize,
                    _ => 3,
                };
                mix[me as usize][k] += 1.0;
            }
        }
        // The books alone, before the builder fills late.
        let mut books = [[0.0f64; 4]; 2];
        for p in w.programs.iter().filter(|p| p.division == Division::FBS && p.fields_games(2026)) {
            let me = tier(&w, p.id, 2026).min(1) as usize;
            let c = crate::world::deals::mix_count(&w, p.id, 2026);
            for k in 0..4 {
                books[me][k] += c[k] / teams[me].max(1.0);
            }
        }
        eprintln!("books: Power 4 {:.2?}; Group of 5 {:.2?}", books[0], books[1]);
        let per = |t: usize, k: usize| mix[t][k] / teams[t].max(1.0);
        eprintln!(
            "Power 4 ({}): FCS {:.2}, Power 4 {:.2}, Group of 5 home {:.2}, away {:.2}; Group of 5 ({}): FCS {:.2}, Power 4 away {:.2}, home {:.2}, Group of 5 {:.2}",
            teams[0],
            per(0, 0),
            per(0, 1),
            per(0, 2),
            per(0, 3),
            teams[1],
            per(1, 0),
            per(1, 1),
            per(1, 2),
            per(1, 3)
        );
        assert!((0.9..=1.6).contains(&per(0, 1)), "Power 4 schools play {:.2} Power 4 opponents", per(0, 1));
        assert!((0.85..=1.5).contains(&per(0, 2)), "Power 4 schools buy {:.2} home games", per(0, 2));
        assert!((0.55..=1.1).contains(&per(0, 0)), "Power 4 schools host {:.2} FCS schools", per(0, 0));
        assert!((0.85..=1.6).contains(&per(1, 1)), "Group of 5 schools go to {:.2} Power 4 hosts", per(1, 1));
        assert!((1.5..=2.5).contains(&per(1, 3)), "Group of 5 schools play {:.2} of their own kind", per(1, 3));
    }

    #[test]
    fn a_season_schedule_looks_real() {
        // The world opens in 2026 (after its spin-up years), so the programs
        // carry their 2026 divisions and conferences.
        let w = World::empty(WorldOptions {
            scale: 0.01,
            history_years: 0,
            start_year: 2026 + crate::world::SPIN_UP_YEARS as i32,
            ..Default::default()
        });
        assert_eq!(w.year, 2026);
        let y = YearDates::new(2026);
        let games = build(&w, 2026, &y);
        // Programs that dropped football keep their old division but play no one.
        let fbs: Vec<usize> =
            w.programs.iter().filter(|p| p.division == Division::FBS && p.fields_games(2026)).map(|p| p.id).collect();
        let mut counts: Vec<u32> = fbs.iter().map(|&p| games.iter().filter(|g| g.involves(p)).count() as u32).collect();
        counts.sort();
        let avg = counts.iter().sum::<u32>() as f64 / counts.len() as f64;
        assert!(avg > 11.5, "FBS teams average {avg:.2} games");
        let few: Vec<String> = fbs
            .iter()
            .filter(|&&p| games.iter().filter(|g| g.involves(p)).count() < 10)
            .map(|&p| format!("{} ({})", w.programs[p].real_name, w.programs[p].conference))
            .collect();
        assert!(counts[0] >= 10, "fewest games {}: {few:?}", counts[0]);
        // No team plays twice on one day.
        for &p in &fbs {
            let mut days: Vec<Date> = games.iter().filter(|g| g.involves(p)).map(|g| g.date).collect();
            let n = days.len();
            days.sort();
            days.dedup();
            assert_eq!(days.len(), n);
        }
        // The Iron Bowl in rivalry week, Army-Navy on its own Saturday.
        let id = |n: &str| w.programs.iter().find(|p| p.real_name == n).unwrap().id;
        let iron = games.iter().find(|g| g.involves(id("Alabama")) && g.involves(id("Auburn"))).unwrap();
        assert_eq!(iron.date, Date::ymd(2026, 11, 28));
        let an = games.iter().find(|g| g.involves(id("Army")) && g.involves(id("Navy"))).unwrap();
        assert_eq!(an.date, Date::ymd(2026, 12, 12));
        assert!(an.site.is_some());
        // SEC teams play 9 conference games in 2026.
        let bama = id("Alabama");
        let conf = games.iter().filter(|g| g.involves(bama) && g.conference).count();
        assert!((8..=9).contains(&conf), "Alabama plays {conf} SEC games");
        if std::env::var("AFM_DEBUG").is_ok() {
            for d in Division::ALL {
                let ids: Vec<usize> = w.programs.iter().filter(|p| p.division == d).map(|p| p.id).collect();
                let mut hist = std::collections::BTreeMap::new();
                for &p in &ids {
                    *hist.entry(games.iter().filter(|g| g.involves(p)).count()).or_insert(0) += 1;
                }
                eprintln!("{d:?} games per team {hist:?}");
            }
        }
    }

    /// The 24-team playoff's schedules (2027 on): a Group of 6 league that
    /// keeps its title game finishes a week early, so the title game can be
    /// on the last Saturday, and a Power 4 school plays 10 qualifying games
    /// (league games and Power 4 schools or Notre Dame).
    #[test]
    fn schedules_meet_the_24_team_standards() {
        use crate::world::finance::college::tier;
        let mut w = World::empty(WorldOptions {
            scale: 0.01,
            history_years: 0,
            start_year: 2026 + crate::world::SPIN_UP_YEARS as i32,
            ..Default::default()
        });
        w.deals.clear();
        for now in 2021..=2030 {
            w.year = now;
            crate::world::deals::top_up(&mut w);
        }
        w.year = 2031;
        let y = YearDates::new(2031);
        let games = build(&w, 2031, &y);
        let last = y.cfb_weeks[last_week(Division::FBS, &y)];
        assert_eq!(last, Date::ymd(2031, 11, 29));
        let fbs: Vec<usize> =
            w.programs.iter().filter(|p| p.division == Division::FBS && p.fields_games(2031)).map(|p| p.id).collect();
        let (mut early, mut met, mut power) = (0, 0, 0);
        for &p in &fbs {
            let conf = &w.programs[p].conference;
            let mine: Vec<&Game> = games.iter().filter(|g| g.involves(p)).collect();
            if early_finish(conf, 2031) {
                early += 1;
                // Army-Navy comes the week after (Army and Navy are in the American).
                assert!(
                    mine.iter().all(|g| g.date < last.add(-6) || g.date > last),
                    "{} plays in the title games' week",
                    w.programs[p].real_name
                );
                assert!(mine.len() >= 11, "{} plays {}", w.programs[p].real_name, mine.len());
            }
            if crate::calendar::rules::power_four(conf) {
                power += 1;
                let q = mine.iter().filter(|g| g.conference || tier(&w, g.opponent(p), 2031) == 0).count() as u32;
                met += (q >= crate::calendar::rules::QUALIFYING_GAMES) as u32;
                if q < crate::calendar::rules::QUALIFYING_GAMES {
                    let c = mine.iter().filter(|g| g.conference).count();
                    let opps: Vec<(String, u8)> = mine
                        .iter()
                        .filter(|g| !g.conference)
                        .map(|g| (w.programs[g.opponent(p)].real_name.clone(), tier(&w, g.opponent(p), 2031)))
                        .collect();
                    eprintln!("short: {} ({conf}) {} games, {c} league, {opps:?}", w.programs[p].real_name, mine.len());
                }
            }
        }
        assert!(early > 20, "{early} Group of 6 teams with a title game");
        let share = met as f64 / power.max(1) as f64;
        eprintln!("Power 4 schools with 10 qualifying games: {met} of {power}");
        assert!(share >= 0.9, "{met} of {power} Power 4 schools meet the standard");
        let id = |n: &str| w.programs.iter().find(|p| p.real_name == n).unwrap().id;
        let an = games.iter().find(|g| g.involves(id("Army")) && g.involves(id("Navy"))).unwrap();
        assert_eq!(an.date, Date::ymd(2031, 12, 6), "Army-Navy on the first Saturday of December");
    }
}
