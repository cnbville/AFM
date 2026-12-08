//! Life events (coach life lane CL4, `docs/design/coach-life.md`, item 4;
//! Cain, 2026-12-05: "agree on all"): life goes on. Engagement, an
//! offseason wedding, children, anniversaries, your parents and hers
//! growing older, and breakups and divorces at real rates, driven by how
//! home is going. None of it ever ends your career, and nothing here reads
//! or moves your coach's ratings.
//!
//! - **Engagement**: from lane CL3's stage Together. You decide when to
//!   propose (a moment comes every few months once you have been together
//!   half a year); a man you're with proposes to you as most men do. She
//!   brings marriage up herself after two years, and "not yet" twice ends
//!   it. At the engagement she becomes your partner (`People.partner`), her
//!   parents become yours to know, she moves in by the era's real share,
//!   and the wedding is set for an offseason Saturday 9 to 20 months out.
//! - **The wedding** takes its Saturday and a week's honeymoon of nights;
//!   she takes your name at Pew's rates; the household is yours together.
//! - **Children**: the number a couple wants is drawn at the real spread;
//!   a pregnancy comes at the mother's age's real chance a month, is known
//!   at six weeks and born about 38 weeks after; twins 3.2%; sons 51.2%. You
//!   pick the name. A coach who gives birth is out six weeks, with her
//!   staff's best man on the games as for a health leave.
//! - **Anniversaries**: a free night on the day is a night out with her; a
//!   night the job takes is one she notices. Game week is lane CL2's moment
//!   (`life::home_week`).
//! - **Your parents and hers grow older**: a parent's health can fail (a
//!   stroke, a heart, a cancer, a fall) and you choose whether to fly home;
//!   they die at the life table's rate, most after failing; the funeral
//!   takes nights; a partner can die too.
//! - **Breakups and divorces**: an engagement can end; a marriage has hard
//!   stretches at the real divorce rate by its years and era, more often
//!   when home is strained, the fit is poor and she remembers you away. A
//!   hard stretch is a scene with your answer (counseling, a promise to be
//!   home more, "it's the job", or ending it); ten weeks on it mends or she
//!   files.
//!
//! Every size is Claude's, proposed, not confirmed, unless a source is
//! named. Each draw is keyed to the career's seed and the day, so a career
//! replays exactly and nothing is taken from the world's randomness.

use crate::calendar::{Date, Loudness, Weekday};
use crate::rng::Rng;
use crate::world::World;

use super::dating::{self, Dated, Stage};
use super::scene::{self, Kind, PickKind, Scene};
use super::you::Night;
use super::your_people::{self as yp, Child, Ended, Former, Lives, Other, Saw};

/// The scene marker of a life event (`Scene::a` of a family scene).
pub const EVENT: u64 = 0x4EA1_7500;
/// The life events' scenes (`Scene::b`).
pub const RING: u64 = 1;
pub const PROPOSES: u64 = 2;
pub const RAISES: u64 = 3;
pub const NAME: u64 = 4;
pub const SICK: u64 = 5;
pub const ROUGH: u64 = 6;

// --- Sizes -----------------------------------------------------------------

/// Together this many weeks before a moment to propose comes, then every
/// `RING_EVERY` weeks. Proposed, not confirmed.
pub const RING_WEEKS: i32 = 26;
pub const RING_EVERY: i32 = 13;
/// She says yes at this much feeling (lane CL3's scale).
pub const YES_FEEL: f32 = 0.56;
/// A man you're with proposes: this weekly chance once you've been
/// together `RING_WEEKS` (a median of about 14 months more; The Knot 2023:
/// about three and a half years from the first date to the ring for its
/// couples, who start younger). Men propose in about 97% of opposite-sex
/// engagements.
pub const HE_ASKS: f64 = 0.012;
/// She brings marriage up after this many weeks together, at this weekly
/// chance, at least `RAISE_EVERY` weeks apart; "not yet" twice and she goes.
pub const RAISE_WEEKS: i32 = 104;
pub const RAISE_CHANCE: f64 = 0.05;
pub const RAISE_EVERY: i32 = 26;
/// Never-married adults who want to marry some day (Pew 2019: about 6 in
/// 10 say they do, more of those with a partner; Claude's 0.8 for someone
/// who stayed together two years).
pub const WANTS_TO_MARRY: f64 = 0.8;
/// The engagement's length in months (The Knot 2023: about 15 on average).
pub const ENGAGED_MONTHS: (i32, i32) = (9, 20);
/// Honeymoon nights after the wedding day.
pub const HONEYMOON: i32 = 7;
/// First marriages that began living together (NCFMR and the NSFG: 11% in
/// 1965-74, 44% in the early 1980s, 56% in the early 1990s, 66% in
/// 2005-09, 70% in 2010-13; 75% by 2020 is Claude's).
const COHABIT: [(i32, f64); 6] = [(1970, 0.11), (1982, 0.44), (1992, 0.56), (2007, 0.66), (2012, 0.70), (2020, 0.75)];
/// An engagement ends at this weekly chance at an ordinary home (about one
/// in six over 15 months; surveys put called-off engagements at 15-20%).
pub const ENGAGED_END: f64 = 0.0025;
/// A first marriage's yearly divorce chance by its years (the shape of the
/// NCHS and Census curves for college-educated first marriages: low in
/// year one, highest in years 3-7, falling after; about 30% by year 20).
const DIVORCE: [(i32, f64); 6] = [(0, 0.008), (1, 0.018), (3, 0.026), (8, 0.018), (15, 0.010), (25, 0.004)];
/// The era (the refined divorce rate per 1,000 married women: 22.6 in 1980,
/// about 19 in 2000 and 2010, 14.6 in 2022).
const DIVORCE_ERA: [(i32, f64); 4] = [(1980, 1.15), (2000, 1.0), (2010, 0.95), (2022, 0.77)];
/// A second marriage ends more often (Census: about 1.2 times).
pub const AGAIN: f64 = 1.2;
/// Hard stretches for each divorce: one in about 2.4 ends in a divorce at
/// the answers' average (`end_chance`).
pub const ROUGH_PER_DIVORCE: f64 = 2.4;
/// A hard stretch is judged this many weeks on; none again for a year.
pub const ROUGH_WEEKS: i32 = 10;
pub const CALM_WEEKS: i32 = 52;
/// Home nights a week that keep a promise to be home more.
pub const KEPT_NIGHTS: f32 = 3.0;
/// How strongly home, the fit and what she remembers move the chance of a
/// hard stretch (e^(k x gap)).
pub const HOME_K: f64 = 3.0;
pub const FIT_K: f64 = 3.0;
pub const MEMORY_K: f64 = 0.4;
/// Children a couple wants (Census CPS fertility tables for ever-married
/// women 40-50: about 11% none, 17% one, 36% two, 22% three, 14% four or
/// more; drawn a little above, since not every wish comes true).
const WANTED: [(u8, f64); 6] = [(0, 0.08), (1, 0.13), (2, 0.40), (3, 0.24), (4, 0.10), (5, 0.05)];
/// A pregnancy that comes to a birth, a month, by the mother's age (after
/// the fecundability studies, Wesselink 2017 and Steiner 2016, less the
/// losses by age).
const FECUND: [(i32, f64); 9] =
    [(20, 0.20), (25, 0.19), (30, 0.16), (34, 0.13), (37, 0.10), (39, 0.07), (41, 0.04), (43, 0.015), (45, 0.0)];
