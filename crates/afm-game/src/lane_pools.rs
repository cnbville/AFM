//! Your own scouting pools and your club's open jobs (NFL Ground, lane NF2,
//! `docs/design/nfl-ground.md`, section 4). The rules are the engine's
//! (`scouting::pools`, `scouting::jobs`); here are the lists, their words and
//! the commands the pool screens call. A pool goes by its number (`pool`), a
//! man by his `id`, and a place counts from 1 (`to`):
//!
//! - `pools`: your pools in your order, each with its counts and its top men,
//!   and every man in any of them (`ids`, for the star on any list);
//! - `pool` `{pool}`: one pool: its men in your order, the ones who are gone
//!   with where they went, and your open jobs;
//! - `pool_for` `{id}`: which of your pools he is in, for "Add to a pool" on
//!   any screen;
//! - `pool_make` `{name, from?, ids?}` (a copy of `from`), `pool_name`
//!   `{pool, name}`, `pool_order` `{pool, to}`, `pool_remove` `{pool}`;
//! - `pool_add` `{pool?, id | ids}` (your first pool when none is named),
//!   `pool_take` `{pool, id}`, `pool_move` `{pool, id, to}`, `pool_clear`
//!   `{pool}` (the men who are gone);
//! - `pool_luxury` `{id, on}`;
//! - `team_jobs`: every job at your club, what it asks for and why;
//! - `job_set` `{key, words?, open?}`: your words for a job (empty: your
//!   staff's), and `open` true, false or null (follow the depth chart).
//!
//! Taking a man out, moving him, clearing a pool and taking one away offer
//! their undo (`big::undo`). How it works:
//! `docs/reference/how-it-works/scouting.md`, "Your own scouting pools".

use afm_engine::same::Same;
use std::collections::{HashMap, HashSet};

use afm_engine::positions::Position;
use afm_engine::world::folk::Team;
use afm_engine::world::needs::Map;
use afm_engine::world::scouting::jobs::{self, Job};
use afm_engine::world::scouting::pools::{self, Member, Pool};
use afm_engine::world::scouting::public::Window;
use afm_engine::world::scouting::{self as sc, board, public, readers};
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use crate::lane_scouting::{brief_read, row};
use crate::lane_squadboards::needs;
use crate::views::{self, TeamRef, date_text, team_brief};
use crate::{Game, Reply, reads};

/// The names a pool's line in the list shows.
const TOP: usize = 3;

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    if !matches!(
        cmd,
        "pools"
            | "pool"
            | "pool_for"
            | "pool_make"
            | "pool_name"
            | "pool_order"
            | "pool_remove"
            | "pool_add"
            | "pool_take"
            | "pool_move"
            | "pool_clear"
            | "pool_luxury"
            | "team_jobs"
            | "job_set"
    ) {
        return None;
    }
    let Some(w) = game.world.as_mut() else { return Some(Err("No world is loaded.".into())) };
    Some(match cmd {
        "pools" => list(w),
        "pool" => num(args, "pool").and_then(|k| one(w, k)),
        "pool_for" => num(args, "id").and_then(|id| of_man(w, id)),
        "team_jobs" => team_jobs(w),
        "job_set" => job_set(w, args),
        _ => act(w, cmd, args),
    })
}

/// A number the command needs, sent as a number or as text.
fn num(args: &Value, key: &str) -> Result<u32, String> {
    let v = args.get(key).and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())));
    v.map(|x| x as u32).ok_or_else(|| format!("Missing {key}."))
}

/// The men a command is about: `ids`, or one `id`.
fn men_of(args: &Value) -> Vec<u32> {
    match args.get("ids").and_then(Value::as_array) {
        Some(v) => v.iter().filter_map(Value::as_u64).map(|x| x as u32).collect(),
        None => num(args, "id").into_iter().collect(),
    }
}

fn name_of(w: &World, id: u32) -> String {
    sc::place(w, id).map_or("He".into(), |i| w.people[i].name.clone())
}

fn pool_name(w: &World, pool: u32) -> String {
    w.scouting.pools.get(pool).map_or("the pool".into(), |p| p.name.clone())
}

/// "1 man", "3 men".
fn men(n: usize) -> String {
    if n == 1 { "1 man".into() } else { format!("{n} men") }
}

