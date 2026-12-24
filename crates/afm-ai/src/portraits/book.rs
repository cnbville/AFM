//! The portraits' spend book: `book.jsonl` in the portraits folder, one line
//! per event, only ever added to.
//!
//! A request's first line (`asked`) is on the disk before anything is sent,
//! with the money set aside for it, and a second line says how it ended. A
//! first line with no second one is a request whose end nobody saw: AFM or
//! the Mac stopped in between. It counts as paid, and its picture is never
//! asked for again on its own. Money is in nano, by calendar month in UTC,
//! as in the live talks book (`crate::spend`), and by the month a request was
//! sent in.
//!
//! The book never counts too little: a line that can't be read counts as one
//! picture, and a book that can't be opened stops everything.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::painter::Used;
use super::{RESERVE, now};
use crate::spend::month_of;

/// How a request ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    /// The picture came.
    Made,
    /// Turned away before any work, or never sent: nothing to pay.
    Free,
    /// The service would not draw him; counted, since a refusal can come
    /// after the work.
    Refused,
    /// No clear answer, or an answer with no picture: maybe paid.
    Unclear,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Line {
    /// The request.
    ask: String,
    at: u64,
    /// None on its first line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    end: Option<End>,
    /// Whose picture (`PicId::path`), on its first line.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pic: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    model: String,
    /// What it counts as from this line on.
    nano: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    used: Option<Used>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    why: String,
}

/// One request, both lines together.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub ask: String,
    pub pic: String,
    pub at: u64,
    pub nano: u64,
    /// None while it is on its way, or when nobody saw its end.
    pub end: Option<End>,
    pub why: String,
}

/// One month's count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Month {
    pub nano: u64,
    pub made: u32,
    /// Maybe paid: unclear, refused, on their way, or a line that can't be
    /// read.
    pub maybe: u32,
    /// The dearest picture made.
    pub dearest: u64,
}

pub struct Book {
    path: PathBuf,
    /// In the order they were sent.
    items: Vec<Item>,
    at: BTreeMap<String, usize>,
    /// Lines that can't be read, by the month of the line before.
    broken: BTreeMap<String, u32>,
    asks: u32,
}

impl Book {
    /// Reads the book. No file is a new book; a file that can't be opened is
    /// an error, and then nothing may be sent.
    pub fn read(path: &Path) -> Result<Book, String> {
        let mut b =
            Book { path: path.into(), items: Vec::new(), at: BTreeMap::new(), broken: BTreeMap::new(), asks: 0 };
        let mut bytes = Vec::new();
        match File::open(path) {
            Ok(mut f) => f.read_to_end(&mut bytes).map_err(unread)?,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(b),
            Err(e) => return Err(unread(e)),
        };
        let mut last = now();
        for raw in bytes.split(|&c| c == b'\n').filter(|l| !l.iter().all(u8::is_ascii_whitespace)) {
            match serde_json::from_slice::<Line>(raw) {
                Ok(l) => {
                    last = l.at;
                    b.take(l);
                }
                Err(_) => *b.broken.entry(month_of(last)).or_default() += 1,
            }
        }
        Ok(b)
    }

    fn take(&mut self, l: Line) {
        match (self.at.get(&l.ask), l.end) {
            (Some(&i), Some(end)) => {
                let it = &mut self.items[i];
                (it.end, it.nano, it.why) = (Some(end), l.nano, l.why);
            }
            (Some(_), None) => {}
            // An end whose first line is lost still counts.
            (None, end) => {
                self.at.insert(l.ask.clone(), self.items.len());
                self.items.push(Item { ask: l.ask, pic: l.pic, at: l.at, nano: l.nano, end, why: l.why });
            }
        }
    }

    /// Adds a line and waits until the disk has it.
    fn write(&mut self, l: Line) -> Result<(), String> {
        let put = || -> std::io::Result<()> {
            if let Some(d) = self.path.parent() {
                std::fs::create_dir_all(d)?;
            }
            let mut f = OpenOptions::new().create(true).read(true).append(true).open(&self.path)?;
            // A line cut short by a stop is ended first, so it can't take
            // this one with it.
            let mut text = Vec::new();
            if f.metadata()?.len() > 0 {
                f.seek(SeekFrom::End(-1))?;
                let mut end = [0u8];
                f.read_exact(&mut end)?;
                if end[0] != b'\n' {
                    text.push(b'\n');
                }
            }
            serde_json::to_writer(&mut text, &l)?;
            text.push(b'\n');
            f.write_all(&text)?;
            f.sync_all()
        };
        put().map_err(|e| format!("The portraits' spend book can't be written: {e}"))?;
        self.take(l);
        Ok(())
    }

    /// Writes a request down before it is sent, and gives its name.
    pub fn ask(&mut self, pic: &str, reserve: u64) -> Result<String, String> {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        self.asks += 1;
        let ask = format!("{nanos:x}-{}-{}", std::process::id(), self.asks);
        let first = Line {
            ask: ask.clone(),
            at: now(),
            end: None,
            pic: pic.into(),
            model: super::MODEL.into(),
            nano: reserve,
            used: None,
            why: String::new(),
        };
        self.write(first)?;
        Ok(ask)
    }

