//! Colleges below the FBS after 2026: who changes league (`leagues`), who
//! changes level (`levels`) and who drops football (`stops`).
//!
//! Until 2026-12-25 only FBS leagues shopped for members
//! (`finance::realign`), a move could only lead up to the FBS, and a
//! program went dark only in the real history file. So after 2026 nobody
//! below the FBS changed league or level, a new program stayed an
//! independent for life, a league that had lost its members went on as
//! three schools (the Gulf South), and no college ever dropped football
//! while six a year started it.
//!
//! Now every school reads its own case each summer: the miles to its
//! league mates, its old ties, its size and its results. A league that is
//! short of members looks for schools that fit it, first at its own level,
//! then below it, so a move at the top is filled from below as in real
//! life. When the regular season ends, every program below the FBS is read
//! for whether its school can go on paying for it (`stops::risk`): its
//! students, its results, its league and what the school puts in.
//!
//! The real moves the sizes were set against (2005-2026, by level) are in
//! `data/real-world/small_college_moves.csv` and `.json`. Every size here
//! is proposed, not confirmed.

pub mod leagues;
pub mod levels;
pub mod stops;

use crate::same::Same;
use std::collections::{BTreeMap, BTreeSet};

use crate::rng::clamp;
use crate::world::World;
use crate::world::data::{self, Division};
use crate::world::finance::draw_normal;
use crate::world::geo;
use crate::world::program::{Program, season_share};

/// The levels below the FBS, from the top down: a league that loses a
/// school to the level above looks for the next one the same summer.
pub const LEVELS: [Division; 5] = [Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO];

/// What the world keeps of its colleges below the FBS after 2026.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Lower {
    /// Schools announced for another level next season, below the FBS (the
    /// league is in `World::realign`; a move up to the FBS is in
    /// `Finance::move_up`).
    pub level: Vec<(usize, Division)>,
    /// Every move between levels after 2026.
    pub moved: Vec<Moved>,
    /// Programs that stopped after 2026.
    pub stops: Vec<stops::Stop>,
    /// Leagues that disbanded or were founded after 2026.
    pub leagues: Vec<LeagueEvent>,
    /// Leagues that were short of members last summer.
    pub short: Vec<(Division, String)>,
    /// The boards that have football on their table this season, each with
    /// the chance it was put there (`stops::table`).
    pub table: Vec<(usize, f64)>,
    /// Each program's students in `since`, to say how far they fell.
    pub students: Vec<u32>,
    /// The year they were counted: 2026, or the first summer an older
    /// world plays with this.
    pub since: i32,
}

/// One move between levels: the season it took effect.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Moved {
    pub program: usize,
    pub season: i32,
    pub from: Division,
    pub to: Division,
}

/// A league that disbanded (its last season) or was founded (its first).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct LeagueEvent {
    pub division: Division,
    pub name: String,
    pub season: i32,
    pub founded: bool,
}

impl Lower {
    /// The level a school is announced for next season, below the FBS.
    pub fn next_level(&self, p: usize) -> Option<Division> {
        self.level.iter().find(|x| x.0 == p).map(|x| x.1)
    }

    /// A program's own stop, once it has said it is over.
    pub fn stop(&self, p: usize) -> Option<&stops::Stop> {
        self.stops.iter().rev().find(|s| s.program == p)
    }

    /// Whether the whole school closed: it never plays again.
    pub fn closed(&self, p: usize) -> bool {
        self.stops.iter().any(|s| s.program == p && s.closes)
    }
}

/// The leagues of the historically Black colleges.
pub(crate) const BLACK_LEAGUES: [&str; 4] = ["SWAC", "MEAC", "CIAA", "SIAC"];

/// The historically Black colleges that play in other leagues.
const BLACK_COLLEGES: [&str; 11] = [
    "Tennessee State",
    "Hampton",
    "North Carolina A&T",
    "West Virginia State",
    "Lincoln (MO)",
    "Arkansas Baptist",
    "Florida Memorial",
    "Langston",
    "Texas College",
    "Xavier (LA)",
    "Dillard",
];

