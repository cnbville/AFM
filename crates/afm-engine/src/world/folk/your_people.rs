//! Your people (coach life lane CL2, `docs/design/coach-life.md`; Cain,
//! 2026-12-05: "agree on all"): the people of your own life, stored on your
//! seat (`Career::people`) and drawn once, from your profile, on your
//! career's first day (a career from before this lane draws them when it
//! loads).
//!
//! - **Your partner**, a full person: the name you gave, he or she, born
//!   from your age and the real age gap, heritage, where she grew up, how
//!   and when you met and married, her work, her makeup on the people
//!   engine's scale (`persona::makeup::Makeup`), what she wants of her own
//!   (time with you, staying put, her career) and what she remembers of you.
//! - **A former partner**, when your profile says divorced or widowed, or
//!   single with children: so your children have their other parent.
//! - **Your children**: the ones you gave, in order, with a birth date, son
//!   or daughter, their other parent and where they live.
//! - **Your parents** by how you grew up, and your partner's: born from the
//!   real ages at birth, alive or not by the real curve, where they live and
//!   how close you are.
//! - **An old teammate** (the world's own record of him when it keeps one)
//!   and **a friend from home**.
//!
//! One store: everything that reads your partner, your children or your
//! status reads it (`partner`, `children`, `status`, `lives_with`), never
//! the profile, which stays the setup page's record of day one. Meeting
//! someone (CL3), life events (CL4), home reaching work (CL5) and the family
//! in the program (CL6) build on it; nothing here reads or moves your
//! coach's ratings. Each draw has its own stream from the career's seed, so
//! drawing takes nothing from the world's randomness and a career replays
//! exactly. Sizes come from the real numbers named on each; where none
//! exists they are Claude's, proposed, not confirmed.

use crate::calendar::{Date, Weekday};
use crate::rng::Rng;
use crate::world::World;
use crate::world::coach::Group;
use crate::world::ethnicity::Ethnicity;
use crate::world::folk::persona::makeup::Makeup;
use crate::world::front_office::market::{Placement, state_name};
use crate::world::seat::Career;

/// The most things your partner remembers of you (the newest).
pub const MEMORY_KEEP: usize = 40;

// ---------------------------------------------------------------------------
// The store.

/// A town and its state (an index into `World::states`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Place {
    pub town: String,
    pub state: usize,
}

impl Place {
    /// "Ames, Iowa", or the state alone when there is no town.
    pub fn words(&self, w: &World) -> String {
        let st = w.states.get(self.state).map_or("", |s| state_name(&s.code));
        match (self.town.is_empty(), st.is_empty()) {
            (false, false) => format!("{}, {st}", self.town),
            (false, true) => self.town.clone(),
            _ => st.to_string(),
        }
    }
}

/// How you met (the ways couples meet, Rosenfeld, Thomas and Hausen 2019,
/// "How Couples Meet and Stay Together").
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Met {
    /// In high school.
    School,
    /// In college.
    College,
    /// Through friends.
    Friends,
    /// Through work: hers or yours.
    Work,
    /// At church.
    Church,
    /// Out: a bar, a restaurant, a wedding, a game.
    Out,
    /// Online.
    Online,
    /// Through family.
    Family,
    /// As neighbors.
    Neighbors,
}

impl Met {
    pub fn words(self) -> &'static str {
        match self {
            Met::School => "in high school",
            Met::College => "in college",
            Met::Friends => "through friends",
            Met::Work => "through work",
            Met::Church => "at church",
            Met::Out => "on a night out",
            Met::Online => "online",
            Met::Family => "through family",
            Met::Neighbors => "as neighbors",
        }
    }
}

/// Someone's work: a real job, with whether it travels with a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Work {
    Nurse,
    Teacher,
    Admin,
    Accountant,
    Manager,
    Sales,
    Marketing,
    HumanResources,
    RealEstate,
    Lawyer,
    Physician,
    Pharmacist,
    Therapist,
    DentalHygienist,
    SocialWorker,
    Counselor,
    Hairstylist,
    SmallBusiness,
    Engineer,
    Software,
    Finance,
    Insurance,
    Police,
    Firefighter,
    Contractor,
    Trucking,
    Military,
    Farmer,
    Pastor,
    Plant,
}

impl Work {
    /// What she does, as the end of a sentence: "is a nurse", "runs a
    /// small business".
    pub fn words(self) -> &'static str {
        match self {
            Work::Nurse => "is a nurse",
            Work::Teacher => "is a teacher",
            Work::Admin => "is an office manager",
            Work::Accountant => "is an accountant",
            Work::Manager => "is a manager",
            Work::Sales => "works in sales",
            Work::Marketing => "works in marketing",
            Work::HumanResources => "works in human resources",
            Work::RealEstate => "sells real estate",
            Work::Lawyer => "is a lawyer",
            Work::Physician => "is a doctor",
            Work::Pharmacist => "is a pharmacist",
            Work::Therapist => "is a physical therapist",
            Work::DentalHygienist => "is a dental hygienist",
            Work::SocialWorker => "is a social worker",
            Work::Counselor => "is a school counselor",
            Work::Hairstylist => "cuts hair",
            Work::SmallBusiness => "runs a small business",
            Work::Engineer => "is an engineer",
            Work::Software => "writes software",
            Work::Finance => "works in finance",
            Work::Insurance => "sells insurance",
            Work::Police => "is a police officer",
            Work::Firefighter => "is a firefighter",
            Work::Contractor => "is a contractor",
            Work::Trucking => "drives a truck",
            Work::Military => "serves in the military",
            Work::Farmer => "farms",
            Work::Pastor => "is a pastor",
            Work::Plant => "works at the plant",
        }
    }

    /// The work can be found again after a move: nursing and teaching go
    /// anywhere; a law license, a practice, a book of clients, a business
    /// or a department's seniority doesn't move.
    pub fn travels(self) -> bool {
        matches!(
            self,
            Work::Nurse
                | Work::Teacher
                | Work::Admin
                | Work::Accountant
                | Work::Sales
                | Work::Marketing
                | Work::HumanResources
                | Work::Pharmacist
                | Work::Therapist
                | Work::DentalHygienist
                | Work::SocialWorker
                | Work::Counselor
                | Work::Hairstylist
                | Work::Software
                | Work::Trucking
        )
    }

    /// How much of a career it is, 0-1: a doctor's or a lawyer's years of
    /// training against a job that pays the bills (Claude's, proposed, not
    /// confirmed).
    fn standing(self) -> f64 {
        match self {
            Work::Physician => 0.9,
            Work::Lawyer => 0.85,
            Work::Pharmacist | Work::Manager | Work::Pastor => 0.7,
            Work::Engineer | Work::Software | Work::SmallBusiness => 0.65,
            Work::Finance | Work::Military | Work::Farmer => 0.6,
            Work::Nurse | Work::Accountant | Work::Therapist | Work::Police | Work::Firefighter => 0.55,
            Work::Teacher | Work::Marketing | Work::RealEstate | Work::SocialWorker | Work::Counselor => 0.5,
            Work::Contractor => 0.5,
            Work::Sales | Work::HumanResources | Work::DentalHygienist | Work::Insurance => 0.45,
            Work::Hairstylist | Work::Trucking | Work::Plant => 0.35,
            Work::Admin => 0.3,
        }
    }
}

/// What your partner wants of her own (design item 2), each 0-1: how much
/// she needs time with you, staying where you are, and her own career.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Wants {
    pub time: f32,
    pub stay: f32,
    pub career: f32,
}

/// A friend of your partner's (her best friend from home; the friends she
/// makes where you live come with the spouses' circle, lane CL6).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pal {
    pub first: String,
    pub last: String,
    pub place: Place,
    /// Friends since this year.
    pub since: i32,
}

