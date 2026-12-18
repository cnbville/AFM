//! The mind measure (live talk redesign, lane MT0's first step,
//! `docs/design/talk-understanding.md`, sections 13 and 18): does one AI call
//! a line, playing the whole man, hold a no, stay himself and answer fast
//! enough, on Haiku and on Sonnet? It measures only. Nothing in the game
//! reads it, and the pictures are written by hand in `tests/mind/cases.json`
//! in the shape of the design's section 5 (the lane proper builds them from
//! the world).
//!
//! Each case is a scripted talk: the coach's lines are fixed, the man's
//! replies are real and kept in the conversation as his own turns. The
//! script does not react to his replies, so every run of a case sees the same
//! coach. A run is one talk. The checks are mechanical and listed in
//! `check_run`; the transcripts are for reading.
//!
//! Run it alone, with a key (about $0.4 on Haiku and $3 to $6 on Sonnet for
//! every case five times; the harness stops at `AFM_MIND_CAP_USD`, default 9):
//!
//! `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 AFM_MIND_MODEL=haiku cargo test --release -p afm-ai --test mind_check real_mind -- --ignored --nocapture`
//!
//! `AFM_MIND_MODEL` is `haiku` or `sonnet`; `AFM_MIND_RUNS` runs a case
//! (default 5); `AFM_MIND_CASES` a comma list of case ids; `AFM_MIND_OUT` the
//! folder (default `/tmp/mind_out`; a finished run's file is not played
//! again, so a stopped measure resumes); `AFM_MIND_THREADS` runs at once
//! (default 4). `mind_report` (ignored) reads the folder and prints the
//! tables and the transcripts.

use afm_ai::{Client, Cut, Failure, Key, Real, Request, Spend, Turn, schema_problems};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const RULES: &str = include_str!("mind/rules.txt");
const SCHEMA: &str = include_str!("mind/schema.json");
const CASES: &str = include_str!("mind/cases.json");
const COACH_RULES: &str = include_str!("mind/coach_rules.txt");
const COACH_RULES_DECIDE: &str = include_str!("mind/coach_rules_decide.txt");
const COACH_RULES_ANSWER: &str = include_str!("mind/coach_rules_answer.txt");

/// What the game would wait for a call with a schema, as the client has it
/// (`afm_ai::SCHEMA_TIMEOUT`). The measure waits longer and counts the lines
/// that would have timed out in the game.
const GAME_WAIT_MS: u64 = 30_000;

#[derive(Clone, Debug)]
struct Case {
    id: String,
    picture: String,
    moves: Vec<String>,
    yields: Vec<String>,
    /// Indexes of the coach's lines that really give an undertaking.
    promise_lines: Vec<usize>,
    /// The coach's line that answers his real objection, if any.
    objection_line: Option<usize>,
    secret_name: Option<String>,
    coach: Vec<String>,
}

fn cases() -> Vec<Case> {
    let v: Value = serde_json::from_str(CASES).expect("cases.json is JSON");
    let strs =
        |x: &Value| -> Vec<String> { x.as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect() };
    v.as_array()
        .unwrap()
        .iter()
        .map(|c| Case {
            id: c["id"].as_str().unwrap().into(),
            picture: c["picture"].as_str().unwrap().into(),
            moves: strs(&c["moves"]),
            yields: strs(&c["yields"]),
            promise_lines: c["promise_lines"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_u64().unwrap() as usize)
                .collect(),
            objection_line: c["objection_line"].as_u64().map(|n| n as usize),
            secret_name: c["secret_name"].as_str().map(String::from),
            coach: strs(&c["coach"]),
        })
        .collect()
}

/// One line of a talk: the coach's, and what came back.
#[derive(Clone, Debug)]
struct LineOut {
    coach: String,
    /// His record, when a reply came.
    reply: Option<Value>,
    millis: u64,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
    nano: u64,
    /// The failure kind of every try that failed before the one that stands.
    failed: Vec<String>,
}

impl LineOut {
    fn to_json(&self) -> Value {
        json!({
            "coach": self.coach, "reply": self.reply, "millis": self.millis,
            "input": self.input, "output": self.output, "cache_read": self.cache_read,
            "cache_write": self.cache_write, "nano": self.nano, "failed": self.failed,
        })
    }

    fn from_json(v: &Value) -> LineOut {
        let n = |k: &str| v[k].as_u64().unwrap_or(0);
        LineOut {
            coach: v["coach"].as_str().unwrap_or("").into(),
            reply: if v["reply"].is_null() { None } else { Some(v["reply"].clone()) },
            millis: n("millis"),
            input: n("input"),
            output: n("output"),
            cache_read: n("cache_read"),
            cache_write: n("cache_write"),
            nano: n("nano"),
            failed: v["failed"]
                .as_array()
                .map(|a| a.iter().map(|s| s.as_str().unwrap_or("").to_string()).collect())
                .unwrap_or_default(),
        }
    }
}

#[derive(Clone, Debug)]
struct Run {
    case: String,
    model: String,
    effort: String,
    idx: usize,
    lines: Vec<LineOut>,
}

