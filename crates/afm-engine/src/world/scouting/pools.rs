//! Your own scouting pools (`docs/design/nfl-ground.md`, lane NF2): lists of
//! men you name and order yourself ("Early-down ends", "Small schools",
//! "If our corner walks"), beside your staff's draft board and never on it.
//!
//! Anyone in football can go in, from any screen, ranked or not, seen or
//! not: with no report on him yet he is ungraded, and that is a fair
//! answer. A man can sit in several pools. His file, your notes and your
//! word on him are kept by his id, not by the pool, so they follow him.
//!
//! A pool never makes a pick. Nothing here touches the draft board, a
//! grade or a look, and nothing on draft night reads it.
//!
//! A man who goes back to school stays in his pools for his next draft. One
//! who turns pro is gone: he stays on the pool's list of men who left, with
//! where he went, until the draft after his or until you clear him. The
//! pools are your own notebook, so they come with you to another club; what
//! you said about the old club's jobs stays there (`jobs`).

use super::readers;
use crate::calendar::Date;
use crate::world::eligibility::AwayKind;
use crate::world::folk::Team;
use crate::world::{Stage, World, needs};

/// How long a pool's name can be.
pub const NAME: usize = 60;

/// The pool a man goes into before you have made one.
const FIRST: &str = "My pool";

/// Your pools, in your order.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Pools {
    #[serde(default)]
    pub list: Vec<Pool>,
    /// The last number a pool got.
    #[serde(default)]
    last: u32,
}

/// One pool: its men in your order, best first.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pool {
    pub id: u32,
    pub name: String,
    pub made: Date,
    #[serde(default)]
    pub men: Vec<Member>,
}

/// A man in a pool.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Member {
    pub id: u32,
    /// The day he went in.
    pub since: Date,
    /// Your staff's read of him that day (low, high); 0 when it had none.
    #[serde(default)]
    pub read: (u8, u8),
    /// He was a pro already when he went in: a veteran you would sign.
    #[serde(default)]
    pub pro: bool,
    /// The draft's end that found him gone (`turn`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<Date>,
}

impl Pool {
    pub fn holds(&self, man: u32) -> bool {
        self.men.iter().any(|m| m.id == man)
    }

    /// Puts a man back where he stood on the list (the screens' undo).
    pub fn put_back(&mut self, at: usize, m: Member) {
        self.men.retain(|x| x.id != m.id);
        self.men.insert(at.min(self.men.len()), m);
    }
}

impl Pools {
    pub fn get(&self, pool: u32) -> Option<&Pool> {
        self.list.iter().find(|p| p.id == pool)
    }

    /// The pools a man sits in, in your order.
    pub fn with(&self, man: u32) -> impl Iterator<Item = &Pool> {
        self.list.iter().filter(move |p| p.holds(man))
    }

    /// Whether he is in one of your pools.
    pub fn has(&self, man: u32) -> bool {
        self.with(man).next().is_some()
    }

    /// Puts a pool you took away back at its old place (the screens' undo).
    pub fn put_back(&mut self, at: usize, pool: Pool) {
        if self.get(pool.id).is_none() {
            self.list.insert(at.min(self.list.len()), pool);
        }
    }
}

/// The club your pools are for: only an NFL club scouts a draft.
pub fn club(w: &World) -> Result<usize, String> {
    match Team::seat(w) {
        Some(Team::Nfl(t)) if t < w.clubs.len() => Ok(t),
        _ => Err("Only an NFL club keeps scouting pools.".into()),
    }
}

/// Whether a man in a pool is gone: out of football, or past his draft
/// since he went in. A veteran you put in as one stays while he plays.
pub fn gone(w: &World, m: &Member) -> bool {
    let Some(p) = w.person_at(m.id).map(|i| &w.people[i]) else { return true };
    match p.stage {
        Stage::Done => true,
        Stage::Pro => !m.pro,
        // An academy graduate whose draft has been and who serves first.
        Stage::Away => p.roads.away.is_some_and(|a| a.kind == AwayKind::Service),
        _ => false,
    }
}

fn pool_mut(w: &mut World, pool: u32) -> Result<&mut Pool, String> {
    club(w)?;
    w.scouting.pools.list.iter_mut().find(|p| p.id == pool).ok_or_else(|| "That pool isn't there any more.".into())
}

/// A name as a pool can have it: one line, not empty, no longer than
/// `NAME`, and no other pool's.
fn named(w: &World, name: &str, but: Option<u32>) -> Result<String, String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err("Give the pool a name.".into());
    }
    if name.chars().count() > NAME {
        return Err(format!("Keep the name to {NAME} letters."));
    }
    let same = |p: &&Pool| Some(p.id) != but && p.name.to_lowercase() == name.to_lowercase();
    match w.scouting.pools.list.iter().find(same) {
        Some(p) => Err(format!("You already have a pool called {}.", p.name)),
        None => Ok(name),
    }
}

