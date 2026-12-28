//! The man who needs the ball (personality step 4; Cain, 2026-12-26: "Yes
//! but you'll never truly change a player, gives more meaning to scouting on
//! personality").
//!
//! A receiver, a tight end or a back with a big ego and little
//! professionalism gives less of his effort when the ball isn't his
//! (`Sim::effort`) the longer he waits for one. How long is long comes from
//! his role: a first receiver expects a ball on about every fifth pass, a
//! fourth on every sixth or seventh. Four men in five never do it.
//!
//! What gives it back wears off: a ball gives most of it back until he has
//! waited again, a word on the sideline less and for a shorter while. His
//! makeup never moves, and next week he starts over as the same man.
//!
//! What his staff can do is one of three things (`Answer`): call one early
//! for him on its next drive (`first_look::Tag::Feed`), have a word, or keep
//! its plan. An AI staff chooses by its own makeup (`choose`); yours waits
//! for you when you take the decisions.
//!
//! His mood, his money and his belief in the coach are not read here: they
//! are in his fire already (`talk::pride`, `talk::stand`).
//!
//! Every size is proposed, not confirmed. The real waits behind them are in
//! `docs/match-engine.md`, "The man who needs the ball".

use super::roster::{GamePlayer, Staff};
use crate::player::Level;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;

/// How much a spread of ego makes a man need the ball, how much a spread of
/// professionalism keeps him from showing it, and where the need starts and
/// is whole.
const EGO: f64 = 0.7;
const PROFESSIONAL: f64 = 0.5;
const NEED: (f64, f64) = (0.2, 1.8);
/// One spread of a trait among players, on the 1-20 scale.
const TRAIT_SPREAD: f64 = 3.5;

/// The balls his role says he should have had since his last one, where he
/// starts to coast and where he has had enough. A real first receiver has
/// waited past the first on 23 passes of 100 he is on the field for, past
/// two on 6, past three on under 2 (NFL 2021 to 2024).
const WAIT: (f64, f64) = (1.0, 3.0);
/// The longest wait that counts: a ball gives it all back however long he
/// went without.
const WAIT_MAX: f64 = 4.0;

/// What is left of his wait after a ball he caught or carried, and after one
/// thrown his way that he didn't get.
const AFTER_CATCH: f64 = 0.0;
const AFTER_MISS: f64 = 0.4;

/// The share of it a word on the sideline takes away when all of it reaches
/// him, and how much of that is left after each chance to throw to him
/// (half after about five).
const WORD: f64 = 0.5;
const WORD_KEEP: f64 = 0.87;

/// What the whole of it takes from his effort, in spreads of Motor
/// (`sim::EFFORT_SPREAD`): the usual man then works like one of his level's
/// laziest.
pub const COAST: f64 = 2.0;

/// How far gone he is when his sideline sees it, and when it is over.
const SHOWS: f64 = 0.3;
const OVER: f64 = 0.1;

/// The times in a game his staff takes it up with him.
const TAKEN_UP: u8 = 2;

/// How many of its calls the staff puts his name on before it goes back to
/// its plan, if no ball comes his way (a back: snaps he is put in for).
pub const CALLS: u8 = 2;

