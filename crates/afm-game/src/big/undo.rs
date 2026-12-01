//! Undo on the toast for your own lists (big actions, lane A1): taking a
//! player off your list, a recruit off your board or a transfer off your
//! portal list, and moving a man on your recruiting board or your draft
//! board. Nothing happened in the world, so the last such change can be
//! taken back from its toast. A move in the world gets no undo: it asks
//! first instead (`big::TABLE`).
//!
//! Only the latest change keeps its undo, and only the row it touched is
//! put back where it was, so nothing done since is lost.

use afm_engine::world::World;
use afm_engine::world::desk::Listed;
use afm_engine::world::front_office::college::{PortalTarget, Target};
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
    /// A man moved on your draft board: his place in your order (None when
    /// you had no order of your own yet) and his tier.
    DraftPlace { id: u32, order: Option<Vec<u32>>, tier: Option<u8> },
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
            let order = (!b.order.is_empty()).then(|| b.order.clone());
            Some(Stash::DraftPlace { id, order, tier: b.tiers.iter().find(|x| x.0 == id).map(|x| x.1) })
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
    }
}

/// The words on the toast's undo.
fn words(s: &Stash) -> &'static str {
    match s {
        Stash::Listed { .. } => "Taken off your list.",
        Stash::Board(_) => "Taken off your board.",
        Stash::Portal(..) => "Taken off your portal list.",
        Stash::BoardPlace { .. } | Stash::DraftPlace { .. } => "Moved on your board.",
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
        Stash::DraftPlace { id, order, tier } => {
            let b = &mut w.scouting.board;
            match order {
                // His own place back in your order, and nobody else's.
                Some(old) => {
                    if let Some(at) = old.iter().position(|&x| x == id) {
                        b.order.retain(|&x| x != id);
                        let at = at.min(b.order.len());
                        b.order.insert(at, id);
                    }
                }
                None => b.order.clear(),
            }
            b.tiers.retain(|x| x.0 != id);
            if let Some(t) = tier {
                b.tiers.push((id, t));
            }
            Ok(json!({ "text": "Moved back." }))
        }
    }
}
