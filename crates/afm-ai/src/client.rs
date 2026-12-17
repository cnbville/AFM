//! The request and reply types, the `Model` trait and the real client.
//!
//! The real client sends one POST to `/v1/messages` on `ureq`, with the
//! model's fixed rules cached, thinking off unless the call asks for it
//! (`Request::think`) and, when the caller gives a schema, structured
//! output. The whole call, connecting and reading the answer included, is
//! cut off after `TIMEOUT` (`SCHEMA_TIMEOUT` with a schema). The key is
//! read only here, and nothing here prints it.

use std::fmt;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// Where the API is. Written out on purpose: thread machines set
/// `ANTHROPIC_BASE_URL`, and the game must never read it.
pub const BASE_URL: &str = "https://api.anthropic.com";

/// The model the game's live talks use (Cain 2026-11-07: "Haiku is fine",
/// Claude Haiku 5.5 for both calls; confirmed). The voice can be switched to
/// Sonnet 5.5 in Settings (Cain 2026-12-15); every other call stays here.
pub const MODEL: &str = "claude-haiku-5-5";

/// The API version header. The long-standing one: structured output and the
/// thinking switch need no newer one (checked by lane 1's live test on
/// 2026-11-13; proposed, not confirmed by Cain).
pub const VERSION: &str = "2023-06-01";

/// The whole call, connecting and reading the answer included: 6 seconds, the
/// proposal's figure in "When the API isn't there" (proposed, not confirmed).
pub const TIMEOUT: Duration = Duration::from_secs(6);

/// A call with a schema gets longer: the API compiles a schema the first time
/// it sees it (then keeps it for a day), and the typed-question schemas list
/// the whole catalog, so the first question of a day can take well past 6
/// seconds (a typed line timed out at 6 s on Cain's Mac, 2026-11-14; the
/// real test's own limit was 30 s).
pub const SCHEMA_TIMEOUT: Duration = Duration::from_secs(30);

/// An Anthropic API key. It can be made from text and nothing else can be
/// made of it: no `Display`, no `Serialize`, and `Debug` shows only the last
/// four characters.
#[derive(Clone)]
pub struct Key(String);

impl Key {
    /// Checks the shape (`sk-ant-`, letters, digits, `-` and `_` only, no
    /// spaces) and keeps it. The text is trimmed first, since a pasted key
    /// often carries a newline.
    pub fn parse(raw: &str) -> Result<Key, String> {
        let t = raw.trim();
        let ok = t.starts_with("sk-ant-")
            && (20..=300).contains(&t.len())
            && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if ok {
            Ok(Key(t.to_string()))
        } else {
            Err("That doesn't look like an Anthropic key. It starts with sk-ant-.".into())
        }
    }

    /// The last four characters, for "Key ending ...abcd".
    pub fn tail(&self) -> String {
        let n = self.0.chars().count();
        self.0.chars().skip(n.saturating_sub(4)).collect()
    }

    pub(crate) fn expose(&self) -> &str {
        &self.0
    }

    /// Text with this key taken out of it, for error messages.
    pub fn scrub(&self, text: &str) -> String {
        text.replace(self.expose(), "...")
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Key(...{})", self.tail())
    }
}

/// What to ask. `label` says what the call is for ("test", "reader",
/// "writer"): the fake picks its recording by it and logs show it. It is
/// never sent.
#[derive(Clone, Debug)]
pub struct Request {
    pub label: String,
    pub model: String,
    /// The fixed rules (the system text). Cached when long enough.
    pub rules: String,
    pub cache_rules: bool,
    /// The variable part: the card and the line.
    pub user: String,
    /// Where `user` is cut into blocks, so the start of a card that stays
    /// the same from line to line is read from the cache (each `Cut` ends a
    /// block at that byte, cached when it says so). Empty: one plain block,
    /// as before. The text sent is `user` whatever the cuts.
    pub cuts: Vec<Cut>,
    /// A JSON schema for structured output, or none for free text.
    pub schema: Option<Value>,
    pub max_tokens: u32,
    /// Thinking for this call, at this effort ("low", "medium", "high"), or
    /// none for thinking off (the default).
    pub think: Option<String>,
    /// Earlier turns of a real conversation, sent before `user` (which is
    /// then the newest user turn). Empty: one user turn, as before.
    pub history: Vec<Turn>,
}

