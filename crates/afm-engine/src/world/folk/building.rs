//! The coach's day as a building (mentoring day lane CD1,
//! `docs/design/coach-day.md`, items 1 to 3, agreed by Cain 2026-12-06):
//! each of your six stops puts you at the place your seat's real day has you
//! at that hour, with the people there, and 0 to 3 moments from what is true
//! in a man's life or football, each told by whoever near him notices.
//!
//! - **Where you are** (item 1): the place by your level, the time of year
//!   (the season, spring ball, summer, winter, a break), your own practice
//!   hour (a morning practice swaps the 8 AM and 4 PM places), game day,
//!   your night (`you::tonight`: the office, home, the hotel, the road) and
//!   a day out on your doctor's orders.
//! - **Moments from what's true** (item 2): a man's life event
//!   (`life::Lives::events`), a dated reason in his mood (`Folk::moods`),
//!   his grades and the term checks, his injury and his return, a first
//!   start or a scholarship (`bonds` moments), a close friend gone (`ties`),
//!   his birthday. Nothing is made up: a moment names only what the world
//!   keeps.
//! - **Who notices** (item 3): the strength coach, the academic adviser, the
//!   trainer, his position coach (more often when you asked him to "tell
//!   me if he's slipping"), a captain, a close friend, a teacher and his
//!   family at a high school, you yourself, or the man himself in a text.
//!   Each reads people by his own rating; you see by a fixed eye, since
//!   nothing here reads your coach's ratings (Cain designs those himself).
//!   You see a sign, not the cause: "missed the 6 AM lift". The cause comes
//!   out by talking (lane CD2, on personal talk's layers).
//! - **On the screens** (lane CD3): the stop card draws the place, who is
//!   around and the moments, each with its check-in; Next for you skips
//!   them all but one that is yours (`Moment::yours`): a hard moment of a
//!   man who trusts you or is closer, until you have been there for it
//!   (`for_you::here`).
//!
//! - **He knows it too**: each sign is said two ways from one table
//!   (`sayings`), about him to you and to him as his own, and what your
//!   people noticed at a stop you stood at is kept on him for every talk
//!   with him (`noticed`).
//!
//! - **A lift he skipped is one he didn't have**: who missed a lift, was
//!   late to one or went through the motions in it, and who wasn't in his
//!   meeting, is your staff's own attendance record of the week
//!   (`training::attend`), the one his growth and his readiness are read
//!   from. No such sign is ever drawn for a man who was there. Class and
//!   study hall in college are the same: the academic adviser has them from
//!   the record his term's grades are read from (`world::classes`).
//!
//! Only a read: nothing here changes the world, and a stop's moments are
//! drawn from keyed rolls on the day, the stop and the man, so the same
//! stop always shows the same moments. A cause comes up at most once a
//! day, at one stop where someone who can see it is around.
//!
//! Every size is Claude's, proposed, not confirmed until measured.

use super::life::Event;
use super::talks::Reason;
use super::{Team, bonds, roll};
use crate::calendar::{Date, Level, Zone};
use crate::player::Trait;
use crate::same::Same;
use crate::training::attend::Miss;
use crate::world::classes::{self, Cut};
use crate::world::grades::TermKind;
use crate::world::people::{Staffer, Who as Dept};
use crate::world::{Stage, World};
use std::collections::{BTreeMap, BTreeSet};

/// At most this many moments a stop (the spec's sizes).
pub const MOST: usize = 3;
/// Your own eye, as a read of people (1-20): a fixed middle, since the
/// building never reads your coach's ratings.
pub const YOUR_EYE: f64 = 10.0;
/// A teacher's read at a high school, and his family's.
pub const TEACHER_EYE: f64 = 10.0;
pub const FAMILY_EYE: f64 = 12.0;
/// A man who trusts you texts about what's on him this often a day, at full
/// closeness ("rarely").
pub const TEXTS: f64 = 0.25;
/// The chance a cause comes up today: in its first week, then after.
pub const FRESH: f64 = 0.5;
pub const STALE: f64 = 0.25;
/// The chance a session a man missed with nothing behind it comes up to
/// you, and when it isn't his first in four weeks. With something behind it
/// your staff always looks for you.
pub const SKIPPED: f64 = 0.25;
pub const AGAIN: f64 = 0.5;
/// The same for a class or a study hall, for each day he skipped one this
/// week and last.
pub const CLASS_CUT: f64 = 0.1;
/// Grades that worry an academic adviser (a 2.3, the spec's example), and
/// the dean's list.
pub const BEHIND: f64 = 2.3;
pub const DEANS: f64 = 3.5;
/// A drop-by's weekly odds at full closeness and middling openness, and
/// the closeness where they top out (the spec's sizes: 0.15 × openness ×
/// min(1, closeness / 0.35)).
pub const DROP_BY: f64 = 0.15;
pub const DROP_BY_CLOSE: f64 = 0.35;
/// An injury long enough for the training room to notice the man in it,
/// in days (the spec's hard moment: four weeks or more).
pub const LONG_OUT: i32 = 28;

/// Who is around to notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Eye {
    You,
    Strength,
    Adviser,
    Trainer,
    /// His position coach (a coordinator or a high school assistant where
    /// that is who coaches him).
    Coach,
    Captain,
    Friend,
    Teacher,
    Family,
    /// The man himself, in a text or a call.
    Himself,
}

impl Eye {
    pub fn word(self) -> &'static str {
        match self {
            Eye::You => "you",
            Eye::Strength => "strength coach",
            Eye::Adviser => "academic adviser",
            Eye::Trainer => "head trainer",
            Eye::Coach => "position coach",
            Eye::Captain => "a captain",
            Eye::Friend => "a close friend",
            Eye::Teacher => "a teacher",
            Eye::Family => "his family",
            Eye::Himself => "himself",
        }
    }
}

/// Where you are at a stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Place {
    WeightRoom,
    MorningLifts,
    Halls,
    TrainingTable,
    Practice,
    PracticeGate,
    Workouts,
    AfterSchoolLift,
    SchoolDay,
    Lunch,
    EarlyFilm,
    Meetings,
    Cafeteria,
    Empties,
    Office,
    Hotel,
    GameMorning,
    Game,
    AfterGame,
    Home,
    Phone,
    Road,
    Away,
}

