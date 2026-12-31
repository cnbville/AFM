//! How long a man's body lasts: the years it holds longer or gives out
//! sooner than the usual man's at his position. Every reader of ageing goes
//! through `years`: when his quickness starts to go, how much the hits wear
//! on him and when he hangs it up (`development`, `training`, `career`,
//! `world::pro`).
//!
//! Four parts, sized on 2,137 real NFL careers
//! (`data/real-world/nfl_longevity.json`, `docs/trials/who-lasts.md`): the
//! body he was born with, how heavy he is for his job, the seasons he
//! has lost to injury and how he looks after himself. The last three move who lasts
//! and leave the usual man where he was: each is read beside the usual man
//! at his position. All sizes proposed, not confirmed.

use crate::body::combine_size;
use crate::development::season_games;
use crate::player::{Level, Player, Trait};
use crate::positions::{POSITION_COUNT, Position};
use crate::same::Same;

/// What the body he was born with keeps of its own draw (`Player::longevity`,
/// spread 1.3 years): about six parts in ten of what decides it stay luck,
/// so the rare bodies (Gore, Peterson, Henry) are as rare as before.
const BORN: f64 = 0.78;

/// Years a body gives up for each spread of weight over the usual man at his
/// position (QB, RB, WR, TE, OT, IOL, EDGE, DT, LB, CB, S and the
/// specialists). Real men that much heavier played 0.08 to 0.24 fewer
/// seasons after 27 at the same quality; a tight end's weight cost nothing.
const HEAVY: [f64; POSITION_COUNT] =
    [-0.18, -0.49, -0.30, 0.0, -0.29, -0.45, -0.41, -0.19, -0.33, -0.26, -0.53, 0.0, 0.0, 0.0];

/// Years a season lost to injury since high school takes off his last ones: a
/// real one by 27 cost 0.44 seasons later, the same at every position and
/// whether it came early or late.
const INJURY: f64 = 0.93;
/// The share of a season's games that makes it a lost one, as the real men's
/// were counted (45% of its weeks on a reserve list): eight weeks out from
/// December on cost him three games, and no season.
const LOST: f64 = 0.45;
/// The seasons the usual man of 27 has lost: 0.33 of them in today's NFL
/// (nflverse 2016-2026, the men who play at 27) and the rest in college.
const INJURIES_USUAL: f64 = 0.4;

/// Years a spread of care for his body gives once his habits have had their
/// time. Public data can't show it, so it is sized on twins: about half of
/// how a body ages runs in the family, the rest in how a man lives.
pub(crate) const CARE: f64 = 0.6;
/// The share of what his habits give that a year adds: about four years
/// until most of it shows, and as long to undo it.
const CARE_YEAR: f64 = 0.25;

/// How he looks after himself, in spreads over the middle of the scale: his
/// work ethic and his professionalism together.
pub fn habits(p: &Player) -> f64 {
    let z = |v: f64| (v - 10.0) / 3.5;
    (z(p.personality.work_ethic) + z(p.personality.traits.get(Trait::Professionalism))) / 1.643
}

/// The age from which a pro counts in `Usual`. The usual man is the one whose
/// body starts to show its years: careless men wash out before that, and read
/// beside them too everyone left would last longer than real men do.
const SETTLED: u32 = 26;

/// The NFL's grown men by position and how they look after themselves on
/// average: a man's habits are read against theirs.
#[derive(Clone, Default)]
pub struct Usual {
    sum: [f64; POSITION_COUNT],
    n: [f64; POSITION_COUNT],
}

impl Usual {
    /// Counts a pro in, once he is old enough (`SETTLED`).
    pub fn add(&mut self, p: &Player) {
        if p.age < SETTLED {
            return;
        }
        let pos = p.position.index();
        self.sum[pos] += habits(p);
        self.n[pos] += 1.0;
    }

    /// The usual pro's habits at a position; none with nobody there.
    pub fn get(&self, pos: Position) -> Option<f64> {
        let pos = pos.index();
        (self.n[pos] > 0.0).then(|| self.sum[pos] / self.n[pos])
    }
}

/// Another NFL year of living as he does, on what his habits have given his
/// body so far (`GameTraits::cared`). A man without an account (a rookie, or
/// anyone in an older save) starts it with the years since he left high
/// school, lived the way he lives now: only pros are read beside each other,
/// since who gets that far already works harder than the men he left behind.
pub(crate) fn another_year(p: &mut Player, usual: f64) {
    let gives = CARE * (habits(p) - usual);
    let so_far = match p.game.cared {
        Some(v) => f64::from(v) + CARE_YEAR * (gives - f64::from(v)),
        None => gives * (1.0 - (1.0 - CARE_YEAR).same_powi(p.age.saturating_sub(17).clamp(1, 12) as i32)),
    };
    p.game.cared = Some(so_far as f32);
}

/// The years he was born with: luck, and never on a screen.
pub fn born(p: &Player) -> f64 {
    BORN * p.longevity
}

/// The years his build gives or takes: heavy for his job goes sooner.
pub fn build(p: &Player) -> f64 {
    let (_, _, usual, spread) = combine_size(p.position);
    HEAVY[p.position.index()] * (p.body.weight - usual) / spread
}

/// A boy who stands in for the usual man at his position, whatever he weighs
/// (`progression::fit_drift`): his luck takes up what his build gives. Most
/// boys never weigh what a pro does, and read as they are they would last
/// longer than the pros the fit is for.
pub(crate) fn stand_in(p: &mut Player, luck: f64) {
    p.longevity = luck - build(p) / BORN;
}

/// The seasons he has lost to injury since high school.
pub fn lost_seasons(p: &Player) -> usize {
    let lost = |games, level| f64::from(games) >= LOST * f64::from(season_games(level));
    p.history.iter().filter(|h| h.level != Level::HS && lost(h.games_missed, h.level)).count()
}

/// The years his lost seasons have taken, beside the usual man's.
pub fn injuries(p: &Player) -> f64 {
    -INJURY * (lost_seasons(p) as f64 - INJURIES_USUAL)
}

/// The years his habits have given or cost him so far.
pub fn care(p: &Player) -> f64 {
    f64::from(p.game.cared.unwrap_or(0.0))
}

/// How many years longer (or, below zero, sooner) than the usual man's at
/// his position his body lasts.
pub fn years(p: &Player) -> f64 {
    born(p) + build(p) + injuries(p) + care(p)
}

/// The parts that point the way his body went, biggest first, in words (trial
/// tooling: the class's career stories).
pub(crate) fn why(p: &Player, long: bool) -> String {
    let hurt = lost_seasons(p);
    let mut parts = [
        (born(p), "born with it".to_string()),
        (build(p), if long { "light for his position" } else { "heavy for his position" }.to_string()),
        (
            injuries(p),
            match hurt {
                0 => "never lost a season to injury".to_string(),
                1 => "a season lost to injury".to_string(),
                n => format!("{n} seasons lost to injury"),
            },
        ),
        (care(p), if long { "looked after himself" } else { "careless with his body" }.to_string()),
    ];
    parts.sort_by(|a, b| b.0.abs().same_cmp(&a.0.abs()));
    let named: Vec<String> =
        parts.into_iter().filter(|x| if long { x.0 > 0.4 } else { x.0 < -0.4 }).map(|x| x.1).collect();
    named.join(", ")
}
