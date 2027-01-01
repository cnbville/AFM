//! The stats database (topic 8). One source: every play is logged with who
//! did what and why, and every stat is computed from that log. Game lines
//! roll up into season and career totals.

use super::sim::{FoulKind, Injury, Move};
use crate::same::Same;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PlayType {
    Run,
    Pass,
    Sack,
    Scramble,
    Kneel,
    Spike,
    Punt,
    FieldGoal,
    ExtraPoint,
    TwoPoint,
    Kickoff,
    /// A pre-snap foul: no play.
    NoPlay,
}

/// One play in the log (8.1, 8.2).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PlayRecord {
    pub n: u32,
    pub quarter: u8,
    /// Seconds left in the quarter at the snap.
    pub clock: f64,
    /// Team index (0 home, 1 away) with the ball.
    pub offense: usize,
    pub down: u8,
    pub togo: f64,
    /// Yards from the opponent's goal line.
    pub yardline_100: f64,
    pub score: [i32; 2],
    pub kind: PlayType,
    pub call: String,
    /// The play caller's reason (plays and tactics topic 6.6).
    #[serde(deserialize_with = "crate::save::leaked")]
    pub call_why: crate::save::Text,
    pub defense_call: String,
    pub personnel: String,
    pub box_count: u8,
    pub blitz: bool,
    pub play_action: bool,
    pub coverage_man: bool,
    /// The route the target ran.
    #[serde(deserialize_with = "crate::save::leaked")]
    pub route: crate::save::Text,
    pub yards: f64,
    pub first_down: bool,
    pub touchdown: bool,
    /// The defense scored on the return (a pick six or a fumble return).
    pub defense_td: bool,
    pub turnover: bool,
    pub safety: bool,
    pub passer: Option<u32>,
    pub target: Option<u32>,
    pub complete: bool,
    pub interception: bool,
    pub carrier: Option<u32>,
    /// The men in on the tackle, the first man first; with `helped` the
    /// second is the scorer's helper (`tackled_by` leaves him out).
    pub tacklers: Vec<u32>,
    pub missed_tackles: Vec<(u32, u32)>,
    pub sackers: Vec<u32>,
    pub hits: Vec<u32>,
    pub pressures: Vec<u32>,
    pub pbu: Option<u32>,
    pub defender: Option<u32>,
    pub interceptor: Option<u32>,
    pub forced_fumble: Option<u32>,
    pub fumbled: Option<u32>,
    pub fumble_lost: bool,
    /// Yards past the line to where the targeted man stood when the ball
    /// came down, caught or not, as nflverse charts air yards (a throw
    /// away's or a batted ball's: where the ball was going).
    pub air_yards: f64,
    /// Yards past the line to where the ball came down: an overthrow lands
    /// past its man, out the back of the end zone too.
    #[serde(default)]
    pub ball_air: f32,
    pub yac: f64,
    pub before_contact: f64,
    pub time_to_throw: f64,
    pub separation: f64,
    pub throw_away: bool,
    pub drop: bool,
    pub pressured: bool,
    pub scramble: bool,
    pub out_of_bounds: bool,
    /// Wiped out by an accepted penalty: only its snaps and the penalty
    /// count, as in real box scores (nflverse calls it a no-play).
    pub nullified: bool,
    pub duration: f64,
    /// Special teams.
    pub kicker: Option<u32>,
    /// Who snapped a punt, a field goal or a try and who held the place
    /// kick, whatever they are listed at: a team without a long snapper on
    /// its roster (most high schools) has a lineman do it (`Side::snapper`,
    /// `Side::holder`). Never written: only film reads them, and it plays
    /// the game again (`film::tape`).
    #[serde(skip)]
    pub snapper: Option<u32>,
    #[serde(skip)]
    pub holder: Option<u32>,
    /// A punt's snap in seconds, from the snapper's hands to the punter's
    /// (0: not a punt). Never written: the draft boards' film reads it as the
    /// game is played (`world::grade::film`).
    #[serde(skip)]
    pub snap_time: f32,
    pub returner: Option<u32>,
    pub kick_distance: f64,
    pub return_yards: f64,
    pub kick_good: bool,
    pub touchback: bool,
    /// A single (the CFL's rouge) scored on this kick.
    #[serde(default)]
    pub single: bool,
    pub fair_catch: bool,
    pub inside20: bool,
    pub blocked: bool,
    pub kick_pressure: f64,
    /// (kind, team, player, yards, accepted)
    pub penalties: Vec<(FoulKind, usize, u32, f64, bool)>,
    /// Every block on the snap as it ended, whatever ended it
    /// (`Sim::log_block`). Plays kept before 2026-12-25 have only the blocks
    /// a man shed and those still on at the whistle. Charting counts a man's
    /// snap, not his blocks: `block_rep` and `beat_block` read it.
    pub blocks: Vec<Block>,
    /// The second man's part of each double team, the same way (none on
    /// plays kept before): the man in it is the first blocker's, in `blocks`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub help: Vec<Block>,
    /// Laterals on the play (engine gaps item 16).
    #[serde(default)]
    pub laterals: u8,
    pub rush_wins: Vec<(u32, Move, f64)>,
    /// Every move a pass rusher tried (his counter too); never written
    /// (minor bug 317, `film::tape`, `training::jobs`).
    #[serde(skip)]
    pub rush_moves: Vec<(u32, Move)>,
    /// The backs whose eyes read a blitzer for the pickup, on plays that keep
    /// frames only; never written (`film::tape`, `Notes::eyes_on_blitz`).
    #[serde(skip)]
    pub eyes_on_blitz: Vec<u32>,
    /// The men a defender had in man coverage at the snap, on plays that
    /// keep frames only; never written (`film::tape`, `Notes::manned`).
    #[serde(skip)]
    pub manned: Vec<u32>,
    /// The defenders who went after a thrown ball on their own read of where
    /// it comes down, on plays that keep frames only; never written
    /// (`film::tape`, `Notes::tracked`).
    #[serde(skip)]
    pub tracked: Vec<u32>,
    /// Every pass blocker with each rush move his block was weighed against,
    /// on plays that keep frames only; never written (`film::tape`,
    /// `Notes::weighed`).
    #[serde(skip)]
    pub weighed: Vec<(u32, Move)>,
    /// Who broke down or squared up in front of the ball carrier to tackle
    /// him, on plays that keep frames only; never written (`film::tape`,
    /// `Notes::broke_down`).
    #[serde(skip)]
    pub broke_down: Vec<u32>,
    /// The receiver had to reach past his frame for the ball he caught;
    /// never written (`film::tape`, `Notes::reached`).
    #[serde(skip)]
    pub reached: bool,
    /// The receiver fought a defender for the ball at the catch; never
    /// written (`film::tape`, `Notes::contested`).
    #[serde(skip)]
    pub contested: bool,
    /// The passer felt the rush from the pocket: a rusher was as near as he
    /// lets one come before he moves or breaks out; never written
    /// (`film::tape`, `Notes::felt_rush`).
    #[serde(skip)]
    pub felt_rush: bool,
    /// Who chased the ball carrier on an angle the play read (his Pursuit),
    /// on plays that keep frames only; never written (`film::tape`,
    /// `Notes::chased`).
    #[serde(skip)]
    pub chased: Vec<u32>,
    /// Who had two blockers on him at once, on plays that keep frames only;
    /// never written (`film::tape`, `Notes::doubled`).
    #[serde(skip)]
    pub doubled: Vec<u32>,
    /// Every man whose Motor the play read, on plays that keep frames only;
    /// never written (`film::tape`, `Notes::motor`).
    #[serde(skip)]
    pub motor: Vec<u32>,
    /// Every defender in a tackle fight on the carrier, on plays that keep
    /// frames only; never written (`film::tape`, `Notes::fought`).
    #[serde(skip)]
    pub fought: Vec<u32>,
    /// The blockers whose Discipline the play read as they were first
    /// beaten, on plays that keep frames only; never written (`film::tape`,
    /// `Notes::beaten`).
    #[serde(skip)]
    pub beaten: Vec<u32>,
    /// Every route a man was on in man coverage that got past the line, on
    /// plays that note them (`GameSetup::routes`): the draft grade's film
    /// (`world::grade::film`). Never written.
    #[serde(skip)]
    pub man_routes: Vec<ManRoute>,
    /// What each man was doing on a pass, on the same plays: a receiver his
    /// route's name, a man in coverage "man", "deep" or "under", a rusher
    /// "rush". Never written.
    #[serde(skip)]
    pub pass_jobs: Vec<(u32, &'static str)>,
    /// Reps a flaw or tool was in play (individual practice topic 4.4, the
    /// tape tags): (player, craft, -1 lost the rep, 0 in play, +1 won it).
    /// Read when the game ends, never stored (a game log or save stays the
    /// size it was).
    #[serde(skip)]
    pub craft: Vec<(u32, u8, i8)>,
    pub busts: Vec<u32>,
    pub freelance: Vec<(u32, bool)>,
    pub injuries: Vec<Injury>,
    /// Players on the field: offense then defense (or kicking then return).
    pub on_field: [Vec<u32>; 2],
    /// Fastest player on the play: (id, mph).
    pub top_speed: (u32, f64),
    pub ep_before: f64,
    pub epa: f64,
    pub wp_before: f64,
    pub why: String,
    /// Context for splits (8.3): the drive started after a turnover by the
    /// other team, and the score margin for the offense.
    pub after_turnover: bool,
    /// Garbage time: each side's step at the snap (0 = everyone in; see
    /// `garbage`), home then away.
    pub garbage: [u8; 2],
    /// A man from another position group was on the field because his own
    /// group was out of bodies (fix list 3.6).
    pub emergency: bool,
    /// What the players' tendencies did (`docs/design/tendencies.md`).
    pub tend: super::sim::TendNotes,
    /// Game day (section 9): you called the offense (1) or the defense (2).
    #[serde(default)]
    pub yours: u8,
    /// Your call was off the week's sheet (less practiced).
    #[serde(default)]
    pub off_sheet: bool,
    /// The staff's call you replaced.
    #[serde(default)]
    pub staff_call: String,
    /// A close call by the officials, and any review of it.
    #[serde(default)]
    pub officiating: Option<super::live::Officiating>,
    /// Across the field: the snap and where the throw's target stood as it
    /// came down (0 to 53.3, the offense's left high), for the pass chart.
    #[serde(default)]
    pub throw_y: Option<(f32, f32)>,
    /// A 4th down weighed by the model at the snap: the true win chance of
    /// going, punting and kicking (0 out of range), and the chance to
    /// convert.
    #[serde(default)]
    pub fourth: Option<[f32; 4]>,
    /// Timeouts left at the snap, home then away (None in games kept
    /// before lane 9), for the win chance.
    #[serde(default)]
    pub timeouts: Option<[u8; 2]>,
    /// The line chart (lane 9): your games' snaps only.
    #[serde(default)]
    pub line: Option<Box<super::chart::LineChart>>,
    /// Where the ball sat at the snap (update 2, G6, the self-scout): 0 not
    /// kept, 1 the left hash, 2 the right, 3 the middle, as the offense
    /// looks downfield.
    #[serde(default)]
    pub hash: u8,
    /// Snapped without a huddle (G1's tempo, for the Identity tab).
    #[serde(default)]
    pub hurry: bool,
    /// The defense's package (G15): 0 not kept, 1 base, 2 nickel, 3 dime,
    /// 4 goal line.
    #[serde(default)]
    pub dpers: u8,
    /// A punt or a kickoff: the return team showed the look a fake or a
    /// surprise onside kick waits for (G18).
    #[serde(default)]
    pub look: bool,
    /// A field goal, extra point or punt with a bad snap (the world
    /// reader's kicking counts).
    #[serde(default)]
    pub bad_snap: bool,
    /// Each man's spot on the snap, in `on_field` order: the offense's
    /// `ORole` and the defense's `DSlot`, as numbers (Data overhaul, lane
    /// NB4: where he lined up). Empty on kicks and on plays kept before.
    #[serde(default)]
    pub roles: [Vec<u8>; 2],
    /// A punt's or a kickoff's hang time in seconds (0: not kept).
    #[serde(default)]
    pub hang: f32,
    /// The freedom the quarterback had at the line (plays and tactics 3.3):
    /// 0 not kept (a kick, or a play kept before), 1 none, 2 a kill call,
    /// 3 full audibles. Read by the promises on usage.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub freedom: u8,
    /// Seconds from the snap to the first pressure (0: none, or not kept):
    /// Next Gen Stats' time to pressure.
    #[serde(default)]
    pub pressure_at: f32,
    /// Who rushed the passer on a dropback (scheme-fit lane SF8): bit `k`
    /// for the defense's man `k` in `on_field[1]` order, so a blitz is a
    /// rusher whose spot in `roles[1]` is off the line. 0 on runs, kicks and
    /// plays kept before.
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub rushed: u16,
    /// Who had a man in man coverage at the snap, on the same order as
    /// `rushed`: in a man call the free safety, a robber and a back with no
    /// receiver left play a zone (`scrimmage::assign_defense`), so the call
    /// alone doesn't say who was on a man. The tape shows a man's man
    /// coverage from it. 0 in zone, on kicks and on plays kept before.
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub in_man: u16,
    /// Who made the defense's calls on the snap, the Mike nearly always
    /// (`scrimmage::makes_the_call`): the tape shows his Communication from
    /// it. 0 on kicks and on plays kept before.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub caller: u32,
    /// Who rushed keeping contain on his side at the snap, on the same
    /// order as `rushed`: the engine reads a contain man's bend in his
    /// get-off and at the passer (`Sim::engage`, `scrimmage::sack_check`),
    /// and the tape shows it from here. Never written.
    #[serde(skip)]
    pub contain: u16,
    /// The concept families of the calls (`playbook::Family` as a number,
    /// plus one; 0 not kept): the offense's play and the coverage. Read
    /// when a practice's reps are counted by family (`training::practice`),
    /// never written.
    #[serde(skip)]
    pub families: [u8; 2],
    /// Snapped from under center: the engine check's read of a team's looks
    /// from week to week (`match_check`, `AFM_GASH`), never written.
    #[serde(skip)]
    pub under_center: bool,
    /// A practice drill's rep, not a team snap (`scrimmage::Drill::code`):
    /// 0 a team snap, 1 a 7-on-7, 2 a pass-rush one-on-one, 3 a receiver's
    /// one-on-one. Read when a practice is summed up, never written.
    #[serde(skip)]
    pub drill: u8,
    /// Each pass rusher's first contact with a blocker, in seconds after
    /// the snap: the get-off the Data section shows.
    #[serde(default)]
    pub contact: Vec<(u32, f32)>,
    /// The passer threw on the move (rolling out, off his spot): growth
    /// from results reads it for his throw-on-the-move rating.
    #[serde(default)]
    pub moving: bool,
    /// The passer left the pocket on the dropback (FTN's charting flag,
    /// lane EG7): he got outside the tackle box with the ball, or
    /// scrambled. Until lane D2 a break-out counted from the moment he
    /// decided to go, still inside the box.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub out_of_pocket: bool,
    /// Who the passer looked at first and why (lane D06, `first_look`).
    /// None for a run, a screen and a play from before 26 December 2026.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_look: Option<Box<super::first_look::FirstLook>>,
    /// What fire did on the play (coach fire): the big hit, the spark, the
    /// men it carried, footsteps and ejections. Empty on most plays.
    #[serde(default, skip_serializing_if = "super::sim::FireNotes::is_empty")]
    pub fire: super::sim::FireNotes,
    /// The play's first fumble (engine gaps items 4-7): how the ball came
    /// out, how far the man who came up with it took it and whether it
    /// went out of bounds; `recovered` is who came up with it. None on
    /// almost every play. A muffed punt keeps both (`FumbleHow::Muff`) but
    /// no `fumbled`: a muff is no fumble in the box score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fumble: Option<super::sim::FumbleNote>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovered: Option<u32>,
    /// The second tackler helped from a block the runner fell into (the
    /// front seven's share of tackles, `Sim::pile_credit`): the scorer's
    /// "(A, B)", a tackle for the first man and an assist for him. Only in
    /// games whose book has the form (`rules::helper_form`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub helped: bool,
    /// The blocker who sprang a designed run of `SPRUNG_RUN` yards or more
    /// (developer's loop DL12, `Sim::spring_watch`): his block held the
    /// last defender the carrier went by within `sim::SPRING_REACH` of
    /// him. None on shorter runs, on a run no block sprang (the back did it
    /// himself), on other plays and on plays kept before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprung: Option<u32>,
    /// Who drew a double team on a dropback (DL12): two blockers on him for
    /// 0.4 s or more in one pass block, as ESPN counts one
    /// (`chart::Rep::DOUBLE_TEAM`), on the same order as `rushed`. 0 on
    /// runs, kicks and plays kept before.
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub doubles: u16,
    /// Who a back or tight end chipped on his way out on a dropback (DL12),
    /// on the same order as `rushed`.
    #[serde(default, skip_serializing_if = "is_zero_u16")]
    pub chips: u16,
    /// Why the snap was the defensive coordinator's whatever his head coach
    /// had promised or asked for (`standing`): the goal line, short yardage
    /// or protecting a lead. None on most snaps, on kicks and on plays kept
    /// before.
    #[serde(default, skip_serializing_if = "super::standing::Excuse::is_none")]
    pub excuse: super::standing::Excuse,
    /// Who the quarterback read on an option, what each man did and whether
    /// he was right (option offense lane OP3): on the triple option, the
    /// midline, the zone read and the speed option. None on every other
    /// play and on plays kept before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<Box<super::option::OptionRead>>,
}