/// A change to your pools, and its words for the toast.
fn act(w: &mut World, cmd: &str, args: &Value) -> Reply {
    let text = |k: &str| args.get(k).and_then(Value::as_str);
    // A place on the screens counts from 1.
    let to = || num(args, "to").map(|k| (k as usize).saturating_sub(1));
    if cmd == "pool_luxury" {
        let id = num(args, "id")?;
        let on = args.get("on").and_then(Value::as_bool).ok_or("Missing on.")?;
        jobs::set_luxury(w, id, on)?;
        let name = name_of(w, id);
        return Ok(json!({ "text": match on {
            true => format!("{name} is a luxury: you want him with no job open for him."),
            false => format!("{name} is no luxury any more."),
        } }));
    }
    if cmd == "pool_make" {
        let from = args.get("from").filter(|v| !v.is_null()).map(|_| num(args, "from")).transpose()?;
        let k = pools::make(w, text("name").unwrap_or(""), from)?;
        let ids = men_of(args);
        if !ids.is_empty()
            && let Err(e) = pools::put(w, Some(k), &ids)
        {
            pools::remove(w, k)?;
            return Err(e);
        }
        let p = w.scouting.pools.get(k).ok_or("The pool wasn't made.")?;
        return Ok(json!({ "pool": k, "text": match p.men.len() {
            0 => format!("{} is made, with nobody in it yet.", p.name),
            n => format!("{} is made, with {} in it.", p.name, men(n)),
        } }));
    }
    if cmd == "pool_add" {
        let ids = men_of(args);
        if ids.is_empty() {
            return Err("Missing id.".into());
        }
        let named = args.get("pool").filter(|v| !v.is_null()).map(|_| num(args, "pool")).transpose()?;
        let (k, new) = pools::put(w, named, &ids)?;
        let pool = pool_name(w, k);
        return Ok(json!({ "pool": k, "new": new, "text": match (ids.as_slice(), new) {
            ([id], 0) => format!("{} is in {pool} already.", name_of(w, *id)),
            ([id], _) => format!("{} is in {pool}.", name_of(w, *id)),
            (_, 0) => format!("They are all in {pool} already."),
            (_, n) => format!("{} into {pool}.", men(n)),
        } }));
    }
    let k = num(args, "pool")?;
    let was = pool_name(w, k);
    let text = match cmd {
        "pool_name" => {
            pools::rename(w, k, text("name").unwrap_or(""))?;
            format!("{was} is {} now.", pool_name(w, k))
        }
        "pool_order" => {
            pools::arrange(w, k, to()?)?;
            format!("{was} moved.")
        }
        "pool_remove" => {
            pools::remove(w, k)?;
            format!("{was} is taken away. The men keep their files and your notes.")
        }
        "pool_take" => {
            let id = num(args, "id")?;
            pools::take(w, k, id)?;
            format!("{} is out of {was}.", name_of(w, id))
        }
        "pool_move" => {
            let id = num(args, "id")?;
            pools::place(w, k, id, to()?)?;
            let p = w.scouting.pools.get(k).ok_or("That pool isn't there any more.")?;
            let at = p.men.iter().filter(|m| !pools::gone(w, m)).position(|m| m.id == id);
            format!("{} is No. {} in {was}.", name_of(w, id), at.map_or(0, |x| x + 1))
        }
        _ => match pools::clear(w, k)? {
            0 => format!("Nobody in {was} is gone."),
            n => format!("{} who {} gone cleared off {was}.", men(n), if n == 1 { "is" } else { "are" }),
        },
    };
    Ok(json!({ "pool": k, "text": text }))
}

/// Nobody has a read on him: not your staff, and not you.
fn ungraded(w: &World, i: usize) -> bool {
    let s = reads::seen(w, i);
    s.now.is_none() && s.mine.is_none()
}

/// The first draft a man in a pool can still be in; None for a pro, a man
/// out of the game and one in the CFL's pool.
fn next_draft(w: &World, win: &Window, i: usize) -> Option<i32> {
    match w.people[i].stage {
        Stage::Pro | Stage::Done | Stage::CflPool => None,
        _ => Some(win.next_draft(w, i)),
    }
}

