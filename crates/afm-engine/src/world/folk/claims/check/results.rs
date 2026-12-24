//! One game's score and the polls in a typed fact: "we beat Toledo 34-17",
//! "you hung 52 on them", "we lost to Ohio last week", "top 25 team". Read
//! from the schedule pages, which hold this season's and last season's
//! games and polls for every college and NFL team, a high school's this
//! season, and your own team's past seasons.
//!
//! A score said is about a game, never a season's record or its average: it
//! is read first, so "beat them 10-7" is no 10-7 season and "52 against
//! Akron" no 52 a game.
//!
//! Every size here is proposed, not confirmed.

use super::recruit::{tokens, truth, word_number};
use super::roster::{Said, has, last_season};
use super::team::{A_GAME, Among, place, side};
use crate::world::World;
use crate::world::college::PollKind;
use crate::world::folk::Team;
use crate::world::folk::claims::Truth;
use crate::world::season_page::{self, Held, PageGame, SeasonPage};

/// A score remembered this many points off is still true.
const SCORE_SLACK: u32 = 1;
/// A margin said ("by 20"), within this many.
const MARGIN_SLACK: u32 = 3;

const WON: [&str; 9] =
    ["beat", "won", "win over", "knocked off", "blew out", "handled", "upset", "shut out", "took down"];
const LOST: [&str; 6] = ["lost", "loss", "fell to", "got beat", "got blown out", "were beaten"];
/// Words that turn the score around: said of the other side.
const THEIRS: [&str; 4] = ["against us", "on us", "beat us", "over us"];
/// The latest game, by its day.
const LATEST: [&str; 7] =
    ["last week", "last game", "last saturday", "last sunday", "last friday", "on saturday", "the other night"];

/// The seasons' pages the words can mean, newest first: the season they
/// name, or this one and the last.
fn pages(w: &World, team: Team, said: Said) -> Vec<SeasonPage> {
    let (_, id) = team.parts();
    let level = team.level();
    let held = |h| season_page::page(w, level, id, h);
    let mut all: Vec<SeasonPage> = [held(Held::This), held(Held::Last)].into_iter().flatten().collect();
    for k in season_page::kept(w, level, id) {
        if !all.iter().any(|p| p.year == k.year) {
            all.push(k.clone());
        }
    }
    let year = match said {
        Said::Year(y) => Some(y),
        Said::Last => Some(last_season(w)),
        Said::This => Some(w.year),
        Said::Unnamed => None,
    };
    match year {
        Some(y) => all.retain(|p| p.year == y),
        None => all.truncate(2),
    }
    all
}

/// The other team the words name, among those of its level: the longest
/// name that stands in them, so "Ohio State" is never Ohio.
fn named(w: &World, team: Team, v: &str) -> Option<usize> {
    let (_, me) = team.parts();
    let found = |name: &str| -> usize {
        let name = name.to_lowercase();
        // As a word of its own.
        let ok = v.match_indices(&name).any(|(k, _)| {
            let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
            edge(v[..k].chars().next_back()) && edge(v[k + name.len()..].chars().next())
        });
        if ok && !name.is_empty() { name.len() } else { 0 }
    };
    let best = |names: &mut dyn Iterator<Item = (usize, usize)>| {
        names.filter(|x| x.1 > 0).max_by_key(|x| (x.1, std::cmp::Reverse(x.0))).map(|x| x.0)
    };
    let hit = match team {
        Team::College(_) => best(&mut (0..w.programs.len()).map(|k| (k, found(w.program_name(k))))),
        Team::Nfl(_) => best(&mut (0..w.nfl.len()).map(|k| {
            let name = w.nfl_team_name(k);
            // "The Bears", "Chicago": a club goes by either half.
            let nick = name.rsplit(' ').next().map_or(0, found);
            (k, nick.max(found(&name)))
        })),
        // Many high schools share a name: only one on its own schedule.
        _ => None,
    };
    hit.filter(|&k| k != me)
}

/// Two points totals said as a score: "34-17", "34 to 17".
fn score_said(v: &str) -> Option<(u32, u32)> {
    let digits = |x: &str| x.parse::<u32>().ok().filter(|&n| n < 100);
    let t: Vec<&str> = v.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).filter(|x| !x.is_empty()).collect();
    t.iter()
        .find_map(|x| x.split_once('-').and_then(|(a, b)| Some((digits(a)?, digits(b)?))))
        .or_else(|| t.windows(3).find(|x| x[1] == "to").and_then(|x| Some((digits(x[0])?, digits(x[2])?))))
}

