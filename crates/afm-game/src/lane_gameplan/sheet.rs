//! The call sheet (G7-G13, board 22): what your coordinators drafted on
//! plan day for the next game, box by box and hash by hash, with their
//! reasons, the opening script and what each play tests, the
//! quarterback's favourites, the tendency breakers and the plays repped
//! badly. You approve it part by part, edit a line, or send it back with a
//! note; the bad-weather version sits beside it.

use afm_engine::game::GameTeam;
use afm_engine::game::option::{self, Order};
use afm_engine::game::playbook::{Backfield, Coverage, PASS_CONCEPTS, Pressure, RUN_CONCEPTS};
use afm_engine::game::roster::Depth;
use afm_engine::game::sheet;
use afm_engine::player::Level;
use afm_engine::training::seat::{SheetKind, SheetPlay};
use afm_engine::world::World;
use afm_engine::world::plans::{self, BREAKER, CUT, Entry, FAV, NOTES, PARTS, Play, WET, YOURS};
use afm_engine::world::side_plan::WORK;
use serde_json::{Value, json};

use super::{SIDES, coach_link, lvl, may, may_json, seat, side_arg, team_link};
use crate::Reply;
use crate::lane_training::{backfield_of, personnel_of, set_of};
use crate::looks;
use crate::views::date_text;

pub(crate) const PRESSURES: [Pressure; 6] =
    [Pressure::Four, Pressure::LbBlitz, Pressure::DbBlitz, Pressure::DoubleA, Pressure::Simulated, Pressure::FireZone];

/// The boxes on the grid, in the board's order, and their names.
const GRID: [(u8, &str); 12] = [
    (sheet::FIRST, "1st & 10"),
    (sheet::SECOND_LONG, "2nd & 7+"),
    (sheet::SECOND_MEDIUM, "2nd & 4-6"),
    (sheet::SECOND_SHORT, "2nd & 1-3"),
    (sheet::THIRD_LONG, "3rd & 7+"),
    (sheet::THIRD_MEDIUM, "3rd & 4-6"),
    (sheet::THIRD_SHORT, "3rd & 1-3"),
    (sheet::RED_ZONE, "Red zone"),
    (sheet::GOAL_LINE, "Goal line"),
    (sheet::BACKED_UP, "Backed up"),
    (sheet::FOUR_MINUTE, "Four-minute"),
    (sheet::TWO_MINUTE, "Two-minute"),
];

fn back_words(b: Backfield) -> &'static str {
    match b {
        Backfield::Shotgun => "gun",
        Backfield::Pistol => "pistol",
        Backfield::UnderCenter => "under center",
    }
}

/// Your offense as it dresses, for the sheet's reading orders.
struct Side {
    team: GameTeam,
    depth: Depth,
    level: Level,
}

fn play_json(w: &World, i: usize, e: &Entry, side: Option<&Side>) -> Value {
    let (_, hash) = sheet::split(e.k);
    let (name, look, kind) = match e.play {
        Play::Off(p) => {
            let what = match p.play {
                SheetKind::Run(r) => r.name().to_string(),
                SheetKind::Pass(k) => {
                    PASS_CONCEPTS.get(k as usize).map_or("a pass".to_string(), |c| c.name.to_string())
                }
                SheetKind::Design(k) => {
                    w.training.designs.get(k as usize).map_or("your design".to_string(), |d| d.design.name.clone())
                }
            };
            let kind = match p.play {
                SheetKind::Run(_) => "run",
                SheetKind::Pass(_) => "pass",
                SheetKind::Design(_) => "design",
            };
            (what, format!("{} {} {}", p.personnel.name(), back_words(p.backfield), p.set.name()), kind)
        }
        Play::Def(c, p) => (c.name().to_string(), p.name().to_string(), "def"),
    };
    // An option: what you can order, and what you have.
    let (order, orders) = match e.play {
        Play::Off(SheetPlay { play: SheetKind::Run(r), order, .. }) => {
            (order.map(|o| o.name()), option::orders(r).iter().map(|o| o.name()).collect::<Vec<_>>())
        }
        _ => (None, Vec::new()),
    };
    // Who the passer looks at, in order (D06).
    let first = match (e.play, side) {
        (Play::Off(p), Some(s)) => looks::sheet_order(&s.team, &s.depth, s.level, &p, &|id| looks::name_in(w, id)),
        _ => Value::Null,
    };
    json!({
        "first": first,
        "order": order, "orders": orders,
        "i": i, "name": name, "look": look, "kind": kind, "hash": hash,
        "fav": e.marks & FAV != 0, "breaker": e.marks & BREAKER != 0, "cut": e.marks & CUT != 0,
        "yours": e.marks & YOURS != 0, "wet": e.marks & WET != 0,
        "why": e.why, "tests": e.tests,
    })
}

