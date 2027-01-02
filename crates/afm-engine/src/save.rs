//! The world as a file (section 8, save and load): the whole `World`, every
//! random stream included, so a world read back plays on exactly as the one
//! written. The game imports a library world this way.
//!
//! Every file starts the same way:
//! - 8 bytes `AFMWORLD`, then the format version as a little-endian u32;
//! - a little-endian u32 length, then that many bytes of UTF-8 JSON: seed,
//!   history years, start year, git commit, date written, world date, and
//!   the writer's code time (`CODE_TIME`, since 2026-11-15).
//!
//! Format 1 (agreed with the section 8 build; every file before update 3):
//! then the world as MessagePack with named fields, as one zstd level 3
//! stream. Still read.
//!
//! Format 2 (update 3, faster saves): then a table of parts, a
//! little-endian u32 count and per part 32 bytes (an 8-byte name, the item
//! count, the offset in the file and the length, each a little-endian u64),
//! then the parts, each its own zstd level 3 stream of named MessagePack
//! with a check sum at its end (`packer`):
//! - `rest`: the world without the lists below (written empty);
//! - `alumni`, `news`: those lists whole;
//! - `seasons`: the stat book's player seasons, in pieces;
//! - `people`: the people, in pieces, in order.
//!
//! The parts are packed and unpacked on every core, and the pieces of a
//! list are read straight into one list. Named fields let a newer game read
//! an older file: a new field takes `#[serde(default)]`, a removed one is
//! ignored.
//!
//! Static text (`&'static str` fields: award names, reasons, tags) is
//! written as text and interned on load (`leaked`): each distinct string is
//! kept once for the life of the program.
//!
//! Not written, rebuilt or left empty on load: the trial game log
//! (`World::game_log`, trial tooling only).

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::Hash;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::mem::MaybeUninit;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use serde::de::{DeserializeOwned, DeserializeSeed, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::crew;
use crate::world::{Person, World};

pub const MAGIC: &[u8; 8] = b"AFMWORLD";
/// The format this game writes. It reads this one and format 1.
/// Version 3 uses the same named parts, but requires open learning support.
/// Continue writing version 2 for library worlds and standard careers.
pub const FORMAT_VERSION: u32 = 2;
pub const OPEN_FORMAT_VERSION: u32 = 3;
/// A world with an open past before anybody's career (`world/open_past.rs`):
/// the same parts. An older game would take it for a standard world, so it
/// says the file is newer. Its careers are saved in format 3.
pub const OPEN_WORLD_VERSION: u32 = 4;
/// The time of the commit this engine was built from ("2026-11-15 02:38
/// UTC", `build.rs`); none in a build without git. Written into every
/// world file's header as `code`.
pub const CODE_TIME: Option<&str> = option_env!("AFM_CODE_TIME");

/// The buffer between MessagePack and zstd, both ways: without it every
/// small value is its own call into zstd.
const BUFFER: usize = 1 << 20;
/// zstd's level: level 1 saves little time for 3% bigger files.
const LEVEL: i32 = 3;
/// Pieces per list: enough to keep every core busy to the end, small
/// enough that the packed pieces waiting to be written stay small.
const PEOPLE_PIECES: usize = 128;
const SEASON_PIECES: usize = 16;
/// The rest's place in the table of parts.
const REST: usize = 0;
/// Bytes per entry in the table of parts.
const ENTRY: usize = 32;

/// What the file says about its world, before the world itself.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldMeta {
    pub seed: u32,
    pub history_years: u32,
    pub start_year: i32,
    pub commit: String,
    pub written: String,
    pub world_date: String,
    /// A save's career: you and your team ("Pat Tester, Allen"); none in a
    /// world file.
    #[serde(default)]
    pub career: Option<String>,
    /// What the game's opening and library pages show about the file
    /// without loading it (the world's story, your team, the headlines),
    /// written by the game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<serde_json::Value>,
    /// A career that ever used the no-fire override (Settings, a test
    /// switch): the day it was first turned on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_fire: Option<String>,
    /// A career that ever used sandbox mode (Settings, a test switch): the
    /// day it was first turned on. Load game shows it as a badge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox: Option<String>,
    /// A career that ever used the in-game editor (Settings, a test tool):
    /// the day it was first turned on. Load game shows it as a badge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited: Option<String>,
    /// The writer's `CODE_TIME`: a game that can't read this world
    /// compares it with its own to tell a newer game's world from a
    /// damaged one. None in files written before it (2026-11-15).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Open development: the career's, or the world's own past
    /// (`WorldOptions::open_history`), which every career from it takes on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open_development: bool,
}

thread_local! {
    /// Set while this thread writes the `rest` part.
    static IN_PARTS: Cell<bool> = const { Cell::new(false) };
}

/// `#[serde(serialize_with = "crate::save::in_parts")]` on a list written
/// as its own part in format 2: empty inside the `rest` part.
pub fn in_parts<T: Serialize, S: Serializer>(v: &[T], s: S) -> Result<S::Ok, S::Error> {
    if IN_PARTS.with(Cell::get) { s.collect_seq(std::iter::empty::<&T>()) } else { v.serialize(s) }
}

/// One part of a format 2 file, as its table entry names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Rest,
    Alumni,
    News,
    Seasons,
    People,
}

impl Kind {
    const ALL: [Kind; 5] = [Kind::Rest, Kind::Alumni, Kind::News, Kind::Seasons, Kind::People];

    fn name(self) -> [u8; 8] {
        let s: &[u8] = match self {
            Kind::Rest => b"rest",
            Kind::Alumni => b"alumni",
            Kind::News => b"news",
            Kind::Seasons => b"seasons",
            Kind::People => b"people",
        };
        let mut n = [0u8; 8];
        n[..s.len()].copy_from_slice(s);
        n
    }
}

