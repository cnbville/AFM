//! Your days at the colleges as an NFL head coach (`docs/design/nfl-ground.md`,
//! lane NF3). You pick a school, not a player: a day there covers everyone at
//! it who can be drafted and is on somebody's list. The day has six hours and
//! a row of stops (the film room, practice, the position coach, a position
//! meeting, the trainer, the strength coach, the academic adviser, the pro
//! liaison), each with what it costs, and you never get to all of them.
//!
//! A stop shows what the same look shows anywhere else in the game: the film
//! room files your film look, practice your practice look, and the people
//! answer the way a source you phone does (`own::SourceAsk`). Nothing here
//! reads him any sharper than those looks do, and nothing reads his overall,
//! his ceiling or a true rating.
//!
//! Your club's standing at a school (Stranger, Known, Trusted, Home) is read
//! from what is true today and never stored: how long your area scout has
//! called there against how long its staff has been in place, coaches there
//! who know you or your coordinators, how open its head coach keeps the
//! building, and the days you spent there yourself. It opens doors and makes
//! a coach speak straight; it never narrows a read.
//!
//! The sizes are Claude's, proposed, not confirmed.

use crate::same::Same;
use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::file::{self, Shade};
use super::film::words;
use super::own::{self, SOURCE_TOPICS, SourceAsk, Trip, TripKind};
use super::readers::{self, COACH, Staff};
use super::{Kind, lines, public};
use crate::attributes::Attr;
use crate::calendar::{Date, Event, Kind as CalKind, Level as CalLevel, Loudness, Weekday, date_text};
use crate::text::{list, lower_first, upper_first};
use crate::world::coach::Group;
use crate::world::data::Division;
use crate::world::folk::{network, noun, talks, you as life};
use crate::world::grade;
use crate::world::ground::standing::Level;
use crate::world::pro::scout_year;
use crate::world::pro::scouts::{self, GM, LookKind};
use crate::world::season::{key_normal, key_uniform};
use crate::world::{Stage, World};

/// A day on a campus, in minutes.
pub const DAY: u16 = 360;
/// How many men's tape the film room's three hours cover: twenty minutes a
/// man, the ones you care about first.
pub const FILM_MEN: usize = 9;
/// The chance the press or an agent reports you were there to see a man:
/// a practice trip's (`own::take_trips`).
const SEEN: f64 = 0.15;
/// The most men one day puts in the papers.
const SEEN_MOST: usize = 3;
/// Two seasons of your days and leads are kept: this class's and the last.
const KEPT: i32 = 730;
/// A gap this long between two of your games is the bye.
const BYE: i32 = 12;

/// Your days at the colleges, the men who jumped out at you there and what
/// the days did for your name.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Schools {
    #[serde(default)]
    pub days: Vec<Day>,
    #[serde(default)]
    pub leads: Vec<Lead>,
    #[serde(default)]
    earned: Vec<Earned>,
}

/// A place you can spend part of the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Stop {
    Film,
    Practice,
    /// The coach of a position group.
    Coach(Group),
    /// A position group's meeting.
    Meeting(Group),
    Trainer,
    Strength,
    Academic,
    Liaison,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum State {
    #[default]
    Planned,
    /// You are there: a stop is made and you haven't left.
    There,
    Over,
    /// Called off, `Day::why` says why.
    Off,
}

/// A day at a school: planned, under way or behind you.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Day {
    pub school: u16,
    pub date: Date,
    /// The stops you planned, in order.
    #[serde(default)]
    pub plan: Vec<Stop>,
    #[serde(default)]
    pub made: Vec<Made>,
    #[serde(default)]
    pub state: State,
    #[serde(default)]
    pub why: String,
    /// The men you watched or asked about there.
    #[serde(default)]
    pub about: Vec<u32>,
    /// The ones the press or an agent saw you there for, once the day is
    /// settled.
    #[serde(default)]
    pub seen: Vec<u32>,
    #[serde(default)]
    pub settled: bool,
}

/// A stop you made and what you came away with.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Made {
    pub stop: Stop,
    #[serde(default)]
    pub notes: Vec<Note>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Note {
    /// The man it is about; none for the school itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub text: String,
    /// A coach who trusts you warning you off him.
    #[serde(default)]
    pub warn: bool,
}

/// A man you didn't come for who jumped out at you, or whom a coach who
/// trusts you brought up himself.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Lead {
    pub id: u32,
    pub school: u16,
    pub date: Date,
    /// The coach who named him; empty when it was your own eye.
    #[serde(default)]
    pub by: String,
    /// The group whose coach it was.
    #[serde(default)]
    pub group: Option<Group>,
    pub reason: String,
    #[serde(default)]
    pub done: Option<Act>,
}

/// What you did about a lead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Act {
    /// You opened a file on him.
    File,
    /// He went into one of your pools.
    Pool,
    LetGo,
}

/// What your days at a school did for your name with the head coach who was
/// there.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Earned {
    school: u16,
    coach: Option<usize>,
    points: f32,
}

// --- The stops ----------------------------------------------------------------------------

impl Stop {
    /// What it costs of the day.
    pub fn minutes(self) -> u16 {
        match self {
            Stop::Film => 180,
            Stop::Practice => 150,
            Stop::Coach(_) | Stop::Meeting(_) => 60,
            Stop::Trainer | Stop::Strength | Stop::Academic | Stop::Liaison => 30,
        }
    }

    pub fn key(self) -> String {
        match self {
            Stop::Film => "film".into(),
            Stop::Practice => "practice".into(),
            Stop::Coach(g) => format!("coach_{}", g as usize),
            Stop::Meeting(g) => format!("meeting_{}", g as usize),
            Stop::Trainer => "trainer".into(),
            Stop::Strength => "strength".into(),
            Stop::Academic => "academic".into(),
            Stop::Liaison => "liaison".into(),
        }
    }

    pub fn from_key(k: &str) -> Option<Stop> {
        let group = |s: &str| s.parse::<usize>().ok().and_then(|g| Group::ALL.get(g).copied());
        match k {
            "film" => Some(Stop::Film),
            "practice" => Some(Stop::Practice),
            "trainer" => Some(Stop::Trainer),
            "strength" => Some(Stop::Strength),
            "academic" => Some(Stop::Academic),
            "liaison" => Some(Stop::Liaison),
            _ => match k.split_once('_')? {
                ("coach", g) => group(g).map(Stop::Coach),
                ("meeting", g) => group(g).map(Stop::Meeting),
                _ => None,
            },
        }
    }

