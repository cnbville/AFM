//! Your team's training (topics 2-9 and 13): your week templates and this
//! week's edits, each player's plan (focus, habit, body, position move,
//! extra work, rest), the practice log, grades from practice battles on
//! the engine, the injury report, your staff's notes and block reports,
//! the installs, the week's game plan and call sheet, your designed plays
//! and your packages. Everything here is your team's only (memory gate).

use super::plan::{Kind, Period, SLOTS, Slot, Template, Week, fit, neutral, styled, week_from};
use super::rules::{BLOCKS, Block, Book, Breach, Counts, Frame, Tier, block_limits, check_week, weekly_base};
use super::week::{Frames, block_of_week, books};
use super::work::{Role, absorb_factor, ratio, share, week_load, week_work};
use super::{FAMILIES, Family, cover, family_of};
use crate::attributes::Attr;
use crate::calendar::{Date, Level as Cal, Moment};
use crate::carry::Carried;
use crate::game::playbook::{Backfield, Personnel, PlayKind, RunConcept, Set};
use crate::game::sim::InjuryKind;
use crate::open_learning::GONE_STALE;
use crate::positions::Position;
use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::world::data::Division;
use crate::world::progress;
use crate::world::{Stage, World};
use std::collections::{BTreeMap, HashMap};

/// A player's plan beyond his focus (the focus stays in `seat_focus`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    pub id: u32,
    /// A habit coached toward a target: tendency index and target (1-20).
    pub habit: Option<(u8, u8)>,
    /// A weight target in pounds and the strength staff's emphasis (0
    /// strength, 1 speed, 2 lean).
    pub body: Option<(u16, u8)>,
    /// A position he is learning, and how far along he is (0-100).
    pub moving: Option<(u8, u8)>,
    /// Extra work on his own: 1 film, 2 extra throws or catches after
    /// practice, 4 extra lifting.
    pub extra: u8,
    /// Practice days a week he sits to rest (a veteran's day off).
    pub rest: u8,
    /// Reassign missed field work during injury. 0 keeps the schedule,
    /// 1 requests film and 2 also requests a cleared opposite-area lift.
    #[serde(default)]
    pub recovery: u8,
}

/// A player's last injury as it heals (re-injury, engine gaps item 17):
/// what it was, the day it happened, the day he was due back and whether
/// it was the part he was healing from going again.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Healing {
    pub kind: InjuryKind,
    pub from: Date,
    pub back: Date,
    #[serde(default)]
    pub again: bool,
}

/// Days after he was due back that `healing` keeps an injury: past them
/// the part is sound again (`sim::AGAIN_SOUND`; a strain's excess at
/// `sim::STRAIN_CLEARED` falls to it in about 14 weeks).
pub const HEALING_KEEP: i32 = 120;

/// Someone hurt in practice (or in a game, for the report).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hurt {
    pub id: u32,
    /// None: off the field for something that isn't a football injury
    /// (the non-football injury list after a failed conditioning test,
    /// heat illness); `how` says what.
    pub kind: Option<InjuryKind>,
    pub from: Date,
    pub until: Date,
    /// What it came from: "practice" with the period, or "game".
    pub how: String,
}

/// A staff note (topic 13): who wrote it and about whom.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Note {
    pub date: Date,
    /// The player, or 0 for the team.
    pub id: u32,
    /// "position", "strength", "trainers", "coordinator".
    pub dept: String,
    pub text: String,
}

/// One week as it was practiced.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WeekLog {
    pub monday: Date,
    pub block: Option<Block>,
    pub week: Week,
    pub snaps: u32,
    pub injuries: u32,
    /// Changes the staff made to keep the week legal.
    pub fitted: Vec<String>,
    /// The best and worst practice graders this week: (id, grade).
    pub best: Vec<(u32, u8)>,
    pub worst: Vec<(u32, u8)>,
    /// One-on-one battles: (winner id, loser id, wins, losses).
    pub battles: Vec<(u32, u32, u8, u8)>,
    /// What each practice gave back (training topic 8): the week's charted
    /// snaps by the day they were practised, shown when that day's
    /// practice ends. Empty in a week logged before it.
    #[serde(default)]
    pub days: Vec<DayLog>,
    /// Everything that decided the week's charted snaps, packed
    /// (`practice::PracticeFilm`, about 30 KB), so a period can be watched:
    /// your last `FILM_WEEKS` weeks. Empty for an older week and one logged
    /// before periods had film.
    #[serde(default)]
    pub film: Vec<u8>,
}

/// How many weeks of practice film your staff keeps (proposed, not
/// confirmed: a month, about 120 KB in a save).
pub const FILM_WEEKS: usize = 4;

/// One practice's charted team snaps: the offense against the defense, the
/// day's best and worst graders, its one-on-ones and its scrimmage. The
/// snaps are the week's sample (up to 150 a week) on the days they came
/// from, so a day's counts are the staff's charted reps, not every rep.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DayLog {
    /// Days after the week's Monday.
    pub day: u8,
    /// Every team snap charted that day.
    pub team: DayLine,
    /// The day's scrimmage periods alone, when it had any.
    pub scrimmage: Option<DayLine>,
    /// The day's best and worst graders: (id, grade as the staff see it).
    pub best: Vec<(u32, u8)>,
    pub worst: Vec<(u32, u8)>,
    /// The day's one-on-ones: (winner id, loser id, wins, losses).
    pub battles: Vec<(u32, u32, u8, u8)>,
    /// Each period that ran team snaps, in the day's order. Empty in a day
    /// logged before it.
    #[serde(default)]
    pub periods: Vec<PeriodLog>,
}

/// What one period gave back (training topic 8, "read its summary"): its
/// charted snaps, who won his reps, the one-on-ones, the missed
/// assignments and the concept families it put in.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PeriodLog {
    /// The period's place in the day's plan (`DayPlan::periods`).
    pub at: u8,
    pub line: DayLine,
    /// The period's best and worst graders: (id, grade as the staff see it).
    pub best: Vec<(u32, u8)>,
    pub worst: Vec<(u32, u8)>,
    /// One-on-ones: (winner id, loser id, wins, losses).
    pub battles: Vec<(u32, u32, u8, u8)>,
    /// Who missed his assignment, and how often.
    pub busts: Vec<(u32, u8)>,
    pub families: Vec<FamilyReps>,
    /// A one-on-one period's reps (`practice::ones_of`): pass rushes and
    /// those the line held up on, receivers' reps and those caught.
    #[serde(default)]
    pub ones: [u16; 4],
    /// Which of the week's charted snaps these are (their place in the
    /// order they ran), for its film.
    pub plays: Vec<u16>,
}

/// One concept family's charted reps: an offensive family on its plays, the
/// coverage on the passes it faced, the front on the runs, the pressures on
/// every blitz.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FamilyReps {
    /// `playbook::Family` as a number.
    pub family: u8,
    pub reps: u16,
    /// Reps its own side won: the offense on schedule, the defense holding
    /// it off.
    pub won: u16,
    /// Missed assignments on those reps by its own side.
    pub busts: u16,
}

/// The offense against the defense on a set of practice snaps.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DayLine {
    pub snaps: u16,
    /// Snaps the offense stayed on schedule (the game page's 40/60/100 rule).
    pub won: u16,
    pub touchdowns: u8,
    /// Gains of 20 yards or more.
    pub big: u8,
    pub takeaways: u8,
    pub sacks: u8,
}

/// A practice case as an older file kept it: a week outside the rules
/// that was found out (topic 3). The one store keeps them now
/// (`world::infractions`, `keep_practice`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Case {
    pub date: Date,
    /// The week it was about, and what broke the rules.
    pub week: Date,
    pub what: Vec<String>,
    /// How it came out, and what it cost.
    pub how: String,
    pub penalty: String,
}

/// A player's time on his own (topic 9): what he really did, week by week,
/// and his weight when it began, for report day.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Away {
    pub id: u32,
    pub effort: f32,
    pub weeks: u8,
    pub start_wt: u16,
}

/// A department head's end-of-block report.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Report {
    pub date: Date,
    pub block: Block,
    pub lines: Vec<(String, String)>,
}

/// How far a part of the playbook is installed (plays and tactics topic 4).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum InstallKey {
    /// A concept family of the playbook (`playbook::Family`).
    Family(u8),
    /// One of your designed plays (index into `designs`).
    Design(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Install {
    pub key: InstallKey,
    /// 0-1: a third is knowing the job, all of it mastery.
    pub level: f32,
    pub reps: u32,
}

/// A play on the call sheet.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SheetPlay {
    pub personnel: Personnel,
    pub backfield: Backfield,
    pub set: Set,
    pub play: SheetKind,
    /// The hash it is called from (update 2, G10): 0 either, 1 left, 2 right.
    #[serde(default)]
    pub hash: u8,
    /// Your order on an option: give, keep or pitch, no read (lane OP3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<crate::game::option::Order>,
    /// The first look you named on a pass (lane D06, `game::first_look`): a
    /// man, or whoever a defender covers. None: as drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<crate::game::first_look::Look>,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SheetKind {
    Run(RunConcept),
    /// A library pass concept by name index (`PASS_CONCEPTS`).
    Pass(u16),
    /// One of your designs.
    Design(u16),
}

/// The call sheet's situations (`game::sheet` has their keys; update 2,
/// G9 added the five after the two-minute drill).
pub const SHEET: [&str; 15] = [
    "Opening script",
    "First and 10",
    "Second and long",
    "Second and short",
    "Third and short",
    "Third and medium",
    "Third and long",
    "Red zone",
    "Goal line",
    "Two-minute",
    "Second and medium",
    "Backed up",
    "Four-minute",
    "Shot plays",
    "Two-point",
];

/// The week's game plan (calendar topic 6, plays and tactics topic 5):
/// the game it is for, the call sheet by situation, and the plan's
/// emphasis. Game day (`docs/design/game-day.md`) reads it.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GamePlan {
    pub game: Option<Date>,
    pub sheet: Vec<(u8, Vec<SheetPlay>)>,
    /// Run share leaning, -0.2 to 0.2 against the coordinator's own.
    pub lean: f32,
    /// How closely the coordinator sticks to the sheet, 0-1 (0.85 a normal staff).
    pub stick: f32,
}

/// A saved design: the play and whether it is in the playbook.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SavedDesign {
    pub design: crate::game::designer::Design,
    pub saved: Date,
    /// The coordinator's review when saved.
    pub review: Vec<String>,
    /// The practice read so far: snaps, yards a snap, completions.
    pub read: Option<crate::game::designer::PracticeRead>,
    /// In the install this week.
    pub installing: bool,
}

/// The boards of the depth chart (packages).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Board {
    Nickel,
    Dime,
    GoalLineD,
    GoalLineO,
    KickReturn,
    KickCover,
    PuntReturn,
    PuntCover,
    FieldGoal,
    /// Three tight ends (13 personnel) outside the goal line (update 2,
    /// G15).
    Jumbo,
}

impl Board {
    pub const ALL: [Board; 10] = [
        Board::Nickel,
        Board::Dime,
        Board::GoalLineD,
        Board::GoalLineO,
        Board::KickReturn,
        Board::KickCover,
        Board::PuntReturn,
        Board::PuntCover,
        Board::FieldGoal,
        Board::Jumbo,
    ];
    pub fn name(self) -> &'static str {
        [
            "nickel",
            "dime",
            "goal_line_d",
            "goal_line_o",
            "kick_return",
            "kick_cover",
            "punt_return",
            "punt_cover",
            "field_goal",
            "jumbo",
        ][self as usize]
    }
    pub fn label(self) -> &'static str {
        [
            "Nickel",
            "Dime",
            "Goal line defense",
            "Goal line offense",
            "Kickoff return",
            "Kickoff coverage",
            "Punt return",
            "Punt coverage",
            "Field goal and extra point",
            "Jumbo",
        ][self as usize]
    }
    pub fn parse(s: &str) -> Option<Board> {
        Board::ALL.iter().copied().find(|b| b.name() == s)
    }
    /// The positions that fill it, by slot: (label, position).
    pub fn slots(self) -> &'static [(&'static str, Position)] {
        use Position::*;
        match self {
            Board::Nickel => &[
                ("LE", EDGE),
                ("DT", DT),
                ("DT", DT),
                ("RE", EDGE),
                ("MIKE", LB),
                ("WILL", LB),
                ("CB", CB),
                ("NICKEL", CB),
                ("CB", CB),
                ("FS", S),
                ("SS", S),
            ],
            Board::Dime => &[
                ("LE", EDGE),
                ("DT", DT),
                ("DT", DT),
                ("RE", EDGE),
                ("MIKE", LB),
                ("CB", CB),
                ("NICKEL", CB),
                ("DIME", CB),
                ("CB", CB),
                ("FS", S),
                ("SS", S),
            ],
            Board::GoalLineD => &[
                ("LE", EDGE),
                ("DT", DT),
                ("NT", DT),
                ("DT", DT),
                ("RE", EDGE),
                ("SAM", LB),
                ("MIKE", LB),
                ("WILL", LB),
                ("CB", CB),
                ("CB", CB),
                ("SS", S),
            ],
            Board::Jumbo => &[
                ("QB", QB),
                ("LT", OT),
                ("LG", IOL),
                ("C", IOL),
                ("RG", IOL),
                ("RT", OT),
                ("TE", TE),
                ("TE", TE),
                ("TE", TE),
                ("RB", RB),
            ],
            Board::GoalLineO => &[
                ("QB", QB),
                ("LT", OT),
                ("LG", IOL),
                ("C", IOL),
                ("RG", IOL),
                ("RT", OT),
                ("TE", TE),
                ("TE", TE),
                ("TE", TE),
                ("FB", RB),
                ("RB", RB),
            ],
            Board::KickReturn => &[
                ("KR", WR),
                ("UP", RB),
                ("WEDGE", TE),
                ("WEDGE", LB),
                ("WEDGE", TE),
                ("FRONT", LB),
                ("FRONT", LB),
                ("FRONT", S),
                ("FRONT", LB),
                ("FRONT", RB),
                ("FRONT", S),
            ],
            Board::KickCover => &[
                ("K", K),
                ("L5", LB),
                ("L4", S),
                ("L3", CB),
                ("L2", WR),
                ("L1", LB),
                ("R1", LB),
                ("R2", S),
                ("R3", CB),
                ("R4", WR),
                ("R5", LB),
            ],
            Board::PuntReturn => &[
                ("PR", WR),
                ("JAM", CB),
                ("JAM", CB),
                ("RUSH", EDGE),
                ("RUSH", LB),
                ("RUSH", DT),
                ("RUSH", DT),
                ("RUSH", LB),
                ("RUSH", EDGE),
                ("HOLD", LB),
                ("HOLD", S),
            ],
            Board::PuntCover => &[
                ("P", P),
                ("LS", LS),
                ("GUNNER", CB),
                ("GUNNER", WR),
                ("PP", S),
                ("WING", TE),
                ("WING", LB),
                ("GUARD", LB),
                ("GUARD", LB),
                ("TACKLE", TE),
                ("TACKLE", LB),
            ],
            Board::FieldGoal => &[
                ("K", K),
                ("H", P),
                ("LS", LS),
                ("LT", OT),
                ("LG", IOL),
                ("RG", IOL),
                ("RT", OT),
                ("TE", TE),
                ("TE", TE),
                ("WING", TE),
                ("WING", LB),
            ],
        }
    }
}

/// Your team's training store.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct SeatTraining {
    /// Your templates by slot; a slot you never set runs your staff's
    /// default (the AI's, by your style).
    pub templates: Vec<(Slot, Template)>,
    /// This week's own edits: the week's Monday and its days.
    pub this_week: Option<(Date, Week)>,
    pub plans: Vec<Plan>,
    pub hurt: Vec<Hurt>,
    /// Every other college and high school player out hurt (update 3, A1
    /// and F13): id, back on (the day he can play again), what it is.
    #[serde(default)]
    pub others_hurt: std::collections::BTreeMap<u32, (Date, Option<InjuryKind>)>,
    /// A day every entry of `others_hurt` is back after (the day of its
    /// last sweep), or None when unsure: a sweep up to that day would
    /// remove nothing, so it is skipped (world speed lane). Working memory
    /// only, never saved.
    #[serde(skip)]
    pub others_floor: Option<Date>,
    /// Every player's real injuries since his last development step
    /// (realism audit item 1): game and practice injuries at every level,
    /// by id, read and cleared at his step (`development::YearHurt`).
    #[serde(default)]
    pub year_hurt: std::collections::BTreeMap<u32, crate::development::YearHurt>,
    /// Each player's last injury while it heals and for the weeks after he
    /// is back (re-injury, engine gaps item 17): every game and practice
    /// injury at every level comes through `log_hurt`, and the one he is
    /// due back from last stands. Games and practices read it as his weak
    /// part (`SeatTraining::weak`).
    #[serde(default)]
    pub healing: std::collections::BTreeMap<u32, Healing>,
    /// College careers an injury ended or is about to end, and each young
    /// player's concussions (`world::career_end`).
    #[serde(default)]
    pub ends: crate::world::career_end::CareerEnds,
    /// The week `healing` last let go of parts long since sound, by its first
    /// day. Working memory only, never saved.
    #[serde(skip)]
    pub healing_swept: Date,
    pub notes: Vec<Note>,
    pub log: Vec<WeekLog>,
    pub reports: Vec<Report>,
    /// The block's counts so far: the block, its season and the counts.
    pub counts: Option<(Block, i32, Counts)>,
    /// Practice grades this block: id, grade sum, reps.
    pub grades: Vec<(u32, f32, u16)>,
    pub installs: Vec<Install>,
    pub plan: GamePlan,
    pub designs: Vec<SavedDesign>,
    /// Concept numbers of the designs in this session (registered on load).
    #[serde(skip)]
    pub design_ids: Vec<usize>,
    pub packages: Vec<(Board, Vec<u32>)>,
    /// This block's growth read by your staff, per player: overall points
    /// (the staff see it through their eye; never shown as a number).
    #[serde(skip)]
    pub moved: Vec<(u32, f32)>,
    /// The NFL clubs' practice risk this week (all clubs).
    #[serde(default)]
    pub club_risk: Vec<f32>,
    /// Players whose position you set: the staff leave them there.
    #[serde(default)]
    pub yours_moved: Vec<u32>,
    /// This week's plan pushed past the rules on purpose (topic 3: real
    /// teams do it; it is found out and punished as in real life).
    #[serde(default)]
    pub pushed: Option<Date>,
    /// An older file's practice cases: moved to the one store on load
    /// (`world::infractions::ensure`), never written.
    #[serde(rename = "cases", default, skip_serializing)]
    pub(crate) old_cases: Vec<Case>,
    /// Practices lost to a case: the block, its season and how many.
    #[serde(default)]
    pub lost: Vec<(Block, i32, u16)>,
    /// Your players' time on their own since it began (topic 9).
    #[serde(default)]
    pub away: Vec<Away>,
    /// When each of your players arrived (TR8: new arrivals).
    #[serde(default)]
    pub arrived: Vec<(u32, Date)>,
    /// Routes on air beyond an average staff's (TR20): the quarterback's
    /// timing with his receivers, in chemistry (`chemistry::apply`).
    #[serde(default)]
    pub air: f32,
    /// Outings and the leadership council beyond an average staff's since
    /// camp (TR32, TR33): friendships form a little more or less easily.
    #[serde(default)]
    pub bonds: f32,
    /// Old saves only: your team's last three testing days, from before
    /// each player kept his own book (`testing`); moved into the books on
    /// the first week.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tests: Vec<TestDay>,
    /// The team your staff ran its baseline at, and the day (TR5): a new
    /// team gets a new one.
    #[serde(default)]
    pub tested: Option<(u32, Date)>,
    /// The testing days you called (Cain 2026-11-15): each takes that
    /// day's training. Kept until the day has passed.
    #[serde(default)]
    pub calls: Vec<Date>,
    /// What each of your players saw of his place in the week's practice
    /// (the promises design, section 2: players never see the chart): the
    /// day a practice week was set and each man's group, `GROUP_ONES`,
    /// `GROUP_TWOS` or `GROUP_APART` (the young players outside the
    /// two-deep, working apart on a roster of 70 or more). Specialists have
    /// no group. The last `GROUP_WEEKS` weeks.
    #[serde(default)]
    pub groups: Vec<(Date, Vec<(u32, u8)>)>,
    /// The same weeks kept long (lane MT2, `docs/design/talk-understanding.md`
    /// section 7, point 6): each practice week's day and every man's group,
    /// the last `WORK_WEEKS`, so a promise of work with the ones is judged
    /// on the work he got through its whole window, not the last four weeks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub worked: Vec<(Date, Vec<(u32, u8)>)>,
    /// Your NFL club's practice risk from your own week, set by your week
    /// and read by the clubs' practice injuries (0 when there's none).
    #[serde(skip)]
    pub my_risk: f32,
    /// Your practice injuries rolled with the week's plan, waiting for
    /// their practice to end (the six-part day, topic 4 item 2): when, the
    /// injury and the trainers' note.
    #[serde(default)]
    pub pending: Vec<(Moment, Hurt, String)>,
    /// Open careers: the men you talked into more hours of their own, the
    /// day you did, and how much it moved them (`hours::Cause::Talk`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub urged: Vec<(u32, Date, f32)>,
    /// Your players' words to you on their own work, with your staff's
    /// sheet on each (`word`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<super::word::Word>,
    /// Every other college and high school team's practice injuries,
    /// waiting the same way: when, who, back on, what.
    #[serde(default)]
    pub others_pending: Vec<(Moment, u32, Date, InjuryKind)>,
    /// When your practice starts, minutes after local midnight (topic 6:
    /// you set your own hour inside your level's rules; None keeps your
    /// staff's).
    #[serde(default)]
    pub practice_at: Option<u16>,
    /// Today's practice hour when it was changed after the practice began
    /// (the date and the hour in force): the new hour starts the next day.
    #[serde(default)]
    pub today_at: Option<(Date, Option<u16>)>,
    /// Who was there, week by week, as the growth landed on it (`attend`):
    /// what your people see a man skip is read from here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub went: Vec<super::attend::TeamWent>,
    /// The lifts every team's men skipped with no excuse in the last month
    /// and what they were told about it (`attend::rule`).
    #[serde(default, skip_serializing_if = "super::attend::rule::Roll::is_empty")]
    pub skips: super::attend::rule::Roll,
}

