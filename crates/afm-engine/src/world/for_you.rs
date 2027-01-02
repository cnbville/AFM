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
//! - an answer you are waiting for coming back (`world::waiting_on`, the one
//!   list of them): how the players you put an NIL number to took it, your
//!   staff's answer to a question you sent, a club's answer on the trade
//!   finder, a coach's or a free agent's word on your offer (`answers`);
//! - your draft war room (or the CFL's) going live;
//! - your job lost or changed on the way: a firing comes with no meeting
//!   and no decision of its own (`front_office::market::left`);
//! - news big enough to stop for, told on the way (`world::yours`,
//!   `Weight::Stop`, and a target of your own who picks another school,
//!   `News::gear`);
//! - your game week (screen gaps of 2026-12-22, gap 11): 8 AM the morning
//!   after your game, on its page (`morning_after`); 8 AM the morning the
//!   week's plan is in, and once more the day before the game while parts of
//!   it still wait for your look (`plan_line`), unless you handed the plan to
//!   your staff for the week or the season; a coordinator's plan is his own
//!   side, and its last day is the one before his head coach signs it off
//!   (`side_plan`);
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
//!
//! A long press can be watched and stopped (`Run`): the game plays it a few
//! stops at a time, so the screen shows the day it is on, and you can stand
//! at the stop it has reached. However it is cut up, the world is the same.

use super::World;
use super::coach::Role;
use super::decisions::{self, Decision, Source};
use super::folk::persona::Them;
use super::folk::persona::draft::scouts::Question;
use super::folk::persona::talk::channels;
use super::folk::scene;
use super::front_office::errands;
use super::front_office::finder::State;
use super::waiting_on;
use super::{plans, side_plan};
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
    /// What you were waiting on (`waiting_on::open`).
    waits: Vec<waiting_on::Source>,
    /// The clubs on the trade finder whose answer you wait for.
    bids: Vec<(u32, usize)>,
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
            waits: waiting_on::open(w).into_iter().map(|x| x.source).collect(),
            bids: w
                .front_office
                .trades
                .shops
                .iter()
                .flat_map(|s| s.bids.iter().filter(|b| matches!(b.state, State::Waiting)).map(|b| (s.player, b.club)))
                .collect(),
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

/// The stop your mornings of football work start at: 8 AM on your clock,
/// your day's second section, as "Finish the day" stops after a game
/// (`clock::on_to_morning_after`).
fn work_stop(w: &World, d: Date) -> Moment {
    zone::moment(d, w.seat_zone().stops(d)[1])
}

/// Your last game's line, when `d` is the morning after it.
fn last_night(w: &World, d: Date) -> Option<String> {
    let team = super::folk::Team::seat(w)?;
    let g = w.seat_games().last()?;
    (g.date.add(1) == d && super::folk::claims::side_of(g, team).is_some())
        .then(|| format!("The morning after: {}", w.game_line(g)))
}

/// Whether you stand at 8 AM the morning after your game: its page opens,
/// whichever gear (or "Finish the day") brought you.
pub fn morning_after(w: &World) -> bool {
    w.now() == work_stop(w, w.today) && last_night(w, w.today).is_some()
}

/// The week's plan while it is yours to check.
struct PlanWeek {
    /// The game, and the opponent's name.
    game: Date,
    opp: String,
    /// Its parts still waiting for your look, or all of them while your
    /// coordinators haven't drafted it yet.
    waiting: usize,
    drafted: bool,
    /// The morning it is in: after plan day's night and after your last
    /// game, or the morning after a new team's first draft.
    ready: Date,
    /// The last day to check it: the day before the game, or before your
    /// head coach signs off the side you run for him, and his last name.
    last: Date,
    signs: Option<String>,
}

