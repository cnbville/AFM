//! A season's film: what came out of every snap, summed up as the games are
//! played. It reads play records and stat lines and nothing else; who a man
//! is, beyond his id, never comes in.
//!
//! Every sum adds up game by game, so a season in progress can be read at
//! any time and saved as it stands. What the game's own book keeps (tackles,
//! routes, pressures allowed) stays there; this is only what every play has
//! and nobody wrote down.

use super::duels::{self, Dropback, Edge, Pair, Solved};
use super::formula::M;
use crate::game::stats::{GameStats, PlayRecord, PlayType, facet};
use crate::same::Same;
use crate::world::season::key_normal;
use std::collections::BTreeMap;

/// Two men who met in a game: side a's man, side b's man, how often, and the
/// sum of what came out.
pub type Meet = (u32, u32, u16, f32);

/// How far men stand apart on the odds scale, blockers and rushers: a man is
/// pulled to his level's middle by `1 / spread²`.
const PASS_SPREAD: [f64; 2] = [0.80, 0.70];
const RUN_SPREAD: [f64; 2] = [0.87, 1.10];
/// The pull in meetings: receivers and the men on them, carriers and
/// tacklers.
const MAN_WORTH: [f64; 2] = [9.8, 1.4];
const AFTER_WORTH: [f64; 2] = [44.0, 21.0];

/// The most a route counts as open, in yards.
const OPEN_AT_MOST: f32 = 8.0;
/// A man route left open, in yards as the ball comes out.
const LEFT_OPEN: f32 = 2.0;
/// The edges of the field goal distances a kicker is compared within.
const FIELD_GOAL_BINS: [f64; 9] = [22.0, 26.0, 30.0, 34.0, 38.0, 42.0, 46.0, 50.0, 54.0];
/// A kickoff shorter than this is a squib or an onside kick.
const FULL_KICKOFF: f64 = 45.0;

/// How far a hand-held watch misses one punt snap, in seconds (proposed, not
/// confirmed).
const STOPWATCH: f64 = 0.03;

/// How many features the season's own lines read.
const K: usize = 8;

/// A straight line on `K` features through a season's plays, kept as its
/// sums (the normal equations), so games add up.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Fit {
    xx: [[f64; K]; K],
    xy: [f64; K],
}

impl Fit {
    fn add(&mut self, x: &[f64; K], y: f64) {
        for i in 0..K {
            for j in 0..K {
                self.xx[i][j] += x[i] * x[j];
            }
            self.xy[i] += x[i] * y;
        }
    }

    fn merge(&mut self, o: &Fit) {
        for i in 0..K {
            for j in 0..K {
                self.xx[i][j] += o.xx[i][j];
            }
            self.xy[i] += o.xy[i];
        }
    }

    /// The line's weights: least squares by elimination, each feature on its
    /// own scale. A feature that never moved (a small world's first games)
    /// weighs nothing.
    fn solve(&self) -> [f64; K] {
        solve(self.xx, self.xy)
    }
}

/// Solves `a·x = b` for a symmetric `a` with pivoting; a feature the others
/// already explain weighs 0.
fn solve<const N: usize>(mut a: [[f64; N]; N], mut b: [f64; N]) -> [f64; N] {
    let scale: [f64; N] = std::array::from_fn(|i| if a[i][i] > 0.0 { a[i][i].sqrt() } else { 1.0 });
    for i in 0..N {
        for j in 0..N {
            a[i][j] /= scale[i] * scale[j];
        }
        b[i] /= scale[i];
    }
    let mut order: [usize; N] = std::array::from_fn(|i| i);
    let mut rank = N;
    for k in 0..N {
        let (pivot, size) =
            (k..N).map(|r| (r, a[order[r]][order[r]])).fold((k, 0.0), |m, x| if x.1 > m.1 { x } else { m });
        if size < 1e-10 {
            rank = k;
            break;
        }
        order.swap(k, pivot);
        let p = order[k];
        for r in k + 1..N {
            let q = order[r];
            let f = a[q][p] / a[p][p];
            for c in k..N {
                a[q][order[c]] -= f * a[p][order[c]];
            }
            b[q] -= f * b[p];
        }
    }
    let mut x = [0.0; N];
    for k in (0..rank).rev() {
        let p = order[k];
        let mut v = b[p];
        for c in k + 1..rank {
            v -= a[p][order[c]] * x[order[c]];
        }
        x[p] = v / a[p][p];
    }
    std::array::from_fn(|i| x[i] / scale[i])
}

