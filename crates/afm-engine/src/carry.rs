//! What a skill stands on (open careers; Cain, 2027-01-02: "a lot of skills
//! that should be linked are not"). Nobody rushes the passer from safety on
//! technique alone: he gets there by his burst, by reading the snap and by
//! hitting what is in his way. Every taught skill with a body or a nature
//! under it names them here, position by position (`data/skill_carriers.csv`).
//!
//! A lesson lands by what he brings to it. Where a skill has run ahead of
//! what carries it, the same work teaches less of it, and where it lags
//! behind, more. Nothing stops a skill and no number is hidden: a man who
//! gets stronger, quicker or more physical learns it faster from that week
//! on. Most of it only moves his learning between his own skills (`OWN`), so
//! a hard worker with a plain body still becomes good, at what suits him.
//!
//! Physicality no drill moves (`training::lived`): hits and the weight room
//! do. Each one makes more of a strong man than of a weak one (Cain,
//! 2027-01-02), and strength never makes a man hit who avoids it.

#[cfg(test)]
mod tests;

use crate::attributes::{ATTRIBUTE_COUNT, Attr, Attributes};
use crate::open_learning::drilled;
use crate::player::Player;
use crate::positions::{POSITION_COUNT, Position, weight};
use crate::same::Same;
use crate::training::jobs::Uses;
use std::sync::LazyLock;

/// The points ahead at which a lesson lands half as well. Proposed, not
/// confirmed, as is `OWN`: 1,000,000 boys a try from 14 to the end of their
/// careers.
const REACH: f64 = 20.0;
/// How much of his lead over his body in all his skills counts as his own:
/// at 1 a man's body would never cost him anything, at 0 it would cost every
/// star who outworked his.
const OWN: f64 = 0.75;

/// How many points further ahead of its parts a skill stands at a man who
/// uses it 2.7 times as often as the usual one: 6 to 8 in college and the
/// NFL before skills were linked (`link_check role`, two full worlds). What
/// he does most is what he is best at, and that lead is his playstyle's
/// (D17), not one over his body: without this the links took a fifth of what
/// his own plays teach him. Proposed, not confirmed.
const ROLE: f64 = 6.5;

/// How much of a boy's way to what carries his Physicality he has behind him
/// at his start: a strong boy has been the one who hits since he first
/// played. Proposed, not confirmed.
pub(crate) const FROM_THE_START: f64 = 0.3;

/// The ages the file's leads are read at.
const AGES: [f64; 8] = [14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 27.0, 31.0];

/// What carries one skill at one spot, each part with its weight, and how
/// many points the usual man's skill is ahead of it at each age.
struct Carrier {
    skill: Attr,
    parts: Vec<(Attr, f64)>,
    usual: [f64; AGES.len()],
}

static CARRIERS: LazyLock<[Vec<Carrier>; POSITION_COUNT]> = LazyLock::new(|| {
    let mut out: [Vec<Carrier>; POSITION_COUNT] = std::array::from_fn(|_| Vec::new());
    let rating = |key: &str| Attr::ALL.into_iter().find(|a| a.key() == key).expect("skill_carriers.csv: a rating");
    for line in include_str!("../data/skill_carriers.csv").lines().filter(|l| !l.starts_with('#')) {
        let mut f = line.split(',');
        let mut next = || f.next().expect("skill_carriers.csv: a column");
        let spot = next();
        let pos = Position::ALL.into_iter().find(|p| p.name() == spot).expect("skill_carriers.csv: a position");
        let skill = rating(next());
        let parts = next().split(' ').map(|part| {
            let (key, w) = part.split_once(':').expect("skill_carriers.csv: a part");
            (rating(key), w.parse().expect("skill_carriers.csv: a weight"))
        });
        let parts = parts.collect();
        let usual = std::array::from_fn(|_| next().parse().expect("skill_carriers.csv: a lead"));
        out[pos.index()].push(Carrier { skill, parts, usual });
    }
    out
});

/// The measure's switch: with `AFM_CARRIED=off` every lesson lands as the
/// usual man's, to read a world beside it. Tooling only.
fn counts() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var("AFM_CARRIED").map_or(true, |v| v != "off"));
    *ON
}