/// Schools of the Patriot League with no bar of their own on record
/// (`program::admissions`), and what they ask.
const SELECTIVE: [&str; 4] = ["Fordham", "Holy Cross", "Lafayette", "Villanova"];
const SELECTIVE_BAR: f64 = 3.1;

/// What an ordinary school of a level asks of its students, a core GPA.
fn usual_bar(d: Division) -> f64 {
    match d {
        Division::D3 => 2.5,
        Division::NAIA | Division::JUCO => 2.0,
        _ => 2.3,
    }
}

/// What a school asks of its students at a level, its own or another.
fn bar_at(p: &Program, d: Division) -> f64 {
    if SELECTIVE.contains(&p.real_name.as_str()) {
        return SELECTIVE_BAR;
    }
    let own = if p.division == d {
        p.admissions_bar
    } else {
        crate::world::program::admissions(d, &p.conference, &p.real_name).0
    };
    own.max(usual_bar(d))
}

/// How far a school's bar stands above its level's ordinary one: a college
/// that picks its students has more who want in than places, and as a rule
/// the money of two centuries behind it.
pub(crate) fn choosy(p: &Program) -> f64 {
    bar_at(p, p.division) - usual_bar(p.division)
}

/// A federal academy: the country pays for it and sets its size by law, so
/// it keeps its level, its students and its football whatever the times.
pub(crate) fn federal(p: &Program) -> bool {
    crate::world::program::SMALL_ACADEMIES.contains(&p.real_name.as_str())
}

/// Leagues that take nobody new and that nobody leaves: the Ivy League (its
/// eight since 1956), the NESCAC, Wisconsin's state universities' WIAC and
/// California's junior college leagues, which the state deals out.
pub(crate) fn closed_league(name: &str) -> bool {
    matches!(name, "Ivy" | "NESCAC" | "WIAC") || name.starts_with("NCFC") || name.starts_with("SCFA")
}

/// What the summer reads of every program, worked out once.
pub(crate) struct Read {
    at: Vec<(f64, f64)>,
    form: Vec<f64>,
    size: Vec<f64>,
    /// Its name inside its level, 1 the level's best (`Program::prestige_rel`),
    /// against the level's mean.
    name: Vec<f64>,
    pub(crate) black: Vec<bool>,
    /// Its state's own college, not a private one (`stops::public`).
    public: Vec<bool>,
    /// The league each program played in each season since `data::HISTORY_FIRST`
    /// (0: none), to find who has shared one.
    leagues: Vec<Vec<u16>>,
    rivals: BTreeSet<(usize, usize)>,
    /// The first season of its present stay in its league and level.
    since: Vec<i32>,
}

