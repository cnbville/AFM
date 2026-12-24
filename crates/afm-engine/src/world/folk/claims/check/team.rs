//! A team's own season line and its recruiting class in a typed fact (talk
//! arguments lane WA5): "your defense gave up 38 a game", "we led the
//! league in scoring", "a top five class in the conference". Read from the
//! world's season tallies, which hold every team's season whoever coached
//! it, and checked for anyone who follows the team: its players, its staff,
//! its bosses, the people around it.
//!
//! Every size here is proposed, not confirmed.

use super::recruit::{count_in, tokens, truth};
use super::roster::{Said, has};
use crate::world::World;
use crate::world::folk::claims::Truth;
use crate::world::folk::claims::rooms::UNIT_GAMES;
use crate::world::folk::persona::review;
use crate::world::folk::{Team, boss};
use crate::world::tally::squads::Season;

/// Points a game said within this many of the real number are true: a coach
/// says "38 a game" of 36.9.
pub const POINTS_SLACK: f64 = 1.5;
/// Yards a game, and a season's total, within this share.
pub const SHARE_SLACK: f64 = 0.05;
/// A bigger number than this is a season's total, not a game's: points,
/// yards.
const TOTAL: (f64, f64) = (100.0, 1000.0);
/// "Near the bottom": past this share of the league.
const BOTTOM: f64 = 0.67;
/// How far back "the last classes" reaches when no year is named.
const CLASSES: i32 = 2;

const ALLOWED: [&str; 9] =
    ["gave up", "give up", "giving up", "given up", "allow", "defense", "surrender", "defensive", "opponent"];
const SCORED: [&str; 5] = ["score", "scoring", "offense", "put up", "offensive"];
const A_GAME: [&str; 5] = ["a game", "per game", "each game", "averag", "every game"];

/// Which side of the ball the words are about: true the points it scored,
/// false the ones it gave up. "Scoring defense" is the defense's.
fn side(v: &str) -> Option<bool> {
    if has(v, &ALLOWED) { Some(false) } else { has(v, &SCORED).then_some(true) }
}

/// The season the words name for this team, and its line.
fn season(w: &World, team: Team, v: &str) -> Option<(i32, Season)> {
    let (level, id) = review::level_of(team)?;
    let y = match Said::of(w, v) {
        Said::Year(y) => y,
        Said::This => w.year,
        Said::Last => w.year - 1,
        Said::Unnamed => return review::season_of(w, team),
    };
    w.tally_squad(level, y, id).filter(|s| s.games as usize >= UNIT_GAMES).map(|s| (y, s))
}

/// A team's season number said: points or yards a game for or against, a
/// season's total, or its place among its rivals in points. `his` is the
/// side of the man it is said to (a coordinator's own), for words that name
/// none ("38 a game"). None when the words are about something else, a
/// single game, or a season the world has no line for.
pub(super) fn numbers(w: &World, team: Team, his: Option<bool>, v: &str) -> Option<Truth> {
    let named = side(v);
    let points = has(v, &["point", "scor"]);
    let yards = v.contains("yard");
    let game = has(v, &A_GAME);
    let dated = Said::of(w, v) != Said::Unnamed || has(v, &["season", "all year"]);
    let place = place(v);
    if named.is_none() && !((points || yards) && his.is_some() && game) {
        return None;
    }
    let scored = named.or(his)?;
    let (y, s) = season(w, team, v)?;
    // Its place in the league or the conference, in points.
    if let Some(p) = place
        && !yards
    {
        let (rank, of, _) = review::points_rank(w, team, y, scored)?;
        return Some(truth(p.holds(rank, of)));
    }
    // One game's score, or a number of something the line doesn't keep.
    let other = ["sack", "turnover", "pick", "catch", "touchdown", "win", "first down", "third down", "penalt", "%"];
    if has(v, &other) || !(points || yards || game || dated) {
        return None;
    }
    let bare = Said::of(w, v).counts(v).into_owned();
    let n = count_in(&tokens(&bare))?;
    if n <= 0.0 {
        return None;
    }
    let games = f64::from(s.games.max(1));
    let all = if yards {
        let what = if has(v, &["pass", "through the air"]) {
            "pass_yards"
        } else if has(v, &["rush", "on the ground", "run "]) {
            "rush_yards"
        } else {
            "yards"
        };
        s.box_of(usize::from(!scored), what)
    } else {
        f64::from(if scored { s.points_for } else { s.points_against })
    };
    if all <= 0.0 {
        return None;
    }
    let total = !game && n > if yards { TOTAL.1 } else { TOTAL.0 };
    if !total && !game && !dated {
        return None;
    }
    let real = if total { all } else { all / games };
    let slack = if yards || total { SHARE_SLACK * real } else { POINTS_SLACK };
    Some(truth(if has(v, &["more than", "over ", "at least", "north of"]) {
        real >= n - slack
    } else if has(v, &["under ", "less than", "fewer than", "only ", "just "]) {
        real <= n + slack
    } else {
        (real - n).abs() <= slack
    }))
}

