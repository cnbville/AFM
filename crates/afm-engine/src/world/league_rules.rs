//! Each college league's own rules, season by season: how many league games
//! a member plays, who meets for the title, where, and how a tie in the
//! standings breaks. The real rules are data (`league_schedules.csv` and
//! `league_games.csv`, a source on each row); everything that needs one, the
//! schedule, the title games, the standings and the odds, asks here.
//!
//! Real leagues changed at different times: the SEC matched its division
//! winners through 2023 and its top two from 2024, the Sun Belt still
//! matches division winners. The world plays 2020 as a full season, so the
//! pandemic's one-year rules aren't here, except the ACC's year with Notre
//! Dame in it.

use crate::same::Same;
use std::collections::{BTreeMap, HashMap, HashSet};

use super::World;
use super::college::CollegeSeason;
use super::data::{Division, LeagueKind, league_games, league_rows};
use super::geo;
use super::schedule::{GameKind, Site};

/// League games a member plays where its league has no count of its own.
const DEFAULT_GAMES: u32 = 8;

/// Members a league needs to play a title game.
const TITLE_GAME_MEMBERS: usize = 4;

/// Each member's league games in a season, in `members`' order: the league's
/// real count, no more than one against each other member. The real schools
/// that play one fewer do (five of the ACC's in 2026). When the count can't
/// come out even, one member plays one fewer, a different one each season
/// (the ACC's nine games with 17 schools from 2027).
pub(crate) fn games(w: &World, league: &str, members: &[usize], season: i32) -> Vec<u32> {
    let Some(&p) = members.first() else { return Vec::new() };
    let real = league_games(w.programs[p].division, league, season);
    let most = real.map_or(DEFAULT_GAMES, |r| r.games).min(members.len() as u32 - 1);
    let fewer = |p: usize| real.is_some_and(|r| r.games == most && r.fewer.contains(&w.programs[p].real_name));
    let mut out: Vec<u32> = members.iter().map(|&p| most - (most > 0 && fewer(p)) as u32).collect();
    if out.iter().sum::<u32>() % 2 == 1 {
        let mut full: Vec<usize> = (0..members.len()).filter(|&k| out[k] == most).collect();
        full.sort_by_key(|&k| members[k]);
        out[full[season.rem_euclid(full.len() as i32) as usize]] -= 1;
    }
    out
}

/// Who a league sends to its title game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Title {
    Divisions,
    TopTwo,
}

fn title(league: &str, season: i32) -> Option<Title> {
    let row = league_rows(league, season).find(|r| r.kind == LeagueKind::Title)?;
    Some(if row.name == "divisions" { Title::Divisions } else { Title::TopTwo })
}

/// Whether a league plays a title game in a season. The Power 4's end after
/// 2026 (the 24-team playoff); the Group of 6 keep theirs.
pub(crate) fn has_title_game(league: &str, season: i32) -> bool {
    title(league, season).is_some()
}

/// Its title game's neutral site; none is at the higher seed's.
pub(crate) fn title_site(league: &str, season: i32) -> Option<Site> {
    let row = league_rows(league, season).find(|r| r.kind == LeagueKind::Site)?;
    let mut part = row.name.split(" / ");
    let town = part.next()?;
    let state = geo::state_index(part.next()?)?;
    Some(Site { state, town, indoor: part.next() == Some("indoor") })
}

/// A league's race for its title: whether a game decides it, and the
/// standings that fill it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Race {
    pub game: bool,
    /// Its two divisions, whose winners meet, or the whole league.
    pub groups: Vec<Group>,
}

#[derive(Clone, Debug)]
pub(crate) struct Group {
    /// The division's name; empty for the whole league.
    pub name: String,
    pub members: Vec<usize>,
    /// How many of them get a place: in the title game, or as champion.
    pub places: usize,
}

impl Race {
    /// Whether division winners meet for the title.
    pub fn divisions(&self) -> bool {
        self.groups.len() > 1
    }
    /// The standings a member is in.
    pub fn group_of(&self, p: usize) -> Option<&Group> {
        self.groups.iter().find(|g| g.members.contains(&p))
    }
}

