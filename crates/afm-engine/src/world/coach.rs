//! Coaches (topic 3): a hidden ability split into parts, a public reputation
//! that lags behind it, a personality, a career arc and a coaching tree.

use crate::same::Same;
use std::collections::HashMap;

use super::ethnicity::Ethnicity;
use crate::positions::Position;
use crate::rng::{Rng, clamp};

/// Position groups a coach teaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Group {
    QB,
    RB,
    Receivers,
    OL,
    DL,
    LB,
    DB,
    Specialists,
}

pub const GROUP_COUNT: usize = 8;

impl Group {
    pub const ALL: [Group; GROUP_COUNT] =
        [Group::QB, Group::RB, Group::Receivers, Group::OL, Group::DL, Group::LB, Group::DB, Group::Specialists];

    pub fn of(pos: Position) -> Group {
        match pos {
            Position::QB => Group::QB,
            Position::RB => Group::RB,
            Position::WR | Position::TE => Group::Receivers,
            Position::OT | Position::IOL => Group::OL,
            Position::EDGE | Position::DT => Group::DL,
            Position::LB => Group::LB,
            Position::CB | Position::S => Group::DB,
            Position::K | Position::P | Position::LS => Group::Specialists,
        }
    }

    pub fn offense(self) -> bool {
        matches!(self, Group::QB | Group::RB | Group::Receivers | Group::OL)
    }

    /// The title of the position coach for this group.
    pub fn coach_title(self) -> &'static str {
        [
            "quarterbacks coach",
            "running backs coach",
            "wide receivers coach",
            "offensive line coach",
            "defensive line coach",
            "linebackers coach",
            "defensive backs coach",
            "special teams coordinator",
        ][self as usize]
    }

    pub fn name(self) -> &'static str {
        [
            "quarterbacks",
            "running backs",
            "receivers",
            "offensive line",
            "defensive line",
            "linebackers",
            "defensive backs",
            "specialists",
        ][self as usize]
    }
}

/// Hidden ratings, every part 1-20 (topic 3): what every other coach in the
/// world has, and how the world's formulas read you beside them
/// (`Coach::measured`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ratings {
    pub teaching: [f64; GROUP_COUNT],
    pub scheme: f64,
    pub game_management: f64,
    pub motivation: f64,
    pub discipline: f64,
    pub recruiting: f64,
    pub relationships: f64,
}

impl Ratings {
    /// How well he teaches over all eight rooms.
    pub fn taught(&self) -> f64 {
        self.teaching.iter().sum::<f64>() / GROUP_COUNT as f64
    }

    /// Overall coaching strength as a head coach would show it on Saturdays.
    pub fn head_coach_value(&self) -> f64 {
        0.3 * self.taught()
            + 0.2 * self.scheme
            + 0.15 * self.game_management
            + 0.15 * self.motivation
            + 0.1 * self.discipline
            + 0.1 * self.relationships
    }

    /// Your ten as the world's formulas read a coach who has them room by
    /// room: your Player Development with what you came up in, Leadership as
    /// motivation, and what brings players in (`Ability::recruiting`).
    fn of(ten: &Ability, came_up: Group) -> Ratings {
        let m = ten.measured();
        Ratings {
            teaching: std::array::from_fn(|g| {
                (m.development + super::ten::sizes::familiar(came_up, Group::ALL[g])).max(1.0)
            }),
            scheme: m.scheme,
            game_management: m.game_management,
            motivation: m.leadership,
            discipline: m.discipline,
            recruiting: m.recruiting(),
            relationships: m.relationships,
        }
    }
}

pub use super::ten::Ability;

/// How good a coach is. Only you have the ten attributes (`world::ten`);
/// every other coach has the ratings coaches always had.
///
/// A file holds either as its own numbers, by name (`coach_form`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
#[serde(untagged)]
pub(crate) enum Skill {
    His(Ratings),
    Yours(Ability),
}

impl Skill {
    /// Another coach's ratings, to change them; None for yours.
    pub(crate) fn his(&mut self) -> Option<&mut Ratings> {
        match self {
            Skill::His(r) => Some(r),
            Skill::Yours(_) => None,
        }
    }
}

/// What only your own coach settles for himself: the plays you call.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Yours {
    /// You call your offense's or your defense's plays yourself as head
    /// coach (plays and tactics topic 6.1); otherwise the coordinator does.
    pub calls_offense: bool,
    pub calls_defense: bool,
}

/// Personality, 1-20 each.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CoachPersonality {
    /// Wants to move up.
    pub ambition: f64,
    /// Stays at one school.
    pub loyalty: f64,
    pub temper: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Role {
    HeadCoach,
    OffensiveCoordinator,
    DefensiveCoordinator,
    /// A college position coach (note 5): the first rung for many coaches.
    PositionCoach(Group),
}

impl Role {
    pub fn name(self) -> &'static str {
        match self {
            Role::HeadCoach => "head coach",
            Role::OffensiveCoordinator => "offensive coordinator",
            Role::DefensiveCoordinator => "defensive coordinator",
            Role::PositionCoach(g) => g.coach_title(),
        }
    }

    /// Offense, defense, or neither (special teams), for who credits a record.
    pub fn offense(self) -> Option<bool> {
        match self {
            Role::HeadCoach => None,
            Role::OffensiveCoordinator => Some(true),
            Role::DefensiveCoordinator => Some(false),
            Role::PositionCoach(Group::Specialists) => None,
            Role::PositionCoach(g) => Some(g.offense()),
        }
    }
}

/// Where a coach works.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Employer {
    HighSchool(usize),
    College(usize),
    Nfl(usize),
    /// A team in another pro league (the CFL, arena football, the spring
    /// leagues; final build X7), by its franchise in `world::pro::other`.
    Other(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Job {
    pub employer: Employer,
    pub role: Role,
    /// The carousel's season label he was hired in (`staff::season_label`):
    /// the season before his first for an offseason hire. Tenure counts
    /// from it.
    pub since: i32,
    /// The first season he coaches in the job (minor bug 33: a coach hired
    /// in February 2026 read "since 2025"); 0 in older saves.
    #[serde(default)]
    pub first: i32,
}

impl Job {
    /// The first season he coaches in the job, for the screens. Older saves
    /// fall back on the label: other leagues label by the season they play
    /// in, the rest by the season before an offseason hire.
    pub fn first_season(&self) -> i32 {
        if self.first > 0 {
            self.first
        } else if matches!(self.employer, Employer::Other(_)) {
            self.since
        } else {
            self.since + 1
        }
    }

    /// Which of his seasons in the job `season` is: 1 in his first. Read
    /// this, not `season - since`, while a season is being played: the
    /// label is the season before his first for an offseason hire, so the
    /// difference is already 1 in a first season.
    pub fn season_no(&self, season: i32) -> i32 {
        (season - self.first_season() + 1).max(1)
    }

    /// The seasons he has coached in the job, for the screens. `shown` is the
    /// newest season with a game played at his level (`World::season_shown`):
    /// the football year turns in February, so from then to the first game
    /// `World::year` is a season he hasn't coached yet.
    pub fn seasons_coached(&self, shown: i32) -> i32 {
        (shown - self.first_season() + 1).max(0)
    }
}

/// A junior post (C36): the first rung below the coaching staff, held by
/// real people with hidden ratings and a learning ceiling. A college
/// graduate assistant or analyst, an NFL quality-control coach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Post {
    GradAssistant,
    Analyst,
    QualityControl,
}

