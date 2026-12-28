//! The triple option and the plays around it (option offense, lane OP1;
//! `docs/design/option-offense.md`).
//!
//! On the triple option the line leaves two men alone on the side the play
//! goes. The quarterback reads the first, the man on or outside the
//! tackle's outside shoulder, for the fullback's dive: he gives it unless
//! that man takes it. Kept, he runs at the second, the next man out, with
//! the pitch man outside him, and pitches when that man takes him. The
//! midline reads the first lineman past the center the same way and has no
//! pitch. The defense answers with a man on each of the three: the dive,
//! the quarterback and the pitch, every man keeping his job or losing it
//! by his Discipline and Play Recognition.
//!
//! The low blocks an option line throws are here too: who may cut whom,
//! and where, by each season's rules (`low_block_ok`).
//!
//! Every size here is proposed, not confirmed.

use super::fouls::Fouls;
use super::geom::{DT, V2, mid, v2};
use super::playbook::{ORole, PlayKind, RunConcept};
use super::rules::{TRAIT_STEP, trait_norm};
use super::scrimmage::{MESH_HOLD, READ_CRASH_LEGS, READ_SHOW, Snap, mesh_sell};
use super::sim::{Foul, FoulKind, MAX_AGENTS, Sim, TRY_GAP, ramp};
use crate::attributes::Attr;
use crate::player::Level;
use crate::rng::clamp;
use crate::same::Same;

/// The part of the option a defender has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Duty {
    /// The fullback's dive.
    Dive,
    /// The quarterback.
    Keeper,
    /// The pitch man.
    Pitch,
}

/// What the quarterback does with the ball on an option (lane OP3): what an
/// order from the sideline tells him to do, and what he did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Order {
    Give,
    Keep,
    Pitch,
}

impl Order {
    pub const ALL: [Order; 3] = [Order::Give, Order::Keep, Order::Pitch];
    pub fn name(self) -> &'static str {
        ["give", "keep", "pitch"][self as usize]
    }
    pub fn of(name: &str) -> Option<Order> {
        Order::ALL.into_iter().find(|o| o.name() == name)
    }
}

/// What a caller can order on a run the quarterback reads (none on a run he
/// doesn't): the triple option has all three, the midline and the zone read
/// no pitch, the speed option no give.
pub fn orders(rc: RunConcept) -> &'static [Order] {
    match rc {
        RunConcept::TripleOption => &Order::ALL,
        RunConcept::Midline | RunConcept::ZoneRead => &[Order::Give, Order::Keep],
        RunConcept::SpeedOption => &[Order::Keep, Order::Pitch],
        _ => &[],
    }
}

/// A man the quarterback read on an option, and what he did about him.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReadMan {
    pub id: u32,
    /// What the man took: the dive (the back), the quarterback or the pitch.
    pub took: Duty,
    /// What the quarterback did with the ball on him.
    pub did: Order,
    /// Whether that was the right answer to what he took. On an order it is
    /// what the read would have said.
    pub right: bool,
    /// When, in seconds after the snap.
    pub at: f32,
}

/// An option as it was read (lane OP3): kept on the play for the play log
/// and the 2D view. Only a record: the reads are made in `keeps`,
/// `pitch_read` and `scrimmage`'s own two.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OptionRead {
    pub play: RunConcept,
    /// The caller's order (None: he read it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<Order>,
    /// The man read at the mesh; None when a block or a fall took him out
    /// of it, and on the speed option, which has no mesh.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<ReadMan>,
    /// The man read for the pitch; None when it never came to that read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second: Option<ReadMan>,
    /// Where the ball went in the end.
    pub went: Order,
}

