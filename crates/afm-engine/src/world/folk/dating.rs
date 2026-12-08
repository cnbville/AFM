//! Meeting someone (coach life lane CL3, `docs/design/coach-life.md`, item
//! 3 and answer 1; Cain, 2026-12-05: "agree on all"): the people in your
//! town, the ways coaches meet them, and dating.
//!
//! - **Who you meet**: while you have nobody (no partner, nobody you're
//!   seeing, past the first months after a loss or a divorce), each night
//!   can bring someone, at a rate read from your age, your town and your
//!   children at home. The way you meet is the real mix by era (lane CL2's
//!   `how_met`, after Rosenfeld, Thomas and Hausen 2019), told the way
//!   coaches meet people: a staff wife sets you up, your friend from home
//!   does at the holidays, someone at your school or the university, a
//!   night out, church, an app, your mother, a neighbor. Most ways need a
//!   free evening: a coach at the office every night meets people only at
//!   work and online.
//! - **She is a full person**, drawn when you meet (lane CL2's `Partner`):
//!   a name by heritage and era, her age from the real gap, where she grew
//!   up, her work, her makeup on the people engine's scale, her wants, her
//!   best friend, and what she remembers of you. How well you two fit is
//!   hidden; how she feels about it moves with every date.
//! - **Dating takes evenings** (answer 2): a date is a night in your
//!   evening pool (`you::Night::Date`). In a week that owes late nights, a
//!   date takes one: five hours off the week's film, the way a night your
//!   staff takes does. A night the calendar takes (a road trip, the hotel,
//!   a game) cancels it, and she notices.
//! - **It grows or fades** with the time you give, how you treat her and
//!   how well you fit: a first date, a second, she asks where it's going,
//!   and you're together; or she stops answering, or you end it. Measured
//!   against Rosenfeld's couples (`tests::dating`): most new relationships
//!   end inside a year, fewer each year after.
//! - **Dates are talks** (answer 1): with a usable key the meeting and the
//!   dates play on the live talk (`persona::meetings`, `Them::Drawn` of
//!   kind `Partner`), typed in your own words, and what each line does to
//!   her lands on how she feels; without one, written choices.
//!
//! Engagement, the wedding and everything after are lane CL4
//! (`life_events`), which takes over from the stage Together. Nothing here
//! reads or moves your coach's ratings. Every size is Claude's, proposed,
//! not confirmed, unless a source is named.

use crate::calendar::{Date, Loudness, Weekday};
use crate::rng::Rng;
use crate::world::World;
use crate::world::coach::Employer;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::wants::Kind as WhoKind;

use super::scene::{self, Kind, PickKind, Scene};
use super::you::Night;
use super::your_people::{self as yp, Met, Pal, Partner, Place, Saw, Work};

/// The scene's kind of moment (`Scene.b`): meeting her, a date, and her
/// asking where it's going.
pub const MEET: u64 = 1;
pub const DATE: u64 = 2;
pub const ASKS: u64 = 3;

/// People a year you could ask out: single, in your thirties, with your
/// evenings free and an ordinary town around you. Proposed, not confirmed.
pub const MEET_YEAR: f64 = 6.0;
/// Days after a loss and after a divorce before you meet anyone, and after
/// something you were seeing ended. Proposed, not confirmed.
pub const AFTER_LOSS: i32 = 365;
pub const AFTER_DIVORCE: i32 = 180;
pub const AFTER_BREAKUP: i32 = 21;
/// Adults who go to church weekly or almost weekly (Gallup, 2021-23: 30%).
pub const CHURCH: f64 = 0.30;
/// How well two people fit, drawn: 0.52 give or take 0.16.
pub const FIT_MEAN: f64 = 0.52;
pub const FIT_SD: f64 = 0.16;
/// She says yes to a first date at this much, a second at this, and ends
/// it below the last.
pub const FIRST_YES: f32 = 0.42;
pub const SECOND_YES: f32 = 0.54;
pub const KEEP: f32 = 0.38;
/// The weekly chance it ends whatever happened that week: highest early,
/// falling to a floor (`fade`): 0.045 x e^(-weeks/40) + 0.0035, times
/// e^(-4 x (feel - 0.55)). Sized on the class of couples in `tests::dating`
/// to Rosenfeld's: about 56% of new relationships end inside a year (his
/// 60% of couples under two months), about a quarter of the year-old ones
/// the next.
pub const FADE_EARLY: f64 = 0.045;
pub const FADE_WEEKS: f64 = 40.0;
pub const FADE_FLOOR: f64 = 0.0035;
pub const FADE_FEEL: f64 = 4.0;
/// She asks where it's going after this many weeks (Ipsos: three months is
/// when most think it's time), at this much feeling, at this weekly chance.
pub const ASK_WEEKS: i32 = 8;
pub const ASK_FEEL: f32 = 0.6;
pub const ASK_CHANCE: f64 = 0.3;
/// Past this many weeks without being together, it fizzles at this weekly
/// chance.
pub const DRIFT_WEEKS: i32 = 26;
pub const DRIFT_CHANCE: f64 = 0.05;
/// What a cancelled date costs: yours, and the calendar's.
pub const CANCEL_COST: f32 = 0.06;
pub const CALLED_COST: f32 = 0.04;
/// The most a typed line on a date moves her, down and up: the date's own
/// written choices' worst and best. Proposed, not confirmed.
pub const LINE_DOWN: f32 = -0.06;
pub const LINE_UP: f32 = 0.05;
/// The most people you've dated kept on your record.
pub const DATED_KEEP: usize = 12;

/// Where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stage {
    /// You met: you haven't asked her out yet.
    Met,
    /// You asked her out: the first date is planned.
    Asked,
    /// Seeing each other.
    Dating,
    /// Just the two of you.
    Together,
}

