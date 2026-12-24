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

use super::World;
use super::award_vote::{starters, typical};
use super::college::award_film_weight;
use super::data::{DIVISION_COUNT, Division};
use super::records::{STAT_COUNT, Stat, from_line};
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::clamp;
use std::collections::HashMap;

/// Draft grade points a spread of production is worth on a board (the size
/// that sends the country's best seasons into round one as often as real
/// drafts do, `data/real-world/production_draft.json`).
pub const DRAFT_POINTS: f64 = 1.6;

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
    division: Division,
    program: usize,
    games: f64,
    snaps: f64,
    stats: f64,
    film: f64,
}

impl Row {
    fn of(
        id: u32,
        position: Position,
        division: Division,
        program: usize,
        games: u32,
        sos: f64,
        g: impl Fn(Stat) -> f64,
    ) -> Row {
        let n = f64::from(games);
        let stats = points(position, &g) / n;
        // The schedule he did it against: 3% a rating point, as the stat
        // book's opponent-adjusted view has it (`StatBook::opponent_adjusted`).
        let faced = clamp(1.0 + 0.03 * sos, 0.7, 1.3);
        Row {
            id,
            position,
            division,
            program,
            games: n,
            snaps: g(Stat::SnapsOff) + g(Stat::SnapsDef) + g(Stat::SnapsSt),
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

/// Everybody's rows of a season, from the book being written or from the
/// stat book, in id order.
fn rows(w: &World, year: i32) -> Vec<Row> {
    let open = w.college.as_ref().filter(|c| c.year == year && c.started && !c.book.is_empty());
    let Some(cs) = open else {
        return w
            .stats
            .year(year)
            .iter()
            .filter(|r| r.games > 0)
            .map(|r| {
                let sos = f64::from(r.sos);
                Row::of(r.id, r.pos, r.division, r.program as usize, u32::from(r.games), sos, |k| r.get(k))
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
            Some(Row::of(id, l.pos?, division, l.program, l.games, sos, |k| f64::from(line[k as usize])))
        })
        .collect()
}

/// The typical starter at a position in a division: his numbers and his play
/// grades a game with their spreads, and his snaps over the season.
#[derive(Clone, Copy, Default)]
struct Bar {
    stats: (f64, f64),
    film: (f64, f64),
    snaps: f64,
}

type Bars = Vec<[Bar; POSITION_COUNT]>;

fn bars(rows: &[Row]) -> Bars {
    let mut teams: Vec<Vec<usize>> = vec![Vec::new(); DIVISION_COUNT];
    let mut games = [0.0f64; DIVISION_COUNT];
    for r in rows {
        let d = r.division as usize;
        teams[d].push(r.program);
        games[d] = games[d].max(r.games);
    }
    for t in &mut teams {
        t.sort_unstable();
        t.dedup();
    }
    let mut out: Bars = vec![[Bar::default(); POSITION_COUNT]; DIVISION_COUNT];
    for (d, bars) in out.iter_mut().enumerate() {
        for (k, bar) in bars.iter_mut().enumerate() {
            let n = teams[d].len() * starters(Position::ALL[k]);
            // Half the season or more, so a hot afternoon sets no standard.
            let of = |f: fn(&Row) -> f64| {
                let regulars = rows.iter().filter(|r| r.division as usize == d && r.position.index() == k);
                typical(regulars.filter(|r| 2.0 * r.games >= games[d]).map(f).collect(), n)
            };
            *bar = Bar { stats: of(|r| r.stats), film: of(|r| r.film), snaps: of(|r| r.snaps).0 };
        }
    }
    out
}

/// A row against its bar. Nine tenths of a typical starter's snaps are a
/// whole season.
fn season(year: i32, r: &Row, b: &Bar) -> Season {
    let part = |v: f64, (m, sd): (f64, f64)| if sd > 1e-6 { (v - m) / sd } else { 0.0 };
    let film = award_film_weight(r.position);
    let over = (1.0 - film) * part(r.stats, b.stats) + film * part(r.film, b.film);
    Season {
        year,
        division: r.division,
        position: r.position,
        over: clamp(over, -2.0, 4.5),
        share: clamp(r.snaps / (0.9 * b.snaps).max(1.0), 0.0, 1.0),
    }
}

/// Everybody's season in one year, as `Production` reads it, in id order.
pub fn year(w: &World, year: i32) -> Vec<(u32, Season)> {
    let rows = rows(w, year);
    let bars = bars(&rows);
    rows.iter().map(|r| (r.id, season(year, r, &bars[r.division as usize][r.position.index()]))).collect()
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
    fn a_season_adds_up_as_the_award_voters_add_it() {
        use crate::world::college::{Line, award_stats};
        // The same line in the season's box score and in the stat book.
        let mut box_score = Line::default();
        box_score.pass_yds = 3400.0;
        box_score.pass_td = 31;
        box_score.int_thrown = 7;
        box_score.rush_yds = 410.0;
        box_score.rush_td = 5;
        box_score.rec_yds = 12.0;
        box_score.tackles = 61;
        box_score.sacks = 8.5;
        box_score.tfl = 13.0;
        box_score.ints = 3;
        box_score.pbus = 9;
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
