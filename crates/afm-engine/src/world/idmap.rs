//! A store by player id (or by a person's place in the world's list) that
//! takes the room its rows need.
//!
//! The season's books keep one row for each player who plays: a million
//! results ledgers, half a million high school lines, a hundred thousand
//! college lines. A `HashMap` keeps its rows inside its table, whose size is
//! a power of two at most seven eighths full, so up to half of the memory
//! stood empty, and each doubling held the old and the new table at once.
//! Ids run in order (a class is made together), so the rows are kept here in
//! pages of 64 ids, each page only as long as the rows it has.
//!
//! Rows come back in id order, so a sum or a pick over them is the same on
//! every run. A file holds the same map as before.

use std::collections::BTreeMap;

const PAGE: u32 = 64;

/// The rows of 64 ids: which of them have one, and the rows in id order.
#[derive(Clone, PartialEq)]
struct Page<V> {
    has: u64,
    rows: Vec<V>,
}

impl<V> Page<V> {
    /// How many rows stand before this id's in the page.
    fn before(&self, bit: u32) -> usize {
        (self.has & ((1u64 << bit) - 1)).count_ones() as usize
    }
    fn holds(&self, bit: u32) -> bool {
        self.has >> bit & 1 == 1
    }
    fn add(&mut self, bit: u32, v: V) -> &mut V {
        let at = self.before(bit);
        if self.rows.len() == self.rows.capacity() {
            // An eighth more at a time: a page stays close to full.
            self.rows.reserve_exact(1 + self.rows.len() / 8);
        }
        self.rows.insert(at, v);
        self.has |= 1 << bit;
        &mut self.rows[at]
    }
}

/// The ids of a page's rows, in order.
fn ids(page: u32, has: u64) -> impl Iterator<Item = u32> {
    (0..PAGE).filter(move |b| has >> b & 1 == 1).map(move |b| page * PAGE + b)
}

#[derive(Clone, PartialEq)]
pub struct IdMap<V> {
    pages: BTreeMap<u32, Page<V>>,
    len: usize,
}

impl<V> Default for IdMap<V> {
    fn default() -> Self {
        IdMap { pages: BTreeMap::new(), len: 0 }
    }
}

/// One id's place: its row, or room for it.
pub struct Slot<'a, V> {
    map: &'a mut IdMap<V>,
    id: u32,
}

impl<'a, V> Slot<'a, V> {
    pub fn or_insert_with(self, f: impl FnOnce() -> V) -> &'a mut V {
        let (page, bit) = (self.id / PAGE, self.id % PAGE);
        let p = self.map.pages.entry(page).or_insert_with(|| Page { has: 0, rows: Vec::new() });
        if p.holds(bit) {
            let at = p.before(bit);
            return &mut p.rows[at];
        }
        self.map.len += 1;
        p.add(bit, f())
    }
    pub fn or_insert(self, v: V) -> &'a mut V {
        self.or_insert_with(|| v)
    }
    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }
}

impl<V> IdMap<V> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn get(&self, id: &u32) -> Option<&V> {
        let p = self.pages.get(&(id / PAGE))?;
        p.holds(id % PAGE).then(|| &p.rows[p.before(id % PAGE)])
    }
    pub fn get_mut(&mut self, id: &u32) -> Option<&mut V> {
        let p = self.pages.get_mut(&(id / PAGE))?;
        if !p.holds(id % PAGE) {
            return None;
        }
        let at = p.before(id % PAGE);
        Some(&mut p.rows[at])
    }
    pub fn contains_key(&self, id: &u32) -> bool {
        self.pages.get(&(id / PAGE)).is_some_and(|p| p.holds(id % PAGE))
    }
    pub fn entry(&mut self, id: u32) -> Slot<'_, V> {
        Slot { map: self, id }
    }
    /// Keeps a row, and gives back the one it replaces.
    pub fn insert(&mut self, id: u32, v: V) -> Option<V> {
        if let Some(x) = self.get_mut(&id) {
            return Some(std::mem::replace(x, v));
        }
        self.entry(id).or_insert(v);
        None
    }
    pub fn remove(&mut self, id: &u32) -> Option<V> {
        let (page, bit) = (id / PAGE, id % PAGE);
        let p = self.pages.get_mut(&page)?;
        if !p.holds(bit) {
            return None;
        }
        let v = p.rows.remove(p.before(bit));
        p.has &= !(1 << bit);
        self.len -= 1;
        if p.has == 0 {
            self.pages.remove(&page);
        }
        Some(v)
    }
    /// Keeps the rows `f` says to, in id order, and hands back the room of
    /// the rest.
    pub fn retain(&mut self, mut f: impl FnMut(u32, &mut V) -> bool) {
        let mut len = 0;
        self.pages.retain(|&page, p| {
            let had = p.rows.len();
            let mut all = ids(page, p.has);
            let mut has = 0;
            p.rows.retain_mut(|v| {
                let id = all.next().expect("an id for every row");
                let keep = f(id, v);
                has |= (keep as u64) << (id % PAGE);
                keep
            });
            p.has = has;
            if p.rows.len() < had {
                p.rows.shrink_to_fit();
            }
            len += p.rows.len();
            has != 0
        });
        self.len = len;
    }
    /// Every row with its id, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (u32, &V)> {
        self.pages.iter().flat_map(|(&page, p)| ids(page, p.has).zip(&p.rows))
    }
    pub fn keys(&self) -> impl Iterator<Item = u32> + '_ {
        self.pages.iter().flat_map(|(&page, p)| ids(page, p.has))
    }
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.pages.values().flat_map(|p| &p.rows)
    }
}

impl<V> std::ops::Index<&u32> for IdMap<V> {
    type Output = V;
    fn index(&self, id: &u32) -> &V {
        self.get(id).expect("a row for this id")
    }
}

impl<V: 'static> IntoIterator for IdMap<V> {
    type Item = (u32, V);
    type IntoIter = Box<dyn Iterator<Item = (u32, V)>>;
    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.pages.into_iter().flat_map(|(page, p)| ids(page, p.has).zip(p.rows)))
    }
}

impl<V> FromIterator<(u32, V)> for IdMap<V> {
    fn from_iter<I: IntoIterator<Item = (u32, V)>>(rows: I) -> Self {
        let mut m = IdMap::new();
        for (id, v) in rows {
            m.insert(id, v);
        }
        m
    }
}

impl<V: std::fmt::Debug> std::fmt::Debug for IdMap<V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

/// Written and read as the map it is.
impl<V: serde::Serialize> serde::Serialize for IdMap<V> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(Some(self.len))?;
        for (id, v) in self.iter() {
            m.serialize_entry(&id, v)?;
        }
        m.end()
    }
}

impl<'de, V: serde::Deserialize<'de>> serde::Deserialize<'de> for IdMap<V> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Rows<V>(std::marker::PhantomData<V>);
        impl<'de, V: serde::Deserialize<'de>> serde::de::Visitor<'de> for Rows<V> {
            type Value = IdMap<V>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("rows by id")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<IdMap<V>, A::Error> {
                let mut out = IdMap::new();
                while let Some((id, v)) = m.next_entry::<u32, V>()? {
                    out.insert(id, v);
                }
                Ok(out)
            }
        }
        d.deserialize_map(Rows(std::marker::PhantomData))
    }
}
