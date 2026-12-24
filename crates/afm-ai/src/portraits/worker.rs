//! The worker: makes the waiting portraits, one at a time.
//!
//! It runs in a process of its own (`serve_stdin`, AFM's program started
//! with `--portraits`), beside the game's. A load that replaces the game, a
//! crash of the game or quitting AFM never stops a request on its way: when
//! its pipe closes, the worker finishes the picture it is making, keeps it,
//! writes it in the book and ends.
//!
//! Before each request, in this order: you have portraits on, nothing has
//! stopped them, the picture isn't there and was not paid for before, the
//! month has room for it, the disk has room for it, and the book has it
//! written down. What a failure does next depends on whether it can have
//! cost money (`Fault`): a request that never left waits and goes again, one
//! that may be paid is counted and never sent again by itself, and two
//! unclear ones in a row stop the rest until you say to go on.

use std::fs::File;
use std::io::BufRead;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::library::{read_json, write_json};
use super::painter::counted;
use super::{Ask, Book, End, FakePainter, Fault, Folder, Job, OpenAi, PaintKey, Painter, RESERVE, now};
use crate::spend::month_now;

/// How often it looks for work when nobody tells it to.
const LOOK: Duration = Duration::from_secs(10);
/// How often it tries for the folder while another AFM's worker has it.
const LOCKED: Duration = Duration::from_millis(500);
/// The first wait after a request that never left or came too soon, and the
/// longest (each wait doubles).
const FIRST_WAIT: u64 = 15;
const LONGEST_WAIT: u64 = 600;
/// This many unclear ends in a row stop the rest (proposed, not confirmed).
pub const UNCLEAR_STOP: usize = 2;

/// What the worker is doing, for the screens (`state.json`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// "off", "no_key", "idle", "making", "retry" (it goes again by itself),
    /// "limit" (the month is full) or "stopped" (it waits for you).
    pub doing: String,
    /// Whose portrait is being made.
    pub who: String,
    /// The plain line for the screen.
    pub note: String,
    pub at: u64,
}

impl State {
    pub fn read(f: &Folder) -> State {
        read_json(&f.state()).unwrap_or_default()
    }
}

/// What the app tells the worker.
#[derive(Debug)]
pub enum Word {
    /// The key, or none any more.
    Key(Option<PaintKey>),
    /// Something changed: look now.
    Look,
}

pub(crate) struct Worker {
    folder: Folder,
    painter: Option<Box<dyn Painter>>,
    /// A stop, and your `go_on` when it came: a later one ends it.
    stop: Option<(String, u64)>,
    /// Requests in a row that never left or came too soon.
    tries: u32,
    not_before: Option<Instant>,
    shown: State,
}

impl Worker {
    /// The folder must be this worker's own by now (`hold`).
    pub(crate) fn new(folder: Folder, painter: Option<Box<dyn Painter>>) -> Worker {
        let mut w = Worker { folder, painter, stop: None, tries: 0, not_before: None, shown: State::default() };
        if let Err(e) = Book::read(&w.folder.book()).and_then(|mut b| b.close_lost()) {
            let go_on = w.folder.settings().go_on;
            w.stop = Some((e, go_on));
        }
        w
    }

    fn set_painter(&mut self, p: Option<Box<dyn Painter>>) {
        (self.painter, self.stop, self.tries, self.not_before) = (p, None, 0, None);
    }

    fn show(&mut self, doing: &str, who: &str, note: &str) {
        let s = State { doing: doing.into(), who: who.into(), note: note.into(), at: self.shown.at };
        if s != self.shown {
            self.shown = State { at: now(), ..s };
            let _ = write_json(&self.folder.state(), &self.shown);
        }
    }

    fn halt(&mut self, note: String, go_on: u64) -> Duration {
        self.show("stopped", "", &note);
        self.stop = Some((note, go_on));
        LOOK
    }

