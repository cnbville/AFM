//! When a staff proposal makes sense (Cain 2026-12-26, a trainer who wanted
//! to rest a hurt starter after the season: "a dumb suggestion from a coach
//! when the season is over, so it shows me poor situational awareness").
//!
//! A proposal is about a game. The staff looks at the schedule and at the
//! man before it speaks, at every level, and drops the idea once the game
//! is played, the season is over or the man is hurt or gone:
//!
//! - **Resting a starter** (`rest_game`): only in a real game week, with
//!   enough of the season left for the week off to buy something. Never in
//!   a bye week (he rests anyway), the last month, the playoffs or the
//!   offseason. The trainer names a true reason (`Why`).
//! - **Starting a young player** (`start_game`): with a game ahead to start
//!   him in: a game week, a bye, fall camp, the wait for a bowl.
//!
//! Who starts is today's depth chart, never last season's role. Every size
//! here is Claude's, proposed, not confirmed.

use super::cast::{self, Cast, CastRef};
use super::claims::rooms;
use super::scene::{self, Kind, Scene};
use super::{Team, facts};
use crate::calendar::Date;
use crate::positions::Position;
use crate::same::Same;
use crate::world::World;
use crate::world::availability::can_play;
use crate::world::coach::Group;
use crate::world::plans::{self, Next};

/// A game week: the next game is within this many days.
pub const GAME_WEEK: i32 = 7;
/// A game closer than this is already planned: nobody asks to rest a man
/// on the day of the game or the day before.
pub const TOO_LATE: i32 = 2;
/// The trainer trades a week for "a month later", so the season has to run
/// this many days past the game he'd miss.
pub const MONTH_LEFT: i32 = 28;
/// How far ahead a game may be for a coach to argue who starts it: a bye
/// week, fall camp, the weeks before a bowl.
pub const START_AHEAD: i32 = 30;
/// Games into the season before the wear adds up.
pub const WORN_GAMES: usize = 4;
/// The age from which a starter wears.
pub const WORN_AGE: u32 = 27;
/// How many times as likely as a sound part his healing one is to go
/// again before the trainer speaks up (`sim::Weak::rr`).
pub const HEALING: f32 = 2.5;
/// The staff doesn't bring the same idea twice in a season.
pub const SAME_SEASON: i32 = 200;

/// Why the trainer wants him rested, all of it true today.
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    /// The trainers wrote up a jump in his load.
    Load,
    /// He is back from this injury and the part isn't sound yet.
    Healing(&'static str),
    /// An older starter with a season's wear.
    Wear,
}

/// The men your team starts today at each position, off the depth chart it
/// would take into a game.
pub fn starters(w: &World) -> Vec<(Position, Vec<u32>)> {
    let depth = w.seat_game_depth().unwrap_or_default();
    depth
        .into_iter()
        .map(|(pos, mut ids)| {
            ids.truncate(super::parts::catalogue::your_places(w, pos).starters);
            (pos, ids)
        })
        .collect()
}

/// The game a starter could sit out for his own good: the next one, in its
/// own week, with at least a month of season behind it.
pub fn rest_game(w: &World) -> Option<Next> {
    let games = plans::upcoming(w);
    let (next, last) = (*games.first()?, games.last()?);
    let away = w.today.days_to(next.date);
    ((TOO_LATE..=GAME_WEEK).contains(&away) && next.date.days_to(last.date) >= MONTH_LEFT).then_some(next)
}

/// The game a coach could want another starter for.
pub fn start_game(w: &World) -> Option<Next> {
    plans::next_game(w).filter(|n| w.today.days_to(n.date) <= START_AHEAD)
}

/// Why a man should sit this week, the most pressing first; None when
/// nothing about him says so.
pub fn why_rest(w: &World, i: usize) -> Option<Why> {
    let p = &w.people[i];
    let id = p.player.id;
    if rooms::load_note(w, id) {
        return Some(Why::Load);
    }
    if let Some(weak) = w.training.weak(id, w.today).filter(|x| x.rr >= HEALING) {
        return Some(Why::Healing(weak.kind.name()));
    }
    let played = Team::seat(w).map_or(0, |t| facts::team_games(w, t).iter().filter(|g| g.0 < w.today).count());
    (p.player.age >= WORN_AGE && played >= WORN_GAMES).then_some(Why::Wear)
}

/// Whether your staff brought you this very idea this season.
fn asked(w: &World, c: i64, b: u64) -> bool {
    w.folk
        .scenes
        .iter()
        .any(|s| s.kind == Kind::Proposal && s.c == c && s.b == b && s.date.days_to(w.today) < SAME_SEASON)
}

