//! The honor teams (final college pass, piece 27): the All-America teams of
//! each division and the all-conference teams of each league, picked from
//! what players did on the field that season.
//!
//! A season is read as the position awards read it
//! (`award_vote::against_spot`): the stat line and the film against the
//! typical starter at the same position in the same division, in that
//! position's spreads. Voters lean to winning teams and to numbers put up
//! against good opponents, so the team's place and the schedule add a
//! little. Before, both teams were picked on last fall camp's draw, never
//! on the season, and an all-conference team was the league's best tenth
//! whatever the position.
//!
//! `VOTE_TEAM` and `VOTE_SCHEDULE` are sized so the FBS first team, read on
//! 11 seasons of the seed 651 world, comes from ranked teams, top-ten teams
//! and leagues outside the power conferences as often as the AP's first
//! team does (70%, 43% and 9%; the AP's 156 men of 2014-2023 70%, 42% and
//! 8%). Every size here is proposed, not confirmed.

use crate::same::Same;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::award_vote::SpotSeason;
use super::college::CollegeSeason;
use super::data::Division;
use super::pro::honors::{film_weight, stats_value};
use super::{PlayingTime, Stage, World};
use crate::calendar::{Date, Event, Kind, Level as CalLevel, Loudness, Weekday, YearDates};
use crate::positions::Position;

/// One team by position, as the AP and the leagues name them: 11 on
/// offense, 11 on defense (`DEFENSIVE_BACKS` fills the fifth back), a
/// kicker, a punter and a returner. The five linemen are two tackles and
/// three inside men.
const SHAPE: [(Position, usize); 13] = [
    (Position::QB, 1),
    (Position::RB, 2),
    (Position::WR, 3),
    (Position::TE, 1),
    (Position::OT, 2),
    (Position::IOL, 3),
    (Position::EDGE, 2),
    (Position::DT, 2),
    (Position::LB, 3),
    (Position::CB, 2),
    (Position::S, 2),
    (Position::K, 1),
    (Position::P, 1),
];

/// Defensive backs on a team: two corners, two safeties and the best man
/// left of either (the AP names five since 2021).
const DEFENSIVE_BACKS: usize = 5;

/// What playing for the first-ranked team is worth beside an unranked one,
/// in spreads of a position's starters.
const VOTE_TEAM: f64 = 0.4;

/// What a season against opponents a point stronger than the division's
/// usual schedule is worth, in the same spreads.
const VOTE_SCHEDULE: f64 = 0.25;

/// Returns it takes to be judged as a returner.
const RETURNS: u32 = 10;

/// The fewest programs a league needs to name a team.
const LEAGUE_MIN: usize = 4;

/// One man on an honor team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Picked {
    pub id: u32,
    pub program: u16,
    /// 1 for the first team.
    pub team: u8,
    pub pos: Position,
    /// Named as the returner, whatever his position.
    pub returner: bool,
}

impl Picked {
    /// The spot he was named at.
    pub fn spot(&self) -> &'static str {
        if self.returner { "returner" } else { self.pos.name() }
    }
}

/// One vote's teams this season: a division's All-America teams, or a
/// league's.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct HonorTeams {
    pub day: Date,
    pub division: Division,
    /// The league, or none for the division's All-America teams.
    pub league: Option<String>,
    pub men: Vec<Picked>,
}

/// An honor team a player made, kept with his honors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Named {
    pub year: i16,
    pub division: Division,
    /// An All-America team, or his league's.
    pub nation: bool,
    pub team: u8,
    pub program: u16,
    pub pos: Position,
    pub returner: bool,
}

/// "first", "second" or "third".
pub fn team_word(team: u8) -> &'static str {
    match team {
        1 => "first",
        2 => "second",
        _ => "third",
    }
}

/// A league's honor team by name: "All-SEC". The American's is called
/// All-AAC, so nobody takes it for an All-American.
pub fn league_team(league: &str) -> String {
    if league == "American" { "All-AAC".into() } else { format!("All-{league}") }
}

/// The league a program played in that season.
pub fn league_of(w: &World, program: usize, year: i32) -> Option<&str> {
    let p = w.programs.get(program)?;
    if let Some(c) = w.college.as_ref().filter(|c| c.year == year).and_then(|c| c.confs.get(program)) {
        return Some(&c.1);
    }
    let then = p.seasons.iter().rev().find(|s| s.year == year).and_then(|s| s.conference.as_deref());
    Some(then.unwrap_or(&p.conference))
}

