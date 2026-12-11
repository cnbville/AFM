//! The table's own checks, without a world (big actions, lane A1). The
//! world side, every big command asking first and the watch on everything
//! else, is `tests/big_actions.rs`.

use serde_json::json;

use super::*;
use crate::Game;

fn game() -> Game {
    let dir = std::env::temp_dir().join(format!("afm_big_{}", std::process::id()));
    Game::new(dir)
}

/// The game's source files outside this module and the tests, with their
/// paths.
fn sources() -> Vec<(String, String)> {
    fn walk(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            let name = p.to_string_lossy().to_string();
            if p.is_dir() {
                if !name.ends_with("/big") {
                    walk(&p, out);
                }
            } else if name.ends_with(".rs") && !name.ends_with("tests.rs") {
                out.push((name, std::fs::read_to_string(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut out);
    out
}

/// Every row names a command the game answers (a match arm of its own in
/// a lane), once, and none is also a command the watch leaves alone. Read
/// from the source, since many lanes only answer with a world loaded.
#[test]
fn every_row_is_a_real_command_once() {
    let src = sources();
    for (k, b) in TABLE.iter().enumerate() {
        assert!(!TABLE[..k].iter().any(|x| x.cmd == b.cmd), "{} is in the table twice", b.cmd);
        assert!(!TIME.contains(&b.cmd) && !CONFIRMS.contains(&b.cmd), "{} is both big and left alone", b.cmd);
        let arms = [format!("\"{}\" =>", b.cmd), format!("\"{}\" |", b.cmd), format!("| \"{}\"", b.cmd)];
        assert!(
            src.iter().any(|(_, text)| text.lines().any(|l| arms.iter().any(|a| l.contains(a.as_str())))),
            "{} is in the table but no lane answers it",
            b.cmd
        );
    }
}

/// A step of the clock that asks first (lane T5) plays time: the watch
/// leaves it alone, it is no big move, and a lane answers it. Without a
/// world nothing is asked.
#[test]
fn a_step_that_asks_plays_time() {
    let src = sources();
    for (cmd, _) in TIME_ASKS {
        assert!(TIME.contains(cmd), "{cmd} asks before it plays time but isn't in TIME");
        assert!(of(cmd).is_none(), "{cmd} is both a big move and a step of the clock");
        let arms = [format!("\"{cmd}\" =>"), format!("\"{cmd}\" |"), format!("| \"{cmd}\"")];
        assert!(
            src.iter().any(|(_, text)| text.lines().any(|l| arms.iter().any(|a| l.contains(a.as_str())))),
            "{cmd} asks but no lane answers it"
        );
        assert!(gate(None, cmd, &json!({})).is_none());
    }
}

/// A command that asks only when your staff have a word (lane J17) is no
/// big move and plays no time, a lane answers it, and without a world
/// nothing is asked.
#[test]
fn a_heed_is_neither_big_nor_time() {
    let src = sources();
    for (cmd, _) in HEEDS {
        assert!(of(cmd).is_none() && !TIME.contains(cmd), "{cmd} asks as a heed and as something else");
        let arms = [format!("\"{cmd}\" =>"), format!("\"{cmd}\" |"), format!("| \"{cmd}\"")];
        assert!(
            src.iter().any(|(_, text)| text.lines().any(|l| arms.iter().any(|a| l.contains(a.as_str())))),
            "{cmd} asks but no lane answers it"
        );
        assert!(gate(None, cmd, &json!({})).is_none());
    }
}

/// The refusal is the one dialog's words, as JSON `api()` reads.
#[test]
fn the_refusal_carries_its_consequence() {
    let b = of("fo_release").unwrap();
    let s = Said {
        title: "Release him?".into(),
        what: "He's off your roster today.".into(),
        cost: "$1.0M dead money.".into(),
        back: "It can't be taken back.".into(),
        ok: "Release him".into(),
        word: vec!["It breaks your word to Marcus Hill: that he starts this season.".into()],
    };
    let v: serde_json::Value = serde_json::from_str(&refusal(b, &s)).unwrap();
    let c = &v["confirm"];
    assert_eq!(c["cmd"], "fo_release");
    assert_eq!(c["kind"], "roster");
    for k in ["title", "what", "cost", "back", "ok"] {
        assert!(c[k].as_str().is_some_and(|x| !x.is_empty()), "{k} is empty");
    }
    // The promises it would break ride on the same card (custom promises PW1).
    assert_eq!(c["word"].as_array().map(Vec::len), Some(1));
}

/// Without a world nothing is asked: the command fails on its own words.
#[test]
fn no_world_no_question() {
    let mut g = game();
    let r = g.call("college_cut", &json!({ "id": 1 }));
    assert!(matches!(&r, Err(e) if !e.contains("\"confirm\"")), "{r:?}");
    assert!(gate(None, "college_cut", &json!({ "id": 1 })).is_none());
}

/// `confirmed` is your yes: only `true` counts.
#[test]
fn only_a_true_yes_confirms() {
    assert!(confirmed(&json!({ "confirmed": true })));
    assert!(!confirmed(&json!({ "confirmed": "true" })));
    assert!(!confirmed(&json!({ "confirmed": 1 })));
    assert!(!confirmed(&json!({})));
}

/// The screens' confirm is gone wherever the game now asks: no `sure()`
/// in the screens guards a command in the table, so you never answer
/// twice.
#[test]
fn the_screens_leave_the_asking_to_the_game() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui");
    let mut files = vec![root.join("app.js")];
    if let Ok(d) = std::fs::read_dir(root.join("screens")) {
        files.extend(d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "js")));
    }
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        for (n, line) in text.lines().enumerate() {
            if !line.contains("sure(") {
                continue;
            }
            for b in TABLE {
                let call = format!("\"{}\"", b.cmd);
                assert!(
                    !line.contains(&call),
                    "{}:{}: a screen asks before {} itself; the game asks now (big::TABLE)",
                    f.display(),
                    n + 1,
                    b.cmd
                );
            }
        }
    }
}