/// A testing day's results (TR5).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TestDay {
    pub date: Date,
    pub rows: Vec<TestRow>,
    /// Your staff's baseline in its first week, not a testing day.
    #[serde(default)]
    pub baseline: bool,
}

/// One player's numbers: bench, squat and clean in pounds, his reps at 225
/// (the NFL's bench), the 40 and its 10-yard split and the short shuttle in
/// hundredths of a second, the vertical in half inches, his weight.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TestRow {
    pub id: u32,
    pub bench: u16,
    pub reps: u8,
    pub squat: u16,
    pub clean: u16,
    pub forty: u16,
    pub split: u16,
    pub shuttle: u16,
    pub vertical: u8,
    pub weight: u16,
}

/// The days you can call a testing day on (Cain 2026-11-15): the coming
/// two weeks, in weeks your staff hasn't run yet (a week runs on its
/// Monday), on a day with training to lose that isn't a game day, while
/// your staff may require work, and not the level's own testing day. Days
/// already called are in it.
pub fn callable_tests(w: &World) -> Vec<Date> {
    let Some(st) = w.training_team() else { return Vec::new() };
    let today = w.today;
    let rolled = |m: Date| w.training.log.last().is_some_and(|l| l.monday >= m);
    let mut m = today.add(-(super::plan::weekday_index(today) as i32));
    let mut out = Vec::new();
    for _ in 0..3 {
        if !rolled(m) {
            let pw = planned(w, &st, m);
            let level_day = super::plan::testing_day(&st.frame, m);
            for k in 0..7 {
                let d = m.add(k as i32);
                let day = &pw.week.days[k];
                if d <= today || d > today.add(14) || day.game || day.rest() || !pw.books[k].coaches {
                    continue;
                }
                if level_day == Some(k) && !w.training.calls.contains(&d) {
                    continue;
                }
                out.push(d);
            }
        }
        m = m.add(7);
    }
    out
}

/// An old save's testing days (your team's last three) move into the
/// players' books, and count as your staff's baseline at the team when
/// any of them is still on it.
fn old_tests(w: &mut World, team: u32, roster: &[usize]) {
    if w.training.tests.is_empty() {
        return;
    }
    let mut first: Option<Date> = None;
    for day in std::mem::take(&mut w.training.tests) {
        for r in &day.rows {
            if let Some(&i) = roster.iter().find(|&&i| w.people[i].player.id == r.id) {
                w.people[i].tests.record(super::testing::Entry::new(day.date, team, r, day.baseline));
                first = Some(first.map_or(day.date, |f| f.min(day.date)));
            }
        }
    }
    if let Some(f) = first {
        w.training.tested.get_or_insert((team, f));
    }
}

/// A player's testing numbers today: the combine's expected results for his
/// ratings and body with a test day's noise (keyed), the lifts from his
/// bench max (his strength at 220 lb scaled by his weight to the two-thirds
/// power). The squat and the power clean read his lower body the same way
/// (physical study item 4b): about 1.45 and 0.88 times the bench a man as
/// strong in the legs as in the upper body would press (proposed, not
/// confirmed: strength staffs' usual ratios).
pub fn test_row(p: &crate::player::Player, key: u64) -> TestRow {
    let c = crate::body::Drills::of(p).expected();
    let raw = crate::body::Drills::of(p).raw();
    let wt = crate::body::body_now(p).weight;
    let n = |k: u64, sd: f64| crate::world::season::key_normal(key ^ k, p.id as u64) * sd;
    let reps = (c.bench + n(1, 1.5)).round().clamp(0.0, 99.0);
    // His max: the combine's reps are fitted at draft weights, so read his
    // strength at 220 lb and scale it by his weight to the two-thirds power
    // (the way strength goes with size; a 160 lb receiver doesn't press
    // what the fit gives a 200 lb one).
    // The legs read the same way without the bench's own knack (his groove
    // and arch on the press).
    let max = |strength: f64, noise: f64, bench: bool| {
        let base = crate::body::Drills::of(p);
        let lift = if bench { base.lift } else { 0.0 };
        let d = crate::body::Drills { weight: 220.0, strength, lift, ..base };
        let at_220 = d.expected().bench + noise;
        if at_220 >= 1.0 {
            225.0 * (1.0 + at_220 / 30.0) * (wt.max(100.0) / 220.0).same_powf(0.67)
        } else {
            (wt * clamp(0.55 + 0.011 * (strength - 25.0), 0.45, 1.6)).min(220.0)
        }
    };
    let one = max(p.attributes.get(Attr::Strength), n(1, 1.5), true);
    let legs = max(p.attributes.get(Attr::LowerBody), n(1, 1.5), false);
    let five = |x: f64| ((x / 5.0).round() * 5.0).clamp(0.0, 900.0) as u16;
    let bench = one * (1.0 + n(2, 0.02));
    let forty = (c.forty + n(5, 0.03)).clamp(3.5, 9.0);
    TestRow {
        id: p.id,
        bench: five(bench),
        reps: reps as u8,
        squat: five(legs * 1.45 * (1.0 + n(3, 0.04))),
        clean: five(legs * 0.88 * (1.0 + n(4, 0.04))),
        forty: (forty * 100.0).round() as u16,
        split: ((crate::body::split_of(p, forty) + n(6, crate::body::SPLIT_DAY_SD)).clamp(1.0, 3.5) * 100.0).round()
            as u16,
        shuttle: ((crate::body::thin_shuttle(p.position, raw[5] + crate::body::drill_knack(p).1) + n(7, 0.04))
            .clamp(3.0, 9.0)
            * 100.0)
            .round() as u16,
        vertical: ((c.vertical + crate::body::jump_knack(p).0 + n(8, 0.8)).clamp(0.0, 70.0) * 2.0).round() as u8,
        weight: wt.round().clamp(0.0, 500.0) as u16,
    }
}

/// A practice day's weather and where the team went (TR15).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayWeather {
    /// Degrees Fahrenheit at practice time.
    pub temp: i16,
    /// "outside", "inside" (moved to the indoor field), "delayed" (a
    /// lightning hold took half an hour) or "lost" (the field work lost).
    pub place: &'static str,
    /// What moved it: "rain", "rain on grass" (a high school with no turf,
    /// Capital lane C6), "snow", "cold", "wind", "lightning", "severe
    /// weather", or "" for a normal day.
    pub why: &'static str,
}

/// Whether your team has an indoor field (proposed, not confirmed: every
/// NFL club, the colleges whose campus has one (Capital lane C2, CP17), the
/// best-funded high schools).
pub fn indoor_field(w: &World, st: &SeatTeam) -> bool {
    let Some(seat) = w.seat else { return false };
    match st.tier {
        Tier::Pro => seat.nfl_team.is_none_or(|t| crate::world::capital::nfl::has_indoor(&w.capital, t)),
        Tier::College => {
            seat.program.and_then(|p| w.programs.get(p)).is_some_and(crate::world::capital::rooms::has_indoor)
        }
        Tier::High => seat.program.and_then(|h| w.high_schools.get(h)).is_some_and(|h| h.resources > 0.85),
    }
}

/// Your team's town for its practice weather: state index, code and town.
fn practice_town(w: &World, st: &SeatTeam) -> Option<(usize, String, String)> {
    let seat = w.seat?;
    match st.tier {
        Tier::Pro => {
            let (town, code) = crate::world::finance::nfl::city(w, seat.nfl_team?, w.year);
            let code = if code.is_empty() { "NY".to_string() } else { code };
            Some((crate::world::geo::state_index(&code)?, code, town))
        }
        Tier::College => {
            let p = w.programs.get(seat.program?)?;
            Some((p.state, w.states[p.state].code.clone(), p.city.clone()))
        }
        Tier::High => {
            let h = w.high_schools.get(seat.program?)?;
            Some((h.state, w.states[h.state].code.clone(), h.town.clone()))
        }
    }
}

/// The week's practice weather for your team (TR15; proposed, not
/// confirmed): severe weather and lightning send a team with an indoor
/// field inside and cost one without it the day's field work or half an
/// hour; snow, bitter cold and high wind send it inside when it can; rain
/// does about half the time. Days with no field work have none.
pub fn practice_weather(w: &World, st: &SeatTeam, monday: Date, wk: &Week) -> [Option<DayWeather>; 7] {
    let Some((state, code, town)) = practice_town(w, st) else { return [None; 7] };
    let inside = indoor_field(w, st);
    let seed = w.options.seed as u64;
    let grass = st.tier == Tier::High
        && w.seat
            .and_then(|s| s.program)
            .is_some_and(|h| !w.capital.hs.is_empty() && !crate::world::capital::hs::has_turf(w, h));
    std::array::from_fn(|k| {
        let day = &wk.days[k];
        if day.game || !day.periods.iter().any(|p| p.kind.on_field() && !p.own()) {
            return None;
        }
        let d = monday.add(k as i32);
        let hour = match st.tier {
            Tier::Pro => 11,
            _ if st.frame.block(d) == Block::Camp => 9,
            _ => 15,
        };
        let wx = crate::calendar::weather::weather_in(seed, state, &code, &town, d, hour);
        let temp = wx.temperature.round() as i16;
        let (place, why) = if wx.severe.is_some() {
            (if inside { "inside" } else { "lost" }, "severe weather")
        } else if wx.lightning {
            (if inside { "inside" } else { "delayed" }, "lightning")
        } else if wx.snow {
            (if inside { "inside" } else { "outside" }, "snow")
        } else if wx.temperature < 20.0 {
            (if inside { "inside" } else { "outside" }, "cold")
        } else if wx.wind > 30.0 {
            (if inside { "inside" } else { "outside" }, "wind")
        } else if wx.rain {
            let moved = inside && crate::world::season::key_uniform(seed ^ 0x2A1, d.0 as u64) < 0.5;
            // A high school with no turf keeps its team off a wet grass
            // field for a while (Capital lane C6, CP33).
            if !moved && grass {
                ("delayed", "rain on grass")
            } else {
                (if moved { "inside" } else { "outside" }, "rain")
            }
        } else {
            ("outside", "")
        };
        Some(DayWeather { temp, place, why })
    })
}

/// What the weather takes from a week: a lost day's field work, half an
/// hour of a delayed one's.
pub fn weather_cuts(wk: &mut Week, wx: &[Option<DayWeather>; 7]) {
    for (d, x) in wk.days.iter_mut().zip(wx.iter()) {
        match x.map(|x| x.place) {
            Some("lost") => d.periods.retain(|p| !p.kind.on_field() || p.own()),
            Some("delayed") => {
                let mut cut = 30u8;
                while cut > 0 {
                    let Some(p) = d.periods.iter_mut().filter(|p| p.kind.on_field() && p.min > 5).max_by_key(|p| p.min)
                    else {
                        break;
                    };
                    p.min -= 5;
                    cut -= 5;
                }
            }
            _ => {}
        }
    }
}

/// How long a talk about his own work lasts, in days, and the most talks
/// can move it (as a logarithm: half more, a third less). Proposed, not
/// confirmed.
const URGE_DAYS: i32 = 70;
const URGE_MOST: f64 = 0.4;

impl SeatTraining {
    pub fn plan_of(&self, id: u32) -> Plan {
        self.plans.iter().find(|p| p.id == id).cloned().unwrap_or(Plan { id, ..Default::default() })
    }

    pub fn set_plan(&mut self, p: Plan) {
        self.plans.retain(|x| x.id != p.id);
        if p != (Plan { id: p.id, ..Default::default() }) {
            self.plans.push(p);
        }
    }

    /// Whether you set his position (a move learned or under way).
    pub fn position_set(&self, id: u32) -> bool {
        self.yours_moved.contains(&id) || self.plans.iter().any(|p| p.id == id && p.moving.is_some())
    }

    pub fn package(&self, b: Board) -> &[u32] {
        self.packages.iter().find(|(x, _)| *x == b).map_or(&[], |(_, v)| v)
    }

    pub fn hurt_on(&self, id: u32, d: Date) -> Option<&Hurt> {
        self.hurt.iter().find(|h| h.id == id && h.until > d)
    }

    /// What your talks still do to his own hours on day `d`, as a part of
    /// them (`hours::Cause::Talk`): all of it that day, nothing after
    /// `URGE_DAYS`.
    pub(crate) fn urged_on(&self, id: u32, d: Date) -> f64 {
        self.urged.iter().find(|x| x.0 == id).map_or(0.0, |&(_, on, by)| {
            f64::from(by) * (1.0 - f64::from(on.days_to(d)) / f64::from(URGE_DAYS)).clamp(0.0, 1.0)
        })
    }

    /// The day of the talk that still moves his hours.
    pub fn urged_day(&self, id: u32, d: Date) -> Option<Date> {
        self.urged.iter().find(|x| x.0 == id).map(|x| x.1).filter(|_| self.urged_on(id, d) != 0.0)
    }

    /// A talk moved his own hours: it comes on top of what the last one
    /// still does, as far as `URGE_MOST` either way. The same thing said
    /// twice in a day counts once, at its strongest.
    pub(crate) fn urge(&mut self, id: u32, d: Date, by: f64) {
        let left = self.urged_on(id, d);
        let again = by * left > 0.0 && self.urged.iter().any(|x| x.0 == id && x.1 == d);
        let now = if !again {
            left + by
        } else if by.abs() > left.abs() {
            by
        } else {
            left
        };
        let now = now.clamp(-URGE_MOST, URGE_MOST);
        self.urged.retain(|x| x.0 != id && x.1.days_to(d) < URGE_DAYS);
        self.urged.push((id, d, now as f32));
    }

    /// Out of a game on day `d`: hurt in practice (or on the non-football
    /// list) and not back yet. Only your team's players are kept here.
    pub fn hurt_out(&self, id: u32, d: Date) -> bool {
        self.hurt.iter().any(|h| h.id == id && h.from <= d && h.until > d)
            || self.others_hurt.get(&id).is_some_and(|x| x.0 > d)
    }

    /// Pro games count down the remaining absence on the contract record.
    /// The matching body area is kept separately on the healing record.
    /// Never reuse a previous injury after clearance, or guess its location.
    pub(crate) fn pro_restriction(
        &self,
        id: u32,
        d: Date,
        days: u32,
        weeks: u32,
    ) -> Option<(Date, Option<InjuryKind>)> {
        let left = if days == 0 { weeks.saturating_mul(7) } else { days };
        if left == 0 {
            return None;
        }
        let back = d.add(left.min(36_500) as i32);
        let location = self.healing.get(&id).filter(|h| h.from <= d && d < h.back);
        Some(location.map_or((back, None), |h| (back.min(h.back), Some(h.kind))))
    }

    /// The day a man hurt on day `d` is due back, whichever store holds him.
    pub fn back_on(&self, id: u32, d: Date) -> Option<Date> {
        let yours = self.hurt.iter().filter(|h| h.id == id && h.until > d).map(|h| h.until).max();
        yours.max(self.other_hurt(id, d).map(|x| x.0))
    }

    /// Another team's player out hurt on day `d`: what it is and when he is back.
    pub fn other_hurt(&self, id: u32, d: Date) -> Option<(Date, Option<InjuryKind>)> {
        self.others_hurt.get(&id).copied().filter(|x| x.0 > d)
    }

    /// A real injury lands (realism audit item 1): out `days` from `on`.
    /// Every game and practice injury at every level comes through here, so
    /// his next development step reads what really happened to him.
    pub(crate) fn log_hurt(&mut self, id: u32, kind: InjuryKind, days: u32, on: Date) {
        self.year_hurt.entry(id).or_default().add(kind, days, on);
        // The part heals from here (engine gaps item 17): the injury he is
        // due back from last is the one that can go again.
        let back = on.add(days.min(36_500) as i32);
        let again = self.weak(id, on).is_some_and(|w| w.kind == kind);
        let now = Healing { kind, from: on, back, again };
        let e = self.healing.entry(id).or_insert(now);
        if back >= e.back {
            *e = now;
        }
        // Parts long since sound are let go once a week, at its first injury,
        // as the week began: a world read from its file sweeps this week
        // again and finds what the one that never stopped has.
        let week = Date(on.0 - on.0.rem_euclid(7));
        if week > self.healing_swept {
            self.healing.retain(|_, h| h.back.add(HEALING_KEEP) > week);
            self.healing_swept = week;
        }
    }

    /// His weak part on day `d` (engine gaps item 17): the last injury he
    /// is healing from or came back from, as weak as it still is
    /// (`sim::Weak::healing`); None for a sound man.
    pub fn weak(&self, id: u32, d: Date) -> Option<crate::game::sim::Weak> {
        let h = self.healing.get(&id)?;
        crate::game::sim::Weak::healing(h.kind, h.from.0, h.back.0, d.0)
    }

