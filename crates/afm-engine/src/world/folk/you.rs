//! Your own life (coach life lane CL1, `docs/design/coach-life.md`; Cain,
//! 2026-12-05: "agree on all"): you as a person.
//!
//! - Three readings of you: stress (the job, losing, the hot seat), energy
//!   (the hours you work against the rest you get) and home (how things are
//!   with the people you live with, on the household's mood).
//! - Your evenings as one pool: each night you are at home, at the office,
//!   on the road or with the team. The hours you work set the week's late
//!   nights, and your staff can take a night's work off you
//!   (`home_tonight`) for five hours of the week's film.
//! - The weekly health roll on topic 13's rules, for you too: a few days
//!   off, weeks of leave with your staff's best man coaching the games, and
//!   your doctor pushing you to step down. Your health never ends your
//!   career: only you do (Cain, 2026-10-19).
//!
//! - Home reaches work (lane CL5): a good home takes stress off faster
//!   and gives the nights at home more of your energy back, a strained one
//!   the opposite and weighs on you itself (`home_pull`; living alone, a
//!   week's dates do half of that by how she feels, `dating_pull`); weeks
//!   run down can send you home worn out, the one exhaustion roll
//!   (`worn_roll`, which took in the film room's own); being run down
//!   and having the job on your mind tire your eye on film and on the road
//!   (`run_down`, `on_your_mind`, read by `scouting/film/time.rs`,
//!   `tiredness`); and the stress you carry over the weeks, not one bad
//!   week, builds toward a health scare and leave (`built_stress`).
//!
//! - The You page (lane CS1) reads it all and moves nothing: why your
//!   stress settles where it does (`stress_why`), your nights ahead as they
//!   stand (`ahead`) and where the week as it stands would leave your
//!   readings (`week_ahead`, Sunday night's own step, `turn`).
//!
//! Nothing here reads or moves your coach's ratings: Cain designs those
//! himself. The people you live with are lane CL2. Every size here is
//! Claude's, proposed, not confirmed.

use crate::calendar::{Date, Level, Loudness, Weekday};
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::plans::{self, Next};
use crate::world::scouting::film::time::monday;
use crate::world::scouting::own::TripKind;

use super::Team;
use super::scene::{self, Kind, PickKind, Scene};

/// Hours a week in the building with no late nights: a week past them
/// puts a late night at the office for every `NIGHT_HOURS` more.
pub const OFFICE_FREE: f32 = 55.0;
/// A late night at the office, and what a night your staff takes off you
/// costs the week (its film hours).
pub const NIGHT_HOURS: f32 = 5.0;
/// The nights kept, in days (the last four weeks).
const KEEP_NIGHTS: i32 = 28;
/// The weeks kept (three years).
const KEEP_WEEKS: usize = 156;
/// The scene marker of your doctor's push (`Scene::a` of a family scene).
pub(crate) const PUSH: u64 = 0x4EA1_7400;
/// Why you left a job you stepped away from for your health.
pub const STEPPED_AWAY: &str = "stepped away for health reasons";
/// A rested man's energy (where your readings start): below it you are
/// run down (lane CL5).
pub const RESTED: f32 = 0.85;
/// Stress past this is on your mind at work (lane CL5): it reaches your
/// eye, fully at `MIND_FULL`.
pub const MIND_FROM: f32 = 0.5;
pub const MIND_FULL: f32 = 0.9;
/// The weeks of stress the health roll reads (lane CL5): about a season's
/// worth, so a long hard stretch builds toward a scare and one bad week
/// doesn't.
pub const BUILT_WEEKS: usize = 12;
/// How home reaches your stress (lane CL5): a good home takes stress off up
/// to this much faster (and a strained one this much slower), and a
/// strained home adds up to `HOME_WEIGHS` to where your stress settles.
pub const HOME_EASES: f32 = 0.5;
pub const HOME_WEIGHS: f32 = 0.06;
/// How home reaches your energy (lane CL5): a night at home gives up to
/// this much more of it back in a good home (and less in a strained one).
pub const HOME_RESTS: f32 = 0.4;
/// Run down past this (lane CL5), the Friday roll can send you home worn
/// out, at `WORN_RATE` x how far past it a week; `WORN_DAYS` at home.
pub const WORN_FROM: f32 = 0.6;
pub const WORN_RATE: f64 = 0.5;
pub const WORN_DAYS: i32 = 4;

/// Where one of your nights went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Night {
    /// At home.
    Home,
    /// At home: your staff took the night's work (`home_tonight`).
    Freed,
    /// A day off: your week off, the NFL's summer break, a holiday.
    Off,
    /// At home, resting on your doctor's orders or after wearing yourself
    /// out.
    Resting,
    /// At home, with no job to go to.
    Between,
    /// Late at the office.
    Office,
    /// On the road: your recruiting days, a trip of yours, the combine.
    Road,
    /// With the team: camp, the hotel the night before a game.
    Team,
    /// Your game.
    Game,
    /// Out on a date (lane CL3, `dating`).
    Date,
}

impl Night {
    /// A night at home.
    pub fn home(self) -> bool {
        matches!(self, Night::Home | Night::Freed | Night::Off | Night::Resting | Night::Between)
    }

    /// A night away from the job: at home, or out on a date.
    pub fn rest(self) -> bool {
        self.home() || self == Night::Date
    }

    pub fn words(self) -> &'static str {
        match self {
            Night::Home => "At home",
            Night::Freed => "At home: your staff has the night's work",
            Night::Off => "A night off",
            Night::Resting => "Resting at home",
            Night::Between => "At home, no team to run",
            Night::Office => "Late at the office",
            Night::Road => "On the road",
            Night::Team => "With the team",
            Night::Game => "Game night",
            Night::Date => "Out on a date",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Night::Home => "home",
            Night::Freed => "freed",
            Night::Off => "off",
            Night::Resting => "resting",
            Night::Between => "between",
            Night::Office => "office",
            Night::Road => "road",
            Night::Team => "team",
            Night::Game => "game",
            Night::Date => "date",
        }
    }
}

/// One week of your life, as it turned on Sunday night.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Week {
    pub monday: Date,
    /// Nights at home, at the office, on the road and with the team (games
    /// included).
    pub home: u8,
    pub office: u8,
    pub road: u8,
    pub team: u8,
    /// Nights out on a date (lane CL3).
    #[serde(default)]
    pub out: u8,
    /// Hours in the building.
    pub hours: f32,
    /// The readings as the week ended.
    pub stress: f32,
    pub energy: f32,
    pub at_home: f32,
}

/// A health episode of yours.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Episode {
    pub date: Date,
    /// 0 a few days off, 1 weeks of leave, 2 your doctor's warning, 3 sent
    /// home worn out (lane CL5, `WORN`).
    pub kind: u8,
    /// What happened, in your inbox's words.
    pub what: String,
    /// Back at work on this day.
    pub back: Date,
    /// What you told your doctor (a warning): "rest", "coach", "step down",
    /// or "none" when you never answered.
    #[serde(default)]
    pub answer: Option<String>,
}

