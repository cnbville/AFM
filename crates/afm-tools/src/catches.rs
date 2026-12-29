//! What happens in the moments after a catch, read from the frames the way
//! NFL player tracking was (`data/real-world/after_catch.json`): how near the
//! nearest defender is a tick before he has it, how long he stays up, and what he
//! gains after it.

use afm_engine::game::GameResult;
use afm_engine::game::stats::PlayType;
use afm_engine::same::Same;

/// One catch.
#[derive(Clone, Copy, Debug)]
pub struct Catch {
    pub air: f64,
    /// Yards to the nearest defender a tenth of a second before he has it.
    pub near: f64,
    /// Seconds from the catch until he is down, out or in.
    pub up: f64,
    pub yac: f64,
    pub screen: bool,
}

#[derive(Default)]
pub struct Read {
    pub catches: Vec<Catch>,
}

impl Read {
    /// Adds a game played with its frames kept.
    pub fn add(&mut self, r: &GameResult) {
        for (n, frames) in &r.frames {
            let Some(p) = r.stats.plays.iter().find(|p| p.n == *n) else { continue };
            let (Some(his), Some(last)) = (p.target, frames.last()) else { continue };
            if p.kind != PlayType::Pass || p.nullified || !p.complete {
                continue;
            }
            // He has it, or he went down in the tick he caught it: no frame
            // shows him with the ball.
            let holds = |f: &afm_engine::game::sim::Frame| {
                f.t > p.time_to_throw && f.players.get(f.holder as usize).is_some_and(|q| q.0 == his)
            };
            let i = frames.iter().position(holds).unwrap_or(frames.len() - 1);
            let at = &frames[i];
            // The nearest man a tick before: a tackler who has him is pulled
            // in to him in the frame of the catch.
            let before = &frames[i.saturating_sub(1)];
            let Some(me) = before.players.iter().find(|q| q.0 == his) else { continue };
            let near = before
                .players
                .iter()
                .filter(|q| p.on_field[1].contains(&q.0))
                .map(|q| ((q.1 - me.1) as f64).same_hypot((q.2 - me.2) as f64))
                .fold(f64::MAX, f64::min);
            let call = p.call.to_lowercase();
            self.catches.push(Catch {
                air: p.air_yards.min(p.yardline_100),
                near,
                up: last.t - at.t,
                yac: p.yac,
                screen: call.contains("screen"),
            });
        }
    }

    pub fn merge(&mut self, o: Read) {
        self.catches.extend(o.catches);
    }

    /// The catches that were no screen and are `which`.
    pub fn of(&self, which: impl Fn(&Catch) -> bool) -> Vec<Catch> {
        self.catches.iter().filter(|c| !c.screen && which(c)).copied().collect()
    }
}

/// The middle time up, the share down within a fifth of a second and the
/// mean yards after the catch.
pub fn summary(of: &[Catch]) -> (f64, f64, f64) {
    let n = of.len().max(1) as f64;
    let mut up: Vec<f64> = of.iter().map(|c| c.up).collect();
    up.sort_by(f64::same_cmp);
    (
        up.get(up.len() / 2).copied().unwrap_or(0.0),
        up.iter().filter(|&&u| u <= 0.21).count() as f64 / n,
        of.iter().map(|c| c.yac).sum::<f64>() / n,
    )
}