/// Someone you're seeing.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Seeing {
    /// Her, a full person (lane CL2's partner: met and how set, never
    /// engaged or married here).
    pub her: Partner,
    pub stage: Stage,
    /// How you met, in your own words ("Coach Diaz's wife set you up").
    pub story: String,
    /// How she feels about it, 0-1: an engine number, never shown.
    pub feel: f32,
    /// How well you fit, 0-1: hidden and fixed.
    pub fit: f32,
    /// She likes football.
    pub football: bool,
    pub dates: u16,
    /// The next date, planned on a free night.
    pub next: Option<Date>,
    /// The last date you kept.
    pub last: Option<Date>,
    /// Dates you cancelled, and dates the calendar took.
    pub cancelled: u16,
    pub called: u16,
    /// The day you became just the two of you.
    pub together: Option<Date>,
    /// She last asked where it's going, and the times you said you weren't
    /// ready.
    pub asked: Option<Date>,
    pub not_ready: u8,
    /// Her key in talks (`Them::Drawn(Partner, key)`): the day you met.
    pub key: u64,
}

/// Someone you dated, kept on your record.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Dated {
    pub first: String,
    pub last: String,
    pub she: bool,
    pub met: Date,
    pub how: Met,
    pub ended: Date,
    pub dates: u16,
    /// You were together.
    pub together: bool,
    /// You ended it.
    pub by_you: bool,
    /// Why, in words.
    pub why: String,
    /// You were engaged (lane CL4).
    #[serde(default)]
    pub engaged: bool,
}

// ---------------------------------------------------------------------------
// Reading it.

/// The person you're seeing.
pub fn seeing(w: &World) -> Option<&Seeing> {
    yp::people(w).and_then(|p| p.seeing.as_ref())
}

fn seeing_mut(w: &mut World) -> Option<&mut Seeing> {
    w.career.as_mut().filter(|c| c.people.drawn).and_then(|c| c.people.seeing.as_mut())
}

/// The people you've dated, oldest first.
pub fn dated(w: &World) -> &[Dated] {
    yp::people(w).map_or(&[], |p| p.dated.as_slice())
}

/// Her, in talks: the person you're seeing, when the key is hers.
pub fn her_of(w: &World, who: Them) -> Option<&Seeing> {
    match who {
        Them::Drawn(WhoKind::Partner, k) => seeing(w).filter(|s| s.key == k),
        _ => None,
    }
}

/// Her name in talks.
pub fn name(w: &World, who: Them) -> Option<String> {
    her_of(w, who).map(|s| s.her.first.clone())
}

/// Her in talks.
pub fn them(s: &Seeing) -> Them {
    Them::Drawn(WhoKind::Partner, s.key)
}

/// A date is planned for day `d`.
pub fn date_on(w: &World, d: Date) -> bool {
    seeing(w).is_some_and(|s| s.next == Some(d))
}

/// The date nights of the week of `mon`: the dates you kept and the one
/// still planned.
pub fn date_nights(w: &World, mon: Date) -> u32 {
    let Some(c) = w.career.as_ref() else { return 0 };
    let end = mon.add(6);
    let kept = c.life.nights.iter().filter(|(d, n)| *d >= mon && *d <= end && *n == Night::Date).count() as u32;
    let planned = seeing(w)
        .and_then(|s| s.next)
        .filter(|&d| d >= mon && d <= end && !c.life.nights.iter().any(|x| x.0 == d))
        .map_or(0, |_| 1);
    // Your anniversary night out still to come this week (lane CL4).
    let anniversary = (0..7)
        .map(|k| mon.add(k))
        .filter(|&d| !c.life.nights.iter().any(|x| x.0 == d) && super::life_events::anniversary_night(w, d))
        .count() as u32;
    kept + planned + anniversary
}

/// Where it stands, in words.
pub fn stage_words(s: &Seeing) -> &'static str {
    match s.stage {
        Stage::Met => "Someone you met",
        Stage::Asked => "A first date coming up",
        Stage::Dating => "Seeing each other",
        Stage::Together => "Together",
    }
}

/// How it's going, in words for your page: what you can read from her,
/// never the number.
pub fn feel_words(s: &Seeing) -> &'static str {
    match (s.stage, s.feel, s.her.she) {
        (Stage::Met | Stage::Asked, _, _) => "You haven't been out yet",
        (_, f, true) if f >= 0.72 => "She lights up when you walk in",
        (_, f, false) if f >= 0.72 => "He lights up when you walk in",
        (_, f, _) if f >= 0.58 => "It's going well",
        (_, f, _) if f >= 0.45 => "Still finding out",
        (_, _, true) => "She's been quieter lately",
        (_, _, false) => "He's been quieter lately",
    }
}

/// A date tonight: planned, or already kept (you held its scene).
pub fn date_tonight(w: &World, d: Date) -> bool {
    seeing(w).is_some_and(|s| s.next == Some(d) || s.last == Some(d))
}

// ---------------------------------------------------------------------------
// The weekly step, pure: how she feels and whether it ends.

/// The week's step on how she feels: back toward how well you fit, less
/// for the weeks without a date by how much she wants your time, and a
/// little drift.
pub fn week_feel(feel: f32, fit: f32, weeks_without: i32, wants_time: f32, noise: f64) -> f32 {
    let lonely =
        if weeks_without >= 2 { 0.03 * (weeks_without - 1).min(4) as f32 * (0.6 + 0.8 * wants_time) } else { 0.0 };
    (feel + 0.08 * (fit + 0.04 - feel) - lonely + noise as f32).clamp(0.0, 1.0)
}

/// The weekly chance it ends whatever happened that week (`FADE_*`).
pub fn fade(weeks: i32, feel: f32) -> f64 {
    (FADE_EARLY * (-(weeks.max(0) as f64) / FADE_WEEKS).exp() + FADE_FLOOR) * (-FADE_FEEL * (feel as f64 - 0.55)).exp()
}

/// A date: she learns how well you fit (half the way on a first date, a
/// quarter after), and how you spent it counts.
pub fn date_feel(feel: f32, fit: f32, first: bool, how: f32, noise: f64) -> f32 {
    let k = if first { 0.5 } else { 0.25 };
    (feel + k * (fit - feel) + how + noise as f32).clamp(0.0, 1.0)
}

