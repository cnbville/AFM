//! How a defense answers a pass play it keeps seeing today, and how the
//! offense answers back (section 12, topic 12's "AI defenses adjust").
//!
//! A defense kept only how often each pass was called, on film and today in
//! one pile, and one sum of what every pass had gained. What each play did
//! today was never kept, so an offense could call the same pass that works
//! all game: the calls leaned at most as they had before kickoff, and the
//! men on the field read its routes the twentieth time as they had the first.
//!
//! Now each staff keeps today's passes one by one (`Seen`). From them a
//! coordinator reads two things of every play (`Expect`): how much more
//! likely it is to come than his film said (`sure`), and how much it has
//! hurt (`hurt`). There is no count at which he answers. What he has seen
//! this series he takes in by his Adaptation; at the next series it has been
//! drawn up on the bench. How well he knows one play from another is his
//! Reading, which also cuts one lucky long gain down to one play. The same
//! play from another look is harder to place.
//!
//! Then he moves four things, all a little and all with a price:
//!
//! - The coverage and the blitz (`calling`): toward what the call table says
//!   gives this play up least, as far as it has hurt. What that coverage
//!   gives up elsewhere is there to take. His head coach's standing calls
//!   and the call sheet still decide what he may call.
//! - The help: the deep man nearest the receiver who did the damage shades
//!   to him, and the nearest underneath man to where he has been breaking.
//! - The leverage: every man told to expect the play reads its routes sooner
//!   (`Watch`). A receiver on another route off the same stem fools him, and
//!   he is late by as much: the double move, the counter off the play.
//! - The gamble: he jumps the route more often, right or wrong.
//!
//! The offense sees it too. Its coordinator notices what they sit on
//! (`Memory::sat_on`), leaves that play for a while and goes to the ones
//! whose routes start the same and break the other way (`telling`).
//!
//! Real NFL offenses and defenses, 2022-25 (`data/real-world/repeat_pass.json`,
//! `scripts/repeat_pass.py`), and the sizes' results are in
//! `docs/match-engine.md`, "Defenses answer a repeated pass". Proposed, not
//! confirmed.

use super::calling::Memory;
use super::playbook::{
    Formation, ORole, PASS_CONCEPTS, PassDepth, Route, drawn, film_concept, pass_concept, route_for,
};
use super::roster::Caller;
use crate::rng::clamp;
use crate::same::Same;

/// One of the offense's dropbacks today, as the staff logs it.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Seen {
    /// The library concept it is filed under (`playbook::film_concept`).
    pub concept: u8,
    /// The look it came from (`Formation::look`).
    pub look: u16,
    /// The offense's drive it came on.
    pub series: u16,
    pub epa: f32,
    /// The man thrown to, by player index.
    pub target: Option<u16>,
    /// The man the passer looked at first, by player index (lane D06). None
    /// on a screen, a throw off a run call and a drive saved before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<u16>,
}

/// What a coordinator makes of one pass play today.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Expect {
    pub concept: usize,
    /// How likely he thinks it is on their next pass, 0 to 1.
    pub now: f64,
    /// How much more likely than his film said.
    pub sure: f64,
    /// EPA a call it has gained, from nothing.
    pub hurt: f64,
    /// The man it has hurt him with.
    pub man: Option<usize>,
}

/// What a play on the bench is worth to a coordinator of Adaptation 0 and
/// 20, and one seen in the series that is still going.
const TOLD: (f64, f64) = (0.4, 1.0);
const LIVE: (f64, f64) = (0.0, 0.7);
/// How much of it is left each series later.
const FADE: f64 = 0.9;
/// The same play from another look.
const OTHER_LOOK: f64 = 0.7;
/// How many of their passes he places rightly, at Reading 0 and 20.
const PLACED: (f64, f64) = (0.5, 1.0);
/// Passes' worth of "what the film said" his read starts from, and calls'
/// worth of "nothing yet" for what the play gained.
const FILM_PRIOR: f64 = 4.0;
const HURT_PRIOR: f64 = 1.5;
/// Where he cuts one play's EPA: 4 points, less by his Reading.
const ONE_PLAY: (f64, f64) = (4.0, 0.12);