    /// Makes at most one portrait. Answers how long to wait before the next
    /// look.
    pub(crate) fn step(&mut self) -> Duration {
        let s = self.folder.settings();
        if !s.on {
            self.show("off", "", "");
            return LOOK;
        }
        if self.painter.is_none() {
            self.show("no_key", "", "Portraits need an OpenAI key.");
            return LOOK;
        }
        if let Some((note, at)) = self.stop.clone() {
            if s.go_on == at {
                self.show("stopped", "", &note);
                return LOOK;
            }
            (self.stop, self.tries, self.not_before) = (None, 0, None);
        }
        let mut book = match Book::read(&self.folder.book()) {
            Ok(b) => b,
            Err(e) => return self.halt(e, s.go_on),
        };
        // The first one that is still to be made. One there already, or paid
        // for before without your word to repeat it, leaves the list.
        let next = self.folder.waiting().into_iter().find(|(dir, job)| {
            let paid = book.last_paid(&job.pic.path()).map(|i| i.ask.clone());
            let due = !self.folder.has(&job.pic) && paid == job.after;
            if !due {
                let _ = std::fs::remove_dir_all(dir);
            }
            due
        });
        let Some((dir, job)) = next else {
            self.show("idle", "", "");
            return LOOK;
        };
        if book.unclear_run(s.go_on) >= UNCLEAR_STOP {
            let note = "OpenAI gave no clear answer twice in a row, so the rest wait until you say to go on.";
            return self.halt(note.into(), s.go_on);
        }
        let month = book.month(&month_now());
        let reserve = RESERVE.max(month.dearest);
        if month.nano + reserve > s.limit {
            self.show("limit", "", "This month's limit is reached. The rest wait for next month or a higher limit.");
            return LOOK;
        }
        if let Some(left) = self.not_before.and_then(|t| t.checked_duration_since(Instant::now())) {
            return left.min(LOOK);
        }
        let head = match std::fs::read(dir.join("head")) {
            Ok(h) => h,
            Err(_) => {
                let _ = std::fs::remove_dir_all(&dir);
                return Duration::ZERO;
            }
        };
        if let Err(e) = self.folder.room() {
            return self.halt(e, s.go_on);
        }
        let ask = match book.ask(&job.pic.path(), reserve) {
            Ok(a) => a,
            Err(e) => return self.halt(e, s.go_on),
        };
        self.show("making", &job.name, "");
        let (wait, end) = self.make(&job, &head, reserve, s.go_on);
        if let Err(e) = book.end(&ask, end.0, end.1, end.2, &end.3) {
            return self.halt(e, s.go_on);
        }
        if end.0 != End::Free {
            let _ = std::fs::remove_dir_all(&dir);
        }
        wait
    }

    /// Sends one request and sees to its picture. Answers the wait before the
    /// next look and the line for the book.
    #[allow(clippy::type_complexity)]
    fn make(
        &mut self,
        job: &Job,
        head: &[u8],
        reserve: u64,
        go_on: u64,
    ) -> (Duration, (End, u64, Option<super::Used>, String)) {
        let Some(p) = &self.painter else { return (LOOK, (End::Free, 0, None, String::new())) };
        let got = p.paint(&Ask { words: &job.words, head });
        if !matches!(got, Err(Fault::Offline(_) | Fault::Busy(_))) {
            (self.tries, self.not_before) = (0, None);
        }
        let free = |why: String| (End::Free, 0, None, why);
        match got {
            Ok(made) => {
                let nano = counted(made.used);
                match self.folder.keep(&job.pic, &made.jpeg) {
                    Ok(()) => (Duration::ZERO, (End::Made, nano, made.used, String::new())),
                    Err(e) => (Duration::ZERO, (End::Unclear, nano, made.used, e)),
                }
            }
            Err(Fault::Useless(used)) => {
                (Duration::ZERO, (End::Unclear, counted(used), used, "the answer had no picture".into()))
            }
            Err(Fault::Unclear(e)) => (Duration::ZERO, (End::Unclear, reserve, None, e)),
            Err(Fault::Refused(e)) => (Duration::ZERO, (End::Refused, reserve, None, e)),
            Err(Fault::Offline(e)) => {
                let wait = self.back_off(None);
                self.show("retry", &job.name, "OpenAI can't be reached. The portraits go on once it can.");
                (wait, free(e))
            }
            Err(Fault::Busy(after)) => {
                let wait = self.back_off(after);
                self.show("retry", &job.name, "OpenAI is busy. The portraits go on in a little while.");
                (wait, free("too many requests".into()))
            }
            Err(Fault::Key) => (self.halt("OpenAI did not accept the key.".into(), go_on), free("the key".into())),
            Err(Fault::Money) => {
                let note = "The OpenAI account has no credit left, or the key's own limit there is reached.";
                (self.halt(note.into(), go_on), free("the account's credit".into()))
            }
            Err(Fault::Wrong(e)) => (self.halt(format!("OpenAI did not take the request ({e})."), go_on), free(e)),
        }
    }

