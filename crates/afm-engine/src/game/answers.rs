//! How a defense answers the offense in front of it today (section 12,
//! topic 12's "AI defenses adjust").
//!
//! A defense had one answer to a run that kept gaining: it swapped two-high
//! coverages for one-high ones, about ten times as hard as real defenses do,
//! and the safety it brought down stood 8 yards deep, outside the box. No
//! call put another man in the box, so a front saw the same box whatever the
//! offense ran and however well it ran it.
//!
//! Real NFL defenses (nflverse play-by-play with participation, 2022-25,
//! 101,952 snaps; `data/real-world/run_answers.json`, `scripts/run_answers.py`),
//! each team's season, the down, the distance, the score, the receivers and
//! the box so far today held:
//!
//! - They answer how often they are run on first: 10 points more runs than
//!   the usual brings 0.055 men into the box and takes 0.028 defensive backs
//!   off the field.
//! - Then how well: a yard a carry more over the last eight runs brings
//!   0.008 men into the box and takes 0.4 points off the two-high share.
//! - A pass that hurts them empties it: 0.1 EPA a dropback more takes 0.009
//!   men out.
//!
//! So a coordinator reads three things of today's game (`Today`) and moves
//! three things a little: the strong safety walking down into the box
//! (`safety_down`), the fifth and sixth backs (`backs_lean`) and the
//! two-high shells (`shell_lean`). How fast and how far is his Adaptation.
//! His Reading decides what he takes from a long run: a sharp one sees one
//! missed tackle, a poor one sees a run he can't stop. The man he brings
//! down wins or loses his snap on the field like anyone else, and the grass
//! he left is there to throw into.
//!
//! The box he plans for this opponent before kickoff is `box_plan`, the
//! base all of this moves from.
//!
//! Sized on the NFL test league with the same fit on its own snaps
//! (`match_check`, `AFM_GASH`; the results in `docs/match-engine.md`, "Defenses
//! answer the run"). Proposed, not confirmed.

use super::calling::{DefCtx, Memory, Situation};
use super::roster::Caller;
use crate::rng::clamp;

/// How many of their last runs a staff reads for how well they run.
pub const RECENT: usize = 8;

/// What a coordinator makes of today's game, each already times how quickly
/// he adjusts (Adaptation, 0 to 1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Today {
    /// The share of plays they run past what the film said.
    pub share: f64,
    /// Yards a carry past the typical carry over their last `RECENT` runs.
    pub run: f64,
    /// EPA a dropback.
    pub pass: f64,
}

/// The typical carry in yards with a long one cut as a staff cuts it: the
/// NFL's and below it (the NFL and FBS test leagues, 4.4 and 4.85; the high
/// schools' 5.6 reads as a run that works a little).
const TYPICAL_CARRY: (f64, f64) = (4.4, 4.9);

/// Where a coordinator cuts a long run before he averages it: 25 yards, half
/// a yard less for each point of his Reading.
const LONG_RUN: (f64, f64) = (25.0, 0.5);

/// Snaps' worth of "nothing new yet" each read starts from.
const SHARE_PRIOR: f64 = 10.0;
const RUN_PRIOR: f64 = 4.0;
const PASS_PRIOR: f64 = 10.0;

impl Today {
    pub fn read(mem: &Memory, c: &Caller, college: bool) -> Today {
        let plays = mem.opp_game_plays;
        if plays < 1.0 {
            return Today::default();
        }
        let sharp = clamp(c.adaptation / 20.0, 0.0, 1.0);
        let dropbacks = (plays - mem.opp_runs).max(0.0);
        // What the film and the scheme said they would run.
        let film = 1.0 - (mem.opp_pass - dropbacks + 2.0) / (mem.opp_plays - plays + 4.0);
        let share = (mem.opp_runs - film * plays) / (plays + SHARE_PRIOR);
        let cut = LONG_RUN.0 - LONG_RUN.1 * c.reading;
        let typical = if college { TYPICAL_CARRY.1 } else { TYPICAL_CARRY.0 };
        let run = mem.opp_run_log.iter().map(|&y| (y as f64).min(cut) - typical).sum::<f64>()
            / (mem.opp_run_log.len() as f64 + RUN_PRIOR);
        let pass = mem.opp_pass_epa / (dropbacks + PASS_PRIOR);
        Today { share: sharp * share, run: sharp * run, pass: sharp * pass }
    }
}

/// The strong safety in the box, on the log odds, on a down as likely to be
/// a run as the level's typical one, by the offense's receivers (one or
/// none, two, three or more), in a call that brings him down.
const DOWN_BASE: [f64; 3] = [-2.5, -1.35, -0.7];
/// How far his guess on run or pass moves it (`guess::Guess::call`, by how
/// hard he acts on it, `guess::acts`): the down, the distance, the score and
/// the clock are all in the guess. Real boxes against three receivers move
/// 0.53 a log odd by the situation and 0.59 by the look; the test league's,
/// whose nickel is in the box on 9% of snaps whatever is called, 0.71 and
/// 0.63 (proposed, not confirmed).
const DOWN_GUESS: f64 = 1.1;
/// Third and fourth down with two or less to go on top: the yard matters
/// more than the guess.
const DOWN_LATE_SHORT: f64 = 0.4;
/// The hitter read and your plan's line ("a safety down in the box").
const DOWN_HITTER: f64 = 0.15;
const DOWN_PLAN: f64 = 1.5;
/// And today: how much they run, how well, and how well they throw.
const DOWN_SHARE: f64 = 6.5;
const DOWN_RUN: f64 = 0.22;
const DOWN_PASS: f64 = 1.2;

