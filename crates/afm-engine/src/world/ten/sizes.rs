//! Every size of the coach system in one place: what one point of each of
//! the ten attributes does, how fast they grow, and how strong the
//! Headhunter's two abilities are. Change a number here and it changes
//! everywhere. All of it is proposed, not confirmed: Cain tunes it.
//!
//! One scale serves every level. A size that gives an amount a man can see
//! (points of error, half weeks, percent of a price) counts from an ordinary
//! 10. A size that would move a whole league's average (growth, flags) counts
//! from the level's typical coach, so an NFL full of good coaches still draws
//! the flags the real NFL draws; one more point is worth the same anywhere.

use super::super::coach::Group;
use super::ATTRS;
use crate::rng::clamp;

/// An ordinary coach.
pub const ORDINARY: f64 = 10.0;

// ---- What the ten add up to ------------------------------------------------

/// What each of the ten counts in a head coach's overall strength, in
/// `Attr::ALL`'s order. They add up to 1.
pub const HEAD_COACH: [f64; ATTRS] = [0.05, 0.075, 0.0, 0.3, 0.125, 0.15, 0.1, 0.05, 0.1, 0.05];

/// What brings players in: trust first, then judging right and paying.
pub const RECRUIT_TRUST: f64 = 0.5;
pub const RECRUIT_JUDGE: f64 = 0.25;
pub const RECRUIT_PAY: f64 = 0.25;

// ---- Evaluation -----------------------------------------------------------------

/// How wrong his read of a man is, against an ordinary coach's: 15 points
/// off at 5, 10 at 10, 4 at 16, so one more point is one point closer.
pub fn misread(evaluation: f64) -> f64 {
    clamp((20.0 - evaluation) / 10.0, 0.1, 1.9)
}

// ---- Preparation and Adjustments ----------------------------------------------

/// What each coordinator's Preparation adds to his head coach's, and what
/// the Adjustments of the man calling a side add.
pub const STAFF_PREPARES: f64 = 0.35;
pub const STAFF_ADJUSTS: f64 = 0.35;

// ---- A man's own room --------------------------------------------------------

/// What knowing a room adds to his Player Development there: the room he
/// came up in, the rest of his side of the ball, the other side. It
/// averages to nothing over a staff's rooms.
pub const OWN_ROOM: f64 = 3.0;
pub const OWN_SIDE: f64 = 0.3;
pub const OTHER_SIDE: f64 = -1.0;

pub fn familiar(came_up: Group, g: Group) -> f64 {
    if g == came_up {
        OWN_ROOM
    } else if g != Group::Specialists && g.offense() == came_up.offense() {
        OWN_SIDE
    } else {
        OTHER_SIDE
    }
}

// ---- How you grow --------------------------------------------------------------

/// The points a full working week teaches, shared over all ten by what you
/// did. One attribute worked every week goes from 10 to 16 in about three
/// years; everything left to your staff gains about half a point a year in
/// each.
pub const WEEK_LEARNS: f64 = 0.14;
/// What every attribute learns from a week on the job without your doing
/// anything for it, in stretches of work.
pub const WEEK_BASE: f64 = 1.0;
/// Stretches of the same work after which another teaches half as much.
pub const WEEK_FULL: f64 = 6.0;
/// The most a week's share is worth, far below 20.
pub const ROOM_MOST: f64 = 1.3;
/// A week without a job, against one with.
pub const OUT_OF_WORK: f64 = 0.33;
/// What a big story or a chase that paid is worth, in stretches of work.
pub const LIVED: f64 = 8.0;

// ---- The Headhunter -------------------------------------------------------------

/// Where a Headhunter starts, in `Attr::ALL`'s order: high in Evaluation,
/// Relationships and Negotiation, low in Scheme and Game Management.
pub const HEADHUNTER_START: [f64; ATTRS] = [14.0, 14.0, 13.0, 10.0, 11.0, 7.0, 10.0, 9.0, 6.0, 10.0];
