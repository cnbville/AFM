//! The head coach's standing calls on his defense: how much two-high,
//! single-high, Cover 1 robber or man he has given his word on
//! (`roster::Keep`), and the man share and five-man rush he set against a
//! group for this week (`calling::Answer`).
//!
//! A standing call is an order, not a preference. A coordinator told to
//! play two-high on 95% of the snaps calls it on every snap that leaves
//! him the choice; his own reads (the look, the down, today's runs, his
//! plan for the box) decide which two-high call. A head coach's identity
//! guidelines (`guide`) stay a pull on his habits, as firm as he set them.
//!
//! Three kinds of snap truly need another call and stay the
//! coordinator's (`Excuse`): the goal line, third and fourth down with two
//! yards or less to go, and a lead he is protecting at the end. Each snap
//! keeps its own on the play log (`PlayRecord::excuse`), and a promise is
//! judged on the rest.
//!
//! Until 2026-12-23 a standing call closed 0.7 of the gap to it, whatever
//! the snap, so each lean off it (the look, today's runs, the box plan) came
//! through at a third of its size; and the call sheet, drafted without it,
//! then put its own coverage in the call's place. A 95% two-high promise
//! was played on 76% of the pass snaps.
//!
//! AI teams have no standing calls, so their games stay the same.

use super::calling::{Plan, Situation, answer_slot};
use super::playbook::{Coverage, Personnel};
use super::roster::Prep;
use crate::rng::clamp;

/// Why a snap is the coordinator's own whatever the head coach's standing
/// call says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Excuse {
    #[default]
    None,
    /// Inside the 3, a try among them: the end line is the deep safety.
    GoalLine,
    /// Third or fourth down with two yards or less to go.
    ShortYardage,
    /// A lead to protect at the end: their two-minute drill behind on the
    /// scoreboard, or a decided game. Everything stays in front, which is
    /// two deep or more, so it never excuses a two-high call.
    Prevent,
}

impl Excuse {
    pub const ALL: [Excuse; 3] = [Excuse::GoalLine, Excuse::ShortYardage, Excuse::Prevent];

    pub fn of(sit: &Situation) -> Excuse {
        if sit.trying || sit.yardline_100 <= 3.0 {
            Excuse::GoalLine
        } else if sit.down >= 3 && sit.togo <= 2.0 {
            Excuse::ShortYardage
        } else if sit.def_ease >= DECIDED || sit.quarter >= 4 && sit.score_diff < 0 && sit.hurry() {
            Excuse::Prevent
        } else {
            Excuse::None
        }
    }

    pub fn name(self) -> &'static str {
        ["", "goal line", "short yardage", "protecting a lead"][self as usize]
    }

    /// The snap is the coordinator's for a call on two-high shells.
    pub fn shell(self) -> bool {
        matches!(self, Excuse::GoalLine | Excuse::ShortYardage)
    }

    /// The snap is his for a call on man, single-high, the robber or the
    /// rush.
    pub fn any(self) -> bool {
        self != Excuse::None
    }

    pub fn is_none(&self) -> bool {
        *self == Excuse::None
    }
}

/// How decided a game is (`Situation::def_ease`) before the defense plays
/// to end it rather than to its calls. Proposed, not confirmed.
const DECIDED: f64 = 0.5;

/// The coordinator calls a promised share this much past the promise, so an
/// ordinary game's luck doesn't break it, up to `MOST`. Proposed, not
/// confirmed.
const OVER: f64 = 0.05;
const MOST: f64 = 0.99;

/// Rounds of raising each standing share in turn, so two that can both be
/// kept (two-high and man, in 2-man) are; the last one named wins where they
/// can't.
const ROUNDS: usize = 12;

type Family = fn(Coverage) -> bool;
const TWO_HIGH: Family = |c| c.high() == 2;
const ONE_HIGH: Family = |c| c.high() == 1;
const ROBBER: Family = |c| c == Coverage::Cover1Robber;
const MAN: Family = |c| c.is_man();

