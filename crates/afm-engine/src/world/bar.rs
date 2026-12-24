//! The program's bar (lane PB1 of `docs/design/program-bar.md`): what a
//! program's, an NFL club's or a high school's people expect a season to
//! reach. It belongs to the program, not the coach: a new coach inherits it.
//!
//! - **The ladder.** A season's mark is the rarest milestone it reached,
//!   each worth how rare it is at its level that season: -log2 of the share
//!   of the level's team seasons that reached it. A milestone the rule book
//!   sets the number of (the playoff and its rounds, the title, title games,
//!   conference, division and district titles) reads this season's share,
//!   so a new rule (the 24-team playoff in 2027, the end of the Power 4
//!   title games) re-prices it the season it starts; a milestone the
//!   results decide (a bowl, a winning season, 9, 10 and 11 wins) reads its
//!   share over the level's last ten seasons, so one odd year barely moves
//!   it. Each college division, the NFL and each state's high schools keep
//!   their own ladder.
//! - **How it moves.** After each season the bar moves 40% of the way toward
//!   a better mark and 20% toward a worse one; the first season sets it.
//! - **What the means add.** Then it drifts 10% toward the marks programs of
//!   the same means reach: the level's other programs this season, weighed
//!   by how near their name and money are and more for the same conference
//!   (a state's same classification at high school; the whole league in the
//!   NFL), each by its marks over its last five seasons.
//!
//! The bar is replayed through the world's history, so a career's first
//! season starts with lived bars; a file from before it replays them from
//! the seasons it keeps on load. Nothing reads the bar to decide anything
//! yet (lanes PB2-PB5): it changes no result. Sizes proposed, not confirmed.

use std::collections::HashMap;

use super::World;
use super::coach::Employer;
use super::data::Division;
use super::high_school::HsSeason;
use super::nfl_year::NflTeamSeason;
use super::program::ProgramSeason;

/// The bar moves this share of the way toward a better mark (proposed, not
/// confirmed).
pub const UP: f64 = 0.4;
/// And this share toward a worse one (proposed, not confirmed).
pub const DOWN: f64 = 0.2;
/// Each season the bar drifts this share toward its program's means
/// (proposed, not confirmed).
pub const MEANS: f64 = 0.1;
/// A results milestone's share reads this many seasons of its level.
pub const OPEN_SEASONS: i32 = 10;
/// A peer's marks over this many of its last seasons stand for what it
/// reaches.
pub const PEER_SEASONS: usize = 5;
/// A season counts in the ladder's shares from this many games (as the
/// real shares are read, `scripts/program_bar.py`).
pub const MIN_GAMES: u32 = 6;
/// How near two programs' names are read (tradition, 0-1; a high school's
/// prestige) and their money (college: the log of the athletic budget in
/// today's dollars; high school: resources, 0-1), and the weight of a
/// program from another conference (proposed, not confirmed).
pub const NAME_SPREAD: f64 = 0.08;
pub const MONEY_SPREAD: f64 = 0.3;
pub const HS_MONEY_SPREAD: f64 = 0.1;
pub const OTHER_CONFERENCE: f64 = 0.25;

/// A milestone of the ladder. `Round(k)` is reaching the playoff round `k`
/// rounds from the title game (0 the title game, 1 the semifinals, 2 the
/// quarterfinals); a bye counts as reaching the round after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Rung {
    /// A bowl or any game past the conference's own (college).
    Bowl,
    Winning,
    Wins9,
    Wins10,
    Wins11,
    /// Played the conference's title game (college).
    TitleGame,
    ConferenceTitle,
    /// Won the division (the NFL).
    DivisionTitle,
    /// Won or shared the district (high school).
    DistrictTitle,
    /// Made the playoffs (the NFL, high school, college playoffs).
    Playoffs,
    Round(u8),
    /// The national title, the Super Bowl's or a state title.
    Title,
}

