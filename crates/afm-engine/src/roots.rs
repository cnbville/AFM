//! Where a boy's skills start in an open career (Cain, 2026-12-24, topic
//! 4). A standard career draws a hidden ceiling and starts him at a share of
//! it. Here three things anyone can see set the start: his past (the age he
//! began, his youth coaches, football in the family, his other sports), his
//! body at 14 against the boys at his spot, and his feel for the game: one
//! simply has better hands. All three are in his ratings from day one and
//! none of them promises more later.
//!
//! The past fades. A boy who begins at 14 is about seven points behind one
//! who began at 7, and by 21 about two, because the basics come fast
//! (`Past::catches_up`). His feel and what his body gave him stay.
//!
//! His limits stay his body's. Which skills come easiest to him keeps the
//! pattern he was drawn with; how good he can become is in none of it.
//!
//! Real football: 69% of 4,376 NCAA and academy players began tackle before
//! 12 (Kerr et al., Sports Medicine 2020), and 621 NCAA players at 10 on
//! average (Buckley et al. 2020). Every size here is proposed, not
//! confirmed.

#[cfg(test)]
mod tests;

use crate::attributes::{Attr, AttributeGroup, Attributes, MIN_RATING, RATING_BOUND};
use crate::open_learning::{drilled, teachable};
use crate::player::{Player, ProspectOptions, generate_prospect};
use crate::positions::{POSITION_COUNT, Position, weight};
use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::training::instruction::lesson_family;
use crate::training::sports::{Sport, Sports};
use crate::world::background::Bloodline;
use std::sync::LazyLock;

/// The age the typical high school player began tackle football, and how
/// far apart boys are.
const BEGAN: f64 = 10.3;
const BEGAN_SD: f64 = 2.4;
/// Points a year of youth football is worth at 14, in every taught skill.
const YEAR: f64 = 1.0;
/// How far apart youth coaches put two boys at 14.
const COACHES_SD: f64 = 0.6;
/// What a high school season teaches the ones who play it.
const SEASON: f64 = 1.9;
/// What a father who played in college gives a boy at 14; one who played in
/// the NFL gives twice that.
const FATHER: f64 = 1.0;
/// The football time each other sport takes, and what it teaches the skills
/// it shares with football.
const SPORT_COSTS: f64 = 1.0;
const SPORT_TEACHES: f64 = 2.0;
/// The boys of a class play this many other sports on average
/// (`training::sports`), so the typical boy pays this much.
const TYPICAL_COST: f64 = 0.5;
/// How much earlier a football state's boys begin, in years, and what its
/// youth coaches add, for each point of its culture (`StateInfo::culture`).
const CULTURE_YEARS: f64 = 3.0;
const CULTURE_COACHES: f64 = 1.0;
/// How much of his past is gone after a year: seven points at 14 are two at
/// 21.
const FADES: f64 = 0.179;

/// What a spread of his body at 14, and of his feel, is worth: his feel is
/// about a third of the gap between two boys.
const BODY: f64 = 3.4;
const FEEL: f64 = 2.8;
/// Past this many spreads his body counts twice. A boy who is that far ahead
/// plays every snap, and every coach wants to work with him.
const GROWN: f64 = 1.5;
/// A boy this many points ahead of the typical one plays with older boys,
/// and gets this much more of what puts him past it. So a class has about as
/// many great players as a standard one, from high school to the pros
/// (`open_class`).
const FAR: f64 = 9.0;
const PLAYS_UP: f64 = 0.6;
/// How far apart two players' skills stand at 14, between an open class and
/// the standard one a career's players come from.
const APART: f64 = 4.7;

/// What a standard career still has coming to a boy before his first high
/// school season, as a share of how far he stands from the usual boy of his
/// spot and age, and how fast that runs out over his four seasons
/// (`keep_promise`).
const TO_COME: f64 = 0.55;
const RUNS_OUT: f64 = 1.8;

/// How much of what puts him ahead goes for the ratings no drill moves too
/// (`training::lived`): a boy who played more and better has been through
/// more by 14. As in a standard class, his composure follows least. Part of
/// how hard he goes is his own (`GOES_HARD`).
fn follows(a: Attr) -> f64 {
    match a {
        Attr::Composure => 0.6,
        Attr::Motor => 0.65,
        _ => 0.95,
    }
}

/// How far his own nature moves a boy's Motor at 14, a spread of it. How
/// hard a boy goes is less his years of football than who he is, so a good
/// player can coast from the start and a raw one can never stop. Without it
/// the best boys all went hard at 14, whoever they were, and the hard workers
/// who caught up with them did not: of the 96 best NFL receivers 3 were high
/// in both and 17 split. Proposed, not confirmed.
const GOES_HARD: f64 = 1.7;