/// What a passer's plays add up to.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Passer {
    /// Throws under 10 air yards, of 10 to 19 and of 20 and more: throws,
    /// completions, the sums of the features completions are expected from.
    depth: [(f64, f64, [f64; K]); 3],
    /// All throws: throws, seconds to the throw, the sums of the features
    /// that time is expected from.
    timing: (f64, f64, [f64; K]),
    air: f64,
    dropbacks: f64,
    pressured: f64,
    /// Sacks on pressured dropbacks.
    sacked: f64,
    scramble: f64,
}

/// What a defender's plays add up to beyond the book.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Defender {
    /// Routes in man coverage on him, and those he left open.
    routes: f64,
    open: f64,
    /// Catches he ended as the first tackler, and their yards after the
    /// catch.
    ended: f64,
    after_catch: f64,
    /// Run plays he was graded on, and the grades' sum.
    run_plays: f64,
    run_grade: f64,
}

/// What a kicker's kicks add up to.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Kicker {
    /// Full kickoffs and their hang time.
    kickoffs: f64,
    hang: f64,
    /// Field goals tried and made by distance.
    tries: [[f64; 2]; 10],
}

/// What a long snapper's snaps add up to.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Snapper {
    /// Punt snaps on the stopwatch, and their seconds.
    timed: f64,
    secs: f64,
    /// Every snap for a kick, and the bad ones.
    snaps: f64,
    bad: f64,
}

/// A game's film, or a season's so far.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Film {
    /// Blockers and the men they blocked on dropbacks and on runs (blocks
    /// won), receivers and the men on them (yards apart as the ball came
    /// out), carriers and the first man to tackle them (yards after
    /// contact).
    pass_blocks: Vec<Meet>,
    run_blocks: Vec<Meet>,
    man: Vec<Meet>,
    after: Vec<Meet>,
    passers: BTreeMap<u32, Passer>,
    /// Completions and time to throw, expected.
    throws: Fit,
    timing: Fit,
    /// Every dropback: the passer, whether he was pressured, and how many
    /// of `blocked` belong to it.
    dropbacks: Vec<(u32, bool, u8)>,
    /// Blockers and the rushers they blocked, dropback after dropback.
    blocked: Vec<(u32, u32)>,
    defenders: BTreeMap<u32, Defender>,
    kickers: BTreeMap<u32, Kicker>,
    /// Punter, yards to the goal line, distance, hang time.
    punts: Vec<(u32, f32, f32, f32)>,
    snappers: BTreeMap<u32, Snapper>,
}

/// The features completions are expected from: how far the throw went, how
/// open its target was, the pressure.
fn throw_features(p: &PlayRecord) -> [f64; K] {
    let air = finite(p.air_yards).clamp(-8.0, 45.0);
    let apart = finite(p.separation).clamp(0.0, 8.0);
    let hot = f64::from(u8::from(p.pressured));
    [1.0, air, air * air, (air - 20.0).max(0.0), apart, apart * apart, hot, apart * air]
}

/// The features the time to throw is expected from.
fn timing_features(p: &PlayRecord) -> [f64; K] {
    let air = finite(p.air_yards).clamp(-8.0, 45.0);
    let fake = f64::from(u8::from(p.play_action));
    let hot = f64::from(u8::from(p.pressured));
    [1.0, air, air * air, (air - 20.0).max(0.0), fake, fake * air, hot, f64::from(u8::from(p.blitz))]
}

fn finite(x: f64) -> f64 {
    if x.is_finite() { x } else { 0.0 }
}

fn add_all(to: &mut [f64; K], from: &[f64; K]) {
    for (a, b) in to.iter_mut().zip(from) {
        *a += b;
    }
}

/// A game's meetings, each pair of men once.
fn joined(mut v: Vec<(u32, u32, f32)>) -> Vec<Meet> {
    v.sort_by_key(|x| (x.0, x.1));
    let mut out: Vec<Meet> = Vec::new();
    for (a, b, y) in v {
        match out.last_mut() {
            Some(m) if (m.0, m.1) == (a, b) => {
                m.2 += 1;
                m.3 += y;
            }
            _ => out.push((a, b, 1, y)),
        }
    }
    out
}

