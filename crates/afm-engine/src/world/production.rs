//! What a man's college seasons say about him (Cain, 2026-12-24, topic 3 of
//! the Gen 2 tuning: "Production weighs as much as in real drafts").
//!
//! A season is read a game at a time against the typical starter at his spot
//! in his own division, the way the position awards read it (`award_vote`):
//! yards, touchdowns and stops off the box score, his play grades where a
//! position has none, all of it lifted or cut by the schedule he played. His
//! last season counts most and the one before it half as much, each by how
//! much of a starter's season he was on the field, and a man who has barely
//! played reads as unproven. Smaller divisions count for less.
//!
//! Every draft board reads it (`recruiting::draft_reads`, `pro::scouts`). It
//! uses only what anyone can look up. Games played on the stand-in keep no
//! box scores, so nobody's production says anything there. Sizes proposed,
//! not confirmed.
//!
//! The same read says how well he played last season (`shown`,
//! `Person::last_performance`), in college and at a high school: what the
//! portal, a move up a level, the stars, the staffs' film and the NIL market
//! go by. Fall camp used to draw that number before a game was played, so a
//! great season could go unnoticed.

use super::award_vote::{starters, typical};
use super::coach::Group;
use super::college::{CollegeSeason, award_film_weight};
use super::data::{DIVISION_COUNT, Division};
use super::hs_year::{HsLine, HsStat};
use super::records::{STAT_COUNT, Stat, from_line};
use super::{Stage, World};
use crate::player::Player;
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::clamp;
use std::collections::HashMap;

/// Draft grade points a spread of production is worth on a board (the size
/// that sends the country's best seasons into round one as often as real
/// drafts do, `data/real-world/production_draft.json`).
pub const DRAFT_POINTS: f64 = 2.5;

/// How a man with next to no snaps reads, in spreads, and how much of a full
/// season that prior weighs: the less he has played, the more it counts.
const UNPROVEN: f64 = -0.5;
const PRIOR: f64 = 0.35;
/// What the season before the last one counts beside it.
const BEFORE: f64 = 0.5;

/// One season against the typical starter at his spot in his own division.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Season {
    pub year: i32,
    pub division: Division,
    pub position: Position,
    /// How far a game of his stood over the typical starter's, in that
    /// position's spreads.
    pub over: f64,
    /// How much of a starter's season he was on the field (0 to 1).
    pub share: f64,
}

/// What a spread counts at each level: a small conference's numbers say
/// less, but not nothing.
fn level(d: Division) -> f64 {
    match d {
        Division::FBS => 1.0,
        Division::FCS => 0.5,
        Division::D2 | Division::NAIA | Division::D3 | Division::JUCO => 0.3,
    }
}

/// A man's last season and the one before it in one number: spreads over the
/// typical FBS starter at his spot, an unproven man just under zero.
pub fn made(two: &[Option<Season>; 2]) -> f64 {
    let (mut sum, mut weight) = (UNPROVEN * PRIOR, PRIOR);
    for (s, counts) in two.iter().zip([1.0, BEFORE]) {
        if let Some(s) = s {
            let w = counts * s.share;
            sum += w * s.over * level(s.division);
            weight += w;
        }
    }
    sum / weight
}

