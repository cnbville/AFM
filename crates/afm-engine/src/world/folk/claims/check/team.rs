//! A team's own season line and its recruiting class in a typed fact (talk
//! arguments lane WA5): "your defense gave up 38 a game", "we led the
//! league in scoring", "a top five class in the conference", "third in the
//! country in sacks", "we took the ball away 24 times". Read from the
//! world's season tallies, which hold every team's season whoever coached
//! it, and checked for anyone who follows the team: its players, its staff,
//! its bosses, the people around it. One game's score and the polls are
//! `results`.
//!
//! Every size here is proposed, not confirmed.

use super::recruit::{count_in, tokens, truth};
use super::results;
use super::roster::{Said, each_part, has, last_season, record};
use crate::world::World;
use crate::world::class_rank;
use crate::world::folk::Team;
use crate::world::folk::claims::Truth;
use crate::world::folk::claims::rooms::UNIT_GAMES;
use crate::world::folk::persona::review;
use crate::world::tally::squads::Season;

/// Points a game said within this many of the real number are true: a coach
/// says "38 a game" of 36.9.
pub const POINTS_SLACK: f64 = 1.5;
/// Yards a game, and a season's total, within this share.
pub const SHARE_SLACK: f64 = 0.05;
/// Sacks and turnovers in all: within this many, or this share.
const COUNT_SLACK: f64 = 1.0;
const COUNT_SHARE: f64 = 0.05;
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
pub(super) const A_GAME: [&str; 5] = ["a game", "per game", "each game", "averag", "every game"];

/// Which side of the ball the words are about: true the points it scored,
/// false the ones it gave up. "Scoring defense" is the defense's.
pub(super) fn side(v: &str) -> Option<bool> {
    if has(v, &ALLOWED) { Some(false) } else { has(v, &SCORED).then_some(true) }
}

/// The season the words name for this team, and its line.
fn season(w: &World, team: Team, v: &str) -> Option<(i32, Season)> {
    let (level, id) = review::level_of(team)?;
    let y = match Said::of(w, v) {
        Said::Year(y) => y,
        Said::This => w.year,
        Said::Last => last_season(w),
        Said::Unnamed => return review::season_of(w, team),
    };
    w.tally_squad(level, y, id).filter(|s| s.games as usize >= UNIT_GAMES).map(|s| (y, s))
}

/// Everything the words can say about a team past its wins and titles: one
/// game's score, its season line, its class, its place in the polls. None
/// when they say none of it.
pub(super) fn line(w: &World, team: Team, his: Option<bool>, v: &str) -> Option<Truth> {
    // A fact with a game in it ("ten wins, and we beat Ohio 34-17") is read
    // part by part.
    if each_part(v, |part| results::game(w, team, part)).is_some() {
        return record(w, team, None, v);
    }
    class(w, team, v).or_else(|| numbers(w, team, his, v)).or_else(|| results::poll(w, team, v))
}

/// What a season line is counted in. Sacks and the ball are said from the
/// side that wants them: a defense's sacks and takeaways, an offense's
/// sacks taken and giveaways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Metric {
    Points,
    Yards,
    PassYards,
    RushYards,
    Sacks,
    Turnovers,
    /// Takeaways less giveaways.
    Margin,
}

impl Metric {
    /// The metric the words name (points when they only talk of scoring),
    /// and the side it is about when the words say: true the offense's.
    /// `side` is the side they name.
    fn named(v: &str, side: Option<bool>) -> Option<(Metric, Option<bool>)> {
        if v.contains("turnover margin") || v.contains("turnover") && has(v, &["plus ", "+"]) {
            return Some((Metric::Margin, Some(true)));
        }
        if v.contains("sack") {
            // A defense makes sacks; an offense gives them up.
            let taken =
                has(v, &["allow", "gave up", "give up", "giving up", "were sacked", "got sacked", "was sacked"]);
            return Some((Metric::Sacks, Some(taken || side == Some(true))));
        }
        let ball = ["turnover", "takeaway", "giveaway", "turned it over", "turned the ball over", "took it away"];
        if has(v, &ball) || v.contains("took the ball away") {
            let lost = ["giveaway", "turned it over", "turned the ball over", "turning it over", "committed", "lost"];
            let took = ["takeaway", "took", "forced", "created"];
            let whose = if has(v, &lost) { Some(true) } else { has(v, &took).then_some(false) };
            return Some((Metric::Turnovers, whose.or(side)));
        }
        if v.contains("yard") || has(v, &["total offense", "total defense", "passing", "pass ", "rush", "run "]) {
            let what = if has(v, &["pass", "through the air"]) {
                Metric::PassYards
            } else if has(v, &["rush", "on the ground", "run "]) {
                Metric::RushYards
            } else {
                Metric::Yards
            };
            return Some((what, side));
        }
        has(v, &["point", "scor"]).then_some((Metric::Points, side))
    }