/// First impressions: part of how well you fit shows the night you meet.
pub fn first_feel(fit: f32, noise: f64) -> f32 {
    (0.5 + 0.4 * (fit - 0.5) + noise as f32).clamp(0.0, 1.0)
}

// ---------------------------------------------------------------------------
// Who you meet.

/// A stream of its own for each moment, from the career's seed: a career
/// replays exactly and nothing is taken from the world's randomness.
fn stream(w: &World, salt: u64, d: Date) -> Rng {
    let seed = w.career.as_ref().map_or(0, |c| c.seed);
    yp::stream(seed, 0xDA7E_0000_0000 ^ salt << 32 ^ d.0 as u64)
}

/// You go to church (Gallup's 30%, keyed to your career).
pub fn churchgoer(w: &World) -> bool {
    let seed = w.career.as_ref().map_or(0, |c| c.seed);
    yp::stream(seed, 0xC4C4).chance(CHURCH)
}

/// You're open to meeting someone today: nobody now, and past the first
/// months after a loss, a divorce or a breakup.
pub fn looking(w: &World, d: Date) -> bool {
    let Some(p) = yp::people(w) else { return false };
    if p.partner.is_some() || p.seeing.is_some() {
        return false;
    }
    // A broken engagement weighs like a divorce (lane CL4).
    if p.dated.last().is_some_and(|x| x.ended.days_to(d) < if x.engaged { AFTER_DIVORCE } else { AFTER_BREAKUP }) {
        return false;
    }
    !p.formers.iter().any(|f| {
        let since = f.ended.days_to(d);
        match f.how {
            yp::Ended::Died => since < AFTER_LOSS,
            yp::Ended::Divorced => since < AFTER_DIVORCE,
            yp::Ended::Parted => false,
        }
    })
}

/// The town you live in: your team's, else home.
pub fn your_town(w: &World) -> Place {
    let job = w.career.as_ref().and_then(|c| w.coaches.get(c.coach)).and_then(|c| c.job);
    match job.map(|j| j.employer) {
        Some(Employer::College(p)) => Place { town: w.programs[p].city.clone(), state: w.programs[p].state },
        Some(Employer::HighSchool(h)) => Place { town: w.high_schools[h].town.clone(), state: w.high_schools[h].state },
        Some(e @ Employer::Nfl(t)) => {
            let town = crate::world::franchise::era_in(w, t, w.year).map_or(String::new(), |x| x.city.to_string());
            Place { town, state: crate::world::front_office::market::state_of(w, e).unwrap_or(0) }
        }
        _ => w.career.as_ref().map_or_else(Place::default, |c| Place {
            town: c.you.profile.hometown.split(',').next().unwrap_or("").trim().to_string(),
            state: c.you.home_state,
        }),
    }
}

/// How many people live there (the towns' own table), when the table has
/// the town.
fn population(w: &World, p: &Place) -> Option<u32> {
    let code = w.states.get(p.state)?.code.as_str();
    crate::world::high_school::state_towns(code)
        .iter()
        .find(|t| t.town.eq_ignore_ascii_case(&p.town))
        .map(|t| t.population)
}

/// The day's chance of meeting someone, before the way: `MEET_YEAR` a year,
/// by your age (fewer single people your age as you get older), your town
/// (fewer people in a small one) and children at home. Proposed, not
/// confirmed.
pub fn meet_chance(w: &World, d: Date) -> f64 {
    let Some(c) = w.career.as_ref() else { return 0.0 };
    let age = c.you.age_on(d) as i32;
    let by_age = match age {
        a if a < 30 => 1.15,
        a if a < 40 => 1.0,
        a if a < 50 => 0.8,
        a if a < 60 => 0.6,
        _ => 0.45,
    };
    let by_town = match population(w, &your_town(w)) {
        Some(n) if n < 5_000 => 0.7,
        Some(n) if n < 25_000 => 0.85,
        Some(n) if n < 100_000 => 1.0,
        Some(_) => 1.15,
        None => 1.0,
    };
    let kids = if yp::children(w).iter().any(|k| k.at_home(d.year())) { 0.85 } else { 1.0 };
    MEET_YEAR / 365.0 * by_age * by_town * kids
}

/// Ways that need a free evening (all but work and an app).
fn needs_free(m: Met) -> bool {
    !matches!(m, Met::Work | Met::Online)
}

/// Tonight: someone you could ask out, maybe.
fn meet_tonight(w: &mut World, d: Date, n: Night) {
    if !looking(w, d) || w.career.as_ref().is_none_or(|c| c.started > d) {
        return;
    }
    if super::roll(w, 0xDA7E_4EE7, d.0 as u64) >= meet_chance(w, d) {
        return;
    }
    let Some(c) = w.career.as_ref() else { return };
    let me = yp::me_of(w, c);
    let age = c.you.age_on(d) as i32;
    let mut r = stream(w, 1, d);
    let how = yp::how_met(d.year(), age, me.went, &mut r);
    // Most ways need a night out of the office; church needs a Sunday and
    // a churchgoer; school is behind you.
    let free = n.home() || n == Night::Off;
    if (needs_free(how) && !free)
        || (how == Met::Church && (d.weekday() != Weekday::Sun || !churchgoer(w)))
        || how == Met::School
    {
        return;
    }
    meet(w, d, how, &mut r);
}

/// You meet someone tonight, this way: she is drawn, and the meeting is a
/// scene tomorrow (asked out or let go). Its scene's id.
pub fn meet_by(w: &mut World, d: Date, how: Met) -> Option<u32> {
    w.career.as_ref()?;
    let mut r = stream(w, 4, d);
    meet(w, d, how, &mut r)
}

