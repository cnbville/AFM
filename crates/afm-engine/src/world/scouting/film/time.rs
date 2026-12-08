//! Film time (SK59-SK63): one weekly ledger of your film hours on the real
//! calendar, set by how hard you work, your eye tiring over a long day,
//! your work ethic, and what a locked-in coach earns.
//!
//! The ledger is lane 7's (`own::film_week`): every film hour you spend,
//! a player's cut-up, your opponent's tape for the game plan, your own
//! practice film, comes off it; there is no second budget. In season the
//! week's film includes your game prep (section 9's opponent tape) and
//! about 3 more hours for recruits at normal hours; after signing day, in
//! the spring and summer it opens up to 15-25; May is an FBS film month
//! (no off-campus recruiting for head coaches since 2008); an NFL club's
//! film months are February to April; a high school coach's the summer.
//! The hours past a steady 65-hour week all go to film (SK61). Sizes no
//! source gives are Claude's, proposed, not confirmed.

use super::session::Mode;
use crate::calendar::{Date, Weekday};
use crate::positions::Position;
use crate::world::World;
use crate::world::sandbox::Switch;
use crate::world::scouting::readers::{self, Staff};

/// How hard you work this week (SK61).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Work {
    Cruising,
    #[default]
    Steady,
    LockedIn,
    Junkie,
}

impl Work {
    pub const ALL: [Work; 4] = [Work::Cruising, Work::Steady, Work::LockedIn, Work::Junkie];

    /// Hours in the building a week.
    pub fn hours(self) -> f32 {
        match self {
            Work::Cruising => 55.0,
            Work::Steady => 65.0,
            Work::LockedIn => 80.0,
            Work::Junkie => 95.0,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Work::Cruising => "cruising",
            Work::Steady => "steady",
            Work::LockedIn => "locked_in",
            Work::Junkie => "junkie",
        }
    }

    pub fn from_key(k: &str) -> Option<Work> {
        Work::ALL.into_iter().find(|w| w.key() == k)
    }

    pub fn words(self) -> &'static str {
        match self {
            Work::Cruising => "Cruising",
            Work::Steady => "Steady",
            Work::LockedIn => "Locked in",
            Work::Junkie => "Film junkie",
        }
    }
}

/// A week you worked.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Week {
    pub monday: Date,
    pub work: Work,
    pub film: f32,
    pub budget: f32,
}

pub fn monday(d: Date) -> Date {
    let mut d = d;
    while d.weekday() != Weekday::Mon {
        d = d.add(-1);
    }
    d
}

/// The week's film at normal hours: (recruit and prospect film, game
/// prep). Game prep only in a week with a game of yours.
pub fn base(w: &World) -> (f32, f32) {
    base_on(w, w.today)
}

/// The week's film at normal hours on a given day of it.
fn base_on(w: &World, d: Date) -> (f32, f32) {
    let (_, m, day) = d.parts();
    let wk = monday(d);
    let game_week = w.seat_games().iter().any(|g| g.date >= wk && g.date < wk.add(7))
        || crate::world::plans::upcoming(w).first().is_some_and(|g| g.date < wk.add(7));
    let dt = &w.dates;
    match readers::seat_staff(w) {
        Some(Staff::Club(_)) => {
            let recruit = if d >= dt.nfl_kickoff && d <= dt.super_bowl {
                3.0
            } else if (2..=4).contains(&m) && d < dt.draft[0].date {
                20.0
            } else if (d >= dt.summer_break.0 && d <= dt.summer_break.1) || d >= dt.rookies_report {
                4.0
            } else {
                10.0
            };
            (recruit, if game_week { 12.0 } else { 0.0 })
        }
        Some(Staff::Program(p)) => {
            let fbs = w.programs[p].division == crate::world::data::Division::FBS;
            let recruit = if d >= dt.fall_camp && d <= dt.bowl_season.1 {
                3.0
            } else {
                match m {
                    1 => 6.0,
                    2 if day <= 7 => 6.0,
                    2..=4 => 15.0,
                    5 if fbs && w.year >= 2008 => 25.0,
                    5 => 18.0,
                    6 => 15.0,
                    7 => 20.0,
                    _ => 6.0,
                }
            };
            (recruit, if game_week { 12.0 } else { 0.0 })
        }
        // A CFL club (SK77): the class in the fall and winter, the
        // combines and the board in March and April.
        Some(Staff::League(_)) => {
            let recruit = match m {
                3 | 4 => 16.0,
                9..=12 | 1 | 2 => 5.0,
                _ => 3.0,
            };
            (recruit, if game_week { 12.0 } else { 0.0 })
        }
        Some(Staff::School(_)) => {
            let recruit = match m {
                8..=11 => 3.0,
                6 | 7 => 18.0,
                _ => 6.0,
            };
            (recruit, if game_week { 6.0 } else { 0.0 })
        }
        // Another pro league's club (later extras topic 5): game prep, and
        // a little film of the men you could sign.
        None if w.seat.as_ref().is_some_and(|s| s.level == crate::calendar::Level::Other) => {
            (3.0, if game_week { 12.0 } else { 0.0 })
        }
        None => (0.0, 0.0),
    }
}