impl Request {
    pub fn new(label: &str, rules: &str, user: &str) -> Request {
        Request {
            label: label.to_string(),
            model: MODEL.to_string(),
            rules: rules.to_string(),
            cache_rules: true,
            user: user.to_string(),
            cuts: Vec::new(),
            schema: None,
            max_tokens: 512,
            think: None,
            history: Vec::new(),
        }
    }

    pub fn schema(mut self, schema: Value) -> Request {
        self.schema = Some(schema);
        self
    }

    pub fn max_tokens(mut self, n: u32) -> Request {
        self.max_tokens = n;
        self
    }

    pub fn model(mut self, model: &str) -> Request {
        self.model = model.to_string();
        self
    }

    /// For a call whose rules are too short to cache.
    pub fn no_cache(mut self) -> Request {
        self.cache_rules = false;
        self
    }

    /// Lets the model think before it answers, at this effort: adaptive
    /// thinking, so it thinks as long as the call needs and no more. The
    /// thinking counts toward `max_tokens` and is billed as output.
    pub fn think(mut self, effort: &str) -> Request {
        self.think = Some(effort.to_string());
        self
    }

    /// The conversation so far, oldest first, sent before `user`. The roles
    /// must alternate and start with "user" (the API's rule). A turn with
    /// `cache` set ends a cached block.
    pub fn history(mut self, history: Vec<Turn>) -> Request {
        self.history = history;
        self
    }

    /// Cuts `user` into blocks at these points (`Cut`).
    pub fn cuts(mut self, cuts: Vec<Cut>) -> Request {
        self.cuts = cuts;
        self
    }

    /// The user turn's content: the text alone, or its blocks with the
    /// cached ones marked. The API takes four marks a call; the rules hold
    /// one, so only the last ones past that are kept. An empty block is
    /// never sent.
    fn content(&self) -> Value {
        if self.cuts.is_empty() {
            return json!(self.user);
        }
        let mut pieces: Vec<(&str, bool)> = Vec::new();
        let mut from = 0;
        for c in &self.cuts {
            let at = c.at.clamp(from, self.user.len());
            if !self.user.is_char_boundary(at) || at == from {
                continue;
            }
            pieces.push((&self.user[from..at], c.cache));
            from = at;
        }
        if from < self.user.len() {
            pieces.push((&self.user[from..], false));
        }
        let room = MAX_MARKS - usize::from(self.cache_rules);
        let mut skip = pieces.iter().filter(|p| p.1).count().saturating_sub(room);
        let mut blocks = Vec::new();
        for (text, cache) in pieces {
            let mut b = json!({ "type": "text", "text": text });
            if cache {
                if skip > 0 {
                    skip -= 1;
                } else {
                    b["cache_control"] = json!({ "type": "ephemeral" });
                }
            }
            blocks.push(b);
        }
        Value::Array(blocks)
    }

    /// The request body, as the API takes it.
    pub fn body(&self) -> Value {
        let mut rules = json!({ "type": "text", "text": self.rules });
        if self.cache_rules {
            rules["cache_control"] = json!({ "type": "ephemeral" });
        }
        let thinking = match &self.think {
            Some(_) => json!({ "type": "adaptive" }),
            None => thinking_off(&self.model),
        };
        let mut messages: Vec<Value> = self.history.iter().map(Turn::message).collect();
        messages.push(json!({ "role": "user", "content": self.content() }));
        let mut b = json!({
            "model": self.model,
            "max_tokens": self.max_tokens,
            "thinking": thinking,
            "system": [rules],
            "messages": messages,
        });
        if let Some(s) = &self.schema {
            b["output_config"] = json!({ "format": { "type": "json_schema", "schema": s } });
        }
        if let Some(effort) = &self.think {
            b["output_config"]["effort"] = json!(effort);
        }
        b
    }
}

/// The `thinking` setting that turns thinking off. Haiku 5.5 takes
/// `disabled` (checked by lane 1's live test); Sonnet 5.5 answers `disabled`
/// with a 400 and asks for `between_tools` instead (the API's error-code notes).
fn thinking_off(model: &str) -> Value {
    if model.starts_with("claude-sonnet-5-5") {
        json!({ "type": "between_tools" })
    } else {
        json!({ "type": "disabled" })
    }
}

