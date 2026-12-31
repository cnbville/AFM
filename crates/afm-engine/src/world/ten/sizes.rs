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
use super::{ATTRS, Attr};
use crate::rng::clamp;
use crate::same::Same;

/// An ordinary coach.
pub const ORDINARY: f64 = 10.0;

/// A size, or what a check tries in its place without a build
/// (`AFM_TEN_TRY="GROWS=0.1,FIRST_CALL=0.09"`; trial tooling only).
pub(crate) fn tried(name: &str, as_is: f64) -> f64 {
    #[cfg(feature = "debug")]
    {
        use std::collections::HashMap;
        static TRIED: std::sync::OnceLock<HashMap<String, f64>> = std::sync::OnceLock::new();
        let tried = TRIED.get_or_init(|| {
            let v = std::env::var("AFM_TEN_TRY").unwrap_or_default();
            v.split(',')
                .filter_map(|x| x.split_once('='))
                .filter_map(|(k, x)| Some((k.to_string(), x.parse().ok()?)))
                .collect()
        });
        if let Some(&x) = tried.get(name) {
            return x;
        }
    }
    let _ = name;
    as_is
}

// ---- Two scales -----------------------------------------------------------------

/// How much higher the world's formulas read a coach than his ten say. They
/// were measured on worlds whose head coaches sat around 15 to 17, so on
/// that scale nearly every man in the NFL was "OP" and nothing told a good
/// one from an ordinary one. The ten put the ordinary head coach at 10 to
/// 12; `measured` gives the older formulas the number they were sized on.
/// Evaluation sat lower there, so it moves less.
pub const MEASURED_OVER: f64 = 5.0;
pub const MEASURED_OVER_EVALUATION: f64 = 3.0;
/// Under this the two scales run together to 1.
const LOW: f64 = 3.0;

fn over(a: Attr) -> f64 {
    if a == Attr::Evaluation { MEASURED_OVER_EVALUATION } else { MEASURED_OVER }
}

/// One of the ten as the world's formulas read it.
pub fn measured(a: Attr, v: f64) -> f64 {
    let up = over(a);
    if v >= LOW { v + up } else { 1.0 + (v - 1.0) * (LOW + up - 1.0) / (LOW - 1.0) }
}

/// The way back: one of the ten from a number on the formulas' scale.
pub fn from_measured(a: Attr, m: f64) -> f64 {
    let up = over(a);
    if m >= LOW + up { m - up } else { 1.0 + (m - 1.0) * (LOW - 1.0) / (LOW + up - 1.0) }
}

/// The same from a file of before the ten, where 20 was a wall the best
/// stood at: its last three points open up again.
pub fn from_file(a: Attr, m: f64) -> f64 {
    let v = from_measured(a, m);
    let top = 17.0 - over(a);
    if v > top { top + (v - top) * 4.0 / 3.0 } else { v }
}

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

/// The reader of players who misses as he does (`scouting::file::sharp`): a
/// scout's rating moves a read 4% a point, his Evaluation 9%. An FBS
/// staff's usual 11 reads as well as its coaches always did (14.5).
pub fn reads_as(evaluation: f64) -> f64 {
    (1.4 - 0.9 * misread(evaluation)) / 0.04
}

// ---- Relationships --------------------------------------------------------------

/// The weeks until a man trusts him: 8.5 at 5, 6 at 10, 3 at 16.
pub fn weeks_to_trust(relationships: f64) -> f64 {
    clamp(11.0 - 0.5 * relationships, 1.0, 10.5)
}
/// How fast trust in him grows, against an ordinary coach's: 0.7 at 5, 1 at
/// 10, 2 at 16.
pub fn trust_speed(relationships: f64) -> f64 {
    clamp(weeks_to_trust(ORDINARY) / weeks_to_trust(relationships), 0.5, 4.0)
}

// ---- Negotiation ----------------------------------------------------------------

/// What he pays for a man against the market: 10% more at 5, the market at
/// 10, 12% less at 16.
pub fn price(negotiation: f64) -> f64 {
    clamp(1.0 - 0.02 * (negotiation - ORDINARY), 0.6, 1.3)
}

// ---- Player Development ---------------------------------------------------------

/// How much more of a year's learning a player keeps for each point of his
/// head coach's Player Development.
pub const GROWS: f64 = 0.2;
/// The year's learning under a head coach `points` better at it than the
/// level's usual one (fewer than none for a worse one, who holds his players
/// back by a share a point: every point counts and nobody goes backward).
pub fn growth(points: f64) -> f64 {
    let by = crate::tune::get("GROWS", GROWS) * points;
    if by > 0.0 { (1.0 + by).min(3.5) } else { by.same_exp() }
}

/// The points that make a year's learning `times` what it is under the usual
/// coach: `growth` read backward.
pub fn points_for(times: f64) -> f64 {
    let size = crate::tune::get("GROWS", GROWS);
    if size <= 0.0 {
        0.0
    } else if times > 1.0 {
        (times - 1.0) / size
    } else {
        times.max(1e-6).same_ln() / size
    }
}

/// What a young college starter gains in two years under the usual FBS head
/// coach, and that coach's Player Development (`ten_check grow`, `world`).
pub const TWO_YEARS: f64 = 5.5;
pub const TWO_YEARS_UNDER: f64 = 11.5;
/// A young college starter rated 60 after two years with him, for the
/// screens: what `GROWS` comes to.
pub fn after_two_years(development: f64) -> f64 {
    60.0 + TWO_YEARS * growth(development - TWO_YEARS_UNDER)
}

// ---- Game Management ------------------------------------------------------------

