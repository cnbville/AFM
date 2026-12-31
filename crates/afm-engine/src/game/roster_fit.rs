//! The roster shapes the call (scheme-fit items 10, 11 and 23, lane SF10).
//!
//! A play caller knows what each call gains against the looks he expects
//! (the coaches' table, `calling`) and, with this, what it gains from his
//! own men: each call's yards over the typical team's, from how far each
//! of his men sits from the typical man at his slot in the ratings that
//! call rewards. On today's table a passer's deep ball and arm add most to
//! the deep crossers, smash and mills, and a shaky right tackle takes most
//! from them, so a weak line throws quick; linemen and tight ends who drive
//! their men add to the runs that lean on them, a fast back to the toss
//! and duo, a quarterback who can run to his own power and speed option;
//! tight ends who block add to 12, 13 and 22 on runs; a room of man
//! corners gives up less in man, a free safety who reads the field less in
//! quarters and Cover 1 with a blitz; a heavy back who drives his legs
//! converts third and short.
//!
//! Every weight is measured on the match engine, none is set by hand: the
//! typical NFL team (`afm-tools`, `fit::base_team`) plays each call on many
//! snaps with its men's watched ratings moved at random around the typical
//! man's (`call_values roster`), and a weight is the yards one point of a
//! rating at a slot adds to the call (the table's own unit: yards to 40,
//! less 45 for a turnover). Each call's weights are pooled with the calls
//! of its kind and kept only past the noise (`data/roster_values.csv`).
//! The men are read about the typical man at their place on a depth chart
//! in their own league this season (`LeagueMen`, the world's, handed to the
//! engine with each team), so the one table serves every level and a team
//! like its league's typical one leans nowhere; a team with no league of
//! its own (the test leagues and the tools) is read about the level's
//! synthetic typical man (`synthetic::typical_at`), as the table was
//! measured.
//!
//! The callers lean on it as they lean on the look table, by their
//! creativity (topic 6.2: "calls that fit his players"): a sharp one leans
//! harder, and every call still keeps its weight from the scheme, the
//! situation, the looks and today's results (`calling`).

use super::playbook::{COVERAGE_COUNT, Coverage, PASS_CONCEPTS, Personnel, Pressure, RUN_CONCEPTS};
use super::roster::GamePlayer;
use super::synthetic::{typical_at, typical_fb};
use crate::attributes::Attr;
use crate::player::Level;
use crate::positions::Position;
use crate::same::Same;

/// The measured weights (`call_values roster` writes them): one line a
/// weight, `cell,slot,feature,weight`.
const ROSTER_VALUES_CSV: &str = include_str!("../../data/roster_values.csv");

/// A watched man: the offense's by depth order, the defense's by the job
/// his staff names him to (L1, C1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Slot {
    Qb,
    Rb,
    Fb,
    Wr1,
    Wr2,
    Wr3,
    Te1,
    Te2,
    Te3,
    Ot1,
    Ot2,
    Iol1,
    Iol2,
    Iol3,
    Edge1,
    Edge2,
    Dt1,
    Dt2,
    Sam,
    Mike,
    Will,
    Cb1,
    Cb2,
    Nb,
    Fs,
    Ss,
}

pub const SLOTS: usize = 26;

impl Slot {
    pub const ALL: [Slot; SLOTS] = [
        Slot::Qb,
        Slot::Rb,
        Slot::Fb,
        Slot::Wr1,
        Slot::Wr2,
        Slot::Wr3,
        Slot::Te1,
        Slot::Te2,
        Slot::Te3,
        Slot::Ot1,
        Slot::Ot2,
        Slot::Iol1,
        Slot::Iol2,
        Slot::Iol3,
        Slot::Edge1,
        Slot::Edge2,
        Slot::Dt1,
        Slot::Dt2,
        Slot::Sam,
        Slot::Mike,
        Slot::Will,
        Slot::Cb1,
        Slot::Cb2,
        Slot::Nb,
        Slot::Fs,
        Slot::Ss,
    ];