/// A route in man coverage as the ball came out (or as the passer gave up
/// on throwing it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ManRoute {
    pub receiver: u32,
    /// Who had him.
    pub man: u32,
    /// Yards between the two.
    pub apart: f32,
}

/// A designed run this long or longer keeps the block that sprang it
/// (`PlayRecord::sprung`): the box score's explosive run.
pub const SPRUNG_RUN: f64 = 10.0;

impl PlayRecord {
    pub fn new(n: u32, quarter: u8, clock: f64, offense: usize, kind: PlayType) -> PlayRecord {
        PlayRecord {
            n,
            quarter,
            clock,
            offense,
            down: 0,
            togo: 0.0,
            yardline_100: 0.0,
            score: [0, 0],
            kind,
            call: String::new(),
            call_why: "",
            defense_call: String::new(),
            personnel: String::new(),
            box_count: 0,
            blitz: false,
            play_action: false,
            coverage_man: false,
            route: "",
            yards: 0.0,
            first_down: false,
            touchdown: false,
            defense_td: false,
            turnover: false,
            safety: false,
            passer: None,
            target: None,
            complete: false,
            interception: false,
            carrier: None,
            tacklers: Vec::new(),
            missed_tackles: Vec::new(),
            sackers: Vec::new(),
            hits: Vec::new(),
            pressures: Vec::new(),
            pbu: None,
            defender: None,
            interceptor: None,
            forced_fumble: None,
            fumbled: None,
            fumble_lost: false,
            air_yards: 0.0,
            ball_air: 0.0,
            yac: 0.0,
            before_contact: 0.0,
            time_to_throw: 0.0,
            separation: 0.0,
            throw_away: false,
            drop: false,
            pressured: false,
            scramble: false,
            out_of_bounds: false,
            nullified: false,
            duration: 0.0,
            kicker: None,
            snapper: None,
            holder: None,
            returner: None,
            kick_distance: 0.0,
            return_yards: 0.0,
            kick_good: false,
            touchback: false,
            single: false,
            fair_catch: false,
            inside20: false,
            blocked: false,
            kick_pressure: 0.0,
            penalties: Vec::new(),
            blocks: Vec::new(),
            help: Vec::new(),
            laterals: 0,
            rush_wins: Vec::new(),
            rush_moves: Vec::new(),
            eyes_on_blitz: Vec::new(),
            manned: Vec::new(),
            tracked: Vec::new(),
            weighed: Vec::new(),
            broke_down: Vec::new(),
            reached: false,
            contested: false,
            felt_rush: false,
            chased: Vec::new(),
            doubled: Vec::new(),
            motor: Vec::new(),
            fought: Vec::new(),
            beaten: Vec::new(),
            man_routes: Vec::new(),
            pass_jobs: Vec::new(),
            craft: Vec::new(),
            busts: Vec::new(),
            freelance: Vec::new(),
            injuries: Vec::new(),
            on_field: [Vec::new(), Vec::new()],
            top_speed: (0, 0.0),
            ep_before: 0.0,
            epa: 0.0,
            wp_before: 0.5,
            why: String::new(),
            after_turnover: false,
            garbage: [0, 0],
            emergency: false,
            tend: Default::default(),
            yours: 0,
            off_sheet: false,
            staff_call: String::new(),
            officiating: None,
            throw_y: None,
            fourth: None,
            timeouts: None,
            line: None,
            hash: 0,
            hurry: false,
            dpers: 0,
            look: false,
            bad_snap: false,
            snap_time: 0.0,
            roles: [Vec::new(), Vec::new()],
            hang: 0.0,
            freedom: 0,
            pressure_at: 0.0,
            rushed: 0,
            in_man: 0,
            caller: 0,
            contain: 0,
            families: [0; 2],
            under_center: false,
            drill: 0,
            contact: Vec::new(),
            moving: false,
            out_of_pocket: false,
            first_look: None,
            fire: Default::default(),
            fumble: None,
            recovered: None,
            helped: false,
            sprung: None,
            doubles: 0,
            chips: 0,
            excuse: super::standing::Excuse::None,
            option: None,
        }
    }