impl Place {
    pub fn words(self) -> &'static str {
        match self {
            Place::WeightRoom => "The weight room and your office",
            Place::MorningLifts => "Morning lifts before school",
            Place::Halls => "The staff meeting, the halls and the position rooms",
            Place::TrainingTable => "The training table, meetings and film",
            Place::Practice => "Practice and after it",
            Place::PracticeGate => "Practice, and the parents at the gate after it",
            Place::Workouts => "Workouts and the building after classes",
            Place::AfterSchoolLift => "The weight room after school",
            Place::SchoolDay => "The school day: your classroom and the hallway",
            Place::Lunch => "Lunch, the hallway and the last bell",
            Place::EarlyFilm => "The building, early film",
            Place::Meetings => "Meetings, then practice",
            Place::Cafeteria => "The cafeteria, the training room and meetings",
            Place::Empties => "The building empties",
            Place::Office => "Your office",
            Place::Hotel => "The team hotel",
            Place::GameMorning => "Game day: the walk-through and the locker room",
            Place::Game => "Your game",
            Place::AfterGame => "The locker room after the game",
            Place::Home => "Home",
            Place::Phone => "Your phone",
            Place::Road => "On the road",
            Place::Away => "Away from the building: the players are gone",
        }
    }

    /// Where a man can come by to see you (lane CD2, item 7): your office,
    /// and your classroom at a high school.
    pub fn door(self) -> Option<&'static str> {
        match self {
            Place::Office => Some("office"),
            Place::SchoolDay => Some("classroom"),
            _ => None,
        }
    }

    /// Who is around to notice there.
    pub fn eyes(self) -> &'static [Eye] {
        match self {
            Place::WeightRoom => &[Eye::Strength, Eye::You],
            Place::MorningLifts | Place::AfterSchoolLift => &[Eye::You, Eye::Coach],
            Place::Halls => &[Eye::Adviser, Eye::Coach],
            Place::TrainingTable => &[Eye::Trainer, Eye::You, Eye::Captain, Eye::Friend],
            Place::Practice => &[Eye::Coach, Eye::You, Eye::Strength],
            Place::PracticeGate => &[Eye::Coach, Eye::You, Eye::Family],
            Place::Workouts => &[Eye::Strength, Eye::You, Eye::Captain],
            Place::SchoolDay => &[Eye::You, Eye::Teacher],
            Place::Lunch => &[Eye::You, Eye::Friend, Eye::Captain],
            Place::EarlyFilm => &[Eye::You, Eye::Strength],
            Place::Meetings => &[Eye::Coach, Eye::You],
            Place::Cafeteria => &[Eye::Trainer, Eye::Captain, Eye::You],
            Place::Empties => &[Eye::Trainer, Eye::Strength],
            Place::Office => &[Eye::Coach, Eye::Captain],
            Place::Hotel | Place::GameMorning | Place::AfterGame => &[Eye::You, Eye::Captain],
            Place::Game => &[],
            Place::Home | Place::Phone | Place::Road | Place::Away => &[Eye::Himself],
        }
    }
}

/// What is true about him that someone can notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Life(Event),
    Mood(Reason),
    Grades,
    DeansList,
    Hurt,
    Back,
    FirstStart,
    Scholarship,
    FriendGone,
    Birthday,
    /// He came by your office (or your classroom) with something ordinary
    /// (lane CD2, item 7): by his openness and his bond with you.
    DropBy,
    /// He skipped a lift or a meeting, or gave a lift half of what he has,
    /// with nothing your people know of behind it (`attend`).
    Skipped(Miss),
}

/// What kind of thing a cause is, for who can see it and how it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    /// Something at home or inside him: seen only as a sign.
    Personal,
    School,
    Body,
    Football,
    /// Good news he shares.
    News,
}

impl Cause {
    fn sort(self) -> Sort {
        match self {
            Cause::Life(e) if e.good() => Sort::News,
            Cause::Life(_) | Cause::FriendGone => Sort::Personal,
            Cause::Mood(r) => match r {
                Reason::Benched | Reason::JobWon | Reason::Discipline | Reason::ArrestShame | Reason::ArrestAnger => {
                    Sort::Football
                }
                Reason::Praise | Reason::PromiseKept => Sort::News,
                _ => Sort::Personal,
            },
            Cause::Hurt | Cause::Back => Sort::Body,
            Cause::Grades | Cause::DeansList | Cause::Skipped(Miss::School(_)) => Sort::School,
            Cause::FirstStart | Cause::Scholarship | Cause::Skipped(_) => Sort::Football,
            Cause::Birthday | Cause::DropBy => Sort::News,
        }
    }

    pub fn good(self) -> bool {
        match self {
            Cause::Life(e) => e.good(),
            Cause::Mood(r) => matches!(r, Reason::Praise | Reason::PromiseKept | Reason::JobWon),
            Cause::DeansList
            | Cause::Back
            | Cause::FirstStart
            | Cause::Scholarship
            | Cause::Birthday
            | Cause::DropBy => true,
            Cause::Grades | Cause::Hurt | Cause::FriendGone | Cause::Skipped(_) => false,
        }
    }

    /// A key for the rolls.
    fn code(self) -> u64 {
        match self {
            Cause::Life(e) => 0x100 + e as u64,
            Cause::Mood(r) => 0x200 + r as u64,
            Cause::Grades => 1,
            Cause::DeansList => 2,
            Cause::Hurt => 3,
            Cause::Back => 4,
            Cause::FirstStart => 5,
            Cause::Scholarship => 6,
            Cause::FriendGone => 7,
            Cause::Birthday => 8,
            Cause::DropBy => 9,
            Cause::Skipped(Miss::School(_)) => 11,
            Cause::Skipped(_) => 10,
        }
    }

    /// Who can see it.
    fn seen_by(self, e: Eye) -> bool {
        use Eye::*;
        match self.sort() {
            Sort::Personal | Sort::News => true,
            Sort::School => matches!(e, Adviser | Teacher | Coach | Family | Himself),
            Sort::Body => matches!(e, Trainer | Strength | You | Coach | Himself),
            Sort::Football => matches!(e, Coach | You | Captain | Friend | Strength | Family | Himself),
        }
    }
}