/// The week's film hours: normal hours plus every hour past a steady
/// week (SK61); a cruising week gives up film first, down to 40%.
///
/// Sandbox mode's film hours (a test switch): the week never runs out.
/// What is left stays a real number (the hours used plus the week's normal
/// hours, at least 12), so every check passes and the screens still add up.
pub fn budget(w: &World) -> f32 {
    if rested(w) || away(w) || crate::world::folk::you::out_now(w).is_some() {
        return 0.0;
    }
    let b = budget_on(w, w.today, w.scouting.film.work);
    if w.sandbox(Switch::FilmHours) { used(w) + b.max(12.0) } else { b }
}

/// A night your staff took off you (coach life CL1, the evening pool) is
/// the week's hours less, so its film less too.
fn budget_on(w: &World, d: Date, work: Work) -> f32 {
    let (r, p) = base_on(w, d);
    if r + p <= 0.0 {
        return 0.0;
    }
    let extra = work.hours() - Work::Steady.hours() - crate::world::folk::you::freed_hours(w, monday(d));
    (r + p + extra).max(0.4 * (r + p))
}

/// The hardest you worked this week: what the week's wear and drift are
/// charged on, whatever the setting is on Sunday night.
pub(crate) fn week_work(w: &World) -> Work {
    let now = w.scouting.film.work;
    match w.scouting.film.week_work {
        Some((wk, x)) if wk == monday(w.today) && x.hours() > now.hours() => x,
        _ => now,
    }
}

/// Hours spent this week from the week's free hours: film, and the
/// ground time you chose (your calls, Ground lane G3: one ledger, GR50).
pub fn used(w: &World) -> f32 {
    film_used(w) + crate::world::ground::week::chosen_hours(w)
}

/// Film hours alone this week.
pub fn film_used(w: &World) -> f32 {
    w.scouting.own.film_week.filter(|x| x.0 == monday(w.today)).map_or(0.0, |x| x.1)
}

pub fn left(w: &World) -> f32 {
    (budget(w) - used(w)).max(0.0)
}

/// Film hours alone today.
pub fn film_today(w: &World) -> f32 {
    w.scouting.film.today.filter(|x| x.0 == w.today).map_or(0.0, |x| x.1)
}

/// Hours worked today on the one ledger: film, and your ground hours
/// (calls, your road day, what you host: Ground lane G3, GR50), so a long
/// day of either tires your eye.
pub fn today(w: &World) -> f32 {
    w.scouting.film.today.filter(|x| x.0 == w.today).map_or(0.0, |x| x.1) + crate::world::ground::week::hours_today(w)
}

/// Your work ethic (SK62), 1-20.
pub fn ethic(w: &World) -> f64 {
    w.scouting.film.ethic.map_or(12.0, |e| e as f64)
}

/// Sent home to rest after wearing yourself out, on a save from before
/// coach life CL5 (since then it is the health roll's, `folk::you::Out`).
/// Never with sandbox mode's fresh eye.
pub fn rested(w: &World) -> bool {
    !w.sandbox(Switch::FreshEye) && w.scouting.film.rest_until.is_some_and(|d| w.today < d)
}