/// The playoff rounds the ladder reads, from the title game back.
pub const ROUNDS: u8 = 6;
/// Every rung, in the order the ladder's counts keep them.
pub const RUNGS: [Rung; 16] = [
    Rung::Bowl,
    Rung::Winning,
    Rung::Wins9,
    Rung::Wins10,
    Rung::Wins11,
    Rung::TitleGame,
    Rung::ConferenceTitle,
    Rung::DivisionTitle,
    Rung::DistrictTitle,
    Rung::Playoffs,
    Rung::Round(5),
    Rung::Round(4),
    Rung::Round(3),
    Rung::Round(2),
    Rung::Round(1),
    Rung::Round(0),
];
const TITLE: usize = 16;
/// Counts kept a year: the sixteen rungs and the title.
pub const RUNG_COUNT: usize = 17;

impl Rung {
    pub fn index(self) -> usize {
        match self {
            Rung::Round(k) => 15 - usize::from(k.min(ROUNDS - 1)),
            Rung::Title => TITLE,
            r => RUNGS.iter().position(|&x| x == r).unwrap_or(0),
        }
    }

    pub fn of(i: usize) -> Rung {
        if i == TITLE { Rung::Title } else { RUNGS[i] }
    }

    /// A rung whose number the results decide, not the rule book.
    pub fn open(self) -> bool {
        matches!(self, Rung::Bowl | Rung::Winning | Rung::Wins9 | Rung::Wins10 | Rung::Wins11)
    }

    /// Its name in words.
    pub fn words(self) -> String {
        match self {
            Rung::Bowl => "a bowl".into(),
            Rung::Winning => "a winning season".into(),
            Rung::Wins9 => "9 wins".into(),
            Rung::Wins10 => "10 wins".into(),
            Rung::Wins11 => "11 wins".into(),
            Rung::TitleGame => "the conference title game".into(),
            Rung::ConferenceTitle => "a conference title".into(),
            Rung::DivisionTitle => "a division title".into(),
            Rung::DistrictTitle => "a district title".into(),
            Rung::Playoffs => "the playoffs".into(),
            Rung::Round(0) => "the title game".into(),
            Rung::Round(1) => "the semifinals".into(),
            Rung::Round(2) => "the quarterfinals".into(),
            Rung::Round(k) => format!("the round of {}", 1u32 << (k + 1)),
            Rung::Title => "the title".into(),
        }
    }
}

/// A level's own ladder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Level {
    College(Division),
    Nfl,
    /// A state's high schools, by the state's index.
    Hs(u16),
}

/// One level's season: its team seasons of six games or more and how many
/// reached each rung.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rungs {
    pub level: Level,
    pub year: i32,
    pub teams: u32,
    pub counts: [u32; RUNG_COUNT],
}

/// One season against the bar: its mark, the bar before it and the means
/// the bar drifted toward (none for the season that set it); the head
/// coach the season is credited to, the heat it left him (the shortfall his
/// goodwill bank didn't cover; none for the season that set the bar) and
/// his bank after it (lane PB2).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Marked {
    pub year: i32,
    pub mark: f32,
    pub bar: Option<f32>,
    pub means: Option<f32>,
    #[serde(default)]
    pub coach: Option<u32>,
    #[serde(default)]
    pub heat: Option<f32>,
    #[serde(default)]
    pub bank: f32,
}

/// The goodwill bank keeps this share of itself a year (lane PB2; proposed,
/// not confirmed): a season's credit is mostly gone in three.
pub const KEEP: f64 = 2.0 / 3.0;

/// A season against the bar for its coach: a season above it adds how far
/// above it was to his bank; one under it draws on the bank first, and only
/// what the bank can't cover is heat. The bank keeps two thirds of itself a
/// year. Returns the heat and the bank after.
pub fn judged(bar: f64, bank: f64, mark: f64) -> (f64, f64) {
    let gap = mark - bar;
    let short = (-gap).max(0.0);
    let paid = bank.min(short);
    (short - paid, KEEP * (bank - paid) + gap.max(0.0))
}