    pub fn name(self) -> String {
        match self {
            Stop::Film => "Film room".into(),
            Stop::Practice => "Practice".into(),
            Stop::Coach(g) => upper_first(g.coach_title()),
            Stop::Meeting(g) => format!("{} meeting", upper_first(g.name())),
            Stop::Trainer => "Head trainer".into(),
            Stop::Strength => "Strength coach".into(),
            Stop::Academic => "Academic adviser".into(),
            Stop::Liaison => "Pro liaison".into(),
        }
    }

    /// What it tells you.
    pub fn tells(self) -> &'static str {
        match self {
            Stop::Film => "Their tape on the men you came for, twenty minutes a man.",
            Stop::Practice => "Every man you came for, live, and anyone else who jumps out at you.",
            Stop::Coach(_) => "How his men work, take coaching and carry themselves.",
            Stop::Meeting(_) => "How the room takes coaching.",
            Stop::Trainer => "Who has been hurt here, and what it cost him.",
            Stop::Strength => "Who works, who competes and who loves it.",
            Stop::Academic => "Grades, and who handles himself around the building.",
            Stop::Liaison => "What they are listed at, who has declared and who else has signed in.",
        }
    }

    /// Whether he is one of the men this stop is about.
    fn of(self, w: &World, i: usize) -> bool {
        match self {
            Stop::Coach(g) | Stop::Meeting(g) => Group::of(w.people[i].player.position) == g,
            _ => true,
        }
    }
}

/// The seat this is for: an NFL head coach who runs his club's scouting.
pub fn club(w: &World) -> Result<usize, String> {
    readers::seat_front_office(w)
        .filter(|&t| t < w.clubs.len())
        .ok_or_else(|| "Only an NFL head coach spends a day at a college.".into())
}

// --- Standing -----------------------------------------------------------------------------

/// A club's standing at a school and what it rests on, the most first.
#[derive(Clone, Debug)]
pub struct Standing {
    /// 0 to 100 (`Level::of`).
    pub points: f32,
    pub level: Level,
    pub why: Vec<String>,
}

/// How open a school's head coach keeps his building to the NFL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    Closed,
    Open,
    /// Come any time, the film room too.
    Wide,
}

/// The habit is the head coach's own, so it leaves with him.
pub fn door(w: &World, school: usize) -> Door {
    let Some(hc) = w.programs[school].head_coach else { return Door::Open };
    match key_uniform(0xD00A_0F1E, w.coaches[hc].id as u64) {
        u if u < 0.15 => Door::Closed,
        u if u >= 0.75 => Door::Wide,
        _ => Door::Open,
    }
}

/// A club's standing at a school today, on the same rules for all 32.
pub fn standing(w: &World, t: usize, school: usize) -> Standing {
    let pr = &w.programs[school];
    let mut parts: Vec<(f32, String)> = Vec::new();
    let staff_years = pr.head_coach.and_then(|c| w.coaches[c].job).map_or(0, |j| (w.year - j.first_season()).max(0));

    // Your area scout's years there. The trainer and the liaison outlast a
    // head coach, so a third of it does.
    let men = &w.clubs[t].scouts;
    if let Some(s) = scouts::area_scout(men, scouts::region_of(pr.state)).and_then(|k| men.get(k as usize)) {
        let falls = (w.year - s.since).max(0);
        let kept = ((staff_years + 1) as f32 / (falls + 1) as f32).clamp(0.35, 1.0);
        let small = match pr.division {
            Division::FBS => 1.0,
            Division::FCS => 0.8,
            _ => 0.6,
        };
        let points = 60.0 * s.contacts * kept * small;
        let called = match falls {
            0 => format!("{} is new to these schools.", s.name),
            n => format!("{} has worked these schools for {n} {}.", s.name, noun(n, "fall")),
        };
        parts.push((
            points,
            match (falls, staff_years) {
                (0, _) => called,
                (n, y) if y < n => {
                    format!("{called} The staff is newer than that, and part of it left with the old one.")
                }
                _ => format!("{called} The staff has been here as long, so what he built still stands."),
            },
        ));
    } else {
        parts.push((0.0, "None of your scouts works these schools.".into()));
    }

    // One coach there who knows one of yours.
    if let Some((points, c, m)) = tie(w, t, school) {
        let whose = if readers::you(w) == Some(m) { "you".to_string() } else { w.coaches[m].name.clone() };
        parts.push((points, format!("{} knows {whose}.", w.coaches[c].name)));
    }

    match door(w, school) {
        Door::Closed => parts.push((-10.0, "Their head coach keeps practice closed to most clubs.".into())),
        Door::Wide => parts.push((10.0, "Their head coach opens practice and the film room to the NFL.".into())),
        Door::Open => {}
    }

    if Some(t) == readers::seat_front_office(w)
        && let Some(e) = w.scouting.schools.earned.iter().find(|e| e.school as usize == school)
    {
        let same = e.coach == pr.head_coach;
        let points = if same { e.points } else { 0.35 * e.points };
        let text =
            if same { "You have been here yourself." } else { "You have been here yourself, under the old staff." };
        parts.push((points, text.into()));
    }

    let points = (10.0 + parts.iter().map(|p| p.0).sum::<f32>()).clamp(0.0, 100.0);
    parts.sort_by(|a, b| b.0.same_cmp(&a.0));
    Standing { points, level: Level::of(points), why: parts.into_iter().map(|p| p.1).collect() }
}

/// The best tie between a club's coaches and a school's: its points, the
/// coach there and the man of yours he knows.
fn tie(w: &World, t: usize, school: usize) -> Option<(f32, usize, usize)> {
    let pr = &w.programs[school];
    let tm = w.nfl.get(t)?;
    let theirs = pr
        .head_coach
        .map(|c| (c, 1.0))
        .into_iter()
        .chain([pr.oc, pr.dc].into_iter().flatten().map(|c| (c, 0.6)))
        .chain(pr.position_coaches.iter().flatten().map(|&c| (c, 0.4)));
    let you = readers::you(w);
    let mut best: Option<(f32, usize, usize)> = None;
    for (c, part) in theirs {
        for m in [tm.head_coach, tm.oc, tm.dc].into_iter().flatten() {
            let tree = w.coaches[c].mentor == Some(m) || w.coaches[m].mentor == Some(c);
            let worked = if tree {
                0.9
            } else if crate::world::folk::coach_look::worked_with(w, c, m) {
                0.6
            } else {
                0.0
            };
            let warm = if you == Some(m) { network::warmth(w, c) } else { 0.0 };
            let points = 30.0 * part * f32::max(worked, warm);
            if points > best.map_or(1.5, |b| b.0) {
                best = Some((points, c, m));
            }
        }
    }
    best
}

