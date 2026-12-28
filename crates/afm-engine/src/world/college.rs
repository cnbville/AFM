//! Section 4: the college season on the calendar (topic 3, A18-A28). Fall
//! camp sets depth charts and the year's development; games are played on
//! their Saturdays on the match engine, in the weather of the day and the
//! place (A34, A37, A38); polls come out on their days (A18); conference
//! title games, selection day (A19, A20), bowls, bowl practices (A21) and
//! the playoff run by each era's format (topic 11); FCS, D2 and JUCO run
//! their own playoffs. Opt-outs (topic 3.2) and the four-game redshirt rule
//! (2018 on) are decided on their days.
//!
//! The polls are voted by their real electorates (`voters.rs`, `polls.rs`):
//! the AP panel, the Coaches Poll panel, the Harris panel (2005-2013), the
//! BCS standings with their computers and the playoff committee; the
//! Heisman by its 870 media voters, former winners and the fan vote. The
//! position awards are still read from stats and film (Claude's pick).

use crate::same::Same;
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};

use rayon::prelude::*;

use super::coach::TitleKind;
use super::data::{DIVISION_COUNT, Division};
use super::news::{Channel, NewsItem, NewsKind};
use super::schedule::{self, Game, GameKind, Played, Site, Tag};
use super::season::{self, COLLEGE_SPREAD, CoachContext, TeamResult, key_normal, key_uniform, win_chance};
use super::{Stage, World, division_level, geo, league_rules};
use crate::calendar::data::{BOWLS, CELEBRATION_BOWL, INDOOR_PROGRAMS, RIVALRIES, et_offset};
use crate::calendar::sky::{self, Sky, Slot};
use crate::calendar::weather::{self, Severe};
use crate::calendar::{CfbPostseason, Date, Event, Kind, Level as CalLevel, Loudness, Moment};
use crate::game::stats::Finish;
use crate::game::{Conditions, GameTeam, Venue, quick_game_in};
use crate::player::PlayingTime;
use crate::rng::clamp;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PollKind {
    CoachesPreseason,
    ApPreseason,
    /// The weekly Coaches Poll, out on Sunday before the AP poll.
    Coaches,
    Ap,
    /// The BCS standings (1998-2013).
    Bcs,
    /// The playoff committee's ranking (2014 on).
    Cfp,
    /// The final poll after the bowls.
    Final,
    /// The Harris Interactive poll, the BCS's human poll from 2005 to 2013.
    Harris,
    /// The Coaches Poll's final ballot after the bowls (made public).
    CoachesFinal,
}

impl PollKind {
    pub fn name(self) -> &'static str {
        match self {
            PollKind::CoachesPreseason => "preseason Coaches Poll",
            PollKind::ApPreseason => "preseason AP poll",
            PollKind::Coaches => "Coaches Poll",
            PollKind::Ap => "AP poll",
            PollKind::Bcs => "BCS standings",
            PollKind::Cfp => "CFP rankings",
            PollKind::Final => "final AP poll",
            PollKind::Harris => "Harris poll",
            PollKind::CoachesFinal => "final Coaches Poll",
        }
    }
}

/// A ranking release: the top 25 FBS teams, best first.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Poll {
    pub date: Date,
    pub kind: PollKind,
    pub top: Vec<usize>,
    /// Each ranked team's points (voters' polls; the BCS average times
    /// 10,000), and first-place votes.
    #[serde(default)]
    pub points: Vec<u32>,
    #[serde(default)]
    pub firsts: Vec<u16>,
}

/// A division's ranking below the FBS on one Sunday: its own coaches' poll
/// and playoff committee in one list, the order its field is picked in
/// (`ranking`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct DivisionPoll {
    pub date: Date,
    pub division: Division,
    /// Its best 25, best first.
    pub top: Vec<usize>,
    /// The playoff field if it were picked that day, its league leaders
    /// holding their leagues' places; on the day of the pick the field
    /// itself (California's own playoffs after the national field).
    pub field: Vec<usize>,
    /// The teams at the field's edge: the last ones in without a league's
    /// place, and the first ones out.
    pub edge: Vec<usize>,
}

/// How many teams on each side of a small division's playoff line are at its
/// edge (proposed, not confirmed; the FBS's `still_contending` reads as many
/// under its own line).
const FIELD_EDGE: usize = 6;

/// A player's season stat line, kept for the award picks.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Line {
    pub program: usize,
    pub games: u32,
    pub pass_yds: f64,
    pub pass_td: u32,
    pub int_thrown: u32,
    pub rush_yds: f64,
    pub rush_td: u32,
    pub rec: u32,
    pub rec_yds: f64,
    pub rec_td: u32,
    pub tackles: u32,
    pub tfl: f64,
    pub sacks: f64,
    pub ints: u32,
    pub fg_made: u32,
    /// Passes broken up.
    pub pbus: u32,
    /// The season's play as film graders see it: the sum of the per-play
    /// grades (the game's PFF-style grade, -2 to +2 a play).
    pub grade_sum: f64,
    /// Field goals tried and made by distance band (under 30, 30-39, 40-49, 50+).
    pub fg_att_band: [u32; 4],
    pub fg_made_band: [u32; 4],
}

/// A single-elimination bracket in standard seeding order.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Bracket {
    pub division: Division,
    /// Teams by bracket slot; None is a bye.
    pub slots: Vec<Option<usize>>,
    /// Each round's dates, games alternating between them.
    pub dates: Vec<Vec<Date>>,
    /// Each round's game names (the bowls hosting playoff games), if any.
    #[serde(deserialize_with = "crate::save::leaked")]
    pub names: Vec<Vec<&'static str>>,
    /// Rounds from this one on are at neutral sites.
    pub neutral_from: usize,
    pub round: usize,
    pub pending: Vec<usize>,
    pub seed: HashMap<usize, usize>,
    pub champion: Option<usize>,
    /// California's community college bracket: it crowns a state champion,
    /// not the division's national one (`cccaa_field`).
    #[serde(default)]
    pub state: bool,
}

/// The standard seed order of a bracket of `n` (a power of two): 1 v n, ...
pub(super) fn seed_order(n: usize) -> Vec<usize> {
    let mut v = vec![1usize];
    while v.len() < n {
        let m = v.len() * 2;
        v = v.iter().flat_map(|&s| [s, m + 1 - s]).collect();
    }
    v
}

impl Bracket {
    fn new(division: Division, seeds: &[usize], dates: Vec<Vec<Date>>, neutral_from: usize) -> Bracket {
        let size = seeds.len().next_power_of_two().max(2);
        let slots = seed_order(size).into_iter().map(|s| seeds.get(s - 1).copied()).collect();
        let seed = seeds.iter().enumerate().map(|(k, &t)| (t, k + 1)).collect();
        Bracket {
            division,
            slots,
            dates,
            names: Vec::new(),
            neutral_from,
            round: 0,
            pending: Vec::new(),
            seed,
            champion: None,
            state: false,
        }
    }

    /// California's community college bracket from its slots (north 1 v 4
    /// and 2 v 3, then the south's): each team seeded in its own region,
    /// every game at the higher seed's field, the north's champion hosting
    /// the state title as the regional brackets' first named.
    fn state(division: Division, slots: &[usize], dates: Vec<Vec<Date>>) -> Bracket {
        let regional = [1, 4, 2, 3];
        let seed = slots.iter().enumerate().map(|(k, &t)| (t, regional[k % 4])).collect();
        let last = dates.len().saturating_sub(1);
        let mut names = vec![Vec::new(); dates.len()];
        if let Some(n) = names.get_mut(last) {
            n.push(STATE_TITLE);
        }
        Bracket {
            division,
            slots: slots.iter().map(|&t| Some(t)).collect(),
            neutral_from: dates.len(),
            dates,
            names,
            round: 0,
            pending: Vec::new(),
            seed,
            champion: None,
            state: true,
        }
    }
}

/// California's community college title game.
const STATE_TITLE: &str = "CCCAA State Championship";

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct CollegeSeason {
    pub year: i32,
    pub games: Vec<Game>,
    pub results: Vec<TeamResult>,
    pub teams: Vec<Option<GameTeam>>,
    pub coaches: Vec<CoachContext>,
    pub banned: Vec<bool>,
    pub on_engine: bool,
    pub started: bool,
    /// Offensive and defensive snaps, and games played (any snap), by player id.
    pub snaps: HashMap<u32, (u32, u32)>,
    /// Games started, by player id: on the field for his side's first snap
    /// with the ball or its first without it, as the tallies count a start
    /// (`tally::games::starters`). His season row's role reads it once the
    /// season is over (`real_role`).
    #[serde(default)]
    pub starts: HashMap<u32, u32>,
    pub lines: HashMap<u32, Line>,
    /// Every player's summed game lines at every division, for the career
    /// stats record (section 3, topic 8).
    pub book: super::idmap::IdMap<super::records::BookLine>,
    /// Players who sit out games from now on, and why.
    #[serde(deserialize_with = "crate::save::leaked")]
    pub out: HashMap<u32, &'static str>,
    pub polls: Vec<Poll>,
    /// The weekly rankings of the divisions below the FBS, from October to
    /// each division's playoff pick (`release_division_polls`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub division_polls: Vec<DivisionPoll>,
    pub brackets: Vec<Bracket>,
    /// National champions by division (FBS, FCS, D2, JUCO).
    pub champions: [Option<usize>; DIVISION_COUNT],
    pub finished: bool,
    /// The morning the season was counted against everyone's eligibility
    /// (`settle_eligibility`): once, on its eligibility day or on the first
    /// morning of a career that starts before it (minor bug 426).
    #[serde(default)]
    pub settled: Option<Date>,
    /// The men of the teams still playing whom that count left without a
    /// season (a redshirt kept, a hardship): their rosters list them as
    /// before it until the team is done (`eligibility::class_now`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sat: Vec<u32>,
    /// Regular-season wins and losses already credited to head coaches.
    pub credited: Vec<(u32, u32)>,
    /// Titles already credited to a head coach who left before the season
    /// ended (the Jan 1 start): the program and the title.
    #[serde(default)]
    pub title_credited: Vec<(usize, TitleKind)>,
    /// Award winners: (award, player id, program).
    #[serde(deserialize_with = "crate::save::leaked")]
    pub awards: Vec<(&'static str, u32, usize)>,
    /// The position awards' finalists, named in rivalry week.
    #[serde(default)]
    pub finalists: Vec<Finalists>,
    /// The All-America and all-conference teams named so far.
    #[serde(default)]
    pub honor_teams: Vec<super::honor_teams::HonorTeams>,
    /// Teams in a bowl or playoff game.
    pub bowl_teams: HashSet<usize>,
    /// The bowls' guests of the last few seasons (`bowls::book`), so none
    /// has the same team three years in a row.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bowl_book: Vec<super::bowls::Visit>,
    /// The bowl places turned down this December, and who plays instead.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub turned_down: Vec<super::bowls::TurnedDown>,
    /// Your men who think of sitting out the bowl and ask to see you first
    /// (`bowl_talk`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bowl_doubts: Vec<super::bowl_talk::Doubt>,
    /// Each rivalry's record so far (A28), by index into `RIVALRIES`,
    /// carried from season to season.
    pub series: Vec<Series>,
    /// The rivalry between two programs (lower id first), and the program
    /// listed first in it.
    pub rivalry_of: HashMap<(usize, usize), (usize, usize)>,
    /// The Commander-in-Chief's Trophy's holder, carried from season to season.
    pub academy_holder: Option<usize>,
    /// Teams that turned down their place in a Group of 6 title game to
    /// protect their playoff place (2027 on, Cain 2026-12-10).
    #[serde(default)]
    pub declined: Vec<usize>,
    /// This season's Heisman vote, top ten (kept with the season).
    #[serde(default)]
    pub heisman_vote: Vec<HeismanRow>,
    /// The Heisman reads of this season's productive players (player id,
    /// production against the season's best of his kind), sorted by id:
    /// next August's hype reads them once the stat lines are let go.
    #[serde(default)]
    pub heisman_reads: Vec<(u32, f32)>,
    /// Every league pair's last meeting before this season (`league_rota`):
    /// with this season's games, what next season's leagues rotate from.
    /// Empty in a file from before the rotation, which starts from the
    /// seasons it holds.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub met: super::league_rota::Meetings,
    /// Each program's division and conference this season (update 2, lane
    /// 6): last season's page reads its own year's leagues after realignment.
    #[serde(default)]
    pub confs: Vec<(Division, String)>,
    /// Each division's own typical men this season (realism audit, the run
    /// lean), by `Division as usize`: worked out from its programs' teams
    /// when the season starts (`division_men`), and handed to the engine
    /// with each team (`GameTeam::league`).
    #[serde(default)]
    pub men: Vec<Option<std::sync::Arc<crate::game::roster_fit::LeagueMen>>>,
}

/// A rivalry's record over the world's history (A28): wins by its first
/// and second listed programs, the first season counted, and the trophy's
/// holder (the last rivalry game's winner).
/// Last year's season once the new one starts (memory): the next year
/// reads only its results (the coaches' and programs' book on signing day),
/// its rivalry series and the academy trophy, so the rosters, stat lines
/// and polls are let go instead of riding through the whole season. The
/// games stay (about a megabyte): last season's schedule page reads them
/// (update 2, lane 6). So does the league pairs' memory (`met`), under one,
/// and the playoff brackets (a few hundred numbers), which the bracket page
/// and each game's name read (`postseason`).
pub(crate) fn keep_for_next_year(c: &mut CollegeSeason) {
    c.teams = Vec::new();
    c.coaches = Vec::new();
    c.banned = Vec::new();
    c.snaps = HashMap::new();
    c.lines = HashMap::new();
    c.book = Default::default();
    c.out = HashMap::new();
    c.polls = Vec::new();
    c.credited = Vec::new();
    c.awards = Vec::new();
    c.finalists = Vec::new();
    c.honor_teams = Vec::new();
    c.bowl_teams = HashSet::new();
    c.rivalry_of = HashMap::new();
    c.men = Vec::new();
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Series {
    pub wins: [u32; 2],
    pub ties: u32,
    pub since: Option<i32>,
    pub holder: Option<usize>,
    /// The real all-time record and trophy holder are loaded (part B 29, 30).
    pub real: bool,
}

/// A new season: its schedule is built at the start of the football year
/// (real schedules are set long before; schedule release is an event).
pub(crate) fn new_season(w: &World) -> CollegeSeason {
    let np = w.programs.len();
    let by_name: HashMap<&str, usize> = w.programs.iter().map(|p| (p.real_name.as_str(), p.id)).collect();
    let rivalry_of = RIVALRIES
        .iter()
        .enumerate()
        .filter_map(|(k, r)| {
            let (a, b) = (*by_name.get(r.a)?, *by_name.get(r.b)?);
            Some(((a.min(b), a.max(b)), (k, a)))
        })
        .collect();
    let mut series =
        w.college_prev.as_ref().map_or_else(|| vec![Series::default(); RIVALRIES.len()], |c| c.series.clone());
    // The real all-time records and trophy holders come in when the history
    // starts being kept (part B 29, 30): through 1995 for a 1996 start,
    // through 1983 for a world that keeps it from 1984. Games in the hidden
    // warm-up years before don't count.
    if w.recording {
        for (k, r) in RIVALRIES.iter().enumerate() {
            let s = &mut series[k];
            if s.real {
                continue;
            }
            let Some(h) = super::data::rivalry_past(r.a, r.b) else { continue };
            let (wins, ties, holder) = if w.year <= 1984 { h.thru_1983 } else { h.thru_1995 };
            let side = |i: usize| by_name.get(if i == 0 { r.a } else { r.b }).copied();
            *s = Series { wins, ties, since: Some(h.first), holder: holder.and_then(side), real: true };
        }
    }
    CollegeSeason {
        year: w.year,
        games: schedule::build(w, w.year, &w.dates),
        results: vec![TeamResult::default(); np],
        teams: Vec::new(),
        coaches: Vec::new(),
        banned: w.programs.iter().map(|p| p.shut_out(w.year)).collect(),
        on_engine: w.options.engine_from.is_none_or(|from| w.year >= from),
        started: false,
        snaps: HashMap::new(),
        starts: HashMap::new(),
        lines: HashMap::new(),
        book: Default::default(),
        out: HashMap::new(),
        division_polls: Vec::new(),
        polls: Vec::new(),
        brackets: Vec::new(),
        champions: [None; DIVISION_COUNT],
        finished: false,
        settled: None,
        sat: Vec::new(),
        credited: vec![(0, 0); np],
        title_credited: Vec::new(),
        awards: Vec::new(),
        finalists: Vec::new(),
        honor_teams: Vec::new(),
        bowl_teams: HashSet::new(),
        bowl_book: super::bowls::book(w),
        turned_down: Vec::new(),
        bowl_doubts: Vec::new(),
        series,
        rivalry_of,
        academy_holder: w.college_prev.as_ref().and_then(|c| c.academy_holder),
        declined: Vec::new(),
        heisman_vote: Vec::new(),
        heisman_reads: Vec::new(),
        met: super::league_rota::meetings(w, w.year),
        confs: w.programs.iter().map(|p| (p.division, p.conference.clone())).collect(),
        men: Vec::new(),
    }
}

/// A team's projected strength before the season: its best players at each
/// starting spot (what preseason polls and media days read).
pub(crate) fn projected_strength(w: &World, prog: usize) -> f64 {
    let p = &w.programs[prog];
    // By position in position order: the sum runs the same way on every
    // run (a hash map's order changed its last bits from run to run).
    let mut by_pos: BTreeMap<crate::positions::Position, Vec<f64>> = BTreeMap::new();
    for &i in &p.roster {
        let q = &w.people[i];
        if q.stage == Stage::College && !q.player.position.is_specialist() {
            by_pos.entry(q.player.position).or_default().push(q.player.overall());
        }
    }
    let (mut sum, mut n) = (0.0, 0.0);
    for (pos, mut v) in by_pos {
        v.sort_by(|a, b| b.same_cmp(a));
        for x in v.into_iter().take(p.installed.places(pos).starters) {
            sum += x;
            n += 1.0;
        }
    }
    if n == 0.0 { 30.0 } else { sum / n }
}

/// Fall camp: staffs set depth charts and the year's development lands
/// (topic 7: one checkpoint a year until training, section 6b, splits it).
pub(crate) fn start(w: &mut World) {
    if w.college.as_ref().is_none_or(|c| c.started) {
        return;
    }
    // A summer exit's interim keeps the games until the hire after the
    // regular season (`staff::summer_exits`).
    for prog in w.programs.iter_mut() {
        if prog.head_coach.is_some() {
            prog.sideline = None;
        }
    }
    let who: Vec<bool> = w.people.iter().map(|p| p.stage == Stage::College).collect();
    season::reconsider_positions(w, &who);
    let mut roles = season::college_roles(w);
    for (i, p) in w.people.iter().enumerate() {
        if p.stage == Stage::PrepSchool {
            roles.push((i, PlayingTime::Rotation));
        }
    }
    super::people::college_camp_mood(w, &roles);
    // Missionaries and servicemen age a year away from the game (A3).
    for (i, p) in w.people.iter().enumerate() {
        if p.stage == Stage::Away {
            roles.push((i, PlayingTime::Unsigned));
        }
        // A U Sports pick back at school for his last year starts there
        // (SK77).
        if p.stage == Stage::CflPool {
            roles.push((i, PlayingTime::Starter));
        }
    }
    season::develop(w, &roles);
    // On a season the engine plays his row counts the games he really
    // misses hurt, game by game, and a major camp injury keeps him out of
    // the games it costs (minor bug 315).
    if w.college.as_ref().is_some_and(|c| c.on_engine) {
        let seat = super::folk::Team::seat(w);
        let mut dates: HashMap<usize, Vec<Date>> = HashMap::new();
        for g in &w.college.as_ref().unwrap().games {
            if g.kind == GameKind::Regular {
                dates.entry(g.home).or_default().push(g.date);
                dates.entry(g.away).or_default().push(g.date);
            }
        }
        for v in dates.values_mut() {
            v.sort_unstable();
        }
        for &(i, _) in &roles {
            let p = &w.people[i];
            let (Some(c), Some(h)) = (p.college, p.player.history.last()) else { continue };
            if p.stage != Stage::College || !h.level.is_college() {
                continue;
            }
            let n = (h.games_missed as usize).max(1);
            let last = dates.get(&c).and_then(|v| v.get(n - 1).or(v.last())).copied();
            season::camp_injury(w, i, last, seat == Some(super::folk::Team::College(c)));
        }
    }
    season::record_lineups(w);
    let results = season::college_results(w);
    // Last season's tape still gets studied, at less weight (topic 7.7); a
    // new coordinator's old tape is at his old school, so his new team's
    // film on that side of the ball mostly starts over (proposed, not
    // confirmed).
    super::trends::record(w);
    for prog in w.programs.iter_mut() {
        prog.film.fade(if prog.hc_changed == w.year { 0.1 } else { 0.3 });
    }
    let on_engine = w.college.as_ref().unwrap().on_engine;
    let teams: Vec<Option<GameTeam>> =
        if on_engine { w.programs.par_iter().map(|p| season::game_team(w, p)).collect() } else { Vec::new() };
    // Each division's own typical men (realism audit, the run lean).
    let men = if on_engine { division_men(w, &teams) } else { Vec::new() };
    let coaches: Vec<CoachContext> = w.programs.iter().map(|p| season::coach_context(w, p)).collect();
    #[cfg(feature = "debug")]
    crate::debug::capture_teams(w.year, &teams, &results.iter().map(|r| r.strength).collect::<Vec<_>>());
    // Academic sits, transfer sits and men cut sit the season out. A man
    // suspended or dismissed sits by the games he owes, wherever they fall
    // (`folk::rules::sitting`, `folk::offfield`). A redshirt
    // stays on the game roster: the staff plays him when he is needed, and
    // the games he plays decide whether he keeps the year (settled January
    // 2 by the era's rule).
    let mut out = HashMap::new();
    for p in w.people.iter() {
        if p.stage != Stage::College {
            continue;
        }
        if p.cal.sitting_transfer {
            out.insert(p.player.id, "sitting out a transfer year");
        } else if p.cal.academic_sit {
            out.insert(p.player.id, "academically ineligible");
        } else if p.cut_here().is_some() {
            out.insert(p.player.id, "cut from the team");
        }
    }
    let c = w.college.as_mut().unwrap();
    c.results = results;
    c.teams = teams;
    c.men = men;
    c.coaches = coaches;
    c.out = out;
    c.started = true;
}

/// Each division's own typical men this season (realism audit, the run
/// lean), by `Division as usize`: the men its programs' teams start at each
/// of the roster lean's slots, averaged over the division
/// (`game::league_men`). D2, NAIA, D3 and the junior colleges play one rule
/// book but are leagues of their own: a D3 staff reads its back's speed
/// about D3's backs. None for a division with no team.
pub(crate) fn division_men(
    w: &World,
    teams: &[Option<GameTeam>],
) -> Vec<Option<std::sync::Arc<crate::game::roster_fit::LeagueMen>>> {
    Division::ALL
        .iter()
        .map(|&d| {
            let list: Vec<&GameTeam> = teams
                .iter()
                .enumerate()
                .filter(|(p, _)| w.programs.get(*p).is_some_and(|x| x.division == d))
                .filter_map(|(_, t)| t.as_ref())
                .collect();
            (!list.is_empty()).then(|| std::sync::Arc::new(crate::game::league_men(&list, division_level(d))))
        })
        .collect()
}

/// A save from before the divisions' typical men (the run lean) works them
/// out from its season's teams the first morning it plays on: the teams
/// are the season's own, so they are the men the season start would have
/// read.
pub(crate) fn ensure_men(w: &mut World) {
    let Some(cs) = w.college.as_ref() else { return };
    if !cs.on_engine || !cs.started || cs.finished || !cs.men.is_empty() || cs.teams.is_empty() {
        return;
    }
    let men = division_men(w, &cs.teams);
    w.college.as_mut().unwrap().men = men;
}

/// The typical men a program's staff reads its men about this season: its
/// division's (the run lean).
pub(crate) fn league_of(
    w: &World,
    cs: &CollegeSeason,
    prog: usize,
) -> Option<std::sync::Arc<crate::game::roster_fit::LeagueMen>> {
    let d = w.programs.get(prog)?.division as usize;
    cs.men.get(d).cloned().flatten()
}

/// Weather for a game: from the climate of the home town (or the neutral
/// site) at local kickoff, or indoors.
fn conditions(w: &World, g: &Game, k: usize) -> (Venue, Played) {
    let home = &w.programs[g.home];
    let (state, indoor) = match g.site {
        Some(s) => (s.state, s.indoor),
        None => (home.state, INDOOR_PROGRAMS.contains(&home.real_name.as_str())),
    };
    let code = w.states[state].code.as_str();
    let local = (g.kickoff.0 as i32 - et_offset(code)).clamp(9, 23) as u32;
    let seed = w.options.seed as u64;
    let city = match g.site {
        Some(s) => s.town,
        None => home.city.as_str(),
    };
    // The town's own climate (U-e), with the state's swing for the day.
    let mut wx = if indoor { weather::indoors() } else { weather::weather_in(seed, state, code, city, g.date, local) };
    // A landfall reaches only the coastal plain (part B 41); the games it
    // reaches moved on an earlier morning (`storms`).
    if wx.severe == Some(Severe::Hurricane) && !weather::hurricane_reaches(code, city) {
        wx.severe = None;
    }
    let along = (key_uniform(seed ^ 0xA10, (g.date.0 as u64) << 16 ^ k as u64) * 2.0 - 1.0).clamp(-1.0, 1.0);
    let altitude = match g.site {
        Some(s) => geo::town_altitude(s.town),
        None => geo::college_altitude(&home.real_name),
    };
    // The crowd (trial 4 topic 3): a big stadium is louder, a night game,
    // a rivalry and a game that matters to the home side louder still.
    // Real home edges are about 2 points at every level, so small crowds
    // still count (proposed, not confirmed).
    let crowd = clamp(
        0.3 + 0.45 * (home.crowd_seats() as f64 / 100_000.0).sqrt()
            + if local >= 18 { 0.08 } else { 0.0 }
            + if g.rivalry.is_some() { 0.05 } else { 0.0 }
            + if g.huge_for[0] { 0.05 } else { 0.0 },
        0.1,
        1.0,
    );
    // The field (update 3, F24): turf indoors, else the home field's own
    // surface; a neutral site keeps its own draw.
    let turf = indoor
        || match g.site {
            Some(s) => {
                let key =
                    s.town.bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01B3));
                super::season::field_turf(seed, key, &super::season::TURF_FBS, w.year, 0.5)
            }
            None => {
                let shares = if home.division == super::data::Division::FBS {
                    &super::season::TURF_FBS
                } else {
                    &super::season::TURF_SMALL_COLLEGE
                };
                super::season::field_turf(seed, g.home as u64, shares, w.year, home.facilities)
            }
        };
    let cond = Conditions {
        temperature: wx.temperature,
        wind: wx.wind,
        wind_along: along,
        rain: wx.rain,
        snow: wx.snow,
        altitude,
        crowd,
        turf,
        ..Conditions::default()
    };
    let neutral = g.site.is_some();
    let teams = [g.home, g.away];
    let wear = teams.map(|t| if t == g.home && !neutral { 0.0 } else { road_wear(w, t, state, g.kickoff.0, altitude) });
    let cold_unused = teams.map(|t| {
        if indoor {
            return 0.0;
        }
        let p = &w.programs[t];
        let usual = if INDOOR_PROGRAMS.contains(&p.real_name.as_str()) {
            72.0
        } else {
            weather::usual_high_in(&w.states[p.state].code, &p.city, g.date)
        };
        clamp((usual - wx.temperature - 15.0) / 25.0, 0.0, 1.0) * clamp((45.0 - wx.temperature) / 15.0, 0.0, 1.0)
    });
    let playoff = matches!(g.kind, GameKind::Playoff(_));
    // When in the game the rain comes and goes, and the lightning.
    let sky = if indoor {
        Sky::default()
    } else {
        let level = division_level(home.division.min(w.programs[g.away].division));
        let (key, hour) = (k as u64, local as f64 + g.kickoff.1 as f64 / 60.0);
        let if_late = if_late(w, g, k);
        let slot = Slot { seed, key, level, state, code, town: Some(city), date: g.date, hour, if_late };
        sky::game_sky(&slot, &wx, along)
    };
    let venue = Venue {
        cond,
        sky,
        neutral,
        wear,
        cold_unused,
        kickoff: local as f32,
        indoor,
        keep: false,
        year: w.year,
        playoff,
        routes: super::grade::on(w),
    };
    let played = Played {
        temperature: wx.temperature,
        wind: wx.wind,
        rain: wx.rain,
        snow: wx.snow,
        indoor,
        delay: sky.delay(),
        moved: g.storm.is_some(),
        ..Played::default()
    };
    (venue, played)
}

/// The trip, in miles, after which a visitor flies home the same night, and
/// the share of those who do rather than stay for the rest of a game lightning
/// stopped (Akron couldn't stay at Nebraska in 2018, Southern Mississippi went
/// home to a final at Kentucky in 2024). Proposed, not confirmed.
const FLIES_HOME: f64 = 300.0;
const CANT_STAY: f64 = 0.5;

/// What becomes of a game lightning keeps from finishing the same night
/// (NCAA 3-3-3 leaves it to the conference, or to both schools). A title or a
/// playoff game plays on whatever the hour; a league game is finished the
/// next day; a visitor from outside the league may have to go home; and
/// nobody comes back to a bowl (the 2018 First Responder Bowl).
fn if_late(w: &World, g: &Game, k: usize) -> sky::Resume {
    match g.kind {
        GameKind::ConferenceTitle | GameKind::Playoff(_) | GameKind::Title => sky::Resume::Tonight,
        GameKind::Bowl(_) | GameKind::Celebration => sky::Resume::Never,
        GameKind::Regular => {
            let at = |t: usize| geo::place(w.programs[t].state, &w.programs[t].city);
            let far = geo::miles_between(at(g.home), at(g.away)) > FLIES_HOME;
            let key = w.options.seed as u64 ^ (w.year as u64) << 32 ^ 0xF1E5;
            let gone = !g.conference && far && key_uniform(key, k as u64) < CANT_STAY;
            if gone { sky::Resume::Never } else { sky::Resume::Tomorrow }
        }
    }
}

/// A game as it kicked off: one lightning stopped is still that night's.
fn first_night(g: &Game) -> Cow<'_, Game> {
    match g.begun {
        Some((date, kickoff)) => Cow::Owned(Game { date, kickoff, ..g.clone() }),
        None => Cow::Borrowed(g),
    }
}

/// The rest of a game lightning stopped, from its first night: 10 AM the next
/// day at the stadium, on Eastern time; on a division's last weeks 10 AM
/// Eastern, before its Sunday books.
fn resume_at(w: &World, g: &Game) -> (Date, (u16, u16)) {
    let state = g.site.map_or(w.programs[g.home].state, |s| s.state);
    let last = g.date >= super::schedule::regular_end(g.division, &w.dates).add(-7);
    let behind = if last { 0 } else { et_offset(&w.states[state].code).max(0) as u16 };
    (g.date.add(1), (10 + behind, 0))
}

/// The injuries of a college game, with each side's medical staff and
/// recovery center (Capital lane C2), the injured first (support
/// departments).
fn hurt_in(w: &mut World, date: Date, teams: [usize; 2], injuries: &[(usize, crate::game::sim::Injury)]) {
    let seat = super::folk::Team::seat(w);
    let side = teams.iter().position(|&t| seat == Some(super::folk::Team::College(t)));
    let med = teams.map(|t| {
        super::people::Support::zf(super::departments::first(
            w,
            super::people::Who::Prog(t),
            super::departments::Area::Medical,
        )) + super::capital::rooms::recovery_days(&w.programs[t])
    });
    crate::training::seat::game_injuries(w, date, injuries, med, side);
}

