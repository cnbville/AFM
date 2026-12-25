//! Facts about your own players in a typed line (live talks lane 9, LT1):
//! each looked up on the sheet or on what the room sees, plus what the
//! sheet lacks (a teammate's snap share and touches, from your games).
//!
//! Everything here is something your player can check as you say it: his
//! own body and his own case, a teammate's injury, case or place (the room
//! sees who works with the ones and who plays the snaps, never your chart;
//! `folk::seen`), and your record. So a false one is caught on the spot and
//! costs what a move against the facts costs (`talks::typed_against`); none
//! is saved as a lie. A claim about where he himself stands never reaches
//! this file: it is a promise about what he'll see (`check::fact`). A money
//! or NIL number and another club's interest read unknown: the game
//! doesn't check them, so they count for nothing either way.
//!
//! Talks that weigh what you say, lane WA4 (`docs/design/talk-arguments.md`):
//! a player knows his snaps and the chart, so these are checked too, in a
//! one-on-one and in a room of your players (your team's talk, its first
//! meeting, the council and the leaders, a position room): his own season
//! and a teammate's as the world keeps it (`stat`), your record this season or
//! the last one, your program's titles and draft picks (`record`), and
//! your program's record with young men at a spot (`young_players`).

use super::recruit::{
    count_in, number as count, spot_named, titles_and_picks, tokens, truth, win_loss, word_number, young_at,
};
use crate::game::stats::StatLine;
use crate::positions::Position;
use crate::world::World;
use crate::world::folk::claims::Kind as K;
use crate::world::folk::claims::truth::{Stated, Truth, your_player};
use crate::world::folk::scene::{Kind as Scenes, Scene};
use crate::world::folk::{Team, facts, person, promise, seen};
use crate::world::records::{self, STAT_COUNT, Stat as Book};

/// A snap share said in so many words, held against what he played: within
/// this much is true. Proposed, not confirmed.
pub const SHARE_SLACK: f64 = 0.2;
/// Touches a game said in so many words: within this many, or this share
/// of what he gets, is true. Proposed, not confirmed.
pub const TOUCH_SLACK: (f64, f64) = (3.0, 0.3);
/// The games a teammate's touches are read over (the same window as a
/// touches promise). Proposed, not confirmed.
pub const TOUCH_GAMES: usize = 4;

pub fn check(w: &World, s: &Scene, stated: &Stated) -> Truth {
    let Some(team) = Team::seat(w) else { return Truth::Unknown };
    let him = your_player(w, s);
    if him.is_none() && !room_of_yours(s) {
        return Truth::Unknown;
    }
    of_team(w, team, him, stated)
}

/// A fact about a team's record or one of its men, as someone who knows
/// that team can check it: your player and a room of them (`him` the man
/// you talk to, whom a fact that names nobody is about), and everyone
/// else who follows it (`around`, lane WA5).
pub(super) fn of_team(w: &World, team: Team, him: Option<u32>, stated: &Stated) -> Truth {
    let v = stated.value.to_lowercase();
    // The spot a program fact is about: the one the words name, else the
    // position of the man you are talking to.
    let spot = || {
        let his = him.and_then(|id| person(w, id)).map(|i| w.people[i].player.position);
        his.filter(|&p| spot_named(&v, p)).or_else(|| named_spot(&v)).or(his)
    };
    match stated.kind.as_str() {
        "record" => {
            return super::team::line(w, team, None, &v)
                .or_else(|| record(w, team, spot(), &v))
                .unwrap_or(Truth::Unknown);
        }
        "young_players" => {
            let except = him.and_then(|id| person(w, id));
            return match (team, spot()) {
                (Team::College(j), Some(pos)) => young_at(w, j, pos, except, &v).unwrap_or(Truth::Unknown),
                _ => Truth::Unknown,
            };
        }
        // The team's own season line ("our defense gave up 21 a game").
        "stat" if stated.about.is_none() && team_words(&v) => {
            return super::team::line(w, team, None, &v).unwrap_or(Truth::Unknown);
        }
        _ => {}
    }
    let Some(about) = stated.about.or(him) else { return Truth::Unknown };
    let Some(j) = person(w, about) else { return Truth::Unknown };
    if super::super::team_of(w, j) != Some(team) {
        return Truth::Unknown;
    }
    let other = Some(about) != him;
    let hurt = seen::hurt_on(w, about, w.today);
    match stated.kind.as_str() {
        "injury" => said(!healthy(&v), hurt),
        "status" => status(w, j, &v, hurt),
        "off_field" => conduct(w, j, &v),
        "depth_rank" | "role" if other => place(&v).map_or(Truth::Unknown, |first| said(first, seen::starter(w, j))),
        // A specialist's share is the kicking game's, not a side's.
        "snaps_share" if other && !w.people[j].player.position.is_specialist() => {
            share(&v).map_or(Truth::Unknown, |x| said(true, (x - promise::share_now(w, j)).abs() <= SHARE_SLACK))
        }
        "touches" if other => match (number(&v), touches(w, about)) {
            (Some(n), Some(t)) => said(true, (n - t).abs() <= TOUCH_SLACK.0.max(TOUCH_SLACK.1 * t)),
            _ => Truth::Unknown,
        },
        // A team's number said with no man named is no man's line.
        "stat" => stat(w, team, about, &v).unwrap_or(Truth::Unknown),
        _ => Truth::Unknown,
    }
}