impl Read {
    pub(crate) fn new(w: &World) -> Self {
        let black = |p: &Program| {
            BLACK_LEAGUES.contains(&p.conference.as_str()) || BLACK_COLLEGES.contains(&p.real_name.as_str())
        };
        let mut ids: BTreeMap<String, u16> = BTreeMap::new();
        let mut leagues = Vec::with_capacity(w.programs.len());
        let mut since = Vec::with_capacity(w.programs.len());
        let mut names: BTreeMap<&str, usize> = BTreeMap::new();
        for p in &w.programs {
            names.insert(p.real_name.as_str(), p.id);
            let played: BTreeMap<i32, &str> =
                p.seasons.iter().filter_map(|s| s.conference.as_deref().map(|c| (s.year, c))).collect();
            let mut row = Vec::new();
            let mut from = data::HISTORY_FIRST;
            for y in data::HISTORY_FIRST..w.year {
                let league = match played.get(&y) {
                    Some(c) => Some(c.to_string()),
                    None if y <= data::HISTORY_LAST + 1 => p.real_status(y).map(|s| s.1),
                    None => None,
                };
                if league.as_deref() != Some(p.conference.as_str()) {
                    from = y + 1;
                }
                let id = league.filter(|c| !c.contains("Independent")).map_or(0, |c| {
                    let next = ids.len() as u16 + 1;
                    *ids.entry(c).or_insert(next)
                });
                row.push(id);
            }
            leagues.push(row);
            since.push(from);
        }
        let mut rivals = BTreeSet::new();
        for r in crate::calendar::data::RIVALRIES {
            if let (Some(&a), Some(&b)) = (names.get(r.a), names.get(r.b)) {
                rivals.insert((a.min(b), a.max(b)));
            }
        }
        let mean: Vec<f64> = Division::ALL
            .iter()
            .map(|&d| {
                let at = |p: &&Program| p.division == d && p.plays(w.year);
                let n = w.programs.iter().filter(at).count().max(1) as f64;
                w.programs.iter().filter(at).map(|p| p.prestige_rel).sum::<f64>() / n
            })
            .collect();
        Read {
            name: w.programs.iter().map(|p| p.prestige_rel - mean[p.division as usize]).collect(),
            at: w.programs.iter().map(|p| geo::campus(p.state, &p.city)).collect(),
            form: w.programs.iter().map(form).collect(),
            size: w.programs.iter().map(|p| (p.enrollment.max(200) as f64).same_ln()).collect(),
            black: w.programs.iter().map(black).collect(),
            public: w.programs.iter().map(stops::public).collect(),
            leagues,
            rivals,
            since,
        }
    }

    pub(crate) fn miles(&self, a: usize, b: usize) -> f64 {
        geo::miles_between(self.at[a], self.at[b])
    }

    /// Its last three seasons against who it played (`form`).
    pub(crate) fn form(&self, p: usize) -> f64 {
        self.form[p]
    }

    /// Its students, as a natural log.
    pub(crate) fn size(&self, p: usize) -> f64 {
        self.size[p]
    }

    /// Seasons it has played in its league, this one with it.
    pub(crate) fn stay(&self, p: usize, year: i32) -> i32 {
        year - self.since[p] + 1
    }

    /// Whether two schools know each other: a rivalry, or a league they
    /// have shared.
    pub(crate) fn know(&self, a: usize, b: usize) -> bool {
        self.rivals.contains(&(a.min(b), a.max(b)))
            || self.leagues[a].iter().zip(&self.leagues[b]).any(|(x, y)| x == y && *x != 0)
    }
}

/// How a program has played its last three seasons against who it played,
/// at its own level (0.5 an average season; a program with none reads 0.45,
/// as a new team).
pub fn form(p: &Program) -> f64 {
    let s: Vec<f64> = p.seasons.iter().rev().filter(|s| s.wins + s.losses > 0).take(3).map(season_share).collect();
    if s.is_empty() { 0.45 } else { s.iter().sum::<f64>() / s.len() as f64 }
}

/// How a league fits a school: the read both sides start from.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    /// Mean miles to the members.
    pub miles: f64,
    /// How hard the trips are at this level, 0 to `FAR_MOST`.
    pub far: f64,
    /// Members it has a rivalry with or shared a league with.
    pub ties: u32,
    /// Doublings of size apart from the average member, past the first, as
    /// its level minds them (`other_size`).
    pub size: f64,
    /// Its admissions bar apart from the members' (grade points).
    pub bars: f64,
    /// The share of the members of the other kind, state colleges to a
    /// private one or the reverse, as its level minds it (`other_kind`).
    pub kinds: f64,
    /// Its results against the members' average.
    pub strong: f64,
    /// The members' names against the level's mean, and its own.
    pub rank: f64,
    pub mine: f64,
    /// Whether the league's champion has a place in the playoffs with it in.
    pub bid: bool,
    /// Whether it is of the league's own kind (`kin`).
    pub kin: bool,
    /// What the rest of the school makes of the league (`rest`).
    pub rest: f64,
    /// The share of the members it needs that it lacks with the school in.
    pub thin: f64,
}