/// Men on a pool's list, each with his place in the people list.
type Men<'a, Place> = Vec<(Place, &'a Member)>;

/// A pool's men still in play and the ones who are gone (some of them off
/// the people list too), in your order.
fn split<'a>(w: &World, p: &'a Pool) -> (Men<'a, usize>, Men<'a, Option<usize>>) {
    let (mut here, mut gone) = (Vec::new(), Vec::new());
    for m in &p.men {
        match sc::place(w, m.id) {
            Some(i) if !pools::gone(w, m) => here.push((i, m)),
            i => gone.push((i, m)),
        }
    }
    (here, gone)
}

/// Your pools, each with its counts: the men in play, the ones nobody has a
/// read on, the ones for a later draft, the veterans and the ones who are
/// gone.
fn list(w: &World) -> Reply {
    let t = pools::club(w)?;
    let win = Window::of(w);
    let year = public::draft_year(w);
    let mut all: HashSet<u32> = HashSet::new();
    let rows: Vec<Value> = w
        .scouting
        .pools
        .list
        .iter()
        .map(|p| {
            let (here, gone) = split(w, p);
            all.extend(here.iter().map(|x| x.1.id));
            let count = |f: &dyn Fn(usize) -> bool| here.iter().filter(|x| f(x.0)).count();
            let by: Vec<Value> = Position::ALL
                .iter()
                .map(|&pos| (pos, count(&|i| w.people[i].player.position == pos)))
                .filter(|x| x.1 > 0)
                .map(|(pos, n)| json!({ "pos": pos.name(), "n": n }))
                .collect();
            let top: Vec<Value> = here
                .iter()
                .take(TOP)
                .map(|&(i, m)| json!({ "id": m.id, "name": w.people[i].name, "pos": w.people[i].player.position.name() }))
                .collect();
            json!({
                "pool": p.id, "name": p.name, "made": date_text(p.made),
                "n": here.len(), "gone": gone.len(),
                "ungraded": count(&|i| ungraded(w, i)),
                "later": count(&|i| next_draft(w, &win, i).is_some_and(|y| y > year)),
                "veterans": count(&|i| w.people[i].stage == Stage::Pro),
                "by": by, "top": top,
            })
        })
        .collect();
    // Every man in play in any pool, once, for the star on any list.
    let mut ids: Vec<u32> = all.iter().copied().collect();
    ids.sort_unstable();
    Ok(json!({
        "team": team_brief(w, TeamRef::Nfl(t)), "year": year, "pools": rows, "men": all.len(), "ids": ids,
        "name_max": pools::NAME,
    }))
}

/// Your open jobs, the one that asks most first, as the pool screens list
/// them beside the men.
fn open_jobs(jobs: &[Job]) -> Vec<Value> {
    let mut v: Vec<&Job> = jobs.iter().filter(|j| j.open()).collect();
    v.sort_by(|a, b| b.asks().same_cmp(&a.asks()));
    v.into_iter()
        .map(|j| json!({ "key": j.key, "pos": j.pos.name(), "words": j.words(), "asks": j.asks().round() }))
        .collect()
}

fn my_map(w: &World, t: usize) -> Map {
    needs::draw(w, TeamRef::Nfl(t))
}