impl OptionRead {
    /// The reads he made, in order.
    pub fn reads(&self) -> impl Iterator<Item = &ReadMan> {
        self.first.iter().chain(self.second.iter())
    }
    /// Whether he read it right: None when there was nobody to read or the
    /// ball went where it was ordered.
    pub fn right(&self) -> Option<bool> {
        if self.order.is_some() {
            return None;
        }
        self.reads().map(|r| r.right).reduce(|a, b| a && b)
    }
    /// The read in words: who he read, what the man did and whether the
    /// quarterback was right (`name`: a player's name from his id).
    pub fn words(&self, name: impl Fn(u32) -> String) -> String {
        let back = if self.play == RunConcept::ZoneRead { "the back" } else { "the dive" };
        let took = |d: Duty| match d {
            Duty::Dive => format!("took {back}"),
            Duty::Keeper => "took the quarterback".to_string(),
            Duty::Pitch => "took the pitch".to_string(),
        };
        let did = |o: Order| match o {
            Order::Give => "gave it",
            Order::Keep => "kept it",
            Order::Pitch => "pitched it",
        };
        let should = |m: &ReadMan, first: bool| match (m.took, first) {
            (Duty::Dive, _) => "a keep",
            (_, true) => "a give",
            (Duty::Pitch, false) => "a keep",
            (_, false) => "a pitch",
        };
        if let Some(o) = self.order {
            let mut w = format!("Ordered {}: he read nobody.", o.name());
            for (m, first) in self.first.iter().map(|m| (m, true)).chain(self.second.iter().map(|m| (m, false))) {
                w.push_str(&format!(" {} {}, so the read was {}.", name(m.id), took(m.took), should(m, first)));
            }
            return w;
        }
        let mut w = String::new();
        if let Some(m) = &self.first {
            w = format!("He read {}, who {}, and {}: ", name(m.id), took(m.took), did(m.did));
            w.push_str(if m.right { "the right read." } else { "the wrong read." });
        } else if self.play != RunConcept::SpeedOption {
            w = format!("The man he reads was blocked, so he {}.", did(self.went));
        }
        if let Some(m) = &self.second {
            if !w.is_empty() {
                w.push(' ');
            }
            w.push_str(&format!(
                "{} {}, who {}, and {}: ",
                if self.first.is_some() { "Then he read" } else { "He read" },
                name(m.id),
                took(m.took),
                did(m.did)
            ));
            w.push_str(if m.right { "the right read." } else { "the wrong read." });
        } else if self.went != Order::Give && orders(self.play).contains(&Order::Pitch) {
            if !w.is_empty() {
                w.push(' ');
            }
            w.push_str(if self.went == Order::Pitch {
                "Nobody was left to read outside, so he pitched it."
            } else {
                "He turned up before a pitch read."
            });
        }
        w
    }
}

/// Keeps the read at the mesh (`first`) or for the pitch on the play.
pub(super) fn note(sim: &mut Sim, s: &Snap, first: bool, did: Order, man: Option<(usize, Duty, bool)>) {
    let PlayKind::Run(play) = s.call.kind else { return };
    let at = sim.t as f32;
    let man = man.map(|(k, took, right)| ReadMan { id: sim.agents[k].id, took, did, right, at });
    let n = sim.notes.option.get_or_insert_with(|| {
        Box::new(OptionRead { play, order: s.call.ordered(), first: None, second: None, went: did })
    });
    n.went = did;
    if first {
        n.first = man;
    } else {
        n.second = man;
    }
}

/// How an option staff plays it (option offense OP2): the share of its
/// snaps from the gun or the pistol, and the share it calls out of the
/// Wing-T's book instead of its own. Army and Air Force play about half
/// their snaps from the gun, Navy mixes in the Wing-T. Only an option staff
/// reads it; the typical one, for the tests and the tools, is mostly under
/// center.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mix {
    pub gun: f64,
    pub wing: f64,
}

impl Default for Mix {
    fn default() -> Mix {
        Mix { gun: 0.2, wing: 0.0 }
    }
}

/// A triple option or midline as it runs.
#[derive(Clone, Debug)]
pub struct OptionPlay {
    pub dir: f64,
    pub dive: usize,
    /// The man trailing for the pitch (none on the midline).
    pub pitch: Option<usize>,
    /// The second man read (`Sim::read_key` is the first).
    pub second: Option<usize>,
    /// Each defender's part, as he plays it (one who lost his job plays
    /// another's).
    pub duty: [Option<Duty>; MAX_AGENTS],
    /// The quarterback has kept it and still has the pitch to read.
    pub live: bool,
    /// When he pitched it (0 before).
    pub pitched_at: f64,
}

/// How often the first man read takes the dive with a typical runner at
/// quarterback (`READ_CRASH_LEGS` less a point of the quarterback's legs):
/// on the option he is most staffs' dive man, where the zone read's end is
/// told to sit.
const FIRST_DIVE: f64 = 0.7;
/// How often the second man has the pitch rather than the quarterback, and
/// the force man behind him the other.
const SECOND_PITCH: f64 = 0.6;
/// How often a typical defender loses his job on one option snap, and what
/// moves it: a point of Discipline (on the 20 scale), a point of Play
/// Recognition over his level's typical starter, and how well he knows his
/// front's rules.
const LOST: f64 = 0.10;
const LOST_DISCIPLINE: f64 = 0.012;
const LOST_READ: f64 = 0.003;
const LOST_KNOW: f64 = 0.08;
/// Seconds before a man on the pitch or the quarterback sees the other has
/// the ball once it is pitched.
const SEE_PITCH: f64 = 0.2;
/// How near the second man (yards) the quarterback makes his pitch read,
/// and how near any free man forces it.
const PITCH_READ: f64 = 3.5;
const PITCH_FORCED: f64 = 2.4;
/// How far outside the quarterback (yards) the pitch man must be for an
/// ordered pitch (lane OP3).
pub(super) const PITCH_WIDE: f64 = 2.5;
/// The share of his top speed he runs at the second man with.
const ATTACK: f64 = 0.85;
/// The quarterback's chance to read either man right before his mind for
/// it, half a hundredth a point (Decisions at the mesh, Decisions and Play
/// Recognition on the pitch).
const READ_RIGHT: f64 = 0.6;
const READ_MIND: f64 = 0.005;
/// What is left of a man's speed once he tackles a fullback without the
/// ball, and where the man who sits waits: yards past the line and out from
/// where he stands.
const FAKE_HIT: f64 = 0.5;
const SIT: (f64, f64) = (0.2, 0.8);