/// The most cache marks the API takes in one call.
const MAX_MARKS: usize = 4;

/// One earlier turn of a conversation (`Request::history`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    /// "user" or "assistant".
    pub role: String,
    pub text: String,
    /// Ends a cached block, so a later call that starts with the same turns
    /// reads them from the cache. The API takes four marks a call in all.
    pub cache: bool,
}

impl Turn {
    pub fn user(text: &str, cache: bool) -> Turn {
        Turn { role: "user".into(), text: text.into(), cache }
    }

    pub fn assistant(text: &str) -> Turn {
        Turn { role: "assistant".into(), text: text.into(), cache: false }
    }

    fn message(&self) -> Value {
        let mut block = json!({ "type": "text", "text": self.text });
        if self.cache {
            block["cache_control"] = json!({ "type": "ephemeral" });
        }
        json!({ "role": self.role, "content": [block] })
    }
}

/// One cut in a request's text (`Request::cuts`): a block ends at byte `at`,
/// and is cached when `cache` is set, so the next call that starts with the
/// same bytes reads them at a tenth of the price or less.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cut {
    pub at: usize,
    pub cache: bool,
}

/// What a reply's `usage` says, in tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Usage {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write_5m: u64,
    pub cache_write_1h: u64,
}

impl Usage {
    pub fn from_body(u: &Value) -> Usage {
        let n = |k: &str| u.get(k).and_then(Value::as_u64).unwrap_or(0);
        // The write is split by lifetime when the API says so; otherwise it
        // is all the 5-minute kind, which is all the game asks for.
        let (w5, w1) = match u.get("cache_creation").filter(|c| c.is_object()) {
            Some(c) => {
                let g = |k: &str| c.get(k).and_then(Value::as_u64).unwrap_or(0);
                (g("ephemeral_5m_input_tokens"), g("ephemeral_1h_input_tokens"))
            }
            None => (n("cache_creation_input_tokens"), 0),
        };
        Usage {
            input: n("input_tokens"),
            output: n("output_tokens"),
            cache_read: n("cache_read_input_tokens"),
            cache_write_5m: w5,
            cache_write_1h: w1,
        }
    }

    pub fn cache_write(&self) -> u64 {
        self.cache_write_5m + self.cache_write_1h
    }

    /// The whole prompt: what was read fresh, from the cache and written.
    pub fn prompt(&self) -> u64 {
        self.input + self.cache_read + self.cache_write()
    }
}

/// A reply the API gave (HTTP 200). A refusal or a cut-off reply is still a
/// reply here, because it is billed; `Reply::classify` turns the useless
/// ones into failures after they are counted.
#[derive(Clone, Debug)]
pub struct Reply {
    /// All the text blocks, joined.
    pub text: String,
    /// The text read as JSON, when the request had a schema.
    pub json: Option<Value>,
    pub stop: String,
    pub usage: Usage,
    /// What it cost, in billionths of a dollar. Filled in by `Client`.
    pub nano: u64,
    pub millis: u64,
    pub model: String,
    /// The API's body as it came, for recordings. It holds no key.
    pub body: Value,
}