/// Out on your doctor's orders.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Out {
    pub from: Date,
    /// Back at work on this day.
    pub back: Date,
    /// The job you were out from (none between jobs).
    pub employer: Option<Employer>,
    /// Out for your family, not your health (lane CL4): a baby you gave
    /// birth to, a loss.
    #[serde(default)]
    pub family: bool,
}

/// You as a person (`Career::life`). A career from before this lane loads
/// it empty and sets the readings on its first night.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Life {
    /// The readings are set.
    pub set: bool,
    /// 0-1: how much the job weighs on you.
    pub stress: f32,
    /// 0-1: what you have left.
    pub energy: f32,
    /// 0-1: how things are at home.
    pub home: f32,
    /// Tonight as the morning planned it: the day, the night, and whether
    /// the day fixed it (a game, the hotel, a trip) or your hours did.
    pub plan: Option<(Date, Night, bool)>,
    /// The nights, oldest first (the last four weeks).
    pub nights: Vec<(Date, Night)>,
    /// The nights your staff took off you (this week and last).
    pub freed: Vec<Date>,
    /// Each week as it turned, oldest first (the newest three years).
    pub weeks: Vec<Week>,
    /// Your team's season record at the last week's turn (wins, losses).
    pub record: (u32, u32),
    /// Your health, oldest first.
    pub health: Vec<Episode>,
    /// Out on your doctor's orders.
    pub out: Option<Out>,
    /// The last time home told you you'd been away.
    pub missed: Option<Date>,
}

// ---------------------------------------------------------------------------
// Reading you.

fn life(w: &World) -> Option<&Life> {
    w.career.as_ref().map(|c| &c.life)
}

/// Your three readings (stress, energy, home), once they are set.
pub fn readings(w: &World) -> Option<(f32, f32, f32)> {
    life(w).filter(|l| l.set).map(|l| (l.stress, l.energy, l.home))
}

/// Out on your doctor's orders today.
pub fn out_now(w: &World) -> Option<Out> {
    out_on(w, w.today)
}

/// Out on your doctor's orders on day `d`.
pub(crate) fn out_on(w: &World, d: Date) -> Option<Out> {
    life(w)?.out.filter(|o| d >= o.from && d < o.back)
}

/// You can't do the job's duties on day `d`: out on your doctor's orders, or
/// barred by your own suspension (`sitting::barred`). Your acting head coach
/// has what was yours.
pub(crate) fn off_duty(w: &World, d: Date) -> bool {
    out_on(w, d).is_some() || crate::world::infractions::sitting::barred(w, d)
}

/// Coach `c` is out on his doctor's orders today: you (lane CL1), or an AI
/// coach on leave on the same rules (lane CL7, `coach_life::out`).
pub(crate) fn away(w: &World, c: usize) -> bool {
    if w.career.as_ref().is_some_and(|k| k.coach == c) { out_now(w).is_some() } else { super::coach_life::out(w, c) }
}

/// The head coach who runs a team's game: `head`, unless he is out on his
/// doctor's orders (you, or an AI coach since lane CL7), when his staff's
/// best man coaches it (at a college the interim's pick, at an NFL club the
/// better-regarded coordinator, at another league's club the coordinator; a
/// high school's staff coaches it without a head).
pub(crate) fn head_for(w: &World, e: Employer, head: Option<usize>) -> Option<usize> {
    match head {
        Some(h) if away(w, h) => stand_in(w, e),
        h => h,
    }
}

/// A staff's best man, who coaches the games while its head coach is out
/// (none of them out himself).
pub(crate) fn stand_in(w: &World, e: Employer) -> Option<usize> {
    match e {
        Employer::College(p) => crate::world::staff::interim(w, p),
        Employer::Nfl(t) => super::takeover::nfl_coordinator(w, t),
        Employer::Other(f) => {
            w.others.teams.get(f).and_then(|t| [t.oc, t.dc].into_iter().flatten().find(|&c| !away(w, c)))
        }
        Employer::HighSchool(_) => None,
    }
}

/// Who coaches your team's games while you're out: your staff's best man
/// (none at a high school, where the staff coaches it, or when you aren't
/// the head coach). The You page names him (lane CS1).
pub fn your_stand_in(w: &World) -> Option<usize> {
    let me = w.career.as_ref()?.coach;
    let job = w.coaches[me].job.filter(|j| j.role == Role::HeadCoach)?;
    stand_in(w, job.employer)
}

/// Someone lives with you: your spouse, or a child 18 or under who is home
/// with you all or half the time (your people, lane CL2).
pub fn lives_with(w: &World) -> bool {
    super::your_people::lives_with(w)
}

/// How home reaches work (lane CL5), -1 to 1: 0 at a home reading of 0.5,
/// 1 at the best, -1 at the worst. Nobody at home: 0 (the household's mood
/// is only yours to carry when someone shares it).
pub fn home_pull(home: f32, alone: bool) -> f32 {
    if alone { 0.0 } else { ((home - 0.5) * 2.0).clamp(-1.0, 1.0) }
}

/// What a week's dates do for you living alone (lane CL5), half of what a
/// home can: -0.5 to 0.5 by how she feels about it (0 at 0.55, between
/// where she'd stop at a second date and where she ends it, and where it is
/// going well). Nobody you're seeing: 0.
fn dating_pull(w: &World) -> f32 {
    super::dating::seeing(w).map_or(0.0, |s| DATE_PULL * ((s.feel - 0.55) / 0.3).clamp(-1.0, 1.0))
}

/// How much of a home's pull a week of dates has (lane CL5).
pub const DATE_PULL: f32 = 0.5;

/// How run down you are, 0-1 (lane CL5): 0 at a rested man's energy or
/// more, 1 with none left. Nothing before your readings are set.
pub fn run_down(w: &World) -> f32 {
    readings(w).map_or(0.0, |(_, e, _)| ((RESTED - e) / RESTED).clamp(0.0, 1.0))
}

/// How much the job is on your mind at work, 0-1 (lane CL5): nothing up to
/// a stress of `MIND_FROM`, all of it from `MIND_FULL`.
pub fn on_your_mind(w: &World) -> f32 {
    readings(w).map_or(0.0, |(s, ..)| ((s - MIND_FROM) / (MIND_FULL - MIND_FROM)).clamp(0.0, 1.0))
}