/// The plan for your next game, while parts of it wait for you: a
/// coordinator's are his own side's (`World::plan_sides`). None for a
/// position coach, while an interim calls the games, you're out on your
/// doctor's orders or suspended, once you locked it, and when you handed it
/// to your staff for the week or the season.
fn plan_week(w: &World) -> Option<PlanWeek> {
    w.career.as_ref()?;
    let sides = w.plan_sides();
    if sides == [false; 2] || w.seat_interim().is_some() || crate::world::folk::you::off_duty(w, w.today) {
        return None;
    }
    let n = plans::next_game(w)?;
    let l = &w.plans.levers;
    if l.is_handed(plans::PLAN_LEVER, n.date)
        || l.is_off(plans::PLAN_LEVER, w.season_now())
        || (w.plans.week.game == Some(n.date) && w.plans.week.locked)
    {
        return None;
    }
    let plan_day = plans::plan_day(n.level, n.date);
    // An early look nobody touched is drafted again on plan day.
    let draft = w
        .plans
        .draft
        .as_ref()
        .filter(|d| d.game == n.date && d.opp == n.opp && !(w.today <= plan_day && d.early_look(n.level)));
    // The coordinators draft overnight (`plans::day`), once the last game
    // is played.
    let night = w.seat_games().last().map_or(plan_day, |g| plan_day.max(g.date));
    let night = match draft {
        Some(d) if d.round == 0 => night.max(d.drafted),
        Some(_) => night,
        None => night.max(w.today),
    };
    let mine = [0, 1].into_iter().filter(|&s| sides[s]);
    let waiting = match draft {
        Some(d) => mine.map(|s| d.status[s].iter().filter(|&&x| x == 0).count()).sum(),
        None => mine.count() * plans::PARTS.len(),
    };
    let (last, signs) = match side_plan::yours(w) {
        Some((_, hc)) => (side_plan::days(w, &n).sign.add(-1), Some(super::ground::staff::last(w, hc))),
        None => (n.date.add(-1), None),
    };
    (waiting > 0).then(|| PlanWeek {
        game: n.date,
        opp: plans::team_name(w, n.level, n.opp),
        waiting,
        drafted: draft.is_some(),
        ready: night.add(1),
        last,
        signs,
    })
}

/// The parts of your next game's plan still waiting for your look, 0 once it
/// is checked, locked or your staff's: what goes in as they drew it.
pub fn plan_waiting(w: &World) -> usize {
    plan_week(w).filter(|p| p.drafted).map_or(0, |p| p.waiting)
}

/// "1 part", "12 parts".
fn parts(n: usize) -> String {
    format!("{n} {}", if n == 1 { "part" } else { "parts" })
}

/// What the week's plan has for you at 8 AM on `d`: that it is in, then, on
/// the last day to check it, what still waits.
fn plan_line(p: &PlanWeek, d: Date) -> Option<String> {
    let waits = parts(p.waiting);
    if d == p.ready && d < p.game {
        let plan = if p.signs.is_some() { "Your side of the plan" } else { "The plan" };
        Some(format!("{plan} for {} is in: {waits} to check", p.opp))
    } else if d == p.last && p.ready < d {
        Some(match &p.signs {
            Some(hc) => format!("{hc} signs off the plan for {} tomorrow: {waits} of your side still to check", p.opp),
            None => format!("{} is tomorrow: {waits} of the plan still to check", p.opp),
        })
    } else {
        None
    }
}

/// What of the week's plan stands at this stop, in words: at 8 AM the day it
/// is in and the last day to check it (`plan_line`), and on game day's first
/// stop the parts that go in as your staff drew them.
pub fn plan_here(w: &World) -> Option<String> {
    let at_work = w.now() == work_stop(w, w.today);
    if !at_work && !first_stop(w) {
        return None;
    }
    let p = plan_week(w).filter(|p| p.drafted)?;
    if at_work {
        return plan_line(&p, w.today).map(|l| format!("{l}."));
    }
    (p.game == w.today).then(|| {
        let who = if p.signs.is_some() { "your position coaches" } else { "your staff" };
        let rest = if p.waiting == 1 { "it goes in as" } else { "they go in as" };
        let it = if p.waiting == 1 { "it" } else { "them" };
        format!("{} of the plan unchecked: {rest} {who} drew {it}.", parts(p.waiting))
    })
}