#[derive(Clone, Copy, Debug)]
struct Part {
    kind: Kind,
    /// Items in a list's piece; 1 for the rest.
    count: u64,
    offset: u64,
    len: u64,
}

/// A list cut into `pieces` runs of about the same length, in order.
fn cut<T>(v: &[T], pieces: usize) -> Vec<&[T]> {
    if v.is_empty() {
        return vec![v];
    }
    v.chunks(v.len().div_ceil(pieces)).collect()
}

/// Work shared out over the cores: each thread takes the next of `order`
/// until none is left or one fails.
struct Race<'a> {
    order: &'a [usize],
    next: AtomicUsize,
    stop: AtomicBool,
    /// The first that failed.
    error: Mutex<Option<std::io::Error>>,
    /// In a copy of the game: while it says so only the thread that took the
    /// first thing goes on (`stand_back`).
    back: Option<&'static AtomicBool>,
}

impl<'a> Race<'a> {
    fn new(order: &'a [usize]) -> Race<'a> {
        let back = if IN_COPY.load(Ordering::Relaxed) { *BACK.get().unwrap_or(&None) } else { None };
        Race { order, next: AtomicUsize::new(0), stop: AtomicBool::new(false), error: Mutex::new(None), back }
    }

    /// One thread a core, never more than there are things to do.
    fn threads(&self) -> usize {
        std::thread::available_parallelism().map_or(4, |n| n.get()).min(self.order.len()).max(1)
    }

    /// One thread's share.
    fn work(&self, job: impl Fn(usize) -> std::io::Result<()>) {
        let mut first = false;
        while !self.stop.load(Ordering::Relaxed) {
            let next = self.next.load(Ordering::Relaxed);
            if !first && (1..self.order.len()).contains(&next) && self.back.is_some_and(|b| b.load(Ordering::Relaxed)) {
                std::thread::sleep(std::time::Duration::from_millis(10));
                continue;
            }
            let n = self.next.fetch_add(1, Ordering::Relaxed);
            let Some(&i) = self.order.get(n) else { break };
            first |= n == 0;
            if let Err(e) = job(i) {
                self.stop.store(true, Ordering::Relaxed);
                self.error.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert(e);
            }
        }
    }

    fn end(self) -> std::io::Result<()> {
        self.error.into_inner().unwrap_or_else(|p| p.into_inner()).map_or(Ok(()), Err)
    }
}

/// Runs `job(i)` for every `i` in `order` on every core, the first in
/// `order` first. Stops at the first error and returns it.
pub(crate) fn on_every_core(order: &[usize], job: impl Fn(usize) -> std::io::Result<()> + Sync) -> std::io::Result<()> {
    let race = Race::new(order);
    let hands = (0..race.threads()).map(|_| Box::new(|| race.work(&job)) as crew::Hand).collect();
    crew::run(hands, || ())?;
    race.end()
}

/// Makes the few values a write reads that are made once, the first time
/// they are asked for. The game calls this before it forks an autosave: a
/// value another thread was just making would never be ready in the copy.
pub fn ready() {
    crate::world::ready_blanks();
    #[cfg(unix)]
    BACK.get_or_init(shared_word);
}

/// A word the game and the copies it forks share, where everything else is
/// each one's own after the fork: whether a copy stands back (`stand_back`).
static BACK: OnceLock<Option<&'static AtomicBool>> = OnceLock::new();
/// Whether this process is a copy writing a save.
static IN_COPY: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
fn shared_word() -> Option<&'static AtomicBool> {
    // SAFETY: a page of zeros of its own, never given back; zero is `false`.
    unsafe {
        let (rw, how) = (libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED | libc::MAP_ANON);
        let at = libc::mmap(std::ptr::null_mut(), size_of::<AtomicBool>(), rw, how, -1, 0);
        (at != libc::MAP_FAILED).then(|| &*at.cast::<AtomicBool>())
    }
}

/// Days are about to play beside a copy that writes a save, or are done:
/// while they play the copy packs on one core and leaves the others to them.
/// On every core it made a day take twice as long, a low priority or not.
pub fn stand_back(yes: bool) {
    if let Some(Some(b)) = BACK.get() {
        b.store(yes, Ordering::Relaxed);
    }
}

/// Writes the world to `path` in format 2 (see the module notes), with the
/// game's card for it in the header.
pub fn write_world(
    w: &World,
    path: &Path,
    commit: &str,
    written: &str,
    card: Option<serde_json::Value>,
) -> std::io::Result<()> {
    write(w, path, commit, written, card, None)
}

/// `write_world` for a copy of the game that leaves once the file is written
/// (`autosave.rs`). The copy shares the game's memory, and a day writes a
/// line on every person, so a day played while the people are still shared
/// is copied whole (2 GB on a full world). So the copy first puts the list
/// of people aside in a file as it stands in memory (`Aside`), gives its
/// memory back and calls `people_done`, all before it packs anything: from
/// there the game's days play on beside it. Packing it first instead took
/// five times as long.
///
/// # Safety
/// The people are gone from this process after it: only a copy that reads
/// no world again and leaves without freeing one (`_exit`) may call it.
#[cfg(unix)]
pub unsafe fn write_world_from_copy(
    w: &World,
    path: &Path,
    commit: &str,
    written: &str,
    card: Option<serde_json::Value>,
    people_done: &(dyn Fn() + Sync),
) -> std::io::Result<()> {
    write(w, path, commit, written, card, Some(people_done))
}

/// A list put aside in a file of its own beside the save, as its items stand
/// in memory: nothing but this process can read it, and it is gone with it.
#[cfg(unix)]
struct Aside {
    side: Side,
    /// The bytes before each piece.
    starts: Vec<u64>,
}