/// How a league's title is decided in a season. A league that plays its
/// division winners but has lost its divisions (`league_rota::form`) plays
/// its top two.
pub(crate) fn race(w: &World, league: &str, members: &[usize], season: i32) -> Race {
    let whole = |places| vec![Group { name: String::new(), members: members.to_vec(), places }];
    let plays = members.first().is_some_and(|&p| matches!(w.programs[p].division, Division::FBS | Division::FCS))
        && members.len() >= TITLE_GAME_MEMBERS;
    match title(league, season).filter(|_| plays) {
        None => Race { game: false, groups: whole(1) },
        Some(Title::TopTwo) => Race { game: true, groups: whole(2) },
        Some(Title::Divisions) => {
            let form = super::league_rota::form(w, league, members, &games(w, league, members, season), season);
            let group = |(name, members)| Group { name, members, places: 1 };
            let groups: Vec<Group> = form.divisions.into_iter().map(group).collect();
            Race { game: true, groups: if groups.len() == 2 { groups } else { whole(2) } }
        }
    }
}

/// One step of a league's tiebreak.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// The record among the tied, once they all played each other; short of
    /// that, a team that beat every other one.
    HeadToHead,
    /// The record against the league opponents they all played.
    Common,
    /// The record against the best placed of those opponents, then the next.
    Order,
    /// The record inside the division.
    Division,
    /// Their league opponents' records put together.
    Opponents,
    /// Wins over the whole season.
    Wins,
    /// The ranking.
    Rank,
}

fn steps(league: &str, season: i32, divisions: bool) -> Vec<Step> {
    let Some(row) = league_rows(league, season).find(|r| r.kind == LeagueKind::Tiebreak) else {
        return if divisions {
            vec![Step::HeadToHead, Step::Division, Step::Common, Step::Rank]
        } else {
            vec![Step::HeadToHead, Step::Common, Step::Rank]
        };
    };
    let step = |s: &str| match s.trim() {
        "h2h" => Step::HeadToHead,
        "common" => Step::Common,
        "order" => Step::Order,
        "division" => Step::Division,
        "opponents" => Step::Opponents,
        "wins" => Step::Wins,
        "rank" => Step::Rank,
        s => panic!("league_schedules.csv: unknown tiebreak {s}"),
    };
    row.name.split(';').map(step).collect()
}

/// A league's standings in a season, by its own tiebreaks.
pub(crate) struct Table<'a> {
    cs: &'a CollegeSeason,
    members: &'a [usize],
    race: &'a Race,
    rank: &'a HashMap<usize, usize>,
    steps: Vec<Step>,
    /// The league games played between members: (winner, loser).
    met: Vec<(usize, usize)>,
}

fn share(won: u32, lost: u32) -> f64 {
    if won + lost == 0 { 0.5 } else { won as f64 / (won + lost) as f64 }
}

