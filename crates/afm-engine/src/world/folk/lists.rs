//! Lists kept per person, packed flat (memory and size lane L7, the bonds
//! store). A `BTreeMap<u32, Vec<T>>` pays for a tree slot and a heap
//! allocation on every person, more than the rows themselves when a man
//! holds two or three of them; here every person's rows sit in one array
//! in id order, with one id and one start a person. Lists changed since the
//! last pack (`entry`) wait in a small map that stands in for their packed
//! copy until `pack` folds them in. It reads, iterates and is written
//! exactly as the map it replaces: the same lists in the same id order, the
//! same serde form (a map from id to list), so saves and fingerprints are
//! unchanged.

use std::collections::BTreeMap;

/// Lists of `T` by person id.
#[derive(Clone, Debug)]
pub struct Lists<T> {
    /// The packed part: each id once, in order.
    ids: Vec<u32>,
    /// Where each id's rows start in `rows`, with one more at the end.
    start: Vec<u32>,
    rows: Vec<T>,
    /// Lists changed since the last pack: each stands in for its packed
    /// copy, if any.
    open: BTreeMap<u32, Vec<T>>,
}

impl<T> Default for Lists<T> {
    fn default() -> Self {
        Lists { ids: Vec::new(), start: vec![0], rows: Vec::new(), open: BTreeMap::new() }
    }
}

/// The empty spot `entry` hands back for an id that has no list yet.
pub struct Entry<'a, T> {
    lists: &'a mut Lists<T>,
    id: u32,
}

impl<'a, T: Clone> Entry<'a, T> {
    /// The id's list, open to change (a new empty one if it had none).
    pub fn or_default(self) -> &'a mut Vec<T> {
        let Entry { lists, id } = self;
        if !lists.open.contains_key(&id) {
            let copy = lists.packed(id).map_or_else(Vec::new, |k| lists.span(k).to_vec());
            lists.open.insert(id, copy);
        }
        lists.open.get_mut(&id).expect("just opened")
    }
}

impl<T: Clone> Lists<T> {
    fn packed(&self, id: u32) -> Option<usize> {
        self.ids.binary_search(&id).ok()
    }

    fn span(&self, k: usize) -> &[T] {
        &self.rows[self.start[k] as usize..self.start[k + 1] as usize]
    }

    /// The number of people with a list.
    pub fn len(&self) -> usize {
        self.ids.len() + self.open.keys().filter(|id| self.ids.binary_search(id).is_err()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty() && self.open.is_empty()
    }

    pub fn contains_key(&self, id: &u32) -> bool {
        self.open.contains_key(id) || self.packed(*id).is_some()
    }

    /// His list.
    pub fn get(&self, id: &u32) -> Option<&[T]> {
        if let Some(v) = self.open.get(id) {
            return Some(v);
        }
        self.packed(*id).map(|k| self.span(k))
    }

    /// His list's rows, changed in place.
    pub fn get_mut(&mut self, id: &u32) -> Option<&mut [T]> {
        if self.open.contains_key(id) {
            return self.open.get_mut(id).map(Vec::as_mut_slice);
        }
        let k = self.packed(*id)?;
        let (a, b) = (self.start[k] as usize, self.start[k + 1] as usize);
        Some(&mut self.rows[a..b])
    }

    /// His list, to add to or take from (`or_default`).
    pub fn entry(&mut self, id: u32) -> Entry<'_, T> {
        Entry { lists: self, id }
    }

    /// Sets his list.
    pub fn insert(&mut self, id: u32, list: Vec<T>) {
        self.open.insert(id, list);
    }

    pub fn clear(&mut self) {
        *self = Lists::default();
    }

