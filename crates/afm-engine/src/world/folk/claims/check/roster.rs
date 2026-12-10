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
//! and a teammate's from your games (`stat`), your record this season or
//! the last one, your program's titles and draft picks (`record`), and
//! your program's record with young men at a spot (`young_players`).

use super::recruit::{count_in, spot_named, titles_and_picks, tokens, truth, young_at};
use crate::positions::Position;
use crate::world::World;
use crate::world::folk::claims::Kind as K;
use crate::world::folk::claims::truth::{Stated, Truth, your_player};
use crate::world::folk::scene::{Kind as Scenes, Scene};
use crate::world::folk::{Team, facts, person, promise, seen};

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
    let v = stated.value.to_lowercase();
    // The spot a program fact is about: the one the words name, else the
    // position of the man you are talking to.
    let spot = || {
        let his = him.and_then(|id| person(w, id)).map(|i| w.people[i].player.position);
        his.filter(|&p| spot_named(&v, p)).or_else(|| named_spot(&v)).or(his)
    };
    match stated.kind.as_str() {
        "record" => return record(w, team, spot(), &v).unwrap_or(Truth::Unknown),
        "young_players" => {
            let except = him.and_then(|id| person(w, id));
            return match (team, spot()) {
                (Team::College(j), Some(pos)) => young_at(w, j, pos, except, &v).unwrap_or(Truth::Unknown),
                _ => Truth::Unknown,
            };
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
        "off_field" => {
            let sheet = super::super::player(w, j);
            let case = [K::Arrest, K::CaseClosed, K::Suspended, K::RuleBreak].into_iter().any(|k| sheet.has(k));
            said(!denies(&v), case)
        }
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
        "stat" if stated.about.is_some() || !team_words(&v) => stat(w, about, &v).unwrap_or(Truth::Unknown),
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
fn team_words(v: &str) -> bool {
    tokens(v).iter().any(|x| matches!(x.as_str(), "we" | "we're" | "our" | "us" | "team" | "offense" | "defense"))
}

// ---------------------------------------------------------------------------
// A man's season (talk arguments lane WA4): his line from your games,
// which he knows as well as you do. Each part of the words with a number
// (or a grade's word) is checked: "started three games and graded well" is
// two facts, true only when both are.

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

/// The parts of a fact: "41 catches for 600 yards" is two.
fn parts(v: &str) -> Vec<String> {
    let mut out = vec![v.to_string()];
    for sep in [";", ", ", " and ", " for ", " with ", " plus "] {
        out = out.iter().flat_map(|x| x.split(sep).map(|y| y.trim().to_string()).collect::<Vec<_>>()).collect();
    }
    out.retain(|x| !x.is_empty());
    out
}

/// A man's season or his last game, said: each part with a stat in it
/// against his line. False when any part is; true when one is and none is
/// false.
fn stat(w: &World, id: u32, v: &str) -> Option<Truth> {
    let i = person(w, id)?;
    let pos = w.people[i].player.position;
    let mut games: Vec<seen::Game> = seen::games(w, id, w.today.add(-seen::SEASON_DAYS), w.today, None);
    let last = ["last game", "last week", "last time", "saturday", "friday", "sunday", "thursday", "monday night"];
    if last.iter().any(|x| v.contains(x)) {
        let k = games.iter().rposition(|g| g.line.is_some())?;
        games = vec![games.swap_remove(k)];
    }
    let mut found = None;
    for part in parts(v) {
        let Some(t) = one(&games, pos, &part) else { continue };
        if t == Truth::False {
            return Some(Truth::False);
        }
        found = Some(t);
    }
    found
}

/// One part of a stat fact.
fn one(games: &[seen::Game], pos: Position, v: &str) -> Option<Truth> {
    let t = tokens(v);
    let stat = stat_named(&t, v, pos)?;
    let played: Vec<&seen::Game> = games.iter().filter(|g| g.line.is_some()).collect();
    let mut line = crate::game::stats::StatLine::default();
    for g in &played {
        if let Some(l) = &g.line {
            line.add(l);
        }
    }
    let real = match stat {
        Stat::Starts => games.iter().filter(|g| !g.hurt && g.started()).count() as f64,
        Stat::Games => played.len() as f64,
        Stat::Snaps => f64::from(line.snaps_off + line.snaps_def + line.snaps_st),
        Stat::Grade => {
            if line.graded == 0 {
                return None;
            }
            line.grade()
        }
        Stat::PassYds => line.pass_yds,
        Stat::PassTd => f64::from(line.pass_td),
        Stat::Thrown => f64::from(line.int),
        Stat::Cmp => f64::from(line.cmp),
        Stat::Sacked => f64::from(line.sacked),
        Stat::RushYds => line.rush_yds,
        Stat::RushTd => f64::from(line.rush_td),
        Stat::Carries => f64::from(line.rush),
        Stat::RecYds => line.rec_yds,
        Stat::RecTd => f64::from(line.rec_td),
        Stat::Rec => f64::from(line.rec),
        Stat::Targets => f64::from(line.targets),
        Stat::Drops => f64::from(line.drops),
        Stat::Sacks => line.sacks,
        Stat::Tfl => line.tfl,
        Stat::Tackles => f64::from(line.tackles + line.assists),
        Stat::Picks => f64::from(line.ints),
        Stat::Breakups => f64::from(line.pbus),
        Stat::Pressures => f64::from(line.pressures),
        Stat::Forced => f64::from(line.forced_fumbles),
        Stat::Fgs => f64::from(line.fg_made.iter().sum::<u32>()),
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
    // "Every game": every one he played in.
    let every = (has("every") || has("all")) && matches!(stat, Stat::Starts | Stat::Games);
    let n = match count_in(&t) {
        Some(n) => n,
        None if every => played.len() as f64,
        None => return None,
    };
    // A season said as a game's average.
    let per_game = v.contains("a game") || v.contains("per game") || v.contains("each game");
    let real = if per_game && stat != Stat::Grade {
        if played.is_empty() {
            return None;
        }
        real / played.len() as f64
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
// or when the words say last season, last season's. A program's titles and
// draft picks are the public record a recruit reads too.

fn record(w: &World, team: Team, spot: Option<Position>, v: &str) -> Option<Truth> {
    let last_named = ["last year", "last season", "last fall", "a year ago"].iter().any(|x| v.contains(x));
    let now = facts::record_now(w, team);
    let season = if !last_named && now.0 + now.1 > 0 {
        Some(now)
    } else {
        facts::seasons(w, team, 1).last().map(|s| (s.wins, s.losses))
    };
    if let Some(r) = season {
        let t = record_words(r, v);
        if t != Truth::Unknown {
            return Some(t);
        }
    }
    let Team::College(j) = team else { return None };
    titles_and_picks(w, j, v, || {
        let pos = spot?;
        spot_named(v, pos).then(|| crate::world::folk::claims::Alumni::get(w).recent(j, pos, w.year).count() as f64)
    })
}

/// True when what was said matches what is so.
fn said(claim: bool, so: bool) -> Truth {
    if claim == so { Truth::True } else { Truth::False }
}

fn has(v: &str, words: &[&str]) -> bool {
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

/// A teammate's status: hurt, suspended, or healthy. Anything else the game
/// doesn't check.
fn status(w: &World, j: usize, v: &str, hurt: bool) -> Truth {
    if has(v, &["suspend"]) {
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
    if has(v, &["undefeated", "unbeaten", "perfect"]) {
        return said(true, lost == 0 && won > 0);
    }
    if has(v, &["winless", "haven't won", "no wins"]) {
        return said(true, won == 0 && lost > 0);
    }
    let nums: Vec<f64> = v.split(|c: char| !c.is_ascii_alphanumeric()).filter_map(number).take(2).collect();
    match nums[..] {
        [a, b] => said(true, a as u32 == won && b as u32 == lost),
        _ => Truth::Unknown,
    }
}