/// The stress you have carried (lane CL5): the readings of the last
/// `BUILT_WEEKS` weeks as they ended and today's, averaged. What the health
/// roll reads: a season of it builds toward a scare, one bad week doesn't.
pub fn built_stress(w: &World) -> f32 {
    let Some(l) = life(w).filter(|l| l.set) else { return 0.0 };
    let past: Vec<f32> = l.weeks.iter().rev().take(BUILT_WEEKS).map(|x| x.stress).collect();
    (past.iter().sum::<f32>() + l.stress) / (past.len() + 1) as f32
}

pub fn stress_words(s: f32) -> &'static str {
    match s {
        s if s >= 0.75 => "Carrying too much",
        s if s >= 0.55 => "Under strain",
        s if s >= 0.35 => "The job's usual weight",
        s if s >= 0.2 => "Even",
        _ => "At ease",
    }
}

pub fn energy_words(e: f32) -> &'static str {
    match e {
        e if e >= 0.8 => "Fresh",
        e if e >= 0.6 => "Holding up",
        e if e >= 0.4 => "Worn down",
        e if e >= 0.2 => "Running on empty",
        _ => "Spent",
    }
}

pub fn home_words(h: f32, alone: bool) -> &'static str {
    if alone {
        return match h {
            h if h >= 0.55 => "You live alone, and it suits you here",
            h if h >= 0.35 => "You live alone",
            _ => "You live alone, and it's lonely here",
        };
    }
    match h {
        h if h >= 0.75 => "Good at home",
        h if h >= 0.55 => "Fine at home",
        h if h >= 0.4 => "Missing you at home",
        h if h >= 0.25 => "Strained at home",
        _ => "Hard at home",
    }
}

// ---------------------------------------------------------------------------
// The evening pool.

/// Your level and team's upcoming games, read once for a day's nights.
struct Days {
    level: Option<Level>,
    games: Vec<Next>,
}

impl Days {
    fn of(w: &World) -> Days {
        Days { level: w.seat_team().map(|x| x.0), games: plans::upcoming(w) }
    }
}

/// A night the day fixes, whatever your hours: out or resting, between
/// jobs, your game, the hotel the night before, camp, the road, a night
/// off. None when your hours decide it.
fn fixed(w: &World, d: Date, days: &Days) -> Option<Night> {
    if out_on(w, d).is_some() {
        return Some(Night::Resting);
    }
    let me = w.career.as_ref()?.coach;
    if w.coaches[me].job.is_none() {
        return Some(Night::Between);
    }
    let level = days.level?;
    if let Some(g) = days.games.iter().find(|g| g.date == d) {
        // Home by evening only after a home day game (before 4 PM Eastern).
        let day_game = g.home && w.seat_kickoff(d).is_some_and(|k| k.minute < 16 * 60);
        return Some(if day_game { Night::Home } else { Night::Game });
    }
    // A college or pro team sleeps in a hotel the night before every game;
    // a high school team sleeps at home.
    if level != Level::HighSchool && days.games.iter().any(|g| g.date == d.add(1)) {
        return Some(Night::Team);
    }
    // Your life's own nights (lane CL4): the wedding and the honeymoon, a
    // birth, a funeral, a trip home to a parent in the hospital.
    if let Some(n) = super::life_events::fixed_night(w, d) {
        return Some(n);
    }
    // Sent home to rest after wearing yourself out in the film room.
    if w.scouting.film.rest_until.is_some_and(|x| d < x) && !w.sandbox(crate::world::sandbox::Switch::FreshEye) {
        return Some(Night::Resting);
    }
    let dt = &w.dates;
    // Camp: a college's first two weeks of fall camp, an NFL club's from
    // the veterans' report to the first preseason game.
    let camp = match level {
        Level::College => d >= dt.fall_camp && d < dt.fall_camp.add(14),
        Level::Nfl => d >= dt.veterans_report && d < dt.preseason[0],
        _ => false,
    };
    if camp {
        return Some(Night::Team);
    }
    if road(w, d, level, me) {
        return Some(Night::Road);
    }
    let ground_off = level == Level::College && w.ground.week.off.is_some_and(|(a, b)| d >= a && d <= b);
    let summer = level == Level::Nfl && d >= dt.summer_break.0 && d <= dt.summer_break.1;
    if ground_off || summer || d == dt.thanksgiving || d == dt.christmas {
        return Some(Night::Off);
    }
    None
}

/// No game, trip, camp, hotel, holiday or doctor's orders takes the night:
/// a night a date can go on (lane CL3).
pub(crate) fn free_night(w: &World, d: Date) -> bool {
    fixed(w, d, &Days::of(w)).is_none()
}

/// A night on the road: your recruiting day that goes on to the next day or
/// flies, a trip of yours to a game, a pro day, a workout or a college, the combine
/// week, the team camp you took your high school to.
fn road(w: &World, d: Date, level: Level, me: usize) -> bool {
    let wk = &w.ground.week;
    if level == Level::College
        && let Some(m) = wk.monday
    {
        let k = m.days_to(d);
        if (0..7).contains(&k)
            && wk.roads.iter().any(|r| {
                r.man as usize == me && r.days & (1 << k) != 0 && (r.flight || (k < 6 && r.days & (1 << (k + 1)) != 0))
            })
        {
            return true;
        }
    }
    let trip = w.scouting.own.trips.iter().any(|t| {
        t.date == d
            && t.sent.is_none()
            && matches!(t.kind, TripKind::Game | TripKind::AllStar | TripKind::ProDay | TripKind::Workout)
    });
    let combine = level == Level::Nfl && d >= w.dates.combine_start && d < w.dates.combine_end;
    let camp = w.scouting.film.there.team_camps.iter().any(|x| x.0 == d);
    trip || combine || camp || level == Level::Nfl && crate::world::scouting::schools::away(w, d)
}

/// The week's hours in the building as you work it: your work level, the
/// hours you host past what a week carries, less the nights your staff took
/// off you.
pub fn week_hours(w: &World, mon: Date) -> f32 {
    (base_hours(w, mon) - date_hours(w, mon)).max(0.0)
}

/// The week's hours before its date nights.
fn base_hours(w: &World, mon: Date) -> f32 {
    let work = crate::world::scouting::film::time::week_work(w).hours();
    work + crate::world::ground::week::booked_over(w, mon) - staff_hours(w, mon)
}

/// The film hours the nights your staff took off you and your date nights
/// cost the week of `mon` (the one ledger: `scouting::film::time`).
pub fn freed_hours(w: &World, mon: Date) -> f32 {
    staff_hours(w, mon) + date_hours(w, mon)
}

fn staff_hours(w: &World, mon: Date) -> f32 {
    life(w).map_or(0.0, |l| l.freed.iter().filter(|&&d| monday(d) == mon).count() as f32 * NIGHT_HOURS)
}

/// A date in the week of `d` takes one of its late nights: the week owes
/// late nights (lane CL3).
pub fn date_costs(w: &World, d: Date) -> bool {
    office_nights(base_hours(w, monday(d))) > 0
}