/// Off the read at the most for the miles: every team of the school plays
/// every member. A league at `far` 1 costs half its worth.
pub const FAR: f64 = 0.5;
pub const FAR_MOST: f64 = 1.6;
/// On the read for each member it knows, up to three.
pub const TIE: f64 = 0.04;
/// Off the read for each grade point its admissions stand apart (the
/// Centennial and the Landmark against an open-door college).
pub const BARS: f64 = 0.25;
/// On the school's side for a league whose champion has a playoff place.
pub const BID: f64 = 0.12;
/// On the members' side for its results against theirs, a full share apart.
pub const STRONG: f64 = 0.5;
/// On the school's side for its members' names against the level's mean (a
/// league of better names draws bigger crowds and pays more), and on the
/// members' for the school's name against theirs.
pub const RANK: f64 = 0.6;
pub const NAME: f64 = 0.3;
/// On the school's side for a league of its own kind: a Black college in
/// one of the Black colleges' leagues, a team without scholarships in the
/// Pioneer League, a selective college in the Patriot League. Few others
/// are like it.
pub const KIN: f64 = 0.25;
/// Off the read for a league short of members, for all it needs missing:
/// a league of four fills four Saturdays and may be gone in a year.
pub const THIN: f64 = 0.8;
/// On the school's side for what the rest of the school makes of a league,
/// for one spread of it: its basketball and its other teams, its president
/// and its alumni, none of which the game plays.
pub const REST: f64 = 0.15;

/// The miles a league's trips cost nothing at a level, and the miles past
/// them that make the read's `far` 1: an FCS team flies, a Division III
/// team rides a bus and is back in class on Monday.
pub fn reach(d: Division) -> (f64, f64) {
    match d {
        Division::FBS => (600.0, 1200.0),
        Division::FCS => (350.0, 900.0),
        Division::D2 | Division::NAIA => (220.0, 550.0),
        Division::D3 | Division::JUCO => (150.0, 400.0),
    }
}

/// Off the read for each doubling of size past the first, from the real
/// leagues of 2026 (`data/real-world/scripts/league_fit.py`): a doubling
/// keeps schools apart as 50 to 110 miles do, and as 240 in the FCS.
fn other_size(d: Division) -> f64 {
    match d {
        Division::FCS => 0.13,
        Division::D2 => 0.10,
        _ => 0.07,
    }
}

/// Off the read for a league all of the other kind, a private college
/// among state colleges or the reverse: 24 of Division III's 29 leagues are
/// all private but for one school at most, and three all public. From the
/// same fit: it weighs as much as 130 miles in Division III, 70 in Division
/// II and 170 in the FCS; the NAIA's schools, nearly all private, mind it
/// the most.
fn other_kind(d: Division) -> f64 {
    match d {
        Division::FCS => 0.10,
        Division::D2 => 0.06,
        Division::NAIA => 0.20,
        Division::JUCO => 0.0,
        _ => 0.16,
    }
}

impl Fit {
    fn both(&self) -> f64 {
        1.0 - FAR * self.far + TIE * self.ties.min(3) as f64 - self.size - BARS * self.bars - self.kinds
    }

    /// What the league is worth to the school, 1 a league of neighbours
    /// like itself.
    pub fn school(&self) -> f64 {
        self.both()
            + RANK * self.rank
            + if self.bid { BID } else { 0.0 }
            + if self.kin { KIN } else { 0.0 }
            + REST * self.rest
            - THIN * self.thin
    }

    /// How the league's members read the school.
    pub fn members(&self) -> f64 {
        self.both() + STRONG * self.strong + NAME * (self.mine - self.rank)
    }
}

