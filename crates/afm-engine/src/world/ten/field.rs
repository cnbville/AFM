//! What a staff's ten bring to a game day, for every team at every level on
//! the same rules: who calls the plays and how well (Scheme), how much of
//! the next opponent they know (Preparation) and how soon they answer what
//! hurts them (Adjustments), and what the head coach's Discipline and Game
//! Management are worth on the day.
//!
//! Knowing the opponent and answering him are the head coach's work with a
//! coordinator's part added, each read against the level's usual coach (`ten::usual`):
//! one more point is one more play known and four minutes sooner anywhere,
//! and no level's games drift because its coaches are better.

use super::{Attr, measured_head, sizes};
use crate::attributes::{Attr as Skill, AttributeGroup};
use crate::game::roster::Caller;
use crate::game::{GamePlayer, GameTeam};
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::CoachTier;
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
    /// One attribute as the staff brings it, on the match engine's scale: its
    /// norm for the level, the head coach's distance from his level's usual
    /// one in full and each other man's at his part.
    fn with(&self, w: &World, a: Attr, others: &[Option<usize>], part: f64) -> f64 {
        let rest: f64 = others
            .iter()
            .flatten()
            .filter(|&&c| Some(c) != self.head)
            .map(|&c| w.coaches[c].ability.get(a) - w.usual.caller(self.tier, a))
            .sum();
        measured_head(self.tier) + self.over(w, a) + part * rest
    }

    /// How far the head coach is over his level's usual one. A team with
    /// nobody in charge does worse than that man's.
    fn over(&self, w: &World, a: Attr) -> f64 {
        self.head.map_or(-1.0, |c| w.coaches[c].ability.get(a) - w.usual.head(self.tier, a))
    }

    /// The head coach's Game Management as the match engine reads it: the
    /// real rates of its decisions are the level's usual coach's.
    pub(crate) fn manages(&self, w: &World) -> f64 {
        clamp(measured_head(self.tier) + self.over(w, Attr::GameManagement), 1.0, 20.0)
    }

    /// How often the advice on his sideline is right in a hard decision.
    pub(crate) fn advice(&self, w: &World) -> f64 {
        sizes::advice_right(self.head.map_or(5.0, |c| w.coaches[c].ability.game_management))
    }

    /// How many of the opponent's 20 favorite plays the staff knows before
    /// the kickoff: its Preparation, and `rooms`, what the film rooms and
    /// the analysts bring (seven of the 20 at the best).
    pub(crate) fn film(&self, w: &World, rooms: f64) -> f64 {
        let knows = self.with(w, Attr::Preparation, &[self.oc, self.dc], sizes::STAFF_PREPARES);
        clamp(knows - 0.3 * measured_head(self.tier) + rooms, 1.0, 20.0)
    }

    /// A play caller from the coach who calls (S4: he runs a system he knows
    /// less well worse; plays and tactics topic 6.2: his calling skills).
    pub(crate) fn caller(&self, w: &World, who: Option<usize>, slot: Option<usize>) -> Caller {
        let who = who.or(self.head);
        let answers = clamp(self.with(w, Attr::Adjustments, &[who], sizes::STAFF_ADJUSTS), 1.0, 20.0);
        let Some(c) = who else {
            let v = measured_head(self.tier) - 2.0;
            return Caller { adaptation: answers, aggressiveness: 10.0, ..Caller::new(v, answers, 10.0) };
        };
        let co = &w.coaches[c];
        // Callers sit a point under the level's head coaches in the engine
        // (`game::synthetic`); each is read against his level's usual one.
        let at = |a: Attr| {
            clamp(measured_head(self.tier) - 1.0 + co.ability.get(a) - w.usual.caller(self.tier, a), 1.0, 20.0)
        };
        let (scheme, sideline) = (at(Attr::Scheme), at(Attr::GameManagement));
        let ambition = co.personality.ambition;
        let fit = slot.map_or(1.0, |s| 0.7 + 0.3 * co.systems.know[s]);
        // His own way with each part of a call sheet, beyond how good he is
        // (proposed, not confirmed).
        let own = |k: u64, sd: f64| sd * key_normal(k, c as u64);
        let part = |v: f64, k: u64, sd: f64| clamp(v + own(k, sd), 1.0, 20.0);
        Caller {
            skill: scheme * fit,
            adaptation: answers,
            aggressiveness: ambition,
            reading: part(scheme, 0x5EAD, 2.0) * fit,
            situational: part(sideline, 0x517A, 2.0),
            creativity: part(scheme, 0xC4EA, 3.0) * fit,
            nerve: clamp(0.04 * (ambition - 10.0) + own(0x4E4E, 0.4), -1.0, 1.0),
        }
    }

    /// One attribute as the staff brings it, and as the level's usual one
    /// does: his own, with a part of what each coordinator is over the usual
    /// coordinator.
    fn brings(&self, w: &World, a: Attr, part: f64) -> [f64; 2] {
        let usual = w.usual.head(self.tier, a);
        [usual + self.with(w, a, &[self.oc, self.dc], part) - measured_head(self.tier), usual]
    }

    /// What the head coach's Scheme and Discipline make of a dressed team,
    /// how many of the opponent's plays his staff knows and when it has the
    /// answers.
    /// Discipline: how many flags it draws. Scheme: how many of the 22
    /// starters fit what he runs. The level's typical coach leaves a team as
    /// it is; each point past him makes one more starter fit, the best fits
    /// first, and each point short costs one.
    pub(crate) fn coached(&self, w: &World, team: &mut GameTeam, inst: Option<&Installed>) {
        team.staff.knows = self.brings(w, Attr::Preparation, sizes::STAFF_PREPARES);
        team.staff.answers = self.brings(w, Attr::Adjustments, sizes::STAFF_ADJUSTS).map(sizes::answers_at);
        let Some(head) = self.head.map(|c| w.coaches[c].ability) else { return };
        team.staff.flags = sizes::flags(head.discipline, w.usual.head(self.tier, Attr::Discipline));
        let Some(inst) = inst else { return };
        let (had, have) = (
            sizes::starters_that_fit(w.usual.head(self.tier, Attr::Scheme)).round() as usize,
            sizes::starters_that_fit(head.scheme).round() as usize,
        );
        if had == have {
            return;
        }
        let fits = sizes::tried("FIT_POINTS", sizes::FIT_POINTS);
        let men = by_fit(w, team, inst);
        let (from, to) = (had.min(have).min(men.len()), had.max(have).min(men.len()));
        let by = if have > had { fits } else { -fits };
        for &k in &men[from..to] {
            let p = &mut team.players[k];
            let was = p.overall_at(p.position);
            for x in Skill::ALL {
                if x.profile().group != AttributeGroup::Physical {
                    p.attrs.set(x, clamp(p.attrs.get(x) + by, 1.0, 99.0));
                }
            }
            // He plays better or worse in this system, but his place on the
            // depth chart is still what he is.
            p.impression += was - p.overall_at(p.position);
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
                // As the depth chart reads them (`game::roster::depth_chart`).
                let seen = |p: &GamePlayer| p.overall_at(pos) + p.impression;
                seen(b).same_cmp(&seen(a)).then(a.id.cmp(&b.id))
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

/// How far one coach's own ideas go in a system, 1-20: his scheme with his
/// own spread, less in a system he knows less well. What a head coach would
/// plan himself, whatever his level.
pub(crate) fn creativity(w: &World, c: usize, slot: usize) -> f64 {
    let co = &w.coaches[c];
    let own = clamp(co.measured().scheme + 3.0 * key_normal(0xC4EA, c as u64), 1.0, 20.0);
    own * (0.7 + 0.3 * co.systems.know[slot])
}