/// What the week's date nights cost: a late night's hours each, in a week
/// that owes late nights; nothing in a light week.
fn date_hours(w: &World, mon: Date) -> f32 {
    if !date_costs(w, mon) {
        return 0.0;
    }
    super::dating::date_nights(w, mon) as f32 * NIGHT_HOURS
}

/// Late nights at the office the week's hours make.
pub fn office_nights(hours: f32) -> u32 {
    ((hours - OFFICE_FREE) / NIGHT_HOURS).round().clamp(0.0, 7.0) as u32
}

/// The order a week takes its late nights in: the game plan's nights first
/// (Sunday to Wednesday), then Thursday, Saturday and Friday.
const LATE_ORDER: [Weekday; 7] =
    [Weekday::Mon, Weekday::Tue, Weekday::Wed, Weekday::Sun, Weekday::Thu, Weekday::Sat, Weekday::Fri];

/// A night your hours decide: late at the office while the week still owes
/// late nights and this is the next one it takes, else at home.
fn by_hours(w: &World, d: Date, days: &Days) -> Night {
    let mon = monday(d);
    let want = office_nights(week_hours(w, mon));
    let spent = life(w)
        .map_or(0, |l| l.nights.iter().filter(|(x, n)| *x >= mon && *x < d && *n == Night::Office).count() as u32);
    let mut left = want.saturating_sub(spent);
    let freed = |x: Date| {
        life(w).is_some_and(|l| l.freed.contains(&x))
            || super::dating::date_tonight(w, x)
            || super::life_events::anniversary_night(w, x)
    };
    for wd in LATE_ORDER {
        if left == 0 {
            break;
        }
        let x = mon.add(wd as i32 - Weekday::Mon as i32);
        if x < d || freed(x) || fixed(w, x, days).is_some() {
            continue;
        }
        if x == d {
            return Night::Office;
        }
        left -= 1;
    }
    Night::Home
}

/// A night as the day stands: fixed by the day, freed by your staff, or
/// set by your hours. The bool: the day fixed it.
fn night_of(w: &World, d: Date, days: &Days) -> (Night, bool) {
    if let Some(n) = fixed(w, d, days) {
        return (n, true);
    }
    if life(w).is_some_and(|l| l.freed.contains(&d)) {
        return (Night::Freed, false);
    }
    // A date planned or kept tonight (lane CL3).
    if super::dating::date_tonight(w, d) || super::life_events::anniversary_night(w, d) {
        return (Night::Date, false);
    }
    (by_hours(w, d, days), false)
}

/// Where tonight goes, as it stands now.
pub fn tonight(w: &World) -> Night {
    let d = w.today;
    if out_on(w, d).is_some() {
        return Night::Resting;
    }
    match life(w).and_then(|l| l.plan) {
        Some((x, n, true)) if x == d => n,
        _ => night_of(w, d, &Days::of(w)).0,
    }
}

/// Your nights from today to Sunday, as they stand now.
pub fn this_week(w: &World) -> Vec<(Date, Night)> {
    ahead(w, w.today.days_to(monday(w.today).add(6)) + 1)
}

/// Your nights from today for `n` days, as they stand now (the You page,
/// lane CS1): tonight as it stands, then every night the day fixes or a
/// date or your staff takes, and each week's late nights where the week
/// will take them: what it still owes after the late nights already
/// worked, in its late-night order. A night your hours decide that the
/// week doesn't take is at home. As each day comes, `night_of` gives the
/// same night while the week's hours and its days hold.
pub fn ahead(w: &World, n: i32) -> Vec<(Date, Night)> {
    let d = w.today;
    if n <= 0 {
        return Vec::new();
    }
    let days = Days::of(w);
    let first = tonight(w);
    let end = d.add(n);
    let mut out = vec![(d, first)];
    // Every night but the ones your hours decide.
    let set = |x: Date| {
        fixed(w, x, &days).or_else(|| {
            if life(w).is_some_and(|l| l.freed.contains(&x)) {
                Some(Night::Freed)
            } else if super::dating::date_tonight(w, x) || super::life_events::anniversary_night(w, x) {
                Some(Night::Date)
            } else {
                None
            }
        })
    };
    let mut mon = monday(d);
    while mon < end {
        let from = if mon <= d { d.add(1) } else { mon };
        // The late nights the week still owes: none worked yet in a week to
        // come; this week's worked ones and tonight's off it.
        let spent = if mon <= d {
            let worked = life(w).map_or(0, |l| {
                l.nights.iter().filter(|(x, k)| *x >= mon && *x < d && *k == Night::Office).count() as u32
            });
            worked + u32::from(first == Night::Office)
        } else {
            0
        };
        let mut left = office_nights(week_hours(w, mon)).saturating_sub(spent);
        let week: Vec<(Date, Option<Night>)> =
            (0..7).map(|k| mon.add(k)).filter(|&x| x >= from).map(|x| (x, set(x))).collect();
        let mut late: Vec<Date> = Vec::new();
        for wd in LATE_ORDER {
            if left == 0 {
                break;
            }
            let x = mon.add(wd as i32 - Weekday::Mon as i32);
            if week.iter().any(|&(y, k)| y == x && k.is_none()) {
                late.push(x);
                left -= 1;
            }
        }
        for (x, k) in week {
            if x < end {
                out.push((x, k.unwrap_or(if late.contains(&x) { Night::Office } else { Night::Home })));
            }
        }
        mon = mon.add(7);
    }
    out
}

/// Whether your staff can still take tonight's work off you: a career, the
/// evening not over yet and tonight a late night at the office. The You page's
/// button and Home's strip read it; `home_tonight` says why when it can't.
pub fn can_go_home(w: &World) -> bool {
    w.career.is_some() && w.played <= crate::world::clock::hour::NIGHT && tonight(w) == Night::Office
}

/// Your staff takes tonight's work off you (answer 2: "your staff can take
/// work off you to free nights"): you go home, and the week loses the
/// night's five hours, which come off its film.
pub fn home_tonight(w: &mut World) -> Result<String, String> {
    if w.career.is_none() {
        return Err("Start a career first.".into());
    }
    if w.played > crate::world::clock::hour::NIGHT {
        return Err("Tonight is over: your staff can take a night off you from tomorrow.".into());
    }
    match tonight(w) {
        Night::Office => {}
        Night::Freed => return Err("You're already going home tonight.".into()),
        Night::Road => return Err("You're on the road tonight.".into()),
        Night::Team => return Err("You're with the team tonight.".into()),
        Night::Game => return Err("It's game night.".into()),
        Night::Date => return Err("You're out tonight.".into()),
        _ => return Err("You're home tonight already.".into()),
    }
    let d = w.today;
    if let Some(c) = w.career.as_mut() {
        c.life.freed.push(d);
    }
    Ok(format!("You go home tonight. Your staff takes the night's work: {NIGHT_HOURS:.0} hours off this week's film."))
}