/// A season's numbers in the points award voters read
/// (`college::award_stats`), with a punter's net and his punts downed inside
/// the 20. Blockers and long snappers have no box-score line.
fn points(pos: Position, g: impl Fn(Stat) -> f64) -> f64 {
    use Position::*;
    let stops = |tackle: f64, breakup: f64| {
        tackle * g(Stat::Tackles)
            + 6.0 * g(Stat::Sacks)
            + 4.0 * g(Stat::Tfl)
            + 10.0 * g(Stat::Ints)
            + breakup * g(Stat::Pbus)
    };
    match pos {
        QB | RB | WR | TE => {
            g(Stat::PassYds) / 20.0 + 4.0 * g(Stat::PassTd) - 3.0 * g(Stat::Int)
                + (g(Stat::RushYds) + g(Stat::RecYds)) / 10.0
                + 6.0 * (g(Stat::RushTd) + g(Stat::RecTd))
        }
        K => [
            (Stat::FgMadeU30, Stat::FgAttU30, 1.0, 2.0),
            (Stat::FgMade30s, Stat::FgAtt30s, 1.0, 1.5),
            (Stat::FgMade40s, Stat::FgAtt40s, 1.25, 1.0),
            (Stat::Fg50Made, Stat::FgAtt50, 1.75, 0.5),
        ]
        .into_iter()
        .map(|(made, tried, make, miss)| {
            let good = g(made).min(g(tried));
            make * good - miss * (g(tried) - good)
        })
        .sum(),
        P => (g(Stat::PuntNet) / g(Stat::Punts).max(1.0) - 36.0) * g(Stat::Punts) / 10.0 + g(Stat::PuntIn20),
        OT | IOL | LS => 0.0,
        CB | S => stops(0.5, 4.0),
        EDGE | DT | LB => stops(1.0, 3.0),
    }
}

/// A season's row with what the read needs, a game at a time.
struct Row {
    id: u32,
    position: Position,
    /// The program or the school he played it for.
    team: usize,
    games: f64,
    snaps: f64,
    /// His snaps on his own side of the ball (a kicker's or a punter's on
    /// special teams).
    plays: f64,
    stats: f64,
    film: f64,
}

impl Row {
    fn of(id: u32, position: Position, team: usize, games: u32, sos: f64, g: impl Fn(Stat) -> f64) -> Row {
        let n = f64::from(games);
        let stats = points(position, &g) / n;
        // The schedule he did it against: 3% a rating point, as the stat
        // book's opponent-adjusted view has it (`StatBook::opponent_adjusted`).
        let faced = clamp(1.0 + 0.03 * sos, 0.7, 1.3);
        Row {
            id,
            position,
            team,
            games: n,
            snaps: g(Stat::SnapsOff) + g(Stat::SnapsDef) + g(Stat::SnapsSt),
            plays: match position {
                p if p.is_specialist() => g(Stat::SnapsSt),
                p if Group::of(p).offense() => g(Stat::SnapsOff),
                _ => g(Stat::SnapsDef),
            },
            stats: if stats > 0.0 { stats * faced } else { stats },
            film: g(Stat::GradeSum) / n,
        }
    }
}

/// The year of the last college season with numbers: the one being played,
/// else the last one in the book.
pub fn last_season(w: &World) -> Option<i32> {
    let open = w.college.as_ref().filter(|c| c.started && !c.book.is_empty()).map(|c| c.year);
    open.or_else(|| w.stats.year_index.last().map(|x| x.0))
}

/// The numbers of the last college season he played of the two the boards
/// read: the year, his spot and the line, so a page can show what they saw.
pub fn last_line(w: &World, id: u32) -> Option<(i32, Position, [f32; STAT_COUNT])> {
    let last = last_season(w)?;
    [last, last - 1].into_iter().find_map(|year| {
        if let Some(cs) = being_written(w, year) {
            let l = cs.book.get(&id).filter(|l| l.games > 0)?;
            return Some((year, l.pos?, from_line(&l.line)));
        }
        let r = w.stats.career(id).into_iter().find(|r| i32::from(r.year) == year && r.games > 0)?;
        Some((year, r.pos, r.s.to_array()))
    })
}

/// The season being played, while its book is still open.
fn being_written(w: &World, year: i32) -> Option<&CollegeSeason> {
    w.college.as_ref().filter(|c| c.year == year && c.started && !c.book.is_empty())
}

