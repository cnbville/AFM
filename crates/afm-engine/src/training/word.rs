//! His word on his own work (Cain 2026-12-25: "so how can i trust that he
//! actually does it").
//!
//! A player who tells you yes, he'll hit the upper body, stay after
//! practice for his routes or watch more film, gave you his word. It is
//! kept here with what it is on, and it is real work: three sessions a week
//! on his own for twelve weeks (`SESSIONS`, `DAYS`).
//!
//! - **Whether he does them is the man** (`odds`): his work ethic first,
//!   then his professionalism, how he meant it when he said it
//!   (`asks::effort`), his mood, and whether you put something up for it.
//!   It is easy in week one; a man who doesn't love the work lets it slide
//!   as the weeks go by, and asked again he starts over. No flat rule, no
//!   sure thing.
//! - **An injury is no broken word**: a week he couldn't do that work is
//!   excused (`able`) and his time runs a week longer. A bad ankle doesn't
//!   stop a man's bench press.
//! - **Every session he does counts** (`lifts`, `lessons`, `sworn`): on a
//!   rating it is 20 minutes of a focus on it, in a standard career inside
//!   his limits as any focus; in an open career extra film and work are
//!   hours of his own, and a promise on his weight moves his body plan.
//! - **Your staff keeps the sheet** (`Word::weeks`): each week's sessions
//!   are on his Development tab, with his bench, squat or 40 the day he
//!   said it and now. They tell you once when he is letting it slide.
//! - **It ends kept, half kept or broken** (`close`), he knows which in
//!   every later talk (`to_him`), and what you told him you'd do for it
//!   (`Cond::Work`) comes due or falls away with it.
//!
//! Every size here is proposed, not confirmed.

use super::seat::SeatTraining;
use super::{FAMILIES, family_of};
use crate::attributes::Attr;
use crate::calendar::{Date, Loudness, date_text};
use crate::development::{Focus, focus_take};
use crate::game::sim::InjuryKind;
use crate::open_learning as learning;
use crate::player::{Player, Trait};
use crate::positions::weight;
use crate::rng::clamp;
use crate::text::lower;
use crate::world::World;
use crate::world::folk::persona::asks::Effort;
use crate::world::folk::persona::terms::Request;
use crate::world::folk::promise::Cond;
use crate::world::folk::talks::{Promise, PromiseKind, PromiseTo};
use crate::world::folk::{self, Team};

/// Sessions a week he owes, and the minutes each is worth.
pub const SESSIONS: u8 = 3;
const SESSION_MINUTES: f64 = 20.0;
/// A session of film or extra work, in hours of his own (open careers).
const SESSION_HOURS: f64 = 2.0 / 3.0;
/// His word runs twelve weeks, a week longer for each he couldn't work, and
/// half a year at most.
pub const DAYS: i32 = 84;
const LONGEST: i32 = 182;
/// Too few weeks he could work in all that time say nothing about his word.
const LEAST: u32 = 6;
/// The share of his sessions that keeps his word, and that half keeps it.
pub const KEPT: f64 = 0.75;
pub const PARTLY: f64 = 0.5;
/// How long a word that ended stays between you.
const REMEMBERED: i32 = 730;

// The odds he does a session, as a logistic's parts.
const START: f64 = 1.5;
const WORK_ETHIC: f64 = 0.9;
const PROFESSIONAL: f64 = 0.4;
const MOOD: f64 = 0.5;
/// You put something up for it.
const STAKE: f64 = 0.35;
/// What each week since he said it takes from a middling man; one who loves
/// the work loses nothing.
const FADE: f64 = 0.07;
/// Each other word he is keeping at the same time.
const SPREAD: f64 = 0.4;
/// Good weeks and bad ones.
const WEEK: f64 = 0.5;
/// How far this word takes with him or doesn't, whoever he is.
const TAKES: f64 = 1.0;

/// What his word is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum On {
    /// One rating: his upper body, his legs, his speed, his hands.
    Skill(Attr),
    Film,
    /// More work of his own, with nothing named.
    Extra,
    /// A weight to make, in pounds.
    Weight(u16),
}

/// How it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum End {
    Kept,
    Partly,
    Broken,
    /// Hurt nearly all the way through: nothing to hold him to.
    Closed,
}

/// One week on the sheet, by the Monday after it. `due` is 0 for a week he
/// couldn't do that work.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Week {
    pub monday: Date,
    pub done: u8,
    pub due: u8,
}

