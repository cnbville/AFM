//! Section 2: the world. Real colleges and conferences, real states with
//! generated high schools (real powerhouses by name), coaches, programs with
//! prestige and grades, NIL collectives, and every player's hidden background
//! and family. The world runs year by year, and builds 30 years of hidden
//! history before the 2026 save starts.
//!
//! Spec: `docs/design/world.md`. Hidden values (a player's background, a
//! coach's true ability) stay inside the engine; the game sees reputations,
//! grades, character reports and news.
//!
//! Game results here are a stand-in until the match engine (section 3): each
//! game is decided from the two teams' starters, with home field and luck.

pub mod analytics;
pub mod apr;
pub mod availability;
pub mod award_vote;
pub mod background;
pub mod bar;
pub mod battered;
pub mod bowl_talk;
pub mod bowls;
pub mod broadcast;
pub mod buildings;
pub mod capital;
pub mod career_end;
pub(crate) mod character;
pub mod charts;
pub(crate) mod chemistry;
pub(crate) mod clock;
pub mod observed;
use crate::same::Same;
pub use clock::{Back, Holiday, portal_windows_for};
pub mod big_days;
pub mod class_rank;
pub mod classes;
pub mod coach;
mod coach_form;
pub(crate) mod college;
pub mod combines;
pub mod counts;
pub mod craft_work;
pub mod data;
pub mod deadlines;
pub mod deals;
pub mod decisions;
pub mod desk;
pub mod dev_gap;
pub mod developer;
pub mod draft_case;
pub mod draft_scale;
pub mod early_entry;
pub mod editor;
pub mod eligibility;
pub(crate) mod elsewhere;
pub mod ethnicity;
pub(crate) mod extra_year;
pub mod fame;
pub mod family_say;
pub mod fill_in;
pub mod finance;
pub mod folk;
pub(crate) mod follow_recruiter;
pub mod following;
pub mod for_you;
pub mod forecast;
pub mod former;
pub mod fortunes;
pub mod franchise;
pub mod front_office;
pub mod game_log;
pub mod geo;
pub mod grade;
pub mod grades;
pub mod ground;
pub mod growth;
pub mod guide;
pub mod help;
pub mod high_school;
pub mod honor_teams;
pub mod hs_assistants;
pub mod hs_playoffs;
pub(crate) mod hs_staff;
pub(crate) mod hs_transfer;
pub mod hs_year;
pub mod hunt;
pub(crate) mod idmap;
pub mod infractions;
pub(crate) mod juco_road;
pub mod kept;
pub(crate) mod league_rota;
pub mod league_rules;
pub mod led;
pub mod legacy;
pub mod live_seat;
pub mod looks;
pub mod lower;
pub mod marks;
pub mod moved;
pub mod names;
pub mod ncaa;
pub mod needs;
pub mod new_teams;
pub mod news;
pub(crate) mod nfl_year;
pub mod nil_bid;
pub mod norms;
pub mod open_past;
pub mod option_staff;
pub mod prizes;
pub mod room_read;
pub mod spot_room;
pub use nfl_year::NflTeamSeason;
pub use recruiting::{DraftRun, NilKept};
pub use season::{key_normal, key_uniform, level_from_read, level_pool, season_group};

/// Last season's draft order once the season has ended (for the coming draft).
pub(crate) fn nfl_year_order(w: &World) -> Option<Vec<usize>> {
    nfl_year::draft_order(w)
}
pub mod departments;
pub mod people;
pub mod periods;
mod person_form;
pub mod plan_back;
pub mod plans;
pub mod playbook;
pub(crate) mod polls;
pub mod portal_day;
pub(crate) mod portal_room;
pub mod postseason;
pub mod power;
pub mod pro;
pub mod production;
pub mod program;
pub mod progress;
pub mod pronoun;
pub mod qb_job;
pub(crate) mod qualify;
pub mod records;
pub(crate) mod recruit_risk;
pub(crate) mod recruiting;
pub(crate) mod red_flags;
pub mod rest;
pub mod sandbox;
pub mod scan;
pub mod schedule;
pub mod schedule_share;
pub mod school_choice;
pub mod school_sizes;
pub mod scoreboard;
pub mod scouting;
pub(crate) mod season;
mod season_dates;
pub mod season_page;
pub mod seat;
pub mod seat_names;
pub mod sections;
pub mod side_plan;
pub mod small_college;
pub mod sports_act;
pub mod staff;
pub mod staff_read;
pub mod state_share;
pub mod stay_read;
pub mod stay_seen;
pub mod stored;
pub mod stories;
pub mod storms;
pub mod storylines;
pub mod systems;
pub mod tally;
pub mod tape;
pub mod ten;
pub mod times;
pub mod town_mix;
pub(crate) mod transfer_habit;
pub mod trends;
pub mod under_limit;
pub mod units;
pub mod voters;
pub mod waiting_on;
mod which_season;
pub(crate) mod who_leaves;
pub mod wlog;
pub mod yours;

use rayon::prelude::*;

use crate::career::{Step, first_year_adjustment};
use crate::player::{Level, Player, PlayingTime, ProspectOptions, generate_prospect};
use crate::rng::{Rng, clamp};
use crate::roots;
use background::{Background, BackgroundSeed, Family, apply_background, generate_background, generate_family};
use coach::Coach;
use data::Division;
use high_school::{HighSchool, TransferRule};
use names::NameMode;
use news::NewsItem;
use program::Program;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct WorldOptions {
    pub seed: u32,
    /// 1.0 = a real-size world: every high school program and a national class
    /// of about 250,000. Tests use a small share.
    pub scale: f64,
    /// Hidden history before the save starts (confirmed: 30 years).
    pub history_years: u32,
    /// The year the save starts.
    pub start_year: i32,
    pub names: NameMode,
    /// A fictional league as well (lane 10, the setup's fictional option):
    /// NFL nicknames and conference names on the screens are fictional too,
    /// over the fictional college and high school names `names` gives.
    #[serde(default)]
    pub fictional_league: bool,
    /// The first season whose college games run on the match engine (item 12).
    /// None, the game's setting, plays every college game on the engine,
    /// history included, so the history comes from the same football as the
    /// save (Raichel, 2026-10-14). A year is for quick checks only.
    pub engine_from: Option<i32>,
    /// Trial tooling: the NFL's games run on the match engine whatever
    /// `engine_from` says, so a run on the stand-in still gives pros real
    /// snaps and starts, in minutes a season (`WorldOptions::nfl_on_engine`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nfl_engine: bool,
    /// How many of the history's last seasons play their high school games
    /// on the match engine (section 8, choice 2; Cain 2026-10-20: the last
    /// 12, "for now"). Every live season does too, whatever this is (final
    /// build: every high school game in a live save). Earlier history
    /// seasons, and every history season with this None, use the stand-in.
    /// A season before `engine_from` stays on the stand-in as well.
    pub hs_engine_years: Option<u32>,
    /// Trial tooling: keep every college game's box score totals and each
    /// player's season totals in `World::game_log` (history years only).
    pub keep_game_log: bool,
    /// Trial tooling: the old yearly growth (everything at the
    /// checkpoint) instead of growth landing week by week (section 6b,
    /// choice 1), to measure one against the other.
    #[serde(default)]
    pub yearly_growth: bool,
    /// The history stops on January 1 of the start year (the Jan 1 start,
    /// Cain 2026-11-08), the day before the January portal: its last season
    /// plays to that morning instead of the morning after the Super Bowl,
    /// so the start year's season is still a career's first.
    #[serde(default)]
    pub stop_jan1: bool,
    /// Growth from results (`crate::results::Mode`): results move skills
    /// after each game and snaps land the week they are played, with the
    /// A/B test's switches (items 14-16).
    #[serde(default)]
    pub results: crate::results::Mode,
    /// Ground's favor economy (lane G11b, GR61): placing kids builds
    /// standing. Off in every world until the 30-year trial (lane G12)
    /// shows each tier gains while the top 10's share of the top 300
    /// doesn't rise; with it off, placing a kid works as before.
    #[serde(default)]
    pub favors: bool,
    /// The observed draft (`observed`, with the combined draft grade,
    /// `grade`): every draft read comes from what anyone could look up. On
    /// in Open development careers (`grade::start`), off everywhere else.
    #[serde(default)]
    pub observed_draft: bool,
    /// The world's past is played on Open development from its first boy
    /// on, and so is every career from it (`open_past`). Off in every world
    /// built before 2026-12-31.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open_history: bool,
}

impl WorldOptions {
    /// Whether a season's NFL games run on the match engine.
    pub fn nfl_on_engine(&self, year: i32) -> bool {
        self.nfl_engine || self.engine_from.is_none_or(|from| year >= from)
    }
}

impl Default for WorldOptions {
    fn default() -> Self {
        WorldOptions {
            seed: 2026,
            scale: 1.0,
            history_years: 30,
            start_year: 2026,
            names: NameMode::Real,
            fictional_league: false,
            engine_from: None,
            nfl_engine: false,
            hs_engine_years: Some(12),
            keep_game_log: false,
            yearly_growth: false,
            stop_jan1: false,
            results: crate::results::Mode::default(),
            favors: false,
            observed_draft: false,
            open_history: false,
        }
    }
}

/// Where a player is in his football life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stage {
    HighSchool,
    /// A year at a prep school to fix grades or get bigger (topic 2, 1.6).
    PrepSchool,
    College,
    /// In the NFL draft pool: an underclassman who declared, or a senior whose
    /// college career is over, off the college roster until the draft (T3.1).
    Declared,
    /// In pro football (drafted, undrafted or a veteran at the start of
    /// history): his career is in `Person::pro` (section 5).
    Pro,
    /// Left football.
    Done,
    /// Away from football for a while with his clock stopped: a church
    /// mission or a military term (A3, final build). `Person::roads.away`
    /// says which, when he comes back and to which program.
    Away,
    /// In the CFL's draft pool from outside the world's colleges (SK77): a
    /// Canadian at a U Sports school, or a player from abroad for the
    /// Global Draft. `others.pool` holds where he plays; a pick back at
    /// school for his last year stays here with his rights held.
    CflPool,
}

/// One state's football setting.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct StateInfo {
    pub code: String,
    pub transfer: TransferRule,
    /// Whether high school players may earn NIL money (topic 8; filled from data).
    pub hs_nil: bool,
    /// Football culture: spring ball, 7v7, coaching depth. How much talent
    /// its average program turns out, from the state's real FBS signees and
    /// college rosters ([`state_culture`]). The boys' own draw follows from
    /// it and from how many of them play (`state_share`).
    pub culture: f64,
    /// Share of the national class growing up here: its real share of the
    /// boys who play (`state_share`).
    pub class_share: f64,
    pub schools: Vec<usize>,
}

/// A season's game reps (minor bug 247): his offensive and defensive
/// snaps as a share of a full starter's season at his level, kept when a
/// season played on the engine ends and read by his next development step
/// (`season::develop`), as the NFL reads last season's snaps at camp.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Reps {
    /// The season they were taken in.
    pub year: i32,
    /// Taken in college (else high school): a step reads only its own
    /// level's, so a freshman's first college step reads his depth chart.
    pub college: bool,
    pub share: f32,
}

#[derive(Clone, serde::Deserialize)]
#[serde(from = "crate::world::person_form::file::Person")]
pub struct Person {
    pub name: String,
    pub ethnicity: ethnicity::Ethnicity,
    pub player: Player,
    pub(crate) rng: Rng,
    pub(crate) bg: Background,
    pub(crate) family: Family,
    pub home_state: usize,
    pub hs: usize,
    pub stage: Stage,
    pub college: Option<usize>,
    /// Year of his last high school season's spring (his class).
    pub class_of: i32,
    /// His date of birth (A1): every age the game shows counts from it. A
    /// class runs from September to August birthdays; a boy born a year
    /// before his class was held back (A2, `calendar::born`).
    pub born: crate::calendar::Date,
    /// Social media followers, all platforms (`fame`): public, they grow
    /// with fame and Aura from the late 2000s.
    pub followers: u32,
    /// His following as a share of his high school class's biggest, 0-1
    /// (`following::class_tops`, set at the year's book): how much a
    /// program's brand exposure weighs in his pick (GR45). 0 out of high
    /// school.
    pub spotlight: f32,
    /// His yearly money from ads, brand NIL deals and endorsements, in
    /// dollars (`fame::brand_money`), last set at the year's book.
    pub brand: f32,
    /// The recruiting services' stars (their latest rating). They rate
    /// kickers, punters and long snappers 3 stars at most.
    pub stars: u8,
    /// The kicking and snapping camps' own stars for a kicker, punter or
    /// long snapper (fix list 1.5): what staffs recruit specialists on.
    pub camp_stars: u8,
    /// He never took up snapping (`ethnicity::takes_up_snapping`), so the
    /// camps never make him a long snapper. False for boys in older saves,
    /// where any boy could be one; files keep the field's old name.
    pub(crate) never_snaps: bool,
    /// Hidden visibility to college recruiters, 0-1 (topic 4).
    pub(crate) visibility: f64,
    /// His college-and-later part (`Later`), kept only once he uses it; read
    /// and written as his own fields through `Deref`.
    pub later: crate::world::stored::Stored<Later>,
    /// Share of next season he must sit after a high school transfer.
    pub sit_out: f64,
    /// His high school transfers (HS3), for the states' one free transfer.
    /// Kept apart from his college transfers (`Later::transfers`), which the
    /// portal, his bonds and the talks read.
    pub hs_transfers: u8,
    /// The first season he played or will play at his high school, set
    /// when he moves to one (`Person::move_school`); 0 for a boy there since
    /// he was 14, and in a file from before it. What he knows of its
    /// playbook reads it (`playbook::school_years`).
    pub hs_since: i16,
    /// His other sports in high school, the winter's and the spring's: the
    /// one decision every reader uses (`training::sports`).
    pub sports: crate::training::sports::Sports,
    pub last_role: Option<PlayingTime>,
    /// His high school seasons' stat lines, from the seasons played on the
    /// match engine (section 8, choice 2).
    pub hs_lines: Vec<hs_year::HsLine>,
    /// His last season's game reps on the engine, for his next step (minor
    /// bug 247). None after a season on the stand-in, a planned redshirt or
    /// sit-out year, or at a kicking spot: then his depth chart role decides.
    pub reps: Option<Reps>,
    pub last_performance: crate::player::OptF64,
    /// A dismissal or suspension at his current school.
    pub on_notice: bool,
    /// How his grades move each high school year (hidden), GPA points.
    pub(crate) gpa_trend: f64,
    /// In trouble off the field in the past year (`folk::offfield`; a pro:
    /// before he turned pro).
    pub incident: bool,
    pub notes: Vec<String>,
    /// What the dated systems know about him this year (section 4).
    /// How much he wants to stay in his own state (fix list 2.2): family,
    /// local fame. Added to every school in it.
    pub stay_home: f64,
    /// The school he grew up cheering for (fix list 2.3), usually in his state.
    pub childhood_team: Option<u16>,
    pub cal: PersonCal,
    /// His testing days at his team, the team's records (`training::testing`).
    pub tests: crate::training::testing::TestBook,
    /// His pro career (section 5): None until he joins the league.
    pub pro: Option<Box<pro::ProCareer>>,
    /// Section 6 topic 3: his mood, -1 to 1 (0 is his own baseline), and
    /// the main reason behind it (`people::Why`).
    pub mood: f32,
    pub mood_why: u8,
    /// His trust in his head coach, 0-1, and which coach it is (a new head
    /// coach starts it fresh).
    pub trust: f32,
    pub trust_in: u32,
    /// His face recipe (faces F3): one number his genes, looks and
    /// headshots are read from (`looks.rs`). 0 in a world written before
    /// faces, until `World::faces_after_load` sets it.
    pub looks: looks::Looks,
}

/// A person's college-and-later part (memory diet item 2): kept only once
/// something in it is set, so a high schooler, who never uses it, carries
/// none of it. `Person` reads and writes it as his own fields (`p.path`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Later {
    pub college_seasons: u32,
    pub redshirt_used: bool,
    /// Signed where his parent or handler wanted, not where he wanted (topic 5).
    pub steered: bool,
    pub nil_income: f64,
    pub pending_dip: Option<f64>,
    /// Offensive and defensive snaps in his last college season and in his
    /// whole college career (dynasty item 3: backups' garbage-time snaps
    /// count as game experience).
    pub last_snaps: u32,
    pub college_snaps: u32,
    pub transfers: u32,
    pub juco: bool,
    /// Every college he played for, in order.
    pub path: Vec<usize>,
    /// Core GPA when he signed out of high school (note 6).
    pub gpa_at_signing: Option<f64>,
    /// Signed as an academic redshirt: practices but can't play his first year (note 6).
    pub academic_redshirt: bool,
    /// On the roster without a scholarship (fix list 1.6: specialist walk-ons).
    pub walk_on: bool,
    /// One of the House settlement's designated student-athletes: a walk-on
    /// his school would have had to cut to reach the 105 limit, named on
    /// the day it planned its first class under the limit
    /// (`counts::designate`). He takes no place under the limit, at any
    /// school, on scholarship or not, for the rest of his eligibility.
    pub designated: bool,
    /// His role before he transferred, until his first season at the new school is logged.
    pub(crate) transfer_from: Option<PlayingTime>,
    /// His college coaches each season: (year, program, head coach, position coach).
    pub college_staff: Vec<(i32, usize, Option<usize>, Option<usize>)>,
    /// His road through college (A3, S11): years away, years added to his
    /// clock, the COVID year, seasons lost to injury, a mission or a
    /// military term in progress.
    pub roads: eligibility::Roads,
}
crate::world::stored::blank!(Later);