impl<'a> Table<'a> {
    /// `rank` is each team's place in the ranking, from 1.
    pub fn new(
        cs: &'a CollegeSeason,
        league: &str,
        members: &'a [usize],
        race: &'a Race,
        rank: &'a HashMap<usize, usize>,
    ) -> Table<'a> {
        let inside: HashSet<usize> = members.iter().copied().collect();
        let league_game = |g: &&super::schedule::Game| {
            g.conference && g.kind == GameKind::Regular && inside.contains(&g.home) && inside.contains(&g.away)
        };
        let result =
            |g: &super::schedule::Game| g.home_won().map(|h| if h { (g.home, g.away) } else { (g.away, g.home) });
        let met = cs.games.iter().filter(league_game).filter_map(result).collect();
        Table { cs, members, race, rank, steps: steps(league, cs.year, race.divisions()), met }
    }

    /// The league record that orders the standings.
    pub fn pct(&self, t: usize) -> f64 {
        self.cs.results.get(t).map_or(0.5, |r| share(r.conf_wins, r.conf_losses))
    }

    /// The members in the running for the title, best first: a banned team
    /// isn't, nor one that played no league game (a lone school in a league
    /// it was moved into wins no title).
    pub fn eligible(&self, among: &[usize]) -> Vec<usize> {
        let in_it = |&t: &usize| {
            let r = &self.cs.results[t];
            !self.cs.banned.get(t).copied().unwrap_or(false) && r.conf_wins + r.conf_losses > 0
        };
        self.order(&among.iter().copied().filter(in_it).collect::<Vec<_>>())
    }

    /// Some members in the order of the standings: the league record first,
    /// each tie by the league's tiebreak. The first team out of a tie is
    /// taken and the rest start over, as the leagues' multi-team rules do.
    pub fn order(&self, among: &[usize]) -> Vec<usize> {
        let mut v = among.to_vec();
        v.sort_by(|&a, &b| self.pct(b).same_cmp(&self.pct(a)).then(a.cmp(&b)));
        let mut out = Vec::with_capacity(v.len());
        for level in v.chunk_by(|&a, &b| self.pct(a) == self.pct(b)) {
            let mut tied = level.to_vec();
            while !tied.is_empty() {
                let first = self.first(&tied);
                out.push(first);
                tied.retain(|&t| t != first);
            }
        }
        out
    }

    /// The first team out of a tie. A step that parts some of the tied keeps
    /// the best of them, who start over at the first step.
    fn first(&self, tied: &[usize]) -> usize {
        let mut left = tied.to_vec();
        let mut at = 0;
        while left.len() > 1 && at < self.steps.len() {
            let best = self.best(self.steps[at], &left);
            if best.len() < left.len() {
                left = best;
                at = 0;
            } else {
                at += 1;
            }
        }
        // Level on every step: the better season, then the draw.
        let season = |t: usize| self.cs.results.get(t).map_or((0.0, 0), |r| (share(r.wins, r.losses), r.wins));
        let order = |a: &usize, b: &usize| {
            let (x, y) = (season(*a), season(*b));
            x.0.same_cmp(&y.0).then(x.1.cmp(&y.1)).then(b.cmp(a))
        };
        left.into_iter().max_by(order).unwrap_or(tied[0])
    }

    /// A team's league record against some of the others.
    fn against(&self, t: usize, them: &dyn Fn(usize) -> bool) -> (u32, u32) {
        let won = self.met.iter().filter(|m| m.0 == t && them(m.1)).count() as u32;
        let lost = self.met.iter().filter(|m| m.1 == t && them(m.0)).count() as u32;
        (won, lost)
    }

    fn opponents(&self, t: usize) -> HashSet<usize> {
        self.met.iter().filter_map(|&(a, b)| (a == t).then_some(b).or((b == t).then_some(a))).collect()
    }

    /// The tied teams a step puts first; all of them when it parts nobody.
    fn best(&self, step: Step, tied: &[usize]) -> Vec<usize> {
        let top = |value: &dyn Fn(usize) -> f64| {
            let most = tied.iter().map(|&t| value(t)).fold(f64::MIN, f64::max);
            tied.iter().copied().filter(|&t| value(t) == most).collect::<Vec<usize>>()
        };
        let common = || -> Vec<usize> {
            let all = |o: &usize| !tied.contains(o) && tied.iter().all(|&t| self.opponents(t).contains(o));
            self.members.iter().copied().filter(all).collect()
        };
        let record = |t: usize, them: &dyn Fn(usize) -> bool| {
            let (won, lost) = self.against(t, them);
            share(won, lost)
        };
        match step {
            Step::HeadToHead => {
                let met = |a: usize, b: usize| self.met.iter().any(|&m| m == (a, b) || m == (b, a));
                if tied.iter().all(|&a| tied.iter().all(|&b| a == b || met(a, b))) {
                    return top(&|t| record(t, &|o| tied.contains(&o)));
                }
                let beat_all = |&t: &usize| tied.iter().all(|&o| o == t || self.met.contains(&(t, o)));
                match tied.iter().copied().find(beat_all) {
                    Some(t) => vec![t],
                    None => tied.to_vec(),
                }
            }
            Step::Common => {
                let them = common();
                top(&|t| record(t, &|o| them.contains(&o)))
            }
            Step::Order => {
                // Opponents level in the standings count together.
                let mut them = common();
                them.sort_by(|&a, &b| self.pct(b).same_cmp(&self.pct(a)).then(a.cmp(&b)));
                them.chunk_by(|&a, &b| self.pct(a) == self.pct(b))
                    .map(|level| top(&|t| record(t, &|o| level.contains(&o))))
                    .find(|best| best.len() < tied.len())
                    .unwrap_or_else(|| tied.to_vec())
            }
            Step::Division => {
                let Some(g) = self.race.groups.iter().find(|g| tied.iter().all(|t| g.members.contains(t))) else {
                    return tied.to_vec();
                };
                top(&|t| record(t, &|o| g.members.contains(&o)))
            }
            Step::Opponents => top(&|t| {
                let sum = |s: (u32, u32), o: &usize| {
                    let r = &self.cs.results[*o];
                    (s.0 + r.conf_wins, s.1 + r.conf_losses)
                };
                let (won, lost) = self.opponents(t).iter().fold((0, 0), sum);
                share(won, lost)
            }),
            Step::Wins => top(&|t| self.cs.results.get(t).map_or(0.0, |r| r.wins as f64)),
            Step::Rank => top(&|t| -(*self.rank.get(&t).unwrap_or(&999) as f64)),
        }
    }

    /// The teams sharing the league's best record (`order` from `eligible`):
    /// one champion, or co-champions, in a league without a title game.
    pub fn co_champions(&self, order: &[usize]) -> Vec<usize> {
        let Some(&first) = order.first() else { return Vec::new() };
        order.iter().copied().take_while(|&t| self.pct(t) == self.pct(first)).collect()
    }

    /// The title game's teams, the higher seed first: the division winners
    /// or the top two. `declines` asks a team that has a place against its
    /// opponent whether it turns the place down (2027 on); the next team in
    /// the same standings gets it. With nobody left in a division, the best
    /// of the rest of the league plays.
    pub fn finalists(&self, mut declines: impl FnMut(usize, usize) -> bool) -> Option<(usize, usize)> {
        let all = self.eligible(self.members);
        let lines: Vec<Vec<usize>> = if self.race.divisions() {
            self.race.groups.iter().map(|g| self.eligible(&g.members)).collect()
        } else {
            vec![all.clone(), all.clone()]
        };
        let (mut out, mut agreed): (HashSet<usize>, HashSet<usize>) = Default::default();
        loop {
            let next = |line: &[usize], not: Option<usize>| {
                line.iter().chain(&all).copied().find(|&t| !out.contains(&t) && Some(t) != not)
            };
            let a = next(&lines[0], None)?;
            let b = next(&lines[1], Some(a))?;
            let mut refused = None;
            for (t, o) in [(a, b), (b, a)] {
                if !agreed.contains(&t) && declines(t, o) {
                    refused = Some(t);
                    break;
                }
                agreed.insert(t);
            }
            if let Some(t) = refused {
                out.insert(t);
                continue;
            }
            let seed = |t: usize| all.iter().position(|&x| x == t);
            return Some(if seed(b) < seed(a) { (b, a) } else { (a, b) });
        }
    }

    /// The team that takes `p`'s place in the title game against `other`:
    /// the next one in `p`'s standings that hasn't turned it down.
    pub fn next_up(&self, p: usize, other: usize) -> Option<usize> {
        let own = self.race.group_of(p).map(|g| self.eligible(&g.members)).unwrap_or_default();
        let open = |t: &usize| *t != p && *t != other && !self.cs.declined.contains(t);
        own.into_iter().chain(self.eligible(self.members)).find(open)
    }
}