/// One pool: its men in your order, each with his file's word, the day he
/// went in, the public's rank, his place on your draft board, your notes
/// and the open jobs he could fill; then the men who are gone.
fn one(w: &World, k: u32) -> Reply {
    let t = pools::club(w)?;
    let p = w.scouting.pools.get(k).ok_or("That pool isn't there any more.")?;
    let staff = readers::seat_staff(w).ok_or("Start a career first.")?;
    let win = Window::of(w);
    let year = public::draft_year(w);
    let (here, gone) = split(w, p);
    let jobs = jobs::list(w, &my_map(w, t));
    let ranks = board::published_ranks(w);
    // Your board is only read for a pool with somebody who can be on it.
    let order: Vec<u32> = match here.iter().any(|x| public::on_board(w, x.0)) {
        true => board::ordered(w, &board::seat_grades(w)),
        false => Vec::new(),
    };
    let at: HashMap<u32, usize> = order.iter().enumerate().map(|(k, &id)| (id, k)).collect();
    let teams = afm_engine::world::franchise::active_teams_in(w, w.year).len().max(1);
    let b = &w.scouting.board;
    let then =
        |m: &Member| json!({ "date": date_text(m.since), "read": (m.read.1 > 0).then_some([m.read.0, m.read.1]) });
    let rows: Vec<Value> = here
        .iter()
        .enumerate()
        .map(|(n, &(i, m))| {
            let p = &w.people[i];
            let id = m.id;
            let draft = next_draft(w, &win, i);
            let mut r = row(w, i);
            r["place"] = json!(n + 1);
            r["ungraded"] = json!(ungraded(w, i));
            r["read"] = brief_read(w, staff, id);
            // The same range as the day he went in, so the two compare.
            r["read"]["now"] = reads::overall(w, i).json();
            r["then"] = then(m);
            r["public"] = json!(ranks.get(&id).map(|x| x + 1));
            r["board"] = at.get(&id).map_or(Value::Null, |&k| {
                let tier = b.tier_of(id).unwrap_or_else(|| board::tier_of_rank(k, teams));
                json!({ "rank": k + 1, "tier": tier, "grade_words": board::round_words(tier), "moved": b.place_of(id).is_some() })
            });
            r["dnd"] = json!(b.dnd.iter().find(|x| x.0 == id).map(|x| &x.1));
            r["draft"] = json!(draft);
            r["coming"] = json!(draft == Some(year));
            r["declared"] = json!(p.stage == Stage::Declared);
            r["veteran"] = json!(p.stage == Stage::Pro);
            r["luxury"] = json!(w.scouting.jobs.luxury.contains(&id));
            r["jobs"] = json!(jobs::for_man(w, &jobs, i).iter().map(|j| j.key).collect::<Vec<_>>());
            r["pools"] = json!(
                w.scouting
                    .pools
                    .with(id)
                    .filter(|x| x.id != k)
                    .map(|x| json!({ "pool": x.id, "name": x.name }))
                    .collect::<Vec<_>>()
            );
            r["note"] = json!(w.notes_on(id).last().map(|x| &x.text));
            r["notes"] = json!(w.notes_on(id).len());
            r["my_stars"] = json!(w.my_stars(id));
            r["asked"] = json!(
                w.scouting.dept.asks.iter().filter(|a| a.0 == id).map(|a| a.1.name()).collect::<Vec<_>>()
            );
            let (who, looks, _) = readers::evidence(w, staff, id);
            r["last"] = looks.iter().rfind(|l| l.date <= w.today).map_or(Value::Null, |l| {
                json!({ "kind": l.kind.name(), "who": who[l.reader].name, "date": date_text(l.date) })
            });
            r
        })
        .collect();
    let gone: Vec<Value> = gone
        .into_iter()
        .map(|(i, m)| {
            let mut r = match i {
                Some(i) => went(w, i, t),
                None => json!({ "id": Value::Null, "name": "Out of football" }),
            };
            r["then"] = then(m);
            r
        })
        .collect();
    let others: Vec<Value> = w.scouting.pools.list.iter().map(|x| json!({ "pool": x.id, "name": x.name })).collect();
    Ok(json!({
        "pool": k, "name": p.name, "made": date_text(p.made), "team": team_brief(w, TeamRef::Nfl(t)), "year": year,
        "rows": rows, "gone": gone, "pools": others, "jobs": open_jobs(&jobs), "name_max": pools::NAME,
    }))
}

/// Where a man who is gone went: the club that drafted him with the pick,
/// or where he is now, and whether he is yours.
fn went(w: &World, i: usize, club: usize) -> Value {
    let p = &w.people[i];
    let c = p.pro.as_ref();
    let draft = c.and_then(|c| c.draft);
    json!({
        "id": p.player.id,
        "name": p.name,
        "pos": p.player.position.name(),
        "drafted": draft.map(|(year, round, pick, t)| json!({
            "year": year, "round": round, "pick": pick, "team": team_brief(w, TeamRef::Nfl(t)), "mine": t == club,
        })),
        "undrafted": p.stage == Stage::Pro && draft.is_none(),
        "where": views::where_now(w, p),
        "team": views::team_of(w, p).map(|t| team_brief(w, t)),
        "mine": c.is_some_and(|c| c.team == Some(club)),
    })
}

