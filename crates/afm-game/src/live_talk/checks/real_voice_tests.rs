//! The voice's checks on the real model, for a thread with a key: every
//! voice bait through `ai_checks {only: "voice"}` on the model in
//! `AFM_CHECK_MODEL` (Sonnet 5.5 when empty), then the rows, the misses,
//! the cost and the tokens the calls read fresh, from the cache and wrote
//! to it, and with `AFM_CHECK_SHOW` the replies to the lines that start
//! with its words. `AFM_VOICE_THINK` (low, medium, off) puts that think on
//! every voice call in place of the model's own (`voice::think_for`), to
//! measure one against the other. About 5 cents on Sonnet. Ignored, so CI
//! never runs it:
//! `AFM_AI_KEY="$AFM_LINEBANK_KEY" cargo test -p afm-game --lib real_voice_checks -- --ignored --nocapture`

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use afm_ai::{Failure, Key, Model, Real, Reply, Request, Usage};
use serde_json::{Value, json};

use crate::Game;

/// The real model, its usage added up.
struct Counted {
    real: Real,
    usage: Mutex<(u32, Usage, u64)>,
}

impl Model for Counted {
    fn call(&self, req: &Request) -> Result<Reply, Failure> {
        let req = &think_as_asked(req);
        let r = self.real.call(req);
        // `AFM_CHECK_SHOW`: the replies to the lines that hold these words.
        let show = std::env::var("AFM_CHECK_SHOW").unwrap_or_default();
        if !show.is_empty() && req.user.contains(&format!("<coach_line>{show}")) {
            println!("SHOW {show} -> {}", r.as_ref().map(|x| x.text.clone()).unwrap_or_default());
        }
        if let Ok(x) = &r {
            let mut u = self.usage.lock().unwrap();
            u.0 += 1;
            u.1.input += x.usage.input;
            u.1.output += x.usage.output;
            u.1.cache_read += x.usage.cache_read;
            u.1.cache_write_5m += x.usage.cache_write_5m;
            u.1.cache_write_1h += x.usage.cache_write_1h;
            u.2 += afm_ai::Price::of(&req.model).map_or(0, |p| p.cost(&x.usage));
        }
        r
    }
}

/// The voice call with `AFM_VOICE_THINK`'s think in place of its own, when
/// it's set; every other call as it is.
pub(crate) fn think_as_asked(req: &Request) -> Request {
    let mut req = req.clone();
    let think = std::env::var("AFM_VOICE_THINK").unwrap_or_default();
    if !think.is_empty() && req.label == crate::live_talk::persona::voice::VOICE {
        req.think = (think != "off").then_some(think);
    }
    req
}

#[test]
#[ignore = "calls the real API; run alone with AFM_AI_KEY set"]
fn real_voice_checks() {
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let model = std::env::var("AFM_CHECK_MODEL").ok().filter(|m| !m.is_empty());
    let model = model.unwrap_or_else(|| "claude-sonnet-5-5".into());
    let real = Real::new(Key::parse(&raw).expect("an Anthropic key"))
        .with_timeout(Duration::from_secs(90))
        .with_proxy_from_env();
    let counted = Arc::new(Counted { real, usage: Mutex::new((0, Usage::default(), 0)) });
    let home = std::env::temp_dir().join(format!("afm-real-voice-checks-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    let mut g = Game::new(home);
    g.ai.use_real_for_tests(counted.clone());
    let t = g.call("ai_checks", &json!({ "only": "voice", "model": model })).unwrap()["ticket"].as_u64().unwrap();
    let start = Instant::now();
    let v: Value = loop {
        let v = g.call("ai_poll", &json!({ "ticket": t })).unwrap();
        if v["state"] != "wait" || start.elapsed() > Duration::from_secs(1800) {
            break v;
        }
        std::thread::sleep(Duration::from_millis(200));
    };
    println!("model {}, state {}", model, v["state"]);
    let done = if v["result"].is_object() { &v["result"] } else { &v };
    for r in done["rows"].as_array().cloned().unwrap_or_default() {
        println!(
            "ROW {} {}/{} (bar {}) cost {} s {}",
            r["name"], r["score"], r["of"], r["bar"], r["cost"], r["seconds"]
        );
    }
    for m in done["misses"].as_array().cloned().unwrap_or_default() {
        println!("MISS [{}] {} -- {}", m["set"], m["text"], m["why"]);
    }
    println!("calls {} cost {} seconds {}", done["calls"], done["cost"], done["seconds"]);
    let (n, u, nano) = *counted.usage.lock().unwrap();
    println!(
        "USAGE {n} calls: fresh input {}, cache read {}, cache write {}, output {}; ${:.4} ({:.5} a call)",
        u.input,
        u.cache_read,
        u.cache_write(),
        u.output,
        nano as f64 / 1e9,
        nano as f64 / 1e9 / f64::from(n.max(1))
    );
}
