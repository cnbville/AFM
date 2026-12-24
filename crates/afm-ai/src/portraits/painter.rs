//! One request to the picture service, and every way it can end.
//!
//! What matters about a failure is whether it can have cost money: `Fault`
//! keeps a request that never left (or was turned away at the door) apart
//! from one that left and got no clear answer.

use std::fmt;
use std::io::Read;
use std::sync::Mutex;
use std::time::Duration;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{MODEL, RESERVE, SIZE};

/// Where the service is. Written out on purpose, as for live talks: no
/// setting of the machine can send the key somewhere else.
const BASE_URL: &str = "https://api.openai.com";

/// Connecting. Nothing has been sent yet when this runs out.
const CONNECT: Duration = Duration::from_secs(20);

/// The whole request. The trial's pictures took 22 seconds; giving up early
/// only loses a picture that is paid for, so it waits long.
const TIMEOUT: Duration = Duration::from_secs(300);

/// The most an answer may weigh (a picture is about 130 KB).
const MOST_BYTES: u64 = 32 << 20;

/// An OpenAI key. Like the live talks key it can't be read back: `Debug`
/// shows only the last four characters.
#[derive(Clone, PartialEq, Eq)]
pub struct PaintKey(String);

impl PaintKey {
    pub fn parse(raw: &str) -> Result<PaintKey, String> {
        let t = raw.trim();
        if t.starts_with("sk-ant-") {
            return Err("That is an Anthropic key. Portraits need an OpenAI key.".into());
        }
        let ok = t.starts_with("sk-")
            && (20..=300).contains(&t.len())
            && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if ok {
            Ok(PaintKey(t.into()))
        } else {
            Err("That doesn't look like an OpenAI key. It starts with sk-.".into())
        }
    }

    /// The last four characters, for "Key ending ...abcd".
    pub fn tail(&self) -> String {
        self.0[self.0.len() - 4..].to_string()
    }

    /// The key itself, for the Keychain and the worker's pipe only.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for PaintKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PaintKey(...{})", self.tail())
    }
}

/// What an answer says it used, in tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Used {
    pub text_in: u64,
    pub image_in: u64,
    pub out: u64,
}

impl Used {
    fn from_body(body: &Value) -> Option<Used> {
        let u = body.get("usage").filter(|u| u.is_object())?;
        let n = |v: &Value, k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0);
        let d = u.get("input_tokens_details").cloned().unwrap_or(Value::Null);
        let text_in = n(&d, "text_tokens");
        // Whatever isn't told apart counts at the picture's higher price.
        let image_in = n(&d, "image_tokens").max(n(u, "input_tokens").saturating_sub(text_in));
        Some(Used { text_in, image_in, out: n(u, "output_tokens") }).filter(|u| u.out > 0 || u.image_in > 0)
    }

    /// What it cost, in nano. OpenAI's listed prices for the model, read
    /// 2026-12-24: $5 a million words tokens in, $8 a million picture tokens
    /// in, $30 a million out. A cached token is counted at the full price.
    pub fn cost(&self) -> u64 {
        self.text_in * 5_000 + self.image_in * 8_000 + self.out * 30_000
    }
}

/// One request: his drawn head and the words that go with it. Nothing about
/// you, the save or the career is sent, nor his name.
pub struct Ask<'a> {
    pub words: &'a str,
    pub head: &'a [u8],
}

#[derive(Debug)]
pub struct Painted {
    pub jpeg: Vec<u8>,
    /// None when the answer didn't say: then it counts as `RESERVE`.
    pub used: Option<Used>,
}

/// Every way a request can fail to bring a picture.
#[derive(Clone, Debug, PartialEq)]
pub enum Fault {
    /// It never left: no connection.
    Offline(String),
    /// Turned away before any work: too many requests at once. Seconds to
    /// wait, when the service says.
    Busy(Option<u64>),
    /// Turned away: the key.
    Key,
    /// Turned away: the account's credit or the key's own limit.
    Money,
    /// Turned away: the request itself (a model that is gone, a changed
    /// interface). The next one would be too.
    Wrong(String),
    /// The service would not draw this man. It may count as work done.
    Refused(String),
    /// It left, and no clear answer came: maybe paid.
    Unclear(String),
    /// Answered and billed, with no picture that can be used.
    Useless(Option<Used>),
}

pub trait Painter: Send {
    fn paint(&self, ask: &Ask) -> Result<Painted, Fault>;
}

/// The service itself.
pub struct OpenAi {
    key: PaintKey,
    base: String,
    timeout: Duration,
    /// Through the environment's proxy: the real test on a thread machine
    /// only, never the app.
    proxy: bool,
}

impl OpenAi {
    pub fn new(key: PaintKey) -> OpenAi {
        OpenAi { key, base: BASE_URL.into(), timeout: TIMEOUT, proxy: false }
    }