fn from_to((a, b): (f64, f64), rating: f64) -> f64 {
    a + (b - a) * clamp(rating / 20.0, 0.0, 1.0)
}

/// What coordinator `c` expects of the passes he has seen today, from the
/// look in front of him, the surest first. Empty before the first one.
pub fn expect(mem: &Memory, c: &Caller, look: usize) -> Vec<Expect> {
    let log = &mem.opp_pass_log;
    if log.is_empty() {
        return Vec::new();
    }
    let n = PASS_CONCEPTS.len();
    let (told, live) = (from_to(TOLD, c.adaptation), from_to(LIVE, c.adaptation));
    let placed = from_to(PLACED, c.reading);
    let cut = ONE_PLAY.0 - ONE_PLAY.1 * c.reading;
    // Today's passes are in `opp_concepts` with the film's: take them out.
    let mut film = mem.opp_concepts;
    let (mut seen, mut epa, mut all) = (vec![0.0; n], vec![0.0; n], 0.0);
    for s in log {
        let k = s.concept as usize;
        if k >= n {
            continue;
        }
        film[k] = (film[k] - 1.0).max(0.0);
        let age = mem.opp_series.saturating_sub(s.series);
        let w = if age == 0 { live } else { told * FADE.same_powi(age as i32 - 1) };
        let w = w * if s.look as usize == look { 1.0 } else { OTHER_LOOK };
        seen[k] += w;
        epa[k] += w * (s.epa as f64).min(cut);
        all += w;
    }
    let tape: f64 = film.iter().sum::<f64>() + 4.0;
    let mut out: Vec<Expect> = (0..n)
        .filter(|&k| seen[k] > 0.0)
        .filter_map(|k| {
            let usual = (film[k] + 4.0 / n as f64) / tape;
            let now = (placed * seen[k] + FILM_PRIOR * usual) / (all + FILM_PRIOR);
            let sure = now - usual;
            (sure > 0.0).then(|| Expect {
                concept: k,
                now,
                sure,
                hurt: (epa[k] / (seen[k] + HURT_PRIOR)).max(0.0),
                man: hurt_by(log, k),
            })
        })
        .collect();
    out.sort_by(|a, b| b.sure.same_cmp(&a.sure).then(a.concept.cmp(&b.concept)));
    out
}

/// From this many of today's dropbacks on, a coordinator sees whom the passer
/// looks at first.
const FED_FROM: usize = 10;
/// The share of today's first looks one man may have before he answers, the
/// chance of a second man on him each share past it, and the most he does it.
const FED_SHARE: f64 = 0.5;
const FED_SLOPE: f64 = 3.0;
const FED_MAX: f64 = 0.4;

/// The man the offense looks at first most today and his share of its first
/// looks, as coordinator `c` places them: as many of them rightly as he does
/// their plays (`PLACED`), so a poor reader is slow to see it. None before
/// `FED_FROM` dropbacks.
fn looked_at(mem: &Memory, c: &Caller) -> Option<(usize, f64)> {
    let mut men: Vec<(u16, usize)> = Vec::new();
    let mut all = 0;
    for f in mem.opp_pass_log.iter().filter_map(|s| s.first) {
        all += 1;
        match men.iter_mut().find(|m| m.0 == f) {
            Some(m) => m.1 += 1,
            None => men.push((f, 1)),
        }
    }
    if all < FED_FROM {
        return None;
    }
    let (man, n) = men.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))?;
    Some((man as usize, from_to(PLACED, c.reading) * n as f64 / all as f64))
}

