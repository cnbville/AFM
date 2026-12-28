//! What a man's record says of each of his skills, for the files of your own
//! club's scouts: his film, his stat line, his test day, his size, whom he
//! played and how old he is go in, an estimate of every rating comes out,
//! with how far such men land from it. Your scouts misread that estimate as
//! the other 31 clubs' scouts misread his grade; no look is centred on a
//! true rating. The weights were learned on trial worlds' draft classes
//! (`grade_check skills`), one set for each table of the grade and for men
//! before and after their test day. Every size is proposed, not confirmed.

use super::cards::Past;
use super::draft_day;
use super::formula::{Evidence, FORTY, Table, fact_names, facts, position_named};
use crate::attributes::{ATTRIBUTE_COUNT, Attr, Attributes};
use crate::calendar::Date;
use crate::positions::POSITION_COUNT;
#[cfg(feature = "debug")]
use crate::positions::Position;
use crate::rng::clamp;
use crate::world::scouting::readers::Staff;
use crate::world::{Person, Stage, World};
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, OnceLock};

/// One number worked out from a card: where it starts, how far men land
/// from it and what each thing on the card adds: its name, its weight and
/// the typical man's.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Line {
    pub start: f64,
    pub miss: f64,
    pub on: Vec<(String, f64, f64)>,
}

/// A position's lines by what they read: each rating by its name, `NOW` and
/// `LATER`.
pub type Lines = BTreeMap<String, Line>;
/// His overall today, and what he should become in his prime.
pub const NOW: &str = "now";
pub const LATER: &str = "later";
/// The four sets, by the grade's table and whether he has been tested:
/// `set_of` says which.
pub type Sets = BTreeMap<String, BTreeMap<String, Lines>>;

/// The set that reads a card.
pub fn set_of(card: &Evidence, table: &Table) -> &'static str {
    match (std::ptr::eq(table, Table::film()), card.tests[FORTY].is_some()) {
        (true, true) => "film, tested",
        (true, false) => "film",
        (false, true) => "book, tested",
        (false, false) => "book",
    }
}

/// What a man's record says of him.
#[derive(Clone, Debug)]
pub(crate) struct Says {
    pub ratings: Attributes,
    pub miss: [f32; ATTRIBUTE_COUNT],
    /// His overall today and in his prime, each with its miss.
    pub now: (f64, f64),
    pub later: (f64, f64),
}

/// A line ready to read: each fact by its place in `fact_names`, its
/// weight and the typical man's.
struct Ready {
    start: f64,
    miss: f64,
    on: Vec<(usize, f64, f64)>,
}

/// A position's lines, ready to read.
struct Job {
    skills: Vec<Ready>,
    now: Ready,
    later: Ready,
}

fn ready(l: &Line) -> Ready {
    let names = fact_names();
    let place = |name: &str| names.iter().position(|n| *n == name).expect("a known fact");
    let on = l.on.iter().map(|(name, w, typical)| (place(name), *w, *typical)).collect();
    Ready { start: l.start, miss: l.miss, on }
}

impl Ready {
    /// What nobody has measured reads as the typical man's.
    fn read(&self, facts: &[Option<f64>]) -> f64 {
        let adds = self.on.iter().filter_map(|&(k, w, typical)| Some(w * (facts[k]? - typical)));
        clamp(self.start + adds.sum::<f64>(), 1.0, 99.0)
    }
}

/// The lines as shipped, by set and position.
pub(crate) fn shipped() -> Sets {
    let lines = super::data("skills.json", include_str!("../../../data/draft_grade/skills.json"));
    serde_json::from_str(&lines).expect("the skills' lines")
}

fn sets() -> &'static BTreeMap<String, Vec<Option<Job>>> {
    static T: OnceLock<BTreeMap<String, Vec<Option<Job>>>> = OnceLock::new();
    T.get_or_init(|| {
        shipped()
            .iter()
            .map(|(set, all)| {
                let mut v: Vec<Option<Job>> = (0..POSITION_COUNT).map(|_| None).collect();
                for (pos, lines) in all {
                    let line = |name: &str| ready(lines.get(name).unwrap_or_else(|| panic!("{set}, {pos}: no {name}")));
                    let skills = Attr::ALL.iter().map(|a| line(&format!("{a:?}"))).collect();
                    let at = position_named(pos).expect("a position's name").index();
                    v[at] = Some(Job { skills, now: line(NOW), later: line(LATER) });
                }
                (set.clone(), v)
            })
            .collect()
    })
}

fn says(card: &Evidence, table: &Table) -> Option<Says> {
    let lines = sets().get(set_of(card, table))?[card.position.index()].as_ref()?;
    let facts = facts(card, table)?;
    let mut ratings = Attributes::default();
    let mut miss = [0.0; ATTRIBUTE_COUNT];
    for (a, l) in Attr::ALL.iter().zip(&lines.skills) {
        ratings.set(*a, l.read(&facts));
        miss[a.index()] = l.miss as f32;
    }
    let one = |l: &Ready| (l.read(&facts), l.miss);
    Some(Says { ratings, miss, now: one(&lines.now), later: one(&lines.later) })
}