/// Everybody's rows of a college season with the division each was played in,
/// from the book being written or from the stat book, in id order.
fn rows(w: &World, year: i32) -> Vec<(Division, Row)> {
    let Some(cs) = being_written(w, year) else {
        return w
            .stats
            .year(year)
            .iter()
            .filter(|r| r.games > 0)
            .map(|r| {
                let sos = f64::from(r.sos);
                (r.division, Row::of(r.id, r.pos, r.program as usize, u32::from(r.games), sos, |k| r.get(k)))
            })
            .collect();
    };
    let mut ids: Vec<u32> = cs.book.iter().filter(|(_, l)| l.games > 0 && l.pos.is_some()).map(|x| *x.0).collect();
    ids.sort_unstable();
    // Each division's average schedule, which a season is read against
    // (`records::season_records`).
    let mut faced = [(0.0, 0.0); DIVISION_COUNT];
    for l in ids.iter().map(|id| &cs.book[id]) {
        let d = &mut faced[w.programs[l.program].division as usize];
        d.0 += l.opp_strength / f64::from(l.games);
        d.1 += 1.0;
    }
    ids.into_iter()
        .filter_map(|id| {
            let l = &cs.book[&id];
            let division = w.programs[l.program].division;
            let (sum, n) = faced[division as usize];
            let sos = l.opp_strength / f64::from(l.games) - sum / n;
            let line: [f32; STAT_COUNT] = from_line(&l.line);
            Some((division, Row::of(id, l.pos?, l.program, l.games, sos, |k| f64::from(line[k as usize]))))
        })
        .collect()
}

/// The typical starter at a position at one level (a college division, or a
/// state's high schools): his numbers and his play grades a game with their
/// spreads, and his snaps over the season.
#[derive(Clone, Copy, Default)]
struct Bar {
    stats: (f64, f64),
    film: (f64, f64),
    snaps: f64,
}

/// A level's bars, from its rows of one season.
fn bars(rows: &[&Row]) -> [Bar; POSITION_COUNT] {
    let teams = count(rows.iter().map(|r| r.team).collect());
    let games = rows.iter().map(|r| r.games).fold(0.0, f64::max);
    std::array::from_fn(|k| {
        let n = teams * starters(Position::ALL[k]);
        // Half the season or more, so a hot afternoon sets no standard.
        let of = |f: fn(&Row) -> f64| {
            let regulars = rows.iter().filter(|r| r.position.index() == k && 2.0 * r.games >= games);
            typical(regulars.map(|r| f(r)).collect(), n)
        };
        Bar { stats: of(|r| r.stats), film: of(|r| r.film), snaps: of(|r| r.snaps).0 }
    })
}

/// Each division's bars.
fn college_bars(rows: &[(Division, Row)]) -> [[Bar; POSITION_COUNT]; DIVISION_COUNT] {
    std::array::from_fn(|d| {
        let of: Vec<&Row> = rows.iter().filter(|r| r.0 as usize == d).map(|r| &r.1).collect();
        bars(&of)
    })
}

/// A row against its bar. Nine tenths of a typical starter's snaps are a
/// whole season.
fn season(year: i32, division: Division, r: &Row, b: &Bar) -> Season {
    let part = |v: f64, (m, sd): (f64, f64)| if sd > 1e-6 { (v - m) / sd } else { 0.0 };
    let film = award_film_weight(r.position);
    let over = (1.0 - film) * part(r.stats, b.stats) + film * part(r.film, b.film);
    Season {
        year,
        division,
        position: r.position,
        over: clamp(over, -2.0, 4.5),
        share: clamp(r.snaps / (0.9 * b.snaps).max(1.0), 0.0, 1.0),
    }
}

/// Everybody's season in one year, as `Production` reads it, in id order.
pub fn year(w: &World, year: i32) -> Vec<(u32, Season)> {
    let rows = rows(w, year);
    let bars = college_bars(&rows);
    rows.iter().map(|(d, r)| (r.id, season(year, *d, r, &bars[*d as usize][r.position.index()]))).collect()
}