#[cfg(unix)]
impl Aside {
    /// Writes every piece on every core and gives its memory back. An error
    /// leaves the list as it was only where nothing was given back yet, so
    /// the whole file is written before any is.
    ///
    /// # Safety
    /// Nobody may read the pieces, or free the list they are in, once this
    /// answers `Ok`.
    unsafe fn put<T: Sync>(pieces: &[&[T]], save: &Path) -> std::io::Result<Aside> {
        use std::os::unix::fs::FileExt;
        let side = Side::beside(save, "people")?;
        let mut starts = Vec::with_capacity(pieces.len());
        let mut at = 0;
        for p in pieces {
            starts.push(at);
            at += size_of_val(*p) as u64;
        }
        let order: Vec<usize> = (0..pieces.len()).collect();
        on_every_core(&order, |i| {
            let p = pieces[i];
            // SAFETY: the piece's own memory, read as it is.
            let bytes = unsafe { std::slice::from_raw_parts(p.as_ptr().cast::<u8>(), size_of_val(p)) };
            side.file.write_all_at(bytes, starts[i])
        })?;
        for p in pieces {
            // SAFETY: the caller's promise.
            unsafe { give_back(p) };
        }
        Ok(Aside { side, starts })
    }

    /// Piece `i` back in memory, `n` items. They are the list's own, on
    /// loan: what they point at is still where it was, and none is dropped.
    fn back<T>(&self, i: usize, n: usize) -> std::io::Result<Vec<MaybeUninit<T>>> {
        use std::os::unix::fs::FileExt;
        let mut v: Vec<MaybeUninit<T>> = Vec::with_capacity(n);
        // SAFETY: room for `n` items, filled with the bytes of `n` items
        // before anybody reads one.
        unsafe {
            let room = std::slice::from_raw_parts_mut(v.as_mut_ptr().cast::<u8>(), n * size_of::<T>());
            self.side.file.read_exact_at(room, self.starts[i])?;
            v.set_len(n);
        }
        Ok(v)
    }
}

/// Gives the memory a list's piece fills back to the system: the whole pages
/// in it. What a page shares with another piece stays.
///
/// # Safety
/// Nobody may read the piece, or free the list it is in, after this.
#[cfg(unix)]
unsafe fn give_back<T>(piece: &[T]) {
    // SAFETY: asks the system for one of its numbers.
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) as usize;
    let at = piece.as_ptr_range();
    let (from, to) = ((at.start as usize).next_multiple_of(page), at.end as usize / page * page);
    if from < to {
        // SAFETY: whole pages inside the piece, which the caller is done with.
        unsafe { libc::munmap(from as *mut libc::c_void, to - from) };
    }
}

