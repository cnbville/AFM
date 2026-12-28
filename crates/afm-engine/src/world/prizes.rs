//! Coaches' awards in college and high school, and the player awards below
//! the FBS and in high school (final college pass, pieces 52 and 68).
//!
//! Before, only the NFL named a coach of the year and only the FBS had
//! trophies: the college code reads FBS men alone, and nothing kept a
//! coach's award outside the NFL's book.
//!
//! **Coaches.** A vote reads what voters see: how much a team won, how far
//! it rose on last season and where it is ranked, for the man who led the
//! season (`led`). The sizes are a conditional logit on the real winners:
//! 207 league coaches of the year 2003-2025, the AP's and the AFCA's of
//! 2003-2025 (`data/real-world/coach_awards.json`,
//! `scripts/coach_awards.py`). Real votes aren't won by the best case every
//! time (the top case wins 57% of the league votes), so each vote keeps
//! the logit's own luck.
//!
//! **Players.** A trophy open to every position reads a season as the
//! Heisman and the MVP do (`award_vote`): points over a typical starter's,
//! the team's ranking and its losses. All of it is the season played.
//!
//! An award lifts a coach's standing and his name
//! (`Coach::award_reputation`), so job searches read it. Voters, dates and
//! first years are the real ones; every size here is proposed, not
//! confirmed.

use crate::same::Same;
use std::collections::{BTreeMap, HashMap, HashSet};

use super::award_vote::{HEISMAN_LOSS, HEISMAN_POINT, HEISMAN_RANK, Read, Season, rank_share, read_seasons};
use super::coach::Employer;
use super::college::CollegeSeason;
use super::data::Division;
use super::season::{TeamResult, key_uniform};
use super::{PlayingTime, Stage, World, led};
use crate::calendar::{Date, Event, Kind, Level, Loudness, Weekday, YearDates};
use crate::game::stats::StatLine;
use crate::positions::Position;

/// One award of this file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Prize {
    /// A league's coach of the year, voted by its coaches.
    LeagueCoach,
    LeagueOffense,
    LeagueDefense,
    /// The AP's, by the voters of its Top 25 (FBS).
    ApCoach,
    /// The American Football Coaches Association's, by its members, one a
    /// division.
    AfcaCoach,
    /// The FCS's, by a national media panel.
    EddieRobinson,
    /// The junior colleges'.
    JucoCoach,
    /// The best assistant in the FBS, by a committee.
    Broyles,
    /// The AFCA's for an assistant, one a division: service and character
    /// before results.
    AfcaAssistant,
    WalterPayton,
    BuckBuchanan,
    JerryRice,
    HarlonHill,
    GeneUpshaw,
    Gagliardi,
    CliffHarris,
    NaiaPlayer,
    JucoOffense,
    JucoDefense,
    /// A state's coach of the year in one classification.
    StateCoach,
    /// Gatorade's player of the year in one state.
    StatePlayer,
    HsCoach,
    HsPlayer,
}

impl Prize {
    /// Its name in a season (two changed hands).
    pub fn name(self, year: i32) -> &'static str {
        match self {
            Prize::LeagueCoach | Prize::StateCoach => "Coach of the Year",
            Prize::LeagueOffense => "Offensive Player of the Year",
            Prize::LeagueDefense => "Defensive Player of the Year",
            Prize::ApCoach => "AP Coach of the Year",
            Prize::AfcaCoach => "AFCA Coach of the Year",
            Prize::EddieRobinson => "Eddie Robinson Award",
            Prize::JucoCoach if year < 2002 => "NJCAA Coach of the Year",
            Prize::JucoCoach => "ACCFCA Coach of the Year",
            Prize::Broyles => "Broyles Award",
            Prize::AfcaAssistant => "AFCA Assistant Coach of the Year",
            Prize::WalterPayton => "Walter Payton Award",
            Prize::BuckBuchanan => "Buck Buchanan Award",
            Prize::JerryRice => "Jerry Rice Award",
            Prize::HarlonHill => "Harlon Hill Trophy",
            Prize::GeneUpshaw => "Gene Upshaw Award",
            Prize::Gagliardi => "Gagliardi Trophy",
            Prize::CliffHarris => "Cliff Harris Award",
            Prize::NaiaPlayer => "NAIA Player of the Year",
            Prize::JucoOffense => "NJCAA Offensive Player of the Year",
            Prize::JucoDefense => "NJCAA Defensive Player of the Year",
            Prize::StatePlayer => "Gatorade State Player of the Year",
            Prize::HsPlayer => "Gatorade National Player of the Year",
            Prize::HsCoach if year < 2007 => "USA Today National Coach of the Year",
            Prize::HsCoach => "MaxPreps National Coach of the Year",
        }
    }

    /// Whether a coach wins it.
    pub fn coach(self) -> bool {
        use Prize::*;
        matches!(
            self,
            LeagueCoach
                | ApCoach
                | AfcaCoach
                | EddieRobinson
                | JucoCoach
                | Broyles
                | AfcaAssistant
                | StateCoach
                | HsCoach
        )
    }

    /// The whole country's, not a league's or a state's.
    pub fn national(self) -> bool {
        use Prize::*;
        !matches!(self, LeagueCoach | LeagueOffense | LeagueDefense | StateCoach | StatePlayer)
    }

    /// Whether it goes in the college honors book (`records::Honors`)
    /// beside the FBS trophies: the four-year schools' national trophies.
    fn in_honors(self) -> bool {
        TROPHIES.iter().any(|t| t.prize == self && !t.divisions.contains(&Division::JUCO))
    }

    /// What it does for a coach's standing and name, in the points a title
    /// is counted in (`Coach::title_reputation`: a league title 3, a
    /// national one 5). The results behind it already count, so an award
    /// adds the vote alone.
    fn worth(self) -> f64 {
        match self {
            Prize::LeagueCoach | Prize::StateCoach => 1.0,
            Prize::AfcaAssistant => 0.75,
            Prize::AfcaCoach | Prize::JucoCoach | Prize::EddieRobinson => 1.5,
            Prize::ApCoach | Prize::HsCoach | Prize::Broyles => 2.0,
            _ => 0.0,
        }
    }
}