/// The man the offense keeps looking at first today and how likely
/// coordinator `c` puts a second man on him this snap (lane D06): the further
/// one man's share of today's first looks is past a half, the more often. The
/// price is real: with two men on one receiver the others see single
/// coverage.
pub fn fed(mem: &Memory, c: &Caller) -> Option<(usize, f64)> {
    let (man, share) = looked_at(mem, c)?;
    let p = clamp((share - FED_SHARE) * FED_SLOPE, 0.0, FED_MAX);
    (p > 0.0).then_some((man, p))
}

/// The man the defense expects the ball to go to and how sure it is, 0 to 1:
/// nobody until one man has half of today's first looks, wholly sure when he
/// has them all. What it does with it is in the throw (`EXPECT_SOONER`,
/// `EXPECT_LATER`) and the jumped route (`EXPECT_JUMP`).
pub fn expected(mem: &Memory, c: &Caller) -> Option<(usize, f64)> {
    let (man, share) = looked_at(mem, c)?;
    let sure = clamp((share - FED_SHARE) / (1.0 - FED_SHARE), 0.0, 1.0);
    (sure > 0.0).then_some((man, sure))
}

/// Seconds sooner a defender wholly sure of the ball's man breaks on a throw
/// to him, seconds later on a throw to anybody else, and how much more often
/// (times his usual chance) the man on him jumps his route. The first is what
/// 10 points of coverage are worth on a throw. With them a man named on every
/// pass earns his team nothing over its own order, and each 10 points more of
/// a game's looks cost a throw to him 0.012 EPA (real NFL 0.011, 16,296
/// charted throws, 2022-24). Proposed, not confirmed.
pub const EXPECT_SOONER: f64 = 0.15;
pub const EXPECT_LATER: f64 = 0.05;
pub const EXPECT_JUMP: f64 = 5.0;

/// The man a play has gained the most with today.
fn hurt_by(log: &[Seen], concept: usize) -> Option<usize> {
    let mut men: Vec<(u16, f32)> = Vec::new();
    for s in log.iter().filter(|s| s.concept as usize == concept) {
        let Some(t) = s.target else { continue };
        match men.iter_mut().find(|m| m.0 == t) {
            Some(m) => m.1 += s.epa,
            None => men.push((t, s.epa)),
        }
    }
    men.into_iter().filter(|m| m.1 > 0.0).max_by(|a, b| a.1.same_cmp(&b.1).then(b.0.cmp(&a.0))).map(|m| m.0 as usize)
}

/// How far the calls lean from what the table says a look gives up to the
/// plays he expects, on the log of a coverage's weight and on the log odds
/// of a blitz: a yard past the play's own average, from a play sure to come
/// that gains a point of EPA a call.
const COVER: f64 = 2.0;
const RUSH: f64 = 2.0;

/// What a look gives up to the plays he expects past their own average, in
/// the table's yards, as far as each is sure to come and has hurt.
fn given(of: &[Expect], values: impl Fn(usize) -> f64) -> f64 {
    of.iter().filter(|e| e.hurt > 0.0).map(|e| e.sure * e.hurt * values(e.concept)).sum()
}

/// The lean on a coverage's weight; `values` a concept's yards against it
/// past the concept's average.
pub fn cover_lean(of: &[Expect], values: impl Fn(usize) -> f64) -> f64 {
    -COVER * given(of, values)
}

/// The lean on the odds of a blitz; `values` a concept's yards against the
/// blitz past what it gains against four, past what every concept does.
pub fn rush_lean(of: &[Expect], values: impl Fn(usize) -> f64) -> f64 {
    -RUSH * given(of, values)
}

/// A play the defense has been told to expect on this snap.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Watch {
    pub concept: u8,
    /// How hard they sit on it, 0 to 1.
    pub sure: f64,
    /// The man it has hurt them with, by player index.
    pub man: Option<usize>,
}