/// The team a player made, in words: "first-team All-SEC".
pub fn words(w: &World, n: &Named) -> String {
    let what = if n.nation {
        "All-American".to_string()
    } else {
        league_of(w, n.program as usize, n.year as i32).map_or_else(|| "all-conference".into(), league_team)
    };
    format!("{}-team {what}", team_word(n.team))
}

/// The day a league names its teams: the Tuesday after its regular season
/// ends (the ACC, the Big Ten and most leagues), the SEC the Tuesday after
/// its title game.
pub fn league_day(y: &YearDates, division: Division, league: &str) -> Date {
    let end = match division {
        Division::FBS if league == "SEC" => y.conference_championships,
        Division::FBS => y.fbs_regular_end,
        Division::FCS => y.fcs_regular_end,
        Division::D2 | Division::NAIA | Division::D3 => y.d2_regular_end,
        Division::JUCO => y.juco_regular_end,
    };
    end.add(3)
}

/// The day a division's All-America teams come out: the AP's FBS team the
/// Monday after the Heisman (December 15, 2025), the coaches' teams below
/// it around the second Saturday of December (Division III December 10,
/// the NAIA 11, Division II 17, the FCS 18, the junior colleges 20).
pub fn nation_day(y: &YearDates, division: Division) -> Date {
    let second = Date::nth_weekday(y.season, 12, Weekday::Sat, 2);
    match division {
        Division::FBS => y.all_america,
        Division::D3 => second.add(-3),
        Division::NAIA => second.add(-2),
        Division::D2 => second.add(4),
        Division::FCS => second.add(5),
        Division::JUCO => second.add(7),
    }
}

/// The day a player's honor team came out, on its season's dates.
pub fn day_named(w: &World, y: &YearDates, n: &Named) -> Option<Date> {
    if n.nation {
        return Some(nation_day(y, n.division));
    }
    league_of(w, n.program as usize, n.year as i32).map(|l| league_day(y, n.division, l))
}

/// How many teams a league names: three in the FBS and two below, fewer in
/// a league too small to fill them.
fn league_teams(division: Division, programs: usize) -> u8 {
    let most = if division == Division::FBS { 3 } else { 2 };
    match programs {
        0..=5 => 1,
        6..=7 => most.min(2),
        _ => most,
    }
}

/// How many All-America teams a division names.
fn nation_teams(division: Division) -> u8 {
    if division == Division::FBS { 3 } else { 2 }
}

/// What an honor team counts toward his program's pipeline and his
/// coaches' record (a regular's season counts 0.15): a league's three teams
/// together what its best tenth counted before.
fn impact(nation: bool, team: u8) -> f64 {
    match (nation, team) {
        (true, 1) => 1.0,
        (true, _) => 0.75,
        (false, 1) => 0.45,
        (false, 2) => 0.25,
        (false, _) => 0.2,
    }
}

/// One man's season before the voters read it.
struct Season {
    id: u32,
    program: usize,
    spot: SpotSeason,
    /// His opponents' average strength.
    faced: f64,
    returns: f64,
}

/// One man's season as the voters read it.
struct Cand {
    id: u32,
    program: usize,
    pos: Position,
    /// Against the typical starter at his position, the schedule counted.
    read: f64,
    returns: f64,
}

/// A division's season, read together: everyone who played half his team's
/// games or more.
fn candidates(w: &World, cs: &CollegeSeason, division: Division) -> Vec<Cand> {
    let mut raw: Vec<Season> = Vec::new();
    if cs.on_engine {
        for (id, b) in cs.book.iter() {
            let Some(pos) = b.pos else { continue };
            if w.programs[b.program].division != division || b.games == 0 || b.games * 2 < cs.results[b.program].games()
            {
                continue;
            }
            let l = &b.line;
            let returns = if l.kr + l.pr >= RETURNS {
                (l.kr_yds + l.pr_yds) / 10.0 + 6.0 * (l.kr_td + l.pr_td) as f64
            } else {
                0.0
            };
            let spot = (pos, stats_value(l, pos), l.grade_sum, film_weight(pos));
            raw.push(Season { id, program: b.program, spot, faced: b.opp_strength / b.games as f64, returns });
        }
    } else {
        // The stand-in keeps no stat lines: how each starter played in the
        // games it decided.
        for p in &w.people {
            if p.stage == Stage::College
                && p.last_role == Some(PlayingTime::Starter)
                && let (Some(program), Some(v)) = (p.college, p.last_performance.get())
                && w.programs[program].division == division
            {
                let spot = (p.player.position, v, 0.0, 0.0);
                raw.push(Season { id: p.player.id, program, spot, faced: 0.0, returns: 0.0 });
            }
        }
    }
    raw.sort_unstable_by_key(|s| s.id);
    let teams = raw.iter().map(|s| s.program).collect::<BTreeSet<_>>().len();
    let seasons: Vec<SpotSeason> = raw.iter().map(|s| s.spot).collect();
    let reads = super::award_vote::against_spot(&seasons, teams);
    let usual = raw.iter().map(|s| s.faced).sum::<f64>() / raw.len().max(1) as f64;
    raw.iter()
        .zip(reads)
        .map(|(s, r)| Cand {
            id: s.id,
            program: s.program,
            pos: s.spot.0,
            read: r + VOTE_SCHEDULE * (s.faced - usual),
            returns: s.returns,
        })
        .collect()
}