    /// Every list in id order.
    pub fn iter(&self) -> impl Iterator<Item = (u32, &[T])> + '_ {
        let mut packed = (0..self.ids.len()).map(|k| (self.ids[k], self.span(k))).peekable();
        let mut open = self.open.iter().map(|(&id, v)| (id, v.as_slice())).peekable();
        std::iter::from_fn(move || match (packed.peek(), open.peek()) {
            (Some(a), Some(b)) if a.0 == b.0 => {
                packed.next();
                open.next()
            }
            (Some(a), Some(b)) if b.0 < a.0 => open.next(),
            (Some(_), _) => packed.next(),
            (None, _) => open.next(),
        })
    }

    pub fn values(&self) -> impl Iterator<Item = &[T]> + '_ {
        self.iter().map(|x| x.1)
    }

    /// Folds the open lists into the packed part.
    pub fn pack(&mut self) {
        if self.open.is_empty() {
            return;
        }
        let open = std::mem::take(&mut self.open);
        self.rebuild(open.into_iter().collect());
    }

    /// Sets many lists at once (ids unique) and packs: the week's bonds.
    pub fn set_many(&mut self, mut lists: Vec<(u32, Vec<T>)>) {
        lists.sort_by_key(|x| x.0);
        for (id, v) in std::mem::take(&mut self.open).into_iter().rev() {
            if lists.binary_search_by_key(&id, |x| x.0).is_err() {
                lists.push((id, v));
            }
        }
        lists.sort_by_key(|x| x.0);
        self.rebuild(lists);
    }

    /// Keeps only the lists `keep` says yes to (packed first).
    pub fn retain(&mut self, mut keep: impl FnMut(u32, &[T]) -> bool) {
        self.pack();
        let mut out = Lists::default();
        for k in 0..self.ids.len() {
            let id = self.ids[k];
            let span = self.span(k);
            if keep(id, span) {
                out.push_packed(id, span);
            }
        }
        out.shrink();
        *self = out;
    }

    /// Keeps only the rows `keep` says yes to (packed first); a person left
    /// with no rows loses his list.
    pub fn retain_rows(&mut self, mut keep: impl FnMut(u32, &T) -> bool) {
        self.pack();
        let mut out = Lists::default();
        let mut list: Vec<T> = Vec::new();
        for k in 0..self.ids.len() {
            let id = self.ids[k];
            list.clear();
            list.extend(self.span(k).iter().filter(|x| keep(id, x)).cloned());
            if !list.is_empty() {
                out.push_packed(id, &list);
            }
        }
        out.shrink();
        *self = out;
    }

    /// The packed part with `new` (sorted, unique ids) standing in for its
    /// ids' lists.
    fn rebuild(&mut self, new: Vec<(u32, Vec<T>)>) {
        let mut out = Lists::default();
        out.ids.reserve(self.ids.len() + new.len());
        out.start.reserve(self.ids.len() + new.len());
        out.rows.reserve(self.rows.len() + new.iter().map(|x| x.1.len()).sum::<usize>());
        let mut k = 0;
        for (id, v) in new {
            while k < self.ids.len() && self.ids[k] < id {
                out.push_packed(self.ids[k], self.span(k));
                k += 1;
            }
            if k < self.ids.len() && self.ids[k] == id {
                k += 1;
            }
            out.push_packed(id, &v);
        }
        while k < self.ids.len() {
            out.push_packed(self.ids[k], self.span(k));
            k += 1;
        }
        out.shrink();
        *self = out;
    }

    fn push_packed(&mut self, id: u32, list: &[T]) {
        self.ids.push(id);
        self.rows.extend_from_slice(list);
        self.start.push(self.rows.len() as u32);
    }

    fn shrink(&mut self) {
        self.ids.shrink_to_fit();
        self.start.shrink_to_fit();
        self.rows.shrink_to_fit();
    }
}

impl<T: Clone> std::ops::Index<&u32> for Lists<T> {
    type Output = [T];
    fn index(&self, id: &u32) -> &[T] {
        self.get(id).expect("no list for this id")
    }
}

impl<T: Clone + serde::Serialize> serde::Serialize for Lists<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(Some(self.len()))?;
        for (id, v) in self.iter() {
            m.serialize_entry(&id, v)?;
        }
        m.end()
    }
}

impl<'de, T: Clone + serde::Deserialize<'de>> serde::Deserialize<'de> for Lists<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Visit<T>(std::marker::PhantomData<T>);
        impl<'de, T: Clone + serde::Deserialize<'de>> serde::de::Visitor<'de> for Visit<T> {
            type Value = Lists<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a map from person id to a list")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<Lists<T>, A::Error> {
                let mut out = Lists::default();
                let mut late: Vec<(u32, Vec<T>)> = Vec::new();
                while let Some((id, v)) = m.next_entry::<u32, Vec<T>>()? {
                    if out.ids.last().is_none_or(|&last| last < id) {
                        out.push_packed(id, &v);
                    } else {
                        late.push((id, v));
                    }
                }
                for (id, v) in late {
                    out.insert(id, v);
                }
                out.pack();
                out.shrink();
                Ok(out)
            }
        }
        d.deserialize_map(Visit(std::marker::PhantomData))
    }
}