fn meet(w: &mut World, d: Date, how: Met, r: &mut Rng) -> Option<u32> {
    let s = draw(w, d, how, r);
    let id_key = s.key;
    let (scene_title, story) = (format!("Someone you met: {}", s.her.first), s.story.clone());
    let work = s.her.work.map_or(String::new(), |j| format!(" {} {}.", cap_first(yp::she_he(s.her.she)), j.words()));
    let about = format!("{story} {} is {}, from {}.{work}", s.her.first, s.her.age_on(d), s.her.from.words(w));
    if let Some(c) = w.career.as_mut() {
        c.people.seeing = Some(s);
    }
    let mut sc = Scene::new(Kind::Date, d.add(1), scene_title);
    sc.b = MEET;
    sc.a = id_key;
    sc.stops = false;
    sc.place = meet_place(how);
    sc.narrate(about);
    Some(scene::add(w, sc))
}

fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

fn meet_place(how: Met) -> String {
    match how {
        Met::Online => "A dating app".into(),
        Met::Work => "At work".into(),
        Met::Church => "After church".into(),
        _ => "Out in town".into(),
    }
}

/// Her, drawn the night you meet: lane CL2's draws for a partner, read
/// from you now and your town.
fn draw(w: &World, d: Date, how: Met, r: &mut Rng) -> Seeing {
    let c = w.career.as_ref().expect("a career");
    let me = yp::me_of(w, c);
    let p = yp::people(w);
    // Who you're drawn to: the setup page's "Wife or husband" when given,
    // else the partner before's, else the other sex from yours.
    let she = c.you.profile.spouse_she.or_else(|| p.and_then(|p| p.formers.last()).map(|f| f.she)).unwrap_or(!me.she);
    let g = yp::gap(r);
    let shift = match (me.she, she) {
        (false, true) => g,
        (true, false) => -g,
        _ => {
            if r.chance(0.5) {
                g.abs()
            } else {
                -g.abs()
            }
        }
    };
    let mut born = me.born.add(yp::years(shift as f64) + r.int(-120, 120));
    // At least 22.
    let oldest = Date::ymd(d.year() - 22, d.month(), 1);
    if born > oldest {
        born = oldest.add(-r.int(0, 700));
    }
    let heritage = yp::heritage_of_spouse(&me, d.year(), r);
    let (first, last) = yp::name_for(heritage, born.year(), she, r);
    let town = your_town(w);
    // Where she grew up: here half the time, else anywhere.
    let from = if r.chance(0.5) {
        if r.chance(0.5) { town.clone() } else { yp::place_in(w, town.state, r) }
    } else {
        let s = yp::any_state(w, r);
        yp::place_in(w, s, r)
    };
    let level = w.seat_team().map(|x| x.0);
    let work = if how == Met::Work {
        Some(match level {
            Some(crate::calendar::Level::HighSchool) => Work::Teacher,
            Some(crate::calendar::Level::Nfl) => {
                *r.pick(&[Work::Marketing, Work::Admin, Work::HumanResources, Work::Finance, Work::Therapist])
            }
            _ => *r.pick(&[Work::Admin, Work::Counselor, Work::Marketing, Work::Teacher, Work::HumanResources]),
        })
    } else {
        yp::works(she, r).then(|| yp::work_for(she, r))
    };
    let m = yp::makeup(r);
    let wants = yp::wants(&m, work, r);
    let pal_she = if she { r.chance(0.9) } else { r.chance(0.15) };
    let (pf, pl) = yp::name_for(heritage, born.year(), pal_she, r);
    let friends = vec![Pal { first: pf, last: pl, place: from.clone(), since: born.year() + r.int(6, 17) }];
    let story = story(w, d, how, &first, she, r);
    let fit = (FIT_MEAN + FIT_SD * r.normal(0.0, 1.0)).clamp(0.02, 0.98) as f32;
    let feel = first_feel(fit, 0.05 * r.normal(0.0, 1.0));
    // Football fans (proposed, not confirmed: about half).
    let football = r.chance(if she { 0.45 } else { 0.7 });
    Seeing {
        her: Partner {
            first,
            last: last.clone(),
            born_last: last,
            she,
            born,
            heritage,
            from,
            met: d,
            how,
            engaged: None,
            married: None,
            work,
            makeup: m,
            wants,
            friends,
            memory: Vec::new(),
            fit: None,
            lives_in: None,
        },
        stage: Stage::Met,
        story,
        feel,
        fit,
        football,
        dates: 0,
        next: None,
        last: None,
        cancelled: 0,
        called: 0,
        together: None,
        asked: None,
        not_ready: 0,
        key: d.0 as u64,
    }
}

/// How you met, the way coaches meet people: a friend's set-up is a staff
/// wife's in season and in your town, your friend from home's at the
/// holidays and in the summer.
fn story(w: &World, d: Date, how: Met, first: &str, she: bool, r: &mut Rng) -> String {
    let her = yp::her_his(she);
    match how {
        Met::Friends => {
            let staff = super::Team::seat(w)
                .map(|t| super::facts::assistants(w, t))
                .unwrap_or_default()
                .into_iter()
                .map(|x| x.0)
                .find(|&c| super::life::family(w, c).0);
            let home = yp::people(w).and_then(|p| p.friends.iter().find(|f| f.tie == yp::Tie::Home));
            let holidays = matches!(d.month(), 6 | 7 | 12);
            match (staff, home) {
                (_, Some(f)) if holidays && r.chance(0.4) => {
                    format!("Back home, {} set you up with {first}, a friend of a friend.", f.first)
                }
                (Some(c), _) if r.chance(0.6) => {
                    let last = w.coaches[c].name.split_whitespace().last().unwrap_or("").to_string();
                    format!("Coach {last}'s wife set you up with {first}, a friend of hers.")
                }
                _ => format!("Friends in town introduced you to {first}."),
            }
        }
        Met::Work => match w.seat_team().map(|x| x.0) {
            Some(crate::calendar::Level::HighSchool) => format!("{first} teaches down the hall from you."),
            Some(crate::calendar::Level::Nfl) => format!("You met {first}, who works for the club."),
            _ => format!("You met {first}, who works at the university."),
        },
        Met::Church => format!("You met {first} at church."),
        Met::Online => {
            if d.year() >= 2012 {
                format!("You matched with {first} on a dating app.")
            } else {
                format!("You met {first} on a dating site.")
            }
        }
        Met::Family => {
            let mom = yp::your_elders(w).any(|e| e.kin == yp::Kin::Mother);
            if mom {
                format!("Your mother set you up with {first}, a friend's {}.", if she { "daughter" } else { "son" })
            } else {
                format!("Family set you up with {first}.")
            }
        }
        Met::Neighbors => format!("{first} lives on your street."),
        Met::College => format!("You met {first} on campus."),
        Met::School => format!("You knew {first} from school."),
        Met::Out => {
            let place = *r.pick(&[
                "at a restaurant on your night off",
                "at the gym",
                "at a friend's wedding",
                "at a high school game in town",
                "at a coffee shop near your place",
                "at a charity dinner",
            ]);
            let _ = her;
            format!("You met {first} {place}.")
        }
    }
}