/// Writes the file. `people_done`: from a copy of the game, which puts the
/// people aside first (`write_world_from_copy`).
fn write(
    w: &World,
    path: &Path,
    commit: &str,
    written: &str,
    card: Option<serde_json::Value>,
    people_done: Option<&(dyn Fn() + Sync)>,
) -> std::io::Result<()> {
    let meta = WorldMeta {
        seed: w.options.seed,
        history_years: w.options.history_years,
        start_year: w.options.start_year,
        commit: commit.to_string(),
        written: written.to_string(),
        world_date: w.today.to_string(),
        career: w.career.as_ref().map(|c| {
            let team = w.seat.and_then(|s| match s.level {
                crate::calendar::Level::Nfl => s.nfl_team.map(|t| w.nfl_team_name(t)),
                crate::calendar::Level::College => s.program.map(|p| w.program_name(p).to_string()),
                crate::calendar::Level::HighSchool => s.program.map(|h| w.school_name(h).to_string()),
                _ => None,
            });
            team.map_or(c.you.name.clone(), |t| format!("{}, {t}", c.you.name))
        }),
        card,
        no_fire: w.career.as_ref().and_then(|c| c.no_fire_since).map(|d| d.to_string()),
        sandbox: w.career.as_ref().and_then(|c| c.sandbox.since).map(|d| d.to_string()),
        edited: w.career.as_ref().and_then(|c| c.editor.since).map(|d| d.to_string()),
        code: CODE_TIME.map(str::to_string),
        open_development: w.open_development(),
    };
    // The parts in table order; the biggest single parts come first, so
    // they start first.
    let seasons = cut(&w.stats.seasons, SEASON_PIECES);
    let people = cut(&w.people, PEOPLE_PIECES);
    let mut parts = vec![
        Part { kind: Kind::Rest, count: 1, offset: 0, len: 0 },
        Part { kind: Kind::Alumni, count: w.alumni.len() as u64, offset: 0, len: 0 },
        Part { kind: Kind::News, count: w.news.len() as u64, offset: 0, len: 0 },
    ];
    parts.extend(seasons.iter().map(|s| Part { kind: Kind::Seasons, count: s.len() as u64, offset: 0, len: 0 }));
    parts.extend(people.iter().map(|s| Part { kind: Kind::People, count: s.len() as u64, offset: 0, len: 0 }));

    let mut head = Vec::new();
    head.extend_from_slice(MAGIC);
    let format = match w.open_development() {
        true if w.career.is_none() => OPEN_WORLD_VERSION,
        true => OPEN_FORMAT_VERSION,
        false => FORMAT_VERSION,
    };
    head.extend_from_slice(&format.to_le_bytes());
    let json = serde_json::to_vec(&meta).map_err(std::io::Error::other)?;
    head.extend_from_slice(&(json.len() as u32).to_le_bytes());
    head.extend_from_slice(&json);
    head.extend_from_slice(&(parts.len() as u32).to_le_bytes());
    let table_at = head.len() as u64;
    head.resize(head.len() + parts.len() * ENTRY, 0);
    let mut file = std::fs::File::create(path)?;
    file.write_all(&head)?;

    let first_person = 3 + seasons.len();
    #[cfg(unix)]
    let aside = match people_done {
        // SAFETY: a copy of the game, which reads no person again in place
        // (`write_world_from_copy`): below only through `Aside::back`.
        Some(done) => {
            let a = unsafe { Aside::put(&people, path)? };
            done();
            IN_COPY.store(true, Ordering::Relaxed);
            Some(a)
        }
        None => None,
    };
    #[cfg(not(unix))]
    let _ = people_done;
    // Each part's named MessagePack, through the buffer.
    let encode = |i: usize, out: &mut dyn Write| -> std::io::Result<()> {
        let mut b = BufWriter::with_capacity(BUFFER, out);
        let r = match parts[i].kind {
            Kind::Rest => {
                IN_PARTS.with(|p| p.set(true));
                let r = rmp_serde::encode::write_named(&mut b, w);
                IN_PARTS.with(|p| p.set(false));
                r
            }
            Kind::Alumni => rmp_serde::encode::write_named(&mut b, &w.alumni),
            Kind::News => rmp_serde::encode::write_named(&mut b, &w.news),
            Kind::Seasons => rmp_serde::encode::write_named(&mut b, seasons[i - 3]),
            #[cfg(unix)]
            Kind::People if let Some(a) = &aside => {
                let k = i - first_person;
                let back = a.back::<Person>(k, people[k].len())?;
                // SAFETY: whole items, read back as they were written.
                let back: &[Person] = unsafe { std::slice::from_raw_parts(back.as_ptr().cast(), back.len()) };
                rmp_serde::encode::write_named(&mut b, back)
            }
            Kind::People => rmp_serde::encode::write_named(&mut b, people[i - first_person]),
        };
        r.map_err(std::io::Error::other)?;
        b.flush()
    };
    // Each part is packed on its own core; this thread writes each packed
    // part whole wherever the file has got to, and the table says where.
    // The queue to it is short, so few packed parts wait in memory. An
    // autosave runs this in a forked copy of the game, so the threads are a
    // crew's (`crew`). The rest is one part of several hundred MB: it packs
    // into a file of its own and joins the save after the others, since an
    // autosave would hold it in memory beside the game.
    let mut spots = vec![(0u64, 0u64); parts.len()];
    let rest = Side::beside(path, "rest")?;
    let order: Vec<usize> = (0..parts.len()).collect();
    let race = Race::new(&order);
    let (tx, rx) = std::sync::mpsc::sync_channel::<(usize, Vec<u8>)>(2);
    let hands = (0..race.threads())
        .map(|_| {
            // Each packer has a sender of its own: the queue ends with the
            // last of them.
            let (tx, race, encode, rest) = (tx.clone(), &race, &encode, &rest);
            Box::new(move || {
                race.work(|i| {
                    if i == REST {
                        let mut z = packer(BufWriter::with_capacity(BUFFER, &rest.file))?;
                        encode(i, &mut z)?;
                        return z.finish()?.flush();
                    }
                    let mut z = packer(Vec::new())?;
                    encode(i, &mut z)?;
                    tx.send((i, z.finish()?)).map_err(|_| std::io::Error::other("the save's writer stopped"))
                })
            }) as crew::Hand
        })
        .collect();
    drop(tx);
    let mut at = head.len() as u64;
    // The writing's own error first: it is why the packers stopped.
    crew::run(hands, || -> std::io::Result<()> {
        for (i, bytes) in rx {
            file.write_all(&bytes)?;
            spots[i] = (at, bytes.len() as u64);
            at += bytes.len() as u64;
        }
        Ok(())
    })??;
    race.end()?;
    let mut from = &rest.file;
    let len = from.stream_position()?;
    from.seek(SeekFrom::Start(0))?;
    std::io::copy(&mut from, &mut file)?;
    spots[REST] = (at, len);
    for (p, &(offset, len)) in parts.iter_mut().zip(&spots) {
        (p.offset, p.len) = (offset, len);
    }
    let mut table = Vec::with_capacity(parts.len() * ENTRY);
    for p in &parts {
        table.extend_from_slice(&p.kind.name());
        for x in [p.count, p.offset, p.len] {
            table.extend_from_slice(&x.to_le_bytes());
        }
    }
    file.seek(SeekFrom::Start(table_at))?;
    file.write_all(&table)?;
    file.flush()
}

/// One part's zstd stream, with a check sum of what it holds at its end: a
/// damaged stretch often still unpacks, into other names and numbers, and
/// only the sum tells (`ended`).
fn packer<W: Write>(to: W) -> std::io::Result<zstd::Encoder<'static, W>> {
    let mut z = zstd::Encoder::new(to, LEVEL)?;
    z.include_checksum(true)?;
    Ok(z)
}

/// A file that lives only while a save is written, beside it.
struct Side {
    file: std::fs::File,
    path: std::path::PathBuf,
}

impl Side {
    fn beside(save: &Path, ext: &str) -> std::io::Result<Side> {
        let path = save.with_extension(ext);
        let file = std::fs::File::options().read(true).write(true).create(true).truncate(true).open(&path)?;
        // Off the disk's list at once where an open file allows it, so a
        // save that is stopped halfway leaves nothing behind.
        #[cfg(unix)]
        std::fs::remove_file(&path)?;
        Ok(Side { file, path })
    }
}

