//! The check-in (mentoring day lane CD2, `docs/design/coach-day.md`, items
//! 4 to 8, agreed by Cain 2026-12-06): you stop for a moment at your stop
//! (`building`) and have a short talk with him on the spot.
//!
//! - **Free but placed** (item 4): a check-in is a one-on-one held where you
//!   are (`talks::open_one_on_one`, marked `talks::CHECK_IN`), up to four
//!   lines (`CHECK_LINES`; chips end in four exchanges as built), on a call
//!   when the moment came by text. It costs no talk hour. A moment lasts
//!   only its stop: a check-in still open when you leave the stop ends
//!   there, what was said standing (`leave`).
//! - **What it builds** (item 5): half a week of contact toward his bond
//!   with you, once a man a week (`bonds::checked_in`); personal talk's
//!   extra week still counts as built (`bonds::personal`), and a check-in
//!   inside a hard moment's 21 days is being there (`bonds::Waiting`).
//! - **Your word on class** (item 6): after a check-in about school a
//!   college man skips less class, once a term, as after any talk about it
//!   (`classes::heed`), and his grades follow. After one about a skipped
//!   lift he skips fewer of them (`training::attend::rule`). A high school keeps no
//!   attendance record, so there it adds to his grades by his coachability,
//!   his work ethic and his bond with you, up to `CLASS_TOP` (`class_word`).
//! - **They drop by** (item 7): `building::drop_by`, a moment like any
//!   other.
//! - **Walked past** (item 8): a man you never stop for, while you stop for
//!   others in his room, loses a little trust over the weeks (`week`).
//!
//! Only your seat: AI coaches keep their built rules. Nothing here reads
//! your coach's ratings (Cain designs those himself). Every size is
//! Claude's, proposed, not confirmed until measured.

use super::building::{self, Cause, Here};
use super::claims::Kind as Point;
use super::life::Event;
use super::scene::{self, Scene};
use super::talks::{self, Reason, Subject, Topic};
use super::{Team, bonds};
use crate::calendar::{Date, Weekday};
use crate::player::Trait;
use crate::training::attend::rule;
use crate::world::coach::Group;
use crate::world::{Stage, World};
use std::collections::BTreeMap;

/// The most lines you say in a check-in (item 4).
pub const CHECK_LINES: u8 = 4;
/// Your word on class: the most it adds to a term's GPA (item 6, about a
/// good academic center's lift).
pub const CLASS_TOP: f64 = 0.02;
/// Walked past: the weeks with no stop before it counts, the trust a week
/// and the most a season (item 8).
pub const WALKED_WEEKS: i32 = 6;
pub const WALKED_WEEK: f32 = 0.005;
pub const WALKED_SEASON: f32 = 0.04;

/// One check-in still open: the scene, the man, the stop it belongs to and
/// whether it is about school.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Open {
    pub scene: u32,
    pub id: u32,
    pub date: Date,
    pub section: u8,
    pub school: bool,
    /// About a lift he skipped with no excuse.
    #[serde(default)]
    pub lift: bool,
}

/// Your check-ins (one store per world, in `Folk`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Checks {
    /// Each man's last check-in with you: the local day and the stop.
    pub last: BTreeMap<u32, (Date, u8)>,
    /// The Monday of the week his check-in contact last counted (once a
    /// man a week).
    pub counted: BTreeMap<u32, Date>,
    /// The day your word on class last counted for him (once a term).
    pub class: BTreeMap<u32, Date>,
    /// Walked past: the season and the trust he has lost to it in it.
    pub walked: BTreeMap<u32, (i32, f32)>,
    /// The first Monday walked past was counted at your seat (a save from
    /// before this lane counts from there).
    pub since: Option<Date>,
    pub open: Vec<Open>,
    /// What your people noticed about your men at the stops you stood at,
    /// the last four weeks (`noticed`): what each man knows he did.
    pub noticed: Vec<super::noticed::Noticed>,
}

impl Checks {
    pub fn is_empty(&self) -> bool {
        *self == Checks::default()
    }
}

/// The talk a moment opens on: what is behind it when you can see it, his
/// life when it is a sign of something personal (the cause comes out by
/// talking, on personal talk's layers).
pub fn topic_of(c: Cause) -> Topic {
    match c {
        Cause::Life(Event::Birth) => Topic::Point(Point::Birth),
        Cause::Life(Event::Wedding) => Topic::Point(Point::Wedding),
        Cause::Life(_) | Cause::Birthday | Cause::DropBy | Cause::DeansList => Subject::Life.into(),
        Cause::Mood(Reason::Benched) => Topic::Point(Point::LostJob),
        Cause::Mood(Reason::JobWon) => Topic::Point(Point::WonJob),
        Cause::Mood(Reason::ArrestShame | Reason::ArrestAnger) => Topic::Point(Point::Arrest),
        Cause::Mood(Reason::PromiseBroken) => Topic::Point(Point::PromiseBroken),
        Cause::Mood(Reason::Discipline) | Cause::Skipped(_) => Subject::Behavior.into(),
        Cause::Mood(Reason::Praise | Reason::PromiseKept) | Cause::Scholarship => Subject::Role.into(),
        Cause::Mood(_) => Subject::Team.into(),
        Cause::Grades => Topic::Point(Point::Grades),
        Cause::Hurt => Topic::Point(Point::Hurt),
        Cause::Back => Topic::Point(Point::Back),
        Cause::FirstStart => Topic::Point(Point::WonJob),
        Cause::FriendGone => Subject::Friend.into(),
    }
}