/// One of a league's standings, for the screens.
pub struct Standing {
    /// "Sun Belt East", or the league's name.
    pub name: String,
    /// "East", when division winners play for the title.
    pub division: String,
    /// Best first.
    pub teams: Vec<usize>,
    /// How many of them play for the title; none without a title game.
    pub finalists: usize,
}

impl World {
    /// A league's standings this season, or last (`prev`), as it publishes
    /// them: a table for each division when their winners play for the title,
    /// else one table, in the order of the league's own tiebreaks. The
    /// champion heads his table once the title is decided.
    pub fn college_standings(&self, teams: &[usize], prev: bool) -> Vec<Standing> {
        let Some(&p) = teams.first() else { return Vec::new() };
        let now = &self.programs[p].conference;
        let Some(cs) = (if prev { self.college_prev.as_ref() } else { self.college.as_ref() }) else {
            let name = self.conference_name(now);
            return vec![Standing { name, division: String::new(), teams: teams.to_vec(), finalists: 0 }];
        };
        // The season's own leagues, before or after realignment.
        standings(self, cs, cs.confs.get(p).map_or(now, |c| &c.1), teams)
    }
}

/// A league's standings in a season (`World::college_standings`).
pub(crate) fn standings(w: &World, cs: &CollegeSeason, league: &str, teams: &[usize]) -> Vec<Standing> {
    let Some(&p) = teams.first() else { return Vec::new() };
    let title = w.conference_name(league);
    let race = race(w, league, teams, cs.year);
    // The ranking today, or a finished season's last poll.
    let live = w.college.as_ref().is_some_and(|c| c.year == cs.year);
    let ranked: Vec<usize> = if live {
        super::college::ranking(w, w.programs[p].division).into_iter().map(|x| x.0).collect()
    } else {
        cs.polls.last().map(|p| p.top.clone()).unwrap_or_default()
    };
    let rank = ranked.into_iter().zip(1..).collect();
    let table = Table::new(cs, league, teams, &race, &rank);
    let standing = |g: &Group| {
        let mut teams = table.order(&g.members);
        // A team yet to play a league game stands below the ones that have.
        teams.sort_by_key(|&t| {
            cs.results.get(t).map_or((true, true), |r| (!r.conference_title, r.conf_wins + r.conf_losses == 0))
        });
        let name = if g.name.is_empty() { title.clone() } else { format!("{title} {}", g.name) };
        Standing { name, division: g.name.clone(), teams, finalists: if race.game { g.places } else { 0 } }
    };
    race.groups.iter().map(standing).collect()
}