    /// Every man on a game team gets his weak part for the game's day.
    pub fn mark_weak(&self, team: &mut crate::game::GameTeam, d: Date) {
        if self.healing.is_empty() {
            return;
        }
        for g in team.players.iter_mut() {
            g.weak = self.weak(g.id, d);
        }
    }

    /// His real injuries since his last step, taken for the step.
    pub(crate) fn take_hurt(&mut self, id: u32) -> crate::development::YearHurt {
        self.year_hurt.remove(&id).unwrap_or_default()
    }

    /// Another team's player hurt until `back`: the later of two days
    /// stands. A day on or before the sweep floor (`game_injuries`) means the
    /// floor no longer holds. Every writer of `others_hurt` comes through
    /// here, so the floor stays true (world speed lane).
    pub(crate) fn note_other_hurt(&mut self, id: u32, back: Date, kind: InjuryKind) {
        if self.others_floor.is_some_and(|f| back <= f) {
            self.others_floor = None;
        }
        let e = self.others_hurt.entry(id).or_insert((back, Some(kind)));
        if back > e.0 {
            *e = (back, Some(kind));
        }
    }

    /// Arrived in the last two weeks (a save from before reads nobody as new).
    pub fn is_new(&self, id: u32, d: Date) -> bool {
        !self.arrived.is_empty() && self.arrived.iter().find(|a| a.0 == id).is_none_or(|a| a.1 > d.add(-14))
    }

    pub fn install_level(&self, key: InstallKey) -> f32 {
        self.installs.iter().find(|i| i.key == key).map_or(0.0, |i| i.level)
    }

    pub(crate) fn note(&mut self, date: Date, id: u32, dept: &str, text: String) {
        self.notes.push(Note { date, id, dept: dept.to_string(), text });
        if self.notes.len() > 400 {
            self.notes.drain(..self.notes.len() - 400);
        }
    }

    /// Registers the saved designs as concepts (after a load).
    pub fn register_designs(&mut self) {
        self.design_ids = self
            .designs
            .iter()
            .map(|d| crate::game::playbook::register_concept(crate::game::designer::to_concept(&d.design)))
            .collect();
    }

    pub fn design_concept(&mut self, k: usize) -> Option<usize> {
        if self.design_ids.len() != self.designs.len() {
            self.register_designs();
        }
        self.design_ids.get(k).copied()
    }
}

/// Your team as training sees it.
#[derive(Clone, Debug)]
pub struct SeatTeam {
    pub tier: Tier,
    pub level: crate::player::Level,
    pub frame: Frame,
    pub weeks: [u8; BLOCKS],
    pub state: &'static str,
    pub heat: bool,
    /// The people on your roster (indices).
    pub roster: Vec<usize>,
    pub style: crate::tendencies::Style,
    /// Your team's games in the coming days.
    pub games: Vec<Date>,
}

/// Your staff's code for a project's owner (`progression::staff_code`).
pub(crate) fn seat_staff_code(w: &World) -> Option<u32> {
    use crate::progression::{StaffAt, staff_code};
    let seat = w.seat?;
    Some(match (seat.nfl_team, seat.college(), seat.school()) {
        (Some(t), _, _) => staff_code(StaffAt::Nfl, t),
        (_, Some(c), _) => staff_code(StaffAt::College, c),
        (_, _, Some(h)) => staff_code(StaffAt::HighSchool, h),
        _ => return None,
    })
}

/// The words that mark a holdover project's note, so it is written once.
const HOLDOVER: &str = "the staff before you set";

/// A note for each project the staff before you set that still runs on your
/// team (the gap "projects the staff before you set"): no AI staff manages
/// your rooms, so it runs until you end it. The position coach (a skill
/// project) or the strength staff (a body project) writes it once, the
/// first week it runs on your staff.
pub fn holdover_notes(w: &World, roster: &[usize]) -> Vec<(u32, &'static str, String)> {
    let Some(staff) = seat_staff_code(w) else { return Vec::new() };
    let mut out = Vec::new();
    for &i in roster {
        let p = &w.people[i].player;
        let pr = &p.prog;
        if pr.left_behind(staff) {
            continue;
        }
        let said =
            |dept: &str| w.training.notes.iter().any(|n| n.id == p.id && n.dept == dept && n.text.contains(HOLDOVER));
        if let Some(a) = pr.project().filter(|_| !pr.yours)
            && !said("position")
        {
            out.push((
                p.id,
                "position",
                format!(
                    "is on a {} project {HOLDOVER}. It runs until you end it on his Development tab, and his other technique grows at {}% of its pace while it does",
                    crate::text::lower(a.label()),
                    (100.0 * (1.0 - crate::progression::PROJECT_COST)).round()
                ),
            ));
        }
        if let Some(k) = pr.body_project().filter(|_| !pr.body_yours)
            && !said("strength")
        {
            let what = match k {
                crate::progression::BodyKind::Strength => "strength",
                crate::progression::BodyKind::Speed => "speed",
            };
            out.push((
                p.id,
                "strength",
                format!("is on a {what} project {HOLDOVER}. It runs until you end it on his Development tab"),
            ));
        }
    }
    out
}

/// Your team now, with its frame for the football year of `y`.
pub fn seat_team(w: &World, frames: &Frames) -> Option<SeatTeam> {
    let seat = w.seat?;
    let style = w.career.as_ref().map_or_else(Default::default, |c| w.coaches[c.coach].style());
    let (tier, level, frame, weeks, state, heat, roster, games) = match seat.level {
        Cal::Nfl => {
            let t = seat.nfl_team?;
            let roster: Vec<usize> = w.clubs.get(t)?.roster.clone();
            let games = w.nfl_fixtures(Some(t)).iter().filter_map(|f| f.when).collect();
            (Tier::Pro, crate::player::Level::NFL, frames.pro, frames.pro_weeks, "", false, roster, games)
        }
        Cal::HighSchool => {
            let h = seat.program?;
            let s = w.high_schools.get(h)?.state;
            let (f, wk, code, heat) = frames.states.get(s)?;
            let games = w.hs_fixtures(h).iter().map(|f| f.date).collect();
            let roster = w.high_schools[h].roster.clone();
            (Tier::High, crate::player::Level::HS, *f, *wk, *code, *heat, roster, games)
        }
        _ => {
            let c = seat.program?;
            let prog = w.programs.get(c)?;
            let (f, wk) = frames.program(c, prog.division);
            let games = w.college_fixtures(Some(c)).iter().map(|f| f.date).collect();
            let level = crate::world::division_level(prog.division);
            (Tier::College, level, *f, *wk, "", false, prog.roster.clone(), games)
        }
    };
    let roster = roster
        .into_iter()
        .filter(|&i| {
            let p = &w.people[i];
            matches!(p.stage, Stage::HighSchool | Stage::College | Stage::Pro)
        })
        .collect();
    Some(SeatTeam { tier, level, frame, weeks, state, heat, roster, style, games })
}

/// Your team's frame for the football year of `y`, the same `seat_team`
/// reads, without the roster (Continue's training block stops).
pub fn seat_frame(w: &World, y: &crate::calendar::YearDates) -> Option<Frame> {
    let seat = w.seat?;
    match seat.level {
        Cal::Nfl => seat.nfl_team.map(|_| Frame::pro(y, false)),
        Cal::HighSchool => {
            let s = w.high_schools.get(seat.program?)?.state;
            (s < w.states.len()).then(|| super::week::state_frame(w, y, s).0)
        }
        Cal::College => seat.program.filter(|&c| c < w.programs.len()).map(|c| super::week::program_frame(w, y, c)),
        _ => None,
    }
}

/// The books of a slot for checking a template (a mid-block week).
pub fn slot_books(st: &SeatTeam, slot: Slot) -> [Book; 7] {
    let b = match slot {
        Slot::Game | Slot::Bye => Block::Season,
        Slot::Camp => Block::Camp,
        Slot::Spring => Block::Spring,
        Slot::Winter => Block::Winter,
        Slot::Summer => Block::Summer,
        Slot::Bowl => Block::Postseason,
        Slot::Phase1 => Block::Phase1,
        Slot::Phase2 => Block::Phase2,
        Slot::Otas => Block::Otas,
        Slot::Own => Block::Quiet,
    };
    std::array::from_fn(|_| {
        Book { big: st.frame.big, ..super::rules::book(st.tier, b, st.frame.season, 30, st.state, st.heat) }
            .cut(st.frame.cut_on(b, st.frame.start))
    })
}

/// The week planned from Monday `monday`: its block and slot, the books,
/// the week as your staff will run it (your edits, your template or your
/// staff's default, kept inside the rules), the neutral week, and what the
/// staff had to change.
pub struct PlannedWeek {
    pub monday: Date,
    /// The practice days' weather and where the team went (TR15).
    pub weather: [Option<DayWeather>; 7],
    pub block: Block,
    pub slot: Slot,
    pub books: [Book; 7],
    pub week: Week,
    pub neutral: Week,
    pub fitted: Vec<String>,
    pub games: Vec<Date>,
    pub yours: bool,
    /// Run as you wrote it, past the rules (topic 3).
    pub pushed: bool,
    /// Sandbox mode's practice rules lift this week: it is yours and you
    /// are the head coach, so it runs as written and opens no case.
    pub lifted: bool,
}

pub fn planned(w: &World, st: &SeatTeam, monday: Date) -> PlannedWeek {
    let block = block_of_week(&st.frame, monday);
    let bk = books(&st.frame, monday, st.state, st.heat);
    let games: Vec<Date> = st.games.iter().copied().filter(|&g| g >= monday && g < monday.add(7)).collect();
    let bowl = block == Block::Postseason && st.games.iter().any(|&g| g >= monday);
    let slot = Slot::of(block, !games.is_empty(), bowl);
    let t = &w.training;
    let tpl = |s: Slot| super::week::template_of(&t.templates, st.tier, s, &st.style);
    let pushed = t.pushed == Some(monday) && t.this_week.as_ref().is_some_and(|(m, _)| *m == monday);
    let (mut wk, yours) = match &t.this_week {
        Some((m, wk)) if *m == monday => (wk.clone(), true),
        _ => {
            let mut wk = week_from(slot, monday, &games, &tpl(slot), &tpl(Slot::Bye));
            super::plan::extras(&st.frame, monday, &mut wk);
            (wk, t.templates.iter().any(|(s, _)| *s == slot))
        }
    };
    // A testing day you called takes the day's training (Cain 2026-11-15).
    super::plan::called(monday, &t.calls, &mut wk);
    let before = wk.clone();
    // Sandbox mode's practice rules (a test switch): your own week or
    // template runs as written, like a pushed week, and nobody looks into
    // it. Your staff's default week and a head coach's week you only assist
    // in keep the rules.
    let lifted = yours && w.seat_head() && w.sandbox(crate::world::sandbox::Switch::PracticeRules);
    let free = pushed || lifted;
    if !free {
        fit(&mut wk, &bk);
    }
    // A state's heat rule cuts a hot day's practice to an hour (update 3,
    // F9); a week run past the rules ignores it.
    let mut heat_cut = (0u8, [0.0; 7]);
    if !free
        && st.tier == Tier::High
        && st.heat
        && let Some(h) = w.seat_school()
    {
        let (hot, hi) = super::week::hot_days(w.options.seed as u64, w.high_schools[h].state, st.state, monday);
        heat_cut = (super::week::heat_cut(&mut wk, hot), hi);
    }
    // What is left of the block's counts (spring's 15 practices, the NFL's
    // 14 padded practices in season).
    let mut lim = block_limits(st.tier, block, st.frame.season);
    // Practices a case took away from this block.
    let lost: u16 = t.lost.iter().filter(|l| l.0 == block && l.1 == st.frame.season).map(|l| l.2).sum();
    if lost > 0 {
        let base = if lim.practices == u16::MAX { st.weeks[block as usize] as u16 * 5 } else { lim.practices };
        lim.practices = base.saturating_sub(lost);
    }
    let used = match t.counts {
        Some((b, s, c)) if b == block && s == st.frame.season && !t.log.last().is_some_and(|l| l.monday == monday) => c,
        Some((b, s, mut c)) if b == block && s == st.frame.season => {
            // Re-planning the week already counted: take it back out.
            if let Some(l) = t.log.last() {
                let mut back = Counts::default();
                back.add_week(&l.week);
                c.practices = c.practices.saturating_sub(back.practices);
                c.contact = c.contact.saturating_sub(back.contact);
                c.padded = c.padded.saturating_sub(back.padded);
                c.scrimmages = c.scrimmages.saturating_sub(back.scrimmages);
            }
            c
        }
        _ => Counts::default(),
    };
    if !free {
        super::plan::fit_block(&mut wk, &used, &lim);
    }
    let mut fitted = Vec::new();
    if wk != before {
        for (k, (a, b)) in before.days.iter().zip(wk.days.iter()).enumerate() {
            if a != b {
                let day = crate::calendar::Weekday::ALL[k].name();
                if heat_cut.0 & (1 << k) != 0 {
                    fitted.push(format!(
                        "{day}: heat index {:.0} F at 3 PM, so the state's heat rule cuts practice to an hour, moved to the evening.",
                        heat_cut.1[k]
                    ));
                } else {
                    fitted.push(format!("{day}: toned down to stay within the rules ({}).", bk[k].rule));
                }
            }
        }
    }
    let nk = super::week::staff_week(st.tier, &st.frame.whole(), monday, &games, bowl, st.state, st.heat, &|s| {
        neutral(st.tier, s)
    });
    let weather = practice_weather(w, st, monday, &wk);
    weather_cuts(&mut wk, &weather);
    PlannedWeek { monday, weather, block, slot, books: bk, week: wk, neutral: nk, fitted, games, yours, pushed, lifted }
}

/// Saves a template for a slot after checking it against the slot's rules
/// (a period the rules forbid can't be saved, topic 1).
pub fn save_template(w: &mut World, slot: Slot, t: Template) -> Result<(), Vec<Breach>> {
    let y = w.dates.clone();
    let frames = Frames::new(w, &y);
    let st = seat_team(w, &frames).ok_or_else(|| vec![Breach { day: None, text: "You have no team.".into() }])?;
    let bk = slot_books(&st, slot);
    let mut probe = Week { days: t.clone() };
    if slot == Slot::Game {
        probe.days[6].game = true;
    }
    // Sandbox mode's practice rules: any template saves.
    let breaches =
        if w.sandbox(crate::world::sandbox::Switch::PracticeRules) { Vec::new() } else { check_week(&bk, &probe) };
    if !breaches.is_empty() {
        return Err(breaches);
    }
    w.training.templates.retain(|(s, _)| *s != slot);
    w.training.templates.push((slot, t));
    Ok(())
}

/// Clears a slot back to your staff's default.
pub fn reset_template(w: &mut World, slot: Slot) {
    w.training.templates.retain(|(s, _)| *s != slot);
}

/// Saves this week's own plan after checking it against the week's books.
/// With `push` a plan past the rules is kept as written (topic 3: real
/// staffs do it), and it may be found out.
pub fn save_this_week(w: &mut World, monday: Date, wk: Week, push: bool) -> Result<(), Vec<Breach>> {
    let y = w.dates.clone();
    let frames = Frames::new(w, &y);
    let st = seat_team(w, &frames).ok_or_else(|| vec![Breach { day: None, text: "You have no team.".into() }])?;
    let bk = books(&st.frame, monday, st.state, st.heat);
    let mut breaches = check_week(&bk, &wk);
    let block = block_of_week(&st.frame, monday);
    if let Some((b, s, used)) = w.training.counts
        && b == block
        && s == st.frame.season
    {
        let mut c = used;
        c.add_week(&wk);
        breaches.extend(c.over(&block_limits(st.tier, block, s)).into_iter().map(|t| Breach { day: None, text: t }));
    }
    // Sandbox mode's practice rules: the week saves as your own, not pushed.
    if w.sandbox(crate::world::sandbox::Switch::PracticeRules) {
        breaches.clear();
    }
    if !breaches.is_empty() && !push {
        return Err(breaches);
    }
    w.training.pushed = (push && !breaches.is_empty()).then_some(monday);
    w.training.this_week = Some((monday, wk));
    Ok(())
}

/// Each player's role this week: his place on your depth chart.
/// A practice group: with the ones, the twos, or apart.
pub const GROUP_ONES: u8 = 0;
pub const GROUP_TWOS: u8 = 1;
pub const GROUP_APART: u8 = 2;
/// Practice weeks of groups kept (what his place reads: his last two).
pub const GROUP_WEEKS: usize = 4;
/// Practice weeks kept for the record of work (lane MT2): two years, longer
/// than any promise's window. Proposed, not confirmed.
pub const WORK_WEEKS: usize = 104;
/// From this roster size the young players outside the two-deep work
/// apart; below it they practise with the twos (`practice::run`).
pub const APART_ROSTER: usize = 70;

/// Keeps each man's group in this week's practice (`SeatTraining::groups`).
fn record_groups(w: &mut World, st: &SeatTeam, roles: &HashMap<usize, Role>, d: Date) {
    let apart = st.roster.len() >= APART_ROSTER;
    let mut g: Vec<(u32, u8)> = roles
        .iter()
        .filter_map(|(&i, &r)| {
            let k = match r {
                Role::Starter => GROUP_ONES,
                Role::Backup => GROUP_TWOS,
                Role::Young if apart => GROUP_APART,
                Role::Young => GROUP_TWOS,
                Role::Specialist => return None,
            };
            Some((w.people[i].player.id, k))
        })
        .collect();
    g.sort_unstable();
    let long = &mut w.training.worked;
    long.retain(|x| x.0 != d);
    long.push((d, g.clone()));
    let n = long.len().saturating_sub(WORK_WEEKS);
    long.drain(..n);
    let gs = &mut w.training.groups;
    gs.retain(|x| x.0 != d);
    gs.push((d, g));
    let n = gs.len().saturating_sub(GROUP_WEEKS);
    gs.drain(..n);
}

pub fn roles(w: &World, st: &SeatTeam) -> HashMap<usize, Role> {
    let mut out = HashMap::new();
    let mut by_pos: BTreeMap<Position, Vec<usize>> = BTreeMap::new();
    for &i in &st.roster {
        by_pos.entry(w.people[i].player.position).or_default().push(i);
    }
    for (pos, mut list) in by_pos {
        let order = w.seat_depth.iter().find(|(p, _)| *p == pos).map(|(_, ids)| ids.clone()).unwrap_or_default();
        list.sort_by(|&a, &b| {
            let ka = order.iter().position(|&id| id == w.people[a].player.id).unwrap_or(usize::MAX);
            let kb = order.iter().position(|&id| id == w.people[b].player.id).unwrap_or(usize::MAX);
            ka.cmp(&kb).then(w.people[b].player.overall().same_cmp(&w.people[a].player.overall()))
        });
        let s = crate::world::folk::parts::catalogue::your_places(w, pos);
        for (k, i) in list.into_iter().enumerate() {
            let role = if pos.is_specialist() {
                Role::Specialist
            } else if k < s.starters {
                Role::Starter
            } else if k < s.starters + s.rotation.max(1) {
                Role::Backup
            } else {
                Role::Young
            };
            out.insert(i, role);
        }
    }
    out
}

/// A player's own week: his plan's extra work added, rest days and an
/// injury taken off.
/// A man held out of practice for grades (talk direction TD13): his week
/// without the field and the mats, as a hurt man's, and no rehab: that time
/// is class and tutoring.
pub fn pulled_week(base: &Week, plan: &Plan) -> Week {
    let mut wk = own_week(base, plan, true, false);
    for d in wk.days.iter_mut() {
        d.periods.retain(|p| p.kind != Kind::Recovery);
    }
    wk
}

