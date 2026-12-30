//! Every straight dropback, read from the frames the way NFL player tracking
//! was (`data/real-world/rush_timing.json`): how long the passer holds the
//! ball, how deep he stands, how far the rush has come, and what becomes of
//! him once a rusher is within a yard and a half.

use afm_engine::game::GameResult;
use afm_engine::game::pose::Act;
use afm_engine::game::stats::PlayType;
use afm_engine::same::Same;

/// The seconds after the snap it is read at, each half second to 4.
pub const AT: [f64; 8] = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0];
/// A rusher this near the passer, yards, is on him.
const NEAR: f64 = 1.5;

/// One dropback.
#[derive(Clone, Debug)]
pub struct Drop {
    pub sacked: bool,
    pub thrown: bool,
    /// When the ball left him, or he went down with it.
    pub ended: f64,
    /// While he has the ball: his depth, the mean depth past the line of the
    /// men who rushed off it, and the nearest rusher to him, at each of
    /// `AT`.
    pub at: [Option<(f64, f64, f64)>; 8],
    /// When a rusher first got within `NEAR` of him.
    pub near: Option<f64>,
}

#[derive(Default)]
pub struct Read {
    pub drops: Vec<Drop>,
}

impl Read {
    /// Adds a game played with its frames kept.
    pub fn add(&mut self, r: &GameResult) {
        for (n, frames) in &r.frames {
            let Some(p) = r.stats.plays.iter().find(|p| p.n == *n) else { continue };
            let Some(passer) = p.passer else { continue };
            let call = p.call.to_lowercase();
            // The rolled and the screened are out, as they are in the real
            // read.
            let other = ["screen", "bubble", "tunnel", "rpo", "hail", "boot", "spike"].iter().any(|x| call.contains(x));
            if p.nullified
                || p.play_action
                || other
                || !matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)
                || frames.len() < 6
            {
                continue;
            }
            let line = 100.0 - p.yardline_100;
            let rush: Vec<u32> =
                (0..p.on_field[1].len()).filter(|k| p.rushed >> k & 1 == 1).map(|k| p.on_field[1][k]).collect();
            let front: Vec<u32> = frames[0]
                .players
                .iter()
                .filter(|m| rush.contains(&m.0) && (m.1 as f64 - line).abs() < 2.6)
                .map(|m| m.0)
                .collect();
            let sacked = p.kind == PlayType::Sack || !p.sackers.is_empty();
            let mut d = Drop { sacked, thrown: false, ended: p.time_to_throw, at: [None; 8], near: None };
            d.thrown = !sacked && !p.scramble;
            for f in frames {
                let has = f.players.get(f.holder as usize).is_some_and(|m| m.0 == passer);
                let throwing = f.players.iter().zip(&f.poses).any(|(m, o)| m.0 == passer && o.act == Act::Throw);
                if f.t > 3.0 / 10.0 && !has && !throwing || (sacked || d.thrown) && f.t >= d.ended {
                    break;
                }
                let Some(me) = f.players.iter().find(|m| m.0 == passer).map(|m| (m.1 as f64, m.2 as f64)) else {
                    break;
                };
                let gap = f
                    .players
                    .iter()
                    .filter(|m| rush.contains(&m.0))
                    .map(|m| (m.1 as f64 - me.0).same_hypot(m.2 as f64 - me.1))
                    .fold(f64::INFINITY, f64::min);
                if f.t >= 0.8 && gap < NEAR && d.near.is_none() {
                    d.near = Some(f.t);
                }
                if let Some(k) = AT.iter().position(|t| (t - f.t).abs() < 0.026)
                    && d.at[k].is_none()
                    && gap.is_finite()
                {
                    let deep: Vec<f64> =
                        f.players.iter().filter(|m| front.contains(&m.0)).map(|m| line - m.1 as f64).collect();
                    let mean = deep.iter().sum::<f64>() / deep.len().max(1) as f64;
                    d.at[k] = Some((line - me.0, mean, gap));
                }
            }
            self.drops.push(d);
        }
    }

    pub fn merge(&mut self, o: Read) {
        self.drops.extend(o.drops);
    }

    /// The share of dropbacks he still has the ball on at `AT[k]`.
    pub fn held(&self, k: usize) -> f64 {
        self.share(|d| d.at[k].is_some())
    }

    pub fn share(&self, which: impl Fn(&Drop) -> bool) -> f64 {
        self.drops.iter().filter(|d| which(d)).count() as f64 / self.drops.len().max(1) as f64
    }

    /// The mean of his depth (0), the line's depth (1) or the nearest
    /// rusher's distance (2) at `AT[k]`.
    pub fn mean(&self, k: usize, what: usize) -> f64 {
        let v: Vec<f64> = self.drops.iter().filter_map(|d| d.at[k]).map(|x| [x.0, x.1, x.2][what]).collect();
        v.iter().sum::<f64>() / v.len().max(1) as f64
    }

    /// The middle sack's time.
    pub fn sack_time(&self) -> f64 {
        middle(self.drops.iter().filter(|d| d.sacked).map(|d| d.ended).collect())
    }

    /// Once a rusher is on him: how often he is sacked, how often he still
    /// throws, and the middle time until he is down.
    pub fn on_him(&self) -> (f64, f64, f64) {
        let on: Vec<&Drop> = self.drops.iter().filter(|d| d.near.is_some()).collect();
        let n = on.len().max(1) as f64;
        let part = |f: fn(&Drop) -> bool| on.iter().filter(|d| f(d)).count() as f64 / n;
        let down = on.iter().filter(|d| d.sacked).map(|d| d.ended - d.near.unwrap_or(d.ended)).collect();
        (part(|d| d.sacked), part(|d| d.thrown), middle(down))
    }
}

fn middle(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.same_cmp(b));
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}
