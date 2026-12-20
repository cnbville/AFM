//! Lane commands: the in-game editor (Cain, 2026-12-17). Type over any
//! number on any player for your own A/B tests, apart from sandbox mode
//! (`world/editor.rs`, `docs/reference/how-it-works/editor.md`).
//!
//! Commands: `editor` (is it on, since when), `editor_set {on}`,
//! `editor_view {id}` (a player's fields), `editor_apply {id, edits, keep}`
//! (`edits` is an object of field key to value; `keep` leaves a skill's
//! ceiling and limit alone), `editor_lock {id, skill, on}` (a padlock on one
//! skill), `editor_undo {n}` and `editor_log {id?}`.

use crate::{Game, Reply};
use afm_engine::world::World;
use afm_engine::world::editor;
use serde_json::{Value, json};

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    if !cmd.starts_with("editor") {
        return None;
    }
    let Some(w) = game.world.as_mut() else { return Some(Err("No world is loaded.".to_string())) };
    Some(run(w, cmd, args))
}

fn id_of(args: &Value) -> Result<u32, String> {
    args.get("id")
        .and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        .map(|n| n as u32)
        .ok_or_else(|| "Missing id.".to_string())
}

fn state(w: &World) -> Value {
    let k = w.career.as_ref();
    json!({
        "career": k.is_some(),
        "on": w.editor_on(),
        "since": k.and_then(|k| k.editor.since).map(crate::views::date_text),
        "edits": k.map_or(0, |k| k.editor.log.len()),
    })
}

fn run(w: &mut World, cmd: &str, args: &Value) -> Reply {
    match cmd {
        "editor" => Ok(state(w)),
        "editor_set" => {
            if w.career.is_none() {
                return Err("Start a career first.".into());
            }
            w.set_editor(args.get("on").and_then(Value::as_bool).unwrap_or(false));
            Ok(state(w))
        }
        "editor_view" => {
            if !w.editor_on() {
                return Err("Turn the editor on in Settings first.".into());
            }
            editor::view(w, id_of(args)?)
        }
        "editor_apply" => {
            let id = id_of(args)?;
            let edits: Vec<(String, Value)> = args
                .get("edits")
                .and_then(Value::as_object)
                .ok_or("Nothing to change.")?
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let keep = args.get("keep").and_then(Value::as_bool).unwrap_or(false);
            let e = editor::apply(w, id, &edits, keep)?;
            Ok(json!({
                "edit": e.n,
                "changes": e.changes.iter().map(|c| json!({ "label": c.label, "from": c.from, "to": c.to })).collect::<Vec<_>>(),
                "view": editor::view(w, id)?,
                "log": editor::log(w, Some(id)),
            }))
        }
        "editor_lock" => {
            let id = id_of(args)?;
            let skill = args.get("skill").and_then(Value::as_str).ok_or("Missing skill.")?;
            let on = args.get("on").and_then(Value::as_bool).unwrap_or(true);
            let e = editor::lock(w, id, skill, on)?;
            Ok(json!({
                "edit": e.n,
                "changes": e.changes.iter().map(|c| json!({ "label": c.label, "from": c.from, "to": c.to })).collect::<Vec<_>>(),
                "view": editor::view(w, id)?,
                "log": editor::log(w, Some(id)),
            }))
        }
        "editor_undo" => {
            let n = args.get("n").and_then(Value::as_u64).ok_or("Missing edit.")? as u32;
            let text = editor::undo(w, n)?;
            let id = args.get("id").and_then(Value::as_u64).map(|x| x as u32);
            Ok(json!({ "text": text, "log": editor::log(w, id), "view": id.and_then(|i| editor::view(w, i).ok()) }))
        }
        "editor_log" => Ok(json!({ "log": editor::log(w, args.get("id").and_then(Value::as_u64).map(|x| x as u32)) })),
        _ => Err(format!("No editor command called {cmd}.")),
    }
}

#[cfg(test)]
mod tests {
    //! The commands answer in the shapes the Editor tab reads.

    use super::run;
    use afm_engine::world::seat::{Job, You};
    use afm_engine::world::{Stage, World, WorldOptions};
    use serde_json::json;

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

    #[test]
    fn the_commands_turn_it_on_edit_log_and_undo() {
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        let p = (0..w.programs.len()).find(|&p| w.programs[p].plays(w.year)).unwrap();
        w.start_career(&you(), Job::College(p), 7);
        w.add_class_aged(15);
        let k = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).expect("a boy");
        let id = w.people[k].player.id;