/// What a season one spread better than men of his rating usually have is
/// worth in how he played, in rating points. Sized so as many small college
/// men play well enough for a level up as when fall camp drew the number
/// (588 and 607 in one world, `production_check`), so the portal, the stars
/// and the NIL market keep their scale. What changes is who had the great
/// season. Proposed, not confirmed.
const FORM: f64 = 2.6;
/// The most spreads of form that count, either way.
const FORM_MOST: f64 = 4.0;

/// One man's season for [`played`]: his spot, his rating over the year, his
/// numbers and play grades a play with how much of the read is the grades,
/// and his plays.
#[derive(Clone, Copy)]
struct Shown {
    position: Position,
    rating: f64,
    stats: f64,
    film: f64,
    graded: f64,
    plays: f64,
}

impl Shown {
    fn of(r: &Row, rating: f64, graded: f64) -> Shown {
        let a_play = r.games / r.plays.max(1.0);
        let (stats, film) = (r.stats * a_play, r.film * a_play);
        Shown { position: r.position, rating, stats, film, graded, plays: r.plays }
    }
}

/// The middle and the spread of some numbers.
fn spread(v: impl Iterator<Item = f64> + Clone) -> (f64, f64) {
    let n = v.clone().count().max(1) as f64;
    let m = v.clone().sum::<f64>() / n;
    (m, (v.map(|x| (x - m) * (x - m)).sum::<f64>() / n).sqrt())
}

/// How well each of a level's men played, on the rating scale: his rating
/// over the year, and his form on top. Form is how far his numbers a play
/// stood over what the regulars at his spot with his rating had, so a star
/// who played like a star stands at his rating and a plain player with a
/// star's season well over his. It counts by how much of a starter's season
/// he played, and `part` is how much of the season has been played at all.
fn played(men: &[Shown], teams: usize, part: f64) -> Vec<f64> {
    let z = |v: f64, (m, sd): (f64, f64)| if sd > 1e-6 { (v - m) / sd } else { 0.0 };
    // A starter's plays at each spot; the regulars have half of them or more.
    let full: [f64; POSITION_COUNT] = std::array::from_fn(|k| {
        let at = men.iter().filter(|m| m.position.index() == k);
        typical(at.map(|m| m.plays).collect(), teams * starters(Position::ALL[k])).0.max(1.0)
    });
    let regular = |m: &&Shown| m.plays >= 0.5 * full[m.position.index()];
    let bars: [[(f64, f64); 3]; POSITION_COUNT] = std::array::from_fn(|k| {
        let at = men.iter().filter(regular).filter(move |m| m.position.index() == k);
        [spread(at.clone().map(|m| m.rating)), spread(at.clone().map(|m| m.stats)), spread(at.map(|m| m.film))]
    });
    // His rating and his season against the regulars at his spot, in spreads.
    let stood = |m: &Shown| {
        let [rating, stats, film] = bars[m.position.index()];
        (z(m.rating, rating), (1.0 - m.graded) * z(m.stats, stats) + m.graded * z(m.film, film))
    };
    // How closely the two go together over all the regulars, which is how
    // much of a season a rating accounts for.
    let (mut together, mut ratings, mut seasons) = (0.0, 0.0, 0.0);
    for (r, s) in men.iter().filter(regular).map(stood) {
        together += r * s;
        ratings += r * r;
        seasons += s * s;
    }
    if ratings <= 0.0 || seasons <= 0.0 {
        return men.iter().map(|m| m.rating).collect();
    }
    let slope = together / ratings;
    let left = ((seasons - slope * together) / ratings).max(1e-6).sqrt();
    men.iter()
        .map(|m| {
            let (r, s) = stood(m);
            let share = clamp(m.plays / (0.9 * full[m.position.index()]), 0.0, 1.0);
            m.rating + FORM * part * share * clamp((s - slope * r) / left, -FORM_MOST, FORM_MOST)
        })
        .collect()
}