// ---------------------------------------------------------------------------
// The day's steps.

/// 5 AM: back from your leave on its day, and tonight planned.
pub(crate) fn dawn(w: &mut World, d: Date) {
    if w.career.is_none() {
        return;
    }
    let back = life(w).and_then(|l| l.out).filter(|o| o.back <= d);
    if let Some(o) = back {
        if let Some(c) = w.career.as_mut() {
            c.life.out = None;
        }
        // Back to the job you left, not to one you have taken since.
        let me = w.career.as_ref().map(|c| c.coach);
        let same = me.and_then(|c| w.coaches[c].job).map(|j| j.employer) == o.employer;
        if o.employer.is_some() && same {
            let (rule, text) = if o.family {
                ("life: family", "You're back at work this morning.")
            } else {
                ("life: health", "You're back at work. Your doctor cleared you this morning.")
            };
            super::post_mine(w, d, Loudness::Medium, false, rule, text);
        }
    }
    // A date tonight that matters is a scene (lane CL3); the day's life
    // events (lane CL4).
    super::dating::dawn(w, d);
    super::life_events::dawn(w, d);
    // Your family in the program (lane CL6): Thanksgiving, your son.
    super::program_family::dawn(w, d);
    let plan = night_of(w, d, &Days::of(w));
    if let Some(c) = w.career.as_mut() {
        c.life.plan = Some((d, plan.0, plan.1));
    }
}

/// Your job changed today: the night the morning planned was the old job's
/// (or a man's between jobs), so tonight is read again.
pub(crate) fn job_changed(w: &mut World) {
    if let Some(c) = w.career.as_mut() {
        c.life.plan = None;
    }
}

/// 10:30 PM: tonight kept, and on Sunday night the week turns.
pub(crate) fn night(w: &mut World, d: Date) {
    if w.career.is_none() {
        return;
    }
    if !life(w).is_some_and(|l| l.set) {
        set_readings(w, d);
    }
    let n = if out_on(w, d).is_some() {
        Night::Resting
    } else {
        match life(w).and_then(|l| l.plan) {
            Some((x, n, true)) if x == d => n,
            _ => night_of(w, d, &Days::of(w)).0,
        }
    };
    if let Some(c) = w.career.as_mut() {
        let l = &mut c.life;
        l.nights.retain(|x| x.0 != d && x.0.days_to(d) < KEEP_NIGHTS);
        l.nights.push((d, n));
        l.freed.retain(|x| x.days_to(d) < 14);
    }
    // A date kept or lost, someone new (lane CL3).
    super::dating::night(w, d, n);
    super::life_events::night(w, d, n);
    super::program_family::night(w, d);
    if d.weekday() == Weekday::Sun {
        week_turns(w, d);
        super::dating::week(w, d);
        super::life_events::week(w, d);
        super::program_family::week(w, d);
    }
}

/// Friday evening: the weekly health roll.
pub(crate) fn evening(w: &mut World, d: Date) {
    if d.weekday() == Weekday::Fri {
        health_week(w, d);
    }
}

// ---------------------------------------------------------------------------
// The readings.

/// The readings the first time: the job's own weight, a rested coach, the
/// household's mood.
fn set_readings(w: &mut World, d: Date) {
    let stress = target_stress(w, d);
    let Some(c) = w.career.as_mut() else { return };
    let home = c.family.mood;
    let l = &mut c.life;
    l.set = true;
    l.stress = stress;
    l.energy = 0.85;
    l.home = home;
}

/// Your season's record now: the games you led.
fn record(w: &World) -> (u32, u32) {
    let you = w.career.as_ref().map(|c| c.coach);
    Team::seat(w).zip(you).map_or((0, 0), |(t, c)| super::facts::coach_record(w, t, c))
}

/// In season: your team played in the last two weeks or plays in the next
/// two.
fn in_season(w: &World, d: Date, days: &Days) -> bool {
    days.games.first().is_some_and(|g| d.days_to(g.date) <= 14)
        || life(w).is_some_and(|l| l.nights.iter().any(|x| x.1 == Night::Game && x.0.days_to(d) <= 14))
}

/// Where your stress settles: the job's own weight by level and role, more
/// in season, losing, and a boss losing faith or a seat gone hot; half of
/// it while you're out resting. AI coaches' stress settles on the same
/// rule (lane CL7, `coach_life::week`).
fn target_stress(w: &World, d: Date) -> f32 {
    // Out of work: the job hunt.
    let Some(x) = weighs(w, d) else { return 0.3 };
    settles(w, x.job, x.season, x.record, x.faith, x.hot, x.out)
}

/// What your stress settles on, on day `d`: your job, the season, your
/// season's record, your boss's faith going (0-1), a hot seat, out
/// resting. None between jobs.
struct Weighs {
    job: crate::world::coach::Job,
    season: bool,
    record: (u32, u32),
    faith: f32,
    hot: bool,
    out: bool,
}

fn weighs(w: &World, d: Date) -> Option<Weighs> {
    let me = w.career.as_ref()?.coach;
    let job = w.coaches[me].job?;
    let days = Days::of(w);
    let trust = Team::seat(w).map_or(0.55, |t| super::boss::trust(w, t));
    Some(Weighs {
        job,
        season: in_season(w, d, &days),
        record: record(w),
        faith: ((0.55 - trust) / 0.3).clamp(0.0, 1.0),
        hot: crate::world::staff::hot_seat::on(w, me),
        out: out_on(w, d).is_some(),
    })
}

/// Where your stress settles today and what puts it there (the You page,
/// lane CS1): the parts `settles` adds, before your leave halves them, and
/// a strained home's weight on top (lane CL5, `stress_step`). Between
/// jobs, the job hunt's 0.3 alone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StressWhy {
    /// Where it settles: what the week's step moves it toward, home's
    /// weight included.
    pub target: f32,
    /// The job's own weight by level and role.
    pub job: f32,
    /// In season.
    pub season: f32,
    /// Losing.
    pub losing: f32,
    /// Your boss's faith going, or a hot seat (`hot`).
    pub boss: f32,
    pub hot: bool,
    /// A strained home (or, living alone, a week of dates that went badly).
    pub home: f32,
    /// Out resting: half of the job's weight.
    pub out: bool,
    /// Between jobs.
    pub between: bool,
}

pub fn stress_why(w: &World) -> StressWhy {
    let home = HOME_WEIGHS * (-week_pull(w)).max(0.0);
    let Some(x) = weighs(w, w.today) else {
        return StressWhy { target: (0.3 + home).min(0.95), home, between: true, ..StressWhy::default() };
    };
    let (job, season, losing, boss) = settle_parts(w, x.job, x.season, x.record, x.faith, x.hot);
    let settled = settles(w, x.job, x.season, x.record, x.faith, x.hot, x.out);
    StressWhy {
        target: (settled + home).min(0.95),
        job,
        season,
        losing,
        boss,
        hot: x.hot,
        home,
        out: x.out,
        between: false,
    }
}