/// The speed option ordered pitched (lane OP3): he strings it out along the
/// line at this share of his top speed, this far (yards) behind it, so the
/// back, who starts on the far side of him, gets outside for the pitch. Left
/// to read it he runs for the corner at full speed and outruns his pitch
/// man (4 of 296 pitched). Proposed, not confirmed.
const STRING: f64 = 0.6;
const STRING_DEPTH: f64 = 2.5;

pub(super) fn string_out(sim: &mut Sim, qb: usize, dir: f64) {
    let q = sim.agents[qb].pos;
    let to = v2((sim.los - STRING_DEPTH).max(q.x), q.y + 5.0 * dir) - q;
    let vm = sim.agents[qb].vmax * STRING;
    sim.steer(qb, to.norm().scale(vm));
}

/// Where the pitch man runs on that play: his spot outside the quarterback
/// as it will be when he gets there. A man sent to the spot itself slows as
/// he nears it and trails a quarterback on the move by about 1.8 yards of
/// the 4.5, never far enough outside to take a pitch.
const PITCH_LEAD: f64 = 0.45;

pub(super) fn pitch_lead(sim: &Sim, qb: usize, dir: f64) -> V2 {
    let q = &sim.agents[qb];
    v2(q.pos.x - 1.5, q.pos.y + 4.5 * dir) + q.vel.scale(PITCH_LEAD)
}

/// How often a defender loses his job on one option snap: his Discipline on
/// the 20 scale, his Play Recognition over his level's typical starter, how
/// well he knows his front's rules (0-1) and his week's prep.
fn lost(discipline: f64, read: f64, know: f64, prep: f64) -> f64 {
    let lost = (LOST - LOST_DISCIPLINE * (discipline - 10.0) - LOST_READ * read + LOST_KNOW * (0.9 - know)) * prep;
    clamp(lost, 0.01, 0.4)
}

/// How often this man would lose his job on one option snap, for your
/// staff's week (lane OP3): his Discipline and Play Recognition as somebody
/// reads them, the rest his own.
pub fn loses_job(gp: &super::roster::GamePlayer, level: Level, discipline: f64, recognition: f64) -> f64 {
    let d20 = clamp(10.0 + (discipline - trait_norm(level, Attr::Discipline)) / TRAIT_STEP, 1.0, 20.0);
    let typ = super::synthetic::typical_starter(level, gp.position, Attr::PlayRecognition);
    lost(d20, recognition - typ, gp.know[super::playbook::Family::Front as usize] as f64, gp.prep as f64)
}

/// Whether a run is the option itself: a man read for the dive or the
/// pitch. The zone read is most teams' everyday run and isn't.
pub fn is_option(rc: RunConcept) -> bool {
    matches!(rc, RunConcept::TripleOption | RunConcept::Midline | RunConcept::SpeedOption)
}

/// The first man read: on the triple option the man on the line on or
/// outside the end blocker's outside shoulder, on the midline the first
/// lineman past the center's play-side shoulder.
fn first_key(sim: &Sim, off_n: usize, roles: &[Option<ORole>], rc: RunConcept, dir: f64, by: f64) -> Option<usize> {
    let edge = if rc == RunConcept::Midline {
        by + 0.9 * dir
    } else {
        (0..off_n)
            .filter(|&i| roles[i].is_some_and(|r| r.is_line() || matches!(r, ORole::TE | ORole::TE2 | ORole::TE3)))
            .map(|i| sim.agents[i].pos.y)
            .fold(by, |e, y| if (y - e) * dir > 0.0 { y } else { e })
    };
    let out = |d: usize| (sim.agents[d].pos.y - edge) * dir;
    (off_n..sim.agents.len())
        .filter(|&d| sim.agents[d].pos.x < sim.los + 2.5 && out(d) > -0.5 && out(d) < 5.0)
        .min_by(|&a, &b| out(a).same_cmp(&out(b)))
}