/// Lightning stopped a game for the night, or for good: the rest is played
/// the next day, when its result is filed, or it is a no contest and only
/// its injuries stay (a no contest's statistics don't count: the 2018 First
/// Responder Bowl).
fn stopped(w: &mut World, k: usize, date: Date, r: &crate::game::GameResult, mut played: Played) {
    let g = w.college.as_ref().unwrap().games[k].clone();
    let (h, a) = (g.home, g.away);
    let on = (r.stats.finish() == Finish::NextDay).then(|| resume_at(w, &g));
    w.live_stopped(CalLevel::College, [h, a], on.map(|x| x.0));
    let game = &mut w.college.as_mut().unwrap().games[k];
    match on {
        Some((day, kickoff)) => {
            game.begun = Some((game.date, game.kickoff));
            (game.date, game.kickoff) = (day, kickoff);
            super::moved::stopped(w, CalLevel::College, [h, a], date, day);
        }
        None => {
            (played.delay, played.finish, played.cancelled) = (r.stats.delay(), Finish::NoContest, true);
            game.played = Some(played);
            w.log.weather_cancels += 1;
            hurt_in(w, date, [h, a], &r.injuries);
        }
    }
    let (hn, an) = (w.programs[h].real_name.clone(), w.programs[a].real_name.clone());
    let text = super::storms::stopped_words(&hn, &an, on.map(|x| x.0));
    let whose = w.seat_college().filter(|&t| t == a || t == h).unwrap_or(h);
    w.calendar.post(
        Event::new(date, CalLevel::College, Kind::Weather, Loudness::Medium, text)
            .program(whose)
            .school_link(a, &an)
            .school_link(h, &hn),
    );
}

/// A travelling team's road wear (trial 4 topic 3), extra fatigue per play
/// as a share: the distance, the time zones, a kickoff early or late on its
/// body clock and thin air it is not used to. Fitted with the crowd to the
/// real home margin (proposed, not confirmed).
fn road_wear(w: &World, team: usize, state: usize, kickoff_et: u16, altitude: f64) -> f64 {
    let p = &w.programs[team];
    let miles = geo::miles(p.state, state).min(2500.0);
    let (here, home) = (et_offset(&w.states[state].code), et_offset(&w.states[p.state].code));
    let body = kickoff_et as i32 - home;
    let early = (11 - body).max(0) as f64;
    let late = (body - 22).max(0) as f64;
    let thin = clamp((altitude - geo::college_altitude(&p.real_name).max(3000.0)) / 4000.0, 0.0, 1.0);
    0.015 * miles / 1000.0 + 0.008 * (here - home).abs() as f64 + 0.01 * early + 0.008 * late + 0.08 * thin
}

/// A redshirt from fall camp: the staff means him to sit this season.
fn camp_redshirt(p: &super::Person) -> bool {
    p.stage == Stage::College
        && p.last_role == Some(PlayingTime::Redshirt)
        && p.redshirt_used
        && !p.cal.count_pending
        && !p.cal.academic_sit
}

/// The camp redshirts a staff keeps off the field today (F14). Where any
/// game costs a redshirt his year a staff does not play one; where the
/// division gives him free games (`eligibility::free_games`) it plays him in
/// those and stops there (settle_eligibility). A redshirt whose year is
/// already gone, or who still has free games, costs nothing today and is
/// never held. The NAIA counts any playoff game as a season, so there a
/// redshirt has none left once its bracket is drawn. When absences
/// leave his position short of its two-deep even with those, the best of
/// the rest play, only as many as fill it, whatever it costs (pulling the
/// redshirt).
pub(crate) fn held_redshirts(w: &World, cs: &CollegeSeason) -> HashSet<u32> {
    let naia_playoffs = cs.brackets.iter().any(|b| b.division == Division::NAIA);
    // Each program on its own, on all cores (world speed lane): the set is
    // the same whatever the order.
    let held: Vec<Vec<u32>> = w
        .programs
        .par_iter()
        .map(|prog| {
            let mut held = Vec::new();
            // Five years to play five (S11), and Division III: every year
            // counts, so nobody is held out to save one.
            if super::eligibility::every_year_counts(w.year, prog.division) {
                return held;
            }
            let mut able = [0usize; crate::positions::POSITION_COUNT];
            let mut planned: Vec<(crate::positions::Position, f64, u32, u32)> = Vec::new();
            for &i in &prog.roster {
                let p = &w.people[i];
                if p.stage != Stage::College
                    || cs.out.contains_key(&p.player.id)
                    || super::folk::rules::sitting(w, p.player.id, w.today)
                {
                    continue;
                }
                if camp_redshirt(p) {
                    let free = super::eligibility::free_games_of(p, w.year, prog.division);
                    planned.push((p.player.position, p.player.overall(), p.player.id, free));
                } else {
                    able[p.player.position.index()] += 1;
                }
            }
            if planned.is_empty() {
                return held;
            }
            // First those who cost nothing today: the year already counts
            // (more games than his division lets him have), or free games
            // are left.
            let mut rest = Vec::new();
            for (pos, ov, id, free) in planned {
                let games = cs.snaps.get(&id).map_or(0, |s| s.1);
                let gone = games > free;
                let left = games < free && !(naia_playoffs && prog.division == Division::NAIA);
                if gone || left {
                    able[pos.index()] += 1;
                } else {
                    rest.push((pos, ov, id));
                }
            }
            // Then the best of the rest, only while the position is short.
            rest.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.2.cmp(&b.2)));
            for (pos, _, id) in rest {
                if able[pos.index()] < season::two_deep(pos, prog.installed.places(pos)) {
                    able[pos.index()] += 1;
                } else {
                    held.push(id);
                }
            }
            held
        })
        .collect();
    held.into_iter().flatten().collect()
}

/// The day's college games.
/// The day minute (`calendar::zone`) a game ends: its kickoff (Eastern)
/// and about three hours and a quarter.
pub(crate) fn final_whistle(g: &Game) -> u16 {
    let kick = Moment::at(g.date, g.kickoff.0, g.kickoff.1);
    let (_, m) = crate::calendar::zone::world_day(kick);
    // The rest of a game lightning stopped is about half of one.
    let long =
        if g.begun.is_some() { super::clock::hour::COLLEGE_GAME * 6 / 11 } else { super::clock::hour::COLLEGE_GAME };
    (m + long).min(crate::calendar::zone::DAY - 1)
}

/// The final whistles of the day's college games still to play.
pub(crate) fn final_whistles(w: &World, date: Date) -> Vec<u16> {
    let Some(cs) = w.college.as_ref().filter(|c| c.started) else { return Vec::new() };
    let mut v: Vec<u16> = cs.games.iter().filter(|g| g.date == date && g.played.is_none()).map(final_whistle).collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The day's college games whose final whistle is at day minute `t`
/// (the six-part day: a result posts at the final whistle, never before).
pub(crate) fn play_at(w: &mut World, date: Date, t: u16) {
    play_games(w, date, |g| final_whistle(g) == t);
}

fn play_games(w: &mut World, date: Date, now: impl Fn(&Game) -> bool) {
    let Some(cs) = w.college.as_ref() else { return };
    if !cs.started {
        return;
    }
    let mut idx: Vec<usize> = (0..cs.games.len())
        .filter(|&k| cs.games[k].date == date && cs.games[k].played.is_none() && now(&cs.games[k]))
        .collect();
    if idx.is_empty() {
        return;
    }
    // The games a suspended head coach misses are his stand-in's (`led`).
    let out = super::led::kickoff(w, CalLevel::College);
    // A program that can't dress a team in the spin-up plays no games.
    let empty: Vec<usize> = idx
        .iter()
        .copied()
        .filter(|&k| {
            let g = &w.college.as_ref().unwrap().games[k];
            sits_out(w, g.home) || sits_out(w, g.away)
        })
        .collect();
    for &k in &empty {
        w.college.as_mut().unwrap().games[k].played = Some(Played { cancelled: true, ..Played::default() });
    }
    idx.retain(|k| !empty.contains(k));
    if idx.is_empty() {
        advance_brackets(w);
        return;
    }
    // The books hang a line on every FBS and FCS game (C8).
    let new: Vec<usize> =
        idx.iter().copied().filter(|&k| w.college.as_ref().unwrap().games[k].begun.is_none()).collect();
    super::finance::college::pregame(w, &new);
    let cs = w.college.as_ref().unwrap();
    let capped = if cs.on_engine { held_redshirts(w, cs) } else { HashSet::new() };
    let seed_of = |g: &Game| {
        let night = g.begun.map_or(date, |x| x.0);
        w.options.seed as u64 ^ ((cs.year as u64) << 32) ^ ((night.0 as u64) << 8)
    };
    struct Job {
        k: usize,
        venue: Venue,
        played: Played,
        neutral: bool,
        teams: Option<(GameTeam, GameTeam)>,
        context: [crate::game::garbage::Context; 2],
        /// Each side's players out hurt at kickoff (minor bug 315): their
        /// season rows count the game as missed.
        hurt: [Vec<u32>; 2],
    }
    // Each game's setup only reads the world: on all cores, in order.
    let jobs: Vec<Job> = idx
        .par_iter()
        .map(|&k| {
            // A game stopped last night is the game that began then.
            let g = first_night(&cs.games[k]);
            let (g, date) = (g.as_ref(), g.date);
            let (mut venue, played) = conditions(w, g, k);
            // Your game keeps its setup, so its film can be watched back.
            venue.keep = w.seat_plays(crate::calendar::Level::College, [g.home, g.away]);
            // The days each side had to prepare (T6.2).
            let week = |me: usize| {
                let last = cs
                    .games
                    .iter()
                    .filter(|o| o.involves(me) && o.played.is_some() && o.date < date)
                    .map(|o| o.date)
                    .max();
                crate::game::roster::prep_week(last.map(|d| date.0 - d.0))
            };
            let strip = |t: &GameTeam, me: usize| {
                let mut t = t.clone();
                // Your players hurt in practice sit too.
                // And players sitting by a team rule (update 3, F18) or hurt
                // in a game (A1).
                t.players
                    .retain(|p| !capped.contains(&p.id) && !super::availability::college_game_bar(w, cs, p.id, date));
                t.week = week(me);
                t.league = league_of(w, cs, me);
                super::qb_job::apply(w, super::stories::TeamKey::College(me as u32), &mut t);
                // The parts still healing (engine gaps item 17).
                w.training.mark_weak(&mut t, date);
                w.battered.mark(&mut t, date);
                t
            };
            let context = [(g.home, g.away), (g.away, g.home)]
                .map(|(me, opp)| season::game_context(w, &cs.coaches, g.division, &cs.results, me, opp));
            let mut hurt: [Vec<u32>; 2] = Default::default();
            let teams = if cs.on_engine {
                match (cs.teams.get(g.home).and_then(|t| t.as_ref()), cs.teams.get(g.away).and_then(|t| t.as_ref())) {
                    (Some(a), Some(b)) => {
                        for (side, t) in [a, b].into_iter().enumerate() {
                            hurt[side] =
                                t.players.iter().map(|p| p.id).filter(|&id| w.training.hurt_out(id, date)).collect();
                        }
                        let (mut a, mut b) = (strip(a, g.home), strip(b, g.away));
                        a.day = game_day(w, g, g.home, &context[0], &a);
                        b.day = game_day(w, g, g.away, &context[1], &b);
                        Some((a, b))
                    }
                    _ => None,
                }
            } else {
                None
            };
            Job { k, venue, played, neutral: g.site.is_some(), teams, context, hurt }
        })
        .collect();
    let levels: Vec<crate::player::Level> = jobs
        .iter()
        .map(|j| {
            let g = &cs.games[j.k];
            // A cross-division game is played under the higher level's rules.
            let d = w.programs[g.home].division.min(w.programs[g.away].division);
            division_level(d)
        })
        .collect();
    // Your game, played live on the game day screens (section 9).
    let live = w.live_result(CalLevel::College);
    let outcomes: Vec<Option<crate::game::GameResult>> = jobs
        .par_iter()
        .zip(levels.par_iter())
        .map(|(j, &level)| {
            let (a, b) = j.teams.as_ref()?;
            if a.players.len() < 30 || b.players.len() < 30 {
                return None;
            }
            if let Some((t, r)) = &live
                && *t == [cs.games[j.k].home, cs.games[j.k].away]
            {
                return Some(r.clone());
            }
            let s = seed_of(&cs.games[j.k]).wrapping_mul(1_000_003).wrapping_add(j.k as u64);
            Some(quick_game_in(a, b, level, s, j.context, j.venue))
        })
        .collect();
    // The games lightning stopped, for the night or for good, are filed
    // apart; a game's second day is always its last.
    let mut stops: Vec<(usize, Played, crate::game::GameResult)> = Vec::new();
    let mut filed = Vec::with_capacity(jobs.len());
    for ((j, r), level) in jobs.into_iter().zip(outcomes).zip(levels) {
        let finish = r.as_ref().map(|r| r.stats.finish());
        let first = cs.games[j.k].begun.is_none();
        match r {
            Some(r) if first && matches!(finish, Some(Finish::NextDay | Finish::NoContest)) => {
                stops.push((j.k, j.played, r));
            }
            r => filed.push((j, r, level)),
        }
    }
    let ties: Vec<u64> = filed.iter().map(|x| seed_of(&cs.games[x.0.k])).collect();
    let mut ties = ties.into_iter();
    let (mut jobs, mut outcomes, mut levels) = (Vec::new(), Vec::new(), Vec::new());
    for (j, r, level) in filed {
        jobs.push(j);
        outcomes.push(r);
        levels.push(level);
    }
    idx.retain(|k| !stops.iter().any(|x| x.0 == *k));
    let recording_log = w.options.keep_game_log && w.recording;
    let year = cs.year;
    let watch = w.tape_watch(CalLevel::College);
    // The world reader's game log: each game's body, its snaps (packed) and
    // its situation totals, worked out on all cores (they are the log's
    // bulk).
    let logging = w.logging();
    let mut to_log = if logging {
        outcomes
            .par_iter()
            .zip(jobs.par_iter())
            .map(|(r, j)| {
                r.as_ref().map(|r| {
                    let g = &cs.games[j.k];
                    let mut name = serde_json::Map::new();
                    name.insert("level".into(), "college".into());
                    name.insert("season".into(), cs.year.into());
                    name.insert("date".into(), g.date.to_string().into());
                    name.insert("teams".into(), serde_json::json!([g.home, g.away]));
                    let snaps = super::wlog::games::snaps_record(&name, super::wlog::games::plays(&r.stats));
                    let teams = j.teams.as_ref().map(|(a, b)| [a, b]);
                    (
                        super::wlog::games::game_body(r, teams),
                        super::wlog::pack(&snaps),
                        super::game_log::game_situations(&r.stats, true),
                    )
                })
            })
            .collect()
    } else {
        Vec::new()
    }
    .into_iter();
    // The Data section's tallies (lane NB1), worked out on all cores.
    let mut to_tally = if w.tallying() {
        outcomes
            .par_iter()
            .zip(jobs.par_iter())
            .map(|(r, j)| {
                let r = r.as_ref()?;
                let g = &cs.games[j.k];
                let (hd, ad) = (w.programs[g.home].division, w.programs[g.away].division);
                let group = if hd == ad { hd.name().to_string() } else { format!("{}/{}", hd.name(), ad.name()) };
                let pos: [HashMap<u32, crate::positions::Position>; 2] = match &j.teams {
                    Some((a, b)) => [a, b].map(|t| t.players.iter().map(|p| (p.id, p.position)).collect()),
                    None => Default::default(),
                };
                let facts = super::tally::games::Facts {
                    level: super::tally::Level::College,
                    season: cs.year,
                    date: g.date,
                    kind: super::wlog::games::college_kind(g.kind).0,
                    teams: [g.home as u32, g.away as u32],
                    group,
                    neutral: j.neutral,
                    conference: g.conference,
                    weather: super::tally::games::Weather {
                        temp: j.played.temperature as f32,
                        wind: j.played.wind as f32,
                        rain: j.played.rain,
                        snow: j.played.snow,
                        indoor: j.played.indoor,
                    },
                    ranked: [g.home, g.away].map(|t| ap_ranked(cs, g.date, t)),
                    spread: g.line.map(|l| -l[0]),
                    lv: Some(super::division_level(hd.min(ad))),
                };
                Some(super::tally::games::part(facts, &r.stats, true, &|s, id| pos[s].get(&id).copied()))
            })
            .collect()
    } else {
        Vec::new()
    }
    .into_iter();
    // Growth from results: each game's evidence, worked out on all cores.
    let open = w.open_development();
    let mut to_results = if w.options.results.on {
        outcomes
            .par_iter()
            .zip(jobs.par_iter())
            .zip(levels.par_iter())
            .map(|((r, j), &level)| {
                let r = r.as_ref()?;
                let (a, b) = j.teams.as_ref()?;
                let big = cs.games[j.k].kind != GameKind::Regular;
                let mut ev = crate::results::evidence(level, &r.stats, [a, b], big);
                if open {
                    crate::results::faced(level, &r.stats, [a, b], &mut ev);
                }
                Some((level, ev))
            })
            .collect()
    } else {
        Vec::new()
    }
    .into_iter();
    // The combined draft grade's film: every snap of the games a Division I
    // team plays, worked out on all cores.
    let mut to_film = if w.recording && super::grade::on(w) {
        outcomes
            .par_iter()
            .zip(jobs.par_iter())
            .map(|(r, j)| {
                let g = &cs.games[j.k];
                let filmed = |t: usize| matches!(w.programs[t].division, Division::FBS | Division::FCS);
                let r = r.as_ref().filter(|_| filmed(g.home) || filmed(g.away))?;
                Some(super::grade::film::Film::of(&r.stats))
            })
            .collect()
    } else {
        Vec::new()
    }
    .into_iter();
    let first_date = cs.games.iter().map(|g| g.date).min().unwrap_or(date);
    let mut logged: Vec<(usize, serde_json::Value, Option<Vec<u8>>)> = Vec::new();
    let mut on_field: Vec<usize> = Vec::new();
    for (j, r) in jobs.into_iter().zip(outcomes) {
        let k = j.k;
        let seed = ties.next().unwrap_or(0);
        let log_part = to_log.next().flatten();
        let tally_part = to_tally.next().flatten();
        let results_part = to_results.next().flatten();
        if let Some(film) = to_film.next().flatten() {
            w.draft_film.add(year, film);
        }
        let mut played = j.played;
        let (home, away, division, kind, conference) = {
            let g = &w.college.as_ref().unwrap().games[k];
            (g.home, g.away, g.division, g.kind, g.conference)
        };
        let home_won = match &r {
            Some(r) => {
                let [ha, hb] = r.stats.score;
                played.score = [ha.max(0) as u32, hb.max(0) as u32];
                (played.delay, played.finish) = (r.stats.delay(), r.stats.finish());
                if ha == hb { (seed ^ k as u64) & 1 == 0 } else { ha > hb }
            }
            None => {
                let cs = w.college.as_ref().unwrap();
                let adv = if j.neutral { 0.0 } else { 0.8 };
                let p = win_chance(cs.results[home].strength, cs.results[away].strength, COLLEGE_SPREAD, adv);
                let won = w.rng.chance(p);
                // A stand-in score, for polls and records only.
                let margin = (3.0 + 14.0 * w.rng.next()).round() as u32;
                let loser = (10.0 + 14.0 * w.rng.next()).round() as u32;
                played.score = if won { [loser + margin, loser] } else { [loser, loser + margin] };
                won
            }
        };
        played.home_won = home_won;
        if let Some(r) = &r {
            w.keep_seat_game(CalLevel::College, [home, away], &r.stats, r.replay.as_deref(), &r.talks);
            let line = w.college.as_ref().unwrap().games[k].line;
            w.seat_line(CalLevel::College, [home, away], line, j.neutral);
            if let Some(o) = &watch {
                w.keep_tape(o, CalLevel::College, [home, away], &r.stats, &r.film);
            }
            // The level's numbers for the game boards (lane 9).
            let div = w.programs[home].division;
            if div == w.programs[away].division {
                super::charts::add_game(w, year, super::charts::college_key(div), &r.stats);
            }
            // Who missed it hurt (minor bug 315), and the teams whose roles
            // follow their game-day charts (minor bug 316).
            for id in j.hurt.iter().flatten() {
                missed_game(w, *id);
            }
            on_field.extend([home, away]);
            // Injuries outlast the game (update 3, A1).
            hurt_in(w, date, [home, away], &r.injuries);
            // The hits the officials flagged: targeting and its first half
            // (coach fire, item 4).
            let none: Vec<u32> = Vec::new();
            let served = j.teams.as_ref().map_or([&none, &none], |(a, b)| [&a.day.first_half, &b.day.first_half]);
            super::folk::rules::game_flags(
                w,
                CalLevel::College,
                [super::folk::Team::College(home), super::folk::Team::College(away)],
                &r.stats.hit_flags(),
                [served[0].as_slice(), served[1].as_slice()],
            );
            // Growth from results: his plays move his skills, his snaps land.
            if let Some((level, ev)) = results_part {
                let mut ids: HashMap<u32, (usize, Option<super::stories::TeamKey>)> = HashMap::new();
                for t in [home, away] {
                    for &i in &w.programs[t].roster {
                        ids.insert(w.people[i].player.id, (i, Some(super::stories::TeamKey::College(t as u32))));
                    }
                }
                crate::results::world_game(w, level, ev, &|id| ids.get(&id).copied());
            }
        }
        let cs = w.college.as_mut().unwrap();
        // Records.
        if kind == GameKind::Regular {
            let adv = if j.neutral { 0.0 } else { 0.8 };
            let pe = win_chance(cs.results[home].preseason, cs.results[away].preseason, w.college_spread, adv);
            cs.results[home].expected += pe;
            cs.results[away].expected += 1.0 - pe;
        }
        let (wi, li) = if home_won { (home, away) } else { (away, home) };
        cs.results[wi].wins += 1;
        cs.results[li].losses += 1;
        let [hs, as_] = played.score;
        cs.results[home].points[0] += hs;
        cs.results[home].points[1] += as_;
        cs.results[away].points[0] += as_;
        cs.results[away].points[1] += hs;
        if conference {
            cs.results[wi].conf_wins += 1;
            cs.results[li].conf_losses += 1;
        }
        if kind == GameKind::ConferenceTitle {
            cs.results[wi].conference_title = true;
            cs.results[wi].auto_bid = true;
        }
        // What the postseason reached (the program's bar, lane PB1).
        let from_end = matches!(kind, GameKind::Playoff(_) | GameKind::Title).then(|| rounds_from_final(cs, k));
        for t in [home, away] {
            cs.results[t].post.played(kind, from_end);
        }
        let mut streak_in: Vec<(u32, usize, [bool; 3], [bool; 3])> = Vec::new();
        if let Some(r) = &r {
            let started = super::tally::games::starters(&r.stats);
            let [sa, sb] = &r.stats.team;
            cs.results[home].totals.add(sa, sb);
            cs.results[away].totals.add(sb, sa);
            // The tape (topic 5.1): what each team showed goes on its film.
            for (side, prog) in [(0usize, home), (1usize, away)] {
                if let Some(Some(t)) = cs.teams.get_mut(prog) {
                    t.film.add(&r.film[side]);
                }
                w.programs[prog].film.add(&r.film[side]);
            }
            for (side, prog) in [(0usize, home), (1usize, away)] {
                // The career record (topic 8): every division, every player.
                if w.recording
                    && let Some(team) = j.teams.as_ref().map(|t| if side == 0 { &t.0 } else { &t.1 })
                {
                    let pos_of: HashMap<u32, crate::positions::Position> =
                        team.players.iter().map(|p| (p.id, p.position)).collect();
                    let opp = if side == 0 { away } else { home };
                    let opp_strength = cs.results[opp].strength;
                    for (&id, l) in &r.stats.players[side] {
                        let b = cs.book.entry(id).or_default();
                        b.program = prog;
                        if let Some(&pos) = pos_of.get(&id) {
                            b.pos = Some(pos);
                        }
                        b.games += 1;
                        b.opp_strength += opp_strength;
                        b.line.add(l);
                        let eligible = [l.att >= 5, l.rush >= 5, l.routes > 0 || l.targets > 0];
                        let hit = [l.pass_td > 0, l.rush_yds >= 100.0, l.rec > 0];
                        if eligible.iter().any(|&e| e) {
                            streak_in.push((id, prog, eligible, hit));
                        }
                    }
                }
                for &id in &started[side] {
                    *cs.starts.entry(id).or_default() += 1;
                }
                for (&id, l) in &r.stats.players[side] {
                    let e = cs.snaps.entry(id).or_default();
                    e.0 += l.snaps_off + l.snaps_def;
                    if l.snaps_off + l.snaps_def + l.snaps_st > 0 {
                        e.1 += 1;
                    }
                    if matches!(w.programs[prog].division, Division::FBS | Division::FCS) {
                        let s = cs.lines.entry(id).or_default();
                        s.program = prog;
                        s.games += 1;
                        s.pass_yds += l.pass_yds;
                        s.pass_td += l.pass_td;
                        s.int_thrown += l.int;
                        s.rush_yds += l.rush_yds;
                        s.rush_td += l.rush_td;
                        s.rec += l.rec;
                        s.rec_yds += l.rec_yds;
                        s.rec_td += l.rec_td;
                        s.tackles += l.tackles + l.assists;
                        s.tfl += l.tfl;
                        s.sacks += l.sacks;
                        s.ints += l.ints;
                        s.fg_made += l.fg_made.iter().sum::<u32>();
                        s.pbus += l.pbus;
                        s.grade_sum += l.grade_sum;
                        for b in 0..4 {
                            s.fg_att_band[b] += l.fg_att[b];
                            s.fg_made_band[b] += l.fg_made[b];
                        }
                    }
                }
            }
            if recording_log {
                let d = w.programs[home].division;
                let part = super::game_log::situations(d, [home, away], &r.stats);
                w.game_log.add(year, d, [home, away], &r.stats, part);
                if let Some(last) = w.game_log.games.last_mut() {
                    last.tags = cs.games[k].tags.iter().map(|t| t.name()).collect();
                    last.loud = cs.games[k].loud.name();
                }
                if w.programs[home].division != w.programs[away].division
                    && let Some(last) = w.game_log.games.last_mut()
                {
                    last.cross = true;
                }
            }
        }
        cs.games[k].played = Some(played);
        if logging {
            let g = &cs.games[k];
            let (kind, round) = super::wlog::games::college_kind(g.kind);
            let (hd, ad) = (w.programs[home].division, w.programs[away].division);
            let mut head = serde_json::Map::new();
            head.insert("level".into(), "college".into());
            head.insert("season".into(), year.into());
            head.insert("date".into(), g.date.to_string().into());
            head.insert("week".into(), ((g.date.0 - first_date.0).max(0) / 7 + 1).into());
            head.insert("kind".into(), kind.into());
            head.insert("round".into(), serde_json::json!(round));
            head.insert("name".into(), serde_json::json!(g.name));
            head.insert("teams".into(), serde_json::json!([home, away]));
            head.insert("divisions".into(), serde_json::json!([hd.name(), ad.name()]));
            head.insert("cross".into(), (hd != ad).into());
            head.insert("conference_game".into(), g.conference.into());
            head.insert(
                "rivalry".into(),
                serde_json::json!(g.rivalry.map(|r| crate::calendar::data::RIVALRIES[r].name)),
            );
            head.insert("site".into(), serde_json::json!(g.site));
            head.insert("neutral".into(), j.neutral.into());
            head.insert("kickoff".into(), crate::calendar::Moment::at(g.date, g.kickoff.0, g.kickoff.1).clock().into());
            head.insert("line".into(), serde_json::json!(g.line));
            head.insert("weather".into(), serde_json::json!(played));
            head.insert("conditions".into(), serde_json::json!(j.venue.cond));
            head.insert("tags".into(), serde_json::json!(g.tags.iter().map(|t| t.name()).collect::<Vec<_>>()));
            head.insert("loud".into(), g.loud.name().into());
            head.insert("why".into(), serde_json::json!(g.why));
            head.insert("huge_for".into(), serde_json::json!(g.huge_for));
            head.insert("senior_day".into(), g.senior_day.into());
            head.insert("homecoming".into(), g.homecoming.into());
            let (row, plays) = match (&r, log_part) {
                (Some(_), Some((body, plays, situ))) => {
                    let group = if hd == ad { hd.name() } else { "cross-division" };
                    if let Some(l) = w.wlog.as_mut() {
                        l.add_situations(year, "college", group, [home, away], situ);
                    }
                    (super::wlog::games::game_row(head, body), plays)
                }
                _ => (super::wlog::games::standin_row(head, home_won, Some(played.score)), None),
            };
            logged.push((k, row, plays));
        }
        let cs = w.college.as_mut().unwrap();
        crown_title_game(cs, k);
        if played.delay > 0 {
            w.log.lightning_delays += 1;
        }
        w.log.games += 1;
        if played.snow {
            w.log.snow_games += 1;
        }
        if played.rain {
            w.log.rain_games += 1;
        }
        if !played.indoor && played.temperature < 32.0 {
            w.log.freezing_games += 1;
        }
        if w.recording && r.is_some() {
            streak_in.sort_by_key(|x| x.0);
            super::records::game_streaks(w, year, &streak_in);
            super::records::program_streak(w, year, if home_won { home } else { away }, true);
            super::records::program_streak(w, year, if home_won { away } else { home }, false);
            if let Some(r) = r.as_ref() {
                super::marks::college_game(w, year, [home, away], &r.stats, j.neutral);
            }
        }
        if let Some(p) = tally_part {
            w.tally_game(p);
        }
        let _ = division;
        result_event(w, k);
        // The stories around the game (final build lane 8): the world's
        // read before kickoff, from the season's strengths.
        let pre = {
            let cs = w.college.as_ref().unwrap();
            let adv = if j.neutral { 0.0 } else { 0.8 };
            win_chance(cs.results[home].strength, cs.results[away].strength, COLLEGE_SPREAD, adv)
        };
        super::stories::college_game(w, k, r.as_ref().map(|r| &r.stats), pre);
        // Who has the quarterback's job after a benching.
        if let (Some(r), Some(t)) = (&r, &j.teams) {
            for (side, (prog, team)) in [(home, &t.0), (away, &t.1)].into_iter().enumerate() {
                let day = super::qb_job::team_day(&r.stats, side, team, crate::player::Level::FBS);
                super::qb_job::after_game(w, super::stories::TeamKey::College(prog as u32), &day);
            }
        }
        // Both rooms feel it, and each man sees where he stands.
        use super::folk::season_mood;
        let game = season_mood::Played {
            teams: [home, away].map(super::folk::Team::College),
            won: Some(home_won),
            chance: pre,
            margin: r.is_some().then(|| played.score[0] as i32 - played.score[1] as i32),
            big: matches!(kind, GameKind::ConferenceTitle | GameKind::Playoff(_) | GameKind::Title),
        };
        season_mood::played(w, &game, r.as_ref().map(season_mood::shares).as_ref());
    }
    follow_chart(w, date, &on_field);
    for (k, played, r) in stops {
        stopped(w, k, date, &r, played);
    }
    // The gate, the guarantees and the lines settled (later extras topic 1, C8).
    super::finance::college::played(w, &idx);
    // The game log's rows, with the crowd and the gate now known.
    for (k, mut row, plays) in logged {
        let g = &w.college.as_ref().unwrap().games[k];
        if let Some(m) = row.as_object_mut() {
            if g.attendance > 0 {
                m.insert("attendance".into(), g.attendance.into());
            }
            if let Some((what, dollars)) = g.paid {
                m.insert("paid".into(), serde_json::json!({ "kind": what, "dollars": dollars }));
            }
        }
        if let Some(l) = w.wlog.as_deref() {
            l.put("games-college", &row);
            if let Some(plays) = plays {
                l.put_packed("plays-college", plays);
            }
        }
    }
    super::led::played(w, out);
    let cs = w.college.as_ref().unwrap();
    let teams: Vec<usize> = idx.iter().flat_map(|&k| [cs.games[k].home, cs.games[k].away]).collect();
    super::infractions::suspension::played(w, &teams);
    advance_brackets(w);
}

/// Keeps each rivalry's record (A28): every meeting of the two programs in
/// the world's history counts, and the trophy goes with the rivalry game.
/// Returns the trophy's holder before this game.
fn record_series(w: &mut World, k: usize) -> Option<usize> {
    let recording = w.recording;
    let cs = w.college.as_mut()?;
    let g = &cs.games[k];
    let p = g.played.filter(|p| !p.cancelled)?;
    let &(r, first) = cs.rivalry_of.get(&(g.home.min(g.away), g.home.max(g.away)))?;
    let winner = if p.home_won { g.home } else { g.away };
    let trophy_game = g.rivalry == Some(r);
    let year = cs.year;
    let s = &mut cs.series[r];
    let before = s.holder;
    if recording {
        s.wins[(winner != first) as usize] += 1;
        s.since.get_or_insert(year);
        if trophy_game {
            s.holder = Some(winner);
        }
    }
    before
}

/// The Commander-in-Chief's Trophy (A28): a game between two service
/// academies is a leg of it, and the Army-Navy game settles it. The academy
/// that won both its games takes it; when all three split 1-1 (or a leg was
/// not played) the holder keeps it. Returns what to add to the result's
/// line, and a sentence after it.
fn academy_trophy(w: &mut World, k: usize) -> (String, String) {
    use crate::calendar::data::{COMMANDER_IN_CHIEF, RivalrySlot};
    let (trophy, names) = COMMANDER_IN_CHIEF;
    let recording = w.recording;
    let Some(cs) = w.college.as_mut() else { return Default::default() };
    let leg = |g: &Game| {
        g.kind == GameKind::Regular
            && g.rivalry.is_some_and(|r| names.contains(&RIVALRIES[r].a) && names.contains(&RIVALRIES[r].b))
    };
    let g = &cs.games[k];
    if !leg(g) || g.played.is_none_or(|p| p.cancelled) {
        return Default::default();
    }
    if g.rivalry.is_some_and(|r| RIVALRIES[r].slot != RivalrySlot::ArmyNavy) {
        return (format!(", a leg of {trophy}"), String::new());
    }
    // Wins in the season's legs: with one game each way, only one academy
    // can win two.
    let mut wins: BTreeMap<usize, u32> = BTreeMap::new();
    for g in cs.games.iter().filter(|g| leg(g)) {
        if let Some(p) = g.played.filter(|p| !p.cancelled) {
            *wins.entry(if p.home_won { g.home } else { g.away }).or_default() += 1;
        }
    }
    let before = cs.academy_holder;
    let outright = wins.iter().find(|(_, n)| **n >= 2).map(|(&t, _)| t);
    if recording && outright.is_some() {
        cs.academy_holder = outright;
    }
    let name = |t: usize| w.programs[t].real_name.as_str();
    let mut t = trophy.to_string();
    t[..1].make_ascii_uppercase();
    let after = match (outright, before) {
        (Some(o), Some(h)) if o == h => format!(" {} keeps {trophy}, 2-0 against the other academies.", name(o)),
        (Some(o), Some(_)) => format!(" {} claims {trophy}, 2-0 against the other academies.", name(o)),
        (Some(o), None) => format!(" {} wins {trophy}, 2-0 against the other academies.", name(o)),
        (None, Some(h)) => format!(" The academies split their games, so {} keeps {trophy}.", name(h)),
        (None, None) => format!(" The academies split their games; {t} goes unclaimed."),
    };
    (String::new(), after)
}

/// A playoff or title game's rounds from the title game, from the rounds
/// left in its bracket (0 the title game; a title game outside a bracket,
/// the BCS's, is 0).
fn rounds_from_final(cs: &CollegeSeason, k: usize) -> u8 {
    cs.brackets
        .iter()
        .find(|b| b.pending.contains(&k))
        .map_or(0, |b| (b.slots.len().trailing_zeros() as u8).saturating_sub(1))
}

/// A playoff game's round, from the rounds left in its bracket.
fn playoff_round(cs: &CollegeSeason, k: usize) -> Option<&'static str> {
    let b = cs.brackets.iter().find(|b| b.pending.contains(&k))?;
    Some(super::postseason::round_word(b.slots.len().trailing_zeros() as usize, b.dates.len()))
}