impl std::ops::Deref for Person {
    type Target = Later;
    #[inline]
    fn deref(&self) -> &Later {
        &self.later
    }
}

impl std::ops::DerefMut for Person {
    #[inline]
    fn deref_mut(&mut self) -> &mut Later {
        &mut self.later
    }
}

/// The draft staffs' read of a player in December (T3.1, T3.2): his consensus
/// grade, his board score, and the round it projects to (8 = undrafted).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DraftRead {
    pub grade: f64,
    pub score: f64,
    pub round: u32,
}

/// What the grade of that read is made of, in its own points (Cain,
/// 2026-12-24): his film (what he can do now), his production, what he can
/// still learn and, in an open career, his tests (`outlook::tests`).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DraftParts {
    pub film: f32,
    pub made: f32,
    pub room: f32,
    pub tests: f32,
}

/// When a recruit makes up his mind (T5.2): a commitment wave before the
/// early period (0 after junior days in March, 1 late April, 2 mid-June, 3
/// late August, 4 late October), at the early signing period, or late
/// (February signing day).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum CommitTiming {
    Summer(u8),
    Early,
    Late,
}

/// A signed recruit before he enrolls: the program, a walk-on spot or not,
/// the day he signed, and whether he enrolls in January.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Signed {
    pub program: usize,
    pub walk_on: bool,
    pub date: crate::calendar::Date,
    pub early_enrollee: bool,
    /// He signed somewhere other than where he was committed.
    #[serde(default)]
    pub flipped: bool,
    /// The day he committed there, when he did before signing.
    #[serde(default)]
    pub committed: Option<crate::calendar::Date>,
}

/// A portal entrant's dates (T3): the day he entered and the day his
/// decision is due.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PortalEntry {
    pub entered: crate::calendar::Date,
    pub decide_by: crate::calendar::Date,
    #[serde(deserialize_with = "crate::save::leaked")]
    pub why: crate::save::Text,
    /// Held until his team's playoff run ended (T3).
    pub held: bool,
    /// He found no school on his day and keeps shopping, a week at a time,
    /// until fall camp (minor bug 337: real entrants have no deadline).
    #[serde(default)]
    pub looking: bool,
}

impl PortalEntry {
    /// Still on hold for his team's playoff run: he has no day yet (the
    /// hold's day is far off, `recruiting::HELD`). `held` alone is not the
    /// hold: a released entrant keeps it for the record (`PortalRecord`) with
    /// his real day (minor bug 373).
    pub fn on_hold(&self) -> bool {
        self.held && self.entered >= recruiting::HELD
    }

    /// In the portal on `today`: his day has come and no playoff run holds
    /// him. Before that the entry is his word that he will go: schools may
    /// not call him and no screen calls him "in the portal" (Cain
    /// 2026-12-13: a man named in the portal whose file said his team was
    /// still playing).
    pub fn open(&self, today: crate::calendar::Date) -> bool {
        !self.on_hold() && self.entered <= today
    }
}

/// A person's calendar state (section 4). Per-season flags reset at his
/// season's start.
#[derive(Clone, Default, serde::Deserialize)]
#[serde(from = "crate::world::person_form::file::PersonCal")]
pub struct PersonCal {
    /// This season counts against his eligibility unless he plays four games
    /// or fewer (2018 rule); settled January 2.
    pub count_pending: bool,
    /// Academically ineligible this season.
    pub academic_sit: bool,
    /// Suspended or dismissed this season.
    pub trouble: bool,
    /// Failed the spring term's eligibility check: out this fall (A23).
    pub spring_ineligible: bool,
    /// Failed the fall term's check: out of the postseason and spring
    /// practice, until the spring term's grades (A23).
    pub fall_ineligible: bool,
    /// His recruitment and his college and pro calendar (`CalMore`), kept
    /// only once used; read and written as the calendar's own fields.
    pub more: crate::world::stored::Stored<CalMore>,
    pub commit_timing: Option<CommitTiming>,
    /// A spring practice notice is out (T4.1): a breakout may land by the spring game.
    pub spring_notice: bool,
    /// Best SAT-scale test score so far (A30).
    pub test_score: Option<u32>,
    /// High school games missed this season for grades (A29).
    pub hs_grade_out: u32,
    /// Graduated (a December graduate can transfer without sitting).
    pub graduated: bool,
    /// All-state selections in high school (A32): 1 = honorable mention or
    /// second team, 2 = first team.
    pub all_state: u8,
    /// The services' running read of his upside: each new look moves it
    /// halfway toward what they saw (part B 6).
    pub service_read: crate::player::OptF64,
    /// His semester in high school: the days of class he skipped
    /// (`classes::school`), from his first Monday there.
    pub hs_going: classes::school::School,
    /// Graduated at this May's commencement: the graduate-transfer choice
    /// is open (part B 36).
    pub may_graduate: bool,
    /// A big NIL deal came this year (fix list 4.5): read by the season's
    /// development step, then cleared.
    pub payday: bool,
    /// Still unsigned after February's signing day and still looking (lane
    /// B, the Jan 1 start): a senior, prep school or junior college player
    /// the late signing days weigh until summer enrollment.
    pub late: bool,
}

/// The rest of a person's calendar (memory diet items 2 and 4): his
/// recruitment (offers, visits, commitment, signing, each school's case)
/// and his college and pro calendar (the portal, the draft read, NIL, a
/// cut, the lean to leave). Kept only once something in it is set: two in
/// three high schoolers never have one. `PersonCal` reads and writes it as
/// its own fields (`p.cal.portal`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CalMore {
    /// Lean toward leaving through the portal, as a chance (T3), and what moved it.
    pub lean: f64,
    pub lean_events: Vec<(crate::calendar::Date, &'static str, f64)>,
    /// A whisper about his leaving is out (T3).
    pub whispered: bool,
    pub draft_read: Option<DraftRead>,
    /// What that read is made of. None in a file from before it was kept.
    pub draft_parts: Option<DraftParts>,
    /// Where December's pro scouts project him, when it isn't his college
    /// position: he moves there when he leaves for the pros, not before.
    pub pro_position: Option<crate::positions::Position>,
    pub opted_out: bool,
    /// The day his opt-out is announced (part D 16): his own day before his bowl.
    pub opt_out_on: Option<crate::calendar::Date>,
    pub redshirt_trick: bool,
    /// A verbal commitment: program, day (T5.1), and whether it was to a
    /// walk-on place.
    pub commit: Option<(usize, crate::calendar::Date, bool)>,
    pub signed: Option<Signed>,
    /// An early enrollee's college spring step, taken before his first
    /// college row: that row opens with it at fall camp (F2).
    pub spring_gain_ahead: Option<f64>,
    /// Invited to the NFL combine (A10) or a college all-star game (A9).
    pub combine_invite: bool,
    pub all_star: Option<crate::save::Text>,
    /// The high school all-star game he played in (January of his senior
    /// year), kept apart from the college invite.
    pub hs_all_star: Option<crate::save::Text>,
    /// Must sit next season under the transfer rules of the day.
    pub transfer_sit: bool,
    /// Sitting out this season as a transfer (practice only).
    pub sitting_transfer: bool,
    pub portal: Option<PortalEntry>,
    /// Plans to enter the draft if the reads hold (drawn in December).
    pub declare_plan: Option<bool>,
    /// What weighed most in that plan (`early_entry::Why`), for his note.
    pub declare_why: Option<u8>,
    /// Programs that offered him at the last recruiting stage, best first (T5).
    pub offers: Vec<usize>,
    /// Dated recruiting contact (T5.3, T5.4): program, day and kind.
    pub visits: Vec<(usize, crate::calendar::Date, Visit)>,
    /// Scholarship offers made before his class's first commitment wave,
    /// with their days (part B 34): from his sophomore year for the best.
    pub early_offers: Vec<(usize, crate::calendar::Date)>,
    /// The NFL advisory committee's grade (part B 37): the round, 8 for
    /// "return to school".
    pub advisory: Option<u8>,
    /// A transfer's place at his new school until he plays a season there:
    /// the role and the edge over its starters (points) his collective
    /// paid him on when he landed, which its July split keeps (minor bug
    /// 100). Cleared at fall camp.
    pub nil_role: Option<(PlayingTime, f32)>,
    /// His deal for the coming money year (the new NIL scheme, items 5 and
    /// 9): what he signed for, landed on, or was offered to stay. Paid on
    /// July 1, then cleared.
    pub nil_deal: Option<nil_bid::NilDeal>,
    /// December's keep-him offer before the January window (item 9): (his
    /// offer, the best rival's top bid for him). Cleared on July 1.
    pub nil_keep: Option<(f64, f64)>,
    /// The buyout he carries into the portal from a multi-year deal (the
    /// new NIL scheme, item 12): half of what it still owed him, which the
    /// school that takes him pays his old one. Cleared when he lands or
    /// goes back.
    pub nil_buyout: f64,
    /// His school's revenue share in July's money (item 13: who is paid it).
    pub nil_school: f32,
    /// What his school and collective paid him in July's money, his own
    /// brand deals apart (`Person::nil_income` counts both). 0 in a world
    /// from before it was kept (`Person::nil_paid`).
    pub nil_paid: f32,
    /// Cut from a college team (minor bug 60): it holds while he is still
    /// at that program (`Person::cut_here`), until the next window moves him.
    pub cut: Option<CollegeCut>,
    /// What each head coach's living-room talk did for him (lane 14, D7):
    /// program, lean. It weighs in his choice like the rest of the
    /// relationship.
    pub home_talks: Vec<(usize, f32)>,
    /// Each school's case with him (talk facts, lane L5; `folk::case`):
    /// the best point it made in each group across every call, message and
    /// visit, under one cap. It replaces `home_talks`, which a save from
    /// before it still reads. Cleared when he enrolls.
    pub cases: Vec<crate::world::folk::case::Case>,
    /// His college transcript: the last term's grades and his hours toward
    /// a degree (`grades`), from his first college term.
    pub term: Option<grades::Term>,
    /// His term in class: the days he skipped (`classes`), from the first
    /// Monday of his first college term.
    pub going: Option<classes::Going>,
}
crate::world::stored::blank!(CalMore);

/// Makes every blank part's one value (`stored`): `save::ready`.
pub(crate) fn ready_blanks() {
    <Later as stored::Blank>::blank();
    <CalMore as stored::Blank>::blank();
    coach::blank_work();
}

impl std::ops::Deref for PersonCal {
    type Target = CalMore;
    #[inline]
    fn deref(&self) -> &CalMore {
        &self.more
    }
}

impl std::ops::DerefMut for PersonCal {
    #[inline]
    fn deref_mut(&mut self) -> &mut CalMore {
        &mut self.more
    }
}

/// A college cut (minor bug 60): the program, the day, and whether his
/// scholarship stays with him while he stays in school (`ncaa::aid_kept`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CollegeCut {
    pub program: u16,
    pub date: crate::calendar::Date,
    pub aid_kept: bool,
}

/// A recruiting action on a day the NCAA periods allow (T5.3, T5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Visit {
    /// Paid by the school, on campus, at most five.
    Official,
    /// Paid by the family: a home game on a Saturday.
    Unofficial,
    /// A staff member watches him at his high school in an evaluation week.
    DropIn,
    /// The head coach in his family's living room, in a contact period
    /// (lane 10: your own home visits).
    Home,
}

impl PersonCal {
    /// A new season's start: last season's flags go.
    pub fn season_reset(&mut self) {
        self.academic_sit = false;
        self.hs_grade_out = 0;
        self.spring_notice = false;
        self.may_graduate = false;
        // The rest only where it is kept (`CalMore`): a reset never makes it.
        if let Some(m) = self.more.stored_mut() {
            m.sitting_transfer = false;
            m.opted_out = false;
            m.opt_out_on = None;
            m.redshirt_trick = false;
            m.whispered = false;
            m.lean = 0.0;
            // Handed back, not cleared (memory diet item 1): a portal window
            // can grow the list to hundreds of entries, and `clear()` kept
            // that room for the rest of the year on every player who ever
            // read his situation (20.6 million entries of room for 1.76
            // million).
            m.lean_events = Vec::new();
        }
        self.more.tidy();
    }
}

impl Person {
    /// He moves to high school `h` on `today`: his first season there is
    /// the fall of that calendar year (a January move plays the coming
    /// fall), so his years in its playbook start then.
    pub(crate) fn move_school(&mut self, h: usize, today: crate::calendar::Date) {
        self.hs = h;
        self.hs_since = today.year() as i16;
    }
    /// His cut, while he is still at the program that cut him: off its
    /// roster, out of its games and waiting for the next transfer window.
    pub fn cut_here(&self) -> Option<CollegeCut> {
        self.cal.cut.filter(|c| self.stage == Stage::College && self.college == Some(c.program as usize))
    }
    /// What his school and collective paid him last July 1, apart from his
    /// own brand deals. A world from before it was kept reads it from his
    /// whole NIL income less this year's brand money (set each February,
    /// so a year's change in his brand shows in it).
    pub fn nil_paid(&self) -> f64 {
        if self.cal.nil_paid > 0.0 {
            return self.cal.nil_paid as f64;
        }
        (self.nil_income - self.brand as f64).max(self.cal.nil_school as f64).max(0.0)
    }
    pub fn note(&mut self, s: impl Into<String>) {
        // Exact room, for the note and the list (memory: notes are kept
        // for every person, and a formatted line carries spare room).
        let mut s: String = s.into();
        s.shrink_to_fit();
        self.notes.reserve_exact(1);
        self.notes.push(s);
    }
    /// A note that can come twice at one age (a second spring notice, a
    /// second trip to the portal): the second time it reads as again, so
    /// his story never repeats a line word for word (minor bug 116).
    pub fn note_again(&mut self, first: String, again: impl FnOnce() -> String) {
        let s = if self.notes.contains(&first) { again() } else { first };
        self.note(s);
    }
    /// His family's football ties (a brother's program, a bloodline): the
    /// public record a recruiting search reads.
    pub fn family(&self) -> &background::Family {
        &self.family
    }
    /// His family, to change: tools and tests set what a family wants with
    /// it (talk arguments lane WA3's tests).
    pub fn family_mut(&mut self) -> &mut background::Family {
        &mut self.family
    }
    /// How well off his family is, 0 to 1: what pays for camps and travel.
    pub fn family_money(&self) -> f64 {
        self.bg.money
    }
    /// The age on his latest season row. A row covers the season and the
    /// offseason after it, so every note about either gives this age and a
    /// page reads one age per season (D5, F15). Steps toward a season not
    /// yet started (a camp move, a summer commitment or transfer) give his
    /// age now, the age that season's row will carry. So does an early or
    /// summer enrollee on campus before his first college row (F2): his
    /// spring, spring term, NIL and portal notes belong to that row.
    pub fn row_age(&self) -> u32 {
        match self.player.history.last() {
            Some(h) if self.stage != Stage::College || h.level.is_college() => h.age,
            _ => self.player.age,
        }
    }
    /// What a scout with judging skill `accuracy` (1-20) learns about his
    /// background and family: the only view of them the game gets (1.7).
    pub fn character_report(&mut self, accuracy: f64) -> Vec<String> {
        background::character_report(&self.player, &self.bg, &self.family, accuracy, &mut self.rng)
    }
    pub fn level(&self, programs: &[Program]) -> Level {
        match (self.stage, self.college) {
            (Stage::College, Some(c)) => division_level(programs[c].division),
            _ => Level::HS,
        }
    }
}

/// The key a person's birthday is drawn from: his world's seed and his id.
pub(crate) fn born_key(seed: u32, id: u32) -> u64 {
    ((seed as u64) << 32 | id as u64) ^ 0xB0E5_DA7E_0000_0000
}

impl Person {
    /// His age on a day, from his date of birth (A1). A person from an
    /// older world file without one yet uses the engine's age.
    pub fn age_on(&self, d: crate::calendar::Date) -> u32 {
        if self.born == crate::calendar::born::UNKNOWN {
            self.player.age
        } else {
            crate::calendar::born::age_on(self.born, d)
        }
    }

    /// Years older than his class (A2): 1 when he was held back or started
    /// school late, -1 when he is a year young, 0 on time. Reclassifying
    /// moves his class and so this too.
    pub fn years_off_class(&self) -> i32 {
        if self.born == crate::calendar::born::UNKNOWN {
            0
        } else {
            self.class_of - crate::calendar::born::class_of_birth(self.born)
        }
    }