/// One moment at a stop: a man, what is true, who noticed and what they
/// saw.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    /// The man (player id) and his place in the people list.
    pub id: u32,
    pub who: usize,
    /// What is true. The screens show `sign`; the cause of a personal sign
    /// comes out only by talking (lane CD2).
    pub cause: Cause,
    /// The day the fact began.
    pub since: Date,
    pub eye: Eye,
    /// The one who noticed, by name, when he has one (a link for a coach or
    /// a player).
    pub by: Option<String>,
    /// What you see or hear, in a sentence that starts with his name.
    pub sign: String,
    /// The same, as he knows it himself ("you missed the 6 AM lift"): what
    /// he did, kept on him for his talks with you (`noticed`).
    pub did: String,
    pub good: bool,
    /// A hard moment: a death, a sick parent, an injury of four weeks or
    /// more (the Next for you rule, lane CD3).
    pub hard: bool,
    /// He trusts you or is closer (the bond's stage with you).
    pub trusts_you: bool,
    /// You stopped for him at this stop (lane CD2, `check_in`).
    pub checked: bool,
    /// He skipped a lift with no excuse: you can take it up under your team
    /// rules (`rules::can_take_up`).
    pub skipped: bool,
    /// Yours: Next for you stops for it (lane CD3, `for_you::here`). A hard
    /// moment of a man who trusts you or is closer that you haven't been
    /// there for yet: no check-in or one-on-one with you since it began
    /// (`bonds::Bonds::talked`), and you haven't stopped for him here.
    pub yours: bool,
}

impl Moment {
    /// About school (lane CD2's word on class): his grades, or a sign the
    /// academic adviser or a teacher saw.
    pub fn school(&self) -> bool {
        self.cause.sort() == Sort::School || matches!(self.eye, Eye::Adviser | Eye::Teacher)
    }

    /// Who told you, in words ("strength coach Mike Barnes", "position
    /// coach [[c:5|Name]]", "his family"): none when you saw it yourself or
    /// he came to you himself.
    pub fn source(&self) -> Option<String> {
        let title = match self.eye {
            Eye::You | Eye::Himself => return None,
            Eye::Captain => "captain",
            Eye::Friend => "his friend",
            e => e.word(),
        };
        Some(match &self.by {
            Some(name) => format!("{title} {name}"),
            None => self.eye.word().to_string(),
        })
    }

    /// The moment in one line (Next for you's reason, lane CD3): the sign,
    /// and who told you.
    pub fn told(&self) -> String {
        match self.source() {
            Some(s) => format!("{} ({s}).", self.sign.trim_end_matches('.')),
            None => self.sign.clone(),
        }
    }
}

/// Your stop: where you are, who is around and what they notice.
#[derive(Clone, Debug, PartialEq)]
pub struct Here {
    /// 0-5: 5 AM, 8 AM, 1 PM, 4 PM, 7 PM, 10 PM.
    pub section: usize,
    pub place: Place,
    pub words: &'static str,
    /// Who is around, in words ("Strength coach Mike Barnes").
    pub around: Vec<String>,
    pub moments: Vec<Moment>,
}

// ---------------------------------------------------------------------------
// Where you are (item 1).

/// The time of year at your seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The season, and camp before it.
    Season,
    /// Spring ball, or the NFL's organized team activities and minicamps.
    Spring,
    /// College summer workouts and classes; high school summer.
    Summer,
    /// In the building, no practice: winter workouts, the school year's
    /// off-season.
    Winter,
    /// The players are gone: a break, the NFL's offseason away.
    Away,
}

fn next_game_in(w: &World, d: Date) -> Option<i32> {
    super::super::plans::upcoming(w).first().map(|g| d.days_to(g.date)).filter(|&n| n >= 0)
}

/// The time of year at your seat on day `d`.
pub fn phase(w: &World, d: Date) -> Phase {
    let Some((level, _)) = w.seat_team() else { return Phase::Away };
    let y = &w.dates;
    let soon = next_game_in(w, d).is_some_and(|n| n <= 14);
    let (_, m, day) = d.parts();
    let christmas = (m == 12 && day >= 20) || (m == 1 && day <= 4);
    match level {
        Level::College => {
            if soon || (d >= y.fall_camp && d < y.fall_camp.add(40)) {
                Phase::Season
            } else if christmas {
                Phase::Away
            } else if d >= y.spring_practice.0
                && d <= y.spring_practice.1
                && !w.seat_college().is_some_and(|c| crate::world::apr::loses_spring(w, c, y.season))
            {
                Phase::Spring
            } else if d >= y.summer_workouts.0 && d <= y.summer_workouts.1 {
                Phase::Summer
            } else if (d > y.spring_term_end && d < y.summer_workouts.0) || (d > y.summer_workouts.1 && d < y.fall_camp)
            {
                Phase::Away
            } else {
                Phase::Winter
            }
        }
        Level::Nfl => {
            if soon || (d >= y.rookies_report.min(y.veterans_report) && d < y.nfl_kickoff) {
                Phase::Season
            } else if (d >= y.otas.0 && d <= y.minicamp.1) || d == y.rookie_minicamp {
                Phase::Spring
            } else {
                Phase::Away
            }
        }
        _ => {
            if soon || m == 8 {
                Phase::Season
            } else if christmas {
                Phase::Away
            } else if (6..=7).contains(&m) {
                Phase::Summer
            } else {
                Phase::Winter
            }
        }
    }
}

/// Your practice's section today, when your team practices: (the section it
/// starts in, the section the level's day keeps it in).
fn practice(w: &World, d: Date, phase: Phase) -> Option<(usize, usize)> {
    use crate::training::rules::Tier;
    let (level, t) = w.seat_team()?;
    if !matches!(phase, Phase::Season | Phase::Spring | Phase::Summer) {
        return None;
    }
    let (tier, usual) = match level {
        Level::College if phase != Phase::Summer => (Tier::College, 3),
        Level::Nfl if phase != Phase::Summer => (Tier::Pro, 1),
        Level::HighSchool => (Tier::High, 3),
        _ => return None,
    };
    // No practice on game day, nor the day after a game.
    if w.seat_kickoff(d).is_some() || w.seat_kept_on(d).is_some() {
        return None;
    }
    let start = crate::training::days::practice_start(w, tier, t, d);
    Some((Zone::section_of(start), usual))
}

/// Where you are at section `s` today (item 1, the spec's table).
pub fn place(w: &World, s: usize) -> Place {
    day(w)[s.min(5)]
}