    pub fn name(self) -> &'static str {
        [
            "QB", "RB", "FB", "WR1", "WR2", "WR3", "TE1", "TE2", "TE3", "OT1", "OT2", "IOL1", "IOL2", "IOL3", "EDGE1",
            "EDGE2", "DT1", "DT2", "SAM", "MIKE", "WILL", "CB1", "CB2", "NB", "FS", "SS",
        ][self as usize]
    }

    pub fn from_name(s: &str) -> Option<Slot> {
        Slot::ALL.into_iter().find(|x| x.name() == s)
    }

    pub fn offense(self) -> bool {
        (self as u8) < Slot::Edge1 as u8
    }

    /// The slot's man on a depth chart: his position and place (0 the
    /// first): the linebackers as staffs seat them, the best at the jobs
    /// that play the most (`spots::job_worth`: the Mike, the Will, then the
    /// Sam), the backs by place as a named order names them
    /// (`spots::board_jobs`: two corners, then the nickel; FS, SS). The
    /// fullback is a back or tight end past the first, read about the
    /// typical fullback (`synthetic::typical_fb`).
    pub fn typical_man(self) -> (Position, usize) {
        use Position as P;
        match self {
            Slot::Qb => (P::QB, 0),
            Slot::Rb => (P::RB, 0),
            Slot::Fb => (P::RB, 1),
            Slot::Wr1 => (P::WR, 0),
            Slot::Wr2 => (P::WR, 1),
            Slot::Wr3 => (P::WR, 2),
            Slot::Te1 => (P::TE, 0),
            Slot::Te2 => (P::TE, 1),
            Slot::Te3 => (P::TE, 2),
            Slot::Ot1 => (P::OT, 0),
            Slot::Ot2 => (P::OT, 1),
            Slot::Iol1 => (P::IOL, 0),
            Slot::Iol2 => (P::IOL, 1),
            Slot::Iol3 => (P::IOL, 2),
            Slot::Edge1 => (P::EDGE, 0),
            Slot::Edge2 => (P::EDGE, 1),
            Slot::Dt1 => (P::DT, 0),
            Slot::Dt2 => (P::DT, 1),
            Slot::Mike => (P::LB, 0),
            Slot::Will => (P::LB, 1),
            Slot::Sam => (P::LB, 2),
            Slot::Cb1 => (P::CB, 0),
            Slot::Cb2 => (P::CB, 1),
            Slot::Nb => (P::CB, 2),
            Slot::Fs => (P::S, 0),
            Slot::Ss => (P::S, 1),
        }
    }
}

/// A feature the table reads: a rating (its index) or his weight.
pub const WEIGHT: u8 = u8::MAX;

pub fn feature_name(f: u8) -> String {
    if f == WEIGHT { "Weight".to_string() } else { format!("{:?}", Attr::ALL[f as usize]) }
}

fn feature_of(s: &str) -> Option<u8> {
    if s == "Weight" {
        return Some(WEIGHT);
    }
    Attr::ALL.iter().position(|a| format!("{a:?}") == s).map(|k| k as u8)
}

/// The typical man's number in a feature at a slot, at the level: what the
/// table's weights are read about. He is the level's typical man at that
/// place on a depth chart (`synthetic::typical_at`: a team's second tight
/// end about the typical second tight end, not the typical starter), and
/// the fullback the typical fullback; the measuring team's men sit there,
/// so a team like the level's typical one leans nowhere.
pub fn reference(level: Level, slot: Slot, f: u8) -> f64 {
    let (pos, depth) = slot.typical_man();
    let man = if slot == Slot::Fb { typical_fb(level) } else { typical_at(level, pos, depth) };
    if f == WEIGHT { man.1 } else { man.0[f as usize] }
}

/// How far a man sits from the typical man at the slot in a feature.
pub fn deviation(level: Level, slot: Slot, p: &GamePlayer, f: u8) -> f64 {
    deviation_in(level, None, slot, p, f)
}

/// How far a man sits from the typical man at the slot in a feature in his
/// own league (`LeagueMen`), or at the level when he has none.
pub fn deviation_in(level: Level, league: Option<&LeagueMen>, slot: Slot, p: &GamePlayer, f: u8) -> f64 {
    let v = if f == WEIGHT { p.weight } else { p.a(Attr::ALL[f as usize]) };
    v - reference_in(level, league, slot, f)
}

/// The typical man's number in a feature at a slot in a league: its own
/// typical man when the world gave it one, else the level's.
pub fn reference_in(level: Level, league: Option<&LeagueMen>, slot: Slot, f: u8) -> f64 {
    match league.and_then(|l| l.get(slot, f)) {
        Some(v) => v,
        None => reference(level, slot, f),
    }
}

/// The typical starting passer's rating in `a` a quarterback is read about:
/// his own league's this season when the world gave his team one, else his
/// level's. Every read a passer makes (the blitz he knows is coming, his
/// feel for a man he can't see, his reads of the field, his placement, his
/// poise) sits about him. Read about the test league's, a world's passers
/// were all slow to see the rush: seed 661's FBS starters read 5 to 10
/// points under them on the mental ratings, so a five-man rush sacked them
/// on 12.7% of dropbacks (real NFL 8.1%) and a six-man rush on 19.7% (9.0%).
pub fn typical_passer(level: Level, league: Option<&LeagueMen>, a: Attr) -> f64 {
    match league.and_then(|l| l.get(Slot::Qb, a.index() as u8)) {
        Some(v) => v,
        None => super::synthetic::typical_starter(level, Position::QB, a),
    }
}

/// The typical passer on a roster, backups with him: the level's, moved by
/// how far his league's starter is from the level's (a league's table keeps
/// its starters alone).
pub fn typical_passers(level: Level, league: Option<&LeagueMen>, a: Attr) -> f64 {
    use super::synthetic::{typical, typical_starter};
    typical(level, Position::QB, a) + typical_passer(level, league, a) - typical_starter(level, Position::QB, a)
}