/// How home reaches work this week (lane CL5), as Sunday night's turn will
/// read it: home as it stands, or, living alone, the week's dates.
fn week_pull(w: &World) -> f32 {
    let Some(l) = life(w).filter(|l| l.set) else { return 0.0 };
    if lives_with(w) {
        return home_pull(l.home, false);
    }
    let mon = monday(w.today);
    let out = l.nights.iter().any(|x| x.0 >= mon && x.1 == Night::Date)
        || ahead(w, w.today.days_to(mon.add(6)) + 1).iter().any(|x| x.1 == Night::Date);
    if out { dating_pull(w) } else { 0.0 }
}

/// A job's own weight on the man in it (lane CL1): the NFL 0.40, the FBS
/// 0.36, the FCS 0.30, the other colleges 0.26, another league 0.30, a high
/// school 0.24.
pub(crate) fn job_weight(w: &World, e: Employer) -> f32 {
    match e {
        Employer::Nfl(_) => 0.40,
        Employer::College(p) => match w.programs[p].division {
            crate::world::data::Division::FBS => 0.36,
            crate::world::data::Division::FCS => 0.30,
            _ => 0.26,
        },
        Employer::Other(_) => 0.30,
        Employer::HighSchool(_) => 0.24,
    }
}

/// How much of the job's weight a role carries: a coordinator 0.75, a
/// position coach 0.55.
pub(crate) fn role_share(r: Role) -> f32 {
    match r {
        Role::HeadCoach => 1.0,
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => 0.75,
        Role::PositionCoach(_) => 0.55,
    }
}

/// Where a coach's stress settles (lane CL1; every coach's since lane CL7):
/// the job's weight by level and role, 0.08 more in season, losing (up to
/// 0.3 as the share of wins falls below 0.55, full after six games), and
/// the boss's faith going (`faith` 0-1: up to 0.35, at least 0.25 on a hot
/// seat; by the role's share); half of it while he's out resting.
pub(crate) fn settles(
    w: &World,
    job: crate::world::coach::Job,
    season: bool,
    (wins, losses): (u32, u32),
    faith: f32,
    hot: bool,
    out: bool,
) -> f32 {
    let (job, season, losing, boss) = settle_parts(w, job, season, (wins, losses), faith, hot);
    let t = job + season + losing + boss;
    let t = if out { 0.5 * t } else { t };
    t.clamp(0.05, 0.95)
}

/// The parts `settles` adds (the You page reads them, lane CS1): the job's
/// weight by the role's share, the season, losing, and the boss's faith by
/// the role's share.
pub(crate) fn settle_parts(
    w: &World,
    job: crate::world::coach::Job,
    season: bool,
    (wins, losses): (u32, u32),
    faith: f32,
    hot: bool,
) -> (f32, f32, f32, f32) {
    let base = job_weight(w, job.employer);
    let share = role_share(job.role);
    let season = if season { 0.08 } else { 0.0 };
    let games = wins + losses;
    let losing = if games > 0 {
        let share_won = wins as f32 / games as f32;
        0.3 * ((0.55 - share_won).max(0.0) / 0.55) * (games.min(6) as f32 / 6.0)
    } else {
        0.0
    };
    let mut heat = 0.35 * faith;
    if hot {
        heat = heat.max(0.25);
    }
    (base * share, season, losing, heat * share)
}

/// A week's step for a coach's stress (lane CL1, home's reach lane CL5;
/// every coach's since lane CL7): a strained home weighs on where it
/// settles, it moves 30% of the way (coming down, faster in a good home and
/// slower in a strained one), and the week's results land on top: 0.06 a
/// loss, -0.03 a win.
pub(crate) fn stress_step(stress: f32, target: f32, pull: f32, wins: u32, losses: u32) -> f32 {
    let bump = 0.06 * losses as f32 - 0.03 * wins as f32;
    let target = (target + HOME_WEIGHS * (-pull).max(0.0)).min(0.95);
    let rate = if target < stress { 0.3 * (1.0 + HOME_EASES * pull) } else { 0.3 };
    (stress + rate * (target - stress) + bump).clamp(0.02, 0.98)
}

/// A coach's yearly chance of a health episode (topic 13, lane CL1; every
/// coach's since lane CL7): 0.004 + 0.0006 a year past 45 + 0.006 x the
/// stress he has carried. An AI coach adds his temper (`coach_life`); you
/// have no hidden traits.
pub(crate) fn health_risk(age: f64, carried: f64) -> f64 {
    0.004 + 0.0006 * (age - 45.0).max(0.0) + 0.006 * carried
}

/// What a health episode is, from a uniform `u` and the stress carried
/// (lane CL5): 0 a few days off (55% up to a carried 0.5, down to about 43%
/// at the most), 1 weeks of leave (35% to about 45%), 2 the doctor's
/// warning (10% to about 13%).
pub(crate) fn episode_kind(u: f64, carried: f64) -> u8 {
    let few = 0.55 - 0.25 * (carried - 0.5).max(0.0);
    if u < few {
        0
    } else if u < few + (1.0 - few) * 0.35 / 0.45 {
        1
    } else {
        2
    }
}

/// What a week's nights do to your readings (Sunday night's turn): the
/// week as it is kept, its readings as it ends, and what the household
/// needs of it.
#[derive(Clone, Copy, Debug)]
pub struct Turn {
    pub week: Week,
    /// The nights at home the people you live with need of the week (two
    /// evenings in season, four out, for the nights it had); none living
    /// alone.
    pub need: f32,
}

