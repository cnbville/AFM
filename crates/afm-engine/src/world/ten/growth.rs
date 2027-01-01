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
use crate::world::folk::scene::Kind;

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
    /// The meetings already counted (`Scene::id`).
    pub met: Vec<u32>,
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

/// Part of a stretch of work, for the small things you do often.
pub fn part(w: &mut World, a: Attr, what: &str, size: f64) {
    count(w, a, what, size);
}

/// Something bigger you lived through (a story you handled, a chase that
/// paid), 0.25 to 1 by its size.
pub(crate) fn lived(w: &mut World, a: Attr, size: f64) {
    count(w, a, "What you lived through", sizes::LIVED * size);
}

pub(crate) fn count(w: &mut World, a: Attr, what: &str, reps: f64) {
    let Some(c) = w.career.as_mut() else { return };
    let l = &mut c.you.path.learning;
    let times = l.did.iter().find(|x| x.0 == a && x.1 == what).map_or(0, |x| x.2);
    if times as f64 * reps >= sizes::WEEK_ONE {
        return;
    }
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

/// What holding a meeting yourself works, and what it is called.
fn meeting(k: Kind) -> Option<(Attr, &'static str)> {
    use Kind::*;
    Some(match k {
        TeamMeeting | TeamTalk | Leaders | Captains | PositionRoom | Council => {
            (Attr::Leadership, "Meetings with your team")
        }
        OneOnOne | FlightRisks | ReachOut | StarPower | OfficialTalk | Sitdown => {
            (Attr::Relationships, "Talks with your people")
        }
        Recruiting | HomeVisit | RecruitCall | RecruitMessage | CollegeCall | PortalCall | PortalVisit
        | SigneeRelease | Ground | Feeder => (Attr::Relationships, "Talks with recruits and their coaches"),
        FamilyCall | Parents | ParentCall => (Attr::Relationships, "Talks with families"),
        Booster | Capital => (Attr::Relationships, "Talks with boosters"),
        Interview | SecondOpinion | Reference | CombineTalk | DraftTalk => {
            (Attr::Evaluation, "Interviews and second opinions")
        }
        Negotiation | Proposal | JobInterview | JobCall | Gm => (Attr::Negotiation, "Deals you talked out yourself"),
        Discipline | Compliance | Academic => (Attr::Discipline, "Rulings and rules"),
        StaffMeeting | Plan | InstallMeeting => (Attr::Scheme, "Meetings about what you run"),
        Trainer => (Attr::Development, "Talks with your trainers"),
        _ => return None,
    })
}

/// Your staff holds this meeting for you: it is never counted as yours.
pub(crate) fn handed(w: &mut World, scene: u32) {
    if let Some(c) = w.career.as_mut() {
        c.you.path.learning.met.push(scene);
    }
}

/// The meetings you held yourself since the last count.
fn meetings(w: &mut World) {
    let Some(c) = w.career.as_ref() else { return };
    let met = &c.you.path.learning.met;
    // A meeting can wait for you past its day; older ones are history.
    let since = w.today.add(-21);
    let held: Vec<(u32, Kind)> = w
        .folk
        .scenes
        .iter()
        .filter(|s| s.done && s.date >= since && s.opened && s.handed.is_none() && !met.contains(&s.id))
        .map(|s| (s.id, s.kind))
        .collect();
    for (id, k) in held {
        if let Some((a, what)) = meeting(k) {
            did(w, a, what);
        }
        if let Some(c) = w.career.as_mut() {
            c.you.path.learning.met.push(id);
        }
    }
    let here: std::collections::BTreeSet<u32> =
        w.folk.scenes.iter().filter(|s| s.date >= since).map(|s| s.id).collect();
    if let Some(c) = w.career.as_mut() {
        c.you.path.learning.met.retain(|id| here.contains(id));
    }
}

/// Every Monday of a career: the week behind you is learned.
pub(crate) fn week(w: &mut World, d: Date) {
    meetings(w);
    let year = w.year;
    let Some(c) = w.career.as_mut() else { return };
    let Some(co) = w.coaches.get_mut(c.coach) else { return };
    let working = if co.job.is_some() { 1.0 } else { sizes::OUT_OF_WORK };
    let Some(ten) = co.ten_mut() else { return };
    let l = &mut c.you.path.learning;
    if l.season.is_none_or(|s| s.0 != year) {
        l.season = Some((year, *ten));
    }
    let gains = split(l.reps, ten).map(|g| g * working);
    for (a, g) in Attr::ALL.into_iter().zip(gains) {
        ten.set(a, ten.get(a) + g);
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

/// Where a value stands after `weeks` weeks in which `reps` stretches of a
/// week's work go to it and `rest` to the other nine.
pub fn after(v: f64, weeks: u32, reps: f64, rest: f64) -> f64 {
    let sum = reps + rest + ATTRS as f64 * sizes::WEEK_BASE;
    (0..weeks).fold(v, |v, _| v + sizes::WEEK_LEARNS * (reps + sizes::WEEK_BASE) / sum * room(v))
}

/// Your ten on a day behind you, from the weeks kept.
pub fn back_on(l: &Learning, now: &Ability, d: Date) -> Ability {
    let mut a = *now;
    for w in l.weeks.iter().filter(|w| w.to > d) {
        for (k, g) in Attr::ALL.into_iter().zip(w.gains) {
            a.set(k, a.get(k) - g as f64);
        }
    }
    a
}
