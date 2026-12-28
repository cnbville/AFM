//! The sideline's call on a hurt man, read by the staff and the game
//! (`GAPS.md`, "The sideline call reads the injury and his toughness
//! only"; engine gaps item 3 built the call itself, `flow::apply_injuries`).
//!
//! A real sideline decides in three steps (Creighton et al. 2010, the
//! return-to-play model): the trainers and team doctors read how bad it is,
//! as well as their skill and their tools let them (no MRI on a sideline),
//! weigh what going back risks, and then what the day asks: a playoff game
//! or a close one late raises what they will accept, and so does his own
//! wish to go back. The head coach then puts a cleared man back in, or
//! holds him out when the game is decided. Until section 9 gives you the
//! call (`docs/design/game-day.md`, topic 7) it is every staff's, yours
//! included. Every size here is proposed, not confirmed.

use super::flow::{BACK_A, BACK_B, BACK_TOUGH};
use super::garbage;
use crate::player::Level;
use crate::rng::clamp;
use crate::same::Same;

/// The log spread of the level's typical game-day staff's read of how long
/// an injury will keep him out (the read is the truth times e to the spread
/// times a normal draw, as likely too long as too short): the NFL's team
/// doctors with a sideline tent (since 2017) and X-rays at the stadium 0.25,
/// FBS's team physicians and trainers 0.3, FCS 0.35, the small colleges'
/// thinner staffs 0.4, and high school 0.6, where about a third of public
/// schools have a full-time athletic trainer and a third none (Pryor et al.
/// 2015), so a coach often makes the call on the kid's word.
pub fn level_spread(level: Level) -> f64 {
    match level {
        Level::NFL => 0.25,
        Level::FBS => 0.3,
        Level::FCS => 0.35,
        Level::SmallCollege => 0.4,
        Level::HS => 0.6,
    }
}

/// Each point of a team's game-day medical staff over the level's typical
/// department (`GameTeam::medical`) tightens its read by 6%: a staff 5
/// points better reads within three quarters of the level's spread, one 5
/// points worse a third wider (a high school with no athletic trainer is
/// about 4 under the typical school, so its coach's read is 0.76).
pub const READ_STAFF: f64 = 0.06;

/// A plain regular-season game's stakes (`talk::stakes`): there the call
/// is engine gaps item 3's, on the staff's own read of the injury.
pub const PLAIN: f64 = 0.25;

/// How much the day's stakes over a plain game raise the staff's tolerance
/// for sending a man back, in log odds a unit of stakes: a playoff game
/// (stakes 0.8 to 1) about +0.7 to +0.9, a close game late in a plain one
/// up to +0.5. The day moves a call less than how bad it is (Shultz et al.
/// 2013: 67 team doctors weighed the injury and its risk above the game's
/// importance and the pressure from coaches and the player): a man the
/// staff reads at four days goes back about half the time in a plain game
/// and two times in three in a playoff game.
pub const RISK_STAKES: f64 = 1.2;

/// How much the stakes over a plain game raise his own wish to play
/// through it without leaving the field: about 11 in a hundred more in a
/// playoff game, up to 8 late in a close plain one.
pub const PLAY_ON_STAKES: f64 = 0.2;

/// The staff's eye on a man playing hurt: each point over the typical
/// department makes a week he will miss count 4% more against his playing
/// on (a staff that sees the limp pulls him to be looked at).
pub const EYE_STAFF: f64 = 0.04;

/// Each point of the staff over the typical department catches 8% more of
/// the concussions its level's protocol misses (`Concussion::caught`): a
/// high school with a full-time athletic trainer (about 3.5 points over
/// the typical school) misses about a quarter fewer than the typical
/// school, one with none (about 4 under) two fifths more.
pub const CATCH_STAFF: f64 = 0.08;

/// The staff's points as the reads take them: a team's department sits
/// within about 10 points of its level's typical one.
fn pts(points: f64) -> f64 {
    clamp(points, -10.0, 10.0)
}

/// The spread of a team's read of an injury: the level's, tightened or
/// widened by its staff's `points` over the level's typical department.
pub fn read_spread(level: Level, points: f64) -> f64 {
    clamp(level_spread(level) * (-READ_STAFF * pts(points)).same_exp(), 0.1, 1.2)
}

/// The chance he plays on hurt, never leaving the field: engine gaps item
/// 3's (his toughness against how bad it is, `weeks` the truth he feels),
/// with the day's stakes on his wish and the staff's eye on how bad it is.
pub fn play_on(weeks: f64, tough: f64, stakes: f64, points: f64) -> f64 {
    let eye = 1.0 + EYE_STAFF * pts(points);
    clamp(0.15 + 0.035 * tough - 0.12 * eye * weeks + PLAY_ON_STAKES * (stakes - PLAIN), 0.0, 0.95)
}

/// The log odds that the staff clears a man it has looked at to go back
/// in: engine gaps item 3's call on its own read (`read` weeks, not the
/// truth), with his wish to go back (toughness) and the day's stakes over
/// a plain game.
pub fn back_logit(read: f64, tough: f64, stakes: f64) -> f64 {
    BACK_A - BACK_B * read + BACK_TOUGH * (tough - 10.0) + RISK_STAKES * (stakes - PLAIN)
}

/// A chance from log odds.
pub fn logistic(x: f64) -> f64 {
    1.0 / (1.0 + (-x).same_exp())
}

/// Before a level's concussion rule, the chance a diagnosed man goes back
/// in the same game: about half (`Concussion::BACK_BEFORE`, Pellman et al.
/// 2005, an average over the NFL's games), leaned by the day's stakes as
/// any other call.
pub fn back_before_rule(base: f64, stakes: f64) -> f64 {
    let b = clamp(base, 1e-6, 1.0 - 1e-6);
    logistic((b / (1.0 - b)).same_ln() + RISK_STAKES * (stakes - PLAIN))
}

/// The share of concussions a team's staff catches: its level's protocol
/// rate (`Concussion::caught`), the misses cut or added to by its
/// staff's `points` over the level's typical department.
pub fn caught(rate: f64, points: f64) -> f64 {
    clamp(1.0 - (1.0 - rate) * (-CATCH_STAFF * pts(points)).same_exp(), 0.0, 1.0)
}

/// The share of men his staff cleared that the head coach holds out, at
/// the comeback read `z` (`garbage::comeback_z`, either side of it): none
/// while the game is in doubt, all once it is decided, between where a
/// leader starts playing to end the game and where he fully does (the
/// level's `garbage::Habits::ease`, from real play-by-play). An NFL team
/// up 21 at halftime holds about half of them, up 28 nearly all; the team
/// behind by as much the same.
pub fn hold(level: Level, z: f64) -> f64 {
    let (from, full) = garbage::habits(level).ease;
    clamp((z.abs() - from) / (full - from), 0.0, 1.0)
}
