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
//! - **School is his word too** (2026-12-29; before, a yes to going to class
//!   or to a tutor ran nothing): going to class, a tutor and study hall, for
//!   as many weeks of class (`On::Class`, `On::Tutor`, `On::Hall`). Class is
//!   where he is: his word keeps him from skipping (`schoolward`), and the
//!   sheet is his real attendance record (`classes::Going`), never a second
//!   roll. A tutor is help with the work: the sessions he goes to lift this
//!   term's grades (`pays`), not how often he is in class.
//! - **Summer school is his word too** (2026-12-30; before, a yes to it ran
//!   nothing, since only a man short for the fall was ever sent): a class in
//!   each of the two sessions still to come (`On::Summer`). He signs up on
//!   the session's first day or doesn't (`signs_up`), goes or skips on the
//!   same attendance record, and the hours and grades go on his transcript
//!   (`grades::summer`). It ends the day they are in (`summer_home`).
//! - **In high school too** (2026-12-31; before, a high schooler's yes to it
//!   ran nothing and a recruit's word wasn't kept at all): his state's own
//!   two sessions, with the class he failed or a low mark first
//!   (`classes::summers`). A college coach holds a recruit to it as well:
//!   his counselor keeps the sheet. It ends when the marks are in
//!   (`school_summer_home`).
//! - **So are three things he does with the team** (2026-12-31): playing
//!   special teams, playing hurt and being there for camp (`field`).
//!
//! Every size here is proposed, not confirmed.

use super::seat::SeatTraining;
use super::{FAMILIES, family_of};
use crate::attributes::Attr;
use crate::calendar::{Date, Loudness, date_text};
use crate::carry::Carried;
use crate::development::{Focus, focus_take};
use crate::game::sim::InjuryKind;
use crate::open_learning as learning;
use crate::player::{Player, Trait};
use crate::positions::weight;
use crate::rng::clamp;
use crate::same::Same;
use crate::text::lower;
use crate::world::classes::{self, summers};
use crate::world::folk::persona::asks::Effort;
use crate::world::folk::persona::terms::Request;
use crate::world::folk::promise::Cond;
use crate::world::folk::talks::{Promise, PromiseKind, PromiseTo};
use crate::world::folk::{self, Team};
use crate::world::grades;
use crate::world::season::{key_normal, key_uniform};
use crate::world::{Person, Stage, World};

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

// School.

/// Times a week he sees a tutor: about an hour each.
const TUTOR_WEEK: u8 = 2;
/// What a whole term of a tutor twice a week lifts a usual student's grades,
/// in grade points. Tutoring lifts results by 0.29 of a standard deviation
/// over 89 trials (Nickow, Oreopoulos and Quan 2024) and by about a grade
/// step at a university (Hardt, Nagler and Rincke 2023); a term's grades
/// spread by about 0.6 of a point, and a little of the help is in every
/// man's level already.
const TUTOR: f64 = 0.15;
/// The weeks of class in a term.
const TERM: f64 = 15.0;
/// A night of study hall he didn't have to be at, beside one he owes
/// (`classes::HALL`): he would have done half of that work anyway.
const OWN_HALL: f64 = 0.5;
/// How much more a tutor does for a man a grade point under a 3.0: weak
/// students gain the most (Rickard and Mills 2018).
const NEEDS_IT: f64 = 0.4;
/// What his word to go to class does to how often he skips while he lives up
/// to it, on `classes::heed`'s log scale. A usual man's first weeks come to
/// 0.65, half his skipped days: meaning to do a thing moves what people do
/// by 0.36 of a standard deviation (Webb and Sheeran 2006, 47 experiments),
/// and a promise nobody means moves nothing (Weijers and others 2022, 973
/// students asked to commit to every class).
const TO_CLASS: f64 = 0.8;
/// The share of his days of class he may still skip and have kept his word,
/// and half kept it. A usual man skips 6 in 100 with no word given.
const MISSES: [f64; 2] = [0.05, 0.1];
/// The same in high school, where a usual boy skips 3 in 100.
const BOY_MISSES: [f64; 2] = [0.025, 0.05];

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
    /// Going to class.
    Class,
    /// Seeing a tutor.
    Tutor,
    /// Study hall.
    Hall,
    /// Summer school: the sessions still to come the day he said it.
    Summer,
    /// Playing special teams (`field`).
    Units,
    /// Playing on when he is hurt, once the medical staff lets him.
    Hurt,
    /// Being there for the voluntary weeks and reporting to camp.
    Report,
}