/// The typical starting corner's or safety's rating in `a`, the two spots
/// together, in the league a passer throws in (his level's without one): what
/// every defender at a thrown ball is read about, whoever he is, so the man
/// better at the job plays it better. Read about his own position's typical
/// starter, a linebacker found the ball over his shoulder sooner than a
/// safety and judged its flight better, and touched twice his real share.
pub fn typical_back(level: Level, league: Option<&LeagueMen>, a: Attr) -> f64 {
    let f = a.index() as u8;
    [Slot::Cb1, Slot::Cb2, Slot::Fs, Slot::Ss].iter().map(|&s| reference_in(level, league, s, f)).sum::<f64>() / 4.0
}

/// The typical starter's rating in `a` among the men a defender lines up as
/// (his label in the snap: the two inside linebackers for any linebacker, the
/// safeties for a safety, and so on), in the league the game is played in
/// (his level's without one). A world's linebackers sit 4 to 15 points under
/// the level's typical man on the mental ratings, so a man read about the
/// level's was slow and loud for no reason of his own.
pub fn typical_defender(level: Level, league: Option<&LeagueMen>, label: &str, a: Attr) -> f64 {
    let slots = match label {
        "DE" => [Slot::Edge1, Slot::Edge2],
        "DT" => [Slot::Dt1, Slot::Dt2],
        "LB" => [Slot::Mike, Slot::Will],
        "FS" | "SS" => [Slot::Fs, Slot::Ss],
        _ => [Slot::Cb1, Slot::Cb2],
    };
    slots.iter().map(|&s| reference_in(level, league, s, a.index() as u8)).sum::<f64>() / 2.0
}

/// The typical man in coverage at a position in the league a passer throws
/// in: a corner or a safety about the starting backs (`typical_back`), a
/// linebacker about the starting linebackers.
pub fn typical_cover(level: Level, league: Option<&LeagueMen>, pos: Position, a: Attr) -> f64 {
    let f = a.index() as u8;
    match pos {
        Position::CB | Position::S => typical_back(level, league, a),
        Position::LB => {
            [Slot::Sam, Slot::Mike, Slot::Will].iter().map(|&s| reference_in(level, league, s, f)).sum::<f64>() / 3.0
        }
        _ => super::synthetic::typical_starter(level, pos, a),
    }
}

/// The typical starting receiver's rating in `a` at a position in the
/// league a passer throws in (his level's without one).
pub fn typical_target(level: Level, league: Option<&LeagueMen>, pos: Position, a: Attr) -> f64 {
    let slot = match pos {
        Position::WR => &[Slot::Wr1, Slot::Wr2, Slot::Wr3][..],
        Position::TE => &[Slot::Te1],
        Position::RB => &[Slot::Rb],
        _ => return super::synthetic::typical_starter(level, pos, a),
    };
    slot.iter().map(|&s| reference_in(level, league, s, a.index() as u8)).sum::<f64>() / slot.len() as f64
}

/// The usual man on the field at a receiver's, a tight end's or a back's job
/// in his league: the starters and the men who come in for them, each by how
/// much he plays, since a second tight end works less hard than the first
/// and makes a third of the blocks. Read about the starters alone, the men
/// on the field sat under the usual man and every level's runs lost 1%.
pub fn typical_worker(level: Level, league: Option<&LeagueMen>, label: &str, a: Attr) -> f64 {
    let at = |s: Slot| reference_in(level, league, s, a.index() as u8);
    match label {
        "WR" => typical_target(level, league, Position::WR, a),
        "TE" => 0.55 * at(Slot::Te1) + 0.33 * at(Slot::Te2) + 0.12 * at(Slot::Te3),
        "FB" => at(Slot::Fb),
        _ => {
            let man = |k: usize| typical_at(level, Position::RB, k).0[a.index()];
            at(Slot::Rb) - 0.4 * (man(0) - man(1))
        }
    }
}

/// One slot's row in `LeagueMen`: his ratings in `Attr::ALL` order, then
/// his weight.
const ROW: usize = crate::attributes::ATTRIBUTE_COUNT + 1;

/// A league's own typical men this season (realism audit, the run lean):
/// the mean ratings and weight of the man at each slot as the league's play
/// callers read their own men at kickoff with everyone dressed
/// (`flow::league_men`). A play caller knows what his back's speed is worth
/// against the backs his league plays with and the defenders it plays
/// against, not against a test league's: world seed 321's FBS backs and
/// receivers are 12 to 17 points faster than the FBS test league's typical
/// men, so on the test league's men every staff leaned to the wide runs (32%
/// of its backs' runs called outside, 26% with the lean off). The world
/// works one out for each league on its first game day of the season and
/// hands it to the engine with each team (`GameTeam::league`), so a save, a
/// replay and a game played live read the same men.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LeagueMen {
    /// Each slot's typical man in `Slot::ALL` order, `cols` numbers a slot
    /// (the ratings' own f32).
    men: Vec<f32>,
    /// The numbers a slot when it was worked out: a table from before a
    /// new rating is read as no table (the level's typical men).
    cols: u16,
    /// The teams it was read from.
    pub teams: u32,
    /// The mean weight of the league's men at each position, every man on
    /// the teams' rosters (`Position::ALL` order), as
    /// `synthetic::typical_body` reads the level's: the blitz lean's
    /// linebackers and corners sit about them.
    #[serde(default)]
    weight: Vec<f32>,
    /// The mean hitter read of the men listed at free safety and at strong
    /// safety (`scrimmage::hitter`), as `synthetic::typical_hitter` reads
    /// the level's: the safeties' shell lean sits about them.
    #[serde(default)]
    hit: Vec<f32>,
    /// The mean ratings of the teams' long snappers (`Attr::ALL` order), the
    /// best snapper each lists: a kick's wall reads its snapper about them.
    /// Empty in a table from before it kept them.
    #[serde(default)]
    snapper: Vec<f32>,
    /// How far the league's third safeties have pulled ahead of its third
    /// corners since the clubs' packages were sized (`flow::third_backs`), at
    /// the nickel's job, at the strong safety's and on the corners' own list:
    /// taken off a safety who wants a corner's place. Only an open career's
    /// NFL has one.
    #[serde(default)]
    pub thirds: [f32; 3],
}