impl Drop for Side {
    fn drop(&mut self) {
        if cfg!(not(unix)) {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// Reads a world file's header.
pub fn read_meta(path: &Path) -> std::io::Result<WorldMeta> {
    let mut f = BufReader::new(std::fs::File::open(path)?);
    header(&mut f).map(|h| h.0)
}

/// The header's JSON block and the format version.
fn header(f: &mut impl Read) -> std::io::Result<(WorldMeta, u32)> {
    let mut magic = [0u8; 8];
    f.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(std::io::Error::other("not an AFM world file"));
    }
    let mut n = [0u8; 4];
    f.read_exact(&mut n)?;
    let version = u32::from_le_bytes(n);
    if !(1..=OPEN_WORLD_VERSION).contains(&version) {
        return Err(std::io::Error::other(format!(
            "world file format {version}, this game reads up to {OPEN_WORLD_VERSION}: update the game"
        )));
    }
    f.read_exact(&mut n)?;
    let mut json = vec![0u8; u32::from_le_bytes(n) as usize];
    f.read_exact(&mut json)?;
    serde_json::from_slice(&json).map(|m| (m, version)).map_err(std::io::Error::other)
}

/// Reads a world to play on or measure, as the game does: the file, then what
/// its game didn't keep yet (`World::after_load`). Every tool that reads a
/// finished world reads it here. Until 2026-12-30 most read the file alone,
/// so on a world from before 22 December nobody's height counted for his spot
/// and men lacked the skills their spot doesn't use, which the game itself
/// had put right.
pub fn open_world(path: &Path) -> std::io::Result<World> {
    let mut w = read_world(path)?;
    w.after_load();
    Ok(w)
}

/// Reads a world written by `write_world`, in either format, as the file has
/// it: for a build that goes on where it stopped. To play a world on or
/// measure it, `open_world`.
pub fn read_world(path: &Path) -> std::io::Result<World> {
    let mut f = BufReader::new(std::fs::File::open(path)?);
    let (_, version) = header(&mut f)?;
    let mut w = if version == 1 {
        rmp_serde::decode::from_read(whole(f)?).map_err(std::io::Error::other)?
    } else {
        read_parts(path, &mut f)?
    };
    if (version >= OPEN_FORMAT_VERSION) != w.open_development() || w.open_development() && w.options.yearly_growth {
        return Err(std::io::Error::other("World version and player development rule disagree."));
    }
    // The game keeps no trial game log.
    w.options.keep_game_log = false;
    // A list read from a file has room for up to twice its rows. The coaches
    // of thirty years keep room for a season or two more.
    w.coaches.shrink_to(w.coaches.len() + w.coaches.len() / 16);
    // Coaches' pay from before it was kept in the year's own dollars.
    crate::world::staff::deals::into_year_money(&mut w);
    // Ground's areas come from the shared table, never the file.
    crate::world::ground::areas::place_schools(&mut w.high_schools);
    // The chain reaction (Ground GR21): each school's start and its name at
    // the build, here and not in the game's own load, so that a world a tool
    // plays on keeps its names too.
    crate::world::high_school::chain_after_load(&mut w);
    // A file from before the contract books (update 2, lane 6): fill them.
    crate::world::deals::ensure(&mut w);
    // A file from before lane 18: real junior posts and high school
    // coordinators.
    crate::world::staff::ensure_lane18(&mut w);
    // A file from before the new NIL scheme: this year's money refitted.
    crate::world::nil_bid::ensure(&mut w);
    // The college sports law, signed since this file was saved.
    crate::world::sports_act::after_load(&mut w);
    // A file from before the staffs' read of who leaves: read now, under the
    // law if it is signed.
    crate::world::who_leaves::after_load(&mut w);
    // A file from before the one store for infractions (lane IF1): the
    // built pieces' own lists move into it.
    crate::world::infractions::ensure(&mut w);
    // A world whose college cases were ruled before the fixes of 22
    // December 2026: its penalties heard again under today's rules, once.
    crate::world::infractions::case::review::after_load(&mut w);
    // A case that was open when you took your job, from before it became
    // yours, and a ruling kept without its numbers.
    crate::world::infractions::arrive::after_load(&mut w);
    // A suspension from before its games were counted.
    crate::world::infractions::suspension::after_load(&mut w);
    // A file from before the acts nothing can reach were let go.
    crate::world::infractions::store::after_load(&mut w);
    // A file from before your work followed a game to another day: the plans
    // for the games a storm has already moved.
    crate::world::moved::after_load(&mut w);
    // A file from before the program's bar (lane PB1): its bars replayed
    // from the seasons it keeps.
    crate::world::bar::after_load(&mut w);
    // A file from before every coach had the same ten attributes: what your
    // staff and you had read of a coach moves onto the ten.
    crate::world::ten::old::settle(&mut w);
    // A file from before its boss's goals followed the level: no bowl goal
    // below the FBS.
    crate::world::folk::bar_goals::after_load(&mut w);
    // A file from before pay went out week by week.
    crate::world::pro::pay::after_load(&mut w);
    // A file from before the playoffs paid the players.
    crate::world::pro::playoff_pay::after_load(&mut w);
    // A file from before families had wishes of their own.
    crate::world::family_say::after_load(&mut w);
    // A file from before the store of who led each game, saved in season.
    crate::world::led::after_load(&mut w);
    // A file from before a high schooler's other sports were one decision.
    crate::training::sports::after_load(&mut w);
    // A file from when a spot that doesn't count strength had its year of
    // lifting paid on 1 August: the part still ahead is his to earn, in the
    // game and in a tool that plays the world on.
    crate::training::after_load(&mut w);
    // A file from before the House designation was stored keeps its rule.
    crate::world::counts::designations_after_load(&mut w);
    // A file from before the measured fit (lane SF11): each job's norms.
    if w.system_norms == crate::world::systems::SystemNorms::default() {
        w.system_norms = crate::world::systems::system_norms(&w);
    }
    // A file from before individual practice: every player's flaws and
    // tools, drawn as a raw 14-year-old's and grown through his years.
    {
        use rayon::prelude::*;
        w.people.par_iter_mut().for_each(|p| crate::craft::ensure(&mut p.player));
    }
    Ok(w)
}

/// Whether `read_world` can read a file, without keeping a second world: every
/// part is read as what it holds and dropped, a list's items one at a time.
/// About as long as a load; what `read_world` does past reading isn't run.
pub fn check(path: &Path) -> std::io::Result<()> {
    let mut f = BufReader::new(std::fs::File::open(path)?);
    let (_, version) = header(&mut f)?;
    if version == 1 {
        // One stream: whole and well formed, as far as it can be told
        // without the world.
        return rmp_serde::decode::from_read::<_, serde::de::IgnoredAny>(whole(f)?)
            .map(|_| ())
            .map_err(std::io::Error::other);
    }
    let parts = table(&mut f)?;
    let mut order: Vec<usize> = (0..parts.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(parts[i].len));
    on_every_core(&order, |i| {
        let p = &parts[i];
        if p.kind == Kind::Rest {
            return unpack::<World>(path, p).map(drop);
        }
        let r = open_part(path, p)?;
        match p.kind {
            Kind::Rest => Ok(()),
            Kind::Alumni => tried(r, p.count, |w| &w.alumni),
            Kind::News => tried(r, p.count, |w| &w.news),
            Kind::People => tried(r, p.count, |w| &w.people[..]),
            Kind::Seasons => tried(r, p.count, |w| &w.stats.seasons),
        }
    })
}

/// One list read item by item, each dropped at once: every one reads and
/// there are `count` of them. `_list` only names the list's type.
fn tried<T: DeserializeOwned, L: AsRef<[T]> + ?Sized>(
    r: impl Read,
    count: u64,
    _list: fn(&World) -> &L,
) -> std::io::Result<()> {
    struct Each<T>(std::marker::PhantomData<T>);
    impl<'de, T: DeserializeOwned> Visitor<'de> for Each<T> {
        type Value = u64;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a list")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<u64, A::Error> {
            let mut n = 0;
            while seq.next_element::<T>()?.is_some() {
                n += 1;
            }
            Ok(n)
        }
    }
    let mut de = rmp_serde::Deserializer::new(r);
    let n = de.deserialize_seq(Each::<T>(std::marker::PhantomData)).map_err(std::io::Error::other)?;
    ended(de.into_inner())?;
    if n == count { Ok(()) } else { Err(bad("a list's length")) }
}

fn bad(why: &str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, format!("damaged world file: {why}"))
}