/// Sunday night's turn on the week of `d` with these nights and the
/// week's results (wins, losses), from your readings as they stand. Pure:
/// `week_turns` keeps it, and the You page reads where the week as it
/// stands would leave you (lane CS1).
fn turn(w: &World, d: Date, nights: &[Night], (won, lost): (u32, u32)) -> Option<Turn> {
    let l = life(w).filter(|_| !nights.is_empty())?;
    let mon = monday(d);
    let n = nights.len() as f32;
    let count = |f: &dyn Fn(Night) -> bool| nights.iter().filter(|&&x| f(x)).count();
    let home = count(&|x: Night| x.home());
    let office = count(&|x| x == Night::Office);
    let road = count(&|x| x == Night::Road);
    let out = count(&|x| x == Night::Date);
    let rested = count(&|x: Night| x.rest());
    let team = count(&|x| matches!(x, Night::Team | Night::Game));
    let idle = count(&|x| matches!(x, Night::Resting | Night::Between)) as f32;
    // A week you didn't work all of counts its hours for the days you did.
    let hours = week_hours(w, mon) * (1.0 - idle / n);
    let days = Days::of(w);
    let season = in_season(w, d, &days);
    let target = target_stress(w, d);
    let alone = !lives_with(w);
    // Someone you're seeing, on a week you went out (lane CL5).
    let dated = if out > 0 { dating_pull(w) } else { 0.0 };
    let base = w.career.as_ref()?.family.mood;
    // How home reaches work this week (lane CL5): home as the week began,
    // or, living alone, the dates of the week.
    let pull = if alone { dated } else { home_pull(l.home, false) };
    // A strained home weighs on you itself, and a good one takes the job's
    // stress off faster (a strained one slower).
    let stress = stress_step(l.stress, target, pull, won, lost);
    // Energy: the hours past a light week wear it down, nights at home
    // bring it back (more of it in a good home, less in a strained one),
    // and so does sleep alone a little.
    let rest = rested as f32 / n;
    let load = ((hours - OFFICE_FREE) / 40.0).max(0.0) * (n / 7.0);
    let back = 0.03 + 0.2 * rest * (1.0 + HOME_RESTS * pull);
    let energy = (l.energy - 0.06 * load + back * (1.0 - l.energy)).clamp(0.05, 1.0);
    // Home: the household's mood, and the time you give the people you live
    // with against what a week needs (two evenings in season, four out).
    let need = if alone {
        0.0
    } else if season {
        2.0 * n / 7.0
    } else {
        4.0 * n / 7.0
    };
    let time = if alone { 0.0 } else { ((home as f32 - need) * 0.025).clamp(-0.1, 0.02) };
    let at_home = (l.home + 0.25 * (base - l.home) + time).clamp(0.02, 0.98);
    let week = Week {
        monday: mon,
        home: home as u8,
        office: office as u8,
        road: road as u8,
        team: team as u8,
        out: out as u8,
        hours,
        stress,
        energy,
        at_home,
    };
    Some(Turn { week, need })
}

/// This week as it stands (the You page, lane CS1): its nights so far and
/// to come (`ahead`), and Sunday night's turn on them before the week's
/// results. None before your readings are set.
pub fn week_ahead(w: &World) -> Option<(Vec<(Date, Night)>, Turn)> {
    let l = life(w).filter(|l| l.set)?;
    let d = w.today;
    let mon = monday(d);
    let sunday = mon.add(6);
    let mut nights: Vec<(Date, Night)> = l.nights.iter().filter(|x| x.0 >= mon && x.0 < d).copied().collect();
    nights.extend(ahead(w, d.days_to(sunday) + 1));
    let only: Vec<Night> = nights.iter().map(|x| x.1).collect();
    let t = turn(w, sunday, &only, (0, 0))?;
    Some((nights, t))
}

/// Sunday night: the week's nights and hours move your readings, home says
/// so when you've been away for weeks, and the week is kept.
fn week_turns(w: &mut World, d: Date) {
    let mon = monday(d);
    let nights: Vec<Night> =
        life(w).map_or(Vec::new(), |l| l.nights.iter().filter(|x| x.0 >= mon && x.0 <= d).map(|x| x.1).collect());
    // A week's results: a loss weighs, a win lifts a little.
    let rec = record(w);
    let Some(kept) = life(w).map(|l| l.record) else { return };
    let (w0, l0) = if rec.0 + rec.1 < kept.0 + kept.1 { (0, 0) } else { kept };
    let Some(t) = turn(w, d, &nights, (rec.0.saturating_sub(w0), rec.1.saturating_sub(l0))) else { return };
    let alone = !lives_with(w);
    let Some(c) = w.career.as_mut() else { return };
    let l = &mut c.life;
    l.record = rec;
    l.stress = t.week.stress;
    l.energy = t.week.energy;
    l.home = t.week.at_home;
    l.weeks.push(t.week);
    if l.weeks.len() > KEEP_WEEKS {
        l.weeks.remove(0);
    }
    // Three weeks of a night or none at home: home says so (at most every
    // eight weeks). A week off doesn't count as away.
    let away = !alone
        && l.weeks.len() >= 3
        && l.weeks.iter().rev().take(3).all(|x| x.home <= 1 && x.office + x.road + x.team >= 5);
    let told = l.missed.is_some_and(|x| x.days_to(d) < 56);
    if away && !told {
        l.missed = Some(d);
        super::post_mine(w, d, Loudness::Small, false, "life: home", "Your family hasn't seen you at dinner in weeks.");
        super::your_people::remember(w, d, super::your_people::Saw::Away);
    }
}

// ---------------------------------------------------------------------------
// Your health (topic 13's rules, for you too).

/// Friday: the weekly roll. The risk reads your age and your stress, as
/// every coach's does (`life::coaches_week`): exhaustion at any age, heart
/// trouble from the fifties. Most are a few days off, some weeks of leave,
/// a few your doctor's warning. No roll while you're out, or between jobs.
/// The stress it reads is the stress you have carried over the last weeks
/// (lane CL5, `built_stress`), and the more of it, the more of what comes
/// is leave or the warning rather than a few days.
fn health_week(w: &mut World, d: Date) {
    let Some(c) = w.career.as_ref() else { return };
    if !c.life.set || out_on(w, d).is_some() {
        return;
    }
    let me = c.coach;
    if w.coaches[me].job.is_none() {
        return;
    }
    if worn_roll(w, d, me) {
        return;
    }
    let Some(c) = w.career.as_ref() else { return };
    let age = c.you.age_on(d) as f64;
    let stress = built_stress(w) as f64;
    let risk = health_risk(age, stress);
    if super::roll(w, 0x40EA ^ d.0 as u64, me as u64) >= risk / 52.0 {
        return;
    }
    let u = super::roll(w, 0x40EB ^ d.0 as u64, me as u64);
    // A few days off up to a carried stress of 0.5 (55%), down to about
    // 43% at the most: the rest is leave and the warning, 35 to 10.
    episode(w, d, episode_kind(u, stress));
}

/// Run down (lane CL5): weeks of long hours with too few nights of rest
/// can send you home worn out for a few days, your work back to a steady
/// week. The one exhaustion roll: the film room's own (on its wear) went
/// into it, so its chance is the film room's old size on your energy.
/// Sandbox mode's fresh eye never wears you out.
fn worn_roll(w: &mut World, d: Date, me: usize) -> bool {
    if w.sandbox(crate::world::sandbox::Switch::FreshEye) {
        return false;
    }
    let chance = WORN_RATE * (run_down(w) - WORN_FROM).max(0.0) as f64;
    if chance <= 0.0 || super::roll(w, 0x40ED ^ d.0 as u64, me as u64) >= chance {
        return false;
    }
    w.scouting.film.work = crate::world::scouting::film::time::Work::Steady;
    episode(w, d, WORN);
    true
}