/// Twins (CDC 2019: 32.1 per 1,000 births); sons (51.2% of births).
pub const TWINS: f64 = 0.032;
pub const SONS: f64 = 0.512;
/// Conception to birth: 38 weeks, give or take 9 days.
pub const GESTATION: i32 = 266;
/// Out after a birth of your own (six weeks, the usual recovery) and after
/// a spouse dies.
pub const MATERNITY: i32 = 42;
pub const BEREAVED: i32 = 14;
/// A parent's health fails at this share of the life table's yearly
/// chance, dies without failing first at this share, and dies of it at this
/// yearly chance once failing (about a year on average). Most deaths at
/// older ages follow a decline: here about 7 in 10, and survival from 55
/// to 85 matches the table's (`tests::life_events`).
pub const FAIL_ONSET: f64 = 0.8;
pub const QUIET_DEATH: f64 = 0.3;
pub const FAILING_DEATH: f64 = 1.0;

// --- The store -------------------------------------------------------------

/// A baby on the way.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Expecting {
    pub conceived: Date,
    pub due: Date,
    /// The day the baby comes (about the due date).
    pub birth: Date,
    /// You know (six weeks on).
    pub told: bool,
    pub twins: bool,
    /// You carry the baby.
    pub you: bool,
}

/// A hard stretch at home.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rough {
    pub from: Date,
    /// The day it mends or ends.
    pub judge: Date,
    /// Your answer: 0 none, 1 counseling, 2 a promise to be home more, 3
    /// "it's the job".
    pub answer: u8,
}

/// What is coming in your life (`People::events`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Events {
    /// The wedding day, once set.
    pub wedding: Option<Date>,
    /// The last moment you could have proposed.
    pub ring: Option<Date>,
    /// The times she brought up marriage, and the last.
    pub raised: u8,
    pub raised_on: Option<Date>,
    /// The children you two want (drawn once married).
    pub wanted: Option<u8>,
    /// Trying for a child from this day.
    pub trying: Option<Date>,
    pub expecting: Option<Expecting>,
    /// Nights your life fixes: the wedding and honeymoon, a birth, a
    /// funeral, a trip home.
    pub nights: Vec<(Date, Night)>,
    /// Funerals: the day and whether it's her parent's.
    pub funerals: Vec<(Date, bool)>,
    pub rough: Option<Rough>,
    /// No hard stretch before this day.
    pub calm: Option<Date>,
}

fn ev(w: &World) -> Option<&Events> {
    yp::people(w).map(|p| &p.events)
}

fn ev_mut(w: &mut World) -> Option<&mut Events> {
    w.career.as_mut().filter(|c| c.people.drawn).map(|c| &mut c.people.events)
}

fn partner_mut(w: &mut World) -> Option<&mut yp::Partner> {
    w.career.as_mut().and_then(|c| c.people.partner.as_mut())
}

/// A stream of its own for each moment, from the career's seed.
fn stream(w: &World, salt: u64, d: Date) -> Rng {
    let seed = w.career.as_ref().map_or(0, |c| c.seed);
    yp::stream(seed, 0x11FE_0000_0000 ^ salt << 32 ^ d.0 as u64)
}

fn roll(w: &World, salt: u64, d: Date) -> f64 {
    stream(w, salt, d).next()
}

/// A step along a table of (year or age, value).
fn along(t: &[(i32, f64)], x: f64) -> f64 {
    if x <= t[0].0 as f64 {
        return t[0].1;
    }
    for k in 1..t.len() {
        let (x1, y1) = (t[k].0 as f64, t[k].1);
        if x <= x1 {
            let (x0, y0) = (t[k - 1].0 as f64, t[k - 1].1);
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
        }
    }
    t[t.len() - 1].1
}