/// How it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum End {
    Kept,
    Partly,
    Broken,
    /// Hurt nearly all the way through, or too little school left: nothing to
    /// hold him to.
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
    /// He was in high school when he said it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub school: bool,
    /// Summer school's first day for a high schooler, by his state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Date>,
    /// Your staff told you he was letting it slide.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub warned: bool,
    /// What he does in the week under way, before it is on the sheet: its
    /// Monday (for playing hurt, the game the medical staff ruled on), done
    /// and owed (`field`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ahead: Option<(Date, u8, u8)>,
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

    /// How well `done` of `due` keeps this word. Class has a bar of its own,
    /// since every man goes most days: hardly a day missed, or for a man who
    /// skipped a lot before, half as many as then.
    fn grade(&self, done: u32, due: u32) -> End {
        if matches!(self.on, On::Class | On::Summer) {
            let missed = due.saturating_sub(done);
            let may = |x: f64| missed <= (x * f64::from(due)).ceil() as u32;
            let halved = self.then.is_some_and(|t| missed * 200 <= u32::from(t) * due);
            let bar = if self.school { BOY_MISSES } else { MISSES };
            return match () {
                _ if may(bar[0]) => End::Kept,
                _ if may(bar[1]) || halved => End::Partly,
                _ => End::Broken,
            };
        }
        match f64::from(done) / f64::from(due.max(1)) {
            s if s >= KEPT => End::Kept,
            s if s >= PARTLY => End::Partly,
            _ => End::Broken,
        }
    }

    /// Three weeks of hardly doing it, and your staff hasn't told you yet.
    fn slips(&self) -> bool {
        let last: Vec<&Week> = self.weeks.iter().rev().filter(|y| y.due > 0).take(3).collect();
        let sum = |f: fn(&Week) -> u8| last.iter().map(|y| u32::from(f(y))).sum::<u32>();
        !self.warned && last.len() == 3 && self.grade(sum(|y| y.done), sum(|y| y.due)) == End::Broken
    }

    pub fn pace(&self) -> Pace {
        let (done, due) = self.total();
        match self.grade(done, due) {
            _ if due == 0 => Pace::New,
            End::Kept => Pace::Keeping,
            End::Partly => Pace::Slipping,
            _ => Pace::NotDoing,
        }
    }

    /// His number today beside `then`: his test, or the days of class he has
    /// skipped since he said it.
    pub fn now(&self, w: &World, i: usize) -> Option<u16> {
        if self.on == On::Class {
            let (done, due) = self.total();
            return (due > 0).then(|| percent(due - done, due));
        }
        number(w, i, self.on)
    }

    /// Why nothing holds him to a word that closed.
    pub fn closed_why(&self) -> &'static str {
        match self.on {
            On::Summer if self.school => "he had no class left to make up",
            On::Summer => "his university had him suspended for the summer",
            On::Units => "there were too few games left",
            On::Hurt if self.warned => "your medical staff never let him",
            On::Hurt => "it never came up",
            x if x.school() => "there was too little school left in it",
            _ => "he was hurt too long",
        }
    }

    /// Summer school's first day for him: the first session still to come
    /// when he said it.
    pub fn summer_from(&self) -> Option<Date> {
        (self.on == On::Summer).then(|| {
            let (y, k) = grades::next_summer(self.day);
            self.from.unwrap_or(grades::session(y, k).0)
        })
    }

    fn week_of(&self, d: Date) -> Option<&Week> {
        self.weeks.last().filter(|x| x.monday == d && self.end.is_none())
    }
}

fn percent(n: u32, of: u32) -> u16 {
    (100.0 * f64::from(n) / f64::from(of.max(1))).round() as u16
}

impl On {
    /// Schoolwork, which grows no player.
    pub fn school(self) -> bool {
        matches!(self, On::Class | On::Tutor | On::Hall | On::Summer)
    }

    /// Something he does with the team, not work of his own: his spot on
    /// the units, playing hurt, being there (`field`).
    pub fn with_team(self) -> bool {
        matches!(self, On::Units | On::Hurt | On::Report)
    }

