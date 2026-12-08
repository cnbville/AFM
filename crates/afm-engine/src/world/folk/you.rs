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
//! Nothing here reads or moves your coach's ratings: Cain designs those
//! himself. Home reaching work (stress and energy into the film room's
//! tiredness and toward the health roll) is lane CL5, the people you live
//! with lane CL2, and the You page lane CS1. Every size here is Claude's,
//! proposed, not confirmed.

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
            Night::Between => "At home, between jobs",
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
    /// 0 a few days off, 1 weeks of leave, 2 your doctor's warning.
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

/// Coach `c` is you, out on your doctor's orders today.
pub(crate) fn away(w: &World, c: usize) -> bool {
    w.career.as_ref().is_some_and(|k| k.coach == c) && out_now(w).is_some()
}

/// The head coach who runs a team's game: `head`, unless he is you and out,
/// when your staff's best man coaches it (at a college the interim's pick,
/// at an NFL club the better-regarded coordinator, at another league's club
/// the coordinator; a high school's staff coaches it without a head).
pub(crate) fn head_for(w: &World, e: Employer, head: Option<usize>) -> Option<usize> {
    match head {
        Some(h) if away(w, h) => stand_in(w, e),
        h => h,
    }
}

/// Your staff's best man, who coaches the games while you are out.
fn stand_in(w: &World, e: Employer) -> Option<usize> {
    match e {
        Employer::College(p) => crate::world::staff::interim(w, p),
        Employer::Nfl(t) => super::takeover::nfl_coordinator(w, t),
        Employer::Other(f) => w.others.teams.get(f).and_then(|t| t.oc.or(t.dc)),
        Employer::HighSchool(_) => None,
    }
}