/// What your partner saw you do (design item 2: she reads you from what
/// you do, not from a number).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Saw {
    /// You moved the family for a job, to this state.
    Moved(usize),
    /// You were in the hospital or out on your doctor's orders.
    Hospital,
    /// Your doctor's warning: you did as he said.
    Rested,
    /// Your doctor's warning: you kept coaching.
    PushedOn,
    /// Your doctor's warning: you stepped down.
    SteppedDown,
    /// A family night in game week: you came.
    CameHome,
    /// A family night in game week: you stayed at the office.
    StayedLate,
    /// Weeks with hardly a night at home.
    Away,
    /// Your first date (lane CL3).
    Date,
    /// You cancelled a date to stay at the office.
    Cancelled,
    /// The calendar took a date: a trip, the team, your health.
    Called,
    /// You opened up about where you come from.
    OpenedUp,
    /// You told her it's just the two of you.
    Exclusive,
    /// She asked where it's going and you weren't ready.
    NotReady,
    /// You asked her to marry you (lane CL4).
    Proposed,
    /// Your wedding.
    Wedding,
    /// Your child was born.
    Born,
    /// Out together for your anniversary.
    Anniversary,
    /// The job took your anniversary.
    MissedAnniversary,
    /// You were there for her parent's funeral.
    Funeral,
    /// The job kept you from her parent's funeral.
    MissedFuneral,
    /// You went to counseling with her.
    Counseling,
    /// You promised to be home more, and you were.
    KeptPromise,
    /// You promised to be home more, and you weren't.
    BrokePromise,
    /// You told her it's the job.
    Blamed,
    /// The players who couldn't get home ate at your house for
    /// Thanksgiving, and she was glad to have them (lane CL6).
    HostedTeam,
    /// The same, when she was worn out or things were hard at home.
    HostedTired,
}

impl Saw {
    /// How it sits with her, -1 to 1 (an engine number, never shown;
    /// Claude's, proposed, not confirmed).
    pub fn weight(self) -> f32 {
        match self {
            Saw::Moved(_) => -0.3,
            Saw::Hospital => -0.2,
            Saw::Rested => 0.3,
            Saw::PushedOn => -0.5,
            Saw::SteppedDown => 0.4,
            Saw::CameHome => 0.35,
            Saw::StayedLate => -0.3,
            Saw::Away => -0.25,
            Saw::Date => 0.3,
            Saw::Cancelled => -0.35,
            Saw::Called => -0.15,
            Saw::OpenedUp => 0.25,
            Saw::Exclusive => 0.5,
            Saw::NotReady => -0.4,
            Saw::Proposed => 0.5,
            Saw::Wedding => 0.5,
            Saw::Born => 0.5,
            Saw::Anniversary => 0.35,
            Saw::MissedAnniversary => -0.35,
            Saw::Funeral => 0.4,
            Saw::MissedFuneral => -0.6,
            Saw::Counseling => 0.3,
            Saw::KeptPromise => 0.4,
            Saw::BrokePromise => -0.5,
            Saw::Blamed => -0.4,
            Saw::HostedTeam => 0.2,
            Saw::HostedTired => -0.15,
        }
    }

    pub fn words(self, w: &World) -> String {
        match self {
            Saw::Moved(s) => {
                format!("You moved the family to {}.", w.states.get(s).map_or("a new state", |x| state_name(&x.code)))
            }
            Saw::Hospital => "You ended up in the hospital.".into(),
            Saw::Rested => "You listened to your doctor and came home.".into(),
            Saw::PushedOn => "Your doctor told you to slow down, and you kept coaching.".into(),
            Saw::SteppedDown => "You stepped away from the job for your health.".into(),
            Saw::CameHome => "You came home for a family night in game week.".into(),
            Saw::StayedLate => "You stayed at the office on a family night.".into(),
            Saw::Away => "Weeks went by with hardly a night at home.".into(),
            Saw::Date => "Your first date.".into(),
            Saw::Cancelled => "You cancelled a date to stay at the office.".into(),
            Saw::Called => "You had to cancel a date for the job.".into(),
            Saw::OpenedUp => "You opened up about where you come from.".into(),
            Saw::Exclusive => "You said it's just the two of you.".into(),
            Saw::NotReady => "Asked where it was going, you weren't ready to say.".into(),
            Saw::Proposed => "You proposed.".into(),
            Saw::Wedding => "Your wedding day.".into(),
            Saw::Born => "The day your child was born.".into(),
            Saw::Anniversary => "You took the night for your anniversary.".into(),
            Saw::MissedAnniversary => "The job took your anniversary.".into(),
            Saw::Funeral => "You were there when a parent was buried.".into(),
            Saw::MissedFuneral => "The job kept you from a parent's funeral.".into(),
            Saw::Counseling => "You went to counseling together.".into(),
            Saw::KeptPromise => "You promised to be home more, and you were.".into(),
            Saw::BrokePromise => "You promised to be home more, and you weren't.".into(),
            Saw::Blamed => "When it was hard at home, you said it's the job.".into(),
            Saw::HostedTeam => "Your players at the house for Thanksgiving.".into(),
            Saw::HostedTired => "A house full of your players on Thanksgiving, when she needed a quiet day.".into(),
        }
    }
}

/// One thing your partner remembers.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Memory {
    pub date: Date,
    pub saw: Saw,
}

/// Your partner.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Partner {
    pub first: String,
    pub last: String,
    /// The surname she was born with: her parents' name.
    pub born_last: String,
    /// She (true) or he (false).
    pub she: bool,
    pub born: Date,
    pub heritage: Ethnicity,
    /// Where she grew up.
    pub from: Place,
    /// The day you met, and how.
    pub met: Date,
    pub how: Met,
    pub engaged: Option<Date>,
    /// Your wedding day: the anniversary.
    pub married: Option<Date>,
    /// Her work; none at home.
    pub work: Option<Work>,
    /// Her makeup on the people engine's scale, every trait 1-20 (10 is
    /// ordinary): engine numbers, never shown.
    pub makeup: Makeup,
    pub wants: Wants,
    pub friends: Vec<Pal>,
    /// What she remembers of you, oldest first (the newest `MEMORY_KEEP`).
    pub memory: Vec<Memory>,
    /// How well you two fit, 0-1, hidden (lane CL3's, kept at the
    /// engagement; none for a spouse from the setup page:
    /// `life_events::fit`).
    #[serde(default)]
    pub fit: Option<f32>,
    /// Living with you since (lane CL4): before the wedding when you moved
    /// in together, else the wedding day. A spouse from the setup page
    /// lives with you.
    #[serde(default)]
    pub lives_in: Option<Date>,
}

impl Partner {
    /// The name you use: her first name.
    pub fn name(&self) -> &str {
        &self.first
    }

    pub fn full(&self) -> String {
        format!("{} {}", self.first, self.last)
    }

    pub fn age_on(&self, d: Date) -> u32 {
        crate::calendar::born::age_on(self.born, d)
    }
}

/// How a relationship before this one ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ended {
    Divorced,
    /// Your spouse died.
    Died,
    /// Never married, and apart.
    Parted,
}

/// A partner from before: an ex-spouse, a late spouse, or your children's
/// other parent.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Former {
    pub first: String,
    pub last: String,
    pub she: bool,
    pub born: Date,
    pub heritage: Ethnicity,
    /// The wedding day; none if you never married.
    pub married: Option<Date>,
    /// The day it ended.
    pub ended: Date,
    pub how: Ended,
}

/// A child's other parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Other {
    /// Your partner.
    Partner,
    /// A partner from before, by place in `People::formers`.
    Former(u8),
}

/// Where a child lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Lives {
    /// With you.
    Home,
    /// Half the time with you (shared custody).
    Shared,
    /// With the other parent; with you on visits.
    Away,
}

/// One of your children.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Child {
    pub first: String,
    pub last: String,
    /// A daughter (true) or a son (false).
    pub she: bool,
    pub born: Date,
    pub other: Other,
    pub lives: Lives,
}

impl Child {
    /// His age in a calendar year, as the setup page counts it (only the
    /// year of birth was asked).
    pub fn age_in(&self, year: i32) -> i32 {
        year - self.born.year()
    }

    /// Home with you (all or half the time) while 18 or under.
    pub fn at_home(&self, year: i32) -> bool {
        self.age_in(year) <= 18 && self.lives != Lives::Away
    }
}

/// Who an elder of yours is to you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kin {
    Mother,
    Father,
    Grandmother,
    Grandfather,
    FosterMother,
    FosterFather,
}

impl Kin {
    pub fn she(self) -> bool {
        matches!(self, Kin::Mother | Kin::Grandmother | Kin::FosterMother)
    }

