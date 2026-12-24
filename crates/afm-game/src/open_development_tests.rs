//! Exercise the same commands as the coaching-style and Development screens.
//! Only the generated fixture and its disposable copies are ever opened.
use crate::Game;
use afm_engine::{Attr, Position};
use afm_engine::save::{FORMAT_VERSION, OPEN_FORMAT_VERSION, read_world, write_world};
use serde_json::{Value, json};
use std::io::Read;
use std::path::Path;

fn call(g: &mut Game, cmd: &str, body: Value) -> Value {
    g.call(cmd, &body).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

fn version(path: &Path) -> u32 {
    let mut bytes = [0; 12];
    std::fs::File::open(path).unwrap().read_exact(&mut bytes).unwrap();
    assert_eq!(&bytes[..8], b"AFMWORLD");
    u32::from_le_bytes(bytes[8..].try_into().unwrap())
}

#[test]
fn open_development_career_commands_and_saved_week() {
    let dir = std::env::temp_dir().join(format!("afm-open-career-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut g = Game::new(dir.clone());
    let fresh = dir.join("fixture.afmsave");
    let cache = std::env::var_os("AFM_GEN2_TEST_DIR").map(|path| Path::new(&path).join("seed7-04-v2.afmsave"));
    if let Some(source) = cache.as_ref().filter(|path| path.exists()) {
        std::fs::copy(source, &fresh).unwrap();
        g.world = Some(read_world(&fresh).unwrap());
    } else {
        call(&mut g, "build_world", json!({"seed":7,"history_years":1,"scale":0.04,"engine_from":2026}));
        write_world(g.world.as_ref().unwrap(), &fresh, "gen2-test", "", None).unwrap();
        if let Some(path) = &cache {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::copy(&fresh, path).unwrap();
        }
    }
    assert_eq!(version(&fresh), FORMAT_VERSION);
    assert!(!g.world.as_ref().unwrap().open_development());
    let job = call(&mut g, "jobs", json!({"level":"college"}))["jobs"][0]["ref"].clone();
    let mut args = json!({"name":"Test Coach","age":41,"background":"college_assistant","job":job,
                          "start":"head","seed":99,"open_development":true});
    let mut invalid = args.clone();
    invalid["open_development"] = json!("legacy");
    for start in ["start_career", "start_career_seat"] {
        assert!(g.call(start, &invalid).is_err());
        g.world.as_mut().unwrap().options.yearly_growth = true;
        assert!(g.call(start, &args).is_err());
        assert!(g.world.as_ref().unwrap().career.is_none());
        g.world.as_mut().unwrap().options.yearly_growth = false;
    }
    let started = call(&mut g, "start_career_seat", args.clone());
    assert_eq!(started["open_development"], true);
    assert!(g.call("start_career_seat", &args).is_err());
    let w = g.world.as_ref().unwrap();
    let team = w.training_team().unwrap();
    let i = team.roster.iter().copied().filter(|&i| w.people[i].player.train.pending())
        .max_by_key(|&i| w.people[i].player.position == Position::EDGE).expect("an active practice year");
    let id = w.people[i].player.id;
    println!("seed 7, {} active roster slots, player {} {:?}", team.roster.len(), id, w.people[i].player.position);
    let points = [Attr::FinesseRush.index(), Attr::PlayRecognition.index()];
    call(&mut g, "practice_points", json!({"id":id,"points":points}));
    let dev = call(&mut g, "practice_plan", json!({"id":id,"recovery":2}));
    assert_eq!(dev["plan"]["recovery"], 2);
    assert!(dev["plan"]["instruction"].is_null());
    let snapshot = |game: &Game| {
        let w = game.world.as_ref().unwrap();
        let p = &w.people[i].player;
        (p.attributes, p.train, p.learning, w.career.as_ref().unwrap().open_sessions.clone())
    };
    let untouched = snapshot(&g);
    let args_preview = json!({"id":id, "code":Attr::PlayRecognition.index()});
    let preview = call(&mut g, "player_dev_project", args_preview.clone());
    assert_eq!(preview, call(&mut g, "player_dev_project", args_preview));
    assert_eq!(snapshot(&g), untouched);
    let simulate = |minutes| afm_engine::world::craft_work::focus_projection(
        g.world.as_ref().unwrap(), id, Attr::PlayRecognition, minutes, 2,
    );
    let (none, half, full) = (simulate(0.0), simulate(15.0), simulate(30.0));
    assert_eq!(none.len(), 2);
    assert_eq!(none[1].0, none[1].1);
    assert!(none[1].1 < half[1].1 && half[1].1 < full[1].1, "{none:?} {half:?} {full:?}");
    assert_eq!(snapshot(&g), untouched);
    println!("preview at 0, 15, 30 min {none:?} {half:?} {full:?}");
    for bad in [json!(-1), json!(3), json!("2"), Value::Null] {
        assert!(g.call("practice_plan", &json!({"id":id,"recovery":bad})).is_err());
    }
    let before = call(&mut g, "save", json!({"name":"Before Monday"}))["saved"].as_str().unwrap().to_string();
    assert_eq!(version(Path::new(&before)), OPEN_FORMAT_VERSION);
    let advance = |g: &mut Game| {
        let w = g.world.as_mut().unwrap();
        for _ in 0..9 {
            w.advance_day();
            if w.career.as_ref().unwrap().open_sessions.iter().any(|r| r.id == id) { break; }
        }
        let p = &w.people.iter().find(|p| p.player.id == id).unwrap().player;
        let receipt = w.career.as_ref().unwrap().open_sessions.iter().find(|r| r.id == id)
            .expect("the real Monday tick recorded the player's work");
        assert_eq!(receipt.assignments.map(|x| x.0), [Some(Attr::FinesseRush), Some(Attr::PlayRecognition)]);
        assert!(w.people.iter().enumerate().any(|(j, other)| !team.roster.contains(&j)
            && other.player.learning.is_some_and(|history| history != Default::default())), "a CPU player worked");
        (p.attributes, p.train, p.learning, receipt.clone())
    };
    let paid = advance(&mut g);
    call(&mut g, "load", json!({"path":before}));
    assert_eq!(advance(&mut g), paid);
    let after = call(&mut g, "save", json!({"name":"After Monday"}))["saved"].as_str().unwrap().to_string();
    call(&mut g, "load", json!({"path":after}));
    let w = g.world.as_ref().unwrap();
    let p = &w.people.iter().find(|p| p.player.id == id).unwrap().player;
    assert_eq!((p.attributes, p.train, p.learning), (paid.0, paid.1, paid.2));
    let dev = call(&mut g, "player_dev", json!({"id":id}));
    let plan = &dev["plan"];
    assert_eq!(plan["recovery"], 2);
    assert!(plan["instruction"]["date"].is_string());
    assert_eq!(plan["instruction"]["work"].as_array().unwrap().len(), 2);
    for row in plan["instruction"]["work"].as_array().unwrap() {
        assert!(row.as_object().unwrap().keys().all(|k| k == "label" || k == "minutes"));
    }
    println!("week {:?}, save sizes {} / {}", paid.3, std::fs::metadata(&before).unwrap().len(),
             std::fs::metadata(&after).unwrap().len());
    drop(g);
    let mut standard = Game::new(dir.clone());
    standard.world = Some(read_world(&fresh).unwrap());
    args.as_object_mut().unwrap().remove("open_development");
    assert_eq!(call(&mut standard, "start_career", args)["open_development"], false);
    assert!(standard.call("practice_plan", &json!({"id":id, "recovery":2})).is_err());
    assert!(standard.world.as_ref().unwrap().people.iter().all(|person| person.player.learning.is_none()));
    drop(standard);
    std::fs::remove_dir_all(dir).unwrap();
}