/// The second man read: the next man out from the first, near the line.
fn second_key(sim: &Sim, off_n: usize, first: Option<usize>, dir: f64, by: f64) -> Option<usize> {
    let from = first.map_or(by + 3.0 * dir, |k| sim.agents[k].pos.y);
    let cost = |d: usize| (sim.agents[d].pos.x - sim.los) + 0.6 * (sim.agents[d].pos.y - from) * dir;
    (off_n..sim.agents.len())
        .filter(|&d| {
            let p = sim.agents[d].pos;
            Some(d) != first && (p.y - from) * dir > 0.5 && (p.y - by).abs() < 11.0 && p.x < sim.los + 9.0
        })
        .min_by(|&a, &b| cost(a).same_cmp(&cost(b)))
}

/// Sets the play up at the snap: who is read, who has which part on
/// defense, and who lost his.
pub(super) fn set_up(
    sim: &mut Sim,
    s: &Snap,
    off_n: usize,
    roles: &[Option<ORole>],
    rc: RunConcept,
    dive: usize,
    pitch: Option<usize>,
) {
    let (dir, by, los) = (s.call.dir, s.ball_y, sim.los);
    let first = first_key(sim, off_n, roles, rc, dir, by);
    let second = pitch.and_then(|_| second_key(sim, off_n, first, dir, by));
    let mut duty: [Option<Duty>; MAX_AGENTS] = [None; MAX_AGENTS];
    let takes_dive = sim.rng.chance(clamp(FIRST_DIVE - READ_CRASH_LEGS * s.tac.qb_legs, 0.1, 0.9));
    if let Some(k) = first {
        duty[k] = Some(if takes_dive { Duty::Dive } else { Duty::Keeper });
    }
    // The linebacker behind him has the other one: he scrapes to the
    // quarterback over a man who takes the dive.
    let gate = first.map_or(by + 3.0 * dir, |k| sim.agents[k].pos.y);
    let near = |d: usize| (sim.agents[d].pos.y - gate).abs();
    let behind = (off_n..sim.agents.len())
        .filter(|&d| Some(d) != first && Some(d) != second)
        .filter(|&d| sim.agents[d].label == "LB" && (2.5..7.0).contains(&(sim.agents[d].pos.x - los)))
        .min_by(|&a, &b| near(a).same_cmp(&near(b)));
    if let Some(k) = behind {
        duty[k] = Some(if takes_dive { Duty::Keeper } else { Duty::Dive });
    }
    if let Some(k) = second {
        let wide = sim.rng.chance(SECOND_PITCH);
        duty[k] = Some(if wide { Duty::Pitch } else { Duty::Keeper });
        // The force man behind him covers the pitch when he doesn't.
        let from = sim.agents[k].pos.y;
        let force = (off_n..sim.agents.len())
            .filter(|&d| {
                duty[d].is_none() && Some(d) != first && !matches!(sim.agents[d].label, "DE" | "DT" | "NT" | "LB")
            })
            .filter(|&d| (sim.agents[d].pos.y - by) * dir > 2.0 && sim.agents[d].pos.x < los + 12.0)
            .min_by(|&a, &b| {
                let f = |d: usize| (sim.agents[d].pos.x - los) + 0.5 * (sim.agents[d].pos.y - from).abs();
                f(a).same_cmp(&f(b))
            });
        if let Some(f) = force.filter(|_| !wide) {
            duty[f] = Some(Duty::Pitch);
        }
    }
    // Each keeps his job or loses it (assignment football): the man who
    // loses it plays what he sees, which is another's part.
    for d in off_n..sim.agents.len() {
        let Some(job) = duty[d] else { continue };
        let gp = sim.player(d);
        let typ = super::synthetic::typical_starter(sim.level, gp.position, Attr::PlayRecognition);
        let read = gp.a(Attr::PlayRecognition) - typ;
        let know = gp.know[super::playbook::Family::Front as usize] as f64;
        let prep = gp.prep as f64;
        let lost = lost(sim.trait20(d, Attr::Discipline), read, know, prep);
        let id = sim.agents[d].id;
        sim.agents[d].misfit = false;
        sim.notes.misfits.retain(|&m| m != id);
        if sim.rng.chance(lost) {
            sim.notes.misfits.push(id);
            duty[d] = Some(match job {
                // The dive is in his face: a man inside bites on it, and a
                // man with the dive looks for the quarterback.
                Duty::Keeper if Some(d) != second => Duty::Dive,
                Duty::Keeper => Duty::Pitch,
                Duty::Dive | Duty::Pitch => Duty::Keeper,
            });
        }
    }
    sim.read_key = first;
    sim.read_sit = first.is_some_and(|k| duty[k] == Some(Duty::Keeper));
    sim.opt = Some(OptionPlay { dir, dive, pitch, second, duty, live: false, pitched_at: 0.0 });
}