/// A player's word to you on his own work.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Word {
    pub id: u32,
    pub day: Date,
    pub on: On,
    /// How he meant it.
    pub meant: f32,
    /// The last day he said it (asked again, he starts fresh).
    pub again: Date,
    pub until: Date,
    /// His test number the day he said it (`number`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub then: Option<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weeks: Vec<Week>,
    /// Your staff told you he was letting it slide.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub warned: bool,
    /// How it ended, the day and his number then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<(End, Date, Option<u16>)>,
}

/// Where an open word stands on the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    New,
    Keeping,
    Slipping,
    NotDoing,
}

impl Word {
    /// Sessions done and owed.
    pub fn total(&self) -> (u32, u32) {
        self.weeks.iter().fold((0, 0), |a, x| (a.0 + u32::from(x.done), a.1 + u32::from(x.due)))
    }

    fn share(&self) -> Option<f64> {
        let (done, due) = self.total();
        (due > 0).then(|| f64::from(done) / f64::from(due))
    }

    pub fn pace(&self) -> Pace {
        match self.share() {
            None => Pace::New,
            Some(s) if s >= KEPT => Pace::Keeping,
            Some(s) if s >= PARTLY => Pace::Slipping,
            Some(_) => Pace::NotDoing,
        }
    }

    fn week_of(&self, d: Date) -> Option<&Week> {
        self.weeks.last().filter(|x| x.monday == d && self.end.is_none())
    }
}

impl On {
    /// What he said he'd do, after "to" ("lift for his upper body on his
    /// own"), with `his` "your" on his own card.
    pub fn what(self, his: &str) -> String {
        use Attr::*;
        match self {
            On::Skill(Strength) => format!("lift for {his} upper body on {his} own"),
            On::Skill(LowerBody) => format!("lift for {his} legs on {his} own"),
            On::Skill(Speed) => format!("work on {his} speed on {his} own"),
            On::Skill(Stamina) => format!("do extra conditioning on {his} own"),
            On::Skill(a) => format!("work on {his} {} on {his} own", lower(a.label())),
            On::Film => format!("watch more film on {his} own"),
            On::Extra => format!("put in more work on {his} own"),
            On::Weight(lbs) => format!("get to {lbs} pounds"),
        }
    }

    /// The sessions on the sheet.
    pub fn sessions(self) -> String {
        use Attr::*;
        match self {
            On::Skill(Strength) => "upper body lifts".into(),
            On::Skill(LowerBody) => "leg lifts".into(),
            On::Skill(Stamina) => "conditioning sessions".into(),
            On::Skill(a) => format!("{} sessions", lower(a.label())),
            On::Film => "film sessions".into(),
            On::Extra => "extra sessions".into(),
            On::Weight(_) => "meal and lifting plans".into(),
        }
    }

    /// Who keeps the sheet.
    fn staff(self) -> &'static str {
        match self {
            On::Skill(a) if !learning::teachable(a) => "strength",
            On::Weight(_) => "strength",
            _ => "position",
        }
    }

    /// The test your strength staff reads it on.
    pub fn test(self) -> Option<&'static str> {
        use Attr::*;
        match self {
            On::Skill(Strength) => Some("Bench"),
            On::Skill(LowerBody) => Some("Squat"),
            On::Skill(Speed | Acceleration) => Some("40"),
            On::Skill(Agility) => Some("Shuttle"),
            On::Skill(Jumping) => Some("Vertical"),
            On::Weight(_) => Some("Weight"),
            _ => None,
        }
    }

    /// A test number in words.
    pub fn number_words(self, n: u16) -> String {
        match self.test() {
            Some("40" | "Shuttle") => format!("{}.{:02}", n / 100, n % 100),
            Some("Vertical") => format!("{} in", f64::from(n) / 2.0),
            _ => format!("{n} lb"),
        }
    }
}

// ---------------------------------------------------------------------------
// What he was asked, from your words.