/// Today's records of the men who may be in the coming draft, worked out
/// once a day: a screen asks for one man after another. Not in the save.
#[derive(Debug, Default)]
pub(crate) struct Today(Mutex<Option<(Key, Arc<Men>)>>);

/// What each man's record says, by his id.
type Men = HashMap<u32, Arc<Says>>;

/// The day, how many test days are in and how many games have been played.
type Key = (Date, usize, usize);

impl Clone for Today {
    fn clone(&self) -> Today {
        Today::default()
    }
}

/// Nothing of its own to compare: the record says the same.
impl PartialEq for Today {
    fn eq(&self, _: &Today) -> bool {
        true
    }
}

/// Whether a man is one an NFL club scouts for a draft to come: in college,
/// or in this year's class and not signed yet.
fn prospect(stage: Stage) -> bool {
    matches!(stage, Stage::College | Stage::Declared)
}

/// What his record says of a man to a club's own scouts, while the combined
/// grade reads the draft. None for anybody else's staff and anybody else.
pub(crate) fn seen_by(w: &World, staff: Staff, i: usize) -> Option<Arc<Says>> {
    if !super::on(w) || !matches!(staff, Staff::Club(_)) || !prospect(w.people.get(i)?.stage) {
        return None;
    }
    let id = w.people[i].player.id;
    let played = w.college.as_ref().map_or(0, |cs| cs.games.iter().filter(|g| g.played.is_some()).count());
    let key = (w.today, w.draft_film.marks.len(), played);
    let mut held = w.draft_film.skills.0.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((k, all)) = held.as_ref()
        && *k == key
        && let Some(s) = all.get(&id)
    {
        return Some(s.clone());
    }
    let day = draft_day(crate::world::pro::scouts::coming_draft(w));
    let past = Past::of(w);
    let of = |i: usize| {
        let (card, table) = past.card(&w.people[i], day);
        Some((w.people[i].player.id, Arc::new(says(&card, table)?)))
    };
    let same = held.as_ref().filter(|(k, _)| *k == key).map(|(_, all)| all.clone());
    let all = match same {
        // A man the public hasn't read: he joins the day's list.
        Some(all) => {
            let mut all = (*all).clone();
            all.extend(of(i));
            all
        }
        None => {
            let read = |j: usize| j == i || prospect(w.people[j].stage) && w.people[j].cal.draft_read.is_some();
            (0..w.people.len()).into_par_iter().filter(|&j| read(j)).filter_map(of).collect()
        }
    };
    let mine = all.get(&id).cloned();
    *held = Some((key, Arc::new(all)));
    mine
}

/// A man's rating as your own eye can make it out: at an NFL club with the
/// combined grade on, what his record says of a prospect (his effort aside:
/// that is there to see); anywhere else, the rating his play comes from.
pub(crate) fn yours(w: &World, i: usize, a: Attr) -> f64 {
    yours_at(w, i, w.people[i].player.attributes.get(a), a)
}

/// The same for a man at hand.
pub(crate) fn yours_of(w: &World, p: &Person, a: Attr) -> f64 {
    let truth = p.player.attributes.get(a);
    crate::world::scouting::place(w, p.player.id).map_or(truth, |i| yours_at(w, i, truth, a))
}

fn yours_at(w: &World, i: usize, truth: f64, a: Attr) -> f64 {
    let Some(staff) = crate::world::scouting::readers::seat_staff(w) else { return truth };
    // His effort you see for yourself on every snap; no record says it.
    if crate::world::scouting::file::shown_by_effort(a) {
        return truth;
    }
    seen_by(w, staff, i).map_or(truth, |s| s.ratings.get(a))
}

/// Men's cards as the learning reads them (`debug::skill_rows`): his place,
/// his set, his position and his facts. A man already tested also stands
/// among the untested, as he read before his test day.
#[cfg(feature = "debug")]
pub(crate) fn rows(w: &World, people: &[usize]) -> Vec<(usize, &'static str, Position, Vec<Option<f64>>)> {
    let past = Past::of(w);
    let day = draft_day(crate::world::pro::scouts::coming_draft(w));
    people
        .par_iter()
        .flat_map_iter(|&i| {
            let (card, table) = past.card(&w.people[i], day);
            let mut before = card.clone();
            before.tests[..super::formula::HEIGHT].fill(None);
            let tested = card.tests[FORTY].is_some();
            [Some(card), tested.then_some(before)]
                .into_iter()
                .flatten()
                .filter_map(move |c| Some((i, set_of(&c, table), c.position, facts(&c, table)?)))
        })
        .collect()
}