/// The trophies of the four-year schools below the FBS, by the names the
/// honors book keeps, and how a career counts one beside an FBS award: an
/// FCS trophy half, the others a quarter (as their All-America teams).
pub fn trophy_share(award: &str) -> f64 {
    match TROPHIES.iter().find(|t| t.prize.name(2026) == award) {
        Some(t) if t.divisions.contains(&Division::FCS) => 0.5,
        Some(_) => 0.25,
        None => 1.0,
    }
}

/// The day this season's trophy came out, for one of this file's names.
pub(crate) fn trophy_day(y: &YearDates, award: &str) -> Option<Date> {
    TROPHIES.iter().find(|t| t.prize.name(2026) == award).map(|t| trophy_days(y, t.prize).1)
}

/// Who won it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Who {
    /// By his index in the world's coaches.
    Coach(u32),
    /// By his player id.
    Player(u32),
}

/// One award given.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Won {
    pub year: i16,
    pub day: Date,
    pub prize: Prize,
    pub who: Who,
    pub name: String,
    /// The team he won it with.
    pub at: Employer,
    /// A college's division that season, or a high school's classification
    /// in its state.
    pub class: u8,
}

/// A vote that is in, its winner still to be named.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Ballot {
    won: Won,
    why: String,
}

/// Every award of this file ever given, oldest first, and the votes whose
/// winners come out later. The four-year schools' trophies are in the
/// honors book instead (`records::Honors::awards`).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct PrizeBook {
    pub won: Vec<Won>,
    #[serde(default)]
    open: Vec<Ballot>,
}

/// A coach's awards, newest first.
pub fn of_coach(w: &World, c: usize) -> impl Iterator<Item = &Won> {
    w.prizes.won.iter().rev().filter(move |x| x.who == Who::Coach(c as u32))
}

/// A player's awards in this book, newest first.
pub fn of_player(w: &World, id: u32) -> impl Iterator<Item = &Won> {
    w.prizes.won.iter().rev().filter(move |x| x.who == Who::Player(id))
}

/// An award in words: "SEC Coach of the Year", "AFCA Coach of the Year
/// (Division II)", "Texas 6A Coach of the Year".
pub fn words(w: &World, x: &Won) -> String {
    let name = x.prize.name(x.year as i32);
    match (x.prize, x.at) {
        (Prize::LeagueCoach | Prize::LeagueOffense | Prize::LeagueDefense, Employer::College(p)) => {
            let league = super::honor_teams::league_of(w, p, x.year as i32).unwrap_or("Conference");
            format!("{league} {name}")
        }
        (Prize::AfcaCoach | Prize::AfcaAssistant, _) => {
            format!("{name} ({})", Division::ALL.get(x.class as usize).map_or("", |d| division_name(*d)))
        }
        (Prize::StateCoach, Employer::HighSchool(h)) => {
            format!("{} {} {name}", state(w, w.high_schools[h].state), class_name(w, h, x.class as u32))
        }
        (Prize::StatePlayer, Employer::HighSchool(h)) => {
            format!("Gatorade {} Player of the Year", state(w, w.high_schools[h].state))
        }
        _ => name.to_string(),
    }
}

fn division_name(d: Division) -> &'static str {
    match d {
        Division::D2 => "Division II",
        Division::D3 => "Division III",
        _ => d.name(),
    }
}

fn state(w: &World, s: usize) -> &'static str {
    super::folk::facts::state_name(&w.states[s].code)
}

fn class_name(w: &World, h: usize, class: u32) -> String {
    super::hs_playoffs::format(&w.states[w.high_schools[h].state].code)
        .class_label(class)
        .map_or_else(|| format!("Class {}", class + 1), str::to_string)
}

// --- The coaches' votes ----------------------------------------------------

/// What a vote makes of a season: the share of games won (in league games
/// for a league's own award), what the team gained on last season's share,
/// its place in the rankings (first 1, unranked 0) and a state title.
#[derive(Clone, Copy)]
struct Ballots {
    share: f64,
    rise: f64,
    rank: f64,
    title: f64,
}

/// The leagues' own (207 real winners, one of them with a losing record; the
/// best case won 57% of the votes).
const LEAGUE: Ballots = Ballots { share: 8.1, rise: 5.4, rank: 0.0, title: 0.0 };
/// The AP's (22 real winners; the top case won 64%).
const AP: Ballots = Ballots { share: 9.8, rise: 10.0, rank: 5.8, title: 0.0 };
/// The AFCA's in the FBS (22 real winners, 55%).
const AFCA: Ballots = Ballots { share: 10.0, rise: 6.1, rank: 3.3, title: 0.0 };
/// Every national vote below the FBS. The FCS's 39 real winners (the Eddie
/// Robinson Award and the AFCA's) read wins at 11 to 12 and a rise at 2.4
/// to 3.4 with no ranking beside them; the ranking takes its part of the
/// wins as it does in the FBS.
const LOWER: Ballots = Ballots { share: 9.0, rise: 2.4, rank: 3.0, title: 0.0 };
/// High school votes: the FCS's sizes, whose voters see a playoff too (a
/// title won added 1.2 to 1.7 there).
const SCHOOL: Ballots = Ballots { share: 11.0, rise: 2.4, rank: 0.0, title: 1.4 };

/// A share the Broyles committee gives a unit near the top of its division:
/// a tenth as many units ahead of it adds this much times 2.3. Its winners
/// come from the best teams (all 23 since 2003 had ten wins or more, 17 were
/// in the top five before the bowls).
const BROYLES_UNIT: f64 = 0.7;

/// Years before a Broyles winner can win again.
const BROYLES_AGAIN: i32 = 5;

/// The fewest teams a league or a classification needs for a vote.
const FIELD_MIN: usize = 4;

/// One coach's season as the voters see it.
#[derive(Clone, Copy, Debug)]
struct Case {
    coach: usize,
    team: usize,
    share: f64,
    rise: f64,
    rank: f64,
    title: bool,
    wins: u32,
    losses: u32,
    before: Option<(u32, u32)>,
}