    /// For tests against a server on this machine.
    #[cfg(test)]
    pub(crate) fn local(key: PaintKey, base: &str, timeout: Duration) -> OpenAi {
        OpenAi { key, base: base.into(), timeout, proxy: false }
    }

    #[cfg(test)]
    pub(crate) fn with_proxy_from_env(self) -> OpenAi {
        OpenAi { proxy: true, ..self }
    }

    fn told(&self, text: &str) -> String {
        let one = text.split_whitespace().collect::<Vec<_>>().join(" ").replace(self.key.expose(), "...");
        one.chars().take(220).collect()
    }

    /// An answer that isn't a picture, by its status and OpenAI's own code.
    fn turned_away(&self, status: u16, wait: Option<u64>, body: &str) -> Fault {
        let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
        let e = &v["error"];
        let code = format!("{} {}", e["code"].as_str().unwrap_or(""), e["type"].as_str().unwrap_or(""));
        let words = self.told(e["message"].as_str().unwrap_or(""));
        let money = ["insufficient_quota", "billing_hard_limit_reached", "billing_not_active"];
        if status == 402 || money.iter().any(|m| code.contains(m)) {
            return Fault::Money;
        }
        match status {
            401 | 403 => Fault::Key,
            429 => Fault::Busy(wait),
            400 | 422 if code.contains("moderation") || code.contains("image_generation_user_error") => {
                Fault::Refused(words)
            }
            300..=499 => Fault::Wrong(format!("{status}: {words}")),
            _ => Fault::Unclear(format!("the service answered {status}")),
        }
    }
}

/// The request's body, as the form the service takes.
fn form(ask: &Ask) -> (String, Vec<u8>) {
    let mut edge = String::from("afm-portrait-0");
    while [ask.words.as_bytes(), ask.head].iter().any(|b| b.windows(edge.len()).any(|w| w == edge.as_bytes())) {
        edge.push('0');
    }
    let (w, h) = SIZE;
    let size = format!("{w}x{h}");
    let mut b = Vec::with_capacity(ask.head.len() + 4096);
    for (name, value) in [
        ("model", MODEL),
        ("prompt", ask.words),
        ("size", &size),
        ("quality", "medium"),
        ("output_format", "jpeg"),
        ("output_compression", "90"),
    ] {
        b.extend(format!("--{edge}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").bytes());
    }
    let (ext, mime) = if ask.head.starts_with(b"\x89PNG") { ("png", "image/png") } else { ("jpg", "image/jpeg") };
    b.extend(
        format!(
            "--{edge}\r\nContent-Disposition: form-data; name=\"image\"; filename=\"head.{ext}\"\r\nContent-Type: {mime}\r\n\r\n"
        )
        .bytes(),
    );
    b.extend(ask.head);
    b.extend(format!("\r\n--{edge}--\r\n").bytes());
    (format!("multipart/form-data; boundary={edge}"), b)
}

impl Painter for OpenAi {
    fn paint(&self, ask: &Ask) -> Result<Painted, Fault> {
        // A connection of its own each time and no redirects: nothing here
        // may ever send a request twice.
        let agent = ureq::AgentBuilder::new()
            .timeout(self.timeout)
            .timeout_connect(CONNECT)
            .redirects(0)
            .max_idle_connections(0)
            .try_proxy_from_env(self.proxy)
            .build();
        let (kind, body) = form(ask);
        let sent = agent
            .post(&format!("{}/v1/images/edits", self.base))
            .set("Authorization", &format!("Bearer {}", self.key.expose()))
            .set("Content-Type", &kind)
            .send_bytes(&body);
        let (status, wait, read) = match sent {
            Ok(r) | Err(ureq::Error::Status(_, r)) => {
                let wait = r.header("retry-after").and_then(|v| v.trim().parse().ok());
                let mut bytes = Vec::new();
                let status = r.status();
                (status, wait, r.into_reader().take(MOST_BYTES).read_to_end(&mut bytes).map(|_| bytes))
            }
            Err(ureq::Error::Transport(t)) => {
                use ureq::ErrorKind as K;
                let words = self.told(&t.to_string());
                return Err(match t.kind() {
                    K::Dns | K::ConnectionFailed | K::ProxyConnect | K::ProxyUnauthorized | K::InvalidProxyUrl => {
                        Fault::Offline(words)
                    }
                    _ => Fault::Unclear(words),
                });
            }
        };
        if status != 200 {
            return Err(self.turned_away(status, wait, &String::from_utf8_lossy(&read.unwrap_or_default())));
        }
        let bytes = read.map_err(|e| Fault::Unclear(self.told(&e.to_string())))?;
        let body: Value =
            serde_json::from_slice(&bytes).map_err(|_| Fault::Unclear("the answer could not be read".into()))?;
        let used = Used::from_body(&body);
        let picture = body["data"][0]["b64_json"].as_str().and_then(|s| {
            let jpeg = base64::engine::general_purpose::STANDARD.decode(s).ok()?;
            jpeg.starts_with(&[0xFF, 0xD8]).then_some(jpeg)
        });
        match picture {
            Some(jpeg) => Ok(Painted { jpeg, used }),
            None => Err(Fault::Useless(used)),
        }
    }
}