/// A room of your players, where every man hears the line and knows what
/// the room knows (talk arguments lane WA4).
pub fn room_of_yours(s: &Scene) -> bool {
    matches!(s.kind, Scenes::TeamTalk | Scenes::TeamMeeting | Scenes::Council | Scenes::PositionRoom | Scenes::Leaders)
}

/// The position the words name, the first in the game's order.
fn named_spot(v: &str) -> Option<Position> {
    Position::ALL.into_iter().find(|&p| spot_named(v, p))
}

/// The words speak of the team ("we", "our", "the team").
pub(super) fn team_words(v: &str) -> bool {
    tokens(v).iter().any(|x| matches!(x.as_str(), "we" | "we're" | "our" | "us" | "team" | "offense" | "defense"))
}

// ---------------------------------------------------------------------------
// A man's season (talk arguments lane WA4): his line as the world keeps
// it, which he knows as well as you do (your own games when you saw the
// whole season, else the world's season books). Each part of the words
// with a number (or a grade's word) is checked: "started three games and
// graded well" is two facts, true only when both are.

/// A count said over the real one by more than this share (and one) is
/// false; under it is modesty (talk arguments lane WA1's rule for a
/// recruit's season). Proposed, not confirmed.
pub const STAT_SLACK: f64 = 0.10;
/// A grade said in so many points: within this much over his is true.
/// Proposed, not confirmed.
pub const GRADE_SLACK: f64 = 5.0;
/// "Graded well": his grade this high or more (PFF's 70, above average);
/// "graded poorly": under the average 60. Proposed, not confirmed.
pub const GRADE_WELL: f64 = 70.0;
pub const GRADE_POOR: f64 = 60.0;

/// One stat a man's line holds, as the words name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stat {
    Starts,
    Games,
    Snaps,
    Grade,
    PassYds,
    PassTd,
    Thrown,
    Cmp,
    Sacked,
    RushYds,
    RushTd,
    Carries,
    RecYds,
    RecTd,
    Rec,
    Targets,
    Drops,
    Sacks,
    Tfl,
    Tackles,
    Picks,
    Breakups,
    Pressures,
    Forced,
    Fgs,
}

/// The parts of a fact: "41 catches for 600 yards" is two, "10-3 and a
/// conference title" two, but "six and two" (a record) one.
fn parts(v: &str) -> Vec<String> {
    let mut out = vec![v.to_string()];
    for sep in [";", ", ", " and ", " for ", " with ", " plus "] {
        out = out.iter().flat_map(|x| split(x, sep)).collect();
    }
    out.retain(|x| !x.is_empty());
    out
}

/// `x` cut at each `sep`, but never between two numbers.
fn split(x: &str, sep: &str) -> Vec<String> {
    let is_number = |w: Option<&str>| {
        w.is_some_and(|w| word_number(w.trim_matches(|c: char| !c.is_ascii_alphanumeric())).is_some())
    };
    let mut out: Vec<String> = Vec::new();
    for piece in x.split(sep) {
        match out.last_mut() {
            Some(prev) if is_number(prev.split_whitespace().last()) && is_number(piece.split_whitespace().next()) => {
                prev.push_str(sep);
                prev.push_str(piece);
            }
            _ => out.push(piece.to_string()),
        }
    }
    out.iter().map(|y| y.trim().to_string()).collect()
}

/// Each part of a fact checked on its own (`parts`): false when any part
/// is, true when one is and none is false, none when no part could be
/// read. A fact with several in it ("10-3 and won the conference") is true
/// only when each is.
pub(super) fn each_part(v: &str, mut one: impl FnMut(&str) -> Option<Truth>) -> Option<Truth> {
    let mut found = None;
    for part in parts(v) {
        match one(&part) {
            Some(Truth::False) => return Some(Truth::False),
            Some(Truth::Unknown) | None => {}
            Some(t) => found = Some(t),
        }
    }
    found
}

/// A man's season or his last game, said: each part with a stat in it
/// against his line. False when any part is; true when one is and none is
/// false. Unknown when the world kept no line of what the words name.
pub(super) fn stat(w: &World, team: Team, id: u32, v: &str) -> Option<Truth> {
    let i = person(w, id)?;
    let pos = w.people[i].player.position;
    let last = ["last game", "last week", "last time", "saturday", "friday", "sunday", "thursday", "monday night"];
    let season = if last.iter().any(|x| v.contains(x)) { last_game(w, id)? } else { season(w, team, i, v)? };
    each_part(v, |part| one(&season, pos, part))
}

