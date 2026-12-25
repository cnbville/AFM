//! The portraits' worker as a process of its own (`afm_game::studio`,
//! `docs/design/portraits.md`): the real program started with `--portraits`,
//! on the pretend picture service. Nothing here reaches the network. What is
//! checked: it is there only while portraits are on, AFM closing doesn't
//! lose the picture on its way, a killed worker never pays twice, and the key
//! stays between the app and the worker.

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use afm_ai::portraits::{Ask, Book, FakePainter, Folder, Job, Painter, PicId, RESERVE, Settings, State};
use afm_ai::spend::month_now;
use afm_game::Game;
use afm_game::studio::{KeyBox, NoBox, Studio, owns};
use serde_json::{Value, json};

const KEY: &str = "sk-proj-STUDIOzyxwvutsrqponmlkjihgfedcba-wxyz";

/// An empty game folder. Every test sets the same environment, so their
/// workers all run the pretend service, at 0.7 s a picture.
fn home(tag: &str) -> PathBuf {
    // SAFETY: the same values from every test, before any of them reads one.
    unsafe {
        std::env::set_var("AFM_PORTRAITS_FAKE", "1");
        std::env::set_var("AFM_PORTRAITS_FAKE_MS", "700");
    }
    let d = std::env::temp_dir().join(format!("afm-studio-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn studio(home: &Path, keys: Box<dyn KeyBox>) -> Studio {
    Studio::new(env!("CARGO_BIN_EXE_afm_play").into(), vec!["--portraits".into(), home.into()], home, keys)
}

fn pic(man: &str) -> PicId {
    PicId { world: "5".into(), man: man.into(), shot: "c1-2030".into() }
}

/// Portraits on, with these men waiting.
fn waiting(home: &Path, men: &[&str]) -> Folder {
    let f = Folder::of(home);
    f.set(&Settings { on: true, ..Settings::default() }).unwrap();
    let head = FakePainter::default().paint(&Ask { words: "a head", head: &[] }).unwrap().jpeg;
    for m in men {
        f.wait_for(&Job { pic: pic(m), name: m.to_string(), words: format!("Draw {m}."), after: None }, &head).unwrap();
    }
    f
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let t = Instant::now();
    while !done() {
        assert!(t.elapsed() < Duration::from_secs(30), "{what} took too long");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn kill(pid: u32) {
    assert!(std::process::Command::new("kill").args(["-9", &pid.to_string()]).status().unwrap().success());
}

fn status(s: &mut Studio, g: &mut Game) -> Value {
    serde_json::from_str(&s.call("portraits_status", &json!({}), |c, a| g.call(c, a).map(|v| v.to_string())).unwrap())
        .unwrap()
}

#[test]
fn the_worker_is_there_only_while_portraits_are_on() {
    let h = home("on");
    let (mut s, mut g) = (studio(&h, Box::new(NoBox)), Game::new(h.clone()));
    s.wake();
    let v = status(&mut s, &mut g);
    assert_eq!((s.pid(), &v["running"], &v["worker"]["doing"]), (None, &json!(false), &json!("off")));
    let f = waiting(&h, &["a", "b"]);
    s.wake();
    assert!(s.pid().is_some());
    until("two portraits", || f.has(&pic("a")) && f.has(&pic("b")) && f.waiting().is_empty());
    until("the worker's rest", || State::read(&f).doing == "idle");
    let v = status(&mut s, &mut g);
    assert_eq!((&v["running"], &v["made"], &v["spent"]), (&json!(true), &json!(2), &json!(0.08563)));
    drop(s);
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn closing_afm_keeps_the_portrait_on_its_way() {
    let h = home("close");
    let f = waiting(&h, &["a", "b"]);
    let mut s = studio(&h, Box::new(NoBox));
    s.wake();
    until("the first request", || State::read(&f).doing == "making");
    // AFM is gone, and started again at once: the new worker waits until the
    // old one has kept its picture.
    drop(s);
    let mut s = studio(&h, Box::new(NoBox));
    s.wake();
    until("both portraits", || f.has(&pic("a")) && f.has(&pic("b")) && f.waiting().is_empty());
    until("the book", || Book::read(&f.book()).unwrap().month(&month_now()).made == 2);
    assert_eq!(Book::read(&f.book()).unwrap().items().len(), 2, "each was asked for once");
    drop(s);
    let _ = std::fs::remove_dir_all(&h);
}

#[test]
fn a_killed_worker_never_pays_twice() {
    let h = home("killed");
    let f = waiting(&h, &["a", "b"]);
    let mut s = studio(&h, Box::new(NoBox));
    s.wake();
    until("the first request", || State::read(&f).doing == "making");
    let old = s.pid().unwrap();
    kill(old);
    // The next word from the page starts another one.
    until("a fresh worker", || {
        s.wake();
        s.pid().is_some_and(|p| p != old)
    });
    until("the second portrait", || f.has(&pic("b")) && f.waiting().is_empty());
    let book = Book::read(&f.book()).unwrap();
    assert_eq!(book.items().iter().filter(|i| i.pic == pic("a").path()).count(), 1, "sent again by itself");
    let m = book.month(&month_now());
    assert_eq!((m.made, m.maybe, m.nano > RESERVE), (1, 1, true));
    assert!(!f.has(&pic("a")));
    drop(s);
    let _ = std::fs::remove_dir_all(&h);
}

/// A Keychain in memory, and how often it was asked.
#[derive(Clone, Default)]
struct Box1(Arc<Mutex<(Option<String>, u32)>>);

impl KeyBox for Box1 {
    fn get(&self) -> Result<Option<String>, String> {
        let mut b = self.0.lock().unwrap();
        b.1 += 1;
        Ok(b.0.clone())
    }
    fn set(&self, key: &str) -> Result<(), String> {
        self.0.lock().unwrap().0 = Some(key.into());
        Ok(())
    }
    fn clear(&self) -> Result<(), String> {
        self.0.lock().unwrap().0 = None;
        Ok(())
    }
}

#[test]
fn the_key_stays_between_the_app_and_the_worker() {
    let h = home("key");
    let mut g = Game::new(h.clone());
    let keys = Box1::default();
    let mut s = studio(&h, Box::new(keys.clone()));
    let mut heard = Vec::new();
    let mut call = |s: &mut Studio, cmd: &str, args: Value| {
        assert!(owns(cmd));
        s.call(cmd, &args, |c, a| {
            heard.push(format!("{c} {a}"));
            g.call(c, a).map(|v| v.to_string())
        })
    };
    assert!(call(&mut s, "portraits_key_set", json!({ "key": "sk-ant-api03-aaaaaaaaaaaaaaaaaaaaaaaa" })).is_err());
    let reply = call(&mut s, "portraits_key_set", json!({ "key": KEY })).unwrap();
    let v: Value = serde_json::from_str(&reply).unwrap();
    assert_eq!((&v["key"]["set"], &v["key"]["kept"], &v["key"]["tail"]), (&json!(true), &json!(true), &json!("wxyz")));
    assert!(!reply.contains(KEY));
    // Off, the Keychain is left alone; on, it is read once.
    let mut s = studio(&h, Box::new(keys.clone()));
    call(&mut s, "portraits_status", json!({})).unwrap();
    assert_eq!(keys.0.lock().unwrap().1, 0);
    waiting(&h, &[]);
    for _ in 0..3 {
        let v = call(&mut s, "portraits_status", json!({})).unwrap();
        assert!(v.contains("\"set\":true") && !v.contains(KEY));
    }
    assert_eq!(keys.0.lock().unwrap().1, 1);
    // Turned off by somebody who had them on: the Keychain is left alone at
    // the next start, until the portraits' own card is opened.
    Folder::of(&h).set(&Settings { on: false, agreed: vec!["5/c1".into()], ..Settings::default() }).unwrap();
    let mut s = studio(&h, Box::new(keys.clone()));
    call(&mut s, "portraits_status", json!({})).unwrap();
    assert_eq!(keys.0.lock().unwrap().1, 1);
    assert!(call(&mut s, "portraits_status", json!({ "card": true })).unwrap().contains("\"set\":true"));
    assert_eq!(keys.0.lock().unwrap().1, 2);
    let v = call(&mut s, "portraits_key_clear", json!({})).unwrap();
    assert!(v.contains("\"set\":false"));
    assert_eq!(keys.0.lock().unwrap().0, None);
    assert!(heard.iter().all(|c| !c.contains(KEY) && !c.contains("portraits_key")), "{heard:?}");
    drop(s);
    // Nor is it in any file of the game folder.
    let mut dirs = vec![h.clone()];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            if e.path().is_dir() {
                dirs.push(e.path());
            } else if let Ok(b) = std::fs::read(e.path()) {
                assert!(!b.windows(KEY.len()).any(|w| w == KEY.as_bytes()), "{}", e.path().display());
            }
        }
    }
    let _ = std::fs::remove_dir_all(&h);
}