/// The teams one vote names, first team first. `place` is how the voters
/// see a program's season, from 1 for the best team to 0.
fn pick(cands: &[&Cand], place: &dyn Fn(usize) -> f64, teams: u8) -> Vec<Picked> {
    let vote = |c: &Cand| c.read + VOTE_TEAM * place(c.program);
    let mut order: Vec<(f64, &Cand)> = cands.iter().map(|c| (vote(c), *c)).collect();
    order.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.id.cmp(&b.1.id)));
    let mut returners: Vec<&Cand> = cands.iter().copied().filter(|c| c.returns > 0.0).collect();
    returners.sort_by(|a, b| b.returns.same_cmp(&a.returns).then(a.id.cmp(&b.id)));
    let mut used: BTreeSet<u32> = BTreeSet::new();
    let mut out: Vec<Picked> = Vec::new();
    for team in 1..=teams {
        let mut name = |c: &Cand, returner: bool| {
            used.insert(c.id).then(|| {
                out.push(Picked { id: c.id, program: c.program as u16, team, pos: c.pos, returner });
            })
        };
        for (pos, n) in SHAPE {
            order.iter().filter(|c| c.1.pos == pos).filter_map(|c| name(c.1, false)).take(n).count();
            if pos == Position::S {
                let backs = DEFENSIVE_BACKS - 4;
                order
                    .iter()
                    .filter(|c| matches!(c.1.pos, Position::CB | Position::S))
                    .filter_map(|c| name(c.1, false))
                    .take(backs)
                    .count();
            }
        }
        returners.iter().filter_map(|c| name(c, true)).take(1).count();
    }
    out
}

/// Whether an older version of the game already named this season's teams
/// for the division: honors given in an old save stay as they are.
fn named_before(w: &World, cs: &CollegeSeason, division: Division) -> bool {
    !cs.honor_teams.iter().any(|t| t.division == division && t.league.is_none())
        && w.stats.honors.values().any(|h| h.all_america.contains(&(cs.year, division)))
}

/// Noon of a day: the leagues' and the divisions' teams that come out.
pub(crate) fn day(w: &mut World, d: Date, y: &YearDates) {
    for division in Division::ALL {
        let nation = d == nation_day(y, division);
        // A league whose day has passed names its teams with the nation's
        // at the latest (a save from before leagues had a day).
        let due: BTreeMap<String, Vec<usize>> = {
            let mut m: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            for p in w.programs.iter().filter(|p| p.division == division && p.conference != "Independent") {
                let day = league_day(y, division, &p.conference);
                if d == day || nation && d > day {
                    m.entry(p.conference.clone()).or_default().push(p.id);
                }
            }
            m
        };
        if !nation && due.is_empty() {
            continue;
        }
        let Some(cs) = w.college.as_ref().filter(|c| c.started && c.year == w.year) else {
            if nation && division == Division::FBS {
                regulars(w);
            }
            continue;
        };
        if named_before(w, cs, division) {
            continue;
        }
        let cands = candidates(w, cs, division);
        let ranking: Vec<usize> = super::college::ranking(w, division).into_iter().map(|x| x.0).collect();
        let mut votes: Vec<HonorTeams> = Vec::new();
        for (league, members) in due {
            if cs.honor_teams.iter().any(|t| t.division == division && t.league.as_ref() == Some(&league)) {
                continue;
            }
            let table: Vec<usize> = ranking.iter().copied().filter(|p| members.contains(p)).collect();
            if table.len() < LEAGUE_MIN {
                continue;
            }
            // A league's voters see its table, first to last.
            let place = |p: usize| {
                table.iter().position(|&x| x == p).map_or(0.0, |k| 1.0 - k as f64 / (table.len() - 1).max(1) as f64)
            };
            let own: Vec<&Cand> = cands.iter().filter(|c| members.contains(&c.program)).collect();
            let men = pick(&own, &place, league_teams(division, table.len()));
            votes.push(HonorTeams { day: d, division, league: Some(league), men });
        }
        if nation {
            let rank: HashMap<usize, usize> = if division == Division::FBS {
                super::college::ap_ranks(w)
            } else {
                ranking.iter().take(25).enumerate().map(|(k, &p)| (p, k + 1)).collect()
            };
            let place = |p: usize| super::award_vote::rank_share(rank.get(&p).copied());
            let all: Vec<&Cand> = cands.iter().collect();
            votes.push(HonorTeams { day: d, division, league: None, men: pick(&all, &place, nation_teams(division)) });
        }
        for v in votes {
            if !v.men.is_empty() {
                announce(w, v);
            }
        }
        if nation && division == Division::FBS {
            regulars(w);
        }
    }
}