        // Off: no view, no edit, and the frame says so.
        assert_eq!(crate::views::status(&w)["editor"], false);
        assert!(run(&mut w, "editor_view", &json!({ "id": id })).is_err());
        assert!(run(&mut w, "editor_apply", &json!({ "id": id, "edits": { "a.speed": 99 } })).is_err());

        let s = run(&mut w, "editor_set", &json!({ "on": true })).unwrap();
        assert_eq!(s["on"], true);
        assert!(s["since"].is_string());
        assert_eq!(crate::views::status(&w)["editor"], true);
        let v = run(&mut w, "editor_view", &json!({ "id": id })).unwrap();
        assert_eq!(v["skills"].as_array().unwrap().len(), afm_engine::attributes::ATTRIBUTE_COUNT);

        let r =
            run(&mut w, "editor_apply", &json!({ "id": id, "edits": { "a.speed": 99, "x.position": "QB" } })).unwrap();
        assert!(r["changes"].as_array().unwrap().iter().any(|c| c["label"] == "Speed" && c["to"] == "99"), "{r}");
        assert_eq!(r["log"].as_array().unwrap().len(), 1);
        assert_eq!(r["view"]["skills"].as_array().unwrap().iter().find(|s| s["key"] == "speed").unwrap()["now"], 99.0);

        // A padlock on one skill: its own edit, shown on the view and the log.
        let l = run(&mut w, "editor_lock", &json!({ "id": id, "skill": "speed", "on": true })).unwrap();
        let sp = |v: &serde_json::Value| {
            v["view"]["skills"].as_array().unwrap().iter().find(|s| s["key"] == "speed").unwrap()["locked"].clone()
        };
        assert_eq!(sp(&l), true);
        assert_eq!(l["log"].as_array().unwrap().len(), 2);
        let o = run(&mut w, "editor_lock", &json!({ "id": id, "skill": "speed", "on": false })).unwrap();
        assert_eq!(sp(&o), false);
        assert!(run(&mut w, "editor_lock", &json!({ "id": id, "skill": "nope", "on": true })).is_err());

        let n = r["edit"].as_u64().unwrap();
        let u = run(&mut w, "editor_undo", &json!({ "n": n, "id": id })).unwrap();
        assert_eq!(u["log"].as_array().unwrap().iter().filter(|e| e["undone"] == true).count(), 1);
        assert!(w.career.as_ref().unwrap().editor.since.is_some(), "the career stays marked");
    }

    /// An edit reaches every read kept for the day at once: your staff's
    /// overall of him moves the moment the edit lands, and Undo moves it
    /// back, with no day played between (Cain 2026-12-20: "the game doesn't
    /// seem to notice").
    #[test]
    fn an_edit_moves_the_reads_kept_for_the_day_at_once() {
        let mut w = World::empty(WorldOptions {
            seed: 4421,
            scale: 0.001,
            history_years: 0,
            start_year: 2037,
            ..Default::default()
        });
        let p = (0..w.programs.len()).find(|&p| w.programs[p].plays(w.year)).unwrap();
        w.start_career(&you(), Job::College(p), 7);
        w.add_class_aged(18);
        let k = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).expect("a boy");
        // On your roster: your staff sees him at practice every day.
        w.people[k].stage = Stage::College;
        w.people[k].college = Some(p);
        let id = w.people[k].player.id;
        run(&mut w, "editor_set", &json!({ "on": true })).unwrap();

        let mid = |w: &World| crate::reads::overall(w, k).mid().expect("your staff reads your own player");
        let before = mid(&w);
        let edits: serde_json::Map<String, serde_json::Value> =
            afm_engine::attributes::Attr::ALL.iter().map(|a| (format!("a.{}", a.key()), json!(99))).collect();
        let r = run(&mut w, "editor_apply", &json!({ "id": id, "edits": edits })).unwrap();
        let after = mid(&w);
        assert!(after > before + 10.0, "every skill at 99 lifts the overall the same day: {before} to {after}");

        let n = r["edit"].as_u64().unwrap();
        run(&mut w, "editor_undo", &json!({ "n": n, "id": id })).unwrap();
        assert_eq!(mid(&w), before, "Undo puts the read back the same day");
    }
}