/// Posts a game's result: loud for marked and big games, a news line otherwise.
fn result_event(w: &mut World, k: usize) {
    let holder = record_series(w, k);
    let (leg, academy) = academy_trophy(w, k);
    let cs = w.college.as_ref().unwrap();
    let g = &cs.games[k];
    let Some(p) = g.played else { return };
    let huge = g.huge_for.contains(&true);
    if g.loud == Loudness::Small && g.rivalry.is_none() && g.kind == GameKind::Regular && !huge {
        return;
    }
    let (wi, li, ws, ls) =
        if p.home_won { (g.home, g.away, p.score[0], p.score[1]) } else { (g.away, g.home, p.score[1], p.score[0]) };
    // Playoff games name their round; a title game below the FBS names its
    // title; a BCS title game in a host bowl says what was at stake.
    let level = if g.division == Division::FBS { "CFP" } else { g.division.name() };
    let what = match (g.kind, g.name) {
        (GameKind::Playoff(_), name) => match (name, playoff_round(cs, k).unwrap_or("first round")) {
            (Some(n), "final") => format!(" in the {n}"),
            (Some(n), round) => format!(" in the {n}, {} {round}", crate::text::with_article(level)),
            (None, round @ ("first round" | "second round" | "third round")) => format!(" in the {level} {round}"),
            (None, round) => format!(" in the {level} {round}s"),
        },
        (GameKind::Title, Some(n)) if BOWLS.iter().any(|b| b.name == n) => {
            format!(" in the {n} for the national title")
        }
        (GameKind::Title, None) => format!(" for the {} title", g.division.name()),
        (_, Some(n)) => format!(" in the {n}"),
        (GameKind::ConferenceTitle, _) => format!(" for the {} title", w.programs[g.home].conference),
        _ => match g.rivalry {
            Some(r) => {
                let rv = &RIVALRIES[r];
                let name = rv.name_in(cs.year);
                match rv.trophy {
                    // The holder keeps the trophy; it is claimed when it
                    // changes hands; the first meeting on record wins it.
                    Some(t) => {
                        let t = if t == name { "the trophy" } else { t };
                        let how = match holder {
                            Some(h) if h == wi => "to keep",
                            Some(_) => "to claim",
                            None => "to win",
                        };
                        format!(" in {name} {how} {t}{leg}")
                    }
                    None => format!(" in {name}{leg}"),
                }
            }
            None => String::new(),
        },
    };
    // The series record after this game, once the two have met twice.
    let series = cs.rivalry_of.get(&(g.home.min(g.away), g.home.max(g.away))).map_or(String::new(), |&(r, first)| {
        let s = &cs.series[r];
        let (a, b) = (s.wins[0], s.wins[1]);
        let since = s.since.unwrap_or(cs.year);
        // A real record is all-time, ties included (part B 29).
        let ties = if s.ties > 0 { format!("-{}", s.ties) } else { String::new() };
        let span = if s.real { String::new() } else { format!(" since {since}") };
        let all = if s.real { "all-time " } else { "" };
        if a + b < 2 {
            String::new()
        } else if a == b {
            format!(" The {all}series is tied {a}-{b}{ties}{span}.")
        } else {
            let other = if first == g.home { g.away } else { g.home };
            let leader = if a > b { first } else { other };
            format!(" {} leads the {all}series {}-{}{ties}{span}.", w.programs[leader].real_name, a.max(b), a.min(b))
        }
    });
    let weather = if p.snow {
        " in the snow"
    } else if p.rain {
        " in the rain"
    } else if !p.indoor && p.temperature < 25.0 {
        " in the cold"
    } else {
        ""
    };
    let text = format!(
        "{} beat {} {ws}-{ls}{weather}{what}.{series}{academy}",
        w.programs[wi].real_name, w.programs[li].real_name
    );
    let loud = g.loud.max(if g.kind != GameKind::Regular { Loudness::Medium } else { Loudness::Small });
    // A game huge for one of its teams (a rivalry-week game, a sixth win for
    // a bowl, a coach's job) posts as big at least, so Continue stops on it.
    let loud = if huge { loud.max(Loudness::Big) } else { loud };
    // Below the FBS a game is huge for its two teams, but national news
    // carries a rivalry or a national title game as big at most and every
    // other game as its own division's news (proposed, not confirmed).
    let loud = match g.division {
        Division::FBS => loud,
        _ if g.rivalry.is_some() || g.kind == GameKind::Title => loud.min(Loudness::Big),
        _ => loud.min(Loudness::Medium),
    };
    // Why it is loud (part B 22).
    let text = if loud >= Loudness::Big && !g.why.is_empty() {
        let label = if loud == Loudness::Huge { "Huge" } else { "Big" };
        format!("{text} ({label}: {}.)", g.why.join(", "))
    } else {
        text
    };
    let date = g.date;
    let title = g.kind == GameKind::Title && g.division == Division::FBS;
    let score = format!("{ws}-{ls}");
    let mut e = Event::new(date, CalLevel::College, Kind::Game, loud, text)
        .program(wi)
        .school_link(wi, &w.programs[wi].real_name)
        .school_link(li, &w.programs[li].real_name)
        .game_link(date, CalLevel::College, g.home, &score);
    if title {
        e = e.memorable();
    }
    if g.kind == GameKind::Regular {
        e = e.regular();
    }
    w.calendar.post(e);
}

// --- Rankings (A18) ------------------------------------------------------------------

/// A ranking score for every team in a division (proposed, not confirmed:
/// the voters' own minds come later). Wins matter most, then a margin- and
/// schedule-adjusted rating, with the preseason view fading over the year
/// and a conference title counted once won.
pub(crate) fn ranking(w: &World, division: Division) -> Vec<(usize, f64)> {
    let Some(cs) = w.college.as_ref() else { return Vec::new() };
    let members: Vec<usize> = w
        .programs
        .iter()
        .filter(|p| p.division == division && !p.roster.is_empty() && p.fields_games(w.year))
        .map(|p| p.id)
        .collect();
    let set: HashSet<usize> = members.iter().copied().collect();
    let mut games: HashMap<usize, Vec<(usize, f64)>> = HashMap::new();
    for g in cs.games.iter() {
        let Some(p) = g.played.filter(|p| !p.cancelled) else { continue };
        let m = (p.score[0] as f64 - p.score[1] as f64).clamp(-24.0, 24.0);
        games.entry(g.home).or_default().push((g.away, m));
        games.entry(g.away).or_default().push((g.home, -m));
    }
    let mut r: HashMap<usize, f64> = members.iter().map(|&t| (t, 0.0)).collect();
    for _ in 0..20 {
        let mut next = HashMap::new();
        for &t in &members {
            let list = games.get(&t);
            let v = match list {
                Some(l) if !l.is_empty() => {
                    l.iter().map(|&(o, m)| m + if set.contains(&o) { r[&o] } else { -18.0 }).sum::<f64>()
                        / l.len() as f64
                }
                _ => 0.0,
            };
            next.insert(t, v);
        }
        // Summed in program order, the same on every run (in the map's
        // order its last bits changed from run to run).
        let mean = members.iter().map(|t| next[t]).sum::<f64>() / members.len().max(1) as f64;
        for v in next.values_mut() {
            *v -= mean;
        }
        r = next;
    }
    let pre: Vec<f64> = members.iter().map(|&t| projected_or(cs, t)).collect();
    let pm = pre.iter().sum::<f64>() / pre.len().max(1) as f64;
    let ps = (pre.iter().map(|x| (x - pm).same_powi(2)).sum::<f64>() / pre.len().max(1) as f64).sqrt().max(0.5);
    let mut out: Vec<(usize, f64)> = members
        .iter()
        .zip(pre)
        .map(|(&t, pv)| {
            let res = &cs.results[t];
            let n = res.games() as f64;
            let fade = 0.85f64.same_powf(n);
            let s = 3.0 * res.win_pct() * (1.0 - fade)
                + 0.05 * r[&t]
                + 0.6 * ((pv - pm) / ps) * fade
                + if res.conference_title { 0.25 } else { 0.0 };
            (t, s)
        })
        .collect();
    out.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

fn projected_or(cs: &CollegeSeason, t: usize) -> f64 {
    let r = &cs.results[t];
    if r.preseason > 0.0 { r.preseason } else { 50.0 }
}

/// Releases a poll (A18): the voters' ballots for the AP, Coaches and
/// Harris polls, the BCS standings or the committee's ranking.
pub(crate) fn release_poll(w: &mut World, date: Date, kind: PollKind) {
    if w.college.is_none() {
        return;
    }
    let rel = match kind {
        PollKind::Bcs => super::polls::bcs(w),
        PollKind::Cfp => super::polls::committee(w, date),
        _ => super::polls::vote(w, date, kind),
    };
    let super::polls::Release { top, points, firsts } = rel;
    if top.is_empty() {
        return;
    }
    let loud = match kind {
        PollKind::Cfp if date == w.dates.selection_day => Loudness::Big,
        PollKind::Final => Loudness::Medium,
        PollKind::ApPreseason | PollKind::Cfp | PollKind::Bcs => Loudness::Medium,
        _ => Loudness::Small,
    };
    // "1. Georgia (52), 2. Ohio State (8), ...": first-place votes in brackets.
    let named: Vec<String> = top
        .iter()
        .take(4)
        .enumerate()
        .map(|(k, &t)| match firsts.get(k) {
            Some(&f) if f > 0 => format!("{}. {} ({f})", k + 1, w.programs[t].real_name),
            _ => format!("{}. {}", k + 1, w.programs[t].real_name),
        })
        .collect();
    let text = format!("{}: {}.", kind.name(), named.join(", "));
    let mut e = Event::new(date, CalLevel::College, Kind::Poll, loud, text);
    for &t in top.iter().take(4) {
        e = e.school_link(t, &w.programs[t].real_name);
    }
    w.calendar.post(e);
    w.college.as_mut().unwrap().polls.push(Poll { date, kind, top, points, firsts });
}

/// A small division's ranking today, with the field its committee would
/// pick: each league's leader by its own tiebreaks holds the league's place
/// until its champion is known.
pub(crate) fn division_ranking(w: &World, division: Division) -> Option<DivisionPoll> {
    let cs = w.college.as_ref()?;
    let order: Vec<usize> = ranking(w, division).into_iter().map(|x| x.0).collect();
    let rank: HashMap<usize, usize> = order.iter().copied().zip(1..).collect();
    let mut leaders: HashSet<usize> = HashSet::new();
    for (name, members) in &league_rules::leagues(w, division) {
        match members.iter().copied().find(|&t| cs.results[t].auto_bid) {
            Some(t) => leaders.insert(t),
            None => {
                let race = league_rules::race(w, name, members, cs.year);
                let table = league_rules::Table::new(cs, name, members, &race, &rank);
                table.eligible(members).first().is_some_and(|&t| leaders.insert(t))
            }
        };
    }
    let conf = |t: usize| w.programs[t].conference.as_str();
    let field = division_field(division, cs.year, &order, |t| leaders.contains(&t), |t| cs.banned[t], conf);
    Some(division_poll(w, division, &order, field, |t| leaders.contains(&t)))
}

/// A division's ranking entry from the committee's order and its national
/// field.
fn division_poll(
    w: &World,
    division: Division,
    order: &[usize],
    mut field: Vec<usize>,
    champion: impl Fn(usize) -> bool,
) -> DivisionPoll {
    use crate::calendar::rules::{CCCAA_TEAMS, cccaa_region, sits_out};
    let cs = w.college.as_ref().unwrap();
    let conf = |t: usize| w.programs[t].conference.as_str();
    let state = |t: usize| division == Division::JUCO && cccaa_region(conf(t)).is_some();
    let mut edge: Vec<usize> = field.iter().rev().copied().filter(|&t| !champion(t)).take(FIELD_EDGE).collect();
    let out = |&t: &usize| {
        !field.contains(&t) && !cs.banned[t] && !state(t) && !sits_out(division, conf(t), champion(t), cs.year)
    };
    edge.extend(order.iter().copied().filter(out).take(FIELD_EDGE));
    // California's junior colleges play for their own title: the last team
    // in and the first one out of each region.
    if division == Division::JUCO {
        let per = CCCAA_TEAMS / 2;
        for north in [true, false] {
            let region = order.iter().copied().filter(|&t| !cs.banned[t] && cccaa_region(conf(t)) == Some(north));
            edge.extend(region.skip(per - 1).take(2));
        }
        field.extend(cccaa_field(order, |t| cs.banned[t], conf));
    }
    DivisionPoll { date: w.today, division, top: order.iter().copied().take(25).collect(), field, edge }
}

/// The Sunday rankings below the FBS (proposed, not confirmed): from the
/// first Sunday of October, when the real regional rankings start to matter,
/// until each division's field is picked, which posts its last one
/// (`pick_division_playoff`).
pub(crate) fn release_division_polls(w: &mut World) {
    let Some(cs) = w.college.as_ref().filter(|cs| cs.started) else { return };
    if w.today < Date::ymd(cs.year, 10, 1) {
        return;
    }
    for division in Division::ALL.into_iter().filter(|&d| d != Division::FBS) {
        if w.today > super::schedule::regular_end(division, &w.dates) {
            continue;
        }
        if let Some(poll) = division_ranking(w, division) {
            post_division_poll(w, poll);
        }
    }
}

fn post_division_poll(w: &mut World, poll: DivisionPoll) {
    let Some(&first) = poll.top.first() else { return };
    let named: Vec<String> =
        poll.top.iter().take(4).enumerate().map(|(k, &t)| format!("{}. {}", k + 1, w.programs[t].real_name)).collect();
    let text = format!("{} ranking: {}.", poll.division.name(), named.join(", "));
    let mut e = Event::new(poll.date, CalLevel::College, Kind::Poll, Loudness::Small, text).program(first);
    for &t in poll.top.iter().take(4) {
        e = e.school_link(t, &w.programs[t].real_name);
    }
    w.calendar.post(e);
    w.college.as_mut().unwrap().division_polls.push(poll);
}

/// The latest ranking of a division below the FBS.
pub(crate) fn division_poll_of(cs: &CollegeSeason, division: Division) -> Option<&DivisionPoll> {
    cs.division_polls.iter().rev().find(|p| p.division == division)
}

/// The order selection day reads by era: the committee's ranking (2014
/// on), the BCS standings (1998-2013) or the AP poll (before), each with
/// the teams below its top 25 in order of the power rating.
pub(crate) fn selection_order(w: &World) -> Vec<usize> {
    let kind = match w.rules.cfb_postseason {
        CfbPostseason::PollsOnly => PollKind::Ap,
        CfbPostseason::Bcs => PollKind::Bcs,
        _ => PollKind::Cfp,
    };
    let mut order: Vec<usize> = w
        .college
        .as_ref()
        .and_then(|cs| cs.polls.iter().rev().find(|p| p.kind == kind))
        .map(|p| p.top.clone())
        .unwrap_or_default();
    for (t, _) in ranking(w, Division::FBS) {
        if !order.contains(&t) {
            order.push(t);
        }
    }
    order
}

/// The latest AP rank of each ranked team (the Heisman and award voters'
/// read of team success), or the power order before any poll.
pub(crate) fn ap_ranks(w: &World) -> HashMap<usize, usize> {
    let poll = w
        .college
        .as_ref()
        .and_then(|cs| cs.polls.iter().rev().find(|p| matches!(p.kind, PollKind::Ap | PollKind::Final)));
    match poll {
        Some(p) => p.top.iter().enumerate().map(|(k, &t)| (t, k + 1)).collect(),
        None => ranking(w, Division::FBS).into_iter().take(25).enumerate().map(|(k, (t, _))| (t, k + 1)).collect(),
    }
}

/// The latest rank of a team (1-25): in the polls for an FBS team, in its
/// own division's ranking below it.
pub(crate) fn rank_of(cs: &CollegeSeason, division: Division, t: usize) -> Option<usize> {
    let top = match division {
        Division::FBS => cs.polls.last().map(|p| &p.top),
        d => division_poll_of(cs, d).map(|p| &p.top),
    };
    top.and_then(|v| v.iter().position(|&x| x == t)).map(|r| r + 1)
}

/// Whether a team is in the race for its division's playoff late in the
/// year: seven games in, an FBS team with two losses at most in the top 15,
/// a team below it in the field its committee would pick today or at its
/// edge.
pub(crate) fn contends(cs: &CollegeSeason, division: Division, t: usize) -> bool {
    let r = &cs.results[t];
    r.games() >= 7
        && match division {
            Division::FBS => r.losses <= 2 && rank_of(cs, division, t).is_some_and(|x| x <= 15),
            d => division_poll_of(cs, d).is_some_and(|p| p.field.contains(&t) || p.edge.contains(&t)),
        }
}

// --- Stakes (topic 8.1, A40, A41) --------------------------------------------------------

/// Tags each of the day's games and sets how loud it is. A game is huge only
/// when it really matters: two ranked teams with a playoff place at stake, a
/// rivalry between contenders, a coach's job on the line in a big game.
/// One game's stakes for the day: the game, its tags, how loud, which side
/// is on the line and why.
type StakeUpdate = (usize, Vec<Tag>, Loudness, [bool; 2], Vec<&'static str>);
/// A news line the stakes post: the school, the text and the coach it names.
type StakeNote = (usize, String, u32, String);

/// The day a team brings into a college game (dialogue D4): the stakes
/// from the game's tags and kind, the rivalry, its captains.
fn game_day(
    w: &World,
    g: &Game,
    me: usize,
    ctx: &crate::game::garbage::Context,
    dressed: &GameTeam,
) -> crate::game::talk::Day {
    let (stakes, rival) = super::folk::gametalk::college_stakes(g, ctx);
    let opp = g.opponent(me);
    use super::folk::Team;
    super::folk::gametalk::day_for(w, Team::College(me), Team::College(opp), stakes, rival, dressed)
}

/// The day's stakes, once before any kickoff (the six-part day): the
/// record chases and what each game means, on the morning's standings.
pub(crate) fn day_stakes(w: &mut World, date: Date) {
    let Some(cs) = w.college.as_ref() else { return };
    if !cs.started {
        return;
    }
    let idx: Vec<usize> = (0..cs.games.len())
        .filter(|&k| {
            let g = &cs.games[k];
            g.date == date && g.played.is_none() && !sits_out(w, g.home) && !sits_out(w, g.away)
        })
        .collect();
    if !idx.is_empty() {
        stakes_for_day(w, &idx);
    }
}

/// A program that plays none of its games today: one that can't dress a
/// team (22 men) in the spin-up before recorded history, while every
/// roster is still filling. Once history is recorded every scheduled game
/// is played: a program short of men, as most lower-division programs are
/// in a small world (its other men aren't drawn), plays on the stand-in with
/// its missing starters at its division's typical starter
/// (`season::college_results`).
pub(crate) fn sits_out(w: &World, p: usize) -> bool {
    !w.recording && w.programs[p].roster.len() < season::DRESS
}

fn stakes_for_day(w: &mut World, idx: &[usize]) {
    let (updates, notes) = stakes_of(w, idx);
    let cs = w.college.as_mut().unwrap();
    for (k, tags, loud, huge_for, why) in updates {
        cs.games[k].tags = tags;
        cs.games[k].loud = loud;
        cs.games[k].huge_for = huge_for;
        cs.games[k].why = why;
    }
    let d = w.today;
    for (t, text, id, name) in notes {
        w.calendar.post(
            Event::new(d, CalLevel::College, Kind::News, Loudness::Small, text)
                .program(t)
                .person(id, &name)
                .school_link(t, &w.programs[t].real_name),
        );
    }
}

/// The day's stakes without touching the world (the game day screens read
/// your game's on its morning).
fn stakes_of(w: &World, idx: &[usize]) -> (Vec<StakeUpdate>, Vec<StakeNote>) {
    let Some(cs) = w.college.as_ref() else { return Default::default() };
    let mut updates: Vec<StakeUpdate> = Vec::new();
    let mut notes: Vec<StakeNote> = Vec::new();
    // Each team's own race (T8.1): the fewest conference losses in the
    // standings that fill its title game (its division's where the winners
    // meet), and the regular-season games it has left.
    let mut best: HashMap<usize, u32> = HashMap::new();
    let playing: HashSet<usize> = idx.iter().map(|&k| cs.games[k].division as usize).collect();
    for division in Division::ALL.into_iter().filter(|&d| playing.contains(&(d as usize))) {
        for (name, members) in league_rules::leagues(w, division) {
            for g in league_rules::race(w, &name, &members, cs.year).groups {
                let fewest = g.members.iter().map(|&t| cs.results[t].conf_losses).min().unwrap_or(0);
                best.extend(g.members.iter().map(|&t| (t, fewest)));
            }
        }
    }
    let mut left = vec![0u32; w.programs.len()];
    for g in cs.games.iter().filter(|g| g.kind == GameKind::Regular && g.played.is_none()) {
        left[g.home] += 1;
        left[g.away] += 1;
    }
    for &k in idx {
        let g = &cs.games[k];
        let mut tags = g.tags.clone();
        let ranked = |t: usize| rank_of(cs, g.division, t);
        if let (Some(_), Some(_)) = (ranked(g.home), ranked(g.away))
            && !tags.contains(&Tag::Ranked)
        {
            tags.push(Tag::Ranked);
        }
        // A playoff place: a contender late in the year, or any playoff game.
        // Once: your game's morning reads the stakes again over the
        // dawn's, and a second tag made it louder (minor bug 365).
        let contender = |t: usize| contends(cs, g.division, t);
        if ((g.kind == GameKind::ConferenceTitle && (contender(g.home) || contender(g.away)))
            || matches!(g.kind, GameKind::Playoff(_) | GameKind::Title)
            || (g.kind == GameKind::Regular && contender(g.home) && contender(g.away)))
            && !tags.contains(&Tag::PlayoffSpot)
        {
            tags.push(Tag::PlayoffSpot);
        }
        for t in [g.home, g.away] {
            if super::staff::hot_seat::program_on(w, t) && cs.results[t].games() >= 6 && !tags.contains(&Tag::HotSeat) {
                tags.push(Tag::HotSeat);
            }
            let opp = g.opponent(t);
            if cs.coaches.get(t).is_some_and(|c| c.fired_by.contains(&opp)) && !tags.contains(&Tag::CoachReturn) {
                tags.push(Tag::CoachReturn);
            }
        }
        // Players facing a program they left, or playing near home.
        let (mut revenge, mut hometown) = (false, false);
        for t in [g.home, g.away] {
            let opp = g.opponent(t);
            let site_state = g.site.map_or(w.programs[g.home].state, |s| s.state);
            for &i in &w.programs[t].roster {
                let p = &w.people[i];
                if p.last_role != Some(PlayingTime::Starter) {
                    continue;
                }
                if p.path.len() >= 2 && p.path[..p.path.len() - 1].contains(&opp) {
                    revenge = true;
                }
                if p.home_state == site_state && t != g.home && w.programs[t].state != site_state {
                    hometown = true;
                }
            }
        }
        // A school single-season record within reach in this game (A40): one
        // more of his usual games would break it.
        if matches!(g.division, Division::FBS | Division::FCS) {
            for t in [g.home, g.away] {
                for &i in &w.programs[t].roster {
                    let p = &w.people[i];
                    let Some(l) = cs.lines.get(&p.player.id).filter(|l| l.program == t && l.games >= 6) else {
                        continue;
                    };
                    for (k, rec) in w.programs[t].season_records.iter().enumerate() {
                        let Some(rec) = rec else { continue };
                        let now = record_value(l, k);
                        let per_game = now / l.games as f64;
                        if now < rec.value && now + per_game >= rec.value {
                            if !tags.contains(&Tag::Milestone) {
                                tags.push(Tag::Milestone);
                            }
                            // Sacks come in halves: "needs 1.5 sacks", "needs 1 sack".
                            let need = rec.value - now;
                            let stat = super::program::RECORD_STATS[k].0;
                            let (need, stat) = if need.fract().abs() > 0.01 {
                                (format!("{need:.1}"), stat)
                            } else if need.round() == 1.0 {
                                ("1".to_string(), stat.strip_suffix('s').unwrap_or(stat))
                            } else {
                                (format!("{need:.0}"), stat)
                            };
                            notes.push((
                                t,
                                format!(
                                    "{} needs {need} {stat} to break {}'s single-season record ({:.0}, {} in {}).",
                                    p.name, w.programs[t].real_name, rec.value, rec.holder, rec.year
                                ),
                                p.player.id,
                                p.name.clone(),
                            ));
                        }
                    }
                }
            }
        }
        if revenge && !tags.contains(&Tag::Revenge) {
            tags.push(Tag::Revenge);
        }
        if hometown && !tags.contains(&Tag::Hometown) {
            tags.push(Tag::Hometown);
        }
        // Loudness: the stakes test.
        let real = tags.iter().filter(|t| matches!(t, Tag::PlayoffSpot | Tag::Ranked)).count()
            + (tags.contains(&Tag::Rivalry) && (ranked(g.home).is_some() || ranked(g.away).is_some())) as usize
            + (tags.contains(&Tag::HotSeat) && tags.contains(&Tag::Rivalry)) as usize;
        // Story hooks (a player facing his old team, a coach's return, a
        // player at home, a record within reach) only colour the text: alone
        // they never lift a result into the inbox (N57, Cain: "No.").
        let story = |t: &Tag| matches!(t, Tag::Revenge | Tag::CoachReturn | Tag::Hometown | Tag::Milestone);
        let tagged = tags.iter().any(|t| !story(t));
        let stakes = real as f64;
        // The reasons, in plain words, for the result's text (part B 22).
        let mut why: Vec<&'static str> = match g.kind {
            GameKind::Title => vec!["the national title"],
            GameKind::Playoff(_) => vec!["a playoff game"],
            GameKind::ConferenceTitle => vec!["a conference title"],
            GameKind::Bowl(_) | GameKind::Celebration => vec!["a bowl game"],
            GameKind::Regular => Vec::new(),
        };
        for (t, reason) in [
            (Tag::Ranked, "both ranked"),
            (Tag::PlayoffSpot, "a playoff place at stake"),
            (Tag::Rivalry, "a rivalry"),
            (Tag::HotSeat, "a coach's job on the line"),
            (Tag::Revenge, "a player facing his old team"),
            (Tag::CoachReturn, "a coach facing his old team"),
            (Tag::Hometown, "a player at home"),
            (Tag::Milestone, "a record within reach"),
        ] {
            if tags.contains(&t) {
                why.push(reason);
            }
        }
        // Bowls by the bowl (part D 28): a major bowl is big, huge with a
        // stake; any other bowl medium, big with a stake.
        let major = g.name.is_some_and(|n| BOWLS.iter().any(|b| b.name == n && b.major));
        let loud = match g.kind {
            GameKind::Title => Loudness::Huge,
            GameKind::Playoff(_) if g.division == Division::FBS => Loudness::Huge,
            GameKind::Bowl(_) if major && stakes >= 1.0 => Loudness::Huge,
            GameKind::Bowl(_) if major => Loudness::Big,
            GameKind::Bowl(_) | GameKind::Celebration if stakes >= 1.0 => Loudness::Big,
            GameKind::Bowl(_) | GameKind::Celebration => Loudness::Medium,
            _ if stakes >= 2.0 => Loudness::Huge,
            _ if stakes >= 1.0 => Loudness::Big,
            _ if tagged => Loudness::Medium,
            _ => Loudness::Small,
        };
        // Each side's own stakes (T8.1, proposed, not confirmed): the
        // rivalry-week (or Army-Navy) game against its rival; any other rivalry with one more
        // stake; otherwise two of a ranked meeting, a playoff place, a
        // conference race between leaders, a last game that settles its
        // season, a coach on the hot seat late in the year. Postseason games
        // are huge for both.
        let rivalry_week = g.rivalry.is_some_and(|r| {
            use crate::calendar::data::RivalrySlot;
            matches!(crate::calendar::data::RIVALRIES[r].slot, RivalrySlot::RivalryWeek | RivalrySlot::ArmyNavy)
        });
        let fbs = g.division == Division::FBS;
        // Below the FBS the rivalry-week game is huge on its own: Harvard-
        // Yale is The Game whatever the standings.
        let mut huge_for = [rivalry_week && !fbs; 2];
        for (side, t) in [g.home, g.away].into_iter().enumerate() {
            let opp = g.opponent(t);
            let r = &cs.results[t];
            let leader = |x: usize| best.get(&x).is_some_and(|&b| cs.results[x].conf_losses <= b + 1);
            let contender = contends(cs, g.division, t);
            let race = g.conference && r.conf_wins + r.conf_losses >= 4 && leader(t) && leader(opp);
            // The last game decides what is left: in the FBS a sixth win for
            // a bowl, below it a team at the edge of the playoff field, or
            // two leaders of a league that crowns its champion on the table.
            let last = g.kind == GameKind::Regular && left[t] == 1;
            let bowl = fbs && last && r.wins == 5;
            let place =
                !fbs && last && r.games() >= 7 && division_poll_of(cs, g.division).is_some_and(|p| p.edge.contains(&t));
            let crown = !fbs && last && left[opp] == 1 && race;
            let job = tags.contains(&Tag::HotSeat) && super::staff::hot_seat::program_on(w, t) && r.games() >= 8;
            let n = tags.contains(&Tag::Ranked) as u32 + contender as u32 + race as u32 + bowl as u32 + job as u32;
            let rivalry = tags.contains(&Tag::Rivalry);
            // Rivalry week alone is not enough in the FBS (part D 26): it
            // needs one more real stake; a last game that settles the season
            // is huge on its own (part B 26).
            huge_for[side] |= rivalry && n >= 1
                || n >= 2
                || bowl
                || place
                || crown
                || g.kind != GameKind::Regular && loud == Loudness::Huge
                || matches!(g.kind, GameKind::Playoff(_));
            if huge_for[side] || loud >= Loudness::Big {
                for (on, reason) in [
                    (crown, "a conference title in the last game"),
                    (race && !crown, "a conference race between leaders"),
                    (bowl, "a sixth win for a bowl"),
                    (place && !tags.contains(&Tag::PlayoffSpot), "a playoff place in the last game"),
                    (contender && !place && !tags.contains(&Tag::PlayoffSpot), "playoff hopes"),
                ] {
                    if on && !why.contains(&reason) {
                        why.push(reason);
                    }
                }
            }
        }
        updates.push((k, tags, loud, huge_for, why));
    }
    (updates, notes)
}

/// A season line's value for a school record (A40), in `RECORD_STATS` order.
fn record_value(l: &Line, k: usize) -> f64 {
    match k {
        0 => l.pass_yds,
        1 => l.rush_yds,
        2 => l.rec_yds,
        _ => l.sacks,
    }
}

/// The season's lines set new school records (A40).
fn update_records(w: &mut World, year: i32) {
    let Some(cs) = w.college.as_ref() else { return };
    let mut broken: Vec<(usize, usize, f64, u32)> = Vec::new();
    for (&id, l) in &cs.lines {
        for (k, &(_, floor)) in super::program::RECORD_STATS.iter().enumerate() {
            let v = record_value(l, k);
            let best = w.programs[l.program].season_records[k].as_ref().map_or(floor, |r| r.value.max(floor));
            if v > best {
                broken.push((l.program, k, v, id));
            }
        }
    }
    // The best line per school and stat sets the record.
    broken.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(b.2.same_cmp(&a.2)).then(a.3.cmp(&b.3)));
    broken.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
    let names: HashMap<u32, String> = w
        .people
        .iter()
        .filter(|p| broken.iter().any(|b| b.3 == p.player.id))
        .map(|p| (p.player.id, p.name.clone()))
        .collect();
    let d = w.today;
    for (prog, k, v, id) in broken {
        let holder = names.get(&id).cloned().unwrap_or_else(|| "a former player".into());
        let had = w.programs[prog].season_records[k].is_some();
        if had && w.recording {
            let stat = super::program::RECORD_STATS[k].0;
            let text = format!(
                "{holder} finishes with {v:.0} {stat}, {} single-season record.",
                crate::text::with_article(&w.programs[prog].real_name)
            );
            let mut e = Event::new(d, CalLevel::College, Kind::News, Loudness::Small, text)
                .program(prog)
                .school_link(prog, &w.programs[prog].real_name);
            if names.contains_key(&id) {
                e = e.person(id, &holder);
            }
            w.calendar.post(e);
        }
        w.programs[prog].season_records[k] = Some(super::program::SeasonRecord { value: v, holder, year });
    }
}