/// A league's typical men being summed, team by team in the league's order,
/// so a world reads the same table on any machine and core count, and a
/// league too big to hold every team at once (a state's high schools) adds
/// them a batch at a time (`flow::league_add`).
#[derive(Clone, Debug, Default)]
pub struct LeagueSum {
    sum: Vec<f64>,
    n: [u32; SLOTS],
    body: Vec<(f64, u32)>,
    hit: [(f64, u32); 2],
    snapper: (Vec<f64>, u32),
    teams: u32,
}

impl LeagueSum {
    /// Adds one team: its players and its men at the slots on both sides of
    /// the ball.
    pub fn add(&mut self, players: &[GamePlayer], men: &Men, level: Level) {
        use crate::positions::{POSITION_COUNT, Position};
        if self.sum.is_empty() {
            self.sum = vec![0.0; SLOTS * ROW];
            self.body = vec![(0.0, 0); POSITION_COUNT];
        }
        for s in Slot::ALL {
            let Some(p) = men[s as usize].and_then(|i| players.get(i)) else { continue };
            let row = &mut self.sum[s as usize * ROW..(s as usize + 1) * ROW];
            for a in Attr::ALL {
                row[a.index()] += p.a(a);
            }
            row[ROW - 1] += p.weight;
            self.n[s as usize] += 1;
        }
        let snapper = players
            .iter()
            .filter(|p| p.position == Position::LS)
            .max_by(|a, b| a.a(Attr::LongSnapping).same_cmp(&b.a(Attr::LongSnapping)).then(b.id.cmp(&a.id)));
        if let Some(p) = snapper {
            self.snapper.0.resize(ROW - 1, 0.0);
            for a in Attr::ALL {
                self.snapper.0[a.index()] += p.a(a);
            }
            self.snapper.1 += 1;
        }
        for p in players {
            let b = &mut self.body[p.position.index()];
            b.0 += p.weight;
            b.1 += 1;
            let k = match p.spot {
                crate::spots::Spot::FS => 0,
                crate::spots::Spot::SS => 1,
                _ => continue,
            };
            if p.position == Position::S {
                self.hit[k].0 += super::scrimmage::hitter(level, p);
                self.hit[k].1 += 1;
            }
        }
        self.teams += 1;
    }

    /// The teams added so far.
    pub fn teams(&self) -> u32 {
        self.teams
    }

    /// The mean man at each slot over the teams added. A slot no team fills
    /// keeps the level's typical man, and so does a position or a safety job
    /// nobody holds.
    pub fn finish(&self, level: Level) -> LeagueMen {
        use crate::positions::Position;
        let mut men = vec![0.0f32; SLOTS * ROW];
        for s in Slot::ALL {
            for c in 0..ROW {
                let k = s as usize * ROW + c;
                let f = if c == ROW - 1 { WEIGHT } else { c as u8 };
                let v = match self.n[s as usize] {
                    0 => reference(level, s, f),
                    m => self.sum[k] / m as f64,
                };
                men[k] = v as f32;
            }
        }
        let weight = Position::ALL
            .iter()
            .map(|&pos| match self.body.get(pos.index()).copied().unwrap_or_default() {
                (_, 0) => super::synthetic::typical_body(level, pos).1 as f32,
                (w, m) => (w / m as f64) as f32,
            })
            .collect();
        let hit = [crate::spots::Spot::FS, crate::spots::Spot::SS]
            .iter()
            .zip(self.hit)
            .map(|(&spot, h)| match h {
                (_, 0) => super::synthetic::typical_hitter(level, spot) as f32,
                (v, m) => (v / m as f64) as f32,
            })
            .collect();
        let snapper = self.snapper.0.iter().map(|v| (v / self.snapper.1 as f64) as f32).collect();
        LeagueMen { men, cols: ROW as u16, teams: self.teams, weight, hit, snapper, thirds: [0.0; 3] }
    }
}