/// His rating over the season of his last row: as he opened it and as he is
/// now.
pub(crate) fn through(p: &Player) -> Option<f64> {
    p.history.last().map(|h| (h.opened() + p.overall()) / 2.0)
}

/// How well every college man has played this season, from his games so far,
/// where they say something: a long snapper has no numbers. Nothing for a
/// season on the stand-in, which keeps no box scores.
fn shown(w: &World) -> Option<HashMap<u32, f64>> {
    let cs = w.college.as_ref().filter(|c| c.on_engine && c.started && !c.book.is_empty())?;
    let ratings: HashMap<u32, f64> = w
        .people
        .iter()
        .filter(|p| matches!(p.stage, Stage::College | Stage::Declared))
        .filter_map(|p| Some((p.player.id, through(&p.player)?)))
        .collect();
    let mut men: [(Vec<u32>, Vec<Shown>); DIVISION_COUNT] = Default::default();
    let mut teams = [const { Vec::new() }; DIVISION_COUNT];
    for (d, r) in rows(w, cs.year).iter().filter(|r| r.1.position != Position::LS) {
        if let Some(&rating) = ratings.get(&r.id) {
            let d = *d as usize;
            men[d].0.push(r.id);
            men[d].1.push(Shown::of(r, rating, award_film_weight(r.position)));
            teams[d].push(r.team);
        }
    }
    let mut out = HashMap::new();
    for ((ids, men), teams) in men.into_iter().zip(teams) {
        out.extend(ids.into_iter().zip(played(&men, count(teams), 1.0)));
    }
    Some(out)
}

/// How many different teams.
fn count(mut teams: Vec<usize>) -> usize {
    teams.sort_unstable();
    teams.dedup();
    teams.len()
}

/// How well each college man played this season becomes what his games
/// showed ([`shown`]), on his row and for everyone who reads his last
/// season: a division's men the day its regular season is over, and
/// everyone's once more after the bowls, before the January window (no
/// division named). A man who never got on the field keeps his rating over
/// the year; a redshirt's row is settled with his eligibility
/// (`college::settle_eligibility`, from the same read, given back here).
/// Games on the stand-in are played on the form fall camp draws, and that
/// stays.
pub(crate) fn settle(w: &mut World, division: Option<Division>) -> Option<HashMap<u32, f64>> {
    let shown = shown(w)?;
    for prog in w.programs.iter().filter(|p| division.is_none_or(|d| p.division == d)) {
        for &i in &prog.roster {
            let p = &mut w.people[i];
            if p.stage == Stage::College && p.last_performance.get().is_some() {
                set(p, shown.get(&p.player.id).copied());
            }
        }
    }
    Some(shown)
}

/// Writes how well he played on his last row and for its readers.
fn set(p: &mut super::Person, shown: Option<f64>) {
    let Some(play) = shown.or_else(|| through(&p.player)) else { return };
    let play = clamp(play, crate::attributes::MIN_RATING, crate::attributes::MAX_RATING);
    if let Some(h) = p.player.history.last_mut().filter(|h| h.performance.get().is_some()) {
        h.performance = Some(play).into();
        p.last_performance = Some(play).into();
    }
}

/// A college number's place in a high school box score, which keeps fewer.
fn hs_stat(k: Stat) -> Option<HsStat> {
    Some(match k {
        Stat::SnapsOff => HsStat::SnapsOff,
        Stat::SnapsDef => HsStat::SnapsDef,
        Stat::PassYds => HsStat::PassYds,
        Stat::PassTd => HsStat::PassTd,
        Stat::Int => HsStat::Int,
        Stat::RushYds => HsStat::RushYds,
        Stat::RushTd => HsStat::RushTd,
        Stat::RecYds => HsStat::RecYds,
        Stat::RecTd => HsStat::RecTd,
        Stat::Tackles => HsStat::Tackles,
        Stat::Tfl => HsStat::Tfl,
        Stat::Sacks => HsStat::Sacks,
        Stat::Ints => HsStat::Ints,
        Stat::Pbus => HsStat::Pbus,
        _ => return None,
    })
}

