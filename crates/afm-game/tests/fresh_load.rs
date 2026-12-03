//! Fresh load (speed lane SP8, `docs/design/fresh-load.md`): the game in its
//! own process. What is checked here needs no world: the host and the game
//! answer alike, the key reaches every fresh game, a panic comes back as the
//! plain note and a fresh empty game, a closed pipe ends the game at once, and
//! a command only the host may send is refused for the page. The checks that
//! hold a world are in `fresh_load_world.rs`.

#![cfg(unix)]

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use afm_game::Game;
use afm_game::host::{Host, STOPPED};
use serde_json::{Value, json};

const KEY: &str = "sk-ant-api03-FRESHzyxwvutsrqponmlkjihgfedcba9876543210-abcd";

fn home(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("afm-fresh-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn exe() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_afm_play"))
}

fn host(dir: &Path) -> Host {
    // SAFETY: set before any thread of this test reads it; every test here
    // sets the same value.
    unsafe { std::env::set_var("AFM_HOST_TEST", "1") };
    let mut h = Host::new(exe(), vec!["--game".into(), dir.into()], dir.to_path_buf());
    h.start().expect("the game process starts");
    h
}

fn frame(cmd: &str, args: Value) -> Vec<u8> {
    let body = json!({ "cmd": cmd, "args": args }).to_string();
    let mut f = vec![1u8];
    f.extend((body.len() as u32).to_le_bytes());
    f.extend(body.as_bytes());
    f
}

#[test]
fn the_host_and_the_game_answer_alike() {
    let dir = home("alike");
    let mut direct = Game::new(dir.clone());
    let mut h = host(&dir);
    for (cmd, args) in [
        ("hello", json!({})),
        ("library", json!({})),
        ("ai_status", json!({})),
        ("status", json!({})),
        ("no_such_command", json!({})),
        ("load", json!({ "path": "/no/such/file.afmsave" })),
    ] {
        let want = direct.call(cmd, &args).map(|v| v.to_string());
        assert_eq!(h.call(cmd, &args), want, "{cmd}");
    }
    // A command only the host sends is not the page's to send.
    assert!(h.call("host_quit", &json!({})).is_err());
    assert!(h.pid().is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_panic_comes_back_as_the_note_and_a_fresh_empty_game() {
    let dir = home("panic");
    let mut h = host(&dir);
    let before = h.pid().unwrap();
    assert_eq!(h.raw("host_panic", &json!({})), Err(STOPPED.to_string()));
    let after = h.pid().expect("a fresh game took its place");
    assert_ne!(before, after);
    let hello: Value = serde_json::from_str(&h.call("hello", &json!({})).unwrap()).unwrap();
    assert_eq!(hello["loaded"], false);
    let log = std::fs::read_to_string(dir.join("logs").join("crash.log")).unwrap();
    assert!(log.contains("a test panic"), "{log}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_key_reaches_every_fresh_game() {
    let dir = home("key");
    let mut direct = Game::new(dir.clone());
    direct.ai.set_key(KEY).unwrap();
    direct.ai.set_kept("keychain");
    let mut h = Host::new(exe(), vec!["--game".into(), dir.clone().into()], dir.clone());
    h.set_key(KEY, true);
    h.start().unwrap();
    // SAFETY: as in `host`.
    unsafe { std::env::set_var("AFM_HOST_TEST", "1") };
    let want = direct.call("ai_status", &json!({})).unwrap().to_string();
    assert_eq!(h.call("ai_status", &json!({})).unwrap(), want);
    // After a crash the new game has it too.
    let _ = h.raw("host_panic", &json!({}));
    assert_eq!(h.call("ai_status", &json!({})).unwrap(), want);
    // Cleared in settings: the next game starts without it.
    h.call("ai_key_clear", &json!({})).unwrap();
    let cleared = h.key_status("ai_key_clear", &json!({}), Ok(())).unwrap();
    let cleared: Value = serde_json::from_str(&cleared).unwrap();
    assert!(cleared["kept"].is_null());
    let _ = h.raw("host_panic", &json!({}));
    let s: Value = serde_json::from_str(&h.call("ai_status", &json!({})).unwrap()).unwrap();
    assert_eq!(s["key_set"], false);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_closed_pipe_ends_the_game_in_the_middle_of_a_command() {
    let dir = home("quit");
    let mut child = Command::new(exe())
        .args(["--game"])
        .arg(&dir)
        .env("AFM_HOST_TEST", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut to = child.stdin.take().unwrap();
    // A command that would run for a minute, then the pipe closes.
    to.write_all(&frame("host_sleep", json!({ "ms": 60_000 }))).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    drop(to);
    let t = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break s;
        }
        assert!(t.elapsed() < Duration::from_secs(1), "the game did not end within a second");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(status.success());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_stray_print_never_breaks_an_answer() {
    // The game's standard output is its standard error: with the live talks
    // fake on, the game prints a line at start (`afm_play`'s setup), and the
    // first answer on the pipe is still the game's own.
    let dir = home("print");
    let mut child = Command::new(exe())
        .args(["--game"])
        .arg(&dir)
        .env("AFM_AI_FAKE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut to = child.stdin.take().unwrap();
    let mut from = child.stdout.take().unwrap();
    to.write_all(&frame("hello", json!({}))).unwrap();
    let mut head = [0u8; 5];
    from.read_exact(&mut head).unwrap();
    assert_eq!(head[0], 2, "an answer, not a stray line");
    let mut body = vec![0u8; u32::from_le_bytes([head[1], head[2], head[3], head[4]]) as usize];
    from.read_exact(&mut body).unwrap();
    let hello: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(hello["game"], "AFM");
    drop(to);
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}