impl Reply {
    pub fn from_body(body: Value, millis: u64) -> Result<Reply, Failure> {
        if body.get("type").and_then(Value::as_str) == Some("error") {
            let m = body.pointer("/error/message").and_then(Value::as_str).unwrap_or("error");
            return Err(Failure::Api { status: 0, message: m.to_string() });
        }
        let text: String = body
            .get("content")
            .and_then(Value::as_array)
            .map(|blocks| {
                blocks
                    .iter()
                    .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
                    .filter_map(|b| b.get("text").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("")
            })
            .unwrap_or_default();
        Ok(Reply {
            text,
            json: None,
            stop: body.get("stop_reason").and_then(Value::as_str).unwrap_or("").to_string(),
            usage: body.get("usage").map(Usage::from_body).unwrap_or_default(),
            nano: 0,
            millis,
            model: body.get("model").and_then(Value::as_str).unwrap_or("").to_string(),
            body,
        })
    }

    /// Turns a reply that is no use into a failure: a refusal, one cut off
    /// at the token limit, an empty one, or one that is not the JSON the
    /// schema asked for. With a schema it also reads the JSON.
    pub fn classify(&mut self, req: &Request) -> Result<(), Failure> {
        if self.stop == "refusal" {
            return Err(Failure::Refusal);
        }
        if self.stop == "max_tokens" {
            return Err(Failure::BadReply("the answer was cut off".into()));
        }
        if self.text.trim().is_empty() {
            return Err(Failure::BadReply("the answer was empty".into()));
        }
        if req.schema.is_some() {
            let v = serde_json::from_str::<Value>(self.text.trim())
                .map_err(|_| Failure::BadReply("the answer was not the JSON asked for".into()))?;
            self.json = Some(v);
        }
        Ok(())
    }
}

/// Every way a call can fail. All of them mean "play on the chips".
#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    NoKey,
    NoNetwork,
    Timeout,
    /// The API answered with an error (`status` 0 when there was none).
    Api {
        status: u16,
        message: String,
    },
    Refusal,
    /// The account's credit or the key's own spending limit is used up.
    CreditGone,
    /// The game's own monthly cap is reached.
    CapReached,
    /// Too many questions are open at once (the game's own limit).
    Busy,
    /// The API answered, but not with anything usable.
    BadReply(String),
}

impl Failure {
    /// A short stable name.
    pub fn kind(&self) -> &'static str {
        match self {
            Failure::NoKey => "no_key",
            Failure::NoNetwork => "no_network",
            Failure::Timeout => "timeout",
            Failure::Api { .. } => "api",
            Failure::Refusal => "refusal",
            Failure::CreditGone => "credit_gone",
            Failure::CapReached => "cap_reached",
            Failure::Busy => "busy",
            Failure::BadReply(_) => "bad_reply",
        }
    }

    /// The one plain line the screen shows.
    pub fn note(&self) -> String {
        match self {
            Failure::NoKey => "No key is set.".into(),
            Failure::NoNetwork => "The AI could not be reached.".into(),
            Failure::Timeout => "The AI took too long.".into(),
            Failure::Api { status: 401 | 403, .. } => "The key was not accepted.".into(),
            Failure::Api { status: 429 | 500..=599, .. } => "The AI is busy right now.".into(),
            Failure::Api { status, message } => api_note(*status, message),
            Failure::Refusal => "The AI would not answer that.".into(),
            Failure::CreditGone => "The API credit or the key's spending limit is used up.".into(),
            Failure::CapReached => "This month's $50 cap is reached.".into(),
            Failure::Busy => "Too many questions are open at once.".into(),
            Failure::BadReply(_) => "The AI's answer could not be used.".into(),
        }
    }

    /// Failures worth trying the same words again after: the call itself
    /// went wrong, and nothing about the key or the month stands in the way.
    pub fn is_retryable(&self) -> bool {
        !self.is_lasting() && !matches!(self, Failure::NoKey | Failure::CapReached)
    }

    /// Failures that will repeat on every call until something changes
    /// (a new key, more credit): the boxes stay hidden until then.
    pub fn is_lasting(&self) -> bool {
        matches!(self, Failure::Api { status: 401 | 403, .. } | Failure::CreditGone)
    }
}

/// "The AI answered with an error (400: the API's own words)." The API's
/// message is kept on screen so a call that fails only on the real API can be
/// read from the page (the key is already taken out of it by `status_failure`).
fn api_note(status: u16, message: &str) -> String {
    let one: String = message.split_whitespace().collect::<Vec<_>>().join(" ");
    let one = one.trim_end_matches('.');
    let short: String = one.chars().take(220).collect();
    let more = if one.chars().count() > 220 { "..." } else { "" };
    match (status, short.is_empty()) {
        (0, true) => "The AI answered with an error.".into(),
        (0, false) => format!("The AI answered with an error ({short}{more})."),
        (s, true) => format!("The AI answered with an error ({s})."),
        (s, false) => format!("The AI answered with an error ({s}: {short}{more})."),
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.note())
    }
}

/// Something that answers a request.
pub trait Model: Send + Sync {
    fn call(&self, req: &Request) -> Result<Reply, Failure>;

    /// True for the fake.
    fn is_fake(&self) -> bool {
        false
    }
}

