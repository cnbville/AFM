//! A team's situation counts by key ("o|down|3|pass"), in key order.
//!
//! The 900 teams of a season each hold hundreds of these keys twice (the
//! season and the latest game), nearly all the same words, and a map of
//! strings kept every key as text of its own. Here a key's text is kept
//! once for the program and a team's rows stand in one sorted list. A file
//! holds the same map as before.

use std::collections::HashSet;
use std::sync::{LazyLock, RwLock};

/// The one copy of a key's text. The keys are the game's own words
/// (`teams::keys`), so there are only as many as there are situations.
fn word(k: &str) -> &'static str {
    static WORDS: LazyLock<RwLock<HashSet<&'static str>>> = LazyLock::new(Default::default);
    if let Some(&w) = WORDS.read().unwrap_or_else(|e| e.into_inner()).get(k) {
        return w;
    }
    let mut words = WORDS.write().unwrap_or_else(|e| e.into_inner());
    if let Some(&w) = words.get(k) {
        return w;
    }
    let w: &'static str = Box::leak(k.to_string().into_boxed_str());
    words.insert(w);
    w
}

#[derive(Clone, PartialEq)]
pub struct Cells<V>(Vec<(&'static str, V)>);

impl<V> Default for Cells<V> {
    fn default() -> Self {
        Cells(Vec::new())
    }
}

impl<V> Cells<V> {
    fn find(&self, k: &str) -> Result<usize, usize> {
        self.0.binary_search_by(|x| x.0.cmp(k))
    }
    pub fn get(&self, k: &str) -> Option<&V> {
        self.find(k).ok().map(|i| &self.0[i].1)
    }
    pub fn get_mut(&mut self, k: &str) -> Option<&mut V> {
        self.find(k).ok().map(|i| &mut self.0[i].1)
    }
    /// A key's row, blank until now if it had none.
    pub fn row(&mut self, k: &str) -> &mut V
    where
        V: Default,
    {
        let i = self.find(k).unwrap_or_else(|i| {
            if self.0.len() == self.0.capacity() {
                self.0.reserve_exact(8 + self.0.len() / 8);
            }
            self.0.insert(i, (word(k), V::default()));
            i
        });
        &mut self.0[i].1
    }
    pub fn insert(&mut self, k: &str, v: V)
    where
        V: Default,
    {
        *self.row(k) = v;
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        self.0.iter().map(|(k, v)| (*k, v))
    }
    /// The rows whose keys start with `pre`, in key order.
    pub fn under<'a>(&'a self, pre: &'a str) -> impl Iterator<Item = (&'a str, &'a V)> {
        let from = self.0.partition_point(|x| x.0 < pre);
        self.0[from..].iter().map(|(k, v)| (*k, v)).take_while(move |x| x.0.starts_with(pre))
    }
}

/// Rows given in any order, a key's last one kept.
impl<K: AsRef<str>, V: Default> FromIterator<(K, V)> for Cells<V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(rows: I) -> Self {
        let mut v: Vec<(&'static str, V)> = rows.into_iter().map(|(k, x)| (word(k.as_ref()), x)).collect();
        v.sort_by_key(|x| x.0);
        v.reverse();
        v.dedup_by_key(|x| x.0);
        v.reverse();
        v.shrink_to_fit();
        Cells(v)
    }
}

impl<V: std::fmt::Debug> std::fmt::Debug for Cells<V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<V: serde::Serialize> serde::Serialize for Cells<V> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(self.iter())
    }
}

impl<'de, V: serde::Deserialize<'de> + Default> serde::Deserialize<'de> for Cells<V> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Rows<V>(std::marker::PhantomData<V>);
        impl<'de, V: serde::Deserialize<'de> + Default> serde::de::Visitor<'de> for Rows<V> {
            type Value = Cells<V>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("rows by key")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<Cells<V>, A::Error> {
                let mut rows: Vec<(std::borrow::Cow<'de, str>, V)> = Vec::with_capacity(m.size_hint().unwrap_or(0));
                while let Some(x) = m.next_entry()? {
                    rows.push(x);
                }
                Ok(rows.into_iter().collect())
            }
        }
        d.deserialize_map(Rows(std::marker::PhantomData))
    }
}