// ---------------------------------------------------------------------------
// The evening pool: planning a date.

/// The first free night from `from` on, a Friday or Saturday in the first
/// week if one is free, else the first free night in ten days.
fn free_night(w: &World, from: Date) -> Option<Date> {
    let free: Vec<Date> = (0..10).map(|k| from.add(k)).filter(|&x| super::you::free_night(w, x)).collect();
    free.iter()
        .copied()
        .find(|x| from.days_to(*x) < 7 && matches!(x.weekday(), Weekday::Fri | Weekday::Sat))
        .or_else(|| free.first().copied())
}

/// Plans the next date `gap` days on at the earliest.
fn plan(w: &mut World, after: Date, gap: i32) -> Option<Date> {
    let next = free_night(w, after.add(gap));
    if let Some(s) = seeing_mut(w) {
        s.next = next;
    }
    next
}

// ---------------------------------------------------------------------------
// The day's steps.

/// 5 AM: a date tonight is a scene when it matters (the first three, then
/// about one a month, and every date after she has something on her mind).
pub(crate) fn dawn(w: &mut World, d: Date) {
    let Some(s) = seeing(w) else { return };
    if s.next != Some(d) {
        return;
    }
    let minded =
        s.her.memory.last().is_some_and(|m| matches!(m.saw, Saw::Cancelled | Saw::Called) && m.date.days_to(d) < 21);
    if !(s.dates < 3 || s.dates % 4 == 3 || minded) {
        return;
    }
    let her = s.her.first.clone();
    let nth = match s.dates {
        0 => "A first date".to_string(),
        1 => "A second date".to_string(),
        _ => "A night out".to_string(),
    };
    let town = your_town(w).town;
    let mut sc = Scene::new(Kind::Date, d, format!("{nth} with {her}"));
    sc.b = DATE;
    sc.a = s.key;
    sc.stops = true;
    sc.minute = Some(19 * 60);
    sc.place = if town.is_empty() { "Dinner, 7:00 PM".into() } else { format!("Dinner in {town}, 7:00 PM") };
    scene::add(w, sc);
}

/// 10:30 PM: a date kept or lost, and on a night with nobody, maybe
/// someone new.
pub(crate) fn night(w: &mut World, d: Date, n: Night) {
    if w.career.is_none() {
        return;
    }
    if let Some(s) = seeing(w)
        && s.next == Some(d)
    {
        if n == Night::Date {
            kept(w, d);
        } else {
            called(w, d, n);
        }
    }
    meet_tonight(w, d, n);
}

/// A date kept: she learns how well you fit, and the next one is planned
/// when she wants one.
fn kept(w: &mut World, d: Date) {
    let Some(s) = seeing(w) else { return };
    if s.last == Some(d) {
        return;
    }
    let noise = 0.05 * stream(w, 2, d).normal(0.0, 1.0);
    let first = s.dates == 0;
    let feel = date_feel(s.feel, s.fit, first, 0.0, noise);
    after_date(w, d, feel);
}

/// The date's own move on how she feels, then where it goes from here.
fn after_date(w: &mut World, d: Date, feel: f32) {
    let Some(s) = seeing_mut(w) else { return };
    s.feel = feel;
    s.dates += 1;
    s.last = Some(d);
    s.next = None;
    if s.stage == Stage::Asked {
        s.stage = Stage::Dating;
    }
    let (dates, feel, her) = (s.dates, s.feel, s.her.first.clone());
    if dates == 1 {
        yp::remember(w, d, Saw::Date);
    }
    let bar = if dates == 1 { SECOND_YES } else { KEEP };
    if feel < bar {
        let why =
            if dates == 1 { "never answered your text about a second date" } else { "told you it wasn't working" };
        end(w, d, false, format!("{her} {why}"));
        return;
    }
    plan(w, d, 5);
}

/// A date the night took: the calendar (a trip, the hotel, a game) or your
/// health. She notices, a little.
fn called(w: &mut World, d: Date, n: Night) {
    let why = match n {
        Night::Road => "you were on the road",
        Night::Team | Night::Game => "you were with the team",
        Night::Resting => "you were home sick",
        Night::Office => "you stayed at the office",
        _ => "the night got away from you",
    };
    let Some(s) = seeing_mut(w) else { return };
    let cost = if n == Night::Office { CANCEL_COST } else { CALLED_COST };
    s.feel = (s.feel - cost).max(0.0);
    s.called += 1;
    s.next = None;
    let her = s.her.first.clone();
    let first = s.dates == 0;
    let saw = if n == Night::Office { Saw::Cancelled } else { Saw::Called };
    yp::remember(w, d, saw);
    super::post_mine(w, d, Loudness::Small, false, "life: dating", &format!("You had to cancel on {her}: {why}."));
    // A first date called off is one more try, at most.
    if first && seeing(w).is_some_and(|s| s.called + s.cancelled >= 2) {
        end(w, d, false, format!("{her} stopped trying to find a night with you"));
        return;
    }
    plan(w, d, 1);
}

