//! Undo on the toast for your own lists (big actions, lane A1): taking a
//! player off your list, a recruit off your board or a transfer off your
//! portal list, moving a man on your recruiting board or your draft board,
//! and the same for the men in your scouting pools and a pool itself.
//! Nothing happened in the world, so the last such change can be taken back
//! from its toast. A move in the world gets no undo: it asks
//! first instead (`big::TABLE`).
//!
//! Only the latest change keeps its undo, and only the row it touched is
//! put back where it was, so nothing done since is lost.

use afm_engine::world::World;
use afm_engine::world::desk::Listed;
use afm_engine::world::front_office::college::{PortalTarget, Target};
use afm_engine::world::scouting::pools::{Member, Pool};
use serde_json::{Value, json};

/// What a change took, to put back.
#[derive(Clone, Debug)]
pub enum Stash {
    /// A player off your list: his row and its place, and whether he was
    /// on the list of players you took off before.
    Listed { at: usize, row: Listed, unlisted: bool },
    /// Recruits off your board, each with his place.
    Board(Vec<(usize, Target)>),
    /// A transfer off your portal list, with his place.
    Portal(usize, Box<PortalTarget>),
    /// A recruit moved on your board: where he was.
    BoardPlace { id: u32, at: usize },
    /// A man moved on your draft board: the places you had given
    /// (his and the men's he passed) and his tier, at the club whose board
    /// it is.
    DraftPlace { id: u32, moved: Vec<(u32, u32)>, tier: Option<u8>, club: Option<usize> },
    /// Men out of one of your scouting pools (the pool's number), each with
    /// his place on its list.
    PoolMen { pool: u32, men: Vec<(usize, Member)> },
    /// A man moved in a scouting pool: his row and where he was.
    PoolPlace { pool: u32, at: usize, man: Member },
    /// A scouting pool you took away, with its place among them.
    Pool { at: usize, pool: Pool },
}

/// Your NFL club, whose draft board you move men on.
fn club(w: &World) -> Option<usize> {
    w.seat.and_then(|s| s.nfl_team)
}

/// What a command will take, read before it runs; None for every command
/// that isn't a change to your own lists.
pub fn stash(w: &World, cmd: &str, args: &Value) -> Option<Stash> {
    let id = args.get("id").and_then(Value::as_u64).map(|v| v as u32);
    match cmd {
        "list_remove" => {
            let id = id?;
            let d = &w.career.as_ref()?.desk;
            let at = d.listed.iter().position(|l| l.id == id)?;
            Some(Stash::Listed { at, row: d.listed[at], unlisted: d.unlisted.contains(&id) })
        }
        "recruit_remove" | "recruit_remove_many" => {
            let ids: Vec<u32> = match cmd {
                "recruit_remove" => vec![id?],
                _ => args.get("ids")?.as_array()?.iter().filter_map(Value::as_u64).map(|v| v as u32).collect(),
            };
            let b = &w.front_office.college.board;
            let rows: Vec<(usize, Target)> =
                b.iter().enumerate().filter(|(_, t)| ids.contains(&t.id)).map(|(k, t)| (k, t.clone())).collect();
            (!rows.is_empty()).then_some(Stash::Board(rows))
        }
        "portal_forget" => {
            let id = id?;
            let p = &w.front_office.college.portal;
            let at = p.iter().position(|t| t.id == id && !t.settled)?;
            Some(Stash::Portal(at, Box::new(p[at].clone())))
        }
        "recruit_move" => {
            let id = id?;
            let at = w.front_office.college.board.iter().position(|t| t.id == id)?;
            Some(Stash::BoardPlace { id, at })
        }
        "board_move" => {
            let id = id?;
            let b = &w.scouting.board;
            // Last year's moves aren't this board's.
            let this = b.year == afm_engine::world::scouting::public::draft_year(w);
            let moved = if this { b.moved.clone() } else { Vec::new() };
            Some(Stash::DraftPlace { id, moved, tier: b.tier_of(id), club: club(w) })
        }
        "pool_take" | "pool_move" | "pool_clear" | "pool_remove" => {
            let k = args.get("pool").and_then(Value::as_u64)? as u32;
            let list = &w.scouting.pools.list;
            let at = list.iter().position(|p| p.id == k)?;
            let (pool, p) = (k, &list[at]);
            let him = |id: u32| p.men.iter().enumerate().find(|(_, m)| m.id == id).map(|(n, m)| (n, *m));
            Some(match cmd {
                "pool_take" => Stash::PoolMen { pool, men: vec![him(id?)?] },
                "pool_move" => {
                    let (at, man) = him(id?)?;
                    Stash::PoolPlace { pool, at, man }
                }
                "pool_clear" => {
                    use afm_engine::world::scouting::pools::gone;
                    let men = p.men.iter().enumerate().filter(|(_, m)| gone(w, m)).map(|(n, m)| (n, *m)).collect();
                    Stash::PoolMen { pool, men }
                }
                _ => Stash::Pool { at, pool: p.clone() },
            })
        }
        _ => None,
    }
}