/// Every league of a division that plays this season, with its members.
pub(crate) fn leagues(w: &World, division: Division) -> BTreeMap<String, Vec<usize>> {
    let mut out: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for p in w.programs.iter().filter(|p| p.division == division && !p.roster.is_empty() && p.fields_games(w.year)) {
        if !p.conference.contains("Independent") {
            out.entry(p.conference.clone()).or_default().push(p.id);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A league without steps of its own: head to head among the tied when
    /// all met, then their records against the league opponents they all
    /// played, then the ranking.
    #[test]
    fn league_ties_break_by_the_leagues_steps() {
        let w = World::empty(crate::world::WorldOptions { scale: 0.001, history_years: 0, ..Default::default() });
        let cs = super::super::college::new_season(&w);
        let (members, race) = ((0..12).collect::<Vec<usize>>(), Race::default());
        let rank: HashMap<usize, usize> = (0..12).map(|t| (t, t)).collect();
        let first = |tied: &[usize], met: &[(usize, usize)]| {
            let steps = steps("", 2010, false);
            Table { cs: &cs, members: &members, race: &race, rank: &rank, steps, met: met.to_vec() }.first(tied)
        };
        // 1 beat 2 and 3, 2 beat 3: 1 first, then 2.
        let met = [(1, 2), (1, 3), (2, 3), (4, 1)];
        assert_eq!(first(&[3, 2, 1], &met), 1);
        assert_eq!(first(&[3, 2], &met), 2);
        // 1 beat them both, who didn't meet: still 1.
        assert_eq!(first(&[3, 2, 1], &[(1, 2), (1, 3)]), 1);
        // 5 and 6 didn't meet: their records against 7 and 8, whom both
        // played, decide (5 beat both, 6 lost to 8).
        let met = [(5, 7), (5, 8), (6, 7), (8, 6)];
        assert_eq!(first(&[6, 5], &met), 5);
        // Nothing splits them: the ranking does (lower is better).
        let met = [(9, 11), (10, 11)];
        assert_eq!(first(&[10, 9], &met), 9);
    }
}