impl Film {
    /// One game's film. A play wiped out by a penalty never counts.
    pub fn of(game: &GameStats) -> Film {
        let mut f = Film::default();
        let (mut pass, mut run, mut man, mut after) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for p in game.plays.iter().filter(|p| !p.nullified) {
            for &(blocker, defender, pass_block, won, ..) in &p.blocks {
                let list = if pass_block { &mut pass } else { &mut run };
                list.push((blocker, defender, f32::from(u8::from(won))));
            }
            for r in &p.man_routes {
                man.push((r.receiver, r.man, r.apart.min(OPEN_AT_MOST)));
                let d = f.defenders.entry(r.man).or_default();
                d.routes += 1.0;
                d.open += f64::from(u8::from(r.apart >= LEFT_OPEN));
            }
            if p.kind == PlayType::Run
                && let (Some(carrier), Some(&first)) = (p.carrier, p.tacklers.first())
            {
                after.push((carrier, first, finite(p.yards - p.before_contact).clamp(-3.0, 30.0) as f32));
            }
            if p.kind == PlayType::Pass
                && p.complete
                && let Some(&first) = p.tacklers.first()
            {
                let d = f.defenders.entry(first).or_default();
                d.ended += 1.0;
                d.after_catch += finite(p.yac).clamp(0.0, 20.0);
            }
            f.pass_play(p);
            f.kick(p);
            f.snap(p);
        }
        f.pass_blocks = joined(pass);
        f.run_blocks = joined(run);
        f.man = joined(man);
        f.after = joined(after);
        for (&id, line) in game.players.iter().flatten() {
            if let Some(x) = &line.facets
                && x[facet::RUN_DEF * 2 + 1] > 0.0
            {
                let d = f.defenders.entry(id).or_default();
                d.run_grade += f64::from(x[facet::RUN_DEF * 2]);
                d.run_plays += f64::from(x[facet::RUN_DEF * 2 + 1]);
            }
        }
        f
    }