impl Case {
    fn vote(&self, b: Ballots) -> f64 {
        b.share * self.share + b.rise * self.rise + b.rank * self.rank + if self.title { b.title } else { 0.0 }
    }
    fn why(&self) -> String {
        match self.before {
            Some((w, l)) => format!("{}-{} after {w}-{l} last season", self.wins, self.losses),
            None => format!("{}-{}", self.wins, self.losses),
        }
    }
}

/// The voters' own luck on one case, the logit's: Gumbel, keyed to the
/// vote and the team.
fn luck(w: &World, prize: Prize, field: u64, team: usize) -> f64 {
    let key = w.options.seed as u64 ^ 0xC0AC_4000 ^ (w.year as u64) << 32 ^ (prize as u64) << 48 ^ field << 20;
    let u = key_uniform(key, team as u64).clamp(1e-9, 1.0 - 1e-9);
    -(-u.same_ln()).same_ln()
}

/// The winner of a vote.
fn elect(w: &World, prize: Prize, field: u64, cases: &[Case], b: Ballots) -> Option<Case> {
    let score = |c: &Case| c.vote(b) + luck(w, prize, field, c.team);
    cases.iter().copied().max_by(|x, y| score(x).same_cmp(&score(y)).then(y.team.cmp(&x.team)))
}

/// The man a season belongs to. Once its row is booked that is the row's:
/// the national votes come after December's hires, and the man hired since
/// coached none of its games.
fn led_by(w: &World, e: Employer, t: &TeamResult) -> Option<usize> {
    let year = w.year;
    let booked = match e {
        Employer::College(p) => w.programs[p].seasons.iter().rev().find(|s| s.year == year).and_then(|s| s.coach),
        Employer::HighSchool(h) => {
            w.high_schools[h].seasons.iter().rev().find(|s| s.year == year).and_then(|s| s.coach)
        }
        _ => None,
    };
    booked.or_else(|| led::season_coach(w, e, year, t.into()))
}

/// A season's case for the man who led it: a coach fired in November keeps
/// the games he led, and another man's games count for neither.
fn case(w: &World, e: Employer, team: usize, t: &TeamResult, before: Option<(u32, u32)>, league: bool) -> Option<Case> {
    if t.games() < 5 {
        return None;
    }
    let year = w.year;
    let coach = led_by(w, e, t)?;
    let all = t.win_pct() - led::others_share(w, e, year, coach, t.games() as f64);
    let games = t.conf_wins + t.conf_losses;
    let share = if league && games > 0 { t.conf_wins as f64 / games as f64 } else { all };
    let last = before.filter(|b| b.0 + b.1 > 4).map(|b| b.0 as f64 / (b.0 + b.1) as f64);
    Some(Case {
        coach,
        team,
        share,
        rise: last.map_or(0.0, |l| (all - l).max(0.0)),
        rank: 0.0,
        title: t.state_title,
        wins: t.wins,
        losses: t.losses,
        before: before.filter(|_| last.is_some()),
    })
}

/// The cases of a group of programs. `rank` is their place in the voters'
/// ranking.
fn programs(w: &World, members: &[usize], rank: &HashMap<usize, usize>, league: bool) -> Vec<Case> {
    let Some(cs) = w.college.as_ref() else { return Vec::new() };
    members
        .iter()
        .filter_map(|&p| {
            let before = w.programs[p].seasons.iter().rev().find(|s| s.year == cs.year - 1).map(|s| (s.wins, s.losses));
            let c = case(w, Employer::College(p), p, &cs.results[p], before, league)?;
            Some(Case { rank: rank_share(rank.get(&p).copied()), ..c })
        })
        .collect()
}

/// The voters' ranking of a division: the AP's poll in the FBS, the
/// division's own top 25 below it.
fn ranks(w: &World, d: Division) -> HashMap<usize, usize> {
    if d == Division::FBS {
        return super::college::ap_ranks(w);
    }
    super::college::ranking(w, d).into_iter().take(25).enumerate().map(|(k, x)| (x.0, k + 1)).collect()
}

fn members(w: &World, d: Division) -> Vec<usize> {
    w.programs.iter().filter(|p| p.division == d).map(|p| p.id).collect()
}

/// The coordinators the Broyles committee reads: the men whose units the
/// season's numbers named (`records::unit_buzz`, booked before December's
/// moves) and every other coordinator in his job, with how his unit ranked.
fn coordinators(w: &World) -> Vec<(usize, usize, f64)> {
    let year = w.year;
    let mut unit: BTreeMap<usize, (usize, f64)> = BTreeMap::new();
    for b in w.stats.buzz.iter().rev().take_while(|b| b.year == year) {
        let led = w.programs[b.program].seasons.iter().rev().find(|s| s.year == year).and_then(|s| s.coach);
        if w.programs[b.program].division == Division::FBS && led.or(w.programs[b.program].head_coach) != Some(b.coach)
        {
            let e = unit.entry(b.coach).or_insert((b.program, b.pct));
            e.1 = e.1.max(b.pct);
        }
    }
    for p in w.programs.iter().filter(|p| p.division == Division::FBS) {
        for c in [p.oc, p.dc].into_iter().flatten() {
            if w.coaches[c].job.is_some_and(|j| j.first_season() <= year) {
                unit.entry(c).or_insert((p.id, 0.5));
            }
        }
    }
    unit.into_iter().map(|(c, (p, pct))| (c, p, pct)).collect()
}

/// The Broyles Award's vote, best first.
fn broyles(w: &World) -> Vec<Case> {
    let Some(cs) = w.college.as_ref() else { return Vec::new() };
    let year = w.year;
    let won: HashSet<u32> = w
        .prizes
        .won
        .iter()
        .filter(|x| x.prize == Prize::Broyles && year - x.year as i32 <= BROYLES_AGAIN)
        .filter_map(|x| if let Who::Coach(c) = x.who { Some(c) } else { None })
        .collect();
    let rank = ranks(w, Division::FBS);
    let mut field: Vec<(f64, Case)> = coordinators(w)
        .into_iter()
        .filter(|x| !won.contains(&(x.0 as u32)) && cs.results[x.1].games() >= 5)
        .map(|(coach, team, pct)| {
            let t = &cs.results[team];
            let c = Case {
                coach,
                team,
                share: t.win_pct(),
                rise: 0.0,
                rank: rank_share(rank.get(&team).copied()),
                title: false,
                wins: t.wins,
                losses: t.losses,
                before: None,
            };
            let unit = -BROYLES_UNIT * (1.0 - pct).max(0.004).same_ln();
            (c.vote(AP) + unit + luck(w, Prize::Broyles, 0, coach), c)
        })
        .collect();
    field.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.coach.cmp(&b.1.coach)));
    // A school puts up one of its assistants.
    let mut schools = HashSet::new();
    field.into_iter().map(|x| x.1).filter(|c| schools.insert(c.team)).collect()
}

