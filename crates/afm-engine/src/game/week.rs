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
//!
//! You can take each of your coordinators' five changes, move it or drop it
//! for the one game (`Show`, `WeekPlan::with`), and each says why he wants
//! it (`Why`): the same reads the plan is made from, never a second story.

use super::calling::{Film, Lean, film_pass_expected};
use super::playbook::{Coverage, PASS_CONCEPTS, Personnel};
use super::roster::{Caller, Staff};
use super::roster_fit::DefFit;
use super::stats::{PlayRecord, PlayType};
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
    /// The passes he builds the week around: how far each library concept's
    /// weight leans, in `PASS_CONCEPTS` order.
    #[serde(deserialize_with = "super::calling::padded")]
    pub passes: [f32; PASS_CONCEPTS.len()],
}

/// The week's own call at creativity 10, on the log odds, sized on the NFL
/// test league against the real numbers above (proposed, not confirmed).
const OWN_HEAVY: f64 = 0.45;
const OWN_GUN: f64 = 0.55;
const OWN_MOTION: f64 = 0.25;
const OWN_MAN: f64 = 0.27;
const OWN_RUSH: f64 = 0.3;
const OWN_PASS: f64 = 0.5;

/// Two ideas that go together: a week of heavy groups is a week under
/// center (the gun's share of the tight ends' idea), and a week of man is a
/// week of blitzes.
const GUN_WITH_HEAVY: f64 = -0.3;
const RUSH_WITH_MAN: f64 = 0.55;

/// TEMPORARY sizing knobs.
pub fn knob(k: usize, d: f64) -> f64 {
    static T: std::sync::OnceLock<[Option<f64>; 8]> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        ["AFM_IDEA", "AFM_RIDE", "AFM_RIDE_PRIOR", "AFM_RIDE_KIND", "AFM_K4", "AFM_K5", "AFM_K6", "AFM_K7"]
            .map(|n| std::env::var(n).ok().and_then(|v| v.parse().ok()))
    })[k]
        .unwrap_or(d)
}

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
        WeekPlan::reasoned(staff, film, them, nfl, rng).0
    }

    /// The same plan with what each part of it comes from.
    pub fn reasoned(staff: &Staff, film: &Film, them: &DefFit, nfl: bool, rng: &mut Rng) -> (WeekPlan, Why) {
        let (o, d) = (own(&staff.offense), own(&staff.defense));
        let study = clamp(staff.film_study / 20.0, 0.05, 1.0);
        let off = |seen: f64, usual: f64, n: f64| study * (seen - usual * n) / (n + PRIOR);
        let dn = film.def_snaps as f64;
        let blitz = off(film.blitz as f64, TYPICAL_BLITZ, dn);
        let man_calls = Coverage::ALL.iter().filter(|c| c.is_man()).map(|&c| film.cov[c as usize] as f64).sum::<f64>();
        let man = off(man_calls, TYPICAL_MAN, dn);
        let thrown = film.by_down.iter().map(|x| x[0] as f64).sum::<f64>();
        let pass = study * (thrown - film_pass_expected(film, !nfl)) / (film.off_snaps as f64 + PRIOR);
        // How much more they give up to the pass than to the run.
        let soft = study * them.dpers.iter().map(|x| (x[1] - x[0]) as f64).sum::<f64>() / them.dpers.len() as f64;
        // The week's five ideas, each new, with the two that go together.
        let mut idea = || rng.normal(0.0, 1.0);
        let (heavy, gun, motion, cover, rush) = (idea(), idea(), idea(), idea(), idea());
        let with = |r: f64, a: f64, b: f64| r * a + (1.0 - r * r).sqrt() * b;
        // The passes he features, each its own idea, on a stream of their
        // own so the five above stay the week's they were.
        let mut idea = Rng::new(rng.clone().next_u32() ^ 0x71C4_2D93);
        let plan = WeekPlan {
            heavy: HEAVY_BLITZ * blitz + HEAVY_SOFT * soft + OWN_HEAVY * o * heavy,
            gun: GUN_SOFT * soft + OWN_GUN * o * with(GUN_WITH_HEAVY, heavy, gun),
            motion: MOTION_MAN * man + OWN_MOTION * o * motion,
            man: OWN_MAN * d * cover,
            rush: RUSH_PASS * pass + OWN_RUSH * d * with(RUSH_WITH_MAN, cover, rush),
            passes: std::array::from_fn(|_| (knob(0, OWN_PASS) * o * idea.normal(0.0, 1.0)) as f32),
        };
        let why = Why {
            reads: [
                [(Cause::Blitz, HEAVY_BLITZ * blitz), (Cause::Soft, HEAVY_SOFT * soft)],
                [(Cause::Soft, GUN_SOFT * soft), (Cause::With, OWN_GUN * o * GUN_WITH_HEAVY * heavy)],
                [(Cause::Man, MOTION_MAN * man), (Cause::With, 0.0)],
                [(Cause::With, 0.0); 2],
                [(Cause::Pass, RUSH_PASS * pass), (Cause::With, OWN_RUSH * d * RUSH_WITH_MAN * cover)],
            ],
            blitz: film.blitz as f64 / dn.max(1.0),
            man: man_calls / dn.max(1.0),
        };
        (plan, why)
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
        self.heavy * super::groups::blockers(p)
    }

    /// One part's lean.
    pub fn part(&self, p: Part) -> f64 {
        [self.heavy, self.gun, self.motion, self.man, self.rush][p as usize]
    }

    /// One part's lean in steps (`Part::says`): 1 is the typical week's
    /// change, before it is rounded to words (`level`).
    pub(crate) fn steps(&self, p: Part) -> f64 {
        self.part(p) / p.size()
    }

    /// The plan with one part moved by `steps`.
    pub(crate) fn push(&mut self, p: Part, steps: f64) {
        *self.part_mut(p) += steps * p.size();
    }

    fn part_mut(&mut self, p: Part) -> &mut f64 {
        match p {
            Part::Heavy => &mut self.heavy,
            Part::Gun => &mut self.gun,
            Part::Motion => &mut self.motion,
            Part::Man => &mut self.man,
            Part::Rush => &mut self.rush,
        }
    }

    /// How big one part's change is, in steps (`Part::says`): 0 is a week
    /// like any other.
    pub fn level(&self, p: Part) -> i8 {
        step_of(self.steps(p))
    }

    /// The plan with the head coach's own say on this game in place of his
    /// coordinators' (`Show`). It is his word for one week, so his standing
    /// guidelines don't narrow it; a promise he gave a player still does
    /// (`lean`), as it does theirs.
    pub fn with(mut self, yours: &[Show], lean: &Lean) -> WeekPlan {
        for s in yours {
            let to = s.to.clamp(-2, 2) as f64 * s.part.size();
            *self.part_mut(s.part) = to * (1.0 - s.part.promised(lean));
        }
        self
    }
}