impl LeagueMen {
    /// The mean weight of the league's men at a position (None for a table
    /// from before it kept them).
    pub fn weight_at(&self, pos: crate::positions::Position) -> Option<f64> {
        match self.weight.len() {
            crate::positions::POSITION_COUNT => Some(self.weight[pos.index()] as f64),
            _ => None,
        }
    }

    /// The mean hitter read of the men the league lists at free safety
    /// (`Spot::FS`) or strong safety (anything else), None for a table from
    /// before it kept them.
    pub fn hitter_at(&self, spot: crate::spots::Spot) -> Option<f64> {
        match self.hit.len() {
            2 => Some(self.hit[if spot == crate::spots::Spot::FS { 0 } else { 1 }] as f64),
            _ => None,
        }
    }

    /// The typical long snapper's rating (None for a table from before it
    /// kept him, or a league with none).
    pub fn snapper_at(&self, a: Attr) -> Option<f64> {
        if self.cols as usize != ROW {
            return None;
        }
        self.snapper.get(a.index()).map(|&v| v as f64)
    }

    /// The typical man's number in a feature at a slot (None for a table
    /// from before a new rating).
    pub fn get(&self, slot: Slot, f: u8) -> Option<f64> {
        if self.cols as usize != ROW {
            return None;
        }
        let c = if f == WEIGHT { ROW - 1 } else { f as usize };
        self.men.get(slot as usize * ROW + c).map(|&v| v as f64)
    }

    /// The Discipline of the league's typical starter: the mean over the men
    /// who play most snaps, without the fullback and the second and third
    /// tight ends (`Crew::standard`).
    pub fn discipline(&self) -> Option<f64> {
        let on = Slot::ALL.into_iter().filter(|s| !matches!(s, Slot::Fb | Slot::Te2 | Slot::Te3));
        let men: Option<Vec<f64>> = on.map(|s| self.get(s, Attr::Discipline.index() as u8)).collect();
        men.map(|m| m.iter().sum::<f64>() / m.len() as f64)
    }
}

// ------------------------------------------------------------------ cells

/// The personnel groups the table weighs (`group:<name>:<run|pass>`).
pub const GROUPS: [Personnel; 6] =
    [Personnel::P11, Personnel::P12, Personnel::P13, Personnel::P21, Personnel::P22, Personnel::P10];

pub const PASS_N: usize = PASS_CONCEPTS.len();
pub const RUN_N: usize = RUN_CONCEPTS.len();
pub const LOOKS: usize = 2 * COVERAGE_COUNT - 1;

/// One call or look the table weighs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// A pass concept, straight or off the run fake (a play-action
    /// concept's own row is its faked one).
    Pass(usize, bool),
    /// A run concept (`RUN_CONCEPTS` order).
    Run(usize),
    /// A personnel group's runs (false) or passes (true).
    Group(usize, bool),
    /// The back on the field on short yardage (true) or a passing down:
    /// the chance the snap converts.
    Sit(bool),
    /// A coverage and pressure (`calling::col`): yards the offense gains.
    Look(usize),
    /// Base (false) or nickel (true) personnel against three receivers,
    /// against their runs (false) or passes (true).
    DPers(bool, bool),
}

const CELLS: usize = 2 * PASS_N + RUN_N + 2 * GROUPS.len() + 2 + LOOKS + 4;

impl Cell {
    fn id(self) -> usize {
        match self {
            Cell::Pass(i, fake) => i + if fake { PASS_N } else { 0 },
            Cell::Run(k) => 2 * PASS_N + k,
            Cell::Group(g, pass) => 2 * PASS_N + RUN_N + 2 * g + pass as usize,
            Cell::Sit(short) => 2 * PASS_N + RUN_N + 2 * GROUPS.len() + (!short) as usize,
            Cell::Look(c) => 2 * PASS_N + RUN_N + 2 * GROUPS.len() + 2 + c,
            Cell::DPers(nickel, pass) => {
                2 * PASS_N + RUN_N + 2 * GROUPS.len() + 2 + LOOKS + 2 * nickel as usize + pass as usize
            }
        }
    }

    /// The cell's name in the table.
    pub fn name(self) -> String {
        match self {
            Cell::Pass(i, false) => format!("pass:{}", PASS_CONCEPTS[i].name),
            Cell::Pass(i, true) => format!("fake:{}", PASS_CONCEPTS[i].name),
            Cell::Run(k) => format!("run:{:?}", RUN_CONCEPTS[k]),
            Cell::Group(g, pass) => format!("group:{}:{}", GROUPS[g].name(), if pass { "pass" } else { "run" }),
            Cell::Sit(true) => "sit:short".to_string(),
            Cell::Sit(false) => "sit:third".to_string(),
            Cell::Look(c) => format!("look:{}", look_name(c)),
            Cell::DPers(nickel, pass) => {
                format!("dpers:{}:{}", if nickel { "Nickel" } else { "Base" }, if pass { "pass" } else { "run" })
            }
        }
    }

