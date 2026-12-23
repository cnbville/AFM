//! Lane V1 (sanity check seed 402, "Save and load"): every screen reads the
//! same each time it is drawn. One save is loaded and every screen drawn,
//! then the same save is loaded again and every screen drawn again. A page
//! that ranks or lists rows in the order a hash map hands them out reads
//! differently the second time: a map gets a new order each time the game
//! starts, and each time a page builds one (the Coaches page's tied teams
//! swapped talent ranks across a save and reload).

mod common;

use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

/// Where two answers part: each path, with both values (cut short).
fn parts(a: &Value, b: &Value, path: String, out: &mut Vec<String>) {
    if out.len() >= 6 {
        return;
    }
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for (k, va) in x {
                match y.get(k) {
                    Some(vb) => parts(va, vb, format!("{path}.{k}"), out),
                    None => out.push(format!("{path}.{k}: only in the first")),
                }
            }
            for k in y.keys().filter(|k| !x.contains_key(*k)) {
                out.push(format!("{path}.{k}: only in the second"));
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            for (i, (va, vb)) in x.iter().zip(y).enumerate() {
                parts(va, vb, format!("{path}[{i}]"), out);
            }
        }
        _ if a != b => {
            let cut = |v: &Value| v.to_string().chars().take(160).collect::<String>();
            out.push(format!("{path}: {} | {}", cut(a), cut(b)));
        }
        _ => {}
    }
}

#[test]
fn every_screen_reads_the_same_from_one_save() {
    let dir = std::env::temp_dir().join(format!("afm-twice-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 11, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    // Into the season, so the Data section has this season's games, ranks
    // and ties beside last season's.
    let mut morning = false;
    for _ in 0..400 {
        let r = ok(&mut g, "day", json!({}));
        if r["morning"] == true && r["why"][0]["text"].as_str().is_some_and(|t| t.starts_with("Game day")) {
            morning = true;
            break;
        }
    }
    assert!(morning, "never reached a game morning");
    ok(&mut g, "holiday", json!({ "days": 15 }));
    let saved = ok(&mut g, "save", json!({ "name": "twice" }));
    let path = saved["saved"].as_str().unwrap().to_string();

    ok(&mut g, "load", json!({ "path": path }));
    let calls = common::screens(&mut g);
    assert!(calls.iter().any(|c| c.0 == "game_page"), "a game of yours is kept");
    let first = common::draw(&mut g, &calls);
    ok(&mut g, "load", json!({ "path": path }));
    let second = common::draw(&mut g, &calls);

    let answered = first.iter().filter(|v| v.get("error").is_none()).count();
    for ((cmd, args), a) in calls.iter().zip(&first) {
        if let Some(e) = a.get("error") {
            eprintln!("no screen: {cmd} {args}: {e}");
        }
    }
    assert!(answered * 10 >= calls.len() * 9, "most screens answer: {answered} of {}", calls.len());
    let mut differ = Vec::new();
    for (((cmd, args), a), b) in calls.iter().zip(&first).zip(&second) {
        let mut out = Vec::new();
        parts(a, b, String::new(), &mut out);
        if !out.is_empty() {
            differ.push(format!("{cmd} {args}:\n    {}", out.join("\n    ")));
        }
    }
    assert!(differ.is_empty(), "{} of {} screens read differently:\n{}", differ.len(), calls.len(), differ.join("\n"));
    let _ = std::fs::remove_dir_all(dir);
}