fn cap(x: &str) -> String {
    let mut c = x.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

fn months(m: i32) -> i32 {
    (m as f64 * 30.44).round() as i32
}

fn post(w: &mut World, d: Date, loud: Loudness, text: &str) {
    super::post_mine(w, d, loud, false, "life: family", text);
}

fn log(w: &mut World, d: Date, text: String) {
    if let Some(c) = w.career.as_mut() {
        c.family.log.push((d, text));
    }
}

fn town_words(w: &World) -> String {
    let t = dating::your_town(w);
    if t.town.is_empty() { "town".into() } else { t.town }
}

// --- Reading it ------------------------------------------------------------

/// A night your life fixes (`you::fixed`, after a game and the hotel).
pub fn fixed_night(w: &World, d: Date) -> Option<Night> {
    ev(w)?.nights.iter().find(|x| x.0 == d).map(|x| x.1)
}

/// The years married on day `d`, when it is your anniversary.
pub fn anniversary_on(w: &World, d: Date) -> Option<i32> {
    let m = yp::spouse(w)?.married?;
    let (_, mm, md) = m.parts();
    let (_, dm, dd) = d.parts();
    let leap = |y: i32| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let on = (mm, md) == (dm, dd) || ((mm, md) == (2, 29) && (dm, dd) == (2, 28) && !leap(d.year()));
    let n = d.year() - m.year();
    (on && n >= 1).then_some(n)
}

/// The days before a game of yours, when lane CL2's game-week moment has
/// the anniversary (`life::home_week`).
fn game_week(w: &World, d: Date) -> bool {
    crate::world::plans::upcoming(w).iter().any(|g| (0..=5).contains(&d.days_to(g.date)))
}

/// Your anniversary is tonight and the night is free: a night out together.
pub fn anniversary_night(w: &World, d: Date) -> bool {
    anniversary_on(w, d).is_some() && super::you::free_night(w, d) && !game_week(w, d)
}

/// The baby on the way, once you know.
pub fn expecting(w: &World) -> Option<Expecting> {
    ev(w)?.expecting.filter(|e| e.told)
}

/// The wedding day, once set.
pub fn wedding(w: &World) -> Option<Date> {
    ev(w)?.wedding
}

/// How well you two fit: lane CL3's, else a spouse from the setup page's,
/// drawn once from the career (they married: 0.62 give or take 0.1).
pub fn fit(w: &World) -> f32 {
    match yp::partner(w).and_then(|p| p.fit) {
        Some(f) => f,
        None => (0.62 + 0.1 * stream(w, 0xF17, Date(0)).normal(0.0, 1.0)).clamp(0.2, 0.95) as f32,
    }
}

/// What she remembers of the last half year, summed by weight (-2 to 2).
pub fn remembered(w: &World, d: Date) -> f64 {
    yp::partner(w).map_or(0.0, |p| {
        p.memory
            .iter()
            .filter(|m| m.date.days_to(d) <= 182)
            .map(|m| m.saw.weight() as f64)
            .sum::<f64>()
            .clamp(-2.0, 2.0)
    })
}

/// Home, as you read it (lane CL1's home reading).
fn home(w: &World) -> f64 {
    super::you::readings(w).map_or(0.6, |r| r.2 as f64)
}

/// The mother's age in the household, when it can have children: your
/// wife's, or yours when you're a woman married to a man. A same-sex
/// couple's children (adoption, a surrogate) aren't drawn: `GAPS.md`.
fn mother_age(w: &World, d: Date) -> Option<f64> {
    let c = w.career.as_ref()?;
    let p = yp::spouse(w)?;
    let me_she = yp::me_of(w, c).she;
    match (me_she, p.she) {
        (false, true) => Some(p.age_on(d) as f64),
        (true, false) => Some(c.you.age_on(d) as f64),
        _ => None,
    }
}

/// Your children with your partner.
fn ours(w: &World) -> u8 {
    yp::children(w).iter().filter(|k| k.other == Other::Partner).count() as u8
}

// --- Pure steps (the class tests read them) --------------------------------

/// Moving in before the wedding, by the era.
pub fn cohabit(year: i32) -> f64 {
    along(&COHABIT, year as f64)
}

/// A marriage's yearly divorce chance by its years and the era.
pub fn divorce_year(years: i32, year: i32) -> f64 {
    let base = DIVORCE.iter().rev().find(|x| years >= x.0).map_or(DIVORCE[0].1, |x| x.1);
    base * along(&DIVORCE_ERA, year as f64)
}

/// The weekly chance of a hard stretch: the divorce chance, times hard
/// stretches a divorce, by home, the fit and what she remembers.
pub fn rough_week(years: i32, year: i32, home: f64, fit: f64, memory: f64, again: bool) -> f64 {
    let rel = (HOME_K * (0.6 - home)).exp() * (FIT_K * (0.6 - fit)).exp() * (-MEMORY_K * memory).exp();
    let again = if again { AGAIN } else { 1.0 };
    (divorce_year(years, year) * ROUGH_PER_DIVORCE * again * rel / 52.0).min(0.2)
}

/// A hard stretch ends in a divorce at this chance, by your answer and how
/// home is when it's judged: none or "it's the job" 0.55, a promise kept
/// 0.25 and broken 0.75, counseling 0.3 (married couples in counseling
/// improve about seven times in ten: Lebow 2012).
pub fn end_chance(answer: u8, kept: bool, home: f64) -> f64 {
    let base = match answer {
        1 => 0.30,
        2 if kept => 0.25,
        2 => 0.75,
        _ => 0.55,
    };
    (base * (2.5 * (0.6 - home)).exp()).clamp(0.03, 0.95)
}

/// The children a couple wants (`WANTED`).
pub fn wanted(r: &mut Rng) -> u8 {
    r.weighted(&WANTED)
}

/// A pregnancy that comes to a birth, this month, at the mother's age.
pub fn fecund(age: f64) -> f64 {
    if age >= FECUND[FECUND.len() - 1].0 as f64 {
        return 0.0;
    }
    along(&FECUND, age)
}

/// The weekly chance from the monthly one.
pub fn weekly(month: f64) -> f64 {
    1.0 - (1.0 - month).powf(7.0 / 30.44)
}

// --- The day's steps -------------------------------------------------------

/// 5 AM: the wedding, a baby known or born.
pub(crate) fn dawn(w: &mut World, d: Date) {
    let Some(e) = ev(w) else { return };
    if e.wedding.is_some_and(|x| x <= d) && yp::partner(w).is_some_and(|p| p.married.is_none()) {
        wed(w, d);
    }
    if let Some(x) = ev(w).and_then(|e| e.expecting) {
        if !x.told && x.conceived.days_to(d) >= 42 {
            tell(w, d, x);
        }
        if x.birth <= d {
            birth(w, d, x);
        }
    }
}

/// 10:30 PM: your anniversary, a funeral, and your parents' and her
/// health.
pub(crate) fn night(w: &mut World, d: Date, n: Night) {
    if yp::people(w).is_none() {
        return;
    }
    anniversary(w, d, n);
    let funeral = ev(w).and_then(|e| e.funerals.iter().find(|x| x.0 == d).copied());
    if let Some((_, hers)) = funeral
        && hers
    {
        yp::remember(w, d, if n.rest() || n == Night::Road { Saw::Funeral } else { Saw::MissedFuneral });
    }
    elders(w, d);
    partner_health(w, d);
    if let Some(e) = ev_mut(w) {
        e.nights.retain(|x| x.0.days_to(d) < 30);
        e.funerals.retain(|x| x.0.days_to(d) < 30);
    }
}

/// Sunday night: the ring, an engagement's course, a marriage's hard
/// stretches, a baby.
pub(crate) fn week(w: &mut World, d: Date) {
    if yp::people(w).is_none() {
        return;
    }
    if dating::seeing(w).is_some_and(|s| s.stage == Stage::Together) {
        together(w, d);
        return;
    }
    let Some(p) = yp::partner(w) else { return };
    if p.married.is_none() {
        engaged(w, d);
        return;
    }
    marriage(w, d);
    children(w, d);
}

// --- Engagement ------------------------------------------------------------

/// Together: a moment to propose, his proposal, or her asking.
fn together(w: &mut World, d: Date) {
    let Some(s) = dating::seeing(w) else { return };
    let Some(since) = s.together else { return };
    let weeks = since.days_to(d) / 7;
    let (key, she, her) = (s.key, s.her.she, s.her.first.clone());
    let me_she = w.career.as_ref().is_some_and(|c| yp::me_of(w, c).she);
    let open = w
        .folk
        .scenes
        .iter()
        .any(|x| x.kind == Kind::Family && x.a == EVENT && x.b <= RAISES && !x.done && x.c == key as i64);
    if open || weeks < RING_WEEKS {
        return;
    }
    let e = ev(w).cloned().unwrap_or_default();
    // A man proposes to a woman coach, as most men do.
    if me_she && !she {
        if roll(w, 0xA5C, d) < HE_ASKS && s.feel >= YES_FEEL {
            let mut sc = moment(d.add(1), PROPOSES, key, format!("{her} proposes"));
            sc.stops = true;
            sc.place = "Dinner, 7:00 PM".into();
            sc.minute = Some(19 * 60);
            scene::add(w, sc);
        }
        return;
    }
    // She brings it up herself after two years.
    let wants = stream(w, 0xBA5E, Date(key as i32)).chance(WANTS_TO_MARRY);
    if weeks >= RAISE_WEEKS
        && wants
        && e.raised_on.is_none_or(|x| x.days_to(d) >= RAISE_EVERY * 7)
        && roll(w, 0x2A15E, d) < RAISE_CHANCE
    {
        if let Some(e) = ev_mut(w) {
            e.raised_on = Some(d);
        }
        let mut sc = moment(d.add(1), RAISES, key, format!("{her} asks where you two are going"));
        sc.stops = true;
        sc.place = "At home".into();
        sc.minute = Some(21 * 60);
        scene::add(w, sc);
        return;
    }
    // Your moment: every few months.
    if e.ring.is_none_or(|x| x.days_to(d) >= RING_EVERY * 7) {
        if let Some(e) = ev_mut(w) {
            e.ring = Some(d);
        }
        let mut sc = moment(d, RING, key, format!("You and {her}: {} together", span_words(weeks)));
        sc.stops = false;
        sc.place = "At home".into();
        scene::add(w, sc);
    }
}

fn span_words(weeks: i32) -> String {
    match weeks {
        w if w < 52 => format!("{} months", (w as f64 / 4.35).round() as i32),
        w if w < 78 => "a year".into(),
        w => {
            let y = (w as f64 / 52.0 * 2.0).round() / 2.0;
            if y.fract() > 0.0 { format!("{:.0} and a half years", y.floor()) } else { format!("{y:.0} years") }
        }
    }
}

fn moment(d: Date, b: u64, key: u64, title: String) -> Scene {
    let mut sc = Scene::new(Kind::Family, d, title);
    sc.a = EVENT;
    sc.b = b;
    sc.c = key as i64;
    sc
}

/// You're engaged: she becomes your partner, her parents part of your
/// life, she moves in by the era's share, and the wedding is set.
fn engage(w: &mut World, d: Date) {
    let mut r = stream(w, 0xE76A, d);
    let Some(c) = w.career.as_mut() else { return };
    let Some(s) = c.people.seeing.take() else { return };
    let mut p = s.her;
    p.engaged = Some(d);
    p.fit = Some(s.fit);
    if r.chance(cohabit(d.year())) {
        p.lives_in = Some(d);
    }
    // An offseason Saturday 9 to 20 months out (`your_people::wedding_day`'s
    // months), around your season.
    let out = d.add(months(r.int(ENGAGED_MONTHS.0, ENGAGED_MONTHS.1)));
    let mut day = yp::wedding_day(out.year(), Date::ymd(out.year() + 2, 1, 1), &mut r);
    if day < d.add(months(ENGAGED_MONTHS.0)) {
        day = yp::wedding_day(out.year() + 1, Date::ymd(out.year() + 3, 1, 1), &mut r);
    }
    let parents = yp::partner_parents(&p, d, &mut r);
    let (her, moved) = (p.first.clone(), p.lives_in.is_some());
    let key = s.key;
    if let Some(c) = w.career.as_mut() {
        c.people.elders.retain(|e| e.yours);
        c.people.elders.extend(parents);
        c.people.partner = Some(p);
        c.people.events.wedding = Some(day);
        c.people.events.ring = None;
        c.people.events.raised = 0;
        c.people.events.raised_on = None;
    }
    // Her dates' scenes close.
    for x in w.folk.scenes.iter_mut().filter(|x| x.kind == Kind::Date && x.a == key && !x.done) {
        x.outcome.push("You're engaged now.".into());
        x.end();
    }
    yp::remember(w, d, Saw::Proposed);
    let when = crate::calendar::date_words_year(day);
    let home = if moved { format!(" {her} is moving in.") } else { String::new() };
    let text = format!("You and {her} are engaged. The wedding is set for {when}.{home}");
    log(w, d, text.clone());
    post(w, d, Loudness::Big, &text);
}

/// Engaged: the wedding comes, or it ends.
fn engaged(w: &mut World, d: Date) {
    let Some(p) = yp::partner(w) else { return };
    let memory = remembered(w, d);
    let rel = (HOME_K * (0.6 - home(w))).exp() * (FIT_K * (0.6 - fit(w) as f64)).exp() * (-MEMORY_K * memory).exp();
    if roll(w, 0xE7D, d) < ENGAGED_END * rel {
        let her = p.first.clone();
        let why = match stream(w, 0xE7D1, d).int(0, 2) {
            0 => format!("{her} called off the engagement: {} wasn't sure anymore", yp::she_he(p.she)),
            1 => format!("{her} called off the engagement: the hours, the moves, the job came first"),
            _ => format!("You and {her} called off the engagement"),
        };
        break_off(w, d, false, why);
    }
}

/// An engagement ends: she goes on your record and out of your home.
fn break_off(w: &mut World, d: Date, by_you: bool, why: String) {
    let Some(c) = w.career.as_mut() else { return };
    let Some(p) = c.people.partner.take().filter(|p| p.married.is_none()) else { return };
    c.people.elders.retain(|e| e.yours);
    c.people.events.wedding = None;
    c.people.events.nights.retain(|x| x.0 < d);
    c.people.dated.push(Dated {
        first: p.first.clone(),
        last: p.last.clone(),
        she: p.she,
        met: p.met,
        how: p.how,
        ended: d,
        dates: 0,
        together: true,
        by_you,
        why: why.clone(),
        engaged: true,
    });
    if c.people.dated.len() > dating::DATED_KEEP {
        c.people.dated.remove(0);
    }
    c.life.stress = (c.life.stress + 0.08).min(0.98);
    log(w, d, format!("{why}."));
    post(w, d, Loudness::Medium, &format!("{why}."));
}

/// The wedding: her name, your home, a week's honeymoon of nights.
fn wed(w: &mut World, d: Date) {
    let Some(c) = w.career.as_ref() else { return };
    let me = yp::me_of(w, c);
    let mut r = stream(w, 0x3ED, d);
    let town = town_words(w);
    let Some(p) = partner_mut(w) else { return };
    p.married = Some(d);
    p.lives_in.get_or_insert(d);
    p.last = yp::married_name(me.she, &me.surname, p.she, &p.born_last.clone(), &mut r);
    let her = p.first.clone();
    let she = p.she;
    if let Some(e) = ev_mut(w) {
        e.wedding = None;
        e.nights.retain(|x| x.0 < d || x.0 > d.add(HONEYMOON));
        for k in 0..=HONEYMOON {
            e.nights.push((d.add(k), Night::Off));
        }
    }
    yp::remember(w, d, Saw::Wedding);
    let text = format!(
        "You married {her} today. The honeymoon is the week: your nights are {}'s until {}.",
        yp::her_his(she),
        d.add(HONEYMOON).weekday().name()
    );
    log(w, d, format!("You married {her} in {town}."));
    post(w, d, Loudness::Big, &text);
    // The children you two want.
    want(w, d);
}

/// The children you two want, and when you start trying.
fn want(w: &mut World, d: Date) {
    if ev(w).is_some_and(|e| e.wanted.is_some()) {
        return;
    }
    let mut r = stream(w, 0x3A27, d);
    let have = ours(w);
    // Children from before count a little against more.
    let before = yp::children(w).len() as u8 - have;
    let wanted = wanted(&mut r).saturating_sub(before / 2).max(have);
    // The first after a wait (median about a year and a half after the
    // wedding: NCHS), the next after the last.
    let wait = if have == 0 { months(r.int(0, 30)) } else { months(r.int(6, 24)) };
    let last = yp::children(w).iter().filter(|k| k.other == Other::Partner).map(|k| k.born).max();
    let from = last.map_or(d, |b| b.max(d.add(-months(24)))).add(wait).max(d);
    if let Some(e) = ev_mut(w) {
        e.wanted = Some(wanted);
        e.trying = (wanted > have).then_some(from);
    }
}

// --- Children --------------------------------------------------------------

/// Trying for a child: this week's chance at the mother's age.
fn children(w: &mut World, d: Date) {
    want(w, d);
    let Some(e) = ev(w).cloned() else { return };
    if e.expecting.is_some() || e.trying.is_none_or(|t| t > d) || ours(w) >= e.wanted.unwrap_or(0) {
        return;
    }
    let Some(age) = mother_age(w, d) else { return };
    if roll(w, 0xBAB1, d) >= weekly(fecund(age)) {
        return;
    }
    let mut r = stream(w, 0xBAB2, d);
    let due = d.add(GESTATION);
    let birth = due.add((r.normal(0.0, 9.0).round() as i32).clamp(-28, 14));
    let you = w.career.as_ref().is_some_and(|c| yp::me_of(w, c).she);
    let twins = r.chance(TWINS);
    if let Some(e) = ev_mut(w) {
        e.expecting = Some(Expecting { conceived: d, due, birth, told: false, twins, you });
        e.trying = None;
    }
}

/// Six weeks on, you know.
fn tell(w: &mut World, d: Date, x: Expecting) {
    if let Some(e) = ev_mut(w).and_then(|e| e.expecting.as_mut()) {
        e.told = true;
    }
    let her = yp::partner(w).map_or(String::new(), |p| p.first.clone());
    let when = crate::calendar::date_words_year(x.due);
    let twins = if x.twins { " It's twins." } else { "" };
    let text = if x.you {
        format!("You're pregnant. The baby is due on {when}.{twins}")
    } else {
        format!("{her} is pregnant. The baby is due on {when}.{twins}")
    };
    log(w, d, text.clone());
    post(w, d, Loudness::Medium, &text);
}

/// The babies born on day `d`: each a son or a daughter, with three names
/// to pick from (by either parent's heritage and the year; none a brother
/// or sister has). Keyed to the day, so the name scene draws the same.
fn babies(w: &World, d: Date, twins: bool) -> Vec<(bool, Vec<String>)> {
    let Some(c) = w.career.as_ref() else { return Vec::new() };
    let me = yp::me_of(w, c);
    let Some(p) = yp::partner(w) else { return Vec::new() };
    let taken: Vec<String> = yp::children(w).iter().filter(|k| k.born != d).map(|k| k.first.clone()).collect();
    let mut r = stream(w, 0xB127, d);
    let mut out: Vec<(bool, Vec<String>)> = Vec::new();
    for _ in 0..if twins { 2 } else { 1 } {
        let she = !r.chance(SONS);
        let eth = if r.chance(0.5) { me.heritage } else { p.heritage };
        let mut names: Vec<String> = Vec::new();
        for _ in 0..12 {
            let (first, _) = yp::name_for(eth, d.year(), she, &mut r);
            if !taken.contains(&first) && !names.contains(&first) && !out.iter().any(|x| x.1[0] == first) {
                names.push(first);
            }
            if names.len() == 3 {
                break;
            }
        }
        if names.is_empty() {
            names.push(if she { "Grace".into() } else { "James".into() });
        }
        out.push((she, names));
    }
    out
}

/// The birth: your child (or two), named, home; the night at the hospital
/// and two at home; a coach who gave birth out six weeks.
fn birth(w: &mut World, d: Date, x: Expecting) {
    let Some(c) = w.career.as_ref() else { return };
    let me = yp::me_of(w, c);
    let Some(p) = yp::partner(w) else {
        if let Some(e) = ev_mut(w) {
            e.expecting = None;
        }
        return;
    };
    // The father's name.
    let last = if me.she { p.born_last.clone() } else { me.surname.clone() };
    let her = p.first.clone();
    let drawn = babies(w, d, x.twins);
    let born: Vec<Child> = drawn
        .iter()
        .map(|(she, names)| Child {
            first: names[0].clone(),
            last: last.clone(),
            she: *she,
            born: d,
            other: Other::Partner,
            lives: Lives::Home,
        })
        .collect();
    let words: Vec<String> =
        born.iter().map(|k| format!("{} {}", if k.she { "a daughter," } else { "a son," }, k.first)).collect();
    let first_she = born.first().is_some_and(|k| k.she);
    let index = yp::children(w).len();
    let back = d.add(MATERNITY);
    let job = w.career.as_ref().and_then(|c| w.coaches[c.coach].job).map(|j| j.employer);
    let wanted = ev(w).and_then(|e| e.wanted).unwrap_or(0);
    let wait = months(stream(w, 0xB128, d).int(6, 24));
    if let Some(c) = w.career.as_mut() {
        c.people.children.extend(born);
        let e = &mut c.people.events;
        e.expecting = None;
        // The night at the hospital and two at home.
        for k in 0..3 {
            e.nights.retain(|y| y.0 != d.add(k));
            e.nights.push((d.add(k), Night::Off));
        }
        let have = c.people.children.iter().filter(|k| k.other == Other::Partner).count() as u8;
        e.trying = (have < wanted).then_some(d.add(wait));
        if x.you && job.is_some() {
            c.life.out = Some(super::you::Out { from: d, back, employer: job, family: true });
        }
    }
    yp::remember(w, d, Saw::Born);
    let mut text = if x.you {
        format!("You gave birth this morning: {}.", words.join(" and "))
    } else {
        format!("{her} gave birth this morning: {}.", words.join(" and "))
    };
    if x.you && job.is_some() {
        text.push_str(&format!(
            " You're home until {}, and your staff has the team.",
            crate::calendar::date_text(back)
        ));
    }
    log(w, d, text.clone());
    post(w, d, Loudness::Big, &text);
    // You pick the name (a single birth).
    if !x.twins && drawn.first().is_some_and(|b| b.1.len() > 1) {
        let mut sc = moment(d, NAME, 0, if first_she { "Name your daughter".into() } else { "Name your son".into() });
        sc.c = index as i64;
        sc.stops = false;
        sc.place = "The hospital".into();
        scene::add(w, sc);
    }
}

// --- Anniversaries ---------------------------------------------------------

/// Your anniversary: a night out together, or one the job took. Game week
/// is lane CL2's moment.
fn anniversary(w: &mut World, d: Date, n: Night) {
    let Some(years) = anniversary_on(w, d) else { return };
    if game_week(w, d) {
        return;
    }
    let her = yp::spouse(w).map_or(String::new(), |p| p.first.clone());
    let town = town_words(w);
    if n == Night::Date {
        yp::remember(w, d, Saw::Anniversary);
        let n = match years {
            1 => "One year".to_string(),
            y => format!("{y} years"),
        };
        if matches!(years, 1 | 5 | 10 | 15 | 20 | 25 | 30 | 35 | 40 | 50) {
            post(w, d, Loudness::Small, &format!("{n} married to {her}: dinner out in {town}."));
        }
    } else if !n.rest() {
        yp::remember(w, d, Saw::MissedAnniversary);
        let why = match n {
            Night::Road => "you were on the road",
            Night::Team | Night::Game => "you were with the team",
            _ => "you were at the office",
        };
        post(w, d, Loudness::Small, &format!("Your anniversary came and went: {why}. {her} said it was fine."));
    }
}

// --- Marriage --------------------------------------------------------------

/// A marriage's week: a hard stretch may start, or one is judged.
fn marriage(w: &mut World, d: Date) {
    let Some(p) = yp::spouse(w) else { return };
    let Some(m) = p.married else { return };
    let e = ev(w).cloned().unwrap_or_default();
    if let Some(x) = e.rough {
        if x.judge <= d {
            judge(w, d, x);
        }
        return;
    }
    if e.calm.is_some_and(|c| c > d) || e.expecting.is_some() {
        return;
    }
    let again = yp::people(w).is_some_and(|p| p.formers.iter().any(|f| f.how == Ended::Divorced));
    let years = m.days_to(d) / 365;
    let chance = rough_week(years, d.year(), home(w), fit(w) as f64, remembered(w, d), again);
    if roll(w, 0x2006, d) >= chance {
        return;
    }
    let her = p.first.clone();
    let she = p.she;
    if let Some(e) = ev_mut(w) {
        e.rough = Some(Rough { from: d, judge: d.add(ROUGH_WEEKS * 7), answer: 0 });
    }
    let mut sc = moment(d.add(1), ROUGH, 0, format!("{her} isn't happy"));
    sc.stops = true;
    sc.place = "At home, late".into();
    sc.minute = Some(22 * 60);
    let why = match stream(w, 0x2007, d).int(0, 3) {
        0 => format!("{her} says {} feels like a single parent half the year.", yp::she_he(she)),
        1 => format!("{her} says you're never really home, even when you're here."),
        2 => format!(
            "{her} says {} gave up {} life for your job and it isn't enough.",
            yp::she_he(she),
            yp::her_his(she)
        ),
        _ => format!("{her} says you two have stopped talking about anything but the schedule."),
    };
    sc.narrate(why);
    scene::add(w, sc);
}

/// Ten weeks on: it mends, or she files.
fn judge(w: &mut World, d: Date, x: Rough) {
    let her = yp::spouse(w).map_or(String::new(), |p| p.first.clone());
    let weeks: Vec<f32> = w.career.as_ref().map_or(Vec::new(), |c| {
        c.life.weeks.iter().filter(|k| k.monday >= x.from && k.monday <= d).map(|k| k.home as f32).collect()
    });
    let kept = !weeks.is_empty() && weeks.iter().sum::<f32>() / weeks.len() as f32 >= KEPT_NIGHTS;
    if x.answer == 2 {
        yp::remember(w, d, if kept { Saw::KeptPromise } else { Saw::BrokePromise });
    }
    let p = end_chance(x.answer, kept, home(w));
    if let Some(e) = ev_mut(w) {
        e.rough = None;
        e.calm = Some(d.add(CALM_WEEKS * 7));
    }
    if roll(w, 0x3D6E, d) < p {
        divorce(w, d, false);
    } else {
        if let Some(c) = w.career.as_mut() {
            c.life.home = (c.life.home + 0.05).min(0.98);
        }
        let text = match x.answer {
            1 => format!("Counseling helped. Things are better with {her}."),
            2 if kept => format!("You kept your word about being home. Things are better with {her}."),
            _ => format!("The hard stretch with {her} passed. It's better at home."),
        };
        log(w, d, text.clone());
        post(w, d, Loudness::Small, &text);
    }
}

/// A divorce: your spouse becomes a partner before, your children live
/// where custody puts them, her parents leave your life.
fn divorce(w: &mut World, d: Date, by_you: bool) {
    let Some(c) = w.career.as_ref() else { return };
    let me = yp::me_of(w, c);
    let mut r = stream(w, 0xD1F0, d);
    let Some(c) = w.career.as_mut() else { return };
    let Some(p) = c.people.partner.take() else { return };
    let her = p.first.clone();
    let former = Former {
        first: p.first,
        last: p.last,
        she: p.she,
        born: p.born,
        heritage: p.heritage,
        married: p.married,
        ended: d,
        how: Ended::Divorced,
    };
    let lives = yp::custody(&me, Some(&former), &mut r);
    let idx = c.people.formers.len() as u8;
    c.people.formers.push(former);
    for k in c.people.children.iter_mut().filter(|k| k.other == Other::Partner) {
        k.other = Other::Former(idx);
        k.lives = lives;
    }
    c.people.elders.retain(|e| e.yours);
    c.people.events = Events { nights: std::mem::take(&mut c.people.events.nights), ..Default::default() };
    c.life.stress = (c.life.stress + 0.2).min(0.98);
    c.life.home = c.life.home.min(0.3);
    c.family.mood = (c.family.mood - 0.25).max(0.05);
    let kids = c.people.children.iter().filter(|k| k.other == Other::Former(idx) && k.age_in(d.year()) <= 17).count();
    let custody = match (kids, lives) {
        (0, _) => String::new(),
        (_, Lives::Home) => " The children live with you.".into(),
        (_, Lives::Shared) => " You share the children, half the time each.".into(),
        (_, Lives::Away) => format!(" The children live with {her}; you have them on visits."),
    };
    let text = if by_you {
        format!("You filed for divorce from {her}.{custody}")
    } else {
        format!("{her} filed for divorce.{custody}")
    };
    log(w, d, text.clone());
    post(w, d, Loudness::Big, &text);
}

// --- Your parents and hers -------------------------------------------------

/// Each living parent: health that fails, and death.
fn elders(w: &mut World, d: Date) {
    let list: Vec<(usize, f64, bool, Option<Date>)> = yp::people(w).map_or(Vec::new(), |p| {
        p.elders
            .iter()
            .enumerate()
            .filter(|(_, e)| e.died.is_none())
            .map(|(k, e)| {
                let age = crate::calendar::born::age_on(e.born, d) as f64;
                (k, age, e.kin.she(), e.failing)
            })
            .collect()
    });
    for (k, age, she, failing) in list {
        let q = yp::death_chance(age, she);
        match elder_day(q, failing.is_some(), age, roll(w, 0xE1D0 ^ k as u64, d)) {
            Elder::Dies => dies(w, d, k),
            Elder::Fails => fails(w, d, k),
            Elder::Same => {}
        }
    }
}

/// What a day brings an elder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elder {
    Same,
    Fails,
    Dies,
}

