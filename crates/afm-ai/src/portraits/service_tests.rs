//! The real picture client against a small server on this machine: what it
//! sends, and how each answer is read. No network, no key of any value.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use base64::Engine;
use serde_json::json;

use super::library::tests::head;
use super::*;

const KEY: &str = "sk-proj-LOCALTESTKEYabcdefghijklmnop-wxyz";

/// Answers one request with `raw` after `wait`, and hands on what it got.
fn serve(raw: String, wait: u64) -> (String, Receiver<Vec<u8>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let mut s = s.unwrap();
            let (mut buf, mut chunk) = (Vec::new(), [0u8; 65536]);
            loop {
                let n = s.read(&mut chunk).unwrap_or(0);
                buf.extend_from_slice(&chunk[..n]);
                let head = buf.windows(4).position(|w| w == b"\r\n\r\n");
                let whole = head.map(|p| {
                    let text = String::from_utf8_lossy(&buf[..p]).to_lowercase();
                    let len = text.lines().find_map(|l| l.strip_prefix("content-length: ")?.parse::<usize>().ok());
                    p + 4 + len.unwrap_or(0)
                });
                if n == 0 || whole.is_some_and(|w| buf.len() >= w) {
                    break;
                }
            }
            let _ = tx.send(buf);
            std::thread::sleep(Duration::from_millis(wait));
            let _ = s.write_all(raw.as_bytes());
        }
    });
    (url, rx)
}

fn answer(status: &str, extra: &str, body: &str) -> String {
    format!("HTTP/1.1 {status}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
}

fn ask(url: &str) -> Result<Painted, Fault> {
    let p = OpenAi::local(PaintKey::parse(KEY).unwrap(), url, Duration::from_millis(1500));
    p.paint(&Ask { words: "Turn this drawn head into a photo.", head: &head() })
}

fn made() -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(head());
    json!({ "data": [{ "b64_json": b64 }], "usage": {
        "input_tokens": 1183, "output_tokens": 1132,
        "input_tokens_details": { "image_tokens": 980, "text_tokens": 203 }
    } })
    .to_string()
}

#[test]
fn it_sends_the_trials_request_and_reads_the_picture() {
    let (url, got) = serve(answer("200 OK", "", &made()), 0);
    let p = ask(&url).unwrap();
    assert_eq!(p.jpeg, head());
    assert_eq!(p.used.unwrap().cost(), 42_815_000);
    let sent = got.recv().unwrap();
    let text = String::from_utf8_lossy(&sent);
    assert!(text.starts_with("POST /v1/images/edits "), "{}", &text[..60]);
    assert!(text.contains(&format!("Authorization: Bearer {KEY}")));
    for part in [
        "gpt-image-2.6-sunburst",
        "Turn this drawn head into a photo.",
        "896x1120",
        "medium",
        "jpeg",
        "filename=\"head.jpg\"",
    ] {
        assert!(text.contains(part), "{part}");
    }
    assert!(sent.windows(head().len()).any(|w| w == head()), "his whole head");
}

#[test]
fn each_answer_says_whether_it_can_have_cost_money() {
    let err = |code: &str, msg: &str| json!({ "error": { "code": code, "message": msg } }).to_string();
    let read = |status: &str, extra: &str, body: &str| ask(&serve(answer(status, extra, body), 0).0).unwrap_err();
    assert_eq!(read("401 X", "", &err("invalid_api_key", "bad key")), Fault::Key);
    assert_eq!(read("429 X", "Retry-After: 30\r\n", &err("rate_limit_exceeded", "slow")), Fault::Busy(Some(30)));
    assert_eq!(read("429 X", "", &err("insufficient_quota", "no credit")), Fault::Money);
    assert_eq!(read("400 X", "", &err("billing_hard_limit_reached", "limit")), Fault::Money);
    assert_eq!(read("400 X", "", &err("moderation_blocked", "no")), Fault::Refused("no".into()));
    assert!(matches!(read("404 X", "", &err("model_not_found", "gone")), Fault::Wrong(_)));
    assert!(matches!(read("302 X", "Location: http://127.0.0.1:1/\r\n", ""), Fault::Wrong(_)));
    assert!(matches!(read("500 X", "", "oops"), Fault::Unclear(_)));
    assert!(matches!(read("200 OK", "", "not json"), Fault::Unclear(_)));
    let empty = json!({ "data": [], "usage": { "input_tokens": 10, "output_tokens": 5 } }).to_string();
    assert!(matches!(read("200 OK", "", &empty), Fault::Useless(Some(u)) if u.out == 5));
    // An error that repeats the key never carries it on.
    let e = read("400 X", "", &err("x", &format!("key {KEY} is bad")));
    assert!(!format!("{e:?}").contains("LOCALTESTKEY"), "{e:?}");
}

#[test]
fn an_answer_cut_short_or_late_is_unclear_and_nobody_there_is_not() {
    let cut = "HTTP/1.1 200 OK\r\nContent-Length: 5000\r\nConnection: close\r\n\r\n{\"data\"".to_string();
    assert!(matches!(ask(&serve(cut, 0).0), Err(Fault::Unclear(_))));
    let (url, got) = serve(answer("200 OK", "", &made()), 4000);
    assert!(matches!(ask(&url), Err(Fault::Unclear(_))));
    // Sent once and only once.
    assert!(got.recv().is_ok() && got.recv_timeout(Duration::from_millis(300)).is_err());
    let nobody = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    assert!(matches!(ask(&format!("http://{nobody}")), Err(Fault::Offline(_))));
}

/// The one real portrait (about 4.3 cents). Ignored, so CI never runs it.
/// The game folder must hold one portrait waiting, asked for by the game's
/// own page, and the worker takes that single step and no other:
///
/// `AFM_PORTRAITS_REAL=<game folder> cargo test -p afm-ai real_portrait -- --ignored --nocapture`
///
/// A thread machine's proxy puts the key in itself, so the one sent here is
/// a stand-in. Nothing of it is printed.
#[test]
#[ignore = "pays for one real portrait; run alone with AFM_PORTRAITS_REAL set"]
fn real_portrait() {
    let Ok(home) = std::env::var("AFM_PORTRAITS_REAL") else {
        println!("skipped: AFM_PORTRAITS_REAL is empty");
        return;
    };
    assert!(!faking(), "the pretend service is on");
    let f = Folder::of(std::path::Path::new(&home));
    let jobs = f.waiting();
    assert_eq!(jobs.len(), 1, "one portrait may wait here, so only one is paid for");
    let painter = OpenAi::new(PaintKey::parse(KEY).unwrap()).with_proxy_from_env();
    let from = std::time::Instant::now();
    worker::Worker::new(f.clone(), Some(Box::new(painter))).step();
    let state = worker::State::read(&f);
    println!("{:.1} s, now {} {}", from.elapsed().as_secs_f64(), state.doing, state.note);
    let book = Book::read(&f.book()).unwrap();
    for it in book.items() {
        println!("{it:?}");
    }
    assert!(f.has(&jobs[0].1.pic) && f.waiting().is_empty());
}