/// A new pool, empty or with the men still in play in another. Its number.
pub fn make(w: &mut World, name: &str, from: Option<u32>) -> Result<u32, String> {
    club(w)?;
    let name = named(w, name, None)?;
    let men = match from {
        Some(k) => {
            let old = w.scouting.pools.get(k).ok_or("That pool isn't there any more.")?;
            old.men.iter().filter(|m| !gone(w, m)).copied().collect()
        }
        None => Vec::new(),
    };
    let made = w.today;
    let p = &mut w.scouting.pools;
    p.last += 1;
    p.list.push(Pool { id: p.last, name, made, men });
    Ok(p.last)
}

pub fn rename(w: &mut World, pool: u32, name: &str) -> Result<(), String> {
    club(w)?;
    let name = named(w, name, Some(pool))?;
    pool_mut(w, pool)?.name = name;
    Ok(())
}

/// Takes a pool away. The men stay where they are everywhere else.
pub fn remove(w: &mut World, pool: u32) -> Result<(), String> {
    pool_mut(w, pool)?;
    w.scouting.pools.list.retain(|p| p.id != pool);
    Ok(())
}

/// Puts a pool at a place among your pools (0 the first).
pub fn arrange(w: &mut World, pool: u32, to: usize) -> Result<(), String> {
    pool_mut(w, pool)?;
    let list = &mut w.scouting.pools.list;
    let at = list.iter().position(|p| p.id == pool).unwrap();
    let p = list.remove(at);
    list.insert(to.min(list.len()), p);
    Ok(())
}

/// Puts men into a pool, at the bottom: anyone still in football. With no
/// pool named they go into your first one, made if you have none. The pool
/// and how many were new to it.
pub fn put(w: &mut World, pool: Option<u32>, men: &[u32]) -> Result<(u32, usize), String> {
    club(w)?;
    let staff = readers::seat_staff(w);
    let mut new: Vec<Member> = Vec::with_capacity(men.len());
    for &id in men {
        let Some(i) = w.person_at(id).filter(|&i| w.people[i].stage != Stage::Done) else { continue };
        if new.iter().all(|m| m.id != id) {
            let read = staff.and_then(|s| needs::staff_read(w, s, i).overall).unwrap_or((0, 0));
            new.push(Member { id, since: w.today, read, pro: w.people[i].stage == Stage::Pro, left: None });
        }
    }
    if new.is_empty() {
        return Err("He is out of football.".into());
    }
    let pool = match pool.or_else(|| w.scouting.pools.list.first().map(|p| p.id)) {
        Some(k) => k,
        None => make(w, FIRST, None)?,
    };
    let p = pool_mut(w, pool)?;
    // A prospect who has turned pro since goes in again as the veteran he
    // is now.
    new.retain(|m| !p.men.iter().any(|x| x.id == m.id && x.pro == m.pro));
    p.men.retain(|x| !new.iter().any(|m| m.id == x.id));
    p.men.extend(&new);
    Ok((pool, new.len()))
}

/// Takes a man out of a pool.
pub fn take(w: &mut World, pool: u32, man: u32) -> Result<(), String> {
    let p = pool_mut(w, pool)?;
    if !p.holds(man) {
        return Err(format!("He isn't in {}.", p.name));
    }
    p.men.retain(|m| m.id != man);
    Ok(())
}

/// Ranks a man in a pool: his place among the men still in play, 0 the
/// top. Only he moves.
pub fn place(w: &mut World, pool: u32, man: u32, to: usize) -> Result<(), String> {
    club(w)?;
    let held = w.scouting.pools.get(pool).ok_or("That pool isn't there any more.")?;
    let at = held.men.iter().position(|m| m.id == man).ok_or_else(|| format!("He isn't in {}.", held.name))?;
    let others: Vec<u32> = held.men.iter().filter(|m| m.id != man && !gone(w, m)).map(|m| m.id).collect();
    let men = &mut pool_mut(w, pool)?.men;
    let him = men.remove(at);
    let place = |id: &u32| men.iter().position(|m| m.id == *id);
    // In front of the man who holds that place, or behind the last one.
    let to = match others.get(to) {
        Some(next) => place(next),
        None => others.last().and_then(place).map(|k| k + 1),
    };
    men.insert(to.unwrap_or(0), him);
    Ok(())
}

/// Clears the men who are gone off a pool. How many went.
pub fn clear(w: &mut World, pool: u32) -> Result<usize, String> {
    club(w)?;
    let held = w.scouting.pools.get(pool).ok_or("That pool isn't there any more.")?;
    let keep: Vec<Member> = held.men.iter().filter(|m| !gone(w, m)).copied().collect();
    let p = pool_mut(w, pool)?;
    let went = p.men.len() - keep.len();
    p.men = keep;
    Ok(went)
}

/// The draft and the rush are over: the men who turned pro or left the game
/// this year stay on their pools' lists of men who are gone, the ones who
/// went a draft ago go for good. Everyone else is still in play: a man back
/// at school waits for his next draft.
pub(crate) fn turn(w: &mut World) {
    let mut pools = std::mem::take(&mut w.scouting.pools);
    let today = w.today;
    for p in pools.list.iter_mut() {
        p.men.retain_mut(|m| {
            if !gone(w, m) {
                m.left = None;
                return true;
            }
            // Off the world's list: there is no name left to show.
            let keep = m.left.is_none() && w.person_at(m.id).is_some();
            m.left = Some(today);
            keep
        });
    }
    w.scouting.pools = pools;
}