/// Which of your pools a man is in, with what the screens need to put him
/// into one: for "Add to a pool" on any list and on his page.
fn of_man(w: &World, id: u32) -> Reply {
    let t = pools::club(w)?;
    let i = sc::place(w, id).ok_or("That player is no longer in football.")?;
    let jobs = jobs::list(w, &my_map(w, t));
    let list: Vec<Value> = w
        .scouting
        .pools
        .list
        .iter()
        .map(|p| {
            let n = split(w, p).0.len();
            json!({ "pool": p.id, "name": p.name, "n": n, "in": p.men.iter().any(|m| m.id == id && !pools::gone(w, m)) })
        })
        .collect();
    let for_him: Vec<Value> = jobs::for_man(w, &jobs, i)
        .iter()
        .map(|j| json!({ "key": j.key, "pos": j.pos.name(), "words": j.words() }))
        .collect();
    Ok(json!({
        "id": id, "name": w.people[i].name, "pools": list, "ungraded": ungraded(w, i),
        "luxury": w.scouting.jobs.luxury.contains(&id), "jobs": for_him,
        "open": w.people[i].stage != Stage::Done, "name_max": pools::NAME,
    }))
}

/// Every job at your club on its needs map: the open ones first, the one
/// that asks most at the top, then the rest in the depth chart's order.
fn team_jobs(w: &World) -> Reply {
    let t = pools::club(w)?;
    let map = my_map(w, t);
    // The words below read the club as the jobs do.
    let map = jobs::before_draft(w, &map);
    let mut jobs = jobs::list(w, &map);
    jobs.sort_by(|a, b| {
        b.open().cmp(&a.open()).then(if a.open() && b.open() {
            b.asks().same_cmp(&a.asks())
        } else {
            std::cmp::Ordering::Equal
        })
    });
    // Why each starting job stands as it does, and how to fill it: the
    // needs map's own words.
    let screen = needs::view_of(w, TeamRef::Nfl(t), &map, 0);
    // The men in your pools, once each, for how many play where a job is.
    let mut pooled: Vec<usize> = w.scouting.pools.list.iter().flat_map(|p| split(w, p).0).map(|x| x.0).collect();
    pooled.sort_unstable();
    pooled.dedup();
    let falls = [map.falls[map.coming], map.falls[map.coming + 1]];
    let rows: Vec<Value> = jobs
        .iter()
        .map(|j| {
            let man = |n: usize| {
                j.men[n].map_or(Value::Null, |k| {
                    let m = &map.men[k];
                    let p = &w.people[m.i];
                    json!({
                        "id": m.id, "name": p.name, "age": p.age_on(w.today), "read": [m.read.0, m.read.1],
                        "then": m.vals[map.coming + n].map(f64::round),
                        "through": p.pro.as_ref().and_then(|c| c.contract.as_ref()).map(|c| c.last_year()),
                    })
                })
            };
            let (why, fix) = match j.spot {
                Some(k) => {
                    let s = &screen["spots"][k];
                    (s["why"].clone(), s["fix"].clone())
                }
                None => {
                    let (why, fix) = behind_words(w, &map, j);
                    (json!(why), json!(fix))
                }
            };
            let said = j.said.as_ref();
            let average = afm_engine::world::needs::need("Average");
            let soon = afm_engine::world::needs::need(j.verdicts[0]) > average;
            json!({
                "key": j.key, "pos": j.pos.name(), "words": j.words(), "staff_words": j.staff_words,
                "reworded": said.is_some_and(|s| !s.words.is_empty()),
                "behind": j.spot.is_none(),
                "open": j.open(), "chart": j.chart, "yours": j.yours(),
                "on": said.and_then(|s| s.on).map(date_text), "then": said.filter(|s| s.open.is_some()).map(|s| s.then),
                "worse": j.worse(),
                "need": j.need.round(), "asks": j.asks().round(),
                // The first fall it is short in.
                "fall": if soon { falls[0] } else { falls[1] },
                "verdicts": j.verdicts, "men": [man(0), man(1)],
                "why": why, "fix": fix,
                "drafted": j.drafted.map(|i| json!({ "id": w.people[i].player.id, "name": w.people[i].name })),
                "pooled": pooled.iter().filter(|&&i| jobs::plays_there(w, j, i)).count(),
            })
        })
        .collect();
    let run = Team::to_run(w, jobs::WHAT);
    let luxury: Vec<Value> = w
        .scouting
        .jobs
        .luxury
        .iter()
        .filter_map(|&id| sc::place(w, id))
        .map(|i| json!({ "id": w.people[i].player.id, "name": w.people[i].name, "pos": w.people[i].player.position.name() }))
        .collect();
    Ok(json!({
        "team": team_brief(w, TeamRef::Nfl(t)), "year": public::draft_year(w), "falls": falls,
        "open": jobs.iter().filter(|j| j.open()).count(), "jobs": rows, "luxury": luxury,
        "can": run.is_ok(), "why_not": run.err(), "words_max": jobs::WORDS,
    }))
}