// --- The end of the regular season ------------------------------------------------------

/// Whether a team in contention turns down its place in a Group of 6
/// title game against `opp` (2027 on, Cain 2026-12-10: "the playoff is a
/// better achievement for them than a weak league championship they often
/// already won recently before"). Its staff weighs its place and seed in
/// the committee's latest ranking against the game: a win keeps its place
/// as the champion's automatic bid and lifts it a place, a loss drops it
/// about six (proposed, not confirmed); a place in the field is worth 1, a
/// home first-round game 0.15 more, a bye 0.3 more, the title 0.2 (0.1 if
/// it won one in the last three seasons). A team the committee hasn't
/// ranked isn't in contention and plays.
fn declines_title_game(w: &World, cs: &CollegeSeason, t: usize, opp: usize, field: usize) -> bool {
    let Some(r) =
        cs.polls.iter().rev().find(|p| p.kind == PollKind::Cfp).and_then(|p| p.top.iter().position(|&x| x == t))
    else {
        return false;
    };
    let r = r + 1;
    let byes = w.rules.cfb_postseason.byes();
    // At large, two places go to champions ranked below the field (proposed).
    let at_large = field.saturating_sub(2);
    let worth = |rank: usize, champion: bool| -> f64 {
        if !champion && rank > at_large {
            return 0.0;
        }
        1.0 + if rank <= byes {
            0.3
        } else if rank <= 2 * byes {
            0.15
        } else {
            0.0
        }
    };
    let year = cs.year;
    let recent = w.programs[t].seasons.iter().any(|s| s.year >= year - 3 && s.conference_title);
    let title = if recent { 0.1 } else { 0.2 };
    let p = win_chance(cs.results[t].strength, cs.results[opp].strength, COLLEGE_SPREAD, 0.0);
    let play = p * (worth(r.saturating_sub(1).max(1), true) + title) + (1.0 - p) * worth(r + 6, false);
    worth(r, false) > play
}

/// The Sunday after a division's last regular-season Saturday: conference
/// title games are set (FBS, and the SWAC) by each league's own rules that
/// year (`league_rules`), conference titles without one are decided, and
/// every playoff field below the FBS is picked.
///
/// From 2027 the FBS has two such Sundays: the Group of 6 leagues that
/// keep a title game end their regular season a week early and set it
/// then (a team in playoff contention may turn its place down, the next
/// team in the standings playing instead, `declines_title_game`), and the
/// rest name their champions the Sunday after the regular season, which
/// is also Selection Day. A league without a title game crowns every team
/// sharing its best record (co-champions), and its tiebreak winner takes
/// the automatic bid.
pub(crate) fn regular_season_end(w: &mut World, division: Division) {
    if !w.college.as_ref().is_some_and(|cs| cs.started) {
        return;
    }
    // How each man played it, from his games.
    super::production::settle(w, Some(division));
    let Some(cs) = w.college.as_ref() else { return };
    let rank: HashMap<usize, usize> =
        ranking(w, division).into_iter().enumerate().map(|(k, (t, _))| (t, k + 1)).collect();
    let season = cs.year;
    let ccg_date = w.dates.conference_championships;
    let field = w.rules.cfp_teams as usize;
    // From 2027: the Group of 6 title games' Sunday comes first.
    let split = division == Division::FBS && w.rules.cfb_postseason == CfbPostseason::TwentyFourTeam;
    let early = split && w.today < w.dates.fbs_regular_end;
    let mut new_games = Vec::new();
    let mut titles: Vec<(Vec<usize>, usize)> = Vec::new();
    let mut declined: Vec<(usize, String)> = Vec::new();
    for (name, members) in &league_rules::leagues(w, division) {
        let race = league_rules::race(w, name, members, season);
        if split && early != race.game {
            continue;
        }
        let table = league_rules::Table::new(cs, name, members, &race, &rank);
        // Division winners or the top two, whichever the league plays (your
        // own team always takes its place until you turn it down,
        // `decline_title_game`).
        let declines = |t: usize, opp: usize| {
            let out = split && !w.runs_program(t) && declines_title_game(w, cs, t, opp, field);
            if out {
                declined.push((t, name.clone()));
            }
            out
        };
        if race.game
            && let Some((a, b)) = table.finalists(declines)
        {
            let mut g = Game::new(ccg_date, a, b, division, GameKind::ConferenceTitle);
            g.site = league_rules::title_site(name, season);
            g.conference = false;
            let code = w.states[w.programs[a].state].code.clone();
            g.kickoff = schedule::kickoff(&code, key_uniform(w.options.seed as u64 ^ 0xCC6, a as u64), true);
            g.name = None;
            new_games.push(g);
            continue;
        }
        let order = table.eligible(members);
        if let Some(&t) = order.first() {
            titles.push((table.co_champions(&order), t));
        }
    }
    let cs = w.college.as_mut().unwrap();
    for (champs, first) in titles {
        for t in champs {
            cs.results[t].conference_title = true;
        }
        cs.results[first].auto_bid = true;
    }
    cs.games.extend(new_games);
    cs.declined.extend(declined.iter().map(|d| d.0));
    for (t, conf) in declined {
        let name = w.programs[t].real_name.clone();
        let text = format!(
            "{name} turns down its place in the {conf} title game to protect its playoff place; the next team in the standings plays instead."
        );
        w.calendar
            .post(Event::new(w.today, CalLevel::College, Kind::News, Loudness::Medium, text).school_link(t, &name));
    }
    if division != Division::FBS {
        pick_division_playoff(w, division);
    }
}

/// Your team turns down its place in its Group of 6 title game (2027 on,
/// Cain 2026-12-10): the next team in the standings that hasn't turned it
/// down plays instead, and you can't win the league title or its automatic
/// bid. Returns the team that takes your place.
pub(crate) fn decline_title_game(w: &mut World, p: usize) -> Result<usize, String> {
    let cs = w.college.as_ref().ok_or("No college season.")?;
    let k = cs
        .games
        .iter()
        .position(|g| g.kind == GameKind::ConferenceTitle && g.played.is_none() && g.involves(p))
        .ok_or("There is no title game of yours to turn down.")?;
    if w.programs[p].division != Division::FBS || w.rules.cfb_postseason != CfbPostseason::TwentyFourTeam {
        return Err("Only a Group of 6 team can turn its title game down, from 2027.".into());
    }
    let division = w.programs[p].division;
    let conf = w.programs[p].conference.clone();
    let rank: HashMap<usize, usize> =
        ranking(w, division).into_iter().enumerate().map(|(k, (t, _))| (t, k + 1)).collect();
    let members: Vec<usize> = w
        .programs
        .iter()
        .filter(|q| q.division == division && q.conference == conf && !q.roster.is_empty() && q.fields_games(w.year))
        .map(|q| q.id)
        .collect();
    let race = league_rules::race(w, &conf, &members, cs.year);
    let table = league_rules::Table::new(cs, &conf, &members, &race, &rank);
    let next = table.next_up(p, cs.games[k].opponent(p)).ok_or("No other team is left to play it.")?;
    let name = w.programs[p].real_name.clone();
    let cs = w.college.as_mut().unwrap();
    let g = &mut cs.games[k];
    if g.home == p {
        g.home = next;
    } else {
        g.away = next;
    }
    cs.declined.push(p);
    let text = format!(
        "{name} turns down its place in the {conf} title game to protect its playoff place; {} plays instead.",
        w.programs[next].real_name
    );
    w.calendar.post(Event::new(w.today, CalLevel::College, Kind::News, Loudness::Medium, text).school_link(p, &name));
    Ok(next)
}

/// Whether your team may still turn down its title game, and your staff's
/// read of it (2027 on): `Some(true)` when the staff would turn it down.
pub(crate) fn title_game_choice(w: &World, p: usize) -> Option<bool> {
    let cs = w.college.as_ref()?;
    if w.rules.cfb_postseason != CfbPostseason::TwentyFourTeam || w.programs[p].division != Division::FBS {
        return None;
    }
    let g = cs.games.iter().find(|g| g.kind == GameKind::ConferenceTitle && g.played.is_none() && g.involves(p))?;
    let opp = g.opponent(p);
    let in_contention = cs.polls.iter().rev().find(|q| q.kind == PollKind::Cfp).is_some_and(|q| q.top.contains(&p));
    in_contention.then(|| declines_title_game(w, cs, p, opp, w.rules.cfp_teams as usize))
}

/// A division's national playoff field below the FBS in one season, from
/// the committee's order (`order`, best first): every league champion with
/// an automatic place (`calendar::rules::automatic_bid`, holding its
/// league's bid by `champion`) first, then the best of the rest, seeded in
/// the committee's order. `banned` teams can't play; leagues that sit out
/// (`rules::sits_out`) and California's junior colleges, who play for their
/// own state title (`cccaa_field`), aren't in it. Selection Sunday and the
/// preseason odds (`power::odds`) both read it.
pub(crate) fn division_field<'a>(
    division: Division,
    season: i32,
    order: &[usize],
    champion: impl Fn(usize) -> bool,
    banned: impl Fn(usize) -> bool,
    conf: impl Fn(usize) -> &'a str,
) -> Vec<usize> {
    use crate::calendar::rules::{automatic_bid, cccaa_region, naia_rank_bar, playoff_teams, sits_out};
    let n = playoff_teams(division, season);
    let order: Vec<usize> =
        order.iter().copied().filter(|&t| !(division == Division::JUCO && cccaa_region(conf(t)).is_some())).collect();
    let mut members: HashMap<&str, usize> = HashMap::new();
    for &t in &order {
        *members.entry(conf(t)).or_default() += 1;
    }
    let out = |t: usize| banned(t) || sits_out(division, conf(t), champion(t), season);
    let bar = if division == Division::NAIA { naia_rank_bar(season) } else { None };
    let mut field: Vec<usize> = Vec::new();
    for (k, &t) in order.iter().enumerate() {
        if field.len() >= n {
            break;
        }
        if champion(t)
            && !out(t)
            && automatic_bid(division, conf(t), members[conf(t)], season)
            && bar.is_none_or(|b| k < b)
        {
            field.push(t);
        }
    }
    for &t in &order {
        if field.len() >= n {
            break;
        }
        if !out(t) && !field.contains(&t) {
            field.push(t);
        }
    }
    let at: HashMap<usize, usize> = order.iter().enumerate().map(|(k, &t)| (t, k)).collect();
    field.sort_by_key(|t| at[t]);
    field
}

/// California's community college playoffs (`rules::CCCAA_TEAMS`): the four
/// best of the north's leagues and the four best of the south's in the
/// committee's order, each region's bracket 1 v 4 and 2 v 3, the regional
/// winners meeting for the state title. Returns the bracket's slots, north
/// then south; empty when a region can't fill its four.
pub(crate) fn cccaa_field<'a>(
    order: &[usize],
    banned: impl Fn(usize) -> bool,
    conf: impl Fn(usize) -> &'a str,
) -> Vec<usize> {
    use crate::calendar::rules::{CCCAA_TEAMS, cccaa_region};
    let per = CCCAA_TEAMS / 2;
    let region = |north: bool| -> Vec<usize> {
        order.iter().copied().filter(|&t| !banned(t) && cccaa_region(conf(t)) == Some(north)).take(per).collect()
    };
    let (n, s) = (region(true), region(false));
    if n.len() < per || s.len() < per {
        return Vec::new();
    }
    vec![n[0], n[3], n[1], n[2], s[0], s[3], s[1], s[2]]
}

/// The Saturdays a division's playoff rounds are played on, the last its
/// title game's day. Division III and the NAIA play on Division II's
/// weekends; Division III's 40-team field (2024 on) adds a sixth round, the
/// Stagg Bowl on the first Sunday of January (5 January 2025, 4 January
/// 2026). Junior colleges: the NJCAA's semifinals a week before its title
/// game; California's regional semifinals, regional finals and state title
/// on the three Saturdays from the week before.
pub(crate) fn division_rounds(y: &crate::calendar::YearDates, division: Division, state: bool) -> Vec<Date> {
    match division {
        Division::FCS => y.fcs_rounds.clone(),
        Division::D2 | Division::NAIA => y.d2_rounds.clone(),
        Division::D3 => {
            let mut r = y.d2_rounds.clone();
            if crate::calendar::rules::playoff_teams(Division::D3, y.season) > 32 {
                r.push(Date::ymd(y.season + 1, 1, 1).on_or_after(crate::calendar::Weekday::Sun));
            }
            r
        }
        _ if state => vec![y.juco_title.add(-7), y.juco_title, y.juco_title.add(7)],
        _ => vec![y.juco_title.add(-7), y.juco_title],
    }
}

/// The FCS, Division II, Division III, NAIA and junior college playoff
/// fields (`division_field`), and California's community college bracket.
fn pick_division_playoff(w: &mut World, division: Division) {
    let order: Vec<usize> = ranking(w, division).into_iter().map(|x| x.0).collect();
    let cs = w.college.as_ref().unwrap();
    let season = cs.year;
    let conf = |t: usize| w.programs[t].conference.as_str();
    let seeds = division_field(division, season, &order, |t| cs.results[t].auto_bid, |t| cs.banned[t], conf);
    let state = if division == Division::JUCO { cccaa_field(&order, |t| cs.banned[t], conf) } else { Vec::new() };
    let last = division_poll(w, division, &order, seeds.clone(), |t| cs.results[t].auto_bid);
    let y = &w.dates;
    if seeds.len() >= 2 {
        let rounds_needed = seeds.len().next_power_of_two().trailing_zeros() as usize;
        let all = division_rounds(y, division, false);
        let dates: Vec<Vec<Date>> = all[all.len().saturating_sub(rounds_needed)..].iter().map(|&d| vec![d]).collect();
        let neutral_from = dates.len() - 1;
        let text = format!(
            "The {} playoff field is set: {} teams, top seed {}.",
            division.name(),
            seeds.len(),
            w.programs[seeds[0]].real_name
        );
        let top = seeds[0];
        w.calendar.post(
            Event::new(w.today, CalLevel::College, Kind::Date, Loudness::Small, text)
                .school_link(top, &w.programs[top].real_name),
        );
        let b = Bracket::new(division, &seeds, dates, neutral_from);
        w.college.as_mut().unwrap().brackets.push(b);
    }
    if !state.is_empty() {
        let dates: Vec<Vec<Date>> = division_rounds(y, division, true).into_iter().map(|d| vec![d]).collect();
        let text = format!(
            "California's community college playoffs are set: {} and {} top the north and south brackets for the state title.",
            w.programs[state[0]].real_name, w.programs[state[4]].real_name
        );
        let top = state[0];
        w.calendar.post(
            Event::new(w.today, CalLevel::College, Kind::Date, Loudness::Small, text)
                .school_link(top, &w.programs[top].real_name),
        );
        let b = Bracket::state(division, &state, dates);
        w.college.as_mut().unwrap().brackets.push(b);
    }
    post_division_poll(w, last);
    advance_brackets(w);
}

/// A title game outside a bracket (the BCS era's No. 1 against No. 2)
/// crowns its winner when it is played; a bracket crowns its own champion
/// as it advances.
fn crown_title_game(cs: &mut CollegeSeason, k: usize) {
    let g = &cs.games[k];
    if g.kind != GameKind::Title || cs.brackets.iter().any(|b| b.pending.contains(&k)) {
        return;
    }
    let Some(home_won) = g.home_won() else { return };
    let (winner, division) = (if home_won { g.home } else { g.away }, g.division);
    cs.champions[division as usize] = Some(winner);
    cs.results[winner].national_title = true;
}

/// Creates each bracket's next round once the last one is played.
pub(crate) fn advance_brackets(w: &mut World) {
    let Some(cs) = w.college.as_mut() else { return };
    let mut new_games: Vec<(usize, Game)> = Vec::new();
    let mut crowned: Vec<(Division, usize)> = Vec::new();
    let mut state_champs: Vec<usize> = Vec::new();
    for (bi, b) in cs.brackets.iter_mut().enumerate() {
        if b.champion.is_some() {
            continue;
        }
        // Wait for the round in play.
        if !b.pending.is_empty() {
            if b.pending.iter().any(|&k| cs.games.get(k).is_none_or(|g| g.played.is_none())) {
                continue;
            }
            let mut next = Vec::with_capacity(b.slots.len() / 2);
            let mut gi = 0;
            for pair in b.slots.chunks(2) {
                match (pair[0], pair[1]) {
                    (Some(_), Some(_)) => {
                        let g = &cs.games[b.pending[gi]];
                        gi += 1;
                        let won = g.home_won().unwrap_or(true);
                        next.push(Some(if won { g.home } else { g.away }));
                    }
                    (Some(a), None) | (None, Some(a)) => next.push(Some(a)),
                    (None, None) => next.push(None),
                }
            }
            b.slots = next;
            b.pending.clear();
            b.round += 1;
        }
        if b.slots.len() == 1 {
            if let Some(c) = b.slots[0] {
                b.champion = Some(c);
                if b.state {
                    state_champs.push(c);
                } else {
                    crowned.push((b.division, c));
                }
            }
            continue;
        }
        let mut gi = 0;
        let chunks: Vec<(Option<usize>, Option<usize>)> = b.slots.chunks(2).map(|c| (c[0], c[1])).collect();
        for (x, y) in chunks {
            let (Some(x), Some(y)) = (x, y) else { continue };
            // The higher seed hosts until the neutral rounds.
            let (home, away) =
                if b.seed.get(&x).unwrap_or(&99) <= b.seed.get(&y).unwrap_or(&99) { (x, y) } else { (y, x) };
            // The round's day, name and site, the same the bracket page
            // shows before the teams are known.
            let berth = b.berth(b.slots.len(), gi, cs.year);
            let mut g = Game::new(berth.date.unwrap_or(w.today.add(7)), home, away, b.division, berth.kind);
            g.kickoff = berth.kickoff;
            g.name = berth.name;
            g.site = berth.site;
            new_games.push((bi, g));
            gi += 1;
        }
    }
    for (bi, g) in new_games {
        cs.games.push(g);
        let k = cs.games.len() - 1;
        cs.brackets[bi].pending.push(k);
        cs.bowl_teams.insert(cs.games[k].home);
        cs.bowl_teams.insert(cs.games[k].away);
    }
    for (d, c) in crowned {
        cs.champions[d as usize] = Some(c);
        cs.results[c].national_title = true;
    }
    for c in state_champs {
        let name = w.programs[c].real_name.clone();
        let text = format!("{name} wins the California community college state title.");
        w.calendar
            .post(Event::new(w.today, CalLevel::College, Kind::News, Loudness::Medium, text).school_link(c, &name));
    }
}

/// Where a neutral playoff game is played.
pub(crate) fn neutral_site(name: Option<&'static str>, division: Division, season: i32) -> Site {
    if let Some(n) = name
        && let Some(b) = BOWLS.iter().find(|b| b.name == n)
    {
        return Site { state: geo::state_index(b.state).unwrap_or(0), town: b.town, indoor: b.indoor };
    }
    let s = |code: &str, town: &'static str, indoor: bool| Site {
        state: geo::state_index(code).unwrap_or(0),
        town,
        indoor,
    };
    match division {
        // Title game sites rotate; recent and coming ones.
        Division::FBS => match season.rem_euclid(6) {
            0 => s("TX", "Houston", true),
            1 => s("GA", "Atlanta", true),
            2 => s("FL", "Miami Gardens", false),
            3 => s("CA", "Santa Clara", false),
            4 => s("NV", "Las Vegas", true),
            _ => s("LA", "New Orleans", true),
        },
        Division::FCS => {
            if season >= 2026 {
                s("TN", "Nashville", false)
            } else {
                s("TX", "Frisco", false)
            }
        }
        Division::D2 => s("TX", "McKinney", false),
        Division::JUCO => s("TX", "Wichita Falls", false),
        // The Stagg Bowl (from memory, to verify): Phenix City 1985-89,
        // Bradenton 1990-92, Salem 1993-2017 and from 2023, Shenandoah
        // 2018-19, Canton 2021-22.
        Division::D3 => match season {
            ..=1989 => s("AL", "Phenix City", false),
            1990..=1992 => s("FL", "Bradenton", false),
            2018 | 2019 => s("TX", "Shenandoah", false),
            2021 | 2022 => s("OH", "Canton", false),
            _ => s("VA", "Salem", false),
        },
        // The NAIA final (from memory, to verify): Rome, Georgia 2008-13,
        // Daytona Beach from 2014, Savannah, Tennessee before.
        Division::NAIA => match season {
            ..=2007 => s("TN", "Savannah", false),
            2008..=2013 => s("GA", "Rome", false),
            _ => s("FL", "Daytona Beach", false),
        },
    }
}

// --- Selection day (A19, A20) -------------------------------------------------------------

/// The 24-team playoff's field (2027 on): the champion of each Power 4
/// league and the best-ranked Group of 6 champion (`auto` marks a league's
/// one champion), then the best-ranked of the rest to `n`, in `pool`'s
/// order (the committee's ranking), which is the seeding.
pub(crate) fn playoff_field<'a>(
    pool: &[usize],
    n: usize,
    auto: impl Fn(usize) -> bool,
    conf: impl Fn(usize) -> &'a str,
) -> Vec<usize> {
    use crate::calendar::rules::power_four;
    let mut field: Vec<usize> = pool.iter().copied().filter(|&t| auto(t) && power_four(conf(t))).collect();
    if let Some(g6) =
        pool.iter().copied().find(|&t| auto(t) && !power_four(conf(t)) && !conf(t).contains("Independent"))
    {
        field.push(g6);
    }
    field.truncate(n);
    for &t in pool {
        if field.len() >= n {
            break;
        }
        if !field.contains(&t) {
            field.push(t);
        }
    }
    let at: HashMap<usize, usize> = pool.iter().enumerate().map(|(k, &t)| (t, k)).collect();
    field.sort_by_key(|t| at[t]);
    field
}

/// Where a playoff seed sits: a bye, a home first-round game, or a road
/// one (the 12-team playoff's 1-4, 5-8 and 9-12; the 24-team playoff's
/// 1-8, 9-16 and 17-24).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Band {
    Bye,
    Home,
    Road,
}

impl Band {
    /// The band of `seed` in a field with `byes` byes (none: every seed
    /// plays its first game away from home or at a bowl, `Road`).
    pub(crate) fn of(seed: usize, byes: usize) -> Band {
        if byes == 0 {
            Band::Road
        } else if seed <= byes {
            Band::Bye
        } else if seed <= 2 * byes {
            Band::Home
        } else {
            Band::Road
        }
    }
}

/// A team's seed in this season's FBS playoff, if it is in it.
pub(crate) fn cfp_seed(cs: &CollegeSeason, t: usize) -> Option<usize> {
    cs.brackets.iter().find(|b| b.division == Division::FBS).and_then(|b| b.seed.get(&t).copied())
}

/// The New Year's Six bowls hosting the semifinals in a playoff season (a
/// three-year rotation).
fn semifinal_bowls(season: i32) -> [&'static str; 2] {
    match (season - 2014).rem_euclid(3) {
        0 => ["Rose Bowl", "Sugar Bowl"],
        1 => ["Orange Bowl", "Cotton Bowl"],
        _ => ["Fiesta Bowl", "Peach Bowl"],
    }
}