pub(super) fn view(w: &mut World, a: &Value) -> Reply {
    let side = side_arg(w, a);
    let wet = a.get("wet").and_then(Value::as_bool).unwrap_or(false);
    let s = seat(w)?;
    let level = s.level;
    let qb = plans::starting_qb(&s.team, level);
    // How closely your callers hold to the card, by the head coach's word on
    // it (yours when you are the head coach).
    let stick = s.team.staff.guide.stick.to.unwrap_or(0.85);
    let on_field = plans::level_of(level);
    let ours = (side == 0).then(|| Side { depth: looks::depth_of(&s.team, on_field), team: s.team, level: on_field });
    if !plans::ensure_draft(w) {
        return Ok(json!({
            "has": false, "level": lvl(level), "head": w.seat_head(), "may": may_json(w),
            "why": "No game ahead on your schedule: the sheet is drafted on plan day, the week of each game.",
        }));
    }
    if wet {
        // The wet sheet opened: its lever on Home goes (J23).
        crate::lane_core::levers::opened(w, crate::lane_core::levers::WET_SHEET);
    }
    let w: &World = w;
    let d = w.plans.draft.as_ref().ok_or("No draft.")?;
    let list = if side == 0 { &d.off } else { &d.def };
    let shown: Vec<(usize, &Entry)> = list.iter().enumerate().filter(|(_, e)| (e.marks & WET != 0) == wet).collect();
    // Each line says whether it is on the other version too (lane J20).
    let in_box = |k: u8| -> Vec<Value> {
        shown
            .iter()
            .filter(|(_, e)| sheet::split(e.k).0 == k)
            .map(|(i, e)| {
                let mut v = play_json(w, *i, e, ours.as_ref());
                v["twin"] = json!(plans::twin(list, *i).is_some());
                v
            })
            .collect()
    };
    // A coordinator's own side: his position coaches draft it and he marks it
    // ready; a head coach approves what his coordinators send him.
    let own = !w.seat_head() && w.plan_sides()[side];
    let (done, wait) = if own { ("Ready", "To check") } else { ("Approved", "Waiting") };
    let parts: Vec<Value> = PARTS
        .iter()
        .enumerate()
        .map(|(pi, name)| {
            let n = list.iter().filter(|e| e.marks & WET == 0 && plans::part_of(e.k) == pi).count();
            let st = d.status[side][pi];
            let ed = d.edits[side][pi];
            let state = match (st, ed) {
                (_, _) if n == 0 => "Nothing in it".to_string(),
                (1, _) => done.to_string(),
                (2, e) if e > 0 => format!("You edited {e}"),
                (2, _) => "Redrafted".to_string(),
                _ => wait.to_string(),
            };
            let name = if side == 1 && pi == 5 { "Pressure package and two-point" } else { name };
            json!({ "i": pi, "name": name, "n": n, "state": state, "approved": st == 1 || n == 0, "edited": st == 2 && ed > 0 })
        })
        .collect();
    let grid: Vec<Value> = GRID
        .iter()
        .map(|&(k, name)| {
            let split = side == 0 && ((1..=6).contains(&k) || k == sheet::SECOND_MEDIUM);
            json!({ "k": k, "name": name, "split": split, "plays": in_box(k) })
        })
        .collect();
    let extras = vec![
        json!({ "k": sheet::SHOTS, "name": if side == 0 { "Shot plays" } else { "Pressure package" }, "plays": in_box(sheet::SHOTS) }),
        json!({ "k": sheet::TWO_POINT, "name": if side == 0 { "Two-point" } else { "Two-point defense" }, "plays": in_box(sheet::TWO_POINT) }),
    ];
    let by = d.by[side].map(|c| if w.coaches[c].is_yours() { "you".to_string() } else { coach_link(w, c) });
    let all_ok = parts.iter().all(|p| p["approved"].as_bool() == Some(true));
    let wet_n = list.iter().filter(|e| e.marks & WET != 0).count();
    let favs: Vec<Value> = plans::favourites(w, qb)
        .into_iter()
        .map(|(c, n, epa)| json!({ "name": PASS_CONCEPTS[c].name, "n": n, "epa": (epa / n as f64 * 100.0).round() / 100.0 }))
        .collect();
    let add = if side == 0 {
        let groups = crate::lane_gameday::groups(lvl(level) == "nfl");
        json!({
            "runs": RUN_CONCEPTS.iter().enumerate().map(|(i, r)| json!({ "i": i, "name": r.name() })).collect::<Vec<_>>(),
            "passes": PASS_CONCEPTS.iter().enumerate().map(|(i, c)| json!({ "i": i, "name": c.name })).collect::<Vec<_>>(),
            "personnels": groups,
            "options": crate::lane_gameday::option_plays(&groups),
            "backfields": ["shotgun", "under center", "pistol"],
            "sets": ["doubles", "trips", "bunch", "stack", "empty", "wing"],
        })
    } else {
        json!({
            "coverages": Coverage::ALL.iter().enumerate().map(|(i, c)| json!({ "i": i, "name": c.name() })).collect::<Vec<_>>(),
            "pressures": PRESSURES.iter().enumerate().map(|(i, p)| json!({ "i": i, "name": p.name() })).collect::<Vec<_>>(),
        })
    };
    Ok(json!({
        "has": true, "level": lvl(level), "head": w.seat_head(), "may": may_json(w),
        "side": SIDES[side], "wet": wet, "wet_n": wet_n, "plan": super::side::view(w),
        "game": date_text(d.game), "opp": team_link(w, level, d.opp), "opp_name": plans::team_name(w, level, d.opp),
        "drafted": date_text(d.drafted), "round": d.round, "by": by,
        "early": d.early_look(level), "plan_day": date_text(plans::plan_day(level, d.game)),
        "parts": parts, "all_approved": all_ok,
        "script": { "k": sheet::SCRIPT, "name": "Opening script", "plays": in_box(sheet::SCRIPT) },
        "extras": extras, "grid": grid,
        "notes": NOTES.iter().enumerate().filter(|(i, _)| if side == 0 { *i <= 4 } else { *i == 3 || *i >= 4 }).map(|(i, t)| json!({ "i": i, "text": t, "on": d.notes[side].contains(&(i as u8)) })).collect::<Vec<_>>(),
        "favourites": favs,
        "add": add,
        "stick": super::pct(stick),
    }))
}