/// Whether the command changed what it stashed: a refused or empty
/// change keeps no undo.
fn took(w: &World, s: &Stash) -> bool {
    match s {
        Stash::Listed { row, .. } => w.career.as_ref().is_some_and(|c| !c.desk.listed.iter().any(|l| l.id == row.id)),
        Stash::Board(rows) => rows.iter().any(|(_, t)| !w.front_office.college.board.iter().any(|x| x.id == t.id)),
        Stash::Portal(_, t) => !w.front_office.college.portal.iter().any(|x| x.id == t.id && !x.settled),
        Stash::BoardPlace { id, at } => w.front_office.college.board.iter().position(|t| t.id == *id) != Some(*at),
        Stash::DraftPlace { .. } => true,
        Stash::PoolMen { pool, men } => {
            w.scouting.pools.get(*pool).is_some_and(|p| men.iter().any(|(_, m)| !p.holds(m.id)))
        }
        Stash::PoolPlace { pool, at, man } => {
            w.scouting.pools.get(*pool).is_some_and(|p| p.men.get(*at).is_none_or(|m| m.id != man.id))
        }
        Stash::Pool { pool, .. } => w.scouting.pools.get(pool.id).is_none(),
    }
}

/// The words on the toast's undo.
fn words(s: &Stash) -> &'static str {
    match s {
        Stash::Listed { .. } => "Taken off your list.",
        Stash::Board(_) => "Taken off your board.",
        Stash::Portal(..) => "Taken off your portal list.",
        Stash::BoardPlace { .. } | Stash::DraftPlace { .. } => "Moved on your board.",
        Stash::PoolMen { .. } => "Taken out of the pool.",
        Stash::PoolPlace { .. } => "Moved in the pool.",
        Stash::Pool { .. } => "The pool is taken away.",
    }
}

/// After the command: the undo the toast offers, kept on the game as the
/// latest one (`token` grows with each).
pub fn keep(g: &mut crate::Game, s: Stash, reply: &mut Value) {
    let Some(w) = g.world.as_ref() else { return };
    if !took(w, &s) {
        return;
    }
    g.undo_token += 1;
    let token = g.undo_token;
    let text = words(&s);
    g.undo = Some((token, s));
    if let Some(o) = reply.as_object_mut() {
        o.insert("undo".into(), json!({ "token": token, "text": text }));
    }
}

/// `undo {token}`: puts back the latest change to your lists, if it is the
/// one the toast offered.
pub fn apply(g: &mut crate::Game, args: &Value) -> crate::Reply {
    let token = args.get("token").and_then(Value::as_u64).ok_or("Missing token.")?;
    let s = match g.undo.take() {
        Some((t, s)) if t == token => s,
        other => {
            g.undo = other;
            return Err("That can't be undone any more: something else changed your lists since.".into());
        }
    };
    let w = g.world.as_mut().ok_or("No world is loaded.")?;
    match s {
        Stash::Listed { at, row, unlisted } => {
            let c = w.career.as_mut().ok_or("No career.")?;
            if !c.desk.listed.iter().any(|l| l.id == row.id) {
                if !unlisted {
                    c.desk.unlisted.retain(|&u| u != row.id);
                }
                let at = at.min(c.desk.listed.len());
                c.desk.listed.insert(at, row);
            }
            Ok(json!({ "text": "Back on your list." }))
        }
        Stash::Board(rows) => {
            let b = &mut w.front_office.college.board;
            for (at, t) in rows {
                if !b.iter().any(|x| x.id == t.id) {
                    let at = at.min(b.len());
                    b.insert(at, t);
                }
            }
            Ok(json!({ "text": "Back on your board." }))
        }
        Stash::Portal(at, t) => {
            let p = &mut w.front_office.college.portal;
            if !p.iter().any(|x| x.id == t.id && !x.settled) {
                let at = at.min(p.len());
                p.insert(at, *t);
            }
            Ok(json!({ "text": "Back on your portal list." }))
        }
        Stash::BoardPlace { id, at } => {
            let b = &mut w.front_office.college.board;
            if let Some(k) = b.iter().position(|t| t.id == id) {
                let t = b.remove(k);
                let at = at.min(b.len());
                b.insert(at, t);
            }
            Ok(json!({ "text": format!("Back at No. {}.", at + 1) }))
        }
        Stash::DraftPlace { id, mut moved, tier, club: at } => {
            if club(w) != at {
                return Err("That board stayed with the club you left.".into());
            }
            let b = &mut w.scouting.board;
            // A man placed since keeps his place.
            moved.extend(
                b.moved.iter().filter(|x| x.0 != id && !moved.iter().any(|m| m.0 == x.0)).copied().collect::<Vec<_>>(),
            );
            b.moved = moved;
            b.tiers.retain(|x| x.0 != id);
            if let Some(t) = tier {
                b.tiers.push((id, t));
            }
            Ok(json!({ "text": "Moved back." }))
        }
        Stash::PoolMen { pool, men } => {
            let p = w.scouting.pools.list.iter_mut().find(|p| p.id == pool).ok_or("That pool isn't there any more.")?;
            // In their old order, so each lands on his old place.
            for (at, m) in men {
                if !p.holds(m.id) {
                    p.put_back(at, m);
                }
            }
            Ok(json!({ "text": format!("Back in {}.", p.name) }))
        }
        Stash::PoolPlace { pool, at, man } => {
            let p = w.scouting.pools.list.iter_mut().find(|p| p.id == pool).ok_or("That pool isn't there any more.")?;
            if p.holds(man.id) {
                p.put_back(at, man);
            }
            Ok(json!({ "text": "Moved back." }))
        }
        Stash::Pool { at, pool } => {
            let text = format!("{} is back.", pool.name);
            w.scouting.pools.put_back(at, pool);
            Ok(json!({ "text": text }))
        }
    }
}