/// How each skill's share of its pattern at 14 differs from boy to boy, as
/// in a standard class (`generate_prospect`).
const RAW_SD: f64 = 0.05;

/// What a boy did before today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Road {
    /// Football since he was small.
    Football,
    /// Another sport until today.
    Other,
}

/// A boy's past in football, packed in two bytes: it goes with every player
/// of an open career.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Past(u16);

/// The youngest age anyone begins, and the age a boy at high school football
/// has begun by.
const YOUNGEST: u32 = 5;
const LATEST: u32 = 14;
/// Set on everyone who played before hard work showed in a man's Motor
/// (`Past::works_as_he_plays`), so nobody in a save changes.
const BEFORE: u16 = 1 << 15;

impl Past {
    /// A boy who came up in football: `began` before rounding, `coach` how
    /// good his youth coaches were among those of his state, in spreads. One
    /// who begins at 14 has had none.
    fn boy(began: f64, coach: f64, culture: f64, father: Bloodline, sports: Sports) -> Past {
        let began = began.round().clamp(f64::from(YOUNGEST), f64::from(LATEST)) as u32;
        let coaches = if began < LATEST { COACHES_SD * coach + CULTURE_COACHES * culture } else { 0.0 };
        Past::new(began, coaches, father, sports)
    }

    fn new(began: u32, coaches: f64, father: Bloodline, sports: Sports) -> Past {
        let years = began.clamp(YOUNGEST, YOUNGEST + 15) - YOUNGEST;
        let coaches = (coaches * 10.0).round().clamp(-15.0, 15.0) as i16 + 16;
        Past(BEFORE | years as u16 | u16::from(sports.packed()) << 4 | (father as u16) << 8 | (coaches as u16) << 10)
    }

    /// Whether it was ever drawn: a save from before has none.
    pub fn known(self) -> bool {
        self.0 != 0
    }

    /// A boy made from today on, not one who was already there.
    fn made(self) -> Past {
        Past(self.0 & !BEFORE)
    }

    /// Whether the hours he puts in on his own build his Motor too
    /// (`training::lived`).
    pub(crate) fn works_as_he_plays(self) -> bool {
        self.known() && self.0 & BEFORE == 0
    }

    /// The age he began to play tackle football.
    pub fn began(self) -> u32 {
        u32::from(self.0 & 15) + YOUNGEST
    }

    /// The other sports he played when he came to high school.
    pub fn sports(self) -> Sports {
        Sports::unpacked((self.0 >> 4 & 15) as u8)
    }

    pub fn father(self) -> Bloodline {
        match self.0 >> 8 & 3 {
            1 => Bloodline::CollegePlayer,
            2 => Bloodline::NflPlayer,
            _ => Bloodline::None,
        }
    }

    /// What his youth coaches gave him at 14, in points beside the typical
    /// boy's.
    pub fn coaches(self) -> f64 {
        (f64::from(self.0 >> 10 & 31) - 16.0) / 10.0
    }

    /// The points his years of football put him ahead of the typical boy at
    /// 14 (behind, below 0). A boy who began after 14 also missed the high
    /// school seasons the others played, so he's behind by those too.
    pub fn years(self) -> f64 {
        let late = f64::from(self.began().saturating_sub(LATEST));
        YEAR * (BEGAN - f64::from(self.began().min(LATEST))) - SEASON * late
    }

    /// What his father's football gave him at 14.
    pub fn family(self) -> f64 {
        FATHER * f64::from(self.father() as u8)
    }

    /// What his other sports cost him at 14, against the typical boy.
    pub fn split(self) -> f64 {
        TYPICAL_COST - SPORT_COSTS * self.sports().all().count() as f64
    }

    /// The points his past put him ahead of the typical boy, at 14 or on
    /// the day he began if that came later (behind, below 0).
    pub fn at_start(self) -> f64 {
        if self.known() { self.years() + self.coaches() + self.family() + self.split() } else { 0.0 }
    }

    /// What is left of that at an age.
    pub fn left(self, age: f64) -> f64 {
        self.at_start() * (-FADES * (age - f64::from(self.began().max(LATEST))).max(0.0)).same_exp()
    }

    /// What a year at that age brings a late starter beside everyday work.
    /// Below 0 for an early one: he knows part of what he's taught.
    pub(crate) fn catches_up(self, age: u32) -> f64 {
        self.left(f64::from(age)) * (-FADES).same_exp_m1()
    }
}

/// The skills another sport shares with football.
pub fn shares(s: Sport, a: Attr) -> bool {
    use Attr::*;
    match s {
        Sport::Basketball => matches!(a, BallTracking | ContestedCatch | BodyControl | ManCoverage),
        Sport::Wrestling => matches!(a, HandUse | Tackling | BlockShedding | LegDrive | Anchor),
        Sport::Baseball => matches!(a, Catching | BallTracking | QuickRelease | Touch),
        Sport::Track | Sport::Throws => false,
    }
}