/// How hard a coordinator tells his men to sit on a play that has gained
/// nothing, and the EPA a call at which he is halfway to all of it.
const WARNED: f64 = 0.4;
const WARNED_HALF: f64 = 0.15;

/// A man who sits on one play is beaten by the others, so he plays the odds:
/// how likely the play must be for him to give it half of himself, a little
/// over two in five, where being right pays for being fooled (`FOOLED`), and
/// how sharply that turns. At one pass in five he gives it a twentieth, at
/// half of them two thirds.
const EVEN_ODDS: f64 = 0.42;
const ODDS_TURN: i32 = 4;

/// The two plays he expects the most, as his men are told them.
pub fn watch(of: &[Expect]) -> [Option<Watch>; 2] {
    let told = |e: &Expect| {
        let warned = WARNED + (1.0 - WARNED) * e.hurt / (e.hurt + WARNED_HALF);
        let sit = 1.0 / (1.0 + (EVEN_ODDS / e.now).same_powi(ODDS_TURN));
        Watch { concept: e.concept as u8, sure: sit * warned, man: e.man }
    };
    let mut all: Vec<Watch> = of.iter().map(told).collect();
    all.sort_by(|a, b| b.sure.same_cmp(&a.sure).then(a.concept.cmp(&b.concept)));
    [all.first().copied(), all.get(1).copied()]
}

/// How a receiver's route starts and where it breaks, as a defender places
/// it.
#[derive(Clone, Copy, PartialEq)]
enum Stem {
    /// Blocks, or leaks out late: nothing to read.
    None,
    /// Breaks at once: the slant, the flat, the drag, the screens.
    Quick(std::mem::Discriminant<Route>),
    /// Runs at him first, then breaks at a depth.
    Up(std::mem::Discriminant<Route>, f64),
}

fn stem(r: Route) -> Stem {
    let kind = std::mem::discriminant::<Route>;
    match r {
        Route::Block | Route::CheckRelease => Stem::None,
        Route::Slant
        | Route::Flat
        | Route::Drag
        | Route::Swing
        | Route::Bubble
        | Route::Tunnel
        | Route::Angle
        | Route::Screen => Stem::Quick(kind(&r)),
        // Straight up the field, and the routes that sit down.
        Route::Go | Route::Fade | Route::Seam | Route::Wheel => Stem::Up(kind(&Route::Go), 40.0),
        Route::Curl(d) | Route::Hitch(d) | Route::Sit(d) => Stem::Up(kind(&Route::Curl(0.0)), d),
        r => Stem::Up(kind(&r), r.depth()),
    }
}

/// How far apart two breaks of one kind may be and still be one route.
const SAME_BREAK: f64 = 3.0;
/// How wrong a man is who sat on one route and got another, against how
/// right he is on his own: one that starts the same and breaks another way,
/// or any other when he was driving on a quick one; and a quick one in front
/// of him when he was waiting on a break downfield.
const FOOLED: f64 = -0.8;
const SURPRISED: f64 = -0.3;

/// What a man who expects a receiver on route `told` gets from sitting on
/// it when he runs `ran`: 1 right, below nothing fooled.
pub fn telling(told: Route, ran: Route) -> f64 {
    match (stem(told), stem(ran)) {
        (Stem::None, _) | (_, Stem::None) => 0.0,
        (Stem::Up(a, x), Stem::Up(b, y)) if a == b && (x - y).abs() <= SAME_BREAK => 1.0,
        (Stem::Up(..), Stem::Up(..)) => FOOLED,
        (Stem::Quick(a), Stem::Quick(b)) if a == b => 1.0,
        (Stem::Quick(_), _) => FOOLED,
        (Stem::Up(..), Stem::Quick(_)) => SURPRISED,
    }
}

/// Seconds sooner a man told to expect a route, and sure of it, reads it
/// (0.6 until the rush's timing lane, 2026-12-29: a passer with a real
/// one's time finds the next man more often, which took half of what
/// sitting on a play was worth; proposed, not confirmed).
const SOONER: f64 = 0.8;