/// The AFCA's assistant of a division: service to one program, character
/// and the season. Its real winners come from ordinary teams too (8 of the
/// FBS's 23 since 2003 had seven wins or fewer).
fn assistant(w: &World, d: Division) -> Option<Case> {
    let cs = w.college.as_ref()?;
    let year = w.year;
    let mut best: Option<(f64, Case)> = None;
    for p in w.programs.iter().filter(|p| p.division == d) {
        let t = &cs.results[p.id];
        if t.games() < 5 {
            continue;
        }
        let staff: std::collections::BTreeSet<usize> =
            [p.oc, p.dc].into_iter().chain(p.position_coaches.iter().copied()).flatten().collect();
        for c in staff {
            let Some(j) = w.coaches[c].job.filter(|j| j.first_season() <= year) else { continue };
            if p.head_coach == Some(c) {
                continue;
            }
            let served = (year - j.first_season() + 1).clamp(0, 12) as f64;
            let v = 2.0 * t.win_pct() + 0.15 * served + luck(w, Prize::AfcaAssistant, d as u64, c);
            if best.as_ref().is_none_or(|b| v > b.0) {
                let case = Case {
                    coach: c,
                    team: p.id,
                    share: t.win_pct(),
                    rise: 0.0,
                    rank: 0.0,
                    title: false,
                    wins: t.wins,
                    losses: t.losses,
                    before: None,
                };
                best = Some((v, case));
            }
        }
    }
    best.map(|b| b.1)
}

// --- The players' votes ----------------------------------------------------

/// Who a trophy is open to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    Anyone,
    Offense,
    Defense,
    /// Juniors and seniors on either line.
    Linemen,
    Freshmen,
}

struct Trophy {
    prize: Prize,
    divisions: &'static [Division],
    open: Open,
    /// How many finalists are named before the winner; none for an award
    /// that names its winner alone.
    finalists: usize,
    since: i32,
}

const TROPHIES: [Trophy; 10] = {
    use Division::*;
    const fn t(prize: Prize, divisions: &'static [Division], open: Open, finalists: usize, since: i32) -> Trophy {
        Trophy { prize, divisions, open, finalists, since }
    }
    [
        t(Prize::WalterPayton, &[FCS], Open::Offense, 3, 1987),
        t(Prize::BuckBuchanan, &[FCS], Open::Defense, 3, 1995),
        t(Prize::JerryRice, &[FCS], Open::Freshmen, 3, 2011),
        t(Prize::HarlonHill, &[D2], Open::Anyone, 8, 1986),
        t(Prize::GeneUpshaw, &[D2], Open::Linemen, 0, 1998),
        t(Prize::Gagliardi, &[D3], Open::Anyone, 5, 1993),
        t(Prize::CliffHarris, &[D2, D3, NAIA], Open::Defense, 3, 2013),
        t(Prize::NaiaPlayer, &[NAIA], Open::Anyone, 0, 1969),
        t(Prize::JucoOffense, &[JUCO], Open::Offense, 0, 1990),
        t(Prize::JucoDefense, &[JUCO], Open::Defense, 0, 1990),
    ]
};

/// The day a trophy's vote is in (its finalists named) and the day its
/// winner is. 2025: the Payton, Buchanan and Rice in Frisco on January 3,
/// two days before the FCS title game; the Harlon Hill December 19, the
/// Gagliardi December 16 before the Stagg Bowl, the Cliff Harris January 7,
/// the NAIA's December 19, the junior colleges' December 22.
fn trophy_days(y: &YearDates, p: Prize) -> (Date, Date) {
    let second = Date::nth_weekday(y.season, 12, Weekday::Sat, 2);
    let title = y.fcs_rounds.last().copied().unwrap_or(second.add(23));
    match p {
        Prize::WalterPayton | Prize::BuckBuchanan | Prize::JerryRice => (second.add(-4), title.add(-2)),
        Prize::HarlonHill => (second.add(-4), second.add(6)),
        Prize::Gagliardi => (second.add(-4), second.add(3)),
        Prize::CliffHarris => (second.add(6), title.add(2)),
        Prize::GeneUpshaw => (second.add(-6), second.add(-6)),
        Prize::NaiaPlayer => (second.add(6), second.add(6)),
        _ => (second.add(9), second.add(9)),
    }
}

/// The days the coaches' national awards are voted and named. 2024 and
/// 2025: the Eddie Robinson Award the Thursday nine days before the
/// Heisman's Saturday, the Broyles finalists and the AFCA's assistants the
/// Tuesday before it, the AFCA's coaches the Monday after, the AP's the
/// Tuesday after, the junior colleges' that Friday. The Broyles winner came
/// out with the finalists' week through 2024; the 2025 award moved to
/// February 12.
fn coach_days(y: &YearDates, p: Prize) -> (Date, Date) {
    let second = Date::nth_weekday(y.season, 12, Weekday::Sat, 2);
    let day = match p {
        Prize::EddieRobinson => second.add(-9),
        Prize::Broyles if y.season >= 2025 => {
            return (second.add(-4), Date::nth_weekday(y.season + 1, 2, Weekday::Thu, 2));
        }
        Prize::Broyles | Prize::AfcaAssistant => second.add(-4),
        Prize::AfcaCoach => second.add(2),
        Prize::ApCoach => second.add(3),
        _ => second.add(6),
    };
    (day, day)
}

/// One man's season for a trophy.
struct Man {
    id: u32,
    i: usize,
    team: usize,
    pos: Position,
    read: Read,
}