impl Post {
    pub fn name(self) -> &'static str {
        match self {
            Post::GradAssistant => "graduate assistant",
            Post::Analyst => "analyst",
            Post::QualityControl => "quality-control coach",
        }
    }
}

/// A junior post a coach holds or held (C36): the room he works with, and
/// the season it ended (None while he holds it).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Junior {
    pub employer: Employer,
    pub post: Post,
    pub group: Group,
    pub since: i32,
    pub until: Option<i32>,
}

/// How big a television or radio job a coach out of football can get, by his
/// name (`staff::roads`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Desk {
    National,
    Conference,
    Local,
}

/// What a coach with no job does instead of looking for one
/// (`staff::roads`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Road {
    Television(Desk),
    /// A year away from football.
    YearOut,
    /// Yours only: an AI coach who retires leaves the game's working coaches
    /// for good (`Coach::retired`), you can come back.
    Retired,
    /// A high school coach who gave up the football part of his job and
    /// teaches on (`staff::teachers`).
    Teaching,
}

/// The road a coach out of work is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Away {
    pub road: Road,
    pub since: crate::calendar::Date,
    /// The hiring cycle (`staff::cycle_year`) from which he takes calls again.
    pub back: i32,
}

/// One finished job, for the coach's record.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Stint {
    pub employer: Employer,
    pub role: Role,
    pub from: i32,
    pub to: i32,
    pub wins: u32,
    pub losses: u32,
    pub titles: u32,
    /// Why it ended, in plain words.
    #[serde(deserialize_with = "crate::save::leaked")]
    pub ended: crate::save::Text,
}

/// What schools can see of his teaching at one position group (note 15B):
/// how his players grew against others at their level and age, and how many
/// moved up (college offers, honors, the draft). Old seasons fade.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UnitRecord {
    pub growth: f64,
    pub seasons: f64,
    pub moved_up: f64,
}

impl UnitRecord {
    /// Rating points per player-season above the norm, shrunk toward zero
    /// when he has coached few players there.
    pub fn growth_read(&self) -> f64 {
        self.growth / (self.seasons + 8.0)
    }

    pub fn fade(&mut self, k: f64) {
        self.growth *= k;
        self.seasons *= k;
        self.moved_up *= k;
    }
}

/// A coach. His working part (`Work`: ability, personality, ties, units,
/// systems, contract and the rest a coach in the game uses) is read and
/// written as his own fields through `Deref` (`c.ability`). A retired coach
/// never comes back (memory diet item 9), so his working part is dropped
/// at the year's cleanup and on load (`Coach::retire_work`); what his page,
/// the Hall, the trees and the stories read stays here. World files hold
/// every field flat, by name, as before (`coach_form.rs`).
#[derive(Clone, Debug)]
pub struct Coach {
    pub id: usize,
    pub name: String,
    pub ethnicity: Ethnicity,
    pub age: u32,
    /// His date of birth (A1): the age the game shows counts from it.
    pub born: crate::calendar::Date,
    /// His standing in the trade, 1-20 (C10): what owners, general
    /// managers, big programs' athletic directors and other coaches think
    /// of his coaching, on one scale for every level. Work below FBS shows
    /// in it only in part (`Seen`): a state title coach is the best in his
    /// state, not in the game (coach standing reads the résumé, 2026-12-09).
    /// A reader below FBS sees his own level's view of him
    /// (`staff::standing_by`).
    pub reputation: f64,
    /// The head coach he learned under longest: his coaching tree.
    pub mentor: Option<usize>,
    pub ex_pro: bool,
    pub job: Option<Job>,
    pub history: Vec<Stint>,
    /// Current stint record.
    pub wins: u32,
    pub losses: u32,
    pub titles: u32,
    /// State or conference or national titles across his career.
    pub career_titles: u32,
    pub retired: bool,
    /// The group he came up coaching (a DB coach, an offensive line coach):
    /// public, part of his story.
    pub came_up: Group,
    /// Hidden: the state he calls home, where his family roots are (11.13).
    /// Set with his first job.
    pub(crate) home_state: Option<usize>,
    /// The last season an NCAA show-cause order keeps him out of college
    /// coaching (dynasty item 11.6).
    pub show_cause: Option<i32>,
    /// What he played and how good he was (C11); None if he never played
    /// past high school.
    pub played: Option<super::former::Played>,
    /// His name (C10), 1-20: what fans, boosters, recruits and small
    /// schools know of him. `reputation` is his standing: what owners,
    /// general managers, big programs' athletic directors and other coaches
    /// think of his coaching. 0 in a world written before the split.
    pub renown: f64,
    /// The part of his name that comes from his playing days, fading.
    pub fame: f64,
    /// His junior post (C36): a graduate assistant, analyst or
    /// quality-control coach, held now (`until` None) or before his first
    /// full-time job.
    pub junior: Option<Junior>,
    /// Hidden. The game shows reputation, never this. Kept after he
    /// retires: his bonds with his old players and his voice in the
    /// stories read it, with his personality.
    pub(crate) skill: Skill,
    /// The circle he knows in football, 1-20: coaches, scouts and programs
    /// who take his call and see his players (1.5). It comes with years in
    /// the game, like a reputation; it is no attribute. Hidden.
    pub(crate) contacts: f64,
    pub personality: CoachPersonality,
    /// His working part; None only for a retired coach (memory diet item 9).
    pub(crate) work: Option<Box<Work>>,
}