    fn pass_play(&mut self, p: &PlayRecord) {
        let Some(passer) = p.passer.filter(|_| matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble))
        else {
            return;
        };
        let q = self.passers.entry(passer).or_default();
        q.dropbacks += 1.0;
        if p.pressured {
            q.pressured += 1.0;
            q.sacked += f64::from(u8::from(p.kind == PlayType::Sack));
        }
        if p.kind == PlayType::Scramble {
            q.scramble += finite(p.yards).clamp(-3.0, 20.0);
        }
        if p.kind == PlayType::Pass && p.target.is_some() && !p.throw_away {
            let done = f64::from(u8::from(p.complete));
            let x = throw_features(p);
            let band = match x[1] {
                a if a < 10.0 => 0,
                a if a < 20.0 => 1,
                _ => 2,
            };
            let d = &mut q.depth[band];
            d.0 += 1.0;
            d.1 += done;
            add_all(&mut d.2, &x);
            self.throws.add(&x, done);
            let x = timing_features(p);
            let secs = finite(p.time_to_throw).clamp(0.0, 8.0);
            q.timing.0 += 1.0;
            q.timing.1 += secs;
            add_all(&mut q.timing.2, &x);
            self.timing.add(&x, secs);
            q.air += finite(p.air_yards);
        }
        let from = self.blocked.len();
        self.blocked.extend(p.blocks.iter().filter(|b| b.2).map(|b| (b.0, b.1)).take(255));
        self.dropbacks.push((passer, p.pressured, (self.blocked.len() - from) as u8));
    }

    fn kick(&mut self, p: &PlayRecord) {
        let Some(id) = p.kicker else { return };
        match p.kind {
            PlayType::Kickoff if p.kick_distance >= FULL_KICKOFF => {
                let k = self.kickers.entry(id).or_default();
                k.kickoffs += 1.0;
                k.hang += f64::from(p.hang);
            }
            PlayType::FieldGoal => {
                let bin = FIELD_GOAL_BINS.partition_point(|&e| p.kick_distance >= e);
                let t = &mut self.kickers.entry(id).or_default().tries[bin];
                t[0] += 1.0;
                t[1] += f64::from(u8::from(p.kick_good));
            }
            PlayType::Punt if !p.blocked && p.kick_distance > 5.0 => {
                self.punts.push((id, p.yardline_100 as f32, p.kick_distance as f32, p.hang));
            }
            _ => {}
        }
    }

    /// A snap for a punt, a field goal or a try, timed by hand on a punt:
    /// the watch misses by `STOPWATCH`, drawn from the play itself.
    fn snap(&mut self, p: &PlayRecord) {
        let Some(id) = p.snapper else { return };
        let s = self.snappers.entry(id).or_default();
        s.snaps += 1.0;
        s.bad += f64::from(u8::from(p.bad_snap));
        if p.snap_time > 0.0 && !p.bad_snap {
            let play = u64::from(p.n) ^ u64::from(p.hang.same_bits()) << 20 ^ p.kick_distance.same_bits();
            s.timed += 1.0;
            s.secs += f64::from(p.snap_time) + STOPWATCH * key_normal(play, u64::from(id));
        }
    }

    /// The next game added.
    pub fn add(&mut self, o: Film) {
        self.pass_blocks.extend(o.pass_blocks);
        self.run_blocks.extend(o.run_blocks);
        self.man.extend(o.man);
        self.after.extend(o.after);
        for (id, x) in o.passers {
            let q = self.passers.entry(id).or_default();
            for (a, b) in q.depth.iter_mut().zip(&x.depth) {
                a.0 += b.0;
                a.1 += b.1;
                add_all(&mut a.2, &b.2);
            }
            q.timing.0 += x.timing.0;
            q.timing.1 += x.timing.1;
            add_all(&mut q.timing.2, &x.timing.2);
            q.air += x.air;
            q.dropbacks += x.dropbacks;
            q.pressured += x.pressured;
            q.sacked += x.sacked;
            q.scramble += x.scramble;
        }
        self.throws.merge(&o.throws);
        self.timing.merge(&o.timing);
        self.dropbacks.extend(o.dropbacks);
        self.blocked.extend(o.blocked);
        for (id, x) in o.defenders {
            let d = self.defenders.entry(id).or_default();
            d.routes += x.routes;
            d.open += x.open;
            d.ended += x.ended;
            d.after_catch += x.after_catch;
            d.run_plays += x.run_plays;
            d.run_grade += x.run_grade;
        }
        for (id, x) in o.kickers {
            let k = self.kickers.entry(id).or_default();
            k.kickoffs += x.kickoffs;
            k.hang += x.hang;
            for (a, b) in k.tries.iter_mut().zip(&x.tries) {
                a[0] += b[0];
                a[1] += b[1];
            }
        }
        self.punts.extend(o.punts);
        for (id, x) in o.snappers {
            let s = self.snappers.entry(id).or_default();
            s.timed += x.timed;
            s.secs += x.secs;
            s.snaps += x.snaps;
            s.bad += x.bad;
        }
    }

    /// Whether no game has been filmed.
    pub fn is_empty(&self) -> bool {
        self.dropbacks.is_empty() && self.run_blocks.is_empty() && self.kickers.is_empty()
    }

    /// How many dropbacks were filmed.
    pub(super) fn dropbacks(&self) -> usize {
        self.dropbacks.len()
    }

    /// Every measure the film alone gives: each man's rate, good is up, the
    /// typical man's still in it, and his chances. `level` a man's level (0
    /// the FBS, 1 the FCS, 2 below), by his id.
    pub fn rates(&self, level: &(dyn Fn(u32) -> u8 + Sync)) -> Rates {
        let mut out = Rates::default();
        let ((pass, run), (man, after)) = rayon::join(
            || {
                rayon::join(
                    || solved(&self.pass_blocks, level, |p, a, b| duels::blocks(p, PASS_SPREAD, a, b, duels::CLOSE)),
                    || solved(&self.run_blocks, level, |p, a, b| duels::blocks(p, RUN_SPREAD, a, b, duels::CLOSE)),
                )
            },
            || {
                rayon::join(
                    || solved(&self.man, level, |p, a, b| duels::yards(p, MAN_WORTH, a, b, duels::CLOSE)),
                    || solved(&self.after, level, |p, a, b| duels::yards(p, AFTER_WORTH, a, b, duels::CLOSE)),
                )
            },
        );
        let pull = |s: [f64; 2]| s.map(|x| 1.0 / (x * x));
        for (kind, m, worth) in [
            (&pass, [Some(M::PassBlock), Some(M::PassRush)], pull(PASS_SPREAD)),
            (&run, [Some(M::RunBlock), Some(M::RunDefense)], pull(RUN_SPREAD)),
            (&man, [Some(M::ManOpen), None], MAN_WORTH),
            (&after, [Some(M::AfterContact), Some(M::TackleSaved)], AFTER_WORTH),
        ] {
            for ((ids, edges), (m, worth)) in
                [(&kind.a, &kind.solved.a), (&kind.b, &kind.solved.b)].into_iter().zip(m.into_iter().zip(worth))
            {
                let Some(m) = m else { continue };
                for (&id, e) in ids.iter().zip(edges) {
                    out.put(id, m, duels::rate(e, worth), e.known);
                }
            }
        }
        self.passer_rates(&pass, &mut out);
        // Run blocks beaten, by the man they were on.
        let mut beaten: BTreeMap<u32, [f64; 2]> = BTreeMap::new();
        for &(_, d, n, won) in &self.run_blocks {
            let t = beaten.entry(d).or_default();
            t[0] += f64::from(n) - f64::from(won);
            t[1] += f64::from(n);
        }
        for (id, [y, n]) in beaten {
            out.put(id, M::RunBlockBeaten, y / n, n);
        }
        for (&id, d) in &self.defenders {
            out.put(id, M::ManClosed, -d.open / d.routes, d.routes);
            out.put(id, M::CatchStopped, -d.after_catch / d.ended, d.ended);
            out.put(id, M::RunGrade, d.run_grade / d.run_plays, d.run_plays);
        }
        self.kick_rates(&mut out);
        out
    }

    fn passer_rates(&self, pass: &Duel, out: &mut Rates) {
        let (throws, timing) = (self.throws.solve(), self.timing.solve());
        let dot = |a: &[f64; K], b: &[f64; K]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        for (&id, q) in &self.passers {
            for ((n, done, x), m) in q.depth.iter().zip([M::CpShort, M::CpMiddle, M::CpDeep]) {
                out.put(id, m, (done - dot(x, &throws)) / n, *n);
            }
            let (n, secs, x) = &q.timing;
            out.put(id, M::QuickThrow, -(secs - dot(x, &timing)) / n, *n);
            out.put(id, M::AirYards, q.air / n, *n);
            out.put(id, M::SackSaved, -q.sacked / q.pressured, q.pressured);
            out.put(id, M::ScrambleYards, q.scramble / q.dropbacks, q.dropbacks);
        }
        // His own pressures: what each dropback's blocks say should have
        // come free, against his best blocker on each rusher.
        let edge = |ids: &[u32], edges: &[Edge], id: u32| ids.binary_search(&id).map_or(0.0, |k| edges[k].edge);
        let ids: Vec<u32> = self.passers.keys().copied().collect();
        let mut at = 0;
        let mut drops = Vec::with_capacity(self.dropbacks.len());
        let mut best: Vec<(u32, f64)> = Vec::new();
        for &(passer, pressured, n) in &self.dropbacks {
            best.clear();
            for &(blocker, rusher) in &self.blocked[at..at + n as usize] {
                let e = edge(&pass.a, &pass.solved.a, blocker);
                match best.iter_mut().find(|x| x.0 == rusher) {
                    Some(x) => x.1 = x.1.max(e),
                    None => best.push((rusher, e)),
                }
            }
            at += n as usize;
            let free =
                best.iter().map(|&(r, b)| duels::comes_free(pass.solved.m, b, edge(&pass.b, &pass.solved.b, r))).sum();
            let passer = ids.binary_search(&passer).expect("a passer with dropbacks") as u32;
            drops.push(Dropback { passer, pressured, free });
        }
        let (_, own) = duels::own_pressures(&drops, ids.len());
        for (&id, [x, n]) in ids.iter().zip(own) {
            out.put(id, M::OwnPressure, x, n);
        }
    }

    fn kick_rates(&self, out: &mut Rates) {
        for (&id, s) in &self.snappers {
            out.put(id, M::SnapSpeed, -s.secs / s.timed, s.timed);
            out.put(id, M::SnapsOff, -s.bad / s.snaps, s.snaps);
        }
        // Field goals at each distance; too few tries there (20) read as
        // everything from that distance out, and at most from 50 yards out.
        let mut all = [[0.0; 2]; 10];
        for k in self.kickers.values() {
            for (a, b) in all.iter_mut().zip(&k.tries) {
                a[0] += b[0];
                a[1] += b[1];
            }
        }
        let expected: [f64; 10] = std::array::from_fn(|i| {
            if all[i][0] > 20.0 {
                return all[i][1] / all[i][0];
            }
            let (n, y) = all[i.min(8)..].iter().fold((0.0, 0.0), |t, x| (t.0 + x[0], t.1 + x[1]));
            if n > 0.0 { y / n } else { 0.0 }
        });
        for (&id, k) in &self.kickers {
            out.put(id, M::KickoffHang, k.hang / k.kickoffs, k.kickoffs);
            let n: f64 = k.tries.iter().map(|t| t[0]).sum();
            let over: f64 = k.tries.iter().zip(&expected).map(|(t, e)| t[1] - t[0] * e).sum();
            out.put(id, M::FieldGoals, over / n, n);
        }
        // Punts against what the spot allows.
        let x = |yl: f64| [1.0, yl.min(55.0), (yl - 55.0).max(0.0), (yl - 70.0).max(0.0)];
        let (mut xx, mut dist, mut hang) = ([[0.0; 4]; 4], [0.0; 4], [0.0; 4]);
        for &(_, yl, d, h) in &self.punts {
            let v = x(f64::from(yl));
            for i in 0..4 {
                for j in 0..4 {
                    xx[i][j] += v[i] * v[j];
                }
                dist[i] += v[i] * f64::from(d);
                hang[i] += v[i] * f64::from(h);
            }
        }
        let (dist, hang) = (solve(xx, dist), solve(xx, hang));
        let mut men: BTreeMap<u32, [f64; 5]> = BTreeMap::new();
        for &(id, yl, d, h) in &self.punts {
            let v = x(f64::from(yl));
            let at = |b: &[f64; 4]| v.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
            let over = f64::from(d) - at(&dist);
            let t = men.entry(id).or_default();
            t[0] += 1.0;
            t[1] += over;
            t[2] += f64::from(h) - at(&hang);
            if yl >= 65.0 {
                t[3] += 1.0;
                t[4] += over.abs();
            }
        }
        for (id, [n, d, h, far, off]) in men {
            out.put(id, M::PuntDistance, d / n, n);
            out.put(id, M::PuntHang, h / n, n);
            out.put(id, M::PuntPlaced, -off / far, far);
        }
    }
}