impl Carrier {
    /// How far his skill is ahead of what carries it, against the usual man
    /// of his spot and age. The weakest part counts most, but a great one
    /// makes up for some of it: a small blitzer wins by his start.
    fn ahead(&self, r: &Attributes, age: f64) -> f64 {
        let part = |&(a, w): &(Attr, f64)| {
            let x = r.get(a).max(10.0);
            w / (x * x)
        };
        let weak: f64 = self.parts.iter().map(part).sum();
        let k = AGES[1..AGES.len() - 1].iter().filter(|&&a| age >= a).count();
        let t = ((age - AGES[k]) / (AGES[k + 1] - AGES[k])).clamp(0.0, 1.0);
        let usual = self.usual[k] + (self.usual[k + 1] - self.usual[k]) * t;
        r.get(self.skill) - 1.0 / weak.sqrt() - usual
    }
}

/// What carries a skill at a spot, each part with its weight. Nothing for a
/// skill that stands on its own, such as a kicker's or the mind's.
pub fn parts(pos: Position, a: Attr) -> &'static [(Attr, f64)] {
    CARRIERS[pos.index()].iter().find(|c| c.skill == a).map_or(&[], |c| &c.parts)
}

/// What his page says of a skill that learns clearly slower or faster for
/// what he brings to it: how its lessons land (1 as most men's) and the part
/// that holds it back most. Nothing in a standard career.
pub fn word(p: &Player, age: u32, a: Attr) -> Option<(f64, Attr)> {
    p.learning.as_ref()?;
    let (pos, r) = (p.position, &p.attributes);
    let lands = Carried::read(r, pos, f64::from(age), &Uses::read(p)).lands(a);
    let drag = |&(part, w): &(Attr, f64)| w / r.get(part).max(10.0).same_powi(2);
    let weakest = parts(pos, a).iter().max_by(|x, y| drag(x).same_cmp(&drag(y)).then(y.0.cmp(&x.0)))?.0;
    ((lands - 1.0).abs() >= 0.15).then_some((lands, weakest))
}

/// How a man's lessons land, skill by skill: 1 as the usual man's.
#[derive(Clone, Copy, Debug)]
pub struct Carried([f64; ATTRIBUTE_COUNT]);

impl Carried {
    /// Every lesson lands as the usual man's.
    pub const EVEN: Carried = Carried([1.0; ATTRIBUTE_COUNT]);

    /// `uses` is how often he does each thing at that spot, his lead at what
    /// he does most being his own (`ROLE`).
    pub fn read(ratings: &Attributes, pos: Position, age: f64, uses: &Uses) -> Carried {
        let mut out = Carried::EVEN;
        if !counts() {
            return out;
        }
        let (mut sum, mut all) = (0.0, 0.0);
        for c in &CARRIERS[pos.index()] {
            let ahead = c.ahead(ratings, age) - role(uses, c.skill);
            out.0[c.skill.index()] = ahead;
            let w = if drilled(c.skill) { weight(pos, c.skill) } else { 0.0 };
            sum += w * ahead;
            all += w;
        }
        let own = if all > 0.0 { OWN * sum / all } else { 0.0 };
        for c in &CARRIERS[pos.index()] {
            let x = &mut out.0[c.skill.index()];
            // What he goes through makes him physical, not how hard he works
            // on it, so that one is read for itself.
            *x = lands(if drilled(c.skill) { *x - own } else { *x });
        }
        out
    }

    pub fn lands(&self, a: Attr) -> f64 {
        self.0[a.index()]
    }
}

/// What a skill's lead owes to how often he uses it.
fn role(uses: &Uses, a: Attr) -> f64 {
    ROLE * uses.times(a).clamp(0.25, 4.0).same_ln()
}

/// How far a skill is ahead of what carries it, beside the usual man.
pub(crate) fn ahead(ratings: &Attributes, pos: Position, a: Attr, age: f64) -> f64 {
    let c = CARRIERS[pos.index()].iter().find(|c| c.skill == a).filter(|_| counts());
    c.map_or(0.0, |c| c.ahead(ratings, age))
}

/// What a hit or a lift makes of a man's Physicality beside the usual one's.
pub(crate) fn hardens(ratings: &Attributes, pos: Position, age: u32) -> f64 {
    lands(ahead(ratings, pos, Attr::Physicality, f64::from(age)))
}

/// How a lesson lands on a skill this far ahead of what carries it: half at
/// `REACH`, and never nothing.
fn lands(ahead: f64) -> f64 {
    1.0 - ahead / (REACH + ahead.abs())
}