/// A day for an elder with the life table's yearly chance `q`: failing,
/// he dies at `FAILING_DEATH` a year; else he dies at `QUIET_DEATH` of the
/// table or (from 55) begins to fail at `FAIL_ONSET` of it.
pub fn elder_day(q: f64, failing: bool, age: f64, u: f64) -> Elder {
    if failing {
        return if u < FAILING_DEATH / 365.25 { Elder::Dies } else { Elder::Same };
    }
    if u < QUIET_DEATH * q / 365.25 {
        Elder::Dies
    } else if age >= 55.0 && u < (QUIET_DEATH + FAIL_ONSET) * q / 365.25 {
        Elder::Fails
    } else {
        Elder::Same
    }
}

fn illness(w: &World, d: Date, she: bool, age: f64) -> &'static str {
    let mut r = stream(w, 0x111, d);
    match r.int(0, 5) {
        0 => "a stroke",
        1 => "heart failure",
        2 => "cancer",
        3 if age >= 75.0 => "a bad fall",
        3 => "a heart attack",
        4 if she => "pneumonia",
        4 => "kidney failure",
        _ => "dementia",
    }
}

/// A parent's health fails: yours is a scene (fly home or call); hers, she
/// goes home to them.
pub(crate) fn fails(w: &mut World, d: Date, k: usize) {
    let Some(e) = yp::people(w).and_then(|p| p.elders.get(k)).cloned() else { return };
    let age = crate::calendar::born::age_on(e.born, d) as f64;
    let what = illness(w, d, e.kin.she(), age);
    if let Some(c) = w.career.as_mut()
        && let Some(x) = c.people.elders.get_mut(k)
    {
        x.failing = Some(d);
    }
    let place = e.place.words(w);
    if e.yours {
        let mut sc = moment(d.add(1), SICK, 0, format!("Your {} is in the hospital", e.kin.words()));
        sc.c = k as i64;
        sc.stops = false;
        sc.place = "On the phone".into();
        sc.narrate(format!("Your {} {} is in the hospital in {place}: {what}.", e.kin.words(), e.first));
        scene::add(w, sc);
    } else {
        let her = yp::partner(w).map_or(String::new(), |p| p.first.clone());
        let text = format!("{her}'s {} is in the hospital in {place}: {what}. {her} is flying home.", e.kin.words());
        log(w, d, text.clone());
        post(w, d, Loudness::Medium, &text);
    }
}