    pub fn success(&self) -> bool {
        self.epa > 0.0
    }

    /// Success as the game page counts it (the 40/60/100 rule): 40% of the
    /// yards to go on first down, 60% on second, all of them on third and
    /// fourth, or a first down or touchdown, without a turnover.
    pub fn on_schedule(&self) -> bool {
        let need = match self.down {
            1 => 0.4 * self.togo,
            2 => 0.6 * self.togo,
            _ => self.togo,
        };
        !self.turnover && (self.touchdown || self.first_down || self.yards >= need)
    }

    /// The men who made the tackle: the helper a runner fell into in his
    /// block (`helped`) is in the box score, not here. What reads a tackle
    /// as the man's own work (growth from results, the tape's tags, the
    /// Data section's stops) reads this.
    pub fn tackled_by(&self) -> &[u32] {
        if self.helped { &self.tacklers[..self.tacklers.len().min(1)] } else { &self.tacklers }
    }

    /// A loss as a box score reads it. Yards go in the book whole, so a play
    /// that ends less than half a yard behind where it started is no gain.
    /// A tackle for loss and the Data section's havoc read it (realism audit
    /// item 3: any loss counted, even an inch, and three in ten of the
    /// engine's losses on runs are under half a yard).
    pub fn lost(&self) -> bool {
        self.yards <= -0.5
    }

    /// The tape's tags on flaws and tools in this play (individual
    /// practice topic 4.4): who, which, and whether he won the rep. A tag
    /// left undecided in the play (a hook outside the blocks) takes the
    /// play's outcome for his side.
    pub fn craft_tags(&self) -> impl Iterator<Item = (u32, crate::craft::Craft, bool)> + '_ {
        let good = self.success();
        self.craft.iter().filter_map(move |&(id, code, v)| {
            let c = crate::craft::Craft::from_index(code as usize)?;
            let won = match v {
                1 => true,
                -1 => false,
                _ => match self.side_of(id) {
                    Some(s) if s == self.offense => good,
                    Some(_) => !good,
                    None => return None,
                },
            };
            Some((id, c, won))
        })
    }

    /// Whether he got to the passer: a hurry, a hit or a sack, as the NFL's
    /// charters keep a pressure.
    pub fn got_to_passer(&self, id: u32) -> bool {
        self.pressures.contains(&id) || self.hits.contains(&id) || self.sackers.contains(&id)
    }

    /// Whether a block gave up a pressure: a pass block lost, and its man
    /// got to the passer. The second man of a double team gave up none: the
    /// man wasn't his.
    pub fn gave_up(&self, b: &Block) -> bool {
        b.2 && !b.3 && self.got_to_passer(b.1)
    }

    /// Whether a run block was lost to the tackle: the man it was on made
    /// the stop within `STOP_DEPTH` yards of the line, on the block or off
    /// it.
    fn stopped_by(&self, id: u32) -> bool {
        self.yards < STOP_DEPTH && self.tackled_by().contains(&id)
    }

    /// Whether a block was won: held to its end, and on a run or downfield
    /// the man it was on didn't make the stop at the line anyway.
    pub fn block_held(&self, b: &Block) -> bool {
        b.3 && (b.2 || !self.stopped_by(b.1))
    }

    /// The men who blocked on the snap, each once, in the order their first
    /// block ended.
    pub fn blockers(&self) -> Vec<u32> {
        first_seen(self.blocks.iter().chain(&self.help).map(|b| b.0))
    }

    /// The men a block was thrown on, each once.
    pub fn blocked_men(&self) -> Vec<u32> {
        first_seen(self.blocks.iter().map(|b| b.1))
    }

    /// A blocker's snap as charting keeps it, on the pass or the run (a
    /// screen's lineman has both): one rep however many men he took in turn,
    /// won when he lost none of them. None when he blocked nobody.
    pub fn block_rep(&self, id: u32, pass: bool) -> Option<BlockRep> {
        let mut rep: Option<BlockRep> = None;
        let own = self.blocks.iter().map(|b| (b, self.gave_up(b)));
        let help = self.help.iter().map(|b| (b, false));
        for (b, gave) in own.chain(help).filter(|(b, _)| b.0 == id && b.2 == pass) {
            let held = self.block_held(b);
            let x = rep.get_or_insert(BlockRep { held: true, win: true, pressure: false, hit: false, sack: false });
            x.held &= held;
            x.win &= !gave && (held || pass && b.4 >= PASS_WIN);
            x.pressure |= gave;
            x.sack |= gave && self.sackers.contains(&b.1);
            x.hit |= gave && self.hits.contains(&b.1);
        }
        rep.map(|x| BlockRep { hit: x.hit && !x.sack, ..x })
    }

    /// A blocked man's snap the same way: whether he beat a block thrown on
    /// him, shed or won, or made the stop at the line all the same. None
    /// when nobody blocked him.
    pub fn beat_block(&self, id: u32, pass: bool) -> Option<bool> {
        let mut on = self.blocks.iter().filter(|b| b.1 == id && b.2 == pass).peekable();
        on.peek()?;
        Some(on.any(|b| !self.block_held(b)))
    }

    /// Whether he beat a pass block inside `PASS_WIN` seconds: a pass rush
    /// win.
    pub fn beat_pass_block(&self, id: u32) -> bool {
        self.blocks.iter().any(|b| b.1 == id && b.2 && !b.3 && b.4 < PASS_WIN)
    }

    /// Every man who rushed the passer on a dropback, in id order: the
    /// `rushed` bits, with every man blocked on a pass, who pressured, hit
    /// or sacked for plays kept before them. Reading only the last three
    /// missed a blitzer nobody blocked who didn't get there, and read a
    /// blitz's pressures high (realism audit item 3, the pass rush). The
    /// Data section's pass-rush snaps and the locker room's rooms read it.
    pub fn rushers(&self) -> Vec<u32> {
        let mut v: Vec<u32> = self.defenders_in(self.rushed).collect();
        v.extend(self.blocks.iter().filter(|b| b.2).map(|b| b.1));
        v.extend(self.pressures.iter().copied());
        v.extend(self.hits.iter().copied());
        v.extend(self.sackers.iter().copied());
        v.sort_unstable();
        v.dedup();
        v
    }

    /// The defense's men whose bit is set in `bits` (`rushed`, `doubles`,
    /// `chips`), in `on_field[1]` order.
    pub fn defenders_in(&self, bits: u16) -> impl Iterator<Item = u32> + '_ {
        self.on_field[1].iter().take(16).enumerate().filter(move |&(k, _)| (bits >> k) & 1 == 1).map(|(_, &id)| id)
    }

    /// The team (0 home, 1 away) a player on the field plays for, or None
    /// when he was not on the field.
    pub fn side_of(&self, id: u32) -> Option<usize> {
        if self.on_field[0].contains(&id) {
            Some(self.offense)
        } else if self.on_field[1].contains(&id) {
            Some(1 - self.offense)
        } else {
            None
        }
    }
}

/// One man's part of one block (`PlayRecord::blocks`): blocker, defender,
/// pass, won, seconds it lasted, gave up pressure.
pub type Block = (u32, u32, bool, bool, f64, bool);

/// A blocker's snap (`PlayRecord::block_rep`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockRep {
    /// He lost none of his blocks.
    pub held: bool,
    /// The snap won as ESPN counts it: a pass block that lasts `PASS_WIN`
    /// seconds is won even if the man gets off it later, unless it gave up a
    /// pressure.
    pub win: bool,
    /// What he gave up to his own man: a pressure, and whether it was a hit
    /// or a sack.
    pub pressure: bool,
    pub hit: bool,
    pub sack: bool,
}

/// How long a pass block has to last to be won (ESPN's pass block and pass
/// rush win rates, on NFL Next Gen Stats tracking), in seconds.
pub const PASS_WIN: f64 = 2.5;

/// How far past the line a defender's tackle still beats the man blocking
/// him (ESPN's run stop win: a tackle within three yards of the line), in
/// yards.
pub const STOP_DEPTH: f64 = 3.0;

/// Each id once, in the order they first come.
fn first_seen(ids: impl Iterator<Item = u32>) -> Vec<u32> {
    let mut v = Vec::new();
    for id in ids {
        if !v.contains(&id) {
            v.push(id);
        }
    }
    v
}