/// A day of yours there, by what you did with it: 8 for turning up and 3 for
/// each person you sat with, 15 at most.
fn earn(w: &mut World, school: u16, people: usize) {
    let coach = w.programs[school as usize].head_coach;
    let points = (8.0 + 3.0 * people as f32).min(15.0);
    let all = &mut w.scouting.schools.earned;
    match all.iter_mut().find(|e| e.school == school) {
        Some(e) => {
            if e.coach != coach {
                e.points *= 0.35;
                e.coach = coach;
            }
            e.points = (e.points + points).min(45.0);
        }
        None => all.push(Earned { school, coach, points }),
    }
}

// --- Who is there -------------------------------------------------------------------------

/// Everyone your club has a reason to look at: its files and lists, your
/// pools, your board and your own list of players.
fn wanted(w: &World, t: usize) -> HashSet<u32> {
    let mut v: HashSet<u32> = w.clubs[t].files.iter().filter(|f| !f.1.is_empty()).map(|f| *f.0).collect();
    v.extend(scout_year::list_of(w, t));
    v.extend(cared(w));
    v
}

/// The men you put on a list yourself.
fn cared(w: &World) -> HashSet<u32> {
    let sc = &w.scouting;
    let mut v: HashSet<u32> = sc.pools.list.iter().flat_map(|p| p.men.iter().map(|m| m.id)).collect();
    v.extend(sc.board.moved.iter().map(|m| m.0));
    if let Some(c) = &w.career {
        v.extend(c.desk.listed.iter().map(|l| l.id));
    }
    v
}

/// The men at every school you would come for (people's places), each
/// school's in the order you care about them: your own lists, then the
/// public's rank, then the rest. The coming draft's class only.
pub fn targets(w: &World, t: usize) -> BTreeMap<usize, Vec<usize>> {
    class(w, &wanted(w, t), true)
}

/// The class by school: the men on the lists (`on`), or everyone else in it.
fn class(w: &World, lists: &HashSet<u32>, on: bool) -> BTreeMap<usize, Vec<usize>> {
    let mut out: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    if !scout_year::open(w) {
        return out;
    }
    let window = public::Window::of(w);
    let ranks = super::board::published_ranks(w);
    let cared = cared(w);
    for (i, p) in w.people.iter().enumerate() {
        if matches!(p.stage, Stage::College | Stage::Declared)
            && lists.contains(&p.player.id) == on
            && window.holds(w, i)
            && let Some(c) = p.college
        {
            out.entry(c).or_default().push(i);
        }
    }
    for v in out.values_mut() {
        v.sort_by_key(|&i| {
            let id = w.people[i].player.id;
            (!cared.contains(&id), ranks.get(&id).copied().unwrap_or(usize::MAX), id)
        });
    }
    out
}

fn men_at(w: &World, t: usize, school: usize) -> Vec<usize> {
    targets(w, t).remove(&school).unwrap_or_default()
}

/// Whether he practices that day: not hurt and not done with college ball.
fn practices(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    p.stage == Stage::College && !p.cal.opted_out && !crate::world::storylines::detect::games::hurt(w, p.player.id)
}

// --- When you can go ----------------------------------------------------------------------

fn fall(d: Date) -> bool {
    matches!(d.month(), 8..=12)
}

/// Whether a day is in the bye: after one game of yours and a week clear of
/// the next.
pub(crate) fn in_bye(games: &[Date], d: Date) -> bool {
    let before = games.iter().filter(|g| **g < d).max();
    let after = games.iter().filter(|g| **g >= d).min();
    matches!((before, after), (Some(b), Some(a)) if b.days_to(*a) >= BYE && d.days_to(*a) >= 7)
}

/// Whether your own year lets you go on that day, or why not.
pub fn free_on(w: &World, d: Date) -> Result<(), String> {
    let t = club(w)?;
    if d < w.today {
        return Err("That day has gone.".into());
    }
    if matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
        return Err("Go on a weekday: on weekends nobody is in the building.".into());
    }
    if life::out_on(w, d).is_some() {
        return Err("You're off your feet on your doctor's orders that day.".into());
    }
    if crate::world::infractions::sitting::barred(w, d) {
        return Err("You're suspended that day.".into());
    }
    if d.month() == 7 {
        return Err("Nobody is on campus in July.".into());
    }
    let dates = if d.year() == w.dates.season { w.dates.clone() } else { crate::calendar::YearDates::new(d.year()) };
    if fall(d) {
        let games: Vec<Date> = w.nfl_fixtures(Some(t)).iter().filter_map(|g| g.when).collect();
        if !in_bye(&games, d) {
            return Err("In season a head coach leaves his team only in the bye week.".into());
        }
        let had = |x: &&Day| x.state != State::Off && x.state != State::Planned && fall(x.date);
        if w.scouting.schools.days.iter().filter(had).any(|x| x.date.year() == d.year() && x.date != d) {
            return Err("You have had your day on a campus this fall.".into());
        }
        return Ok(());
    }
    if crate::world::plans::upcoming(w).iter().any(|g| g.date.add(-7) <= d && d <= g.date) {
        return Err("Your team is still playing.".into());
    }
    if d >= dates.combine_start && d <= dates.combine_end {
        return Err("Everyone is at the combine that week.".into());
    }
    if dates.draft.iter().any(|x| x.date == d) {
        return Err("That is the draft.".into());
    }
    Ok(())
}

/// Whether the school practices that day: a midweek day of a season it is
/// still playing.
fn practice_on(w: &World, school: usize, d: Date) -> bool {
    matches!(d.weekday(), Weekday::Tue | Weekday::Wed | Weekday::Thu) && in_season(w, school, d)
}

fn in_season(w: &World, school: usize, d: Date) -> bool {
    d >= w.dates.fall_camp
        && fall(d)
        && w.college_fixtures(Some(school)).iter().any(|g| g.date >= d && d.days_to(g.date) <= 14)
}