/// The same for a state's high school men, week by week as they play: each
/// one's line so far against the state's typical starter at the spot, with
/// his school's schedule (`hs_year::schedule_strength`). `part` is how much
/// of the season has been played, so two hot weeks in September say little.
/// A high school box score has no play grades, so a blocker's play is his
/// rating over the year, and the camps judge kickers and punters
/// (`recruiting::film_raw`).
pub(crate) fn settle_state(
    w: &mut World,
    state: usize,
    lines: &[(usize, HsLine)],
    sos: &HashMap<usize, f32>,
    part: f64,
) {
    use Position::*;
    let says = |pos: Position| !matches!(pos, OT | IOL | K | P | LS);
    let mut who: Vec<usize> = Vec::new();
    let mut rows: Vec<Row> = Vec::new();
    for (i, l) in lines.iter().filter(|(_, l)| l.games > 0 && says(l.pos)) {
        let faced = sos.get(&(l.school as usize)).copied().map_or(0.0, f64::from);
        let g = |k: Stat| hs_stat(k).map_or(0.0, |k| l.get(k));
        who.push(*i);
        rows.push(Row::of(w.people[*i].player.id, l.pos, l.school as usize, u32::from(l.games), faced, g));
    }
    let men: Vec<Shown> = who
        .iter()
        .zip(&rows)
        .map(|(&i, r)| {
            let p = &w.people[i].player;
            Shown::of(r, through(p).unwrap_or(p.overall()), 0.0)
        })
        .collect();
    let schools = count(rows.iter().map(|r| r.team).collect());
    let shown: HashMap<usize, f64> = who.into_iter().zip(played(&men, schools, part)).collect();
    for h in w.states[state].schools.clone() {
        for &i in &w.high_schools[h].roster {
            let p = &mut w.people[i];
            if p.stage == Stage::HighSchool && p.last_performance.get().is_some() {
                set(p, shown.get(&i).copied());
            }
        }
    }
}

/// Every college man's last two seasons, read together.
#[derive(Default)]
pub struct Production {
    of: HashMap<u32, [Option<Season>; 2]>,
}

impl Production {
    pub fn new(w: &World) -> Production {
        let mut of: HashMap<u32, [Option<Season>; 2]> = HashMap::new();
        let Some(last) = last_season(w) else { return Production::default() };
        for (k, when) in [last, last - 1].into_iter().enumerate() {
            for (id, s) in year(w, when) {
                of.entry(id).or_default()[k] = Some(s);
            }
        }
        Production { of }
    }

    /// His last season and the one before it.
    pub fn seasons(&self, id: u32) -> [Option<Season>; 2] {
        self.of.get(&id).copied().unwrap_or_default()
    }