fn smooth(x: f64, from: f64, to: f64) -> f64 {
    let t = clamp((x - from) / (to - from), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much he needs the ball, 0 to 1, from his makeup alone.
pub fn need(p: &GamePlayer) -> f64 {
    need_of(p.personality.traits.ego as f64, p.personality.traits.professionalism as f64)
}

/// `need` from the two traits on their 1-20 scale.
pub fn need_of(ego: f64, professionalism: f64) -> f64 {
    let z = |t: f64| (t - 10.0) / TRAIT_SPREAD;
    smooth(EGO * z(ego) - PROFESSIONAL * z(professionalism), NEED.0, NEED.1)
}

/// The balls a man with his place on the depth chart gets for each chance:
/// a receiver's or a tight end's a pass he is on the field for, a back's any
/// play he is on the field for. What the engine's own games give each place at
/// each level (`ball_check waits`), so a man waits badly only when he gets
/// less than men in his place do. The real NFL's (2021 to 2024): receivers
/// 0.22, 0.19, 0.18, 0.16, tight ends 0.17, 0.13, 0.12, backs 0.45, 0.38,
/// 0.36.
pub fn share(level: Level, pos: Position, place: usize) -> f64 {
    let row: [f64; 4] = match (pos, level) {
        (Position::WR, Level::NFL) => [0.29, 0.215, 0.155, 0.145],
        (Position::WR, Level::HS) => [0.205, 0.205, 0.195, 0.175],
        (Position::WR, _) => [0.225, 0.245, 0.175, 0.155],
        (Position::TE, Level::NFL) => [0.115, 0.12, 0.08, 0.08],
        (Position::TE, _) => [0.14, 0.11, 0.11, 0.11],
        (Position::RB, Level::HS) => [0.47, 0.48, 0.43, 0.35],
        (Position::RB, _) => [0.47, 0.49, 0.45, 0.40],
        _ => return 0.0,
    };
    row[place.min(3)]
}

/// What his staff does about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Answer {
    /// Call one for him early on the next drive.
    Feed,
    /// A word on the sideline.
    Word,
    /// Keep the plan.
    Keep,
}

/// One man's wait today. Kept only for the men whose makeup makes them wait
/// badly (`need`).
#[derive(Clone, Debug)]
pub struct Wait {
    /// His place in his team's players.
    pub man: usize,
    pub need: f64,
    /// The balls his role brings him a chance (`share`).
    pub share: f64,
    back: bool,
    /// The balls his role should have brought him since his last one.
    waited: f64,
    /// What is left of a word he had, 0 to 1.
    heard: f64,
    /// Chances since his last ball, and his balls today.
    pub chances: u16,
    pub balls: u16,
    /// His sideline has seen it, and it isn't over yet.
    showing: bool,
    taken_up: u8,
    /// Calls his staff still puts his name on.
    pub calls: u8,
}

impl Wait {
    /// His wait for the day, when his makeup makes him wait badly.
    pub fn of(man: usize, p: &GamePlayer, place: usize, level: Level) -> Option<Wait> {
        let (need, share) = (need(p), share(level, p.position, place));
        (need > 0.0 && share > 0.0).then_some(Wait {
            man,
            need,
            share,
            back: p.position == Position::RB,
            waited: 0.0,
            heard: 0.0,
            chances: 0,
            balls: 0,
            showing: false,
            taken_up: 0,
            calls: 0,
        })
    }

    /// How far gone he is, 0 to 1.
    pub fn sour(&self) -> f64 {
        self.need * smooth(self.waited, WAIT.0, WAIT.1) * (1.0 - self.heard)
    }

    /// A play he was on the field for: `pass` a dropback, `ball` whether one
    /// came to him and he had it (`Some(true)`) or it was only thrown his
    /// way (`Some(false)`), `named` whether the call had his name on it.
    pub fn play(&mut self, pass: bool, ball: Option<bool>, named: bool) {
        if named || self.back {
            self.calls = self.calls.saturating_sub(1);
        }
        if let Some(had) = ball {
            self.waited *= if had { AFTER_CATCH } else { AFTER_MISS };
            self.balls += 1;
            (self.chances, self.calls) = (0, 0);
        } else if pass || self.back {
            self.waited = (self.waited + self.share).min(WAIT_MAX);
            self.heard *= WORD_KEEP;
            self.chances += 1;
        }
        if self.sour() < OVER {
            self.showing = false;
        }
    }

    /// Whether his sideline sees it now for the first time since his last
    /// ball, and whether the staff takes it up.
    pub fn shows(&mut self) -> Option<bool> {
        if self.showing || self.sour() < SHOWS {
            return None;
        }
        self.showing = true;
        let up = self.taken_up < TAKEN_UP;
        self.taken_up += up as u8;
        Some(up)
    }

    /// His staff's answer. `ear`: how much of a word reaches him
    /// (`talk::Landing::ear`).
    pub fn answer(&mut self, a: Answer, ear: f64) {
        match a {
            Answer::Feed => self.calls = CALLS + self.back as u8,
            Answer::Word => self.heard = self.heard.max(WORD * clamp(ear, 0.0, 1.0)),
            Answer::Keep => {}
        }
    }
}

/// What a staff does about him by its own makeup (`draw` 0 to 1): the better
/// a receiver he is for his team (`edge`, points over the usual one) the
/// sooner it calls one for him, a strict head coach leaves him to his job,
/// and one who motivates men has the word that others don't think of.
pub fn choose(staff: &Staff, edge: f64, draw: f64) -> Answer {
    let (strict, moves) = (staff.strictness - 10.0, staff.motivation - 10.0);
    let feed = 0.35 * (0.03 * clamp(edge, -20.0, 20.0) - 0.06 * strict).same_exp();
    let word = 0.35 * (0.06 * moves).same_exp();
    let keep = 0.30 * (0.06 * strict - 0.05 * moves).same_exp();
    let at = draw * (feed + word + keep);
    if at < feed {
        Answer::Feed
    } else if at < feed + word {
        Answer::Word
    } else {
        Answer::Keep
    }
}

/// One time a staff took it up with a man, for the game's record.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Note {
    pub side: u8,
    pub id: u32,
    /// The last play before it.
    pub play: u32,
    pub how: Answer,
    /// Your answer (not your staff's).
    pub yours: bool,
    /// Chances since his last ball, and his balls by then.
    pub chances: u16,
    pub balls: u16,
}

/// Every staff's answer in the checks (`ball_check`), in place of its own
/// (`choose`): 1 feed, 2 word, 3 keep, 4 waiting takes nothing from him.
#[cfg(feature = "debug")]
pub static FORCE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

#[cfg(feature = "debug")]
pub fn forced() -> u8 {
    FORCE.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(not(feature = "debug"))]
pub fn forced() -> u8 {
    0
}