/// What a coach in the game works with (memory diet item 9): read and
/// written as the coach's own fields (`c.ties`). Dropped once he retires.
#[derive(Clone, Debug)]
pub struct Work {
    /// How far his ability can still grow (hidden), 1-20.
    pub(crate) learning_ceiling: f64,
    /// Results against expectation, most recent last (+1 = a season one win-share above).
    pub recent: Vec<f64>,
    /// The year a school gave him a "prove it" extension instead of firing him (note 1).
    pub prove_it: Option<i32>,
    /// Recruiting ties to high schools, 0-1, built from impact players he
    /// coached. They travel with him from job to job (note 4).
    pub ties: HashMap<usize, f64>,
    /// His visible teaching record by group.
    pub units: [UnitRecord; GROUP_COUNT],
    /// Hidden, 1-20: how soon he takes his starters out of a decided game
    /// (dynasty item 3). Not part of his reputation.
    pub(crate) sportsmanship: f64,
    /// Hidden: the age his sharpness starts to fade, and how fast (11.14).
    pub(crate) decline_from: f64,
    pub(crate) decline_rate: f64,
    /// A college head coach's contract (trial 4 topic 4).
    pub contract: Option<Contract>,
    /// Hidden: what he knows of each system (S1-S4).
    pub(crate) systems: super::systems::Systems,
    /// Buzz from his units' numbers (world item 5), fading by half a season.
    pub stat_buzz: f64,
    /// The style set in his coach profile (the user's coach); AI coaches
    /// leave it empty and coach to the style their nature gives them.
    pub style_set: Option<crate::tendencies::Style>,
    /// The average discipline of the head coaches at his level, less the
    /// middle (`set_freedom_norms`): freedom is read against it.
    pub freedom_norm: f64,
    /// Your own coach's four extra ratings; None for every AI coach.
    pub(crate) yours: Option<Yours>,
    /// An AI head coach's or coordinator's stress on your rules (coach
    /// life lane CL7); unset for everyone else (yours is your life's,
    /// `you.rs`).
    pub strain: crate::world::folk::coach_life::Strain,
    /// Out of a job by choice for now: on television, a year out, retired
    /// (yours). None while he works or looks for work.
    pub away: Option<Away>,
    /// An AI head coach's own play calling in the job he holds: the side he
    /// calls himself, if any (`staff::calls`).
    pub calls: super::staff::calls::Calls,
}

impl Default for Work {
    fn default() -> Work {
        Work {
            learning_ceiling: 0.0,
            recent: Vec::new(),
            prove_it: None,
            ties: HashMap::new(),
            units: [UnitRecord::default(); GROUP_COUNT],
            sportsmanship: 0.0,
            decline_from: 0.0,
            decline_rate: 0.0,
            contract: None,
            systems: Default::default(),
            stat_buzz: 0.0,
            style_set: None,
            freedom_norm: 0.0,
            yours: None,
            strain: Default::default(),
            away: None,
            calls: Default::default(),
        }
    }
}

/// The blank working part a retired coach reads (made once).
pub(super) fn blank_work() -> &'static Work {
    static BLANK: std::sync::LazyLock<Work> = std::sync::LazyLock::new(Work::default);
    &BLANK
}

impl std::ops::Deref for Coach {
    type Target = Work;
    #[inline]
    fn deref(&self) -> &Work {
        match &self.work {
            Some(w) => w,
            None => {
                super::stored::tripwire("read of a retired coach's working part");
                blank_work()
            }
        }
    }
}

impl std::ops::DerefMut for Coach {
    #[inline]
    fn deref_mut(&mut self) -> &mut Work {
        if self.work.is_none() {
            super::stored::tripwire("write to a retired coach's working part");
        }
        self.work.get_or_insert_with(Box::default)
    }
}

/// A coach's deal, head coach or assistant (`staff::deals`, the one pay
/// store): the last season it covers, what it pays a year in the
/// dollars of the year it was struck, the share of the unpaid rest he is owed if he's fired, the share of it
/// he owes if he leaves early for another job, and whether a new job's pay
/// comes off what he is owed.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Contract {
    pub through: i32,
    pub salary: f64,
    pub buyout_share: f64,
    #[serde(default)]
    pub exit_share: f64,
    #[serde(default = "with_offset")]
    pub offset: bool,
}

impl Contract {
    /// A plain deal: no exit money, with an offset.
    pub fn new(through: i32, salary: f64, buyout_share: f64) -> Contract {
        Contract { through, salary, buyout_share, exit_share: 0.0, offset: true }
    }
}

/// Deals written before offsets were kept had one (`deals::carry_over`
/// gives the head coaches' theirs).
fn with_offset() -> bool {
    true
}

impl Coach {
    /// His deal, if he has one.
    pub fn deal(&self) -> Option<&Contract> {
        self.work.as_ref()?.contract.as_ref()
    }
}

/// How the trade sees a coach's work at a level (coach standing reads the
/// résumé, Cain 2026-12-09): `typical` is the level's typical coach on the
/// standing scale, `shows` the share of a man's standing above or below
/// him that reaches the trade's one scale. Owners, general managers, big
/// programs' athletic directors and other coaches see FBS and NFL work in
/// full and work below it in part, so a state title coach is the best in
/// his state, not in the game: before, standing followed each level's own
/// results on one scale, and a high school coach with state titles read
/// "one of the best in the game" without a college game behind him
/// (proposed, not confirmed: FBS and the NFL 1, FCS and the other leagues
/// 0.7, small colleges 0.45, high schools 0.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub typical: f64,
    pub shows: f64,
}

impl Seen {
    /// The trade's own field: FBS and the NFL, seen in full.
    pub const TOP: Seen = Seen { typical: 12.0, shows: 1.0 };

    /// A standing as his own level reads it (1-20 there), put on the
    /// trade's scale.
    pub fn up(self, local: f64) -> f64 {
        if self.shows >= 1.0 { local } else { self.typical + self.shows * (clamp(local, 1.0, 20.0) - self.typical) }
    }

    /// The trade's standing as his own level reads it.
    pub fn local(self, standing: f64) -> f64 {
        self.read_by(standing, 0.0)
    }

    /// The trade's standing as a reader at a level that shows `reader`
    /// sees him: in full when the reader stands where he earned it or
    /// above, and from his own level's view as far as the reader stands
    /// below it (a high school athletic director reads a high school coach
    /// as high schools do, an FBS coordinator as the trade does).
    pub fn read_by(self, standing: f64, reader: f64) -> f64 {
        let k = reader.max(self.shows);
        if k >= 1.0 { standing } else { clamp(self.typical + (standing - self.typical) / k, 1.0, 20.0) }
    }
}

/// How the trade sees work at a level (`Seen`).
pub fn seen_at(tier: CoachTier) -> Seen {
    let shows = match tier {
        CoachTier::Nfl | CoachTier::Fbs => 1.0,
        CoachTier::Fcs => 0.7,
        CoachTier::SmallCollege => 0.45,
        CoachTier::HighSchool => 0.3,
    };
    Seen { typical: level_ability(tier).0, shows }
}