/// Whether a stop is open to you there on a day, or why not.
pub fn opens(w: &World, school: usize, stop: Stop, d: Date, at: Level) -> Result<(), String> {
    let pr = &w.programs[school];
    match stop {
        Stop::Practice if !practice_on(w, school, d) => Err(match in_season(w, school, d) {
            true => "They practice for scouts on Tuesday, Wednesday and Thursday.",
            false => "The team isn't practicing.",
        }
        .into()),
        Stop::Practice if door(w, school) == Door::Closed && at < Level::Trusted => {
            Err("Practice is closed: they open it for a club they trust.".into())
        }
        Stop::Meeting(_) if !in_season(w, school, d) => Err("The position rooms don't meet now.".into()),
        Stop::Meeting(_) if at < Level::Known => Err("They don't let a stranger sit in on a meeting.".into()),
        Stop::Trainer if at < Level::Known => Err("The trainer doesn't talk to a stranger.".into()),
        Stop::Coach(g) if pr.position_coaches[g as usize].is_none() => Err("They have no coach there now.".into()),
        _ => Ok(()),
    }
}

/// Every stop at a school on a day for the men you came for, in the order
/// the day runs.
pub fn stops(w: &World, t: usize, school: usize) -> Vec<Stop> {
    let groups: BTreeSet<usize> =
        men_at(w, t, school).iter().map(|&i| Group::of(w.people[i].player.position) as usize).collect();
    let of = |f: fn(Group) -> Stop| groups.iter().map(move |&g| f(Group::ALL[g]));
    let mut v = vec![Stop::Film, Stop::Liaison, Stop::Trainer, Stop::Strength, Stop::Academic];
    v.extend(of(Stop::Coach));
    v.extend(of(Stop::Meeting));
    v.push(Stop::Practice);
    v
}

// --- Planning a day -----------------------------------------------------------------------

/// Books a day at a school, or changes the one you had: one a date, and one
/// a fall. With no stops named you get the film room and what fits after it.
pub fn plan(w: &mut World, school: usize, d: Date, picked: &[Stop]) -> Result<(), String> {
    let t = club(w)?;
    crate::world::folk::Team::to_run(w, "A day at a school")?;
    if w.programs.get(school).is_none_or(|p| !p.plays(w.year)) {
        return Err("No such school.".into());
    }
    free_on(w, d)?;
    if men_at(w, t, school).is_empty() {
        return Err("Nobody there is on your lists for the coming draft.".into());
    }
    let at = standing(w, t, school).level;
    let plan = if picked.is_empty() { usual(w, t, school, d, at) } else { picked.to_vec() };
    let mut had = HashSet::new();
    if plan.iter().any(|s| !had.insert(*s)) {
        return Err("You go to each stop once.".into());
    }
    for &s in &plan {
        opens(w, school, s, d, at).map_err(|e| format!("{}: {}", s.name(), lower_first(&e)))?;
    }
    if plan.iter().map(|s| s.minutes()).sum::<u16>() > DAY {
        return Err("That is more than a day: you have six hours there.".into());
    }
    let days = &mut w.scouting.schools.days;
    if days.iter().any(|x| x.date == d && !matches!(x.state, State::Planned | State::Off)) {
        return Err("You're on a campus that day already.".into());
    }
    let instead = |x: &Day| x.date == d || fall(d) && fall(x.date) && x.date.year() == d.year();
    days.retain(|x| x.state != State::Planned || !instead(x));
    days.push(Day {
        school: school as u16,
        date: d,
        plan,
        made: Vec::new(),
        state: State::Planned,
        why: String::new(),
        about: Vec::new(),
        seen: Vec::new(),
        settled: false,
    });
    days.sort_by_key(|x| x.date);
    Ok(())
}

/// The day you get when you name no stops.
fn usual(w: &World, t: usize, school: usize, d: Date, at: Level) -> Vec<Stop> {
    let mut left = DAY;
    let mut v = Vec::new();
    let groups = stops(w, t, school).into_iter().filter(|s| matches!(s, Stop::Coach(_)));
    for s in [Stop::Film, Stop::Practice, Stop::Trainer, Stop::Strength].into_iter().chain(groups) {
        if s.minutes() <= left && opens(w, school, s, d, at).is_ok() {
            left -= s.minutes();
            v.push(s);
        }
    }
    v
}

/// Gives up a day you haven't started.
pub fn cancel(w: &mut World, d: Date) -> Result<(), String> {
    club(w)?;
    let days = &mut w.scouting.schools.days;
    let had = days.len();
    days.retain(|x| x.date != d || x.state != State::Planned);
    if days.len() == had { Err("You have no day planned then.".into()) } else { Ok(()) }
}

// --- The day itself -----------------------------------------------------------------------

/// Today's day at a school, planned or under way.
pub fn today(w: &World) -> Option<&Day> {
    open_day(w, w.today).map(|k| &w.scouting.schools.days[k])
}

fn open_day(w: &World, d: Date) -> Option<usize> {
    w.scouting.schools.days.iter().position(|x| x.date == d && matches!(x.state, State::Planned | State::There))
}

/// Minutes left of a day there.
pub fn left(day: &Day) -> u16 {
    DAY.saturating_sub(day.made.iter().map(|m| m.stop.minutes()).sum())
}

/// You make a stop today: any one that is open, planned or not.
pub fn stop(w: &mut World, s: Stop) -> Result<Made, String> {
    club(w)?;
    let k = open_day(w, w.today).ok_or("You're not at a school today.")?;
    make(w, k, s)
}

fn make(w: &mut World, k: usize, s: Stop) -> Result<Made, String> {
    let t = club(w)?;
    let day = &w.scouting.schools.days[k];
    let (school, d) = (day.school as usize, day.date);
    if day.made.iter().any(|m| m.stop == s) {
        return Err("You have been there today.".into());
    }
    if s.minutes() > left(day) {
        return Err("There isn't that much of the day left.".into());
    }
    let at = standing(w, t, school).level;
    opens(w, school, s, d, at)?;
    let men: Vec<usize> = men_at(w, t, school).into_iter().filter(|&i| s.of(w, i)).collect();
    if men.is_empty() {
        return Err("None of the men you came for are his.".into());
    }
    if !talks::spend(w, s.minutes() as f32 / 60.0) {
        return Err("Your week's hours are gone.".into());
    }
    let (notes, about) = show(w, t, school, s, d, at, &men);
    let made = Made { stop: s, notes };
    let day = &mut w.scouting.schools.days[k];
    day.state = State::There;
    day.made.push(made.clone());
    for id in about {
        if !day.about.contains(&id) {
            day.about.push(id);
        }
    }
    Ok(made)
}