/// Sunday night: how she feels moves with the week, it may end, she may
/// ask where it's going, and a first date that never found a night fades.
pub(crate) fn week(w: &mut World, d: Date) {
    let Some(s) = seeing(w) else { return };
    let (met, her) = (s.her.met, s.her.first.clone());
    match s.stage {
        // Waiting on you: the meeting's scene lets her go.
        Stage::Met => return,
        Stage::Asked => {
            if met.days_to(d) > 28 {
                end(w, d, false, format!("You and {her} never found a night for a first date"));
            } else if s.next.is_none() {
                plan(w, d, 1);
            }
            return;
        }
        _ => {}
    }
    let weeks = met.days_to(d) / 7;
    let since = s.last.map_or(weeks, |x| x.days_to(d) / 7);
    let noise = 0.03 * super::roll_n(w, 0xDA7E_3EE6, d.0 as u64);
    let feel = week_feel(s.feel, s.fit, since, s.her.wants.time, noise);
    let (stage, asked, together) = (s.stage, s.asked, s.together);
    if let Some(s) = seeing_mut(w) {
        s.feel = feel;
    }
    // It ends: she's done, or it fades whatever happened this week.
    let u = super::roll(w, 0xDA7E_E2D5, d.0 as u64);
    if feel < KEEP && u < 0.5 {
        end(w, d, false, format!("{her} told you it wasn't working"));
        return;
    }
    let _ = together;
    if u < fade(weeks, feel) + if feel < KEEP { 0.5 } else { 0.0 } {
        let why = fade_why(w, d, seeing(w).is_some_and(|s| s.her.she));
        end(w, d, false, format!("{her} {why}"));
        return;
    }
    if stage == Stage::Dating {
        let ask = asked.is_none_or(|a| a.days_to(d) >= 42);
        if weeks >= ASK_WEEKS && feel >= ASK_FEEL && ask && super::roll(w, 0xDA7E_A5C5, d.0 as u64) < ASK_CHANCE {
            asks(w, d);
        } else if weeks >= DRIFT_WEEKS && super::roll(w, 0xDA7E_D21F, d.0 as u64) < DRIFT_CHANCE {
            end(w, d, false, format!("You and {her} drifted apart: it never became anything more"));
            return;
        }
    }
    if seeing(w).is_some_and(|s| s.next.is_none()) {
        plan(w, d, 1);
    }
}

fn fade_why(w: &World, d: Date, she: bool) -> &'static str {
    match stream(w, 3, d).int(0, 3) {
        0 if she => "told you she'd met someone else",
        0 => "told you he'd met someone else",
        1 => "said the timing wasn't right",
        2 => "said you want different things",
        _ => "let it fade: the calls came less often",
    }
}

/// She asks where this is going.
fn asks(w: &mut World, d: Date) {
    let Some(s) = seeing(w) else { return };
    let (her, key) = (s.her.first.clone(), s.key);
    if let Some(s) = seeing_mut(w) {
        s.asked = Some(d);
    }
    let mut sc = Scene::new(Kind::Date, d.add(1), format!("{her} asks where this is going"));
    sc.b = ASKS;
    sc.a = key;
    sc.stops = false;
    sc.minute = Some(20 * 60);
    sc.place = "On the phone".into();
    scene::add(w, sc);
}

/// It ends: she goes on your record, and you hear it. `why` is the whole
/// sentence, without its full stop.
pub(crate) fn end(w: &mut World, d: Date, by_you: bool, why: impl Into<String>) {
    let why_words: String = why.into();
    let Some(c) = w.career.as_mut() else { return };
    let Some(s) = c.people.seeing.take() else { return };
    c.people.dated.push(Dated {
        first: s.her.first.clone(),
        last: s.her.last.clone(),
        she: s.her.she,
        met: s.her.met,
        how: s.her.how,
        ended: d,
        dates: s.dates,
        together: s.together.is_some(),
        by_you,
        why: why_words.clone(),
        engaged: false,
    });
    if c.people.dated.len() > DATED_KEEP {
        c.people.dated.remove(0);
    }
    // The scenes about her close.
    for x in w.folk.scenes.iter_mut().filter(|x| x.kind == Kind::Date && x.a == s.key && !x.done) {
        x.outcome.push("It ended before this came around.".into());
        x.end();
    }
    let loud = if s.together.is_some() { Loudness::Medium } else { Loudness::Small };
    super::post_mine(w, d, loud, false, "life: dating", &format!("{why_words}."));
}

/// You took a job somewhere else: early on it ends; together, she decides
/// whether to come, by how she feels, how rooted she is and whether her
/// work travels.
pub(crate) fn moved(w: &mut World, d: Date, to: Option<usize>) {
    let Some(s) = seeing(w) else { return };
    let place = to
        .and_then(|x| w.states.get(x))
        .map_or("a new state".to_string(), |x| super::facts::state_name(&x.code).to_string());
    if s.stage == Stage::Met {
        drop_her(w);
        return;
    }
    if s.stage != Stage::Together {
        let her = s.her.first.clone();
        end(w, d, true, format!("It ended with {her} when you took the job in {place}"));
        return;
    }
    let travels = s.her.work.is_none_or(|j| j.travels());
    let come = (s.feel - 0.5 * s.her.wants.stay + if travels { 0.1 } else { -0.15 }).clamp(0.05, 0.9) as f64;
    let her = s.her.first.clone();
    if super::roll(w, 0xDA7E_3077, d.0 as u64) < come {
        if let Some(s) = seeing_mut(w) {
            s.feel = (s.feel - 0.1 * s.her.wants.stay).max(0.0);
        }
        if let Some(x) = to {
            yp::remember(w, d, Saw::Moved(x));
        }
        super::post_mine(
            w,
            d,
            Loudness::Medium,
            false,
            "life: dating",
            &format!("{her} is moving to {place} with you."),
        );
    } else {
        end(w, d, false, format!("{her} stayed behind when you took the job in {place}"));
    }
}