/// Selection day, the Sunday after the conference title games: the playoff
/// or the BCS pairing by era, every bowl under its tie-ins, and bowl
/// practice starts.
pub(crate) fn selection_day(w: &mut World) {
    let Some(cs) = w.college.as_ref() else { return };
    if !cs.started {
        return;
    }
    let season = cs.year;
    let rules = w.rules.clone();
    let y = w.dates.clone();
    let ranked: Vec<usize> = selection_order(w);
    let pos: HashMap<usize, usize> = ranked.iter().enumerate().map(|(k, &t)| (t, k)).collect();
    let cs = w.college.as_ref().unwrap();
    let eligible = |t: usize| !cs.banned[t];
    let mut taken: HashSet<usize> = HashSet::new();
    let mut games: Vec<Game> = Vec::new();
    let mut brackets: Vec<Bracket> = Vec::new();
    let fbs = Division::FBS;
    let bowl_idx = |name: &str| BOWLS.iter().position(|b| b.name == name);
    let jan1 = Date::ymd(season + 1, 1, 1);
    let mut used_bowls: HashSet<&'static str> = HashSet::new();
    let site_of = |name: &str| {
        let b = &BOWLS[bowl_idx(name).unwrap()];
        Site { state: geo::state_index(b.state).unwrap_or(0), town: b.town, indoor: b.indoor }
    };
    let mk_bowl = |name: &'static str, a: usize, b: usize, date: Date| -> Game {
        let (home, away) = if pos.get(&a).unwrap_or(&999) <= pos.get(&b).unwrap_or(&999) { (a, b) } else { (b, a) };
        let mut g = Game::new(date, home, away, fbs, GameKind::Bowl(bowl_idx(name).unwrap()));
        g.name = Some(name);
        g.site = Some(site_of(name));
        g.kickoff = (16, 0);
        g
    };
    match rules.cfb_postseason {
        CfbPostseason::PollsOnly => {
            // The Bowl Alliance: #1 against #2 unless one is bound to the Rose.
            let rose_bound = |t: usize| matches!(w.programs[t].conference.as_str(), "Big Ten" | "Pac-12");
            if let (Some(&a), Some(&b)) = (ranked.first(), ranked.get(1))
                && !rose_bound(a)
                && !rose_bound(b)
            {
                games.push(mk_bowl("Fiesta Bowl", a, b, Date::ymd(season + 1, 1, 2)));
                taken.insert(a);
                taken.insert(b);
                used_bowls.insert("Fiesta Bowl");
            }
        }
        CfbPostseason::Bcs => {
            // The BCS title game: #1 against #2.
            if let (Some(&a), Some(&b)) = (ranked.first(), ranked.get(1)) {
                let host = if season <= 2005 {
                    Some(["Fiesta Bowl", "Sugar Bowl", "Orange Bowl", "Rose Bowl"][((season - 1998) % 4) as usize])
                } else {
                    None
                };
                let mut g = Game::new(y.title_game, a, b, fbs, GameKind::Title);
                g.site = Some(match host {
                    Some(h) => site_of(h),
                    None => neutral_site(None, fbs, season),
                });
                g.name = Some(host.unwrap_or("BCS National Championship"));
                g.kickoff = (20, 0);
                if let Some(h) = host {
                    used_bowls.insert(h);
                }
                games.push(g);
                taken.insert(a);
                taken.insert(b);
            }
        }
        CfbPostseason::FourTeam | CfbPostseason::TwelveTeam | CfbPostseason::TwentyFourTeam => {
            let n = rules.cfp_teams.max(4) as usize;
            let pool: Vec<usize> = if rules.breakaway {
                ranked
                    .iter()
                    .copied()
                    .filter(|&t| eligible(t) && matches!(w.programs[t].conference.as_str(), "SEC" | "Big Ten"))
                    .collect()
            } else {
                ranked.iter().copied().filter(|&t| eligible(t)).collect()
            };
            let mut field: Vec<usize> = Vec::new();
            if rules.cfb_postseason == CfbPostseason::TwentyFourTeam {
                // The four Power 4 champions and the best-ranked Group of 6
                // champion, then the 19 best of the rest, seeded straight
                // by the committee's ranking.
                field = playoff_field(&pool, n, |t| cs.results[t].auto_bid, |t| &w.programs[t].conference);
            } else if n >= 12 {
                // The five best-ranked conference champions get in.
                let champs: Vec<usize> = pool.iter().copied().filter(|&t| cs.results[t].auto_bid).take(5).collect();
                field.extend(&champs);
                for &t in &pool {
                    if field.len() >= n {
                        break;
                    }
                    if !field.contains(&t) {
                        field.push(t);
                    }
                }
                field.sort_by_key(|t| pos[t]);
                // 2024: the four best champions got the byes.
                if season == 2024 {
                    let mut top: Vec<usize> = champs.iter().copied().take(4).collect();
                    top.sort_by_key(|t| pos[t]);
                    let rest: Vec<usize> = field.iter().copied().filter(|t| !top.contains(t)).collect();
                    field = top.into_iter().chain(rest).collect();
                }
                // 2026: Notre Dame is in if the committee ranks it in the top
                // 12 (its deal for the last 12-team season), in place of the
                // lowest-ranked team that isn't a champion.
                if season == 2026
                    && let Some(nd) = pool.iter().copied().find(|&t| w.programs[t].real_name == "Notre Dame")
                    && pos[&nd] < 12
                    && !field.contains(&nd)
                    && let Some(out) = field.iter().copied().rev().find(|&t| !champs.contains(&t))
                {
                    field.retain(|&t| t != out);
                    field.push(nd);
                    field.sort_by_key(|t| pos[t]);
                }
            } else {
                field = pool.into_iter().take(n).collect();
            }
            // A bracket needs two teams (tiny test worlds can have fewer).
            if field.len() >= 2 {
                let semis = semifinal_bowls(season);
                let all6 = ["Rose Bowl", "Sugar Bowl", "Orange Bowl", "Cotton Bowl", "Fiesta Bowl", "Peach Bowl"];
                let qf: Vec<&'static str> = all6.iter().copied().filter(|b| !semis.contains(b)).collect();
                let mut dates: Vec<Vec<Date>> = Vec::new();
                let mut names: Vec<Vec<&'static str>> = Vec::new();
                let size = field.len().next_power_of_two();
                let rounds = size.trailing_zeros() as usize;
                // Every day of a round's span hosts games (the 24-team
                // playoff's first two rounds run Thursday to Saturday).
                let days = |(a, b): (Date, Date)| -> Vec<Date> { (0..=(b.0 - a.0).max(0)).map(|k| a.add(k)).collect() };
                let early = rounds.saturating_sub(3);
                for r in 0..rounds {
                    let left = rounds - r;
                    match left {
                        1 => {
                            dates.push(vec![y.title_game]);
                            names.push(vec!["CFP National Championship"]);
                        }
                        2 => {
                            dates.push(vec![y.cfp_semifinals.0, y.cfp_semifinals.1]);
                            names.push(semis.to_vec());
                        }
                        3 => {
                            dates.push(vec![y.cfp_quarterfinals.0, y.cfp_quarterfinals.1]);
                            names.push(qf.clone());
                        }
                        _ => {
                            let span =
                                if early >= 2 && r + 1 == early { y.cfp_second_round } else { y.cfp_first_round };
                            dates.push(days(span));
                            names.push(Vec::new());
                        }
                    }
                }
                let neutral_from = rounds.saturating_sub(3).min(rounds - 1);
                let mut b = Bracket::new(fbs, &field, dates, if size <= 4 { 0 } else { neutral_from });
                b.names = names;
                for &t in &field {
                    taken.insert(t);
                }
                for n in semis.iter().chain(if size > 4 { qf.iter() } else { [].iter() }) {
                    used_bowls.insert(n);
                }
                brackets.push(b);
            }
        }
    }
    // The other bowls, each in its turn, with their leagues' teams (`bowls`).
    let open: Vec<usize> =
        (0..BOWLS.len()).filter(|&k| BOWLS[k].first <= season && !used_bowls.contains(BOWLS[k].name)).collect();
    let draw = super::bowls::Draw::new(w, cs, &ranked, &pos);
    games.extend(super::bowls::games(&draw, &open, &mut taken, |k, a, b| {
        let bw = &BOWLS[k];
        let date = match bw.day {
            Some(d) => y.bowl_season.0.add(d),
            None if bw.name == "Rose Bowl" || bw.name == "Sugar Bowl" => jan1,
            None => jan1.add(-1),
        };
        mk_bowl(bw.name, a, b, date)
    }));
    // The Celebration Bowl: SWAC and MEAC champions (FCS, since 2015).
    if season >= CELEBRATION_BOWL.2 {
        let fcs_champ = |conf: &str| {
            w.programs
                .iter()
                .filter(|p| p.division == Division::FCS && p.conference == conf)
                .map(|p| p.id)
                .find(|&t| cs.results[t].auto_bid)
        };
        if let (Some(a), Some(b)) = (fcs_champ("SWAC"), fcs_champ("MEAC")) {
            let mut g = Game::new(y.bowl_season.0, a, b, Division::FCS, GameKind::Celebration);
            g.name = Some(CELEBRATION_BOWL.0);
            g.site = Some(Site { state: geo::state_index("GA").unwrap_or(0), town: CELEBRATION_BOWL.1, indoor: true });
            g.kickoff = (12, 0);
            games.push(g);
        }
    }
    let n_bowls = games.iter().filter(|g| matches!(g.kind, GameKind::Bowl(_))).count();
    // The seeds with a bye (the top four before 2024), in seed order.
    let byes = rules.cfb_postseason.byes().max(4);
    let top: Vec<usize> = brackets.first().map_or(Vec::new(), |b| {
        let mut top: Vec<(usize, usize)> = b.seed.iter().filter(|(_, s)| **s <= byes).map(|(&t, &s)| (s, t)).collect();
        top.sort();
        top.into_iter().map(|(_, t)| t).collect()
    });
    let field_text = brackets.first().map_or(String::new(), |b| {
        let teams: Vec<&str> = top.iter().map(|&t| w.programs[t].real_name.as_str()).collect();
        format!(" The playoff field is set ({} teams; top seeds {}).", b.seed.len(), teams.join(", "))
    });
    // Nothing to announce while the world spins up and rosters fill.
    if n_bowls > 0 || !brackets.is_empty() {
        let text = format!("Selection day: {n_bowls} bowls filled.{field_text}");
        let mut e = Event::new(w.today, CalLevel::College, Kind::Date, Loudness::Big, text);
        // Linked in the line's own order, so a name inside an earlier one is
        // already taken: "Texas" after "Texas A&M" links the second (the
        // seeds' map order once let "Texas" take "Texas A&M"'s place, a
        // different link on every run of one seed).
        for &t in &top {
            e = e.school_link(t, &w.programs[t].real_name);
        }
        w.calendar.post(e);
    }
    // The committee's reason, when it is a lost quarterback.
    let field: Vec<usize> = brackets.first().map_or(Vec::new(), |b| b.seed.keys().copied().collect());
    if !field.is_empty()
        && let Some((t, id)) = super::polls::snubbed_for_qb(w, &ranked, &field, 4)
        && let Some(i) = super::folk::person(w, id)
    {
        let (name, qb) = (w.programs[t].real_name.clone(), w.people[i].name.clone());
        let r = &w.college.as_ref().unwrap().results[t];
        let text = format!(
            "{name} ({}-{}) misses the playoff: the committee weighed the loss of its quarterback, {qb}.",
            r.wins, r.losses
        );
        w.calendar.post(
            Event::new(w.today, CalLevel::College, Kind::News, Loudness::Medium, text)
                .program(t)
                .person(id, &qb)
                .school_link(t, &name),
        );
    }
    let cs = w.college.as_mut().unwrap();
    for g in games {
        cs.bowl_teams.insert(g.home);
        cs.bowl_teams.insert(g.away);
        cs.games.push(g);
    }
    cs.brackets.extend(brackets);
    advance_brackets(w);
}

/// Whether this season is a player's last in college: the season in play
/// counts (unless January 2 settles otherwise), so his seasons (four, five
/// at Division I from 2026-27) or his five-year clock end it.
pub(crate) fn last_season(p: &super::Person, division: Division, season: i32) -> bool {
    let limit = super::eligibility::seasons_allowed(season, division);
    p.college_seasons + p.cal.count_pending as u32 >= limit || season >= super::eligibility::clock_last(p)
}

/// Whether a player has no season left after `season` (the portal's check,
/// lane 10): the season in play counts, read against next season's rules
/// (a 2025 senior inside his five years gets a fifth under five-in-five).
pub(crate) fn no_season_left(p: &super::Person, division: Division, season: i32) -> bool {
    super::eligibility::seasons_after(p, division, season) == 0
}

/// How common sitting out a bowl was: nobody before Christian McCaffrey and
/// Leonard Fournette made it news in December 2016, then more every year to
/// dozens a December from 2020 (proposed, not confirmed: the shares of the
/// full rates below).
fn opt_out_era(season: i32) -> f64 {
    match season {
        ..=2015 => 0.002,
        2016 => 0.05,
        2017 => 0.15,
        2018 => 0.3,
        2019 => 0.45,
        2020 | 2021 => 0.8,
        _ => 1.0,
    }
}

/// The share of men who skip a bowl by their round in the class that is
/// leaving (`leaving_rounds`), first to seventh, and the undrafted within half a draft of it. Real lists run
/// down the whole board: nearly every first-rounder, half of day two, a
/// third of the fourth round, and later men with a pro day to train for.
/// Before 2026-12-25 nobody read past round 3 could sit out, which left 8 to
/// 17 a year where the lists name dozens. Proposed, not confirmed.
const OPT_OUT: [f64; 8] = [0.85, 0.62, 0.5, 0.36, 0.28, 0.18, 0.12, 0.05];
/// One of the big bowls holds a few more.
const OPT_OUT_MAJOR: f64 = 0.75;

/// The full-era chance a man read in `round` skips his first postseason
/// game; 8 is an undrafted read the clubs would still call.
pub(crate) fn opt_out_base(kind: GameKind, major: bool, round: u32) -> f64 {
    match (kind, round) {
        (GameKind::Playoff(_) | GameKind::Title, 1) => 0.03,
        (GameKind::Playoff(_) | GameKind::Title, 2 | 3) => 0.005,
        (GameKind::Playoff(_) | GameKind::Title, _) => 0.0,
        (_, r) => OPT_OUT[(r.clamp(1, 8) - 1) as usize] * if major { OPT_OUT_MAJOR } else { 1.0 },
    }
}

/// The round each man leaving college is read in among the men who are really
/// leaving: no season left, or a plan to declare. The December read ranks
/// everyone who could enter, so juniors who stay in school push the seniors
/// behind them down a round or two, and nearly half the men it reads in
/// rounds 4 to 7 are not coming out. His agent counts only the class he will
/// be drafted in, as the public does once the deadline has passed
/// (`recruiting::class_is_set`). 8 is an undrafted read within half a draft
/// of the last pick, the men clubs sign in May; anyone further down is left
/// out.
pub(crate) fn leaving_rounds(w: &World, season: i32) -> HashMap<usize, u32> {
    let mut men: Vec<(f64, u32, usize)> = w
        .people
        .iter()
        .enumerate()
        .filter(|(_, p)| p.stage == Stage::College)
        .filter_map(|(i, p)| {
            let (c, read) = (p.college?, p.cal.draft_read?);
            let leaves = p.cal.declare_plan == Some(true) || no_season_left(p, w.programs[c].division, season);
            leaves.then_some((read.score, p.player.id, i))
        })
        .collect();
    men.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let slots = super::recruiting::read_slots(w);
    men.into_iter()
        .take(slots * 3 / 2)
        .enumerate()
        .map(|(k, (_, _, i))| (i, if k < slots { crate::career::draft_round(k as u32 + 1, slots as u32) } else { 8 }))
        .collect()
}

/// Bowl opt-outs (topic 3.2): players headed to the draft skip bowls, rarely
/// playoff games, from their draft read, personality and what is at stake.
/// Only players done with college opt out: a man with no season left, or
/// one whose plan is to declare, who declares with it. Selection Day's
/// afternoon runs it, once the bowls are set and this December's reads are
/// in (from 2027 both come that same Sunday). Proposed, not confirmed: the
/// chances (`OPT_OUT`, `opt_out_era`).
pub(crate) fn opt_outs(w: &mut World) {
    let Some(cs) = w.college.as_ref().filter(|cs| cs.started) else { return };
    let season = cs.year;
    let era = opt_out_era(season);
    // Each bowl team's first postseason game, and its day.
    let mut first: HashMap<usize, (GameKind, bool, Date)> = HashMap::new();
    let mut later: Vec<&super::schedule::Game> =
        cs.games.iter().filter(|g| g.played.is_none() && g.kind != GameKind::Regular).collect();
    later.sort_by_key(|g| g.date);
    for g in later {
        let major = g.name.is_some_and(|n| BOWLS.iter().any(|b| b.name == n && b.major));
        for t in [g.home, g.away] {
            first.entry(t).or_insert((g.kind, major, g.date));
        }
    }
    let seed = w.options.seed as u64 ^ ((season as u64) << 20) ^ 0x0F70;
    let rounds = leaving_rounds(w, season);
    let mut outs: Vec<(usize, Date, Date)> = Vec::new();
    for (i, p) in w.people.iter().enumerate() {
        if p.stage != Stage::College {
            continue;
        }
        let Some(c) = p.college else { continue };
        let Some(&(kind, major, game_day)) = first.get(&c) else { continue };
        // Only a man on his way out: a senior who has another season under
        // the new rules decides like anyone with one left.
        let Some(&round) = rounds.get(&i) else { continue };
        let base = opt_out_base(kind, major, round);
        if base == 0.0 {
            continue;
        }
        let pers = &p.player.personality;
        let lean = 1.0 - 0.05 * (pers.love_of_game - 10.0) - 0.03 * (pers.competitiveness - 10.0)
            + 0.4 * (p.family.decider_wants.money - 0.25);
        let chance = clamp(base * era * lean, 0.0, 0.95);
        if key_uniform(seed, p.player.id as u64) < chance {
            // His own day to say so (part D 16): from the day after the
            // bowl draw to three days before the game, most in the first weeks.
            let span = (w.today.days_to(game_day) - 3).max(0) as f64;
            let u = key_uniform(seed ^ 0xDA7E, p.player.id as u64);
            let day = w.today.add(1 + (span * u.same_powf(1.5)).floor() as i32);
            outs.push((i, day, game_day));
        }
    }
    // Your own men come to you first (`bowl_talk`).
    let mine = super::bowl_talk::talks_first(w);
    let (ask, outs): (Vec<_>, Vec<_>) = outs.into_iter().partition(|x| mine.is_some() && w.people[x.0].college == mine);
    for (i, date, _) in outs {
        skips_bowl(w, i, date);
    }
    super::bowl_talk::ask(w, ask);
}

/// He sits out what is left of the season to get ready for the draft, and
/// says so on `date`.
pub(crate) fn skips_bowl(w: &mut World, i: usize, date: Date) {
    let Some(cs) = w.college.as_ref() else { return };
    let p = &w.people[i];
    let Some(c) = p.college else { return };
    let senior = no_season_left(p, w.programs[c].division, cs.year);
    let next = cs.games.iter().filter(|g| g.played.is_none() && g.kind != GameKind::Regular && g.involves(c));
    let game = match next.min_by_key(|g| g.date).map(|g| g.kind) {
        Some(GameKind::Playoff(_) | GameKind::Title) => "the playoff",
        _ => "his bowl game",
    };
    let why = if senior { "to prepare for the draft" } else { "to enter the NFL draft" };
    let note = format!("Opted out of {game} at {} {why}.", p.row_age());
    let (id, name) = (p.player.id, p.name.clone());
    w.people[i].note(note);
    w.people[i].cal.opted_out = true;
    w.people[i].cal.opt_out_on = Some(date);
    w.log.opt_outs += 1;
    let loud =
        if w.people[i].cal.draft_read.is_some_and(|r| r.round == 1) { Loudness::Medium } else { Loudness::Small };
    let why = if senior { "to prepare for the draft" } else { "and will enter the NFL draft" };
    let text = format!("{name} of {} opts out of the postseason {why}.", w.programs[c].real_name);
    w.calendar.post(
        Event::new(date, CalLevel::College, Kind::News, loud, text)
            .program(c)
            .person(id, &name)
            .school_link(c, &w.programs[c].real_name),
    );
    w.college.as_mut().unwrap().out.insert(id, "opted out");
}

/// Bowl practices (A21): the days between selection day and a team's first
/// bowl or playoff game give young players extra practices, up to 15.
/// Applied when that game is played; finals week takes some of them (A22).
pub(crate) fn bowl_practices(w: &mut World, date: Date) {
    let Some(cs) = w.college.as_ref() else { return };
    let mut teams: Vec<(usize, u32)> = Vec::new();
    let sel = w.dates.selection_day;
    for g in cs.games.iter().filter(|g| g.date == date && g.kind != GameKind::Regular) {
        for t in [g.home, g.away] {
            // Only a team's first postseason game.
            let earlier = cs.games.iter().any(|h| {
                h.involves(t) && h.kind != GameKind::Regular && h.kind != GameKind::ConferenceTitle && h.date < date
            });
            if earlier || w.programs[t].division != Division::FBS {
                continue;
            }
            let days = sel.days_to(date).max(0) as u32;
            // About five practices a week, finals week costing two.
            let practices = (days * 5 / 7).saturating_sub(2).min(15);
            teams.push((t, practices));
        }
    }
    if teams.is_empty() {
        return;
    }
    let coaching: HashMap<usize, f64> = teams
        .iter()
        .map(|&(t, _)| {
            let prog = &w.programs[t];
            let hc = prog.head_coach.map_or(9.0, |c| w.coaches[c].ability().head_coach_value());
            (t, hc)
        })
        .collect();
    let practice: HashMap<usize, u32> = teams.into_iter().collect();
    // Summed in people order: a parallel float sum depends on how the
    // work was split, and a saved world must play on identically.
    let gains: Vec<f64> = w
        .people
        .par_iter_mut()
        .filter(|p| p.stage == Stage::College && p.college.is_some_and(|c| practice.contains_key(&c)))
        .map(|p| {
            let c = p.college.unwrap();
            crate::development::extra_practices(&mut p.player, practice[&c], coaching[&c], &mut p.rng)
        })
        .collect();
    w.log.bowl_practice_gain += gains.iter().sum::<f64>();
}

// --- Awards and honors (A25) ---------------------------------------------------------------

/// A passer's, runner's or receiver's production as voters read it: yards
/// and touchdowns accounted for, less interceptions.
fn production(l: &Line) -> f64 {
    let scrimmage = (l.rush_yds + l.rec_yds) / 10.0 + 6.0 * (l.rush_td + l.rec_td) as f64;
    l.pass_yds / 20.0 + 4.0 * l.pass_td as f64 - 3.0 * l.int_thrown as f64 + scrimmage
}

/// What the position award voters count in a season line (A25): a passer's,
/// runner's or receiver's production as the Heisman voters read it; a
/// kicker's field goals, long makes worth more and short misses costing
/// more; a defender's tackles, sacks, stops behind the line, interceptions
/// and breakups (a defensive back's tackles count little). Blockers have no
/// box-score line. Claude's weights, proposed, not confirmed.
pub(crate) fn award_stats(l: &Line, pos: crate::positions::Position) -> f64 {
    use crate::positions::Position::*;
    let (tackles, sacks, tfl, ints, pbus) = (l.tackles as f64, l.sacks, l.tfl, l.ints as f64, l.pbus as f64);
    match pos {
        QB | RB | WR | TE => production(l),
        K | P | LS => {
            const MADE: [f64; 4] = [1.0, 1.0, 1.25, 1.75];
            const MISSED: [f64; 4] = [2.0, 1.5, 1.0, 0.5];
            (0..4)
                .map(|b| {
                    let made = l.fg_made_band[b].min(l.fg_att_band[b]) as f64;
                    MADE[b] * made - MISSED[b] * (l.fg_att_band[b] as f64 - made)
                })
                .sum()
        }
        OT | IOL => 0.0,
        LB => tackles + 6.0 * sacks + 4.0 * tfl + 10.0 * ints + 3.0 * pbus,
        CB | S => 0.5 * tackles + 6.0 * sacks + 4.0 * tfl + 10.0 * ints + 4.0 * pbus,
        _ => tackles + 6.0 * sacks + 4.0 * tfl + 10.0 * ints + 3.0 * pbus,
    }
}

/// How much of a position award rests on film (the season's per-play
/// grades) rather than stats: none for passers, runners, receivers and
/// kickers, all of it for blockers, half for defenders, whose stats tell
/// part of the story. Claude's pick, proposed, not confirmed.
pub(crate) fn award_film_weight(pos: crate::positions::Position) -> f64 {
    use crate::positions::Position::*;
    match pos {
        QB | RB | WR | TE | K | P | LS => 0.0,
        OT | IOL => 1.0,
        _ => 0.5,
    }
}

/// One position award's finalists, by player id, in no order of merit.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Finalists {
    pub award: String,
    pub ids: Vec<u32>,
}

/// The position awards, the positions each is open to and how many
/// finalists each names (three; the Butkus five).
const POSITION_AWARDS: [(&str, &[crate::positions::Position], usize); 8] = {
    use crate::positions::Position::*;
    [
        ("Davey O'Brien Award", &[QB], 3),
        ("Doak Walker Award", &[RB], 3),
        ("Biletnikoff Award", &[WR], 3),
        ("John Mackey Award", &[TE], 3),
        ("Outland Trophy", &[OT, IOL, DT], 3),
        ("Butkus Award", &[LB], 5),
        ("Jim Thorpe Award", &[CB, S], 3),
        ("Lou Groza Award", &[K], 3),
    ]
};

/// A position award's candidates, best first (A25): the season's stats and
/// film against the typical starter at his own position
/// (`award_vote::against_spot`), over a full season (six games or more) in
/// FBS for the team he is still on. His team's ranking and a former winner's higher bar count as for the
/// Heisman: real winners nearly all play for ranked teams, a defender's big
/// numbers on a weak team do not win it, and back-to-back winners are rare
/// (the Biletnikoff: Michael Crabtree 2007-08, Justin Blackmon 2010-11; from
/// memory, to verify). Claude's weights, proposed, not confirmed.
fn award_field(
    w: &World,
    cs: &CollegeSeason,
    rank: &HashMap<usize, usize>,
    by_id: &HashMap<u32, usize>,
    award: &str,
    positions: &[crate::positions::Position],
) -> Vec<usize> {
    if !cs.on_engine {
        // The stand-in keeps no stats: the season's play from the
        // development step.
        let mut field: Vec<(f64, u32, usize)> = w
            .people
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.stage == Stage::College
                    && positions.contains(&p.player.position)
                    && p.last_role == Some(PlayingTime::Starter)
                    && p.college.is_some_and(|c| w.programs[c].division == Division::FBS)
            })
            .map(|(i, p)| (p.last_performance.get().unwrap_or(0.0), p.player.id, i))
            .collect();
        field.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        return field.into_iter().map(|x| x.2).collect();
    }
    let mut candidates: Vec<(u32, usize, usize, f64, f64, usize)> = cs
        .lines
        .iter()
        .filter(|(_, l)| w.programs[l.program].division == Division::FBS && l.games >= 6)
        .filter_map(|(&id, l)| {
            let i = *by_id.get(&id)?;
            // Still on that team: a player gone mid-season is no candidate.
            let p = &w.people[i];
            if p.stage != Stage::College || p.college != Some(l.program) {
                return None;
            }
            let pos = p.player.position;
            let k = positions.iter().position(|&q| q == pos)?;
            Some((id, i, k, award_stats(l, pos), l.grade_sum, l.program))
        })
        .collect();
    candidates.sort_unstable_by_key(|c| c.0);
    let mut teams: Vec<usize> = candidates.iter().map(|c| c.5).collect();
    teams.sort_unstable();
    teams.dedup();
    let seasons: Vec<_> =
        candidates.iter().map(|c| (positions[c.2], c.3, c.4, award_film_weight(positions[c.2]))).collect();
    let reads = super::award_vote::against_spot(&seasons, teams.len());
    let won = format!("Won the {award}");
    let mut field: Vec<(f64, u32, usize)> = candidates
        .iter()
        .zip(reads)
        .map(|(&(id, i, _, _, _, prog), read)| {
            // The nation's first team is worth about what the Heisman's
            // voters give it: two spreads of a position's starters.
            let team = 2.0 * super::award_vote::rank_share(rank.get(&prog).copied());
            let former = w.people[i].notes.iter().any(|n| n.starts_with(&won));
            (read + team - if former { 1.0 } else { 0.0 }, id, i)
        })
        .collect();
    field.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    field.into_iter().map(|x| x.2).collect()
}

/// One candidate's place in the Heisman vote: points (3 for a first-place
/// vote, 2 for a second, 1 for a third) and how many of each.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct HeismanRow {
    pub id: u32,
    pub program: u16,
    pub points: u32,
    pub first: u16,
    pub second: u16,
    pub third: u16,
    pub finalist: bool,
}

/// "2,190".
fn thousands(n: u32) -> String {
    crate::numbers::num(n as i64)
}

/// A Heisman candidate as the voters read him.
struct Candidate {
    id: u32,
    program: usize,
    /// His season over a typical starter's, in the same points at every
    /// position (`award_vote::heisman_reads`).
    read: f64,
    /// His team's ranking and record, on the same scale.
    team: f64,
    /// Preseason hype: last season's numbers, a finalist's return, stars.
    hype: f64,
    /// Signature wins: his team's wins over ranked teams, a title.
    sig: f64,
    region: u8,
    brand: f64,
    /// A former winner, held to a higher bar.
    former: bool,
}

/// The Heisman ballots (the Heisman Trust's electorate): 870 media voters,
/// 145 in each of six regions, every living former winner and one fan
/// ballot (from 2007); each names three players, 3-2-1. Voters lean to
/// their own region's players, to players on winning teams, to big wins and
/// big numbers and to the names hyped in August. No position is favored:
/// most winners are quarterbacks because their best seasons stand furthest
/// over a typical starter's (`award_vote`). Finalists: the top three and anyone else with 250 points or
/// more, up to six (real fields run three to six). What a season, a ranking
/// and a loss are worth is fitted to the real vote points of 2004-2025;
/// hype and region are Claude's picks.
fn heisman_vote(
    w: &World,
    rank: &HashMap<usize, usize>,
    by_id: &HashMap<u32, usize>,
) -> (Vec<HeismanRow>, Vec<(u32, f32)>) {
    use super::award_vote::{HEISMAN_BIG_WINS, HEISMAN_LOSS, HEISMAN_RANK};
    let cs = w.college.as_ref().unwrap();
    let year = cs.year;
    let mut raw: Vec<(u32, usize, crate::positions::Position, f64, usize)> = cs
        .lines
        .iter()
        .filter(|(_, l)| w.programs[l.program].division == Division::FBS && l.games >= 6)
        .filter_map(|(&id, l)| {
            let i = *by_id.get(&id)?;
            let pos = w.people[i].player.position;
            super::award_vote::pool(pos)?;
            Some((id, i, pos, award_stats(l, pos), l.program))
        })
        .collect();
    raw.sort_unstable_by_key(|c| c.0);
    let mut teams: Vec<usize> = raw.iter().map(|c| c.4).collect();
    teams.sort_unstable();
    teams.dedup();
    let seasons: Vec<_> = raw.iter().map(|c| (c.2, c.3)).collect();
    let read = super::award_vote::heisman_reads(&seasons, teams.len());
    // The season's reads kept for next August's hype (the lines go), in
    // id order as `raw` is.
    let reads: Vec<(u32, f32)> = raw.iter().zip(&read).map(|(c, r)| (c.0, *r as f32)).filter(|x| x.1 >= 0.25).collect();
    let prev = w.college_prev.as_ref();
    // How much an average voter weighs his team (the ballots below).
    const TEAM_HABIT: f64 = 0.55;
    let mut cands: Vec<Candidate> = raw
        .iter()
        .zip(&read)
        .map(|(&(id, i, _, _, prog), &read)| {
            let p = &w.people[i];
            let res = &cs.results[prog];
            let place = super::award_vote::rank_share(rank.get(&prog).copied());
            let team = (HEISMAN_RANK * place - HEISMAN_LOSS * res.losses as f64) / TEAM_HABIT;
            // Last season's read as last season's vote kept it.
            let last = prev
                .and_then(|c| c.heisman_reads.binary_search_by_key(&id, |x| x.0).ok().map(|k| c.heisman_reads[k].1))
                .map_or(0.0, |r| (r as f64).clamp(0.0, 1.4));
            let was_finalist = prev.is_some_and(|c| c.heisman_vote.iter().any(|r| r.id == id && r.finalist));
            // His high school stars start the talk, but an award counts in the
            // combined draft grade, which may not read them (`grade`).
            let stars = if super::grade::on(w) { 0.0 } else { 0.05 * (p.stars as f64 - 3.0).max(0.0) };
            let hype = last + if was_finalist { 0.4 } else { 0.0 } + stars;
            let big_wins = cs
                .games
                .iter()
                .filter(|g| {
                    g.involves(prog) && g.played.is_some_and(|x| !x.cancelled && x.home_won == (g.home == prog))
                })
                .filter_map(|g| rank.get(&if g.home == prog { g.away } else { g.home }))
                .map(|&r| if r <= 10 { 0.15 } else { 0.1 })
                .sum::<f64>();
            let sig = big_wins + if res.conference_title { 0.1 } else { 0.0 };
            let code = &w.states[w.programs[prog].state].code;
            Candidate {
                id,
                program: prog,
                read,
                team,
                hype,
                sig,
                region: super::voters::heisman_region(code),
                brand: w.programs[prog].prestige,
                former: p.notes.iter().any(|n| n.starts_with("Won the Heisman Trophy")),
            }
        })
        .collect();
    // The serious candidates: no ballot reaches deeper.
    let base = |c: &Candidate| c.read + TEAM_HABIT * c.team + 0.2 * c.hype + HEISMAN_BIG_WINS * c.sig;
    cands.sort_by(|a, b| base(b).same_cmp(&base(a)).then(a.id.cmp(&b.id)));
    cands.truncate(30);
    if cands.is_empty() {
        return (Vec::new(), reads);
    }
    let key = super::voters::heisman_key(w.options.seed, year);
    let mut tally: Vec<(u32, u16, u16, u16)> = vec![(0, 0, 0, 0); cands.len()];
    let cast = |scores: Vec<f64>, tally: &mut Vec<(u32, u16, u16, u16)>| {
        let mut order: Vec<usize> = (0..scores.len()).collect();
        order.sort_by(|&a, &b| scores[b].same_cmp(&scores[a]).then(a.cmp(&b)));
        for (k, &c) in order.iter().take(3).enumerate() {
            tally[c].0 += 3 - k as u32;
            match k {
                0 => tally[c].1 += 1,
                1 => tally[c].2 += 1,
                _ => tally[c].3 += 1,
            }
        }
    };
    let f = super::voters::Traits::f;
    for v in &w.voters.heisman {
        let scores = cands
            .iter()
            .map(|c| {
                c.read * (0.75 + 0.5 * f(v.stats))
                    + c.team * (0.3 + 0.5 * f(v.team))
                    + c.hype * 0.35 * f(v.hype)
                    + c.sig * HEISMAN_BIG_WINS
                    + if c.region == v.region { 0.22 * (0.5 + f(v.homer)) } else { 0.0 }
                    - if c.former { 0.3 } else { 0.0 }
                    + 0.13 * key_normal(key ^ (v.id as u64) << 20, c.id as u64)
            })
            .collect();
        cast(scores, &mut tally);
    }
    // The living former winners (the world's own, before this season).
    let mut formers: Vec<u32> = w
        .stats
        .honors
        .iter()
        .filter(|(_, h)| h.awards.iter().any(|&(y, a)| a == "Heisman Trophy" && y < year))
        .map(|(&id, _)| id)
        .collect();
    formers.sort();
    for id in formers {
        let scores = cands
            .iter()
            .map(|c| {
                c.read + TEAM_HABIT * c.team + 0.1 * c.hype + HEISMAN_BIG_WINS * c.sig
                    - if c.former { 0.3 } else { 0.0 }
                    + 0.12 * key_normal(key ^ 0xF0F0 ^ (id as u64) << 24, c.id as u64)
            })
            .collect();
        cast(scores, &mut tally);
    }
    // The fan vote (one ballot since 2007): the names and the numbers.
    if year >= 2007 {
        let scores = cands.iter().map(|c| c.read + 0.6 * c.brand + 0.4 * c.hype + 0.3 * c.team).collect();
        cast(scores, &mut tally);
    }
    let mut rows: Vec<HeismanRow> = cands
        .iter()
        .zip(&tally)
        .filter(|(_, t)| t.0 > 0)
        .map(|(c, t)| HeismanRow {
            id: c.id,
            program: c.program as u16,
            points: t.0,
            first: t.1,
            second: t.2,
            third: t.3,
            finalist: false,
        })
        .collect();
    rows.sort_by(|a, b| b.points.cmp(&a.points).then(b.first.cmp(&a.first)).then(a.id.cmp(&b.id)));
    rows.truncate(10);
    for (k, r) in rows.iter_mut().enumerate() {
        r.finalist = k < 3 || (k < 6 && r.points >= 250);
    }
    (rows, reads)
}

