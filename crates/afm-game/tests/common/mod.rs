//! Helpers shared by the game's test files (live talks, seam 7). Each file
//! under `tests/` is its own crate and uses only some of these, so unused
//! code is allowed here.
#![allow(dead_code)]

use serde_json::{Value, json};

/// Keys that would carry something the game hides: a true potential or
/// ceiling, a true rating. The draft room's and the squad boards' lists,
/// merged.
pub const HIDDEN_KEYS: [&str; 6] = ["potential", "ceiling", "truth", "overall_true", "true", "pot"];

/// No hidden number anywhere in an answer: no hidden key at any depth, and
/// every staff read a range at least 2 wide. `cmd` and `path` name the place
/// in the panic.
pub fn nothing_hidden(cmd: &str, v: &Value, path: &str) {
    match v {
        Value::Object(o) => {
            for (k, x) in o {
                let p = format!("{path}.{k}");
                assert!(!HIDDEN_KEYS.contains(&k.as_str()), "{cmd}{p}");
                if k == "read"
                    && let Some(a) = x.as_array()
                    && let (Some(lo), Some(hi)) = (a.first().and_then(Value::as_f64), a.get(1).and_then(Value::as_f64))
                {
                    assert!(hi - lo >= 2.0, "{cmd}{p}: {x} is too sure to be a staff's read");
                }
                nothing_hidden(cmd, x, &p);
            }
        }
        Value::Array(a) => a.iter().enumerate().for_each(|(i, x)| nothing_hidden(cmd, x, &format!("{path}[{i}]"))),
        _ => {}
    }
}

/// `build_world` for a test. Each test file is its own program, and most
/// build one of the same few small worlds, four to eight minutes each, so
/// the screen tests spent most of their hours building the same worlds
/// again. With `AFM_TEST_WORLDS` set to a folder (Full tests sets one that
/// is new to each run), the first test to ask for a world builds it and
/// writes it there, and every test opens that file the way the library
/// opens a world, the builder included, so each test sees the same world
/// whichever file runs first. Without it the world is built as before.
pub fn build_world(g: &mut afm_game::Game, args: Value) {
    let key: String = args.to_string().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    kept_world(g, &key, |g| {
        if let Err(e) = g.call("build_world", &args) {
            panic!("build_world: {e}");
        }
    });
}

/// The summer test world (summer start lane SS5, `docs/design/summer-start.md`,
/// gap 8), kept and opened as [`build_world`]'s worlds are: a small world
/// whose first season is 2025, its history stopped on 1 January 2025, then
/// played on day by day to the summer start's morning, the way a summer
/// library world is made (`afm_world` with `AFM_START=2025`, then `afm_dated
/// takeover`). Its history plays on the stand-in, the 2025 season on the
/// engine.
pub fn summer_world(g: &mut afm_game::Game) {
    use afm_engine::world::{World, WorldOptions};
    const SEED: u32 = 31;
    kept_world(g, &format!("summer_2025_seed_{SEED}"), |g| {
        let mut w = World::new(WorldOptions {
            seed: SEED,
            history_years: 1,
            scale: 0.04,
            start_year: 2025,
            stop_jan1: true,
            engine_from: Some(2025),
            ..Default::default()
        });
        let day = afm_game::dated::day("takeover", w.today.year()).unwrap();
        assert!(w.play_on_to(day, |_| true));
        g.world = Some(w);
    });
}