/// Books one vote's teams: each man's honors and story, his program's
/// pipeline and his coaches' credit, and the news.
fn announce(w: &mut World, v: HonorTeams) {
    let year = w.year;
    let by_id: HashMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    let nation = v.league.is_none();
    let honor = v.league.as_deref().map_or_else(|| "All-American".to_string(), league_team);
    let mut first: Vec<String> = Vec::new();
    let mut linked: Vec<(u32, String, usize)> = Vec::new();
    for m in &v.men {
        let Some(&i) = by_id.get(&m.id) else { continue };
        let c = m.program as usize;
        // His league's team already counted: the nation's adds the rest.
        let had = w.college.as_ref().unwrap().honor_teams.iter().filter(|t| nation && t.division == v.division);
        let had = had.flat_map(|t| &t.men).filter(|x| x.id == m.id).map(|x| impact(false, x.team)).fold(0.0, f64::max);
        super::recruiting::credit_impact(w, i, c, impact(nation, m.team) - had, year);
        if w.recording {
            super::records::honor_team(
                w,
                i,
                Named {
                    year: year as i16,
                    division: v.division,
                    nation,
                    team: m.team,
                    program: m.program,
                    pos: m.pos,
                    returner: m.returner,
                },
            );
        }
        let school = w.program_name(c).to_string();
        let p = &mut w.people[i];
        let age = p.row_age();
        let named = if nation { "was a" } else { "was named" };
        p.note(format!("At {age} he {named} {}-team {honor} at {school}.", team_word(m.team)));
        if m.team == 1 {
            first.push(format!("{} {} ({school})", m.spot(), p.name));
            linked.push((m.id, p.name.clone(), c));
        }
    }
    let men = first.join(", ");
    let (text, loud) = match &v.league {
        None => (
            format!("All-America teams are named, {} first team: {men}.", v.division.name()),
            if v.division == Division::FBS { Loudness::Medium } else { Loudness::Small },
        ),
        Some(_) => (format!("All-conference teams are named, {honor} first team: {men}."), Loudness::Small),
    };
    let mut e = Event::new(v.day, CalLevel::College, Kind::Award, loud, text);
    for (id, name, c) in &linked {
        e = e.person(*id, name).school_link(*c, w.program_name(*c));
    }
    w.calendar.post(e);
    w.college.as_mut().unwrap().honor_teams.push(v);
}