/// A division's season, read together: everyone who played half his team's
/// games or more.
fn seasons(w: &World, cs: &CollegeSeason, d: Division, by_id: &HashMap<u32, usize>) -> Vec<Man> {
    let mut men: Vec<(u32, usize, usize, Season)> = Vec::new();
    if cs.on_engine {
        for (id, b) in cs.book.iter() {
            let (Some(pos), Some(&i)) = (b.pos, by_id.get(&id)) else { continue };
            if w.programs[b.program].division == d && b.games > 0 && b.games * 2 >= cs.results[b.program].games() {
                men.push((id, i, b.program, Season::of(&b.line, pos, 0.0)));
            }
        }
    } else {
        // The stand-in keeps no stat lines: how each starter played in the
        // games it decided.
        for (i, p) in w.people.iter().enumerate() {
            if p.stage == Stage::College
                && p.last_role == Some(PlayingTime::Starter)
                && let (Some(c), Some(v)) = (p.college, p.last_performance.get())
                && w.programs[c].division == d
            {
                men.push((p.player.id, i, c, Season::of(&StatLine::default(), p.player.position, v)));
            }
        }
    }
    men.sort_unstable_by_key(|m| m.0);
    let teams = men.iter().map(|m| m.2).collect::<HashSet<_>>().len();
    let lines: Vec<Season> = men.iter().map(|m| m.3).collect();
    let reads = read_seasons(&lines, teams);
    men.into_iter().zip(reads).map(|((id, i, team, s), read)| Man { id, i, team, pos: s.pos, read }).collect()
}

/// A losing team and a low ranking hold a man back as much as they do for
/// the Heisman, in points of a season.
fn team_points(t: &TeamResult, rank: Option<usize>) -> f64 {
    (HEISMAN_RANK * rank_share(rank) - HEISMAN_LOSS * t.losses as f64) / HEISMAN_POINT
}

/// A former winner's higher bar, as the Heisman's.
const FORMER: f64 = 90.0;

/// A trophy's field, best first.
fn trophy_field(
    w: &World,
    t: &Trophy,
    pools: &BTreeMap<Division, (Vec<Man>, HashMap<usize, usize>)>,
) -> Vec<(u32, usize, usize)> {
    use super::award_vote::{is_defense, is_offense};
    let Some(cs) = w.college.as_ref() else { return Vec::new() };
    let won = format!("Won the {}", t.prize.name(w.year));
    let mut field: Vec<(f64, u32, usize, usize)> = Vec::new();
    for d in t.divisions {
        let Some((men, rank)) = pools.get(d) else { continue };
        for m in men {
            let p = &w.people[m.i];
            let line = matches!(m.pos, Position::OT | Position::IOL | Position::EDGE | Position::DT);
            let read = match t.open {
                Open::Offense if is_offense(m.pos) => m.read.points,
                Open::Defense if is_defense(m.pos) => m.read.points,
                Open::Linemen if line && p.college_seasons >= 2 => m.read.spot,
                Open::Anyone => m.read.worth,
                Open::Freshmen if p.college_seasons == 0 => m.read.worth,
                _ => continue,
            };
            // The linemen's read is in spreads of their own spot.
            let team = team_points(&cs.results[m.team], rank.get(&m.team).copied());
            let team = match t.open {
                Open::Linemen => team / 300.0,
                Open::Defense => team / 2.0,
                _ => team,
            };
            let former = if p.notes.iter().any(|n| n.starts_with(&won)) { FORMER } else { 0.0 };
            field.push((read + team - former, m.id, m.i, m.team));
        }
    }
    field.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    field.into_iter().map(|x| (x.1, x.2, x.3)).collect()
}

// --- The college days -------------------------------------------------------

/// Noon of a day: the votes that are in, the awards that are named.
pub(crate) fn day(w: &mut World, d: Date, y: &YearDates) {
    name_winners(w, d);
    let live = w.college.as_ref().is_some_and(|c| c.started && !c.finished && c.year == w.year);
    if live && w.recording && d.year() == y.season && d.month() >= 11 {
        leagues(w, d, y);
        national_coaches(w, d, y);
        trophies(w, d, y);
    }
    if w.recording && d.year() == y.season && d.month() == 12 {
        school_players(w, d, y);
        school_coach(w, d, y);
    }
}

fn put(w: &World, prize: Prize, day: Date, who: Who, name: String, at: Employer, why: String) -> Ballot {
    let class = match at {
        Employer::College(p) => w.programs[p].division as u8,
        Employer::HighSchool(h) => w.high_schools[h].classification as u8,
        _ => 0,
    };
    Ballot { won: Won { year: w.year as i16, day, prize, who, name, at, class }, why }
}

fn coach_ballot(w: &World, prize: Prize, day: Date, c: &Case, at: Employer) -> Ballot {
    put(w, prize, day, Who::Coach(c.coach as u32), w.coaches[c.coach].name.clone(), at, c.why())
}

/// Each league's coach and players of the year, the day its all-conference
/// teams come out.
fn leagues(w: &mut World, d: Date, y: &YearDates) {
    let mut by_id: Option<HashMap<u32, usize>> = None;
    for division in Division::ALL {
        let mut due: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for p in w.programs.iter().filter(|p| p.division == division && p.conference != "Independent") {
            if d == super::honor_teams::league_day(y, division, &p.conference) {
                due.entry(p.conference.clone()).or_default().push(p.id);
            }
        }
        due.retain(|_, v| v.len() >= FIELD_MIN);
        if due.is_empty() {
            continue;
        }
        let ids = by_id.get_or_insert_with(|| w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect());
        let men = seasons(w, w.college.as_ref().unwrap(), division, ids);
        let none = HashMap::new();
        for (k, (league, teams)) in due.into_iter().enumerate() {
            let field = (division as u64) << 8 | k as u64;
            // A league gone from the map, or one whose schools didn't play
            // enough, votes for nobody.
            let cases = programs(w, &teams, &none, true);
            if cases.len() < FIELD_MIN {
                continue;
            }
            let coach = elect(w, Prize::LeagueCoach, field, &cases, LEAGUE);
            let share: HashMap<usize, f64> = cases.iter().map(|c| (c.team, c.share)).collect();
            // The best season of the league, its team's place counted as a
            // ranking.
            let best = |side: fn(Position) -> bool, weight: f64| {
                let score = |m: &Man| {
                    let place = share.get(&m.team).copied().unwrap_or(0.0);
                    m.read.points + weight * (HEISMAN_RANK + 8.0 * HEISMAN_LOSS) / HEISMAN_POINT * place
                };
                men.iter()
                    .filter(|m| side(m.pos) && teams.contains(&m.team))
                    .max_by(|a, b| score(a).same_cmp(&score(b)).then(b.id.cmp(&a.id)))
                    .map(|m| (m.id, m.i, m.team))
            };
            let off = best(super::award_vote::is_offense, 0.5);
            let def = best(super::award_vote::is_defense, 0.25);
            let mut out: Vec<Ballot> = Vec::new();
            if let Some(c) = &coach {
                out.push(coach_ballot(w, Prize::LeagueCoach, d, c, Employer::College(c.team)));
            }
            for (prize, m) in [(Prize::LeagueOffense, off), (Prize::LeagueDefense, def)] {
                if let Some((id, i, team)) = m {
                    let (name, at) = (w.people[i].name.clone(), Employer::College(team));
                    out.push(put(w, prize, d, Who::Player(id), name, at, String::new()));
                }
            }
            announce_league(w, d, &league, &out);
            for b in out {
                keep(w, b);
            }
        }
    }
}