    /// A season's total for one side: the offense's own, or what the
    /// defense allowed or took.
    fn total(self, s: &Season, offense: bool) -> f64 {
        let own = |name| s.box_of(usize::from(!offense), name);
        match self {
            Metric::Points => f64::from(if offense { s.points_for } else { s.points_against }),
            Metric::Yards => own("yards"),
            Metric::PassYards => own("pass_yards"),
            Metric::RushYards => own("rush_yards"),
            // A box counts the sacks and turnovers its own side took.
            Metric::Sacks => own("sacks"),
            Metric::Turnovers => own("turnovers"),
            Metric::Margin => s.box_of(1, "turnovers") - s.box_of(0, "turnovers"),
        }
    }

    /// A bigger number is the better one for that side.
    fn up(self, offense: bool) -> bool {
        match self {
            Metric::Margin => true,
            Metric::Sacks | Metric::Turnovers => !offense,
            _ => offense,
        }
    }

    /// A count of plays, said whole: no season has a hundred.
    fn counted(self) -> bool {
        matches!(self, Metric::Sacks | Metric::Turnovers | Metric::Margin)
    }

    /// Whether the season's line holds it (a season with no box, from a
    /// file or a league that keeps none).
    fn kept(self, s: &Season) -> bool {
        match self {
            Metric::Points => s.points_for + s.points_against > 0,
            _ => s.box_of(0, "plays") + s.box_of(0, "yards") + s.box_of(1, "yards") > 0.0,
        }
    }
}

/// A team's season number said: points, yards, sacks or turnovers, for or
/// against, a game or in all, or its place among its rivals or in the
/// country. `his` is the side of the man it is said to (a coordinator's
/// own), for words that name none ("38 a game"). None when the words are
/// about something else or a season the world has no line for.
pub(super) fn numbers(w: &World, team: Team, his: Option<bool>, v: &str) -> Option<Truth> {
    each_part(v, |part| numbers_in(w, team, his, part, v))
}

/// One part of the words ("ten wins and 17 a game" is two), with what the
/// `whole` of them says of the side and the season when it doesn't.
fn numbers_in(w: &World, team: Team, his: Option<bool>, v: &str, whole: &str) -> Option<Truth> {
    let named = side(v).or_else(|| side(whole));
    let metric = Metric::named(v, named);
    let a_game = has(v, &A_GAME);
    let game = a_game || metric.is_some() && has(whole, &A_GAME);
    let dated = Said::of(w, whole) != Said::Unnamed || has(whole, &["season", "all year"]);
    let place = place(v);
    // A side has to be known: said, the metric's own, or the coordinator's.
    let bare = metric.is_some_and(|m| m.0.counted() || his.is_some() && game);
    if named.is_none() && !bare {
        return None;
    }
    let when = if Said::of(w, v) == Said::Unnamed { whole } else { v };
    let (y, s) = season(w, team, when)?;
    if let Some((among, p)) = place {
        // A side with no metric ("a top ten defense") is points or yards:
        // coaches mean either.
        let kinds: Vec<Metric> = metric.map_or(vec![Metric::Points, Metric::Yards], |m| vec![m.0]);
        let offense = metric.and_then(|m| m.1).or(named).or(his)?;
        let holds: Vec<bool> = kinds
            .into_iter()
            .filter(|m| m.kept(&s))
            .filter_map(|m| {
                let per = move |x: &Season| m.kept(x).then(|| m.total(x, offense) / f64::from(x.games.max(1)));
                review::rank_by(w, team, y, among == Among::Nation, m.up(offense), per)
            })
            .map(|(rank, of, _)| p.holds(rank, of))
            .collect();
        return (!holds.is_empty()).then(|| truth(holds.contains(&true)));
    }
    // A number of something the line doesn't keep.
    let other =
        ["pick", "catch", "touchdown", "win", "won", "record", "first down", "third down", "penalt", "%", "percent"];
    if has(v, &other) || !(metric.is_some() || a_game || dated && v == whole) {
        return None;
    }
    let (m, whose) = metric.unwrap_or((Metric::Points, named));
    let whose = whose.or(named).or(his);
    let read = |offense| number(&s, m, offense, game, dated, w, v);
    match whose {
        Some(offense) => read(offense),
        // "We had eight turnovers": given away or taken, a coach says it of
        // either, so it is true of one or it can't be read.
        None => [read(true), read(false)].into_iter().flatten().find(|t| *t == Truth::True),
    }
}