    /// His age as his grade counts it: the engine age of an on-time
    /// classmate (14 a freshman, 17 a senior through the season). High
    /// school steps that go by grade read this, not his real age.
    pub fn school_age(&self) -> u32 {
        (self.player.age as i32 - self.years_off_class()).max(0) as u32
    }
}

pub fn division_level(d: Division) -> Level {
    match d {
        Division::FBS => Level::FBS,
        Division::FCS => Level::FCS,
        Division::D2 | Division::NAIA | Division::D3 | Division::JUCO => Level::SmallCollege,
    }
}

/// A player who left the world: drafted, undrafted, or a blue-chip who left
/// football. Kept for history, pipelines and trials.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Alumnus {
    pub name: String,
    pub ethnicity: ethnicity::Ethnicity,
    pub home_state: usize,
    pub high_school: usize,
    pub colleges: Vec<usize>,
    /// The recruiting services' stars.
    pub stars: u8,
    /// The specialist camps' stars (kickers, punters, long snappers).
    pub camp_stars: u8,
    pub year: i32,
    /// Draft pick (1-257), or None for an undrafted free agent.
    pub pick: Option<u32>,
    pub position: crate::positions::Position,
    pub overall: f64,
    #[cfg_attr(not(feature = "debug"), allow(dead_code))]
    pub(crate) potential: f64,
    pub juco: bool,
    pub left_football: bool,
    /// His high school class (year of his last high school spring).
    pub class_of: i32,
    /// His date of birth (A1).
    #[serde(default = "crate::calendar::born::unknown")]
    pub born: crate::calendar::Date,
    #[cfg_attr(not(feature = "debug"), allow(dead_code))]
    pub(crate) visibility: f64,
    pub steered: bool,
    pub background_summary: String,
    pub notes: Vec<String>,
    /// The NFL team that drafted him.
    #[serde(deserialize_with = "crate::save::leaked")]
    pub nfl_team: Option<crate::save::Text>,
    pub gpa_at_signing: Option<f64>,
    /// His college coaches each season: (year, program, head coach, position coach).
    pub college_staff: Vec<(i32, usize, Option<usize>, Option<usize>)>,
    /// The full player as he left, kept for drafted players and blue-chips
    /// (trial player pages), packed with his id at hand (memory diet item 3).
    pub player: Option<crate::world::stored::KeptPlayer>,
    /// His pro career, written when he retires (section 5).
    pub pro: Option<Box<pro::ProCareer>>,
}

impl Alumnus {
    pub(crate) fn from_person(p: &Person, year: i32, pick: Option<u32>, left_football: bool) -> Alumnus {
        let bg = &p.bg;
        let background_summary = format!(
            "{}; money {:.2}, safety {:.2}, home stability {:.2}, school resources {:.2}, GPA {:.1}, mental stability {:.0}, grit {:.0}, mentor {}",
            p.family.structure.phrase(),
            bg.money,
            bg.safety,
            bg.home_stability,
            bg.school_resources,
            bg.gpa,
            bg.stability,
            bg.grit,
            if bg.mentor { "yes" } else { "no" }
        );
        Alumnus {
            name: p.name.clone(),
            ethnicity: p.ethnicity,
            home_state: p.home_state,
            high_school: p.hs,
            colleges: p.path.clone(),
            stars: p.stars,
            camp_stars: p.camp_stars,
            year,
            pick,
            position: p.player.position,
            overall: p.player.overall(),
            potential: p.player.potential(),
            juco: p.juco,
            left_football,
            class_of: p.class_of,
            born: p.born,
            visibility: p.visibility,
            steered: p.notes.iter().any(|n| n.ends_with(" than his own.") || n.contains("more than his own")),
            background_summary,
            notes: p.notes.clone(),
            nfl_team: None,
            gpa_at_signing: p.gpa_at_signing,
            college_staff: p.college_staff.clone(),
            player: (pick.is_some() || p.stars >= 4).then(|| crate::world::stored::KeptPlayer::new(&p.player)),
            pro: None,
        }
    }
}

/// One portal entrant (recorded history only).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PortalRecord {
    /// The offseason he entered (the season just played).
    pub year: i32,
    /// His role in that season.
    pub role: Option<PlayingTime>,
    /// Why he entered: playing time, coaching change, steered, move up, dismissed or money.
    #[serde(deserialize_with = "crate::save::leaked")]
    pub why: crate::save::Text,
    pub from: Division,
    /// Where he landed, or None if he found no school.
    pub to: Option<Division>,
    /// For the raw export (part B 19): who, the days he entered and
    /// decided, the programs, whether he was held through a playoff run,
    /// whether his first choice fell through and whether he went back.
    pub id: u32,
    pub entered: crate::calendar::Date,
    pub decided: crate::calendar::Date,
    pub from_program: usize,
    pub to_program: Option<usize>,
    pub held: bool,
    pub fell_through: bool,
    pub returned: bool,
}

/// Recruiting and portal records for trials (dynasty item 11 checks).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct RecruitingLog {
    /// (signing class, program) for each high school 5-star (not a specialist) who signed with an FBS program.
    pub five_stars: Vec<(i32, usize)>,
    pub portal: Vec<PortalRecord>,
    /// A transfer's first season at his new school: (season, role before, role now, division).
    pub transfer_seasons: Vec<(i32, PlayingTime, PlayingTime, Division)>,
}

/// `World::moment`: the world, the day and your edits.
pub type DayKey = (u64, i32, u64);
/// `World::records_key`: the world, your edits and the seasons on record.
pub type RecordsKey = (u64, u64, u64);

