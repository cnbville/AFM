//! Fresh load with a world (speed lane SP8, `docs/design/fresh-load.md`): a
//! load replaces the game's process when a world is held and not on the first
//! open or while a job runs, and every answer through the host is byte for
//! byte what the game gives itself, a load included.

#![cfg(unix)]

mod common;

use std::path::PathBuf;

use afm_game::Game;
use afm_game::host::{Host, wants_fresh};
use afm_game::jobs::Job;
use serde_json::{Value, json};

/// Commands read after each load: whatever they answer, in a world with no
/// career, must be the same through the host.
const READS: [&str; 6] = ["status", "sandbox", "mail", "my_players", "roster", "dashboard"];

#[test]
fn a_load_replaces_the_process_and_answers_as_the_game_does() {
    let base = std::env::temp_dir().join(format!("afm-fresh-world-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (home_game, home_host) = (base.join("game"), base.join("host"));

    // One small world, saved once; both sides read the same file.
    let mut g = Game::new(home_game.clone());
    common::build_world(&mut g, json!({ "seed": 7, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let file: PathBuf = base.join("world.afmsave");
    afm_game::setup::write(g.world.as_ref().unwrap(), &file).unwrap();
    let args = json!({ "path": file.display().to_string() });

    // The game in this process: nothing to replace before the first open.
    let mut direct = Game::new(base.join("direct"));
    assert!(!wants_fresh(&direct, "open_world", &args));
    let mut want = vec![direct.call("open_world", &args).map(|v| v.to_string())];
    want.extend(READS.map(|c| direct.call(c, &json!({})).map(|v| v.to_string())));
    // Held: a load, an open, a play-on and a build would each free it.
    for c in ["open_world", "load", "play_on", "build_world"] {
        assert!(wants_fresh(&direct, c, &args), "{c}");
    }
    assert!(!wants_fresh(&direct, "status", &args));
    assert!(!wants_fresh(&direct, "save", &args));
    // A world being built or downloaded beside the game is never killed.
    *direct.job.lock().unwrap() = Some(Job { kind: "build".into(), ..Default::default() });
    assert!(!wants_fresh(&direct, "load", &args));
    direct.job.lock().unwrap().as_mut().unwrap().finished = true;
    assert!(wants_fresh(&direct, "load", &args));
    // The second open of the same file, as the host will see it.
    let again = direct.call("open_world", &args).map(|v| v.to_string());
    let mut want_again = vec![again];
    want_again.extend(READS.map(|c| direct.call(c, &json!({})).map(|v| v.to_string())));
    drop(direct);
    drop(g);

    // The host: the first open runs in the process it has, the second in a new one.
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_afm_play"));
    let mut h = Host::new(exe, vec!["--game".into(), home_host.clone().into()], home_host.clone());
    h.start().unwrap();
    let first = h.pid().unwrap();
    let mut got = vec![h.call("open_world", &args)];
    got.extend(READS.map(|c| h.call(c, &json!({}))));
    assert_eq!(h.pid().unwrap(), first, "the first open runs in place");
    assert_eq!(got, want);

    let mut got_again = vec![h.call("open_world", &args)];
    got_again.extend(READS.map(|c| h.call(c, &json!({}))));
    assert_ne!(h.pid().unwrap(), first, "a load with a world held starts a fresh game");
    assert_eq!(got_again, want_again);
    let hello: Value = serde_json::from_str(&h.call("hello", &json!({})).unwrap()).unwrap();
    assert_eq!(hello["loaded"], true);

    // A file that can't be read leaves a fresh game with no world: the start page.
    assert!(h.call("load", &json!({ "path": base.join("missing.afmsave").display().to_string() })).is_err());
    let hello: Value = serde_json::from_str(&h.call("hello", &json!({})).unwrap()).unwrap();
    assert_eq!(hello["loaded"], false);
    let _ = std::fs::remove_dir_all(&base);
}