/// What a stat fact is checked against: his totals, the games he played,
/// and (where the books know it) the games he was there and healthy for
/// with his starts in them.
pub(super) struct Season {
    pub(super) line: [f32; STAT_COUNT],
    pub(super) games: u32,
    /// The games he was there and healthy for, and his starts in them.
    pub(super) seen: Option<(u32, u32)>,
}

impl Season {
    /// Your own games, summed.
    fn of_games(gs: &[seen::Game]) -> Season {
        let mut line = StatLine::default();
        for l in gs.iter().filter_map(|g| g.line.as_ref()) {
            line.add(l);
        }
        let fit: Vec<&seen::Game> = gs.iter().filter(|g| !g.hurt).collect();
        Season {
            line: records::from_line(&line),
            games: gs.iter().filter(|g| g.line.is_some()).count() as u32,
            seen: Some((fit.len() as u32, fit.iter().filter(|g| g.started()).count() as u32)),
        }
    }

    /// A season from the world's books: his starts are known only when he
    /// played no game.
    fn kept(line: [f32; STAT_COUNT], games: u32) -> Season {
        Season { line, games, seen: (games == 0).then_some((0, 0)) }
    }

    pub(super) fn get(&self, k: Book) -> f64 {
        f64::from(self.line[k as usize])
    }
}

/// His last game your staff saw him play.
fn last_game(w: &World, id: u32) -> Option<Season> {
    let mut gs = seen::games(w, id, w.today.add(-seen::SEASON_DAYS), w.today, None);
    let k = gs.iter().rposition(|g| g.line.is_some())?;
    Some(Season::of_games(&[gs.swap_remove(k)]))
}

/// The season the words name ("last year" the one before this one), else
/// the one the screens show: this one once it has a game, else the last.
/// Your own games give it whole when you have coached his team since its
/// first game. Else the world's books do, which keep every game whoever
/// coached him: a coach new to the job talks about a season he didn't
/// see, and his player knows it. None when the world kept no line of that
/// season for his team (history played without lines).
fn season(w: &World, team: Team, i: usize, v: &str) -> Option<Season> {
    let s = match Said::of(w, v) {
        Said::Year(y) => y,
        Said::Last => last_season(w),
        _ => w.season_shown(team.level()),
    };
    season_in(w, team, i, s)
}

/// His season `s` as the claim check reads it (`season`), for what he
/// knows of it on the talk mind's picture (`known`).
pub(super) fn season_in(w: &World, team: Team, i: usize, s: i32) -> Option<Season> {
    let id = w.people[i].player.id;
    let days = w.season_days(s);
    let gs = seen::games(w, id, days.start, days.end.add(-1), None);
    if !gs.is_empty() && saw_whole(w, s) {
        return Some(Season::of_games(&gs));
    }
    if let Some(pro) = w.people[i].pro.as_ref() {
        let x = pro.seasons.iter().rev().find(|x| x.year == s)?;
        let line = records::from_line(&x.stats);
        return Some(Season { line, games: x.games, seen: Some((x.games, x.starts)) });
    }
    let open = match team {
        Team::College(_) => w
            .college
            .as_ref()
            .filter(|c| c.started && c.year == s)
            .map(|c| c.book.get(&id).map(|l| (records::from_line(&l.line), l.games))),
        Team::High(_) if s == w.season_now() => Some(
            crate::world::hs_year::running_line(w, i)
                .map(|(_, games, x)| (crate::world::marks::hs_all(&x), u32::from(games))),
        ),
        _ => None,
    };
    let row = match open {
        Some(row) => row,
        None => w.stats.by_player.get(&id).and_then(|ks| {
            ks.iter()
                .rev()
                .map(|&k| &w.stats.seasons[k as usize])
                .find(|r| i32::from(r.year) == s)
                .map(|r| (r.s.to_array(), u32::from(r.games)))
        }),
    };
    match row {
        Some((line, games)) => Some(Season::kept(line, games)),
        None => team_kept(w, team, s, open.is_some()).then(|| Season::kept([0.0; STAT_COUNT], 0)),
    }
}

/// You have coached your team since before season `s`'s first game, so
/// your own games are all of it: hired before it, or in the offseason
/// before your first. A coach hired during a season has that season as
/// his first and as his label (`Job::since`) and saw only the rest of it.
fn saw_whole(w: &World, s: i32) -> bool {
    let job = crate::world::folk::persona::makeup::your_coach(w).and_then(|k| w.coaches[k].job.as_ref());
    job.is_some_and(|j| j.first_season() < s || (j.first_season() == s && j.since < s))
}

/// The world kept season `s`'s lines for his team: one of its men has one
/// (`open`: the season being played, in its running book).
fn team_kept(w: &World, team: Team, s: i32, open: bool) -> bool {
    let roster: &[usize] = match team {
        Team::College(p) => &w.programs[p].roster,
        Team::High(h) => &w.high_schools[h].roster,
        _ => return false,
    };
    roster.iter().any(|&k| {
        let id = w.people[k].player.id;
        if open {
            return match team {
                Team::College(_) => w.college.as_ref().is_some_and(|c| c.book.contains_key(&id)),
                _ => crate::world::hs_year::running_line(w, k).is_some(),
            };
        }
        w.stats
            .by_player
            .get(&id)
            .is_some_and(|ks| ks.iter().any(|&x| i32::from(w.stats.seasons[x as usize].year) == s))
    })
}

