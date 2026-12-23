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

/// Your team and another, from the standings of your conference.
fn teams_in(standings: &Value) -> (Value, Value) {
    let mut mine = Value::Null;
    let mut other = Value::Null;
    for group in standings["groups"].as_array().into_iter().flatten() {
        for row in group["teams"].as_array().into_iter().flatten() {
            let t = &row["team"];
            if t["mine"] == true && mine.is_null() {
                mine = t["ref"].clone();
            } else if t["mine"] == false && other.is_null() {
                other = t["ref"].clone();
            }
        }
    }
    (mine, other)
}

/// Every screen as it opens from the sidebar, the Data section's tabs and
/// levels, and the pages of a player, a coach, a team and a game.
fn screens(g: &mut Game) -> Vec<(&'static str, Value)> {
    let roster = ok(g, "roster", json!({}));
    let rows = roster["rows"].as_array().cloned().unwrap_or_default();
    let (p1, p2) = (rows[0]["id"].clone(), rows[rows.len() / 2]["id"].clone());
    let games = ok(g, "games", json!({}));
    let index = games["games"].as_array().and_then(|l| l.first()).map_or(Value::Null, |x| x["index"].clone());
    let (mine, other) = teams_in(&ok(g, "standings", json!({})));
    assert!(mine["id"].is_u64() && other["id"].is_u64(), "your team and another in the standings: {mine} {other}");
    assert!(index.is_u64(), "a game of yours is kept");
    let staff = ok(g, "staff", json!({}));
    // Your offensive coordinator (the head coach is you).
    let coach = staff["rows"].as_array().and_then(|r| r.get(1).or(r.first())).map_or(Value::Null, |c| c["id"].clone());
    let hs = ok(g, "prospects", json!({ "level": "hs" }));
    let recruit = hs["rows"][0]["id"].clone();
    let mut v: Vec<(&'static str, Value)> = vec![
        // Home and the desk.
        ("dashboard", json!({})),
        ("mail", json!({})),
        ("calendar_board", json!({})),
        ("my_players", json!({})),
        // Ground and Capital.
        ("ground_map", json!({})),
        ("ground_week", json!({})),
        ("ground_leads", json!({})),
        ("ground_desk", json!({})),
        ("ground_report", json!({})),
        ("ground_staff", json!({})),
        ("capital_campus", json!({})),
        ("capital_donors", json!({})),
        ("capital_drive", json!({})),
        ("capital_project", json!({})),
        ("capital_pecking", json!({})),
        ("compliance", json!({})),
        // Your team.
        ("sb_roster", json!({})),
        ("sb_depth", json!({})),
        ("sb_needs", json!({})),
        ("practice", json!({})),
        ("schedule", json!({})),
        ("games", json!({})),
        ("staff", json!({})),
        ("people_agenda", json!({})),
        ("money_books", json!({})),
        ("team_page", json!({})),
        // The recruiting office and scouting.
        ("recruit_board", json!({})),
        ("find_recruits", json!({})),
        ("visits_desk", json!({})),
        ("portal_desk", json!({})),
        ("nil_desk", json!({})),
        ("walkons_desk", json!({})),
        ("scouting", json!({})),
        ("eval_home", json!({})),
        ("hunt_page", json!({})),
        ("dr_outlook", json!({})),
        ("draft_board", json!({})),
        // The world.
        ("feed", json!({ "kind": "national" })),
        ("standings", json!({})),
        ("brackets", json!({})),
        ("market", json!({})),
        ("career_page", json!({})),
        ("life_page", json!({})),
        ("sky", json!({})),
        // The Data section.
        ("your_numbers", json!({})),
        ("next_opponent", json!({})),
        ("decisions", json!({})),
        ("concepts", json!({})),
        ("situations", json!({ "side": "o" })),
        ("situations", json!({ "side": "d" })),
        ("team_data", json!({})),
        ("team_seasons", json!({})),
        ("stat_finder_stats", json!({})),
        ("stat_finder", json!({ "find": "seasons", "division": "all" })),
        ("history", json!({})),
        ("history", json!({ "tab": "drafts" })),
        ("champions_more", json!({ "tab": "conferences" })),
        ("champions_more", json!({ "tab": "states" })),
        ("champions_more", json!({ "tab": "award" })),
        ("prospects", json!({ "level": "college" })),
        ("prospects", json!({ "level": "hs" })),
        ("portal_data", json!({})),
        ("money_data", json!({})),
        ("money_data", json!({ "kind": "nfl", "id": 3 })),
        ("money_data", json!({ "kind": "hs", "id": 5 })),
    ];
    for level in ["college", "nfl", "hs"] {
        v.push(("leaders", json!({ "level": level })));
        v.push(("analytics", json!({ "level": level })));
        v.push(("trends", json!({ "tab": "league", "level": level })));
        for tab in ["career", "season", "game", "rates", "leaders"] {
            v.push(("stat_history", json!({ "level": level, "tab": tab })));
        }
        for view in ["table", "tiers", "power"] {
            v.push(("team_leaders", json!({ "level": level, "view": view })));
        }
        for role in ["hc", "oc", "dc"] {
            v.push(("coach_data", json!({ "level": level, "role": role })));
        }
    }
    for tab in ["rounds", "positions", "conferences", "schools", "clubs"] {
        v.push(("draft_data", json!({ "tab": tab })));
    }
    for tab in ["classes", "stars", "develop", "pipelines"] {
        v.push(("recruit_data", json!({ "tab": tab })));
    }
    // A player, two side by side, a coach, a recruit, two teams and a game.
    for (cmd, args) in [
        ("profile", json!({ "id": p1 })),
        ("player_data", json!({ "id": p1 })),
        ("analytics_card", json!({ "id": p1 })),
        ("career_comps", json!({ "id": p1 })),
        ("player_trend", json!({ "id": p1 })),
        ("peek", json!({ "kind": "player", "id": p1 })),
        ("compare", json!({ "ids": [p1, p2] })),
        ("data_compare", json!({ "kind": "players", "ids": [p1, p2] })),
        ("coach_page", json!({ "id": coach })),
        ("coach_ratings", json!({ "id": coach })),
        ("prospect_card", json!({ "id": recruit })),
        ("team_data", json!({ "kind": other["kind"], "id": other["id"] })),
        ("team_page", json!({ "kind": other["kind"], "id": other["id"] })),
        ("trends", json!({ "tab": "team", "kind": mine["kind"], "id": mine["id"] })),
        ("data_compare", json!({ "kind": "teams", "teams": [mine, other] })),
        ("money_data", json!({ "kind": mine["kind"], "id": mine["id"] })),
        ("game_page", json!({ "index": index })),
    ] {
        v.push((cmd, args));
    }
    v
}

/// Every screen's answer (an error is an answer too: it must read the same).
fn draw(g: &mut Game, calls: &[(&'static str, Value)]) -> Vec<Value> {
    calls
        .iter()
        .map(|(cmd, args)| match g.call(cmd, args) {
            Ok(v) => v,
            Err(e) => json!({ "error": e }),
        })
        .collect()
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
    let calls = screens(&mut g);
    let first = draw(&mut g, &calls);
    ok(&mut g, "load", json!({ "path": path }));
    let second = draw(&mut g, &calls);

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