/// Words for a rating or for film, beside the ratings' own names.
const MEANS: [(&str, On); 48] = {
    use Attr::*;
    use On::{Film, Skill};
    [
        ("upper body", Skill(Strength)),
        ("bench", Skill(Strength)),
        ("strength", Skill(Strength)),
        ("stronger", Skill(Strength)),
        ("muscle", Skill(Strength)),
        ("weight room", Skill(Strength)),
        ("weights", Skill(Strength)),
        ("lift", Skill(Strength)),
        ("lower body", Skill(LowerBody)),
        ("legs", Skill(LowerBody)),
        ("squat", Skill(LowerBody)),
        ("faster", Skill(Speed)),
        ("top end", Skill(Speed)),
        ("forty", Skill(Speed)),
        ("burst", Skill(Acceleration)),
        ("first step", Skill(Acceleration)),
        ("explosive", Skill(Acceleration)),
        ("change of direction", Skill(Agility)),
        ("quickness", Skill(Agility)),
        ("conditioning", Skill(Stamina)),
        ("in shape", Skill(Stamina)),
        ("cardio", Skill(Stamina)),
        ("endurance", Skill(Stamina)),
        ("vertical", Skill(Jumping)),
        ("film", Film),
        ("tape", Film),
        ("playbook", Film),
        ("study", Film),
        ("hands", Skill(Catching)),
        ("catch", Skill(Catching)),
        ("drops", Skill(Catching)),
        ("routes", Skill(RouteRunning)),
        ("route", Skill(RouteRunning)),
        ("tackle", Skill(Tackling)),
        ("man cover", Skill(ManCoverage)),
        ("man to man", Skill(ManCoverage)),
        ("zone", Skill(ZoneCoverage)),
        ("pass protection", Skill(PassBlocking)),
        ("pass pro", Skill(PassBlocking)),
        ("blitz pickup", Skill(PassBlocking)),
        ("pass block", Skill(PassBlocking)),
        ("run block", Skill(RunBlocking)),
        ("fumbl", Skill(BallSecurity)),
        ("vision", Skill(BallCarrierVision)),
        ("hand placement", Skill(HandUse)),
        ("deep ball", Skill(DeepAccuracy)),
        ("accuracy", Skill(ShortAccuracy)),
        ("pocket", Skill(PocketPresence)),
    ]
};

/// Words that say a man is to work on himself, for an ask the ear had no
/// name for ("lead the room in the weight room" is not one).
const WORK: [&str; 26] = [
    "work on",
    "work at",
    "working on",
    "keep working",
    "improve",
    "get better",
    "get stronger",
    "get faster",
    "get in shape",
    "get in the",
    "get your",
    "hit the",
    "live in",
    "lift",
    "train",
    "study",
    "watch",
    "put in",
    "put time",
    "grind",
    "build",
    "add muscle",
    "add strength",
    "clean up",
    "sharpen",
    "spend more time",
];

/// What the words name for him to work on: the first thing they name.
fn named(p: &Player, words: &str) -> Option<On> {
    // Lowered only to match words.
    let low = words.to_lowercase();
    let said = format!(" {} ", low.replace(['-', '_', ',', '.', '\''], " "));
    let find = |x: &str| said.find(&format!(" {x}"));
    let his = |a: Attr| !learning::teachable(a) || learning::drilled(a) && weight(p.position, a) > 0.0;
    let by_name = Attr::ALL.iter().filter(|&&a| his(a)).filter_map(|&a| {
        let name = a.label().to_lowercase();
        find(&name).map(|at| (at, std::cmp::Reverse(name.len()), On::Skill(a)))
    });
    let by_means = MEANS
        .iter()
        .filter(|(_, on)| !matches!(on, On::Skill(a) if !his(*a)))
        .filter_map(|&(x, on)| find(x).map(|at| (at, std::cmp::Reverse(x.len()), on)));
    let on = by_name.chain(by_means).min_by_key(|x| (x.0, x.1)).map(|x| x.2)?;
    // Reading the game is film work.
    Some(match on {
        On::Skill(a) if learning::drilled(a) && a.category() == crate::attributes::Category::Mental => On::Film,
        on => on,
    })
}

