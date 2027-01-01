//! The tracked play simulation (topics 1 and 2). Every player is an agent
//! with a position and velocity updated ten times a second. Movement is
//! physics (top speed, acceleration, cutting), each player only reacts to
//! what he can see, blocks are running battles, and tackles are fights
//! that play out step by step.

use super::geom::{DT, V2, back_line, end_line, goal, mid, v2, width};
use super::roster::GamePlayer;
use crate::attributes::{ATTRIBUTE_COUNT, Attr};
use crate::player::Level;
use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::tendencies::Tend;

/// Players on the field at most, for the compact per-tick scans.
pub(crate) const MAX_AGENTS: usize = 32;

/// The level's typical hit (engine gaps item 7), as a share of the NFL's:
/// the mean force of a tackle and of a sack at each level on
/// `match_check` (seed 1, the NFL and FBS 2,000 games, high school 1,000).
/// A hit is read against it, as ratings are read against the level's
/// typical starter, so a typical college back fumbles under a typical
/// college hit about as often as a typical NFL back does under an NFL
/// one (before, FBS lost 0.37 fumbles a team game and high school 0.26).
/// FCS and small colleges take FBS's, unmeasured: `match_check` plays
/// neither. (Sizes proposed, not confirmed.)
pub fn hit_scale(level: Level, sack: bool) -> f64 {
    match (level, sack) {
        (Level::NFL, _) => 1.0,
        (Level::HS, false) => 0.62,
        (Level::HS, true) => 0.76,
        (_, false) => 0.82,
        (_, true) => 0.96,
    }
}

/// Each attribute's fatigue weight in `Attr::ALL` order: the same numbers
/// as `Attr::profile().fatigue`, copied once when the game is built, so
/// `Agent::new` reads them straight from one list (world speed lane).
const FATIGUE: [f64; ATTRIBUTE_COUNT] = {
    let mut f = [0.0; ATTRIBUTE_COUNT];
    let mut i = 0;
    while i < ATTRIBUTE_COUNT {
        f[i] = crate::attributes::ATTRIBUTE_PROFILES[Attr::ALL[i] as usize].fatigue;
        i += 1;
    }
    f
};

/// The ball carrier's 15 candidate headings (cosine, sine), worked out once.
fn headings() -> &'static [(f64, f64); 15] {
    static H: std::sync::OnceLock<[(f64, f64); 15]> = std::sync::OnceLock::new();
    H.get_or_init(|| {
        let mut h = [(0.0, 0.0); 15];
        for (k, x) in h.iter_mut().enumerate() {
            let ang = (k as f64 - 7.0) * 0.19;
            *x = (ang.same_cos(), ang.same_sin());
        }
        h
    })
}

/// The vision cone's test `c.acos() < half` (`Sim::sees`), the same answer
/// for every `c` from -1 to 1 (both callers clamp it there; past 1 the
/// upper bound below would not hold) or NaN, and every `half`, with the arc
/// cosine worked out only when the angle is within a hair of `half` (world
/// speed lane). For 0 <= c <= 1, asin(c) = c + c^3/6 + sum a_n c^(2n+1)
/// with every a_n > 0 and a_n at most 3/40 from n = 2 on, so acos(c) is at
/// most pi/2 - c - c^3/6 and, for c under 1, at least that less the tail
/// bound 0.08 c^5/(1 - c^2); and acos(c) > pi/2 for c < 0. The 1e-9 margins are
/// millions of times the rounding in these few steps (under 1e-15) and the
/// library arc cosine's error (about an ulp, 2e-16),
/// so wherever a bound decides, `c.acos() < half` decides the same. A NaN
/// `c` gives false either way.
#[inline]
fn acos_lt(c: f64, half: f64) -> bool {
    if c >= 0.0 {
        let c2 = c * c;
        let up = std::f64::consts::FRAC_PI_2 - (c + c2 * c * (1.0 / 6.0));
        if up < half - 1e-9 {
            return true;
        }
        if c < 0.9 && up - 0.08 * c2 * c2 * c / (1.0 - c2) > half + 1e-9 {
            return false;
        }
    } else if half < 1.57 {
        return false;
    }
    c.same_acos() < half
}

/// Weather and setting for one game (topic 4).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Conditions {
    /// Degrees Fahrenheit.
    pub temperature: f64,
    /// Miles per hour, and the direction it blows toward along the field
    /// (+1 toward the end zone the home team defends in the first quarter).
    pub wind: f64,
    pub wind_along: f64,
    pub rain: bool,
    pub snow: bool,
    /// Feet above sea level.
    pub altitude: f64,
    pub turf: bool,
    /// 0-1: how loud the home crowd is. On a snap it is the noise the
    /// offense plays into (0 for the home offense).
    pub crowd: f64,
    /// 0-1, on a snap: how unused the offense is to this cold (a warm
    /// climate or dome team in a freezing game); grip and throws suffer.
    pub cold_unused: f64,
    /// 0-1, on a snap: legs still stiff from a lightning delay
    /// (`flow::STIFF_SNAPS`); they strain more.
    #[serde(default, skip_serializing_if = "none")]
    pub stiff: f64,
    /// 0-1: how much of the rain is still in the field, and on the ball,
    /// once it has stopped (`flow::DAMP_GRASS`); 0 on a dry field and while
    /// it still falls.
    #[serde(default, skip_serializing_if = "none")]
    pub soaked: f64,
}

fn none(x: &f64) -> bool {
    *x == 0.0
}

impl Conditions {
    /// How wet the ball plays, 0-1: all of it in rain or snow, what the
    /// field still holds after.
    pub fn wet(&self) -> f64 {
        if self.rain || self.snow { 1.0 } else { self.soaked }
    }

    /// `x`, a multiplier for a ball in the rain, on this ball.
    pub fn wet_times(&self, x: f64) -> f64 {
        if self.rain || self.snow { x } else { 1.0 + (x - 1.0) * self.soaked }
    }
}

impl Default for Conditions {
    fn default() -> Self {
        Conditions {
            temperature: 60.0,
            wind: 5.0,
            wind_along: 0.0,
            rain: false,
            snow: false,
            altitude: 500.0,
            turf: false,
            crowd: 0.6,
            cold_unused: 0.0,
            stiff: 0.0,
            soaked: 0.0,
        }
    }
}

/// An officiating crew's tendencies (topic 4): multipliers on how often
/// each kind of foul is called when it happens.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Crew {
    pub holding: f64,
    pub pass_interference: f64,
    pub pre_snap: f64,
    pub personal: f64,
    /// The Discipline of a typical man on the field, which the flags and
    /// everything else that reads his discipline sit about: the mean of the
    /// two teams' leagues' own typical starters
    /// (`roster_fit::LeagueMen::discipline`). 0 without their tables: the
    /// level's number (`rules::trait_norm`).
    #[serde(default)]
    pub standard: f64,
}

impl Crew {
    pub fn draw(rng: &mut Rng) -> Crew {
        let mut m = || clamp(rng.normal(1.0, 0.15), 0.6, 1.5);
        Crew { holding: m(), pass_interference: m(), pre_snap: m(), personal: m(), standard: 0.0 }
    }

    /// The Discipline of a typical man on this field (`standard`).
    pub fn typical(&self, level: Level) -> f64 {
        if self.standard > 0.0 { self.standard } else { super::rules::trait_norm(level, Attr::Discipline) }
    }

    /// A man's discipline on the 1-20 scale: 10 is a typical man on this
    /// field.
    #[cfg_attr(any(test, feature = "engine-reads"), track_caller)]
    #[inline]
    pub fn discipline(&self, p: &GamePlayer, level: Level) -> f64 {
        clamp(10.0 + (p.a(Attr::Discipline) - self.typical(level)) / super::rules::TRAIT_STEP, 1.0, 20.0)
    }
}

/// What a player is doing on this snap.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Job {
    Idle,
    /// Quarterback with the ball on a pass play.
    Passer,
    /// Pass protection on a rusher, or the next free one.
    PassBlock {
        target: Option<usize>,
    },
    /// Run block a defender, or climb to the second level.
    RunBlock {
        target: Option<usize>,
        pull: bool,
    },
    /// Running a route: waypoints, next waypoint, whether he settles.
    Route {
        pts: Vec<V2>,
        next: usize,
        settle: bool,
        #[serde(deserialize_with = "crate::save::leaked")]
        name: crate::save::Text,
        release_delay: f64,
    },
    /// A back taking a handoff: where he aims.
    Handoff {
        aim: V2,
        mesh: V2,
        at: f64,
    },
    /// Quarterback carrying out a run fake.
    Fake {
        to: V2,
    },
    /// Has the ball.
    Carrier,
    /// Rushing the passer through a lane, keeping contain on his side.
    Rush {
        lane: f64,
        contain: f64,
        mv: Move,
    },
    /// Playing a run gap (y at the line).
    Gap {
        y: f64,
    },
    /// Man coverage on a receiver.
    Man {
        target: usize,
        cushion: f64,
        lag: f64,
    },
    /// Zone: a landmark and how deep the zone is. A matched zone carries a
    /// receiver who goes vertical through it (pattern matching).
    Zone {
        spot: V2,
        deep: bool,
        width: f64,
        matched: bool,
    },
    /// Spying the quarterback (plays and tactics topic 5.4): mirror him
    /// from the second level, come at once if he runs.
    Spy,
    /// The pitch man on an option, keeping his relation to the quarterback.
    PitchMan,
    /// Chasing the ball.
    Pursue,
    /// Blocking for a ball carrier (returns, after a catch, after a turnover).
    Escort,
    /// Down and out of the play.
    Out,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Move {
    Speed,
    Power,
    Finesse,
}

impl Move {
    pub fn name(self) -> &'static str {
        ["speed rush", "bull rush", "spin move"][self as usize]
    }
}

/// A defender whose spot is off the line: rushing the passer, he blitzes
/// (scheme-fit item 21).
pub(crate) fn blitzer(label: &str) -> bool {
    matches!(label, "LB" | "CB" | "NB" | "FS" | "SS")
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Agent {
    /// How hard he pushes off to pick up speed, a share of his sprint's
    /// (`Sim::open_field`).
    #[serde(default)]
    pub push: f64,
    /// 0: the team snapping or kicking, 1: the other team.
    pub side: usize,
    /// Index into that team's players.
    pub p: usize,
    pub id: u32,
    #[serde(deserialize_with = "crate::save::leaked")]
    pub label: crate::save::Text,
    pub pos: V2,
    pub vel: V2,
    pub face: V2,
    /// His velocity with its length (`Agent::vel_len`), as last worked out:
    /// the same velocity has the same length, so it is not worked out again
    /// (world speed lane). Not saved.
    #[serde(skip)]
    pub vel_memo: (V2, f64),
    pub vmax: f64,
    pub accel: f64,
    /// Sprint time constant: speed builds as 1 - e^(-t/tau).
    pub tau: f64,
    pub cut: f64,
    pub mass: f64,
    pub job: Job,
    /// On the ground until this time.
    pub down_until: f64,
    pub engaged: Option<usize>,
    /// Effort spent this play, for fatigue.
    pub work: f64,
    /// When he knows what the play is (run or pass).
    pub read_at: f64,
    /// On a play fake (scheme-fit item 3): until this time he plays it as
    /// the run it shows, with the back carrying out the fake as the runner.
    #[serde(default)]
    pub fooled_until: f64,
    /// When he reacts to a thrown ball.
    pub ball_react: f64,
    /// He keeps his eyes where he chose (a backpedal facing the quarterback)
    /// until this time, whatever way he moves.
    pub face_lock: f64,
    /// A blown assignment this snap (topic 3).
    pub bust: bool,
    /// Last tackle attempt time on the current carrier.
    pub last_try: f64,
    /// Top speed reached this play, yards per second.
    pub top: f64,
    /// He has read the screen and is going for the back.
    pub smell: bool,
    /// He saw the ball leave the passer's hand (scheme-fit item 15): his
    /// eyes were on the passer at the throw, so he can track its flight as
    /// he runs to it, where a man watching his receiver has to find it late.
    #[serde(default)]
    pub saw_throw: bool,
    /// How far off he reads where the ball in the air will come down, as it
    /// leaves the passer's hand (`scrimmage::judged`).
    #[serde(default)]
    pub misjudge: V2,
    /// Whether he ran with the receiver as the ball was thrown to him
    /// (`scrimmage::on_his_hip`), so he looks back for it when the receiver
    /// does.
    #[serde(default)]
    pub in_phase: bool,
    /// A rusher on a stunt waits until this time before he loops; a press
    /// corner beaten clean at the line is off balance until it once his man
    /// is off his release (`scrimmage::jam_at_line`).
    pub hold_until: f64,
    /// His run fit (plays and tactics topic 1), taken once and kept to the
    /// end of the run: 0 none, 1 a back's from depth, 2 a linebacker's gap
    /// at the line, 3 the cutback man's, 4 a linebacker's who goes with the
    /// ball on the option (`scrimmage.rs`, `key_gaps`); the gap he fills,
    /// from his keys or, when he misread his fit, the wrong one (0 until he
    /// takes it, `misfit_gap`); and whether he misfits this snap.
    pub fit: u8,
    pub gap_y: f64,
    pub misfit: bool,
    /// What his football mind adds to his eyes this snap (`Agent::eye`), in
    /// rating points.
    #[serde(default)]
    pub mind: f64,
    /// A back on the force: the run came outside him on his side (bug 253).
    #[serde(default)]
    pub force: bool,
    /// A combination block (fix list S6.1): the linebacker he climbs to
    /// once the down lineman is controlled.
    pub climb: Option<usize>,
    /// Ratings with fatigue, injury and momentum in.
    #[serde(with = "serde_big_array::BigArray")]
    pub r: [f64; ATTRIBUTE_COUNT],
    /// How tired he is coming into the snap, 0-1 (old habits come back).
    pub tired: f64,
    /// A pass rusher who beat him, and when he has his feet back under
    /// him: he can't square that man up again before then.
    pub beat_by: Option<usize>,
    pub recover_at: f64,
    /// His top speed before the situation (Dynamic Links: Burner adds to
    /// it on deep routes, breakaways, returns and pursuit).
    #[serde(default)]
    pub vmax0: f64,
    /// Burner's top-speed gain when it applies (a share of top speed) and
    /// Bend's tighter turn at speed (0-1 of a full link).
    #[serde(default)]
    pub burner: f64,
    #[serde(default)]
    pub bend: f64,
    /// The day's talks on him (dialogue D4-D6): trait points of focus
    /// (discipline, concentration) and of composure, and heat (late hits).
    #[serde(default)]
    pub focus20: f64,
    #[serde(default)]
    pub poise20: f64,
    #[serde(default)]
    pub heat: f64,
    /// A safety's fit lean this snap (S-B, scheme-fit item 20): his slot's,
    /// the mean hitter read of the men his level's staffs list at free or
    /// strong safety (`synthetic::typical_hitter`), whoever plays it; 0 for
    /// everyone else.
    #[serde(default)]
    pub hit: f64,
    /// Fire on the field (coach fire): the rating points of power and
    /// effort already in his ratings (his Motor and his hit read them
    /// too), the tendency points on the fire habits, and the Contact
    /// points a big hit took from him (he hears footsteps).
    #[serde(default)]
    pub power: f64,
    /// His effort when the ball isn't his (`Sim::effort`), once the play has
    /// read it: spreads about his level's usual starter at his spot.
    #[serde(default)]
    pub hustle: Option<f64>,
    /// The share his effort adds to his route's pace this snap
    /// (`scrimmage::set_effort`).
    #[serde(default)]
    pub pace: f64,
    /// What his effort adds to the run block he is on, in rating points
    /// (`Sim::work_block`).
    #[serde(default)]
    pub block_work: f64,
    /// A man defender's look off a receiver who jogs
    /// (`scrimmage::set_effort`): from when he has his eyes on the passer.
    #[serde(default)]
    pub peek_at: Option<f64>,
    #[serde(default)]
    pub habits: f64,
    #[serde(default)]
    pub flinch: f64,
    /// A passer just hit: points off his habit of holding the ball
    /// (`talk::Pulse::rattle`).
    pub rattle: f64,
    /// How far gone he is waiting for a ball (`talk::Pulse::sour`).
    #[serde(default)]
    pub sour: f64,
    /// What his legs did this play with nobody touching him (engine gaps
    /// item 2): seconds near his top speed, and the speed he took off and
    /// turned (yards a second, read by how fast he was going) braking,
    /// cutting and pushing off. Read at the play's end (`Sim::non_contact`).
    #[serde(default)]
    pub sprint: f64,
    #[serde(default)]
    pub plant: f64,
    /// His time in blocks this play (engine gaps item 1): seconds, and
    /// seconds times the weight on him (his own and the men on the other
    /// side of the block, pounds). Read at the play's end (`Sim::wear`).
    #[serde(default)]
    pub grind: f64,
    #[serde(default)]
    pub grind_w: f64,
    /// The body part he is playing hurt on, or came back from (engine gaps
    /// item 17): it goes again more easily on every check.
    #[serde(default)]
    pub weak: Option<Weak>,
}

/// An offensive lineman, by his label.
#[inline]
pub(crate) fn is_off_line(label: &str) -> bool {
    matches!(label, "LT" | "LG" | "C" | "RG" | "RT")
}

impl Agent {
    /// A lineman on either side of the ball, by his label.
    #[inline]
    pub fn pos_is_line(&self) -> bool {
        matches!(self.label, "LT" | "LG" | "C" | "RG" | "RT" | "DE" | "DT")
    }

    /// What he reads the play with: his Play Recognition, and for a
    /// linebacker or safety in part his Football IQ (`scrimmage::MIND`).
    #[cfg_attr(any(test, feature = "engine-reads"), track_caller)]
    #[inline]
    pub fn eye(&self) -> f64 {
        self.a(Attr::PlayRecognition) + self.mind
    }

    /// How far bodies around him push him off his line: a player who moves
    /// well through traffic slides past them (proposed, not confirmed). What
    /// they cost him is `Sim::wade`.
    #[cfg_attr(any(test, feature = "engine-reads"), track_caller)]
    #[inline]
    pub fn traffic(&self) -> f64 {
        clamp(1.0 - 0.008 * (self.a(Attr::Traffic) - 60.0), 0.55, 1.35)
    }

    pub fn new(side: usize, p: usize, gp: &GamePlayer, label: &'static str, pos: V2, energy: f64, edge: f64) -> Agent {
        // Fatigue lowers speed, strength and sharpness (topic 2).
        let tired = 1.0 - energy;
        let mut r = [0.0; ATTRIBUTE_COUNT];
        for (i, v) in gp.attrs.values().enumerate() {
            let fat = 1.0 - FATIGUE[i] * tired;
            r[i] = clamp(v * fat + edge, 1.0, crate::attributes::RATING_BOUND);
        }
        let vmax = gp.top_speed() * (1.0 - 0.08 * tired);
        use crate::links::Link;
        // Sudden (Dynamic Links): changing direction without slowing, five
        // agility points' worth of cut (0.004 a point above 60).
        let cut = gp.cut() + 0.02 * gp.links.share(&[Link::Sudden]);
        Agent {
            push: 1.0,
            side,
            p,
            id: gp.id,
            label,
            pos,
            vel: V2::default(),
            face: v2(if side == 0 { 1.0 } else { -1.0 }, 0.0),
            vel_memo: (V2::default(), 0.0),
            vmax,
            accel: gp.accel() * (1.0 - 0.1 * tired),
            tau: gp.sprint_tau() * (1.0 + 0.1 * tired),
            cut,
            mass: gp.weight,
            job: Job::Idle,
            down_until: -1.0,
            engaged: None,
            work: 0.0,
            read_at: 0.5,
            fooled_until: 0.0,
            ball_react: f64::INFINITY,
            face_lock: 0.0,
            bust: false,
            last_try: -9.0,
            top: 0.0,
            smell: false,
            saw_throw: false,
            misjudge: V2::default(),
            in_phase: false,
            hold_until: 0.0,
            fit: 0,
            gap_y: 0.0,
            misfit: false,
            mind: 0.0,
            force: false,
            climb: None,
            r,
            tired,
            beat_by: None,
            recover_at: 0.0,
            vmax0: vmax,
            burner: BURNER * gp.links.share(&[Link::Burner]),
            bend: gp.links.share(&[Link::Bend]),
            focus20: 0.0,
            poise20: 0.0,
            heat: 0.0,
            hit: 0.0,
            power: 0.0,
            hustle: None,
            pace: 0.0,
            block_work: 0.0,
            peek_at: None,
            habits: 0.0,
            flinch: 0.0,
            rattle: 0.0,
            sour: 0.0,
            sprint: 0.0,
            plant: 0.0,
            grind: 0.0,
            grind_w: 0.0,
            weak: gp.weak,
        }
    }

    /// The day's talks on him (dialogue D4-D6, coach fire): the power and
    /// effort and the fine and thinking work fire moves go on those
    /// ratings, with a little burst; the talks' focus (with the fine work's
    /// cost on Discipline and Concentration), composure and heat, the fire
    /// habits and a flinch are read where they act.
    pub fn fire_up(&mut self, t: &super::talk::Pulse) {
        self.focus20 = t.focus20();
        self.poise20 = t.poise;
        self.heat = t.heat;
        self.power = t.power;
        self.habits = t.habits;
        self.flinch = t.flinch;
        self.rattle = t.rattle;
        self.sour = t.sour;
        let bound = crate::attributes::RATING_BOUND;
        if t.power != 0.0 {
            for a in super::talk::POWER_WORK {
                let r = &mut self.r[a.index()];
                *r = clamp(*r + t.power, 1.0, bound);
            }
            // A little burst: 0.4% of his first step a point.
            self.accel *= 1.0 + FIRE_BURST * t.power;
            self.tau *= 1.0 - FIRE_BURST * t.power;
        }
        if t.fine != 0.0 {
            for a in super::talk::FINE_WORK {
                let r = &mut self.r[a.index()];
                *r = clamp(*r + t.fine, 1.0, bound);
            }
        }
    }
    /// How hard he can stop, yards per second squared: his grip and his
    /// footwork (agility), as the shuttle measures it.
    /// A copy of him for looking ahead: everything but his job, so a
    /// route's waypoints are not copied.
    pub fn without_job(&self) -> Agent {
        Agent {
            side: self.side,
            p: self.p,
            id: self.id,
            label: self.label,
            pos: self.pos,
            vel: self.vel,
            face: self.face,
            vel_memo: self.vel_memo,
            vmax: self.vmax,
            push: self.push,
            accel: self.accel,
            tau: self.tau,
            cut: self.cut,
            mass: self.mass,
            job: Job::Idle,
            down_until: self.down_until,
            engaged: self.engaged,
            work: self.work,
            read_at: self.read_at,
            fooled_until: self.fooled_until,
            ball_react: self.ball_react,
            face_lock: self.face_lock,
            bust: self.bust,
            last_try: self.last_try,
            top: self.top,
            smell: self.smell,
            saw_throw: self.saw_throw,
            misjudge: self.misjudge,
            in_phase: self.in_phase,
            hold_until: self.hold_until,
            fit: self.fit,
            gap_y: self.gap_y,
            misfit: self.misfit,
            mind: self.mind,
            climb: self.climb,
            force: self.force,
            r: self.r,
            tired: self.tired,
            beat_by: self.beat_by,
            recover_at: self.recover_at,
            vmax0: self.vmax0,
            burner: self.burner,
            bend: self.bend,
            focus20: self.focus20,
            poise20: self.poise20,
            heat: self.heat,
            hit: self.hit,
            power: self.power,
            hustle: self.hustle,
            pace: self.pace,
            block_work: self.block_work,
            peek_at: self.peek_at,
            habits: self.habits,
            flinch: self.flinch,
            rattle: self.rattle,
            sour: self.sour,
            sprint: self.sprint,
            plant: self.plant,
            grind: self.grind,
            grind_w: self.grind_w,
            weak: self.weak,
        }
    }

    pub fn brake(&self) -> f64 {
        self.accel * (1.2 + 0.7 * self.cut)
    }

    /// `vel.len()`: from the memo while the velocity is the one it was
    /// worked out for (equal coordinates give the same squares and root; a
    /// NaN never matches).
    #[inline]
    pub fn vel_len(&self) -> f64 {
        if self.vel == self.vel_memo.0 { self.vel_memo.1 } else { self.vel.len() }
    }

    /// Speed up, slow down and cut toward the wanted velocity, within
    /// his acceleration, sprint curve and agility.
    pub fn steer(&mut self, want: V2) {
        self.steer_at(want, self.vmax);
    }

    /// `steer` for a man who builds to `top`, a speed short of his own: he
    /// pushes off for the pace he means to run at, not for a sprint he
    /// cuts short.
    pub fn steer_at(&mut self, want: V2, top: f64) {
        let a = self;
        let v = a.vel;
        let speed = a.vel_len();
        let mut want = want;
        let most = a.vmax * IN_PADS;
        // `want.len()` is the root of this sum. Well under his top speed
        // squared (vmax * vmax is rounded up half an ulp at most, and
        // 0.999_999 takes far more back off) the root is under his top speed
        // too, so the cap below can't act and the root isn't needed (world
        // speed lane).
        let wq = want.x * want.x + want.y * want.y;
        let slow = most > 1.0 && wq < most * most * 0.999_999;
        if !slow {
            let wl = wq.sqrt();
            if wl > most {
                want = want.scale(most / wl);
            }
        }
        let dv = want - v;
        let dir = if speed > 0.3 { v.scale(1.0 / speed) } else { dv.norm() };
        let par = dv.dot(dir);
        let perp = dv - dir.scale(par);
        // Speeding up: the sprint curve (fast early, easing to top speed).
        let up = ((top - speed).max(0.0) / a.tau).max(a.accel * 0.2) * DT * a.push;
        let down = a.brake() * DT;
        let par_c = par.clamp(-down, up);
        let pl = perp.len();
        // Bend (Dynamic Links): a tight turn at speed, where a cut loses
        // the most.
        let t1 = speed / a.vmax;
        let turn = 1.0 + 0.25 * (1.0 - t1);
        // Bend's part, ((0.04 * bend) * speed) / vmax, is a zero for a man
        // without the link while t1 is finite (a finite speed over a top
        // speed that is neither zero nor NaN), and a zero added to `turn`
        // (never -0) leaves it as it is: worked out only with the link
        // (world speed lane).
        let turn = if a.bend == 0.0 && t1.is_finite() { turn } else { turn + 0.04 * a.bend * speed / a.vmax };
        let side = a.accel * a.cut * DT * turn;
        let perp_c = if pl > side { perp.scale(side / pl) } else { perp };
        a.vel = v + dir.scale(par_c) + perp_c;
        let s = a.vel.len();
        if s > most {
            a.vel = a.vel.scale(most / s);
        } else {
            // His speed as worked out, for the next look at it.
            a.vel_memo = (a.vel, s);
        }
        a.work += DT * 0.35 * (0.2 + 0.8 * s / 9.0);
        if s > a.top {
            a.top = s;
        }
        // What his legs take with nobody touching him (engine gaps item 2):
        // time near his top speed (a strain), and the speed he takes off
        // braking and turns cutting, by how fast he is going, with the
        // push-off at a third (a plant, a cut, a stop).
        let from = SPRINT_FROM;
        let fast = (s / most - from) / (1.0 - from);
        if fast > 0.0 {
            a.sprint += DT * fast.min(1.0);
        }
        a.plant += ((-par_c).max(0.0) + pl.min(side)) * t1.min(1.0) + PUSH_OFF * par_c.max(0.0);
    }

    #[inline]
    #[cfg_attr(any(test, feature = "engine-reads"), track_caller)]
    pub fn a(&self, a: Attr) -> f64 {
        let v = self.r[a.index()];
        // The tape check's log of what the engine reads (`reads`).
        #[cfg(any(test, feature = "engine-reads"))]
        let v = {
            super::reads::note(self.id, a);
            v + super::reads::nudged(self.id, a)
        };
        v
    }
    /// Strength where the whole body works (physical study item 4b): the
    /// upper and lower body's mean.
    #[inline]
    #[cfg_attr(any(test, feature = "engine-reads"), track_caller)]
    pub fn whole(&self) -> f64 {
        0.5 * (self.a(Attr::Strength) + self.a(Attr::LowerBody))
    }
    #[inline]
    pub fn up(&self, t: f64) -> bool {
        t >= self.down_until && !matches!(self.job, Job::Out)
    }
}

/// A block in progress (topic 1): `w` runs from -1 (the blocker has won:
/// driven, sealed or stoned) to +1 (the defender has shed him).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Engagement {
    pub blocker: usize,
    pub defender: usize,
    pub helper: Option<usize>,
    pub w: f64,
    pub start: f64,
    /// Where the blocker was when it began, along the field (the snap's
    /// frame): a lineman may drive a man past his limit downfield only on a
    /// block begun inside it (EG5, ineligible downfield).
    #[serde(default)]
    pub at: f64,
    pub pass: bool,
    pub mv: Move,
    pub over: bool,
    /// The blocker grabbed him when beaten (a hold, called or not).
    pub held: bool,
    /// He already had his one moment to grab when first beaten.
    pub grab_checked: bool,
    pub shed_at: Option<f64>,
    /// The rusher already went to his counter move.
    pub countered: bool,
    /// Seconds a second blocker was on him in this block, a double team
    /// (the line chart's `Rep::dbl`): it only counts, and nothing in the
    /// play reads it.
    #[serde(default)]
    pub doubled: f64,
    /// The defender's edge as `update_blocks` last worked it out, with the
    /// blocker, helper, move and edge rusher's arc it was for (it reads only
    /// ratings, links and habits that hold all play). Not saved.
    #[serde(skip)]
    pub edge_memo: Option<(usize, Option<usize>, Move, bool, f64)>,
}

/// Of a beaten blocker's flagged grabs, the share that are his hands to the
/// face (engine gaps lane EG5; proposed, not confirmed).
pub const OFF_HANDS: f64 = 0.029;

/// A foul during the play.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Foul {
    pub kind: FoulKind,
    pub side: usize,
    pub player: u32,
    /// Where it happened (x), for spot fouls.
    pub at: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FoulKind {
    OffensiveHolding,
    DefensiveHolding,
    PassInterference,
    OffensivePassInterference,
    RoughingPasser,
    UnnecessaryRoughness,
    FaceMask,
    IllegalBlock,
    FalseStart,
    Offside,
    DelayOfGame,
    IllegalFormation,
    IntentionalGrounding,
    /// A lineman more than his book's limit downfield, not locked on a man
    /// he met inside it, when a pass is thrown past the line
    /// (`fouls::downfield`; EG5, minor bug 406).
    IneligibleDownfield,
    /// Taunting or an excessive celebration.
    UnsportsmanlikeConduct,
    /// A high, helmet-led hit on a defenseless man under the college and
    /// high school targeting rules (coach fire, item 4; the NFL calls it
    /// unnecessary roughness): 15 yards and an automatic first down, with
    /// an ejection where the rule has one (`rules::Targeting`).
    Targeting,
    /// Hands to an opponent's face or neck, or a blocker's hands outside
    /// the frame (engine gaps lane EG5, item 28): the offense's 10 yards;
    /// the defense's the NFL's 5 and a first down, holding's 10 elsewhere
    /// (`fouls::penalty`).
    IllegalUseOfHands,
    /// The NFL's 5-yard contact rule: a defender who impedes a receiver
    /// more than 5 yards past the line before the ball is thrown (EG5).
    IllegalContact,
    /// Twelve men on the field at the snap (EG5): 5 yards in the NFL and
    /// college, illegal participation's 15 under NFHS rules.
    TooManyMen,
    /// A defender who moves into the neutral zone and draws a lineman's
    /// flinch, or touches one before the snap (neutral zone infraction and
    /// encroachment, EG5): a dead ball.
    NeutralZone,
    /// A kickoff out of bounds (EG5): the receiving team's ball where the
    /// level's rule puts it (`fouls::kick_out_spot`).
    KickoffOutOfBounds,
    /// An NFL kickoff that lands short of the landing zone (from 2024): the
    /// ball at the receiving team's 40.
    KickoffShort,
    /// A rusher who gets to the kicker or holder as the ball goes and
    /// can't pull up, contact short of roughing (item 21, `kicking.rs`): 5
    /// yards at every level, no automatic first down.
    RunningIntoKicker,
    /// A rusher who takes out the kicker's plant leg or knocks the kicker
    /// or holder down (item 21): 15 yards and an automatic first down at
    /// every level.
    RoughingKicker,
    /// A rusher who drives into the long snapper before he can protect
    /// himself (item 21): the NFL's unnecessary roughness on a defenseless
    /// snapper on field goals and tries, college's and the NFHS's roughing
    /// the snapper in any kick formation; 15 yards and an automatic first
    /// down.
    RoughingSnapper,
    /// A low block the season's rules don't allow (option offense OP1,
    /// `option::low_block_ok`): 15 yards at every level, marked off as an
    /// illegal block.
    BelowWaist,
}

impl FoulKind {
    pub fn name(self) -> &'static str {
        match self {
            FoulKind::OffensiveHolding => "offensive holding",
            FoulKind::DefensiveHolding => "defensive holding",
            FoulKind::PassInterference => "pass interference",
            FoulKind::OffensivePassInterference => "offensive pass interference",
            FoulKind::RoughingPasser => "roughing the passer",
            FoulKind::UnnecessaryRoughness => "unnecessary roughness",
            FoulKind::FaceMask => "face mask",
            FoulKind::IllegalBlock => "illegal block in the back",
            FoulKind::FalseStart => "false start",
            FoulKind::Offside => "offside",
            FoulKind::DelayOfGame => "delay of game",
            FoulKind::IllegalFormation => "illegal formation",
            FoulKind::IntentionalGrounding => "intentional grounding",
            FoulKind::IneligibleDownfield => "ineligible man downfield",
            FoulKind::UnsportsmanlikeConduct => "unsportsmanlike conduct",
            FoulKind::Targeting => "targeting",
            FoulKind::IllegalUseOfHands => "illegal use of hands",
            FoulKind::IllegalContact => "illegal contact",
            FoulKind::TooManyMen => "too many men on the field",
            FoulKind::NeutralZone => "neutral zone infraction",
            FoulKind::KickoffOutOfBounds => "kickoff out of bounds",
            FoulKind::KickoffShort => "kickoff short of the landing zone",
            FoulKind::RunningIntoKicker => "running into the kicker",
            FoulKind::RoughingKicker => "roughing the kicker",
            FoulKind::RoughingSnapper => "roughing the snapper",
            FoulKind::BelowWaist => "illegal block below the waist",
        }
    }
    /// A personal foul: a hit the league office reviews for a fine, and
    /// the play stands when it came after a gain.
    pub fn personal(self) -> bool {
        matches!(
            self,
            FoulKind::RoughingPasser
                | FoulKind::UnnecessaryRoughness
                | FoulKind::FaceMask
                | FoulKind::Targeting
                | FoulKind::RoughingKicker
                | FoulKind::RoughingSnapper
        )
    }
}

/// A beaten blocker's chance to grab the man who beat him (topic 4): his
/// discipline read against his level (`disc`, 1-20) and how badly he is
/// beaten, technique and hands against the man's (`beat`, rating points),
/// times the situation's lean (`grab`: 1 on a scrimmage down, more for a
/// return's beaten blocker in space). A scrimmage block's, a kick
/// protector's and a jammer's on a gunner (item 21).
#[inline]
pub(crate) fn grab_chance(disc: f64, beat: f64, grab: f64) -> f64 {
    0.044 * (1.7 - disc / 14.0) * clamp(1.0 + 0.012 * beat, 0.5, 1.6) * grab
}

/// What a second in a block takes out of a man (`Agent::work`): a run block
/// from both, a pass set from the blocker and the rush from the man coming.
/// The rush was 1.0 and the set 0.5 while pass blocks went on to the
/// whistle. A rusher who runs after a thrown ball spends a quarter of what
/// one still wrestling did, so the first two edges tired less and played
/// 85% and 81% of the NFL clubs' snaps where they had played 80% and 75%.
/// Sized so the snap shares by rank and the sack leaders come out as they
/// were, at the NFL and at FBS. Proposed, not confirmed.
const RUN_BLOCK_WORK: f64 = 0.9;
const PASS_BLOCK_WORK: f64 = 0.7;
const PASS_RUSH_WORK: f64 = 1.4;

/// The crew's eye on a grab: 0.42 against match_check's old target, all
/// plays and every state together; 0.355 against real NFL offensive holding
/// and the offense's illegal use of hands on scrimmage plays (1.147 flagged
/// a team game, nflverse 2021-25, EG5; proposed, not confirmed). Times the
/// crew's own holding lean.
pub(crate) const HOLD_CALLED: f64 = 0.355;

/// The same on a pass block, where the grab is in the open in front of the
/// referee: sized on world 659's NFL clubs so a hundred dropbacks draw the
/// flags they drew before the rush ended with the throw, 1.39 (real 1.50,
/// nflverse 2023-24). It was `HOLD_CALLED` while pass blocks went on to the
/// whistle, and a third of their flags came after the ball had left.
/// Proposed, not confirmed. 0.39 since the rush's timing lane (2026-12-29):
/// blocks last longer now that the passer holds the ball.
const HOLD_CALLED_PASS: f64 = 0.39;

/// A grab the crew calls: his hands to the man's face instead of a grab
/// (illegal use of hands, EG5: real NFL 0.033 flagged a team game against
/// holding's 1.114), the more as his hand use is poor; else holding.
pub(crate) fn grab_kind(hand_use: f64, rng: &mut Rng) -> FoulKind {
    let hands = clamp(1.0 - 0.02 * (hand_use - 60.0), 0.5, 1.6);
    if rng.chance(OFF_HANDS * hands) { FoulKind::IllegalUseOfHands } else { FoulKind::OffensiveHolding }
}

/// An injury on a play (topic 6).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Injury {
    pub side: usize,
    pub p: usize,
    pub id: u32,
    pub kind: InjuryKind,
    /// Weeks he will miss.
    pub weeks: f64,
    /// He stayed in and played on hurt, never leaving the field (his
    /// toughness against how bad it is), or a concussion nobody caught.
    pub plays_on: bool,
    /// He went to the sideline, was checked and came back in (engine gaps
    /// item 3): the game's plays he was off for. None when he stayed in or
    /// was out for the rest of the game.
    #[serde(default)]
    pub back: Option<u16>,
    /// What did it (engine gaps items 1 and 2).
    #[serde(default)]
    pub cause: Cause,
    /// His staff cleared him, but the head coach held him out with the
    /// game decided and never put him back in (`sideline::hold`).
    #[serde(default)]
    pub held: bool,
    /// The same body part hurt again (re-injury, engine gaps item 17): the
    /// weeks it still had to heal when it went (0 for one he had come back
    /// from). On the game's list (`GameResult::injuries`) an injury made
    /// worse in the game is one entry, with the weeks it had before it first
    /// got worse here.
    #[serde(default)]
    pub again: Option<f64>,
    /// The snaps he played on it in this game after it happened, playing on
    /// hurt or back in from the sideline.
    #[serde(default)]
    pub played: u16,
}

impl Injury {
    /// The days he will miss as the game sees them: whole days, at least
    /// one. The world takes the same count and moves it a little by his
    /// program's medical staff (`training/seat.rs`, `game_injuries`).
    pub fn days(&self) -> i32 {
        (self.weeks * 7.0).ceil().max(1.0) as i32
    }
}

/// An injury's time out in words: days under two weeks, then whole weeks
/// ("1 day", "10 days", "3 weeks"). A short injury is days, never "0
/// weeks". Tables keep their short "5 d" and "3 wk".
pub fn out_for(days: i32) -> String {
    let days = days.max(1);
    if days >= 14 {
        format!("{} weeks", (days + 3) / 7)
    } else if days == 1 {
        "1 day".into()
    } else {
        format!("{days} days")
    }
}

/// What hurt him (engine gaps items 1 and 2): the collision, or the move
/// with nobody touching him.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Cause {
    /// The ball carrier, taken down (or an arm tackle he broke).
    #[default]
    Tackled,
    /// A man making the tackle (or the sack).
    Tackling,
    /// In a block, either man: the hit as they meet, or put on the ground.
    Block,
    /// Rolled up or fallen on where a play ends (the pile, a man going down
    /// into the back of his legs).
    Pile,
    /// The hit at the catch point, either man.
    Catch,
    /// A passer hit as he throws or sacked, or the man hitting him late.
    Passer,
    /// Nobody touched him: a strain at full speed.
    Sprint,
    /// Nobody touched him: a plant, a cut or a stop.
    Plant,
}

impl Cause {
    /// No contact with another man.
    pub fn non_contact(self) -> bool {
        matches!(self, Cause::Sprint | Cause::Plant)
    }

    /// How this kind of collision leans the hits' mix (engine gaps item 1),
    /// times on each kind's weight: a man rolled up or fallen on hurts his
    /// knee or ankle, a lineman his hands, shoulders and back, the tackler
    /// and the man hit at the catch their heads, necks and shoulders, the
    /// passer his throwing shoulder and ribs. The lean moves only which
    /// kind it is, never the chance of one. Proposed, not confirmed: real
    /// studies give the mechanisms by body part only roughly (high school:
    /// being tackled 24-35% of injuries, tackling 22%, blocking about 19%).
    pub fn lean(self, k: InjuryKind) -> f64 {
        use InjuryKind as K;
        match (self, k) {
            (Cause::Pile, K::Knee | K::Acl | K::HighAnkleSprain) => 2.5,
            (Cause::Pile, K::AnkleSprain | K::Foot | K::Fracture) => 1.8,
            (Cause::Pile, K::Concussion | K::Neck) => 0.2,
            (Cause::Pile, K::Hand | K::Shoulder | K::Ribs) => 0.4,
            (Cause::Block, K::Hand) => 2.5,
            (Cause::Block, K::Shoulder | K::Back) => 1.5,
            (Cause::Block, K::Concussion | K::Ribs) => 0.6,
            (Cause::Tackling, K::Concussion | K::Shoulder) => 1.4,
            (Cause::Tackling, K::Neck) => 2.0,
            (Cause::Tackling, K::Knee | K::Acl | K::AnkleSprain | K::HighAnkleSprain) => 0.7,
            (Cause::Catch, K::Concussion) => 2.0,
            (Cause::Catch, K::Ribs | K::Shoulder) => 1.4,
            (Cause::Catch, K::Knee | K::Acl | K::AnkleSprain | K::HighAnkleSprain) => 0.6,
            (Cause::Passer, K::Shoulder | K::Ribs | K::Hand) => 1.6,
            (Cause::Passer, K::Concussion) => 1.3,
            _ => 1.0,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Cause::Tackled => "tackled",
            Cause::Tackling => "tackling",
            Cause::Block => "block",
            Cause::Pile => "pile",
            Cause::Catch => "catch",
            Cause::Passer => "passer",
            Cause::Sprint => "sprint",
            Cause::Plant => "plant",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum InjuryKind {
    Bruise,
    AnkleSprain,
    HighAnkleSprain,
    Hamstring,
    Knee,
    Acl,
    Shoulder,
    Concussion,
    Ribs,
    Hand,
    Fracture,
    Back,
    // Minor bug 145: the body parts real injury reports list that the mix
    // had no kind for (they went to knees and ankles).
    Foot,
    Groin,
    Calf,
    Neck,
    Hip,
    Quad,
    /// A torn Achilles (engine gaps item 2): a push-off or a plant with
    /// nobody near him, out most of a year.
    Achilles,
}

/// The strength staff's guard on soft-tissue injuries (minor bug 303): 2%
/// fewer muscle strains and backs for each point his strength head stands
/// over the level's typical one, 2% more for each point under, capped at
/// 15% either way, so the level's injury totals stay where they were.
/// Strength work cuts sports injuries to about a third (Lauersen 2014) and
/// Nordic hamstring work halves strains (van Dyk 2019); every college and
/// NFL staff lifts, so the gap between staffs is a small share of that.
/// Proposed, not confirmed: the 2% and the cap.
pub fn strength_guard(head: f64, typical: f64) -> f64 {
    clamp(1.0 - 0.02 * (head - typical), 0.85, 1.15)
}

/// An injury mix with its soft-tissue kinds times `guard` (minor bug 303),
/// and the factor on the injury's chance that keeps every other kind's
/// chance where it was.
pub fn guarded_mix<const N: usize>(mix: &[(InjuryKind, f64); N], guard: f64) -> ([(InjuryKind, f64); N], f64) {
    let total: f64 = mix.iter().map(|e| e.1).sum();
    let soft: f64 = mix.iter().filter(|e| e.0.soft_tissue()).map(|e| e.1).sum();
    let out = mix.map(|(k, wgt)| (k, if k.soft_tissue() { wgt * guard } else { wgt }));
    (out, (total + (guard - 1.0) * soft) / total)
}

/// The game injury mix over every game injury, contact and not, set so the
/// injuries that cost a week or more fall by body part as real game-status
/// reports do (nflverse 2012-2025, `development_injuries.json`: knee 17.2%,
/// ankle 14.3%, hamstring 12.9%, concussion 11.1%, shoulder 5.6%, foot
/// 4.4%, groin 4.3%, calf 3.8%, back 2.6%, neck 2.3%, hip 2.0%, quad 1.9%,
/// the rest here as bruises, ribs, hands and broken bones). Knees and
/// ankles were 24.7% and 21.1% (minor bug 145); knee against ACL and ankle
/// against high ankle keep their old split. The torn Achilles (engine gaps
/// item 2) took its own 0.8 from hands and broken bones: about 11 a season
/// in NFL games, preseason to the Super Bowl (Teater et al. 2026: 77 in
/// 2018-2024), about 1.5% of the week-plus ones. The engine draws it in
/// two parts: hits from `CONTACT_INJURIES`, the rest with nobody touching
/// him from `SPRINT_INJURIES` and `PLANT_INJURIES` (`non_contact_share`).
pub const GAME_INJURIES: [(InjuryKind, f64); 19] = [
    (InjuryKind::Bruise, 23.2),
    (InjuryKind::AnkleSprain, 9.5),
    (InjuryKind::HighAnkleSprain, 3.6),
    (InjuryKind::Knee, 7.9),
    (InjuryKind::Acl, 1.7),
    (InjuryKind::Shoulder, 4.6),
    (InjuryKind::Concussion, 10.7),
    (InjuryKind::Ribs, 5.0),
    (InjuryKind::Hand, 5.7),
    (InjuryKind::Fracture, 2.7),
    (InjuryKind::Back, 2.8),
    (InjuryKind::Hamstring, 7.4),
    (InjuryKind::Foot, 3.1),
    (InjuryKind::Groin, 3.4),
    (InjuryKind::Calf, 3.0),
    (InjuryKind::Neck, 1.8),
    (InjuryKind::Hip, 1.7),
    (InjuryKind::Quad, 1.5),
    (InjuryKind::Achilles, 0.8),
];

/// Each body part's share of game injuries that come with nobody touching
/// him, and of those the share at full speed (the rest come on a plant, a
/// cut or a stop) (engine gaps item 2). Real: about 70% of in-game ACL
/// tears in the NFL (2014-19, 140 on video) came without contact to the
/// knee, offensive linemen the exception; hamstrings, groins and calves are
/// sprinting injuries; the Achilles goes on a push-off or a plant; NFL hip
/// injuries 37.5% without contact (2000-17); NFL ankle and foot injuries
/// 14% to 46% by the surface (2022-23). Proposed, not confirmed: the
/// shares that no study gives (knee sprains, high ankles, feet, backs,
/// shoulders, broken bones) and every split between a sprint and a plant.
pub const fn non_contact_share(k: InjuryKind) -> (f64, f64) {
    match k {
        InjuryKind::Hamstring => (0.95, 0.9),
        InjuryKind::Groin => (0.85, 0.4),
        InjuryKind::Calf => (0.85, 0.6),
        InjuryKind::Quad => (0.8, 0.7),
        InjuryKind::Achilles => (0.95, 0.3),
        InjuryKind::Acl => (0.7, 0.0),
        InjuryKind::Knee => (0.25, 0.0),
        InjuryKind::AnkleSprain => (0.3, 0.0),
        InjuryKind::HighAnkleSprain => (0.2, 0.0),
        InjuryKind::Foot => (0.45, 0.0),
        InjuryKind::Hip => (0.4, 0.0),
        InjuryKind::Back => (0.35, 0.0),
        InjuryKind::Shoulder | InjuryKind::Fracture => (0.05, 0.0),
        _ => (0.0, 0.0),
    }
}

/// `GAME_INJURIES`' part of a kind: 0 the hits, 1 the sprints, 2 the plants.
const fn game_part(part: u8) -> [(InjuryKind, f64); 19] {
    let mut out = GAME_INJURIES;
    let mut i = 0;
    while i < out.len() {
        let (nc, sprint) = non_contact_share(out[i].0);
        out[i].1 *= match part {
            0 => 1.0 - nc,
            1 => nc * sprint,
            _ => nc * (1.0 - sprint),
        };
        i += 1;
    }
    out
}

/// The hits' part of the game mix (engine gaps item 1), before each kind of
/// hit leans it (`Cause::lean`).
pub const CONTACT_INJURIES: [(InjuryKind, f64); 19] = game_part(0);
/// Nobody touched him, at full speed (engine gaps item 2).
pub const SPRINT_INJURIES: [(InjuryKind, f64); 19] = game_part(1);
/// Nobody touched him, on a plant, a cut or a stop (engine gaps item 2).
pub const PLANT_INJURIES: [(InjuryKind, f64); 19] = game_part(2);

/// A collision's injury chance at a force of 1,700 and a share of 1
/// (`Sim::injury_check`): the rate trial 9 finding 13 set for tackles alone.
pub const HIT_RATE: f64 = 0.022;
/// Seconds between a defender's tries at the carrier.
pub const TRY_GAP: f64 = 0.7;
/// Each collision's part in the game's injuries (engine gaps item 1), on
/// its force. Tackles alone carried every one before, so backs took 35% of
/// the injuries and offensive linemen 0.2% (real about 8% and 18%,
/// nflverse injury reports); every collision now shares the same total
/// (about 1.1 week-plus injuries a team game in the NFL) with the injuries
/// nobody touched him for (item 2). Proposed, not confirmed: every share,
/// sized so each position's share of the week-plus ones comes near real.
/// The man taken down (a man joining the tackle hits him on his own share
/// of it, `hit_effects`), and each man making the tackle or the sack.
pub const CARRIER_SHARE: f64 = 0.18;
pub const TACKLER_SHARE: f64 = 0.26;
/// Both men as a block starts (`Sim::engage`), and a man put on the ground
/// by one.
pub const BLOCK_SHARE: f64 = 0.026;
pub const PANCAKE_SHARE: f64 = 0.26;
/// Each man within `PILE_REACH` yards of a man going down at a tackle or a
/// sack, either side (`Sim::pile_checks`). 0.26 until first downs
/// (2026-12-31): a runner who stays on his feet draws more men to the pile,
/// and this keeps its injuries a team game where they were.
pub const PILE_SHARE: f64 = 0.09;
pub const PILE_REACH: f64 = 1.5;
/// The receiver hit as the ball arrives (a defenseless man) and the man
/// hitting him; the passer hit as he throws or sacked.
pub const CATCH_SHARE: f64 = 0.45;
pub const CATCH_HITTER_SHARE: f64 = 0.26;
pub const PASSER_SHARE: f64 = 0.45;
/// An arm tackle the runner breaks: its force against a full hit's.
pub const ARM_FORCE: f64 = 0.6;
/// The injuries with nobody touching him (engine gaps item 2): the chance
/// a second at full speed (from `SPRINT_FROM` of the most he runs in pads,
/// `IN_PADS`), and a
/// yard a second of speed braked or turned at full speed (`Agent::plant`;
/// a push-off counts `PUSH_OFF` of its gain), for a man of `NC_MOMENTUM`
/// at his top speed. Sized so they come to about a quarter of game
/// injuries, as the mix's non-contact shares make them
/// (`non_contact_share`): the first was 9e-4 until the rush and the line ran
/// to a thrown ball. Proposed, not confirmed.
pub const SPRINT_RATE: f64 = 8e-4;
pub const PLANT_RATE: f64 = 1.5e-5;
pub const SPRINT_FROM: f64 = 0.8;
pub const PUSH_OFF: f64 = 0.33;
/// A block for as long as it lasts (engine gaps item 1, `Sim::wear`): the
/// chance a second in it at `GRIND_WEIGHT` pounds on him (his own and the
/// men across), on that weight to the 1.6 as a hit's force is (1.9e-4 while
/// pass blocks went on after the throw). Proposed, not confirmed.
pub const GRIND_RATE: f64 = 2.2e-4;
pub const GRIND_WEIGHT: f64 = 600.0;
/// The momentum (pounds times yards a second at his top speed) at which a
/// strain or a plant has its base chance; to the 1.6 as a hit's force is,
/// so big fast men load their legs more and slower levels less.
/// Proposed, not confirmed.
pub const NC_MOMENTUM: f64 = 2000.0;
/// Each kind of collision's share of the hits' injuries in NFL games
/// before its lean, which `lean_norm` reads the leans against. Measured
/// on `match_check` (2,000 NFL games at these sizes).
pub const CAUSE_SHARES: [(Cause, f64); 6] = [
    (Cause::Tackled, 0.16),
    (Cause::Tackling, 0.21),
    (Cause::Block, 0.51),
    (Cause::Pile, 0.095),
    (Cause::Catch, 0.0005),
    (Cause::Passer, 0.025),
];

/// The average collision's lean on a kind (`Cause::lean` weighted by
/// `CAUSE_SHARES`): the leans move which collision hurts what, not the
/// game's mix.
pub fn lean_norm(k: InjuryKind) -> f64 {
    static NORM: std::sync::OnceLock<[f64; 19]> = std::sync::OnceLock::new();
    NORM.get_or_init(|| {
        let sum: f64 = CAUSE_SHARES.iter().map(|x| x.1).sum();
        let mut out = [1.0; 19];
        for &(kind, _) in &GAME_INJURIES {
            out[kind as usize] = CAUSE_SHARES.iter().map(|&(c, x)| x * c.lean(kind)).sum::<f64>() / sum;
        }
        out
    })[k as usize]
}

/// One collision's hits' mix in sums, so a check builds the mix only when
/// he is hurt: the leaned weights (`Cause::lean` over `lean_norm`) of the
/// kinds the strength staff doesn't guard and of the ones it does, the
/// concussion's, and the unleaned mix's total.
#[derive(Clone, Copy)]
struct LeanSums {
    hard: f64,
    soft: f64,
    head: f64,
    total: f64,
    /// The serious grades' leaned weights on top (`severe`), hard and soft.
    sev_hard: f64,
    sev_soft: f64,
}

fn lean_sums(cause: Cause) -> LeanSums {
    static SUMS: std::sync::OnceLock<[LeanSums; 8]> = std::sync::OnceLock::new();
    SUMS.get_or_init(|| {
        let causes = [
            Cause::Tackled,
            Cause::Tackling,
            Cause::Block,
            Cause::Pile,
            Cause::Catch,
            Cause::Passer,
            Cause::Sprint,
            Cause::Plant,
        ];
        causes.map(|c| {
            let mut s = LeanSums { hard: 0.0, soft: 0.0, head: 0.0, total: 0.0, sev_hard: 0.0, sev_soft: 0.0 };
            for &(k, w) in &CONTACT_INJURIES {
                let x = w * c.lean(k) / lean_norm(k);
                if k.soft_tissue() {
                    s.soft += x;
                    s.sev_soft += x * severe_share(k);
                } else {
                    s.hard += x;
                    s.sev_hard += x * severe_share(k);
                }
                if k == InjuryKind::Concussion {
                    s.head += x;
                }
                s.total += w;
            }
            s
        })
    })[cause as usize]
}

/// A mix's sums (`guarded_mix` in numbers): its total and soft-tissue
/// part, then its serious grades' (`severe`) total and soft-tissue part.
#[derive(Clone, Copy)]
struct MixSums {
    total: f64,
    soft: f64,
    sev_total: f64,
    sev_soft: f64,
}

impl MixSums {
    /// The guarded mix's weight over its plain total, with `sev` of the
    /// serious grades on top: 1 for an unguarded man at a level without them.
    fn factor(&self, guard: f64, sev: f64) -> f64 {
        (self.total + (guard - 1.0) * self.soft + sev * (self.sev_total + (guard - 1.0) * self.sev_soft)) / self.total
    }
}

fn mix_sums(mix: &[(InjuryKind, f64); 19]) -> MixSums {
    let sum = |soft_only: bool, sev: bool| -> f64 {
        mix.iter()
            .filter(|e| !soft_only || e.0.soft_tissue())
            .map(|e| e.1 * if sev { severe_share(e.0) } else { 1.0 })
            .sum()
    };
    MixSums { total: sum(false, false), soft: sum(true, false), sev_total: sum(false, true), sev_soft: sum(true, true) }
}

/// The sprint and plant mixes' sums, worked out once.
fn strain_sums() -> [MixSums; 2] {
    static SUMS: std::sync::OnceLock<[MixSums; 2]> = std::sync::OnceLock::new();
    *SUMS.get_or_init(|| [mix_sums(&SPRINT_INJURIES), mix_sums(&PLANT_INJURIES)])
}

/// Legs gone cold in a lightning delay strain half again as often on the
/// first snap back, fading over the next dozen (proposed, not confirmed).
const STIFF_STRAIN: f64 = 0.5;
/// Tired legs strain more than tired men get hurt in a collision (up to
/// 90% more at the 0.25 energy floor, against 60%), as strains come late
/// in halves. Proposed, not confirmed.
pub const NC_TIRED: f64 = 1.2;
/// Artificial turf (engine gaps item 2): non-contact lower-body injuries
/// 1.2 to 2.0 times as often as on grass and contact ones about even in
/// the NFL's 2012-16 games (Mack et al. 2019), so the turf's lean moved
/// from every injury (1.12) to the ones with nobody touching him, at the
/// same total. Proposed, not confirmed: 1.45.
pub const TURF_NON_CONTACT: f64 = 1.45;

impl InjuryKind {
    /// Muscle strains and backs: what the weight room and the strength
    /// staff's prevention work guard against (minor bug 303).
    pub fn soft_tissue(self) -> bool {
        matches!(
            self,
            InjuryKind::Hamstring | InjuryKind::Back | InjuryKind::Groin | InjuryKind::Calf | InjuryKind::Quad
        )
    }

    pub fn name(self) -> &'static str {
        match self {
            InjuryKind::Bruise => "bruise",
            InjuryKind::AnkleSprain => "ankle sprain",
            InjuryKind::HighAnkleSprain => "high ankle sprain",
            InjuryKind::Hamstring => "hamstring strain",
            InjuryKind::Knee => "knee sprain",
            InjuryKind::Acl => "torn ACL",
            InjuryKind::Shoulder => "shoulder injury",
            InjuryKind::Concussion => "concussion",
            InjuryKind::Ribs => "rib injury",
            InjuryKind::Hand => "hand injury",
            InjuryKind::Fracture => "broken bone",
            InjuryKind::Back => "back injury",
            InjuryKind::Foot => "foot injury",
            InjuryKind::Groin => "groin strain",
            InjuryKind::Calf => "calf strain",
            InjuryKind::Neck => "neck injury",
            InjuryKind::Hip => "hip injury",
            InjuryKind::Quad => "quad strain",
            InjuryKind::Achilles => "torn Achilles",
        }
    }
    /// The attributes it costs while he plays through it, as a share.
    pub fn hampers(self) -> &'static [(Attr, f64)] {
        match self {
            InjuryKind::AnkleSprain | InjuryKind::HighAnkleSprain => {
                &[(Attr::Speed, 0.08), (Attr::Agility, 0.12), (Attr::Acceleration, 0.08)]
            }
            InjuryKind::Hamstring => &[(Attr::Speed, 0.10), (Attr::Acceleration, 0.10)],
            InjuryKind::Knee => &[(Attr::Agility, 0.10), (Attr::Speed, 0.06)],
            InjuryKind::Shoulder => {
                &[(Attr::Tackling, 0.10), (Attr::RunBlocking, 0.08), (Attr::HandUse, 0.08), (Attr::ArmStrength, 0.10)]
            }
            InjuryKind::Ribs => &[(Attr::Strength, 0.06), (Attr::BallSecurity, 0.08)],
            InjuryKind::Hand => &[
                (Attr::Catching, 0.10),
                (Attr::BallSecurity, 0.08),
                (Attr::HandUse, 0.08),
                (Attr::ShortAccuracy, 0.08),
                (Attr::MediumAccuracy, 0.08),
                (Attr::DeepAccuracy, 0.08),
            ],
            InjuryKind::Back => &[(Attr::Strength, 0.08), (Attr::LowerBody, 0.08), (Attr::Agility, 0.06)],
            // The new kinds' costs are Claude's picks (proposed, not confirmed).
            InjuryKind::Foot => &[(Attr::Speed, 0.08), (Attr::Acceleration, 0.10), (Attr::Agility, 0.10)],
            InjuryKind::Groin => &[(Attr::Agility, 0.10), (Attr::Acceleration, 0.08), (Attr::KickPower, 0.10)],
            InjuryKind::Calf => &[(Attr::Speed, 0.08), (Attr::Acceleration, 0.10), (Attr::Jumping, 0.08)],
            InjuryKind::Neck => &[(Attr::Tackling, 0.08), (Attr::Strength, 0.06), (Attr::RunBlocking, 0.06)],
            InjuryKind::Hip => &[(Attr::Agility, 0.08), (Attr::Speed, 0.05), (Attr::Acceleration, 0.05)],
            InjuryKind::Quad => &[(Attr::Speed, 0.06), (Attr::Acceleration, 0.08), (Attr::KickPower, 0.10)],
            // Nobody plays on one (`Sim::can_play_on`); what a torn tendon
            // would cost him, for completeness.
            InjuryKind::Achilles => &[(Attr::Speed, 0.3), (Attr::Acceleration, 0.4), (Attr::Jumping, 0.4)],
            _ => &[(Attr::Speed, 0.03)],
        }
    }
}

/// A man playing hurt (update 3, F7): what his injury limits plays below
/// itself (`InjuryKind::hampers`: a hamstring costs speed and burst, a hand
/// catching and ball security), and his speed, burst and cut follow from
/// the hampered ratings. A healthy man is passed through untouched.
/// Rating points his body costs a make-a-man-miss check (update 3, A3):
/// elusiveness, agility and speed are rated for his size, so the check
/// reads his weight the way the forty does (`body::forty_weight`, 0.0124 s
/// a rating point; being lighter than 175 lb adds nothing more), against
/// the typical man for that check, so its league average stays put. A
/// 330 lb tackle rated 85 makes fewer men miss than a 200 lb back rated 85,
/// and more than a tackle rated 60.
pub(crate) fn size_cost(weight: f64, typical: f64) -> f64 {
    (crate::body::forty_weight(weight) - crate::body::forty_weight(typical)) / 0.0124
}

pub fn hampered(gp: &GamePlayer, hurt: Option<InjuryKind>) -> std::borrow::Cow<'_, GamePlayer> {
    match hurt {
        None => std::borrow::Cow::Borrowed(gp),
        Some(k) => {
            let mut h = gp.clone();
            for &(a, f) in k.hampers() {
                let v = h.attrs.get(a);
                h.attrs.set(a, v * (1.0 - f));
            }
            // And the part is at its weakest (engine gaps item 17).
            h.weak = Some(Weak::fresh(k));
            std::borrow::Cow::Owned(h)
        }
    }
}

/// What the sim records on a play, for stats, grades and the why.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Notes {
    pub pressures: Vec<(u32, f64)>,
    /// Laterals thrown on the play (engine gaps item 16).
    #[serde(default)]
    pub laterals: u8,
    /// Low blocks thrown on the play and the men they put down
    /// (`option::cut`).
    #[serde(default)]
    pub cuts: u8,
    #[serde(default)]
    pub cut_down: u8,
    /// Each pass rusher's first contact with a blocker (id, seconds after
    /// the snap): what the Data section reads as his get-off.
    #[serde(default)]
    pub contact: Vec<(u32, f64)>,
    pub hits: Vec<u32>,
    pub sackers: Vec<u32>,
    pub tacklers: Vec<u32>,
    /// The second tackler helped the first from a block the runner fell
    /// into (`Sim::pile_credit`): the scorer's "(A, B)".
    #[serde(default)]
    pub helped: bool,
    pub missed: Vec<(u32, u32)>,
    /// Where the first hit that held landed on the carrier.
    pub first_contact: Option<f64>,
    /// Where a defender first got to the carrier, a missed dive at his legs
    /// included: the charting's first contact, which the book's yards before
    /// contact read (`Sim::first_hit`).
    #[serde(default)]
    pub touched: Option<f64>,
    pub forced_fumble: Option<u32>,
    pub fumbled: Option<u32>,
    pub recovered: Option<(usize, u32)>,
    /// The play's first fumble (engine gaps items 4-7): how the ball came
    /// out, how far the man who came up with it took it, whether it went
    /// out of bounds first.
    #[serde(default)]
    pub fumble: Option<FumbleNote>,
    /// Every block (`Sim::log_block`): (blocker, defender, pass, won,
    /// seconds, gave up pressure; the last is written on the play's record,
    /// once the play says who got to the passer).
    pub blocks: Vec<super::stats::Block>,
    /// The second man of each double team, his part of the block the same
    /// way: the man in it was the first blocker's.
    #[serde(default)]
    pub help: Vec<super::stats::Block>,
    /// Rush wins inside 2.5 s, with the move.
    pub rush_wins: Vec<(u32, Move, f64)>,
    /// Every move a pass rusher tried, his counter too, on plays that keep
    /// frames only (film tapes): what the tape shows of his rush, won or
    /// not (minor bug 317).
    #[serde(skip)]
    pub rush_moves: Vec<(u32, Move)>,
    /// Every back whose eyes read a blitzer for his pickup
    /// (`scrimmage::picks_up`), on plays that keep frames only (film
    /// tapes): the tape shows his Play Recognition from it.
    #[serde(skip)]
    pub eyes_on_blitz: Vec<u32>,
    /// Every man a defender had in man coverage at the snap
    /// (`scrimmage::man_job` reads his route running against him), on plays
    /// that keep frames only (film tapes): the tape shows a blocker's route
    /// running from it.
    #[serde(skip)]
    pub manned: Vec<u32>,
    /// Every defender who went after a thrown ball on his own read of where
    /// it comes down (`scrimmage::judged`), on plays that keep frames only
    /// (film tapes): the tape shows how he tracks the ball from it.
    #[serde(skip)]
    pub tracked: Vec<u32>,
    /// Every pass blocker with each rush move his block was weighed
    /// against (`block_base`), on plays that keep frames only (film tapes):
    /// every move for the man a rusher picked his move against
    /// (`pick_move`), the move in play for a helper or a new blocker. His
    /// bend against the arc and anchor against the bull rush are read only
    /// then, so the tape shows them from it.
    #[serde(skip)]
    pub weighed: Vec<(u32, Move)>,
    /// Every man who broke down or squared up in front of the man he took
    /// for the ball carrier (`Sim::pursue_cap`), on plays that keep frames
    /// only (film tapes): the tape shows his tackling from it.
    #[serde(skip)]
    pub broke_down: Vec<u32>,
    /// The catch took him past his frame, so it cost him his feet
    /// (`scrimmage::after_reaching`): the tape shows his body control from it.
    #[serde(skip)]
    pub reached: bool,
    /// The receiver fought a defender for the ball at the catch
    /// (`scrimmage`, the catch): the tape shows his contested catch from it.
    #[serde(skip)]
    pub contested: bool,
    /// The passer felt a rusher near enough to move for
    /// (`scrimmage::pocket_move`): the tape shows his pocket presence from it.
    #[serde(skip)]
    pub felt_rush: bool,
    /// Every man whose angle to the ball carrier the chase read
    /// (`Sim::pursue_cap`: his Play Recognition and Pursuit), on plays that
    /// keep frames only (film tapes): the tape shows his pursuit from it.
    #[serde(skip)]
    pub chased: Vec<u32>,
    /// Every defender who had a second blocker on him (`update_blocks`, a
    /// block's helper), on plays that keep frames only (film tapes): his
    /// anchor holds a double team and is read only then (`anchor`).
    #[serde(skip)]
    pub doubled: Vec<u32>,
    /// Every man whose Motor the play read (`Sim::motor`): a rusher
    /// weighing his counter on a stalled rush, a run defender getting off
    /// his block with the runner past him, a chaser out of the play deciding
    /// whether to keep after him; on plays that keep frames only (film
    /// tapes): the tape shows his effort from it.
    #[serde(skip)]
    pub motor: Vec<u32>,
    /// Every defender in a tackle fight on the carrier (`fight_tick`), on
    /// plays that keep frames only (film tapes): the fight reads his
    /// Tackling and Lower Body Strength whoever finishes it.
    #[serde(skip)]
    pub fought: Vec<u32>,
    /// The blockers whose Discipline the play read as they were first beaten
    /// (`update_blocks`: he grabs, or lets the man go), on plays that keep
    /// frames only (film tapes). A block that ends while he is only losing
    /// it, and a double team's second man, are read by nobody.
    #[serde(skip)]
    pub beaten: Vec<u32>,
    /// `PlayRecord::man_routes`.
    #[serde(skip)]
    pub man_routes: Vec<super::stats::ManRoute>,
    /// `PlayRecord::pass_jobs`.
    #[serde(skip)]
    pub pass_jobs: Vec<(u32, &'static str)>,
    pub busts: Vec<u32>,
    /// Who made the defense's call (`scrimmage::makes_the_call`).
    #[serde(default)]
    pub caller: Option<u32>,
    /// Reps a flaw or tool was in play (individual practice topic 4.4):
    /// (player, craft, -1 lost the rep, 0 in play, +1 won it).
    #[serde(default)]
    pub craft: Vec<(u32, u8, i8)>,
    pub freelance: Vec<(u32, bool)>,
    pub fouls: Vec<Foul>,
    pub injuries: Vec<Injury>,
    /// Men pulled for a concussion check who turn out clear (engine gaps
    /// item 3): (side, player index, id).
    #[serde(default)]
    pub checks: Vec<(usize, usize, u32)>,
    pub top_speed: Vec<(u32, f64)>,
    pub why: Vec<String>,
    /// An RPO the quarterback pulled and threw; an option pitched.
    pub rpo_pulled: bool,
    pub pitched: bool,
    /// Who the quarterback read on an option and what he did (lane OP3).
    #[serde(default)]
    pub option: Option<Box<super::option::OptionRead>>,
    /// Run fits missed this snap (plays and tactics topic 1).
    pub misfits: Vec<u32>,
    /// A stunt the line passed off or didn't (topic 4.9).
    pub stunt: Option<bool>,
    /// What the players' tendencies did this snap.
    pub tend: TendNotes,
    /// What fire did this snap (coach fire).
    #[serde(default)]
    pub fire: FireNotes,
    /// The line chart (lane 9), on your games' snaps only: Some from the
    /// snap when the game keeps one.
    #[serde(default)]
    pub chart: Option<Box<super::chart::LineChart>>,
    /// The block that sprang the run (developer's loop DL12,
    /// `Sim::spring_watch`): the blocker's id, how far past the line of
    /// scrimmage the carrier was when he went by the man and how far from
    /// him the man was. Every designed run keeps one when a block was in
    /// the lane; the play log writes it on runs of 10 yards or more.
    #[serde(skip)]
    pub spring: Option<(u32, f64, f64)>,
    /// The carrier `spring_watch` weighs for, and the defenders he has gone
    /// by, each weighed once (agent indices).
    #[serde(skip)]
    pub spring_by: Option<usize>,
    #[serde(skip)]
    pub passed: Vec<usize>,
    /// Defenders a run block put on the ground this snap, with the blocker
    /// (agent indices): while he is down, the block still holds him.
    #[serde(skip)]
    pub floored: Vec<(usize, usize)>,
    /// Rushers who drew a double team on a dropback (DL12): two blockers on
    /// him for 0.4 s or more in one pass block, as ESPN counts one
    /// (`chart::Rep::DOUBLE_TEAM`). Ids.
    #[serde(skip)]
    pub rush_doubles: Vec<u32>,
    /// Rushers a back or tight end chipped on his way out (DL12). Ids.
    #[serde(skip)]
    pub chips: Vec<u32>,
}

/// How the ball came out on a fumble (engine gaps items 4-7, for the play
/// log and the counts read against real by kind).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FumbleHow {
    /// Knocked loose by a hit (a tackle or a man joining it).
    #[default]
    Hit,
    /// Reaching the ball out for the line.
    Reach,
    /// Stripped on a sack.
    Sack,
    /// Out of his hand as he threw: hit in his motion.
    Throw,
    /// The snap on the ground: the exchange with the center under center,
    /// a shotgun snap he couldn't handle, or a snap that never got to him
    /// (nflverse calls these aborted plays).
    Snap,
    /// A bad handoff between the quarterback and the back.
    Exchange,
    /// A pitch on the ground.
    Pitch,
    /// A punt the returner touched and never held: still a kick, so the
    /// kicking team may fall on it but never advance it, it is the
    /// receiving team's where it goes out of bounds, and over its goal line
    /// the kick put it there (a touchback, `Sim::loose_end`).
    Muff,
}

/// A fumble on a play (engine gaps items 4-7). The man who came up with it
/// is `Notes::recovered`.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FumbleNote {
    pub how: FumbleHow,
    /// Yards the man who came up with it took it, his own way (0 when he
    /// fell on it).
    #[serde(default)]
    pub ran: f32,
    /// It went out of bounds before anyone had it.
    #[serde(default)]
    pub out: bool,
}

/// How the man with the ball plays the clock (engine gaps item 18).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ClockRun {
    #[default]
    Normal,
    /// Ahead late: he keeps the clock running, cutting back inside rather
    /// than stepping out, and takes the hit in bounds.
    Stay,
    /// Ahead late, and a first down past this line lets his side kneel out
    /// the game: past it he goes down short of the goal line.
    Down(f64),
}

/// A ball on the ground (engine gaps item 4): it rolls and bounces off its
/// points until someone falls on it or picks it up, or it goes out of
/// bounds.
#[derive(Clone, Copy, Debug)]
pub struct Loose {
    /// Its speed along the ground, yards a second.
    pub vel: V2,
    /// The spot of the fumble.
    pub at: V2,
    /// The side that had it and the man who put it on the ground (agent
    /// indexes).
    pub side: usize,
    pub by: usize,
    pub how: FumbleHow,
    /// When it came out, and its next bounce.
    pub since: f64,
    pub bounce: f64,
    /// The side that touched it last (a man who couldn't hold it), for the
    /// CFL's out-of-bounds rule.
    pub touched: usize,
    /// The man who came up with it and where.
    pub rec: Option<(usize, V2)>,
    /// Where it went out of bounds, when it did.
    pub out: Option<V2>,
}

/// The fumble rules on one play (engine gaps item 4).
#[derive(Clone, Copy, Debug)]
pub struct FumbleSnap {
    /// The book's rules (`Rules::fumble_rule`).
    pub book: super::rules::FumbleRule,
    /// Only the fumbler may advance his own team's fumble on this play
    /// (fourth down, a try, after the two-minute warning, by the book).
    pub fumbler_only: bool,
    /// The play ends once the defense has the ball, on a recovery or an
    /// interception (a high school try, and a high school overtime series).
    pub defense_ends: bool,
    /// The returner signaled for a fair catch: the receiving team may fall
    /// on its muff but not advance it, as no book lets it run once the
    /// coverage has been told to hold up.
    pub signaled: bool,
}

impl FumbleSnap {
    /// The book's rules on a play with neither limit (a kick return).
    pub fn plain(rules: &super::rules::Rules) -> FumbleSnap {
        FumbleSnap { book: rules.fumble_rule(), fumbler_only: false, defense_ends: false, signaled: false }
    }
}

/// How a play with a loose ball ended, in the sim's frame (side 0's goal
/// line at 0; engine gaps item 4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LooseEnd {
    /// This side has the ball, dead at this spot.
    Ball { side: usize, x: f64 },
    /// This side scored a touchdown.
    Touchdown(usize),
    /// This side was tackled with it, or it went out, behind its own goal
    /// line: a safety against it.
    Safety(usize),
    /// A touchback: this side's ball at its own touchback spot.
    Touchback(usize),
}

/// What fire did on a play (coach fire, `docs/design/coach-fire.md`): its
/// hardest hit, whether that was a big hit, the men a fire habit carried,
/// the man who heard footsteps and who was thrown out. Empty on almost
/// every play, and then never written.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FireNotes {
    /// The play's hardest hit: (the hitter, the man hit, its force in the
    /// engine's pound-yards a second). Read when the play is resolved and
    /// by the measuring tools; never stored.
    #[serde(skip)]
    pub hardest: Option<(u32, u32, f64)>,
    /// A big hit, the level's top 3% (`BIG_HIT`): (the hitter, the man hit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub big_hit: Option<(u32, u32)>,
    /// The play sparked his team (a big hit, a forced fumble or a 4th down
    /// stop): the man who did it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spark: Option<u32>,
    /// Men a fire habit carried, past their own pitch ("he came downhill
    /// hot"): (player, the habit).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hot: Vec<(u32, Tend)>,
    /// He heard footsteps: a ball over the middle he short-armed with a
    /// big hit still on his mind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footsteps: Option<u32>,
    /// Thrown out of the game on this play (targeting, or a flagrant hit).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ejected: Vec<u32>,
    /// Flagged for a hit on a defenseless man (a receiver at the catch, a
    /// sliding quarterback): the league's dearer fine.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub defenseless: Vec<u32>,
}

impl FireNotes {
    pub fn is_empty(&self) -> bool {
        self.big_hit.is_none()
            && self.spark.is_none()
            && self.hot.is_empty()
            && self.footsteps.is_none()
            && self.ejected.is_empty()
            && self.defenseless.is_empty()
    }
}

/// What the players' tendencies did on a play (`docs/design/tendencies.md`),
/// for the stats each one is checked against.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TendNotes {
    /// The ball carrier on a designed run crossed the line this far from
    /// where the ball was snapped (yards across), this long after the snap.
    pub cross: Option<(f64, f64)>,
    /// A reach for the line to gain or the goal line: who, whether the ball
    /// got there, whether he fumbled it.
    pub reach: Option<(u32, bool, bool)>,
    /// The quarterback slid.
    pub slid: bool,
    /// The carrier stepped out of bounds with a tackler closing.
    pub stepped_out: bool,
    /// A kickoff landing in the end zone: did he bring it out?
    pub deep_kick: Option<bool>,
    /// A punt landing inside the 10: did he field it?
    pub fielded_inside_10: Option<bool>,
    /// A route jump: who, and whether he guessed right.
    pub jump: Option<(u32, bool)>,
    /// The lineman who batted the pass at the line.
    pub hands_up: Option<u32>,
    /// Where the receiving team took over after a kick (yards from its
    /// own goal line), and whether a punt was muffed.
    pub start: Option<f64>,
    pub muffed: bool,
}

/// What the game around a play does to habits (tendencies topic 3.7-3.8),
/// per side of the sim (0 the snapping or returning team).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Mood {
    /// Tendency points every gamble moves: up down two scores late, down
    /// protecting a lead.
    pub gamble: [f64; 2],
    /// How big the moment is, 0-1: a playoff game, a close game late.
    pub stakes: [f64; 2],
    /// Head coach strictness, 1-20: a strict coach's instructions are
    /// followed more often.
    pub strict: [f64; 2],
    /// How many flags each side draws against a typical coach's team
    /// (`GameStaff::flags`, the head coach's Discipline).
    #[serde(default = "even")]
    pub flags: [f64; 2],
    /// The line to gain, in the sim's frame (None on returns).
    pub line: Option<f64>,
    /// Where the ball was snapped, across the field.
    pub snap_y: f64,
}

fn even() -> [f64; 2] {
    [1.0; 2]
}

impl Default for Mood {
    fn default() -> Mood {
        Mood { gamble: [0.0; 2], stakes: [0.0; 2], strict: [10.0; 2], flags: even(), line: None, snap_y: mid() }
    }
}

impl Mood {
    /// The same game, seen from the other side.
    pub fn swap(self) -> Mood {
        Mood {
            gamble: [self.gamble[1], self.gamble[0]],
            stakes: [self.stakes[1], self.stakes[0]],
            strict: [self.strict[1], self.strict[0]],
            flags: [self.flags[1], self.flags[0]],
            line: None,
            snap_y: self.snap_y,
        }
    }
}

/// One frame of tracking for the 2D and 3D views (topic 9.3): every player
/// and the ball. The poses, the ball's height and who holds it are view
/// output only (`pose.rs`); the engine never reads them.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Frame {
    pub t: f64,
    pub ball: V2,
    pub players: Vec<(u32, f32, f32)>,
    /// Each player's facing and action, in the order of `players`.
    #[serde(default)]
    pub poses: Vec<super::pose::Pose>,
    /// The ball's height above the turf, yards.
    #[serde(default)]
    pub ball_z: f32,
    #[serde(default)]
    pub ball_mode: super::pose::BallMode,
    /// Who holds the ball (an index into `players`), or `pose::NONE`.
    #[serde(default)]
    pub holder: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Ball {
    /// Held by an agent.
    Held(usize),
    /// In the air from a throw or kick.
    Air {
        from: V2,
        to: V2,
        release: f64,
        arrive: f64,
        target: Option<usize>,
        height: f64,
    },
    Loose(V2),
    Dead(V2),
}

/// A second man on a receiver (lane D06).
#[derive(Clone, Copy, Debug)]
pub struct Double {
    /// The receiver.
    pub man: usize,
    /// The second man: over the top of him in man coverage, underneath where
    /// his route breaks in zone.
    pub help: usize,
    /// The passer saw the second man go with him.
    pub seen: bool,
    /// From where he plays now to where the coverage usually has him: a
    /// passer who missed him takes him to be there.
    pub from: V2,
}

/// A play in progress.
pub struct Sim<'a> {
    pub teams: [&'a [GamePlayer]; 2],
    /// The offense's own league's typical men this season, None for the
    /// level's (`typical_passer`).
    pub passer_league: Option<&'a super::roster_fit::LeagueMen>,
    pub agents: Vec<Agent>,
    pub eng: Vec<Engagement>,
    pub ball: Ball,
    pub t: f64,
    pub los: f64,
    pub rng: &'a mut Rng,
    pub notes: Notes,
    pub record: Option<Vec<Frame>>,
    pub cond: Conditions,
    pub crew: Crew,
    /// Direction the carrier's team is going (+1 the snapping team, -1 after a turnover).
    pub goal: f64,
    pub carrier_side: usize,
    pub dead: bool,
    pub out_of_bounds: bool,
    /// Where the quarterback last held the ball in the pocket: the spot a
    /// pass rush drives toward after the throw or a scramble.
    pub pocket: Option<V2>,
    /// Farthest forward spot of the ball carrier (forward progress).
    pub progress: f64,
    pub contact_force: f64,
    pub injury_scale: f64,
    pub down_on_fall: bool,
    /// Who tackled in the current fight.
    pub fight: Vec<usize>,
    pub fight_since: f64,
    /// The man a screen of any kind goes to, who runs behind the men who
    /// block for him (`convoy_pace`).
    pub convoy: Option<usize>,
    /// The back on a screen: linemen who leak out block for him before the catch.
    pub screen: Option<usize>,
    /// When the line lets the rush go on it, seconds after the snap.
    pub screen_from: f64,
    /// On an RPO until the ball is handed off, and after it is pulled: the
    /// spot along the field the line's run blocks stop at, inside its
    /// limit downfield (EG5, `scrimmage.rs`, `run_snap`).
    pub hold_edge: Option<f64>,
    /// On an RPO, each lineman's own stop against `hold_edge`, drawn at the
    /// snap: his feel for where the limit is while he blocks (EG5).
    pub hold_slip: [f64; MAX_AGENTS],
    /// How far a free defender in the open field can reach for the carrier.
    pub open_reach: f64,
    /// On a designed run, the pace every back takes to the line until he
    /// commits to a crease (yards per second; 0 on other plays).
    pub press: f64,
    /// A designed run whose ball is still the run's: from the call until
    /// an RPO is pulled into a throw. Only `FIRST_TACKLE_BLOCK` reads it.
    pub designed_run: bool,
    /// On a designed run, the lane the back chose when he read the hole
    /// (across the field), once he has read it.
    pub lane: Option<f64>,
    /// When the ball left the way the run's keys point: the back chose his
    /// lane, or the quarterback kept it (infinite before that).
    pub lane_at: f64,
    /// How the man with the ball plays the clock (engine gaps item 18).
    pub clock_run: ClockRun,
    /// Route jumpers who guessed wrong: who, the spot he broke for, and
    /// when.
    pub bites: Vec<(usize, V2, f64)>,
    /// Seconds sooner the defense reads each receiver's route, by agent,
    /// from the plays it was told to expect (`repeat::sooner`).
    pub sooner: [f64; MAX_AGENTS],
    /// The man who makes the defense's calls (`scrimmage::makes_the_call`),
    /// and how much better than his league's typical Mike he makes them, in
    /// tens of points (`CALL_MIND`).
    pub caller: Option<usize>,
    pub said: f64,
    /// The receiver the defense keeps a second man on (lane D06).
    pub doubled: Option<Double>,
    /// Deep men who read the passer's throwing motion (scheme-fit item 13):
    /// who, the receiver the motion was for, when, and the spot he broke for
    /// (None when it was out of his range, so he played on).
    pub triggers: Vec<(usize, usize, f64, Option<V2>)>,
    /// The defense plays a two-gap front (a 3-4): its interior linemen
    /// read the block before they pick a gap (S9).
    pub two_gap: bool,
    /// How sure the defense is of a pass from the down, distance, score and
    /// clock (lane D3, `scrimmage::passing_down`), 0-1: its rushers pin
    /// their ears back.
    pub pass_down: f64,
    /// How sure the linebackers and safeties are of one (`scrimmage::pass_sure`).
    pub pass_sure: f64,
    /// The rusher the protection slides to (A8), and a back or tight end
    /// chipping him before his route, as agent indexes.
    pub help_on: Option<usize>,
    pub chip: Option<(usize, usize)>,
    /// On a designed run: Some(true) for a gap scheme (down blocks and a
    /// puller), Some(false) for a zone scheme, None otherwise.
    pub gap_run: Option<bool>,
    /// A stunt this snap: the penetrator and the looper (topic 1).
    pub stunt: Option<(usize, usize)>,
    /// A play fake this snap (scheme-fit item 3): the back carrying out the
    /// fake, the runner for every defender still fooled by it.
    pub fake: Option<usize>,
    /// The back on a toss: he is the runner a defender who has read the run
    /// goes to from his first step, though he has no ball until he catches
    /// the pitch.
    pub toss: Option<usize>,
    /// On a zone read or a triple option (realism audit item 3, 2026-11-27):
    /// the read key, the backside man on the line the blocking leaves alone
    /// for the quarterback to read (`scrimmage::read_key`); whether his plan
    /// is to sit on the quarterback rather than crash on the back; and when
    /// the quarterback gave or kept the ball (0 before the read).
    pub read_key: Option<usize>,
    pub read_sit: bool,
    pub read_at: f64,
    /// The triple option or the midline as it runs (`option`).
    pub opt: Option<super::option::OptionPlay>,
    /// The low blocks open to this snap's offense (`option::cut`).
    pub cuts: Option<super::option::Cuts>,
    /// On an RPO: the defender in conflict the quarterback reads
    /// (`scrimmage::rpo_plan`), whom the blocking leaves to the read, and
    /// whether his plan is to fit the run rather than stay under the throw.
    pub rpo_key: Option<usize>,
    /// The receiver a bubble tagged on a run goes to.
    pub tagged: Option<usize>,
    pub rpo_fit: bool,
    /// The receivers who have seen the passer break out of the pocket and
    /// work the scramble drill (lane D2), a bit an agent.
    pub drill_seen: u32,
    /// The level being played: trait-like ratings are read against it.
    pub level: Level,
    /// What the game does to habits this snap (tendencies).
    pub mood: Mood,
    /// The level's targeting rule (coach fire, item 4).
    pub targeting: super::rules::Targeting,
    /// The level's concussion rules this season (engine gaps item 3).
    pub concussion: super::rules::Concussion,
    /// Whose foul rules the snap is played under (engine gaps lane EG5).
    pub fouls: super::fouls::Fouls,
    /// The play's loose ball (engine gaps item 4): set when the ball comes
    /// out, and kept once someone has it or it is dead, for the spot and
    /// the rules.
    pub loose: Option<Loose>,
    /// The fumble rules on this play.
    pub fumble_rule: FumbleSnap,
    /// How much more often a beaten blocker grabs on this play than on a
    /// scrimmage down (1): on a return in space (bug 403, `kicking::run_return`).
    pub grab: f64,
    /// How much more often a blocker on a return throws a block in the
    /// back than on a scrimmage down (bug 403; 1.0 on every snap).
    pub ibb: f64,
    /// The man who goes on with his play when he picks up his own fumbled
    /// snap behind the line: the quarterback, until he hands off or throws.
    pub resume: Option<usize>,
    /// When the carrier caught the ball (a catch or an interception), for
    /// the hit before he has it tucked; long ago otherwise.
    pub caught: f64,
    /// Each agent's tendencies this play (`Sim::tend`), worked out on first
    /// use: everything they read is fixed for the play. NaN until then.
    pub(crate) tend_memo: [[std::cell::Cell<f64>; crate::tendencies::TEND_COUNT]; MAX_AGENTS],
    /// Each agent's tackling reach from his arms and from Length
    /// (`Sim::reach_extra`), worked out on first use: they read only his
    /// player, the same all play. None until then.
    pub(crate) reach_memo: [std::cell::Cell<Option<(f64, f64, f64)>>; MAX_AGENTS],
    /// The way the man with the ball has been running, this tick's first
    /// (`Sim::sees_way`), and whose it is.
    pub(crate) ways: [V2; WAYS],
    pub(crate) ways_of: Option<usize>,
}

/// A new play's empty tendency memo (`Sim::tend_memo`).
pub(crate) fn tend_memo() -> [[std::cell::Cell<f64>; crate::tendencies::TEND_COUNT]; MAX_AGENTS] {
    [const { [const { std::cell::Cell::new(f64::NAN) }; crate::tendencies::TEND_COUNT] }; MAX_AGENTS]
}

/// A new play's empty reach memo (`Sim::reach_memo`).
pub(crate) fn reach_memo() -> [std::cell::Cell<Option<(f64, f64, f64)>>; MAX_AGENTS] {
    [const { std::cell::Cell::new(None) }; MAX_AGENTS]
}

/// The men a tackle is credited to at most (`Sim::tackled`).
const TACKLE_CREDIT: usize = 2;
/// How long before the runner goes down the second man has to be on him to
/// share the tackle, in seconds: more than the last tick. A tackle lasts
/// long enough now for the next man to get there (`WRAP_TIME`), and named
/// all the same he was in on 52% of the NFL's tackled runs (real 43%,
/// nflverse 2023-24); 39% with it. Proposed, not confirmed.
const JOINED: f64 = 0.1 - 1e-9;

/// How a tackle takes hold (first downs, 2026-12-31): the grip comes on over
/// `WRAP_TIME` seconds, to `WRAP_GRIP` times what it was. It was whole from
/// the first instant, so a runner was down 0.17 s after he was first hit
/// where real backs stay up 1.6 to 1.8 s, churn, and gain 2.2 yards more
/// (0.5 at the tenth percentile; ours 0.0; `run_tracking.json`). At 0.8 s
/// to 1.6 most tackles took the same time, so four runs in ten that were hit
/// at the line gained 2 yards; a grip that is on sooner and stays looser
/// spreads them as real ones spread. Proposed, not confirmed.
const WRAP_TIME: f64 = 0.3;
const WRAP_GRIP: f64 = 1.2;
/// The chance a tick that one man alone loses his grip, for two men even in
/// it (0.026 before the longer tackle, which gives it more ticks; it keeps
/// broken tackles where they were). Proposed, not confirmed.
const BREAK_GRIP: f64 = 0.0104;
/// The share of the way a tick from the runner's speed to the pile's (0.4
/// while a tackle lasted two ticks). Proposed, not confirmed.
const PILE_TAKES: f64 = 0.2;
/// A tackled runner falls this many seconds of the pile's way, and the ball
/// lands up to this many yards ahead of his hips (1.05 while he had to gain
/// most of his yards after contact in the fall; he makes them on his feet
/// now). Proposed, not confirmed.
const FALL_TIME: f64 = 0.3;
const FALL_REACH: f64 = 0.7;

/// A lineman's feet in the pass set (lineman footwork lane, 2026-12-06):
/// the share of his set against each move that is his Footwork, taken from
/// his Pass Blocking (first) and his Agility (second); against the bull
/// rush, his base under him, from his Pass Blocking. Read against the
/// typical man at his position and level, so the typical set holds as
/// before. Real line coaches teach the set from the feet up: the kick slide
/// and the mirror against speed, a square base against hands, the base that
/// lets him anchor. Proposed, not confirmed.
pub const FEET_SPEED: (f64, f64) = (0.12, 0.03);
pub const FEET_FINESSE: (f64, f64) = (0.08, 0.02);
pub const FEET_POWER: f64 = 0.05;

/// A run block's feet and leg drive (lineman footwork lane, 2026-12-06),
/// each a share taken from his Run Blocking and read against the typical
/// man: on a gap scheme or short yardage the down block and the double team
/// are driven by his legs, with his feet on the down block's angle and the
/// pull; on a zone scheme the reach and the drive step are his feet first,
/// with his legs on the combination block. Proposed, not confirmed.
pub const DRIVE_GAP_FEET: f64 = 0.03;
pub const DRIVE_GAP_LEGS: f64 = 0.12;
pub const DRIVE_ZONE_FEET: f64 = 0.1;
pub const DRIVE_ZONE_LEGS: f64 = 0.05;

/// How near a block has to be for a runner going down to fall into it, in
/// yards from him to the blocked defender at their closest over the 0.3 of
/// a second of the fall (`Sim::pile_credit`; realism audit item 3, the
/// front seven's share). It is the standing tackle's reach (`Sim::tackles`),
/// so no new size: a man who could get a hand on a runner beside him has a
/// falling one against him. On world seed 321's NFL clubs it names a
/// helper on 17% of tackled runs of 0 to 3 yards and 21% of 3 to 6, where
/// the real book writes a tackle with an assist on 16% and 15% (nflverse
/// 2023-24), and takes a team's tackles from 58.1 to 61.7 a game (real
/// 62.0); 2.0 gave 63.4 (proposed, not confirmed).
pub const HELPER_REACH: f64 = 1.6;

/// How near the carrier a blocked defender has to be as the carrier goes
/// by for his block to be one that sprang the run (developer's loop DL12,
/// `Sim::spring_watch`), in yards. A free man that near the lane closes on
/// a runner at full speed in under half a second, inside the time a
/// runner's cut takes; one farther off was out of the play whatever the
/// block did. No public charting counts the block that springs a run, so
/// nothing real sizes it (Claude's pick, proposed, not confirmed). It only
/// names the block in the play log; nothing in a play reads it.
pub const SPRING_REACH: f64 = 3.0;

/// How a block reads a rating gap (realism audit item 3, defenders' freak
/// seasons): the edge bent on a log curve, sign × `BLOCK_BEND` × ln(1 +
/// |edge| / `BLOCK_BEND`). On an even block it is the edge itself (its
/// slope is 1 at zero) and it never stops rising, so every point still
/// helps the better man, each a little less than the last: 5 points count
/// 4.5, 10 count 8.1, 20 count 13.9 and 30 count 18.3. Nothing is capped.
///
/// A block's drift was straight in the edge (`update_blocks`), which fits
/// the middle and runs away at the top. On world seed 321's FBS teams the
/// 19 edges who stand 10 to 20 points over the typical blocker won 52% to
/// 65% of their pass rushes inside 2.5 seconds, 73% to 87% of them against
/// one man, and had 11.8 to 15.4 sacks in 13 games each: the 2nd and the
/// 10th best sack seasons a year were 25.6 and 15.8 (real FBS 2024-25:
/// 15.5 and 10.8). The best real rushers win about one rush in four. Bent,
/// the same men win 38% to 48% and get 7.5 to 9.7 sacks, and the ladder
/// reads 15.5 and 11.4. The pass rush, the run block and the shed's pull
/// (`SHED_EDGE`) all read the bent edge: it is one block. Proposed, not
/// confirmed.
const BLOCK_BEND: f64 = 20.0;

/// The edge as a block reads it (`BLOCK_BEND`).
pub(crate) fn bend(edge: f64) -> f64 {
    edge.same_signum() * BLOCK_BEND * (1.0 + edge.abs() / BLOCK_BEND).same_ln()
}

/// How much a run block's outcome leans on the strength gap per point.
/// Fitted (dynasty item 1, 2026-10-15) so FBS team-season yards per carry
/// spread like real FBS (offense and defense sd about 0.64, cfbfastR
/// 2022-24); 0.05 made run defense about 10% too decisive.
const RUN_EDGE: f64 = 0.035;
/// The extra pull a run defender on a block gets when the runner comes at
/// him (fitted with `RUN_EDGE`; 1.0, then 0.5 with leverage only). Minor bug
/// 164: any block not sealed, at least a full 2 a second, so a lineman on a
/// block makes the stop as the runner goes by him (real 43% of first
/// tackles at 2.5 yards, PFF roles, nflverse 2021-24; the engine's 30% at
/// 0.8); proposed, not confirmed. Minor bug 253: 0.9, with the run block
/// starting further ahead (`RUN_BLOCK_START`), so inside runs gain more
/// (NFL test rosters inside the tackles 3.08 to 3.64 a carry, real 4.05)
/// with linemen still making 40% of first tackles (real 43%; proposed, not
/// confirmed). Realism audit item 3: back to 1.0 with the block's bend
/// (`BLOCK_BEND`), which takes sheds from the men far ahead on their
/// blocks: at 0.9 world seed 321's FBS teams gained 5.45 a carry and its
/// NFL clubs 4.57 on the bent edge (5.36 and 4.46 before it), at 1.0 5.36
/// and 4.49. Since 2026-12-25 it is the second level's; a man at the line
/// has `SHED_LINE`.
const SHED_RUNNER: f64 = 1.0;
/// The same pull on a man still at the line (1.5 yards past it or less).
/// With the runner beside him he comes off a block that isn't sealed in
/// about half a second. At `SHED_RUNNER`'s 1.0 he took a second and a half,
/// so the runner was a yard or two by him first, and it only looked right
/// because a safety who ran at the line made the stop instead
/// (`scrimmage.rs`, `FIT_BACK`). Sized with the backs' fits so runs gain
/// what they did: at 3.0 world seed 659's NFL clubs gain 4.44 a carry on
/// their backs' designed runs with linemen and edges making 36.9% of the
/// first tackles, at 4.0 4.35 and 37.5% (real 4.36 and 41.1%). 1.6 since
/// runners pick up speed as real ones do (`PUSH_CARRY`): a slower runner is
/// beside each blocked man for longer, and with the line holding even
/// (`RUN_EVEN`, first downs) twice as many of them are still at the line
/// when he comes. 1.5 with linebackers who come at him (`LB_COMES`): the
/// line had been ending their runs. Proposed, not confirmed.
const SHED_LINE: f64 = 1.5;
/// Where a run block starts, w (minor bug 253; -0.4 before): the blocker
/// further ahead, so a lineman who makes the stop does it 2.3 yards on
/// (real 2.5; 2.0 before). On the NFL test rosters with the force fit
/// (`scrimmage.rs`, `FORCE_WIDE`) 4.52 a carry (real 4.50), 18.6% of runs
/// for no gain or a loss (real 18.2%), inside the tackles 3.64 and outside
/// 5.81 (real 4.05 and 5.06; 3.08 and 6.05 before), 3.39 against eight or
/// more in the box (real 3.40; proposed, not confirmed). Past -0.75 it
/// barely moves: -0.8 gave 4.44 and -0.7 4.40 with `SHED_RUNNER` at 1.
const RUN_BLOCK_START: f64 = -0.75;
/// How many times a ball carrier's after-contact skill over his level's
/// typical man at his position counts in the tackle fight (`fight_tick`;
/// backs' yards after contact): his Lower Body Strength, Leg Drive, Balance
/// and Elusiveness counted 0.003, 0.005, 0.003 and 0.002 a point, 0.013
/// together, against a tackler's Tackling and Lower Body Strength at 0.042,
/// so who tackled him decided his yards after contact more than who he was.
/// At 3 a point of his counts about what a point of the tackler's does. On
/// world seed 321's NFL clubs (2,976 games on a round robin,
/// `AFM_RUNDIAG=1`) backs' yards after contact spread 0.258 a carry across
/// 204-carry blocks (real 0.263, PFR 2018-25; 0.162 before) and the clubs'
/// 0.204 on offense and 0.171 on defense (real 0.23 and 0.17; 0.139 and
/// 0.156 before), at the same 4.36 yards a carry. The typical man fights as
/// before. Proposed, not confirmed.
const CARRIER_FIGHT: f64 = 3.0;
/// The same pull for a second-level defender (1.5+ yards past the line, a
/// linebacker a blocker climbed to): he sees the runner coming from 3.5
/// yards and gets this much more (minor bug 164, linebackers 21% of first
/// tackles against 28% real; proposed, not confirmed).
const SHED_SECOND: f64 = 1.0;
const SHED_SECOND_RANGE: f64 = 3.5;
/// The least of the shed's pull: it reads how the block stands, 2 × (0.5 +
/// w) a second (w at -1 sealed, 1 off), but never less than 2 ×
/// `SHED_FLOOR`, so it reads the block from an even one up (realism audit
/// item 3, the second level). It was 1.0 (minor bug 164: a full 2 a second
/// on any block not sealed), so it read the block only past a half-won one,
/// and a man driven off the ball came off it for the runner as hard as one
/// halfway to shedding his man, and interior linemen made 23.2% of
/// the first tackles on world seed 321's NFL clubs' designed runs by backs
/// (real 18.5% by listed group, nflverse 2024), 39.3% of those of 1-4 yards
/// inside the tackles (real 25.6%), nearly all of them off a block or from
/// one. With the climber beaten (`LB_SLIP`):
/// at 1.0 they made 22.4% and the backs gained 4.21 a carry (real 4.50,
/// inside the tackles 3.65, real 4.26); at 0.5 20.2%, 4.51 and 3.98; at
/// 0.25 19.0%, 4.65 and 4.13. The second level's own pull already read the
/// block this way, down to 0.2. Proposed, not confirmed.
const SHED_FLOOR: f64 = 0.5;
/// How much that shed reads the block (lane SF3, scheme-fit item 7): the
/// pull (`SHED_RUNNER`, `SHED_SECOND`) is scaled by e^(edge / SHED_EDGE),
/// the edge being the defender's lead in rating points (his shed power
/// against the blocker's block power, a helper's and both men's flaws and
/// tools), so a man beating his blocker by 9 points comes off 2.7 times as
/// hard as one on an even block, and one losing by 9 at 0.37 of it. It was
/// the same pull on every block that wasn't sealed, so a man came off a
/// block he was losing as readily as one he was winning and run blocks
/// barely moved runs: on the NFL test rosters the backs' yards before
/// contact rose 0.030 a carry a point of the line's edge (its five
/// blockers' Run Blocking less the other side's four linemen's Block
/// Shedding), now 0.065 (0.058 at 12). On world seed 1's NFL clubs their
/// lasting spread from one 204-carry block to the next is 0.37 a carry
/// (0.32 before; real true spread 0.36 between backs' seasons, PFR
/// 2018-25). Proposed, not confirmed. Since realism audit item 3 the edge
/// it reads is the bent one (`BLOCK_BEND`), so the pull is (1 + |edge| /
/// 20)^(20 / 9) either way: 2.3 times at 9 points and 4.2 at 18, where
/// the straight edge gave 2.7 and 7.4.
const SHED_EDGE: f64 = 9.0;
/// A man on a block he is winning gets an arm out for the runner with
/// chance `ARM_OUT` × w a try, and one on a block he isn't winning (w at 0
/// or below) has to shed it first (lane SF3, scheme-fit item 7). It was
/// 0.25 + 0.3 × w from w -0.2 (0.55 at the shed, as now): 4.9% of the hits
/// that start the tackle on NFL designed runs came from a man on a block,
/// 0.6% from one he wasn't winning; now 2.2% and none (`match_check nfl
/// 4000`, test rosters; proposed, not confirmed).
const ARM_OUT: f64 = 0.55;
/// A run block's push along the field (first downs, 2026-12-31): the pair
/// moves at `RUN_DRIVE` yards a second for each point the block stands away
/// from `RUN_EVEN`, the point where nobody gives ground, fading to nothing
/// over `RUN_PUSH` seconds (minor bug 164: without the fade a tackle went
/// 11 yards downfield). A defender walks his blocker back at `RUN_WALK` at
/// most: no man carries 310 lb faster. The fight still slides across the
/// field toward the runner as before.
///
/// A block starts well won (`RUN_BLOCK_START`) and nobody gave ground only
/// at 0, so every blocker drove his man from the snap: two seconds in, the
/// defensive linemen stood 2.2 yards past the line (real NFL 0.2,
/// `data/real-world/run_tracking.json`), nobody was in the backfield, and a
/// run seldom lost yards but often died at the pile. Now 1.5 yards. Even
/// closer to real (-0.8) FBS teams lose yards on 14% of first-down runs
/// (real 8.4%), since too few of our backs find the way round a man in the
/// backfield. Proposed, not confirmed.
const RUN_EVEN: f64 = -0.5;
const RUN_DRIVE: f64 = 3.0;
const RUN_WALK: f64 = 1.2;
const RUN_PUSH: f64 = 2.0;
/// Within this far of the line a man barely moving is in the phone booth
/// and is always hit; past it a linebacker who waits can still slip a
/// climbing blocker (it was anywhere, so linebackers were blocked to the
/// whistle 1.5 times a run; minor bug 164; proposed, not confirmed).
const PHONE_BOOTH: f64 = 1.5;

/// How much a man keeping the clock running ahead late shies from the
/// sideline within six yards of it (engine gaps item 18; proposed, not
/// confirmed).
const STAY_IN: f64 = 2.5;

/// How far from the sideline a tackler can drive the runner out of bounds
/// rather than take him down in bounds (minor bug 141, was 6).
const PUSH_OUT: f64 = 8.0;

/// The same reach on scrimmage plays: arm's length and a lunge step. At
/// 2.5 yards, a full dive, the nearest defender tackled a receiver at the
/// catch from up to three yards away, so NFL yards after the catch ran 4.3
/// a catch against the real 5.2 (nflverse 2021-2025), short at every
/// depth, and yards a carry 3.9 against 4.5 (minor bug 162; 6,000
/// `match_check` games: 4.8 and 4.4 at 2.0). Returns read it too (engine
/// gaps item 13): they kept a 2.5-yard full dive (`OPEN_REACH`, from minor
/// bug 139), so the nearest cover man reached every returner who broke the
/// first wave and NFL kickoff returns of 40+ ran 1.6% against the real 5%
/// (proposed, not confirmed).
pub const SCRIMMAGE_REACH: f64 = 2.0;

/// A block in space holds a defensive back only while the runner comes at
/// him: once the runner is past the line and this many yards to his side,
/// the back works off the block (a receiver's stalk is a mirror, not a
/// drive) at `SPACE_BLOCK_LEAVE` a tick and pursues. Corners stayed in
/// stalk blocks for three seconds and more while inside runs broke the
/// middle, so at the 20 every defender was behind the runner: 45% of NFL
/// designed runs past 20 went past 40 against 21% real (nflverse 2022-24),
/// and 40-64% of inside runs, while tosses and jet sweeps, run at the
/// sideline, were at real (minor bug 163; proposed, not confirmed).
const SPACE_BLOCK_GAP: f64 = 3.0;

/// A squared-up tackler's shuffle in the open field (lane SF9b, scheme-fit
/// item 9): his top speed's share he can move sideways at while he stays
/// square, for a tackler with feet 60 (half Agility, 0.3 Tackling, 0.2
/// Pursuit) against a carrier with a cut of 70 (half Agility, half
/// Elusiveness); `SHUFFLE_FEET` a point of his feet more, `SHUFFLE_CUT` a
/// point of the carrier's cut less. He shuffled at his full top speed with
/// a perfect read of the carrier's line, so deep safeties' head-on tackles
/// on backs' runs missed 6.7% of the time and runs that reached 10 yards
/// went on to 20 11% of the time (real 21.8%, nflverse 2024). Alone, at 55%
/// of his top speed, yards after the catch rose half a yard (real stays):
/// sized with the deep backs' fits (`scrimmage.rs`, `deep_fit`),
/// `SQUARE_UP` and the carrier's pace so runs and the catch land together
/// (proposed, not confirmed).
const SHUFFLE: f64 = 0.65;
const SHUFFLE_FEET: f64 = 0.01;
const SHUFFLE_CUT: f64 = 0.005;

/// A tackler in front squares up only to a runner coming at him (lane
/// SF9b, scheme-fit item 9): the cosine between the runner's line and the
/// line from the runner to him, 0.7 about 45 degrees. A runner crossing his
/// face or going away from him he races on his angle at full speed, so a
/// faster runner beats it and a slower one is run down or pushed to the
/// sideline. He squared up to every runner 0.4 to 5 yards ahead of him,
/// so the meeting at the safeties' depth was decided by the runner's move,
/// never his speed: with the deep backs' fits and the shuffle in, a back's
/// Speed +15 (0.14 s in the forty) added 0.2 points of 20+ runs in power
/// gap and in wide zone (`fit_check`, NFL seed 161; real backs that much
/// faster +0.67, +0.51 with where they carry held, nflverse 2018-25), the
/// runs that reached 10 went on to 20 no more often for him (real +6.3
/// points a 0.22 s), and 35% of the runs past 20 went past 40 (real 25%).
/// Proposed, not confirmed.
const SQUARE_UP: f64 = 0.7;

/// The lanes a back can take on a designed run besides the called hole, in
/// yards from it: bent back behind it or bounced outside it (`Sim::carry`).
/// The linebackers fit the same three (`scrimmage.rs`, `key_gaps`).
pub(super) const BEND_LANE: f64 = 3.0;
pub(super) const BOUNCE_LANE: f64 = 3.5;

/// How long a defender takes to see the runner's cut and go with it, in
/// seconds (college long runs, 2026-12-24): `REACT` at a 75 in his read
/// (half Play Recognition, half Pursuit), `REACT_READ` a point under it more
/// and over it less, never under `REACT_MIN` nor over `REACT_MAX`. A
/// defender's angle, and the shuffle that keeps him in front of the man, go
/// to where the runner was heading that long ago (`Sim::sees_way`). A person
/// needs a fifth to two fifths of a second for it, and the better he reads
/// the game the less. He used to know the cut on the tick it was made,
/// whatever his read, so no defender ever took a false step or a bad angle
/// in the open field: of the college backs' runs that reached 10 yards 35%
/// went on to 15 (real 50%, cfbfastR 2024) and 2.7% of all runs went 20 or
/// more (real 3.8%), hardly more than the pros' 2.5% (real 2.3%). The
/// college starter reads about 61 and the NFL's 83, so the college man goes
/// with the cut 0.32 s after it and the pro 0.12 s. A kick's cover men are
/// left out: each has his lane, which the pursuit doesn't keep, so with it
/// one cut beat the whole unit (punt return touchdowns 2.4 times as often).
/// Sized with the alley safety's fit (`scrimmage.rs`, `FIT_ALLEY`) on the
/// FBS teams and NFL clubs of a world in October. Proposed, not confirmed.
const REACT: f64 = 0.2;
const REACT_READ: f64 = 0.01;
const REACT_MIN: f64 = 0.06;
const REACT_MAX: f64 = 0.5;
/// How many ticks of the runner's way are kept: the longest reaction, and
/// one more to read between two.
const WAYS: usize = 7;

/// The seconds after which a play that still goes on is blown dead: longer
/// than any real one, so only one that hangs meets it. It was 14 from the snap
/// and 12 from a kick's catch, sized on men at a sprint: an interception in the
/// end zone, 3.5 seconds in, was whistled down before it could go the length
/// of the field (NFL picks thrown from the 10 or closer went back for a
/// touchdown 1.3% of the time, real 9%, nflverse 2021-25).
pub(super) const LONGEST_PLAY: f64 = 20.0;

/// The most of his forty's top speed a man reaches in a game: in pads, on
/// grass, with the ball under his arm or a man to watch. Men drafted 2023 to
/// 2025 reach 0.92 of their own tracked forty's top speed on their fastest
/// play of all (backs, corners and receivers alike), and 0.88 on the middle
/// of their five fastest; the game's forty tops out 3.5% under the tracked
/// one, so 0.94 of it. Runners used to reach 0.985 and everybody else all of
/// it: NFL runs of 40 yards and more topped out at 10.3 yards a second (real
/// 9.8). `data/real-world/carry_speed.json`; the open-field speed lane,
/// 2026-12-30, with every `PUSH_*`; proposed, not confirmed.
pub(super) const IN_PADS: f64 = 0.94;

/// How hard men push off to pick up speed once a man has the ball in the
/// open field, a share of their sprint's (`Sim::open_field`). Everybody
/// picked it up as off a forty's start: in half a second a runner with
/// nobody within 8 yards gained 1.7 at 5 to 6 yards a second (real 0.4), one
/// with a man on him 0.4 (real 1.0 lost), a man chasing him 1.6 to 1.9 (real
/// none). Real runners set up blocks, cut and look, and the men after them
/// come under control. The runner's: with a defender within `PUSH_NEAR`
/// yards, and with none within `PUSH_ROOM`. With 0.65 there an NFL receiver
/// caught with 7 yards of room gained 8.0 after it (real 10.0); once screens
/// stopped giving yards away NFL teams were 1.3 points a game short for it. A
/// run of 40 yards still tops out at 9.9 yards a second (real 9.8).
const PUSH_CARRY: (f64, f64) = (0.3, 0.8);
/// The man a screen was thrown to, with nobody near him: he waits for his
/// blockers and picks his way, so he picks up speed slower than a receiver
/// caught alone, whom `PUSH_CARRY` is sized on. At 0.8 an NFL back ran 6.4
/// yards a second one second after the catch (real 4.8) and 7.1 after two
/// (4.9), a receiver 6.3 and 7.6 (4.8 and 4.3;
/// `data/real-world/screen_timing.json`), and an FBS tight end's screen off a
/// play fake went for 20 or more too often. At 0.6 one still gained 8.2 yards
/// over eight leagues, 8.0 now. Slower the speeds come nearer still, but at
/// 0.35 NFL backs gain a yard too little. 2026-12-31; proposed, not confirmed.
const PUSH_SCREEN: f64 = 0.5;
const PUSH_NEAR: f64 = 2.0;
const PUSH_ROOM: f64 = 8.0;
/// A kick returner's: the wall opens his lane, so he hits it harder.
const PUSH_RETURN: f64 = 0.8;
/// A blocker's on his way to a man.
const PUSH_BLOCK: f64 = 0.8;
/// A defender's behind the runner. The real middle man there gains nothing,
/// but he has mostly given up; the ones who still can catch him decide runs
/// of 40 yards.
const PUSH_CHASE: f64 = 0.5;
/// A defender's in front of him, at a 60 in his read (half Play Recognition,
/// half Pursuit, as `REACT` reads it), and a point of it: he goes to the ball
/// once he knows where it goes. The NFL's starter reads about 81, an FBS one
/// 60, a high schooler 36.
const PUSH_MEET: f64 = 0.45;
const PUSH_MEET_READ: f64 = 0.003;
/// How much of that push a defender in front of him keeps by how far off he
/// is: he comes under control near the runner and hard from far off. A real
/// one at 5 to 6 yards a second loses 0.6 to 0.9 in half a second 3 to 5 yards
/// off and 0.1 to 0.2 at 12 to 20. One push at every distance let every screen
/// gain half a yard more, since nobody came up on it. Between `PUSH_UNDER_AT`
/// yards; never more than a whole sprint's.
const PUSH_UNDER: (f64, f64) = (0.55, 2.0);
const PUSH_UNDER_AT: (f64, f64) = (4.0, 14.0);
/// A kick's cover men: in front of the returner, running down their lanes,
/// and behind him.
const PUSH_COVER: (f64, f64) = (0.85, 0.6);
/// The tackler's miss before anything about the two men and the angle, on
/// the logit, on a scrimmage down and on a kick. Proposed, not confirmed.
const MISS: (f64, f64) = (-3.0, -2.9);
/// Both men's momentum to the hit's force: 0.5 before runners and tacklers
/// came at real speeds, a little more now, so the typical hit weighs what
/// `hit_scale`, `FUMBLE_FORCE` and the injuries were sized on.
const HIT_FORCE: f64 = 0.53;

/// How fast a man runs at a runner who is still behind him, a share of his
/// top speed: he can be cut back on, so he comes under control. He came flat
/// out from anywhere on the field. In NFL tracking (2022, weeks 1 to 9) the
/// middle back chasing a run of 20 yards or more tops out at 7.5 yards a
/// second, the fastest tenth at 9.5; the game's ran 10.3 and 11.2. Once
/// the runner is past him it is a race and he sprints. Sized on yards after
/// the catch and a carry at all three levels (the route speed lane,
/// 2026-12-27; `data/real-world/route_speed.json`; proposed, not
/// confirmed).
const PURSUE_PACE: f64 = 0.86;
/// The chance a tick that he works off it then (proposed, not confirmed).
const SPACE_BLOCK_LEAVE: f64 = 0.6;

/// How far along the runner's path the last man in front aims, as a share
/// of the meeting point: a deeper angle keeps the runner in front of him
/// and inside, so the pursuit catches up (1.1 before; with
/// `SPACE_BLOCK_GAP`, 6,000 `match_check` games: runs of 40+ 0.9% to 0.5%
/// of designed runs, real 0.48%; return touchdowns 0.039 to 0.023 a team
/// game, real 0.024; minor bug 163, proposed, not confirmed).
const LAST_MAN_LEAD: f64 = 1.4;

/// An edge rusher's get-off: the share of it from raw Acceleration (the
/// rest of the 0.6 reads Finesse Rush and Flexibility about the typical
/// edge's, Flexibility's part `EDGE_GETOFF_BEND`), and the share of his
/// speed rush's Speed and Acceleration kept (the rest reads Finesse Rush,
/// Flexibility and Hand Use, Flexibility's part `EDGE_ARC_BEND`). Minor bug
/// 286: they were 0.6 and 1.0, then 0.15 and 0.5 (PR #249), and the 10-yard
/// split was still the edge's strongest body number (+1.68 pts of pressures
/// a defense snap a 0.1 s), where real shows none once talent is known
/// (-0.49, band -0.99 to +0.01). A slow-burst edge also rushes on the
/// typical edge's burst, a quick one on his own (`scrimmage.rs`,
/// `rush_feet`): about +0.9 (pure, 4,000 games). Reading every edge's feet
/// as the typical edge's took it to +0.3 but failed Cain's freak check
/// (light edges out of the top seasons), so his weight and turn stay his
/// own. The edge lane, 2026-11-08; proposed, not confirmed.
const EDGE_BURST: f64 = 0.0;
const EDGE_ARC_LEGS: f64 = 0.25;
/// E1 (Cain's yes 2026-11-08): bend mostly finishes the rush, so the edge's
/// get-off and arc read less Flexibility (0.5 and 0.3 of their craft
/// before) and his speed move 0.05 of it (0.15 before), the rest as
/// Finesse Rush; with the lane's other reads the 3-cone adds +0.31 pts of
/// pressures a 0.1 s (main +0.45, real band -0.06 to +0.11) and its sacks
/// come from the bend reach in `sack_check` (proposed, not confirmed).
const EDGE_GETOFF_BEND: f64 = 0.2;
const EDGE_ARC_BEND: f64 = 0.1;
const EDGE_SPEED_BEND: f64 = 0.05;
/// E1: speed-move points an inch over the typical edge's height a
/// Flexibility point over the typical edge's (real: 0.1 s of 3-cone for his
/// weight is worth +0.11 pts more pressures for each 1.4 in; proposed, not
/// confirmed).
const EDGE_TALL_BEND: f64 = 0.2;
/// E3 (Cain's yes 2026-11-08): power-move points a Strength point over the
/// typical edge's, a 10 lb over the typical edge's weight (real: 5 more
/// bench reps add +0.48 pts of pressures for heavy edges, -0.12 for light
/// ones), counted up to `EDGE_MASS_SPAN` over it, about the real heavy
/// edge's weight. Past it the term stops growing (his strength and mass
/// still count in full in the power move): taken on with weight, 295 lb
/// men at edge reached 34 sacks a season. Proposed, not confirmed.
const EDGE_STRENGTH_MASS: f64 = 0.3;
const EDGE_MASS_SPAN: f64 = 20.0;
/// Bug 328: Agility's share of an edge's finesse move (0.25 before; the
/// rest reads Finesse Rush and Hand Use about the typical edge's). With his
/// turn on the rush also read about the typical edge's the shuttle came to
/// about +0.2 pts of pressures a 0.1 s (real +0.17, band +0.02 to +0.32; it
/// was +0.52), but light, quick edges then fell out of the top seasons
/// (Cain's freak check), so his turn stays his own and the shuttle is about
/// +0.5 again (proposed, not confirmed).
const EDGE_FINESSE_AGILITY: f64 = 0.12;
/// E2 (Cain's yes 2026-11-08): run-tackle reach, yards an inch of arm over
/// the typical edge's, for a quick edge (real: +0.55 to +1.0 pts of run
/// stops a run an inch for quick edges, flat for slow ones, a loose
/// combination fit). At 0.3 every edge's arms added +0.27 pts of run
/// tackles a defense snap an inch (main +0.10, real +0.08, band -0.04 to
/// +0.21), so half of it (proposed, not confirmed).
const EDGE_CLOSE_REACH: f64 = 0.15;

/// How far round his blocker a rusher winning a speed or finesse rep works
/// (scheme-fit item 22): squared up while the blocker holds the rep, at the
/// blocker's hip two thirds of the way to the shed (w at 1 / `HIP_TURN`) and
/// past it, toward the blocker's back, when he sheds (108 degrees round from
/// square). At 1 he sheds at the hip: 39% of a tackle's finesse wins became
/// pressure (bull rush wins 47%) and Finesse Rush +15 on him still cost 1.4
/// pressures a season at the NFL; at 2 and 3, 44% of his finesse wins became
/// pressure and 43% to 47% of those were sacks (NFL test league; of the
/// whole league's pressures about 21% were sacks, real 28%). Proposed, not
/// confirmed.
const HIP_TURN: f64 = 1.5;
/// The seconds his turn round the blocker eases in over (proposed, not
/// confirmed).
const HIP_EASE: f64 = 0.25;
/// How fast an engaged pass block gives ground toward the passer whatever
/// the move, in yards a second (scheme-fit item 22): the bull rush's floor.
/// What the rusher wins on top of it, up to 0.65 yd/s at w 1, is driven at
/// 1.4 on a bull rush and 0.7 on a speed or finesse move. The whole drive
/// was scaled by the move, so a losing speed or finesse rep gave half the
/// bull rush's ground (0.18 against 0.35 yd/s at w -1): a tackle's stalled
/// bull rush became pressure 3.5 times as often as his stalled finesse move
/// (3.2% of reps against 0.9%, NFL test league; now 3.0% and 1.4%), so a
/// tackle given Finesse Rush left his bull rush for it and got fewer
/// pressures. The bull rush's drive is the same as before. Proposed, not
/// confirmed.
///
/// 0.05 and up to `POCKET_WON` since the rush's timing lane (2026-12-29;
/// 0.35 and 0.65 before): the set's own retreat is `SET_BACK` now, and what
/// is left here is what the rusher wins.
const POCKET_GIVE: f64 = 0.05;
const POCKET_WON: f64 = 0.85;
/// A pass set goes straight back (the rush's timing lane; proposed, not
/// confirmed): the blocker gives ground from 0.4 s after the snap, all of
/// this pace, yards a second, by 1.1 s, less and less until he sits down
/// at `SET_UNTIL`; on the arc `SET_ARC` of it goes into the race. Real
/// rushers are 3 yards behind the line after 2 seconds, all across the
/// front (player tracking 2022): the pairs stood a yard and a half off it and
/// slid toward the passer in the middle.
const SET_BACK: f64 = 1.5;
const SET_UNTIL: f64 = 3.5;
const SET_ARC: f64 = 0.7;

/// The race up the arc (four-man rush lane D1, audit item 11): an edge on a
/// speed or finesse rep and the man blocking him run the arc together, at
/// this share of the rusher's top speed, toward a landmark at the
/// passer's depth: behind his shoulder (`ARC_BEND`, yards deeper than him
/// and outside him) when the rusher is winning the rep, carried past him
/// (`ARC_PAST`) when the blocker has it won, and between the two by the
/// rep. Past the landmark's depth the pair goes at the passer as every pass
/// rep does (`POCKET_GIVE`). The pair used to go straight at the passer at
/// the pocket's give from where the tackle met the end, 2.1 yards behind
/// the line: at the throw at 3 s the end stood 3.2 yards behind the line
/// and 4.5 from the passer, 6.6 deep, so a late win came from too far to
/// land, and only 3.7% of the throws at 3 to 3.5 s were hit (real 10.6%,
/// nflverse 2023-25 four-man rushes from the pocket). Sizes proposed, not
/// confirmed.
const ARC_PACE: f64 = 0.12;
/// How fast an edge's won bull rush walks his blocker back toward the
/// passer at a full win, yards a second, on top of the pocket's give (the
/// pass rush weight lane, 2026-12-20): the arc race's pace for the NFL's
/// typical edge (`ARC_PACE` of his 8.7 yards a second). With it an edge
/// 42 lb heavier at the same ratings loses as many sacks as real heavier
/// edges do and the dropbacks without play action are sacked at about
/// real. Proposed, not confirmed.
const EDGE_BULL_WALK: f64 = 1.3;
const ARC_BEND: (f64, f64) = (0.5, 0.8);
const ARC_PAST: (f64, f64) = (3.0, 2.0);

/// A defensive tackle's first step on a pass rush, over the 0.64
/// Acceleration points a pound his 10-yard split shows: the heavy man plays
/// two gaps and reads the run before he rushes, so he gets off later. His
/// power rush still reads his mass like every rusher's, so he wins more bull
/// rushes but gets home less (minor bug 285: real heavier tackles pressure
/// 0.22 pts less a defense snap per 10 lb at the same draft slot, and get
/// 0.06 pts fewer sacks). Sized 2.7 when that gave -0.18 pure; the lanes
/// since (the four-man rush's late win, the pocket, the QB under pressure)
/// made the first step worth more, so 2.7 gave -0.38 and -0.16 (1.7 and 2.6
/// times real). At 2.2: the pass rush weight lane's numbers in
/// `docs/match-engine.md`. Proposed, not confirmed.
pub(super) const TWO_GAP: f64 = 2.2;

/// The chance a linebacker past the line of scrimmage slips a climbing
/// blocker, added to the whiff (bug 305: linebackers made 21% of first
/// run tackles, real 28%; with the fills below 24.5%). Realism audit item
/// 3, the second level: 0.2, since a slip now beats the climber
/// (`CLIMB_RECOVER`); at 0.4 the climber tried again 0.15 or 0.3 s later.
/// With him beaten, at 0.4 linebackers made 27.6%
/// of the first tackles on world seed 321's NFL clubs' designed runs by
/// backs (real 23.3% by listed group, nflverse 2024, the first listed
/// tackler) and the backs gained 3.83 a carry (real 4.50); at 0.2 22.8%
/// and 4.21, and 23.3% and 4.53 with the shed's floor (`SHED_FLOOR`) and
/// the committed misfit (`scrimmage.rs`, `misfit_gap`). The block in space
/// (2026-12-11): 0.25, since a climber now lands a linebacker whose path
/// comes through his reach while he slides (`lands_block`); at 0.2
/// linebackers made 26.6% of the first tackles on the NFL test league's
/// designed runs (main 28.6%, real 27.8%) and backs gained 4.69 a carry
/// (main 4.51), at 0.25 28.0% and 4.55. Proposed, not confirmed.
const LB_SLIP: f64 = 0.25;
/// The same for a linebacker who meets the convoy of a screen, wherever he
/// is: linemen on the run in the open miss him more often. Without it the
/// convoy walled every linebacker off and 6% of a back's catches went for
/// nothing or less (real 22%; `data/real-world/screens.json`). Proposed, not
/// confirmed.
const CONVOY_SLIP: f64 = 0.35;
/// Running behind the convoy of a screen (`convoy_pace`; 2026-12-31,
/// proposed, not confirmed): the yards to a free man at which he stops
/// waiting and goes; how near his man a blocker has to be to be worth
/// waiting for; how fast the runner closes a gap to the blocker, in yards a
/// second a yard past the first 1.5; and the slowest he goes.
const CONVOY_GO: f64 = 5.0;
const CONVOY_WORK: f64 = 3.0;
const CONVOY_CLOSE: f64 = 4.0;
const CONVOY_LEAST: f64 = 2.5;
/// Yards to the side of a blocked rusher that a thrown or caught ball has to
/// be for him to work off the block and go to it, as he does for one that
/// went past him (proposed, not confirmed). A screen goes past nobody, so
/// he stayed on his block to the whistle.
const BALL_BESIDE: f64 = 2.0;
/// A block in space lands by the man's path (the block in space lane,
/// 2026-12-11, `lands_block`): the yards his path passes from the blocker,
/// after the blocker's shuffle, from a set block's whiff to an open one's
/// (his reach, and a lunge past it). Proposed, not confirmed.
const SPACE_REACH: (f64, f64) = (0.5, 0.9);
/// The blocker's own speed at the man, in yards a second, from under
/// control to running at him out of control (he can't shuffle with him and
/// a dip or a side-step gets by). Proposed, not confirmed.
const SPACE_CONTROL: (f64, f64) = (2.5, 5.0);
/// How fast an under-control blocker's feet slide across to stay in front
/// of the man, in yards a second, and for at most how long (seconds).
/// Proposed, not confirmed.
const SPACE_SHUFFLE: (f64, f64) = (3.0, 0.5);
/// Leverage: from beside the man (0) to behind him (the cosine of the
/// blocker's side against the man's way to the ball at -0.5), the block is
/// the open one: the man runs away from him. Proposed, not confirmed.
const SPACE_BEHIND: f64 = 0.5;

/// From 0 at `lo` to 1 at `hi`, flat past either end.
pub(super) fn ramp(v: f64, lo: f64, hi: f64) -> f64 {
    clamp((v - lo) / (hi - lo), 0.0, 1.0)
}

/// How far the man's path passes from the blocker, in yards (`lands_block`):
/// `to` the man from the blocker and `rv` his motion against the blocker's,
/// less what the blocker's feet slide across before the man gets there
/// (`shuffle` yards a second for at most `time` seconds). A man going away
/// from him passes at the distance he is now; two men moving together
/// (under half a yard a second apart) are on each other.
fn path_miss(to: V2, rv: V2, shuffle: f64, time: f64) -> f64 {
    let (dist, rl) = (to.len(), rv.len());
    if rl < 0.5 {
        return 0.0;
    }
    let along = -to.dot(rv);
    if along <= 0.0 {
        return dist;
    }
    let off = (to.x * rv.y - to.y * rv.x).abs() / rl;
    let reach_in = along / (rl * rl);
    (off - shuffle * reach_in.min(time)).max(0.0)
}
/// How long a climber a linebacker slipped needs to get his feet back, in
/// seconds: (at a 60 in Agility and Blocking In Space, the least, the
/// most), 0.010 s less a point of Agility and 0.006 a point of Blocking In
/// Space (realism audit item 3, the second level; the times a beaten pass
/// blocker needs, `update_blocks`). Proposed, not confirmed.
const CLIMB_RECOVER: (f64, f64, f64) = (0.8, 0.35, 1.3);

/// The chance a tick a linebacker in a block works off it to a runner who
/// is past the line and going by to his side (bug 305, as `LB_SLIP`; he
/// was blocked to the whistle 1.7 times a run, now 1.0). Proposed, not
/// confirmed.
const LB_LEAVE: f64 = 0.8;

/// Tackling points a pound over the typical man at his position: real
/// heavier linebackers miss 0.53 pts fewer tackles per 10 lb and corners
/// 0.57 (engine -0.36 and -0.57); and per inch of a linebacker's arm
/// (real about -0.2 pts an inch, engine -0.12). Proposed, not confirmed.
const TACKLE_WEIGHT_LB: f64 = 0.28;
const TACKLE_ARM_LB: f64 = 1.2;
const TACKLE_WEIGHT_CB: f64 = 0.27;

/// The hitter's part in a forced fumble, a point of 0.5 Strength + 0.5
/// Tackling about his level's typical man at his position (minor bug 282:
/// at the carrier's 0.025, a safety's Hitting swung forced fumbles 1.06
/// times real regulars' spread; proposed, not confirmed).
const FUMBLE_HIT: f64 = 0.020;

/// A tackle's fumble (engine gaps item 7): the chance at the level's
/// typical hit (1,700 times `hit_scale`) on a carrier with his level's
/// typical starting back's Ball Security, × (force / that)^1.5. Every
/// carrier is read on the backs' scale, so a receiver and a back with the
/// same rating fumble alike. It was 0.018, read against the hitter's
/// ratings: NFL designed runs fumbled 1.45% of the time (real 0.75%) and
/// catches 1.29% (real 1.13%). Proposed, not confirmed.
const FUMBLE_BASE: f64 = 0.0064;
const FUMBLE_FORCE: f64 = 1700.0;
/// Each point of his Ball Security under that back's.
const FUMBLE_BS: f64 = 0.025;
/// A catch not yet tucked away: hit inside half a second of it, the ball
/// comes out 2.6 times as often. Without it catches fumbled about as often
/// as runs (0.89% and 0.83%), where real catches fumble half again as often
/// (1.13% and 0.75%). Proposed, not confirmed.
const FRESH_CATCH: f64 = 0.5;
const FRESH_CATCH_FUMBLE: f64 = 2.6;
/// Hit that soon after the catch he hasn't turned upfield or got his feet
/// under him (college long runs, 2026-12-24): his move to make a tackler
/// miss is this many points short. Proposed, not confirmed.
const FRESH_CATCH_MOVE: f64 = 20.0;
/// How far a defender reaches for a man who caught the ball less than
/// `CATCH_LOOSE` ago: (arm's length, seconds of his closing speed he covers
/// as he reaches), in yards. He was covering or playing the ball, with no
/// runner lined up to lunge or dive at, so he has to get to him: real
/// tacklers first touch a receiver at 0.85 yards, nine in ten inside 1.35
/// (NFL tracking 2022). He took him down from the runner's lunge
/// (`open_reach`, 1.6 to 2.4 yards) in the tick of the catch, and the grip
/// held 2.5 times as fast that soon (`FRESH_CATCH_DOWN`, gone): with his man
/// 1.25 to 1.75 yards away a receiver was down at once, real a second later
/// (`catch_check`; a real catch that was no screen gained 4.5 yards after
/// it, the engine's 3.7). (1.1, 0.25) before men picked up speed as real ones
/// do (`Sim::open_field`): the receiver gets away from him more slowly now,
/// so the same reach caught him too often. Proposed, not confirmed.
const CATCH_GRAB: (f64, f64) = (1.0, 0.12);
/// How long after a catch that holds, in seconds: `FRESH_CATCH` until the
/// receiver, too, took longer to be a runner at speed (an NFL catch that was
/// no screen gained 4.2 yards after it, real 4.5). Proposed, not confirmed.
const CATCH_LOOSE: f64 = 0.7;

/// Taken down in the first `UPFIELD_TIME` seconds after a catch he isn't
/// going forward yet, so he doesn't fall forward: from nothing as he catches it
/// to a runner's whole fall. A receiver hit at the catch fell on for 2 to 4
/// yards: with a man within 0.75 yards he gained 3.1 after the catch, real
/// 1.5. 0.6 while the men on him came at a sprint: with real speeds he lost
/// too much of it (4.2 yards after a catch that was no screen, real 4.5).
/// Proposed, not confirmed.
const UPFIELD_TIME: f64 = 0.2;

/// The loose ball (engine gaps item 4), fitted on the NFL's real fumbles
/// (nflverse 2021-25: the defense recovers 45%, advances 28% of its
/// recoveries and 14% 10 yards or more, scores 0.032 a team game). It pops
/// off the hit at 1 to 12 yards a second in any direction on top of the
/// pile's own way, slows by half a second (`LOOSE_DRAG`) and turns up to
/// 1.4 radians a bounce. Proposed, not confirmed.
const LOOSE_POP: (f64, f64) = (1.0, 12.0);
const LOOSE_DRAG: f64 = 0.5;
/// Who goes for it when: a man who sees it come out goes a beat later
/// (`LOOSE_REACT`, quicker for sharp eyes), at once within 1.5 yards of
/// it; a man with his back to it 0.6 s later still, even with it at his
/// feet (`Sim::loose_seen`: a blocker's eyes are on his man). The man who
/// lost it is after it 0.55 s on, the men who tackled him 0.4 s. A block
/// within 3 yards of it breaks up.
const LOOSE_REACT: f64 = 0.3;
const LOOSE_BLIND: f64 = 0.6;
const LOOSE_FEET: f64 = 1.5;
const LOOSE_FIND: f64 = 0.55;
const LOOSE_FIND_DOWN: f64 = 0.4;
const LOOSE_BLOCK: f64 = 3.0;
/// A strip sack (engine gaps item 22 of 2026-12-08): the passer lands
/// where the ball left his hands and reaches for it as he lands, his first
/// try two ticks (0.2 s) on, then stays down 0.8-1.8 s under the man who
/// sacked him (a runner hit in the open 0.4-0.9 s). Real passers come up
/// with 15.3% of their strip sacks, 38% of them where it came out, and the
/// defense 50.3% (nflverse 2021-25). The engine's got up with the rushers
/// and chased it: over seven NFL seeds its passers came up with 19.0% and
/// the defense 41.6%, now 14.5% and 55.4%. Proposed, not confirmed.
const LOOSE_FIND_SACKED: f64 = 0.15;
const SACKED_DOWN: (f64, f64) = (0.8, 1.8);
/// Getting it: in traffic a man falls on it (`LOOSE_FALL` for a dead
/// ball, less as it rolls faster and the farther he lunges); clear, he
/// picks it up (`LOOSE_SCOOP` for a typical starter's hands and feet). In
/// a pile within 1.2 yards the other side may come up with it
/// (`LOOSE_RIP`). Traffic is a man of the other side on his feet within 2
/// yards of it (`LOOSE_ROOM`) in the NFL, where a man who falls on it
/// untouched gets up and runs. Where he is down on it (college and high
/// school), falling on it ends the play, so he picks it up whenever he is
/// first to it: traffic is a man of the other side less than half a yard
/// farther from it than he is (`LOOSE_RACE`). With 2 yards there too, FBS
/// ran back 0.015 fumbles a team game for scores (real, FBS against FBS in
/// 2023, 0.044: 10% of its lost fumbles, the NFL's 7%); with half a yard
/// 0.025, its lost fumbles kept (0.43 a team game, real 0.43); with a
/// quarter 0.030 and 0.42. Proposed, not confirmed.
const LOOSE_ROOM: f64 = 2.0;
const LOOSE_RACE: f64 = 0.5;
const LOOSE_FALL: f64 = 0.6;
const LOOSE_SCOOP: f64 = 0.6;
const LOOSE_RIP: f64 = 0.15;
/// Down on it in the NFL: an opponent within 1.5 yards as he gets it, or
/// one within a yard (a touch) before he is up again (0.6 s).
const LOOSE_TOUCH: f64 = 1.5;
pub const LOOSE_GETUP: f64 = 0.6;
const LOOSE_TOUCH_DOWN: f64 = 1.0;

/// Rating points of get-off a pass rusher gains on a down the defense is
/// sure is a pass (lane D3): on first and second down he plays his gap for
/// the run until he reads pass, on third and long he pins his ears back.
/// Real four-man rushes on straight dropbacks (no play action, no screen,
/// no blitzer; nflverse 2023-25 with FTN and Next Gen Stats) are pressured
/// 25.4% of the time on third down at its throws' times against 21.2% for
/// early downs' rates at the same times. Proposed, not confirmed.
const EARS_BACK: f64 = 15.0;

/// Rating points a road line loses off the snap at full crowd noise.
/// Fitted with the other home-field causes to the real home margin
/// (`scrimmage.rs`, `NOISE_LOAD`; minor bug 143: 24 before; proposed, not
/// confirmed).
const SILENT_COUNT: f64 = 36.0;

/// Burner (Dynamic Links): a full link's top-speed gain where it applies,
/// as five speed points take about 0.047 s off a forty (1.25% of top
/// speed).
pub const BURNER: f64 = 0.0125;

/// Fire's little burst (coach fire, item 2): a point of power and effort
/// adds 0.4% to his first step (his acceleration up, his time to speed
/// down). A strong talk's 2 points take about 0.01 s off a ten-yard split.
/// Proposed, not confirmed.
const FIRE_BURST: f64 = 0.004;

/// Fire in his hit (coach fire, item 2): a point of power and effort adds
/// 1% to the force he brings. Proposed, not confirmed.
const FIRE_HIT: f64 = 0.01;

/// The share of hit fouls that are flagrant, for a typical man (coach
/// fire, item 4): thrown out at every level. Proposed, not confirmed:
/// fitted to about 6 NFL ejections for hits a season (21 ejections in all
/// in 2023, fights and contact with officials among them; Football
/// Zebras). At 0.025 the test league threw out 0.014 men a team game,
/// about 7.6 a season; at 0.02, 0.009, about 5 (`fire_check hits nfl`,
/// 400 games: small counts).
const FLAGRANT: f64 = 0.02;

/// Seconds from the tick a tackle holds the man with the ball until he is
/// down and the whistle goes. The ball is live all that time, so a play the
/// whistle stops the clock on runs until then (a turnover, a last down that
/// comes up short, a safety, a flag taken, a kick, a first down where the
/// chains stop it); after any other play the clock runs on and the time is
/// in the seconds to the next snap. The clock used to stop with the hold:
/// NFL runs short on fourth down took 2.5 s of it (real 5.3, with the
/// signal, `flow::NFL_WHISTLE`), sacks there 2.6 (5.7) and interceptions 6.4
/// (8.3; nflverse 2025-26), and FBS's 2.5, 2.4 and 6.0 (4.4, 4.3 and 7.3;
/// cfbfastR 2024-25). The one size fits both. Proposed, not confirmed.
pub const TACKLE_DOWN: f64 = 1.6;

/// The share of late and extra hits on a tackle that lead with the crown of
/// the helmet: targeting under the college and high school rules (coach
/// fire, item 4). Proposed, not confirmed: with the hits at the catch point
/// and on a slide, fitted so FBS calls about 0.04 targeting fouls a team
/// game (cfbfastR 2022-2025: 0.031 to 0.043). Refitted in engine gaps lane
/// EG5 (0.07 before): EG5 brought the late hits it rides on down to FBS's
/// real count of personal fouls, and at 0.07 targeting fell to 0.029 a team
/// game on `match_check fbs 2000 1` (0.042 at 0.10). The tackle gives nearly
/// all of it: the hits at the catch point and on a slide flag about 0.01 a
/// team game together.
pub const HIGH_ON_TACKLE: f64 = 0.09;
/// A face mask's and a late hit's chance on a tackle, before his technique
/// or temper, the crew and the league's restraint (EG5: 0.0087 and 0.023
/// before; the face mask 0.0122 until its typical man was the league's own,
/// `Crew::standard`; proposed, not confirmed).
pub const FACE_MASK: f64 = 0.0091;
pub const LATE_HIT: f64 = 0.0196;

/// Print plays as they run (debug tooling only).
pub static TRACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Debug counts of the hit that starts the tackle on a designed run (every
/// run call, tosses, sweeps, sneaks and options too, but not an RPO pulled
/// into a throw: `Sim::designed_run`), the offense carrying, by the
/// tackler's block at that moment: free, on a block he isn't winning (w at
/// 0 or below), and winning it at w up to 0.3, up to 0.6 and past it (read
/// by `match_check` with `AFM_RUNDIAG`; lane SF3). A play a flag later wipes
/// out counts too. The play log's blocks can't tell this: the man on record
/// in a block may have been put down in it before he got up for the hit.
pub static FIRST_TACKLE_BLOCK: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];

/// Turns on the tackle debug counts (`FALL_NEAR`, `FIGHT_LEN`); `match_check`
/// sets it with `AFM_DEFENDERS`. Off, nothing is counted.
pub static TACKLE_DIAG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Debug counts for who makes the tackle (realism audit item 3): on a tackle
/// by one man, the nearest other defender's closest approach to the carrier
/// over the next `FALL_LOOK` seconds on today's speeds, in the bins of
/// `FALL_BINS` (the last bin is farther or nobody), for [a designed run
/// with a free man, a designed run with a man in a block, a catch with a
/// free man, a catch with a man in a block]. Pure reads: nothing here draws
/// or moves anyone.
pub static FALL_NEAR: [[std::sync::atomic::AtomicU64; 8]; 4] =
    [const { [const { std::sync::atomic::AtomicU64::new(0) }; 8] }; 4];
/// The bins' upper edges for `FALL_NEAR`, in yards.
pub const FALL_BINS: [f64; 7] = [0.8, 1.2, 1.6, 2.0, 2.5, 3.0, 4.0];
/// The look ahead for `FALL_NEAR`, in seconds.
pub const FALL_LOOK: f64 = 0.3;
/// Debug counts of how long a tackle by one man held before the carrier went
/// down (from the first hit), on [designed runs, catches], in bins up to 0.1,
/// 0.2, 0.3, 0.5, 0.8 seconds and past it.
pub static FIGHT_LEN: [[std::sync::atomic::AtomicU64; 6]; 2] =
    [const { [const { std::sync::atomic::AtomicU64::new(0) }; 6] }; 2];
/// The rules `PILE_WHO` tries for a second man on a tackle by one man: an
/// arm the carrier ran through in the last half second, in the last second,
/// a miss in the last half second, a man in a block within 1.2 yards, within
/// 1.6, within 1.6 and winning it, and a free man who gets within 1.2 yards
/// on today's speeds in the next 0.3 seconds, in the next half second.
pub const PILE_RULES: usize = 8;
/// Debug counts for the second man on a tackle (realism audit item 3, the
/// front seven's share): on a tackle by one man, the man each rule of
/// `PILE_RULES` would name, as [a designed run, a catch][the play's bin][the
/// rule][his listed position: EDGE, DT, LB, CB, S, anyone else]. A run's
/// bin is its yards (under 0, 0-3, 3-6, 6-10, 10-20, more); a catch's, the
/// seconds since it (under 0.3, 0.7, 1.2, 2, 3.5, more). Pure reads.
pub static PILE_WHO: [[[[std::sync::atomic::AtomicU64; 6]; PILE_RULES]; 6]; 2] =
    [const { [const { [const { [const { std::sync::atomic::AtomicU64::new(0) }; 6] }; PILE_RULES] }; 6] }; 2];
/// The same tackles by which rules name a man at all (bit k for rule k).
pub static PILE_MASK: [[[std::sync::atomic::AtomicU64; 1 << PILE_RULES]; 6]; 2] =
    [const { [const { [const { std::sync::atomic::AtomicU64::new(0) }; 1 << PILE_RULES] }; 6] }; 2];
/// The tackles `PILE_WHO` saw, by [run, catch][bin][one man, two or more].
pub static PILE_N: [[[std::sync::atomic::AtomicU64; 2]; 6]; 2] =
    [const { [const { [const { std::sync::atomic::AtomicU64::new(0) }; 2] }; 6] }; 2];
/// Debug counts of where the front is at a designed run's first contact:
/// every [edge, tackle, linebacker] but the man making it, by [the
/// contact's depth past the line: under 0, 0-2, 2-4, 4-7, more][the man
/// making it: line, linebacker, back][his state: down, blocked by a
/// lineman, by a tight end, by anyone else, then free and ahead of the
/// carrier within 2, 4, 7 yards and farther, then free and level with him
/// or behind in the same bins].
pub static FRONT_AT_CONTACT: [[[[std::sync::atomic::AtomicU64; 12]; 3]; 5]; 3] =
    [const { [const { [const { [const { std::sync::atomic::AtomicU64::new(0) }; 12] }; 3] }; 5] }; 3];

/// How near the nearest free defender must be to a carrier who goes out of
/// bounds for the scorer to credit him with forcing him out, in yards
/// (realism audit item 3): sized so a tackler is credited as often as real.
/// On world seed 321's NFL clubs 90.3% of the runs and catches that end out
/// of bounds credited a tackler at 6 yards and 87.7% at 5 when it was sized,
/// and 90.0% do with the rest of the lane built (real NFL 2023-24: 89.9%;
/// 56.4% before the credit). Proposed, not confirmed.
pub const OOB_CREDIT_REACH: f64 = 6.0;

/// Normal draw.
#[inline]
pub fn gauss(rng: &mut Rng) -> f64 {
    rng.normal(0.0, 1.0)
}

/// The separation scan's one-yard bands (`Sim::advance`), along the field
/// and across it, from `BAND_OFF` yards behind the zero line, with a spare
/// band at each end.
const BANDS_X: usize = 176;
const BANDS_Y: usize = 96;
const BAND_OFF: f64 = 24.0;

/// A coordinate's band: shifted by `BAND_OFF`, truncated and held to
/// 1..=n-2 (a NaN goes to band 1, and a NaN spot never pushes anyone). It
/// never falls as the coordinate grows, so spots two or more bands apart
/// are more than a yard apart (less rounding of about 1e-13), where the
/// scan's `d.dot(d) > 0.65` always skips them (world speed lane).
#[inline]
fn band(v: f64, n: usize) -> usize {
    ((v + BAND_OFF) as i64).clamp(1, n as i64 - 2) as usize
}

/// One tick of a player's own movement (`Sim::advance`): it reads and
/// changes only him.
#[inline]
fn step(a: &mut Agent, t: f64) {
    if t < a.down_until {
        a.vel = a.vel.scale(0.5);
    }
    a.pos = a.pos + a.vel.scale(DT);
    // His speed: from the memo when steer left it, and kept for the next
    // steer (the same number as vel.len(); world speed lane).
    let l = if a.vel == a.vel_memo.0 {
        a.vel_memo.1
    } else {
        let l = a.vel.len();
        a.vel_memo = (a.vel, l);
        l
    };
    if l > 1.0 && t >= a.face_lock {
        // vel.norm() with a length over 1: the same two divisions.
        a.face = v2(a.vel.x / l, a.vel.y / l);
    }
}

/// Traffic, a body in the way (the Mike's skills, 2026-12-26): the share of
/// his speed a defender keeps or loses each tick, a 10 points of Traffic over
/// or under the typical man at his job in his league, for one body square in
/// front of him (`crowd_ahead`). The typical man's cost was right already: a
/// body between a linebacker and the end of the run costs him 0.19 yards of
/// ground in 0.8 seconds here and in real tracking. But every man paid the
/// same. The push off a body (`Agent::traffic`) moves a man off his spot and
/// gives the ground back once he is past it, so it changed half of a
/// linebacker's snaps and no result. Real linebackers' closing through bodies
/// spreads 0.04 yards in those 0.8 seconds (0 to 0.07). Proposed, not
/// confirmed.
const WADE: f64 = 0.03;
/// Yards ahead of him, and to the side of his way, that a body is in it.
const WADE_AHEAD: f64 = 2.0;
const WADE_WIDE: f64 = 0.9;
/// Bodies in his way that still add up.
const WADE_MOST: f64 = 1.5;
/// Traffic, a blocker coming for him: how much more often a linebacker past
/// the line, or a safety, slips the block before it lands, a 10 points of
/// Traffic over the typical man at his job. Proposed, not confirmed.
const SIFT: f64 = 0.025;

/// How crowded the way ahead of a man at `me` going `dir` is: 1 for a body
/// square in front of him, less for one farther off or to the side.
pub(crate) fn crowd_ahead(me: V2, dir: V2, bodies: impl Iterator<Item = V2>) -> f64 {
    let mut crowd = 0.0;
    for b in bodies {
        let r = b - me;
        let along = r.dot(dir);
        if along <= 0.0 || along >= WADE_AHEAD {
            continue;
        }
        let off = (r.x * dir.y - r.y * dir.x).abs();
        if off < WADE_WIDE {
            crowd += (1.0 - off / WADE_WIDE) * (1.0 - 0.5 * along / WADE_AHEAD);
        }
    }
    crowd.min(WADE_MOST)
}

/// The share of his speed a man `over` tens of points of Traffic better than
/// the typical one has after a tick through `crowd`.
pub(crate) fn waded(over: f64, crowd: f64) -> f64 {
    clamp(1.0 + WADE * over * crowd, 0.5, 1.5)
}

impl<'a> Sim<'a> {
    pub fn player(&self, i: usize) -> &GamePlayer {
        let a = &self.agents[i];
        &self.teams[a.side][a.p]
    }

    /// Agent `i`'s Dynamic Links edge in a situation the given links act
    /// in, in rating points (a full link is five; stacked by `Links::edge`).
    #[inline]
    pub fn link(&self, i: usize, links: &[crate::links::Link]) -> f64 {
        self.player(i).links.edge(links)
    }

    /// A flaw's or tool's rating points for agent `i` in its situation
    /// (`craft.rs`): a flaw's are negative. Under stress (a big game, tired,
    /// low composure) a fixed flaw comes back up to a third of the way, as
    /// coached-down habits do (individual practice topic 6.3). 0 when he
    /// doesn't carry it.
    #[inline]
    pub fn craft(&self, i: usize, c: crate::craft::Craft) -> f64 {
        let gp = self.player(i);
        self.craft_raw(i, c) - super::synthetic::typical_craft(self.level, gp.position, c)
    }

    /// His own rating points in it, not read against the level's typical
    /// starter: 0 when he doesn't carry it.
    #[inline]
    pub fn craft_raw(&self, i: usize, c: crate::craft::Craft) -> f64 {
        let a = &self.agents[i];
        let gp = &self.teams[a.side][a.p];
        if !gp.craft.any() {
            return 0.0;
        }
        let v = gp.craft.pts(c, 0.0);
        if v == 0.0 {
            return 0.0;
        }
        let poise = (gp.trait20(Attr::Composure, self.level) + a.poise20).clamp(1.0, 20.0);
        let stress = clamp(self.mood.stakes[a.side] + 0.8 * a.tired + 0.05 * (10.0 - poise), 0.0, 1.0);
        gp.craft.pts(c, stress)
    }

    /// `craft`, noting it for the tape as in play when he carries it (the
    /// hooks outside the blocks: the tape tag's outcome comes from the
    /// play's, see `flow.rs`).
    #[inline]
    pub fn craft_at(&mut self, i: usize, c: crate::craft::Craft) -> f64 {
        if self.craft_raw(i, c) != 0.0 {
            self.tag(i, c, None);
        }
        self.craft(i, c)
    }

    /// `craft` as a share of a full one (for situations not on the rating
    /// scale): -1 a full flaw, +1 a full tool.
    #[inline]
    pub fn craft_share(&self, i: usize, c: crate::craft::Craft) -> f64 {
        self.craft(i, c) / crate::craft::FULL
    }

    /// Notes a rep where a flaw or tool was in play for the tape (topic
    /// 4.4): `won` Some(false) when he lost the rep, Some(true) when he won
    /// it, None when it was only in play. One tag per man and craft a snap;
    /// a decided rep replaces an undecided one.
    pub fn tag(&mut self, i: usize, c: crate::craft::Craft, won: Option<bool>) {
        let id = self.agents[i].id;
        let code = c as u8;
        let v: i8 = match won {
            Some(true) => 1,
            Some(false) => -1,
            None => 0,
        };
        if let Some(t) = self.notes.craft.iter_mut().find(|t| t.0 == id && t.1 == code) {
            if v != 0 {
                t.2 = v;
            }
        } else {
            self.notes.craft.push((id, code, v));
        }
    }

    /// Agent `i`'s tendency this snap (tendencies topics 3.7, 3.8, 4.3): an
    /// instruction he follows sets it; otherwise his own number, slipping
    /// up to a third back toward a coached-down habit under stress (a big
    /// game, tired, low composure), plus the game situation on gambles.
    #[inline]
    pub fn tend(&self, i: usize, t: Tend) -> f64 {
        // Everything it reads (his instructions and whether he obeys them,
        // his numbers, composure and tiredness, the snap's stakes, gamble and
        // spot) is fixed for the play: worked out once and kept (NaN: not
        // yet), the same number every time (world speed lane).
        let Some(memo) = self.tend_memo.get(i) else { return self.tend_fresh(i, t) };
        let cell = &memo[t.index()];
        let v = cell.get();
        if !v.is_nan() {
            return v;
        }
        let v = self.tend_fresh(i, t);
        cell.set(v);
        v
    }

    /// `tend`, worked out.
    fn tend_fresh(&self, i: usize, t: Tend) -> f64 {
        let a = &self.agents[i];
        let gp = &self.teams[a.side][a.p];
        // A passer who was just hit gets rid of it sooner, told to hold it
        // or not (a battered passer, Gen 2 D07).
        let hurried = if t == Tend::Hold { a.rattle } else { 0.0 };
        if let Some(v) = gp.orders.sets(t)
            && self.obeys(i)
        {
            return if hurried != 0.0 { clamp(v - hurried, 1.0, 20.0) } else { v };
        }
        let base = gp.tend.get(t);
        let was = gp.tend.was[t.index()] as f64;
        let poise = (gp.trait20(Attr::Composure, self.level) + a.poise20).clamp(1.0, 20.0);
        let stress = clamp(self.mood.stakes[a.side] + 0.8 * a.tired + 0.05 * (10.0 - poise), 0.0, 1.0);
        let gamble = if t.gamble() { self.mood.gamble[a.side] } else { 0.0 };
        // Fire (coach fire, item 3): past his own pitch he goes for these
        // more, cooled down less; a big hit he took makes him shy of
        // contact for a stretch.
        let fire = if t.fiery() { a.habits } else { 0.0 } - if t == Tend::Contact { a.flinch } else { 0.0 };
        clamp(base + stress * (was - base) / 3.0 + gamble + fire - hurried, 1.0, 20.0)
    }

    /// His tendency as a lean, -1 at 1 to +1 at 20.
    #[inline]
    pub fn lean(&self, i: usize, t: Tend) -> f64 {
        (self.tend(i, t) - crate::tendencies::MID) / 9.5
    }

    /// Does he follow his instructions this snap? Decided once a play, from
    /// a key rather than a draw, so asking changes nothing else.
    pub fn obeys(&self, i: usize) -> bool {
        let a = &self.agents[i];
        let gp = &self.teams[a.side][a.p];
        let p = crate::tendencies::obey_chance(
            gp.trait20(Attr::Discipline, self.level),
            gp.personality.coachability,
            gp.obey_trust(),
            self.mood.strict[a.side],
        );
        let mut x = (a.id as u64) << 20 ^ ((self.los * 16.0) as i64 as u64) ^ 0x0BE1_D0E5;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        ((x >> 11) as f64 / (1u64 << 53) as f64) < p
    }

    /// A trait-like rating of agent `i` on the 1-20 scale, against the level
    /// (see `GamePlayer::trait20`).
    #[inline]
    pub fn trait20(&self, i: usize, a: Attr) -> f64 {
        let base = match a {
            Attr::Discipline => self.crew.discipline(self.player(i), self.level),
            _ => self.player(i).trait20(a, self.level),
        };
        // The day's talks (dialogue D4-D6): focus on discipline and
        // concentration, poise on composure.
        let ag = &self.agents[i];
        match a {
            Attr::Discipline | Attr::Concentration if ag.focus20 != 0.0 => (base + ag.focus20).clamp(1.0, 20.0),
            Attr::Composure if ag.poise20 != 0.0 => (base + ag.poise20).clamp(1.0, 20.0),
            // Effort when chasing (coach fire): fire's power and effort,
            // read on the 1-20 scale.
            Attr::Motor if ag.power != 0.0 => (base + ag.power / super::rules::TRAIT_STEP).clamp(1.0, 20.0),
            _ => base,
        }
    }

    /// His Motor (`trait20`), the effort read wherever the play reads it,
    /// noted for the tape on plays that keep frames (`Notes::motor`).
    fn motor(&mut self, i: usize) -> f64 {
        let id = self.agents[i].id;
        if self.record.is_some() && !self.notes.motor.contains(&id) {
            self.notes.motor.push(id);
        }
        self.trait20(i, Attr::Motor)
    }

    /// How hard a receiver, a tight end or a back works when the ball isn't
    /// his: his Motor in spreads (`EFFORT_SPREAD`) about the usual man at
    /// his job in his own league (`roster_fit::typical_worker`), flattening
    /// out toward the ends (`EFFORT_END`). 0 for the usual man and for
    /// everybody else.
    pub fn effort(&mut self, i: usize) -> f64 {
        if let Some(h) = self.agents[i].hustle {
            return h;
        }
        let label: &str = self.agents[i].label;
        if !matches!(label, "WR" | "TE" | "RB" | "FB") {
            return 0.0;
        }
        let typ = super::roster_fit::typical_worker(self.level, self.passer_league, label, Attr::Motor);
        self.motor(i);
        // Fire's effort counts here too (coach fire), and a man who needs the
        // ball coasts when he has waited too long for one (`wants_ball`).
        let sour = super::wants_ball::COAST * EFFORT_SPREAD * self.agents[i].sour;
        let h = effort_of(self.player(i).a(Attr::Motor) + self.agents[i].power - sour, typ);
        self.agents[i].hustle = Some(h);
        h
    }

    /// What his effort is worth on the run block he starts now: all of it on
    /// a man out in space, where the block lasts as long as he wants it to,
    /// a small share in the line, where technique and legs settle it.
    fn work_block(&mut self, b: usize) {
        let h = self.effort(b);
        if h == 0.0 {
            return;
        }
        let at = self.agents[b].pos;
        let mid = self.agents.iter().find(|a| a.label == "C").map_or(at.y, |c| c.pos.y);
        let out = clamp(((at.y - mid).abs() - 5.0) / 6.0, 0.0, 1.0).max(clamp((at.x - self.los - 2.0) / 4.0, 0.0, 1.0));
        self.agents[b].block_work = EFFORT_BLOCK * h * (EFFORT_IN_LINE + (1.0 - EFFORT_IN_LINE) * out);
    }

    pub fn carrier(&self) -> Option<usize> {
        match self.ball {
            Ball::Held(i) => Some(i),
            _ => None,
        }
    }

    /// Burner (Dynamic Links) where it acts, each tick: the carrier past
    /// the line (breakaways and returns), a receiver on the deep part of
    /// his route or running under a long ball, and a defender chasing from
    /// behind (a beaten man's recovery and pursuit). Everywhere else he
    /// runs at his own top speed.
    pub fn link_speeds(&mut self) {
        self.open_field();
        let carrier = self.carrier();
        let goal = self.goal;
        let los = self.los;
        for i in 0..self.agents.len() {
            let a = &self.agents[i];
            if a.burner <= 0.0 {
                continue;
            }
            let down = (a.pos.x - los) * if a.side == 0 { goal } else { -goal };
            let on = match carrier {
                Some(c) if c == i => down > 2.0 || a.side == self.carrier_side && a.label == "KR",
                Some(c) if self.agents[c].side != a.side => {
                    // Behind the runner, chasing him toward the goal.
                    let cs = if self.agents[c].side == 0 { goal } else { -goal };
                    (self.agents[c].pos.x - a.pos.x) * cs > 1.0
                }
                _ => match &a.job {
                    Job::Route { .. } => down > 9.0,
                    Job::Man { target, .. } => {
                        let r = &self.agents[*target];
                        let ahead = (r.pos.x - a.pos.x) * if r.side == 0 { goal } else { -goal };
                        ahead > 0.5 && (r.pos.x - los).abs() > 9.0
                    }
                    _ => matches!(self.ball, Ball::Air { target: Some(tg), .. } if tg == i) && down > 9.0,
                },
            };
            let vm = a.vmax0 * if on { 1.0 + a.burner } else { 1.0 };
            self.agents[i].vmax = vm;
        }
    }

    /// Once a man has the ball in the open field nobody runs a forty: how
    /// hard each man pushes off to pick up speed, a share of his sprint's
    /// (`PUSH_*`). Behind the line, in a block and with nobody running with
    /// the ball everybody pushes off whole. The man with the ball holds back
    /// for the nearest man who can get to him: one who is being blocked
    /// can't (counting him, a runner behind a line that holds its ground
    /// never picked up speed through it, and a carry gained 4.3 yards).
    fn open_field(&mut self) {
        let kick = self.agents.first().is_some_and(|a| a.label == "KR");
        let runner = self.carrier().filter(|&c| {
            let a = &self.agents[c];
            !matches!(a.job, Job::Passer)
                && (kick || self.caught > 0.0 || a.side == 1 || (a.pos.x - self.los) * self.goal > 0.0)
        });
        let Some(c) = runner else {
            self.agents.iter_mut().for_each(|a| a.push = 1.0);
            return;
        };
        let (at, side) = (self.agents[c].pos, self.agents[c].side);
        let goal = if side == 0 { self.goal } else { -self.goal };
        let near = self
            .agents
            .iter()
            .filter(|a| a.side != side && a.engaged.is_none() && a.up(self.t))
            .map(|a| a.pos.dist(at))
            .fold(f64::INFINITY, f64::min);
        let room = clamp((near - PUSH_NEAR) / (PUSH_ROOM - PUSH_NEAR), 0.0, 1.0);
        let screen = self.convoy == Some(c) && self.caught > 0.0;
        let (close, free) = match (kick, screen) {
            (true, _) => (PUSH_RETURN, PUSH_RETURN),
            (_, true) => (PUSH_CARRY.0, PUSH_SCREEN),
            _ => PUSH_CARRY,
        };
        for i in 0..self.agents.len() {
            let a = &self.agents[i];
            let push = if i == c {
                close + (free - close) * room
            } else if a.engaged.is_some() {
                1.0
            } else if a.side == side {
                PUSH_BLOCK
            } else if (a.pos.x - at.x) * goal <= 0.0 {
                if kick { PUSH_COVER.1 } else { PUSH_CHASE }
            } else if kick {
                PUSH_COVER.0
            } else {
                let read = 0.5 * a.eye() + 0.5 * a.a(Attr::Pursuit);
                let far = clamp((a.pos.dist(at) - PUSH_UNDER_AT.0) / (PUSH_UNDER_AT.1 - PUSH_UNDER_AT.0), 0.0, 1.0);
                let hard = PUSH_UNDER.0 + (PUSH_UNDER.1 - PUSH_UNDER.0) * far;
                (clamp(PUSH_MEET + PUSH_MEET_READ * (read - 60.0), 0.2, 0.7) * hard).min(1.0)
            };
            self.agents[i].push = push;
        }
    }

    pub fn ball_pos(&self) -> V2 {
        match self.ball {
            Ball::Held(i) => self.agents[i].pos,
            Ball::Air { from, to, release, arrive, .. } => {
                let k = clamp((self.t - release) / (arrive - release).max(0.01), 0.0, 1.0);
                from + (to - from).scale(k)
            }
            Ball::Loose(p) | Ball::Dead(p) => p,
        }
    }

    /// The typical starting passer the snap's quarterback is read about:
    /// his own league's this season when the world gave his team one, else
    /// his level's (`roster_fit::typical_passer`).
    pub fn typical_passer(&self, a: Attr) -> f64 {
        super::roster_fit::typical_passer(self.level, self.passer_league, a)
    }

    /// How far defender `i` is from the typical man at his job in `a`
    /// (`roster_fit::typical_defender`), in tens of points.
    pub fn over(&self, i: usize, a: Attr) -> f64 {
        let g = &self.agents[i];
        (g.a(a) - super::roster_fit::typical_defender(self.level, self.passer_league, g.label, a)) / 10.0
    }

    /// Can `i` see point `p`? A cone of about 140 degrees in front, with
    /// peripheral vision widened by what he reads with (topic 2.1): a ball
    /// carrier his vision, a quarterback in the pocket his feel for it,
    /// everyone else play recognition. Anything within two yards is felt.
    pub fn sees(&self, i: usize, p: V2) -> bool {
        let a = &self.agents[i];
        let d = p - a.pos;
        if d.len() < 2.0 {
            return true;
        }
        self.in_cone(i, p)
    }

    /// Is `p` inside `i`'s cone of vision (`sees`, without what he feels
    /// up close)?
    pub fn in_cone(&self, i: usize, p: V2) -> bool {
        self.in_view(i, self.agents[i].face, p)
    }

    /// Is `p` inside `i`'s cone of vision with his eyes along `face`?
    fn in_view(&self, i: usize, face: V2, p: V2) -> bool {
        let a = &self.agents[i];
        let d = p - a.pos;
        if d.len() < 1e-6 {
            return true;
        }
        // The cosine `angle_between` took the arc cosine of: the cone is
        // tested on it (`acos_lt`, the same answer as the angle against
        // `half`; world speed lane).
        let cos = face.norm().dot(d.norm()).clamp(-1.0, 1.0);
        let read = if matches!(a.job, Job::Passer) {
            Attr::PocketPresence
        } else if self.carrier() == Some(i) {
            Attr::BallCarrierVision
        } else {
            Attr::PlayRecognition
        };
        let half = 1.2 + 0.006 * (a.a(read) - 50.0);
        acos_lt(cos, half)
    }

    /// Closest distance between two agents over the last tick, so players
    /// closing fast can't pass through each other between two samples.
    pub fn closest(&self, i: usize, j: usize) -> f64 {
        let rel = self.agents[i].pos - self.agents[j].pos;
        let rv = (self.agents[i].vel - self.agents[j].vel).scale(DT);
        let back = if rv.len() > 1e-6 { clamp(rel.dot(rv) / rv.dot(rv), 0.0, 1.0) } else { 0.0 };
        (rel - rv.scale(back)).len()
    }

    /// Steer an agent toward a velocity within his physical limits (topic 2):
    /// speeding up is slower near top speed, braking is quicker, and
    /// cutting spends acceleration sideways, more for stiff players.
    pub fn steer(&mut self, i: usize, want: V2) {
        self.agents[i].steer(want);
    }

    /// Head for a point at full speed, easing in to stop on it.
    pub fn go_to(&mut self, i: usize, target: V2, urgency: f64) {
        let a = &self.agents[i];
        let d = target - a.pos;
        let dist = d.len();
        let speed = (a.vmax * urgency).min(dist * 2.2);
        self.steer(i, d.norm().scale(speed));
    }

    pub fn advance(&mut self) {
        let t = self.t;
        let n = self.agents.len();
        // Moving players never moves the ball: the carrier is the same
        // before and after.
        let carrier = self.carrier();
        self.keep_way(carrier);
        self.wade(carrier);
        if n > MAX_AGENTS {
            for a in self.agents.iter_mut() {
                step(a, t);
            }
            self.separate_slow(t, carrier);
            return;
        }
        // Bodies don't pass through each other: free players slide around
        // engaged pairs and teammates. A compact copy, made in the pass that
        // moves each player (it reads only his own new spot and state, so it
        // is the same as a second pass): each side's obstacles (its own
        // players and anyone engaged) as bits, and each obstacle's bit in
        // his one-yard band along the field and across it (`band`). A mover
        // tests only the obstacles in the three bands around him each way,
        // lowest index first: the same men in the same order as his side's
        // whole list, less men two bands or more away, whom the test skipped
        // (clearly apart) without touching anything (world speed lane).
        let mut pos = [V2::default(); MAX_AGENTS];
        let mut mover = [false; MAX_AGENTS];
        let mut own = [0u32; 2];
        let mut bx = [0u32; BANDS_X];
        let mut by = [0u32; BANDS_Y];
        let mut cell = [(0u8, 0u8); MAX_AGENTS];
        for (j, a) in self.agents.iter_mut().enumerate() {
            step(a, t);
            pos[j] = a.pos;
            let engaged = a.engaged.is_some();
            mover[j] = !engaged && a.up(t) && Some(j) != carrier;
            if Some(j) == carrier {
                continue;
            }
            let bit = 1u32 << j;
            for (s, m) in own.iter_mut().enumerate() {
                if engaged || a.side == s {
                    *m |= bit;
                }
            }
            let (cx, cy) = (band(a.pos.x, BANDS_X), band(a.pos.y, BANDS_Y));
            cell[j] = (cx as u8, cy as u8);
            bx[cx] |= bit;
            by[cy] |= bit;
        }
        for i in 0..n {
            if !mover[i] {
                continue;
            }
            let side = self.agents[i].side;
            let pi = pos[i];
            let bit = 1u32 << i;
            let (cx, cy) = (cell[i].0 as usize, cell[i].1 as usize);
            let near = (bx[cx - 1] | bx[cx] | bx[cx + 1]) & (by[cy - 1] | by[cy] | by[cy + 1]);
            // His side's obstacles near him, himself left out.
            let mut m = own[side] & near & !bit;
            let mut push = V2::default();
            let mut moved = false;
            while m != 0 {
                let j = m.trailing_zeros() as usize;
                m &= m - 1;
                let d = pi - pos[j];
                // Clearly apart (well past 0.8 yards): no square root needed.
                if d.dot(d) > 0.65 {
                    continue;
                }
                let l = d.len();
                if l < 0.8 && l > 1e-6 {
                    push = push + d.scale((0.8 - l) / l * 0.5);
                    moved = true;
                }
            }
            pos[i] = pi + push.scale(self.agents[i].traffic());
            self.agents[i].pos = pos[i];
            if moved {
                // His bands follow him for the movers after him. Unpushed,
                // his spot keeps its value (or turns NaN, which pushes no
                // one), so his bands stay right.
                let (nx, ny) = (band(pos[i].x, BANDS_X), band(pos[i].y, BANDS_Y));
                bx[cx] &= !bit;
                by[cy] &= !bit;
                bx[nx] |= bit;
                by[ny] |= bit;
                cell[i] = (nx as u8, ny as u8);
            }
        }
    }

    /// A defender on his way through bodies (`WADE`): his own side's men and
    /// anyone in a block, ahead of him on the way he is going.
    fn wade(&mut self, carrier: Option<usize>) {
        let t = self.t;
        for i in 0..self.agents.len() {
            let a = &self.agents[i];
            if a.side != 1 || a.engaged.is_some() || Some(i) == carrier || a.label == "ST" || !a.up(t) {
                continue;
            }
            let v = a.vel.len();
            if v < 1.0 {
                continue;
            }
            let (me, dir, room) = (a.pos, a.vel.scale(1.0 / v), a.vmax / v);
            let bodies = self.agents.iter().enumerate();
            let bodies = bodies.filter(|&(j, b)| i != j && Some(j) != carrier && (b.side == 1 || b.engaged.is_some()));
            let crowd = crowd_ahead(me, dir, bodies.map(|(_, b)| b.pos));
            if crowd > 0.0 {
                let k = waded(self.over(i, Attr::Traffic), crowd).min(room.max(1.0));
                self.agents[i].vel = self.agents[i].vel.scale(k);
            }
        }
    }

    /// The same separation for more players than the compact scan holds.
    fn separate_slow(&mut self, t: f64, carrier: Option<usize>) {
        let n = self.agents.len();
        for i in 0..n {
            if self.agents[i].engaged.is_some() || !self.agents[i].up(t) || Some(i) == carrier {
                continue;
            }
            let mut push = V2::default();
            for j in 0..n {
                if i == j || Some(j) == carrier {
                    continue;
                }
                let obstacle = self.agents[j].engaged.is_some() || self.agents[j].side == self.agents[i].side;
                if !obstacle {
                    continue;
                }
                let d = self.agents[i].pos - self.agents[j].pos;
                if d.dot(d) > 0.65 {
                    continue;
                }
                let l = d.len();
                if l < 0.8 && l > 1e-6 {
                    push = push + d.scale((0.8 - l) / l * 0.5);
                }
            }
            let k = self.agents[i].traffic();
            self.agents[i].pos = self.agents[i].pos + push.scale(k);
        }
    }

    // ---------------------------------------------------------------- blocks

    /// Start a block.
    /// A block in space: the defender may slip it (he sees it coming and
    /// dodges or rips through) and the blocker needs a moment to recover.
    /// A lineman in the phone booth almost always gets hit. `toward` is
    /// where the man is going: the ball, the carrier or the returner.
    pub fn lands_block(&mut self, b: usize, d: usize, toward: V2) -> bool {
        let t = self.t;
        // A set blocker gets his hands back up quicker than one running.
        let wait = if self.agents[b].vel.len() < 2.5 { 0.15 } else { 0.3 };
        if t - self.agents[b].last_try < wait {
            return false;
        }
        // A man who beat him (a climber a linebacker slipped, a pass blocker
        // a rusher got by) has to be squared up from in front again: the
        // blocker needs his feet back and has to be between him and the
        // ball (`can_square` for the passer).
        if self.agents[b].beat_by == Some(d) {
            let q = self.ball_pos();
            let back = t >= self.agents[b].recover_at && self.agents[b].pos.dist(q) + 0.5 < self.agents[d].pos.dist(q);
            if !back {
                return false;
            }
        }
        let speed = self.agents[d].vel.len();
        if matches!(self.agents[d].label, "DE" | "DT" | "NT") && speed < 3.0 {
            return true;
        }
        // Anyone barely moving yet is in the phone booth too: there is no
        // room or speed to slip the block.
        if speed < 2.0 && (self.agents[d].pos.x - self.los) * self.goal < PHONE_BOOTH {
            return true;
        }
        let (ba, da) = (&self.agents[b], &self.agents[d]);
        // Getting hands on a man in space is its own skill (climbing to a
        // linebacker, a screen, a return wall).
        // Dynamic Links: Big man who moves gets to the second level and
        // pulls; a Sudden man slips the hands in space.
        use crate::links::Link;
        // Heavy feet on the climb (individual practice): to a linebacker.
        let climb = if da.label == "LB" { 0.5 * self.craft(b, crate::craft::Craft::HeavyClimb) } else { 0.0 };
        let skill =
            0.5 * ba.a(Attr::BlockingInSpace) + 0.5 * ba.a(Attr::Agility) + self.link(b, &[Link::BigMover]) + climb;
        let slip = 0.5 * da.a(Attr::Agility) + 0.5 * da.a(Attr::BlockShedding) + self.link(d, &[Link::Sudden]);
        // The block in space (2026-12-11): contact is read on the two men's
        // motion against each other. It used to be "set" only when the
        // blocker stood still (under 2.5 yards a second) with the man
        // running straight at him, so a blocker sliding to stay in front
        // of his man, as a stalk, a climb or a return wall does, read as
        // open: on main 0.8% to 7.7% of the tries in space were set and
        // the return blockers missed 22% of theirs. Now a set block is one
        // whose man's path comes through his reach (`SPACE_REACH`), after
        // what his feet shuffle across (`SPACE_SHUFFLE`), with him under
        // control (`SPACE_CONTROL`) and not behind the man
        // (`SPACE_BEHIND`); the further off any one is, the nearer the
        // open block's whiff. Only the speed the two men cross each
        // other's face at counts in the open one.
        let to = da.pos - ba.pos;
        let n = if to.len() <= 1e-6 && ba.vel.len() > 1.0 { ba.vel.norm() } else { to.norm() };
        let rv = da.vel - ba.vel;
        let across = (rv.x * n.y - rv.y * n.x).abs();
        let wild = ramp(ba.vel.dot(n), SPACE_CONTROL.0, SPACE_CONTROL.1);
        let wide =
            ramp(path_miss(to, rv, SPACE_SHUFFLE.0 * (1.0 - wild), SPACE_SHUFFLE.1), SPACE_REACH.0, SPACE_REACH.1);
        let way = toward - da.pos;
        let lev = if way.len() > 0.5 { way.norm().dot((ba.pos - da.pos).norm()) } else { 1.0 };
        let behind = ramp(-lev, 0.0, SPACE_BEHIND);
        let open = wide.max(wild).max(behind);
        let p_set = clamp(0.06 + 0.004 * (slip - skill), 0.02, 0.25);
        let p_open = clamp(0.17 + 0.006 * (slip - skill) + 0.05 * (across - 2.0).max(0.0), 0.05, 0.55);
        let p_miss = p_set + open * (p_open - p_set);
        // A linebacker at the second level plays the climbing blocker with
        // his hands and leverage, and slips him more often.
        let second = da.label == "LB" && (da.pos.x - self.los) * self.goal > PHONE_BOOTH;
        // The convoy of a screen meets him in the open too, wherever he is.
        let convoy = da.label == "LB" && matches!(self.agents[b].job, Job::Escort) && self.screen.is_some();
        let sift = if second || matches!(da.label, "FS" | "SS") { SIFT * self.over(d, Attr::Traffic) } else { 0.0 };
        let p_miss = (p_miss + sift).max(0.02);
        let p_miss = if second {
            (p_miss + LB_SLIP).min(0.7)
        } else if convoy {
            (p_miss + CONVOY_SLIP).min(0.7)
        } else {
            p_miss
        };
        let second = second || convoy;
        if self.rng.chance(p_miss) {
            self.agents[b].last_try = t;
            // Slipping a block costs him his momentum: he has to dip or
            // side-step to get by.
            self.agents[d].vel = self.agents[d].vel.scale(0.6);
            // The climber he slipped is beaten (realism audit item 3, the
            // second level): he lunged and missed, so he needs his feet back
            // (`CLIMB_RECOVER`, by his Agility and Blocking In Space) and has
            // to get back between the linebacker and the ball before he can
            // land on him. He tried again 0.15 or 0.3 s later, and 41% of
            // the linebackers a block let go were in one again within half a
            // second.
            if second {
                let bb = &self.agents[b];
                let rec = clamp(
                    CLIMB_RECOVER.0
                        - 0.010 * (bb.a(Attr::Agility) - 60.0)
                        - 0.006 * (bb.a(Attr::BlockingInSpace) - 60.0),
                    CLIMB_RECOVER.1,
                    CLIMB_RECOVER.2,
                );
                self.agents[b].beat_by = Some(d);
                self.agents[b].recover_at = t + rec;
            }
            return false;
        }
        true
    }

    /// Whether a blocker can still take `d`: on his feet, and not in on the
    /// tackle already (minor bug 404). A man with his arms round the runner
    /// is past blocking. Only `engaged` was asked, which a free tackler never
    /// is, so a blocker went to him on one run in six and left the next man
    /// coming alone. Whether he is in a block already is the caller's test: a
    /// double team goes to a man who is.
    pub fn blockable(&self, d: usize) -> bool {
        self.agents[d].up(self.t) && !self.fight.contains(&d)
    }

    pub fn engage(&mut self, b: usize, d: usize, pass: bool) {
        debug_assert!(!self.fight.contains(&d), "a block on a man already making the tackle");
        if !pass {
            self.work_block(b);
        }
        if self.agents[d].engaged.is_some() {
            // Help on a block already going: a double team.
            let k = self.agents[d].engaged.unwrap();
            if self.eng[k].helper.is_none() && self.eng[k].blocker != b {
                self.eng[k].helper = Some(b);
                self.agents[b].engaged = Some(k);
            }
            return;
        }
        let (mv, picked) = if pass { self.pick_move(b, d) } else { (Move::Power, None) };
        if pass {
            self.notes.rush_moves.push((self.agents[d].id, mv));
        }
        let (bl, de) = (&self.agents[b], &self.agents[d]);
        // Get-off against the set: the first step decides a lot. The
        // rusher's jump is his burst and his read of the snap; the blocker
        // knows the count.
        // Times the snap (tendencies): a man who guesses the count gets off
        // sooner on the snaps he guesses right (offside is the cost).
        // Dynamic Links: Get-off is the first step itself; Length lands the
        // first hands (on both sides, the longer man's punch lands first).
        // An edge rusher's get-off leans on his rush craft (Finesse Rush and
        // bend) more than raw burst (minor bug 286: real edges' 10-yard
        // split says nothing about their pressures once talent is known).
        // An interior rusher's first step reads his body too: Acceleration
        // as his 10-yard split shows it at his weight, a pound off his
        // level's typical man at his position worth 0.64 Acceleration points
        // (`links::ten_split`; minor bug 285, heavy tackles pressured more).
        // An edge's weight already costs him on his arc (his burst and cut,
        // `game/roster.rs`), and real heavy edges pressure no less.
        use crate::links::Link;
        let edge_rusher = pass && matches!(de.job, Job::Rush { contain, .. } if contain != 0.0);
        let k_acc = if edge_rusher { EDGE_BURST } else { 0.6 };
        let heft = if pass && !edge_rusher {
            let (_, wt, _) = super::synthetic::typical_body(self.level, self.player(d).position);
            let two_gap = if self.player(d).position == crate::positions::Position::DT { TWO_GAP } else { 0.0 };
            // The two-gap read is what a tackle's weight says of the job he
            // is given, fitted on real tackles (270 to 350 lb): it stops at
            // his level's typical edge's weight, the lightest men that fit
            // saw. Below it only the body's own first step counts (the 0.64).
            let (_, ew, _) = super::synthetic::typical_body(self.level, crate::positions::Position::EDGE);
            let over = de.mass - wt;
            (0.64 * over + two_gap * over.max((ew - wt).min(0.0))) * k_acc
        } else {
            0.0
        };
        // The share moved off raw burst reads his craft about his level's
        // typical man at his position, who gets off as before.
        let typ = |a: Attr| super::synthetic::typical(self.level, self.player(d).position, a);
        let craft = if k_acc < 0.6 {
            typ(Attr::Acceleration)
                + (1.0 - EDGE_GETOFF_BEND) * (de.a(Attr::FinesseRush) - typ(Attr::FinesseRush))
                + EDGE_GETOFF_BEND * (de.a(Attr::Flexibility) - typ(Attr::Flexibility))
        } else {
            0.0
        };
        // A blitzer's read of the snap is his timing of it, his Blitzing
        // (scheme-fit item 21), about his level's typical man at his spot.
        let snap_read = if pass && blitzer(de.label) {
            typ(Attr::Anticipation) + de.a(Attr::Blitzing) - typ(Attr::Blitzing)
        } else {
            de.a(Attr::Anticipation)
        };
        // A passing down (lane D3): with the run no threat, a rusher who
        // isn't fooled by a fake takes no read step and comes off the ball
        // as a pass rusher (`EARS_BACK` points at full certainty).
        let ears = if pass && self.t >= de.fooled_until { EARS_BACK * self.pass_down } else { 0.0 };
        let get_off = de.a(Attr::Acceleration) * k_acc + (0.6 - k_acc) * craft + snap_read * 0.4 - heft
            + ears
            + 12.0 * self.lean(d, Tend::SnapTiming)
            + self.link(d, &[Link::GetOff])
            + self.link(d, &[Link::Length]);
        let set = if pass {
            bl.a(Attr::PassBlocking) * 0.5 + bl.a(Attr::Agility) * 0.3 + bl.a(Attr::FootballIq) * 0.2
        } else {
            bl.a(Attr::RunBlocking) * 0.5 + bl.a(Attr::Acceleration) * 0.3 + bl.a(Attr::LowerBody) * 0.2
        } + self.link(b, &[Link::GetOff])
            + self.link(b, &[Link::Length]);
        // Silent count (trial 4 topic 3): a road line in a loud stadium
        // snaps on a visual cue, a beat late, and the defense times it.
        // A focused lineman reacts to the snap cue sooner.
        let focus = clamp(1.0 - 0.05 * (self.trait20(b, Attr::Concentration) - 10.0), 0.5, 1.5);
        let silent = if bl.side == 0 && self.t < 1.0 { SILENT_COUNT * self.cond.crowd * focus } else { 0.0 };
        // A run block starts even, then the blocker's get-off against the
        // defender's read decides who has the first leverage. It started
        // with the blocker well ahead, -0.3, then the defender a little
        // ahead, 0.15 (trial 8 item 7), which bought the right yards a
        // carry with too many stuffs. With double teams holding the down
        // linemen (fix list S6.1) an even start gave the world's FBS
        // rosters 5.02 a carry in a check but 4.85 in the world (real
        // 5.12), and NFL rosters 3.99 (real 4.50). Trial 9 finding 2: the
        // blocker a little ahead, -0.1, with the defenders' read timed
        // against the level (scrimmage.rs), gives 5.24 and 4.32 on the
        // world's rosters, about 5.05 and 4.45 in the world (proposed, not
        // confirmed). Minor bug 164: with blocked linemen making the stop as
        // the runner goes by (`SHED_RUNNER`), the blocker starts further
        // ahead, -0.4: 4.38 a carry on the test rosters (real 4.50), 16.7%
        // of backs' runs stuffed (real 17.6%; proposed, not confirmed).
        // Minor bug 253: further still (`RUN_BLOCK_START`).
        let w0 = if pass { -0.42 } else { RUN_BLOCK_START }
            + 0.006 * (get_off + silent - set)
            + self.front_fit(de.label, pass)
            + 0.18 * gauss(self.rng);
        let k = self.eng.len();
        if pass {
            let id = self.agents[d].id;
            if !self.notes.contact.iter().any(|c| c.0 == id) {
                self.notes.contact.push((id, self.t));
            }
        }
        self.eng.push(Engagement {
            blocker: b,
            defender: d,
            helper: None,
            w: w0,
            start: self.t,
            at: self.agents[b].pos.x,
            pass,
            mv,
            over: false,
            held: false,
            grab_checked: false,
            shed_at: None,
            countered: false,
            doubled: 0.0,
            // The pick's edge is the number the first `update_blocks` tick
            // would work out: no helper yet, the same blocker, move and arc,
            // and nothing it reads changes in a play (world speed lane).
            edge_memo: picked.map(|v| (b, None, mv, edge_rusher, v)),
        });
        self.agents[b].engaged = Some(k);
        self.agents[d].engaged = Some(k);
        // The two men meet (engine gaps item 1).
        self.block_checks(b, d);
    }

    /// How the front's technique fits the play (S9), in block-win units:
    /// a two-gap interior lineman holds his ground against a gap scheme but
    /// gets stretched by zone and rushes the passer a beat late; a one-gap
    /// lineman shoots into the backfield against zone and gets washed down
    /// by a gap scheme (sizes proposed, not confirmed).
    fn front_fit(&self, label: &str, pass: bool) -> f64 {
        let dl = matches!(label, "DT" | "DE");
        if !dl {
            return 0.0;
        }
        let two_gap = self.two_gap && label == "DT";
        match (pass, self.gap_run, two_gap) {
            (true, _, true) => -0.03,
            (false, Some(true), true) => 0.05,
            (false, Some(false), true) => -0.02,
            (false, Some(true), false) => -0.02,
            (false, Some(false), false) => 0.03,
            _ => 0.0,
        }
    }

    /// The rusher's move, and that move's edge (`rush_power` less
    /// `block_power`, as `update_blocks` works it out) when one scored above
    /// minus infinity: the same draws and the same pick as before (world
    /// speed lane).
    fn pick_move(&mut self, b: usize, d: usize) -> (Move, Option<f64>) {
        let mut best = (Move::Speed, f64::NEG_INFINITY, None);
        for mv in [Move::Speed, Move::Power, Move::Finesse] {
            let edge = self.rush_power(d, mv) - self.block_power(b, mv, true);
            // Smart rushers pick the right move more often.
            let noise = (11.0 - 0.09 * self.agents[d].a(Attr::FootballIq)).max(2.0) * gauss(self.rng);
            if edge + noise > best.1 {
                best = (mv, edge + noise, Some(edge));
            }
        }
        for mv in [Move::Speed, Move::Power, Move::Finesse] {
            self.note_weighed(b, mv);
        }
        (best.0, best.2)
    }

    /// The tape's record of a pass block weighed against a move
    /// (`Notes::weighed`), on plays that keep frames only.
    fn note_weighed(&mut self, b: usize, mv: Move) {
        let id = self.agents[b].id;
        if self.record.is_some() && !self.notes.weighed.contains(&(id, mv)) {
            self.notes.weighed.push((id, mv));
        }
    }

    /// A rusher's finesse and power rush moves. A man rushing from off the
    /// line (a blitzer: a linebacker or a back) beats his blocker with his
    /// Blitzing (scheme-fit item 21): his moves are read as his Blitzing about
    /// his level's typical man at his position, whose blitz plays as before.
    fn rush_moves(&self, d: usize) -> (f64, f64) {
        let a = &self.agents[d];
        if !blitzer(a.label) {
            return (a.a(Attr::FinesseRush), a.a(Attr::PowerRush));
        }
        let typ = |x: Attr| super::synthetic::typical(self.level, self.player(d).position, x);
        let b = a.a(Attr::Blitzing) - typ(Attr::Blitzing);
        (typ(Attr::FinesseRush) + b, typ(Attr::PowerRush) + b)
    }

    /// Rusher strength for a move, on the rating scale. A speed rush is
    /// the finesse rusher's arc, won with burst and bend; a power rush is
    /// strength through the hands; a finesse move is hands and quickness.
    fn rush_power(&self, d: usize, mv: Move) -> f64 {
        let a = &self.agents[d];
        let (finesse_rush, power_rush) = self.rush_moves(d);
        // The wide arc wins the corner more often; a man who stops to get
        // his hands up gives up some rush (tendencies).
        let edge = matches!(a.job, Job::Rush { contain, .. } if contain != 0.0);
        let arc = if edge { 10.0 * self.lean(d, Tend::Upfield) } else { 0.0 };
        let hands = 2.5 * self.lean(d, Tend::HandsUp);
        // Dynamic Links in the rush: Bend around the corner, Anchor's mass
        // behind the bull rush, Big man who moves on the quick moves inside.
        use crate::links::Link;
        let gift = match mv {
            Move::Speed => self.link(d, &[Link::Bend]),
            Move::Power => self.link(d, &[Link::Anchor, Link::BatteringRam]),
            Move::Finesse => self.link(d, &[Link::BigMover, Link::Sudden]),
        };
        arc - hands
            + gift
            + match mv {
                Move::Speed => {
                    // An edge's arc leans on the craft of it, a quarter of
                    // his raw speed and burst (minor bug 286, `EDGE_ARC_LEGS`).
                    // The craft reads about his level's typical man at his
                    // position, whose arc wins as before.
                    let k = if edge { EDGE_ARC_LEGS } else { 1.0 };
                    let freed = if edge {
                        let typ = |x: Attr| super::synthetic::typical(self.level, self.player(d).position, x);
                        0.35 * (1.0 - k)
                            * ((0.2 * typ(Attr::Speed) + 0.15 * typ(Attr::Acceleration)) / 0.35
                                + (0.75 - EDGE_ARC_BEND) * (finesse_rush - typ(Attr::FinesseRush))
                                + EDGE_ARC_BEND * (a.a(Attr::Flexibility) - typ(Attr::Flexibility))
                                + 0.25 * (a.a(Attr::HandUse) - typ(Attr::HandUse)))
                    } else {
                        0.0
                    };
                    // E1: an edge's bend is mostly his finish (`sack_check`),
                    // so his speed move reads less of it, the rest as rush
                    // craft about the typical man's; and a tall man's bend
                    // counts more at the corner (his pads under the
                    // tackle's hands), above the typical edge's height only.
                    let (bend, tall) = if edge {
                        let g = self.player(d);
                        let typ = |x: Attr| super::synthetic::typical(self.level, g.position, x);
                        let (th, _, _) = super::synthetic::typical_body(self.level, g.position);
                        (
                            EDGE_SPEED_BEND * a.a(Attr::Flexibility)
                                + (0.15 - EDGE_SPEED_BEND)
                                    * (typ(Attr::Flexibility) + finesse_rush - typ(Attr::FinesseRush)),
                            EDGE_TALL_BEND
                                * (g.height - th).max(0.0)
                                * (a.a(Attr::Flexibility) - typ(Attr::Flexibility)),
                        )
                    } else {
                        (0.15 * a.a(Attr::Flexibility), 0.0)
                    };
                    0.4 * finesse_rush
                        + 0.2 * k * a.a(Attr::Speed)
                        + 0.15 * k * a.a(Attr::Acceleration)
                        + bend
                        + 0.1 * a.a(Attr::HandUse)
                        + freed
                        + tall
                }
                Move::Power => {
                    // E3: an edge's strength pays with his mass, above the
                    // typical edge's weight only; at or below it Strength
                    // keeps its full value, so a lean, strong man still
                    // wins with it.
                    let heft = if edge {
                        let (_, tw, _) = super::synthetic::typical_body(self.level, self.player(d).position);
                        let typ = super::synthetic::typical(self.level, self.player(d).position, Attr::LowerBody);
                        EDGE_STRENGTH_MASS * (a.mass - tw).clamp(0.0, EDGE_MASS_SPAN) / 10.0
                            * (a.a(Attr::LowerBody) - typ)
                    } else {
                        0.0
                    };
                    // The push is the legs, the long arm and the hands the
                    // upper body (item 4b).
                    0.4 * power_rush
                        + 0.15 * a.a(Attr::LowerBody)
                        + 0.1 * a.a(Attr::Strength)
                        + 0.15 * a.a(Attr::HandUse)
                        + 0.1 * a.a(Attr::Balance)
                        + 0.1 * a.a(Attr::BlockShedding)
                        + (a.mass - 280.0) * 0.08
                        + heft
                }
                Move::Finesse => {
                    // Bug 328: an edge's Agility at the real size, the rest
                    // of its share read about the typical man's, as craft.
                    let ka = if edge { EDGE_FINESSE_AGILITY } else { 0.25 };
                    let freed = if ka < 0.25 {
                        let typ = |x: Attr| super::synthetic::typical(self.level, self.player(d).position, x);
                        (0.25 - ka)
                            * (typ(Attr::Agility)
                                + 0.6 * (finesse_rush - typ(Attr::FinesseRush))
                                + 0.4 * (a.a(Attr::HandUse) - typ(Attr::HandUse)))
                    } else {
                        0.0
                    };
                    0.45 * finesse_rush
                        + ka * a.a(Attr::Agility)
                        + 0.2 * a.a(Attr::HandUse)
                        + 0.1 * a.a(Attr::BlockShedding)
                        + freed
                }
            }
    }

    /// Short yardage: two and a half yards or less to the line to gain.
    fn short(&self) -> bool {
        self.mood.line.is_some_and(|l| (l - self.los).abs() <= 2.5)
    }

    /// A blocker's flaws and tools in this block (individual practice topic
    /// 2), on the block's own scale: each is its owner's weight in the mix
    /// times its rating points. Oversets: the pass set against speed and
    /// the counter. Catches instead of punching: the anchor against power.
    /// Over his toes: the run block against a finesse defender. High pad
    /// level: run blocks on short yardage and in double teams.
    fn block_craft(&self, b: usize, d: usize, mv: Move, pass: bool, countered: bool, double: bool) -> f64 {
        use crate::craft::Craft::*;
        if pass {
            let pb = match mv {
                Move::Speed => 0.5,
                Move::Power => 0.4,
                Move::Finesse => 0.45,
            };
            let set = if mv == Move::Speed || countered { pb * self.craft(b, Oversets) } else { 0.0 };
            let anchor = if mv == Move::Power { 0.3 * self.craft(b, CatchesPunch) } else { 0.0 };
            // A back in blitz pickup against a man who moves late.
            let late = matches!(self.agents[b].label, "RB" | "FB") && !self.agents[d].pos_is_line();
            let duck = if late { pb * self.craft(b, DucksPickup) } else { 0.0 };
            set + anchor + duck
        } else {
            let de = &self.agents[d];
            let finesse = de.a(Attr::FinesseRush) > de.a(Attr::PowerRush);
            let toes = if finesse { 0.45 * self.craft(b, OverToes) } else { 0.0 };
            let pads = if double || self.short() { 0.45 * self.craft(b, HighPadBlock) } else { 0.0 };
            toes + pads
        }
    }

    /// A pass rusher's flaws and tools against this set, on the rush's
    /// scale (individual practice topic 2): Long arm on the power rush
    /// (in full against a shorter-armed blocker), Spin on the finesse move
    /// (in full against a tackle who oversets), and Rushes without a plan or a Real
    /// counter on his counter move. In the run game: Lets the blocker into
    /// his chest on the shed.
    fn rush_craft(&self, d: usize, b: usize, mv: Move, pass: bool, countered: bool) -> f64 {
        use crate::craft::Craft::*;
        if !pass {
            // A linebacker against a lineman: catches blocks, or shocks
            // and sheds.
            let lb = if self.agents[d].label == "LB" && self.agents[b].pos_is_line() {
                0.4 * (self.craft(d, CatchesBlocks) + self.craft(d, ShockShed))
            } else {
                0.0
            };
            return 0.4 * self.craft(d, ChestBlocker) + lb;
        }
        // A linebacker's A-gap rip against a guard.
        let rip = if self.agents[d].label == "LB" && matches!(self.agents[b].label, "LG" | "RG") {
            0.5 * self.craft(d, AGapRip)
        } else {
            0.0
        };
        let arm = match mv {
            Move::Power => {
                let short = self.player(b).arm < self.player(d).arm + 0.5;
                0.4 * self.craft(d, LongArm) * if short { 1.0 } else { 0.5 }
            }
            Move::Finesse => {
                let overset = self.player(b).craft.pts(Oversets, 0.0) < 0.0;
                0.4 * self.craft(d, Spin) * if overset { 1.0 } else { 0.6 }
            }
            Move::Speed => 0.0,
        };
        let counter = if countered { 0.4 * (self.craft(d, NoPlan) + self.craft(d, RealCounter)) } else { 0.0 };
        arm + counter + rip
    }

    /// Tags a finished block's flaws and tools for the tape (topic 4.4):
    /// each one that was in play in it, won or lost with the rep.
    fn block_tags(&mut self, k: usize, blocker_won: bool) {
        use crate::craft::Craft::*;
        let e = &self.eng[k];
        let (b, d, pass, mv, countered, double) =
            (e.blocker, e.defender, e.pass, e.mv, e.countered, e.helper.is_some());
        if self.player(b).craft.any() {
            let de = &self.agents[d];
            let finesse = de.a(Attr::FinesseRush) > de.a(Attr::PowerRush);
            let list: [(crate::craft::Craft, bool); 5] = [
                (Oversets, pass && (mv == Move::Speed || countered)),
                (CatchesPunch, pass && mv == Move::Power),
                (OverToes, !pass && finesse),
                (HighPadBlock, !pass && (double || self.short())),
                (RefitsHands, pass),
            ];
            let late = matches!(self.agents[b].label, "RB" | "FB") && !self.agents[d].pos_is_line();
            if pass && late && self.craft_raw(b, DucksPickup) != 0.0 {
                self.tag(b, DucksPickup, Some(blocker_won));
            }
            for (c, on) in list {
                if on && self.craft_raw(b, c) != 0.0 {
                    self.tag(b, c, Some(blocker_won));
                }
            }
        }
        if self.player(d).craft.any() {
            let list: [(crate::craft::Craft, bool); 6] = [
                (ChestBlocker, !pass),
                (LongArm, pass && mv == Move::Power),
                (Spin, pass && mv == Move::Finesse),
                (NoPlan, pass && countered),
                (RealCounter, pass && countered),
                (HighPadRush, double),
            ];
            let lb = self.agents[d].label == "LB";
            let more: [(crate::craft::Craft, bool); 3] = [
                (CatchesBlocks, lb && !pass),
                (ShockShed, lb && !pass),
                (AGapRip, lb && pass && matches!(self.agents[b].label, "LG" | "RG")),
            ];
            for (c, on) in more {
                if on && self.craft_raw(d, c) != 0.0 {
                    self.tag(d, c, Some(!blocker_won));
                }
            }
            for (c, on) in list {
                if on && self.craft_raw(d, c) != 0.0 {
                    self.tag(d, c, Some(!blocker_won));
                }
            }
        }
    }

    fn block_power(&self, b: usize, mv: Move, pass: bool) -> f64 {
        self.block_base(b, mv, pass) + self.block_gift(b, mv, pass)
    }

    /// Dynamic Links in a block: Big man who moves in pass sets against
    /// speed and in space, Anchor against power, Low center of gravity's
    /// leverage in the run game.
    fn block_gift(&self, b: usize, mv: Move, pass: bool) -> f64 {
        use crate::links::Link;
        if !pass {
            return self.link(b, &[Link::LowCenter, Link::Anchor]);
        }
        match mv {
            Move::Speed => self.link(b, &[Link::BigMover]),
            Move::Power => self.link(b, &[Link::Anchor]),
            Move::Finesse => self.link(b, &[Link::BigMover, Link::Length]),
        }
    }

    fn block_base(&self, b: usize, mv: Move, pass: bool) -> f64 {
        let a = &self.agents[b];
        // His feet and his drive (lineman footwork lane): a share of the
        // block moves from his blocking technique to the rating under it,
        // each read against the typical man at his position and level, so
        // the typical blocker blocks as before and only the spread between
        // men changes (`FEET_*`, `DRIVE_*`).
        let pos = self.player(b).position;
        let dev = |x: Attr| a.a(x) - super::synthetic::typical(self.level, pos, x);
        // How strong he plays: raw strength with his hands, balance and
        // mass, not the bench press alone.
        if !pass {
            // The drive is the legs, the fit and the control the upper body
            // (physical study item 4b). The defender's shed reads the same
            // body (`shed_power`): keep the two alike, or rosters with more
            // body than technique tilt to one side (realism audit item 1).
            let base = 0.45 * a.a(Attr::RunBlocking)
                + 0.14 * a.a(Attr::LowerBody)
                + 0.06 * a.a(Attr::Strength)
                + 0.15 * a.a(Attr::HandUse)
                + 0.1 * a.a(Attr::Balance)
                + 0.1 * a.a(Attr::Acceleration)
                + (a.mass - 300.0) * 0.08
                + a.block_work;
            // On a designed run: a gap scheme's down blocks and doubles,
            // and any run on short yardage, are moved by his leg drive, with
            // his feet on the down block's and the puller's steps; a zone
            // scheme's reach and drive steps are his feet first, with his
            // drive on the combination block. Returns, screens and the
            // blocks after a catch keep the old mix.
            let (feet, drive) = match self.gap_run {
                Some(gap) if gap || self.short() => (DRIVE_GAP_FEET, DRIVE_GAP_LEGS),
                Some(_) => (DRIVE_ZONE_FEET, DRIVE_ZONE_LEGS),
                None => return base,
            };
            let rb = dev(Attr::RunBlocking);
            return base + feet * (dev(Attr::Footwork) - rb) + drive * (dev(Attr::LegDrive) - rb);
        }
        let pb = a.a(Attr::PassBlocking);
        // The set: his kick slide and mirror against speed, his feet staying
        // square under the hands, his base under the bull rush; each share
        // taken from his pass blocking and (against speed and hands) his
        // agility, read against the typical man (`FEET_*`).
        let (pdev, adev, fdev) = (dev(Attr::PassBlocking), dev(Attr::Agility), dev(Attr::Footwork));
        let feet = match mv {
            Move::Speed => FEET_SPEED.0 * (fdev - pdev) + FEET_SPEED.1 * (fdev - adev),
            Move::Finesse => FEET_FINESSE.0 * (fdev - pdev) + FEET_FINESSE.1 * (fdev - adev),
            Move::Power => FEET_POWER * (fdev - pdev),
        };
        // A tackle's reach in the hand fight (minor bug 288, Cain's yes
        // 2026-11-07): a rating point an inch of arm over 34 against speed
        // and hands, so a 32-inch tackle loses a little to them.
        let gp = &self.teams[a.side][a.p];
        let reach = match mv {
            Move::Speed | Move::Finesse if gp.position == crate::positions::Position::OT => {
                // 34 inches in the NFL; the other levels' pivot moves with
                // their typical tackle's arm, so their typical man blocks as
                // before.
                let ot = |l| super::synthetic::typical_body(l, crate::positions::Position::OT).2;
                gp.arm - (34.0 + ot(self.level) - ot(Level::NFL))
            }
            _ => 0.0,
        };
        reach
            + feet
            + match mv {
                // Mirroring the arc: feet, bend and a punch that lands.
                Move::Speed => {
                    0.5 * pb + 0.2 * a.a(Attr::Agility) + 0.15 * a.a(Attr::Flexibility) + 0.15 * a.a(Attr::HandUse)
                }
                // The anchor against the bull rush.
                Move::Power => {
                    0.4 * pb
                        + 0.3 * a.a(Attr::Anchor)
                        + 0.15 * a.a(Attr::LowerBody)
                        + 0.15 * a.a(Attr::Balance)
                        + (a.mass - 300.0) * 0.08
                }
                // Hands against hands, with the upper body behind them.
                Move::Finesse => {
                    0.45 * pb
                        + 0.3 * a.a(Attr::HandUse)
                        + 0.1 * a.a(Attr::Agility)
                        + 0.05 * a.a(Attr::Strength)
                        + 0.1 * a.a(Attr::FootballIq)
                }
            }
    }

    /// The top speed the race up the arc runs at (`ARC_PACE`): the typical
    /// man's at his position and level, as tired as he is (the heavy edges
    /// lane, 2026-12-20).
    /// The pair runs it together at the rep's pace, the blocker's kick as
    /// much as the rusher's feet, and a faster rusher's edge is in the rep
    /// itself (his Speed and Bend in the speed move). At his own top speed a
    /// heavier edge at the same ratings ran it slower and lost a fifth of the
    /// pressures he lost (NFL -0.25 pts a 10 lb, real -0.02), and an edge's
    /// forty bought 9 times the pressures real forties buy at the same draft
    /// slot. As `EDGE_BULL_WALK` reads none. Proposed, not confirmed.
    fn arc_speed(&self, d: usize) -> f64 {
        let g = self.player(d);
        let (_, tw, _) = super::synthetic::typical_body(self.level, g.position);
        let typ = |x: Attr| super::synthetic::typical(self.level, g.position, x);
        let (s, a) = (typ(Attr::Speed), typ(Attr::Acceleration));
        let forty = 5.56 - 0.0124 * (0.75 * s + 0.25 * a) + crate::body::forty_weight(tw);
        let top = crate::body::top_speed(forty, crate::body::sprint_tau(a, tw, 0.0, forty));
        // His own state today (tired, a Burner's gain) on the typical man.
        top * self.agents[d].vmax / g.top_speed()
    }

    /// How well a defender plays off a run block, on the rating scale:
    /// stack (hands and anchor), read, then shed, on the same body the
    /// blocker brings (`block_base`'s run block: 0.14 Lower Body, 0.06
    /// Strength, 0.1 Balance, 0.1 Acceleration), with his technique and read
    /// the other 0.6 as the blocker's are. Realism audit item 1
    /// (2026-11-24): it read 0.4 Block Shedding, 0.2 Hand Use, 0.15 Anchor,
    /// 0.15 Play Recognition and only 0.1 Strength of his body against the
    /// blocker's 0.4, so two men who were each other's equals in body and
    /// in technique were even only on rosters whose bodies and technique
    /// rate alike, as the test leagues' do. A world's college men have more
    /// body than technique (athletes first), so its FBS blockers stood 6.5
    /// points further ahead on the typical block than the test league's
    /// (its NFL clubs' 3.5), which `SHED_EDGE` turned into half the sheds:
    /// 5.71 yards a carry on world seed 321's FBS teams (real 5.12), 5.36
    /// with this; its NFL clubs 4.62 to 4.47 (real 4.50); the test leagues
    /// where they were (NFL 4.48, FBS 4.87). Proposed, not confirmed.
    fn shed_power(&self, d: usize) -> f64 {
        let a = &self.agents[d];
        0.27 * a.a(Attr::BlockShedding)
            + 0.13 * a.a(Attr::HandUse)
            + 0.1 * a.a(Attr::Anchor)
            + 0.1 * a.a(Attr::PlayRecognition)
            + 0.14 * a.a(Attr::LowerBody)
            + 0.06 * a.a(Attr::Strength)
            + 0.1 * a.a(Attr::Balance)
            + 0.1 * a.a(Attr::Acceleration)
            + (a.mass - 280.0) * 0.08
    }

    /// How well a defender holds the point against a double team: anchor,
    /// strength, balance and mass, on the rating scale.
    fn anchor(&self, d: usize) -> f64 {
        let a = &self.agents[d];
        // Anchor holds the double team; Big man who moves splits it.
        use crate::links::Link;
        0.6 * a.a(Attr::Anchor)
            + 0.2 * a.a(Attr::LowerBody)
            + 0.2 * a.a(Attr::Balance)
            + (a.mass - 300.0) * 0.08
            + self.link(d, &[Link::Anchor, Link::BigMover])
            // High pad level (individual practice): washed out by the double team.
            + 0.6 * self.craft(d, crate::craft::Craft::HighPadRush)
    }

    /// One tick of every block. Pass blocks drift toward the quarterback as
    /// the rusher wins ground; run blocks move with whoever is winning.
    pub fn update_blocks(&mut self, qb: Option<usize>, carrier: Option<usize>) {
        let t = self.t;
        if let Some(q) = qb {
            self.pocket = Some(self.agents[q].pos);
        }
        for k in 0..self.eng.len() {
            if self.eng[k].over {
                continue;
            }
            let e = self.eng[k].clone();
            let (b, d) = (e.blocker, e.defender);
            if !self.agents[b].up(t) || !self.agents[d].up(t) {
                self.release(k);
                continue;
            }
            // The block's grind (engine gaps item 1): a tick in it for each
            // man, with the weight on the other side of it (a double team
            // puts both blockers on him).
            let (mb, md) = (self.agents[b].mass, self.agents[d].mass);
            let mh = e.helper.map_or(0.0, |h| self.agents[h].mass);
            self.agents[b].grind += DT;
            self.agents[b].grind_w += DT * (mb + md);
            self.agents[d].grind += DT;
            self.agents[d].grind_w += DT * (md + mb + mh);
            if let Some(h) = e.helper {
                self.agents[h].grind += DT;
                self.agents[h].grind_w += DT * (mh + md);
                // The double team's length, for the line chart only.
                self.eng[k].doubled += DT;
                let id = self.agents[d].id;
                if self.record.is_some() && !self.notes.doubled.contains(&id) {
                    self.notes.doubled.push(id);
                }
            }
            // Edge of the defender in rating points. It reads only ratings,
            // links and habits that hold all play, so it is worked out again
            // only when the blocker, the helper, the move or an edge
            // rusher's arc changes: the same number otherwise (world speed
            // lane).
            let arc = e.pass && matches!(self.agents[d].job, Job::Rush { contain, .. } if contain != 0.0);
            let mut edge = match e.edge_memo {
                Some((mb, mh, mmv, ma, v)) if mb == b && mh == e.helper && mmv == e.mv && ma == arc => v,
                _ => {
                    let mut edge = if e.pass {
                        self.rush_power(d, e.mv) - self.block_power(b, e.mv, true)
                    } else {
                        self.shed_power(d) - self.block_power(b, e.mv, false)
                    };
                    // Flaws and tools in this block (individual practice).
                    edge += self.rush_craft(d, b, e.mv, e.pass, e.countered)
                        - self.block_craft(b, d, e.mv, e.pass, e.countered, e.helper.is_some());
                    if let Some(h) = e.helper {
                        edge -= 0.6 * self.block_craft(h, d, e.mv, e.pass, e.countered, true);
                    }
                    if let Some(h) = e.helper {
                        // A stout man holds the point against two (proposed, not
                        // confirmed: 0.3 of his anchor above 60).
                        edge -= 0.6 * self.block_power(h, e.mv, e.pass) - 20.0 - 0.3 * (self.anchor(d) - 60.0);
                    }
                    if e.pass {
                        self.note_weighed(b, e.mv);
                        if let Some(h) = e.helper {
                            self.note_weighed(h, e.mv);
                        }
                    }
                    self.eng[k].edge_memo = Some((b, e.helper, e.mv, arc, edge));
                    edge
                }
            };
            // A rusher still fooled by a play fake (scheme-fit item 3) plays
            // the block as the run it shows: he holds his ground and gets no
            // nearer the passer until he reads the pass, and his rush starts
            // from wherever the block stands then. The fake ends for him, as
            // for every man in `defend`, once the quarterback throws or
            // leaves the pocket (`qb` is his only while he holds it there).
            let fooled = e.pass && qb.is_some() && self.fake.is_some() && t < self.agents[d].fooled_until;
            // A stalled rush: once a rep, the rusher goes to his counter
            // when his plan says it beats the set better (topic 1).
            if e.pass && !fooled && !e.countered && e.w < -0.2 && t - e.start > 0.8 {
                self.eng[k].countered = true;
                let plan = clamp(
                    0.45 + 0.008 * (self.agents[d].a(Attr::FootballIq) - 60.0)
                        + 0.03 * (self.motor(d) - 10.0)
                        + 0.15
                            * (self.craft_share(d, crate::craft::Craft::NoPlan)
                                + self.craft_share(d, crate::craft::Craft::RealCounter)),
                    0.1,
                    0.9,
                );
                if self.rng.chance(plan) {
                    let (mv, picked) = self.pick_move(b, d);
                    if mv != e.mv {
                        // The edge the pick worked out for it: the same
                        // number, as only draws came between (world speed
                        // lane).
                        let to = picked.unwrap_or_else(|| self.rush_power(d, mv) - self.block_power(b, mv, true))
                            + self.rush_craft(d, b, mv, true, true)
                            - self.block_craft(b, d, mv, true, true, e.helper.is_some());
                        if to > edge {
                            self.eng[k].mv = mv;
                            edge = to;
                            self.notes.rush_moves.push((self.agents[d].id, mv));
                        }
                    }
                }
            }
            // Run defenders must first see the run to fight toward it.
            let reading = !e.pass && t < self.agents[d].read_at;
            let base = if e.pass {
                0.0
            } else if reading {
                -0.12
            } else {
                0.0
            };
            // A fooled rusher plays the block as the run he is shown: neither
            // man drives the other, so the block stands about where it is
            // until he reads the pass (scheme-fit item 3; proposed, not
            // confirmed).
            let mut mu = base
                + if fooled {
                    0.0
                } else if e.pass {
                    0.032
                } else {
                    RUN_EDGE
                } * bend(edge);
            // Re-fits his hands (individual practice): a pass rep that
            // started to go wrong, won back with the hands.
            if e.pass && e.w > 0.3 {
                mu -= 0.032 * 0.5 * self.craft(b, crate::craft::Craft::RefitsHands);
            }
            // The ball already past him: he turns and runs after it, and the
            // blocker can't hang on (that would be holding). On a run that
            // is the runner. On a pass block, once the passer no longer has
            // it to throw, it is the ball on its way, the man who caught it
            // or the passer who took off: a rusher used to stay in his
            // block to the whistle, so edges ended 1.4% of world seed 659's
            // NFL catches and tackles 0.3% (real 4.2% and 1.8%, nflverse
            // 2023-24) and holding was still called after the throw.
            let past = match (e.pass, &self.ball) {
                (true, _) if qb.is_some() => None,
                (true, Ball::Air { to, .. }) => Some(*to),
                _ => carrier.map(|c| self.agents[c].pos),
            };
            if let Some(at) = past
                && ((at.x - self.agents[d].pos.x) * self.goal > 1.5
                    || e.pass && (at.y - self.agents[d].pos.y).abs() > BALL_BESIDE)
                && {
                    let motor = self.motor(d);
                    self.rng.chance(
                        0.18 * clamp(
                            1.0 + 0.04 * (motor - 10.0) - 0.006 * (self.agents[b].a(Attr::HandUse) - 60.0),
                            0.5,
                            1.6,
                        ),
                    )
                }
            {
                self.release(k);
                // The protection is over: its men go and block for the ball.
                if e.pass {
                    for m in [Some(b), e.helper].into_iter().flatten() {
                        self.agents[m].job = Job::Escort;
                    }
                }
                continue;
            }
            // A back in a block in space with the runner through the line
            // and going by to his side: he works off it to pursue.
            if !e.pass
                && !reading
                && let Some(c) = carrier
                && let leave = match self.agents[d].label {
                    "CB" | "NB" | "FS" | "SS" => SPACE_BLOCK_LEAVE,
                    "LB" => LB_LEAVE,
                    // A cover man on a kick unit is in space wherever he
                    // plays: a linebacker works off a block as he does at
                    // scrimmage and every other man as a back does. His
                    // unit's label used to hide it, so the coverage stayed
                    // in its blocks to the whistle while the returner ran
                    // past (kickoff field position lane, 2026-12-10).
                    "ST" => match self.player(d).position {
                        crate::positions::Position::LB => LB_LEAVE,
                        _ => SPACE_BLOCK_LEAVE,
                    },
                    _ => 0.0,
                }
                && leave > 0.0
                && (self.agents[c].pos.x - self.los) * self.goal > 0.0
                && (self.agents[c].pos.y - self.agents[d].pos.y).abs() > SPACE_BLOCK_GAP
                && self.rng.chance(leave)
            {
                self.release(k);
                continue;
            }
            // The runner coming at him: a defender on a block that isn't
            // sealed fights off it to make the play (shed and tackle), the
            // harder the more leverage he has and the more he is beating the
            // man on him (`SHED_EDGE`: the blocker holds him the better the
            // more he wins the block). A second-level man sees him coming
            // from farther and fights harder.
            // A sealed block (stored at exactly -1) is tested first: both
            // tests are pure, and it skips the root (world speed lane).
            let second = (self.agents[d].pos.x - self.los) * self.goal > 1.5;
            if !e.pass
                && !reading
                && let Some(c) = carrier
                && e.w > -1.0
                && self.agents[c].pos.dist(self.agents[d].pos) < if second { SHED_SECOND_RANGE } else { 2.2 }
            {
                let size = if second { SHED_RUNNER } else { SHED_LINE };
                let mut pull = 2.0 * size * (0.5 + e.w).max(SHED_FLOOR);
                if second {
                    pull += 2.0 * SHED_SECOND * (0.5 + e.w).max(0.2);
                }
                mu += pull * (bend(edge) / SHED_EDGE).same_exp();
            }
            if TRACE.load(std::sync::atomic::Ordering::Relaxed) && (t - e.start) < DT * 1.5 {
                println!(
                    "BLOCK {}->{} pass {} mv {:?} edge {:.1} mu {:.2} w {:.2}",
                    self.agents[b].label, self.agents[d].label, e.pass, e.mv, edge, mu, e.w
                );
            }
            let sd = if e.pass { 0.8 } else { 0.6 };
            let w = e.w + mu * DT + sd * DT.sqrt() * gauss(self.rng);
            self.eng[k].w = w;
            let (bw, dw) = if e.pass { (PASS_BLOCK_WORK, PASS_RUSH_WORK) } else { (RUN_BLOCK_WORK, RUN_BLOCK_WORK) };
            self.agents[b].work += DT * bw;
            self.agents[d].work += DT * dw;
            // A beaten blocker may grab him (topic 4).
            if w > 0.75 && !e.grab_checked {
                // One moment of decision when he is first beaten.
                self.eng[k].grab_checked = true;
                let disc = self.trait20(b, Attr::Discipline);
                if self.record.is_some() {
                    let id = self.agents[b].id;
                    if !self.notes.beaten.contains(&id) {
                        self.notes.beaten.push(id);
                    }
                }
                let (bb, dd) = (&self.agents[b], &self.agents[d]);
                let tech = if e.pass { bb.a(Attr::PassBlocking) } else { bb.a(Attr::RunBlocking) };
                // How badly he is beaten, technique and hands against the
                // man's rush and hands: officials call each level to its own
                // standard, so it is read against the man in front of him, not
                // on an absolute scale (it was absolute: holding ran 0.71 a
                // team game in the NFL, 1.49 in FBS and 2.58 in high school,
                // real about 1.26 at each; proposed, not confirmed).
                let rush =
                    if e.pass { dd.a(Attr::PowerRush).max(dd.a(Attr::FinesseRush)) } else { dd.a(Attr::BlockShedding) };
                let beat = 0.5 * (rush + dd.a(Attr::HandUse)) - 0.5 * (tech + bb.a(Attr::HandUse));
                if self.rng.chance(grab_chance(disc, beat, self.grab)) {
                    self.eng[k].held = true;
                    self.eng[k].w = 0.35;
                    // The crew's eye.
                    let eye = if e.pass { HOLD_CALLED_PASS } else { HOLD_CALLED };
                    if self.rng.chance(eye * self.crew.holding * self.mood.flags[self.agents[b].side]) {
                        let id = self.agents[b].id;
                        let at = self.agents[b].pos.x;
                        let side = self.agents[b].side;
                        let kind = grab_kind(self.agents[b].a(Attr::HandUse), self.rng);
                        self.notes.fouls.push(Foul { kind, side, player: id, at });
                    }
                    continue;
                }
            }
            if w >= 1.0 {
                // Shed.
                self.eng[k].shed_at = Some(t);
                // A win counts only while the quarterback still holds the ball.
                if e.pass && t - e.start < 2.5 && qb.is_some() {
                    let id = self.agents[d].id;
                    self.notes.rush_wins.push((id, e.mv, t - e.start));
                }
                // The beaten blocker has lost his feet and his leverage:
                // he can't square the same man up again until he has
                // recovered and is back between him and the quarterback
                // (the edge kept, unless the blocker's recovery wins it
                // back; times proposed, not confirmed).
                if e.pass {
                    let bb = &self.agents[b];
                    let turned = if e.mv == Move::Speed { 0.15 } else { 0.0 };
                    let rec = clamp(
                        0.8 + turned - 0.010 * (bb.a(Attr::Agility) - 60.0) - 0.006 * (bb.a(Attr::PassBlocking) - 60.0),
                        0.35,
                        1.3,
                    );
                    self.agents[b].beat_by = Some(d);
                    self.agents[b].recover_at = t + rec;
                }
                self.release(k);
                // He comes off the block where he won it: running past the
                // man on a speed or finesse move, out of the push on a bull
                // rush (scheme-fit item 22: a finesse win came off at the bull
                // rush's pace).
                let push = match e.mv {
                    Move::Speed | Move::Finesse => 0.6,
                    Move::Power => 0.3,
                };
                let toward =
                    qb.or(carrier).map(|q| (self.agents[q].pos - self.agents[d].pos).norm()).unwrap_or(v2(-1.0, 0.0));
                self.agents[d].vel = toward.scale(push * self.agents[d].vmax * 0.4);
                continue;
            }
            if w <= -1.0 && !e.pass {
                // Driven off the ball or sealed. Now and then he is put on the
                // ground; otherwise the blocker stays on him and keeps him
                // sealed (a won block is sustained, not let go).
                // A pancake: the blocker's finish and strength against the
                // man's balance (proposed, not confirmed).
                let finish = clamp(
                    1.0 + 0.04 * (self.trait20(b, Attr::Physicality) - 10.0)
                        + 0.006 * (self.agents[b].a(Attr::LowerBody) - 60.0)
                        - 0.008 * (self.agents[d].a(Attr::Balance) - 60.0),
                    0.4,
                    1.8,
                );
                if self.rng.chance(0.25 * finish * DT / 0.5) {
                    self.agents[d].down_until = t + 0.6 + 0.6 * self.rng.next();
                    // Put on the ground (engine gaps item 1): the blocker's
                    // drive and his fall.
                    let force = 0.5 * (self.agents[b].mass * self.agents[b].vel_len() + self.agents[d].mass * 2.0);
                    self.injury_check(d, force, PANCAKE_SHARE, Cause::Block);
                    // While he is down the block still holds him (DL12).
                    self.notes.floored.push((d, b));
                    self.release(k);
                    continue;
                }
                self.eng[k].w = -1.0;
            }
            // Where the pair goes.
            let (bp, dp) = (self.agents[b].pos, self.agents[d].pos);
            let target = if e.pass {
                // Once the ball is gone (thrown, or the quarterback out of
                // the pocket) the rush still fights toward where he stood.
                // It drove at the blocker's own spot before: a fixed heading
                // that could carry the pair off the field on a long play.
                qb.map(|q| self.agents[q].pos).or(self.pocket).unwrap_or(bp)
            } else {
                carrier.map(|c| self.agents[c].pos).unwrap_or(dp + v2(-self.goal, 0.0))
            };
            let edge_job = matches!(self.agents[d].job, Job::Rush { contain, .. } if contain != 0.0);
            let honor = if e.pass && edge_job && self.fake.is_some() && qb.is_some() {
                super::scrimmage::BOOT_HONOR
            } else {
                0.0
            };
            let target = target + v2(0.0, if dp.y >= target.y { honor } else { -honor });
            let mut dir = (target - dp).norm();
            let give = if e.pass && !fooled && qb.is_some() {
                SET_BACK * clamp((t - 0.4) / 0.7, 0.0, 1.0) * clamp(1.0 - t / SET_UNTIL, 0.0, 1.0)
            } else {
                0.0
            };
            // The race up the arc (`ARC_PACE`): an edge on a speed or
            // finesse rep runs it with his blocker to his landmark at the
            // passer's depth, behind the passer's shoulder as he wins the
            // rep and carried past him as he loses it. A double team or a
            // bull rush stays in front of him, and a fooled rusher holds.
            let mut arc = None;
            if e.pass
                && !fooled
                && e.mv != Move::Power
                && e.helper.is_none()
                && matches!(self.agents[d].job, Job::Rush { contain, .. } if contain != 0.0)
                && let Some(q) = qb
            {
                let qp = self.agents[q].pos;
                let lose = clamp(-w, 0.0, 1.0);
                let deep = ARC_BEND.0 + (ARC_PAST.0 - ARC_BEND.0) * lose;
                let wide = honor + ARC_BEND.1 + (ARC_PAST.1 - ARC_BEND.1) * lose;
                let side = if dp.y >= qp.y { 1.0 } else { -1.0 };
                let land = v2(qp.x - self.goal * deep, qp.y + side * wide);
                if (dp.x - land.x) * self.goal > 0.3 {
                    dir = (land - dp).norm();
                    arc = Some(ARC_PACE * self.arc_speed(d) + SET_ARC * give);
                }
            }
            // An edge's bull rush (the pass rush weight lane): as he wins it
            // he walks his blocker back on top of the pocket's give, at the
            // share of `EDGE_BULL_WALK` he has won (none at w 0, all of it at
            // w 1), where the arc race carries only a speed or finesse rep.
            // It is won with power, so it reads no top speed. Without it a
            // bull rush won on the edge came at the passer at the inside
            // rush's 0.8 to 1.3 yards a second from 4 to 5 yards wide, so the move a heavier or stronger edge picks more
            // got home far less: 30 points more Power Rush cost an edge 0.82
            // pts of pressures a defense snap, and 42 lb more 1.37 pts (real
            // flat). A double team or a fooled rusher gets none of it.
            let walk = if e.pass
                && !fooled
                && e.mv == Move::Power
                && e.helper.is_none()
                && matches!(self.agents[d].job, Job::Rush { contain, .. } if contain != 0.0)
                && qb.is_some()
            {
                EDGE_BULL_WALK * w.max(0.0)
            } else {
                0.0
            };
            let drive = if let Some(pace) = arc {
                pace
            } else if e.pass {
                // Bull rushes collapse the pocket; speed rushes bend the edge.
                // The set gives ground the same whatever the move (item 22).
                let power = if e.mv == Move::Power { 1.4 } else { 0.7 };
                POCKET_GIVE + POCKET_WON * (w + 1.0) / 2.0 * power + walk
            } else {
                1.6 * w
            };
            let v = if fooled {
                V2::default()
            } else if e.pass {
                // A pass block the blocker is winning holds the man where
                // they met: it never drives him back downfield (engine gaps
                // lane EG5, minor bug 406). Below w -1.77 the drive turned
                // backward: at NFL throws 1.7 linemen a team game stood past
                // the one-yard limit on blocks begun inside it and 0.56 more
                // on a block begun out there, where real pass sets stay
                // behind the line.
                dir.scale(drive.max(0.0)) + if arc.is_none() { v2(-self.goal * give, 0.0) } else { V2::default() }
            } else {
                // The surge fades (`RUN_PUSH`): the push along the field
                // stops, the slide toward the runner goes on.
                let fade = clamp(1.0 - (t - e.start) / RUN_PUSH, 0.0, 1.0);
                let back = (RUN_DRIVE * (w - RUN_EVEN)).min(RUN_WALK);
                let across = if w < 0.0 { (drive * fade).max(-2.0) } else { drive };
                v2(-self.goal * (back * fade).max(-2.0), dir.y * across)
            };
            let lateral = if e.pass && e.mv == Move::Speed { dir.perp().scale(0.0) } else { V2::default() };
            // An RPO's line sits on its blocks inside its limit downfield
            // until the ball is handed off, and after it is pulled (EG5,
            // minor bug 406): a lineman winning his run block stops driving
            // his man at the edge (`hold_edge`), as every RPO line is
            // taught. Driven on, a fifth of RPO throws found a lineman past
            // the limit (real NFL 2.8%, FTN and nflverse 2022-24).
            let mut v = v;
            if let Some(edge) = self.hold_edge
                && !e.pass
                && is_off_line(self.agents[b].label)
                && (bp.x + v.x * DT - edge - self.hold_slip[b]) * self.goal > 0.0
                && v.x * self.goal > 0.0
            {
                v.x = 0.0;
            }
            let mid = (bp + dp).scale(0.5);
            let off = (dp - bp).norm();
            let mid = mid + (v + lateral).scale(DT);
            self.agents[b].pos = mid - off.scale(0.45);
            // A rusher winning a speed or finesse rep works around his
            // blocker's shoulder (scheme-fit item 22); a bull rush goes
            // through the man instead (the drive above).
            if e.pass && !fooled && e.mv != Move::Power && e.helper.is_none() {
                let turned = self.around(bp, target, off, w);
                self.agents[d].pos = self.agents[b].pos + turned.scale(0.9);
            } else {
                self.agents[d].pos = mid + off.scale(0.45);
            }
            self.agents[b].vel = v;
            self.agents[d].vel = v;
            if let Some(h) = e.helper {
                self.agents[h].pos = self.agents[b].pos + v2(0.0, if self.agents[h].pos.y > bp.y { 0.7 } else { -0.7 });
                self.agents[h].vel = v;
            }
        }
    }

    /// Where a speed or finesse rusher stands on his blocker `bp`, as the
    /// unit step from the blocker (scheme-fit item 22): squared up in front
    /// of him while the blocker holds the rep (w at 0 or below), working
    /// round his shoulder as he wins it, at his hip at w 1 / `HIP_TURN` and
    /// past it when he sheds, so a won rep leaves nothing between him and
    /// the passer at `target`. He turns toward the side he stands on, eased
    /// in over `HIP_EASE` seconds. A rep stood wherever the two met, so a
    /// tackle's finesse win was shed in front of his blocker, 5.6 yards from
    /// the passer, against 4.5 for a bull rush that had driven the man back,
    /// and 16% of his finesse wins became pressure against 48% of his bull
    /// rush wins (NFL test league, 300 games).
    fn around(&self, bp: V2, target: V2, off: V2, w: f64) -> V2 {
        let face = (bp - target).norm();
        if face.len() < 0.5 {
            return off;
        }
        let side = if face.x * off.y - face.y * off.x >= 0.0 { face.perp() } else { face.perp().scale(-1.0) };
        let k = HIP_TURN * clamp(w, 0.0, 1.0);
        let want = (face.scale(1.0 - k) + side.scale(k)).norm();
        (off + (want - off).scale((DT / HIP_EASE).min(1.0))).norm()
    }

    /// Whether pass blocker `b` can take on rusher `d` (with the
    /// quarterback at `q`): a man who beat him must first be squared up
    /// from in front again.
    pub fn can_square(&self, b: usize, d: usize, q: V2) -> bool {
        let a = &self.agents[b];
        if a.beat_by != Some(d) {
            return true;
        }
        self.t >= a.recover_at && a.pos.dist(q) + 0.5 < self.agents[d].pos.dist(q)
    }

    /// Whether the blocker has the block as it stands: his man never got off
    /// it and isn't beating him (`w` under 0.6).
    fn block_won(&self, k: usize) -> bool {
        let e = &self.eng[k];
        e.shed_at.is_none() && e.w < 0.6
    }

    /// Writes one man's part of a block to the play's record as he leaves
    /// it: who it was on, whether it was won and how long it had lasted;
    /// `own` is false for the second man of a double team. Every block comes
    /// through here once for each man on it, whatever ended it: only a shed
    /// and the whistle used to write one, so a stalk block the carrier ran
    /// past, a block on a man who went down, a screen blocker's release and
    /// a combination block a man climbed off were on no record.
    fn log_block(&mut self, k: usize, b: usize, own: bool) {
        let won = self.block_won(k);
        let e = &self.eng[k];
        let row = (self.agents[b].id, self.agents[e.defender].id, e.pass, won, self.t - e.start, false);
        if own { self.notes.blocks.push(row) } else { self.notes.help.push(row) }
    }

    /// A low block (`option::cut`) is over as it lands: on the record like
    /// any other, won when it put the man down.
    pub fn log_low_block(&mut self, b: usize, d: usize, down: bool) {
        self.notes.blocks.push((self.agents[b].id, self.agents[d].id, false, down, 0.0, false));
    }

    /// One of the two men on a double team comes off it (a combination
    /// block's climb, help called to a block in trouble): his part goes on
    /// the record and the other man has the block.
    pub fn leave_double(&mut self, k: usize, i: usize) {
        let Some(h) = self.eng[k].helper else { return };
        let own = self.eng[k].blocker == i;
        self.log_block(k, i, own);
        if own {
            self.eng[k].blocker = h;
        }
        self.eng[k].helper = None;
        self.agents[i].engaged = None;
    }

    pub fn release(&mut self, k: usize) {
        let won = self.block_won(k);
        self.block_tags(k, won);
        let (b, h) = (self.eng[k].blocker, self.eng[k].helper);
        self.log_block(k, b, true);
        if let Some(h) = h {
            self.log_block(k, h, false);
        }
        let e = &mut self.eng[k];
        e.over = true;
        let d = e.defender;
        let t = self.t - e.start;
        if let Some(c) = self.notes.chart.as_mut() {
            let who = [(self.agents[b].id, self.agents[b].label), (self.agents[d].id, self.agents[d].label)];
            c.reps.push(super::chart::Rep::of(e, who, self.agents[d].down_until > self.t, t));
        }
        self.agents[b].engaged = None;
        self.agents[d].engaged = None;
        if let Some(h) = h {
            self.agents[h].engaged = None;
        }
    }

    /// End every block still going: the play is over.
    pub fn close_blocks(&mut self) {
        for k in 0..self.eng.len() {
            if !self.eng[k].over {
                self.release(k);
            }
        }
    }

    // ------------------------------------------------------------ ball carrier

    /// The runner picks his path (topic 2): every tick he weighs a fan of
    /// headings by how much ground they gain and how soon defenders he can
    /// see would get there. Vision decides how many he accounts for and how
    /// well; a designed aim point holds until he reaches the line.
    pub fn run_carrier(&mut self, c: usize, aim: Option<V2>) {
        let t = self.t;
        // Read in place, not cloned: nothing changes him before he is
        // steered at the end (world speed lane).
        let me = &self.agents[c];
        let goal = self.goal;
        let vision = me.a(Attr::BallCarrierVision);
        let sight = 7.0 + 0.12 * vision;
        // On a designed run he presses the line at the play's pace, the same
        // for every back, and picks his crease at that pace: the blocks and
        // the box set the run to the line, his speed shows past it (dynasty
        // item 1; was full speed from the handoff).
        // Patient or downhill (tendencies): a patient back presses slower
        // and stays on his press to the line, waiting for the crease (his
        // vision makes it pay); a downhill one presses faster and commits a
        // yard or so behind it (his burst makes that pay).
        let patient = if aim.is_some() { self.lean(c, Tend::Patience) } else { 0.0 };
        let commit = 0.5 + 1.4 * patient.min(0.0);
        // A patient back stops waiting when a free defender is on him.
        let crowded = patient > 0.0
            && self
                .agents
                .iter()
                .any(|d| d.side != me.side && d.up(t) && d.engaged.is_none() && d.pos.dist(me.pos) < 3.0);
        let pressing = self.press > 0.0 && aim.is_some() && (me.pos.x - self.los) * goal < commit && !crowded;
        let press = self.press * (1.0 - 0.25 * patient);
        let speed = if pressing { press.min(me.vmax) } else { me.vmax.max(4.0) };
        // Bounces runs (tendencies): behind the line on a designed run, a
        // bouncer leans off the called hole toward the edge or the cutback;
        // a low one sticks to it. His vision picks which way.
        let behind = aim.is_some() && (me.pos.x - self.los) * goal < 1.0;
        let bounce = if behind { self.lean(c, Tend::Bounce) } else { 0.0 };
        // Contact willingness at the sideline: with a tackler closing, one
        // who avoids contact steps out; one who seeks it turns up.
        let contact = self.lean(c, Tend::Contact);
        // A patient back reads the crease cleanly while he waits.
        let noise = (1.0 - 0.008 * vision).max(0.2) * if pressing { 1.0 - 0.35 * patient } else { 1.0 };
        // The defenders he reckons with, and how free each is: the same
        // for every heading, so worked out once.
        let mut seen: [(V2, f64, f64); 32] = [(V2::default(), 0.0, 0.0); 32];
        let mut n_seen = 0;
        // His eyes as `sees` reads them, the same for every defender: his
        // facing and the half-width of his cone.
        let face_n = me.face.norm();
        let half = {
            let read = if matches!(me.job, Job::Passer) {
                Attr::PocketPresence
            } else if self.carrier() == Some(c) {
                Attr::BallCarrierVision
            } else {
                Attr::PlayRecognition
            };
            1.2 + 0.006 * (me.a(read) - 50.0)
        };
        // The nearest defender he reckons with (`seen` index): his share is
        // summed first when a heading may be dropped (only a bound).
        let (mut nearest, mut near_d) = (usize::MAX, f64::INFINITY);
        for d in self.agents.iter() {
            if d.side == me.side || !d.up(t) {
                continue;
            }
            let dist = d.pos.dist(me.pos);
            if dist > sight + 6.0 {
                continue;
            }
            // Defenders behind him or far away count only if he can see them
            // (`sees`, on the distance already known: past 3 yards nothing is
            // felt, and the cone is only looked at where it decides; the same
            // steps on the same numbers, the arc cosine only near the cone's
            // edge, `acos_lt`).
            if dist > 3.0 && dist > sight * 0.5 {
                let rel = d.pos - me.pos;
                let sees = acos_lt(face_n.dot(v2(rel.x / dist, rel.y / dist)).clamp(-1.0, 1.0), half);
                if !sees {
                    continue;
                }
            }
            // A man on a block counts as part of a free one, as he reads the
            // block: nothing while it is sealed, a quarter on an even block
            // and half once he is all but off it, since only a man beating
            // his blocker can tackle (`tackles`; lane SF3: 0.15 to 0.5 before,
            // so the runner shied from men his blockers had walled off). A
            // pass rusher driven past -1 counts as sealed.
            let engaged = d.engaged.map(|k| self.eng[k].w);
            let reach = match engaged {
                Some(w) => 0.5 * ((w.clamp(-1.0, 1.0) + 1.0) / 2.0),
                None => 1.0,
            };
            if dist < near_d {
                (near_d, nearest) = (dist, n_seen);
            }
            seen[n_seen] = (d.pos, d.vmax, reach);
            n_seen += 1;
        }
        // How crowded a spot is for him: who gets there before he does.
        let crowd = |p: V2, run: f64| {
            let t_me = me.pos.dist(p) / run.max(1.0);
            seen[..n_seen]
                .iter()
                .map(|&(pos, vmax, reach)| {
                    reach * (((t_me - ((pos.dist(p) - 1.0).max(0.0) / vmax + 0.15)) / 0.35).same_exp().min(6.0))
                })
                .sum::<f64>()
        };
        // The hole read (bang, bend or bounce): pressing a designed run he
        // reads the called hole a couple of yards from the line and picks
        // his lane, the hole if it is there, else the cutback or the edge,
        // whichever his eyes find; a bouncer leans off the called hole.
        // He then stays in that lane to the line instead of drifting to
        // wherever the bodies are fewest (outside runs ran at two and a
        // half times the real share; sizes proposed, not confirmed).
        let mut aim = aim;
        if let Some(a) = aim {
            let depth = (self.los - me.pos.x) * goal;
            if self.lane.is_none() && depth < 2.5 && self.press > 0.0 {
                let out = if a.y >= self.mood.snap_y { 1.0 } else { -1.0 };
                let lanes =
                    [(a.y, -0.9), (a.y - BEND_LANE * out, -0.6 * bounce), (a.y + BOUNCE_LANE * out, -0.6 * bounce)];
                let run = speed.max(4.0);
                let read = 0.8 * (1.0 - 0.008 * vision).max(0.2);
                let mut pick = (f64::INFINITY, a.y);
                for (y, lean) in lanes {
                    let y = clamp(y, 1.0, width() - 1.0);
                    let cost = crowd(v2(self.los + 0.5 * goal, y), run) + lean + read * gauss(self.rng);
                    if cost < pick.0 {
                        pick = (cost, y);
                    }
                }
                self.lane = Some(pick.1);
                self.lane_at = self.t;
            }
            if let Some(y) = self.lane {
                aim = Some(v2(a.x, y));
            }
        }
        // Before the read his lane is the called hole.
        let read = self.lane.is_some();
        let lane = aim.map(|a| self.lane.unwrap_or(a.y));
        let bounce = if read { 0.0 } else { bounce };
        // The parts of a heading's score that are the same for every
        // heading, worked out once (the same steps on the same numbers).
        let look = 3.5;
        let vel_len = me.vel.len();
        let t_me = look / speed.max(vel_len * 0.5 + speed * 0.5);
        let field_w = width();
        // Within ten yards of the sideline he reads the angle sooner
        // (six yards and a threat of 0.5 ended 1.6% of NFL plays out
        // of bounds, real 10.7%; fix list S6.2, proposed, not
        // confirmed).
        let near_edge = me.pos.y.min(field_w - me.pos.y) < 10.0;
        let low_half = me.pos.y < mid();
        // Out of bounds when no gain is left: most backs take the
        // sideline rather than a hit for nothing, one who avoids
        // contact sooner, one who seeks it turns up (base proposed,
        // not confirmed: real backs end 4.2% of carries out of
        // bounds, the engine's ended 0.7%).
        // Ahead late (engine gaps item 18) he keeps the clock running: he
        // doesn't step out, and the sideline costs him as a hit would
        // (`STAY_IN`; real NFL designed runs by the side ahead in the last
        // 5:00 ended out of bounds 2.3% of the time, 5.8% in the first three
        // quarters, nflverse 2021-2025).
        let stay = self.clock_run != ClockRun::Normal && me.side == self.carrier_side && self.carrier_side == 0;
        let step = if stay { 0.0 } else { (0.5 - 0.6 * contact).max(0.0) };
        let vel_n = me.vel.norm();
        let pull = aim.map(|a| (1.2 * (1.0 - 0.6 * bounce), (a - me.pos).norm()));
        let heads = headings();
        // Each heading's noise, drawn in heading order as before (nothing
        // else in the loop draws).
        let mut jolt = [0.0; 15];
        for j in jolt.iter_mut() {
            *j = gauss(self.rng);
        }
        let dir_of = |k: usize| v2(goal * heads[k].0, heads[k].1);
        // Heading k's score but its threat, worked out once: the same steps
        // on the same numbers as scoring it whole (world speed lane).
        struct Part {
            /// The spot 3.5 yards out.
            p: V2,
            gain: f64,
            /// The sideline's cost, and with a tackler closing.
            open: f64,
            closing: f64,
            keep: f64,
            lateral: f64,
            off_lane: f64,
            noise: f64,
            pull: Option<f64>,
        }
        let parts: [Part; 15] = std::array::from_fn(|k| {
            let dir = dir_of(k);
            let p = me.pos + dir.scale(look);
            let gain = dir.x * goal;
            let edge = p.y.min(field_w - p.y);
            let open = if edge < 1.0 { 3.0 * (1.0 - edge) } else { 0.0 };
            // A tackler closing (a threat over 0.3) near the sideline.
            let outward = if low_half { -dir.y } else { dir.y };
            let mut closing = open;
            closing -= 10.0 * step * outward.max(0.0);
            closing += 1.5 * contact.max(0.0) * outward.max(0.0);
            let (open, closing) = if stay && edge < 6.0 {
                let keep = STAY_IN * outward.max(0.0) * (1.0 - edge / 6.0);
                (open + keep, closing + keep)
            } else {
                (open, closing)
            };
            let lateral = dir.y.abs() * 0.9 * bounce;
            // In his lane to the line.
            let off_lane = lane.map_or(0.0, |y| 2.0 * ((p.y - y).abs() - 1.5).max(0.0));
            // He commits to a path: changing course costs speed, so the
            // heading he is on gets a bonus once he is moving.
            let keep = if vel_len > 2.0 { 0.9 * dir.dot(vel_n) } else { 0.0 };
            let shake = noise * jolt[k] * 0.6;
            let tug = pull.map(|(m, wanted)| m * dir.dot(wanted));
            Part { p, gain, open, closing, keep, lateral, off_lane, noise: shake, pull: tug }
        });
        // Its score at a threat and a sideline: the same sum in the same
        // order.
        let score_of = |h: &Part, threat: f64, sideline: f64| {
            let mut score = 1.5 * h.gain - 1.1 * threat - sideline + h.keep + h.lateral - h.off_lane + h.noise;
            if let Some(v) = h.pull {
                score += v;
            }
            score
        };
        let sideline = |h: &Part, threat: f64| if near_edge && threat > 0.3 { h.closing } else { h.open };
        // The sideline at its lowest, at any threat.
        let lowest = |h: &Part| if near_edge && h.closing < h.open { h.closing } else { h.open };
        // One defender's share of the threat at spot p: how soon he gets
        // there against the runner.
        let term = |&(pos, vmax, reach): &(V2, f64, f64), p: V2| {
            let td = (pos.dist(p) - 1.0).max(0.0) / vmax + 0.15;
            let lead = t_me - td;
            reach * (lead / 0.35).same_exp().min(6.0)
        };
        let seen = &seen[..n_seen];
        // Would heading k at score v be the pick over the best so far:
        // higher, or as high at a lower index (scored in heading order, the
        // first of equal scores won).
        let wins =
            |v: f64, k: usize, best: (f64, Option<usize>)| v > best.0 || (v == best.0 && best.1.is_some_and(|b| k < b));
        let mut best: (f64, Option<usize>) = (f64::NEG_INFINITY, None);
        // Each heading's cap: its score at threat 0 with the sideline at its
        // lowest. While every reach is 0 or more (a pass block won past
        // -1.86 makes one negative) every threat term is too, so no heading
        // scores above its cap, nor above its score on any of its threat's
        // terms summed in order, nor on any one term alone (each sum only
        // grows).
        let mut caps = [f64::NAN; 15];
        if seen.iter().all(|s| s.2 >= 0.0) {
            for (cap, h) in caps.iter_mut().zip(&parts) {
                *cap = score_of(h, 0.0, lowest(h));
            }
        }
        if caps.iter().any(|x| x.is_nan()) {
            // No caps: every heading scored in heading order, as before.
            for (k, h) in parts.iter().enumerate() {
                let mut threat = 0.0;
                for s in seen {
                    threat += term(s, h.p);
                }
                let score = score_of(h, threat, sideline(h, threat));
                if score > best.0 {
                    best = (score, Some(k));
                }
            }
        } else {
            // Highest cap first. A heading whose cap can't win is never
            // scored, and once the highest cap left can't, none can; one
            // whose score on part of its threat (the nearest defender's
            // share alone, then its terms in order) can't win is dropped.
            // The pick is the same heading as scoring them all (world speed
            // lane).
            loop {
                let (mut k, mut cap) = (usize::MAX, f64::NEG_INFINITY);
                for (j, &cj) in caps.iter().enumerate() {
                    if cj > cap {
                        (k, cap) = (j, cj);
                    }
                }
                if k == usize::MAX || !wins(cap, k, best) {
                    break;
                }
                caps[k] = f64::NEG_INFINITY;
                let h = &parts[k];
                let low = lowest(h);
                // Out: his score at this much of the threat, the sideline at
                // its lowest, can't win (a NaN never drops him).
                let out = |threat: f64| {
                    let most = score_of(h, threat, low);
                    best.1.is_some() && !most.is_nan() && !wins(most, k, best)
                };
                let first_share = seen.get(nearest).map(|s| term(s, h.p));
                if let Some(v) = first_share
                    && out(v)
                {
                    continue;
                }
                let mut threat = 0.0;
                let mut dropped = false;
                for (m, s) in seen.iter().enumerate() {
                    threat += match first_share {
                        Some(v) if m == nearest => v,
                        _ => term(s, h.p),
                    };
                    if out(threat) {
                        dropped = true;
                        break;
                    }
                }
                if !dropped {
                    let score = score_of(h, threat, sideline(h, threat));
                    if wins(score, k, best) {
                        best = (score, Some(k));
                    }
                }
            }
        }
        let dir = best.1.map_or(v2(goal, 0.0), dir_of);
        let top = self.agents[c].vmax * IN_PADS;
        let top = if self.convoy == Some(c) && self.caught > 0.0 { self.convoy_pace(c, dir, top) } else { top };
        self.steer(c, dir.scale(if pressing { speed.min(top) } else { top }));
        let x = self.agents[c].pos.x;
        if (x - self.progress) * goal > 0.0 {
            self.progress = x;
        }
    }

    /// The pace the man a screen went to runs at along `dir`: behind a
    /// blocker who has a free man to block he waits for the block and runs
    /// off it, until somebody free is on him (`CONVOY_*`). He ran at his top
    /// speed whoever was in front of him, past his own blockers: 7 yards a
    /// second two seconds after the catch, real 5 to 6
    /// (`data/real-world/screen_timing.json`).
    fn convoy_pace(&self, c: usize, dir: V2, top: f64) -> f64 {
        let me = &self.agents[c];
        let free = |d: &Agent| d.side != me.side && d.engaged.is_none() && d.up(self.t);
        if self.agents.iter().any(|d| free(d) && d.pos.dist(me.pos) < CONVOY_GO) {
            return top;
        }
        let mut pace = top;
        for b in self.agents.iter() {
            if b.side != me.side || b.id == me.id || b.engaged.is_some() || !b.up(self.t) {
                continue;
            }
            if !matches!(b.job, Job::Escort | Job::RunBlock { .. }) {
                continue;
            }
            let rel = b.pos - me.pos;
            let ahead = rel.dot(dir);
            if !(-1.5..7.0).contains(&ahead) || (rel - dir.scale(ahead)).len() > 5.0 {
                continue;
            }
            // Somebody there for him to block.
            let work = self.agents.iter().any(|d| {
                free(d) && {
                    let to = d.pos - b.pos;
                    to.len() < CONVOY_WORK && to.dot(dir) > -1.0 && b.pos.dist(d.pos) < me.pos.dist(d.pos)
                }
            });
            if work {
                pace = pace.min((b.vel.dot(dir).max(0.0) + CONVOY_CLOSE * (ahead - 1.5)).max(CONVOY_LEAST));
            }
        }
        pace
    }

    /// Keeps the way the man with the ball is running, a tick at a time. A
    /// man who has just got it is expected to turn upfield, as everybody
    /// going to him knows he will.
    fn keep_way(&mut self, carrier: Option<usize>) {
        if let Some(c) = carrier {
            if self.ways_of != Some(c) {
                let pace = self.agents[c].vel.len().max(1.0);
                self.ways = [v2(self.goal * pace, 0.0); WAYS];
            }
            self.ways.rotate_right(1);
            self.ways[0] = self.agents[c].vel;
        }
        self.ways_of = carrier;
    }

    /// How long after the runner changes his way defender `i` sees it, in
    /// seconds (`REACT`).
    pub fn read_lag(&self, i: usize) -> f64 {
        let a = &self.agents[i];
        let read = 0.5 * a.eye() + 0.5 * a.a(Attr::Pursuit);
        clamp(REACT - REACT_READ * (read - 75.0), REACT_MIN, REACT_MAX)
    }

    /// The runner's velocity as defender `i` sees it: his speed now, on the
    /// way he was heading when the defender last read him (`REACT`).
    fn sees_way(&self, i: usize, c: usize) -> V2 {
        let now = self.agents[c].vel;
        let a = &self.agents[i];
        if self.ways_of != Some(c) || a.label == "ST" {
            return now;
        }
        let ticks = self.read_lag(i) / DT;
        let (k, part) = (ticks as usize, ticks.fract());
        let then = self.ways[k].scale(1.0 - part) + self.ways[k + 1].scale(part);
        // Standing still he has no way to read.
        if then.len() <= 0.5 { now } else { then.norm().scale(now.len()) }
    }

    /// Defenders take angles to the ball carrier (topic 2). Smart ones aim
    /// where he is going, the rest chase where he is; lazy ones ease off.
    pub fn pursue(&mut self, i: usize, c: usize) {
        self.pursue_cap(i, c, 1.0, None);
    }

    /// Pursuit at a share of full speed (a safety coming down under control).
    pub fn pursue_cap(&mut self, i: usize, c: usize, cap: f64, floor: Option<f64>) {
        let a = &self.agents[i];
        let cp = self.agents[c].pos;
        let cv = self.agents[c].vel;
        let dist = a.pos.dist(cp);
        // In front of the runner and close, with the runner coming at him,
        // he breaks down and squares up: he shuffles to where the runner
        // will cross his spot and comes forward under control, so the runner
        // has to beat him with a move (topic 2.2). Good tacklers keep more
        // speed doing it. A runner crossing his face or going away from him
        // he races on his angle (below), so the faster man wins it (lane
        // SF9b, `SQUARE_UP`). Tested first: it reads none of the intercept
        // below, which is pure, so that is worked out only when he chases
        // (world speed lane).
        let ahead = (a.pos.x - cp.x) * self.goal;
        if ahead > 0.4
            && ahead < 5.0
            && dist < 6.0
            && cap >= 1.0
            && (cv.len() <= 0.5 || dist <= 0.1 || cv.norm().dot((a.pos - cp).scale(1.0 / dist)) > SQUARE_UP)
        {
            // He mirrors the way he sees the runner going (`REACT`).
            let cv = self.sees_way(i, c);
            // Breaking down is footwork and feel, not the tackle itself
            // (dynasty item 1: tackling now decides only the finish).
            let feet = 0.5 * a.a(Attr::Agility) + 0.3 * a.a(Attr::Tackling) + 0.2 * a.a(Attr::Pursuit);
            if self.record.is_some() && !self.notes.broke_down.contains(&a.id) {
                self.notes.broke_down.push(a.id);
            }
            let fwd = clamp(1.5 + 0.04 * (feet - 50.0), 0.8, 3.5);
            // An alley or gap fit holds his depth: at his floor he squares
            // up there and lets the runner come to him (minor bug 164).
            let fwd = match floor {
                Some(f) if (a.pos.x - f) * self.goal <= 0.0 => 0.0,
                _ => fwd,
            };
            let run_x = (cv.x * self.goal).max(0.5);
            let t_meet = ahead / (run_x + fwd);
            let y_aim = clamp(cp.y + cv.y * t_meet, 0.5, width() - 0.5);
            let me = a.pos;
            // Squared up he shuffles, he doesn't sprint sideways: his
            // shuffle is a share of his top speed by his feet, less against
            // a carrier with a quick cut (lane SF9b, `SHUFFLE`). He used to
            // move sideways at his full top speed, so the carrier could
            // never get round him.
            let r = &self.agents[c];
            let cut = 0.5 * r.a(Attr::Agility) + 0.5 * r.a(Attr::Elusiveness);
            let share = clamp(SHUFFLE + SHUFFLE_FEET * (feet - 60.0) - SHUFFLE_CUT * (cut - 70.0), 0.4, 1.0);
            let shuffle = a.vmax * share;
            let lateral = clamp((y_aim - me.y) * 4.0, -shuffle, shuffle);
            let want = v2(-self.goal * fwd, lateral);
            self.steer(i, want);
            return;
        }
        // Overruns the ball and poor angles (individual practice): his
        // pursuit reads the flaw lower.
        let angles = {
            use crate::craft::Craft;
            0.5 * (self.craft(i, Craft::Overruns) + self.craft(i, Craft::PoorAngles))
        };
        let a = &self.agents[i];
        let iq = 0.5 * a.eye() + 0.5 * a.a(Attr::Pursuit) + angles;
        if self.record.is_some() && !self.notes.chased.contains(&a.id) {
            self.notes.chased.push(a.id);
        }
        // The intercept point: where he can meet the runner at full speed.
        // Smart pursuers take most of that angle, others aim short of it.
        // He runs at where the runner was heading when he last read him, so
        // a cut leaves him on the old angle until he has seen it (`REACT`).
        let cv = self.sees_way(i, c);
        let rel = cp - a.pos;
        // The pace he runs it at over the next second from the speed he has:
        // he used to be read at his top speed from a stand, so he aimed too
        // short of where the runner would be.
        let top = a.vmax * if (a.pos.x - cp.x) * self.goal > 0.0 { PURSUE_PACE } else { IN_PADS };
        let v = a.vel.len().min(top);
        let s = (v + (top - v) * (1.0 - (-a.push / a.tau).same_exp())).max(1.0);
        let (qa, qb, qc) = (cv.dot(cv) - s * s, 2.0 * rel.dot(cv), rel.dot(rel));
        let disc = qb * qb - 4.0 * qa * qc;
        let meet = if qa.abs() > 1e-6 && disc >= 0.0 {
            let r1 = (-qb - disc.sqrt()) / (2.0 * qa);
            let r2 = (-qb + disc.sqrt()) / (2.0 * qa);
            [r1, r2].into_iter().filter(|&r| r > 0.0).fold(f64::INFINITY, f64::min)
        } else {
            f64::INFINITY
        };
        let tt = if meet.is_finite() { meet.min(4.0) } else { dist / s };
        let mut lead = clamp(0.92 + 0.004 * (iq - 60.0), 0.75, 1.05);
        // The last man in front takes a deeper angle so the runner can't
        // get outside or past him (`LAST_MAN_LEAD`).
        if (a.pos.x - cp.x) * self.goal > 3.0 && dist > 4.0 {
            lead = lead.max(LAST_MAN_LEAD + 0.003 * (iq - 50.0));
        }
        let mut target = cp + cv.scale(tt * lead);
        // An alley player keeps his depth: he meets the runner past the line.
        if let Some(f) = floor
            && (target.x - f) * self.goal < 0.0
        {
            target.x = f;
        }
        // A player out of the play with a low motor stops chasing (his
        // motor is read only then; world speed lane).
        let behind = (a.pos.x - cp.x) * self.goal < -4.0 && dist > 8.0;
        let mut effort = 1.0;
        if behind {
            // Fire's effort counts here (coach fire).
            let motor = self.motor(i);
            effort = 0.8 + 0.02 * motor.min(10.0);
        }
        let a = &self.agents[i];
        // Facing the runner up close he breaks down to make the tackle
        // instead of flying past; good tacklers keep more speed.
        let facing = (a.pos.x - cp.x) * self.goal > 0.0;
        if facing && dist < 4.0 {
            let feet = 0.5 * a.a(Attr::Agility) + 0.3 * a.a(Attr::Tackling) + 0.2 * a.a(Attr::Pursuit);
            effort *= clamp(0.55 + 0.004 * feet, 0.6, 0.95);
            if self.record.is_some() && !self.notes.broke_down.contains(&a.id) {
                self.notes.broke_down.push(a.id);
            }
        }
        // Full speed at the moving aim point (go_to would ease into it).
        let me = self.agents[i].pos;
        // In front of the runner he keeps something back to turn with
        // (`PURSUE_PACE`); behind him he sprints.
        let pace = if facing { PURSUE_PACE } else { 1.0 };
        let vm = self.agents[i].vmax * effort * cap * pace;
        let dir = (target - me).norm();
        let dir = if dir.len() < 0.5 { (cp - me).norm() } else { dir };
        self.steer(i, dir.scale(vm));
    }

    /// How far a man who has just caught the ball is on his way to running
    /// with it, `over` seconds of it: 0 as he catches it, 1 from then on, and
    /// for every other carrier.
    fn since_catch(&self, over: f64) -> f64 {
        clamp((self.t - self.caught) / over, 0.0, 1.0)
    }

    /// Tackling (topic 2.2). A free defender in reach tries to tackle: he can
    /// whiff on a move, or wrap up and start a fight where momentum,
    /// strength and help decide how far the runner falls forward.
    pub fn tackles(&mut self, c: usize) {
        let t = self.t;
        // The carrier as the scan reads him: nothing in it moves him (it
        // writes only defenders' last tries), so read once (world speed
        // lane).
        let (c_side, c_pos, c_vel) = (self.agents[c].side, self.agents[c].pos, self.agents[c].vel);
        // In space (past the line, no bodies around) a free man can dive.
        let in_space = (c_pos.x - self.los) * self.goal > 3.0;
        // He has only just caught it: nobody has him lined up yet.
        let fresh = t - self.caught < CATCH_LOOSE;
        // Arm's length standing; a free man can lunge or dive a bit farther
        // at a worse chance (see first_hit).
        let mut new_tacklers = Vec::new();
        for i in 0..self.agents.len() {
            let d = &self.agents[i];
            // His last try is tested first: every test before a draw is
            // pure, so their order changes nothing.
            if d.side == c_side || !d.up(t) || self.fight.contains(&i) || t - d.last_try < TRY_GAP {
                continue;
            }
            let free_reach = if d.engaged.is_none() && in_space { self.open_reach } else { 1.6 };
            // A sure tackler wraps from farther (wrap range and dives).
            let wrap = if free_reach > 1.6 { clamp(0.01 * (d.a(Attr::Tackling) - 60.0), -0.4, 0.4) } else { 0.0 };
            // Length (Dynamic Links): the long arms add tackling reach, about
            // what five tackling points' wrap range gives (`reach_extra`,
            // with a quick edge's close reach between them, summed in the
            // order they always were).
            let (arms, close, length) = self.reach_extra(i);
            let reach = free_reach + wrap + arms + close + length;
            // Closest approach over the last tick, so fast players can't
            // pass through each other between two samples.
            let rel = d.pos - c_pos;
            let rv = (d.vel - c_vel).scale(DT);
            let rv_len = rv.len();
            // Clearly out of reach all tick: his spot is past reach plus the
            // tick's closing by a micro-yard, so the closest approach is too
            // (far past rounding): skipped before the division and the root,
            // as the test below would skip him. Only within 1000 yards: then
            // far is under 1000 too, so either reach is negative (the test
            // below skips every finite closest approach) or reach and the
            // closing are under 1000 and the rounding is under 1e-11, for
            // any input. A spot that isn't finite takes the test below.
            let q = rel.dot(rel);
            let far = reach + rv_len + 1e-6;
            if q < 1e6 && q > far * far {
                continue;
            }
            let back = if rv_len > 1e-6 { clamp(rel.dot(rv) / rv.dot(rv), 0.0, 1.0) } else { 0.0 };
            let dist = (rel - rv.scale(back)).len();
            if dist > reach {
                continue;
            }
            // At the catch he has to get to him first (`CATCH_GRAB`).
            if fresh {
                let closing = ((c_vel - d.vel).dot(rel) / rel.len().max(0.1)).max(0.0);
                if dist > CATCH_GRAB.0 + CATCH_GRAB.1 * closing + wrap + arms + close + length {
                    continue;
                }
            }
            // A blocked defender can reach out with an arm while engaged, but
            // only while he is beating his blocker (lane SF3, scheme-fit item
            // 7): one in a block he isn't winning (w at 0 or below) has to
            // shed it first (`ARM_OUT`).
            let engaged_w = d.engaged.map(|k| self.eng[k].w);
            if let Some(w) = engaged_w
                && (w <= 0.0 || !self.rng.chance(ARM_OUT * w))
            {
                continue;
            }
            if engaged_w.is_some() && dist > reach - 0.55 {
                continue;
            }
            // Contact willingness (tendencies): a free defender who avoids
            // contact sometimes doesn't take on a bigger man coming at him
            // (the corner who won't tackle in run support).
            let bigger = self.agents[c].mass > d.mass + 15.0 && self.agents[c].vel.len() > 4.0;
            if engaged_w.is_none() && bigger {
                let shy = (-self.lean(i, Tend::Contact) - 0.15).max(0.0);
                if shy > 0.0 && self.rng.chance(0.35 * shy) {
                    self.agents[i].last_try = t;
                    continue;
                }
            }
            new_tacklers.push((i, engaged_w.is_some(), (dist - (reach - 0.55)).max(0.0)));
        }
        for (i, arm_only, lunge) in new_tacklers {
            self.agents[i].last_try = t;
            if self.fight.is_empty() {
                let block = match self.agents[i].engaged.map(|k| self.eng[k].w) {
                    None => 0,
                    Some(w) if w <= 0.0 => 1,
                    Some(w) if w <= 0.3 => 2,
                    Some(w) if w <= 0.6 => 3,
                    Some(_) => 4,
                };
                self.first_hit(c, i, arm_only, lunge);
                if self.designed_run && self.agents[c].side == 0 && self.fight.first() == Some(&i) {
                    FIRST_TACKLE_BLOCK[block].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            } else {
                // Help arrives.
                self.fight.push(i);
                self.hit_effects(c, i, 0.5);
            }
            if self.dead || self.carrier() != Some(c) {
                return;
            }
        }
        if !self.fight.is_empty() {
            self.fight_tick(c);
        }
    }

    /// Agent `i`'s tackling reach from his body and his links, as (long
    /// arms, a quick edge's close reach, Length). Real linebackers' arms add
    /// no run tackles (bug 308): theirs show as a surer finish instead
    /// (`body_tackle`). All three read only his player and his level's
    /// typical man, fixed all play, so they are worked out once a play
    /// (world speed lane).
    fn reach_extra(&self, i: usize) -> (f64, f64, f64) {
        let fresh = || {
            let g = self.player(i);
            let arm_reach = if g.position == crate::positions::Position::LB { 0.0 } else { 0.03 };
            (arm_reach * (g.arm - 32.0), self.close_reach(i), 0.05 * g.links.share(&[crate::links::Link::Length]))
        };
        let Some(cell) = self.reach_memo.get(i) else { return fresh() };
        if let Some(v) = cell.get() {
            return v;
        }
        let v = fresh();
        cell.set(Some(v));
        v
    }

    /// E2: a quick edge's long arms reach farther as he closes down the
    /// line, above the typical edge's arm and forty only (yards an inch, at
    /// one forty step of 0.15 s, up to two).
    fn close_reach(&self, i: usize) -> f64 {
        let g = self.player(i);
        if g.position != crate::positions::Position::EDGE {
            return 0.0;
        }
        let (_, tw, ta) = super::synthetic::typical_body(self.level, g.position);
        let typ = |x: Attr| super::synthetic::typical(self.level, g.position, x);
        let t40 =
            5.56 - 0.0124 * (0.75 * typ(Attr::Speed) + 0.25 * typ(Attr::Acceleration)) + crate::body::forty_weight(tw);
        let quick = clamp((t40 - g.forty()) / 0.15, 0.0, 2.0);
        EDGE_CLOSE_REACH * (g.arm - ta).max(0.0) * quick
    }

    /// A tackler's body in his finish, in tackling points over his level's
    /// typical man at his position (L2, C4; bugs 307, 308): real heavier
    /// linebackers and corners miss fewer tackles (-0.53 and -0.57 pts of
    /// misses per 10 lb at the same draft slot), longer-armed linebackers
    /// too (-0.2 pts an inch); safeties' misses are flat by weight.
    fn body_tackle(&self, i: usize) -> f64 {
        use crate::positions::Position as P;
        let g = self.player(i);
        let (_, tw, ta) = super::synthetic::typical_body(self.level, g.position);
        match g.position {
            P::LB => TACKLE_WEIGHT_LB * (g.weight - tw) + TACKLE_ARM_LB * (g.arm - ta),
            P::CB => TACKLE_WEIGHT_CB * (g.weight - tw),
            _ => 0.0,
        }
    }

    fn first_hit(&mut self, c: usize, i: usize, arm_only: bool, lunge: f64) {
        let t = self.t;
        let (r, d) = (self.agents[c].clone(), self.agents[i].clone());
        let closing = (d.vel - r.vel).len();
        let head_on = r.vel.norm().dot((d.pos - r.pos).norm());
        // Whiff: the runner's move against the tackler's technique.
        // Dynamic Links: Sudden makes the first man miss; a Sudden tackler
        // mirrors the cut.
        use crate::links::Link;
        // The make-a-man-miss skill is Elusiveness: real broken tackles
        // don't move with a carrier's weight or 3-cone once talent is known
        // (minor bug 279). Weight still costs him burst, braking and cut,
        // and his agility his cut (`game/roster.rs`). His level's typical
        // man at his position evades as before (it read 0.5 Elusiveness,
        // 0.3 Agility and size_cost from 210 lb), so only the spread within
        // the level changes. His own evade counts whole (backs' yards after
        // contact): minor bug 334 counted 0.45 of his gap from the typical
        // man, sized on `match_check`'s old schedule, on which a team met
        // two opponents, against real backs' broken tackles from one season
        // to the next (r 0.21). Within a season the real ones carry r 0.27
        // between halves of about 120 carries (PFR 2018-25, alternate
        // games); the world's NFL backs carry 0.29 at that size, 0.07 at
        // 0.45 (seed 321's clubs on a round robin).
        let pos = self.player(c).position;
        let typ = |a: Attr| super::synthetic::typical(self.level, pos, a);
        let was = 0.3 * (typ(Attr::Agility) - typ(Attr::Elusiveness))
            - size_cost(super::synthetic::typical_body(self.level, pos).1, 210.0);
        let own = 0.8 * r.a(Attr::Elusiveness) + 0.2 * r.a(Attr::Speed);
        // Flaws and tools (individual practice), each its points on its
        // rating's share: the jump cut on a linebacker filling in the
        // backfield; diving at ankles and poor angles in the open field.
        use crate::craft::Craft;
        let behind = (r.pos.x - self.los) * self.goal < 0.5;
        let cut = if behind && d.label == "LB" { 0.8 * self.craft_at(c, Craft::JumpCut) } else { 0.0 };
        let open = if r.vel.len() > 5.0 {
            0.6 * self.craft_at(i, Craft::AnkleDiver) + 0.2 * self.craft_at(i, Craft::PoorAngles)
        } else {
            0.0
        };
        let fresh = if t - self.caught < FRESH_CATCH { FRESH_CATCH_MOVE } else { 0.0 };
        let evade = own + was + self.link(c, &[Link::Sudden]) + cut - fresh;
        let tackle = 0.6 * d.a(Attr::Tackling)
            + 0.2 * d.a(Attr::Agility)
            + 0.2 * d.a(Attr::Pursuit)
            + self.link(i, &[Link::Sudden])
            + self.body_tackle(i)
            + open;
        // Out of control when arriving too fast, behind when chasing.
        let angle = if head_on > 0.5 {
            -0.3
        } else if head_on < -0.3 {
            0.3
        } else {
            0.0
        };
        let fast = if closing > 9.0 { 0.25 } else { 0.0 };
        let space = if r.vel.len() > 5.0 { 0.25 } else { -0.2 };
        let arm = if arm_only { 1.5 } else { 0.0 };
        let dive = 2.0 * lunge;
        // The big hit against the sure tackle, and the strip against the
        // wrap (tendencies): a man throwing his body or punching at the
        // ball misses more often, a sure tackler less. Scaled straight on
        // the miss chance, so the league average stays where it was.
        let style = (1.0 + 0.7 * self.lean(i, Tend::BigHit) + 0.25 * self.lean(i, Tend::Strip)).max(0.2);
        let miss = if self.agents[0].label == "KR" { MISS.1 } else { MISS.0 };
        let logit = miss + (evade - tackle) / 50.0 + angle + fast + space + arm + dive;
        let p_miss = (style / (1.0 + (-logit).same_exp())).min(0.95);
        if TRACE.load(std::sync::atomic::Ordering::Relaxed) {
            println!(
                "HIT t={:.1} {} at ({:.1},{:.1}) evade {:.0} tackle {:.0} head_on {:.2} closing {:.1} lunge {:.2} arm {} p_miss {:.2}",
                t, d.label, r.pos.x, r.pos.y, evade, tackle, head_on, closing, lunge, arm_only, p_miss
            );
        }
        if self.rng.chance(p_miss) {
            // A dive at his legs from the side or behind gets a hand on him
            // as it misses: first contact as the charting keeps it (PFR's
            // yards before contact, charted by SIS, run to the first touch,
            // a broken tackle's included). A head-on miss is his move, and
            // nobody touched him. Only the book reads it.
            let legs = head_on < 0.3;
            if legs && self.notes.touched.is_none() {
                self.notes.touched = Some(r.pos.x);
            }
            self.notes.missed.push((d.id, r.id));
            self.agents[i].down_until = t + 0.4 + 0.6 * self.rng.next();
            // A dive at his legs from the side or behind can still trip
            // him up or knock him off stride.
            // Balance keeps him on stride.
            // Low center of gravity keeps him up through it.
            let bal = r.a(Attr::Balance) + self.link(c, &[Link::LowCenter]);
            let trip = if legs { 0.72 } else { 0.88 } + clamp(0.002 * (bal - 60.0), -0.08, 0.08);
            self.agents[c].vel = self.agents[c].vel.scale(trip.min(0.96));
            return;
        }
        if self.notes.first_contact.is_none() {
            self.notes.first_contact = Some(self.agents[c].pos.x);
            self.front_diag(c, i);
        }
        if self.notes.touched.is_none() {
            self.notes.touched = self.notes.first_contact;
        }
        // A blocked man's arm usually only grabs at a runner going full
        // speed: it slows him, but he runs through it.
        // His balance against the tackler's will to finish the hit.
        // Low center of gravity and Battering ram run through the arm.
        // The stiff arm (individual practice) breaks an arm tackle in the
        // open field: its points on his balance here.
        let gift = if r.vel.len() > 4.0 {
            self.link(c, &[Link::LowCenter, Link::BatteringRam])
                + if arm_only { self.craft_at(c, crate::craft::Craft::StiffArm) } else { 0.0 }
        } else {
            self.link(c, &[Link::LowCenter])
        };
        let through = 0.6
            * clamp(1.0 + 0.008 * (r.a(Attr::Balance) + gift - 60.0), 0.75, 1.25)
            * clamp(1.0 - 0.025 * (self.trait20(i, Attr::Physicality) - 10.0), 0.8, 1.2);
        if arm_only && r.vel.len() > 3.0 && self.rng.chance(through.min(0.9)) {
            // He runs through the arm: a lesser collision for both (engine
            // gaps item 1).
            let force = ARM_FORCE * self.hit_force(i, c, 1.0);
            let carrier = (1.0 + 0.4 * self.lean(c, Tend::Contact)).max(0.2) * CARRIER_SHARE;
            self.injury_check(c, force, carrier, Cause::Tackled);
            self.injury_check(i, force, TACKLER_SHARE, Cause::Tackling);
            self.agents[c].vel = self.agents[c].vel.scale(0.6);
            return;
        }
        self.fight.push(i);
        self.fight_since = t;
        self.hit_effects(c, i, 1.0);
    }

    /// Contact: momentum exchange, fumble and injury checks.
    fn hit_effects(&mut self, c: usize, i: usize, share: f64) {
        // A big hitter puts more into it (tendencies), and fire puts more
        // in (coach fire: his power and effort).
        let force = self.hit_force(i, c, share);
        let (r, d) = (self.agents[c].clone(), self.agents[i].clone());
        // Momentum along the runner's line: m*v of both.
        let along = if r.vel.len() > 0.1 { r.vel.norm() } else { v2(self.goal, 0.0) };
        let pr = r.mass * r.vel.dot(along);
        let pd = d.mass * d.vel.dot(along);
        let v = (pr + pd * share) / (r.mass + d.mass * share);
        self.agents[c].vel = along.scale(v.max(-1.0));
        // They go on together. The tackler kept the speed he came in with,
        // so when the runner went down in the same instant `tackled` counted
        // his weight a second time and stopped a quarter of all runners dead
        // where they were hit (first downs, 2026-12-31).
        self.agents[i].vel = self.agents[c].vel;
        // The pile's way, across the field too: a ball knocked loose goes
        // with it.
        let pile = (r.vel.scale(r.mass) + d.vel.scale(d.mass * share)).scale(1.0 / (r.mass + d.mass * share));
        self.contact_force = self.contact_force.max(force);
        self.note_hit(i, c, force);
        // Ball security against the hit (topic 2): the hitter's strength
        // and tackling against his level's typical man at his position,
        // the carrier's ball security against his level's typical starting
        // back's (engine gaps item 7; it was read against the hitter's
        // typical man). Carries it loose (individual practice): in a
        // crowd, his ball security reads the flaw lower.
        let crowd = (0..self.agents.len())
            .filter(|&k| self.agents[k].side != r.side && self.agents[k].pos.dist(r.pos) < 2.0)
            .count()
            >= 2;
        let loose = if crowd { self.craft_at(c, crate::craft::Craft::CarriesLoose) } else { 0.0 };
        let carry = r.a(Attr::BallSecurity) + loose;
        let hit = d.a(Attr::Strength) * 0.5 + d.a(Attr::Tackling) * 0.5;
        let hpos = self.player(i).position;
        let hit_typ = {
            let typ = |a: Attr| super::synthetic::typical(self.level, hpos, a);
            0.5 * typ(Attr::Strength) + 0.5 * typ(Attr::Tackling)
        };
        // The hit's force is read against the level's typical hit, and a
        // catch he hasn't tucked away yet comes out more easily.
        let carry_typ =
            super::synthetic::typical_starter(self.level, crate::positions::Position::RB, Attr::BallSecurity);
        let rain = self.cond.wet_times(1.35) * (1.0 + 0.3 * self.cond.cold_unused);
        // Going for the strip (tendencies): the punch-out.
        let strip = (1.0 + 1.15 * self.lean(i, Tend::Strip)).max(0.1);
        // Both men in the hit can be hurt (engine gaps item 1), before the
        // ball can come out: a hit that forces a fumble hurts as often as
        // one that doesn't. A runner who seeks contact takes more of it; a
        // man joining the tackle hits him on his share of it.
        let carrier = share * (1.0 + 0.4 * self.lean(c, Tend::Contact)).max(0.2) * CARRIER_SHARE;
        self.injury_check(c, force, carrier, Cause::Tackled);
        self.injury_check(i, force, TACKLER_SHARE, Cause::Tackling);
        let term = clamp(1.0 + FUMBLE_BS * (carry_typ - carry) + FUMBLE_HIT * (hit - hit_typ), 0.25, 2.5);
        let force_term = (force / (FUMBLE_FORCE * hit_scale(self.level, false))).same_powf(1.5);
        let tuck = if self.t - self.caught < FRESH_CATCH { FRESH_CATCH_FUMBLE } else { 1.0 };
        let p = FUMBLE_BASE * force_term * term * rain * strip * tuck;
        if self.notes.fumbled.is_none() && self.rng.chance(p) {
            self.notes.forced_fumble = Some(d.id);
            self.fumble_going(c, FumbleHow::Hit, pile);
            return;
        }
        // Battering ram wears a defense down: the man who takes him on
        // feels it on the next snaps.
        let ram = self.link(c, &[crate::links::Link::BatteringRam]);
        self.agents[i].work += 2.0 * ram * share;
    }

    /// How hard defender `i` hits man `c`: both men's momentum, a big
    /// hitter's lean (on his share of a gang tackle) and his fire's power.
    pub fn hit_force(&self, i: usize, c: usize, share: f64) -> f64 {
        let (r, d) = (&self.agents[c], &self.agents[i]);
        (r.mass * r.vel.len() + d.mass * d.vel.len())
            * HIT_FORCE
            * (1.0 + 0.2 * share * self.lean(i, Tend::BigHit))
            * (1.0 + FIRE_HIT * d.power)
    }

    /// A hit on a man (coach fire): the play keeps its hardest, for the
    /// big hit and the spark.
    pub fn note_hit(&mut self, hitter: usize, hit: usize, force: f64) {
        if self.notes.fire.hardest.is_none_or(|h| force > h.2) {
            self.notes.fire.hardest = Some((self.agents[hitter].id, self.agents[hit].id, force));
        }
    }

    /// A personal foul on a hit (coach fire, item 4): targeting where the
    /// level's rule has it, unnecessary roughness at the NFL; thrown out
    /// when the rule ejects for it, or the hit was flagrant. `high` is the
    /// share of such hits that are high and led with the helmet;
    /// `defenseless`, the man hit was (a receiver at the catch, a sliding
    /// quarterback): the league's dearer fine.
    pub fn hit_foul(&mut self, d: usize, at: f64, high: f64, defenseless: bool) {
        use super::rules::Targeting;
        let rule = self.targeting;
        let (id, side) = (self.agents[d].id, self.agents[d].side);
        let helmet = self.rng.chance(high);
        let flagrant = self.rng.chance(FLAGRANT * self.temper(d));
        let (kind, out) = match rule {
            Targeting::Eject if helmet => (FoulKind::Targeting, true),
            Targeting::Foul if helmet => (FoulKind::Targeting, flagrant),
            _ => (FoulKind::UnnecessaryRoughness, flagrant),
        };
        self.notes.fouls.push(Foul { kind, side, player: id, at });
        if defenseless && !self.notes.fire.defenseless.contains(&id) {
            self.notes.fire.defenseless.push(id);
        }
        if out && !self.notes.fire.ejected.contains(&id) {
            self.notes.fire.ejected.push(id);
        }
    }

    /// His temper on a hit (coach fire, item 4): his hidden temperament and
    /// the heat the day's talks put in him, 1 for a typical man.
    pub fn temper(&self, i: usize) -> f64 {
        let t = self.player(i).traits.temperament;
        (1.0 + 0.04 * (10.0 - t)).max(0.4) * (1.0 + self.agents[i].heat).max(0.3)
    }

    fn fight_tick(&mut self, c: usize) {
        let t = self.t;
        // Taking hits wears a runner down.
        self.agents[c].work += DT * 30.0;
        let r = self.agents[c].clone();
        // Dynamic Links: Low center of gravity stays up through contact
        // (five balance points); Battering ram's mass at speed keeps the
        // legs going (five strength points).
        use crate::links::Link;
        let low = self.link(c, &[Link::LowCenter]);
        let ram = self.link(c, &[Link::BatteringRam]);
        // Runs too upright (individual practice): at first contact his leg
        // drive reads the flaw lower.
        let upright = if t - self.fight_since < 0.5 { self.craft_at(c, crate::craft::Craft::Upright) } else { 0.0 };
        // Pad level and leg drive keep him going; balance keeps him up.
        let pos = self.player(c).position;
        let level = self.level;
        let typ = |a: Attr| super::synthetic::typical(level, pos, a);
        let skill = |lower: f64, legs: f64, balance: f64, elusive: f64| {
            0.003 * (lower - 60.0) + 0.005 * (legs - 60.0) + 0.003 * (balance - 60.0) + 0.002 * (elusive - 60.0)
        };
        // His skill over his level's typical man at his position counts
        // `CARRIER_FIGHT` times (backs' yards after contact), and both men's
        // technique is read on the pros' scale (`pro_gap`).
        let typical = skill(typ(Attr::LowerBody), typ(Attr::LegDrive), typ(Attr::Balance), typ(Attr::Elusiveness));
        let his = 0.003 * low
            + 0.003 * ram
            + skill(r.a(Attr::LowerBody), r.a(Attr::LegDrive) + upright, r.a(Attr::Balance), r.a(Attr::Elusiveness));
        let resist = 1.0
            + typical
            + 0.005 * pro_gap(level, pos, Attr::LegDrive)
            + 0.002 * pro_gap(level, pos, Attr::Elusiveness)
            + CARRIER_FIGHT * (his - typical)
            + 0.006 * (self.trait20(c, Attr::Competitiveness) - 10.0)
            + 0.15 * self.lean(c, Tend::Contact)
            + (r.mass - 215.0) / 300.0;
        let mut hazard = 0.0;
        let mut hold = 0.0;
        if self.record.is_some() {
            for &i in &self.fight {
                let id = self.agents[i].id;
                if !self.notes.fought.contains(&id) {
                    self.notes.fought.push(id);
                }
            }
        }
        for &i in &self.fight {
            let d = &self.agents[i];
            // The thumper (Battering ram on defense): five tackling points.
            let f = 1.0
                + 0.03
                    * (d.a(Attr::Tackling)
                        + pro_gap(level, self.player(i).position, Attr::Tackling)
                        + self.link(i, &[Link::BatteringRam])
                        - 60.0)
                + 0.012 * (d.a(Attr::LowerBody) - 60.0)
                + 0.01 * (self.trait20(i, Attr::Competitiveness) - 10.0)
                - 0.12 * self.lean(i, Tend::Strip)
                + (d.mass - 215.0) / 300.0;
            hazard += 3.1 * f.max(0.3);
            hold += d.mass * f.max(0.3);
        }
        hazard /= resist.max(0.4);
        // The grip comes on (`WRAP_TIME`), sooner on a man who has just
        // caught it and isn't running yet (`UPFIELD_TIME`).
        let legs = self.since_catch(UPFIELD_TIME);
        if legs > 0.0 {
            let on = clamp((t - self.fight_since + 0.05) / (WRAP_TIME * legs), 0.0, 1.0);
            hazard *= (1.0 - legs) + legs * WRAP_GRIP * on;
        }
        let n = self.fight.len();
        // One man alone may lose his grip: a broken tackle.
        if n == 1 && t - self.fight_since > 0.15 {
            let i = self.fight[0];
            let d = &self.agents[i];
            let tk = 0.6 * d.a(Attr::Tackling)
                + 0.4 * d.whole()
                + (d.mass - 215.0) * 0.08
                + self.link(i, &[Link::BatteringRam, Link::Length]);
            // His own break-tackle score counts whole (see `first_hit`).
            let rb = 0.5 * r.whole()
                + 0.5 * r.a(Attr::Elusiveness)
                + (r.mass - 215.0) * 0.08
                + self.link(c, &[Link::BatteringRam, Link::LowCenter]);
            let p_break = BREAK_GRIP * (1.0 + (rb - tk) / 60.0).max(0.05);
            if self.rng.chance(p_break) {
                if TRACE.load(std::sync::atomic::Ordering::Relaxed) {
                    println!("BREAK t={t:.1} from {} p {p_break:.3}", d.label);
                }
                let id = d.id;
                self.notes.missed.push((id, r.id));
                self.agents[i].down_until = t + 0.5;
                self.fight.clear();
                return;
            }
        }
        if self.rng.chance(1.0 - (-hazard * DT).same_exp()) {
            if self.reach(c) {
                return;
            }
            self.tackled(c);
            return;
        }
        // The pile moves: legs churning against the weight on him (2.2
        // before minor bug 164: a lineman's stop gained 0.8 yards, real 2.5;
        // proposed, not confirmed).
        let drive = (r.mass * (3.0 + 0.03 * (r.a(Attr::LowerBody) - 60.0)) - 0.35 * hold) / (r.mass + 0.6 * hold);
        let v = self.agents[c].vel.x * self.goal;
        let nv = ((1.0 - PILE_TAKES) * v + PILE_TAKES * drive * 2.0).clamp(-1.5, 4.0);
        self.agents[c].vel = v2(nv * self.goal, self.agents[c].vel.y * 0.5);
        for &i in &self.fight.clone() {
            let p = self.agents[c].pos;
            self.agents[i].pos = p + (self.agents[i].pos - p).norm().scale(0.7);
            self.agents[i].vel = self.agents[c].vel;
        }
    }

    /// Reaching the ball out as he goes down (tendencies): short of the line
    /// to gain or the goal line with a tackler on him, a reacher stretches
    /// the ball for it. It gets there if the line is within his arm, and the
    /// ball is out in front of him, away from his body: a hit can knock it
    /// loose (Calvin Johnson at Seattle, 2015). His ball security against
    /// the tackler decides how often. Returns true when it came loose.
    fn reach(&mut self, c: usize) -> bool {
        if self.goal < 0.0 || self.agents[c].side != 0 {
            return false;
        }
        let x = self.agents[c].pos.x;
        let lines = [self.mood.line, Some(goal())];
        let Some(line) = lines
            .into_iter()
            .flatten()
            .filter(|&l| l > x)
            .fold(None, |m: Option<f64>, l| Some(m.map_or(l, |m| m.min(l))))
        else {
            return false;
        };
        let short = line - x;
        if !(0.05..1.6).contains(&short) {
            return false;
        }
        let lean = self.lean(c, Tend::Reach);
        let p = clamp(0.25 + 0.55 * lean, 0.0, 0.97);
        if !self.rng.chance(p) {
            return false;
        }
        let arm = 0.75 + 0.03 * (self.player(c).arm - 32.0);
        let gets = short <= arm;
        let i = self.fight.first().copied().unwrap_or(c);
        let carry = self.agents[c].a(Attr::BallSecurity);
        let hit = self.agents[i].a(Attr::Strength) * 0.5 + self.agents[i].a(Attr::Tackling) * 0.5;
        // Read as a tackle's (`hit_effects`): his ball security against his
        // level's typical starting back's, the hitter's against his typical
        // man (engine gaps item 7).
        let term = {
            use crate::positions::Position as P;
            let hp = self.player(i).position;
            let typ = |p: P, a: Attr| super::synthetic::typical(self.level, p, a);
            let hit_typ = 0.5 * typ(hp, Attr::Strength) + 0.5 * typ(hp, Attr::Tackling);
            let carry_typ = super::synthetic::typical_starter(self.level, P::RB, Attr::BallSecurity);
            clamp(1.0 + FUMBLE_BS * (carry_typ - carry) + FUMBLE_HIT * (hit - hit_typ), 0.3, 2.5)
        };
        let loose = self.rng.chance(0.035 * term);
        self.notes.tend.reach = Some((self.agents[c].id, gets && !loose, loose));
        if loose {
            self.progress = self.progress.max(x);
            self.notes.forced_fumble = Some(self.agents[i].id);
            self.agents[c].pos.x = x + arm.min(short + 0.3);
            self.fumble(c, FumbleHow::Reach);
            return true;
        }
        if gets {
            self.agents[c].pos.x = line + 0.05;
        }
        false
    }

    /// `FALL_NEAR` and `FIGHT_LEN` for a tackle by one man (debug counts,
    /// only with `TACKLE_DIAG`: pure reads).
    fn fall_diag(&self, c: usize) {
        use std::sync::atomic::Ordering::Relaxed;
        if !TACKLE_DIAG.load(Relaxed) || self.fight.len() != 1 || self.agents[c].side != 0 {
            return;
        }
        let run = self.designed_run;
        let catch = !run && self.caught > 0.0;
        if !run && !catch {
            return;
        }
        let t = self.t;
        let (cp, cv) = (self.agents[c].pos, self.agents[c].vel);
        let (mut free, mut held) = (f64::INFINITY, f64::INFINITY);
        for (i, d) in self.agents.iter().enumerate() {
            if d.side == 0 || !d.up(t) || self.fight.contains(&i) {
                continue;
            }
            let rel = d.pos - cp;
            let rv = (d.vel - cv).scale(FALL_LOOK);
            let back = if rv.len() > 1e-6 { clamp(-rel.dot(rv) / rv.dot(rv), 0.0, 1.0) } else { 0.0 };
            let dist = (rel + rv.scale(back)).len();
            if d.engaged.is_some() {
                held = held.min(dist);
            } else {
                free = free.min(dist);
            }
        }
        let bin = |x: f64| FALL_BINS.iter().position(|&e| x < e).unwrap_or(FALL_BINS.len());
        let k = if run { 0 } else { 2 };
        FALL_NEAR[k][bin(free)].fetch_add(1, Relaxed);
        FALL_NEAR[k + 1][bin(held)].fetch_add(1, Relaxed);
        let held_for = t - self.fight_since;
        let b = [0.1, 0.2, 0.3, 0.5, 0.8].iter().position(|&e| held_for < e).unwrap_or(5);
        FIGHT_LEN[(!run) as usize][b].fetch_add(1, Relaxed);
    }

    /// `PILE_WHO`, `PILE_MASK` and `PILE_N` for a tackle (debug counts, only
    /// with `TACKLE_DIAG`: pure reads), once the spot is known.
    fn pile_diag(&self, c: usize) {
        use crate::positions::Position as P;
        use std::sync::atomic::Ordering::Relaxed;
        if !TACKLE_DIAG.load(Relaxed) || self.agents[c].side != 0 || self.fight.is_empty() {
            return;
        }
        let run = self.designed_run;
        if !run && self.caught <= 0.0 {
            return;
        }
        let t = self.t;
        let bin = if run {
            let y = (self.progress - self.los) * self.goal;
            [0.0, 3.0, 6.0, 10.0, 20.0].iter().position(|&e| y < e).unwrap_or(5)
        } else {
            let s = t - self.caught;
            [0.3, 0.7, 1.2, 2.0, 3.5].iter().position(|&e| s < e).unwrap_or(5)
        };
        let kind = (!run) as usize;
        PILE_N[kind][bin][(self.fight.len() > 1) as usize].fetch_add(1, Relaxed);
        if self.fight.len() != 1 {
            return;
        }
        let (cp, cv) = (self.agents[c].pos, self.agents[c].vel);
        let mut best: [Option<(f64, usize)>; PILE_RULES] = [None; PILE_RULES];
        let mut put = |k: usize, score: f64, i: usize| {
            if best[k].is_none_or(|b| score < b.0) {
                best[k] = Some((score, i));
            }
        };
        for (i, d) in self.agents.iter().enumerate() {
            if d.side == 0 || self.fight.contains(&i) {
                continue;
            }
            let since = t - d.last_try;
            let missed = self.notes.missed.iter().any(|m| m.0 == d.id);
            if since < 1.0 && !missed && d.engaged.is_some() {
                if since < 0.5 {
                    put(0, since, i);
                }
                put(1, since, i);
            }
            if since < 0.5 && missed {
                put(2, since, i);
            }
            if !d.up(t) {
                continue;
            }
            let rel = d.pos - cp;
            let now = rel.len();
            if let Some(e) = d.engaged {
                if now < 1.2 {
                    put(3, now, i);
                }
                if now < 1.6 {
                    put(4, now, i);
                    if self.eng[e].w > 0.0 {
                        put(5, now, i);
                    }
                }
            } else {
                for (k, look) in [(6, 0.3), (7, 0.5)] {
                    let rv = (d.vel - cv).scale(look);
                    let back = if rv.len() > 1e-6 { clamp(-rel.dot(rv) / rv.dot(rv), 0.0, 1.0) } else { 0.0 };
                    let dist = (rel + rv.scale(back)).len();
                    if dist < 1.2 {
                        put(k, dist, i);
                    }
                }
            }
        }
        let mut mask = 0usize;
        for (k, b) in best.iter().enumerate() {
            if let Some((_, i)) = b {
                mask |= 1 << k;
                let q = match self.player(*i).position {
                    P::EDGE => 0,
                    P::DT => 1,
                    P::LB => 2,
                    P::CB => 3,
                    P::S => 4,
                    _ => 5,
                };
                PILE_WHO[kind][bin][k][q].fetch_add(1, Relaxed);
            }
        }
        PILE_MASK[kind][bin][mask].fetch_add(1, Relaxed);
    }

    /// `FRONT_AT_CONTACT` for a designed run's first contact by defender `i`
    /// (debug counts, only with `TACKLE_DIAG`: pure reads).
    fn front_diag(&self, c: usize, i: usize) {
        use crate::positions::Position as P;
        use std::sync::atomic::Ordering::Relaxed;
        if !TACKLE_DIAG.load(Relaxed) || !self.designed_run || self.agents[c].side != 0 {
            return;
        }
        let t = self.t;
        let cp = self.agents[c].pos;
        let depth = (cp.x - self.los) * self.goal;
        let db = [0.0, 2.0, 4.0, 7.0].iter().position(|&e| depth < e).unwrap_or(4);
        let by = match self.player(i).position {
            P::EDGE | P::DT => 0,
            P::LB => 1,
            P::CB | P::S => 2,
            _ => return,
        };
        for (k, d) in self.agents.iter().enumerate() {
            if d.side == 0 || k == i {
                continue;
            }
            let q = match self.player(k).position {
                P::EDGE => 0,
                P::DT => 1,
                P::LB => 2,
                _ => continue,
            };
            let state = if !d.up(t) {
                0
            } else if let Some(e) = d.engaged {
                match self.player(self.eng[e].blocker).position {
                    P::OT | P::IOL => 1,
                    P::TE => 2,
                    _ => 3,
                }
            } else {
                let rel = d.pos - cp;
                let far = [2.0, 4.0, 7.0].iter().position(|&e| rel.len() < e).unwrap_or(3);
                4 + far + if rel.x * self.goal > 0.5 { 0 } else { 4 }
            };
            FRONT_AT_CONTACT[q][db][by][state].fetch_add(1, Relaxed);
        }
    }

    /// The block that sprang the run (developer's loop DL12), each tick of
    /// a designed run once the men have moved. Every defender the carrier
    /// goes by is weighed once, at the tick the carrier draws level with
    /// him: if a blocker still had him then (a block going on, or a man he
    /// put on the ground who is still down) and he was within
    /// `SPRING_REACH` of the carrier, that block kept a man in the lane off
    /// him. The run's springer is the last such block he needed, the one
    /// farthest downfield (the nearer man when two are passed together): a
    /// tackle's reach block at the hole on a 12-yard run, a receiver's on
    /// the corner who stood in the lane on a 40-yard one. The man nearest
    /// the lane at any time would name the hole's block on nearly every
    /// run, since the line's men are always near the runner as he goes
    /// through. A run he made on his own (a cutback away from every block,
    /// tackles broken) names nobody. A new carrier (a pitch, a lateral)
    /// starts over. Pure reads: nothing moves and nothing is drawn, so
    /// every snap ends where it did.
    pub fn spring_watch(&mut self) {
        if !self.designed_run || self.carrier_side != 0 {
            return;
        }
        let Some(c) = self.carrier() else { return };
        if self.agents[c].side != 0 {
            return;
        }
        if self.notes.spring_by != Some(c) {
            self.notes.spring_by = Some(c);
            self.notes.passed.clear();
            self.notes.spring = None;
        }
        let t = self.t;
        let cp = self.agents[c].pos;
        let past = (cp.x - self.los) * self.goal;
        for d in 0..self.agents.len() {
            if self.agents[d].side == 0 || self.notes.passed.contains(&d) {
                continue;
            }
            if (self.agents[d].pos.x - cp.x) * self.goal > 0.0 {
                continue;
            }
            self.notes.passed.push(d);
            let held = match self.agents[d].engaged.map(|k| &self.eng[k]) {
                Some(e) if e.defender == d && !e.over => Some(e.blocker),
                _ if !self.agents[d].up(t) => self.notes.floored.iter().rev().find(|f| f.0 == d).map(|f| f.1),
                _ => None,
            };
            let Some(b) = held else { continue };
            let gap = self.agents[d].pos.dist(cp);
            if gap > SPRING_REACH {
                continue;
            }
            if self.notes.spring.is_none_or(|s| past > s.1 || (past == s.1 && gap < s.2)) {
                self.notes.spring = Some((self.agents[b].id, past, gap));
            }
        }
    }

    /// The pile (realism audit item 3, the front seven's share): a runner
    /// brought down by one man falls into the blocks around him, and the
    /// nearest defender in one of them is in on the tackle the way a
    /// scorer writes it, the second name of "(A, B)". He has to be the
    /// blocked man of a run block or of a block on a return (a pass rusher
    /// is busy with the passer), not sealed or driven out of it, and the
    /// fall has to bring the runner within a standing man's reach of him
    /// (`HELPER_REACH`). He still can't stop the runner from his block (lane
    /// SF3): this is the credit for a tackle another man made. Only the
    /// book changes. Nothing here moves a man or draws from the play's
    /// random stream, so every snap ends where it did. Only in a book
    /// with a line for a helper (`rules::helper_form`).
    fn pile_credit(&mut self, c: usize, fall: V2) {
        if self.notes.tacklers.len() != 1 || !super::rules::helper_form(self.level) {
            return;
        }
        let t = self.t;
        let side = self.agents[c].side;
        let cp = self.agents[c].pos;
        let mut best: Option<(f64, usize)> = None;
        for (i, d) in self.agents.iter().enumerate() {
            if d.side == side || !d.up(t) || self.fight.contains(&i) {
                continue;
            }
            let Some(e) = d.engaged.map(|k| &self.eng[k]) else { continue };
            if e.defender != i || e.pass || e.w <= -1.0 {
                continue;
            }
            // His closest approach as the runner falls and he moves on.
            let rel = d.pos - cp;
            let rv = d.vel.scale(0.3) - fall;
            let back = if rv.len() > 1e-6 { clamp(-rel.dot(rv) / rv.dot(rv), 0.0, 1.0) } else { 0.0 };
            let dist = (rel + rv.scale(back)).len();
            if dist < HELPER_REACH && best.is_none_or(|b| dist < b.0) {
                best = Some((dist, i));
            }
        }
        if let Some((_, i)) = best {
            let id = self.agents[i].id;
            self.notes.tacklers.push(id);
            self.notes.helped = true;
        }
    }

    pub fn tackled(&mut self, c: usize) {
        self.fall_diag(c);
        // The tackle goes in the book as scorers keep it: the first man and
        // the first to help him, never a third (realism audit item 3; the
        // NCAA's and the NFL's count credit two men at most). It named every
        // man in the pile, three or more on 7% of FBS tackles, so a team's
        // tackles ran 69.0 a game on world seed 321's FBS teams, real 65.9.
        // A man who only got there as the runner went down made no tackle
        // (`JOINED`).
        let made = |k: usize, i: usize| k == 0 || self.t - self.agents[i].last_try >= JOINED;
        let men = self.fight.iter().enumerate().filter(|&(k, &i)| made(k, i));
        self.notes.tacklers = men.take(TACKLE_CREDIT).map(|(_, &i)| self.agents[i].id).collect();
        self.notes.helped = false;
        let x = self.agents[c].pos.x;
        if (x - self.progress) * self.goal > 0.0 {
            self.progress = x;
        }
        // Taken down, the pile goes where its weight is going: he falls
        // about 0.3 of a second of it, up to a yard and a half (a quarter
        // second before minor bug 164).
        let mut mv = self.agents[c].vel.scale(self.agents[c].mass);
        let mut mass = self.agents[c].mass;
        for &i in &self.fight {
            mv = mv + self.agents[i].vel.scale(self.agents[i].mass);
            mass += self.agents[i].mass;
        }
        // Hit as he catches it he goes down where he is (`UPFIELD_TIME`).
        let up = self.since_catch(UPFIELD_TIME);
        let fall = mv.scale(FALL_TIME * up / mass);
        let fall = if fall.len() > 1.5 { fall.norm().scale(1.5) } else { fall };
        self.pile_credit(c, fall);
        // The pile where he goes down (engine gaps item 1).
        self.pile_checks(c, mass, mv.len() / mass);
        // Falling forward: going down with his weight going forward, the
        // ball lands ahead of his hips, by the fall and the reach of his
        // body, up to most of a yard more (the spot was his hips: backs
        // gained 1.2 yards a carry after contact, real 2.0, PFR 2021-25;
        // proposed, not confirmed; 0.9 of a yard, then 1.05 with minor bug
        // 164, where a lineman's stop gained 0.8 yards against 2.5 real).
        // Driven back, the spot is where he got.
        let fwd = fall.x * self.goal;
        if fwd > 0.0 {
            let body = FALL_REACH * up * (fwd / 0.6).min(1.0);
            let spot = x + (fwd + body) * self.goal;
            if (spot - self.progress) * self.goal > 0.0 {
                self.progress = spot;
            }
        }
        self.pile_diag(c);
        // Face masks and late hits ride on the tackle. Unnecessary roughness
        // stands for every 15-yard personal foul after the whistle (late hits,
        // hits on a defenceless man, horse collars, taunting): real NFL 0.308
        // flagged a team game with them on scrimmage plays, face masks 0.134
        // (nflverse 2021-25, EG5); FBS about 0.40 and 0.19 (cfbfastR 2023-24,
        // FBS against FBS). The NFL's men hold up more (`hit_restraint`).
        // Sized against Claude's 2023 reading before (0.47 and 0.18;
        // proposed, not confirmed).
        if let Some(&i) = self.fight.first() {
            // A face mask is technique (discipline); the late hit after
            // the whistle is temper (hidden temperament).
            let disc = self.trait20(i, Attr::Discipline);
            let technique = (1.6 - disc / 12.0).max(0.2) * 0.6;
            let temper = (1.6 - self.player(i).traits.temperament / 12.0).max(0.2)
                * 0.6
                * (1.0 + 0.6 * self.lean(i, Tend::BigHit)).max(0.2)
                * (1.0 + self.agents[i].heat).max(0.3);
            let (id, side) = (self.agents[i].id, self.agents[i].side);
            let held = super::fouls::hit_restraint(self.fouls);
            if self.rng.chance(FACE_MASK * self.crew.personal * technique * held * self.mood.flags[side]) {
                self.notes.fouls.push(Foul { kind: FoulKind::FaceMask, side, player: id, at: x });
            } else if self.rng.chance(LATE_HIT * self.crew.personal * temper * held * self.mood.flags[side]) {
                // Some lead with the crown of the helmet: targeting where
                // the level's rule has it (coach fire, item 4).
                self.hit_foul(i, x, HIGH_ON_TACKLE, false);
            }
        }
        self.dead = true;
        self.ball = Ball::Dead(v2(self.progress, self.agents[c].pos.y));
        // Taken down at the sideline, he lands out of bounds if the fall
        // crosses the line (the clock stops; proposed, not confirmed).
        let y = self.agents[c].pos.y + fall.y;
        if y <= 0.0 || y >= width() {
            self.out_of_bounds = true;
        } else {
            // Caught within eight yards of the sideline, the tackler often
            // drives him out rather than take him down in bounds, surely
            // inside three and a half yards, more when the pile is going
            // that way (fix list S6.2: with the wider step-out above, NFL
            // plays out of bounds 1.6% to 5.3%, real 10.7%; completions
            // 4.2% to 13.9%, real 20.7%. Minor bug 141: six yards left
            // completions at 16.2%, eight puts them at 19%; proposed, not
            // confirmed).
            let edge = y.min(width() - y);
            if edge < PUSH_OUT {
                let out = if y < mid() { -1.0 } else { 1.0 };
                let push = if fall.len() > 0.05 { (fall.y * out / fall.len()).max(0.0) } else { 0.0 };
                let chance = ((PUSH_OUT - edge) / 4.5).min(1.0) * (0.5 + 0.5 * push);
                if self.rng.chance(chance) {
                    self.out_of_bounds = true;
                }
            }
        }
    }

    /// The ball is out (engine gaps item 4): loose on the ground, popping
    /// off the hit with some of his speed, until someone falls on it or
    /// picks it up, or it goes out of bounds (`loose_tick`). A man taken
    /// down as it came out is on the ground with his tacklers. Only the
    /// play's first fumble is kept (`Notes::fumble`).
    pub fn fumble(&mut self, c: usize, how: FumbleHow) {
        let v = self.agents[c].vel;
        self.fumble_going(c, how, v);
    }

    /// `fumble`, the ball going off with the pile's way `v`.
    pub fn fumble_going(&mut self, c: usize, how: FumbleHow, v: V2) {
        let t = self.t;
        let (p, side, id) = (self.agents[c].pos, self.agents[c].side, self.agents[c].id);
        if self.notes.fumble.is_none() {
            self.notes.fumbled = Some(id);
            self.notes.fumble = Some(FumbleNote { how, ..Default::default() });
        }
        let ang = self.rng.range(-std::f64::consts::PI, std::f64::consts::PI);
        let pop = self.rng.range(LOOSE_POP.0, LOOSE_POP.1);
        let vel = v + v2(ang.same_cos(), ang.same_sin()).scale(pop);
        let bounce = t + self.rng.range(0.2, 0.5);
        // The men in the tackle go down with it and find the ball late; a
        // man who just lost it finds it a beat late, a passer sacked as it
        // came out as he lands on it, and he stays down under the man who
        // sacked him (`LOOSE_FIND_SACKED`, `SACKED_DOWN`).
        let sacked = matches!(how, FumbleHow::Sack | FumbleHow::Throw);
        self.agents[c].last_try = t - 0.4 + if sacked { LOOSE_FIND_SACKED } else { LOOSE_FIND };
        if matches!(how, FumbleHow::Hit | FumbleHow::Reach | FumbleHow::Sack | FumbleHow::Throw) {
            let (lo, hi) = if sacked { SACKED_DOWN } else { (0.4, 0.9) };
            let fall = t + self.rng.range(lo, hi);
            self.agents[c].down_until = self.agents[c].down_until.max(fall);
            for k in 0..self.fight.len() {
                let i = self.fight[k];
                let fall = t + self.rng.range(0.3, 0.9);
                self.agents[i].down_until = self.agents[i].down_until.max(fall);
                self.agents[i].last_try = t - 0.4 + LOOSE_FIND_DOWN;
            }
        }
        self.fight.clear();
        self.loose =
            Some(Loose { vel, at: p, side, by: c, how, since: t, bounce, touched: side, rec: None, out: None });
        self.ball = Ball::Loose(p);
    }

    /// A muffed punt: the ball off the returner's hands, going `vel` along
    /// the ground, loose under the kick's rules until someone falls on it
    /// or picks it up, or it goes out of bounds (`loose_tick`). Nobody goes
    /// down with it; he knows it is out and is after it a beat later,
    /// `find` seconds on (`kicking::MUFF_FIND`).
    pub fn muff(&mut self, c: usize, vel: V2, find: f64) {
        let t = self.t;
        let (p, side, id) = (self.agents[c].pos, self.agents[c].side, self.agents[c].id);
        self.notes.fumbled = Some(id);
        self.notes.fumble = Some(FumbleNote { how: FumbleHow::Muff, ..Default::default() });
        let bounce = t + self.rng.range(0.2, 0.5);
        self.agents[c].last_try = t - 0.4 + find;
        self.fight.clear();
        self.loose = Some(Loose {
            vel,
            at: p,
            side,
            by: c,
            how: FumbleHow::Muff,
            since: t,
            bounce,
            touched: side,
            rec: None,
            out: None,
        });
        self.ball = Ball::Loose(p);
    }

    /// A loose ball, each tick (engine gaps item 4): it rolls, slowing on
    /// the grass, and bounces off its points; blocks go on away from it;
    /// everyone who has seen it goes for it, and the men who get there try
    /// for it (`loose_grab`). The players move here.
    pub fn loose_tick(&mut self) {
        let t = self.t;
        let (Some(mut l), Ball::Loose(b)) = (self.loose, self.ball) else { return };
        let b = b + l.vel.scale(DT);
        l.vel = l.vel.scale((-LOOSE_DRAG * DT).same_exp());
        if t >= l.bounce {
            if l.vel.len() > 1.0 {
                let turn = self.rng.range(-1.4, 1.4);
                let (s, co) = turn.same_sin_cos();
                let keep = self.rng.range(0.55, 0.95);
                l.vel = v2(l.vel.x * co - l.vel.y * s, l.vel.x * s + l.vel.y * co).scale(keep);
            }
            l.bounce = t + self.rng.range(0.25, 0.55);
        }
        // Over the sideline or an end line: dead, out of bounds.
        if b.y <= 0.0 || b.y >= width() || b.x >= end_line() || b.x <= back_line() {
            let spot = v2(b.x.clamp(back_line(), end_line()), b.y.clamp(0.0, width()));
            l.out = Some(spot);
            self.loose = Some(l);
            self.ball = Ball::Dead(spot);
            self.dead = true;
            self.out_of_bounds = true;
            if let Some(f) = self.notes.fumble.as_mut() {
                f.out = true;
            }
            return;
        }
        self.ball = Ball::Loose(b);
        self.loose = Some(l);
        // Blocks go on where they are; a man in one next to the ball leaves
        // it for the ball.
        self.update_blocks(None, None);
        for k in 0..self.eng.len() {
            let e = &self.eng[k];
            if !e.over
                && (self.agents[e.blocker].pos.dist(b) < LOOSE_BLOCK
                    || self.agents[e.defender].pos.dist(b) < LOOSE_BLOCK)
            {
                self.release(k);
            }
        }
        for i in 0..self.agents.len() {
            let a = &self.agents[i];
            if !a.up(t) || a.engaged.is_some() || t < l.since + self.loose_react(i, b, l.by) {
                continue;
            }
            // To where it will be when he gets there.
            let lead = (a.pos.dist(b) / a.vmax.max(1.0)).min(0.8);
            let aim = b + l.vel.scale(lead);
            self.go_to(i, aim, 1.0);
        }
        self.advance();
        self.loose_grab();
    }

    /// How long after the ball came out he goes for it (engine gaps item
    /// 4): a beat for an alert man, more when it is out of his sight; the
    /// men on top of it at once.
    fn loose_react(&self, i: usize, b: V2, by: usize) -> f64 {
        let a = &self.agents[i];
        // The man who lost it knows it is out.
        let seen = i == by || self.loose_seen(i, b);
        if seen && a.pos.dist(b) < LOOSE_FEET {
            return 0.0;
        }
        let pos = self.player(i).position;
        let typ = |x: Attr| super::synthetic::typical_starter(self.level, pos, x);
        let sense = 0.5 * (a.a(Attr::Anticipation) + a.a(Attr::PlayRecognition));
        let typ_sense = 0.5 * (typ(Attr::Anticipation) + typ(Attr::PlayRecognition));
        LOOSE_REACT * clamp(1.0 - 0.012 * (sense - typ_sense), 0.6, 1.5) + if seen { 0.0 } else { LOOSE_BLIND }
    }

    /// Does he see the loose ball where it is (engine gaps item 22 of
    /// 2026-12-08)? A man in a block has his eyes on his man, and a blocker
    /// out of one on the man he is going to block, or upfield with nobody
    /// to block: a pass blocker's feet go backward in his set while he
    /// faces the rush, so a ball behind him is out of his sight wherever he
    /// is moving. Everyone else sees where he faces. Real linemen come up
    /// with 21% of strip sacks and 0.8% of fumbled snaps (nflverse 2021-25
    /// with the players table); the engine's, which saw a ball behind them
    /// as they set, 32% and 29%, now 24% and 18%.
    fn loose_seen(&self, i: usize, b: V2) -> bool {
        let a = &self.agents[i];
        let man = match (a.engaged.and_then(|k| self.eng.get(k)), &a.job) {
            (Some(e), _) => Some(if e.defender == i { e.blocker } else { e.defender }),
            (None, Job::PassBlock { target } | Job::RunBlock { target, .. }) => *target,
            _ => return self.in_cone(i, b),
        };
        let eyes = match man {
            Some(o) if self.agents[o].pos.dist(a.pos) > 0.1 => self.agents[o].pos - a.pos,
            _ => v2(if a.side == 0 { self.goal } else { -self.goal }, 0.0),
        };
        self.in_view(i, eyes, b)
    }

    /// The men at a loose ball try for it, nearest first (engine gaps item
    /// 4). In traffic, or off the ground, a man falls on it; with nobody of
    /// the other side around he picks it up on the run, as coaches teach.
    /// One he can't hold squirts away, still loose.
    fn loose_grab(&mut self) {
        let t = self.t;
        let (Some(mut l), Ball::Loose(b)) = (self.loose, self.ball) else { return };
        let n = self.agents.len().min(MAX_AGENTS);
        let (reach, dive, ground) = (0.8, 1.8, 0.8);
        let mut near = [(0.0f64, 0usize); MAX_AGENTS];
        let mut m = 0;
        for i in 0..n {
            let a = &self.agents[i];
            let d = a.pos.dist(b);
            let up = a.up(t);
            if matches!(a.job, Job::Out) || d > if up { dive } else { ground } || t - a.last_try < 0.4 {
                continue;
            }
            // Only a man who knows it is out goes for it, even at his feet
            // (engine gaps item 22 of 2026-12-08): one with his back to it
            // falls on it only once he has turned to it.
            if t < l.since + self.loose_react(i, b, l.by) {
                continue;
            }
            near[m] = (d, i);
            m += 1;
        }
        if m == 0 {
            // Too long on the ground (a pile nobody has come up from): the
            // nearest man has it.
            if t - l.since > 3.0
                && let Some(i) = (0..n)
                    .filter(|&i| !matches!(self.agents[i].job, Job::Out))
                    .min_by(|&x, &y| self.agents[x].pos.dist(b).same_cmp(&self.agents[y].pos.dist(b)))
            {
                self.loose_won(i, b, false);
            }
            return;
        }
        near[..m].sort_by(|x, y| x.0.same_cmp(&y.0));
        let speed = l.vel.len();
        for &(d, i) in &near[..m] {
            let side = self.agents[i].side;
            let up = self.agents[i].up(t);
            // Traffic: the other side on top of it (`LOOSE_ROOM`), or where
            // a man who falls on it is down, about as near it as he is
            // (`LOOSE_RACE`).
            let room = if self.down_on_fall { d + LOOSE_RACE } else { LOOSE_ROOM };
            let traffic = (0..n).any(|j| {
                let o = &self.agents[j];
                if o.side == side || matches!(o.job, Job::Out) {
                    return false;
                }
                o.pos.dist(b) < if o.up(t) { room } else { 1.0 }
            });
            // The fumbling side falls on it to keep it, as coaches teach
            // (real, 2.7% of its recoveries go anywhere); a quarterback
            // going on with his play picks up his own snap. A muffed punt
            // is still a kick: the kicking team falls on it, since it may
            // not advance it, and the receiving team picks it up and goes
            // when nobody signaled for a fair catch (real, 48% of its
            // recoveries run on; nflverse 2021-25).
            let own = side == l.side;
            let may = if l.how == FumbleHow::Muff {
                own && !self.fumble_rule.signaled
            } else {
                !own || self.resume == Some(i)
            };
            // With nobody of the other side on it, a man on his feet runs
            // on to it to pick it up rather than diving at it.
            if up && d > reach && !traffic && speed < 6.0 && may {
                continue;
            }
            let scoop = up && d <= reach && !traffic && speed < 6.0 && may;
            self.agents[i].last_try = t;
            let p = if scoop {
                self.scoop_chance(i, speed)
            } else {
                let lunge = if d <= reach { 1.0 } else { 1.0 - 0.45 * (d - reach) / (dive - reach).max(0.1) };
                LOOSE_FALL * (1.0 - speed / 10.0).max(0.3) * lunge
            };
            if !self.rng.chance(p) {
                // He got a hand on it and it got away from him.
                l.touched = side;
                let ang = self.rng.range(-std::f64::consts::PI, std::f64::consts::PI);
                let kick = self.rng.range(1.5, 4.0);
                l.vel = l.vel.scale(0.4) + v2(ang.same_cos(), ang.same_sin()).scale(kick);
                if scoop {
                    self.agents[i].vel = self.agents[i].vel.scale(0.5);
                } else {
                    let fall = t + self.rng.range(0.6, 1.0);
                    self.agents[i].down_until = self.agents[i].down_until.max(fall);
                }
                self.loose = Some(l);
                continue;
            }
            // He has it. On the ground in a pile, the other side may come
            // out from under it with the ball: strength and the will to win
            // it, against his.
            let mut w = i;
            if !scoop {
                let other = (0..n)
                    .filter(|&j| self.agents[j].side != side && self.agents[j].pos.dist(b) < 1.2)
                    .min_by(|&x, &y| self.agents[x].pos.dist(b).same_cmp(&self.agents[y].pos.dist(b)));
                if let Some(o) = other {
                    let grip = |k: usize| {
                        let a = &self.agents[k];
                        0.5 * a.a(Attr::Strength) + 0.5 * self.trait20(k, Attr::Competitiveness) * 5.0
                    };
                    let rip = LOOSE_RIP * clamp(1.0 + 0.02 * (grip(o) - grip(i)), 0.3, 2.0);
                    if self.rng.chance(rip) {
                        w = o;
                    }
                }
                let fall = t + self.rng.range(0.6, 1.0);
                self.agents[i].down_until = self.agents[i].down_until.max(fall);
            }
            self.loose_won(w, b, scoop && w == i);
            return;
        }
    }

    /// His chance to pick up a loose ball on the run (engine gaps item 4):
    /// his hands and feet against his level's typical starter at his
    /// position, less as it bounces faster.
    fn scoop_chance(&self, i: usize, speed: f64) -> f64 {
        let a = &self.agents[i];
        let pos = self.player(i).position;
        let typ = |x: Attr| super::synthetic::typical_starter(self.level, pos, x);
        let own = 0.6 * a.a(Attr::Catching) + 0.4 * a.a(Attr::Agility);
        let norm = 0.6 * typ(Attr::Catching) + 0.4 * typ(Attr::Agility);
        clamp(LOOSE_SCOOP + 0.01 * (own - norm), 0.15, 0.95) * (1.0 - speed / 8.0).max(0.2)
    }

    /// He came up with the loose ball (engine gaps item 4). It is dead
    /// where he has it when he is down (on the ground in college and high
    /// school, touched by an opponent in the NFL) or the rules say so:
    /// only the fumbler may advance his own team's fumble on some plays (a
    /// teammate's is dead, back at the spot of the fumble if he got it
    /// ahead of it), and a high school try ends when the defense has it.
    /// Otherwise he runs with it. A quarterback who picks up his own
    /// fumbled snap behind the line goes on with the play.
    fn loose_won(&mut self, w: usize, b: V2, on_feet: bool) {
        let t = self.t;
        let Some(mut l) = self.loose else { return };
        let side = self.agents[w].side;
        if !on_feet {
            // He is on it.
            self.agents[w].pos = b;
        }
        l.rec = Some((w, b));
        self.loose = Some(l);
        self.notes.recovered = Some((side, self.agents[w].id));
        let own = side == l.side;
        // A muffed snap is a backward pass: anyone may advance it.
        let barred = own && w != l.by && l.how != FumbleHow::Snap && self.fumble_rule.fumbler_only;
        // A muffed punt is dead where the kicking team has it, and where
        // the receiving team has it after a fair-catch signal.
        let ended =
            !own && self.fumble_rule.defense_ends || l.how == FumbleHow::Muff && (!own || self.fumble_rule.signaled);
        let touched =
            (0..self.agents.len()).any(|j| self.agents[j].side != side && self.agents[j].pos.dist(b) < LOOSE_TOUCH);
        // His own side's ball on the ground: he covers it up and stays
        // down (real, 2.7% of the offense's recoveries go anywhere).
        let down = !on_feet && (self.down_on_fall || touched || own);
        if barred || ended || down {
            let fwd = if l.side == 0 { 1.0 } else { -1.0 };
            let x = if barred && (b.x - l.at.x) * fwd > 0.0 { l.at.x } else { b.x };
            self.dead = true;
            self.ball = Ball::Dead(v2(x, b.y));
            self.progress = x;
            self.carrier_side = side;
            return;
        }
        if !on_feet {
            // Untouched on the ground in the NFL: he gets up with it.
            self.agents[w].down_until = t + LOOSE_GETUP;
        }
        self.ball = Ball::Held(w);
        self.carrier_side = side;
        self.goal = if side == 0 { 1.0 } else { -1.0 };
        self.progress = self.agents[w].pos.x;
        self.fight.clear();
        if self.resume == Some(w) && on_feet && l.how == FumbleHow::Snap && b.x < self.los {
            return;
        }
        self.resume = None;
        for k in 0..self.agents.len() {
            if matches!(self.agents[k].job, Job::Out) {
                continue;
            }
            self.agents[k].job = if k == w {
                Job::Carrier
            } else if self.agents[k].side == side {
                Job::Escort
            } else {
                Job::Pursue
            };
        }
    }

    /// How a play with a loose ball ended (engine gaps item 4), in the
    /// sim's frame: who has it where, or the score. A ball out of bounds
    /// between the goal lines is the fumbling team's (the CFL: the team's
    /// that touched it last), back at the spot of the fumble when it went
    /// forward and the book says so; behind a goal line it is a touchback
    /// when the other side put it there and a safety when its own did. A
    /// man who recovers the other side's fumble inside his own 5 and is
    /// carried into his end zone keeps it where he got it (the momentum
    /// rule). A muffed punt is still the kick: the kicking team's impetus
    /// put it over the goal line, so out of the end zone or downed there it
    /// is a touchback, and out of bounds in the field it is the receiving
    /// team's where it went out. None without a fumble.
    pub fn loose_end(&self) -> Option<LooseEnd> {
        let l = self.loose?;
        let g = goal();
        let book = self.fumble_rule.book;
        // The side whose play sent the ball where it is.
        let impetus = if l.how == FumbleHow::Muff { 1 - l.side } else { l.side };
        if let Some(o) = l.out {
            let side = if book.last_touch { l.touched } else { l.side };
            if o.x >= g {
                return Some(if impetus == 0 { LooseEnd::Touchback(1) } else { LooseEnd::Safety(1) });
            }
            if o.x <= 0.0 {
                return Some(if impetus == 0 { LooseEnd::Safety(0) } else { LooseEnd::Touchback(0) });
            }
            let fwd = if l.side == 0 { 1.0 } else { -1.0 };
            let back =
                book.forward_back && !matches!(l.how, FumbleHow::Snap | FumbleHow::Muff) && (o.x - l.at.x) * fwd > 0.0;
            return Some(LooseEnd::Ball { side, x: if back { l.at.x } else { o.x } });
        }
        let Some((w, at)) = l.rec else {
            return Some(LooseEnd::Ball { side: l.side, x: self.ball_pos().x });
        };
        let side = self.agents[w].side;
        let x = self.progress;
        // His own end zone and the other's goal line, in the sim's frame.
        let (own_end, scored) = if side == 0 { (x <= 0.0, x >= g) } else { (x >= g, x <= 0.0) };
        if scored {
            return Some(LooseEnd::Touchdown(side));
        }
        if own_end {
            let in_end = if side == 0 { at.x <= 0.0 } else { at.x >= g };
            let inside_5 = if side == 0 { at.x <= 5.0 } else { at.x >= g - 5.0 };
            return Some(if impetus == side {
                LooseEnd::Safety(side)
            } else if in_end {
                LooseEnd::Touchback(side)
            } else if inside_5 {
                LooseEnd::Ball { side, x: at.x }
            } else {
                LooseEnd::Safety(side)
            });
        }
        Some(LooseEnd::Ball { side, x })
    }

    /// Did the passer see this rusher coming (engine gaps item 6)? Where
    /// the rusher was a beat before he got there, inside the passer's field
    /// of view about his eyes (`eyes`, on his read downfield; as wide as
    /// his pocket presence lets him take in, as in `in_cone`): what he
    /// feels at two yards (`sees`) comes too late to tuck the ball.
    pub fn saw_coming(&self, qb: usize, d: usize, eyes: V2) -> bool {
        let a = &self.agents[qb];
        let then = self.agents[d].pos - self.agents[d].vel.scale(0.35);
        let rel = then - a.pos;
        if rel.len() < 1e-6 || eyes.len() < 1e-6 {
            return true;
        }
        let cos = eyes.norm().dot(rel.norm()).clamp(-1.0, 1.0);
        let half = 1.2 + 0.006 * (a.a(Attr::PocketPresence) - 50.0);
        acos_lt(cos, half)
    }

    /// Injury risk from a collision (topic 6; engine gaps item 1): its
    /// force, his proneness, fatigue and the strength staff's guard, and
    /// `share`, the part this kind of collision plays (`TACKLER_SHARE` and
    /// the rest). Trial 9 finding 13: at 0.0042 a hit, injuries costing a
    /// week or more came to 0.20 a team game in the NFL and 0.17 in FBS,
    /// against about 1.0 and 0.9 real (NFL game-status reports 2012-2025,
    /// about 0.42 episodes a regular's season; NCAA surveillance, 32.1 game
    /// injuries per 1,000 exposures, half past a week:
    /// `docs/research/development-and-injuries.md`); harder hits at the
    /// higher level keep the NFL above college. A hit that doesn't hurt him
    /// can still get him pulled for a concussion check (engine gaps item
    /// 3): the level's `Concussion::checks` for each concussion it would
    /// catch, on the same draw. A man already hurt on the play isn't
    /// checked again.
    pub fn injury_check(&mut self, i: usize, force: f64, share: f64, cause: Cause) {
        let id = self.agents[i].id;
        if self.notes.injuries.iter().any(|x| x.id == id) {
            return;
        }
        let prone = 0.55 + self.player(i).injury_proneness / 18.0;
        let (factor, head) = self.contact_factor(i, cause);
        // Tired muscles and slower reactions get hurt more (update 3, F8;
        // proposed, not confirmed: up to 60% more for a man at the 0.25
        // energy floor, about 15% after a long drive).
        let tired = 1.0 + 0.8 * self.agents[i].tired;
        let base = self.injury_scale * HIT_RATE * share * (force / 1700.0).same_powf(1.6) * prone * tired;
        let p = base * factor;
        // The part he is playing hurt on, or came back from, goes again more
        // easily (engine gaps item 17): its own extra chance comes first.
        let again = self.again_chance(i, cause, base);
        let u = self.rng.next();
        if u < p + again {
            if u < again {
                let kind = self.agents[i].weak.map_or(InjuryKind::Bruise, |w| w.kind);
                self.hurt_as(i, kind, cause);
            } else {
                let mix = self.contact_mix(i, cause);
                self.hurt(i, &mix, cause);
            }
            return;
        }
        let c = self.concussion;
        if c.checks > 0.0 && u < again + p * (1.0 + c.checks * c.caught * head) {
            let (side, p) = (self.agents[i].side, self.agents[i].p);
            self.notes.checks.push((side, p, id));
        }
    }

    /// He is hurt (engine gaps items 1 and 2): the kind from the mix, how
    /// long he will be out (his hidden recovery; a concussion by the era's
    /// protocol, `Concussion::length`) and what did it. Whether he plays on,
    /// goes off and comes back or is out for the game is the sideline's
    /// call after the play (`flow.rs`, `apply_injuries`).
    fn hurt(&mut self, i: usize, mix: &[(InjuryKind, f64)], cause: Cause) {
        let kind = self.rng.weighted(mix);
        self.hurt_as(i, kind, cause);
    }

    /// He is hurt, and it is `kind`. The part he was playing on hurt or
    /// had come back from going again (engine gaps item 17) keeps what it
    /// still had to heal and adds a re-injury's length, longer than the
    /// first (`AGAIN_LONGER`).
    fn hurt_as(&mut self, i: usize, kind: InjuryKind, cause: Cause) {
        let recovery = self.player(i).traits.recovery;
        // Some bodies heal faster (hidden recovery; proposed, not confirmed).
        let mut weeks = injury_weeks_at(kind, self.level, self.rng) * (1.3 - 0.03 * recovery);
        if kind == InjuryKind::Concussion {
            weeks *= self.concussion.length;
        }
        let (weeks, again) = again_weeks(self.agents[i].weak, kind, weeks);
        let (side, p, id) = (self.agents[i].side, self.agents[i].p, self.agents[i].id);
        self.notes.injuries.push(Injury {
            side,
            p,
            id,
            kind,
            weeks,
            plays_on: false,
            back: None,
            cause,
            held: false,
            again,
            played: 0,
        });
    }

    /// The part of a check's chance that is his weak part going again
    /// (engine gaps item 17): its own share of the hits' mix for this kind of
    /// collision (guarded and leaned as in `contact_mix`), times how much
    /// weaker it is than a sound one less one, on the check's chance before
    /// the mix (`base`). Nothing for a sound man.
    fn again_chance(&self, i: usize, cause: Cause, base: f64) -> f64 {
        let Some(w) = self.agents[i].weak else { return 0.0 };
        let Some(&(k, wt)) = CONTACT_INJURIES.iter().find(|e| e.0 == w.kind) else { return 0.0 };
        let guard = if k.soft_tissue() { self.player(i).soft as f64 } else { 1.0 };
        base * (w.rr as f64 - 1.0) * wt * guard * cause.lean(k) / lean_norm(k) / lean_sums(cause).total
    }

    /// The same for a strain or a plant with nobody touching him: the weak
    /// part's share of that mix (`total` its weight), guarded as the strains
    /// are.
    fn again_strain(&self, i: usize, mix: &[(InjuryKind, f64); 19], total: f64, base: f64) -> f64 {
        let Some(w) = self.agents[i].weak else { return 0.0 };
        let Some(&(k, wt)) = mix.iter().find(|e| e.0 == w.kind) else { return 0.0 };
        let guard = if k.soft_tissue() { self.player(i).soft as f64 } else { 1.0 };
        base * (w.rr as f64 - 1.0) * wt * guard / total
    }

    /// The factor this kind of collision puts on his chance (engine gaps
    /// item 1), and a concussion's share of what it would do to him: his
    /// strength staff's guard on strains and backs (minor bug 303), and the
    /// collision's lean on each kind (`Cause::lean`) read against the
    /// average collision's (`lean_norm`), so a pile is a danger to knees
    /// more than heads and the game's mix by body part stays real.
    fn contact_factor(&self, i: usize, cause: Cause) -> (f64, f64) {
        let s = lean_sums(cause);
        let guard = self.player(i).soft as f64;
        let sev = injury_severe_level(self.level);
        let leaned = s.hard + guard * s.soft + sev * (s.sev_hard + guard * s.sev_soft);
        (leaned / s.total, s.head / leaned)
    }

    /// The hits' mix for this man and this kind of collision, guarded and
    /// leaned as in `contact_factor`: what a hit that hurts him did.
    fn contact_mix(&self, i: usize, cause: Cause) -> [(InjuryKind, f64); 19] {
        let guard = self.player(i).soft as f64;
        let sev = injury_severe_level(self.level);
        let (mix, _) = severe_mix(&CONTACT_INJURIES, sev);
        mix.map(|(k, w)| (k, w * if k.soft_tissue() { guard } else { 1.0 } * cause.lean(k) / lean_norm(k)))
    }

    /// The injuries a play's work makes rather than one hit, at its end
    /// (engine gaps items 1 and 2). His time in blocks, by the weight on
    /// him (`Agent::grind`): a lineman's knees, ankles, hands and shoulders
    /// in the trench. And with nobody touching him, the time he spent near
    /// his top speed and the speed he braked, cut and pushed off with
    /// (`Agent::sprint`, `plant`), by his own momentum at top speed (a big
    /// fast man's plant loads his knee more), the turf, and tired legs
    /// (more than in a collision: strains come late in halves). Each with
    /// his proneness and the strength staff's guard. One draw a man.
    pub fn wear(&mut self) {
        let turf = if self.cond.turf { TURF_NON_CONTACT } else { 1.0 };
        let stiff = 1.0 + STIFF_STRAIN * self.cond.stiff;
        let [sprint_sums, plant_sums] = strain_sums();
        let (sprint_total, plant_total) = (sprint_sums.total, plant_sums.total);
        let sev = injury_severe_level(self.level);
        for i in 0..self.agents.len() {
            let a = &self.agents[i];
            let (sprint, plant, grind) = (a.sprint, a.plant, a.grind);
            if sprint <= 0.0 && plant <= 0.0 && grind <= 0.0 {
                continue;
            }
            let (id, tired, heft) = (a.id, a.tired, (a.mass * a.vmax0 / NC_MOMENTUM).same_powf(1.6));
            if self.notes.injuries.iter().any(|x| x.id == id) {
                continue;
            }
            let gp = self.player(i);
            let prone = 0.55 + gp.injury_proneness / 18.0;
            let soft = gp.soft as f64;
            let (pg, gx) = if grind > 0.0 {
                let weight = self.agents[i].grind_w / grind;
                let (factor, _) = self.contact_factor(i, Cause::Block);
                let gbase = self.injury_scale
                    * GRIND_RATE
                    * grind
                    * (weight / GRIND_WEIGHT).same_powf(1.6)
                    * prone
                    * (1.0 + 0.8 * tired);
                (gbase * factor, self.again_chance(i, Cause::Block, gbase))
            } else {
                (0.0, 0.0)
            };
            // The strength staff's guard on the strains, as in `guarded_mix`.
            let base = self.injury_scale * prone * (1.0 + NC_TIRED * tired) * turf * heft * stiff;
            let ps = base * SPRINT_RATE * sprint * sprint_sums.factor(soft, sev);
            let pp = base * PLANT_RATE * plant * plant_sums.factor(soft, sev);
            // The part he is playing hurt on, or came back from, goes again
            // more easily (engine gaps item 17), first in each band.
            let sx = self.again_strain(i, &SPRINT_INJURIES, sprint_total, base * SPRINT_RATE * sprint);
            let px = self.again_strain(i, &PLANT_INJURIES, plant_total, base * PLANT_RATE * plant);
            let weak = self.agents[i].weak.map_or(InjuryKind::Bruise, |w| w.kind);
            let u = self.rng.next();
            if u < pg + gx {
                if u < gx {
                    self.hurt_as(i, weak, Cause::Block);
                } else {
                    let mix = self.contact_mix(i, Cause::Block);
                    self.hurt(i, &mix, Cause::Block);
                }
            } else if u < pg + gx + ps + sx {
                if u < pg + gx + sx {
                    self.hurt_as(i, weak, Cause::Sprint);
                } else {
                    let (mix, _) = guarded_mix(&severe_mix(&SPRINT_INJURIES, sev).0, soft);
                    self.hurt(i, &mix, Cause::Sprint);
                }
            } else if u < pg + gx + ps + sx + pp + px {
                if u < pg + gx + ps + sx + px {
                    self.hurt_as(i, weak, Cause::Plant);
                } else {
                    let (mix, _) = guarded_mix(&severe_mix(&PLANT_INJURIES, sev).0, soft);
                    self.hurt(i, &mix, Cause::Plant);
                }
            }
        }
    }

    /// The pile where a play ends (engine gaps item 1): every man within
    /// `PILE_REACH` of the man going down, either side, can be rolled up or
    /// fallen on, by the weight going down with him (`mass` pounds at
    /// `speed` yards a second). Not the man himself: the tackle or the sack
    /// is his own check.
    pub fn pile_checks(&mut self, c: usize, mass: f64, speed: f64) {
        let at = self.agents[c].pos;
        let force = 0.5 * mass * speed;
        for j in 0..self.agents.len() {
            if j != c && self.agents[j].pos.dist_sq(at) < PILE_REACH.same_powi(2) {
                self.injury_check(j, force, PILE_SHARE, Cause::Pile);
            }
        }
    }

    /// Two men meeting in a block (engine gaps item 1): both men's momentum,
    /// as in a tackle, at `BLOCK_SHARE`.
    pub fn block_checks(&mut self, b: usize, d: usize) {
        let (bl, de) = (&self.agents[b], &self.agents[d]);
        let force = 0.5 * (bl.mass * bl.vel_len() + de.mass * de.vel_len());
        let share = BLOCK_SHARE;
        self.injury_check(b, force, share, Cause::Block);
        self.injury_check(d, force, share, Cause::Block);
    }

    /// Debug tooling: print the play as it runs.
    pub fn trace(&self) {
        if !TRACE.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        eprintln!("{}", self.snapshot());
    }

    /// Every player's spot, speed and job (debug traces).
    pub fn snapshot(&self) -> String {
        let mut line = format!("t={:.1} ball={:?}", self.t, self.ball_pos());
        for (i, a) in self.agents.iter().enumerate() {
            let job = format!("{:?}", a.job);
            let job: String = job.chars().take(14).collect();
            line.push_str(&format!(
                "\n  {:>2} s{} {:<3} ({:5.1},{:5.1}) v{:4.1} {}{}{}",
                i,
                a.side,
                a.label,
                a.pos.x,
                a.pos.y,
                a.vel.len(),
                job,
                if let Some(k) = a.engaged { format!(" ENG{}w{:.2}", k, self.eng[k].w) } else { String::new() },
                if !a.up(self.t) { " DOWN" } else { "" }
            ));
        }
        line
    }

    /// Keeps this tick for the views when the play is recorded. Output
    /// only: nothing here moves a player or draws a number.
    pub fn record_frame(&mut self) {
        if let Some(fr) = self.record.take() {
            let f = super::pose::frame(self, &fr);
            let mut fr = fr;
            fr.push(f);
            self.record = Some(fr);
        }
    }

    /// Ball carrier out of bounds, in the end zone, or down. Nothing when
    /// he no longer has it (it came loose this tick).
    pub fn check_carrier(&mut self, c: usize) -> bool {
        if !matches!(self.ball, Ball::Held(h) if h == c) {
            return false;
        }
        let a = &self.agents[c];
        let p = a.pos;
        if p.y <= 0.0 || p.y >= width() {
            // Stepped out with a tackler closing (contact willingness).
            let side = a.side;
            self.notes.tend.stepped_out =
                self.agents.iter().any(|d| d.side != side && d.up(self.t) && d.pos.dist(p) < 3.5);
            // Forced out (realism audit item 3, who makes the tackle): the
            // scorer credits the man who drove him out, as he does a tackle.
            // The men already on him have it; else the nearest free man
            // within `OOB_CREDIT_REACH`. Real NFL 2023-24 runs and catches
            // that end out of bounds credit a tackler 90% of the time (the
            // rest stepped out with nobody near); the engine credited 56%.
            if self.notes.tacklers.is_empty() {
                let near = self
                    .agents
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.side != side && d.up(self.t) && d.engaged.is_none())
                    .map(|(i, d)| (d.pos.dist(p), i))
                    .filter(|x| x.0 < OOB_CREDIT_REACH)
                    .min_by(|a, b| a.0.same_cmp(&b.0));
                if let Some((_, i)) = near {
                    let id = self.agents[i].id;
                    self.notes.tacklers.push(id);
                }
            }
            self.out_of_bounds = true;
            self.dead = true;
            let x = if (p.x - self.progress) * self.goal > 0.0 { p.x } else { self.progress };
            self.progress = x;
            self.ball = Ball::Dead(v2(x, p.y.clamp(0.0, width())));
            return true;
        }
        let goal_line = if self.goal > 0.0 { goal() } else { 0.0 };
        if (p.x - goal_line) * self.goal >= 0.0 {
            self.progress = goal_line;
            self.dead = true;
            self.ball = Ball::Dead(p);
            return true;
        }
        if p.x > end_line() || p.x < back_line() {
            self.dead = true;
            self.out_of_bounds = true;
            self.ball = Ball::Dead(p);
            return true;
        }
        if self.down_on_fall && self.t < a.down_until {
            self.dead = true;
            self.ball = Ball::Dead(p);
            return true;
        }
        // In the NFL a man on the ground with the ball (a fumble he fell on)
        // is down when an opponent touches him.
        if self.t < a.down_until && self.agents.iter().any(|d| d.side != a.side && d.pos.dist(p) < LOOSE_TOUCH_DOWN) {
            self.dead = true;
            self.ball = Ball::Dead(p);
            return true;
        }
        false
    }

    pub fn mid() -> f64 {
        mid()
    }
}

/// Weeks out by injury, from real return-to-play ranges (Claude's picks,
/// see docs/decisions.md).
pub fn injury_weeks(kind: InjuryKind, rng: &mut Rng) -> f64 {
    let (lo, hi) = match kind {
        InjuryKind::Bruise => (0.0, 1.0),
        InjuryKind::AnkleSprain => (0.0, 3.0),
        InjuryKind::HighAnkleSprain => (2.0, 7.0),
        InjuryKind::Hamstring => (1.0, 5.0),
        InjuryKind::Knee => (1.0, 6.0),
        InjuryKind::Acl => (36.0, 56.0),
        InjuryKind::Shoulder => (0.0, 8.0),
        InjuryKind::Concussion => (0.5, 3.0),
        InjuryKind::Ribs => (0.0, 4.0),
        InjuryKind::Hand => (0.0, 5.0),
        InjuryKind::Fracture => (4.0, 12.0),
        InjuryKind::Back => (0.0, 4.0),
        // Set so each one's share out four weeks or more is near its real
        // body part's (nflverse 2012-2025; proposed, not confirmed).
        InjuryKind::Foot => (0.5, 9.5),
        InjuryKind::Groin => (0.5, 5.5),
        InjuryKind::Calf => (0.5, 5.5),
        InjuryKind::Neck => (0.0, 10.0),
        InjuryKind::Hip => (0.0, 7.0),
        InjuryKind::Quad => (0.5, 6.0),
        // A torn Achilles (engine gaps item 2): the NFL players who come
        // back from one take most of a year, like a torn ACL (proposed, not
        // confirmed: the ACL's range).
        InjuryKind::Achilles => (36.0, 56.0),
    };
    let u = rng.next();
    let weeks = lo + (hi - lo) * u * u;
    weeks * complication(kind, u)
}

/// A rare complication that runs an injury far past its usual range
/// (realism audit item 14): a graft that fails or gets infected, a bone
/// that doesn't knit, nerve damage, symptoms that linger. Jaylon Smith's
/// 2016 knee (nerve) cost about 20 months, Alex Smith's 2018 leg (infection)
/// about two years, Teddy Bridgewater's 2016 knee about 16 months. Proposed,
/// not confirmed: 6% of torn ACLs, 5% of broken bones and foot injuries, 3%
/// of high ankle sprains and 2% of concussions, 1% of the rest, each 1.3 to
/// 2.5 times its length, most near the low end. Read from the length's own
/// draw (its low bits), so no other draw moves.
pub fn complication(kind: InjuryKind, u: f64) -> f64 {
    let chance = match kind {
        InjuryKind::Acl | InjuryKind::Achilles => 0.06,
        InjuryKind::Fracture | InjuryKind::Foot => 0.05,
        InjuryKind::HighAnkleSprain => 0.03,
        InjuryKind::Concussion => 0.02,
        _ => 0.01,
    };
    let c = (u * 4096.0).fract();
    if c >= chance {
        return 1.0;
    }
    let size = (u * 16_777_216.0).fract();
    1.3 + 1.2 * size * size
}

/// The serious grades of each kind that a pro club puts straight on injured
/// reserve (NFL games missed, 2026-12-23): a partial tear or a bad sprain
/// that heals in six to twelve weeks, and one that needs an operation and
/// four months or more. Knee: a grade 2 or 3 MCL, a meniscus trim; a
/// meniscus, PCL or patellar tendon repair. Ankle: a bad sprain; one fixed
/// with a screw or a TightRope and its ligaments. Shoulder: a sprained AC
/// joint, a dislocation; a torn labrum or rotator cuff, a pectoral, biceps
/// or triceps repair. Foot: a stress reaction; a Lisfranc or a Jones
/// fracture. Hamstring, quad, calf: a partial tear; one torn off the bone.
/// Neck and back: a nerve; a disc. Groin and hip: a sports hernia; a torn
/// adductor or hip labrum. Hand and wrist: a plate or a ligament. A broken
/// bone: a leg or an ankle set by surgery.
///
/// Each kind's mild grades (`injury_weeks`) were sized on the NFL's
/// game-status reports, which never list a man put on reserve the day after
/// he was hurt: real 2022-2025, 7.4 of a club's 11 in-season placements a
/// season came without a report entry (nflverse weekly rosters and injury
/// reports). So these come on top of the mild ones: each grade's chance
/// against the kind's reported injuries, then its weeks out, drawn
/// low-heavy as the rest are. The two grades are apart because the real
/// list is: of the men placed, 40% are back by eight weeks, 46% by ten and
/// only 52% by fourteen, starters and backups alike, so the men who stay
/// aren't the ones a club leaves there but the ones who had surgery (one
/// range of 6 to 32 weeks brought two thirds back). A torn ACL or
/// Achilles, ribs, a bruise and a concussion have none (their own ranges
/// are the whole of it; a concussion's long tail is its complication). In
/// college and high school the same two grades are a share of the kind's
/// injuries, not on top of them (`school_severe`). Proposed, not confirmed: every
/// share and range, set so a world's reserve lists come to real by the week
/// and by who comes back (`data/real-world/nfl_injured_lists.json`).
pub const fn severe(k: InjuryKind) -> [(f64, f64, f64); 2] {
    match k {
        InjuryKind::Knee => [(0.12, 6.0, 12.0), (0.24, 16.0, 36.0)],
        InjuryKind::AnkleSprain => [(0.05, 6.0, 12.0), (0.05, 14.0, 24.0)],
        InjuryKind::HighAnkleSprain => [(0.20, 6.0, 12.0), (0.14, 14.0, 24.0)],
        InjuryKind::Hamstring => [(0.07, 6.0, 12.0), (0.07, 16.0, 28.0)],
        InjuryKind::Shoulder => [(0.10, 6.0, 12.0), (0.32, 16.0, 32.0)],
        InjuryKind::Foot => [(0.10, 6.0, 12.0), (0.24, 14.0, 30.0)],
        InjuryKind::Neck => [(0.10, 6.0, 12.0), (0.32, 16.0, 32.0)],
        InjuryKind::Back => [(0.07, 6.0, 12.0), (0.10, 14.0, 30.0)],
        InjuryKind::Groin => [(0.06, 6.0, 12.0), (0.04, 12.0, 20.0)],
        InjuryKind::Hip | InjuryKind::Quad => [(0.09, 6.0, 12.0), (0.08, 14.0, 28.0)],
        InjuryKind::Calf => [(0.07, 6.0, 12.0), (0.03, 12.0, 20.0)],
        InjuryKind::Hand => [(0.08, 6.0, 12.0), (0.02, 12.0, 20.0)],
        InjuryKind::Fracture => [(0.0, 0.0, 0.0), (0.21, 16.0, 32.0)],
        _ => [(0.0, 0.0, 0.0); 2],
    }
}

/// Both serious grades' chance against the kind's reported injuries.
pub const fn severe_share(k: InjuryKind) -> f64 {
    let [partial, surgery] = severe(k);
    partial.0 + surgery.0
}

/// The share of a kind's injuries that are each serious grade at a college,
/// and at a high school: a partial tear, and one that needs an operation
/// and months (their weeks are `severe`'s; the operation is the same).
/// College and high school injuries were sized on surveillance that counts
/// every injury that cost a day, the men who had surgery among them
/// (`injury_severe_level`), so these come out of the kind's injuries and
/// add none. Without them every shoulder, foot, neck and knee but a torn
/// ACL ran its mild range, and nobody below the NFL had an operation on
/// one. Proposed, not confirmed, every share. What they are set on:
/// - College: the NCAA's knees that aren't an ACL are 72% MCLs, 22%
///   meniscus tears and 6% PCLs (Loughran et al. 2019), most of the menisci
///   trimmed and back in weeks, the rest repaired. One Division I team's 10
///   seasons had 3.1 labral repairs, 3.0 meniscus trims, 2.4 ACLs and 1.5
///   hip labral repairs a year among 25.4 operations (Mehran et al. 2016).
///   9.9% of the NCAA's football shoulder injuries were operated on as they
///   were reported (Gil et al. 2018), and 10.1% of the combine's men had
///   had a labrum repaired. Fewer than 3% of the NCAA's high ankle sprains
///   were operated on. About a third of its broken bones were (Cairns et
///   al. 2018, from the shares over 21 days), a third of all of them hands,
///   back soon after a plate. 22% of one team's hand injuries were.
/// - High school: 6.5% of football's injuries need surgery (High School
///   RIO 2025-26), 6% of shoulders and 16.1% of broken bones; half of the
///   operations are knees, most of them ACLs (Rechel et al. 2011).
pub const fn school_severe(k: InjuryKind, high: bool) -> [f64; 2] {
    let [college, school] = match k {
        InjuryKind::Knee => [[0.14, 0.08], [0.06, 0.04]],
        InjuryKind::Shoulder => [[0.08, 0.20], [0.05, 0.06]],
        InjuryKind::Foot => [[0.08, 0.16], [0.05, 0.06]],
        InjuryKind::Hip => [[0.08, 0.15], [0.05, 0.03]],
        InjuryKind::Neck => [[0.05, 0.05], [0.03, 0.02]],
        InjuryKind::Back => [[0.04, 0.03], [0.03, 0.01]],
        InjuryKind::HighAnkleSprain => [[0.08, 0.03], [0.05, 0.02]],
        InjuryKind::AnkleSprain => [[0.02, 0.01], [0.01, 0.005]],
        InjuryKind::Hand => [[0.08, 0.01], [0.04, 0.005]],
        InjuryKind::Groin => [[0.04, 0.03], [0.02, 0.01]],
        InjuryKind::Quad => [[0.04, 0.02], [0.02, 0.005]],
        InjuryKind::Hamstring | InjuryKind::Calf => [[0.02, 0.01], [0.01, 0.003]],
        InjuryKind::Fracture => [[0.0, 0.17], [0.0, 0.10]],
        _ => [[0.0; 2]; 2],
    };
    if high { school } else { college }
}

/// Weeks out for an injury of `kind` at a level: a pro's reported injuries
/// with the serious grades on top (`injury_weeks_in`), a college or high
/// school player's with the serious grades among them (`school_severe`).
pub fn injury_weeks_at(kind: InjuryKind, level: Level, rng: &mut Rng) -> f64 {
    if level == Level::NFL {
        return injury_weeks_in(kind, 1.0, rng);
    }
    let [partial, surgery] = school_severe(kind, level == Level::HS);
    let r = rng.next();
    if r >= partial + surgery {
        return injury_weeks(kind, rng);
    }
    let grades = severe(kind);
    graded_weeks(kind, if r < partial { grades[0] } else { grades[1] }, rng)
}

/// Whether an injury this long is one the surgeon sees (words only): a torn
/// ACL or Achilles, or another kind out past its mild and partial grades
/// (`severe`).
pub fn needs_surgery(kind: InjuryKind, weeks: f64) -> bool {
    matches!(kind, InjuryKind::Acl | InjuryKind::Achilles) || (severe(kind)[1].0 > 0.0 && weeks >= 13.0)
}

/// A serious grade's weeks, drawn low-heavy with its complication.
fn graded_weeks(kind: InjuryKind, (_, lo, hi): (f64, f64, f64), rng: &mut Rng) -> f64 {
    let u = rng.next();
    (lo + (hi - lo) * u * u) * complication(kind, u)
}

/// How much of `severe` a level's games and practices carry on top of its
/// other injuries: all of it in the pros, whose mild grades were sized on
/// reports that leave these men out; none below, where they are among the
/// injuries counted (`school_severe`).
pub fn injury_severe_level(level: Level) -> f64 {
    if level == Level::NFL { 1.0 } else { 0.0 }
}

/// A mix with each kind's serious grade added at `sev` of its share
/// (`severe`), and the factor on the injury's chance that adds them on top
/// of the mild ones. At 0 the mix and the chance are what they were.
pub fn severe_mix<const N: usize>(mix: &[(InjuryKind, f64); N], sev: f64) -> ([(InjuryKind, f64); N], f64) {
    let total: f64 = mix.iter().map(|e| e.1).sum();
    let out = mix.map(|(k, wgt)| (k, wgt * (1.0 + sev * severe_share(k))));
    let lifted: f64 = out.iter().map(|e| e.1).sum();
    (out, if total > 0.0 { lifted / total } else { 1.0 })
}

/// Weeks out for an injury of `kind` at a level carrying `sev` of the
/// serious grades (`severe`): each serious grade's own chance among the
/// kind's injuries, then its weeks; otherwise `injury_weeks`. At 0 it draws
/// exactly as `injury_weeks` does.
pub fn injury_weeks_in(kind: InjuryKind, sev: f64, rng: &mut Rng) -> f64 {
    let share = sev * severe_share(kind);
    if share > 0.0 {
        let grades = severe(kind);
        let r = rng.next() * (1.0 + share);
        if r < share {
            return graded_weeks(kind, if r < sev * grades[0].0 { grades[0] } else { grades[1] }, rng);
        }
    }
    injury_weeks(kind, rng)
}

/// A body part that is hurt or still healing (re-injury, engine gaps item
/// 17): its kind, how many times as likely as a sound one it is to go again
/// on any check (`rr`), and the weeks it still had to heal when the day
/// began (0 once he is back, and for the injury he is playing on in this
/// game, whose weeks the game's own list holds).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Weak {
    pub kind: InjuryKind,
    pub rr: f32,
    pub left: f32,
}

impl Weak {
    /// The injury he is playing on in this game, as fresh as it gets.
    pub fn fresh(kind: InjuryKind) -> Weak {
        Weak { kind, rr: weakness(kind).0 as f32, left: 0.0 }
    }

    /// An injury on day `d` (day numbers), hurt on `from` and due back on
    /// `back`. Before he is due back the part is weaker the fresher it is,
    /// from its fresh risk on the day it happened to its risk on the day he
    /// is cleared; after, the excess over a sound part falls by e every
    /// `AGAIN_DAYS`. None once it is all but sound.
    pub fn healing(kind: InjuryKind, from: i32, back: i32, d: i32) -> Option<Weak> {
        let (fresh, cleared) = weakness(kind);
        let (rr, left) = if d < back {
            let healed = (d - from).max(0) as f64 / (back - from).max(1) as f64;
            (fresh - (fresh - cleared) * healed, (back - d) as f64 / 7.0)
        } else {
            (1.0 + (cleared - 1.0) * (-((d - back) as f64) / AGAIN_DAYS).same_exp(), 0.0)
        };
        (rr >= AGAIN_SOUND).then_some(Weak { kind, rr: rr as f32, left: left as f32 })
    }
}

/// How weak a hurt body part is (engine gaps item 17): how many times as
/// likely as a sound one it is to go again on any check, fresh (the game he
/// is hurt in, playing on it or back in from the sideline) and on the day
/// he is cleared to come back. Proposed, not confirmed (the sizes and
/// their sources at each constant).
pub fn weakness(k: InjuryKind) -> (f64, f64) {
    use InjuryKind as K;
    match k {
        K::Concussion => (CONCUSSION_FRESH, CONCUSSION_CLEARED),
        K::Hamstring | K::Groin | K::Calf | K::Quad => (FRESH_TIMES * STRAIN_CLEARED, STRAIN_CLEARED),
        // Bone and a bruise heal sound: weaker only until he is due back.
        K::Bruise | K::Ribs | K::Hand | K::Fracture => (FRESH_TIMES, 1.0),
        _ => (FRESH_TIMES * SPRAIN_CLEARED, SPRAIN_CLEARED),
    }
}

/// A concussed brain hit again: the NCAA Concussion Study's players
/// (1999-2001, back after about 3 days) had 92% of their repeat
/// concussions within 10 days of the first, 11 of 184 concussed men in
/// about a week back, against 4.3% of all men in a whole season (Guskiewicz
/// et al. 2003; McCrea et al. 2020): about 20 times a sound man's rate.
pub const CONCUSSION_FRESH: f64 = 20.0;
/// Cleared under today's rules (the CARE Consortium, 2014-2017, back after
/// 12 days on median), 3.9% of concussed men had another in the same
/// season, on average 56 days later and one in 27 within 10 days (McCrea
/// et al. 2020): a little over a sound man's rate. Proposed, not confirmed.
pub const CONCUSSION_CLEARED: f64 = 1.5;
/// A strained muscle on the day he is back: sized so a man back from an NFL
/// hamstring strain has another in the same season about as often as real
/// ones (11.9% of 2,075 NFL hamstring strains in 2009-2020; 13.4% for men
/// back within two weeks) on the engine's own game and practice rates.
/// Proposed, not confirmed.
pub const STRAIN_CLEARED: f64 = 6.0;
/// A sprained joint or any other part on the day he is back: sized so a
/// lateral ankle sprain comes back about as often as in professional
/// football's studies (9% to 17% of them). Proposed, not confirmed.
pub const SPRAIN_CLEARED: f64 = 3.0;
/// A part as it is hurt against the day he is cleared: tissue that hasn't
/// begun to heal is weaker than tissue cleared to play (no study measures
/// it outside concussions, where it is about 13 times). Proposed, not
/// confirmed: twice.
pub const FRESH_TIMES: f64 = 2.0;
/// Days for the excess over a sound part to fall by e once he is back:
/// re-injuries come early, over two-thirds of professional soccer's
/// hamstring re-injuries within two months of the return. Proposed, not
/// confirmed.
pub const AGAIN_DAYS: f64 = 21.0;
/// A part this close to sound counts as sound.
pub const AGAIN_SOUND: f64 = 1.05;
/// A re-injury keeps him out longer than the same injury the first time:
/// 50% more time lost (NCAA Injury Surveillance Program, adjusted for the
/// diagnosis); UEFA's elite clubs found longer absences after a re-injury
/// for hamstring, calf, adductor and quadriceps injuries (Ekstrand et al.
/// 2020). Proposed, not confirmed for football.
pub const AGAIN_LONGER: f64 = 1.5;
/// A concussion he plays on heals slower the longer he plays on it, even
/// with no second hit: removed at once 19.0 days, 15 minutes or less of
/// play after it 28.4 (1.5 times), more than 15 minutes 44.1 (2.3 times)
/// (Charek et al. 2020; Elbin et al. 2016 found 22.0 against 44.4 days;
/// Asken et al. 2016 4.9 days more among Division I athletes). Its length
/// times 1 + `DOSE_MAX` (1 − e^(−snaps / `DOSE_SNAPS`)) by the snaps he
/// plays on it: about 1.5 times at 3 snaps, 2.3 times at 20. Proposed, not
/// confirmed: 15 minutes of a game is taken as about 6 of his snaps.
pub const DOSE_MAX: f64 = 1.4;
pub const DOSE_SNAPS: f64 = 7.0;

/// A concussion's length after `snaps` played on it, against removed at
/// once (`DOSE_MAX`).
pub fn concussion_dose(snaps: u16) -> f64 {
    1.0 + DOSE_MAX * (1.0 - (-(snaps as f64) / DOSE_SNAPS).same_exp())
}

/// A re-injury's length (engine gaps item 17): his weak part going again
/// keeps what it still had to heal and runs `AGAIN_LONGER` times the same
/// injury the first time. With what it had left, or None when it is
/// another part.
pub fn again_weeks(weak: Option<Weak>, kind: InjuryKind, weeks: f64) -> (f64, Option<f64>) {
    match weak {
        Some(w) if w.kind == kind => (w.left as f64 + weeks * AGAIN_LONGER, Some(w.left as f64)),
        _ => (weeks, None),
    }
}

/// A mix with the weak part's weight times how much weaker it is (engine
/// gaps item 17), and the factor on the chance that keeps every other
/// kind's chance where it was (as `guarded_mix`). A sound man's mix and 1.
pub fn weak_mix<const N: usize>(mix: &[(InjuryKind, f64); N], weak: Option<Weak>) -> ([(InjuryKind, f64); N], f64) {
    let Some(w) = weak else { return (*mix, 1.0) };
    let total: f64 = mix.iter().map(|e| e.1).sum();
    let mut extra = 0.0;
    let out = mix.map(|(k, wt)| {
        if k == w.kind {
            extra += wt * (w.rr as f64 - 1.0);
            (k, wt * w.rr as f64)
        } else {
            (k, wt)
        }
    });
    (out, (total + extra) / total)
}

/// How far a level's typical man at `pos` sits under the NFL's in a skill:
/// added to a man's own, it reads him against the men he plays, on the pros'
/// scale. The tackle fight reads Tackling, Leg Drive and Elusiveness so:
/// they are technique, and his man's is as far behind. Strength and mass stay
/// as they are, since a body is a body at any level. Tackling counts six
/// times what either of the runner's two does, so read raw the gap fell on
/// the tackler: a typical college tackler was a weak pro, every fight lasted
/// longer and gained more, and world seed 661's FBS backs ran for 5.80 yards
/// a carry (real 5.17) with 12.6% of runs stopped for nothing (real 15.3%).
fn pro_gap(level: crate::player::Level, pos: crate::positions::Position, a: Attr) -> f64 {
    use super::synthetic::typical;
    typical(crate::player::Level::NFL, pos, a) - typical(level, pos, a)
}

/// Effort when the ball isn't his (`Sim::effort`; Cain, 2026-12-26). One
/// spread of Motor among a level's men at one job, in rating points.
pub const EFFORT_SPREAD: f64 = 9.0;

/// How far effort counts, in spreads: past this a man can't work much
/// harder or much less.
pub const EFFORT_END: f64 = 2.0;

/// A man's effort in spreads about the usual man's Motor: 0 for him, flat
/// toward `EFFORT_END` either way (`Sim::effort`).
pub fn effort_of(motor: f64, usual: f64) -> f64 {
    EFFORT_END * ((motor - usual) / EFFORT_SPREAD / EFFORT_END).same_tanh()
}

/// What a spread of effort is worth on a run block out in space, in points of
/// the block. Two spreads for every receiver, tight end and back on a team
/// against two under are worth about 0.3 yards a carry at the NFL, half of
/// what as much more run blocking skill is worth to its tight ends alone.
/// Proposed, not confirmed.
const EFFORT_BLOCK: f64 = 10.0;

/// The share of it that counts in the line, where technique, legs and
/// weight settle the block before effort does. Proposed, not confirmed.
const EFFORT_IN_LINE: f64 = 0.2;