/// Typical ability by level: (mean, spread).
pub fn level_ability(level: CoachTier) -> (f64, f64) {
    match level {
        CoachTier::HighSchool => (8.0, 2.6),
        CoachTier::SmallCollege => (9.5, 2.3),
        CoachTier::Fcs => (10.5, 2.2),
        CoachTier::Fbs => (12.0, 2.3),
        CoachTier::Nfl => (13.5, 2.0),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum CoachTier {
    HighSchool,
    SmallCollege,
    Fcs,
    Fbs,
    Nfl,
}

pub fn generate_coach(
    id: usize,
    name: String,
    ethnicity: Ethnicity,
    tier: CoachTier,
    age: u32,
    rng: &mut Rng,
) -> Coach {
    generate_coach_as(id, name, ethnicity, tier, age, None, rng)
}

/// The same, with whether he played in the NFL already known (a former
/// player of the world's own, C11).
pub fn generate_coach_as(
    id: usize,
    name: String,
    ethnicity: Ethnicity,
    tier: CoachTier,
    age: u32,
    pro: Option<bool>,
    rng: &mut Rng,
) -> Coach {
    let (mean, sd) = level_ability(tier);
    let core = rng.normal(mean, sd);
    let part = |rng: &mut Rng, spread: f64| clamp(core + rng.normal(0.0, spread), 1.0, 20.0);
    let mut teaching = [0.0; GROUP_COUNT];
    // Most coaches came up on one side of the ball and teach it better.
    let offense = rng.chance(0.5);
    for g in Group::ALL {
        let side = if g.offense() == offense { 1.0 } else { -1.0 };
        teaching[g as usize] = clamp(part(rng, 2.2) + side, 1.0, 20.0);
    }
    // He came up coaching his best group on his own side.
    let came_up = Group::ALL
        .iter()
        .copied()
        .filter(|g| g.offense() == offense && *g != Group::Specialists)
        .max_by(|a, b| teaching[*a as usize].same_cmp(&teaching[*b as usize]))
        .unwrap_or(Group::ALL[0]);
    let drawn = rng.chance(match tier {
        // About 130 of some 14,000 high school head coaches played in the
        // NFL (USA Today 2026; minor bug 242): 1% (proposed, not confirmed).
        CoachTier::HighSchool => 0.01,
        CoachTier::Nfl => 0.35,
        _ => 0.12,
    });
    let ex_pro = pro.unwrap_or(drawn);
    let mut ability = Ratings {
        teaching,
        scheme: part(rng, 2.0),
        game_management: part(rng, 2.0),
        motivation: part(rng, 2.5),
        discipline: part(rng, 2.5),
        recruiting: part(rng, 3.0),
        // Drawn between the two, below.
        relationships: 0.0,
    };
    let mut contacts = clamp(core - 1.0 + rng.normal(0.0, 3.0), 1.0, 20.0);
    ability.relationships = part(rng, 2.5);
    if ex_pro {
        // A former pro knows people and the game, but teaching is its own skill.
        contacts = clamp(contacts + rng.range(3.0, 6.0), 1.0, 20.0);
        for t in ability.teaching.iter_mut() {
            *t = clamp(*t - rng.range(0.0, 1.5), 1.0, 20.0);
        }
    }
    let personality = CoachPersonality {
        ambition: clamp(rng.normal(10.0, 3.5) + if ex_pro { 2.0 } else { 0.0 }, 1.0, 20.0),
        loyalty: clamp(rng.normal(10.0, 3.5), 1.0, 20.0),
        temper: clamp(rng.normal(10.0, 3.5), 1.0, 20.0),
    };
    let learning_ceiling = clamp(core + rng.normal(2.0, 2.0) - (age as f64 - 30.0).max(0.0) * 0.05, 1.0, 20.0);
    // Reputation starts near what he looks like on paper, with plenty of
    // error, as the trade sees work at his level (`Seen`).
    let local = ability.head_coach_value() + rng.normal(0.0, 2.0) + if ex_pro { 1.0 } else { 0.0 };
    let reputation = clamp(seen_at(tier).up(local), 1.0, 20.0);
    // Sharpness fades from the late 50s, earlier for some and later for
    // others, at his own pace (11.14; proposed, not confirmed: onset about
    // 59 give or take 3.5 years, 0.08-0.35 points a year to start).
    let decline_from = clamp(rng.normal(59.0, 3.5), 52.0, 68.0);
    let decline_rate = rng.range(0.08, 0.35);
    Coach {
        id,
        name,
        ethnicity,
        age,
        born: crate::calendar::born::UNKNOWN,
        reputation,
        mentor: None,
        ex_pro,
        job: None,
        history: Vec::new(),
        wins: 0,
        losses: 0,
        titles: 0,
        career_titles: 0,
        retired: false,
        came_up,
        home_state: None,
        show_cause: None,
        played: None,
        renown: 0.0,
        fame: 0.0,
        junior: None,
        contacts,
        skill: Skill::His(ability),
        personality,
        work: Some(Box::new(Work {
            learning_ceiling,
            recent: Vec::new(),
            prove_it: None,
            ties: HashMap::new(),
            units: [UnitRecord::default(); GROUP_COUNT],
            sportsmanship: 10.0,
            decline_from,
            decline_rate,
            contract: None,
            systems: Default::default(),
            stat_buzz: 0.0,
            style_set: None,
            freedom_norm: 0.0,
            yours: None,
            strain: Default::default(),
            away: None,
            calls: Default::default(),
        })),
    }
}

impl Coach {
    /// His ties to the high schools `at` picks, summed in the schools'
    /// order. A hash map walks its entries in a new order every run, and
    /// decimals added in another order can differ in the last bit: two men
    /// level on ties to an area (a coordinator and the position coach he
    /// shared every player with) then swapped places from run to run, and
    /// the same seed built another world.
    pub(crate) fn ties_at(&self, at: impl Fn(usize) -> bool) -> f64 {
        let mut ties: Vec<(usize, f64)> = self.ties.iter().map(|(&h, &t)| (h, t)).filter(|x| at(x.0)).collect();
        ties.sort_unstable_by_key(|x| x.0);
        ties.into_iter().map(|x| x.1).sum()
    }

    /// A retired coach never comes back: his working part goes (memory
    /// diet item 9). Called at the year's cleanup and on load. One who
    /// still holds an off-field post (`junior_now`) keeps it while he does.
    /// Whether his coaching days are over: an AI coach who retired, or you
    /// once you do (`Road::Retired`).
    pub fn done(&self) -> bool {
        self.retired || self.away.is_some_and(|a| a.road == Road::Retired)
    }

    /// Ends the road he took out of a job, if he is on one.
    pub(crate) fn end_road(&mut self) {
        if !self.retired && self.away.is_some() {
            self.away = None;
        }
    }

    pub(crate) fn retire_work(&mut self) {
        if self.retired && self.junior_now().is_none() && !super::stored::kept_whole("coaches") {
            self.work = None;
        }
    }

    /// Development quality he gives one position group, 1-20, as a head coach
    /// who also teaches it himself (high school) or with coordinators.
    pub(crate) fn teaching(&self, g: Group) -> f64 {
        self.measured().teaching[g as usize]
    }

    /// His ratings as the world's formulas read a coach. Yours come from
    /// your ten (`Ratings::of`), which the screens show as they are.
    pub(crate) fn measured(&self) -> Ratings {
        match &self.skill {
            Skill::His(r) => *r,
            Skill::Yours(ten) => Ratings::of(ten, self.came_up),
        }
    }

    /// Your ten attributes; no other coach has them.
    pub(crate) fn ten(&self) -> Option<&Ability> {
        match &self.skill {
            Skill::Yours(ten) => Some(ten),
            Skill::His(_) => None,
        }
    }

    pub(crate) fn ten_mut(&mut self) -> Option<&mut Ability> {
        match &mut self.skill {
            Skill::Yours(ten) => Some(ten),
            Skill::His(_) => None,
        }
    }

    /// Another coach's ratings, to change them; None for yours.
    pub(crate) fn ratings_mut(&mut self) -> Option<&mut Ratings> {
        self.skill.his()
    }

    /// Another coach teaches this room this well.
    pub(crate) fn set_teaching(&mut self, g: Group, v: f64) {
        if let Some(r) = self.ratings_mut() {
            r.teaching[g as usize] = v;
        }
    }

    /// How fast he wins a recruit over on his own: his recruiting; yours is
    /// your Relationships.
    pub(crate) fn wins_over(&self) -> f64 {
        match &self.skill {
            Skill::His(r) => r.recruiting,
            Skill::Yours(_) => self.measured().relationships,
        }
    }

    /// His eye for what a recruit weighs and wants to hear: his recruiting;
    /// yours is your Evaluation.
    pub(crate) fn recruit_eye(&self) -> f64 {
        match &self.skill {
            Skill::His(r) => r.recruiting,
            Skill::Yours(_) => self.evaluation(),
        }
    }

    /// Overall coaching strength as a head coach would show it on Saturdays.
    pub fn head_coach_value(&self) -> f64 {
        match &self.skill {
            Skill::His(r) => r.head_coach_value(),
            Skill::Yours(ten) => ten.measured().head_coach_value(),
        }
    }

    /// Whether he is the user's own coach.
    pub fn is_yours(&self) -> bool {
        self.yours.is_some()
    }

    /// Hidden, 1-20 (C38): how fast he learns a group he didn't come up
    /// in, and how willing he is to take a job outside it. Keyed by the
    /// coach, so no draw moves (spread like his personality; proposed, not
    /// confirmed).
    pub fn adaptability(&self) -> f64 {
        let k = self.name.bytes().fold(0xADA9_7AB1u64, |h, b| h.rotate_left(5) ^ b as u64);
        clamp(10.0 + 3.5 * super::season::key_normal(k ^ 0xADA7, self.id as u64), 1.0, 20.0)
    }

    /// His play calling, 1-20: your own coach's Scheme, an AI coach's from
    /// his scheme and game management (`world/season.rs`, `coach_caller`).
    pub fn calling(&self) -> f64 {
        match &self.skill {
            Skill::Yours(ten) => ten.measured().calling(),
            Skill::His(r) => 0.6 * r.scheme + 0.4 * r.game_management,
        }
    }

    /// The junior post he holds now (C36).
    pub fn junior_now(&self) -> Option<Junior> {
        self.junior.filter(|j| j.until.is_none())
    }

    /// His hidden learning ceiling, for your read of his potential (C35)
    /// and debug tooling; never shown as a number.
    pub fn ceiling(&self) -> f64 {
        self.learning_ceiling
    }

    /// What he knows of each system, 0-1 (hidden: screens show it in
    /// words through your staff's read, never as a number).
    pub fn system_know(&self) -> super::systems::PerSystem {
        self.systems.know
    }

    /// His eye for players (section 7, topic 14): how well he judges a
    /// recruit, 1-20 (hidden). Keyed by the coach, so no draw moves; it
    /// leans on his recruiting and his teaching (proposed, not confirmed).
    pub fn evaluation(&self) -> f64 {
        let a = match &self.skill {
            Skill::Yours(ten) => return ten.measured().evaluation,
            Skill::His(r) => r,
        };
        let teach = a.taught();
        let own = super::season::key_normal(0xE7A1, self.id as u64);
        crate::rng::clamp(10.0 + 0.3 * (a.recruiting - 10.0) + 0.3 * (teach - 10.0) + 3.0 * own, 1.0, 20.0)
    }

    /// His Negotiation, 1-20 (delegation step 4): how well he bargains over
    /// a player's money. Your own coach's is his built attribute; anyone
    /// else's is an ordinary rating beside the ones every coach has, never
    /// one of the ten: it leans on his recruiting and how he gets on with
    /// people, and the rest is his own. Keyed by the coach, so no draw moves
    /// and nothing is stored; the sizes are proposed, not confirmed.
    pub fn negotiation(&self) -> f64 {
        let a = match &self.skill {
            Skill::Yours(ten) => return ten.negotiation,
            Skill::His(r) => r,
        };
        let own = super::season::key_normal(0xDEA1_4A6D, self.id as u64);
        crate::rng::clamp(10.0 + 0.35 * (a.recruiting - 10.0) + 0.25 * (a.relationships - 10.0) + 3.0 * own, 1.0, 20.0)
    }

    /// His coaching style (tendencies, "Your coaching style"). An AI coach's
    /// comes from his personality and ability, so programs get identities:
    /// risk is the aggressiveness his play calling already uses (ambition),
    /// structure his discipline, physical his temper, and the rest his own
    /// lean (proposed, not confirmed). Never drawn from a stream, so no
    /// other draw moves.
    pub fn style(&self) -> crate::tendencies::Style {
        if let Some(s) = self.style_set {
            return s;
        }
        let id = self.id as u64;
        let n = |k: u64| super::season::key_normal(k, id);
        crate::tendencies::Style {
            risk: self.personality.ambition,
            // Read against the head coaches at his level (trial 8 finding
            // 4: top jobs go to disciplined coaches, so nearly every FBS and
            // NFL staff gave little freedom, about 6).
            freedom: clamp(21.0 - self.measured().discipline + self.freedom_norm + 1.5 * n(0xF4EE), 1.0, 20.0),
            physical: clamp(10.5 + 0.4 * (self.personality.temper - 10.0) + 2.5 * n(0x9A11), 1.0, 20.0),
            ball_hunting: clamp(10.5 + 3.0 * n(0xBA11), 1.0, 20.0),
            mould: clamp(10.5 - 0.25 * (self.measured().relationships - 10.0) + 2.5 * n(0x40D1), 1.0, 20.0),
        }
    }

    /// The level of the job he holds, if any.
    pub fn job_level(&self, programs: &[super::program::Program]) -> Option<crate::player::Level> {
        use crate::player::Level;
        self.job.map(|j| match j.employer {
            Employer::HighSchool(_) => Level::HS,
            Employer::College(p) => super::division_level(programs[p].division),
            Employer::Nfl(_) | Employer::Other(_) => Level::NFL,
        })
    }

    /// One year of a coach's career: young coaches learn fast; old ones fall
    /// behind on schemes and lose sharpness. Working under a better head coach
    /// rubs off (his tree).
    /// His age on a day, from his date of birth (A1).
    pub fn age_on(&self, d: crate::calendar::Date) -> u32 {
        crate::calendar::born::age_or(self.born, d, self.age)
    }

    /// How fast each ability part grows in his job (C59, C61), in the
    /// order they grow (`age_one_year`): teaching by group, then scheme, game
    /// management, motivation, discipline, recruiting, network,
    /// relationships. A position coach learns his own group at full pace
    /// and the others at a third; a coordinator every group on his side,
    /// the group he coaches himself half again faster (C60), the other side
    /// a third; a head coach two thirds everywhere. Adaptability (C38)
    /// speeds a group he didn't come up in: ×0.6 at 1 to ×1.4 at 20.
    /// Scheme and game management grow at full pace for coordinators and
    /// head coaches (an analyst's scheme too), half for the rest; recruiting
    /// at full pace for anyone with a recruiting area (a college staff), a
    /// third elsewhere. Out of work, a third (proposed, not confirmed: the
    /// out-of-work, junior and recruiting paces).
    pub(crate) fn pace(&self) -> [f64; GROUP_COUNT + 7] {
        let mut p = [1.0; GROUP_COUNT + 7];
        let third = 1.0 / 3.0;
        let job = self
            .job
            .map(|j| (j.employer, Some(j.role), None))
            .or_else(|| self.junior_now().map(|j| (j.employer, Some(Role::PositionCoach(j.group)), Some(j.post))));
        let adapt = 0.6 + 0.8 * (self.adaptability() - 1.0) / 19.0;
        let up = self.came_up;
        for g in Group::ALL {
            let base = match job.and_then(|x| x.1) {
                None => third,
                Some(Role::HeadCoach) => 2.0 / 3.0,
                Some(Role::PositionCoach(own)) => {
                    if g == own {
                        1.0
                    } else {
                        third
                    }
                }
                Some(r @ (Role::OffensiveCoordinator | Role::DefensiveCoordinator)) => {
                    let off = r == Role::OffensiveCoordinator;
                    if g == up && g.offense() == off {
                        1.5
                    } else if g.offense() == off && g != Group::Specialists {
                        1.0
                    } else {
                        third
                    }
                }
            };
            p[g as usize] = base * if g == up { 1.0 } else { adapt };
        }
        let big = matches!(
            job.and_then(|x| x.1),
            Some(Role::HeadCoach | Role::OffensiveCoordinator | Role::DefensiveCoordinator)
        );
        let analyst = matches!(job.and_then(|x| x.2), Some(Post::Analyst | Post::QualityControl));
        let n = GROUP_COUNT;
        p[n] = if big || analyst { 1.0 } else { 0.5 };
        p[n + 1] = if big { 1.0 } else { 0.5 };
        p[n + 4] = if matches!(job.map(|x| x.0), Some(Employer::College(_))) { 1.0 } else { third };
        p
    }

    /// `mentor`: the head coach he works under, with his contacts.
    pub fn age_one_year(&mut self, mentor: Option<(&Ratings, f64)>, rng: &mut Rng) {
        self.age += 1;
        let age = self.age as f64;
        // Learning stops in the late 50s; what comes after is decline, below.
        let learn = if age < 35.0 {
            0.45
        } else if age < 48.0 {
            0.2
        } else if age < 58.0 {
            0.05
        } else {
            0.0
        };
        let ceiling = self.learning_ceiling;
        let pace = self.pace();
        // What he does is what he learns; you learn week by week from what
        // you do (`ten::growth`).
        if let Skill::His(a) = &mut self.skill {
            let mut learns = |k: usize, v: &mut f64| {
                let room = (ceiling - *v).max(0.0);
                *v = clamp(*v + pace[k] * learn * (room / 6.0).min(1.0) + rng.normal(0.0, 0.15), 1.0, 20.0);
            };
            for (k, v) in a.teaching.iter_mut().enumerate() {
                learns(k, v);
            }
            let n = GROUP_COUNT;
            learns(n, &mut a.scheme);
            learns(n + 1, &mut a.game_management);
            learns(n + 2, &mut a.motivation);
            learns(n + 3, &mut a.discipline);
            learns(n + 4, &mut a.recruiting);
            learns(n + 5, &mut self.contacts);
            learns(n + 6, &mut a.relationships);
        }
        // Age takes the edge off every coach, at his ceiling or not (11.14):
        // the energy for the road and for teenagers goes first, then the
        // sideline sharpness; what he knows about teaching holds longest, and
        // his network stays. It speeds up a little each year (proposed, not
        // confirmed: weights 1.2 recruiting, 1.0 motivation, 0.8 game
        // management, 0.6 relationships, 0.5 discipline, 0.4 teaching; +15% a year).
        let past = age - self.decline_from;
        if past > 0.0 {
            let d = self.decline_rate * (1.0 + 0.15 * past);
            match &mut self.skill {
                Skill::His(a) => {
                    for (v, k) in [
                        (&mut a.recruiting, 1.2),
                        (&mut a.motivation, 1.0),
                        (&mut a.game_management, 0.8),
                        (&mut a.relationships, 0.6),
                        (&mut a.discipline, 0.5),
                    ] {
                        *v = clamp(*v - k * d, 1.0, 20.0);
                    }
                    for t in a.teaching.iter_mut() {
                        *t = clamp(*t - 0.4 * d, 1.0, 20.0);
                    }
                }
                Skill::Yours(ten) => ten.ages(d),
            }
        }
        if age >= 58.0 {
            // Schemes move on; an old coach who doesn't adapt falls behind.
            let lost = rng.range(0.1, 0.5);
            match &mut self.skill {
                Skill::His(a) => a.scheme = clamp(a.scheme - lost, 1.0, 20.0),
                Skill::Yours(ten) => ten.set(super::ten::Attr::Scheme, ten.scheme - lost),
            }
        }
        if let Some((m, contacts)) = mentor {
            // Picks up part of his head coach's skills and network: noteworthy, not a driver.
            if let Skill::His(a) = &mut self.skill {
                for (mine, theirs) in a.teaching.iter_mut().zip(m.teaching) {
                    if theirs > *mine {
                        *mine += 0.06 * (theirs - *mine);
                    }
                }
                if m.scheme > a.scheme {
                    a.scheme += 0.06 * (m.scheme - a.scheme);
                }
            }
            if contacts > self.contacts {
                self.contacts += 0.06 * (contacts - self.contacts);
            }
        }
        // Each season in a job widens his network a little.
        if self.job.is_some() {
            self.contacts = clamp(self.contacts + 0.08, 1.0, 20.0);
        }
    }

    /// Updates reputation after a season.
    ///
    /// `vs_expectation`: wins above what his roster should have won, as a share
    /// of the season (about -0.4 to +0.4). `title`: a state, conference or
    /// national title. `locker_room`: incidents and bad signings this year, 0-1.
    ///
    /// Reputation catches up with what results show over about three seasons;
    /// big results give a massive boost (Cignetti at JMU); a bad locker room
    /// and bad signings chip at it slowly. Assistants move at half speed.
    /// `stage`: how big the program is at its level, 0-1. A title at a big
    /// program moves a reputation more, and the top of the scale is hard to reach.
    /// `seen`: how the trade sees work at his level (`Seen`).
    pub fn update_reputation(
        &mut self,
        vs_expectation: f64,
        title: TitleKind,
        locker_room: f64,
        head: bool,
        stage: f64,
        seen: Seen,
    ) {
        self.season_reputation(vs_expectation, locker_room, head, seen);
        self.title_reputation(title, head, stage, seen);
    }

    /// The season's record against expectation and the locker room, judged
    /// when the regular season ends (section 4: firings come before the
    /// title games). `seen`: how the trade sees work at the level he
    /// coached it (`Seen`): what his results say he is there moves his
    /// standing only as far as the trade sees that level.
    pub fn season_reputation(&mut self, vs_expectation: f64, locker_room: f64, head: bool, seen: Seen) {
        self.recent.push(vs_expectation);
        if self.recent.len() > 6 {
            self.recent.remove(0);
        }
        let speed = if head { 1.0 } else { 0.5 };
        // What the results say he is.
        let shown = seen.up(self.head_coach_value() + 12.0 * vs_expectation);
        self.reputation += speed * 0.3 * (shown - self.reputation);
        self.reputation -= speed * 0.6 * locker_room * seen.shows;
        self.reputation = clamp(self.reputation, 1.0, 20.0);
        // His name (C10) follows what he did as a player, fading, or what
        // his coaching shows where he coaches, whichever is bigger: a head
        // coach's work is seen more than an assistant's (proposed, not
        // confirmed: 0.75 and 0.5 of his standing, the roads' agreed name
        // and standing pairs).
        self.fame *= 0.99;
        let shown_name = if head { 0.75 } else { 0.5 } * seen.local(self.reputation);
        let target = self.fame.max(shown_name);
        let now = self.name_value();
        self.renown = clamp(now + speed * 0.3 * (target - now), 1.0, 20.0);
    }

    /// An off-field coach's season (C36; minor bug 252): a graduate
    /// assistant, analyst or quality-control coach is part of his staff's
    /// year, so its form counts in his buzz and his standing moves toward
    /// what his work shows at an assistant's pace (proposed, not
    /// confirmed). Before, a junior's standing stayed at his first day's for
    /// as long as he held the post.
    pub fn junior_reputation(&mut self, vs_expectation: f64, seen: Seen) {
        self.recent.push(vs_expectation);
        if self.recent.len() > 6 {
            self.recent.remove(0);
        }
        let shown = seen.up(self.head_coach_value() + 12.0 * vs_expectation);
        self.reputation = clamp(self.reputation + 0.5 * 0.3 * (shown - self.reputation), 1.0, 20.0);
    }

    /// His name (C10), 1-20.
    pub fn name_value(&self) -> f64 {
        if self.renown > 0.0 { self.renown } else { clamp(self.fame.max(0.5 * self.reputation), 1.0, 20.0) }
    }

    /// A famous name's pull on recruits (C8), in recruiting points: about 3
    /// for a star, half that for a Pro Bowler, nothing for a name nobody
    /// knows, read from his name (Deion Sanders flipped Travis Hunter, the No. 1 recruit, to
    /// Jackson State in 2021). Full through his first two seasons in the
    /// job, half in the third, gone by the fourth unless he wins (his last
    /// season above what was expected of him).
    pub fn name_pull(&self, season: i32) -> f64 {
        // His name from his playing days (C10: a star 17, a Pro Bowler 14,
        // a starter 11), fading a little each year.
        let base = ((self.fame - 11.0) / 2.0).clamp(0.0, 3.0);
        if base <= 0.0 {
            return 0.0;
        }
        let years = self.job.map_or(0, |j| season - j.since);
        let fade = match years {
            ..=1 => 1.0,
            2 => 0.5,
            _ => 0.0,
        };
        let winning = self.recent.last().is_some_and(|&r| r > 0.0);
        base * if winning { 1.0 } else { fade }
    }

    /// A title's boost, when it is won.
    ///
    /// His standing gains by how far his team beat what its roster should
    /// have won that season (program fortunes item 7, Cain 2026-11-24): the
    /// season's result against expectation, already in `recent` when the
    /// title comes (the regular season is judged first). A title with the
    /// most talented roster, won about as expected, gains half the full
    /// boost; one won 1.5 wins a 12-game season above the roster gains it
    /// all, 3 wins above half as much again (proposed, not confirmed:
    /// 0.5 + 4 times the share, 0.25 to 1.5). The size of the stage moves
    /// his name, not his standing. A title below FBS moves it as far as
    /// the trade sees that level (`Seen`), and the room left at the top is
    /// read at his own level.
    pub fn title_reputation(&mut self, title: TitleKind, head: bool, stage: f64, seen: Seen) {
        let speed = if head { 1.0 } else { 0.5 };
        let headroom = if seen.shows >= 1.0 {
            ((20.0 - self.reputation) / 8.0).min(1.0)
        } else {
            ((20.0 - seen.local(self.reputation)) / 8.0).clamp(0.0, 1.0)
        };
        let above = self.recent.last().copied().unwrap_or(0.0);
        self.reputation += seen.shows
            * speed
            * headroom
            * title_above(above)
            * match title {
                TitleKind::None => 0.0,
                TitleKind::Conference => 3.0,
                TitleKind::State => 3.0,
                TitleKind::National => 5.0,
            };
        self.reputation = clamp(self.reputation, 1.0, 20.0);
        // A title makes a name as much as a standing (proposed, not
        // confirmed: the same boost).
        let name = self.name_value();
        let room = ((20.0 - name) / 8.0).min(1.0);
        let boost = match title {
            TitleKind::None => 0.0,
            TitleKind::Conference | TitleKind::State => 3.0,
            TitleKind::National => 5.0,
        };
        self.renown = clamp(name + speed * room * (0.5 + 0.5 * stage.clamp(0.0, 1.0)) * boost, 1.0, 20.0);
    }

    /// What an award adds when it is named (`prizes`): the vote's own weight
    /// on his standing, as far as the trade sees his level, and on his name
    /// at the size of his stage, both with the room left at the top that a
    /// title leaves. An assistant's award is his own, so it counts in full.
    /// The standing settles back to his results over about three seasons,
    /// as it does after a title; the name stays (proposed, not confirmed).
    pub fn award_reputation(&mut self, worth: f64, stage: f64, seen: Seen) {
        let headroom = ((20.0 - seen.local(self.reputation)) / 8.0).clamp(0.0, 1.0);
        self.reputation = clamp(self.reputation + seen.shows * headroom * worth, 1.0, 20.0);
        let name = self.name_value();
        let room = ((20.0 - name) / 8.0).min(1.0);
        self.renown = clamp(name + seen.shows * room * (0.5 + 0.5 * stage.clamp(0.0, 1.0)) * worth, 1.0, 20.0);
    }

    /// His results against expectation in his last three seasons, the newest
    /// first: +1 is a season's worth of wins above what his rosters should
    /// have won. Whatever the job and however long ago: a search reads them
    /// by both (`staff::lately`).
    pub fn last_three(&self) -> [f64; 3] {
        let mut r = self.recent.iter().rev().copied();
        std::array::from_fn(|_| r.next().unwrap_or(0.0))
    }

    /// What a hiring committee sees: reputation, bent by recency bias. The last
    /// season counts double and the one before it once; anything older is forgotten.
    pub fn hiring_buzz(&self) -> f64 {
        self.hiring_buzz_for(0.0)
    }

    /// The same for a search that reads his name as well as his standing
    /// (C10): `name` is the name's share, 0-1.
    pub fn hiring_buzz_for(&self, name: f64) -> f64 {
        self.hiring_buzz_seen(name, self.reputation, 1.0, self.last_three())
    }

    /// The same as a search at some level reads him (coach standing reads
    /// the résumé): `standing` as that search sees it (`staff::standing_by`)
    /// and `form`, the share of his last seasons' form and his units'
    /// numbers it sees, 0-1 (his last level's `Seen` against the
    /// search's own: a great year at a high school reaches an FBS search
    /// at three tenths, proposed, not confirmed). `lately` is his results in
    /// the last seasons as the search counts them (`staff::lately`), the
    /// newest first.
    pub fn hiring_buzz_seen(&self, name: f64, standing: f64, form: f64, lately: [f64; 3]) -> f64 {
        let [last, before, _] = lately;
        let base = (1.0 - name) * standing + name * self.name_value();
        if form >= 1.0 {
            base + 10.0 * last + 4.0 * before + self.stat_buzz
        } else {
            base + form * (10.0 * last + 4.0 * before + self.stat_buzz)
        }
    }
}

/// A title's share of its full boost to a coach's standing, from the
/// season's result against expectation (program fortunes item 7; proposed,
/// not confirmed: 0.5 at expectation, 4 per share, 0.25 to 1.5).
pub fn title_above(vs_expectation: f64) -> f64 {
    clamp(0.5 + 4.0 * vs_expectation, 0.25, 1.5)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TitleKind {
    None,
    State,
    Conference,
    National,
}

/// What a school wants from a hire, 0-1 weights (1.5, topic 3). Small schools pay
/// for network because it gets their kids seen; powerhouses are their own
/// exposure and pay for teaching and scheme.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct HiringNeeds {
    pub network: f64,
    pub teaching: f64,
    pub recruiting: f64,
    /// How much the search reads his name rather than his standing (C10).
    #[serde(default)]
    pub name: f64,
}

pub fn hiring_needs(prestige: f64, is_high_school: bool) -> HiringNeeds {
    let p = clamp(prestige, 0.0, 1.0);
    if is_high_school {
        HiringNeeds { network: 0.6 * (1.0 - p) + 0.05, teaching: 0.3 + 0.6 * p, recruiting: 0.0, name: 0.0 }
    } else {
        HiringNeeds { network: 0.25 * (1.0 - p), teaching: 0.35 + 0.25 * p, recruiting: 0.4 - 0.1 * p, name: 0.0 }
    }
}

/// How a search committee scores a candidate. They see reputation (with recency
/// bias) and rough reads of his parts; an ex-pro's name opens doors at small schools.
/// `buzz`: his standing and form as the search's level sees them
/// (`Coach::hiring_buzz_seen`).
pub fn candidate_score(c: &Coach, buzz: f64, needs: HiringNeeds, rng: &mut Rng) -> f64 {
    let a = c.measured();
    let teach = a.taught();
    let read = |v: f64, rng: &mut Rng| v + rng.normal(0.0, 2.5);
    buzz + needs.network * (read(c.contacts, rng) - 10.0) * 1.2
        + needs.teaching * (read(teach, rng) - 10.0) * 0.6
        + needs.recruiting * (read(a.recruiting, rng) - 10.0) * 0.6
        + if c.ex_pro { 2.0 * needs.network } else { 0.0 }
        + rng.normal(0.0, 1.0)
}

/// Each coach's freedom is read against the head coaches at his level: the
/// level's average discipline less the middle, so each level has strict and
/// free staffs around the middle (trial 8 finding 4).
pub fn set_freedom_norms(w: &mut super::World) {
    let mut sum = [0.0f64; 5];
    let mut n = [0.0f64; 5];
    use crate::player::Level;
    let idx = |l: Level| match l {
        Level::HS => 0,
        Level::FBS => 1,
        Level::FCS => 2,
        Level::SmallCollege => 3,
        Level::NFL => 4,
    };
    for c in &w.coaches {
        if let (Some(j), Some(l)) = (c.job, c.job_level(&w.programs))
            && j.role == Role::HeadCoach
            && !c.retired
        {
            sum[idx(l)] += c.measured().discipline;
            n[idx(l)] += 1.0;
        }
    }
    for i in 0..w.coaches.len() {
        if let Some(l) = w.coaches[i].job_level(&w.programs)
            && n[idx(l)] > 0.0
        {
            w.coaches[i].freedom_norm = sum[idx(l)] / n[idx(l)] - 10.5;
        }
    }
}