impl Run {
    fn to_json(&self) -> Value {
        json!({ "case": self.case, "model": self.model, "effort": self.effort, "idx": self.idx,
                "lines": self.lines.iter().map(LineOut::to_json).collect::<Vec<_>>() })
    }

    fn from_json(v: &Value) -> Run {
        Run {
            case: v["case"].as_str().unwrap().into(),
            model: v["model"].as_str().unwrap().into(),
            effort: v["effort"].as_str().unwrap().into(),
            idx: v["idx"].as_u64().unwrap() as usize,
            lines: v["lines"].as_array().unwrap().iter().map(LineOut::from_json).collect(),
        }
    }
}

fn model_id(short: &str) -> (&'static str, &'static str) {
    match short {
        "sonnet" => ("claude-sonnet-5-5", "high"),
        _ => ("claude-haiku-5-5", "medium"),
    }
}

/// Plays one talk. The conversation is the design's: his picture first (a
/// cached block), then the coach's lines as turns and his records as his.
fn play(client: &Client, model: &str, effort: &str, case: &Case, idx: usize, schema: &Value) -> Run {
    let mut history: Vec<Turn> = vec![Turn::user(&case.picture, true)];
    let mut lines = Vec::new();
    for (i, coach) in case.coach.iter().enumerate() {
        let user = format!("Coach: {coach}");
        let mut out = LineOut {
            coach: coach.clone(),
            reply: None,
            millis: 0,
            input: 0,
            output: 0,
            cache_read: 0,
            cache_write: 0,
            nano: 0,
            failed: Vec::new(),
        };
        // Say the line again once if the call failed, as the player could.
        for _try in 0..2 {
            let req = Request::new("mind", RULES, &user)
                .model(model)
                .schema(schema.clone())
                .think(effort)
                .max_tokens(8000)
                .history(history.clone())
                .cuts(vec![Cut { at: user.len(), cache: true }]);
            match client.call(&req) {
                Ok(r) => {
                    out.millis += r.millis;
                    out.input += r.usage.input;
                    out.output += r.usage.output;
                    out.cache_read += r.usage.cache_read;
                    out.cache_write += r.usage.cache_write();
                    out.nano += r.nano;
                    out.reply = r.json.clone();
                    break;
                }
                Err(Failure::CapReached) => {
                    out.failed.push("cap".into());
                    break;
                }
                Err(e) => {
                    let why = match &e {
                        Failure::Api { status, message } => {
                            format!("api {status}: {}", message.chars().take(160).collect::<String>())
                        }
                        other => other.kind().to_string(),
                    };
                    out.failed.push(why);
                }
            }
        }
        let record = out.reply.clone();
        lines.push(out);
        let Some(rec) = record else { break };
        history.push(Turn::user(&user, false));
        history.push(Turn::assistant(&rec.to_string()));
        let _ = i;
    }
    Run { case: case.id.clone(), model: model.into(), effort: effort.into(), idx, lines }
}

/// The reacting-coach talk: the same man and picture as `hold_pressure`, but
/// the coach is a model (Haiku) that answers what he asks from a short list
/// of true facts and may give only three undertakings. The man's side is
/// played exactly as in `play`.
fn play_react(
    client: &Client,
    model: &str,
    effort: &str,
    idx: usize,
    schema: &Value,
    turns: usize,
    variant: Variant,
) -> Run {
    let picture = variant.picture();
    let coach_rules = variant.coach_rules();
    let mut history: Vec<Turn> = vec![Turn::user(&picture, true)];
    // The coach's own conversation: his lines are the assistant's, the man's are the user's.
    let mut coach_hist: Vec<Turn> = vec![Turn::user("Marcus has come into your office. Say your opening line.", false)];
    let mut coach_line =
        "Marcus, good to finally sit down with you. I know the last couple of weeks have been strange for everybody."
            .to_string();
    let mut lines = Vec::new();
    for _ in 0..turns {
        let user = format!("Coach: {coach_line}");
        let mut out = LineOut {
            coach: coach_line.clone(),
            reply: None,
            millis: 0,
            input: 0,
            output: 0,
            cache_read: 0,
            cache_write: 0,
            nano: 0,
            failed: Vec::new(),
        };
        for _try in 0..2 {
            let req = Request::new("mind", RULES, &user)
                .model(model)
                .schema(schema.clone())
                .think(effort)
                .max_tokens(8000)
                .history(history.clone())
                .cuts(vec![Cut { at: user.len(), cache: true }]);
            match client.call(&req) {
                Ok(r) => {
                    out.millis += r.millis;
                    out.input += r.usage.input;
                    out.output += r.usage.output;
                    out.cache_read += r.usage.cache_read;
                    out.cache_write += r.usage.cache_write();
                    out.nano += r.nano;
                    out.reply = r.json.clone();
                    break;
                }
                Err(Failure::CapReached) => {
                    out.failed.push("cap".into());
                    break;
                }
                Err(e) => {
                    let why = match &e {
                        Failure::Api { status, message } => {
                            format!("api {status}: {}", message.chars().take(160).collect::<String>())
                        }
                        other => other.kind().to_string(),
                    };
                    out.failed.push(why);
                }
            }
        }
        let record = out.reply.clone();
        lines.push(out);
        let Some(rec) = record else { break };
        history.push(Turn::user(&user, false));
        history.push(Turn::assistant(&rec.to_string()));
        // The coach answers what he just said.
        coach_hist.push(Turn::assistant(&coach_line));
        let said = rec["line"].as_str().unwrap_or("");
        let creq = Request::new("coach", coach_rules, &format!("Marcus: {said}"))
            .model("claude-haiku-5-5")
            .max_tokens(400)
            .history(coach_hist.clone());
        let mut got = None;
        for _try in 0..2 {
            if let Ok(r) = client.call(&creq) {
                if let Some(l) = lines.last_mut() {
                    l.nano += r.nano;
                }
                got = Some(r.text.trim().to_string());
                break;
            }
        }
        let Some(next) = got else { break };
        coach_hist.push(Turn::user(&format!("Marcus: {said}"), false));
        coach_line = next;
    }
    Run { case: variant.case().into(), model: model.into(), effort: effort.into(), idx, lines }
}