/// On your week off in July (Ground lane G3, GR58): no film either.
pub fn away(w: &World) -> bool {
    crate::world::ground::week::off_now(w)
}

/// The share of a day's fresh hours a man with no energy left loses (coach
/// life CL5): a run-down coach tires sooner.
pub const RUN_DOWN_FRESH: f64 = 0.6;
/// What the job on your mind costs your eye at its most (coach life CL5),
/// from the first hour of the day.
pub const MIND_TIRES: f64 = 0.15;

/// Your eye's fresh hours today (SK59, coach life CL5): 3 to 4 hours by
/// your work ethic, fewer the more run down you are (`you::run_down`: none
/// lost rested, 60% with no energy left). Sandbox mode's fresh eye keeps
/// the rested hours.
pub fn fresh_hours(w: &World) -> f64 {
    let rested = 3.0 + 0.1 * (ethic(w) - 10.0);
    if w.sandbox(Switch::FreshEye) {
        return rested;
    }
    rested * (1.0 - RUN_DOWN_FRESH * crate::world::folk::you::run_down(w) as f64)
}

/// Why your eye tires sooner or starts the day tired, in words for the
/// screens (coach life CL5): run down, the job on your mind, both, or
/// nothing.
pub fn tired_why(w: &World) -> Option<&'static str> {
    if w.sandbox(Switch::FreshEye) {
        return None;
    }
    let down = crate::world::folk::you::run_down(w) >= 0.25;
    let mind = crate::world::folk::you::on_your_mind(w) >= 0.25;
    match (down, mind) {
        (true, true) => Some("run down, and the job's on your mind"),
        (true, false) => Some("you're run down: you tire sooner"),
        (false, true) => Some("the job's on your mind"),
        _ => None,
    }
}

/// How tired your eye is, 0-1 (SK59): nothing for the day's fresh hours
/// (3 to 4, longer with a strong work ethic, fewer when you're run down:
/// `fresh_hours`), then fewer things half-catch your eye and more slip by;
/// weeks of wear make it worse, and so does the job on your mind (coach
/// life CL5: up to `MIND_TIRES` from the first hour, `you::on_your_mind`).
/// Your eye on the road reads the same (`ground::scenes::your_eye`).
/// Sandbox mode's fresh eye keeps it at 0, the morning's eye.
pub fn tiredness(w: &World) -> f64 {
    if w.sandbox(Switch::FreshEye) {
        return 0.0;
    }
    let e = ethic(w);
    let start = fresh_hours(w);
    let over = (today(w) as f64 - start).max(0.0) / (2.0 + 0.1 * (e - 10.0)).max(1.0);
    let mind = MIND_TIRES * crate::world::folk::you::on_your_mind(w) as f64;
    (over + 0.3 * w.scouting.film.wear as f64 + mind).clamp(0.0, 1.0)
}

/// What your hours at a position taught your eye (SK63): about a point
/// of evaluation after 200 hours of film there, at most 1.5.
pub fn hours_edge(w: &World, pos: Position) -> f64 {
    let h = w.scouting.film.pos_hours.get(pos.index()).copied().unwrap_or(0.0) as f64;
    1.5 * (1.0 - (-h / 200.0).exp())
}

/// Your eye's edge at a position today: what your hours there taught it,
/// less half a point a unit of the weeks' wear.
pub fn position_edge(w: &World, pos: Position) -> f64 {
    let wear = if w.sandbox(Switch::FreshEye) { 0.0 } else { w.scouting.film.wear as f64 };
    hours_edge(w, pos) - 0.5 * wear
}

/// Can you watch now? A game from the stands is its own day; tape needs
/// film hours left and a coach who isn't home resting.
pub fn can_watch(w: &World, mode: Mode) -> Result<(), String> {
    if crate::world::folk::you::out_now(w).is_some() {
        return Err("You're out on your doctor's orders: no film until you're back.".into());
    }
    if rested(w) {
        return Err("You're home resting after wearing yourself out: no film until you're back.".into());
    }
    if away(w) {
        return Err("You're on your week off: no film until you're back.".into());
    }
    if mode == Mode::Live {
        return Ok(());
    }
    // One snap's worth: a watch plays as many as the hours left allow
    // (in minutes, the slack the quick watch counts its snaps with: a
    // snap is 20 or 36 seconds, under the old 0.01-hour slack).
    let need = if mode == Mode::Quick { super::session::QUICK_SNAP_MIN } else { super::session::SNAP_MIN };
    if left(w) * 60.0 + 0.01 < need {
        return Err(format!(
            "Your film hours are spent this week ({:.0} of {:.0}): work longer hours, give it to your staff, or watch on Monday.",
            used(w),
            budget(w)
        ));
    }
    Ok(())
}