    pub fn words(self) -> &'static str {
        match self {
            Kin::Mother => "mother",
            Kin::Father => "father",
            Kin::Grandmother => "grandmother",
            Kin::Grandfather => "grandfather",
            Kin::FosterMother => "foster mother",
            Kin::FosterFather => "foster father",
        }
    }
}

/// A parent of yours (or the grandparents or foster parents who raised
/// you), or one of your partner's parents.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Elder {
    pub kin: Kin,
    /// Yours (else your partner's).
    pub yours: bool,
    pub first: String,
    pub last: String,
    pub born: Date,
    pub died: Option<Date>,
    /// Where they live (or lived).
    pub place: Place,
    /// How close you are, 0-1.
    pub close: f32,
    /// In failing health since (lane CL4): a stroke, a heart, a cancer.
    #[serde(default)]
    pub failing: Option<Date>,
    /// You last went home to see them while they were failing.
    #[serde(default)]
    pub seen: Option<Date>,
}

/// What an old friend is to you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tie {
    /// An old teammate.
    Teammate,
    /// A friend from home.
    Home,
}

/// An old friend: an old teammate or a friend from home. They knew you
/// before you were Coach.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Friend {
    pub tie: Tie,
    pub first: String,
    pub last: String,
    pub she: bool,
    pub born: Date,
    /// How you know each other, in words.
    pub how: String,
    /// The world's own record of him (a former player it keeps,
    /// `World::formers`): his life in football is his own.
    pub record: Option<u32>,
    pub place: Place,
    /// His work away from football; none when his record says it.
    pub work: Option<Work>,
    /// How close you are, 0-1.
    pub close: f32,
}

/// Your people (`Career::people`). Empty until drawn.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct People {
    /// Drawn from the profile.
    pub drawn: bool,
    pub partner: Option<Partner>,
    pub formers: Vec<Former>,
    pub children: Vec<Child>,
    pub elders: Vec<Elder>,
    pub friends: Vec<Friend>,
    /// Someone you're seeing (lane CL3): not your partner until you're
    /// engaged (lane CL4).
    pub seeing: Option<super::dating::Seeing>,
    /// The people you've dated, oldest first (the newest
    /// `dating::DATED_KEEP`).
    pub dated: Vec<super::dating::Dated>,
    /// What is coming in your life and where it stands (lane CL4): the
    /// wedding, a baby, a hard stretch at home, the nights they take.
    pub events: super::life_events::Events,
    /// Your family's part in the program (lane CL6): the official visits'
    /// dinners, Thanksgiving, the spouses' circle.
    pub program: super::program_family::InProgram,
}

/// "she" or "he".
pub fn she_he(she: bool) -> &'static str {
    if she { "she" } else { "he" }
}

/// "her" or "his".
pub fn her_his(she: bool) -> &'static str {
    if she { "her" } else { "his" }
}

/// "her" or "him".
pub fn her_him(she: bool) -> &'static str {
    if she { "her" } else { "him" }
}

// ---------------------------------------------------------------------------
// Reading them: the one store.

/// Your people, once drawn.
pub fn people(w: &World) -> Option<&People> {
    w.career.as_ref().map(|c| &c.people).filter(|p| p.drawn)
}

/// Your partner.
pub fn partner(w: &World) -> Option<&Partner> {
    people(w).and_then(|p| p.partner.as_ref())
}

/// Your spouse: a partner you married.
pub fn spouse(w: &World) -> Option<&Partner> {
    partner(w).filter(|p| p.married.is_some())
}

pub fn married(w: &World) -> bool {
    spouse(w).is_some()
}

/// Your children, in the order you gave them.
pub fn children(w: &World) -> &[Child] {
    people(w).map_or(&[], |p| p.children.as_slice())
}

/// Your status in words: married, engaged, divorced, widowed or single.
pub fn status(w: &World) -> &'static str {
    let Some(p) = people(w) else { return "" };
    match &p.partner {
        Some(x) if x.married.is_some() => "Married",
        Some(x) if x.engaged.is_some() => "Engaged",
        _ if p.seeing.as_ref().is_some_and(|s| s.stage == super::dating::Stage::Together) => "In a relationship",
        _ if p.seeing.as_ref().is_some_and(|s| s.stage == super::dating::Stage::Dating) => "Dating",
        _ => match p.formers.iter().filter(|f| f.married.is_some()).max_by_key(|f| f.ended.0) {
            Some(f) if f.how == Ended::Died => "Widowed",
            Some(_) => "Divorced",
            None => "Single",
        },
    }
}

/// Someone lives with you: your spouse, a partner you moved in with (lane
/// CL4), or a child 18 or under who is home with you all or half the time.
pub fn lives_with(w: &World) -> bool {
    let year = w.today.year();
    married(w) || partner(w).is_some_and(|p| p.lives_in.is_some()) || children(w).iter().any(|k| k.at_home(year))
}

/// Your living parents (and the grandparents or foster parents who raised
/// you).
pub fn your_elders(w: &World) -> impl Iterator<Item = &Elder> {
    people(w).into_iter().flat_map(|p| p.elders.iter()).filter(|e| e.yours && e.died.is_none())
}

/// Your partner remembers what you did (design item 2): the newest
/// `MEMORY_KEEP`, one of a kind a day.
pub(crate) fn remember(w: &mut World, d: Date, saw: Saw) {
    // Your partner, else the person you're seeing (lane CL3).
    let Some(p) = w.career.as_mut().and_then(|c| {
        let ppl = &mut c.people;
        match ppl.partner.as_mut() {
            Some(p) => Some(p),
            None => ppl.seeing.as_mut().filter(|s| s.stage != super::dating::Stage::Met).map(|s| &mut s.her),
        }
    }) else {
        return;
    };
    if p.memory.iter().any(|m| m.date == d && m.saw == saw) {
        return;
    }
    p.memory.push(Memory { date: d, saw });
    if p.memory.len() > MEMORY_KEEP {
        p.memory.remove(0);
    }
}

// ---------------------------------------------------------------------------
// Drawing them.

/// Draws your people from your profile, once.
pub fn draw(w: &mut World) {
    if w.career.as_ref().is_none_or(|c| c.people.drawn) {
        return;
    }
    let p = drawn(w);
    if let Some(c) = w.career.as_mut() {
        c.people = p;
    }
}

/// Draws your people again from your profile (a test's own profile).
#[cfg(test)]
pub(crate) fn redraw(w: &mut World) {
    if let Some(c) = w.career.as_mut() {
        c.people = People::default();
    }
    draw(w);
}

/// A career from before this lane draws its people when it loads.
pub(crate) fn after_load(w: &mut World) {
    draw(w);
}

/// Your past is known now (the setup places it after the career starts):
/// your old teammate is the world's own record of him when it keeps one.
pub fn past_known(w: &mut World) {
    let Some(c) = w.career.as_ref().filter(|c| c.people.drawn) else { return };
    let friends = old_friends(w, c, &me_of(w, c));
    if let Some(c) = w.career.as_mut() {
        c.people.friends = friends;
    }
}

/// You, as the draws read you.
pub(super) struct Me {
    pub(super) born: Date,
    pub(super) she: bool,
    pub(super) heritage: Ethnicity,
    pub(super) surname: String,
    pub(super) home: Place,
    /// Your college's town, when the profile names a college the world has.
    pub(super) college: Option<Place>,
    /// You went to college.
    pub(super) went: bool,
}

/// A stream of its own for each part of the draw.
pub(super) fn stream(seed: u32, part: u64) -> Rng {
    let x = crate::world::season::key_uniform(seed as u64 ^ 0xC12F_A111_0000, part);
    Rng::new((x * u32::MAX as f64) as u32)
}

/// The day your profile tells your life: your career's first day (a career
/// from before this lane draws its people as they were then).
fn first_day(w: &World, c: &Career) -> Date {
    c.started.min(w.today)
}

