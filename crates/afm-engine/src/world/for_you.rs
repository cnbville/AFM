//! Continue's second gear (lane T2 of the seed 402 sanity check): "Next for
//! you" plays the sections through to the next thing that is yours, and
//! names it before you press.
//!
//! Continue stops at every section, six times a day, as Cain set it on
//! 2026-10-30 (`docs/design/day-sections.md`, topic 1: an answer to an NIL
//! offer the same day, not a day later). That stays. The sanity check found
//! the cost: five presses for Tue 1 Dec, three of them with nothing or mail
//! only, about 2,190 presses a year. The second gear beside it (agreed by
//! Cain by name, 2026-12-01) plays the same stops in the same order and
//! stands at the first one where something is yours:
//! - a live moment: your kickoff and final whistle, the draft's nights, the
//!   NFL's dates, signing day's first hour, a meeting or a call at its hour
//!   (`World::live_moments`);
//! - a meeting or call that rang on the way (`folk::scene::rings`);
//! - the first stop of a day of yours: game day, a meeting with no hour, a
//!   day at your level when you decide things (`World::morning_stop`; a
//!   meeting with an hour is yours at its hour, `morning`);
//! - an entry new on the open-decisions list (`world::decisions`): a letter
//!   to answer, a calendar call, a story you decide, a call to rule on, the
//!   NIL payday;
//! - a decision of yours coming due: the first stop of the day it lapses,
//!   and its last stop before it lapses (holiday mode's rule, so none passes
//!   silently);
//! - an answer you are waiting for coming back: how the players you put an
//!   NIL number to took it, your staff's answer to a question you sent, a
//!   club's answer on the trade finder (`answers`);
//! - your draft war room (or the CFL's) going live;
//! - your job lost or changed on the way: a firing comes with no meeting
//!   and no decision of its own (`front_office::market::left`);
//! - news big enough to stop for, told on the way (`world::yours`,
//!   `Weight::Stop`);
//! - a close man's hard moment where you are (mentoring day lane CD3,
//!   `docs/design/coach-day.md`): a death, a sick parent or an injury of
//!   four weeks or more of a man who trusts you or is closer, that someone
//!   around you noticed (`folk::building::Moment::yours`), until you have
//!   been there for it. Every other moment the gear skips: they wait on the
//!   card of the stop you stand on.
//!
//! Letters and news are not yours by themselves: the sanity check counted a
//! stop with mail only as a stop with nothing. A letter that needs you is on
//! the open-decisions list; the rest wait in the inbox and on the stop's
//! card. The gear never hands anything to your staff: it only skips the
//! stops with nothing of yours, so the world plays exactly as the same
//! presses of Continue would play it. A stretch with nothing at all stops
//! after `MOST_DAYS`.

use super::World;
use super::coach::Role;
use super::decisions::{self, Decision, Source};
use super::folk::persona::draft::scouts::Question;
use super::folk::scene;
use super::front_office::finder::State;
use crate::calendar::{Date, Level, Moment, Zone, zone};

/// The longest the gear runs with nothing of yours: a month, holiday
/// mode's longest but one (Claude's pick under Cain's proxy, 2026-12-03).
pub const MOST_DAYS: i32 = 30;

/// What was in front of you as you pressed.
#[derive(Clone, Debug)]
pub struct Start {
    /// The open decisions: one not among them is new, and yours.
    open: Vec<Source>,
    /// The ones that lapse before the first stop the gear can reach: they
    /// were on your pinned row as you pressed and lapse on the first leg.
    seen: Vec<Source>,
    /// The questions you sent your staff that wait for an answer.
    asked: Vec<Question>,
    /// The clubs on the trade finder whose answer you wait for.
    bids: Vec<usize>,
    /// Your job as you pressed (`job_of`).
    job: Job,
    /// The day you pressed on.
    day: Date,
}

impl Start {
    pub fn new(w: &World) -> Start {
        let (d, m) = w.next_stop();
        let first = zone::moment(d, m);
        let open = decisions::open(w);
        Start {
            seen: open.iter().filter(|x| x.by.is_some_and(|b| b <= first)).map(|x| x.source).collect(),
            open: open.into_iter().map(|x| x.source).collect(),
            asked: w.folk.live.persona.draft.questions.iter().filter(|q| !q.done).copied().collect(),
            bids: w.front_office.trades.shop.as_ref().map_or(Vec::new(), |s| {
                s.bids.iter().filter(|b| matches!(b.state, State::Waiting)).map(|b| b.club).collect()
            }),
            job: job_of(w),
            day: w.today,
        }
    }
}