/// The first day from `from` that no game of yours or its hotel night
/// takes.
fn clear_day(w: &World, from: Date) -> Date {
    let games: Vec<Date> = crate::world::plans::upcoming(w).iter().map(|g| g.date).collect();
    (0..21).map(|k| from.add(k)).find(|x| !games.contains(x) && !games.contains(&x.add(1))).unwrap_or(from)
}

/// A parent dies: the funeral takes its nights (two on the road when it's
/// in another state), and the loss weighs.
pub(crate) fn dies(w: &mut World, d: Date, k: usize) {
    let Some(e) = yp::people(w).and_then(|p| p.elders.get(k)).cloned() else { return };
    let age = crate::calendar::born::age_on(e.born, d);
    if let Some(c) = w.career.as_mut()
        && let Some(x) = c.people.elders.get_mut(k)
    {
        x.died = Some(d);
    }
    let funeral = clear_day(w, d.add(4));
    let here = w.career.as_ref().and_then(|c| c.family.state);
    let away = here != Some(e.place.state);
    if let Some(ev) = ev_mut(w) {
        let nights: Vec<(Date, Night)> = if away {
            vec![(funeral.add(-1), Night::Road), (funeral, Night::Road)]
        } else {
            vec![(funeral, Night::Off)]
        };
        for n in nights {
            ev.nights.retain(|x| x.0 != n.0);
            ev.nights.push(n);
        }
        ev.funerals.push((funeral, !e.yours));
    }
    let place = e.place.words(w);
    let day = funeral.weekday().name();
    let text = if e.yours {
        // The loss weighs by how close you were, more if you never made it
        // home while they were failing.
        let missed = e.failing.is_some() && e.seen.is_none_or(|s| e.failing.is_some_and(|f| s < f));
        if let Some(c) = w.career.as_mut() {
            c.life.stress = (c.life.stress + 0.12 * e.close + if missed { 0.06 } else { 0.0 }).min(0.98);
        }
        let never = if missed { " You never made it home to see them." } else { "" };
        format!(
            "Your {}, {}, died in {place}. {} was {age}. The funeral is {day}.{never}",
            e.kin.words(),
            e.first,
            if e.kin.she() { "She" } else { "He" }
        )
    } else {
        let her = yp::partner(w).map_or(String::new(), |p| p.first.clone());
        if let Some(c) = w.career.as_mut() {
            c.life.stress = (c.life.stress + 0.03).min(0.98);
            c.life.home = (c.life.home - 0.04).max(0.02);
        }
        format!("{her}'s {} died in {place}. The funeral is {day}.", e.kin.words())
    };
    log(w, d, text.clone());
    post(w, d, Loudness::Big, &text);
}