/// Where a coach stands with his program before season `year`: the bar
/// and his goodwill bank. A season already booked reads its own bar before
/// it; the bank is the one his run here built (empty for a new coach, and
/// for a coach who left and came back).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub bar: Option<f64>,
    pub bank: f64,
}

impl Book {
    pub fn standing(&self, coach: usize, year: i32) -> Standing {
        let n = self.seasons.len();
        let (bar, before) = match self.seasons.last() {
            Some(m) if m.year == year => (m.bar.map(f64::from), n.checked_sub(2).map(|i| self.seasons[i])),
            _ => (self.bar.map(f64::from), self.seasons.last().copied()),
        };
        let bank = before.filter(|m| m.coach == Some(coach as u32)).map_or(0.0, |m| f64::from(m.bank));
        Standing { bar, bank }
    }

    /// The heat his season `year` here left (the shortfall his bank didn't
    /// cover), if he coached it and it had a bar.
    pub fn heat_of(&self, coach: usize, year: i32) -> Option<f64> {
        self.seasons
            .iter()
            .rev()
            .find(|m| m.year == year)
            .filter(|m| m.coach == Some(coach as u32))
            .and_then(|m| m.heat.map(f64::from))
    }
}

/// A program's, club's or school's bar today and its seasons against it.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Book {
    pub bar: Option<f32>,
    pub seasons: Vec<Marked>,
}

impl Book {
    /// Its marks over its last `n` seasons, on average.
    pub fn recent(&self, n: usize) -> Option<f64> {
        let k = self.seasons.len().min(n);
        (k > 0)
            .then(|| self.seasons[self.seasons.len() - k..].iter().map(|m| f64::from(m.mark)).sum::<f64>() / k as f64)
    }

    /// A season booked again: its earlier booking comes off first.
    fn unbook(&mut self, year: i32) {
        if let Some(m) = self.seasons.last().copied().filter(|m| m.year == year) {
            self.seasons.pop();
            self.bar = m.bar;
        }
    }
}

/// Every bar in the world (`World::bars`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Bars {
    /// Each level's season counts, oldest first.
    pub ladder: Vec<Rungs>,
    /// By program, NFL club and high school id.
    pub college: Vec<Book>,
    pub nfl: Vec<Book>,
    pub hs: Vec<Book>,
}

impl Bars {
    /// Each rung's worth at `level` in `year`, -log2 of its share: a rule
    /// rung's this season, a results rung's over the level's last ten
    /// seasons. None for a rung nobody reached.
    pub fn worths(&self, level: Level, year: i32) -> [Option<f64>; RUNG_COUNT] {
        let mut out = [None; RUNG_COUNT];
        let rows: Vec<&Rungs> =
            self.ladder.iter().filter(|r| r.level == level && r.year <= year && r.year > year - OPEN_SEASONS).collect();
        let Some(now) = rows.iter().find(|r| r.year == year) else { return out };
        let open_teams: u32 = rows.iter().map(|r| r.teams).sum();
        for (i, slot) in out.iter_mut().enumerate() {
            let (k, n) = if Rung::of(i).open() {
                (rows.iter().map(|r| r.counts[i]).sum::<u32>(), open_teams)
            } else {
                (now.counts[i], now.teams)
            };
            if k > 0 && n > 0 {
                *slot = Some(-(f64::from(k) / f64::from(n)).log2());
            }
        }
        out
    }

    fn book(&mut self, level: Level, year: i32, seasons: &[Vec<Rung>]) {
        self.ladder.retain(|r| !(r.level == level && r.year == year));
        let mut counts = [0u32; RUNG_COUNT];
        for s in seasons {
            for r in s {
                counts[r.index()] += 1;
            }
        }
        let at = self.ladder.iter().rposition(|r| r.year <= year).map_or(0, |i| i + 1);
        self.ladder.insert(at, Rungs { level, year, teams: seasons.len() as u32, counts });
    }

    fn books(&mut self, which: Which) -> &mut Vec<Book> {
        match which {
            Which::College => &mut self.college,
            Which::Nfl => &mut self.nfl,
            Which::Hs => &mut self.hs,
        }
    }

