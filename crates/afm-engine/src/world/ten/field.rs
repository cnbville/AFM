//! What a staff's ten bring to a game day, for every team at every level on
//! the same rules: who calls the plays and how well (Scheme), how much of
//! the next opponent they know (Preparation) and how soon they answer what
//! hurts them (Adjustments). The head coach's Discipline, Leadership and
//! Game Management go to the engine as they are.
//!
//! Knowing the opponent and answering him are the head coach's work with a
//! coordinator's part added, each read against the level's typical coach:
//! one more point is one more play known and four minutes sooner anywhere,
//! and no level's games drift because its coaches are better.

use super::{Attr, sizes};
use crate::game::roster::Caller;
use crate::rng::clamp;
use crate::world::World;
use crate::world::coach::{CoachTier, level_ability};
use crate::world::season::key_normal;

/// The staff around one game: the head coach on the sideline, his two
/// coordinators and the level they coach at.
#[derive(Clone, Copy)]
pub(crate) struct Bench {
    pub(crate) head: Option<usize>,
    pub(crate) oc: Option<usize>,
    pub(crate) dc: Option<usize>,
    pub(crate) tier: CoachTier,
}

impl Bench {
    /// One attribute as the staff brings it: the level's typical coach, the
    /// head coach's distance from him in full and each other man's at his
    /// part.
    fn with(&self, w: &World, a: Attr, others: &[Option<usize>], part: f64) -> f64 {
        let mean = level_ability(self.tier).0;
        let off = |c: Option<usize>| c.map_or(0.0, |c| w.coaches[c].ability.get(a) - mean);
        let rest: f64 = others.iter().filter(|c| c.is_some() && **c != self.head).map(|&c| off(c)).sum();
        // A team with nobody in charge prepares and answers worse.
        let head = if self.head.is_some() { off(self.head) } else { -1.0 };
        mean + head + part * rest
    }

    /// How many of the opponent's 20 favorite plays the staff knows before
    /// the kickoff: its Preparation, and `rooms`, what the film rooms and
    /// the analysts bring (seven of the 20 at the best).
    pub(crate) fn film(&self, w: &World, rooms: f64) -> f64 {
        clamp(self.with(w, Attr::Preparation, &[self.oc, self.dc], sizes::STAFF_PREPARES) - 0.3 * level_ability(self.tier).0 + rooms, 1.0, 20.0)
    }

    /// A play caller from the coach who calls (S4: he runs a system he knows
    /// less well worse; plays and tactics topic 6.2: his calling skills).
    pub(crate) fn caller(&self, w: &World, who: Option<usize>, slot: Option<usize>) -> Caller {
        let who = who.or(self.head);
        let answers = clamp(self.with(w, Attr::Adjustments, &[who], sizes::STAFF_ADJUSTS), 1.0, 20.0);
        let Some(c) = who else {
            let v = level_ability(self.tier).0 - 1.0;
            return Caller { adaptation: answers, aggressiveness: 10.0, ..Caller::new(v, answers, 10.0) };
        };
        let co = &w.coaches[c];
        let a = &co.ability;
        let ambition = co.personality.ambition;
        let fit = slot.map_or(1.0, |s| 0.7 + 0.3 * co.systems.know[s]);
        // His own way with each part of a call sheet, beyond how good he is
        // (proposed, not confirmed).
        let own = |k: u64, sd: f64| sd * key_normal(k, c as u64);
        let part = |v: f64, k: u64, sd: f64| clamp(v + own(k, sd), 1.0, 20.0);
        Caller {
            skill: a.scheme * fit,
            adaptation: answers,
            aggressiveness: ambition,
            reading: part(a.scheme, 0x5EAD, 2.0) * fit,
            situational: part(a.game_management, 0x517A, 2.0),
            creativity: part(a.scheme, 0xC4EA, 3.0) * fit,
            nerve: clamp(0.04 * (ambition - 10.0) + own(0x4E4E, 0.4), -1.0, 1.0),
        }
    }
}