/// The answers you were waiting for that came back on the leg from `from`
/// to now: how the players took your NIL numbers (each answer comes back
/// at the section after you set it, `front_office::college::remember`),
/// your staff's answers to the questions you sent, the clubs' answers on
/// the trade finder, and the word of anyone else you had an offer out to
/// (a coach, a free agent, a man who took it home).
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
        let sent = |a: &waiting_on::Source| matches!(a, waiting_on::Source::Question(a) if Question { done: true, ..*a } == *q);
        if start.waits.iter().any(sent) {
            let name = super::marks::name_of(w, q.id).unwrap_or_else(|| "a player".to_string());
            why.push(format!("Your staff's answer on {name} is in."));
        }
    }
    for s in &w.front_office.trades.shops {
        let waited: Vec<usize> = start.bids.iter().filter(|b| b.0 == s.player).map(|b| b.1).collect();
        if s.open && !s.closed && !waited.is_empty() && s.bids.iter().all(|b| b.state != State::Waiting) {
            let offers = s.bids.iter().filter(|b| b.state == State::Offer).count();
            let name = super::marks::name_of(w, s.player).unwrap_or_else(|| "your player".to_string());
            why.push(super::front_office::finder::offer_notice(&name, offers));
        } else {
            for b in s.bids.iter().filter(|b| waited.contains(&b.club) && b.state != State::Waiting) {
                why.push(format!("The {} answered on the trade finder.", w.nfl[b.club].name));
            }
        }
    }
    // A coach you sent who came home with nothing to answer (his text is on
    // the open-decisions list).
    for s in &start.waits {
        if let waiting_on::Source::Errand(id) = *s
            && let Some(e) = errands::get(w, id).filter(|e| e.state == errands::State::Done)
        {
            why.push(format!("{}: {}", errands::coach_name(w, e.order.coach), e.outcome));
        }
    }
    // Your offers out: gone off the list, his answer is in.
    let offer = |s: &waiting_on::Source| match *s {
        waiting_on::Source::Coach(c) => Some(Them::Coach(c)),
        waiting_on::Source::FreeAgent(id) => Some(Them::Player(id)),
        waiting_on::Source::Owed(who) => Some(who),
        _ => None,
    };
    if start.waits.iter().any(|s| offer(s).is_some()) {
        let now: Vec<_> = waiting_on::open(w).into_iter().map(|x| x.source).collect();
        for s in start.waits.iter().filter(|s| !now.contains(s)) {
            if let Some(who) = offer(s) {
                why.push(format!("{} has answered your offer.", channels::name(w, who)));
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
    why.extend(super::yours::gear_stops(w, from, now));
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
    // Your game week: the morning after, and the plan while it waits.
    if now == work_stop(w, w.today)
        && let Some(l) = last_night(w, w.today)
    {
        why.push(format!("{l}."));
    }
    why.extend(plan_here(w));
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
        // A job offer is told by its own news, when it is the best on the
        // table (`market::tell_offer`).
        if has_hour || matches!(d.source, Source::JobOffer(_)) || start.open.contains(&d.source) {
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

/// The gear's stop while a player of yours thinks something over.
pub const THINKING: &str = "A player of yours is thinking something over.";

/// The gear's stop when you end a long press yourself.
pub const STOPPED: &str = "You stopped it here.";

/// One press of the second gear, played a stop at a time so it can be
/// watched and stopped: what was in front of you as you pressed, and how
/// far it has come.
#[derive(Clone, Debug)]
pub struct Run {
    start: Start,
    /// When you pressed.
    pub from: Moment,
    /// The stops played through so far.
    pub passed: u32,
    /// Where the clock stood after the last stop: a clock moved by anything
    /// else ends the run.
    at: Moment,
}

impl Run {
    pub fn new(w: &World) -> Run {
        Run { start: Start::new(w), from: w.now(), passed: 0, at: w.now() }
    }

    /// Whether the clock still stands where the run left it.
    pub fn holds(&self, w: &World) -> bool {
        w.now() == self.at
    }

    /// Plays to the next stop, as Continue does. Some where the gear
    /// stands: something is yours, your war room holds the clock, or
    /// `MOST_DAYS` passed with nothing.
    pub fn step(&mut self, w: &mut World, each_stop: &mut dyn FnMut(&mut World)) -> Option<Stop> {
        let from = w.now();
        let why = leg(w, &self.start, each_stop);
        self.at = w.now();
        let why = if !why.is_empty() {
            why
        } else if w.typed_talks && !w.folk.live.persona.minds.pending.is_empty() {
            // A player of yours thinking something over waits on his one
            // call (talk understanding, lane MT2): the gear stops so the
            // game can make it before his day plays on.
            vec![THINKING.to_string()]
        } else if w.now() == from {
            // The clock always moves unless something holds it (`here`
            // names the war room); this only guards the loop.
            vec!["The clock is held here.".to_string()]
        } else if self.start.day.days_to(w.today) >= MOST_DAYS {
            vec![format!("{MOST_DAYS} days with nothing that is yours.")]
        } else {
            self.passed += 1;
            return None;
        };
        Some(Stop { why, passed: self.passed })
    }

    /// You end the run at the stop it has reached: the stops before it were
    /// played through, and you stand at this one.
    pub fn stop(self) -> Stop {
        Stop { why: vec![STOPPED.to_string()], passed: self.passed.saturating_sub(1) }
    }
}

/// The second gear: plays stop by stop, as Continue does, and stands at the
/// first stop where something is yours. Stops at once when your war room
/// holds the clock, and after `MOST_DAYS` with nothing.
pub fn run(w: &mut World, each_stop: &mut dyn FnMut(&mut World)) -> Stop {
    let mut run = Run::new(w);
    loop {
        if let Some(stop) = run.step(w, each_stop) {
            return stop;
        }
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
/// moment, the morning of a day of yours, the morning after your game, the
/// week's plan, a decision of yours coming due or an NIL answer on its way,
/// whichever comes first within `MOST_DAYS`.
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
    for d in [w.today, w.today.add(1)] {
        if let Some(l) = last_night(w, d) {
            take(&mut best, work_stop(w, d), l);
        }
    }
    if let Some(p) = plan_week(w) {
        for d in [p.ready, p.last] {
            if d >= w.today
                && let Some(l) = plan_line(&p, d)
            {
                take(&mut best, work_stop(w, d), l);
            }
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

    /// Your college team in its season, on a Wednesday with a game ahead and
    /// your coordinators' plan for it not drafted yet: the world, the game
    /// and who it is against.
    fn game_week() -> (World, Date, usize) {
        let mut w = crate::tests::legacy::seat("college");
        w.college = Some(crate::world::college::new_season(&w));
        w.today = w.dates.cfb_weeks[1].add(-3);
        let n = plans::next_game(&w).expect("a game ahead");
        w.today = plans::plan_day(n.level, n.date);
        (w, n.date, n.opp)
    }

    /// The coordinators' plan, as plan day's night leaves it.
    fn draft(w: &mut World, game: Date, opp: usize) {
        w.plans.draft = Some(plans::Draft {
            game,
            opp,
            drafted: w.today,
            by: [None; 2],
            off: Vec::new(),
            def: Vec::new(),
            status: [[0; 6]; 2],
            edits: [[0; 6]; 2],
            notes: Default::default(),
            round: 0,
            cut: Vec::new(),
        });
    }

    /// Stands the clock at a section of the day.
    fn stand(w: &mut World, d: Date, section: usize) {
        w.today = d;
        w.played = w.seat_zone().stops(d)[section] + 1;
    }

    /// The week's plan stops you at 8 AM the morning it is in and the day
    /// before the game while parts wait, and game day's first stop says what
    /// goes in as your staff drew it. Checked, locked or left to your staff,
    /// it stops nothing.
    #[test]
    fn the_weeks_plan_stops_you_until_it_is_checked() {
        let (mut w, game, opp) = game_week();
        let ready = w.today.add(1);
        assert!(next(&w).is_some_and(|n| n.at <= work_stop(&w, ready)), "named before it is drafted: {:?}", next(&w));
        draft(&mut w, game, opp);
        let at = |w: &mut World, d: Date, section: usize| {
            stand(w, d, section);
            plan_here(w)
        };
        let line = at(&mut w, ready, 1).expect("the plan is in");
        assert!(line.starts_with("The plan for ") && line.ends_with(" is in: 12 parts to check."), "{line}");
        let start = Start::new(&w);
        assert!(here(&w, &start, w.now().add_minutes(-180)).contains(&line));
        assert_eq!(at(&mut w, ready, 0), None, "not before 8 AM");
        assert_eq!(at(&mut w, ready, 2), None, "once a day");
        assert_eq!(at(&mut w, ready.add(1), 1), None, "and once a week");
        // Half of it checked: the day before the game says what is left.
        w.plans.draft.as_mut().unwrap().status[0] = [1; 6];
        let eve = at(&mut w, game.add(-1), 1).expect("parts still wait");
        assert!(eve.ends_with(" is tomorrow: 6 parts of the plan still to check."), "{eve}");
        let dawn = at(&mut w, game, 0).expect("game day says what goes in");
        assert_eq!(dawn, "6 parts of the plan unchecked: they go in as your staff drew them.");
        assert_eq!(plan_waiting(&w), 6);
        // Left to your staff for the week, for the season, or locked.
        let kept = w.plans.levers.clone();
        w.plans.levers.hand(plans::PLAN_LEVER, game, true, w.today);
        assert_eq!((at(&mut w, game.add(-1), 1), plan_waiting(&w)), (None, 0), "handed over");
        w.plans.levers = kept.clone();
        w.plans.levers.season.push((plans::PLAN_LEVER, w.season_now()));
        assert_eq!(at(&mut w, game.add(-1), 1), None, "off for the season");
        w.plans.levers = kept;
        assert!(at(&mut w, game.add(-1), 1).is_some(), "back again");
        w.plans.week.game = Some(game);
        w.plans.week.locked = true;
        assert_eq!(at(&mut w, game.add(-1), 1), None, "locked");
        w.plans.week.locked = false;
        w.plans.draft.as_mut().unwrap().status = [[1; 6]; 2];
        assert_eq!(at(&mut w, game.add(-1), 1), None, "every part checked");
    }

    /// 8 AM the morning after your game is a stop of its own, named before
    /// you press.
    #[test]
    fn the_morning_after_your_game_stops_you() {
        let mut w = crate::tests::legacy::seat("college");
        let p = w.seat.and_then(|s| s.program).unwrap();
        let other = (0..w.programs.len()).find(|&q| q != p).unwrap();
        let game = w.today;
        w.seat_games.push(crate::world::seat::SeatGame {
            date: game,
            level: Level::College,
            teams: [p, other],
            names: [w.program_name(p).to_string(), w.program_name(other).to_string()],
            stats: crate::game::stats::GameStats { score: [24, 17], ..Default::default() },
            replay: Vec::new(),
            marks: Vec::new(),
            gone: Vec::new(),
            spread: None,
            neutral: false,
            talks: Default::default(),
            whistle: Some(w.now()),
            mine: Some(0),
            hurt: Vec::new(),
            rested: Vec::new(),
        });
        let at = work_stop(&w, game.add(1));
        stand(&mut w, game, 5);
        assert!(!morning_after(&w));
        assert!(next(&w).is_some_and(|n| n.at <= at), "{:?}", next(&w));
        stand(&mut w, game.add(1), 1);
        assert!(morning_after(&w) && w.now() == at);
        let why = here(&w, &Start::new(&w), at.add_minutes(-180));
        assert!(why.iter().any(|x| x.starts_with("The morning after: ")), "{why:?}");
        stand(&mut w, game.add(1), 2);
        assert!(!morning_after(&w), "one stop");
        stand(&mut w, game.add(2), 1);
        assert!(!morning_after(&w), "one morning");
    }

    /// A watched press plays the same stops as one call, and you can end it
    /// at the stop it has reached; a clock something else moved ends it.
    #[test]
    fn a_long_press_can_be_watched_and_stopped() {
        let (mut a, mut b) = (seated(), seated());
        let one = run(&mut a, &mut |_| {});
        let mut watched = Run::new(&b);
        let mut steps = 1;
        let stop = loop {
            assert!(watched.holds(&b));
            if let Some(s) = watched.step(&mut b, &mut |_| {}) {
                break s;
            }
            assert_eq!(watched.passed, steps);
            steps += 1;
        };
        assert_eq!((stop.why, stop.passed, b.now()), (one.why, one.passed, a.now()));

        // With nothing of yours anywhere it can always be ended.
        let mut w = small();
        let mut going = Run::new(&w);
        assert!(going.step(&mut w, &mut |_| {}).is_none() && going.step(&mut w, &mut |_| {}).is_none());
        let here = w.now();
        let stop = going.clone().stop();
        assert_eq!((stop.why, stop.passed), (vec![STOPPED.to_string()], 1), "you stand at the second");
        assert_eq!(w.now(), here, "ending it moves nothing");
        w.continue_until_needed();
        assert!(!going.holds(&w));
    }
}