/// The first read, at the mesh: whether he keeps it. He gives it unless
/// the man he reads takes the dive; a sharp quarterback reads him right more
/// often. On an order from the sideline (lane OP3) he reads nobody: the
/// ball goes where he was told.
pub(super) fn keeps(sim: &mut Sim, s: &Snap, qb: usize) -> bool {
    let order = s.call.ordered();
    let on_dive = !sim.read_sit;
    let key = sim.read_key.filter(|&k| sim.agents[k].engaged.is_none());
    let keep = match (order, key) {
        (Some(o), _) => o != Order::Give,
        (None, None) => false,
        (None, Some(_)) => {
            let right = sim.rng.chance(clamp(READ_RIGHT + READ_MIND * sim.agents[qb].a(Attr::Decisions), 0.5, 0.98));
            right == on_dive
        }
    };
    let took = if on_dive { Duty::Dive } else { Duty::Keeper };
    note(sim, s, true, if keep { Order::Keep } else { Order::Give }, key.map(|k| (k, took, keep == on_dive)));
    keep
}

/// Where the pitch man belongs: about four yards outside the quarterback and
/// a yard and a half behind him, deeper until the ball is out of the mesh.
pub(super) fn trail_spot(sim: &Sim, qb: usize, dir: f64) -> V2 {
    let q = sim.agents[qb].pos;
    let live = sim.opt.as_ref().is_some_and(|o| o.live);
    v2(if live { q.x - 1.5 } else { q.x.min(sim.los - 3.6) }, q.y + 4.5 * dir)
}

/// The kept ball: the quarterback runs at the second man's inside shoulder,
/// a step behind the line.
pub(super) fn attack(sim: &mut Sim, qb: usize) {
    let Some(o) = sim.opt.as_ref() else { return };
    let (dir, me) = (o.dir, sim.agents[qb].pos);
    let y = match o.second.filter(|&k| sim.agents[k].up(sim.t)) {
        Some(k) => sim.agents[k].pos.y - 1.0 * dir,
        None => me.y + 4.0 * dir,
    };
    // Never back inside: he strings it out until he has read him.
    let y = if (y - me.y) * dir < 1.0 { me.y + dir } else { y };
    // Around the first man, behind him, then down to the line.
    let past = sim.read_key.is_none_or(|k| (me.y - sim.agents[k].pos.y) * dir > 0.8);
    let spot = if past { v2(sim.los - 0.8 * sim.goal, y) } else { v2(sim.los - 2.6 * sim.goal, me.y + 3.0 * dir) };
    let vm = sim.agents[qb].vmax * ATTACK;
    sim.steer(qb, (spot - me).norm().scale(vm));
}

/// The pitch read: Some(true) pitches, Some(false) keeps for good and turns
/// up, None strings it out. He reads the second man: he pitches it when that
/// man takes him and keeps it when he stays with the pitch. Ordered to
/// pitch, he does as soon as the pitch is there; ordered to keep, he turns
/// up where he would have read it.
pub(super) fn pitch_read(sim: &mut Sim, s: &Snap, qb: usize, off_n: usize) -> Option<bool> {
    let order = s.call.ordered();
    let o = sim.opt.as_ref()?;
    let (dir, second, pm) = (o.dir, o.second, o.pitch?);
    let duty = second.and_then(|k| o.duty[k]);
    let t = sim.t;
    let (q, p) = (sim.agents[qb].pos, sim.agents[pm].pos);
    if (q.x - sim.los) * sim.goal > 1.0 {
        return Some(false);
    }
    let free = |sim: &Sim, k: usize| sim.agents[k].up(t) && sim.agents[k].engaged.is_none();
    let forced = (off_n..sim.agents.len()).any(|d| {
        let dp = sim.agents[d].pos;
        // Anyone outside him or between him and the line, a linebacker
        // scraping over the top too.
        let ahead = (dp.y - q.y) * dir > -1.0 || (dp.x - q.x) * sim.goal > 0.5;
        free(sim, d) && ahead && dp.dist(q) < PITCH_FORCED
    });
    let there = second.is_some_and(|k| {
        let kp = sim.agents[k].pos;
        kp.dist(q) < PITCH_READ || (kp.y - q.y) * dir < 1.0
    });
    // Past the first man with nobody to read, or out of time, he decides.
    let since = t - sim.read_at;
    let told = order == Some(Order::Pitch) && (p.y - q.y) * dir > PITCH_WIDE;
    if !forced && !there && !told && since < 1.1 {
        return None;
    }
    // The pitch is there: behind him, not across the field, with the man on
    // the edge off him.
    let can = (q.x - p.x) * sim.goal > -0.2 && p.dist(q) < 8.0 && sim.agents[pm].up(t);
    if !can {
        return forced.then_some(false);
    }
    let on_pitch = second.is_some_and(|k| {
        free(sim, k) && (duty == Some(Duty::Pitch) || sim.agents[k].pos.dist(p) < sim.agents[k].pos.dist(q))
    });
    let pitch = match order {
        Some(o) => o == Order::Pitch,
        None => {
            let iq = 0.6 * sim.agents[qb].a(Attr::Decisions) + 0.4 * sim.agents[qb].a(Attr::PlayRecognition);
            let right = sim.rng.chance(clamp(READ_RIGHT + READ_MIND * iq, 0.6, 0.98));
            right != on_pitch
        }
    };
    let took = if on_pitch { Duty::Pitch } else { Duty::Keeper };
    let man = second.filter(|&k| free(sim, k)).map(|k| (k, took, pitch != on_pitch));
    note(sim, s, false, if pitch { Order::Pitch } else { Order::Keep }, man);
    Some(pitch)
}