/// A place in the league or the conference, said.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    First,
    Last,
    Top(f64),
    Bottom,
    At(f64),
}

impl Place {
    fn holds(self, rank: usize, of: usize) -> bool {
        let r = rank as f64;
        match self {
            Place::First => rank == 1,
            Place::Last => rank == of,
            Place::Top(n) => r <= n,
            Place::Bottom => r > BOTTOM * of as f64,
            Place::At(n) => (r - n).abs() <= 1.0,
        }
    }
}

/// The place the words name among the league's teams. None for a national
/// one, which the line doesn't rank.
fn place(v: &str) -> Option<Place> {
    if !has(v, &["conference", "league"]) || has(v, &["nation", "country"]) {
        return None;
    }
    let t = tokens(v);
    let ordinal = t.iter().find_map(|x| {
        let words = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
        if let Some(k) = words.iter().position(|y| y == x) {
            return Some((k + 1) as f64);
        }
        ["st", "nd", "rd", "th"].iter().find_map(|e| x.strip_suffix(e)).and_then(|x| x.parse::<f64>().ok())
    });
    if t.iter().any(|x| x == "top") {
        return Some(Place::Top(count_in(&t).unwrap_or(3.0)));
    }
    if has(v, &["near the bottom", "bottom", "one of the worst", "among the worst"]) {
        return Some(Place::Bottom);
    }
    if has(v, &["one of the best", "among the best"]) {
        return Some(Place::Top(3.0));
    }
    if t.iter().any(|x| x == "worst" || x == "last") && !has(v, &["last year", "last season", "last fall"]) {
        return Some(Place::Last);
    }
    if has(v, &["led ", "leading ", "best", "number one", "no. 1"]) || t.first().is_some_and(|x| x == "led") {
        return Some(Place::First);
    }
    ordinal.map(|n| if n == 1.0 { Place::First } else { Place::At(n) })
}

/// A program's recruiting class said by its place in the conference ("a top
/// five class in the conference"). None for a national place, or with no
/// class on the record.
pub(super) fn class(w: &World, team: Team, v: &str) -> Option<Truth> {
    let Team::College(p) = team else { return None };
    if !v.contains("class") {
        return None;
    }
    let place = place(v)?;
    let years = match Said::of(w, v) {
        Said::Year(y) => y..=y,
        Said::Last => w.year - 1..=w.year - 1,
        _ => w.year + 1 - CLASSES..=w.year,
    };
    let of = w.programs.iter().filter(|q| q.conference == w.programs[p].conference).count();
    let ranks: Vec<u32> = years.filter_map(|y| boss::class_rank(w, p, y)).collect();
    (!ranks.is_empty()).then(|| truth(ranks.iter().any(|&r| place.holds(r as usize, of))))
}