/// One player's line for a game, a season or a career (8.3). Everything is
/// a count or a sum, so lines add up; rates are worked out when read.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StatLine {
    pub games: u32,
    pub snaps_off: u32,
    pub snaps_def: u32,
    pub snaps_st: u32,
    // passing
    pub att: u32,
    pub cmp: u32,
    pub pass_yds: f64,
    pub pass_td: u32,
    pub int: u32,
    pub sacked: u32,
    pub sack_yds: f64,
    /// Hits he took as he threw: with his sacks, every time he was put on
    /// the ground (a battered passer, Gen 2 D07).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub hit_throwing: u32,
    pub dropbacks: u32,
    pub pressured: u32,
    pub air_yds_att: f64,
    pub ttt: f64,
    pub pass_epa: f64,
    pub pass_success: u32,
    pub x_cmp: f64,
    pub big_time: u32,
    pub turnover_worthy: u32,
    pub pa_att: u32,
    pub pa_yds: f64,
    pub blitz_att: u32,
    pub blitz_yds: f64,
    pub deep_att: u32,
    pub deep_cmp: u32,
    pub throw_aways: u32,
    // rushing
    pub rush: u32,
    pub rush_yds: f64,
    pub rush_td: u32,
    pub rush_long: f64,
    pub ybc: f64,
    pub yaco: f64,
    pub forced_missed: u32,
    pub explosive_runs: u32,
    pub stuffs: u32,
    pub rush_success: u32,
    pub rush_first: u32,
    pub rush_epa: f64,
    pub scrambles: u32,
    pub scramble_yds: f64,
    /// A scramble's EPA (also in `rush_epa`), which EPA a dropback counts
    /// (minor bug 183, as nflfastR does).
    #[serde(default)]
    pub scramble_epa: f64,
    pub fumbles: u32,
    pub fumbles_lost: u32,
    // receiving
    pub targets: u32,
    pub rec: u32,
    pub rec_yds: f64,
    pub rec_td: u32,
    pub rec_long: f64,
    pub drops: u32,
    pub tgt_air: f64,
    pub yac: f64,
    pub sep_sum: f64,
    pub routes: u32,
    pub contested_tgt: u32,
    pub contested_rec: u32,
    pub rec_first: u32,
    pub rec_epa: f64,
    // blocking
    pub pb_snaps: u32,
    pub pb_wins: u32,
    pub pressures_allowed: u32,
    pub sacks_allowed: f64,
    pub rb_snaps: u32,
    pub rb_wins: u32,
    /// Designed runs of `SPRUNG_RUN` yards or more he sprang as a blocker
    /// (developer's loop DL12, `PlayRecord::sprung`).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub sprung: u32,
    // pass rush
    pub rush_snaps: u32,
    pub rush_wins: u32,
    pub sacks: f64,
    pub qb_hits: u32,
    pub hurries: u32,
    pub pressures: u32,
    pub speed_wins: u32,
    pub power_wins: u32,
    pub finesse_wins: u32,
    pub ttp_sum: f64,
    /// Dropbacks he drew a double team on and dropbacks a back or tight end
    /// chipped him (DL12, `PlayRecord::doubles`, `chips`).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub doubles: u32,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub chips: u32,
    // run defense and tackling
    pub tackles: u32,
    pub assists: u32,
    pub tfl: f64,
    pub stops: u32,
    pub missed: u32,
    pub forced_fumbles: u32,
    pub fumble_rec: u32,
    // coverage
    pub cov_snaps: u32,
    pub tgt_allowed: u32,
    pub cmp_allowed: u32,
    pub yds_allowed: f64,
    pub td_allowed: u32,
    pub ints: u32,
    pub pbus: u32,
    pub sep_allowed: f64,
    pub freelance: u32,
    pub freelance_won: u32,
    // special teams
    pub fg_att: [u32; 4],
    pub fg_made: [u32; 4],
    pub fg_long: f64,
    pub clutch_att: u32,
    pub clutch_made: u32,
    pub xp_att: u32,
    pub xp_made: u32,
    pub punts: u32,
    pub punt_yds: f64,
    pub punt_net: f64,
    pub punt_in20: u32,
    pub punt_tb: u32,
    pub hang_sum: f64,
    pub kickoffs: u32,
    pub ko_tb: u32,
    pub kr: u32,
    pub kr_yds: f64,
    pub kr_td: u32,
    pub pr: u32,
    pub pr_yds: f64,
    pub pr_td: u32,
    pub st_tackles: u32,
    // discipline
    pub penalties: u32,
    pub penalty_yds: f64,
    pub busts: u32,
    // grade: sum of per-play grades and plays graded (PFF style, -2 to +2)
    pub grade_sum: f64,
    pub graded: u32,
    pub top_speed: f64,
    /// The game's per-play grades by facet (Data overhaul item 11): the
    /// sum and the plays graded for each of `FACETS`, in turn. Only a
    /// game's line keeps it; season lines leave it empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facets: Option<Box<[f32; 20]>>,
}

/// The facets a play's grade falls under, PFF's (Data overhaul item 11).
pub const FACETS: [&str; 10] = [
    "passing",
    "running",
    "receiving",
    "pass blocking",
    "run blocking",
    "pass rush",
    "run defense",
    "coverage",
    "tackling",
    "special teams",
];

/// Facet numbers (`FACETS`).
pub mod facet {
    pub const PASS: usize = 0;
    pub const RUSH: usize = 1;
    pub const RECV: usize = 2;
    pub const PASS_BLOCK: usize = 3;
    pub const RUN_BLOCK: usize = 4;
    pub const PASS_RUSH: usize = 5;
    pub const RUN_DEF: usize = 6;
    pub const COVERAGE: usize = 7;
    pub const TACKLING: usize = 8;
    pub const SPECIAL: usize = 9;
}

/// The facet a penalty falls under: the job he had on the snap. The
/// passer's passing, a blocker's blocking, a runner's running, a target's
/// catching; on defense the rush, coverage or the run. A foul before the
/// snap goes to blocking or the rush (most are linemen's); proposed, not
/// confirmed.
fn foul_facet(r: &PlayRecord, id: u32, team: usize) -> usize {
    use facet::*;
    let dropback = matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble);
    let kick = matches!(r.kind, PlayType::Punt | PlayType::Kickoff | PlayType::FieldGoal | PlayType::ExtraPoint)
        || kick_no_play(r);
    if kick {
        SPECIAL
    } else if team == r.offense {
        if r.passer == Some(id) {
            PASS
        } else if let Some(b) = r.blocks.iter().find(|b| b.0 == id) {
            if b.2 { PASS_BLOCK } else { RUN_BLOCK }
        } else if r.carrier == Some(id) && r.kind == PlayType::Run {
            RUSH
        } else if dropback && r.target == Some(id) {
            RECV
        } else if dropback || r.kind == PlayType::NoPlay {
            PASS_BLOCK
        } else {
            RUN_BLOCK
        }
    } else if r.kind == PlayType::NoPlay
        || dropback && (r.pressures.contains(&id) || r.blocks.iter().any(|b| b.1 == id && b.2))
    {
        PASS_RUSH
    } else if dropback {
        COVERAGE
    } else {
        RUN_DEF
    }
}

impl StatLine {
    pub fn add(&mut self, o: &StatLine) {
        macro_rules! add {
            ($($f:ident),*) => { $( self.$f += o.$f; )* };
        }
        add!(
            games,
            snaps_off,
            snaps_def,
            snaps_st,
            att,
            cmp,
            pass_yds,
            pass_td,
            int,
            sacked,
            sack_yds,
            hit_throwing,
            dropbacks,
            pressured,
            air_yds_att,
            ttt,
            pass_epa,
            pass_success,
            x_cmp,
            big_time,
            turnover_worthy,
            pa_att,
            pa_yds,
            blitz_att,
            blitz_yds,
            deep_att,
            deep_cmp,
            throw_aways,
            rush,
            rush_yds,
            rush_td,
            ybc,
            yaco,
            forced_missed,
            explosive_runs,
            stuffs,
            rush_success,
            rush_first,
            rush_epa,
            scrambles,
            scramble_yds,
            scramble_epa,
            fumbles,
            fumbles_lost,
            targets,
            rec,
            rec_yds,
            rec_td,
            drops,
            tgt_air,
            yac,
            sep_sum,
            routes,
            contested_tgt,
            contested_rec,
            rec_first,
            rec_epa,
            pb_snaps,
            pb_wins,
            pressures_allowed,
            sacks_allowed,
            rb_snaps,
            rb_wins,
            sprung,
            rush_snaps,
            rush_wins,
            sacks,
            qb_hits,
            hurries,
            pressures,
            speed_wins,
            power_wins,
            finesse_wins,
            ttp_sum,
            doubles,
            chips,
            tackles,
            assists,
            tfl,
            stops,
            missed,
            forced_fumbles,
            fumble_rec,
            cov_snaps,
            tgt_allowed,
            cmp_allowed,
            yds_allowed,
            td_allowed,
            ints,
            pbus,
            sep_allowed,
            freelance,
            freelance_won,
            clutch_att,
            clutch_made,
            xp_att,
            xp_made,
            punts,
            punt_yds,
            punt_net,
            punt_in20,
            punt_tb,
            hang_sum,
            kickoffs,
            ko_tb,
            kr,
            kr_yds,
            kr_td,
            pr,
            pr_yds,
            pr_td,
            st_tackles,
            penalties,
            penalty_yds,
            busts,
            grade_sum,
            graded
        );
        for k in 0..4 {
            self.fg_att[k] += o.fg_att[k];
            self.fg_made[k] += o.fg_made[k];
        }
        self.rush_long = self.rush_long.max(o.rush_long);
        self.rec_long = self.rec_long.max(o.rec_long);
        self.fg_long = self.fg_long.max(o.fg_long);
        self.top_speed = self.top_speed.max(o.top_speed);
    }