/// A defender playing his part of the option until he sees where the ball
/// went. False when he has none, or has seen it: he plays the run as on any
/// other.
pub(super) fn play_duty(sim: &mut Sim, i: usize, qb: usize) -> bool {
    let Some(o) = sim.opt.as_ref() else { return false };
    let Some(duty) = o.duty[i] else { return false };
    let first = Some(i) == sim.read_key;
    let (dir, dive, pitch, live, pitched_at) = (o.dir, o.dive, o.pitch, o.live, o.pitched_at);
    let (t, los, goal) = (sim.t, sim.los, sim.goal);
    // The first man read is taught his part from his first step; the rest
    // play it once they read the run.
    if t < if first { READ_SHOW } else { READ_SHOW.max(sim.agents[i].read_at) } {
        return false;
    }
    let Some(c) = sim.carrier() else { return false };
    if sim.agents[c].side != 0 {
        return false;
    }
    let me = sim.agents[i].pos;
    let after = sim.read_at > 0.0;
    let seen = if pitched_at > 0.0 {
        t >= pitched_at + SEE_PITCH
    } else {
        after && t >= sim.read_at + MESH_HOLD * mesh_sell(sim, qb)
    };
    // The man on the dive plays the fullback, ball or no ball: until he
    // sees the pull he makes no try at the quarterback, and once he has the
    // fake in his arms his next try waits its beat, as after any try, and
    // his feet stop.
    if duty == Duty::Dive && !seen && after && c != dive {
        let hit = me.dist(sim.agents[dive].pos) < 1.4;
        let a = &mut sim.agents[i];
        a.last_try = a.last_try.max(if hit { t } else { t - TRY_GAP + DT });
        if hit {
            a.vel = a.vel.scale(FAKE_HIT);
        }
    }
    if first {
        // He crashes down the line on the fullback, or sits on the edge
        // and squeezes on the quarterback; the ride holds him on it a beat
        // after the ball goes the other way.
        let dp = sim.agents[dive].pos;
        match duty {
            Duty::Dive if c == dive || !after && me.dist(dp) < 1.5 => sim.pursue(i, dive),
            Duty::Dive if !seen => {
                let y = sim.mood.snap_y + if pitch.is_some() { 1.6 } else { 0.4 } * dir;
                let spot = if after { dp } else { v2(los - 0.5 * goal, y) };
                sim.go_to(i, spot, 1.0);
            }
            Duty::Keeper | Duty::Pitch if after && c == qb => sim.pursue(i, qb),
            Duty::Keeper | Duty::Pitch if !seen => {
                // Feet at home on the edge: he waits for the quarterback and
                // gives up the dive inside him.
                sim.go_to(i, v2(los + SIT.0 * goal, me.y + SIT.1 * dir), 0.35);
            }
            _ => return false,
        }
        return true;
    }
    match duty {
        Duty::Dive => {
            if seen && c != dive {
                return false;
            }
            let dp = sim.agents[dive].pos;
            if me.dist(dp) < 2.5 {
                sim.pursue(i, dive);
            } else {
                sim.go_to(i, v2(los + 1.5 * goal, dp.y + 0.6 * dir), 1.0);
            }
            true
        }
        Duty::Keeper => {
            if c == qb && after {
                sim.pursue(i, qb);
                return true;
            }
            if seen {
                return false;
            }
            // Over the top of the first man read, to where a kept ball
            // turns up.
            let gate = sim.read_key.map_or(me.y, |k| sim.agents[k].pos.y);
            let y = if (gate + 1.2 * dir - me.y) * dir > 0.0 { gate + 1.2 * dir } else { me.y };
            sim.go_to(i, v2(los + 0.8 * goal, y), 0.85);
            true
        }
        Duty::Pitch => {
            let Some(pm) = pitch else { return false };
            if c == pm && seen {
                return false;
            }
            if c == dive && seen || after && c == qb && !live && seen {
                return false;
            }
            let y = sim.agents[pm].pos.y - 1.0 * dir;
            let y = if (y - me.y) * dir > 0.0 { y } else { me.y };
            sim.go_to(i, v2(los + 0.5 * goal, y), 0.95);
            true
        }
    }
}