/// Seconds sooner (below nothing, later) the defense reads the man at `role`
/// on the route he `ran`, from the plays it was told to expect.
/// (`inside`: with the slot receiver on the play's inside route; a defense
/// told to expect a play knows it both ways.)
pub fn sooner(on: &[Option<Watch>; 2], f: &Formation, role: ORole, ran: Route, inside: bool) -> f64 {
    on.iter()
        .flatten()
        .map(|w| {
            let told = super::playbook::route_in(drawn(w.concept as usize, inside), f, role);
            SOONER * w.sure * telling(told, ran)
        })
        .sum()
}

/// How far the help moves to where a sure play hurts them, as a share of the
/// way there: the deep man across to the receiver, the underneath man to his
/// break.
pub const HELP_DEEP: f64 = 0.5;
pub const HELP_UNDER: f64 = 1.0;
/// An underneath man this far from the break leaves most of it alone.
pub const HELP_NEAR: f64 = 5.0;

/// How much of what they sat on this pass the offense's booth adds to what
/// it knows, a pass.
const NOTICE: f64 = 0.3;

/// The offense's booth sees what the defense sat on (`Memory::sat_on`).
pub fn notice(mem: &mut Memory, on: &[Option<Watch>; 2]) {
    for x in mem.sat_on.iter_mut() {
        *x *= 1.0 - NOTICE as f32;
    }
    for w in on.iter().flatten() {
        mem.sat_on[w.concept as usize] += (NOTICE * w.sure) as f32;
    }
}

/// How far a coordinator who sees everything leaves a play they sit on, and
/// goes to the ones off the same stems, on the log of its weight.
const COUNTER: f64 = 3.0;

/// How right a defense that sits on each play is about each other one: its
/// first three reads' routes, the first counting most.
fn right_about() -> &'static Vec<Vec<f64>> {
    static T: std::sync::OnceLock<Vec<Vec<f64>>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        PASS_CONCEPTS
            .iter()
            .map(|told| {
                PASS_CONCEPTS
                    .iter()
                    .map(|ran| {
                        // The men the call throws to, and what they were
                        // expected to run.
                        ran.reads
                            .iter()
                            .zip([0.5, 0.3, 0.2])
                            .map(|(&o, w)| w * telling(route_for(told, o), route_for(ran, o)))
                            .sum()
                    })
                    .collect()
            })
            .collect()
    })
}

/// How hard a defense sits on a play before its coach or the play's why
/// says so. Only the words read it.
pub const SAT_WORDS: f64 = 0.15;

/// The pass that punishes a defense sitting on `concept` the most.
pub fn counter(concept: usize) -> usize {
    let t = &right_about()[concept];
    (0..t.len())
        .filter(|&k| {
            let c = &PASS_CONCEPTS[k];
            c.depth != PassDepth::Screen && !super::playbook::is_rpo_half(c) && !c.play_action
        })
        .min_by(|&a, &b| t[a].same_cmp(&t[b]))
        .unwrap_or(concept)
}

/// The offense's lean on a pass concept's weight, from what its coordinator
/// has seen the defense sit on. A screen's routes fool nobody.
pub fn answer_back(mem: &Memory, c: &Caller, concept: usize) -> f64 {
    let sees = clamp((c.reading + c.adaptation) / 40.0, 0.0, 1.0);
    let k = film_concept(concept);
    let t = right_about();
    let covered: f64 = mem
        .sat_on
        .iter()
        .enumerate()
        .filter(|x| *x.1 > 0.0)
        .map(|(s, &x)| {
            let right = if s == k {
                1.0
            } else if pass_concept(concept).depth == PassDepth::Screen {
                0.0
            } else {
                t[s][k]
            };
            x as f64 * right
        })
        .sum();
    -COUNTER * sees * covered
}
