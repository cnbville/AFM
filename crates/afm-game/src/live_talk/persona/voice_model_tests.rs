//! The voice's model switch (Cain 2026-12-15): Haiku by default, Sonnet
//! once you pick it, from the next line on, kept in the game folder so a
//! fresh load and another save keep it. The ear stays on Haiku.

use serde_json::json;

use super::super::{
    ear::EAR,
    voice::{VOICE, VOICE_THINK},
};
use super::tests::{act, ear, game, ok, say, talk, voice};
use crate::Game;

#[test]
fn the_voice_plays_on_the_model_you_pick_from_the_next_line() {
    let (mut g, f, him) = game("voice-model", true);
    let f = f.unwrap();
    let st = ok(&mut g, "ai_status", json!({}));
    assert_eq!(st["voice"], "haiku", "Haiku is the default");
    assert_eq!(st["voice_model"], "claude-haiku-5-5");
    let id = talk(&mut g, him, "role");

    let line = |f: &afm_ai::Fake| {
        f.push(EAR, Ok(ear(vec![act("question", "", "Mood", "")], vec![], false)));
        f.push(VOICE, Ok(voice("I'm hanging in there, Coach.", "")));
    };
    line(&f);
    assert_eq!(say(&mut g, id, "How are you holding up?")["state"], "done");
    let asked = f.asked();
    let haiku = asked.iter().find(|r| r.label == VOICE).unwrap();
    assert_eq!(haiku.model, "claude-haiku-5-5");
    assert_eq!(haiku.think.as_deref(), Some(VOICE_THINK), "Haiku keeps its short think");

    let st = ok(&mut g, "ai_voice_set", json!({ "voice": "sonnet" }));
    assert_eq!(st["voice"], "sonnet");
    assert_eq!(st["voice_model"], "claude-sonnet-5-5");
    assert!(st["voice_note"].is_null(), "the game folder took it: {st}");
    line(&f);
    assert_eq!(say(&mut g, id, "Anything on your mind?")["state"], "done");
    let asked = f.asked();
    let voices: Vec<_> = asked.iter().filter(|r| r.label == VOICE).collect();
    assert_eq!(voices.last().unwrap().model, "claude-sonnet-5-5", "the next line is Sonnet's");
    assert_eq!(voices.last().unwrap().think, None, "Sonnet answers without the think (Cain 2026-12-16)");
    let off = voices.last().unwrap().body();
    assert_eq!(off["thinking"]["type"], "between_tools", "Sonnet 5.5's thinking off");
    assert!(off.pointer("/output_config/effort").is_none(), "no effort beside between_tools");
    assert!(asked.iter().filter(|r| r.label == EAR).all(|r| r.model == "claude-haiku-5-5"), "the ear keeps its model");

    // A fresh game in the same folder (a fresh load) keeps the pick.
    let again = Game::new(std::env::temp_dir().join(format!("afm-live-n4-{}-voice-model", std::process::id())));
    assert_eq!(again.ai.voice().model(), "claude-sonnet-5-5");

    assert!(g.call("ai_voice_set", &json!({ "voice": "opus" })).is_err());
    assert_eq!(ok(&mut g, "ai_voice_set", json!({ "voice": "haiku" }))["voice"], "haiku");
}