/// The kind of a health episode when you're sent home worn out (lane CL5).
pub const WORN: u8 = 3;

/// A health episode of yours: you're out from today, your staff has your
/// team's games, and the world's health log has it like any coach's.
pub(crate) fn episode(w: &mut World, d: Date, kind: u8) {
    let Some(c) = w.career.as_ref() else { return };
    let me = c.coach;
    let age = c.you.age_on(d);
    let days = match kind {
        1 => 28 + (super::roll(w, 0x40EC ^ d.0 as u64, me as u64) * 28.0) as i32,
        WORN => WORN_DAYS,
        _ => 5,
    };
    let back = d.add(days);
    let job = w.coaches[me].job;
    let head = job.filter(|j| j.role == Role::HeadCoach).map(|j| j.employer);
    let when = crate::calendar::date_text(back);
    let (you_what, log_what) = match kind {
        0 => (
            format!("You were hospitalized with exhaustion. Your doctor wants you home until {when}."),
            "was hospitalized with exhaustion and missed a few days",
        ),
        1 if age >= 50 => (
            format!("You're on medical leave after a heart procedure, back on {when}."),
            "is on medical leave after a heart procedure",
        ),
        1 => (format!("You're on medical leave, back on {when}."), "is on medical leave"),
        WORN => (
            format!(
                "You were sent home worn out after weeks of long nights and too little rest. Your doctor wants you home until {when}, and your week back is a steady one."
            ),
            "was sent home worn out and missed a few days",
        ),
        _ => (
            format!(
                "Chest pains put you in the hospital. The tests came back clear this time, and your doctor wants you home until {when}."
            ),
            "was in the hospital with chest pains",
        ),
    };
    if let Some(c) = w.career.as_mut() {
        c.life.out = Some(Out { from: d, back, employer: job.map(|j| j.employer), family: false });
        c.life.health.push(Episode { date: d, kind, what: you_what.clone(), back, answer: None });
    }
    w.folk.life.health.push(super::life::Episode {
        coach: me,
        date: d,
        what: log_what.into(),
        back: Some(back),
        serious: false,
    });
    // Who has the games while you're out.
    let games = !plans::upcoming(w).iter().all(|g| g.date >= back);
    let who = match head {
        Some(e) if games => Some(stand_in(w, e).map_or_else(
            || "Your staff has the team's games.".to_string(),
            |s| format!("{} has the team's games.", w.coaches[s].name),
        )),
        _ => None,
    };
    let text = match who {
        Some(x) => format!("{you_what} {x}"),
        None => you_what,
    };
    let loud = if kind == WORN { Loudness::Medium } else { Loudness::Big };
    super::post_mine(w, d, loud, false, "life: health", &text);
    super::your_people::remember(w, d, super::your_people::Saw::Hospital);
    if kind == 2 {
        push(w, d);
    }
}

/// Your doctor, and the people at home with him, push you to step down.
fn push(w: &mut World, d: Date) {
    let home = if lives_with(w) { " Your family is in the room, and they agree with him." } else { "" };
    let mut s = Scene::new(Kind::Family, d, "Your doctor's advice");
    s.a = PUSH;
    s.stops = true;
    s.place = "Your doctor's office".into();
    s.narrate(format!(
        "Your doctor doesn't dress it up: the job is putting your health at risk, and he wants you to think about stepping down.{home} It's your call, and only yours."
    ));
    scene::add(w, s);
}

/// The day the rest of your season ends: the day after your last game,
/// else two months.
fn season_rest(w: &World, d: Date) -> (Date, bool) {
    match plans::upcoming(w).last() {
        Some(g) if g.date > d => (g.date.add(1), true),
        _ => (d.add(56), false),
    }
}

pub(crate) fn push_open(w: &mut World, s: &mut Scene) {
    let (_, season) = season_rest(w, w.today);
    let rest = if season { "Take the rest of the season off." } else { "Take two months off." };
    s.pick(852, rest, "Do as he says", "calm", "You're out, and your staff has the team until you're back.");
    let push_on = if lives_with(w) {
        "You're back at work when he clears you. Home won't like it."
    } else {
        "You're back at work when he clears you."
    };
    s.pick(853, "I'm coaching. I'll take care of myself.", "Push through", "firm", push_on);
    s.pick(
        854,
        "Step down. My health comes first.",
        "Step away",
        "calm",
        "You leave the job. Nobody can make this call but you.",
    );
    if let Some(p) = s.picks.last_mut() {
        p.kind = PickKind::Final;
    }
}

pub(crate) fn push_answer(w: &mut World, s: &mut Scene, code: u32) {
    let d = w.today;
    match code {
        852 => {
            let (back, _) = season_rest(w, d);
            if let Some(c) = w.career.as_mut()
                && let Some(o) = c.life.out.as_mut()
            {
                o.back = o.back.max(back);
            }
            answered(w, "rest");
            super::your_people::remember(w, d, super::your_people::Saw::Rested);
            let when = crate::calendar::date_text(back);
            s.outcome.push(format!("You do as he says. You're home until {when}, and your staff has the team."));
            super::post_mine(
                w,
                d,
                Loudness::Medium,
                false,
                "life: health",
                &format!("You're taking time away on your doctor's orders. You'll be back on {when}."),
            );
        }
        854 => {
            answered(w, "step down");
            super::your_people::remember(w, d, super::your_people::Saw::SteppedDown);
            let name = Team::seat(w).map(|t| t.name(w));
            crate::world::staff::step_away(w);
            s.outcome.push(match name {
                Some(n) => format!("You stepped away from {n}. Your health comes first."),
                None => "You stepped away. Your health comes first.".into(),
            });
        }
        _ => {
            answered(w, "coach");
            super::your_people::remember(w, d, super::your_people::Saw::PushedOn);
            // The people you live with wanted you to listen to him.
            let home = lives_with(w);
            if let Some(c) = w.career.as_mut() {
                c.life.stress = (c.life.stress + 0.05).min(0.98);
                if home {
                    c.life.home = (c.life.home - 0.12).max(0.02);
                    c.family.mood = (c.family.mood - 0.05).max(0.05);
                }
            }
            s.outcome.push(if home {
                "You told him you're coaching. Nobody at home was happy about it.".into()
            } else {
                "You told him you're coaching.".into()
            });
        }
    }
    s.end();
}

/// You never answered your doctor: you go back to work when he clears you.
pub(crate) fn push_hand(w: &mut World, s: &mut Scene) {
    answered(w, "none");
    s.handed = Some("nobody".into());
    s.outcome.push("You never gave your doctor an answer. You went back to work when he cleared you.".into());
}

fn answered(w: &mut World, a: &str) {
    if let Some(e) = w.career.as_mut().and_then(|c| c.life.health.iter_mut().rev().find(|e| e.kind == 2)) {
        e.answer = Some(a.into());
    }
}