/// How big a change has to be to be told, in the typical week's changes,
/// and to be told as a big one.
const SAID: f64 = 0.7;
const FAR: f64 = 1.5;

/// A lean in steps as the step it is told as, -2 to 2.
pub(crate) fn step_of(x: f64) -> i8 {
    let n = if x.abs() < SAID {
        0
    } else if x.abs() < FAR {
        1
    } else {
        2
    };
    if x < 0.0 { -n } else { n }
}

/// The five things a week's plan leans on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Part {
    Heavy,
    Gun,
    Motion,
    Man,
    Rush,
}

/// Your own say on one of the week's changes, for one game: what your
/// coordinator had and what you made it, both in steps (`WeekPlan::level`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Show {
    pub part: Part,
    pub his: i8,
    pub to: i8,
}

impl Part {
    pub const ALL: [Part; 5] = [Part::Heavy, Part::Gun, Part::Motion, Part::Man, Part::Rush];

    /// The typical week's change, which is one step.
    fn size(self) -> f64 {
        [OWN_HEAVY, OWN_GUN, OWN_MOTION, OWN_MAN, OWN_RUSH][self as usize]
    }

    pub fn offense(self) -> bool {
        matches!(self, Part::Heavy | Part::Gun | Part::Motion)
    }

    /// A step in words, -2 to 2.
    pub fn says(self, step: i8) -> &'static str {
        let w: [&'static str; 5] = match self {
            Part::Heavy => [
                "far more three receivers",
                "more three receivers",
                "as usual",
                "more tight ends",
                "far more tight ends",
            ],
            Part::Gun => {
                ["far more under center", "more under center", "as usual", "more from the gun", "far more from the gun"]
            }
            Part::Motion => ["far less motion", "less motion", "as usual", "more motion", "far more motion"],
            Part::Man => ["far more zone", "more zone", "as usual", "more man", "far more man"],
            Part::Rush => ["far fewer blitzes", "fewer blitzes", "as usual", "more blitzes", "far more blitzes"],
        };
        w[(step.clamp(-2, 2) + 2) as usize]
    }

    /// How much of a change a promise to a player already speaks for.
    pub fn promised(self, lean: &Lean) -> f64 {
        match self {
            Part::Heavy if lean.personnel.is_some() => super::calling::PERSONNEL_LEAN,
            Part::Gun if lean.gun != 0.0 => 1.0,
            _ => 0.0,
        }
    }

    /// Whether a snap of this side showed it: two tight ends or more, a run
    /// from the gun, motion, man coverage on a throw, a blitz. None for a
    /// snap that says nothing about it.
    pub fn showed(self, r: &PlayRecord) -> Option<bool> {
        let run = r.kind == PlayType::Run;
        if r.nullified || !(run || matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)) {
            return None;
        }
        match self {
            Part::Heavy => Some(matches!(r.personnel.as_str(), "12" | "13" | "22")),
            Part::Gun => run.then(|| r.call.contains(" gun ") || r.call.contains(" pistol ")),
            Part::Motion => Some(r.call.contains("motion") || r.call.starts_with("shift")),
            Part::Man => (!run).then_some(r.coverage_man),
            Part::Rush => Some(r.blitz),
        }
    }

    /// About what share a lean makes of a usual one. `groups` are the
    /// offense's usual snaps by personnel, which the tight ends' lean moves
    /// each by its own blockers.
    pub fn expected(self, usual: f64, groups: &[(Personnel, f64)], lean: f64) -> f64 {
        if self != Part::Heavy {
            let u = clamp(usual, 0.005, 0.995);
            let odds = u / (1.0 - u) * lean.exp();
            return odds / (1.0 + odds);
        }
        let at = WeekPlan { heavy: lean, ..WeekPlan::default() };
        let (mut two, mut all) = (0.0, 0.0);
        for &(p, n) in groups {
            let w = n * at.group(p).exp();
            all += w;
            if matches!(p, Personnel::P12 | Personnel::P13 | Personnel::P22) {
                two += w;
            }
        }
        if all > 0.0 { two / all } else { usual }
    }
}