/// How often the advice on your screen is right in a hard decision: 8 of 20
/// at 5, 13 at 10, 19 at 16.
pub fn advice_right(game_management: f64) -> f64 {
    clamp((3.0 + game_management) / 20.0, 0.25, 1.0)
}
/// A decision is hard when its two best choices are this close in win
/// chance; anybody sees the rest.
pub const HARD: f64 = 0.06;

// ---- Leadership ----------------------------------------------------------------

/// The days a team carries a loss: 12 at 5, 7 at 10, 1 at 16.
pub fn days_over_a_loss(leadership: f64) -> f64 {
    clamp(17.0 - leadership, 1.0, 16.0)
}
/// What a loss weighs on the team until then, on the season's feel (-1 to 1).
pub const LOSS_WEIGHS: f64 = 0.25;

// ---- Scheme --------------------------------------------------------------------

/// How many of his 22 starters fit what he runs: 7 at 5, 12 at 10, 18 at 16.
pub fn starters_that_fit(scheme: f64) -> f64 {
    clamp(2.0 + scheme, 3.0, 22.0)
}
/// What fitting is worth to a man on the field, in rating points on his
/// skills and his reads (never his body).
pub const FIT_POINTS: f64 = 3.0;

// ---- Discipline ----------------------------------------------------------------

/// The flags his team draws a game: 8.5 at 5, 6 at 10, 3 at 16.
pub fn flags_a_game(discipline: f64) -> f64 {
    clamp(11.0 - 0.5 * discipline, 1.0, 10.5)
}
/// The flags a team draws at its level's typical coach, in every league of
/// the real game (NFL and FBS both about 6 accepted a game).
pub const FLAGS_TYPICAL: f64 = 6.0;
/// The share of a typical team's flags his team draws: half a flag a game a
/// point about his level's typical coach.
pub fn flags(discipline: f64, typical: f64) -> f64 {
    clamp(1.0 - 0.5 * (discipline - typical) / FLAGS_TYPICAL, 0.2, 1.9)
}

// ---- Preparation and Adjustments ----------------------------------------------

/// What each coordinator's Preparation adds to his head coach's, and what
/// the Adjustments of the man calling a side add.
pub const STAFF_PREPARES: f64 = 0.35;
pub const STAFF_ADJUSTS: f64 = 0.35;
/// A play the defense knows from the week's work it reads this much sooner,
/// in seconds, and one it never saw coming as much later. It counts for the
/// plays he knows past the level's usual staff, or short of it
/// (`game::flow`, `reads_ahead`).
pub const KNOWN_SOONER: f64 = 0.5;
/// Once his staff has the answer his defense reads every play this much
/// sooner, and his offense is read as much later. It counts from his minute
/// to the level's usual one, or against him from the usual one to his.
pub const ANSWER_SOONER: f64 = 0.12;
/// The minute of the game he has the answer to what hurts him: the fourth
/// quarter at 5, halftime at 10, after one drive at 16.
pub fn answers_at(adjustments: f64) -> f64 {
    clamp(70.0 - 4.0 * adjustments, 2.0, 60.0)
}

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
/// The most one kind of work counts in a week, in stretches: the same thing
/// over and over stops teaching you.
pub const WEEK_ONE: f64 = 8.0;
/// The most a week's share is worth, far below 20.
pub const ROOM_MOST: f64 = 1.3;
/// A week without a job, against one with.
pub const OUT_OF_WORK: f64 = 0.33;
/// The week the Coach development page looks ahead with: this much work on
/// the attribute, and as much on everything else.
pub const FORECAST_ON: f64 = 12.0;
pub const FORECAST_REST: f64 = 12.0;
/// What a big story or a chase that paid is worth, in stretches of work.
pub const LIVED: f64 = 8.0;

// ---- The Headhunter -------------------------------------------------------------

/// Where a Headhunter starts, in `Attr::ALL`'s order: high in Evaluation,
/// Relationships and Negotiation, low in Scheme and Game Management.
pub const HEADHUNTER_START: [f64; ATTRS] = [14.0, 14.0, 13.0, 10.0, 11.0, 7.0, 10.0, 9.0, 6.0, 10.0];

/// First Call, college: what wanting to play for you is worth to a 3- or
/// 4-star before you have called, in appeal points. 0.14 is two steps of a
/// recruit's own feel for a school (`recruiting::FEEL_SD`).
pub const FIRST_CALL: f64 = 0.14;
/// The players who call you each week.
pub const CALLS_A_WEEK: usize = 3;
/// First Call, NFL: what it adds to your offer in a good starter's eyes. A
/// step of 0.01 is about 4% more money to a man who weighs money as most do.
pub const FIRST_CALL_NFL: f64 = 0.04;
/// A good starter: the games he started last season.
pub const GOOD_STARTS: u32 = 8;
/// First Call, second upgrade: what a teammate who comes to you is worth to
/// the man he brings.
pub const BRINGS: f64 = 0.21;
/// How far from home that teammate can live, when his own school has none
/// (they play 7-on-7 together), in miles.
pub const TEAMMATE_MILES: f64 = 60.0;
/// Not Signed Yet, college: the share of his word to another school that no
/// longer stops you once he listens.
pub const LISTENS: f64 = 0.65;
/// Not Signed Yet, NFL: how far your offer may trail the one he said yes to.
pub const LISTENS_NFL: f64 = 0.08;
/// Your coach's yes on the spot holds: nobody talks him out of it.
pub const ON_THE_SPOT: f64 = 1.5;
/// What earns the upgrades: men First Call brought you, how many of them
/// became stars, men you won after a yes to somebody else.
pub const CAME: usize = 10;
pub const MADE: usize = 5;
pub const WON: usize = 5;