    /// The sessions he owes in a full week, where he does them on his own.
    fn weekly(self) -> u8 {
        if self == On::Tutor { TUTOR_WEEK } else { SESSIONS }
    }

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
            On::Class => "go to class".into(),
            On::Tutor => format!("see a tutor for {his} classes"),
            On::Hall => format!("put in {his} study hall hours"),
            On::Summer => "go to summer school".into(),
            On::Units => "play special teams".into(),
            On::Hurt => format!("play hurt when the medical staff lets {}", if his == "your" { "you" } else { "him" }),
            On::Report => "be there for the voluntary weeks and report to camp".into(),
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
            On::Class => "days of class".into(),
            On::Summer => "days of summer class".into(),
            On::Tutor => "tutoring sessions".into(),
            On::Hall => "study halls".into(),
            On::Units => "special teams periods".into(),
            On::Hurt => "games played hurt".into(),
            On::Report => "voluntary weeks and report days".into(),
        }
    }

    /// Who keeps the sheet.
    fn staff(self) -> &'static str {
        match self {
            On::Skill(a) if !learning::teachable(a) => "strength",
            On::Weight(_) => "strength",
            On::Class | On::Tutor | On::Hall | On::Summer => "academic staff",
            On::Units => "special teams",
            On::Hurt => "trainers",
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
            On::Class => Some("Class skipped"),
            _ => None,
        }
    }

    /// A test number in words.
    pub fn number_words(self, n: u16) -> String {
        match self.test() {
            Some("40" | "Shuttle") => format!("{}.{:02}", n / 100, n % 100),
            Some("Vertical") => format!("{} in", f64::from(n) / 2.0),
            Some("Class skipped") => format!("{n}%"),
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

/// Words for his schoolwork.
const SCHOOL: [(&str, On); 31] = [
    ("summer school", On::Summer),
    ("summer session", On::Summer),
    ("summer term", On::Summer),
    ("summer semester", On::Summer),
    ("class", On::Class),
    ("lecture", On::Class),
    ("tutor", On::Tutor),
    ("academic support", On::Tutor),
    ("academic center", On::Tutor),
    ("academic staff", On::Tutor),
    ("help with my class", On::Tutor),
    ("help with your class", On::Tutor),
    ("help with his class", On::Tutor),
    ("help with my school", On::Tutor),
    ("help with your school", On::Tutor),
    ("study hall", On::Hall),
    ("study for class", On::Hall),
    ("study for my class", On::Hall),
    ("study for your class", On::Hall),
    ("studying for class", On::Hall),
    ("studying for my class", On::Hall),
    ("studying for your class", On::Hall),
    ("my exam", On::Hall),
    ("your exam", On::Hall),
    ("for exams", On::Hall),
    ("midterm", On::Hall),
    ("for finals", On::Hall),
    ("my finals", On::Hall),
    ("schoolwork", On::Hall),
    ("homework", On::Hall),
    ("hit the books", On::Hall),
];

/// Words that say he is to go and do it, for an ask the ear had no name for.
const GO: [&str; 22] = [
    "go to",
    "going to",
    "get to",
    "be at",
    "be in",
    "stay in",
    "show up",
    "attend",
    "make it to",
    "make every",
    "stop skipping",
    "stop cutting",
    "stop missing",
    "quit skipping",
    "not skip",
    "not miss",
    "never miss",
    "see a",
    "see the",
    "see your",
    "get a",
    "with a tutor",
];

/// The same for summer school.
const TAKE: [&str; 6] = ["take ", "taking ", "enrol", "sign up", "stay ", "do summer school"];

/// Words for other men: looking after their schoolwork is not his own.
const OTHERS: [&str; 9] = ["guys", "teammates", "everyone", "the room", "freshmen", "young", "them", "lead", "others"];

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
    let said = plain(words);
    // Study hall and studying for an exam are no film.
    let studies = !schoolwork(words).is_empty();
    let find = |x: &str| said.find(&format!(" {x}"));
    let his = |a: Attr| !learning::teachable(a) || learning::drilled(a) && weight(p.position, a) > 0.0;
    let by_name = Attr::ALL.iter().filter(|&&a| his(a)).filter_map(|&a| {
        let name = a.label().to_lowercase();
        find(&name).map(|at| (at, std::cmp::Reverse(name.len()), On::Skill(a)))
    });
    let by_means = MEANS
        .iter()
        .chain(&SCHOOL)
        .filter(|(x, on)| !matches!(on, On::Skill(a) if !his(*a)) && !(studies && *x == "study"))
        .filter_map(|&(x, on)| find(x).map(|at| (at, std::cmp::Reverse(x.len()), on)));
    let first = by_name.chain(by_means).min_by_key(|x| (x.0, x.1)).map(|x| x.2);
    let school = schoolwork(words);
    let on = first.or(school.first().copied())?;
    // Reading the game is film work.
    Some(match on {
        // The classes the words name are summer school's.
        On::Class if school.contains(&On::Summer) && !school.contains(&On::Class) => On::Summer,
        On::Skill(a) if learning::drilled(a) && a.category() == crate::attributes::Category::Mental => On::Film,
        on => on,
    })
}

/// Your words, ready to be searched word by word.
fn plain(words: &str) -> String {
    format!(" {} ", words.to_lowercase().replace(['-', '_', ',', '.', '\''], " ")) // text: matched, not shown
}

/// The schoolwork the words name, each kind once, in the order they name it.
fn schoolwork(words: &str) -> Vec<On> {
    let said = plain(words);
    let mut at: Vec<(usize, On)> = Vec::new();
    for (x, on) in SCHOOL.into_iter().filter(|x| x.1 != On::Class) {
        at.extend(said.find(&format!(" {x}")).map(|k| (k, on)));
    }
    let tutor = at.iter().any(|x| x.1 == On::Tutor);
    let list: Vec<&str> = said.split_whitespace().collect();
    let mut from = 0;
    for (k, x) in list.iter().enumerate() {
        from += said[from..].find(x).unwrap_or(0);
        let class = x.starts_with("class") || x.starts_with("lecture");
        let course = x.starts_with("course") && (k == 0 || list[k - 1] != "of") || *x == "credits";
        if !class && !course {
            continue;
        }
        // "A tutor for my chem class", "help with my classes": the class is
        // what the help is for.
        let what_for = list[..k].iter().rev().take(3).any(|x| matches!(*x, "for" | "with"));
        // "Classes this summer", "stay this summer and take a class", but not
        // "lifting this summer and going to class".
        let summer = (k.saturating_sub(6)..list.len().min(k + 6)).any(|j| {
            let between = &list[j.min(k)..j.max(k)];
            list[j].starts_with("summer")
                && !list.get(j + 1).is_some_and(|x| x.starts_with("workout"))
                && (!between.iter().any(|x| matches!(*x, "and" | "then" | "before" | "after"))
                    || between.iter().any(|x| ["tak", "enrol", "sign"].iter().any(|v| x.starts_with(v))))
        });
        if summer && !(what_for && tutor) {
            at.push((from, On::Summer));
        } else if class && !summer && !what_for {
            at.push((from, On::Class));
        }
    }
    at.sort_by_key(|x| x.0);
    let mut out: Vec<On> = Vec::new();
    for (_, on) in at {
        if !out.contains(&on) {
            out.push(on);
        }
    }
    out
}

/// Everything an ask has this man work on by himself, the first thing it
/// names first: one line can be class and a tutor. A pro has no class to go
/// to, and a recruit gives you his word on summer school alone.
pub fn all(w: &World, i: usize, ask: &Request) -> Vec<On> {
    let p = &w.people[i];
    let held = |on: On| match p.stage {
        Stage::HighSchool if recruited(w, i) => on == On::Summer && summer_left(w, i),
        Stage::College | Stage::HighSchool => on != On::Summer || summer_left(w, i),
        _ => !on.school(),
    } && field::moot(w, i, on).is_none();
    let mut out: Vec<On> = on(&p.player, ask).into_iter().collect();
    if let Request::OwnWork(s) | Request::Other(s) = ask
        && !out.is_empty()
    {
        for x in schoolwork(s).into_iter().chain(field::named(s)).chain(named(&p.player, s)) {
            if !out.contains(&x) {
                out.push(x);
            }
        }
    }
    out.retain(|&on| held(on));
    out
}

/// A high schooler you can recruit: you coach a college, and nobody else has
/// his signature.
pub(crate) fn recruited(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    let Some(Team::College(j)) = Team::seat(w) else { return false };
    p.stage == Stage::HighSchool && p.cal.signed.is_none_or(|s| s.program == j)
}

/// Whether he'll still be at his school for the next summer school: a man in
/// his last season is gone by June. A recruit has the summer after he
/// graduates too, for the one core course the NCAA still takes.
fn summer_left(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    let (y, _) = summers::next(w, p, w.today);
    if p.stage == Stage::HighSchool {
        return p.class_of > y || p.class_of == y && recruited(w, i);
    }
    p.college.is_some_and(|c| !crate::world::college::last_season(p, w.programs[c].division, y - 1))
}

/// Whether the words name summer school and no other class.
pub fn summer_school(words: &str) -> bool {
    let on = schoolwork(words);
    on.contains(&On::Summer) && !on.contains(&On::Class)
}

/// He said yes to something there is nothing to hold him to: summer school
/// with none left for him here, special teams for a quarterback, playing on
/// a broken leg, reporting where camp is no choice. What to tell you, in
/// words.
pub fn moot(w: &World, i: usize, ask: &Request) -> Option<String> {
    let field = match ask {
        Request::OwnWork(s) | Request::Other(s) => field::named(s),
        _ => on(&w.people[i].player, ask).into_iter().collect(),
    };
    // A recruit has no team of yours to do it with.
    let field = if recruited(w, i) { Vec::new() } else { field };
    if let Some(why) = field.into_iter().find_map(|on| field::moot(w, i, on)) {
        return Some(why);
    }
    let (Request::OwnWork(s) | Request::Other(s)) = ask else { return None };
    let p = &w.people[i];
    let school = matches!(p.stage, Stage::College | Stage::HighSchool);
    let moot = school && schoolwork(s).contains(&On::Summer) && !summer_left(w, i);
    moot.then(|| match recruited(w, i) {
        true => format!("{} has no summer school left before college.", p.name),
        false => format!("{} is in his last year here: he'll be gone before summer school starts.", p.name),
    })
}

/// What an ask has him work on by himself; None for an ask that is no work
/// of his own.
pub fn on(p: &Player, ask: &Request) -> Option<On> {
    match ask {
        Request::Class => Some(On::Class),
        Request::SpecialTeams => Some(On::Units),
        Request::PlayHurt => Some(On::Hurt),
        Request::Report => Some(On::Report),
        Request::OwnWork(s) | Request::Other(s) if !field::named(s).is_empty() => field::named(s).first().copied(),
        Request::OwnWork(s) => Some(named(p, s).unwrap_or(On::Extra)),
        Request::Weight(lbs) if *lbs > 0.0 => Some(On::Weight(lbs.round() as u16)),
        Request::Other(s) => {
            // Lowered only to match words.
            let low = s.to_lowercase();
            let any = |v: &[&str]| v.iter().any(|x| low.contains(x));
            if let Some(&school) = schoolwork(s).first()
                && (any(&GO) || school == On::Summer && any(&TAKE))
            {
                return (!any(&OTHERS)).then_some(school);
            }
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
    (team.roster(w).contains(&i) || on == On::Summer && recruited(w, i)).then_some(())?;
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
    let p = &w.people[i];
    let school = p.stage == Stage::HighSchool;
    // The sessions still to come, at his school.
    let (y, k) = summers::next(w, p, today);
    let ends = if school { summers::sessions_for(p, y).max(k + 1) } else { grades::SESSIONS };
    let (starts, over) = (summers::session(w, p, y, k).0, summers::session(w, p, y, ends - 1).1);
    let how_long = match on {
        On::Summer => {
            let n = ends - k;
            let classes = if n == 1 { "1 class".into() } else { format!("{n} classes") };
            let dates = format!("from {} to {}", date_text(starts), date_text(over));
            if school {
                let first = if n == 1 { "" } else { "first " };
                format!("{classes}, {dates}: {first}{}", summers::plan(w, i, y))
            } else {
                format!("{classes} for {} hours, {dates}", 3 * n)
            }
        }
        On::Class => format!("every day of it, for {} weeks of class", DAYS / 7),
        On::Hall if owes_hall(w, i) => format!("every night he's due there, for {} weeks of class", DAYS / 7),
        On::Tutor | On::Hall => format!("{} times a week, for {} weeks of class", on.weekly(), DAYS / 7),
        _ if on.with_team() => field::how_long(w, i, on, field::until(w, i, on)),
        _ => format!("{SESSIONS} times a week until {}", date_text(today.add(DAYS))),
    };
    let until = match on {
        On::Summer => over,
        _ if on.with_team() => field::until(w, i, on),
        _ => today.add(DAYS),
    };
    let from = (on == On::Summer && school).then_some(starts);
    let (weeks, warned, ahead, end) = (Vec::new(), false, None, None);
    let x = Word { id, day: today, on, meant, again: today, until, then, weeks, school, from, warned, ahead, end };
    w.training.words.push(x);
    field::starts(w, w.training.words.len() - 1, i);
    Some(format!(
        "He gave you his word to {}, {how_long}. {read} {}",
        on.what("his"),
        if team.roster(w).contains(&i) {
            "Your staff keeps count on his Development tab."
        } else {
            "His counselor tells your staff how he goes."
        }
    ))
}

/// You set him up with a tutor: he goes or he doesn't, as with anything he
/// told you he'd do. None for a man who isn't yours, or isn't in school.
pub fn tutored(w: &mut World, id: u32) -> Option<String> {
    let i = w.person_at(id)?;
    let ask = Request::OwnWork("see a tutor".into());
    let on = all(w, i, &ask).into_iter().next()?;
    let how = crate::world::folk::persona::asks::effort(w, crate::world::folk::persona::Them::Player(id), &ask);
    let said = give(w, id, on, how)?;
    Some(format!("{} gets a tutor. {said}", w.people[i].name))
}

/// His test number today, by the strength staff's own stopwatch and plates:
/// the same day's noise each time, so what moves is him.
pub fn number(w: &World, i: usize, on: On) -> Option<u16> {
    if on == On::Class {
        // The days of class he has skipped this term, once there are two
        // weeks of them.
        let g = classes::now(w, &w.people[i]).filter(|g| g.days >= 10)?;
        return Some(percent(g.missed.into(), g.days.into()));
    }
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
        On::Film | On::Class | On::Tutor | On::Hall | On::Summer | On::Units | On::Hurt | On::Report => true,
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
    1.0 / (1.0 + (-x).same_exp())
}

/// How far he lives up to this word in the week from `d`, 0 to 1: the odds
/// he does one session. How a word takes with him is the same every week
/// until he says it again.
fn lives_up(w: &World, p: &Person, x: &Word, d: Date) -> f64 {
    // Summer school is weeks or months off when he says it: it is new to him
    // on its first day.
    let said_on = x.summer_from().map_or(x.again, |from| from.max(x.again));
    let since = f64::from(said_on.days_to(d).max(0)) / 7.0;
    let others = w.training.words.iter().filter(|y| y.id == x.id && y.end.is_none()).count().saturating_sub(1);
    let said = w.options.seed as u64 ^ (x.again.0 as u64) << 20 ^ 0x5A1D;
    let luck = TAKES * key_normal(said, x.id as u64);
    odds(&p.player, f64::from(p.mood), f64::from(x.meant), !stakes(w, x.id).is_empty(), since, others, luck)
}

/// The sessions of `owed` he does in a week, good weeks and bad ones, at
/// these odds for one.
fn sessions(odds: f64, key: u64, id: u32, owed: u8) -> u8 {
    let x = (odds / (1.0 - odds)).same_ln() + WEEK * key_normal(key, id as u64);
    let odds = 1.0 / (1.0 + (-x).same_exp());
    (0..owed).filter(|&s| key_uniform(key ^ (u64::from(s) + 1) << 44, id as u64) < odds).count() as u8
}

/// What his word to you does to how often he skips class, and study hall, in
/// the week from `d`, on a log scale (`classes::heed`).
pub(crate) fn schoolward(w: &World, p: &Person, d: Date) -> (f64, f64) {
    let on = |on: On| {
        let x = w.training.words.iter().find(|x| x.id == p.player.id && x.on == on && x.end.is_none());
        x.map_or(0.0, |x| -TO_CLASS * lives_up(w, p, x, d))
    };
    let summer = if summers::session_on(w, p, d).is_some() { on(On::Summer) } else { 0.0 };
    (on(On::Class).min(summer), on(On::Hall))
}

/// The men with a word open on the session of a college's summer school that
/// Monday `d` is in, by index.
pub(crate) fn summer_men(w: &World, d: Date) -> Vec<usize> {
    on_summer(w, d, false)
}

/// The same for the high schoolers.
pub(crate) fn summer_boys(w: &World, d: Date) -> Vec<usize> {
    on_summer(w, d, true)
}

fn on_summer(w: &World, d: Date, school: bool) -> Vec<usize> {
    let ahead = |x: &&Word| {
        x.on == On::Summer && x.school == school && x.end.is_none() && x.until.year() == d.year() && x.until >= d
    };
    let mine = w.training.words.iter().filter(ahead);
    mine.filter(|x| x.summer_from().is_some_and(|from| from <= d)).filter_map(|x| w.person_at(x.id)).collect()
}

/// The high schoolers who gave you their word on this summer's school.
pub(crate) fn summer_ids(w: &World) -> impl Iterator<Item = u32> {
    let y = w.today.year();
    w.training.words.iter().filter(move |x| x.on == On::Summer && x.school && x.until.year() == y).map(|x| x.id)
}

/// Whether he signs up for the session that starts on `d`: your academic
/// staff comes for him twice, and he goes along each time as far as he keeps
/// this word. A man his university suspended can't.
pub(crate) fn signs_up(w: &World, i: usize, d: Date) -> bool {
    let p = &w.people[i];
    let word = w.training.words.iter().find(|x| x.id == p.player.id && x.on == On::Summer && x.end.is_none());
    let Some(x) = word.filter(|_| !classes::summer::barred(p)) else { return false };
    let goes = lives_up(w, p, x, d);
    let key = w.options.seed as u64 ^ (d.0 as u64) << 20 ^ 0x51_6E5;
    key_uniform(key, u64::from(x.id)) >= (1.0 - goes) * (1.0 - goes)
}

/// He has to be at study hall this term.
fn owes_hall(w: &World, i: usize) -> bool {
    classes::of(&w.people[i]).is_some_and(|g| g.owes && g.monday.days_to(w.today) < 7)
}

/// A week of school behind Monday `d`.
enum School {
    /// Between terms.
    Out,
    /// Rolled before he gave his word.
    Before,
    /// On his attendance record: the days he was there, and the days.
    There(u8, u8),
    /// Sessions of his own: a tutor, a study hall he doesn't owe.
    Own,
}

fn school_week(w: &World, i: usize, x: &Word, d: Date) -> School {
    let p = &w.people[i];
    let from = d.add(-7);
    let class = |d: Date| match p.stage {
        Stage::HighSchool => crate::calendar::anchors::hs_class_on(classes::school::code(w, p.hs), d),
        _ => grades::term_on(d).is_some(),
    };
    let days = (0..5).filter(|&k| class(from.add(k))).count() as u8;
    if days == 0 {
        return School::Out;
    }
    let g = classes::of(p).filter(|g| g.monday == from);
    match x.on {
        On::Class | On::Hall if g.is_some_and(|g| x.on == On::Class || g.owes) => {
            let skipped = g.map_or(0, |g| if x.on == On::Class { g.class[0] } else { g.hall[0] });
            if from <= x.day { School::Before } else { School::There(days - skipped.count_ones() as u8, days) }
        }
        // No record of the week (he came from another level).
        On::Class => School::Before,
        _ => School::Own,
    }
}

/// What the sessions of his own he did last week do for his grades: this
/// term's at college, his transcript in high school. More
/// for a man who is behind and at a school with a good academic staff. A
/// man held out of practice for his grades already has his tutoring
/// (`grades_rule`).
fn pays(w: &mut World, i: usize, on: On, done: u8, d: Date) {
    let p = &w.people[i];
    if done == 0 || folk::grades_rule::held(w, p.player.id) {
        return;
    }
    let each = match on {
        On::Tutor => TUTOR / (TERM * f64::from(TUTOR_WEEK)),
        On::Hall => OWN_HALL * classes::HALL,
        _ => return,
    };
    let need = clamp(1.0 + NEEDS_IT * (3.0 - p.bg.gpa), 0.5, 1.5);
    let college = p.college.filter(|_| p.stage == Stage::College);
    let school = college.map_or(1.0, |c| 0.5 + grades::support_at(w, c, p));
    let lift = each * f64::from(done) * need * school;
    let term = grades::term_on(d.add(-7)).or_else(|| grades::term_on(d.add(-3)));
    let p = &mut w.people[i];
    match (college, term, p.cal.going.as_mut()) {
        (Some(_), Some((season, kind)), Some(g)) if i32::from(g.season) == season && g.kind == kind => {
            g.help += lift as f32;
        }
        (None, ..) => p.bg.gpa = clamp(p.bg.gpa + lift, 0.0, 4.0),
        _ => {}
    }
}

/// Each Monday, before the week's growth: the sheet for the week behind,
/// and the words that are due.
pub(crate) fn monday(w: &mut World, d: Date) {
    if w.training.words.is_empty() {
        return;
    }
    let Some(team) = Team::seat(w) else { return };
    let ids: Vec<u32> = team.roster(w).iter().map(|&i| w.people[i].player.id).collect();
    // A recruit's word stays while you can still have him.
    let boys: Vec<u32> = w.training.words.iter().filter(|x| x.on == On::Summer && x.school).map(|x| x.id).collect();
    let boys: Vec<u32> = boys.into_iter().filter(|&id| w.person_at(id).is_some_and(|i| recruited(w, i))).collect();
    w.training.words.retain(|x| match x.end {
        Some((_, on, _)) => on.days_to(d) <= REMEMBERED,
        None => ids.contains(&x.id) || boys.contains(&x.id),
    });
    for k in 0..w.training.words.len() {
        let x = &w.training.words[k];
        if x.end.is_some() || x.weeks.last().is_some_and(|y| y.monday >= d) {
            continue;
        }
        let Some(i) = w.person_at(x.id) else { continue };
        if x.on == On::Summer {
            summer_week(w, k, i, d);
            continue;
        }
        if x.on.with_team() {
            field::monday(w, k, i, d);
            continue;
        }
        // The week he said it: what was left of it.
        let owed = match x.day.days_to(d) {
            ..=1 => 0,
            2 => 1,
            3 | 4 => 2,
            _ => SESSIONS,
        }
        .min(x.on.weekly());
        if owed == 0 {
            continue;
        }
        let (id, on) = (x.id, x.on);
        let mut there = None;
        if on.school() {
            match school_week(w, i, x, d) {
                School::Before => continue,
                // A week without class doesn't count, and runs his word on.
                School::Out => {
                    let x = &mut w.training.words[k];
                    if x.day.days_to(x.until) < LONGEST {
                        x.until = x.until.add(7);
                    }
                    if d >= x.until {
                        close(w, k, i, d);
                    }
                    continue;
                }
                School::There(done, due) => there = Some((done, due)),
                School::Own => {}
            }
        }
        let free = hurt(w, id, i, d).is_none_or(|kind| able(on, kind));
        let key = w.options.seed as u64 ^ (d.0 as u64) << 20 ^ 0x3EED ^ (k as u64) << 52;
        let (mut done, due) = there.unwrap_or((0, if free { owed } else { 0 }));
        if free && there.is_none() {
            done = sessions(lives_up(w, &w.people[i], x, d), key, id, owed);
            pays(w, i, on, done, d);
        }
        let x = &mut w.training.words[k];
        x.weeks.push(Week { monday: d, done, due });
        if due == 0 && x.day.days_to(x.until) < LONGEST {
            x.until = x.until.add(7);
        }
        let over = d >= x.until;
        let slips = x.slips();
        if over {
            close(w, k, i, d);
        } else if slips {
            slide(w, k, i, d);
        }
    }
}

/// His sheet for the week of summer school behind Monday `d`: his days in
/// class on his attendance record, or none for a session he never signed up
/// for, which your academic staff tells you the first week. A man his
/// university suspended owes nothing.
fn summer_week(w: &mut World, k: usize, i: usize, d: Date) {
    let from = d.add(-7);
    let p = &w.people[i];
    let (Some(s), x) = (summers::session_on(w, p, from), &w.training.words[k]) else { return };
    if from <= x.day || from.year() != x.until.year() || from > x.until || nothing_left(w, x, i) {
        return;
    }
    let g = p.cal.going.filter(|g| g.monday == from && g.kind == grades::TermKind::Summer);
    let signed = g.filter(|g| g.sessions & (1 << s) != 0);
    let due = if classes::summer::barred(p) { 0 } else { 5 };
    let done = signed.map_or(0, |g| 5 - g.class[0].count_ones() as u8);
    let [first, next] = [s, s + 1].map(|s| summers::session(w, p, from.year(), s).0);
    let x = &mut w.training.words[k];
    x.weeks.push(Week { monday: d, done, due });
    if signed.is_none() && due > 0 && from == first {
        x.warned = true;
        let id = x.id;
        let next = (next <= x.until).then_some(next);
        let who = folk::player_link(w, i);
        let later = match next {
            Some(on) => format!("The next session starts on {}: he can still sign up for it.", date_text(on)),
            None => "It was the summer's last session.".into(),
        };
        tell(
            w,
            d,
            id,
            On::Summer,
            format!("{who} gave you his word to go to summer school and didn't sign up. {later}"),
        );
    } else if x.slips() {
        slide(w, k, i, d);
    }
}

/// Fall camp, with summer school's grades in: every man's word on the summer
/// behind you ends.
pub(crate) fn summer_home(w: &mut World) {
    let d = w.today;
    for k in 0..w.training.words.len() {
        let x = &w.training.words[k];
        if x.on != On::Summer || x.school || x.end.is_some() || x.until >= d {
            continue;
        }
        if let Some(i) = w.person_at(x.id) {
            close(w, k, i, d);
        }
    }
}

/// A senior who graduated with every core course he needs, or is at college
/// already: nothing of his word is left to keep.
fn nothing_left(w: &World, x: &Word, i: usize) -> bool {
    let p = &w.people[i];
    let y = x.until.year();
    let senior = p.stage != Stage::HighSchool || p.class_of <= y;
    x.school && senior && summers::held(w, p).is_none() && summers::courses(w, x.id, y).is_empty()
}

/// Monday, with the marks of high school summer school in: the words on a
/// summer that is over end, and those of the seniors who needed no course.
pub(crate) fn school_summer_home(w: &mut World) {
    let d = w.today;
    for k in 0..w.training.words.len() {
        let x = &w.training.words[k];
        let begun = x.summer_from().is_some_and(|from| from < d);
        if x.on != On::Summer || !x.school || x.end.is_some() || !begun {
            continue;
        }
        let Some(i) = w.person_at(x.id) else { continue };
        if x.until < d || nothing_left(w, x, i) {
            close(w, k, i, d);
        }
    }
}

/// Your staff's note to you about his word.
fn tell(w: &mut World, d: Date, id: u32, on: On, text: String) {
    w.training.note(d, id, on.staff(), text.clone());
    folk::note(w, "talk", "His word to you".into(), text.clone(), None);
    folk::post_mine_about(w, d, Loudness::Small, false, "people: promise", &text, None, Some(id));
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
    tell(w, d, id, on, text);
}

/// His time is up: kept, half kept or broken. A weight is read on the
/// scale, everything else on the sheet.
fn close(w: &mut World, k: usize, i: usize, d: Date) {
    let who = folk::player_link(w, i);
    let x = &w.training.words[k];
    let (id, on, then) = (x.id, x.on, x.then);
    let now = x.now(w, i);
    let (done, due) = x.total();
    let end = match (on, then, now) {
        _ if due < if matches!(on, On::Hurt | On::Report) { 1 } else { LEAST } => End::Closed,
        (On::Weight(to), Some(a), Some(b)) => {
            let (to, a, b) = (f64::from(to), f64::from(a), f64::from(b));
            match if (to - b).abs() <= 3.0 { 1.0 } else { clamp((b - a) / (to - a), 0.0, 1.0) } {
                s if s >= KEPT => End::Kept,
                s if s >= PARTLY => End::Partly,
                _ => End::Broken,
            }
        }
        (On::Report, ..) => field::held_out(w, i, x.grade(done, due)),
        _ => x.grade(done, due),
    };
    let why = x.closed_why();
    let yours = stakes(w, id);
    w.training.words[k].end = Some((end, d, now));
    let sheet = format!("{done} of {due} {}", on.sessions());
    let mut text = match end {
        End::Kept => format!("{who} kept his word to {}: {sheet}.", on.what("his")),
        End::Partly => format!("{who} only half kept his word to {}: {sheet}.", on.what("his")),
        End::Broken => format!("{who} didn't keep his word to {}: {sheet}.", on.what("his")),
        End::Closed => format!("Nothing to hold {who} to on his word to {}: {why}.", on.what("his")),
    };
    if let (Some(test), Some(a), Some(b)) = (on.test(), then, now) {
        text.push_str(&format!(" {test}: {} then, {} now.", on.number_words(a), on.number_words(b)));
    }
    let term = w.people[i].cal.term.filter(|t| t.kind == grades::TermKind::Summer);
    if on == On::Summer && w.training.words[k].school {
        text.push_str(&summers::told(w, id, d.year()));
    } else if let Some(t) = term.filter(|t| on == On::Summer && i32::from(t.season) == d.year() - 1) {
        text.push_str(&format!(
            " He passed {} of {} hours (a {:.2} summer) and has {} toward his degree.",
            t.passed, t.took, t.gpa, t.total
        ));
    }
    if !yours.is_empty() {
        let what = yours.join(" and ");
        text.push_str(&match end {
            End::Kept => format!(" What you put up for it ({what}) is yours to do now."),
            End::Closed => String::new(),
            _ => format!(" What you put up for it ({what}) no longer holds you."),
        });
    }
    tell(w, d, id, on, text);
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
            _ => [None, None],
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
        if !super::defers(p.train.position(), a) {
            let took = focus_take(p.takes_teaching()) * SESSION_MINUTES * f64::from(week.done) / 60.0;
            let (mut attrs, mut ceilings) = (p.attributes, p.ceilings);
            super::alone(p, (&mut attrs, &mut ceilings), a, passed[family_of(a) as usize] * took);
            (p.attributes, p.ceilings) = (attrs, ceilings);
        }
        let Some(mut history) = p.learning.filter(|_| learning::drilled(a)) else { continue };
        // The same drill as any other: it goes stale on it too.
        let did = f64::from(week.done) / f64::from(SESSIONS);
        let pays = learning::fresh_pay(g.level) * history.also(a, did);
        p.learning = Some(history);
        let year = learning::FOCUS_YEAR * g.learning(p.train.age_now()) * pays;
        let part = passed[super::instruction::lesson_family(p) as usize] * did;
        let lands = Carried::read(&p.attributes, p.position, f64::from(p.train.age_now()), &super::jobs::Uses::read(p))
            .lands(a);
        p.attributes.set(a, learning::everyday(p.attributes.get(a), year * part * lands, 0.0));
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
    let mine = t.words.iter().filter(|x| x.id == id && !x.on.school() && !x.on.with_team());
    mine.filter_map(|x| x.week_of(d).map(|y| (kind(x.on), y.done))).collect()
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
        (Some(End::Closed), _) => format!("nothing to hold him to: {}", x.closed_why()),
        (None, Pace::New) => match x.summer_from() {
            Some(from) => format!("his first day is {}", date_text(from)),
            None => "it has just started".into(),
        },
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
                (Some(End::Closed), _) if x.on.school() || x.on.with_team() => format!("but {}", x.closed_why()),
                (Some(End::Closed), _) => "but you were hurt too long to do it".into(),
                (None, Pace::New) => match x.summer_from() {
                    Some(from) => format!("and your first day is {}", date_text(from)),
                    None => "and you've just started".into(),
                },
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

/// How his latest word on each kind of schoolwork stands, for his School tab:
/// what it was, how it stands, and whether that is good (None for neither).
pub fn at_school(w: &World, id: u32) -> Vec<(String, Option<bool>)> {
    let last = |on: On| w.training.words.iter().rev().find(|x| x.id == id && x.on == on);
    let mine = [On::Class, On::Tutor, On::Hall, On::Summer].into_iter().filter_map(last);
    mine.map(|x| {
        let ok = match (x.end.map(|e| e.0), x.pace()) {
            (Some(End::Kept), _) | (None, Pace::Keeping) => Some(true),
            (Some(End::Closed), _) | (None, Pace::New) => None,
            _ => Some(false),
        };
        (format!("On {} he said he'd {}: {}", date_text(x.day), x.on.what("his"), stands(x)), ok)
    })
    .collect()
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

pub(crate) mod field;
#[cfg(test)]
mod field_tests;
#[cfg(test)]
mod tests;