/// Someone lives with you: your spouse, or a child 18 or under who is home
/// with you all or half the time (your people, lane CL2).
pub fn lives_with(w: &World) -> bool {
    super::your_people::lives_with(w)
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
/// flies, a trip of yours to a game, a pro day or a workout, the combine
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
    trip || combine || camp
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
    let d = w.today;
    let days = Days::of(w);
    let mut out = vec![(d, tonight(w))];
    let sunday = monday(d).add(6);
    let mut x = d.add(1);
    while x <= sunday {
        out.push((x, night_of(w, x, &days).0));
        x = x.add(1);
    }
    out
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
    let plan = night_of(w, d, &Days::of(w));
    if let Some(c) = w.career.as_mut() {
        c.life.plan = Some((d, plan.0, plan.1));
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
    if d.weekday() == Weekday::Sun {
        week_turns(w, d);
        super::dating::week(w, d);
        super::life_events::week(w, d);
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

/// Your season's record now.
fn record(w: &World) -> (u32, u32) {
    Team::seat(w).map_or((0, 0), |t| super::facts::record_now(w, t))
}

/// In season: your team played in the last two weeks or plays in the next
/// two.
fn in_season(w: &World, d: Date, days: &Days) -> bool {
    days.games.first().is_some_and(|g| d.days_to(g.date) <= 14)
        || life(w).is_some_and(|l| l.nights.iter().any(|x| x.1 == Night::Game && x.0.days_to(d) <= 14))
}

/// Where your stress settles: the job's own weight by level and role, more
/// in season, losing, and a boss losing faith or a seat gone hot; half of
/// it while you're out resting.
fn target_stress(w: &World, d: Date) -> f32 {
    let Some(me) = w.career.as_ref().map(|c| c.coach) else { return 0.3 };
    // Out of work: the job hunt.
    let Some(job) = w.coaches[me].job else { return 0.3 };
    let base = match job.employer {
        Employer::Nfl(_) => 0.40,
        Employer::College(p) => match w.programs[p].division {
            crate::world::data::Division::FBS => 0.36,
            crate::world::data::Division::FCS => 0.30,
            _ => 0.26,
        },
        Employer::Other(_) => 0.30,
        Employer::HighSchool(_) => 0.24,
    };
    let share = match job.role {
        Role::HeadCoach => 1.0,
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => 0.75,
        Role::PositionCoach(_) => 0.55,
    };
    let days = Days::of(w);
    let season = if in_season(w, d, &days) { 0.08 } else { 0.0 };
    let (wins, losses) = record(w);
    let games = wins + losses;
    let losing = if games > 0 {
        let share_won = wins as f32 / games as f32;
        0.3 * ((0.55 - share_won).max(0.0) / 0.55) * (games.min(6) as f32 / 6.0)
    } else {
        0.0
    };
    let trust = Team::seat(w).map_or(0.55, |t| super::boss::trust(w, t));
    let mut heat = 0.35 * ((0.55 - trust) / 0.3).clamp(0.0, 1.0);
    if super::claims::hot_seat(w, me) {
        heat = heat.max(0.25);
    }
    let t = base * share + season + losing + heat * share;
    let t = if out_on(w, d).is_some() { 0.5 * t } else { t };
    t.clamp(0.05, 0.95)
}

/// Sunday night: the week's nights and hours move your readings, home says
/// so when you've been away for weeks, and the week is kept.
fn week_turns(w: &mut World, d: Date) {
    let mon = monday(d);
    let nights: Vec<Night> =
        life(w).map_or(Vec::new(), |l| l.nights.iter().filter(|x| x.0 >= mon && x.0 <= d).map(|x| x.1).collect());
    if nights.is_empty() {
        return;
    }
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
    let rec = record(w);
    let alone = !lives_with(w);
    let Some(c) = w.career.as_mut() else { return };
    let base = c.family.mood;
    let l = &mut c.life;
    // A week's results: a loss weighs, a win lifts a little.
    let (w0, l0) = if rec.0 + rec.1 < l.record.0 + l.record.1 { (0, 0) } else { l.record };
    let bump = 0.06 * rec.1.saturating_sub(l0) as f32 - 0.03 * rec.0.saturating_sub(w0) as f32;
    l.record = rec;
    l.stress = (l.stress + 0.3 * (target - l.stress) + bump).clamp(0.02, 0.98);
    // Energy: the hours past a light week wear it down, nights at home
    // bring it back, and so does sleep alone a little.
    let rest = rested as f32 / n;
    let load = ((hours - OFFICE_FREE) / 40.0).max(0.0) * (n / 7.0);
    l.energy = (l.energy - 0.06 * load + (0.03 + 0.2 * rest) * (1.0 - l.energy)).clamp(0.05, 1.0);
    // Home: the household's mood, and the time you give the people you live
    // with against what a week needs (two evenings in season, four out).
    let time = if alone {
        0.0
    } else {
        let need = if season { 2.0 } else { 4.0 } * n / 7.0;
        ((home as f32 - need) * 0.025).clamp(-0.1, 0.02)
    };
    l.home = (l.home + 0.25 * (base - l.home) + time).clamp(0.02, 0.98);
    let (stress, energy, at_home) = (l.stress, l.energy, l.home);
    l.weeks.push(Week {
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
    });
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
fn health_week(w: &mut World, d: Date) {
    let Some(c) = w.career.as_ref() else { return };
    if !c.life.set || out_on(w, d).is_some() {
        return;
    }
    let me = c.coach;
    if w.coaches[me].job.is_none() {
        return;
    }
    let age = c.you.age_on(d) as f64;
    let stress = c.life.stress as f64;
    let risk = 0.004 + 0.0006 * (age - 45.0).max(0.0) + 0.006 * stress;
    if super::roll(w, 0x40EA ^ d.0 as u64, me as u64) >= risk / 52.0 {
        return;
    }
    let u = super::roll(w, 0x40EB ^ d.0 as u64, me as u64);
    let kind = if u < 0.55 {
        0
    } else if u < 0.9 {
        1
    } else {
        2
    };
    episode(w, d, kind);
}

/// A health episode of yours: you're out from today, your staff has your
/// team's games, and the world's health log has it like any coach's.
pub(crate) fn episode(w: &mut World, d: Date, kind: u8) {
    let Some(c) = w.career.as_ref() else { return };
    let me = c.coach;
    let age = c.you.age_on(d);
    let days = match kind {
        1 => 28 + (super::roll(w, 0x40EC ^ d.0 as u64, me as u64) * 28.0) as i32,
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
    super::post_mine(w, d, Loudness::Big, false, "life: health", &text);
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