/// Where you are at each of today's six stops.
pub fn day(w: &World) -> [Place; 6] {
    use super::you::Night;
    let Some((level, _)) = w.seat_team() else { return [Place::Home; 6] };
    let d = w.local_now().date;
    if super::you::out_on(w, d).is_some() {
        return [Place::Home, Place::Home, Place::Home, Place::Home, Place::Home, Place::Phone];
    }
    let night = super::you::tonight(w);
    if night == Night::Road {
        return [Place::Road; 6];
    }
    let starts = crate::calendar::zone::SECTION_HOURS.map(|h| h * 60);
    // Game day: before kickoff, your game (the stops pass while you coach),
    // the locker room for three hours after the final whistle.
    let length = w.seat_game_length();
    let game = if let Some(k) = w.seat_kickoff(d) {
        let k = w.local(k).minute;
        Some((k, k + length))
    } else {
        w.seat_kept_on(d).and_then(|g| g.whistle).map(|wh| {
            let e = w.local(wh).minute;
            (e.saturating_sub(length), e)
        })
    };
    if let Some((k, e)) = game {
        return std::array::from_fn(|s| {
            let (a, b) = (starts[s], starts.get(s + 1).copied().unwrap_or(24 * 60));
            if b <= k {
                Place::GameMorning
            } else if a < e && b > e {
                Place::AfterGame
            } else if a < e {
                Place::Game
            } else if a < e + 180 && s < 5 {
                Place::AfterGame
            } else {
                Place::Phone
            }
        });
    }
    let phase = phase(w, d);
    if phase == Phase::Away {
        return [Place::Away, Place::Away, Place::Away, Place::Away, Place::Away, Place::Phone];
    }
    let mut day: [Place; 6] = match (level, phase) {
        (Level::College, Phase::Season | Phase::Spring) => {
            [Place::WeightRoom, Place::Halls, Place::TrainingTable, Place::Practice, Place::Office, Place::Phone]
        }
        (Level::College, _) => {
            [Place::WeightRoom, Place::Halls, Place::TrainingTable, Place::Workouts, Place::Office, Place::Phone]
        }
        (Level::Nfl, _) => {
            [Place::EarlyFilm, Place::Meetings, Place::Cafeteria, Place::Empties, Place::Office, Place::Phone]
        }
        (_, Phase::Summer) => {
            [Place::PracticeGate, Place::AfterSchoolLift, Place::Away, Place::Away, Place::Home, Place::Phone]
        }
        (_, Phase::Season) => {
            [Place::MorningLifts, Place::SchoolDay, Place::Lunch, Place::PracticeGate, Place::Home, Place::Phone]
        }
        _ => [Place::MorningLifts, Place::SchoolDay, Place::Lunch, Place::AfterSchoolLift, Place::Home, Place::Phone],
    };
    // A college practice at another hour than the level's day keeps it: the
    // two places swap (a morning program, your own hour; the spec's table).
    if level == Level::College
        && let Some((at, usual)) = practice(w, d, phase)
        && at != usual
        && at < 4
    {
        day.swap(at, usual);
    }
    // Your night decides the 7 PM place (`you::tonight`).
    day[4] = match night {
        Night::Office => Place::Office,
        Night::Team => Place::Hotel,
        Night::Game => Place::Game,
        n if n.home() => Place::Home,
        _ => Place::Phone,
    };
    day
}

// ---------------------------------------------------------------------------
// Who notices (item 3).

/// One who notices at your stop: his eye, his name, his read of people
/// (1-20).
#[derive(Clone, Debug)]
struct Seer {
    name: Option<String>,
    read: f64,
}

fn head(st: &Staffer) -> Option<(String, f64)> {
    (!st.name.is_empty() && st.rating > 0).then(|| (st.name.clone(), st.rating as f64))
}

/// A support head at your seat (strength, the academic adviser, the head
/// trainer): name and rating.
fn support_head(w: &World, eye: Eye) -> Option<(String, f64)> {
    let who: Dept = crate::world::departments::seat_team(w)?;
    let s = crate::world::people::support_of(w, who);
    match eye {
        Eye::Strength => head(&s.strength),
        Eye::Adviser => head(&s.academic),
        Eye::Trainer => head(&s.medical),
        _ => None,
    }
}

/// His position coach (or the man who coaches him in that seat), never you.
fn his_coach(w: &World, i: usize) -> Option<usize> {
    let me = w.career.as_ref().map(|c| c.coach);
    let seats = bonds::coaches_of(w, i);
    let pick = |want: &[bonds::Seat]| seats.iter().find(|x| want.contains(&x.1) && Some(x.0) != me).map(|x| x.0);
    pick(&[bonds::Seat::Position, bonds::Seat::HsCoordinator]).or_else(|| pick(&[bonds::Seat::Coordinator]))
}

/// Who would notice man `i` with this eye, and how well: none when nobody
/// in that seat is around him.
fn seer(w: &World, i: usize, eye: Eye, captains: &[usize]) -> Option<Seer> {
    let id = w.people[i].player.id;
    let s = |name: Option<String>, read: f64| Some(Seer { name, read });
    match eye {
        Eye::You => s(None, YOUR_EYE),
        Eye::Strength | Eye::Adviser | Eye::Trainer => {
            let (name, read) = support_head(w, eye)?;
            s(Some(name), read)
        }
        Eye::Coach => {
            let c = his_coach(w, i)?;
            let rel = w.coaches[c].ability().relationships;
            // The built "tell me if he's slipping" read (talks, `Line::Watch`):
            // asked, his coach watches him closer.
            let watch = w.folk.lines.iter().any(|x| x.0 == id && x.1 == super::talks::Line::Watch);
            let read = if watch { rel.max(20.0 * (0.4 + 0.05 * (rel - 6.0))) } else { rel };
            s(Some(super::coach_link(w, c)), read)
        }
        Eye::Captain => {
            let c = captains.iter().copied().find(|&c| c != i)?;
            let lead = w.people[c].player.personality.traits.get(Trait::Leadership);
            s(Some(super::player_link(w, c)), lead)
        }
        Eye::Friend => {
            let t = w
                .folk
                .ties
                .of_id(id)
                .filter(|t| t.together && t.kind != super::ties::Kind::Mentor)
                .max_by_key(|t| t.strength)?;
            let other = if t.a == id { t.b } else { t.a };
            let j = super::person(w, other)?;
            s(Some(super::player_link(w, j)), 8.0 + 12.0 * t.strength as f64 / 100.0)
        }
        Eye::Teacher => s(None, TEACHER_EYE),
        Eye::Family => s(None, FAMILY_EYE),
        Eye::Himself => None,
    }
}

/// His openness, 0-1 (`bonds::openness_of` runs 0.6-1.4).
fn open01(w: &World, i: usize) -> f64 {
    ((bonds::openness_of(w, &w.people[i]) as f64 - 0.6) / 0.8).clamp(0.0, 1.0)
}