impl Plan {
    /// The head coach's standing calls for this game, from his week
    /// (update 2, G16) and his word (the promises on usage, lane N2).
    pub fn stand(&mut self, prep: &Prep) {
        self.answers = prep.answers;
        self.man_floor = prep.keep.man;
        self.shell_floor = [prep.keep.two_high, prep.keep.one_high, prep.keep.rob];
    }
}

/// The standing calls that hold on one snap.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Standing {
    /// The man share against this group, exactly.
    man: Option<f64>,
    /// At least this share of man, two-high, single-high and robber (0
    /// none).
    floor: [f64; 4],
    /// The share with five or more rushers against this group.
    pub rush: Option<f64>,
}

const FLOORS: [Family; 4] = [MAN, TWO_HIGH, ONE_HIGH, ROBBER];

impl Standing {
    pub fn on(plan: &Plan, group: Personnel, sit: &Situation) -> Standing {
        let excuse = Excuse::of(sit);
        let answer = answer_slot(group).map(|k| plan.answers[k]).unwrap_or_default();
        let mut s = Standing::default();
        if !excuse.any() {
            s.man = answer.man.map(|m| m as f64);
            s.rush = answer.rush.map(|r| r as f64);
        }
        let [two, one, rob] = plan.shell_floor;
        for (k, f) in [plan.man_floor, two, one, rob].into_iter().enumerate() {
            let excused = if k == 1 { excuse.shell() } else { excuse.any() };
            if f > 0.0 && !excused {
                s.floor[k] = (f as f64 + OVER).min(MOST);
            }
        }
        s
    }

    /// None of them is about the coverage.
    fn free(&self) -> bool {
        self.man.is_none() && self.floor == [0.0; 4]
    }

    /// The coordinator's coverage weights moved to the standing calls: the
    /// shares inside each family stay his.
    pub fn steer(&self, w: &mut [(Coverage, f64)]) {
        if self.free() {
            return;
        }
        for _ in 0..ROUNDS {
            if let Some(m) = self.man {
                share_to(w, MAN, m);
            }
            for (family, &f) in FLOORS.into_iter().zip(&self.floor) {
                if f > 0.0 && share(w, family) < f {
                    share_to(w, family, f);
                }
            }
        }
    }

    /// A call off the sheet can take the place of his own `own`: the same
    /// side of every standing call. His own call was drawn to them, so a
    /// sheet that keeps to it keeps them.
    pub fn takes(&self, own: Coverage, c: Coverage) -> bool {
        let same = |f: Family| f(own) == f(c);
        (self.man.is_none() || same(MAN))
            && FLOORS.into_iter().zip(&self.floor).all(|(family, &f)| f <= 0.0 || same(family))
    }
}

/// The share of the calls in a family of coverages.
fn share(w: &[(Coverage, f64)], family: Family) -> f64 {
    let all: f64 = w.iter().map(|x| x.1).sum();
    w.iter().filter(|x| family(x.0)).map(|x| x.1).sum::<f64>() / all.max(1e-9)
}

/// Move a family's share of the calls to `to`, keeping the shape inside it
/// and outside it.
fn share_to(w: &mut [(Coverage, f64)], family: Family, to: f64) {
    let to = clamp(to, 1.0 - MOST, MOST);
    let all: f64 = w.iter().map(|x| x.1).sum();
    let now = share(w, family);
    if all <= 0.0 || now >= 1.0 {
        return;
    }
    if now <= 0.0 {
        // Nothing of his to scale: the family's first coverage takes it.
        for x in w.iter_mut() {
            x.1 *= 1.0 - to;
        }
        if let Some(x) = w.iter_mut().find(|x| family(x.0)) {
            x.1 = to * all;
        }
        return;
    }
    for x in w.iter_mut() {
        x.1 *= if family(x.0) { to / now } else { (1.0 - to) / (1.0 - now) };
    }
}