/// The position awards' finalists, the Heisman finalists, the ceremony and
/// the awards show on their days (A25). The Heisman is voted (`heisman_vote`); the
/// position awards are read from stats and film (Claude's pick).
pub(crate) fn awards(w: &mut World, which: &'static str) {
    let Some(cs) = w.college.as_ref() else { return };
    if !cs.started {
        return;
    }
    super::voters::ensure(w);
    let rank = ap_ranks(w);
    let by_id: HashMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    let date = w.today;
    let cs = w.college.as_ref().unwrap();
    match which {
        "finalists" | "heisman" => {
            if which == "finalists" || cs.heisman_vote.is_empty() {
                let (vote, reads) = heisman_vote(w, &rank, &by_id);
                let c = w.college.as_mut().unwrap();
                c.heisman_vote = vote;
                c.heisman_reads = reads;
            }
            let vote = w.college.as_ref().unwrap().heisman_vote.clone();
            let person = |r: &HeismanRow| by_id.get(&r.id).copied();
            if which == "finalists" {
                let mut names = Vec::new();
                let mut linked = Vec::new();
                for r in vote.iter().filter(|r| r.finalist) {
                    let Some(i) = person(r) else { continue };
                    let p = &w.people[i];
                    names.push(format!("{} ({}, {})", p.name, p.player.position, w.program_name(r.program as usize)));
                    linked.push((p.player.id, p.name.clone(), r.program as usize));
                    let age = w.people[i].row_age();
                    w.people[i].note(format!("A Heisman Trophy finalist at {age}."));
                }
                if !names.is_empty() {
                    let text = format!("Heisman finalists: {}.", names.join(", "));
                    let mut e = Event::new(date, CalLevel::College, Kind::Award, Loudness::Medium, text);
                    for (id, name, c) in &linked {
                        e = e.person(*id, name).school_link(*c, w.program_name(*c));
                    }
                    w.calendar.post(e);
                }
                return;
            }
            let Some(win) = vote.first().copied() else { return };
            let Some(i) = person(&win) else { return };
            let c = win.program as usize;
            let mut text = format!(
                "{} of {} wins the Heisman Trophy with {} points and {} first-place votes",
                w.people[i].name,
                w.program_name(c),
                thousands(win.points),
                thousands(win.first as u32)
            );
            for (k, r) in vote.iter().enumerate().skip(1).take(2) {
                if let Some(j) = person(r) {
                    let place = if k == 1 { "second" } else { "third" };
                    text.push_str(&format!(
                        "; {} ({}) {place} with {}",
                        w.people[j].name,
                        w.program_name(r.program as usize),
                        thousands(r.points)
                    ));
                }
            }
            text.push('.');
            let age = w.people[i].row_age();
            w.people[i].note(format!("Won the Heisman Trophy at {age}, with {} points.", thousands(win.points)));
            let name = w.people[i].name.clone();
            w.calendar.post(
                Event::new(date, CalLevel::College, Kind::Award, Loudness::Big, text)
                    .program(c)
                    .memorable()
                    .person(win.id, &name)
                    .school_link(c, w.program_name(c)),
            );
            w.college.as_mut().unwrap().awards.push(("Heisman Trophy", win.id, c));
        }
        "position finalists" => {
            let mut named: Vec<Finalists> = Vec::new();
            let mut lines = Vec::new();
            let mut linked = Vec::new();
            for (award, positions, n) in POSITION_AWARDS {
                let mut men = award_field(w, cs, &rank, &by_id, award, positions);
                men.truncate(n);
                men.sort_by(|&a, &b| w.people[a].name.cmp(&w.people[b].name).then(a.cmp(&b)));
                if men.is_empty() {
                    continue;
                }
                let mut names = Vec::new();
                for &i in &men {
                    let c = w.people[i].college.unwrap_or(0);
                    names.push(format!("{} ({})", w.people[i].name, w.program_name(c)));
                    linked.push((w.people[i].player.id, w.people[i].name.clone(), c));
                }
                lines.push(format!("{award}: {}", names.join(", ")));
                named
                    .push(Finalists { award: award.into(), ids: men.iter().map(|&i| w.people[i].player.id).collect() });
            }
            for f in &named {
                for id in &f.ids {
                    let i = by_id[id];
                    let age = w.people[i].row_age();
                    w.people[i].note(format!("A finalist for the {} at {age}.", f.award));
                }
            }
            if !lines.is_empty() {
                let text = format!("Position award finalists: {}.", lines.join("; "));
                let mut e = Event::new(date, CalLevel::College, Kind::Award, Loudness::Small, text);
                for (id, name, c) in &linked {
                    e = e.person(*id, name).school_link(*c, w.program_name(*c));
                }
                w.calendar.post(e);
            }
            w.college.as_mut().unwrap().finalists = named;
        }
        "show" => {
            // The winner comes from the finalists, on the whole season; a
            // save from before the finalists had a day has none.
            let mut picks = Vec::new();
            for (award, positions, _) in POSITION_AWARDS {
                let field = award_field(w, cs, &rank, &by_id, award, positions);
                let named = cs.finalists.iter().find(|f| f.award == award);
                let is_finalist = |i: &&usize| named.is_none_or(|f| f.ids.contains(&w.people[**i].player.id));
                if let Some(&i) = field.iter().find(is_finalist).or(field.first()) {
                    picks.push((award, i));
                }
            }
            let mut lines = Vec::new();
            let mut linked = Vec::new();
            for (award, i) in picks {
                let c = w.people[i].college.unwrap_or(0);
                let id = w.people[i].player.id;
                let age = w.people[i].row_age();
                w.people[i].note(format!("Won the {award} at {age}."));
                lines.push(format!("{} {} ({})", award, w.people[i].name, w.program_name(c)));
                linked.push((id, w.people[i].name.clone(), c));
                w.college.as_mut().unwrap().awards.push((award, id, c));
            }
            if !lines.is_empty() {
                let text = format!("College football awards: {}.", lines.join("; "));
                let mut e = Event::new(date, CalLevel::College, Kind::Award, Loudness::Medium, text);
                for (id, name, c) in &linked {
                    e = e.person(*id, name).school_link(*c, w.program_name(*c));
                }
                w.calendar.post(e);
            }
        }
        _ => {}
    }
}

// --- The season's end ----------------------------------------------------------------------

/// The regular season's book at the Sunday after rivalry week (section 4:
/// coaches are judged and fired before the title games). Pushes each
/// program's season (updated as its postseason ends) and moves reputations.
pub(crate) fn record_regular_season(w: &mut World) {
    let Some(cs) = w.college.as_ref() else { return };
    if !cs.started || !w.recording {
        return;
    }
    let year = cs.year;
    // The athletic directors read results against the engine's own win
    // curve (trial 4 topic 4): expected wins are worked out again with the
    // spread this season's games show.
    refit_expectations(w);
    let cs = w.college.as_ref().unwrap();
    let results: Vec<TeamResult> = cs.results.clone();
    let credited = cs.credited.clone();
    let banned = cs.banned.clone();
    let trouble: Vec<u32> = w.programs.iter().map(|g| super::folk::offfield::incidents(w, &g.roster)).collect();
    for p in 0..w.programs.len() {
        let t = &results[p];
        if t.games() == 0 {
            continue;
        }
        // The season is credited the way the record books do it (minor
        // bug 124): to the coach of most of its games, so a coach fired in
        // November keeps it and his interim, on the sideline at the end,
        // doesn't get a season of his own.
        let (cw, cl) = credited[p];
        let e = super::coach::Employer::College(p);
        let coach = super::led::season_coach(w, e, year, t.into());
        // The coach whose games these are: an interim after an in-season
        // firing. He is read on the games he led.
        let head = super::led::chair(w, e);
        let his = head.map_or(0.0, |c| super::led::vs_expectation(w, e, year, c, t.into()));
        let prog = &mut w.programs[p];
        prog.seasons.push(super::program::ProgramSeason {
            year,
            wins: t.wins,
            losses: t.losses,
            conference_title: t.conference_title,
            national_title: false,
            coach,
            strength: t.strength,
            totals: t.totals,
            conference_won: t.conference_title.then(|| prog.conference.clone()),
            conference: (!prog.conference.is_empty()).then(|| prog.conference.clone()),
            division: Some(prog.division),
            points: t.points,
            share: None,
            vacated: 0,
            post: super::program::Post { closed: banned.get(p).copied().unwrap_or(false), ..t.post },
            sides: None,
            rooms: None,
        });
        // The year's trouble in his room.
        let locker = clamp(trouble[p] as f64 / t.roster.max(1) as f64 * 8.0, 0.0, 1.0);
        let staff = staff_of(prog, head);
        let seen = super::staff::employer_seen(w, e);
        for (c, is_head) in staff {
            if is_head {
                super::led::credit(w, c, e, t.wins.saturating_sub(cw), t.losses.saturating_sub(cl), 0);
            }
            let vs = if is_head { his } else { t.vs_expectation() };
            w.coaches[c].season_reputation(vs, locker, is_head, seen);
        }
        w.college.as_mut().unwrap().credited[p] = (t.wins, t.losses);
    }
    // The off-field staff share their program's year (minor bug 252).
    for c in 0..w.coaches.len() {
        if let Some(j) = w.coaches[c].junior_now()
            && let super::coach::Employer::College(p) = j.employer
            && results[p].games() > 0
        {
            let seen = super::staff::employer_seen(w, j.employer);
            w.coaches[c].junior_reputation(results[p].vs_expectation(), seen);
        }
    }
    // Each side read against its men, for the coordinators' reviews (lane
    // PB5).
    super::staff::side_read::college(w);
    // Coach buzz from the units' numbers (world item 5).
    super::records::unit_buzz(w, year, &results);
}

/// A program's staff for credit, the coach on the sideline first (as head
/// coach), each coach once.
fn staff_of(prog: &super::program::Program, head: Option<usize>) -> Vec<(usize, bool)> {
    let mut staff: Vec<(usize, bool)> = head.map(|h| (h, true)).into_iter().collect();
    for c in [prog.oc, prog.dc].into_iter().chain(prog.position_coaches.iter().copied()).flatten() {
        if !staff.iter().any(|s| s.0 == c) {
            staff.push((c, false));
        }
    }
    staff
}

/// Fits this season's win curve to the games played (one spread for every
/// level, home field as before) and works each team's expected wins out
/// again with it, so a roster's expectation matches what the engine does.
/// The fitted spread carries into next season's running expectation.
fn refit_expectations(w: &mut World) {
    let Some(cs) = w.college.as_ref() else { return };
    let games: Vec<(usize, usize, f64, bool, Date)> = cs
        .games
        .iter()
        .filter(|g| g.kind == GameKind::Regular)
        .filter_map(|g| {
            let adv = if g.site.is_some() { 0.0 } else { 0.8 };
            g.played.as_ref().map(|pl| (g.home, g.away, adv, pl.home_won, g.date))
        })
        .collect();
    if games.len() < 200 {
        return;
    }
    let pre: Vec<f64> = cs.results.iter().map(|r| r.preseason).collect();
    let loglik = |spread: f64| -> f64 {
        games
            .iter()
            .map(|&(h, a, adv, won, _)| {
                let p = win_chance(pre[h], pre[a], spread, adv).clamp(1e-6, 1.0 - 1e-6);
                if won { p.same_ln() } else { (1.0 - p).same_ln() }
            })
            .sum()
    };
    // Golden-section search on 1-20 rating points.
    let (mut lo, mut hi) = (1.0f64, 20.0f64);
    let g = 0.618_033_988_75;
    for _ in 0..40 {
        let a = hi - g * (hi - lo);
        let b = lo + g * (hi - lo);
        if loglik(a) > loglik(b) {
            hi = b;
        } else {
            lo = a;
        }
    }
    let spread = 0.5 * (lo + hi);
    let mut expected = vec![0.0; pre.len()];
    let mut chances = Vec::with_capacity(games.len());
    for &(h, a, adv, _, d) in &games {
        let pe = win_chance(pre[h], pre[a], spread, adv);
        expected[h] += pe;
        expected[a] += 1.0 - pe;
        chances.push((h, a, d, pe));
    }
    w.college_spread = spread;
    let season = cs.year;
    super::led::refit(w, season, &chances);
    let cs = w.college.as_mut().unwrap();
    for (r, e) in cs.results.iter_mut().zip(expected) {
        r.expected = e;
    }
}

/// The season ends with the last title game: champions, the postseason's
/// wins and losses, titles and their reputation, the final poll.
pub(crate) fn finish(w: &mut World) {
    let Some(cs) = w.college.as_ref() else { return };
    if cs.finished || !cs.started {
        return;
    }
    let date = w.today;
    release_poll(w, date, PollKind::Final);
    release_poll(w, date, PollKind::CoachesFinal);
    // In the polls-only era the final AP poll picks the champion; a
    // different No. 1 in the coaches' final poll splits the title (1997).
    if w.rules.cfb_postseason == CfbPostseason::PollsOnly {
        let cs = w.college.as_ref().unwrap();
        let first = |k: PollKind| cs.polls.iter().rev().find(|p| p.kind == k).and_then(|p| p.top.first().copied());
        let ap = first(PollKind::Final).or_else(|| ranking(w, Division::FBS).first().map(|x| x.0));
        let coaches = first(PollKind::CoachesFinal);
        if let Some(t) = ap {
            if let Some(c) = coaches.filter(|&c| c != t) {
                let text = format!(
                    "{} finish No. 1 in the final Coaches Poll: a split national title with {}.",
                    w.programs[c].real_name, w.programs[t].real_name
                );
                w.calendar.post(Event::new(date, CalLevel::College, Kind::Poll, Loudness::Big, text).program(c));
            }
            let cs = w.college.as_mut().unwrap();
            cs.results[t].national_title = true;
            cs.champions[0] = Some(t);
        }
    }
    let year = w.college.as_ref().unwrap().year;
    update_records(w, year);
    // The season's awards go on each winner's record, then the season
    // goes into the career stats book (topic 8).
    let awards = w.college.as_ref().unwrap().awards.clone();
    if w.recording {
        let by_id: HashMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
        for (award, id, _) in awards {
            if let Some(&i) = by_id.get(&id) {
                super::records::honor(w, i, year, award);
            }
        }
        super::records::close_season(w);
    }
    let cs = w.college.as_ref().unwrap();
    let results = cs.results.clone();
    let credited = cs.credited.clone();
    let title_credited = cs.title_credited.clone();
    let banned = cs.banned.clone();
    let champions = cs.champions;
    // A losing year or a title, come through together (coach and player
    // bonds, section 6).
    for (p, t) in results.iter().enumerate() {
        if t.games() > 0 && p < w.programs.len() {
            let share = t.wins as f64 / t.games() as f64;
            super::folk::bonds::season_end(w, p, share, t.conference_title || t.national_title);
        }
    }
    if w.recording {
        for p in 0..w.programs.len() {
            let t = &results[p];
            if t.games() == 0 {
                continue;
            }
            let (cw, cl) = credited[p];
            let e = super::coach::Employer::College(p);
            // The man with the team's last games gets the postseason (part
            // B 45): a retiring coach who stayed, or the interim.
            let head = super::led::chair(w, e);
            let prog = &mut w.programs[p];
            if let Some(s) = prog.seasons.last_mut().filter(|s| s.year == year) {
                s.wins = t.wins;
                s.losses = t.losses;
                s.conference_title = t.conference_title;
                // A title game's winner is known only now (the conference
                // it played in that season).
                if t.conference_title && s.conference_won.is_none() {
                    s.conference_won = Some(s.conference.clone().unwrap_or_else(|| prog.conference.clone()));
                }
                s.national_title = t.national_title;
                s.strength = t.strength;
                s.totals = t.totals;
                s.points = t.points;
                s.post = super::program::Post { closed: banned.get(p).copied().unwrap_or(false), ..t.post };
            }
            if t.conference_title {
                prog.conference_titles += 1;
            }
            if t.national_title {
                prog.titles += 1;
            }
            let stage = prog.prestige_rel;
            let staff = staff_of(prog, head);
            // A title the man who left was already credited with stays his.
            let best = t.best_title();
            let his = if title_credited.contains(&(p, best)) { TitleKind::None } else { best };
            let seen = super::staff::employer_seen(w, e);
            for (c, is_head) in staff {
                if is_head {
                    let title = (his != TitleKind::None) as u32;
                    super::led::credit(w, c, e, t.wins.saturating_sub(cw), t.losses.saturating_sub(cl), title);
                }
                w.coaches[c].title_reputation(if is_head { his } else { best }, is_head, stage, seen);
            }
        }
        for prog in w.programs.iter_mut() {
            prog.sideline = None;
        }
        super::infractions::suspension::season_over(w, year);
        for (d, champ) in champions.iter().enumerate() {
            let Some(c) = *champ else { continue };
            let division = Division::ALL[d];
            let name = w.programs[c].name(w.options.names).to_string();
            w.news.push(
                NewsItem {
                    date: None,
                    at: None,
                    year,
                    kind: NewsKind::NationalTitle,
                    channel: Channel::News,
                    program: Some(c),
                    text: format!("{name} wins the {} national title.", division.name()),
                    refs: Vec::new(),
                }
                .link(crate::calendar::Link::Program(c as u32), &name),
            );
        }
        // Each program's season against its bar (lane PB1).
        super::bar::book_college(w, year);
        super::capital::gifts::after_season(w, year);
    }
    if let Some(c) = champions[0] {
        let text = format!("{} wins the national title.", w.programs[c].real_name);
        w.calendar.post(
            Event::new(date, CalLevel::College, Kind::Game, Loudness::Huge, text)
                .program(c)
                .school_link(c, &w.programs[c].real_name),
        );
    }
    // Snaps become game experience.
    let on_engine = w.college.as_ref().unwrap().on_engine;
    let snaps = std::mem::take(&mut w.college.as_mut().unwrap().snaps);
    let starts = std::mem::take(&mut w.college.as_mut().unwrap().starts);
    let scale = engine_share(w, &snaps, year);
    let team_games = engine_games(w, &snaps, year);
    // Who was out hurt at some point of the season (practice or games):
    // a player who never got on the field keeps his camp role only then.
    let first_game = w.college.as_ref().unwrap().games.iter().map(|g| g.date).min();
    let hurt: HashSet<u32> = first_game.map_or_else(HashSet::new, |f| {
        let t = &w.training;
        t.others_hurt
            .iter()
            .filter(|x| x.1.0 > f)
            .map(|x| *x.0)
            .chain(t.hurt.iter().filter(|h| h.until > f).map(|h| h.id))
            .collect()
    });
    // His real injuries since camp name his row (audit item 1).
    let mut book = std::mem::take(&mut w.training.year_hurt);
    let still_out = super::folk::offfield::still_out(w);
    for p in w.people.iter_mut() {
        if !matches!(p.stage, Stage::College | Stage::Declared) {
            continue;
        }
        let n = if on_engine {
            snaps.get(&p.player.id).map_or(0, |s| s.0)
        } else {
            match p.last_role {
                Some(PlayingTime::Starter) => season::SEASON_SNAPS,
                Some(PlayingTime::Rotation) => season::SEASON_SNAPS * 2 / 5,
                Some(PlayingTime::Backup) => season::SEASON_SNAPS / 12,
                _ => 0,
            }
        };
        p.last_snaps = n;
        p.college_snaps += n;
        // His game reps for next year's step (minor bug 247): real snaps
        // only, read against the team he played for this season (a January
        // transfer has moved by now). A planned redshirt or sit-out year
        // (four games or fewer), a suspension that kept him out of every
        // game and the kicking spots leave it to his depth chart role, and
        // so does a player who had no college step this season (an early
        // enrollee arrives in January), so his first camp reads his role.
        let games = snaps.get(&p.player.id).map_or(0, |s| s.1);
        let sat = season::sat_season(p.last_role, games, still_out.contains(&p.player.id), 4);
        let k = played_for(p, year).and_then(|c| scale.get(c).copied().flatten()).filter(|_| on_engine);
        p.reps = k.filter(|_| !sat && !p.player.position.is_specialist()).map(|k| super::Reps {
            year,
            college: true,
            share: (n as f64 * k / season::SEASON_SNAPS as f64) as f32,
        });
        // His season row and role say what he really played (`real_role`):
        // a season on the engine for his team and a row from this season's
        // camp, not a camp redshirt (settled with his eligibility) or a
        // kicking spot (no scrimmage snaps to read). A player who never got
        // on the field keeps his camp role when he was out hurt; otherwise
        // (benched, or sitting out a transfer or academic year) he was a
        // backup (proposed, not confirmed).
        if on_engine && let Some(h) = p.player.history.last_mut().filter(|h| h.level.is_college()) {
            season::mark_real_injury(h, book.get_mut(&p.player.id));
        }
        let team = played_for(p, year).and_then(|c| team_games.get(c).copied()).unwrap_or(games);
        let started = starts.get(&p.player.id).copied().unwrap_or(0);
        let was_hurt = hurt.contains(&p.player.id);
        if let Some(k) = k
            && !p.player.position.is_specialist()
            && p.last_role.is_some_and(|r| r != PlayingTime::Redshirt)
            && let Some(h) =
                p.player.history.last_mut().filter(|h| h.level.is_college() && h.playing_time != PlayingTime::Redshirt)
        {
            let role = if games > 0 {
                real_role(started, games, team, n as f64 * k / season::SEASON_SNAPS as f64)
            } else if was_hurt {
                h.playing_time
            } else {
                PlayingTime::Backup
            };
            h.playing_time = role;
            p.last_role = Some(role);
        }
    }
    w.training.year_hurt = book;
    w.college.as_mut().unwrap().snaps = snaps;
    w.college.as_mut().unwrap().starts = starts;
    if w.options.keep_game_log && w.recording {
        for p in w.people.iter().filter(|p| matches!(p.stage, Stage::College | Stage::Declared)) {
            if let Some(s) = w.game_log.players.get_mut(&(year, p.player.id)) {
                s.pos = Some(p.player.position);
            }
            w.game_log
                .names
                .entry(p.player.id)
                .or_insert_with(|| (p.name.clone(), p.player.position, p.stars, p.class_of));
        }
    }
    // The stakes test's count: huge games per FBS team (topic 8: most
    // seasons 1 to 3, some none).
    let mut huge: HashMap<usize, u32> = HashMap::new();
    for g in
        w.college.as_ref().unwrap().games.iter().filter(|g| g.division == Division::FBS && g.kind == GameKind::Regular)
    {
        for (side, t) in [g.home, g.away].into_iter().enumerate() {
            if g.huge_for[side] || g.loud == Loudness::Huge {
                *huge.entry(t).or_default() += 1;
            }
        }
    }
    let mut v: Vec<(usize, u32)> = huge.into_iter().collect();
    v.sort();
    w.log.huge_by_team = v;
    w.college.as_mut().unwrap().finished = true;
}

/// The program he played for in `year`'s season: the one his camp step
/// was at. A transfer who lands in the January window has moved before
/// the season is finished (minor bug 247).
fn played_for(p: &super::Person, year: i32) -> Option<usize> {
    p.college_staff.last().filter(|s| s.0 == year).map(|s| s.1)
}

/// Each team's games over the ones it played on the engine (minor bug
/// 247): a team short of 30 players plays its games on the stand-in, and
/// so do its opponents that day, so a player's snaps are read against the
/// engine games he could take them in (the most any of its players
/// played). None for a team with fewer than half its games on the engine:
/// then his depth chart role decides.
fn engine_share(w: &World, snaps: &HashMap<u32, (u32, u32)>, year: i32) -> Vec<Option<f64>> {
    let cs = w.college.as_ref().unwrap();
    engine_games(w, snaps, year)
        .iter()
        .zip(&cs.results)
        .map(|(&e, r)| {
            let all = r.games().max(e);
            (e > 0 && 2 * e >= all).then_some(all as f64 / e as f64)
        })
        .collect()
}

/// A game his team played while he was out hurt (minor bug 315): his
/// college row counts it, as an NFL row counts its games game by game
/// (minor bug 96), so his row's games missed and the injury on it are the
/// ones that kept him out (`season::camp_injury`, `mark_real_injury`).
fn missed_game(w: &mut World, id: u32) {
    let Some(i) = super::folk::person(w, id) else { return };
    let p = &mut w.people[i];
    if p.stage != Stage::College {
        return;
    }
    if let Some(h) = p.player.history.last_mut().filter(|h| h.level.is_college()) {
        h.games_missed += 1;
    }
}

/// The role each player holds through the season (minor bug 316): the
/// game-day chart's, read after every game day from his starts and snaps so
/// far, as the season's row reads them at the end (`real_role`). Fall camp
/// sets the role from the staff's camp ranking, which holds first- and
/// second-year players back; the game-day chart ranks by rating and
/// practice alone and plays someone else for about a quarter of camp
/// starters, so mood, captains, talks, the press and promises read the
/// chart's role now, not camp's, from the first game. A man who has not
/// played keeps his role while he is out hurt, suspended, sitting by a team
/// rule or out for another reason, and is a backup otherwise; redshirts and
/// kicking spots keep theirs (the redshirt rules settle a redshirt's).
fn follow_chart(w: &mut World, date: Date, teams: &[usize]) {
    if teams.is_empty() {
        return;
    }
    let cs = w.college.as_ref().unwrap();
    let mut set: Vec<(usize, PlayingTime)> = Vec::new();
    let mut seen: HashSet<usize> = HashSet::new();
    for &t in teams {
        if !seen.insert(t) {
            continue;
        }
        let roster = &w.programs[t].roster;
        let played = |i: usize| cs.snaps.get(&w.people[i].player.id).copied().unwrap_or((0, 0));
        let team_games = roster.iter().map(|&i| played(i).1).max().unwrap_or(0);
        if team_games == 0 {
            continue;
        }
        for &i in roster {
            let p = &w.people[i];
            if p.stage != Stage::College
                || p.player.position.is_specialist()
                || p.last_role.is_none_or(|r| matches!(r, PlayingTime::Redshirt | PlayingTime::Unsigned))
                || p.player.history.last().is_none_or(|h| !h.level.is_college())
            {
                continue;
            }
            let id = p.player.id;
            let (snaps, games) = played(i);
            let role = if games > 0 {
                let started = cs.starts.get(&id).copied().unwrap_or(0);
                let share = snaps as f64 * 12.0 / (team_games as f64 * season::SEASON_SNAPS as f64);
                real_role(started, games, team_games, share)
            } else if w.training.hurt_out(id, date)
                || cs.out.contains_key(&id)
                || super::folk::rules::sitting(w, id, date)
            {
                continue;
            } else {
                PlayingTime::Backup
            };
            if p.last_role != Some(role) {
                set.push((i, role));
            }
        }
    }
    for (i, role) in set {
        w.people[i].last_role = Some(role);
    }
}

/// Each team's games on the engine: the most any of its players played.
fn engine_games(w: &World, snaps: &HashMap<u32, (u32, u32)>, year: i32) -> Vec<u32> {
    let mut engine = vec![0u32; w.programs.len()];
    for p in w.people.iter().filter(|p| matches!(p.stage, Stage::College | Stage::Declared)) {
        if let Some(&(_, g)) = snaps.get(&p.player.id)
            && let Some(e) = played_for(p, year).and_then(|c| engine.get_mut(c))
        {
            *e = (*e).max(g);
        }
    }
    engine
}

/// The role his season really was, read from the games he played once the
/// season is over (Cain 2026-11-07: an Alabama receiver whose row said
/// "Starter" caught one ball in ten games). His role from fall camp is the
/// staff's camp ranking, which holds first- and second-year players back
/// by a block and their first-year dip; the game-day chart ranks by rating
/// and practice alone, so a weaker upperclassman the camp ranking started
/// can sit behind them all season and play only on special teams.
///
/// - Starter: he started at least half the games he played, and either a
///   quarter of his team's games on the engine or every game he played (a
///   starter hurt early); or he played half a full starter's snaps (a
///   third receiver or a nickel corner the first snap's personnel leaves
///   off).
/// - Rotation: a fifth of a full starter's snaps.
/// - Backup: less.
///
/// `share` is his snaps over a full starter's season (`SEASON_SNAPS`),
/// scaled to his team's games as his reps are; `played` is at least one
/// (`finish` reads a season without a game). Thresholds proposed, not
/// confirmed.
pub(crate) fn real_role(started: u32, played: u32, team_games: u32, share: f64) -> PlayingTime {
    let starts = started > 0 && 2 * started >= played && (4 * started >= team_games || started == played);
    if starts || share >= 0.5 {
        PlayingTime::Starter
    } else if share >= 0.2 {
        PlayingTime::Rotation
    } else {
        PlayingTime::Backup
    }
}

