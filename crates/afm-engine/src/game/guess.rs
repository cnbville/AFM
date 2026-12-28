//! Run or pass before the snap: what a defense makes of the offense's look
//! (plays and tactics topic 7).
//!
//! A defense knew three things about a look: how often this offense had run
//! from exactly that personnel, backfield and set on the film it broke down
//! (65 snaps at most, over 108 looks), how often it runs at all, and nothing
//! else. So a quarterback under center told it nothing, nor did the
//! two-minute drill, and its guess carried almost no information.
//!
//! A real staff and its players start from what everyone in football knows
//! and then read the opponent:
//!
//! - The situation: how often the league runs on this down and distance, at
//!   this score and time (`calling::league_pass`), moved by the system the
//!   offense is known for.
//! - The look: what this system's personnel, backfield and set say
//!   (`tells`): under center it is a run or a fake, in the gun mostly a
//!   straight drop. It comes from how a typical caller of that system lines
//!   up, never from the play that was called.
//! - This opponent: how far its film and this game part from that, first
//!   for the backfield, then for the exact look (`Guess::read`). A caller
//!   who shows the same looks for both takes his tells away here.
//!
//! The guess is on the log odds of a run. Real NFL boxes follow it at one
//! slope whether the situation or the look brings it (nflverse participation
//! with FTN's charting, 2022-25; `data/real-world/run_guess.json`,
//! `scripts/run_guess.py`).

use super::calling::{self, Memory, OffCtx, Situation, lean_odds};
use super::playbook::{Backfield, Formation, LOOK_COUNT, Personnel, SET_COUNT, Set};
use super::roster::{Caller, OffScheme};
use super::tables::{self, Clock};
use crate::player::Level;
use crate::same::Same;
use std::sync::OnceLock;

/// The guess on one snap, on the log odds of a run.
#[derive(Clone, Copy, Debug, Default)]
pub struct Guess {
    /// From the situation and the system alone.
    pub base: f64,
    /// What the look adds.
    pub look: f64,
}

/// How sure a staff is, before it has seen a snap, that an opponent lines
/// up like his system, for his backfields and then for the exact look. Each
/// is one over the variance of real offenses' own tells on the log odds,
/// noise taken out (128 team seasons, 2022-25): 0.30 in the gun and 0.25
/// under center, then 0.05 to 0.24 by personnel within the backfield.
const BACK_PRIOR: f64 = 13.0;
const LOOK_PRIOR: f64 = 40.0;

/// How far call words in their hands (`DefCtx::tip`) move the guess.
const TIP: f64 = 3.0;

fn odds(p: f64) -> f64 {
    let p = p.clamp(0.01, 0.99);
    (p / (1.0 - p)).same_ln()
}

fn chance(l: f64) -> f64 {
    1.0 / (1.0 + (-l).same_exp())
}

impl Guess {
    /// The defense's guess against this look.
    pub fn read(mem: &Memory, sit: &Situation, off: &Formation) -> Guess {
        Guess::common(mem.opp_scheme, sit, off).against(mem, off)
    }

    /// How this opponent lines up, against his system: first from this
    /// backfield, then from exactly this look. Each is one step of a
    /// logistic fit from "like his system".
    pub fn against(self, mem: &Memory, off: &Formation) -> Guess {
        let mut g = self;
        let look = off.look();
        if let Some(&[v, more]) = mem.opp_tell.get(look) {
            let back = off.backfield as usize;
            let (mut vs, mut mores) = (0.0, 0.0);
            for rows in mem.opp_tell.as_chunks::<{ 3 * SET_COUNT }>().0 {
                for x in &rows[back * SET_COUNT..(back + 1) * SET_COUNT] {
                    vs += x[0];
                    mores += x[1];
                }
            }
            let backs = mores / (vs + BACK_PRIOR);
            g.look += backs + (more - v * backs) / (v + LOOK_PRIOR);
        }
        g
    }

    /// The guess everyone's tape gives, before anything of this opponent.
    pub fn common(scheme: Option<OffScheme>, sit: &Situation, off: &Formation) -> Guess {
        let scheme = scheme.unwrap_or(OffScheme::WestCoast);
        let when = if sit.hurry() {
            2
        } else if calling::short_call(sit) {
            1
        } else {
            0
        };
        let real = tables::real_play_action_rate(sit.down, sit.togo, sit.yardline_100, sit.score_diff, sit.clock());
        let fake = lean_odds(real, calling::fake_lean(scheme).same_ln());
        Guess {
            base: -odds(calling::expected_pass(sit, scheme)),
            look: tell(shares(scheme, !sit.college)[when][off.look()], fake),
        }
    }

    /// The same with the call read from its words (update 2, G5): +1 a pass,
    /// -1 a run, 0 nothing read.
    pub fn tipped(self, tip: f64) -> Guess {
        if tip == 0.0 { self } else { Guess { look: -TIP * tip, ..self } }
    }