pub fn own_week(base: &Week, plan: &Plan, hurt: bool, does_extra: bool) -> Week {
    let mut wk = base.clone();
    if hurt {
        for d in wk.days.iter_mut() {
            // The classroom and the weight room he can do; no field, no mats.
            d.periods.retain(|p| !p.kind.on_field() && !matches!(p.kind, Kind::MatDrills | Kind::Testing));
            if !d.periods.is_empty() {
                d.periods.push(Period::new(Kind::Recovery, 45, super::plan::Gear::None, super::plan::Contact::Air));
            }
        }
        return wk;
    }
    let mut rested = 0;
    for d in wk.days.iter_mut() {
        if rested < plan.rest && d.periods.iter().any(|p| p.kind.on_field()) && !d.game {
            d.periods.retain(|p| !p.kind.on_field());
            rested += 1;
        }
    }
    if does_extra && plan.extra > 0 {
        let g = super::plan::Gear::None;
        let a = super::plan::Contact::Air;
        for d in wk.days.iter_mut().filter(|d| d.periods.iter().any(|p| p.kind.on_field())) {
            if plan.extra & 1 != 0 {
                d.periods.push(Period::new(Kind::Film, 20, g, a));
            }
            if plan.extra & 2 != 0 {
                d.periods.push(Period::new(Kind::Individual, 15, g, a));
            }
            if plan.extra & 4 != 0 {
                d.periods.push(Period::new(Kind::WeightRoom, 20, g, a));
            }
        }
    }
    wk
}

/// Where a focus is worked: a skill on the field, a read in the film room,
/// the body with the strength staff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Field,
    Film,
    Weights,
    Speed,
    Conditioning,
}

impl Place {
    pub fn of(a: Attr) -> Place {
        match family_of(a) {
            Family::Strength => Place::Weights,
            Family::Speed => Place::Speed,
            Family::Conditioning => Place::Conditioning,
            Family::Mental => Place::Film,
            Family::Technique | Family::Contact | Family::Kicking => Place::Field,
        }
    }

    /// The strength staff's: the weight room, speed work and conditioning.
    fn body(self) -> bool {
        !matches!(self, Place::Field | Place::Film)
    }
}

/// Whether a period's minutes work a focus (individual practice, topic
/// 5.4): his position's individual work, one-on-ones, kicking stations,
/// ball security, routes on air and the young players' period; for a
/// mental skill the film room, installs and position meetings instead, for
/// strength the weight room, for speed the speed and mobility work and for
/// stamina the conditioning and the mats.
fn works_focus(p: &Period, place: Place) -> bool {
    match place {
        Place::Field => matches!(
            p.kind,
            Kind::Individual | Kind::OneOnOnes | Kind::KickStations | Kind::BallSecurity | Kind::OnAir | Kind::Young
        ),
        Place::Film => {
            matches!(p.kind, Kind::Film | Kind::Install | Kind::VrReps | Kind::Vision)
                || (p.kind == Kind::Meeting && p.what == 2)
        }
        Place::Weights => p.kind == Kind::WeightRoom,
        Place::Speed => matches!(p.kind, Kind::Speed | Kind::Mobility),
        Place::Conditioning => matches!(p.kind, Kind::Conditioning | Kind::MatDrills),
    }
}

/// The minutes a week a focus gets (individual practice, topic 5b;
/// proposed, not confirmed): the coach who works it gives it the usual 30 of
/// a neutral week's time at its place, more or fewer as his own week has
/// more or less of it (his reps in each period), and every minute of his own
/// extra work there goes to it. On his own time, what he works
/// on alone: 20 minutes times his own effort.
pub fn focus_minutes(
    mine: &Week,
    neutral: &Week,
    extra: &Week,
    role: Role,
    camp: bool,
    place: Place,
    own_effort: Option<f64>,
) -> f64 {
    if let Some(e) = own_effort {
        return 20.0 * e;
    }
    let mins = |wk: &Week| -> f64 {
        wk.days
            .iter()
            .flat_map(|d| &d.periods)
            .filter(|p| works_focus(p, place))
            .map(|p| p.min as f64 * super::work::reps(p.who, role, camp))
            .sum()
    };
    let usual = mins(neutral);
    let base = if usual > 0.0 { crate::development::USUAL_FOCUS_MINUTES * mins(mine) / usual } else { 0.0 };
    base + (mins(extra) - mins(mine)).max(0.0)
}

/// A point's minutes on flaws and tools: a staff's week with no period
/// that works it (winter's weight room, the summer program's lifting, a
/// December with no bowl) gives none, however much he adds on his own.
fn staff_minutes(neutral: &Week, place: Place, mins: f64) -> f64 {
    if staff_works(neutral, place) { mins } else { 0.0 }
}

/// Whether a staff's week has a period with the staff that works a point
/// (on the field, or in the film room for a film-room one). The players'
/// own routes on air (`what` 1: winter, the summer program, the quiet
/// weeks) have no coach in them.
pub fn staff_works(neutral: &Week, place: Place) -> bool {
    neutral
        .days
        .iter()
        .flat_map(|d| &d.periods)
        .any(|p| works_focus(p, place) && p.min > 0 && !(p.kind == Kind::OnAir && p.what == 1))
}

/// The coming weeks of your team's calendar, from the next week's pass:
/// whether each has individual time for a point on the field and in the
/// film room (individual practice: the plan moves only on these weeks, so
/// the Development tab's dates count them). Each football year's own frame,
/// its schedule for this one and the usual games after; a bowl in later
/// years when this year has one.
pub fn work_weeks(w: &World, n: u32) -> Vec<(bool, bool)> {
    work_calendar(w, n, |_, _, _, _, _| {})
}

/// `visit` gets each week as growth reads it: the football year without a
/// practice penalty (`Frame::whole`), the Monday, the staff's week under
/// one, the same week without it, and whether coaches may work with him.
fn work_calendar(w: &World, n: u32, mut visit: impl FnMut(&Frame, Date, &Week, &Week, bool)) -> Vec<(bool, bool)> {
    let y = w.dates.clone();
    let frames = Frames::new(w, &y);
    let Some(st) = seat_team(w, &frames) else { return vec![(true, true); n as usize] };
    let mut m = w.today.on_or_after(crate::calendar::Weekday::Mon);
    if w.training.log.last().is_some_and(|l| l.monday >= m) {
        m = m.add(7);
    }
    let bowl_now = st.games.iter().any(|&g| st.frame.block(g) == Block::Postseason);
    let mut frame = st.frame;
    let mut out = Vec::with_capacity(n as usize);
    for _ in 0..n {
        while m > frame.end {
            let next = crate::calendar::YearDates::new(frame.season + 1);
            match seat_frame(w, &next) {
                Some(f) => frame = f,
                None => break,
            }
        }
        let block = block_of_week(&frame, m);
        let this_year = frame.season == st.frame.season;
        let games: Vec<Date> = if this_year {
            st.games.iter().copied().filter(|&g| g >= m && g < m.add(7)).collect()
        } else {
            super::week::usual_games(st.tier, block, m)
        };
        let bowl = block == Block::Postseason
            && if this_year {
                st.games.iter().any(|&g| g >= m && frame.block(g) == Block::Postseason)
            } else {
                bowl_now
            };
        let staffs = |f: &Frame| {
            super::week::staff_week(st.tier, f, m, &games, bowl, st.state, st.heat, &|s| {
                super::plan::neutral(st.tier, s)
            })
        };
        let nk = staffs(&frame);
        let whole = frame.whole();
        let full = (whole != frame).then(|| staffs(&whole));
        let coaches = books(&frame, m, st.state, st.heat).iter().any(|b| b.coaches);
        visit(&whole, m, &nk, full.as_ref().unwrap_or(&nk), coaches);
        out.push((coaches && staff_works(&nk, Place::Field), coaches && staff_works(&nk, Place::Film)));
        m = m.add(7);
    }
    out
}

/// The minutes a week a focus on a rating gets over the coming year, as
/// growth reads them: every week's own minutes (`focus_minutes`), each
/// counted by how much of the rating's year lands in it. A week with no
/// time where it is worked gives none: strength counts winter's weight room,
/// a skill the season's individual periods. The usual weeks and his plan as
/// they are today, and no future injuries.
pub(crate) fn focus_minutes_ahead(w: &World, i: usize, rating: Attr) -> f64 {
    use super::instruction::Instruction;
    let person = &w.people[i];
    let p = &person.player;
    let role = Role::of(p.position, person.last_role);
    let plan = w.training.plan_of(p.id);
    let family = family_of(rating);
    let place = Place::of(rating);
    let own = super::offseason::own_effort(person, w.year, w.today);
    let extra = extra_chance(p);
    let (mut year, mut blocks) = (None, [0; BLOCKS]);
    let (mut minutes, mut reach) = (0.0, 0.0);
    let _ = work_calendar(w, 52, |frame, day, week, usual, coaches| {
        if year != Some(frame.season) {
            year = Some(frame.season);
            blocks = frame.weeks();
        }
        let block = block_of_week(frame, day);
        let lands = weekly_base(frame, &blocks, block)[family as usize];
        let camp = block == Block::Camp;
        let hurt = w.training.hurt_on(p.id, day).is_some_and(|h| h.from <= day);
        let plain = own_week(week, &plan, hurt, false);
        let mins = |mine: &Week, place| {
            focus_minutes(&plain, usual, mine, role, camp, place, if coaches { None } else { Some(own) })
        };
        let got = if w.open_development() && !place.body() {
            Instruction::from_week(&plain, usual, role, camp, (mins(&plain, Place::Field), mins(&plain, Place::Film)))
                .restricted(hurt, !coaches)
                .field_minutes()
        } else {
            let alone = mins(&plain, place);
            alone + extra * (mins(&own_week(week, &plan, hurt, true), place) - alone)
        };
        // A focus lifts no more past an hour (`Focus::lift`).
        minutes += lands * got.min(60.0);
        reach += lands;
    });
    if reach > 0.0 { minutes / reach } else { crate::development::USUAL_FOCUS_MINUTES }
}

/// A taught skill's rating by each coming year's end in an open career:
/// with a priority on it, and with everyday work alone. Only the calendar
/// and copies of the rating advance: the usual weeks, less what a practice
/// penalty takes away, his age, his coaches, his role and his own hours as
/// they are today, and no future injuries.
pub(crate) fn instruction_projection(w: &World, i: usize, rating: Attr, minutes: f64, years: u32) -> Vec<(f64, f64)> {
    use super::across::scout_share;
    use super::instruction::{Days, Instruction, classroom, skill_week};
    use crate::open_learning::{FOCUS_MINUTES, FocusWeek};
    let person = &w.people[i];
    let p = &person.player;
    let role = Role::of(p.position, person.last_role);
    let plan = w.training.plan_of(p.id);
    let amount = (minutes / FOCUS_MINUTES).clamp(0.0, 1.0);
    let g = p.train.ctx(p, None, None);
    let own = hours_of(w, i).map_or(1.0, |h| h.worth());
    // What he does now, taken to last.
    let uses = super::jobs::Uses::read(p);
    let lesson = uses.lesson(rating);
    // Whom he works against today, taken to last too.
    let across = w
        .training_team()
        .and_then(|st| super::hours::team_spots(w, &st.roster).remove(&i))
        .map_or(Default::default(), |s| s.across);
    // The games his role plays teach him too, spread over the season.
    let played = if p.train.reps_in_season() {
        let share = person.last_role.map_or(0.0, |r| match r {
            crate::player::PlayingTime::Starter => 1.0,
            crate::player::PlayingTime::Rotation => 0.55,
            _ => 0.0,
        });
        crate::development::reps_ratio(share).same_powf(rating.profile().experience) - 1.0
    } else {
        0.0
    };
    let mut history = p.learning.unwrap_or_default();
    let mut age = p.age;
    // Without the priority, and with it.
    let mut attrs = [p.attributes; 2];
    let mut clock = p.train;
    let mut year = None;
    let mut result = Vec::new();
    let mut blocks = [0; BLOCKS];
    let absorb = absorb_factor(p);
    let _ = work_calendar(w, years.saturating_mul(54), |frame, day, week, usual, coaches| {
        if result.len() >= years as usize {
            return;
        }
        let block = block_of_week(frame, day);
        if year != Some(frame.season) {
            if year.is_some() {
                result.push((attrs[0].get(rating), attrs[1].get(rating)));
                clock = Default::default();
                age += 1;
            }
            if result.len() >= years as usize {
                return;
            }
            year = Some(frame.season);
            blocks = frame.weeks();
        }
        if history.already_processed(day.0) {
            return;
        }
        let base = cover(&mut clock, &weekly_base(frame, &blocks, block));
        let camp = block == Block::Camp;
        let hurt = w.training.hurt_on(p.id, day).is_some_and(|h| h.from <= day);
        let r = ratio(&week_work(week, role, camp, absorb), &week_work(usual, role, camp, absorb));
        let worked = if hurt { classroom(&base, &r, 1.0) } else { share(&base, &r, 1.0) };
        let across = if hurt { 1.0 } else { across.week(scout_share(week, camp)[role as usize]) };
        let days = Days { passed: base, worked, own, around: Default::default(), across };
        let games = if block == Block::Season && !hurt { played / blocks[block as usize].max(1) as f64 } else { 0.0 };
        if coaches && amount > 0.0 {
            let restricted = own_week(week, &plan, hurt, false);
            let mins = |place| focus_minutes(&restricted, usual, &restricted, role, camp, place, None);
            let teaching =
                Instruction::from_week(&restricted, usual, role, camp, (mins(Place::Field), mins(Place::Film)))
                    .restricted(hurt, false);
            let mut first = teaching.point(rating);
            first.attended_fraction *= amount;
            let lesson = FocusWeek {
                monday: day.0,
                covered_share: base[super::instruction::lesson_family(p) as usize],
                learning: g.learning(age) * own,
                fresh: crate::open_learning::fresh_pay(g.level),
                first,
                second: None,
                verified: &[rating],
                carried: &Carried::read(&attrs[1], p.position, f64::from(age), &uses),
            };
            let _ = history.settle(&mut attrs[1], lesson);
        }
        for a in &mut attrs {
            let carried = Carried::read(a, p.position, f64::from(age), &uses);
            skill_week((p.position, history.past()), a, rating, lesson, &carried, &g, age, &days, games);
        }
    });
    if year.is_some() && result.len() < years as usize {
        result.push((attrs[0].get(rating), attrs[1].get(rating)));
    }
    result
}

/// What a week's non-contact periods do beyond growth and prep (proposed,
/// not confirmed): a third morning of mat drills costs mood (TR6); routes
/// on air warm the quarterback's timing with his receivers (TR20); outings
/// and the leadership council lift the room and help friendships form
/// (TR32, TR33); study hall moves a flagged player's grades (TR14: under
/// the level's eligibility line or in his first semester, `study_flag`).
fn team_effects(w: &mut World, st: &SeatTeam, pw: &PlannedWeek) {
    let on_air = |p: &Period| p.kind == Kind::OnAir;
    let air = minutes(&pw.week, on_air) - minutes(&pw.neutral, on_air);
    let social = |p: &Period| matches!(p.kind, Kind::TeamBuilding | Kind::Council);
    let tb = minutes(&pw.week, social) - minutes(&pw.neutral, social);
    let mats = pw.week.days.iter().filter(|x| x.periods.iter().any(|p| p.kind == Kind::MatDrills)).count();
    let halls = |wk: &Week| wk.days.iter().flat_map(|x| &x.periods).filter(|p| p.kind == Kind::StudyHall).count();
    let hall = halls(&pw.week) as f64 - halls(&pw.neutral) as f64;
    let t = &mut w.training;
    t.air = (t.air * 0.97 + (0.001 * air / 30.0) as f32).clamp(-0.05, 0.1);
    t.bonds = (t.bonds + (0.01 * tb / 60.0) as f32).clamp(-0.15, 0.25);
    let room = clamp(0.004 * tb / 60.0, -0.01, 0.015) as f32;
    let grind = if mats > 2 { -0.02 * (mats - 2) as f32 } else { 0.0 };
    let years: Vec<(i32, bool)> = st
        .roster
        .iter()
        .map(|&i| (crate::world::grades::year_now(w, &w.people[i]), crate::world::grades::first_term(w, &w.people[i])))
        .collect();
    let season = crate::world::grades::academic_season(w);
    let division = w.people.get(st.roster.first().copied().unwrap_or(0));
    let division = division.and_then(|p| p.college).map(|c| w.programs[c].division);
    for (k, &i) in st.roster.iter().enumerate() {
        let id = w.people[i].player.id;
        if grind < 0.0 {
            crate::world::folk::talks::mood_event(w, id, crate::world::folk::talks::Reason::Practice, grind);
        }
        let p = &mut w.people[i];
        p.mood = (p.mood + room).clamp(-1.0, 1.0);
        // The same men the practice screen lists, by his transcript.
        if hall != 0.0 && study_flag(st.tier, division, season, crate::world::grades::gpa(p), years[k].0, years[k].1) {
            p.bg.gpa = clamp(p.bg.gpa + crate::world::classes::HALL * hall, 0.0, 4.0);
        }
    }
}

/// The level's real academic eligibility line (update 3, F12): a high
/// schooler's 2.0; in college his division's, the freshman's core average
/// (Division I's 2.3, Division II's 2.2, the NAIA's 2.3, a 2.0 where no
/// association asks one), then its line after each year
/// (`progress::line_after`: Division I's progress toward a degree at 90%,
/// 95% and 100% of a 2.0, so 1.8, 1.9 and 2.0). `season` is the academic
/// year in progress, by its fall, and `year` is his year in school
/// in the academic year in progress (`grades::year_now`, 1 for a first-year
/// man): the NCAA reads years enrolled, so a year he sat (a redshirt, a
/// transfer's sit) moves him on as a year he played does. Before, it read
/// his seasons played, so a redshirt sophomore met a freshman's line. Study
/// hall and the practice screen flag the players under it, and every
/// college player in his first term.
pub fn eligibility_line(tier: Tier, division: Option<Division>, season: i32, year: i32) -> f64 {
    let Some(d) = division.filter(|_| tier == Tier::College) else { return 2.0 };
    match year {
        ..=1 => match d {
            Division::FBS | Division::FCS | Division::NAIA => 2.3,
            Division::D2 => 2.2,
            Division::D3 | Division::JUCO => 2.0,
        },
        // Where the association asked nothing after his first year (the NAIA
        // before 2022) his school's good standing did.
        _ => match progress::line_after(d, season - 1, year - 1) {
            x if x > 0.0 => x,
            _ => progress::GOOD_STANDING,
        },
    }
}

/// Whether study hall flags him (update 3, F12; TR14): under his line, or a
/// college man in his first term on campus (`grades::first_term`).
pub fn study_flag(tier: Tier, division: Option<Division>, season: i32, gpa: f64, year: i32, first_term: bool) -> bool {
    tier != Tier::Pro && (gpa < eligibility_line(tier, division, season, year) || (tier == Tier::College && first_term))
}

/// A week's minutes in the periods `f` picks.
fn minutes(wk: &Week, f: impl Fn(&Period) -> bool) -> f64 {
    wk.days.iter().flat_map(|x| &x.periods).filter(|p| f(p)).map(|p| p.min as f64).sum()
}