    /// His production in one number ([`made`]); nothing for anybody where no
    /// box scores were kept.
    pub fn made(&self, id: u32) -> f64 {
        if self.of.is_empty() { 0.0 } else { made(&self.seasons(id)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn season(over: f64, share: f64, division: Division) -> Option<Season> {
        Some(Season { year: 2025, division, position: Position::WR, over, share })
    }

    #[test]
    fn the_last_season_counts_most_and_little_play_counts_little() {
        let fbs = Division::FBS;
        let star = made(&[season(3.0, 1.0, fbs), season(3.0, 1.0, fbs)]);
        let one_year = made(&[season(3.0, 1.0, fbs), None]);
        let faded = made(&[season(0.0, 1.0, fbs), season(3.0, 1.0, fbs)]);
        let two_games = made(&[season(3.0, 0.15, fbs), None]);
        let small = made(&[season(3.0, 1.0, Division::FCS), season(3.0, 1.0, Division::FCS)]);
        let nothing = made(&[None, None]);
        assert!(star > one_year && one_year > small && small > faded, "{star:.2} {one_year:.2} {small:.2} {faded:.2}");
        assert!(faded > two_games && two_games > nothing, "{two_games:.2} {nothing:.2}");
        assert_eq!(nothing, UNPROVEN);
        assert!((2.2..2.5).contains(&star) && (1.9..2.2).contains(&one_year));
    }

    #[test]
    fn how_he_played_is_his_rating_and_what_his_season_says() {
        // A hundred teams' receivers: a better man has the better season,
        // with luck of its own. The last four: a man of 50 with a great
        // season, one with a poor one, one with a star's season over 20
        // plays, and a star of 62 with the season such a star has.
        let mut rng = crate::rng::Rng::new("form");
        let man = |rating: f64, luck: f64, plays: f64| Shown {
            position: Position::WR,
            rating,
            stats: 0.2 + 0.006 * (rating - 50.0) + 0.05 * luck,
            film: 0.0,
            graded: 0.0,
            plays,
        };
        let mut men: Vec<Shown> =
            (0..300).map(|_| man(rng.normal(50.0, 5.0), rng.normal(0.0, 1.0), rng.range(400.0, 600.0))).collect();
        men.extend([man(50.0, 2.5, 600.0), man(50.0, -2.5, 600.0), man(50.0, 2.5, 20.0), man(62.0, 0.0, 600.0)]);
        let form =
            |part: f64| -> Vec<f64> { played(&men, 100, part).iter().zip(&men).map(|(p, m)| p - m.rating).collect() };
        let whole = form(1.0);
        let (middle, apart) = spread(whole[..300].iter().copied());
        assert!(middle.abs() < 0.3 && (0.8 * FORM..1.1 * FORM).contains(&apart), "{middle:.2} {apart:.2}");
        let [great, poor, brief, star] = whole[300..] else { panic!() };
        assert!((5.0..8.5).contains(&great) && (-8.5..-5.0).contains(&poor), "{great:.1} {poor:.1}");
        assert!(brief.abs() < 0.5 && star.abs() < 1.0, "{brief:.1} {star:.1}");
        // A quarter of the season says a quarter of it.
        assert!(form(0.25).iter().zip(&whole).all(|(a, b)| (a - 0.25 * b).abs() < 1e-9));
        // Nothing to tell men apart by: everybody stands at his rating.
        let blank: Vec<Shown> = men.iter().map(|m| Shown { stats: 0.0, ..*m }).collect();
        assert!(played(&blank, 100, 1.0).iter().zip(&men).all(|(p, m)| *p == m.rating));
    }

    #[test]
    fn a_season_adds_up_as_the_award_voters_add_it() {
        use crate::world::college::{Line, award_stats};
        // The same line in the season's box score and in the stat book.
        let box_score = Line {
            pass_yds: 3400.0,
            pass_td: 31,
            int_thrown: 7,
            rush_yds: 410.0,
            rush_td: 5,
            rec_yds: 12.0,
            tackles: 61,
            sacks: 8.5,
            tfl: 13.0,
            ints: 3,
            pbus: 9,
            ..Default::default()
        };
        let book = |k: Stat| match k {
            Stat::PassYds => 3400.0,
            Stat::PassTd => 31.0,
            Stat::Int => 7.0,
            Stat::RushYds => 410.0,
            Stat::RushTd => 5.0,
            Stat::RecYds => 12.0,
            Stat::Tackles => 61.0,
            Stat::Sacks => 8.5,
            Stat::Tfl => 13.0,
            Stat::Ints => 3.0,
            Stat::Pbus => 9.0,
            _ => 0.0,
        };
        for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
            assert!((award_stats(&box_score, pos) - points(pos, book)).abs() < 1e-9, "{pos}");
        }
    }
}