/// The chance a sign reaches you (the spec's sizes): the observer's read /
/// 20 × (0.6 + 0.4 × his openness).
pub fn sign_chance(read: f64, open: f64) -> f64 {
    (read / 20.0).clamp(0.0, 1.0) * (0.6 + 0.4 * open.clamp(0.0, 1.0))
}

// ---------------------------------------------------------------------------
// Moments from what's true (item 2).

/// What is true about man `i` today that someone could notice: the cause,
/// the day it began, and the last day it still shows.
fn facts(w: &World, i: usize, today: Date, mine: &Mine) -> Vec<(Cause, Date)> {
    let p = &w.people[i];
    let id = p.player.id;
    let mut v: Vec<(Cause, Date)> = Vec::new();
    let age = |d: Date| d.days_to(today);
    // His life (folk::life): a hard event weighs about three months, a
    // homesick spell two, good news two weeks.
    for e in mine.events.get(&id).into_iter().flatten() {
        let keep = match e.event {
            _ if e.event.good() => 14,
            Event::Homesick => 60,
            _ => 90,
        };
        if (0..=keep).contains(&age(e.date)) {
            v.push((Cause::Life(e.event), e.date));
        }
    }
    // His mood's dated reasons (talks::mood_event): two weeks, a big one.
    if let Some(notes) = mine.moods.get(&id) {
        for &(d, why, by) in notes.iter().rev() {
            let r = Reason::from_u8(why);
            let shows = match r {
                Reason::Benched
                | Reason::Discipline
                | Reason::ArrestShame
                | Reason::ArrestAnger
                | Reason::PromiseBroken
                | Reason::CoachLeft
                | Reason::LieSeen
                | Reason::RecruitLie => by <= -3,
                Reason::Praise | Reason::PromiseKept | Reason::JobWon => by >= 3,
                _ => false,
            };
            if shows && (0..=14).contains(&age(d)) && !v.iter().any(|x| x.0 == Cause::Mood(r)) {
                v.push((Cause::Mood(r), d));
            }
        }
    }
    // A close friend gone from the roster (ties::Ties::gone, four weeks).
    if let Some(g) = w.folk.ties.lost(id).iter().filter(|g| g.2 >= 40).max_by_key(|g| g.3)
        && (0..=28).contains(&age(g.3))
    {
        v.push((Cause::FriendGone, g.3));
    }
    // School: behind in class, the term checks, the dean's list after a
    // term's grades (college and high school; the NFL has none).
    if matches!(p.stage, Stage::College | Stage::HighSchool) {
        let gpa = crate::world::grades::gpa(p);
        let out = p.cal.academic_sit || p.cal.fall_ineligible || p.cal.spring_ineligible;
        let term = school_term(w, today);
        if (gpa < BEHIND && term) || out {
            v.push((Cause::Grades, today.add(-7)));
        }
        // The dean's list reads the term just ended: a full load passed at
        // `DEANS` or better (`grades`).
        let y = &w.dates;
        for (end, kind) in [(y.finals_week.1, TermKind::Fall), (y.spring_term_end, TermKind::Spring)] {
            let listed = p
                .cal
                .term
                .is_some_and(|t| t.kind == kind && t.gpa as f64 >= DEANS && t.passed == t.took && t.took >= 12);
            if listed && (1..=14).contains(&age(end)) && p.stage == Stage::College {
                v.push((Cause::DeansList, end));
            }
        }
    }
    // His body: a long injury in the training room, his return this week.
    if let Some(h) = w.training.hurt.iter().filter(|h| h.id == id && h.kind.is_some()).max_by_key(|h| h.until) {
        let left = today.days_to(h.until);
        if h.from.days_to(h.until) >= LONG_OUT && left > 3 {
            v.push((Cause::Hurt, h.from));
        } else if (0..=3).contains(&left) && h.from.days_to(h.until) >= 7 {
            v.push((Cause::Back, h.until.add(-3)));
        }
    } else if let Some(pc) = p.pro.as_ref()
        && pc.out_days >= LONG_OUT as u32
    {
        v.push((Cause::Hurt, today.add(-7)));
    }
    // Football: a first start or a scholarship, ten days (bonds' moments).
    if let Some(ms) = w.folk.bonds.moments.get(&id) {
        for m in ms.iter().rev() {
            let c = match m.what {
                bonds::What::FirstStart => Cause::FirstStart,
                bonds::What::Scholarship => Cause::Scholarship,
                _ => continue,
            };
            if (0..=10).contains(&age(m.on)) && !v.iter().any(|x| x.0 == c) {
                v.push((c, m.on));
            }
        }
    }
    // A first start says it all: not the job won as well.
    if v.iter().any(|x| x.0 == Cause::FirstStart) {
        v.retain(|x| x.0 != Cause::Mood(Reason::JobWon));
    }
    // His birthday (his date of birth, A1).
    let (_, bm, bd) = p.born.parts();
    let (_, m, d) = today.parts();
    if (bm, bd) == (m, d) {
        v.push((Cause::Birthday, today));
    }
    v
}

/// Your men's life events and mood notes, gathered once a stop.
struct Mine<'a> {
    events: BTreeMap<u32, Vec<&'a super::life::Happening>>,
    moods: BTreeMap<u32, &'a Vec<super::MoodNote>>,
}