/// What a stop shows, and the men you were seen to come for.
fn show(w: &mut World, t: usize, school: usize, s: Stop, d: Date, at: Level, men: &[usize]) -> (Vec<Note>, Vec<u32>) {
    let id_of = |w: &World, i: usize| w.people[i].player.id;
    // Scouts may ask about a senior, a declared man and the underclassmen
    // his school named; the rest are on tape only.
    let may: Vec<usize> = men.iter().copied().filter(|&i| public::may_speak(w, i)).collect();
    let mut notes = Vec::new();
    match s {
        Stop::Film => {
            for &i in men.iter().take(FILM_MEN) {
                notes.push(look(w, t, i, Kind::CollegeFilm, d));
            }
            if men.len() > FILM_MEN {
                let n = men.len() - FILM_MEN;
                notes.push(about_school(format!("You ran out of time for {n} more {}.", noun(n, "man"))));
            }
            return (notes, Vec::new());
        }
        Stop::Practice => {
            for &i in &may {
                if practices(w, i) {
                    notes.push(look(w, t, i, Kind::Practice, d));
                } else {
                    notes.push(Note { id: Some(id_of(w, i)), text: "Not practicing today.".into(), warn: false });
                }
            }
            if let Some(l) = caught(w, t, school, d) {
                w.scouting.schools.leads.push(l);
            }
            let about = may.iter().filter(|&&i| practices(w, i)).map(|&i| id_of(w, i)).collect();
            return (notes, about);
        }
        Stop::Liaison => {
            for &i in men {
                notes.push(Note { id: Some(id_of(w, i)), text: listed(w, i, may.contains(&i)), warn: false });
            }
            return (notes, Vec::new());
        }
        Stop::Trainer => {
            for &i in &may {
                let had = file::on_record(&w.people[i]);
                let text = if had.is_empty() { "Nothing on record here.".into() } else { had.join(" ") };
                notes.push(Note { id: Some(id_of(w, i)), text, warn: false });
            }
        }
        Stop::Coach(_) | Stop::Meeting(_) | Stop::Strength | Stop::Academic => {
            let who = teller(w, school, s, at);
            for &i in &may {
                notes.push(ask(w, i, &who, d));
            }
            if let Stop::Coach(g) = s
                && at >= Level::Trusted
                && let Some(l) = named(w, t, school, g, d)
            {
                w.scouting.schools.leads.push(l);
            }
        }
    }
    let about = may.iter().map(|&i| id_of(w, i)).collect();
    (notes, about)
}

fn about_school(text: String) -> Note {
    Note { id: None, text, warn: false }
}

/// Your look at a man there, filed as the same look is filed anywhere: once
/// in your own file, with its copy in the club's.
fn look(w: &mut World, t: usize, i: usize, kind: Kind, d: Date) -> Note {
    let id = w.people[i].player.id;
    file_look(w, t, id, kind, d);
    Note { id: Some(id), text: saw(w, t, i, kind, d), warn: false }
}

fn file_look(w: &mut World, t: usize, id: u32, kind: Kind, d: Date) {
    let Some(you) = readers::you(w) else { return };
    if super::dept::add(w, id, COACH + you as u32, kind, d) {
        let copy = if kind == Kind::Practice { LookKind::Coach } else { LookKind::Film };
        super::dept::club_copy(w, t, id, copy, d);
    }
}

/// What that one look showed you, in a line: his best and his worst skill of
/// the ones his job asks for, as your eye read them.
fn saw(w: &World, t: usize, i: usize, kind: Kind, d: Date) -> String {
    let p = &w.people[i];
    let Some(you) = readers::you(w) else { return String::new() };
    let group = Group::of(p.player.position) as usize;
    let Some(rd) = readers::reader(w, Staff::Club(t), COACH + you as u32, group) else { return String::new() };
    let one = [file::Evidence { reader: 0, kind, date: d }];
    let read = file::read_in(w, i, &[rd], &one, None, &readers::norms(w, Staff::Club(t), i), 10.0, None);
    let over = |k: usize, c: f64| super::usual::stands(w, p, Attr::ALL[k], c) * words::BAND;
    let asked: BTreeSet<usize> =
        words::asks(p.player.position).iter().flat_map(|a| a.attrs.iter().map(|x| x.index())).collect();
    let seen: Vec<(f64, usize)> =
        asked.into_iter().filter_map(|k| read.per_reader[0][k].map(|(c, _)| (over(k, c), k))).collect();
    let best = seen.iter().copied().max_by(|a, b| a.0.same_cmp(&b.0).then(b.1.cmp(&a.1)));
    let worst = seen.iter().copied().min_by(|a, b| a.0.same_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut v = Vec::new();
    if let Some((_, k)) = best.filter(|x| x.0 > 2.0) {
        v.push(lines::attr_phrase(Attr::ALL[k], true).to_string());
    }
    if let Some((_, k)) = worst.filter(|x| x.0 < -2.0) {
        v.push(lines::attr_phrase(Attr::ALL[k], false).to_string());
    }
    if v.is_empty() { "Solid, and nothing that jumps out.".into() } else { upper_first(&v.join("; ")) + "." }
}

/// What the school lists him at and where he stands with the draft.
fn listed(w: &World, i: usize, may: bool) -> String {
    let p = &w.people[i];
    let (ht, wt) = file::listed(&p.player);
    let stands = if p.stage == Stage::Declared {
        "He is in the draft."
    } else if public::senior(p, public::draft_year(w)) {
        "A senior: he is in the draft when his season ends."
    } else if may {
        "An underclassman they gave you leave to ask about. He hasn't declared."
    } else {
        "An underclassman who hasn't declared: his tape is all they can show you."
    };
    format!("Listed at {}, {:.0}. {stands}", crate::body::height_text(ht), wt)
}

// --- The people there ---------------------------------------------------------------------

/// Someone at the school who tells you about its men, on the rules of a
/// source you phone (`own::source_answer`).
struct Teller {
    /// His code among the sources: 4 is the position coach you can also
    /// phone, 7 to 9 are only met on a campus.
    code: u8,
    topics: &'static [u8],
    kind: Kind,
    shade: Shade,
    eye: f64,
    warmth: f64,
    /// Who he is, for the key of his draws.
    who: u64,
}

pub const STRENGTH_SOURCE: u8 = 7;
pub const ACADEMIC_SOURCE: u8 = 8;
pub const MEETING_SOURCE: u8 = 9;

fn teller(w: &World, school: usize, s: Stop, at: Level) -> Teller {
    let pr = &w.programs[school];
    let rated = |r: u8| if r == 0 { 10.0 } else { r as f64 };
    let other = |code: u8, topics: &'static [u8], kind: Kind, eye: f64| Teller {
        code,
        topics,
        kind,
        shade: Shade::True,
        eye,
        warmth: 0.0,
        who: school as u64 ^ 0x5C00_0000,
    };
    match s {
        Stop::Coach(g) => {
            let c = pr.position_coaches[g as usize].or(pr.head_coach).unwrap_or(0);
            Teller {
                code: 4,
                topics: &[0, 1, 2],
                kind: Kind::School,
                // He talks his own man up to everyone; to a club he trusts
                // he says it straight.
                shade: if at >= Level::Trusted { Shade::True } else { Shade::Warm },
                eye: w.coaches[c].measured().evaluation,
                warmth: network::warmth(w, c) as f64,
                who: c as u64,
            }
        }
        Stop::Strength => other(STRENGTH_SOURCE, &[0], Kind::School, rated(pr.support.strength.rating)),
        Stop::Academic => other(ACADEMIC_SOURCE, &[2], Kind::School, rated(pr.support.academic.rating)),
        // The meeting is your own look at how he takes coaching.
        _ => {
            let eye = readers::you(w).map_or(10.0, |c| w.coaches[c].measured().relationships);
            other(MEETING_SOURCE, &[1], Kind::Practice, eye)
        }
    }
}