/// How a set of members fits a school at a level in a season; None when
/// nobody else is in it.
pub(crate) fn fit(
    w: &World,
    read: &Read,
    p: usize,
    members: &[usize],
    d: Division,
    name: &str,
    season: i32,
) -> Option<Fit> {
    let m: Vec<usize> = members.iter().copied().filter(|&q| q != p).collect();
    if m.is_empty() {
        return None;
    }
    let n = m.len() as f64;
    let mean = |f: &dyn Fn(usize) -> f64| m.iter().map(|&q| f(q)).sum::<f64>() / n;
    let miles = mean(&|q| read.miles(p, q));
    let (free, span) = reach(d);
    let far = clamp((miles - free) / span, 0.0, FAR_MOST);
    let me = &w.programs[p];
    let ties = m.iter().filter(|&&q| read.know(p, q)).count() as u32;
    let doublings = ((read.size[p] - mean(&|q| read.size[q])).abs() / std::f64::consts::LN_2 - 1.0).max(0.0);
    let bars = (bar_at(me, d) - mean(&|q| bar_at(&w.programs[q], d))).abs();
    let strong = read.form[p] - mean(&|q| read.form[q]);
    let others = mean(&|q| if read.public[q] == read.public[p] { 0.0 } else { 1.0 });
    Some(Fit {
        miles,
        far,
        ties,
        size: other_size(d) * doublings,
        bars,
        kinds: other_kind(d) * others,
        strong,
        rank: mean(&|q| read.name[q]),
        mine: read.name[p],
        bid: has_bid(d, name, m.len() + 1, season),
        kin: kin(w, read, p, name),
        rest: rest(w, p, d, name, season),
        thin: least(d).saturating_sub(m.len() + 1) as f64 / least(d) as f64,
    })
}

/// What the rest of a school makes of a league (0 the usual): its own draw,
/// which holds for eight years, so a school doesn't change its mind every
/// summer. The schools that start a league (no name yet) want it, and the
/// real leagues of 2026 are the ones their schools had picked: until its
/// first new look a school's own is worth at least the usual to it.
fn rest(w: &World, p: usize, d: Division, name: &str, season: i32) -> f64 {
    if name.is_empty() {
        return 1.0;
    }
    let today = data::HISTORY_LAST + 1;
    let era = |y: i32| (y + (p % 8) as i32).div_euclid(8);
    let x = draw_normal(w, 0x2EE0, key(d, name) ^ (p as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15), era(season));
    let picked = era(season) == era(today) && w.programs[p].base.as_ref().is_some_and(|b| b.0 == d && b.1 == name);
    if picked { x.abs() } else { x }
}

/// Whether a league is one of a school's own kind that few others share.
fn kin(w: &World, read: &Read, p: usize, name: &str) -> bool {
    match name {
        "SWAC" | "MEAC" | "CIAA" | "SIAC" => read.black[p],
        "PFL" => no_aid(w, p),
        "Patriot" => selective(&w.programs[p]),
        _ => false,
    }
}

/// A Division I team that gives no athletic scholarships.
fn no_aid(w: &World, p: usize) -> bool {
    let me = &w.programs[p];
    me.division == Division::FCS && crate::world::ncaa::aid(me, w.year) == crate::world::ncaa::Aid::None
}

/// A college of the Patriot League's kind: it picks its students.
fn selective(p: &Program) -> bool {
    bar_at(p, Division::FCS) >= 2.9 || p.division == Division::D3 && choosy(p) >= 0.6
}

/// Whether a league's champion has a place waiting in its level's playoffs.
/// The SWAC's plays the MEAC's in the Celebration Bowl, a junior college
/// league's for the final poll: neither league is short for having none.
pub(crate) fn has_bid(d: Division, name: &str, members: usize, season: i32) -> bool {
    match d {
        Division::JUCO => members >= least(d),
        Division::FCS if matches!(name, "SWAC" | "MEAC") => members >= least(d),
        _ => crate::calendar::rules::automatic_bid(d, name, members, season),
    }
}

/// The members a league needs: under them its champion loses its place in
/// the playoffs (`calendar::rules::automatic_bid`) or, among the junior
/// colleges, there is hardly a league left to win.
pub fn least(d: Division) -> usize {
    match d {
        Division::FBS => 8,
        Division::JUCO => 4,
        _ => 6,
    }
}