/// Mobility against the neutral week (TR23; proposed, not confirmed):
/// looser soft tissue, up to a tenth fewer hamstrings, a tenth more when
/// it's cut.
fn limber(pw: &PlannedWeek) -> f64 {
    limber_of(&pw.week, &pw.neutral)
}

/// Your team's week seed (the same in the Monday pass and the screens).
pub(crate) fn seat_seed(w: &World, d: Date) -> u64 {
    w.options.seed as u64 ^ (d.0 as u64) << 20 ^ 0x5EA7
}

/// Whether he really does the extra work he says he'll do this week.
fn does_extra(p: &crate::world::Person, seed: u64) -> bool {
    crate::world::season::key_uniform(seed ^ 0xE7, p.player.id as u64) < extra_chance(&p.player)
}

/// How often he really does it.
fn extra_chance(p: &crate::player::Player) -> f64 {
    let t = &p.personality;
    clamp(0.35 + 0.04 * t.work_ethic + 0.1 * t.traits.z(crate::player::Trait::Professionalism), 0.1, 0.98)
}

/// A man's own hours on your team today, for his page and his talks (open
/// careers; None for a man who isn't yours).
pub fn hours_of(w: &World, i: usize) -> Option<super::hours::Own> {
    let st = w.training_team().filter(|st| w.open_development() && st.roster.contains(&i))?;
    hours_today(w, &st, &[i]).remove(&i)
}

/// Every man's own hours on your team today, by his place in
/// `World::people` (open careers; empty otherwise).
pub fn team_hours(w: &World) -> HashMap<usize, super::hours::Own> {
    match w.training_team().filter(|_| w.open_development()) {
        Some(st) => hours_today(w, &st, &st.roster),
        None => HashMap::new(),
    }
}

fn hours_today(w: &World, st: &SeatTeam, men: &[usize]) -> HashMap<usize, super::hours::Own> {
    let monday = w.today.on_or_before(crate::calendar::Weekday::Mon);
    let study = super::study::Study::read(w, w.today);
    let world = (&super::hours::team_spots(w, &st.roster), &super::hours::homes(w, w.today), &study);
    let (block, seed) = (block_of_week(&st.frame, monday), seat_seed(w, monday));
    men.iter().map(|&i| (i, own_hours(w, st, i, world, block, w.today, does_extra(&w.people[i], seed)))).collect()
}

/// A man's own hours on your team on day `d` (open careers), with your
/// team's places and homes (`hours::team_spots`, `hours::homes`): `does`,
/// whether he really does the extra sessions in his plan.
fn own_hours(
    w: &World,
    st: &SeatTeam,
    i: usize,
    (spots, homes, study): (&HashMap<usize, super::hours::Spot>, &HashMap<u32, f64>, &super::study::Study),
    block: Block,
    d: Date,
    does: bool,
) -> super::hours::Own {
    let p = &w.people[i];
    let id = p.player.id;
    let extra = if does { w.training.plan_of(id).extra } else { 0 };
    let (usual, felt) = super::hours::beside(w, p);
    let life = super::hours::Life {
        usual,
        felt,
        fire: super::hours::fire_beside(w, p),
        spot: spots.get(&i).copied(),
        home: homes.get(&id).copied().unwrap_or(0.0),
        sport: st.tier == Tier::High && super::sports::ratio_now(p.sports, block, d).is_some(),
        study: study.of(p, &w.programs),
        talk: w.training.urged_on(id, d),
        // An hour each: the film session and the technique session after
        // practice (bit 4 is the weight room, which teaches no skill).
        asked: f64::from((extra & 3).count_ones()),
        sworn: super::word::sworn(&w.training, id),
    };
    super::hours::read(p, st.tier, (w.year, d), life)
}

/// A player's prep this week on your team (TR36): the AI's read, from his
/// own week (his rest days, his rehab, his extra film) against your
/// staff's neutral week. The screens read the week ahead with it before
/// Monday's pass, and the pass records the same word.
pub fn player_prep(w: &World, st: &SeatTeam, pw: &PlannedWeek, i: usize, role: Role) -> super::prep::Prep {
    prep_detail(w, st, pw, i, role, None).0
}

/// A player's prep with its parts: the minutes of his own week and his
/// role's minutes in the neutral week (a screen's "x of y"). `out`: whether
/// he was out hurt at the week's pass, for a page after it (None: as the
/// pass reads him now).
pub fn prep_detail(
    w: &World,
    st: &SeatTeam,
    pw: &PlannedWeek,
    i: usize,
    role: Role,
    out: Option<bool>,
) -> (super::prep::Prep, super::prep::Parts, super::prep::Parts) {
    use super::prep::{Parts, Prep, Status, against, out_this_week, parts, read};
    let d = pw.monday;
    let p = &w.people[i];
    let id = p.player.id;
    let plan = w.training.plan_of(id);
    let injury = w.training.hurt_on(id, d);
    let out = out.unwrap_or_else(|| p.pro.as_ref().is_some_and(|c| out_this_week(c.out_weeks)));
    let hurt = injury.is_some() || out;
    let key = super::prep::key(w.options.seed as u64, d);
    let practice = pw.week.days.iter().any(|x| x.periods.iter().any(|q| q.kind.on_field()));
    let pulled = crate::world::folk::grades_rule::sits_practice(w, id);
    let status = if hurt {
        if injury.is_some_and(|h| h.until <= d.add(3)) { Status::Limited } else { Status::Out }
    } else if pulled && practice {
        Status::Pulled
    } else if pw.books.iter().any(|b| b.voluntary) && !super::word::field::comes(w, p, d, key) {
        Status::Absent
    } else if st.tier == Tier::High && super::sports::ratio_now(p.sports, pw.block, d).is_some() {
        Status::Away
    } else if w.training.is_new(id, d) {
        Status::New
    } else if plan.rest > 0 && practice {
        Status::Rested
    } else {
        Status::Full
    };
    if pw.books.iter().all(|b| !b.coaches) {
        return (Prep::none(status), Parts::default(), Parts::default());
    }
    let camp = pw.block == Block::Camp;
    let mine = if status == Status::Pulled {
        pulled_week(&pw.week, &plan)
    } else {
        own_week(&pw.week, &plan, status == Status::Out, does_extra(p, seat_seed(w, d)))
    };
    let x = parts(&mine, role, camp);
    let n = parts(&pw.neutral, role, camp);
    let r = against(&x, &n, &parts(&pw.neutral, Role::Starter, camp));
    let years = crate::world::playbook::years(w, p, st.frame.season);
    // The week as it landed when your staff has it on record, the same rolls
    // before that.
    let went = w.training.week_of(id, d).unwrap_or_else(|| {
        let shape = super::attend::Shape::of(&mine, role, camp, 1.0);
        super::attend::roll(id, chance_of(w, st, pw, i), shape.on, shape.lifts, key)
    });
    (read(&p.player, &r, x.game, x.test, x.days, status, st.tier, st.frame.season, years, went), x, n)
}

/// The chance a man of yours misses a day of this week (`attend`).
fn chance_of(w: &World, st: &SeatTeam, pw: &PlannedWeek, i: usize) -> super::attend::Chance {
    let (p, d) = (&w.people[i], pw.monday);
    let c = super::attend::chance(p, st.tier, pw.block, super::hours::home_of(w, p.player.id, d), w.year, d);
    // His head coach's rule and his answers move what is his own doing, in
    // the weeks he has to be there (`attend::rule`).
    let away = st.tier == Tier::High && super::sports::ratio_now(p.sports, pw.block, d).is_some();
    if away || pw.books.iter().any(|b| b.voluntary) {
        c.voluntary()
    } else {
        c.led(super::attend::rule::pull_one(w, p, d))
    }
}

/// Words for how a family is coming along, from your staff's read.
fn family_words(f: Family, up: bool) -> &'static str {
    match (f, up) {
        (Family::Strength, true) => "is stronger at the point of attack",
        (Family::Strength, false) => "hasn't added strength",
        (Family::Speed, true) => "looks quicker in his drills",
        (Family::Speed, false) => "hasn't found any extra burst",
        (Family::Conditioning, true) => "is finishing the conditioning periods strong",
        (Family::Conditioning, false) => "is fading late in practice",
        (Family::Technique, true) => "is cleaner with his technique",
        (Family::Technique, false) => "is still sloppy with his technique",
        (Family::Contact, true) => "is winning more of the physical reps",
        (Family::Contact, false) => "is losing the physical reps",
        (Family::Kicking, true) => "is striking the ball better",
        (Family::Kicking, false) => "is inconsistent striking the ball",
        (Family::Mental, true) => "is playing faster, he sees it now",
        (Family::Mental, false) => "is thinking too much, he's not getting it",
    }
}