/// You ask him about a man: what he says goes in your file as any source's
/// word does, once a year.
fn ask(w: &mut World, i: usize, who: &Teller, d: Date) -> Note {
    let id = w.people[i].player.id;
    let key = own::source_key(who.code, who.who, d.year());
    let mut said: Vec<file::SourceSays> = Vec::new();
    let mut before = false;
    for &topic in who.topics {
        let asked = |x: &SourceAsk| x.id == id && x.source == who.code && x.topic == topic && x.date.year() == d.year();
        if w.scouting.own.sources.iter().any(asked) {
            before = true;
            continue;
        }
        own::keep_source(
            w,
            SourceAsk {
                id,
                date: d,
                source: who.code,
                topic,
                kind: who.kind,
                shade: own::shade_code(who.shade),
                eye: who.eye as f32,
                warmth: who.warmth as f32,
                key,
            },
        );
        let traits = SOURCE_TOPICS[topic as usize].1;
        said.extend(file::source_says(&w.people[i], who.kind, who.shade, who.eye, who.warmth, key, traits));
    }
    if said.is_empty() {
        let text =
            if before { "He told you the same on the phone this year." } else { "Not someone he could speak to." };
        return Note { id: Some(id), text: text.into(), warn: false };
    }
    // How far each word is from ordinary, toward the bad side above 0.
    let bad = |x: &file::SourceSays| if file::trait_good_high(x.k) { 10.5 - x.said } else { x.said - 10.5 };
    let warn = who.code == 4 && matches!(who.shade, Shade::True) && said.iter().any(|x| bad(x) >= 3.5);
    said.sort_by(|a, b| bad(b).abs().same_cmp(&bad(a).abs()).then(a.k.cmp(&b.k)));
    // The three things that stand out most about him.
    let words: Vec<&str> = said.iter().take(3).map(|x| lines::trait_word(x.k, x.said)).collect();
    let mut text = upper_first(&words.join("; ")) + ".";
    if who.code == ACADEMIC_SOURCE {
        text = format!("A {:.1} student. {text}", file::gpa(&w.people[i]));
    }
    if warn {
        text = format!("He would think twice about him. {text}");
    }
    Note { id: Some(id), text, warn }
}

// --- The man you didn't come for ----------------------------------------------------------

/// The men in the class at a school that no list of yours has.
fn strangers(w: &World, t: usize, school: usize) -> Vec<usize> {
    let had = |id: u32| w.scouting.schools.leads.iter().any(|l| l.id == id);
    let mut v = class(w, &wanted(w, t), false).remove(&school).unwrap_or_default();
    v.retain(|&i| public::may_speak(w, i) && !had(w.people[i].player.id));
    v
}

/// The skill that stands out most in a man to an eye that sees this kind of
/// look, over the usual man in the draft at his position: how far, and which. Each skill is read with
/// that eye's own miss, as a look reads it.
fn stands_out(w: &World, i: usize, kind: Kind, eye: f64, salt: u64, notice: bool) -> Option<(f64, Attr)> {
    let p = &w.people[i];
    let id = p.player.id as u64;
    let over = |k: usize, c: f64| super::usual::stands(w, p, Attr::ALL[k], c) * words::BAND;
    let asked: BTreeSet<usize> =
        words::asks(p.player.position).iter().flat_map(|a| a.attrs.iter().map(|x| x.index())).collect();
    asked
        .into_iter()
        .filter_map(|k| {
            let a = Attr::ALL[k];
            let sd = file::sees(kind, a)? * file::sharp(eye);
            // What a watch in person catches (`film::there::watch`).
            let see = (0.55 + 0.03 * (eye - 10.0) - 0.3 * words::subtle(a)).clamp(0.1, 0.95);
            if notice && key_uniform(salt ^ 0xCA7C, id ^ (k as u64) << 40) >= see {
                return None;
            }
            let read = grade::skills::yours(w, i, a) + sd * key_normal(salt ^ 0x5EE, id ^ (k as u64) << 40);
            Some((over(k, read), a))
        })
        .max_by(|x, y| x.0.same_cmp(&y.0).then(y.1.index().cmp(&x.1.index())))
}

/// How far over the usual draft prospect's a skill has to be to turn your head: a
/// standout there (`words::band_at`).
const STANDOUT: f64 = 8.4;
/// And for a coach to bring him up: good there.
const GOOD: f64 = 2.8;