// ---------------------------------------------------------------------------
// The scenes.

/// The written choices for each moment.
pub(crate) fn open(w: &mut World, s: &mut Scene) {
    let Some(x) = seeing(w).filter(|x| x.key == s.a) else {
        s.narrate("That's over now.");
        s.end();
        return;
    };
    let (her, she, her_word) = (x.her.first.clone(), x.her.she, yp::her_him(x.her.she));
    // Who's across: she isn't one of the world's people, so the scene names
    // her (a typed line needs someone there: `scene::takes_typed`).
    if s.who.is_empty() {
        s.who.push(scene::Who::Group(x.her.full()));
    }
    match s.b {
        MEET => {
            s.pick(870, format!("Ask {her_word} out"), "Ask", "warm", "A first date on your next free night.");
            s.pick(871, "Let it go", "Pass", "calm", "Nothing comes of it.");
        }
        ASKS => {
            s.narrate(format!("{her} wants to know if it's just the two of you now."));
            s.pick(866, "Yes. It's just us.", "Commit", "warm", "You're together.");
            s.pick(
                867,
                "I'm not ready to say that yet.",
                "Hold off",
                "calm",
                &format!("{her} hears it. Say it twice and {} may go.", yp::she_he(she)),
            );
            s.pick(865, "I don't think this is going anywhere.", "End it", "firm", "It's over.");
            if let Some(p) = s.picks.last_mut() {
                p.kind = PickKind::Final;
            }
        }
        _ => {
            s.narrate(date_line(w, x));
            if let Some(m) = x
                .her
                .memory
                .iter()
                .rev()
                .find(|m| matches!(m.saw, Saw::Cancelled | Saw::Called) && m.date.days_to(s.date) < 21)
            {
                let when = crate::calendar::date_words(m.date);
                s.narrate(format!("{her} brings up {when}, when you had to cancel."));
            }
            let (him, his) = (yp::her_him(she), yp::her_his(she));
            s.pick(860, format!("Ask about {his} week"), "Listen", "warm", &format!("You hear about {his} life."));
            s.pick(
                861,
                format!("Tell {him} where you're from"),
                "Open up",
                "warm",
                &format!("You let {him} past Coach."),
            );
            s.pick(862, "Talk about the season", "Football", "calm", "It's what's on your mind.");
            s.pick(868, "Keep it easy", "Enjoy it", "calm", "A good dinner, nothing heavy.");
            if x.last != Some(s.date) && super::you::date_costs(w, s.date) {
                s.pick(
                    864,
                    "Cancel. The office needs you tonight.",
                    "Cancel",
                    "firm",
                    "The night goes to the game plan.",
                );
            }
            if x.dates > 0 {
                s.pick(865, format!("Tell {her_word} it isn't working."), "End it", "firm", "It's over.");
                if let Some(p) = s.picks.last_mut() {
                    p.kind = PickKind::Final;
                }
            }
        }
    }
}

/// The evening, in a line: her week from her work.
fn date_line(w: &World, x: &Seeing) -> String {
    let her = &x.her.first;
    let she = yp::she_he(x.her.she);
    let week = match x.her.work {
        Some(Work::Nurse) => format!("{her} comes straight from a twelve-hour shift."),
        Some(Work::Teacher | Work::Counselor) => format!("{her} has a stack of grading waiting at home."),
        Some(Work::Lawyer | Work::Finance | Work::Accountant) => format!("{her} had a long week at work too."),
        Some(Work::Physician) => format!("{her} is on call, phone face up on the table."),
        Some(_) => format!("{her} is glad the week is over."),
        None => format!("{her} picked the place."),
    };
    let _ = (w, she);
    match x.dates {
        0 => format!("Your first night out. {week}"),
        _ => week,
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32) {
    let d = w.today;
    let Some(x) = seeing(w).filter(|x| x.key == s.a) else {
        s.end();
        return;
    };
    let her = x.her.first.clone();
    let she = x.her.she;
    let z = |v: f64| crate::world::folk::persona::makeup::Makeup::z(v) as f32;
    match code {
        870 => {
            if x.feel >= FIRST_YES {
                if let Some(y) = seeing_mut(w) {
                    y.stage = Stage::Asked;
                }
                match plan(w, d, 1) {
                    Some(n) => s.outcome.push(format!(
                        "{her} said yes. You're taking {} out on {}.",
                        yp::her_him(she),
                        n.weekday().name()
                    )),
                    None => s.outcome.push(format!("{her} said yes. Now to find a free night.")),
                }
            } else {
                s.outcome.push(format!("{her} was kind about it, but {} said no.", yp::she_he(she)));
                drop_her(w);
            }
        }
        871 => {
            s.outcome.push("You let it go.".into());
            drop_her(w);
        }
        866 => {
            if let Some(y) = seeing_mut(w) {
                y.stage = Stage::Together;
                y.together = Some(d);
                y.feel = (y.feel + 0.05).min(1.0);
            }
            yp::remember(w, d, Saw::Exclusive);
            s.outcome.push(format!("You and {her} are together."));
            super::post_mine(
                w,
                d,
                Loudness::Medium,
                false,
                "life: dating",
                &format!("You and {her} are together now."),
            );
        }
        867 => {
            let twice = x.not_ready >= 1;
            if let Some(y) = seeing_mut(w) {
                y.not_ready += 1;
                y.feel = (y.feel - if twice { 0.2 } else { 0.1 }).max(0.0);
            }
            yp::remember(w, d, Saw::NotReady);
            if twice {
                s.outcome.push(format!("{her} had heard that before."));
                end(w, d, false, format!("{her} wasn't going to wait for you to be ready"));
            } else {
                s.outcome.push(format!("{her} said {} understood. It didn't sound like it.", yp::she_he(she)));
            }
        }
        865 => {
            s.outcome.push(format!("You told {her} it wasn't working."));
            end(w, d, true, format!("You ended it with {her}"));
        }
        864 => {
            if let Some(y) = seeing_mut(w) {
                y.feel = (y.feel - CANCEL_COST).max(0.0);
                y.cancelled += 1;
                y.next = None;
            }
            yp::remember(w, d, Saw::Cancelled);
            s.outcome.push(format!("You called {her} from the office to cancel."));
            if seeing(w).is_some_and(|y| y.dates == 0 && y.cancelled + y.called >= 2) {
                end(w, d, false, format!("{her} stopped trying to find a night with you"));
            } else {
                plan(w, d, 2);
            }
        }
        _ => {
            // A date you held: how you spent it, on top of the date itself.
            let m = &x.her.makeup;
            let how = match code {
                860 => 0.035 + 0.01 * z(m.warmth),
                861 => (if x.dates < 3 { 0.02 } else { 0.04 }) + 0.015 * z(m.warmth),
                862 => {
                    if x.football {
                        0.03
                    } else {
                        -0.03
                    }
                }
                _ => 0.015,
            };
            let noise = 0.05 * stream(w, 2, d).normal(0.0, 1.0);
            let first = x.dates == 0;
            let base = if x.last == Some(s.date) { x.feel } else { date_feel(x.feel, x.fit, first, 0.0, noise) };
            let felt = (base + how).clamp(0.0, 1.0);
            s.outcome.push(match code {
                860 => format!("You asked, and you listened. {her} talked more than {} expected to.", yp::she_he(she)),
                861 => format!("You told {her} about home. Not many people get that from you."),
                862 if x.football => format!("{her} knows the game, and asked good questions."),
                862 => format!("{her} smiled through the third-down talk."),
                _ => "An easy night.".into(),
            });
            if x.last == Some(s.date) {
                if let Some(y) = seeing_mut(w) {
                    y.feel = felt;
                }
            } else {
                after_date(w, s.date, felt);
            }
            if code == 861 {
                yp::remember(w, d, Saw::OpenedUp);
            }
        }
    }
    s.end();
}

/// Never answered: you let her go; a date's night goes on without a
/// moment you held; silence on where it's going reads as not ready.
pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    s.handed = Some("nobody".into());
    match s.b {
        MEET => {
            if seeing(w).is_some_and(|x| x.key == s.a && x.stage == Stage::Met) {
                drop_her(w);
            }
            s.outcome.push("You never followed up.".into());
        }
        ASKS => {
            if seeing(w).is_some_and(|x| x.key == s.a) {
                if let Some(y) = seeing_mut(w) {
                    y.not_ready += 1;
                    y.feel = (y.feel - 0.1).max(0.0);
                }
                yp::remember(w, w.today, Saw::NotReady);
            }
            s.outcome.push("You never gave an answer. That was an answer.".into());
        }
        _ => s.outcome.push("The night went the way it went.".into()),
    }
}