/// Regular signees who stayed and played grow a pipeline too (fix list
/// 2.7): high school coaches send players where earlier ones were treated
/// well. Proposed, not confirmed: a starter counts 0.15 a season, a
/// rotation player 0.07. The spin-up grows them too (minor bug 131). Once a
/// season, with the FBS All-America teams, for everyone no team named.
fn regulars(w: &mut World) {
    let honored: BTreeSet<u32> =
        w.college.iter().flat_map(|c| &c.honor_teams).flat_map(|t| &t.men).map(|m| m.id).collect();
    let rows: Vec<(usize, usize, f64)> = w
        .people
        .iter()
        .enumerate()
        .filter(|(_, p)| p.stage == Stage::College && p.transfers == 0 && !p.juco && !honored.contains(&p.player.id))
        .filter_map(|(i, p)| {
            let weight = match p.last_role {
                Some(PlayingTime::Starter) => 0.15,
                Some(PlayingTime::Rotation) => 0.07,
                _ => return None,
            };
            Some((i, p.college?, weight))
        })
        .collect();
    let year = w.year;
    for (i, c, weight) in rows {
        let (state, hs) = (w.people[i].home_state, w.people[i].hs);
        let area = w.high_schools[hs].area;
        super::program::record_impact(&mut w.programs[c], state, hs, area, weight, year);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(id: u32, pos: Position, read: f64) -> Cand {
        Cand { id, program: id as usize % 10, pos, read, returns: 0.0 }
    }

    /// The best man at each position makes the first team, the next the
    /// second, with real sizes; nobody is named twice, and a position with
    /// weaker seasons still has its men.
    #[test]
    fn a_team_is_picked_by_position() {
        let mut field = Vec::new();
        let mut id = 0;
        for pos in Position::ALL {
            for k in 0..12 {
                // Receivers' seasons all stand over the tight ends'.
                let base = if pos == Position::WR { 5.0 } else { 1.0 };
                field.push(cand(id, pos, base - 0.1 * k as f64));
                id += 1;
            }
        }
        field[3].returns = 90.0;
        field[40].returns = 40.0;
        let all: Vec<&Cand> = field.iter().collect();
        let men = pick(&all, &|_| 0.0, 2);
        for team in [1, 2] {
            let of = |p: Position| men.iter().filter(|m| m.team == team && m.pos == p && !m.returner).count();
            assert_eq!(men.iter().filter(|m| m.team == team).count(), 27);
            assert_eq!([of(Position::QB), of(Position::WR), of(Position::TE)], [1, 3, 1]);
            assert_eq!(of(Position::OT) + of(Position::IOL), 5);
            assert_eq!(of(Position::CB) + of(Position::S), 5);
            assert_eq!(of(Position::LS), 0);
        }
        let ids: BTreeSet<u32> = men.iter().map(|m| m.id).collect();
        assert_eq!(ids.len(), men.len(), "nobody is on two teams");
        let te = men.iter().filter(|m| m.pos == Position::TE && !m.returner);
        let te: Vec<u32> = te.map(|m| m.id).collect();
        assert_eq!(te, [36, 37], "first the best, then the next");
        let back: Vec<u32> = men.iter().filter(|m| m.returner).map(|m| m.id).collect();
        assert_eq!(back, [3, 40]);
    }

    /// A great season on a losing team still beats a good one on the best
    /// team; between even seasons the winner's man is named.
    #[test]
    fn winning_settles_even_seasons_only() {
        let best = |p: usize| if p == 1 { 1.0 } else { 0.0 };
        let field = [cand(1, Position::QB, 2.0), cand(2, Position::QB, 2.1)];
        let all: Vec<&Cand> = field.iter().collect();
        assert_eq!(pick(&all, &best, 1)[0].id, 1);
        let field = [cand(1, Position::QB, 2.0), cand(2, Position::QB, 3.0)];
        let all: Vec<&Cand> = field.iter().collect();
        assert_eq!(pick(&all, &best, 1)[0].id, 2);
    }

    /// 2025's real days (the ACC December 2, the SEC December 9, the AP's
    /// team December 15; the coaches' teams below the FBS December 10 to 20).
    #[test]
    fn the_teams_come_out_on_their_real_days() {
        let y = YearDates::new(2025);
        let day = |m, d| Date::ymd(2025, m, d);
        assert_eq!(y.award_finalists(), day(11, 25));
        assert_eq!(league_day(&y, Division::FBS, "ACC"), day(12, 2));
        assert_eq!(league_day(&y, Division::FBS, "SEC"), day(12, 9));
        assert_eq!(league_day(&y, Division::FCS, "Big Sky"), day(11, 25));
        assert_eq!(nation_day(&y, Division::FBS), day(12, 15));
        assert_eq!(nation_day(&y, Division::D3), day(12, 10));
        assert_eq!(nation_day(&y, Division::NAIA), day(12, 11));
        assert_eq!(nation_day(&y, Division::D2), day(12, 17));
        assert_eq!(nation_day(&y, Division::FCS), day(12, 18));
        assert_eq!(nation_day(&y, Division::JUCO), day(12, 20));
        for s in 1996..2061 {
            let y = YearDates::new(s);
            for d in Division::ALL {
                assert!(league_day(&y, d, "SEC") < nation_day(&y, d), "{s} {d:?}");
                assert_eq!(nation_day(&y, d).year(), s);
            }
        }
    }

    #[test]
    fn the_american_is_not_an_all_american() {
        assert_eq!(league_team("SEC"), "All-SEC");
        assert_eq!(league_team("American"), "All-AAC");
    }
}