/// Your team's week: growth by your plan, habits, body plans, position
/// moves, load, practice injuries, practice battles on the engine, notes,
/// and the block report when a block ends. Returns your players (the
/// world's pass skips them).
pub(crate) fn week(w: &mut World, d: Date, frames: &Frames) -> Vec<usize> {
    w.training.my_risk = 0.0;
    let Some(st) = seat_team(w, frames) else { return Vec::new() };
    if w.design_ids_stale() {
        w.training.register_designs();
    }
    let pw = planned(w, &st, d);
    let roles = roles(w, &st);
    let focus = w.focus_by_person();
    let open = w.open_development();
    let mut receipts = Vec::new();
    let seed = seat_seed(w, d);
    let camp = pw.block == Block::Camp;
    // A practice penalty leaves what the year has to give as it was
    // (`Frame::whole`): the lost work shows against the neutral week.
    let whole = st.frame.whole();
    let base = weekly_base(&whole, &whole.weeks(), block_of_week(&whole, d));
    let mut moved: Vec<(u32, f32)> = std::mem::take(&mut w.training.moved);
    let mut injuries = 0;
    let mut notes: Vec<(u32, &'static str, String)> = Vec::new();
    let mut respotted: Vec<u32> = Vec::new();
    // Block counts.
    let season = st.frame.season;
    match w.training.counts {
        Some((b, s, _)) if b == pw.block && s == season => {}
        _ => w.training.counts = Some((pw.block, season, Counts::default())),
    }
    if let Some((_, _, c)) = w.training.counts.as_mut() {
        c.add_week(&pw.week);
    }
    let own_time = pw.books.iter().all(|b| !b.coaches);
    if !own_time {
        record_groups(w, &st, &roles, d);
    }
    // Who arrived when (TR8): a player new in the last two weeks reads as
    // new; a save from before this keeps everyone as he was.
    let ids: Vec<u32> = st.roster.iter().map(|&i| w.people[i].player.id).collect();
    let first = w.training.arrived.is_empty();
    w.training.arrived.retain(|a| ids.contains(&a.0));
    for id in ids {
        if !w.training.arrived.iter().any(|a| a.0 == id) {
            w.training.arrived.push((id, if first { d.add(-365) } else { d }));
        }
    }
    let mut away: Vec<(usize, f64)> = Vec::new();
    let (_, full_week, field_week) = week_load(&pw.week, Role::Starter, camp);
    let (_, neutral_full, neutral_field) = week_load(&pw.neutral, Role::Starter, camp);
    // Your NFL club's practice risk is your own week's (the clubs' rule:
    // padded and full-speed work against an average staff's), with the
    // mobility work's looser soft tissue.
    w.training.my_risk = if st.tier == Tier::Pro && !own_time && neutral_field > 0.0 {
        let risk = ((full_week + 10.0) / (neutral_full + 10.0)).sqrt()
            * ((field_week + 30.0) / (neutral_field + 30.0)).same_powf(0.3);
        (clamp(risk, 0.5, 2.0) * (0.77 + 0.23 * limber(&pw))) as f32
    } else {
        0.0
    };
    // Nutrition sessions feed the body plans (TR31; proposed, not
    // confirmed: a session a week the neutral week lacks moves a body plan
    // about a seventh faster).
    let nut = |wk: &Week| minutes(wk, |p| p.kind == Kind::Nutrition);
    let fuel = clamp(1.0 + 0.15 * (nut(&pw.week) - nut(&pw.neutral)) / (nut(&pw.neutral) + 30.0), 0.9, 1.15);
    // The nutrition center moves a body plan faster (Capital lane C2).
    let kitchen = match st.tier {
        Tier::College => w
            .seat
            .and_then(|s| s.program)
            .and_then(|p| w.programs.get(p))
            .map_or(1.0, crate::world::capital::rooms::body_plan_rate),
        // The club's cafeteria and nutrition (Capital lane C6).
        Tier::Pro => {
            w.seat.and_then(|s| s.nfl_team).map_or(1.0, |t| crate::world::capital::nfl::body_plan_rate(&w.capital, t))
        }
        _ => 1.0,
    };
    // The dietitians move a body plan faster (support departments, Q4).
    let diet = crate::world::departments::seat_team(w).map_or(1.0, |who| {
        crate::world::departments::diet_pace(crate::world::departments::team(
            w,
            who,
            crate::world::departments::Area::Diet,
        ))
    });
    let kitchen = kitchen * diet;
    let mut absent_ids: Vec<u32> = Vec::new();
    let mut craft_minutes: HashMap<usize, (f64, f64)> = HashMap::new();
    // Your staff's attendance record for the week.
    let mut short: Vec<super::attend::Short> = Vec::new();
    let mut skips: Vec<(u32, u8)> = Vec::new();
    let (spots, homes) =
        if open { (super::hours::team_spots(w, &st.roster), super::hours::homes(w, d)) } else { Default::default() };
    let firm = if open { super::lived::firm(w, crate::world::folk::Team::seat(w)) } else { 1.0 };
    let scout = super::across::scout_share(&pw.week, pw.block == Block::Camp);
    let study = super::study::Study::read(w, d);
    for &i in &st.roster {
        let id = w.people[i].player.id;
        if open && super::instruction::given(&w.people[i].player, d.0) {
            continue;
        }
        let role = *roles.get(&i).unwrap_or(&Role::Young);
        let plan = w.training.plan_of(id);
        let restriction = if open {
            w.training.hurt_on(id, d).filter(|h| h.from <= d).map(|h| (h.until, h.kind)).or_else(|| {
                w.people[i].pro.as_ref().and_then(|c| w.training.pro_restriction(id, d, c.out_days, c.out_weeks))
            })
        } else {
            None
        };
        let hurt = if open {
            restriction.is_some()
        } else {
            w.training.hurt_on(id, d).is_some()
                || w.people[i].pro.as_ref().is_some_and(|c| super::prep::out_this_week(c.out_weeks))
        };
        // The week's prep (TR36): read before anything moves him.
        let pr = player_prep(w, &st, &pw, i, role);
        let absent = pr.status == super::prep::Status::Absent;
        // Held out of practice for grades (TD13): no field work, and none
        // of practice's knocks.
        let pulled = pr.status == super::prep::Status::Pulled;
        let p = &w.people[i];
        let absorb = absorb_factor(&p.player);
        // Extra work he says he'll do: whether he really does it.
        let does = does_extra(p, seed);
        let mine = if pulled { pulled_week(&pw.week, &plan) } else { own_week(&pw.week, &plan, hurt, does) };
        // The minutes his focus gets this week (individual practice, topic 5b).
        // His week's individual minutes, on the field and in the film room:
        // his points of emphasis work on them (flaws and tools as well).
        let own = if absent || own_time { Some(super::offseason::own_effort(p, w.year, d)) } else { None };
        let plain = own_week(&pw.week, &plan, hurt, false);
        let mins_at = |place| focus_minutes(&plain, &pw.neutral, &mine, role, camp, place, own);
        let mins = (mins_at(Place::Field), mins_at(Place::Film));
        // His flaws and tools move only on a week the staff has individual
        // time (the season, camp, bowl practice, spring and, in the film
        // room, the NCAA's two hours out of season): never on his own time
        // or at a voluntary week he skips (`staff_minutes`).
        craft_minutes.insert(
            i,
            if absent || own_time {
                (0.0, 0.0)
            } else if pulled {
                // Off the field for grades: the film room's time only.
                (0.0, staff_minutes(&pw.neutral, Place::Film, mins.1))
            } else {
                (staff_minutes(&pw.neutral, Place::Field, mins.0), staff_minutes(&pw.neutral, Place::Film, mins.1))
            },
        );
        let assignment = open.then(|| {
            let pair = focus.get(&i).copied().unwrap_or_else(|| {
                let staff = w.staff_points_of(id);
                match staff.first() {
                    Some(c) => (c.owner(), staff.get(1).map(|other| other.owner())),
                    None => (super::instruction::staff_drill(&p.player, d.0), None),
                }
            });
            // A medical or academic status can mask another absence on the
            // staff report. Check those conflicts before allocating any work.
            let away = own_time
                || absent
                || pr.status == super::prep::Status::Away
                || ((hurt || pulled)
                    && st.tier == Tier::High
                    && super::sports::ratio_now(p.sports, pw.block, d).is_some())
                || ((hurt || pulled)
                    && pw.books.iter().any(|b| b.voluntary)
                    && !super::word::field::comes(w, p, d, super::prep::key(w.options.seed as u64, d)));
            let held = pulled || (hurt && crate::world::folk::grades_rule::sits_practice(w, id));
            let instruction = super::instruction::Instruction::from_week(&mine, &pw.neutral, role, camp, mins)
                .restricted(hurt || held, away)
                .by_staff(!focus.contains_key(&i));
            if away {
                craft_minutes.insert(i, (0.0, 0.0));
            } else if hurt || held {
                craft_minutes.insert(i, (0.0, staff_minutes(&pw.neutral, Place::Film, mins.1)));
            }
            let makeup = if hurt && !away && !held && plan.recovery > 0 && p.player.train.pending() {
                let healthy = own_week(&pw.week, &plan, false, false);
                super::instruction::recovery_slot(&healthy, &mine, &pw.neutral, &pw.books, role, camp)
                    .filter(|slot| restriction.is_some_and(|h| slot.before_return(d, h.0)))
                    .and_then(|slot| slot.plan(&p.player, restriction.and_then(|h| h.1), plan.recovery, pair))
            } else {
                None
            };
            (pair, instruction, makeup)
        });
        // The sessions he wasn't at: they aren't in his work, his load or
        // his focus, and your staff has them on record. A man in rehab or
        // away from the voluntary weeks has his own week.
        let shape = super::attend::Shape::of(&mine, role, camp, absorb);
        let there = !own_time && !absent && pr.status != super::prep::Status::Out;
        let went = if there { pr.went } else { Default::default() };
        let usually = super::attend::chance(p, st.tier, pw.block, 0.0, w.year, d).usual;
        if went != Default::default() {
            short.push(super::attend::Short { id, went });
            skips.push((id, went.lifts_skipped(shape.lifts)));
        }
        let focus_of = focus.get(&i).map(|&(a, b)| {
            // Two skills in a standard career share the first one's minutes.
            // A body rating always has the strength staff's own: none for a
            // hurt man, whose rehab decides what he lifts.
            let skill = match assignment {
                Some((_, instruction, _)) => instruction.field_minutes(),
                None if family_of(a) == Family::Mental => mins.1,
                None => mins.0,
            };
            crate::development::Focus::each(a, b, |x| match Place::of(x) {
                place if !place.body() => skill,
                _ if hurt => 0.0,
                place if there => mins_at(place) * shape.keeps(family_of(x) as usize, went, usually),
                place => mins_at(place),
            })
        });
        // His own hours, with the extra sessions in his plan he really does.
        let own_hours = open.then(|| own_hours(w, &st, i, (&spots, &homes, &study), pw.block, d, does));
        let r = if absent {
            // Not at a voluntary week: his own work, as on his own time.
            [super::offseason::own_effort(p, w.year, d); FAMILIES]
        } else if own_time {
            // His time on his own (topic 9): what he really does.
            let effort = super::offseason::own_effort(p, w.year, d) * if plan.extra > 0 && does { 1.08 } else { 1.0 };
            away.push((i, effort));
            [effort; FAMILIES]
        } else {
            ratio(&week_work(&mine, role, camp, absorb), &week_work(&pw.neutral, role, camp, absorb))
        };
        let mut r = r;
        // College and high school summers are the staff's: the strength
        // staff see who comes and how hard he works (topic 9).
        if !own_time && pw.block == Block::Summer && st.tier != Tier::Pro {
            away.push((i, super::offseason::own_effort(p, w.year, d)));
        }
        // A high schooler's other sport takes its share of the week.
        if st.tier == Tier::High
            && let Some((_, sr)) = super::sports::ratio_now(p.sports, pw.block, d)
        {
            for f in 0..FAMILIES {
                r[f] *= sr[f];
            }
        }
        // The body plan's emphasis moves the weight room's work.
        if let Some((_, emph)) = plan.body {
            let (s, sp) = match emph {
                0 => (1.08, 0.95),
                1 => (0.95, 1.08),
                _ => (0.98, 1.02),
            };
            r[Family::Strength as usize] *= s;
            r[Family::Speed as usize] *= sp;
        }
        // Not at a voluntary week, he doesn't take the team week's load
        // (update 3, F10): his own work's, as on his own time.
        let own_load = {
            // The sessions he gave you his word on, on top.
            let mut with = Week::default();
            for (kind, n) in super::word::did(&w.training, id, d) {
                for day in with.days.iter_mut().take(n as usize) {
                    day.periods.push(Period::new(kind, 20, super::plan::Gear::None, super::plan::Contact::Air));
                }
            }
            week_load(&with, role, camp).0
        };
        let load = if absent { 150.0 } else { week_load(&mine, role, camp).0 * shape.load(went) }
            + own_load
            + assignment.and_then(|(_, _, makeup)| makeup).map_or(0.0, |m| m.load);
        if absent || pulled {
            absent_ids.push(id);
        }
        let p = &mut w.people[i];
        p.player.train.add_load(load);
        if let Some(f) = focus_of {
            p.player.train.add_focus_minutes(f.minutes);
        }
        let prev = super::prep::latest(&p.player.train);
        // Rehab is no poor effort: a week he was out hurt, this one or the
        // last, never counts toward "two weeks running".
        let hurt_run = pr.status == super::prep::Status::Out || super::prep::was_out(&p.player.train);
        super::prep::record(&mut p.player, pr.word, pr.mental);
        if pr.status == super::prep::Status::Out {
            super::prep::mark_out(&mut p.player.train);
        }
        if !hurt_run && (1..=2).contains(&pr.word) && (1..=2).contains(&prev) {
            let word = crate::text::lower(super::prep::WORDS[pr.word as usize]);
            notes.push((id, "position", format!("has been {word} two weeks running: {}", pr.why())));
        }
        let spike = p.player.train.spike();
        if spike > 1.45 && !hurt {
            notes.push((
                id,
                "trainers",
                format!("load is up sharply this week ({:.1} times his usual): watch his reps", spike),
            ));
        }
        if p.player.train.pending() {
            let mut staged = p.player.train;
            let b = cover(&mut staged, &base);
            let before = p.player.attributes;
            let mut s = share(&b, &r, 1.0);
            // The sessions he wasn't at (`attend`).
            if there {
                shape.charge(&mut s, went, usually);
            }
            // A run of poor prep slows the season's growth (TR40).
            super::prep::slow(&p.player.train, &mut s);
            // Summer classes take hours from his own work.
            if !open {
                study.charge(p, &w.programs, &mut s);
            }
            let old = p.player.learning;
            // The sessions he gave you his word on and did.
            let mut lifts = super::word::lifts(&w.training, &p.player, d, &b, focus_of);
            let gain = if let Some((pair, instruction, makeup)) = assignment {
                lifts.extend(makeup.and_then(|m| m.additional(&p.player, &b, &r, 1.0)));
                let days = super::instruction::Days {
                    passed: b,
                    worked: if hurt || pulled { super::instruction::classroom(&b, &r, 1.0) } else { s },
                    own: own_hours.map_or(1.0, |h| h.worth()),
                    around: super::lived::Around::of(spots.get(&i).copied(), firm),
                    across: match spots.get(&i) {
                        Some(s) if !hurt && !pulled => s.across.week(scout[role as usize]),
                        _ => 1.0,
                    },
                };
                let Ok((receipt, gain)) = super::instruction::land_week(
                    &mut p.player,
                    d.0,
                    staged,
                    &days,
                    s,
                    focus_of,
                    seed,
                    pair,
                    instruction,
                    makeup,
                    &lifts,
                ) else {
                    continue;
                };
                receipts.push(receipt);
                gain
            } else {
                p.player.train = staged;
                let due = p.player.train.due.map(|v| v as f64 / 2000.0);
                p.player.train.due = [0; FAMILIES];
                for f in 0..FAMILIES {
                    s[f] += due[f];
                }
                super::land_with(&mut p.player, &s, focus_of, seed, &lifts)
            };
            super::word::lessons(&w.training, &mut p.player, d, &b);
            // A drill you set for him that has just gone stale (D05).
            if let (Some(old), Some(new)) = (old, p.player.learning) {
                for a in focus.get(&i).into_iter().flat_map(|&(a, b)| std::iter::once(a).chain(b)) {
                    let pays = new.freshness(a, d.0 + 7);
                    if pays < GONE_STALE && old.freshness(a, d.0) >= GONE_STALE {
                        let less = (100.0 * (1.0 - pays)).round();
                        let text = format!(
                            "has had the same drill for months: {} pays him about {less}% less than a new one. Two months on something else would make it fresh again",
                            a.label()
                        );
                        notes.push((id, "position", text));
                    }
                }
            }
            if let Some(m) = moved.iter_mut().find(|m| m.0 == id) {
                m.1 += gain as f32;
            } else {
                moved.push((id, gain as f32));
            }
            // His position coach's read of the week (noisy): a note on the
            // family that moved most, now and then.
            let mut by_f = [0.0; FAMILIES];
            for a in Attr::ALL {
                by_f[family_of(a) as usize] +=
                    (p.player.attributes.get(a) - before.get(a)) * crate::positions::weight(p.player.position, a);
            }
            let (fbest, vbest) =
                by_f.iter().enumerate().fold((0, 0.0), |acc, (f, &v)| if v > acc.1 { (f, v) } else { acc });
            let noise = crate::world::season::key_normal(seed ^ 0x40, id as u64);
            if vbest + 0.04 * noise > 0.12 && crate::world::season::key_uniform(seed ^ 0x41, id as u64) < 0.35 {
                notes.push((id, "position", family_words(Family::ALL[fbest], true).to_string()));
            } else if gain < 0.01
                && role != Role::Starter
                && crate::world::season::key_uniform(seed ^ 0x42, id as u64) < 0.05
            {
                notes.push((id, "position", family_words(Family::ALL[fbest], false).to_string()));
            }
        }
        // A habit coached toward its target (topic 5): the built coaching
        // pull, spread over the practice weeks, as far as he obeys.
        if let Some((k, target)) = plan.habit
            && !own_time
            && !hurt
        {
            let tend = crate::tendencies::Tend::ALL[k as usize % crate::tendencies::Tend::ALL.len()];
            let teach = staff_teaching(w, &st, i);
            let p = &mut w.people[i];
            let per_week = habit_rate(teach, p.player.takes_teaching(), p.player.age) / 30.0;
            let disc = p.player.attributes.get(Attr::Discipline) / 5.0;
            let obey = crate::tendencies::obey_chance(disc, p.player.personality.coachability, 0.5, 10.0);
            let v = p.player.tend.get(tend);
            let gap = target as f64 - v;
            let step = gap.same_signum() * gap.abs().min(per_week * obey);
            p.player.tend.coach(tend, v + step);
            if (v + step - target as f64).abs() < 0.5 && gap.abs() >= 0.5 {
                notes.push((id, "position", format!("has the habit where we want it ({})", tend.label())));
            }
        }
        // The body plan: a real rate toward the weight target.
        if let Some((target, _)) = plan.body {
            let sworn = super::word::weight_pace(&w.training, w.people[i].player.id, d);
            let p = &mut w.people[i];
            let now = crate::body::body_now(&p.player).weight;
            let gap = target as f64 - now;
            let rate = if gap > 0.0 { 1.5 } else { 1.2 }
                * clamp(0.7 + 0.03 * p.player.personality.work_ethic, 0.7, 1.3)
                * fuel
                * kitchen
                * sworn;
            let step = gap.same_signum() * gap.abs().min(rate);
            if step.abs() > 0.05 {
                body_change(&mut p.player, step);
            }
        }
        // A position move learned over practice time.
        if let Some((to, prog)) = plan.moving
            && pw.books.iter().any(|b| b.field)
            && !hurt
        {
            let iq = w.people[i].player.attributes.get(Attr::FootballIq);
            let add = clamp(9.0 + 0.1 * (iq - 60.0), 5.0, 14.0) as u8;
            let next = prog.saturating_add(add).min(100);
            let mut plan2 = plan.clone();
            if next >= 100 {
                let pos = Position::ALL[to as usize % Position::ALL.len()];
                crate::athlete::set_position(&mut w.people[i].player, pos);
                plan2.moving = None;
                if !w.training.yours_moved.contains(&id) {
                    w.training.yours_moved.push(id);
                }
                respotted.push(id);
                notes.push((id, "position", format!("is ready to play {} now", pos.name())));
            } else {
                plan2.moving = Some((to, next));
            }
            w.training.set_plan(plan2);
        }
        let _ = role;
    }
    if !own_time {
        let all = super::attend::Shape::of(&pw.week, Role::Starter, camp, 1.0);
        let week = super::attend::TeamWent { monday: d, lifts: all.lifts, room: all.room, short };
        super::attend::keep(&mut w.training.went, week);
        for (id, n) in skips {
            w.training.skips.add(id, n);
        }
    }
    super::word::field::came(w, d, pw.books.iter().any(|b| b.voluntary), &absent_ids);
    // Practice injuries (college and high school; the NFL's come from its
    // practice day with your plan's risk).
    if st.tier != Tier::Pro && !own_time {
        injuries += practice_injuries(w, &st, d, &pw, full_week, neutral_full, &roles, &absent_ids);
    }
    // Practice battles on the engine (choice 3).
    let mut log = WeekLog {
        monday: d,
        block: Some(pw.block),
        week: pw.week.clone(),
        snaps: 0,
        injuries,
        fitted: pw.fitted.clone(),
        best: Vec::new(),
        worst: Vec::new(),
        battles: Vec::new(),
        days: Vec::new(),
        film: Vec::new(),
    };
    if !own_time {
        super::practice::seat_battles(w, &st, &pw, &roles, seed, &mut log);
    }
    if !own_time {
        team_effects(w, &st, &pw);
        // The strength staff's testing day (TR5), and a new staff's
        // baseline in its first week.
        // The records are the team's: a staff that takes over finds the
        // days the staff before it kept, and still runs its own baseline.
        if let Some((team, _)) = super::testing::seat_roster(w) {
            old_tests(w, team, &st.roster);
            // The level's testing day and the days you called that kept
            // their testing inside the rules.
            let mut days: Vec<usize> = super::plan::testing_day(&st.frame, d).into_iter().collect();
            for k in 0..7 {
                let on = d.add(k as i32);
                if w.training.calls.contains(&on)
                    && pw.week.days[k].periods.iter().any(|q| q.kind == super::plan::Kind::Testing)
                    && !days.contains(&k)
                {
                    days.push(k);
                }
            }
            days.sort_unstable();
            w.training.calls.retain(|&c| c >= d.add(7));
            let fresh = w.training.tested.is_none_or(|t| t.0 != team);
            let baseline = days.is_empty() && fresh;
            if baseline {
                days.push(0);
            }
            for (n, &k) in days.iter().enumerate() {
                // Each day on its own key: the noise of a test day.
                let key = seed ^ 0x7E57 ^ (n as u64) << 40;
                let day = d.add(k as i32);
                for &i in &st.roster {
                    let row = test_row(&w.people[i].player, key);
                    w.people[i].tests.record(super::testing::Entry::new(day, team, &row, baseline));
                }
            }
            if fresh && let Some(&k) = days.first() {
                w.training.tested = Some((team, d.add(k as i32)));
            }
        }
    }
    // Flaws and tools: the staff's eye, the week's work on his points
    // (individual practice topics 4-8).
    for (id, text) in crate::world::craft_work::week(w, &st.roster, &craft_minutes) {
        notes.push((id, "position", text));
    }
    // Installs: this week's team and situation periods put in the plan's
    // families and your designs (plays and tactics topic 4).
    install_week(w, &pw);
    notes.extend(holdover_notes(w, &st.roster));
    for id in respotted {
        crate::world::folk::talks::moved(w, id);
    }
    for (id, dept, text) in notes {
        let name = w.people.iter().find(|p| p.player.id == id).map_or(String::new(), |p| p.name.clone());
        w.training.note(d, id, dept, format!("[[p:{id}|{name}]] {text}."));
    }
    offseason_week(w, &st, d, &away, !own_time, seed);
    report_day(w, &st, d, seed);
    if st.tier == Tier::High && !own_time {
        log.injuries += heat_week(w, &st, d, &pw, seed, &absent_ids);
    }
    if pw.pushed {
        practice_case(w, &st, d, &pw, log.injuries > 0, seed);
    }
    if pw.block == Block::Camp {
        camp_news(w, &st, d, &log, &roles);
    }
    w.training.moved = moved;
    if let Some(career) = w.career.as_mut().filter(|c| c.open_development) {
        career.open_sessions = receipts;
    }
    w.training.log.push(log);
    if w.training.log.len() > 16 {
        w.training.log.remove(0);
    }
    let old = w.training.log.len().saturating_sub(FILM_WEEKS);
    for l in &mut w.training.log[..old] {
        l.film = Vec::new();
    }
    // End of a block: the department heads report.
    if st.frame.block(d.add(7)) != pw.block {
        block_report(w, &st, d, pw.block);
    }
    w.training.this_week = w.training.this_week.take().filter(|(m, _)| *m > d);
    let _ = SLOTS;
    st.roster
}

/// Game injuries that outlast the game (update 3, A1): a college or high
/// school player hurt in a game misses the games until he heals, as an NFL
/// player does, whether or not he finished the game on it (engine gaps
/// item 3). The medical staff's head
/// brings him back sooner (up to 12%, the NFL's figure; high schools have
/// none). Yours go on your trainers' list with a note, everyone else's on
/// the world's. `injuries` are the game's, by its team (0 home); `seat`
/// is the side that is your team.
pub(crate) fn game_injuries(
    w: &mut World,
    date: Date,
    injuries: &[(usize, crate::game::sim::Injury)],
    medical: [f64; 2],
    seat: Option<usize>,
) {
    // Everyone listed is back after the floor, so on or before it a sweep
    // would keep every entry: it is skipped, and the list is the same.
    if w.training.others_hurt.len() > 20_000 && w.training.others_floor.is_none_or(|f| date > f) {
        w.training.others_hurt.retain(|_, x| x.0 > date);
        w.training.others_floor = Some(date);
    }
    // One he finished the game on, playing on hurt or back in after the
    // sideline looked at him, heals its weeks too (engine gaps item 3).
    for (team, inj) in injuries {
        if *team > 1 {
            continue;
        }
        super::word::field::hurt_in_game(w, date, inj);
        let days = (inj.weeks * (1.0 - 0.12 * medical[*team]) * 7.0).ceil().max(1.0) as i32;
        let back = date.add(1 + days);
        w.training.log_hurt(inj.id, inj.kind, 1 + days as u32, date);
        // Four weeks or more: a hard moment of his bonds with his coaches.
        if days >= 28 {
            crate::world::folk::bonds::injured(w, inj.id);
            crate::world::folk::season_mood::hurt(w, inj.id, 1 + days);
        }
        if seat == Some(*team) {
            if w.training.hurt.iter().any(|h| h.id == inj.id && h.until >= back) {
                continue;
            }
            w.training.hurt.retain(|h| h.id != inj.id || h.until <= date);
            w.training.hurt.push(Hurt {
                id: inj.id,
                kind: Some(inj.kind),
                from: date,
                until: back,
                how: "game".into(),
            });
            let name = crate::world::folk::person(w, inj.id).map_or(String::new(), |i| w.people[i].name.clone());
            let long = crate::game::sim::out_for(days);
            let long = if days >= 14 { format!("about {long}") } else { long };
            // The part he was healing from or played on, gone again
            // (engine gaps item 17).
            let again = if inj.again.is_some() { " again" } else { "" };
            let same = if inj.again.is_some() { ", the same one" } else { "" };
            w.training.note(
                date,
                inj.id,
                "trainers",
                format!(
                    "[[p:{}|{name}]] was hurt{again} in the game ({}{same}): {}out {long}.",
                    inj.id,
                    inj.kind.name(),
                    if crate::game::sim::needs_surgery(inj.kind, inj.weeks) { "he needs surgery, " } else { "" }
                ),
            );
        } else {
            w.training.note_other_hurt(inj.id, back, inj.kind);
        }
    }
}

/// Your players' time on their own (topic 9): each week's real effort is
/// kept for report day, and a few signs reach your staff, each only as
/// true as whoever gives it.
fn offseason_week(w: &mut World, st: &SeatTeam, d: Date, away: &[(usize, f64)], staff: bool, seed: u64) {
    if away.is_empty() {
        return;
    }
    let mut shown = 0;
    for &(i, effort) in away {
        let p = &w.people[i];
        let id = p.player.id;
        let wt = crate::body::body_now(&p.player).weight.round().clamp(0.0, 999.0) as u16;
        match w.training.away.iter_mut().find(|a| a.id == id) {
            Some(a) => {
                a.effort += effort as f32;
                a.weeks = a.weeks.saturating_add(1);
            }
            None => w.training.away.push(Away { id, effort: effort as f32, weeks: 1, start_wt: wt }),
        }
        // About one sign a player every four weeks, at most six a week.
        let u = crate::world::season::key_uniform(seed ^ 0x51C, id as u64);
        if u > 0.25 || shown >= 6 {
            continue;
        }
        let noise = crate::world::season::key_uniform(seed ^ 0x51D, id as u64) * 2.0 - 1.0;
        let pick = crate::world::season::key_uniform(seed ^ 0x51E, id as u64);
        let lifts = if staff { w.training.lifts_missed(id, d) } else { None };
        // A summer the staff run says nothing before its first week is in.
        if staff && lifts.is_none() {
            continue;
        }
        if let Some(sg) = super::offseason::sign(st.tier, &p.player, &p.name.clone(), effort, noise, pick, lifts) {
            w.training.note(d, id, sg.dept, sg.text);
            shown += 1;
        }
    }
}

/// Report day (topic 9): the weigh-in against his target and the
/// conditioning test, the week camp opens. Failing the test puts him on
/// the non-football injury list until he passes.
fn report_day(w: &mut World, st: &SeatTeam, d: Date, seed: u64) {
    let report = st.frame.report.max(st.frame.camp);
    if !(report >= d && report < d.add(7)) || w.training.away.is_empty() {
        return;
    }
    let away = std::mem::take(&mut w.training.away);
    let (mut tested, mut failed, mut heavy) = (0, Vec::new(), Vec::new());
    // The strength department wrote the summer's program: a better one
    // than the level's typical sends fewer men to the list (support
    // departments).
    let staff =
        crate::world::departments::seat_team(w).map_or(1.0, |who| crate::world::departments::conditioning(w, who));
    for a in away {
        let Some(i) = st.roster.iter().copied().find(|&i| w.people[i].player.id == a.id) else { continue };
        let effort = a.effort as f64 / a.weeks.max(1) as f64;
        let p = &w.people[i];
        let stamina = p.player.attributes.get(Attr::Stamina);
        tested += 1;
        let chance = super::offseason::fail_chance(effort, stamina, st.tier) * staff;
        let name = p.name.clone();
        if crate::world::season::key_uniform(seed ^ 0x7E57, a.id as u64) < chance {
            let days = 3 + (crate::world::season::key_uniform(seed ^ 0x7E58, a.id as u64) * 8.0) as i32;
            w.training.hurt.push(Hurt {
                id: a.id,
                kind: None,
                from: report,
                until: report.add(days),
                how: "failed the conditioning test: on the non-football injury list until he passes".into(),
            });
            failed.push(format!("[[p:{}|{name}]]", a.id));
        }
        let now = crate::body::body_now(&w.people[i].player).weight;
        let target = w.training.plan_of(a.id).body.map(|b| b.0 as f64);
        let over = match target {
            Some(t) => now - t,
            None => now - a.start_wt as f64 - 6.0,
        };
        if over >= 7.0 {
            heavy.push(format!("[[p:{}|{name}]] ({:.0} lb over)", a.id, over));
        }
        let text = if effort > 1.1 {
            "reported in great shape: the summer's work shows"
        } else if effort < 0.85 {
            "reported out of shape: a lost summer"
        } else {
            "reported in good shape"
        };
        if !(0.85..=1.1).contains(&effort) {
            w.training.note(report, a.id, "strength", format!("[[p:{}|{name}]] {text}.", a.id));
        }
    }
    let mut line = format!("Report day: {} of {tested} passed the conditioning test.", tested - failed.len());
    if !failed.is_empty() {
        line += &format!(" Failed: {}.", failed.join(", "));
    }
    if !heavy.is_empty() {
        line += &format!(" Over their weight: {}.", heavy.join(", "));
    }
    w.training.note(report, 0, "strength", line);
}

/// High school heat (topic 10): in August a practice day with a heat index
/// of 104 F or more at 3pm. In a state with a heat rule the practice is cut
/// to an hour and moved indoors or to the evening (minutes lost); in one
/// without, it goes ahead and each player risks heat illness (proposed,
/// not confirmed: about 1 in 300 a hot practice, from the NCAA and NFHS
/// exertional heat illness counts, which peak in the first August weeks).
fn heat_week(w: &mut World, st: &SeatTeam, d: Date, pw: &PlannedWeek, seed: u64, absent: &[u32]) -> u32 {
    let Some(h) = w.seat_school() else { return 0 };
    let state = w.high_schools[h].state;
    let code = st.state;
    let mut n = 0;
    for (k, day) in pw.week.days.iter().enumerate() {
        let date = d.add(k as i32);
        let (_, m, _) = date.parts();
        if !(7..=9).contains(&m) || !day.periods.iter().any(|p| p.kind.practice()) {
            continue;
        }
        let hi = crate::calendar::weather::weather_at(w.options.seed as u64, state, code, date, 15).heat_index();
        if hi < 104.0 {
            continue;
        }
        if st.heat {
            w.training.note(date, 0, "trainers", format!("Heat index {hi:.0} F at 3 PM: practice cut to an hour and moved to the evening, by the state's heat rule."));
            continue;
        }
        let mut hurt_today = Vec::new();
        for &i in &st.roster {
            let p = &w.people[i];
            let id = p.player.id;
            // Not there (update 3, F11): a player absent from the week.
            if w.training.hurt_on(id, date).is_some() || absent.contains(&id) {
                continue;
            }
            let heavy = if p.player.body.weight >= 260.0 { 1.8 } else { 1.0 };
            let fit = (1.2 - 0.004 * p.player.attributes.get(Attr::Stamina)).max(0.6);
            let chance = 0.0033 * heavy * fit * (1.0 + (hi - 104.0) / 10.0);
            if crate::world::season::key_uniform(seed ^ 0x4EA7 ^ k as u64, id as u64) < chance {
                hurt_today.push((id, p.name.clone()));
            }
        }
        // It shows when that day's practice ends (the six-part day).
        let at = super::days::seat_practice_end(w, date);
        for (id, name) in hurt_today {
            let hurt = Hurt { id, kind: None, from: date, until: date.add(3), how: "heat illness at practice".into() };
            let note = format!(
                "[[p:{id}|{name}]] went down with heat illness at practice (heat index {hi:.0} F); out three days."
            );
            w.training.pending.push((at, hurt, note));
            n += 1;
        }
    }
    n
}

/// A week practised past the rules (topic 3): found out the real ways, and
/// punished as real leagues punish it.
///
/// Never with sandbox mode's practice rules on.
fn practice_case(w: &mut World, st: &SeatTeam, d: Date, pw: &PlannedWeek, hurt: bool, seed: u64) {
    if pw.lifted {
        return;
    }
    let mut what: Vec<String> = check_week(&pw.books, &pw.week).into_iter().map(|b| b.text).collect();
    if let Some((b, s, c)) = w.training.counts
        && b == pw.block
        && s == st.frame.season
    {
        what.extend(c.over(&block_limits(st.tier, pw.block, s)));
    }
    if what.is_empty() {
        return;
    }
    // A high school's is an act on the store, with the boys and parents who
    // know: they, or a rival, tell the association (infractions lane IF7).
    if st.tier == Tier::High {
        return hs_practice(w, d, what, hurt);
    }
    // A pro club's is one too, with the players who can call the union and
    // the practice film the league can ask for (lane IF8).
    if st.tier == Tier::Pro {
        return pro_practice(w, d, what, hurt);
    }
    let chance = super::offseason::found_out(st.tier, what.len(), hurt);
    let u = crate::world::season::key_uniform(seed ^ 0xCA5E, d.0 as u64);
    if u >= chance {
        w.training.note(
            d,
            0,
            "coordinator",
            "We went past the rules this week. Nobody has said anything yet.".to_string(),
        );
        return;
    }
    use crate::world::infractions::{self as inf, Channel, Penalty};
    let (how, channel) = match (u / chance * 3.0) as u32 {
        0 => ("a player's parent called the compliance office", Channel::Office),
        1 => ("a former graduate assistant told the NCAA", Channel::Knower),
        _ => ("an assistant who left told the NCAA", Channel::Knower),
    };
    let season = st.frame.season;
    let before = inf::your_practice_cases(w).count();
    let (pen, lost) = super::offseason::penalty(st.tier, pw.block, before);
    w.training.lost.push((pw.block, season, lost));
    let rule = crate::calendar::infractions::RuleId::CountableHours;
    let penalties = vec![Penalty::Practices { block: pw.block, season, lost }];
    inf::keep_practice(w, rule, d, what.clone(), channel, how.to_string(), pen.clone(), penalties);
    let team = w.seat_college().map(|c| w.program_name(c).to_string()).unwrap_or_default();
    w.training.note(d, 0, "coordinator", format!("Found out: {how}. {}.", crate::text::upper_first(&pen)));
    w.news.push(crate::world::news::NewsItem {
        date: Some(d),
        at: None,
        year: w.year,
        kind: crate::world::news::NewsKind::PracticeCase,
        channel: crate::world::news::Channel::News,
        program: w.seat_college(),
        text: format!(
            "{team} broke the practice rules ({}): {pen}.",
            what.first().cloned().unwrap_or_default().trim_end_matches('.')
        ),
        refs: Vec::new(),
    });
}

/// Your high school's week past the association's rules, kept as an act: the
/// boys who practised know, and the family of one who got hurt in it.
pub(crate) fn hs_practice(w: &mut World, d: Date, what: Vec<String>, hurt: bool) {
    use crate::world::infractions::{self as inf, Knower, Org, Part, Party};
    w.training.note(d, 0, "coordinator", "We went past the rules this week. Nobody has said anything yet.".to_string());
    let Some(h) = w.seat_school() else { return };
    let mut a = inf::Act::new(w, crate::calendar::infractions::RuleId::HsPracticeDates, Org::School(h), Party::You);
    a.date = Some(d);
    a.head = w.career.as_ref().map(|c| c.coach);
    a.what = what;
    let k = inf::act(w, a);
    if hurt {
        let ids: Vec<u32> = w.training.hurt.iter().filter(|x| x.from >= d && x.from < d.add(7)).map(|x| x.id).collect();
        for id in ids {
            let knew = &mut w.infractions.acts[k as usize].knew;
            if !knew.iter().any(|x| x.who == Party::Family(id)) {
                knew.push(Knower { who: Party::Family(id), part: Part::There });
            }
        }
    }
}

/// Your club's week past the CBA's limits, kept as an act: the players who
/// practised know, the ones who got hurt in it most.
pub(crate) fn pro_practice(w: &mut World, d: Date, what: Vec<String>, hurt: bool) {
    use crate::world::infractions::{self as inf, Knower, Org, Part, Party};
    w.training.note(d, 0, "coordinator", "We went past the rules this week. Nobody has said anything yet.".to_string());
    let Some(t) = w.seat.and_then(|s| s.nfl_team) else { return };
    let mut a = inf::Act::new(w, crate::calendar::infractions::RuleId::NflPracticeLimits, Org::Club(t), Party::You);
    a.date = Some(d);
    a.head = w.career.as_ref().map(|c| c.coach);
    a.gained = inf::Gain::Hours;
    a.what = what;
    let k = inf::act(w, a);
    if hurt {
        let ids: Vec<u32> = w.training.hurt.iter().filter(|x| x.from >= d && x.from < d.add(7)).map(|x| x.id).collect();
        for id in ids {
            let knew = &mut w.infractions.acts[k as usize].knew;
            if !knew.iter().any(|x| x.who == Party::Player(id)) {
                knew.push(Knower { who: Party::Player(id), part: Part::There });
            }
        }
    }
}

/// Camp as news (topic 8): at an NFL club or a big program the beat
/// writers report a backup who keeps winning and a starter losing reps.
fn camp_news(w: &mut World, st: &SeatTeam, d: Date, log: &WeekLog, roles: &HashMap<usize, Role>) {
    let big = match st.tier {
        Tier::Pro => true,
        Tier::College => st.level == crate::player::Level::FBS,
        Tier::High => false,
    };
    if !big {
        return;
    }
    let by_id: HashMap<u32, usize> = st.roster.iter().map(|&i| (w.people[i].player.id, i)).collect();
    let riser = log.best.iter().find(|(id, g)| {
        *g >= 70 && by_id.get(id).is_some_and(|i| roles.get(i).is_some_and(|r| matches!(r, Role::Backup | Role::Young)))
    });
    let slider = log
        .worst
        .iter()
        .find(|(id, g)| *g <= 50 && by_id.get(id).is_some_and(|i| roles.get(i) == Some(&Role::Starter)));
    let team = match st.tier {
        Tier::Pro => w.seat.and_then(|s| s.nfl_team).map(|t| w.nfl_team_name(t)),
        _ => w.seat_college().map(|c| w.program_name(c).to_string()),
    }
    .unwrap_or_default();
    let mut lines = Vec::new();
    if let Some(&(id, _)) = riser {
        let p = &w.people[by_id[&id]];
        lines.push((id, p.name.clone(), format!("Camp notes: {} {} has been the story of {team}'s week, winning his reps and getting more of them with the ones.", p.player.position.name(), p.name)));
    }
    if let Some(&(id, _)) = slider {
        let p = &w.people[by_id[&id]];
        lines.push((
            id,
            p.name.clone(),
            format!(
                "Camp notes: {team}'s starting {} {} had a rough week; the staff gave more of his reps to the backups.",
                p.player.position.name(),
                p.name
            ),
        ));
    }
    for (id, name, text) in lines {
        w.news.push(
            crate::world::news::NewsItem {
                date: Some(d),
                at: None,
                year: w.year,
                kind: crate::world::news::NewsKind::Camp,
                channel: crate::world::news::Channel::News,
                program: w.seat_college(),
                text,
                refs: Vec::new(),
            }
            .link(crate::calendar::Link::Person(id), &name),
        );
    }
}

/// The coaching of a habit (tendencies topic 3.4): about 3 a year for a
/// strong coach with a coachable player, 1.5 for an average pair.
pub fn habit_rate(teaching: f64, takes: f64, age: u32) -> f64 {
    let settle = clamp((26.5 - age as f64) / 4.5, 0.12, 1.0);
    clamp(0.375 * (teaching - 8.0) * (0.45 + 0.037 * takes), 0.0, 3.4) * settle.max(0.35)
}

/// His position coach's teaching.
pub fn staff_teaching(w: &World, st: &SeatTeam, i: usize) -> f64 {
    let p = &w.people[i];
    let g = crate::world::coach::Group::of(p.player.position);
    match st.tier {
        Tier::High => w.seat_school().and_then(|h| w.hs_staff_teaching(h, g)).unwrap_or(9.0),
        Tier::College => p
            .college
            .and_then(|c| w.programs[c].position_coaches[g as usize].or(w.programs[c].head_coach))
            .map_or(9.0, |c| w.coaches[c].teaching(g)),
        Tier::Pro => p
            .pro
            .as_ref()
            .and_then(|c| c.team)
            .and_then(|t| w.nfl[t].head_coach)
            .map_or(10.0, |c| w.coaches[c].teaching(g)),
    }
}

/// Weight changes the body as built: heavier is stronger and slower
/// (proposed, not confirmed: per pound, strength and anchor up a little,
/// speed, quickness and stamina down a little; ceilings move with them).
pub fn body_change(p: &mut crate::player::Player, lbs: f64) {
    let now = crate::body::body_now(p).weight.max(100.0);
    let k = p.body.weight / now;
    p.body.weight = clamp(p.body.weight + lbs * k, crate::athlete::WEIGHT_RANGE.0, crate::athlete::WEIGHT_RANGE.1);
    for (a, per) in [
        (Attr::Strength, 0.05),
        (Attr::LowerBody, 0.05),
        (Attr::Anchor, 0.04),
        (Attr::Speed, -0.03),
        (Attr::Acceleration, -0.02),
        (Attr::Agility, -0.03),
        (Attr::Stamina, -0.02),
    ] {
        let dv = per * lbs;
        let was = p.attributes.get(a);
        p.attributes.set(a, crate::athlete::top_up_attr(a, was, was + dv));
        crate::athlete::move_ceiling(&mut p.ceilings, a, dv);
    }
}

/// A time-loss injury's chance per practice for an average player
/// (proposed, not confirmed: set so a college season's practice share of
/// injuries lands on the NCAA Injury Surveillance Program's split, about
/// 55-62% of all injuries in practice by count with the most in preseason
/// camp, on the engine's game injury rate; camp about three times the
/// season's rate per practice, spring about twice; high school about 40%
/// of college).
pub fn practice_rate(tier: Tier, block: Block) -> f64 {
    let per = match block {
        Block::Camp => 0.0037,
        Block::Spring => 0.0023,
        Block::Season | Block::Postseason => 0.00115,
        _ => 0.0008,
    };
    per * if tier == Tier::High { 0.4 } else { 1.0 }
}

/// Soft-tissue risk from a load spike (acute against chronic above 1.3).
pub fn soft_tissue(spike: f64) -> f64 {
    if spike > 1.3 { 1.0 + 1.5 * (spike - 1.3) } else { 1.0 }
}

/// His chance of a practice injury over a week's `practices`: the block's
/// rate, the week's contact against the neutral week's, his proneness
/// (1-20), his exposure (a specialist's quarter) and his load spike.
pub fn injury_chance(
    tier: Tier,
    block: Block,
    practices: f64,
    contact: f64,
    proneness: f64,
    exposure: f64,
    spike: f64,
) -> f64 {
    let prone = 0.42 + proneness / 18.0;
    1.0 - (1.0 - practice_rate(tier, block) * contact * prone * exposure * soft_tissue(spike).sqrt())
        .same_powf(practices)
}

/// The factor on a practice injury's chance that keeps every kind but the
/// guarded ones where they were (minor bug 303): the strength staff's guard
/// takes `guard` off hamstrings and backs in the mix (`practice_kind`).
pub fn practice_guarded(contact: f64, soft: f64, guard: f64) -> f64 {
    if guard == 1.0 {
        return 1.0;
    }
    let weigh = |hamstring: f64, back: f64| {
        PRACTICE_MIX
            .iter()
            .map(|&(k, wgt)| {
                wgt * match k {
                    InjuryKind::Hamstring => hamstring,
                    InjuryKind::Back => back,
                    InjuryKind::Concussion | InjuryKind::Shoulder => contact,
                    _ => 1.0,
                }
            })
            .sum::<f64>()
    };
    weigh(soft * guard, guard) / weigh(soft, 1.0)
}

/// The practice injury mix (topic 7), before the week's pulls.
const PRACTICE_MIX: [(InjuryKind, f64); 12] = [
    (InjuryKind::Hamstring, 22.0),
    (InjuryKind::AnkleSprain, 15.0),
    (InjuryKind::Knee, 14.0),
    (InjuryKind::Bruise, 10.0),
    (InjuryKind::Shoulder, 7.0),
    (InjuryKind::Back, 6.0),
    (InjuryKind::Hand, 6.0),
    (InjuryKind::HighAnkleSprain, 4.0),
    (InjuryKind::Concussion, 4.0),
    (InjuryKind::Acl, 2.5),
    (InjuryKind::Ribs, 2.0),
    (InjuryKind::Fracture, 2.0),
];

/// The practice injury mix (topic 7): hamstrings up with a load spike and
/// tight hips (`soft`), concussions and shoulders up with contact.
pub fn practice_kind(rng: &mut Rng, contact: f64, soft: f64) -> InjuryKind {
    guarded_practice_kind(rng, contact, soft, 1.0)
}

/// The practice mix with the strength staff's guard on hamstrings and backs
/// (minor bug 303; 1 changes nothing).
pub fn guarded_practice_kind(rng: &mut Rng, contact: f64, soft: f64, guard: f64) -> InjuryKind {
    rng.weighted(&practice_mix(contact, soft, guard))
}

/// The practice mix as the week pulls it and the strength staff guards it
/// (`guarded_practice_kind`).
fn practice_mix(contact: f64, soft: f64, guard: f64) -> [(InjuryKind, f64); 12] {
    PRACTICE_MIX.map(|(k, wgt)| {
        let m = match k {
            InjuryKind::Hamstring => soft * guard,
            InjuryKind::Back => guard,
            InjuryKind::Concussion | InjuryKind::Shoulder => contact,
            _ => 1.0,
        };
        (k, wgt * m)
    })
}

/// A man's weak part in practice (re-injury, engine gaps item 17): the
/// factor on his practice chance from its weight in the week's mix
/// (`sim::weak_mix`); 1 for a sound man.
pub fn practice_weak(contact: f64, soft: f64, guard: f64, weak: Option<crate::game::sim::Weak>) -> f64 {
    if weak.is_none() {
        return 1.0;
    }
    crate::game::sim::weak_mix(&practice_mix(contact, soft, guard), weak).1
}

/// The practice kind for a man with a weak part: it is drawn its weight
/// times how much weaker it is. A sound man's draw is
/// `guarded_practice_kind`'s.
pub fn weak_practice_kind(
    rng: &mut Rng,
    contact: f64,
    soft: f64,
    guard: f64,
    weak: Option<crate::game::sim::Weak>,
) -> InjuryKind {
    if weak.is_none() {
        return guarded_practice_kind(rng, contact, soft, guard);
    }
    rng.weighted(&crate::game::sim::weak_mix(&practice_mix(contact, soft, guard), weak).0)
}

/// How long a practice injury keeps him out, before his own healing: the
/// weeks a game injury has at his level, surgery among them
/// (`sim::school_severe`).
pub fn injury_weeks(tier: Tier, kind: InjuryKind, rng: &mut Rng) -> f64 {
    use crate::player::Level as L;
    let level = match tier {
        Tier::High => L::HS,
        Tier::College => L::FBS,
        Tier::Pro => L::NFL,
    };
    crate::game::sim::injury_weeks_at(kind, level, rng)
}

/// The days of a week with field work, Monday first (bit k); a game day's
/// walkthrough is not a practice.
pub fn field_days(wk: &Week) -> u8 {
    wk.days
        .iter()
        .enumerate()
        .filter(|(_, x)| !x.game && x.periods.iter().any(|p| p.kind.on_field()))
        .fold(0, |b, (k, _)| b | 1 << k)
}

/// The day of the week a practice injury happens: one of the days with
/// field work (None in a week without any).
pub fn injury_day(rng: &mut Rng, days: u8) -> Option<i32> {
    let list: Vec<i32> = (0..7).filter(|k| days & 1 << k != 0).collect();
    if list.is_empty() {
        return None;
    }
    Some(list[rng.int(0, list.len() as i32 - 1) as usize])
}

/// The week's mobility work against the neutral week's (TR21): looser
/// hips mean fewer soft-tissue injuries.
pub fn limber_of(week: &Week, neutral: &Week) -> f64 {
    let mob = |wk: &Week| minutes(wk, |p| p.kind == Kind::Mobility);
    let (m, n) = (mob(week), mob(neutral));
    clamp(1.0 - 0.1 * (m - n) / (n + 15.0), 0.9, 1.1)
}

/// Practice injuries on your team (topic 7): every rep carries risk from
/// its contact, gear and tempo, his load against his usual, and his body.
/// The neutral week lands on the NCAA's practice rates (proposed, not
/// confirmed: camp about 9.7 time-loss injuries per 1000 practices, the
/// season about 3, spring about 6; high school about a third of college).
#[allow(clippy::too_many_arguments)]
fn practice_injuries(
    w: &mut World,
    st: &SeatTeam,
    d: Date,
    pw: &PlannedWeek,
    full: f64,
    neutral_full: f64,
    roles: &HashMap<usize, Role>,
    absent: &[u32],
) -> u32 {
    let practices = pw.week.days.iter().filter(|x| x.periods.iter().any(|p| p.kind.on_field())).count() as f64;
    if practices == 0.0 {
        return 0;
    }
    let contact = ((full + 10.0) / (neutral_full + 10.0)).same_powf(0.7);
    let limber = limber(pw);
    let med = 1.0;
    // The strength staff's guard on muscle strains and backs (minor bug
    // 303): a college program's or a club's head against the level's typical.
    let seat = w.seat.as_ref();
    // With the sports scientists' (support departments, question 5).
    let guard = match st.tier {
        Tier::College => seat.and_then(|s| s.college()).map_or(1.0, |c| {
            let lab = w.programs[c].campus.level(crate::world::capital::rooms::Room::SportsScience);
            crate::world::departments::game_guard(w, crate::world::people::Who::Prog(c), lab)
        }),
        Tier::Pro => seat.and_then(|s| s.nfl_team).map_or(1.0, |t| {
            crate::world::departments::game_guard(
                w,
                crate::world::people::Who::Club(t),
                crate::world::pro::games::nfl_lab(w, t),
            )
        }),
        _ => 1.0,
    };
    let seed = w.options.seed ^ d.0 as u32 ^ 0x1A7D;
    let mut n = 0;
    for &i in &st.roster {
        let p = &w.people[i];
        let id = p.player.id;
        // Not there (update 3, F11): a player absent from the week.
        if w.training.hurt_on(id, d).is_some() || absent.contains(&id) {
            continue;
        }
        let role = *roles.get(&i).unwrap_or(&Role::Young);
        let exposure = if role == Role::Specialist { 0.25 } else { 1.0 };
        let spike = p.player.train.spike();
        let soft = soft_tissue(spike) * limber;
        // The part he is healing from or came back from goes again more
        // easily (engine gaps item 17), a man pushed back from rehab early
        // most of all: he is back before it has healed.
        let weak = w.training.weak(id, d);
        let chance = injury_chance(st.tier, pw.block, practices, contact, p.player.injury_proneness, exposure, spike)
            * (0.77 + 0.23 * limber)
            * practice_guarded(contact, soft, guard)
            * practice_weak(contact, soft, guard, weak);
        let mut rng = Rng::new(seed ^ id.wrapping_mul(0x9E37_79B1));
        if !rng.chance(chance / med) {
            continue;
        }
        let kind = weak_practice_kind(&mut rng, contact, soft, guard, weak);
        let weeks = injury_weeks(st.tier, kind, &mut rng) * (1.3 - 0.03 * p.player.game.recovery);
        let (weeks, again) = crate::game::sim::again_weeks(weak, kind, weeks);
        let days = (weeks * 7.0).round().max(1.0) as i32;
        // A day the week practices (the six-part day: it shows when that
        // day's practice ends).
        let Some(day) = injury_day(&mut rng, field_days(&pw.week)) else { continue };
        let name = p.name.clone();
        // It shows when that day's practice ends (the six-part day).
        let at = super::days::seat_practice_end(w, d.add(day));
        let hurt = Hurt { id, kind: Some(kind), from: d.add(day), until: d.add(day + days), how: "practice".into() };
        let note = format!(
            "{name} hurt in practice: {}{}, {}out about {}.",
            kind.name(),
            if again.is_some() { " again" } else { "" },
            if crate::game::sim::needs_surgery(kind, weeks) { "needs surgery, " } else { "" },
            crate::game::sim::out_for(days)
        );
        w.training.pending.push((at, hurt, note));
        n += 1;
    }
    w.training.hurt.retain(|h| h.until > d.add(-60));
    n
}

/// This week's installs (plays and tactics topic 4): the team and
/// situation periods put the plan in.
fn install_week(w: &mut World, pw: &PlannedWeek) {
    let mins: f64 = pw
        .week
        .days
        .iter()
        .flat_map(|x| x.periods.iter())
        .filter(|p| matches!(p.kind, Kind::Team | Kind::Situations | Kind::SevenOnSeven | Kind::Walkthrough))
        .map(|p| p.min as f64)
        .sum();
    if mins <= 0.0 {
        return;
    }
    let mut fams: Vec<u8> = Vec::new();
    for (_, plays) in &w.training.plan.sheet {
        for sp in plays {
            let f = match sp.play {
                SheetKind::Run(r) => r.family() as u8,
                SheetKind::Pass(k) => {
                    crate::game::playbook::pass_family(crate::game::playbook::pass_concept(k as usize)) as u8
                }
                SheetKind::Design(_) => continue,
            };
            if !fams.contains(&f) {
                fams.push(f);
            }
        }
    }
    let designs: Vec<u16> =
        w.training.designs.iter().enumerate().filter(|(_, x)| x.installing).map(|(k, _)| k as u16).collect();
    let keys: Vec<InstallKey> =
        fams.into_iter().map(InstallKey::Family).chain(designs.into_iter().map(InstallKey::Design)).collect();
    if keys.is_empty() {
        return;
    }
    // A play takes about 60 team reps to master (proposed, not confirmed).
    let reps = (mins * 1.5 / keys.len() as f64).round() as u32;
    for k in keys {
        match w.training.installs.iter_mut().find(|i| i.key == k) {
            Some(i) => {
                i.reps += reps;
                i.level = (1.0 - (-(i.reps as f64) / 60.0).same_exp()) as f32;
            }
            None => w.training.installs.push(Install {
                key: k,
                reps,
                level: (1.0 - (-(reps as f64) / 60.0).same_exp()) as f32,
            }),
        }
    }
}

/// A block's end: the department heads' short reports (topic 13).
fn block_report(w: &mut World, st: &SeatTeam, d: Date, block: Block) {
    let mut lines = Vec::new();
    let logs: Vec<&WeekLog> = w.training.log.iter().filter(|l| l.block == Some(block)).collect();
    let practices: usize =
        logs.iter().map(|l| l.week.days.iter().filter(|x| x.periods.iter().any(|p| p.kind.on_field())).count()).sum();
    let hurt: u32 = logs.iter().map(|l| l.injuries).sum();
    lines.push((
        "Head coach".to_string(),
        format!(
            "{} {}, {practices} {}, {hurt} {}.",
            logs.len(),
            crate::world::folk::noun(logs.len(), "week"),
            crate::world::folk::noun(practices, "practice"),
            crate::world::folk::noun(hurt, "practice injury")
        ),
    ));
    let mut moved = w.training.moved.clone();
    moved.sort_by(|a, b| b.1.same_cmp(&a.1));
    let name = |id: u32| w.people.iter().find(|p| p.player.id == id).map_or(String::new(), |p| p.name.clone());
    let up: Vec<String> = moved.iter().take(3).filter(|m| m.1 > 0.3).map(|m| name(m.0)).collect();
    if !up.is_empty() {
        lines.push(("Position coaches".to_string(), format!("Coming on: {}.", up.join(", "))));
    }
    let behind: Vec<String> = moved
        .iter()
        .rev()
        .filter(|m| m.1 < 0.05 && w.people.iter().any(|p| p.player.id == m.0 && p.player.age <= 21))
        .take(3)
        .map(|m| name(m.0))
        .collect();
    if !behind.is_empty() {
        lines.push(("Position coaches".to_string(), format!("Not getting it yet: {}.", behind.join(", "))));
    }
    let flags = st.roster.iter().filter(|&&i| w.people[i].player.train.spike() > 1.4).count();
    lines.push((
        "Trainers".to_string(),
        format!(
            "{flags} {} with a load spike; {} on the injury report.",
            crate::world::folk::noun(flags, "player"),
            w.training.hurt.iter().filter(|h| h.until > d).count()
        ),
    ));
    let inst: Vec<String> = w
        .training
        .installs
        .iter()
        .filter(|i| matches!(i.key, InstallKey::Family(_)))
        .map(|i| match i.key {
            InstallKey::Family(f) => format!(
                "{} {:.0}%",
                crate::game::playbook::Family::ALL[f as usize % crate::game::playbook::FAMILY_COUNT].name(),
                i.level * 100.0
            ),
            _ => String::new(),
        })
        .collect();
    if !inst.is_empty() {
        lines.push(("Coordinators".to_string(), format!("Installed: {}.", inst.join(", "))));
    }
    w.training.reports.push(Report { date: d, block, lines });
    if w.training.reports.len() > 12 {
        w.training.reports.remove(0);
    }
    w.training.moved.clear();
    w.training.grades.clear();
}

/// Your players hurt in practice (or on the non-football list) sit today's
/// game: taken off a game team built for the day. The college team kept
/// for the season keeps them; its game day takes them off.
pub(crate) fn sit_hurt(w: &World, team: &mut crate::game::GameTeam) {
    let (t, d) = (&w.training, w.today);
    team.players.retain(|p| !t.hurt_out(p.id, d));
}

/// Your team's game team takes the week: the late week's load sets kickoff
/// energy, your packages and call sheet go with it, and the install
/// follows the week's prep. Safe to run again on the same team (the
/// college team kept for the season is refreshed after every change): it
/// sets from the staff's own install, never from the last result.
pub(crate) fn prepare(w: &World, team: &mut crate::game::GameTeam) {
    let t = &w.training;
    let base_install = *team.prep.install_base.get_or_insert(team.staff.install);
    team.staff.install = base_install;
    let prep = &mut team.prep;
    prep.packages = t.packages.iter().map(|(b, ids)| (*b as u8, ids.clone())).collect();
    // Each box splits by hash (update 2, G10): the key carries it.
    prep.sheet = t
        .plan
        .sheet
        .iter()
        .flat_map(|(sit, plays)| {
            let mut hs: Vec<u8> = plays.iter().map(|p| p.hash.min(2)).collect();
            hs.sort_unstable();
            hs.dedup();
            hs.into_iter().map(move |h| (*sit, h, plays.iter().filter(move |p| p.hash.min(2) == h)))
        })
        .map(|(sit, h, plays)| {
            (
                crate::game::sheet::key(sit, h),
                plays
                    .filter_map(|sp| {
                        let kind = match sp.play {
                            SheetKind::Run(r) => PlayKind::Run(r),
                            SheetKind::Pass(k) => PlayKind::Pass(k as usize),
                            SheetKind::Design(k) => {
                                let level = t.install_level(InstallKey::Design(k));
                                if level < 0.35 {
                                    return None;
                                }
                                PlayKind::Pass(*t.design_ids.get(k as usize)?)
                            }
                        };
                        Some(crate::game::roster::SheetCall(
                            sp.personnel,
                            sp.backfield,
                            sp.set,
                            kind,
                            sp.order,
                            sp.look,
                        ))
                    })
                    .collect(),
            )
        })
        .collect();
    prep.stick = if t.plan.sheet.is_empty() { 0.0 } else { t.plan.stick.clamp(0.0, 1.0) as f64 };
    // Freshness from the last practice week.
    if let Some(l) = t.log.last() {
        let gd = l.week.days.iter().position(|x| x.game).unwrap_or(6);
        let late = super::work::late_load(&l.week, gd, Role::Starter);
        let tier = match w.seat.map(|s| s.level) {
            Some(Cal::Nfl | Cal::Other) => Tier::Pro,
            Some(Cal::HighSchool) => Tier::High,
            _ => Tier::College,
        };
        let neutral_wk = week_from(
            Slot::Game,
            l.monday,
            &[l.monday.add(gd as i32)],
            &neutral(tier, Slot::Game),
            &neutral(tier, Slot::Bye),
        );
        let base = super::work::late_load(&neutral_wk, gd, Role::Starter);
        let fresh = super::work::freshness(late, base);
        prep.fresh = fresh;
        // The install: this week's prep against an average staff's week.
        let mine = super::work::prep_minutes(&l.week);
        let theirs = super::work::prep_minutes(&neutral_wk);
        if theirs > 0.0 {
            team.staff.install = clamp(base_install * (mine / theirs).sqrt().clamp(0.75, 1.15), 0.3, 1.0);
        }
        let (noise, rules) = week_habits(&l.week, &neutral_wk);
        prep.noise = noise;
        prep.rules = rules;
    }
    // Your guidelines and the deeper game plan (update 2, lane 5).
    crate::world::guide::seat_apply(w, team);
    crate::world::plans::prepare(w, team);
}

/// What a week's crowd-noise periods and rules clinic send into the game
/// against an average staff's week (TR28, TR29; proposed, not confirmed):
/// each loud day short of the usual lets a road crowd get to the offense
/// 7.5% more, each extra one 7.5% less (0.9 to 1.15); the officials' clinic
/// takes up to a tenth off the pre-snap fouls, and skipping it adds a
/// little.
pub fn week_habits(wk: &Week, neutral: &Week) -> (f64, f64) {
    let loud = |w: &Week| w.days.iter().filter(|d| d.periods.iter().any(|p| p.noise)).count() as f64;
    let clinic = |w: &Week| {
        w.days
            .iter()
            .flat_map(|d| &d.periods)
            .filter(|p| p.kind == Kind::RulesClinic)
            .map(|p| p.min as f64)
            .sum::<f64>()
    };
    let noise = clamp(1.0 + 0.075 * (loud(neutral) - loud(wk)), 0.9, 1.15);
    let (a, b) = (clinic(wk), clinic(neutral));
    let rules = clamp(1.0 - 0.1 * (a - b) / (b + 10.0), 0.9, 1.08);
    (noise, rules)
}

impl World {
    fn design_ids_stale(&self) -> bool {
        self.training.design_ids.len() != self.training.designs.len()
    }

    /// Your college team kept for the season takes your latest depth
    /// chart, packages and plan (after you change them).
    pub fn refresh_seat_team(&mut self) {
        let Some(c) = self.seat_college() else { return };
        // Another man's games are his staff's: the interim's, or your acting
        // head coach's.
        if self.seat_acting().is_some() {
            return;
        }
        if self.training.design_ids.len() != self.training.designs.len() {
            self.training.register_designs();
        }
        let order = self.seat_order();
        let mut team = match self.college.as_mut().and_then(|cs| cs.teams.get_mut(c)).and_then(|t| t.take()) {
            Some(t) => t,
            None => return,
        };
        team.order = order;
        prepare(self, &mut team);
        if let Some(slot) = self.college.as_mut().and_then(|cs| cs.teams.get_mut(c)) {
            *slot = Some(team);
        }
    }

    /// The default plan your position coach would set (his read of the
    /// player's weakest skill that matters at his position; in an open career
    /// this week's drill of those his job asks for, `instruction::drills`).
    pub fn staff_focus(&self, id: u32) -> Option<Attr> {
        let p = self.people.iter().find(|p| p.player.id == id)?;
        if self.open_development() {
            return Some(
                self.staff_points_of(id)
                    .first()
                    .map_or_else(|| super::instruction::staff_drill(&p.player, self.today.0), |c| c.owner()),
            );
        }
        let pos = p.player.position;
        let mut best: Option<(Attr, f64)> = None;
        for a in Attr::ALL {
            let wgt = crate::positions::weight(pos, a);
            if wgt < 0.04 {
                continue;
            }
            let score = -p.player.attributes.get(a) + 200.0 * wgt;
            if best.is_none_or(|b| score > b.1) {
                best = Some((a, score));
            }
        }
        best.map(|b| b.0)
    }

    /// The football year's frames (for the screens).
    pub fn training_frames(&self) -> Frames {
        let y = self.dates.clone();
        Frames::new(self, &y)
    }

    /// Your team as training sees it.
    pub fn training_team(&self) -> Option<SeatTeam> {
        seat_team(self, &self.training_frames())
    }
}

/// Slots each level keeps a template for.
pub fn slots_for(tier: Tier) -> Vec<Slot> {
    match tier {
        Tier::Pro => vec![Slot::Game, Slot::Bye, Slot::Camp, Slot::Phase1, Slot::Phase2, Slot::Otas],
        Tier::College => vec![Slot::Game, Slot::Bye, Slot::Camp, Slot::Spring, Slot::Winter, Slot::Summer, Slot::Bowl],
        Tier::High => vec![Slot::Game, Slot::Bye, Slot::Camp, Slot::Spring, Slot::Winter, Slot::Summer],
    }
}

/// The staff's default template for a slot (the AI's, by your style).
pub fn default_template(st: &SeatTeam, slot: Slot) -> Template {
    styled(st.tier, slot, &st.style)
}

/// The block counts against the block's limits, in words.
pub fn counts_text(st: &SeatTeam, block: Block, c: &Counts) -> Vec<String> {
    let lim = block_limits(st.tier, block, st.frame.season);
    let mut out = Vec::new();
    let mut add = |used: u16, max: u16, what: &str| {
        if max != u16::MAX {
            out.push(format!("{used} of {max} {what}"));
        }
    };
    add(c.practices, lim.practices, "practices");
    add(c.contact, lim.contact, "contact practices");
    add(c.padded, lim.padded, "padded practices");
    add(c.scrimmages, lim.scrimmages, "scrimmages");
    out
}