    fn back_off(&mut self, asked: Option<u64>) -> Duration {
        let own = (FIRST_WAIT << self.tries.min(6)).min(LONGEST_WAIT);
        self.tries += 1;
        let wait = Duration::from_secs(asked.unwrap_or(0).clamp(own, 3600));
        self.not_before = Some(Instant::now() + wait);
        wait.min(LOOK)
    }
}

/// The one worker's hold on the folder: two copies of AFM can't both spend
/// from one book. The system lets go of it when the process ends.
fn hold(folder: &Folder) -> Option<File> {
    std::fs::create_dir_all(folder.path()).ok()?;
    let f = File::options().create(true).truncate(false).write(true).open(folder.lock()).ok()?;
    f.try_lock().ok().map(|_| f)
}

/// Works until the app is gone: `words` closed. The picture on its way is
/// finished first.
pub(crate) fn run(
    folder: Folder,
    words: Receiver<Word>,
    painter: impl Fn(Option<PaintKey>) -> Option<Box<dyn Painter>>,
) {
    let mut key = None;
    let _held = loop {
        if let Some(f) = hold(&folder) {
            break f;
        }
        match words.recv_timeout(LOCKED) {
            Ok(Word::Key(k)) => key = k,
            Err(RecvTimeoutError::Disconnected) => return,
            _ => {}
        }
    };
    let mut w = Worker::new(folder, painter(key));
    let mut wait = Duration::ZERO;
    loop {
        // Everything said so far first, so a switch turned off or a key
        // taken away is heard before the next request.
        match words.recv_timeout(wait) {
            Ok(word) => {
                if let Word::Key(k) = word {
                    w.set_painter(painter(k));
                }
                wait = Duration::ZERO;
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        wait = w.step();
    }
}

/// One word on the worker's pipe: a line of JSON.
pub fn line(word: &Word) -> String {
    match word {
        Word::Key(k) => format!("{}\n", json!({ "key": k.as_ref().map(PaintKey::expose) })),
        Word::Look => "{}\n".into(),
    }
}

fn read_line(l: &str) -> Option<Word> {
    let v: Value = serde_json::from_str(l).ok()?;
    Some(match v.get("key") {
        Some(k) => Word::Key(k.as_str().and_then(|k| PaintKey::parse(k).ok())),
        None => Word::Look,
    })
}

/// The worker's process: words on standard input until the app closes it.
/// It prints nothing: once the app is gone nobody holds the other end.
pub fn serve_stdin(home: &Path) -> ! {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for l in std::io::stdin().lock().lines() {
            let Ok(l) = l else { return };
            if read_line(&l).is_some_and(|w| tx.send(w).is_err()) {
                return;
            }
        }
    });
    run(Folder::of(home), rx, |key| match FakePainter::from_env() {
        Some(f) => Some(Box::new(f)),
        None => key.map(|k| Box::new(OpenAi::new(k)) as Box<dyn Painter>),
    });
    std::process::exit(0)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::super::library::tests::{head, home, job};
    use super::super::{Painted, Settings};
    use super::*;

    /// The fake, counting what reaches it.
    struct Counting(FakePainter, Arc<AtomicU32>);
    impl Painter for Counting {
        fn paint(&self, ask: &Ask) -> Result<Painted, Fault> {
            self.1.fetch_add(1, Ordering::SeqCst);
            self.0.paint(ask)
        }
    }

    fn set_up(tag: &str, faults: Vec<Fault>, men: &[&str]) -> (Folder, Worker, Arc<AtomicU32>) {
        let f = Folder::of(&home(tag));
        f.set(&Settings { on: true, ..Settings::default() }).unwrap();
        for m in men {
            f.wait_for(&job(m), &head()).unwrap();
        }
        let n = Arc::new(AtomicU32::new(0));
        let w = Worker::new(f.clone(), Some(Box::new(Counting(FakePainter::failing(faults), n.clone()))));
        (f, w, n)
    }

    fn steps(w: &mut Worker, n: usize) {
        for _ in 0..n {
            w.step();
        }
    }

    fn month(f: &Folder) -> super::super::Month {
        Book::read(&f.book()).unwrap().month(&month_now())
    }

    #[test]
    fn it_makes_each_waiting_portrait_once() {
        let (f, mut w, n) = set_up("each", vec![], &["a", "b"]);
        steps(&mut w, 5);
        assert!(f.has(&job("a").pic) && f.has(&job("b").pic) && f.waiting().is_empty());
        assert_eq!(n.load(Ordering::SeqCst), 2);
        assert_eq!((month(&f).nano, month(&f).made), (2 * 42_815_000, 2));
        assert_eq!(State::read(&f).doing, "idle");
        // Asked for again: it is there, so nothing is sent.
        f.wait_for(&job("a"), &head()).unwrap();
        steps(&mut w, 2);
        assert_eq!((n.load(Ordering::SeqCst), f.waiting().len()), (2, 0));
    }

    #[test]
    fn off_or_without_a_key_nothing_is_sent() {
        let (f, mut w, n) = set_up("off", vec![], &["a"]);
        f.set(&Settings::default()).unwrap();
        steps(&mut w, 3);
        assert_eq!((n.load(Ordering::SeqCst), State::read(&f).doing.as_str()), (0, "off"));
        f.set(&Settings { on: true, ..Settings::default() }).unwrap();
        w.set_painter(None);
        steps(&mut w, 3);
        assert_eq!((State::read(&f).doing.as_str(), f.waiting().len()), ("no_key", 1));
        assert!(!f.book().exists());
    }

    #[test]
    fn the_month_never_goes_over_its_limit() {
        let (f, mut w, n) = set_up("limit", vec![], &["a", "b", "c"]);
        // Room for two at 4.3 cents; a third would start with 1.4 cents left.
        f.set(&Settings { on: true, limit: 100_000_000, ..Settings::default() }).unwrap();
        steps(&mut w, 6);
        assert_eq!((n.load(Ordering::SeqCst), f.waiting().len()), (2, 1));
        assert_eq!(State::read(&f).doing, "limit");
        assert!(month(&f).nano <= 100_000_000);
        // A higher limit lets it go on.
        f.set(&Settings { on: true, ..Settings::default() }).unwrap();
        steps(&mut w, 2);
        assert_eq!((n.load(Ordering::SeqCst), f.waiting().len()), (3, 0));
    }

    #[test]
    fn a_maybe_paid_portrait_is_never_sent_again_by_itself() {
        let (f, mut w, n) = set_up("unclear", vec![Fault::Unclear("cut off".into())], &["a"]);
        steps(&mut w, 1);
        assert_eq!((month(&f).nano, month(&f).maybe, f.waiting().len()), (RESERVE, 1, 0));
        f.wait_for(&job("a"), &head()).unwrap();
        steps(&mut w, 3);
        assert_eq!((n.load(Ordering::SeqCst), f.waiting().len()), (1, 0), "asked again without your word");
        // With your word, once.
        let after = Book::read(&f.book()).unwrap().last_paid(&job("a").pic.path()).map(|i| i.ask.clone());
        f.wait_for(&Job { after: after.clone(), ..job("a") }, &head()).unwrap();
        steps(&mut w, 1);
        assert!(f.has(&job("a").pic));
        assert_eq!(n.load(Ordering::SeqCst), 2);
        // The same word doesn't pay for a third.
        std::fs::remove_file(f.picture(&job("a").pic)).unwrap();
        f.wait_for(&Job { after, ..job("a") }, &head()).unwrap();
        steps(&mut w, 2);
        assert_eq!(n.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn two_unclear_ends_stop_the_rest_until_you_say_so() {
        let bad = Fault::Unclear("no answer".into());
        let (f, mut w, n) = set_up("twice", vec![bad.clone(), bad], &["a", "b", "c", "d"]);
        steps(&mut w, 6);
        assert_eq!((n.load(Ordering::SeqCst), State::read(&f).doing.as_str()), (2, "stopped"));
        assert_eq!(f.waiting().len(), 2);
        // Still stopped after AFM starts again.
        let mut w = Worker::new(f.clone(), Some(Box::new(FakePainter::default())));
        steps(&mut w, 2);
        assert_eq!(f.waiting().len(), 2);
        f.set(&Settings { on: true, go_on: now(), ..Settings::default() }).unwrap();
        steps(&mut w, 3);
        assert!(f.waiting().is_empty() && f.has(&job("d").pic));
    }

    #[test]
    fn a_request_that_never_left_costs_nothing_and_goes_again() {
        let (f, mut w, n) = set_up("offline", vec![Fault::Offline("no network".into()), Fault::Busy(Some(40))], &["a"]);
        steps(&mut w, 4);
        assert_eq!((n.load(Ordering::SeqCst), State::read(&f).doing.as_str()), (1, "retry"), "it waits first");
        assert_eq!((month(&f).nano, f.waiting().len()), (0, 1));
        w.not_before = None;
        steps(&mut w, 1);
        let left = w.not_before.unwrap() - Instant::now();
        assert!(left > Duration::from_secs(35), "the service's own wait: {left:?}");
        w.not_before = None;
        steps(&mut w, 1);
        assert!(f.has(&job("a").pic));
        assert_eq!(month(&f).nano, 42_815_000);
    }

    #[test]
    fn a_bad_key_stops_and_a_new_one_goes_on() {
        let (f, mut w, n) = set_up("key", vec![Fault::Key], &["a"]);
        steps(&mut w, 4);
        assert_eq!((n.load(Ordering::SeqCst), State::read(&f).doing.as_str()), (1, "stopped"));
        assert_eq!((month(&f).nano, f.waiting().len()), (0, 1));
        w.set_painter(Some(Box::new(FakePainter::default())));
        steps(&mut w, 1);
        assert!(f.has(&job("a").pic));
    }

    #[test]
    fn a_refused_man_is_counted_and_the_next_one_is_made() {
        let (f, mut w, _) = set_up("refused", vec![Fault::Refused("no".into())], &["a", "b"]);
        steps(&mut w, 2);
        assert!(!f.has(&job("a").pic) && f.has(&job("b").pic) && f.waiting().is_empty());
        assert_eq!(month(&f).nano, RESERVE + 42_815_000);
    }

    #[test]
    fn a_book_that_cant_be_written_sends_nothing() {
        let (f, mut w, n) = set_up("nobook", vec![], &["a"]);
        std::fs::create_dir_all(f.book()).unwrap();
        steps(&mut w, 3);
        assert_eq!((n.load(Ordering::SeqCst), State::read(&f).doing.as_str()), (0, "stopped"));
        assert_eq!(f.waiting().len(), 1);
    }

    #[test]
    fn a_stop_in_the_middle_of_a_request_never_pays_twice() {
        let f = Folder::of(&home("middle"));
        f.set(&Settings { on: true, ..Settings::default() }).unwrap();
        f.wait_for(&job("a"), &head()).unwrap();
        // Written down and sent; then the Mac lost power.
        Book::read(&f.book()).unwrap().ask(&job("a").pic.path(), RESERVE).unwrap();
        let n = Arc::new(AtomicU32::new(0));
        let mut w = Worker::new(f.clone(), Some(Box::new(Counting(FakePainter::default(), n.clone()))));
        steps(&mut w, 3);
        assert_eq!((n.load(Ordering::SeqCst), month(&f).nano, f.waiting().len()), (0, RESERVE, 0));
    }

    #[test]
    fn the_app_gone_the_portrait_on_its_way_is_still_kept() {
        struct Slow;
        impl Painter for Slow {
            fn paint(&self, ask: &Ask) -> Result<Painted, Fault> {
                std::thread::sleep(Duration::from_millis(400));
                FakePainter::default().paint(ask)
            }
        }
        let f = Folder::of(&home("gone"));
        f.set(&Settings { on: true, ..Settings::default() }).unwrap();
        for m in ["a", "b"] {
            f.wait_for(&job(m), &head()).unwrap();
        }
        let (tx, rx) = channel();
        let at = f.clone();
        let t = std::thread::spawn(move || run(at, rx, |_| Some(Box::new(Slow))));
        while State::read(&f).doing != "making" {
            std::thread::sleep(Duration::from_millis(5));
        }
        // A second worker on the same folder waits its turn.
        assert!(hold(&f).is_none());
        drop(tx);
        t.join().unwrap();
        assert!(f.has(&job("a").pic) && !f.has(&job("b").pic));
        assert_eq!((month(&f).made, month(&f).maybe, f.waiting().len()), (1, 0, 1));
        assert!(hold(&f).is_some());
    }

    #[test]
    fn the_key_goes_over_the_pipe_and_a_broken_one_is_no_key() {
        let k = PaintKey::parse("sk-proj-abcdefghijklmnopqrstuv").unwrap();
        assert!(matches!(read_line(line(&Word::Key(Some(k.clone()))).trim()), Some(Word::Key(Some(x))) if x == k));
        assert!(matches!(read_line(line(&Word::Key(None)).trim()), Some(Word::Key(None))));
        assert!(matches!(read_line("{\"key\":\"x\"}"), Some(Word::Key(None))));
        assert!(matches!(read_line(line(&Word::Look).trim()), Some(Word::Look)));
        assert!(read_line("junk").is_none());
    }
}