/// The First look menu of one line of your sheet: who can be named and what
/// it does (`looks::sheet_menu`).
pub(super) fn look_menu(w: &World, a: &Value) -> Reply {
    let i = a.get("i").and_then(Value::as_u64).ok_or("Missing play.")? as usize;
    let s = seat(w)?;
    let d = w.plans.draft.as_ref().ok_or("No draft.")?;
    let Some(Entry { play: Play::Off(p), .. }) = d.off.get(i) else { return Ok(Value::Null) };
    let level = plans::level_of(s.level);
    let depth = looks::depth_of(&s.team, level);
    let corners = crate::lane_gameday::corners_of(w, s.level, d.opp);
    Ok(looks::sheet_menu(&s.team, &depth, level, p, &corners, &|id| looks::name_in(w, id)))
}

pub(super) fn review(w: &mut World, a: &Value) -> Result<(), String> {
    let side = side_arg(w, a);
    may(w, side)?;
    let part = a.get("part").and_then(Value::as_u64).map(|x| (x as usize).min(PARTS.len() - 1));
    let approve = a.get("approve").and_then(Value::as_bool).unwrap_or(true);
    // One of a coordinator's mornings: the parts it covers, marked ready.
    if let Some(day) = a.get("day").and_then(Value::as_u64) {
        let (_, parts) = WORK.get(day as usize).ok_or("No such day.")?;
        return parts.iter().try_for_each(|&p| plans::review(w, side, Some(p), true, Vec::new()));
    }
    let notes: Vec<u8> = a
        .get("notes")
        .and_then(Value::as_array)
        .map(|v| v.iter().filter_map(|x| x.as_u64()).filter(|&x| (x as usize) < NOTES.len()).map(|x| x as u8).collect())
        .unwrap_or_default();
    if !approve && notes.is_empty() && part.is_none() {
        let who = if w.seat_head() { "coordinator" } else { "position coaches" };
        return Err(format!("Pick a note for your {who} first."));
    }
    plans::review(w, side, part, approve, notes)
}