/// The starter your trainer wants to rest this week, with the game he'd
/// miss: a jump in his load or a part still healing first, then, some
/// weeks, an older man's wear.
pub fn to_rest(w: &World, roster: &[usize]) -> Option<(usize, Next)> {
    let game = rest_game(w)?;
    let first: Vec<u32> = starters(w).into_iter().flat_map(|x| x.1).collect();
    let mut men: Vec<(u8, usize)> = roster
        .iter()
        .copied()
        .filter(|&i| {
            let p = &w.people[i].player;
            Group::of(p.position) != Group::Specialists
                && first.contains(&p.id)
                && can_play(w, i)
                && !asked(w, 2, p.id as u64)
        })
        .filter_map(|i| {
            let rank = match why_rest(w, i)? {
                Why::Load => 0,
                Why::Healing(_) => 1,
                Why::Wear if super::roll(w, 0x962 ^ w.today.0 as u64, i as u64) < 0.05 => 2,
                Why::Wear => return None,
            };
            Some((rank, i))
        })
        .collect();
    men.sort_unstable();
    men.first().map(|x| (x.1, game))
}

/// The young man a position coach could argue for in his room and the
/// starter he would replace: today's weakest starter at the young man's
/// own spot, both able to play.
pub fn to_start(w: &World, first: &[(Position, Vec<u32>)], room: &[usize]) -> Option<(usize, usize)> {
    let starts = |i: usize| first.iter().any(|x| x.1.contains(&w.people[i].player.id));
    let best = |i: &usize, j: &usize| {
        let (a, b) = (&w.people[*i].player, &w.people[*j].player);
        b.overall().same_cmp(&a.overall()).then(a.id.cmp(&b.id))
    };
    let mut young: Vec<usize> =
        room.iter().copied().filter(|&i| w.people[i].player.age <= 22 && !starts(i) && can_play(w, i)).collect();
    young.sort_by(best);
    young.into_iter().find_map(|y| {
        let pos = w.people[y].player.position;
        let ids = &first.iter().find(|x| x.0 == pos)?.1;
        let mut vets: Vec<usize> = room
            .iter()
            .copied()
            .filter(|&i| {
                let p = &w.people[i].player;
                ids.contains(&p.id) && p.age >= w.people[y].player.age && can_play(w, i)
            })
            .collect();
        vets.sort_by(best);
        let vet = *vets.last()?;
        (!asked(w, 1, pair(w, y, vet))).then_some((y, vet))
    })
}

/// The two men of a start proposal as the scene keeps them (`Scene::b`).
pub fn pair(w: &World, young: usize, vet: usize) -> u64 {
    (w.people[young].player.id as u64) << 32 | w.people[vet].player.id as u64
}

/// The head trainer, who brings the rest proposal himself.
pub fn trainer(w: &World, s: &Scene) -> Option<Cast> {
    let team = s.team.or(Team::seat(w))?;
    Some(cast::get(w, CastRef::new(team, cast::Role::Trainer, 0)))
}

/// Keeps the game a proposal is about on its scene.
pub fn about(s: &mut Scene, game: Next) {
    s.f[0] = game.date.0 as f32;
}

/// The day of the game a proposal is about; None on one from a save before
/// it was kept.
pub fn game_day(s: &Scene) -> Option<Date> {
    (s.f[0] > 0.0).then_some(Date(s.f[0] as i32))
}

/// Why a proposal is no longer worth an answer, in words; None while it
/// is. `kept` reads only the game it was brought for (a talk you open);
/// without it one from an older save is read against the schedule too.
pub fn over(w: &World, s: &Scene, kept: bool) -> Option<String> {
    const PAST: &str = "The game it was about is past. Nothing is left to decide.";
    let men: &[u32] = match s.c {
        1 | 5 => &[(s.b >> 32) as u32, (s.b & 0xFFFF_FFFF) as u32],
        2 => &[s.b as u32],
        _ => &[],
    };
    for &id in men {
        let i = super::person(w, id);
        let mine = |i: usize| Team::seat(w).is_none_or(|t| t.roster(w).contains(&i));
        match i {
            None => return Some("He's no longer here. Nothing is left to decide.".into()),
            Some(i) if !kept && !mine(i) => {
                return Some(format!("{} is no longer on your team. Nothing is left to decide.", w.people[i].name));
            }
            Some(i) if !can_play(w, i) => {
                return Some(format!("{} can't play now. Nothing is left to decide.", w.people[i].name));
            }
            _ => {}
        }
    }
    let gone = match (s.c, game_day(s)) {
        (4, _) => crate::world::rest::advice(w).is_none(),
        (5, _) => plans::next_game(w).is_none(),
        (_, Some(d)) => w.today > d || w.today == d && plans::next_game(w).is_none_or(|n| n.date != d),
        (1, None) if !kept => start_game(w).is_none(),
        (2, None) if !kept => rest_game(w).is_none(),
        _ => false,
    };
    gone.then(|| PAST.into())
}

/// Each morning: the proposals you never answered whose moment has passed
/// come off your list, at no cost to anyone.
pub fn lapse(w: &mut World) {
    let past: Vec<(u32, String)> = w
        .folk
        .scenes
        .iter()
        .filter(|s| s.kind == Kind::Proposal && !s.done)
        .filter_map(|s| Some((s.id, over(w, s, false)?)))
        .collect();
    if past.is_empty() {
        return;
    }
    for (id, why) in past {
        scene::leave(w, id, |_, s| s.outcome.insert(0, why));
    }
    super::persona::office::prune(w);
}
