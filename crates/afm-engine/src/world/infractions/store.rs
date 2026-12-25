//! The acts' store. An act keeps its number for good: leads, cases and
//! cover-ups name it by it, and every keyed draw about it reads it. An act
//! that nobody can act on any more is let go once a year (`sweep`), so the
//! store holds the acts that still matter and not every slip since the
//! world began; what is left of it is a count by year, rule, place and who
//! (`Gone`), the history the measure reads.

use std::collections::HashSet;
use std::ops::{Index, IndexMut};

use super::{Act, Org, Party, RuleId, case, knowers};
use crate::world::World;
use crate::world::data::Division;

/// Every act, by its number (the order they were kept). It reads like a
/// list; `numbered` gives an act with its number, since a walk over what is
/// kept skips the ones let go.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Acts {
    /// The next act's number.
    next: u32,
    /// The acts still kept, low number first.
    kept: Vec<(u32, Act)>,
}

impl Acts {
    /// How many there have been: the next act's number.
    pub fn len(&self) -> usize {
        self.next as usize
    }

    pub fn is_empty(&self) -> bool {
        self.next == 0
    }

    /// How many are still kept.
    pub fn held(&self) -> usize {
        self.kept.len()
    }

    /// Keeps an act; its number.
    pub fn push(&mut self, a: Act) -> u32 {
        let k = self.next;
        self.kept.push((k, a));
        self.next += 1;
        k
    }

    fn at(&self, k: usize) -> Option<usize> {
        self.kept.binary_search_by_key(&k, |x| x.0 as usize).ok()
    }

    pub fn get(&self, k: usize) -> Option<&Act> {
        self.at(k).map(|n| &self.kept[n].1)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Act> {
        self.kept.iter().map(|x| &x.1)
    }

    pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut Act> {
        self.kept.iter_mut().map(|x| &mut x.1)
    }

    /// Each act kept, with its number.
    pub fn numbered(&self) -> impl DoubleEndedIterator<Item = (u32, &Act)> {
        self.kept.iter().map(|x| (x.0, &x.1))
    }

    pub fn numbered_mut(&mut self) -> impl DoubleEndedIterator<Item = (u32, &mut Act)> {
        self.kept.iter_mut().map(|x| (x.0, &mut x.1))
    }

    pub fn last(&self) -> Option<&Act> {
        self.kept.last().map(|x| &x.1)
    }

    pub fn last_mut(&mut self) -> Option<&mut Act> {
        self.kept.last_mut().map(|x| &mut x.1)
    }

    pub fn clear(&mut self) {
        *self = Acts::default();
    }

    /// Lets go of the acts `f` names; they come back for the count.
    fn let_go(&mut self, f: impl Fn(u32, &Act) -> bool) -> Vec<Act> {
        let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.kept).into_iter().partition(|(k, a)| f(*k, a));
        self.kept = kept;
        self.kept.shrink_to_fit();
        gone.into_iter().map(|x| x.1).collect()
    }
}

impl Index<usize> for Acts {
    type Output = Act;
    fn index(&self, k: usize) -> &Act {
        self.get(k).unwrap_or_else(|| panic!("act {k} of {} was let go or never kept", self.next))
    }
}

impl IndexMut<usize> for Acts {
    fn index_mut(&mut self, k: usize) -> &mut Act {
        let n = self.at(k).unwrap_or_else(|| panic!("act {k} of {} was let go or never kept", self.next));
        &mut self.kept[n].1
    }
}

impl<'a> IntoIterator for &'a Acts {
    type Item = &'a Act;
    type IntoIter = std::iter::Map<std::slice::Iter<'a, (u32, Act)>, fn(&'a (u32, Act)) -> &'a Act>;
    fn into_iter(self) -> Self::IntoIter {
        self.kept.iter().map(|x| &x.1)
    }
}

/// A list with a gap (null) where an act was let go, so a file from before
/// any was reads as it is.
impl serde::Serialize for Acts {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeSeq;
        let mut out = s.serialize_seq(Some(self.len()))?;
        let mut kept = self.kept.iter().peekable();
        for k in 0..self.next {
            out.serialize_element(&kept.next_if(|x| x.0 == k).map(|x| &x.1))?;
        }
        out.end()
    }
}