/// The pretend service: a plain picture made on this machine, billed like
/// the trial's. Tests give it the answers to come; the browser build runs it
/// with `AFM_PORTRAITS_FAKE=1` (`from_env`).
#[derive(Default)]
pub struct FakePainter {
    script: Mutex<Vec<Fault>>,
    always: Option<Fault>,
    wait: Duration,
}

impl FakePainter {
    /// Fails with these, in order, then paints.
    pub fn failing(faults: Vec<Fault>) -> FakePainter {
        FakePainter { script: Mutex::new(faults.into_iter().rev().collect()), ..FakePainter::default() }
    }

    /// `AFM_PORTRAITS_FAKE=1` asks for the fake. `AFM_PORTRAITS_FAKE_MS` is
    /// how long a picture takes (1500), and `AFM_PORTRAITS_FAKE_FAULT` one
    /// way every request ends (offline, busy, key, money, wrong, refused,
    /// unclear), so a screen can be built for each.
    pub fn from_env() -> Option<FakePainter> {
        if !super::library::faking() {
            return None;
        }
        let ms = std::env::var("AFM_PORTRAITS_FAKE_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(1500);
        let always = match std::env::var("AFM_PORTRAITS_FAKE_FAULT").unwrap_or_default().as_str() {
            "offline" => Some(Fault::Offline("the fake is offline".into())),
            "busy" => Some(Fault::Busy(Some(5))),
            "key" => Some(Fault::Key),
            "money" => Some(Fault::Money),
            "wrong" => Some(Fault::Wrong("400: the fake says no".into())),
            "refused" => Some(Fault::Refused("the fake would not draw him".into())),
            "unclear" => Some(Fault::Unclear("the fake never answered".into())),
            _ => None,
        };
        Some(FakePainter { script: Mutex::default(), always, wait: Duration::from_millis(ms) })
    }
}

impl Painter for FakePainter {
    fn paint(&self, ask: &Ask) -> Result<Painted, Fault> {
        std::thread::sleep(self.wait);
        if let Some(f) = self.script.lock().ok().and_then(|mut s| s.pop()).or_else(|| self.always.clone()) {
            return Err(f);
        }
        // A colour of his own from his words, lighter toward the top.
        let tint = ask.words.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
        let (w, h) = SIZE;
        let mut rgb = Vec::with_capacity((w * h * 3) as usize);
        for y in 0..h {
            for x in 0..w {
                let head = {
                    let (dx, dy) = (x as f32 / w as f32 - 0.5, y as f32 / h as f32 - 0.42);
                    dx * dx / 0.05 + dy * dy / 0.08 < 1.0
                };
                for k in 0..3 {
                    let base = 60 + (tint >> (8 * k) & 0x7F);
                    rgb.push((if head { base + 40 } else { base / 2 } + (h - y) * 20 / h) as u8);
                }
            }
        }
        let jpeg = super::library::jpeg(&rgb, w, h, 90).map_err(Fault::Unclear)?;
        Ok(Painted { jpeg, used: Some(Used { text_in: 203, image_in: 980, out: 1132 }) })
    }
}

/// What a request with this end counts as, in nano.
pub(crate) fn counted(used: Option<Used>) -> u64 {
    used.map_or(RESERVE, |u| u.cost())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_checked_and_never_shown_whole() {
        assert!(PaintKey::parse("hello").is_err());
        assert!(PaintKey::parse("sk-ant-api03-abcdefghijklmnopqrstuvwxyz").unwrap_err().contains("Anthropic"));
        let k = PaintKey::parse("  sk-proj-MARKERabcdefghijklmnop-wxyz\n").unwrap();
        assert_eq!((k.tail().as_str(), format!("{k:?}").as_str()), ("wxyz", "PaintKey(...wxyz)"));
    }

    #[test]
    fn the_trials_picture_costs_what_the_trial_wrote_down() {
        // The first line of the trial's own spend file: $0.042815.
        assert_eq!(Used { text_in: 203, image_in: 980, out: 1132 }.cost(), 42_815_000);
        // Tokens the answer doesn't tell apart are never free.
        let body = serde_json::json!({ "usage": { "input_tokens": 1183, "output_tokens": 1132 } });
        assert_eq!(Used::from_body(&body).unwrap().cost(), 1183 * 8_000 + 1132 * 30_000);
        assert_eq!(Used::from_body(&serde_json::json!({})), None);
    }

    #[test]
    fn the_forms_edge_is_never_inside_a_part() {
        let head = b"\x89PNG afm-portrait-0 afm-portrait-00";
        let (kind, body) = form(&Ask { words: "w", head });
        assert!(kind.ends_with("afm-portrait-000"), "{kind}");
        assert_eq!(String::from_utf8_lossy(&body).matches("--afm-portrait-000").count(), 8);
    }
}