#[derive(serde::Serialize, serde::Deserialize)]
pub struct World {
    pub options: WorldOptions,
    /// The next season to be played.
    pub year: i32,
    pub states: Vec<StateInfo>,
    pub high_schools: Vec<HighSchool>,
    pub programs: Vec<Program>,
    pub coaches: Vec<Coach>,
    /// People, alumni and news are their own parts in a save (`save.rs`).
    /// Saved in its own parts (`scan::People` serializes through
    /// `save::in_parts`), with its scan table beside it (`scan.rs`).
    pub people: scan::People,
    #[serde(serialize_with = "crate::save::in_parts")]
    pub alumni: Vec<Alumnus>,
    #[serde(serialize_with = "crate::save::in_parts")]
    pub news: Vec<NewsItem>,
    /// Star counts per signing class (index = stars), for calibration.
    pub signing_classes: Vec<(i32, [u32; 6])>,
    /// High school players signed by FBS programs per home state, over recorded history.
    #[serde(with = "serde_big_array::BigArray")]
    pub fbs_signees_by_state: [u32; 51],
    /// Recruiting areas (state, town), indexed by `HighSchool::area`.
    pub areas: Vec<(usize, String)>,
    /// How much talent each state has beyond what its own Power 4 schools
    /// sign, 0-1: where Group of 5 and FCS staffs go recruiting (note 4).
    #[serde(with = "serde_big_array::BigArray")]
    pub overflow: [f64; 51],
    /// The 32 NFL teams: front offices and depth charts, for draft needs (note 7).
    pub nfl: Vec<crate::league::Team>,
    /// Each franchise's books and depth chart of people (section 5).
    pub clubs: Vec<pro::Club>,
    /// The NFL's honors, record book and Hall of Fame (section 5).
    pub nfl_book: pro::honors::NflBook,
    /// Overall of the 64th and 138th best players taken in the last draft:
    /// what staffs read early NFL entrants against (fix list 1.2).
    pub(crate) draft_bars: Option<(f64, f64)>,
    pub(crate) rng: Rng,
    /// False during the spin-up before recorded history, while rosters fill.
    pub(crate) recording: bool,
    /// The last history season keeps every NFL and college team's last
    /// tapes, so a new career has film of its first opponents (tape.rs).
    #[serde(skip)]
    pub(crate) world_tapes: bool,
    /// Pros out injured by player id, for the nightly heal (B1), and the
    /// day it last ran; rebuilt from everyone each Tuesday and after a load.
    /// Ids, not places in `people`, since the people list is purged.
    #[serde(skip)]
    pub(crate) hurt_pros: (Vec<u32>, Option<crate::calendar::Date>),
    /// How many times someone already in `people` or `coaches` took a new
    /// name (a legacy son takes his father's, an athlete from another
    /// sport his own, your assistant his): what lets the game keep its
    /// name indexes between stops (`World::rename`). Not saved.
    #[serde(skip)]
    pub names_changed: u64,
    /// How many times you changed someone's numbers yourself between the
    /// clock's steps (the in-game editor: an edit, a padlock, an undo):
    /// what every reading kept for the day is keyed by beside the day
    /// (`World::moment`), so the overall, the staff's reads, worth and the
    /// boards see an edit at once. Not saved: a load starts a fresh game.
    #[serde(skip)]
    pub people_edited: u64,
    /// Your talks take typed lines now (a usable key with v3 talks on):
    /// the game sets it before each command, so a talk you lead holds his
    /// first words for his first answer (talk direction lane TD1,
    /// `scene::hold_first`). Not saved.
    #[serde(skip)]
    pub typed_talks: bool,
    /// The coaches walked by the hiring searches (world speed lane): see
    /// `staff::LiveCoaches`. Not saved.
    #[serde(skip)]
    pub(crate) live_coaches: staff::LiveCoaches,
    /// Each program's July paid line, kept while the world stands still
    /// (speed lane SP5, `recruiting::PaidScope`). Not saved.
    #[serde(skip)]
    pub(crate) paid_memo: recruiting::PaidMemo,
    /// What the usual man is like by level, position and how good he is, for
    /// the words your staff and the tape use (`scouting::usual`). Not saved.
    #[serde(skip)]
    pub(crate) usual_men: scouting::usual::Memo,
    /// Trial tooling, see `WorldOptions::keep_game_log`.
    /// Trial tooling only: not saved (`save.rs`).
    #[serde(skip)]
    pub game_log: game_log::GameLog,
    /// The world log (world reader lane R2): on disk, never saved in the
    /// world file. None unless a build or the game attaches one.
    #[serde(skip)]
    pub(crate) wlog: Option<Box<wlog::WorldLog>>,
    /// The career stats record, record books and Hall of Fame (section 3,
    /// topic 8): always kept.
    pub stats: records::StatBook,
    /// Deep data (update 3, lane L20): the record store at every level
    /// (`marks.rs`). It only reads games and seasons.
    #[serde(default)]
    pub marks: marks::Marks,
    /// The Data section's running tallies (lane NB1): the season being
    /// played; closed seasons go to the folder beside the world or save
    /// (`tally/`). Only reads games and seasons.
    #[serde(default)]
    pub tallies: tally::Tallies,
    /// What the combined draft grade looks back on (`grade::Store`): the
    /// season's film, the last three seasons' and the prospects' test days.
    /// Empty, and not in the file, unless the observed draft is on.
    #[serde(default, skip_serializing_if = "grade::Store::is_empty")]
    pub(crate) draft_film: grade::Store,
    /// What the open weeks of a world with an open past keep before a career
    /// (`open_past`). Empty, and not in the file, everywhere else.
    #[serde(default, skip_serializing_if = "open_past::OpenPast::is_empty")]
    pub(crate) open_past: open_past::OpenPast,
    /// The version of the recruiting footprints, the states' talent and
    /// their share of the boys ([`MIX_REV`]): an older file brings them up to
    /// date when it loads.
    #[serde(default)]
    pub(crate) mix_rev: u8,
    /// The version of how everyone was made ([`FRAME_REV`]): a file from when
    /// talent at 14 set a boy's pounds reads 0 and takes the talent out of
    /// each frame when it loads.
    #[serde(default)]
    pub(crate) frame_rev: u8,
    /// The version of how the body's year lands ([`TRAIN_REV`]): a file from
    /// when some spots had it paid on 1 August reads 0 and hands back what
    /// their weight rooms haven't reached yet when it loads.
    #[serde(default)]
    pub(crate) train_rev: u8,
    /// The new NIL scheme's version of the money (`nil_bid::NIL_REV`): a
    /// file from before reads 0 and refits its budgets when it loads.
    #[serde(default)]
    pub(crate) nil_rev: u8,
    /// NIL Go's comparisons (the new NIL scheme, item 10): what similar
    /// players cleared last July, by money level.
    #[serde(default)]
    pub nil_book: nil_bid::NilBook,
    /// The last portal cycles' landings by the level a man left, which a
    /// Division I player reads at fall camp (audit item 20's FCS lane):
    /// `recruiting::landing_read`. A file saved before it reads the trial
    /// log instead.
    #[serde(default)]
    pub(crate) portal_landings: recruiting::PortalLandings,
    /// The starters each staff expects to lose to the winter window ahead,
    /// read each Monday for its class plan (`who_leaves`). A file from
    /// before it is read when it loads.
    #[serde(default)]
    pub(crate) leaves: who_leaves::Leaves,
    /// The version of the pros' roles (`pro::role::PRO_ROLE_REV`): a file
    /// saved before code oddity 29's fix reads 0 and has every pro's role
    /// written from his seasons when it loads.
    #[serde(default)]
    pub(crate) pro_role_rev: u8,
    /// The version of coaches' standing (`staff::STANDING_REV`): a file
    /// saved before standing read the résumé (2026-12-09) reads 0 and has
    /// every standing put on the trade's one scale when it loads.
    #[serde(default)]
    pub(crate) standing_rev: u8,
    /// The version of the option's coaches (`option_staff::REV`): a file
    /// saved before staffs could run the option reads 0, and the service
    /// academies' staffs learn it when it loads.
    #[serde(default)]
    pub(crate) option_rev: u8,
    /// The version of the programs' developer records
    /// (`developer::DEVELOPER_REV`): a file saved before lane DL9 reads 0
    /// and reads every program's record once when it loads.
    #[serde(default)]
    pub(crate) developer_rev: u8,
    /// The version of the programs' room reads (`room_read::ROOM_REV`): a
    /// file saved before lane RW1 reads 0 and reads every room once when
    /// it loads.
    #[serde(default)]
    pub(crate) room_rev: u8,
    /// Each level's typical position coach and coordinator on his record
    /// (lane RW1, `room_read::Norm`), read the day after each draft.
    #[serde(default)]
    pub(crate) room_norms: room_read::Norms,
    /// What a first college season shows over the high school film before
    /// it, by stars (lane RR1, `spot_room::Lift`), read the day after each
    /// draft, and the version of that read (`spot_room::LIFT_REV`): a file
    /// saved before the lane reads 0 and reads it once when it loads.
    #[serde(default)]
    pub(crate) first_lift: spot_room::Lift,
    #[serde(default)]
    pub(crate) first_lift_rev: u8,
    /// The version of the programs' pipeline and head coach reads
    /// (`dev_gap::DEV_GAP_REV`): a file saved before lane RW2 reads 0 and
    /// reads every program once when it loads.
    #[serde(default)]
    pub(crate) dev_gap_rev: u8,
    /// The version of the programs' kept class scores
    /// (`class_rank::CLASS_RANK_REV`): a file saved on the old scale reads 0
    /// and works them out again when it loads.
    #[serde(default)]
    pub(crate) class_rank_rev: u8,
    /// Each job's typical college player read in that job's fit table, in
    /// each coaching system (S3; by job since lane SF11, so a file from
    /// before it reads none here and works them out on load).
    #[serde(rename = "fit_norms", default)]
    pub(crate) system_norms: systems::SystemNorms,
    /// Recruiting and portal records for trials (dynasty item 11 checks).
    pub recruiting_log: RecruitingLog,
    pub(crate) next_person: u32,
    /// Section 4: today on the clock, this football year's real dates (from
    /// the day after one Super Bowl to the next) and last year's (for days
    /// that fall after its Super Bowl, like a 1990s signing day).
    pub today: crate::calendar::Date,
    /// How far `today` has played (the six-part day): its day minutes
    /// (after 5:00 AM Eastern, `calendar::zone`) whose steps are done. 0
    /// is a day not begun; k means every step before minute k has run, so
    /// a stop at day minute m stands at m + 1. A world saved before reads
    /// 0, the morning before the day plays, as it was.
    #[serde(default)]
    pub played: u16,
    pub dates: crate::calendar::YearDates,
    pub(crate) prev_dates: Option<crate::calendar::YearDates>,
    /// The House settlement's walk-ons are designated (`counts::designate`,
    /// February 2024). A file from before the stored flag reads false and
    /// keeps its old rule on load (`counts::designations_after_load`).
    #[serde(default)]
    pub(crate) house_designated: bool,
    /// Every system's events, with their loudness (T8).
    pub calendar: crate::calendar::Calendar,
    /// The 12 agreed off-field changes as they happen (T11).
    pub changes: crate::calendar::ChangeState,
    /// This football year's rule book.
    pub rules: crate::calendar::RuleBook,
    pub(crate) college: Option<college::CollegeSeason>,
    pub(crate) college_prev: Option<college::CollegeSeason>,
    pub(crate) hs_season: Option<hs_year::HsSeasonState>,
    pub(crate) nfl_season: Option<nfl_year::NflSeason>,
    /// The NFL's market: agents, deals waiting, picks and trades (section 5).
    pub market: pro::market::Market,
    /// A head-coach-change transfer window waiting to open (T3): opens, closes.
    pub(crate) coach_window: Option<(crate::calendar::Date, crate::calendar::Date)>,
    /// Programs whose head coach left after this cycle's coaching-change
    /// window opened (minor bug 88): each gets its own window five days
    /// after its new hire, with the dates once he is hired.
    #[serde(default)]
    pub(crate) late_windows: Vec<(usize, Option<(crate::calendar::Date, crate::calendar::Date)>)>,
    /// While a late window opens: the programs whose players it draws.
    #[serde(skip)]
    pub(crate) window_programs: Vec<usize>,
    /// The day the college sports law was signed, for tests and tools
    /// (`sports_act::SIGNED` is the game's own). Not saved.
    #[serde(skip)]
    pub act_signed: Option<crate::calendar::Date>,
    /// What that law keeps: the coaches' deals from before it, and head
    /// coaches hired who still finish their own team's season.
    #[serde(default)]
    pub(crate) act: sports_act::Book,
    /// Players whose head coach left for another college head job and wants
    /// them there (minor bug 86): player id, his new program, the pull.
    #[serde(default)]
    pub(crate) coach_follows: Vec<(u32, usize, f32)>,
    /// Commits who weigh following a coach who left their school today
    /// (talk direction item 19, `follow_recruiter`), settled at his hire.
    #[serde(skip)]
    pub(crate) recruit_weighs: Vec<follow_recruiter::Weighs>,
    /// Today's unsigned commits by college (`follow_recruiter`), built once
    /// a day.
    #[serde(skip)]
    pub(crate) commit_book: Option<(crate::calendar::Date, std::collections::HashMap<usize, Vec<usize>>)>,
    /// Counters for trials: this football year's, and every earlier one.
    pub log: CalendarLog,
    pub log_history: Vec<CalendarLog>,
    /// Trial tooling: each year's medium and louder events.
    pub event_history: Vec<(i32, Vec<crate::calendar::Event>)>,
    /// Portal entrants still deciding (person indices; resolved before the
    /// year-end book compacts the people list).
    pub(crate) portal_pending: Vec<usize>,
    /// Your players who asked to see you before they enter the portal
    /// (`recruiting::Intent`).
    #[serde(default)]
    pub(crate) portal_intents: Vec<recruiting::Intent>,
    /// Verbal commitments decided at a commitment wave and waiting for the
    /// recruit's own announcement day (T5.2): day, person index, player id,
    /// program, and whether it is a walk-on place.
    pub(crate) announcements: Vec<(crate::calendar::Date, usize, u32, usize, bool)>,
    /// The portal market of the open window (kept while entrants decide).
    pub(crate) portal_market: Option<recruiting::PortalMarket>,
    /// The late signing days after February's signing day (lane B): the
    /// class still signing, the last day (summer enrollment) and the film
    /// read the signing day made, so late recruits are read as they were.
    #[serde(default)]
    pub(crate) late_signing: Option<recruiting::LateSigning>,
    /// Super Bowl champions by season.
    pub nfl_champions: Vec<(i32, usize)>,
    /// Every NFL team's season: record, head coach and how far it went
    /// (kept from the build that added it; older files start empty).
    #[serde(default)]
    pub nfl_seasons: Vec<nfl_year::NflTeamSeason>,
    /// Conference moves announced, to take effect next season (program, conference).
    pub(crate) realign: Vec<(usize, String)>,
    /// College coaching searches under way, each deciding on its own day (part D 18).
    pub(crate) searches: Vec<staff::Search>,
    /// Coaches who took a job in this college carousel cycle: none moves twice.
    pub(crate) moved_cycle: std::collections::HashSet<usize>,
    /// The college win curve's spread fitted to last season's games: what
    /// a roster's expected wins are read with.
    pub(crate) college_spread: f64,
    /// The manager's seat (N58): Continue stops on Big moments about his
    /// team or his level, and on Huge ones anywhere. None in trials, where
    /// every Big moment stops it.
    pub seat: Option<Seat>,
    /// Each division's concept families by season (plays and tactics topic
    /// 9.9), and how new each family is to its defenses now (9.5).
    pub trends: Vec<trends::Trend>,
    pub(crate) novelty: [[f64; crate::game::playbook::FAMILY_COUNT]; data::DIVISION_COUNT],
    /// Your team's games kept whole for their game pages (section 8).
    #[serde(default)]
    pub seat_games: Vec<seat::SeatGame>,
    /// Your depth chart where you set one (section 8, topic 6).
    #[serde(default)]
    pub seat_depth: Vec<(crate::positions::Position, Vec<u32>)>,
    /// When you set or gave back an order, newest last (update 3, H4): the
    /// day, the position and the first man (0: given back to the staff).
    #[serde(default)]
    pub seat_depth_log: Vec<(crate::calendar::Date, crate::positions::Position, u32)>,
    /// Your players' plan focus (section 6b topic 5): player id and
    /// attribute index.
    #[serde(default)]
    pub seat_focus: Vec<(u32, u8)>,
    /// What your staff has named on your players (individual practice
    /// topic 4; `craft_work`).
    #[serde(default)]
    pub seat_seen: Vec<craft_work::Seen>,
    /// The tape book: reps a flaw or tool decided for your players, a row
    /// a game or practice week (topic 4.4).
    #[serde(default)]
    pub seat_book: Vec<craft_work::Tag>,
    /// Last week's individual minutes for each of your players: (player,
    /// on the field, in the film room), for the Development tab's
    /// projection.
    #[serde(default)]
    pub seat_minutes: Vec<(u32, u8, u8)>,
    /// Your career once it has started: you, your coach id, your notes.
    #[serde(default)]
    pub career: Option<seat::Career>,
    /// What each level's coaches usually are in the ten (`ten::usual`).
    #[serde(default)]
    pub usual: ten::usual::Usual,
    /// Section 6's people built in the final build (lane 6): the people
    /// around a team, your meetings and talks, ties, lives, courts, staff
    /// contracts and your network (`folk`).
    #[serde(default)]
    pub folk: folk::Folk,
    /// Every high schooler's recorded times (speed update S6e).
    #[serde(default)]
    pub times: times::Times,
    /// Your game being played live today (section 9): the day books it
    /// when it runs.
    #[serde(default)]
    pub live: Option<live_seat::LiveSeat>,
    /// Game day (section 9): your settings, the tapes of your coming
    /// opponents, what you have studied.
    #[serde(default)]
    pub gameday: live_seat::GameDay,
    /// The game boards' level numbers and your state's polls (update 2,
    /// lane 9).
    #[serde(default)]
    pub charts: charts::Charts,
    /// Every club's books, projects, report cards and lines (later extras topic 1).
    #[serde(default)]
    pub finance: finance::Finance,
    /// Scouting and the draft (section 7, final build lane 7): public
    /// boards and mocks, your department's looks, your draft board, the live
    /// draft, the pre-draft season, pro scouting, look-backs, followers.
    #[serde(default)]
    pub scouting: scouting::Scouting,
    /// The draft between its nights, without your war room (the six-part
    /// day: each night makes its own rounds' picks).
    #[serde(default)]
    pub draft_run: Option<recruiting::DraftRun>,
    /// Former players whose lives stay in football (coaching update C11,
    /// C13): coaches come from them, and your old teammates are among them.
    #[serde(default)]
    pub formers: former::Formers,
    /// The support staff market (realism audit item 10): heads out of work
    /// and each year's moves.
    #[serde(default)]
    pub support_market: people::SupportMarket,
    /// The poll and award voters (section 6 topic 9), each with his
    /// latest ballot; older files build them on load.
    #[serde(default)]
    pub voters: voters::Voters,
    /// Your front office: who has each duty and each level's desk (final
    /// build, lane 10).
    #[serde(default)]
    pub front_office: front_office::FrontOffice,
    /// Your team's training (section 6b): plans, logs, notes, installs,
    /// the game plan, designs and packages.
    #[serde(default)]
    pub training: crate::training::seat::SeatTraining,
    /// The stories around the football (final build lane 8): traditions,
    /// media, nicknames, your decisions graded, your career's story.
    #[serde(default)]
    pub stories: stories::Stories,
    /// The other pro leagues as full leagues (final build X7).
    #[serde(default)]
    pub others: pro::other::Others,
    /// 1 once the world has faces (looks numbers and the three Asian
    /// groups); 0 in an older file until `faces_after_load` runs.
    #[serde(default)]
    pub faces_version: u8,
    /// Each high school age and college's level-scale anchors over the last
    /// five seasons (Cain, 2026-10-24). An older file starts empty and
    /// pools the seasons it plays from then on.
    #[serde(default)]
    pub level_scales: Vec<crate::level_rating::ScaleHistory>,
    /// The storyline engine (update 2, S1-S10): stories that last, with a
    /// cast, a question, heat and an ending.
    #[serde(default)]
    pub storylines: storylines::Storylines,
    /// The systems to chase (update 2, lane 2): ambitions, your tree, your
    /// scheme, your guys, the Hall of Fame race and each level's five.
    #[serde(default)]
    pub legacy: legacy::Legacy,
    /// A following and famous names (Ground, part I: GR42-GR46): the boys
    /// who carry a famous name, each class's biggest followings and the
    /// commitments lifting a program's brand exposure.
    #[serde(default)]
    pub following: following::Following,
    /// The deeper game plan (update 2, lane 5): your identity, standing
    /// game rules, call words, the staff's drafted call sheet and the
    /// week's plan beyond the matchups.
    #[serde(default)]
    pub plans: plans::SeatPlans,
    /// The schedule page (update 2, lane 6): non-conference games under
    /// contract for the seasons ahead, last season's polls and NFL season,
    /// and your own team's past seasons kept small.
    #[serde(default)]
    pub(crate) deals: Vec<deals::Deal>,
    #[serde(default)]
    pub(crate) prev_polls: Vec<college::Poll>,
    #[serde(default)]
    pub(crate) nfl_prev: Option<nfl_year::NflSeason>,
    #[serde(default)]
    pub(crate) kept_schedules: Vec<season_page::KeptSeason>,
    /// The NFL clubs the world added after 2026 and its owners' votes (SK68).
    #[serde(default)]
    pub expansion: franchise::Expansion,
    /// College programs and high schools that started after 2026 (SK68).
    #[serde(default)]
    pub new_teams: new_teams::NewTeams,
    /// The colleges below the FBS after 2026: level moves announced, the
    /// leagues that ended or began, and the programs that stopped.
    #[serde(default)]
    pub lower: lower::Lower,
    /// The hunts (SK67): yours, the AI's and the generational prospects.
    #[serde(default)]
    pub hunt: hunt::Hunts,
    /// Each NFL team's regular-season points by year (C27): (season, team,
    /// games, points for, points against); the last twenty seasons.
    #[serde(default)]
    pub nfl_units: Vec<(i32, u8, u8, u16, u16)>,
    /// Growth from results: each player's season of results since his
    /// last checkpoint (`crate::results`).
    #[serde(default)]
    pub results: crate::results::Book,
    /// Ground (lane G1b): one memory per person and holder, and standing
    /// on the four-level ladder (`ground`).
    #[serde(default)]
    pub ground: ground::Ground,
    /// Capital, the facilities layer (`docs/design/capital.md`): lane C1's
    /// donors, circles, pledges and estates (`capital`).
    #[serde(default)]
    pub capital: capital::Capital,
    /// Every rule broken and every case, at every level (infractions lane
    /// IF1, `infractions`).
    #[serde(default)]
    pub infractions: infractions::Infractions,
    /// Every program's, NFL club's and high school's bar and each level's
    /// ladder of milestones (the program's bar, lane PB1, `bar`).
    #[serde(default)]
    pub bars: bar::Bars,
    /// Division I's Academic Progress Rate: each program's points by year,
    /// the terms being counted and the NCAA's rulings (`apr`).
    #[serde(default)]
    pub apr: apr::Apr,
    /// The games this season and last that a stand-in led, or a man who left
    /// his job in season (`led`).
    #[serde(default)]
    pub led: Vec<led::Led>,
    /// Coaches' awards in college and high school, high school players' and
    /// the leagues' (`prizes`).
    #[serde(default)]
    pub prizes: prizes::PrizeBook,
    /// The quarterbacks who took the job from a man pulled for his play, by
    /// team (`qb_job`).
    #[serde(default)]
    pub qb_jobs: Vec<qb_job::Job>,
    /// What each team's passers have done lately, for the staff's choice
    /// between games (`qb_job`).
    #[serde(default)]
    pub qb_forms: qb_job::Forms,
    /// How often each passer went down this season, and what it left on him
    /// (`battered`).
    #[serde(default)]
    pub battered: battered::Book,
    /// The days put on offers, yours and other schools', and what each head
    /// coach did with his (exploding offers, `deadlines`).
    #[serde(default)]
    pub deadlines: deadlines::Store,
    /// Who fills in for a hurt starter, and whether he keeps the job
    /// (`fill_in`).
    #[serde(default)]
    pub fill_ins: fill_in::Fills,
    /// Short lists beside the people list (speed lane SP3, `kept`): never
    /// saved, built on first read.
    #[serde(skip)]
    pub kept: kept::Kept,
}