/// Whether this season counts against a player's eligibility, settled when
/// the portal opens (January 2): a redshirt can play the games his division
/// gives him (`eligibility::free_games`: four in Division I from 2018) and
/// keep the year; a redshirt trick keeps it by stopping there. Where it
/// gives none any game a redshirt played cost him the year. A season without a
/// game is never a season of competition: a player who never got in uses
/// his redshirt year if he still has it, in every era.
///
/// The long roads (A3, `eligibility.rs`): a season an injury ended early,
/// with no more than three games or 30% of his team's played, is a medical
/// hardship and doesn't count; two seasons lost to injury earn a sixth year
/// on the clock. The 2020 season counted for nobody and added a year to
/// everyone's clock. Under the five-year model (Division I and II from
/// 2026-27, S11) every year on a roster counts: no redshirts, no hardship
/// waivers. Division III has no redshirts either, but keeps the hardship.
pub(crate) fn settle_eligibility(w: &mut World) {
    use super::eligibility as el;
    let Some(cs) = w.college.as_ref() else { return };
    if cs.settled.is_some() {
        return;
    }
    let season = cs.year;
    let on_engine = cs.on_engine;
    let games: HashMap<u32, u32> = cs.snaps.iter().map(|(&id, s)| (id, s.1)).collect();
    let team_games: Vec<u32> = cs.results.iter().map(|r| r.games()).collect();
    // The team he played his games for: a December transfer has moved on by now.
    let prog_of: HashMap<u32, usize> = cs.lines.iter().map(|(&id, l)| (id, l.program)).collect();
    // The men of the teams still playing, with the seasons they had used.
    let on: Vec<bool> = (0..w.programs.len()).map(|t| playing_on(cs, t)).collect();
    let before: Vec<(usize, u32)> = (season != el::COVID_SEASON)
        .then(|| w.programs.iter().enumerate().filter(|(t, _)| on[*t]).flat_map(|(_, x)| x.roster.iter().copied()))
        .into_iter()
        .flatten()
        .filter(|&i| w.people[i].stage == Stage::College)
        .map(|i| (i, w.people[i].college_seasons))
        .collect();
    // The bowls count in how each man played his season.
    let shown = super::production::settle(w, None);
    let programs = &w.programs;
    let mut kept = 0u32;
    let mut hardships = 0u32;
    let mut sixth = 0u32;
    for p in w.people.iter_mut() {
        if !matches!(p.stage, Stage::College | Stage::Declared) {
            continue;
        }
        el::mark_cadet(p, programs);
        let played = games.get(&p.player.id).copied().unwrap_or(0);
        let team =
            prog_of.get(&p.player.id).copied().or(p.college).and_then(|c| team_games.get(c).copied()).unwrap_or(played);
        let division = el::division_of(p, programs);
        // The 2020 COVID year: nobody's season counted, and every clock
        // gained a year (the NCAA's blanket waiver for fall athletes).
        if season == el::COVID_SEASON {
            p.cal.count_pending = false;
            el::settle_covid_year(p);
            // A cadet's 2020 didn't count either, but his academy still
            // graduated him on its own four years (`eligibility::clock_last`).
            if !p.roads.covid && el::cadet(p) {
                p.roads.covid = true;
            } else if !p.roads.covid {
                p.roads.covid = true;
                p.roads.clock_bonus = p.roads.clock_bonus.saturating_add(1);
                let age = p.row_age();
                p.note(format!(
                    "At {age} the NCAA's COVID waiver gave him the 2020 season back and a year on his clock."
                ));
            }
            continue;
        }
        // Five years to play five (`five_in_five`): every year on a
        // roster is one of his five, played or not, hurt or not.
        if el::five_in_five(season, division) {
            p.cal.count_pending = false;
            p.college_seasons += 1;
            continue;
        }
        let free = el::free_games_of(p, season, division);
        // A redshirt from fall camp who got into games: past the ones his
        // division gives him the season counts after all.
        if !p.cal.count_pending {
            let camp_redshirt = p.last_role == Some(PlayingTime::Redshirt) && !p.cal.academic_sit && p.redshirt_used;
            // A redshirt year an injury took is a season lost to it (toward a sixth year).
            if camp_redshirt && el::hurt_most_of_season(p) {
                p.roads.injury_seasons = p.roads.injury_seasons.saturating_add(1);
            }
            if !camp_redshirt || played == 0 {
                continue;
            }
            let age = p.row_age();
            let games = if played == 1 { "game" } else { "games" };
            let burned = played > free;
            let hardship = burned && played <= el::hardship_games(team) && el::hurt_most_of_season(p);
            if hardship {
                // Hurt early after a few games: a medical hardship keeps the year.
                hardships += 1;
                p.note(format!(
                    "Played in {played} {games} at {age} before an injury ended his season; a medical hardship waiver kept his redshirt year."
                ));
            } else if burned {
                p.redshirt_used = false;
                p.college_seasons += 1;
                p.note(format!("Played in {played} {games} at {age}, which cost him his redshirt year."));
            } else {
                kept += 1;
                p.note(format!(
                    "Played in {played} {games} at {age} and kept his redshirt year: the rule lets him have {free}."
                ));
            }
            let shown = shown.as_ref().and_then(|s| s.get(&p.player.id).copied());
            played_as_redshirt(p, burned && !hardship, shown);
            continue;
        }
        p.cal.count_pending = false;
        let hurt = el::hurt_most_of_season(p);
        let may_save = !el::every_year_counts(season, division);
        if on_engine && may_save && !p.redshirt_used && played <= free {
            p.redshirt_used = true;
            if free > 0 {
                kept += 1;
            }
            if hurt {
                p.roads.injury_seasons = p.roads.injury_seasons.saturating_add(1);
            }
            if p.cal.redshirt_trick {
                let age = p.row_age();
                let n = crate::world::news::count(free, "game");
                p.note(format!(
                    "Stopped playing at {age} with no more than {n} behind him, to keep his redshirt year."
                ));
            }
        } else if on_engine && hurt && played <= el::hardship_games(team) {
            // A medical hardship (Bylaw 12.8.4): hurt in the first half of
            // the season with three games or 30% played at most.
            hardships += 1;
            p.roads.injury_seasons = p.roads.injury_seasons.saturating_add(1);
            let age = p.row_age();
            let g = if played == 1 { "game" } else { "games" };
            p.note(format!(
                "An injury ended his season at {age} after {played} {g}; a medical hardship waiver gave him the season back."
            ));
        } else {
            p.college_seasons += 1;
        }
        // A sixth year (Bylaw 12.8.1.7): his clock runs out with a season
        // still unplayed after two seasons lost to injury.
        // Never at a service academy, which graduates its men in four years.
        if !p.roads.sixth
            && !el::cadet(p)
            && p.roads.injury_seasons >= 2
            && season >= el::clock_last(p)
            && p.college_seasons < el::seasons_allowed(season, division)
        {
            p.roads.sixth = true;
            p.roads.clock_bonus = p.roads.clock_bonus.saturating_add(1);
            sixth += 1;
            let age = p.row_age();
            p.note(format!("At {age} the NCAA granted him a sixth year after two seasons lost to injury."));
        }
    }
    w.log.four_game_redshirts += kept;
    w.log.medical_hardships += hardships;
    w.log.sixth_years += sixth;
    let today = w.today;
    let sat = before.into_iter().filter(|&(i, had)| w.people[i].college_seasons == had);
    let sat: Vec<u32> = sat.map(|(i, _)| w.people[i].player.id).collect();
    if let Some(cs) = w.college.as_mut() {
        cs.settled = Some(today);
        cs.sat = sat;
    }
}

/// A career whose first morning falls in a season's winter before its
/// eligibility day (the Jan 1 start, the day before the January window, or
/// a 31 December one) settles the season that morning, so the first week reads next season's
/// classes, as the window does a day later (minor bug 426, Cain
/// 2026-12-09: "it's too confusing to postpone this to 2nd of january if
/// we already have to make vital decisions on the first days"). The same
/// count the world makes on the eligibility day, a day early: a game
/// played on January 1 no longer counts toward a redshirt's four (before
/// 2026; from 2026 Division I counts every year on a roster and the games
/// change nothing), as the playoff's later games already don't.
pub(crate) fn settle_for_new_career(w: &mut World) {
    let Some(cs) = w.college.as_ref() else { return };
    let day = crate::calendar::anchors::eligibility_day(cs.year);
    // From New Year's Eve: a save's first morning is 31 December or 1
    // January (Cain 2026-12-12: "The saves start on the 31st of december,
    // make sure that from that moment on the eligibiltiy is correct").
    let eve = crate::calendar::Date::ymd(cs.year, 12, 31);
    if cs.settled.is_some() || w.today < eve || w.today >= day {
        return;
    }
    settle_eligibility(w);
}

/// A camp redshirt who got into games (F1): his season row counts them.
/// His growth stays the year his staff planned at camp (practice and the
/// weight room); the row shows how he played in the games he got (`shown`,
/// `production::settle`: a few snaps move it little off his rating), as
/// every other man's does (his games missed are counted game by game, minor
/// bug 315). When the year counts against his eligibility it was a
/// backup's season, and his row and role say so. A redshirt kept under the
/// four-game rule (2018 on, four games or fewer) gets the same play, but his
/// row and role stay a redshirt's: a year of four
/// games or fewer is a redshirt year in real football, and the role feeds
/// the staff's roster read and the portal's role records (proposed, not
/// confirmed: F1's text said the row says backup).
fn played_as_redshirt(p: &mut super::Person, burned: bool, shown: Option<f64>) {
    let now = p.player.overall();
    let Some(h) = p.player.history.last_mut() else { return };
    let play = shown.unwrap_or((h.opened() + now) / 2.0);
    if burned {
        h.playing_time = PlayingTime::Backup;
        p.last_role = Some(PlayingTime::Backup);
    }
    let play = clamp(play, crate::attributes::MIN_RATING, crate::attributes::MAX_RATING);
    h.performance = Some(play).into();
    p.last_performance = Some(play).into();
}

/// The lean to leave at which a benched veteran takes the redshirt trick: a
/// backup clearly better than his division's typical starter at his
/// position, with some competitive edge (a fall camp lean of 0.18 times 1.7
/// or more; Claude's pick, proposed, not confirmed). Real: Kelly Bryant,
/// Clemson 2018, and a few dozen a year since (from memory, to verify).
const REDSHIRT_TRICK_LEAN: f64 = 0.3;

/// The redshirt trick (topic 3): a player who knows he is leaving stops
/// playing while the season's games are still free (four in Division I, 2018
/// to 2025, `eligibility::free_games`) to keep the year. Checked the Sunday
/// after the fourth week of games.
pub(crate) fn redshirt_trick(w: &mut World) {
    let Some(cs) = w.college.as_ref() else { return };
    if !cs.on_engine {
        return;
    }
    let mut stop = Vec::new();
    for p in w.people.iter() {
        if p.stage != Stage::College || p.redshirt_used || !p.cal.count_pending {
            continue;
        }
        // Benched veterans with a year to save and a real lean to leave.
        if p.college_seasons >= 2
            && p.cal.lean > REDSHIRT_TRICK_LEAN
            && matches!(p.last_role, Some(PlayingTime::Backup | PlayingTime::Rotation))
            && cs.snaps.get(&p.player.id).is_some_and(|s| {
                let free =
                    super::eligibility::free_games_of(p, cs.year, super::eligibility::division_of(p, &w.programs));
                free > 0 && s.1 <= free
            })
        {
            stop.push(p.player.id);
        }
    }
    let ids: HashSet<u32> = stop.iter().copied().collect();
    let date = w.today;
    for p in w.people.iter_mut().filter(|p| ids.contains(&p.player.id)) {
        p.cal.redshirt_trick = true;
        // He sits to leave: he enters the portal when it opens.
        let to_sure = (1.0 / p.cal.lean.max(0.01)).max(1.0);
        lean_push(p, date, "sat out the season to transfer", to_sure);
    }
    w.log.redshirt_tricks += stop.len() as u32;
    let cs = w.college.as_mut().unwrap();
    for id in stop {
        cs.out.insert(id, "redshirt trick");
    }
}

/// Whether a team still has a game to play: one on the schedule, or a place
/// in an undecided bracket (a bye, or a round not yet drawn).
pub(crate) fn still_playing(cs: &CollegeSeason, t: usize) -> bool {
    cs.games.iter().any(|g| g.played.is_none() && g.involves(t))
        || cs.brackets.iter().any(|b| b.champion.is_none() && b.slots.contains(&Some(t)))
}

/// Whether a team is still playing in January (`still_playing`, but not
/// once it is knocked out), read from the end of the schedule, where the
/// postseason's games are: every row of a roster asks it.
pub(crate) fn playing_on(cs: &CollegeSeason, t: usize) -> bool {
    use super::schedule::GameKind;
    cs.games.iter().rev().take_while(|g| g.kind != GameKind::Regular).any(|g| g.played.is_none() && g.involves(t))
        || super::postseason::alive(cs, t).is_some()
}

/// Whether an FBS team is still alive for the national title: a playoff or
/// title game to play, or a place in the undecided playoff bracket.
pub(crate) fn playoff_alive(cs: &CollegeSeason, t: usize) -> bool {
    cs.games.iter().any(|g| {
        g.played.is_none()
            && g.involves(t)
            && g.division == Division::FBS
            && matches!(g.kind, GameKind::Playoff(_) | GameKind::Title)
    }) || cs.brackets.iter().any(|b| b.division == Division::FBS && b.champion.is_none() && b.slots.contains(&Some(t)))
}

/// Whether a team's coach still has a national title to play for when the
/// jobs are reviewed: an FBS team as `still_contending` reads it (its field
/// comes a week later), a team below the FBS alive in its own playoff, which
/// is picked before the reviews. (`still_contending` alone holds the
/// portal's entrants, a rule only the FBS playoff has.)
pub(crate) fn title_ahead(w: &World, t: usize) -> bool {
    let Some(cs) = w.college.as_ref() else { return false };
    match w.programs[t].division {
        Division::FBS => still_contending(cs, t, w.rules.cfp_teams as usize),
        _ => super::postseason::alive(cs, t).is_some(),
    }
}

/// Whether a team may still play for the title (part D 23): alive in the
/// playoff, or, before the field is picked, with a conference title game
/// still to play or ranked close enough to the field to make it. A team whose
/// postseason a ruling closed has nothing left to play for.
pub(crate) fn still_contending(cs: &CollegeSeason, t: usize, field: usize) -> bool {
    if playoff_alive(cs, t) {
        return true;
    }
    if field == 0
        || cs.banned.get(t).copied().unwrap_or(false)
        || cs.brackets.iter().any(|b| b.division == Division::FBS)
    {
        return false;
    }
    let title_game =
        cs.games.iter().any(|g| g.played.is_none() && g.involves(t) && g.kind == GameKind::ConferenceTitle);
    let ranked = cs.polls.last().is_some_and(|p| p.top.iter().take(field + 6).any(|&x| x == t));
    title_game || ranked
}

/// Whether every college game scheduled so far has been played and every
/// bracket is decided.
pub(crate) fn all_played(w: &World) -> bool {
    let Some(cs) = w.college.as_ref() else { return true };
    cs.games.iter().all(|g| g.played.is_some()) && cs.brackets.iter().all(|b| b.champion.is_some())
}

// --- The all-season lean (T3) ------------------------------------------------------------

/// The days the lean toward the portal is read and moved (T3: it runs from
/// what happens, not once a year).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum LeanCheck {
    /// Fall camp: his place on the depth chart, how far he is from home.
    FallCamp,
    /// Midseason: the snaps he has had.
    MidSeason,
    /// Selection day: a bowl (and its practices) or none.
    Bowls,
    /// Early signing day: a blue-chip signed at his position.
    EarlySigning,
}

pub(crate) fn lean_push(p: &mut super::Person, date: Date, why: &'static str, factor: f64) {
    p.cal.lean *= factor;
    p.cal.lean_events.push((date, why, factor));
}

/// His level's landing odds at fall camp (audit item 20's FCS lane):
/// fewer of last year's entrants from his level found a Division I school
/// than FBS's did, or as many or more.
pub(crate) const FEW_LAND: &str = "few who leave his level land in Division I";
pub(crate) const MANY_LAND: &str = "players who leave his level land in Division I";

/// The lean event of a man far from a family that wanted him close.
pub(crate) const FAR_OFF: &str = "a long way from his family";

/// The lean event a head coach's departure leaves on his players.
pub(crate) const COACH_GONE: &str = "his head coach is gone";

/// His head coach is gone (T3): the day a college head coach leaves, for
/// any reason (fired, retired, another job, the NFL), each of his players
/// leans harder toward the portal, once a cycle (the events clear at fall
/// camp). It hung on the Sunday after rivalry week, so a coach who left
/// for another job after it, as most do, never moved his players (minor
/// bug 88). How hard depends on how close he was to that coach (playtest
/// bug 15, Cain's item 7, 2026-11-13): [`coach_gone_factor`].
pub(crate) fn coach_gone(w: &mut World, prog: usize, coach: usize) {
    let today = w.today;
    let pushes: Vec<(usize, f64)> = w
        .kept_college(&[prog])
        .into_iter()
        .filter(|&i| {
            let p = &w.people[i];
            p.cal.lean > 0.0 && !p.cal.lean_events.iter().any(|e| e.1 == COACH_GONE)
        })
        .map(|i| (i, coach_gone_factor(super::folk::takeover::tie_to_old(w, i, Some(coach)))))
        .collect();
    for (i, f) in pushes {
        lean_push(&mut w.people[i], today, COACH_GONE, f);
    }
}

/// The push a head coach's exit gives one of his players, by his tie to
/// that coach (`folk::takeover::tie_to_old`: seasons under him, whether he
/// recruited him): 1 + 0.8 x min(1, 0.35 + tie), x1.28 with no tie (a coach
/// who never coached a game with him), x1.8 for a man he recruited and
/// coached (Cain's item 7, 2026-11-13; before, x1.8 for everyone).
pub(crate) fn coach_gone_factor(tie: f32) -> f64 {
    let full = crate::career::PIPELINE.portal_entry.coaching_change - 1.0;
    1.0 + full * (0.35 + tie as f64).min(1.0)
}

/// The lean events a fall camp role sets as the base (the first event of a
/// season's lean).
pub(crate) const CAMP_ROLES: [&str; 4] =
    ["a starter at fall camp", "a backup at fall camp", "in the rotation at fall camp", "redshirting this year"];

/// Reads and moves each college player's lean toward leaving (T3). The base
/// is the yearly entry chance by role (`PIPELINE.portal_entry`), how buried
/// he is and his competitiveness; dated events move it up or down from there.
/// Proposed, not confirmed: each push below.
pub(crate) fn lean_checkpoint(w: &mut World, check: LeanCheck) {
    use crate::career::PIPELINE;
    let date = w.today;
    let year = w.year;
    let seed = w.options.seed as u64 ^ ((year as u64) << 24) ^ 0x1EA4;
    match check {
        LeanCheck::FallCamp => {
            // Starters' level at each position and division: the bar a backup measures himself against.
            let mut perf: [[Vec<f64>; crate::positions::POSITION_COUNT]; DIVISION_COUNT] = Default::default();
            // Power 4 starters apart: the level a Group of 5 starter measures
            // himself against (playtest bug 15, Cain's item 9).
            let mut p4: [Vec<f64>; crate::positions::POSITION_COUNT] = Default::default();
            for p in w.people.iter() {
                if p.stage == Stage::College
                    && p.last_role == Some(PlayingTime::Starter)
                    && let Some(c) = p.college
                {
                    perf[w.programs[c].division as usize][p.player.position.index()].push(p.player.overall());
                    if w.programs[c].division == Division::FBS && w.programs[c].power_conference(year) {
                        p4[p.player.position.index()].push(p.player.overall());
                    }
                }
            }
            let p4_med: Vec<f64> = p4
                .iter_mut()
                .map(|v| {
                    v.sort_by(|a, b| a.same_cmp(b));
                    if v.is_empty() { 99.0 } else { v[v.len() / 2] }
                })
                .collect();
            let med: Vec<Vec<f64>> = perf
                .iter_mut()
                .map(|d| {
                    d.iter_mut()
                        .map(|v| {
                            v.sort_by(|a, b| a.same_cmp(b));
                            if v.is_empty() { 99.0 } else { v[v.len() / 2] }
                        })
                        .collect()
                })
                .collect();
            // Where a Division I player can go if he leaves: his level's
            // landing odds in the last cycle, against FBS's (audit item 20's
            // FCS lane).
            let land = super::recruiting::landing_read(w, year - 1);
            let programs = &w.programs;
            w.people.par_iter_mut().for_each(|p| {
                if p.stage != Stage::College {
                    return;
                }
                let Some(c) = p.college else { return };
                let div = programs[c].division;
                if div == Division::JUCO {
                    return;
                }
                // A cadet starting his third year owes his service
                // (`ncaa::service_owed`): no window can take him, so the
                // portal is off his mind and last year's lean goes.
                if super::ncaa::service_owed(&programs[c], p, year) {
                    if p.cal.lean != 0.0 {
                        p.cal.lean = 0.0;
                    }
                    return;
                }
                // A starter has a small lean of his own (part B 8), about a
                // third of a rotation player's, so a coaching change, a
                // missed bowl or a blue-chip signed at his spot can move him.
                let base = match p.last_role {
                    Some(PlayingTime::Starter) => PIPELINE.portal_entry.rotation / 3.0,
                    Some(PlayingTime::Backup) => PIPELINE.portal_entry.backup,
                    Some(PlayingTime::Rotation) => PIPELINE.portal_entry.rotation,
                    Some(PlayingTime::Redshirt) if !p.cal.academic_sit => {
                        super::recruiting::REDSHIRT_PORTAL * super::recruiting::early_weight(p.stars)
                    }
                    _ => 0.0,
                };
                if base == 0.0 {
                    return;
                }
                // A starter measures himself against the level above.
                let up = if p.last_role == Some(PlayingTime::Starter) {
                    match div {
                        Division::FBS | Division::FCS => Division::FBS,
                        _ => Division::FCS,
                    }
                } else {
                    div
                };
                // An FBS starter (playtest bug 15, Cain's item 9): a Power 4
                // starter gets no push for being good, he starts already; a
                // Group of 5 starter measures himself against Power 4
                // starters. Before, every FBS starter measured himself
                // against FBS starters, so a good one leaned out more.
                let starter = p.last_role == Some(PlayingTime::Starter);
                let power = div == Division::FBS && programs[c].power_conference(year);
                let m = if starter && div == Division::FBS {
                    p4_med[p.player.position.index()]
                } else {
                    med[up as usize][p.player.position.index()]
                };
                let buried =
                    clamp(1.0 + 0.12 * (p.player.overall() - m), 0.6, if starter && power { 1.0 } else { 2.0 });
                let comp = 1.0 + (p.player.personality.competitiveness - 10.0) * 0.04;
                // A cadet in his first two years who leaves for football
                // gives up his appointment, the commission and a free
                // schooling with it, so football's reasons weigh on him a
                // fraction as much (`ncaa::ACADEMY_LEAN`); the rest of his
                // reasons to go are the academy's own (`season::academy_leave`).
                let base =
                    if super::ncaa::service_academy(&programs[c]) { base * super::ncaa::ACADEMY_LEAN } else { base };
                p.cal.lean = base;
                let why = match p.last_role {
                    Some(PlayingTime::Starter) => "a starter at fall camp",
                    Some(PlayingTime::Backup) => "a backup at fall camp",
                    Some(PlayingTime::Rotation) => "in the rotation at fall camp",
                    _ => "redshirting this year",
                };
                p.cal.lean_events.push((date, why, base));
                lean_push(
                    p,
                    date,
                    if buried >= 1.0 { "good enough to start elsewhere" } else { "no starting job waiting elsewhere" },
                    buried,
                );
                lean_push(p, date, if comp >= 1.0 { "his competitiveness" } else { "content where he is" }, comp);
                // Far from home with a family that wanted him close. (A
                // homesick spell is an event of its own, `folk::life`.)
                let miles = geo::miles(p.home_state, programs[c].state);
                if miles > 900.0 && p.family.own_wants.close_to_home > 0.25 {
                    lean_push(p, date, FAR_OFF, 1.12);
                }
                if div != Division::FBS
                    && let Some(k) = land[div as usize]
                {
                    lean_push(p, date, if k < 1.0 { FEW_LAND } else { MANY_LAND }, k);
                }
                if p.steered {
                    lean_push(p, date, super::recruiting::STEERED_LEAN, super::recruiting::STEERED_PUSH);
                }
            });
            // A signee you held to his signing after his coach left (Jan 1
            // start) arrives leaning out (proposed, not confirmed).
            let held = w.folk.takeover.as_mut().map(|t| std::mem::take(&mut t.held)).unwrap_or_default();
            for id in held {
                if let Some(i) = super::folk::person(w, id)
                    && w.people[i].stage == Stage::College
                {
                    let p = &mut w.people[i];
                    p.cal.lean = (p.cal.lean + 0.02).min(0.95);
                    lean_push(p, date, "held to his signing after his coach left", 1.8);
                }
            }
        }
        LeanCheck::MidSeason => {
            let Some(cs) = w.college.as_ref() else { return };
            let games: HashMap<u32, u32> = cs.snaps.iter().map(|(&id, s)| (id, s.1)).collect();
            let on_engine = cs.on_engine;
            let mut whispers = Vec::new();
            for (i, p) in w.people.iter_mut().enumerate() {
                if p.stage != Stage::College || p.cal.lean <= 0.0 {
                    continue;
                }
                if on_engine {
                    let g = games.get(&p.player.id).copied().unwrap_or(0);
                    if g >= 4 {
                        lean_push(p, date, "earning snaps by midseason", 0.85);
                    } else if g == 0 && p.last_role != Some(PlayingTime::Redshirt) {
                        lean_push(p, date, "no snaps by midseason", 1.15);
                    }
                }
                // Section 6 topic 3: his loyalty. His mood is read on the day
                // he decides instead (`stay_read`; playtest bug 15, Cain's
                // item 8): it was read here once, months before a window.
                let loyal = p.player.personality.traits.z(crate::player::Trait::Loyalty);
                if loyal.abs() > 0.3 {
                    lean_push(
                        p,
                        date,
                        if loyal > 0.0 { "loyal to the program" } else { "no deep ties to the program" },
                        1.0 - 0.2 * loyal,
                    );
                }
                if p.cal.lean >= 0.3 && !p.cal.whispered && (p.stars >= 3 || p.transfers > 0) {
                    p.cal.whispered = true;
                    whispers.push(i);
                }
            }
            for i in whispers {
                let c = w.people[i].college.unwrap_or(0);
                let text = format!(
                    "Whispers say {} ({}) could look elsewhere after the season.",
                    w.people[i].name, w.programs[c].real_name
                );
                let p = &w.people[i];
                let e = Event::new(date, CalLevel::College, Kind::Whisper, Loudness::Small, text)
                    .program(c)
                    .person(p.player.id, &p.name)
                    .school_link(c, &w.programs[c].real_name);
                w.calendar.post(e);
                w.log.whispers += 1;
            }
        }
        LeanCheck::Bowls => {
            let Some(cs) = w.college.as_ref() else { return };
            // A bye team plays on too: its first game is set a round later.
            let bowl: HashSet<usize> = (0..w.programs.len()).filter(|&t| super::postseason::picked(cs, t)).collect();
            for p in w.people.iter_mut() {
                if p.stage != Stage::College || p.cal.lean <= 0.0 {
                    continue;
                }
                let Some(c) = p.college else { continue };
                if w.programs[c].division != Division::FBS {
                    continue;
                }
                if bowl.contains(&c) {
                    lean_push(p, date, "bowl practices and a postseason game", 0.97);
                } else {
                    lean_push(p, date, "no bowl game", 1.08);
                }
            }
        }
        LeanCheck::EarlySigning => {
            // Blue-chips who signed today, by program and position.
            let mut signed: HashSet<(usize, crate::positions::Position)> = HashSet::new();
            for p in w.people.iter() {
                if p.stars >= 4
                    && let Some(s) = p.cal.signed
                    && s.date == date
                {
                    signed.insert((s.program, p.player.position));
                }
            }
            for p in w.people.iter_mut() {
                if p.stage == Stage::College
                    && p.cal.lean > 0.0
                    && let Some(c) = p.college
                    && signed.contains(&(c, p.player.position))
                {
                    lean_push(p, date, "a blue-chip signed at his position", 1.2);
                }
            }
        }
    }
    let _ = seed;
}

// --- The academic calendar (A22-A24) -------------------------------------------------------

/// Finals week (A22): grades for the fall term (`grades::fall_term`),
/// after the term's drift by his work and the academic center. Poor grades
/// put a player behind in class (his lean to leave grows a little); bowl
/// practices lose two days to exams (in `bowl_practices`).
pub(crate) fn finals_week(w: &mut World) {
    let programs = &w.programs;
    w.people.par_iter_mut().for_each(|p| {
        if p.stage != Stage::College {
            return;
        }
        let Some(c) = p.college else { return };
        let support = clamp(0.3 + 0.7 * super::capital::rooms::academic(&programs[c]), 0.0, 1.0);
        let effort = 0.006 * (p.player.personality.work_ethic - 10.0) + 0.03 * (support - 0.5);
        p.bg.gpa = clamp(p.bg.gpa + effort + p.rng.normal(0.0, 0.06), 0.0, 4.0);
    });
    super::grades::fall_term(w);
}

/// The spring term ends (A23): the spring term's grades and the NCAA's
/// progress check for the fall (`grades::spring_check`). Junior college
/// players are judged by their own rules.
pub(crate) fn spring_term_check(w: &mut World) {
    let flagged = super::grades::spring_check(w);
    super::apr::spring_grades(w);
    w.log.spring_ineligible += flagged;
}

/// The fall term ends (A23): a player who passed under 6 hours misses his
/// team's bowl or playoff games and spring practice (`grades::fall_check`);
/// the spring term's grades decide the fall. Junior college players are
/// judged by their own rules.
fn fall_term_check(w: &mut World) {
    let playing: Vec<bool> = match w.college.as_ref() {
        Some(cs) => (0..w.programs.len()).map(|t| still_playing(cs, t)).collect(),
        None => vec![false; w.programs.len()],
    };
    let flagged = super::grades::fall_check(w, &playing);
    super::apr::fall_grades(w);
    w.log.fall_ineligible += flagged.len() as u32;
    if let Some(cs) = w.college.as_mut() {
        for (id, _) in flagged.into_iter().filter(|f| f.1) {
            cs.out.insert(id, "academically ineligible");
        }
    }
}

/// Does he finish his degree this December (keyed, so the draft talk in
/// mid-December knows it before the ceremony)? December is for the early
/// finishers (part B 36): a good student in his fourth fall, or a
/// fifth-year senior finishing his degree. Proposed, not confirmed: a third
/// of the first, half of the second. Years away on a mission or in the
/// service don't count (A3).
pub(crate) fn graduates_in_december(p: &super::Person, year: i32, world_seed: u32) -> bool {
    let seed = world_seed as u64 ^ (year as u64) << 20 ^ 0xDEC6;
    let years = super::eligibility::school_year(p, year);
    let early = years == 4 && p.bg.gpa >= 3.0 && key_uniform(seed, p.player.id as u64) < 0.35;
    let fifth = years >= 5 && p.bg.gpa >= 2.3 && key_uniform(seed ^ 5, p.player.id as u64) < 0.5;
    p.stage == Stage::College && (early || fifth) && p.college.is_some() && !p.cal.graduated
}

/// The week after finals: the fall term's eligibility check, then December
/// graduation (A24): seniors with three years done and their degree in hand
/// can transfer as graduates and play at once, under every era's rules.
pub(crate) fn december_graduation(w: &mut World) {
    fall_term_check(w);
    let year = w.year;
    let seed = w.options.seed;
    let programs = &w.programs;
    for p in w.people.iter_mut() {
        if graduates_in_december(p, year, seed) {
            p.cal.graduated = true;
            let age = p.row_age();
            // The year to use anywhere only when he has a season left.
            let division = super::eligibility::division_of(p, programs);
            if last_season(p, division, year) {
                p.note(format!("Graduated in December at {age}."));
            } else {
                p.note(format!("Graduated in December at {age} with a year of eligibility to use anywhere."));
            }
        }
    }
}

/// The draw behind a year's May degrees.
pub(crate) fn may_seed(w: &World) -> u64 {
    w.options.seed as u64 ^ (w.year as u64) << 20 ^ 0x3A76
}

/// The chance a player ends a year in school with his degree in May.
pub(crate) fn may_chance(years: i32, gpa: f64) -> f64 {
    match years {
        ..=3 => 0.0,
        _ if gpa < 2.0 => 0.0,
        4 => clamp(0.45 + 0.25 * (gpa - 2.0), 0.0, 0.9),
        _ => 0.85,
    }
}