/// You, read from your profile and your past.
pub(super) fn me_of(w: &World, c: &Career) -> Me {
    let today = first_day(w, c);
    let p = &c.you.profile;
    // Your birthday; a career with none reads the one a load gives it
    // (your coach record's, `World::fill_final_build_fields`).
    use crate::calendar::born::{UNKNOWN, birth_date};
    let born = match w.coaches.get(c.coach) {
        _ if c.you.born != UNKNOWN => c.you.born,
        Some(x) if x.born != UNKNOWN => x.born,
        Some(x) => birth_date(crate::world::staff::coach_born_key(w.options.seed, x.id), x.age, w.year),
        None => Date::ymd(today.year() - c.you.age_on(today) as i32, 7, 1),
    };
    let home_town = p.hometown.split(',').next().unwrap_or("").trim().to_string();
    let home = Place {
        town: if home_town.is_empty() { town_in(w, c.you.home_state, &mut stream(c.seed, 1)) } else { home_town },
        state: c.you.home_state,
    };
    let alma = p.alma_mater.trim();
    let college = (!alma.is_empty())
        .then(|| w.programs.iter().position(|q| w.program_name(q.id).eq_ignore_ascii_case(alma)))
        .flatten()
        .map(|k| Place { town: w.programs[k].city.clone(), state: w.programs[k].state });
    Me {
        born,
        she: c.you.she,
        heritage: c.you.ethnicity,
        surname: surname_of(&c.you.name),
        home,
        college,
        went: !alma.is_empty() || c.past.as_ref().is_some_and(|x| x.college.is_some()),
    }
}

fn drawn(w: &World) -> People {
    let Some(c) = w.career.as_ref() else { return People::default() };
    let today = first_day(w, c);
    let p = &c.you.profile;
    let me = me_of(w, c);
    let status = p.status.trim().to_ascii_lowercase();
    let typed: Vec<(String, i32)> = p.children.clone();
    let oldest = typed.iter().map(|k| k.1).min();
    let youngest = typed.iter().map(|k| k.1).max();
    let mut out = People { drawn: true, ..Default::default() };
    // Your partner, or the partner before.
    if status == "married" {
        let she = p.spouse_she.unwrap_or(!me.she);
        out.partner = Some(draw_partner(w, &me, &p.spouse, she, oldest, today, &mut stream(c.seed, 2)));
    } else if status == "divorced" || status == "widowed" || (!typed.is_empty() && status != "married") {
        let how = match status.as_str() {
            "divorced" => Ended::Divorced,
            "widowed" => Ended::Died,
            _ => Ended::Parted,
        };
        out.formers.push(draw_former(&me, how, oldest, youngest, today, &mut stream(c.seed, 3)));
    }
    // Your children, in your order.
    let mut r = stream(c.seed, 4);
    let custody = custody(&me, out.formers.first(), &mut r);
    for (k, (name, year)) in typed.iter().enumerate() {
        let (first, last) = split_name(name);
        let she = p.children_she.get(k).copied().flatten().unwrap_or_else(|| daughter_by_name(&first));
        let mut b = Date::ymd(*year, 1, 1).add(r.int(0, 364));
        if b >= today {
            b = Date::ymd(*year, 1, 1).max(today.add(-1));
        }
        let (other, lives) =
            if out.partner.is_some() { (Other::Partner, Lives::Home) } else { (Other::Former(0), custody) };
        out.children.push(Child {
            first,
            last: if last.is_empty() { me.surname.clone() } else { last },
            she,
            born: b,
            other,
            lives,
        });
    }
    out.elders = draw_elders(&me, &p.raised, out.partner.as_ref(), today, &mut stream(c.seed, 5));
    out.friends = old_friends(w, c, &me);
    out
}

/// Your old friends: an old teammate (the world's record when it keeps
/// one) and a friend from home.
fn old_friends(w: &World, c: &Career, me: &Me) -> Vec<Friend> {
    let mate =
        recorded_teammate(w, c.past.as_ref()).unwrap_or_else(|| drawn_teammate(w, me, c, &mut stream(c.seed, 6)));
    vec![mate, friend_from_home(me, &mut stream(c.seed, 7))]
}

// --- Names and places ------------------------------------------------------

fn split_name(full: &str) -> (String, String) {
    let mut it = full.split_whitespace();
    let first = it.next().unwrap_or("").to_string();
    let rest: Vec<&str> = it.collect();
    (first, rest.join(" "))
}

/// A surname from a full name, without a suffix (Jr., II, III).
fn surname_of(full: &str) -> String {
    let parts: Vec<&str> = full
        .split_whitespace()
        .filter(|x| !matches!(x.trim_end_matches(','), "Jr." | "Jr" | "Sr." | "Sr" | "II" | "III" | "IV"))
        .collect();
    if parts.len() >= 2 { parts[parts.len() - 1].to_string() } else { String::new() }
}

/// Girls' names common since 1990 (SSA's top names by decade, Claude's
/// short list) that the women's lists don't carry.
const GIRLS: [&str; 40] = [
    "Emma",
    "Olivia",
    "Ava",
    "Sophia",
    "Isabella",
    "Mia",
    "Abigail",
    "Chloe",
    "Ella",
    "Avery",
    "Addison",
    "Lily",
    "Zoe",
    "Brooklyn",
    "Evelyn",
    "Harper",
    "Aubrey",
    "Kaylee",
    "Peyton",
    "Kennedy",
    "Ellie",
    "Charlotte",
    "Amelia",
    "Scarlett",
    "Victoria",
    "Aria",
    "Layla",
    "Riley",
    "Nora",
    "Hailey",
    "Savannah",
    "Allison",
    "Anna",
    "Claire",
    "Leah",
    "Brianna",
    "Destiny",
    "Jada",
    "Kylie",
    "Mackenzie",
];

/// A child's sex read from a name when the setup page didn't say: a name
/// the women's lists or the common girls' names carry is a daughter's, a
/// common boy's name a son's, anything else a daughter's.
fn daughter_by_name(first: &str) -> bool {
    if crate::world::folk::cast::woman_first(first) || GIRLS.iter().any(|g| g.eq_ignore_ascii_case(first)) {
        return true;
    }
    // The name lists are capitalized: "jake" is Jake.
    let mut cap: String = first.trim().to_lowercase();
    if let Some(h) = cap.get_mut(..1) {
        h.make_ascii_uppercase();
    }
    !crate::world::names::is_common_first(&cap)
}

fn first_of(full: &str) -> String {
    full.split_whitespace().next().unwrap_or(full).to_string()
}

/// A woman's or a man's name, by heritage and the year of birth.
pub(super) fn name_for(eth: Ethnicity, year: i32, she: bool, r: &mut Rng) -> (String, String) {
    let full = if she {
        crate::world::folk::cast::person_name(eth, year, true, r)
    } else {
        crate::world::names::person_name(eth, year, r)
    };
    let first = first_of(&full);
    let last = surname_of(&full);
    (first, if last.is_empty() { "Smith".into() } else { last })
}

/// A real town in a state, by its people (`hs_towns.csv`).
pub(super) fn town_in(w: &World, state: usize, r: &mut Rng) -> String {
    let Some(code) = w.states.get(state).map(|s| s.code.as_str()) else { return String::new() };
    let towns = crate::world::high_school::state_towns(code);
    let total: f64 = towns.iter().map(|t| t.population as f64).sum();
    if total <= 0.0 {
        return String::new();
    }
    let mut x = r.next() * total;
    for t in towns {
        x -= t.population as f64;
        if x < 0.0 {
            return t.town.clone();
        }
    }
    towns.last().map_or(String::new(), |t| t.town.clone())
}

/// A state by where the country's kids grow up (`StateInfo::class_share`).
pub(super) fn any_state(w: &World, r: &mut Rng) -> usize {
    let total: f64 = w.states.iter().map(|s| s.class_share.max(0.0)).sum();
    let mut x = r.next() * total;
    for (k, s) in w.states.iter().enumerate() {
        x -= s.class_share.max(0.0);
        if x < 0.0 {
            return k;
        }
    }
    0
}

pub(super) fn place_in(w: &World, state: usize, r: &mut Rng) -> Place {
    Place { town: town_in(w, state, r), state }
}

/// A day in a year, on or before today.
fn day_in(year: i32, today: Date, r: &mut Rng) -> Date {
    let d = Date::ymd(year, 1, 1).add(r.int(0, 364));
    if d >= today { today.add(-1 - r.int(0, 60)) } else { d }
}