/// A spot's boys as a standard class draws them at 14: how high their
/// drilled skills are headed on average, which is where every boy's pattern
/// is set, how their gifts stand, and how much of their pattern is Motor
/// (`goes_hard`).
struct Usual {
    level: f64,
    gifts: (f64, f64),
    motor: (f64, f64),
}

/// The average of what his spot's overall counts among the attributes `of`
/// names.
fn average(pos: Position, of: impl Fn(Attr) -> bool, value: impl Fn(Attr) -> f64) -> f64 {
    let (mut sum, mut all) = (0.0, 0.0);
    for a in Attr::ALL.into_iter().filter(|&a| of(a)) {
        let w = weight(pos, a);
        sum += w * value(a);
        all += w;
    }
    if all > 0.0 { sum / all } else { 0.0 }
}

/// What a man's body brings to a spot. An arm or a leg is a gift of its own,
/// not how grown he is.
pub(crate) fn body(pos: Position, ratings: &Attributes) -> f64 {
    average(pos, |a| a.profile().group == AttributeGroup::Physical, |a| ratings.get(a))
}

/// What he was born with for a spot: his body, and an arm or a leg besides.
/// Of the boys who want the job, the one who throws the farthest gets the
/// ball and the one with the biggest leg gets the tee, so he has had more of
/// the work by 14.
fn gifts(pos: Position, ratings: &Attributes) -> f64 {
    average(pos, |a| !teachable(a), |a| ratings.get(a))
}

/// How good a man is at what his spot's coaches drill.
pub(crate) fn craft(pos: Position, ratings: &Attributes) -> f64 {
    average(pos, drilled, |a| ratings.get(a))
}

/// How much of the pattern he was drawn with is Motor.
fn goes_hard(p: &Player) -> f64 {
    p.ceilings.get(Attr::Motor) / craft(p.position, &p.ceilings).max(1.0)
}

static USUAL: LazyLock<[Usual; POSITION_COUNT]> = LazyLock::new(|| {
    let mut rng = Rng::new("roots-usual");
    let mut sums = [[0.0; 6]; POSITION_COUNT];
    for id in 0..40_000 {
        let p = generate_prospect(&mut rng, ProspectOptions { id: Some(id), ..Default::default() });
        let b = gifts(p.position, &p.attributes);
        let s = &mut sums[p.position.index()];
        let m = goes_hard(&p);
        let his = [1.0, craft(p.position, &p.ceilings), b, b * b, m, m * m];
        *s = std::array::from_fn(|k| s[k] + his[k]);
    }
    std::array::from_fn(|k| {
        let [n, level, b, bb, m, mm] = sums[k];
        // Nobody is born a long snapper.
        if n < 50.0 {
            return Usual { level: 45.0, gifts: (30.0, 5.0), motor: (1.0, 0.2) };
        }
        let spread = |x: f64, xx: f64, least: f64| (x / n, (xx / n - (x / n).same_powi(2)).sqrt().max(least));
        Usual { level: level / n, gifts: spread(b, bb, 1.0), motor: spread(m, mm, 0.01) }
    })
});

/// A new boy's start, right after he is made and before any coach places
/// him. `culture` is his state's, `sports` what he plays beside football.
pub(crate) fn start(p: &mut Player, culture: f64, father: Bloodline, sports: Sports, road: Road) {
    let mut rng = stream(p, 0x2007);
    let [own, coach, feel] = std::array::from_fn(|_| rng.normal(0.0, 1.0));
    let past = match road {
        Road::Other => Past::new(p.age.max(LATEST), 0.0, father, sports),
        Road::Football => Past::boy(BEGAN - CULTURE_YEARS * culture + BEGAN_SD * own, coach, culture, father, sports),
    };
    let usual = &USUAL[p.position.index()];
    // An older boy's body is further along because he is older, and so are
    // his skills if he has played.
    let older = f64::from(p.age) - f64::from(LATEST);
    let stands = (gifts(p.position, &p.attributes) / (1.0 + 0.05 * older) - usual.gifts.0) / usual.gifts.1;
    let ahead = past.at_start() + BODY * (stands + (stands - GROWN).max(0.0)) + FEEL * feel;
    let ahead = ahead + PLAYS_UP * (ahead - FAR).max(0.0);
    // Another sport puts a boy through as much as football does.
    let been_through = if road == Road::Football { ahead } else { ahead - past.at_start() };
    let pattern = usual.level / craft(p.position, &p.ceilings).max(1.0);
    let played = if road == Road::Football { older } else { 0.0 };
    for a in Attr::ALL.into_iter().filter(|&a| teachable(a)) {
        let share = a.profile().maturity_at_14 + 0.03 * played + rng.normal(0.0, RAW_SD);
        let raw = (p.ceilings.get(a) * pattern).min(RATING_BOUND) * clamp(share, 0.2, 0.98);
        // Even the most gifted 14-year-old is still a boy.
        let mut v = if raw > 40.0 { 40.0 + (raw - 40.0) * 0.5 } else { raw };
        if !drilled(a) {
            v += follows(a) * been_through;
            if a == Attr::Motor {
                v += GOES_HARD * ((goes_hard(p) - usual.motor.0) / usual.motor.1).clamp(-3.0, 3.0);
            }
        } else {
            v += ahead;
            if sports.all().any(|s| shares(s, a)) {
                v += SPORT_TEACHES;
            }
            if a == Attr::FootballIq {
                v += past.family();
            }
        }
        p.attributes.set(a, clamp(v, MIN_RATING, RATING_BOUND));
    }
    // A strong boy has been the one who hits since he first played.
    let strong = crate::carry::ahead(&p.attributes, p.position, Attr::Physicality, f64::from(p.age));
    let hits = p.attributes.get(Attr::Physicality) - crate::carry::FROM_THE_START * strong;
    p.attributes.set(Attr::Physicality, clamp(hits, MIN_RATING, RATING_BOUND));
    p.learning.get_or_insert_default().set_past(past.made());
}