    pub fn from_name(s: &str) -> Option<Cell> {
        let (kind, rest) = s.split_once(':')?;
        match kind {
            "pass" | "fake" => PASS_CONCEPTS.iter().position(|p| p.name == rest).map(|i| Cell::Pass(i, kind == "fake")),
            "run" => RUN_CONCEPTS.iter().position(|r| format!("{r:?}") == rest).map(Cell::Run),
            "group" => {
                let (g, k) = rest.split_once(':')?;
                GROUPS.iter().position(|p| p.name() == g).map(|g| Cell::Group(g, k == "pass"))
            }
            "sit" => Some(Cell::Sit(rest == "short")),
            "look" => (0..LOOKS).find(|&c| look_name(c) == rest).map(Cell::Look),
            "dpers" => {
                let (p, k) = rest.split_once(':')?;
                Some(Cell::DPers(p == "Nickel", k == "pass"))
            }
            _ => None,
        }
    }
}

/// A look column's coverage and pressure (`calling::col`): Cover 0 with
/// the double-A blitz (the column's name; the tables measure it on Cover
/// 0's own rush, `calling::cover0_pressure`), then each other coverage
/// with four rushers and with a linebacker blitz.
pub fn look_of(c: usize) -> (Coverage, Pressure) {
    if c == 0 {
        return (Coverage::Cover0, Pressure::DoubleA);
    }
    let k = c.div_ceil(2);
    (Coverage::ALL[k], if c % 2 == 1 { Pressure::Four } else { Pressure::LbBlitz })
}

fn look_name(c: usize) -> String {
    let (cov, p) = look_of(c);
    format!("{cov:?}/{p:?}")
}

/// Every cell, in table order.
pub fn all_cells() -> Vec<Cell> {
    let mut v: Vec<Cell> = (0..PASS_N).map(|i| Cell::Pass(i, false)).collect();
    v.extend((0..PASS_N).map(|i| Cell::Pass(i, true)));
    v.extend((0..RUN_N).map(Cell::Run));
    for g in 0..GROUPS.len() {
        v.push(Cell::Group(g, false));
        v.push(Cell::Group(g, true));
    }
    v.push(Cell::Sit(true));
    v.push(Cell::Sit(false));
    v.extend((0..LOOKS).map(Cell::Look));
    for nickel in [false, true] {
        for pass in [false, true] {
            v.push(Cell::DPers(nickel, pass));
        }
    }
    v
}

// ------------------------------------------------------------------ the table

struct Table {
    /// The distinct men and features the table reads.
    pairs: Vec<(Slot, u8)>,
    /// Each cell's weights: (pair, yards a point).
    cells: Vec<Vec<(u16, f32)>>,
}

fn table() -> &'static Table {
    static T: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    T.get_or_init(|| parse(ROSTER_VALUES_CSV))
}

fn parse(csv: &str) -> Table {
    let mut t = Table { pairs: Vec::new(), cells: vec![Vec::new(); CELLS] };
    for line in csv.lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        if f.len() < 4 {
            continue;
        }
        let (Some(cell), Some(slot), Some(feat), Ok(w)) =
            (Cell::from_name(f[0]), Slot::from_name(f[1]), feature_of(f[2]), f[3].trim().parse::<f32>())
        else {
            continue;
        };
        if w == 0.0 {
            continue;
        }
        let k = match t.pairs.iter().position(|&p| p == (slot, feat)) {
            Some(k) => k,
            None => {
                t.pairs.push((slot, feat));
                t.pairs.len() - 1
            }
        };
        t.cells[cell.id()].push((k as u16, w));
    }
    t
}

/// The men a side has at each slot this snap (indices into its players).
pub type Men = [Option<usize>; SLOTS];

/// Each read man's deviation for every pair the table reads (zero for a
/// slot nobody fills), about his league's typical man.
fn deviations(players: &[GamePlayer], men: &Men, level: Level, league: Option<&LeagueMen>, offense: bool) -> Vec<f64> {
    table()
        .pairs
        .iter()
        .map(|&(slot, f)| {
            if slot.offense() != offense {
                return 0.0;
            }
            men[slot as usize].map_or(0.0, |i| deviation_in(level, league, slot, &players[i], f))
        })
        .collect()
}

fn value(dev: &[f64], cell: Cell) -> f32 {
    table().cells[cell.id()].iter().map(|&(k, w)| w as f64 * dev[k as usize]).sum::<f64>() as f32
}

/// What each offensive call gains from the offense's men, in the table's
/// yards over the typical team's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OffFit {
    pub pass: [f32; PASS_N],
    pub fake: [f32; PASS_N],
    pub run: [f32; RUN_N],
    /// Each group's runs and passes (`GROUPS` order).
    pub group: [[f32; 2]; 6],
    /// How good a receiver each man is for his kind (`Hands`).
    pub hands: Hands,
}

/// The offense's men as receivers, in points over their league's typical
/// starter (`scrimmage::receiving_read`), None where nobody can go: the
/// receivers and tight ends in the depth chart's order, the back and the
/// fullback. The play caller leans to the plays that look at his best man
/// first (lane D06, `look_lean`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hands {
    pub wr: [Option<f32>; 3],
    pub te: [Option<f32>; 3],
    pub rb: Option<f32>,
    pub fb: Option<f32>,
    /// How often his level gives a tight end a place he could have
    /// (`first_look::ends_share`).
    pub ends: f32,
}