/// A number said for one side of a season's line: a game, or in all.
fn number(s: &Season, m: Metric, offense: bool, game: bool, dated: bool, w: &World, v: &str) -> Option<Truth> {
    if !m.kept(s) {
        return None;
    }
    let bare = Said::of(w, v).counts(v).into_owned();
    let n = count_in(&tokens(&bare))?;
    if n <= 0.0 {
        return None;
    }
    let games = f64::from(s.games.max(1));
    let all = m.total(s, offense);
    // A season's count is read as it stands today: "30 sacks".
    let whole = if m.counted() { !game } else { !game && n > if m == Metric::Points { TOTAL.0 } else { TOTAL.1 } };
    if !m.counted() && all <= 0.0 || !whole && !game && !dated {
        return None;
    }
    let real = if whole { all } else { all / games };
    let slack = match m {
        _ if m.counted() && whole => COUNT_SLACK.max(COUNT_SHARE * real.abs()),
        _ if m.counted() => COUNT_SLACK / games + 0.1,
        Metric::Points if !whole => POINTS_SLACK,
        _ => SHARE_SLACK * real,
    };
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
pub(super) enum Place {
    First,
    Last,
    Top(f64),
    Bottom,
    At(f64),
}

impl Place {
    fn at(n: f64) -> Place {
        if n == 1.0 { Place::First } else { Place::At(n) }
    }

    pub(super) fn holds(self, rank: usize, of: usize) -> bool {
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

/// Among whom a place is said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Among {
    /// The conference; at the NFL the league.
    League,
    /// The country: a college team's division, a high school's state.
    Nation,
}

/// The place the words name, and among whom: the conference or the league
/// when they say so, else the country ("a top ten defense").
pub(super) fn place(v: &str) -> Option<(Among, Place)> {
    let nation = has(v, &["nation", "country", " fbs", " fcs", "in the state"]);
    let league = has(v, &["conference", "league"]);
    if !nation && !league {
        // Nobody named among whom: only a number is a place ("top ten",
        // "ranked eighth", "no. 3"). "The best defense we've had" isn't.
        let t = tokens(v);
        let at = |x: &str| t.iter().position(|y| y == x).and_then(|k| count_in(&t[k + 1..(k + 2).min(t.len())]));
        let p = match at("top") {
            Some(n) => Place::Top(n),
            None => Place::at(["no", "number", "ranked"].iter().find_map(|x| at(x)).or_else(|| ranked_ordinal(&t))?),
        };
        return Some((Among::Nation, p));
    }
    rank_said(v).map(|p| (if nation { Among::Nation } else { Among::League }, p))
}

/// "Ranked eighth": the ordinal after the word.
fn ranked_ordinal(t: &[String]) -> Option<f64> {
    let k = t.iter().position(|x| x == "ranked" || x == "finished")?;
    ordinal(t.get(k + 1)?)
}

/// "Third", "3rd": the number.
fn ordinal(x: &str) -> Option<f64> {
    let words = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    if let Some(k) = words.iter().position(|y| *y == x) {
        return Some((k + 1) as f64);
    }
    ["st", "nd", "rd", "th"].iter().find_map(|e| x.strip_suffix(e)).and_then(|x| x.parse::<f64>().ok())
}

/// The place itself: "led", "third", "no. 8", "top ten", "near the bottom".
fn rank_said(v: &str) -> Option<Place> {
    let t = tokens(v);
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
    let numbered = t.windows(2).find(|p| matches!(p[0].as_str(), "no" | "number" | "ranked"));
    if let Some(n) = numbered.and_then(|p| count_in(&p[1..])).filter(|&n| n >= 1.0) {
        return Some(Place::at(n));
    }
    if has(v, &["led ", "leading ", "best"]) || t.first().is_some_and(|x| x == "led") {
        return Some(Place::First);
    }
    t.iter().find_map(|x| ordinal(x)).map(Place::at)
}

/// A program's recruiting class said by its place in the conference or in
/// the country ("a top five class in the conference", "a top 25 class").
/// None with no class on the record.
pub(super) fn class(w: &World, team: Team, v: &str) -> Option<Truth> {
    let Team::College(p) = team else { return None };
    if !v.contains("class") {
        return None;
    }
    let (among, place) = place(v)?;
    let years = match Said::of(w, v) {
        Said::Year(y) => y..=y,
        Said::Last => last_season(w)..=last_season(w),
        _ => w.year + 1 - CLASSES..=w.year,
    };
    let holds: Vec<bool> = years
        .filter_map(|y| {
            let x = class_rank::place(w, &class_rank::kept(w, y), p);
            let (rank, of) = if among == Among::Nation { (x.rank?, x.of) } else { (x.conf_rank?, x.conf_of) };
            Some(place.holds(rank as usize, of))
        })
        .collect();
    (!holds.is_empty()).then(|| truth(holds.contains(&true)))
}
