//! How award voters compare seasons (realism audit item 5): the one read
//! behind the Heisman, the MVP and the other honors, college and pro.
//!
//! A season is worth what it gave its team over the season a typical
//! starter at his spot gives, in the same points at every position. A
//! passer handles the ball on every dropback, so his best seasons stand
//! furthest over his typical starter's and win most trophies; nothing here
//! favors a position by name. Before, a season was divided by the mean of
//! its own position's ten best, which made a thin position's one good man
//! the biggest season in the country.
//!
//! The weights are fitted to how real voters decided
//! (`data/real-world/award_votes.json`: the Heisman's vote points
//! 2004-2025, the AP's winners 1999-2025). Sizes proposed, not confirmed.

use super::pro::honors::{film_weight, stats_value};
use crate::game::stats::StatLine;
use crate::positions::Position;
use crate::same::Same;

/// The groups whose typical starter a season is read against, in the order
/// of the tables below. Receivers share one group whatever their position,
/// so a tight end's catches are worth what a wide receiver's are; so do the
/// men on the defensive line and the men in the secondary.
pub const POOLS: usize = 6;

/// A position's group, or none for the men no award of all positions reads
/// (blockers, kickers and snappers have no such line).
pub fn pool(pos: Position) -> Option<usize> {
    use Position::*;
    match pos {
        QB => Some(0),
        RB => Some(1),
        WR | TE => Some(2),
        EDGE | DT => Some(3),
        LB => Some(4),
        CB | S => Some(5),
        OT | IOL | K | P | LS => None,
    }
}

/// Starters a team in each group (the typical starter is their mean).
const POOL_STARTERS: [usize; POOLS] = [1, 1, 2, 3, 2, 3];

/// How far apart real NFL starters' seasons are in each group, in points
/// (nflverse 1999-2025): sizes a season played on the stand-in, which has
/// no box score.
const POOL_SPREAD: [f64; POOLS] = [79.0, 57.0, 45.0, 45.0, 35.0, 28.0];

/// What a defender's point is worth beside an offensive player's when all
/// positions stand for one award: his tackles, sacks and breakups add about
/// 0.15 to 0.3 expected points each, an offensive point 0.3 to 0.5
/// (nflverse 1999-2025).
pub const DEFENSE_POINT: f64 = 0.4;

/// What a whole season of wins is worth to a player's case, in points: the
/// MVP goes to the best teams (one win in 17 about 17 points), the other
/// awards lean on winning a third as much (the AP's winners 1999-2025).
pub const MVP_WINS: f64 = 294.0;
pub const PLAYER_WINS: f64 = 100.0;

/// The Heisman voters' weights, on the ballots' own scale: a season's
/// points, his team's place in the poll (first 1, unranked 0), each loss
/// and the wins over ranked teams, fitted to the vote points of 2004-2025.
pub const HEISMAN_POINT: f64 = 0.0033;
pub(crate) const HEISMAN_RANK: f64 = 0.4;
pub(crate) const HEISMAN_LOSS: f64 = 0.055;
pub(crate) const HEISMAN_BIG_WINS: f64 = 0.2;

/// A college season as the Heisman voters count it, over a typical
/// starter's, on the ballots' scale. Seasons are (position, stat points).
pub fn heisman_reads(seasons: &[(Position, f64)], teams: usize) -> Vec<f64> {
    above_typical(seasons, teams)
        .iter()
        .zip(seasons)
        .map(|(a, s)| HEISMAN_POINT * a.0 * if pool(s.0) >= Some(3) { DEFENSE_POINT } else { 1.0 })
        .collect()
}

/// Points for being ranked `r`th (1 to 25), as a share of being first.
pub fn rank_share(r: Option<usize>) -> f64 {
    r.map_or(0.0, |r| 26usize.saturating_sub(r.max(1)).min(25) as f64 / 25.0)
}

/// The mean and spread of a group's starters: its best `n` seasons.
pub(crate) fn typical(mut v: Vec<f64>, n: usize) -> (f64, f64) {
    v.sort_by(|a, b| b.same_cmp(a));
    v.truncate(n.max(1));
    if v.is_empty() {
        return (0.0, 1.0);
    }
    let m = v.iter().sum::<f64>() / v.len() as f64;
    let sd = (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len() as f64).sqrt();
    (m, sd)
}