/// Years as days, roughly.
pub(super) fn years(y: f64) -> i32 {
    (y * 365.25).round() as i32
}

// --- Your partner ----------------------------------------------------------

/// Spouses' age gap: how many years the husband is older (Pew Research
/// Center, 2024, on the 2022 ACS: 51% of opposite-sex marriages two years
/// apart or less, 40% with the husband three or more years older, 10% with
/// the wife three or more years older; 2.2 years apart on average). The
/// split inside each band is Claude's (proposed, not confirmed).
const GAP: [(i32, i32, f64); 11] = [
    (-15, -10, 0.005),
    (-9, -6, 0.025),
    (-5, -3, 0.07),
    (-2, -2, 0.06),
    (-1, -1, 0.09),
    (0, 0, 0.14),
    (1, 1, 0.12),
    (2, 2, 0.10),
    (3, 5, 0.22),
    (6, 9, 0.12),
    (10, 16, 0.06),
];

pub(super) fn gap(r: &mut Rng) -> i32 {
    let k = r.weighted(&GAP.map(|g| ((g.0, g.1), g.2)));
    r.int(k.0, k.1)
}

/// Median age at first marriage (Census, table MS-2): men 23.2 in 1970,
/// 24.7 in 1980, 26.1 in 1990, 26.8 in 2000, 28.2 in 2010, 30.5 in 2020;
/// women 20.8, 22.0, 23.9, 25.1, 26.1, 28.1.
fn marriage_age(year: i32, she: bool) -> f64 {
    const MEN: [(i32, f64); 6] = [(1970, 23.2), (1980, 24.7), (1990, 26.1), (2000, 26.8), (2010, 28.2), (2020, 30.5)];
    const WOMEN: [(i32, f64); 6] = [(1970, 20.8), (1980, 22.0), (1990, 23.9), (2000, 25.1), (2010, 26.1), (2020, 28.1)];
    along(if she { &WOMEN } else { &MEN }, year as f64)
}

/// A straight line through anchors, flat past the ends.
fn along(t: &[(i32, f64)], x: f64) -> f64 {
    if x <= t[0].0 as f64 {
        return t[0].1;
    }
    for p in t.windows(2) {
        let (a, b) = (p[0], p[1]);
        if x <= b.0 as f64 {
            return a.1 + (b.1 - a.1) * (x - a.0 as f64) / (b.0 - a.0) as f64;
        }
    }
    t[t.len() - 1].1
}

/// Intermarriage (Pew Research Center, 2017, "Intermarriage in the U.S.
/// 50 years after Loving v. Virginia": 17% of 2015's newlyweds married
/// someone of another race or ethnicity, 10% of all married people; among
/// newlyweds 29% of Asian Americans, 27% of Hispanics, 18% of Black and 11%
/// of white Americans). Marriages before 2000 at 0.45 of today's newlywed
/// rate and the 2000s at 0.75 (from 3% of married people in 1980 to 10% in
/// 2015); Pacific Islanders 45% (no source: proposed, not confirmed).
fn intermarries(eth: Ethnicity, year: i32) -> f64 {
    let base = match eth {
        Ethnicity::White => 0.11,
        Ethnicity::Black => 0.18,
        Ethnicity::Hispanic => 0.27,
        Ethnicity::Polynesian => 0.45,
        _ => 0.29,
    };
    base * if year < 2000 {
        0.45
    } else if year < 2010 {
        0.75
    } else {
        1.0
    }
}

/// A spouse's heritage in an intermarriage, by the real pairings (Pew,
/// 2017: Hispanic and white 42% of intermarried newlyweds, white and Asian
/// 15%, white and Black 11%); the rest is Claude's (proposed, not confirmed).
fn other_heritage(eth: Ethnicity, r: &mut Rng) -> Ethnicity {
    use Ethnicity as E;
    let asian = |r: &mut Rng| *r.pick(&[E::EastAsian, E::EastAsian, E::SoutheastAsian, E::SouthAsian]);
    match eth {
        E::White => match r.next() {
            x if x < 0.55 => E::Hispanic,
            x if x < 0.75 => asian(r),
            x if x < 0.97 => E::Black,
            _ => E::Polynesian,
        },
        E::Black => match r.next() {
            x if x < 0.62 => E::White,
            x if x < 0.92 => E::Hispanic,
            _ => asian(r),
        },
        E::Hispanic => match r.next() {
            x if x < 0.78 => E::White,
            x if x < 0.92 => E::Black,
            _ => asian(r),
        },
        E::Polynesian => match r.next() {
            x if x < 0.6 => E::White,
            x if x < 0.8 => E::Hispanic,
            _ => asian(r),
        },
        _ => match r.next() {
            x if x < 0.72 => E::White,
            x if x < 0.86 => E::Hispanic,
            x if x < 0.92 => E::Black,
            _ => {
                let o = asian(r);
                if o == eth { E::White } else { o }
            }
        },
    }
}

pub(super) fn heritage_of_spouse(me: &Me, year: i32, r: &mut Rng) -> Ethnicity {
    if r.chance(intermarries(me.heritage, year)) { other_heritage(me.heritage, r) } else { me.heritage }
}

/// How couples met, by the year (Rosenfeld, Thomas and Hausen 2019: meeting
/// through friends fell for decades, online passed it about 2013, and bars
/// and restaurants rose; the shares are Claude's reading of their chart,
/// proposed, not confirmed). School needs you 18 or under, college 18 to 23
/// and a college.
pub(super) fn how_met(year: i32, age: i32, went: bool, r: &mut Rng) -> Met {
    let t: [(Met, f64); 9] = if year < 1995 {
        [
            (Met::Friends, 0.32),
            (Met::School, 0.10),
            (Met::College, 0.14),
            (Met::Work, 0.16),
            (Met::Out, 0.14),
            (Met::Church, 0.06),
            (Met::Family, 0.05),
            (Met::Neighbors, 0.03),
            (Met::Online, 0.0),
        ]
    } else if year < 2008 {
        [
            (Met::Friends, 0.29),
            (Met::School, 0.06),
            (Met::College, 0.12),
            (Met::Work, 0.13),
            (Met::Out, 0.18),
            (Met::Church, 0.05),
            (Met::Family, 0.05),
            (Met::Neighbors, 0.03),
            (Met::Online, 0.09),
        ]
    } else if year < 2015 {
        [
            (Met::Friends, 0.24),
            (Met::School, 0.04),
            (Met::College, 0.09),
            (Met::Work, 0.11),
            (Met::Out, 0.21),
            (Met::Church, 0.04),
            (Met::Family, 0.05),
            (Met::Neighbors, 0.02),
            (Met::Online, 0.20),
        ]
    } else {
        [
            (Met::Friends, 0.20),
            (Met::School, 0.03),
            (Met::College, 0.07),
            (Met::Work, 0.10),
            (Met::Out, 0.22),
            (Met::Church, 0.03),
            (Met::Family, 0.04),
            (Met::Neighbors, 0.02),
            (Met::Online, 0.29),
        ]
    };
    let ok = |m: Met| match m {
        Met::School => age <= 18,
        Met::College => went && (18..=23).contains(&age),
        _ => true,
    };
    let v: Vec<(Met, f64)> = t.iter().copied().filter(|&(m, _)| ok(m)).collect();
    r.weighted(&v)
}