    /// Writes down how a request ended and what it counts as.
    pub fn end(&mut self, ask: &str, end: End, nano: u64, used: Option<Used>, why: &str) -> Result<(), String> {
        let l = Line {
            ask: ask.into(),
            at: now(),
            end: Some(end),
            pic: String::new(),
            model: String::new(),
            nano,
            used,
            why: why.into(),
        };
        self.write(l)
    }

    /// Closes the requests nobody saw the end of. Only the worker calls it,
    /// before its first request, while it holds the folder.
    pub fn close_lost(&mut self) -> Result<(), String> {
        let lost: Vec<(String, u64)> =
            self.items.iter().filter(|i| i.end.is_none()).map(|i| (i.ask.clone(), i.nano)).collect();
        for (ask, nano) in lost {
            self.end(&ask, End::Unclear, nano, None, "it was on its way when the portraits stopped")?;
        }
        Ok(())
    }

    pub fn month(&self, month: &str) -> Month {
        let broken = self.broken.get(month).copied().unwrap_or(0);
        let mut m = Month { nano: broken as u64 * RESERVE, maybe: broken, ..Month::default() };
        for i in self.items.iter().filter(|i| month_of(i.at) == month) {
            m.nano += i.nano;
            match i.end {
                Some(End::Made) => {
                    m.made += 1;
                    m.dearest = m.dearest.max(i.nano);
                }
                Some(End::Free) => {}
                _ => m.maybe += 1,
            }
        }
        m
    }

    /// The last request for this picture that can have cost money. While
    /// there is one, the picture is not asked for again unless you ask.
    pub fn last_paid(&self, pic: &str) -> Option<&Item> {
        self.items.iter().rev().find(|i| i.pic == pic && i.end != Some(End::Free))
    }

    /// How many requests in a row, the newest ones sent since `since`, ended
    /// without a clear answer.
    pub fn unclear_run(&self, since: u64) -> usize {
        self.items
            .iter()
            .rev()
            .filter(|i| i.end != Some(End::Free))
            .take_while(|i| i.at > since && i.end == Some(End::Unclear))
            .count()
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }
}

fn unread(e: std::io::Error) -> String {
    format!("The portraits' spend book can't be read, so no portrait is asked for: {e}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portraits::library::tests::home;
    use crate::spend::month_now;

    #[test]
    fn a_request_counts_from_before_it_is_sent() {
        let p = home("book").join("portraits/book.jsonl");
        let mut b = Book::read(&p).unwrap();
        let ask = b.ask("1/7-a/c1-2026", RESERVE).unwrap();
        // On the disk, whatever happens to this process now.
        let seen = Book::read(&p).unwrap();
        assert_eq!(seen.month(&month_now()), Month { nano: RESERVE, made: 0, maybe: 1, dearest: 0 });
        assert_eq!(seen.last_paid("1/7-a/c1-2026").unwrap().ask, ask);
        b.end(&ask, End::Made, 42_815_000, None, "").unwrap();
        let seen = Book::read(&p).unwrap();
        assert_eq!(seen.month(&month_now()), Month { nano: 42_815_000, made: 1, maybe: 0, dearest: 42_815_000 });
        assert_eq!(seen.month("2020-01"), Month::default());
    }

    #[test]
    fn a_request_nobody_saw_the_end_of_counts_as_paid() {
        let p = home("lost").join("book.jsonl");
        Book::read(&p).unwrap().ask("x", RESERVE).unwrap();
        let mut b = Book::read(&p).unwrap();
        b.close_lost().unwrap();
        let b = Book::read(&p).unwrap();
        assert_eq!(b.items()[0].end, Some(End::Unclear));
        assert_eq!(b.month(&month_now()).nano, RESERVE);
        assert!(b.last_paid("x").is_some());
        assert_eq!((b.unclear_run(0), b.unclear_run(now() + 5)), (1, 0));
    }

    #[test]
    fn a_request_turned_away_costs_nothing_and_blocks_nothing() {
        let p = home("free").join("book.jsonl");
        let mut b = Book::read(&p).unwrap();
        let ask = b.ask("x", RESERVE).unwrap();
        b.end(&ask, End::Free, 0, None, "no connection").unwrap();
        assert_eq!(b.month(&month_now()), Month::default());
        assert!(b.last_paid("x").is_none());
    }

    #[test]
    fn a_damaged_line_counts_as_a_picture_and_spoils_no_other() {
        let p = home("torn").join("book.jsonl");
        let mut b = Book::read(&p).unwrap();
        let ask = b.ask("x", RESERVE).unwrap();
        // A stop in the middle of a write.
        let mut whole = std::fs::read(&p).unwrap();
        whole.extend(b"{\"ask\":\"cut sh");
        std::fs::write(&p, whole).unwrap();
        b.end(&ask, End::Made, 1, None, "").unwrap();
        let b = Book::read(&p).unwrap();
        assert_eq!(b.month(&month_now()), Month { nano: RESERVE + 1, made: 1, maybe: 1, dearest: 1 });
        // A book that can't be opened is an error, never an empty book.
        std::fs::remove_file(&p).unwrap();
        std::fs::create_dir(&p).unwrap();
        assert!(Book::read(&p).is_err());
    }
}