/// Spends film hours: the week's ledger, the day, the position, the year.
pub fn spend(w: &mut World, hours: f32, pos: Option<Position>) -> Result<(), String> {
    if rested(w) || away(w) || crate::world::folk::you::out_now(w).is_some() {
        return Err("You're home: no film until you're back.".into());
    }
    // In minutes: a snap is 20 or 36 seconds, so the old 0.01-hour slack
    // let a week with no hours left keep watching.
    if left(w) * 60.0 + 0.01 < hours * 60.0 {
        return Err(format!("Your film hours are spent this week ({:.0} of {:.0}).", used(w), budget(w)));
    }
    charge(w, hours, pos);
    Ok(())
}

/// Counts film hours on the ledger without the check (a tape studied for
/// the game plan was already checked against `left`).
pub fn charge(w: &mut World, hours: f32, pos: Option<Position>) {
    let d = w.today;
    let wk = monday(d);
    let u = film_used(w);
    w.scouting.own.film_week = Some((wk, u + hours));
    let t = film_today(w);
    let fr = &mut w.scouting.film;
    fr.today = Some((d, t + hours));
    if let Some(p) = pos {
        if fr.pos_hours.len() <= p.index() {
            fr.pos_hours.resize(p.index() + 1, 0.0);
        }
        fr.pos_hours[p.index()] += hours;
    }
    let y = d.year();
    match fr.years.iter_mut().find(|x| x.0 == y) {
        Some(x) => x.1 += hours,
        None => fr.years.push((y, hours)),
    }
}

/// Sets how hard you work from this week on.
pub fn set_work(w: &mut World, k: &str) -> Result<String, String> {
    readers::you(w).ok_or("Start a career first.")?;
    let wk = Work::from_key(k).ok_or("No such work level.")?;
    let top = week_work(w);
    w.scouting.film.week_work = Some((monday(w.today), if wk.hours() > top.hours() { wk } else { top }));
    w.scouting.film.work = wk;
    Ok(format!("{}: about {:.0} hours a week. {:.0} film hours this week.", wk.words(), wk.hours(), budget(w)))
}

/// Sets your work ethic in your profile (SK62): once a year, and it moves
/// with how you really work after that.
pub fn set_ethic(w: &mut World, v: f32) -> Result<String, String> {
    readers::you(w).ok_or("Start a career first.")?;
    let y = w.today.year();
    if w.scouting.film.ethic_year == Some(y) {
        return Err("You set your work ethic this year: it moves with how you really work until next year.".into());
    }
    w.scouting.film.ethic_year = Some(y);
    w.scouting.film.ethic = Some(v.clamp(1.0, 20.0));
    Ok(format!("Your work ethic: {:.0} of 20.", v.clamp(1.0, 20.0)))
}

/// How the staff mirror you (SK63), -1 to 1: the last eight weeks' hours
/// against a steady week. A locked-in head coach lifts his staff's film
/// work; a cruising one lets them coast.
pub fn mirror(w: &World) -> f64 {
    let v: Vec<f32> = w.scouting.film.weeks.iter().rev().take(8).map(|x| x.work.hours()).collect();
    if v.is_empty() {
        return 0.0;
    }
    let m = v.iter().sum::<f32>() / v.len() as f32;
    ((m - Work::Steady.hours()) / 30.0).clamp(-1.0, 1.0) as f64
}

/// Days your staff's film work takes, after mirroring you: a day sooner
/// under a locked-in head coach, a day later under a cruising one.
pub fn staff_days(w: &World, days: i32) -> i32 {
    let m = mirror(w);
    (days
        - if m >= 0.3 {
            1
        } else if m <= -0.3 {
            -1
        } else {
            0
        })
    .max(1)
}