/// Why a place behind the starters stands as it does in the fall still to
/// come, and what to do about it.
fn behind_words(w: &World, map: &Map, j: &Job) -> (String, String) {
    let fall = map.falls[map.coming];
    let name = |k: usize| &w.people[map.men[k].i].name;
    let mut why: Vec<String> = Vec::new();
    // Who has the place today, when he won't have it then.
    if let Some(k) = map.next_up(j.pos, 0)
        && let Some((n, reason)) = &map.men[k].gone
        && *n <= map.coming
    {
        why.push(format!("{} {reason}.", name(k)));
    }
    why.push(match j.men[0] {
        Some(k) => format!("{} is the next man up in {fall}.", name(k)),
        None => format!("Nobody on the roster is left behind the starters in {fall}."),
    });
    let fix = match j.chart {
        true => format!("The draft or a veteran: plan a {} for {fall}.", j.pos.name()),
        false => "Nothing to do.".into(),
    };
    (why.join(" "), fix)
}

fn job_set(w: &mut World, args: &Value) -> Reply {
    let t = pools::club(w)?;
    let key = args.get("key").and_then(Value::as_str).ok_or("Missing key.")?;
    let mut text = String::new();
    if let Some(words) = args.get("words").and_then(Value::as_str) {
        jobs::reword(w, key, words)?;
        text = if words.trim().is_empty() {
            "The job is in your staff's words again."
        } else {
            "The job is in your words."
        }
        .into();
    }
    if let Some(open) = args.get("open") {
        let job =
            jobs::list(w, &my_map(w, t)).into_iter().find(|j| j.key == key).ok_or("Your club has no such job.")?;
        jobs::settle(w, key, open.as_bool(), job.need)?;
        let words = job.words();
        text = match open.as_bool() {
            Some(true) => format!("Open: {words}."),
            Some(false) => format!("Closed until this draft is over: {words}."),
            None => format!("{words} follows the depth chart again."),
        };
    }
    if text.is_empty() {
        return Err("Say what changes: the words, or whether it is open.".into());
    }
    Ok(json!({ "key": key, "text": text }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::world::folk::Team as Side;
    use afm_engine::world::seat::{Job as SeatJob, You};
    use afm_engine::world::{DraftRead, WorldOptions};

    fn you() -> You {
        let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
        serde_json::from_value(json!({
            "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
            "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
            "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
            "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
            "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
        }))
        .unwrap()
    }

    /// You at an NFL club on the draft's first day, with a class of 40
    /// declared men, the best first.
    fn club(name: &str) -> (Game, Vec<u32>) {
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        let t = (0..w.clubs.len())
            .filter(|&t| afm_engine::world::franchise::active_in(&w, t, w.year))
            .max_by_key(|&t| w.clubs[t].roster.len())
            .unwrap();
        w.start_career(&you(), SeatJob::Nfl(t), 7);
        w.today = w.dates.draft[0].date;
        let year = w.year;
        let mine = w.clubs[t].roster.clone();
        let class: Vec<usize> =
            (0..w.people.len()).filter(|i| w.people[*i].stage == Stage::Pro && !mine.contains(i)).take(40).collect();
        for (k, &i) in class.iter().enumerate() {
            let p = &mut w.people[i];
            p.stage = Stage::Declared;
            p.pro = None;
            p.class_of = year - 4;
            let grade = 80.0 - k as f64;
            p.cal.draft_read = Some(DraftRead { grade, score: grade, round: 3 });
        }
        // Nobody has looked at any of them yet.
        w.scouting.dept.looks.clear();
        w.clubs[t].files.clear();
        let ids = class.iter().map(|&i| w.people[i].player.id).collect();
        let home = std::env::temp_dir().join(format!("afm-pools-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let mut g = Game::new(home);
        g.world = Some(w);
        (g, ids)
    }

    fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
        g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
    }

    fn ids(v: &Value) -> Vec<u32> {
        v.as_array().unwrap().iter().map(|r| r["id"].as_u64().unwrap() as u32).collect()
    }

    /// The undo a change offered, taken.
    fn undo(g: &mut Game, r: &Value) {
        let token = r["undo"]["token"].as_u64().unwrap_or_else(|| panic!("no undo: {r}"));
        ok(g, "undo", json!({ "token": token }));
    }

    #[test]
    fn a_pool_from_its_name_to_its_undo() {
        let (mut g, class) = club("pool");
        assert_eq!(ok(&mut g, "pools", json!({}))["pools"], json!([]));
        let board = ok(&mut g, "draft_board", json!({}))["rows"].clone();
        let made = ok(&mut g, "pool_make", json!({ "name": "Early-down ends", "ids": &class[..4] }));
        let k = made["pool"].as_u64().unwrap();
        let rows = |g: &mut Game| ids(&ok(g, "pool", json!({ "pool": k }))["rows"]);
        assert_eq!(rows(&mut g), class[..4]);
        // Each man with his file's word, or none yet, and your own.
        let v = ok(&mut g, "pool", json!({ "pool": k }));
        let first = &v["rows"][0];
        assert_eq!((&first["place"], &first["ungraded"]), (&json!(1), &json!(true)), "{first}");
        assert_eq!((&first["read"]["now"], &first["then"]["read"]), (&Value::Null, &Value::Null));
        assert_eq!((&first["draft"], &first["coming"], &first["declared"]), (&v["year"], &json!(true), &json!(true)));
        assert!(first["board"]["rank"].as_u64().is_some(), "his place on your board: {first}");
        // Rank, take out, take away: each with its undo.
        let r = ok(&mut g, "pool_move", json!({ "pool": k, "id": class[3], "to": 1 }));
        assert!(r["text"].as_str().unwrap().contains("No. 1"), "{r}");
        assert_eq!(rows(&mut g), [class[3], class[0], class[1], class[2]]);
        undo(&mut g, &r);
        assert_eq!(rows(&mut g), class[..4]);
        let r = ok(&mut g, "pool_take", json!({ "pool": k, "id": class[1] }));
        // A man who went in since stays when the other comes back.
        ok(&mut g, "pool_add", json!({ "pool": k, "id": class[7] }));
        undo(&mut g, &r);
        assert_eq!(rows(&mut g), [class[0], class[1], class[2], class[3], class[7]]);
        let r = ok(&mut g, "pool_remove", json!({ "pool": k }));
        assert!(g.call("pool", &json!({ "pool": k })).is_err());
        undo(&mut g, &r);
        assert_eq!(rows(&mut g).len(), 5);
        assert_eq!(ok(&mut g, "draft_board", json!({}))["rows"], board, "none of it is on your board");
        // One of them is drafted by you: gone from the ranking, with where
        // he went, until you clear him, and that has its undo too.
        let w = g.world.as_mut().unwrap();
        let Some(Side::Nfl(t)) = Side::seat(w) else { panic!("your club") };
        let year = w.year;
        let old = w.people.iter().find(|p| p.stage == Stage::Pro).unwrap().pro.clone();
        let i = sc::place(w, class[0]).unwrap();
        w.people[i].stage = Stage::Pro;
        w.people[i].pro = old;
        let c = w.people[i].pro.as_mut().unwrap();
        (c.draft, c.team) = (Some((year, 1, 5, t)), Some(t));
        let v = ok(&mut g, "pool", json!({ "pool": k }));
        assert_eq!((v["rows"].as_array().unwrap().len(), ids(&v["gone"])), (4, vec![class[0]]));
        let gone = &v["gone"][0];
        assert_eq!(
            (&gone["drafted"]["pick"], &gone["drafted"]["mine"], &gone["mine"]),
            (&json!(5), &json!(true), &json!(true))
        );
        let list = ok(&mut g, "pools", json!({}));
        assert_eq!(
            (&list["pools"][0]["n"], &list["pools"][0]["gone"], &list["men"]),
            (&json!(4), &json!(1), &json!(4))
        );
        let r = ok(&mut g, "pool_clear", json!({ "pool": k }));
        assert!(ids(&ok(&mut g, "pool", json!({ "pool": k }))["gone"]).is_empty());
        undo(&mut g, &r);
        assert_eq!(ids(&ok(&mut g, "pool", json!({ "pool": k }))["gone"]), [class[0]]);
        // Which pools he is in, for the menu on any screen.
        let m = ok(&mut g, "pool_for", json!({ "id": class[7] }));
        assert_eq!((&m["pools"][0]["in"], &m["ungraded"]), (&json!(true), &json!(true)));
        let _ = std::fs::remove_dir_all(&g.home);
    }

    #[test]
    fn the_jobs_with_your_word_on_top() {
        let (mut g, class) = club("jobs");
        let v = ok(&mut g, "team_jobs", json!({}));
        let rows = v["jobs"].as_array().unwrap().clone();
        assert_eq!(rows.len(), afm_engine::world::needs::SPOTS.len() + jobs::BEHIND.len());
        let open = v["open"].as_u64().unwrap() as usize;
        assert!(rows.iter().enumerate().all(|(k, r)| r["open"].as_bool() == Some(k < open)), "the open ones first");
        assert!(rows[..open].windows(2).all(|x| x[0]["asks"].as_f64() >= x[1]["asks"].as_f64()));
        for r in &rows {
            assert!(r["why"].as_str().is_some_and(|s| !s.is_empty()) && r["fix"].as_str().is_some(), "{r}");
        }
        let of = |g: &mut Game, key: &str| {
            let v = ok(g, "team_jobs", json!({}));
            v["jobs"].as_array().unwrap().iter().find(|r| r["key"] == key).unwrap().clone()
        };
        // Reword one and close it; it says when, and what it asked then.
        ok(
            &mut g,
            "job_set",
            json!({ "key": "LE", "words": "An end who can hold the edge on first down", "open": false }),
        );
        let le = of(&mut g, "LE");
        assert_eq!(
            (&le["words"], &le["staff_words"], &le["open"], &le["yours"]),
            (&json!("An end who can hold the edge on first down"), &json!("Left end"), &json!(false), &json!(false))
        );
        assert_eq!((&le["then"], &le["worse"]), (&json!(le["need"].as_f64().unwrap() as u64), &json!(false)));
        // Opened by you, it is on the list beside every pool and on the men
        // who play there.
        ok(&mut g, "job_set", json!({ "key": "LE", "open": true }));
        let w = g.world.as_mut().unwrap();
        let end = sc::place(w, class[0]).unwrap();
        w.people[end].cal.pro_position = Some(Position::EDGE);
        let k = ok(&mut g, "pool_add", json!({ "id": class[0] }))["pool"].clone();
        let v = ok(&mut g, "pool", json!({ "pool": k }));
        assert_eq!(v["name"], "My pool", "made for the first man");
        assert!(v["jobs"].as_array().unwrap().iter().any(|j| j["key"] == "LE"), "{}", v["jobs"]);
        assert!(v["rows"][0]["jobs"].as_array().unwrap().contains(&json!("LE")));
        assert_eq!(of(&mut g, "LE")["pooled"], 1);
        // The depth chart's word again.
        ok(&mut g, "job_set", json!({ "key": "LE", "open": null, "words": "" }));
        let le = of(&mut g, "LE");
        assert_eq!((&le["words"], &le["yours"], &le["open"]), (&json!("Left end"), &Value::Null, &le["chart"]));
        assert!(g.call("job_set", &json!({ "key": "LE" })).is_err());
        assert!(g.call("job_set", &json!({ "key": "XX", "open": true })).is_err());
        // A luxury is a word on the man, not a move on your board.
        ok(&mut g, "pool_luxury", json!({ "id": class[0], "on": true }));
        assert_eq!(ok(&mut g, "pool", json!({ "pool": k }))["rows"][0]["luxury"], json!(true));
        let _ = std::fs::remove_dir_all(&g.home);
    }
}
