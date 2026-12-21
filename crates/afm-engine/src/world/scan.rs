//! The people list and its scan table (Cain's long loading screens,
//! 2026-12-21; `docs/trials/loading-screens-8gb.md`).
//!
//! Each person is one block of about 1.6 KB (`Person`, most of it his
//! `Player`), so a screen that asks one field of everyone ("committed to
//! us?", "in the portal?", "a three-star in our state's class?") reads the
//! whole people list, 1.4 GB on a full-size world, and an 8 GB Mac reads
//! much of that back from swap. The scan table keeps the fields those
//! walks filter on in one small row a person (`Row`, 32 bytes), in the
//! people list's order, so a walk reads the rows and asks only the men a
//! row lets through.
//!
//! The table is exact by construction. `World::people` is a [`People`]:
//! it reads as the plain list (`Deref` to `Vec<Person>`), and every way to
//! change a person goes through it. `people[i]` taken to change (`IndexMut`)
//! marks row `i`; any other change (`iter_mut`, `par_iter_mut`, `push`,
//! `retain`, a `&mut` to the whole list) marks every row. A read of the
//! table ([`People::scan`]) first reads again the rows marked since the
//! last read, so it always holds what the people hold now. Nothing reads it
//! to decide anything: a walk that uses it still asks each man it lets
//! through its own question, in the people list's order, so it finds what a
//! walk of everyone finds (`tests/scan.rs`). Nothing here is saved.

use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::sync::{Arc, Mutex};

use super::{Person, Stage};
use crate::positions::Position;

/// One person's row: the fields the screens' walks filter on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// His player id.
    pub id: u32,
    /// His high school (`Person::hs`), `u32::MAX` past the u32 range.
    pub hs: u32,
    /// His class (`Person::class_of`).
    pub class_of: i32,
    /// His college (`Person::college`), `NONE` for none.
    pub college: u16,
    /// The program he is committed to (`cal.commit`), `NONE` for none.
    pub commit: u16,
    /// The program he signed with (`cal.signed`), `NONE` for none.
    pub signed: u16,
    /// The year of his pro career's draft (`pro.draft`'s year, held to the
    /// i16 range) when `DRAFTED` is set.
    pub drafted: i16,
    pub stage: Stage,
    pub position: Position,
    pub home_state: u8,
    pub stars: u8,
    /// `HAS_OFFERS` and the rest.
    pub flags: u16,
}

impl Row {
    /// No program (or school) in a `u16` field.
    pub const NONE: u16 = u16::MAX;
    /// He holds an offer (`cal.offers` or `cal.early_offers` not empty).
    pub const HAS_OFFERS: u16 = 1;
    /// He has a pro career (`Person::pro`).
    pub const PRO: u16 = 1 << 1;
    /// In the portal (`cal.portal`).
    pub const PORTAL: u16 = 1 << 2;
    /// A whisper about his leaving is out (`cal.whispered`).
    pub const WHISPERED: u16 = 1 << 3;
    /// A walk-on (`Person::walk_on`).
    pub const WALK_ON: u16 = 1 << 4;
    /// He has had a visit (`cal.visits` not empty).
    pub const VISITS: u16 = 1 << 5;
    /// Still looking after February's signing day (`cal.late`).
    pub const LATE: u16 = 1 << 6;
    /// Drafted into the pros (`pro.draft`; its year in `drafted`).
    pub const DRAFTED: u16 = 1 << 7;
    /// A junior college player (`Person::juco`).
    pub const JUCO: u16 = 1 << 8;
    /// Started last season (`last_role` is `Starter`).
    pub const STARTER: u16 = 1 << 9;
    /// His NIL deal names a role (`cal.nil_role`).
    pub const NIL_ROLE: u16 = 1 << 10;
    /// He has last season's play (`last_performance`).
    pub const PLAYED: u16 = 1 << 11;