/// The place a check-in is held, in a scene's words: where you are, or a
/// call when he reached you by text.
fn place_words(h: &Here) -> String {
    match h.place {
        building::Place::Home | building::Place::Phone | building::Place::Road | building::Place::Away => {
            "On the phone".to_string()
        }
        _ => h.words.to_string(),
    }
}

/// Stops for him at your stop now: a short talk on the spot about the
/// moment, at no talk hour. Errs when he has no moment at this stop.
pub fn check_in(w: &mut World, id: u32) -> Result<u32, String> {
    leave_past(w);
    if let Some(o) = w.folk.checks.open.iter().find(|o| o.id == id) {
        return Ok(o.scene);
    }
    let here = building::now(w).ok_or("You have no team.")?;
    let m = here.moments.iter().find(|m| m.id == id).ok_or("He isn't here now: a moment lasts only its stop.")?.clone();
    if m.checked {
        return Err("You already stopped for him here.".into());
    }
    // A talk with him under way somewhere else (your office, an earlier
    // stop) wraps up when this one begins (`wrap::for_new`): you're here now.
    let sid = talks::open_one_on_one(w, id, topic_of(m.cause), Some(place_words(&here)))?;
    let date = w.local_now().date;
    let lift = m.skipped && matches!(m.cause, Cause::Skipped(_));
    w.folk.checks.open.push(Open { scene: sid, id, date, section: here.section as u8, school: m.school(), lift });
    w.folk.checks.last.insert(id, (date, here.section as u8));
    Ok(sid)
}

/// A check-in ended (`talks::finish_talk`): half a week of contact once a
/// man a week, being there for a hard moment still waiting on you, and your
/// word on class when it was about school.
pub(crate) fn finished(w: &mut World, s: &mut Scene, id: u32) {
    let o = w.folk.checks.open.iter().position(|o| o.scene == s.id).map(|k| w.folk.checks.open.remove(k));
    let week = w.today.on_or_before(Weekday::Mon);
    let counts = w.folk.checks.counted.get(&id) != Some(&week);
    if counts {
        w.folk.checks.counted.insert(id, week);
    }
    bonds::checked_in(w, id, counts);
    if o.is_some_and(|o| o.school) && class_word(w, id) {
        s.outcome.push("He knows you're watching his classes now.".into());
    }
    // A word about a skipped lift is a warning, by how he listens.
    if o.is_some_and(|o| o.lift)
        && rule::unanswered(w, id)
        && let Some(me) = w.career.as_ref().map(|c| c.coach)
    {
        rule::told(w, id, 0, me);
        s.outcome.push("He knows you're watching who is at the lifts now.".into());
    }
}

/// Ends every check-in whose stop has passed (a moment lasts only its stop):
/// what was said stands, and one you never spoke in ends with nothing.
pub(crate) fn leave_past(w: &mut World) {
    if w.folk.checks.open.is_empty() {
        return;
    }
    let now = (w.local_now().date, w.section() as u8);
    let past: Vec<Open> = w.folk.checks.open.iter().copied().filter(|o| (o.date, o.section) != now).collect();
    for o in past {
        end_one(w, o);
    }
}

/// Ends every open check-in: you are leaving the stop (Continue, a holiday,
/// a jump).
pub fn leave(w: &mut World) {
    // What was noticed here goes with him to every later talk.
    super::noticed::keep(w);
    let all: Vec<Open> = w.folk.checks.open.clone();
    for o in all {
        end_one(w, o);
    }
}

fn end_one(w: &mut World, o: Open) {
    let done = w.folk.scenes.iter().find(|s| s.id == o.scene).is_none_or(|s| s.done);
    if done {
        w.folk.checks.open.retain(|x| x.scene != o.scene);
        return;
    }
    scene::leave(w, o.scene, |w, s| {
        if s.lines.iter().any(|l| l.by == 1) {
            talks::finish_talk(w, s, o.id);
        } else {
            s.outcome.push("You moved on before you got to talk.".into());
        }
    });
    w.folk.checks.open.retain(|x| x.scene != o.scene);
}

/// The term a day falls in, for once a term: spring (January to May),
/// summer (June and July), fall (August to December).
fn term(d: Date) -> (i32, u8) {
    let (y, m, _) = d.parts();
    (
        y,
        if m <= 5 {
            0
        } else if m <= 7 {
            1
        } else {
            2
        },
    )
}