/// What the dated systems did in one football year, for trials.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct CalendarLog {
    pub year: i32,
    /// Spring system changes by college staffs (S3), and the FBS programs
    /// running each system after spring (the common offenses, fronts,
    /// shells, and last the option: a fit array's slots).
    pub system_switches: u32,
    #[serde(deserialize_with = "systems::widen")]
    pub fbs_systems: [u32; systems::SLOTS],
    pub games: u32,
    pub snow_games: u32,
    pub rain_games: u32,
    pub freezing_games: u32,
    pub lightning_delays: u32,
    pub weather_moves: u32,
    pub weather_cancels: u32,
    pub opt_outs: u32,
    pub bowl_practice_gain: f64,
    pub four_game_redshirts: u32,
    pub redshirt_tricks: u32,
    pub spring_notices: u32,
    pub spring_breakouts: u32,
    pub spring_fizzles: u32,
    pub hs_games: u32,
    /// High school games played on the match engine, and their team totals
    /// (each game counted once per team).
    pub hs_engine_games: u32,
    pub hs_totals: program::SeasonTotals,
    pub hs_forfeits: u32,
    /// Of the forfeits, games already played that a state association took
    /// back (`hs_year::forfeit`).
    #[serde(default)]
    pub hs_taken_back: u32,
    pub hs_no_contests: u32,
    pub hs_grade_outs: u32,
    /// High schoolers and class credit (`classes::school::credit`): past
    /// what they may miss, let off by the committee, lost credit, won some
    /// back, sat for it, and seniors who didn't graduate with their class.
    #[serde(default)]
    pub hs_credit_over: u32,
    #[serde(default)]
    pub hs_credit_let: u32,
    #[serde(default)]
    pub hs_credit_lost: u32,
    #[serde(default)]
    pub hs_credit_back: u32,
    #[serde(default)]
    pub hs_credit_outs: u32,
    #[serde(default)]
    pub hs_not_graduated: u32,
    pub hs_homecomings: u32,
    pub hs_senior_nights: u32,
    pub hs_all_state: u32,
    pub heat_limited_days: u32,
    /// Recruiting counters, commitments through signings, belong to the
    /// season whose class signs: a February signing day that falls after
    /// the Super Bowl still counts in its season's log.
    pub commits: u32,
    pub commits_by_month: [u32; 12],
    pub decommits: u32,
    /// Commitments an AI staff pushed off for a transfer at their spot
    /// (`portal_room`), among the decommits.
    #[serde(default)]
    pub commits_pushed: u32,
    /// Commitments an AI staff dropped before signing day for a clearly
    /// better recruit at their spot (`portal_room::moves_on`), among the
    /// decommits.
    #[serde(default)]
    pub commits_outgrown: u32,
    /// Commitments ended because the school's class had no place for them
    /// (hands-on J16), counted in `decommits` too and never as flips.
    #[serde(default)]
    pub no_place: u32,
    /// Offers AI staffs pulled over an injury or trouble, and commitments
    /// they ended for one (`recruit_risk`), the last among the decommits.
    #[serde(default)]
    pub offers_pulled: u32,
    #[serde(default)]
    pub commits_dropped: u32,
    /// Signees let out of their signing after their head coach left.
    #[serde(default)]
    pub signee_releases: u32,
    /// Walk-ons put on scholarship in fall camp (topic 5.4).
    pub walk_on_scholarships: u32,
    /// Students who made a team at an open tryout (topic 5.5).
    pub tryouts: u32,
    /// After February's signing day (lane B): signings on the late signing
    /// days by division (high school and prep players, junior college
    /// movers), the recruits still looking the day after signing day, portal
    /// entrants who landed after signing day and those still looking at
    /// fall camp, and walk-ons you put on scholarship or kept at your tryout.
    #[serde(default)]
    pub signed_after: [[u32; 2]; data::DIVISION_COUNT],
    #[serde(default)]
    pub late_pool: u32,
    #[serde(default)]
    pub portal_landed_after: u32,
    #[serde(default)]
    pub portal_unplaced_at_camp: u32,
    pub graduates: u32,
    pub graduate_transfers: u32,
    pub flips: u32,
    pub signed_early: u32,
    pub signed_late: u32,
    /// Scholarship signees by division (FBS, FCS, small college, JUCO): [before February, February].
    pub signed_by_division: [[u32; 2]; data::DIVISION_COUNT],
    /// Dated recruiting actions (T5.3, T5.4): official visits, game-day
    /// unofficial visits, staff drop-ins at high schools.
    pub official_visits: u32,
    pub unofficial_visits: u32,
    pub drop_ins: u32,
    pub early_enrollees: u32,
    pub declared: u32,
    pub withdrew: u32,
    /// Early entry by the December round (index round - 1, the last
    /// projected undrafted): [underclassmen read, declared, withdrew].
    #[serde(default)]
    pub entry_by_round: [[u32; 3]; 8],
    /// Declared underclassmen who had their degree (the NFL lists them
    /// apart from those granted special eligibility).
    #[serde(default)]
    pub declared_graduates: u32,
    /// Early entrants by the round they were drafted in (index 7: undrafted).
    #[serde(default)]
    pub early_drafted: [u32; 8],
    /// Declarations and withdrawals by day (part B 20): the title game's
    /// players declare and withdraw late.
    pub declared_by_day: Vec<(crate::calendar::Date, u32)>,
    pub withdrew_by_day: Vec<(crate::calendar::Date, u32)>,
    pub portal_entries: u32,
    /// Portal entrants by the division they left (part B 10).
    pub portal_by_division: [u32; data::DIVISION_COUNT],
    pub portal_by_day: Vec<(crate::calendar::Date, u32)>,
    pub portal_landed: u32,
    /// NIL Go's year (the new NIL scheme, item 10): third-party deals
    /// reviewed and denied, their dollars, and the denied money that moved
    /// into football's revenue share (item 11).
    #[serde(default)]
    pub nil_go_reviewed: u32,
    #[serde(default)]
    pub nil_go_denied: u32,
    #[serde(default)]
    pub nil_go_reviewed_money: f64,
    #[serde(default)]
    pub nil_go_denied_money: f64,
    #[serde(default)]
    pub nil_go_moved: f64,
    /// Multi-year deals (the new NIL scheme, item 12): recruits signed on
    /// one (and by stars), their whole money, terms cut short by the bound
    /// on later budgets, transfers landed on one, multi-year deals raised
    /// to keep a man, and buyouts paid when one transferred out.
    #[serde(default)]
    pub nil_multi: u32,
    #[serde(default)]
    pub nil_multi_stars: [u32; 6],
    #[serde(default)]
    pub nil_multi_money: f64,
    #[serde(default)]
    pub nil_multi_bound: u32,
    #[serde(default)]
    pub nil_multi_transfers: u32,
    #[serde(default)]
    pub nil_buyouts: u32,
    #[serde(default)]
    pub nil_buyout_money: f64,
    pub portal_returned: u32,
    pub whispers: u32,
    pub sit_out_transfers: u32,
    pub spring_ineligible: u32,
    pub fall_ineligible: u32,
    /// Men out for the fall for grades who left their school for a junior
    /// college, and those who left football (`grades::ruled_out`).
    #[serde(default)]
    pub grades_to_juco: u32,
    #[serde(default)]
    pub grades_left: u32,
    /// Signees whose final transcript changed what they signed as
    /// (`qualify`): couldn't enroll, sat the first year, or cleared after
    /// all.
    #[serde(default)]
    pub signees_not_qualified: u32,
    #[serde(default)]
    pub signees_academic_redshirt: u32,
    #[serde(default)]
    pub signees_qualified_late: u32,
    /// Division I players who owed games at the start of the season for
    /// passing under 9 hours the fall before (`grades::nine_hour_games`).
    #[serde(default)]
    pub nine_hour_sits: u32,
    pub combine_invites: u32,
    pub all_star_invites: u32,
    /// College all-star invitations turned down (part C 5).
    pub all_star_declined: u32,
    pub huge_by_team: Vec<(usize, u32)>,
    pub rule_changes: Vec<String>,
    pub nfl_games: u32,
    pub nfl_preseason_games: u32,
    /// Huge games per NFL team in the season (the stakes test).
    pub nfl_huge_by_team: Vec<u32>,
    /// The long roads (A3, final build): medical hardship waivers, sixth
    /// years, COVID-year players who came back and who didn't, missions and
    /// military terms begun, players back from either, and players who moved
    /// up two levels or from NAIA and Division III.
    #[serde(default)]
    pub medical_hardships: u32,
    #[serde(default)]
    pub sixth_years: u32,
    #[serde(default)]
    pub covid_returns: u32,
    #[serde(default)]
    pub covid_declined: u32,
    #[serde(default)]
    pub missions: u32,
    #[serde(default)]
    pub enlisted: u32,
    #[serde(default)]
    pub returned: u32,
    /// Academy graduates drafted who serve before they play, and those who
    /// came back from it to the pros (`ncaa::active_first`).
    #[serde(default)]
    pub service_picks: u32,
    #[serde(default)]
    pub service_returns: u32,
    #[serde(default)]
    pub moved_up_far: u32,
    /// College players through the year's development step, and those in
    /// off-field trouble there, suspended or dismissed (minor bug 112:
    /// today's rosters have lost the dismissed, so the rate read low).
    #[serde(default)]
    pub college_rolled: u32,
    #[serde(default)]
    pub college_trouble: u32,
    /// Blue chips' verbal commitments March to November (4 and 5 stars on
    /// the services' read), and theirs broken before signing (reopened,
    /// pulled, flipped, fallen through): the real figure is the top 100's
    /// (minor bug 270: the check read every level's, where most late
    /// commitments by lower recruits never break).
    #[serde(default)]
    pub blue_verbal: u32,
    #[serde(default)]
    pub blue_broken: u32,
    /// Summer verbals given before the recruit's own day because the
    /// school he held led his race by his bar (thread "Make AI schools
    /// offer on real days").
    #[serde(default)]
    pub bar_commits: u32,
    /// The days staffs put on offers, by the program's division: set, said
    /// yes to, passed with the place or the extra gone, passed and left out
    /// after all, moved back (exploding offers, `deadlines::Counted`).
    #[serde(default)]
    pub offer_dates: [[u32; 5]; data::DIVISION_COUNT],
    /// Blue chips signed (4 and 5 stars on the services' read, high school
    /// and prep recruits), and those of them who committed to the school
    /// they signed with before September 1 of the senior year (thread "Get
    /// blue chips committing on time": counted at signing, since an early
    /// enrollee's signing is gone once he is on campus).
    #[serde(default)]
    pub blue_signed: u32,
    #[serde(default)]
    pub blue_signed_summer: u32,
}

/// Where the manager works (N58): his level, and his NFL team, college
/// program or high school, or his club in another league.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Seat {
    pub level: crate::calendar::Level,
    pub nfl_team: Option<usize>,
    /// Your college program's index, or your high school's for a high
    /// school seat: read it through `college` or `school`.
    pub program: Option<usize>,
    /// A club in another pro league (`Level::Other`; later extras topic 5),
    /// by its franchise in `world::pro::other`.
    #[serde(default)]
    pub other: Option<usize>,
}

impl Seat {
    /// Whether a moment matters to him: his own team, or his level. An
    /// event's program is a college program, so it is his own only when he
    /// coaches in college (a high school seat keeps its school there).
    pub fn cares(&self, e: &crate::calendar::Event) -> bool {
        e.level == self.level
            || (e.program.is_some() && e.program == self.college())
            || (e.nfl_team.is_some() && e.nfl_team == self.nfl_team)
    }

    /// Your college program, when you coach in college. `program` holds a
    /// high school's index for a high school seat, which is no college's, so
    /// every read that means a college goes through here.
    pub fn college(&self) -> Option<usize> {
        self.program.filter(|_| self.level == crate::calendar::Level::College)
    }

    /// Your high school, when you coach one (`program` read as a school).
    pub fn school(&self) -> Option<usize> {
        self.program.filter(|_| self.level == crate::calendar::Level::HighSchool)
    }
}

/// Years before recorded history, used to fill high school and college rosters.
pub const SPIN_UP_YEARS: u32 = 12;

impl World {
    /// What it took last draft to go in rounds 1-2 and in rounds 3-4, as
    /// overall bars (a public fact: who went where and how they played).
    pub fn draft_bars(&self) -> Option<(f64, f64)> {
        self.draft_bars
    }

    /// The world's first season: the spin-up years before recorded history.
    pub fn first_year(&self) -> i32 {
        self.options.start_year - self.options.history_years as i32 - SPIN_UP_YEARS as i32
    }

    /// Builds the world and its hidden history. The save then starts at
    /// `options.start_year`.
    pub fn new(options: WorldOptions) -> World {
        World::new_watched(options, |_, _| {})
    }

    /// `new`, calling `each` after every season with the world and the
    /// season's seconds (tools time the build year by year).
    pub fn new_watched(options: WorldOptions, mut each: impl FnMut(&World, f64)) -> World {
        World::new_stoppable(options, |w, s| {
            each(w, s);
            true
        })
        .expect("never stopped")
    }

    /// `new_watched`, where `each` says whether to go on: false stops the
    /// build after that season and gives nothing (the game's Stop button).
    pub fn new_stoppable(options: WorldOptions, each: impl FnMut(&World, f64) -> bool) -> Option<World> {
        World::new_logged(options, None, each)
    }

    /// `new_stoppable`, writing the world log into `log` as the history is
    /// played (world reader lane R2). The log stays attached to the world.
    pub fn new_logged(
        options: WorldOptions,
        log: Option<wlog::WorldLog>,
        each: impl FnMut(&World, f64) -> bool,
    ) -> Option<World> {
        World::new_recorded(options, log, None, each)
    }

    /// `new_logged`, writing each closed season's tallies into `tallies`
    /// (the folder beside the world file, lane NB1) as the history is
    /// played, instead of holding them in memory.
    pub fn new_recorded(
        options: WorldOptions,
        log: Option<wlog::WorldLog>,
        tallies: Option<&std::path::Path>,
        each: impl FnMut(&World, f64) -> bool,
    ) -> Option<World> {
        let mut w = World::begin_recorded(options, log, tallies);
        w.play_history(each).then_some(w)
    }

    /// The world before its history plays (`play_history`), with its log
    /// and tallies attached as in `new_recorded`.
    pub fn begin_recorded(
        options: WorldOptions,
        log: Option<wlog::WorldLog>,
        tallies: Option<&std::path::Path>,
    ) -> World {
        let mut w = World::empty(options);
        let first = w.year;
        w.programs.iter_mut().for_each(|p| p.opens = first);
        if let Some(log) = log {
            w.attach_log(log);
        }
        if let Some(dir) = tallies
            && let Err(e) = w.attach_tallies(dir)
        {
            eprintln!("tallies: kept in memory ({e})");
        }
        open_past::begin(&mut w);
        // Older high school classes already in school when the clock starts.
        for age in [17, 16, 15] {
            w.add_class_aged(age);
        }
        // Pipelines and staff ties are the world's own state, not records:
        // they grow through the spin-up, so the first recorded classes are
        // recruited with them (minor bug 131: a short world's draft classes
        // were all recruited blind, and too many went to FCS).
        program::seed_pipelines(&mut w);
        w
    }

    /// Seasons the history still has to play before `options.start_year`:
    /// the spin-up's, then the recorded ones. 0 once the world is built.
    pub fn history_left(&self) -> u32 {
        // A Jan 1 world's history ends on January 1 of the start year.
        if self.options.stop_jan1 && self.today >= self.jan1() {
            return 0;
        }
        (self.options.start_year - self.year).max(0) as u32
    }

    /// The Jan 1 start's morning: January 1 of the start year, in the last
    /// history season's winter, the day before its January portal.
    pub fn jan1(&self) -> crate::calendar::Date {
        crate::calendar::Date::ymd(self.options.start_year, 1, 1)
    }

    /// Plays the world on, a whole day at a time, to the morning of `d`
    /// (nothing of that day played yet), calling `each` after every day:
    /// false from it stops there. True once the world stands on `d`. The
    /// Jan 1 start plays a library world on this way once (the game keeps
    /// the result as its own world). Every team's tapes of the season are
    /// kept, as the last history season's are.
    pub fn play_on_to(&mut self, d: crate::calendar::Date, mut each: impl FnMut(&World) -> bool) -> bool {
        let tapes = self.world_tapes;
        self.world_tapes = self.recording;
        while self.today < d {
            self.advance_day();
            if !each(self) {
                self.world_tapes = tapes;
                return false;
            }
        }
        self.world_tapes = tapes;
        true
    }

    /// Plays the history's seasons left, calling `each` after each one:
    /// true once the history is done, false when `each` stopped it. A world
    /// stopped between seasons and written to a file (`save::write_world`)
    /// carries on from that file where it stopped, the same as if it never
    /// stopped: the world build runs over two GitHub jobs this way (NB13).
    /// A Jan 1 world's last season stops on the morning of January 1.
    pub fn play_history(&mut self, mut each: impl FnMut(&World, f64) -> bool) -> bool {
        let recorded_from = self.first_year() + SPIN_UP_YEARS as i32;
        while self.history_left() > 0 {
            if !self.recording && self.year >= recorded_from {
                self.start_recording();
            }
            let t = std::time::Instant::now();
            // The last history season keeps every team's last tapes.
            let last = self.year + 1 == self.options.start_year;
            self.world_tapes = self.recording && last;
            if last && self.options.stop_jan1 {
                let jan1 = self.jan1();
                while self.today < jan1 {
                    self.advance_day();
                }
            } else {
                self.advance_year();
            }
            self.world_tapes = false;
            if !each(self, t.elapsed().as_secs_f64()) {
                return false;
            }
        }
        // A world with no recorded years still ends its spin-up recording.
        if !self.recording {
            self.start_recording();
        }
        true
    }

    /// The spin-up is over: recorded history starts.
    pub(crate) fn start_recording(&mut self) {
        self.recording = true;
        self.tallies.season = self.year;
        for p in self.programs.iter_mut() {
            p.prestige_start = p.prestige;
        }
        program::seed_pipelines(self);
        // Whatever the spin-up made of it, the option starts where it
        // really was that season.
        option_staff::start(self);
    }

