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

use super::{Attr, sizes, typical_head};
use crate::attributes::{Attr as Skill, AttributeGroup};
use crate::game::GameTeam;
use crate::game::roster::Caller;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{CoachTier, level_ability};
use crate::world::season::key_normal;
use crate::world::stories::person_index;
use crate::world::systems::{Installed, fit_to, fits_of, kinds};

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
        let (mean, assistant) = (typical_head(self.tier), level_ability(self.tier).0);
        let off = |c: Option<usize>| c.map_or(0.0, |c| w.coaches[c].ability.get(a) - assistant);
        let rest: f64 = others.iter().filter(|c| c.is_some() && **c != self.head).map(|&c| off(c)).sum();
        // A team with nobody in charge prepares and answers worse.
        let head = self.head.map_or(-1.0, |c| w.coaches[c].ability.get(a) - mean);
        mean + head + part * rest
    }

    /// How many of the opponent's 20 favorite plays the staff knows before
    /// the kickoff: its Preparation, and `rooms`, what the film rooms and
    /// the analysts bring (seven of the 20 at the best).
    pub(crate) fn film(&self, w: &World, rooms: f64) -> f64 {
        clamp(self.with(w, Attr::Preparation, &[self.oc, self.dc], sizes::STAFF_PREPARES) - 0.3 * typical_head(self.tier) + rooms, 1.0, 20.0)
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

    /// What the head coach's Scheme and Discipline make of a dressed team.
    /// Discipline: how many flags it draws. Scheme: how many of the 22
    /// starters fit what he runs. The level's typical coach leaves a team as
    /// it is; each point past him makes one more starter fit, the best fits
    /// first, and each point short costs one.
    pub(crate) fn coached(&self, w: &World, team: &mut GameTeam, inst: Option<&Installed>) {
        let typical = typical_head(self.tier);
        let Some(head) = self.head.map(|c| w.coaches[c].ability) else { return };
        team.staff.flags = sizes::flags(head.discipline, typical);
        let Some(inst) = inst else { return };
        let (had, have) = (
            sizes::starters_that_fit(typical).round() as usize,
            sizes::starters_that_fit(head.scheme).round() as usize,
        );
        if had == have {
            return;
        }
        let men = by_fit(w, team, inst);
        let (from, to) = (had.min(have).min(men.len()), had.max(have).min(men.len()));
        let by = if have > had { sizes::FIT_POINTS } else { -sizes::FIT_POINTS };
        for &k in &men[from..to] {
            let a = &mut team.players[k].attrs;
            for x in Skill::ALL {
                if x.profile().group != AttributeGroup::Physical {
                    a.set(x, clamp(a.get(x) + by, 1.0, 99.0));
                }
            }
        }
    }
}

/// The team's 22 starters, the best fits to its systems first.
fn by_fit(w: &World, team: &GameTeam, inst: &Installed) -> Vec<usize> {
    let mut men: Vec<(f64, u32, usize)> = Vec::with_capacity(24);
    for pos in Position::ALL {
        if kinds(pos).is_empty() {
            continue;
        }
        let mut at: Vec<usize> = match team.order.iter().find(|x| x.0 == pos) {
            Some((_, ids)) => ids.iter().filter_map(|id| team.players.iter().position(|p| p.id == *id)).collect(),
            None => (0..team.players.len()).filter(|&k| team.players[k].position == pos).collect(),
        };
        if !team.order.iter().any(|x| x.0 == pos) {
            at.sort_by(|&a, &b| {
                let (a, b) = (&team.players[a], &team.players[b]);
                b.overall_at(pos).same_cmp(&a.overall_at(pos)).then(a.id.cmp(&b.id))
            });
        }
        for k in at.into_iter().take(inst.places(pos).starters) {
            let id = team.players[k].id;
            let fit = person_index(w, id).map_or(0.0, |i| fit_to(&fits_of(w, i), pos, inst));
            men.push((fit, id, k));
        }
    }
    men.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    men.into_iter().map(|m| m.2).collect()
}
