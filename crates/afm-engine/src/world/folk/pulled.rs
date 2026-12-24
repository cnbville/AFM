//! What a change of the lineup during a game leaves behind (game day topic
//! 8, `game::pull`): a man who was benched goes home with it, by his ego and
//! by how much he had earned it, and trusts the head coach a little less
//! when he hadn't; the man who came in goes home happier; and a benching
//! nobody could see the reason for costs you a little with the men at his
//! position. A breather and a look for a young player cost nobody anything.
//! Both teams, every level, your staff's changes like anyone's.

use super::talks::{self, Reason};
use crate::game::GameStats;
use crate::game::pull::{Note, Span};
use crate::player::Trait;
use crate::world::World;
use crate::world::stories::{TeamKey, seat_team};

/// Below this much earned (`Today::earned`) the room sees no reason for it.
const UNEARNED: f32 = 0.3;

/// The mood it leaves and the trust it costs him: `ego` 1-20. The mood is a
/// lost job's (`storylines::effects`), a third of it for one series and half
/// for a man who got back in. Sizes proposed, not confirmed.
pub(crate) fn sting(n: &Note, ego: f64) -> (f32, f32) {
    if !n.why.benching() {
        return (0.0, 0.0);
    }
    let long = match (n.span, n.back) {
        (Span::Series, _) => 0.35,
        (Span::Game, Some(_)) => 0.5,
        (Span::Game, None) => 1.0,
    };
    let unearned = 1.0 - n.earned.clamp(0.0, 1.0);
    let mood = (0.05 + 0.01 * (ego - 10.0).max(0.0) as f32) * (0.5 + unearned) * long;
    (-mood, -0.05 * unearned * long)
}

/// After a game: every change's mark on the men it touched.
pub(crate) fn after_game(w: &mut World, teams: [TeamKey; 2], stats: &GameStats) {
    let yours = seat_team(w);
    let feel = |w: &mut World, id: u32, team: TeamKey, why: Reason, mood: f32, trust: f32| {
        let Some(i) = super::person(w, id) else { return };
        w.people[i].trust = (w.people[i].trust + trust).clamp(0.0, 1.0);
        if yours == Some(team) {
            talks::mood_event(w, id, why, mood);
        } else {
            w.people[i].mood = (w.people[i].mood + mood).clamp(-1.0, 1.0);
        }
    };
    for n in &stats.subs {
        let k = n.team as usize;
        if !n.why.benching() {
            continue;
        }
        let Some(i) = super::person(w, n.out) else { continue };
        let pos = w.people[i].player.position;
        let (mood, trust) = sting(n, w.people[i].player.personality.traits.get(Trait::Ego));
        feel(w, n.out, teams[k], Reason::Benched, mood, trust);
        if n.span == Span::Game
            && let Some(inn) = n.inn
        {
            feel(w, inn, teams[k], Reason::CameIn, 0.03, 0.01);
        }
        // Your call, and the room saw no reason for it.
        if n.yours && n.span == Span::Game && n.back.is_none() && n.earned < UNEARNED {
            for &id in stats.players[k].keys().filter(|&&id| id != n.out && Some(id) != n.inn) {
                if let Some(j) = super::person(w, id).filter(|&j| w.people[j].player.position == pos) {
                    w.people[j].trust = (w.people[j].trust - 0.02).max(0.0);
                }
            }
        }
    }
}
