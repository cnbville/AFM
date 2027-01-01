//! What your ten bring to a game day: how well you call plays (Scheme), how
//! much of the next opponent your staff knows (Preparation), how soon it
//! answers what hurts it (Adjustments), and what your Discipline and Game
//! Management are worth on the day. Every other staff, and every other man on
//! yours, calls and prepares by the ratings coaches always had.
//!
//! Knowing the opponent and answering him are the head coach's work with a
//! coordinator's part added, each read against the level's usual coach
//! (`ten::usual`): one more point is one more play known and four minutes
//! sooner anywhere.

use super::{Ability, Attr, measured_head, sizes, usual};
use crate::attributes::{Attr as Skill, AttributeGroup};
use crate::game::roster::Caller;
use crate::game::{GamePlayer, GameTeam};
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::CoachTier;
use crate::world::season::{coach_caller, key_normal};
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
    /// Your ten, when this is the team you are head coach of.
    fn yours<'w>(&self, w: &'w World) -> Option<&'w Ability> {
        self.head.and_then(|c| w.coaches[c].ten())
    }

    /// What a man on your staff is over his level's usual coordinator in
    /// preparing for an opponent (his scheme) or answering him (his game
    /// management), in points.
    fn part(&self, w: &World, c: usize, a: Attr) -> f64 {
        let r = w.coaches[c].measured();
        let v = if a == Attr::Preparation { r.scheme } else { r.game_management };
        sizes::from_measured(a, v) - usual::caller(self.tier, a)
    }

    /// One of yours over your level's usual head coach, with a part of what
    /// each of `others` is over the usual coordinator.
    fn over(&self, w: &World, you: &Ability, a: Attr, others: &[Option<usize>], part: f64) -> f64 {
        let rest: f64 = others.iter().flatten().filter(|&&c| Some(c) != self.head).map(|&c| self.part(w, c, a)).sum();
        you.get(a) - usual::head(self.tier, a) + part * rest
    }

    /// The head coach's game management as the match engine reads it. Yours
    /// counts from your level's usual one.
    pub(crate) fn manages(&self, w: &World) -> f64 {
        match (self.yours(w), self.head) {
            (Some(you), _) => {
                clamp(measured_head(self.tier) + self.over(w, you, Attr::GameManagement, &[], 0.0), 1.0, 20.0)
            }
            (None, Some(c)) => w.coaches[c].measured().game_management,
            (None, None) => self.nobody(),
        }
    }

    /// A staff with nobody in the job (the NFL's interim is a 10).
    fn nobody(&self) -> f64 {
        if self.tier == CoachTier::Nfl { 10.0 } else { 9.0 }
    }

    /// How often the advice on your sideline is right in a hard decision: by
    /// your Game Management, or your head coach's when you work for one.
    pub(crate) fn advice(&self, w: &World) -> f64 {
        sizes::advice_right(match (self.yours(w), self.head) {
            (Some(you), _) => you.game_management,
            (None, Some(c)) => sizes::from_measured(Attr::GameManagement, w.coaches[c].measured().game_management),
            (None, None) => 5.0,
        })
    }

    /// How much of the opponent's film the staff has on him, 1-20: a staff's
    /// is its coordinators' eye (a high school's its head coach's), yours
    /// your Preparation with their part, and `rooms` and `more` what the
    /// film rooms and the analysts bring (seven of the 20 at the best).
    pub(crate) fn film(&self, w: &World, rooms: f64, more: f64) -> f64 {
        if let Some(you) = self.yours(w) {
            let over = self.over(w, you, Attr::Preparation, &[self.oc, self.dc], sizes::STAFF_PREPARES);
            return clamp(0.7 * measured_head(self.tier) + over + rooms + more, 1.0, 20.0);
        }
        let eye = |c: Option<usize>| {
            c.or(self.head).map_or(self.nobody(), |c| match w.coaches[c].ten() {
                // You, as one of the coordinators.
                Some(you) => sizes::measured(Attr::Preparation, you.preparation).min(20.0),
                None => w.coaches[c].measured().scheme,
            })
        };
        let (oc, dc) = if self.tier == CoachTier::HighSchool { (None, None) } else { (self.oc, self.dc) };
        clamp(0.35 * (eye(oc) + eye(dc)) + rooms + more, 1.0, 20.0)
    }

    /// The man who calls one side: by his ratings, or by your ten when you
    /// call it. On your team his answers come from you (Adjustments), with
    /// his own part.
    pub(crate) fn caller(&self, w: &World, who: Option<usize>, slot: usize) -> Caller {
        let who = who.or(self.head);
        let answers = self.yours(w).map(|you| {
            let over = self.over(w, you, Attr::Adjustments, &[who], sizes::STAFF_ADJUSTS);
            clamp(measured_head(self.tier) + over, 1.0, 20.0)
        });
        let Some((c, ten)) = who.and_then(|c| Some((c, w.coaches[c].ten()?))) else {
            let his = coach_caller(w, who, slot, self.nobody());
            return Caller { adaptation: answers.unwrap_or(his.adaptation), ..his };
        };
        let co = &w.coaches[c];
        // Callers sit a point under the level's head coaches in the engine
        // (`game::synthetic`); you are read against your level's usual one.
        let at = |a: Attr| clamp(measured_head(self.tier) - 1.0 + ten.get(a) - usual::caller(self.tier, a), 1.0, 20.0);
        let (scheme, sideline) = (at(Attr::Scheme), at(Attr::GameManagement));
        let ambition = co.personality.ambition;
        let fit = 0.7 + 0.3 * co.systems.know[slot];
        // Your own way with each part of a call sheet, beyond how good you
        // are (proposed, not confirmed).
        let own = |k: u64, sd: f64| sd * key_normal(k, c as u64);
        let part = |v: f64, k: u64, sd: f64| clamp(v + own(k, sd), 1.0, 20.0);
        Caller {
            skill: scheme * fit,
            adaptation: answers.unwrap_or_else(|| at(Attr::Adjustments)),
            aggressiveness: ambition,
            reading: part(scheme, 0x5EAD, 2.0) * fit,
            situational: part(sideline, 0x517A, 2.0),
            creativity: part(scheme, 0xC4EA, 3.0) * fit,
            nerve: clamp(0.04 * (ambition - 10.0) + own(0x4E4E, 0.4), -1.0, 1.0),
        }
    }

    /// What your Scheme and Discipline make of your dressed team, how many of
    /// the opponent's plays your staff knows and when it has the answers; any
    /// other team stays as it is.
    /// Discipline: how many flags it draws. Scheme: how many of the 22
    /// starters fit what you run. The level's usual coach leaves a team as
    /// it is; each point past him makes one more starter fit, the best fits
    /// first, and each point short costs one.
    pub(crate) fn coached(&self, w: &World, team: &mut GameTeam, inst: &Installed) {
        let Some(you) = self.yours(w) else { return };
        // Yours, and what the level's usual staff brings.
        let brings = |a: Attr, part: f64| {
            let usual = usual::head(self.tier, a);
            [usual + self.over(w, you, a, &[self.oc, self.dc], part), usual]
        };
        team.staff.knows = brings(Attr::Preparation, sizes::STAFF_PREPARES);
        team.staff.answers = brings(Attr::Adjustments, sizes::STAFF_ADJUSTS).map(sizes::answers_at);
        team.staff.flags = sizes::flags(you.discipline, usual::head(self.tier, Attr::Discipline));
        let (had, have) = (
            sizes::starters_that_fit(usual::head(self.tier, Attr::Scheme)).round() as usize,
            sizes::starters_that_fit(you.scheme).round() as usize,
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
