//! Changing the lineup during a game (game day topics 5, 8 and 9): benching
//! a man who struggles, changing quarterbacks, sitting a back for a series
//! after he loses the ball, resting a tired starter and giving a young
//! player snaps. You do it at any stop; every staff does it by what it has
//! seen today, on the same rules.
//!
//! This file holds what a change is, what a staff keeps about each man
//! today (`Today`) and how far a man must have hurt his team before his
//! staff sits him (`score`, `need`). The game applies it (`flow`, "Changing
//! the lineup"). Every draw here is keyed, so a game nobody is pulled in
//! plays exactly as it did before.

use super::stats::{PlayRecord, PlayType};
use crate::player::Level;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::season::{key_normal, key_uniform};

/// How long a man sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Span {
    /// His unit's series: this one when it is on the field, else its next.
    Series,
    /// The rest of the game, unless he is put back.
    #[default]
    Game,
}

/// Why he comes out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Why {
    /// He is hurting the team.
    #[default]
    Struggling,
    /// He lost the ball.
    Fumble,
    /// A personal foul.
    Foul,
    /// A breather.
    Rest,
    /// The man coming in gets a look.
    Look,
}

impl Why {
    /// Coming out for this is a benching, to him and to the room.
    pub fn benching(self) -> bool {
        matches!(self, Why::Struggling | Why::Fumble | Why::Foul)
    }
}

/// A change of the lineup during a game (`live::Input::Lineup`). Players by
/// their ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Change {
    /// `out` sits; `inn` takes his place and his job, or the next man up
    /// when it names nobody.
    Swap { out: u32, inn: Option<u32>, span: Span, why: Why },
    /// A man who was sat goes back in.
    Back { id: u32 },
    /// Your answer to your staff's offer to sit him: he stays in.
    Keep { id: u32 },
}

/// A change your staff wants, waiting for you at a stop. Without an answer
/// your staff makes it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Offer {
    pub out: u32,
    pub inn: Option<u32>,
    pub span: Span,
    pub why: Why,
    /// What he has done today, for the card.
    pub today: Today,
}

/// One change of the lineup during a game, on the game's record: what the
/// story, the man's mood and his trust read afterwards.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Note {
    /// 0 home, 1 away.
    pub team: u8,
    pub out: u32,
    pub inn: Option<u32>,
    pub why: Why,
    pub span: Span,
    /// The last play before it, and the quarter.
    pub play: u32,
    pub quarter: u8,
    /// You made it yourself (a staff's offer you let stand isn't yours).
    pub yours: bool,
    /// How much he had earned it by then, 0-1 (`earned`).
    pub earned: f32,
    /// The last play before he went back in; none if he never did.
    pub back: Option<u32>,
}

/// A man in the lineup picker, at a stop.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Man {
    pub id: u32,
    pub pos: Position,
    /// His place on the position's list now, 0 first.
    pub rank: u8,
    pub starter: bool,
    /// 0-1, what he has left.
    pub energy: f32,
    pub state: State,
    /// His day so far.
    pub today: Today,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum State {
    /// He can play.
    Up,
    /// Sat during this game.
    Sat,
    /// Hurt, thrown out or held out.
    Out,
    /// Resting because the game is decided.
    Resting,
}

/// What a staff has seen of a man today.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Today {
    pub dropbacks: u16,
    pub attempts: u16,
    pub completions: u16,
    pub interceptions: u8,
    /// Times he went down with the ball, and hits as he threw it.
    #[serde(default)]
    pub sacks: u8,
    #[serde(default)]
    pub hits: u8,
    /// Expected points his dropbacks have been worth.
    pub epa: f32,
    /// Balls he lost.
    pub fumbles: u8,
    /// Throws at him in coverage, the catches, their yards, and the
    /// expected points they were worth to the offense.
    pub targets: u8,
    pub allowed: u8,
    pub yards: i16,
    pub burned: f32,
    pub busts: u8,
    pub missed_tackles: u8,
    pub personal_fouls: u8,
    pub drops: u8,
    pub sacks_allowed: u8,
    pub pressures_allowed: u8,
}

/// Something a play adds to a man's day.
type Adds<'a> = &'a dyn Fn(&mut Today);