/// What an ask has him work on by himself; None for an ask that is no work
/// of his own.
pub fn on(p: &Player, ask: &Request) -> Option<On> {
    match ask {
        Request::OwnWork(s) => Some(named(p, s).unwrap_or(On::Extra)),
        Request::Weight(lbs) if *lbs > 0.0 => Some(On::Weight(lbs.round() as u16)),
        Request::Other(s) => {
            // Lowered only to match words.
            let low = s.to_lowercase();
            WORK.iter().any(|x| low.contains(x)).then(|| named(p, s)).flatten()
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// He gives it.

/// He gave you his word on it: kept from today, or, on what he already
/// said, started over. Returns what happened, in words. None for a man who
/// isn't yours.
pub fn give(w: &mut World, id: u32, on: On, how: Effort) -> Option<String> {
    let team = Team::seat(w)?;
    let i = w.person_at(id)?;
    team.roster(w).contains(&i).then_some(())?;
    let today = w.today;
    let meant = match how {
        Effort::Owns => 0.35,
        Effort::Does => 0.0,
        Effort::Motions => -0.6,
    };
    let same = |x: &Word| {
        x.id == id && x.end.is_none() && (x.on == on || matches!((x.on, on), (On::Weight(_), On::Weight(_))))
    };
    let read = match how {
        Effort::Owns => "He means it.",
        Effort::Does => "He sounds willing.",
        Effort::Motions => "You're not sure he means it.",
    };
    let then = number(w, i, on);
    if let Some(x) = w.training.words.iter_mut().find(|x| same(x)) {
        let fresh = x.again == today;
        (x.meant, x.again, x.on, x.warned) = (meant, today, on, false);
        return Some(if fresh {
            format!("You have his word to {}.", on.what("his"))
        } else {
            format!("He gave you his word again to {}. {read}", on.what("his"))
        });
    }
    let until = today.add(DAYS);
    let x = Word { id, day: today, on, meant, again: today, until, then, weeks: Vec::new(), warned: false, end: None };
    w.training.words.push(x);
    Some(format!(
        "He gave you his word to {}, {SESSIONS} times a week until {}. {read} Your staff keeps count on his Development tab.",
        on.what("his"),
        date_text(until)
    ))
}

/// His test number today, by the strength staff's own stopwatch and plates:
/// the same day's noise each time, so what moves is him.
pub fn number(w: &World, i: usize, on: On) -> Option<u16> {
    let p = &w.people[i].player;
    let row = super::seat::test_row(p, w.options.seed as u64 ^ 0x3EED);
    Some(match on.test()? {
        "Bench" => row.bench,
        "Squat" => row.squat,
        "40" => row.forty,
        "Shuttle" => row.shuttle,
        "Vertical" => u16::from(row.vertical),
        _ => crate::body::body_now(p).weight.round().clamp(0.0, 999.0) as u16,
    })
}

/// He left your team: what he hadn't finished goes with him.
pub(crate) fn he_left(t: &mut SeatTraining, id: u32) {
    t.words.retain(|x| x.id != id || x.end.is_some());
}

// ---------------------------------------------------------------------------
// The week.

/// Whether he could do this work with what he has: an injury in the body
/// part stops it, any injury stops work on the field, and nothing but his
/// head stops film.
fn able(on: On, kind: Option<InjuryKind>) -> bool {
    use InjuryKind::*;
    if matches!(kind, Some(Concussion | Neck)) {
        return false;
    }
    let arm = matches!(kind, Some(Shoulder | Hand | Ribs | Back | Fracture));
    match on {
        On::Film => true,
        On::Skill(Attr::Strength) => !arm,
        On::Weight(_) => true,
        On::Skill(_) | On::Extra => matches!(kind, Some(Bruise)),
    }
}

/// What kept him off the field in the middle of the week before `monday`:
/// `Some(None)` when nobody wrote down what.
fn hurt(w: &World, id: u32, i: usize, monday: Date) -> Option<Option<InjuryKind>> {
    let mid = monday.add(-4);
    let t = &w.training;
    let healing = t.healing.get(&id).filter(|h| h.from <= mid && h.back > mid).map(|h| Some(h.kind));
    healing.or_else(|| t.hurt.iter().find(|h| h.id == id && h.from <= mid && h.until > mid).map(|h| h.kind)).or_else(
        || {
            let c = w.people[i].pro.as_ref()?;
            t.pro_restriction(id, mid, c.out_days, c.out_weeks).map(|x| x.1)
        },
    )
}

/// The odds he does one session, `weeks` after he last gave his word, with
/// `others` more words to keep. The man, and nothing else.
pub fn odds(p: &Player, mood: f64, meant: f64, stake: bool, weeks: f64, others: usize, luck: f64) -> f64 {
    let drive = (p.personality.work_ethic - 10.0) / 3.5;
    let x = START
        + WORK_ETHIC * drive
        + PROFESSIONAL * p.personality.traits.z(Trait::Professionalism)
        + meant
        + MOOD * mood
        + if stake { STAKE } else { 0.0 }
        - FADE * weeks * clamp(1.0 - 0.8 * drive, 0.0, 2.5)
        - SPREAD * others as f64
        + luck;
    1.0 / (1.0 + (-x).exp())
}

/// Each Monday, before the week's growth: the sheet for the week behind,
/// and the words that are due.
pub(crate) fn monday(w: &mut World, d: Date) {
    if w.training.words.is_empty() {
        return;
    }
    let Some(team) = Team::seat(w) else { return };
    let ids: Vec<u32> = team.roster(w).iter().map(|&i| w.people[i].player.id).collect();
    w.training.words.retain(|x| match x.end {
        Some((_, on, _)) => on.days_to(d) <= REMEMBERED,
        None => ids.contains(&x.id),
    });
    for k in 0..w.training.words.len() {
        let x = &w.training.words[k];
        if x.end.is_some() || x.weeks.last().is_some_and(|y| y.monday >= d) {
            continue;
        }
        let Some(i) = w.person_at(x.id) else { continue };
        // The week he said it: what was left of it.
        let owed = match x.day.days_to(d) {
            ..=1 => 0,
            2 => 1,
            3 | 4 => 2,
            _ => SESSIONS,
        };
        if owed == 0 {
            continue;
        }
        let (id, on, meant, again) = (x.id, x.on, f64::from(x.meant), x.again);
        let since = f64::from(again.days_to(d)) / 7.0;
        let others = w.training.words.iter().filter(|y| y.id == id && y.end.is_none()).count() - 1;
        let free = hurt(w, id, i, d).is_none_or(|kind| able(on, kind));
        let key = w.options.seed as u64 ^ (d.0 as u64) << 20 ^ 0x3EED ^ (k as u64) << 52;
        let (mut done, due) = (0, if free { owed } else { 0 });
        if free {
            let p = &w.people[i];
            // How this one takes with him, the same every week until he
            // says it again.
            let said = w.options.seed as u64 ^ (again.0 as u64) << 20 ^ 0x5A1D;
            let luck = TAKES * crate::world::season::key_normal(said, id as u64);
            let odds = odds(&p.player, f64::from(p.mood), meant, !stakes(w, id).is_empty(), since, others, luck);
            let week = WEEK * crate::world::season::key_normal(key, id as u64);
            let x = (odds / (1.0 - odds)).ln() + week;
            let odds = 1.0 / (1.0 + (-x).exp());
            done = (0..owed)
                .filter(|&s| crate::world::season::key_uniform(key ^ (u64::from(s) + 1) << 44, id as u64) < odds)
                .count() as u8;
        }
        let x = &mut w.training.words[k];
        x.weeks.push(Week { monday: d, done, due });
        if due == 0 && x.day.days_to(x.until) < LONGEST {
            x.until = x.until.add(7);
        }
        let over = d >= x.until;
        let slips = !x.warned && x.weeks.iter().filter(|y| y.due > 0).count() >= 3 && {
            let last: Vec<&Week> = x.weeks.iter().rev().filter(|y| y.due > 0).take(3).collect();
            let sum = |f: fn(&Week) -> u8| last.iter().map(|y| f64::from(f(y))).sum::<f64>();
            sum(|y| y.done) < PARTLY * sum(|y| y.due)
        };
        if over {
            close(w, k, i, d);
        } else if slips {
            slide(w, k, i, d);
        }
    }
}

/// What you told him you'd do for it, still open, in words.
pub fn stakes(w: &World, id: u32) -> Vec<String> {
    let to = PromiseTo::Player(id);
    let promised =
        w.folk.promises.iter().filter(|p| p.to == to && p.kept.is_none() && p.terms.cond == Cond::Work).map(put_up);
    let planned = w
        .folk
        .plans
        .iter()
        .filter(|x| x.him() == to && x.end.is_none())
        .filter_map(|x| x.what.as_deref().filter(|p| p.terms.cond == Cond::Work).map(put_up));
    promised.chain(planned).collect()
}

/// The thing itself, without its season and its condition.
fn put_up(p: &Promise) -> String {
    if let Some(s) = p.shape.as_deref() {
        return s.plain.clone();
    }
    p.terms.usage.filter(|_| p.kind == PromiseKind::Usage).map_or_else(|| p.kind.words(), |u| u.words())
}

/// Your staff tells you once that he is letting it slide.
fn slide(w: &mut World, k: usize, i: usize, d: Date) {
    let who = folk::player_link(w, i);
    let x = &mut w.training.words[k];
    x.warned = true;
    let (id, on) = (x.id, x.on);
    let (done, due) =
        x.weeks.iter().rev().filter(|y| y.due > 0).take(3).fold((0, 0), |a, y| (a.0 + y.done, a.1 + y.due));
    let text = format!(
        "{who} is letting his word to you slide: {done} of his last {due} {}. He said he'd {}.",
        on.sessions(),
        on.what("his")
    );
    w.training.note(d, id, on.staff(), text.clone());
    folk::note(w, "talk", "His word to you".into(), text.clone(), None);
    folk::post_mine_about(w, d, Loudness::Small, false, "people: promise", &text, None, Some(id));
}

/// His time is up: kept, half kept or broken. A weight is read on the
/// scale, everything else on the sheet.
fn close(w: &mut World, k: usize, i: usize, d: Date) {
    let who = folk::player_link(w, i);
    let x = &w.training.words[k];
    let (id, on, then) = (x.id, x.on, x.then);
    let now = number(w, i, on);
    let (done, due) = x.total();
    let share = match (on, then, now) {
        (On::Weight(to), Some(a), Some(b)) => {
            let (to, a, b) = (f64::from(to), f64::from(a), f64::from(b));
            if (to - b).abs() <= 3.0 { 1.0 } else { clamp((b - a) / (to - a), 0.0, 1.0) }
        }
        _ => x.share().unwrap_or(0.0),
    };
    let end = match share {
        _ if due < LEAST => End::Closed,
        s if s >= KEPT => End::Kept,
        s if s >= PARTLY => End::Partly,
        _ => End::Broken,
    };
    let yours = stakes(w, id);
    w.training.words[k].end = Some((end, d, now));
    let sheet = format!("{done} of {due} {}", on.sessions());
    let mut text = match end {
        End::Kept => format!("{who} kept his word to {}: {sheet}.", on.what("his")),
        End::Partly => format!("{who} only half kept his word to {}: {sheet}.", on.what("his")),
        End::Broken => format!("{who} didn't keep his word to {}: {sheet}.", on.what("his")),
        End::Closed => format!("{who} was hurt too long to be held to his word to {}.", on.what("his")),
    };
    if let (Some(test), Some(a), Some(b)) = (on.test(), then, now) {
        text.push_str(&format!(" {test}: {} then, {} now.", on.number_words(a), on.number_words(b)));
    }
    if !yours.is_empty() {
        let what = yours.join(" and ");
        text.push_str(&match end {
            End::Kept => format!(" What you put up for it ({what}) is yours to do now."),
            End::Closed => String::new(),
            _ => format!(" What you put up for it ({what}) no longer holds you."),
        });
    }
    w.training.note(d, id, on.staff(), text.clone());
    folk::note(w, "talk", "His word to you".into(), text.clone(), None);
    folk::post_mine_about(w, d, Loudness::Small, false, "people: promise", &text, None, Some(id));
}

/// Whether he held up his end of what you said on `made` (`Cond::Work`):
/// None while his word is open, or when he never gave one (`Some(None)`).
pub(crate) fn held(w: &World, id: u32, made: Date) -> Option<Option<bool>> {
    let x = w.training.words.iter().rev().find(|x| x.id == id && x.end.is_none_or(|e| e.1 >= made))?;
    Some(match x.end {
        None | Some((End::Closed, ..)) => None,
        Some((e, ..)) => Some(e == End::Kept),
    })
}

// ---------------------------------------------------------------------------
// What the sessions do.

/// The ratings his sessions of this week work on in a standard career (and
/// his body in any), each with its extra part of the year: `passed` is the
/// part of each family's year the week is. With his focus on the same
/// rating the two share a focus's 60 minutes.
pub(crate) fn lifts(
    t: &SeatTraining,
    p: &Player,
    d: Date,
    passed: &[f64; FAMILIES],
    focus: Option<Focus>,
) -> Vec<(Attr, f64)> {
    let mut out = Vec::new();
    for x in t.words.iter().filter(|x| x.id == p.id) {
        let Some(week) = x.week_of(d) else { continue };
        let minutes = SESSION_MINUTES * f64::from(week.done);
        // Extra work with nothing named goes where he is furthest behind.
        let on: [Option<(Attr, f64)>; 2] = match x.on {
            On::Skill(a) => [Some((a, 1.0)), None],
            On::Film => [Some((Attr::PlayRecognition, 0.5)), Some((Attr::FootballIq, 0.5))],
            On::Extra => [Some((furthest_behind(p), 0.7)), Some((Attr::PlayRecognition, 0.3))],
            On::Weight(_) => [None, None],
        };
        for (a, part) in on.into_iter().flatten().filter(|x| super::deferred(p, x.0)) {
            let left = (60.0 - focus.map_or(0.0, |f| f.minutes_on(a))).max(0.0);
            let worth = focus_take(p.takes_teaching()) * (minutes * part).min(left) / 60.0;
            if worth > 0.0 {
                out.push((a, passed[family_of(a) as usize] * worth));
            }
        }
    }
    out
}

/// Where a man who works extra on nothing in particular puts it: the skill
/// of his job he is furthest behind in, a little sooner the more his job asks
/// of it (one that is a fifth of the job may be 6 points better than one that
/// is a twentieth).
fn furthest_behind(p: &Player) -> Attr {
    let asked = Attr::ALL.into_iter().filter(|&a| learning::drilled(a)).map(|a| (a, weight(p.position, a)));
    let behind = asked.filter(|x| x.1 >= 0.04).map(|(a, w)| (a, 40.0 * w - p.attributes.get(a)));
    behind.reduce(|worst, x| if x.1 > worst.1 { x } else { worst }).map_or(Attr::PlayRecognition, |x| x.0)
}

/// The same for a taught skill in an open career: an hour a week alone is
/// worth a focus's half hour with his coach.
pub(crate) fn lessons(t: &SeatTraining, p: &mut Player, d: Date, passed: &[f64; FAMILIES]) {
    for x in t.words.iter().filter(|x| x.id == p.id) {
        let (On::Skill(a), Some(week)) = (x.on, x.week_of(d)) else { continue };
        let g = p.train.ctx(p, None, None);
        // A corner's bench press is no part of his job's year, so it has no
        // landing to ride on: the sessions move it by themselves.
        if !super::defers(p.train.position(), a) && super::grows(p, a) {
            let took = focus_take(p.takes_teaching()) * SESSION_MINUTES * f64::from(week.done) / 60.0;
            let share = passed[family_of(a) as usize] * took;
            let rate =
                g.rate(a, crate::development::growth_age_factor(p.train.development_age(), a.profile().growth_window));
            crate::development::grow_share(&mut p.attributes, &mut p.ceilings, a, rate, share, 0.0, 0.0);
        }
        let Some(mut history) = p.learning.filter(|_| learning::drilled(a)) else { continue };
        // The same drill as any other: it goes stale on it too.
        let did = f64::from(week.done) / f64::from(SESSIONS);
        let pays = learning::fresh_pay(g.level) * history.also(a, did);
        p.learning = Some(history);
        let year = learning::FOCUS_YEAR * g.learning(p.train.age_now()) * pays;
        let part = passed[super::instruction::lesson_family(p) as usize] * did;
        p.attributes.set(a, learning::everyday(p.attributes.get(a), year * part, 0.0));
    }
}

/// The hours of his own he gives his word this week, by the last sheet
/// (open careers).
pub fn sworn(t: &SeatTraining, id: u32) -> f64 {
    let mine = t.words.iter().filter(|x| x.id == id && x.end.is_none() && matches!(x.on, On::Film | On::Extra));
    mine.filter_map(|x| x.weeks.last()).map(|x| SESSION_HOURS * f64::from(x.done)).sum()
}

/// How fast he moves toward the weight he gave his word on, beside a man
/// who only has it on his plan.
pub(crate) fn weight_pace(t: &SeatTraining, id: u32, d: Date) -> f64 {
    let word = t.words.iter().find(|x| x.id == id && matches!(x.on, On::Weight(_)));
    word.and_then(|x| x.week_of(d)).map_or(1.0, |x| 0.4 + 0.8 * f64::from(x.done) / f64::from(SESSIONS))
}

/// The sessions he did this week, by what they were, for his load.
pub(crate) fn did(t: &SeatTraining, id: u32, d: Date) -> Vec<(super::plan::Kind, u8)> {
    use super::plan::Kind;
    let kind = |on: On| match on {
        On::Film => Kind::Film,
        On::Skill(Attr::Strength | Attr::LowerBody) | On::Weight(_) => Kind::WeightRoom,
        _ => Kind::Individual,
    };
    t.words.iter().filter(|x| x.id == id).filter_map(|x| x.week_of(d).map(|y| (kind(x.on), y.done))).collect()
}

// ---------------------------------------------------------------------------
// What stays between you.

/// How it stands, in words.
fn stands(x: &Word) -> String {
    let (done, due) = x.total();
    let sheet = format!("{done} of {due} {}", x.on.sessions());
    match (x.end.map(|e| e.0), x.pace()) {
        (Some(End::Kept), _) => format!("kept ({sheet})"),
        (Some(End::Partly), _) => format!("only half kept ({sheet})"),
        (Some(End::Broken), _) => format!("not kept ({sheet})"),
        (Some(End::Closed), _) => "nothing to hold him to: he was hurt too long".into(),
        (None, Pace::New) => "it has just started".into(),
        (None, Pace::Keeping) => format!("he's doing it so far ({sheet})"),
        (None, Pace::Slipping) => format!("he's letting it slip ({sheet})"),
        (None, Pace::NotDoing) => format!("he isn't doing it ({sheet})"),
    }
}

/// His words to you for his card, in the second person: he knows what he
/// did.
pub fn to_him(w: &World, id: u32) -> Vec<String> {
    let mine = w.training.words.iter().rev().filter(|x| x.id == id).take(3);
    let mut out: Vec<String> = mine
        .map(|x| {
            let (done, due) = x.total();
            let sheet = format!("{done} of {due} {}", x.on.sessions());
            let how = match (x.end.map(|e| e.0), x.pace()) {
                (Some(End::Kept), _) => format!("and you kept it ({sheet})"),
                (Some(End::Partly), _) => format!("and you only half did it ({sheet}); he knows"),
                (Some(End::Broken), _) => format!("and you didn't do it ({sheet}); he knows"),
                (Some(End::Closed), _) => "but you were hurt too long to do it".into(),
                (None, Pace::New) => "and you've just started".into(),
                (None, Pace::Keeping) => format!("and you're doing it ({sheet} so far)"),
                (None, _) => format!("and you've been skipping it ({sheet} so far); his staff keeps count"),
            };
            format!("On {} you gave the coach your word to {}, {how}", date_text(x.day), x.on.what("your"))
        })
        .collect();
    let yours = stakes(w, id);
    if !yours.is_empty() {
        out.push(format!("What the coach put up for your word: {}", yours.join(" and ")));
    }
    out
}

/// The word that counts most in a talk about where he stands, in the second
/// person, and whether it speaks for him: one he isn't keeping or didn't
/// keep in the last half year, else one he is keeping or kept.
pub(crate) fn on_the_table(w: &World, id: u32) -> Option<(String, bool)> {
    let mine = |x: &&Word| x.id == id && x.end.is_none_or(|e| e.1.days_to(w.today) <= LONGEST);
    let reads = |x: &Word| match (x.end.map(|e| e.0), x.pace()) {
        (Some(End::Kept), _) | (None, Pace::Keeping) => Some(true),
        (Some(End::Partly | End::Broken), _) | (None, Pace::Slipping | Pace::NotDoing) => Some(false),
        _ => None,
    };
    let words = &w.training.words;
    let (x, kept) = [false, true]
        .iter()
        .find_map(|&want| words.iter().rev().filter(mine).find(|x| reads(x) == Some(want)).map(|x| (x, want)))?;
    let (done, due) = x.total();
    let sheet = format!("{done} of {due} {}", x.on.sessions());
    let how = match (x.end.is_some(), kept) {
        (true, true) => "and you kept it",
        (true, false) => "and you didn't keep it",
        (false, true) => "and you're keeping it",
        (false, false) => "and you aren't keeping it",
    };
    Some((format!("you gave the coach your word to {} {how}: {sheet}", x.on.what("your")), kept))
}

/// His words to you for your screens: the day, what and how it stands, and
/// whether he kept it (None while it's open or closed).
pub fn to_you(w: &World, id: u32) -> Vec<(Date, String, Option<bool>)> {
    let mine = w.training.words.iter().filter(|x| x.id == id);
    mine.map(|x| {
        let kept = match x.end.map(|e| e.0) {
            Some(End::Kept) => Some(true),
            Some(End::Broken | End::Partly) => Some(false),
            _ => None,
        };
        (x.day, format!("He gave you his word to {}: {}", x.on.what("his"), stands(x)), kept)
    })
    .collect()
}

#[cfg(test)]
mod tests;