/// Practice shows you a man you didn't come for: the one whose best skill
/// jumped out at your eye most, if any did.
fn caught(w: &World, t: usize, school: usize, d: Date) -> Option<Lead> {
    let eye = super::yours::your_eye(w)?;
    let salt = w.options.seed as u64 ^ 0x1EAD_0000 ^ (d.0 as u64) << 24;
    let (_, a, i) = strangers(w, t, school)
        .into_iter()
        .filter(|&i| practices(w, i))
        .filter_map(|i| stands_out(w, i, Kind::Practice, eye, salt, true).map(|(x, a)| (x, a, i)))
        .filter(|x| x.0 >= STANDOUT)
        .max_by(|x, y| x.0.same_cmp(&y.0).then(y.2.cmp(&x.2)))?;
    let p = &w.people[i];
    Some(Lead {
        id: p.player.id,
        school: school as u16,
        date: d,
        by: String::new(),
        group: None,
        reason: format!("{}.", upper_first(lines::attr_phrase(a, true))),
        done: None,
    })
}

/// A coach who trusts you brings up one of his own your lists don't have.
fn named(w: &World, t: usize, school: usize, g: Group, d: Date) -> Option<Lead> {
    let c = w.programs[school].position_coaches[g as usize]?;
    // He has watched him every day for years: he misses nothing for want of
    // a look, only by his own eye.
    let salt = w.options.seed as u64 ^ 0x1EAD_C0AC ^ (w.coaches[c].id as u64) << 24 ^ (d.year() as u64) << 8;
    let (_, a, i) = strangers(w, t, school)
        .into_iter()
        .filter(|&i| Group::of(w.people[i].player.position) == g)
        .filter_map(|i| {
            stands_out(w, i, Kind::Practice, w.coaches[c].evaluation(), salt, false).map(|(x, a)| (x, a, i))
        })
        .filter(|x| x.0 >= GOOD)
        .max_by(|x, y| x.0.same_cmp(&y.0).then(y.2.cmp(&x.2)))?;
    Some(Lead {
        id: w.people[i].player.id,
        school: school as u16,
        date: d,
        by: w.coaches[c].name.clone(),
        group: Some(g),
        reason: format!("{}.", upper_first(lines::attr_phrase(a, true))),
        done: None,
    })
}

/// What you do about a lead: open a file (the look you had at him that day,
/// or the word of the coach who named him), put him in a pool, or let it go.
pub fn answer(w: &mut World, id: u32, act: Act, pool: Option<u32>) -> Result<String, String> {
    let t = club(w)?;
    let k = w.scouting.schools.leads.iter().rposition(|l| l.id == id).ok_or("He isn't one of your leads.")?;
    let l = w.scouting.schools.leads[k].clone();
    let i = super::place(w, id).ok_or("He is out of football.")?;
    let name = w.people[i].name.clone();
    let said = match act {
        Act::File => {
            if l.done == Some(Act::File) {
                return Err("You have a file on him.".into());
            }
            match l.group {
                None => file_look(w, t, id, Kind::Practice, l.date),
                Some(g) => {
                    let mut who = teller(w, l.school as usize, Stop::Coach(g), Level::Trusted);
                    // The coach who named him, if he has moved on since.
                    if let Some(c) = w.coaches.iter().position(|c| c.name == l.by) {
                        who.who = c as u64;
                    }
                    ask(w, i, &who, l.date);
                }
            }
            format!("{name} has a file.")
        }
        Act::Pool => {
            let (p, _) = super::pools::put(w, pool, &[id])?;
            let p = w.scouting.pools.get(p).map_or(String::new(), |p| p.name.clone());
            format!("{name} is in {p}.")
        }
        Act::LetGo => format!("You let {name} go."),
    };
    w.scouting.schools.leads[k].done = Some(act);
    Ok(said)
}

// --- Leaving, and what follows ------------------------------------------------------------

/// You leave the campus.
pub fn leave(w: &mut World) -> Result<(), String> {
    club(w)?;
    let k = open_day(w, w.today).ok_or("You're not at a school today.")?;
    if w.scouting.schools.days[k].state != State::There {
        return Err("You haven't made a stop yet: give the day up instead.".into());
    }
    over(w, k);
    Ok(())
}

fn over(w: &mut World, k: usize) {
    let day = &mut w.scouting.schools.days[k];
    day.state = State::Over;
    let people = day.made.iter().filter(|m| !matches!(m.stop, Stop::Film | Stop::Practice)).count();
    let school = day.school;
    earn(w, school, people);
}

/// The clubs that signed in at a school on a day, each with its men there,
/// from their own live looks.
pub fn signed_in(w: &World, school: usize, from: Date, to: Date) -> BTreeMap<usize, BTreeSet<u8>> {
    let mine = readers::seat_front_office(w);
    let men: Vec<u32> = w
        .people
        .iter()
        .filter(|p| p.college == Some(school) && matches!(p.stage, Stage::College | Stage::Declared))
        .map(|p| p.player.id)
        .collect();
    let mut out: BTreeMap<usize, BTreeSet<u8>> = BTreeMap::new();
    for (t, c) in w.clubs.iter().enumerate().filter(|(t, _)| Some(*t) != mine) {
        for l in men.iter().filter_map(|id| c.files.get(id)).flatten() {
            if l.date >= from && l.date <= to && matches!(l.kind, LookKind::School | LookKind::ProDay) && l.who < GM {
                out.entry(t).or_default().insert(l.who);
            }
        }
    }
    out
}

/// Whether anyone at a club has seen a man in person this class, not only on
/// tape or on the combine's sheet. Others can see who has been to a school
/// and who hasn't, so its interest is only half believed without it
/// (`predraft::leak_pull`).
pub fn seen_live(w: &World, t: usize, id: u32) -> bool {
    w.clubs
        .get(t)
        .and_then(|c| c.files.get(&id))
        .is_some_and(|v| v.iter().any(|l| !matches!(l.kind, LookKind::Film | LookKind::Combine)))
        || readers::seat_front_office(w) == Some(t)
            && w.scouting.dept.looks.get(&id).is_some_and(|v| {
                v.iter().any(|l| {
                    matches!(
                        l.kind,
                        Kind::School
                            | Kind::Practice
                            | Kind::Game
                            | Kind::AllStar
                            | Kind::ProDay
                            | Kind::Workout
                            | Kind::Visit
                            | Kind::Interview
                    )
                })
            })
}