/// Reads one play into the men it touched. `man` finds a player's line of
/// today by his id.
pub fn read(r: &PlayRecord, man: &mut dyn FnMut(u32, Adds)) {
    for &(kind, _, id, _, accepted) in &r.penalties {
        if accepted && kind.personal() {
            man(id, &|t| t.personal_fouls += 1);
        }
    }
    if r.nullified {
        return;
    }
    if r.fumble_lost
        && let Some(f) = r.fumbled
    {
        man(f, &|t| t.fumbles += 1);
    }
    if matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)
        && let Some(qb) = r.passer
    {
        let threw = r.kind == PlayType::Pass;
        man(qb, &|t| {
            t.dropbacks += 1;
            t.epa += r.epa as f32;
            t.attempts += threw as u16;
            t.completions += (threw && r.complete) as u16;
            t.interceptions += (threw && r.interception) as u8;
            t.sacks += (r.kind == PlayType::Sack) as u8;
            t.hits += (threw && !r.hits.is_empty()) as u8;
        });
    }
    if r.kind == PlayType::Pass
        && !r.throw_away
        && let Some(d) = r.defender
    {
        man(d, &|t| {
            t.targets += 1;
            t.burned += r.epa as f32;
            if r.complete {
                t.allowed += 1;
                t.yards += r.yards as i16;
            }
        });
    }
    if r.drop
        && let Some(id) = r.target
    {
        man(id, &|t| t.drops += 1);
    }
    for &id in &r.busts {
        man(id, &|t| t.busts += 1);
    }
    for &(id, _) in &r.missed_tackles {
        man(id, &|t| t.missed_tackles += 1);
    }
    // A lost pass block on a man first near the passer or home: the price
    // (`harm`) was sized on these, not on every hurry and hit.
    for &(b, d, .., gave) in &r.blocks {
        let sack = r.sackers.contains(&d);
        if gave && (sack || r.pressures.contains(&d)) {
            man(b, &|t| {
                t.sacks_allowed += sack as u8;
                t.pressures_allowed += 1;
            });
        }
    }
}

impl Today {
    /// What he has cost his team today, in points: a passer's lost expected
    /// points, a cover man's allowed ones, and the staff's own price on
    /// what the film shows (a bust, a missed tackle, a drop, a sack or a
    /// pressure given up, a personal foul; proposed, not confirmed).
    pub fn harm(&self, pos: Position) -> f64 {
        if pos == Position::QB {
            return -self.epa as f64;
        }
        let cover = matches!(pos, Position::CB | Position::S | Position::LB);
        self.fumbles as f64 * 3.0
            + if cover { self.burned as f64 } else { 0.0 }
            + self.busts as f64
            + 0.5 * self.missed_tackles as f64
            + 1.2 * self.drops as f64
            + 1.5 * self.sacks_allowed as f64
            + 0.3 * self.pressures_allowed as f64
            + 1.5 * self.personal_fouls as f64
    }

    /// How much he has earned a seat on the bench, 0-1: the points he has
    /// cost against what the men who really get pulled cost theirs (a
    /// quarterback about 6: 19 dropbacks at -0.29, nflverse 2021-25).
    pub fn earned(&self, pos: Position) -> f64 {
        clamp(self.harm(pos) / if pos == Position::QB { 6.0 } else { 5.0 }, 0.0, 1.0)
    }
}

/// The moment a staff looks at its lineup.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub level: Level,
    pub halftime: bool,
    pub quarter: u8,
    /// Points ahead (behind below 0).
    pub margin: i32,
    /// The head coach's job is on the line.
    pub hot_seat: bool,
    /// Head coach's game management and strictness, 1-20.
    pub gm: f64,
    pub strict: f64,
    /// The game's own key.
    pub seed: u64,
    /// Changes his staff has already made at quarterback today.
    pub changes: u8,
}

/// A staff's day of a passer weighs like this many dropbacks he hasn't
/// played: one dropback swings 1.3 expected points and a passer's true day
/// only 0.15, so even a sharp coach has seen little by halftime.
const DROPBACKS_SURE: f64 = 100.0;
/// Expected points a dropback one rating point is worth.
const EPA_POINT: f64 = 0.02;
/// Dropbacks before anyone changes quarterbacks (the real men pulled had
/// five or more).
pub const QB_LOOK: u16 = 5;

/// How far his staff leans to pulling the quarterback, in rating points:
/// what today says he is under his level, what the moment adds, less how
/// much better than the backup he is as this coach sees it.
pub fn qb_score(t: &Today, gap: f64, l: &Look) -> f64 {
    let n = t.dropbacks as f64;
    let today = -(t.epa as f64) / (n + DROPBACKS_SURE) / EPA_POINT;
    let moment = match l.margin {
        m if m > 0 => -5.0,
        0 => -2.5,
        _ => 0.0,
    };
    // The game plan is still his early on, halftime is when a staff sits
    // down with it, and late there is no time left to wait.
    let when = match l.quarter {
        _ if l.halftime => 2.5,
        ..=1 => -5.0,
        2 => -4.0,
        3 => 0.0,
        _ => 3.0,
    };
    let job = if l.hot_seat { 1.0 } else { 0.0 };
    today + moment + when + job - seen_gap(gap, l, 1)
}

