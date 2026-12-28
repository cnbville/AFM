//! A man who changes position in an open career learns his new job.
//!
//! Nobody has ever taught him the skills only the new spot uses, and what
//! nobody works on fades, so without this a man of 20 stood years behind at
//! every other spot, no staff ever saw a reason to move him, and the few it
//! did move stayed bad there. Real staffs move 4 to 6 of 100 returning men
//! to another position group a year (ESPN's rosters, 2022 to 2026), most of
//! them between jobs that share a lot: linebacker and the line, a defensive
//! back and linebacker, a receiver and a corner.
//!
//! His coaches teach him those skills from the start, up to where the rest
//! of his game stands beside the usual man of the new spot: a receiver whose
//! hands and feet are better than the usual corner's becomes a better corner
//! than the usual one. How fast depends on how much the new job asks of what
//! the old one asked too (`alike`): a safety is a linebacker within two
//! years, and a receiver never becomes a quarterback. His staff weighs a move
//! knowing it (`athlete::SpotLook`), and so does everyone who forecasts him
//! (`outlook`). Proposed, not confirmed.

#[cfg(test)]
mod tests;

use crate::attributes::{Attr, Attributes};
use crate::game::synthetic::typical;
use crate::open_learning::{drilled, taught_at};
use crate::player::{Level, Player};
use crate::positions::{POSITION_COUNT, Position, weight};
use crate::same::Same;
use std::sync::LazyLock;

/// How fast he closes what he lacks, a year, where the old job asked for all
/// the new one does. At half as much he closes a third of it in his first
/// year and three quarters in three.
const PACE: f64 = 0.9;
/// How many years he counts as new.
const YEARS: u32 = 3;

/// How much of what a job asks the other asked of him too, body and all.
static ALIKE: LazyLock<[[f64; POSITION_COUNT]; POSITION_COUNT]> = LazyLock::new(|| {
    Position::ALL.map(|from| {
        Position::ALL.map(|to| {
            let both: f64 = Attr::ALL.iter().map(|&a| weight(from, a).min(weight(to, a))).sum();
            both / Attr::ALL.iter().map(|&a| weight(to, a)).sum::<f64>().max(1e-9)
        })
    })
});

pub(crate) fn alike(from: Position, to: Position) -> f64 {
    ALIKE[from.index()][to.index()]
}

/// One move, from the spot he learned to the one he is new at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Move {
    from: Position,
    to: Position,
    level: Level,
}

/// The move a man is still learning at `age`, and the years of it left.
pub(crate) fn learning(p: &Player, level: Level, age: u32) -> Option<(Move, f64)> {
    let [.., (_, from), (at, to)] = p.position_history[..] else { return None };
    let left = (at + YEARS).checked_sub(age).filter(|&y| y > 0)?;
    let moved = p.learning.is_some() && to == p.position && from != to && !to.is_specialist();
    moved.then_some((Move { from, to, level }, f64::from(left.min(YEARS))))
}

impl Move {
    pub(crate) fn new(from: Position, to: Position, level: Level) -> Move {
        Move { from, to, level }
    }

    /// How the skills both jobs use stand beside the usual man's at the new
    /// spot, on average.
    fn beside(&self, ratings: &Attributes) -> f64 {
        let (mut sum, mut n) = (0.0, 0.0);
        for a in Attr::ALL {
            if taught_at(self.from, a) && taught_at(self.to, a) {
                sum += ratings.get(a) - typical(self.level, self.to, a);
                n += 1.0;
            }
        }
        if n > 0.0 { sum / n } else { 0.0 }
    }

    /// What `years` at the new spot add to each skill the old one never
    /// asked for, on top of everyday work.
    pub(crate) fn learns(&self, ratings: &mut Attributes, years: f64) {
        let share = -(-PACE * alike(self.from, self.to) * years).same_exp_m1();
        if share <= 0.0 {
            return;
        }
        let beside = self.beside(ratings);
        for a in Attr::ALL {
            if drilled(a) && taught_at(self.to, a) && !taught_at(self.from, a) {
                let lacks = typical(self.level, self.to, a) + beside - ratings.get(a);
                if lacks > 0.0 {
                    ratings.add(a, share * lacks);
                }
            }
        }
    }

    /// The same for his first years there, as a staff weighing the move
    /// counts on it.
    pub(crate) fn in_time(&self, ratings: &mut Attributes) {
        self.learns(ratings, f64::from(YEARS));
    }
}