/// Each season's points over a typical starter's in his group and, beside
/// it, the same in the group's spreads. `teams` is how many teams the
/// seasons come from. A man without a group reads nothing.
pub fn above_typical(seasons: &[(Position, f64)], teams: usize) -> Vec<(f64, f64)> {
    let bars: Vec<(f64, f64)> = (0..POOLS)
        .map(|k| {
            let v = seasons.iter().filter(|s| pool(s.0) == Some(k)).map(|s| s.1).collect();
            typical(v, teams * POOL_STARTERS[k])
        })
        .collect();
    seasons
        .iter()
        .map(|s| {
            pool(s.0).map_or((0.0, 0.0), |k| {
                let d = s.1 - bars[k].0;
                (d, d / bars[k].1.max(1e-6))
            })
        })
        .collect()
}

pub(crate) fn is_offense(p: Position) -> bool {
    pool(p).is_some_and(|k| k < 3)
}

pub(crate) fn is_defense(p: Position) -> bool {
    pool(p).is_some_and(|k| k >= 3)
}

/// One NFL season as the voters see it.
#[derive(Clone, Copy, Debug)]
pub struct Season {
    pub pos: Position,
    stats: f64,
    film: f64,
    /// What it was worth to his team: his yards and touchdowns and the
    /// expected points he added. A catch's expected points are shared with
    /// the passer who threw it, and a catch alone counts nothing.
    worth: f64,
    /// Played on the stand-in: no box score, so the voters go by how good
    /// he is.
    blank: bool,
}

impl Season {
    pub fn of(l: &StatLine, pos: Position, overall: f64) -> Season {
        let blank = l.graded == 0 && l.snaps_off + l.snaps_def == 0;
        let level = (overall - 55.0).max(0.0);
        Season {
            pos,
            stats: if blank { level } else { stats_value(l, pos) },
            film: if blank { level } else { l.grade_sum },
            worth: match blank {
                true => level,
                false if is_defense(pos) => stats_value(l, pos),
                false => stats_value(l, pos) - 0.5 * l.rec as f64 + l.pass_epa + l.rush_epa + 0.5 * l.rec_epa,
            },
            blank,
        }
    }
}

/// What the voters make of an NFL season.
#[derive(Clone, Copy, Debug, Default)]
pub struct Read {
    /// Against the typical starter at his own position, in that position's
    /// spreads: the Pro Bowl and the All-Pro teams.
    pub(crate) spot: f64,
    /// Points over a typical starter's in his group, the same points at
    /// every position: the players of the year and the rookies. A
    /// defender's stats and film count by `film_weight`.
    pub points: f64,
    /// What the season was worth to his team, across offense and defense:
    /// the MVP and the comeback.
    pub worth: f64,
}

/// Every season of a year read together, `teams` clubs in all.
pub fn read_seasons(seasons: &[Season], teams: usize) -> Vec<Read> {
    let spot =
        against_spot(&seasons.iter().map(|c| (c.pos, c.stats, c.film, film_weight(c.pos))).collect::<Vec<_>>(), teams);
    let over =
        |f: &dyn Fn(&Season) -> f64| above_typical(&seasons.iter().map(|c| (c.pos, f(c))).collect::<Vec<_>>(), teams);
    let (stats, film, total) = (over(&|c| c.stats), over(&|c| c.film), over(&|c| c.worth));
    // The stand-in's seasons carry no box score: his place among the
    // starters, in the points a real season would be apart.
    let sized = |c: &Season, (d, z): (f64, f64)| match pool(c.pos) {
        Some(k) if c.blank => z * POOL_SPREAD[k],
        _ => d,
    };
    seasons
        .iter()
        .enumerate()
        .map(|(k, c)| {
            let p = sized(c, stats[k]);
            if !is_defense(c.pos) {
                return Read { spot: spot[k], points: p, worth: sized(c, total[k]) };
            }
            // His film in his group's own points: a spread of film is worth
            // a spread of stats.
            let spread = if stats[k].1.abs() > 1e-6 { p / stats[k].1 } else { 0.0 };
            let fw = film_weight(c.pos);
            let points = (1.0 - fw) * p + fw * film[k].1 * spread;
            Read { spot: spot[k], points, worth: DEFENSE_POINT * points }
        })
        .collect()
}