impl Hands {
    fn of(players: &[GamePlayer], men: &Men, level: Level, league: Option<&LeagueMen>) -> Hands {
        use Slot as S;
        let refs = super::scrimmage::feed_refs(league);
        let at = |s: Slot| men[s as usize].map(|i| super::scrimmage::receiving_read(level, &players[i], refs) as f32);
        Hands {
            wr: [at(S::Wr1), at(S::Wr2), at(S::Wr3)],
            te: [at(S::Te1), at(S::Te2), at(S::Te3)],
            rb: at(S::Rb),
            fb: at(S::Fb),
            ends: super::first_look::ends_share(level) as f32,
        }
    }

    /// The man in receiver's or tight end's place `k` of `n`, as the staff
    /// seats its best one there (`first_look::seat_chance`).
    fn seated(room: &[Option<f32>; 3], k: usize, n: usize) -> Option<f64> {
        let his = (*room.get(k)?)? as f64;
        let best = room.iter().take(n).flatten().fold(his, |b, &x| b.max(x as f64));
        Some(if best > his { his + (best - his) * super::first_look::seat_chance(best - his) } else { his })
    }

    /// How good the man is whom pass `i` looks at first with group `p`, and
    /// the best man on the field, both as `Hands` reads them. None for a
    /// screen, a throw off a run call and a group with nobody to read.
    pub fn first(&self, i: usize, p: Personnel) -> Option<[f64; 2]> {
        use super::playbook::{ORole, can_turn, drawn, extra_ends, reads_of};
        if !super::first_look::has_reads(super::playbook::pass_concept(i)) {
            return None;
        }
        let wides = p.wide_receivers().min(3);
        let ends = p.has(ORole::TE) as usize + extra_ends(p).len();
        let at = |r: ORole| match r {
            ORole::X => Hands::seated(&self.wr, 0, wides),
            ORole::Z => Hands::seated(&self.wr, 1, wides),
            ORole::Slot | ORole::Slot2 | ORole::Slot3 => Hands::seated(&self.wr, 2, wides),
            ORole::TE => Hands::seated(&self.te, 0, ends),
            ORole::TE2 => Hands::seated(&self.te, 1, ends),
            ORole::TE3 => Hands::seated(&self.te, 2, ends),
            ORole::RB => self.rb.map(|x| x as f64),
            ORole::FB => self.fb.map(|x| x as f64),
            _ => None,
        };
        let first = |inside: bool| reads_of(drawn(i, inside), p).find_map(at);
        let mut man = first(false)?;
        // The play drawn its other way, as often as the staff draws it so.
        let slot = self.wr[2].filter(|_| p.has(ORole::Slot));
        if can_turn(i, slot.is_some(), p.has(ORole::TE))
            && let (Some(te), Some(his)) = (self.te[0], first(true))
        {
            let best = self.wr[..wides].iter().flatten().fold(f32::MIN, |b, &x| b.max(x));
            let q = super::first_look::turn_chance(i, slot.map(|x| x as f64), te as f64, best as f64, self.ends as f64);
            man = (1.0 - q) * man + q * his;
        }
        let best = self.wr[..wides].iter().chain(&self.te[..ends.min(3)]).chain([&self.rb]).flatten();
        Some([man, best.fold(man, |b, &x| b.max(x as f64))])
    }
}

/// What each defensive look gives up with the defense's men, in yards the
/// offense gains over what it gains on the typical team (below zero, his
/// men take yards away).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DefFit {
    pub look: [f32; LOOKS],
    /// Base and nickel personnel against three receivers' runs and passes.
    pub dpers: [[f32; 2]; 2],
}

impl OffFit {
    /// What each call gains from these men, read about the typical men of
    /// the team's league (`league`; None: the level's).
    pub fn of(players: &[GamePlayer], men: &Men, level: Level, league: Option<&LeagueMen>) -> OffFit {
        let dev = deviations(players, men, level, league, true);
        let mut f = OffFit::default();
        for i in 0..PASS_N {
            f.pass[i] = value(&dev, Cell::Pass(i, false));
            f.fake[i] = value(&dev, Cell::Pass(i, true));
        }
        for k in 0..RUN_N {
            f.run[k] = value(&dev, Cell::Run(k));
        }
        for g in 0..GROUPS.len() {
            f.group[g] = [value(&dev, Cell::Group(g, false)), value(&dev, Cell::Group(g, true))];
        }
        f.hands = Hands::of(players, men, level, league);
        f
    }

    /// How much more these men gain running than throwing: the mean of the
    /// runs the table prices less the mean of the passes. A run the table
    /// has no row for yet (the midline and the rocket toss, option offense
    /// OP1) says nothing of the men, so it isn't counted as a zero.
    pub fn runs_over_passes(&self) -> f64 {
        let priced = |k: &usize| !table().cells[Cell::Run(*k).id()].is_empty();
        let runs: Vec<f64> = (0..RUN_N).filter(priced).map(|k| self.run[k] as f64).collect();
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        let passes = self.pass.map(|x| x as f64);
        mean(&runs) - mean(&passes)
    }