/// The gap to the man behind him as this coach reads it: a sharper one is
/// closer to the truth.
fn seen_gap(gap: f64, l: &Look, who: u64) -> f64 {
    gap + 3.0 * (1.4 - l.gm / 20.0) * key_normal(l.seed ^ 0x9A11_6A90, who)
}

/// How far this coach has to be pushed today before he changes
/// quarterbacks. Fitted with `pull_check` to the real healthy changes in a
/// live game: 0.8% of NFL team games (nflverse 2021-25) and about 4% of
/// FBS (cfbfastR 2022-24; high school at college's; proposed, not
/// confirmed).
pub fn qb_need(l: &Look, team: usize) -> f64 {
    let mid = match l.level {
        Level::NFL => QB_NEED[0],
        _ => QB_NEED[1],
    };
    mid + QB_NEED_SPREAD * key_normal(l.seed ^ 0x9A11_0B0B, team as u64) + 12.0 * l.changes as f64
}
const QB_NEED: [f64; 2] = [24.0, 16.0];
/// How far apart staffs sit in it: what the week, the room and the plan with
/// him say that no rating holds.
const QB_NEED_SPREAD: f64 = 10.0;

/// How far his staff leans to sitting anyone else: what he has cost since
/// it last looked at him (`harm`), less how much worse the next man is.
pub fn score(harm: f64, gap: f64, l: &Look, id: u32) -> f64 {
    harm + 0.1 * (l.strict - 10.0) + if l.halftime { 0.5 } else { 0.0 } - 0.2 * seen_gap(gap, l, id as u64)
}

/// How much he has to cost before his staff sits him today. Fitted with
/// `pull_check` to how often a healthy full-time starter loses his place
/// in a close NFL game (snap counts 2021-25, an upper bound: corners 1.9%,
/// safeties 1.2%, linebackers and receivers 0.9%, linemen 0.7%; proposed,
/// not confirmed: about half of each).
pub fn need(pos: Position, l: &Look, id: u32) -> f64 {
    let mid = match pos {
        Position::CB | Position::OT => 11.5,
        Position::S => 11.0,
        Position::IOL => 9.7,
        Position::LB => 8.5,
        Position::RB => 7.8,
        Position::TE => 7.0,
        Position::WR => 6.9,
        Position::EDGE => 6.0,
        _ => 5.0,
    };
    mid + key_normal(l.seed ^ 0x9A11_4EED, id as u64)
}

/// Sitting a runner for a ball he lost. A lead back who loses one in a
/// close game never carries again in 7.6% of games (1.3% after one his
/// team got back) and misses his team's next series 33% of the time (18%;
/// nflverse 2021-25): about 6% sit the game and 15% a series more. A strict
/// coach does it more, a much worse backup makes it rarer, a second one
/// four times as likely; a receiver, tight end or returner half as often
/// (proposed, not confirmed).
pub fn fumble(pos: Position, gap: f64, balls: u8, l: &Look, id: u32) -> Option<Span> {
    let mut p = (1.0 + 0.06 * (l.strict - 10.0)) * (-(gap - 4.0) / 14.0).same_exp().clamp(0.4, 1.6);
    if pos != Position::RB {
        p *= 0.5;
    }
    if balls >= 2 {
        p *= 4.0;
    }
    let u = key_uniform(l.seed ^ 0x9A11_FB01, (id as u64) << 8 | balls as u64);
    match u {
        u if u < (0.06 * p).min(0.6) => Some(Span::Game),
        u if u < (0.21 * p).min(0.9) => Some(Span::Series),
        _ => None,
    }
}

/// Sitting a man a series for a personal foul: one in ten under an average
/// coach, more the stricter he is, and twice that for a second (proposed,
/// not confirmed).
pub fn foul(count: u8, l: &Look, id: u32) -> bool {
    let p = 0.1 * (1.0 + 0.1 * (l.strict - 10.0)) * if count >= 2 { 2.0 } else { 1.0 };
    key_uniform(l.seed ^ 0x9A11_F0F0, (id as u64) << 8 | count as u64) < p
}