    // ---- rates read off the counts
    pub fn passer_rating(&self) -> f64 {
        if self.att == 0 {
            return 0.0;
        }
        let a = self.att as f64;
        let c = |x: f64| x.clamp(0.0, 2.375);
        let p1 = c((self.cmp as f64 / a - 0.3) * 5.0);
        let p2 = c((self.pass_yds / a - 3.0) * 0.25);
        let p3 = c(self.pass_td as f64 / a * 20.0);
        let p4 = c(2.375 - self.int as f64 / a * 25.0);
        (p1 + p2 + p3 + p4) / 6.0 * 100.0
    }
    pub fn cmp_pct(&self) -> f64 {
        self.cmp as f64 / self.att.max(1) as f64
    }
    pub fn cpoe(&self) -> f64 {
        (self.cmp as f64 - self.x_cmp) / self.att.max(1) as f64
    }
    pub fn ypa(&self) -> f64 {
        self.pass_yds / self.att.max(1) as f64
    }
    /// Adjusted net yards per attempt.
    pub fn anya(&self) -> f64 {
        (self.pass_yds + 20.0 * self.pass_td as f64 - 45.0 * self.int as f64 - self.sack_yds)
            / (self.att + self.sacked).max(1) as f64
    }
    pub fn ypc(&self) -> f64 {
        self.rush_yds / self.rush.max(1) as f64
    }
    pub fn yprr(&self) -> f64 {
        self.rec_yds / self.routes.max(1) as f64
    }
    pub fn pass_rush_win_rate(&self) -> f64 {
        self.rush_wins as f64 / self.rush_snaps.max(1) as f64
    }
    pub fn pass_block_win_rate(&self) -> f64 {
        self.pb_wins as f64 / self.pb_snaps.max(1) as f64
    }
    pub fn missed_tackle_rate(&self) -> f64 {
        self.missed as f64 / (self.missed + self.tackles + self.assists).max(1) as f64
    }
    /// 0-100 grade from the per-play grades, PFF style: 60 is average.
    pub fn grade(&self) -> f64 {
        if self.graded == 0 {
            return 0.0;
        }
        let avg = self.grade_sum / self.graded as f64;
        let conf = (self.graded as f64 / (self.graded as f64 + 25.0)).sqrt();
        (60.0 + 95.0 * avg * conf).clamp(20.0, 99.9)
    }
    pub fn fg_pct(&self) -> f64 {
        let (a, m): (u32, u32) = (self.fg_att.iter().sum(), self.fg_made.iter().sum());
        m as f64 / a.max(1) as f64
    }
}

/// The calls a no-play before a kick's snap carries (EG5): a foul by
/// either unit there falls under special teams, and the tools tell these
/// snaps from scrimmage downs.
pub const KICK_PUNT: &str = "punt";
pub const KICK_FG: &str = "field goal";
/// The call on a free kick after a fair catch (`Rules::fair_catch_kick`).
pub const FAIR_CATCH_KICK: &str = "fair catch kick";
pub const KICK_TRY: &str = "extra point";
pub const KICK_BACK_UP: &str = "delay of game to back up the punt";
/// A punt, field goal or try a flag during it wiped out (item 21): the
/// down played again or marked from the previous spot.
pub const KICK_PUNT_FLAG: &str = "punt, no play";
pub const KICK_FG_FLAG: &str = "field goal, no play";
pub const KICK_TRY_FLAG: &str = "extra point, no play";
/// The same for a try from scrimmage: a foul before its snap, and one a
/// flag during it wiped out.
pub const TWO_TRY: &str = "two-point try";
pub const TWO_TRY_FLAG: &str = "two-point try, no play";

/// A try after a touchdown that a flag stopped before its snap or wiped
/// out: the same side tries again (or keeps to its next choice), so no
/// down was played and no drive began.
pub fn try_no_play(r: &PlayRecord) -> bool {
    r.kind == PlayType::NoPlay && [KICK_TRY, KICK_TRY_FLAG, TWO_TRY, TWO_TRY_FLAG].contains(&r.call.as_str())
}

/// A play with no down of its own: a kickoff, or a try, played or stopped
/// by a flag.
pub fn downless(r: &PlayRecord) -> bool {
    matches!(r.kind, PlayType::Kickoff | PlayType::ExtraPoint | PlayType::TwoPoint) || try_no_play(r)
}

/// A no-play before a punt, field goal or try (EG5), or one a flag during
/// it wiped out (item 21).
pub fn kick_no_play(r: &PlayRecord) -> bool {
    r.kind == PlayType::NoPlay && kick_call(&r.call)
}

/// A no-play's call that names a kick (`kick_no_play`), for readers that
/// have only the call. A kick a flag wiped out keeps the frames of the kick
/// as it was played (its return, or the loose ball off a block), which
/// start where the ball comes down or comes loose, not at a snap.
pub fn kick_call(call: &str) -> bool {
    [KICK_PUNT, KICK_FG, KICK_TRY, KICK_BACK_UP, KICK_PUNT_FLAG, KICK_FG_FLAG, KICK_TRY_FLAG].contains(&call)
}

/// Field goal distance bands: under 30, 30-39, 40-49, 50+.
pub fn fg_band(d: f64) -> usize {
    if d < 30.0 {
        0
    } else if d < 40.0 {
        1
    } else if d < 50.0 {
        2
    } else {
        3
    }
}

/// The expected-completion model behind CPOE at each level (HS, FBS, FCS,
/// small college, NFL, in `Level` order), one weight per `xcomp_features`
/// term. Real CPOE models are fitted on their own league's throws, so a
/// league's CPOE centres at zero; these are fitted on the engine's own
/// throws by `xcomp_fit` (minor bug 178: the old single model expected far
/// more completions than the engine throws, so every passer's CPOE sat 12
/// to 24 points under zero).
///
/// Fitted 2026-11-02 on 600 synthetic games a level (seed 1); refitted the
/// same way 2026-11-06 after the run game and passing lanes (NB2, NB5),
/// before the NB13 rebuild (the old weights read CPOE -0.1 to +0.3 there),
/// and 2026-11-07 after minor bugs batch 9 (the pressure flag now follows
/// PFR's count, so the pressured term moved; the old weights read CPOE
/// -0.5 to +0.3), 2026-11-21 with scheme-fit lane SF10, once the
/// physics lanes were in (scheme-fit SF1-SF9, engine gaps EG1-EG5; the old
/// weights read CPOE +1.5 to +3.0), the same day with lane SF9b, the
/// open-field tackle (the old weights read CPOE +0.0 to +0.5), with
/// engine gaps lane EG6, the red zone (the old weights read CPOE -0.6 to
/// -0.1), 2026-11-22 with lane EG7, the quarterback off script (the old
/// weights read CPOE -0.5 to +0.3), and 2026-12-08 with the throw's miss
/// lane (the deep ball's miss and the defenders' play on it; the old weights
/// read CPOE +2.6 to +4.5), and 2026-12-09 when air yards became where the
/// target stood, not where the ball came down (engine gaps item 26; the old
/// weights read CPOE -0.9 to +0.7, and missed the 40+ yard band by 8 to 13
/// points), and 2026-12-10 with the four-man rush lane D1 (a rusher on his
/// block gets to the passer late and a hit as he throws spoils it; the old
/// weights read CPOE -4.4 to -2.6, and pressured throws 10 to 11 points
/// over what they complete), and 2026-12-21 when separation became the
/// yards to the defender nearest the receiver, as Next Gen Stats keeps it,
/// and a burner lost his extra cushion, over the ball speed lane (the old
/// weights read CPOE -0.2 to +2.0), and 2026-12-22 with the FBS passing lane
/// (a screen's rushers no longer spoil the throw; the old weights read CPOE
/// 0.0 to +0.7, and throws behind the line 3 to 5 points under what they
/// complete), and 2026-12-23 with the college scoring lane (a soft ball is
/// easier to hold and a flip misses less; the old weights read CPOE +1.3 to
/// +4.0) and on the test league built like a world, whose passers complete
/// less than the old one's (on it the old league's fit read college CPOE
/// -1.4 to -1.8), and 2026-12-24 with college long runs (the old weights
/// read CPOE -0.2 to +0.6), and 2026-12-26 with the call that sets the
/// passer's first look (the old weights read CPOE -3.2 to -0.7), and the
/// same day with screens at their real share (the old weights read CPOE
/// +0.2 to +0.6), and 2026-12-27 with receivers at a real pace (the old
/// weights read CPOE -0.9 to +0.8), and 2026-12-28 with the
/// moments after a catch (the old weights read CPOE -0.9 to +0.3), and
/// 2026-12-29 with throws into the end zone and to covered men, and the same
/// day with balls that get there in time (the old weights read CPOE +1.6 to
/// +2.3), and with a rush that gets there when a real one does (the old weights
/// read CPOE -1.9 to -1.0), and 2026-12-31 with men at real speeds in the open
/// field (the old weights read CPOE -0.6 to +0.7).
// Fitted weights: a refit can land one near a named constant.
#[allow(clippy::approx_constant)]
pub const XCOMP: [[f64; XCOMP_TERMS]; 5] = [
    // High school: 20,887 throws, 60.2% complete.
    [2.0605, -0.6995, -1.1725, -1.5865, -2.1912, -2.5747, -2.9224, -3.7613, -1.5669, -1.4004, -0.8109, -0.5100],
    // FBS: 36,373 throws, 64.3%.
    [2.1576, -0.7482, -1.0521, -1.4591, -2.0525, -2.4114, -2.9747, -3.4613, -1.0466, -1.1533, -0.8586, -0.8062],
    // FCS: 36,336 throws, 62.9%.
    [2.1586, -0.7224, -1.1257, -1.5469, -2.1297, -2.4526, -2.9451, -3.2085, -1.1917, -1.1667, -0.9616, -0.6106],
    // Small colleges: 36,330 throws, 62.3%.
    [2.2219, -0.7855, -1.2435, -1.6954, -2.3171, -2.6244, -3.0481, -3.6673, -1.1554, -1.2623, -0.8709, -0.6763],
    // NFL: 37,340 throws, 68.2%.
    [2.0850, -0.4849, -0.8118, -1.3315, -1.7289, -2.1336, -2.5445, -2.8351, -0.8215, -1.0532, -0.8584, -0.5849],
];

/// How many terms the expected-completion model reads.
pub const XCOMP_TERMS: usize = 12;

/// What the expected-completion model reads of a throw (throwaways left
/// out): a constant (a throw behind the line to an open man, clean), the
/// depth band of the throw's air yards (0-4, 5-9, 10-14, 15-19, 20-29,
/// 30-39, 40 and more), the receiver's separation as a tight window (under
/// half a yard; an interception counts as none), a close one (half a yard
/// to one) or a contested one (one to a yard and a half), and pressure.
pub fn xcomp_features(air: f64, sep: f64, pressured: bool) -> [f64; XCOMP_TERMS] {
    let on = |b: bool| b as u8 as f64;
    let depth = |lo: f64, hi: f64| on(air >= lo && air < hi);
    let near = |lo: f64, hi: f64| on(sep >= lo && sep < hi);
    [
        1.0,
        depth(0.0, 5.0),
        depth(5.0, 10.0),
        depth(10.0, 15.0),
        depth(15.0, 20.0),
        depth(20.0, 30.0),
        depth(30.0, 40.0),
        on(air >= 40.0),
        near(f64::MIN, 0.5),
        near(0.5, 1.0),
        near(1.0, 1.5),
        on(pressured),
    ]
}