/// What you skipped, your area scout asks on his own call there: his name,
/// the day, and whether he has made it. None when no call of his is left.
pub fn follows(w: &World, day: &Day) -> Option<(String, Date, bool)> {
    let t = club(w).ok()?;
    let school = day.school as usize;
    let men = &w.clubs[t].scouts;
    let k = scouts::area_scout(men, scouts::region_of(w.programs[school].state))?;
    let made = w
        .people
        .iter()
        .filter(|p| p.college == Some(school))
        .filter_map(|p| w.clubs[t].files.get(&p.player.id))
        .flatten()
        .filter(|l| l.who == k && l.kind == LookKind::School && l.date > day.date && day.date.days_to(l.date) < 120)
        .map(|l| l.date)
        .min();
    if let Some(d) = made {
        return Some((men[k as usize].name.clone(), d, true));
    }
    let (who, d) = scout_year::next_call(w, t, school)?;
    Some((men.get(who as usize)?.name.clone(), d, false))
}

/// A night away for a day at a school (`folk::you`'s road).
pub(crate) fn away(w: &World, d: Date) -> bool {
    w.scouting.schools.days.iter().any(|x| x.date == d && x.state != State::Off)
}

/// The morning's work: a day you left to run itself is played as you
/// planned it, yesterday's is settled, and today's says where you are.
pub(crate) fn day(w: &mut World, d: Date) {
    if w.scouting.schools.days.is_empty() && w.scouting.schools.leads.is_empty() {
        return;
    }
    let Ok(t) = club(w) else { return };
    let past: Vec<usize> =
        (0..w.scouting.schools.days.len()).filter(|&k| !w.scouting.schools.days[k].settled).collect();
    for k in past {
        let (date, state) = (w.scouting.schools.days[k].date, w.scouting.schools.days[k].state);
        if date < d {
            if state == State::Planned {
                run(w, k);
            } else if state == State::There {
                over(w, k);
            }
            settle(w, t, k);
        } else if date == d && state == State::Planned {
            match blocked(w, d) {
                Some(why) => call_off(w, t, k, why),
                None => {
                    let school = w.scouting.schools.days[k].school as usize;
                    let name = w.program_name(school).to_string();
                    let text = format!("You're at {name} today: six hours there. Leave it, and your plan runs.");
                    w.calendar.post(
                        Event::new(d, CalLevel::Nfl, CalKind::Coaching, Loudness::Big, text)
                            .team(t)
                            .school_link(school, &name),
                    );
                }
            }
        }
    }
    let keep = d.add(-KEPT);
    let gone: BTreeSet<u32> = w
        .scouting
        .schools
        .leads
        .iter()
        .filter(|l| {
            l.date < keep
                || super::place(w, l.id).is_none_or(|i| !matches!(w.people[i].stage, Stage::College | Stage::Declared))
        })
        .map(|l| l.id)
        .collect();
    let s = &mut w.scouting.schools;
    s.leads.retain(|l| !gone.contains(&l.id));
    s.days.retain(|x| x.date >= keep);
}

/// Why the day can't happen after all.
fn blocked(w: &World, d: Date) -> Option<String> {
    let t = club(w).ok()?;
    if life::out_on(w, d).is_some() {
        return Some("you're off your feet on your doctor's orders".into());
    }
    if crate::world::infractions::sitting::barred(w, d) {
        return Some("you're suspended".into());
    }
    let playing = !fall(d) && crate::world::plans::upcoming(w).iter().any(|g| g.date.add(-7) <= d && d <= g.date);
    if playing {
        return Some("your team is still playing".into());
    }
    let bye = || in_bye(&w.nfl_fixtures(Some(t)).iter().filter_map(|g| g.when).collect::<Vec<_>>(), d);
    (fall(d) && !bye()).then(|| "your bye week moved".into())
}

fn call_off(w: &mut World, t: usize, k: usize, why: String) {
    let day = &mut w.scouting.schools.days[k];
    day.state = State::Off;
    day.settled = true;
    day.why = why.clone();
    let (school, d) = (day.school as usize, day.date);
    let name = w.program_name(school).to_string();
    let text = format!("Your day at {name} on {} is off: {why}.", date_text(d));
    w.calendar.post(
        Event::new(w.today, CalLevel::Nfl, CalKind::Coaching, Loudness::Medium, text)
            .team(t)
            .school_link(school, &name),
    );
}

/// The plan as you left it, stop by stop, as far as your week's hours go.
fn run(w: &mut World, k: usize) {
    for s in w.scouting.schools.days[k].plan.clone() {
        let _ = make(w, k, s);
    }
    if w.scouting.schools.days[k].state == State::There {
        over(w, k);
    }
}

/// The morning after: who saw you there, and the day in a line.
fn settle(w: &mut World, t: usize, k: usize) {
    let Day { school, date, state, about, made, .. } = w.scouting.schools.days[k].clone();
    if state != State::Over {
        let why = "there was no time left in your week";
        return call_off(w, t, k, why.into());
    }
    let mut seen: Vec<u32> = about
        .iter()
        .copied()
        .filter(|&id| key_uniform(w.options.seed as u64 ^ 0x5EE7 ^ (date.0 as u64) << 24, id as u64) < SEEN)
        .collect();
    seen.truncate(SEEN_MOST);
    for &id in &seen {
        if let Some(i) = super::place(w, id) {
            own::leak(w, i, TripKind::Practice, date);
            w.scouting.own.trips.push(Trip { date, id, kind: TripKind::Practice, done: true, seen: true, sent: None });
        }
    }
    let name = w.program_name(school as usize).to_string();
    let stops: Vec<String> = made.iter().map(|m| lower_first(&m.stop.name())).collect();
    let leads: Vec<(u32, String)> = w
        .scouting
        .schools
        .leads
        .iter()
        .filter(|l| l.date == date && l.school == school)
        .filter_map(|l| super::place(w, l.id).map(|i| (l.id, w.people[i].name.clone())))
        .collect();
    let mut text = format!("Your day at {name}: the {}.", list(&stops));
    if !leads.is_empty() {
        let names: Vec<String> = leads.iter().map(|l| l.1.clone()).collect();
        text.push_str(&format!(" You came away with a name nobody had written down: {}.", list(&names)));
    }
    let mut e = Event::new(w.today, CalLevel::Nfl, CalKind::Coaching, Loudness::Medium, text)
        .team(t)
        .school_link(school as usize, &name);
    for (id, n) in &leads {
        e = e.person(*id, n);
    }
    w.calendar.post(e);
    let day = &mut w.scouting.schools.days[k];
    day.seen = seen;
    day.settled = true;
}

/// You left the club: days you hadn't had yet are off. What you saw, the
/// names you came away with and what your visits did for your own name go
/// with you.
pub(crate) fn left_club(w: &mut World) {
    w.scouting.schools.days.retain(|x| x.state != State::Planned);
}