/// The real client, on `ureq`. It holds the key and nothing in the game
/// can read it back.
pub struct Real {
    key: Key,
    base: String,
    timeout: Duration,
    proxy_from_env: bool,
    agent: ureq::Agent,
}

impl Real {
    pub fn new(key: Key) -> Real {
        Real::build(key, BASE_URL.to_string(), TIMEOUT, false)
    }

    /// For tests against a local server.
    pub fn with_base(self, base: &str) -> Real {
        Real::build(self.key, base.trim_end_matches('/').to_string(), self.timeout, self.proxy_from_env)
    }

    pub fn with_timeout(self, timeout: Duration) -> Real {
        Real::build(self.key, self.base, timeout, self.proxy_from_env)
    }

    /// For the real test on a thread machine only: goes through the proxy
    /// the environment names (`HTTPS_PROXY`), and trusts the CA bundle it
    /// names (`SSL_CERT_FILE`, read by the native certificate loader), with
    /// every TLS check left on. The game's own client never calls this.
    pub fn with_proxy_from_env(self) -> Real {
        Real::build(self.key, self.base, self.timeout, true)
    }

    fn build(key: Key, base: String, timeout: Duration, proxy_from_env: bool) -> Real {
        // `timeout_connect` too: ureq keeps its own 30 second connect limit
        // beside the overall one. No redirects: ureq would send `x-api-key`
        // on to wherever a 3xx points, and the API never redirects a POST.
        let agent = ureq::AgentBuilder::new()
            .timeout(timeout)
            .timeout_connect(timeout)
            .redirects(0)
            .try_proxy_from_env(proxy_from_env)
            .build();
        Real { key, base, timeout, proxy_from_env, agent }
    }
}

impl fmt::Debug for Real {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Real({:?})", self.key)
    }
}

impl Model for Real {
    fn call(&self, req: &Request) -> Result<Reply, Failure> {
        let t = Instant::now();
        let limit = if req.schema.is_some() { self.timeout.max(SCHEMA_TIMEOUT) } else { self.timeout };
        let sent = self
            .agent
            .post(&format!("{}/v1/messages", self.base))
            .timeout(limit)
            .set("x-api-key", self.key.expose())
            .set("anthropic-version", VERSION)
            .send_json(req.body());
        let millis = || t.elapsed().as_millis() as u64;
        match sent {
            Ok(resp) if resp.status() >= 300 => {
                Err(Failure::Api { status: resp.status(), message: "The API sent the call somewhere else.".into() })
            }
            Ok(resp) => {
                let body: Value = resp.into_json().map_err(|e| self.transport(&e.to_string()))?;
                Reply::from_body(body, millis())
            }
            Err(ureq::Error::Status(code, resp)) => {
                let text = resp.into_string().unwrap_or_default();
                Err(self.status_failure(code, &text))
            }
            Err(ureq::Error::Transport(tr)) => Err(self.transport(&tr.to_string())),
        }
    }
}

impl Real {
    /// A call that never got an answer: too slow, or not reached.
    fn transport(&self, what: &str) -> Failure {
        let w = what.to_lowercase();
        if w.contains("timed out") || w.contains("timeout") || w.contains("deadline") {
            Failure::Timeout
        } else {
            Failure::NoNetwork
        }
    }