    /// The world with programs, schools and staffs but no players or history yet.
    pub fn empty(options: WorldOptions) -> World {
        let mut rng = Rng::new(options.seed);
        let seed = options.seed;
        let mut programs: Vec<Program> = Vec::new();
        // Every program starts as it really was in the world's first season
        // (college history), or as it was when it first fielded a team, so
        // Boise State starts in Division I-AA and grows. Programs that
        // dropped football since 1984 play their real years.
        let first = options.start_year - options.history_years as i32 - SPIN_UP_YEARS as i32;
        let recorded_from = first + SPIN_UP_YEARS as i32;
        let rows = data::COLLEGES.iter().map(|r| (r, false)).chain(data::DROPPED_COLLEGES.iter().map(|r| (r, true)));
        for (row, dropped) in rows {
            let id = programs.len();
            let today = data::HISTORY_LAST + 1;
            let mut probe = program::program_from_row(id, row, today, seed, &mut Rng::new(0));
            probe.set_history(dropped);
            let status = (first.max(data::HISTORY_FIRST)..=today).find_map(|y| probe.real_status(y).map(|s| (y, s)));
            let mut start = row.clone();
            let mut since = today;
            if let Some((y, (d, c))) = status {
                start.division = d;
                start.conference = c;
                since = y;
            }
            let mut p = program::program_from_row(id, &start, since, seed, &mut rng);
            p.base = probe.base.clone();
            p.set_history(dropped);
            // Its title count holds the real titles until the world's own
            // record begins (minor bug 295): the spin-up seasons aren't
            // recorded, so their real titles stand in, and a world with more
            // than 42 years of history doesn't count its recorded seasons
            // twice. Tradition keeps the titles before it starts.
            p.titles_before = data::titles_before(&row.name, recorded_from);
            p.titles = p.titles_before.iter().sum();
            // Its facilities from its real buildings as they stood that
            // season, not from its seats (facilities lane item 1).
            if let Some(f) = buildings::number(&p, since) {
                p.facilities = f;
            }
            programs.push(p);
        }
        // Colleges without a team that may start one after 2026 (SK68) wait
        // in the list like a dropped program, on their own stream: real
        // ones, then small colleges in growing towns.
        let mut cand_rng = Rng::new(seed ^ 0x0CA4_D1D0);
        let generated = new_teams::college::generated(seed);
        for row in data::CANDIDATE_COLLEGES.iter().chain(generated.iter()) {
            if programs.iter().any(|p| p.real_name == row.name) {
                continue;
            }
            let mut p = program::program_from_row(programs.len(), row, data::HISTORY_LAST + 1, seed, &mut cand_rng);
            p.set_history(true);
            programs.push(p);
        }
        let mut high_schools = Vec::new();
        let mut states = Vec::new();
        let total_programs: f64 = data::STATES.iter().map(|s| s.programs as f64).sum();
        for row in data::STATES.iter() {
            let idx = geo::state_index(&row.code).unwrap_or(0);
            let schools = high_school::generate_state_schools(idx, row, options.scale, high_schools.len(), &mut rng);
            let ids: Vec<usize> = schools.iter().map(|s| s.id).collect();
            high_schools.extend(schools);
            states.push((idx, row, ids));
        }
        let mut infos: Vec<StateInfo> = (0..51)
            .map(|i| StateInfo {
                code: geo::STATE_CENTERS[i].0.to_string(),
                transfer: TransferRule { sit_out: 0.5, free_once: false, move_exempt: true },
                hs_nil: false,
                culture: 0.0,
                class_share: 0.0,
                schools: Vec::new(),
            })
            .collect();
        let total_signees: f64 = data::STATES.iter().map(|s| s.fbs_signees_per_year).sum();
        for (idx, row, ids) in states {
            let info = &mut infos[idx];
            info.transfer = high_school::transfer_rule(&row.transfer_rule);
            // Switched on in its first NIL season (`clock`, minor bug B19).
            info.hs_nil = false;
            info.class_share = state_share::of(idx).boys;
            info.culture = state_culture(row, total_signees, row.programs as f64 / total_programs);
            info.schools = ids;
        }
        let year = options.start_year - options.history_years as i32 - SPIN_UP_YEARS as i32;
        let mut areas: Vec<(usize, String)> = Vec::new();
        for s in high_schools.iter_mut() {
            // Schools in one county share a recruiting area (final build).
            let key = (s.state, if s.county.is_empty() { s.town.clone() } else { format!("{} County", s.county) });
            s.area = match areas.iter().position(|a| *a == key) {
                Some(k) => k,
                None => {
                    areas.push(key);
                    areas.len() - 1
                }
            };
        }
        // Ground's areas, as staffs split their states (lane G1a).
        ground::areas::place_schools(&mut high_schools);
        let overflow = overflow_by_state(&programs, year);
        let nfl = crate::league::make_league(&mut rng);
        let changes = crate::calendar::ChangeState::default();
        let dates = crate::calendar::YearDates::new(year);
        let mut w = World {
            options,
            year,
            states: infos,
            high_schools,
            programs,
            coaches: Vec::new(),
            people: Default::default(),
            alumni: Vec::new(),
            news: Vec::new(),
            signing_classes: Vec::new(),
            fbs_signees_by_state: [0; 51],
            areas,
            overflow,
            nfl,
            clubs: Vec::new(),
            nfl_book: pro::honors::NflBook::new(),
            draft_bars: None,
            rng,
            recording: false,
            world_tapes: false,
            hurt_pros: (Vec::new(), None),
            times: times::Times::default(),
            game_log: game_log::GameLog::default(),
            wlog: None,
            stats: records::StatBook::default(),
            marks: Default::default(),
            tallies: tally::Tallies::new(),
            draft_film: Default::default(),
            open_past: Default::default(),
            mix_rev: MIX_REV,
            frame_rev: FRAME_REV,
            train_rev: TRAIN_REV,
            nil_rev: nil_bid::NIL_REV,
            nil_book: Default::default(),
            portal_landings: Default::default(),
            leaves: Default::default(),
            pro_role_rev: pro::role::PRO_ROLE_REV,
            standing_rev: staff::STANDING_REV,
            option_rev: option_staff::REV,
            developer_rev: developer::DEVELOPER_REV,
            room_rev: room_read::ROOM_REV,
            room_norms: Default::default(),
            first_lift: Default::default(),
            first_lift_rev: spot_room::LIFT_REV,
            dev_gap_rev: dev_gap::DEV_GAP_REV,
            class_rank_rev: class_rank::CLASS_RANK_REV,
            system_norms: Default::default(),
            recruiting_log: RecruitingLog::default(),
            next_person: 1,
            today: dates.start,
            played: 0,
            names_changed: 0,
            people_edited: 0,
            typed_talks: false,
            live_coaches: Default::default(),
            paid_memo: Default::default(),
            usual_men: Default::default(),
            rules: changes.rules(year),
            dates,
            prev_dates: None,
            house_designated: false,
            calendar: crate::calendar::Calendar::default(),
            changes,
            college: None,
            college_prev: None,
            voters: Default::default(),
            hs_season: None,
            nfl_season: None,
            market: Default::default(),
            coach_window: None,
            late_windows: Vec::new(),
            window_programs: Vec::new(),
            act_signed: None,
            act: Default::default(),
            coach_follows: Vec::new(),
            recruit_weighs: Vec::new(),
            commit_book: None,
            log: CalendarLog { year, ..CalendarLog::default() },
            log_history: Vec::new(),
            event_history: Vec::new(),
            portal_pending: Vec::new(),
            portal_intents: Vec::new(),
            announcements: Vec::new(),
            portal_market: None,
            late_signing: None,
            nfl_champions: Vec::new(),
            nfl_seasons: Vec::new(),
            realign: Vec::new(),
            searches: Vec::new(),
            moved_cycle: std::collections::HashSet::new(),
            college_spread: season::COLLEGE_SPREAD,
            seat: None,
            folk: Default::default(),
            trends: Vec::new(),
            novelty: [[0.0; crate::game::playbook::FAMILY_COUNT]; data::DIVISION_COUNT],
            seat_games: Vec::new(),
            seat_depth: Vec::new(),
            seat_depth_log: Vec::new(),
            seat_focus: Vec::new(),
            seat_seen: Vec::new(),
            seat_book: Vec::new(),
            seat_minutes: Vec::new(),
            training: Default::default(),
            career: None,
            usual: Default::default(),
            live: None,
            gameday: Default::default(),
            charts: Default::default(),
            finance: finance::Finance { year_money: true, ..Default::default() },
            scouting: Default::default(),
            draft_run: None,
            formers: Default::default(),
            support_market: Default::default(),
            front_office: Default::default(),
            stories: stories::Stories::default(),
            others: Default::default(),
            faces_version: 1,
            level_scales: Vec::new(),
            storylines: Default::default(),
            legacy: Default::default(),
            following: Default::default(),
            plans: Default::default(),
            deals: Vec::new(),
            prev_polls: Vec::new(),
            nfl_prev: None,
            kept_schedules: Vec::new(),
            expansion: Default::default(),
            new_teams: Default::default(),
            lower: Default::default(),
            hunt: Default::default(),
            nfl_units: Vec::new(),
            results: crate::results::Book::default(),
            ground: Default::default(),
            capital: Default::default(),
            infractions: infractions::Infractions::new(),
            bars: Default::default(),
            apr: Default::default(),
            led: Vec::new(),
            prizes: Default::default(),
            qb_jobs: Vec::new(),
            qb_forms: Default::default(),
            battered: Default::default(),
            deadlines: Default::default(),
            fill_ins: Default::default(),
            kept: Default::default(),
        };
        // Every program's rooms from its number (Capital lane C2).
        capital::rooms::after_load(&mut w);
        staff::staff_everyone(&mut w);
        // The schools that ran the option that season.
        option_staff::start(&mut w);
        pro::fill_league(&mut w);
        systems::spring_install(&mut w);
        systems::set_spots(&mut w);
        for d in Division::ALL {
            let top = w.programs.iter().filter(|p| p.division == d).map(|p| p.prestige).fold(0.01, f64::max);
            for p in w.programs.iter_mut().filter(|p| p.division == d) {
                p.prestige_rel = p.prestige / top;
            }
        }
        for p in w.programs.iter_mut() {
            program::rebuild_footprint(p, &w.overflow, year);
        }
        w
    }

    /// One football year on the daily clock (section 4): from the day after
    /// one Super Bowl to the day after the next. Every system acts on its own
    /// real days (see `clock`).
    pub fn advance_year(&mut self) {
        clock::advance_year(self);
    }

    /// One day on the clock.
    pub fn advance_day(&mut self) {
        clock::advance_day(self);
    }

    /// A whole day: the rest of today, then on to your next stop (an open
    /// war room holds the clock).
    pub fn next_day(&mut self) {
        clock::next_day(self);
    }

    /// "Finish the day" after your game, once `next_day` has played the
    /// night: on to the morning after at 8 AM on your clock (sanity check
    /// J22).
    pub fn on_to_morning_after(&mut self) {
        clock::on_to_morning_after(self);
    }

    /// Continue (the six-part day): plays to your next section's first
    /// minute, or a live moment inside it, and stands there. Returns the
    /// world day it stopped on.
    pub fn continue_until_needed(&mut self) -> crate::calendar::Date {
        clock::continue_until_needed(self)
    }

    /// Plays on to world day `d` through day minute `m` (proofs and tools).
    pub fn run_to(&mut self, d: crate::calendar::Date, m: u16) {
        clock::run_to(self, d, m);
    }

    /// Holiday mode (T10): staff run things until `until`, passing the
    /// sections; it stops early for a huge moment. Returns the day it
    /// stopped on.
    pub fn holiday_to(&mut self, until: crate::calendar::Date) -> crate::calendar::Date {
        clock::holiday_to(self, until)
    }

    /// `holiday_to`, calling `each_day` at the first section of every new
    /// day it passes (read-only: the world plays the same days).
    pub fn holiday_to_with(
        &mut self,
        until: crate::calendar::Date,
        each_day: &mut dyn FnMut(&mut World),
    ) -> clock::Back {
        clock::holiday_to_with(self, until, each_day)
    }

    /// `holiday_to_with`, passing the huge moments of yours that fall on
    /// the days in `pass` (switched off in the holiday dialog, T3).
    pub fn holiday_plan(
        &mut self,
        until: crate::calendar::Date,
        pass: &[crate::calendar::Date],
        each_day: &mut dyn FnMut(&mut World),
    ) -> clock::Back {
        clock::holiday_plan(self, until, pass, each_day)
    }

    /// A holiday played a stop at a time (`clock::Holiday`): `holiday_plan`
    /// a screen can watch and end.
    pub fn holiday_start(&mut self, until: crate::calendar::Date, pass: &[crate::calendar::Date]) -> clock::Holiday {
        clock::Holiday::new(self, until, pass)
    }

    /// Sandbox mode's jump (a test tool): every day to `until` played as
    /// Continue plays it, staff running things, no early stop.
    pub fn jump_to(&mut self, until: crate::calendar::Date) -> crate::calendar::Date {
        clock::jump_to(self, until)
    }

    /// The college season's ranking releases so far: (day, poll, top 25).
    pub fn polls(&self) -> Vec<(crate::calendar::Date, &'static str, Vec<usize>)> {
        self.college.iter().flat_map(|c| c.polls.iter().map(|p| (p.date, p.kind.name(), p.top.clone()))).collect()
    }

    /// A state's high school season this year: first game, playoffs, finals.
    pub fn hs_state_dates(&self, code: &str) -> (crate::calendar::Date, crate::calendar::Date, crate::calendar::Date) {
        hs_year::state_season_dates(code, self.year)
    }

    /// This NFL season's playoff field: (seed, team), AFC and NFC mixed.
    pub fn nfl_playoff_field(&self) -> Vec<(usize, usize)> {
        self.nfl_season.as_ref().map_or(Vec::new(), nfl_year::playoff_field)
    }
}

impl World {
    /// Gives someone already in the world a new name, and counts it
    /// (`names_changed`).
    pub(crate) fn rename(&mut self, i: usize, name: String) {
        self.people[i].name = name;
        self.names_changed += 1;
    }

    /// What a reading kept for the day is keyed by: which world this is (its
    /// people list's own number, so another career or an earlier save on the
    /// same seed never reads this one's), the day, and how many times you
    /// changed someone's numbers since the world began (`people_edited`). The
    /// world's own steps only run as the day moves, so between them only your
    /// edits change a man's numbers.
    pub fn moment(&self) -> DayKey {
        (self.people.stamp().0, self.today.0, self.people_edited)
    }

    /// What a reading of the players' season records is kept by: this world,
    /// your edits and how many seasons are on record. A season's row is
    /// written at each development checkpoint, so this moves when a year's
    /// growth lands and stands still the rest of the year. It walks every
    /// person: look once a day (`moment`), not at every read.
    pub fn records_key(&self) -> RecordsKey {
        let rows = self.people.par_iter().map(|p| p.player.history.len() as u64).sum();
        (self.people.stamp().0, self.people_edited, rows)
    }

    /// Memory tooling: the people list's spare capacity, then drops one
    /// part of every person by name (`memory_check`).
    #[cfg(feature = "debug")]
    pub fn debug_people_capacity(&self) -> (usize, usize) {
        (self.people.len(), self.people.capacity())
    }

    #[cfg(feature = "debug")]
    pub fn debug_drop_people_part(&mut self, part: &str) {
        for p in self.people.iter_mut() {
            match part {
                "story" => p.bg.story = Vec::new(),
                "name" => p.name = String::new(),
                "position history" => p.player.position_history = Vec::new(),
                "college staff" => p.college_staff = Vec::new(),
                "path" => p.path = Vec::new(),
                "calendar lists" => {
                    p.cal.lean_events = Vec::new();
                    p.cal.offers = Vec::new();
                    p.cal.visits = Vec::new();
                    p.cal.early_offers = Vec::new();
                }
                _ => {}
            }
        }
    }

    /// Memory tooling (`memory_season`): drops one of the world's inner
    /// stores by name, so a tool can weigh it. Never called by the game.
    #[doc(hidden)]
    pub fn memory_drop_store(&mut self, name: &str) {
        match name {
            "college season" => self.college = None,
            "last college season" => self.college_prev = None,
            "high school season" => self.hs_season = None,
            "NFL season" => self.nfl_season = None,
            "last NFL season" => self.nfl_prev = None,
            "deals" => self.deals = Vec::new(),
            "kept schedules" => self.kept_schedules = Vec::new(),
            "portal market" => self.portal_market = None,
            "announcements" => self.announcements = Vec::new(),
            "searches" => self.searches = Vec::new(),
            _ => {}
        }
    }

    /// A program as the match engine sees it today (trial tooling only).
    #[cfg(feature = "debug")]
    pub fn debug_game_team(&self, prog: usize) -> Option<crate::game::GameTeam> {
        season::game_team(self, &self.programs[prog])
    }

    /// A program's team as this college season's games played it (built
    /// when the season started), else as the engine sees it today (trial
    /// tooling only: `match_check` plays a world's own college teams).
    #[cfg(feature = "debug")]
    pub fn debug_season_team(&self, prog: usize) -> Option<crate::game::GameTeam> {
        let season = self.college.as_ref().and_then(|c| {
            let mut t = c.teams.get(prog).cloned().flatten()?;
            t.league = college::league_of(self, c, prog);
            Some(t)
        });
        season.or_else(|| self.debug_game_team(prog))
    }

    /// A high school's team as the match engine sees it this week (trial
    /// tooling only: `ab_check` changes bodies on the world's own rosters).
    #[cfg(feature = "debug")]
    pub fn debug_hs_team(&self, school: usize) -> Option<crate::game::GameTeam> {
        hs_year::seat_team(self, school)
    }

    /// This college season's games, played or to come and not called off:
    /// (home, away, at a neutral site, a regular-season game) (trial
    /// tooling only).
    #[cfg(feature = "debug")]
    pub fn debug_college_games(&self) -> Vec<(usize, usize, bool, bool)> {
        self.college.as_ref().map_or_else(Vec::new, |c| {
            c.games
                .iter()
                .filter(|g| !g.played.is_some_and(|p| p.cancelled))
                .map(|g| (g.home, g.away, g.site.is_some(), g.kind == schedule::GameKind::Regular))
                .collect()
        })
    }

    /// An NFL club's game-day team as the match engine sees it today, each
    /// player with his whole person (trial tooling only: `ab_check` changes
    /// bodies on the world's own rosters).
    #[cfg(feature = "debug")]
    pub fn debug_nfl_team(&self, club: usize) -> Option<(crate::game::GameTeam, Vec<Player>)> {
        let side = pro::games::game_side(self, club)?;
        let people = side
            .team
            .players
            .iter()
            .map(|gp| side.who.get(&gp.id).map(|&(i, _)| self.people[i].player.clone()))
            .collect::<Option<Vec<_>>>()?;
        Some((side.team, people))
    }