/// The world kept under `key`, built by `build` (which leaves it open in the
/// game) when no test has yet.
fn kept_world(g: &mut afm_game::Game, key: &str, build: impl FnOnce(&mut afm_game::Game)) {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    static KEYS: Mutex<Option<HashMap<String, Arc<Mutex<()>>>>> = Mutex::new(None);
    let Some(dir) = std::env::var_os("AFM_TEST_WORLDS").map(std::path::PathBuf::from) else {
        build(g);
        return;
    };
    let kept = dir.join(format!("{key}.afmsave"));
    // Tests in one file run side by side: one builds, the others wait.
    let lock = KEYS.lock().unwrap().get_or_insert_with(HashMap::new).entry(key.to_string()).or_default().clone();
    {
        let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
        if !kept.exists() {
            build(g);
            std::fs::create_dir_all(&dir).unwrap();
            // Written to a temporary file and renamed, so a file that is
            // there is whole.
            afm_game::setup::write(g.world.as_ref().unwrap(), &kept).unwrap();
        }
    }
    // Each test opens its own copy, so nothing written beside the world
    // reaches another test, and drops it once open (the world is in memory).
    static OPENED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = OPENED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mine = std::env::temp_dir().join(format!("afm-test-world-{}-{n}-{key}.afmsave", std::process::id()));
    std::fs::copy(&kept, &mine).unwrap();
    let opened = g.call("open_world", &json!({ "path": mine.display().to_string() }));
    let _ = std::fs::remove_file(&mine);
    if let Err(e) = opened {
        panic!("open_world: {e}");
    }
}

/// The two letters every career opens with, both unread: the welcome from
/// the man who hired you, on the school's own paper, and your No. 2's first
/// note of the guided week (lane 8, H12). The world's own mail of that
/// morning may lie beside them (a player in the portal, who can't play, a
/// case left open), so a test looks for these two and never counts the rest.
/// The welcome's letter and the note's.
pub fn first_letters(mail: &Value) -> (Value, Value) {
    let rows = mail["rows"].as_array().unwrap();
    let one = |what: &str, is: &dyn Fn(&Value) -> bool| {
        let found: Vec<&Value> = rows.iter().filter(|r| r["unread"] == true && is(r)).collect();
        assert_eq!(found.len(), 1, "one unread {what}: {mail}");
        found[0].clone()
    };
    let says = |r: &Value, key: &str, text: &str| r[key].as_str().is_some_and(|s| s.contains(text));
    let welcome = one("welcome", &|r| r["head"] != "memo" && says(r, "subject", "Welcome to "));
    let note = one("first note", &|r| r["head"] == "memo" && says(r, "preview", ", welcome. "));
    (welcome, note)
}

/// A command's answer, or a panic that names it.
pub fn ok(g: &mut afm_game::Game, cmd: &str, args: Value) -> Value {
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
/// levels, and the pages of a player, a coach, a team and, once one of yours
/// is kept, a game.
pub fn screens(g: &mut afm_game::Game) -> Vec<(&'static str, Value)> {
    let roster = ok(g, "roster", json!({}));
    let rows = roster["rows"].as_array().cloned().unwrap_or_default();
    let (p1, p2) = (rows[0]["id"].clone(), rows[rows.len() / 2]["id"].clone());
    let games = ok(g, "games", json!({}));
    let index = games["games"].as_array().and_then(|l| l.first()).map_or(Value::Null, |x| x["index"].clone());
    let (mine, other) = teams_in(&ok(g, "standings", json!({})));
    assert!(mine["id"].is_u64() && other["id"].is_u64(), "your team and another in the standings: {mine} {other}");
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
        ("roster_count", json!({})),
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
        ("infractions_world", json!({ "division": "all" })),
        ("infractions_world", json!({ "level": "nfl" })),
        ("infractions_world", json!({ "level": "hs", "state": "all" })),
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
    ] {
        v.push((cmd, args));
    }
    if index.is_u64() {
        v.push(("game_page", json!({ "index": index })));
    }
    v
}

/// Every screen's answer (an error is an answer too: it must read the same).
pub fn draw(g: &mut afm_game::Game, calls: &[(&'static str, Value)]) -> Vec<Value> {
    calls
        .iter()
        .map(|(cmd, args)| match g.call(cmd, args) {
            Ok(v) => v,
            Err(e) => json!({ "error": e }),
        })
        .collect()
}