/// Where the gear stood and why.
#[derive(Clone, Debug, Default)]
pub struct Stop {
    /// What is yours at this stop, in words, the most pressing first. Never
    /// empty after the gear.
    pub why: Vec<String>,
    /// The stops it played through without stopping.
    pub passed: u32,
}

/// The next thing that is yours, as far as it is known now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Next {
    /// The stop the gear would stand at for it, Eastern.
    pub at: Moment,
    /// What it is, in words.
    pub what: String,
}

/// A decision coming due, in words: what it is, when, and what happens if
/// you don't (holiday mode's return line).
fn due_line(w: &World, d: &Decision) -> String {
    let when = d.by.map_or(String::new(), |b| format!(", due {}", w.when_text(b)));
    format!("{}{when}. If you don't: {}", d.what, d.if_not)
}

/// Whether the clock stands at the first stop of its day.
fn first_stop(w: &World) -> bool {
    w.played > 0 && w.played - 1 == w.seat_zone().stops(w.today)[0]
}

/// What the first stop of day `d` holds for the gear: the morning's line
/// (`World::morning_stop`), unless all it holds is meetings at an hour of
/// that day, which the gear stands at at their hours.
fn morning(w: &World, d: Date) -> Option<String> {
    let line = w.morning_stop(d)?;
    let at_hours = scene::due(w, d).is_some_and(|m| m == line)
        && w.folk.scenes.iter().filter(|s| !s.done && s.stops && s.date == d).all(|s| s.minute.is_some());
    (!at_hours).then_some(line)
}

/// The answers you were waiting for that came back on the leg from `from`
/// to now: how the players took your NIL numbers (each answer comes back
/// at the section after you set it, `front_office::college::remember`),
/// your staff's answers to the questions you sent, the clubs' answers on
/// the trade finder.
fn answers(w: &World, start: &Start, from: Moment) -> Vec<String> {
    let now = w.now();
    let mut why = Vec::new();
    let nil = w.front_office.college.reactions.iter().filter(|r| r.due.is_some_and(|d| d > from && d <= now)).count();
    match nil {
        0 => {}
        1 => why.push("An answer to your NIL number is back.".to_string()),
        n => why.push(format!("{n} answers to your NIL numbers are back.")),
    }
    for q in w.folk.live.persona.draft.questions.iter().filter(|q| q.done) {
        if start.asked.iter().any(|a| Question { done: true, ..*a } == *q) {
            let name = super::marks::name_of(w, q.id).unwrap_or_else(|| "a player".to_string());
            why.push(format!("Your staff's answer on {name} is in."));
        }
    }
    if let Some(s) = &w.front_office.trades.shop {
        if s.open && !s.closed && !start.bids.is_empty() && s.bids.iter().all(|b| b.state != State::Waiting) {
            let offers = s.bids.iter().filter(|b| b.state == State::Offer).count();
            let name = super::marks::name_of(w, s.player).unwrap_or_else(|| "your player".to_string());
            why.push(super::front_office::finder::offer_notice(&name, offers));
        } else {
            for b in s.bids.iter().filter(|b| start.bids.contains(&b.club) && b.state != State::Waiting) {
                why.push(format!("The {} answered on the trade finder.", w.nfl[b.club].name));
            }
        }
    }
    why
}

/// Your job: your team (`World::seat_team`) and your role on its staff
/// when you are an assistant.
type Job = (Option<(Level, usize)>, Option<Role>);

fn job_of(w: &World) -> Job {
    (w.seat_team(), w.career.as_ref().and_then(|c| c.role))
}

/// Your job, lost or changed since you pressed, in words: the firing's own
/// big moment ("You're out at Boise State.") when the world let you go.
fn job_line(w: &World, start: &Start) -> String {
    let fired =
        w.career.as_ref().and_then(|c| c.desk.reveals.iter().rev().find(|r| r.kind == "fired" && r.date >= start.day));
    match (fired, w.seat_team()) {
        (Some(r), _) => format!("{}.", r.name),
        (None, None) => "You're out of a job.".to_string(),
        (None, Some(_)) => "Your job changed.".to_string(),
    }
}

/// Whether the leg from `from` reached another stop of your day: another
/// section or another day on your clock, where the building's moments are
/// drawn afresh (`folk::building::at`).
fn new_stop(w: &World, from: Moment) -> bool {
    let (a, b) = (w.local(from), w.local_now());
    (a.date, Zone::section_of(a.minute)) != (b.date, Zone::section_of(b.minute))
}