    /// A program's book, if it has one.
    pub fn of(&self, level: Level, id: usize) -> Option<&Book> {
        match level {
            Level::College(_) => self.college.get(id),
            Level::Nfl => self.nfl.get(id),
            Level::Hs(_) => self.hs.get(id),
        }
    }
}

#[derive(Clone, Copy)]
enum Which {
    College,
    Nfl,
    Hs,
}

/// A season's mark: its rarest milestone's worth (0 for none).
pub fn mark(reached: &[Rung], worths: &[Option<f64>; RUNG_COUNT]) -> f64 {
    reached.iter().filter_map(|r| worths[r.index()]).fold(0.0, f64::max)
}

/// The bar after a season of `mark`: 40% of the way toward a better mark,
/// 20% toward a worse one; the first season sets it.
pub fn moved(bar: Option<f64>, mark: f64) -> f64 {
    match bar {
        None => mark,
        Some(b) => b + if mark > b { UP } else { DOWN } * (mark - b),
    }
}

/// Then the drift toward the means.
pub fn drifted(moved: f64, means: Option<f64>) -> f64 {
    means.map_or(moved, |m| moved + MEANS * (m - moved))
}

/// What a college season reached.
pub fn reached_college(s: &super::program::ProgramSeason) -> Vec<Rung> {
    let mut out = Vec::new();
    let w = s.wins + s.vacated;
    let p = s.post;
    for (got, r) in [
        (p.bowl, Rung::Bowl),
        (w > s.losses, Rung::Winning),
        (w >= 9, Rung::Wins9),
        (w >= 10, Rung::Wins10),
        (w >= 11, Rung::Wins11),
        (p.title_game, Rung::TitleGame),
        (s.conference_title, Rung::ConferenceTitle),
        (p.playoff.is_some(), Rung::Playoffs),
        (s.national_title, Rung::Title),
    ] {
        if got {
            out.push(r);
        }
    }
    rounds(&mut out, p.playoff);
    out
}

/// What an NFL season reached (`round`: the round it went out in, 1 the
/// wild card to 4 the Super Bowl, 5 the champion).
pub fn reached_nfl(s: &super::nfl_year::NflTeamSeason) -> Vec<Rung> {
    let mut out = Vec::new();
    if s.wins > s.losses {
        out.push(Rung::Winning);
    }
    if s.division_title {
        out.push(Rung::DivisionTitle);
    }
    if s.round >= 1 {
        out.push(Rung::Playoffs);
        rounds(&mut out, Some(4u32.saturating_sub(s.round.min(4)) as u8));
    }
    if s.round >= 5 {
        out.push(Rung::Title);
    }
    out
}

/// What a high school season reached.
pub fn reached_hs(s: &super::high_school::HsSeason) -> Vec<Rung> {
    let mut out = Vec::new();
    if s.wins + s.vacated > s.losses {
        out.push(Rung::Winning);
    }
    if s.district_title {
        out.push(Rung::DistrictTitle);
    }
    if s.playoffs {
        out.push(Rung::Playoffs);
    }
    rounds(&mut out, s.reached);
    if s.state_title {
        out.push(Rung::Title);
    }
    out
}

/// Every playoff round from the deepest reached back.
fn rounds(out: &mut Vec<Rung>, deepest: Option<u8>) {
    if let Some(d) = deepest {
        for k in d..ROUNDS {
            out.push(Rung::Round(k));
        }
    }
}

/// One team season to book: its id, the rungs it reached, its games, and
/// its peer group with its name and money (for the means).
struct Row {
    id: usize,
    coach: Option<usize>,
    reached: Vec<Rung>,
    /// What it reached as its boss judges the coach on it, when another man
    /// led some of its games (`led`).
    judged: Option<Vec<Rung>>,
    games: u32,
    group: u64,
    name: f64,
    money: f64,
}