/// The week turns over: last week logged, wear from hours past what your
/// ethic carries, your ethic moving with how you really work (SK62),
/// burnout, the word around the building (SK63). A worn-out coach is sent
/// home by the health roll on your energy (coach life CL5).
pub(crate) fn week(w: &mut World, d: Date) {
    let Some(_) = readers::you(w) else { return };
    let last = d.add(-7);
    let film = w.scouting.own.film_week.filter(|x| x.0 == last).map_or(0.0, |x| x.1);
    let work = match w.scouting.film.week_work {
        Some((wk, x)) if wk == last && x.hours() > w.scouting.film.work.hours() => x,
        _ => w.scouting.film.work,
    };
    let e = ethic(w);
    // An ordinary ethic (12) carries a steady 65-hour week without wear.
    let cap = Work::Steady.hours() + 2.0 * (e as f32 - 12.0);
    // The ground hours you host past what a week carries count too (one
    // ledger, Ground lane G3); a week off counts none.
    let off = crate::world::ground::week::off_now(w);
    // The nights your staff took off you are hours you didn't work (coach
    // life CL1).
    let hours = if off {
        0.0
    } else {
        work.hours() + crate::world::ground::week::booked_over(w, last) - crate::world::folk::you::freed_hours(w, last)
    };
    let b = budget_on(w, last.add(6), work);
    // Sandbox mode's fresh eye: long weeks wear nothing (a worn eye still
    // recovers) and nobody is sent home.
    let fresh = w.sandbox(Switch::FreshEye);
    let fr = &mut w.scouting.film;
    fr.week_work = Some((d, fr.work));
    fr.weeks.push(Week { monday: last, work, film, budget: b });
    if fr.weeks.len() > 156 {
        fr.weeks.remove(0);
    }
    fr.wear = if hours > cap {
        if fresh { fr.wear } else { (fr.wear + (hours - cap) / 150.0).min(1.0) }
    } else {
        (fr.wear - (cap - hours) / 100.0 - 0.03).max(0.0)
    };
    // Your ethic moves with how you really work: about a point a year of
    // locked-in weeks, less for cruising.
    let drift = 0.02 * (hours - Work::Steady.hours()) / 15.0;
    fr.ethic = Some((e as f32 + drift).clamp(1.0, 20.0));
    let wear = fr.wear;
    // A long run of worn weeks costs some of your drive (burnout). Being
    // sent home worn out is the health roll's, on your energy (coach life
    // CL5, `folk::you`, `worn_roll`): one exhaustion, not one here and one
    // there. Missed dinners are the evening pool's: they come from your
    // nights, not your eye.
    let worn = !fresh
        && w.scouting.film.weeks.iter().rev().take(6).filter(|x| x.work == Work::Junkie).count() >= 6
        && wear >= 0.95;
    if worn {
        let e = ethic(w) as f32;
        w.scouting.film.ethic = Some((e - 1.0).max(1.0));
        w.scouting.film.work = Work::Steady;
        w.scouting.film.wear = 0.6;
        crate::world::folk::post_mine(
            w,
            d,
            crate::calendar::Loudness::Medium,
            false,
            "film: burnout",
            "Burned out: you dropped back to a steady week, and some of the old drive went with it.",
        );
    }
    // The word gets around (SK63): ten weeks of 80 hours or more in the
    // last twelve, and your boss hears "first one in the building".
    let long = w.scouting.film.weeks.iter().rev().take(12).filter(|x| x.work.hours() >= 80.0).count();
    let since = w.scouting.film.word.map_or(9999, |x| x.days_to(d));
    if long >= 10 && since >= 180 {
        w.scouting.film.word = Some(d);
        if let Some(t) = crate::world::folk::Team::seat(w) {
            let b = crate::world::folk::boss::boss(w, t);
            w.folk.mine.nudge(b.key(), 0.02);
        }
        crate::world::folk::post_mine(
            w,
            d,
            crate::calendar::Loudness::Small,
            false,
            "film: word",
            "Word around the building: you're the first one in and the last one out. Your boss has heard it.",
        );
    }
}