fn announce_league(w: &mut World, d: Date, league: &str, out: &[Ballot]) {
    let mut items = Vec::new();
    for b in out {
        let school = team_name(w, b.won.at);
        if b.won.prize == Prize::LeagueCoach {
            let text = format!("{} of {school} is the {league}'s Coach of the Year, {}.", b.won.name, b.why);
            let e = Event::new(d, Level::College, Kind::Award, Loudness::Small, text);
            let e = linked(w, e, &b.won);
            w.calendar.post(e);
        } else {
            items.push(b);
        }
    }
    if items.is_empty() {
        return;
    }
    let line: Vec<String> = items
        .iter()
        .map(|b| format!("{} {} ({})", b.won.prize.name(w.year), b.won.name, team_name(w, b.won.at)))
        .collect();
    let text = format!("{league} players of the year: {}.", line.join("; "));
    let mut e = Event::new(d, Level::College, Kind::Award, Loudness::Small, text);
    for b in items {
        e = linked(w, e, &b.won);
    }
    w.calendar.post(e);
}

fn team_name(w: &World, at: Employer) -> String {
    match at {
        Employer::College(p) => w.program_name(p).to_string(),
        Employer::HighSchool(h) => w.school_name(h).to_string(),
        Employer::Nfl(t) => w.nfl[t].name.to_string(),
        Employer::Other(_) => String::new(),
    }
}

fn linked(w: &World, e: Event, x: &Won) -> Event {
    let e = match x.who {
        Who::Coach(c) => e.coach_link(c as usize, &x.name),
        Who::Player(id) => e.person(id, &x.name),
    };
    match x.at {
        Employer::College(p) => e.school_link(p, w.program_name(p)),
        Employer::HighSchool(h) => e.hs_link(h, w.school_name(h)),
        _ => e,
    }
}

/// The national coaches' awards and the assistants'.
fn national_coaches(w: &mut World, d: Date, y: &YearDates) {
    let year = w.year;
    let mut out: Vec<Ballot> = Vec::new();
    let mut vote = |w: &World, prize: Prize, division: Division, b: Ballots| {
        if d == coach_days(y, prize).0 {
            let cases = programs(w, &members(w, division), &ranks(w, division), false);
            if cases.len() >= FIELD_MIN
                && let Some(c) = elect(w, prize, division as u64, &cases, b)
            {
                let at = Employer::College(c.team);
                out.push(coach_ballot(w, prize, coach_days(y, prize).1, &c, at));
            }
        }
    };
    vote(w, Prize::EddieRobinson, Division::FCS, LOWER);
    vote(w, Prize::JucoCoach, Division::JUCO, LOWER);
    vote(w, Prize::ApCoach, Division::FBS, AP);
    vote(w, Prize::AfcaCoach, Division::FBS, AFCA);
    for division in [Division::FCS, Division::D2, Division::D3, Division::NAIA] {
        vote(w, Prize::AfcaCoach, division, LOWER);
    }
    if d == coach_days(y, Prize::Broyles).0 {
        let field = broyles(w);
        if field.len() >= FIELD_MIN {
            let c = &field[0];
            let day = coach_days(y, Prize::Broyles).1;
            let b = coach_ballot(w, Prize::Broyles, day, c, Employer::College(c.team));
            if day > d {
                let mut top: Vec<&Case> = field.iter().take(5).collect();
                top.sort_by(|a, b| w.coaches[a.coach].name.cmp(&w.coaches[b.coach].name).then(a.coach.cmp(&b.coach)));
                let names: Vec<String> =
                    top.iter().map(|c| format!("{} ({})", w.coaches[c.coach].name, w.program_name(c.team))).collect();
                let text = format!("Broyles Award finalists, the top assistant coaches: {}.", names.join(", "));
                let mut e = Event::new(d, Level::College, Kind::Award, Loudness::Small, text);
                for c in &top {
                    e = e.coach_link(c.coach, &w.coaches[c.coach].name).school_link(c.team, w.program_name(c.team));
                }
                w.calendar.post(e);
            }
            out.push(b);
        }
    }
    if year >= 1997 && d == coach_days(y, Prize::AfcaAssistant).0 {
        for division in [Division::FBS, Division::FCS, Division::D2, Division::D3, Division::NAIA] {
            if let Some(c) = assistant(w, division) {
                out.push(coach_ballot(w, Prize::AfcaAssistant, d, &c, Employer::College(c.team)));
            }
        }
    }
    w.prizes.open.extend(out);
    name_winners(w, d);
}