/// Your partner's own health: she can die (the life table's rate at her
/// age).
fn partner_health(w: &mut World, d: Date) {
    let Some(p) = yp::partner(w) else { return };
    let q = yp::death_chance(p.age_on(d) as f64, p.she);
    if roll(w, 0x9A27, d) >= q / 365.25 {
        return;
    }
    let her = p.first.clone();
    let Some(c) = w.career.as_mut() else { return };
    let Some(p) = c.people.partner.take() else { return };
    let married = p.married;
    let idx = c.people.formers.len() as u8;
    c.people.formers.push(Former {
        first: p.first,
        last: p.last,
        she: p.she,
        born: p.born,
        heritage: p.heritage,
        married,
        ended: d,
        how: Ended::Died,
    });
    for k in c.people.children.iter_mut().filter(|k| k.other == Other::Partner) {
        k.other = Other::Former(idx);
        k.lives = Lives::Home;
    }
    c.people.events = Events { nights: std::mem::take(&mut c.people.events.nights), ..Default::default() };
    c.life.stress = (c.life.stress + 0.35).min(0.98);
    c.life.home = c.life.home.min(0.25);
    c.family.mood = (c.family.mood - 0.3).max(0.05);
    let job = w.coaches[c.coach].job.map(|j| j.employer);
    let back = d.add(BEREAVED);
    if job.is_some()
        && let Some(c) = w.career.as_mut()
    {
        c.life.out = Some(super::you::Out { from: d, back, employer: job, family: true });
    }
    let funeral = clear_day(w, d.add(5));
    if let Some(e) = ev_mut(w) {
        e.nights.push((funeral, Night::Off));
    }
    let away = if job.is_some() {
        format!(" Your staff has the team until {}.", crate::calendar::date_text(back))
    } else {
        String::new()
    };
    let text = format!("{her} died suddenly. The funeral is {}.{away}", funeral.weekday().name());
    log(w, d, format!("{her} died."));
    post(w, d, Loudness::Big, &text);
}

