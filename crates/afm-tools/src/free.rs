//! How much room receivers have when the ball leaves, read from the frames
//! the way NFL player tracking was (`data/real-world/receivers_free.json`):
//! backs, receivers and tight ends 3 or more yards past the line, throws 1.5
//! to 4 seconds after the snap, no screens, no throwaways.

use afm_engine::game::GameResult;
use afm_engine::game::stats::PlayType;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use std::collections::HashMap;

/// One receiver at one throw.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    /// Yards past the line, and to the nearest defender.
    pub depth: f64,
    pub near: f64,
    pub fake: bool,
    pub target: bool,
}

/// One throw, and how it ended.
#[derive(Clone, Copy, Debug)]
pub struct Throw {
    pub air: f64,
    /// The room its target had when it left (none behind the line's 22 men).
    pub near: f64,
    pub caught: bool,
    pub picked: bool,
    pub broken_up: bool,
}

#[derive(Default)]
pub struct Read {
    pub dropbacks: usize,
    pub rooms: Vec<Room>,
    pub throws: Vec<Throw>,
}

impl Read {
    /// Adds a game played with its frames kept.
    pub fn add(&mut self, r: &GameResult, positions: &HashMap<u32, Position>) {
        for (n, frames) in &r.frames {
            let Some(p) = r.stats.plays.iter().find(|p| p.n == *n) else { continue };
            let call = p.call.to_lowercase();
            if p.kind != PlayType::Pass
                || p.nullified
                || p.throw_away
                || ["screen", "bubble", "tunnel", "rpo", "hail mary"].iter().any(|s| call.contains(s))
                || !(1.5..=4.0).contains(&p.time_to_throw)
            {
                continue;
            }
            let off = |f: &afm_engine::game::sim::Frame| (f.t - p.time_to_throw).abs();
            let Some(f) = frames.iter().min_by(|a, b| off(a).same_cmp(&off(b))) else { continue };
            let line = 100.0 - p.yardline_100;
            let at = |id: u32| f.players.iter().find(|q| q.0 == id).map(|q| (q.1 as f64, q.2 as f64));
            let near = |(x, y): (f64, f64)| {
                p.on_field[1]
                    .iter()
                    .filter_map(|&d| at(d))
                    .map(|(a, b)| (a - x).same_hypot(b - y))
                    .fold(f64::MAX, f64::min)
            };
            self.dropbacks += 1;
            for &id in &p.on_field[0] {
                let route = matches!(positions.get(&id), Some(Position::WR | Position::TE | Position::RB));
                let Some(spot) = at(id).filter(|s| route && s.0 - line >= 3.0) else { continue };
                self.rooms.push(Room {
                    depth: spot.0 - line,
                    near: near(spot),
                    fake: p.play_action,
                    target: p.target == Some(id),
                });
            }
            if let Some(spot) = p.target.and_then(at) {
                self.throws.push(Throw {
                    air: p.air_yards,
                    near: near(spot),
                    caught: p.complete,
                    picked: p.interception,
                    broken_up: p.pbu.is_some(),
                });
            }
        }
    }

    pub fn merge(&mut self, o: Read) {
        self.dropbacks += o.dropbacks;
        self.rooms.extend(o.rooms);
        self.throws.extend(o.throws);
    }

    /// Receivers with nobody within 7 yards, per 100 dropbacks.
    pub fn free(&self, which: impl Fn(&Room) -> bool) -> f64 {
        100.0 * self.rooms.iter().filter(|r| r.near > 7.0 && which(r)).count() as f64 / self.dropbacks.max(1) as f64
    }
}