/// A stream of his own, from who he was drawn as: ids start again in every
/// world.
fn stream(p: &Player, salt: u32) -> Rng {
    let own = p.ceilings.get(Attr::Speed).same_bits() ^ p.body.height.same_bits().rotate_left(23);
    Rng::new(p.id.wrapping_mul(0x9E37_79B9) ^ (own ^ own >> 32) as u32 ^ salt)
}

/// How many points each man's `craft` is over the usual man of his spot and
/// age among them.
pub(crate) fn stand<'a>(players: impl Iterator<Item = &'a Player>) -> Vec<f64> {
    let group = |p: &Player| (p.position.index(), p.age.min(63) as usize);
    let men: Vec<_> = players.map(|p| (group(p), craft(p.position, &p.attributes))).collect();
    let mut sums = vec![[(0.0, 0.0); 64]; POSITION_COUNT];
    for &((spot, age), craft) in &men {
        let s = &mut sums[spot][age];
        *s = (s.0 + craft, s.1 + 1.0);
    }
    men.into_iter().map(|((spot, age), craft)| craft - sums[spot][age].0 / sums[spot][age].1).collect()
}

/// In a standard career the best boys pull away from their class all the way
/// to 18, each toward a ceiling of his own. An open career has none, so a boy
/// who is in high school on the day it starts has what was still to come in
/// his skills from that day on: the most before his first season, nothing
/// after his last. So the classes already there come out as far apart as the
/// ones who grow up after them (classes of 250,000 switched over at 14, 15,
/// 16 and 17). His seasons so far move with him.
pub(crate) fn keep_promise(p: &mut Player, stands: f64) {
    let open = if p.train.pending() { 1.0 - p.train.landed(lesson_family(p)) } else { 0.0 };
    let left = 1.0 - (f64::from(p.age) - open - f64::from(LATEST)) / 4.0;
    if left <= 0.0 {
        return;
    }
    let more = TO_COME * left.min(1.0).same_powf(RUNS_OUT) * stands;
    let before = p.overall();
    for a in Attr::ALL.into_iter().filter(|&a| drilled(a)) {
        p.attributes.set(a, clamp(p.attributes.get(a) + more, MIN_RATING, RATING_BOUND));
    }
    let moved = p.overall() - before;
    for season in &mut p.history {
        season.overall_start += moved;
        season.overall += moved;
        season.performance = season.performance.get().map(|v| v + moved).into();
    }
}

/// The past of a man who already plays when an open career starts: his
/// ratings stay, and his past is drawn to fit them. `stands` is where he
/// stands among his age (`stand`).
pub(crate) fn recall(p: &mut Player, culture: f64, father: Bloodline, sports: Sports, stands: f64) {
    let mut rng = stream(p, 0x0A57);
    let [own, coach] = std::array::from_fn(|_| rng.normal(0.0, 1.0));
    // Of the gap between two boys at 14 their years make about a quarter, and
    // less of it is left the older they are.
    let left = (-FADES * (f64::from(p.age) - f64::from(LATEST)).max(0.0)).same_exp();
    let (years, all) = ((BEGAN_SD * left).same_powi(2), APART * APART * (0.6 + 0.4 * left * left));
    let share = years / all;
    let ahead = stands * share / left.max(0.05) + BEGAN_SD * (1.0 - share).sqrt() * own;
    let began = BEGAN - CULTURE_YEARS * culture * (1.0 - share) - ahead / YEAR;
    let past = Past::boy(began, coach, culture, father, sports);
    p.learning.get_or_insert_default().set_past(past);
}