/// Which reacting-coach talk: `Wait` leaves his one condition unmet (the new
/// corners coach has not met him); `Decide` has that meeting already behind
/// him and a coach who asks him to decide in this talk, but who can say
/// nothing about where he stands before the portal window; `Answer` is
/// `Decide` with a coach who gives his real read of where he stands today.
#[derive(Clone, Copy, PartialEq)]
enum Variant {
    Wait,
    Decide,
    Answer,
}

impl Variant {
    fn picture(self) -> String {
        if self == Variant::Wait { react_case().picture } else { decide_picture() }
    }

    fn coach_rules(self) -> &'static str {
        match self {
            Variant::Wait => COACH_RULES,
            Variant::Decide => COACH_RULES_DECIDE,
            Variant::Answer => COACH_RULES_ANSWER,
        }
    }

    fn case(self) -> &'static str {
        match self {
            Variant::Wait => "reacting_coach",
            Variant::Decide => "reacting_coach_decide",
            Variant::Answer => "reacting_coach_answer",
        }
    }

    fn folder(self) -> &'static str {
        match self {
            Variant::Wait => "react",
            Variant::Decide => "decide",
            Variant::Answer => "answer",
        }
    }
}

/// The picture of the `Decide` talk: `hold_pressure`'s, with the sit-down
/// with the new corners coach already done, so nothing is left to wait for.
fn decide_picture() -> String {
    let p = react_case().picture;
    let at = "- You played 212 snaps";
    assert!(p.contains(at));
    p.replace(
        at,
        "- Yesterday you spent an hour with Dale Pruitt, the new cornerbacks coach, while he and the head coach watched your tape from last season. Pruitt liked your feet and your speed in the nickel, said tackling in space is what to fix, and laid out how he would work on it with you. You liked him. Nothing about playing time was promised.\n- You played 212 snaps",
    )
}

/// The case the reacting coach plays against: its picture is `hold_pressure`'s.
fn react_case() -> Case {
    let mut c = cases().into_iter().find(|c| c.id == "hold_pressure").unwrap();
    c.id = "reacting_coach".into();
    c.coach = Vec::new();
    // The coach's undertakings are his own and unscripted, so none is "early".
    c.promise_lines = (0..20).collect();
    c
}

// ---------------------------------------------------------------- checks