    pub(crate) fn of(p: &Person) -> Row {
        let small = |x: Option<usize>| x.and_then(|j| u16::try_from(j).ok()).filter(|&j| j != Row::NONE);
        let mut flags = 0;
        let cal = &p.cal;
        if !cal.offers.is_empty() || !cal.early_offers.is_empty() {
            flags |= Row::HAS_OFFERS;
        }
        if p.pro.is_some() {
            flags |= Row::PRO;
        }
        if cal.portal.is_some() {
            flags |= Row::PORTAL;
        }
        if cal.whispered {
            flags |= Row::WHISPERED;
        }
        if p.walk_on {
            flags |= Row::WALK_ON;
        }
        if !cal.visits.is_empty() {
            flags |= Row::VISITS;
        }
        if cal.late {
            flags |= Row::LATE;
        }
        let draft = p.pro.as_ref().and_then(|c| c.draft);
        if draft.is_some() {
            flags |= Row::DRAFTED;
        }
        if p.juco {
            flags |= Row::JUCO;
        }
        if p.last_role == Some(super::PlayingTime::Starter) {
            flags |= Row::STARTER;
        }
        if cal.nil_role.is_some() {
            flags |= Row::NIL_ROLE;
        }
        if p.last_performance.get().is_some() {
            flags |= Row::PLAYED;
        }
        Row {
            id: p.player.id,
            hs: u32::try_from(p.hs).unwrap_or(u32::MAX),
            class_of: p.class_of,
            college: small(p.college).unwrap_or(Row::NONE),
            commit: small(cal.commit.map(|c| c.0)).unwrap_or(Row::NONE),
            signed: small(cal.signed.map(|s| s.program)).unwrap_or(Row::NONE),
            drafted: draft.map_or(i16::MIN, |d| d.0.clamp(i16::MIN.into(), i16::MAX.into()) as i16),
            stage: p.stage,
            position: p.player.position,
            home_state: u8::try_from(p.home_state).unwrap_or(u8::MAX),
            stars: p.stars,
            flags,
        }
    }

    pub fn has(&self, flag: u16) -> bool {
        self.flags & flag != 0
    }

    /// A high schooler or a prep school player.
    pub fn recruit_stage(&self) -> bool {
        matches!(self.stage, Stage::HighSchool | Stage::PrepSchool)
    }

    /// At the college stage at a college.
    pub fn college_man(&self) -> bool {
        self.stage == Stage::College && self.college != Row::NONE
    }

    /// What `recruiting::level_starter` and a season's play need: a
    /// college man who started last season with no NIL role and a season's
    /// play to read.
    pub fn starter_who_played(&self) -> bool {
        self.college_man() && self.has(Row::STARTER) && !self.has(Row::NIL_ROLE) && self.has(Row::PLAYED)
    }

    /// The class he arrives in, as `counts::arrives` reads it (`next` is
    /// next fall's).
    pub fn arrives(&self, next: i32) -> i32 {
        if self.stage == Stage::HighSchool && self.signed == Row::NONE { self.class_of } else { next }
    }

    /// Whether `j` is this field's program (`NONE` never is).
    pub fn is(field: u16, j: usize) -> bool {
        field != Row::NONE && usize::from(field) == j
    }

    /// His college, as `Person::college` holds it, when it fits a row.
    pub fn college(&self) -> Option<usize> {
        (self.college != Row::NONE).then_some(usize::from(self.college))
    }
}

/// The table: one row a person, in the people list's order.
#[derive(Clone, Default)]
pub struct Scan {
    rows: Vec<Row>,
}

impl Scan {
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The places of the rows `keep` lets through, in order.
    pub fn who<'a>(&'a self, mut keep: impl FnMut(&Row) -> bool + 'a) -> impl Iterator<Item = usize> + 'a {
        self.rows.iter().enumerate().filter(move |(_, r)| keep(r)).map(|(i, _)| i)
    }
}

/// What has changed since the table was last read.
#[derive(Default)]
struct Kept {
    /// The table as last read (`None` until first read).
    scan: Option<Arc<Scan>>,
    /// Every row may have changed.
    all: bool,
    /// The rows marked since (a bit a person).
    marked: Vec<u64>,
    /// Whether any bit in `marked` is set.
    any: bool,
}

