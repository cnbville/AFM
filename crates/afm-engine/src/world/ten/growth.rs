//! How you grow: by doing. Everything you do as a coach counts into the
//! week's learning in the one attribute it works (`did`): film into
//! Evaluation, sitting down with a player into Relationships, and so on.
//! Each Monday the week's learning is split by what you did most, so ten
//! attributes never all grow at once: a week is too short for that. Work
//! your staff did for you still teaches you a little of everything.
//!
//! Every other coach in the world grows by his job each year
//! (`Coach::age_one_year`).

use super::{ATTRS, Ability, Attr, sizes};
use crate::calendar::Date;
use crate::world::World;

/// This week's work, and what the last ones taught you.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Learning {
    /// What you did this week, by attribute (`Attr::ALL`'s order).
    pub reps: [f32; ATTRS],
    /// The same in words, with how often.
    pub did: Vec<(Attr, String, u16)>,
    /// The weeks behind you, newest last.
    pub weeks: Vec<Week>,
    /// The season your last snapshot is of, and your ten when it began.
    pub season: Option<(i32, Ability)>,
}

/// What one week taught you.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Week {
    pub to: Date,
    pub gains: [f32; ATTRS],
    pub did: Vec<(Attr, String, u16)>,
}

/// The weeks kept: a year and a little.
const WEEKS_KEPT: usize = 56;
/// The different things a week keeps in words.
const DID_KEPT: usize = 24;

/// You did something that works an attribute: `what` in plain words
/// ("Film sessions"), worth one stretch of work.
pub fn did(w: &mut World, a: Attr, what: &str) {
    count(w, a, what, 1.0);
}

/// Something bigger you lived through (a story you handled, a chase that
/// paid), 0.25 to 1 by its size.
pub(crate) fn lived(w: &mut World, a: Attr, size: f64) {
    count(w, a, "What you lived through", sizes::LIVED * size);
}

pub(crate) fn count(w: &mut World, a: Attr, what: &str, reps: f64) {
    let Some(c) = w.career.as_mut() else { return };
    let l = &mut c.you.path.learning;
    // The tenth talk of a week teaches less than the first.
    let before = l.reps[a as usize] as f64;
    l.reps[a as usize] = (before + reps / (1.0 + before / sizes::WEEK_FULL)) as f32;
    if let Some(x) = l.did.iter_mut().find(|x| x.0 == a && x.1 == what) {
        x.2 = x.2.saturating_add(1);
    } else if l.did.len() < DID_KEPT {
        l.did.push((a, what.to_string(), 1));
    }
}

/// How much of the week's learning still takes at this height: the last
/// points come slowest.
pub fn room(v: f64) -> f64 {
    ((20.0 - v) / 10.0).clamp(0.0, sizes::ROOM_MOST)
}

/// What each attribute would gain this week by what you have done so far.
pub fn split(reps: [f32; ATTRS], now: &Ability) -> [f64; ATTRS] {
    let all = reps.map(|r| r as f64 + sizes::WEEK_BASE);
    let sum: f64 = all.iter().sum();
    std::array::from_fn(|k| sizes::WEEK_LEARNS * all[k] / sum * room(now.parts()[k]))
}

/// Every Monday of a career: the week behind you is learned.
pub(crate) fn week(w: &mut World, d: Date) {
    let year = w.year;
    let Some(c) = w.career.as_mut() else { return };
    let Some(co) = w.coaches.get_mut(c.coach) else { return };
    let l = &mut c.you.path.learning;
    if l.season.is_none_or(|s| s.0 != year) {
        l.season = Some((year, co.ability));
    }
    let working = if co.job.is_some() { 1.0 } else { sizes::OUT_OF_WORK };
    let gains = split(l.reps, &co.ability).map(|g| g * working);
    for (a, g) in Attr::ALL.into_iter().zip(gains) {
        co.ability.set(a, co.ability.get(a) + g);
    }
    let mut did = std::mem::take(&mut l.did);
    did.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)).then_with(|| a.1.cmp(&b.1)));
    l.weeks.push(Week { to: d, gains: gains.map(|g| g as f32), did });
    let n = l.weeks.len();
    if n > WEEKS_KEPT {
        l.weeks.drain(..n - WEEKS_KEPT);
    }
    l.reps = [0.0; ATTRS];
}