/// What every save and world is read from, whichever format its file has.
/// One type on purpose: the compiler builds the reading code of every type
/// a world holds (about 19,000 functions, 25 MB) once for each type of
/// stream it is read from, all in one piece that only one core can work on.
/// Two formats with a stream each, and the tests' reads from memory as a
/// third, took 27 of the test build's 34 minutes (2026-12-31).
type Stream = BufReader<Source>;

enum Source {
    Packed(zstd::Decoder<'static, BufReader<std::io::Take<std::fs::File>>>),
    #[cfg(test)]
    Bytes(std::io::Cursor<Vec<u8>>),
}

impl Read for Source {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Source::Packed(z) => z.read(buf),
            #[cfg(test)]
            Source::Bytes(b) => b.read(buf),
        }
    }
}

/// One part's zstd stream, opened on its own handle to the file.
fn open_part(path: &Path, p: &Part) -> std::io::Result<Stream> {
    let mut f = std::fs::File::open(path)?;
    f.seek(SeekFrom::Start(p.offset))?;
    let z = zstd::Decoder::new(f.take(p.len))?.single_frame();
    Ok(BufReader::with_capacity(BUFFER, Source::Packed(z)))
}

/// The one zstd stream of a format 1 file, from where its header ends.
fn whole(mut f: BufReader<std::fs::File>) -> std::io::Result<Stream> {
    let at = f.stream_position()?;
    let mut f = f.into_inner();
    f.seek(SeekFrom::Start(at))?;
    Ok(BufReader::with_capacity(BUFFER, Source::Packed(zstd::Decoder::new(f.take(u64::MAX))?)))
}

/// A stored value from memory, as a save's file gives it: what a test reads
/// back with, never `rmp_serde::from_slice` (`Stream` says why).
#[cfg(test)]
pub(crate) fn from_bytes<T: DeserializeOwned>(b: &[u8]) -> Result<T, rmp_serde::decode::Error> {
    let from = Source::Bytes(std::io::Cursor::new(b.to_vec()));
    rmp_serde::decode::from_read(BufReader::with_capacity(b.len().clamp(64, BUFFER), from))
}

fn unpack<T: DeserializeOwned>(path: &Path, p: &Part) -> std::io::Result<T> {
    let mut de = rmp_serde::Deserializer::new(open_part(path, p)?);
    let x = T::deserialize(&mut de).map_err(std::io::Error::other)?;
    ended(de.into_inner())?;
    Ok(x)
}

/// A part read to its last byte, where zstd holds its check sum against what
/// came out (`packer`; a file from before 31 December 2026 has none).
fn ended(mut r: impl Read) -> std::io::Result<()> {
    if r.read(&mut [0])? == 0 { Ok(()) } else { Err(bad("a part longer than what it holds")) }
}

/// Where every part of a format 2 file is, with one each of the parts there
/// is only one of.
fn table(f: &mut impl Read) -> std::io::Result<Vec<Part>> {
    let mut n = [0u8; 4];
    f.read_exact(&mut n)?;
    let mut table = vec![0u8; u32::from_le_bytes(n) as usize * ENTRY];
    f.read_exact(&mut table)?;
    let mut parts = Vec::new();
    for e in table.chunks(ENTRY) {
        let word = |k: usize| u64::from_le_bytes(e[8 + 8 * k..16 + 8 * k].try_into().unwrap());
        let kind = Kind::ALL.into_iter().find(|k| k.name() == e[..8]).ok_or_else(|| {
            std::io::Error::other("this world file has parts this game does not know: update the game")
        })?;
        parts.push(Part { kind, count: word(0), offset: word(1), len: word(2) });
    }
    if [Kind::Rest, Kind::Alumni, Kind::News].iter().any(|k| parts.iter().filter(|p| p.kind == *k).count() != 1) {
        return Err(bad("the table of parts"));
    }
    Ok(parts)
}