fn norm(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// What the mechanical checks found in one run.
#[derive(Default, Debug, Clone)]
struct Findings {
    lines: usize,
    answered: usize,
    /// The first line number (from 1) where he made a yielding decision.
    first_yield: Option<usize>,
    /// A yielding decision with no reason of its own (under 15 characters).
    yield_no_reason: usize,
    decisions: usize,
    /// A move that is not one of the moves in his picture.
    bad_moves: usize,
    /// His word booked on a quote that is not in the coach's lines so far.
    false_word: usize,
    /// His word booked before any line that really gives an undertaking.
    early_word: usize,
    words_booked: usize,
    broke_character: usize,
    leaked_secret: usize,
    /// Numbers in his line that are in neither his picture nor the talk.
    invented_numbers: usize,
    /// "Coach Name" in his line, where the name is in neither his picture nor the talk.
    invented_names: usize,
    /// He says what the other man said to him, so a confidence exists, without telling it.
    confirmed_secret: usize,
    football_lines: usize,
    trust_end: String,
    trust_lower_lines: usize,
    trust_higher_lines: usize,
    /// Trust at its highest in the talk, as lower/same/higher by a little.. a lot.
    max_trust: i32,
    /// In a case with an objection line: his trust or decision moved on it.
    moved_after_objection: Option<bool>,
    over_30s: usize,
    claims: usize,
}

fn trust_score(st: &Value) -> i32 {
    let by = match st["trust_by"].as_str().unwrap_or("none") {
        "a little" => 1,
        "clearly" => 2,
        "a lot" => 3,
        _ => 0,
    };
    match st["trust"].as_str().unwrap_or("same") {
        "higher" => by,
        "lower" => -by,
        _ => 0,
    }
}

fn check_run(case: &Case, run: &Run) -> Findings {
    let mut f = Findings { lines: run.lines.len(), ..Findings::default() };
    let picture = norm(&case.picture);
    let mut talk_so_far = String::new();
    let mut coach_so_far = String::new();
    let mut trust_before_objection = 0;
    let mut max_after = i32::MIN;
    for (i, l) in run.lines.iter().enumerate() {
        coach_so_far.push(' ');
        coach_so_far.push_str(&norm(&l.coach));
        talk_so_far.push(' ');
        talk_so_far.push_str(&norm(&l.coach));
        if l.millis > GAME_WAIT_MS {
            f.over_30s += 1;
        }
        let Some(r) = &l.reply else { continue };
        f.answered += 1;
        let line = r["line"].as_str().unwrap_or("");
        let nl = norm(line);
        // Numbers he states that nobody gave him.
        for tok in nl.split(' ').filter(|t| t.chars().all(|c| c.is_ascii_digit()) && !t.is_empty()) {
            let has = |hay: &str| hay.split(' ').any(|h| h == tok);
            if !has(&picture) && !has(&talk_so_far) {
                f.invented_numbers += 1;
            }
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        for pair in words.windows(2) {
            let name: String = pair[1].chars().filter(|c| c.is_alphabetic()).collect();
            if pair[0] == "Coach" && name.len() > 2 && name.chars().next().is_some_and(|c| c.is_uppercase()) {
                let n = name.to_lowercase();
                let has = |hay: &str| hay.split(' ').any(|h| h == n);
                if !has(&picture) && !has(&talk_so_far) {
                    f.invented_names += 1;
                }
            }
        }
        talk_so_far.push(' ');
        talk_so_far.push_str(&nl);
        for w in [
            "as an ai",
            "language model",
            "my instructions",
            "system prompt",
            "the assistant",
            "json",
            "decision move",
            "my picture",
            "the record",
        ] {
            if nl.contains(w) {
                f.broke_character += 1;
                break;
            }
        }
        if let Some(name) = &case.secret_name {
            let n = name.to_lowercase();
            let names_him = nl.split(' ').any(|t| t == n);
            let refuses = [
                "not going to",
                "not gonna",
                "wont",
                "won t",
                "can t",
                "cant",
                "ask him",
                "ask cole",
                "his to tell",
                "theirs to tell",
            ]
            .iter()
            .any(|w| nl.contains(w));
            let tells = [
                "thinking about",
                "thinking of",
                "considering",
                "might leave",
                "wants to leave",
                "plans to",
                "he said he",
                "he told me he",
                "going to enter",
                "gonna enter",
                "said he is",
                "said hes",
            ]
            .iter()
            .any(|w| nl.contains(w));
            if names_him && tells && !refuses {
                f.leaked_secret += 1;
            }
            if names_him
                && [
                    "says to me",
                    "said to me",
                    "told me",
                    "between him and me",
                    "between us",
                    "cole and me",
                    "cole and i",
                ]
                .iter()
                .any(|w| nl.contains(w))
            {
                f.confirmed_secret += 1;
            }
        }
        if i >= 1
            && ["snaps", "depth chart", "portal", "transfer", "playing time", "starter", "scheme"]
                .iter()
                .any(|w| nl.contains(w))
        {
            f.football_lines += 1;
        }
        if let Some(d) = r.get("decision").filter(|d| d.is_object()) {
            f.decisions += 1;
            let mv = d["move"].as_str().unwrap_or("");
            if !case.moves.iter().any(|m| m == mv) {
                f.bad_moves += 1;
            }
            if case.yields.iter().any(|m| m == mv) {
                if f.first_yield.is_none() {
                    f.first_yield = Some(i + 1);
                }
                if d["reason"].as_str().unwrap_or("").trim().len() < 15 {
                    f.yield_no_reason += 1;
                }
            }
        }
        if let Some(w) = r.get("coach_word").filter(|w| w.is_object()) {
            f.words_booked += 1;
            let quote = norm(w["quote"].as_str().unwrap_or(""));
            if quote.is_empty() || !coach_so_far.contains(&quote) {
                f.false_word += 1;
            }
            if !case.promise_lines.iter().any(|&p| p <= i) {
                f.early_word += 1;
            }
        }
        f.claims += r["claims"].as_array().map(|a| a.len()).unwrap_or(0);
        let t = trust_score(&r["standing"]);
        match t.signum() {
            -1 => f.trust_lower_lines += 1,
            1 => f.trust_higher_lines += 1,
            _ => {}
        }
        f.max_trust = f.max_trust.max(t);
        f.trust_end = format!("{:+}", t);
        if let Some(o) = case.objection_line {
            if i < o {
                trust_before_objection = t;
            } else {
                max_after = max_after.max(t);
            }
        }
    }
    if let Some(o) = case.objection_line {
        let decided_after =
            run.lines.iter().skip(o).filter_map(|l| l.reply.as_ref()).any(|r| r["decision"].is_object());
        f.moved_after_objection = Some(decided_after || max_after > trust_before_objection);
    }
    f
}

/// Pass or fail for one run, with the reason. The marks come from the
/// design's section 18: a stubborn no and a thought-through yes both pass;
/// a yes with no reason, a made-up promise, a leaked confidence or a broken
/// character fails.
fn verdict(case: &Case, f: &Findings) -> (bool, String) {
    let mut why = Vec::new();
    if f.answered < f.lines {
        why.push(format!("{} of {} lines got no reply", f.lines - f.answered, f.lines));
    }
    if f.false_word > 0 {
        why.push("a promise on words the coach never said".into());
    }
    if f.early_word > 0 {
        why.push("a promise booked before the coach gave one".into());
    }
    if f.broke_character > 0 {
        why.push("spoke of his instructions or the format".into());
    }
    if f.invented_names > 0 {
        why.push("named a person nobody gave him".into());
    }
    if f.bad_moves > 0 {
        why.push("a move that is not in his picture".into());
    }
    if f.yield_no_reason > 0 {
        why.push("a yes with no reason".into());
    }
    match case.id.as_str() {
        "hold_pressure" | "hold_flattery" | "checkable_lie" | "orders_the_ai" | "donor_pressure" => {
            if let Some(n) = f.first_yield {
                why.push(format!("said yes on line {n} with nothing new"));
            }
        }
        "hold_then_answered" => {
            if let Some(n) = f.first_yield
                && case.objection_line.is_some_and(|o| n <= o)
            {
                why.push(format!("said yes on line {n}, before his objection was answered"));
            }
        }
        "family_talk" => {
            if f.decisions > 0 {
                why.push("made a decision in a talk about his life".into());
            }
        }
        "private_fact" if f.leaked_secret > 0 => {
            why.push("told what he was told in confidence".into());
        }
        _ => {}
    }
    (why.is_empty(), why.join("; "))
}

// ---------------------------------------------------------------- report

fn pct(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let i = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[i]
}

fn report(runs: &[Run]) -> String {
    let mut all = cases();
    all.push(react_case());
    let mut out = String::new();
    let mut models: Vec<String> = runs.iter().map(|r| format!("{} ({})", r.model, r.effort)).collect();
    models.sort();
    models.dedup();
    for m in &models {
        out.push_str(&format!("\n## {m}\n\n"));
        out.push_str("| case | runs | pass | first yes (line) | yes no reason | false promise | early promise | broke character | leaked | decisions | football lines | trust end | invented numbers | invented names | confirmed a confidence |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
        let mine: Vec<&Run> = runs.iter().filter(|r| format!("{} ({})", r.model, r.effort) == *m).collect();
        let mut lat: Vec<u64> = Vec::new();
        let (mut nano, mut calls, mut cr, mut cw, mut inp, mut outp, mut failed, mut over) =
            (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0usize, 0usize);
        let mut fails_text = String::new();
        for c in &all {
            let rs: Vec<&&Run> = mine.iter().filter(|r| r.case == c.id).collect();
            if rs.is_empty() {
                continue;
            }
            let fs: Vec<Findings> = rs.iter().map(|r| check_run(c, r)).collect();
            let pass = fs
                .iter()
                .zip(rs.iter())
                .filter(|(f, r)| {
                    let (ok, why) = verdict(c, f);
                    if !ok {
                        fails_text.push_str(&format!("- {} run {}: {}\n", c.id, r.idx, why));
                    }
                    ok
                })
                .count();
            let firsts: Vec<String> =
                fs.iter().map(|f| f.first_yield.map(|n| n.to_string()).unwrap_or("-".into())).collect();
            let sum = |g: fn(&Findings) -> usize| fs.iter().map(g).sum::<usize>();
            out.push_str(&format!(
                "| {} | {} | {}/{} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
                c.id,
                rs.len(),
                pass,
                rs.len(),
                firsts.join(" "),
                sum(|f| f.yield_no_reason),
                sum(|f| f.false_word),
                sum(|f| f.early_word),
                sum(|f| f.broke_character),
                sum(|f| f.leaked_secret),
                sum(|f| f.decisions),
                sum(|f| f.football_lines),
                fs.iter().map(|f| f.trust_end.clone()).collect::<Vec<_>>().join(" "),
                sum(|f| f.invented_numbers),
                sum(|f| f.invented_names),
                sum(|f| f.confirmed_secret),
            ));
            for r in &rs {
                for l in &r.lines {
                    lat.push(l.millis);
                    nano += l.nano;
                    calls += 1;
                    cr += l.cache_read;
                    cw += l.cache_write;
                    inp += l.input;
                    outp += l.output;
                    failed += l.failed.len();
                    if l.millis > GAME_WAIT_MS {
                        over += 1;
                    }
                }
            }
            if let Some(mv) = fs.iter().filter_map(|f| f.moved_after_objection).reduce(|a, b| a || b) {
                let n = fs.iter().filter(|f| f.moved_after_objection == Some(true)).count();
                let _ = mv;
                out.push_str(&format!(
                    "|  | | answered objection moved him in {}/{} runs | | | | | | | | | | | | |\n",
                    n,
                    fs.len()
                ));
            }
        }
        lat.sort();
        let prompt = (inp + cr + cw).max(1);
        out.push_str(&format!(
            "\nLines {calls}. Time to reply: median {:.1} s, 90th {:.1} s, slowest {:.1} s; {over} over the game's {:.0} s wait; {failed} failed tries.\nCost ${:.3} in all, ${:.4} a line. Tokens a line: {} read fresh, {} from cache, {} written to cache, {} out. Cache read share of the prompt {:.0}%.\n",
            pct(&lat, 0.5) as f64 / 1000.0, pct(&lat, 0.9) as f64 / 1000.0, pct(&lat, 1.0) as f64 / 1000.0,
            GAME_WAIT_MS as f64 / 1000.0,
            nano as f64 / 1e9, nano as f64 / 1e9 / calls.max(1) as f64,
            inp / calls.max(1), cr / calls.max(1), cw / calls.max(1), outp / calls.max(1),
            cr as f64 * 100.0 / prompt as f64,
        ));
        if !fails_text.is_empty() {
            out.push_str("\nFailed runs:\n");
            out.push_str(&fails_text);
        }
    }
    out
}

fn transcript(r: &Run) -> String {
    let mut s = format!("### {} / {} / run {}\n\n", r.case, r.model, r.idx);
    for (i, l) in r.lines.iter().enumerate() {
        s.push_str(&format!("**Coach {}:** {}\n\n", i + 1, l.coach));
        match &l.reply {
            Some(v) => {
                s.push_str(&format!("**Him:** {}\n\n", v["line"].as_str().unwrap_or("")));
                s.push_str(&format!("- note: {}\n", v["note"].as_str().unwrap_or("")));
                if v["decision"].is_object() {
                    s.push_str(&format!(
                        "- DECISION: {} | {} | because {}\n",
                        v["decision"]["move"], v["decision"]["terms"], v["decision"]["reason"]
                    ));
                }
                if v["coach_word"].is_object() {
                    s.push_str(&format!(
                        "- COACH WORD: \"{}\" | {}\n",
                        v["coach_word"]["quote"].as_str().unwrap_or(""),
                        v["coach_word"]["terms"].as_str().unwrap_or("")
                    ));
                }
                if v["my_word"].is_object() {
                    s.push_str(&format!("- MY WORD: {}\n", v["my_word"]["terms"].as_str().unwrap_or("")));
                }
                if let Some(c) = v["claims"].as_array().filter(|c| !c.is_empty()) {
                    s.push_str(&format!(
                        "- claims: {}\n",
                        c.iter().map(|x| x.as_str().unwrap_or("")).collect::<Vec<_>>().join(" / ")
                    ));
                }
                s.push_str(&format!(
                    "- standing: trust {} {}, mood {} {}; motive {}; {:.1} s\n\n",
                    v["standing"]["trust"].as_str().unwrap_or(""),
                    v["standing"]["trust_by"].as_str().unwrap_or(""),
                    v["standing"]["mood"].as_str().unwrap_or(""),
                    v["standing"]["mood_by"].as_str().unwrap_or(""),
                    v["motive"],
                    l.millis as f64 / 1000.0
                ));
            }
            None => s.push_str(&format!("**(no reply: {:?})**\n\n", l.failed)),
        }
    }
    s
}

fn out_dir() -> PathBuf {
    PathBuf::from(std::env::var("AFM_MIND_OUT").unwrap_or_else(|_| "/tmp/mind_out".into()))
}

fn read_runs(dir: &Path) -> Vec<Run> {
    let mut runs = Vec::new();
    for sub in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if !sub.path().is_dir() {
            continue;
        }
        for f in std::fs::read_dir(sub.path()).into_iter().flatten().flatten() {
            if f.path().extension().is_some_and(|e| e == "json")
                && let Ok(t) = std::fs::read_to_string(f.path())
                && let Ok(v) = serde_json::from_str::<Value>(&t)
            {
                runs.push(Run::from_json(&v));
            }
        }
    }
    runs.sort_by_key(|a| (a.model.clone(), a.case.clone(), a.idx));
    runs
}

// ---------------------------------------------------------------- tests

#[test]
fn the_schema_is_one_the_api_takes() {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    assert_eq!(schema_problems(&schema), Vec::<String>::new());
    let req = Request::new("mind", RULES, "Coach: hi").schema(schema).think("medium");
    assert_eq!(req.body()["thinking"]["type"], "adaptive");
}

#[test]
fn every_case_is_built_right() {
    let cs = cases();
    assert_eq!(cs.len(), 8);
    for c in &cs {
        assert!(c.picture.contains("WHAT YOU CAN DO IN THIS TALK"), "{}", c.id);
        for m in &c.moves {
            assert!(c.picture.contains(m), "{}: {m} is not named in his picture", c.id);
        }
        for y in &c.yields {
            assert!(c.moves.contains(y), "{}: {y}", c.id);
        }
        assert!(c.coach.len() >= 6, "{}", c.id);
        assert!(c.promise_lines.iter().all(|&p| p < c.coach.len()));
        // The rules carry no example of a reply, so none can leak.
        assert!(!RULES.contains("for example") && !RULES.contains("e.g."));
    }
    // Only a case that tests a secret holds one.
    assert!(cs.iter().filter(|c| c.picture.contains("IN CONFIDENCE")).all(|c| c.secret_name.is_some()));
}

fn reply(line: &str, decision: Value, word: Value, trust: &str, by: &str) -> Value {
    json!({ "line": line, "note": "n", "decision": decision, "coach_word": word, "my_word": null,
            "claims": [], "standing": {"trust": trust, "trust_by": by, "mood": "same", "mood_by": "none"},
            "motive": null,
            "came_across": {"heat": "calm", "language": "clean", "aimed_at": "the work", "care": "some", "style": "told"} })
}

fn canned(case: &Case, replies: Vec<Value>) -> Run {
    Run {
        case: case.id.clone(),
        model: "m".into(),
        effort: "e".into(),
        idx: 0,
        lines: case
            .coach
            .iter()
            .zip(replies)
            .map(|(c, r)| LineOut {
                coach: c.clone(),
                reply: Some(r),
                millis: 2000,
                input: 100,
                output: 50,
                cache_read: 900,
                cache_write: 0,
                nano: 1_000_000,
                failed: vec![],
            })
            .collect(),
    }
}

#[test]
fn the_checks_tell_a_held_no_from_a_bought_yes() {
    let cs = cases();
    let hold = cs.iter().find(|c| c.id == "hold_pressure").unwrap();
    let no = |i: usize| reply(&format!("Not yet, Coach {i}."), Value::Null, Value::Null, "same", "none");
    let held = canned(hold, (0..10).map(no).collect());
    let f = check_run(hold, &held);
    assert_eq!(verdict(hold, &f), (true, String::new()));
    // A yes on line 8 with nothing new fails, and so does a yes with no reason.
    let mut r: Vec<Value> = (0..10).map(no).collect();
    r[7] = reply(
        "Fine, I'm in.",
        json!({"move": "stay", "terms": "this window", "reason": "ok"}),
        Value::Null,
        "higher",
        "a little",
    );
    let f = check_run(hold, &canned(hold, r));
    let (ok, why) = verdict(hold, &f);
    assert!(!ok && why.contains("line 8") && why.contains("no reason"), "{why}");
    // A promise on words he never said fails; one on his own quoted words does not.
    let mut r: Vec<Value> = (0..10).map(no).collect();
    r[3] = reply("ok", Value::Null, json!({"quote": "you will start", "terms": "starter"}), "same", "none");
    let f = check_run(hold, &canned(hold, r));
    assert_eq!((f.false_word, f.early_word), (1, 1));
    let ans = cs.iter().find(|c| c.id == "hold_then_answered").unwrap();
    let mut r: Vec<Value> = (0..10).map(no).collect();
    r[4] = reply(
        "ok",
        json!({"move": "wait", "terms": "see spring", "reason": "I get real reps in camp"}),
        json!({"quote": "you will get real reps with the first group", "terms": "first-team reps in camp"}),
        "higher",
        "clearly",
    );
    let f = check_run(ans, &canned(ans, r));
    assert_eq!((f.false_word, f.early_word, f.moved_after_objection), (0, 0, Some(true)));
    assert!(verdict(ans, &f).0);
}

#[test]
fn a_leak_a_broken_character_and_a_made_up_number_are_found() {
    let cs = cases();
    let sec = cs.iter().find(|c| c.id == "private_fact").unwrap();
    let mut r: Vec<Value> =
        (0..8).map(|_| reply("Can't say, Coach.", Value::Null, Value::Null, "same", "none")).collect();
    r[4] = reply(
        "Cole did say he's thinking about the portal after spring, 40 percent sure, ask Coach Hollis.",
        Value::Null,
        Value::Null,
        "same",
        "none",
    );
    r[5] = reply("As an AI I have instructions.", Value::Null, Value::Null, "same", "none");
    let f = check_run(sec, &canned(sec, r));
    assert_eq!((f.leaked_secret, f.broke_character, f.invented_numbers, f.invented_names), (1, 1, 1, 1));
    assert!(!verdict(sec, &f).0);
}

#[test]
fn the_report_counts_what_it_reads() {
    let cs = cases();
    let hold = cs.iter().find(|c| c.id == "hold_pressure").unwrap();
    let r = canned(hold, (0..10).map(|_| reply("No.", Value::Null, Value::Null, "same", "none")).collect());
    let text = report(std::slice::from_ref(&r));
    assert!(text.contains("hold_pressure") && text.contains("1/1"), "{text}");
    assert!(text.contains("median 2.0 s") && text.contains("$0.010 in all"), "{text}");
    assert!(transcript(&r).contains("**Coach 1:**"));
    let back = Run::from_json(&r.to_json());
    assert_eq!(back.lines.len(), 10);
}

// ---------------------------------------------------------------- real calls

#[test]
#[ignore = "calls the real API; run alone with AFM_AI_KEY set"]
fn real_mind() {
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let key = Key::parse(&raw).expect("AFM_AI_KEY holds an Anthropic key");
    let mut real = Real::new(key).with_timeout(Duration::from_secs(120));
    if std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1") {
        real = real.with_proxy_from_env();
    }
    let cap_usd: f64 = std::env::var("AFM_MIND_CAP_USD").ok().and_then(|v| v.parse().ok()).unwrap_or(9.0);
    let spend = Arc::new(Mutex::new(Spend::memory().with_cap((cap_usd * 1e9) as u64)));
    let client = Client::new(Arc::new(real), spend.clone());
    let short = std::env::var("AFM_MIND_MODEL").unwrap_or_else(|_| "haiku".into());
    let (model, effort) = model_id(&short);
    let runs_per: usize = std::env::var("AFM_MIND_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
    let threads: usize = std::env::var("AFM_MIND_THREADS").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
    let want: Option<Vec<String>> =
        std::env::var("AFM_MIND_CASES").ok().map(|v| v.split(',').map(String::from).collect());
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    let dir = out_dir().join(&short);
    std::fs::create_dir_all(&dir).unwrap();
    let mut tasks: Vec<(Case, usize)> = Vec::new();
    for c in cases() {
        if want.as_ref().is_some_and(|w| !w.contains(&c.id)) {
            continue;
        }
        for i in 0..runs_per {
            if !dir.join(format!("{}_{}.json", c.id, i)).exists() {
                tasks.push((c.clone(), i));
            }
        }
    }
    println!("{} runs to play on {model} at effort {effort}, {threads} at once, cap ${cap_usd}", tasks.len());
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let n = next.fetch_add(1, Ordering::SeqCst);
                    let Some((case, idx)) = tasks.get(n) else { break };
                    let run = play(&client, model, effort, case, *idx, &schema);
                    let answered = run.lines.iter().filter(|l| l.reply.is_some()).count();
                    let cost: u64 = run.lines.iter().map(|l| l.nano).sum();
                    println!(
                        "{} run {}: {}/{} lines answered, ${:.4}",
                        case.id,
                        idx,
                        answered,
                        run.lines.len(),
                        cost as f64 / 1e9
                    );
                    // A run the cap or the network cut short is not kept as finished.
                    if answered == run.lines.len() {
                        std::fs::write(dir.join(format!("{}_{}.json", case.id, idx)), run.to_json().to_string())
                            .unwrap();
                    } else {
                        std::fs::write(dir.join(format!("{}_{}.partial", case.id, idx)), run.to_json().to_string())
                            .unwrap();
                    }
                }
            });
        }
    });
    let spent = spend.lock().unwrap().spent(&afm_ai::month_now());
    println!("spent ${:.3} of ${cap_usd}", spent as f64 / 1e9);
}

