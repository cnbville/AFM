//! The Roster count page (gap 9 of the 22 December screen read): your
//! roster against its limit, the one count every page of yours leads with
//! (`crate::counts::head_json`), taken apart.
//!
//! - `roster_count`: the count, what stands between it and everyone on the
//!   books, the limit and why it is what it is, the day it binds and your
//!   staff's list of cuts;
//! - `roster_keep` `{id, on}`: your staff cuts him last, or in his turn
//!   again; for a man out for the season, it holds his place on the roster. A cut itself is `college_cut` or, on a day of its own,
//!   `plan_cut` (`lane_planned`).
//!
//! The rules are the engine's (`world::under_limit`). How it works:
//! `docs/reference/how-it-works/counts.md`.

use afm_engine::calendar::date_text;
use afm_engine::world::World;
use afm_engine::world::folk::Team;
use afm_engine::world::front_office::college as fc;
use afm_engine::world::under_limit::{self as limit, Part, Rule};
use serde_json::{Value, json};

use crate::{Game, Reply, reads, views};

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    if !matches!(cmd, "roster_count" | "roster_keep") {
        return None;
    }
    let Some(w) = game.world.as_mut() else { return Some(Err("No world is loaded.".into())) };
    Some(match cmd {
        "roster_count" => view(w),
        _ => keep(w, args).map(|text| json!({ "text": text })),
    })
}

fn keep(w: &mut World, args: &Value) -> Result<String, String> {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Missing id.")? as u32;
    let on = args.get("on").and_then(Value::as_bool).ok_or("Missing on.")?;
    limit::keep(w, id, on)
}

/// One man in a line of the count.
fn man(w: &World, i: usize) -> Value {
    let p = &w.people[i];
    json!({ "id": p.player.id, "name": p.name, "pos": p.player.position.name(), "cls": views::class_text(w, p) })
}

fn view(w: &World) -> Reply {
    let Some(Team::College(j)) = Team::seat(w) else { return Err("You have no college team.".into()) };
    let r = limit::read(w, j);
    let head = w.seat_head();
    let lines: Vec<Value> = r
        .lines
        .iter()
        .map(|l| {
            json!({
                "label": l.part.label(), "why": l.part.why(), "n": l.n, "comes": l.part.comes(),
                "men": l.men.iter().map(|&i| {
                    let mut v = man(w, i);
                    if l.part == Part::Hurt {
                        let id = w.people[i].player.id;
                        v["back"] = json!(w.training.back_on(id, w.today).map(date_text));
                        // Your word to hold his place (`roster_keep`).
                        v["hold"] = json!(head && limit::can_hold(w, j, i));
                    }
                    v
                }).collect::<Vec<_>>(),
            })
        })
        .collect();
    let list: Vec<Value> = limit::list(w, j)
        .into_iter()
        .map(|x| {
            let mut v = man(w, x.i);
            v["walk_on"] = json!(w.people[x.i].walk_on);
            v["read"] = reads::overall(w, x.i).json();
            v["why"] = json!(x.why);
            v["go"] = json!(x.go);
            v["planned"] = json!(x.planned);
            v["keep"] = json!(x.keep);
            v["can"] = json!(fc::cut_words(w, x.id).is_ok());
            v
        })
        .collect();
    let l = &r.limit;
    Ok(json!({
        "team": views::team_brief(w, views::TeamRef::College(j)),
        "head": head,
        "count": crate::counts::head_json(w, j),
        "rule": match l.rule { Rule::House => "house", Rule::Aid => "aid", Rule::Squad => "squad" },
        "limit": {
            "n": l.limit, "full": l.full, "why": l.why,
            "taken": l.taken.as_ref().map(|t| json!({ "n": t.places, "until": t.until })),
        },
        "by": r.by,
        "deadline": r.deadline.map(date_text),
        "days": r.deadline.map(|d| w.today.days_to(d)).filter(|&n| n >= 0),
        "on": r.on,
        "counting": r.counting.len(),
        "lines": lines,
        "list": list,
    }))
}