/// The chance the coordinator walks the strong safety down into the box, in
/// a call that has him down (`DefCall::loaded`). Inside the 10 the short
/// field already holds the backs there.
pub fn safety_down(mem: &Memory, sit: &Situation, receivers: usize, ctx: &DefCtx, today: &Today, guess: f64) -> f64 {
    if sit.yardline_100 <= 10.0 {
        return 0.0;
    }
    let mut l = DOWN_BASE[receivers.clamp(1, 3) - 1] + DOWN_GUESS * guess;
    if sit.down >= 3 && sit.togo <= 2.0 {
        l += DOWN_LATE_SHORT;
    }
    l += DOWN_HITTER * ctx.hitter;
    l += DOWN_SHARE * today.share + DOWN_RUN * today.run - DOWN_PASS * today.pass;
    if mem.plan.box_up {
        l += DOWN_PLAN;
    }
    l += mem.plan.load;
    (1.0 - sit.def_ease) / (1.0 + (-l).exp())
}

/// How far today moves the odds of a fifth back on the field: heavier men
/// against a run they see more of, or can't stop, lighter against a pass.
const BACKS: Today = Today { share: -6.0, run: -0.12, pass: 1.4 };

pub fn backs_lean(today: &Today, plan: &super::calling::Plan) -> f64 {
    BACKS.share * today.share + BACKS.run * today.run + BACKS.pass * today.pass + plan.light
}

/// How far today's runs move the two-high shells, on the log of their
/// weight, from a constant that holds the league's two-high share at real
/// (42% of NFL dropbacks) beside `shell_mix`.
const SHELL_RUN: f64 = -0.08;
const SHELL_HOLD: f64 = -0.25;

pub fn shell_lean(today: &Today, plan: &super::calling::Plan) -> f64 {
    SHELL_HOLD + SHELL_RUN * today.run + plan.high
}

/// The box a coordinator plans for this opponent before kickoff (section
/// 12, "set the box for each opponent"), on the log odds of the strong
/// safety walking down (`Plan::load`), of a fifth back (`Plan::light`) and
/// on the two-high shells' weight (`Plan::high`).
///
/// Real NFL defenses set a good part of their box for the game in front of
/// them (nflverse with participation, `data/real-world/box_plan.json`,
/// `scripts/box_plan.py`). Past both teams' seasons and the situation, a
/// game's box spreads 0.139 men from game to game (2022, the box from Next
/// Gen Stats' tracking; from 2023 FTN's charters count it game by game and
/// both defenses of one game move together, a charter's own count), its
/// backs on the field
/// 0.138 and its two-high share 0.078; the box so far today carries on at
/// 0.58 of itself. None of it carries to the same defense's next game or to
/// a rematch, and how the two teams' run and pass games match up explains
/// none of it: it is the week's own plan. Against an offense, the box it
/// sees follows how much it throws: 0.0086 men fewer for each point it
/// throws past the situation, and a little its run and pass games' worth.
/// A heavier box comes with fewer backs (-0.40) and fewer two-high shells
/// (-0.57), and a nickel plan often walks the safety down to keep the box.
///
/// So the coordinator reads two things of the opponent: how much more than
/// the league they threw on their film's downs (`pass_lean`, a share), and
/// how much more their men gain running than throwing as the roster table
/// prices them (`gap`, its yards a call over the typical team's, run calls'
/// mean less pass calls'). Then he makes his week's call on the box, his
/// personnel and his shell, each wider the more creative he is. Sized on
/// the NFL test league against the real numbers above (proposed, not
/// confirmed): before it, the box spread 0.072 men from game to game, the
/// backs 0.040 and the shells 0.037, and an offense's box 0.0032 men a
/// point of pass lean.
pub fn box_plan(pass_lean: f64, gap: f64, c: &Caller, rng: &mut crate::rng::Rng) -> (f64, f64, f64) {
    let own = PLAN_OWN.0 + PLAN_OWN.1 * c.creativity.clamp(0.0, 20.0);
    let read = -PLAN_PASS * pass_lean + PLAN_GAP * gap;
    let light = -PLAN_BACKS * read + rng.normal(0.0, PLAN_LIGHT * own);
    let load = read + rng.normal(0.0, PLAN_BOX * own) + PLAN_WITH * light;
    let high = rng.normal(0.0, PLAN_HIGH * own);
    (load, light, high)
}

/// The log odds of the safety down for a share of their plays thrown past
/// the league's, and for a yard a call more on runs than passes.
const PLAN_PASS: f64 = 10.0;
const PLAN_GAP: f64 = 0.7;
/// Against a heavier read, a little less of the fifth back.
const PLAN_BACKS: f64 = 0.3;
/// The week's own call, on the log odds of the safety down and of the fifth
/// back and on the two-high weight, at creativity 10.
const PLAN_BOX: f64 = 1.1;
const PLAN_LIGHT: f64 = 1.2;
const PLAN_HIGH: f64 = 0.35;
/// A nickel plan walks the safety down with it: a fifth back takes a man
/// out of the box (0.9 of one on the test league), and real plans keep
/// most of it.
const PLAN_WITH: f64 = 1.1;
/// How wide his week's call is by his creativity: 0.5 at 0, 1 at 10, 1.5
/// at 20.
const PLAN_OWN: (f64, f64) = (0.5, 0.05);