/// Your word on class (item 6), once a term: at college he goes more, by how
/// he listens (`heed::told`; before 2026-12-29 it was grade points for a man
/// who skipped as much as ever). In high school: 0.02 × clamp(0.5 + 0.25 × coachability z +
/// 0.25 × work ethic z, 0, 1) × (0.5 + his closeness to you), at most
/// `CLASS_TOP`, once a term, onto his GPA (a z is (rating − 10) / 3.5).
/// Whether it did anything.
pub(crate) fn class_word(w: &mut World, id: u32) -> bool {
    let Some(i) = super::person(w, id) else { return false };
    let college = w.people[i].stage == Stage::College;
    if !college && w.people[i].stage != Stage::HighSchool {
        return false;
    }
    let today = w.today;
    if w.folk.checks.class.get(&id).is_some_and(|&d| term(d) == term(today)) {
        return false;
    }
    let me = w.career.as_ref().map(|c| c.coach);
    if college {
        let (Some(me), Some(_)) = (me, crate::world::grades::term_on(today)) else { return false };
        w.folk.checks.class.insert(id, today);
        crate::world::classes::heed::told(w, id, 0, me);
        return true;
    }
    let close = bonds::close(w, id, me) as f64;
    let lift = class_lift(&w.people[i], close);
    w.folk.checks.class.insert(id, today);
    let p = &mut w.people[i];
    p.bg.gpa = (p.bg.gpa + lift).clamp(0.0, 4.0);
    lift > 0.0
}

/// The class word's size for a man at a closeness to you.
pub fn class_lift(p: &crate::world::Person, close: f64) -> f64 {
    let z = |x: f64| ((x - 10.0) / 3.5).clamp(-3.0, 3.0);
    let pers = &p.player.personality;
    let takes = (0.5 + 0.25 * z(pers.coachability) + 0.25 * z(pers.work_ethic)).clamp(0.0, 1.0);
    (CLASS_TOP * takes * (0.5 + close.clamp(0.0, 1.0))).min(CLASS_TOP)
}

/// Walked past (item 8), each Monday at your seat: a man on your roster
/// with no check-in for `WALKED_WEEKS` weeks or more, while you stopped for
/// someone else in his room (his position group) last week, loses
/// `WALKED_WEEK` × his need (`bonds::need`) × (1 + 0.3 × his ego z) of his
/// trust in you, at most `WALKED_SEASON` a season. Any check-in resets the
/// weeks.
pub(crate) fn week(w: &mut World, d: Date) {
    let Some(team) = Team::seat(w) else { return };
    let Some(me) = w.career.as_ref().map(|c| c.coach) else { return };
    let since = *w.folk.checks.since.get_or_insert(d);
    let roster = team.roster(w);
    let last_day = |w: &World, id: u32| w.folk.checks.last.get(&id).map(|x| x.0);
    // The rooms where you stopped for someone last week.
    let mut stopped = [false; crate::world::coach::GROUP_COUNT];
    for &i in &roster {
        let p = &w.people[i];
        if last_day(w, p.player.id).is_some_and(|x| (1..=7).contains(&x.days_to(d))) {
            stopped[Group::of(p.player.position) as usize] = true;
        }
    }
    let season = w.year;
    for &i in &roster {
        let p = &w.people[i];
        let id = p.player.id;
        if !stopped[Group::of(p.player.position) as usize] {
            continue;
        }
        // Weeks with no stop: since his last check-in, the counting began,
        // or he came to you, whichever is latest.
        let with_you = bonds::bond(w, id, me).map_or(0, |b| b.weeks as i32);
        let from = last_day(w, id).map_or(since, |x| x.max(since));
        let weeks = (from.days_to(d) / 7).min(with_you);
        if weeks < WALKED_WEEKS {
            continue;
        }
        let lost = w.folk.checks.walked.get(&id).filter(|x| x.0 == season).map_or(0.0, |x| x.1);
        let (need, _) = bonds::need(p);
        let ego = p.player.personality.traits.z(Trait::Ego) as f32;
        let hit = (WALKED_WEEK * need * (1.0 + 0.3 * ego)).max(0.0).min(WALKED_SEASON - lost);
        if hit <= 0.0 {
            continue;
        }
        w.folk.checks.walked.insert(id, (season, lost + hit));
        let p = &mut w.people[i];
        if p.trust_in == me as u32 {
            p.trust = (p.trust - hit).max(0.0);
        } else if let Some(b) = w.folk.bonds.by.get_mut(&id).and_then(|v| v.iter_mut().find(|b| b.coach == me as u32)) {
            b.trust = (b.trust - hit).max(0.0);
        }
    }
}

/// The yearly trim: men gone from the world, and dates past use.
pub(crate) fn year(w: &mut World) {
    let today = w.today;
    let c = &mut w.folk.checks;
    c.counted.retain(|_, d| d.days_to(today) < 14);
    c.class.retain(|_, d| d.days_to(today) < 200);
    c.walked.retain(|_, x| x.0 >= today.year() - 1);
    let ids: std::collections::BTreeSet<u32> = w.people.iter().map(|p| p.player.id).collect();
    let c = &mut w.folk.checks;
    c.last.retain(|id, _| ids.contains(id));
    c.noticed.retain(|n| ids.contains(&n.id));
}