/// One kind of duels solved, with the men of each side in the order of
/// their ids.
struct Duel {
    a: Vec<u32>,
    b: Vec<u32>,
    solved: Solved,
}

fn solved(meets: &[Meet], level: &(dyn Fn(u32) -> u8 + Sync), how: impl Fn(&[Pair], &[u8], &[u8]) -> Solved) -> Duel {
    let side = |f: &dyn Fn(&Meet) -> u32| {
        let mut v: Vec<u32> = meets.iter().map(f).collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    let (a, b) = (side(&|m| m.0), side(&|m| m.1));
    // Two men who met in more than one game are one pair.
    let mut rows: Vec<&Meet> = meets.iter().collect();
    rows.sort_by_key(|m| (m.0, m.1));
    let mut pairs: Vec<Pair> = Vec::with_capacity(rows.len());
    for &&(x, y, n, sum) in &rows {
        let row = |ids: &[u32], id: u32| ids.binary_search(&id).expect("a man of this side") as u32;
        let p = Pair { a: row(&a, x), b: row(&b, y), n: f64::from(n), sum: f64::from(sum) };
        match pairs.last_mut() {
            Some(q) if (q.a, q.b) == (p.a, p.b) => {
                q.n += p.n;
                q.sum += p.sum;
            }
            _ => pairs.push(p),
        }
    }
    let levels = |ids: &[u32]| -> Vec<u8> { ids.iter().map(|&id| level(id).min(2)).collect() };
    let s = how(&pairs, &levels(&a), &levels(&b));
    Duel { a, b, solved: s }
}

/// Every man's rates from the film, by his id and the measure.
#[derive(Clone, Debug, Default)]
pub struct Rates(BTreeMap<(u32, M), [f64; 2]>);

impl Rates {
    /// A rate with its chances; one without chances is none.
    fn put(&mut self, id: u32, m: M, rate: f64, n: f64) {
        debug_assert!(n == 0.0 || (n > 0.0 && rate.is_finite()), "{}: {rate} on {n}", m.name());
        if n > 0.0 && rate.is_finite() {
            self.0.insert((id, m), [rate, n]);
        }
    }

    /// Everything the film says about a man.
    pub fn of(&self, id: u32) -> impl Iterator<Item = (M, [f64; 2])> + '_ {
        let all = (id, M::ALL[0])..=(id, M::ALL[M::ALL.len() - 1]);
        self.0.range(all).map(|(k, v)| (k.1, *v))
    }
}