    /// The chance of a run.
    pub fn run(&self) -> f64 {
        chance(self.base + self.look)
    }

    /// The guess against the level's typical down, in log odds: what a
    /// coordinator acts on.
    pub fn call(&self, college: bool) -> f64 {
        self.base + self.look - if college { TYPICAL_DOWN.1 } else { TYPICAL_DOWN.0 }
    }

    /// How much more often than the situation says this look is a run.
    pub fn belief(&self) -> f64 {
        self.run() - chance(self.base)
    }
}

/// The log odds of a run on the typical down, a first down with three
/// receivers: 41% runs in the NFL (real, 2022-25) and 55% below it (the test
/// league's, whose calls come from college's own pass rates).
const TYPICAL_DOWN: (f64, f64) = (-0.4, 0.2);

/// How hard a coordinator acts on the guess: 1 for the NFL's typical one.
/// Real defenses' boxes follow the guess at 0.64 a log odd with a spread of
/// 0.19 from one team season to the next past the noise, 0.29 of it
/// (128 of them, 2022-25); the square of his Reading and Adaptation gives
/// 0.25.
pub fn acts(c: &Caller) -> f64 {
    let r = (c.reading + c.adaptation) / (2.0 * TYPICAL_READ);
    r * r
}
const TYPICAL_READ: f64 = 14.0;

/// The share of a system's runs and fakes, and of its straight drops, from
/// each look, on a normal down, in short yardage and in the hurry-up.
type Shares = [[[f64; 2]; LOOK_COUNT]; 3];

/// How a typical caller of the system lines up for his runs, his fakes and
/// his straight drops.
fn shares(scheme: OffScheme, nfl: bool) -> &'static Shares {
    static T: OnceLock<Vec<Shares>> = OnceLock::new();
    &T.get_or_init(|| {
        let mut all = Vec::with_capacity(2 * OffScheme::ALL.len());
        for nfl in [false, true] {
            for scheme in OffScheme::ALL {
                all.push(work_out(scheme, nfl));
            }
        }
        all
    })[nfl as usize * OffScheme::ALL.len() + scheme as usize]
}

/// A look a system hardly ever shows says little: this share of snaps is
/// added to both sides.
const RARE: f64 = 0.002;

/// The log odds of a run a look adds, when `fake` of the dropbacks come off
/// a run fake.
fn tell([run, drop]: [f64; 2], fake: f64) -> f64 {
    ((run + RARE) / (fake * run + (1.0 - fake) * drop + RARE)).same_ln()
}

fn work_out(scheme: OffScheme, nfl: bool) -> Shares {
    let ctx = OffCtx { level: if nfl { Level::NFL } else { Level::FBS }, ..OffCtx::plain() };
    let mut out = [[[0.0; 2]; LOOK_COUNT]; 3];
    for (when, says) in out.iter_mut().enumerate() {
        for p in [
            Personnel::P11,
            Personnel::P12,
            Personnel::P21,
            Personnel::P10,
            Personnel::P22,
            Personnel::P13,
            Personnel::Flex,
        ] {
            for b in [Backfield::Shotgun, Backfield::Pistol, Backfield::UnderCenter] {
                for set in [Set::Doubles, Set::Trips, Set::Bunch, Set::Stack, Set::Empty, Set::Wing] {
                    let f = Formation { set, ..Formation::plain(p, b, 1.0) };
                    let share = |drop| calling::look_share(scheme, &ctx, &f, when == 1, when == 2, drop);
                    says[f.look()] = [share(false), share(true)];
                }
            }
        }
    }
    out
}

/// What one snap teaches a defense about this opponent's tells: how much it
/// could teach at most (the chance of a run times the chance of a pass) and
/// how much more of a run it was than the common guess said.
pub fn lesson(common: &Guess, run: bool) -> [f64; 2] {
    let p = common.run();
    [p * (1.0 - p), run as u8 as f64 - p]
}

/// The same from a season's film: `run` runs and `pass` passes from one
/// look, by an offense that runs at the log odds `usual`. Film counts say
/// nothing of the down, so its first and tens stand for all of it.
pub fn film_lesson(scheme: OffScheme, nfl: bool, look: usize, usual: f64, run: f64, pass: f64) -> [f64; 2] {
    let fake =
        lean_odds(tables::real_play_action_rate(1, 10.0, 60.0, 0, Clock::Normal), calling::fake_lean(scheme).same_ln());
    let p = chance(usual + tell(shares(scheme, nfl)[0][look], fake));
    let n = run + pass;
    [n * p * (1.0 - p), run - n * p]
}

/// The log odds of a run in a film's own counts.
pub fn film_odds(looks: &[[f64; 2]]) -> f64 {
    let (r, p) = looks.iter().fold((1.0, 1.0), |a, x| (a.0 + x[0], a.1 + x[1]));
    odds(r / (r + p))
}