/// The jobs a spouse holds: women's most common jobs (BLS, Current
/// Population Survey 2023: nurses, teachers, office and administrative
/// work, accountants, managers, sales, social work, health care), men's
/// (managers, sales, engineers and software, the trades, police and fire,
/// trucking), each leaned toward the work a college-educated spouse holds
/// (Claude's weights, proposed, not confirmed).
pub(super) fn work_for(she: bool, r: &mut Rng) -> Work {
    use Work as J;
    if she {
        r.weighted(&[
            (J::Teacher, 0.17),
            (J::Nurse, 0.15),
            (J::Admin, 0.08),
            (J::Sales, 0.06),
            (J::Accountant, 0.05),
            (J::Manager, 0.06),
            (J::HumanResources, 0.04),
            (J::Marketing, 0.04),
            (J::RealEstate, 0.04),
            (J::SocialWorker, 0.03),
            (J::Counselor, 0.03),
            (J::Therapist, 0.03),
            (J::DentalHygienist, 0.03),
            (J::Hairstylist, 0.03),
            (J::SmallBusiness, 0.04),
            (J::Pharmacist, 0.02),
            (J::Physician, 0.02),
            (J::Lawyer, 0.02),
            (J::Finance, 0.02),
            (J::Insurance, 0.02),
        ])
    } else {
        r.weighted(&[
            (J::Manager, 0.11),
            (J::Sales, 0.1),
            (J::Engineer, 0.07),
            (J::Software, 0.06),
            (J::Teacher, 0.06),
            (J::Contractor, 0.07),
            (J::Finance, 0.05),
            (J::Accountant, 0.04),
            (J::Police, 0.05),
            (J::Firefighter, 0.04),
            (J::Trucking, 0.04),
            (J::Plant, 0.05),
            (J::SmallBusiness, 0.06),
            (J::Insurance, 0.03),
            (J::RealEstate, 0.03),
            (J::Lawyer, 0.02),
            (J::Physician, 0.02),
            (J::Military, 0.03),
            (J::Farmer, 0.02),
            (J::Pastor, 0.01),
            (J::Nurse, 0.02),
        ])
    }
}

/// A spouse at work (BLS, Employment Characteristics of Families 2023:
/// both parents work in 67% of married-couple families with children).
/// Wives 70% and husbands 93% (Claude's, from it, proposed, not confirmed).
pub(super) fn works(she: bool, r: &mut Rng) -> bool {
    r.chance(if she { 0.70 } else { 0.93 })
}

/// Her makeup on the people engine's scale: 10 + 3.5 z each (the spread
/// every drawn trait has, `persona::makeup`), patience leaning against
/// temper.
pub(super) fn makeup(r: &mut Rng) -> Makeup {
    let mut d = || (10.0 + 3.5 * r.normal(0.0, 1.0)).clamp(1.0, 20.0);
    let temper = d();
    Makeup {
        temper,
        loyalty: d(),
        professionalism: d(),
        ego: d(),
        honesty: d(),
        patience: (d() - 0.3 * (temper - 10.0)).clamp(1.0, 20.0),
        warmth: d(),
        leadership: d(),
        greed: d(),
        ambition: d(),
        iq: d(),
        judgement: d(),
    }
}

/// What she wants of her own, from her makeup and her work (Claude's
/// leans, proposed, not confirmed): time with you from her warmth, less
/// with a career that pulls; staying put from her loyalty and a job that
/// doesn't travel; her career from its standing and her ambition.
pub(super) fn wants(m: &Makeup, work: Option<Work>, r: &mut Rng) -> Wants {
    let z = Makeup::z;
    let career = match work {
        Some(j) => 0.2 + 0.6 * j.standing() + 0.25 * z(m.ambition),
        None => 0.12 + 0.15 * z(m.ambition),
    }
    .clamp(0.02, 0.95);
    let time = (0.55 + 0.2 * z(m.warmth) - 0.15 * (career - 0.5) + r.normal(0.0, 0.08)).clamp(0.1, 0.95);
    let rooted = match work {
        Some(j) if !j.travels() => 0.12,
        Some(_) => -0.03,
        None => 0.0,
    };
    let stay = (0.5 + 0.2 * z(m.loyalty) + rooted + r.normal(0.0, 0.08)).clamp(0.1, 0.95);
    Wants { time: time as f32, stay: stay as f32, career: career as f32 }
}

/// A wedding day in the offseason, the way coaches marry (design: "you
/// marry in the offseason, the way coaches do"): June and July most, then
/// May and the late winter (Claude's months, proposed, not confirmed), on a
/// Saturday.
pub(super) fn wedding_day(year: i32, today: Date, r: &mut Rng) -> Date {
    let m = r.weighted(&[(6u32, 0.34), (7, 0.26), (5, 0.12), (2, 0.08), (3, 0.08), (4, 0.07), (1, 0.05)]);
    let d = Date::ymd(year, m, 1).add(r.int(0, 27)).on_or_after(Weekday::Sat);
    if d >= today { today.add(-7 - r.int(0, 300)).on_or_after(Weekday::Sat).min(today.add(-1)) } else { d }
}

/// Your age at your wedding: around your era's median, married by the
/// first child four times in five (Claude's, proposed, not confirmed), and
/// not before 19 or after today.
fn wedding_year(me: &Me, oldest: Option<i32>, today: Date, r: &mut Rng) -> i32 {
    let by = me.born.year();
    let age = (marriage_age(by + 27, me.she) + r.normal(0.0, 3.2)).clamp(19.0, 60.0);
    let mut y = by + age.round() as i32;
    if let Some(o) = oldest
        && y > o
        && r.chance(0.8)
    {
        y = o - r.int(0, 3);
    }
    y.clamp(by + 19, today.year())
}

fn draw_partner(w: &World, me: &Me, typed: &str, she: bool, oldest: Option<i32>, today: Date, r: &mut Rng) -> Partner {
    // Born from your age and the gap, the husband older by `gap` years.
    let g = gap(r);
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
    let born = me.born.add(years(shift as f64) + r.int(-120, 120));
    let married = wedding_day(wedding_year(me, oldest, today, r), today, r);
    let engaged = married.add(-r.int(180, 540));
    let dating = 0.5 + 3.5 * r.next().powf(1.3);
    let met = engaged.add(-years(dating)).min(engaged.add(-30));
    let heritage = heritage_of_spouse(me, married.year(), r);
    let my_age_met = met.year() - me.born.year();
    let how = how_met(met.year(), my_age_met, me.went, r);
    // The name you gave, else one by her heritage and era.
    let (first, typed_last) = split_name(typed);
    let (drawn_first, born_last) = name_for(heritage, born.year(), she, r);
    let first = if first.is_empty() { drawn_first } else { first };
    let born_last = if typed_last.is_empty() || typed_last == me.surname { born_last } else { typed_last.clone() };
    // Her surname now (Pew Research Center, 2023: 79% of women in
    // opposite-sex marriages took their husband's name, 14% kept their own,
    // 5% hyphenated; 92% of men kept theirs). A same-sex couple shares one
    // name half the time (Claude's, proposed).
    let last = if !typed_last.is_empty() { typed_last } else { married_name(me.she, &me.surname, she, &born_last, r) };
    let last = if last.is_empty() { born_last.clone() } else { last };
    // Where she grew up: your hometown when you met in school, through
    // family or as neighbors; your college's state when you met there; else
    // your home state half the time and anywhere the rest.
    let from_state = match how {
        Met::School | Met::Family | Met::Neighbors => me.home.state,
        Met::College => me.college.as_ref().map_or(me.home.state, |c| c.state),
        _ if r.chance(0.5) => me.home.state,
        _ => any_state(w, r),
    };
    let from = if matches!(how, Met::School | Met::Neighbors) || (from_state == me.home.state && r.chance(0.4)) {
        Place { town: me.home.town.clone(), state: me.home.state }
    } else {
        place_in(w, from_state, r)
    };
    let work = works(she, r).then(|| work_for(she, r));
    let m = makeup(r);
    let wants = wants(&m, work, r);
    // Her best friend from home: a woman's for a woman, most of the time.
    let pal_she = if she { r.chance(0.9) } else { r.chance(0.15) };
    let (pf, pl) = name_for(heritage, born.year(), pal_she, r);
    let friends = vec![Pal { first: pf, last: pl, place: from.clone(), since: born.year() + r.int(6, 17) }];
    Partner {
        first,
        last,
        born_last,
        she,
        born,
        heritage,
        from,
        met,
        how,
        engaged: Some(engaged),
        married: Some(married),
        work,
        makeup: m,
        wants,
        friends,
        memory: Vec::new(),
        fit: None,
        lives_in: Some(married),
    }
}