/// Expected completion for a throw at a level, from depth, separation and
/// pressure.
pub fn expected_completion_at(level: crate::player::Level, air: f64, sep: f64, pressured: bool) -> f64 {
    let z: f64 = XCOMP[level as usize].iter().zip(xcomp_features(air, sep, pressured)).map(|(b, x)| b * x).sum();
    1.0 / (1.0 + (-z).same_exp())
}

/// A team's game (8.3, team and unit). A field a later file lacks reads as
/// zero (the tallies keep these).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TeamStats {
    pub points: i32,
    pub plays: u32,
    pub yards: f64,
    pub pass_yards: f64,
    pub rush_yards: f64,
    pub first_downs: u32,
    pub third_att: u32,
    pub third_conv: u32,
    pub fourth_att: u32,
    pub fourth_conv: u32,
    pub penalties: u32,
    pub penalty_yds: f64,
    pub turnovers: u32,
    pub time_of_possession: f64,
    pub sacks: u32,
    pub red_zone_trips: u32,
    pub red_zone_tds: u32,
    pub epa: f64,
    pub successes: u32,
    pub explosive: u32,
    pub dropbacks: u32,
    pub pressures: u32,
    pub drives: u32,
    pub start_sum: f64,
    pub punts: u32,
    pub fg_att: u32,
    pub fg_made: u32,
    pub att: u32,
    pub cmp: u32,
    pub carries: u32,
    pub ints: u32,
    pub fumbles_lost: u32,
    /// Game clock seconds with the ball, snap to snap (`drives.rs`):
    /// `time_of_possession` counts only the seconds the ball was in play.
    #[serde(default)]
    pub clock_possession: f64,
}

/// The whole game: final score, team totals, every player's line, and the
/// play log with its whys (8.8: box score, drive chart, win probability,
/// play by play).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct GameStats {
    pub score: [i32; 2],
    pub quarters: Vec<[i32; 2]>,
    pub team: [TeamStats; 2],
    /// Every player's line by id, in id order so walking the lines is the
    /// same in every run (stories draw on it).
    pub players: [std::collections::BTreeMap<u32, StatLine>; 2],
    pub plays: Vec<PlayRecord>,
    pub overtime: bool,
    /// Timeouts each team (home, away) still held when the first and the
    /// second half ended: what the morning-after grades read.
    #[serde(default)]
    pub timeouts_left: [[u8; 2]; 2],
    /// The level the game is played at, for its expected completions (none:
    /// the NFL's model).
    #[serde(skip)]
    pub level: Option<crate::player::Level>,
    /// The plan's "if they do this" lines that fired for a team whose week
    /// planned it (yours, lane J21): the team (0 home, 1 away), the line
    /// (`roster::IFS`), the last play before it fired and the man it named
    /// (the receiver bracketed, the corner attacked; 0 none).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fired: Vec<(u8, u8, u32, u32)>,
    /// The changes made to a lineup during the game (`pull`), both teams.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subs: Vec<super::pull::Note>,
    /// How the weather turned during the game, in order; empty when the
    /// kickoff's weather held.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skies: Vec<SkyNote>,
}

/// When a game held for lightning ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Finish {
    #[default]
    SameDay,
    NextDay,
    /// Ended early, and the score stands.
    Called,
    /// Stopped for good before it counted: a no contest.
    NoContest,
}

/// The weather from one play of a game on, and the lightning delay before
/// it (`calendar::sky`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SkyNote {
    /// The first play it is played in (1 is the opening kickoff).
    pub from: u32,
    pub temperature: f32,
    pub wind: f32,
    pub wind_along: f32,
    pub rain: bool,
    pub snow: bool,
    /// Minutes play was held for lightning first.
    #[serde(default)]
    pub hold: u16,
    /// The rest was played the next day.
    #[serde(default)]
    pub next_day: bool,
    /// Never went on: both teams agreed to end it there, with the quarter
    /// and the clock.
    #[serde(default)]
    pub called: Option<(u8, f32)>,
    /// It never went on and counts for nobody.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub void: bool,
    /// How wet the field still is once the rain has stopped
    /// (`Conditions::soaked`), at this play; it dries from here.
    #[serde(default, skip_serializing_if = "dry")]
    pub soaked: f32,
}

fn dry(x: &f32) -> bool {
    *x == 0.0
}

impl SkyNote {
    /// The conditions it leaves on a field that kicked off in `c`.
    pub fn over(&self, c: super::Conditions) -> super::Conditions {
        super::Conditions {
            temperature: self.temperature as f64,
            wind: self.wind as f64,
            wind_along: self.wind_along as f64,
            rain: self.rain,
            snow: self.snow,
            soaked: self.soaked as f64,
            ..c
        }
    }
}

/// A hit the officials flagged in a game (coach fire, item 4): what the
/// league office reads for fines and suspensions, and the college rule for
/// the next game's first half.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HitFlag {
    /// 0 home, 1 away.
    pub team: u8,
    pub id: u32,
    pub kind: FoulKind,
    /// Thrown out of the game for it.
    pub ejected: bool,
    /// In the second half or overtime.
    pub second_half: bool,
    /// A hit on a defenseless man.
    pub defenseless: bool,
}

impl GameStats {
    /// The weather play `n` was played in, in a game that kicked off in `c`.
    pub fn weather_at(&self, n: u32, c: super::Conditions) -> super::Conditions {
        self.skies.iter().rev().find(|x| x.from <= n).map_or(c, |x| x.over(c))
    }

    /// Minutes of lightning delay in the game.
    pub fn delay(&self) -> u32 {
        self.skies.iter().map(|x| x.hold as u32).sum()
    }

    /// Whether a lightning delay ended the game, for its score or for
    /// nobody's, or its rest was played the next day.
    pub fn finish(&self) -> Finish {
        if self.skies.iter().any(|x| x.void) {
            Finish::NoContest
        } else if self.skies.iter().any(|x| x.called.is_some()) {
            Finish::Called
        } else if self.skies.iter().any(|x| x.next_day) {
            Finish::NextDay
        } else {
            Finish::SameDay
        }
    }

    /// The game's personal fouls on hits, taken or declined, with who was
    /// thrown out (coach fire, item 4).
    pub fn hit_flags(&self) -> Vec<HitFlag> {
        let mut v = Vec::new();
        for p in &self.plays {
            for &(kind, team, id, _, _) in &p.penalties {
                if kind.personal() && team < 2 {
                    let ejected = p.fire.ejected.contains(&id);
                    let defenseless = p.fire.defenseless.contains(&id);
                    v.push(HitFlag { team: team as u8, id, kind, ejected, second_half: p.quarter >= 3, defenseless });
                }
            }
        }
        v
    }

    pub fn line(&mut self, team: usize, id: u32) -> &mut StatLine {
        self.players[team].entry(id).or_default()
    }

    /// A foul on a touchdown, booked declined with the play, that the
    /// scoring team then took on the try or the next kickoff: the play's
    /// record (the last one with the flag), the man's line and his team's.
    pub fn take_td_foul(&mut self, kind: FoulKind, team: usize, id: u32, yds: f64, why: &str) {
        let Some(r) = self.plays.iter_mut().rev().find(|r| r.touchdown || r.defense_td) else { return };
        let Some(p) = r.penalties.iter_mut().find(|p| p.0 == kind && p.1 == team && p.2 == id && !p.4) else { return };
        (p.3, p.4) = (yds, true);
        r.why = format!("{} {why}", r.why);
        let f = foul_facet(r, id, team);
        self.flag(team, id, yds, f);
    }

    /// An accepted foul on the man's line and his team's.
    fn flag(&mut self, team: usize, id: u32, yds: f64, facet: usize) {
        let l = self.line(team, id);
        l.penalties += 1;
        l.penalty_yds += yds;
        l.grade_sum -= 0.8;
        l.graded += 1;
        let x = l.facets.get_or_insert_with(Default::default);
        x[2 * facet] -= 0.8;
        x[2 * facet + 1] += 1.0;
        self.team[team].penalties += 1;
        self.team[team].penalty_yds += yds;
    }

    /// Books only a play's accepted fouls: a try from scrimmage, whose
    /// yards, throws and tackles are nobody's statistics.
    pub fn book_flags(&mut self, r: &PlayRecord) {
        for &(_, team, id, yds, accepted) in &r.penalties {
            if accepted {
                self.flag(team, id, yds, foul_facet(r, id, team));
            }
        }
    }