/// One part of a stat fact.
fn one(s: &Season, pos: Position, v: &str) -> Option<Truth> {
    let t = tokens(v);
    let stat = stat_named(&t, v, pos)?;
    let real = match stat {
        Stat::Starts => f64::from(s.seen?.1),
        Stat::Games => f64::from(s.games),
        Stat::Snaps => s.get(Book::SnapsOff) + s.get(Book::SnapsDef) + s.get(Book::SnapsSt),
        Stat::Grade => {
            let graded = s.get(Book::Graded);
            if graded <= 0.0 {
                // A grade for a man who played no game is false; one the
                // world kept no grade for is unknown.
                return (s.games == 0).then_some(Truth::False);
            }
            StatLine { grade_sum: s.get(Book::GradeSum), graded: graded as u32, ..StatLine::default() }.grade()
        }
        Stat::PassYds => s.get(Book::PassYds),
        Stat::PassTd => s.get(Book::PassTd),
        Stat::Thrown => s.get(Book::Int),
        Stat::Cmp => s.get(Book::Cmp),
        Stat::Sacked => s.get(Book::Sacked),
        Stat::RushYds => s.get(Book::RushYds),
        Stat::RushTd => s.get(Book::RushTd),
        Stat::Carries => s.get(Book::Rush),
        Stat::RecYds => s.get(Book::RecYds),
        Stat::RecTd => s.get(Book::RecTd),
        Stat::Rec => s.get(Book::Rec),
        Stat::Targets => s.get(Book::Targets),
        Stat::Drops => s.get(Book::Drops),
        Stat::Sacks => s.get(Book::Sacks),
        Stat::Tfl => s.get(Book::Tfl),
        Stat::Tackles => s.get(Book::Tackles),
        Stat::Picks => s.get(Book::Ints),
        Stat::Breakups => s.get(Book::Pbus),
        Stat::Pressures => s.get(Book::Pressures),
        Stat::Forced => s.get(Book::ForcedFumbles),
        Stat::Fgs => s.get(Book::FgMade),
    };
    let has = |x: &str| t.iter().any(|y| y.starts_with(x));
    // A grade said as a word.
    if stat == Stat::Grade && count_in(&t).is_none() {
        let well = ["well", "good", "great", "high", "out well", "strong"];
        let poor = ["poor", "bad", "low", "badly", "terrible", "rough"];
        return if well.iter().any(|x| has(x)) {
            Some(truth(real >= GRADE_WELL))
        } else if poor.iter().any(|x| has(x)) {
            Some(truth(real < GRADE_POOR))
        } else {
            None
        };
    }
    // "Every game": every one he was there and healthy for. None at all is
    // never every one ("you started every game" to a man who played none).
    let every = (has("every") || has("all")) && matches!(stat, Stat::Starts | Stat::Games);
    let n = match count_in(&t) {
        Some(n) => n,
        None if every => match s.seen?.0 {
            0 => return Some(Truth::False),
            k => f64::from(k),
        },
        None => return None,
    };
    // A season said as a game's average.
    let per_game = v.contains("a game") || v.contains("per game") || v.contains("each game");
    let real = if per_game && stat != Stat::Grade {
        if s.games == 0 {
            return None;
        }
        real / f64::from(s.games)
    } else {
        real
    };
    if stat == Stat::Grade {
        return Some(truth(n <= real + GRADE_SLACK));
    }
    // "Only two catches": the most he had, said as a jab.
    let only = ["only", "just", "barely", "not even", "no more than", "fewer than", "under"];
    if only.iter().any(|x| v.contains(x)) {
        return Some(truth(real <= n * (1.0 + STAT_SLACK) + 1.0));
    }
    // Games and starts he counts exactly; a number he can only add up is
    // true within the slack.
    if matches!(stat, Stat::Starts | Stat::Games) {
        return Some(truth(n <= real));
    }
    Some(truth(n <= real * (1.0 + STAT_SLACK) + 1.0))
}