    /// A group's runs or passes (zero for a group the table doesn't weigh).
    pub fn group_of(&self, p: Personnel, pass: bool) -> f64 {
        GROUPS.iter().position(|&g| g == p).map_or(0.0, |g| self.group[g][pass as usize] as f64)
    }
}

impl DefFit {
    /// What each look gives up with these men, read about the typical men
    /// of the team's league (`league`; None: the level's).
    pub fn of(players: &[GamePlayer], men: &Men, level: Level, league: Option<&LeagueMen>) -> DefFit {
        let dev = deviations(players, men, level, league, false);
        let mut f = DefFit::default();
        for c in 0..LOOKS {
            f.look[c] = value(&dev, Cell::Look(c));
        }
        for nickel in [false, true] {
            for pass in [false, true] {
                f.dpers[nickel as usize][pass as usize] = value(&dev, Cell::DPers(nickel, pass));
            }
        }
        f
    }
}

/// The offense's men by a depth chart alone, everyone dressed: for a draft
/// of your call sheet before the week (`world::plans`). The fullback is a
/// back or tight end past the first, the one rated best there.
pub fn depth_men(team: &super::roster::GameTeam, depth: &super::roster::Depth) -> Men {
    use Slot as S;
    let mut m: Men = [None; SLOTS];
    let fill = |pos: Position, slots: &[Slot], m: &mut Men| {
        for (k, &s) in slots.iter().enumerate() {
            m[s as usize] = depth.list(pos).get(k).copied();
        }
    };
    fill(Position::QB, &[S::Qb], &mut m);
    fill(Position::RB, &[S::Rb], &mut m);
    fill(Position::WR, &[S::Wr1, S::Wr2, S::Wr3], &mut m);
    fill(Position::TE, &[S::Te1, S::Te2, S::Te3], &mut m);
    fill(Position::OT, &[S::Ot1, S::Ot2], &mut m);
    fill(Position::IOL, &[S::Iol1, S::Iol2, S::Iol3], &mut m);
    let fb = crate::spots::Spot::FB.index();
    m[S::Fb as usize] = depth
        .list(Position::RB)
        .iter()
        .skip(1)
        .chain(depth.list(Position::TE).iter().skip(1))
        .copied()
        .max_by(|&a, &b| team.players[a].spot_r[fb].same_cmp(&team.players[b].spot_r[fb]));
    m
}

/// The defense's men the same way: the line by the depth chart, the
/// linebackers, corners and safeties by the jobs the game names them to
/// with everyone fresh (`flow::seating`).
pub fn depth_men_def(team: &super::roster::GameTeam, depth: &super::roster::Depth, level: Level) -> Men {
    use Slot as S;
    let mut m: Men = [None; SLOTS];
    for (pos, slots) in [(Position::EDGE, [S::Edge1, S::Edge2]), (Position::DT, [S::Dt1, S::Dt2])] {
        for (k, s) in slots.into_iter().enumerate() {
            m[s as usize] = depth.list(pos).get(k).copied();
        }
    }
    let named = super::flow::seating(team, level);
    let jobs = [
        (S::Sam, "SAM", 0),
        (S::Mike, "MIKE", 0),
        (S::Will, "WILL", 0),
        (S::Cb1, "CB", 0),
        (S::Cb2, "CB", 1),
        (S::Nb, "NICKEL", 0),
        (S::Fs, "FS", 0),
        (S::Ss, "SS", 0),
    ];
    for (s, job, nth) in jobs {
        let id = named.at(job, nth);
        m[s as usize] = team.players.iter().position(|p| Some(p.id) == id);
    }
    m
}

/// How much more often a down's snaps must convert with another back for an
/// AI staff to put him on for it (item 11): one point of the chance, so a
/// back only a shade better stays on the bench, as a staff keeps its
/// starter on for his rhythm and to show the defense nothing (proposed,
/// not confirmed).
pub const SIT_EDGE: f64 = 0.01;

/// A back's worth on short yardage (true) or a passing down: how much more
/// often the snap converts with him on the field than with the typical
/// starting back of his league (item 11; `league` None: the level's).
pub fn back_value(p: &GamePlayer, level: Level, league: Option<&LeagueMen>, short: bool) -> f64 {
    let t = table();
    t.cells[Cell::Sit(short).id()]
        .iter()
        .map(|&(k, w)| {
            let (slot, f) = t.pairs[k as usize];
            if slot == Slot::Rb { w as f64 * deviation_in(level, league, Slot::Rb, p, f) } else { 0.0 }
        })
        .sum()
}

/// The table's lines for a cell, for the tools and the docs: (slot,
/// feature, weight).
pub fn weights(cell: Cell) -> Vec<(Slot, u8, f32)> {
    let t = table();
    t.cells[cell.id()].iter().map(|&(k, w)| (t.pairs[k as usize].0, t.pairs[k as usize].1, w)).collect()
}