    /// A person's place in `people` by player id. Ids are handed out in
    /// turn (`next_person`) and the list is only appended to or retained,
    /// so it stays in id order and a binary search finds anyone in about
    /// twenty reads; a whole-list map or scan reads every person, about 1.8
    /// GB on a full world (speed lane SP4). None: he has left the world.
    pub fn person_at(&self, id: u32) -> Option<usize> {
        let at = |k: usize| self.people[k].player.id;
        // `lo..hi` may still hold him; `first` and `last` are the ids at its
        // ends. Ids run up through the people nearly evenly, so a guess by
        // where his falls between the two lands close: each look at a person
        // is a read from far memory, and halving over a million of them
        // takes 20.
        let (mut lo, mut hi) = (0, self.people.len());
        if hi == 0 || id < at(0) || id > at(hi - 1) {
            return None;
        }
        let (mut first, mut last) = (at(0), at(hi - 1));
        let mut halve = false;
        while hi - lo > 8 {
            let mid = if halve || last <= first {
                lo + (hi - lo) / 2
            } else {
                let share = u64::from(id.saturating_sub(first)) * (hi - 1 - lo) as u64 / u64::from(last - first);
                (lo + share as usize).min(hi - 1)
            };
            let x = at(mid);
            if x == id {
                return Some(mid);
            }
            let before = hi - lo;
            if x < id {
                (lo, first) = (mid + 1, x);
            } else {
                (hi, last) = (mid, x);
            }
            // A guess that hardly narrowed it: halve once.
            halve = !halve && hi - lo > before / 2;
        }
        (lo..hi).find(|&k| at(k) == id)
    }

    /// A finder for many lookups at once (`PersonFinder`).
    pub fn person_finder(&self) -> PersonFinder {
        PersonFinder::new(self)
    }

    pub fn program_name(&self, id: usize) -> &str {
        self.programs[id].name(self.options.names)
    }

    pub fn school_name(&self, id: usize) -> &str {
        let s = &self.high_schools[id];
        match self.options.names {
            NameMode::Real => &s.name,
            NameMode::Fictional => &s.fictional_name,
        }
    }

    fn add_class(&mut self) {
        let start = self.people.len();
        self.add_class_aged(14);
        // The famous men's sons and nephews among them (GR42).
        following::names(self, start);
    }

    pub fn add_class_aged(&mut self, age: u32) {
        let size = (250_000.0 * self.options.scale).round() as usize;
        let year = self.year;
        let mut kids: Vec<(usize, usize, u32)> = Vec::with_capacity(size);
        // Which state and school each kid grows up at, drawn on the world stream.
        let state_weights: Vec<(usize, f64)> = (0..51).map(|s| (s, self.states[s].class_share)).collect();
        // Each state's schools with their running pool (HS1): a boy grows
        // up at a school by its share of the state's football boys, which
        // follows its enrollment (`high_school::pool_weight`). A boarding
        // academy has no neighbourhood: it recruits its classes (bug 126).
        let pools: Vec<(Vec<usize>, Vec<f64>)> = self
            .states
            .iter()
            .map(|st| {
                let mut total = 0.0;
                st.schools
                    .iter()
                    .filter(|&&h| !recruiting::boarding(&self.high_schools[h]))
                    .map(|&h| {
                        total += high_school::pool_weight(self.high_schools[h].enrollment);
                        (h, total)
                    })
                    .unzip()
            })
            .collect();
        for _ in 0..size {
            let s = self.rng.weighted(&state_weights);
            let (ids, run) = &pools[s];
            let Some(&total) = run.last() else { continue };
            let u = self.rng.next() * total;
            let k = run.partition_point(|&c| c <= u).min(ids.len() - 1);
            kids.push((s, ids[k], self.rng.next_u32()));
        }
        let first_id = self.next_person;
        self.next_person += kids.len() as u32;
        let seed_world = self.options.seed;
        let schools = &self.high_schools;
        let towns = town_mix::all(schools, &self.states);
        let start = self.people.len();
        // Grow by exactly the class (section 8, memory): doubling a list of
        // 850,000 people reserved room for two million. The class is built
        // straight into that room, in order, not in a list of its own first
        // (final build: 0.45 GB less at the peak of the summer).
        self.people.reserve_exact(kids.len());
        self.people.par_extend(kids.par_iter().enumerate().map(|(k, &(s, hs, seed))| {
            new_kid(seed_world, s, &schools[hs], &towns[s], hs, seed, first_id + k as u32, age, year, None)
        }));
        self.learn_openly(start);
        // The family weighs football at 14 (HS2): a few leave the school
        // they were drawn to for a stronger football school.
        school_choice::choose(self, start);
        self.draw_home_ties(start);
        self.place_new_class(start);
        // The sports each plays besides football, on the spot his staff gave
        // him: keyed, so no draw moves. An open career's boys have theirs:
        // they set where he starts.
        self.people[start..].par_iter_mut().filter(|p| !p.sports.decided()).for_each(|p| {
            p.sports = crate::training::sports::draw(&p.player, seed_world);
        });
    }

    /// The boys from `start` on join an open career: his past sets where he
    /// starts, and from his first day he learns without a ceiling and is
    /// judged without one.
    fn learn_openly(&mut self, start: usize) {
        if self.open_development() {
            let (states, seed) = (&self.states, self.options.seed);
            self.people[start..].par_iter_mut().for_each(|p| {
                p.sports = crate::training::sports::draw(&p.player, seed);
                let culture = states[p.home_state].culture;
                roots::start(&mut p.player, culture, p.family.bloodline, p.sports, roots::Road::Football);
            });
        }
    }

    /// Your career starts with Open development (Cain, 2026-12-24): from
    /// today every player learns without a ceiling. The ratings he has stay
    /// (a boy in high school gets what his ceiling still had coming, spread
    /// over his class: `roots::keep_promise`), a past is drawn to fit them,
    /// and a skill project of the years before ends, so it takes none of his
    /// coaches' time.
    pub fn start_open_development(&mut self) {
        if open_past::hand_over(self) {
            return;
        }
        let (usual, fire) = (crate::training::hours::usual(self), crate::training::hours::usual_fire(self));
        let rooms = crate::training::hours::spots(self, usual).1;
        let Some(career) = &mut self.career else { return };
        career.open_development = true;
        career.usual_drive = Some(usual);
        career.usual_fire = Some(fire);
        career.rooms = Some(rooms);
        for p in &mut self.people {
            crate::progression::end_project(&mut p.player);
        }
        let stands = roots::stand(self.people.iter().map(|p| &p.player));
        let states = &self.states;
        self.people.par_iter_mut().zip(stands).for_each(|(p, stands)| {
            roots::recall(&mut p.player, states[p.home_state].culture, p.family.bloodline, p.sports, stands);
            roots::keep_promise(&mut p.player, stands);
        });
        crate::training::jobs::open_day(self);
        // Its drafts go by what a man has done (Cain, 2026-12-25). One
        // under way ends as it began (`grade::draft_over`).
        if self.draft_run.is_none() && self.scouting.live.is_none() {
            grade::start(self);
        }
    }

    /// A boy out of another sport who comes out for football at your
    /// school (SK22): made like any new boy, keyed, with the tools his sport
    /// built and the football skills of someone who never played. `sport` is
    /// the one he keeps playing (None: he gave it up for football). Ids rise
    /// along the list, so he goes on the end. Returns his place.
    #[allow(clippy::too_many_arguments)]
    pub fn add_athlete(
        &mut self,
        hs: usize,
        name: &str,
        ethnicity: ethnicity::Ethnicity,
        class_of: i32,
        key: u64,
        pos: crate::positions::Position,
        built: &[crate::attributes::Attr],
        z: f64,
        sport: Option<crate::training::sports::Sport>,
    ) -> usize {
        use crate::attributes::{Attr, Category};
        let s = self.high_schools[hs].state;
        let id = self.next_person;
        self.next_person += 1;
        // His whole-year age is his classmates': this season's until his
        // state's season starts and the year's development lands, the coming
        // season's after it (minor bug 175). Last year's finished season still
        // reads developed until this year's dates are drawn, so the flag only
        // counts for this year's season.
        let developed = self
            .hs_season
            .as_ref()
            .and_then(|x| x.states.get(s))
            .is_some_and(|x| x.developed && x.start.year() == self.year);
        let season = if developed { self.year + 1 } else { self.year };
        let age = (season + 18 - class_of).clamp(14, 18) as u32;
        let seed = (key ^ (key >> 32)) as u32 ^ 0x5A7E;
        // His name and his group are known already.
        let towns = town_mix::StateMix::default();
        let mut p = new_kid(self.options.seed, s, &self.high_schools[hs], &towns, hs, seed, id, age, season, Some(z));
        p.name = name.to_string();
        p.ethnicity = ethnicity;
        p.class_of = class_of;
        let open = self.open_development();
        if open {
            // He begins today: his start says what he never learned.
            let culture = self.states[p.home_state].culture;
            let keeps = sport.map_or_else(Default::default, |x| crate::training::sports::Sports::default().with(x));
            roots::start(&mut p.player, culture, p.family.bloodline, keeps, roots::Road::Other);
        }
        let a = &mut p.player.attributes;
        for x in Attr::ALL {
            let v = a.get(x);
            if built.contains(&x) {
                a.set(x, (v + 6.0).min(crate::attributes::RATING_BOUND));
            } else if !open && !matches!(x.category(), Category::Physical | Category::Mental) {
                // Football skills he never learned.
                a.set(x, (v * 0.8).max(1.0));
            }
        }
        // His sport's spot, on his card with its spot and its weight (it was
        // written over his position alone: see `athlete::set_position`).
        crate::athlete::set_position(&mut p.player, pos);
        p.sports = crate::training::sports::draw(&p.player, self.options.seed);
        // He still plays the sport he came from.
        if let Some(x) = sport {
            p.sports = p.sports.with(x);
        }
        let start = self.people.len();
        self.people.push(p);
        // He is on the team from today, so his state's season start develops
        // him with it: the AI's August 1 athletes came after the class day's
        // rosters and missed their first season's step, a year behind their
        // birth date ever after (minor bug 175).
        if !self.high_schools[hs].roster.contains(&start) {
            self.high_schools[hs].roster.push(start);
        }
        self.draw_home_ties(start);
        start
    }

    /// Each new boy's pull to stay in his state and the team he grew up
    /// cheering for (fix list 2.2, 2.3), on keyed draws and his family
    /// (minor bug 89). Proposed, not
    /// confirmed: a quarter feel no pull, half a little (0.02-0.08), a
    /// quarter a lot (0.10-0.25). Four in five grew up with a team in their
    /// own state, picked by fan base and tradition; the rest with a national
    /// brand (and every boy in a state without one).
    fn draw_home_ties(&mut self, start: usize) {
        let seed = self.options.seed as u64;
        let (by_state, national) = self.fan_bases();
        let pick = by_fans;
        // Who feels the pull comes from his family as much as from chance
        // (minor bug 89): a settled home, and a parent or grandparent making
        // the choice, keep a boy closer. Read against his own class, so each
        // band keeps its share; a boy added alone draws by chance (proposed,
        // not confirmed: family 0.6 of the draw's spread).
        let rooted = |p: &Person| {
            p.bg.home_stability
                + if matches!(p.family.decider, background::Decider::Parent | background::Decider::Grandparent) {
                    0.15
                } else {
                    0.0
                }
        };
        let n = self.people.len() - start;
        let mean = self.people[start..].iter().map(rooted).sum::<f64>() / n.max(1) as f64;
        let sd = (self.people[start..].iter().map(|p| (rooted(p) - mean).same_powi(2)).sum::<f64>() / n.max(1) as f64)
            .sqrt();
        let fam: f64 = if n >= 50 && sd > 1e-6 { 0.6 } else { 0.0 };
        for person in &mut self.people[start..] {
            let id = person.player.id as u64;
            let z = (1.0 - fam * fam).sqrt() * finance::probit(season::key_uniform(seed ^ 0x57A1, id))
                + if fam > 0.0 { fam * (rooted(person) - mean) / sd } else { 0.0 };
            let u = crate::athlete::phi(z);
            // Sized against the real home-state shares (fix list 2.8: FBS
            // median 37%, p10 15%, p90 65%); a first pass at 0-0.25 gave a
            // median of 20% (proposed, not confirmed).
            person.stay_home = if u < 0.2 {
                0.0
            } else if u < 0.65 {
                0.04 + 0.10 * season::key_uniform(seed ^ 0x57A2, id)
            } else {
                0.15 + 0.25 * season::key_uniform(seed ^ 0x57A3, id)
            };
            let local = &by_state[person.home_state];
            let list = if local.is_empty() || season::key_uniform(seed ^ 0x57A4, id) < 0.2 { &national } else { local };
            person.childhood_team =
                pick(list, season::key_uniform(seed ^ 0x57A5, id)).map(|t| u16::try_from(t).expect("a program index"));
            family_say::draw_past(person, seed, local, &national, pick);
        }
    }

    /// The parents' old schools of the given people (`family_say`).
    pub(crate) fn draw_pasts(&mut self, who: &[usize]) {
        let seed = self.options.seed as u64;
        let (by_state, national) = self.fan_bases();
        for &i in who {
            let p = &mut self.people[i];
            family_say::draw_past(p, seed, &by_state[p.home_state], &national, by_fans);
        }
    }

    /// The programs a family can have grown up with, by state and across the
    /// country, each with how many people it pulls (its fan base and its
    /// tradition).
    fn fan_bases(&self) -> (Vec<FanBases>, FanBases) {
        let year = self.year;
        let mut by_state: Vec<FanBases> = vec![Vec::new(); 51];
        let mut national: FanBases = Vec::new();
        for p in &self.programs {
            if !matches!(p.division, Division::FBS | Division::FCS) || !p.plays(year) {
                continue;
            }
            let pull = p.fans * (0.3 + p.grades[program::GradeCat::Tradition as usize] / 100.0);
            by_state[p.state].push((p.id, pull));
            if p.division == Division::FBS {
                national.push((p.id, pull * p.prestige_rel * p.prestige_rel));
            }
        }
        (by_state, national)
    }

    /// Athlete first (topic 5.2): each high school's head coach places the
    /// boys who just arrived, by what he sees and what his roster needs.
    fn place_new_class(&mut self, start: usize) {
        let mut by_school: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
        for i in start..self.people.len() {
            by_school.entry(self.people[i].hs).or_default().push(i);
        }
        let mut groups: Vec<(usize, Vec<usize>)> = by_school.into_iter().collect();
        groups.sort_unstable_by_key(|g| g.0);
        for (hs, members) in groups {
            let eye = self.hs_eye(hs);
            let mut players: Vec<&mut Player> = Vec::with_capacity(members.len());
            // Members are in increasing order, so split the slice one person at a time.
            let mut rest: &mut [Person] = &mut self.people[start..];
            let mut offset = start;
            for &i in &members {
                let (_, tail) = rest.split_at_mut(i - offset);
                let (one, after) = tail.split_at_mut(1);
                players.push(&mut one[0].player);
                rest = after;
                offset = i + 1;
            }
            crate::athlete::place_class(&mut players, eye);
        }
    }

    /// How sharply a high school's head coach reads where a boy fits.
    pub(crate) fn hs_eye(&self, hs: usize) -> crate::athlete::Eye {
        let school = &self.high_schools[hs];
        let skill = school.coach.map_or(7.0, |c| self.coaches[c].measured().head_coach_value());
        crate::athlete::Eye::coach(skill).staff(0x4853_0000 ^ school.coach.unwrap_or(hs) as u32)
    }

    pub(crate) fn rebuild_rosters(&mut self) {
        for s in self.high_schools.iter_mut() {
            s.roster.clear();
        }
        for p in self.programs.iter_mut() {
            p.roster.clear();
        }
        for (i, p) in self.people.iter().enumerate() {
            match p.stage {
                // A graduate in summer school before college has left the team.
                Stage::HighSchool if self.folk.school_summers.get(&p.player.id).is_some_and(|s| s.hold.is_some()) => {}
                Stage::HighSchool => self.high_schools[p.hs].roster.push(i),
                Stage::College => {
                    if let Some(c) = p.college
                        && p.cut_here().is_none()
                    {
                        self.programs[c].roster.push(i);
                    }
                }
                _ => {}
            }
        }
    }

    /// The year's life events. Returns the high schoolers whose family moved
    /// (HS3: their school is decided by `hs_transfer::family_moves`).
    pub(crate) fn life_events(&mut self) -> Vec<usize> {
        let programs = &self.programs;
        let (today, season) = (self.today, self.year);
        self.people
            .par_iter_mut()
            .enumerate()
            .filter(|(_, p)| matches!(p.stage, Stage::HighSchool | Stage::College | Stage::PrepSchool))
            .filter_map(|(i, p)| {
                let age = p.player.age;
                // A senior has one term left, and his final transcript grades
                // it (`qualify::certify`): a year's drift after he signed put
                // men who had just met the NCAA's line back under it.
                // What class did to them is on his transcript already.
                if p.stage == Stage::HighSchool && p.class_of > season + 1 {
                    let drift = classes::school::drift(p, season);
                    let drift = p.rng.normal(0.0, drift);
                    p.bg.gpa = clamp(p.bg.gpa + p.gpa_trend + drift, 0.0, 4.0);
                }
                let ev = background::roll_life_event(&mut p.bg, age, p.later.nil_income, &mut p.rng);
                if ev == Some(background::LifeEvent::JobLoss) {
                    p.bg.hear_from_home(background::HomeNews::JobLoss, today);
                }
                let moved = ev == Some(background::LifeEvent::FamilyMove);
                if moved {
                    // A family move changes his high school's area for good.
                    p.bg.money = clamp(p.bg.money + p.rng.normal(0.0, 0.1), 0.0, 1.0);
                }
                // A good coach relationship and team staff help him recover.
                let support = match p.college {
                    Some(c) if p.stage == Stage::College => programs[c].facilities,
                    _ => p.bg.school_resources * 0.6,
                };
                background::recover_stability(&mut p.bg, support);
                (moved && p.stage == Stage::HighSchool).then_some(i)
            })
            .collect()
    }