/// Spring commencement in May (part B 36), where most players graduate:
/// at the end of a fourth or fifth year, by his grades. A graduate with a
/// season left may then move as a graduate transfer (`portal_open`).
/// Proposed, not confirmed: 45-90% of fourth-year players by GPA, 85% of
/// fifth-year players with a 2.0 or better.
pub(crate) fn may_graduation(w: &mut World) {
    let year = w.year;
    let seed = may_seed(w);
    let mut n = 0;
    let mut grads: Vec<u32> = Vec::new();
    for p in w.people.iter_mut() {
        if p.stage != Stage::College || p.cal.graduated || p.college.is_none() {
            continue;
        }
        let years = super::eligibility::school_year(p, year) - 1;
        if key_uniform(seed, p.player.id as u64) >= may_chance(years, p.bg.gpa) {
            continue;
        }
        p.cal.graduated = true;
        p.cal.may_graduate = true;
        let age = p.row_age();
        p.note(format!("Graduated in May at {age}."));
        grads.push(p.player.id);
        n += 1;
    }
    w.log.graduates += n;
    // The coaches who come to see him walk (coach and player bonds).
    super::folk::bonds::graduation(w, &grads);
    // The men whose playing days are over walk too (`apr`).
    super::apr::commencement(w);
}

/// Your college game today as the day will play it (section 9): both
/// teams as they dress, the venue, each coach's read of the season and the
/// game's seed. None when your program has no game today on the engine.
pub(crate) fn seat_setup(w: &World, p: usize) -> Option<super::live_seat::SeatSetup> {
    let cs = w.college.as_ref()?;
    if !cs.on_engine {
        return None;
    }
    for g in cs.games.iter().filter(|g| g.involves(p)) {
        eprintln!("DIAG game {} {}-{} played {}", g.date, g.home, g.away, g.played.is_some());
    }
    let k = cs.games.iter().position(|g| g.date == w.today && g.involves(p) && g.played.is_none())?;
    // The day's stakes first: they make the crowd.
    let mut game = first_night(&cs.games[k]).into_owned();
    let date = game.date;
    if let Some((_, tags, loud, huge_for, why)) = stakes_of(w, &[k]).0.pop() {
        (game.tags, game.loud, game.huge_for, game.why) = (tags, loud, huge_for, why);
    }
    let g = &game;
    eprintln!(
        "DIAG rosters {} {} teams {:?} {:?}",
        w.programs[g.home].roster.len(),
        w.programs[g.away].roster.len(),
        cs.teams.get(g.home).map(|t| t.as_ref().map(|t| t.players.len())),
        cs.teams.get(g.away).map(|t| t.as_ref().map(|t| t.players.len()))
    );
    if w.programs[g.home].roster.len() < 22 || w.programs[g.away].roster.len() < 22 {
        return None;
    }
    let (venue, _) = conditions(w, g, k);
    let capped = held_redshirts(w, cs);
    let week = |me: usize| {
        let last =
            cs.games.iter().filter(|o| o.involves(me) && o.played.is_some() && o.date < date).map(|o| o.date).max();
        crate::game::roster::prep_week(last.map(|d| date.0 - d.0))
    };
    let strip = |t: &GameTeam, me: usize| {
        let mut t = t.clone();
        t.players.retain(|p| !capped.contains(&p.id) && !super::availability::college_game_bar(w, cs, p.id, date));
        t.week = week(me);
        t.league = league_of(w, cs, me);
        super::qb_job::apply(w, super::stories::TeamKey::College(me as u32), &mut t);
        // The parts still healing (engine gaps item 17), as `play_day`.
        w.training.mark_weak(&mut t, date);
        w.battered.mark(&mut t, date);
        t
    };
    let mut home = strip(cs.teams.get(g.home)?.as_ref()?, g.home);
    let mut away = strip(cs.teams.get(g.away)?.as_ref()?, g.away);
    eprintln!("DIAG dressed {} {}", home.players.len(), away.players.len());
    if home.players.len() < 30 || away.players.len() < 30 {
        return None;
    }
    let context = [(g.home, g.away), (g.away, g.home)]
        .map(|(me, opp)| season::game_context(w, &cs.coaches, g.division, &cs.results, me, opp));
    home.day = game_day(w, g, g.home, &context[0], &home);
    away.day = game_day(w, g, g.away, &context[1], &away);
    let level = division_level(w.programs[g.home].division.min(w.programs[g.away].division));
    let seed = (w.options.seed as u64 ^ ((cs.year as u64) << 32) ^ ((date.0 as u64) << 8))
        .wrapping_mul(1_000_003)
        .wrapping_add(k as u64);
    let mut setup = crate::game::GameSetup::new(&home, &away, level, seed);
    // The season's book, and a playoff game's overtime (update 3, F25).
    setup.rules = crate::game::Rules::for_year(level, venue.year, venue.playoff);
    setup.playoff = venue.playoff;
    setup.year = venue.year;
    setup.cond = venue.cond;
    setup.sky = venue.sky;
    setup.neutral = venue.neutral;
    setup.wear = venue.wear;
    setup.cold_unused = venue.cold_unused;
    setup.context = context;
    setup.kickoff = venue.kickoff;
    setup.indoor = venue.indoor;
    setup.routes = venue.routes;
    let params = crate::game::live::Params::of(&setup);
    Some(super::live_seat::SeatSetup {
        begun: game.begun.map(|x| x.0),
        level: CalLevel::College,
        teams: [g.home, g.away],
        names: [w.program_name(g.home).to_string(), w.program_name(g.away).to_string()],
        home,
        away,
        params,
    })
}

/// Whether a program was in the AP top 25 at kickoff: the latest AP poll
/// out before the game's day (the preseason one first). The players'
/// split against ranked teams reads it, as the real ones do.
fn ap_ranked(cs: &CollegeSeason, date: Date, team: usize) -> bool {
    cs.polls
        .iter()
        .filter(|p| matches!(p.kind, PollKind::Ap | PollKind::ApPreseason) && p.date < date)
        .max_by_key(|p| p.date)
        .is_some_and(|p| p.top.contains(&team))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WorldOptions;

    /// A world at the end of a regular season: no games left on the schedule.
    fn world() -> World {
        let mut w = World::empty(WorldOptions { scale: 0.01, ..Default::default() });
        let mut cs = new_season(&w);
        cs.games.clear();
        w.college = Some(cs);
        w
    }

    fn id(w: &World, name: &str) -> usize {
        w.programs.iter().find(|p| p.real_name == name).unwrap().id
    }

    fn played(home_won: bool) -> Option<Played> {
        let score = if home_won { [24, 17] } else { [17, 24] };
        Some(Played { score, home_won, temperature: 60.0, ..Played::default() })
    }

    #[test]
    fn a_bcs_title_game_crowns_its_winner_who_leads_the_final_poll() {
        let mut w = world();
        w.rules = w.changes.rules(2005);
        assert_eq!(w.rules.cfb_postseason, CfbPostseason::Bcs);
        let (texas, usc, osu) = (id(&w, "Texas"), id(&w, "USC"), id(&w, "Ohio State"));
        // The poll reads results only; any roster puts a program on the board.
        for p in w.programs.iter_mut().filter(|p| p.division == Division::FBS) {
            p.roster = vec![0];
        }
        let cs = w.college.as_mut().unwrap();
        cs.started = true;
        let mut g = Game::new(Date::ymd(2006, 1, 4), texas, usc, Division::FBS, GameKind::Title);
        g.played = played(true);
        cs.games.push(g);
        crown_title_game(cs, cs.games.len() - 1);
        assert_eq!(cs.champions[0], Some(texas));
        assert!(cs.results[texas].national_title);
        // A better record elsewhere does not top the champion in the final poll.
        cs.results[osu].wins = 13;
        cs.results[texas].wins = 10;
        cs.results[texas].losses = 3;
        release_poll(&mut w, Date::ymd(2006, 1, 5), PollKind::Final);
        let poll = w.college.as_ref().unwrap().polls.last().unwrap();
        assert_eq!(poll.top[0], texas);
        assert!(poll.top.contains(&osu));
    }

    #[test]
    fn rivalry_results_carry_the_trophy_and_the_series() {
        let mut w = world();
        w.recording = true;
        w.college.as_mut().unwrap().year = 2026;
        let (bama, auburn) = (id(&w, "Alabama"), id(&w, "Auburn"));
        let r = RIVALRIES.iter().position(|r| r.a == "Alabama" && r.b == "Auburn").unwrap();
        let mut texts = Vec::new();
        for (day, home, away, home_won) in
            [(1, bama, auburn, true), (2, auburn, bama, true), (3, bama, auburn, false), (4, auburn, bama, true)]
        {
            let date = Date::ymd(2026, 11, day);
            let cs = w.college.as_mut().unwrap();
            let mut g = Game::new(date, home, away, Division::FBS, GameKind::Regular);
            g.rivalry = Some(r);
            g.played = played(home_won);
            cs.games.push(g);
            let k = cs.games.len() - 1;
            result_event(&mut w, k);
            texts.push(w.calendar.on(date).last().unwrap().text.clone());
        }
        assert_eq!(texts[0], "Alabama beat Auburn 24-17 in the Iron Bowl to win the Foy-ODK Trophy.");
        assert_eq!(
            texts[1],
            "Auburn beat Alabama 24-17 in the Iron Bowl to claim the Foy-ODK Trophy. The series is tied 1-1 since 2026."
        );
        assert_eq!(
            texts[2],
            "Auburn beat Alabama 24-17 in the Iron Bowl to keep the Foy-ODK Trophy. Auburn leads the series 2-1 since 2026."
        );
        assert!(
            texts[3].ends_with("to keep the Foy-ODK Trophy. Auburn leads the series 3-1 since 2026."),
            "{}",
            texts[3]
        );
        // The Oregon game by era (the Civil War through 2019).
        let oregon = RIVALRIES.iter().find(|r| r.a == "Oregon" && r.b == "Oregon State").unwrap();
        assert_eq!(oregon.name_in(2019), "the Civil War");
        assert_eq!(oregon.name_in(2020), "the Oregon-Oregon State game");
    }

    /// Rivalries are played in their real years, and the history opens
    /// with each one's real all-time record and trophy holder (part B 28-30).
    #[test]
    fn rivalries_keep_their_real_years_records_and_holders() {
        let past = |a: &str, b: &str| super::super::data::rivalry_past(a, b).unwrap();
        let lone_star = past("Texas", "Texas A&M");
        assert!(lone_star.played(2011) && !lone_star.played(2012) && !lone_star.played(2023) && lone_star.played(2024));
        let heroes = past("Iowa", "Nebraska");
        assert!(!heroes.played(1990) && heroes.played(2011));
        let bedlam = past("Oklahoma", "Oklahoma State");
        assert!(bedlam.played(2023) && !bedlam.played(2024) && !bedlam.played(2030));
        assert!(past("Alabama", "Auburn").played(2030));

        let mut w = World::empty(WorldOptions { scale: 0.01, ..Default::default() });
        w.recording = true;
        w.year = 1996;
        let cs = new_season(&w);
        let r = RIVALRIES.iter().position(|r| r.a == "Alabama" && r.b == "Auburn").unwrap();
        let s = cs.series[r];
        assert_eq!((s.wins, s.ties, s.holder), ([34, 25], 1, Some(id(&w, "Auburn"))));
        assert!(s.real);
    }

    /// The Commander-in-Chief's Trophy is one three-way trophy: the
    /// Air Force games are legs of it, the Army-Navy game settles it, and
    /// the holder keeps it when the academies split their games.
    #[test]
    fn the_academies_play_for_one_commander_in_chiefs_trophy() {
        let mut w = world();
        w.recording = true;
        let (army, navy, af) = (id(&w, "Army"), id(&w, "Navy"), id(&w, "Air Force"));
        let row = |a: &str, b: &str| RIVALRIES.iter().position(|r| r.a == a && r.b == b).unwrap();
        let (na, aa, an) = (row("Navy", "Air Force"), row("Army", "Air Force"), row("Army", "Navy"));
        let mut texts = Vec::new();
        // 2026: Navy beats both. 2027: each academy goes 1-1.
        for (year, games) in [
            (2026, [(navy, af, true), (army, af, true), (army, navy, false)]),
            (2027, [(af, navy, true), (army, af, true), (army, navy, false)]),
        ] {
            let cs = w.college.as_mut().unwrap();
            cs.year = year;
            cs.games.clear();
            for (day, (&(home, away, home_won), r)) in games.iter().zip([na, aa, an]).enumerate() {
                let date = Date::ymd(year, 10 + day as u32, 9);
                let cs = w.college.as_mut().unwrap();
                let mut g = Game::new(date, home, away, Division::FBS, GameKind::Regular);
                g.rivalry = Some(r);
                g.played = played(home_won);
                cs.games.push(g);
                let k = cs.games.len() - 1;
                result_event(&mut w, k);
                texts.push(w.calendar.on(date).last().unwrap().text.clone());
            }
        }
        assert_eq!(
            texts[0],
            "Navy beat Air Force 24-17 in the Navy-Air Force game, a leg of the Commander-in-Chief's Trophy."
        );
        assert!(!texts[1].contains("claim") && !texts[1].contains("keep"), "{}", texts[1]);
        assert!(
            texts[2].ends_with("Navy wins the Commander-in-Chief's Trophy, 2-0 against the other academies."),
            "{}",
            texts[2]
        );
        assert!(
            texts[5].ends_with("The academies split their games, so Navy keeps the Commander-in-Chief's Trophy."),
            "{}",
            texts[5]
        );
        assert_eq!(w.college.as_ref().unwrap().academy_holder, Some(navy));
    }

    /// The awards show reads stats for passers, runners, receivers and
    /// kickers, film for blockers: a kicker who makes his long ones beats
    /// one with more makes who misses short ones.
    #[test]
    fn award_reads_weigh_kicks_by_distance() {
        use crate::positions::Position::*;
        let accurate = Line { fg_att_band: [4, 6, 8, 4], fg_made_band: [4, 6, 7, 3], ..Line::default() };
        let volume = Line { fg_att_band: [10, 10, 8, 4], fg_made_band: [8, 8, 6, 2], ..Line::default() };
        assert!(award_stats(&accurate, K) > award_stats(&volume, K));
        assert_eq!(award_film_weight(OT), 1.0);
        assert_eq!(award_film_weight(QB), 0.0);
        assert_eq!(award_film_weight(LB), 0.5);
    }

    /// A rivalry-week game is huge for both its teams below the FBS too,
    /// so its result posts as big.
    #[test]
    fn a_rivalry_week_game_below_the_fbs_is_huge_for_both() {
        let mut w = world();
        let (harvard, yale) = (id(&w, "Harvard"), id(&w, "Yale"));
        let r = RIVALRIES.iter().position(|r| r.a == "Harvard" && r.b == "Yale").unwrap();
        let date = Date::ymd(2026, 11, 21);
        let cs = w.college.as_mut().unwrap();
        let mut g = Game::new(date, harvard, yale, Division::FCS, GameKind::Regular);
        g.rivalry = Some(r);
        g.tags = vec![Tag::Rivalry];
        cs.games.push(g);
        let k = cs.games.len() - 1;
        stakes_for_day(&mut w, &[k]);
        let cs = w.college.as_mut().unwrap();
        assert_eq!(cs.games[k].huge_for, [true, true]);
        cs.games[k].played = played(true);
        result_event(&mut w, k);
        assert_eq!(w.calendar.on(date).last().unwrap().loud, Loudness::Big);
    }

    /// A game huge for one of its teams posts its result as big at least,
    /// whatever the nation makes of it.
    #[test]
    fn a_teams_huge_game_posts_big() {
        let mut w = world();
        let (a, b) = (id(&w, "Kansas"), id(&w, "Iowa State"));
        let date = Date::ymd(2026, 11, 21);
        let cs = w.college.as_mut().unwrap();
        let mut g = Game::new(date, a, b, Division::FBS, GameKind::Regular);
        g.tags = vec![Tag::HotSeat];
        g.loud = Loudness::Medium;
        g.huge_for = [false, true];
        g.played = played(true);
        cs.games.push(g);
        let k = cs.games.len() - 1;
        result_event(&mut w, k);
        assert_eq!(w.calendar.on(date).last().unwrap().loud, Loudness::Big);
    }

    #[test]
    fn playoff_results_name_their_round_and_teams_play_until_they_lose() {
        let mut w = world();
        let fcs: Vec<usize> = w.programs.iter().filter(|p| p.division == Division::FCS).map(|p| p.id).take(8).collect();
        let dates: Vec<Vec<Date>> =
            [Date::ymd(2026, 12, 5), Date::ymd(2026, 12, 12), Date::ymd(2027, 1, 9)].iter().map(|&d| vec![d]).collect();
        let cs = w.college.as_mut().unwrap();
        cs.brackets.push(Bracket::new(Division::FCS, &fcs, dates, 2));
        advance_brackets(&mut w);
        let mut texts = Vec::new();
        while w.college.as_ref().unwrap().brackets[0].champion.is_none() {
            let pending = w.college.as_ref().unwrap().brackets[0].pending.clone();
            for &k in &pending {
                w.college.as_mut().unwrap().games[k].played = played(true);
                result_event(&mut w, k);
            }
            let k = pending[0];
            let date = w.college.as_ref().unwrap().games[k].date;
            texts.push(w.calendar.on(date).last().unwrap().text.clone());
            // The winners play on; the losers are done once the round advances.
            let (home, away) = (w.college.as_ref().unwrap().games[k].home, w.college.as_ref().unwrap().games[k].away);
            assert!(still_playing(w.college.as_ref().unwrap(), away));
            advance_brackets(&mut w);
            let cs = w.college.as_ref().unwrap();
            assert!(!still_playing(cs, away));
            assert_eq!(still_playing(cs, home), cs.brackets[0].champion.is_none());
        }
        assert!(texts[0].ends_with(" in the FCS quarterfinals."), "{}", texts[0]);
        assert!(texts[1].ends_with(" in the FCS semifinals."), "{}", texts[1]);
        assert!(texts[2].ends_with(" for the FCS title."), "{}", texts[2]);
        // Only the FBS playoff holds portal entrants.
        let cs = w.college.as_ref().unwrap();
        assert!(fcs.iter().all(|&t| !playoff_alive(cs, t)));
    }

    /// The 24-team field: the four Power 4 champions and the best Group of
    /// 6 champion get in wherever they are ranked, then the best of the
    /// rest, seeded straight; seeds 1-8 have byes, 9-16 host.
    #[test]
    fn the_24_team_field_takes_its_champions_and_seeds_straight() {
        let pool: Vec<usize> = (0..60).collect();
        let conf = |t: usize| -> &'static str {
            match t {
                0..=19 => "SEC",
                20..=29 => "Big Ten",
                30..=39 => "Big 12",
                40..=49 => "ACC",
                _ => "MAC",
            }
        };
        // Champions: 0 (SEC), 20, 31, 45 (ranked 46th) and two Group of 6
        // champions, 52 and 55.
        let auto = |t: usize| matches!(t, 0 | 20 | 31 | 45 | 52 | 55);
        let f = playoff_field(&pool, 24, auto, conf);
        assert_eq!(f.len(), 24);
        assert!(f.contains(&45) && f.contains(&52) && !f.contains(&55));
        assert_eq!(f[..21], (0..21).collect::<Vec<_>>()[..], "19 at-large and the top champions, in order");
        assert_eq!(&f[21..], &[31, 45, 52], "the low champions seeded where they are ranked");
        assert_eq!(Band::of(8, 8), Band::Bye);
        assert_eq!(Band::of(9, 8), Band::Home);
        assert_eq!(Band::of(16, 8), Band::Home);
        assert_eq!(Band::of(17, 8), Band::Road);
        assert_eq!(Band::of(5, 4), Band::Home);
        assert_eq!(Band::of(1, 0), Band::Road);
    }

    /// A 2027 season's end: the Group of 6 title games set a week early, the
    /// Power 4 champions named by their tiebreaks (co-champions shared), and
    /// a 24-team bracket with eight byes and eight campus games Thursday to
    /// Saturday.
    #[test]
    fn a_2027_season_ends_in_a_24_team_playoff() {
        let mut w = World::empty(WorldOptions {
            scale: 0.01,
            history_years: 0,
            start_year: 2026 + crate::world::SPIN_UP_YEARS as i32,
            ..Default::default()
        });
        w.year = 2027;
        w.rules = w.changes.rules(2027);
        w.dates = crate::calendar::YearDates::new(2027);
        let mut cs = new_season(&w);
        cs.games.clear();
        cs.started = true;
        w.college = Some(cs);
        for p in w.programs.iter_mut().filter(|p| p.division == Division::FBS) {
            p.roster = vec![0];
        }
        let fbs: Vec<usize> = w.programs.iter().filter(|p| p.division == Division::FBS).map(|p| p.id).collect();
        let cs = w.college.as_mut().unwrap();
        for &t in &fbs {
            let k = (t * 7919 % 97) as u32;
            cs.results[t].conf_wins = 3 + k % 6;
            cs.results[t].conf_losses = 8 - cs.results[t].conf_wins.min(8);
            cs.results[t].wins = cs.results[t].conf_wins + 3;
            cs.results[t].losses = 12 - cs.results[t].wins;
        }
        // The Sunday a week before the regular season's end: the Group of 6.
        w.today = w.dates.conference_championships.add(-6);
        regular_season_end(&mut w, Division::FBS);
        let ccg = |w: &World, conf: &str| {
            w.college
                .as_ref()
                .unwrap()
                .games
                .iter()
                .any(|g| g.kind == GameKind::ConferenceTitle && w.programs[g.home].conference == conf)
        };
        let n = w.college.as_ref().unwrap().games.len();
        assert!(ccg(&w, "MAC") && ccg(&w, "Sun Belt"), "{n} title games");
        assert!(!ccg(&w, "SEC") && !ccg(&w, "Big Ten"));
        let cs = w.college.as_ref().unwrap();
        assert!(cs.games.iter().all(|g| g.date == Date::ymd(2027, 11, 27)));
        assert!(fbs.iter().all(|&t| !cs.results[t].conference_title), "no champion named yet");
        // A school realignment left alone in a league plays no league game
        // and wins no title.
        let lone = *fbs.iter().rev().find(|&&t| w.programs[t].conference == "ACC").unwrap();
        w.programs[lone].conference = "Missouri Valley".into();
        let r = &mut w.college.as_mut().unwrap().results[lone];
        (r.conf_wins, r.conf_losses, r.wins, r.losses) = (0, 0, 10, 0);
        // Selection Day: the rest name their champions, co-champions shared.
        w.today = w.dates.selection_day;
        regular_season_end(&mut w, Division::FBS);
        let cs = w.college.as_ref().unwrap();
        assert!(!cs.results[lone].conference_title && !cs.results[lone].auto_bid, "no league games, no title");
        assert!(!ccg(&w, "SEC"), "the Sunday adds no Power 4 title game");
        for conf in ["SEC", "Big Ten", "Big 12", "ACC"] {
            let members: Vec<usize> = fbs.iter().copied().filter(|&t| w.programs[t].conference == conf).collect();
            let champs: Vec<usize> = members.iter().copied().filter(|&t| cs.results[t].conference_title).collect();
            let bids = members.iter().filter(|&&t| cs.results[t].auto_bid).count();
            assert_eq!(bids, 1, "{conf}: one automatic bid");
            assert!(!champs.is_empty());
            let rec = |t: usize| (cs.results[t].conf_wins, cs.results[t].conf_losses);
            assert!(champs.iter().all(|&t| rec(t) == rec(champs[0])), "{conf}: co-champions share the best record");
            assert!(members.iter().all(|&t| rec(t).0 <= rec(champs[0]).0));
        }
        selection_day(&mut w);
        let cs = w.college.as_ref().unwrap();
        let b = cs.brackets.iter().find(|b| b.division == Division::FBS).unwrap();
        assert_eq!(b.seed.len(), 24);
        assert_eq!(b.dates.len(), 5);
        assert_eq!(b.dates[0], vec![Date::ymd(2027, 12, 9), Date::ymd(2027, 12, 10), Date::ymd(2027, 12, 11)]);
        assert_eq!(b.dates[1], vec![Date::ymd(2027, 12, 16), Date::ymd(2027, 12, 17), Date::ymd(2027, 12, 18)]);
        for conf in ["SEC", "Big Ten", "Big 12", "ACC"] {
            assert!(
                b.seed.keys().any(|&t| w.programs[t].conference == conf && cs.results[t].auto_bid),
                "{conf}'s champion is in"
            );
        }
        let first: Vec<&Game> = b.pending.iter().map(|&k| &cs.games[k]).collect();
        assert_eq!(first.len(), 8, "seeds 9-24 play; 1-8 have byes");
        for g in first {
            let (h, a) = (b.seed[&g.home], b.seed[&g.away]);
            assert!((9..=16).contains(&h) && h + a == 33, "{h} hosts {a}");
            assert!(g.site.is_none(), "on campus");
            assert_eq!(g.kind, GameKind::Playoff(1));
        }
    }

    /// A program short of a team plays its games once history is recorded,
    /// its missing starters at its division's typical starter (a small
    /// world's lower divisions); in the spin-up it sits, as every roster is
    /// still filling. A division with no full team reads its own men.
    #[test]
    fn a_thin_program_plays_once_history_is_recorded() {
        let mut w = crate::tests::legacy::seat("college");
        w.add_class_aged(19);
        let men: Vec<usize> = (0..w.people.len())
            .filter(|&i| w.people[i].stage == Stage::HighSchool && !w.people[i].player.position.is_specialist())
            .collect();
        let mut men = men.into_iter();
        let fcs: Vec<usize> = w.programs.iter().filter(|p| p.division == Division::FCS).map(|p| p.id).collect();
        let d3 = w.programs.iter().position(|p| p.division == Division::D3).unwrap();
        for p in w.programs.iter_mut().filter(|p| matches!(p.division, Division::FCS | Division::D3)) {
            p.roster.clear();
        }
        let (full, thin, empty) = ([fcs[0], fcs[1]], fcs[2], fcs[3]);
        for (p, n) in [(full[0], 22), (full[1], 22), (thin, 5), (d3, 4)] {
            for i in men.by_ref().take(n) {
                let q = &mut w.people[i];
                (q.stage, q.college, q.last_role) = (Stage::College, Some(p), Some(PlayingTime::Starter));
                w.programs[p].roster.push(i);
            }
        }
        let own = |w: &World, p: usize| season::team_strength(&w.programs[p].roster, &w.people).0;
        w.recording = false;
        assert!(sits_out(&w, thin) && sits_out(&w, empty) && !sits_out(&w, full[0]), "the spin-up");
        let before = season::college_results(&w);
        w.recording = true;
        assert!(!sits_out(&w, thin) && !sits_out(&w, empty) && !sits_out(&w, d3), "recorded history");
        let after = season::college_results(&w);
        // Before recording each reads its own starters (and the coach's
        // game management, the same in both).
        let typical = (own(&w, full[0]) + own(&w, full[1])) / 2.0;
        let gm = |p: usize, mine: f64| before[p].strength - mine;
        let filled = (5.0 * own(&w, thin) + 17.0 * typical) / 22.0;
        assert!((after[thin].strength - gm(thin, own(&w, thin)) - filled).abs() < 1e-9);
        assert!((after[empty].strength - gm(empty, 30.0) - typical).abs() < 1e-9);
        for p in [full[0], full[1], d3] {
            assert_eq!(after[p].strength, before[p].strength, "a full team, or no full team in its division");
        }
    }

    /// Small-college fields by the year's rules (long-run world gap 4): the
    /// league champions with an automatic place first, the fields' real
    /// sizes, and California's junior colleges in a bracket of their own.
    #[test]
    fn small_college_fields_take_their_champions_by_the_years_rules() {
        // 60 teams in the committee's order: ten leagues of six, each
        // league's champion its 6th-best team (k % 10 is the league, so
        // team 50 + l is league l's champion).
        let leagues: Vec<String> = (0..10).map(|l| format!("League {l}")).collect();
        let conf = |t: usize| leagues[t % 10].as_str();
        let order: Vec<usize> = (0..60).collect();
        let champ = |t: usize| t >= 50;
        let none = |_: usize| false;
        let champs_in = |f: &[usize]| f.iter().filter(|&&t| t >= 50).count();
        // Division II: earned access to 2024 (28, nobody's place held), then
        // 32 with every league's champion.
        let d2 = division_field(Division::D2, 2024, &order, champ, none, conf);
        assert_eq!((d2.len(), champs_in(&d2)), (28, 0));
        let d2 = division_field(Division::D2, 2025, &order, champ, none, conf);
        assert_eq!((d2.len(), champs_in(&d2)), (32, 10));
        assert!(d2.windows(2).all(|w| w[0] < w[1]), "seeded in the committee's order");
        // Division III: 32 to 2023, 40 from 2024; a league needs seven teams
        // until 2021 and six from 2022.
        assert_eq!(division_field(Division::D3, 2023, &order, champ, none, conf).len(), 32);
        assert_eq!(champs_in(&division_field(Division::D3, 2021, &order, champ, none, conf)), 0, "six-team leagues");
        assert_eq!(champs_in(&division_field(Division::D3, 2024, &order, champ, none, conf)), 10, "six-team leagues");
        let wide = |t: usize| leagues[t % 8].as_str();
        let d3 = division_field(Division::D3, 2025, &order, |t| t >= 52, none, wide);
        assert_eq!((d3.len(), champs_in(&d3)), (40, 8));
        assert_eq!(champs_in(&division_field(Division::D3, 1998, &order, |t| t >= 52, none, wide)), 0);
        // NAIA: before 2023 a champion needs the top 20; then every one.
        assert_eq!(champs_in(&division_field(Division::NAIA, 2022, &order, champ, none, conf)), 0);
        let naia = division_field(Division::NAIA, 2023, &order, champ, none, conf);
        assert_eq!((naia.len(), champs_in(&naia)), (20, 10));
        // A banned champion stays out.
        let banned = |t: usize| t == 50;
        assert!(!division_field(Division::D2, 2025, &order, champ, banned, conf).contains(&50));
        // FCS: the Ivy League from 2025, the SWAC never, the MEAC's champion
        // from 2015 (its others can still go at-large).
        let fcs: Vec<&str> = vec!["Ivy", "SWAC", "MEAC", "CAA", "Big Sky", "MVFC"];
        let fconf = |t: usize| fcs[t % 6];
        let order36: Vec<usize> = (0..36).collect();
        let fchamp = |t: usize| t >= 30;
        let f24 = division_field(Division::FCS, 2024, &order36, fchamp, none, fconf);
        let f25 = division_field(Division::FCS, 2025, &order36, fchamp, none, fconf);
        assert!(!f24.contains(&30) && f25.contains(&30), "the Ivy champion from 2025");
        assert!(f25.iter().all(|&t| t % 6 != 1), "the SWAC sits out");
        assert!(!f25.contains(&32) && f25.contains(&2), "the MEAC's champion to the Celebration Bowl");
        assert!(division_field(Division::FCS, 2014, &order36, fchamp, none, fconf).contains(&32));
        assert_eq!(f25.len(), 24);
        // Junior colleges: California plays for its own title, four from the
        // north and four from the south.
        let jc: Vec<&str> = vec!["NCFC Bay 6", "SCFA American Metro", "MACCC", "KJCCC"];
        let jconf = |t: usize| jc[t % 4];
        let order20: Vec<usize> = (0..20).collect();
        assert_eq!(division_field(Division::JUCO, 2025, &order20, none, none, jconf), vec![2, 3, 6, 7]);
        assert_eq!(division_field(Division::JUCO, 2020, &order20, none, none, jconf), vec![2, 3]);
        assert_eq!(cccaa_field(&order20, none, jconf), vec![0, 12, 4, 8, 1, 13, 5, 9]);
        // The 40-team field plays a sixth round, the Stagg Bowl in January.
        let y = crate::calendar::YearDates::new(2025);
        let d3 = division_rounds(&y, Division::D3, false);
        assert_eq!(d3.len(), 6);
        assert_eq!(*d3.last().unwrap(), Date::ymd(2026, 1, 4));
        assert_eq!(division_rounds(&crate::calendar::YearDates::new(2023), Division::D3, false).len(), 5);
    }
}