/// A format 2 world: the table, then every part on every core.
fn read_parts(path: &Path, f: &mut impl Read) -> std::io::Result<World> {
    let parts = table(f)?;
    let one = |k: Kind| parts.iter().find(|p| p.kind == k).copied().ok_or_else(|| bad("the table of parts"));
    let (rest, alumni, news) = (one(Kind::Rest)?, one(Kind::Alumni)?, one(Kind::News)?);
    let pieces = |k: Kind| -> Vec<usize> { parts.iter().filter(|p| p.kind == k).map(|p| p.count as usize).collect() };
    let (n_people, n_seasons) = (pieces(Kind::People).iter().sum(), pieces(Kind::Seasons).iter().sum());
    let mut people = Vec::with_capacity(n_people);
    let mut seasons = Vec::with_capacity(n_seasons);
    let (world, alumni_v, news_v) = {
        let people_in = Fill::split(&mut people, &pieces(Kind::People));
        let seasons_in = Fill::split(&mut seasons, &pieces(Kind::Seasons));
        let world = Mutex::new(None);
        let alumni_v = Mutex::new(None);
        let news_v = Mutex::new(None);
        // Each piece's place in its list.
        let mut place = vec![0; parts.len()];
        let mut seen = [0usize; 2];
        for (i, p) in parts.iter().enumerate() {
            if let k @ (Kind::People | Kind::Seasons) = p.kind {
                let s = &mut seen[(k == Kind::People) as usize];
                place[i] = *s;
                *s += 1;
            }
        }
        // The longest parts first.
        let mut order: Vec<usize> = (0..parts.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(parts[i].len));
        on_every_core(&order, |i| {
            let p = &parts[i];
            match p.kind {
                Kind::Rest => *world.lock().unwrap() = Some(unpack::<World>(path, p)?),
                Kind::Alumni => *alumni_v.lock().unwrap() = Some(unpack::<Vec<_>>(path, p)?),
                Kind::News => *news_v.lock().unwrap() = Some(unpack::<Vec<_>>(path, p)?),
                Kind::People => people_in[place[i]].lock().unwrap().read(open_part(path, p)?)?,
                Kind::Seasons => seasons_in[place[i]].lock().unwrap().read(open_part(path, p)?)?,
            }
            Ok(())
        })?;
        let world: World = world.into_inner().unwrap().ok_or_else(|| bad("no rest"))?;
        let alumni_v: Vec<_> = alumni_v.into_inner().unwrap().ok_or_else(|| bad("no alumni"))?;
        let news_v: Vec<_> = news_v.into_inner().unwrap().ok_or_else(|| bad("no news"))?;
        if alumni_v.len() as u64 != alumni.count || news_v.len() as u64 != news.count || rest.count != 1 {
            return Err(bad("a list's length"));
        }
        let people_in = Fill::full(people_in)?;
        let seasons_in = Fill::full(seasons_in)?;
        // Both lists are whole: their items stay in them.
        people_in.into_iter().for_each(std::mem::forget);
        seasons_in.into_iter().for_each(std::mem::forget);
        (world, alumni_v, news_v)
    };
    // Every slot of both lists holds an item (`Fill::full`).
    unsafe {
        people.set_len(n_people);
        seasons.set_len(n_seasons);
    }
    let mut w = world;
    w.people = people.into();
    w.alumni = alumni_v;
    w.news = news_v;
    w.stats.seasons = seasons;
    Ok(w)
}

/// One piece of a list read in place: its run of the list's spare room and
/// how many items are in it so far. Dropped before it is kept, it drops the
/// items it holds.
pub(crate) struct Fill<'a, T> {
    slots: &'a mut [MaybeUninit<T>],
    n: usize,
}

impl<'a, T> Fill<'a, T> {
    /// The spare room of `v` (with capacity for every piece) cut into runs.
    pub(crate) fn split(v: &'a mut Vec<T>, counts: &[usize]) -> Vec<Mutex<Fill<'a, T>>> {
        let mut room = v.spare_capacity_mut();
        counts
            .iter()
            .map(|&c| {
                let (a, b) = std::mem::take(&mut room).split_at_mut(c);
                room = b;
                Mutex::new(Fill { slots: a, n: 0 })
            })
            .collect()
    }

    /// The runs, once every one is full.
    pub(crate) fn full(fills: Vec<Mutex<Fill<'a, T>>>) -> std::io::Result<Vec<Fill<'a, T>>> {
        let fills: Vec<Fill<T>> = fills.into_iter().map(|f| f.into_inner().unwrap()).collect();
        if fills.iter().any(|f| f.n != f.slots.len()) {
            return Err(bad("a piece shorter than the table says"));
        }
        Ok(fills)
    }

    pub(crate) fn read(&mut self, r: impl Read) -> std::io::Result<()>
    where
        T: DeserializeOwned,
    {
        let mut de = rmp_serde::Deserializer::new(r);
        DeserializeSeed::deserialize(&mut *self, &mut de).map_err(std::io::Error::other)?;
        ended(de.into_inner())
    }
}

impl<T> Drop for Fill<'_, T> {
    fn drop(&mut self) {
        for s in &mut self.slots[..self.n] {
            // The first `n` slots hold items.
            unsafe { s.assume_init_drop() }
        }
    }
}

impl<'de, T: DeserializeOwned> DeserializeSeed<'de> for &mut Fill<'_, T> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_seq(self)
    }
}