/// The stat the words name, by the man's position where they don't say
/// which yards or touchdowns.
fn stat_named(t: &[String], v: &str, pos: Position) -> Option<Stat> {
    use Position as P;
    let has = |x: &str| t.iter().any(|y| y.starts_with(x));
    let run = has("rush") || has("run") || has("ground");
    let pass = has("pass") || has("throw") || has("threw");
    let rec = has("receiv") || has("catch") || has("caught");
    let by_pos = |qb: Stat, rb: Stat, wr: Stat| match pos {
        P::QB => Some(qb),
        P::RB => Some(rb),
        P::WR | P::TE => Some(wr),
        _ => None,
    };
    Some(if has("grade") || has("graded") {
        Stat::Grade
    } else if has("start") {
        Stat::Starts
    } else if has("snap") {
        Stat::Snaps
    } else if has("sacked") {
        Stat::Sacked
    } else if has("sack") {
        Stat::Sacks
    } else if has("tfl") || v.contains("for loss") {
        Stat::Tfl
    } else if has("tackle") {
        Stat::Tackles
    } else if has("interception") || t.iter().any(|y| matches!(y.as_str(), "pick" | "picks" | "int" | "ints")) {
        if pos == P::QB { Stat::Thrown } else { Stat::Picks }
    } else if has("breakup") || has("pbu") || v.contains("broken up") || has("deflect") {
        Stat::Breakups
    } else if has("pressure") {
        Stat::Pressures
    } else if has("forced") && has("fumble") {
        Stat::Forced
    } else if has("drop") {
        Stat::Drops
    } else if has("fg") || v.contains("field goal") {
        Stat::Fgs
    } else if has("yard") {
        if run {
            Stat::RushYds
        } else if pass {
            Stat::PassYds
        } else if rec {
            Stat::RecYds
        } else {
            by_pos(Stat::PassYds, Stat::RushYds, Stat::RecYds)?
        }
    } else if has("touchdown") || has("td") || has("score") {
        if run {
            Stat::RushTd
        } else if pass {
            Stat::PassTd
        } else if rec {
            Stat::RecTd
        } else {
            by_pos(Stat::PassTd, Stat::RushTd, Stat::RecTd)?
        }
    } else if has("complet") {
        Stat::Cmp
    } else if has("reception") || has("catch") || has("caught") {
        Stat::Rec
    } else if has("target") {
        Stat::Targets
    } else if has("carr") {
        Stat::Carries
    } else if has("game") && (has("play") || has("appear") || has("dress")) {
        Stat::Games
    } else {
        return None;
    })
}

// ---------------------------------------------------------------------------
// Your record and your program's (talk arguments lane WA4). This season's
// record, once it has a game, as the room saw it; before the first game,
// last season's; or the season the words name. A title won in a season is
// that season's; a program's count of titles and its draft picks are the
// public record a recruit reads too. Each fact in the words is checked on
// its own ("10-3 and won the conference" is two).

/// Words that name the season before the one under way.
const LAST_SEASON: [&str; 4] = ["last year", "last season", "last fall", "a year ago"];

/// The season "last year" names: the year before today's on the calendar.
/// In January that is the season just played, though the football year
/// still runs, and from the spring on the one before the season ahead.
pub(super) fn last_season(w: &World) -> i32 {
    w.today.year() - 1
}

/// "Two years ago": how many years back the words go, with where they
/// stand in them.
fn years_ago(v: &str) -> Option<(i32, std::ops::Range<usize>)> {
    ["years ago", "seasons ago", "falls ago"].iter().find_map(|x| {
        let end = v.find(x)?;
        let n = v[..end].split_whitespace().last()?;
        let start = v[..end].trim_end().len() - n.len();
        let back = word_number(n).filter(|n| (2.0..=30.0).contains(n))? as i32;
        Some((back, start..end + x.len()))
    })
}

/// Words that name the season under way.
const THIS_SEASON: [&str; 3] = ["this year", "this season", "this fall"];

/// Words that make a record a split, which no row keeps: in the
/// conference, at home, against ranked teams.
const SPLITS: [&str; 11] =
    ["conference", "league", "home", "road", "away", "division", "bowl", "playoff", "ranked", "against", "versus"];

/// A record said without its numbers.
const UNBEATEN: [&str; 3] = ["undefeated", "unbeaten", "perfect"];
const WINLESS: [&str; 3] = ["winless", "haven't won", "no wins"];

/// The season a record fact names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Said {
    /// A year said: "in 2019".
    Year(i32),
    /// The season under way: "this year".
    This,
    /// The one before it: "last year".
    Last,
    /// None named.
    Unnamed,
}

impl Said {
    pub(super) fn of(w: &World, v: &str) -> Said {
        let year = v
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|x| x.parse::<i32>().ok())
            .find(|y| (1869..=w.year).contains(y));
        match year {
            Some(y) => Said::Year(y),
            None if years_ago(v).is_some() => Said::Year(w.today.year() - years_ago(v).map_or(0, |x| x.0)),
            None if has(v, &THIS_SEASON) => Said::This,
            None if has(v, &LAST_SEASON) => Said::Last,
            None => Said::Unnamed,
        }
    }

    /// The words with the year they name taken out, so it isn't read as a
    /// count ("the national title in 2019").
    pub(super) fn counts(self, v: &str) -> std::borrow::Cow<'_, str> {
        let v: std::borrow::Cow<str> = match years_ago(v) {
            Some((_, at)) => format!("{} {}", &v[..at.start], &v[at.end..]).into(),
            None => v.into(),
        };
        match self {
            Said::Year(y) => v.replace(&y.to_string(), " ").into(),
            _ => v,
        }
    }

    /// The team's finished season it names, from its rows (newest last):
    /// that year's, this season's once it is over, last year's
    /// (`last_season`), or with none named the newest.
    pub(super) fn row(self, w: &World, rows: &[facts::Season]) -> Option<(u32, u32, bool, bool)> {
        let s = &rows[self.at(w, rows)?];
        Some((s.wins, s.losses, s.conference, s.champion))
    }

    /// That season's place in its rows.
    fn at(self, w: &World, rows: &[facts::Season]) -> Option<usize> {
        match self {
            Said::Year(y) => rows.iter().position(|s| s.year == y),
            Said::This => rows.len().checked_sub(1).filter(|&k| rows[k].year == w.year),
            Said::Last => rows.iter().rposition(|s| s.year <= last_season(w)),
            Said::Unnamed => rows.len().checked_sub(1),
        }
    }
}