    /// An HTTP error: the API's own message, with the key taken out of it.
    fn status_failure(&self, code: u16, text: &str) -> Failure {
        let v: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        let message = self.key.scrub(v.pointer("/error/message").and_then(Value::as_str).unwrap_or(""));
        let m = message.to_lowercase();
        if m.contains("credit balance") || m.contains("usage limit") || m.contains("spend limit") || code == 402 {
            return Failure::CreditGone;
        }
        Failure::Api { status: code, message }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "sk-ant-api03-MARKERabcdefghijklmnopqrstuvwxyz0123456789-abcd";

    #[test]
    fn a_key_is_checked_and_never_shown_whole() {
        assert!(Key::parse("hello").is_err());
        assert!(Key::parse("sk-ant-short").is_err());
        assert!(Key::parse("sk-ant-api03-with a space inside it, long enough").is_err());
        let k = Key::parse(&format!("  {KEY}\n")).unwrap();
        assert_eq!(k.tail(), "abcd");
        let shown = format!("{k:?}");
        assert_eq!(shown, "Key(...abcd)");
        assert!(!shown.contains("MARKER"));
        assert_eq!(k.scrub(&format!("bad key {KEY} sent")), "bad key ... sent");
    }

    #[test]
    fn the_body_has_cached_rules_thinking_off_and_the_schema() {
        let schema = json!({"type": "object", "properties": {"a": {"type": "string"}}});
        let b = Request::new("reader", "RULES", "CARD").schema(schema.clone()).max_tokens(300).body();
        assert_eq!(b["model"], "claude-haiku-5-5");
        assert_eq!(b["thinking"]["type"], "disabled");
        assert_eq!(b["system"][0]["text"], "RULES");
        assert_eq!(b["system"][0]["cache_control"]["type"], "ephemeral");
        assert_eq!(b["messages"][0]["content"], "CARD");
        assert_eq!(b["max_tokens"], 300);
        assert_eq!(b["output_config"]["format"]["type"], "json_schema");
        assert_eq!(b["output_config"]["format"]["schema"], schema);
        let plain = Request::new("test", "R", "U").no_cache().body();
        assert!(plain["system"][0].get("cache_control").is_none());
        assert!(plain.get("output_config").is_none());
        // Sonnet 5.5 turns thinking off another way: `disabled` is a 400 there.
        let sonnet = Request::new("test", "R", "U").model("claude-sonnet-5-5").body();
        assert_eq!(sonnet["thinking"]["type"], "between_tools");
        // The label is the game's own note and is never sent.
        assert!(!plain.to_string().contains("test\""));
        // Thinking on for one call: adaptive, at its effort, beside the schema.
        let think = Request::new("ear", "R", "U").schema(schema.clone()).think("medium").body();
        assert_eq!(think["thinking"]["type"], "adaptive");
        assert_eq!(think["output_config"]["effort"], "medium");
        assert_eq!(think["output_config"]["format"]["schema"], schema);
        let free = Request::new("ear", "R", "U").think("low").body();
        assert_eq!(
            (free["thinking"]["type"].as_str(), free["output_config"]["effort"].as_str()),
            (Some("adaptive"), Some("low"))
        );
        assert!(free["output_config"].get("format").is_none());
        assert!(b.pointer("/output_config/effort").is_none(), "thinking stays off unless a call asks");
    }

    #[test]
    fn a_conversation_is_sent_as_turns_before_the_newest_line() {
        let plain = Request::new("mind", "R", "now").body();
        assert_eq!(plain["messages"].as_array().unwrap().len(), 1);
        let b = Request::new("mind", "R", "now")
            .history(vec![Turn::user("picture", true), Turn::assistant("ok"), Turn::user("one", false)])
            .body();
        let m = b["messages"].as_array().unwrap();
        assert_eq!(m.len(), 4);
        assert_eq!((m[0]["role"].as_str(), m[1]["role"].as_str()), (Some("user"), Some("assistant")));
        assert_eq!(m[0]["content"][0]["cache_control"]["type"], "ephemeral");
        assert!(m[1]["content"][0].get("cache_control").is_none());
        assert_eq!(m[3]["content"], "now");
    }

    #[test]
    fn cuts_send_the_same_text_in_blocks_with_the_cached_ones_marked() {
        let cut = |at: usize, cache: bool| Cut { at, cache };
        // No cuts: the text alone, as before.
        assert_eq!(Request::new("t", "R", "abc").body()["messages"][0]["content"], "abc");
        let r = Request::new("t", "R", "steady|one|two|turn").cuts(vec![cut(7, true), cut(11, false), cut(15, true)]);
        let c = r.body()["messages"][0]["content"].clone();
        let texts: Vec<&str> = c.as_array().unwrap().iter().map(|b| b["text"].as_str().unwrap()).collect();
        assert_eq!(texts, ["steady|", "one|", "two|", "turn"]);
        assert_eq!(texts.concat(), r.user, "the text is the same");
        let marked: Vec<bool> = c.as_array().unwrap().iter().map(|b| b.get("cache_control").is_some()).collect();
        assert_eq!(marked, [true, false, true, false]);
        // Never an empty block, never past the end, at most four marks with
        // the rules': the last ones are kept.
        let many = Request::new("t", "R", "abcdef").cuts(vec![
            cut(0, true),
            cut(1, true),
            cut(2, true),
            cut(3, true),
            cut(3, true),
            cut(4, true),
            cut(99, true),
        ]);
        let c = many.body()["messages"][0]["content"].clone();
        let blocks = c.as_array().unwrap();
        let texts: Vec<&str> = blocks.iter().map(|b| b["text"].as_str().unwrap()).collect();
        assert_eq!(texts, ["a", "b", "c", "d", "ef"]);
        let marked: Vec<bool> = blocks.iter().map(|b| b.get("cache_control").is_some()).collect();
        assert_eq!(marked, [false, false, true, true, true]);
    }

    #[test]
    fn usage_reads_the_cache_split_when_there_is_one() {
        let plain =
            Usage::from_body(&json!({"input_tokens": 10, "output_tokens": 5, "cache_creation_input_tokens": 7}));
        assert_eq!((plain.input, plain.output, plain.cache_write_5m, plain.cache_write_1h), (10, 5, 7, 0));
        let split = Usage::from_body(&json!({
            "input_tokens": 1, "output_tokens": 2, "cache_read_input_tokens": 3, "cache_creation_input_tokens": 9,
            "cache_creation": {"ephemeral_5m_input_tokens": 4, "ephemeral_1h_input_tokens": 5}
        }));
        assert_eq!((split.cache_write_5m, split.cache_write_1h, split.cache_read), (4, 5, 3));
        assert_eq!(split.prompt(), 1 + 3 + 9);
    }

    #[test]
    fn useless_replies_become_failures_but_keep_their_usage() {
        let req = Request::new("t", "r", "u");
        let mk = |stop: &str, text: &str| {
            Reply::from_body(
                json!({"content": [{"type": "text", "text": text}], "stop_reason": stop, "usage": {"input_tokens": 4, "output_tokens": 2}}),
                1,
            )
            .unwrap()
        };
        assert_eq!(mk("refusal", "").classify(&req), Err(Failure::Refusal));
        assert!(matches!(mk("max_tokens", "half a sent").classify(&req), Err(Failure::BadReply(_))));
        assert!(matches!(mk("end_turn", "  ").classify(&req), Err(Failure::BadReply(_))));
        assert_eq!(mk("refusal", "").usage.input, 4);
        let ok = mk("end_turn", "fine");
        let mut ok = ok;
        assert!(ok.classify(&req).is_ok());
        let schema_req = Request::new("t", "r", "u").schema(json!({"type": "object"}));
        let mut bad = mk("end_turn", "not json");
        assert!(matches!(bad.classify(&schema_req), Err(Failure::BadReply(_))));
        let mut good = mk("end_turn", "{\"a\": 1}");
        good.classify(&schema_req).unwrap();
        assert_eq!(good.json.unwrap()["a"], 1);
    }

    #[test]
    fn every_failure_has_a_plain_line_and_the_lasting_ones_are_marked() {
        let all = [
            Failure::NoKey,
            Failure::NoNetwork,
            Failure::Timeout,
            Failure::Api { status: 401, message: String::new() },
            Failure::Api { status: 529, message: String::new() },
            Failure::Api { status: 400, message: String::new() },
            Failure::Refusal,
            Failure::CreditGone,
            Failure::CapReached,
            Failure::Busy,
            Failure::BadReply("x".into()),
        ];
        for f in &all {
            assert!(f.note().ends_with('.') && !f.kind().is_empty());
        }
        assert!(Failure::CreditGone.is_lasting());
        assert!(Failure::Api { status: 401, message: String::new() }.is_lasting());
        assert!(!Failure::Timeout.is_lasting() && !Failure::CapReached.is_lasting());
        assert!(Failure::Timeout.is_retryable() && Failure::Api { status: 400, message: String::new() }.is_retryable());
        assert!(
            !Failure::CreditGone.is_retryable()
                && !Failure::CapReached.is_retryable()
                && !Failure::NoKey.is_retryable()
        );
        // A 400 shows the API's own words, so a failure only the real API gives can be read.
        let shown = Failure::Api { status: 400, message: "output_config.format.schema: too complex.".into() }.note();
        assert_eq!(shown, "The AI answered with an error (400: output_config.format.schema: too complex).");
        assert_eq!(Failure::Api { status: 404, message: String::new() }.note(), "The AI answered with an error (404).");
    }
}