impl<'a> Mine<'a> {
    fn of(w: &'a World, ids: &BTreeSet<u32>) -> Mine<'a> {
        let mut events: BTreeMap<u32, Vec<&super::life::Happening>> = BTreeMap::new();
        for e in w.folk.life.events.iter().filter(|e| ids.contains(&e.id)) {
            events.entry(e.id).or_default().push(e);
        }
        let moods = w.folk.moods.iter().filter(|x| ids.contains(&x.0)).map(|x| (x.0, &x.1)).collect();
        Mine { events, moods }
    }
}

/// Classes are on: a college term, a high school's school year.
pub(crate) fn school_term(w: &World, d: Date) -> bool {
    let (_, m, day) = d.parts();
    let y = &w.dates;
    match w.seat_team().map(|x| x.0) {
        Some(Level::HighSchool) => !(6..=7).contains(&m) && !(m == 8 && d < y.hs_school_start),
        _ => !(m == 12 && day >= 20) && !(m == 1 && day < 10) && !(d > y.spring_term_end && (5..=8).contains(&m)),
    }
}

/// A hard moment (the Next for you rule): a death, a sick parent, an injury
/// of four weeks or more.
fn hard(c: Cause) -> bool {
    matches!(c, Cause::Life(Event::Death | Event::ParentIll) | Cause::Hurt)
}

/// A sign, said two ways: about him, as the one who noticed tells you (after
/// his name), and to him, as he knows it himself. One table holds both, so
/// what you were told and what he knows he did are always the same thing
/// (`noticed`).
pub(crate) type Said = (&'static str, &'static str);

/// Every way a sign can be said for this cause, seen by this eye.
pub(crate) fn sayings(c: Cause, eye: Eye) -> &'static [Said] {
    if let Cause::Skipped(m) = c {
        return skipping(m, eye);
    }
    match c.sort() {
        Sort::Personal => match eye {
            Eye::Strength => &[
                ("is keeping to himself between sets", "you were keeping to yourself between sets"),
                (
                    "hasn't said a word in the weight room all week",
                    "you hadn't said a word in the weight room all week",
                ),
            ],
            Eye::Adviser => &[
                (
                    "sat through his advising meeting without a word",
                    "you sat through your advising meeting without a word",
                ),
                ("put off his advising meeting again", "you put off your advising meeting again"),
                (
                    "is staring at the same page in the study room",
                    "you kept staring at the same page in the study room",
                ),
            ],
            Eye::Trainer => &[
                (
                    "came in asking for something to help him sleep",
                    "you asked the trainers for something to help you sleep",
                ),
                (
                    "has been sitting in the training room a lot, quiet",
                    "you had been sitting in the training room a lot, quiet",
                ),
            ],
            Eye::Coach => &[
                ("was somewhere else in meetings", "your mind was somewhere else in meetings"),
                ("has been a step slow and quiet all week", "you had been a step slow and quiet all week"),
            ],
            Eye::You => &[
                ("is eating alone, phone out", "you ate alone with your phone out"),
                ("sat by himself and left first", "you sat by yourself and left first"),
                ("hasn't said a word to anyone today", "you hadn't said a word to anyone all day"),
            ],
            Eye::Captain => &[
                ("hasn't been himself in the locker room", "you hadn't been yourself in the locker room"),
                (
                    "keeps to himself lately, the guys have noticed",
                    "you had been keeping to yourself, and the guys noticed",
                ),
            ],
            Eye::Friend => &[
                ("has been quiet back at the dorm", "you had been quiet back at the dorm"),
                ("isn't sleeping, his friend says", "you weren't sleeping"),
            ],
            Eye::Teacher => &[
                ("fell asleep in class", "you fell asleep in class"),
                ("hasn't turned in his work this week", "you hadn't turned in your work that week"),
            ],
            Eye::Family => {
                &[("has had a rough week at home, his family says", "you had been having a rough week at home")]
            }
            Eye::Himself => &[("texts you late: \"Coach, you up?\"", "you texted the coach late: \"Coach, you up?\"")],
        },
        Sort::School => match c {
            Cause::DeansList => &[("made the dean's list", "you made the dean's list")],
            _ => match eye {
                Eye::Adviser | Eye::Teacher => &[
                    ("is behind in two classes", "you were behind in two classes"),
                    ("hasn't caught up on his work", "you hadn't caught up on your work"),
                ],
                Eye::Coach => &[("is on the study hall report again", "you were on the study hall report again")],
                Eye::Family => &[("is struggling in class, his family says", "you were struggling in class")],
                _ => &[("is worried about his grades", "you were worried about your grades")],
            },
        },
        Sort::Body => match c {
            Cause::Back => &[("is close to being cleared to go full", "you were close to being cleared to go full")],
            _ => match eye {
                Eye::Trainer | Eye::Strength => &[
                    (
                        "is grinding through rehab alone most mornings",
                        "you were grinding through rehab alone most mornings",
                    ),
                    ("is down about how slow it's coming back", "you were down about how slow it was coming back"),
                ],
                _ => {
                    &[("watches practice from the side, on his own", "you watched practice from the side, on your own")]
                }
            },
        },
        Sort::Football => match c {
            Cause::FirstStart => &[
                (
                    "stayed late to get extra work before his first start",
                    "you stayed late to get extra work before your first start",
                ),
                (
                    "is getting his first start and can't stop talking about it",
                    "you were getting your first start and couldn't stop talking about it",
                ),
            ],
            Cause::Scholarship => &[(
                "still can't stop smiling about his scholarship",
                "you still couldn't stop smiling about your scholarship",
            )],
            Cause::Mood(Reason::Benched) => &[
                ("has been sulking since he lost the job", "you had been sulking since you lost the job"),
                (
                    "went through practice with his head down after losing his spot",
                    "you went through practice with your head down after losing your spot",
                ),
            ],
            Cause::Mood(Reason::JobWon) => &[
                (
                    "has been first on the field since his snaps went up",
                    "you had been first on the field since your snaps went up",
                ),
                (
                    "is practicing like a man who means to keep the bigger role",
                    "you were practicing like a man who means to keep the bigger role",
                ),
            ],
            Cause::Mood(Reason::Discipline) => &[(
                "thinks he was treated unfairly and is telling people",
                "you thought you were treated unfairly and were telling people",
            )],
            Cause::Mood(Reason::ArrestShame) => {
                &[("has kept his head down since the arrest", "you had kept your head down since the arrest")]
            }
            Cause::Mood(Reason::ArrestAnger) => &[(
                "has been snapping at everyone since the arrest",
                "you had been snapping at everyone since the arrest",
            )],
            _ => &[("has been off since last week", "you had been off since the week before")],
        },
        Sort::News => match c {
            Cause::Life(Event::Birth) => &[("became a father", "you became a father")],
            Cause::Life(Event::Wedding) => &[("just got married", "you had just got married")],
            Cause::Life(Event::Graduation) => &[("finished his degree", "you finished your degree")],
            Cause::Life(Event::Community) => {
                &[("is starting a youth camp back home", "you were starting a youth camp back home")]
            }
            Cause::Mood(Reason::Praise) => &[(
                "is walking taller since you singled him out",
                "you were walking taller since the coach singled you out",
            )],
            Cause::Mood(Reason::PromiseKept) => &[(
                "is telling people you kept your word to him",
                "you were telling people the coach kept his word to you",
            )],
            _ => &[("is in a good place", "you were in a good place")],
        },
    }
}

