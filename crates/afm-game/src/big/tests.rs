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

/// Every row names a command the game has, once, and none is also a
/// command the watch leaves alone.
#[test]
fn every_row_is_a_real_command_once() {
    let mut g = game();
    for (k, b) in TABLE.iter().enumerate() {
        assert!(!TABLE[..k].iter().any(|x| x.cmd == b.cmd), "{} is in the table twice", b.cmd);
        assert!(!TIME.contains(&b.cmd) && !CONFIRMS.contains(&b.cmd), "{} is both big and left alone", b.cmd);
        let r = g.call(b.cmd, &json!({ "confirmed": true }));
        assert!(
            !matches!(&r, Err(e) if e.starts_with("Unknown command")),
            "{} is in the table but the game has no such command",
            b.cmd
        );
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
    };
    let v: serde_json::Value = serde_json::from_str(&refusal(b, &s)).unwrap();
    let c = &v["confirm"];
    assert_eq!(c["cmd"], "fo_release");
    assert_eq!(c["kind"], "roster");
    for k in ["title", "what", "cost", "back", "ok"] {
        assert!(c[k].as_str().is_some_and(|x| !x.is_empty()), "{k} is empty");
    }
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