/// The most members a league holds (2026: the Big Sky and the CAA 13, the
/// PSAC 15, the Heart 15, the PAC 12, Mississippi's 14).
pub fn most(d: Division) -> usize {
    match d {
        Division::FCS => 13,
        Division::D2 | Division::NAIA => 15,
        Division::D3 => 12,
        _ => 14,
    }
}

/// The members past which a league minds one more: a round robin of ten is
/// a full league season.
pub const FULL: usize = 10;

/// Whether a league's own kind takes in a school: the Black colleges'
/// leagues, Mississippi's, the Pioneer League without scholarships.
pub(crate) fn takes(w: &World, read: &Read, name: &str, d: Division, p: usize) -> bool {
    if closed_league(name) || name.contains("Independent") {
        return false;
    }
    let me = &w.programs[p];
    // California's junior colleges play in the state's own leagues.
    if me.division == Division::JUCO && w.states[me.state].code == "CA" {
        return false;
    }
    match name {
        "SWAC" | "MEAC" | "CIAA" | "SIAC" => read.black[p],
        "Patriot" => selective(me),
        "MACCC" => w.states[me.state].code == "MS",
        // A team that gives no scholarships: one just starting, or one
        // that comes from Division III.
        "PFL" => me.division == Division::D3 || no_aid(w, p) || new_team(me, w.year) && me.division == Division::FCS,
        // No four-year college joins a junior college league.
        _ => d != Division::JUCO || me.division == Division::JUCO,
    }
}

/// A program in its build year or its first two seasons.
fn new_team(p: &Program, year: i32) -> bool {
    !p.plays(year - 3)
}

/// Where a school plays next season: its level and league with the move it
/// has announced.
pub(crate) fn next_home(w: &World, p: usize) -> (Division, &str) {
    let prog = &w.programs[p];
    match w.realign.iter().find(|r| r.0 == p) {
        Some(r) => {
            let d = if w.finance.move_up.contains(&p) {
                Division::FBS
            } else {
                w.lower.next_level(p).unwrap_or(prog.division)
            };
            (d, r.1.as_str())
        }
        None => (prog.division, prog.conference.as_str()),
    }
}

/// Whether a school has announced its next home already, for next season
/// or, a real move, a later one.
pub(crate) fn moving(w: &World, p: usize) -> bool {
    w.realign.iter().any(|r| r.0 == p) || levels::promised(&w.programs[p].real_name, w.year)
}

