//! What the league reads off a kicker's kicks (realism audit item 18).
//!
//! A real club judges its kicker by what he makes. Of the kickers who
//! kicked most for their club, those who made the fewest field goals over
//! the league's rate at their distances (the bottom fifth, about 10 points
//! of make rate under it) kicked for the same club the next season half the
//! time, those in the middle 77% and the top fifth 89% (nflverse,
//! 1999-2024, 15 or more tries). A season's makes over the league's rate
//! carry almost nothing to the next one (0.07), so the jobs change hands on
//! a few kicks, and a drafted kicker lasts six years at the median.
//!
//! Before, every club and the market read a kicker by his ratings alone:
//! his season line never reached the 150 graded plays `market::production`
//! needs, so his kicks never counted. A drafted kicker rose to the low 80s
//! and kept his job into his late thirties (14 years at the median on the
//! seed 321 world).
//!
//! Now the league reads every kicker's field goals and extra points made
//! over the league's rate at their distances that season (`set_rates`),
//! over this season, last season and the season before, and turns it into
//! points of his rating (`read`): how good his kicks say he is, shrunk
//! toward what his leg shows by the tries seen. Every club's view of him
//! (`super::grade`), the market's (`market::consensus`), the league table's
//! depth charts (`super::mirror`, so each club's need), the street's calls
//! and his asking price read his rating with it (`seen`).

use super::super::{Stage, World};
use crate::positions::Position;

/// The league's make rates in one season, from every pro's season line.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KickRates {
    pub year: i32,
    /// Field goals by band (`game::stats::fg_band`: under 30 yards, 30-39,
    /// 40-49, 50 and on).
    pub fg: [f64; 4],
    /// Extra point kicks.
    pub xp: f64,
}

/// The weights on this season's kicks, last season's and the season
/// before's. Real clubs weigh the season before about 0.4 as much as last
/// season when they keep or replace a kicker: a logit of the same club's
/// kicker the next season on both seasons' makes over the league's rate
/// gives 0.36 by field goal tries and 0.42 by every kick (nflverse
/// 1999-2024, 628 kickers with 15 or more tries in both). This season's
/// kicks count as last season's. Proposed, not confirmed.
pub const KICK_SEASONS: [f64; 3] = [1.0, 1.0, 0.4];

/// The field goal tries a club's eye on his leg is worth beside his kicks:
/// a season's worth of tries (about 30) moves the read half of the way to
/// what his kicks say. Proposed, not confirmed (`KICK_SLOPE`).
pub const KICK_TRUST: f64 = 30.0;

/// Rating points one point of make rate is worth: the engine's own slope.
/// At the NFL's mix of distances a point of accuracy moves the make rate
/// about 0.58 of a point around 80 (`game::kicking::fg_spread`; 0.60 at 70,
/// 0.55 at 85), so a point of make rate is about 1.7 points of rating.
pub const KICK_SLOPE: f64 = 1.7;

/// The season's league rates once it ends, from its lines before anyone
/// retires.
pub(crate) fn set_rates(w: &mut World) {
    let year = w.year;
    set_rates_for(w, year);
}

/// Last season's and the season before's rates where the league kept none
/// (a world from before they were kept), from the lines of the men still
/// in the league, at the opening of the tag window.
pub(crate) fn fill_rates(w: &mut World) {
    for year in [w.year - 2, w.year - 1] {
        if !w.market.kick_rates.iter().any(|r| r.year == year) {
            set_rates_for(w, year);
        }
    }
}

/// One season's league rates from every pro's line. A season with no kicks
/// booked (on the stand-in) keeps none, so its kicks read nothing.
fn set_rates_for(w: &mut World, year: i32) {
    let mut att = [0u64; 5];
    let mut made = [0u64; 5];
    for p in &w.people {
        if p.stage != Stage::Pro {
            continue;
        }
        let Some(s) = p.pro.as_ref().and_then(|c| c.seasons.iter().rev().find(|s| s.year == year)) else {
            continue;
        };
        for b in 0..4 {
            att[b] += s.stats.fg_att[b] as u64;
            made[b] += s.stats.fg_made[b] as u64;
        }
        att[4] += s.stats.xp_att as u64;
        made[4] += s.stats.xp_made as u64;
    }
    let now = w.year;
    w.market.kick_rates.retain(|r| r.year != year && r.year > now - KICK_SEASONS.len() as i32);
    if att[..4].iter().sum::<u64>() == 0 {
        return;
    }
    let rate = |b: usize| if att[b] > 0 { made[b] as f64 / att[b] as f64 } else { 0.0 };
    w.market.kick_rates.push(KickRates { year, fg: [rate(0), rate(1), rate(2), rate(3)], xp: rate(4) });
    w.market.kick_rates.sort_by_key(|r| r.year);
}

/// The league's rates for a season's kicks: that season's once it has
/// ended, last season's for the one under way.
fn rates(w: &World, year: i32) -> Option<&KickRates> {
    let list = &w.market.kick_rates;
    list.iter().find(|r| r.year == year).or_else(|| list.iter().filter(|r| r.year < year).max_by_key(|r| r.year))
}

/// What his kicks say about him, in points of his rating: each field goal
/// and extra point he made over the league's rate at its distance, this
/// season, last season and the season before (`KICK_SEASONS`), as a make
/// rate over his field goal tries and `KICK_TRUST` more, at `KICK_SLOPE`.
/// Nothing for anyone but a kicker, or a kicker the league hasn't seen
/// kick. A miss off a blocked kick or a bad snap counts, as on real lines.
pub fn read(w: &World, i: usize) -> f64 {
    let p = &w.people[i];
    if p.player.position != Position::K {
        return 0.0;
    }
    let Some(c) = p.pro.as_ref() else { return 0.0 };
    let mut over = 0.0;
    let mut tries = 0.0;
    for s in c.seasons.iter().rev() {
        let back = (w.year - s.year).max(0) as usize;
        let Some(&weight) = KICK_SEASONS.get(back) else { break };
        let att = s.stats.fg_att.iter().sum::<u32>() + s.stats.xp_att;
        if att == 0 {
            continue;
        }
        let Some(r) = rates(w, s.year) else { continue };
        let mut o = 0.0;
        for b in 0..4 {
            o += s.stats.fg_made[b] as f64 - s.stats.fg_att[b] as f64 * r.fg[b];
        }
        o += s.stats.xp_made as f64 - s.stats.xp_att as f64 * r.xp;
        over += weight * o;
        tries += weight * s.stats.fg_att.iter().sum::<u32>() as f64;
    }
    if tries == 0.0 && over == 0.0 {
        return 0.0;
    }
    100.0 * KICK_SLOPE * over / (tries + KICK_TRUST)
}

/// His rating as the league sees it: his overall, and for a kicker what
/// his kicks say (`read`).
pub fn seen(w: &World, i: usize) -> f64 {
    let p = &w.people[i];
    if p.player.position != Position::K {
        return p.player.overall();
    }
    p.player.overall() + read(w, i)
}