/// Starters a team at one position.
pub(crate) fn starters(pos: Position) -> usize {
    use Position::*;
    match pos {
        QB | RB | TE | K | P | LS => 1,
        WR | OT | EDGE | DT | LB | CB | S => 2,
        IOL => 3,
    }
}

/// A season held to its own spot: position, stats, film and how much film
/// counts.
pub(crate) type SpotSeason = (Position, f64, f64, f64);

/// Each season against the typical starter at his own position, in that
/// position's spreads: stats and film, film at each man's own weight. For
/// honors that hold men to their own spot (the All-Pro teams, the Pro Bowl,
/// the college position awards).
pub(crate) fn against_spot(seasons: &[SpotSeason], teams: usize) -> Vec<f64> {
    let bars: Vec<[(f64, f64); 2]> = Position::ALL
        .iter()
        .map(|&pos| {
            let of = |f: fn(&SpotSeason) -> f64| {
                typical(seasons.iter().filter(|s| s.0 == pos).map(f).collect(), teams * starters(pos))
            };
            [of(|s| s.1), of(|s| s.2)]
        })
        .collect();
    seasons
        .iter()
        .map(|&(pos, stats, film, fw)| {
            let [s, f] = bars[pos.index()];
            let part = |v: f64, (m, sd): (f64, f64)| if sd > 1e-6 { (v - m) / sd } else { 0.0 };
            (1.0 - fw) * part(stats, s) + fw * part(film, f)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Position::*;

    /// One league of typical starters, a little apart.
    fn league(teams: usize) -> Vec<(Position, f64)> {
        let mut v = Vec::new();
        for (pos, n, mid, sd) in [
            (QB, 1, 235.0, 60.0),
            (RB, 1, 200.0, 45.0),
            (WR, 2, 175.0, 25.0),
            (TE, 1, 90.0, 20.0),
            (EDGE, 3, 118.0, 30.0),
        ] {
            for k in 0..teams * n {
                let z = (k as f64 + 0.5) / (teams * n) as f64 * 2.0 - 1.0;
                v.push((pos, mid + sd * z));
            }
        }
        v
    }

    /// The best tight end in a thin year used to read as the biggest season
    /// in the league: he was twice his own position's mean. In points over a
    /// typical receiver he is a good season, well short of a great passer's.
    #[test]
    fn a_thin_position_does_not_make_a_big_season() {
        let mut v = league(32);
        v.push((TE, 180.0));
        v.push((QB, 395.0));
        let a = above_typical(&v, 32);
        let (te, qb) = (a[v.len() - 2].0, a[v.len() - 1].0);
        assert!(te < 40.0, "{te}");
        assert!(qb > 120.0, "{qb}");
    }

    /// No position is favored by name: a back whose season stands as far
    /// over the typical back's as a passer's over the typical passer's is
    /// worth the same.
    #[test]
    fn the_same_points_count_the_same_at_every_position() {
        let v = league(32);
        let (q, r) = (above_typical(&v, 32), typical(v.iter().filter(|s| s.0 == RB).map(|s| s.1).collect(), 32));
        let mut w = v.clone();
        w.push((RB, r.0 + 150.0));
        let back = above_typical(&w, 32)[v.len()].0;
        assert!((back - 150.0).abs() < 10.0, "{back}");
        assert_eq!(q.len(), v.len());
    }

    /// Film whose mean is near zero (corners' grades) no longer drowns his
    /// stats: both count in their own spreads.
    #[test]
    fn film_near_zero_does_not_drown_the_stats() {
        let mut v: Vec<(Position, f64, f64, f64)> =
            (0..64).map(|k| (CB, 80.0 + (k % 8) as f64 * 5.0, (k % 7) as f64 - 3.0, 0.5)).collect();
        v.push((CB, 190.0, 1.0, 0.5));
        v.push((CB, 90.0, 4.0, 0.5));
        let r = against_spot(&v, 32);
        assert!(r[64] > r[65], "{} {}", r[64], r[65]);
    }

    #[test]
    fn a_ranked_team_counts_by_its_place() {
        assert_eq!(rank_share(Some(1)), 1.0);
        assert!((rank_share(Some(25)) - 0.04).abs() < 1e-9);
        assert_eq!(rank_share(None), 0.0);
    }
}