/// The leagues at a level as they will stand next season, by name: every
/// program that plays then, with the moves already announced.
pub(crate) fn standing(w: &World, d: Division, next: i32) -> Vec<(String, Vec<usize>)> {
    let mut map: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (p, prog) in w.programs.iter().enumerate() {
        if !prog.plays(next) {
            continue;
        }
        let (at, conf) = next_home(w, p);
        if at == d && !conf.contains("Independent") {
            map.entry(conf).or_default().push(p);
        }
    }
    map.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

/// A league's members next season, with the moves already announced.
pub(crate) fn members(w: &World, d: Division, name: &str, next: i32) -> Vec<usize> {
    (0..w.programs.len()).filter(|&p| w.programs[p].plays(next) && next_home(w, p) == (d, name)).collect()
}

/// A stable key for a league's own draws (FNV-1a of its level and name).
pub(crate) fn key(d: Division, name: &str) -> u64 {
    let start = 0xcbf2_9ce4_8422_2325u64 ^ d as u64;
    name.bytes().fold(start, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

/// The summer's round below the FBS, on 1 July with the money year and
/// after the FBS leagues' own (`finance::realign`): from the top level
/// down, so a league that loses a school looks for the next one now. What
/// is announced takes effect next season.
pub(crate) fn summer(w: &mut World, year: i32) {
    students(w, year);
    let read = Read::new(w);
    levels::announced(w, year);
    if year >= 2027 {
        levels::to_fbs(w, year);
    }
    for d in LEVELS {
        levels::climb(w, &read, d, year);
        leagues::round(w, &read, d, year);
    }
    levels::step_down(w, &read, year);
    stops::table(w, &read, year);
}

/// Your own school's next home, on your desk the day it is announced: the
/// league and the level are the school's to pick, not its coach's.
pub(crate) fn tell_you(w: &mut World, p: usize, text: &str, wait: Option<(i32, i32)>) {
    use crate::world::yours::{self, From, Group, Letter, News, Weight};
    if !at_yours(w, p) {
        return;
    }
    let (d, conf) = next_home(w, p);
    let was = w.programs[p].division;
    let line = match (d == was, conf.contains("Independent")) {
        (true, true) => "Your school will play as an independent next season".to_string(),
        (true, false) => format!("Your school joins the {} next season", w.conference_name(conf)),
        (false, _) => format!(
            "Your school {} to {} next season",
            crate::world::program::level_word(was, d),
            crate::world::program::division_era_name(d, w.year + 1)
        ),
    };
    let mut body = vec![text.to_string()];
    if let Some((_, last)) = wait {
        body.push(format!("Until {} we play without a postseason, so nobody here will ask you for one.", last + 1));
    }
    body.push("Next season's schedule comes out in February with the new league in it.".to_string());
    let key = format!("job:move:{}", w.year);
    let news = News::new(w, key, Group::Job, line).note(text).about(2, p as u32).weight(Weight::Stop).letter(Letter {
        from: From::Boss,
        subject: String::new(),
        body,
    });
    yours::tell(w, news);
    // Goals in a postseason that is now closed come off his list.
    crate::world::folk::boss::hold_to_ban(w);
}

/// Whether you coach at this college today, in any job.
pub(crate) fn at_yours(w: &World, p: usize) -> bool {
    matches!(crate::world::folk::Team::seat(w), Some(crate::world::folk::Team::College(j)) if j == p)
}

/// The day your own school says football is over: the reasons, and what
/// becomes of everyone. Your deal and your staff's end with the football
/// year (`program::apply_history`), so you have the winter to find a job.
pub(crate) fn tell_you_stop(w: &mut World, p: usize, stop: Option<&stops::Stop>) {
    use crate::world::yours::{self, From, Group, Letter, News, Weight};
    let closes = stop.is_some_and(|s| s.closes);
    if !at_yours(w, p) {
        tell_you_post(w, p, closes);
        return;
    }
    let line = if closes { "Your school closes after this school year" } else { "Your school drops football" };
    let why = stop.map(|s| crate::text::list(&s.why)).filter(|x| !x.is_empty());
    let mut body = vec![match (closes, why) {
        (true, Some(why)) => format!("The board has voted to close the school after this school year: {why}."),
        (true, None) => "The board has voted to close the school after this school year.".to_string(),
        (false, Some(why)) => format!("The board has voted to end football: {why}. This season was the last."),
        (false, None) => "The board has voted to end football. This season was the last.".to_string(),
    }];
    body.push("Every player with seasons left can transfer now and play at once, and the class you had coming is free to sign elsewhere.".to_string());
    body.push("You and your staff are paid through the winter. Your jobs end when the next football year begins in February, so look for one now.".to_string());
    let news = News::new(w, format!("job:stop:{}", w.year), Group::Job, line)
        .note(body[0].clone())
        .about(2, p as u32)
        .weight(Weight::Stop)
        .letter(Letter { from: From::Boss, subject: String::new(), body });
    yours::tell(w, news);
}

/// The same word when you hold an analyst's post there between jobs: it ends
/// with the football year too.
fn tell_you_post(w: &mut World, p: usize, closes: bool) {
    use crate::world::coach::Employer;
    use crate::world::front_office::market;
    let post = market::me(w).and_then(|c| w.coaches[c].junior_now());
    if post.is_none_or(|j| j.employer != Employer::College(p)) {
        return;
    }
    let what = if closes { "closes after this school year" } else { "drops football" };
    let text = format!("{} {what}. Your analyst post there ends in February.", w.program_name(p));
    market::tell(w, &text);
}

/// A game you had under contract is off: the other school dropped football.
pub(crate) fn tell_you_off(w: &mut World, p: usize, years: &[i32]) {
    use crate::world::yours::{self, From, Group, Letter, News, Weight};
    let Some(first) = years.first() else { return };
    let name = w.program_name(p).to_string();
    let when = crate::text::list(&years.iter().map(i32::to_string).collect::<Vec<_>>());
    let line = format!("Your {first} game with {name} is off");
    let body = vec![format!(
        "{name} drops football, so our contract with them for {when} is void. The office fills the date with the rest of that schedule."
    )];
    let news = News::new(w, format!("off:{p}:{first}"), Group::Results, line)
        .note(body[0].clone())
        .weight(Weight::Letter)
        .letter(Letter { from: From::Boss, subject: String::new(), body });
    yours::tell(w, news);
}

/// The summer your own school's board asks what football costs it: your
/// boss says so and why, a season before the answer.
pub(crate) fn tell_you_asked(w: &mut World, p: usize, why: &[String]) {
    use crate::world::yours::{self, From, Group, Letter, News, Weight};
    let body = vec![
        format!("The board has asked what football costs the school. What worries it: {}.", crate::text::list(why)),
        "It answers when the season is over. Most schools in our place play on, and a winning season is the best case we can make.".to_string(),
    ];
    let news = News::new(w, format!("job:board:{}", w.year), Group::Job, "The board has football on its table")
        .note(body[0].clone())
        .about(2, p as u32)
        .weight(Weight::Letter)
        .letter(Letter { from: From::Boss, subject: String::new(), body });
    yours::tell(w, news);
}

/// The answer you wanted: the board keeps football, with what still worries
/// it.
pub(crate) fn tell_you_kept(w: &mut World, p: usize, why: &[String]) {
    use crate::world::yours::{self, From, Group, Letter, News, Weight};
    let mut body = vec!["The board met after the season and voted to keep football.".to_string()];
    if !why.is_empty() {
        body.push(format!(
            "What worried it hasn't gone away: {}. Another summer can bring the question back.",
            crate::text::list(why)
        ));
    }
    let news = News::new(w, format!("job:kept:{}", w.year), Group::Job, "The board keeps football")
        .note(body[0].clone())
        .about(2, p as u32)
        .weight(Weight::Letter)
        .letter(Letter { from: From::Boss, subject: String::new(), body });
    yours::tell(w, news);
}

/// How far a college's students move in a year past its state's own young
/// people: the end of the boom in births (the number of high school
/// graduates falls 13% from 2025 to 2041; WICHE, "Knocking at the College
/// Door", 2024), the pull of a big school over a small one for each
/// doubling, and its own luck.
pub const CLIFF: f64 = 0.006;
pub const BIG_PULL: f64 = 0.004;
pub const OWN_LUCK: f64 = 0.025;

/// A year's change in the students of every college below the FBS but the
/// federal academies: its state's young people, the end of the boom in
/// births, the pull of bigger schools and its own luck. A small college
/// whose numbers fall for years is the one that closes (`stops`).
fn students(w: &mut World, year: i32) {
    if w.lower.students.is_empty() {
        w.lower.students = w.programs.iter().map(|p| p.enrollment).collect();
        w.lower.since = year;
    }
    for p in 0..w.programs.len() {
        let prog = &w.programs[p];
        if prog.division == Division::FBS || prog.enrollment == 0 || federal(prog) {
            continue;
        }
        let young = crate::world::new_teams::school::young_change(prog.state);
        let doublings = clamp((prog.enrollment as f64 / 2500.0).same_log2(), -3.0, 3.0);
        let own = OWN_LUCK * draw_normal(w, 0x57DE, p as u64, year);
        let step = young - CLIFF + BIG_PULL * doublings + own;
        let now = (prog.enrollment as f64 * step.same_exp()).clamp(120.0, 80_000.0);
        w.programs[p].enrollment = now.round() as u32;
    }
}