/// What a part of the plan is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cause {
    /// How often they blitz.
    Blitz,
    /// How much more they give up to the pass than to the run.
    Soft,
    /// How much man they play.
    Man,
    /// How much they throw.
    Pass,
    /// It goes with his other idea this week.
    With,
}

/// Why the plan is what it is: what each read put into each part, in the
/// plan's own units. The rest of a part is the coordinator's own idea.
#[derive(Clone, Copy, Debug)]
pub struct Why {
    reads: [[(Cause, f64); 2]; 5],
    /// Their blitz rate and man share on film.
    blitz: f64,
    man: f64,
}

/// A read this much of the change is a reason for it, and an idea of his
/// own this much of it is told as one.
const REASON: f64 = 0.2;
const IDEA: f64 = 0.35;

impl Why {
    /// Why `who` wants the change he made to a part (`made`, before the
    /// head coach's identity narrows it): the reads that push it his way,
    /// and his own idea where that is what is left.
    pub fn words(&self, p: Part, made: &WeekPlan, who: &str) -> String {
        let x = made.part(p);
        if made.level(p) == 0 {
            return "Nothing asks for a change.".into();
        }
        let up = x > 0.0;
        // An idea that goes with a change he isn't making is his own.
        let partner = if p == Part::Gun { Part::Heavy } else { Part::Man };
        let goes = made.level(partner) != 0;
        let mut told: Vec<(f64, String)> = Vec::new();
        for (c, r) in self.reads[p as usize] {
            let share = r / x;
            if share >= REASON && (c != Cause::With || goes) {
                told.push((share, self.fact(c, p, up)));
            }
        }
        told.sort_by(|a, b| b.0.total_cmp(&a.0));
        let rest = 1.0 - told.iter().map(|t| t.0).sum::<f64>();
        let mut out: Vec<String> = told.into_iter().map(|t| t.1).collect();
        if out.is_empty() {
            out.push(crate::text::upper_first(&format!("{who}'s own idea for this week, not off their film.")));
        } else if rest >= IDEA {
            out.push(format!("The rest is {who}'s own idea."));
        }
        out.join(" ")
    }

    /// The strongest thing their film says for more (`up`) or for less of a
    /// part, with its size in steps: None when nothing on it does.
    pub(crate) fn film(&self, p: Part, up: bool) -> Option<(f64, String)> {
        let way = if up { 1.0 } else { -1.0 };
        self.reads[p as usize]
            .iter()
            .filter(|(c, _)| *c != Cause::With)
            .map(|&(c, r)| (way * r / p.size(), c))
            .filter(|(x, _)| *x >= REASON)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(x, c)| (x, self.fact(c, p, up)))
    }

    fn fact(&self, c: Cause, p: Part, up: bool) -> String {
        let pct = |v: f64| (100.0 * v).round();
        match (c, up) {
            (Cause::Blitz, true) => {
                format!("They blitz on {}% of snaps, more than most: tight ends help protect.", pct(self.blitz))
            }
            (Cause::Blitz, false) => {
                format!("They blitz on only {}% of snaps, so more receivers can go out.", pct(self.blitz))
            }
            (Cause::Man, true) => {
                format!("They play man on {}% of snaps, more than most: motion shows it.", pct(self.man))
            }
            (Cause::Man, false) => format!("They play man on only {}% of snaps, so motion tells less.", pct(self.man)),
            (Cause::Pass, true) => "They run more than most, so an extra man can come.".into(),
            (Cause::Pass, false) => "They throw more than most, so an extra man stays in coverage.".into(),
            // The tight ends lean away from a soft pass defense, the gun
            // toward it.
            (Cause::Soft, _) if up == (p == Part::Gun) => {
                "Their pass defense looks softer than their run defense.".into()
            }
            (Cause::Soft, _) => "Their run defense looks softer than their pass defense.".into(),
            (Cause::With, _) => match (p, up) {
                (Part::Gun, true) => "It goes with the three receivers.",
                (Part::Gun, false) => "It goes with the tight ends.",
                (_, true) => "It goes with the man coverage.",
                (_, false) => "It goes with the zone.",
            }
            .into(),
        }
    }
}