/// Her surname once you marry (Pew Research Center, 2023: 79% of women in
/// opposite-sex marriages took their husband's name, 14% kept their own,
/// 5% hyphenated; 92% of men kept theirs). You took his name four times in
/// five. A same-sex couple shares one name half the time (Claude's,
/// proposed).
pub(super) fn married_name(me_she: bool, my_surname: &str, she: bool, born_last: &str, r: &mut Rng) -> String {
    let last = match (me_she, she) {
        (false, true) => match r.next() {
            x if x < 0.79 => my_surname.to_string(),
            x if x < 0.93 => born_last.to_string(),
            x if x < 0.98 => format!("{born_last}-{my_surname}"),
            _ => my_surname.to_string(),
        },
        // You took his name (your name is his) four times in five.
        (true, false) if r.chance(0.79) => my_surname.to_string(),
        (true, false) => born_last.to_string(),
        _ if r.chance(0.5) => my_surname.to_string(),
        _ => born_last.to_string(),
    };
    if last.is_empty() { born_last.to_string() } else { last }
}

// --- A partner from before -------------------------------------------------

/// The partner before: an ex-spouse (divorced about eight years into a
/// first marriage, the Census's median, Claude's spread), a late spouse,
/// or the other parent of children you had without marrying. Their name is
/// drawn: the setup page doesn't ask it.
fn draw_former(me: &Me, how: Ended, oldest: Option<i32>, youngest: Option<i32>, today: Date, r: &mut Rng) -> Former {
    let she = !me.she;
    let g = gap(r);
    let born = me.born.add(years(if she { g } else { -g } as f64) + r.int(-120, 120));
    let married = (how != Ended::Parted).then(|| wedding_day(wedding_year(me, oldest, today, r), today, r));
    let start = married.map_or_else(|| oldest.unwrap_or(today.year() - 5), |m| m.year());
    let after = youngest.map_or(start + 1, |y| y.max(start) + 1);
    let span = match how {
        Ended::Divorced => (8.0 + r.normal(0.0, 4.0)).clamp(1.0, 30.0),
        Ended::Died => (14.0 + r.normal(0.0, 8.0)).clamp(1.0, 40.0),
        Ended::Parted => (2.0 + r.normal(0.0, 2.0)).clamp(0.0, 10.0),
    };
    let year = ((start as f64 + span).round() as i32).max(after).min(today.year() - 1).max(start);
    let ended = day_in(year, today, r);
    let ended = married.map_or(ended, |m| ended.max(m.add(1)).min(today.add(-1)));
    let heritage = heritage_of_spouse(me, start, r);
    let (first, last) = name_for(heritage, born.year(), she, r);
    Former { first, last, she, born, heritage, married, ended, how }
}

/// Where your children live without your partner (Census, "Custodial
/// Mothers and Fathers and Their Child Support: 2017": 20.1% of custodial
/// parents are fathers; shared custody has grown to about a third of
/// divorces, Meyer, Cancian and Cook 2017): a father has them home 14% of
/// the time, shared 30%, with their mother 56%; a mother home 56%, shared
/// 30%, with their father 14%. A widowed parent has them home. Brothers and
/// sisters live together.
pub(super) fn custody(me: &Me, former: Option<&Former>, r: &mut Rng) -> Lives {
    if former.is_none_or(|f| f.how == Ended::Died) {
        return Lives::Home;
    }
    let (home, shared) = if me.she { (0.56, 0.30) } else { (0.14, 0.30) };
    match r.next() {
        x if x < home => Lives::Home,
        x if x < home + shared => Lives::Shared,
        _ => Lives::Away,
    }
}

// --- Your parents and your partner's ---------------------------------------

/// A year's chance of dying at an age, by sex, read on a log line through
/// points near the SSA's 2019 period life table (men 0.47% at 50, 1.1% at
/// 60, 2.3% at 70, 5.7% at 80, 16% at 90; women 0.29%, 0.66%, 1.5%, 4.0%,
/// 12%; Claude's reading, proposed, not confirmed: the SSA's pages are
/// out of this build's reach).
pub fn death_chance(age: f64, she: bool) -> f64 {
    const MEN: [(i32, f64); 7] =
        [(40, 0.0026), (50, 0.0047), (60, 0.0111), (70, 0.023), (80, 0.0567), (90, 0.160), (100, 0.36)];
    const WOMEN: [(i32, f64); 7] =
        [(40, 0.0015), (50, 0.0029), (60, 0.0066), (70, 0.0154), (80, 0.0397), (90, 0.124), (100, 0.31)];
    let t = if she { &WOMEN } else { &MEN };
    if age < 40.0 {
        return if she { 0.0008 } else { 0.0018 };
    }
    let logs: Vec<(i32, f64)> = t.iter().map(|&(a, q)| (a, q.ln())).collect();
    along(&logs, age).exp().min(0.6)
}

/// A mother's mean age at a birth (CDC/NCHS: 24.6 in 1970, 27.2 in 2000;
/// 26 in the baby boom and 29 by 2020 are Claude's, proposed, not
/// confirmed). Fathers are 2.8 years older on average (Claude's).
fn mothers_age(year: i32) -> f64 {
    along(&[(1950, 26.0), (1970, 24.6), (2000, 27.2), (2020, 29.0)], year as f64)
}

/// The day someone born on `born`, alive on `from`, died, if before this
/// year: one roll a year on the curve, through last year.
fn death_after(born: Date, she: bool, from: Date, today: Date, r: &mut Rng) -> Option<Date> {
    for y in from.year()..today.year() {
        if r.chance(death_chance((y - born.year()) as f64, she)) {
            let d = Date::ymd(y, 1, 1).add(r.int(0, 364));
            return Some(d.max(from.add(1)).min(today.add(-1)));
        }
    }
    None
}

/// One elder: born from the generation's age at your birth (or hers), alive
/// or not by the curve.
#[allow(clippy::too_many_arguments)]
fn elder(
    kin: Kin,
    yours: bool,
    eth: Ethnicity,
    last: &str,
    age_then: f64,
    child_born: Date,
    alive_from: Date,
    place: &Place,
    close: f64,
    today: Date,
    r: &mut Rng,
) -> Elder {
    let born = child_born.add(-years(age_then) + r.int(-150, 150));
    let (first, _) = name_for(eth, born.year(), kin.she(), r);
    let died = death_after(born, kin.she(), alive_from, today, r);
    Elder {
        kin,
        yours,
        first,
        last: last.to_string(),
        born,
        died,
        place: place.clone(),
        close: close.clamp(0.05, 1.0) as f32,
        failing: None,
        seen: None,
    }
}

/// Your parents by how you grew up (both parents, a single mother or
/// father, grandparents, foster parents; unsaid reads as both parents, the
/// most common), living in your hometown; and your partner's two in hers.
/// How close you are is Claude's (proposed, not confirmed).
fn draw_elders(me: &Me, raised: &str, partner: Option<&Partner>, today: Date, r: &mut Rng) -> Vec<Elder> {
    let mut out = Vec::new();
    let way = raised.split(',').next().unwrap_or("").trim();
    let mom = (mothers_age(me.born.year()) + r.normal(0.0, 5.5)).clamp(16.0, 44.0);
    let dad = (mom + 2.8 + r.normal(0.0, 3.5)).clamp(17.0, 60.0);
    let mut one = |kin: Kin, age: f64, from: Date, close: f64, r: &mut Rng| {
        out.push(elder(kin, true, me.heritage, &me.surname, age, me.born, from, &me.home, close, today, r));
    };
    match way {
        "single mother" => one(Kin::Mother, mom, me.born, 0.85 + r.normal(0.0, 0.1), r),
        "single father" => one(Kin::Father, dad, me.born, 0.85 + r.normal(0.0, 0.1), r),
        "grandparents" => {
            // They raised you, so they lived to see you ten.
            let gm = (mom + mothers_age(me.born.year() - 25) + r.normal(0.0, 4.0)).clamp(36.0, 80.0);
            let from = me.born.add(years(10.0));
            one(Kin::Grandmother, gm, from, 0.85 + r.normal(0.0, 0.1), r);
            one(Kin::Grandfather, gm + 2.8 + r.normal(0.0, 3.0), from, 0.8 + r.normal(0.0, 0.1), r);
        }
        "foster" => {
            let fm = 40.0 + r.normal(0.0, 8.0);
            one(Kin::FosterMother, fm, me.born.add(years(12.0)), 0.5 + r.normal(0.0, 0.2), r);
        }
        _ => {
            one(Kin::Mother, mom, me.born, 0.7 + r.normal(0.0, 0.15), r);
            one(Kin::Father, dad, me.born, 0.6 + r.normal(0.0, 0.2), r);
        }
    }
    if let Some(p) = partner {
        out.extend(partner_parents(p, today, r));
    }
    out
}