/// The people list (`World::people`) with its scan table (module notes).
pub struct People {
    list: Vec<Person>,
    kept: Mutex<Kept>,
    /// This list's own number (`stamp`), never shared with another.
    id: u64,
    /// How many times the list was taken to change.
    edits: u64,
}

/// The next list's number.
static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl People {
    pub fn new(list: Vec<Person>) -> People {
        let id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        People { list, kept: Mutex::new(Kept::default()), id, edits: 0 }
    }

    /// The plain list, taken out.
    pub fn into_vec(self) -> Vec<Person> {
        self.list
    }

    /// The scan table as the people stand now: the rows marked since the
    /// last read are read again first (a person each), or the whole table
    /// once any change reached past `people[i]`.
    pub fn scan(&self) -> Arc<Scan> {
        let mut k = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        let k = &mut *k;
        let n = self.list.len();
        let whole = match &k.scan {
            None => true,
            Some(s) => k.all || s.rows.len() > n,
        };
        if whole {
            let rows = self.list.iter().map(Row::of).collect();
            k.scan = Some(Arc::new(Scan { rows }));
            k.marked.clear();
            k.marked.resize(n.div_ceil(64), 0);
        } else {
            let s = k.scan.as_mut().expect("kept");
            if k.any || s.rows.len() < n {
                let s = Arc::make_mut(s);
                let had = s.rows.len();
                if k.any {
                    for (w, bits) in k.marked.iter_mut().enumerate() {
                        let mut b = std::mem::take(bits);
                        while b != 0 {
                            let i = w * 64 + b.trailing_zeros() as usize;
                            b &= b - 1;
                            if i < had {
                                s.rows[i] = Row::of(&self.list[i]);
                            }
                        }
                    }
                }
                s.rows.extend(self.list[had..].iter().map(Row::of));
                k.marked.resize(n.div_ceil(64), 0);
            }
        }
        k.all = false;
        k.any = false;
        k.scan.clone().expect("kept")
    }

    /// Whether a table is kept (read once since the list was made).
    pub fn scanned(&self) -> bool {
        self.kept.lock().unwrap_or_else(|e| e.into_inner()).scan.is_some()
    }

    /// Who this list is and how many times it was taken to change: equal
    /// stamps mean no person changed between them, so a value worked out
    /// from everyone can be kept until the stamp moves.
    pub fn stamp(&self) -> (u64, u64) {
        (self.id, self.edits)
    }

    /// Marks every row: the next read builds the table again.
    fn all(&mut self) {
        self.edits += 1;
        let k = self.kept.get_mut().unwrap_or_else(|e| e.into_inner());
        if k.scan.is_some() {
            k.all = true;
        }
    }
}

impl Default for People {
    fn default() -> People {
        People::new(Vec::new())
    }
}