/// What of yours stands at the stop just reached (`from`: where the leg
/// began). Empty: nothing, and the gear plays on.
pub fn here(w: &World, start: &Start, from: Moment) -> Vec<String> {
    let mut why = Vec::new();
    if super::scouting::live::holds(w) {
        why.push("The draft is live in your war room.".to_string());
        return why;
    }
    let now = w.now();
    // Your job, lost or changed on the way: nothing is more yours. A job
    // the world took from you is told by the news itself, just below.
    if job_of(w) != start.job && !super::yours::stopped_for(w, super::front_office::parting::KEY, from, now) {
        why.push(job_line(w, start));
    }
    // News big enough to stop for (`world::yours`), told on the way.
    why.extend(super::yours::stops(w, from, now));
    let live = w.live_moment_now();
    let first = live.is_none() && first_stop(w);
    if let Some(l) = &live {
        why.push(format!("{}.", l.what));
    }
    // A meeting or call made on the way rings as it is made (Continue
    // stands for it); one at its hour is the live moment above, and one with
    // no hour is the morning's.
    if live.is_none() && !first {
        for s in w.folk.scenes.iter().filter(|s| !s.done && s.stops && s.date <= w.today) {
            let at = scene::rings(w, s);
            if at > from && at <= now {
                why.push(format!("{}: now.", super::folk::plain(&s.title)));
            }
        }
    }
    if first && let Some(m) = morning(w, w.today) {
        why.push(format!("{m}."));
    }
    // A close man's hard moment where you are (lane CD3), once a stop: a
    // live moment later in the same section stands among the same moments.
    if new_stop(w, from)
        && let Some(h) = super::folk::building::now(w)
    {
        why.extend(h.moments.iter().filter(|m| m.yours).map(|m| m.told()));
    }
    let open = decisions::open(w);
    let mut told: Vec<Source> = Vec::new();
    // New on the list. A meeting that stops you is yours at its hour, not
    // the moment it is set.
    for d in &open {
        let has_hour = matches!(d.source, Source::Meeting(id)
            if w.folk.scenes.iter().any(|s| s.id == id && s.stops));
        if has_hour || start.open.contains(&d.source) {
            continue;
        }
        told.push(d.source);
        why.push(if d.costs && d.by.is_some() {
            format!("{}: {}", d.kind, due_line(w, d))
        } else {
            format!("{}: {}.", d.kind, d.what)
        });
    }
    // Coming due (holiday mode's rule, `decisions::lapsing`): one that
    // costs something has its last chance at the stop before it lapses, and
    // the first stop of the day it lapses on gives you the day.
    let (nd, nm) = w.next_stop();
    let next = zone::moment(nd, nm);
    let tonight = zone::moment(w.today, zone::DAY - 1);
    for d in &open {
        if !d.costs || start.seen.contains(&d.source) || told.contains(&d.source) {
            continue;
        }
        if d.by.is_some_and(|b| b > now && (b <= next || (first && b <= tonight))) {
            why.push(due_line(w, d));
        }
    }
    why.extend(answers(w, start, from));
    why
}

/// One Continue: plays to the next stop, lets the game do its work there
/// (`each_stop`: it files the stop's letters, as after every press), and
/// says what of yours stands there. Empty: nothing.
pub fn leg(w: &mut World, start: &Start, each_stop: &mut dyn FnMut(&mut World)) -> Vec<String> {
    let from = w.now();
    super::clock::continue_until_needed(w);
    // The letters first: a letter filed here can be a new decision.
    each_stop(w);
    here(w, start, from)
}

/// The second gear: plays stop by stop, as Continue does, and stands at the
/// first stop where something is yours. Stops at once when your war room
/// holds the clock, and after `MOST_DAYS` with nothing.
/// The gear's stop while a player of yours thinks something over.
pub const THINKING: &str = "A player of yours is thinking something over.";

pub fn run(w: &mut World, each_stop: &mut dyn FnMut(&mut World)) -> Stop {
    let start = Start::new(w);
    let mut passed = 0;
    loop {
        let from = w.now();
        let why = leg(w, &start, each_stop);
        if !why.is_empty() {
            return Stop { why, passed };
        }
        // A player of yours thinking something over waits on his one call
        // (talk understanding, lane MT2): the gear stops so the game can
        // make it before his day plays on.
        if w.typed_talks && !w.folk.live.persona.minds.pending.is_empty() {
            return Stop { why: vec![THINKING.to_string()], passed };
        }
        // The clock always moves unless something holds it (`here` names
        // the war room); this only guards the loop.
        if w.now() == from {
            return Stop { why: vec!["The clock is held here.".to_string()], passed };
        }
        if start.day.days_to(w.today) >= MOST_DAYS {
            return Stop { why: vec![format!("{MOST_DAYS} days with nothing that is yours.")], passed };
        }
        passed += 1;
    }
}