/// A season's wins said without its losses: "ten wins", "won ten games",
/// "a ten-win season", "from five wins to ten" (`from` the season before
/// it). Before it only "10-3" was a record, so the way coaches mostly say
/// it was never checked and moved nobody.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wins {
    from: Option<u32>,
    n: u32,
    /// "At least nine", "nine or more".
    least: bool,
}

/// The wins the words count, none when they count a split, a streak or
/// wins over somebody.
fn wins_said(v: &str) -> Option<Wins> {
    // "Last year" is a season; "the last ten" and "the past two" aren't.
    let bare = LAST_SEASON.iter().fold(v.to_string(), |s, x| s.replace(x, " "));
    if split_record(&bare) || has(&bare, &["straight", "in a row", " over ", "last ", "past ", "combined"]) {
        return None;
    }
    let t = tokens(v);
    let num = |k: usize| t.get(k).and_then(|x| word_number(x)).filter(|n| n.fract() == 0.0 && *n <= 20.0);
    let is = |k: usize, words: &[&str]| t.get(k).is_some_and(|x| words.contains(&x.as_str()));
    let k = (0..t.len()).find(|&k| {
        num(k).is_some()
            && !is(k, &["a", "an", "single", "lone"])
            && (is(k + 1, &["win", "wins"])
                || is(k + 1, &["game", "games"]) && t[..k].iter().rev().take(3).any(|x| x == "won" || x == "win")
                || is(k + 1, &["game"]) && is(k + 2, &["winner", "winners"]))
    })?;
    let least = has(v, &["at least", "or more", "more than"]);
    // "From five wins to ten".
    let to = (k + 1..t.len()).take(4).find(|&j| t[j] == "to").and_then(|j| num(j + 1));
    Some(match to {
        Some(n) => Wins { from: num(k).map(|x| x as u32), n: n as u32, least },
        None => Wins { from: None, n: num(k)? as u32, least },
    })
}

/// A part of a record fact that counts wins ("ten wins last year", "five
/// wins two years ago", "double the season before"), against the season it
/// names itself, else the one the whole fact names.
pub(super) fn wins(
    w: &World,
    rows: &[facts::Season],
    now: (u32, u32),
    whole: Said,
    part: &str,
    modest: bool,
) -> Option<Truth> {
    let said = match Said::of(w, part) {
        Said::Unnamed => whole,
        x => x,
    };
    if has(part, &["double", "twice"]) && has(part, &["before", "previous", "prior"]) {
        let k = whole.at(w, rows)?;
        return Some(truth(rows[k].wins >= 2 * rows.get(k.checked_sub(1)?)?.wins));
    }
    let x = wins_said(part)?;
    // "Five wins the year before, ten last year": the season before the one
    // the whole fact names.
    if x.from.is_none() && Said::of(w, part) == Said::Unnamed && has(part, &YEAR_BEFORE) {
        let before = rows.get(whole.at(w, rows)?.checked_sub(1)?)?;
        return Some(truth(if modest || x.least { x.n <= before.wins } else { x.n == before.wins }));
    }
    wins_truth(w, rows, now, said, x, modest)
}

/// Words for the season before the one a fact names.
const YEAR_BEFORE: [&str; 4] = ["the year before", "the season before", "the previous year", "the previous season"];

/// A season's wins against the rows: the season the words name, or the one
/// under way (`now`) when they name none and it has games. `modest` takes
/// fewer than the real number as true (a recruit hears modesty).
fn wins_truth(w: &World, rows: &[facts::Season], now: (u32, u32), said: Said, x: Wins, modest: bool) -> Option<Truth> {
    let open = matches!(said, Said::Unnamed | Said::This) && now.0 + now.1 > 0;
    let at = |n: u32, real: u32| if modest || x.least { n <= real } else { n == real };
    if open && x.from.is_none() {
        // A finished season's count said with no year ("a ten-win team")
        // is the last one's as well as this one's.
        let last = (said == Said::Unnamed).then(|| Said::Last.row(w, rows)).flatten();
        return Some(truth(at(x.n, now.0) || last.is_some_and(|r| at(x.n, r.0))));
    }
    let k = said.at(w, rows)?;
    let won = rows[k].wins;
    if let Some(from) = x.from {
        let before = rows.get(k.checked_sub(1)?)?.wins;
        return Some(truth(at(x.n, won) && from == before));
    }
    Some(truth(at(x.n, won)))
}