    /// Drops everyone who left football (a retired pro's career is already in his alumni record).
    fn compact(&mut self) {
        // The ones whose lives stay in football are kept (C11, C13).
        former::year_end(self);
        former::intake(self);
        // Blue-chips who left football stay on record: busts are part of history.
        if self.recording {
            let year = self.year + 1;
            let gone: Vec<Alumnus> = self
                .people
                .iter()
                .filter(|p| p.stage == Stage::Done && p.stars >= 4 && p.pro.is_none())
                .map(|p| Alumnus::from_person(p, year, None, true))
                .collect();
            self.alumni.extend(gone);
        }
        // Where each person who stays lands, for the lists that hold people
        // by place (trial 7 finding 7: the comp picks' free agents).
        let mut next = 0;
        let map: Vec<Option<usize>> = self
            .people
            .iter()
            .map(|p| {
                let stays = matches!(
                    p.stage,
                    Stage::HighSchool
                        | Stage::College
                        | Stage::PrepSchool
                        | Stage::Declared
                        | Stage::Pro
                        | Stage::Away
                        | Stage::CflPool
                );
                stays.then(|| {
                    next += 1;
                    next - 1
                })
            })
            .collect();
        // A man who left football has no next checkpoint to close his
        // season's results at, so his ledger goes with him instead of
        // waiting a year for the sweep (memory diet item 11).
        for (p, m) in self.people.iter().zip(&map) {
            if m.is_none() {
                self.results.ledgers.remove(&p.player.id);
            }
        }
        // The stories they are in keep their names, and so do your games.
        storylines::keep_names(self, &map);
        // The portal entrants still shopping past signing day (minor bug 337).
        recruiting::remap_people(self, &map);
        seat_names::keep(self, &map);
        marks::keep_names(self, &map);
        let mut stays = map.iter();
        self.people.retain(|_| stays.next().is_some_and(|m| m.is_some()));
        // Their bonds go with them (memory and size lane L7).
        folk::bonds::people_left(self);
        // The short lists hold places in the people list (speed lane SP3).
        self.kept_reset();
        // Hand back the room of everyone who left, keeping a third more for
        // next year's class and the year's pros, so the list never doubles
        // (section 8, memory: it held room for 2.0 million people).
        let room = self.people.len() + self.people.len() / 3;
        self.people.shrink_to(room);
        self.announcements.clear();
        pro::remap_people(self, &map);
        pro::rebuild(self);
        // Retired coaches never come back: their working part goes (memory
        // diet item 9); their record, history and tree stay.
        for c in self.coaches.iter_mut() {
            c.retire_work();
        }
    }

    /// Men who left football this year (memory diet item 6) hand back the
    /// lists only a man still being recruited, deciding or talked to uses:
    /// each school's case, the lean toward the portal and what moved it,
    /// and his talks at home. His offers, visits, commitment, signing and
    /// portal entry stay for his record, his page and the world log; the
    /// year's cleanup drops him (or keeps him as an alumnus) as before.
    pub(crate) fn leavers_compact(&mut self) {
        use rayon::prelude::*;
        if stored::kept_whole("leavers") {
            return;
        }
        self.people.par_iter_mut().filter(|p| p.stage == Stage::Done).for_each(|p| {
            if let Some(m) = p.cal.more.stored_mut() {
                m.cases = Vec::new();
                m.lean_events = Vec::new();
                m.home_talks = Vec::new();
            }
            p.cal.more.tidy();
        });
    }

    /// First-year dip for a step up (shared with the career model).
    pub(crate) fn adjustment(p: &mut Person, step: Step) -> f64 {
        first_year_adjustment(&p.player, step, &mut p.rng).dip
    }
}

/// Talent each state produces beyond what its own Power 4 programs sign, 0-1.
/// Mutable references to the items at `idx` (ascending, no repeats), so
/// per-person work on part of the world can run on all cores.
pub(crate) fn pick_mut<T>(v: &mut [T], idx: impl IntoIterator<Item = usize>) -> Vec<&mut T> {
    let mut out = Vec::new();
    let mut rest = v;
    let mut base = 0;
    for i in idx {
        let (_, tail) = std::mem::take(&mut rest).split_at_mut(i - base);
        let (x, tail) = tail.split_first_mut().expect("ascending indices");
        out.push(x);
        rest = tail;
        base = i + 1;
    }
    out
}

pub(crate) fn overflow_by_state(programs: &[Program], year: i32) -> [f64; 51] {
    let mut out = [0.0; 51];
    for row in data::STATES.iter() {
        let Some(s) = geo::state_index(&row.code) else { continue };
        // The power programs of that season (the Southwest Conference and
        // the Pac-12 in their day; minor bug 104: today's four names only
        // left Texas without its SWC schools for the whole history).
        let p4 = programs.iter().filter(|p| p.state == s && p.plays(year) && p.power_conference(year)).count() as f64;
        // A Power 4 program signs about half of its class from its own state.
        out[s] = (row.fbs_signees_per_year - 14.0 * p4).max(0.0);
    }
    let top = out.iter().copied().fold(1.0, f64::max);
    for v in out.iter_mut() {
        *v = (*v / top).sqrt();
    }
    out
}

/// The version of the recruiting footprints, the states' talent, their
/// share of the boys and their schools' sizes: a file saved before minor bug 246 (0) rebuilds the
/// first two when it loads, one from when a state's share followed its
/// count of programs (1) takes the real shares, one from when every state's
/// schools were drawn at the same sizes (2) takes each state's real sizes
/// (`World::after_load`, `school_sizes::after_load`).
pub(crate) const MIX_REV: u8 = 3;

/// The version of how everyone was made: a file saved when talent at 14 set
/// a boy's pounds (0) or his inches (1) takes the talent out of each frame
/// when it loads (`World::after_load`, `athlete::frame_after_load`,
/// `frame_height_after_load`), and one from when he lost the skills his spot
/// doesn't use (2) gives them back (`athlete::skills_after_load`).
pub(crate) const FRAME_REV: u8 = 3;

/// The version of how a year of the body lands: everybody's through his
/// training, legs with strength (`training::body_after_load`).
pub(crate) const TRAIN_REV: u8 = 1;

/// Each state's talent beside what its recruiting-service signees say
/// (minor bug 246): the shift that gives each state its real share of
/// Division I players, FBS and FCS, by home state on the 2025 rosters
/// (cfbfastR). Signees from the services count the South's rated recruits
/// and miss the upper Midwest's, so Iowa, Wisconsin and Minnesota grew 47-61%
/// of their real share of Division I players and Mississippi 171%, and Iowa
/// and Wisconsin had too few good local players to keep (Iowa's real roster
/// is 40% Iowans). The real NFL draft agrees with the rosters: Iowa's
/// Division I players are drafted as often as Mississippi's. Fitted in two
/// steps on full-scale worlds (seeds 62 and 63): each step adds the log of
/// real share over world share, over 2 (the top of a class moves about 1.4
/// times the shift, so a step goes most of the way), shrunk toward 0 for a
/// state with few players (its real count over the count plus 40), capped
/// at 0.5 either way, and centred so the country's talent stays the same.
/// After the first step Iowa grew 0.80 of its real share, Minnesota 0.81,
/// Mississippi 1.27 and Texas 1.05. Proposed, not confirmed.
pub(crate) const TALENT_FIT: [(&str, f64); 51] = [
    ("AK", 0.123),
    ("AL", -0.122),
    ("AR", -0.080),
    ("AZ", 0.059),
    ("CA", -0.108),
    ("CO", 0.109),
    ("CT", 0.291),
    ("DC", 0.259),
    ("DE", 0.076),
    ("FL", -0.044),
    ("GA", -0.011),
    ("HI", 0.014),
    ("IA", 0.307),
    ("ID", -0.035),
    ("IL", 0.124),
    ("IN", -0.039),
    ("KS", 0.032),
    ("KY", -0.026),
    ("LA", -0.077),
    ("MA", 0.156),
    ("MD", 0.177),
    ("ME", -0.054),
    ("MI", -0.142),
    ("MN", 0.411),
    ("MO", 0.009),
    ("MS", -0.374),
    ("MT", 0.455),
    ("NC", 0.079),
    ("ND", 0.232),
    ("NE", 0.134),
    ("NH", 0.044),
    ("NJ", 0.190),
    ("NM", -0.180),
    ("NV", -0.197),
    ("NY", 0.129),
    ("OH", -0.029),
    ("OK", -0.204),
    ("OR", -0.070),
    ("PA", 0.074),
    ("RI", 0.239),
    ("SC", -0.005),
    ("SD", 0.345),
    ("TN", -0.041),
    ("TX", -0.156),
    ("UT", 0.093),
    ("VA", 0.225),
    ("VT", -0.148),
    ("WA", 0.119),
    ("WI", 0.141),
    ("WV", -0.025),
    ("WY", -0.259),
];

/// How much talent a state's average program turns out, as a shift of the
/// talent draw with the same boys at every program: its recruiting-service
/// signees over its share of the programs, then the fit to the real rosters
/// ([`TALENT_FIT`]). `state_share` turns it into the draw of the boys who
/// really play there.
pub(crate) fn state_culture(row: &data::StateRow, total_signees: f64, program_share: f64) -> f64 {
    let fit = TALENT_FIT.iter().find(|r| r.0 == row.code).map_or(0.0, |r| r.1);
    culture_shift(row.fbs_signees_per_year / total_signees, program_share) + fit
}

/// Every state's talent shift again, as a new world sets it: a file from
/// before minor bug 246 grows its next classes from the fit.
pub(crate) fn refit_cultures(states: &mut [StateInfo]) {
    let total_signees: f64 = data::STATES.iter().map(|s| s.fbs_signees_per_year).sum();
    let total_programs: f64 = data::STATES.iter().map(|s| s.programs as f64).sum();
    for row in data::STATES.iter() {
        if let Some(info) = geo::state_index(&row.code).and_then(|i| states.get_mut(i)) {
            info.culture = state_culture(row, total_signees, row.programs as f64 / total_programs);
        }
    }
}

/// The culture shift that makes a state's share of FBS signees match the data,
/// given its share of the programs. FBS signees come from roughly the top 1.3%
/// of a class, so the shift moves that tail.
fn culture_shift(signee_share: f64, program_share: f64) -> f64 {
    if program_share <= 0.0 {
        return 0.0;
    }
    let ratio = (signee_share / program_share).max(0.02);
    // Tail mass above t=2.23 shifts by about exp(2.4 * shift) for small shifts.
    clamp(ratio.same_ln() / 2.6, -0.6, 0.5)
}

/// One new boy at a high school: born, grown up, his family and his
/// talent (`z` set for a boy whose talent is already known, such as an
/// athlete out of another sport).
#[allow(clippy::too_many_arguments)]
fn new_kid(
    seed_world: u32,
    s: usize,
    school: &HighSchool,
    towns: &town_mix::StateMix,
    hs: usize,
    seed: u32,
    id: u32,
    age: u32,
    year: i32,
    z: Option<f64>,
) -> Person {
    let mut rng = Rng::new(seed);
    let (middle, spread) = state_share::of(s).talent;
    let z = z.unwrap_or_else(|| rng.normal(middle, spread));
    // His birthday, and whether he is a year older or younger
    // than his class (A1, A2): keyed, so no draw moves.
    let (born, years) = crate::calendar::born::schoolboy(born_key(seed_world, id), age, year);
    let age = (age as i32 + years).max(13) as u32;
    let mut player = generate_prospect(
        &mut rng,
        ProspectOptions { id: Some(id), talent_z: Some(z), age: Some(age), ..Default::default() },
    );
    let (mut bg, structure) = generate_background(
        BackgroundSeed {
            area_money: school.area_money,
            area_safety: school.area_safety,
            school_resources: school.resources,
            aptitude: player.personality.traits.aptitude_z(),
        },
        &mut rng,
    );
    let mut family = generate_family(&bg, Some(structure), &mut rng);
    background::listens(&mut family, &player.personality);
    apply_background(&mut player, &mut bg, &family, &mut rng);
    people::sync_new(&mut player, &bg, &family);
    // Whether he works at snapping, keyed, so no draw moves.
    let knack = ethnicity::snapper_knack(
        player.ceilings.get(crate::attributes::Attr::LongSnapping),
        player.original_potential,
        z,
    );
    let rates = crate::athlete::rates_at(&player);
    let snapping = rates[crate::positions::Position::LS.index()];
    let roll = season::key_uniform(u64::from(seed_world) ^ 0x5A4B, u64::from(id));
    let snaps = knack && !player.position.kicks() && ethnicity::takes_up_snapping(snapping, z, roll);
    // Drawn with the odds of every spot he may end up at (A25): how he rates
    // at each, not only the one his body fits best today. A kicker's or a
    // snapper's craft is settled already.
    let plays = if snaps {
        ethnicity::Plays::At(crate::positions::Position::LS)
    } else if player.position.kicks() {
        ethnicity::Plays::At(player.position)
    } else {
        ethnicity::Plays::Rated(&rates)
    };
    let ethnicity = ethnicity::player_ethnicity(s, z, plays, towns.home(hs), &mut rng);
    // Grades drift through high school: effort pushes them up.
    let gpa_trend =
        rng.normal(0.0, 0.07) + 0.012 * (player.personality.work_ethic - 10.0) + 0.04 * (bg.home_stability - 0.5);
    Person {
        name: names::person_name(ethnicity, year - age as i32, &mut rng),
        ethnicity,
        player,
        rng,
        bg,
        family,
        home_state: s,
        hs,
        stage: Stage::HighSchool,
        college: None,
        class_of: year + 18 - age as i32 + years,
        born,
        followers: 0,
        spotlight: 0.0,
        brand: 0.0,
        stars: 0,
        camp_stars: 0,
        never_snaps: !snaps,
        visibility: 0.0,
        sit_out: 0.0,
        hs_transfers: 0,
        hs_since: 0,
        sports: Default::default(),
        last_role: None,
        hs_lines: Vec::new(),
        reps: None,
        last_performance: crate::player::OptF64::NONE,
        on_notice: false,
        gpa_trend,
        incident: false,
        notes: Vec::new(),
        stay_home: 0.0,
        childhood_team: None,
        cal: PersonCal::default(),
        tests: Default::default(),
        pro: None,
        mood: 0.0,
        mood_why: 0,
        trust: 0.6,
        trust_in: u32::MAX,
        looks: looks::Looks::new(seed_world, id),
        later: Default::default(),
    }
}

/// Programs, each with how many people it pulls (`World::fan_bases`).
type FanBases = Vec<(usize, f64)>;

/// The program at `u` (0 to 1) of a list weighted by its pull
/// (`World::fan_bases`).
fn by_fans(list: &[(usize, f64)], u: f64) -> Option<usize> {
    let total: f64 = list.iter().map(|x| x.1).sum();
    let mut left = u * total;
    for &(id, wgt) in list {
        if left < wgt {
            return Some(id);
        }
        left -= wgt;
    }
    list.last().map(|x| x.0)
}

/// Many people found by id in one read (speed lane SP4). A binary search
/// over the whole list for each of thousands of ids lands on nearly every
/// page of it (1.8 GB on a full world), since its first steps are spread
/// across the list. This keeps every 256th person's id (4,600 numbers on
/// a full world, read off one page in 256) and searches only the stretch
/// of 256 that holds the id, so the reads stay near the men looked up.
/// The list is in id order (`World::person_at`), so it finds the same
/// place a whole-list map would.
pub struct PersonFinder {
    ids: Vec<u32>,
}

impl PersonFinder {
    const STEP: usize = 256;

    pub fn new(w: &World) -> PersonFinder {
        PersonFinder { ids: w.people.iter().step_by(Self::STEP).map(|p| p.player.id).collect() }
    }

    /// His place in `w.people` (the world the finder was made from, not
    /// changed since). None: he has left the world.
    pub fn at(&self, w: &World, id: u32) -> Option<usize> {
        let b = self.ids.partition_point(|&x| x <= id).checked_sub(1)?;
        let from = b * Self::STEP;
        let to = (from + Self::STEP).min(w.people.len());
        w.people[from..to].binary_search_by_key(&id, |p| p.player.id).ok().map(|k| from + k)
    }
}