impl<'de> serde::Deserialize<'de> for Acts {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct List;
        impl<'de> serde::de::Visitor<'de> for List {
            type Value = Acts;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("the list of acts")
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Acts, A::Error> {
                let mut acts = Acts::default();
                while let Some(a) = seq.next_element::<Option<Act>>()? {
                    if let Some(a) = a {
                        acts.kept.push((acts.next, a));
                    }
                    acts.next += 1;
                }
                Ok(acts)
            }
        }
        d.deserialize_seq(List)
    }
}

/// Acts let go, counted: never found, and past anyone's reach.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Gone {
    pub year: i32,
    pub rule: RuleId,
    pub place: Place,
    pub by: Doer,
    pub willful: bool,
    pub n: u32,
}

/// Where an act let go happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Place {
    /// An FBS or FCS program.
    DivisionOne,
    College,
    Club,
    School,
}

/// Who did it, by the kind of man (the measure's rows keep this order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Doer {
    You,
    Coach,
    Staff,
    Player,
    Family,
    Donor,
    Booster,
    Agent,
    Collective,
    Gm,
    Contact,
}

pub fn doer(p: &Party) -> Doer {
    match p {
        Party::You => Doer::You,
        Party::Coach(_) => Doer::Coach,
        Party::Aide(..) | Party::Assistant(_) => Doer::Staff,
        Party::Player(_) => Doer::Player,
        Party::Family(_) => Doer::Family,
        Party::Donor(_) => Doer::Donor,
        Party::Booster(_) => Doer::Booster,
        Party::Agent(_) => Doer::Agent,
        Party::Collective(_) => Doer::Collective,
        Party::Gm(_) => Doer::Gm,
        Party::Contact(_) => Doer::Contact,
    }
}

fn place(w: &World, o: Org) -> Place {
    match o {
        Org::Program(j) if w.programs.get(j).is_some_and(|p| matches!(p.division, Division::FBS | Division::FCS)) => {
            Place::DivisionOne
        }
        Org::Program(_) => Place::College,
        Org::Club(_) => Place::Club,
        Org::School(_) => Place::School,
    }
}

/// Every act stays this many years whatever it is: the longest any reader
/// looks back past the knowers' own horizon (the league's four-year limit,
/// `league::LIMIT_YEARS`, and a donor's payments, `booster::PAID_YEARS`).
const FRESH: i32 = 5;

/// A file from before acts were let go clears its old ones as it loads,
/// once. Any other waits for its next New Year: a second clearing on another
/// day would part a world that was saved from one that played on.
pub(crate) fn after_load(w: &mut World) {
    if std::mem::take(&mut w.infractions.uncleared) {
        sweep(w);
    }
}

/// Each New Year: lets go of the acts nothing can reach any more. One stays
/// while a lead, a case or a cover-up names it, while it is yours or you
/// know of it, while it goes on, and while anyone who knows could still tell
/// (`knowers::live`). A meant break has no limit in the NCAA's book, so a
/// man's old ones at a college stay as long as he is there or a newer one
/// of his there could still open a case that pulls them in (`case::intake`).
pub(crate) fn sweep(w: &mut World) {
    let today = w.today;
    let acts = &w.infractions.acts;
    let named: HashSet<u32> =
        w.infractions.leads.iter().map(|l| l.act).chain(acts.iter().filter_map(|a| a.covers)).collect();
    let open = |a: &Act| a.goes_on || knowers::live(a, today);
    let thread: HashSet<(u64, Org)> = acts.iter().filter(|a| open(a)).map(|a| (knowers::key_of(a.by), a.at)).collect();
    let ends = |k: u32, a: &Act| -> bool {
        let reached = a.case.is_some() || a.out.is_some() || a.covers.is_some() || named.contains(&k);
        if reached || open(a) || a.year + FRESH >= w.year || super::yours::you_knew(a) {
            return false;
        }
        let pulled = matches!(a.at, Org::Program(_))
            && case::in_time(a, today)
            && knowers::pursued(a, today)
            && (thread.contains(&(knowers::key_of(a.by), a.at)) || knowers::there(w, a));
        !pulled
    };
    let ended: HashSet<u32> = acts.numbered().filter(|(k, a)| ends(*k, a)).map(|x| x.0).collect();
    for a in w.infractions.acts.let_go(|k, _| ended.contains(&k)) {
        let g = Gone { year: a.year, rule: a.rule, place: place(w, a.at), by: doer(&a.by), willful: a.willful, n: 1 };
        match w.infractions.gone.iter_mut().find(|x| Gone { n: 1, ..**x } == g) {
            Some(x) => x.n += 1,
            None => w.infractions.gone.push(g),
        }
    }
}