/// A won-lost record said is a split the rows don't keep.
pub(super) fn split_record(v: &str) -> bool {
    has(v, &SPLITS)
}

pub(super) fn record(w: &World, team: Team, spot: Option<Position>, v: &str) -> Option<Truth> {
    let rows = facts::seasons(w, team, usize::MAX);
    let said = Said::of(w, v);
    let now = facts::record_now(w, team);
    each_part(v, |part| {
        if let Some(t) = super::results::game(w, team, part) {
            return Some(t);
        }
        // A won-lost record (overall: a split is no row's) is only that.
        if win_loss(part).is_some() || has(part, &UNBEATEN) || has(part, &WINLESS) {
            if split_record(part) {
                return None;
            }
            let r = match said {
                Said::Unnamed | Said::This if now.0 + now.1 > 0 => Some(now),
                _ => said.row(w, &rows).map(|s| (s.0, s.1)),
            };
            return r.map(|r| record_words(r, part));
        }
        if let Some(t) = wins(w, &rows, now, said, part, false) {
            return Some(t);
        }
        let Team::College(j) = team else { return None };
        if let Some(t) = title_won(w, j, &rows, said, part) {
            return Some(t);
        }
        titles_and_picks(w, j, &said.counts(part), || {
            let pos = spot?;
            spot_named(part, pos)
                .then(|| crate::world::folk::claims::Alumni::get(w).recent(j, pos, w.year).count() as f64)
        })
    })
}

/// A title won in one season ("won the conference last year", "SEC
/// champions", "the national title in 2019"): that season's row says, and
/// a season not over or not kept is unknown. None when the words name no
/// title, or count them: "two conference titles", and one with no season
/// ("a conference title"), are the program's count (`titles_and_picks`).
pub(super) fn title_won(w: &World, j: usize, rows: &[facts::Season], said: Said, v: &str) -> Option<Truth> {
    let league = w.programs[j].conference.to_lowercase();
    let t = tokens(v);
    let named = !league.is_empty() && if league.contains(' ') { v.contains(&league) } else { t.contains(&league) };
    let conference = (v.contains("conference") || named || has(v, &["won the league", "league title"]))
        && has(v, &["won", "win", "title", "champ", "crown"]);
    let national = !v.contains("conference")
        && !named
        && has(
            v,
            &[
                "national title",
                "national championship",
                "national champ",
                "natty",
                "won it all",
                "title",
                "championship",
                "ring",
            ],
        );
    if !conference && !national {
        return None;
    }
    let n = count(&said.counts(v));
    if !n.is_none_or(|n| n == 1.0 && said != Said::Unnamed) {
        return None;
    }
    Some(said.row(w, rows).map_or(Truth::Unknown, |s| truth(if conference { s.2 } else { s.3 })))
}

/// True when what was said matches what is so.
fn said(claim: bool, so: bool) -> Truth {
    if claim == so { Truth::True } else { Truth::False }
}

pub(super) fn has(v: &str, words: &[&str]) -> bool {
    words.iter().any(|x| v.contains(x))
}

/// The words say he is fine, not hurt.
fn healthy(v: &str) -> bool {
    has(v, &["healthy", "cleared", "not hurt", "fine", "full go", "100", "no injur", "isn't hurt", "is not hurt"])
}

/// The words deny a case.
fn denies(v: &str) -> bool {
    has(v, &["clean", "no case", "never", "nothing", "no trouble", "no record", "not in trouble"])
}

/// An off-field claim against his record and his case now (Cain's Jalen
/// Brooks talk, 2026-12-16). Before it a claim was held against the fact
/// sheet alone, which keeps only what is running today, so "you were
/// suspended in 2025" read as a lie he knows to a man who sat that season.
///
/// A denial with "never" or "no record" is of his whole record; any other
/// denial ("he's clean", "no case") is of today. A claim that he was in
/// trouble is true when his record or today's sheet has it: what the words
/// name (a suspension or anything that sat him, a dismissal, an arrest or
/// a charge), in the year they name. Words that say it is running now
/// ("is suspended", "right now") are held to today alone.
fn conduct(w: &World, j: usize, v: &str) -> Truth {
    use crate::world::folk::claims::record::{self, Mark};
    let sheet = super::super::player(w, j);
    let now = [K::Arrest, K::CaseClosed, K::Suspended, K::RuleBreak].into_iter().any(|k| sheet.has(k));
    let book = record::record(w, j);
    if denies(v) {
        let ever = has(v, &["never", "no record", "ever"]);
        return said(false, now || (ever && !book.is_empty()));
    }
    if now_words(v) && !past(v) {
        return said(true, now);
    }
    let years = years_in(v);
    let fits = |m: &Mark| {
        if has(v, &["dismiss", "kicked off", "kicked out", "thrown off"]) {
            matches!(m, Mark::Dismissed)
        } else if has(
            v,
            &[
                "suspend",
                "ineligib",
                "sat out",
                "sit out",
                "held out",
                "kept him",
                "kept you",
                "not allowed",
                "didn't allow",
                "did not allow",
                "banned",
            ],
        ) {
            m.sat()
        } else if has(v, &["arrest", "charged", "dui", "drug", "fight", "police", "jail", "court"]) {
            matches!(m, Mark::Trouble(_))
        } else {
            true
        }
    };
    let found = book.iter().any(|e| fits(&e.mark) && (years.is_empty() || years.iter().any(|&y| e.in_year(y))));
    // A case running today, said with no year or this one.
    let today = now && (years.is_empty() || years.contains(&w.year));
    said(true, found || today)
}