// --- A move ----------------------------------------------------------------

/// You took a job somewhere else: engaged, she comes by how rooted she is
/// and whether her work travels, or it ends. A spouse comes with the
/// household (`market::move_family`).
pub(crate) fn moved(w: &mut World, d: Date, to: Option<usize>) {
    let Some(p) = yp::partner(w).filter(|p| p.married.is_none()) else { return };
    let travels = p.work.is_none_or(|j| j.travels());
    let come = (0.85 - 0.4 * p.wants.stay as f64 + if travels { 0.05 } else { -0.15 }).clamp(0.2, 0.95);
    let her = p.first.clone();
    let place = to
        .and_then(|x| w.states.get(x))
        .map_or("a new state".to_string(), |x| super::facts::state_name(&x.code).to_string());
    if roll(w, 0x3077, d) < come {
        if let Some(p) = partner_mut(w) {
            p.lives_in.get_or_insert(d);
        }
        if let Some(x) = to {
            yp::remember(w, d, Saw::Moved(x));
        }
        post(w, d, Loudness::Medium, &format!("{her} is moving to {place} with you."));
    } else {
        break_off(w, d, false, format!("{her} wouldn't leave home for {place}: the engagement is off"));
    }
}

// --- The scenes ------------------------------------------------------------

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    let her = |w: &World| {
        dating::seeing(w)
            .map(|x| (x.her.first.clone(), x.her.she))
            .or_else(|| yp::partner(w).map(|p| (p.first.clone(), p.she)))
            .unwrap_or_default()
    };
    match s.b {
        RING | PROPOSES | RAISES => {
            if dating::seeing(w).is_none_or(|x| x.key as i64 != s.c || x.stage != Stage::Together) {
                s.narrate("That's over now.");
                s.end();
                return;
            }
            let (name, she) = her(w);
            let him = yp::her_him(she);
            match s.b {
                RING => {
                    s.narrate(format!("A quiet night in with {name}. You've been thinking about it."));
                    s.pick(880, format!("Ask {him} to marry you"), "Propose", "warm", "A ring, and a question.");
                    s.pick(881, "Not yet", "Wait", "calm", "Another time.");
                }
                PROPOSES => {
                    s.narrate(format!("Halfway through dinner {name} takes out a ring."));
                    s.pick(882, "Yes", "Yes", "warm", "You're engaged.");
                    s.pick(883, "I'm not ready yet", "Not yet", "calm", &format!("{name} hears it. It hurts."));
                    s.pick(884, "No. This isn't going to work.", "End it", "firm", "It's over.");
                    if let Some(p) = s.picks.last_mut() {
                        p.kind = PickKind::Final;
                    }
                }
                _ => {
                    s.narrate(format!(
                        "{name} wants to know if you two are ever getting married, or if {} is waiting on nothing.",
                        yp::she_he(she)
                    ));
                    s.pick(
                        885,
                        format!("Ask {him} to marry you, tonight"),
                        "Propose",
                        "warm",
                        "A ring, and a question.",
                    );
                    s.pick(886, "I'm not ready", "Not yet", "calm", &format!("Twice and {} may go.", yp::she_he(she)));
                    s.pick(884, "I don't see us getting married", "End it", "firm", "It's over.");
                    if let Some(p) = s.picks.last_mut() {
                        p.kind = PickKind::Final;
                    }
                }
            }
        }
        NAME => {
            let names = name_choices(w, s);
            let (name, she) = her(w);
            for (k, n) in names.iter().enumerate().take(3) {
                s.pick(887 + k as u32, n.clone(), "Name", "warm", "It's on the certificate.");
            }
            let first = names.first().cloned().unwrap_or_default();
            s.pick(890, format!("Let {name} choose"), "Leave it", "calm", &format!("{name} picks {first}."));
            let _ = she;
        }
        SICK => {
            let e = yp::people(w).and_then(|p| p.elders.get(s.c as usize)).cloned();
            let Some(e) = e.filter(|e| e.died.is_none()) else {
                s.narrate("It's too late for that now.");
                s.end();
                return;
            };
            let place = e.place.words(w);
            s.pick(
                891,
                format!("Fly home to {place}"),
                "Go",
                "warm",
                "Two nights away from the job, on the next days without a game.",
            );
            s.pick(892, "Call every night", "Call", "calm", "You stay with the team. It isn't the same.");
        }
        ROUGH => {
            if yp::spouse(w).is_none() {
                s.end();
                return;
            }
            let (name, she) = her(w);
            let him = yp::her_him(she);
            s.pick(
                893,
                format!("Ask {him} to see a counselor with you"),
                "Counseling",
                "warm",
                "An evening a week for ten weeks.",
            );
            s.pick(
                894,
                "Promise to be home more",
                "Promise",
                "warm",
                &format!("Three nights a week at home. {} will count.", cap(yp::she_he(she))),
            );
            s.pick(
                895,
                "It's the job. It won't always be like this.",
                "The job",
                "calm",
                &format!("{name} has heard that before."),
            );
            s.pick(896, "Maybe we should end this", "End it", "firm", "You file for divorce.");
            if let Some(p) = s.picks.last_mut() {
                p.kind = PickKind::Final;
            }
        }
        _ => s.end(),
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32) {
    let d = w.today;
    match code {
        880 | 885 | 882 => {
            let Some(x) = dating::seeing(w).filter(|x| x.key as i64 == s.c) else {
                s.end();
                return;
            };
            let her = x.her.first.clone();
            if code == 882 || x.feel >= YES_FEEL {
                s.outcome.push(if code == 882 { "You said yes.".into() } else { format!("{her} said yes.") });
                engage(w, d);
            } else {
                s.outcome.push(format!("{her} said {} needs more time.", yp::she_he(x.her.she)));
                if let Some(c) = w.career.as_mut()
                    && let Some(y) = c.people.seeing.as_mut()
                {
                    y.feel = (y.feel - 0.05).max(0.0);
                }
            }
        }
        881 => s.outcome.push("Not tonight.".into()),
        883 | 886 => {
            let Some(x) = dating::seeing(w).filter(|x| x.key as i64 == s.c) else {
                s.end();
                return;
            };
            let (her, she) = (x.her.first.clone(), x.her.she);
            let twice = ev(w).is_some_and(|e| e.raised >= 1);
            if let Some(e) = ev_mut(w) {
                e.raised += 1;
            }
            if let Some(c) = w.career.as_mut()
                && let Some(y) = c.people.seeing.as_mut()
            {
                y.feel = (y.feel - if twice { 0.2 } else { 0.08 }).max(0.0);
            }
            yp::remember(w, d, Saw::NotReady);
            if twice {
                s.outcome.push(format!("{her} had heard that before."));
                end_seeing(w, d, false, format!("{her} wasn't going to wait any longer"));
            } else {
                s.outcome.push(format!("{her} said {} understood.", yp::she_he(she)));
            }
        }
        884 => {
            let her = dating::seeing(w).map_or(String::new(), |x| x.her.first.clone());
            s.outcome.push(format!("You told {her} it was over."));
            end_seeing(w, d, true, format!("You ended it with {her}"));
        }
        887..=890 => {
            let names = name_choices(w, s);
            let pick = if code == 890 { 0 } else { (code - 887) as usize };
            let her = yp::partner(w).map_or(String::new(), |p| p.first.clone());
            if let Some(name) = names.get(pick).cloned()
                && let Some(c) = w.career.as_mut()
                && let Some(k) = c.people.children.get_mut(s.c as usize)
            {
                k.first = name.clone();
                s.outcome.push(if code == 890 {
                    format!("{her} picked {name}.")
                } else {
                    format!("You named the baby {name}.")
                });
            }
        }
        891 => {
            let k = s.c as usize;
            let a = clear_day(w, d.add(1));
            let b = clear_day(w, a.add(1));
            let (a, b) = if a.days_to(b) == 1 { (a, b) } else { (b, clear_day(w, b.add(1))) };
            if let Some(c) = w.career.as_mut() {
                if let Some(e) = c.people.elders.get_mut(k) {
                    e.seen = Some(d);
                    e.close = (e.close + 0.05).min(1.0);
                }
                c.life.stress = (c.life.stress - 0.02).max(0.02);
                let ev = &mut c.people.events;
                for n in [a, b] {
                    ev.nights.retain(|x| x.0 != n);
                    ev.nights.push((n, Night::Road));
                }
            }
            s.outcome.push(format!("You fly home on {}.", a.weekday().name()));
        }
        892 => {
            if let Some(c) = w.career.as_mut() {
                if let Some(e) = c.people.elders.get_mut(s.c as usize) {
                    e.close = (e.close - 0.03).max(0.05);
                }
                c.life.stress = (c.life.stress + 0.03).min(0.98);
            }
            s.outcome.push("You call every night. It isn't the same.".into());
        }
        893..=895 => {
            let her = yp::spouse(w).map_or(String::new(), |p| p.first.clone());
            let answer = (code - 892) as u8;
            if let Some(e) = ev_mut(w)
                && let Some(r) = e.rough.as_mut()
            {
                r.answer = answer;
            }
            match code {
                893 => {
                    yp::remember(w, d, Saw::Counseling);
                    // An evening a week for ten weeks: Tuesdays.
                    let first = d.add(1).on_or_after(Weekday::Tue);
                    if let Some(e) = ev_mut(w) {
                        for k in 0..ROUGH_WEEKS {
                            let n = first.add(7 * k);
                            if !e.nights.iter().any(|x| x.0 == n) {
                                e.nights.push((n, Night::Off));
                            }
                        }
                    }
                    s.outcome.push("You'll see a counselor together, Tuesday evenings.".into());
                }
                894 => s.outcome.push(format!("You promised to be home more. {her} will be counting.")),
                _ => {
                    yp::remember(w, d, Saw::Blamed);
                    if let Some(c) = w.career.as_mut() {
                        c.life.home = (c.life.home - 0.05).max(0.02);
                    }
                    s.outcome.push(format!("You told {her} it's the job. It didn't land."));
                }
            }
        }
        896 => {
            let her = yp::spouse(w).map_or(String::new(), |p| p.first.clone());
            s.outcome.push(format!("You told {her} you want a divorce."));
            divorce(w, d, true);
        }
        _ => {}
    }
    s.end();
}

