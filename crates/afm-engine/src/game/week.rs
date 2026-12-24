//! The week's plan of what a team shows: how much it leans to two and three
//! tight ends, to the gun, to motion, to man coverage and to a fifth rusher
//! against this one opponent (gap 4 of the game-day coaching read, "the
//! week's game plan doesn't change what a team does").
//!
//! A team called the same shares whoever it played: its system, its caller
//! and its men set them, and the week's plan (`calling::Plan`) held only
//! who to attack and who to help. Real NFL teams change every week
//! (nflverse play-by-play with participation and FTN's charting, 2022-25
//! regular seasons; `data/real-world/week_plan.json`,
//! `scripts/week_plan.py`): with the down, distance, field, score and
//! both teams' seasons held and snap luck taken out, a team's three-receiver
//! share moves 9.5 points from game to game, its two-tight-end share 9.9, its
//! gun 7.1 and, with a charter's own count taken out, its motion 5.7, its
//! man coverage 6.0 and its five-man rushes 5.7.
//!
//! Little of that is written on the opponent. What is: offenses go to three
//! receivers and the gun against a pass defense that gives up more, bring
//! more tight ends against a defense that blitzes, and motion more against
//! one that plays man; defenses rush five less often against an offense
//! that throws a lot. The rest is the week's own idea, new for each game.
//! So a coordinator reads those things off the film and the other side's
//! men, then makes his week's call, wider the more creative he is
//! (`own`). The box, the backs on the field and the two-high shells have
//! their own (`answers::box_plan`).
//!
//! Every size here is on the log odds, or on the log of a weight, so the
//! down, the clock and the man's own habits still rule. A plan is a lean
//! and never an order: the head coach's identity narrows it by how firm it
//! is (`WeekPlan::held`), and his standing calls (`standing`) are steered to
//! last whatever it says.

use super::calling::{Film, Lean, film_pass_expected};
use super::playbook::{Coverage, Personnel};
use super::roster::{Caller, Staff};
use super::roster_fit::DefFit;
use crate::rng::{Rng, clamp};

/// How far a staff leans this week. All zero is the staff's own habits.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct WeekPlan {
    /// The weight of the groups with more tight ends (and a fullback, less)
    /// against 11 personnel.
    pub heavy: f64,
    /// The gun on runs and throws off a run fake; a straight drop is from
    /// the gun either way.
    pub gun: f64,
    /// Motion before the snap.
    pub motion: f64,
    /// Man coverage.
    pub man: f64,
    /// A blitz call.
    pub rush: f64,
}

/// The week's own call at creativity 10, on the log odds, sized on the NFL
/// test league against the real numbers above (proposed, not confirmed).
const OWN_HEAVY: f64 = 0.45;
const OWN_GUN: f64 = 0.55;
const OWN_MOTION: f64 = 0.25;
const OWN_MAN: f64 = 0.27;
const OWN_RUSH: f64 = 0.3;

/// Two ideas that go together: a week of heavy groups is a week under
/// center (the gun's share of the tight ends' idea), and a week of man is a
/// week of blitzes.
const GUN_WITH_HEAVY: f64 = -0.3;
const RUSH_WITH_MAN: f64 = 0.55;

/// How wide his week's call is by his creativity, as the box plan's: 0.5 at
/// 0, 1 at 10, 1.5 at 20.
pub(super) fn own(c: &Caller) -> f64 {
    0.5 + 0.05 * c.creativity.clamp(0.0, 20.0)
}

/// What he reads, for one unit of each: a blitz rate or a man share off the
/// typical defense's, a yard a throw more given up than on the run, and a
/// share of plays thrown past the league's.
const HEAVY_BLITZ: f64 = 0.9;
const HEAVY_SOFT: f64 = -0.3;
const GUN_SOFT: f64 = 0.3;
const MOTION_MAN: f64 = 0.3;
const RUSH_PASS: f64 = -2.0;

/// The typical defense's blitz rate and man share on film, and the snaps of
/// it a staff's read starts from.
const TYPICAL_BLITZ: f64 = 0.24;
const TYPICAL_MAN: f64 = 0.35;
const PRIOR: f64 = 60.0;