/// The words say it is running now.
fn now_words(v: &str) -> bool {
    has(v, &["right now", "currently", " is suspended", "is out", "still suspended", " now"]) || v.starts_with("now")
}

/// The words say it was before: a past tense or a year.
fn past(v: &str) -> bool {
    has(v, &["was ", "were ", "had been", "last year", "last season", " ago", "back in", "before"])
        || !years_in(v).is_empty()
}

/// The calendar years the words name.
fn years_in(v: &str) -> Vec<i32> {
    tokens(v).iter().filter_map(|t| t.parse::<i32>().ok()).filter(|y| (1950..=2200).contains(y)).collect()
}

/// A teammate's status: hurt, suspended, or healthy. Anything else the game
/// doesn't check.
fn status(w: &World, j: usize, v: &str, hurt: bool) -> Truth {
    if has(v, &["suspend"]) {
        // Suspended before, not now: his record (`record`).
        if past(v) && !now_words(v) {
            return conduct(w, j, v);
        }
        let out = super::super::player(w, j).has(K::Suspended);
        return said(!has(v, &["not suspend", "no longer suspend"]), out);
    }
    if healthy(v) || has(v, &["back"]) && !has(v, &["back injur", "back spasm", "his back"]) {
        return said(false, hurt);
    }
    if has(v, &["hurt", "injur", "out for", "sidelined", "banged up", "in a boot", "can't go", "won't play"]) {
        return said(true, hurt);
    }
    Truth::Unknown
}

/// A place in the words: Some(true) a starter, Some(false) not one.
fn place(v: &str) -> Option<bool> {
    if has(v, &["backup", "second", "2nd", "twos", "bench", "third", "3rd", "scout", "not start", "isn't start"]) {
        return Some(false);
    }
    has(v, &["start", "first", "1st", "the ones", "number one", "no. 1", "our guy", "the guy", "the man"])
        .then_some(true)
}

/// A snap share in the words: a percent, or "all", "most", "half", "few".
fn share(v: &str) -> Option<f64> {
    if let Some(n) = number(v)
        && v.contains('%')
    {
        return Some((n / 100.0).clamp(0.0, 1.0));
    }
    [
        (&["every snap", "all the snaps", "all of them"][..], 0.95),
        (&["most"][..], 0.7),
        (&["half"][..], 0.5),
        (&["barely", "hardly", "a few", "no snaps", "doesn't play"][..], 0.05),
    ]
    .into_iter()
    .find(|(w, _)| has(v, w))
    .map(|x| x.1)
}

/// The first number in the words, in digits or as a word up to twenty.
fn number(v: &str) -> Option<f64> {
    const WORDS: [&str; 21] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
        "twenty",
    ];
    for t in v.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
        if let Ok(n) = t.trim_end_matches('.').parse::<f64>() {
            return Some(n);
        }
        if let Some(n) = WORDS.iter().position(|x| *x == t) {
            return Some(n as f64);
        }
    }
    None
}

/// Touches a game (carries and targets) over his last healthy games with
/// you; None before he has played.
fn touches(w: &World, id: u32) -> Option<f64> {
    let gs: Vec<seen::Game> = seen::games(w, id, w.today.add(-seen::SEASON_DAYS), w.today, None);
    let last: Vec<&seen::Game> = gs.iter().rev().filter(|g| !g.hurt && g.line.is_some()).take(TOUCH_GAMES).collect();
    (!last.is_empty()).then(|| last.iter().map(|g| g.touches() as f64).sum::<f64>() / last.len() as f64)
}

/// Your record as said ("6-2", "six and two", "undefeated", "winless")
/// against the season's record, which he knows to the game.
fn record_words((won, lost): (u32, u32), v: &str) -> Truth {
    if has(v, &UNBEATEN) {
        return said(true, lost == 0 && won > 0);
    }
    if has(v, &WINLESS) {
        return said(true, won == 0 && lost > 0);
    }
    match win_loss(v) {
        Some((a, b)) => said(true, a == won && b == lost),
        None => Truth::Unknown,
    }
}