/// What a session he skipped looks like to this eye.
fn skipping(m: Miss, eye: Eye) -> &'static [Said] {
    match m {
        Miss::Away { lift: true, excused: true, .. } if eye == Eye::Strength => &[(
            "missed the 6 AM lift, he let the staff know ahead",
            "you missed the 6 AM lift and had let the staff know",
        )],
        Miss::Away { lift: true, excused: true, .. } => {
            &[("wasn't at the lift, the staff knew he'd be out", "you weren't at the lift and the staff knew")]
        }
        Miss::Away { lift: true, .. } if eye == Eye::Strength => {
            &[("missed the 6 AM lift with no excuse", "you missed the 6 AM lift and had no excuse")]
        }
        Miss::Away { lift: true, .. } => {
            &[("wasn't at the lift and nobody heard from him", "you weren't at the lift and told nobody")]
        }
        Miss::Away { .. } => &[("wasn't in his position meeting", "you weren't in your position meeting")],
        Miss::School(Cut::Week) => &[("hasn't been to class all week", "you hadn't been to class all week")],
        Miss::School(Cut::Both) => &[("skipped class and his study hall", "you skipped class and your study hall")],
        Miss::School(Cut::Class) => &[("skipped class", "you skipped class")],
        Miss::School(Cut::Hall) => &[("missed his study hall", "you missed your study hall")],
        Miss::Late => &[("was late to the lift", "you were late to the lift")],
        Miss::Loose => {
            &[("went through the motions in the weight room", "you went through the motions in the weight room")]
        }
    }
}

/// The same with something behind it in his life: only that he wasn't
/// there. The rest comes out by talking.
fn skipping_quietly(m: Miss, eye: Eye) -> &'static [Said] {
    match m {
        Miss::Away { lift: true, .. } if eye == Eye::Strength => {
            &[("missed the 6 AM lift", "you missed the 6 AM lift")]
        }
        Miss::Away { lift: true, .. } => &[("wasn't at the lift", "you weren't at the lift")],
        _ => skipping(m, eye),
    }
}

/// How a session he skipped looks from here to this eye, or None when he
/// wouldn't know: the strength coach has the weight room's list wherever he
/// is, his position coach the meeting's, you see who isn't at a lift you
/// are at, and the academic adviser, or a teacher at a high school, has who
/// wasn't in class.
fn skipped_at(m: Miss, eye: Eye, here: Place) -> Option<Miss> {
    let lifts = matches!(here, Place::WeightRoom | Place::MorningLifts | Place::AfterSchoolLift | Place::EarlyFilm);
    if let Miss::School(_) = m {
        return matches!(eye, Eye::Adviser | Eye::Teacher).then_some(m);
    }
    let lift = !matches!(m, Miss::Away { lift: false, .. });
    match (eye, m) {
        (Eye::Strength, _) if lift => Some(m),
        (Eye::You | Eye::Coach, _) if lift && lifts => Some(m),
        (Eye::Coach, Miss::Away { room: true, excused, .. }) => Some(Miss::Away { lift: false, room: true, excused }),
        _ => None,
    }
}

/// The sign one roll picks.
fn sign(all: &[Said], k: u64) -> Said {
    all[(k % all.len() as u64) as usize]
}

/// Today's chance a fact comes up at all: fresh in its first week, then
/// less (a birthday only on the day, so always).
fn today_chance(c: Cause, since: Date, today: Date) -> f64 {
    match c {
        // A birthday only on the day; a drop-by's week and day are rolled
        // already (`drop_by`).
        Cause::Birthday | Cause::DropBy => 1.0,
        Cause::Grades | Cause::Hurt => STALE * 0.5,
        Cause::Skipped(_) => SKIPPED,
        _ if since.days_to(today) <= 7 => FRESH,
        _ => STALE,
    }
}