// ------------------------------------------------------------- low blocks

/// Where everyone lined up, for judging a low block (`low_block_ok`): the
/// low blocks an option staff's men may throw this snap.
#[derive(Clone, Debug)]
pub struct Cuts {
    pub year: i32,
    from: [V2; MAX_AGENTS],
    moving: u32,
    /// Who has made up his mind to stay high or go low on this play: once.
    tried: u32,
}

/// One low block, as an official sees it: who threw it, from where, on whom
/// and where they met. Yards; `lateral` and `depth` from the ball at the
/// snap (depth past the line positive).
#[derive(Clone, Copy, Debug)]
pub struct Low {
    /// He was on the line of scrimmage at the snap, one of the five or a
    /// tight end beside them.
    pub line: bool,
    /// How far from the ball he lined up, and whether he was moving.
    pub from: f64,
    pub moving: bool,
    /// The man he cut was on the line inside the free-blocking zone.
    pub down_man: bool,
    pub lateral: f64,
    pub depth: f64,
    /// How squarely they met: 1 from straight ahead of the man, 0 from the
    /// side, -1 from behind.
    pub front: f64,
    /// Driving out toward the nearest sideline (not back at the ball).
    pub outward: bool,
    /// Seconds after the snap.
    pub t: f64,
}

/// The tackle box, yards either side of the ball and past the line, and how
/// square "from the front" is.
const BOX: f64 = 5.0;
const FRONT: f64 = 0.5;

/// Whether a block below the waist is legal, by the rule book and the
/// season (`docs/design/option-offense.md`, "OP1 built", has a source for
/// each step). College to 2010: anyone but a man split out coming back at
/// the ball. 2011 to 2015: linemen near the ball anywhere; the rest from
/// the front or driving out. 2016 and 2017: the rest from the front only.
/// 2018 to 2021: nobody more than 5 yards past the line, and everyone but
/// the interior linemen from the front. From 2022: only linemen and backs
/// set inside the tackle box, inside it. High school: linemen on linemen in
/// the free-blocking zone, from 2021 only at the snap. No NFL staff teaches
/// it.
pub fn low_block_ok(book: Fouls, year: i32, b: &Low) -> bool {
    let near = b.line && b.from <= 7.0;
    let front = b.front >= FRONT;
    match book {
        Fouls::Nfl => false,
        Fouls::Nfhs => {
            b.line
                && b.down_man
                && b.from <= 4.0
                && b.lateral <= 4.0
                && b.depth.abs() <= 3.0
                && b.front > 0.0
                && (year < 2021 || b.t <= 0.6)
        }
        Fouls::Ncaa => {
            if b.front < 0.0 {
                return false;
            }
            let set_back = !b.line && b.from <= BOX && !b.moving;
            match year {
                ..=2010 => b.from <= 8.0 || b.outward || b.depth > 10.0,
                2011..=2015 => near || set_back || front || b.outward,
                2016..=2017 => near || set_back || front,
                2018..=2021 => b.depth <= 5.0 && (near && b.lateral <= BOX || front),
                _ => (b.line && b.from <= BOX || set_back) && b.lateral <= BOX && b.depth <= 5.0,
            }
        }
    }
}

/// How often an option staff's lineman goes low where he may, and a back or
/// receiver on the edge or at the second level.
const CUT_LINE: f64 = 0.35;
const CUT_EDGE: f64 = 0.45;
/// How often a typical cut puts his man down, and a point of the blocker's
/// quickness over the defender's. His size has no say: that is why teams
/// short of size teach it.
const CUT_LANDS: f64 = 0.65;
const CUT_POINT: f64 = 0.007;
/// Seconds the defender is down, and the blocker, who left his feet.
const CUT_DOWN: (f64, f64) = (0.9, 0.5);
const CUT_SELF: (f64, f64) = (0.9, 0.3);
/// How far off a typical blocker judges the angle of a low block, and the
/// share of the plain fouls the crew flags.
const CUT_JUDGE: f64 = 0.05;
const CUT_FLAG: f64 = 0.7;

/// The low blocks open to this snap's offense: a run by an option staff, at
/// a level whose book has them.
pub(super) fn cuts(sim: &Sim, year: i32) -> Option<Cuts> {
    if sim.fouls == Fouls::Nfl {
        return None;
    }
    let mut c = Cuts { year: super::fouls::season(year), from: [V2::default(); MAX_AGENTS], moving: 0, tried: 0 };
    for (i, a) in sim.agents.iter().enumerate().take(MAX_AGENTS) {
        c.from[i] = a.pos;
        if a.vel.len() > 0.5 {
            c.moving |= 1 << i;
        }
    }
    Some(c)
}