    /// Book a play into the player lines and team totals. Every number
    /// here comes off the play record.
    pub fn book(&mut self, r: &PlayRecord) {
        let level = self.level.unwrap_or(crate::player::Level::NFL);
        let o = r.offense;
        let d = 1 - o;
        // A role can fall to either team (an interception return: the
        // defense blocks, the offense tackles and forces fumbles), so a
        // player's line goes to the team he is on; `rule` is for a man
        // not on the field.
        let side = |id: u32, rule: usize| r.side_of(id).unwrap_or(rule);
        // Every grade also falls under one facet (item 11); the overall
        // grade is their sum, as before.
        use facet::*;
        let grade = |s: &mut StatLine, f: usize, g: f64| {
            s.grade_sum += g;
            s.graded += 1;
            let x = s.facets.get_or_insert_with(Default::default);
            x[2 * f] += g as f32;
            x[2 * f + 1] += 1.0;
        };
        let kick = matches!(r.kind, PlayType::Punt | PlayType::Kickoff | PlayType::FieldGoal | PlayType::ExtraPoint)
            || kick_no_play(r);
        let scrimmage = matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble);
        for &id in &r.on_field[0] {
            let l = self.line(o, id);
            if scrimmage {
                l.snaps_off += 1;
            } else {
                l.snaps_st += 1;
            }
        }
        for &id in &r.on_field[1] {
            let l = self.line(d, id);
            if scrimmage {
                l.snaps_def += 1;
            } else {
                l.snaps_st += 1;
            }
        }
        self.book_flags(r);
        for &id in &r.busts {
            self.line(side(id, d), id).busts += 1;
        }
        if r.nullified {
            self.team[o].time_of_possession += r.duration;
            return;
        }
        let ts = &mut self.team[o];
        if scrimmage {
            ts.plays += 1;
            ts.epa += r.epa;
            ts.successes += r.success() as u32;
            ts.yards += r.yards;
            if r.yards >= 20.0 || (r.kind == PlayType::Run && r.yards >= 10.0) {
                ts.explosive += 1;
            }
            if r.first_down {
                ts.first_downs += 1;
            }
            if r.down == 3 {
                ts.third_att += 1;
                ts.third_conv += (r.first_down || r.touchdown) as u32;
            }
            if r.down == 4 {
                ts.fourth_att += 1;
                ts.fourth_conv += (r.first_down || r.touchdown) as u32;
            }
            ts.time_of_possession += r.duration;
        }
        match r.kind {
            PlayType::Pass | PlayType::Sack | PlayType::Scramble => {
                let ts = &mut self.team[o];
                ts.dropbacks += 1;
                ts.pressures += r.pressured as u32;
                if r.kind == PlayType::Pass && !r.throw_away || r.kind == PlayType::Pass {
                    // attempts below
                }
                if let Some(qb) = r.passer {
                    let l = self.line(o, qb);
                    l.dropbacks += 1;
                    l.pressured += r.pressured as u32;
                    match r.kind {
                        PlayType::Sack => {
                            l.sacked += 1;
                            l.sack_yds += -r.yards;
                            l.pass_epa += r.epa;
                            grade(l, PASS, -0.4);
                        }
                        PlayType::Scramble => {}
                        _ => {
                            l.att += 1;
                            l.hit_throwing += !r.hits.is_empty() as u32;
                            l.ttt += r.time_to_throw;
                            l.pass_epa += r.epa;
                            l.pass_success += r.success() as u32;
                            l.air_yds_att += r.air_yards;
                            if !r.throw_away {
                                l.x_cmp += expected_completion_at(level, r.air_yards, r.separation, r.pressured);
                            } else {
                                l.throw_aways += 1;
                                l.x_cmp += 0.0;
                            }
                            if r.play_action {
                                l.pa_att += 1;
                                l.pa_yds += if r.complete { r.yards } else { 0.0 };
                            }
                            if r.blitz {
                                l.blitz_att += 1;
                                l.blitz_yds += if r.complete { r.yards } else { 0.0 };
                            }
                            if r.air_yards >= 20.0 {
                                l.deep_att += 1;
                                l.deep_cmp += r.complete as u32;
                            }
                            if r.complete {
                                l.cmp += 1;
                                l.pass_yds += r.yards;
                                l.pass_td += r.touchdown as u32;
                                if r.air_yards >= 15.0 && r.separation < 1.5 {
                                    l.big_time += 1;
                                }
                            }
                            if r.interception {
                                l.int += 1;
                                l.turnover_worthy += 1;
                            } else if r.pbu.is_some() && r.separation < 0.8 {
                                l.turnover_worthy += 1;
                            }
                            let g = if r.interception {
                                -1.6
                            } else if r.complete {
                                0.25 + (r.epa * 0.3).clamp(-0.5, 1.2)
                            } else if r.drop {
                                0.3
                            } else if r.throw_away {
                                0.0
                            } else {
                                -0.25
                            };
                            grade(l, PASS, g);
                        }
                    }
                    let ts = &mut self.team[o];
                    if r.kind == PlayType::Pass {
                        ts.att += 1;
                        ts.cmp += r.complete as u32;
                        ts.ints += r.interception as u32;
                        if r.complete {
                            ts.pass_yards += r.yards;
                        }
                    }
                    if r.kind == PlayType::Sack {
                        ts.sacks += 1;
                        ts.pass_yards += r.yards;
                    }
                }
                if r.kind == PlayType::Scramble
                    && let Some(c) = r.carrier
                {
                    let l = self.line(o, c);
                    l.scrambles += 1;
                    l.scramble_yds += r.yards;
                    l.scramble_epa += r.epa;
                    l.rush += 1;
                    l.rush_yds += r.yards;
                    l.rush_td += r.touchdown as u32;
                    l.rush_long = l.rush_long.max(r.yards);
                    l.rush_epa += r.epa;
                    self.team[o].rush_yards += r.yards;
                    self.team[o].carries += 1;
                }
                // Routes run by everyone in a pattern.
                for &id in &r.on_field[0] {
                    if Some(id) != r.passer && r.block_rep(id, true).is_none() {
                        self.line(o, id).routes += 1;
                    }
                }
                if let Some(t) = r.target {
                    let l = self.line(o, t);
                    l.targets += 1;
                    l.tgt_air += r.air_yards;
                    l.drops += r.drop as u32;
                    if r.separation < 1.0 {
                        l.contested_tgt += 1;
                        l.contested_rec += r.complete as u32;
                    }
                    if r.complete {
                        l.rec += 1;
                        l.rec_yds += r.yards;
                        l.rec_td += r.touchdown as u32;
                        l.rec_long = l.rec_long.max(r.yards);
                        l.yac += r.yac;
                        l.sep_sum += r.separation;
                        l.rec_first += r.first_down as u32;
                        l.rec_epa += r.epa;
                        grade(l, RECV, 0.3 + (r.yac / 10.0).min(1.0) + if r.separation < 1.0 { 0.4 } else { 0.0 });
                    } else if r.drop {
                        grade(l, RECV, -1.2);
                    }
                }
                if let Some(cb) = r.defender {
                    let l = self.line(d, cb);
                    l.tgt_allowed += 1;
                    l.sep_allowed += r.separation;
                    if r.complete {
                        l.cmp_allowed += 1;
                        l.yds_allowed += r.yards;
                        l.td_allowed += r.touchdown as u32;
                        grade(l, COVERAGE, -0.4 - (r.yards / 25.0).min(1.0));
                    } else {
                        grade(l, COVERAGE, 0.3);
                    }
                }
                if let Some(p) = r.pbu {
                    let l = self.line(d, p);
                    l.pbus += 1;
                    grade(l, COVERAGE, 1.0);
                }
                if let Some(p) = r.interceptor {
                    let l = self.line(d, p);
                    l.ints += 1;
                    grade(l, COVERAGE, 2.0);
                }
                // A man who rushed (`rushed`) is not in coverage, blocked or
                // not: a blitzer nobody blocked who didn't get there had a
                // coverage snap (realism audit item 3, the pass rush).
                for (k, &id) in r.on_field[1].iter().enumerate() {
                    let rushed = k < 16 && (r.rushed >> k) & 1 == 1;
                    if !rushed
                        && !r.pressures.contains(&id)
                        && !r.sackers.contains(&id)
                        && !r.blocks.iter().any(|b| b.1 == id && b.2)
                    {
                        self.line(d, id).cov_snaps += 1;
                    }
                }
            }
            PlayType::Run => {
                if let Some(c) = r.carrier {
                    let l = self.line(o, c);
                    l.rush += 1;
                    l.rush_yds += r.yards;
                    l.rush_td += r.touchdown as u32;
                    l.rush_long = l.rush_long.max(r.yards);
                    l.ybc += r.before_contact;
                    l.yaco += (r.yards - r.before_contact).max(0.0);
                    l.explosive_runs += (r.yards >= 10.0) as u32;
                    l.stuffs += (r.yards <= 0.0) as u32;
                    l.rush_success += r.success() as u32;
                    l.rush_first += r.first_down as u32;
                    l.rush_epa += r.epa;
                    let g = (r.epa * 0.5).clamp(-0.8, 1.5)
                        + 0.25 * r.missed_tackles.iter().filter(|m| m.1 == c).count() as f64;
                    grade(l, RUSH, g);
                }
                // The block that sprang it (developer's loop DL12): a count
                // only, no grade.
                if let Some(b) = r.sprung {
                    self.line(side(b, o), b).sprung += 1;
                }
                let ts = &mut self.team[o];
                ts.rush_yards += r.yards;
                ts.carries += 1;
            }
            _ => {}
        }
        // Pressure, sacks, hits.
        // A shared sack is half a sack to each of two men, as the NCAA and
        // the NFL keep it; no more than two share one (bug 36).
        let share = if r.sackers.len() > 1 { 0.5 } else { 1.0 };
        for &id in r.sackers.iter().take(2) {
            let l = self.line(d, id);
            l.sacks += share;
            l.tfl += share;
            grade(l, PASS_RUSH, 1.6);
        }
        for &id in &r.hits {
            if !r.sackers.contains(&id) {
                let l = self.line(d, id);
                l.qb_hits += 1;
                grade(l, PASS_RUSH, 0.6);
            }
        }
        // A pressure is a hurry, a hit or a sack, as the NFL's charters keep
        // it (realism audit item 3, the pass rush). Only the men first near
        // the passer were counted, so a man who hit him or got home after
        // them had no pressure on his line: on the world's NFL clubs four in
        // ten of the edges' pressures were missing.
        let mut seen = Vec::new();
        for &id in r.pressures.iter().chain(&r.hits).chain(r.sackers.iter().take(2)) {
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
            let l = self.line(d, id);
            l.pressures += 1;
            if !r.sackers.contains(&id) && !r.hits.contains(&id) {
                l.hurries += 1;
                grade(l, PASS_RUSH, 0.5);
            }
            l.ttp_sum += r.time_to_throw;
        }
        // Blocks, a snap at a time as charting counts them: a blocker's rep
        // is one however many men he took in turn, and what he gave up is
        // one pressure. On an interception return the defense blocks.
        for b in r.blockers() {
            let l = self.line(side(b, o), b);
            if let Some(x) = r.block_rep(b, true) {
                l.pb_snaps += 1;
                l.pb_wins += x.win as u32;
                l.pressures_allowed += x.pressure as u32;
                l.sacks_allowed += x.sack as u8 as f64;
                grade(
                    l,
                    PASS_BLOCK,
                    if x.sack {
                        -1.5
                    } else if x.pressure {
                        -0.8
                    } else if x.win {
                        0.15
                    } else {
                        -0.3
                    },
                );
            }
            if let Some(x) = r.block_rep(b, false) {
                l.rb_snaps += 1;
                l.rb_wins += x.win as u32;
                grade(l, RUN_BLOCK, if x.win { 0.25 } else { -0.35 });
            }
        }
        // The man in the block the same way: a rusher who beat both men of a
        // double team won one rush.
        for def in r.blocked_men() {
            let l = self.line(side(def, d), def);
            l.rush_wins += r.beat_pass_block(def) as u32;
            for (pass, facet) in [(true, PASS_RUSH), (false, RUN_DEF)] {
                if let Some(beat) = r.beat_block(def, pass) {
                    grade(l, facet, if beat { 0.3 } else { -0.1 });
                }
            }
        }
        // A rush snap is each dropback he rushed, blocked or not, once
        // (realism audit item 3, the pass rush): every man in
        // `PlayRecord::rushed` and every man a pass block took (one who
        // joined the rush late, and plays kept before `rushed`). It was one
        // a pass block, so a blitzer nobody blocked had none and a man two
        // blockers took in turn had two.
        let mut rush_men: Vec<u32> = r.on_field[1]
            .iter()
            .take(16)
            .enumerate()
            .filter(|&(k, _)| (r.rushed >> k) & 1 == 1)
            .map(|(_, &id)| id)
            .collect();
        for &(_, def, pass, ..) in &r.blocks {
            if pass && !rush_men.contains(&def) {
                rush_men.push(def);
            }
        }
        for id in rush_men {
            self.line(side(id, d), id).rush_snaps += 1;
        }
        // Double teams and chips drawn on the rush (DL12): counts only.
        for id in r.defenders_in(r.doubles) {
            self.line(side(id, d), id).doubles += 1;
        }
        for id in r.defenders_in(r.chips) {
            self.line(side(id, d), id).chips += 1;
        }
        for &(id, mv, _) in &r.rush_wins {
            let l = self.line(d, id);
            match mv {
                Move::Speed => l.speed_wins += 1,
                Move::Power => l.power_wins += 1,
                Move::Finesse => l.finesse_wins += 1,
            }
        }
        // Tackles.
        let ret_team = |kind: PlayType| if matches!(kind, PlayType::Punt | PlayType::Kickoff) { o } else { d };
        let tteam = if r.interception || (r.fumble_lost && r.yards != 0.0 && false) { o } else { ret_team(r.kind) };
        // One man: a solo tackle. Two: an assist each and no solo, the way
        // the NCAA's and the NFL's scorers keep it (it was a solo for the
        // first man and an assist for every other man in the pile, so solo
        // tackles ran 49.4 a team game on world seed 321's FBS teams, real
        // 35.4). The NFL's book has a second form, a tackle with an assist
        // (`rules::helper_form`): the first man keeps his tackle and the
        // second has an assist. It is written for the man a runner fell
        // into in his block (`helped`) and for any shared tackle on a loss,
        // where the first man also has the whole tackle for loss (394 of
        // the 406 shared run losses of 2023 were written so, and no play
        // names two men for the loss; nflverse).
        let n = r.tacklers.len();
        let loss = scrimmage && r.lost() && r.kind != PlayType::Sack;
        let with_assist = n > 1 && (r.helped || loss) && self.level.is_some_and(super::rules::helper_form);
        for (k, &id) in r.tacklers.iter().enumerate() {
            let l = self.line(side(id, tteam), id);
            if n == 1 || (with_assist && k == 0) {
                l.tackles += 1;
            } else {
                l.assists += 1;
            }
            if matches!(r.kind, PlayType::Punt | PlayType::Kickoff) {
                l.st_tackles += 1;
            }
            // A solo tackle for loss is one; an assisted one is half to
            // each man in on it (the NCAA's count), or the first man's
            // whole where the book has a tackle with an assist.
            if loss {
                l.tfl += match (with_assist, k) {
                    (true, 0) => 1.0,
                    (true, _) => 0.0,
                    (false, _) if n > 1 => 0.5,
                    (false, _) => 1.0,
                };
            }
            // The helper is in on the tackle and no more: the stop is the
            // work of the man who made it.
            if r.helped && k > 0 {
                grade(l, if kick { SPECIAL } else { TACKLING }, 0.1);
                continue;
            }
            // A stop is the run defense's or the coverage's; any other
            // tackle is tackling, and a tackle on a kick special teams.
            let stop_facet = if kick {
                SPECIAL
            } else if r.kind == PlayType::Pass {
                COVERAGE
            } else {
                RUN_DEF
            };
            if scrimmage && !r.success() {
                l.stops += 1;
                grade(l, stop_facet, 0.4);
            } else {
                grade(l, if stop_facet == SPECIAL { SPECIAL } else { TACKLING }, 0.1);
            }
        }
        for &(tk, runner) in &r.missed_tackles {
            let team = side(tk, o);
            let l = self.line(team, tk);
            l.missed += 1;
            grade(l, if kick { SPECIAL } else { TACKLING }, -0.7);
            let rteam = 1 - team;
            self.line(rteam, runner).forced_missed += 1;
        }
        if let Some(f) = r.forced_fumble {
            let l = self.line(side(f, d), f);
            l.forced_fumbles += 1;
            grade(l, if kick { SPECIAL } else { TACKLING }, 1.5);
        }
        if let Some(f) = r.fumbled {
            let team = side(f, d);
            let l = self.line(team, f);
            l.fumbles += 1;
            l.fumbles_lost += r.fumble_lost as u32;
            let job = if kick {
                SPECIAL
            } else if r.passer == Some(f) && r.kind != PlayType::Scramble {
                PASS
            } else if r.kind == PlayType::Pass {
                RECV
            } else {
                RUSH
            };
            grade(l, job, -1.5);
            if r.fumble_lost {
                self.team[team].fumbles_lost += 1;
                self.team[team].turnovers += 1;
            }
            // The man of the other side who came up with it (engine gaps
            // item 4: it was never counted).
            if let Some(rid) = r.recovered
                && side(rid, d) != team
            {
                self.line(side(rid, d), rid).fumble_rec += 1;
            }
        }
        // A turnover in the box score is an interception or a lost fumble
        // (above); a missed field goal, a turnover on downs or an onside
        // kick hands the ball over without being one.
        if r.interception {
            self.team[o].turnovers += 1;
        }
        for &(id, won) in &r.freelance {
            let l = self.line(side(id, d), id);
            l.freelance += 1;
            l.freelance_won += won as u32;
        }
        if r.top_speed.0 != 0 {
            let id = r.top_speed.0;
            let l = self.line(side(id, d), id);
            l.top_speed = l.top_speed.max(r.top_speed.1);
        }
        // Special teams.
        match r.kind {
            PlayType::FieldGoal => {
                if let Some(k) = r.kicker {
                    let l = self.line(o, k);
                    let b = fg_band(r.kick_distance);
                    l.fg_att[b] += 1;
                    l.fg_made[b] += r.kick_good as u32;
                    if r.kick_good {
                        l.fg_long = l.fg_long.max(r.kick_distance);
                    }
                    if r.kick_pressure > 0.6 {
                        l.clutch_att += 1;
                        l.clutch_made += r.kick_good as u32;
                    }
                    grade(l, SPECIAL, if r.kick_good { 0.4 + 0.03 * (r.kick_distance - 40.0).max(0.0) } else { -1.0 });
                }
                self.team[o].fg_att += 1;
                self.team[o].fg_made += r.kick_good as u32;
            }
            PlayType::ExtraPoint => {
                if let Some(k) = r.kicker {
                    let l = self.line(o, k);
                    l.xp_att += 1;
                    l.xp_made += r.kick_good as u32;
                }
            }
            PlayType::Punt => {
                if let Some(k) = r.kicker {
                    let l = self.line(o, k);
                    l.punts += 1;
                    l.punt_yds += r.kick_distance;
                    l.punt_net += r.kick_distance - r.return_yards - if r.touchback { 20.0 } else { 0.0 };
                    l.punt_in20 += r.inside20 as u32;
                    l.punt_tb += r.touchback as u32;
                }
                // A muff is his return only when his side ran with it.
                let ran = r.return_yards != 0.0 || r.touchdown && !r.turnover;
                if let Some(pr) = r.returner
                    && !r.fair_catch
                    && (!r.tend.muffed || ran)
                {
                    let l = self.line(d, pr);
                    l.pr += 1;
                    l.pr_yds += r.return_yards;
                    // A muff the punting team scores on isn't his touchdown.
                    l.pr_td += (r.touchdown && !r.turnover) as u32;
                }
                self.team[o].punts += 1;
            }
            PlayType::Kickoff => {
                if let Some(k) = r.kicker {
                    let l = self.line(o, k);
                    l.kickoffs += 1;
                    l.ko_tb += r.touchback as u32;
                }
                // A fair catch is his, but not a return (as on a punt).
                if let Some(kr) = r.returner
                    && !r.fair_catch
                {
                    let l = self.line(d, kr);
                    l.kr += 1;
                    l.kr_yds += r.return_yards;
                    l.kr_td += (r.touchdown && !r.turnover) as u32;
                }
            }
            _ => {}
        }
    }
}