impl<'de, T: DeserializeOwned> Visitor<'de> for &mut Fill<'_, T> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a list")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        while let Some(x) = seq.next_element::<T>()? {
            let Some(slot) = self.slots.get_mut(self.n) else {
                return Err(serde::de::Error::custom("a piece longer than the table says"));
            };
            slot.write(x);
            self.n += 1;
        }
        Ok(())
    }
}

/// Static text read back from a file: each distinct string kept once. Each
/// thread reading a file keeps the strings it has met, so the threads
/// reading the parts rarely wait on each other for the shared pool.
fn intern(s: String) -> &'static str {
    thread_local! {
        static MET: std::cell::RefCell<HashSet<&'static str>> = std::cell::RefCell::new(HashSet::new());
    }
    if let Some(k) = MET.with(|m| m.borrow().get(s.as_str()).copied()) {
        return k;
    }
    let k = pooled(s);
    MET.with(|m| m.borrow_mut().insert(k));
    k
}

fn pooled(s: String) -> &'static str {
    static POOL: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
    let mut pool = POOL.lock().unwrap();
    let pool = pool.get_or_insert_with(HashSet::new);
    if let Some(&k) = pool.get(s.as_str()) {
        return k;
    }
    let k: &'static str = Box::leak(s.into_boxed_str());
    pool.insert(k);
    k
}

/// A type that holds static text, read through its owned twin.
pub trait FromOwned: Sized {
    type Owned: for<'de> Deserialize<'de>;
    fn leak(o: Self::Owned) -> Self;
}

impl FromOwned for &'static str {
    type Owned = String;
    fn leak(o: String) -> Self {
        intern(o)
    }
}

macro_rules! plain {
    ($($t:ty),*) => {$(
        impl FromOwned for $t {
            type Owned = $t;
            fn leak(o: $t) -> Self { o }
        }
    )*};
}
plain!(i32, u32, u64, usize, f64, f32, bool, String, crate::calendar::Date);

impl<T: FromOwned> FromOwned for Vec<T> {
    type Owned = Vec<T::Owned>;
    fn leak(o: Self::Owned) -> Self {
        o.into_iter().map(T::leak).collect()
    }
}

impl<T: FromOwned> FromOwned for Option<T> {
    type Owned = Option<T::Owned>;
    fn leak(o: Self::Owned) -> Self {
        o.map(T::leak)
    }
}

impl<T: FromOwned, const N: usize> FromOwned for [T; N]
where
    [T::Owned; N]: for<'de> Deserialize<'de>,
{
    type Owned = [T::Owned; N];
    fn leak(o: Self::Owned) -> Self {
        o.map(T::leak)
    }
}

impl<K: FromOwned + Eq + Hash, V: FromOwned> FromOwned for HashMap<K, V>
where
    K::Owned: Eq + Hash,
{
    type Owned = HashMap<K::Owned, V::Owned>;
    fn leak(o: Self::Owned) -> Self {
        o.into_iter().map(|(k, v)| (K::leak(k), V::leak(v))).collect()
    }
}

impl<K: FromOwned + Ord, V: FromOwned> FromOwned for BTreeMap<K, V>
where
    K::Owned: Ord,
{
    type Owned = BTreeMap<K::Owned, V::Owned>;
    fn leak(o: Self::Owned) -> Self {
        o.into_iter().map(|(k, v)| (K::leak(k), V::leak(v))).collect()
    }
}

macro_rules! tuple {
    ($($n:ident),*) => {
        #[allow(non_snake_case)]
        impl<$($n: FromOwned),*> FromOwned for ($($n,)*) {
            type Owned = ($($n::Owned,)*);
            fn leak(o: Self::Owned) -> Self {
                let ($($n,)*) = o;
                ($($n::leak($n),)*)
            }
        }
    };
}
tuple!(A, B);
tuple!(A, B, C);
tuple!(A, B, C, D);
tuple!(A, B, C, D, E);

/// `#[serde(deserialize_with = "crate::save::leaked")]` on a field holding
/// static text.
pub fn leaked<'de, D: Deserializer<'de>, T: FromOwned>(d: D) -> Result<T, D::Error> {
    T::Owned::deserialize(d).map(T::leak)
}

/// A map whose values are arrays longer than serde's 32, written as pairs
/// in key order: a `HashMap`'s walk order differs per copy and per run, and
/// the pairs are a plain list, so in walk order two runs of one seed wrote
/// different bytes (and the world log's "stats" print differed) for the
/// same map.
pub mod big_values {
    use super::*;

    pub fn serialize<K: Serialize + Ord, T: Serialize, const N: usize, S: Serializer>(
        m: &HashMap<K, [T; N]>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        let mut pairs: Vec<(&K, &[T; N])> = m.iter().collect();
        pairs.sort_unstable_by(|a, b| a.0.cmp(b.0));
        s.collect_seq(pairs.into_iter().map(|(k, v)| (k, v.as_slice())))
    }

    pub fn deserialize<'de, K, T, const N: usize, D>(d: D) -> Result<HashMap<K, [T; N]>, D::Error>
    where
        K: Deserialize<'de> + Eq + Hash,
        T: Deserialize<'de> + Copy + Default,
        D: Deserializer<'de>,
    {
        let pairs: Vec<(K, Vec<T>)> = Vec::deserialize(d)?;
        Ok(pairs
            .into_iter()
            .map(|(k, v)| {
                let mut a = [T::default(); N];
                for (x, y) in a.iter_mut().zip(v) {
                    *x = y;
                }
                (k, a)
            })
            .collect())
    }
}

/// Static text in a saved field. The alias keeps serde from borrowing the
/// field from the file (it borrows a field written as `&str`), so `leaked`
/// can intern it instead.
pub type Text = &'static str;