pub(super) fn edit(w: &mut World, a: &Value) -> Result<(), String> {
    let side = side_arg(w, a);
    may(w, side)?;
    let i = a.get("i").and_then(Value::as_u64).ok_or("Missing play.")? as usize;
    let act = a.get("act").and_then(Value::as_str).ok_or("Missing act.")?;
    let add = match a.get("play") {
        Some(p) if act == "add" => Some(if side == 0 {
            let s = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let k = p.get("k").and_then(Value::as_u64).ok_or("Pick a play.")? as usize;
            let play = match s("kind").as_str() {
                "run" => SheetKind::Run(*RUN_CONCEPTS.get(k).ok_or("No such run.")?),
                _ => {
                    if k >= PASS_CONCEPTS.len() {
                        return Err("No such pass.".into());
                    }
                    SheetKind::Pass(k as u16)
                }
            };
            let personnel = personnel_of(&s("personnel"));
            crate::lane_training::runs_from(play, personnel)?;
            Play::Off(SheetPlay {
                personnel,
                backfield: backfield_of(&s("backfield")),
                set: set_of(&s("set")),
                play,
                hash: p.get("hash").and_then(Value::as_u64).unwrap_or(0).min(2) as u8,
                order: crate::lane_training::order_of(play, &s("order"))?,
                look: None,
            })
        } else {
            let c = p.get("coverage").and_then(Value::as_u64).ok_or("Pick a coverage.")? as usize;
            let r = p.get("pressure").and_then(Value::as_u64).unwrap_or(0) as usize;
            Play::Def(*Coverage::ALL.get(c).ok_or("No such coverage.")?, *PRESSURES.get(r).ok_or("No such pressure.")?)
        }),
        _ => None,
    };
    // A change holds on the dry and the wet version unless you keep it to
    // the one on screen (lane J20).
    let both = !a.get("only").and_then(Value::as_bool).unwrap_or(false);
    if act == "order" {
        if side != 0 {
            return Err("Only an option takes an order.".into());
        }
        let o = a.get("order").and_then(Value::as_str).unwrap_or("");
        return plans::set_order(w, i, Order::of(o), both);
    }
    if act == "look" {
        if side != 0 {
            return Err("Only a pass takes a first look.".into());
        }
        let l = looks::parse(a.get("look").and_then(Value::as_str).unwrap_or(""))?;
        return plans::set_look(w, i, l, both);
    }
    plans::edit(w, side, i, act, add, both)
}