impl WeekPlan {
    /// The plan `staff` makes for an opponent: its film this season, and
    /// its defense's men as the roster table prices them (`them`). The read
    /// is as good as his staff's film study.
    pub fn make(staff: &Staff, film: &Film, them: &DefFit, nfl: bool, rng: &mut Rng) -> WeekPlan {
        let (o, d) = (own(&staff.offense), own(&staff.defense));
        let study = clamp(staff.film_study / 20.0, 0.05, 1.0);
        let off = |seen: f64, usual: f64, n: f64| study * (seen - usual * n) / (n + PRIOR);
        let dn = film.def_snaps as f64;
        let blitz = off(film.blitz as f64, TYPICAL_BLITZ, dn);
        let man = Coverage::ALL.iter().filter(|c| c.is_man()).map(|&c| film.cov[c as usize] as f64).sum::<f64>();
        let man = off(man, TYPICAL_MAN, dn);
        let thrown = film.by_down.iter().map(|x| x[0] as f64).sum::<f64>();
        let pass = study * (thrown - film_pass_expected(film, !nfl)) / (film.off_snaps as f64 + PRIOR);
        // How much more they give up to the pass than to the run.
        let soft = study * them.dpers.iter().map(|x| (x[1] - x[0]) as f64).sum::<f64>() / them.dpers.len() as f64;
        // The week's five ideas, each new, with the two that go together.
        let mut idea = || rng.normal(0.0, 1.0);
        let (heavy, gun, motion, cover, rush) = (idea(), idea(), idea(), idea(), idea());
        let with = |r: f64, a: f64, b: f64| r * a + (1.0 - r * r).sqrt() * b;
        WeekPlan {
            heavy: HEAVY_BLITZ * blitz + HEAVY_SOFT * soft + OWN_HEAVY * o * heavy,
            gun: GUN_SOFT * soft + OWN_GUN * o * with(GUN_WITH_HEAVY, heavy, gun),
            motion: MOTION_MAN * man + OWN_MOTION * o * motion,
            man: OWN_MAN * d * cover,
            rush: RUSH_PASS * pass + OWN_RUSH * d * with(RUSH_WITH_MAN, cover, rush),
        }
    }

    /// The plan inside what the head coach asked for: each part shrinks by
    /// how firm his guideline on it is, and by your word on it (`lean`), so
    /// a share he set is the share he gets week after week.
    pub fn held(mut self, staff: &Staff, lean: &Lean) -> WeekPlan {
        let g = &staff.guide;
        let left = |firm: Option<f64>| 1.0 - firm.unwrap_or(0.0);
        let word = lean.personnel.map(|_| super::calling::PERSONNEL_LEAN);
        self.heavy *= left(g.personnel.pull().map(|x| x.1).or(word));
        if lean.gun != 0.0 {
            self.gun = 0.0;
        }
        self.man *= left(g.man.pull().map(|x| x.1));
        self.rush *= left(g.pressure.pull().map(|x| x.1));
        self
    }

    /// The lean of a personnel group, on the log of its weight.
    pub(super) fn group(&self, p: Personnel) -> f64 {
        self.heavy
            * match p.base() {
                Personnel::P10 => -1.0,
                Personnel::P12 => 1.0,
                Personnel::P13 => 1.5,
                Personnel::P21 => 0.5,
                Personnel::P22 => 1.3,
                _ => 0.0,
            }
    }

    /// The plan in words, the biggest changes first: nothing for a week
    /// that looks like any other.
    pub fn lines(&self, offense: bool) -> Vec<&'static str> {
        let parts: &[(f64, f64, [&'static str; 2])] = &if offense {
            [
                (self.heavy, OWN_HEAVY, ["more two and three tight ends", "more three receivers"]),
                (self.gun, OWN_GUN, ["more runs and play action from the gun", "more snaps under center"]),
                (self.motion, OWN_MOTION, ["more motion", "less motion"]),
            ]
            .to_vec()
        } else {
            [
                (self.man, OWN_MAN, ["more man coverage", "more zone"]),
                (self.rush, OWN_RUSH, ["more blitzes", "fewer blitzes"]),
            ]
            .to_vec()
        };
        let mut v: Vec<(f64, &'static str)> = parts
            .iter()
            .map(|(x, size, w)| (x.abs() / size, if *x > 0.0 { w[0] } else { w[1] }))
            .filter(|x| x.0 >= SAID)
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().map(|x| x.1).collect()
    }
}

/// How big a change has to be to be told, in the typical week's changes.
const SAID: f64 = 0.7;