/// The names to pick from for the baby a name scene is about.
fn name_choices(w: &World, s: &Scene) -> Vec<String> {
    let Some(k) = yp::children(w).get(s.c as usize) else { return Vec::new() };
    babies(w, k.born, false).into_iter().next().map_or(Vec::new(), |b| b.1)
}

/// Never answered: not yet; she names the baby; you call; nothing said in
/// a hard stretch.
pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    s.handed = Some("nobody".into());
    match s.b {
        RING => s.outcome.push("The night passed. Another time.".into()),
        PROPOSES | RAISES => {
            let code = if s.b == PROPOSES { 883 } else { 886 };
            answer(w, s, code);
            s.outcome.insert(0, "You never gave an answer. That was an answer.".into());
        }
        NAME => s.outcome.push("The name stands as it was chosen.".into()),
        SICK => answer(w, s, 892),
        ROUGH => s.outcome.push("You never answered her. That was an answer.".into()),
        _ => {}
    }
}

/// What you'd hand off, in the scene's words (`handoff`).
pub fn hand_words(b: u64) -> (&'static str, &'static str, &'static str, &'static str) {
    match b {
        RING => ("Not tonight", "The night passes.", "Your question", "Only you can ask it."),
        PROPOSES => ("Say nothing", "You never answer. That's an answer.", "Your answer", "Yes, not yet, or over."),
        RAISES => ("Say nothing", "You never answer. That's an answer.", "Your answer", "Propose, not yet, or over."),
        NAME => ("Leave it", "The name stands as it was chosen.", "The name", "Yours to pick."),
        SICK => ("Call", "You call every night and stay with the team.", "Going home", "Fly home, or call."),
        _ => (
            "Say nothing",
            "You never answer her. That's an answer.",
            "Your answer",
            "Counseling, a promise, or the job.",
        ),
    }
}

/// Someone you're seeing ends here (`dating`'s ending, by its scenes).
fn end_seeing(w: &mut World, d: Date, by_you: bool, why: String) {
    dating::end(w, d, by_you, why);
}