/// Books one level's season: its ladder, each team's mark against its bar,
/// and the bar moved and drifted.
fn book_level(w: &mut World, level: Level, which: Which, year: i32, rows: Vec<Row>, money_spread: f64) {
    if rows.is_empty() {
        return;
    }
    let counted: Vec<Vec<Rung>> = rows.iter().filter(|r| r.games >= MIN_GAMES).map(|r| r.reached.clone()).collect();
    let bars = &mut w.bars;
    bars.book(level, year, &counted);
    let worths = bars.worths(level, year);
    let need = rows.iter().map(|r| r.id + 1).max().unwrap_or(0);
    let books = bars.books(which);
    if books.len() < need {
        books.resize(need, Book::default());
    }
    // The marks first, so every peer's season is in before the means.
    let marks: Vec<f64> = rows.iter().map(|r| mark(&r.reached, &worths)).collect();
    for (r, &m) in rows.iter().zip(&marks) {
        let b = &mut books[r.id];
        b.unbook(year);
        let coach = r.coach.map(|c| c as u32);
        let bank = b.seasons.last().filter(|x| coach.is_some() && x.coach == coach).map_or(0.0, |x| f64::from(x.bank));
        let (heat, bank) = match b.bar {
            Some(bar) => {
                let his = r.judged.as_ref().map_or(m, |x| mark(x, &worths));
                let (h, k) = judged(f64::from(bar), bank, his);
                (Some(h as f32), k as f32)
            }
            None => (None, 0.0),
        };
        b.seasons.push(Marked { year, mark: m as f32, bar: b.bar, means: None, coach, heat, bank });
    }
    let recent: Vec<Option<f64>> = rows.iter().map(|r| books[r.id].recent(PEER_SEASONS)).collect();
    for (i, r) in rows.iter().enumerate() {
        let (mut sum, mut weights) = (0.0, 0.0);
        for (j, q) in rows.iter().enumerate() {
            let Some(avg) = recent[j].filter(|_| j != i) else { continue };
            let near = ((r.name - q.name) / NAME_SPREAD).powi(2) + ((r.money - q.money) / money_spread).powi(2);
            let weight = (-0.5 * near).exp() * if q.group == r.group { 1.0 } else { OTHER_CONFERENCE };
            sum += weight * avg;
            weights += weight;
        }
        let means = (weights > 1e-9).then(|| sum / weights);
        let b = &mut books[r.id];
        let before = b.bar.map(f64::from);
        let after = match before {
            None => marks[i],
            Some(_) => drifted(moved(before, marks[i]), means),
        };
        b.bar = Some(after as f32);
        if let Some(m) = b.seasons.last_mut() {
            m.means = before.and(means).map(|x| x as f32);
        }
    }
}