/// The trophies below the FBS: the vote and its finalists on one day, the
/// winner on his.
fn trophies(w: &mut World, d: Date, y: &YearDates) {
    let due: Vec<&Trophy> = TROPHIES.iter().filter(|t| w.year >= t.since && d == trophy_days(y, t.prize).0).collect();
    if due.is_empty() {
        return;
    }
    let by_id: HashMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    let mut pools = BTreeMap::new();
    for t in &due {
        for &division in t.divisions {
            pools
                .entry(division)
                .or_insert_with(|| (seasons(w, w.college.as_ref().unwrap(), division, &by_id), ranks(w, division)));
        }
    }
    let mut out = Vec::new();
    for t in due {
        let field = trophy_field(w, t, &pools);
        let Some(&(id, i, team)) = field.first() else { continue };
        if t.finalists > 0 {
            finalists(w, d, t, &field[..field.len().min(t.finalists)]);
        }
        let day = trophy_days(y, t.prize).1;
        let name = w.people[i].name.clone();
        out.push(put(w, t.prize, day, Who::Player(id), name, Employer::College(team), String::new()));
    }
    w.prizes.open.extend(out);
    name_winners(w, d);
}

fn finalists(w: &mut World, d: Date, t: &Trophy, men: &[(u32, usize, usize)]) {
    let award = t.prize.name(w.year);
    let mut men = men.to_vec();
    men.sort_by(|a, b| w.people[a.1].name.cmp(&w.people[b.1].name).then(a.0.cmp(&b.0)));
    let names: Vec<String> = men.iter().map(|m| format!("{} ({})", w.people[m.1].name, w.program_name(m.2))).collect();
    let text = format!("Position award finalists: {award}: {}.", names.join(", "));
    let mut e = Event::new(d, Level::College, Kind::Award, Loudness::Small, text);
    for &(id, i, team) in &men {
        e = e.person(id, &w.people[i].name).school_link(team, w.program_name(team));
        let age = w.people[i].row_age();
        w.people[i].note(format!("A finalist for the {award} at {age}."));
    }
    w.calendar.post(e);
}

/// The winners whose day has come.
fn name_winners(w: &mut World, d: Date) {
    if !w.prizes.open.iter().any(|b| b.won.day <= d) {
        return;
    }
    let (due, later): (Vec<Ballot>, Vec<Ballot>) =
        std::mem::take(&mut w.prizes.open).into_iter().partition(|b| b.won.day <= d);
    w.prizes.open = later;
    for b in due {
        let x = &b.won;
        let school = team_name(w, x.at);
        let award = x.prize.name(x.year as i32);
        let what = match x.prize {
            Prize::AfcaCoach | Prize::AfcaAssistant => {
                let division = Division::ALL[x.class as usize];
                let the = if matches!(division, Division::D2 | Division::D3) { "" } else { "the " };
                format!("the {award} in {the}{}", division_name(division))
            }
            _ => format!("the {award}"),
        };
        let record =
            if b.why.is_empty() || x.prize == Prize::AfcaAssistant { String::new() } else { format!(", {}", b.why) };
        let text = if award.contains(" of the Year") {
            format!("{} of {school} is {what}{record}.", x.name)
        } else {
            format!("{} of {school} wins {what}{record}.", x.name)
        };
        let level = if matches!(x.at, Employer::HighSchool(_)) { Level::HighSchool } else { Level::College };
        let big = matches!(x.prize, Prize::ApCoach | Prize::Broyles | Prize::HsPlayer)
            || x.class == 0 && x.prize == Prize::AfcaCoach;
        let e = Event::new(d, level, Kind::Award, if big { Loudness::Medium } else { Loudness::Small }, text);
        let e = linked(w, e, x);
        w.calendar.post(e);
        keep(w, b);
    }
}

/// Books an award: a coach's standing and name, or a player's record and
/// story.
fn keep(w: &mut World, b: Ballot) {
    let x = b.won;
    match x.who {
        Who::Coach(c) => {
            let c = c as usize;
            let seen = super::staff::employer_seen(w, x.at);
            let stage = match x.at {
                Employer::College(p) => w.programs[p].prestige_rel,
                Employer::HighSchool(h) => w.high_schools[h].prestige,
                _ => 0.5,
            };
            w.coaches[c].award_reputation(x.prize.worth(), stage, seen);
        }
        Who::Player(id) => {
            let Some(i) = w.people.iter().position(|p| p.player.id == id) else { return };
            let what = words(w, &x);
            let age = w.people[i].row_age();
            let verb = if what.contains(" of the Year") { "Named the" } else { "Won the" };
            w.people[i].note(format!("{verb} {what} at {age}."));
            if x.prize.in_honors() {
                super::records::honor(w, i, x.year as i32, x.prize.name(x.year as i32));
                return;
            }
        }
    }
    w.prizes.won.push(x);
}

// --- High school ------------------------------------------------------------

/// A state's coaches of the year, one a classification, when its finals
/// are over (each association and its coaches' poll names them with the
/// all-state teams).
pub(crate) fn state_coaches(w: &mut World, s: usize, d: Date) {
    let Some(hs) = w.hs_season.as_ref() else { return };
    let mut out: Vec<Ballot> = Vec::new();
    for (class, schools) in hs.classes(s) {
        let cases = school_cases(w, &schools);
        if cases.len() < FIELD_MIN {
            continue;
        }
        let field = (s as u64) << 8 | class as u64;
        if let Some(c) = elect(w, Prize::StateCoach, field, &cases, SCHOOL) {
            out.push(coach_ballot(w, Prize::StateCoach, d, &c, Employer::HighSchool(c.team)));
        }
    }
    if out.is_empty() {
        return;
    }
    let items: Vec<String> = out
        .iter()
        .map(|b| {
            let Employer::HighSchool(h) = b.won.at else { unreachable!() };
            format!("{} {} ({}, {})", class_name(w, h, b.won.class as u32), b.won.name, w.school_name(h), b.why)
        })
        .collect();
    let text = format!("{} coaches of the year: {}.", state(w, s), items.join("; "));
    let mut e = Event::new(d, Level::HighSchool, Kind::Award, Loudness::Small, text);
    for b in &out {
        e = linked(w, e, &b.won);
    }
    w.calendar.post(e);
    for b in out {
        keep(w, b);
    }
}

fn school_cases(w: &World, schools: &[usize]) -> Vec<Case> {
    let Some(hs) = w.hs_season.as_ref() else { return Vec::new() };
    schools
        .iter()
        .filter_map(|&h| {
            let before =
                w.high_schools[h].seasons.iter().rev().find(|s| s.year == w.year - 1).map(|s| (s.wins, s.losses));
            case(w, Employer::HighSchool(h), h, &hs.results[h], before, false)
        })
        .collect()
}