/// Your stop at section `s` today: where you are, who is around and up to
/// three moments. None without a seat.
pub fn at(w: &World, s: usize) -> Option<Here> {
    let team = Team::seat(w)?;
    let today = w.local_now().date;
    let places = day(w);
    let here = places[s.min(5)];
    let roster = team.roster(w);
    let captains = super::takeover::captains_of(w, team);
    let me = w.career.as_ref().map(|c| c.coach);
    let ids: BTreeSet<u32> = roster.iter().map(|&i| w.people[i].player.id).collect();
    let mine = Mine::of(w, &ids);
    let advised = places.iter().any(|p| p.eyes().iter().any(|e| matches!(e, Eye::Adviser | Eye::Teacher)));
    let mut moments: Vec<(f64, Moment)> = Vec::new();
    for &i in &roster {
        let id = w.people[i].player.id;
        let trusts_you = me.is_some_and(|c| bonds::step_with(w, id, Some(c)) >= bonds::Step::TrustsYou);
        let close = bonds::close(w, id, me) as f64;
        let checked = w.folk.checks.last.get(&id) == Some(&(today, s as u8));
        // His last one-on-one or check-in with you (lane CD3: you were
        // there for what began before it).
        let talked = w.folk.bonds.talked.get(&id).copied();
        let mut fs = facts(w, i, today, &mine);
        if drop_by(w, i, today, close) {
            fs.push((Cause::DropBy, today));
        }
        // A lift, a meeting or a class he skipped today, by the record, and
        // the freshest thing in his life that may be behind it.
        let mut all: Vec<(Cause, Date, Option<Miss>)> = fs.into_iter().map(|(c, since)| (c, since, None)).collect();
        let class = classes::cut_on(&w.people[i], today).filter(|_| advised).map(Miss::School);
        for m in w.training.missed_on(id, today).into_iter().chain(class) {
            let free = |x: &usize| all[*x].0.sort() == Sort::Personal && all[*x].2.is_none();
            let behind = (0..all.len()).filter(free).max_by_key(|&x| (all[x].1, x));
            match behind {
                Some(x) => all[x].2 = Some(m),
                None => all.push((Cause::Skipped(m), today, Some(m))),
            }
        }
        for (c, since, miss) in all {
            let k = (today.0 as u64) << 40 ^ (id as u64) << 12 ^ c.code();
            // Does it come up today, and where?
            let comes = match (c, miss) {
                // One class is every student's; a run of them is a call.
                (Cause::Skipped(Miss::School(_)), _) => CLASS_CUT * f64::from(classes::lately_cut(&w.people[i], today)),
                (Cause::Skipped(_), _) if w.training.skips_before(id, today) => AGAIN,
                (Cause::Skipped(_), _) => SKIPPED,
                (_, Some(_)) => 1.0,
                _ => today_chance(c, since, today),
            };
            if roll(w, 0xB01D_0001, k) >= comes {
                continue;
            }
            // A drop-by comes to your door himself: wherever you have one
            // today.
            let door = c == Cause::DropBy;
            let sees = |e: Eye, at: Place| match miss {
                Some(m) => skipped_at(m, e, at).is_some(),
                None => c.seen_by(e) && (e != Eye::Himself || trusts_you),
            };
            let can: Vec<usize> = (0..6)
                .filter(|&x| {
                    if door { places[x].door().is_some() } else { places[x].eyes().iter().any(|&e| sees(e, places[x])) }
                })
                .collect();
            if can.is_empty() {
                continue;
            }
            let at = can[(roll(w, 0xB01D_0002, k) * can.len() as f64) as usize % can.len()];
            if at != s {
                continue;
            }
            let name = super::player_link(w, i);
            if door {
                let door = here.door().unwrap_or("office");
                let sign = drop_by_sign(&name, door, roll(w, 0xB01D_0006, k));
                let m = Moment {
                    id,
                    who: i,
                    cause: c,
                    since,
                    eye: Eye::Himself,
                    by: None,
                    sign,
                    did: format!("you came by the coach's {door} just to talk"),
                    good: true,
                    hard: false,
                    trusts_you,
                    checked,
                    skipped: false,
                    yours: false,
                };
                moments.push((1.0 + roll(w, 0xB01D_0005, k) * 0.01, m));
                continue;
            }
            // Who notices it there, and does the sign reach you?
            let eyes: Vec<Eye> = here.eyes().iter().copied().filter(|&e| sees(e, here)).collect();
            let e = eyes[(roll(w, 0xB01D_0003, k) * eyes.len() as f64) as usize % eyes.len()];
            let (by, chance) = if e == Eye::Himself {
                // He tells you himself, rarely: more the closer he is.
                (None, (TEXTS * (0.5 + close)).min(1.0) * (0.6 + 0.4 * open01(w, i)))
            } else {
                let Some(sr) = seer(w, i, e, &captains) else { continue };
                (sr.name, sign_chance(sr.read, open01(w, i)))
            };
            if roll(w, 0xB01D_0004, k) >= chance {
                continue;
            }
            let (sign, did) = if c == Cause::Birthday {
                let years = today.parts().0 - w.people[i].born.parts().0;
                (format!("{name} turns {years} today."), format!("you turned {years}"))
            } else {
                let all = match miss.and_then(|m| skipped_at(m, e, here)) {
                    Some(m) if matches!(c, Cause::Skipped(_)) => skipping(m, e),
                    Some(m) => skipping_quietly(m, e),
                    None => sayings(c, e),
                };
                let (his, yours) = sign(all, (roll(w, 0xB01D_0006, k) * 1e6) as u64);
                (format!("{name} {his}."), yours.to_string())
            };
            let m = Moment {
                id,
                who: i,
                cause: c,
                since,
                eye: e,
                by,
                sign,
                did,
                good: c.good(),
                hard: hard(c),
                trusts_you,
                checked,
                skipped: matches!(miss, Some(Miss::Away { lift: true, excused: false, .. })),
                yours: hard(c) && trusts_you && !checked && talked.is_none_or(|t| t < since),
            };
            // Hard first, then the freshest; a session skipped for no reason
            // your people know of after what is going on in a man's life.
            let first = match c {
                _ if m.hard => 2.0,
                Cause::Skipped(_) => 0.5,
                _ => 1.0,
            };
            let weight = first - since.days_to(today) as f64 / 365.0 + roll(w, 0xB01D_0005, k) * 0.01;
            moments.push((weight, m));
        }
    }
    moments.sort_by(|a, b| b.0.same_cmp(&a.0));
    let moments: Vec<Moment> = moments.into_iter().take(MOST).map(|x| x.1).collect();
    Some(Here { section: s, place: here, words: here.words(), around: around(w, here), moments })
}

/// He comes by your door this week (lane CD2, item 7): weekly odds
/// `DROP_BY` × his openness (`bonds::openness_of`, 0.6-1.4) × min(1,
/// closeness / `DROP_BY_CLOSE`), on a day of the week rolled for him; true
/// on that day. Keyed on the week and the man, so it never changes.
pub fn drop_by(w: &World, i: usize, today: Date, close: f64) -> bool {
    if close <= 0.0 {
        return false;
    }
    let p = &w.people[i];
    let monday = today.on_or_before(crate::calendar::Weekday::Mon);
    let k = (monday.0 as u64) << 32 ^ p.player.id as u64;
    let odds = DROP_BY * bonds::openness_of(w, p) as f64 * (close / DROP_BY_CLOSE).min(1.0);
    if roll(w, 0xB01D_0010, k) >= odds {
        return false;
    }
    let day = ((roll(w, 0xB01D_0011, k) * 7.0) as i32).min(6);
    monday.add(day) == today
}

/// What a drop-by looks like: something ordinary, at your door.
fn drop_by_sign(name: &str, door: &str, r: f64) -> String {
    let says = [
        format!("knocks on your open {door} door, just to talk"),
        format!("stops by your {door} to say hi and ends up staying a while"),
        format!("drops by your {door} with nothing in particular on his mind"),
        format!("comes by your {door} with a question and stays to talk"),
    ];
    format!("{name} {}.", says[((r * says.len() as f64) as usize).min(says.len() - 1)])
}

/// Your stop now.
pub fn now(w: &World) -> Option<Here> {
    at(w, w.section())
}

/// Who is around a place, in words, for the card.
fn around(w: &World, place: Place) -> Vec<String> {
    let mut v = Vec::new();
    for &e in place.eyes() {
        match e {
            Eye::Strength | Eye::Adviser | Eye::Trainer => {
                if let Some((name, _)) = support_head(w, e) {
                    let title = match e {
                        Eye::Strength => "Strength coach",
                        Eye::Adviser => "Academic adviser",
                        _ => "Head trainer",
                    };
                    v.push(format!("{title} {name}"));
                }
            }
            Eye::Coach => v.push("your position coaches".into()),
            Eye::Captain => v.push("your captains".into()),
            Eye::Friend => v.push("the players".into()),
            Eye::Teacher => v.push("the teachers".into()),
            Eye::Family => v.push("the parents".into()),
            Eye::Himself => v.push("texts from the men close to you".into()),
            Eye::You => {}
        }
    }
    v.dedup();
    v
}