/// Blocker `b` reaches defender `d` on a run: whether he goes low, which
/// settles the block here. He goes by what he believes is legal; one he
/// misjudged is a foul (illegal block below the waist).
pub(super) fn cut(sim: &mut Sim, b: usize, d: usize) -> bool {
    let Some(c) = sim.cuts.as_ref() else { return false };
    let t = sim.t;
    if t - sim.agents[b].last_try < 0.3 || sim.agents[d].engaged.is_some() || sim.agents[b].side != 0 {
        return false;
    }
    let (ba, da) = (&sim.agents[b], &sim.agents[d]);
    let by = sim.mood.snap_y;
    let line = matches!(ba.label, "LT" | "LG" | "C" | "RG" | "RT" | "TE");
    // A lineman stays up on the man on the line in front of him: on the
    // ground he is no use there, his man is back up as soon as he is. He
    // goes low on the linebacker he has to catch.
    if line && (c.from[d].x - sim.los).abs() < 2.5 {
        return false;
    }
    let way = (ba.pos - da.pos).norm();
    let out = if ba.pos.y > mid() { 1.0 } else { -1.0 };
    let low = Low {
        line,
        from: (c.from[b].y - by).abs(),
        moving: (c.moving >> b) & 1 == 1,
        down_man: (c.from[d].x - sim.los).abs() < 2.0,
        lateral: (da.pos.y - by).abs(),
        depth: da.pos.x - sim.los,
        front: da.face.norm().dot(way),
        outward: (da.pos.y - ba.pos.y) * out > 0.0,
        t,
    };
    let year = c.year;
    let share = if line { CUT_LINE } else { CUT_EDGE };
    // He judges the angle and the spot on the move, better the more he
    // knows and the steadier he is.
    let sense = 0.5 * sim.agents[b].a(Attr::FootballIq) + 2.5 * sim.trait20(b, Attr::Discipline);
    let off = CUT_JUDGE * clamp(1.6 - 0.011 * sense, 0.4, 1.6);
    let (e1, e2) = (sim.rng.normal(0.0, off), sim.rng.normal(0.0, 3.0 * off));
    let believed = Low { front: low.front + e1, lateral: (low.lateral + e2).max(0.0), depth: low.depth + e2, ..low };
    let first = c.tried >> b & 1 == 0;
    if let Some(c) = sim.cuts.as_mut() {
        c.tried |= 1 << b;
    }
    if !first || !sim.rng.chance(share) || !low_block_ok(sim.fouls, year, &believed) {
        return false;
    }
    if !low_block_ok(sim.fouls, year, &low) && sim.rng.chance(CUT_FLAG) {
        let (player, at) = (sim.agents[b].id, sim.agents[d].pos.x);
        sim.notes.fouls.push(Foul { kind: FoulKind::BelowWaist, side: 0, player, at });
    }
    let (ba, da) = (&sim.agents[b], &sim.agents[d]);
    let quick = 0.5 * ba.a(Attr::Agility) + 0.5 * ba.a(Attr::BlockingInSpace);
    let light = 0.5 * da.a(Attr::Agility) + 0.25 * da.a(Attr::Flexibility) + 0.25 * da.a(Attr::PlayRecognition);
    // A man coming straight at him is easy to cut; one running across him
    // is by before he gets there.
    let rv = da.vel - ba.vel;
    let across = (rv.x * way.y - rv.y * way.x).abs();
    let lands = CUT_LANDS + CUT_POINT * (quick - light) - 0.25 * ramp(across, 3.0, 7.0);
    let r = (sim.rng.next(), sim.rng.next());
    sim.agents[b].last_try = t;
    sim.notes.cuts += 1;
    let down = sim.rng.chance(clamp(lands, 0.1, 0.9));
    sim.log_low_block(b, d, down);
    if down {
        sim.agents[d].down_until = t + CUT_DOWN.0 + CUT_DOWN.1 * r.0;
        sim.agents[d].vel = sim.agents[d].vel.scale(0.2);
        sim.notes.cut_down += 1;
    } else {
        // Over him or round him, but off his path.
        sim.agents[d].vel = sim.agents[d].vel.scale(0.6);
    }
    sim.block_checks(b, d);
    sim.agents[b].down_until = t + CUT_SELF.0 + CUT_SELF.1 * r.1;
    sim.agents[b].vel = V2::default();
    sim.agents[b].beat_by = Some(d);
    sim.agents[b].recover_at = sim.agents[b].down_until;
    true
}