/// One game said against the games on the schedule. None when the words
/// are about no single game, or about one the world no longer holds.
pub(super) fn game(w: &World, team: Team, v: &str) -> Option<Truth> {
    if has(v, &A_GAME) || matches!(team, Team::Other(_)) {
        return None;
    }
    let said = Said::of(w, v);
    let bare = said.counts(v).into_owned();
    let theirs = has(v, &THEIRS);
    let words = tokens(v);
    // One word stands alone ("won", never "won't"); more are a phrase.
    let says =
        |list: &[&str]| list.iter().any(|x| if x.contains(' ') { v.contains(x) } else { words.iter().any(|y| y == x) });
    let lost = says(&LOST);
    let won = !lost && says(&WON);
    let score = score_said(&bare);
    let opp = named(w, team, v);
    let latest = has(v, &LATEST);
    // One side's points: "52 on Akron", "gave up 45 to Ohio".
    let one = || {
        let scored = side(v).unwrap_or(true) != theirs;
        let t = tokens(&bare);
        let n = t.iter().find_map(|x| word_number(x).filter(|&n| n >= 3.0 || x == "0"))? as u32;
        Some((n, scored))
    };
    // A game is a result or points tied to an opponent or a day; a score
    // past any season's record is a game's too.
    let past_record = score.is_some_and(|(a, b)| a + b > 20);
    let tied = opp.is_some() || latest || has(v, &["against", "opener", "beat ", "by "]) && (won || lost);
    if !(tied && (won || lost || score.is_some() || side(v).is_some() || has(v, &["put up", "hung", "dropped"]))
        || past_record && (won || lost || theirs))
    {
        return None;
    }
    let pages = pages(w, team, said);
    let played: Vec<&PageGame> =
        pages.iter().flat_map(|p| p.games.iter().rev()).filter(|g| g.score.is_some() && !g.cancelled).collect();
    if played.is_empty() {
        return None;
    }
    let of: Vec<&PageGame> = match opp {
        Some(k) => played.iter().copied().filter(|g| g.opp == k).collect(),
        None if latest => played.iter().copied().take(1).collect(),
        None => played.clone(),
    };
    if of.is_empty() {
        // Never met them in the seasons he remembers: false when the words
        // name the season, else it may be older than the world's pages.
        return (said != Said::Unnamed).then_some(Truth::False);
    }
    let margin = v.split("by ").nth(1).and_then(|x| word_number(x.split_whitespace().next()?)).map(|n| n as u32);
    if score.is_none() && margin.is_none() && !won && !lost && one().is_none() {
        return None;
    }
    let near = |a: u32, b: u32| a.abs_diff(b) <= SCORE_SLACK;
    let fits = |g: &PageGame| {
        let [us, them] = g.score.unwrap_or_default();
        let result = match (won, lost) {
            (true, _) => (us > them) != theirs,
            (_, true) => (us < them) != theirs,
            _ => true,
        };
        let points = match score {
            Some((a, b)) => near(a.max(b), us.max(them)) && near(a.min(b), us.min(them)),
            None => match margin {
                Some(m) => us.abs_diff(them).abs_diff(m) <= MARGIN_SLACK,
                None if won || lost => true,
                None => one().is_none_or(|(n, scored)| near(n, if scored { us } else { them })),
            },
        };
        result && points
    };
    let found = of.iter().any(|g| fits(g));
    // No opponent and no day named: a score that fits nobody may be a game
    // he puts in another season.
    (found || opp.is_some() || latest || said != Said::Unnamed).then(|| truth(found))
}

/// Its place in the polls: "ranked 12th", "a top 25 team", "number one in
/// the country". This season's polls once they are out, else the last
/// season's. None when the words are about a side of the ball, a class, a
/// beaten team, or a level with no poll.
pub(super) fn poll(w: &World, team: Team, v: &str) -> Option<Truth> {
    if side(v).is_some()
        || has(v, &["class", "beat", "against", " over ", "yard", "sack", "turnover", "schedule", "pick", "conference"])
    {
        return None;
    }
    let (Among::Nation, p) = place(v)? else { return None };
    let Team::College(j) = team else { return None };
    let cs = w.college.as_ref();
    let said = Said::of(w, v);
    let this = cs.filter(|c| c.started || !c.polls.is_empty()).map(|c| (c.year, &c.polls));
    let last = w.college_prev.as_ref().map(|c| (c.year, &w.prev_polls));
    let year = match said {
        Said::Year(y) => Some(y),
        Said::Last => Some(last_season(w)),
        Said::This => Some(w.year),
        Said::Unnamed => None,
    };
    let polls = [this, last]
        .into_iter()
        .flatten()
        .filter(|x| year.is_none_or(|y| y == x.0))
        .map(|x| x.1)
        .find(|x| x.iter().any(|p| matches!(p.kind, PollKind::Ap | PollKind::Cfp)))?;
    Some(truth(polls.iter().any(|x| {
        let at = x.top.iter().position(|&t| t == j);
        at.is_some_and(|k| p.holds(k + 1, x.top.len()))
    })))
}