/// A key for a group's name.
fn group_key(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

/// The coach whose goodwill a season's row moves, and his record as his boss
/// judges it when another man led some of the games (`led`): a head coach
/// suspended for most of a season keeps his own bank.
fn his_season(
    w: &World,
    e: Employer,
    year: i32,
    row: Option<usize>,
    wins: u32,
    losses: u32,
) -> (Option<usize>, Option<(u32, u32)>) {
    let coach = super::led::judged_coach(w, e, year, row);
    let his = coach.map(|c| super::led::judged(w, e, year, c, wins, losses));
    (coach, his.filter(|x| *x != (wins, losses)))
}

/// Every college division's season `year`, as each program's row keeps it.
pub(crate) fn book_college(w: &mut World, year: i32) {
    for d in Division::ALL {
        let mut rows = Vec::new();
        for (id, p) in w.programs.iter().enumerate() {
            let Some(s) = p.seasons.iter().rev().find(|s| s.year == year) else { continue };
            if s.division.unwrap_or(p.division) != d || s.wins + s.vacated + s.losses == 0 {
                continue;
            }
            let conf = s.conference.as_deref().unwrap_or(&p.conference);
            let (coach, record) = his_season(w, Employer::College(id), year, s.coach, s.wins, s.losses);
            rows.push(Row {
                id,
                coach,
                reached: reached_college(s),
                judged: record.map(|(wins, losses)| {
                    let his = ProgramSeason { wins, losses, ..s.clone() };
                    // Wins that would have made a bowl count as one.
                    if wins > s.wins {
                        super::staff::review::reached_college_so_far(&his)
                    } else {
                        reached_college(&his)
                    }
                }),
                games: s.wins + s.vacated + s.losses,
                group: group_key(conf),
                name: p.tradition,
                money: super::staff::budget_today(w, id).max(1.0).ln(),
            });
        }
        book_level(w, Level::College(d), Which::College, year, rows, MONEY_SPREAD);
    }
}

/// The NFL's season `year`: every club reads the whole league for its means.
pub(crate) fn book_nfl(w: &mut World, year: i32) {
    let rows: Vec<Row> = w
        .nfl_seasons
        .iter()
        .filter(|s| s.year == year && s.wins + s.losses + s.ties > 0)
        .map(|s| {
            let (coach, record) = his_season(w, Employer::Nfl(s.team), year, s.coach, s.wins, s.losses);
            Row {
                id: s.team,
                coach,
                reached: reached_nfl(s),
                judged: record.map(|(wins, losses)| reached_nfl(&NflTeamSeason { wins, losses, ..s.clone() })),
                games: s.wins + s.losses + s.ties,
                group: 0,
                name: 0.0,
                money: 0.0,
            }
        })
        .collect();
    book_level(w, Level::Nfl, Which::Nfl, year, rows, 1.0);
}

/// A state's high school season `year`: each school reads its state's
/// same classification for its means.
pub(crate) fn book_hs(w: &mut World, state: usize, year: i32) {
    let Some(st) = w.states.get(state) else { return };
    let rows: Vec<Row> = st
        .schools
        .iter()
        .filter_map(|&h| {
            let school = &w.high_schools[h];
            let s = school.seasons.iter().rev().find(|s| s.year == year)?;
            (s.wins + s.losses > 0).then(|| {
                let (coach, record) = his_season(w, Employer::HighSchool(h), year, s.coach, s.wins, s.losses);
                Row {
                    id: h,
                    coach,
                    reached: reached_hs(s),
                    judged: record.map(|(wins, losses)| reached_hs(&HsSeason { wins, losses, ..s.clone() })),
                    games: s.wins + s.losses,
                    group: u64::from(school.classification),
                    name: school.prestige,
                    money: school.resources,
                }
            })
        })
        .collect();
    book_level(w, Level::Hs(state as u16), Which::Hs, year, rows, HS_MONEY_SPREAD);
}

/// A file from before the bar replays it from the seasons it keeps (only
/// what the file kept: the postseason's games for a file from before lane
/// PB1 count as none, so their rungs drop out of its ladders).
pub(crate) fn after_load(w: &mut World) {
    // A file from lane PB1 kept the bars but not the coach each season was
    // credited to, so its goodwill banks are booked again from its seasons.
    let coached =
        w.bars.college.iter().chain(&w.bars.nfl).chain(&w.bars.hs).any(|b| b.seasons.iter().any(|m| m.coach.is_some()));
    if !w.bars.ladder.is_empty() && coached {
        return;
    }
    w.bars = Bars::default();
    let mut years: HashMap<i32, [bool; 3]> = HashMap::new();
    for p in &w.programs {
        for s in &p.seasons {
            years.entry(s.year).or_default()[0] = true;
        }
    }
    for s in &w.nfl_seasons {
        years.entry(s.year).or_default()[1] = true;
    }
    for h in &w.high_schools {
        for s in &h.seasons {
            years.entry(s.year).or_default()[2] = true;
        }
    }
    let mut order: Vec<(i32, [bool; 3])> = years.into_iter().collect();
    order.sort_by_key(|x| x.0);
    for (y, [college, nfl, hs]) in order {
        if college {
            book_college(w, y);
        }
        if nfl {
            book_nfl(w, y);
        }
        if hs {
            for s in 0..w.states.len() {
                book_hs(w, s, y);
            }
        }
    }
}
