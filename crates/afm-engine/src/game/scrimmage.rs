//! One snap from scrimmage: alignment, assignments, then the tracked play
//! (topics 1-3). The offense goes toward +x from `los`.

use super::geom::{DT, V2, back_line, end_line, goal, mid, sq_ge, sq_lt, v2, width};
use crate::same::Same;

/// Extra bust chance per road offensive player per snap at full crowd
/// noise (trial 4 topic 3).
const NOISE_BUSTS: f64 = 0.06;
/// Awareness a road offensive player loses to full crowd noise. With
/// `NOISE_BUSTS`, the silent count and `SILENT_RELEASE` it is fitted so a
/// 0.65 crowd is worth the real home margin: 2.3 NFL points over 6,000
/// games (se 0.21; real 2.1, nflverse 2021-2025; 2020 without fans +0.1)
/// and 2.8 FBS (se 0.25; real 2.4 in conference games, CFBD 2014-2025).
/// Real road offenses lose it through the air: completions 63.8% against
/// 65.2% at home, runs about even (minor bug 143: the engine had drifted
/// to 0.8 and 1.2 points); proposed, not confirmed.
const NOISE_LOAD: f64 = 11.0;
/// A man new to his job (L1, after Cain's "if i put a will in sam the
/// results reflect that?", 2026-11-07): his read comes this much later in
/// seconds, his chance of a busted assignment and of a missed run fit
/// this much higher, at full newness (a job he never practiced and knows
/// nothing of). Small and capped; proposed, not confirmed.
const JOB_READ: f64 = 0.06;
const JOB_BUST: f64 = 0.015;
const JOB_MISFIT: f64 = 0.03;
/// Seconds a road receiver leaves late at full crowd noise: on a silent
/// count he watches the ball, not the cadence. (0.3 until every receiver
/// had a release (minor bug 135), which left the NFL edge at 1.5 points.)
const SILENT_RELEASE: f64 = 0.38;
/// A fumbled snap (engine gaps item 5): its chance under center and in the
/// shotgun with a typical starting center and quarterback, the
/// quarterback's share of the blame, and each point of a rating under the
/// level's typical starter's (the quarterback's Ball Handling, the
/// center's Shotgun Snap). Real, nflverse 2021-25: 0.185 a team game, 0.467%
/// of snaps under center and 0.228% in the shotgun, the offense keeping
/// 75%; it was never fumbled. Of the center's own bad snaps half under
/// center and a quarter in the shotgun never get to the quarterback (the
/// center's fumble). Proposed, not confirmed.
const SNAP_UNDER_CENTER: (f64, f64) = (0.0049, 0.7);
const SNAP_SHOTGUN: (f64, f64) = (0.00247, 0.4);
const SNAP_SLOPE: f64 = 0.03;
const SNAP_WILD: (f64, f64) = (0.5, 0.25);
/// A handoff on the ground (engine gaps item 7): 0.06%, about one in 1,700,
/// with a typical starting back and quarterback, 3% more a point under
/// them (one in 500 before, read raw). Proposed, not confirmed.
const EXCHANGE: f64 = 0.0006;
const EXCHANGE_SLOPE: f64 = 0.03;
/// A strip sack (engine gaps item 6) with a typical sack's force (1,500
/// times `hit_scale`, read straight), a passer at his level's typical
/// starting back's Ball Security who saw it coming; × 2.3 for a hit he
/// never saw, × 1.6 in his throwing motion, 2.5% a point of Ball Security
/// under that back's. Real 12.4% of sacks (engine 4.7%). Proposed, not
/// confirmed. 0.078 since the rush's timing lane (2026-12-29), 0.0635 before:
/// with a rusher at his arm he no longer winds up, so fewer are hit in the
/// motion.
const STRIP_SACK: f64 = 0.078;
const STRIP_SACK_FORCE: f64 = 1500.0;
const STRIP_UNSEEN: f64 = 2.3;
const STRIP_MOTION: f64 = 1.6;
const STRIP_BS: f64 = 0.025;
use super::playbook::*;
use super::roster::GamePlayer;
use super::rules::Rules;
use super::sim::*;
use super::tables::Book;
use crate::attributes::Attr;
use crate::links::Link;
use crate::positions::Position;
use crate::rng::{Rng, clamp};
use crate::tendencies::Tend;

/// Defensive spots. "L" is the offense's left (higher y).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DSlot {
    LE,
    RE,
    DTL,
    DTR,
    NT,
    Sam,
    Mike,
    Will,
    CBL,
    CBR,
    NCB,
    DCB,
    FS,
    SS,
}

impl DSlot {
    pub fn label(self) -> &'static str {
        match self {
            DSlot::LE => "DE",
            DSlot::RE => "DE",
            DSlot::DTL | DSlot::DTR | DSlot::NT => "DT",
            DSlot::Sam | DSlot::Mike | DSlot::Will => "LB",
            DSlot::CBL | DSlot::CBR => "CB",
            DSlot::NCB | DSlot::DCB => "NB",
            DSlot::FS => "FS",
            DSlot::SS => "SS",
        }
    }
    pub fn is_line(self) -> bool {
        matches!(self, DSlot::LE | DSlot::RE | DSlot::DTL | DSlot::DTR | DSlot::NT)
    }
    /// Lines up out wide: too far off to hear the Mike.
    pub fn is_wide(self) -> bool {
        matches!(self, DSlot::CBL | DSlot::CBR)
    }
    /// The job his league's typical man is read at (`roster_fit::Slot`).
    fn job(self) -> super::roster_fit::Slot {
        use super::roster_fit::Slot;
        match self {
            DSlot::LE => Slot::Edge1,
            DSlot::RE => Slot::Edge2,
            DSlot::DTL => Slot::Dt1,
            DSlot::DTR | DSlot::NT => Slot::Dt2,
            DSlot::Sam => Slot::Sam,
            DSlot::Mike => Slot::Mike,
            DSlot::Will => Slot::Will,
            DSlot::CBL => Slot::Cb1,
            DSlot::CBR => Slot::Cb2,
            DSlot::NCB | DSlot::DCB => Slot::Nb,
            DSlot::FS => Slot::Fs,
            DSlot::SS => Slot::Ss,
        }
    }
    pub fn is_lb(self) -> bool {
        matches!(self, DSlot::Sam | DSlot::Mike | DSlot::Will)
    }
    pub fn is_db(self) -> bool {
        matches!(self, DSlot::CBL | DSlot::CBR | DSlot::NCB | DSlot::DCB | DSlot::FS | DSlot::SS)
    }
}

pub fn orole_label(r: ORole) -> &'static str {
    match r {
        ORole::QB => "QB",
        ORole::RB => "RB",
        ORole::FB => "FB",
        ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3 => "WR",
        ORole::TE | ORole::TE2 | ORole::TE3 => "TE",
        ORole::LT => "LT",
        ORole::LG => "LG",
        ORole::C => "C",
        ORole::RG => "RG",
        ORole::RT => "RT",
    }
}

/// What a snap is (practice drills, training topic 8): a team snap, or one
/// of the practice periods that is not eleven on eleven. A 7-on-7 has no
/// line: the quarterback, his backs and receivers against the linebackers
/// and the secondary, nobody rushing, and a ball still in his hand at
/// `SEVEN_HORN` is a coverage sack, as 7-on-7 keeps it. A one-on-one is
/// one man against one man at one of the period's two stations: a blocker
/// against a rusher, who wins by reaching the bag where the passer would
/// set (`BAG_REACH`) before the whistle (`RUSH_WHISTLE`); or a receiver
/// against the man covering him, the passer throwing him the ball on his
/// route by `ROUTE_THROW` whatever the coverage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Drill {
    #[default]
    Team,
    Seven,
    PassRush,
    Routes,
}

impl Drill {
    /// The number a play record keeps (`PlayRecord::drill`).
    pub fn code(self) -> u8 {
        self as u8
    }
    /// One man against one man: no down, no concept, no line of the
    /// offense against the defense.
    pub fn one_on_one(self) -> bool {
        matches!(self, Drill::PassRush | Drill::Routes)
    }
}

/// A 7-on-7's horn: a ball still in the passer's hand is a coverage sack
/// (the four seconds 7-on-7 plays to).
pub const SEVEN_HORN: f64 = 4.0;
/// A pass-rush one-on-one's whistle: the blocker has won the rep if the
/// rusher hasn't reached the bag by then (proposed, not confirmed).
pub const RUSH_WHISTLE: f64 = 3.0;
/// How close the rusher has to get to the bag to win the rep.
pub const BAG_REACH: f64 = 1.0;
/// A receiver's one-on-one: the passer has the ball on its way by then,
/// open or not (proposed, not confirmed).
pub const ROUTE_THROW: f64 = 3.0;

/// Everything a snap needs.
#[cfg_attr(any(test, feature = "engine-reads"), derive(Clone))]
pub struct Snap<'a> {
    pub teams: [&'a [GamePlayer]; 2],
    pub offense: &'a [(ORole, usize)],
    pub defense: &'a [(DSlot, usize)],
    /// Energy (0-1) and the small momentum edge in rating points (topic 4.1),
    /// per player index, per team.
    pub energy: [&'a [f64]; 2],
    pub edge: [&'a [f64]; 2],
    /// The day's talks on each player (dialogue D4-D6).
    pub pulse: [&'a [super::talk::Pulse]; 2],
    /// Who plays hurt, and with what (update 3, F7: `sim::hampered`).
    pub hurt: [&'a [Option<super::sim::InjuryKind>]; 2],
    /// How new each defender is to the job he plays this snap, 0-1 per
    /// player index (L1, `Side::new_to_job`): 0 a job he has been listed
    /// at, up to 1 one he has never even practiced.
    pub new_job: &'a [f32],
    /// How much each player's coach lets him freelance, 0-1 (topic 3.1).
    pub trust: [&'a [f64]; 2],
    pub call: OffCall,
    pub dcall: DefCall,
    pub los: f64,
    pub ball_y: f64,
    pub down: u8,
    pub togo: f64,
    pub rules: &'a Rules,
    pub cond: Conditions,
    pub crew: Crew,
    /// Coach strictness, 1-20, per team (topic 3.1).
    pub strictness: [f64; 2],
    pub injury_scale: f64,
    pub record: bool,
    /// Keep the line chart (lane 9): your games.
    pub chart: bool,
    /// Note the routes a man is on (`GameSetup::routes`).
    pub routes: bool,
    /// The offense needs the clock stopped (two-minute drill): runners get
    /// out of bounds and receivers work the sideline.
    pub hurry: bool,
    /// The defense plays a two-gap front (S9).
    pub two_gap: bool,
    pub tac: Tactics,
    /// The offense's own league's typical men this season, when the world
    /// gave it them: the passer is read about its typical starter
    /// (`Sim::typical_passer`).
    pub league: Option<&'a super::roster_fit::LeagueMen>,
    /// What the game does to habits this snap (offense, defense).
    pub mood: super::sim::Mood,
    /// A fake punt (update 2, G18): the punt team in its punt formation
    /// against the punt return team, the snap straight to the up-back
    /// (`ORole::QB`; the punter stands deep as `ORole::RB`). Some(true)
    /// when the return team showed the look: its front turns to set up
    /// the return.
    pub fake_punt: Option<bool>,
    /// A fake field goal (engine gaps item 21): the field goal unit in its
    /// kick formation against the block unit, the snap to the holder
    /// (`ORole::QB`; the kicker beside him as `ORole::RB`). The block unit
    /// comes for the kick and reads the fake late.
    pub fake_kick: bool,
    /// The fumble rules on this snap (engine gaps item 4): who may advance
    /// a loose ball, by the level's book, the down and the clock.
    pub fumble: super::sim::FumbleSnap,
    /// How the man with the ball plays the clock (engine gaps item 18).
    pub clock_run: super::sim::ClockRun,
    /// A team snap, or a practice drill that is not eleven on eleven.
    pub drill: Drill,
}

/// A Hail Mary (engine gaps item 15, proposed, not confirmed): the
/// receivers' spots spread by this share of how far apart they lined up;
/// the passer throws when his deepest man is this close to the goal line,
/// or at `HAIL_WAIT` seconds. In the crowd (`crowd_ball`): a man within
/// `CROWD_REACH` yards goes up for it, `CROWD_YARD` inches of high point
/// lost a yard away; a defender's pick, a receiver's catch (over one and
/// `CROWD_HELP` a defender at him, `CROWD_SHORT` of it on a ball that comes
/// down short of the goal line) and a tip to the next man.
const HAIL_SPREAD: f64 = 0.3;
const HAIL_THROW_AT: f64 = 6.0;
const HAIL_WAIT: f64 = 6.5;
const CROWD_REACH: f64 = 3.0;
const CROWD_YARD: f64 = 6.0;
const CROWD_PICK: f64 = 0.4;
const CROWD_CATCH: f64 = 0.9;
const CROWD_SHORT: f64 = 0.3;
const CROWD_HELP: f64 = 0.2;
const CROWD_TIP: f64 = 0.3;
/// The last play's laterals (engine gaps item 16, proposed, not
/// confirmed): a man pitches when a free tackler is within `LAT_THREAT`
/// yards, to a teammate 2 to `LAT_RANGE` yards away and behind him.
const LAT_THREAT: f64 = 4.0;
const LAT_RANGE: f64 = 12.0;
/// The men trailing the ball on the laterals: this far behind it and to
/// either side (proposed, not confirmed).
const LAT_TRAIL: f64 = 1.5;
const LAT_SIDE: f64 = 2.0;

/// What the plan and the game so far bring to one snap (plays and tactics
/// topics 2-7).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Tactics {
    /// What the defense believes this look means (topic 7.2): how much more
    /// often it is a run than the situation says (`guess::Guess::belief`),
    /// and how sure it is (always 1 since the guess weighs its own evidence;
    /// kept so older replays play the same).
    pub belief_run: f64,
    pub sure: f64,
    /// The defense staff's film study, 1-20: how well its players were
    /// taught the tells.
    pub study: f64,
    /// How much the quarterback knows the coverage before the snap (0-1),
    /// and whether a disguise fooled him (topic 3.5).
    pub pre_read: f64,
    pub fooled: bool,
    /// The receiver the defense brackets (an offense player index), topic
    /// 5.4: the man its plan fears, or the one the passer keeps looking at
    /// first (`repeat::fed`).
    pub bracket: Option<usize>,
    /// The receiver the defense expects the ball to go to (an offense player
    /// index) and how sure it is, 0-1 (`repeat::expected`).
    #[serde(default)]
    pub expects: Option<(usize, f64)>,
    /// The deep threat the defense fears (an offense player index) and how
    /// much, 0-1 (speed update S10a-S10b).
    #[serde(default)]
    pub burner: Option<usize>,
    #[serde(default)]
    pub fear: f64,
    /// The pass rusher the offense slides its protection to, chips and
    /// doubles (A8; a defense player index).
    #[serde(default)]
    pub help_on: Option<usize>,
    /// The offensive line's chemistry, 0-1 (topic 4.9).
    pub chem: f64,
    /// How new the called family still is to defenses (topic 9), 0-1.
    pub novelty: f64,
    pub family: Family,
    /// College and high school linemen may be three yards downfield on a
    /// pass (RPOs), NFL linemen one.
    pub downfield: f64,
    /// Each side's game plan load (calendar T6.2), offense then defense:
    /// the plan's size against the week to learn it.
    pub load: [f64; 2],
    /// How much the offense planned double moves and pump fakes against
    /// route jumpers (tendencies topic 4.4), 0-1.
    pub double_moves: f64,
    /// New call words this week (update 2, G5), offense then defense: the
    /// extra chance a snap that a player busts.
    #[serde(default)]
    pub learn: [f64; 2],
    /// What the plan does this snap to keep your promises on usage
    /// (`roster::Keep`): empty for every AI team.
    #[serde(default)]
    pub keep: KeepSnap,
    /// The offense's quarterback's legs against his league's typical
    /// starter, in points (`flow::qb_legs`): the zone read's read key plays
    /// him on it (`READ_CRASH`).
    #[serde(default)]
    pub qb_legs: f64,
    /// How sure the defense is of a pass from the situation alone (lane
    /// D3, `passing_down`), 0-1.
    #[serde(default)]
    pub pass_down: f64,
    /// How sure the linebackers and safeties are of a pass from the
    /// situation alone (`pass_sure`), 0-1.
    #[serde(default)]
    pub pass_sure: f64,
    /// The passes the defense was told to expect (`repeat::watch`).
    #[serde(default)]
    pub watch: [Option<super::repeat::Watch>; 2],
    /// Seconds sooner (below nothing, later) the defense reads this play
    /// from its staff's Preparation and Adjustments, and the offense's
    /// (`flow`, `reads_ahead`).
    #[serde(default)]
    pub ahead: f64,
    /// The staff teaches the low block (option offense OP1): only an option
    /// staff does (`option::cut`).
    #[serde(default)]
    pub cut: bool,
}

/// The men a plan keeps a usage promise to on one snap, by player index:
/// on defense the rusher freed up by a stunt, the man sent and the end who
/// rushes; on offense the man the shots go to, the man featured and the
/// lineman helped.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct KeepSnap {
    pub free_up: Option<usize>,
    pub send: Option<usize>,
    pub rush: Option<usize>,
    pub help: Option<usize>,
    /// The backs or tight ends your word lets out on a route (lane N2).
    pub release: [Option<usize>; 2],
}

impl Default for Tactics {
    fn default() -> Tactics {
        Tactics {
            belief_run: 0.0,
            sure: 0.0,
            study: 10.0,
            pre_read: 0.0,
            fooled: false,
            bracket: None,
            expects: None,
            burner: None,
            fear: 0.0,
            help_on: None,
            chem: 0.6,
            novelty: 0.0,
            family: Family::Quick,
            downfield: 1.0,
            load: [super::roster::INSTALL; 2],
            double_moves: 0.0,
            learn: [0.0; 2],
            keep: KeepSnap::default(),
            qb_legs: 0.0,
            pass_down: 0.0,
            pass_sure: 0.0,
            watch: [None; 2],
            ahead: 0.0,
            cut: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Result {
    Run,
    Complete,
    Incomplete,
    Interception,
    Sack,
    Scramble,
    Kneel,
    Spike,
}

/// What happened on the snap.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SnapResult {
    pub result: Result,
    /// Where the ball ended, x in the offense's frame.
    pub spot: f64,
    pub spot_y: f64,
    pub touchdown: bool,
    /// The defense scored (pick six, fumble return).
    pub defense_td: bool,
    pub safety: bool,
    /// The ball changed hands (interception or lost fumble).
    pub turnover: bool,
    pub out_of_bounds: bool,
    pub duration: f64,
    pub passer: Option<u32>,
    pub target: Option<u32>,
    pub carrier: Option<u32>,
    /// The player who intercepted or recovered.
    pub returner: Option<u32>,
    pub defender: Option<u32>,
    pub pbu: Option<u32>,
    /// Yards past the line to where the targeted man stood when the ball
    /// came down, caught or not (nflverse's air yards); the ball's own
    /// landing spot is `ball_air`.
    pub air_yards: f64,
    /// Yards past the line to where the ball came down (for a ball batted
    /// at the line, where it was going): whether a pass crossed the line.
    pub ball_air: f64,
    /// The route the target ran (empty when nobody was targeted).
    #[serde(deserialize_with = "crate::save::leaked")]
    pub route: crate::save::Text,
    pub yac: f64,
    /// Yards from the line to first contact as the charting keeps it, a
    /// missed dive at his legs included (`Notes::touched`).
    pub before_contact: f64,
    /// Yards from the line to the first hit that held: where the replay
    /// spots a fumble it rules down by contact.
    #[serde(default)]
    pub before_hit: f64,
    pub time_to_throw: f64,
    pub separation: f64,
    /// Across the field: where the ball was snapped and where the throw's
    /// target stood as it came down (0 to 53.3, the offense's left high),
    /// for the pass chart.
    #[serde(default)]
    pub throw_y: Option<(f32, f32)>,
    pub throw_away: bool,
    pub drop: bool,
    pub pressured: bool,
    /// He threw on the move (rolling out, off his spot): the throw his
    /// throw-on-the-move rating places (growth from results reads it).
    pub moving: bool,
    /// The passer left the pocket on the dropback (FTN's charting flag,
    /// lane EG7; lane D2): he got outside the tackle box with the ball, or
    /// scrambled.
    pub out_of_pocket: bool,
    /// Who he looked at first and why (`first_look`).
    pub first_look: Option<super::first_look::FirstLook>,
    pub hit: bool,
    pub blitz: bool,
    pub play_action: bool,
    pub box_count: u8,
    pub notes: Notes,
    pub frames: Option<Vec<Frame>>,
    /// Effort per agent: (side, player index, work).
    pub work: Vec<(usize, usize, f64)>,
    /// The offense has the ball back after the defense had it (a fumbled
    /// interception return it recovered): a new series, first and ten
    /// (engine gaps item 4).
    #[serde(default)]
    pub new_series: bool,
    /// Where a loose ball came out, x in the offense's frame: a lost
    /// fumble's yards run to it (engine gaps item 4).
    #[serde(default)]
    pub fumble_at: Option<f64>,
    /// The men who rushed the passer on a dropback, as the defense's player
    /// indices (scheme-fit lane SF8: the Data section counts blitzes from
    /// it). Empty on runs and kicks.
    #[serde(default)]
    pub rushed: Vec<usize>,
    /// The men with a man in man coverage at the snap, as the defense's
    /// player indices: the tape shows a man's man coverage from it. Empty
    /// in zone and on kicks.
    #[serde(default)]
    pub in_man: Vec<usize>,
    /// The rushers keeping contain on their side at the snap (an end, or a
    /// blitzer from outside him: `Job::Rush`'s `contain`), as the defense's
    /// player indices. The engine reads their bend in the get-off and at
    /// the passer (`Sim::engage`, `sack_check`'s `bend_reach`); the tape
    /// shows it from here. Never written.
    #[serde(skip)]
    pub contain: Vec<usize>,
}

/// A rusher with hold of the passer: who, when he has him down, and the hit
/// as he got to him, which is what jars the ball loose and hurts: its force
/// (`Sim::hit_force`), the rusher's own momentum, whether the passer saw him
/// coming and whether his arm was going.
#[derive(Clone, Copy)]
struct Grab {
    by: usize,
    down: f64,
    hit: f64,
    force: f64,
    saw: bool,
    motion: bool,
}

struct Pass {
    reads: Vec<usize>,
    read: usize,
    read_since: f64,
    drop_to: V2,
    set_at: f64,
    thrown: Option<f64>,
    target: Option<usize>,
    pressured_at: Option<f64>,
    hit: bool,
    scramble: bool,
    concept: &'static PassConcept,
    hot: bool,
    /// The men the protection leaves free at the snap that he knows are
    /// coming, his hot (lane EG7, `hot_men`), a bit an agent.
    hot_men: u32,
    look_off: f64,
    /// The receiver he has decided on and when the ball comes out: seeing
    /// it and letting it go takes a beat, shorter for a quick mind.
    commit: Option<(usize, f64, f64)>,
    /// Why he chose the man he throws to (debug counts, `QB_WHY`).
    why: usize,
    /// The lineman who got a hand up and batted the ball at the line, and
    /// where the throw was meant to go (its air yards count as thrown).
    batted: Option<(usize, V2)>,
    /// He was moving when he let it go (`throw`).
    moving: bool,
    /// The receiver he chose because of a size mismatch (D2): a jump ball
    /// or a back-shoulder throw put high, where only his man can reach.
    jump_r: Option<usize>,
    /// The thrown ball: whether it is a jump ball, and how high it arrives
    /// at the catch point, inches off the ground (D1).
    jump_ball: bool,
    ball_h: f64,
    /// Nothing open late and his man covered: he has given up on the play
    /// and throws it away as soon as he can get it off (minor bug 138).
    give_up: bool,
    /// Out of the pocket with his eyes still downfield (the scramble
    /// drill): the side he broke to and when (minor bug 138).
    extend: Option<(f64, f64)>,
    /// The rusher who has hold of him (`DRAG_DOWN`).
    grab: Option<Grab>,
    /// He has been outside the tackle box with the ball as a passer: the
    /// play's out-of-the-pocket flag (lane EG7; lane D2 counts it only
    /// once he is out, not from the break-out).
    out: bool,
    /// He has made his one call, at the end of his reads, between breaking
    /// out of the pocket and staying in it (lane EG7).
    bail: bool,
    /// In his throwing motion this tick (`quarterback`): a hit now can
    /// knock the ball out as he throws (engine gaps item 6).
    motion: bool,
    /// When his throwing motion began: a deep man who reads the passer
    /// breaks no sooner than a tenth of a second into it (scheme-fit item
    /// 13, `motion_break`).
    motion_at: Option<f64>,
    /// The ball came loose and the pass is over: whoever has it now runs
    /// with it (engine gaps item 4).
    broken: bool,
    /// The play fake (scheme-fit item 3), when there is a back to fake to.
    fake: Option<Fake>,
    /// His move in the pocket against the rush (`pocket_move`): the spot
    /// he is moving to and the kind of move (`POCKET`'s first three).
    dodge: Option<(V2, u8)>,
    /// His misread of each defender's time to him, in spreads (`read_time`).
    misread: [Option<f64>; super::sim::MAX_AGENTS],
    /// Where he sets up once a move in the pocket is done (else the top of
    /// his drop and its hitch).
    hang: Option<V2>,
    /// Broken out under the rush: he runs flat out to here, then works the
    /// drill with his eyes downfield (`ESCAPE_TIME`).
    escape_until: f64,
    /// His eyes went to the rush on the move (`EYES_KEEP`): no reads until
    /// he is set again or clear of it.
    eyes_down: bool,
    /// Debug: what he did on the play (bit 0 a move in the pocket, bit 1
    /// broke out under the rush, bit 2 spun out of a sack).
    moves: u8,
    /// Debug (`FTN_READ`): his decision was made under the gun (`urgent`),
    /// the rushers at the snap, and the thrown read's class as FTN charts
    /// it, for the outcome's count at the end of the snap.
    why_urgent: bool,
    rushers: u8,
    ftn: Option<u8>,
    /// Who he looked at first and why, for the play's log (`first_look`).
    first: Option<super::first_look::FirstLook>,
}

impl Pass {
    /// Where his eyes are: on the man he has decided to throw to until the
    /// ball is out, else on the read he is on (engine gaps item 15).
    fn eyes(&self) -> Option<usize> {
        self.commit.map(|c| c.0).or_else(|| self.reads.get(self.read).copied())
    }
}

/// A play fake (scheme-fit item 3): the back meets the quarterback at the
/// mesh on the run's path, carries out the fake, then takes his job in the
/// pass (his block or his release).
struct Fake {
    /// Where the quarterback meets him, and when he pulls the ball out.
    mesh: V2,
    at: f64,
    /// His job in the pass once he has carried out the fake.
    route: Route,
    /// His man in the protection when he is in it (`pa_protection`): the
    /// rusher he blocks if that man comes.
    man: Option<usize>,
}

/// Debug counts of how throws were chosen: on reads 1-4+, any open man
/// after the progression, the checkdown, a forced ball, a throwaway, a
/// scramble (read by `match_check` with `AFM_QBSTATS`).
pub static QB_WHY: [std::sync::atomic::AtomicU64; 9] = [const { std::sync::atomic::AtomicU64::new(0) }; 9];

pub static QB_WHY_COV: [std::sync::atomic::AtomicU64; COVERAGE_COUNT * 9] =
    [const { std::sync::atomic::AtomicU64::new(0) }; COVERAGE_COUNT * 9];

fn qb_why(k: usize, cov: Coverage) {
    QB_WHY[k].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    QB_WHY_COV[cov as usize * 9 + k].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Debug counts of the read thrown as FTN charts it (engine gaps item 15),
/// for `match_check` with `AFM_QBSTATS`: by why he chose him (`QB_WHY`'s
/// first seven) and the thrown man's
/// place in the progression (first, second, third, fourth or later, not a
/// read), then the same out of the pocket in the scramble drill (rows 7-13).
pub static READ_THROWN: [std::sync::atomic::AtomicU64; 14 * 5] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 14 * 5];

fn read_thrown(sim: &Sim, ps: &mut Pass, r: usize, depth: f64, s: &Snap) {
    use std::sync::atomic::Ordering::Relaxed;
    let at = ps.reads.iter().position(|&x| x == r).map_or(4, |k| k.min(3));
    let row = ps.why.min(6) + if ps.extend.is_some() { 7 } else { 0 };
    READ_THROWN[row * 5 + at].fetch_add(1, Relaxed);
    // FTN's class (the checkdown lane): the scramble drill out of the
    // pocket; the checkdown for a throw he made as his checkdown, to the
    // outlet the protection keeps (a man on his check-release) or short
    // after his reads ran out; his first read for read 1 and the hot throw
    // he makes under the gun; a later read for the rest.
    let outlet = matches!(sim.agents[r].job, Job::Route { name: "check-release", .. });
    let class = if ps.extend.is_some() {
        3
    } else if ps.why >= 5 || outlet {
        2
    } else if ps.why == 0 || ps.why == 4 && ps.why_urgent {
        0
    } else if ps.why == 4 && depth <= CK_REACH {
        2
    } else {
        1
    };
    let group = match sim.agents[r].label {
        "WR" => 0,
        "TE" => 1,
        "RB" | "FB" => 2,
        _ => 3,
    };
    FTN_READ[class * 4 + group].fetch_add(1, Relaxed);
    FTN_SUMS[class * 6].fetch_add(1, Relaxed);
    FTN_SUMS[class * 6 + 1].fetch_add((sim.t * 1000.0) as i64, Relaxed);
    FTN_SUMS[class * 6 + 2].fetch_add((depth * 1000.0) as i64, Relaxed);
    ps.ftn = Some(class as u8);
    let ck = (class == 2) as usize;
    let down = (s.down.clamp(1, 4) - 1) as usize;
    FTN_SPLIT[down * 2 + ck].fetch_add(1, Relaxed);
    if s.down == 3 {
        let togo = [3.0, 6.0, 10.0].iter().filter(|&&x| s.togo > x).count();
        FTN_SPLIT[8 + togo * 2 + ck].fetch_add(1, Relaxed);
    }
    let zone = !s.dcall.coverage.is_man() as usize;
    FTN_SPLIT[16 + zone * 2 + ck].fetch_add(1, Relaxed);
    let rushers = (ps.rushers.clamp(3, 7) - 3) as usize;
    FTN_SPLIT[20 + rushers * 2 + ck].fetch_add(1, Relaxed);
    if ps.extend.is_none() {
        let bin = [2.0, 2.5, 3.0, 3.5, 4.0].iter().filter(|&&x| sim.t >= x).count();
        FTN_SPLIT[30 + bin * 4 + class].fetch_add(1, Relaxed);
    }
}

/// Throws (screens out) as FTN charts `read_thrown` (the checkdown lane,
/// 2026-12-10; `read_thrown` above): by class (his first read, a later read,
/// the checkdown, the scramble drill), four a class by the target's group
/// (WR, TE, back, other). For `match_check`, against
/// `data/real-world/checkdowns.json`.
pub static FTN_READ: [std::sync::atomic::AtomicU64; 16] = [const { std::sync::atomic::AtomicU64::new(0) }; 16];
/// By class, six sums: throws, time to throw (ms), depth of the aim (mm),
/// catches, yards gained on them (mm) and picks.
pub static FTN_SUMS: [std::sync::atomic::AtomicI64; 24] = [const { std::sync::atomic::AtomicI64::new(0) }; 24];
/// Throws and checkdowns in pairs: by down (0..8), on third down by yards
/// to go, 1-3, 4-6, 7-10 and 11+ (8..16), against man and zone (16..20) and
/// by rushers, 3 to 7+ (20..30); then from the pocket by time to throw
/// (under 2.0, 2.0-2.5, 2.5-3.0, 3.0-3.5, 3.5-4.0, 4.0+ s), four classes a
/// band (30..54).
pub static FTN_SPLIT: [std::sync::atomic::AtomicU64; 54] = [const { std::sync::atomic::AtomicU64::new(0) }; 54];

/// Debug sums of the throw miss (sd, thousandths of a yard) and count, by
/// throw length (under 10, 10-20, over 20 yards): for `match_check`.
pub static THROW_SD: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];

/// Debug count of passes batted at the line (read by `match_check` with
/// `AFM_QBSTATS`).
pub static BATTED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Every player's spot and velocity at each tick of the snap so far: one
/// row a tick, (spot, velocity) per player in agent order. The same numbers
/// the lists a player held (each got one entry every tick and nobody joins
/// or leaves a snap, so all were `ticks` long), written as one run a tick
/// instead of 44 pushes (world speed lane).
#[derive(Default)]
struct Trails {
    /// Players a row.
    n: usize,
    /// Rows so far.
    ticks: usize,
    rows: Vec<(V2, V2)>,
}

impl Trails {
    /// Empty, for a snap of `n` players (the room is kept).
    fn reset(&mut self, n: usize) {
        self.n = n;
        self.ticks = 0;
        self.rows.clear();
        self.rows.reserve(n * 144);
    }

    /// This tick's row: every player's spot and velocity now.
    #[inline]
    fn record(&mut self, agents: &[Agent]) {
        debug_assert_eq!(agents.len(), self.n);
        self.rows.extend(agents.iter().map(|a| (a.pos, a.vel)));
        self.ticks += 1;
    }

    /// Player `i`'s spot and velocity at tick `k` (0 the first).
    #[inline]
    fn at(&self, k: usize, i: usize) -> (V2, V2) {
        self.rows[k * self.n + i]
    }
}

thread_local! {
    /// The trails of `run_snap`, kept on this thread between snaps and
    /// emptied at each one's start: only their room is reused, so a snap
    /// allocates none of them.
    static TRAILS: std::cell::Cell<Trails> =
        const { std::cell::Cell::new(Trails { n: 0, ticks: 0, rows: Vec::new() }) };
}

/// The wind's miss on a throw, a mph squared at low speeds, and the wind
/// in mph where it starts to level off (item 30; `throw`).
const WIND_MISS: f64 = 0.00129;
const WIND_GALE: f64 = 20.0;
/// A wet ball's miss on a throw, a yard of its flight (item 30).
const WET_THROW: f64 = 0.007;

/// Run a snap.
pub fn run_snap(s: &Snap, rng: &mut Rng) -> SnapResult {
    let los = s.los;
    let by = s.ball_y;
    let f = s.call.formation;
    let mut agents = Vec::with_capacity(22);
    let mut role_of: Vec<Option<ORole>> = Vec::new();
    let mut slot_of: Vec<Option<DSlot>> = Vec::new();
    for &(r, p) in s.offense {
        let gp = super::sim::hampered(&s.teams[0][p], s.hurt[0][p]);
        let pos = if s.fake_punt.is_some() {
            punt_spot(&f, r, los, by, s.rules.level, matches!(s.call.kind, PlayKind::Pass(_)))
        } else if s.fake_kick {
            kick_spot(&f, r, los, by)
        } else {
            let at = align(&f, r, los, by);
            if r == ORole::RB && sets_strong(s, rng) { v2(at.x, 2.0 * by - at.y) } else { at }
        };
        let mut a = Agent::new(0, p, &gp, orole_label(r), pos, s.energy[0][p], s.edge[0][p]);
        if let Some(t) = s.pulse[0].get(p) {
            a.fire_up(t);
        }
        agents.push(a);
        role_of.push(Some(r));
        slot_of.push(None);
    }
    let off_n = agents.len();
    // The motion man is moving at the snap (topic 3): a jet man running
    // across the formation, an orbit man looping back the other way.
    let motion_man = f.motion_man().and_then(|r| role_of.iter().position(|x| *x == Some(r)));
    if let Some(m) = motion_man {
        let sgn = if f.strength > 0.0 { 1.0 } else { -1.0 };
        let vm = agents[m].vmax;
        agents[m].vel = match f.motion {
            Motion::Jet => v2(0.0, -sgn * jet_pace(vm, 0.0)),
            Motion::Orbit => v2(0.0, sgn * 0.6 * vm),
            Motion::Across => v2(0.0, -sgn * 0.35 * vm),
            // The option's slotback runs at the play from his side.
            Motion::Tail => v2(0.0, -f.tail_side() * TAIL_PACE * vm),
            _ => agents[m].vel,
        };
    }
    // A road offense works through the noise: hand signals, a silent count
    // and calls it can't hear take some of every player's attention
    // (trial 4 topic 3).
    // A focused player loses less of it (concentration, against the level).
    let load = NOISE_LOAD * s.cond.crowd;
    for a in agents.iter_mut() {
        let conc = (s.teams[0][a.p].trait20(Attr::Concentration, s.rules.level) + a.focus20).clamp(1.0, 20.0);
        let focus = clamp(1.6 - 0.06 * conc, 0.4, 1.6);
        a.r[Attr::FootballIq.index()] = (a.r[Attr::FootballIq.index()] - load * focus).max(1.0);
    }
    // The travelling corner (C1) is decided before the defense lines up,
    // so he lines up on the man he takes.
    let travel = s.fake_punt.is_none() && travels(s, &agents, rng);
    let mut def_spots = if s.fake_punt.is_some() {
        return_spots(s, &agents, &role_of)
    } else {
        align_defense(s, &agents, &role_of, travel)
    };
    if s.drill.one_on_one() {
        drill_spots(s, &mut agents, &role_of, &mut def_spots, rng);
    }
    for (k, &(d, p)) in s.defense.iter().enumerate() {
        let gp = super::sim::hampered(&s.teams[1][p], s.hurt[1][p]);
        let spot = def_spots[k];
        let mut a = Agent::new(1, p, &gp, d.label(), spot, s.energy[1][p], s.edge[1][p]);
        if let Some(t) = s.pulse[1].get(p) {
            a.fire_up(t);
        }
        agents.push(a);
        role_of.push(None);
        slot_of.push(Some(d));
    }
    let mut sim = Sim {
        teams: s.teams,
        passer_league: s.league,
        agents,
        // Room for a snap's blocks in one allocation: capacity changes no
        // value or index (world speed lane).
        eng: Vec::with_capacity(16),
        ball: Ball::Held(0),
        t: 0.0,
        los,
        rng,
        notes: Notes { chart: s.chart.then(Default::default), ..Notes::default() },
        record: if s.record { Some(Vec::new()) } else { None },
        cond: s.cond,
        crew: s.crew,
        goal: 1.0,
        carrier_side: 0,
        dead: false,
        out_of_bounds: false,
        pocket: None,
        progress: los,
        contact_force: 0.0,
        injury_scale: s.injury_scale,
        down_on_fall: s.rules.down_on_fall,
        fight: Vec::new(),
        fight_since: 0.0,
        screen: None,
        convoy: None,
        screen_from: 0.0,
        hold_edge: None,
        hold_slip: [0.0; super::sim::MAX_AGENTS],
        open_reach: SCRIMMAGE_REACH,
        press: 0.0,
        designed_run: false,
        lane: None,
        lane_at: f64::INFINITY,
        toss: None,
        clock_run: s.clock_run,
        bites: Vec::new(),
        sooner: [0.0; super::sim::MAX_AGENTS],
        caller: None,
        said: 0.0,
        doubled: None,
        triggers: Vec::new(),
        two_gap: s.two_gap,
        pass_down: s.tac.pass_down,
        pass_sure: s.tac.pass_sure,
        help_on: None,
        chip: None,
        gap_run: None,
        fake: None,
        read_key: None,
        opt: None,
        cuts: None,
        read_sit: false,
        rpo_key: None,
        tagged: None,
        rpo_fit: false,
        read_at: 0.0,
        drill_seen: 0,
        stunt: None,
        level: s.rules.level,
        mood: super::sim::Mood { line: Some(s.los + s.togo), snap_y: s.ball_y, ..s.mood },
        targeting: s.rules.targeting,
        concussion: s.rules.concussion,
        fouls: s.rules.foul_book(),
        loose: None,
        fumble_rule: s.fumble,
        grab: 1.0,
        ibb: 1.0,
        resume: None,
        caught: -9.0,
        tend_memo: super::sim::tend_memo(),
        reach_memo: super::sim::reach_memo(),
        ways: Default::default(),
        ways_of: None,
    };
    // The CFL's fifth receiver reads as the tight end in a set without one.
    let find = |r: ORole| {
        role_of
            .iter()
            .position(|x| *x == Some(r))
            .or_else(|| if r == ORole::TE { role_of.iter().position(|x| *x == Some(ORole::Slot3)) } else { None })
    };
    let qb = find(ORole::QB).unwrap_or(0);
    let center = find(ORole::C).unwrap_or(0);
    sim.ball = Ball::Held(qb);

    let mut res = SnapResult {
        result: Result::Run,
        spot: los,
        spot_y: by,
        touchdown: false,
        defense_td: false,
        safety: false,
        turnover: false,
        out_of_bounds: false,
        duration: 0.0,
        passer: None,
        target: None,
        carrier: None,
        returner: None,
        defender: None,
        pbu: None,
        air_yards: 0.0,
        ball_air: 0.0,
        route: "",
        yac: 0.0,
        before_contact: 0.0,
        before_hit: 0.0,
        time_to_throw: 0.0,
        separation: 0.0,
        throw_y: None,
        throw_away: false,
        drop: false,
        pressured: false,
        moving: false,
        out_of_pocket: false,
        first_look: None,
        hit: false,
        blitz: s.dcall.pressure.extra() > 0,
        play_action: false,
        box_count: 0,
        notes: Notes::default(),
        frames: None,
        work: Vec::new(),
        new_series: false,
        fumble_at: None,
        rushed: Vec::new(),
        in_man: Vec::new(),
        contain: Vec::new(),
    };
    res.box_count = box_count(&sim, los, by);

    // Kneel and spike end at once.
    match s.call.kind {
        PlayKind::Kneel => {
            res.result = Result::Kneel;
            res.spot = los - 1.0;
            res.duration = 1.0;
            res.carrier = Some(sim.agents[qb].id);
            return res;
        }
        PlayKind::Spike => {
            res.result = Result::Spike;
            res.duration = 1.0;
            res.passer = Some(sim.agents[qb].id);
            return res;
        }
        _ => {}
    }

    // Reading the play (topic 2.1): each defender knows run or pass at his
    // own moment; smart ones sooner. Fakes hold the rest a little longer.
    // A play fake needs a back in the backfield to fake to (scheme-fit
    // item 3): the back (or the fullback, with no back there) meets the
    // quarterback at the mesh. From an empty set it is a straight drop.
    let pa_call = s.call.play_action();
    let fake_back = if pa_call && !s.drill.one_on_one() {
        [ORole::RB, ORole::FB].into_iter().filter_map(find).find(|&k| {
            let p = sim.agents[k].pos;
            p.x < los - 2.0 && (p.y - by).abs() < 4.5
        })
    } else {
        None
    };
    let fake = match s.call.kind {
        PlayKind::Pass(_) => fake_back.is_some(),
        PlayKind::Run(RunConcept::Draw) => true,
        _ => false,
    };
    res.play_action = fake_back.is_some();
    // What he expects from this look (topics 7.2, 2.1): a tell he was
    // taught from film and has seen this game lets him read the play a beat
    // sooner, and the wrong lean (play action from a run look) holds him
    // longer. Still thinking about his own job, he is a step slow (topic
    // 4.2); jet and orbit motion freeze linebackers; a new idea is read late
    // (topic 9). Sizes proposed, not confirmed.
    let tac = s.tac;
    let run_play = matches!(s.call.kind, PlayKind::Run(_) | PlayKind::Rpo(..));
    let lean = clamp(tac.belief_run * 2.5, -1.0, 1.0) * tac.sure;
    let taught = 0.5 + 0.5 * clamp(tac.study / 20.0, 0.0, 1.0);
    let jet = matches!(f.motion, Motion::Jet | Motion::Orbit);
    let cov_fam = s.dcall.coverage.family();
    // A quarterback who sells the fake holds them longer (ball handling); a
    // disciplined defender keeps his eyes where they belong. His hands are
    // read against his level's typical starter, about a tenth longer for 10
    // points, and never capped (scheme-fit item 3: it sat at 60 between
    // fixed bounds, so nearly every college and pro starter sold it alike;
    // proposed, not confirmed).
    let typ_hands = sim.typical_passer(Attr::BallHandling);
    let sell = (SELL_PER_POINT * (sim.agents[qb].a(Attr::BallHandling) - typ_hands)).same_exp();
    // Recognition is read against the level, as the offense's timing is
    // (trial 9 finding 2): on the raw scale an average NFL defender read a
    // run 0.14 s sooner than an average FBS one while the blocking and the
    // back's path kept the same clock, so NFL runs were stuffed 33-36% of
    // the time (real 18%). Anchored at FBS, which the world's rosters
    // calibrate (proposed, not confirmed).
    let level_read = super::rules::trait_norm(sim.level, Attr::PlayRecognition)
        - super::rules::trait_norm(crate::Level::FBS, Attr::PlayRecognition);
    let fooling = misdirection(s);
    // The Mike's word (`CALL_*`): who makes the defense's calls, and how
    // much better or worse than his league's typical Mike.
    let (lv, men) = (sim.level, sim.passer_league);
    let own = move |d: DSlot, a: Attr| super::roster_fit::reference_in(lv, men, d.job(), a.index() as u8);
    let caller = makes_the_call((off_n..sim.agents.len()).filter_map(|k| {
        let d = slot_of[k]?;
        Some((k, d, sim.agents[k].a(Attr::Communication) - own(d, Attr::Communication)))
    }));
    let said = caller.map_or(0.0, |k| {
        let over = |a: Attr| (sim.agents[k].a(a) - own(DSlot::Mike, a)) / 10.0;
        clamp((1.0 - CALL_MIND) * over(Attr::Communication) + CALL_MIND * over(Attr::FootballIq), -2.5, 2.5)
    });
    sim.caller = caller;
    sim.said = said;
    sim.notes.caller = caller.map(|k| sim.agents[k].id);
    // Off the option's look the fake is the option itself: each man has his
    // own runner to see to before he may leave him.
    let flex_fake = fake && f.personnel == Personnel::Flex;
    for i in off_n..sim.agents.len() {
        let slot = slot_of[i].unwrap_or(DSlot::Mike);
        // Eyes in the backfield (individual practice): a lineman on a trap
        // or misdirection reads it the flaw later.
        let eyes = if fooling && slot.is_line() { sim.craft_at(i, crate::craft::Craft::EyesBackfield) } else { 0.0 };
        let pr = sim.agents[i].a(Attr::PlayRecognition) + eyes;
        let bite = clamp(1.5 - 0.05 * sim.trait20(i, Attr::Discipline), 0.5, 1.5);
        // Where a safety fits is his job's (scheme-fit item 20): the call
        // puts him there and his skills decide how well he plays it, so each
        // slot fits as the men the level's staffs list there do on average
        // (S-B's lean, `typical_hitter`), whoever plays it. Before, his own
        // ratings set it, so a better cover man fitted the run deeper and
        // later.
        sim.agents[i].hit = match slot {
            DSlot::FS => super::synthetic::typical_hitter(sim.level, crate::spots::Spot::FS),
            DSlot::SS => super::synthetic::typical_hitter(sim.level, crate::spots::Spot::SS),
            _ => 0.0,
        };
        // Flies downhill or reads first (tendencies): a linebacker or
        // safety who triggers on his first read gets there sooner, and
        // bites harder on the fake.
        let downhill =
            if slot.is_lb() || matches!(slot, DSlot::FS | DSlot::SS) { sim.lean(i, Tend::Downhill) } else { 0.0 };
        // Part of what a linebacker or safety reads is what he knows of the
        // game (`MIND`), and the rest of the front and the safeties hear
        // the call.
        sim.agents[i].mind = mind(&sim, i);
        let eye = pr + sim.agents[i].mind;
        let hears = if caller == Some(i) || slot.is_wide() { 0.0 } else { said };
        let base =
            0.22 + 0.0075 * (100.0 - eye + level_read) + 0.12 * sim.rng.next() - 0.14 * downhill - CALL_READ * hears;
        let extra = if fake {
            (0.15 + 0.012 * (100.0 - eye).max(0.0) * sim.rng.next()) * sell * bite * (1.0 + 0.9 * downhill).max(0.1)
                + if flex_fake { OPTION_HOLD * sell * bite } else { 0.0 }
        } else {
            0.0
        };
        // What the look and the film tell him to expect: a man who knows the
        // game, or hears it from one, makes more of it when it is right and
        // is fooled by less when it is wrong (`FILM_KNOWS`), as with a route
        // he was told to expect (`told`).
        let typ_pr = pr - 10.0 * sim.over(i, Attr::PlayRecognition);
        let knows = clamp(FILM_KNOWS * sim.over(i, Attr::FootballIq) + CALL_FILM * hears, -0.9, 0.9);
        let keyed = lean * taught * clamp(typ_pr / 80.0, 0.3, 1.2);
        let tend = if run_play { -0.16 * keyed } else { 0.16 * keyed };
        let tend = tend * if tend < 0.0 { 1.0 + knows } else { 1.0 - knows };
        let fam = if slot.is_line() { Family::Front } else { cov_fam };
        // Measured against a starter who knows his job well (0.9).
        let slow = 0.12 * (0.9 - sim.player(i).know[fam as usize] as f64);
        // A week of poor prep reads late, a sharp one a touch early (TR38):
        // up to a tenth of a second for Unprepared, a beat (update 3, F34).
        let prep = 0.3 * (sim.player(i).prep as f64 - 1.0);
        let freeze = if jet && slot.is_lb() { 0.10 * bite } else { 0.0 };
        let new_job = JOB_READ * s.new_job.get(sim.agents[i].p).copied().unwrap_or(0.0) as f64;
        // How new the call is, but the option's is in its own parts.
        let fresh = match s.call.kind {
            PlayKind::Run(rc) if rc.read_front() => 0.0,
            _ => 0.12 * tac.novelty,
        };
        // On a down that is nearly always a pass he plays the pass until he
        // sees otherwise (`SURE_READ`): the run finds him late, the pass
        // where he already is.
        let sure = match (slot.is_line(), run_play) {
            (true, _) => 0.0,
            (_, true) => SURE_READ.0 * tac.pass_sure,
            (_, false) => -SURE_READ.1 * tac.pass_sure,
        };
        sim.agents[i].read_at =
            (base + extra + tend + slow + prep + freeze + fresh + new_job + sure - tac.ahead).max(0.12);
        // A drill is a throw and everyone knows it: no run to read.
        if s.drill != Drill::Team {
            sim.agents[i].read_at = 0.12;
        }
    }
    // A fake punt into a return team that turned to set up the return (its
    // front has its back to the play), or a fake field goal into a block
    // unit coming for the kick: the front reads it late; a disciplined man
    // checks for the fake before he turns (proposed, not confirmed: a
    // quarter of a second for an average man, an eighth to three eighths).
    if s.fake_punt == Some(true) || s.fake_kick {
        for i in off_n..sim.agents.len() {
            let slot = slot_of[i].unwrap_or(DSlot::Mike);
            if matches!(slot, DSlot::FS | DSlot::CBL | DSlot::CBR | DSlot::NCB | DSlot::DCB) {
                continue;
            }
            let bite = clamp(1.5 - 0.05 * sim.trait20(i, Attr::Discipline), 0.5, 1.5);
            sim.agents[i].read_at += 0.25 * bite;
        }
    }

    // Busted assignments (topic 3): players who don't know the playbook.
    // A road offense in a loud stadium also misses calls it can't hear: the
    // line's protection calls and the receivers' adjustments (trial 4 topic
    // 3; size fitted to the real home margin, proposed, not confirmed).
    // He busts by what he knows of the family called (topic 4), and a
    // defense must check to trips, bunch, empty and motion before the snap:
    // a young defender misses the check (topic 3).
    let checks = matches!(f.set, Set::Trips | Set::Bunch | Set::Empty) || f.motion != Motion::None;
    // The calls (communication): the quarterback for the offense, the
    // center for the line's protection, the Mike for the defense
    // (`makes_the_call`).
    let comm = |k: usize| clamp(1.0 - 0.006 * (sim.agents[k].a(Attr::Communication) - 60.0), 0.75, 1.25);
    let off_call = comm(qb);
    let line_call = comm(center);
    // The typical defense's call by its league: the best communicator among
    // its linebackers and safeties made it before the Mike did, about 4
    // points over the typical best of them, and its busts are what the
    // league's coverage was sized with.
    let best = [DSlot::Mike, DSlot::FS, DSlot::SS].map(|d| own(d, Attr::Communication)).into_iter().fold(0.0, f64::max);
    let def_call = clamp(1.0 - 0.006 * (best + 4.0 - 60.0), 0.75, 1.25) * (-CALL_BUST * said).same_exp();
    for i in 0..sim.agents.len() {
        let gp = sim.player(i);
        let iq = gp.a(Attr::FootballIq);
        // His week's prep (TR38): up to about a third more busts.
        let prep = gp.prep as f64;
        let fam = if i < off_n {
            tac.family
        } else if slot_of[i].is_some_and(|d| d.is_line()) {
            Family::Front
        } else {
            cov_fam
        };
        let know = gp.know[fam as usize] as f64;
        let noise = if i < off_n { NOISE_BUSTS * s.cond.crowd * (1.3 - iq / 100.0).max(0.3) } else { 0.0 };
        let check = if i >= off_n && checks { 0.04 * (1.0 - know) } else { 0.0 };
        // The install (T6.2): a plan bigger than he can absorb this week
        // means mental errors (proposed, not confirmed).
        let load = tac.load[if i < off_n { 0 } else { 1 }];
        let install = 0.04 * (load - super::roster::absorb(iq)).max(0.0);
        // A tired mind wanders: late in a drive a low-concentration player
        // busts more, a focused one less (centred on the level).
        let energy = s.energy[if i < off_n { 0 } else { 1 }][sim.agents[i].p];
        let lapse = 0.03 * (1.0 - energy) * (10.0 - sim.trait20(i, Attr::Concentration)) / 9.0;
        let call = if i >= off_n {
            def_call
        } else if is_line(sim.agents[i].label) {
            line_call
        } else {
            off_call
        };
        // Chemistry (X5): a receiver new to his quarterback misreads more
        // sight adjustments and option routes, a secondary new to each
        // other blows more hand-offs (up to about a fifth either way).
        let chem = match sim.player(i).position {
            crate::positions::Position::WR
            | crate::positions::Position::TE
            | crate::positions::Position::RB
            | crate::positions::Position::CB
            | crate::positions::Position::S => 1.0 - 0.45 * (sim.player(i).chem - super::roster::TYPICAL_CHEM) as f64,
            _ => 1.0,
        };
        // New call words (G5): read through his football mind, as the crowd
        // noise is; about one extra bust in 70 snaps for a side of average
        // minds (a 60), more for a slow learner, less for a sharp one
        // (proposed, not confirmed).
        let words = tac.learn[if i < off_n { 0 } else { 1 }] * (1.3 - iq / 100.0).max(0.3) / 0.7;
        let job =
            if i >= off_n { JOB_BUST * s.new_job.get(sim.agents[i].p).copied().unwrap_or(0.0) as f64 } else { 0.0 };
        let p = ((1.0 - know) * 0.05 + (60.0 - iq).max(0.0) * 0.0006 + noise + check + install + lapse + words + job)
            .max(0.0)
            * call
            * chem
            * prep;
        if sim.rng.chance(p) {
            sim.agents[i].bust = true;
            let id = sim.agents[i].id;
            sim.notes.busts.push(id);
        }
    }

    // Run fits (topic 1): a linebacker or safety who misreads his fit fills
    // the wrong gap or comes late to the alley. Misdirection, motion and a
    // new idea cause more of it; discipline and knowing the front less
    // (proposed, not confirmed).
    // On the triple option and the midline the defense's parts and who keeps
    // his are the play's own (`option::set_up`): neither the misdirection
    // nor how new the option is adds to them, so it isn't paid twice.
    let read_front = matches!(s.call.kind, PlayKind::Run(rc) | PlayKind::Rpo(rc, _) if rc.read_front());
    let misdirect = matches!(
        s.call.kind,
        PlayKind::Run(rc) | PlayKind::Rpo(rc, _) if matches!(
            rc,
            RunConcept::Counter
                | RunConcept::Trap
                | RunConcept::BuckSweep
                | RunConcept::ZoneRead
                | RunConcept::SpeedOption
                | RunConcept::JetSweep
        )
    );
    if run_play {
        for i in off_n..sim.agents.len() {
            if slot_of[i].is_none_or(|d| d.is_line()) {
                continue;
            }
            let gp = sim.player(i);
            let pr = gp.a(Attr::PlayRecognition);
            let know = gp.know[Family::Front as usize] as f64;
            let disc = sim.trait20(i, Attr::Discipline);
            let prep = gp.prep as f64;
            let p = 0.035
                + 0.002 * (65.0 - pr - sim.agents[i].mind).max(-15.0)
                + 0.06 * (1.0 - know)
                + 0.003 * (10.0 - disc)
                + if misdirect { 0.04 } else { 0.0 }
                + if jet { 0.03 } else { 0.0 }
                + if read_front { 0.0 } else { 0.05 * tac.novelty }
                + JOB_MISFIT * s.new_job.get(sim.agents[i].p).copied().unwrap_or(0.0) as f64;
            // He fits where the call puts him.
            let p = p * prep * (-CALL_FIT * said).same_exp();
            if sim.rng.chance(clamp(p, 0.01, 0.35)) {
                sim.agents[i].misfit = true;
                let id = sim.agents[i].id;
                sim.notes.misfits.push(id);
            }
        }
    }
    let mut pass: Option<Pass> = None;
    let mut handoff_done = false;
    let mut aim: Option<V2> = None;
    let mut lead_puller: Option<usize> = None;
    let mut zone_read_keep = false;
    // The option (topic 1): the quarterback may still pitch to this man.
    let mut option_live = false;
    let follow = s.call.kind == PlayKind::Run(RunConcept::QbPower)
        && f.personnel == Personnel::Flex
        && f.backfield == Backfield::UnderCenter;
    let mut pitch_man: Option<usize> = None;
    let mut throw_info: Option<(V2, usize, f64, f64, f64)> = None;
    // Every route so far (`GameSetup::routes`): the receiver, the man on
    // him, how far apart the two are and how far past the line he got.
    let mut routes: Vec<(usize, Option<usize>, f64, f64)> = Vec::new();

    // ----------------------------------------------------------- assignments
    match s.call.kind {
        PlayKind::Pass(ci) => {
            let c = super::playbook::drawn(ci, s.call.inside);
            res.passer = Some(sim.agents[qb].id);
            let side = if f.strength > 0.0 { 1.0 } else { -1.0 };
            let boot = c.drop == Drop::Boot;
            let mut fake_route = Route::Block;
            for i in 0..off_n {
                let r = role_of[i].unwrap();
                if r == ORole::QB {
                    sim.agents[i].job = Job::Passer;
                    continue;
                }
                // As his group lines up: a second or third tight end takes
                // the route of the receiver whose spot he stands in (lane SF2).
                let mut route = route_in(c, &f, r);
                // Release him (the promises on usage, lane N2): the man your
                // word lets out runs a route where the call keeps him in, a
                // back to the flat, a tight end to sit in the hole at six.
                if matches!(route, Route::Block | Route::CheckRelease)
                    && s.tac.keep.release.contains(&Some(sim.agents[i].p))
                {
                    route = if r.is_back() { Route::Flat } else { Route::Sit(6.0) };
                }
                if Some(i) == fake_back {
                    fake_route = route;
                }
                // On the boot a back lined up on the ball runs his route to
                // the side the quarterback rolls to (scheme-fit item 3: a
                // back behind the ball always broke to the offense's left,
                // so half the boots sent the fullback's flat away from the
                // throw). The back who fakes the run away from the roll
                // takes his route later, from where the fake left him.
                let out = (boot && r.is_back() && (sim.agents[i].pos.y - by).abs() < 0.5).then_some(side);
                // A Hail Mary (engine gaps item 15): the backs stay in to
                // block and everyone else goes to the end zone.
                if s.call.hail && !matches!(route, Route::Block) {
                    sim.agents[i].job =
                        if r.is_back() { Job::PassBlock { target: None } } else { hail_route(&sim.agents[i], los, by) };
                    continue;
                }
                sim.agents[i].job = route_job_to(&sim.agents[i], route, los, by, s.hurry, out, false);
                let late = silent_late(&sim, s, i);
                // Behind a fake a screen's man waits for the passer to come
                // off it, or he is there and covered before the ball is.
                let wait = if fake_back.is_some()
                    && Some(i) != fake_back
                    && c.reads.contains(&r)
                    && c.depth == PassDepth::Screen
                {
                    PA_TIME * SCREEN_FAKE_WAIT
                } else {
                    0.0
                };
                if let Job::Route { release_delay, .. } = &mut sim.agents[i].job {
                    *release_delay += late + wait;
                }
            }
            let (dx, dy) = match (c.drop, f.backfield) {
                (Drop::Quick | Drop::Medium | Drop::Deep, Backfield::UnderCenter) => (-DROP_DEPTH.0, 0.0),
                (Drop::Quick | Drop::Medium | Drop::Deep, _) => (-DROP_DEPTH.1, 0.0),
                (Drop::Boot, _) => (-6.0, 7.0 * side),
                (Drop::Screen, _) if c.reads == [ORole::Z] => (-5.5, 0.0),
                (Drop::Screen, _) => (-8.5, 0.0),
                (Drop::Bubble, _) => (-5.5, 0.0),
            };
            let set_at = match c.drop {
                // Snap to the top of the drop (the shotgun snap itself takes
                // a few tenths): about 1.25 s quick, 1.6 s five-step, 2.1 s
                // seven. (Quick was 1.05 s and the bubble 0.45 s: a quarter
                // of NFL throws left before 1.6 s against a real tenth;
                // proposed, not confirmed.)
                Drop::Quick => 0.97,
                Drop::Medium => 1.6,
                Drop::Deep => 2.1,
                // He turns out of the fake with his eyes already up and
                // throws at 2.8 s (FTN 2022-25), on the move. He read nothing
                // for 2.65 s and threw at 3.7, so a real staff's surest throw
                // was its worst (the red zone throws lane, 2026-12-31).
                Drop::Boot => BOOT_EYES,
                Drop::Screen if c.reads == [ORole::Z] => TUNNEL_SET,
                Drop::Screen => 1.4,
                Drop::Bubble => {
                    if c.depth == PassDepth::Screen && !is_rpo_half(c) {
                        BUBBLE_SET
                    } else {
                        0.75
                    }
                }
            } + if fake_back.is_some() { PA_TIME } else { 0.0 };
            // Clean feet get him to the top of the drop and set sooner, a
            // few hundredths either way at the extremes. Footwork, release
            // and anticipation were first read at twice these sizes: NFL
            // quarterbacks rate far above 60 in all three, so they threw in
            // 2.41 s (real 2.71) and were sacked on 4.6% of dropbacks (real
            // 6.8%). Now 2.57 s and 2.1 sacks a team game (proposed, not
            // confirmed).
            let feet = sim.agents[qb].a(Attr::Footwork);
            let mut set_at = set_at + clamp(-0.0015 * (feet - 60.0), -0.06, 0.08);
            // A bad shotgun snap (high, low or wide) costs him the top of his
            // drop: rare, about 0.4% at 60 and a handful a team season
            // (proposed, not confirmed). The fumbled snap is not modelled.
            if f.backfield != Backfield::UnderCenter && s.drill == Drill::Team {
                let snap = sim.agents[center].a(Attr::ShotgunSnap);
                if sim.rng.chance(clamp(0.004 - 0.0001 * (snap - 60.0), 0.001, 0.012)) {
                    set_at += 0.3 + 0.3 * sim.rng.next();
                }
            }
            // A receiver's one-on-one: he runs a route off the tree, and he
            // is the passer's only read.
            let reads = if s.drill == Drill::Routes {
                let mine: Vec<usize> = (0..off_n).filter(|&i| i != qb).collect();
                for &i in &mine {
                    let route = drill_route(&mut sim, i);
                    sim.agents[i].job = route_job(&sim.agents[i], route, los, by, false);
                }
                mine
            } else {
                reads_in(c, &f).iter().filter_map(|r| find(*r)).collect::<Vec<_>>()
            };
            pass = Some(Pass {
                reads,
                read: 0,
                read_since: set_at + READ_START + 0.05,
                drop_to: v2(los + dx, by + dy),
                set_at,
                thrown: None,
                target: None,
                pressured_at: None,
                hit: false,
                scramble: false,
                concept: c,
                hot: false,
                hot_men: 0,
                look_off: 0.0,
                commit: None,
                why: 0,
                batted: None,
                moving: false,
                jump_r: None,
                jump_ball: false,
                ball_h: 0.0,
                give_up: false,
                extend: None,
                out: false,
                bail: false,
                motion: false,
                motion_at: None,
                broken: false,
                fake: None,
                dodge: None,
                misread: [None; super::sim::MAX_AGENTS],
                hang: None,
                escape_until: 0.0,
                eyes_down: false,
                moves: 0,
                grab: None,
                why_urgent: false,
                rushers: 0,
                ftn: None,
                first: None,
            });
            if c.depth == PassDepth::Screen {
                sim.convoy = pass.as_ref().and_then(|ps| ps.reads.first().copied());
            }
            if c.drop == Drop::Screen {
                sim.screen = pass.as_ref().and_then(|ps| ps.reads.first().copied());
                sim.screen_from = if c.reads == [ORole::Z] { TUNNEL_FROM } else { SCREEN_FROM }
                    + if fake_back.is_some() { PA_TIME } else { 0.0 };
            }
            // The play fake (scheme-fit item 3): the back takes the run's
            // path through the mesh, where the quarterback rides the fake
            // and pulls it, then carries out the fake into the line's run
            // action. The boot fakes away from the side it rolls to. The
            // mesh comes sooner than a handoff's, so the drop can follow
            // (proposed, not confirmed: 0.8 s under center, 0.7 in the
            // pistol, 0.6 in the shotgun).
            if let Some(b) = fake_back {
                // A screen to a man who isn't faking: the run goes away from him,
                // so the flow leaves him.
                let away = pass
                    .as_ref()
                    .filter(|ps| ps.concept.depth == PassDepth::Screen)
                    .and_then(|ps| ps.reads.first().copied())
                    .filter(|&r| r != b)
                    .map(|r| if sim.agents[r].pos.y >= by { -1.0 } else { 1.0 });
                let fdir = if boot { -side } else { away.unwrap_or(side) };
                let (mesh, at) = match f.backfield {
                    Backfield::UnderCenter => (v2(los - 4.0, by + 0.6 * fdir), PA_MESH_UC),
                    Backfield::Pistol => (v2(los - 4.6, by + 0.5 * fdir), PA_MESH_PISTOL),
                    Backfield::Shotgun => (v2(los - 5.2, by + 0.4 * fdir), PA_MESH_GUN),
                };
                sim.agents[b].job = Job::Handoff { aim: v2(los + 1.0, by + PA_AIM * fdir), mesh, at };
                if let Some(ps) = pass.as_mut() {
                    ps.fake = Some(Fake { mesh, at, route: fake_route, man: None });
                    // He finishes his drop past the mesh: a quick drop under
                    // center went no deeper than the mesh, four yards back,
                    // so he set where he rode the fake.
                    if !boot {
                        ps.drop_to.x = ps.drop_to.x.min(mesh.x - PA_PAST_MESH);
                    }
                }
                sim.fake = Some(b);
            }
            assign_defense(&mut sim, s, off_n, &slot_of, &role_of, true, travel);
            // A linebacker walked out over the back of an empty set is out of
            // the box.
            if f.set == Set::Empty {
                res.box_count = res.box_count.min(box_count(&sim, los, by));
            }
            // The man in a receiver's one-on-one is on him, man to man.
            if s.drill == Drill::Routes
                && let Some(&r) = pass.as_ref().and_then(|ps| ps.reads.first())
            {
                for d in off_n..sim.agents.len() {
                    sim.agents[d].job = man_job(&sim, d, r);
                }
            }
            if s.call.hail {
                hail_defense(&mut sim, off_n);
            }
            // Who the fake holds, and for how long: everyone who keys the
            // backfield plays the run he is shown until he reads the pass
            // (his own read, which the fake has already made later): the
            // rushers, who read the line's run action, the zone defenders,
            // and a man on a tight end or a back, who keys the run with him.
            // A man on a wide receiver has his eyes on his man. (A rusher
            // was held only for the fake's own hold, about a third of a
            // second, and came on as if it were a straight drop.)
            if fake_back.is_some() {
                for i in off_n..sim.agents.len() {
                    if keys_screen(&sim, i, off_n, pass.as_ref()) {
                        sim.agents[i].fooled_until = 0.0;
                        continue;
                    }
                    sim.agents[i].fooled_until = match sim.agents[i].job {
                        // A cornerback in zone keys his receiver, not the
                        // back: the fake shows him nothing.
                        Job::Zone { .. } if sim.agents[i].label == "CB" => 0.0,
                        Job::Rush { .. } | Job::Zone { .. } => sim.agents[i].read_at,
                        Job::Man { target, .. } if sim.agents[target].label != "WR" => sim.agents[i].read_at,
                        _ => 0.0,
                    };
                }
            }
            // The protection: a half-slide built around the back's fake
            // path when he stays in, the standard one when he releases or
            // on the boot (whose own rules come next).
            let fdir = match pass.as_ref().and_then(|ps| ps.fake.as_ref()) {
                Some(fk) if fk.mesh.y < by => -1.0,
                Some(_) => 1.0,
                None => side,
            };
            let in_pro = fake_back.is_some() && matches!(fake_route, Route::Block | Route::CheckRelease);
            if in_pro && !boot {
                let man = pa_protection(&mut sim, off_n, &role_of, &slot_of, fdir, by);
                if let Some(fk) = pass.as_mut().and_then(|ps| ps.fake.as_mut()) {
                    fk.man = man;
                }
            } else {
                pass_protection(&mut sim, off_n, &slot_of, by);
            }
            if boot && fake_back.is_some() {
                boot_protection(&mut sim, off_n, &role_of, side, by);
            }
            stunt_pickup(&mut sim, s.tac.chem);
            slide_to(&mut sim, s, off_n);
            // A back who blocks once he has carried out the fake is in the
            // protection the chart keeps, with the man the half-slide gave
            // him (`Job::Handoff` until then).
            let fake_block =
                pass.as_ref().and_then(|ps| ps.fake.as_ref()).filter(|fk| fk.route == Route::Block).map(|fk| fk.man);
            chart_rush(&mut sim, off_n, &slot_of, by, fake_block);
            // Each lineman's feel for the limit on a play fake, as on an RPO
            // (`RPO_FEEL`, `RPO_IQ`): he shows the run up to it
            // (`line_work`; engine gaps item 24).
            if fake_back.is_some() {
                for i in 0..off_n {
                    if !is_line(sim.agents[i].label) {
                        continue;
                    }
                    let fiq = sim.agents[i].a(Attr::FootballIq)
                        - super::synthetic::typical_starter(sim.level, sim.player(i).position, Attr::FootballIq);
                    sim.hold_slip[i] = sim.rng.normal(0.0, RPO_FEEL) - RPO_IQ * fiq;
                }
            }
            // His hot (lane EG7): the men the protection leaves free at the
            // snap, who he knows are coming when he read them.
            let hot = if pass.is_some() { hot_men(&mut sim, s, off_n, qb, &slot_of, fake_block.flatten()) } else { 0 };
            if let Some(ps) = pass.as_mut() {
                ps.hot_men = hot;
                ps.rushers =
                    (off_n..sim.agents.len()).filter(|&i| matches!(sim.agents[i].job, Job::Rush { .. })).count() as u8;
            }
            res.rushed = (off_n..sim.agents.len())
                .filter(|&i| matches!(sim.agents[i].job, Job::Rush { .. }))
                .map(|i| sim.agents[i].p)
                .collect();
            res.contain = (off_n..sim.agents.len())
                .filter(|&i| matches!(sim.agents[i].job, Job::Rush { contain, .. } if contain != 0.0))
                .map(|i| sim.agents[i].p)
                .collect();
            res.in_man = in_man(&sim, off_n);
            note_manned(&mut sim, off_n);
            blitz_timing(&mut sim, off_n, los);
            // Who he looks at first (lane D06, `first_look`): the first man
            // in the play's order, or the man the call names. Nothing else
            // moves it but what he sees himself.
            if let Some(ps) = pass.as_mut()
                && super::first_look::can_name(&s.call)
                && !ps.reads.is_empty()
            {
                first_look(&mut sim, ps, s, off_n, qb);
            }
            if let Some(ps) = pass.as_ref() {
                set_effort(&mut sim, ps, off_n);
            }
        }
        PlayKind::Run(rc) | PlayKind::Rpo(rc, _) => {
            let dir = s.call.dir;
            let (aim_y, pulls) = rc.aim();
            let aim_pt = v2(los + 1.0, by + aim_y * dir);
            aim = Some(aim_pt);
            sim.press = rc.press();
            sim.designed_run = true;
            let mesh = match (rc, f.backfield) {
                (RunConcept::Sneak, _) => sim.agents[qb].pos,
                // The option's ride: right behind the line, on the
                // fullback's path.
                (RunConcept::TripleOption, Backfield::UnderCenter) => v2(los - 2.4, by + 1.3 * dir),
                (RunConcept::Midline, Backfield::UnderCenter) => v2(los - 2.4, by + 0.5 * dir),
                (RunConcept::TripleOption, _) => v2(los - 4.0, by + 1.3 * dir),
                (RunConcept::Midline, _) => v2(los - 4.0, by + 0.6 * dir),
                (RunConcept::RocketToss, _) => v2(los - 5.0, by + 2.0 * dir),
                (RunConcept::Toss, _) => v2(los - TOSS_BACK, by + TOSS_OUT * dir),
                (_, Backfield::UnderCenter) => v2(los - 4.0, by + 0.6 * dir),
                (_, Backfield::Pistol) => v2(los - 4.6, by + 0.5 * dir),
                (_, Backfield::Shotgun) => v2(los - 5.2, by + 0.4 * dir),
            };
            // When the ball is handed off. (Each was 0.4 s sooner: with the
            // press it put backs on the line 0.7 s before the real Next Gen
            // time; the toss, `TOSS_TIME`. Proposed, not
            // confirmed.)
            let mesh_t = match rc {
                RunConcept::Sneak => 0.0,
                RunConcept::Draw => 1.5,
                RunConcept::Toss => TOSS_TIME,
                RunConcept::RocketToss => 0.4,
                // The fullback in the flexbone lines up right behind the
                // quarterback and hits it at once.
                _ if f.personnel == Personnel::Flex && f.backfield == Backfield::UnderCenter => FLEX_MESH,
                // From the gun he crosses the quarterback's face.
                _ if rc.read_front() => GUN_MESH,
                // Gap runs wait for the pullers (the counter step).
                RunConcept::Power => {
                    if f.backfield == Backfield::UnderCenter {
                        1.35
                    } else {
                        1.2
                    }
                }
                RunConcept::Counter => {
                    if f.backfield == Backfield::UnderCenter {
                        1.55
                    } else {
                        1.4
                    }
                }
                _ => match f.backfield {
                    Backfield::UnderCenter => 1.2,
                    _ => 1.0,
                },
            };
            // The option's men (`option`): the fullback dives and a back
            // trails for the pitch; with one back he dives and the slotback
            // trails. The midline has no pitch.
            let option = if rc.read_front() {
                let trail = if find(ORole::FB).is_some() { find(ORole::RB) } else { motion_man };
                find(ORole::FB).or_else(|| find(ORole::RB)).map(|dive| {
                    let trail = trail.filter(|&k| k != dive && rc == RunConcept::TripleOption);
                    (dive, trail)
                })
            } else {
                None
            };
            for i in 0..off_n {
                let r = role_of[i].unwrap();
                if let Some((dive, trail)) = option {
                    if i == dive {
                        sim.agents[i].job = Job::Handoff { aim: aim_pt, mesh, at: mesh_t };
                        continue;
                    }
                    if Some(i) == trail {
                        sim.agents[i].job = Job::PitchMan;
                        pitch_man = trail;
                        continue;
                    }
                }
                sim.agents[i].job = match r {
                    ORole::QB if rc == RunConcept::Toss => {
                        let q = sim.agents[qb].pos;
                        Job::Fake { to: v2(q.x - 0.5, q.y + 0.8 * dir) }
                    }
                    ORole::QB => Job::Fake { to: mesh },
                    ORole::RB => Job::Handoff { aim: aim_pt, mesh, at: mesh_t },
                    ORole::FB => Job::RunBlock { target: None, pull: false },
                    r if r.is_line() || matches!(r, ORole::TE | ORole::TE2 | ORole::TE3) => {
                        Job::RunBlock { target: None, pull: false }
                    }
                    _ => Job::RunBlock { target: None, pull: false },
                };
            }
            if matches!(rc, RunConcept::Sneak | RunConcept::QbPower | RunConcept::SpeedOption) {
                sim.agents[qb].job = Job::Carrier;
                handoff_done = true;
                res.carrier = Some(sim.agents[qb].id);
                if let Some(rb) = find(ORole::RB) {
                    // QB power: the back leads through the hole. Speed
                    // option: he keeps the pitch relationship.
                    sim.agents[rb].job = if rc == RunConcept::SpeedOption {
                        option_live = true;
                        pitch_man = Some(rb);
                        Job::PitchMan
                    } else {
                        Job::RunBlock { target: None, pull: true }
                    };
                }
            }
            // The quarterback pitches it and stays where he is.
            if rc == RunConcept::Toss {
                let q = sim.agents[qb].pos;
                sim.agents[qb].job = Job::Fake { to: v2(q.x - 1.0, q.y + 0.5 * dir) };
            }
            assign_defense(&mut sim, s, off_n, &slot_of, &role_of, false, travel);
            sim.gap_run = match rc {
                RunConcept::InsideZone
                | RunConcept::OutsideZone
                | RunConcept::ZoneRead
                | RunConcept::Duo
                | RunConcept::TripleOption
                | RunConcept::RocketToss => Some(false),
                RunConcept::Power
                | RunConcept::Counter
                | RunConcept::BuckSweep
                | RunConcept::Trap
                | RunConcept::QbPower
                | RunConcept::Iso => Some(true),
                _ => None,
            };
            // The zone read (realism audit item 3, 2026-11-27): the line leaves the read key alone, and his plan
            // is to crash on the back or sit on the quarterback, sitting more
            // often the more the quarterback can hurt him.
            if rc == RunConcept::ZoneRead {
                sim.read_key = read_key(&sim, off_n, &role_of, dir);
                let crash = clamp(READ_CRASH - READ_CRASH_LEGS * s.tac.qb_legs, 0.05, 0.95);
                sim.read_sit = !sim.rng.chance(crash);
            }
            // The option: who is read and who on defense has what
            // (`option::set_up`), before the line is given its men.
            if let Some((dive, trail)) = option {
                super::option::set_up(&mut sim, s, off_n, &role_of, rc, dive, trail);
            }
            if s.tac.cut {
                sim.cuts = super::option::cuts(&sim, s.rules.year);
            }
            // The RPO's read man and his plan (`rpo_plan`), before the line
            // is given its men: it leaves him to the read.
            if let PlayKind::Rpo(_, ci) = s.call.kind {
                let reads = rpo_reads(&sim, pass_concept(ci), &role_of, by);
                if let Some(&tgt) = reads.first() {
                    rpo_plan(&mut sim, qb, tgt, off_n, &role_of, mesh_t);
                    if let PlayKind::Rpo(_, k) = s.call.kind
                        && pass_concept(k).depth == PassDepth::Screen
                    {
                        sim.tagged = Some(tgt);
                        sim.convoy = Some(tgt);
                    }
                }
            }
            run_blocking(&mut sim, off_n, &role_of, rc, dir, pulls, f.personnel == Personnel::Flex);
            if let Some(look) = s.fake_punt {
                return_jobs(&mut sim, s, off_n, &slot_of, &role_of, look);
            }
            res.in_man = in_man(&sim, off_n);
            note_manned(&mut sim, off_n);
            if rc == RunConcept::Toss
                && let Some(rb) = find(ORole::RB)
            {
                sim.press = TOSS_PACE * sim.agents[rb].vmax;
                sim.toss = Some(rb);
            }
            // The jet sweep: the motion man takes it on the run at the
            // quarterback; the back fakes the other way.
            if rc == RunConcept::JetSweep
                && let Some(m) = motion_man
            {
                // The mesh sits on his path in front of the quarterback, who
                // steps to meet him: where his run takes him by the time the
                // ball is there (`JET_TIME`).
                let (q, jp) = (sim.agents[qb].pos, sim.agents[m].pos);
                sim.agents[m].job = Job::Handoff { aim: aim_pt, mesh: v2(jp.x + 0.2, q.y), at: JET_TIME };
                sim.press = JET_PACE * sim.agents[m].vmax;
                sim.agents[qb].job = Job::Fake { to: v2(jp.x + 0.7, q.y) };
                if let Some(rb) = find(ORole::RB) {
                    sim.agents[rb].job = Job::RunBlock { target: None, pull: false };
                }
            }
            // The rocket toss: the slotback in motion takes the pitch at
            // full speed and the fullback leads him.
            if rc == RunConcept::RocketToss
                && let Some(m) = motion_man.filter(|_| f.motion == Motion::Tail)
            {
                sim.agents[m].job = Job::Handoff { aim: aim_pt, mesh, at: mesh_t };
                if let Some(rb) = find(ORole::RB) {
                    sim.agents[rb].job = Job::RunBlock { target: None, pull: true };
                }
                let q = sim.agents[qb].pos;
                sim.agents[qb].job = Job::Fake { to: v2(q.x - 1.0, q.y + 0.5 * dir) };
            }
            // An RPO (topic 1): the line run-blocks, the receivers in the
            // throw run their routes.
            if let PlayKind::Rpo(_, ci) = s.call.kind {
                let c = pass_concept(ci);
                for i in 0..off_n {
                    let r = role_of[i].unwrap();
                    if r.is_line() || matches!(r, ORole::QB | ORole::RB) {
                        continue;
                    }
                    let route = route_for(c, r);
                    if !route.blocks() {
                        sim.agents[i].job = route_job_to(&sim.agents[i], route, los, by, false, None, true);
                    }
                }
                rpo_corners(&mut sim, qb, off_n, mesh_t);
                // Each lineman's feel for the limit while he blocks the run
                // (EG5, minor bug 406): he stops `RPO_MARGIN` inside it,
                // give or take `RPO_FEEL`, and a point of Football IQ over
                // his level's typical starter keeps him `RPO_IQ` yards
                // farther back (proposed, not confirmed).
                for i in 0..off_n {
                    if !is_line(sim.agents[i].label) {
                        continue;
                    }
                    let fiq = sim.agents[i].a(Attr::FootballIq)
                        - super::synthetic::typical_starter(sim.level, sim.player(i).position, Attr::FootballIq);
                    sim.hold_slip[i] = sim.rng.normal(0.0, RPO_FEEL) - RPO_IQ * fiq;
                }
            }
            // On a gap run the back follows the lead puller to the hole.
            lead_puller = (0..off_n).find(|&i| {
                matches!(sim.agents[i].job, Job::RunBlock { pull: true, .. }) && role_of[i].is_some_and(|r| r.is_line())
            });
        }
        _ => {}
    }

    // The linebackers read their keys: each has his own gap of the run.
    if sim.designed_run
        && let Some(hole) = aim
    {
        key_gaps(&mut sim, off_n, hole.y, s.call.dir);
    }

    // ------------------------------------------------------------- the snap
    // Every snap can go wrong (engine gaps item 5): under center the
    // exchange, the quarterback's hands most, the center's a little; in
    // the shotgun the snap itself, the center's most; more with a wet
    // ball. Each is read against the level's typical starter. A snap on
    // the ground is a loose ball, a beat after it, the man charged with it
    // the one at fault: the quarterback, or a center whose snap never got
    // to him. (Sizes proposed, not confirmed.)
    let gun = f.backfield != Backfield::UnderCenter;
    let wet = s.cond.wet_times(1.35) * (1.0 + 0.3 * s.cond.cold_unused);
    let mut snap_loose: Option<(f64, bool)> = {
        use crate::positions::Position as P;
        let typ = |p: P, a: Attr| super::synthetic::typical_starter(sim.level, p, a);
        let fq =
            clamp(1.0 + SNAP_SLOPE * (typ(P::QB, Attr::BallHandling) - sim.agents[qb].a(Attr::BallHandling)), 0.4, 2.5);
        let fc = clamp(
            1.0 + SNAP_SLOPE * (typ(P::IOL, Attr::ShotgunSnap) - sim.agents[center].a(Attr::ShotgunSnap)),
            0.4,
            2.5,
        );
        let ((base, wq), wild) = if gun { (SNAP_SHOTGUN, SNAP_WILD.1) } else { (SNAP_UNDER_CENTER, SNAP_WILD.0) };
        let (q, c) = (wq * fq, (1.0 - wq) * fc);
        if s.drill == Drill::Team && center != qb && sim.rng.chance(base * (q + c) * wet) {
            // The center's fault, and the ball never got to him: his.
            let his = sim.rng.chance(c / (q + c)) && sim.rng.chance(wild);
            let at = if gun { sim.rng.range(0.3, 0.4) } else { sim.rng.range(0.05, 0.15) };
            Some((at, his))
        } else {
            None
        }
    };
    // A quarterback who picks his own fumbled snap up behind the line goes
    // on with his pass (`Sim::loose_won`).
    if matches!(s.call.kind, PlayKind::Pass(_)) {
        sim.resume = Some(qb);
    }
    // A bad shotgun snap on a run (high, low or wide) costs the mesh its
    // timing, as it costs a passer the top of his drop (engine gaps item
    // 5: only passes had it).
    if gun && run_play {
        let snap = sim.agents[center].a(Attr::ShotgunSnap);
        if sim.rng.chance(clamp(0.004 - 0.0001 * (snap - 60.0), 0.001, 0.012)) {
            let late = 0.3 + 0.3 * sim.rng.next();
            for i in 0..off_n {
                if let Job::Handoff { at, .. } = &mut sim.agents[i].job {
                    *at += late;
                }
            }
        }
    }
    let mut resumed = false;

    // ------------------------------------------------------------- the play
    let max_t = super::sim::LONGEST_PLAY;
    // The trails come from the last snap on this thread (`TRAILS`) and are
    // emptied here, so every snap starts with none, as before.
    let mut trail = TRAILS.take();
    trail.reset(sim.agents.len());
    let mut throw_start: Option<f64> = None;
    let mut catch_x = los;
    let mut thrown_from = los;
    // The ball is snapped: the rest is the play (`reads`, developer's loop
    // lane DL11).
    #[cfg(any(test, feature = "engine-reads"))]
    super::reads::snap();
    sim.record_frame();
    while sim.t < max_t && !sim.dead {
        sim.t += DT;
        sim.link_speeds();
        let t = sim.t;
        // A drill's horn (practice drills): the ball still in the passer's
        // hand ends the rep, a coverage sack in a 7-on-7, the blocker's rep
        // on a pass rush.
        if s.drill != Drill::Team
            && sim.carrier() == Some(qb)
            && pass.as_ref().is_some_and(|p| p.thrown.is_none() && !p.scramble)
        {
            let end = match s.drill {
                Drill::Seven => SEVEN_HORN,
                Drill::PassRush => RUSH_WHISTLE,
                _ => ROUTE_THROW + 1.5,
            };
            if t >= end {
                sim.dead = true;
                sim.ball = Ball::Dead(sim.agents[qb].pos);
                sim.record_frame();
                break;
            }
        }
        trail.record(&sim.agents);
        // The snap on the ground (engine gaps item 5): under center at his
        // feet as he comes away, in the shotgun off his hands or past him
        // with the snap's speed.
        if let Some((at, his)) = snap_loose
            && t + 1e-9 >= at
        {
            snap_loose = None;
            if matches!(sim.ball, Ball::Held(h) if h == qb) {
                let q = sim.agents[qb].pos;
                sim.fumble(qb, super::sim::FumbleHow::Snap);
                // He finds the ball a beat late: under center at his feet,
                // in the shotgun off his hands or past him.
                sim.agents[qb].last_try = t;
                if his {
                    sim.notes.fumbled = Some(sim.agents[center].id);
                }
                let ang = sim.rng.range(-std::f64::consts::PI, std::f64::consts::PI);
                let spin = v2(ang.same_cos(), ang.same_sin());
                let (pos, vel) = if !gun {
                    (q + spin.scale(0.3), spin.scale(sim.rng.range(0.5, 2.5)))
                } else if his {
                    // Over his head or skipped past him.
                    (q + v2(-1.0, sim.rng.range(-0.8, 0.8)), v2(-sim.rng.range(4.0, 8.0), sim.rng.range(-1.5, 1.5)))
                } else {
                    (q + spin.scale(0.4), v2(-sim.rng.range(1.0, 3.0), 0.0) + spin.scale(sim.rng.range(0.5, 2.0)))
                };
                if let Some(l) = sim.loose.as_mut() {
                    l.vel = vel;
                }
                sim.ball = Ball::Loose(pos);
            }
        }
        // A loose ball (engine gaps item 4): it rolls and everyone goes for
        // it, the play's own jobs on hold, until someone has it or it is
        // dead. Whoever comes up with it runs with it, the pass over; a
        // quarterback who picks up his own fumbled snap behind the line on a
        // pass goes on with it.
        if matches!(sim.ball, Ball::Loose(_)) {
            sim.loose_tick();
            if let Ball::Held(w) = sim.ball {
                aim = None;
                if sim.resume == Some(w) {
                    // The play goes on: the loose ball no longer ends it.
                    resumed = true;
                    sim.loose = None;
                } else {
                    if let Some(ps) = pass.as_mut() {
                        ps.broken = true;
                    }
                    option_live = false;
                    handoff_done = true;
                }
            }
            sim.record_frame();
            if super::sim::TRACE.load(std::sync::atomic::Ordering::Relaxed) && ((sim.t * 10.0).round() as i64) % 5 == 0
            {
                sim.trace();
            }
            continue;
        }
        let carrier = sim.carrier();
        let qb_has =
            carrier == Some(qb) && pass.as_ref().is_some_and(|p| p.thrown.is_none() && !p.scramble && !p.broken);
        let in_air = matches!(sim.ball, Ball::Air { .. });
        sim.update_blocks(if qb_has { Some(qb) } else { None }, carrier);

        // ---- screen: the line lets the rush through and leaks out in front of the back
        if let (Some(r), Some(ps)) = (sim.screen, pass.as_ref())
            && ps.thrown.is_none()
            && t >= sim.screen_from
        {
            let to = match &sim.agents[r].job {
                Job::Route { pts, .. } => pts.last().map_or(sim.agents[r].pos.y, |p| p.y),
                _ => sim.agents[r].pos.y,
            };
            let side = if to >= by { 1.0 } else { -1.0 };
            for i in 0..off_n {
                let a = &sim.agents[i];
                let inside = matches!(a.label, "LG" | "C" | "RG");
                let playside_tackle = matches!(a.label, "LT" | "RT") && (a.pos.y - by) * side > 0.0;
                if !(inside || playside_tackle) || !matches!(a.job, Job::PassBlock { .. }) {
                    continue;
                }
                if let Some(k) = sim.eng.iter().position(|e| !e.over && (e.blocker == i || e.helper == Some(i))) {
                    sim.release(k);
                }
                sim.agents[i].job = Job::Escort;
            }
        }

        // An RPO's line blocks inside its book's limit until the ball is
        // handed off, and stays there once the quarterback pulls it until
        // he throws (engine gaps lane EG5, minor bug 406): the rule every
        // RPO line is taught. It used to run-block as on any run, climbing
        // to the second level, and a third of RPO throws drew the flag
        // (real NFL 2.8%, FTN and nflverse 2022-24).
        let rpo_hold = matches!(s.call.kind, PlayKind::Rpo(..))
            && (!handoff_done || pass.as_ref().is_some_and(|p| p.thrown.is_none()));
        let edge = los + s.tac.downfield - RPO_MARGIN;
        // Its blocks stop there too (`Sim::update_blocks`).
        sim.hold_edge = if rpo_hold { Some(edge) } else { None };
        // Combination blocks: the man with a linebacker to climb to leaves
        // the double team once the down lineman is controlled, when his
        // linebacker comes downhill at it, or after a second at most
        // (fix list S6.1; proposed, not confirmed). On an RPO he waits.
        for i in 0..off_n {
            let Some(lb) = sim.agents[i].climb else { continue };
            if rpo_hold && is_line(sim.agents[i].label) {
                continue;
            }
            let Some(k) = sim.agents[i].engaged else { continue };
            let e = &sim.eng[k];
            if e.over {
                sim.agents[i].climb = None;
                continue;
            }
            if e.helper.is_none() {
                continue;
            }
            if !sim.agents[lb].up(t) || sim.agents[lb].engaged.is_some() {
                // His linebacker is taken: he stays on the double team.
                sim.agents[i].climb = None;
                continue;
            }
            let held = t - e.start;
            let lbp = sim.agents[lb].pos;
            let downhill = (lbp.x - los) * sim.goal < 2.0 || lbp.dist(sim.agents[i].pos) < 2.5;
            if (e.w < -0.15 && held > 0.35) || held > 1.0 || downhill {
                sim.leave_double(k, i);
                sim.agents[i].climb = None;
                sim.agents[i].job = Job::RunBlock { target: Some(lb), pull: false };
            }
        }
        if pass.is_some() {
            late_help(&mut sim, off_n);
        }
        // ---- offense
        for i in 0..off_n {
            if !sim.agents[i].up(t) || sim.agents[i].engaged.is_some() {
                continue;
            }
            // The target adjusts to the ball in the air: he works to the spot
            // and times his arrival with it.
            if let Ball::Air { to, arrive, target: Some(tg), .. } = sim.ball
                && tg == i
                && t >= sim.agents[i].ball_react
            {
                // A ball sailing out of bounds he chases only to the line:
                // his feet stay in, and he reaches for what he can.
                let to = feet_in(to);
                let me = sim.agents[i].pos;
                let d = me.dist(to);
                let left = (arrive - t).max(DT);
                let speed = (d / left).min(sim.agents[i].vmax * FIELD_PACE);
                // The heading from the same distance (`toward`).
                let want = toward(me, to, d).scale(speed);
                let want = inside_lines(&sim.agents[i], want, 0.3);
                sim.steer(i, want);
                continue;
            }
            // A route is run in place: its waypoints are not copied each tick.
            if matches!(sim.agents[i].job, Job::Route { .. }) {
                run_route(&mut sim, i, &pass, qb, s);
                continue;
            }
            let job = sim.agents[i].job.clone();
            match job {
                // Once the ball is out he pulls up: he used to coast at his
                // release speed through the whole flight, out of the stadium
                // from a rollout near the sideline.
                Job::Passer => {
                    if pass.as_ref().is_some_and(|p| p.thrown.is_some()) {
                        sim.steer(i, V2::default());
                    }
                }
                Job::Carrier => {}
                Job::Fake { to } => {
                    if handoff_done {
                        // Carry out the fake away from the run.
                        let away = v2(los - 5.0, by - 4.0 * s.call.dir);
                        sim.go_to(i, away, 0.5);
                    } else {
                        sim.go_to(i, to, 0.8);
                    }
                }
                Job::Handoff { mesh, at, aim: hole } if sim.fake == Some(i) => {
                    // The play fake (scheme-fit item 3): he takes the mesh as
                    // he would a handoff and carries out the fake into the
                    // line's run action, then takes his job in the pass (his
                    // block, or his release from where the fake left him).
                    let me = sim.agents[i].pos;
                    let d = me.dist(mesh);
                    // Protection before the fake (real backs are coached to
                    // drop the fake only when somebody is coming): in the
                    // protection, he blocks a free rusher who comes into him
                    // on his path, and from the mesh on his own man if that
                    // man comes and he sees him (`picks_up`). He used to fake
                    // and release whatever came.
                    let fk = pass.as_ref().and_then(|p| p.fake.as_ref());
                    let in_pro = fk.is_some_and(|fk| matches!(fk.route, Route::Block | Route::CheckRelease));
                    let free = |sim: &Sim, k: usize| {
                        let a = &sim.agents[k];
                        a.up(t) && a.engaged.is_none() && matches!(a.job, Job::Rush { .. })
                    };
                    let fill = if in_pro {
                        (off_n..sim.agents.len())
                            .find(|&k| free(&sim, k) && sim.agents[k].pos.dist(me) < PA_FILL)
                            .or(fk.and_then(|fk| fk.man).filter(|&k| t >= at && free(&sim, k) && picks_up(&sim, i, k)))
                    } else {
                        None
                    };
                    if in_pro && fk.and_then(|fk| fk.man).is_some_and(|k| t >= at && free(&sim, k)) {
                        note_eyes(&mut sim, i);
                    }
                    if let Some(k) = fill {
                        sim.agents[i].job = Job::PassBlock { target: Some(k) };
                    } else if t < at && d > 0.3 {
                        let speed = (d / (at - t).max(DT)).min(sim.agents[i].vmax * 0.7);
                        sim.steer(i, (mesh - me).norm().scale(speed));
                    } else if t < at + PA_CARRY {
                        sim.steer(i, (hole - me).norm().scale(sim.agents[i].vmax * 0.55));
                    } else {
                        let route = pass.as_ref().and_then(|p| p.fake.as_ref()).map_or(Route::Block, |fk| fk.route);
                        let mut job = route_job(&sim.agents[i], route, los, by, s.hurry);
                        // The back's screen off a fake comes back against
                        // the way he faked, so the flow has left it.
                        if route == Route::Screen
                            && let Some(fk) = pass.as_ref().and_then(|p| p.fake.as_ref())
                            && let Job::Route { pts, .. } = &mut job
                        {
                            let out = if fk.mesh.y < by { 1.0 } else { -1.0 };
                            let x = los - SCREEN_BACK;
                            *pts = vec![v2(x, by + 4.0 * out), v2(x, by + 7.0 * out)];
                        }
                        if let Job::Route { release_delay, .. } = &mut job {
                            *release_delay = 0.0;
                        }
                        sim.agents[i].job = job;
                    }
                }
                Job::Handoff { mesh, at, aim: hole } => {
                    // He times his path through the mesh and keeps moving.
                    let me = sim.agents[i].pos;
                    let d = me.dist(mesh);
                    // The jet man and the tail man arrive running; a back times
                    // the mesh.
                    let jet_man = Some(i) == motion_man && matches!(f.motion, Motion::Jet | Motion::Tail);
                    let cap = if jet_man { 1.0 } else { 0.7 };
                    if t < at && d > 0.3 {
                        let vm = sim.agents[i].vmax;
                        let speed = if jet_man && f.motion == Motion::Jet {
                            jet_pace(vm, t / at)
                        } else if jet_man {
                            vm
                        } else if s.call.kind == PlayKind::Run(RunConcept::Toss) {
                            (TOSS_CATCH * t / at).min(vm * 0.7).max((d / (at - t).max(DT)).min(3.0))
                        } else {
                            (d / (at - t).max(DT)).min(vm * cap)
                        };
                        sim.steer(i, (mesh - me).norm().scale(speed));
                    } else {
                        // Slow through the mesh (individual practice): his
                        // press to the line starts the flaw slower.
                        let slow = if jet_man { 0.0 } else { 0.012 * sim.craft_at(i, crate::craft::Craft::SlowMesh) };
                        sim.steer(
                            i,
                            (hole - me).norm().scale(if jet_man && f.motion == Motion::Jet {
                                jet_pace(sim.agents[i].vmax, 1.0)
                            } else {
                                sim.agents[i].vmax * if jet_man { 1.0 } else { 0.55 + slow }
                            }),
                        );
                    }
                    let near = if jet_man && f.motion == Motion::Jet { 0.7 } else { 1.3 };
                    if (t >= at || jet_man && t > 0.1) && d < near && !handoff_done {
                        handoff_done = true;
                        // The RPO read at the mesh: the quarterback pulls it
                        // and throws when the defender in conflict plays the
                        // run.
                        if let PlayKind::Rpo(_, ci) = s.call.kind {
                            let c = pass_concept(ci);
                            let reads = rpo_reads(&sim, c, &role_of, by);
                            if !reads.is_empty() && rpo_pull(&mut sim, qb) {
                                sim.agents[i].job = Job::RunBlock { target: None, pull: false };
                                res.passer = Some(sim.agents[qb].id);
                                sim.notes.rpo_pulled = true;
                                sim.designed_run = false;
                                let q = sim.agents[qb].pos;
                                pass = Some(Pass {
                                    reads,
                                    read: 0,
                                    read_since: t,
                                    drop_to: q,
                                    set_at: t + 0.15,
                                    thrown: None,
                                    target: None,
                                    pressured_at: None,
                                    hit: false,
                                    scramble: false,
                                    concept: c,
                                    hot: false,
                                    hot_men: 0,
                                    look_off: 0.0,
                                    commit: None,
                                    why: 0,
                                    batted: None,
                                    moving: false,
                                    jump_r: None,
                                    jump_ball: false,
                                    ball_h: 0.0,
                                    give_up: false,
                                    extend: None,
                                    out: false,
                                    bail: false,
                                    motion: false,
                                    motion_at: None,
                                    broken: false,
                                    fake: None,
                                    dodge: None,
                                    misread: [None; super::sim::MAX_AGENTS],
                                    hang: None,
                                    escape_until: 0.0,
                                    eyes_down: false,
                                    moves: 0,
                                    grab: None,
                                    why_urgent: false,
                                    rushers: 0,
                                    ftn: None,
                                    first: None,
                                });
                                sim.agents[qb].job = Job::Passer;
                                continue;
                            }
                        }
                        // Zone read: the quarterback reads the backside end.
                        let rc = match s.call.kind {
                            PlayKind::Run(rc) | PlayKind::Rpo(rc, _) => rc,
                            _ => RunConcept::InsideZone,
                        };
                        if rc == RunConcept::ZoneRead {
                            zone_read_keep = read_option(&mut sim, s, qb, off_n);
                        } else if sim.opt.is_some() {
                            zone_read_keep = super::option::keeps(&mut sim, s, qb);
                        }
                        if sim.read_key.is_some() || (zone_read_keep && s.call.ordered().is_some()) {
                            sim.read_at = t;
                        }
                        if zone_read_keep {
                            sim.lane_at = t;
                            sim.agents[qb].job = Job::Carrier;
                            sim.ball = Ball::Held(qb);
                            sim.progress = sim.agents[qb].pos.x;
                            sim.agents[i].job = Job::RunBlock { target: None, pull: false };
                            res.carrier = Some(sim.agents[qb].id);
                            // He keeps it at his own speed (the back's press
                            // to the line was his pace too, so a keep ran at
                            // 4.1 yards a second), bending outside the read
                            // key when the key is wider than his aim.
                            sim.press = 0.0;
                            let d = s.call.dir;
                            if let Some(o) = sim.opt.as_mut() {
                                // The option goes the same way: he attacks
                                // the next man out with the pitch outside
                                // him, or on the midline ducks in behind
                                // the block outside the man he read.
                                o.live = o.pitch.is_some();
                                aim = (!o.live).then(|| v2(los + 1.0, by + 2.2 * d));
                                continue;
                            }
                            let mut y = by - 6.0 * d;
                            if let Some(e) = sim.read_key {
                                let ey = sim.agents[e].pos.y - KEEP_OUTSIDE * d;
                                if ey * d < y * d {
                                    y = ey;
                                }
                            }
                            aim = Some(v2(los + 1.0, y));
                        } else {
                            sim.agents[i].job = Job::Carrier;
                            sim.ball = Ball::Held(i);
                            sim.progress = sim.agents[i].pos.x;
                            res.carrier = Some(sim.agents[i].id);
                            // A rare bad exchange (engine gaps item 7): the
                            // back's ball security and the quarterback's ball
                            // handling, each read against the level's typical
                            // starter. Real, about one handoff in 2,000 in the
                            // NFL (nflverse 2021-25: unforced fumbles are 11%
                            // of designed runs' fumbles, many of them the
                            // quarterback's own); it was one in 500. (Sizes
                            // proposed, not confirmed.)
                            use crate::positions::Position as P;
                            let typ = |p: P, a: Attr| super::synthetic::typical_starter(sim.level, p, a);
                            let fx = clamp(
                                1.0 + EXCHANGE_SLOPE
                                    * (0.65 * (typ(P::RB, Attr::BallSecurity) - sim.agents[i].a(Attr::BallSecurity))
                                        + 0.35
                                            * (typ(P::QB, Attr::BallHandling) - sim.agents[qb].a(Attr::BallHandling))),
                                0.4,
                                2.5,
                            );
                            if sim.rng.chance(EXCHANGE * fx) {
                                sim.fumble(i, super::sim::FumbleHow::Exchange);
                            }
                        }
                    }
                    // A missed mesh (a back split wide, as in an empty set
                    // checked to a run): the quarterback tucks it and runs.
                    if !handoff_done && t >= at + 0.4 && matches!(sim.ball, Ball::Held(c) if c == qb) {
                        handoff_done = true;
                        sim.agents[qb].job = Job::Carrier;
                        sim.progress = sim.agents[qb].pos.x;
                        res.carrier = Some(sim.agents[qb].id);
                        sim.agents[i].job = Job::RunBlock { target: None, pull: false };
                    }
                }
                Job::Route { .. } => run_route(&mut sim, i, &pass, qb, s),
                Job::PitchMan => {
                    // He keeps his pitch relationship: about four yards
                    // outside the quarterback and a yard and a half behind.
                    // On the last play's laterals (engine gaps item 16) the
                    // men trail the ball for the pitch instead, three yards
                    // behind it and to either side.
                    let spot = match sim.ball {
                        Ball::Held(c) if s.call.laterals && c != i => {
                            let b = sim.agents[c].pos;
                            v2(b.x - LAT_TRAIL * sim.goal, b.y + if i % 2 == 0 { LAT_SIDE } else { -LAT_SIDE })
                        }
                        _ => {
                            let q = sim.agents[qb].pos;
                            if sim.opt.is_some() {
                                super::option::trail_spot(&sim, qb, s.call.dir)
                            } else if s.call.ordered() == Some(super::option::Order::Pitch) {
                                super::option::pitch_lead(&sim, qb, s.call.dir)
                            } else {
                                v2(q.x - 1.5, q.y + 4.5 * s.call.dir)
                            }
                        }
                    };
                    sim.go_to(i, spot, 1.0);
                }
                Job::PassBlock { target } => {
                    let q = sim.agents[qb].pos;
                    match target.filter(|&d| sim.blockable(d) && sim.agents[d].engaged.is_none()) {
                        Some(d) => {
                            // He sets between the rusher and the quarterback and
                            // mirrors him (kick slide), matching his speed. He
                            // lets the rusher come to him, never a step past
                            // his own line (`PASS_SET`): he used to walk up to
                            // meet a blitzer from depth, and a pass thrown
                            // past the line found a lineman two yards
                            // downfield on one dropback in seven (EG5, minor
                            // bug 406).
                            let dp = sim.agents[d].pos;
                            let dv = sim.agents[d].vel;
                            let me = sim.agents[i].pos;
                            // The vertical set (realism audit item 3, the
                            // four-man rush): against a man coming round the
                            // edge a lineman kicks back to his set point on
                            // the line from the rusher to the launch point
                            // and lets him come (`set_spot`).
                            let arc = matches!(sim.agents[d].job, Job::Rush { contain, .. } if contain != 0.0);
                            // The run-action set on a play fake: against a
                            // man still playing the run he is shown
                            // (`fooled_until`) the lineman meets him at the
                            // line, `SHOW_SET` off him toward the passer, as
                            // a real line shows the run with a firm set, and
                            // takes his vertical set only once the man reads
                            // the pass. He used to kick back to his set point
                            // while the end played the run at the line, so a
                            // bitten end was never met and stood unblocked
                            // beside the mesh when he read the pass.
                            let shows = pass.as_ref().is_some_and(|p| p.fake.is_some() && p.concept.drop != Drop::Boot)
                                && t < sim.agents[d].fooled_until;
                            if arc
                                && !shows
                                && is_line(sim.agents[i].label)
                                && let Some(p) = pass.as_ref()
                                && let Some(spot) = set_spot(los, p.drop_to, dp)
                            {
                                let gap = spot - me;
                                let pace = SET_PACE * sim.agents[i].vmax;
                                sim.steer(i, gap.norm().scale(pace.min(3.0 * gap.len())));
                                if sq_lt(me.dist_sq(dp), 1.5) && sim.can_square(i, d, q) {
                                    sim.engage(i, d, true);
                                }
                                continue;
                            }
                            let spot = dp + (q - dp).norm().scale(if shows { SHOW_SET } else { 1.0 }) + dv.scale(0.15);
                            let set = los - PASS_SET;
                            let spot = v2(spot.x.min(set), spot.y);
                            let want = dv.scale(0.8) + (spot - me).scale(3.0);
                            sim.steer(i, hold_at(want, me.x, set, sim.agents[i].brake()));
                            // (On the square, `sq_lt`: the same answer.)
                            if sq_lt(me.dist_sq(dp), 1.5) && sim.can_square(i, d, q) {
                                sim.engage(i, d, true);
                            }
                        }
                        None => {
                            // Find the most dangerous free rusher near him, or help.
                            // The same tests on the squares (`sq_lt`) and the
                            // same pick as `min_by` on the distance to the
                            // quarterback (`Nearest`; world speed lane).
                            // A man a teammate is on his way to is not free
                            // (realism audit item 3, the four-man rush): the
                            // spare guard went after the end while his
                            // tackle set back for him, and left the inside.
                            // The plan's star is the exception: the spare
                            // slides to him (A8). A man who beat his blocker
                            // is free again.
                            let me = sim.agents[i].pos;
                            let star = sim.help_on;
                            let boot_line = is_line(sim.agents[i].label)
                                && pass.as_ref().is_some_and(|p| p.fake.is_some() && p.concept.drop == Drop::Boot);
                            let spoken = |d: usize| {
                                Some(d) != star
                                    && (0..off_n).any(|o| {
                                        o != i
                                            && sim.agents[o].up(t)
                                            && sim.agents[o].engaged.is_none()
                                            && matches!(sim.agents[o].job, Job::PassBlock { target: Some(x) } if x == d)
                                            && sim.agents[o].beat_by != Some(d)
                                    })
                            };
                            let mut near = Nearest::default();
                            for d in off_n..sim.agents.len() {
                                let a = &sim.agents[d];
                                if sim.blockable(d)
                                    && matches!(a.job, Job::Rush { .. })
                                    && a.engaged.is_none()
                                    && sq_lt(a.pos.dist_sq(me), 4.5)
                                    && sim.can_square(i, d, q)
                                    && !spoken(d)
                                {
                                    near.offer(d, a.pos.dist_sq(q));
                                }
                            }
                            let threat = near.get();
                            if let Some(d) = threat {
                                sim.agents[i].job = Job::PassBlock { target: Some(d) };
                            } else {
                                // Help a teammate's block: the rusher the plan
                                // slides to (A8) from farther and before
                                // anyone else, then a block the rusher is
                                // winning (`LATE_HELP`), then the nearest,
                                // inside `HELP_REACH` (realism audit item 3,
                                // the four-man rush).
                                let help = sim
                                    .eng
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, e)| !e.over && e.pass && e.helper.is_none())
                                    .filter(|(_, e)| sim.blockable(e.defender))
                                    // On the boot the line shows the run
                                    // away from the roll: a lineman with no
                                    // man of his own climbs to the second
                                    // level as the run would (`line_work`)
                                    // and helps only on the plan's star or a
                                    // block the rusher is winning (engine
                                    // gaps item 24).
                                    .filter(|(_, e)| !(boot_line && Some(e.defender) != star && e.w <= LATE_HELP))
                                    // Out of reach on the square (`sq_lt`)
                                    // he is dropped without the root; the
                                    // others keep the distance `dist` gives.
                                    .filter_map(|(k, e)| {
                                        let on_star = Some(e.defender) == star;
                                        let sq = sim.agents[e.defender].pos.dist_sq(me);
                                        if sq_lt(sq, if on_star { 4.5 } else { HELP_REACH }) {
                                            Some((k, sq.sqrt(), on_star, e.w > LATE_HELP))
                                        } else {
                                            None
                                        }
                                    })
                                    .min_by(|a, b| b.2.cmp(&a.2).then(b.3.cmp(&a.3)).then(a.1.same_cmp(&b.1)))
                                    .map(|(k, d, _, _)| (k, d));
                                if let Some((k, d)) = help {
                                    if d < 1.4 {
                                        let def = sim.eng[k].defender;
                                        sim.engage(i, def, true);
                                    } else {
                                        let dp = sim.agents[sim.eng[k].defender].pos;
                                        sim.go_to(i, dp, 0.8);
                                    }
                                } else if let Some(spot) = is_line(sim.agents[i].label)
                                    .then(|| line_work(&sim, i, pass.as_ref(), off_n, los, by, t))
                                    .flatten()
                                {
                                    // He shows the run on a play fake, short
                                    // of his book's limit by his own feel
                                    // for it (`line_work`).
                                    let stop = edge + sim.hold_slip[i];
                                    let gap = v2(spot.x.min(stop), spot.y) - me;
                                    let pace = sim.agents[i].vmax * SHOW_PACE;
                                    let want = if gap.len() > 0.6 { gap.norm().scale(pace) } else { gap.scale(3.0) };
                                    sim.steer(i, hold_at(want, me.x, stop, sim.agents[i].brake()));
                                } else {
                                    let hold = v2(los - 1.5, me.y);
                                    sim.go_to(i, hold, 0.5);
                                }
                            }
                        }
                    }
                }
                Job::RunBlock { target, pull } => {
                    let c = sim.carrier();
                    let lead = if sim.agents[i].label == "WR" {
                        screen_lead(&sim, pass.as_ref(), s, i, &role_of)
                    } else {
                        None
                    };
                    let combo = sim.agents[i].climb.is_some();
                    // On a run with a bubble tagged on it he was given his
                    // man for the run: while the ball may still go outside
                    // he takes the man who would be on the catch first.
                    let target = match lead {
                        Some((r, p)) if run_play => most_dangerous(&sim, off_n, i, r, p).or(target),
                        _ => target,
                    };
                    match target.filter(|&d| sim.blockable(d) && (sim.agents[d].engaged.is_none() || combo)) {
                        Some(d) => {
                            let dp = sim.agents[d].pos;
                            // Get between him and the ball.
                            let ball = c.map(|c| sim.agents[c].pos).unwrap_or(v2(los - 3.0, by));
                            // On a receiver's screen the ball is on its way
                            // outside: he keeps his man off the catch.
                            let ball = lead.map_or(ball, |(_, p)| p);
                            // Climbing to a man on the move he takes an angle
                            // to where he will be, as a pursuer does (he ran
                            // at where the man was, and a third of the
                            // linebackers he was sent to were never blocked;
                            // proposed, not confirmed).
                            let ahead = if (dp.x - los).abs() >= 2.0 {
                                (sim.agents[i].pos.dist(dp) / sim.agents[i].vmax.max(1.0)).min(0.8)
                            } else {
                                0.25
                            };
                            let spot = dp + (ball - dp).norm().scale(0.8) + sim.agents[d].vel.scale(ahead);
                            let lead = if pull { 1.0 } else { 0.95 };
                            // A moving target: run at him, matching his speed when close.
                            let me = sim.agents[i].pos;
                            let gap = spot - me;
                            let lead = (lead * (1.0 + EFFORT_TO_BLOCK * sim.effort(i))).min(1.0);
                            let vm = sim.agents[i].vmax * lead;
                            let want =
                                if gap.len() > 1.5 { gap.norm().scale(vm) } else { sim.agents[d].vel + gap.scale(3.0) };
                            let want = if rpo_hold && is_line(sim.agents[i].label) {
                                hold_at(want, me.x, edge + sim.hold_slip[i], sim.agents[i].brake())
                            } else {
                                want
                            };
                            sim.steer(i, want);
                            // At the line the hands are already close: he fires
                            // out and gets his hands on a lineman at once.
                            let reach = if (dp.x - los).abs() < 2.0 && matches!(sim.agents[d].label, "DE" | "DT" | "NT")
                            {
                                1.6
                            } else {
                                1.2
                            };
                            // From `me` on the square (`sq_lt`): the steer
                            // set his velocity, not his spot, so it is the
                            // same distance and the same answer.
                            let there = sq_lt(me.dist_sq(dp), reach) || sim.closest(i, d) < reach;
                            if there && run_play && super::option::cut(&mut sim, i, d) {
                                continue;
                            }
                            if there && sim.lands_block(i, d, ball) {
                                sim.engage(i, d, false);
                                // A double team already full: he goes on to
                                // his linebacker.
                                let next =
                                    if sim.agents[i].engaged.is_none() { sim.agents[i].climb.take() } else { None };
                                sim.agents[i].job = Job::RunBlock { target: next, pull: false };
                            }
                        }
                        None => {
                            // Climb to the nearest unblocked defender ahead of the ball.
                            let me = sim.agents[i].pos;
                            let ballx = c.map(|c| sim.agents[c].pos.x).unwrap_or(los);
                            // Before 0.3 s he goes ahead whoever is near, so
                            // nobody is looked for. Then ahead of the ball
                            // first, the distance on the square (`sq_lt`) and
                            // the same pick as `min_by` (`Nearest`): pure
                            // tests, the same man (world speed lane).
                            let near = if let Some((r, p)) = lead {
                                most_dangerous(&sim, off_n, i, r, p)
                            } else if t > 0.3 {
                                let mut near = Nearest::default();
                                for d in off_n..sim.agents.len() {
                                    let a = &sim.agents[d];
                                    // An RPO's lineman held at the limit looks
                                    // ahead only: his linebacker, whom he takes
                                    // the moment the ball is handed off. He
                                    // used to look no further than 1.5 yards
                                    // past the limit, so with the linebackers
                                    // still off the line the nearest free man
                                    // was the unblocked end behind him, and the
                                    // center turned round and ran back at him.
                                    let ahead = !(rpo_hold && is_line(sim.agents[i].label)) || a.pos.x > me.x;
                                    if sim.blockable(d)
                                        && a.engaged.is_none()
                                        && a.pos.x > ballx - 1.0
                                        && ahead
                                        && Some(d) != sim.read_key
                                        && sim.opt.as_ref().is_none_or(|o| !o.live || Some(d) != o.second)
                                        && (handoff_done || Some(d) != sim.rpo_key)
                                    {
                                        let sq = a.pos.dist_sq(me);
                                        if sq_lt(sq, 6.0) {
                                            near.offer(d, sq);
                                        }
                                    }
                                }
                                near.get()
                            } else {
                                None
                            };
                            match near {
                                Some(d) if t > 0.3 || lead.is_some() => {
                                    sim.agents[i].job = Job::RunBlock { target: Some(d), pull: false }
                                }
                                _ => {
                                    let ahead = v2(me.x + 1.0, me.y);
                                    let ahead = if rpo_hold && is_line(sim.agents[i].label) {
                                        v2(ahead.x.min(edge + sim.hold_slip[i]), ahead.y)
                                    } else {
                                        ahead
                                    };
                                    sim.go_to(i, ahead, 0.5);
                                }
                            }
                        }
                    }
                }
                Job::Escort => escort(&mut sim, i),
                Job::Pursue => {
                    if let Some(c) = sim.carrier() {
                        sim.pursue(i, c);
                    }
                }
                _ => {}
            }
        }

        // ---- quarterback on a pass play
        if let Some(ps) = pass.as_mut()
            && ps.thrown.is_none()
            && !ps.scramble
            && !ps.broken
            && sim.carrier() == Some(qb)
            && !sim.dead
            && s.drill != Drill::PassRush
        {
            if let Some(th) = quarterback(&mut sim, ps, qb, s, center) {
                // A lineman too far downfield when a pass crosses the line:
                // the flag, when the crew sees it (engine gaps lane EG5, item
                // 26, minor bug 406). Every level's rule lets a lineman who met
                // a man at the line drive him back past the limit while he
                // stays locked on him; one who released downfield, or climbed
                // off his man to the second level, is past it. On every pass,
                // not only an RPO's (bug 406: every lineman still driving a
                // defensive lineman on an RPO throw was flagged).
                if th.0.x > los {
                    // Locked on a man he took on inside the limit: a block
                    // begun there may carry him past it; a man he climbed to
                    // downfield doesn't count.
                    let locked = |k: usize| {
                        sim.agents[k].engaged.is_some_and(|e| {
                            let x = &sim.eng[e];
                            !x.over && x.at - los <= s.tac.downfield
                        })
                    };
                    // The man farthest past it is the one the crew sees.
                    let far = (0..off_n)
                        .filter(|&k| {
                            is_line(sim.agents[k].label) && sim.agents[k].pos.x - los > s.tac.downfield && !locked(k)
                        })
                        .max_by(|&a, &b| sim.agents[a].pos.x.same_cmp(&sim.agents[b].pos.x));
                    if !run_play {
                        for k in 0..off_n {
                            if is_line(sim.agents[k].label) && sim.agents[k].pos.x - los > s.tac.downfield && locked(k)
                            {
                                ineligible_count(19);
                            }
                            if let Some(e) = sim.agents[k].engaged
                                && sim.eng[e].pass
                                && !sim.eng[e].over
                                && sim.eng[e].w < -1.38
                            {
                                ineligible_count(20);
                            }
                        }
                    }
                    if TRACE.load(std::sync::atomic::Ordering::Relaxed) {
                        for k in 0..off_n {
                            if is_line(sim.agents[k].label) {
                                let a = &sim.agents[k];
                                println!(
                                    "IDF {} x {:.2} stop {:.2} job {:?} engaged {} rpo_hold {}",
                                    a.label,
                                    a.pos.x - los,
                                    edge + sim.hold_slip[k] - los,
                                    a.job,
                                    a.engaged.is_some(),
                                    rpo_hold
                                );
                            }
                        }
                    }
                    if let Some(k) = far {
                        // Debug counts (`INELIGIBLE`): his job, then on a
                        // dropback the passer near the line and a late throw.
                        let a = &sim.agents[k];
                        let kind = match (&a.job, a.engaged) {
                            (_, Some(_)) => 3,
                            (Job::RunBlock { .. }, _) => 0,
                            (Job::PassBlock { target: Some(_) }, _) => 1,
                            (Job::PassBlock { target: None }, _) => 2,
                            (Job::Escort, _) => 4,
                            _ => 5,
                        };
                        ineligible_count(kind);
                        // Finer split (debug): on dropbacks 10-14, on RPOs 15-17.
                        let past = a.pos.x - los - s.tac.downfield;
                        match (run_play, a.engaged) {
                            (false, Some(e)) => {
                                let x = &sim.eng[e];
                                ineligible_count(if x.over {
                                    12
                                } else if x.pass {
                                    10
                                } else {
                                    11
                                });
                                if x.pass && x.helper == Some(k) {
                                    ineligible_count(13);
                                }
                                if x.pass && !x.over {
                                    let at = x.at - los;
                                    ineligible_count(if at > 2.0 { 22 } else { 21 });
                                    let dd = x.defender;
                                    if !matches!(sim.agents[dd].job, Job::Rush { .. }) {
                                        ineligible_count(23);
                                    }
                                    if t - x.start < 0.3 {
                                        ineligible_count(24);
                                    }
                                    if !sim.agents[dd].pos_is_line() {
                                        ineligible_count(25);
                                    }
                                    if a.pos.x - los > 3.0 {
                                        ineligible_count(26);
                                    }
                                    if sim.agents[qb].pos.x > los - 1.0 {
                                        ineligible_count(27);
                                    }
                                }
                            }
                            (false, None) => ineligible_count(14),
                            (true, Some(_)) => ineligible_count(15),
                            (true, None) => ineligible_count(16),
                        }
                        if past > 1.0 {
                            ineligible_count(if run_play { 17 } else { 18 });
                        }
                        if !run_play {
                            ineligible_count(6);
                            if sim.agents[qb].pos.x > los - 2.5 {
                                ineligible_count(7);
                            }
                            if t > 3.5 {
                                ineligible_count(8);
                            }
                            if ps.extend.is_some() {
                                ineligible_count(9);
                            }
                        }
                    }
                    // The flag: the crew sees a man plainly past the limit
                    // (`IDF_CLEAR`: a step past it is hard to judge from the
                    // umpire's spot). A lineman's Football IQ shows in where
                    // he stops (`RPO_IQ`), not in the crew's eyes.
                    if let Some(k) = far
                        && sim.rng.chance({
                            let past = sim.agents[k].pos.x - los - s.tac.downfield;
                            IDF_SEEN * clamp(past / IDF_CLEAR, 0.0, 1.0)
                        })
                    {
                        let (id, at) = (sim.agents[k].id, sim.agents[k].pos.x);
                        sim.notes.fouls.push(Foul { kind: FoulKind::IneligibleDownfield, side: 0, player: id, at });
                    }
                }
                throw_info = Some(th);
                throw_start = Some(t);
                thrown_from = sim.agents[qb].pos.x;
            }
            if ps.scramble {
                res.result = Result::Scramble;
                res.carrier = Some(sim.agents[qb].id);
                sim.agents[qb].job = Job::Carrier;
                aim = None;
            }
        }

        // Who does what on a pass, as it starts.
        if s.routes && pass.is_some() && sim.notes.pass_jobs.is_empty() {
            sim.notes.pass_jobs = sim
                .agents
                .iter()
                .filter_map(|a| {
                    let job = match &a.job {
                        Job::Route { name, .. } => *name,
                        Job::Man { .. } => "man",
                        Job::Zone { deep: true, .. } => "deep",
                        Job::Zone { .. } => "under",
                        Job::Rush { .. } => "rush",
                        _ => return None,
                    };
                    Some((a.id, job))
                })
                .collect();
        }

        // The routes, until the ball comes out or the passer gives up on
        // throwing it.
        if s.routes
            && pass.is_some()
            && (throw_start == Some(t) || (throw_start.is_none() && matches!(sim.agents[qb].job, Job::Passer)))
        {
            watch_routes(&sim, off_n, los, t, &mut routes);
        }

        // ---- the option pitch: the quarterback reads the man on the edge
        let veer = sim.opt.as_ref().is_some_and(|o| o.live);
        if (option_live || veer)
            && let Some(pm) = pitch_man
            && sim.carrier() == Some(qb)
            && !sim.dead
            && t > 0.4
        {
            let read = if veer {
                super::option::pitch_read(&mut sim, s, qb, off_n)
            } else {
                option_pitch(&mut sim, s, qb, pm, off_n)
            };
            if let Some(o) = sim.opt.as_mut().filter(|_| read.is_some()) {
                o.live = false;
                o.pitched_at = if read == Some(true) { t } else { 0.0 };
            }
            match read {
                Some(true) => {
                    option_live = false;
                    sim.agents[qb].job = Job::RunBlock { target: None, pull: false };
                    sim.agents[pm].job = Job::Carrier;
                    sim.ball = Ball::Held(pm);
                    sim.progress = sim.agents[pm].pos.x;
                    res.carrier = Some(sim.agents[pm].id);
                    aim = None;
                    sim.notes.pitched = true;
                    // A pitch on the ground is a live ball.
                    let carry = sim.agents[pm].a(Attr::Catching);
                    if sim.rng.chance(0.012 * (1.6 - carry / 100.0)) {
                        sim.fumble(pm, super::sim::FumbleHow::Pitch);
                    }
                }
                Some(false) => option_live = false,
                None => {}
            }
        }

        // ---- defense
        for i in off_n..sim.agents.len() {
            if !sim.agents[i].up(t) || sim.agents[i].engaged.is_some() {
                continue;
            }
            defend(&mut sim, i, s, qb, &pass, &trail, in_air);
        }

        // ---- ball carrier
        if let Some(c) = sim.carrier()
            && matches!(sim.agents[c].job, Job::Carrier)
        {
            let mut a = if (sim.agents[c].pos.x - los) * sim.goal < -0.3 || t < 0.9 { aim } else { None };
            if let (Some(h), Some(g)) = (a, lead_puller) {
                // Patience: he doesn't pass the puller on the way to the
                // hole; he stays on his inside hip until the block is made.
                let gp = sim.agents[g].pos;
                let short = (h.y - gp.y) * s.call.dir > 1.0;
                let led = (gp.y - sim.agents[c].pos.y) * s.call.dir > 0.0;
                if sim.agents[g].up(t) && sim.agents[g].engaged.is_none() && short && led {
                    a = Some(v2(gp.x - sim.goal * 1.0, gp.y - s.call.dir * 0.8));
                }
            }
            if let ClockRun::Down(line) = sim.clock_run
                && sim.agents[c].side == 0
                && sim.carrier_side == 0
                && sim.agents[c].pos.x >= line + 1.0
            {
                // Past the line that wins the game: he goes down short of
                // the goal line rather than score and give the ball back.
                let me = sim.agents[c].pos;
                sim.progress = sim.progress.max(me.x);
                sim.dead = true;
                sim.ball = Ball::Dead(me);
            } else if s.call.laterals && sim.agents[c].side == 0 && lateral(&mut sim, c) {
                // The ball went back to a teammate, or is on the ground.
            } else if c == qb && sim.opt.as_ref().is_some_and(|o| o.live) {
                super::option::attack(&mut sim, qb);
            } else if c == qb && option_live && s.call.ordered() == Some(super::option::Order::Pitch) {
                super::option::string_out(&mut sim, qb, s.call.dir);
            } else if c == qb && follow && t < FOLLOW_STEP {
                // The follow from under center: he opens up and gets behind
                // the fullback before he turns up.
                let to = v2(los - 3.2 * sim.goal, by + 1.4 * s.call.dir) - sim.agents[qb].pos;
                let vm = sim.agents[qb].vmax * 0.6;
                sim.steer(qb, to.norm().scale(vm));
            } else if s.hurry && sim.agents[c].side == 0 {
                hurry_run(&mut sim, c);
            } else if a.is_some() && s.call.kind == PlayKind::Run(RunConcept::JetSweep) {
                let (me, dir) = (sim.agents[c].pos, s.call.dir);
                let edge = |out: f64| clamp(by + out * dir, 3.0, super::geom::width() - 3.0);
                let free =
                    |d: &super::sim::Agent| d.side == 1 && d.up(t) && d.engaged.is_none() && d.pos.dist(me) < JET_FREE;
                if (me.y - by) * dir < JET_TURN && !sim.agents.iter().any(free) {
                    let to = v2(los - JET_DEEP, edge(JET_TURN + 3.0)) - me;
                    let pace = sim.press;
                    sim.steer(c, to.norm().scale(pace));
                } else {
                    sim.press = JET_UP * sim.agents[c].vmax;
                    sim.run_carrier(c, Some(v2(los + 1.0, edge(JET_TURN + 5.0))));
                }
            } else {
                sim.run_carrier(c, a);
            }
            // Where and when he crossed the line on a designed run.
            if aim.is_some()
                && pass.is_none()
                && sim.notes.tend.cross.is_none()
                && (sim.agents[c].pos.x - los) * sim.goal >= 0.0
            {
                sim.notes.tend.cross = Some((sim.agents[c].pos.y - sim.mood.snap_y, t));
            }
            // A quarterback slides rather than take a hit he doesn't need,
            // but not on the last play's laterals, where going down ends
            // the game: a lateral back to him after a catch kept the catch
            // as a scramble, dead where he stood even as he pitched it
            // (minor bug 423).
            if pass.as_ref().is_some_and(|p| !p.broken) && c == qb && !s.call.laterals && slide(&mut sim, c, s) {
                res.result = Result::Scramble;
            }
        }

        sim.advance();
        // The block that sprang the run (developer's loop DL12): pure reads.
        sim.spring_watch();

        // ---- the ball in the air
        if let Ball::Air { to, arrive, target, release, from, .. } = sim.ball
            && t + 1e-9 >= arrive
        {
            let mut tgt = target.unwrap_or(qb);
            let batted = pass.as_ref().and_then(|ps| ps.batted);
            let outcome = match batted {
                // Batted at the line: knocked down, or now and then caught by
                // the man who tipped it.
                Some((d, _)) => {
                    let sep = (off_n..sim.agents.len())
                        .map(|k| sim.agents[k].pos.dist(sim.agents[tgt].pos))
                        .fold(f64::INFINITY, f64::min);
                    if sim.rng.chance(0.04 * sim.agents[d].a(Attr::Catching) / 50.0) {
                        Catch::Intercepted(d, sep)
                    } else {
                        Catch::Incomplete { drop: false, pbu: Some(sim.agents[d].id), sep }
                    }
                }
                None if s.call.hail => {
                    let (c, who) = crowd_ball(&mut sim, tgt, to);
                    tgt = who;
                    c
                }
                None => {
                    let touch = sim.agents[qb].a(Attr::Touch);
                    let high = pass.as_ref().map_or(0.0, |ps| ps.ball_h);
                    catch_point(&mut sim, tgt, to, from, release, touch, s, &trail, high)
                }
            };
            res.target = Some(sim.agents[tgt].id);
            res.defender = charged(&sim, off_n, tgt, to, los).map(|k| sim.agents[k].id);
            // Two spots. The ball's: where it came down, or for a ball batted
            // at the line where it was going. The target's: where the man it
            // was meant for stood as it came down, caught or not, which is
            // where the scorers and nflverse put a throw's air yards and its
            // side of the field (`throw_y`). A miss
            // along the line moves the first and not the second, so a deep
            // ball sailed out the back of the end zone landed past the field
            // while its man was inside it. A ball thrown away or batted has
            // no man at the ball, so its air yards are the ball's.
            let meant = batted.map_or(to, |b| b.1);
            let caught_at = if target.is_some() && batted.is_none() { sim.agents[tgt].pos } else { meant };
            catch_x = caught_at.x;
            res.air_yards = caught_at.x - los;
            res.ball_air = meant.x - los;
            res.throw_y = Some((sim.mood.snap_y as f32, caught_at.y as f32));
            if let Job::Route { name, .. } = sim.agents[tgt].job {
                res.route = name;
            }
            match outcome {
                Catch::Complete(sep) => {
                    res.result = Result::Complete;
                    res.separation = sep;
                    sim.caught = sim.t;
                    sim.ball = Ball::Held(tgt);
                    sim.agents[tgt].job = Job::Carrier;
                    res.carrier = Some(sim.agents[tgt].id);
                    for k in 0..off_n {
                        if k != tgt && sim.agents[k].engaged.is_none() {
                            // The last play's laterals: the backs and the
                            // receivers trail the ball for the pitch.
                            let trail = s.call.laterals && role_of[k].is_some_and(|r| !r.is_line() && r != ORole::QB);
                            sim.agents[k].job = if trail { Job::PitchMan } else { Job::Escort };
                        }
                    }
                    for k in off_n..sim.agents.len() {
                        sim.agents[k].job = Job::Pursue;
                    }
                    sim.progress = to.x;
                    // A catch at the sideline or the end line needs his feet
                    // in (topic 5).
                    if to.y < 0.6 || to.y > width() - 0.6 || to.x > end_line() - 0.6 {
                        let feet = s.rules.feet_inbounds as f64;
                        let aw = 0.6 * sim.agents[tgt].a(Attr::BodyControl) + 0.4 * sim.agents[tgt].a(Attr::FootballIq);
                        if !sim.rng.chance(clamp(0.35 + 0.006 * aw - 0.15 * (feet - 1.0), 0.1, 0.95)) {
                            res.result = Result::Incomplete;
                            sim.dead = true;
                        } else {
                            sim.out_of_bounds = true;
                            sim.dead = true;
                            sim.ball = Ball::Dead(to);
                        }
                    }
                }
                Catch::Incomplete { drop, pbu, sep } => {
                    res.result = Result::Incomplete;
                    res.drop = drop;
                    res.pbu = pbu;
                    res.separation = sep;
                    sim.dead = true;
                }
                Catch::Intercepted(d, sep) => {
                    res.result = Result::Interception;
                    res.separation = sep;
                    res.turnover = true;
                    sim.caught = sim.t;
                    res.returner = Some(sim.agents[d].id);
                    sim.ball = Ball::Held(d);
                    sim.goal = -1.0;
                    sim.carrier_side = 1;
                    sim.progress = sim.agents[d].pos.x;
                    sim.agents[d].job = Job::Carrier;
                    for k in 0..sim.agents.len() {
                        if k == d {
                            continue;
                        }
                        sim.agents[k].job = if sim.agents[k].side == 1 { Job::Escort } else { Job::Pursue };
                    }
                    // Where the book ends the down once the defense has the
                    // ball (`FumbleSnap::defense_ends`), there is no return.
                    if sim.fumble_rule.defense_ends {
                        sim.dead = true;
                    }
                }
            }
            let _ = release;
        }

        // ---- tackles, sideline, end zone
        if let Some(c) = sim.carrier()
            && !sim.dead
        {
            let qb_pocket = c == qb && pass.as_ref().is_some_and(|p| p.thrown.is_none() && !p.scramble && !p.broken);
            if qb_pocket && s.drill == Drill::PassRush {
                bag_touch(&mut sim, c);
            } else if qb_pocket {
                // A sack attempt: the rusher against the quarterback's escape.
                sack_check(&mut sim, c, pass.as_mut().unwrap(), los);
            } else {
                sim.tackles(c);
            }
            if !sim.dead {
                sim.check_carrier(c);
            }
        }
        if let Some(f) = sim.notes.fumbled
            && sim.dead
            && res.carrier.is_none()
        {
            res.carrier = Some(f);
        }
        sim.record_frame();
        // Debug tooling only: the tenth is worked out only when tracing
        // (`trace` does nothing otherwise; world speed lane).
        if super::sim::TRACE.load(std::sync::atomic::Ordering::Relaxed) && ((sim.t * 10.0).round() as i64) % 5 == 0 {
            sim.trace();
        }
    }
    // The trails are not read after the play: their buffers go back for
    // the next snap on this thread.
    TRAILS.set(trail);
    if !sim.dead {
        // Time ran out on the sim (a long scramble): down where he is.
        sim.dead = true;
    }
    sim.close_blocks();
    // The play's work: time in blocks, and strains and plants with nobody
    // touching him (engine gaps items 1 and 2).
    sim.wear();

    // ---------------------------------------------------------- result
    let p = pass.as_ref();
    res.duration = sim.t;
    res.out_of_bounds = sim.out_of_bounds;
    // A snap on the ground that the play didn't go on from (engine gaps
    // item 5): a run by the quarterback, as the books keep an aborted
    // snap.
    let aborted = !resumed && sim.notes.fumble.is_some_and(|f| f.how == super::sim::FumbleHow::Snap);
    if let Some(ps) = p {
        // Unthrown, he had it until it came out (a strip sack's loose ball
        // plays on after it) or the play ended.
        res.time_to_throw = ps.thrown.unwrap_or(sim.loose.map_or(sim.t, |l| l.since));
        res.pressured = ps.pressured_at.is_some();
        res.moving = ps.moving && ps.thrown.is_some();
        res.out_of_pocket = ps.out || ps.scramble;
        res.first_look = ps.first;
        res.hit = ps.hit;
        // A strip sack is a sack whoever came up with the ball.
        let sacked = !sim.notes.sackers.is_empty();
        if aborted && ps.thrown.is_none() {
            res.result = Result::Run;
            res.passer = None;
        } else if ps.thrown.is_none() && (sacked || !ps.scramble && !ps.broken) && res.result != Result::Scramble {
            res.result = Result::Sack;
            res.carrier = Some(sim.agents[qb].id);
        }
        if let Some((_, _, _, _, _)) = throw_info
            && ps.target.is_none()
        {
            res.throw_away = true;
        }
        if res.result == Result::Scramble || res.result == Result::Sack {
            res.passer = Some(sim.agents[qb].id);
        }
        // Debug: how the pocket's moves ended (`POCKET`).
        if !aborted {
            pocket_count(15);
            let base = if ps.moves & 6 != 0 {
                Some(11)
            } else if ps.moves & 1 != 0 {
                Some(7)
            } else {
                None
            };
            if let Some(b) = base {
                let k = if res.result == Result::Sack {
                    0
                } else if res.result == Result::Scramble {
                    1
                } else if res.throw_away {
                    3
                } else {
                    2
                };
                pocket_count(b + k);
            }
        }
    }
    if aborted {
        res.carrier = Some(sim.agents[qb].id);
    }
    let _ = (throw_start, thrown_from);
    // A ball thrown away is meant for nobody: no target (not the passer),
    // and nobody in coverage on it.
    if res.throw_away {
        res.result = Result::Incomplete;
        res.target = None;
        res.defender = None;
    }
    let goal_line = goal();
    if let Some(end) = sim.loose_end() {
        // A loose ball on the play (engine gaps item 4): who has it where,
        // or the score. The ball back after the defense had it (a fumbled
        // interception return) is a new series.
        use super::sim::LooseEnd as E;
        let picked = res.turnover;
        let l = sim.loose.expect("a loose ball");
        res.fumble_at = Some(l.at.x);
        match end {
            E::Ball { side, x } => {
                res.spot = x;
                res.turnover = side == 1;
            }
            E::Touchdown(0) => {
                res.spot = goal_line;
                res.touchdown = true;
                res.turnover = false;
            }
            E::Touchdown(_) => {
                res.spot = 0.0;
                res.turnover = true;
                res.defense_td = true;
            }
            E::Safety(0) => {
                res.spot = 0.0;
                res.safety = true;
                res.turnover = false;
            }
            E::Touchback(0) => {
                res.spot = s.rules.touchback;
                res.turnover = false;
            }
            // The defense down with it in its own end zone: its ball at its
            // own 20 (a safety against it outside the momentum rule is kept
            // as this touchback; `GAPS.md`).
            E::Safety(_) | E::Touchback(_) => {
                res.spot = goal_line;
                res.turnover = true;
            }
        }
        if res.turnover && !picked {
            res.returner = l.rec.map(|(w, _)| sim.agents[w].id);
        }
        res.new_series = picked && !res.turnover;
        // How far the man who came up with it ran with it.
        if let Some((w, at)) = l.rec {
            let dir = if sim.agents[w].side == 0 { 1.0 } else { -1.0 };
            let to = match end {
                E::Ball { x, .. } => x,
                E::Touchdown(0) => goal_line,
                E::Touchdown(_) => 0.0,
                _ => sim.progress,
            };
            if let Some(f) = sim.notes.fumble.as_mut() {
                f.ran = ((to - at.x) * dir).max(0.0) as f32;
            }
        }
    } else if res.turnover {
        // A return the other way.
        res.spot = sim.progress;
        if sim.progress <= 0.0 {
            res.defense_td = true;
        }
    } else {
        match res.result {
            Result::Incomplete => res.spot = los,
            _ => {
                res.spot = sim.progress.min(goal_line);
                if res.spot >= goal_line {
                    res.touchdown = true;
                }
                if res.spot <= 0.0 {
                    res.safety = true;
                }
            }
        }
    }
    // A lost fumble's yards are run to where the ball came out.
    let gained_to = match res.fumble_at {
        Some(x) if res.turnover && res.result != Result::Interception => x,
        _ => res.spot,
    };
    if res.result == Result::Complete {
        // Caught in the end zone, he has nowhere to run: nothing after the
        // catch, as the books keep it (it was booked as yards lost, 0.2 a
        // catch at the NFL).
        res.yac = gained_to - catch_x.min(goal_line);
    }
    // A carrier nobody touched on a run, a scramble or a catch gained all
    // his yards before contact.
    let carried = matches!(res.result, Result::Run | Result::Scramble | Result::Complete);
    if let Some(fc) = sim.notes.touched {
        res.before_contact = fc - los;
    } else if carried {
        res.before_contact = gained_to - los;
    }
    if let Some(fc) = sim.notes.first_contact {
        res.before_hit = fc - los;
    } else if carried {
        res.before_hit = gained_to - los;
    }
    res.spot_y = match sim.ball {
        Ball::Dead(p) => p.y,
        _ => sim.ball_pos().y,
    };
    // Room for every player first: the same entries, one allocation each.
    res.work.reserve(sim.agents.len());
    sim.notes.top_speed.reserve(sim.agents.len());
    for a in &sim.agents {
        res.work.push((a.side, a.p, a.work));
        sim.notes.top_speed.push((a.id, a.top));
    }
    // The thrown read's outcome by FTN's class (`FTN_SUMS`).
    if let Some(c) = pass.as_ref().and_then(|ps| ps.ftn) {
        let (c, o) = (c as usize, std::sync::atomic::Ordering::Relaxed);
        match res.result {
            Result::Complete => {
                FTN_SUMS[c * 6 + 3].fetch_add(1, o);
                FTN_SUMS[c * 6 + 4].fetch_add(((gained_to - los) * 1000.0) as i64, o);
            }
            Result::Interception => {
                FTN_SUMS[c * 6 + 5].fetch_add(1, o);
            }
            _ => {}
        }
    }
    // Who drew a double team on the rush (developer's loop DL12): two
    // blockers on him for 0.4 s or more in one pass block, as the line
    // chart and ESPN count one.
    for e in &sim.eng {
        if e.pass && super::chart::Rep::tenths(e.doubled) >= super::chart::Rep::DOUBLE_TEAM {
            let id = sim.agents[e.defender].id;
            if !sim.notes.rush_doubles.contains(&id) {
                sim.notes.rush_doubles.push(id);
            }
        }
    }
    // Routes with a man on them that got past the line.
    sim.notes.man_routes = routes
        .iter()
        .filter(|r| r.3 >= MAN_ROUTE_DEPTH)
        .filter_map(|&(k, man, apart, _)| {
            Some(super::stats::ManRoute { receiver: sim.agents[k].id, man: sim.agents[man?].id, apart: apart as f32 })
        })
        .collect();
    res.notes = std::mem::take(&mut sim.notes);
    res.frames = sim.record.take();
    res
}

/// How far past the line a route has to get to count as one in man coverage
/// (`PlayRecord::man_routes`), in yards: a screen or a man kept at the line
/// says nothing about who covers whom.
const MAN_ROUTE_DEPTH: f64 = 1.0;

/// Each route now: who is on him in man coverage, how far apart the two are
/// and how deep he has been. Reads the play and changes nothing in it.
fn watch_routes(sim: &Sim, off_n: usize, los: f64, t: f64, out: &mut Vec<(usize, Option<usize>, f64, f64)>) {
    for k in 0..off_n {
        if !matches!(sim.agents[k].job, Job::Route { .. }) || !sim.agents[k].up(t) {
            continue;
        }
        let at = sim.agents[k].pos;
        let slot = out.iter().position(|r| r.0 == k).unwrap_or_else(|| {
            out.push((k, None, 0.0, f64::NEG_INFINITY));
            out.len() - 1
        });
        let r = &mut out[slot];
        // The man he drew first stays his man, even once he peels off.
        r.1 = r.1.or_else(|| {
            (off_n..sim.agents.len())
                .rev()
                .find(|&d| matches!(sim.agents[d].job, Job::Man { target, .. } if target == k))
        });
        r.2 = r.1.map_or(0.0, |d| sim.agents[d].pos.dist(at));
        r.3 = r.3.max(at.x - los);
    }
}

// ------------------------------------------------------------- alignment

/// The punt team in its punt formation (a fake punt, G18): the long
/// snapper and four linemen with the usual splits, a wing a step outside
/// and behind each tackle, the gunners split wide, the up-back about five
/// and a half yards behind the ball and the punter at his depth (about 15
/// yards in the NFL, 14 in college, 12 at high school).
fn punt_spot(f: &Formation, r: ORole, los: f64, by: f64, level: crate::Level, thrown: bool) -> V2 {
    let deep = super::kicking::punt_depth(level);
    // A thrown fake (engine gaps item 21) goes to the punter where he
    // stands, the up-back staying in to protect.
    let (snap_to, back) = if thrown { (deep, 5.5) } else { (5.5, deep) };
    match r {
        ORole::QB => v2(los - snap_to, by),
        ORole::RB => v2(los - back, by),
        ORole::TE => v2(los - 1.3, by + 4.4),
        ORole::TE2 => v2(los - 1.3, by - 4.4),
        // A twelfth man (the CFL) is a second up-back.
        ORole::Slot | ORole::Slot2 | ORole::Slot3 | ORole::FB => v2(los - 4.0, by - 1.8),
        _ => align(f, r, los, by),
    }
}

/// The field goal unit's spots on a fake (engine gaps item 21): the holder
/// seven yards back, the kicker two and a half behind him and to his side,
/// seven on the line and a wing off each end.
fn kick_spot(f: &Formation, r: ORole, los: f64, by: f64) -> V2 {
    match r {
        ORole::QB => v2(los - 7.0, by),
        ORole::RB => v2(los - 9.5, by + 1.5),
        ORole::TE => v2(los - 0.8, by + 4.2),
        ORole::TE3 => v2(los - 0.8, by - 4.2),
        ORole::TE2 => v2(los - 1.3, by + 5.4),
        ORole::FB => v2(los - 1.3, by - 5.4),
        _ => align(f, r, los, by),
    }
}

/// The punt return team against the punt formation (a fake punt, G18):
/// the returner deep where the punt would come down (about 40 yards off
/// in the NFL, 38 in college and 32 at high school, never inside his own
/// 10), a jammer on each gunner, the four biggest men head up on the
/// guards and tackles, two more on the line over the wings and two held
/// back five yards off the ball. In `s.defense` order.
fn return_spots(s: &Snap, agents: &[Agent], roles: &[Option<ORole>]) -> Vec<V2> {
    let (los, by) = (s.los, s.ball_y);
    let deep: f64 = match s.rules.level {
        crate::Level::NFL => 40.0,
        crate::Level::HS => 32.0,
        _ => 38.0,
    };
    let deep = deep.min(goal() - los - 10.0).max(8.0);
    let mut gunners: Vec<V2> =
        (0..agents.len()).filter(|&i| matches!(roles[i], Some(ORole::X | ORole::Z))).map(|i| agents[i].pos).collect();
    let mut extra = 0.0;
    s.defense
        .iter()
        .map(|&(d, _)| match d {
            DSlot::FS => v2(los + deep, by),
            DSlot::CBL | DSlot::CBR | DSlot::NCB | DSlot::DCB => {
                let want = if d == DSlot::CBR { -1.0 } else { 1.0 };
                let k = gunners.iter().position(|g| (g.y - by) * want > 0.0).or(if gunners.is_empty() {
                    None
                } else {
                    Some(0)
                });
                match k {
                    Some(k) => {
                        let g = gunners.remove(k);
                        v2(los + 1.5, g.y)
                    }
                    None => {
                        extra += 1.0;
                        v2(los + 8.0, by + 6.0 * extra)
                    }
                }
            }
            DSlot::DTL => v2(los + 1.0, by + 1.5),
            DSlot::DTR | DSlot::NT => v2(los + 1.0, by - 1.5),
            DSlot::LE => v2(los + 1.0, by + 3.6),
            DSlot::RE => v2(los + 1.0, by - 3.6),
            DSlot::Sam => v2(los + 1.0, by + 6.2),
            DSlot::Will => v2(los + 1.0, by - 6.2),
            DSlot::Mike => v2(los + 5.0, by + 1.8),
            DSlot::SS => v2(los + 5.0, by - 1.8),
        })
        .collect()
}

/// The return team's jobs on a fake punt (G18): the returner waits deep,
/// each jammer stays on his gunner, and the front either turns and runs
/// back to set up the return (the look the fake was called on) or holds
/// up at the line with the two men behind it watching for the fake. Each
/// comes back to the ball at his own moment of reading it. The punter
/// stays where he stood.
fn return_jobs(sim: &mut Sim, s: &Snap, off_n: usize, slots: &[Option<DSlot>], roles: &[Option<ORole>], look: bool) {
    let (los, by) = (s.los, s.ball_y);
    for i in 0..off_n {
        if roles[i] == Some(ORole::RB) {
            sim.agents[i].job = Job::Idle;
        }
    }
    let mut gunners: Vec<usize> = (0..off_n).filter(|&i| matches!(roles[i], Some(ORole::X | ORole::Z))).collect();
    for i in off_n..sim.agents.len() {
        let me = sim.agents[i].pos;
        let slot = slots[i].unwrap_or(DSlot::Mike);
        let side = if me.y > by { 1.0 } else { -1.0 };
        sim.agents[i].job = match slot {
            DSlot::FS => Job::Zone { spot: me, deep: true, width: 20.0, matched: false },
            DSlot::CBL | DSlot::CBR | DSlot::NCB | DSlot::DCB => {
                let near = gunners
                    .iter()
                    .copied()
                    .min_by(|&a, &b| sim.agents[a].pos.dist(me).same_cmp(&sim.agents[b].pos.dist(me)));
                match near {
                    Some(g) => {
                        gunners.retain(|&x| x != g);
                        man_job(sim, i, g)
                    }
                    None => Job::Zone { spot: v2(los + 12.0, me.y), deep: false, width: 8.0, matched: false },
                }
            }
            // The look: back to set up the wall, in his own lane.
            _ if look => {
                Job::Zone { spot: v2(los + 15.0, by + 0.6 * (me.y - by)), deep: false, width: 8.0, matched: false }
            }
            DSlot::Mike | DSlot::SS => Job::Zone { spot: me, deep: false, width: 6.0, matched: false },
            _ => {
                let edge = matches!(slot, DSlot::Sam | DSlot::Will);
                Job::Rush { lane: me.y, contain: if edge { side } else { 0.0 }, mv: Move::Power }
            }
        };
    }
}

/// A safety's hitter read (S-A, Cain's yes 2026-11-07): what his staff sees
/// of a man built to play the run. His weight over his level's typical
/// safety in tens of pounds, plus his hitting ratings (Tackling, Strength,
/// Play Recognition) over his range ones (Speed, Zone and Man Coverage)
/// against the typical safety's gap, twenty points a step. 0 for the
/// typical safety.
pub(crate) fn hitter(level: crate::player::Level, p: &GamePlayer) -> f64 {
    use crate::positions::Position as P;
    hit_read(p, &|a| super::synthetic::typical(level, P::S, a), super::synthetic::typical_body(level, P::S).1)
}

/// The hitter read against a typical safety's ratings and weight.
pub(crate) fn hit_read(p: &GamePlayer, typ: &dyn Fn(Attr) -> f64, typ_weight: f64) -> f64 {
    let gap = |g: &dyn Fn(Attr) -> f64| {
        (g(Attr::Tackling) + 0.5 * (g(Attr::Strength) + g(Attr::LowerBody)) + g(Attr::PlayRecognition)) / 3.0
            - (g(Attr::Speed) + g(Attr::ZoneCoverage) + g(Attr::ManCoverage)) / 3.0
    };
    (p.weight - typ_weight) / 10.0 + (gap(&|a| p.a(a)) - gap(typ)) / 20.0
}

/// A draw in 0-1 for one defender's alignment on this snap, with no random
/// stream: the same snap gives the same number.
fn snap_jitter(los: f64, k: usize) -> f64 {
    let mut z =
        ((los * 10.0) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (k as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// How far outside the ball a run must get before the back on that side
/// takes the force (minor bug 253; 3 and 5 yards moved outside runs by 0.1
/// a carry either way; proposed, not confirmed).
const FORCE_WIDE: f64 = 4.0;

/// The deep backs' run fits by their job in the coverage (lane SF9b,
/// scheme-fit item 9), each as (the runner's depth past the line when he
/// attacks, the depth he fits at until then, the share of his top speed he
/// comes down at): the single-high post safety is the last line
/// (`FIT_LAST`), a safety on the far side of the run plays the cutback from
/// depth (`FIT_AWAY`, the run a yard or more past the ball the other way),
/// and the rest fill the alley (`FIT_ALLEY`). His Downhill tendency moves
/// his share `FIT_DOWNHILL` a step of it (a step is 9.5 of the tendency).
/// Every deep back fitted at 9.75 and attacked at 4.75, coming down at 0.6
/// of his speed and waiting at his fit, so he met the runner squared up:
/// safeties ended 49% of NFL backs' runs of 5-9 yards (real 23.3%) and 74%
/// of 10-19 (46.8%), and 11% of the runs that reached 10 went on to 20 (real
/// 21.8%, nflverse 2024). Sizes measured with `sim.rs`'s `SHUFFLE`,
/// `SQUARE_UP` and the carrier's pace on the NFL test league (proposed, not
/// confirmed). The alley was still 9.75 yards deep and came at 0.85 of his
/// speed once the back was 4.75 past the line, so too many runs reached 8 to
/// 12 yards and died there on a man waiting for them (college long runs,
/// 2026-12-24: 10 or more on 12.4% of the backs' runs on a world's NFL clubs
/// in October, real 10.4%). Now he runs the alley as a real one does: he
/// fits at 7.75, attacks once the back is 2.75 past the line and comes at
/// full speed (10 or more 10.5%). The run he misses has fewer men behind it
/// (`sim.rs`, `REACT`). That was sized on a safety who lost his fit 5 yards
/// from the line and ran at the line whoever had the ball (`FIT_BACK`): kept
/// to the end of the run, the alley at 7.75 and 2.75 held the NFL clubs'
/// backs to 4.17 a carry (real 4.36) with safeties still ending 27.5% of
/// their runs (19.3%), so he waits at 10.5 until the back is 4.5 past the
/// line, and the men in front of him have the first yards. A corner keeps
/// the 7.75 and 2.75 (`FIT_CORNER`): he comes from outside, where nobody is
/// in front of him (blocks and tackles, 2026-12-25; proposed, not
/// confirmed).
const FIT_LAST: (f64, f64, f64) = (7.0, 13.0, 0.3);
const FIT_AWAY: (f64, f64, f64) = (6.5, 12.0, 0.4);
const FIT_ALLEY: (f64, f64, f64) = (4.5, 10.5, 1.0);
const FIT_CORNER: (f64, f64, f64) = (2.75, 7.75, 1.0);
const FIT_DOWNHILL: f64 = 0.1;
/// A back rolled down into the box comes to his fit at this share.
const BOX_SHARE: f64 = 0.6;
/// A back rolled down into the box (minor bug 136): the runner's depth past
/// the line when he attacks, and the depth he fits at until then. They were
/// 1.5 and 4.5, but only until he came within 5 yards of the line: there he
/// lost the fit and ran at the line at full speed (`FIT_BACK`). He keeps
/// it now, at the depth where the linebackers' runs come to him, and short
/// of the sticks on third and fourth down as they are (`stop_short`;
/// blocks and tackles, 2026-12-25; proposed, not confirmed).
const BOX_FIT: (f64, f64) = (0.5, 3.0);
/// The goal line this near (yards of room for a fit) squeezes every back's
/// alignment down to the line, so he takes his fit however near it he
/// stands (goal-line runs, `goal_short`).
const SQUEEZED: f64 = 4.5;

/// A deep back's run fit (`FIT_LAST`, `FIT_AWAY`, `FIT_ALLEY`): his job in
/// the call and where the runner is, `cp`, against him at `me`.
fn deep_fit(sim: &Sim, i: usize, s: &Snap, cp: V2, me: V2, post: bool) -> (f64, f64, f64) {
    use super::playbook::Coverage as Cv;
    let single = matches!(s.dcall.coverage, Cv::Cover1 | Cv::Cover3 | Cv::Cover1Robber | Cv::Cover3Match);
    let safety = matches!(sim.agents[i].label, "FS" | "SS");
    let away = (cp.y - s.ball_y) * (me.y - s.ball_y) < 0.0 && (cp.y - s.ball_y).abs() > 1.0;
    let (wait, fill, share) = if post && single && safety {
        FIT_LAST
    } else if away && safety {
        FIT_AWAY
    } else if safety {
        FIT_ALLEY
    } else {
        FIT_CORNER
    };
    let downhill = if safety { sim.lean(i, Tend::Downhill) } else { 0.0 };
    (wait, fill, share + FIT_DOWNHILL * downhill)
}

/// How far outside the ball the nickel back plays with no second receiver on
/// his side: over the outside shoulder of the last man on the line, an
/// overhang and not a man in the box. At 5.5 yards he stood in it every
/// time, so two receivers always met seven in the box; real NFL defenses
/// show six or fewer against two on 42% of first downs, and 6.31 men with a
/// nickel back on against 6.81 without (nflverse participation, 2022-25,
/// `run_answers.json`): the test league now 42%.
const APEX: f64 = 8.0;

/// The rotated-down strong safety's depth is the call's (scheme-fit item
/// 20): 8.1 yards, where the level's typical strong safety stood (just
/// outside the box count), and 0.9 either way snap to snap, whoever plays
/// it. His staff's read of him (S-A) decides how often the call rotates him
/// down (`calling`, `DefCtx::hitter`), and his skills how well he plays it.
/// Before, his own read moved him a yard a point, so a better cover man
/// played the run deeper. A call that walks him down into the box
/// (`answers::safety_down`) has him at linebacker depth.
const SS_DOWN: f64 = 8.1;
const SS_BOX: f64 = 5.4;
fn ss_depth(s: &Snap, di: usize) -> f64 {
    let j = snap_jitter(s.los, di) * 2.0 - 1.0;
    (if s.dcall.loaded() { SS_BOX } else { SS_DOWN }) + 0.9 * j
}

/// The travelling corner (C1): against a deep threat he fears, the
/// coordinator puts his better deep corner on that man's side in man
/// coverage, the faster and taller of his two outside corners, as often as
/// he fears the burner (proposed, not confirmed). It is decided before the
/// defense lines up (`align_defense`), so the two corners swap sides before
/// the snap and each lines up across from his man. It used to be decided
/// as the jobs were handed out at the snap, after the corners had lined up
/// on their own sides, so each started across the field from his man: his
/// man was 6 or more yards from him at the throw three times as often, on
/// a hitch or a screen as much as deep, and a defense that travelled
/// played worse than one that never did (`docs/trials/corner-speed-trace.md`).
/// Where a one-on-one lines up (practice drills): the passer at the bag
/// seven yards deep on a pass-rush rep, the rusher a yard off his blocker
/// in the shade his job plays (outside a tackle, the guard's outside
/// shoulder, a shade on the center); on a receiver's rep the man covering
/// him across from him, pressed or off by the coach's word, a corner at
/// his outside shoulder, a linebacker or safety a little inside.
fn drill_spots(s: &Snap, agents: &mut [Agent], roles: &[Option<ORole>], spots: &mut [V2], rng: &mut Rng) {
    let (los, by) = (s.los, s.ball_y);
    let Some(me) = roles.iter().position(|r| r.is_some_and(|r| r != ORole::QB)) else { return };
    let Some(spot) = spots.first_mut() else { return };
    let at = agents[me].pos;
    let wide = at.y - by;
    match s.drill {
        Drill::PassRush => {
            if let Some(qb) = roles.iter().position(|r| *r == Some(ORole::QB)) {
                agents[qb].pos = v2(los - 7.0, by);
            }
            let side = if wide.abs() > 0.3 {
                wide.same_signum()
            } else if rng.chance(0.5) {
                1.0
            } else {
                -1.0
            };
            let shade = match roles[me] {
                Some(ORole::LT | ORole::RT) => 1.0,
                Some(ORole::LG | ORole::RG) => 0.6,
                _ => 0.4,
            };
            *spot = v2(los + 1.0, at.y + side * shade);
        }
        Drill::Routes => {
            let corner = matches!(s.defense.first(), Some((DSlot::CBL | DSlot::CBR | DSlot::NCB | DSlot::DCB, _)));
            let press = rng.chance(if corner { 0.5 } else { 0.25 });
            let inside = if wide.abs() > 0.3 { -wide.same_signum() } else { 1.0 };
            let (off, lean) = match (press, corner) {
                (true, _) => (1.0, 0.3 * inside),
                (false, true) => (6.5, -0.8 * inside),
                (false, false) => (5.0, 1.0 * inside),
            };
            *spot = v2(los.max(at.x) + off, at.y + lean);
        }
        _ => {}
    }
}

/// A receiver's route on his one-on-one rep, off the tree his position
/// works on in the drill.
fn drill_route(sim: &mut Sim, i: usize) -> Route {
    const WR: [Route; 10] = [
        Route::Go,
        Route::Fade,
        Route::Slant,
        Route::Out(12.0),
        Route::In(12.0),
        Route::Curl(12.0),
        Route::Hitch(6.0),
        Route::Comeback(15.0),
        Route::Post(14.0),
        Route::Corner(12.0),
    ];
    const TE: [Route; 7] = [
        Route::Seam,
        Route::Out(8.0),
        Route::In(10.0),
        Route::Sit(6.0),
        Route::Corner(12.0),
        Route::Slant,
        Route::Curl(10.0),
    ];
    const RB: [Route; 6] = [Route::Angle, Route::Wheel, Route::Out(5.0), Route::Sit(5.0), Route::Slant, Route::Flat];
    let list: &[Route] = match sim.agents[i].label {
        "RB" | "FB" => &RB,
        "TE" => &TE,
        _ => &WR,
    };
    *sim.rng.pick(list)
}

fn travels(s: &Snap, offense: &[Agent], rng: &mut Rng) -> bool {
    if !s.dcall.coverage.is_man() || s.tac.fear <= 0.0 {
        return false;
    }
    let by = s.ball_y;
    // His deep speed as the agent he will be: his top speed, a little less
    // tired (`Agent::new`), and his height.
    let deep = |d: DSlot| {
        s.defense.iter().find(|x| x.0 == d).map(|&(_, p)| {
            let gp = super::sim::hampered(&s.teams[1][p], s.hurt[1][p]);
            let tired = 1.0 - s.energy[1][p];
            gp.top_speed() * (1.0 - 0.08 * tired) + 0.08 * s.teams[1][p].height
        })
    };
    let burner_side = offense.iter().find(|a| s.tac.burner == Some(a.p)).map(|a| if a.pos.y > by { 1.0 } else { -1.0 });
    match (deep(DSlot::CBL), deep(DSlot::CBR), burner_side) {
        (Some(l), Some(r), Some(bs)) => {
            let better = if l >= r { 1.0 } else { -1.0 };
            better != bs && rng.chance(s.tac.fear.min(1.0))
        }
        _ => false,
    }
}

fn align_defense(s: &Snap, agents: &[Agent], roles: &[Option<ORole>], travel: bool) -> Vec<V2> {
    let los = s.los;
    let by = s.ball_y;
    let st = s.call.formation.strength;
    let find = |r: ORole| roles.iter().position(|x| *x == Some(r)).map(|i| agents[i].pos);
    let lt = find(ORole::LT).unwrap_or(v2(los, by + 2.8));
    let rt = find(ORole::RT).unwrap_or(v2(los, by - 2.8));
    let (strong_t, weak_t) = if st > 0.0 { (lt, rt) } else { (rt, lt) };
    let te_strong = [ORole::TE, ORole::TE2, ORole::TE3].iter().filter_map(|r| find(*r)).find(|p| (p.y - by) * st > 0.0);
    // Receivers by side, outside in, and where the deep threat the defense
    // fears (S10a) lines up.
    let fear = s.tac.fear;
    let mut left: Vec<V2> = Vec::new();
    let mut right: Vec<V2> = Vec::new();
    let mut burner_y: Option<f64> = None;
    // In zone nobody lines up over the jet man in mid-motion (minor bug
    // 342): the zone defenders set to where he stood before it, and the
    // strong safety spins with the motion (below). Before, the motion man's
    // spot at the snap pulled a zone defender inside with him.
    let jet = if s.call.formation.motion == Motion::Jet && !s.dcall.coverage.is_man() {
        s.call.formation.motion_man()
    } else {
        None
    };
    for (i, r) in roles.iter().enumerate() {
        if let Some(r) = r
            && matches!(r, ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3)
        {
            let pos = if jet == Some(*r) {
                align(&Formation { motion: Motion::None, ..s.call.formation }, *r, los, by)
            } else {
                agents[i].pos
            };
            if fear > 0.0 && s.tac.burner == Some(agents[i].p) {
                burner_y = Some(pos.y);
            }
            if pos.y > by { left.push(pos) } else { right.push(pos) }
        }
    }
    left.sort_by(|a, b| b.y.same_cmp(&a.y));
    right.sort_by(|a, b| a.y.same_cmp(&b.y));
    // Press in man; a Cover 2 corner rolls up to about 5 yards (a cloud
    // corner: he jams, then takes the flat); other zones play off. (Cover 2
    // corners pressed at the line and squatted every short throw: quick outs
    // were caught 43% of the time against them, real 77%.)
    let press = matches!(s.dcall.coverage, Coverage::Cover0 | Coverage::Cover1 | Coverage::Cover2Man);
    let cush = if press {
        1.2
    } else if matches!(s.dcall.coverage, Coverage::Cover2 | Coverage::Tampa2) {
        5.0
    } else {
        6.5
    };
    // A known burner gets no more room than anyone (lane "Bring receiver
    // separation from speed to real", 2026-12-21). The corner used to give
    // a feared deep threat up to 3 yards more cushion (S10a; 6 in press man,
    // a bail to soft press), so every short route of a fast receiver came
    // open against man: 0.2 s of forty bought 0.48 yards of separation on
    // man throws under 10 air yards. Next Gen Stats' cushion is the same
    // for burners as for everyone (5.95 yards at a 4.20-4.35 forty, 6.02
    // at 4.42-4.50, `data/real-world/cb_speed.json`), and a receiver's
    // forty buys no separation against man at the same depth (Next Gen
    // Stats seasons joined to each target's depth and coverage, nflverse
    // 2023-25). The defense still answers him with its safeties, the
    // travelling corner, the bracket and the shell.
    let wide = |list: &Vec<V2>, k: usize, side: f64| -> V2 {
        match list.get(k) {
            Some(&p) => v2(los + cush, p.y - 0.8 * side),
            None => v2(los + 6.0, by + side * (7.0 + 4.0 * k as f64)),
        }
    };
    // The deep safety leans to the burner's side before the snap (S10b),
    // which takes help from the middle, and the safeties play deeper (up to
    // 1.5 yards in two-high, 2 in single-high), which leaves room underneath
    // for his teammates (proposed, not confirmed).
    let lean = burner_y.map_or(0.0, |y| clamp((y - by) * 0.3 * fear, -5.0, 5.0));
    let two_high = s.dcall.coverage.high() == 2 || s.dcall.disguise;
    let three_four =
        s.defense.iter().any(|(d, _)| *d == DSlot::NT) && s.defense.iter().filter(|(d, _)| d.is_line()).count() == 3;
    // The front's techniques (topic 1): where each lineman shades.
    let look = s.dcall.front;
    let flex = s.call.formation.personnel == Personnel::Flex;
    let five = s.defense.iter().filter(|(d, _)| d.is_line()).count() >= 5;
    // Both edges manned without the strong safety: he's the extra man, over
    // to the side the slotback's motion points at.
    let extra = five || s.defense.iter().any(|(d, _)| *d == DSlot::DCB);
    let roll = if s.call.formation.motion == Motion::Tail { -s.call.formation.tail_side() } else { st };
    s.defense
        .iter()
        .map(|(d, di)| {
            // A yard further off in the CFL.
            let dl = los + 0.9 + s.rules.code.line_off;
            // Against the flexbone (option offense OP1) both edges get a man
            // outside the slotback, whoever he is, the linebackers sit over
            // the guards and the safeties play the alleys from eight yards:
            // somebody for the dive, the quarterback and the pitch on either
            // side. Five on the line stand their ends out there and put the
            // two beside the nose on the tackles (proposed, not confirmed).
            if flex {
                let left = if matches!(d, DSlot::LE | DSlot::DTL) { 1.0 } else { -1.0 };
                match d {
                    DSlot::LE | DSlot::RE if five => return v2(dl, by + left * (FLEX_EDGE - 0.3)),
                    DSlot::DTL | DSlot::DTR if five => return v2(dl, by + left * 3.1),
                    DSlot::Sam | DSlot::NCB => return v2(los + 3.5, by + st * FLEX_EDGE),
                    DSlot::DCB => return v2(los + 3.5, by - st * FLEX_EDGE),
                    DSlot::Mike => return v2(los + 4.5, by + st * 1.2),
                    DSlot::Will => return v2(los + 4.5, by - st * 1.6),
                    DSlot::SS if two_high => return v2(los + 8.0, by + st * 6.0),
                    DSlot::FS if two_high => return v2(los + 8.0, by - st * 6.0),
                    DSlot::SS if extra => return v2(los + 7.0, by + roll * 3.0),
                    DSlot::SS => return v2(los + 4.5, by - st * FLEX_EDGE),
                    DSlot::FS => return v2(los + 11.0, by),
                    _ => {}
                }
            }
            match d {
                DSlot::LE | DSlot::RE => {
                    let side = if *d == DSlot::LE { 1.0 } else { -1.0 };
                    let strong = side * st > 0.0;
                    let t = if strong { strong_t } else { weak_t };
                    let y = match (look, strong, te_strong) {
                        // Wide nine: the ends split far outside.
                        (FrontLook::Wide, _, Some(te)) if strong => te.y + side * 2.6,
                        (FrontLook::Wide, _, _) => t.y + side * 3.4,
                        // Under: the strong end heads up on the tackle.
                        (FrontLook::Under, true, _) => t.y + side * 0.6,
                        // Bear: the ends cover the tight end spots.
                        (FrontLook::Bear, _, _) => t.y + side * 2.0,
                        (_, true, Some(te)) => te.y + side * 1.0,
                        _ => t.y + side * if three_four { 2.2 } else { 1.4 },
                    };
                    v2(dl, y)
                }
                DSlot::DTL | DSlot::DTR => {
                    let side = if *d == DSlot::DTL { 1.0 } else { -1.0 };
                    let strong = side * st > 0.0;
                    match look {
                        // Tite: two 4i techniques inside the tackles.
                        FrontLook::Tite => v2(dl, by + side * 2.0),
                        // Bear: center and both guards covered.
                        FrontLook::Bear if !three_four => v2(dl, by + side * 1.5),
                        _ if three_four => v2(dl, by + side * 2.6),
                        // Under: the 3 technique goes to the weak side.
                        FrontLook::Under => v2(dl, by + side * if strong { 0.7 } else { 2.0 }),
                        _ => v2(dl, by + side * if strong { 2.0 } else { 0.7 }),
                    }
                }
                DSlot::NT => v2(dl, by),
                DSlot::Sam => v2(los + 4.5, by + st * 3.8),
                DSlot::Mike => v2(los + 4.8, by + st * 0.6),
                DSlot::Will => v2(los + 4.5, by - st * 2.8),
                // A travelling corner lines up across from the man he takes
                // (`travels`).
                DSlot::CBL if travel => wide(&right, 0, -1.0),
                DSlot::CBR if travel => wide(&left, 0, 1.0),
                DSlot::CBL => wide(&left, 0, 1.0),
                DSlot::CBR => wide(&right, 0, -1.0),
                DSlot::NCB => {
                    let (list, side) = if st > 0.0 { (&left, 1.0) } else { (&right, -1.0) };
                    match list.get(1) {
                        Some(&p) => v2(los + 4.0, p.y - 0.8 * side),
                        None => v2(los + 5.0, by + side * APEX),
                    }
                }
                DSlot::DCB => {
                    let (list, side) = if st > 0.0 { (&right, -1.0) } else { (&left, 1.0) };
                    match list.get(1) {
                        Some(&p) => v2(los + 4.0, p.y - 0.8 * side),
                        None => v2(los + 6.0, by + side * 5.5),
                    }
                }
                DSlot::FS => {
                    if two_high {
                        let y = mid() - 9.0 * st;
                        let near = burner_y.is_some_and(|b| (b - by) * (y - mid()) > 0.0);
                        v2(los + 12.5 + 1.5 * fear + if near { fear } else { 0.0 }, y + 0.5 * lean)
                    } else {
                        v2(los + 13.0 + 2.0 * fear, by + lean)
                    }
                }
                DSlot::SS => {
                    if two_high {
                        let y = mid() + 9.0 * st;
                        let near = burner_y.is_some_and(|b| (b - by) * (y - mid()) > 0.0);
                        v2(los + 12.5 + 1.5 * fear + if near { fear } else { 0.0 }, y + 0.5 * lean)
                    } else {
                        // The rotated-down safety at the call's depth
                        // (scheme-fit item 20, `ss_depth`): just outside the
                        // box count (7 yards), whoever plays it.
                        v2(los + ss_depth(s, *di), by + st * 4.5)
                    }
                }
            }
        })
        .zip(s.defense.iter())
        .map(|(p, (d, di))| {
            // The defense travels with motion (topic 3): against jet or
            // across motion the strong safety spins down toward where it
            // is going and the linebackers bump a gap that way; man
            // defenders follow their men (in `assign_defense`). Against an
            // orbit the spin goes the other way (proposed, not confirmed).
            let mv = match s.call.formation.motion {
                Motion::Jet | Motion::Across => -st,
                Motion::Orbit => st,
                _ => 0.0,
            };
            if mv == 0.0 {
                return p;
            }
            match d {
                DSlot::SS if !two_high || s.dcall.coverage.high() < 2 => {
                    // He spins at the call's depth (minor bug 342, scheme-fit
                    // item 20): just outside the box. Before, every spin put
                    // him at 5.5 yards, inside the box count, so motion
                    // alone made an eight-man box.
                    v2(los + ss_depth(s, *di), by + mv * 6.0)
                }
                DSlot::Sam | DSlot::Mike | DSlot::Will => v2(p.x, p.y + mv * 1.2),
                DSlot::NCB | DSlot::DCB if (p.y - by) * mv > 0.0 => v2(p.x - 1.0, p.y),
                _ => p,
            }
        })
        .zip(s.defense.iter())
        .map(|(p, (d, _)): (V2, _)| {
            // Near the goal line the defense tightens: corners and
            // linebackers come up, and safeties line up around the goal line,
            // halfway to the end line at most (`DEEP_LINEUP`).
            let room = end_line() - los;
            let depth = p.x - los;
            let cap = if depth < 9.0 { 1.0 + 0.25 * room } else { DEEP_LINEUP * room };
            // The deep men and a zone's corners stand as deep as the field
            // behind them is worth (`room_behind`). A man corner stands on
            // his man, wherever the ball is.
            let off = matches!(d, DSlot::CBL | DSlot::CBR | DSlot::NCB | DSlot::DCB)
                && !s.dcall.coverage.is_man()
                && depth > PRESS_DEPTH;
            let depth = if depth >= 9.0 || off { depth * room_behind(&STAND_ROOM, los) } else { depth };
            v2(los + depth.min(cap), p.y)
        })
        .collect()
}

// ------------------------------------------------------------- jobs

fn route_job(a: &Agent, route: Route, los: f64, by: f64, hurry: bool) -> Job {
    route_job_to(a, route, los, by, hurry, None, false)
}

/// How far past his spot the back's checkdown goes, yards: over the ball and
/// just past the line, where real outlets are caught (0.7 air yards, FTN
/// 2022). At 4 he turned a yard and a half behind it (the completions lane,
/// 2026-12-29; proposed, not confirmed).
const OUTLET_DEEP: f64 = 6.5;

/// The stem of a route that breaks in, out or back, on a short field (the red
/// zone lane, 2026-12-30): it shortens as the goal line comes nearer, as
/// receivers are coached to run these to the goal line and not to their
/// midfield depth, down to `SHORT_BREAK` yards for one that breaks across and
/// `SHORT_CURL` for one that comes back. NFL targets on digs are 12.0 yards
/// deep as the ball gets there outside the 35, 10.4 from the 16 to the 35, 7.6
/// from the 11 to the 15 and 5.9 from the 6 to the 10 (player tracking 2023-25,
/// `data/real-world/red_zone.json`, `route_depth`, only 8 and 12 throws in the
/// last two); the engine's stayed at 15 down to the 6. A post, a corner or a go
/// runs on into it and only the end line shortens it. Proposed, not confirmed.
pub(crate) fn short_field(route: Route, los: f64) -> Route {
    let left = (goal() - los).max(0.5);
    let stem = |d: f64, least: f64| {
        to_goal_line(d, left).unwrap_or_else(|| (d / (1.0 + (d / left) * (d / left)).sqrt()).max(d.min(least)))
    };
    match route {
        Route::In(d) => Route::In(stem(d, SHORT_BREAK)),
        Route::Out(d) => Route::Out(stem(d, SHORT_BREAK)),
        Route::Curl(d) => Route::Curl(stem(d, SHORT_CURL)),
        Route::Hitch(d) => Route::Hitch(stem(d, SHORT_CURL)),
        Route::Comeback(d) => Route::Comeback(stem(d, SHORT_CURL)),
        Route::Sit(d) => Route::Sit(to_goal_line(d, left).unwrap_or(d)),
        r => r,
    }
}

/// The break of a route run to the goal line (the red zone throws lane,
/// 2026-12-31): one whose stem would take him to within `GOAL_REACH` yards of
/// it or past it breaks `GOAL_PAST` yards into the end zone instead, as every
/// receiver is coached ("get your feet in the end zone"). None when it is too
/// far off for him, or so near (`GOAL_NEAR`) that his stem ends past it as it is.
/// They broke at their own depth, or at the shorter one above, so from the 6 to
/// the 15 a third of the throws came down 1 to 5 yards short of the goal line
/// and were caught seven times in ten. Real passers hardly throw there and
/// throw over it instead: 85% of real digs from the 6 to the 10 and 47% from the
/// 11 to the 15 go into the end zone (nflverse 2023-25,
/// `data/real-world/goal_passing.json`). Proposed, not confirmed.
pub(crate) fn to_goal_line(d: f64, left: f64) -> Option<f64> {
    (left > GOAL_NEAR && d >= left - GOAL_REACH).then_some(left + GOAL_PAST)
}
const GOAL_REACH: f64 = 2.5;
const GOAL_PAST: f64 = 1.5;
const GOAL_NEAR: f64 = 3.0;
/// A drag's depth when it has no goal line to run to, yards.
const DRAG_DEPTH: f64 = 4.5;
const SHORT_BREAK: f64 = 7.0;
const SHORT_CURL: f64 = 9.0;

/// A route job with its outside named (+1 the offense's left), else the
/// side of the ball he lines up on.
fn route_job_to(a: &Agent, route: Route, los: f64, by: f64, hurry: bool, out: Option<f64>, rpo: bool) -> Job {
    if route.blocks() {
        return if matches!(a.label, "WR") {
            Job::RunBlock { target: None, pull: false }
        } else {
            Job::PassBlock { target: None }
        };
    }
    let out = out.unwrap_or(if a.pos.y >= by { 1.0 } else { -1.0 });
    let mut route = route;
    if hurry {
        // In the two-minute drill, routes break to the sideline.
        route = match route {
            Route::In(d) => Route::Out(d),
            Route::Curl(d) => Route::Comeback(d.max(10.0)),
            Route::Drag => Route::Flat,
            r => r,
        };
    }
    let route = short_field(route, los);
    let (mut pts, settle) = match route {
        Route::CheckRelease => (vec![a.pos + v2(1.5, 3.5 * out), a.pos + v2(OUTLET_DEEP, 5.0 * out)], true),
        // The back from where he stands; a tight end from the line drops
        // behind it first, or he would catch it past his own linemen.
        Route::Screen => {
            // A back who carried out a fake is at the line: he sinks behind it.
            let faked = a.label != "TE" && a.pos.x > los - 2.5;
            let x = (a.pos.x + 0.5).min(los - if faked { SCREEN_BACK } else { 2.5 });
            (vec![v2(x, a.pos.y + 4.0 * out), v2(x, a.pos.y + 7.0 * out)], true)
        }
        // A man already split wide has no room to run out to: he steps back
        // behind his blocker and takes it there.
        Route::Bubble => {
            let (mut pts, settle) = route.points(a.pos, los, out);
            let wide = if rpo { RPO_BUBBLE_WIDE } else { BUBBLE_WIDE };
            let room = clamp((wide - (a.pos.y - by).abs()) / 9.5, 0.0, 1.0);
            for p in &mut pts {
                p.y = a.pos.y + (p.y - a.pos.y) * room;
            }
            (pts, settle)
        }
        r => r.points(a.pos, los, out),
    };
    if route == Route::Drag
        && let Some(x) = to_goal_line(DRAG_DEPTH, goal() - los)
        && let [a, b] = &mut pts[..]
    {
        (a.x, b.x) = (los + 0.7 * x, los + x);
    }
    // Near the goal line the field shrinks a route that breaks off a stem
    // (goal-line passing lane): a corner run from the 8 breaks at 7 yards
    // and heads for the pylon, as red zone routes are coached, where its
    // stem and break used to be flattened onto the end line one point at a
    // time (from the 2 a corner ran 10 yards up and then along the back
    // line, and its man ran out of the end zone on 36% of the corners
    // caught inside the 10). Its depths shrink in proportion, its widths
    // stay.
    if route.depth() > 0.0 {
        let deepest = pts.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let room = end_line() - 1.0 - los;
        if room > 0.0 && deepest - los > room {
            let f = room / (deepest - los);
            for p in &mut pts {
                p.x = los + (p.x - los) * f;
            }
        }
    }
    // With the end line in the way a go or fade by a man split wide is the
    // end zone fade: straight up his man, then out to the corner of it, not
    // on to the back line (end zone throws lane).
    if matches!(route, Route::Fade | Route::Go)
        && (a.pos.y - mid()).abs() > FADE_SPLIT
        && los + route.reach() > end_line() - 1.0
    {
        let spot = fade_spot(a.pos.y);
        let stem = v2(los + FADE_STEM * (spot.x - los), a.pos.y + out);
        if stem.x < spot.x {
            pts = vec![stem, spot];
        }
    }
    // Near the goal line a route ends inside the back of the end zone: a
    // go route becomes a fade to the back line, never a run through it.
    for p in &mut pts {
        p.x = p.x.min(end_line() - 1.0);
    }
    let delay = match route {
        Route::CheckRelease => 1.0,
        Route::Screen => 0.9,
        Route::Bubble | Route::Tunnel => 0.0,
        // A man in motion has his running start.
        _ if matches!(a.label, "WR" | "TE") && a.vel.len() < 1.5 => footwork(a),
        _ => 0.0,
    };
    Job::Route { pts, next: 0, settle, name: route.name(), release_delay: delay }
}

/// The curl-flat defender's landmark (the short zone lane, 2026-12-21):
/// `CURL_INSIDE` yards inside the widest receiver on his side, never
/// tighter to the ball than `CURL_OFF` (where it always sat) nor nearer a
/// sideline than `CURL_EDGE`. Proposed, not confirmed.
const CURL_INSIDE: f64 = 3.0;
const CURL_OFF: f64 = 10.0;
const CURL_EDGE: f64 = 6.0;

/// An outside deep man (a deep third or a quarters corner) reads a quick
/// drop `QUICK_SEEN` seconds after he reads pass and stops bailing at
/// `QUICK_SIT` yards past the line, as corners are coached to sit on the
/// quick game (`quick_read`; the short zone lane). Proposed, not
/// confirmed.
const QUICK_SEEN: f64 = 0.3;
const QUICK_SIT: f64 = 9.0;

/// Whether a deep zone defender has read a quick drop and plays the short
/// throws in front of him (`QUICK_SIT`): only an outside deep zone (a third
/// or a quarter outside the hashes, the corners'), only before the throw.
/// A vertical in his area is still carried with its cushion.
fn quick_read(sim: &Sim, i: usize, pass: &Option<Pass>, spot: V2) -> bool {
    (spot.y - mid()).abs() > QUICK_WIDE
        && pass.as_ref().is_some_and(|p| p.concept.drop == Drop::Quick && p.thrown.is_none())
        && sim.t >= sim.agents[i].read_at + QUICK_SEEN
}

/// How far from the middle of the field a deep zone's landmark sits for
/// it to be an outside one (deep thirds and quarters out sit 17 to 18
/// yards out, the deep halves and quarters in 9.5 and 4.5).
const QUICK_WIDE: f64 = 12.0;

fn assign_defense(
    sim: &mut Sim,
    s: &Snap,
    off_n: usize,
    slots: &[Option<DSlot>],
    roles: &[Option<ORole>],
    _pass: bool,
    travel: bool,
) {
    let los = s.los;
    let by = s.ball_y;
    let st = s.call.formation.strength;
    let cov = s.dcall.coverage;
    let n = sim.agents.len();
    // Eligible receivers, outside in on each side.
    let mut recv: Vec<usize> = (0..off_n).filter(|&i| roles[i].is_some_and(|r| r.is_receiver())).collect();
    recv.sort_by(|&a, &b| (sim.agents[b].pos.y - by).abs().same_cmp(&(sim.agents[a].pos.y - by).abs()));
    // The back, split out of an empty backfield.
    let split = (0..off_n).find(|&i| roles[i] == Some(ORole::RB) && s.call.formation.set == Set::Empty);
    let mut taken: Vec<usize> = Vec::new();
    // Man defenders without a man yet, and still in the coverage.
    let mut left: Vec<usize> = Vec::new();
    let pick_wide = |sim: &Sim, taken: &Vec<usize>, side: f64| -> Option<usize> {
        recv.iter()
            .copied()
            .filter(|r| !taken.contains(r) && (sim.agents[*r].pos.y - by) * side > 0.0)
            .max_by(|&a, &b| ((sim.agents[a].pos.y - by) * side).same_cmp(&((sim.agents[b].pos.y - by) * side)))
    };
    // Who rushes (topic 3): the line, plus blitzers.
    let mut blitzers: Vec<DSlot> = match s.dcall.pressure {
        Pressure::Four => vec![],
        Pressure::LbBlitz => vec![lb_blitzer(sim, s, off_n, slots)],
        Pressure::Simulated => {
            if sim.rng.chance(SIM_DB) {
                vec![db_blitzer(sim, s, off_n, slots)]
            } else {
                vec![lb_blitzer(sim, s, off_n, slots)]
            }
        }
        Pressure::DbBlitz => vec![db_blitzer(sim, s, off_n, slots)],
        Pressure::DoubleA => {
            vec![DSlot::Mike, if slots.contains(&Some(DSlot::Will)) { DSlot::Will } else { DSlot::Sam }]
        }
        // A fire zone (topic 1): a linebacker and a defensive back come, the
        // weak end drops, and three deep and three under play behind it.
        Pressure::FireZone => vec![
            if slots.contains(&Some(DSlot::Will)) { DSlot::Will } else { DSlot::Mike },
            if slots.contains(&Some(DSlot::NCB)) { DSlot::NCB } else { DSlot::SS },
        ],
    };
    // Send him (the promises on usage): the man you promised blitzes come
    // in place of the coordinator's pick from his group. Simulated
    // pressure's one creeper is a linebacker or a back by the snap
    // (`SIM_DB`), so there the promised man is the creeper whichever group
    // the pick came from.
    let slot_of = |p: Option<usize>| {
        p.and_then(|p| (off_n..sim.agents.len()).find(|&k| sim.agents[k].p == p)).and_then(|k| slots[k])
    };
    let creeper = s.dcall.pressure == Pressure::Simulated;
    if let Some(me) = slot_of(s.tac.keep.send)
        && !blitzers.contains(&me)
        && let Some(k) = blitzers.iter().position(|b| creeper || (b.is_lb() == me.is_lb() && b.is_db() == me.is_db()))
    {
        blitzers[k] = me;
    }
    // Cover 0 is man on every receiver with no deep safety, and the rush is
    // the call's own (`calling::cover0_rush`, lane EG6); a man left over
    // robs the middle. It used to send the free safety and the Mike on top
    // of the double-A pair, seven rushers a snap (real Cover 0 brings 5.2
    // to 5.6).
    blitzers.retain(|b| slots.contains(&Some(*b)));
    // In simulated pressure the weak end drops into the flat; the end you
    // promised to rush every down never does (the other end drops).
    let dropper = if matches!(s.dcall.pressure, Pressure::Simulated | Pressure::FireZone) {
        let weak = if st > 0.0 { DSlot::RE } else { DSlot::LE };
        let other = if weak == DSlot::RE { DSlot::LE } else { DSlot::RE };
        Some(if slot_of(s.tac.keep.rush) == Some(weak) { other } else { weak })
    } else {
        None
    };

    // Near the goal the field shrinks: deep zones sit at the back of the end
    // zone and the underneath ones squeeze down with them.
    let zone = |spot: V2, deep: bool, width: f64| {
        let back = end_line() - 2.0;
        let room = back - los;
        let x = if deep {
            let landmark = los + (spot.x - los) * room_behind(&STAND_ROOM, los);
            landmark.min(back).min(los + DEEP_LINEUP * (end_line() - los))
        } else {
            spot.x.min(los + 0.55 * room)
        };
        Job::Zone { spot: v2(x, spot.y), deep, width, matched: false }
    };
    let side_y = |side: f64, from_sideline: f64| if side > 0.0 { width() - from_sideline } else { from_sideline };
    let deep_third = |side: f64| zone(v2(los + DEEP_THIRD, side_y(side, 9.5)), true, 14.0);
    let deep_mid = zone(v2(los + 17.0, by * 0.5 + mid() * 0.5), true, 18.0);
    let deep_half = |side: f64| zone(v2(los + 16.0, mid() + side * 9.5), true, 26.0);
    let quarter_out = |side: f64| zone(v2(los + DEEP_QUARTER, side_y(side, 9.0)), true, 13.0);
    let quarter_in = |side: f64| zone(v2(los + 13.0, mid() + side * 4.5), true, 13.0);
    // The curl to the flat is read off the widest receiver on his side, a
    // few yards inside him (`CURL_INSIDE`), never tighter to the ball than
    // `CURL_OFF`.
    let wide_off =
        |side: f64| recv.iter().map(|&r| (sim.agents[r].pos.y - by) * side).fold(f64::NEG_INFINITY, f64::max);
    let curl_off = [wide_off(-1.0), wide_off(1.0)].map(|w| (w - CURL_INSIDE).max(CURL_OFF));
    let curl_flat = |side: f64| {
        let off = curl_off[usize::from(side > 0.0)];
        zone(v2(los + CURL_DEPTH, (by + side * off).clamp(CURL_EDGE, width() - CURL_EDGE)), false, 12.0)
    };
    // The flat: from the sideline to about the numbers (it sat on the
    // numbers, right on top of the outside receiver's hitch).
    let flat = |side: f64| zone(v2(los + 4.0, side_y(side, 6.0)), false, 8.0);
    let hook = |side: f64| zone(v2(los + HOOK_DEPTH, by + side * 4.5), false, 9.0);
    let middle = zone(v2(los + MIDDLE_DEPTH, by), false, 9.0);

    let flip = if travel { -1.0 } else { 1.0 };
    let cb_side = |d: DSlot| flip * if d == DSlot::CBL { 1.0 } else { -1.0 };
    // How far out the widest man on the line stands on each side of the
    // ball (the offense's right, then its left): a blitzing back comes
    // round him.
    let mut end_out = [LAUNCH_NO_END; 2];
    let mut seen = [false; 2];
    for i in off_n..n {
        if slots[i].is_some_and(|d| d.is_line()) {
            let off = sim.agents[i].pos.y - by;
            let k = usize::from(off > 0.0);
            end_out[k] = if seen[k] { end_out[k].max(off.abs()) } else { off.abs() };
            seen[k] = true;
        }
    }
    for i in off_n..n {
        let d = slots[i].unwrap();
        if d.is_line() && Some(d) != dropper || blitzers.contains(&d) {
            let side = if sim.agents[i].pos.y > by { 1.0 } else { -1.0 };
            let (lane, contain) = if d.is_line() {
                (sim.agents[i].pos.y, if matches!(d, DSlot::LE | DSlot::RE) { side } else { 0.0 })
            } else {
                let end = if side > 0.0 { end_out[1] } else { end_out[0] };
                blitz_launch(sim, i, d, (los, by), side, end)
            };
            sim.agents[i].job = Job::Rush { lane, contain, mv: Move::Speed };
            continue;
        }
        if Some(d) == dropper {
            let side = if sim.agents[i].pos.y > by { 1.0 } else { -1.0 };
            sim.agents[i].job = curl_flat(side);
            continue;
        }
        let side_of = |sim: &Sim| if sim.agents[i].pos.y > by { 1.0 } else { -1.0 };
        sim.agents[i].job = if cov.is_man() {
            // Man: corners on the outside men, nickels on slots, safety and
            // linebackers on tight ends and backs; one deep player in Cover 1.
            match d {
                DSlot::CBL | DSlot::CBR => {
                    let side = cb_side(d);
                    match pick_wide(sim, &taken, side) {
                        Some(r) => {
                            taken.push(r);
                            man_job(sim, i, r)
                        }
                        None => hook(side),
                    }
                }
                DSlot::NCB | DSlot::DCB => {
                    let side = if (d == DSlot::NCB) == (st > 0.0) { 1.0 } else { -1.0 };
                    match pick_wide(sim, &taken, side).or_else(|| pick_wide(sim, &taken, -side)) {
                        Some(r) => {
                            taken.push(r);
                            man_job(sim, i, r)
                        }
                        None => middle.clone(),
                    }
                }
                DSlot::FS if cov != Coverage::Cover0 => {
                    if cov == Coverage::Cover2Man {
                        deep_half(-st)
                    } else {
                        deep_mid.clone()
                    }
                }
                DSlot::SS if cov == Coverage::Cover2Man => deep_half(st),
                // Cover 1 robber: the strong safety sits in the middle hole
                // at about ten yards, robbing crossers and digs.
                DSlot::SS if cov == Coverage::Cover1Robber => zone(v2(los + 9.5, by), false, 11.0),
                DSlot::Mike if s.dcall.spy => Job::Spy,
                // The linebackers inside take the backs, and a tight end
                // nobody has, once the backs and safeties have their men
                // (`backers_men`).
                DSlot::Mike | DSlot::Will => {
                    left.push(i);
                    middle.clone()
                }
                // The Sam and the safeties: a tight end first, then any
                // receiver left, a back who splits out for a safety; else
                // they rob the middle, or take the back when the
                // linebackers all rush.
                _ => {
                    let te = recv
                        .iter()
                        .copied()
                        .find(|r| {
                            !taken.contains(r)
                                && roles[*r].is_some_and(|x| matches!(x, ORole::TE | ORole::TE2 | ORole::TE3))
                        })
                        .or_else(|| recv.iter().copied().find(|r| !taken.contains(r)))
                        .or_else(|| split.filter(|b| d.is_db() && !taken.contains(b)));
                    match te {
                        Some(r) => {
                            taken.push(r);
                            man_job(sim, i, r)
                        }
                        None => {
                            left.push(i);
                            middle.clone()
                        }
                    }
                }
            }
        } else if d == DSlot::Mike && s.dcall.spy {
            Job::Spy
        } else {
            let lb_side = side_of(sim);
            let cov = if cov == Coverage::Cover3Match { Coverage::Cover3 } else { cov };
            match (cov, d) {
                (Coverage::Cover3, DSlot::CBL) => deep_third(1.0),
                (Coverage::Cover3, DSlot::CBR) => deep_third(-1.0),
                (Coverage::Cover3, DSlot::FS) => deep_mid.clone(),
                // With a nickel on the slot the strong safety drops to the hook.
                (Coverage::Cover3, DSlot::SS) => {
                    if slots.contains(&Some(DSlot::NCB)) {
                        hook(st)
                    } else {
                        curl_flat(st)
                    }
                }
                (Coverage::Cover3, DSlot::NCB) => curl_flat(st),
                (Coverage::Cover3, DSlot::DCB) => curl_flat(-st),
                (Coverage::Cover3, DSlot::Will) => {
                    if slots.contains(&Some(DSlot::DCB)) {
                        hook(-st)
                    } else {
                        curl_flat(-st)
                    }
                }
                (Coverage::Cover3, DSlot::Sam) => hook(st),
                (Coverage::Cover3, DSlot::Mike) => middle.clone(),
                (Coverage::Cover2 | Coverage::Tampa2, DSlot::CBL) => flat(1.0),
                (Coverage::Cover2 | Coverage::Tampa2, DSlot::CBR) => flat(-1.0),
                (Coverage::Cover2 | Coverage::Tampa2, DSlot::FS) => deep_half(-st),
                (Coverage::Cover2 | Coverage::Tampa2, DSlot::SS) => deep_half(st),
                (Coverage::Tampa2, DSlot::Mike) => zone(v2(los + 14.0, by), true, 12.0),
                (Coverage::Cover2, DSlot::Mike) => middle.clone(),
                (Coverage::Cover4, DSlot::CBL) => quarter_out(1.0),
                (Coverage::Cover4, DSlot::CBR) => quarter_out(-1.0),
                (Coverage::Cover4, DSlot::FS) => quarter_in(-st),
                (Coverage::Cover4, DSlot::SS) => quarter_in(st),
                (Coverage::Cover4, DSlot::Mike) => middle.clone(),
                (Coverage::Cover6, DSlot::CBL) => {
                    if st > 0.0 {
                        quarter_out(1.0)
                    } else {
                        flat(1.0)
                    }
                }
                (Coverage::Cover6, DSlot::CBR) => {
                    if st > 0.0 {
                        flat(-1.0)
                    } else {
                        quarter_out(-1.0)
                    }
                }
                (Coverage::Cover6, DSlot::SS) => quarter_in(st),
                (Coverage::Cover6, DSlot::FS) => deep_half(-st),
                (Coverage::Cover6, DSlot::Mike) => middle.clone(),
                (_, DSlot::NCB) => curl_flat(st),
                (_, DSlot::DCB) => curl_flat(-st),
                (_, DSlot::Sam) => hook(st),
                (_, DSlot::Will) => {
                    if matches!(cov, Coverage::Cover4 | Coverage::Cover6) && !slots.contains(&Some(DSlot::NCB)) {
                        curl_flat(-st)
                    } else {
                        hook(lb_side)
                    }
                }
                (_, DSlot::Mike) => middle.clone(),
                _ => middle.clone(),
            }
        };
    }
    if cov.is_man() {
        backers_men(sim, s, off_n, slots, roles, &taken, &left);
    }
    // A blown coverage (scheme-fit item 19): a coverage man who busts takes
    // the job of the coverage man nearest him and leaves his own man or area
    // to nobody, two on one and a receiver running free, as real busts are
    // (a missed switch, the wrong call heard). Before, a man defender played
    // a hook zone and a zone defender his own area shallower and narrower,
    // so the men around him still covered it and a bust cost nothing.
    // Busts are drawn before the jobs (`run_snap`); with nobody near him to
    // copy he loses his man where he stands.
    let covers = |j: &Job| matches!(j, Job::Man { .. } | Job::Zone { .. });
    for i in off_n..n {
        if !sim.agents[i].bust || !covers(&sim.agents[i].job) {
            continue;
        }
        let me = sim.agents[i].pos;
        let mate = (off_n..n)
            .filter(|&k| k != i && !sim.agents[k].bust && covers(&sim.agents[k].job))
            .min_by(|&a, &b| sim.agents[a].pos.dist(me).same_cmp(&sim.agents[b].pos.dist(me)));
        sim.agents[i].job = match mate.map(|k| sim.agents[k].job.clone()) {
            Some(Job::Man { target, .. }) => man_job(sim, i, target),
            Some(z) => z,
            None => Job::Zone { spot: me, deep: false, width: 6.0, matched: false },
        };
    }
    // Cover 3 match: underneath zones carry a vertical in their area like
    // man coverage (pattern matching).
    if cov == Coverage::Cover3Match {
        for i in off_n..n {
            if let Job::Zone { matched, .. } = &mut sim.agents[i].job {
                *matched = true;
            }
        }
    }
    // The bracket (topic 5.4): the deep help shades to the receiver the
    // staff fears; in man, the free safety doubles him over the top.
    if let Some(b) = s.tac.bracket.and_then(|p| (0..off_n).find(|&k| sim.agents[k].p == p)) {
        let ry = sim.agents[b].pos.y;
        // Where his route breaks, on a pass that sends him out.
        let brk = match (roles[b], s.call.kind) {
            (Some(role), PlayKind::Pass(c)) => {
                let at = sim.agents[b].pos;
                let out = if at.y >= s.ball_y { 1.0 } else { -1.0 };
                let route = route_in(super::playbook::drawn(c, s.call.inside), &s.call.formation, role);
                route.points(at, s.los, out).0.first().copied()
            }
            _ => None,
        };
        let helper = (off_n..n)
            .filter(|&i| matches!(sim.agents[i].job, Job::Zone { deep: true, .. }))
            .min_by(|&a, &c| (sim.agents[a].pos.y - ry).abs().same_cmp(&(sim.agents[c].pos.y - ry).abs()));
        if let Some(h) = helper {
            if cov.is_man() {
                // Over the top of him and reading the passer, `OVER_BREAK`
                // yards past his break and never deeper than the call has
                // him: he breaks on the ball the corner invites.
                let seen = sees_second(sim, roles, &s.call);
                if let Job::Zone { spot, .. } = &mut sim.agents[h].job {
                    let home = *spot;
                    let (top, y) = brk.map_or((home.x, ry), |k| (k.x + OVER_BREAK, k.y));
                    spot.x = top.max(s.los + OVER_LEAST).min(home.x.max(s.los + OVER_LEAST));
                    spot.y += DOUBLE_OVER * (y - spot.y);
                    let from = home - *spot;
                    sim.doubled = Some(Double { man: b, help: h, seen, from });
                }
            } else if let Job::Zone { spot, .. } = &mut sim.agents[h].job {
                spot.y += 0.35 * (ry - spot.y);
                spot.x += 1.0;
            }
        }
        // In zone the man underneath leans to where his route breaks, as he
        // does against a play that keeps hurting them (`sit_on_play`).
        if !cov.is_man() {
            let near = brk.and_then(|brk| {
                (off_n..n)
                    .filter_map(|i| match sim.agents[i].job {
                        Job::Zone { deep: false, spot, .. } => Some((i, spot.dist(brk), brk)),
                        _ => None,
                    })
                    .min_by(|x, y| x.1.same_cmp(&y.1))
            });
            if let Some((h, d, brk)) = near {
                let seen = sees_second(sim, roles, &s.call);
                if let Job::Zone { spot, .. } = &mut sim.agents[h].job {
                    let pull = DOUBLE_ZONE * (-(d / super::repeat::HELP_NEAR).same_powi(2)).same_exp();
                    let lean = (brk - *spot).scale(pull);
                    *spot = *spot + lean;
                    sim.doubled = Some(Double { man: b, help: h, seen, from: lean.scale(-1.0) });
                }
            }
        }
    }
    sit_on_play(sim, s, roles, off_n);
    // Bunch and stack (topic 1): stacked receivers pick man defenders off
    // each other, unless the defenders banjo (switch by an in-out rule),
    // which smart ones do. A man trailing a receiver in motion across starts
    // a step behind.
    if cov.is_man() {
        let bunched = matches!(s.call.formation.set, Set::Bunch | Set::Stack);
        let db_pr = (off_n..n).filter(|&i| sim.agents[i].label == "CB").map(|i| sim.agents[i].a(Attr::PlayRecognition));
        let (sum, cnt) = db_pr.fold((0.0, 0.0), |a, x| (a.0 + x, a.1 + 1.0));
        let banjo = sim.rng.chance(clamp(0.25 + 0.01 * (sum / f64::max(cnt, 1.0) - 60.0), 0.05, 0.75));
        let moving = if matches!(s.call.formation.motion, Motion::Across | Motion::Jet) {
            s.call.formation.motion_man().and_then(|r| roles.iter().position(|x| *x == Some(r)))
        } else {
            None
        };
        for i in off_n..n {
            let Job::Man { target, .. } = sim.agents[i].job else { continue };
            let tp = sim.agents[target].pos;
            let stacked = bunched
                && (0..off_n).any(|k| {
                    k != target && roles[k].is_some_and(|r| r.is_receiver()) && sim.agents[k].pos.dist(tp) < 3.0
                });
            let mut add = 0.0;
            if stacked && !banjo {
                add += 0.15 + 0.1 * sim.rng.next();
                // Off the line, nobody presses a bunch.
                sim.agents[i].pos.x = sim.agents[i].pos.x.max(los + 3.0);
            }
            if Some(target) == moving {
                add += 0.1;
            }
            if let Job::Man { lag, .. } = &mut sim.agents[i].job {
                *lag += add;
            }
        }
    }
    // Stunts (topic 1): two rushers cross; the penetrator goes first into
    // his partner's lane and the looper comes behind him. A line that has
    // played together passes it off (topic 4.9).
    if s.dcall.stunt != Stunt::None {
        let mut side = if sim.rng.chance(0.5) { 1.0 } else { -1.0 };
        // Free him up (the promises on usage): the stunt goes to his side.
        if let Some(d) =
            s.tac.keep.free_up.and_then(|p| (off_n..n).find(|&k| sim.agents[k].p == p)).and_then(|k| slots[k])
        {
            match d {
                DSlot::LE | DSlot::DTL => side = 1.0,
                DSlot::RE | DSlot::DTR => side = -1.0,
                _ => {}
            }
        }
        let on_side = |d: DSlot| match d {
            DSlot::LE | DSlot::DTL => side > 0.0,
            DSlot::RE | DSlot::DTR => side < 0.0,
            _ => false,
        };
        let find = |want: &dyn Fn(DSlot) -> bool| (off_n..n).find(|&i| slots[i].is_some_and(|d| want(d) && on_side(d)));
        let end = find(&|d| matches!(d, DSlot::LE | DSlot::RE));
        let tackle = find(&|d| matches!(d, DSlot::DTL | DSlot::DTR));
        let pair = match s.dcall.stunt {
            Stunt::TackleEnd => tackle.zip(end),
            Stunt::EndTackle => end.zip(tackle),
            _ => {
                let a = (off_n..n).find(|&i| slots[i] == Some(DSlot::DTL));
                let b = (off_n..n).find(|&i| slots[i] == Some(DSlot::DTR));
                a.zip(b)
            }
        };
        if let Some((pen, lp)) = pair
            && let (Job::Rush { lane: l1, .. }, Job::Rush { lane: l2, .. }) =
                (sim.agents[pen].job.clone(), sim.agents[lp].job.clone())
        {
            if let Job::Rush { lane, .. } = &mut sim.agents[pen].job {
                *lane = l2;
            }
            if let Job::Rush { lane, .. } = &mut sim.agents[lp].job {
                *lane = l1;
            }
            sim.agents[lp].hold_until = 0.45;
            sim.stunt = Some((pen, lp));
        }
    }
    // Press at the line (topic 3): a jam battle off the snap.
    jam_at_line(sim, off_n, n, los);
}

/// The jam at the line (value model engine fix, 2026-12-11; sizes proposed,
/// not confirmed). A press man's jam and his man's release are one battle,
/// read rep by rep against the level's typical receiver and corner at their
/// spots, so a typical rep is an even fight. Its margin is in rating points
/// with `PRESS_LUCK` points of luck (one standard deviation), and how clearly
/// it was won (the margin over `PRESS_LUCK`) moves each part of the rep a
/// little more: nothing in it jumps at a line. Before it, the jam changed
/// the rep only past 9 points either way (a release 0.45 s late, or a lag
/// 0.3 s longer that a straight stem never feels).
const PRESS_LUCK: f64 = 9.0;
/// Seconds his release runs late for each luck the corner won by, at most
/// `PRESS_HOLD_MAX`: his hands are on him and the route's timing is gone.
const PRESS_HOLD: f64 = 0.4;
const PRESS_HOLD_MAX: f64 = 0.8;
/// Seconds sooner the corner who won it reads the break, for each luck he
/// won by, at most `PRESS_PHASE_MAX`: in phase, hip to hip, he feels it.
const PRESS_PHASE: f64 = 0.3;
const PRESS_PHASE_MAX: f64 = 0.6;
/// Seconds a corner beaten clean stays off balance once his man comes off
/// his release, for each luck he lost by, at most `PRESS_BEATEN_MAX` (`defend`,
/// `Agent::hold_until`): his man goes by, and from a step behind his trail
/// is his own. A longer stall lifted NFL points: 0.3 s a luck added 0.25 a
/// team game (8,000 games on each of two seeds).
const PRESS_BEATEN: f64 = 0.25;
const PRESS_BEATEN_MAX: f64 = 0.5;

/// The jam at the line (`PRESS_LUCK`): a press man's hands and feet against
/// his man's release, rep by rep (`Attr::Press` against `Attr::Release`).
/// On a run it is fought and changes nothing: only a route's release and its
/// man's trail move.
fn jam_at_line(sim: &mut Sim, off_n: usize, n: usize, los: f64) {
    for i in off_n..n {
        let Job::Man { target, .. } = sim.agents[i].job else { continue };
        if sim.agents[i].pos.x - los >= 2.0 {
            continue;
        }
        let (d, r) = (&sim.agents[i], &sim.agents[target]);
        // Dynamic Links at the line: Length lands the jam (or keeps the
        // receiver's frame clean), Sudden slips it. Flaws and tools at the
        // line (individual practice): one release or a release package, a
        // corner who lunges or mirrors, each its points on release or press.
        use crate::craft::Craft;
        let rel = 0.55 * r.a(Attr::Release)
            + 0.25 * r.a(Attr::Agility)
            + 0.2 * r.a(Attr::Strength)
            + sim.link(target, &[Link::Sudden, Link::Length]);
        let jam = 0.55 * d.a(Attr::Press)
            + 0.25 * d.a(Attr::Strength)
            + 0.2 * d.a(Attr::Agility)
            + sim.link(i, &[Link::Length, Link::Sudden]);
        let rel = rel + 0.55 * (sim.craft_at(target, Craft::OneRelease) + sim.craft_at(target, Craft::ReleasePackage));
        let lunge = sim.craft_at(i, Craft::Lunges);
        let jam = jam + 0.55 * (lunge + sim.craft_at(i, Craft::MirrorPress));
        // The typical rep at this level: the typical receiver at his spot
        // against the typical corner at his.
        let ts = |p: usize, a: Attr| super::synthetic::typical_starter(sim.level, sim.player(p).position, a);
        let even =
            0.55 * ts(target, Attr::Release) + 0.25 * ts(target, Attr::Agility) + 0.2 * ts(target, Attr::Strength)
                - (0.55 * ts(i, Attr::Press) + 0.25 * ts(i, Attr::Strength) + 0.2 * ts(i, Attr::Agility));
        let x = rel - jam - even + PRESS_LUCK * gauss(sim.rng);
        // A lunge that misses leaves him beaten cleaner.
        let x = if x > 0.0 { x - 2.0 * lunge * (x / PRESS_LUCK).min(1.0) } else { x };
        let z = x / PRESS_LUCK;
        let Job::Route { release_delay, .. } = &mut sim.agents[target].job else { continue };
        if z < 0.0 {
            // His hands are on him: the release is held, and he rides him
            // in phase, so he feels the break sooner.
            *release_delay += (PRESS_HOLD * -z).min(PRESS_HOLD_MAX);
            if let Job::Man { lag, .. } = &mut sim.agents[i].job {
                *lag -= (PRESS_PHASE * -z).min(PRESS_PHASE_MAX);
            }
        } else {
            // Beaten clean: off balance as his man comes off the release.
            let off = *release_delay;
            sim.agents[i].hold_until = off + (PRESS_BEATEN * z).min(PRESS_BEATEN_MAX);
        }
    }
}

/// Seconds of his sprint a blitzer is ahead at the snap for each 10 points
/// of Blitzing over his level's typical man at his position, or late below
/// him (scheme-fit item 21). Proposed, not confirmed.
const BLITZ_JUMP: f64 = 0.1;

/// The blitz's creep (realism audit item 3, the pass rush lane; sizes
/// proposed, not confirmed). A blitzer walks up through the cadence, as
/// every blitz is coached: a linebacker to `LAUNCH_LB` yards off the ball in
/// his own gap, a nickel or a corner to `LAUNCH_BACK` yards off it and a
/// safety to `LAUNCH_SAFETY`. A back who stands wider than the end on his
/// side comes in to `LAUNCH_WIDE` yards outside him, and his lane is
/// `BACK_LANE` outside the end, so he turns the corner as an end does.
/// `LAUNCH_NO_END` is the end's spot on a side with no man on the line.
///
/// A blitzer used to start flat-footed from his coverage spot, 4.5 to 12.5
/// yards off the ball and a nickel 8 yards wide, and a back ran straight up
/// the field in his own lane before he turned in: a free linebacker reached
/// the passer about 2.0 s after the snap and a free nickel about 2.4 s,
/// when the ball was gone.
const LAUNCH_LB: f64 = 3.0;
const LAUNCH_BACK: f64 = 2.5;
const LAUNCH_SAFETY: f64 = 3.0;
const LAUNCH_WIDE: f64 = 3.0;
const BACK_LANE: f64 = 0.8;
const LAUNCH_NO_END: f64 = 3.0;

/// Moves blitzer `i` to where he comes from (`LAUNCH_LB` and the rest) and
/// gives his lane and the side he keeps contain on (0 inside the end):
/// `spot` is the line of scrimmage and the ball's spot across the field,
/// `side` his side of the ball and `end` how far out the end on it stands.
fn blitz_launch(sim: &mut Sim, i: usize, d: DSlot, spot: (f64, f64), side: f64, end: f64) -> (f64, f64) {
    let (los, by) = spot;
    let a = &mut sim.agents[i];
    let depth = a.pos.x - los;
    if d.is_lb() {
        a.pos.x = los + depth.min(LAUNCH_LB);
        return (a.pos.y, 0.0);
    }
    let to = if matches!(d, DSlot::FS | DSlot::SS) { LAUNCH_SAFETY } else { LAUNCH_BACK };
    a.pos.x = los + depth.min(to);
    let out = (a.pos.y - by) * side;
    if out <= end {
        // Inside the end: he comes through his own gap.
        return (a.pos.y, 0.0);
    }
    a.pos.y = by + side * out.min(end + LAUNCH_WIDE);
    (by + side * (end + BACK_LANE).min(out), side)
}

/// Timing the snap (scheme-fit item 21): a blitzer who times the cadence
/// is already moving at the snap, `BLITZ_JUMP` seconds of his sprint a ten
/// points of Blitzing over his level's typical man at his position, and one
/// below him leaves as late, creeping up until then (`hold_until`). The
/// typical man starts at the snap, as every blitzer did.
fn blitz_timing(sim: &mut Sim, off_n: usize, los: f64) {
    for i in off_n..sim.agents.len() {
        if !matches!(sim.agents[i].job, Job::Rush { .. }) || !super::sim::blitzer(sim.agents[i].label) {
            continue;
        }
        let typ = super::synthetic::typical(sim.level, sim.player(i).position, Attr::Blitzing);
        let jump = BLITZ_JUMP * (sim.agents[i].a(Attr::Blitzing) - typ) / 10.0;
        let a = &mut sim.agents[i];
        let Job::Rush { lane, .. } = a.job else { continue };
        if jump > 0.0 {
            let v0 = RUSH_PACE.0 * a.vmax * (1.0 - (-jump / a.tau.max(0.05)).same_exp());
            a.vel = (v2(los, lane) - a.pos).norm().scale(v0);
        } else if jump < 0.0 {
            a.hold_until = -jump;
        }
    }
}

/// Which linebacker the coordinator sends (L1): real Mikes, Sams and Wills
/// rush about as often (pressures 0.74%, 0.77% and 0.72% of snaps), the
/// heavier man more (+0.37 pts of blitzes per 10 lb at the same draft slot)
/// and the long-armed man less (-0.21 pts an inch), with his Blitzing.
fn lb_blitzer(sim: &mut Sim, s: &Snap, off_n: usize, slots: &[Option<DSlot>]) -> DSlot {
    let men: Vec<(DSlot, f64)> = (off_n..sim.agents.len())
        .filter_map(|i| {
            let d = slots[i]?;
            if !d.is_lb() {
                return None;
            }
            let g = &s.teams[1][sim.agents[i].p];
            let (_, tw, ta) = super::synthetic::typical_body(sim.level, g.position);
            let tb = super::synthetic::typical(sim.level, g.position, Attr::Blitzing);
            // Weights 0.1 per 10 lb, -0.04 an inch of arm and 0.2 per 10
            // points of Blitzing; the Sam a little more (proposed, not
            // confirmed).
            let x = 0.1 * (g.weight - tw) / 10.0 - 0.04 * (g.arm - ta)
                + 0.2 * (sim.agents[i].a(Attr::Blitzing) - tb) / 10.0;
            let base = if d == DSlot::Sam { 1.1 } else { 1.0 };
            Some((d, base * x.same_exp()))
        })
        .collect();
    if men.is_empty() {
        return if slots.contains(&Some(DSlot::Will)) { DSlot::Will } else { DSlot::Mike };
    }
    sim.rng.weighted(&men)
}

/// The strong safety's share of the back blitzes (the inside rushers and blitzers lane):
/// the strong safety at `SS_BLITZ` times the nickel's weight, a man of the
/// same body. Real NFL safeties blitz 3.12 times a team game and corners
/// 1.40 (Pro Football Reference 2018-24, by PFF's position, the nickel among
/// the corners); the nickel went about three times as often as the strong
/// safety (0.35), so the NFL test league's safeties blitzed 1.09 times a
/// team game and its corners 1.00. At 1.2, with the blitz calls' mix
/// (`calling::BLITZ_LB`, `BLITZ_DB`) and the creeper (`SIM_DB`), 3.20 and
/// 1.36. Proposed, not confirmed.
const SS_BLITZ: f64 = 1.2;

/// The man a simulated pressure sends in the place of the end who drops:
/// a defensive back (the creeper off the nickel or a safety) on `SIM_DB` of
/// them, else a linebacker. It always sent a linebacker. Proposed, not
/// confirmed.
const SIM_DB: f64 = 0.5;

/// Which back the coordinator sends on a back blitz (C1): the nickel, else
/// the strong safety, as before; with a nickel on the field, his body
/// against the strong safety's (real corners blitz 20% less an inch of
/// height, and the same defense blitzes 2 pts more per 10 lb of corner
/// weight on the field).
fn db_blitzer(sim: &mut Sim, s: &Snap, off_n: usize, slots: &[Option<DSlot>]) -> DSlot {
    let find = |d: DSlot| (off_n..sim.agents.len()).find(|&i| slots[i] == Some(d));
    let (Some(n), Some(ss)) = (find(DSlot::NCB), find(DSlot::SS)) else {
        return if slots.contains(&Some(DSlot::NCB)) { DSlot::NCB } else { DSlot::SS };
    };
    let body = |i: usize| {
        let g = &s.teams[1][sim.agents[i].p];
        let (th, tw, _) = super::synthetic::typical_body(sim.level, g.position);
        0.22 * (g.weight - tw) / 10.0 - 0.2 * (g.height - th)
    };
    // Each by his body (weights 0.22 per 10 lb and -0.2 an inch; proposed,
    // not confirmed), the strong safety at `SS_BLITZ` of the nickel.
    let w_n = body(n).same_exp();
    let w_s = SS_BLITZ * body(ss).same_exp();
    sim.rng.weighted(&[(DSlot::NCB, w_n), (DSlot::SS, w_s)])
}

/// The flaws and tools in a man-to-man rep by the route's shape
/// (individual practice), as points on the receiver's route running and
/// the defender's man coverage: rounds his breaks on outs and comebacks,
/// tips every break, a sudden stop on comebacks and hitches; the corner
/// who opens his hips early against an inside break, the linebacker who
/// loses a back on the wheel.
fn route_craft(sim: &Sim, d: usize, r: usize) -> (f64, f64) {
    use crate::craft::Craft;
    let Job::Route { pts, .. } = &sim.agents[r].job else { return (0.0, 0.0) };
    if pts.len() < 2 {
        return (0.0, 0.0);
    }
    let (a, b) = (pts[0], pts[1]);
    let goal = sim.goal;
    let inside = (b.y - mid()).abs() + 1.0 < (a.y - mid()).abs();
    let outside = (b.y - mid()).abs() > (a.y - mid()).abs() + 1.0;
    let back = (b.x - a.x) * goal < -0.5;
    let mut rr = sim.craft(r, Craft::TipsBreaks);
    if outside || back {
        rr += sim.craft(r, Craft::RoundsBreaks);
    }
    if back {
        rr += sim.craft(r, Craft::SuddenStop);
    }
    let mut mc = 0.0;
    if inside {
        mc += sim.craft(d, Craft::OpensHips);
    }
    let deep = pts.last().is_some_and(|p| (p.x - sim.agents[r].pos.x) * goal > 10.0);
    if deep && matches!(sim.agents[r].label, "RB" | "FB") {
        mc += sim.craft(d, Craft::WheelLoss);
    }
    (rr, mc)
}

/// The defender charged with a throw, as the charters chart him (SIS for
/// PFR: the man responsible in the coverage, not the nearest one): the man
/// on the target in man coverage however far he trails; else the zone
/// defender whose zone the ball came down in, the nearest of them where
/// two zones meet; else the nearest defender within 4 yards of the catch
/// point (a busted zone, a robber, a man who left his own). A beaten man
/// used to drop out of the book once he trailed past 4 yards or a teammate
/// was nearer, so a slow-turning linebacker looked thrown at less (the
/// heavy Mike lane). Depth bands: an underneath zone holds a ball short of
/// 15 yards past the line, a deep zone one past 10 (proposed, not
/// confirmed).
fn charged(sim: &Sim, off_n: usize, tgt: usize, to: V2, los: f64) -> Option<usize> {
    let n = sim.agents.len();
    if let Some(k) = (off_n..n).find(|&k| matches!(sim.agents[k].job, Job::Man { target, .. } if target == tgt)) {
        return Some(k);
    }
    let depth = (to.x - los) * sim.goal;
    let in_zone = |k: usize| match sim.agents[k].job {
        Job::Zone { spot, deep, width, .. } => {
            (to.y - spot.y).abs() <= width / 2.0 && if deep { depth >= ZONE_DEEP_FROM } else { depth < ZONE_UNDER_TO }
        }
        _ => false,
    };
    let nearest = |pool: &mut dyn Iterator<Item = usize>| {
        pool.map(|k| (k, sim.agents[k].pos.dist(to))).min_by(|a, b| a.1.same_cmp(&b.1))
    };
    if let Some((k, _)) = nearest(&mut (off_n..n).filter(|&k| in_zone(k))) {
        return Some(k);
    }
    nearest(&mut (off_n..n)).filter(|&(_, d)| d < 4.0).map(|(k, _)| k)
}

/// Yards past the line an underneath zone holds a throw to (`charged`).
const ZONE_UNDER_TO: f64 = 15.0;
/// Yards past the line a deep zone holds a throw from (`charged`).
const ZONE_DEEP_FROM: f64 = 10.0;

/// The defenders with a man at the snap, as player indices
/// (`SnapResult::in_man`).
fn in_man(sim: &Sim, off_n: usize) -> Vec<usize> {
    (off_n..sim.agents.len())
        .filter(|&i| matches!(sim.agents[i].job, Job::Man { .. }))
        .map(|i| sim.agents[i].p)
        .collect()
}

/// The men a defender has in man coverage at the snap, kept on plays that
/// keep frames so the tape shows a blocker's route running where `man_job`
/// read it (`Notes::manned`; the tape showed it on every man call, and a
/// high school back in pass pro had a man on him on 49% of them).
fn note_manned(sim: &mut Sim, off_n: usize) {
    if sim.record.is_none() {
        return;
    }
    for i in off_n..sim.agents.len() {
        if let Job::Man { target, .. } = &sim.agents[i].job {
            let id = sim.agents[*target].id;
            if !sim.notes.manned.contains(&id) {
                sim.notes.manned.push(id);
            }
        }
    }
}

fn man_job(sim: &Sim, d: usize, r: usize) -> Job {
    let (da, ra) = (&sim.agents[d], &sim.agents[r]);
    // Reaction lag: route running against cover skill (topic 2). A tenth of
    // a second quicker than it was: man coverage was completed 72% of the
    // time in the NFL against about 57% real (Cover 0, 1 and 2-man,
    // engine_targets.json), proposed, not confirmed.
    // (A tenth quicker again with the plays and tactics build: man was
    // still completed 74% of the time against 57% real.)
    // The typical receiver against the typical man defender keeps the old
    // 0.0065 a point; only how far each is from his own position's typical
    // man reads at `MAN_LAG_RR` (minor bug 283).
    // The man defender's Man Coverage reads at `MAN_LAG_MC` about his
    // level's typical starter at his position (minor bug 283: at 0.02 about
    // the dressed man it moved the catch rate he allows 0.03 of real
    // starters' spread). No floor (scheme-fit item 18; it stopped at none,
    // 3 to 5 points above a typical starting corner against a typical
    // starting receiver, so past that a point only counted at the catch
    // point): below none he reads the break before it comes, that many
    // seconds ahead along his man's route (`cover_inner`).
    let t_rr = super::synthetic::typical(sim.level, sim.player(r).position, Attr::RouteRunning);
    let t_mc = super::synthetic::typical(sim.level, sim.player(d).position, Attr::ManCoverage);
    let s_mc = super::synthetic::typical_starter(sim.level, sim.player(d).position, Attr::ManCoverage);
    let gap_typ = t_rr - t_mc;
    let (rr_c, mc_c) = route_craft(sim, d, r);
    let lag = clamp(
        0.12 + 0.0065 * gap_typ + MAN_LAG_RR * (ra.a(Attr::RouteRunning) + rr_c - t_rr)
            - MAN_LAG_RR * (s_mc - t_mc)
            - MAN_LAG_MC * (da.a(Attr::ManCoverage) + mc_c - s_mc)
            + 0.003 * (ra.a(Attr::Agility) - (0.6 * da.a(Attr::Agility) + 0.4 * da.a(Attr::Flexibility))),
        f64::NEG_INFINITY,
        0.75,
    );
    // His weight is not on his read: a heavier man turns and runs later
    // through his body alone (`grip`, `cut` and the brake, fit to the
    // combine's 3-cone and shuttle by weight), as every coverage man does.
    // A linebacker's weight used to add a tenth of a second here every
    // 10 lb as well (L2, bug 307), so a heavier Mike paid twice: 0.11
    // points a game per 10 lb like for like, real 0.01 (the heavy Mike
    // hips lane, `docs/match-engine.md`).
    let cushion = (da.pos.x - ra.pos.x).max(0.5);
    Job::Man { target: r, cushion, lag }
}

/// The defenders in the box: within 7 yards of the line and 7.5 of the ball.
fn box_count(sim: &Sim, los: f64, by: f64) -> u8 {
    sim.agents.iter().filter(|a| a.side == 1 && a.pos.x < los + 7.0 && (a.pos.y - by).abs() < 7.5).count() as u8
}

/// Whether the back in the gun sets on the strong side of the quarterback.
/// Where he stands follows the call: on a straight dropback away from the
/// side with more receivers, where the protection is short, on play action
/// and a run-pass option mostly toward it, on a run and behind an even set
/// either side alike. On the zone read he stands opposite the way he runs,
/// so his path crosses the quarterback and the man he reads is on his side.
/// `align` stands him on the weak side, where he used to be on every snap.
fn sets_strong(s: &Snap, rng: &mut Rng) -> bool {
    let f = &s.call.formation;
    let beside = f.backfield == Backfield::Shotgun
        && f.set != Set::Empty
        && f.personnel != Personnel::Flex
        && f.motion_man() != Some(ORole::RB)
        && s.drill == Drill::Team;
    if !beside {
        return false;
    }
    let side = if f.strength > 0.0 { 1.0 } else { -1.0 };
    let more = match s.call.kind {
        PlayKind::Run(RunConcept::ZoneRead) | PlayKind::Rpo(RunConcept::ZoneRead, _) => return s.call.dir * side < 0.0,
        // The option's back has his own path (`option`).
        PlayKind::Run(rc) | PlayKind::Rpo(rc, _) if rc.read_front() || rc == RunConcept::SpeedOption => return false,
        PlayKind::Rpo(..) => STRONG_RPO,
        PlayKind::Pass(_) if s.call.play_action() => STRONG_FAKE,
        PlayKind::Pass(_) => STRONG_DROP,
        _ => 0.5,
    };
    let lean: f64 = s
        .offense
        .iter()
        .filter(|(r, _)| r.is_receiver())
        .map(|&(r, _)| (align(f, r, s.los, s.ball_y).y - s.ball_y).same_signum() * side)
        .sum();
    let strong = if lean > 0.5 {
        more
    } else if lean < -0.5 {
        1.0 - more
    } else {
        0.5
    };
    rng.chance(strong)
}

/// How often a back in the gun stands on the side with more receivers: on a
/// straight dropback, on play action and on a run-pass option. Read on the
/// NFL's own player tracking (2022, weeks 1 to 9); proposed, not confirmed.
const STRONG_DROP: f64 = 0.14;
const STRONG_FAKE: f64 = 0.66;
const STRONG_RPO: f64 = 0.68;

/// The men the linebackers take in man coverage: the back, a fullback, and a
/// tight end the backs and safeties left (the robber call and two-man under
/// give both safeties other jobs). Each takes the man nearest his side, no
/// two crossing (`pair_in_order`), and who has the back is his side's
/// linebacker (`back_side`). Whoever has nobody robs the middle; with every
/// linebacker rushing, spying or on a man, a safety or the Sam still free
/// takes who is left, and on the robber call and two-man under the strong
/// safety comes down for a man still open.
///
/// The first linebacker in the list, the Mike, used to take the back on
/// every snap he didn't rush, whichever side the back stood on, a fullback
/// was nobody's, and with both safeties on other jobs nobody had the tight
/// end on two in three.
fn backers_men(
    sim: &mut Sim,
    s: &Snap,
    off_n: usize,
    slots: &[Option<DSlot>],
    roles: &[Option<ORole>],
    taken: &[usize],
    left: &[usize],
) {
    let by = s.ball_y;
    let (mut backers, mut rest): (Vec<usize>, Vec<usize>) =
        left.iter().copied().partition(|&i| slots[i].is_some_and(|d| matches!(d, DSlot::Mike | DSlot::Will)));
    // Short of men, the strong safety comes down for one nobody else can
    // take: the robber off the hole, and two-man under becomes man free.
    if matches!(s.dcall.coverage, Coverage::Cover1Robber | Coverage::Cover2Man) {
        rest.extend(
            (off_n..sim.agents.len())
                .find(|&i| slots[i] == Some(DSlot::SS) && matches!(sim.agents[i].job, Job::Zone { .. })),
        );
    }
    // Who is open and where he will be as they see it: the receivers left,
    // the back, the fullback. Short of men, the fullback is left first.
    let empty = s.call.formation.set == Set::Empty;
    let mut open: Vec<(usize, f64)> = (0..off_n)
        .filter(|i| !taken.contains(i) && roles[*i].is_some_and(|r| r.is_receiver()))
        .map(|i| (i, sim.agents[i].pos.y))
        .collect();
    let ends = open.len();
    for (role, out) in [(ORole::RB, BACK_OUT), (ORole::FB, FULLBACK_OUT)] {
        let Some(i) = (0..off_n).find(|&i| roles[i] == Some(role) && !taken.contains(&i)) else { continue };
        open.push((i, if empty { sim.agents[i].pos.y } else { by + out * draw_side(sim, i, by) }));
    }
    open.truncate(backers.len() + rest.len());
    // The linebackers have the backs first; a safety left over helps on a
    // tight end.
    let ends = ends.min(open.len());
    open.rotate_left(ends);
    let over = open.split_off(open.len().min(backers.len()));
    backers.sort_by(|&a, &b| sim.agents[a].pos.y.same_cmp(&sim.agents[b].pos.y));
    open.sort_by(|a, b| a.1.same_cmp(&b.1));
    let at: Vec<f64> = backers.iter().map(|&i| sim.agents[i].pos.y).collect();
    let men: Vec<f64> = open.iter().map(|m| m.1).collect();
    for (k, m) in pair_in_order(&at, &men, None, by).into_iter().enumerate() {
        if let Some((r, y)) = m.map(|j| open[j]) {
            let i = backers[k];
            // He walks out over a back who splits out, seen before the snap.
            if empty && roles[r] == Some(ORole::RB) {
                sim.agents[i].pos.y = y - WALK_IN * (y - by).same_signum();
            }
            sim.agents[i].job = man_job(sim, i, r);
        }
    }
    for (i, (r, _)) in rest.into_iter().zip(over) {
        sim.agents[i].job = man_job(sim, i, r);
    }
}

/// The side whose linebacker has a back in man coverage, from where he sets
/// and where his route takes him first (+1 the offense's left, -1 its
/// right, 0 straight behind the ball or staying in), and how often it is
/// that side. The linebacker on the side he sets to has him; when his route
/// takes him across the formation they pass him off about half the time, and
/// the rest of the time the first one runs with him. A back straight behind
/// the quarterback belongs to the side he comes out on, called right most of
/// the time.
pub(crate) fn back_side(set: f64, out: f64) -> (f64, f64) {
    if set == 0.0 {
        return if out == 0.0 { (1.0, 0.5) } else { (out, BACK_BEHIND) };
    }
    (set, if out == -set { BACK_CROSS } else { BACK_SET })
}

/// `back_side` drawn for this snap.
fn draw_side(sim: &mut Sim, b: usize, by: f64) -> f64 {
    let off = |y: f64| if (y - by).abs() < 0.5 { 0.0 } else { (y - by).same_signum() };
    let set = off(sim.agents[b].pos.y);
    // Where his route takes him first.
    let out = match &sim.agents[b].job {
        Job::Route { pts, .. } => pts.iter().find(|p| (p.y - by).abs() > OUT_THERE).map_or(0.0, |p| off(p.y)),
        _ => 0.0,
    };
    let (side, holds) = back_side(set, out);
    if sim.rng.chance(holds) { side } else { -side }
}

/// How often the linebacker on his side has the back in man coverage: set
/// beside the quarterback and staying or going out there, set there with a
/// route across, and straight behind him with a route to that side. Read on
/// the NFL's own player tracking; proposed, not confirmed.
const BACK_SET: f64 = 0.94;
const BACK_CROSS: f64 = 0.5;
const BACK_BEHIND: f64 = 0.73;
/// How far to his side a back and a fullback count when the linebackers
/// share out who is there, yards.
const BACK_OUT: f64 = 3.0;
const FULLBACK_OUT: f64 = 2.0;
/// A back's route has a side once it is this far from the ball, yards.
const OUT_THERE: f64 = 2.5;
/// How far inside a split back his linebacker walks out, yards.
const WALK_IN: f64 = 0.8;

/// Pass protection, big on big: the linemen take the men rushing from the
/// line of scrimmage in order across the formation, no two crossing, the
/// pairing that leaves the least ground to cover, so the widest rusher is
/// the tackle's however wide he lines up and a guard is never sent outside
/// his tackle. A lineman left without one takes a blitzer coming through
/// his reach; backs and tight ends kept in take what is left, and a man
/// left after that is free, the quarterback's hot. A lineman who busts
/// leaves his man to nobody.
///
/// Each lineman used to take the nearest man not yet taken, from one
/// sideline to the other and only inside `PRO_REACH`: against an over front
/// a tackle took the 3-technique, the guard beside him was sent out to the
/// end, and a wide end was nobody's. On the world's NFL clubs no blocker
/// was given the edge on 14% of his rushes, and those rushes held 0.35 of
/// the edges' 0.81 sacks a team game (realism audit item 3, the blitz
/// lane).
fn pass_protection(sim: &mut Sim, off_n: usize, slots: &[Option<DSlot>], ball_y: f64) {
    let n = sim.agents.len();
    let mut rushers: Vec<usize> = (off_n..n).filter(|&i| matches!(sim.agents[i].job, Job::Rush { .. })).collect();
    rushers.sort_by(|&a, &b| sim.agents[a].pos.y.same_cmp(&sim.agents[b].pos.y));
    let mut blockers: Vec<usize> = (0..off_n)
        .filter(|&i| matches!(sim.agents[i].job, Job::PassBlock { .. }) && is_line(sim.agents[i].label))
        .collect();
    blockers.sort_by(|&a, &b| sim.agents[a].pos.y.same_cmp(&sim.agents[b].pos.y));
    let mut taken = vec![false; n];
    let ys = |sim: &Sim, v: &[usize]| v.iter().map(|&i| sim.agents[i].pos.y).collect::<Vec<f64>>();
    let on_line = |r: usize| slots[r].is_some_and(|d| d.is_line());
    // The men on the line of scrimmage first.
    let down: Vec<usize> = rushers.iter().copied().filter(|&r| on_line(r)).collect();
    let pairs = pair_in_order(&ys(sim, &blockers), &ys(sim, &down), None, ball_y);
    let mut spare: Vec<usize> = Vec::new();
    for (k, &b) in blockers.iter().enumerate() {
        if sim.agents[b].bust {
            continue;
        }
        match pairs[k] {
            Some(j) => {
                taken[down[j]] = true;
                sim.agents[b].job = Job::PassBlock { target: Some(down[j]) };
            }
            None => spare.push(b),
        }
    }
    // A lineman with no man on the line takes a blitzer through his reach.
    let blitz: Vec<usize> = rushers.iter().copied().filter(|&r| !on_line(r)).collect();
    let pairs = pair_in_order(&ys(sim, &spare), &ys(sim, &blitz), Some(PRO_REACH), ball_y);
    for (k, &b) in spare.iter().enumerate() {
        if let Some(j) = pairs[k] {
            taken[blitz[j]] = true;
            sim.agents[b].job = Job::PassBlock { target: Some(blitz[j]) };
        }
    }
    protect_rest(sim, off_n, &rushers, &mut taken);
}

/// Blockers and rushers paired in order across the formation (each list's
/// spots across the field, sorted the same way), nobody crossing a
/// teammate: as many rushers taken as the blockers can take, then the least
/// ground to cover in all. `reach` is how far across a blocker goes for his
/// man (none: as far as it takes); a rusher left over is the one farthest
/// from the ball at `ball_y`, the inside men being the nearer danger. Gives
/// each blocker's rusher, as his place in `rush`.
pub(crate) fn pair_in_order(block: &[f64], rush: &[f64], reach: Option<f64>, ball_y: f64) -> Vec<Option<usize>> {
    let (m, k) = (block.len(), rush.len());
    // A rusher left free costs more than any ground covered, the wider man
    // a little less.
    let left = |j: usize| 1000.0 - (rush[j] - ball_y).abs();
    let step = |i: usize, j: usize| {
        let d = (block[i] - rush[j]).abs();
        if reach.is_some_and(|r| d >= r) { f64::INFINITY } else { d }
    };
    // cost[i][j]: the first i blockers against the first j rushers.
    let mut cost = vec![vec![0.0f64; k + 1]; m + 1];
    for j in 1..=k {
        cost[0][j] = cost[0][j - 1] + left(j - 1);
    }
    for i in 1..=m {
        for j in 1..=k {
            cost[i][j] =
                (cost[i - 1][j - 1] + step(i - 1, j - 1)).min(cost[i - 1][j]).min(cost[i][j - 1] + left(j - 1));
        }
    }
    let mut out = vec![None; m];
    let (mut i, mut j) = (m, k);
    while i > 0 && j > 0 {
        if cost[i][j] == cost[i - 1][j - 1] + step(i - 1, j - 1) {
            out[i - 1] = Some(j - 1);
            i -= 1;
            j -= 1;
        } else if cost[i][j] == cost[i - 1][j] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    out
}

/// Backs and tight ends in protection take what's left, inside first.
fn protect_rest(sim: &mut Sim, off_n: usize, rushers: &[usize], taken: &mut [bool]) {
    let others: Vec<usize> = (0..off_n)
        .filter(|&i| matches!(sim.agents[i].job, Job::PassBlock { target: None }) && !is_line(sim.agents[i].label))
        .collect();
    for b in others {
        let by = sim.agents[b].pos.y;
        if let Some(r) = rushers
            .iter()
            .copied()
            .filter(|&r| !taken[r])
            .min_by(|&x, &y| (sim.agents[x].pos.y - by).abs().same_cmp(&(sim.agents[y].pos.y - by).abs()))
            && !sim.agents[b].bust
        {
            taken[r] = true;
            sim.agents[b].job = Job::PassBlock { target: Some(r) };
        }
    }
    // A back on a check-release has the first man still free, the nearest
    // to him (he stands behind the ball, so from the inside out): he steps
    // up and blocks him when he reads that he is coming (`picks_up`), and
    // runs his route when nobody is left or he misses it (realism audit item
    // 3, the pass rush). He used to read only a man already within a few
    // yards of him and the passer while he waited (`blitz_threat`), so a
    // linebacker the line left him came free on one blitz in nine. A back
    // whose route is in the call (the angle, the flat) runs it, and the
    // passer throws hot (`hot_snap`).
    let checks: Vec<usize> =
        (0..off_n).filter(|&i| matches!(sim.agents[i].job, Job::Route { name: "check-release", .. })).collect();
    for b in checks {
        let by = sim.agents[b].pos.y;
        let Some(r) = rushers
            .iter()
            .copied()
            .filter(|&r| !taken[r])
            .min_by(|&x, &y| (sim.agents[x].pos.y - by).abs().same_cmp(&(sim.agents[y].pos.y - by).abs()))
        else {
            break;
        };
        if !sim.agents[b].bust {
            note_eyes(sim, b);
            if picks_up(sim, b, r) {
                taken[r] = true;
                sim.agents[b].job = Job::PassBlock { target: Some(r) };
            }
        }
    }
}

/// How far across a pass blocker reaches for his man at the snap, yards.
const PRO_REACH: f64 = 3.2;

/// The vertical set (realism audit item 3, the four-man rush): where a pass
/// blocker sets against a man coming round the edge. He kicks back to
/// `SET_DEPTH` of the way from the line of scrimmage at `los` to the depth
/// of the passer's launch point `launch`, onto the line from the rusher at
/// `rusher` to it, and lets him come (the offense's backfield is below
/// `los`). None once the rusher is within half a yard of that depth: the
/// blocker then takes him where he is, mirroring him as before.
///
/// He used to mirror an end from the snap at the line, as he mirrors a man
/// over him: on world seed 321's NFL clubs the two met 0.8 s after the snap
/// with the end 0.65 yards past the line and 6.8 from the passer, and an
/// end who won came off 5.5 yards from him, in front of his eyes, so he
/// threw. Ends had 2.7 pressures and 0.53 sacks a team game as PFR counts
/// them (real 4.7 and 1.27, ends with edges listed as linebackers) and
/// tackles 4.3 and 0.83 (2.1 and 0.52). Real tackles set back against a
/// wide rusher, and the two meet two or three yards behind the line. At
/// 0.3 they meet 1.2 s after the snap, the end 2.1 yards past the line.
/// Deeper sets gave the ends more, but the world's long-armed power end ran
/// further past the best real seasons: 22.7 sacks a season at 0.3, 23.6 at
/// 0.35 and 29.7 at 0.4 (19.2 before), the best season a year 23.9, 25.8
/// and 30.1 (23.8 before, real 19.4). Proposed, not confirmed.
pub(crate) fn set_spot(los: f64, launch: V2, rusher: V2) -> Option<V2> {
    let at = los - SET_DEPTH * (los - launch.x).max(0.0);
    if rusher.x <= at + 0.5 {
        return None;
    }
    let k = (rusher.x - at) / (rusher.x - launch.x).max(0.1);
    Some(v2(at, rusher.y + k * (launch.y - rusher.y)))
}

/// The vertical set's depth, a share of the way from the line to the
/// launch point (`set_spot`), and the pace he kicks back at, a share of his
/// top speed (proposed, not confirmed).
const SET_DEPTH: f64 = 0.3;
const SET_PACE: f64 = 0.4;

/// The spare man in pass protection helps where the trouble is (realism
/// audit item 3, the four-man rush): a block whose rusher has w above
/// `LATE_HELP` comes before the nearest when a free blocker picks one to
/// help, inside `HELP_REACH` yards of him (2.5 before); and a man helping
/// on a double team that is not the plan's star comes off it for a block
/// inside `LATE_REACH` yards whose rusher is winning, by `LATE_MARGIN` more
/// than his own (`late_help`). Big on big leaves one lineman over against
/// four rushers, and he helped the block nearest him all play: a team's
/// second tackle had a guard alone, and tackles took 0.83 sacks a team game
/// on world seed 321's NFL clubs (real 0.52), the best of them 20 a
/// season. Proposed, not confirmed.
const LATE_HELP: f64 = 0.2;
const LATE_MARGIN: f64 = 0.5;
const LATE_REACH: f64 = 2.5;
const HELP_REACH: f64 = 3.5;

/// A man helping on a double team comes off it for a block in trouble near
/// him (`LATE_HELP`): the rusher there winning his block and by
/// `LATE_MARGIN` more than the man he is doubling. He is then free, and
/// takes the block in trouble as a free blocker does. Never off the plan's
/// star.
fn late_help(sim: &mut Sim, off_n: usize) {
    for i in 0..off_n {
        let Some(k) = sim.agents[i].engaged else { continue };
        let e = &sim.eng[k];
        if e.over || !e.pass || e.helper != Some(i) || Some(e.defender) == sim.help_on {
            continue;
        }
        let me = sim.agents[i].pos;
        let own = e.w;
        let trouble = sim.eng.iter().enumerate().any(|(j, x)| {
            j != k
                && !x.over
                && x.pass
                && x.helper.is_none()
                && x.w > LATE_HELP
                && x.w > own + LATE_MARGIN
                && sq_lt(sim.agents[x.defender].pos.dist_sq(me), LATE_REACH)
        });
        if trouble {
            sim.leave_double(k, i);
            sim.agents[i].job = Job::PassBlock { target: None };
        }
    }
}

/// The play fake's protection when the back stays in (scheme-fit item 3):
/// a half-slide, the way real staffs build it so that the back's fake path
/// leads to his block. The guard and tackle on the side he fakes to block
/// the down linemen over them, paired in order across the formation, so
/// the tackle has the end and the back never does; the center and the far
/// guard and tackle each have the gap away from the fake and take the
/// rushers there in order (an empty gap leaves its man to help). The back
/// has the first rusher left on his side from the center out
/// (`Fake::man`), and blocks him if he comes.
/// Tight ends kept in take what is left, and anyone left after that is the
/// quarterback's hot. The standard protection never counted the back, who
/// was faking: every six- and seven-man play-action call was a blocker
/// short, and 29% of play-action dropbacks against five or more rushers
/// were sacks (real NFL 2021-25: 9.7%).
fn pa_protection(
    sim: &mut Sim,
    off_n: usize,
    roles: &[Option<ORole>],
    slots: &[Option<DSlot>],
    fdir: f64,
    ball_y: f64,
) -> Option<usize> {
    let n = sim.agents.len();
    let side = |sim: &Sim, k: usize| (sim.agents[k].pos.y - ball_y) * fdir;
    let rushers: Vec<usize> = (off_n..n).filter(|&i| matches!(sim.agents[i].job, Job::Rush { .. })).collect();
    let line: Vec<usize> = (0..off_n)
        .filter(|&i| {
            roles[i].is_some_and(|r| r.is_line())
                && matches!(sim.agents[i].job, Job::PassBlock { .. })
                && !sim.agents[i].bust
        })
        .collect();
    let mut taken = vec![false; n];
    let give = |sim: &mut Sim, taken: &mut [bool], b: usize, r: usize| {
        taken[r] = true;
        sim.agents[b].job = Job::PassBlock { target: Some(r) };
    };
    // The man side: the guard and tackle on the fake side take the down
    // linemen over them, paired in order across the formation as the
    // standard protection pairs them (`pair_in_order`).
    let ys = |sim: &Sim, v: &[usize]| v.iter().map(|&i| sim.agents[i].pos.y).collect::<Vec<f64>>();
    let mut man_line: Vec<usize> = line.iter().copied().filter(|&b| side(sim, b) > MAN_SIDE).collect();
    man_line.sort_by(|&a, &b| sim.agents[a].pos.y.same_cmp(&sim.agents[b].pos.y));
    let mut down: Vec<usize> =
        rushers.iter().copied().filter(|&r| slots[r].is_some_and(|d| d.is_line()) && side(sim, r) > MAN_SIDE).collect();
    down.sort_by(|&a, &b| sim.agents[a].pos.y.same_cmp(&sim.agents[b].pos.y));
    let pairs = pair_in_order(&ys(sim, &man_line), &ys(sim, &down), None, ball_y);
    for (k, &b) in man_line.iter().enumerate() {
        if let Some(j) = pairs[k] {
            give(sim, &mut taken, b, down[j]);
        }
    }
    // The slide side: from the center out, each has the gap away from the
    // fake, a gap past his own spot, and the rushers there are paired with
    // those gaps in order, nobody crossing a teammate. Each lineman used to
    // take the nearest man to his gap in turn from the center out, so with
    // the away A gap empty the center took the 3-technique in the B gap,
    // the guard the end and the tackle nobody: 16% of the NFL test
    // league's four-man play action rushes were pressured by an end beating
    // a guard (2.6% on a straight drop), and play action was sacked 16.5%
    // of the time (real 6.6%).
    let mut slide: Vec<usize> = line.iter().copied().filter(|&b| side(sim, b) <= MAN_SIDE).collect();
    slide.sort_by(|&a, &b| sim.agents[a].pos.y.same_cmp(&sim.agents[b].pos.y));
    let mut away: Vec<usize> = rushers.iter().copied().filter(|&r| !taken[r] && side(sim, r) <= MAN_SIDE).collect();
    away.sort_by(|&a, &b| sim.agents[a].pos.y.same_cmp(&sim.agents[b].pos.y));
    let gaps: Vec<f64> = slide.iter().map(|&b| sim.agents[b].pos.y - SLIDE_GAP * fdir).collect();
    let pairs = pair_in_order(&gaps, &ys(sim, &away), Some(PRO_REACH), ball_y);
    for (k, &b) in slide.iter().enumerate() {
        if let Some(j) = pairs[k] {
            give(sim, &mut taken, b, away[j]);
        }
    }
    // The back: the first man left on his side, from the center out.
    let man = rushers
        .iter()
        .copied()
        .filter(|&r| !taken[r] && side(sim, r) >= 0.0)
        .min_by(|&a, &b| side(sim, a).same_cmp(&side(sim, b)));
    if let Some(r) = man {
        taken[r] = true;
    }
    protect_rest(sim, off_n, &rushers, &mut taken);
    man
}

/// The half-slide's split: a lineman or rusher more than this far to the
/// fake side of the ball is on the man side (the guards stand 1.4 yards
/// out, a shade on the center 0.7), and how far the slide side's linemen
/// look for their men, one gap (half the 1.4-yard split; proposed, not
/// confirmed).
const MAN_SIDE: f64 = 0.5;
const SLIDE_GAP: f64 = 0.7;

/// The boot's protection (scheme-fit item 3): the line shows the run away
/// from the boot, and the guard on the boot side pulls to the end man on
/// that side, the first threat to a quarterback rolling out; the blocker
/// who had the end takes the guard's man. Rushers inside chase the roll
/// from behind. It was the standard five-man protection, and the
/// quarterback rolled into the end his tackle held: 48% of the audit's NFL
/// boots were sacks, real 5.7% on boots and rollouts.
fn boot_protection(sim: &mut Sim, off_n: usize, roles: &[Option<ORole>], side: f64, by: f64) {
    let want = if side > 0.0 { ORole::LG } else { ORole::RG };
    let Some(g) = roles.iter().position(|r| *r == Some(want)).filter(|&g| !sim.agents[g].bust) else {
        return;
    };
    let out = |sim: &Sim, d: usize| (sim.agents[d].pos.y - by) * side;
    let Some(end) = (off_n..sim.agents.len())
        .filter(|&d| matches!(sim.agents[d].job, Job::Rush { .. }) && out(sim, d) > 2.0)
        .max_by(|&a, &b| out(sim, a).same_cmp(&out(sim, b)))
    else {
        return;
    };
    let man = |sim: &Sim, b: usize| match sim.agents[b].job {
        Job::PassBlock { target } => target,
        _ => None,
    };
    let gm = man(sim, g);
    if gm == Some(end) {
        return;
    }
    let on = (0..off_n).find(|&b| b != g && man(sim, b) == Some(end));
    sim.agents[g].job = Job::PassBlock { target: Some(end) };
    if let Some(o) = on {
        sim.agents[o].job = Job::PassBlock { target: gm };
    } else if let Some(r) = gm {
        // Nobody had the end: a lineman with no man of his own blocks back
        // on the guard's man, as the center does behind a pulling guard.
        // (The guard's man was dropped and came free.)
        let ry = sim.agents[r].pos.y;
        if let Some(o) = (0..off_n)
            .filter(|&b| {
                b != g
                    && roles[b].is_some_and(|x| x.is_line())
                    && matches!(sim.agents[b].job, Job::PassBlock { target: None })
                    && !sim.agents[b].bust
            })
            .min_by(|&a, &b| (sim.agents[a].pos.y - ry).abs().same_cmp(&(sim.agents[b].pos.y - ry).abs()))
        {
            sim.agents[o].job = Job::PassBlock { target: Some(r) };
        }
    }
}

/// Help on their best rusher (A8): when the plan names him and he rushes,
/// the protection slides his way, so a lineman with no man of his own (or
/// a back or tight end kept in) doubles him, and a back releasing on his
/// side chips him on the way out. Real coaches do this every week against
/// a dominant rusher; it frees others to win their one-on-ones.
fn slide_to(sim: &mut Sim, s: &Snap, off_n: usize) {
    let rushing = |sim: &Sim, k: usize| matches!(sim.agents[k].job, Job::Rush { .. });
    let named = s
        .tac
        .help_on
        .and_then(|p| (off_n..sim.agents.len()).find(|&k| sim.agents[k].p == p))
        .filter(|&k| rushing(sim, k));
    // Your word to a lineman (the promises on usage): with no named rusher
    // coming, the help goes to the man rushing at him.
    let star = named.or_else(|| {
        let b = s.tac.keep.help.and_then(|p| (0..off_n).find(|&k| sim.agents[k].p == p))?;
        let by = sim.agents[b].pos.y;
        let near = (off_n..sim.agents.len())
            .filter(|&k| rushing(sim, k))
            .min_by(|&a, &c| (sim.agents[a].pos.y - by).abs().same_cmp(&(sim.agents[c].pos.y - by).abs()))?;
        sim.rng.chance(HELP).then_some(near)
    });
    let Some(star) = star else {
        return;
    };
    sim.help_on = Some(star);
    let sy = sim.agents[star].pos.y;
    // A spare blocker on his side moves toward him at the snap.
    let spare = (0..off_n)
        .filter(|&i| matches!(sim.agents[i].job, Job::PassBlock { target: None }) && !sim.agents[i].bust)
        .min_by(|&a, &b| (sim.agents[a].pos.y - sy).abs().same_cmp(&(sim.agents[b].pos.y - sy).abs()));
    if spare.is_none() {
        // No spare man: a back or tight end releasing on his side chips him
        // first (a beat later into his route).
        if let Some(b) = (0..off_n)
            .filter(|&i| {
                matches!(sim.agents[i].label, "RB" | "FB" | "TE")
                    && matches!(sim.agents[i].job, Job::Route { .. })
                    && (sim.agents[i].pos.y - sy).abs() < 5.0
            })
            .min_by(|&a, &b| (sim.agents[a].pos.y - sy).abs().same_cmp(&(sim.agents[b].pos.y - sy).abs()))
            && let Job::Route { release_delay, .. } = &mut sim.agents[b].job
        {
            *release_delay += CHIP_TIME;
            sim.chip = Some((b, star));
        }
    }
}

/// The rush and the protection for the line chart (lane 9), when the snap
/// keeps one: the gap each rusher aimed at from the line's spots, whether a
/// blocker took him, and the protection the offense used. `fake_block` is
/// the play fake's back when he blocks after it, with his man if he has
/// one (scheme-fit item 3).
fn chart_rush(sim: &mut Sim, off_n: usize, slots: &[Option<DSlot>], ball_y: f64, fake_block: Option<Option<usize>>) {
    if sim.notes.chart.is_none() {
        return;
    }
    use super::chart::{Protection, Rusher, gap_at};
    let ol: Vec<f64> = (0..off_n).filter(|&i| is_line(sim.agents[i].label)).map(|i| sim.agents[i].pos.y).collect();
    let taken = |sim: &Sim, d: usize| {
        (0..off_n).any(|b| matches!(sim.agents[b].job, Job::PassBlock { target: Some(t) } if t == d))
    };
    let mut rush = Vec::new();
    for i in off_n..sim.agents.len() {
        let Job::Rush { lane, .. } = sim.agents[i].job else { continue };
        let mut flags = 0;
        if slots.get(i).copied().flatten().is_some_and(|d| d.is_line()) {
            flags |= Rusher::LINEMAN;
        }
        if taken(sim, i) || fake_block.flatten() == Some(i) {
            flags |= Rusher::PICKED;
        }
        if sim.stunt.is_some_and(|(a, b)| a == i || b == i) {
            flags |= Rusher::STUNT;
        }
        if sim.help_on == Some(i) {
            flags |= Rusher::STAR;
        }
        rush.push(Rusher { id: sim.agents[i].id, gap: gap_at(lane, &ol), flags });
    }
    let blockers = (0..off_n).filter(|&i| matches!(sim.agents[i].job, Job::PassBlock { .. })).count()
        + usize::from(fake_block.is_some());
    let protection = if blockers >= 7 {
        Protection::Max
    } else if let Some(star) = sim.help_on {
        if sim.agents[star].pos.y > ball_y { Protection::SlideLeft } else { Protection::SlideRight }
    } else {
        Protection::Man
    };
    if let Some(c) = sim.notes.chart.as_mut() {
        c.rush = rush;
        c.protection = protection;
        c.blockers = blockers as u8;
    }
}

/// How long a chip holds a back or tight end before he releases, and how
/// much ground it costs the rusher in his block (block-win units).
const CHIP_TIME: f64 = 0.6;
const CHIP_W: f64 = 0.25;

/// The play fake (scheme-fit item 3; proposed, not confirmed): the time it
/// adds to the drop, when the quarterback pulls the ball out of the mesh
/// under center, in the pistol and in the shotgun, how far outside the ball
/// the back's run path aims, how long he carries out the fake after the
/// mesh, and how much longer a quarterback with 1 point more ball handling
/// than his level's typical starter holds the defense (a factor `exp`).
/// Real play-action throws come 0.49 s after straight drops' (FTN 2024,
/// 3.15 s against 2.66); with 0.35 s for the fake the engine's came 0.34 s
/// after, with 0.45 s 0.40 s.
const PA_TIME: f64 = 0.45;

/// Screens (2026-12-26, `docs/match-engine.md`, "Screens at their real
/// share"). Sized on 7,154 NFL screens of 2022-25
/// (`data/real-world/screens.json`), one kind at a time: a back's, a tight
/// end's and a receiver's, straight, off a play fake and off a run-pass
/// option. Every size here is proposed, not confirmed.
///
/// Behind a fake the man a screen goes to waits this share of the fake's
/// time before he goes, so he and the ball get there together.
const SCREEN_FAKE_WAIT: f64 = 0.6;
/// Seconds after the snap that the line lets the rush go and leaks out in
/// front of a back or a tight end, and of a receiver on a tunnel screen. A
/// play fake puts both later by its own time. (1.2 until 2026-12-31: three
/// linemen were out in front as the ball left, where one or two real ones
/// are by the catch; `data/real-world/screen_timing.json`.)
const SCREEN_FROM: f64 = 1.6;
/// How much longer a screen is in the air than another throw of its length,
/// in seconds, to a man the line lets the rush go for and to a receiver
/// behind his blockers: a soft ball over the rush, 0.9 seconds on its 11
/// yards and 1.0 on its 15 (`screen_timing.json`).
const SCREEN_LOFT: (f64, f64) = (0.15, 0.25);
/// Yards past the line that a man in coverage keeps while the man he covers
/// is still behind it. He ran through the line at a back who had only just
/// slipped out, and was on 45 of 100 screens against man before they gained
/// a yard (real 24).
const MAN_HOLD: f64 = 1.0;
const TUNNEL_FROM: f64 = 0.85;
/// Seconds to the top of the drop on a tunnel screen and on a bubble.
const TUNNEL_SET: f64 = 1.05;
const BUBBLE_SET: f64 = 0.95;
/// Yards behind the line that a back who carried out a fake comes back to.
const SCREEN_BACK: f64 = 4.0;
/// The widest spot a bubble takes a man to, in yards from the ball: a man
/// already split wide steps back behind his blocker instead of running out
/// to the sideline. The one tagged on a run is thrown to a man standing
/// closer.
const BUBBLE_WIDE: f64 = 17.5;
const RPO_BUBBLE_WIDE: f64 = 14.0;
/// The share of his top speed the man a screen goes to moves at while the
/// passer has the ball: under control, his eyes back.
const SCREEN_PACE: f64 = 0.6;
/// Seconds after the snap that a receiver's screen is caught, for the men
/// who block for it.
const SCREEN_CATCH: f64 = 1.3;
/// Yards from the receiver within which a man in coverage reads him and not
/// the back's fake: the man over the next receiver sees it too (5 until
/// 2026-12-31: the nearest zone defender was 8 yards from a bubble caught
/// off a fake, real 3.5).
const SCREEN_NEAR: f64 = 8.0;
/// The chance a tick that a defender within 13 yards reads the screen, by
/// the square of his Play Recognition against his level's typical starter's
/// (it was read against 70 at every level, so a high school linebacker read
/// a high school screen a third as often as a pro read a pro's); and how
/// much oftener when it is a bubble tagged on a run, which the receiver
/// shows at the snap. (Until 2026-12-31 the man covering him read it four
/// times as often.)
const SCREEN_READ: f64 = 0.16;
const TAG_READ: f64 = 1.7;

const PA_MESH_UC: f64 = 0.8;
const PA_MESH_PISTOL: f64 = 0.7;
const PA_MESH_GUN: f64 = 0.6;
const PA_AIM: f64 = 3.0;
const PA_CARRY: f64 = 0.45;
const SELL_PER_POINT: f64 = 0.01;
/// After the fake (proposed, not confirmed): how far past the mesh the
/// quarterback sets, yards; how close a free rusher comes before a back in
/// the protection drops the fake to block him, yards; and how long after
/// the mesh a quarterback under center has his eyes back on the defense
/// (he turned his back to hand off; in the shotgun and the pistol he faces
/// the line through the ride), seconds.
const PA_PAST_MESH: f64 = 2.0;
const PA_FILL: f64 = 2.0;
const PA_EYES_UC: f64 = 0.2;
/// When a boot's passer starts reading, seconds, before the fake's own time:
/// he throws at 2.8 s as real ones do (FTN 2022-25; proposed, not confirmed).
const BOOT_EYES: f64 = 1.3;
/// The boot's roll after the top of it: yards upfield for each two across;
/// the pace, of his top speed (proposed, not confirmed: about 4.8 yd/s,
/// 10.7 mph, for the NFL's typical starter, the 4.7 every passer rolled at
/// before; 4.4 for a 5.2 forty and 5.1 for a 4.5; Next Gen Stats put a
/// 15.6 mph touchdown throw on the run second fastest of the 2021 season);
/// and how many of those steps ahead he aims, so easing in doesn't set it.
const BOOT_UP: f64 = 0.8;
const BOOT_PACE: f64 = 0.48;
const BOOT_AHEAD: f64 = 3.0;
/// The scramble drill's pace, of his top speed, and how many of its
/// three-yard steps ahead he aims (minor bug 409; proposed, not confirmed:
/// 6.7 yd/s, 15 mph, for the NFL's typical starter, the pace every passer
/// scrambled at before; 6.2 for a 5.2 forty and 7.1 for a 4.5).
const EXTEND_PACE: f64 = 0.67;
const EXTEND_AHEAD: f64 = 3.0;

/// The plan keeping a usage promise (`roster::Keep`; proposed, not
/// confirmed): the quarterback looks first to the man promised shots on 6
/// in 10 of his deep routes (a route that reaches 15 yards), and to the man
/// promised to be featured on 3 in 10 throws; the protection helps the
/// lineman promised help on half his pass snaps.
pub const SHOTS_FIRST: f64 = 0.6;
pub const DEEP_ROUTE: f64 = 15.0;
pub const FEATURE_FIRST: f64 = 0.3;
pub const HELP: f64 = 0.5;

/// A stunt against the protection (topic 4.9): the blocker whose man
/// leaves takes the looper, and his neighbour takes the penetrator. A line
/// that has played together and sees it does; otherwise they chase their
/// first men and the looper comes clean (proposed, not confirmed).
fn stunt_pickup(sim: &mut Sim, chem: f64) {
    let Some((pen, lp)) = sim.stunt else { return };
    let off_n = sim.agents.iter().filter(|a| a.side == 0).count();
    let on = |sim: &Sim, d: usize| {
        (0..off_n).find(|&b| matches!(sim.agents[b].job, Job::PassBlock { target: Some(t) } if t == d))
    };
    let (Some(bp), Some(bl)) = (on(sim, pen), on(sim, lp)) else { return };
    let aw = 0.5 * (protect_eyes(sim, bp) + protect_eyes(sim, bl));
    let ok = sim.rng.chance(clamp(0.35 + 0.45 * chem + 0.004 * (aw - 60.0), 0.2, 0.92));
    if ok {
        sim.agents[bp].job = Job::PassBlock { target: Some(lp) };
        sim.agents[bl].job = Job::PassBlock { target: Some(pen) };
    }
    sim.notes.stunt = Some(ok);
}

/// A blocker's eyes in protection (lineman footwork lane, 2026-12-06): what
/// he knows of the protection, his Football IQ, and what he sees after the
/// snap, his Play Recognition: the looper coming round, the linebacker who
/// walked up and comes late. Half each, the recognition read against the
/// typical man at his position and level so the typical blocker sees as
/// often as before (`PRO_EYES`, proposed, not confirmed). It used to read
/// his Football IQ alone.
pub const PRO_EYES: f64 = 0.5;

fn protect_eyes(sim: &Sim, i: usize) -> f64 {
    let pos = sim.player(i).position;
    let typ = |a: Attr| super::synthetic::typical(sim.level, pos, a);
    let (iq, pr) = (sim.agents[i].a(Attr::FootballIq), sim.agents[i].a(Attr::PlayRecognition));
    iq + PRO_EYES * ((pr - typ(Attr::PlayRecognition)) - (iq - typ(Attr::FootballIq)))
}

/// A step that stops at `edge` (an RPO's line at its limit, a pass set at
/// its line; EG5). He slows along his own heading, no faster than his
/// brakes (`brake`, yards a second each second, the share of it that works
/// along the field on a slant) can stop him at it, and once there he
/// settles. The step used to keep its heading and lose only its run along
/// the field: a lineman moving on a slant had to turn to do that, which a
/// lineman's feet do slowly, and he ran a yard or two past it on a fifth of
/// RPO throws.
fn hold_at(want: V2, x: f64, edge: f64, brake: f64) -> V2 {
    if want.x <= 0.0 {
        return want;
    }
    let room = edge - x;
    if room <= 0.0 {
        return V2::default();
    }
    let along = want.x / want.len();
    let cap = (2.0 * brake * along.max(0.2) * room).sqrt();
    if want.x > cap { want.scale(cap / want.x) } else { want }
}

/// Where a lineman with no man of his own and nobody to help goes on a
/// play fake (engine gaps item 24, ineligible downfield): he shows the run
/// it fakes, stepping up to the second level at the nearest man off the
/// line in front of him, or toward the fake's side. The caller holds him
/// short of his book's limit by his own feel for it, as on an RPO
/// (`RPO_MARGIN`, `Sim::hold_slip`). The line used to set 0.4 yards
/// behind the line on every play fake and stand 1.5 yards back with
/// nothing to do, so play action never drew the flag (real NFL 0.035
/// accepted a team game, nflverse with FTN's charting 2022-25). `None`:
/// no fake, or the ball is out.
fn line_work(sim: &Sim, i: usize, pass: Option<&Pass>, off_n: usize, los: f64, by: f64, t: f64) -> Option<V2> {
    let ps = pass?;
    let fk = ps.fake.as_ref()?;
    if ps.thrown.is_some() {
        return None;
    }
    let me = sim.agents[i].pos;
    let fdir = if fk.mesh.y >= by { 1.0 } else { -1.0 };
    let mut near = Nearest::default();
    for d in off_n..sim.agents.len() {
        let a = &sim.agents[d];
        if a.up(t)
            && a.engaged.is_none()
            && a.pos.x > los
            && !matches!(a.job, Job::Rush { .. })
            && sq_lt(a.pos.dist_sq(me), 6.0)
        {
            near.offer(d, a.pos.dist_sq(me));
        }
    }
    Some(match near.get() {
        Some(d) => {
            let dp = sim.agents[d].pos;
            v2(dp.x - SHOW_SHORT, dp.y)
        }
        None => v2(los + 2.0, me.y + fdir),
    })
}

/// How far short of the man he climbs to a lineman showing the run on a
/// play fake stops (his run block's 0.8: `Job::RunBlock`), and his pace
/// (proposed, not confirmed).
const SHOW_SHORT: f64 = 0.8;
const SHOW_PACE: f64 = 0.9;

/// How far off a man playing the run on a play fake a lineman with him
/// meets him (the run-action set), toward the passer: half the yard of his
/// mirror on a straight drop (proposed, not confirmed; 0.2 and 0.5 gave
/// the NFL test league the same sacks, 1.0 a tenth more on play action).
const SHOW_SET: f64 = 0.5;

/// The man the quarterback reads, whom the blocking leaves alone: the zone
/// read's end, or the RPO's man in conflict.
fn read_man(sim: &Sim, i: usize) -> bool {
    Some(i) == sim.read_key || Some(i) == sim.rpo_key || sim.opt.as_ref().is_some_and(|o| o.second == Some(i))
}

fn is_line(label: &str) -> bool {
    matches!(label, "LT" | "LG" | "C" | "RG" | "RT")
}

/// Run blocking by scheme (topic 3): zone linemen take the man in their
/// play-side gap or climb to a linebacker; gap schemes down-block and pull.
fn run_blocking(sim: &mut Sim, off_n: usize, roles: &[Option<ORole>], rc: RunConcept, dir: f64, pulls: u8, flex: bool) {
    let n = sim.agents.len();
    let mut line: Vec<usize> = (0..off_n)
        .filter(|&i| roles[i].is_some_and(|r| r.is_line() || matches!(r, ORole::TE | ORole::TE2 | ORole::TE3)))
        .collect();
    // Play side first.
    line.sort_by(|&a, &b| (sim.agents[b].pos.y * dir).same_cmp(&(sim.agents[a].pos.y * dir)));
    let front: Vec<usize> = (off_n..n).filter(|&i| sim.agents[i].pos.x < sim.los + 2.5 && !read_man(sim, i)).collect();
    let second: Vec<usize> = (off_n..n)
        .filter(|&i| {
            sim.agents[i].pos.x >= sim.los + 2.5
                && sim.agents[i].pos.x < sim.los + 8.0
                && !read_man(sim, i)
                && (sim.agents[i].pos.y - sim.agents[0].pos.y).abs() < 9.0
        })
        .collect();
    let mut taken = vec![false; n];
    // The option's two men read are nobody's block, and its backs have
    // their own jobs.
    let (mut runs, opt) = ([None; 2], sim.opt.is_some());
    if let Some(o) = sim.opt.as_ref() {
        runs = [Some(o.dive), o.pitch];
        for k in [sim.read_key, o.second].into_iter().flatten() {
            taken[k] = true;
        }
    }
    // Pullers: backside guard (and tackle on counter, both guards on buck sweep).
    let mut pullers: Vec<usize> = Vec::new();
    if pulls > 0 {
        let backside: Vec<usize> = line
            .iter()
            .rev()
            .copied()
            .filter(|&i| matches!(roles[i], Some(ORole::LG) | Some(ORole::RG) | Some(ORole::LT) | Some(ORole::RT)))
            .collect();
        let g = backside.iter().copied().find(|&i| matches!(roles[i], Some(ORole::LG) | Some(ORole::RG)));
        if let Some(g) = g {
            pullers.push(g);
        }
        if pulls > 1 {
            let other = if rc == RunConcept::BuckSweep {
                line.iter().copied().find(|&i| matches!(roles[i], Some(ORole::LG) | Some(ORole::RG)) && Some(i) != g)
            } else {
                backside.iter().copied().find(|&i| matches!(roles[i], Some(ORole::LT) | Some(ORole::RT)))
            };
            if let Some(o) = other {
                pullers.push(o);
            }
        }
    }
    // A trap leaves the first lineman past the center unblocked on purpose:
    // the play-side guard climbs to a linebacker and the backside guard
    // kicks the trapped man out.
    let trap_guard = if rc == RunConcept::Trap {
        line.iter().copied().find(|&i| matches!(roles[i], Some(ORole::LG) | Some(ORole::RG)) && !pullers.contains(&i))
    } else {
        None
    };
    for &b in &line {
        if pullers.contains(&b) || sim.agents[b].bust {
            continue;
        }
        let y = sim.agents[b].pos.y;
        if Some(b) == trap_guard {
            let t = second
                .iter()
                .copied()
                .filter(|&d| !taken[d])
                .min_by(|&a, &c| (sim.agents[a].pos.y - y).abs().same_cmp(&(sim.agents[c].pos.y - y).abs()));
            if let Some(d) = t {
                taken[d] = true;
            }
            sim.agents[b].job = Job::RunBlock { target: t, pull: false };
            continue;
        }
        // The end man of the line also takes a man lined up outside him,
        // but the flexbone's slotback has the edge.
        let end = b == line[0] && !flex;
        let gap = |d: usize, sim: &Sim| {
            let dy = (sim.agents[d].pos.y - y) * dir;
            if pulls > 0 {
                // Down block: the man inside him.
                (-1.8..0.8).contains(&dy)
            } else if end {
                (-0.6..4.0).contains(&dy)
            } else {
                (-0.6..1.9).contains(&dy)
            }
        };
        let t = front.iter().copied().find(|&d| !taken[d] && gap(d, sim));
        let t = t.or_else(|| {
            second.iter().copied().filter(|&d| !taken[d]).min_by(|&a, &c| {
                let f = |d: usize| (sim.agents[d].pos.y - (y + dir * 2.0)).abs();
                f(a).same_cmp(&f(c))
            })
        });
        if let Some(d) = t {
            taken[d] = true;
            sim.agents[b].job = Job::RunBlock { target: Some(d), pull: false };
        }
        if super::sim::TRACE.load(std::sync::atomic::Ordering::Relaxed) {
            println!(
                "ASSIGN {} ({:.1},{:.1}) -> {:?}",
                sim.agents[b].label,
                sim.agents[b].pos.x,
                sim.agents[b].pos.y,
                t.map(|d| (sim.agents[d].label, sim.agents[d].pos.x, sim.agents[d].pos.y))
            );
        }
    }
    // Combination blocks (fix list S6.1): an uncovered lineman sent to a
    // linebacker first helps the covered man beside him (play side first)
    // on his down lineman, and climbs to his linebacker once the down man
    // is controlled or the linebacker comes downhill. Zone and duo run
    // two, the gap runs one at the point of attack (proposed, not
    // confirmed).
    let combos = match rc {
        RunConcept::InsideZone | RunConcept::ZoneRead | RunConcept::Duo | RunConcept::Draw => 2,
        RunConcept::OutsideZone
        | RunConcept::Power
        | RunConcept::Counter
        | RunConcept::Iso
        | RunConcept::TripleOption
        | RunConcept::Midline
        | RunConcept::RocketToss => 1,
        _ => 0,
    };
    let mut made = 0;
    let mut doubled: Vec<usize> = Vec::new();
    for k in 0..line.len() {
        if made >= combos {
            break;
        }
        let b = line[k];
        let Job::RunBlock { target: Some(lb), pull: false } = sim.agents[b].job else { continue };
        if sim.agents[lb].pos.x < sim.los + 2.5 {
            continue;
        }
        for nb in [k.checked_sub(1), Some(k + 1)].into_iter().flatten() {
            let Some(&a) = line.get(nb) else { continue };
            if let Job::RunBlock { target: Some(d), pull: false } = sim.agents[a].job
                && sim.agents[d].pos.x < sim.los + 2.5
                && matches!(sim.agents[d].label, "DT" | "NT" | "DE")
                && !doubled.contains(&d)
            {
                sim.agents[b].job = Job::RunBlock { target: Some(d), pull: false };
                sim.agents[b].climb = Some(lb);
                doubled.push(d);
                made += 1;
                break;
            }
        }
    }
    // Pullers kick out or lead on whoever is left at the point of attack.
    for &b in &pullers {
        let poa = sim.agents[0].pos.y + dir * if rc == RunConcept::Trap { 1.0 } else { 4.0 };
        let by = sim.agents[0].pos.y;
        let t = (off_n..n)
            .filter(|&d| !taken[d] && sim.agents[d].pos.x < sim.los + 7.0 && (sim.agents[d].pos.y - by).abs() < 7.0)
            .min_by(|&a, &c| (sim.agents[a].pos.y - poa).abs().same_cmp(&(sim.agents[c].pos.y - poa).abs()));
        if let Some(d) = t {
            taken[d] = true;
        }
        sim.agents[b].job = Job::RunBlock { target: t, pull: true };
    }
    // Fullback leads to the first linebacker; receivers stalk the man on them.
    for i in 0..off_n {
        if opt && runs.contains(&Some(i)) {
            continue;
        }
        match roles[i] {
            Some(ORole::FB) => {
                let t = second.iter().copied().filter(|&d| !taken[d]).min_by(|&a, &c| {
                    (sim.agents[a].pos.y - sim.agents[i].pos.y - dir * 3.0)
                        .abs()
                        .same_cmp(&(sim.agents[c].pos.y - sim.agents[i].pos.y - dir * 3.0).abs())
                });
                if let Some(d) = t {
                    taken[d] = true;
                }
                sim.agents[i].job = Job::RunBlock { target: t, pull: true };
            }
            Some(ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3) => {
                let (me, by) = (sim.agents[i].pos, sim.agents[0].pos.y);
                // A receiver stalks a man off the line, never a down
                // lineman: he took the nearest man, a defensive end too, and
                // lost (minor bug 164).
                let t = (off_n..n)
                    .filter(|&d| !taken[d] && sim.agents[d].pos.dist(me) < 9.0)
                    .filter(|&d| {
                        let a = &sim.agents[d];
                        let edge = flex && (a.pos.y - by).abs() > 4.5;
                        edge || !matches!(a.label, "DE" | "DT") && a.pos.x >= sim.los + 1.5
                    })
                    .min_by(|&a, &c| sim.agents[a].pos.dist(me).same_cmp(&sim.agents[c].pos.dist(me)));
                // The flexbone's slotbacks are backs in the box's edge: on an
                // inside run the one to the play folds in on the linebacker
                // at the hole, on the midline and the quarterback's follow
                // with the lineman already going to him (option offense
                // OP1).
                let fold = flex
                    && (me.y - sim.agents[0].pos.y) * dir > 0.0
                    && matches!(roles[i], Some(ORole::Slot | ORole::Slot2))
                    && !matches!(rc, RunConcept::TripleOption | RunConcept::RocketToss);
                let hole = v2(sim.los + 3.5 * sim.goal, sim.agents[0].pos.y + 2.0 * dir);
                let near = |d: &usize| sim.agents[*d].pos.dist(hole) < 4.0;
                let t = if fold {
                    let two = matches!(rc, RunConcept::Midline | RunConcept::QbPower);
                    let pick = |free: bool| {
                        (second.iter().copied().filter(near).filter(|&d| !free || !taken[d]))
                            .min_by(|&a, &c| sim.agents[a].pos.dist(hole).same_cmp(&sim.agents[c].pos.dist(hole)))
                    };
                    pick(true).or_else(|| if two { pick(false) } else { None }).or(t)
                } else {
                    t
                };
                if let Some(d) = t {
                    taken[d] = true;
                }
                sim.agents[i].job = Job::RunBlock { target: t, pull: false };
            }
            _ => {}
        }
    }
}

// ------------------------------------------------------------- per tick

/// Whether receiver `i` has seen the passer break out of the pocket at
/// `at`, so he works the scramble drill now (lane D2): `DRILL_SEE` after it
/// with the passer in his eyes, `DRILL_LOOK` after it on a look back
/// otherwise, both `DRILL_IQ` sooner a 10 points of Football IQ over his
/// position's typical starter. Once seen, it stays seen.
fn drill_seen(sim: &mut Sim, i: usize, qb: usize, at: f64) -> bool {
    if i < 32 && (sim.drill_seen >> i) & 1 == 1 {
        return true;
    }
    let pos = sim.player(i).position;
    let typ = super::synthetic::typical_starter(sim.level, pos, Attr::FootballIq);
    let iq = DRILL_IQ * (sim.agents[i].a(Attr::FootballIq) - typ) / 10.0;
    let since = sim.t - at;
    let q = sim.agents[qb].pos;
    let saw = since + 1e-9 >= (DRILL_LOOK - iq).max(0.0) || since + 1e-9 >= (DRILL_SEE - iq).max(0.0) && sim.sees(i, q);
    if saw && i < 32 {
        sim.drill_seen |= 1 << i;
    }
    saw
}

fn run_route(sim: &mut Sim, i: usize, pass: &Option<Pass>, qb: usize, s: &Snap) {
    let t = sim.t;
    let Job::Route { ref pts, next, settle, release_delay, .. } = sim.agents[i].job else { return };
    let n_pts = pts.len();
    let walled_end = walled(pts);
    let last_pt = pts.last().copied().unwrap_or_default();
    if t < release_delay {
        // The chip (A8): he hits the rusher the plan slides to on his way
        // out, knocking him off his path, then releases.
        if let Some((b, d)) = sim.chip
            && b == i
        {
            let dp = sim.agents[d].pos;
            if sim.agents[i].pos.dist(dp) < 1.3 {
                if let Some(k) = sim.agents[d].engaged {
                    sim.eng[k].w -= CHIP_W * clamp(0.6 + sim.agents[i].a(Attr::PassBlocking) / 150.0, 0.6, 1.3);
                }
                sim.agents[d].vel = sim.agents[d].vel.scale(0.5);
                sim.chip = None;
                // The line chart and the play log keep it (the promises on
                // usage, DL12's chips drawn): it changes nothing in the play.
                let rid = sim.agents[d].id;
                if let Some(r) = sim.notes.chart.as_mut().and_then(|c| c.rush.iter_mut().find(|r| r.id == rid)) {
                    r.flags |= super::chart::Rusher::CHIPPED;
                }
                if !sim.notes.chips.contains(&rid) {
                    sim.notes.chips.push(rid);
                }
                if let Job::Route { release_delay, .. } = &mut sim.agents[i].job {
                    *release_delay = t + 0.15;
                }
            } else {
                sim.go_to(i, dp, 1.0);
            }
            return;
        }
        // A receiver's release: footwork off the line, not a sprint (a jam
        // keeps him at it longer). On a silent count he first waits for the
        // ball to move.
        // A tight end the screen goes to shows pass block at the line until
        // he slips out.
        let shows = sim.agents[i].label == "TE" && matches!(sim.agents[i].job, Job::Route { name: "screen", .. });
        if matches!(sim.agents[i].label, "WR" | "TE") && !shows && t >= silent_late(sim, s, i) {
            let pace = RELEASE_PACE * sim.agents[i].vmax;
            sim.agents[i].steer_at(v2(pace, 0.0), pace);
            return;
        }
        if shows {
            let p = sim.agents[i].pos;
            sim.go_to(i, p, 0.3);
            return;
        }
        // A back checks for blitzers before he releases.
        let (threat, read) = blitz_threat(sim, i, qb);
        if read {
            note_eyes(sim, i);
        }
        if let Some(r) = threat {
            sim.agents[i].job = Job::PassBlock { target: Some(r) };
            return;
        }
        let p = sim.agents[i].pos;
        sim.go_to(i, p, 0.3);
        return;
    }
    // The scramble drill (topic 3.1): when the play breaks down (the
    // quarterback has left the pocket, or has held the ball far past his
    // clock), receivers work back to open grass, if the coach lets them and
    // they see it. Not on a timer in a clean pocket: a vertical stays a
    // vertical until the quarterback moves.
    let broken = pass.as_ref().is_some_and(|p| (p.scramble || t > 4.6) && p.thrown.is_none());
    // The drill starts when he breaks out of the pocket to throw (lane
    // EG7), and every receiver works it then: scramble rules are coached,
    // not a freelance. Past 4.6 s or once he takes off, a receiver who may
    // freelance breaks off his route too. It started only then, so a
    // passer on the move threw to men still running the play's routes.
    // A receiver works it once he has seen the passer go (`drill_seen`,
    // lane D2): every receiver used to turn for open grass the moment the
    // passer decided to break out, with his back to him.
    let drill = pass
        .as_ref()
        .and_then(|p| if p.thrown.is_none() { p.extend } else { None })
        .is_some_and(|(_, at)| drill_seen(sim, i, qb, at));
    if drill || broken && freelance_ok(sim, i, s.strictness[0], s.trust[0][sim.agents[i].p]) {
        let q = sim.agents[qb].pos;
        let me = sim.agents[i].pos;
        let mut best = (f64::NEG_INFINITY, me);
        // Open grass stays inside the end line: near the goal line a
        // receiver who drifted past it ran on out of the stadium.
        let deep = (s.los + 25.0).min(end_line() - 1.5);
        // The same for every spot: worked out once.
        let shallow = (s.los + 2.0).min(deep);
        let wide = width() - 2.0;
        // On the drill he works toward the side the passer broke to, as the
        // scramble rules have it (`DRILL_DRIFT`, lane EG7).
        let drift = pass.as_ref().and_then(|p| p.extend).map_or(0.0, |(side, _)| side * DRILL_DRIFT);
        for k in 0..8 {
            let cand = v2(
                clamp(me.x + 3.0 * ((k % 3) as f64 - 1.0), shallow, deep),
                clamp(me.y + 4.0 * ((k / 3) as f64 - 1.0) + (q.y - me.y) * 0.2 + drift, 2.0, wide),
            );
            // The nearest defender: the root of the least square, the same
            // number as the least root (the root is monotone, and `min`
            // drops the same NaNs), one root a spot instead of one a
            // defender (world speed lane).
            let space = (sim.agents.len() / 2..sim.agents.len())
                .filter(|&d| sim.agents[d].side == 1)
                .map(|d| sim.agents[d].pos.dist_sq(cand))
                .fold(f64::INFINITY, f64::min)
                .sqrt();
            if space > best.0 {
                best = (space, cand);
            }
        }
        // He becomes a route to that grass, so the quarterback can read it.
        if let Job::Route { pts, next, settle, .. } = &mut sim.agents[i].job {
            *pts = vec![best.1];
            *next = 0;
            *settle = true;
        }
        let d = me.dist(best.1);
        let work = 0.9 * (1.0 + EFFORT_DRILL * sim.effort(i));
        sim.steer(i, (best.1 - me).norm().scale((d * 2.0).min(sim.agents[i].vmax * work)));
        return;
    }
    if next < n_pts {
        // His level's typical route runner, looked up only at a break he
        // slows for (a fixed table: the same number whenever it is read).
        let rr_typ = || super::synthetic::typical(sim.level, sim.player(i).position, Attr::RouteRunning);
        let a = &sim.agents[i];
        let Job::Route { pts, .. } = &a.job else { return };
        // Behind his blockers a receiver on a bubble waits for the ball before
        // he turns up the field: he starts up as it leaves the hand.
        if next + 1 == n_pts && matches!(a.job, Job::Route { name: "bubble", .. }) && screen_held(pass.as_ref(), s) {
            let hold = v2(pts[n_pts - 2].x, clamp(a.pos.y, 2.5, width() - 2.5));
            sim.go_to(i, hold, 0.3);
            return;
        }
        let (target, mut speed, done, dist) = route_step(a, pts, next, settle, rr_typ);
        // The man a screen goes to works back under control with his eyes
        // on the passer until the ball is out: he isn't running a route.
        if a.label == "WR"
            && matches!(a.job, Job::Route { name: "bubble" | "screen", .. })
            && screen_held(pass.as_ref(), s)
            || a.label == "TE"
                && matches!(a.job, Job::Route { name: "screen", .. })
                && pass.as_ref().is_some_and(|p| p.thrown.is_none())
        {
            speed = speed.min(a.vmax * SCREEN_PACE);
        }
        if done && let Job::Route { next: n, .. } = &mut sim.agents[i].job {
            *n += 1;
        }
        let me = sim.agents[i].pos;
        // A bust runs a few yards off, but inside the lines like any route.
        let dir = if sim.agents[i].bust {
            let target = v2((target.x + 3.0).min(end_line() - 1.0), (target.y + 4.0).min(width() - 2.5));
            (target - me).norm()
        } else {
            // His distance to the point from `route_step` (he hasn't moved
            // since): the same heading.
            toward(me, target, dist)
        };
        // His ball is up and he is on the last leg of his route: he runs for it.
        let open = !settle && next + 1 >= n_pts && opens_up(sim, i, qb);
        let speed = if open { speed.max(FIELD_PACE * sim.agents[i].vmax) } else { speed };
        // On his route he stays a yard inside the end line (`inside_lines`).
        let want = inside_lines(&sim.agents[i], dir.scale(speed), 1.0);
        run_pace(&mut sim.agents[i], want, next > 0 || open);
    } else if walled_end {
        // The end line ended his route (goal-line passing lane): he holds
        // at the back of the end zone with his feet in and plays the ball
        // from there.
        let spot = v2(last_pt.x, clamp(last_pt.y, 2.5, width() - 2.5));
        sim.go_to(i, spot, 0.5);
    } else if settle {
        // Sit down in space: drift away from the nearest defender.
        let me = sim.agents[i].pos;
        // The same pick as `min_by` on the distance (`Nearest`).
        let mut near = Nearest::default();
        for (d, a) in sim.agents.iter().enumerate() {
            if a.side == 1 {
                near.offer(d, a.pos.dist_sq(me));
            }
        }
        let near = near.get();
        // Route savvy: a smart route runner finds the hole and sits in it.
        let savvy = 0.6 * sim.agents[i].a(Attr::RouteRunning) + 0.4 * sim.agents[i].a(Attr::FootballIq);
        let room = 1.5 * clamp(1.0 + 0.015 * (savvy - 60.0), 0.6, 1.4);
        let away = near.map(|d| (me - sim.agents[d].pos).norm().scale(room)).unwrap_or_default();
        let q = sim.agents[qb].pos;
        let spot = me + v2(0.0, away.y) + (q - me).norm().scale(0.3);
        // He sits down with the room a route keeps at the sideline: the spot
        // is worked out from him each tick, and with his man inside him he
        // used to drift on through the sideline on a long play.
        let spot = v2(spot.x.min(end_line() - 1.5), clamp(spot.y, 2.5, width() - 2.5));
        sim.go_to(i, spot, 0.3);
    } else {
        let v = sim.agents[i].vel;
        let dir = if v.len() > 0.5 { v.norm() } else { v2(1.0, 0.0) };
        let me = sim.agents[i].pos;
        // Running out of room: he turns up the sideline.
        let dir = if me.y < 4.0 && dir.y < 0.0 || me.y > width() - 4.0 && dir.y > 0.0 { v2(1.0, 0.0) } else { dir };
        // At the back of the end zone he can't go on (a man who steps out
        // can't catch it): he gears down to stop a yard inside the end line
        // (`inside_lines`; he used to slide along it toward the middle once
        // he was there, too fast to stay in).
        let open = opens_up(sim, i, qb);
        let pace = if open { FIELD_PACE * sim.agents[i].vmax } else { route_pace(&sim.agents[i]) };
        let want = inside_lines(&sim.agents[i], dir.scale(pace), 1.0);
        run_pace(&mut sim.agents[i], want, n_pts > 1 || open);
    }
}

/// The nearest spot to `p` with his feet inside the lines: a man who plays
/// a ball that sails out of bounds runs to the sideline or end line, not
/// into the bench: a receiver ran 6.4 yards past the sideline after an
/// overthrow. 3.6% of NFL throws in `match_check` land past a line, and
/// about 1,400 of them were caught in 4,000 games before and after (toe-taps
/// within his reach of the line): completions (66.0%) and yards an attempt
/// (7.04) held.
fn feet_in(p: V2) -> V2 {
    v2(clamp(p.x, back_line() + 0.3, end_line() - 0.3), clamp(p.y, 0.3, width() - 0.3))
}

/// The nearest of the men offered in turn, each with his squared distance
/// (`V2::dist_sq`): the same pick as `min_by` on `V2::dist` (the first of
/// the smallest roots, by `total_cmp`), and each root worked out once at
/// most (world speed lane). A man no nearer on the square than the best so
/// far can't have a smaller root (the root is monotone, and a sum of
/// squares is never -0), so his isn't taken; the others take the root
/// `dist` gives and are kept on the same test as `min_by`'s.
#[derive(Default)]
struct Nearest {
    /// The best so far: who, his squared distance and its root.
    top: Option<(usize, f64, f64)>,
}

impl Nearest {
    #[inline]
    fn offer(&mut self, i: usize, q: f64) {
        match self.top {
            Some((_, bq, _)) if q >= bq => {}
            Some((_, _, bk)) => {
                let k = q.sqrt();
                if bk.same_cmp(&k).is_gt() {
                    self.top = Some((i, q, k));
                }
            }
            None => self.top = Some((i, q, q.sqrt())),
        }
    }

    /// Who.
    #[inline]
    fn get(&self) -> Option<usize> {
        self.top.map(|b| b.0)
    }

    /// Who, and his distance (the root `dist` gives).
    #[inline]
    fn best(&self) -> Option<(usize, f64)> {
        self.top.map(|b| (b.0, b.2))
    }
}

/// A wide receiver's or tight end's release off the line (minor bug 135):
/// he sees the snap, comes out of his stance and makes his release move, for
/// 0.6 of a second times his Release (0.7 to 1.3), at a tenth of his speed.
/// In NFL tracking a receiver has gone 0.2 yards and moves at 1.4 yards a
/// second half a second after the snap; the game's had gone 1.2 and ran 3.8
/// (0.5 of a second at a quarter of his speed before; the route speed lane,
/// 2026-12-27, `data/real-world/route_speed.json`; proposed, not confirmed).
const RELEASE: f64 = 0.6;
const RELEASE_PACE: f64 = 0.1;

/// The pace of a route up the stem, a share of his top speed. NFL receivers
/// settle at 7.9 yards a second on a go route, the fastest tenth at 9, where
/// the same men top out at 11 in a forty. It was 0.88, so a go route was
/// 11.2 yards deep two seconds after the snap and 20.5 at three (real 6.1
/// and 13.4). A forty a tenth of a second slower costs 0.2 yards a second on
/// a real deep route, which is what a share of top speed gives. Proposed, not
/// confirmed.
const ROUTE_PACE: f64 = 0.755;

/// The fastest anybody runs on a pass while the ball isn't in a runner's
/// hands, a share of his top speed: a receiver under a deep ball, and the man
/// who covers him. Both top out at 8.8 yards a second in NFL tracking (the
/// fastest tenth 9.85); in the game they ran 9.8 and 10.4. They look for a
/// ball or a man as they run. Proposed, not confirmed.
const FIELD_PACE: f64 = 0.865;

/// How late a road receiver leaves on the silent count, less so a focused
/// one.
fn silent_late(sim: &Sim, s: &Snap, i: usize) -> f64 {
    let conc = s.teams[0][sim.agents[i].p].trait20(Attr::Concentration, s.rules.level);
    SILENT_RELEASE * s.cond.crowd * clamp(1.0 - 0.05 * (conc - 10.0), 0.5, 1.5)
}

/// How long his release takes.
fn footwork(a: &Agent) -> f64 {
    RELEASE * clamp(1.3 - 0.006 * a.a(Attr::Release), 0.7, 1.3)
}

/// How fast a receiver runs his route before the ball is in the air: under
/// control, so he can break and find the ball (`ROUTE_PACE`). Under the ball
/// he opens up to `FIELD_PACE`.
fn route_pace(a: &Agent) -> f64 {
    ROUTE_PACE * a.vmax * (1.0 + a.pace)
}

/// How long a receiver takes to look for a ball that is up: at once on a
/// timing throw, a beat later when he is still running away from the
/// quarterback.
fn ball_look(sim: &Sim, r: usize, q: V2) -> f64 {
    let a = &sim.agents[r];
    let facing_qb = a.face.dot((q - a.pos).norm()) > -0.2;
    (if facing_qb { 0.1 } else { 0.25 }) + 0.003 * (100.0 - a.a(Attr::BallTracking))
}

/// Whether he has seen that the ball is up and his: he opens up to
/// `FIELD_PACE` on the way he is going, before he can read where a long one
/// comes down (`ball_react`). The passer leads him by the same (`Predict`).
fn opens_up(sim: &Sim, i: usize, qb: usize) -> bool {
    matches!(sim.ball, Ball::Air { target: Some(r), release, .. }
        if r == i && sim.t >= release + ball_look(sim, i, sim.agents[qb].pos))
}

/// One tick of a route. Up the stem he builds to the pace he runs it at, not
/// to a sprint he cuts short; out of the break he drives as hard as he can.
fn run_pace(a: &mut Agent, want: V2, broke: bool) {
    let top = if broke { a.vmax } else { route_pace(a) };
    a.steer_at(want, top);
}

/// Effort when the ball isn't his (`Sim::effort`; Cain, 2026-12-26; every
/// size here is proposed, not confirmed). The share of his route's pace a
/// spread of effort is worth on a route the ball isn't meant for. Small:
/// pace alone wins nothing, since a faster clear-out is only a deeper throw.
const EFFORT_ROUTE: f64 = 0.015;

/// How much of his effort shows on the second read's route. The first
/// read's runs his for the ball whoever he is.
const EFFORT_SECOND: f64 = 0.5;

/// The share of his pace in the scramble drill a spread of effort is worth.
const EFFORT_DRILL: f64 = 0.04;

/// The share of his pace on the way to a man he is sent to block downfield.
const EFFORT_TO_BLOCK: f64 = 0.03;

/// The share of his pace behind a teammate with the ball, looking for a man.
const EFFORT_ESCORT: f64 = 0.1;

/// How often a man defender takes his eyes off the usual receiver who isn't
/// getting the ball.
const LOOK_OFF_USUAL: f64 = 0.05;

/// How much a spread of effort moves that, on the log odds: a man two
/// spreads under is let go on about half his routes, one a spread over on
/// one in a hundred.
const LOOK_OFF_EFFORT: f64 = 1.6;

/// How much a point of the defender's Play Recognition over his league's
/// usual man in coverage moves it: he sees sooner who isn't coming.
const LOOK_OFF_READ: f64 = 0.015;

/// How far he cheats off his man toward the one the passer looks at, yards.
const LOOK_OFF_LEAN: f64 = 3.0;

/// How much later a man defender comes off his man for a ball to somebody
/// else, seconds a spread of the man's effort over the usual man's: he has
/// to turn and run with him. The other side of `looks_off`, so a level's
/// passing stays where it was.
const LATE_OFF: f64 = 0.15;

/// The chance a man defender looks off a receiver who isn't getting the
/// ball, by the receiver's effort (`Sim::effort`) and the defender's Play
/// Recognition over his league's usual man in coverage.
pub fn looks_off(effort: f64, read: f64) -> f64 {
    1.0 / (1.0 + ((1.0 / LOOK_OFF_USUAL - 1.0).same_ln() + LOOK_OFF_EFFORT * effort - LOOK_OFF_READ * read).same_exp())
}

/// Settles how hard each receiver runs his route on this snap, and which man
/// defenders notice: the man the passer looks at first runs it for the ball,
/// the second read some of the way, the rest by their effort
/// (`Sim::effort`). A defender on a man who jogs gets his eyes on the passer
/// and looks to help; on one at full speed he can't.
fn set_effort(sim: &mut Sim, ps: &Pass, off_n: usize) {
    if matches!(ps.concept.drop, Drop::Screen | Drop::Bubble) {
        return;
    }
    for i in 0..off_n {
        if !sent_out(sim, ps, i) {
            continue;
        }
        let away = match ps.reads.iter().position(|&r| r == i) {
            Some(0) => 0.0,
            Some(1) => EFFORT_SECOND,
            _ => 1.0,
        };
        if away == 0.0 {
            continue;
        }
        let h = sim.effort(i);
        sim.agents[i].pace = EFFORT_ROUTE * h * away;
        // The man on him feels it.
        for d in off_n..sim.agents.len() {
            if has_him(sim, d, i) {
                let typ = super::roster_fit::typical_cover(
                    sim.level,
                    sim.passer_league,
                    sim.player(d).position,
                    Attr::PlayRecognition,
                );
                let pr = sim.agents[d].a(Attr::PlayRecognition) - typ;
                if play_draw(sim, d, 0xEFF0) < away * looks_off(h, pr) {
                    sim.agents[d].peek_at = Some(clamp(1.2 - 0.005 * pr, 0.9, 1.5));
                }
            }
        }
    }
}

/// `(to - from).norm()` when `len` is `from.dist(to)`: the same heading,
/// bit for bit (world speed lane). A length that is not NaN is the same
/// number both ways (`from - to` is `to - from` negated exactly), so it
/// isn't worked out again; a NaN one may carry another payload, so then it
/// is, as `norm` did.
#[inline]
fn toward(from: V2, to: V2, len: f64) -> V2 {
    if len.is_nan() {
        return (to - from).norm();
    }
    let d = to - from;
    if len < 1e-9 { V2::default() } else { v2(d.x / len, d.y / len) }
}

/// One tick of a route: the point he runs at, how fast, whether he has
/// reached it (he moves on to the next point), and how far he is from the
/// point (`a.pos.dist(target)`, for his heading with `toward`). His level's
/// typical route runner (`rr_typ`) is looked up only at a break he has to
/// slow for, the one place it is read (a fixed table: the same number).
fn route_step(a: &Agent, pts: &[V2], next: usize, settle: bool, rr_typ: impl FnOnce() -> f64) -> (V2, f64, bool, f64) {
    let raw = pts[next];
    // The end line cut this point (`route_job_to`): he can't run through it.
    let wall = raw.x >= end_line() - 1.0;
    // Good route runners cut sharper: they start the break later and keep speed.
    let rr = a.a(Attr::RouteRunning);
    let vmax = route_pace(a);
    let switch = 0.6 + 0.012 * rr;
    let d_raw = a.pos.dist(raw);
    let done = d_raw < switch;
    // He keeps a couple of yards of room at the sideline.
    let target = v2(raw.x, clamp(raw.y, 2.5, width() - 2.5));
    let urg = if next + 1 == pts.len() && settle { 0.85 } else { 1.0 };
    // Off the sideline's room it is the same point (the same bits), so the
    // same distance: it isn't worked out again.
    let dist = if target.y.same_bits() == raw.y.same_bits() { d_raw } else { a.pos.dist(target) };
    // Before the break of a route that stops (hitch, curl, comeback) he
    // sinks his hips: he brakes so he can plant at the stem.
    let brake = a.brake();
    let speed = if next + 1 == pts.len() && settle {
        vmax.min(dist * 2.0)
    } else if settle && next + 2 == pts.len() {
        let stop = (2.0 * brake * 0.9 * dist).sqrt() + 1.0 + 0.03 * (rr - 50.0).max(0.0);
        (vmax * urg).min(stop)
    } else if next + 1 < pts.len() {
        // A sharp break needs him to gear down first; good route runners
        // carry more speed through it.
        let room = 2.0 * brake * 0.9 * (dist - 0.5).max(0.0);
        let full = vmax * urg;
        // Far enough from the break to brake down for any corner: the limit
        // is at least room's root, so it can't bind and the turn isn't
        // worked out (the same speed, bit for bit). The root is taken only
        // near the edge (`sq_ge`, the same answer).
        if sq_ge(room, full) {
            full
        } else {
            let rr_typ = rr_typ();
            let into = toward(a.pos, target, dist);
            let out = (pts[next + 1] - target).norm();
            let turn = into.dot(out).clamp(-1.0, 1.0).same_acos();
            let corner = vmax
                * (1.0 - (0.62 - 0.004 * (rr - 50.0) - BREAK_RR * (rr - rr_typ)) * (turn / 1.57).min(1.4)).max(0.15);
            let limit = (corner * corner + room).sqrt();
            full.min(limit)
        }
    } else {
        vmax * urg
    };
    // At the back of the end zone (goal-line passing lane): a point the end
    // line cut is where his route stops, so he gears down to stop there
    // with his feet in, as he would to plant at a stem. He used to run it
    // at full speed and on out the back: on 65% of the fades and 43% of the
    // corners thrown inside the 10 he was past the end line when the ball
    // came.
    let speed = if wall { speed.min((2.0 * brake * 0.9 * dist).sqrt()) } else { speed };
    (target, speed, done, dist)
}

/// A route the end line cut short (`route_job_to`): his last point is the
/// back of the end zone, so he stops there and holds, as a route that
/// settles does (goal-line passing lane).
fn walled(pts: &[V2]) -> bool {
    pts.last().is_some_and(|p| {
        let f = fade_spot(p.y);
        p.x >= end_line() - 1.0 || p.x == f.x && p.y == f.y
    })
}

/// Where a fade ends with the end line in its way (`FADE_ROOM`, `FADE_SIDE`),
/// on the side of the field `y` is on.
fn fade_spot(y: f64) -> V2 {
    v2(end_line() - FADE_ROOM, if y > mid() { width() - FADE_SIDE } else { FADE_SIDE })
}

/// The way he works to a ball near a line (goal-line passing lane): no
/// faster toward the end line or a sideline than he can stop with his feet
/// in (`feet_in`), as a receiver gathers to drag his toes. He used to run at
/// the ball at whatever pace the flight asked and carry on out, and the
/// catch never asked where he stood: 15% of the corners and 11% of the
/// fades thrown inside the 10, and 3% of the outs outside the 20, were
/// caught by a man out of bounds (`catch_point`). On his route `back` is a
/// yard; running to the ball, the 0.3 of `feet_in`.
fn inside_lines(a: &Agent, want: V2, back: f64) -> V2 {
    let k = 2.0 * a.brake() * 0.9;
    let cap = |v: f64, room: f64| if v > 0.0 { v.min((k * room.max(0.0)).sqrt()) } else { v };
    let x = cap(want.x, end_line() - back - a.pos.x);
    let y = if want.y > 0.0 { cap(want.y, width() - 0.3 - a.pos.y) } else { -cap(-want.y, a.pos.y - 0.3) };
    v2(x, y)
}

fn freelance_ok(sim: &mut Sim, i: usize, strictness: f64, trust: f64) -> bool {
    let gp = sim.player(i);
    let iq = 0.5 * gp.a(Attr::FootballIq) + 0.5 * gp.a(Attr::PlayRecognition);
    let p = clamp(0.25 + 0.008 * (iq - 50.0) + 0.5 * (trust - 0.5) - 0.025 * (strictness - 10.0), 0.05, 0.95);
    // Decide once per play: store in the bust flag's sibling via the random draw.
    let key = (sim.agents[i].id as u64 * 2654435761 + (sim.los * 10.0) as u64) % 1000;
    (key as f64 / 1000.0) < p
}

/// The blitzer a back in protection takes, if any, and whether his eyes read
/// one (`picks_up`) at all this tick.
fn blitz_threat(sim: &Sim, i: usize, qb: usize) -> (Option<usize>, bool) {
    let q = sim.agents[qb].pos;
    let me = sim.agents[i].pos;
    // The same tests on the squares (`sq_lt`) and the same pick as `min_by`
    // on the distance to the quarterback (`Nearest`; world speed lane).
    let mut near = Nearest::default();
    let mut read = false;
    for (d, a) in sim.agents.iter().enumerate() {
        if a.side == 1 && matches!(a.job, Job::Rush { .. }) && a.engaged.is_none() && a.up(sim.t) {
            let to_q = a.pos.dist_sq(q);
            if sq_lt(to_q, 6.0) && sq_lt(a.pos.dist_sq(me), 4.5) {
                read = true;
                if picks_up(sim, i, d) {
                    near.offer(d, to_q);
                }
            }
        }
    }
    (near.get(), read)
}

/// A back's eyes read a blitzer (`picks_up`): kept on plays that keep frames
/// so the tape shows his Play Recognition where the engine read it
/// (`Notes::eyes_on_blitz`; it showed it on every blitz, and on 16 high
/// school games the engine read it on 49% of them).
fn note_eyes(sim: &mut Sim, i: usize) {
    let id = sim.agents[i].id;
    if sim.record.is_some() && !sim.notes.eyes_on_blitz.contains(&id) {
        sim.notes.eyes_on_blitz.push(id);
    }
}

/// Does the back see and take this blitzer? His eyes (`protect_eyes`: his
/// football IQ and his play recognition) and blocking
/// against the blitzer's timing and disguise (blitzing). Decided once per
/// pair and snap, like `freelance_ok` (proposed, not confirmed: 85% at 60).
fn picks_up(sim: &Sim, i: usize, d: usize) -> bool {
    let (b, z) = (&sim.agents[i], &sim.agents[d]);
    let p = clamp(
        0.85 + 0.01 * (protect_eyes(sim, i) - 60.0) + 0.004 * (b.a(Attr::PassBlocking) - 60.0)
            - 0.008 * (z.a(Attr::Blitzing) - 60.0),
        0.4,
        0.98,
    );
    let key = (b.id as u64 * 2654435761 + z.id as u64 * 40503 + (sim.los * 10.0) as u64) % 1000;
    (key as f64 / 1000.0) < p
}

/// The hand fight (EG5, engine gaps item 23 of 2026-12-08; proposed, not
/// confirmed): a flag's chance a tick close to a receiver, the share that
/// are his hands to the face, and of the rest past 5 yards the share that
/// are a shove (illegal contact in the NFL, legal below it). Sized on the
/// mean of `match_check nfl 2000`'s seeds 1-4 read at real's man share
/// (0.0113 when man coverage alone fought, sized on seed 1 to every
/// scrimmage play's flags, runs' included).
const HAND_FIGHT: f64 = 0.0057;
const DEF_HANDS: f64 = 0.11;
const CHUCK: f64 = 0.4;

/// The share of the blocks in the back a blocker is placed to throw that
/// he throws (his Discipline and Blocking in Space move it), and the share
/// of those the crew sees and flags (EG5; proposed, not confirmed). The
/// first was 0.021 until the line ran to a thrown ball, which puts more
/// blockers behind a man in the open; a return's own share (`RET_IBB`) rose
/// by as much, so its blocks in the back are the same.
const IBB_THROW: f64 = 0.013;
const IBB_SEEN: f64 = 0.5;

pub(crate) fn escort(sim: &mut Sim, i: usize) {
    // Before the screen is caught, block for the back, not the quarterback.
    let (c, pre) = match (sim.screen, sim.ball) {
        (Some(r), Ball::Held(h))
            if h != r && sim.agents[h].side == sim.agents[i].side && sim.agents[h].label == "QB" =>
        {
            (r, true)
        }
        (Some(r), Ball::Air { .. }) => (r, true),
        _ => match sim.carrier() {
            Some(c) => (c, false),
            None => return,
        },
    };
    let los = sim.los;
    let me = sim.agents[i].pos;
    let mut cp = sim.agents[c].pos;
    if pre {
        // The convoy sets up for where he will catch it, not where he is now.
        if let Ball::Air { to, .. } = sim.ball {
            cp = to;
        } else if let Job::Route { pts, .. } = &sim.agents[c].job
            && let Some(&end) = pts.last()
        {
            cp = end;
        }
    }
    let side = sim.agents[i].side;
    // The man to block: a free pursuer near the ball, or one coming at it
    // from in front of the runner (a return wall picks them up early).
    // The same tests on the squared distances (`sq_lt`) and the same pick as
    // `min_by` on his distance (`Nearest`): roots only where they decide
    // (world speed lane). Every test is pure, so the order is free.
    let mut near = Nearest::default();
    let share = sim.screen.is_some();
    for (d, a) in sim.agents.iter().enumerate() {
        if a.side == side || a.engaged.is_some() || !sim.blockable(d) {
            continue;
        }
        let dp = a.pos;
        let q_me = dp.dist_sq(me);
        // A screen's convoy shares the men out: the nearest blocker who is
        // free to take him has him, and the next one looks for the next man.
        if share
            && sim.agents.iter().enumerate().any(|(o, x)| {
                o != i
                    && x.side == side
                    && x.engaged.is_none()
                    && matches!(x.job, Job::Escort)
                    && x.beat_by != Some(d)
                    && {
                        let q = dp.dist_sq(x.pos);
                        q < q_me || q == q_me && o < i
                    }
            })
        {
            continue;
        }
        // Before the screen is caught the rushers are let through; the
        // blockers look for the second level.
        let second = !pre || (a.smell || !matches!(a.job, Job::Rush { .. })) && sq_lt(q_me, 4.0);
        let q_c = dp.dist_sq(cp);
        if second && (sq_lt(q_c, 10.0) || (dp.x - cp.x) * sim.goal > 0.0 && sq_lt(q_c, 30.0) && sq_lt(q_me, 12.0)) {
            near.offer(d, q_me);
        }
    }
    let threat = near.get();
    // A block in the back (engine gaps lane EG5): the man's back to him, the
    // blocker inside the 45 degrees behind the way he runs. Blockers are
    // taught not to throw it: he stays on his path to the ball and lets
    // the man go, unless he loses his head, decided once a pair a snap by
    // his Discipline and his Blocking in Space. One he throws is flagged
    // when the crew sees it. (Every block from behind 0.5 yards along the
    // man's run was thrown and 7.5% of them flagged: 0.29 accepted a team
    // game on scrimmage plays, real 0.031. Proposed, not confirmed.)
    let from_behind = |sim: &Sim, d: usize| {
        let (to, v) = (sim.agents[d].pos - me, sim.agents[d].vel);
        v.len() > 3.0 && to.dot(v.norm()) > 0.71 * to.len()
    };
    let throws_it = |sim: &Sim, d: usize| {
        let p = clamp(
            IBB_THROW
                * (1.0
                    - 0.06 * (sim.trait20(i, Attr::Discipline) - 10.0)
                    - 0.008 * (sim.agents[i].a(Attr::BlockingInSpace) - 60.0)),
            0.2 * IBB_THROW,
            2.0 * IBB_THROW,
        );
        let key =
            (sim.agents[i].id as u64 * 2654435761 + sim.agents[d].id as u64 * 40503 + (sim.los * 10.0) as u64) % 1000;
        // A return's blocker throws it more often (bug 403, `Sim.ibb`).
        (key as f64 / 1000.0) < p * sim.ibb
    };
    match threat {
        Some(d)
            if sim.closest(i, d) < 1.3 && sim.lands_block(i, d, cp) && (!from_behind(sim, d) || throws_it(sim, d)) =>
        {
            if from_behind(sim, d) && sim.rng.chance(IBB_SEEN * sim.crew.holding * sim.mood.flags[side]) {
                let (id, side, at) = (sim.agents[i].id, side, me.x);
                sim.notes.fouls.push(Foul { kind: FoulKind::IllegalBlock, side, player: id, at });
            }
            sim.engage(i, d, false);
        }
        Some(d) => {
            // Get in his path to the ball, at speed.
            let dp = sim.agents[d].pos;
            let spot = dp + (cp - dp).norm().scale(0.8) + sim.agents[d].vel.scale(0.2);
            let vm = sim.agents[i].vmax;
            let want = if spot.dist(me) > 2.0 {
                (spot - me).norm().scale(vm)
            } else {
                sim.agents[d].vel + (spot - me).scale(3.0)
            };
            sim.steer(i, want);
        }
        None => {
            let mut ahead = cp + v2(4.0 * sim.goal, (me.y - cp.y).clamp(-3.0, 3.0));
            if pre {
                // Set up the convoy just past the line, outside the back.
                ahead = v2(los + 1.5, cp.y + (me.y - cp.y).clamp(-4.0, 4.0) * 0.5);
            }
            let work = 0.8 * (1.0 + EFFORT_ESCORT * sim.effort(i));
            sim.go_to(i, ahead, work);
        }
    }
}

/// The longest throw a passer has, in the air (engine gaps item 15): a
/// level's typical starter throws 65 yards in the NFL, 60 in college and 52
/// at high school, half a yard more or less a point of arm strength
/// (proposed, not confirmed; real NFL Hail Marys from 50-60 yards out
/// scored 3 times in 26, from 40-50 once in 26, nflverse 2021-2025, so a
/// typical arm gets there).
pub fn longest_throw(level: crate::Level, arm: f64) -> f64 {
    let typ = super::synthetic::typical(level, crate::positions::Position::QB, Attr::ArmStrength);
    let base = match level {
        crate::Level::NFL => 65.0,
        crate::Level::HS => 52.0,
        _ => 60.0,
    };
    base + 0.5 * (arm - typ)
}

/// A Hail Mary's route (engine gaps item 15): straight up the field, then
/// to his spot three yards deep in the end zone, the receivers a few yards
/// apart across the middle by where they lined up, and he waits there for
/// the ball.
fn hail_route(a: &Agent, los: f64, by: f64) -> Job {
    let lane = clamp(mid() + HAIL_SPREAD * (a.pos.y - by), mid() - 8.0, mid() + 8.0);
    let pts = vec![v2(los + 6.0, a.pos.y), v2(goal() + 3.0, lane)];
    Job::Route { pts, next: 0, settle: true, name: "Hail Mary", release_delay: 0.0 }
}

/// The defense against a Hail Mary (engine gaps item 15): it knows it is
/// coming. Every man not rushing drops to the goal line and plays the ball
/// from among the receivers: a line of them across the middle at the goal
/// line and one deeper in the end zone, alternately, three yards apart.
fn hail_defense(sim: &mut Sim, off_n: usize) {
    let drop: Vec<usize> =
        (off_n..sim.agents.len()).filter(|&i| !matches!(sim.agents[i].job, Job::Rush { .. })).collect();
    let n = drop.len() as f64;
    let mut by_y = drop.clone();
    by_y.sort_by(|&a, &b| sim.agents[a].pos.y.same_cmp(&sim.agents[b].pos.y));
    for (k, &i) in by_y.iter().enumerate() {
        let y = mid() + 3.0 * (k as f64 - (n - 1.0) / 2.0);
        let x = goal() + if k % 2 == 0 { 0.5 } else { 4.5 };
        sim.agents[i].job = Job::Zone { spot: v2(x, y), deep: true, width: 3.0, matched: false };
    }
}

/// The passer on a Hail Mary (engine gaps item 15): he holds it until his
/// deepest man is within `HAIL_THROW_AT` of the goal line, the rush is on
/// him or `HAIL_WAIT` has gone, then throws it up three yards into the end
/// zone among his men, or as far as his arm takes it.
fn hail_throw(
    sim: &mut Sim,
    ps: &mut Pass,
    qb: usize,
    s: &Snap,
    pressure: f64,
    soon: f64,
) -> Option<(V2, usize, f64, f64, f64)> {
    let q = sim.agents[qb].pos;
    let rec: Vec<usize> = (0..sim.agents.len())
        .filter(|&i| {
            sim.agents[i].side == 0 && sim.agents[i].up(sim.t) && matches!(sim.agents[i].job, Job::Route { .. })
        })
        .collect();
    let deep = rec.iter().map(|&i| sim.agents[i].pos.x).fold(f64::NEG_INFINITY, f64::max);
    if rec.is_empty() || !(deep >= goal() - HAIL_THROW_AT || sim.t >= HAIL_WAIT || soon < 0.4) {
        return None;
    }
    let cy = rec.iter().map(|&i| sim.agents[i].pos.y).sum::<f64>() / rec.len() as f64;
    let spot = v2(goal() + 3.0, cy);
    let arm = sim.agents[qb].a(Attr::ArmStrength);
    let longest = longest_throw(sim.level, arm);
    let p = if q.dist(spot) > longest { q + (spot - q).norm().scale(longest) } else { spot };
    let r = rec.iter().copied().min_by(|&a, &b| sim.agents[a].pos.dist(p).same_cmp(&sim.agents[b].pos.dist(p)))?;
    let dist = q.dist(p);
    let flight = ball_flight(arm, dist);
    let out = throw(sim, ps, qb, r, p, flight, pressure, s);
    // Everyone goes up for it: the other receivers run to where the ball
    // comes down, as the men at the goal line break on it.
    if let Ball::Air { to, .. } = sim.ball {
        for i in rec {
            if i != r {
                sim.agents[i].job =
                    Job::Route { pts: vec![to], next: 0, settle: true, name: "Hail Mary", release_delay: 0.0 };
            }
        }
    }
    Some(out)
}

/// A ball thrown up into a crowd (a Hail Mary, engine gaps item 15). Every
/// man on his feet within `CROWD_REACH` of where it comes down goes up for
/// it, and the best high point gets a hand on it first: his reach at the
/// top of his jump, less `CROWD_YARD` inches for each yard he is away, with
/// his timing (Jumping, the Highpointer link) and a little luck. A defender
/// who gets there first picks it with his hands (`CROWD_PICK` for a
/// typical starter's) or knocks it down; a receiver catches it among the
/// defenders around him by his contested catch (`CROWD_CATCH`, over one
/// and `CROWD_HELP` for each defender within a yard and a half). A ball nobody
/// holds is tipped up for the next man now and then (`CROWD_TIP`), twice
/// at most. Returns what happened and the man it went to (proposed, not
/// confirmed: sized to real NFL Hail Marys, 2021-2025, 35+ air yards on a
/// half's last snap from 30-70 yards out: 62 throws, 8.1% caught, 6.5%
/// scored, 29% picked; the engine 6.4% and 29% at their mix of distances,
/// `match_check nfl 2000` on seeds 1 and 2).
fn crowd_ball(sim: &mut Sim, r: usize, to: V2) -> (Catch, usize) {
    let mut men: Vec<(f64, usize)> = Vec::new();
    for i in 0..sim.agents.len() {
        if !sim.agents[i].up(sim.t) || sim.agents[i].pos.dist(to) > CROWD_REACH {
            continue;
        }
        let timing = 0.1 * (sim.agents[i].a(Attr::Jumping) - 60.0) + sim.player(i).links.edge(&[Link::Highpointer]);
        let score = high_reach(sim, i, true) + timing - CROWD_YARD * sim.agents[i].pos.dist(to) + 3.0 * gauss(sim.rng);
        men.push((score, i));
    }
    men.sort_by(|a, b| b.0.same_cmp(&a.0));
    let sep = (0..sim.agents.len())
        .filter(|&d| sim.agents[d].side == 1)
        .map(|d| sim.agents[d].pos.dist(sim.agents[r].pos))
        .fold(f64::INFINITY, f64::min);
    // A ball that comes down short of the goal line is the defense's to
    // play: its men wait there facing it, the receivers come back to it.
    let short = if to.x < goal() { CROWD_SHORT } else { 1.0 };
    for &(_, i) in men.iter().take(3) {
        if sim.agents[i].side == 1 {
            if sim.rng.chance(CROWD_PICK * ball_hands(sim, i) / 70.0) {
                return (Catch::Intercepted(i, sep), r);
            }
        } else {
            let a = &sim.agents[i];
            let near = (0..sim.agents.len())
                .filter(|&d| sim.agents[d].side == 1 && sim.agents[d].up(sim.t) && sim.agents[d].pos.dist(a.pos) < 1.5)
                .count() as f64;
            let fight = 0.5 * a.a(Attr::ContestedCatch) + 0.25 * a.a(Attr::Strength) + 0.25 * a.a(Attr::Jumping);
            if sim.rng.chance(clamp(CROWD_CATCH * short * fight / 70.0 / (1.0 + CROWD_HELP * near), 0.0, 0.9)) {
                return (Catch::Complete(sep), i);
            }
        }
        if !sim.rng.chance(CROWD_TIP) {
            break;
        }
    }
    let pbu = men.iter().find(|m| sim.agents[m.1].side == 1).map(|m| sim.agents[m.1].id);
    (Catch::Incomplete { drop: false, pbu, sep }, r)
}

/// The last play's laterals (engine gaps item 16): a man with the ball and a
/// tackler about to have him pitches it back to a teammate trailing the play
/// within `LAT_RANGE`, who gathers it by his hands, less for a long toss;
/// one he can't is on the ground and live (`Sim::fumble_going`, engine gaps
/// item 4). True when he let it go.
fn lateral(sim: &mut Sim, c: usize) -> bool {
    let me = sim.agents[c].pos;
    let near = (0..sim.agents.len())
        .filter(|&d| sim.agents[d].side != 0 && sim.agents[d].up(sim.t) && sim.agents[d].engaged.is_none())
        .map(|d| sim.agents[d].pos.dist(me))
        .fold(f64::INFINITY, f64::min);
    if near > LAT_THREAT {
        return false;
    }
    let mate = (0..sim.agents.len())
        .filter(|&j| {
            let a = &sim.agents[j];
            j != c
                && a.side == 0
                && a.up(sim.t)
                && a.engaged.is_none()
                && (a.pos.x - me.x) * sim.goal <= -0.5
                && a.pos.dist(me) <= LAT_RANGE
                && a.pos.dist(me) >= 2.0
        })
        .min_by(|&a, &b| sim.agents[a].pos.dist(me).same_cmp(&sim.agents[b].pos.dist(me)));
    let Some(j) = mate else { return false };
    let toss = sim.agents[j].pos.dist(me);
    sim.notes.laterals += 1;
    let hands = clamp(0.93 + 0.003 * (sim.agents[j].a(Attr::Catching) - 60.0) - 0.008 * (toss - 3.0), 0.6, 0.98);
    sim.agents[c].job = Job::Escort;
    if sim.rng.chance(hands) {
        sim.ball = Ball::Held(j);
        sim.agents[j].job = Job::Carrier;
        if (sim.agents[j].pos.x - sim.progress) * sim.goal > 0.0 {
            sim.progress = sim.agents[j].pos.x;
        }
    } else {
        let v = sim.agents[j].vel;
        sim.fumble_going(j, FumbleHow::Pitch, v);
    }
    true
}

/// Two-minute drill: get what you can, then get out of bounds.
fn hurry_run(sim: &mut Sim, c: usize) {
    let me = sim.agents[c].pos;
    let side = if me.y > mid() { 1.0 } else { -1.0 };
    // The root of the least square: the least distance (see the scramble
    // drill), one root (world speed lane).
    let near = (0..sim.agents.len())
        .filter(|&d| sim.agents[d].side != sim.agents[c].side && sim.agents[d].up(sim.t))
        .map(|d| sim.agents[d].pos.dist_sq(me))
        .fold(f64::INFINITY, f64::min)
        .sqrt();
    if near < 4.0 {
        let dir = v2(0.45 * sim.goal, side).norm();
        let vm = sim.agents[c].vmax;
        sim.steer(c, dir.scale(vm));
        if (me.x - sim.progress) * sim.goal > 0.0 {
            sim.progress = me.x;
        }
    } else {
        sim.run_carrier(c, None);
    }
}

/// A scrambling quarterback slides past the sticks or before a big hit.
fn slide(sim: &mut Sim, c: usize, s: &Snap) -> bool {
    let me = sim.agents[c].pos;
    if me.x < s.los + 1.0 {
        return false;
    }
    // The root of the least square: the least distance (see the scramble
    // drill), one root (world speed lane).
    let near = (0..sim.agents.len())
        .filter(|&d| sim.agents[d].side == 1 && sim.agents[d].up(sim.t) && sim.agents[d].engaged.is_none())
        .map(|d| sim.agents[d].pos.dist_sq(me))
        .fold(f64::INFINITY, f64::min)
        .sqrt();
    let past = me.x >= s.los + s.togo;
    // Contact willingness (tendencies; toughness decided this before): one
    // who avoids contact slides early and short of the sticks, one who
    // seeks it (above 12, as toughness above 12 did) lowers his shoulder
    // unless he is past them.
    let contact = sim.tend(c, Tend::Contact);
    let early = 2.2 + 1.0 * ((9.0 - contact) / 8.0).max(0.0);
    if near < early && (past || contact < 12.0) {
        sim.progress = sim.progress.max(me.x - 0.5);
        sim.dead = true;
        sim.ball = Ball::Dead(me);
        sim.notes.tend.slid = true;
        late_on_slide(sim, c);
        return true;
    }
    false
}

/// The share of hit fouls at the catch point that are high and led with
/// the helmet: targeting under the college and high school rules, the
/// rest unnecessary roughness (coach fire, item 4). Proposed, not
/// confirmed: a defenseless receiver is where most targeting is called;
/// with the tackles' share (`sim::HIGH_ON_TACKLE`) FBS calls about 0.04
/// targeting fouls a team game (cfbfastR 2022-2025: 0.031 to 0.043).
pub const HIGH_AT_CATCH: f64 = 0.7;
/// The same share on a hit on a sliding quarterback (he is going down, so
/// the hit is high). Proposed, not confirmed.
pub const HIGH_ON_SLIDE: f64 = 0.6;
/// The chance a defender closing fast on a sliding quarterback hits him
/// anyway, for a typical man at full speed and close (coach fire, item 4).
/// Proposed, not confirmed, and a guess: no real count of flags on slides
/// was found. Few defenders are that close and fast as he goes down, so
/// about 1 in 100 of the test league's slides draws a flag (`fire_check
/// hits`, 400 games a level).
const SLIDE_HIT: f64 = 0.255;
/// A flagged hit on a defenseless receiver at the catch (0.05 before EG5;
/// proposed, not confirmed).
const CATCH_HIT_FOUL: f64 = 0.0425;
/// Tendency points of flinch at which a short-armed ball over the middle
/// gets the "heard footsteps" tag (coach fire, item 8).
pub const FOOTSTEPS_TAG: f64 = 0.5;

/// A hit on a sliding quarterback (coach fire, item 4): the nearest free
/// defender, coming on fast and close as he goes down, doesn't pull up. His
/// Discipline, Big Hit habit and temper read as at the catch point; the
/// flag is unnecessary roughness, or targeting where the rule has it.
fn late_on_slide(sim: &mut Sim, c: usize) {
    let me = sim.agents[c].pos;
    let Some(d) = (0..sim.agents.len())
        .filter(|&d| sim.agents[d].side == 1 && sim.agents[d].up(sim.t) && sim.agents[d].engaged.is_none())
        .min_by(|&x, &y| sim.agents[x].pos.dist_sq(me).same_cmp(&sim.agents[y].pos.dist_sq(me)))
    else {
        return;
    };
    let dist = sim.agents[d].pos.dist(me);
    let closing = sim.agents[d].vel.dot((me - sim.agents[d].pos).norm());
    if dist > 2.5 || closing < 4.0 {
        return;
    }
    let disc = sim.trait20(d, Attr::Discipline);
    let wild = (1.0 + 0.7 * sim.lean(d, Tend::BigHit)).max(0.2);
    let p = SLIDE_HIT
        * (1.0 - dist / 2.5)
        * ((closing - 4.0) / 3.0).min(1.0)
        * (1.35 - disc / 20.0).max(0.2)
        * wild
        * sim.temper(d)
        * super::fouls::hit_restraint(sim.fouls);
    if sim.rng.chance(p) {
        let force = sim.hit_force(d, c, 1.0);
        sim.note_hit(d, c, force);
        sim.hit_foul(d, me.x, HIGH_ON_SLIDE, true);
        sim.injury_check(c, force, super::sim::PASSER_SHARE, Cause::Passer);
        sim.injury_check(d, force, super::sim::TACKLER_SHARE, Cause::Tackling);
    }
}

/// The jet sweep at a real one's speed (`data/real-world/wide_runs.json`:
/// 98 of them, NFL 2022): he is on his way across at `JET_SNAP` yards a
/// second, takes the ball at `JET_TIME` seconds at `JET_HAND` yards a second,
/// runs on at `JET_PACE` of his top speed (real 7.9) and `JET_DEEP` yards
/// behind the line until he is `JET_TURN` yards outside the ball or a free
/// defender is within `JET_FREE`, and turns up at `JET_UP`. He had it at 0.25
/// seconds at a full sprint and crossed the line at 1.7 seconds (real 3.1).
/// The play's timing with the snap sets his pace to the ball, not his speed
/// (`jet_pace`, up to 0.75 of his top speed): at a share of his top speed a
/// faster man was at the quarterback too soon, before his blocks, and 10
/// points of Speed cost a jet 0.04 yards (now they gain it 0.11).
/// (Proposed, not confirmed; the open-field speed lane, 2026-12-31.)
const JET_SNAP: f64 = 5.8;
const JET_HAND: f64 = 7.3;
const JET_TIME: f64 = 0.8;
const JET_PACE: f64 = 0.77;
const JET_DEEP: f64 = 3.6;
const JET_TURN: f64 = 10.0;
const JET_FREE: f64 = 3.0;
const JET_UP: f64 = 0.9;

/// The jet man's pace on his way to the ball, `done` of the way there
/// (`JET_SNAP`, `JET_HAND`).
fn jet_pace(vmax: f64, done: f64) -> f64 {
    (JET_SNAP + (JET_HAND - JET_SNAP) * done).min(vmax * 0.75)
}

/// The toss at a real one's speed (291 of them): the back runs out and
/// catches it at `TOSS_TIME` seconds, `TOSS_BACK` yards behind the line and
/// `TOSS_OUT` outside the ball, at `TOSS_CATCH` yards a second (never over
/// 0.7 of his top speed), then runs for the edge at `TOSS_PACE` of his top
/// speed until the line (real 6.6 yards a second). A fast back gets there
/// sooner. He took it behind the center at 0.6 seconds and was over the line
/// at 1.9 (real 3.4). (Proposed, not confirmed; the same lane.)
const TOSS_TIME: f64 = 1.5;
const TOSS_BACK: f64 = 6.5;
const TOSS_OUT: f64 = 4.2;
const TOSS_CATCH: f64 = 5.9;
const TOSS_PACE: f64 = 0.72;

/// The zone read's read key (realism audit item 3, college quarterback runs,
/// 2026-11-27): how often he crashes on the back with a typical runner at
/// quarterback, and how much less often a point of the quarterback's legs
/// against his league's typical starter (`flow::qb_legs`), since a staff
/// tells its end to squeeze and play the quarterback when he can hurt them
/// and to take the back when he can't. Proposed, not confirmed.
const READ_CRASH: f64 = 0.3;
pub(super) const READ_CRASH_LEGS: f64 = 0.008;
/// Seconds after the snap the read key shows his plan, crash or sit: his
/// first step is the quarterback's read at the mesh. Proposed, not
/// confirmed.
pub(super) const READ_SHOW: f64 = 0.1;
/// Yards behind the line he crashes to, flat down it on the back's path: a
/// deeper crash put him in the quarterback's path, so a keep against a
/// crash lost ground on one carry in five. Proposed, not confirmed.
const READ_CRASH_DEPTH: f64 = 0.5;
/// The tail man's speed at the snap, a share of his top speed, and when the
/// flexbone's fullback gets the ball under center (option offense OP1;
/// proposed, not confirmed).
const TAIL_PACE: f64 = 0.7;
const FLEX_MESH: f64 = 0.7;
/// When the ball is in the fullback's belly on the option from the gun, and
/// how much longer a fake off the flexbone holds a man than any other
/// (seconds, before the seller's hands and his own discipline).
const GUN_MESH: f64 = 0.85;
const OPTION_HOLD: f64 = 0.4;
/// How long the quarterback takes to get behind his fullback on the follow
/// from under center, seconds (proposed, not confirmed).
const FOLLOW_STEP: f64 = 0.6;
/// How far from the ball the edge men line up against the flexbone, a yard
/// and a half outside the slotback.
const FLEX_EDGE: f64 = 5.8;
/// Yards outside the read key the quarterback aims when he keeps it, when
/// the key is wider than his own aim.
const KEEP_OUTSIDE: f64 = 2.5;
/// Seconds the mesh ride holds the read key on his plan after the ball
/// goes, for the typical starter's ball handling (the fake's sell,
/// `SELL_PER_POINT`, a point either way): a man who crashed keeps on his
/// course after a keep, a man who sat stays home after a handoff, until he
/// sees who has it. Proposed, not confirmed.
pub(super) const MESH_HOLD: f64 = 0.35;

/// The zone read's read key: the first man on the line outside the last
/// blocker on the backside (the backside tackle, or a tight end beyond
/// him), whom the line leaves alone for the quarterback to read. Before the
/// read key the line blocked whoever was there and the quarterback read
/// the nearest free man, so the end was most often blocked and a keep was
/// read off a man who wasn't playing it.
fn read_key(sim: &Sim, off_n: usize, roles: &[Option<ORole>], dir: f64) -> Option<usize> {
    let edge = (0..off_n)
        .filter(|&i| roles[i].is_some_and(|r| r.is_line() || matches!(r, ORole::TE | ORole::TE2 | ORole::TE3)))
        .min_by(|&a, &b| (sim.agents[a].pos.y * dir).same_cmp(&(sim.agents[b].pos.y * dir)))?;
    let ey = sim.agents[edge].pos.y;
    (off_n..sim.agents.len())
        .filter(|&d| {
            let a = &sim.agents[d];
            a.pos.x < sim.los + 2.5 && (a.pos.y - ey) * dir < -0.6 && (a.pos.y - ey).abs() < 5.0
        })
        .min_by(|&a, &b| (sim.agents[a].pos.y - ey).abs().same_cmp(&(sim.agents[b].pos.y - ey).abs()))
}

/// The zone read: keep it if the backside end crashes on the back. The
/// quarterback reads the read key while nobody has blocked him, else the
/// nearest free man on the backside; a sharp one reads him right more often.
/// On an order (lane OP3) he reads nobody.
fn read_option(sim: &mut Sim, s: &Snap, qb: usize, off_n: usize) -> bool {
    use super::option::{Duty, Order, note};
    let (dir, order) = (s.call.dir, s.call.ordered());
    let q = sim.agents[qb].pos;
    let end = sim.read_key.filter(|&e| sim.agents[e].engaged.is_none()).or_else(|| {
        (off_n..sim.agents.len())
            .filter(|&d| {
                sim.agents[d].engaged.is_none()
                    && (sim.agents[d].pos.y - q.y) * dir < -1.5
                    && sim.agents[d].pos.x < sim.los + 3.0
            })
            .min_by(|&a, &b| sim.agents[a].pos.dist(q).same_cmp(&sim.agents[b].pos.dist(q)))
    });
    let crash = end.is_some_and(|e| sim.agents[e].vel.y * dir > 1.0 || (sim.agents[e].pos.y - q.y).abs() < 2.5);
    let keep = match (order, end) {
        (Some(o), _) => o != Order::Give,
        (None, None) => false,
        (None, Some(_)) => {
            let iq = sim.agents[qb].a(Attr::Decisions);
            let right = sim.rng.chance(clamp(0.55 + 0.005 * iq, 0.5, 0.97));
            if right { crash } else { !crash }
        }
    };
    let took = if crash { Duty::Dive } else { Duty::Keeper };
    note(sim, s, true, if keep { Order::Keep } else { Order::Give }, end.map(|e| (e, took, keep == crash)));
    keep
}

/// A run that starts one way and goes the other.
fn misdirection(s: &Snap) -> bool {
    matches!(
        s.call.kind,
        PlayKind::Run(RunConcept::Counter | RunConcept::Trap | RunConcept::BuckSweep | RunConcept::JetSweep)
    )
}

/// The men an RPO's throw can go to: the first read, and the concept's
/// others on his side of the ball, since the one defender the quarterback
/// reads is on that side.
fn rpo_reads(sim: &Sim, c: &PassConcept, roles: &[Option<ORole>], by: f64) -> Vec<usize> {
    let mut reads: Vec<usize> = c.reads.iter().filter_map(|r| roles.iter().position(|x| *x == Some(*r))).collect();
    if let Some(&first) = reads.first() {
        let side = sim.agents[first].pos.y - by;
        reads.retain(|&r| (sim.agents[r].pos.y - by) * side > 0.0);
    }
    reads
}

/// A screen, or the bubble tagged on a run, with the ball still in the
/// passer's hands.
fn screen_held(pass: Option<&Pass>, s: &Snap) -> bool {
    match (pass, s.call.kind) {
        (Some(p), _) => p.thrown.is_none() && p.concept.depth == PassDepth::Screen,
        (None, PlayKind::Rpo(_, k)) => pass_concept(k).depth == PassDepth::Screen,
        _ => false,
    }
}

/// On a screen to a receiver, before he has the ball: the man it goes to on
/// blocker `i`'s side and where he will catch it.
fn screen_lead(sim: &Sim, pass: Option<&Pass>, s: &Snap, i: usize, roles: &[Option<ORole>]) -> Option<(usize, V2)> {
    let c = match (pass, s.call.kind) {
        (Some(p), _) => p.concept,
        (None, PlayKind::Rpo(_, k)) => pass_concept(k),
        _ => return None,
    };
    if c.depth != PassDepth::Screen {
        return None;
    }
    match sim.ball {
        Ball::Air { to, target: Some(r), .. } => return Some((r, to)),
        Ball::Held(h) if sim.agents[h].label == "QB" => {}
        _ => return None,
    }
    let side = sim.agents[i].pos.y - s.ball_y;
    let r = (0..roles.len()).find(|&r| {
        r != i
            && roles[r].is_some_and(|x| c.reads.contains(&x))
            && matches!(sim.agents[r].job, Job::Route { name: "bubble" | "screen", .. })
            && (sim.agents[r].pos.y - s.ball_y) * side > 0.0
    })?;
    let a = &sim.agents[r];
    // Where the route takes him by the time the ball gets there.
    let left = (SCREEN_CATCH - sim.t).max(0.0);
    let (at, _) = route_ahead(sim, r, left);
    Some((r, if at.dist(a.pos) < 15.0 { at } else { a.pos }))
}

/// The most dangerous man for a receiver blocking on a screen: the free
/// defender who would be on the catch first, of those he can get to.
fn most_dangerous(sim: &Sim, off_n: usize, i: usize, r: usize, at: V2) -> Option<usize> {
    let me = sim.agents[i].pos;
    (off_n..sim.agents.len())
        .filter(|&d| {
            let a = &sim.agents[d];
            sim.blockable(d)
                && a.engaged.is_none()
                && a.pos.dist(me) < 9.0
                && !matches!(a.job, Job::Rush { .. })
                && !(0..off_n).any(|o| {
                    o != i && o != r && matches!(sim.agents[o].job, Job::RunBlock { target: Some(x), .. } if x == d)
                })
        })
        .min_by(|&a, &b| {
            let eta = |d: usize| sim.agents[d].pos.dist(at) / sim.agents[d].vmax.max(1.0);
            eta(a).same_cmp(&eta(b))
        })
}

/// A man in coverage near the receiver a screen goes to reads him, not the
/// back's fake: a receiver who steps back for the ball tells him at once.
fn keys_screen(sim: &Sim, d: usize, off_n: usize, pass: Option<&Pass>) -> bool {
    let Some(ps) = pass else { return false };
    if ps.concept.depth != PassDepth::Screen || matches!(sim.agents[d].job, Job::Rush { .. }) {
        return false;
    }
    ps.reads
        .iter()
        .any(|&r| r < off_n && sim.agents[r].label == "WR" && sim.agents[r].pos.dist(sim.agents[d].pos) < SCREEN_NEAR)
}

/// The defender in conflict on an RPO and his plan for the snap. He is the
/// man inside the throw who has a run fit and a piece of the throw: the
/// nearest to the target of the men off the rush, between the ball and the
/// target, within nine yards of the line. The corner over an outside
/// receiver and the man covering him one on one have no run fit to pull
/// them, so they are nobody's read; a man on the slot leaves the bubble
/// covered, and the ball is handed off. In conflict, he fits the run or
/// stays under the throw, as real staffs teach the overhang to slow-play
/// it: he fits more often the more he flies downhill and the less
/// disciplined he is, and the better the quarterback rides the mesh.
///
/// The quarterback used to read the man nearest the target, whoever he was.
/// On the glance that was the corner on the receiver, and where he stood
/// and went came from the coverage alone, so the throw was the coverage's:
/// against Cover 3 it was pulled on 95% of snaps and against Cover 1 on 3%,
/// always into the look it beats.
fn rpo_plan(sim: &mut Sim, qb: usize, tgt: usize, off_n: usize, roles: &[Option<ORole>], mesh_t: f64) {
    let rp = sim.agents[tgt].pos;
    let by = sim.agents[qb].pos.y;
    let wide = matches!(roles[tgt], Some(ORole::X | ORole::Z));
    let on_him = |a: &Agent| matches!(a.job, Job::Man { target, .. } if target == tgt);
    sim.rpo_key = (off_n..sim.agents.len())
        .filter(|&d| {
            let a = &sim.agents[d];
            !matches!(a.job, Job::Rush { .. })
                && a.pos.x < sim.los + 9.0
                && !(wide && (on_him(a) || a.label == "CB"))
                && (a.pos.y - by) * (rp.y - by) > 0.0
                && (a.pos.y - by).abs() <= (rp.y - by).abs() + 1.0
        })
        .min_by(|&a, &b| sim.agents[a].pos.dist(rp).same_cmp(&sim.agents[b].pos.dist(rp)));
    let Some(k) = sim.rpo_key else { return };
    if on_him(&sim.agents[k]) {
        return;
    }
    let bite = clamp(1.5 - 0.05 * sim.trait20(k, Attr::Discipline), 0.5, 1.5);
    let sell = mesh_sell(sim, qb);
    let downhill = sim.lean(k, Tend::Downhill);
    let fit = clamp(RPO_FIT * bite * (1.0 + 0.9 * downhill) * sell, 0.05, 0.9);
    sim.rpo_fit = sim.rng.chance(fit);
    let a = &mut sim.agents[k];
    a.read_at = if sim.rpo_fit { a.read_at.min(mesh_t - RPO_COMMIT) } else { a.read_at.max(mesh_t + MESH_HOLD * sell) };
}

/// How well the quarterback sells the mesh, about his level's typical
/// starter (Ball Handling).
pub(super) fn mesh_sell(sim: &Sim, qb: usize) -> f64 {
    let typ = sim.typical_passer(Attr::BallHandling);
    (SELL_PER_POINT * (sim.agents[qb].a(Attr::BallHandling) - typ)).same_exp()
}

/// A corner in zone reads the receiver over him: one who blocks tells him
/// run, one who runs a route holds him in his coverage until the ball is in
/// the back's hands. On an RPO he used to read the run at the snap whatever
/// his receiver did, so against Cover 2 the squat corner left the glance or
/// the slant in front of him, crossed the field and made the first hit on
/// two handoffs in three, half a yard behind the line.
fn rpo_corners(sim: &mut Sim, qb: usize, off_n: usize, mesh_t: f64) {
    let held = mesh_t + MESH_HOLD * mesh_sell(sim, qb);
    for d in off_n..sim.agents.len() {
        let a = &sim.agents[d];
        if a.label != "CB" || !matches!(a.job, Job::Zone { .. }) {
            continue;
        }
        let over = (0..off_n)
            .filter(|&r| sim.agents[r].label == "WR")
            .min_by(|&r, &q| (sim.agents[r].pos.y - a.pos.y).abs().same_cmp(&(sim.agents[q].pos.y - a.pos.y).abs()));
        if over.is_some_and(|r| matches!(sim.agents[r].job, Job::Route { .. })) {
            sim.agents[d].read_at = sim.agents[d].read_at.max(held);
        }
    }
}

/// The RPO read at the mesh: the man in conflict fits the run, the
/// quarterback pulls it and throws behind him; he stays, he hands off.
/// Nobody there, he throws. A sharp quarterback reads it right more often.
/// The man who stayed and the corners still on their receivers know it is a
/// pass the moment it is pulled.
fn rpo_pull(sim: &mut Sim, qb: usize) -> bool {
    let pull = match sim.rpo_key {
        None => true,
        Some(_) => {
            let iq = 0.6 * sim.agents[qb].a(Attr::Decisions) + 0.4 * sim.agents[qb].a(Attr::PlayRecognition);
            sim.rng.chance(clamp(0.6 + 0.0045 * iq, 0.6, 0.97)) == sim.rpo_fit
        }
    };
    if pull {
        for d in 0..sim.agents.len() {
            if Some(d) == sim.rpo_key || sim.agents[d].label == "CB" {
                sim.agents[d].read_at = sim.agents[d].read_at.min(sim.t);
            }
        }
    }
    pull
}

/// How often the typical man in conflict fits the run on an RPO, and how
/// long before the mesh he has committed to it when he does (proposed, not
/// confirmed). Real NFL quarterbacks throw 32% of their RPOs (FTN,
/// `data/real-world/rpo.json`).
const RPO_FIT: f64 = 0.3;
const RPO_COMMIT: f64 = 0.35;

/// The option pitch (topic 1): the quarterback pitches when the man on the
/// edge takes him, keeps when that man widens to the pitch. Some(true)
/// pitches, Some(false) keeps for good (he is through the line or has
/// committed), None reads on. An order (lane OP3) takes the read's place:
/// he pitches as soon as his man is outside and behind him, or keeps it
/// where he would have read it.
fn option_pitch(sim: &mut Sim, s: &Snap, qb: usize, pm: usize, off_n: usize) -> Option<bool> {
    use super::option::{Duty, Order, PITCH_WIDE, note};
    let (dir, order) = (s.call.dir, s.call.ordered());
    let q = sim.agents[qb].pos;
    if q.x > sim.los + 1.0 {
        note(sim, s, false, Order::Keep, None);
        return Some(false);
    }
    let p = sim.agents[pm].pos;
    // The same pick as `min_by` on the distance (`Nearest`), which keeps his
    // distance, `k.dist(q)` bit for bit (world speed lane).
    let mut near = Nearest::default();
    for d in off_n..sim.agents.len() {
        let a = &sim.agents[d];
        if a.engaged.is_none() && a.up(sim.t) && (a.pos.y - q.y) * dir > -1.0 && a.pos.x > q.x - 1.0 {
            near.offer(d, a.pos.dist_sq(q));
        }
    }
    let there = q.x - p.x > -0.2 && (p.y - q.y) * dir > PITCH_WIDE && sim.agents[pm].up(sim.t);
    let told = order == Some(Order::Pitch) && there;
    let near = near.best();
    if !told && near.is_none_or(|n| n.1 > 3.2) {
        return None;
    }
    let takes_qb = near.is_none_or(|(key, kq)| kq < sim.agents[key].pos.dist(p));
    let pitch = match order {
        Some(o) => o == Order::Pitch,
        None => {
            let iq = 0.6 * sim.agents[qb].a(Attr::Decisions) + 0.4 * sim.agents[qb].a(Attr::PlayRecognition);
            let right = sim.rng.chance(clamp(0.6 + 0.004 * iq, 0.6, 0.96));
            if right { takes_qb } else { !takes_qb }
        }
    };
    let took = if takes_qb { Duty::Keeper } else { Duty::Pitch };
    let man = near.map(|(k, _)| (k, took, pitch == takes_qb));
    note(sim, s, false, if pitch { Order::Pitch } else { Order::Keep }, man);
    Some(pitch)
}

// ------------------------------------------------------------- quarterback

/// The quarterback: drop, read the progression, feel pressure, then throw,
/// scramble, throw it away or hold it (topics 1 and 2). Returns the throw.
/// The window (yards) a quarterback wants on a read before he lets it go.
/// It was 1.6: quarterbacks passed up open men, ran out of reads and threw
/// 29% of NFL targets to the flat (real 9%). At 0.3 the flat is 18%, the
/// rest is the play library's (proposed, not confirmed).
///
/// 0.25 since 2026-12-27, 0.3 before (the free receivers lane): his targets had
/// 3.6 yards of room when the ball left, real ones 2.8, and with zone men on
/// the receivers he waited for more than he gets.
///
/// 0.6 since the completions lane, 2026-12-29: every window reads wider with the ball there
/// sooner (`ball_flight`).
const READ_NEED: f64 = 0.6;
/// The same on his reads in order while he has time (the rush's timing
/// lane, 2026-12-29; proposed, not confirmed): with a second more before
/// the rush is there he waits for a better one. `READ_NEED` stays what he
/// takes with the rush on him.
const READ_NEED_SET: f64 = 1.0;
/// His time on each read, times the typical man's own 0.3 to 0.95 s, and
/// his clock, seconds, before he takes the checkdown or gets rid of it
/// (the rush's timing lane; proposed, not confirmed). They were 1.0 and
/// 3.6, sized while the rush was on him by 2.4 s: 1 NFL dropback in 33 was
/// still going at 4 seconds, real 1 in 9 (player tracking 2022).
const READ_TIME: f64 = 1.2;
const CLOCK: f64 = 5.2;
/// He hurries once a free man is this many seconds from him (his level's
/// typical starter by Composure, `wait`). It was 0.85, when a rusher closed
/// at a sprint.
const HURRY_AT: f64 = 0.3;
/// A man this near him, yards, keeps him from starting a throw: a free
/// rusher, one on his block, and either once he is out of the pocket. Real
/// NFL passers get the ball away on 30% of dropbacks once a free man is
/// within a yard and a half; here it was 67% (the rush's timing lane;
/// proposed, not confirmed).
const CROWD: (f64, f64, f64) = (1.9, 1.4, 1.2);
/// The throwaway's odds in the pocket and out of it, times the size by his
/// Decision Making (the rush's timing lane; proposed, not confirmed): real
/// passers throw it away 0.55 times a team game from the pocket and 0.83
/// outside it (FTN 2022-24).
const AWAY_TRY: (f64, f64) = (0.2, 0.6);
/// How much likelier than before he takes the open lane and runs, now that
/// the rush leaves him the time to see it (proposed, not confirmed; NFL
/// scrambles 1.8 a team game, real 1.84).
const RUN_CHANCE: f64 = 2.4;

/// A passing down (realism audit item 11, lane D3): how sure a defense is
/// of a pass from the down, distance, score and clock, read as the level's
/// real pass rate there, nothing below `PASS_DOWN_FROM` and all of it from
/// `PASS_DOWN_FULL`, each for the NFL and below it. Real NFL offenses drop
/// back 46% of the time on first and 10, 64% on second and 10, 71% on third
/// and 2-3, 93% on third and 4-6 and 97% on third and 7-10 (neutral score
/// and clock). High school's table counts a scramble as a run
/// (`tables::Book`), so its marks sit lower. Proposed, not confirmed.
const PASS_DOWN_FROM: [f64; 2] = [0.80, 0.75];
const PASS_DOWN_FULL: [f64; 2] = [0.925, 0.88];

pub fn passing_down(pass_rate: f64, book: Book) -> f64 {
    let k = usize::from(book == Book::School);
    clamp((pass_rate - PASS_DOWN_FROM[k]) / (PASS_DOWN_FULL[k] - PASS_DOWN_FROM[k]), 0.0, 1.0)
}

/// How sure the men behind the front are of a pass before the snap, from
/// the same real pass rate: nothing at `SURE_FROM` (first and ten is 45%),
/// all of it at `SURE_FULL` (third and 7 to 10: 89% in college, 97% in the
/// NFL). A linebacker or safety plays the pass first by it. A run finds him
/// up to `SURE_READ.0` seconds later and a pass `SURE_READ.1` sooner, and
/// until he has read the play a linebacker drops up to `SURE_DROP.0` yards
/// at up to `SURE_DROP.1` of his top speed more than a read step's half
/// (`defend`). He used to stand at his own depth and read the run first on
/// every down, while the rush in front of him already played the pass
/// (`passing_down`), so a run on third and long gained less than on first
/// and ten. Real FBS backs gain more, the same teams compared (90,000 runs,
/// 2022-25): 0.4 yards on third and 4-6, 0.8 on third and 7-8, 2.0 on third
/// and 9-10, NFL backs 1.7 on third and 15 (`run_on_passing_downs.json`).
/// With these the FBS test league's gain 0.3, 0.4 and 1.3 more (proposed,
/// not confirmed).
const SURE_FROM: f64 = 0.6;
const SURE_FULL: f64 = 0.9;
const SURE_READ: (f64, f64) = (0.5, 0.15);
const SURE_DROP: (f64, f64) = (8.0, 0.3);

pub fn pass_sure(pass_rate: f64) -> f64 {
    clamp((pass_rate - SURE_FROM) / (SURE_FULL - SURE_FROM), 0.0, 1.0)
}

/// The sticks on third and fourth down (lane D3): a catch short of the line
/// to gain gives the ball up unless he runs for it, so in his progression
/// the passer wants `STICKS_WAIT` more of a man whose catch would come
/// `STICKS_SPAN` yards or more short of it (less, nearer), and waits on
/// the routes that reach it. Late, out of his reads or under the gun he
/// takes any man open, as before. Real third-down straight dropbacks are
/// thrown 0.3 s later than early downs' (2.88 s against 2.57; nflverse
/// 2023-25, Next Gen Stats), later the longer the distance (2.62 s at 1-3,
/// 3.08 at 10 or more), and 44%, 68% and 79% of throws on third and 7 or
/// more, 4-6 and 1-3 reach the sticks in the air. Proposed, not confirmed.
const STICKS_WAIT: f64 = 2.5;
const STICKS_SPAN: f64 = 3.0;
/// Seconds past his clock he gives the routes past the sticks before he
/// checks down short of them on third and fourth down (lane D3): FTN
/// charts 9.6% and 13.3% of third-and-4-to-10 throws as checkdowns against
/// 19.7% on first down. Proposed, not confirmed.
const STICKS_CLOCK: f64 = 0.4;

fn sticks_need(s: &Snap, depth: f64) -> f64 {
    if s.down < 3 {
        return 0.0;
    }
    STICKS_WAIT * clamp((s.togo - depth) / STICKS_SPAN, 0.0, 1.0)
}

/// When the quarterback starts reading, from the top of his drop: after the
/// hitch step, a tenth of a second on (it was a quarter second before the
/// top, and real time to throw ran 0.35 s longer than the engine's, with
/// sacks a third short; proposed, not confirmed).
const READ_START: f64 = 0.1;

/// The checkdown in rhythm (the checkdown lane, 2026-12-10; `quarterback`):
/// the read (counted from 0) from which the outlet underneath is part of
/// every picture, so from his second look on; how far past the line a man
/// can be and still be the checkdown (the clock's checkdown always took a
/// man within 7 yards); and how much more room a full gunslinger wants of
/// it, and a full checkdown man less (`Tend::Gunslinger`). Sized on FTN's
/// charting 2022-24 (`data/real-world/checkdowns.json`; the NFL test
/// league, 2,000 games on seed 3): from the first look on he checked down
/// on 32.0% of his throws at 2.38 s, from the second 13.6% at 2.80 s, from
/// the third 6.9% at 3.18 s (real 17.2% at 2.89 s; 4.7% at 3.36 s on the
/// clock alone). Proposed, not confirmed.
const CK_FROM: usize = 1;
const CK_REACH: f64 = 7.0;
const CK_SLING: f64 = 1.0;

/// The second man on a receiver (`Tactics::bracket`, lane D06). In man the
/// deep man goes `DOUBLE_OVER` of the way across to his break, `OVER_BREAK`
/// yards past it, never under `OVER_LEAST` deep, and still reads the passer;
/// in zone the man underneath leans up to `DOUBLE_ZONE` of the way to where
/// his route breaks. A second man used to take nothing away: he ran with him
/// as a second man defender, saw no ball come, and a doubled receiver kept
/// his share of the throws and what they were worth. Real NFL man coverage
/// with help over the top (2-man against Cover 1): the top man's share of
/// the throws 24.7% against 26.8%, 0.10 less a throw, 3.8 picks of
/// 100 against 2.2; on 2,176 games with one on the star on half the snaps 22.5%
/// against 24.5%, 0.12 less, 3.6 against 2.3. Proposed, not confirmed.
const DOUBLE_OVER: f64 = 0.5;
const OVER_BREAK: f64 = 8.0;
const OVER_LEAST: f64 = 10.0;
const DOUBLE_ZONE: f64 = 0.8;

/// The end line takes the deep ball away (engine gaps lane EG6, item 8): a
/// man defender keeps his cushion and stays over the top of his man for the
/// deep ball, but with the end line close behind the receiver there is little
/// deep ball left. From `END_LINE_ROOM` yards between the receiver and the end
/// line in, he gives up the cushion and plays from underneath and inside and
/// sits on the break, and at the end line itself he has no cushion, plays
/// `END_LINE_UNDER` yards underneath, with his inside shade `END_LINE_INSIDE`
/// times larger again and his read of the break `END_LINE_SIT` seconds
/// sooner. Real NFL man coverage (nflverse participation data 2023-25, no
/// throwaways) is completed 54.0% of the time inside the 10, 60.2% from 11 to 20 and 61.9% outside
/// the 20; on main it was 67.1%, 69.9% and 70.8%. Proposed, not confirmed.
/// The sit was 0.4 and man coverage's alone: once receivers run their routes to
/// the goal line, the defense knows where they break (the red zone throws
/// lane, 2026-12-31).
const END_LINE_ROOM: f64 = 20.0;
const END_LINE_UNDER: f64 = 1.5;
const END_LINE_INSIDE: f64 = 2.0;
const END_LINE_SIT: f64 = 0.6;

/// A throw to a covered man (end zone throws lane, 2026-12-28): the passer has
/// to put it where only his man gets it, a smaller spot than an open man's
/// chest, so his miss grows by `TIGHT_MISS` with a defender `TIGHT_FULL` yards
/// from the receiver as he throws, and not at all from `TIGHT_FROM`. The spot
/// is as small at any range, so past `TIGHT_FLIGHT` yards of flight it adds no
/// more yards than there: a long throw misses by more anyway. An accurate
/// passer misses less there as anywhere. It read nothing of the coverage: a
/// short ball came down two and a quarter yards or more from the receiver 8 to 10% of the
/// time whoever was on him, real ones 32% with a man within 0.75 yards, 23% to
/// 1.5, 21% to 2.5 and 14 to 16% beyond, while its long ones already missed
/// nearly as real ones do, 47% against 57% with a man within 0.75 yards (NFL
/// tracking 2022, `data/real-world/end_zone.json`). Proposed, not confirmed.
/// 1.1 until the completions lane, 2026-12-29, when `AIM_BASE` came down with the flight.
const TIGHT_MISS: f64 = 0.8;
const TIGHT_FLIGHT: f64 = 15.0;
const TIGHT_FROM: f64 = 3.0;
const TIGHT_FULL: f64 = 0.75;

/// A ball off target to a covered man and to an open one (end zone throws
/// lane, 2026-12-29). With nobody near, a receiver turns, slows and gathers it,
/// so he reaches `LUNGE_FREE` farther a yard of room and loses only
/// `STRETCH_FREE` of the catch at full stretch. With a man on him he has to go
/// through him for it, and it costs `STRETCH_COVERED`. Real throws two to three
/// yards off are caught 75% of the time with nobody within 2.5 yards and 27%
/// with a man inside 1.5 (NFL tracking 2022, `data/real-world/end_zone.json`);
/// the engine caught 49% and 37%.
/// Proposed, not confirmed.
const LUNGE_FREE: f64 = 0.9;
const STRETCH_FREE: f64 = 0.1;
const STRETCH_COVERED: f64 = 1.0;

/// The end line covers what is behind the deep men (end zone throws lane,
/// 2026-12-28). They lined up three quarters of the way to it and backed up to
/// it: from the 6 to the 10 the deepest stood 5.4 yards into the end zone at the
/// snap and 7.9 at the throw, with nobody behind him and nobody in front of the
/// receivers. Real ones hold the goal line there, 0.6 and 2.6 yards deep
/// (NFL tracking 2022, `data/real-world/end_zone.json`), and a ball over them
/// runs out of room. `DEEP_LINEUP`: how far to the end line a deep man lines up
/// and drops to a landmark at most. `DEEP_ROOF`: the yards off the end line a
/// man gets back to while a lob is in the air, so he needn't stand past it. A
/// man who goes past him there he takes `DEEP_UNDER` yards underneath and
/// `DEEP_CARRY` of the way over to his side. Proposed, not confirmed.
const DEEP_LINEUP: f64 = 0.5;
const DEEP_ROOF: f64 = 7.5;
const DEEP_UNDER: f64 = 1.2;
const DEEP_CARRY: f64 = 0.8;

/// The field behind the defense (the red zone lane, 2026-12-30): how much of
/// his midfield depth a man keeps with this much field left behind him, a share
/// at the goal line and more a yard from it, all of it from about the 22.
/// `STAND_ROOM`: where the deep men and a zone's corners line up and drop to.
/// Real safeties stand 11.6 yards deep at midfield, 10.3 from the 16 to the 20,
/// 9.8, 7.9 and 6.2 in the bands inside it, and zone corners 5.3, 4.9, 4.7, 4.1
/// and 2.6. `FIT_ROOM`: how deep a deep man waits and from where he comes on a
/// run: two and a half seconds after the snap real ones are 5.75 yards deep
/// from the 6 to the 10 and 8.8 from the 16 to the 20, 10.8 at midfield (player
/// tracking of the 2023-25 NFL seasons, `data/real-world/red_zone.json`,
/// `safeties` and `zone_corners`; read the engine's with `safety_check`).
/// Nothing but the end line itself read how little field was left, so from the
/// 11 to the 20 they stood and waited as at midfield, and a run there broke 10
/// yards a third more often than real ones. Proposed, not confirmed.
pub(crate) const STAND_ROOM: (f64, f64) = (0.53, 0.0215);
pub(crate) const FIT_ROOM: (f64, f64) = (0.35, 0.027);

/// A corner this near the line is up on his man and stays there.
const PRESS_DEPTH: f64 = 3.0;

pub(crate) fn room_behind(share: &(f64, f64), los: f64) -> f64 {
    (share.0 + share.1 * (goal() - los)).min(1.0)
}

/// The end zone fade (end zone throws lane, 2026-12-28): it ends `FADE_ROOM`
/// yards short of the end line and `FADE_SIDE` in from the sideline, after a
/// stem of `FADE_STEM` of the way there, for a man split `FADE_SPLIT` yards or
/// more from the middle. Real ones come down 3.7 yards deep in the end zone and
/// 2.1 from the sideline; the engine's ran to the back line, 7.5 deep and 5 from
/// the sideline. Proposed, not confirmed.
const FADE_ROOM: f64 = 5.0;
const FADE_SIDE: f64 = 2.7;
const FADE_STEM: f64 = 0.45;
const FADE_SPLIT: f64 = 12.0;

/// The ball over a man in front (end zone throws lane, 2026-12-28): with a
/// defender between him and his receiver the passer puts it up, `OVER_TOP`
/// inches under the highest the receiver can reach, and misses by
/// `OVER_MISS` inches a yard of the throw's own miss, so some sail over both.
/// FTN's charting calls 49% of real end zone throws catchable and 81% of the
/// rest (NFL 2022-25). A man counts in full (× `OVER_FULL`) from `OVER_FRONT`
/// yards in front and not at all from `OVER_NEAR` yards off the receiver.
/// Proposed, not confirmed.
const OVER_TOP: f64 = 8.0;
const OVER_MISS: f64 = 5.5;
const OVER_FULL: f64 = 1.2;
const OVER_FRONT: f64 = 0.7;
const OVER_NEAR: f64 = 4.5;

/// Tighter windows near the goal (lane EG6, item 8): the yards of window
/// the passer gives up for a catch point in the end zone, and at the goal
/// line for any throw (from nothing at the 20). Real passers throw a
/// contested ball on 22.7% of throws inside the 5, 20.0% from 6 to 10 and
/// 13.4% outside the 20 (FTN charting 2022-25); the engine's, a catch point
/// with under a yard of separation, was 13.5%, 13.1% and 12.1% on main.
///
/// He takes it only once nothing better has come open (the red zone lane,
/// 2026-12-30): none of it until `TRUST_FROM` seconds after the snap, all of it
/// at `TRUST_FULL`. Real passers hold the ball as long there as anywhere, 2.6
/// seconds, and 2.7 to 3.0 for a throw into the end zone (nflverse
/// participation data 2022-25), and are sacked as often; taking the tight
/// window from the first look had the ball out at 2.4 with two thirds of the
/// real sacks. Both trusts 0.8 before. Proposed, not confirmed.
const END_ZONE_TRUST: f64 = 1.2;
const RED_ZONE_TRUST: f64 = 1.2;
const TRUST_FROM: f64 = 2.2;
const TRUST_FULL: f64 = 3.2;

/// The hot read: a free blitzer this early, seconds from the snap, makes
/// the hot man his first read (on play action as much later as the fake
/// takes, `PA_TIME`: the fake's first read came at 2.05 s on a five-step
/// drop, so its hot read never came).
const HOT_BY: f64 = 2.0;
/// The soonest he can throw hot off the snap, seconds: the snap is in his
/// hands and his feet are under him, the time the bubble takes (its set and
/// his first look, `READ_START`).
const HOT_FROM: f64 = 0.85;
/// On a back screen the line lets the rush go, so he knows who is coming: he
/// throws as soon as a free man will be on him within the time his arm needs
/// plus this many seconds, `SCREEN_FEEL` more for every 10 points of Pocket
/// Presence over the typical starter's. He had to be set at the bottom of his
/// drop first, at 2.0 s, and the rush let through arrives at 2.1, so 15% of
/// back screens in a world's FBS games were sacks, twice the rate of every
/// other dropback (the college scoring lane, 2026-12-23; proposed, not
/// confirmed).
const SCREEN_LEAD: f64 = 0.1;
const SCREEN_FEEL: f64 = 0.06;

// Minor bugs batch 9 (the A/B tests, 2026-11-07; sizes proposed, not
// confirmed, each fitted so `ab_check` lands in the real band or spread).
// Each new read is taken about the level's typical player at the position
// (`synthetic::typical`), so the levels' averages stay where they were and
// only how much players differ within a level changes.

/// Route running against man coverage: the man defender's reaction lag, a
/// second a rating point of each man's distance from his position's typical
/// man (minor bug 283; it was 0.0065 on the raw gap, and Route Running
/// moved separation 0.02 of real starters' spread).
const MAN_LAG_RR: f64 = 0.02;

/// Route running through the break: the speed a sharp cut keeps, a rating
/// point about his level's typical route runner (minor bug 283).
const BREAK_RR: f64 = 0.004;

/// A fast quarterback holds the ball (minor bug 276): his clock gains this
/// a 10 Speed points over his level's typical passer (61 in the NFL, about
/// a 4.84 forty). Real fast quarterbacks extend plays and take more sacks;
/// the engine's took fewer. (He also let a free man come closer, 0.07 s a
/// 10 points, which bought only sacks: value model gaps, 2026-12-08.)
const LEGS_HOLD: f64 = 0.2;

/// The share of that extra time his choice to run waits too (minor bug
/// 276). All of it and a fast man's scrambles came late and lost their
/// extra yards (real fast scramblers gain more a run); none of it and his
/// scrambles rose 1.8 times as fast as real fast passers' and his sacks
/// fell to 0.4 times real's slope. At half, scrambles, yards a scramble
/// and sacks all landed in the real bands (`ab_check qb_speed`) while a
/// fast passer also waited longer for a free man; without that wait
/// (2026-12-08) yards a scramble are in the band, his scrambles rise at
/// half real's slope and his sacks at a tenth (`GAPS.md`; proposed, not
/// confirmed).
const LEGS_RUN: f64 = 0.5;

/// Decisions: the room a careful passer wants before he throws, a rating
/// point about his level's typical passer (minor bug 283; it was 0.008 from
/// 60, and Decisions moved picks 0.06 of real starters' spread). The level's
/// typical passer keeps the old room.
const DECISIONS_CAUTION: f64 = 0.02;

// Minor bug 283, the rest (2026-11-08; every size proposed, not confirmed,
// fitted with `ab_check` at the NFL, +15 against -15, so each rating moves
// its own stat by 0.1 to 1.0 of real starters' spread, and with
// `match_check` so the levels' totals hold). Each new slope sits about his
// level's typical starter (`synthetic::typical_starter`): starters rate
// above the dressed average, and a slope about the dressed man lifted or
// sank every starting lineup (picks ran 2.6% against 2.3%).

/// Decisions: the room he wants before he lets it go, less a rating point
/// for a better decider about his level's typical starter (the typical
/// starter keeps `DECISIONS_CAUTION`'s room). He sees the window as it is,
/// so he can trust a tight one; a poor decider sees more room than there
/// is and wants what he would want from a true read. At +0.02 a point
/// (more room for the better man) better decisions cut picks but threw
/// shorter and held the ball into sacks: EPA a dropback fell 0.008 at +15
/// against -15, and sacks rose.
const DECISIONS_TRUST: f64 = 0.06;

/// The share of Decisions in his read of the field (the noise on each
/// window, what he misses in his lane, where he puts the ball near a
/// defender); Play Recognition is the rest. It was half each: choosing the
/// throw is what Decisions rates.
const READ_DECIDE: f64 = 0.7;

/// Picking up the blitz: seconds sooner he sees the free man coming and
/// gets rid of it, a 10 points of Football IQ (and `BLITZ_ID_LOOK` of it
/// Play Recognition) about his level's typical starter. Football IQ moved
/// sacks 0.01 of real starters' spread; now 0.2.
const BLITZ_ID: f64 = 0.1;
const BLITZ_ID_LOOK: f64 = 0.4;

/// Giving up on a covered checkdown: log-odds a 10 points of Decisions and
/// of Football IQ about his level's typical starter.
const GIVE_UP_DECIDE: f64 = 0.3;
const GIVE_UP_IQ: f64 = 0.25;

/// Throwing it away once nothing is there, a point of Decisions on the
/// passer's scale about his level's typical starter (0.003 from 0 before).
const THROW_AWAY_DECIDE: f64 = 0.004;

/// Seeing the sack coming (the throwaway lane, 2026-12-20; proposed, not
/// confirmed): he gets rid of a dead play once the first man who can bring
/// him down (a free rusher he sees or feels, or one through his block) will
/// be on him within `AWAY_SEE` seconds, as he reads it (`read_time`). A man
/// still on his block can drag him down once he is this far through it
/// (`sack_check`'s `through`). It read a rusher 2.2 yards off, and a free
/// man closing at full speed stops the flick from about 4 yards
/// (`flicked`), so in 94% of the sacks on a pressured pocket on the NFL
/// test league he never had a moment to throw it away.
/// The same moment for every passer (the Pocket Presence lane, 2026-12-30):
/// it came 0.2 s sooner a 10 points of Pocket Presence, so a passer who felt
/// the rush gave up on plays he still had time for (thrown away on 8% of
/// dropbacks 15 points over the typical starter, 1% under him; 0.35 then).
const AWAY_SEE: f64 = 0.45;
const THROUGH_W: f64 = 0.45;

/// Intentional grounding (EG5): the share of throwaways inside the pocket a
/// typical starter gets nowhere near a receiver, 2% fewer a point of sense
/// above him (proposed, not confirmed: with the crew's eye it flags 9.5% of
/// throwaways from the pocket, FTN charting 2022-24 against nflverse's
/// grounding calls, 0.080 a team game in all).
const GROUND_POCKET: f64 = 0.105;
/// How far a flick with a rusher on him carries outside the pocket, yards
/// at a typical arm, a tenth of a yard more a point of Arm Strength
/// (proposed, not confirmed: 35% of real grounding calls come from outside
/// the pocket, a ball that never reached the line, 3.4% of the throwaways
/// from there).
const FLICK_CARRY: f64 = 29.0;
/// The share of illegal throwaways the crew flags, times its pass judgment.
const GROUND_SEEN: f64 = 0.9;

/// Debug counts of linemen past the limit at a throw past the line (read
/// by `match_check` with `AFM_GAPS`): by his job (a run block, a pass
/// block on a man, one looking for work, on a block begun past the limit,
/// an escort, anything else), then on dropbacks: all, the passer within
/// 2.5 yards of the line, a throw after 3.5 s, in the scramble drill.
/// The crew flags this share of the linemen plainly past the limit at a
/// pass thrown past the line, and a man reads plainly past it a full
/// `IDF_CLEAR` yards beyond it, the share rising from nothing at the
/// limit (EG5, minor bug 406; proposed, not confirmed).
const IDF_SEEN: f64 = 0.6;
const IDF_CLEAR: f64 = 1.0;
/// An RPO's linemen stop this far inside the limit, give or take their
/// feel for it (the spread of the stop, a snap), and a point of Football IQ
/// over the level's typical starter keeps a man this much farther back
/// (EG5; proposed, not confirmed).
const RPO_MARGIN: f64 = 0.3;
const RPO_FEEL: f64 = 0.3;
const RPO_IQ: f64 = 0.015;
/// A pass blocker sets no farther forward than this behind the line (the
/// center's stance), and lets the rusher come to him (EG5).
const PASS_SET: f64 = 0.4;

/// Debug counts of linemen past the limit at a pass thrown past the line
/// (read by `match_check` with `AFM_GAPS`): the man farthest past by his
/// job (0 run block, 1 pass block on a man, 2 looking for work, 3 on a
/// block begun past it, 4 escort, 5 other); on dropbacks (6), with the
/// passer within 2.5 yards of the line (7), after 3.5 s (8) or in the
/// scramble drill (9); his block on a dropback (10 pass, 11 run-style, 12
/// finished, 13 as a helper, 14 none) and on an RPO (15 a block, 16 none);
/// over a yard past it (17 RPO, 18 dropback); every lineman past it on a
/// block begun inside it (19); pass blocks driving their man back (20); a
/// dropback pass block begun past it (21 within a yard, 22 farther; 23 on a
/// man not rushing, 24 begun under 0.3 s before the throw, 25 on a man off
/// the line, 26 the lineman 3+ yards past the line, 27 the passer near it).
pub static INELIGIBLE: [std::sync::atomic::AtomicU64; 32] = [const { std::sync::atomic::AtomicU64::new(0) }; 32];

fn ineligible_count(k: usize) {
    INELIGIBLE[k].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Debug counts of throwaways (read by `match_check` with `AFM_GAPS`): in
/// the pocket, outside it, outside with a rusher on him (a flick), a flick
/// short of the line, flicks thrown over 20, 25, 30 and 35 yards, inside
/// the pocket nowhere near a receiver, and grounding flagged.
pub static AWAY: [std::sync::atomic::AtomicU64; 10] = [const { std::sync::atomic::AtomicU64::new(0) }; 10];

fn away_count(k: usize) {
    AWAY[k].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// A misread, in tens of points of his field read under his level's typical
/// starter's: a defender reading his eyes jumps the throw this many seconds
/// sooner than he allows for, and a man sitting in his lane takes this many
/// yards more of the window than he sees. A better reader sees both as they
/// are (`READ_SHARP`), except the man underneath reading his eyes.
const MISREAD_EYES: f64 = 0.3;
const MISREAD_LANE: f64 = 1.0;

/// A better reader than his level's typical starter (scheme-fit item 5) sees
/// each defender watching him break on the ball as he really will
/// (`ball_break`), all of it at `READ_SHARP` points of field read above the
/// typical starter, and each lane as it is. He used to see every window tighter
/// than it was, the misread turned around: on main b4c6206 Decisions +15 cut
/// picks 0.04 to 0.26 points of throws by throwing 0.20 to 0.35 yards shorter,
/// held the ball and scored no more (-0.33 to +0.29 a game). Now he keeps his
/// depth, takes 0.20 to 0.54 points of dropbacks fewer sacks and scores 0.35 a
/// game more on average (`fit_check`, the audit's seeds). The one man he still
/// gives that respect is a defender underneath reading his eyes, between him
/// and the spot within `LURK_NEAR` yards of the throw's line: the man who picks
/// it (proposed, not confirmed).
const READ_SHARP: f64 = 10.0;
const LURK_NEAR: f64 = 5.0;

/// Ball placement near a defender: yards farther from him, a 10 points of
/// field read about his level's typical starter, fading out when the
/// nearest defender is `PLACE_NEAR` yards from the spot.
const PLACE_READ: f64 = 1.0;
const PLACE_NEAR: f64 = 4.0;

/// Accuracy within a level: the log of the miss a rating point about his
/// level's typical starter, by depth, sized against real starters' spread
/// by depth (nflverse 2023-24, passer seasons: completion under 10 air
/// yards p5 68.7% to p95 77.8%, 10-19 45.5% to 65.0%, 20+ 26.9% to 49.3%;
/// the part that isn't sampling luck about 1.4, 3.7 and 4.3 points). Short
/// Accuracy moved completion 0.05 of real starters' spread; now 0.3.
const AIM_SHORT: f64 = 0.02;
/// The miss's base scale (1.3 before). A steeper slope spreads passers
/// wider, and a wider miss costs more catches than a tighter one gains: on
/// synthetic rosters NFL completion fell from 65.6% to 64.3% and FBS from
/// 60.4% to 59.2%. At 1.25 every level is back within half a point of
/// where it was.
///
/// 1.18 since 2026-12-27 (the free receivers lane): throws with real room
/// missed too often (game 72% to 80% caught with 5 yards of it inside 10 air
/// yards, real 83% to 91%, `data/real-world/receivers_free.json`), which the
/// receivers nobody covered had hidden.
///
/// 0.93 since the completions lane, 2026-12-29: with the ball in the air a quarter second less
/// (`ball_flight`) a receiver has less time to get to one off its spot. Balls
/// 2.25 yards or more off him are 28% of throws, real 23.5%.
const AIM_BASE: f64 = 0.93;
/// The yards of flight from which a throw carries the whole of the miss
/// every throw has, however short (`aim_sd`). A flip to a back 6 yards away
/// carried it all, so it missed as wide as a 7-yard throw at a receiver
/// (the college scoring lane, 2026-12-23; proposed, not confirmed).
const AIM_FLIP: f64 = 18.0;
const AIM_MEDIUM: f64 = 0.025;
const AIM_DEEP: f64 = 0.014;

/// Where a ball starts to need air under it, yards downfield of the passer,
/// how much more its miss along the line grows a yard past it, and how fast
/// that eases (`deep_judge`; the throw's miss lane, 2026-12-08, proposed,
/// not confirmed).
const DEEP_FROM: f64 = 20.0;
const DEEP_JUDGE: f64 = 0.35;
const DEEP_EASE: f64 = 0.2;
/// How much more a long ball misses along its line for the air under it, for
/// the league's typical starting passer (`throw`). It was 0.25 while every
/// defender ran to a ball's exact spot (`JUDGE`), which hid how few NFL balls
/// 20 to 29 yards out fell with nobody's hand on them (28%, real 37%,
/// `data/real-world/catch_point.json`; the catch point lane, 2026-12-25;
/// proposed, not confirmed).
const AIR_MISS: f64 = 0.55;

/// Where a ball comes down is a read (the catch point lane, 2026-12-25). A
/// defender judges it as it leaves the passer's hand, `JUDGE` yards of spread
/// off a yard of its flight along its line and `JUDGE_ACROSS` of that to the
/// side, 2.5% less a point of Ball Tracking over his league's typical back
/// (`JUDGE_TRACK`). A man on the receiver's hip is led to it, so he misses by
/// `JUDGE_HIP` of that. His read firms up as it comes down: a third of its
/// flight from the end he is off by `(1/3)^JUDGE_EASE` of it (`judged`). Before,
/// everyone within 25 yards ran to the exact spot from the moment he broke, so
/// two defenders met most balls. Proposed, not confirmed.
const JUDGE: f64 = 0.08;
const JUDGE_ACROSS: f64 = 0.4;
const JUDGE_TRACK: f64 = 0.025;
const JUDGE_HIP: f64 = 0.4;
const JUDGE_EASE: f64 = 0.5;

/// Seconds a man standing still loses opening his hips to run for a ball
/// thrown over his head, and the speed toward it, yards a second, from which
/// he loses none (`turn_back`). Linebackers facing the passer broke up twice
/// the real number of balls thrown behind them, as they left for the spot at
/// once. Proposed, not confirmed.
const TURN_BACK: f64 = 0.35;
const TURN_GOING: f64 = 5.0;

/// Man coverage within a level: the man defender's reaction lag, seconds a
/// point of Man Coverage about his level's typical starter at his position.
const MAN_LAG_MC: f64 = 0.03;

/// Zone coverage within a level: how far behind a break he plays, seconds a
/// point of his zone read (0.6 Zone Coverage, 0.4 Play Recognition) about
/// his level's typical starter at his position (0.004 before).
const ZONE_LAG: f64 = 0.012;

/// Coverage skill when the ball is thrown: seconds sooner a better cover
/// man breaks on it, a 10 points of his job's coverage (Man or Zone) about
/// his league's typical back (`typical_back`).
const BALL_COVER: f64 = 0.15;

/// A man defender with his back turned feels the throw this many seconds
/// before the receiver's hands go up, from his man's eyes and hands. Man
/// coverage was completed 67.5% of the time in the NFL against about 57%
/// real (Cover 0, 1 and 2-man).
const MAN_FEEL: f64 = 0.25;

/// A man defender within this many yards of his receiver as they run down
/// the field is in phase: he can turn his head without losing him, as
/// corners are coached to (out of phase he plays the hands). He looks back
/// when the receiver does and finds the ball as any man who breaks on it
/// (`FIND_BALL`), so on a long ball he plays it, and on a short one or late
/// he plays the hands as before. With his back turned to the end, a corner on
/// the hip broke up 15% of the deep balls against Cover 1 (real 21%) and
/// 45% were caught (real 33%, `data/real-world/go_balls.json`). Proposed, not
/// confirmed.
const HIP: f64 = 1.5;

/// One on one downfield the passer gives his man a chance: yards less room
/// he asks for past 12 yards when the man who has him sets the window, none
/// of it with that man over the top watching the ball (`help_over`). Sized
/// with `ONE_ON_ONE` on real throws 20+ yards in the air against Cover 1
/// (14.4%, `data/real-world/shells.json`), and again once receivers ran at real
/// speed and got there later (0.8 before). Proposed, not confirmed.
const MAN_CHANCE: f64 = 1.2;

/// A breakup, a point of his job's coverage about his league's typical back
/// (`typical_back`; 0.004 from 60 before).
const BREAKUP_COVER: f64 = 0.012;

/// Who gets a hand on a thrown ball and who holds it (the catch point lane,
/// 2026-12-25). Two questions, in that order, on every ball: does he touch it
/// (`BACK_HANDS`, `TOUCH`, `LANE_TOUCH`, `HAND_IN`), and does he hold what he
/// touches (`holds`) or knock it down. Before, a pick was a roll of its own by
/// how close he came, ahead of the breakup's, and his hands were a tenth of
/// it, so good and bad hands picked off nearly as many. Sized on NFL throws
/// 2022-25 (`data/real-world/catch_point.json`): 2.3% are picked, 10.7% broken
/// up and 68.1% caught, and defenders hold 18% of the balls they touch.
/// Proposed, not confirmed.
///
/// The typical back's hands on a ball he can reach (`breakup_hands`), and how
/// often a man at the ball touches one on target, × his hands, his closeness,
/// his timing (`timed`) and the receiver's own skill on it.
/// `TOUCH` was 2.4 until defenders stood where real ones do (the free
/// receivers lane, 2026-12-27): with a man near every throw it broke up 13% of
/// the NFL's; 12.2% now. 2.1 until a man's side of the receiver counted
/// (`side_of`) and a throw to a covered man missed more (`TIGHT_MISS`; the end
/// zone throws lane, 2026-12-28): a covered man's incompletions were nearly all
/// breakups, 13% of throws in the field against a real 9%, where real ones are
/// mostly balls that land where nobody gets them. 0.9 until the completions lane, 2026-12-29: a
/// quarter second less of flight leaves half as many men at the ball, and the
/// ones there break up a real share: a man within 0.75 yards 31% of throws
/// (real 38%), to 1.5 yards 21% (19%).
const BACK_HANDS: f64 = 0.58;
const TOUCH: f64 = 1.6;
/// How much more of them he touches with the receiver off him: nobody keeps
/// him from the ball.
const TOUCH_ALONE: f64 = 1.9;
/// What the man in the window takes off a catch on target by getting a hand
/// in, at the receiver's body and with no fight from him.
/// Real receivers hold 32% of throws with a man within 0.75 yards and 43% with
/// one to 1.5 (`data/real-world/ball_flight.json`); at 0.32 they held 60% and
/// 51% here, which hid that twice as many throws had a man that near
/// (`ball_flight`; the completions lane, 2026-12-29). Now 40% and 48%. Proposed, not confirmed.
const HAND_IN: f64 = 0.6;
/// A man's side of the receiver at the catch (`side_of`, `by_ball`; end zone
/// throws lane, 2026-12-28). Real tracking (NFL 2022, `data/real-world/
/// end_zone.json`): with a defender within a yard and a half, throws are caught
/// 27% of the time when he is in front of the receiver, 40% level with him and
/// 53% behind him; the engine read only how near the ball he was, so it caught
/// 54, 54 and 65%. Near the goal line it matters most: the end line keeps
/// defenders in front (64% of them there, 36% in the field), so end zone throws
/// from the 6 to the 20 were caught 44% of the time (real 36). Proposed, not
/// confirmed.
const IN_FRONT: f64 = 2.4;
const BEHIND: f64 = 0.5;
const BALL_IN: f64 = 0.8;
/// A receiver fights for the ball with a defender within `FIGHT_NEAR` yards of
/// him, and is no part of it past `FIGHT_FAR` (`fought_for`).
const FIGHT_NEAR: f64 = 0.5;
const FIGHT_FAR: f64 = 1.5;
/// Holding a ball he has a hand on, in log odds (`holds`): the typical back
/// with the ball in his eyes for a second and nobody on him holds 62%, more
/// the longer he has seen it (`HOLD_EYES` on the log of the seconds, counted
/// from 0.16 to 2.5), 4% with the receiver fighting him for it
/// (`HOLD_FIGHT`), and a little less at the end of his reach
/// (`HOLD_STRETCH`). Real backs hold 15% (corners) and 30% (safeties) of the
/// balls they touch, and most of that gap is who has the receiver on him.
/// It was 44% until the completions lane, 2026-12-29: he sees the ball a quarter second less.
const HOLD: f64 = 0.5;
const HOLD_EYES: f64 = 1.46;
const HOLD_FIGHT: f64 = 3.0;
const HOLD_STRETCH: f64 = 0.3;
/// His hands: log odds a point of Catching over his league's typical back.
/// Real men differ over careers by 0.32 (corners), 0.34 (linebackers) and
/// 0.40 (safeties) in the log odds of holding what they touch, with the luck
/// taken out (2010-25, `held_by_man` in `catch_point.json`), and the NFL's
/// starting backs' Catching spreads by about 12 points.
const HOLD_HANDS: f64 = 0.025;
/// Seconds with the ball in his eyes to time his hand to it: he touches 1 -
/// e^(-seconds / `SEEN_BY`) of what a man who had it all the way would
/// (`timed`).
const SEEN_BY: f64 = 1.5;

/// A ball in the lane, past a man on its way to someone else (`catch_point`):
/// how often he gets a hand to one that goes by his chest, and how near his
/// body it has to come, yards. It flies as high as its time in the air makes
/// it: out of the passer's hand at `OUT_OF_HAND` inches, on a parabola (`GRAVITY_INCHES`). He has had it in his eyes
/// since he read it, and `LANE_EYES` seconds more, as he was looking for it.
/// Before, a flat ball stayed at his hands all the way, so linebackers broke
/// up balls going over their heads. Proposed, not confirmed.
const LANE_TOUCH: f64 = 0.6;
const LANE_REACH: f64 = 1.1;
const LANE_EYES: f64 = 0.2;
const OUT_OF_HAND: f64 = 80.0;
const GRAVITY_INCHES: f64 = 386.0;

/// The defender's last steps onto the catch point when he has time to
/// spare: the ease `Sim::go_to` uses for a spot, a share of the gap a
/// second, under his drive to get there with the ball (`defend`; the
/// receiver separation lane).
const BREAK_EASE: f64 = 2.2;
/// How fast a man who breaks on a thrown ball from somewhere else gets, a
/// share of his top speed: he turns out of his drop and looks for the ball on
/// the way. The nearest defender does 5.5 yards a second as a short ball
/// arrives and 6.0 on one 10 to 19 yards downfield (NFL tracking); he did 6.3
/// and 7.2 in the game. The man already running with the receiver keeps his
/// pace (`FIELD_PACE`). Proposed, not confirmed.
const BREAK_PACE: f64 = 0.8;
/// Seconds a defender who saw the ball thrown needs, once he breaks on it,
/// to find it over his shoulder as he runs to it (scheme-fit item 15): turn
/// his head and pick up its flight, so on a long ball he plays it as a man
/// facing it does, and on a short one he plays the receiver's hands, or can't
/// play it at all (`catch_point`). Before, only a man facing the passer at the
/// catch played the ball as one who sees it, so a deep defender running to the
/// spot of a long ball seldom did and picked it at 0.45 of the chance. Sized on
/// the league's picks by depth (1.2 until the catch point lane; proposed, not
/// confirmed).
const FIND_BALL: f64 = 1.56;
/// How much longer for a man defender who isn't with his receiver as it is
/// thrown (`on_his_hip`): he has to catch up before he can look back.
const FIND_BEHIND: f64 = 1.15;
/// The same for a deep zone man, who runs with the field and the ball in front
/// of him and only has to turn his head.
const FIND_DEEP: f64 = 0.3;
/// How far round a man still has the ball in view, as the cosine between his
/// chest and the way back to the passer: he faces it, or runs across its way
/// with his head turned to it, up to 110 degrees off (`in_view`).
const IN_VIEW: f64 = -0.35;

/// Yards past his catch reach that a defender with the ball in his eyes can
/// get a hand to it for a breakup (scheme-fit item 17): a fingertip at full
/// stretch reaches further than two hands and a catch. Breakups by the
/// back seven were 4.9 a 100 throws on the NFL test rosters (real 8.2;
/// proposed, not confirmed).
const BREAKUP_REACH: f64 = 0.3;
/// The chance a ball off the receiver's hands pops up to a defender at his
/// side.
const TIP_PICK: f64 = 0.035;

/// Football IQ reads the concept (scheme-fit item 12): seconds ahead along
/// its route that a deep man sees a receiver, a 10 points of Football IQ
/// over his level's typical starter at his position (as far behind, where
/// he was, a 10 points under; at most half a second either way). So a
/// better one passes off a route leaving his area, picks up one coming into
/// it and sits where it will be, and the typical one plays where he did.
/// Proposed, not confirmed.
const CONCEPT_LEAD: f64 = 0.15;

/// Anticipation reads the passer (scheme-fit item 13): seconds sooner than
/// his read of the ball that a deep man watching the passer breaks on the
/// throw, a 10 points of Anticipation over his level's typical starter at
/// his position (later under him). When his lead passes his read of the
/// ball, he breaks on the throwing motion, before the ball is out. The
/// level's typical deep man breaks where he did: the league's picks and
/// completions by depth were near real, and breaking on the motion for
/// every deep man put a tenth more picks on the NFL test rosters (2.67% of
/// targeted throws, real 2.3%) or, with passers who knew it, sent the
/// throws short (0-9 yards 57.7% of them, real 49.7%; 20 and over 8.7%,
/// real 11.4%). Proposed, not confirmed.
const MOTION_ANTIC: f64 = 0.12;

/// Ball Tracking reads the ball (scheme-fit item 14): seconds sooner a
/// defender finds a ball he saw thrown over his shoulder (`FIND_BALL` for
/// his league's typical back), a 10 points of Ball Tracking over that back.
/// Proposed, not confirmed.
const FIND_TRACK: f64 = 0.2;

/// Eye Manipulation (scheme-fit item 4): the look-off of his level's typical
/// starter, half of a full one, so the typical passer and the typical deep
/// man meet in an even duel at every level; a 30 points of Eye
/// Manipulation spans none to a full one, which takes away all of the deep
/// man's lean to his first read, and a better one pulls him harder still.
/// On the old scale (Eye Manipulation less 60 over 30, at most 1) the NFL's
/// typical passer had 0.73 and college and high school passers next to
/// none. Proposed, not confirmed.
const LOOK_OFF_TYPICAL: f64 = 0.5;

/// Yards across the field from his first read that the read his eyes go to
/// on a look-off must be (`decoy`). Proposed, not confirmed.
const LOOK_ACROSS: f64 = 8.0;

/// Who makes the defense's calls: the Mike, unless another linebacker talks
/// better than he does by `WEARS_DOT` points or a safety by twice that, each
/// against the typical man at his own job. The call used to go to whoever of
/// them had the best Communication, a safety on 83% of NFL snaps, so the
/// Mike's own reached nobody (real: the overwhelming majority of the green
/// dots are linebackers', a safety's now and then). `men` is each man's
/// index, his slot and his points of Communication over that typical man.
pub(crate) fn makes_the_call(men: impl Iterator<Item = (usize, DSlot, f64)>) -> Option<usize> {
    men.filter(|&(_, d, _)| d.is_lb() || matches!(d, DSlot::FS | DSlot::SS))
        .map(|(k, d, over)| {
            let edge = match d {
                DSlot::Mike => 2.0 * WEARS_DOT,
                _ if d.is_lb() => WEARS_DOT,
                _ => 0.0,
            };
            (k, over + edge)
        })
        .max_by(|a, b| a.1.same_cmp(&b.1))
        .map(|x| x.0)
}
const WEARS_DOT: f64 = 12.0;

/// The Mike's skills (2026-12-26, all proposed, not confirmed). A linebacker's
/// Football IQ was read only on a bust, and only under 60, and in how well he
/// knows the playbook, so it changed 1% of his snaps.
///
/// `MIND`: how much of what a linebacker or safety reads (run or pass, a fake,
/// his run fit, the runner's way and the angle to him, a route in his zone) is
/// what he knows of the game, his Football IQ, and not what he sees, his Play
/// Recognition; the two together read as the second alone did. In real
/// tracking the ground linebackers make in the first 0.8 seconds of a run
/// spreads 0.09 yards between men; here it was 0.15 on Play Recognition alone.
const MIND: f64 = 0.4;
/// How much more a man makes of what the look and the film tell him to expect
/// (less when it is wrong), a 10 points of Football IQ over the typical man at
/// his job.
const FILM_KNOWS: f64 = 0.6;
/// Seconds sooner an underneath man in zone reads a route's break, a 10
/// points of Football IQ over the typical man at his job (a deep man's is
/// `CONCEPT_LEAD`).
const ROUTE_KNOWS: f64 = 0.2;
/// The call is his word, his Communication, and this share of it what he
/// knows to say, his Football IQ.
const CALL_MIND: f64 = 0.35;
/// What a 10 points better call than the typical Mike's does for the others:
/// fewer busts and misread fits (a share), more made of the film, a route
/// read sooner and the play read sooner (seconds). The corners play what
/// they see.
const CALL_BUST: f64 = 0.3;
const CALL_FIT: f64 = 0.3;
const CALL_FILM: f64 = 0.3;
const CALL_ROUTE: f64 = 0.05;
const CALL_READ: f64 = 0.03;

/// What a linebacker's or safety's football mind adds to what he sees
/// (`Agent::eye`): `MIND` of his Football IQ over his Play Recognition, each
/// read about the typical man's at his job, in rating points (0 for anyone
/// else).
fn mind(sim: &Sim, i: usize) -> f64 {
    if !matches!(sim.agents[i].label, "LB" | "FS" | "SS") {
        return 0.0;
    }
    MIND * 10.0 * (sim.over(i, Attr::FootballIq) - sim.over(i, Attr::PlayRecognition))
}

/// Seconds ahead along his route a deep man reads receiver `r`
/// (`CONCEPT_LEAD`).
fn concept_lead(sim: &Sim, d: usize) -> f64 {
    let ts = super::synthetic::typical_starter(sim.level, sim.player(d).position, Attr::FootballIq);
    clamp(CONCEPT_LEAD * (sim.agents[d].a(Attr::FootballIq) - ts) / 10.0, -0.5, 0.5)
}

/// Where a defender reads receiver `r` on his route, a deep man by his
/// Football IQ (`concept_lead`) and a man defender whose lag is below none
/// (scheme-fit item 18): `lead` seconds ahead along the route's points at
/// his speed now (on past its last point unless it settles), or where he
/// was `-lead` seconds ago.
fn route_read(sim: &Sim, trail: &Trails, r: usize, lead: f64) -> V2 {
    if lead < 0.0 {
        let n = trail.ticks;
        let k = ((-lead / DT).round() as usize).min(n.saturating_sub(1));
        return if n > 0 { trail.at(n - 1 - k, r).0 } else { sim.agents[r].pos };
    }
    route_ahead(sim, r, lead).0
}

/// Where receiver `r`'s route takes him `lead` seconds ahead at his speed
/// now (on past its last point unless it settles), and the way he is going
/// there (none once he has settled).
fn route_ahead(sim: &Sim, r: usize, lead: f64) -> (V2, V2) {
    let a = &sim.agents[r];
    let Job::Route { pts, next, settle, .. } = &a.job else {
        return (a.pos + a.vel.scale(lead), a.vel.norm());
    };
    let mut p = a.pos;
    let mut left = lead * a.vel.len();
    let mut dir = a.vel.norm();
    let mut k = *next;
    while left > 0.0 && k < pts.len() {
        let seg = pts[k] - p;
        let d = seg.len();
        if d > 1e-9 {
            dir = seg.scale(1.0 / d);
        }
        if d >= left {
            p = p + seg.scale(left / d);
            left = 0.0;
            break;
        }
        p = pts[k];
        left -= d;
        k += 1;
    }
    if left > 0.0 {
        if *settle || walled(pts) {
            dir = V2::default();
        } else {
            p = p + dir.scale(left);
        }
    }
    (v2(p.x.min(end_line() - 1.0), clamp(p.y, 1.0, width() - 1.0)), dir)
}

/// A deep man in zone (scheme-fit items 12 and 13 read only for him).
fn deep_zone(a: &Agent) -> bool {
    matches!(a.job, Job::Zone { deep: true, .. })
}

/// Seconds sooner than his read of the ball that a deep man watching the
/// passer breaks on the throw (`MOTION_ANTIC`), and 0 for anyone else.
fn passer_read(sim: &Sim, d: usize) -> f64 {
    if !deep_zone(&sim.agents[d]) {
        return 0.0;
    }
    let ts = super::synthetic::typical_starter(sim.level, sim.player(d).position, Attr::Anticipation);
    MOTION_ANTIC * (sim.agents[d].a(Attr::Anticipation) - ts) / 10.0
}

/// A deep man whose read of the passer beats his read of the ball breaks
/// for where it is going before it is out (scheme-fit item 13): that many
/// seconds before the release the passer is timing (`Pass::commit`), but
/// not before he has seen a tenth of a second of the throwing motion, for
/// the spot the passer leads his man to, when it is in his range (the 25
/// yards a man breaks on a thrown ball from). The spot he broke for, once
/// he has; each deep man breaks so once a snap (`Sim::triggers`), and if
/// the ball then goes elsewhere he is out of place and reads it as it comes
/// (`throw`).
fn motion_break(sim: &mut Sim, i: usize, qb: usize, pass: &Option<Pass>) -> Option<V2> {
    if let Some(&(.., spot)) = sim.triggers.iter().find(|x| x.0 == i) {
        return spot;
    }
    let p = pass.as_ref()?;
    let m = p.motion_at?;
    let (w, at, _) = p.commit?;
    if p.thrown.is_some() {
        return None;
    }
    let early = passer_read(sim, i) - ball_read(sim, i, w);
    if early <= 0.0 || sim.t + 1e-9 < (at - early).max(m + 0.1) || !sim.sees(i, sim.agents[qb].pos) {
        return None;
    }
    let spot = feet_in(window(sim, qb, w).1);
    let spot = (spot.dist(sim.agents[i].pos) < 25.0).then_some(spot);
    sim.triggers.push((i, w, sim.t, spot));
    spot
}

/// Seconds he loses opening his hips to run for a ball thrown to `to` over
/// his head (`TURN_BACK`): all of them with his back square to it, none of
/// them for a step or two, or already running that way.
fn turn_back(sim: &Sim, d: usize, to: V2) -> f64 {
    let a = &sim.agents[d];
    let run = to - a.pos;
    let dir = run.norm();
    let back = clamp(-a.face.dot(dir), 0.0, 1.0);
    let going = clamp(a.vel.dot(dir) / TURN_GOING, 0.0, 1.0);
    let far = clamp((run.len() - 1.0) / 2.0, 0.0, 1.0);
    TURN_BACK * back * (1.0 - going) * far
}

/// How far off, yards of spread along its line, he reads where a ball in the
/// air for `len` yards will come down as it leaves the passer's hand
/// (`JUDGE`).
fn judge_miss(sim: &Sim, d: usize, r: usize, len: f64) -> f64 {
    let over = sim.agents[d].a(Attr::BallTracking) - typical_back(sim, Attr::BallTracking);
    let led = if has_him(sim, d, r) && on_his_hip(sim, d, r) { JUDGE_HIP } else { 1.0 };
    JUDGE * len * (-JUDGE_TRACK * over).same_exp().min(2.5) * led
}

/// Where he thinks a ball thrown to `to` will come down, `t` into the play:
/// his first read of it (`Agent::misjudge`), nearer the truth the longer it
/// has been in the air (`JUDGE_EASE`).
fn judged(sim: &Sim, i: usize, to: V2, arrive: f64, t: f64) -> V2 {
    let Ball::Air { release, .. } = sim.ball else { return to };
    let left = clamp((arrive - t) / (arrive - release).max(DT), 0.0, 1.0);
    to + sim.agents[i].misjudge.scale(left.same_powf(JUDGE_EASE))
}

/// He goes after the ball on his own read of where it comes down
/// (`Notes::tracked`), on plays that keep frames.
fn note_tracked(sim: &mut Sim, i: usize) {
    let id = sim.agents[i].id;
    if sim.record.is_some() && !sim.notes.tracked.contains(&id) {
        sim.notes.tracked.push(id);
    }
}

/// Whether he sees the ball coming without finding it over his shoulder:
/// he faces it, or runs across its way and turns his head to it (`IN_VIEW`).
fn in_view(face: V2, back: V2) -> bool {
    face.dot(back) > IN_VIEW
}

/// Seconds he has had the ball in his eyes as it gets to him, 0 for a man
/// with his back to it who hasn't found it (`FIND_BALL`).
fn eyes_on(sim: &Sim, d: usize, from: V2, release: f64, at: f64) -> f64 {
    let da = &sim.agents[d];
    let lost = if in_view(da.face, (from - da.pos).norm()) {
        0.0
    } else if !da.saw_throw {
        return 0.0;
    } else if deep_zone(da) {
        FIND_DEEP
    } else {
        let behind = matches!(da.job, Job::Man { .. }) && !da.in_phase;
        find_ball(sim, d) + if behind { FIND_BEHIND } else { 0.0 }
    };
    (at - da.ball_react.max(release) - lost).max(0.0)
}

/// How well he times his hand to the ball, 0 to 1, from the seconds he has
/// had it in his eyes (`SEEN_BY`).
fn timed(eyes: f64) -> f64 {
    1.0 - (-eyes.max(0.05) / SEEN_BY).same_exp()
}

/// The chance a defender with a hand on the ball holds it (`HOLD`): his hands
/// about his league's typical back's, how long he has had it in his eyes, how
/// far he reaches for it (0 at his chest, 1 at the end of his reach) and how
/// much the receiver fights him for it (`fought_for`).
fn holds(sim: &Sim, d: usize, eyes: f64, stretch: f64, fight: f64) -> f64 {
    let hands = sim.agents[d].a(Attr::Catching) - typical_back(sim, Attr::Catching);
    let odds = HOLD + HOLD_EYES * eyes.clamp(0.16, 2.5).same_ln() + HOLD_HANDS * hands
        - HOLD_FIGHT * fight
        - HOLD_STRETCH * (stretch - 0.35);
    1.0 / (1.0 + (-odds).same_exp())
}

/// How much the receiver is on him to fight for the ball, 0 to 1.
fn fought_for(sim: &Sim, d: usize, r: usize) -> f64 {
    let gap = sim.agents[d].pos.dist(sim.agents[r].pos);
    clamp((FIGHT_FAR - gap) / (FIGHT_FAR - FIGHT_NEAR), 0.0, 1.0)
}

/// Seconds a defender needs to find a ball he saw thrown over his shoulder
/// (`FIND_BALL`, `FIND_TRACK`).
fn find_ball(sim: &Sim, d: usize) -> f64 {
    let over = sim.agents[d].a(Attr::BallTracking) - typical_back(sim, Attr::BallTracking);
    clamp(FIND_BALL - FIND_TRACK * over / 10.0, 0.4, 2.5)
}

/// The rating of the typical back in the passer's league that everyone in
/// coverage is read about at a thrown ball (`roster_fit::typical_back`).
fn typical_back(sim: &Sim, a: Attr) -> f64 {
    super::roster_fit::typical_back(sim.level, sim.passer_league, a)
}

/// Where the passer's eyes go to look a deep man off (scheme-fit item 4):
/// the read farthest across the field from his first, at least
/// `LOOK_ACROSS` yards from it; None when every read is to one side, and
/// his eyes hold the deep man where he is.
fn decoy(sim: &Sim, p: &Pass) -> Option<V2> {
    let first = sim.agents[*p.reads.first()?].pos.y;
    let mut best: Option<(f64, V2)> = None;
    for &r in p.reads.iter().skip(1) {
        let rp = sim.agents[r].pos;
        let across = (rp.y - first).abs();
        if across >= LOOK_ACROSS && best.is_none_or(|b| across > b.0) {
            best = Some((across, rp));
        }
    }
    best.map(|b| b.1)
}

/// How hard a deep man bites on a look-off (scheme-fit item 4), his side of
/// the duel with the passer's eyes: his read of the passer (Anticipation,
/// half) and of the routes (Play Recognition and Football IQ, a quarter
/// each) about his level's typical starter at his position, from the bite
/// the NFL's typical safety had on the old scale (1 less 0.01 a point of
/// Anticipation over 60). Eyes stuck on the quarterback (individual
/// practice) read his read lower.
fn look_bite(sim: &mut Sim, i: usize) -> f64 {
    let stuck = sim.craft_at(i, crate::craft::Craft::EyesOnQb);
    let pos = sim.player(i).position;
    let read = |f: &dyn Fn(Attr) -> f64| {
        0.5 * f(Attr::Anticipation) + 0.25 * f(Attr::PlayRecognition) + 0.25 * f(Attr::FootballIq)
    };
    let mine = read(&|a| sim.agents[i].a(a));
    let typ = read(&|a| super::synthetic::typical_starter(sim.level, pos, a));
    let b0 = 1.0
        - 0.01 * (super::synthetic::typical_starter(crate::player::Level::NFL, Position::S, Attr::Anticipation) - 60.0);
    clamp(b0 - 0.01 * (mine + stuck - typ), 0.3, 1.5)
}

/// His read of the field (minor bug 283): Decisions and Play Recognition.
fn field_read(qa: &Agent) -> f64 {
    READ_DECIDE * qa.a(Attr::Decisions) + (1.0 - READ_DECIDE) * qa.a(Attr::PlayRecognition)
}

/// The same for the typical starting passer he is read about
/// (`Sim::typical_passer`).
fn typical_field_read(sim: &Sim) -> f64 {
    let ts = |a: Attr| sim.typical_passer(a);
    READ_DECIDE * ts(Attr::Decisions) + (1.0 - READ_DECIDE) * ts(Attr::PlayRecognition)
}

/// Seconds sooner a defender breaks on a throw for his job's coverage (Man
/// or Zone) about his league's typical back (`BALL_COVER`). A man rushing the
/// passer covers nobody: he turns for a ball he sees leave by his read of the
/// play alone, unless he read the screen and peeled off for the back.
fn ball_cover(sim: &Sim, d: usize) -> f64 {
    let a = &sim.agents[d];
    if matches!(a.job, Job::Rush { .. }) && !a.smell {
        return 0.0;
    }
    let which = if matches!(a.job, Job::Man { .. }) { Attr::ManCoverage } else { Attr::ZoneCoverage };
    BALL_COVER * (a.a(which) - typical_back(sim, which)) / 10.0
}

/// How soon a defender who sees a throw to `r` breaks on it, on average, as
/// the throw works it out: 0.16 to 0.26 seconds and 0.004 a point of Play
/// Recognition short of 100, less `ball_cover`, and later when the route
/// turned him (`zone_turn`).
fn ball_read(sim: &Sim, d: usize, r: usize) -> f64 {
    (0.21 + 0.004 * (100.0 - sim.agents[d].a(Attr::PlayRecognition)) - ball_cover(sim, d) + zone_turn(sim, d, r))
        .max(0.05)
}

/// When his level's typical starter at a defender's position breaks on a
/// throw he sees, on average (`ball_read` at the typical man's Play
/// Recognition, his coverage, route and passer reads all typical): what a
/// typical or poorer passer allows each defender in his window (the high
/// school passing depth lane, 2026-12-21). It was 0.3 s at every level,
/// about the NFL's typical defender (0.27 to 0.29 s), so a high school
/// passer saw every defender break as an NFL man would, where his own
/// level's take 0.45 to 0.46 s (FBS 0.35 to 0.37), and saw his windows
/// tighter than they were.
fn typical_break(sim: &Sim, d: usize) -> f64 {
    let ts = super::synthetic::typical_starter(sim.level, sim.player(d).position, Attr::PlayRecognition);
    0.21 + 0.004 * (100.0 - ts)
}

/// When a defender who sees a throw to `r` breaks on it, on average,
/// seconds after the release: his read of the ball (`ball_read`), and a
/// deep man's read of the passer sooner or later (`passer_read`; scheme-fit
/// item 13), before the release when it beats his read of the ball, but
/// not before a tenth of a second of the throwing motion.
fn ball_break(sim: &Sim, qb: usize, d: usize, r: usize) -> f64 {
    (ball_read(sim, d, r) - passer_read(sim, d)).max(0.1 - motion_len(&sim.agents[qb], 0.0))
}

/// The passer's throwing motion, seconds: a clean, compact release is
/// quicker, and a long motion (individual practice, `long` its points) is
/// slower.
fn motion_len(qa: &Agent, long: f64) -> f64 {
    let quick = 0.75 * (qa.a(Attr::QuickRelease) + long) + 0.25 * qa.a(Attr::Footwork);
    clamp(0.34 - 0.00125 * (quick - 60.0), 0.26, 0.42)
}

/// Route running against zone (scheme-fit item 6): leverage and timing. A zone
/// defender within `TURN_NEAR` yards of a receiver on his route was turned by
/// it (his stem, the break and when it came), and a defender who sees the throw
/// to him breaks on it `ZONE_TURN` seconds later a 10 points of the receiver's
/// Route Running and route craft about his level's typical starter at his
/// position (sooner for a poorer route runner). Against zone a route used to
/// read only the room he sits down in and the speed he keeps through the cut:
/// on main b4c6206 Route Running +15 drew 0.7 to 3.6 more targets a 100 routes
/// against zone into tighter windows (his catch rate there -3.7 to -0.2 points,
/// separation -0.14 to +0.07 yards). At 0.1 the slot and the tight end gain
/// 0.06 to 0.27 yards of separation against zone and lose less of their catch
/// rate there, and every receiver's yards a route against zone rise 0.19 to
/// 0.52 (`fit_check`, the audit's seeds; proposed, not confirmed).
const ZONE_TURN: f64 = 0.1;
const TURN_NEAR: f64 = 6.0;

/// Route running against zone before the throw: seconds later a zone
/// defender reads receiver `r`'s route, a point of the receiver's Route
/// Running and route craft about his level's typical starter at his
/// position. The underneath man walls the route a beat late
/// (`ZONE_LAG`), the deep man reads it less far ahead (`CONCEPT_LEAD`),
/// so a sharp stem and break win room against zone as they do against man
/// (`MAN_LAG_RR`). It used to read only the defender's own Zone Coverage,
/// Play Recognition and Football IQ, so a route runner's stem never moved
/// a zone defender before the throw. Sized as an even duel with the
/// defender's own read (`ZONE_LAG`, a point of his zone read against a
/// point of route running). Proposed, not confirmed.
const ZONE_RR: f64 = 0.012;

/// The seconds a zone defender `d` reads receiver `r`'s route late
/// (`ZONE_RR`).
fn zone_stem(sim: &Sim, d: usize, r: usize) -> f64 {
    let ts = super::synthetic::typical_starter(sim.level, sim.player(r).position, Attr::RouteRunning);
    ZONE_RR * (sim.agents[r].a(Attr::RouteRunning) + route_craft(sim, d, r).0 - ts)
}

/// The seconds `ZONE_TURN` adds to a zone defender's break on a throw to
/// `r`.
fn zone_turn(sim: &Sim, d: usize, r: usize) -> f64 {
    if !matches!(sim.agents[d].job, Job::Zone { .. })
        || !matches!(sim.agents[r].job, Job::Route { .. })
        || sim.agents[d].pos.dist(sim.agents[r].pos) >= TURN_NEAR
    {
        return 0.0;
    }
    let ts = super::synthetic::typical_starter(sim.level, sim.player(r).position, Attr::RouteRunning);
    ZONE_TURN * (sim.agents[r].a(Attr::RouteRunning) + route_craft(sim, d, r).0 - ts) / 10.0
}

/// A defender's reach to the ball at the catch point, yards an inch of
/// height and of arm about his level's typical man at his position (minor
/// bug 274; they were 0.012 and 0.02, and a corner's arms barely moved the
/// catch rate he allowed). Real height moves it little once the depth of
/// target is held (-0.13 pts an inch; tall corners cover the deeper routes),
/// arms -0.67 an inch (the cornerback research, 2026-11-07).
const D_REACH_HEIGHT: f64 = 0.025;
const D_REACH_ARM: f64 = 0.10;

/// Throws 15+ yards deep: the passer trusts a man who can run under it
/// (his deep speed over his level's typical receiver's, minor bug 280) and
/// his own arm (Arm Strength over his level's typical passer's, minor bug
/// 283), in windows of the read's scale a 10 points.
const DEEP_LEGS: f64 = 0.4;
const DEEP_ARM: f64 = 0.4;

/// A tall passer sees the middle over his line (minor bug 277): in the
/// pocket he trusts a tighter window inside, 0.7 of a window unit every 2
/// inches over his level's typical passer (6'3 in the NFL).
const OVER_LINE: f64 = 0.7;

/// A big receiver gets the harder balls (minor bug 275): downfield and in
/// the red zone the passer trusts his size in a tighter window, a window
/// unit every 4 inches of height (arm counting twice) over his level's
/// typical man at his position.
const BIG_TRUST: f64 = 1.0;

/// The passer takes his best target, so a trust that differs from man to
/// man makes him throw more often even where it averages zero: more deep
/// balls and picks, fewer throwaways and scrambles. These come off the big
/// receiver's and the deep man's trust so the level's throws stay where
/// they were (`match_check`, NFL and FBS: 20+ yard share, throwaways,
/// scrambles; proposed, not confirmed). High school takes none off the big
/// man: there 0.35 cut 0.3 points a team game, sent 0.9 points more of the
/// throws behind the line and added 0.13 sacks, where none keeps its throws
/// where they were. FCS and small colleges take college's.
const BIG_BASE: f64 = 0.35;
const DEEP_BASE: f64 = 0.1;

/// How much deeper than the receiver the man who closes a deep window
/// stands, watching the passer, for the deep ball to get none of the
/// contested ball's room (`help_over`; the two-deep lane, 2026-12-22;
/// proposed, not confirmed).
const HELP_OVER: f64 = 3.0;
fn big_base(level: crate::player::Level) -> f64 {
    if level == crate::player::Level::HS { 0.0 } else { BIG_BASE }
}

/// Pocket Presence in the sack escape, logit a 10 points over his level's
/// typical starter (minor bug 283; it moved sacks 0.09 of real starters'
/// spread; 0.5 and read about every passer on the rosters, backups too, until
/// the Pocket Presence lane, 2026-12-30).
const POCKET_ESCAPE: f64 = 2.0;

/// When a quarterback is pressured (minor bug 284): the nearest rusher
/// within this many yards (an engaged one counts 1.5 yards farther unless
/// he is winning), from this many seconds after the snap; the men credited
/// are the nearest and any free or winning rusher within `PRESS_CAUSE`.
/// 2.75 yards since the rush's timing lane (2026-12-29), 3.2 before: NFL
/// pressure 21.8% of dropbacks, real 22.2% (PFR).
const PRESS_NEAR: f64 = 2.75;
const PRESS_FROM: f64 = 0.6;
const PRESS_CAUSE: f64 = 2.6;
/// How much a rusher winning his block within 3 yards weighs on the
/// quarterback's feel for the pocket, at full win and on top of him (bug
/// 358). It was 0.6: the bug 283 merge left NFL sacks at 2.57 a team game
/// (real 2.41) as the pocket collapsed and he held on. At 1.0 he slides or
/// gets it out a beat sooner: 2.39 on seeds 86-89. Proposed, not
/// confirmed.
const POCKET_FEEL: f64 = 1.0;

/// A typical quarterback's pre-snap read of the coverage (topic 3.5).
const PRE_READ: f64 = 0.45;

/// The most rushers he reads at once for his move in the pocket.
const POCKET_MEN: usize = 8;

/// A rusher the passer reads for his move in the pocket (`pocket_move`):
/// where he is, how he is moving, his top speed and whether he is free of
/// his block.
#[derive(Clone, Copy, Default)]
struct Rusher {
    pos: V2,
    vel: V2,
    top: f64,
    free: bool,
    /// How far he is winning his block (1 for a free man).
    w: f64,
    /// How the passer misreads the time he takes to get there (`read_time`):
    /// under 1 he looks nearer than he is, over 1 farther off.
    misread: f64,
}

/// The pocket lane (2026-12-08; every size proposed, not confirmed). How
/// far ahead he moves against the rush, seconds of the first man's time to
/// him as he reads it (`read_time`). The same for every passer since the
/// Pocket Presence lane (2026-12-30): it came 0.5 s sooner a 10 points of
/// Pocket Presence, so a passer 15 over the typical starter left his spot
/// for a man almost two seconds away and gave up a good pocket for it.
const POCKET_SEE: f64 = 1.1;
/// How far off he reads the time a rusher needs to get to him (the Pocket
/// Presence lane, 2026-12-30; proposed, not confirmed): the spread of his
/// misread of one man, log scale, for his level's typical starter, and how
/// fast it shrinks a 10 points of Pocket Presence over his. A poor one
/// bails from a man who is not coming and stands there for one who is.
const TIME_MISREAD: f64 = 0.3;
const TIME_FEEL: f64 = 0.5;
/// A free rusher carries on as he is going this long before he can turn to
/// a new spot, seconds; a man still on his block comes no faster than the
/// pocket gives, yards a second.
const RUSH_CARRY: f64 = 0.3;
const PUSH_PACE: f64 = 1.5;
/// His pace on a move in the pocket, a share of his top speed; the step up
/// and the slide, yards; how far behind the line the pocket ends, yards;
/// how much more time a new spot must buy him than the plan he has,
/// seconds.
const POCKET_PACE: f64 = 0.6;
const STEP_UP: f64 = 1.6;
const SLIDE: f64 = 2.0;
const POCKET_FRONT: f64 = 3.0;
const MOVE_COST: f64 = 0.5;
/// A man comes from the edge, and he steps up, when he is more than
/// `-EDGE_AHEAD` yards deeper than the passer or wider of him than
/// `EDGE_WIDE`; otherwise he comes from in front, and he slides.
const EDGE_AHEAD: f64 = -0.3;
const EDGE_WIDE: f64 = 2.0;
/// He breaks out of the pocket when the rush would be on him this soon
/// after he got to either spot, seconds; `BREAK_LEAN` more readily a step
/// of his scramble lean. Flat out (`ESCAPE_PACE`) for `ESCAPE_TIME`, then
/// the drill.
const BREAK_AT: f64 = 0.45;
const BREAK_LEAN: f64 = 0.5;
/// He breaks out only to a side where he gets outside the tackle box this
/// long before the rush can get there, seconds, and takes it over a move in
/// the pocket when he gets there with more time to spare than the move's
/// spot would leave him (`pocket_move`; the escape lane, 2026-12-21: 0.1 s
/// and -0.1 s moved the passers out of the pocket by under half a point of
/// the dropbacks, so it stays). 0.75 and `ESCAPE_TIME` 1.0 since the rush's
/// timing lane (2026-12-29; 0.3 and 0.6): rushers come at a real pace, so
/// he has a side free far more often (out of the pocket 19% of NFL
/// dropbacks, real 18.9%).
const ESCAPE_MIN: f64 = 0.75;
const ESCAPE_PACE: f64 = 0.95;
const ESCAPE_TIME: f64 = 1.0;
/// His eyes on the move (Composure): the chance a move under the rush
/// leaves them downfield for his level's typical starter, and the log-odds
/// more a 10 points of Composure over his (the QB under pressure lane: a
/// starter one spread under the typical one keeps them on 52% of his moves,
/// one over on 89%, and no rating takes them to always or never; it was 3 in
/// 100 more a point, capped at 99 in 100 eight points over him, so a passer
/// past that kept no more of them).
const EYES_KEEP: f64 = 0.75;
const EYES_POISE: f64 = 1.6;
/// At the sack: moving away from the man who gets to him he gets only an
/// arm on him (`ANGLE_ESC` on the escape's logit at `ANGLE_SPEED` yards a
/// second and more), moving into him he is wrapped up.
const ANGLE_ESC: f64 = 1.0;
const ANGLE_SPEED: f64 = 3.0;

/// Debug counts of the pocket (read by `match_check` with `AFM_GAPS`):
/// moves begun (the step up, the slide), break-outs under the rush and
/// spins out of a slipped sack, sack tries and the ones he slipped, eyes
/// dropped on a move, then dropbacks with a move in the pocket and with a
/// break-out by how they ended (sack, scramble, throw, throwaway), and
/// dropbacks.
pub static POCKET: [std::sync::atomic::AtomicU64; 16] = [const { std::sync::atomic::AtomicU64::new(0) }; 16];

fn pocket_count(k: usize) {
    POCKET[k].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// How soon a rusher can be on the passer at `p`, seconds, as the passer
/// reads him: a free man carries on as he is going for `RUSH_CARRY`, then
/// comes at his top speed to within reach; a man on his block comes at the
/// pace the pocket gives (`PUSH_PACE`). Off by his misread of that man.
fn rush_eta(r: &Rusher, p: V2) -> f64 {
    r.misread
        * if r.free {
            let carry = RUSH_CARRY;
            let at = r.pos + r.vel.scale(carry);
            carry + ((p - at).len() - 1.25).max(0.0) / r.top.max(1.0)
        } else {
            ((p - r.pos).len() - 1.2).max(0.0) / PUSH_PACE
        }
}

/// How he reads the time rusher `d` needs to get to him (Pocket Presence,
/// the Pocket Presence lane): one misread a man a play, `spread` wide, drawn
/// the first time he counts on that man.
fn read_time(sim: &mut Sim, ps: &mut Pass, d: usize, spread: f64) -> f64 {
    let z = match ps.misread[d] {
        Some(z) => z,
        None => {
            let z = gauss(sim.rng);
            ps.misread[d] = Some(z);
            z
        }
    };
    (spread * z).same_exp()
}

/// The passer's move in the pocket (the pocket lane), as passers are
/// coached to read the rusher's angle: once the first man of the rush he
/// sees or feels is within `POCKET_SEE` of him, as he reads it, he steps
/// up under a man coming from outside or behind him (the edge's arc carries
/// him past) and slides away from a man coming at him from in front (up the
/// middle). When the rush would be on him at that spot as soon as he got
/// there (`BREAK_AT`), he takes the other move. He breaks out of the pocket
/// to an open side (`ps.extend`) when getting outside it buys him more time
/// than the move he would make, or when neither move buys him any; with no
/// side open and no move he sets up where he is. Returns the spot and his
/// pace, or `None` to set up where he is.
fn pocket_move(sim: &mut Sim, ps: &mut Pass, qb: usize, s: &Snap, rushers: &[Rusher]) -> Option<(V2, f64)> {
    let t = sim.t;
    let me = sim.agents[qb].pos;
    let eta = |p: V2| rushers.iter().map(|r| rush_eta(r, p)).fold(f64::INFINITY, f64::min);
    let here = eta(me);
    let pace = POCKET_PACE;
    let v = (sim.agents[qb].vmax * pace).max(1.0);
    // How long he has at a spot once he gets there (he can throw on the
    // climb and the slide, so the way there costs him part of its time).
    let cost = MOVE_COST;
    let margin = |p: V2| eta(p) - cost * p.dist(me) / v;
    let lean = sim.lean(qb, Tend::Scramble);
    let break_at = BREAK_AT * (1.0 + BREAK_LEAN * lean).max(0.2);
    if let Some((p, _)) = ps.dodge {
        if p.dist(me) > 0.3 {
            // On his way there: he goes on unless the rush will be on him
            // there as soon as he gets there.
            if here >= POCKET_SEE || margin(p) >= break_at {
                return Some((p, pace));
            }
        } else {
            ps.hang = Some(p);
            ps.dodge = None;
            ps.eyes_down = false;
        }
    }
    if here >= POCKET_SEE {
        return None;
    }
    sim.notes.felt_rush = true;
    // The first man to him, and where he comes from.
    let first = rushers.iter().min_by(|a, b| rush_eta(a, me).same_cmp(&rush_eta(b, me)))?;
    let rel = first.pos - me;
    let front = s.los - POCKET_FRONT;
    let (lo, hi) = (s.ball_y - 4.0, s.ball_y + 4.0);
    // The step up: toward the line, a little toward the middle of the
    // pocket; the slide: across, away from him (a man straight ahead, to
    // the roomier side of the pocket).
    let step = STEP_UP;
    let up = v2((me.x + step).min(front.max(me.x)), clamp(me.y + clamp(s.ball_y - me.y, -0.4, 0.4), lo, hi));
    let away = if rel.y.abs() > 0.4 {
        -rel.y.same_signum()
    } else if me.y >= s.ball_y {
        -1.0
    } else {
        1.0
    };
    let slide = v2(me.x, clamp(me.y + away * SLIDE, lo, hi));
    // From outside him or behind him he steps up; from in front, he slides.
    let edge = rel.x < EDGE_AHEAD || rel.y.abs() > EDGE_WIDE;
    let (first_move, second_move) = if edge { ((up, 0u8), (slide, 1u8)) } else { ((slide, 1u8), (up, 0u8)) };
    let mut pick = None;
    for (p, kind) in [first_move, second_move] {
        if p.dist(me) >= 0.5 && margin(p) >= break_at {
            pick = Some((p, kind));
            break;
        }
    }
    // His throw under way (`commit`), he finishes it where he is (lane D2):
    // he used to break out in the middle of it and let it go on the run
    // with the man he fled at his back.
    if ps.commit.is_some() && pick.is_none() {
        return None;
    }
    // The way out: away from the first man or the other way, to a side
    // nobody shuts and where he gets outside the tackle box before the rush
    // can get there (`ESCAPE_MIN`).
    let fast = (sim.agents[qb].vmax * ESCAPE_PACE).max(1.0);
    let mut out: Option<(f64, f64)> = None;
    if ps.commit.is_none() {
        for side in [away, -away] {
            if free_near(sim, me, side) {
                continue;
            }
            let q = v2(me.x.min(front.max(me.x)), s.ball_y + side * 5.0);
            let m = eta(q) - q.dist(me) / fast;
            if m > ESCAPE_MIN && out.is_none_or(|o| m > o.0) {
                out = Some((m, side));
            }
        }
    }
    // He takes the way out when it buys him more time than the move in the
    // pocket would, as well as when no move buys him any.
    // It used to be only the last of these: he broke out once neither the
    // step up nor the slide bought him time, and by then the rush had shut
    // the way out, so on the NFL test league he was outside the pocket on
    // 4.5% of dropbacks (real 18.8%, FTN 2023-25) and 43% of the sacks in
    // the pocket under pressure came with both sides shut.
    let out = out.filter(|o| pick.is_none_or(|(p, _)| o.0 > margin(p)));
    if let Some((_, side)) = out {
        ps.extend = Some((side, t));
        ps.escape_until = t + ESCAPE_TIME;
        ps.dodge = None;
        ps.moves |= 2;
        pocket_count(2);
        eyes_roll(sim, ps, qb);
        return None;
    }
    // No spot in the pocket buys him time and no side is open: he stays.
    let Some((p, kind)) = pick else {
        ps.dodge = None;
        ps.eyes_down = false;
        return None;
    };
    if ps.dodge.is_none() {
        pocket_count(kind as usize);
        ps.moves |= 1;
        eyes_roll(sim, ps, qb);
    }
    ps.dodge = Some((p, kind));
    Some((p, pace))
}

/// Whether his eyes stay downfield as he moves under the rush (Composure,
/// read against his level's typical starter): if they drop he reads nothing
/// until he is set again or clear of it.
fn eyes_roll(sim: &mut Sim, ps: &mut Pass, qb: usize) {
    let ts = sim.typical_passer(Attr::Composure);
    let odds = (EYES_KEEP / (1.0 - EYES_KEEP)).same_ln() + EYES_POISE * (sim.agents[qb].a(Attr::Composure) - ts) / 10.0;
    let keep = 1.0 / (1.0 + (-odds).same_exp());
    if !sim.rng.chance(keep) {
        ps.eyes_down = true;
        pocket_count(6);
    }
}

fn quarterback(
    sim: &mut Sim,
    ps: &mut Pass,
    qb: usize,
    s: &Snap,
    _center: usize,
) -> Option<(V2, usize, f64, f64, f64)> {
    let t = sim.t;
    let los = s.los;
    let me = sim.agents[qb].pos;
    // A receiver's one-on-one: the ball goes to him on his route by
    // `ROUTE_THROW`, open or not.
    if s.drill == Drill::Routes
        && ps.commit.is_none()
        && t >= ROUTE_THROW
        && let Some(&r) = ps.reads.first()
    {
        let at = t + motion_len(&sim.agents[qb], 0.0);
        ps.commit = Some((r, at, at));
    }
    ps.motion = false;
    // Out of the pocket as FTN charts it: he has left the tackle box (the
    // same 4 yards as the grounding rule's). Lane EG7 counted him out from
    // the moment he decided to break out, so a passer sacked or throwing as
    // he started to get away, still inside it, read as out of the pocket
    // (lane D2).
    ps.out = ps.out || (me.y - s.ball_y).abs() > 4.0;
    // Pressure he can see or feel.
    let mut pressure = 0.0f64;
    let mut nearest = f64::INFINITY;
    let mut nearest_d = None;
    // The rushers close enough to be the pressure: free, or beating their
    // block (minor bug 284).
    let mut causing: Vec<usize> = Vec::new();
    // How soon the first free rusher he knows about will be on him, seconds.
    let mut soon = f64::INFINITY;
    // The same for the first of them he knew of from the snap, his hot.
    let mut soon_hot = f64::INFINITY;
    // He feels the rush he can't see (pocket presence); what he knows
    // (football IQ) sets his hot reads.
    // Drops his eyes to the rush (individual practice): once a rusher is
    // close, his feel shrinks by the flaw.
    let feel = sim.agents[qb].a(Attr::PocketPresence)
        + if ps.pressured_at.is_some() { sim.craft_at(qb, crate::craft::Craft::EyesDown) } else { 0.0 };
    let aw = sim.agents[qb].a(Attr::FootballIq);
    let ts_feel = sim.typical_passer(Attr::PocketPresence);
    // The rush he reads for his move in the pocket (`pocket_move`): the
    // free men he sees or feels and the men winning their blocks close by.
    let mut rushers = [Rusher::default(); POCKET_MEN];
    let mut coming = [0; POCKET_MEN];
    let mut n_rush = 0;
    for d in 0..sim.agents.len() {
        let a = &sim.agents[d];
        if a.side != 1 || !a.up(t) {
            continue;
        }
        let dist = a.pos.dist(me);
        let free = a.engaged.is_none() && matches!(a.job, Job::Rush { .. });
        // A rusher winning his block and driving it into the pocket is
        // pressure too, before he sheds (dynasty item 1: the hand fight and
        // a collapsing pocket now make pressure, as they do for real
        // interior rushers).
        let winning =
            a.engaged.map_or(0.0, |k| if sim.eng[k].pass { clamp((sim.eng[k].w - 0.3) / 0.7, 0.0, 1.0) } else { 0.0 });
        let close = if free { dist } else { dist + 1.5 * (1.0 - winning) };
        if close < nearest {
            nearest = close;
            nearest_d = Some(d);
        }
        if (free || winning > 0.0) && close < PRESS_CAUSE && ps.pressured_at.is_none() && t >= PRESS_FROM {
            causing.push(d);
        }
        if free && dist < 7.0 {
            // A free man outside his eyes he feels at `FEEL_UNSEEN` a tenth
            // of a second for his level's typical starter, growing by
            // `FEEL_SLOPE` on a log scale a 10 points of Pocket Presence over
            // his (lane EG7; the QB under pressure lane). It was 0.15 + 0.005
            // of a point, about 0.5 a tenth for the NFL's typical starter: he
            // felt nearly every blind-side rusher within two tenths and got
            // rid of it, and NFL sacks ran a third short.
            // His hot (`hot_men`) he knows of from the snap.
            let known = d < 32 && (ps.hot_men >> d) & 1 == 1;
            let seen = sim.sees(qb, a.pos)
                || known
                || sim.rng.chance(FEEL_UNSEEN * (FEEL_SLOPE * (feel - ts_feel) / 10.0).same_exp());
            if seen && dist < 4.5 {
                pressure += (4.5 - dist) / 4.5;
            }
            if seen && n_rush < POCKET_MEN {
                rushers[n_rush] =
                    Rusher { pos: a.pos, vel: a.vel, top: RUSH_SEEN * a.vmax, free: true, w: 1.0, misread: 1.0 };
                coming[n_rush] = d;
                n_rush += 1;
            }
            if seen {
                let closing = a.vel.dot((me - a.pos).norm()).max(2.5);
                let at = (dist - 1.0).max(0.0) / closing;
                soon = soon.min(at);
                if known {
                    soon_hot = soon_hot.min(at);
                }
            }
        } else if winning > 0.0 && dist < 3.0 {
            pressure += POCKET_FEEL * winning * (3.0 - dist) / 3.0;
            if n_rush < POCKET_MEN {
                rushers[n_rush] = Rusher {
                    pos: a.pos,
                    vel: a.vel,
                    top: a.vmax,
                    free: false,
                    w: a.engaged.map_or(0.0, |k| sim.eng[k].w),
                    misread: 1.0,
                };
                coming[n_rush] = d;
                n_rush += 1;
            }
        }
    }
    // How long he has: a passer who feels the pocket reads it more truly, not
    // sooner (the Pocket Presence lane).
    let spread = TIME_MISREAD * (-TIME_FEEL * (feel - ts_feel) / 10.0).same_exp();
    for (r, &d) in rushers[..n_rush].iter_mut().zip(&coming) {
        r.misread = read_time(sim, ps, d, spread);
    }
    // A pressure (minor bug 284): the nearest rusher within 3.2 yards once
    // the snap and the first punch are past (0.6 s). Before that a tackle
    // lined up over the center sat within 2.6 yards of a quarterback under
    // center or in his first steps, and the old rule counted it: 60% of
    // the engine's pressures came then, and defensive tackles were
    // credited 8.6 times PFR's. The credit goes to the men who made it:
    // the nearest, and any free or winning rusher within 2.6 yards (it was
    // everyone within 2.8 of the quarterback). Team pressure lands at 22.6%
    // of dropbacks (PFR 22.2%); tackles and edges at 1.4 times PFR's a
    // snap, their ratio at real's 0.6 (proposed, not confirmed).
    if nearest < PRESS_NEAR && ps.pressured_at.is_none() && t >= PRESS_FROM {
        ps.pressured_at = Some(t);
        let mut by = causing;
        if let Some(n) = nearest_d
            && !by.contains(&n)
        {
            by.push(n);
        }
        for d in by {
            sim.notes.pressures.push((sim.agents[d].id, t));
        }
    }
    // His move in the pocket against the rush (`pocket_move`): once he is
    // set, off a dropback that keeps him in the pocket.
    let rolling = matches!(ps.concept.drop, Drop::Screen | Drop::Bubble | Drop::Boot);
    let moved = if t >= ps.set_at && ps.extend.is_none() && !rolling {
        pocket_move(sim, ps, qb, s, &rushers[..n_rush])
    } else {
        None
    };
    // Footwork: drop, then hang in the pocket or move against the rush.
    // On a play fake (scheme-fit item 3) he meets the back at the mesh and
    // rides the fake before he gets to the top of his drop; he went three
    // and a half yards straight back while the back stood still.
    if t < ps.set_at {
        let mesh = ps.fake.as_ref().filter(|fk| t < fk.at).map(|fk| fk.mesh);
        let straight = matches!(ps.concept.drop, Drop::Quick | Drop::Medium | Drop::Deep);
        if mesh.is_some() || !straight {
            sim.go_to(qb, mesh.unwrap_or(ps.drop_to), if mesh.is_some() { 0.8 } else { 0.95 });
        } else {
            drop_back(sim, ps, qb, s);
        }
    } else if matches!(ps.concept.drop, Drop::Screen) {
        // The back screen: he drifts back and away to draw the rush past
        // the back, as real quarterbacks are coached to.
        sim.go_to(qb, me + v2(-1.0, 0.0), 0.35);
    } else if let Some((side, _)) = ps.extend {
        // Out of the pocket: on the move to his side, a step upfield,
        // eyes downfield, short of the sideline. He heads for a spot far
        // enough ahead that easing in never sets his pace (the spot three
        // yards away held every passer to 6.7 yd/s, so a quick one
        // scrambled no faster than a slow one): he slows only as the
        // sideline stops him, and goes upfield by the same share of what
        // he gains across.
        // Broken out under the rush he gets away flat out first
        // (`ESCAPE_PACE`), then works the drill.
        let across = 3.0 * side * EXTEND_AHEAD;
        let y = clamp(me.y + across, 5.0, width() - 5.0);
        let up = 0.6 * EXTEND_AHEAD * ((y - me.y) / across).max(0.0);
        let pace = if t < ps.escape_until { ESCAPE_PACE } else { EXTEND_PACE };
        sim.go_to(qb, v2(me.x + up, y), pace);
    } else if let Some((spot, pace)) = moved {
        sim.go_to(qb, spot, pace);
    } else if ps.concept.drop == Drop::Boot {
        // On the boot he keeps rolling (scheme-fit item 3): outside and
        // working back toward the line, eyes downfield, short of the
        // sideline and behind the line, so he throws on the move. He used
        // to stop at the top of the roll. He heads for a spot far enough
        // ahead that easing in never sets his pace (a spot 2.15 yards
        // away held every passer to about 4.7 yd/s, so a quick one rolled
        // no faster than a slow one); he slows only as the line or the
        // sideline stops him.
        let side = if ps.drop_to.y >= s.ball_y { 1.0 } else { -1.0 };
        // Flat out until he is outside, eyes up or not.
        let outside = (ps.drop_to.y - me.y) * side <= 0.7;
        let to = me + v2(BOOT_UP, 2.0 * side).scale(BOOT_AHEAD);
        if outside {
            sim.go_to(qb, v2(to.x.min(los - 1.5), clamp(to.y, 5.0, width() - 5.0)), BOOT_PACE);
        } else {
            sim.go_to(qb, ps.drop_to + v2(0.0, side), 0.95);
        }
    } else {
        match ps.hang {
            Some(spot) => sim.go_to(qb, spot, 0.3),
            None if matches!(ps.concept.drop, Drop::Quick | Drop::Medium | Drop::Deep) => drop_back(sim, ps, qb, s),
            None => sim.go_to(qb, v2(ps.drop_to.x + 0.8, ps.drop_to.y), 0.3),
        }
    }
    let screen = matches!(ps.concept.drop, Drop::Screen | Drop::Bubble);
    let (lv, men) = (sim.level, sim.passer_league);
    // His level's typical starter, the man a new within-level slope sits
    // about (minor bug 283).
    let ts = |a: Attr| super::roster_fit::typical_passer(lv, men, a);
    let typ = |a: Attr| super::roster_fit::typical_passers(lv, men, a);
    let poise = sim.agents[qb].a(Attr::Composure);
    let legs = (sim.agents[qb].a(Attr::Speed) - typ(Attr::Speed)) / 10.0;
    // A free man coming at him (the beaten block, the blitzer nobody
    // picked up): he is done going through his reads and takes the best
    // he has now, the hot or check-down man included, rather than eat it
    // (proposed, not confirmed: about 0.85 of a second away, a little
    // less at a level whose passers are poised; the world's FBS rosters
    // then take a sack on about 6% of dropbacks, real 6.0%).
    // How close he lets the free man come is his level's (its typical
    // starter's poise), not his own (value model gaps, 2026-12-08): a free
    // man is no pocket to trust, and nothing he can do pays for letting
    // him closer, since the escape when he gets there reads neither
    // rating and the run can't start that early. His own Composure and
    // Speed used to let him wait longer, a poised passer trusting his
    // pocket and a fast one his legs, and every point of either only gave
    // the free man more time: at the NFL 30 points of Composure took 0.20
    // more sacks a team game and 30 of Speed 0.36, for 0.30 and 0.74
    // expected points. Real poised passers are sacked less once pressured,
    // and a real fast passer's extra sacks come with the plays he extends
    // (`LEGS_HOLD`). His poise pays with the rush on him (`panic`), his
    // speed in his clock, his choice to run and the run.
    // Seeing the blitz coming (minor bug 283): a passer who knows the
    // pressure (Football IQ, and Play Recognition for the look) sees the
    // free man sooner and gets rid of it before he arrives.
    let blitz_id = BLITZ_ID
        * ((1.0 - BLITZ_ID_LOOK) * (aw - ts(Attr::FootballIq))
            + BLITZ_ID_LOOK * (sim.agents[qb].a(Attr::PlayRecognition) - ts(Attr::PlayRecognition)))
        / 10.0;
    let wait = HURRY_AT - 0.004 * (ts(Attr::Composure) - 60.0) + blitz_id;
    let urgent = soon < wait && !screen;
    // Hot off the fake (scheme-fit item 3): once his eyes are back from
    // the mesh he can throw before he sets, to beat a free man (`urgent`).
    // He was blind from the mesh to the top of his drop, so a blitzer
    // nobody picked up was a sure sack.
    let eyes = if s.call.formation.backfield == Backfield::UnderCenter { PA_EYES_UC } else { 0.0 };
    let hot_off_fake = urgent && ps.fake.as_ref().is_some_and(|fk| t >= fk.at + eyes);
    // Before he sets, outside that window, only a throw he decided on in it
    // is live: it goes as any other does, even if the free man is picked up
    // before it comes out (it used to wait for the set and go then to
    // wherever its man had got to). He reads nothing new until he sets.
    // Hot off the snap (realism audit item 3, the pass rush): the free man
    // he knew of from the snap (`hot_men`) is the one the protection gives
    // him, and he beats him with the ball before he sets too, once it has
    // been in his hands long enough to throw (`HOT_FROM`; under center his
    // back is to the field a beat longer). He read nothing until the top of
    // his drop, so on a five- or seven-step drop a blitzer he had counted
    // before the snap was on him before his first look: a free linebacker
    // got home on eight or nine of ten such dropbacks.
    let hot_snap = !screen && ps.fake.is_none() && soon_hot < wait && t >= HOT_FROM + eyes;
    // The back screen with a rusher about to be on him: the rush comes
    // free by design, so he knows it is there and gives the ball up.
    let screen_now = ps.concept.drop == Drop::Screen && t >= HOT_FROM && {
        let need = 0.6 * motion_len(&sim.agents[qb], 0.0) + SCREEN_LEAD + SCREEN_FEEL * (feel - ts_feel) / 10.0;
        (0..sim.agents.len()).any(|d| {
            let a = &sim.agents[d];
            if a.side != 1 || !a.up(t) || a.engaged.is_some() || !matches!(a.job, Job::Rush { .. }) {
                return false;
            }
            let rel = me - a.pos;
            let dist = rel.len();
            dist < 8.0 && dist - 1.3 < a.vel.dot(rel.norm()).max(0.0) * need
        })
    };
    let early = t < ps.set_at + READ_START && !hot_off_fake && !hot_snap && !screen_now;
    if (early && ps.commit.is_none()) || ps.reads.is_empty() {
        return None;
    }
    if s.call.hail {
        return hail_throw(sim, ps, qb, s, pressure, soon);
    }
    // Hot read: an unblocked blitzer gets the ball thrown early (by
    // `HOT_BY`, later by the fake's own time on play action).
    let pa = if ps.fake.is_some() { PA_TIME } else { 0.0 };
    if pressure > 0.6 && t < HOT_BY + pa && !ps.hot && !screen && !early {
        ps.hot = true;
        if aw > 45.0 || sim.rng.chance(0.4) {
            ps.read = 0;
        }
    }
    // How fast he works through his reads: what he sees and how fast he decides.
    // Locks onto his first read (individual practice): every read past
    // the first comes as much later as the flaw takes off his decisions.
    let locked = if ps.read >= 1 { 0.5 * sim.craft_at(qb, crate::craft::Craft::FirstRead) } else { 0.0 };
    let iq = 0.5 * sim.agents[qb].a(Attr::PlayRecognition) + 0.5 * sim.agents[qb].a(Attr::Decisions) + locked;
    // What he saw before the snap (topic 3.5): a shell he read cleanly
    // speeds every read; a disguise that fooled him slows them.
    // Measured against a typical read (0.45): the engine's reads were
    // fitted with it.
    let shown = (1.0 - 0.2 * (s.tac.pre_read - PRE_READ)) * if s.tac.fooled { 1.15 } else { 1.0 };
    // A man who holds for the big play stays on each read a little longer.
    // A week of poor prep throws off his timing (TR38): each read runs as
    // much longer as his busts rise, up to a third (update 3, F34).
    let prep = sim.player(qb).prep as f64;
    let per_read = READ_TIME
        * clamp(0.62 - 0.0045 * (iq - 50.0), 0.3, 0.95)
        * shown
        * (1.0 + 0.6 * sim.lean(qb, Tend::Hold))
        * prep;
    // He stays on a read until that route has made its break, and on a deep
    // one until it can be thrown (`unripe`).
    let antic = sim.agents[qb].a(Attr::Anticipation) - ts(Attr::Anticipation);
    let developing = ps.read < ps.reads.len()
        && (matches!(&sim.agents[ps.reads[ps.read]].job, Job::Route { pts, next, .. } if *next == 0 && pts.len() > 1)
            || unripe(sim, ps.reads[ps.read], s.los, antic) > 0.0);
    // His eyes on the rush (`eyes_roll`): his reads wait for them, until
    // he is set again or the burst out of the pocket is done.
    if ps.eyes_down && ps.extend.is_some() && t >= ps.escape_until {
        ps.eyes_down = false;
    }
    if ps.eyes_down {
        ps.read_since += DT;
    }
    // Getting away (lane D2): broken out under the rush, he runs flat out
    // until `escape_until` (`ESCAPE_TIME`) and starts no throw on the way.
    // He used to read on through it and throw on the run with the man he
    // fled three yards behind him: on the NFL test league half of the
    // throws from out of the pocket by 2.5 s were hit (real 2% to 5%).
    let bursting = ps.extend.is_some() && t < ps.escape_until;
    // Once he has decided on a man (`commit`) his reading is done: his eyes
    // stay on that man until the ball is out (engine gaps item 15). His
    // reads used to run on through the beat it takes to let it go, so a
    // throw to his first read went out with his eyes, and the zone
    // defenders' lean to them, on his second, and the play's notes on why
    // he threw there were written over by the next man he looked at.
    if t - ps.read_since > per_read
        && !screen
        && ps.commit.is_none()
        && !(developing && t - ps.read_since < 2.0 * per_read)
    {
        if ps.read == 0 {
            note_look(sim, ps, None);
        }
        ps.read += 1;
        ps.read_since = t;
    }
    // His internal clock (topic 1): even in a clean pocket he gets the ball
    // out by a little over three seconds, to the checkdown if nothing else.
    // A quick mind gets rid of it sooner; a slow one hangs on, as lower
    // levels do (real time to throw rises from the NFL to college to high
    // school). A shot play buys a beat more (proposed, not confirmed).
    // (Raised 0.3 s: with the throwing motion counted, real time to throw
    // still ran 0.3 s longer, and a tenth of real throws come after 3.9 s.)
    // Holds for the big play or gets it out (tendencies): his clock runs
    // longer or shorter, and early on he wants more than an open man
    // underneath (or takes him at once).
    let hold = sim.lean(qb, Tend::Hold);
    // Within a level his clock sits at the typical starter's (minor bug
    // 283): a better decider already gets through his reads sooner, and a
    // shorter clock on top sent him to the checkdown early.
    let clock = clamp(CLOCK - 0.01 * (ts(Attr::Decisions) - 60.0) - 0.004 * (feel - 60.0), CLOCK - 0.5, CLOCK + 0.5)
        + if ps.concept.drop == Drop::Deep { 0.3 } else { 0.0 }
        + 1.0 * hold
        + LEGS_HOLD * legs;
    // Gunslinger or checkdown (tendencies): how much room he wants before
    // he lets it go, more so downfield; a checkdown man takes the short
    // throw sooner.
    let sling = sim.lean(qb, Tend::Gunslinger);
    let late = t > clock;
    // His legs buy time for the throw more than for the run: when he takes
    // off he waits only part of the extra time (`LEGS_RUN`).
    let late_run = t > clock - (1.0 - LEGS_RUN) * LEGS_HOLD * legs;
    // Off schedule out of the pocket, the progression is gone: he takes
    // whoever comes open.
    let over = ps.read >= ps.reads.len() || late || urgent || ps.extend.is_some();
    // Out of the pocket the run waits on the drill too (lane D2): he takes
    // off once its clock is out (`DRILL_CLOCK` from the break-out, or his
    // own clock if later), or before it with open grass or the rush on him
    // (below). It was on from the moment he broke out, so the drill ended
    // in a run before his receivers could come open on it.
    let over_run = match ps.extend {
        Some((_, at)) => urgent || t > (at + DRILL_CLOCK).max(clock - (1.0 - LEGS_RUN) * LEGS_HOLD * legs),
        None => ps.read >= ps.reads.len() || late_run || urgent,
    };
    let clock_out = ps.extend.map_or(clock, |(_, at)| clock.max(at + DRILL_CLOCK));
    // A good quarterback holds the safety with his eyes before coming back.
    // A pump fake that moves safeties (individual practice): his eyes and
    // shoulders hold the deep man as if his eye work were the tool better.
    // Within a level (scheme-fit item 4): his Eye Manipulation about his
    // level's typical starter, whose look-off is half of a full one
    // (`LOOK_OFF_TYPICAL`), so his duel with the deep man (`look_bite`)
    // reads the same at every level; past a full one his eyes pull the deep
    // man harder still (never a cap on freaks).
    let pump = if ps.read == 0 && t - ps.read_since < 0.6 { sim.craft(qb, crate::craft::Craft::PumpFake) } else { 0.0 };
    let manip = (LOOK_OFF_TYPICAL
        + (sim.agents[qb].a(Attr::EyeManipulation) + pump - ts(Attr::EyeManipulation)) / 30.0)
        .max(0.0);
    ps.look_off = if ps.read == 0 && t - ps.read_since < 0.6 && ps.commit.is_none() { manip } else { 0.0 };
    let tired = t - ps.set_at;
    let caution = DECISIONS_CAUTION * (ts(Attr::Decisions) - typ(Attr::Decisions))
        + 0.008 * (typ(Attr::Decisions) - 60.0)
        - DECISIONS_TRUST * (sim.agents[qb].a(Attr::Decisions) - ts(Attr::Decisions));
    let panic = pressure * clamp(1.6 - 1.4 * poise / 100.0, 0.15, 1.5);
    // The reads he looks at, borrowed from the pass rather than copied (the
    // same men in the same order; world speed lane).
    let (cand, thresh): (&[usize], f64) = if urgent {
        // Under the gun: anyone with a window, a tighter one than he'd
        // take from a clean pocket.
        (&ps.reads[..], READ_NEED + caution - 0.44 * panic - 0.2)
    } else if over {
        // Late: the checkdown, or anyone open.
        (&ps.reads[..], 1.35 - 0.2 * tired.max(0.0) - 0.44 * panic)
    } else {
        // Quick game is one picture (plays and tactics 5j): the quarterback
        // keys one defender, the flat defender on stick, slant-flat or
        // curl-flat, or picks the side by leverage before the snap, and
        // throws whichever of the first two routes is open. (Read one at a
        // time, he forced the stick into the flat defender: 48% complete
        // against Cover 3 from a 3x1 set, real stick about three in four.)
        // The boot is one too: the flat and the crosser come out on his
        // side, one over the other in front of him.
        let pair = matches!(ps.concept.drop, Drop::Quick | Drop::Boot) && ps.read == 0 && ps.reads.len() > 1;
        (
            if pair { &ps.reads[..2] } else { std::slice::from_ref(&ps.reads[ps.read]) },
            READ_NEED_SET + caution - 0.18 * tired.max(0.0) - 0.44 * panic + if ps.read == 0 { 0.1 } else { 0.0 },
        )
    };
    // Pocket frame (Dynamic Links): seeing over the line, a read about as
    // clean as five football IQ points give.
    // How true his read of a window is: Decisions most, Play Recognition
    // the rest (`READ_DECIDE`; it was half each).
    let iq_seen = field_read(&sim.agents[qb]) + sim.link(qb, &[Link::PocketFrame]);
    let noise =
        (1.6 - 0.017 * pro(iq_seen)).max(0.2) * (1.0 + 0.6 * panic) * (1.0 - 0.15 * (s.tac.pre_read - PRE_READ))
            + if s.tac.fooled { 0.2 } else { 0.0 };
    let mut best: Option<(usize, f64, V2, f64)> = None;
    // Each read's window this tick, by his place in `cand`. Nothing on the
    // field moves between here and the checkdown and the throw below (only
    // the random stream and the pass's notes change, and `window` reads
    // neither), so they reuse it instead of playing the route forward again.
    let mut wins: [Option<(f64, V2, f64)>; 8] = [None; 8];
    let looked: &[usize] = if screen || early || ps.eyes_down || bursting || ps.commit.is_some() { &[] } else { cand };
    for (k, &r) in looked.iter().enumerate() {
        // A back still carrying out the play fake (`Job::Handoff`) is no
        // target until he takes his job in the pass (scheme-fit item 3).
        if !sim.agents[r].up(t)
            || matches!(sim.agents[r].job, Job::PassBlock { .. } | Job::RunBlock { .. } | Job::Handoff { .. })
        {
            continue;
        }
        if let Job::Route { release_delay, .. } = sim.agents[r].job
            && t < release_delay
        {
            continue;
        }
        let (w, p, flight, by) = window_by(sim, qb, r);
        if let Some(slot) = wins.get_mut(k) {
            *slot = Some((w, p, flight));
        }
        // A covered big receiver can still be open up high (D2): a jump
        // ball or a back-shoulder throw where only he can reach it.
        let size = size_window(sim, qb, r, p, w, s);
        let seen = w + size + noise * gauss(sim.rng);
        // A deep ball needs less room: an incompletion there costs a down,
        // but a catch is worth a chunk, so real quarterbacks give their man
        // a chance at a contested ball far more readily than underneath.
        // That chance is a race his man can win: a corner on his hip, a deep
        // man he has run even with. With the man who closes his window over
        // the top and watching him (`help_over`), the ball comes down in
        // front of that man, so it is no contested catch and gets none of
        // the room (the two-deep lane, 2026-12-22). Real passers take the
        // outside shot against a single-high look and not into a half
        // safety: against two-high they throw shorter (7.07 air yards,
        // one-high 8.20) and deep less (10.1% of throws 20+ in the air,
        // 12.5%; nflverse and FTN 2022-25, `data/real-world/shells.json`).
        // Every deep ball got it, so against Cover 2, where a safety (or the
        // nickel) sets 74% of the deep windows he looks at (Cover 3 25%, its
        // corners 64%), the passer threw deep more than against any other
        // look.
        let depth = (p.x - s.los) * sim.goal;
        let contest = 1.0 - if depth > 12.0 { by.map_or(0.0, |d| help_over(sim, qb, r, d)) } else { 0.0 };
        // The man who has him sets the window: one on one downfield, and the
        // passer gives his man the chance (`MAN_CHANCE`).
        let alone = depth > 12.0 && by.is_some_and(|d| has_him(sim, d, r));
        let run_under = if depth > 15.0 {
            let wr = |a: Attr| super::synthetic::typical(sim.level, Position::WR, a);
            let deep_typ = 0.4 * wr(Attr::Acceleration) + 0.6 * wr(Attr::Speed);
            DEEP_LEGS * (super::roster::deep_speed(sim.player(r)) - deep_typ) / 10.0
                + DEEP_ARM * (sim.agents[qb].a(Attr::ArmStrength) - typ(Attr::ArmStrength)) / 10.0
                - DEEP_BASE
        } else {
            0.0
        };
        // A tall passer sees the middle over his line (minor bug 277): he
        // trusts a tighter window inside, from the pocket (out of it there
        // is no line in front of him).
        let pocket = ps.extend.is_none() && (me.y - s.ball_y).abs() <= 4.0;
        let inside = pocket && (p.y - mid()).abs() < 9.0 && depth > 4.0;
        let over_line = if inside {
            OVER_LINE * (sim.player(qb).height - super::synthetic::typical_body(sim.level, Position::QB).0) / 2.0
        } else {
            0.0
        };
        // A big receiver gets the harder balls (minor bug 275): the passer
        // trusts his reach in a tighter window downfield and near the goal.
        let red_zone = s.los + depth >= 88.0;
        let big = if depth >= 5.0 || red_zone && depth >= 2.0 {
            let pl = sim.player(r);
            let (ht, _, arm) = super::synthetic::typical_body(sim.level, pl.position);
            BIG_TRUST * ((pl.height - ht) + 2.0 * (pl.arm - arm)) / 4.0 - big_base(sim.level)
        } else {
            0.0
        };
        // Near the goal he takes a tighter window (lane EG6): a catch in the
        // end zone is a touchdown and a miss only a down, and the short
        // field leaves no open grass to wait for (`END_ZONE_TRUST`,
        // `RED_ZONE_TRUST`), once he has waited for a better one
        // (`TRUST_FROM`).
        // A deep route isn't there yet (`unripe`).
        let wait = if over || urgent { 0.0 } else { UNRIPE_NEED * unripe(sim, r, s.los, antic) };
        let waited = clamp((t - TRUST_FROM) / (TRUST_FULL - TRUST_FROM), 0.0, 1.0);
        let need = thresh
            + wait
            + if ps.extend.is_some() && t < clock_out && !urgent {
                DRILL_SHORT * clamp(1.0 - depth / DRILL_DEEP, 0.0, 1.3)
            } else {
                0.0
            }
            - contest * run_under
            - over_line
            - big
            - contest * (DEEP_CHANCE * (depth - 12.0).max(0.0)).min(DEEP_CHANCE_MOST)
            - if alone { contest * MAN_CHANCE } else { 0.0 }
            - waited * if s.los + depth >= goal() { END_ZONE_TRUST } else { 0.0 }
            - waited * RED_ZONE_TRUST * clamp((20.0 - (goal() - s.los)) / 20.0, 0.0, 1.0)
            - 1.0 * sling
            - if depth > 12.0 { 0.4 * sling } else { 0.0 }
            + if over { 0.0 } else { 0.5 * hold + if depth < 10.0 { 0.9 * hold } else { 0.0 } }
            + if late || urgent || ps.extend.is_some() { 0.0 } else { sticks_need(s, depth) };
        // A gunslinger looks to the deeper man when two are open.
        let seen_pref = seen + 0.03 * sling * depth;
        if super::sim::TRACE.load(std::sync::atomic::Ordering::Relaxed) {
            eprintln!("READ t={:.1} read {} r {} w {:.2} seen {:.2} need {:.2}", t, ps.read, r, w, seen, need);
        }
        if seen > need && best.is_none_or(|b| seen_pref > b.1) {
            best = Some((r, seen_pref, p, flight));
            ps.why = if over { 4 } else { ps.read.min(3) };
            ps.why_urgent = urgent;
            // Thrown up high only because of the size: he puts it where
            // only his man can get it.
            ps.jump_r = (size > 0.0 && seen - size <= need).then_some(r);
        }
    }
    if screen {
        if t < ps.set_at && !screen_now {
        } else if ps.concept.drop == Drop::Bubble {
            // The bubble: throw it now, to the side with the numbers.
            best = None;
            for &r in &ps.reads {
                if matches!(sim.agents[r].job, Job::Handoff { .. }) {
                    continue;
                }
                let (w, p, flight) = window(sim, qb, r);
                let w = w + noise * 0.5 * gauss(sim.rng);
                if best.is_none_or(|b| w > b.1) {
                    best = Some((r, w, p, flight));
                }
            }
        } else {
            // The back screen: wait until he has turned around and the
            // blockers are out, unless the rush is already on him.
            let r = ps.reads[0];
            let set = matches!(&sim.agents[r].job, Job::Route { pts, next, .. } if *next >= pts.len());
            if set || t > ps.set_at + 0.6 || pressure > 0.8 || screen_now {
                let (_, p, flight) = window(sim, qb, r);
                best = Some((r, 1.0, p, flight));
            } else {
                best = None;
            }
        }
    }
    // The call at the end of his reads (lane EG7): the first time they run
    // out (or his clock does) with nobody open, a passer with a way out
    // breaks out of the pocket to extend the play at `BAIL` for one of the
    // middle lean, as much more as he leaves the pocket (tendencies), or
    // stays for the checkdown. Once a play: a passer who stays has made it.
    if s.drill == Drill::Team
        && !ps.bail
        && best.is_none()
        && ps.extend.is_none()
        && ps.commit.is_none()
        && !screen
        && !early
        && (ps.read >= ps.reads.len() || late)
        && t > 1.6
    {
        ps.bail = true;
        let (free_l, free_r) = (free_near(sim, me, 1.0), free_near(sim, me, -1.0));
        let lean = sim.lean(qb, Tend::Scramble);
        if nearest > 1.2 && (!free_l || !free_r) && sim.rng.chance(clamp(BAIL * (1.0 + lean), 0.0, 1.0)) {
            let side = if !free_l && (free_r || sim.rng.chance(0.5)) { 1.0 } else { -1.0 };
            ps.extend = Some((side, t));
            return None;
        }
    }
    // Out of the pocket his clock starts again (lane EG7): he gives the
    // drill `DRILL_CLOCK` from when he broke out before the checkdown and
    // the forced ball, so his receivers have time to come open on it.
    // The checkdown (topic 1): past his clock with nobody open, he takes
    // the short throw in front of him, the back or a short route, whoever
    // has the most room; a beat later he forces it to whoever is least
    // covered, as real quarterbacks do far more often than they throw it
    // away. The catch point then decides: a contested catch, a breakup or
    // a pick.
    //
    // And in rhythm (the checkdown lane, 2026-12-10): from his second look
    // on (`CK_FROM`), in the pocket and before his clock, the outlet
    // underneath is part of every picture. With the read he is on covered,
    // he takes the man in his reads within `CK_REACH` yards whom he sees
    // most open past his read's own need, a gunslinger wanting more room
    // and a checkdown man less (`CK_SLING`), a holder the 1.4 he wants of
    // any short throw (his reads' 0.5 and 0.9 under 10 yards). It used to
    // wait for his clock (3.3 s for the NFL's typical starter) with nobody
    // open, so a back open underneath while his first read was covered was
    // passed over for the later reads, and the NFL test league checked
    // down on 4.7% of its throws: real passers check down on 17.2% of
    // theirs, at 2.89 s, about when they throw a later read (2.98 s; FTN
    // 2022-24, `data/real-world/checkdowns.json`).
    let ck_at = clock_out + 0.7 * sling.min(0.0);
    let on_clock = t > ck_at || urgent;
    let rhythm = !on_clock && ps.extend.is_none() && ps.read >= CK_FROM;
    if best.is_none() && (on_clock || rhythm) && !screen && !early && !ps.eyes_down && !bursting && ps.commit.is_none()
    {
        let force = on_clock && (t > clock_out + 0.5 - 0.4 * sling.max(0.0) || urgent && soon < 0.5);
        let mut ck: Option<(usize, f64, V2, f64)> = None;
        // On his clock he looks at the men he is reading (all of them once
        // his reads ran out); in rhythm at every man in his reads but the
        // one he is on, whom the read above has just judged.
        let looks: &[usize] = if on_clock { cand } else { &ps.reads[..] };
        for &r in looks.iter() {
            if !sim.agents[r].up(t) || !matches!(sim.agents[r].job, Job::Route { .. }) {
                continue;
            }
            if let Job::Route { release_delay, .. } = sim.agents[r].job
                && t < release_delay
            {
                continue;
            }
            if rhythm && ps.reads.get(ps.read) == Some(&r) {
                continue;
            }
            // On his clock the checkdown has to be open; forcing it takes
            // at least a step on his man. With neither, he holds it: a
            // scramble, a throwaway or a sack, as real dropbacks end about
            // 15% of the time (proposed, not confirmed: it took anyone
            // within 7 yards and 2.5 yards beaten). The reads above worked
            // his window out this tick for the men he is reading (the same
            // value: nothing has moved since).
            let kept = cand.iter().position(|&x| x == r).and_then(|k| wins.get(k).copied().flatten());
            let (w, p, flight) = kept.unwrap_or_else(|| window(sim, qb, r));
            let deep = (p.x - s.los) * sim.goal;
            let score = if on_clock {
                if if force { w < -1.2 } else { deep > CK_REACH || w < 0.3 } {
                    continue;
                }
                // On third and fourth down he gives the routes past the
                // sticks a beat more before he dumps it short of them.
                if !force && !urgent && t < ck_at + STICKS_CLOCK * sticks_need(s, deep) / STICKS_WAIT {
                    continue;
                }
                w
            } else {
                if deep > CK_REACH {
                    continue;
                }
                let seen = w + noise * gauss(sim.rng);
                let need = READ_NEED + caution - 0.44 * panic - 0.18 * tired.max(0.0)
                    + CK_SLING * sling
                    + 1.4 * hold
                    + sticks_need(s, deep);
                if seen <= need {
                    continue;
                }
                seen
            };
            if ck.is_none_or(|c| score > c.1) {
                ck = Some((r, score, p, flight));
                ps.why = if force { 6 } else { 5 };
                ps.why_urgent = urgent;
            }
        }
        // Force it or throw it away (minor bug 138): with nobody open and
        // his best man still covered, judgment decides. Real NFL passers
        // throw away 3.5% of dropbacks (FTN charting 2022-24) and force a
        // ball a defender should pick on 4.2% of throws; the engine's
        // forced it to anyone a step behind his man and threw away 0.4%.
        // At sense 75 (decisions and football IQ on the passer's scale)
        // he gives up 80% of the time, 15 points less 57%, 15 more 95%
        // (proposed, not confirmed). Within a level (minor bug 283) the
        // chance moves on the log-odds about his level's typical starter,
        // `GIVE_UP_DECIDE` and `GIVE_UP_IQ` a 10 points: on the old straight
        // line a level's typical man set every passer's slope, and
        // Decisions moved neither picks nor sacks enough.
        if force
            && !ps.give_up
            && s.drill != Drill::Routes
            && ck.is_none_or(|c| c.1 < 0.0)
            && sim.rng.chance(give_up_chance(sim, qb))
        {
            ps.give_up = true;
        }
        best = if ps.give_up { None } else { ck };
    }
    // Getting it off (topic 1): the throwing motion takes a beat, quicker for
    // a clean, compact release. A free rusher who will be on him before the
    // ball is out doesn't let him throw: he has to escape, eat it or get it
    // away some other way.
    // A long motion in traffic (individual practice): with a rusher about
    // to reach him the release slows by the flaw.
    let long = if soon < 1.0 { sim.craft_at(qb, crate::craft::Craft::LongMotion) } else { 0.0 };
    let release = motion_len(&sim.agents[qb], long);
    // A screen is a soft flick lofted over the rush: only a rusher who can
    // get a hand on his arm stops it.
    let (release, reach) = if screen { (0.6 * release, 1.3) } else { (release, 1.5) };
    let blocked_throw = (0..sim.agents.len()).any(|d| {
        let a = &sim.agents[d];
        if a.side != 1 || !a.up(t) || a.engaged.is_some() || !matches!(a.job, Job::Rush { .. }) {
            return false;
        }
        let rel = me - a.pos;
        let dist = rel.len();
        let closing = a.vel.dot(rel.norm()).max(0.0);
        dist < 3.5 && dist - reach < closing * release
    });
    let crowded = !screen
        && (ps.grab.is_some()
            || (0..sim.agents.len()).any(|d| {
                let a = &sim.agents[d];
                a.side == 1
                    && a.up(t)
                    && matches!(a.job, Job::Rush { .. })
                    && a.pos.dist(me)
                        < if ps.extend.is_some() {
                            CROWD.2
                        } else if a.engaged.is_some() {
                            CROWD.1
                        } else {
                            CROWD.0
                        }
            }));
    let blocked_throw = blocked_throw || crowded;
    // A man coming at him makes him skip the wait and short-arm it; once
    // the arm is moving the ball comes out (or the hit lands first).
    let hurry = pressure > 0.8 || nearest < 2.0 || urgent;
    let in_motion = ps.commit.is_some_and(|(_, at, _)| hurry || t + release + 1e-9 >= at);
    ps.motion = in_motion;
    // The deep men read the motion from when it began (scheme-fit item 13).
    ps.motion_at = if in_motion { ps.motion_at.or(Some(t)) } else { None };
    if blocked_throw && !in_motion {
        best = None;
        ps.commit = None;
    }
    // Throwing it away takes a rusher on top of him (or a play long dead)
    // and the sense to give up on it; many hold on and take the sack. It is
    // a flick, not a throw: half the motion gets it away (minor bug 138:
    // at the full motion a rusher in his face stopped nearly every one, and
    // the chance a tenth of a second was 0.3 of today's).
    let outside = (me.y - s.ball_y).abs() > 4.0;
    let flicked = (0..sim.agents.len()).any(|d| {
        let a = &sim.agents[d];
        if a.side != 1 || !a.up(t) || a.engaged.is_some() || !matches!(a.job, Job::Rush { .. }) {
            return false;
        }
        let rel = me - a.pos;
        let dist = rel.len();
        let closing = a.vel.dot(rel.norm()).max(0.0);
        dist < 3.5 && dist - reach < closing * release * 0.5
    }) || ps.grab.is_some();
    // A throw that isn't worth it (lane D2): with the rush on him or on the
    // move, the best man he has is one he would not throw to from a clean
    // pocket (his window under `READ_NEED`, taken only as the rush cut his
    // bar), so his judgment decides between that throw and throwing it
    // away, as with the forced ball, when he can get it away now. Once he
    // has given up on the pass he looks for no man.
    if !screen
        && !ps.give_up
        && s.drill != Drill::Routes
        && ps.commit.is_none()
        && let Some(b) = best
        && b.1 < READ_NEED
        && (pressure > 0.3 || urgent || ps.extend.is_some())
        && (outside || !flicked)
        && sim.rng.chance(give_up_chance(sim, qb))
    {
        ps.give_up = true;
    }
    if ps.give_up {
        best = None;
    }
    // Seeing it and letting it go: a quick mind throws on the break
    // (anticipation); a slow one waits to see the man open, and the ball
    // comes out late. Then the throwing motion: the ball leaves at the end
    // of it (it used to leave the moment he decided, so real time to throw,
    // snap to release, ran about half a second short). Pressure on top of
    // him makes him skip the wait and short-arm it.
    if !screen
        && let Some((r, ..)) = best
        && ps.commit.is_none()
    {
        // Throwing on the break is anticipation (half its first size, see
        // footwork above).
        // Chemistry (X5): he lets it go on timing to a receiver he knows,
        // and waits a beat on one he doesn't.
        let timing = 0.12 * (super::roster::TYPICAL_CHEM - sim.player(r).chem) as f64;
        let delay = clamp(0.25 - 0.0025 * (sim.agents[qb].a(Attr::Anticipation) - 50.0) + timing, 0.0, 0.6);
        ps.commit = Some((r, t + delay + release, t + 0.6 * release));
    }
    if !screen && let Some((r, at, hurried)) = ps.commit {
        let now = t + 1e-9 >= if hurry { hurried } else { at };
        if !now || blocked_throw && !in_motion {
            return None;
        }
        if sim.agents[r].up(t) {
            // His window from the reads this tick when he is one of them
            // (the same value), else worked out now.
            let kept = cand.iter().position(|&x| x == r).and_then(|k| wins.get(k).copied().flatten());
            let (_, p, flight) = kept.unwrap_or_else(|| window(sim, qb, r));
            return Some(throw(sim, ps, qb, r, p, flight, pressure, s));
        }
        ps.commit = None;
    }
    // That throw called off before he sets: he finishes his drop.
    if early {
        return None;
    }
    if let Some((r, _, p, flight)) = best {
        return Some(throw(sim, ps, qb, r, p, flight, pressure, s));
    }
    // Nothing open: scramble, throw it away, or hold it.
    // Read on the passer's scale (`pro`, A7): what he decides to do when
    // nothing is open faces no rating on the other side, so a high school
    // quarterback's choice to run or throw it away isn't held to the pros'
    // numbers (he ran at a quarter of the NFL's rate and took the sack).
    let speed = pro(sim.agents[qb].a(Attr::Speed));
    // A way out: to one side or the other no free defender is within three
    // yards, and nobody has hold of him. Rushers locked on blockers are
    // what he slides around (it used to need an empty box straight ahead,
    // which a pocket never has: scrambles ran at a tenth of the real 4.9%).
    let (free_l, free_r) = (free_near(sim, me, 1.0), free_near(sim, me, -1.0));
    let lane = nearest > 1.2 && (!free_l || !free_r);
    // Scrambles (tendencies): how readily he leaves the pocket; his speed
    // decides what it gains. Out of the pocket with open grass in front of
    // him (`run_on`, lane D2) or with the drill's clock out and nothing come
    // open, or given up on the pass, with a lane in front of him he tucks it
    // and runs three times as readily (`RUN_READY`). Out of the pocket he
    // used to run that readily 1.2 s after he broke out whatever was in
    // front of him, and at a third of it before.
    let leaves = (1.0 + 1.2 * sim.lean(qb, Tend::Scramble)).max(0.1);
    // Open grass counts once he has got away (the escape lane, 2026-12-21):
    // flat out in the burst his eyes are downfield and no man has had time
    // to come open on the drill. It counted from the break-out, so once he
    // broke out under the rush more often, 86% to 94% of his runs out of
    // the pocket began within a second of it and he ran on 52% of his
    // dropbacks out there (real 25.6%, FTN 2023-25).
    let grass = ps.extend.is_some() && !bursting && run_on(sim, qb);
    let ready = ps.give_up || grass || ps.extend.is_some() && over_run && !urgent;
    let want_run = (over_run || pressure > 0.5 || grass)
        && lane
        && t > 2.0
        && sim.rng.chance(
            RUN_CHANCE * clamp(0.03 + 0.004 * (speed - 50.0), 0.01, 0.2) * leaves * if ready { RUN_READY } else { 1.0 },
        );
    if s.drill == Drill::Team
        && ps.grab.is_none()
        && (want_run || (pressure > 1.0 && lane && speed > 75.0 && sim.rng.chance((0.25 * leaves).min(0.9))))
    {
        qb_why(8, s.dcall.coverage);
        ps.scramble = true;
        return None;
    }
    // The scramble drill (minor bug 138): with the same lane, a passer who
    // doesn't run breaks out of the pocket with his eyes still downfield,
    // to throw on the move, throw it away legally or run later. Real NFL
    // passers end 17% of dropbacks out of the pocket and throw away 12% of
    // those (FTN charting 2022-24); here a pocket passer leaves at 0.15 a
    // tenth of a second, a runner (who mostly takes off instead) at as
    // little as 0.045 (proposed, not confirmed).
    let lean = sim.lean(qb, Tend::Scramble);
    if s.drill == Drill::Team
        && ps.extend.is_none()
        && ps.grab.is_none()
        && (over || pressure > 0.5)
        && lane
        && t > 1.6
        && sim.rng.chance(EXTEND * clamp(1.0 - 0.5 * lean, 0.3, 1.7))
    {
        let side = if !free_l && (free_r || sim.rng.chance(0.5)) { 1.0 } else { -1.0 };
        ps.extend = Some((side, t));
        return None;
    }
    // The sack coming (the throwaway lane): when the first man who can
    // bring him down will be on him, as he reads the rush for his move in
    // the pocket.
    let on_him = rushers[..n_rush]
        .iter()
        .filter(|r| r.free || r.w > THROUGH_W)
        .map(|r| rush_eta(r, me))
        .fold(f64::INFINITY, f64::min);
    let dead = on_him < AWAY_SEE;
    let imminent = urgent || dead;
    let away = s.drill != Drill::Routes
        && (ps.give_up && (outside || !flicked)
            || (over || dead)
                && (outside || !flicked)
                && (imminent || t > clock_out + 0.5)
                && sim.rng.chance(
                    (if outside { AWAY_TRY.1 } else { AWAY_TRY.0 })
                        * (1.0 + POINTS_AWAY * near_points(s.los))
                        * (0.06
                            + 0.003 * pro(ts(Attr::Decisions))
                            + THROW_AWAY_DECIDE * (pro(sim.agents[qb].a(Attr::Decisions)) - pro(ts(Attr::Decisions)))
                            + if outside { 0.12 } else { 0.0 }),
                ));
    if away {
        qb_why(7, s.dcall.coverage);
        // Throw it away out of bounds past the line. Intentional grounding
        // (EG5): outside the pocket it is legal once it reaches the line;
        // inside it, only in the area of an eligible receiver. Under the
        // rush inside the pocket he gets it near one of his receivers by his
        // sense (decisions, football IQ, on the passer's scale about his
        // level's typical starter), or with none of them up in a route he
        // can't; outside it with a rusher on him it is a flick, which
        // carries only so far. It used to be a flat 8% draw inside the
        // pocket, and never outside it.
        let side = if me.y > mid() { 1.0 } else { -1.0 };
        let mut to = v2(los + 3.0, if side > 0.0 { width() + 2.0 } else { -2.0 });
        let flick = outside && flicked;
        if flick {
            let carry = FLICK_CARRY + 0.1 * (sim.agents[qb].a(Attr::ArmStrength) - 60.0);
            let d = to - me;
            for (k, far) in [20.0, 25.0, 30.0, 35.0].iter().enumerate() {
                if d.len() > *far {
                    away_count(4 + k);
                }
            }
            if d.len() > carry {
                to = me + d.norm().scale(carry);
            }
        }
        let short = outside && to.x < los;
        let lost = !outside && {
            let sense = 0.5 * pro(sim.agents[qb].a(Attr::Decisions)) + 0.5 * pro(aw);
            let typical = 0.5 * pro(ts(Attr::Decisions)) + 0.5 * pro(ts(Attr::FootballIq));
            let any = ps.reads.iter().any(|&r| sim.agents[r].up(t));
            !any || sim.rng.chance(GROUND_POCKET * clamp(1.0 - 0.02 * (sense - typical), 0.4, 1.8))
        };
        away_count(if outside { 1 } else { 0 });
        if flick {
            away_count(2);
        }
        if short {
            away_count(3);
        }
        if lost {
            away_count(8);
        }
        // A drill has no flag for it: nobody is rushing him.
        if s.drill == Drill::Team
            && (short || lost)
            && sim.rng.chance(clamp(GROUND_SEEN * sim.crew.pass_interference, 0.0, 1.0))
        {
            away_count(9);
            let (id, at) = (sim.agents[qb].id, me.x);
            sim.notes.fouls.push(Foul { kind: FoulKind::IntentionalGrounding, side: 0, player: id, at });
        }
        ps.thrown = Some(t);
        sim.ball = Ball::Air { from: me, to, release: t, arrive: t + 0.9, target: None, height: 3.0 };
        return Some((to, qb, 0.0, 0.0, 0.0));
    }
    None
}

/// The passer's drop (the rush's timing lane, 2026-12-29; every size
/// proposed, not confirmed; real NFL dropbacks from the player tracking of
/// 2022's first nine weeks). How deep he goes, yards behind the line, under
/// center and from the shotgun: real passers stand 7.6 and 8.3 yards deep
/// 2.5 seconds after the snap whatever the concept. It was 4 to 8 by the
/// concept, reached at a sprint by 0.7 s, and he drifted back up at the rush.
const DROP_DEPTH: (f64, f64) = (7.2, 8.2);
/// He takes the snap and gets set to go for this long, seconds, then
/// backpedals at this pace, yards a second, under center and from the gun.
const DROP_FROM: (f64, f64) = (0.3, 0.6);
const BACKPEDAL: (f64, f64) = (3.6, 2.35);
/// Off a play fake he goes from the mesh at this pace.
const BACKPEDAL_FAKE: f64 = 3.4;

/// His drop: he stands until the ball is in his hands, then backpedals to
/// his depth and eases into it.
fn drop_back(sim: &mut Sim, ps: &Pass, qb: usize, s: &Snap) {
    let uc = s.call.formation.backfield == Backfield::UnderCenter;
    let from = if ps.fake.is_some() {
        0.0
    } else if uc {
        DROP_FROM.0
    } else {
        DROP_FROM.1
    };
    if sim.t < from {
        sim.steer(qb, V2::default());
        return;
    }
    let pace = if ps.fake.is_some() {
        BACKPEDAL_FAKE
    } else if uc {
        BACKPEDAL.0
    } else {
        BACKPEDAL.1
    };
    let d = ps.drop_to - sim.agents[qb].pos;
    let v = pace.min(d.len() * 2.2);
    sim.steer(qb, d.norm().scale(v));
}

/// Open grass for the run (lane D2): at his top speed he gets
/// `GRASS_AHEAD` yards downfield of where he is before any defender can get
/// within a yard of the spot at his, one on a block `GRASS_SHED` later.
fn run_on(sim: &Sim, qb: usize) -> bool {
    let t = sim.t;
    let me = sim.agents[qb].pos;
    let spot = v2((me.x + GRASS_AHEAD).min(end_line() - 1.0), me.y);
    let mine = spot.dist(me) / sim.agents[qb].vmax.max(1.0);
    !(0..sim.agents.len()).any(|d| {
        let a = &sim.agents[d];
        if a.side != 1 || !a.up(t) {
            return false;
        }
        let shed = if a.engaged.is_some() { GRASS_SHED } else { 0.0 };
        shed + (a.pos.dist(spot) - 1.0).max(0.0) / a.vmax.max(1.0) < mine
    })
}

/// Near the goal he already has a field goal, so he gives a covered play up
/// sooner: `POINTS_SAFE` on the log-odds at the 5 and `POINTS_AWAY` more tries a
/// tick with the rush on him, none of either from the 25 out (`near_points`; the
/// red zone throws lane, 2026-12-31). NFL passers throw away 7.7% of their throws
/// inside the 10 and 3.7% outside the 20, 4.0% and 1.8% from the pocket (FTN
/// 2022-25, `data/real-world/goal_passing.json`); FBS throws with no target rise
/// by a third to a half. Proposed, not confirmed.
const POINTS_SAFE: f64 = 1.5;
const POINTS_AWAY: f64 = 1.0;

fn near_points(los: f64) -> f64 {
    clamp((25.0 - (goal() - los)) / 20.0, 0.0, 1.0)
}

/// The chance he throws it away rather than throw to a covered man (minor
/// bug 138): `GIVE_UP` at sense 75 (Decisions and Football IQ on the
/// passer's scale, his level's typical starter's), moved on the log-odds
/// `GIVE_UP_DECIDE` and `GIVE_UP_IQ` a 10 points of his own over that
/// starter's (minor bug 283).
fn give_up_chance(sim: &Sim, qb: usize) -> f64 {
    let ts = |a: Attr| sim.typical_passer(a);
    let sense = 0.5 * pro(ts(Attr::Decisions)) + 0.5 * pro(ts(Attr::FootballIq));
    let p0 = clamp(GIVE_UP + 0.015 * (sense - 75.0), 0.05, 0.95);
    let lg = (p0 / (1.0 - p0)).same_ln()
        + GIVE_UP_DECIDE * (sim.agents[qb].a(Attr::Decisions) - ts(Attr::Decisions)) / 10.0
        + GIVE_UP_IQ * (sim.agents[qb].a(Attr::FootballIq) - ts(Attr::FootballIq)) / 10.0
        + POINTS_SAFE * near_points(sim.los);
    1.0 / (1.0 + (-lg).same_exp())
}

/// A free defender within three yards on that side of the quarterback (a
/// way out is a side with none): rushers locked on blockers are what he
/// slides around (it used to need an empty box straight ahead, which a
/// pocket never has: scrambles ran at a tenth of the real 4.9%).
fn free_near(sim: &Sim, me: V2, side: f64) -> bool {
    let t = sim.t;
    (0..sim.agents.len()).any(|d| {
        let a = &sim.agents[d];
        // Rushes upfield or keeps contain (tendencies): an edge on the
        // wide arc often runs past the quarterback's depth and can't
        // stop him stepping up and out; a contain man shuts his side
        // from a yard further off (proposed, not confirmed).
        let up =
            if matches!(a.job, Job::Rush { contain, .. } if contain != 0.0) { sim.lean(d, Tend::Upfield) } else { 0.0 };
        let overran = up > 0.0 && play_draw(sim, d, 3) < 0.6 * up;
        let range = 3.0 + (-up).max(0.0) * 0.8;
        a.side == 1
            && a.up(t)
            && a.engaged.is_none()
            && !overran
            && a.pos.dist(me) < range
            && (a.pos.y - me.y) * side > -0.5
    })
}

/// The ball's speed out of his hand, yards a second, from his Arm
/// Strength: the real throw speed map (`docs/research/throw-speed.md`), a
/// straight line through the elite high school senior's 43.4 mph at 54 and
/// the NFL passer's 54.3 mph at 79, so 2.3 points a mph and a 99 about 63
/// mph (the combine's record is 62). It was 16.5 + 0.13 a point, 6.6 mph
/// across those 25 points where the real step is 11, so the NFL end was
/// right and an elite high school arm threw about 5 mph too fast.
const BALL_MPH_AT_54: f64 = 43.4;
const BALL_POINTS_A_MPH: f64 = 2.3;
const MPH_A_YARD_A_SECOND: f64 = 2.045;
/// Gravity, yards a second squared. A ball `d` yards from the passer
/// needs at least the square root of gravity times `d` out of his hand
/// (the throw at 45 degrees with no air), so a ball reaches every spot he
/// is let throw to (the high school passing depth lane, 2026-12-21): on
/// the map the typical high school starter's 36.8 mph carries 30 yards at
/// most, where his range is 42 (25 + 0.45 a point of arm, `window`) and his
/// longest throw 52 (`longest_throw`).
/// Every throw the map's speed can carry keeps it, so only his long balls
/// come out faster: past 30 yards from him in high school, 49 at FBS and
/// 74 in the NFL (proposed, not confirmed).
const GRAVITY_YARDS: f64 = 9.81 / 0.9144;

/// A deep ball is dropped over the coverage, not driven on a line: from
/// `ARC_FROM` yards from him, fully by `ARC_FULL`, he throws it no flatter
/// than `DEEP_ARC` degrees, so an arm that could drive it takes speed off
/// it (43 yards at 50 mph, not the 58 a typical NFL starter's arm has; NFL
/// passers throw 45 to 50 mph over a game and 54 to 58 at best,
/// `docs/research/throw-speed.md`). A weaker arm needs the arc to get it
/// there at all, so college balls barely change and high school's not at all. Every
/// NFL deep ball used to come out at his best speed, about 20 degrees up,
/// and was there before the coverage could close (the NFL scoring lane,
/// 2026-12-25; proposed, not confirmed).
const DEEP_ARC: f64 = 25.0;
const ARC_FROM: f64 = 25.0;
const ARC_FULL: f64 = 35.0;

/// How much longer than the map's straight line a throw is in the air: a
/// short ball is thrown softer, up to `SOFT_HANG` seconds of it from 20 yards
/// down to 5, and a long one climbs and falls, `LONG_HANG` of its pace a yard
/// past `LONG_FROM`. Sized on 8,204 real throws (NFL tracking 2022,
/// `data/real-world/ball_flight.json`): 0.52 seconds at 5 to 10 yards, 0.79 at
/// 15 to 20, 1.27 at 25 to 30, 1.9 at 35 to 40, 2.8 at 50 to 60, and the same
/// at the same distance on every route. Proposed, not confirmed.
const SOFT_HANG: f64 = 0.1;
const LONG_HANG: f64 = 0.0085;
const LONG_FROM: f64 = 24.0;

/// Seconds from his hand to the receiver, `dist` yards away. The throwing
/// motion comes before it (`motion_len`: the ball leaves at its end). It was
/// in here as well, 0.28 seconds on every throw, so the ball hung a quarter
/// second too long and every defender got a yard and a half more to close on
/// it: 18% of the NFL's throws came down with a man within 0.75 yards of the
/// receiver, real 8.5%.
fn ball_flight(arm: f64, dist: f64) -> f64 {
    let soft = SOFT_HANG * clamp((20.0 - dist) / 15.0, 0.0, 1.0);
    soft + dist / (ball_speed(arm, dist) * (1.0 - LONG_HANG * (dist - LONG_FROM).max(0.0)))
}

pub(crate) fn ball_speed(arm: f64, dist: f64) -> f64 {
    let map = (BALL_MPH_AT_54 + (arm - 54.0) / BALL_POINTS_A_MPH) / MPH_A_YARD_A_SECOND;
    let map = map.max((GRAVITY_YARDS * dist).sqrt());
    if dist <= ARC_FROM {
        return map;
    }
    let arc = (GRAVITY_YARDS * dist / (2.0 * DEEP_ARC).to_radians().same_sin()).sqrt();
    let share = ((dist - ARC_FROM) / (ARC_FULL - ARC_FROM)).min(1.0);
    map + share * (arc - map).min(0.0)
}

/// Whether the passer sees that a second man goes with a receiver: on
/// `SEE_SECOND` of the snaps for his level's typical starter, more for a
/// better reader of the field. The second man is not in the picture he read
/// before the snap, so a passer who misses him throws at the corner's
/// leverage and the help makes the play: throws at a doubled man are worth
/// less and picked more, not only thrown less (real NFL throws to a
/// receiver with help over him in man, 2-man against Cover 1: 3.8 picks of
/// 100 against 2.2, worth 0.10 less).
fn sees_second(sim: &mut Sim, roles: &[Option<ORole>], call: &OffCall) -> bool {
    let Some(qb) = roles.iter().position(|r| *r == Some(ORole::QB)).filter(|_| call.kind.is_pass()) else {
        return true;
    };
    let read = field_read(&sim.agents[qb]) - typical_field_read(sim);
    let p = clamp(SEE_SECOND + SEE_SECOND_READ * read / 10.0, 0.05, 0.95);
    sim.rng.chance(p)
}

const SEE_SECOND: f64 = 0.2;
const SEE_SECOND_READ: f64 = 0.1;

/// How open a receiver will be when the ball gets there: the gap the
/// nearest defender can't close in the time the ball is in the air, and
/// any defender sitting in the throwing lane.
fn window(sim: &Sim, qb: usize, r: usize) -> (f64, V2, f64) {
    let (w, p, flight, _) = window_by(sim, qb, r);
    (w, p, flight)
}

/// `window`, and the defender whose closing sets it (none when the man in
/// the throwing lane or the passer's range does).
fn window_by(sim: &Sim, qb: usize, r: usize) -> (f64, V2, f64, Option<usize>) {
    let q = sim.agents[qb].pos;
    let ra = &sim.agents[r];
    let power = sim.agents[qb].a(Attr::ArmStrength);
    let mut p = ra.pos;
    let mut flight = 0.0;
    // The look-ahead's spots go in this thread's buffer from the last call
    // (`PREDICT_SPOTS`), emptied first: only its room is reused.
    let mut ahead = Predict::new(sim, r, q, PREDICT_SPOTS.take());
    let loft = match (sim.screen == Some(r), sim.convoy == Some(r)) {
        (true, _) => SCREEN_LOFT.0,
        (_, true) => SCREEN_LOFT.1,
        _ => 0.0,
    };
    for _ in 0..3 {
        let dist = q.dist(p);
        flight = ball_flight(power, dist) + loft;
        p = ahead.at(flight);
    }
    PREDICT_SPOTS.set(ahead.spots);
    let mut w = f64::INFINITY;
    let (mut by, mut by_gap) = (None, f64::INFINITY);
    let hidden = sim.doubled.filter(|x| !x.seen);
    // How far his read of the field trails his level's typical starter's,
    // in tens of points (minor bug 283): a poor reader doesn't see the man
    // sitting in his lane or the defender reading his eyes, so the window
    // looks bigger to him than it is; a good one sees it smaller than the
    // typical man would and only throws what is there.
    let misread = (typical_field_read(sim) - field_read(&sim.agents[qb])) / 10.0;
    for d in 0..sim.agents.len() {
        let a = &sim.agents[d];
        if a.side != 1 || !a.up(sim.t) || matches!(a.job, Job::Rush { .. }) {
            continue;
        }
        // A man defender already running with him needs no reaction time.
        let on_him = matches!(a.job, Job::Man { target, .. } if target == r);
        // The second man on him he never saw (`sees_second`): he takes him
        // to be where the coverage usually has him.
        let from = hidden.filter(|x| x.man == r && x.help == d).map_or(V2::default(), |x| x.from);
        let at = a.pos + from;
        let watching = !on_him && sim.sees(d, q);
        // Underneath, between him and the spot near the throw's line and
        // reading his eyes: the man who picks it.
        let lurking = || {
            let seg = p - q;
            let k = (at - q).dot(seg) / seg.dot(seg).max(1e-6);
            (0.15..1.0).contains(&k) && (q + seg.scale(k)).dist(at) < LURK_NEAR
        };
        let typ = typical_break(sim, d);
        // He turns first for a ball over his head (`turn_back`).
        let turn = if on_him { 0.0 } else { turn_back(sim, d, p) };
        let (react, pace) = if on_him {
            (0.0, 1.0)
        } else if watching && misread < 0.0 && !lurking() {
            // A better reader sees his break as it is (`READ_SHARP`), a deep
            // man's read of him too (`ball_break`), even one who breaks
            // before the ball is out.
            let sharp = (-10.0 * misread / READ_SHARP).min(1.0);
            (typ + (ball_break(sim, qb, d, r) - typ) * sharp + turn, 0.95)
        } else {
            ((typ + if watching { MISREAD_EYES * misread } else { 0.0 }).max(0.0) + turn, 0.95)
        };
        // How far he can get there: he reacts, then speeds up from what
        // he is doing now (a man running away has to stop first).
        // While he reacts he keeps moving as he was: a deep defender
        // already running with the route loses no ground to it.
        let tau = (flight - react).max(0.0);
        let dist = at.dist(p);
        // The most he can close is top speed all the way: `close` below is
        // never more (his speed toward the spot is at most his top speed,
        // the sprint curve only takes away, and each step rounds the same
        // way). When even that leaves him farther off than the room already
        // found, or than the 8 yards the window is capped at, his gap can't
        // change the answer, and his reach (its exponential) isn't worked
        // out: the window is the same number (world speed lane). The bound
        // needs a ball in the air at least as long as he takes to react and
        // a top speed his slowest drift (-2) can't beat, as in every play: a
        // negative or NaN flight, a top speed under -2 and a NaN bound all
        // fail the test, and he is worked out.
        let (vmax, sprint) = read_pace(sim, d);
        let most = vmax * (flight - tau) + pace * (vmax * tau).max(0.0);
        let far = flight - tau >= 0.0 && vmax >= -2.0 && dist - most > w.min(8.0);
        if !far {
            let v0 = clamp(a.vel.dot((p - at).norm()), -2.0, vmax);
            let drift = v0 * (flight - tau).max(0.0);
            let close =
                drift + pace * (vmax * tau - (vmax - v0) * sprint * (1.0 - (-tau / sprint).same_exp())).max(0.0);
            let gap = dist - close;
            if gap < by_gap {
                (by, by_gap) = (Some(d), gap);
            }
            w = w.min(gap);
        }
        // In the lane: a defender between the quarterback and the spot.
        let seg = p - q;
        let k = clamp((at - q).dot(seg) / seg.dot(seg).max(1e-6), 0.0, 1.0);
        let lane = if k > 0.3 && k < 0.95 { (q + seg.scale(k)).dist(at) - 0.4 - 0.8 * k } else { f64::INFINITY };
        // A taller linebacker in the lane takes more of it (bug 309: real
        // quarterbacks throw at taller linebackers less, -0.14 pts of
        // targets a snap an inch at the same draft slot).
        let lane = if a.label == "LB" && lane.is_finite() {
            let g = sim.player(d);
            lane - 0.3 * (g.height - super::synthetic::typical_body(sim.level, g.position).0)
        } else {
            lane
        };
        // A poor reader misses part of the man in his lane; a better one
        // sees the lane as it is (`READ_SHARP`).
        w = w.min(lane + 0.6 + MISREAD_LANE * misread.max(0.0));
    }
    // He knows his arm: a spot past his range is never open to him.
    if q.dist(p) > 25.0 + 0.45 * power {
        w = w.min(-3.0);
    }
    (w.min(8.0), p, flight, if w < by_gap { None } else { by })
}

/// How far the defender who sets a deep window (`window_by`) is over the
/// top of the receiver with his eyes on the passer, 0 to 1: nothing unless
/// he sees the passer, all of it `HELP_OVER` yards deeper than the man he
/// would close on, so the ball comes down in front of him, in his view.
/// Such a man is help over the top (a half safety, a deep third sitting on
/// the route), not a man in a race the receiver can win.
fn help_over(sim: &Sim, qb: usize, r: usize, d: usize) -> f64 {
    if !sim.sees(d, sim.agents[qb].pos) {
        return 0.0;
    }
    clamp((sim.agents[d].pos.x - sim.agents[r].pos.x) * sim.goal / HELP_OVER, 0.0, 1.0)
}

/// The top speed and sprint time a passer reads a defender at in his
/// window (`window`): the typical starter's at his position and level, as
/// tired as he is. He sees where the man is, his leverage and how he is
/// moving now, not how fast this corner can still close once the ball is
/// up, so a defender's own speed shows at the catch point (`catch_point`),
/// not in the throws he takes away. Real passers throw at faster corners as
/// often as at slower ones (+0.0025 targets a dropback a 0.1 s of forty
/// faster, 95% -0.0019 to +0.0068; nflverse 2018-25 participation,
/// `data/real-world/cb_speed.json`), deeper and with less after the catch;
/// reading his true closing speed, the engine's passers threw 9% less at a
/// corner 0.2 s faster and 22% less deep (the corner speed lane,
/// 2026-12-21; proposed, not confirmed).
fn read_pace(sim: &Sim, d: usize) -> (f64, f64) {
    let a = &sim.agents[d];
    let pos = sim.player(d).position;
    let ts = |x: Attr| super::synthetic::typical_starter(sim.level, pos, x);
    let weight = super::synthetic::typical_body(sim.level, pos).1;
    let forty =
        5.56 - 0.0124 * (0.75 * ts(Attr::Speed) + 0.25 * ts(Attr::Acceleration)) + crate::body::forty_weight(weight);
    let tau = crate::body::sprint_tau(ts(Attr::Acceleration), weight, 0.0, forty);
    (FIELD_PACE * crate::body::top_speed(forty, tau) * (1.0 - 0.08 * a.tired), tau * (1.0 + 0.1 * a.tired))
}

/// His highest reach at the catch point, inches off the ground (D1): his
/// standing reach (shoulder height plus arm length, the shoulder raised)
/// plus the jump he has left. His vertical is the combine's read of his
/// jumping and burst for his weight; running full speed costs about a third
/// of it (he can't gather), and a man who can't see the ball can't time it.
/// Highpointer adds the timing at the top (five jumping points).
pub(crate) fn high_reach(sim: &Sim, i: usize, sees_ball: bool) -> f64 {
    let gp = sim.player(i);
    let a = &sim.agents[i];
    let standing = 0.82 * gp.height + gp.arm + 4.0;
    let burst = a.a(Attr::Jumping).max(0.95 * a.a(Attr::Acceleration));
    let vert = (20.9 + 0.182 * (burst + gp.links.edge(&[Link::Highpointer])) - 0.035 * (gp.weight - 220.0)).max(8.0);
    let pace = clamp(a.vel.len() / a.vmax0.max(a.vmax).max(1.0), 0.0, 1.0);
    standing + vert * (1.0 - 0.35 * pace * pace) * if sees_ball { 1.0 } else { 0.6 }
}

/// A size mismatch the quarterback sees (D2): his covered receiver is
/// still open up high, for a jump ball or a back-shoulder throw, when he
/// reaches clearly higher than the man on him. Only on the throws a ball
/// can be put up on: down the field on vertical and breaking routes, and
/// anything but the flat in the red zone. It counts as extra room, about
/// 0.07 of a yard per inch of reach past two, for a quarterback who reads
/// it (football IQ and decisions) and trusts his man's hands (contested
/// catches). Returns the yards of room it is worth to him.
fn size_window(sim: &Sim, qb: usize, r: usize, p: V2, w: f64, s: &Snap) -> f64 {
    if !(-2.5..1.6).contains(&w) {
        return 0.0;
    }
    let Job::Route { name, .. } = sim.agents[r].job else { return 0.0 };
    let depth = (p.x - s.los) * sim.goal;
    let red_zone = s.los + depth >= 88.0;
    let vertical = matches!(name, "go" | "fade" | "seam" | "post" | "corner" | "wheel" | "comeback" | "out" | "dig");
    let short_stuff = matches!(name, "flat" | "swing" | "check-release" | "screen" | "bubble" | "drag");
    if short_stuff || !(vertical && depth >= 8.0 || red_zone && depth >= 2.0) {
        return 0.0;
    }
    // The man on him: the nearest defender to the spot.
    let Some(d) = (0..sim.agents.len())
        .filter(|&d| sim.agents[d].side == 1 && sim.agents[d].up(sim.t))
        .min_by(|&a, &b| sim.agents[a].pos.dist(p).same_cmp(&sim.agents[b].pos.dist(p)))
    else {
        return 0.0;
    };
    if sim.agents[d].pos.dist(p) > 3.0 {
        return 0.0;
    }
    // A trailing defender with his back to the throw can't time his jump:
    // the back-shoulder throw.
    let sees = sim.agents[d].face.dot((sim.agents[qb].pos - sim.agents[d].pos).norm()) > 0.0;
    let adv = high_reach(sim, r, true) - high_reach(sim, d, sees);
    if adv <= 2.0 {
        return 0.0;
    }
    let q = &sim.agents[qb];
    let sense = clamp(0.6 + 0.01 * (0.5 * q.a(Attr::FootballIq) + 0.5 * q.a(Attr::Decisions) - 50.0), 0.4, 1.2);
    let hands = clamp(0.6 + sim.agents[r].a(Attr::ContestedCatch) / 150.0, 0.6, 1.3);
    (0.07 * (adv - 2.0)).min(1.2) * sense * hands
}

thread_local! {
    /// `Predict`'s spots, kept on this thread between `window` calls and
    /// emptied at each one: only the room is reused.
    static PREDICT_SPOTS: std::cell::Cell<Vec<V2>> = const { std::cell::Cell::new(Vec::new()) };
}

/// Where a receiver will be: the quarterback knows his route and how his
/// man runs it, so he plays the route forward with the receiver's own
/// speed, acceleration and cutting. The route is played forward once and
/// kept, so asking for several flight times costs one run.
struct Predict<'s> {
    sim: &'s Sim<'s>,
    r: usize,
    /// The receiver as he moves along the route (his job is not copied).
    a: Agent,
    next: usize,
    /// He has settled in his spot: he stays where he is.
    stopped: bool,
    /// When he sees the ball is up and runs for it (`opens_up`), seconds from
    /// now: the passer leads him to where he will be.
    up: f64,
    /// Where he is after each tick, from now (index 0).
    spots: Vec<V2>,
}

impl<'s> Predict<'s> {
    /// `spots` is a buffer to reuse: it is emptied, then holds his spot
    /// now, as `vec![a.pos]` did.
    fn new(sim: &'s Sim<'s>, r: usize, q: V2, mut spots: Vec<V2>) -> Predict<'s> {
        let src = &sim.agents[r];
        let next = if let Job::Route { next, .. } = &src.job { *next } else { 0 };
        let a = src.without_job();
        spots.clear();
        spots.push(a.pos);
        Predict { sim, r, next, stopped: false, up: ball_look(sim, r, q), spots, a }
    }

    fn at(&mut self, dt: f64) -> V2 {
        let Job::Route { pts, settle, .. } = &self.sim.agents[self.r].job else {
            let a = &self.sim.agents[self.r];
            let p = a.pos + a.vel.scale(dt);
            return v2(p.x.min(end_line() - 1.0), clamp(p.y, 1.5, width() - 1.5));
        };
        let steps = (dt / DT).round() as usize;
        let rr_typ = super::synthetic::typical(self.sim.level, self.sim.player(self.r).position, Attr::RouteRunning);
        while self.spots.len() <= steps {
            let open = self.spots.len() as f64 * DT > self.up;
            if !self.stopped {
                let a = &mut self.a;
                if self.next < pts.len() {
                    let broke = self.next > 0;
                    let (target, speed, done, dist) = route_step(a, pts, self.next, *settle, || rr_typ);
                    if done {
                        self.next += 1;
                    }
                    let open = open && !*settle && self.next + 1 >= pts.len();
                    let speed = if open { speed.max(FIELD_PACE * a.vmax) } else { speed };
                    let want = inside_lines(a, toward(a.pos, target, dist).scale(speed), 1.0);
                    run_pace(a, want, broke || open);
                    a.pos = a.pos + a.vel.scale(DT);
                } else if walled(pts) {
                    // He holds at the back of the end zone (`run_route`).
                    let last = pts[pts.len() - 1];
                    let d = v2(last.x, clamp(last.y, 2.5, width() - 2.5)) - a.pos;
                    let speed = (a.vmax * 0.5).min(d.len() * 2.2);
                    a.steer(d.norm().scale(speed));
                    a.pos = a.pos + a.vel.scale(DT);
                } else if *settle {
                    self.stopped = true;
                } else {
                    let v = a.vel;
                    let dir = if v.len() > 0.5 { v.norm() } else { v2(1.0, 0.0) };
                    let me = a.pos;
                    let dir = if me.y < 4.0 && dir.y < 0.0 || me.y > width() - 4.0 && dir.y > 0.0 {
                        v2(1.0, 0.0)
                    } else {
                        dir
                    };
                    let speed = if open { FIELD_PACE * a.vmax } else { route_pace(a) };
                    let want = inside_lines(a, dir.scale(speed), 1.0);
                    run_pace(a, want, pts.len() > 1 || open);
                    a.pos = a.pos + a.vel.scale(DT);
                }
            }
            self.spots.push(self.a.pos);
        }
        let p = self.spots[steps];
        v2(p.x.min(end_line() - 1.0), clamp(p.y, 1.5, width() - 1.5))
    }
}

/// The throw: ball speed from arm strength, error from accuracy, distance,
/// pressure, throwing on the move and the wind (topic 1).
#[allow(clippy::too_many_arguments)]
fn throw(
    sim: &mut Sim,
    ps: &mut Pass,
    qb: usize,
    r: usize,
    p: V2,
    flight: f64,
    pressure: f64,
    s: &Snap,
) -> (V2, usize, f64, f64, f64) {
    let t = sim.t;
    let q = sim.agents[qb].pos;
    let power = sim.agents[qb].a(Attr::ArmStrength);
    let dist = q.dist(p);
    // Placement by air yards to the aim point, blended between the bands
    // (short to 10, medium 10-19, deep 20 and out) so there is no cliff.
    let air = ((p.x - q.x) * sim.goal).max(0.0);
    let mut acc = pass_accuracy(&sim.agents[qb], air);
    // Touch: over the linebacker and under the safety. On a medium throw
    // with a defender under its path, touch takes up to a 0.3 share of the
    // placement (proposed, not confirmed).
    let mid = clamp((air - 5.0) / 10.0, 0.0, 1.0) - clamp((air - 15.0) / 10.0, 0.0, 1.0);
    if mid > 0.0 && dist > 1.0 {
        let line = (p - q).norm();
        let under = (0..sim.agents.len()).any(|d| {
            let rel = sim.agents[d].pos - q;
            let k = rel.dot(line) / dist;
            sim.agents[d].side == 1 && (0.25..0.75).contains(&k) && rel.dot(line.perp()).abs() < 1.5
        });
        if under {
            acc += 0.3 * mid * (sim.agents[qb].a(Attr::Touch) - acc);
        }
    }
    // The back-shoulder throw (individual practice): on a covered throw
    // near the sideline he puts it where only his man can turn for it, as
    // if his touch were the tool better (touch's share of placement there
    // is a third).
    if air > 8.0 && (p.y < 9.0 || p.y > width() - 9.0) {
        let covered = (0..sim.agents.len()).any(|d| sim.agents[d].side == 1 && sim.agents[d].pos.dist(p) < 2.0);
        if covered {
            acc += 0.35 * sim.craft_at(qb, crate::craft::Craft::BackShoulder);
        }
    }
    // A ball he can't reach falls short.
    let range = 25.0 + 0.45 * power;
    let mut target = p;
    if dist > range {
        target = q + (p - q).norm().scale(range);
    }
    // Good passers put it where only their man can get it.
    if let Some(d) = (0..sim.agents.len())
        .filter(|&d| sim.agents[d].side == 1)
        .min_by(|&a, &b| sim.agents[a].pos.dist(p).same_cmp(&sim.agents[b].pos.dist(p)))
    {
        let away = (p - sim.agents[d].pos).norm();
        // With a defender close, he puts it on the side away from him as
        // well as he reads the leverage (minor bug 283: his read of the
        // field about his level's typical starter, `PLACE_READ` yards a 10
        // points, fading out by `PLACE_NEAR` yards; a ball to an open man
        // goes where it always did).
        let read = (field_read(&sim.agents[qb]) - typical_field_read(sim)) / 10.0;
        let near = clamp(1.0 - sim.agents[d].pos.dist(p) / PLACE_NEAR, 0.0, 1.0);
        target = target + away.scale((0.45 * acc / 100.0 + PLACE_READ * read * near).max(0.0));
    }
    // He leaves his man room to catch it in bounds (aim points stay a yard
    // and a half inside the lines; they used to sit on them, and a third of
    // wide-open quick outs sailed out of bounds).
    target.y = clamp(target.y, 1.5, width() - 1.5);
    let moving = sim.agents[qb].vel.len() > 3.0;
    ps.moving = moving;
    let poise = sim.agents[qb].a(Attr::Composure);
    // Error grows gently as accuracy falls: real completion rates drop only a
    // few points from the NFL to college and high school, where receivers
    // and coverage are just as far behind (proposed, not confirmed).
    let down = ((target.x - q.x) * sim.goal).max(0.0);
    // A rusher closing on him as the ball comes out can't pull up: a hit on
    // the quarterback, and roughing the passer when it lands well after
    // the release or high (real NFL: roughing about 0.15 a team game;
    // proposed, not confirmed). It used to take a man within 1.6 yards, and
    // the throw is never let go with one that close, so it never came. A
    // rusher still on his block hits him too when he is winning it and
    // within `HIT_REACH` of him, with a long-armed edge's stab (four-man
    // rush lane D1): only free men could, so a pocket closed by men on
    // their blocks never touched him.
    // On a back screen the rushers come free by design (`SCREEN_HIT`).
    let window = if ps.concept.drop == Drop::Screen { SCREEN_HIT } else { HIT_WINDOW };
    let late = (0..sim.agents.len())
        .filter(|&d| {
            let a = &sim.agents[d];
            a.side == 1 && a.up(t) && a.engaged.is_none_or(|e| sim.eng[e].pass && sim.eng[e].w > 0.0)
        })
        .filter_map(|d| {
            let a = &sim.agents[d];
            let rel = q - a.pos;
            if a.engaged.is_some() {
                return (rel.len() < HIT_REACH + edge_arm_reach(sim, d)).then_some((d, 0.0));
            }
            let closing = a.vel.dot(rel.norm());
            let contact = (rel.len() - 0.8) / closing.max(0.1);
            (rel.len() < 4.5 && closing > 2.0 && contact < window).then_some((d, contact))
        })
        .min_by(|a, b| a.1.same_cmp(&b.1));
    let mut sd = aim_sd(acc, typical_accuracy(sim, air), air, dist);
    // Pressure in his face throws him off: completions under pressure ran
    // 53% in the NFL against 49% real, so the effect is about two thirds
    // stronger than it was (proposed, not confirmed).
    if pressure > 0.3 {
        // Throws off his back foot (individual practice): the miss under
        // pressure grows as if his poise were the flaw lower.
        let back = sim.craft_at(qb, crate::craft::Craft::BackFoot);
        sd *= 1.0 + 0.9 * pressure.min(1.5) * (1.35 - (poise + back) / 100.0);
    }
    // Hit as he throws (four-man rush lane D1): he can't step into it or
    // finish it, and the miss grows by `HIT_MISS`, less for a passer with
    // more poise than his level's typical starter. It was untouched: a
    // throw he was hit on was completed 73% of the time against 67% for
    // the rest (real four-man rushes from the pocket 47% against 71%,
    // nflverse 2023-25).
    let typ_poise = sim.typical_passer(Attr::Composure);
    let hit_poise = (HIT_POISE - (poise - typ_poise) / 100.0).max(0.1);
    if late.is_some() {
        sd *= 1.0 + HIT_MISS * hit_poise;
    }
    // On the move his Throw on the Move against his level's typical starter
    // (`MOVE_MISS`, `MOVE_SLOPE`).
    if moving {
        let typ = sim.typical_passer(Attr::ThrowOnMove);
        let d = (sim.agents[qb].a(Attr::ThrowOnMove) - typ) / 10.0;
        sd *= 1.0 + (MOVE_MISS - MOVE_MISS_POINT * typ).max(0.0) * (-MOVE_SLOPE * d).same_exp();
    }
    // Wind, a little more on the long ones (minor bug 144), growing with
    // the square of its speed (engine gaps item 30): a passer allows for a
    // breeze, not for a gale's gusts; in a gale he throws lower and harder,
    // so the miss levels off past `WIND_GALE`. Real dry outdoor games
    // (nflverse 2021-25) barely move to 10 mph and then fall: points a team
    // game 22.9 at 0-4 mph, 22.7 at 5-9, 21.6 at 10-14, 19.9 at 15-19;
    // yards an attempt 7.15 at 0-4, 6.50 at 15-19 and 6.69 at 20+ (18 games,
    // 23 mph on average). At an even 0.010 a mph, 17 mph cost 1.7 points
    // against 5 mph (real 2.8). Proposed, not confirmed.
    let w2 = s.cond.wind * s.cond.wind;
    let wind = WIND_MISS * w2 / (1.0 + w2 / (WIND_GALE * WIND_GALE)) * (1.0 + 0.01 * dist);
    sd *= 1.0 + wind;
    // A wet ball slips off his hand, more the farther it has to fly (item
    // 30): real rain games complete 5.9 points fewer throws of 20+ air
    // yards and 2.8 fewer under 10 (nflverse 2021-25, 60 games). It was a
    // flat 10%, and rain cost 1.7 points a team (real 3.4, 2.9 at the same
    // wind). Proposed, not confirmed.
    if s.cond.wet() > 0.0 {
        sd *= 1.0 + WET_THROW * dist * s.cond.wet();
    }
    sd *= 1.0 + 0.08 * s.cond.cold_unused;
    let consistency = sim.player(qb).traits.consistency;
    sd *= 1.15 - 0.015 * consistency;
    // Chemistry (X5): ball placement where his man expects it.
    sd *= 1.0 - 0.12 * (sim.player(r).chem - super::roster::TYPICAL_CHEM) as f64;
    // A covered man leaves him a small spot to hit (`TIGHT_MISS`).
    if !matches!(ps.concept.drop, Drop::Screen | Drop::Bubble) {
        let near = sim
            .agents
            .iter()
            .filter(|a| a.side == 1 && a.up(t) && !matches!(a.job, Job::Rush { .. }))
            .map(|a| a.pos.dist(sim.agents[r].pos))
            .fold(f64::INFINITY, f64::min);
        let tight = clamp((TIGHT_FROM - near) / (TIGHT_FROM - TIGHT_FULL), 0.0, 1.0);
        sd *= 1.0 + TIGHT_MISS * tight * (TIGHT_FLIGHT / dist.max(1.0)).min(1.0);
    }
    let along = (target - q).norm();
    let across = along.perp();
    // Depth is judged less well once the ball needs air under it: the miss
    // along the line grows from `DEEP_FROM` yards downfield and levels off
    // (`deep_judge`; a long throw across the field is not a deep ball). A
    // deep ball needs the arm too: past 20 yards of flight, fully from 30,
    // the ball his level's typical starter puts air under misses `AIR_MISS`
    // more along its line, and a stronger arm than his league's typical
    // starter's takes 1% of the miss a point off it, a weaker one adds it.
    // It was read against the typical NFL starter's arm at every level, who
    // had none of it because he drove the ball flat; he throws it with the
    // same arc now (`DEEP_ARC`), so it misses as a college starter's does.
    // Off-target NFL deep balls were too few: 26% of those 20 to 30 yards
    // past the line fell with nobody's hand on them, FTN charting 38% (the
    // NFL scoring lane, 2026-12-25; proposed, not confirmed).
    // A Hail Mary is thrown up to a spot among his men, not to one man on
    // the run, so its depth is no harder than its line (engine gaps item 15).
    let judge = if s.call.hail { 1.0 } else { deep_judge(down) };
    let arm = sim.typical_passer(Attr::ArmStrength);
    let ramp = clamp((dist - 20.0) / 10.0, 0.0, 1.0);
    let deep = judge * (1.0 + ramp * (AIR_MISS + 0.01 * (arm - power)).clamp(0.05, 0.9));
    let e1 = sd * deep * gauss(sim.rng);
    let e2 = sd * gauss(sim.rng);
    let mut to = target + along.scale(e1) + across.scale(e2);
    let mut arrive = t + flight;
    // The hit takes speed off the ball (`HIT_SHORT`, `HIT_HANG`, `HIT_ARM`):
    // it dies short of where he put it and hangs, harder hits and less
    // poise more.
    if let Some((d, _)) = late {
        let force = sim.hit_force(d, qb, 1.0) / (STRIP_SACK_FORCE * super::sim::hit_scale(sim.level, false));
        let force = if sim.agents[d].engaged.is_some() { force.max(HIT_ARM) } else { force };
        let short = (HIT_SHORT * force.min(2.0) * hit_poise / HIT_POISE).min(0.6);
        to = q + (to - q).scale(1.0 - short);
        // It hangs no longer than the speed left on it can keep it up, so a
        // long ball flutters down short instead of going up like a punt (a
        // hit on a 37-yard throw had it 30 yards high).
        let up = 2.0 * (1.0 - short) * ball_speed(power, dist) / GRAVITY_YARDS;
        arrive += (HIT_HANG * short * flight).min((up - flight).max(0.0));
    }
    // Batted at the line: the ball pops up off his hands and comes down a
    // yard or two past him. A screen is lofted over the rush.
    if !matches!(ps.concept.drop, Drop::Screen | Drop::Bubble)
        && let Some(d) = batter(sim, qb, along, dist)
    {
        ps.batted = Some((d, to));
        sim.notes.tend.hands_up = Some(sim.agents[d].id);
        BATTED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        to = sim.agents[d].pos + along.scale(1.0 + sim.rng.next());
        arrive = t + 0.5 + 0.4 * sim.rng.next();
    }
    if super::sim::TRACE.load(std::sync::atomic::Ordering::Relaxed) {
        let ra = &sim.agents[r];
        println!(
            "THROW t={t:.1} aim ({:.1},{:.1}) to ({:.1},{:.1}) rec ({:.1},{:.1}) vel ({:.1},{:.1}) vmax {:.1} flight {flight:.2} sd {sd:.2}",
            p.x, p.y, to.x, to.y, ra.pos.x, ra.pos.y, ra.vel.x, ra.vel.y, ra.vmax
        );
    }
    let band = if dist < 10.0 {
        0
    } else if dist < 20.0 {
        1
    } else {
        2
    };
    THROW_SD[2 * band].fetch_add((sd * 1000.0) as u64, std::sync::atomic::Ordering::Relaxed);
    THROW_SD[2 * band + 1].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    ps.thrown = Some(t);
    ps.target = Some(r);
    if !matches!(ps.concept.drop, Drop::Screen | Drop::Bubble) {
        qb_why(ps.why, s.dcall.coverage);
        read_thrown(sim, ps, r, (p.x - s.los) * sim.goal, s);
        note_look(sim, ps, Some(r));
    }
    let height = if ps.batted.is_some() { 4.0 } else { 2.0 + 0.08 * dist };
    // How high it arrives (D1): a jump ball is put up where only his man
    // reaches, just under his high point, and misses high or low with the
    // placement; a long ball comes down over his head; the rest come in at
    // the chest.
    ps.jump_ball = ps.jump_r == Some(r) && ps.batted.is_none();
    let rec_h = sim.player(r).height;
    ps.ball_h = if ps.jump_ball {
        high_reach(sim, r, true) - 4.0 + (2.0 + 6.0 * sd).min(9.0) * gauss(sim.rng)
    } else if down >= 20.0 && flight > 0.92 {
        0.95 * rec_h + 6.0
    } else {
        0.72 * rec_h
    };
    if !ps.jump_ball && ps.batted.is_none() && !matches!(ps.concept.drop, Drop::Screen | Drop::Bubble) {
        // A man between him and his receiver: he throws it over him, up where
        // only the receiver gets it (`OVER_TOP`; end zone throws lane).
        let over = man_in_front(sim, q, r);
        if over > 0.0 {
            let up = high_reach(sim, r, true) - OVER_TOP + (2.0 + OVER_MISS * sd).min(12.0) * gauss(sim.rng);
            ps.ball_h += over * (up - ps.ball_h);
        }
    }
    sim.ball = Ball::Air { from: q, to, release: t, arrive, target: Some(r), height };
    // The defense reacts to the throw (topic 2.1): those watching the
    // quarterback see it at once; a man with his back turned reacts when the
    // receiver's hands go up. Men who expect the ball to go to one receiver
    // break sooner on a throw to him and later on one to anybody else
    // (`repeat::expected`).
    let expects = s.tac.expects.map_or(0.0, |(p, sure)| {
        if sim.agents[r].p == p { super::repeat::EXPECT_SOONER * sure } else { -super::repeat::EXPECT_LATER * sure }
    });
    for d in 0..sim.agents.len() {
        if sim.agents[d].side != 1 {
            continue;
        }
        let pr = sim.agents[d].a(Attr::PlayRecognition);
        let base = 0.16 + 0.004 * (100.0 - pr) + 0.1 * sim.rng.next();
        let sees = sim.sees(d, q);
        sim.agents[d].saw_throw = sees;
        let cover = ball_cover(sim, d) + expects;
        // Coverage skill reads here too (minor bug 283): a better cover man
        // breaks on the ball sooner, `BALL_COVER` seconds a 10 points about
        // his level's typical starter at his position. A man defender with
        // his back turned feels the throw from his man's eyes and hands,
        // `MAN_FEEL` before they go up. A zone defender the target's route
        // turned breaks later (`zone_turn`).
        let man_feel = if matches!(sim.agents[d].job, Job::Man { .. }) { MAN_FEEL } else { 0.0 };
        sim.agents[d].ball_react = if sees {
            t + (base - cover + zone_turn(sim, d, r)).max(0.05)
        } else {
            (arrive - 0.45 - man_feel + 0.004 * (100.0 - pr) - cover).max(t + (base - cover).max(0.05))
        };
        // A man running down the field on his receiver's hip looks back when
        // the receiver does, and has the length of the flight to find the
        // ball over his shoulder (`HIP`).
        if !sees && has_him(sim, d, r) && on_his_hip(sim, d, r) {
            let look = t + 0.25 + 0.003 * (100.0 - sim.agents[r].a(Attr::BallTracking));
            sim.agents[d].ball_react = sim.agents[d].ball_react.min(look + (base - cover).max(0.05));
            sim.agents[d].saw_throw = true;
        }
        // A route jumper who guessed right broke before the ball was out;
        // one who guessed wrong turned the wrong way and finds it late.
        match sim.notes.tend.jump {
            Some((id, true)) if id == sim.agents[d].id => sim.agents[d].ball_react = t,
            Some((id, false)) if id == sim.agents[d].id => sim.agents[d].ball_react = arrive + 0.3,
            _ => {}
        }
        // A deep man watching the passer reads him too (scheme-fit item 13,
        // `passer_read`): he breaks sooner or later than his read of the
        // ball, at the release when his read beats it, or when he broke on
        // the throwing motion before the ball was out (`motion_break`) and
        // the ball went to the man the motion was for.
        if deep_zone(&sim.agents[d]) {
            let broke = sim.triggers.iter().find(|x| x.0 == d && x.1 == r).and_then(|x| x.3.map(|_| x.2));
            if let Some(at) = broke {
                sim.agents[d].ball_react = at;
                sim.agents[d].saw_throw = true;
            } else if sees {
                let lead = passer_read(sim, d);
                sim.agents[d].ball_react = t + ((base - cover + zone_turn(sim, d, r)).max(0.05) - lead).max(0.0);
            }
        }
        // Chasing a man at full speed he comes off him later for a ball to
        // somebody else (`LATE_OFF`).
        if let Job::Man { target, .. } = sim.agents[d].job
            && target != r
        {
            sim.agents[d].ball_react += LATE_OFF * (sim.agents[target].pace / EFFORT_ROUTE).max(0.0);
        }
        // A ball over his head he turns and runs for (`turn_back`), and where
        // any ball comes down he judges from its flight (`judged`).
        if sim.agents[d].ball_react > t && !has_him(sim, d, r) {
            sim.agents[d].ball_react += turn_back(sim, d, to);
        }
        sim.agents[d].in_phase = on_his_hip(sim, d, r);
        let miss = judge_miss(sim, d, r, q.dist(to));
        let (deep, wide) = (gauss(sim.rng), gauss(sim.rng));
        sim.agents[d].misjudge = along.scale(miss * deep) + across.scale(miss * JUDGE_ACROSS * wide);
    }
    // The receiver looks for it (`ball_look`).
    let aw = sim.agents[r].a(Attr::BallTracking);
    // He can't know where a long ball will come down until he has seen
    // some of its flight: until then he keeps running his route, then he
    // adjusts to it. Good hands and eyes read it sooner (proposed, not
    // confirmed).
    let skill = 0.5 * aw + 0.5 * sim.agents[r].a(Attr::Catching);
    let read = (flight - 0.32).max(0.0) * clamp(0.55 - 0.002 * (skill - 60.0), 0.4, 0.7);
    sim.agents[r].ball_react = t + ball_look(sim, r, q).max(read);
    if let Some((d, contact)) = late {
        ps.hit = true;
        let id = sim.agents[d].id;
        sim.notes.hits.push(id);
        // The hit on him as he throws, both men (engine gaps item 1).
        let force = sim.hit_force(d, qb, 1.0);
        sim.injury_check(qb, force, super::sim::PASSER_SHARE, Cause::Passer);
        sim.injury_check(d, force, super::sim::TACKLER_SHARE, Cause::Tackling);
        let disc = sim.trait20(d, Attr::Discipline);
        // The book's passer protection (EG5): the NFL flags more of the
        // same hits (`fouls::roughing_share`). Real NFL 0.190 flagged a
        // team game on scrimmage plays, FBS about 0.10 (it was 0.1 and
        // 0.015 at every level; proposed, not confirmed).
        let base = if contact > 0.4 { 0.082 } else { 0.0123 };
        if sim.rng.chance(
            base * (1.5 - disc / 20.0)
                * sim.crew.personal
                * super::fouls::roughing_share(sim.fouls)
                * sim.mood.flags[1],
        ) {
            sim.notes.fouls.push(Foul { kind: FoulKind::RoughingPasser, side: 1, player: id, at: q.x });
        }
    }
    (to, r, dist, flight, sd)
}

/// A lineman in the throwing lane who gets a hand on the ball at the line:
/// long arms, a jump and a read of the quarterback's eyes, against a tall
/// passer with a quick release. A high, long throw clears him more often.
/// Real NFL: about 1.5-2% of attempts are batted (proposed, not confirmed).
fn batter(sim: &mut Sim, qb: usize, along: V2, dist: f64) -> Option<usize> {
    let q = sim.agents[qb].pos;
    let t = sim.t;
    // Pocket frame (Dynamic Links): a big quarterback's high release, about
    // what five quick-release points save.
    // The passer's own height is left out (minor bug 277: real batted
    // balls don't move with it); his level's typical height keeps the
    // level's rate where it was (it read -6% an inch from 6'3).
    let tall = super::synthetic::typical_body(sim.level, Position::QB).0 - 75.0;
    let passer = clamp(
        1.0 - 0.06 * tall - 0.008 * (sim.agents[qb].a(Attr::QuickRelease) + sim.link(qb, &[Link::PocketFrame]) - 60.0),
        0.4,
        1.8,
    );
    // How flat it leaves his hand: a ball 8 yards away goes by the line at a
    // tall man's reach, and each 6 yards more puts it over two thirds of the
    // hands there. It fell by 3% a yard and never went under 0.3, so the line
    // batted 2.2 of 100 NFL throws 10 to 19 yards out and 1.5 of longer ones
    // (real 0.9 and 0.3, `data/real-world/catch_point.json`; proposed, not
    // confirmed).
    let arc = (BAT_ARC * (-(dist - 8.0) / BAT_FALL).same_exp()).min(1.6);
    for d in 0..sim.agents.len() {
        let a = &sim.agents[d];
        if a.side != 1 || !a.up(t) || !matches!(a.job, Job::Rush { .. }) {
            continue;
        }
        let rel = a.pos - q;
        let ahead = rel.dot(along);
        let off = rel.dot(along.perp()).abs();
        if !(1.0..8.0).contains(&ahead) || off > 1.0 {
            continue;
        }
        let gp = sim.player(d);
        let reach = clamp(
            1.0 + 0.015 * (a.a(Attr::Jumping) - 60.0)
                + 0.08 * (gp.arm - 33.5)
                + 0.06 * (gp.height - 75.0)
                + 0.01 * (a.a(Attr::Anticipation) - 60.0)
                + 0.015 * sim.link(d, &[Link::Length]),
            0.3,
            2.0,
        );
        // Gets his hands up (tendencies): he stops to get them in the lane.
        let hands = clamp(1.0 + 1.1 * sim.lean(d, Tend::HandsUp), 0.15, 2.4);
        let p = BAT * (1.0 - off) * reach * passer * arc * hands;
        if sim.rng.chance(p) {
            return Some(d);
        }
    }
    None
}

/// Feeding the best receiver (A9): the chance his first look goes to the
/// best receiver in the progression when he isn't already first, by how
/// much better he is (points of `receiving_read`). Sized on real targets by
/// rank (realism audit item 8, `data/real-world/receiver_shares.json`):
/// among a team's top five targets, real FBS teams give 32.5 / 23.8 / 18.3 /
/// 14.1 / 11.3% and NFL clubs 32.2 / 23.6 / 17.8 / 14.5 / 11.9%; at 0.1 +
/// 0.02 a point to 0.55 the world's FBS teams gave 30.0 / 24.4 / 20.1 /
/// 15.9 / 9.6 and its NFL clubs 30.4 / 24.5 / 19.6 / 15.6 / 9.8, at these
/// sizes 32.3 / 24.8 / 19.2 / 14.8 / 8.9 and 32.3 / 24.7 / 19.0 / 14.6 /
/// 9.4 (proposed, not confirmed).
const FEED_BASE: f64 = 0.25;
const FEED_PER_POINT: f64 = 0.03;
const FEED_MAX: f64 = 0.9;

/// The chance the staff puts a man who is `gap` points of `receiving_edge`
/// better than the one the depth chart has there in the place the play looks
/// at first (`first_look::seat_chance`, and the tight ends' places).
pub(crate) fn feed_chance(gap: f64) -> f64 {
    clamp(FEED_BASE + FEED_PER_POINT * gap, 0.0, FEED_MAX)
}

/// The chance the level's typical starting passer reads a cloud corner
/// before the snap (`reads_cloud`), and how much more a 10 points of his
/// field read over that starter's: the sizes of his read of a free blitzer
/// (`KNOW_HOT`, `KNOW_READ`). Proposed, not confirmed.
const KNOW_CLOUD: f64 = 0.85;
const KNOW_CLOUD_READ: f64 = 0.1;
/// A corner rolled up no deeper than this many yards shows the flat (Cover
/// 2's line up at 5; one who plays off lines up at 6.5).
const CLOUD_DEPTH: f64 = 5.75;
/// A route that finishes within this many yards of a sideline is the
/// corner's side of the field, outside the numbers.
const CLOUD_SIDE: f64 = 13.0;

/// The passer sees that a man's deep route outside (`DEEP_ROUTE`) runs over
/// a cloud corner: the widest corner on that side sits up in the flat, so
/// the ball would go to a half safety over the top watching him, with no
/// corner for his man to beat. A look at the best receiver or at the corner
/// the staff wants to attack is a matchup, one on one, and here there is
/// none, so he works the play's progression, as passers are taught against
/// a two-deep zone (the two-deep read lane, 2026-12-22). Real NFL passers
/// throw 13.1% of their targets on go routes against Cover 1 and 5.6%
/// against Cover 2 (`data/real-world/engine_targets.json`). The feed moved
/// a clear-out to his first look whatever the coverage: on the NFL test
/// league 5% of the throws against Cover 2 were deep balls to a go or a
/// corner route the play had as a late read or a decoy.
fn reads_cloud(sim: &mut Sim, off_n: usize, qb: usize, r: usize, los: f64) -> bool {
    let Job::Route { pts, .. } = &sim.agents[r].job else { return false };
    let Some(end) = pts.last() else { return false };
    if end.x - los < DEEP_ROUTE || end.y.min(width() - end.y) > CLOUD_SIDE {
        return false;
    }
    let side = if end.y > mid() { 1.0 } else { -1.0 };
    let wide = |d: usize| (sim.agents[d].pos.y - mid()) * side;
    let cloud = (off_n..sim.agents.len())
        .filter(|&d| sim.agents[d].label == "CB" && wide(d) > 0.0)
        .max_by(|&a, &b| wide(a).same_cmp(&wide(b)))
        .is_some_and(|d| {
            matches!(sim.agents[d].job, Job::Zone { deep: false, .. }) && sim.agents[d].pos.x - los <= CLOUD_DEPTH
        });
    if !cloud {
        return false;
    }
    let read = (field_read(&sim.agents[qb]) - typical_field_read(sim)) / 10.0;
    sim.rng.chance(clamp(KNOW_CLOUD + KNOW_CLOUD_READ * read, 0.4, 0.98))
}

/// The passer's look at a man one on one deep before the snap
/// (`one_on_one`): how often the level's typical starting passer takes an
/// even matchup, how much more a point the receiver's edge is over the
/// corner's Man Coverage, both about their level's typical starters, and how
/// much of it a 10 points of his field read are worth. Sized on real go
/// routes' share of the throws against Cover 1 (13%, `engine_targets.json`);
/// the last is `KNOW_CLOUD_READ`'s size. Proposed, not confirmed.
const ONE_ON_ONE: f64 = 0.35;
const ONE_ON_ONE_EDGE: f64 = 0.01;
const ONE_ON_ONE_READ: f64 = 0.1;
/// A corner lined up no deeper than this many yards is up on his man with
/// his back to the ball once he runs; one who plays off keeps the route in
/// front of him.
const UP_ON_HIM: f64 = 3.0;
/// A deep man whose spot is within this many yards across the field of where
/// the route finishes can get over the top of it: a post safety in the
/// middle can't reach the sideline, a half safety or a deep third can.
const DEEP_HELP: f64 = 13.0;

/// The one-on-one look: a man on a go or a fade with a corner up on him in
/// man and no deep man on his side of the field. Passers are taught to find
/// it before the snap and take it whatever the play is, so a clear-out the
/// play never reads is live too; with two of them he looks at the better
/// matchup. Against Cover 1 real passers throw 13% of their targets on go
/// routes, 84% of those as their first read (FTN 2022-25,
/// `data/real-world/go_balls.json`). The engine's sent a man deep one on one
/// on two dropbacks in three and read him first on one in ten, mostly never,
/// since only the play's own order chose, so the ball went underneath to the
/// back. Returns the man he looks at first.
fn one_on_one(sim: &mut Sim, ps: &Pass, off_n: usize, qb: usize, los: f64) -> Option<usize> {
    if !matches!(ps.concept.drop, Drop::Quick | Drop::Medium | Drop::Deep) {
        return None;
    }
    let edge = |r: usize| -> Option<f64> {
        let Job::Route { name: "go" | "fade", pts, .. } = &sim.agents[r].job else { return None };
        let end = pts.last()?;
        let d = (off_n..sim.agents.len()).find(|&d| has_him(sim, d, r))?;
        let help = (off_n..sim.agents.len()).any(
            |k| matches!(sim.agents[k].job, Job::Zone { spot, deep: true, .. } if (spot.y - end.y).abs() < DEEP_HELP),
        );
        if help || sim.agents[d].pos.x - los > UP_ON_HIM {
            return None;
        }
        let typ = super::synthetic::typical_starter(sim.level, sim.player(d).position, Attr::ManCoverage);
        Some(receiving_edge(sim.level, sim.player(r)) - (sim.agents[d].a(Attr::ManCoverage) - typ))
    };
    let (r, e) = (0..off_n).filter_map(|r| edge(r).map(|e| (r, e))).max_by(|a, b| a.1.same_cmp(&b.1))?;
    let read = (field_read(&sim.agents[qb]) - typical_field_read(sim)) / 10.0;
    let take = (ONE_ON_ONE + ONE_ON_ONE_EDGE * e) * (1.0 + ONE_ON_ONE_READ * read);
    sim.rng.chance(clamp(take, 0.0, 0.95)).then_some(r)
}

/// Settles whom the passer looks at first on this dropback and puts him at
/// the front of the reads: the man the call names (or whoever the defender it
/// names covers), else a man he finds alone outside deep, else the first man
/// in the play's order. A named man whose deep route runs over a cloud corner
/// has nobody there to beat, so a passer who sees it works the play instead
/// (`reads_cloud`).
fn first_look(sim: &mut Sim, ps: &mut Pass, s: &Snap, off_n: usize, qb: usize) {
    use super::first_look::{FirstLook, LookWhy};
    let named = s.call.look.and_then(|l| {
        let at = (0..sim.agents.len()).find(|&k| sim.agents[k].id == l.man)?;
        let r = if l.theirs { covers(sim, ps, at, off_n)? } else { at };
        (r < off_n && sent_out(sim, ps, r)).then_some((r, l.tag))
    });
    let id = |sim: &Sim, r: usize| sim.agents[r].id;
    let drawn = ps.reads[0];
    let doubled =
        s.tac.bracket.and_then(|p| (0..off_n).find(|&k| sim.agents[k].p == p)).map_or(0, |k| sim.agents[k].id);
    let mut look =
        FirstLook { card: id(sim, drawn), man: id(sim, drawn), why: LookWhy::Card, on_him: 0, thrown: 0, doubled };
    let mut to = None;
    match named {
        Some((r, tag)) if r == drawn => look.why = LookWhy::Tag(tag),
        Some((r, tag)) => {
            look.card = id(sim, r);
            if reads_cloud(sim, off_n, qb, r, s.los) {
                look.why = LookWhy::Covered(tag);
            } else {
                look.why = LookWhy::Tag(tag);
                to = Some(r);
            }
        }
        None => {
            if ps.reads.len() > 1
                && let Some(r) = one_on_one(sim, ps, off_n, qb, s.los)
                && r != drawn
            {
                look.why = LookWhy::Alone;
                to = Some(r);
            }
        }
    }
    if let Some(r) = to {
        ps.reads.retain(|&x| x != r);
        ps.reads.insert(0, r);
        look.man = id(sim, r);
    }
    ps.first = Some(look);
}

/// The man defender `d` covers: his man in man coverage, else the read who
/// lines up nearest him.
fn covers(sim: &Sim, ps: &Pass, d: usize, off_n: usize) -> Option<usize> {
    if d < off_n {
        return None;
    }
    match sim.agents[d].job {
        Job::Man { target, .. } => Some(target),
        Job::Rush { .. } => None,
        _ => ps.reads.iter().copied().min_by(|&a, &b| {
            sim.agents[a].pos.dist(sim.agents[d].pos).same_cmp(&sim.agents[b].pos.dist(sim.agents[d].pos))
        }),
    }
}

/// The call sends this man out: a man kept in to check-release blocks first
/// and is the passer's last resort, so he can't be the first look (value
/// model gaps, 2026-12-08: fed, a better receiving back was looked at while
/// he was still blocking, and 30 points of his Catching cost the NFL's
/// typical team 0.9 points a game). The back carrying out a play fake takes
/// his job after it (`Fake::route`).
fn sent_out(sim: &Sim, ps: &Pass, r: usize) -> bool {
    match &sim.agents[r].job {
        Job::Route { name, .. } => *name != "check-release",
        Job::Handoff { .. } if sim.fake == Some(r) => {
            ps.fake.as_ref().is_some_and(|fk| !matches!(fk.route, Route::Block | Route::CheckRelease))
        }
        _ => false,
    }
}

/// A defender this close to a man is on him, as the play's log says it.
const ON_HIM: f64 = 3.0;

/// The play's log of the first look, when he comes off it (`threw` None) or
/// throws: how many were on the man, and a hot throw to another man before he
/// could read the play.
fn note_look(sim: &Sim, ps: &mut Pass, threw: Option<usize>) {
    use super::first_look::LookWhy;
    let Some(mut look) = ps.first else { return };
    if threw.is_some() {
        look.thrown = ps.read.min(200) as u8 + 1;
        ps.first = Some(look);
    }
    if ps.read > 0 {
        return;
    }
    let hot = threw.filter(|&r| ps.why == 4 && ps.why_urgent && sim.agents[r].id != look.man);
    if let Some(r) = hot {
        look.man = sim.agents[r].id;
        look.why = LookWhy::Hot;
    }
    if let Some(r) = sim.agents.iter().position(|a| a.id == look.man) {
        let at = sim.agents[r].pos;
        let on = sim
            .agents
            .iter()
            .filter(|d| d.side == 1 && !matches!(d.job, Job::Rush { .. }) && d.pos.dist(at) <= ON_HIM)
            .count();
        look.on_him = on.min(3) as u8;
    }
    ps.first = Some(look);
}

/// Defender `d` has receiver `r` in man.
fn has_him(sim: &Sim, d: usize, r: usize) -> bool {
    matches!(sim.agents[d].job, Job::Man { target, .. } if target == r)
}

/// Defender `d` runs down the field on receiver `r`'s hip: within `HIP` yards
/// of him on a route that goes up the field and not across it.
fn on_his_hip(sim: &Sim, d: usize, r: usize) -> bool {
    let (da, ra) = (&sim.agents[d], &sim.agents[r]);
    let v = ra.vel.len();
    da.pos.dist(ra.pos) <= HIP && v > 4.0 && ra.vel.x * sim.goal > 0.85 * v
}

/// A man as a receiver on one scale, every rating about the level's
/// typical wide receiver (`match_check`'s read of who draws the targets by
/// how good a receiver he is).
pub fn receiving_ability(level: crate::player::Level, p: &GamePlayer) -> f64 {
    FEED_READ
        .iter()
        .map(|&(a, w)| w * (p.a(a) - super::synthetic::typical_starter(level, crate::positions::Position::WR, a)))
        .sum()
}

/// What the feed reads in a man as a receiver (scheme-fit item 25): his
/// hands, his routes and getting open, each rating a point about his own
/// position's typical starter at the level, so a back is fed for his hands
/// and routes, not his running, and a tight end not for his blocking (his
/// spot rating fed a back half again as often for any running rating +15,
/// and a tight end's run blocking as much as his hands). The weights sum to
/// one, so a point of edge counts as a point of his old spot rating did
/// (proposed, not confirmed).
const FEED_READ: [(Attr, f64); 6] = [
    (Attr::Catching, 0.3),
    (Attr::RouteRunning, 0.3),
    (Attr::Release, 0.15),
    (Attr::ContestedCatch, 0.1),
    (Attr::BallTracking, 0.1),
    (Attr::BodyControl, 0.05),
];

/// A man's edge as a receiver over his position's typical starter at the
/// level, in rating points (`FEED_READ`).
pub(crate) fn receiving_edge(level: crate::player::Level, p: &GamePlayer) -> f64 {
    FEED_READ.iter().map(|&(a, w)| w * (p.a(a) - super::synthetic::typical_starter(level, p.position, a))).sum()
}

/// The feed's read of his league's typical starting receiver (the mean of
/// its first three), tight end and back (`FEED_READ`), so a man is fed for
/// his edge over the men his league plays with, as the calls read them
/// (`roster_fit::LeagueMen`). None for a team with no table, or one from
/// before a rating it reads.
pub fn feed_refs(league: Option<&super::roster_fit::LeagueMen>) -> Option<[f64; 3]> {
    use super::roster_fit::Slot;
    let l = league?;
    let at = |slots: &[Slot]| -> Option<f64> {
        let mut t = 0.0;
        for &(a, w) in FEED_READ.iter() {
            let mut m = 0.0;
            for &sl in slots {
                m += l.get(sl, a.index() as u8)?;
            }
            t += w * m / slots.len() as f64;
        }
        Some(t)
    };
    Some([at(&[Slot::Wr1, Slot::Wr2, Slot::Wr3])?, at(&[Slot::Te1])?, at(&[Slot::Rb])?])
}

/// `receiving_edge` against his league's typical starter at a receiver's,
/// tight end's or back's place when the offense has its league's men
/// (`feed_refs`): the staff's read of which man is the better receiver for
/// his kind.
pub(crate) fn receiving_read(level: crate::player::Level, p: &GamePlayer, refs: Option<[f64; 3]>) -> f64 {
    use crate::positions::Position;
    let k = match p.position {
        Position::WR => Some(0),
        Position::TE => Some(1),
        Position::RB => Some(2),
        _ => None,
    };
    match (refs, k) {
        (Some(refs), Some(k)) => FEED_READ.iter().map(|&(a, w)| w * p.a(a)).sum::<f64>() - refs[k],
        _ => receiving_edge(level, p),
    }
}

/// The base chance he throws it away rather than force it to a covered man
/// (minor bug 138).
const GIVE_UP: f64 = 0.8;
/// The chance a tenth of a second a pocket passer with a lane breaks out
/// with his eyes downfield (minor bug 138).
const EXTEND: f64 = 0.15;
/// How much more readily he tucks it and runs out of the pocket with open
/// grass in front of him, once the drill's clock is out or once he has
/// given up on the pass (minor bug 138; lane D2 for the grass and the
/// drill's clock: it was 1.2 s after he broke out, whatever was in front of
/// him).
const RUN_READY: f64 = 3.0;
/// Open grass for his run (lane D2; proposed, not confirmed): he gets this
/// many yards downfield of where he is before any defender can get within
/// a yard of the spot, a man on a block `GRASS_SHED` seconds later. Real
/// NFL scrambles gain 7.85 yards a carry (nflverse 2024).
const GRASS_AHEAD: f64 = 5.0;
const GRASS_SHED: f64 = 0.5;
/// The quarterback off script (lane EG7; every size proposed, not
/// confirmed). The scramble drill's own clock: out of the pocket he gives
/// his receivers this long from when he broke out before the checkdown and
/// the forced ball, seconds, and (lane D2) before he runs without open
/// grass or the rush on him.
///
/// 3.5 since the rush's timing lane (2026-12-29), 1.5 before.
const DRILL_CLOCK: f64 = 3.5;
/// Until then he keeps his eyes deep: a route that is short wants this much
/// more room, yards at the line and none `DRILL_DEEP` yards past it (the
/// rush's timing lane; proposed, not confirmed). He dumped it to the first
/// short man the moment he was out.
const DRILL_SHORT: f64 = 5.5;
const DRILL_DEEP: f64 = 12.0;
/// When a receiver works the scramble drill (lane D2; proposed, not
/// confirmed): seconds after the passer breaks out, with the passer in his
/// eyes (`DRILL_SEE`) or on a look back (`DRILL_LOOK`), each `DRILL_IQ`
/// sooner a 10 points of Football IQ over his position's typical starter.
const DRILL_SEE: f64 = 0.3;
const DRILL_LOOK: f64 = 0.9;
const DRILL_IQ: f64 = 0.1;
/// Yards across a receiver on the drill works toward the side the passer
/// broke to.
const DRILL_DRIFT: f64 = 3.0;
/// Seconds after the passer breaks out before the level's typical starting
/// zone defender plasters to the nearest receiver.
const PLASTER_READ: f64 = 0.4;
/// The chance, when his reads first run out with nobody open and a way
/// out, that a passer of the middle lean breaks out to extend the play.
const BAIL: f64 = 0.8;
/// His feel for a free rusher outside his eyes, a tenth of a second, for his
/// level's typical starter, and how it grows a 10 points of Pocket Presence
/// over his, on a log scale (the QB under pressure lane: twice as often a
/// 10 points over him, half as often a 10 under; it was a tenth more or
/// less, so the passer who felt the blind side was worth little more than
/// the one who didn't).
const FEEL_UNSEEN: f64 = 0.18;
const FEEL_SLOPE: f64 = 0.7;
/// His read of his hot (`hot_men`): the chance he knows a man the
/// protection leaves free for his level's typical starter, and its slopes a
/// 10 points of his read and of the blitzer's Blitzing, the sizes of the
/// back's read of the same blitzer (`picks_up`). Proposed, not confirmed.
const KNOW_HOT: f64 = 0.85;
const KNOW_READ: f64 = 0.1;
const KNOW_LOOK: f64 = 0.08;

/// Where the men in zone stand and whom they take (the free receivers lane,
/// 2026-12-27; proposed, not confirmed). A receiver 3 or more yards downfield
/// had nobody within 7 yards when the ball left 37 times in 100 NFL dropbacks,
/// 9.5 on real tracking (`data/real-world/receivers_free.json`). Zone men
/// guarded grass: they sank past the depth real ones keep, two walled one
/// route while the one beside it ran free, and the deep corners stood 5 to 7
/// yards over routes that had stopped.
///
/// The outside deep men's landmarks (16 and 13 before; real corners are 7.8
/// yards deep at two seconds and 11.7 at three).
const DEEP_THIRD: f64 = 12.0;
const DEEP_QUARTER: f64 = 10.0;
/// The underneath landmarks (9, 10 and 10.5 before; real linebackers in
/// coverage are 5.9 yards deep at two seconds and 7.2 at three), and the pace
/// a man drops to one with nothing to cover yet: a shuffle, not a sprint.
const CURL_DEPTH: f64 = 7.0;
const HOOK_DEPTH: f64 = 8.0;
const MIDDLE_DEPTH: f64 = 8.5;
const DROP_PACE: f64 = 0.5;
/// A deep man's own pace as he backs off, a share of his top speed; a route
/// running at him makes him as much faster as it runs. He used to sprint to
/// his landmark: a deep corner did 5.3 yards a second half a second after
/// the snap (NFL tracking 0.7) and stood 2 yards too deep at one second.
/// Proposed, not confirmed.
const DEEP_DROP: f64 = 0.47;
/// How long a man in zone takes to see the snap and move, seconds. The
/// receivers' own is in `RELEASE`. Proposed, not confirmed.
const SNAP_SEEN: f64 = 0.3;
/// A mate this near a route has it (`has_mate`).
const HAS_ROUTE: f64 = 4.0;
/// The zone read (0.6 Zone Coverage, 0.4 what he sees and knows) at which he
/// sorts the routes out as he reads the play, and the seconds later for every
/// 10 points under it (`sorted_at`): the usual NFL man is there at once, the
/// college man 0.4 s later, the high school one 0.8.
const SORT_SHARP: f64 = 80.0;
const SORT_LATE: f64 = 0.15;
/// How far across he looks for a route nobody has, how far behind his
/// landmark, and how far out of his area he goes for one.
const ZONE_LOOK: f64 = 10.0;
const ZONE_BEHIND: f64 = 8.0;
const ZONE_LEAVE: f64 = 6.0;
/// The outside deep man's cushion on a route coming at him, and what each yard
/// a second of it adds (1.5 and 0.4 before, which the inside deep men keep).
const CORNER_CUSHION: f64 = 0.5;
const CORNER_CUSHION_RUN: f64 = 0.15;
/// A route slower than this down the field (yards a second) has stopped, and
/// he comes up to this many yards over it.
const STOPPED: f64 = 3.0;
const CORNER_UP: f64 = 3.0;
/// The speed down the field at which a man in man coverage keeps his whole
/// cushion; less speed, less of it.
const CUSHION_RUN: f64 = 5.0;
/// How fast a linebacker steps down on a play fake while he reads it (yards a
/// second), and how fast he slides with the back (a share of his top speed).
/// He filled at full speed and stood 1.7 yards deep a second after the snap;
/// real linebackers on play action are at 4.0 then, and 3.6 half a second
/// later.
const FAKE_STEP: f64 = 1.0;
const FAKE_SLIDE: f64 = 0.5;
/// The room a deep ball needs less, a yard past 12: sized on how much real
/// passers throw 20 yards and more (11.5% of NFL throws; 0.025 while
/// receivers were 20 yards deep after three seconds). Proposed, not confirmed.
/// 0.08, at most 1.2 yards, until the completions lane, 2026-12-29.
/// 0.12 and 1.5 since the rush's timing lane the same day: passers who get to
/// hold the ball see more deep routes come open.
const DEEP_CHANCE: f64 = 0.12;
const DEEP_CHANCE_MOST: f64 = 1.5;

/// The base chance a lineman square in the lane bats the ball, and how that
/// goes with the throw's distance: × `BAT_ARC` at 8 yards, a third of it left
/// every `BAT_FALL` yards more (`batter`).
const BAT: f64 = 0.17;
const BAT_ARC: f64 = 1.3;
const BAT_FALL: f64 = 6.0;

/// How far a clean throw misses on average at this distance (yards). Each
/// accuracy point is worth 0.5% less miss (was 1.7%, first 2%): on rosters
/// like the world's, NFL passing ran 7.4 yards a throw and 68% complete
/// against FBS 6.4 and 57%, where real NFL passing runs 7.05 and 64.5% and
/// FBS 7.29 and 60.6%. Now NFL 7.0 and 64.6%, FBS 6.5 and 58% (proposed,
/// not confirmed).
/// The miss grows with the length of the throw and faster with how far
/// downfield it goes (a long throw across the field to an out is a firm,
/// flat ball; the curve used to take throw length alone, and a third of
/// wide-open quick outs from the far hash missed).
/// A passer's placement for a throw of this many air yards: short
/// accuracy to 5, medium from 15, deep from 25, blended between (PFF's
/// 0-9, 10-19 and 20+ bands, without their cliffs).
pub fn pass_accuracy(qb: &Agent, air: f64) -> f64 {
    let t1 = clamp((air - 5.0) / 10.0, 0.0, 1.0);
    let t2 = clamp((air - 15.0) / 10.0, 0.0, 1.0);
    (1.0 - t1) * qb.a(Attr::ShortAccuracy) + (t1 - t2) * qb.a(Attr::MediumAccuracy) + t2 * qb.a(Attr::DeepAccuracy)
}

/// The same blend for the typical starting passer (`Sim::typical_passer`).
fn typical_accuracy(sim: &Sim, air: f64) -> f64 {
    let t1 = clamp((air - 5.0) / 10.0, 0.0, 1.0);
    let t2 = clamp((air - 15.0) / 10.0, 0.0, 1.0);
    let ts = |a: Attr| sim.typical_passer(a);
    (1.0 - t1) * ts(Attr::ShortAccuracy) + (t1 - t2) * ts(Attr::MediumAccuracy) + t2 * ts(Attr::DeepAccuracy)
}

/// The miss, yards of spread, for a passer of placement `acc` where his
/// level's typical starter has `typ`. The level's typical starter misses as
/// he did (0.005 a point on the passer's scale); within a level each point
/// counts `AIM_SHORT`, `AIM_MEDIUM` or `AIM_DEEP` by the depth, blended as
/// `pass_accuracy` blends the skills (minor bug 283: on the old curve Short
/// Accuracy moved completion 0.05 of real starters' spread). It grows with
/// the throw's length; how much more a deep ball misses along its line is
/// `deep_judge`'s (the throw's miss lane, 2026-12-08: it also grew with the
/// square of the depth, 0.0007 a yard squared, under the depth judge, so a
/// 40-yard ball's miss along the line was twice a 20-yard one's on that
/// alone and 30+ yard throws missed their man's reach 57% of the time).
fn aim_sd(acc: f64, typ: f64, air: f64, dist: f64) -> f64 {
    let t1 = clamp((air - 5.0) / 10.0, 0.0, 1.0);
    let t2 = clamp((air - 15.0) / 10.0, 0.0, 1.0);
    let k = (1.0 - t1) * AIM_SHORT + (t1 - t2) * AIM_MEDIUM + t2 * AIM_DEEP;
    let skill = (0.005 * (110.0 - pro(typ))).same_exp() * (-k * (acc - typ)).same_exp();
    (0.25 * (dist / AIM_FLIP).min(1.0) + 0.036 * dist) * AIM_BASE * skill
}

/// How much more a ball `down` yards downfield of the passer misses along
/// its line than across it: depth is judged less well once the ball needs
/// air under it. From `DEEP_FROM` yards downfield (13 to 15 air yards from
/// a dropback) it grows `DEEP_JUDGE` a yard, easing by `DEEP_EASE`: 1.9
/// times the miss across 5 yards on, 2.2 at 10, 2.3 at 15 and 2.5 at 25, so
/// it climbs through 15-25 air yards and levels off past them, as real
/// catchable balls do: FTN charting (NFL
/// 2022-24, nflverse air yards, no throwaways) has 70% of 10-14 yard throws
/// catchable, 66% at 15-19, 55% at 20-24, 46% at 25-29, 44% at 30-34 and
/// 40% from 40 on. It grew from 12 yards downfield at 0.035 a yard without
/// end (minor bug 135), on top of `aim_sd`'s square of the depth, sized on
/// the book's air yards (where the ball came down), which put an overthrow
/// meant for 15 yards with the 20+ yard throws: on nflverse's (where the
/// target was) the NFL test league completed 52.5% of 10-19 yard throws
/// (real 58.1%), 37.9% at 20-29 (41.0%) and 22.1% at 30+ (30.4%). Sized on
/// the NFL test league by nflverse's bands (proposed, not confirmed).
fn deep_judge(down: f64) -> f64 {
    let over = (down - DEEP_FROM).max(0.0);
    1.0 + DEEP_JUDGE * over / (1.0 + DEEP_EASE * over)
}

/// A quarterback skill on the scale where it decides games: through the pro
/// range each point counts fully; below it the gap narrows, since the
/// receivers and coverage he plays with are just as far behind.
fn pro(x: f64) -> f64 {
    let knee = 68.0;
    if x >= knee { x } else { knee - (knee - x) * 0.25 }
}

/// An edge's burst on a pass rush (minor bug 286): an edge slower off the
/// mark than the typical edge at his level builds up to speed on his rush
/// as the typical edge does; a quicker one keeps his own. Real edges' 10-yard
/// split says nothing about their pressures once talent is known (real
/// -0.49 pts of pressures a defense snap a 0.1 s, band -0.99 to +0.01), so
/// a slow first step costs him nothing here, while a quick man's burst, the
/// freak's (Cain 2026-11-08: no caps on rare freaks), stays his. His weight,
/// turn and top speed are his own: with the typical edge's weight on the
/// rush as well, heavy edges took 35% of the top 10% of pressure seasons
/// (11% of all), light ones none (8% of all; real 18% of the top, 19% of
/// all), and as recruited 10 lb added +0.40 pts (real flat). The edge lane,
/// 2026-11-08; proposed, not confirmed. On runs, in pursuit and when the
/// quarterback breaks out his burst counts in full.
/// Sets it for one step; returns his own (tau, accel) to put back after it.
fn rush_feet(sim: &mut Sim, i: usize) -> (f64, f64) {
    let a = &sim.agents[i];
    let keep = (a.tau, a.accel);
    let t = super::synthetic::typical(sim.level, sim.player(i).position, Attr::Acceleration);
    // As `GamePlayer::sprint_tau` and `accel` read them, at the typical
    // edge's Acceleration, his own weight and how tired he is; he keeps
    // whichever burst is quicker, his own or that one. Compared on the burst
    // itself, not his game-day rating, so the day's form and a pulse never
    // decide which he gets (his burst reads neither). His first-step gift
    // stays out of both (`body::start_knack`): real edges' split says
    // nothing about their pressures (minor bug 286), and the gift is what
    // moves a split at the same forty.
    let w = a.mass;
    let gp = sim.player(i);
    let (forty, own) = (gp.forty(), gp.a(Attr::Acceleration));
    let tired = 1.0 + 0.1 * a.tired;
    let tau = crate::body::sprint_tau(t, w, 0.0, forty).min(crate::body::sprint_tau(own, w, 0.0, forty)) * tired;
    let accel = crate::body::grip(t, w) * (1.0 - 0.1 * a.tired);
    let a = &mut sim.agents[i];
    (a.tau, a.accel) = (tau, accel.max(keep.1));
    keep
}

/// The rush's own timing (the rush's timing lane, 2026-12-29; every size
/// proposed, not confirmed; real NFL dropbacks from the player tracking of
/// 2022's first nine weeks). A rusher moves this long after the snap,
/// seconds: he sees the ball go.
const RUSH_START: f64 = 0.2;
/// How fast he rushes, shares of his top speed: with a blocker a yard from
/// him and with nobody within 3 yards. Real rushers never sprint at a
/// passer: they go 3 to 4 yards a second past the block and 5 to 6 in open
/// space, ready to follow him. They ran at him at top speed, so the man
/// off his block was there twice as fast as a real one.
const RUSH_PACE: (f64, f64) = (0.42, 0.7);
/// The share of his top speed the passer reckons a free man comes at.
const RUSH_SEEN: f64 = 0.6;
/// On play action the end man on the line keeps this far outside the
/// passer (yards, and `BOOT_SQUEEZE` the most he squeezes in on the fake):
/// the bootleg is his. He chased the fake inside and was on the passer's
/// back as he turned round.
pub(super) const BOOT_HONOR: f64 = 2.4;
const BOOT_SQUEEZE: f64 = 0.4;

/// A rusher's pace to the passer by the room he has (`RUSH_PACE`).
fn rush_pace(sim: &Sim, i: usize) -> f64 {
    let (me, t) = (sim.agents[i].pos, sim.t);
    let mut gap = f64::INFINITY;
    for a in sim.agents.iter() {
        if a.side == 0 && a.up(t) && matches!(a.job, Job::PassBlock { .. }) {
            gap = gap.min(a.pos.dist(me));
        }
    }
    let k = clamp((gap - 1.0) / 2.0, 0.0, 1.0);
    RUSH_PACE.0 + (RUSH_PACE.1 - RUSH_PACE.0) * k
}

/// A rusher's reach to the quarterback, in yards, beyond the 1.25 a free
/// man needs and the 1.2 one nearly through his block needs (bug 339 and
/// proposals E1 and E2, Cain's yes 2026-11-08; all proposed, not
/// confirmed):
/// - Finish: 0.2 yards ten points of Tackling and Pursuit, half of what he
///   is over or under the typical man at his position and level
///   (`FINISH_OWN`) on top of that man's own 0.2 yards (`FINISH_TYPICAL`,
///   the same at every level), never below nothing. Real NFL rushers finish
///   0.28 of their pressures (PFR). Read on his own in full the best
///   finishers ran away with it (34 sacks in a season, the top 1% of edge
///   seasons 22; real best 22.5 and 23); half his own keeps the level and
///   halves the spread. Until 2026-12-29 it was read over 60 on one scale
///   for every level, so an NFL edge (about 74 in both) reached a foot
///   farther than an FBS one (54), who got nothing for finishing well.
/// - Bend (E1): an edge's Flexibility about the typical edge's, 0.2 yards
///   ten points, -0.3 to +0.6: a man who bends the corner flattens to the
///   quarterback. The 3-cone turns -0.25 pts of sacks a pressure a 0.1 s
///   into +0.63 (real +0.40, band -0.02 to +0.82; pure, 4,000 games).
/// - Arms (E2): an edge's arm over the typical edge's, 0.18 yards an inch
///   while he is still on his blocker, scaled by his weight over the
///   typical edge's (0 at 13 lb under, 1 at the typical, up to 3): the
///   power rusher's long-arm stab. Pure arms add +0.68 pts of sacks a
///   pressure an inch (real +0.65), most for heavy men (real heavy +1.85,
///   light -0.15), and no pressures; short-armed men lose nothing.
/// - Weight: no read of its own. Bug 358 (2026-11-09) cut a heavy edge's
///   reach by 0.07 yards every 10 lb (`WEIGHT_REACH`), when heavy power
///   rushers finished +0.53 pts of sacks a pressure per 10 lb (real -0.49).
///   The lanes since took that away on their own: with the cut, heavy edges
///   finished -2.8 pts a 10 lb (5.5 times real) and without it -0.27, inside
///   the real band (NFL, pure, 2,000 games an arm). Removed by the pass rush
///   weight lane (2026-12-20).
const FINISH_REACH: f64 = 0.2;
const FINISH_TYPICAL: f64 = 10.0;
const FINISH_OWN: f64 = 0.5;
const BEND_REACH: f64 = 0.2;
const ARM_REACH: f64 = 0.18;
/// The share of his reach a man through his block has: a rusher still on
/// his block sacks the passer once he is past the blocker's shoulder
/// (`THROUGH_W` of the rep's way to the shed), and only
/// as far as he has won the rep: his reach (the base 1.2 yards, his finish
/// and an edge's arm stab) grows from nothing there to all of it at the
/// shed (`through_reach`), the blocker's hands still on him taking the
/// rest. He had all of it from the threshold on, which mattered little
/// while a won rep went at the passer at the pocket's give from 4 yards
/// away (12% of edges' sacks came through a block, 2026-11-25). The race up
/// the arc (lane D1) carries a winning pair to the passer's shoulder, so by
/// 2026-12-20 39% of edges' sacks came through a block (48% of the 15 best
/// rushers', 64% of edges over 295 lb, half of those on the long-armed
/// stab), and the best rushers ran far up the sack ladder (NFL test league,
/// the best season a year 37.6, real 19.4). With the reach by the rep 11%
/// come through a block. Proposed, not confirmed. Since the rush's timing
/// lane (2026-12-29) it starts at `GRAB_W` with `GRAB_REACH`: he gets hold of
/// him from a block, and has to drag him down (`DRAG_DOWN`).
fn through_reach(w: f64) -> f64 {
    clamp((w - GRAB_W) / (1.0 - GRAB_W), 0.0, 1.0)
}

/// How far from the quarterback a second rusher, free or winning his
/// block, shares the sack, in yards (bug 358). Real 10.8% of NFL sacks
/// are shared (PFR 2018-25); 2.25 gives 10.8% on seeds 86-95, and the
/// share halves a man's count, as the stat line keeps it. Proposed, not
/// confirmed.
const SHARE_RADIUS: f64 = 2.25;

/// The rushers the protection leaves free at the snap that the passer knows
/// are coming, a bit an agent (lane EG7). A man nobody is set to block is
/// the one the protection call gives the passer, his hot: real passers count
/// the rush against the protection before the snap and throw hot or slide
/// away from him. He reads each one at `KNOW_HOT` for his level's typical
/// starter, `KNOW_READ` more a 10 points of his Football IQ and Play
/// Recognition over his (0.6 and 0.4, as he sees the blitz coming,
/// `BLITZ_ID`) and `KNOW_LOOK` less a 10 of a blitzer's Blitzing (his timing
/// and disguise) over his own position's typical starter's, between 0.4 and
/// 0.98. A man lined up on the line is read on the passer's side alone. A
/// disguise that fooled him (`Tactics::fooled`) or a blocker who busted
/// leaves him knowing none of them. He felt them outside his eyes at the
/// unseen man's rate, and once that came down to real, 44% of the sacks
/// against Cover 0 and 31% of the rest came from his hot (a sack on 15.8% of
/// Cover 0's dropbacks; real 7.6% outside the 20).
fn hot_men(sim: &mut Sim, s: &Snap, off_n: usize, qb: usize, slots: &[Option<DSlot>], fake_man: Option<usize>) -> u32 {
    if s.tac.fooled || (0..off_n).any(|b| sim.agents[b].bust && matches!(sim.agents[b].job, Job::PassBlock { .. })) {
        return 0;
    }
    let ts = |a: Attr| sim.typical_passer(a);
    let q = &sim.agents[qb];
    let read = (1.0 - BLITZ_ID_LOOK) * (q.a(Attr::FootballIq) - ts(Attr::FootballIq))
        + BLITZ_ID_LOOK * (q.a(Attr::PlayRecognition) - ts(Attr::PlayRecognition));
    let mut m = 0u32;
    for i in off_n..sim.agents.len().min(32) {
        if !matches!(sim.agents[i].job, Job::Rush { .. })
            || fake_man == Some(i)
            || (0..off_n).any(|b| matches!(sim.agents[b].job, Job::PassBlock { target: Some(t) } if t == i))
        {
            continue;
        }
        let look = if slots.get(i).copied().flatten().is_some_and(|d| d.is_line()) {
            0.0
        } else {
            let pos = sim.player(i).position;
            sim.agents[i].a(Attr::Blitzing) - super::synthetic::typical_starter(sim.level, pos, Attr::Blitzing)
        };
        if sim.rng.chance(clamp(KNOW_HOT + KNOW_READ * read / 10.0 - KNOW_LOOK * look / 10.0, 0.4, 0.98)) {
            m |= 1 << i;
        }
    }
    m
}

/// A long-armed edge's stab from his block (`ARM_REACH`): yards past the
/// base reach his arms give him on the passer, longer than his level's
/// typical edge's and read by his weight.
fn edge_arm_reach(sim: &Sim, d: usize) -> f64 {
    let g = sim.player(d);
    if g.position != Position::EDGE {
        return 0.0;
    }
    let (_, tw, ta) = super::synthetic::typical_body(sim.level, g.position);
    ARM_REACH * (g.arm - ta).max(0.0) * clamp(1.0 + (g.weight - tw) / 13.0, 0.0, 3.0)
}

/// A rusher still on his block hits the passer as he throws within this
/// many yards of him, his arm's stab added, once he is winning the rep (w
/// above 0, working round the blocker's shoulder). Any hit as he throws
/// spoils the throw: its miss grows `HIT_MISS` times `HIT_POISE` for his
/// level's typical starter, less for a passer with more poise (Composure)
/// than him (four-man rush lane D1). And the hit takes speed off the ball
/// (the QB under pressure lane): it dies short of his spot by `HIT_SHORT` of
/// the throw for a hit of the force his level's strip reads (`STRIP_SACK_FORCE`
/// at the level's scale), more for a harder one up to twice that, and hangs
/// `HIT_HANG` times as long again as it fell short; a man still on his block
/// gets an arm on him, `HIT_ARM` of that force at least. A passer with more
/// poise takes less off it, as with the miss. The miss alone threw the ball
/// wide of everyone, so a hit throw was picked no more often than another
/// (2.3% against 2.2%; real 4.9% against 2.3%, nflverse 2023-25, the pocket's
/// throws not thrown away): the duck that dies in front of a trailing or an
/// underneath man is the hit throw's pick. On the NFL test league a hit
/// throw is now completed 47% of the time and picked 4.3% (real 47% and
/// 4.35% as lane D1 counts them). Sizes proposed, not confirmed.
const HIT_REACH: f64 = 1.65;
/// How soon a free rusher closing on the passer has to get there for it to
/// be a hit as he throws, seconds, and on a screen to a back or a tunnel
/// screen (the FBS passing lane, 2026-12-22). There the line lets the rush
/// go and the passer draws it to him before he lofts the ball over it, so a
/// rusher is always on his way. Read on the dropback's clock, he was hit on
/// 33% of FBS screens and 27% of the NFL's and completed half of those,
/// three in four of the rest. Real passers are hit on 5.7% of throws at or
/// behind the line (completed 55%, 83% of the rest; nflverse 2023-25); at
/// this size it is 5.3% and 4.2%. Proposed, not confirmed.
const HIT_WINDOW: f64 = 0.68;
const SCREEN_HIT: f64 = 0.35;
const HIT_MISS: f64 = 1.6;
const HIT_POISE: f64 = 0.6;
const HIT_SHORT: f64 = 0.35;
const HIT_HANG: f64 = 1.5;
const HIT_ARM: f64 = 0.5;
/// Throwing on the move (Throw on the Move): his miss grows by `MOVE_MISS`
/// less `MOVE_MISS_POINT` a point of his level's typical starter's rating,
/// the level's own size as before, and for him by `MOVE_SLOPE` on a log
/// scale a 10 points under or over that starter (the QB under pressure
/// lane). It read his own rating on one line, 0.2% of the miss a point, so
/// a passer 15 points under the typical one missed 3% wider on the move:
/// the rating was worth next to nothing.
///
/// 1.1 since the rush's timing lane (2026-12-29), 0.25 before: he is on the
/// move on twice as many throws, and NFL passers complete 48% out of the
/// pocket (FTN 2022-24).
const MOVE_MISS: f64 = 1.1;
const MOVE_MISS_POINT: f64 = 0.002;
const MOVE_SLOPE: f64 = 0.8;

/// A pass-rush one-on-one: the rusher who reaches the bag wins the rep.
fn bag_touch(sim: &mut Sim, qb: usize) {
    let (me, t) = (sim.agents[qb].pos, sim.t);
    let near = (0..sim.agents.len()).find(|&d| {
        let a = &sim.agents[d];
        a.side == 1 && a.up(t) && a.pos.dist(me) < BAG_REACH
    });
    if let Some(d) = near {
        sim.notes.sackers = vec![sim.agents[d].id];
        sim.dead = true;
        sim.ball = Ball::Dead(me);
    }
}

/// Getting him down (the rush's timing lane, 2026-12-29; every size
/// proposed, not confirmed). A man on his block can get hold of the passer
/// from this far, yards, the full of it once the rep is won and nothing at
/// `GRAB_W`: a blocker on him doesn't take his arms away. It took a rep
/// nearly won (0.45) and 1.2 yards, so a blocked man never got there.
const GRAB_REACH: f64 = 2.2;
const GRAB_W: f64 = -0.8;
/// The log-odds he slips the first man who gets to him, evenly matched.
const SPIN_OUT: f64 = -3.4;
/// Having hold of him isn't a sack yet: the passer fights on, at this share
/// of his top speed at most and with no throw in him, until he is dragged
/// down `DRAG_DOWN` seconds later, longer by `DRAG_BY` a point his Agility,
/// Elusiveness and Strength beat the tackler's tackling. Real NFL passers
/// go down 1.3 seconds after a rusher gets within a yard and a half; here
/// that was the sack.
const GRAB_SLOW: f64 = 0.35;
const DRAG_DOWN: f64 = 1.6;
const DRAG_BY: f64 = 0.03;
/// The blow of a sack, times the rusher's momentum as he got to him: the
/// passer goes to the ground under him. The strip, the injuries and the big
/// hit were sized on rushers who came at a sprint (`RUSH_PACE`).
const SACK_BLOW: f64 = 2.6;

fn sack_check(sim: &mut Sim, qb: usize, ps: &mut Pass, los: f64) {
    let t = sim.t;
    let me = sim.agents[qb].pos;
    if super::sim::TRACE.load(std::sync::atomic::Ordering::Relaxed) {
        for d in 0..sim.agents.len() {
            let a = &sim.agents[d];
            if a.side == 1 && a.engaged.is_none() && a.pos.dist(me) < 3.0 {
                println!("NEAR t={t:.1} {} dist {:.2} v {:.1} up {}", a.label, a.pos.dist(me), a.vel.len(), a.up(t));
            }
        }
    }
    // A rusher who has beaten his man but not yet shed him can still reach
    // the quarterback and drag him down with the blocker on him (dynasty
    // item 1: the hand fight and a collapsing pocket make sacks, not only a
    // free rusher).
    // His reach beyond the base (`FINISH_REACH`): the finisher's, an
    // edge's bend, and a long-armed edge's stab from his block.
    let finish = |d: usize| {
        let a = &sim.agents[d];
        let pos = sim.player(d).position;
        let typ = |x: Attr| super::synthetic::typical(sim.level, pos, x);
        let own = 0.5 * a.a(Attr::Tackling) + 0.5 * a.a(Attr::Pursuit);
        let t = 0.5 * typ(Attr::Tackling) + 0.5 * typ(Attr::Pursuit);
        FINISH_REACH * (FINISH_TYPICAL + FINISH_OWN * (own - t)).max(0.0) / 10.0
    };
    let bend_reach = |d: usize| {
        let a = &sim.agents[d];
        if !matches!(a.job, Job::Rush { contain, .. } if contain != 0.0) {
            return 0.0;
        }
        let typ = super::synthetic::typical(sim.level, sim.player(d).position, Attr::Flexibility);
        clamp(BEND_REACH * (a.a(Attr::Flexibility) - typ) / 10.0, -0.3, 0.6)
    };
    let arm_reach = |d: usize| edge_arm_reach(sim, d);
    // A man through his block reaches only as far as he has won it
    // (`THROUGH_W`, `through_reach`). (Within his reach on the square,
    // `sq_lt`: the same answer for any reach.)
    let through = |d: usize| {
        let a = &sim.agents[d];
        a.engaged.is_some_and(|k| {
            let e = &sim.eng[k];
            e.pass
                && e.w > GRAB_W
                && sq_lt(a.pos.dist_sq(me), through_reach(e.w) * (GRAB_REACH + arm_reach(d) + finish(d)))
        })
    };
    let qv = sim.agents[qb].vel;
    // Closest approach over the last tick, as with tackles. It is worked
    // out only for an up defender past his last try and off a block: every
    // test is pure, so testing the cheap ones first gives the same answer.
    let free = |d: usize| {
        let a = &sim.agents[d];
        let rel = a.pos - me;
        let rv = (a.vel - qv).scale(DT);
        // His reach, summed as it always was (each part reads only him,
        // his job and his level's typical man: no dice).
        let reach = 1.25 + bend_reach(d) + finish(d);
        // More than his reach and 0.05 off on either axis beyond the tick's
        // own movement, he can't have come within it (the closest point is
        // `rel` less at most all of `rv`, `back` being 0 to 1): the same
        // `false` without the roots and the division, the margin dwarfing
        // any rounding for a reach under a million yards (world speed
        // lane). A bigger, infinite or NaN reach is worked out in full, a
        // NaN or infinite axis fails the test or gives `false` both ways,
        // and a reach below nothing is `false` both ways.
        if reach < 1e6 && (rel.x.abs() - rv.x.abs() > reach + 0.05 || rel.y.abs() - rv.y.abs() > reach + 0.05) {
            return false;
        }
        let back = if rv.len() > 1e-6 { clamp(rel.dot(rv) / rv.dot(rv), 0.0, 1.0) } else { 0.0 };
        (rel - rv.scale(back)).len() < reach
    };
    if let Some(g) = ps.grab
        && sim.agents[g.by].up(t)
    {
        // He has hold of him: down once he has dragged him down.
        let slow = GRAB_SLOW * sim.agents[qb].vmax;
        if qv.len() > slow {
            sim.agents[qb].vel = qv.norm().scale(slow);
        }
        if t + 1e-9 >= g.down {
            bring_down(sim, qb, los, g);
        }
        return;
    }
    ps.grab = None;
    let mut tacklers: Vec<usize> = (0..sim.agents.len())
        .filter(|&d| {
            let a = &sim.agents[d];
            a.side == 1 && a.up(t) && t - a.last_try > 0.6 && ((a.engaged.is_none() && free(d)) || through(d))
        })
        .collect();
    if tacklers.is_empty() {
        return;
    }
    tacklers.sort_by(|&a, &b| sim.agents[a].pos.dist(me).same_cmp(&sim.agents[b].pos.dist(me)));
    let d = tacklers[0];
    sim.agents[d].last_try = t;
    ps.hit = true;
    let grabbing = sim.agents[d].engaged.is_some();
    // Escape: a mobile, strong quarterback slips some.
    let (q, r) = (&sim.agents[qb], &sim.agents[d]);
    // Dynamic Links: Pocket frame shrugs off the arm tackle; Length wraps
    // him up from farther.
    // His moves read his weight (A3); strength stays his own.
    let esc = 0.4 * q.a(Attr::Elusiveness) + 0.3 * q.a(Attr::Agility) + 0.3 * q.whole()
        - 0.7 * super::sim::size_cost(q.mass, 222.0)
        + if grabbing { sim.link(qb, &[Link::PocketFrame]) } else { 0.0 };
    let tk = 0.6 * r.a(Attr::Tackling) + 0.2 * r.whole() + 0.2 * r.a(Attr::Agility) + sim.link(d, &[Link::Length]);
    let seen = sim.sees(qb, r.pos);
    // His angle on the man who gets to him (the pocket lane): moving away
    // from him at pace he gets only an arm on him, moving into him he
    // wraps him up.
    let qs = qv.len();
    let angle =
        if qs > 0.5 { -(r.pos - me).norm().dot(qv.scale(1.0 / qs)) * clamp(qs / ANGLE_SPEED, 0.0, 1.0) } else { 0.0 };
    let logit = SPIN_OUT
        + (esc - tk) / 12.0
        + if seen { 0.0 } else { -1.0 }
        + if grabbing { 1.2 } else { 0.0 }
        + ANGLE_ESC * angle
        + POCKET_ESCAPE * (q.a(Attr::PocketPresence) - sim.typical_passer(Attr::PocketPresence)) / 10.0;
    pocket_count(4);
    if sim.rng.chance(1.0 / (1.0 + (-logit).same_exp())) {
        let (rid, qid) = (r.id, q.id);
        let away = if r.pos.y > me.y { -1.0 } else { 1.0 };
        sim.notes.missed.push((rid, qid));
        sim.agents[d].down_until = t + 0.6;
        pocket_count(5);
        // Out of his grasp he spins out of the pocket away from him, eyes
        // downfield, when that side is open (the pocket lane).
        if ps.extend.is_none() && !free_near(sim, me, away) {
            ps.extend = Some((away, t));
            ps.escape_until = t + ESCAPE_TIME;
            ps.dodge = None;
            ps.moves |= 4;
            pocket_count(3);
            eyes_roll(sim, ps, qb);
        }
        return;
    }
    let eyes = ps.eyes().map_or(v2(sim.goal, 0.0), |r| (sim.agents[r].pos - me).norm());
    ps.grab = Some(Grab {
        by: d,
        down: t + DRAG_DOWN * (DRAG_BY * (esc - tk)).same_exp(),
        hit: SACK_BLOW * sim.hit_force(d, qb, 1.0),
        force: SACK_BLOW * sim.agents[d].mass * sim.agents[d].vel.len(),
        saw: sim.saw_coming(qb, d, eyes),
        motion: ps.motion,
    });
}

/// He goes down: the sack, who shares it and the ball coming out.
fn bring_down(sim: &mut Sim, qb: usize, los: f64, g: Grab) {
    let (t, me) = (sim.t, sim.agents[qb].pos);
    let Grab { by: d, hit, force, saw, motion, .. } = g;
    let seen = sim.sees(qb, sim.agents[d].pos);
    // Sacked. Strip sacks come from the blind side. The man who brings him
    // down always gets the sack; a second rusher on him shares it.
    // The nearest other rusher on the quarterback when he goes down, free
    // or winning his own pass block, inside `SHARE_RADIUS`, shares it (bug
    // 358: it used to take a second man inside 1.1 yards among the
    // tacklers, and none ever was).
    let other = (0..sim.agents.len())
        .filter(|&k| {
            let a = &sim.agents[k];
            k != d
                && a.side == 1
                && a.up(t)
                && a.pos.dist(me) < SHARE_RADIUS
                && a.engaged.is_none_or(|e| sim.eng[e].pass && sim.eng[e].w > 0.45)
        })
        .min_by(|&x, &y| sim.agents[x].pos.dist(me).same_cmp(&sim.agents[y].pos.dist(me)));
    sim.notes.sackers = std::iter::once(d).chain(other).map(|k| sim.agents[k].id).collect();
    sim.notes.hits.push(sim.agents[d].id);
    // The sack as a hit (coach fire: the big hit and the spark).
    sim.note_hit(d, qb, hit);
    // The strip (engine gaps item 6): the hit he didn't see coming (where
    // the rusher was a beat before, outside his eyes on his read), its
    // force, the rusher going for the ball (his strip habit) and the
    // passer's own ball security against his level's typical starting
    // back's; the ball held out in his throwing motion comes out more
    // easily, and a wet one (`STRIP_SACK`). The old roll read his ball security raw and
    // a blind side by hand, and every sacker within two yards was seen.
    let carry = sim.agents[qb].a(Attr::BallSecurity);
    let typ_carry = super::synthetic::typical_starter(sim.level, Position::RB, Attr::BallSecurity);
    let strip = (1.0 + 1.15 * sim.lean(d, Tend::Strip)).max(0.1);
    let wet = sim.cond.wet_times(1.35) * (1.0 + 0.3 * sim.cond.cold_unused);
    let p_fumble = STRIP_SACK
        * if saw { 1.0 } else { STRIP_UNSEEN }
        * (force / (STRIP_SACK_FORCE * super::sim::hit_scale(sim.level, true)))
        * strip
        * clamp(1.0 + STRIP_BS * (typ_carry - carry), 0.4, 2.0)
        * if motion { STRIP_MOTION } else { 1.0 }
        * wet;
    sim.fight = vec![d];
    if sim.rng.chance(p_fumble) {
        sim.notes.forced_fumble = Some(sim.agents[d].id);
        let how = if motion { super::sim::FumbleHow::Throw } else { super::sim::FumbleHow::Sack };
        // The ball goes off with the pile.
        let (rq, rd) = (&sim.agents[qb], &sim.agents[d]);
        let pile = (rq.vel.scale(rq.mass) + rd.vel.scale(rd.mass)).scale(1.0 / (rq.mass + rd.mass));
        sim.fumble_going(qb, how, pile);
    } else {
        sim.progress = me.x.min(los);
        // The man who brings him down has the tackle; a second sacker is in
        // on it (an assist), as the NFL and the NCAA keep a shared sack.
        sim.notes.tacklers = sim.notes.sackers.clone();
        sim.notes.helped = false;
        sim.dead = true;
        sim.ball = Ball::Dead(me);
    }
    // The passer, the man who sacks him and the pile where he goes down
    // (engine gaps item 1).
    let passer = super::sim::PASSER_SHARE * if seen { 0.8 } else { 1.3 };
    sim.injury_check(qb, force, passer, Cause::Passer);
    sim.injury_check(d, hit, super::sim::TACKLER_SHARE, Cause::Tackling);
    let mass = sim.agents[qb].mass + sim.agents[d].mass;
    sim.pile_checks(qb, mass, force / mass);
}

// ------------------------------------------------------------- defense

fn defend(sim: &mut Sim, i: usize, s: &Snap, qb: usize, pass: &Option<Pass>, trail: &Trails, in_air: bool) {
    let t = sim.t;
    let job = sim.agents[i].job.clone();
    let carrier = sim.carrier();
    // The man returning an interception runs with it (the ball carrier's
    // step moves him). He used to chase himself here first, braking to a
    // stop every tick: 2 pick sixes in 999 NFL games, real 0.05 a team
    // game (minor bug 132).
    if carrier == Some(i) {
        return;
    }
    // Beaten clean at the line (`jam_at_line`): off balance as his man
    // comes off the release and goes by, he can't get after him (or the
    // ball) until he has his feet back under him.
    if let Job::Man { target, .. } = job
        && t < sim.agents[i].hold_until
        && let Job::Route { release_delay, .. } = sim.agents[target].job
        && t >= release_delay
    {
        sim.steer(i, V2::default());
        return;
    }
    // Still fooled by a play fake (scheme-fit item 3): until he reads the
    // pass he plays the run he is shown, with the back carrying out the
    // fake as the runner (the rush, the fill and the alley below).
    let fooled = t < sim.agents[i].fooled_until
        && sim.fake.is_some()
        && carrier == Some(qb)
        && pass.as_ref().is_some_and(|p| p.thrown.is_none() && !p.scramble);
    let (carrier, pass_play, knows) =
        if fooled { (sim.fake, false, true) } else { (carrier, pass.is_some(), t >= sim.agents[i].read_at) };
    // On a toss he goes with the back from his first step out, not with the
    // quarterback who still has the ball.
    let carrier = if knows && !pass_play && carrier == Some(qb) { sim.toss.or(carrier) } else { carrier };
    if let Some(spot) = bitten(sim, i) {
        let (me, vm) = (sim.agents[i].pos, sim.agents[i].vmax);
        sim.steer(i, (spot - me).norm().scale(vm));
        return;
    }
    // His part of the option until he sees where the ball went.
    if super::option::play_duty(sim, i, qb) {
        return;
    }
    // Once the ball is caught or handed off and he has seen it, he chases.
    if let Some(c) = carrier {
        let handed = c != qb || pass.as_ref().is_some_and(|p| p.scramble || p.broken);
        let chase = handed && (knows || sim.agents[i].pos.dist(sim.agents[c].pos) < 4.0);
        // On a run, coverage players fit by their run-fit rules below.
        let fit = !pass_play && knows && matches!(job, Job::Man { .. } | Job::Zone { .. } | Job::Rush { .. });
        if chase && !fit && !matches!(job, Job::Escort) {
            if matches!(job, Job::Man { .. } | Job::Zone { .. }) && pass_play && c == qb {
                // Coverage players stay on their men a beat when the
                // quarterback breaks the pocket, then come up.
                if sim.agents[c].pos.x < s.los + 0.5 {
                    cover(sim, i, &job, s, qb, pass, trail);
                    return;
                }
            }
            sim.pursue(i, c);
            return;
        }
    }
    // The screen: the line lets him through too easily and the back leaks
    // out; a defender who reads it peels off for the back.
    // A bubble tagged on a run is read the same way, by everyone but the man
    // the passer reads.
    let shown = sim.screen.or(if sim.rpo_key == Some(i) { None } else { sim.tagged });
    // Once he has read it he keeps coming while the ball is in the air: a
    // rusher who had turned for the back went on to the passer again as the
    // ball left, and was no part of the play.
    if let Some(r) = shown
        && in_air
        && sim.agents[i].smell
    {
        sim.pursue(i, r);
        return;
    }
    if let (Some(r), Some(c)) = (shown, carrier)
        && c == qb
        && t > sim.screen_from + 0.35
        && matches!(job, Job::Rush { .. } | Job::Zone { .. } | Job::Man { .. })
    {
        let near = sim.agents[i].pos.dist(sim.agents[r].pos) < 13.0;
        // His Play Recognition against his level's typical starter's: a
        // high school linebacker reads a high school screen as a pro reads
        // a pro's.
        let typ = super::synthetic::typical_starter(sim.level, sim.player(i).position, Attr::PlayRecognition);
        let pr = sim.agents[i].a(Attr::PlayRecognition);
        if !sim.agents[i].smell
            && near
            && sim
                .rng
                .chance(SCREEN_READ * (if sim.tagged.is_some() { TAG_READ } else { 1.0 }) * (pr / typ).same_powi(2))
        {
            sim.agents[i].smell = true;
        }
        if sim.agents[i].smell {
            sim.pursue(i, r);
            return;
        }
    }
    // Plaster (lane EG7): once the passer has broken the pocket to throw
    // (the scramble drill) and a zone defender has read it (`PLASTER_READ`,
    // 0.1 s sooner a 10 points of Play Recognition over his level's typical
    // starter's), he takes the nearest receiver nobody has as his man, as
    // zone defenders are coached to when the play breaks down.
    if matches!(job, Job::Zone { .. })
        && let Some(ps) = pass.as_ref()
        && ps.thrown.is_none()
        && !ps.scramble
        && let Some((_, at)) = ps.extend
    {
        let pos_i = sim.player(i).position;
        let typ = super::synthetic::typical_starter(sim.level, pos_i, Attr::PlayRecognition);
        let read = clamp(PLASTER_READ - 0.01 * (sim.agents[i].a(Attr::PlayRecognition) - typ), 0.1, 1.0);
        if t >= at + read {
            let me = sim.agents[i].pos;
            let mut pick: Option<(usize, f64)> = None;
            for r in 0..sim.agents.len() {
                let a = &sim.agents[r];
                if a.side != 0 || !matches!(a.job, Job::Route { .. }) {
                    continue;
                }
                let taken =
                    sim.agents.iter().any(|d| d.side == 1 && matches!(d.job, Job::Man { target, .. } if target == r));
                let d = a.pos.dist(me) + if taken { 8.0 } else { 0.0 };
                if d < 15.0 && pick.is_none_or(|p| d < p.1) {
                    pick = Some((r, d));
                }
            }
            if let Some((r, _)) = pick {
                sim.agents[i].job = man_job(sim, i, r);
                let job = sim.agents[i].job.clone();
                cover(sim, i, &job, s, qb, pass, trail);
                return;
            }
        }
    }
    if in_air
        && t >= sim.agents[i].ball_react
        && let Ball::Air { to, arrive, .. } = sim.ball
    {
        // Break on the ball: everyone rallies to where it is going (a
        // safety reading the quarterback comes downhill at once). He drives
        // at the catch point to get there with the ball, as the receiver
        // does: at full speed while he can't make it in time, and never
        // slower than the speed that lands him there as it arrives. He used
        // to ease in as onto a spot he meant to stop on (`go_to`, slowing
        // from about 4 yards out), so a man the passer's window had arriving
        // at the ball came in a yard or more short: wide receivers were
        // contested on 13% of their targets (real 17%) and the gap at the
        // ball ran 1.4 yards wider than the passer read it.
        // A deep man in zone breaks on a ball thrown anywhere: it comes down
        // in his area or on its way to it, and nobody is behind him. The
        // rest break from the 25 yards a man breaks on a thrown ball from.
        // A deep man used to wait as the rest did, so a half safety 25 yards
        // and more from a deep ball to the sideline played on in his zone
        // for its first ticks (the Cover 2 deep lane, 2026-12-22).
        let d = sim.agents[i].pos.dist(to);
        if d < 25.0 || matches!(job, Job::Zone { deep: true, .. }) {
            let spot = feet_in(judged(sim, i, to, arrive, t));
            note_tracked(sim, i);
            let me = sim.agents[i].pos;
            let gap = me.dist(spot);
            let left = (arrive - t).max(DT);
            let pace = if matches!(sim.ball, Ball::Air { target: Some(r), .. } if has_him(sim, i, r)) {
                FIELD_PACE
            } else {
                BREAK_PACE
            };
            let speed = (gap / left).max(gap * BREAK_EASE).min(sim.agents[i].vmax * pace);
            sim.steer(i, toward(me, spot, gap).scale(speed));
            return;
        }
    }
    match job {
        Job::Rush { lane, contain, .. } => {
            // Rushes upfield or keeps contain (tendencies): an upfield edge
            // squeezes a run from deeper in the backfield (his pass rush is
            // in `rush_power` and the quarterback's escape lanes).
            let up = if contain != 0.0 { sim.lean(i, Tend::Upfield) } else { 0.0 };
            let deep = 1.0 * up.max(0.0);
            // The looper on a stunt waits a beat for the penetrator to cross.
            if t < sim.agents[i].hold_until {
                let me = sim.agents[i].pos;
                sim.go_to(i, v2(s.los + 0.4, me.y + clamp(lane - me.y, -1.0, 1.0)), 0.35);
                return;
            }
            // The zone read's read key (realism audit item 3, 2026-11-27):
            // from his first step until the ball is handed off or kept he
            // crashes flat down the line on the back's path or sits at the
            // edge and squeezes on the quarterback, his plan from the snap.
            if Some(i) == sim.read_key && !pass_play && t >= READ_SHOW {
                let me = sim.agents[i].pos;
                let q = sim.agents[qb].pos;
                let mesh = carrier == Some(qb) && matches!(sim.agents[qb].job, Job::Fake { .. });
                // The mesh ride holds him a beat after the ball goes: a man
                // who crashed keeps on his course after a keep, a man who sat
                // stays home after a handoff, until he sees who has it. A
                // man who crashed takes the back he crashed on; a man who sat
                // takes the quarterback who kept.
                let typ = sim.typical_passer(Attr::BallHandling);
                let sell = (SELL_PER_POINT * (sim.agents[qb].a(Attr::BallHandling) - typ)).same_exp();
                let held = sim.read_at > 0.0 && t < sim.read_at + MESH_HOLD * sell;
                let kept = !mesh && carrier == Some(qb);
                let given = carrier.is_some_and(|c| c != qb);
                let sit_aim = v2(s.los - sim.goal * 0.5, me.y + clamp(q.y - me.y, -0.3, 0.3));
                let crash_aim = v2(s.los - sim.goal * READ_CRASH_DEPTH, s.ball_y + 0.5 * s.call.dir);
                if mesh {
                    if sim.read_sit {
                        sim.go_to(i, sit_aim, 0.35);
                    } else {
                        sim.go_to(i, crash_aim, 1.0);
                    }
                    return;
                }
                if let Some(c) = carrier
                    && (kept && sim.read_sit || given && !sim.read_sit)
                {
                    sim.pursue(i, c);
                    return;
                }
                if held && kept {
                    sim.go_to(i, crash_aim, 1.0);
                    return;
                }
                if held && given {
                    sim.go_to(i, sit_aim, 0.35);
                    return;
                }
            }
            let q = match carrier {
                Some(c) => sim.agents[c].pos,
                None => sim.agents[qb].pos,
            };
            // Before the quarterback, go through the lane; keep contain.
            let me = sim.agents[i].pos;
            let pace = if pass_play { rush_pace(sim, i) } else { 1.0 };
            if (pass_play || fooled) && t < RUSH_START {
                return;
            }
            // Through the line first (the switch sits short of the aim point so
            // he never stalls easing into it), then at the quarterback.
            let target =
                if me.x > s.los - 1.0 { v2(s.los - 2.0, lane + contain * 1.2) } else { v2(q.x, q.y + contain * 0.8) };
            // On a run he squeezes his gap rather than rushing upfield.
            if !pass_play
                && knows
                && let Some(c) = carrier
            {
                // A lineman plays his gap at the line: he squeezes down
                // toward the run (an end keeps outside leverage) rather
                // than running up the field past it.
                let cp = sim.agents[c].pos;
                let behind = (s.los - cp.x) * sim.goal > 0.5;
                if behind && me.dist(cp) > 1.6 {
                    let x = s.los - sim.goal * (0.4 + deep.max(0.0));
                    let sq = if fooled { BOOT_SQUEEZE } else { 1.6 };
                    let y = clamp(cp.y + contain * 1.2, lane - sq, lane + sq);
                    let aim = v2(x, me.y + clamp(y - me.y, -3.0, 3.0));
                    let vm = sim.agents[i].vmax * 0.5;
                    let gap = aim - me;
                    sim.steer(i, if gap.len() > 0.6 { gap.norm().scale(vm) } else { gap.scale(2.0) });
                    return;
                }
                sim.pursue(i, c);
                return;
            }
            if me.x <= s.los - 1.0 {
                // Past the line he runs through the quarterback, not to him;
                // the contain man stays a step outside until he is close.
                let qv = sim.agents[qb].vel;
                let close = me.dist(q) < 2.5;
                let aim = v2(
                    q.x,
                    q.y + if close { 0.0 } else { contain * (0.8 + if sim.fake.is_some() { BOOT_HONOR } else { 0.0 }) },
                ) + qv.scale(0.3);
                // His burst on a pass rush (`rush_feet`).
                if pass_play && contain != 0.0 {
                    let keep = rush_feet(sim, i);
                    let vm = pace * sim.agents[i].vmax;
                    sim.steer(i, (aim - me).norm().scale(vm));
                    (sim.agents[i].tau, sim.agents[i].accel) = keep;
                    return;
                }
                let vm = pace * sim.agents[i].vmax;
                sim.steer(i, (aim - me).norm().scale(vm));
                return;
            }
            // His burst on a pass rush (`rush_feet`).
            if pass_play && contain != 0.0 {
                let keep = rush_feet(sim, i);
                sim.go_to(i, target, pace);
                (sim.agents[i].tau, sim.agents[i].accel) = keep;
                return;
            }
            sim.go_to(i, target, pace);
        }
        Job::Gap { y } => {
            let spot = v2(s.los + 1.0, y);
            sim.go_to(i, spot, 0.9);
        }
        Job::Spy => {
            // He mirrors the quarterback five yards off the line and comes
            // when he runs (topic 5.4).
            let q = sim.agents[qb].pos;
            if let Some(c) = carrier
                && (c != qb || q.x > s.los - 0.5 || !pass_play && knows)
            {
                sim.pursue(i, c);
                return;
            }
            let me = sim.agents[i].pos;
            let spot = v2(s.los + 5.0, me.y + clamp(q.y - me.y, -2.0, 2.0));
            sim.go_to(i, spot, 0.8);
        }
        Job::Man { .. } | Job::Zone { .. } => {
            if !pass_play && knows {
                // Run fit: linebackers fill, defensive backs come up to force.
                let c = carrier.unwrap_or(qb);
                let me = sim.agents[i].pos;
                let cp = sim.agents[c].pos;
                // Defensive backs fit the alley under control from wherever
                // they are (a safety rotated down too); a linebacker attacks.
                let back = matches!(sim.agents[i].label, "CB" | "NB" | "FS" | "SS");
                // Inside the 5 the end zone, not the call, puts every back
                // near the line (`align_defense` caps his depth at a yard
                // and a quarter of the room to the end line): the box fit's
                // own depth is past the goal line, so each keeps his fit in
                // the call rather than running at the ball (goal-line runs,
                // `goal_short`).
                let squeezed = goal_short(s) < SQUEEZED;
                let deep = matches!(job, Job::Zone { deep: true, .. })
                    || (me.x - s.los) * sim.goal > 9.0
                    || (back && ((me.x - s.los) * sim.goal > 5.0 || squeezed || sim.agents[i].fit == FIT_BACK));
                // A corner in man stays on his receiver (who may be faking a
                // route or blocking him) until the runner is clearly through.
                // When his man blocks instead of running a route, that is his
                // run key: he comes up to play the run.
                let on_wr = matches!(job, Job::Man { target, .. } if !matches!(sim.agents[target].job, Job::RunBlock { .. }) && (sim.agents[target].pos.y - s.ball_y).abs() > 8.0);
                if on_wr && (cp.x - s.los) * sim.goal < 3.0 {
                    cover(sim, i, &job, s, qb, pass, trail);
                    return;
                }
                if deep {
                    // The last line fits the alley: he comes down to about
                    // eight and a half yards and squares up, and only
                    // attacks once the runner is through the line.
                    // He comes down under control, taking his angle to the
                    // runner, and runs all out once the runner is through.
                    let pr = sim.agents[i].eye();
                    // A safety with a deep zone is the last line.
                    let post = matches!(job, Job::Zone { deep: true, .. });
                    // He keeps his fit to the end of the run, however near
                    // the line it takes him (`FIT_BACK`).
                    if back {
                        sim.agents[i].fit = FIT_BACK;
                    }
                    // A back rolled down into the box (inside 7 yards and 7.5
                    // to the side of the ball, the box count) is an extra run
                    // fitter (`BOX_FIT`). He fitted at 6.5 like any
                    // safety, so an eighth man in the box changed little
                    // (minor bug 136: 8-man boxes on neutral downs 3.85 a
                    // carry against 4.11 with 6, real 4.27 against 4.75).
                    // The force (minor bug 253): a back on the side the run
                    // goes wide to, once the runner is `FORCE_WIDE` yards
                    // outside the ball on his side, takes the box fit and
                    // attacks the edge, as a real force player turns a wide
                    // run back in; a deep zone stays the last line.
                    if !post && back {
                        let side = if me.y > s.ball_y { 1.0 } else { -1.0 };
                        if (cp.y - s.ball_y) * side > FORCE_WIDE {
                            sim.agents[i].force = true;
                        }
                    }
                    let boxed = sim.agents[i].force
                        || (!post && back && (me.y - s.ball_y).abs() < 7.5 && (me.x - s.los) * sim.goal < 7.0);
                    // The rest fit by their job in the coverage (lane SF9b,
                    // `deep_fit`): every deep back fitted at 9.75 and
                    // attacked at 4.75, coming down at 0.6 of his speed.
                    let (wait, fill, share) =
                        if boxed { (BOX_FIT.0, BOX_FIT.1, BOX_SHARE) } else { deep_fit(sim, i, s, cp, me, post) };
                    // His job's fit (S-B, scheme-fit item 20): 0.25 and 0.2
                    // yards a point of the read of the men the level's
                    // staffs list at his slot, whoever plays it.
                    let h = sim.agents[i].hit;
                    let (wait, fill) = (wait - 0.2 * h, fill - 0.25 * h);
                    // A misfit safety is late to the alley.
                    let (wait, fill) = if sim.agents[i].misfit { (wait + 2.0, fill + 2.0) } else { (wait, fill) };
                    // The goal line is the last line: no back fits behind
                    // it, he meets the runner short of it (goal-line runs,
                    // `goal_short`), and a man in the box short of the
                    // sticks too.
                    // A deep man has less field behind him the nearer the
                    // goal, so he waits shallower and comes sooner
                    // (`room_behind`).
                    let room = if boxed { 1.0 } else { room_behind(&FIT_ROOM, s.los) };
                    let (wait, fill) = (wait * room, fill * room);
                    let short = if boxed { stop_short(s) } else { goal_short(s) };
                    let (wait, fill) = (wait.min(short), fill.min(short));
                    let through = (cp.x - s.los) * sim.goal > wait - 0.02 * (pr - 50.0);
                    // Only a corner holds his outside leverage out wide; a
                    // safety comes down to fill the alley.
                    let corner = matches!(sim.agents[i].label, "CB" | "NB");
                    let wide = !sim.agents[i].force
                        && corner
                        && (me.y - s.ball_y).abs() > 12.0
                        && (cp.x - s.los) * sim.goal < 3.0;
                    if wide {
                        // A deep corner keeps outside leverage until it breaks.
                        let depth = s.los + sim.goal * 9.0;
                        let x = if (me.x - depth) * sim.goal > 0.0 { depth } else { me.x };
                        sim.go_to(i, v2(x, me.y + (cp.y - me.y) * 0.2), 0.6);
                    } else {
                        // A man nearer the line than his fit holds his
                        // depth (lane SF9b): the rotated-down safety, 7.2 to
                        // 9 yards deep (`ss_depth`), backed up to 9.75 on
                        // every run read.
                        let fx = s.los + sim.goal * (fill - 0.02 * (pr - 50.0));
                        let fx = if (me.x - fx) * sim.goal < 0.0 { me.x } else { fx };
                        let floor = if through { None } else { Some(fx) };
                        sim.pursue_cap(i, c, if through { 1.0 } else { share }, floor);
                    }
                } else if sim.agents[i].label == "LB"
                    && (s.los - cp.x) * sim.goal > 0.0
                    && me.dist(cp) > LB_COMES + 1.5 * sim.lean(i, Tend::Downhill)
                {
                    // A linebacker fills his gap: downhill to the line on the
                    // runner's side, where the blocks meet him, and he takes
                    // the runner on when he gets there (not in the backfield).
                    // He leaves the line for the runner only when he is
                    // nearly on him, from farther if he flies downhill (he
                    // went from four yards, and with backs at the real pace
                    // linebackers made 9.6 tackles for loss a season, real
                    // 5.3; `LB_COMES`). His keys give him his
                    // own gap (`key_gaps`): he fills it at the line, or
                    // waits behind it for the cutback, until he sees the
                    // back leave it (`Sim::lane_at`, `Sim::read_lag`), and
                    // then he goes with him.
                    // A run more than 3 yards wide of him and going away: he
                    // flows over the top at full speed to where it turns up,
                    // holding his depth, so his speed is his range (L2,
                    // bug 306). On third and fourth down short he fills and
                    // flows short of the sticks (`lb_fill`).
                    let fit = sim.agents[i].fit;
                    let (fill, hold) = lb_fill(s, fit);
                    // On a play fake he steps down under control, still
                    // reading it, and slides with the back (`FAKE_STEP`).
                    if fooled {
                        let down = if (me.x - s.los) * sim.goal > fill { -FAKE_STEP * sim.goal } else { 0.0 };
                        let slide = FAKE_SLIDE * sim.agents[i].vmax;
                        sim.steer(i, v2(down, clamp((cp.y - me.y) * 2.2, -slide, slide)));
                        return;
                    }
                    // A misfit fills the wrong gap and sits in it until the
                    // runner is through the line (`misfit_gap`).
                    if sim.agents[i].misfit {
                        let gap = misfit_gap(sim, i, s, cp);
                        sim.go_to(i, gap, 1.0);
                        return;
                    }
                    let cv = sim.agents[c].vel;
                    let wide = (cp.y - me.y).abs() > 3.0;
                    if wide && cv.y * (cp.y - me.y).same_signum() > 1.5 {
                        sim.pursue_cap(i, c, 1.0, Some(s.los + sim.goal * hold));
                        return;
                    }
                    let keyed = matches!(fit, FIT_GAP | FIT_CUTBACK) && sim.t < sim.lane_at + sim.read_lag(i);
                    let y = if keyed { sim.agents[i].gap_y } else { me.y + clamp(cp.y - me.y, -2.5, 2.5) };
                    sim.go_to(i, v2(s.los + sim.goal * fill, y), 1.0);
                } else if sim.agents[i].label == "LB" && (s.los - cp.x) * sim.goal > 0.0 {
                    // A misfit stays in the gap he took, even with the runner
                    // near him (he isn't where the runner goes).
                    if sim.agents[i].misfit && sim.agents[i].gap_y != 0.0 {
                        let gap = misfit_gap(sim, i, s, cp);
                        sim.go_to(i, gap, 1.0);
                        return;
                    }
                    // Nearly on him with the runner still behind the line:
                    // he takes his angle but holds half a yard past the line
                    // and lets the runner come (he chased him into the
                    // backfield; minor bug 164).
                    let (_, hold) = lb_fill(s, sim.agents[i].fit);
                    sim.pursue_cap(i, c, 1.0, Some(s.los + sim.goal * hold));
                } else if back {
                    // A back near the line takes his angle to the runner but
                    // holds at the line and lets him come, as a linebacker
                    // does (goal-line runs): running at him into the
                    // backfield, near-line backs made three quarters of the
                    // NFL's losses inside the 5 (real 21%) and missed the
                    // rest.
                    sim.pursue_cap(i, c, 1.0, Some(s.los));
                } else {
                    sim.pursue(i, c);
                }
                return;
            }
            let rpo = pass.as_ref().is_some_and(|p| is_rpo_half(p.concept));
            if !knows && sim.agents[i].label == "LB" && !rpo {
                // A linebacker reads before he commits, run or pass alike: a
                // read step at his own depth, shuffling with the back he keys
                // (or the ball), rather than dropping or running to the back.
                let me = sim.agents[i].pos;
                let key = match job {
                    Job::Man { target, .. } if (sim.agents[target].pos.x - s.los) * sim.goal < -1.0 => {
                        sim.agents[target].pos.y
                    }
                    _ => sim.ball_pos().y,
                };
                // Sure of a pass he is on his way into coverage as he
                // reads (`SURE_DROP`), run or pass alike.
                let (deep, pace) = (SURE_DROP.0 * sim.pass_sure, 0.5 + SURE_DROP.1 * sim.pass_sure);
                sim.go_to(i, v2(me.x + sim.goal * deep, me.y + clamp(key - me.y, -2.0, 2.0) * 0.5), pace);
                return;
            }
            if pass_play && !knows {
                // Not yet sure after the run action of an RPO the
                // quarterback pulled: it pulls him toward the line. A man
                // defender on a wide receiver has his eyes on his man.
                let on_wide =
                    matches!(job, Job::Man { target, .. } if (sim.agents[target].pos.y - s.ball_y).abs() > 8.0);
                if rpo && !matches!(job, Job::Zone { deep: true, .. }) && !on_wide {
                    let me = sim.agents[i].pos;
                    let spot = v2(me.x - 1.5, me.y + (sim.agents[qb].pos.y - me.y) * 0.2);
                    sim.go_to(i, spot, 0.6);
                    return;
                }
            }
            cover(sim, i, &job, s, qb, pass, trail);
        }
        Job::Pursue => {
            if let Some(c) = carrier {
                sim.pursue(i, c);
            }
        }
        Job::Escort => escort(sim, i),
        _ => {}
    }
}

/// How far past the line a linebacker fills to on a run, and how far past
/// it he holds once he is nearly on the runner (yards, by his fit:
/// `LB_FILL`, `LB_HOLD`). On third and fourth down he plays the sticks:
/// he fills and holds a quarter yard short of the line to gain when that is
/// nearer, so the tackle he makes there is a stop (lane SF9, scheme-fit
/// item 8). Filling to 2.6 on third and 1, he met the back past the line to
/// gain: NFL backs made 74.7% of their designed runs on third and fourth
/// down and 2 or less (real 66.9%, nflverse 2024). Short of the sticks they
/// make 66.9% (to go 1: 69.9%, real 69.1%; to go 2: 58.7%, real 60.8%;
/// proposed, not confirmed). Quarterbacks' sneaks barely move (88.8% to
/// 88.2%, real 85.2%).
fn lb_fill(s: &Snap, fit: u8) -> (f64, f64) {
    let (fill, hold) = match fit {
        FIT_CUTBACK => (LB_CUTBACK, LB_HOLD),
        FIT_FLOW => (LB_CUTBACK, LB_FLOW),
        _ => (LB_FILL, LB_HOLD),
    };
    // The goal line is a line to gain on every down (goal-line runs): on
    // first and second and goal he filled 2.6 yards past the line, in the
    // end zone, and the runner scored or fell forward past him.
    let short = stop_short(s);
    (fill.min(short), hold.min(short))
}
/// How far past the line a run fit can meet the runner and still make a
/// stop: short of the goal line on every down and of the line to gain on
/// third and fourth.
fn stop_short(s: &Snap) -> f64 {
    if s.down < 3 { goal_short(s) } else { goal_short(s).min(s.togo - LB_STICKS).max(0.0) }
}
/// How far past the line a run fit can meet the runner and still stop him
/// short of the goal line: the goal a quarter yard nearer (`LB_STICKS`), the
/// most any linebacker's fill or back's fit reaches (goal-line runs lane).
/// Inside the 5 every back's alignment is squeezed to the line by the end
/// zone (`align_defense`), so the backs of the NFL test league ran at the
/// ball with no fit and made three quarters of the losses on runs there
/// (real 21%, nflverse 2023-25 with participation), and linebackers filled
/// into the end zone on first and second down: runs inside the 5 gained 0.85
/// a carry (real 1.06, the spot in whole yards as nflverse writes it) and
/// lost yards on 23% of carries (real 14%). Fitted to the goal line they
/// gain 1.15 and lose on 14% (proposed, not confirmed).
fn goal_short(s: &Snap) -> f64 {
    (goal() - s.los - LB_STICKS).max(0.0)
}
/// The run fits a man takes (`Agent::fit`): a back's from depth, a
/// linebacker's gap at the line, the cutback man's, and a linebacker's who
/// goes with the ball (the option). A man keeps his to the end of the run.
/// A back's used to be asked for tick by tick, only while he stood more than
/// 5 yards past the line, so a safety rolled down (7 to 9 yards deep) lost
/// it on his way to it and ran at the line at full speed as a man with no
/// fit does, while the linebackers waited 2.6 yards back: safeties made 22%
/// of the stops for no gain on an NFL world's clubs (real 12%) and
/// linebackers 9% (26%), and 8 of the 10 leading tacklers were safeties
/// (blocks and tackles, 2026-12-25).
const FIT_BACK: u8 = 1;
const FIT_GAP: u8 = 2;
const FIT_CUTBACK: u8 = 3;
const FIT_FLOW: u8 = 4;

/// The gaps the linebackers fit on a designed run, handed out at the snap
/// by where they stand across the field: what a linebacker's keys (the
/// guards and the back's first steps) tell him is where the run is called.
/// The three lanes a back can take (`sim.rs`, `carry`) are the three gaps
/// to fill: the man farthest to the run's side has the bounce outside the
/// called hole, the next man the hole, and the last man the cutback behind
/// it, a step slower. Two linebackers have the hole and the cutback, one
/// the hole.
///
/// The triple option and the midline have no called hole: the reads settle
/// which of three men carries it. A linebacker plays the part he has there
/// (`option::play_duty`), and without one, or once he has seen where the
/// ball went, he waits where the cutback man does and goes with the ball.
/// With gaps by the fullback's hole the dive gained 4.2 yards (3.3 without)
/// and the pitch 11.0 (9.8), and the option offense 5.9 a carry (5.5; real
/// academies 5.3).
fn key_gaps(sim: &mut Sim, off_n: usize, hole: f64, dir: f64) {
    let mut lbs: Vec<usize> = (off_n..sim.agents.len())
        .filter(|&i| sim.agents[i].label == "LB" && matches!(sim.agents[i].job, Job::Man { .. } | Job::Zone { .. }))
        .collect();
    if sim.opt.is_some() {
        for i in lbs {
            sim.agents[i].fit = FIT_FLOW;
        }
        return;
    }
    lbs.sort_by(|&a, &b| (sim.agents[b].pos.y * dir).same_cmp(&(sim.agents[a].pos.y * dir)));
    let out = if hole >= sim.mood.snap_y { 1.0 } else { -1.0 };
    let gaps = [
        (hole + super::sim::BOUNCE_LANE * out, FIT_GAP),
        (hole, FIT_GAP),
        (hole - super::sim::BEND_LANE * out, FIT_CUTBACK),
    ];
    let gaps = match lbs.len() {
        1 => &gaps[1..2],
        2 => &gaps[1..],
        _ => &gaps[..],
    };
    for (k, i) in lbs.into_iter().enumerate() {
        let (gap, fit) = gaps[k.min(gaps.len() - 1)];
        sim.agents[i].fit = fit;
        // A man who misreads it finds his own wrong gap (`misfit_gap`).
        if !sim.agents[i].misfit {
            sim.agents[i].gap_y = gap;
        }
    }
}

/// Where a linebacker who misread his fit fills (realism audit item 3, the
/// second level): half a yard past the line in the gap `MISFIT_GAP` past
/// the runner on his first look at the run, or the false way on
/// misdirection, kept until the runner is through the line. He slid 2.5
/// yards for 0.8 s with his eyes on the runner and his fill kept, so the
/// gap he left closed behind him and a misread fit cost nothing: on world
/// seed 321's NFL clubs a back's run against a linebacker's misfit gained
/// 4.31 a carry and a clean one 4.39 (with the climber beaten and the
/// shed's floor, `sim.rs`, `LB_SLIP`, `SHED_FLOOR`). Committed, 4.50 and
/// 4.40, 10 or more on 10.7% and 9.5% of carries. Proposed, not confirmed.
fn misfit_gap(sim: &mut Sim, i: usize, s: &Snap, cp: V2) -> V2 {
    if sim.agents[i].gap_y == 0.0 {
        let dir = if misdirection(s) { -s.call.dir } else { s.call.dir };
        sim.agents[i].gap_y = cp.y + MISFIT_GAP * dir;
    }
    v2(s.los + sim.goal * 0.5, sim.agents[i].gap_y)
}
/// How far past the runner a misfit linebacker fills: a gap (proposed, not
/// confirmed).
const MISFIT_GAP: f64 = 2.5;

/// A linebacker's fill and hold past the line, and where the cutback man
/// waits (yards). He met the back at the line at half a yard and his stops
/// gained 1.5 yards (real 3.7; minor bug 164), so every linebacker waited at
/// 2.6 and 2.1 (bug 305), the depth the runner reaches once the line has
/// moved, and seldom met anyone at the line. With a gap each (`key_gaps`)
/// only the man at the hole or the bounce fills to the line and the cutback
/// man keeps the 2.6 (blocks and tackles, 2026-12-25; proposed, not
/// confirmed). `LB_FLOW` is the hold of a man who goes with the ball on the
/// option. The fill was 1.0 until first downs (2026-12-31): with the line no
/// longer driven back a linebacker a yard past it stood among the linemen
/// and was run past; real ones are 2.2 yards past it two seconds into a run.
/// 1.5 still met the runner within a yard of the line on 21% of the runs he
/// was tackled on and 1 to 3 yards past it on 18%; at 2.5 18% and 20% (real
/// 17% and 26%, `run_tracking.json`).
const LB_FILL: f64 = 2.5;
/// How near the runner is, in yards, when a linebacker leaves his fill for
/// him. 1.8 while he filled to a yard past the line; from 2.5 yards he came
/// too late, so linebackers ended 24% of the backs' runs and the line 47%
/// (real 28% and 41%). 28% now. Proposed, not confirmed.
const LB_COMES: f64 = 3.0;
const LB_HOLD: f64 = 0.5;
const LB_CUTBACK: f64 = 2.6;
const LB_FLOW: f64 = 2.0;
/// How far short of the line to gain he plays on third and fourth down
/// (lane SF9; proposed, not confirmed).
const LB_STICKS: f64 = 0.25;

/// A per-play draw for one player that needs no random stream: the same
/// player on the same snap gets the same number, so a decision made on
/// every tick holds for the whole play.
fn play_draw(sim: &Sim, i: usize, salt: u64) -> f64 {
    let mut z = (sim.agents[i].id as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((sim.los * 10.0) as u64)
        .wrapping_add(salt.wrapping_mul(0xD6E8_FEB8_6659_FD93));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// Jumping the route (topic 3.1, tendencies): when the quarterback commits
/// to a throw near him (his own man in man coverage, any route within
/// four and a half yards in zone), a route jumper breaks on it before the ball is
/// out. How often he gambles is his tendency; whether he guessed right is
/// his anticipation and read, and a planned double move or pump fake makes
/// the guess harder. Right, he breaks to the catch point and plays the
/// ball at once (an interception chance); wrong, he bit on the fake: he
/// drives for the break he guessed, his man turns it upfield past him (the
/// sight adjustment a receiver is taught against a jumper), the throw leads
/// the man deep, and the jumper needs a moment to plant and turn before he
/// can chase (trial 8: wrong guesses gave up no more big plays, because he
/// trailed his man three yards underneath all the way). His coach's
/// strictness and trust still decide whether he may (proposed, not
/// confirmed: chance a throw near him 0.07 at an average tendency, times
/// 1 + 4 lean, none below about 8; the turn takes 0.5-0.9 s by his
/// anticipation).
fn jump_route(sim: &mut Sim, i: usize, s: &Snap, qb: usize, pass: &Option<Pass>, man: Option<usize>) -> Option<V2> {
    // He gambles once a play.
    if sim.bites.iter().any(|b| b.0 == i) {
        return None;
    }
    let p = pass.as_ref()?;
    if p.thrown.is_some() {
        return None;
    }
    let (w, ..) = p.commit?;
    let me = sim.agents[i].pos;
    let wp = sim.agents[w].pos;
    if man.is_some_and(|m| m != w) || wp.dist(me) > 4.5 {
        return None;
    }
    if !freelance_ok(sim, i, s.strictness[1], s.trust[1][sim.agents[i].p]) {
        return None;
    }
    let lean = sim.lean(i, Tend::JumpRoutes);
    // Told to expect a route, he goes for it more, and guesses right when it
    // is the one he gets (`repeat`).
    let told = sim.sooner[w];
    // Sure the ball goes to this man, he goes for it more still.
    let fed = s.tac.expects.filter(|x| x.0 == sim.agents[w].p).map_or(0.0, |x| x.1);
    let eager = JUMP_TOLD * told.abs() + super::repeat::EXPECT_JUMP * fed;
    if play_draw(sim, i, 1) > clamp(0.07 * (1.0 + 4.0 * lean) * (1.0 + eager), 0.0, 0.9) {
        return None;
    }
    let antic = sim.agents[i].a(Attr::Anticipation);
    let pr = sim.agents[i].a(Attr::PlayRecognition);
    // Flaws and tools (individual practice), each as its points on his
    // anticipation: a passer who stares down a short throw, a corner's
    // bait coverage, a safety's robber bait in front of him.
    let short = (window(sim, qb, w).1.x - s.los) * sim.goal < 10.0;
    let stare = if short { -sim.craft_at(qb, crate::craft::Craft::StaresDown) } else { 0.0 };
    let bait = sim.craft_at(i, crate::craft::Craft::Bait) + sim.craft_at(i, crate::craft::Craft::RobberBait);
    // Peeks into the backfield (a corner's man coverage against double
    // moves and play action, and the run action of an RPO the quarterback
    // pulled).
    let fooled_by = s.tac.double_moves > 0.0 || sim.fake.is_some() || is_rpo_half(p.concept);
    let peeks = if fooled_by { sim.craft_at(i, crate::craft::Craft::Peeks) } else { 0.0 };
    let antic = antic + stare + bait + peeks;
    let p_right = clamp(
        0.35 + 0.012 * (antic - 60.0) + 0.006 * (pr - 60.0) - 0.25 * s.tac.double_moves + JUMP_RIGHT * told,
        0.1,
        0.9,
    );
    let right = play_draw(sim, i, 2) < p_right;
    let id = sim.agents[i].id;
    if sim.notes.tend.jump.is_none() {
        sim.notes.tend.jump = Some((id, right));
    }
    if !sim.notes.freelance.iter().any(|f| f.0 == id) {
        sim.notes.freelance.push((id, false));
    }
    // Right, he reads where the ball is going (the spot the quarterback
    // will lead his man to) and gets in front of it.
    let (_, spot, _) = window(sim, qb, w);
    let to_qb = (sim.agents[qb].pos - spot).norm();
    if right {
        return Some(spot + to_qb.scale(0.4));
    }
    let guess = wp + to_qb.scale(3.5) - sim.agents[w].vel.scale(0.8);
    sim.bites.push((i, guess, sim.t));
    // His man sees him bite and goes over the top.
    let goal = sim.goal;
    if let Job::Route { pts, next, settle, .. } = &mut sim.agents[w].job {
        // Over the top, but no deeper than any route: the end line.
        *pts = vec![v2((wp.x + 30.0 * goal).clamp(back_line() + 1.0, end_line() - 1.0), wp.y)];
        *next = 0;
        *settle = false;
    }
    Some(guess)
}

/// How much more often a man jumps a route he was told to expect, and how
/// much more often he is right, a second sooner that he reads it
/// (`repeat::sooner`; proposed, not confirmed).
const JUMP_TOLD: f64 = 10.0;
const JUMP_RIGHT: f64 = 2.0;

/// Seconds sooner (below nothing, later) defender `d` reads receiver `r`'s
/// route from the plays the staff told him to expect (`repeat`): a man who
/// knows the game makes more of it, and is fooled by less.
fn told(sim: &Sim, d: usize, r: usize) -> f64 {
    let x = sim.sooner[r];
    if x == 0.0 {
        return 0.0;
    }
    let ts = super::synthetic::typical_starter(sim.level, sim.player(d).position, Attr::PlayRecognition);
    let knows = clamp((sim.agents[d].eye() - ts) / 40.0, -0.6, 0.6);
    x * if x > 0.0 { 1.0 + knows } else { 1.0 - knows }
}

/// Where a zone defender plays receiver `r`, and the way he takes him to be
/// going, when he reads him `lead` seconds ahead (below nothing, behind)
/// and was `told` his route: he reads the break that much sooner, and on
/// the straight part he stays where he always plays it, as a man defender's
/// mirror does. Told wrong, he goes on the old way that much longer.
/// (Reading the straight part sooner too ran a deep man five yards deeper
/// and opened the curl and the dig in front of him.)
fn read_told(sim: &Sim, trail: &Trails, r: usize, lead: f64, told: f64) -> (V2, V2) {
    let at = lead + told;
    let (p, v) = if at < 0.0 && trail.ticks > 0 {
        trail.at(trail.ticks - 1 - ((-at / DT).round() as usize).min(trail.ticks - 1), r)
    } else {
        let (p, dir) = route_ahead(sim, r, at.max(0.0));
        (p, dir.scale(sim.agents[r].vel.len()))
    };
    (p - v.scale(told), v)
}

/// The plays the defense was told to expect (`repeat::watch`): how much
/// sooner it reads each receiver's route, and the help that shades to where
/// the play has hurt it. The deep man nearest the receiver who did it leans
/// across to him (a bracket you ordered on him already does), and the
/// underneath man nearest where he would break leans there.
fn sit_on_play(sim: &mut Sim, s: &Snap, roles: &[Option<ORole>], off_n: usize) {
    use super::repeat::{HELP_DEEP, HELP_NEAR, HELP_UNDER, sooner};
    let (PlayKind::Pass(c) | PlayKind::Rpo(_, c)) = s.call.kind else { return };
    if s.tac.watch.iter().all(|w| w.is_none()) && s.tac.ahead == 0.0 {
        return;
    }
    let f = s.call.formation;
    let concept = super::playbook::drawn(c, s.call.inside);
    for i in 0..off_n {
        if let Some(r) = roles[i] {
            sim.sooner[i] = s.tac.ahead + sooner(&s.tac.watch, &f, r, route_in(concept, &f, r), s.call.inside);
        }
    }
    for w in s.tac.watch.iter().flatten() {
        let Some(b) = w.man.and_then(|p| (0..off_n).find(|&k| sim.agents[k].p == p)) else { continue };
        let Some(role) = roles[b] else { continue };
        let at = sim.agents[b].pos;
        let out = if at.y >= s.ball_y { 1.0 } else { -1.0 };
        let route = route_in(super::playbook::drawn(w.concept as usize, s.call.inside), &f, role);
        let (pts, _) = short_field(route, s.los).points(at, s.los, out);
        let Some(&brk) = pts.first() else { continue };
        let near = |sim: &Sim, is_deep: bool, to: V2| {
            (off_n..sim.agents.len())
                .filter_map(|i| match sim.agents[i].job {
                    Job::Zone { deep, spot, .. } if deep == is_deep => {
                        Some((i, (spot.y - to.y).abs() + (spot.x - to.x).abs() * (!is_deep) as u8 as f64))
                    }
                    _ => None,
                })
                .min_by(|a, b| a.1.same_cmp(&b.1))
        };
        if s.tac.bracket != w.man
            && let Some((h, _)) = near(sim, true, at)
            && let Job::Zone { spot, .. } = &mut sim.agents[h].job
        {
            spot.y += HELP_DEEP * w.sure * (at.y - spot.y);
        }
        if let Some((h, d)) = near(sim, false, brk)
            && let Job::Zone { spot, .. } = &mut sim.agents[h].job
        {
            let pull = HELP_UNDER * w.sure * (-(d / HELP_NEAR).same_powi(2)).same_exp();
            *spot = *spot + (brk - *spot).scale(pull);
        }
    }
}

/// A route jumper who guessed wrong keeps going for the break he guessed
/// until he has planted and turned (see `jump_route`).
fn bitten(sim: &Sim, i: usize) -> Option<V2> {
    let &(_, spot, at) = sim.bites.iter().find(|b| b.0 == i)?;
    let turn = (0.9 - 0.008 * (sim.agents[i].a(Attr::Anticipation) - 40.0)).clamp(0.5, 0.9);
    (sim.t < at + turn).then_some(spot)
}

/// When a zone man has sorted out the routes around him, who is free and who
/// has stopped: with his read of the play when he reads zone like a pro, later
/// the less he does (`SORT_LATE`).
fn sorted_at(sim: &Sim, i: usize) -> f64 {
    let a = &sim.agents[i];
    let zone = 0.6 * a.a(Attr::ZoneCoverage) + 0.4 * a.eye();
    a.read_at + SORT_LATE * (SORT_SHARP - zone).max(0.0) / 10.0
}

/// How an underneath man takes the route he plays (`under_route`).
#[derive(Clone, Copy, PartialEq)]
enum Take {
    /// In his area, and nobody else has it.
    Free,
    /// Outside his area, and nobody has it.
    Beyond,
    /// In his area, with a mate on it already.
    Shared,
}

/// A mate in coverage has this route: he is within `HAS_ROUTE` of it, and
/// nearer it than this man.
fn has_mate(sim: &Sim, i: usize, r: usize) -> bool {
    let p = sim.agents[r].pos;
    let near = (sim.agents[i].pos.dist(p) - 0.5).min(HAS_ROUTE);
    near > 0.0
        && sim.agents.iter().enumerate().any(|(j, a)| {
            a.side == 1
                && j != i
                && matches!(a.job, Job::Zone { .. } | Job::Man { .. })
                && a.pos.dist_sq(p) < near * near
        })
}

/// The nearest route nobody has, `ZONE_LOOK` yards across from him at most
/// and short of `deep`.
fn loose_route(sim: &Sim, i: usize, los: f64, deep: f64) -> Option<usize> {
    let me = sim.agents[i].pos;
    let mut near = Nearest::default();
    for (r, a) in sim.agents.iter().enumerate().take_while(|(_, a)| a.side == 0) {
        if matches!(a.job, Job::Route { .. })
            && a.pos.x > los + 1.0
            && a.pos.x < deep
            && (a.pos.y - me.y).abs() < ZONE_LOOK
            && !has_mate(sim, i, r)
        {
            near.offer(r, a.pos.dist_sq(me));
        }
    }
    near.get()
}

/// The route an underneath man in zone plays, and how. He covers men, not
/// grass: once he has sorted the routes out (`sorted_at`), the deepest route in his area nobody
/// has, then the nearest short one, then a free route beside his area. With
/// every route near him taken he helps on the deepest in his area, as he did
/// on every snap before: two men walled one route while the one beside it ran
/// free (the free receivers lane, 2026-12-27).
fn under_route(sim: &Sim, i: usize, los: f64, threats: &[usize], spot: V2) -> Option<(usize, Take)> {
    let x = |r: usize| sim.agents[r].pos.x;
    let pick = |free: bool| {
        let open = |r: &usize| !free || !has_mate(sim, i, *r);
        // The deepest one past the short ones: he walls it and lets those
        // come to him.
        let deepest = threats.iter().copied().filter(|&r| x(r) > los + 3.5).filter(open);
        deepest.max_by(|&a, &b| x(a).same_cmp(&x(b))).or_else(|| {
            let far = |r: usize| sim.agents[r].pos.dist(spot);
            threats.iter().copied().filter(open).min_by(|&a, &b| far(a).same_cmp(&far(b)))
        })
    };
    if sim.t >= sorted_at(sim, i) {
        if let Some(r) = pick(true) {
            return Some((r, Take::Free));
        }
        if let Some(r) = loose_route(sim, i, los, spot.x + ZONE_BEHIND) {
            return Some((r, Take::Beyond));
        }
    }
    pick(false).map(|r| (r, Take::Shared))
}

fn cover(sim: &mut Sim, i: usize, job: &Job, s: &Snap, qb: usize, pass: &Option<Pass>, trail: &Trails) {
    cover_inner(sim, i, job, s, qb, pass, trail);
    // The end line: nobody covers anything behind it.
    let a = &mut sim.agents[i];
    let back = end_line() - 0.7;
    if (a.pos.x - back) * sim.goal > 0.0 && a.vel.x * sim.goal > 0.0 {
        a.vel.x = 0.0;
    }
}

fn cover_inner(sim: &mut Sim, i: usize, job: &Job, s: &Snap, qb: usize, pass: &Option<Pass>, trail: &Trails) {
    let t = sim.t;
    match *job {
        Job::Man { target, cushion, lag } => {
            // The end line behind his man (lane EG6): how much deep ball is
            // left, all of it `END_LINE_ROOM` yards off it and none at it.
            // As it goes he sits on the break sooner.
            let open = clamp((end_line() - sim.agents[target].pos.x - 1.0) / END_LINE_ROOM, 0.0, 1.0);
            let shut = 1.0 - open;
            let lag = lag - END_LINE_SIT * shut - told(sim, i, target);
            // He mirrors where he last saw his man going (topic 2): when the
            // receiver breaks, he is late by his reaction time.
            let now = sim.agents[target].vel.len();
            let (est, v) = if lag < 0.0 {
                // A lag below none (scheme-fit item 18) is the lag's mirror:
                // he reads the break before it comes. He plays his man where
                // his route will have him `-lag` seconds ahead, less the way
                // he will be going then, so on a straight stem he stays in
                // phase beside him, and before a break he turns onto the
                // break's line that much early.
                let (ahead, dir) = route_ahead(sim, target, -lag);
                let v = dir.scale(now);
                (ahead - v.scale(-lag), v)
            } else {
                let n = trail.ticks;
                let k = ((lag / DT).round() as usize).min(n.saturating_sub(1));
                let (p, v) =
                    if n > 0 { trail.at(n - 1 - k, target) } else { (sim.agents[target].pos, sim.agents[target].vel) };
                // He is late on where his man turns, not on how fast he runs:
                // speed he feels at once, direction he sees late.
                let v = if v.len() > 0.3 { v.norm().scale(now.max(v.len())) } else { sim.agents[target].vel };
                (p + v.scale(lag), v)
            };
            let me = sim.agents[i].pos;
            let inside = if est.y > s.ball_y { -0.6 } else { 0.6 };
            // The quick throws inside are what the end line leaves, so he
            // takes the inside away (lane EG6).
            let inside = inside * (1.0 + END_LINE_INSIDE * shut);
            let deep = est.x - s.los > 8.0;
            // Off coverage keeps a cushion until the receiver eats it up.
            // Before he has read the play, a man whose receiver isn't
            // releasing (he blocks, or stays in) keeps his cushion: he
            // doesn't come downhill on a blocker until he reads run.
            let releasing = sim.agents[target].vel.x * sim.goal > 1.0 || (est.x - s.los) * sim.goal > 1.5;
            let cush = if t < sim.agents[i].read_at && !releasing {
                cushion
            } else {
                (cushion - (t * 2.2)).max(if deep { 0.6 } else { 0.0 })
            };
            // The cushion is for a man running at him: once he has read the
            // route, it goes with his man's speed down the field, so he comes
            // up on one who has stopped (`CUSHION_RUN`).
            let cush = if t >= sim.agents[i].read_at && (est.x - s.los) * sim.goal > 1.5 {
                let least = if deep { 0.6 } else { 0.0 };
                least + (cush - least).max(0.0) * clamp(v.x * sim.goal / CUSHION_RUN, 0.0, 1.0)
            } else {
                cush
            };
            // Over the top has nowhere to land with the end line behind his
            // man, so he gives up the cushion and plays from underneath
            // (lane EG6).
            let spot = v2(est.x + cush * open - if deep { 0.3 } else { 0.0 } - END_LINE_UNDER * shut, est.y + inside);
            // A man still behind the line isn't running at anybody: he stays
            // over him on his own side of it until the ball is thrown there
            // or he reads the screen (`MAN_HOLD`).
            let spot = if (est.x - s.los) * sim.goal < 0.0 && !matches!(sim.ball, Ball::Held(h) if h == target) {
                v2(spot.x.max(s.los + MAN_HOLD), spot.y)
            } else {
                spot
            };
            // His man jogs: he has his eyes on the passer and cheats toward
            // the man the passer looks at.
            let spot = match pass.as_ref().and_then(|p| p.eyes()) {
                Some(e) if sim.agents[i].peek_at.is_some_and(|at| t >= at) => {
                    let to = sim.agents[qb].pos - me;
                    sim.agents[i].face = to.norm();
                    sim.agents[i].face_lock = t + 1.5 * DT;
                    let off = sim.agents[e].pos - spot;
                    if e == target { spot } else { spot + off.norm().scale(off.len().min(LOOK_OFF_LEAN)) }
                }
                _ => spot,
            };
            // A bust has already taken a teammate's man or area
            // (`assign_defense`, scheme-fit item 19).
            // He runs with his man's (lagged) velocity and closes the gap to
            // his spot on top of that.
            let want = v + (spot - me).scale(2.0);
            if let Some(j) = jump_route(sim, i, s, qb, pass, Some(target)) {
                let vm = sim.agents[i].vmax;
                sim.steer(i, (j - me).norm().scale(vm));
                return;
            }
            let top = sim.agents[i].vmax * FIELD_PACE;
            let want = if want.len() > top { want.norm().scale(top) } else { want };
            sim.steer(i, want);
            hand_fight(sim, i, target, s, pass);
        }
        Job::Zone { spot, deep, width, matched } => {
            // He sees the snap before he moves (`SNAP_SEEN`).
            if t < SNAP_SEEN {
                sim.steer(i, V2::default());
                return;
            }
            // A route that runs into him or past him is a hand fight too
            // (engine gaps item 23 of 2026-12-08): he reroutes it, rides it
            // or grabs it as it goes by, the man he is closest to.
            if fighting(sim) {
                let me = sim.agents[i].pos;
                let mut near = Nearest::default();
                for (r, a) in sim.agents.iter().enumerate().take_while(|(_, a)| a.side == 0) {
                    if matches!(a.job, Job::Route { .. }) {
                        let d = a.pos.dist_sq(me);
                        if d < FIGHT_REACH * FIGHT_REACH {
                            near.offer(r, d);
                        }
                    }
                }
                if let Some(r) = near.get() {
                    hand_fight(sim, i, r, s, pass);
                }
            }
            let me = sim.agents[i].pos;
            let q = sim.agents[qb].pos;
            // Threats in his area that he can see, on the stack (a list only
            // past 32, which an offense never has): the same men in the same
            // order as the list they used to go in.
            let mut threat_buf = [0usize; 32];
            let mut n_threats = 0usize;
            let mut spill: Vec<usize> = Vec::new();
            // A deep man reads each route where it is going (scheme-fit item
            // 12, `concept_lead`): in his area or out of it, and where he
            // sits under it, by where he sees it (`seen`, by agent).
            let lead = if deep { concept_lead(sim, i) } else { 0.0 };
            let mut seen = [V2::default(); super::sim::MAX_AGENTS];
            let mut seen_v = [V2::default(); super::sim::MAX_AGENTS];
            for r in 0..sim.agents.len() {
                let a = &sim.agents[r];
                // The offense comes first in `agents` (`run_snap` puts its
                // men in before the defense's, and nobody changes sides):
                // past it nobody runs a route into his area, and the rest
                // were all passed over (world speed lane).
                if a.side != 0 {
                    break;
                }
                if !matches!(a.job, Job::Route { .. }) {
                    continue;
                }
                // A better route runner's stem hides where he is going
                // (`zone_stem`): the deep man reads his route that much less
                // far ahead, or a beat behind him, where the man was and the
                // way he was going then, not his break since.
                let lead_r = if deep { lead - zone_stem(sim, i, r) } else { 0.0 };
                let told = if deep { told(sim, i, r) } else { 0.0 };
                let (ap, av) = if told != 0.0 {
                    read_told(sim, trail, r, lead_r, told)
                } else if lead_r < 0.0 && trail.ticks > 0 {
                    let k = ((-lead_r / DT).round() as usize).min(trail.ticks - 1);
                    trail.at(trail.ticks - 1 - k, r)
                } else if lead_r != 0.0 {
                    (route_read(sim, trail, r, lead_r), a.vel)
                } else {
                    (a.pos, a.vel)
                };
                seen[r] = ap;
                seen_v[r] = av;
                let in_zone = (ap.y - spot.y).abs() < width / 2.0 + 2.0
                    && if deep {
                        ap.x > s.los + 6.0 || ap.x > s.los + 1.5 && a.vel.x > 4.0
                    } else {
                        ap.x > s.los - 1.0 && ap.x < spot.x + 9.0
                    };
                // A deep defender keeps every route in his area: he reads
                // the releases from the snap and keeps them in his eyes and
                // over his shoulder, as a deep man is taught, so a vertical
                // that gets outside and behind his eyes on the passer is
                // still his. It used to be his only within 10 yards or in
                // his eyes, and a half safety lost a go route up the
                // sideline 12 yards outside him: he sat on his spot and the
                // ball came down 9.9 yards from anyone, on 6% of Cover 2's
                // throws 20+ yards in the air and 11% of Tampa 2's (the
                // Cover 2 deep lane, 2026-12-22). An underneath defender
                // feels a route going behind him (he reads the release and
                // hears the call) when it is close. The felt test goes first:
                // both tests are pure, and it often spares the vision cone's
                // arc cosine.
                if in_zone && (deep || (a.pos.x > me.x && a.pos.dist(me) < 10.0) || sim.sees(i, a.pos)) {
                    if n_threats < threat_buf.len() {
                        threat_buf[n_threats] = r;
                        n_threats += 1;
                    } else {
                        if spill.is_empty() {
                            spill.extend_from_slice(&threat_buf);
                        }
                        spill.push(r);
                    }
                }
            }
            let threats: &[usize] = if spill.is_empty() { &threat_buf[..n_threats] } else { &spill };
            // A sharp defender reads the quarterback's eyes; a looked-off one bites.
            let eyes = pass.as_ref().and_then(|p| p.eyes());
            // Pattern reading in zone (zone coverage with recognition) sets
            // how late he sees a break; anticipation sets how he leans to
            // the quarterback's eyes and jumps a route.
            let pr = 0.6 * sim.agents[i].a(Attr::ZoneCoverage) + 0.4 * sim.agents[i].eye();
            let antic = sim.agents[i].a(Attr::Anticipation);
            let mut target = spot;
            // A deep defender keeps a cushion that grows with the threat's
            // speed and runs with him (a speed turn) rather than waiting.
            let mut carry = V2::default();
            // How deep he sinks at least: his landmark, or once an outside
            // deep man has read a quick drop, his sit (`quick_read`).
            let floor_x = if deep && quick_read(sim, i, pass, spot) { spot.x.min(s.los + QUICK_SIT) } else { spot.x };
            // The outside deep man, a cornerback over a third or a quarter:
            // the sideline helps him, so he plays on the receiver, not over
            // him (`CORNER_CUSHION`).
            let outside = deep && width < 15.0 && matches!(sim.agents[i].label, "CB" | "NB");
            let has_read = t > sorted_at(sim, i);
            if deep {
                if let Some(&r) = threats.iter().max_by(|&&a, &&b| seen[a].x.same_cmp(&seen[b].x)) {
                    let rp = seen[r];
                    let rv = seen_v[r];
                    // The deepest route in his area has stopped in front of
                    // him: nothing is left to stay deep for, so he comes up
                    // on it (`CORNER_UP`).
                    let stopped = outside && has_read && rv.x < STOPPED;
                    let floor_x = if stopped { floor_x.min(rp.x + CORNER_UP) } else { floor_x };
                    let cushion = if stopped {
                        CORNER_UP
                    } else if outside {
                        CORNER_CUSHION + CORNER_CUSHION_RUN * rv.x.max(0.0)
                    } else {
                        1.5 + 0.4 * rv.x.max(0.0)
                    };
                    // Two verticals in his area: he splits them, leaning to the deeper.
                    // The two deepest past 8 yards, deepest first and an
                    // equal one behind the one met first, as the stable sort
                    // of the list they went in put them; kept on the stack
                    // (world speed lane).
                    let mut verts: [Option<V2>; 2] = [None, None];
                    let mut verts_v = [V2::default(); 2];
                    for k in threats.iter().copied().filter(|&k| seen[k].x > s.los + 8.0) {
                        let (p, pv) = (seen[k], seen_v[k]);
                        let first = verts[0];
                        match first {
                            Some(a) if p.x.same_cmp(&a.x).is_le() => {
                                if verts[1].is_none_or(|b| p.x.same_cmp(&b.x).is_gt()) {
                                    verts[1] = Some(p);
                                    verts_v[1] = pv;
                                }
                            }
                            _ => {
                                verts = [Some(p), first];
                                verts_v = [pv, verts_v[0]];
                            }
                        }
                    }
                    // Where across the field he keeps himself, and how fast
                    // that spot moves with the routes that set it.
                    let (ty, ty_v) = if let [Some(a), Some(b)] = verts {
                        // The same sum over the same two, in the same order.
                        let mean = [a, b].iter().map(|p| p.y).sum::<f64>() / 2.0;
                        (0.6 * mean + 0.4 * rp.y, 0.3 * (verts_v[0].y + verts_v[1].y) + 0.4 * rv.y)
                    } else {
                        (spot.y + (rp.y - spot.y) * 0.65, 0.65 * rv.y)
                    };
                    let (lo, hi) = (spot.y - width / 2.0, spot.y + width / 2.0);
                    let over = (rp.x + cushion).max(floor_x);
                    // The end line covers what is behind him (`DEEP_ROOF`): he
                    // stays in front of the ground he can run back to while a
                    // lob hangs, and takes a man who goes past him from
                    // underneath, on his side of the field.
                    let roof = (end_line() - DEEP_ROOF).max(rp.x - DEEP_UNDER);
                    let x = over.min(roof);
                    let past = DEEP_CARRY * clamp((over - x) / 2.0, 0.0, 1.0);
                    let ty = ty + (rp.y - ty) * past;
                    target = v2(x, ty.clamp(lo, hi));
                    // He matches the speed of the spot he keeps, down the
                    // field and across it, and lets the gap to it set how
                    // much faster or slower he goes, so he never stops on it
                    // and has to restart. He used to match only the
                    // vertical's speed down the field, so against a go route
                    // drifting to the sideline or a corner route a half
                    // safety trailed the spot by 2 yards across and was 6
                    // yards inside the receiver at the throw (a deep third
                    // 3; the Cover 2 deep lane, 2026-12-22). At the edge of
                    // his area the spot stops.
                    if rv.x > 3.0 {
                        let across = if ty <= lo || ty >= hi { 0.0 } else { ty_v };
                        carry = v2(rv.x, across).scale(0.9);
                    }
                } else {
                    target = v2(floor_x.max(me.x), spot.y);
                    // Nobody in his area: he goes over the nearest route
                    // nobody has.
                    if outside
                        && has_read
                        && let Some(r) = loose_route(sim, i, s.los, f64::MAX)
                    {
                        let p = sim.agents[r].pos;
                        target = v2(p.x + CORNER_UP + 1.0, spot.y + (p.y - spot.y) * 0.65);
                    }
                }
            } else if let Some((r, take)) = under_route(sim, i, s.los, threats, spot) {
                // He sits under a route at depth; a shallow one he comes up
                // on when nobody else has it, and only squeezes when a mate
                // does, keeping his depth for what comes behind him.
                // His eyes are on the quarterback, so he sees a break late:
                // he plays where the route was a beat ago (quicker for a
                // sharp reader). Within a level it reads at `ZONE_LAG` about
                // the level's typical starter at his position, down to
                // 0.05 s (minor bug 283: at 0.004 from 60 Zone Coverage
                // moved the catch rate allowed 0.01-0.09 of real starters'
                // spread).
                let pos_i = sim.player(i).position;
                let ts = |a: Attr| super::synthetic::typical_starter(sim.level, pos_i, a);
                let pr_s = 0.6 * ts(Attr::ZoneCoverage) + 0.4 * ts(Attr::PlayRecognition);
                // The end line covers what is behind them, so he sits on the
                // break sooner too, as a man defender does (`END_LINE_SIT`).
                let shut = 1.0 - clamp((end_line() - sim.agents[r].pos.x - 1.0) / END_LINE_ROOM, 0.0, 1.0);
                // The route runner's stem and break against his read
                // (`zone_stem`): a better one hides the break longer.
                let lag = clamp(
                    0.3 - 0.004 * (pr_s - 60.0) - ZONE_LAG * (pr - pr_s) + zone_stem(sim, i, r) - END_LINE_SIT * shut,
                    0.05,
                    0.6,
                );
                let n = trail.ticks;
                let k = ((lag / DT).round() as usize).min(n.saturating_sub(1));
                // What he knows of the routes himself, and what the Mike
                // calls out to him (`ROUTE_KNOWS`, `CALL_ROUTE`).
                let called = if sim.caller == Some(i) { 0.0 } else { CALL_ROUTE * sim.said };
                let known = clamp(ROUTE_KNOWS * sim.over(i, Attr::FootballIq) + called, -0.5, 0.5);
                let told = told(sim, i, r) + known;
                let (rp, rv) = if told != 0.0 {
                    read_told(sim, trail, r, -lag, told)
                } else if n > 0 {
                    trail.at(n - 1 - k, r)
                } else {
                    (sim.agents[r].pos, sim.agents[r].vel)
                };
                let under = rp + (q - rp).norm().scale(1.3);
                let lim = width / 2.0 + if take == Take::Beyond { 3.0 + ZONE_LEAVE } else { 3.0 };
                let floor = if rp.x > s.los + 3.5 {
                    s.los
                } else if take == Take::Shared {
                    (spot.x - 3.0).max(s.los + 2.0)
                } else {
                    (rp.x + 1.0).max(s.los + 2.0)
                };
                target = v2(under.x.clamp(floor, (spot.x + 6.0).max(floor)), under.y.clamp(spot.y - lim, spot.y + lim));
                // He moves with the route he is under (not easing into a spot
                // the receiver has already left).
                carry = rv.scale(0.9);
                // Match: a vertical in his area becomes his man.
                if matched && rv.x > 4.0 && rp.x > spot.x - 1.0 && rp.x < spot.x + 12.0 {
                    let inside = if rp.y > s.ball_y { -0.7 } else { 0.7 };
                    target = v2(rp.x - 0.3, rp.y + inside);
                    carry = rv;
                }
            } else {
                // Nothing in his area: he sinks under a vertical running
                // through it (a cloud corner carrying #1) until he hands it off.
                // Only the offense, which comes first (as above), and the
                // same pick as `min_by` on the distance (`Nearest`).
                let mut sink = Nearest::default();
                for (r, a) in sim.agents.iter().enumerate().take_while(|(_, a)| a.side == 0) {
                    if matches!(a.job, Job::Route { .. })
                        && (a.pos.y - spot.y).abs() < width / 2.0 + 1.0
                        && a.vel.x > 4.0
                        && a.pos.x > spot.x
                        && a.pos.x < spot.x + 14.0
                    {
                        sink.offer(r, a.pos.dist_sq(me));
                    }
                }
                if let Some(r) = sink.get() {
                    let rp = sim.agents[r].pos;
                    target = v2(rp.x - 1.5, rp.y + (q.y - rp.y).same_signum() * 0.8);
                }
            }
            // He reads the passer's throwing motion and breaks for the ball
            // before it is out (scheme-fit item 13, `motion_break`), his
            // eyes still on the passer.
            if deep && let Some(to) = motion_break(sim, i, qb, pass) {
                sim.go_to(i, to, 1.0);
                sim.agents[i].face = (q - me).norm();
                sim.agents[i].face_lock = t + 1.5 * DT;
                return;
            }
            if let Some(e) = eyes {
                let ep = sim.agents[e].pos;
                // Looked off (scheme-fit item 4): while the passer holds his
                // eyes off his first read, the defense leans to it as much
                // less as he holds them, none at all past a full look-off.
                let held = pass.as_ref().map_or(0.0, |p| p.look_off);
                if ep.dist(target) < 9.0 {
                    let lean = clamp(0.004 * (antic - 40.0), 0.0, 0.3) * (1.0 - held).max(0.0);
                    target = target + (ep - target).scale(lean);
                }
                // His eyes on the read across the field (`decoy`) pull a deep
                // man toward it, off the throw he wants, as much as he bites
                // (`look_bite`), as far as his feet take him while the
                // look-off lasts; with nobody across they only hold him. It
                // used to pull him toward the first read, often the throw, so
                // a better look-off gave up more picks, and at most 4 yards,
                // so a good passer's eyes moved him no more than the typical
                // one's (proposed, not confirmed).
                if deep
                    && held > 0.0
                    && let Some(dp) = pass.as_ref().and_then(|p| decoy(sim, p))
                {
                    let bite = look_bite(sim, i);
                    sim.craft_at(qb, crate::craft::Craft::PumpFake);
                    target.y += 0.3 * held * bite * (dp.y - target.y);
                }
                // Jumping the route (topic 3.1, tendencies): see `jump_route`.
                if !deep && let Some(j) = jump_route(sim, i, s, qb, pass, None) {
                    target = j;
                }
            }
            if super::sim::TRACE.load(std::sync::atomic::Ordering::Relaxed)
                && deep
                && ((t * 10.0).round() as i64) % 5 == 0
            {
                println!(
                    "ZONE t={t:.1} {} me ({:.1},{:.1}) spot ({:.1},{:.1}) w {:.1} threats {} target ({:.1},{:.1}) carry {:.1}",
                    sim.agents[i].label,
                    me.x,
                    me.y,
                    spot.x,
                    spot.y,
                    width,
                    threats.len(),
                    target.x,
                    target.y,
                    carry.x
                );
            }
            if carry.len() > 0.0 {
                let want = (target - me).scale(2.2) + carry;
                let full = sim.agents[i].vmax * FIELD_PACE;
                // Deep, he backs off at his own pace (`DEEP_DROP`) and only as
                // much faster as the route makes him.
                let vm = if deep { full.min(sim.agents[i].vmax * DEEP_DROP + carry.len()) } else { full };
                sim.steer(i, if want.len() > vm { want.norm().scale(vm) } else { want });
            } else {
                // Underneath with nothing to cover he drops under control,
                // his eyes on the routes (`DROP_PACE`).
                sim.go_to(i, target, if deep { DEEP_DROP } else { DROP_PACE });
            }
            // Keep facing the quarterback while dropping, unless he has
            // turned to run with a vertical.
            // A zone defender keeps his eyes on the quarterback, even when he
            // turns to run (he looks over his shoulder).
            sim.agents[i].face = (q - me).norm();
            sim.agents[i].face_lock = t + 1.5 * DT;
        }
        _ => {}
    }
}

/// The hand fight's window: past the release and before the ball is
/// usually out (EG5's, for man and zone alike).
fn fighting(sim: &Sim) -> bool {
    sim.t > 0.8 && sim.t < 2.6
}

/// How close a defender is to a receiver to have his hands on him (yards).
const FIGHT_REACH: f64 = 0.9;

/// Hand-fighting downfield can draw a flag, in man coverage on his man
/// and in zone on the route he is closest to: a hold, his hands to the
/// receiver's face (illegal use of hands), or past 5 yards a shove the
/// NFL's contact rule flags (illegal contact; college and high school have
/// no such rule, so there it is legal). One chance a tick close to him, the
/// same in man and zone, so how often each coverage draws one comes from
/// how long it spends on a receiver (engine gaps item 23 of 2026-12-08).
/// Real NFL 2023-25 (nflverse, flagged with the declined, NGS's man or zone
/// label): a man dropback 0.0293 together (holding 0.0182, contact 0.0082,
/// hands 0.0029) and a zone one 0.0091 (0.0039, 0.0036, 0.0017), 0.68 a
/// team game at real's 41% man; the engine's zone flags come out holds too
/// often and contact too rarely (`GAPS.md`).
fn hand_fight(sim: &mut Sim, i: usize, target: usize, s: &Snap, pass: &Option<Pass>) {
    // Only a dropback with the ball still in his hands can draw the flag, so
    // only there is the chance rolled: a roll on a run or after the throw
    // decided nothing and only moved the random stream, so the receiver's
    // route on a run changed the play through it (realism audit item 16's
    // tape: HS WR Away Route running).
    if !pass.as_ref().is_some_and(|p| p.thrown.is_none()) {
        return;
    }
    let me = sim.agents[i].pos;
    let rd = sim.agents[target].pos.dist(me);
    if rd < FIGHT_REACH
        && fighting(sim)
        && sim.rng.chance(
            HAND_FIGHT
                * sim.crew.holding
                * sim.mood.flags[1]
                * (0.886 + 0.7 * (10.0 - sim.trait20(i, Attr::Discipline)) / 14.0).max(0.1)
                * hold_body(sim, i),
        )
    {
        let (id, at) = (sim.agents[i].id, me.x);
        let past5 = (sim.agents[target].pos.x - s.los) * sim.goal > 5.0;
        let hands = clamp(1.0 - 0.02 * (sim.agents[i].a(Attr::HandUse) - 60.0), 0.5, 1.6);
        let kind = if sim.rng.chance(DEF_HANDS * hands) {
            Some(FoulKind::IllegalUseOfHands)
        } else if past5 && sim.rng.chance(CHUCK) {
            (s.rules.foul_book() == super::fouls::Fouls::Nfl).then_some(FoulKind::IllegalContact)
        } else {
            Some(FoulKind::DefensiveHolding)
        };
        if let Some(kind) = kind {
            sim.notes.fouls.push(Foul { kind, side: 1, player: id, at });
        }
    }
}

/// How much of a man the passer has to throw over to reach his receiver, 0 to
/// 1: a man in coverage near the receiver and on the ball's line, in full once
/// he stands `OVER_FRONT` yards on the passer's side of him, half of it level
/// with him and none behind him.
fn man_in_front(sim: &Sim, q: V2, r: usize) -> f64 {
    let at = sim.agents[r].pos;
    let line = (at - q).norm();
    let over = sim
        .agents
        .iter()
        .filter(|a| a.side == 1 && a.up(sim.t) && !matches!(a.job, Job::Rush { .. }))
        .map(|a| {
            let rel = at - a.pos;
            let (short, wide) = (rel.dot(line), rel.dot(line.perp()).abs());
            clamp(0.5 + 0.5 * short / OVER_FRONT, 0.0, 1.0)
                * clamp((OVER_NEAR - rel.len()) / (OVER_NEAR - 2.0), 0.0, 1.0)
                * clamp(2.0 - wide, 0.0, 1.0)
        })
        .fold(0.0, f64::max);
    (OVER_FULL * over).min(1.0)
}

/// Yards from a man to the ball over the last `BALL_IN` yards of its flight:
/// one standing in front of the receiver has it pass him before it gets there.
fn by_ball(p: V2, from: V2, to: V2) -> f64 {
    let dir = (to - from).norm();
    p.dist(to - dir.scale(clamp((to - p).dot(dir), 0.0, BALL_IN)))
}

/// What a man's side of the receiver is worth at the catch, × his play on the
/// ball: 1 level with him, up to `IN_FRONT` more a yard in front of him, where
/// the ball gets to him first, and `BEHIND` less a yard behind him, where the
/// receiver's body is in the way.
fn side_of(sim: &Sim, d: usize, r: usize, from: V2, to: V2) -> f64 {
    let ahead = clamp((sim.agents[r].pos - sim.agents[d].pos).dot((to - from).norm()), -1.0, 1.0);
    1.0 + ahead * if ahead > 0.0 { IN_FRONT } else { BEHIND }
}

enum Catch {
    Complete(f64),
    Incomplete { drop: bool, pbu: Option<u32>, sep: f64 },
    Intercepted(usize, f64),
}

/// A defender's hands on a ball he can play, read half against his level
/// (A10): the throws at a lower level are already worse, so a high school
/// ball hawk is a ball hawk among high school passers. Read raw, high
/// school defenses picked off 1.5% of throws against the NFL's 2.3%, where
/// real high school passers throw more interceptions, not fewer.
fn ball_hands(sim: &Sim, d: usize) -> f64 {
    use super::rules::trait_norm;
    let gap = trait_norm(crate::player::Level::NFL, Attr::Catching) - trait_norm(sim.level, Attr::Catching);
    sim.agents[d].a(Attr::Catching) + HANDS_LEVEL * gap
}

/// The share of the level gap a defender's hands are read against (A10).
const HANDS_LEVEL: f64 = 0.5;

/// A receiver's skill on a contested ball within his level (scheme-fit
/// item 6): his Contested Catch about his level's typical starter at his
/// position, in rating points. His jump and his frame already count at the
/// catch point (his reach against the defender's, `size_on_def`) and his
/// strength in the fight after it, so they stay out of it.
fn contest_edge(sim: &Sim, r: usize) -> f64 {
    let typ =
        super::roster_fit::typical_target(sim.level, sim.passer_league, sim.player(r).position, Attr::ContestedCatch);
    sim.agents[r].a(Attr::ContestedCatch) - typ
}

/// Contested balls at their real size (scheme-fit item 6): his skill on the
/// ball (`contest_edge`, with Highpointer and Late hands) takes this much a
/// point off the breakup's base. Wide receivers' catch rate on contested balls
/// has a true spread of 8.9 points between them (FTN charting 2022-24, 176
/// receiver seasons with 12 or more, the binomial noise taken out). On world
/// seed 1's NFL clubs (main b4c6206, game seeds 1-4) the engine's was 5.3
/// points, since the receiver's own skill never read in the breakup; at 0.02 it
/// is 9.8 (the test rosters, narrower in Contested Catch, 6.3). Read with his
/// Strength and Jumping as well, it took the world's clubs' breakups down 16%,
/// because their receivers carry 24 points more Strength than the typical
/// starter (proposed, not confirmed).
const CONTEST_PBU: f64 = 0.02;

/// A receiver's hands within his level (scheme-fit item 6): the miss on a
/// catchable ball falls this much a point of Catching about his level's typical
/// starter at his position. Receivers' drops a target have a true spread
/// between men of 0.54 points among wide receivers, 1.01 among tight ends and
/// 1.12 among backs (FTN charting 2022-24, men with 40 or more targets, the
/// binomial noise taken out). On world seed 1's NFL clubs (main b4c6206, game
/// seeds 1-4) the old 0.00095 a point from none gives 0.62, 0.57 and 0.59, of
/// which Catching alone spreads 0.34, 0.43 and 0.56, and this gives 0.70, 0.62
/// and 1.07, of which Catching alone spreads 0.55, 0.66 and 0.70 (a miss is a
/// drop only when he is open, so the open man drops more); 0.0029 gave 1.49,
/// 1.24 and 2.18 on one game seed (proposed, not confirmed).
const CATCH_HANDS: f64 = 0.0016;

/// How hard the ball comes decides how hard it is to hold: up to this pace,
/// yards a second, the open man's miss grows with the pace to the power
/// `SOFT_BEND`. A flip to a back comes in at 10, a short throw at 15, a ball
/// over the middle at 16 to 18. An open man used to miss about one ball in
/// ten at any depth; real ones miss 4.5% of screens, 6.5% of balls behind
/// the line, 8.7% to 5 yards and 10% at 5 to 9 (catchable throws nobody
/// contested, FTN charting with nflverse, NFL 2022-23). The college scoring
/// lane, 2026-12-23; proposed, not confirmed.
///
/// 24 since the ball's time in the air leaves the throwing motion out (the completions lane, 2026-12-29):
/// the same balls read a third faster, a flip at 12, over the middle at 20 to
/// 24.
const SOFT_BALL: f64 = 24.0;
const SOFT_BEND: f64 = 1.5;

/// A defender's reach to the ball at the catch point, in yards: height, jump
/// and arms (D1: the arms were left out, so a long corner played like a
/// short-armed one). Within the level the slope is `D_REACH_HEIGHT` and
/// `D_REACH_ARM` (minor bug 274); his level's typical man at his position
/// reaches what he did (0.012 and 0.02 an inch from 6'0 and 31.5 inches). A
/// route jumper who broke on the throw runs through the catch point at speed,
/// square to the ball, and reaches 0.6 yards more.
fn ball_reach(sim: &Sim, d: usize, broke: bool) -> f64 {
    let (typ_h, _, typ_arm) = super::synthetic::typical_body(sim.level, sim.player(d).position);
    1.05 + 0.012 * (typ_h - 72.0)
        + 0.02 * (typ_arm - 31.5)
        + D_REACH_HEIGHT * (sim.player(d).height - typ_h)
        + 0.004 * (sim.agents[d].a(Attr::Jumping) - 50.0)
        + D_REACH_ARM * (sim.player(d).arm - typ_arm)
        + if broke { 0.6 } else { 0.0 }
}

/// His coverage skill at the catch point is his job's (Man or Zone),
/// `BREAKUP_COVER` a point about his level's typical starter at his position
/// (minor bug 283: it was the better of the two at 0.004 from 60), with no
/// depth in his drop (individual practice) on a zone linebacker with the ball
/// behind him.
fn breakup_cover(sim: &mut Sim, d: usize, to: V2) -> f64 {
    let da = &sim.agents[d];
    let which = if matches!(da.job, Job::Man { .. }) { Attr::ManCoverage } else { Attr::ZoneCoverage };
    let cov = da.a(which);
    let behind = (to.x - da.pos.x) * sim.goal > 1.0;
    let zone_lb = which == Attr::ZoneCoverage && behind && da.label == "LB";
    let nodepth = if zone_lb { sim.craft_at(d, crate::craft::Craft::NoDepth) } else { 0.0 };
    BREAKUP_COVER * (cov + nodepth - typical_back(sim, which))
}

/// His hands on a ball he can reach, before the receiver's own fight for
/// it: coverage gets him there, his contested-catch skill (with `hp`, the
/// timing at the top, and a man who doesn't play the hands) and his jump get
/// it out (proposed, not confirmed). 0.39 from 0.42 since the hit at the
/// catch takes its share.
fn breakup_hands(sim: &mut Sim, d: usize, to: V2, hp: f64) -> f64 {
    let cov = breakup_cover(sim, d, to);
    let hp = hp + sim.craft_at(d, crate::craft::Craft::NoHands);
    let da = &sim.agents[d];
    let about = |a| da.a(a) - typical_back(sim, a);
    BACK_HANDS + cov + 0.003 * (about(Attr::ContestedCatch) + hp) + 0.003 * about(Attr::Jumping)
}

/// He has the ball in his eyes (scheme-fit item 15): facing it, or he saw
/// it leave the passer's hand and has had the time he needs to find it over
/// his shoulder as he runs to its spot (`find_ball`: `FIND_BALL` for his
/// level's typical starter, less for a better tracker, scheme-fit item 14)
/// since he broke on it, or since the release when he broke on the motion
/// before it. A man who felt the throw from his receiver's eyes and hands
/// plays it through the hands.
fn ball_in_eyes(sim: &Sim, d: usize, from: V2, release: f64) -> bool {
    eyes_on(sim, d, from, release, sim.t) > 0.0
}

/// Yards from the nearest defender on his feet to `p` (10 with none).
fn nearest_to(sim: &Sim, p: V2) -> f64 {
    let gap = (0..sim.agents.len())
        .filter(|&d| sim.agents[d].side == 1 && sim.agents[d].up(sim.t))
        .map(|d| sim.agents[d].pos.dist(p))
        .fold(f64::INFINITY, f64::min);
    if gap.is_finite() { gap } else { 10.0 }
}

/// A deep route has to get somewhere before it is thrown: a go, a fade or a
/// seam `VERTICAL_AT` yards past the line, a post or a corner within
/// `NEAR_BREAK` yards of its break, `EARLY` of a yard sooner a point of
/// Anticipation over his level's typical starter. Until then the passer wants
/// `UNRIPE_NEED` yards more of room and stays on the read. Real corners leave the
/// hand at 3.2 seconds with the receiver 11 yards deep and one in fifteen before
/// 2.4; the game threw half of them by then, 5 yards deep, to a spot 17 yards
/// down the field (real 21), and its fades at 2.1 seconds (NFL tracking 2022).
/// Inside the 25 the grass runs out and he throws them early. Proposed, not
/// confirmed.
const UNRIPE_NEED: f64 = 3.0;
const VERTICAL_AT: f64 = 6.0;
const NEAR_BREAK: f64 = 3.0;
const EARLY: f64 = 0.05;

/// How far receiver `r`'s deep route is from where it can be thrown, 0 (it is
/// there, or it is no deep route) to 1, for a passer `antic` points of
/// Anticipation over the typical starter.
fn unripe(sim: &Sim, r: usize, los: f64, antic: f64) -> f64 {
    if goal() - los <= 25.0 {
        return 0.0;
    }
    let me = &sim.agents[r];
    let Job::Route { name, pts, next, .. } = &me.job else { return 0.0 };
    let name: &str = name;
    let short = if name == Route::Go.name() || name == Route::Fade.name() || name == Route::Seam.name() {
        VERTICAL_AT - (me.pos.x - los)
    } else if *next == 0 && (name == Route::Corner(0.0).name() || name == Route::Post(0.0).name()) {
        me.pos.dist(pts[0]) - NEAR_BREAK
    } else {
        return 0.0;
    };
    clamp((short - EARLY * antic) / 2.0, 0.0, 1.0)
}

/// A receiver who reaches or lays out for a ball outside his frame has
/// nothing left to run with: going all the way for it (the last of the reach
/// `LUNGE_FREE` gives him) he is on the ground with it `LAID_OUT` of the time,
/// and otherwise keeps his feet but loses `BROKE_STRIDE` of his speed, both in
/// step with how far he went and a hundredth less a point of Body Control and
/// Balance over his level's typical starter. On the ground he is down in
/// college and high school, and in the NFL once a defender touches him
/// (`Sim::bounds`). He used to catch every ball he could get to in stride: 11
/// to 17% of the NFL's catches past 5 yards gained nothing after the catch,
/// real 29 to 35%. Proposed, not confirmed.
const LAID_OUT: f64 = 1.0;
const BROKE_STRIDE: f64 = 0.6;

/// What the catch cost his feet: `far` how much of his reach past his frame
/// he needed for it, 0 to 1 (`LAID_OUT`).
fn after_reaching(sim: &mut Sim, r: usize, far: f64) {
    if far <= 0.0 {
        return;
    }
    sim.notes.reached = true;
    let (level, pos) = (sim.level, sim.player(r).position);
    let over = |a: Attr| sim.agents[r].a(a) - super::synthetic::typical_starter(level, pos, a);
    let feet = (1.0 - 0.005 * (over(Attr::BodyControl) + over(Attr::Balance))).max(0.2);
    let cost = far * feet;
    if sim.rng.chance((LAID_OUT * cost).min(1.0)) {
        sim.agents[r].down_until = sim.t + super::sim::LOOSE_GETUP;
    } else {
        sim.agents[r].vel = sim.agents[r].vel.scale(1.0 - (BROKE_STRIDE * cost).min(1.0));
    }
}

/// The ball arrives (topic 1): who can get to it, and who catches it.
#[allow(clippy::too_many_arguments)]
fn catch_point(
    sim: &mut Sim,
    r: usize,
    to: V2,
    from: V2,
    release: f64,
    touch: f64,
    s: &Snap,
    trail: &Trails,
    ball_h: f64,
) -> Catch {
    // Through the lane: the ball passes defenders on its way. One who has
    // read the throw gets a hand to it when its flight comes within his
    // reach (undercut routes, tipped balls): standing for a flat ball, on
    // his jump for one over him, and not at all for one over his jump.
    let len = from.dist(to);
    let flight = (sim.t - release).max(0.1);
    for d in 0..sim.agents.len() {
        let a = &sim.agents[d];
        // A man still rushing the passer gets his hands to it only at the
        // line, as the batter (`batter`; scheme-fit item 16): his eyes are
        // on the passer because he is coming at him, not reading the
        // throw, and he is in or through a block. Read here as well, rushers
        // made 14% of the league's picks (real 4%, plus 5% by 3-4 outside
        // linebackers), 88% of them in a block, and broke up 1.7 throws a
        // 100 on top of the batted balls. One who read the screen and
        // peeled off for the back plays it like anyone in coverage.
        if a.side != 1 || !a.up(sim.t) || (matches!(a.job, Job::Rush { .. }) && !a.smell) {
            continue;
        }
        // When he has read it: he sees it out of the passer's hand, or finds
        // it as he breaks.
        let read = if a.saw_throw { release + ball_read(sim, d, r) } else { a.ball_react };
        let gp = sim.player(d);
        let standing = 0.82 * gp.height + gp.arm + 4.0;
        let jump = high_reach(sim, d, true);
        // Where on its way the ball is easiest to get a hand to: how near
        // his body it goes by, and how high.
        let mut best = (0.0, 0.0, 0.0);
        for step in 3..18 {
            let k = step as f64 * 0.05;
            let tk = release + k * flight;
            let idx = (tk / DT).round() as usize;
            if idx >= trail.ticks || tk < read {
                continue;
            }
            let bp = from + (to - from).scale(k);
            let gap = trail.at(idx, d).0.dist(bp);
            if gap > LANE_REACH || bp.dist(from) < 2.5 || bp.dist(to) < 1.5 {
                continue;
            }
            let high =
                OUT_OF_HAND + (ball_h - OUT_OF_HAND) * k + 0.5 * GRAVITY_INCHES * flight * flight * k * (1.0 - k);
            let up = clamp((jump - high) / (jump - standing).max(1.0), 0.0, 1.0);
            let chance = (1.0 - gap / LANE_REACH) * up;
            if chance > best.0 {
                best = (chance, tk, gap);
            }
        }
        let (chance, at, gap) = best;
        if chance <= 0.0 {
            continue;
        }
        let cov = a.a(Attr::ZoneCoverage).max(a.a(Attr::ManCoverage));
        let p_touch = LANE_TOUCH * chance * (0.5 + cov / 200.0) * if a.saw_throw { 1.0 } else { 0.35 };
        if sim.rng.chance(p_touch) {
            let id = a.id;
            let sep = nearest_to(sim, sim.agents[r].pos);
            let eyes = if a.saw_throw { at - read + LANE_EYES } else { 0.0 };
            let hold = holds(sim, d, eyes, gap / LANE_REACH, 0.0);
            if sim.rng.chance(hold) {
                return Catch::Intercepted(d, sep);
            }
            return Catch::Incomplete { drop: false, pbu: Some(id), sep };
        }
    }
    let ra = sim.agents[r].clone();
    let gp_h = sim.player(r).height;
    let gp_arm = sim.player(r).arm;
    let dr = ra.pos.dist(to);
    // His catch radius: frame, jump and reach, and body control to adjust
    // to a ball off his frame (proposed, not confirmed).
    // His jump and body control count on the passer's scale (`pro`, A7):
    // below the pro range the gap narrows, as nothing on the other side of
    // this test (the coverage) is read the same way. A high school
    // receiver's radius was a third smaller than a pro's, and 41% of high
    // school throws missed their man (22% in the NFL).
    // Height and arm length (minor bug 275): 0.0075 yard an inch and 0.01
    // within the level, about his level's typical man at his position,
    // whose radius stays what it was (0.015 and 0.02 an inch from 6'0 and
    // 32 inches).
    let (typ_h, _, typ_arm) = super::synthetic::typical_body(sim.level, sim.player(r).position);
    let radius = 0.95
        + 0.015 * (typ_h - 72.0)
        + 0.02 * (typ_arm - 32.0)
        + 0.0075 * (gp_h - typ_h)
        + 0.004 * (pro(ra.a(Attr::Jumping)) - 50.0)
        + 0.01 * (gp_arm - typ_arm)
        + 0.0015 * (pro(ra.a(Attr::BodyControl)) - 60.0);
    // His high point (D1): a ball put over his reach sails past him.
    let rec_reach = high_reach(sim, r, true);
    // Nearest defender to the ball, and the next nearest.
    let mut dd = f64::INFINITY;
    let mut dbest = None;
    let (mut dd2, mut d2nd) = (f64::INFINITY, None);
    for d in 0..sim.agents.len() {
        let a = &sim.agents[d];
        if a.side != 1 || !a.up(sim.t) {
            continue;
        }
        let x = by_ball(a.pos, from, to);
        if x < dd {
            (dd2, d2nd) = (dd, dbest);
            dd = x;
            dbest = Some(d);
        } else if x < dd2 {
            (dd2, d2nd) = (x, Some(d));
        }
    }
    // His separation as Next Gen Stats keeps it: the yards to the defender
    // nearest him (not the one nearest the ball) as it comes down. Read
    // from the man nearest the ball it ran 0.27 yards wide for wide
    // receivers, 0.5 to 0.7 on throws past 10 yards, where the man nearest
    // the spot is a safety coming over while the corner is on the
    // receiver's hip (lane "Bring receiver separation from speed to real").
    let sep = nearest_to(sim, ra.pos);
    let air = to.x - s.los;
    if super::sim::TRACE.load(std::sync::atomic::Ordering::Relaxed) {
        println!(
            "CATCH t={:.1} to ({:.1},{:.1}) rec ({:.1},{:.1}) dr {:.2} radius {:.2} nearest def {:.2} throw dist {:.1}",
            sim.t,
            to.x,
            to.y,
            ra.pos.x,
            ra.pos.y,
            dr,
            radius,
            dd,
            from.dist(to)
        );
    }
    // An open man can stop, come back or lay out for a loose ball; a
    // covered one can't, or the defender gets there first.
    let lunge = 1.3 + LUNGE_FREE * (dd - 1.5).clamp(0.0, 4.0);
    // Past the end line is out of bounds too (it used to be caught there,
    // and red zone passes went for touchdowns half again as often as real).
    let over_him = ball_h > rec_reach + 2.0;
    // A man out of bounds can't make the catch (goal-line passing lane):
    // it is a ball he can't get, and the defenders keep their play on it.
    let out = ra.pos.x > end_line() || ra.pos.y < 0.0 || ra.pos.y > width();
    if to.y < -0.5 || to.y > width() + 0.5 || to.x > end_line() + 0.5 || dr > radius + lunge || over_him || out {
        // Off target: a ball his man can't get to. The defenders at the ball
        // still get their play on it, as at the catch point (the throw's
        // miss lane, 2026-12-08): the underthrown ball to the man trailing,
        // the overthrow to the man over the top. The nearest and the next
        // nearest, each once he has reacted, has the ball in his eyes and it
        // comes within his breakup reach and not over his high reach, touch
        // it by their closeness, their timing and their hands, and hold it
        // (`holds`) or knock it down with no receiver to fight them for it.
        // Real balls off target are where most picks and breakups come: FTN
        // charting (NFL 2022-24) has 87% of picks and 70% of breakups on
        // balls it calls uncatchable, 8.7% of those picked and 31% broken up.
        for (cand, dd) in [(dbest, dd), (d2nd, dd2)] {
            let Some(d) = cand else { continue };
            if sim.t < sim.agents[d].ball_react {
                continue;
            }
            let broke = sim.notes.tend.jump == Some((sim.agents[d].id, true));
            let d_reach = ball_reach(sim, d, broke);
            let eyes = if broke { sim.t - release } else { eyes_on(sim, d, from, release, sim.t) };
            let sees_ball = eyes > 0.0;
            if !sees_ball {
                continue;
            }
            let tip = d_reach + BREAKUP_REACH;
            if dd >= tip || ball_h > high_reach(sim, d, sees_ball) + 2.0 {
                continue;
            }
            let p_touch = clamp(timed(eyes) * (1.0 - dd / tip) * breakup_hands(sim, d, to, 0.0), 0.0, 0.95);
            if sim.rng.chance(p_touch) {
                let hold = holds(sim, d, eyes, dd / d_reach, 0.0);
                if sim.rng.chance(hold) {
                    return Catch::Intercepted(d, sep);
                }
                return Catch::Incomplete { drop: false, pbu: Some(sim.agents[d].id), sep };
            }
        }
        return Catch::Incomplete { drop: false, pbu: None, sep };
    }
    // Contest at the catch point: the nearest defender, then the next
    // nearest, each with his own play on the ball (scheme-fit item 15): the
    // man over the top of a long ball, or the second man of a bracket, who
    // used to get none when the first didn't end it.
    let (mut va_all, mut hp_r_all) = (0.0, 0.0);
    // Interference at the catch point, and by whom (`pi_contact`).
    let mut hinder: Option<(FoulKind, usize)> = None;
    for (nth, (cand, dd)) in [(dbest, dd), (d2nd, dd2)].into_iter().enumerate() {
        let Some(d) = cand else { continue };
        let da = sim.agents[d].clone();
        let reacted = sim.t >= da.ball_react;
        // A route jumper who broke on the throw runs through the catch
        // point at speed, square to the ball: more reach, and a real chance
        // to pick it (proposed, not confirmed).
        let broke = sim.notes.tend.jump == Some((da.id, true));
        let d_reach = ball_reach(sim, d, broke);
        // Size at the catch point (D1): each man's highest reach is his
        // standing reach plus the jump he has left at his speed, against
        // how high the ball arrives. On a ball at the chest it hardly
        // matters; on a ball up high the longer man wins it more often,
        // and a ball over the defender's reach is one he can't play.
        let eyes = if broke { sim.t - release } else { eyes_on(sim, d, from, release, sim.t) };
        let sees_ball = eyes > 0.0;
        let def_reach = high_reach(sim, d, sees_ball);
        let up_high = clamp((ball_h - 72.0) / 30.0, 0.0, 1.0);
        let va = clamp((rec_reach - def_reach) / 10.0, -1.5, 1.5) * up_high;
        let over_def = ball_h > def_reach + 2.0;
        // Highpointer on both sides: the timing at the top (five contested
        // catch points, only on a ball up high).
        let hp_d = sim.player(d).links.edge(&[Link::Highpointer]) * up_high;
        let hp_r = sim.player(r).links.edge(&[Link::Highpointer]) * up_high;
        let size_on_def = (-0.5 * va).same_exp() * if over_def { 0.3 } else { 1.0 };
        if nth == 0 {
            va_all = va;
            hp_r_all = hp_r;
        }
        // A breakup needs only a hand on the ball, so a man with the ball in
        // his eyes gets one `BREAKUP_REACH` past the reach he catches it in
        // (scheme-fit item 17).
        let tip = d_reach + if sees_ball { BREAKUP_REACH } else { 0.0 };
        if dd < tip && reacted {
            // His hands on the ball (`breakup_hands`).
            let hands = breakup_hands(sim, d, to, hp_d);
            let closeness = (1.0 - dd / d_reach).max(0.0);
            // The receiver's own skill on the ball takes `CONTEST_PBU` a
            // point off his hands (scheme-fit item 6), the timing at the top
            // and late hands with it.
            let late = sim.craft_at(r, crate::craft::Craft::LateHands);
            sim.notes.contested = true;
            let fight_edge = contest_edge(sim, r) + hp_r + late;
            // With the receiver off him nobody keeps him from the ball.
            let fight = if broke { 0.0 } else { fought_for(sim, d, r) };
            let free = 1.0 + (TOUCH_ALONE - 1.0) * (1.0 - fight);
            // A man who doesn't see the ball plays it through the receiver's
            // hands if he ran with him, or not at all.
            let with_him = sim.agents[d].in_phase || matches!(sim.agents[d].job, Job::Man { .. });
            let timing = if sees_ball {
                timed(eyes)
            } else if with_him {
                fight
            } else {
                0.0
            };
            let p_pbu = clamp(
                TOUCH
                    * side_of(sim, d, r, from, to)
                    * free
                    * timing
                    * (1.0 - dd / tip)
                    * (hands - CONTEST_PBU * fight_edge)
                    * size_on_def,
                0.0,
                0.9,
            );
            if sim.rng.chance(p_pbu) {
                if let Some(k) = pi_contact(sim, d, r, to, air, true, from, release) {
                    pi_flag(sim, k, d, r, to);
                }
                let hold = holds(sim, d, eyes, da.pos.dist(to) / d_reach, fight);
                if sim.rng.chance(hold) {
                    return Catch::Intercepted(d, sep);
                }
                return Catch::Incomplete { drop: false, pbu: Some(da.id), sep };
            }
            // His hit as the ball arrives (S-C): it can knock it loose.
            let p_hit = if closeness > 0.0 { hit_at_catch(sim, d, r, to, from, closeness) } else { 0.0 };
            if p_hit > 0.0 && sim.rng.chance(p_hit) {
                let force = sim.hit_force(d, r, 1.0);
                sim.note_hit(d, r, force);
                // Both men (engine gaps item 1): the receiver is defenseless.
                sim.injury_check(r, force, super::sim::CATCH_SHARE, Cause::Catch);
                sim.injury_check(d, force, super::sim::CATCH_HITTER_SHARE, Cause::Catch);
                // A hit on a defenseless receiver can draw a flag, read
                // from his Discipline like the other personal fouls, and
                // his temper (coach fire, item 4): targeting where the
                // level's rule has it.
                let disc = sim.trait20(d, Attr::Discipline);
                let wild = (1.0 + 0.7 * sim.lean(d, Tend::BigHit)).max(0.2);
                let held = super::fouls::hit_restraint(sim.fouls);
                if sim.rng.chance(CATCH_HIT_FOUL * (1.35 - disc / 20.0).max(0.2) * wild * sim.temper(d) * held) {
                    sim.hit_foul(d, to.x, HIGH_AT_CATCH, true);
                }
                return Catch::Incomplete { drop: false, pbu: Some(da.id), sep };
            }
        }
        if nth == 0 && dd < 1.4 {
            hinder = pi_contact(sim, d, r, to, air, false, from, release).map(|k| (k, d));
        }
    }
    // The catch itself.
    // A body catcher (individual practice): off his frame or with a man on
    // him, his hands read the flaw lower.
    let body = if dr / radius > 0.6 || dd < 1.4 { sim.craft_at(r, crate::craft::Craft::BodyCatcher) } else { 0.0 };
    let c = ra.a(Attr::Catching) + body;
    // His hands within the level (scheme-fit item 6): `CATCH_HANDS` a point
    // about his level's typical starter at his position, who keeps the old
    // catch (0.00095 a point from none).
    let c_ts = super::synthetic::typical_starter(sim.level, sim.player(r).position, Attr::Catching);
    // A soft ball is easier to hold (`SOFT_BALL`).
    let pace = len / flight.max(0.2);
    let soft = (pace / SOFT_BALL).min(1.0).same_powf(SOFT_BEND);
    let mut p = 1.0 - (0.15 - 0.00095 * c_ts - CATCH_HANDS * (c - c_ts)).max(0.012) * soft;
    let reach = dr / radius;
    // Inside his frame it is routine; reaching away from his body or
    // diving costs more the farther it is. (Gentler than it was: 28% of NFL
    // throws and 40% of FBS throws ended off target or out of reach,
    // against about 18-20% real off-target throws; proposed, not
    // confirmed.)
    // Body control keeps a ball away from his frame in his hands.
    if reach > 0.9 {
        // Length (Dynamic Links): the catch window, five body control
        // points on a ball away from his frame.
        let bc = ra.a(Attr::BodyControl) + sim.player(r).links.edge(&[Link::Length]);
        let adjust = clamp(1.0 - 0.005 * (bc - 60.0), 0.75, 1.25);
        // With nobody on him he gathers it (`STRETCH_FREE`).
        let free = clamp((dd - 1.0) / 2.5, 0.0, 1.0);
        let stretch = STRETCH_COVERED + (STRETCH_FREE - STRETCH_COVERED) * free;
        p *= 1.0 - stretch * adjust * clamp((reach - 0.9) / 1.6, 0.0, 1.0);
    }
    // Catching in a crowd is its own skill: contested catches, with the
    // strength and jump to win the ball. What the defender in the window
    // takes is his (scheme-fit item 17, `take` below).
    let mut take = 0.0;
    if dd < 1.4 {
        // The size edge at the top (D1) counts like eighteen points of the
        // fight per ten inches of reach, on a ball up high.
        // Late hands (individual practice) win the contested catch.
        let late = sim.craft_at(r, crate::craft::Craft::LateHands);
        sim.notes.contested = true;
        let fight = 0.5 * (ra.a(Attr::ContestedCatch) + hp_r_all + late)
            + 0.25 * ra.a(Attr::Strength)
            + 0.25 * ra.a(Attr::Jumping)
            + 18.0 * va_all;
        let plays =
            dbest.map_or(1.0, |d| if ball_in_eyes(sim, d, from, release) { 1.0 } else { fought_for(sim, d, r) });
        let side = dbest.map_or(1.0, |d| side_of(sim, d, r, from, to));
        let contest = HAND_IN * side * plays * (1.0 - dd / 1.4) * (1.25 - fight / 100.0);
        take = contest.max(0.0);
        p *= 1.0 - contest.min(0.0);
        // Over the middle with a hitter arriving, one who avoids contact
        // short-arms it (tendencies: contact willingness).
        let middle = (to.y - mid()).abs() < 9.0;
        if middle {
            p *= 1.0 - 0.12 * (1.0 - dd / 1.4) * (-sim.lean(r, Tend::Contact)).max(0.0);
        }
    }
    p *= s.cond.wet_times(0.97);
    p *= 1.0 - 0.03 * s.cond.cold_unused;
    let speed = from.dist(to) / (sim.t - release).max(0.2);
    // A hard ball on a short throw; a passer with touch takes something off
    // it (proposed, not confirmed).
    if speed > 24.0 && dr < 1.0 {
        p *= 1.0 - 0.015 * clamp(1.0 - 0.02 * (touch - 60.0), 0.4, 1.6);
    }
    // Interference: the defender's hinders the catch and is flagged when
    // it did (and now and then when he caught it anyway); the receiver's
    // push-off helps it and is flagged either way.
    match hinder {
        Some((FoulKind::PassInterference, _)) => p *= 1.0 - PI_HINDER,
        Some(_) => p += (1.0 - p) * OPI_HELP,
        None => {}
    }
    // The defender in the window gets his hand in first (scheme-fit item
    // 17): the share of the catch the contest takes is his breakup, where
    // it used to be a miss nobody was credited with, so linebackers and
    // backs broke up 4.9 throws a 100 against a real 8.2. Rolled ahead of
    // the catch, it is the same catch as one roll on both.
    let broken = take > 0.0 && sim.rng.chance(take);
    let caught = !broken && sim.rng.chance(p);
    if let Some((k, d)) = hinder
        && (k == FoulKind::OffensivePassInterference || !caught || sim.rng.chance(PI_CAUGHT))
    {
        pi_flag(sim, k, d, r, to);
    }
    if caught {
        after_reaching(sim, r, clamp((dr - radius) / lunge, 0.0, 1.0));
        Catch::Complete(sep)
    } else {
        // He heard footsteps (coach fire, item 5): a ball over the middle
        // with a man on him, a big hit still on his mind.
        if dd < 1.4 && (to.y - mid()).abs() < 9.0 && sim.agents[r].flinch >= FOOTSTEPS_TAG {
            sim.notes.fire.footsteps = Some(ra.id);
        }
        if broken && let Some(d) = dbest {
            let eyes = eyes_on(sim, d, from, release, sim.t);
            let stretch = sim.agents[d].pos.dist(to) / ball_reach(sim, d, false);
            let hold = holds(sim, d, eyes, stretch, fought_for(sim, d, r));
            if sim.rng.chance(hold) {
                return Catch::Intercepted(d, sep);
            }
            return Catch::Incomplete { drop: false, pbu: Some(sim.agents[d].id), sep };
        }
        // A ball off his hands can pop up to a defender close by.
        if let Some(d) = dbest
            && dd < 3.0
            && sim.rng.chance(TIP_PICK * (1.0 - dd / 3.0) * (0.5 + ball_hands(sim, d) / 100.0))
        {
            return Catch::Intercepted(d, sep);
        }
        let drop = reach < 0.8 && dd > 1.0;
        Catch::Incomplete { drop, pbu: None, sep }
    }
}

/// The chance a defender's hit at the catch knocks the ball loose (safety
/// proposal C, Cain's yes 2026-11-07; proposed, not confirmed in its
/// sizes): he has to arrive with the ball and closing fast; his Tackling,
/// Physicality, Strength and Big Hit habit, with a small part from his
/// weight over his position's typical man, against the receiver's
/// Contested Catch, Strength and hands and his contact habit. Mostly over
/// the middle and on a throw he saw coming; at most one in five. A little
/// comes off the hands breakups (`p_pbu`), so the league's breakups and
/// completions hold.
fn hit_at_catch(sim: &Sim, d: usize, r: usize, to: V2, from: V2, closeness: f64) -> f64 {
    let (da, ra) = (&sim.agents[d], &sim.agents[r]);
    let toward = (ra.pos - da.pos).norm();
    let closing = (da.vel.dot(toward) - ra.vel.dot(toward)).max(0.0);
    let speed = clamp((closing - 2.0) / 5.0, 0.0, 1.0);
    if speed <= 0.0 {
        return 0.0;
    }
    let power =
        0.35 * da.a(Attr::Tackling) + 0.25 * da.a(Attr::Physicality) + 0.2 * da.whole() + 0.2 * da.a(Attr::Pursuit);
    let hold = 0.5 * ra.a(Attr::ContestedCatch) + 0.25 * ra.a(Attr::Strength) + 0.25 * ra.a(Attr::Catching);
    let g = sim.player(d);
    let tw = super::synthetic::typical_body(sim.level, g.position).1;
    let mass = clamp(1.0 + 0.004 * (g.weight - tw), 0.8, 1.25);
    let style = (1.0 + 0.6 * sim.lean(d, Tend::BigHit) - 0.3 * sim.lean(r, Tend::Contact)).max(0.3);
    let middle = if (to.y - mid()).abs() < 9.0 { 1.0 } else { 0.35 };
    let sees = if da.face.dot((from - da.pos).norm()) > 0.0 { 1.0 } else { 0.6 };
    let p = closeness * speed * clamp(1.0 + 0.02 * (power - hold), 0.4, 1.8) * mass * style * middle * sees;
    p.min(0.2)
}

/// Pass interference by who draws it (C3, bug 299): real corners draw it
/// on 0.23% of their snaps (the engine's 0.07%), and the league about 0.42
/// a team game (the engine's 0.23), so corners three times and everyone
/// else in coverage half: corners land at about 0.21% and the league at
/// 0.39-0.40 (proposed, not confirmed).
fn pi_level(sim: &Sim, d: usize) -> f64 {
    if sim.player(d).position == crate::positions::Position::CB { 3.0 } else { 0.5 }
}

/// A defender's body in the hand fight downfield (corner proposal C3,
/// bug 301): real NFL corners 2018-2025 at the same draft slot hold 12%
/// more an inch of arm and 17% more per 10 lb, with the depth of target
/// held; about his level's typical man at his position, so the league's
/// total stays where Discipline and the crew put it.
fn hold_body(sim: &Sim, d: usize) -> f64 {
    let g = sim.player(d);
    let (_, typ_w, typ_arm) = super::synthetic::typical_body(sim.level, g.position);
    clamp((1.0 + HOLD_ARM * (g.arm - typ_arm)) * (1.0 + HOLD_WEIGHT * (g.weight - typ_w)), 0.5, 1.8)
}
const HOLD_ARM: f64 = 0.12;
const HOLD_WEIGHT: f64 = 0.017;
/// Pass interference rises 6% an inch of a corner's height (C3, the same
/// real corners, with the depth of target held: the tall man fights the
/// receiver's frame on the ball he can reach).
const PI_HEIGHT: f64 = 0.06;

/// Pass interference: a beaten defender who plays the man, not the ball.
/// Contact at the catch point that is interference, when the crew sees
/// it: the defender's (a trail man with his back to the ball plays through
/// the receiver's hands), or the receiver's push-off. `None` when it is
/// clean. The caller flags it (`pi_flag`): a defender's is a foul when it
/// hinders the catch (engine gaps lane EG5, item 27).
#[allow(clippy::too_many_arguments)]
fn pi_contact(
    sim: &mut Sim,
    d: usize,
    r: usize,
    to: V2,
    air: f64,
    broke_up: bool,
    from: V2,
    release: f64,
) -> Option<FoulKind> {
    // Only a pass thrown past the line can be interfered with (it was only
    // one thrown 4 yards past it, EG5).
    if air < 1.0 {
        return None;
    }
    let (da, ra) = (&sim.agents[d], &sim.agents[r]);
    let trailing = (to - da.pos).dot(to - ra.pos) > 0.0 && da.pos.dist(to) > ra.pos.dist(to);
    // Playing the ball or the man: a defender who has found the ball (his
    // eyes back to the passer, or turned and found it over his shoulder,
    // `ball_in_eyes`, as the catch point reads him) plays through the hands;
    // one who never found it plays through the man. It read which way his
    // body pointed at the catch, so once defenders drove at the catch point
    // to arrive with the ball (engine gaps item 14) every trailing man whose
    // run was turned by the receiver's body counted as back to the ball, and
    // NFL interference rose from 0.73 a team game to 1.37 (real 0.50; the
    // audit's item 16, 2026-12-09).
    let found = ball_in_eyes(sim, d, from, release);
    let disc = sim.trait20(d, Attr::Discipline);
    // Half again what it was: pass interference ran 0.27 a team game, real
    // about 0.42, offensive 0.05 against 0.17 (proposed, not confirmed).
    let base = if trailing && !found {
        0.8
    } else if trailing {
        0.33
    } else {
        0.075
    };
    let (typ_h, _, _) = super::synthetic::typical_body(sim.level, sim.player(d).position);
    let tall = clamp(1.0 + PI_HEIGHT * (sim.player(d).height - typ_h), 0.6, 1.6);
    let p = base
        * (1.35 - disc / 20.0)
        * sim.crew.pass_interference
        * sim.mood.flags[1]
        * if broke_up { 1.2 } else { 0.7 }
        * (PI_DEPTH.0 + air / PI_DEPTH.1)
        * tall
        * pi_level(sim, d);
    if sim.rng.chance(p) {
        Some(FoulKind::PassInterference)
    } else if sim.rng.chance(
        OPI_BASE * (1.3 - sim.trait20(r, Attr::Discipline) / 20.0) * sim.crew.pass_interference * sim.mood.flags[0],
    ) {
        Some(FoulKind::OffensivePassInterference)
    } else {
        None
    }
}

/// The flag for interference at the catch point (`pi_contact`): the
/// defender's on `d`, the receiver's push-off on `r`, at the catch point.
fn pi_flag(sim: &mut Sim, kind: FoulKind, d: usize, r: usize, to: V2) {
    let (side, who) = if kind == FoulKind::PassInterference { (1, d) } else { (0, r) };
    let id = sim.agents[who].id;
    sim.notes.fouls.push(Foul { kind, side, player: id, at: to.x });
}

/// A defender's interference takes this share off the catch it hinders,
/// and the crew flags this share of the ones caught anyway (the offense
/// declines them; real NFL 2021-25: 9% of flags declined). A push-off
/// gives the receiver this share of the catches he would have missed.
/// EG5, proposed, not confirmed.
const PI_HINDER: f64 = 0.6;
const PI_CAUGHT: f64 = 0.12;
const OPI_HELP: f64 = 0.3;
/// How the contact's chance grows with the throw's depth, a + air / b (it
/// was 0.6 + air / 40 from 4 yards: deep balls drew a third too few flags
/// and short ones half too few, against real NFL 2021-25 by air yards,
/// EG5), and the receiver's push-off a contested catch (0.029 before).
/// Sized again (it was 0.35 + air / 22) once defenders drove at the catch
/// point to arrive with the ball (engine gaps item 14), which put a man at
/// the ball on far more throws than the size was fitted on: the NFL test
/// league's flags a target by air yards now sit within a quarter of real's
/// in every band (1-5 yards 0.006, real 0.008; 31+ 0.039, real 0.043; the
/// audit's item 16). Sized a third time with the one-on-one deep ball
/// (2026-12-22, it was 0.05 + air / 32): the deep men who came to play
/// closer to the ball since had already put balls of 21 yards and more at
/// 1.4 times real's flags a target, and a corner on the hip who turns for
/// the ball is at it more often still. The push-off was 0.032 until its
/// typical man was the league's own (`Crew::standard`). Proposed, not
/// confirmed.
const PI_DEPTH: (f64, f64) = (0.17, 66.0);
const OPI_BASE: f64 = 0.028;