/// High school stats as a MaxPreps-style site shows them (8.5). Most schools
/// report accurately; some report late or not at all; padding is rare and
/// small. Scouts' film and debug tools see the truth.
pub fn as_reported(line: &StatLine, reports: bool, pads: f64) -> Option<StatLine> {
    if !reports {
        return None;
    }
    let mut l = StatLine {
        games: line.games,
        att: line.att,
        cmp: line.cmp,
        pass_yds: line.pass_yds,
        pass_td: line.pass_td,
        int: line.int,
        rush: line.rush,
        rush_yds: line.rush_yds,
        rush_td: line.rush_td,
        rec: line.rec,
        rec_yds: line.rec_yds,
        rec_td: line.rec_td,
        tackles: line.tackles + line.assists,
        sacks: line.sacks,
        ints: line.ints,
        fg_att: line.fg_att,
        fg_made: line.fg_made,
        xp_att: line.xp_att,
        xp_made: line.xp_made,
        ..StatLine::default()
    };
    if pads > 0.0 {
        // A padding scheme inflates yards and tackles a little.
        l.pass_yds *= 1.0 + pads;
        l.rush_yds *= 1.0 + pads;
        l.rec_yds *= 1.0 + pads;
        l.tackles = (l.tackles as f64 * (1.0 + 2.0 * pads)).round() as u32;
    }
    Some(l)
}

fn is_zero_u16(v: &u16) -> bool {
    *v == 0
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}