/// The national coach of the year (USA Today's to 2006, MaxPreps' since),
/// two days before Christmas, from the states' own: the season and how
/// strong the team was.
fn school_coach(w: &mut World, d: Date, y: &YearDates) {
    if d != Date::ymd(y.season, 12, 23) {
        return;
    }
    let Some(hs) = w.hs_season.as_ref() else { return };
    let year = w.year;
    let named: Vec<usize> = w
        .prizes
        .won
        .iter()
        .rev()
        .take_while(|x| x.year as i32 == year)
        .filter(|x| x.prize == Prize::StateCoach)
        .filter_map(|x| if let Employer::HighSchool(h) = x.at { Some(h) } else { None })
        .collect();
    if named.len() < FIELD_MIN {
        return;
    }
    // The national rankings: how strong each team is beside the others.
    let mut order = named.clone();
    order.sort_by(|&a, &b| hs.results[b].strength.same_cmp(&hs.results[a].strength).then(a.cmp(&b)));
    let place: HashMap<usize, usize> = order.iter().take(25).enumerate().map(|(k, &h)| (h, k + 1)).collect();
    let cases: Vec<Case> = school_cases(w, &named)
        .into_iter()
        .map(|c| Case { rank: rank_share(place.get(&c.team).copied()), ..c })
        .collect();
    let national = Ballots { rank: LOWER.rank, ..SCHOOL };
    if let Some(c) = elect(w, Prize::HsCoach, 0, &cases, national) {
        let b = coach_ballot(w, Prize::HsCoach, d, &c, Employer::HighSchool(c.team));
        w.prizes.open.push(b);
        name_winners(w, d);
    }
}

/// How much a Gatorade committee gives beside the season, in spreads of a
/// state's starters: a star of his public rating (his scouts and coaches
/// speak for him), his team's share of wins, a point of GPA (the award
/// reads the classroom too).
const GATORADE_STAR: f64 = 0.35;
const GATORADE_WINS: f64 = 1.0;
const GATORADE_GPA: f64 = 0.3;
/// The national award's: its winners are nearly all blue-chip recruits.
const GATORADE_NATION_STAR: f64 = 1.0;

/// Gatorade's players of the year: a state's on the Tuesday of December's
/// first week (December 2, 2025), the nation's from them the week after
/// (December 10).
fn school_players(w: &mut World, d: Date, y: &YearDates) {
    let second = Date::nth_weekday(y.season, 12, Weekday::Sat, 2);
    if d != second.add(-11) && d != second.add(-3) {
        return;
    }
    let Some(hs) = w.hs_season.as_ref() else { return };
    let nation = d == second.add(-3);
    let star = if nation { GATORADE_NATION_STAR } else { GATORADE_STAR };
    let of_state: HashSet<u32> = w
        .prizes
        .won
        .iter()
        .filter(|x| x.year as i32 == w.year && x.prize == Prize::StatePlayer)
        .filter_map(|x| if let Who::Player(id) = x.who { Some(id) } else { None })
        .collect();
    let mut best: Vec<(f64, usize, usize, usize)> = Vec::new();
    for s in 0..w.states.len() {
        let men: Vec<(usize, usize, Season)> = super::hs_year::season_men(w, s)
            .into_iter()
            .filter(|m| m.games as u32 * 2 >= hs.results[m.school].games().max(1))
            .map(|m| (m.i, m.school, Season::of(&m.line, m.pos, m.level)))
            .collect();
        let teams = men.iter().map(|m| m.1).collect::<HashSet<_>>().len();
        if teams < FIELD_MIN {
            continue;
        }
        let lines: Vec<Season> = men.iter().map(|m| m.2).collect();
        let worth: Vec<f64> = read_seasons(&lines, teams).iter().map(|r| r.worth).collect();
        let n = worth.len().max(1) as f64;
        let mean = worth.iter().sum::<f64>() / n;
        let sd = (worth.iter().map(|x| (x - mean).same_powi(2)).sum::<f64>() / n).sqrt().max(1e-6);
        let score = |k: usize| {
            let p = &w.people[men[k].0];
            worth[k] / sd
                + star * p.stars as f64
                + GATORADE_WINS * hs.results[men[k].1].win_pct()
                + GATORADE_GPA * p.bg.gpa
        };
        let top = (0..men.len())
            .filter(|&k| !nation || of_state.contains(&w.people[men[k].0].player.id))
            .map(|k| (score(k), k))
            .max_by(|a, b| a.0.same_cmp(&b.0).then(b.1.cmp(&a.1)));
        if let Some((v, k)) = top {
            best.push((v, s, men[k].0, men[k].1));
        }
    }
    let ballot = |w: &World, prize, &(_, _, i, h): &(f64, usize, usize, usize)| {
        let p = &w.people[i];
        put(w, prize, d, Who::Player(p.player.id), p.name.clone(), Employer::HighSchool(h), String::new())
    };
    if nation {
        if let Some(x) = best.iter().max_by(|a, b| a.0.same_cmp(&b.0).then(b.2.cmp(&a.2))) {
            let b = ballot(w, Prize::HsPlayer, x);
            w.prizes.open.push(b);
            name_winners(w, d);
        }
        return;
    }
    if best.is_empty() {
        return;
    }
    let out: Vec<Ballot> = best.iter().map(|x| ballot(w, Prize::StatePlayer, x)).collect();
    let items: Vec<String> =
        best.iter().map(|x| format!("{}: {} ({})", state(w, x.1), w.people[x.2].name, w.school_name(x.3))).collect();
    let text = format!("Gatorade state players of the year: {}.", items.join("; "));
    let mut e = Event::new(d, Level::HighSchool, Kind::Award, Loudness::Small, text);
    for b in &out {
        e = linked(w, e, &b.won);
    }
    w.calendar.post(e);
    for (b, x) in out.into_iter().zip(&best) {
        // The state's best player is on every all-state team.
        let cal = &mut w.people[x.2].cal;
        cal.all_state = cal.all_state.max(2);
        keep(w, b);
    }
}