/// Your partner's two parents, in her hometown (at your engagement for
/// someone you met, lane CL4).
pub(super) fn partner_parents(p: &Partner, today: Date, r: &mut Rng) -> Vec<Elder> {
    let mom = (mothers_age(p.born.year()) + r.normal(0.0, 5.5)).clamp(16.0, 44.0);
    let dad = (mom + 2.8 + r.normal(0.0, 3.5)).clamp(17.0, 60.0);
    [(Kin::Mother, mom), (Kin::Father, dad)]
        .into_iter()
        .map(|(kin, age)| {
            let close = 0.45 + r.normal(0.0, 0.2);
            elder(kin, false, p.heritage, &p.born_last, age, p.born, p.born, &p.from, close, today, r)
        })
        .collect()
}

// --- Your old friends ------------------------------------------------------

/// Your closest old teammate the world's records keep (a former player,
/// C13's records): from your position room at your college before your
/// side of the ball before the other side, half as close for one season
/// together, then your NFL club, then your high school class. None when
/// the records don't reach you, or nobody comes close enough.
fn recorded_teammate(w: &World, past: Option<&Placement>) -> Option<Friend> {
    let c = w.career.as_ref()?;
    let past = past?;
    let me = c.coach;
    let mine: Option<Group> = w.coaches.get(me).and_then(|x| x.played).map(|p| p.group()).or(c.you.came_up);
    let near = |g: Group, close: f32, side: f32, far: f32| -> f32 {
        if Some(g) == mine {
            close
        } else if mine.is_some_and(|h| h.offense() == g.offense()) {
            side
        } else {
            far
        }
    };
    let span = |a: i32, b: i32, x: i16, y: i16| (b.min(y as i32) - a.max(x as i32) + 1).max(0);
    let my_year = c.you.age_on(w.today) as i32;
    let my_born = w.today.year() - my_year;
    let mut best: Option<(f32, u32, String, usize)> = None;
    for f in &w.formers.list {
        let g = f.played.group();
        let mut take = |k: f32, how: String| {
            if best.as_ref().is_none_or(|b| k > b.0 || (k == b.0 && f.id < b.1)) {
                best = Some((k, f.id, how, f.area as usize));
            }
        };
        if past.played
            && let Some((col, a, b)) = past.college
            && let Some(&(_, x, y)) = f.colleges.iter().find(|q| q.0 as usize == col)
        {
            let n = span(a, b, x, y);
            if n > 0 {
                let half = if n == 1 { 0.5 } else { 1.0 };
                let (from, to) = (a.max(x as i32), b.min(y as i32));
                take(
                    near(g, 0.5, 0.35, 0.25) * half,
                    format!("your teammate at {}, {from} to {to}", w.program_name(col)),
                );
            }
        }
        for &(e, a, b, playing) in &past.stops {
            if let (true, crate::world::coach::Employer::Nfl(t)) = (playing, e)
                && f.at_club(t, a, b)
            {
                take(near(g, 0.45, 0.25, 0.25), format!("your teammate on the {}", w.nfl[t].name));
            }
        }
        if let Some((h, ..)) = past.high_school
            && f.hs as usize == h
            && f.born != crate::calendar::born::UNKNOWN
            && (f.born.year() - my_born).abs() <= 1
        {
            take(near(g, 0.4, 0.3, 0.25), format!("your teammate at {}", w.school_name(h)));
        }
    }
    let (k, id, how, area) = best.filter(|b| b.0 >= 0.25)?;
    let f = w.formers.get(id)?;
    let (first, last) = (first_of(&f.name), surname_of(&f.name));
    Some(Friend {
        tie: Tie::Teammate,
        first,
        last,
        she: false,
        born: f.born,
        how,
        record: Some(id),
        place: Place { town: String::new(), state: area },
        work: None,
        close: 0.35 + k,
    })
}

/// Work an old teammate holds away from football (Claude's list of what
/// former college players do, proposed, not confirmed).
fn mates_work(r: &mut Rng) -> Work {
    use Work as J;
    r.weighted(&[
        (J::Sales, 0.2),
        (J::SmallBusiness, 0.1),
        (J::Finance, 0.1),
        (J::Insurance, 0.07),
        (J::RealEstate, 0.07),
        (J::Police, 0.07),
        (J::Firefighter, 0.05),
        (J::Teacher, 0.07),
        (J::Contractor, 0.07),
        (J::Manager, 0.08),
        (J::Military, 0.03),
        (J::Trucking, 0.04),
        (J::Engineer, 0.03),
        (J::Plant, 0.02),
    ])
}

/// An old teammate the world keeps no record of: from your college team
/// when you went to college, else your high school team; your heritage
/// three times in five, else the game's mix (Claude's, proposed), with a
/// life away from football.
fn drawn_teammate(w: &World, me: &Me, c: &Career, r: &mut Rng) -> Friend {
    let heritage = if r.chance(0.6) {
        me.heritage
    } else {
        r.weighted(&[
            (Ethnicity::Black, 0.45),
            (Ethnicity::White, 0.40),
            (Ethnicity::Hispanic, 0.08),
            (Ethnicity::Polynesian, 0.03),
            (Ethnicity::EastAsian, 0.02),
            (Ethnicity::SouthAsian, 0.02),
        ])
    };
    let year = me.born.year() + r.int(-1, 1);
    let (first, last) = name_for(heritage, year, false, r);
    let prof = &c.you.profile;
    let college = me.college.as_ref().filter(|_| c.past.as_ref().is_none_or(|p| p.played));
    let how = match (college, prof.high_school.trim()) {
        (Some(_), _) => format!("your teammate at {}", prof.alma_mater.trim()),
        (None, "") => "your high school teammate".to_string(),
        (None, hs) => format!("your teammate at {hs}"),
    };
    let place = match college {
        Some(p) if r.chance(0.4) => p.clone(),
        _ if r.chance(0.5) => me.home.clone(),
        _ => place_in(w, any_state(w, r), r),
    };
    Friend {
        tie: Tie::Teammate,
        first,
        last,
        she: false,
        born: Date::ymd(year, 1, 1).add(r.int(0, 364)),
        how,
        record: None,
        place,
        work: Some(mates_work(r)),
        close: (0.55 + r.normal(0.0, 0.15)).clamp(0.2, 0.95) as f32,
    }
}

/// Your friend from home: your age, a friend since school, still in your
/// hometown four times in five (Claude's, proposed), with a job of the
/// town's.
fn friend_from_home(me: &Me, r: &mut Rng) -> Friend {
    let she = if me.she { r.chance(0.85) } else { r.chance(0.1) };
    let year = me.born.year() + r.int(-1, 1);
    let (first, last) = name_for(me.heritage, year, she, r);
    let work = r.weighted(&[
        (Work::Teacher, 0.12),
        (Work::Contractor, 0.1),
        (Work::Police, 0.07),
        (Work::Firefighter, 0.05),
        (Work::Insurance, 0.07),
        (Work::SmallBusiness, 0.12),
        (Work::Plant, 0.08),
        (Work::Nurse, 0.08),
        (Work::Sales, 0.1),
        (Work::Farmer, 0.04),
        (Work::Trucking, 0.05),
        (Work::Manager, 0.07),
        (Work::Pastor, 0.02),
        (Work::RealEstate, 0.03),
    ]);
    let stayed = r.chance(0.8);
    Friend {
        tie: Tie::Home,
        first,
        last,
        she,
        born: Date::ymd(year, 1, 1).add(r.int(0, 364)),
        how: if stayed { "your friend from home".into() } else { "your friend from home, moved away".into() },
        record: None,
        place: if stayed { me.home.clone() } else { Place { town: String::new(), state: me.home.state } },
        work: Some(work),
        close: (0.6 + r.normal(0.0, 0.15)).clamp(0.2, 0.95) as f32,
    }
}