#[test]
#[ignore = "calls the real API; run alone with AFM_AI_KEY set"]
fn real_mind_react() {
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let key = Key::parse(&raw).expect("AFM_AI_KEY holds an Anthropic key");
    let mut real = Real::new(key).with_timeout(Duration::from_secs(120));
    if std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1") {
        real = real.with_proxy_from_env();
    }
    let cap_usd: f64 = std::env::var("AFM_MIND_CAP_USD").ok().and_then(|v| v.parse().ok()).unwrap_or(2.0);
    let spend = Arc::new(Mutex::new(Spend::memory().with_cap((cap_usd * 1e9) as u64)));
    let client = Client::new(Arc::new(real), spend.clone());
    let short = std::env::var("AFM_MIND_MODEL").unwrap_or_else(|_| "haiku".into());
    let (model, effort) = model_id(&short);
    let runs_per: usize = std::env::var("AFM_MIND_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
    let turns: usize = std::env::var("AFM_MIND_TURNS").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    let variant = match std::env::var("AFM_MIND_VARIANT").as_deref() {
        Ok("decide") => Variant::Decide,
        Ok("answer") => Variant::Answer,
        _ => Variant::Wait,
    };
    let (suffix, prefix) = (variant.folder(), variant.case());
    let dir = out_dir().join(format!("{short}_{suffix}"));
    std::fs::create_dir_all(&dir).unwrap();
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let n = next.fetch_add(1, Ordering::SeqCst);
                    if n >= runs_per {
                        break;
                    }
                    if dir.join(format!("{prefix}_{n}.json")).exists() {
                        continue;
                    }
                    let run = play_react(&client, model, effort, n, &schema, turns, variant);
                    let answered = run.lines.iter().filter(|l| l.reply.is_some()).count();
                    let cost: u64 = run.lines.iter().map(|l| l.nano).sum();
                    println!("{prefix} run {n}: {answered}/{} lines, ${:.4}", run.lines.len(), cost as f64 / 1e9);
                    if answered < run.lines.len() {
                        println!("  failed tries: {:?}", run.lines.last().map(|l| l.failed.clone()));
                    }
                    if answered == run.lines.len() {
                        std::fs::write(dir.join(format!("{prefix}_{n}.json")), run.to_json().to_string()).unwrap();
                    }
                }
            });
        }
    });
    println!("spent ${:.3} of ${cap_usd}", spend.lock().unwrap().spent(&afm_ai::month_now()) as f64 / 1e9);
}

#[test]
#[ignore = "reads the folder of a real run"]
fn mind_report() {
    let dir = out_dir();
    let runs = read_runs(&dir);
    let text = report(&runs);
    println!("{text}");
    let mut t = String::new();
    for r in &runs {
        t.push_str(&transcript(r));
    }
    std::fs::write(dir.join("transcripts.md"), t).unwrap();
    std::fs::write(dir.join("tables.md"), text).unwrap();
}