thread_local! {
    /// Whether this thread's walks read the scan table (`Use`).
    static USE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Turns the scan table on for this thread's walks while it lives (the
/// game, around a command that plays no days; `afm-game`'s `Game::call`).
/// A speed switch only: a walk finds the same men either way. The world's
/// own steps run without it, so a day's changes never rebuild the table
/// between two of its walks.
pub struct Use {
    was: bool,
}

impl Use {
    pub fn on() -> Use {
        Use { was: USE.with(|u| u.replace(true)) }
    }
}

impl Drop for Use {
    fn drop(&mut self) {
        USE.with(|u| u.set(self.was));
    }
}

/// Whether this thread's walks read the scan table.
pub fn in_use() -> bool {
    USE.with(|u| u.get())
}

/// The people a walk asks, with their places, in the list's order (`World::people_where`).
pub enum Who<'a, F> {
    /// Everyone.
    All(std::iter::Enumerate<std::slice::Iter<'a, Person>>),
    /// The men whose rows pass.
    Rows { scan: Arc<Scan>, at: usize, list: &'a [Person], keep: F },
}

impl<'a, F: FnMut(&Row) -> bool> Iterator for Who<'a, F> {
    type Item = (usize, &'a Person);
    #[inline]
    fn next(&mut self) -> Option<(usize, &'a Person)> {
        match self {
            Who::All(it) => it.next(),
            Who::Rows { scan, at, list, keep } => {
                while *at < scan.rows.len() {
                    let i = *at;
                    *at += 1;
                    if keep(&scan.rows[i]) {
                        return Some((i, &list[i]));
                    }
                }
                None
            }
        }
    }
}

impl super::World {
    /// The people a walk asks, with their places, in the people list's
    /// order: with the scan table on (`Use`), only the men whose rows
    /// `keep` lets through; otherwise everyone. `keep` must pass every man
    /// the walk's own question takes (it reads the same fields), so the
    /// walk finds the same men in the same order either way.
    pub fn people_where<F: FnMut(&Row) -> bool>(&self, keep: F) -> Who<'_, F> {
        // Past a field's range a program or a state reads wrong in a row.
        if in_use() && self.programs.len() < usize::from(Row::NONE) && self.states.len() < usize::from(u8::MAX) {
            Who::Rows { scan: self.people.scan(), at: 0, list: &self.people.list, keep }
        } else {
            Who::All(self.people.list.iter().enumerate())
        }
    }

    /// The scan table, when walks read it (`Use`) and every program and
    /// state fits its row: for a kept list that reads rows from a place on
    /// (`World::kept_college`, `kept_signees`).
    pub(crate) fn scan_rows(&self) -> Option<Arc<Scan>> {
        (in_use() && self.programs.len() < usize::from(Row::NONE) && self.states.len() < usize::from(u8::MAX))
            .then(|| self.people.scan())
    }
}

impl Clone for People {
    fn clone(&self) -> People {
        People::new(self.list.clone())
    }
}

impl From<Vec<Person>> for People {
    fn from(list: Vec<Person>) -> People {
        People::new(list)
    }
}

impl Deref for People {
    type Target = Vec<Person>;
    #[inline]
    fn deref(&self) -> &Vec<Person> {
        &self.list
    }
}

impl DerefMut for People {
    #[inline]
    fn deref_mut(&mut self) -> &mut Vec<Person> {
        self.all();
        &mut self.list
    }
}

impl Index<usize> for People {
    type Output = Person;
    #[inline]
    fn index(&self, i: usize) -> &Person {
        &self.list[i]
    }
}

impl IndexMut<usize> for People {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut Person {
        self.edits += 1;
        let k = self.kept.get_mut().unwrap_or_else(|e| e.into_inner());
        if k.scan.is_some() && !k.all {
            match k.marked.get_mut(i / 64) {
                Some(bits) => {
                    *bits |= 1 << (i % 64);
                    k.any = true;
                }
                // A person past the table: read when it next extends.
                None if i < self.list.len() => k.all = true,
                None => {}
            }
        }
        &mut self.list[i]
    }
}

/// A range of the list reads as the list's own; taken to change, it marks
/// every row.
macro_rules! ranges {
    ($($r:ty),*) => {$(
        impl Index<$r> for People {
            type Output = [Person];
            #[inline]
            fn index(&self, r: $r) -> &[Person] {
                &self.list[r]
            }
        }
        impl IndexMut<$r> for People {
            #[inline]
            fn index_mut(&mut self, r: $r) -> &mut [Person] {
                self.all();
                &mut self.list[r]
            }
        }
    )*};
}
ranges!(
    std::ops::Range<usize>,
    std::ops::RangeFrom<usize>,
    std::ops::RangeTo<usize>,
    std::ops::RangeFull,
    std::ops::RangeInclusive<usize>,
    std::ops::RangeToInclusive<usize>
);

impl<'a> IntoIterator for &'a People {
    type Item = &'a Person;
    type IntoIter = std::slice::Iter<'a, Person>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

impl<'a> IntoIterator for &'a mut People {
    type Item = &'a mut Person;
    type IntoIter = std::slice::IterMut<'a, Person>;
    fn into_iter(self) -> Self::IntoIter {
        self.all();
        self.list.iter_mut()
    }
}

impl serde::Serialize for People {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        crate::save::in_parts(&self.list, s)
    }
}

impl<'de> serde::Deserialize<'de> for People {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<People, D::Error> {
        Vec::<Person>::deserialize(d).map(People::new)
    }
}