/// The stop the gear stands at for a decision that lapses at `by`: the
/// first stop of its day, or the last stop before it when it lapses before
/// that.
fn due_stop(w: &World, by: Moment) -> Option<Moment> {
    let z = w.seat_zone();
    let (day, _) = zone::world_day(by);
    // At a stop on its very minute it has lapsed: the stop before is its
    // last chance (`here`).
    let first = zone::moment(day, z.stops(day)[0]);
    if first < by {
        return Some(first);
    }
    let prev = day.add(-1);
    z.stops(prev).into_iter().map(|m| zone::moment(prev, m)).filter(|&m| m < by).max()
}

/// The next thing that is yours, as far as the world knows it now: a live
/// moment, the morning of a day of yours, a decision of yours coming due or
/// an NIL answer on its way, whichever comes first within `MOST_DAYS`.
/// What can't be known yet (a call, a new decision, an answer whose hour
/// isn't set) is not here; the gear stops for it all the same. The empty
/// stop's line and the gear's hover name it (lane T2).
pub fn next(w: &World) -> Option<Next> {
    let now = w.now();
    let z = w.seat_zone();
    let mut best: Option<Next> = None;
    // The earliest after now wins; at the same stop the first named stays.
    let take = |best: &mut Option<Next>, at: Moment, what: String| {
        if at > now && best.as_ref().is_none_or(|b| at < b.at) {
            *best = Some(Next { at, what });
        }
    };
    for d in decisions::open(w).iter().filter(|d| d.costs) {
        if let Some((by, at)) = d.by.and_then(|b| due_stop(w, b).map(|at| (b, at))) {
            take(&mut best, at, format!("{}, due {}", d.what, w.when_text(by)));
        }
    }
    for r in &w.front_office.college.reactions {
        if let Some(at) = r.due {
            take(&mut best, at, "Answers to your NIL numbers come back".to_string());
        }
    }
    for k in 0..=MOST_DAYS {
        let d = w.today.add(k);
        let dawn = zone::moment(d, z.stops(d)[0]);
        if best.as_ref().is_some_and(|b| b.at < dawn) {
            break;
        }
        for l in w.live_moments(d) {
            take(&mut best, zone::moment(d, l.minute), l.what);
        }
        if let Some(m) = morning(w, d) {
            take(&mut best, dawn, m);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::{Level, Zone};
    use crate::world::folk::scene::{Kind, Scene};
    use crate::world::front_office::college::{MoneyKind, Mood, Reaction};

    fn small() -> World {
        World::empty(super::super::WorldOptions {
            scale: 0.002,
            history_years: 0,
            seed: 68,
            names: super::super::names::NameMode::Fictional,
            ..Default::default()
        })
    }

    /// A college seat on the Pacific clock (the clock tests' world).
    fn seated() -> World {
        let mut w = small();
        let p = (0..w.programs.len())
            .find(|&t| w.team_zone(Level::College, t) == Zone::Pacific)
            .expect("a Pacific program");
        w.seat = Some(super::super::Seat { level: Level::College, nfl_team: None, program: Some(p), other: None });
        w
    }

    /// Presses the gear until the clock passes `until`: where it stood and
    /// why, and that it never ran past what `next` named before each press.
    fn press_to(w: &mut World, until: Moment) -> Vec<(Moment, Vec<String>)> {
        let mut stood = Vec::new();
        while w.now() < until {
            let ahead = next(w);
            let stop = run(w, &mut |_| {});
            if let Some(a) = ahead {
                assert!(w.now() <= a.at, "the gear ran past {a:?} to {}", w.when_text(w.now()));
            }
            assert!(!stop.why.is_empty(), "the gear says why it stopped");
            stood.push((w.now(), stop.why));
        }
        stood
    }

    fn why_at(stood: &[(Moment, Vec<String>)], at: Moment) -> String {
        stood.iter().find(|x| x.0 == at).map(|x| x.1.join(" | ")).unwrap_or_default()
    }

    /// The gear only skips stops: every stop it plays through is the stop
    /// the next press of Continue would stand at, and the world it leaves is
    /// the one the same presses of Continue leave, seed for seed.
    #[test]
    fn the_gear_plays_the_same_world_as_continue() {
        let prints = |w: &World| {
            use crate::world::wlog::fp::of;
            [of(&w.rng), of(&w.people), of(&w.programs), of(&w.clubs), of(&w.news), of(&w.calendar.events)]
        };
        let (mut a, mut b) = (seated(), seated());
        let end = a.today.add(12);
        let mut gear_stops = Vec::new();
        let mut presses = 0;
        while a.today < end {
            run(&mut a, &mut |w| gear_stops.push(w.now()));
            presses += 1;
        }
        let mut stops = Vec::new();
        while b.now() < a.now() {
            b.continue_until_needed();
            stops.push(b.now());
        }
        assert_eq!(gear_stops, stops, "the gear stood (or played through) where Continue stands");
        assert_eq!((a.today, a.played), (b.today, b.played));
        assert_eq!(prints(&a), prints(&b), "the gear changed the world");
        assert!(presses < stops.len(), "the gear played stops through: {presses} presses, {} stops", stops.len());
    }

    /// A meeting with an hour: the gear stands at its hour, not at the
    /// morning before it. One with no hour rings at its morning.
    #[test]
    fn the_gear_stands_at_a_meeting() {
        let mut w = seated();
        let z = w.seat_zone();
        let (d1, d2) = (w.today.add(2), w.today.add(4));
        let mut s = Scene::new(Kind::TeamMeeting, d1, "The hour meeting");
        s.minute = Some(10 * 60);
        crate::world::folk::scene::add(&mut w, s);
        let id2 = crate::world::folk::scene::add(&mut w, Scene::new(Kind::TeamMeeting, d2, "The morning meeting"));
        // `add` gives a meeting its kind's usual hour: this one has none.
        w.folk.scenes.iter_mut().filter(|s| s.id == id2).for_each(|s| s.minute = None);
        let hour = z.to_eastern(Moment::at(d1, 10, 0));
        let dawn1 = zone::moment(d1, z.stops(d1)[0]);
        let dawn2 = zone::moment(d2, z.stops(d2)[0]);
        let mut stood = press_to(&mut w, hour);
        assert!(why_at(&stood, hour).contains("Meeting: The hour meeting"), "{stood:?}");
        assert!(!why_at(&stood, dawn1).contains("The hour meeting"), "{stood:?}");
        // As at its hour Continue would: your staff takes it.
        let id = w.folk.scenes.iter().find(|s| s.title == "The hour meeting").map(|s| s.id).unwrap();
        crate::world::folk::scene::hand(&mut w, id).unwrap();
        stood = press_to(&mut w, dawn2);
        assert!(why_at(&stood, dawn2).contains("The morning meeting"), "{stood:?}");
    }

    /// The answer to an NIL number comes back at the section after it was
    /// set: the gear stands there.
    #[test]
    fn the_gear_stands_when_an_nil_answer_comes_back() {
        let mut w = seated();
        let z = w.seat_zone();
        let d = w.today.add(1);
        let due = zone::moment(d, z.stops(d)[2]);
        let id = w.people.first().map_or(0, |p| p.player.id);
        w.front_office.college.reactions.push(Reaction {
            id,
            kind: MoneyKind::Portal,
            date: w.today,
            money: 50_000.0,
            mood: Mood::Pleased,
            text: String::new(),
            due: Some(due),
        });
        assert!(next(&w).is_some_and(|n| n.at <= due));
        let stood = press_to(&mut w, due);
        assert!(why_at(&stood, due).contains("An answer to your NIL number is back."), "{stood:?}");
    }

    /// A job lost on the way stops the gear at that stop: a firing has no
    /// meeting and no decision of its own.
    #[test]
    fn the_gear_stops_when_you_lose_your_job() {
        let mut w = seated();
        let mut legs = 0;
        let stop = run(&mut w, &mut |w| {
            legs += 1;
            if legs == 1 {
                // As `front_office::market::left` leaves you: your level,
                // no team.
                w.seat = w.seat.map(|s| super::super::Seat { program: None, ..s });
            }
        });
        assert_eq!(stop.passed, 0, "{:?}", stop.why);
        assert!(stop.why.iter().any(|x| x == "You're out of a job."), "{:?}", stop.why);
        // Out of work, the next press starts from no team.
        assert_eq!(Start::new(&w).job, (None, None));
    }

    /// With nothing of yours anywhere, the gear stops after `MOST_DAYS`.
    #[test]
    fn a_stretch_with_nothing_stops_after_a_month() {
        let mut w = small();
        let start = w.today;
        let stop = run(&mut w, &mut |_| {});
        if start.days_to(w.today) >= MOST_DAYS {
            assert_eq!(stop.why, [format!("{MOST_DAYS} days with nothing that is yours.")]);
            assert!(stop.passed as i32 >= MOST_DAYS * 6 - 6, "{}", stop.passed);
        } else {
            assert!(!stop.why.is_empty());
        }
    }
}
