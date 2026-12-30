//! Every throw at a receiver, read from the frames the way NFL player
//! tracking was (`data/real-world/ball_flight.json`): how long the ball
//! flies, how near a defender is as it gets there, and what becomes of it.

use afm_engine::game::GameResult;
use afm_engine::game::pose::BallMode;
use afm_engine::game::sim::Frame;
use afm_engine::game::stats::PlayType;
use afm_engine::same::Same;

/// One throw.
#[derive(Clone, Copy, Debug)]
pub struct Throw {
    /// Yards along the ground from the passer's hand to the receiver as the
    /// ball gets there.
    pub thrown: f64,
    /// Seconds from the hand to there.
    pub flight: f64,
    /// Yards from the receiver to the nearest defender then.
    pub near: f64,
    pub air: f64,
    pub flat: bool,
    pub caught: bool,
    pub broken_up: bool,
    pub picked: bool,
}

#[derive(Default)]
pub struct Read {
    pub throws: Vec<Throw>,
}

impl Read {
    /// Adds a game played with its frames kept (and its routes, for the
    /// flats).
    pub fn add(&mut self, r: &GameResult) {
        for (n, frames) in &r.frames {
            let Some(p) = r.stats.plays.iter().find(|p| p.n == *n) else { continue };
            let Some(his) = p.target else { continue };
            if p.kind != PlayType::Pass || p.nullified || p.throw_away {
                continue;
            }
            let off = |f: &Frame| (f.t - p.time_to_throw).abs();
            let Some(i) = (0..frames.len()).min_by(|&a, &b| off(&frames[a]).same_cmp(&off(&frames[b]))) else {
                continue;
            };
            // The last frame with the ball in the air: it gets there within
            // the next tick.
            let air = |k: &usize| frames[*k].ball_mode == BallMode::Air;
            let Some(j) = (i..frames.len()).skip_while(|k| !air(k)).take_while(air).last() else { continue };
            let at = |f: &Frame, id: u32| f.players.iter().find(|q| q.0 == id).map(|q| (q.1 as f64, q.2 as f64));
            let (Some(hand), Some(me)) = (p.passer.and_then(|q| at(&frames[i], q)), at(&frames[j], his)) else {
                continue;
            };
            let near = p.on_field[1]
                .iter()
                .filter_map(|&d| at(&frames[j], d))
                .map(|(x, y)| (x - me.0).same_hypot(y - me.1))
                .fold(99.0, f64::min);
            self.throws.push(Throw {
                thrown: (me.0 - hand.0).same_hypot(me.1 - hand.1),
                flight: frames[j].t + 0.05 - p.time_to_throw,
                near,
                air: p.air_yards,
                flat: p.pass_jobs.iter().any(|x| x.0 == his && x.1.to_lowercase() == "flat"),
                caught: p.complete,
                broken_up: p.pbu.is_some(),
                picked: p.interception,
            });
        }
    }

    pub fn merge(&mut self, o: Read) {
        self.throws.extend(o.throws);
    }

    pub fn of(&self, which: impl Fn(&Throw) -> bool) -> Vec<Throw> {
        self.throws.iter().filter(|t| which(t)).copied().collect()
    }
}

/// The share of `throws` that are `which`.
pub fn share(throws: &[Throw], which: impl Fn(&Throw) -> bool) -> f64 {
    throws.iter().filter(|t| which(t)).count() as f64 / throws.len().max(1) as f64
}

/// The mean of `what` over `throws`.
pub fn mean(throws: &[Throw], what: impl Fn(&Throw) -> f64) -> f64 {
    throws.iter().map(what).sum::<f64>() / throws.len().max(1) as f64
}