/// Someone you met and never asked out (or who said no): gone, not on your
/// record.
fn drop_her(w: &mut World) {
    if let Some(c) = w.career.as_mut()
        && c.people.seeing.as_ref().is_some_and(|s| s.dates == 0)
    {
        c.people.seeing = None;
    }
}

// ---------------------------------------------------------------------------
// The talk (answer 1): a meeting or a date plays on the live talk with a
// key.

/// The room for a date scene: her across, in person (a text for an app).
pub fn room(w: &World, s: &Scene) -> Option<crate::world::folk::persona::room::Room> {
    use crate::world::folk::persona::room::{Channel, Place as RPlace, Present, Room, Seat};
    let x = seeing(w).filter(|x| x.key == s.a)?;
    let channel = match s.b {
        MEET if x.her.how == Met::Online => Channel::Text,
        ASKS => Channel::Phone,
        _ => Channel::InPerson(RPlace::Out),
    };
    Some(Room { channel, present: vec![Present { who: them(x), seat: Seat::Across, speaks: false }] })
}

/// What a talk's lines did to her land on how she feels, inside the date's
/// own choices (`LINE_DOWN`, `LINE_UP`).
pub fn after_talk(w: &mut World, id: u32, net: f32) {
    let Some(k) = w.folk.scenes.iter().position(|s| s.id == id) else { return };
    let key = w.folk.scenes[k].a;
    if let Some(x) = seeing_mut(w).filter(|x| x.key == key) {
        x.feel = (x.feel + net.clamp(LINE_DOWN, LINE_UP)).clamp(0.0, 1.0);
    }
}

/// Her background on the voice's card: her age, where she's from, her
/// work and how you met.
pub fn background(w: &World, x: &Seeing) -> String {
    let work = x.her.work.map_or("doesn't work outside the home".to_string(), |j| j.words().to_string());
    format!(
        "{}, from {}; {}; met the coach {} ({})",
        x.her.age_on(w.today),
        x.her.from.words(w),
        work.replacen("is ", "", 1),
        x.her.how.words(),
        x.story
    )
}

/// What the talk is to her, for the voice's card.
pub fn stakes(x: &Seeing) -> String {
    let she = x.her.she;
    let him = if she { "him" } else { "her" };
    match x.stage {
        Stage::Met | Stage::Asked if x.dates == 0 => format!(
            "You just met this football coach and you're sizing {him} up; it's not about football, it's whether you'd like to see {him} again"
        ),
        Stage::Met | Stage::Asked | Stage::Dating => format!(
            "You're dating this football coach, {} dates in: you're finding out who {} is away from the job and whether it's worth the hours {} keeps",
            x.dates,
            if she { "he" } else { "she" },
            if she { "he" } else { "she" }
        ),
        Stage::Together => format!(
            "You're together with this football coach: you want time with {him} and to know where your life together is going"
        ),
    }
}

/// What she remembers of you, for the talk's card: the newest few.
pub fn moments(w: &World, x: &Seeing) -> Vec<(Date, String)> {
    x.her.memory.iter().rev().take(4).map(|m| (m.date, m.saw.words(w))).collect()
}
