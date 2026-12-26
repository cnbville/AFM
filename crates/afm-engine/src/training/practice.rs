//! Practice as battles (topic 8, choice 3): the week's team periods run as
//! snaps on the match engine, the offense against its own defense, ones
//! against ones, twos against twos and the young players in their own
//! period. Every snap is graded as a game snap is, and the grades are what
//! the staff see: a player who wins in practice climbs the depth chart a
//! little (`impression`), one who loses slides. Your team runs every snap
//! its plan gives; every college team and every NFL team runs a sample of
//! its week (the same plan shape, fewer snaps), so the AI's depth charts
//! move with practice too. High school AI staffs set their depth by their
//! read of the ratings (decided in the final build).

use super::plan::{Kind, Period, Tempo, Week, Who};
use super::rules::Block;
use super::seat::{DayLine, DayLog, FamilyReps, PeriodLog, PlannedWeek, SeatTeam, WeekLog};
use super::work::Role;
use crate::game::GameTeam;
use crate::game::flow::{PracticeSnap, practice_film, practice_snaps};
use crate::game::playbook::Family;
use crate::game::scrimmage::Drill;
use crate::game::sim::Frame;
use crate::game::stats::{GameStats, PlayRecord, PlayType};
use crate::player::Level;
use crate::rng::{Rng, clamp};
use crate::world::World;
use rayon::prelude::*;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

/// One entry of the week's live team snaps: (kind, who, situation, snaps).
pub type TeamSnaps = (Kind, Who, u8, f32);

/// The week's live team snaps: (kind, who, situation, snaps). Walkthrough
/// tempo is mental work, not a rep against a defense.
pub fn team_snaps(wk: &Week) -> Vec<TeamSnaps> {
    snaps_by_day(wk).0
}

/// The week's live team snaps as `team_snaps` gives them, with each entry's
/// snaps day by day (Monday first): what each practice put in.
pub fn snaps_by_day(wk: &Week) -> (Vec<TeamSnaps>, Vec<[f32; 7]>) {
    let (snaps, by_period) = snaps_by_period(wk);
    let by_day = by_period
        .iter()
        .map(|v| {
            let mut days = [0.0; 7];
            for x in v {
                days[x.day as usize] += x.snaps;
            }
            days
        })
        .collect();
    (snaps, by_day)
}

/// The live team snaps one period puts in at its tempo; none for drill
/// work and walkthrough tempo.
pub fn period_snaps(p: &Period) -> f32 {
    if p.tempo == Tempo::Walk {
        0.0
    } else if p.kind.offense_against_defense() {
        p.min as f32 * p.kind.snaps_per_min() as f32 * if p.tempo == Tempo::Fast { 1.25 } else { 1.0 }
    } else if p.kind == Kind::Young {
        p.min as f32 * p.kind.snaps_per_min() as f32
    } else {
        0.0
    }
}

/// One period's share of an entry of the week's snaps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    /// Days after the week's Monday, and the period's place in that day.
    pub day: u8,
    pub period: u8,
    pub snaps: f32,
}

/// The week's live team snaps with the periods each entry's snaps came
/// from, day by day.
pub fn snaps_by_period(wk: &Week) -> (Vec<TeamSnaps>, Vec<Vec<Share>>) {
    let mut out: Vec<TeamSnaps> = Vec::new();
    let mut from: Vec<Vec<Share>> = Vec::new();
    let mut add = |key: (Kind, Who, u8), x: Share| {
        // The young players' periods are one entry, whoever is named.
        let at = out.iter().position(|e| e.0 == key.0 && (key.0 == Kind::Young || e.1 == key.1 && e.2 == key.2));
        match at {
            Some(j) => {
                out[j].3 += x.snaps;
                from[j].push(x);
            }
            None => {
                out.push((key.0, key.1, key.2, x.snaps));
                from.push(vec![x]);
            }
        }
    };
    for (day, d) in wk.days.iter().enumerate() {
        let share = |i: usize, p: &Period| Share { day: day as u8, period: i as u8, snaps: period_snaps(p) };
        for (i, p) in d.periods.iter().enumerate() {
            if !p.kind.offense_against_defense() || p.tempo == Tempo::Walk {
                continue;
            }
            let what = if p.kind == Kind::Situations || p.kind == Kind::Team { p.what } else { 0 };
            add((p.kind, p.who, what), share(i, p));
        }
        // The young players' period runs as twos against twos.
        for (i, p) in d.periods.iter().enumerate().filter(|(_, p)| p.kind == Kind::Young && p.tempo != Tempo::Walk) {
            add((Kind::Young, Who::Young, 0), share(i, p));
        }
    }
    (out, from)
}

/// All the week's live team snaps.
pub fn total(snaps: &[(Kind, Who, u8, f32)]) -> f32 {
    snaps.iter().map(|x| x.3).sum()
}

/// The situations a period's snaps come from: (down, to go, yards from the
/// goal line, seconds left in the half).
fn spots(kind: Kind, what: u8) -> &'static [(u8, f64, f64, f64)] {
    const BASE: [(u8, f64, f64, f64); 8] = [
        (1, 10.0, 65.0, 900.0),
        (1, 10.0, 50.0, 900.0),
        (2, 7.0, 55.0, 900.0),
        (2, 3.0, 45.0, 900.0),
        (3, 4.0, 40.0, 900.0),
        (3, 8.0, 60.0, 900.0),
        (1, 10.0, 35.0, 900.0),
        (2, 10.0, 70.0, 900.0),
    ];
    const THIRD: [(u8, f64, f64, f64); 5] = [
        (3, 2.0, 50.0, 900.0),
        (3, 4.0, 45.0, 900.0),
        (3, 6.0, 55.0, 900.0),
        (3, 8.0, 60.0, 900.0),
        (3, 11.0, 65.0, 900.0),
    ];
    const RED: [(u8, f64, f64, f64); 5] = [
        (1, 10.0, 18.0, 900.0),
        (2, 7.0, 13.0, 900.0),
        (3, 5.0, 9.0, 900.0),
        (1, 10.0, 12.0, 900.0),
        (2, 4.0, 6.0, 900.0),
    ];
    const TWO_MIN: [(u8, f64, f64, f64); 4] =
        [(1, 10.0, 75.0, 110.0), (2, 10.0, 62.0, 90.0), (1, 10.0, 48.0, 60.0), (3, 6.0, 40.0, 35.0)];
    const GOAL: [(u8, f64, f64, f64); 4] =
        [(1, 3.0, 3.0, 900.0), (2, 2.0, 2.0, 900.0), (3, 1.0, 1.0, 900.0), (4, 1.0, 1.0, 900.0)];
    const BACKED: [(u8, f64, f64, f64); 3] = [(1, 10.0, 97.0, 900.0), (2, 8.0, 95.0, 900.0), (3, 6.0, 94.0, 900.0)];
    const FOUR: [(u8, f64, f64, f64); 3] = [(1, 10.0, 60.0, 240.0), (2, 6.0, 54.0, 200.0), (3, 2.0, 48.0, 160.0)];
    const INSIDE: [(u8, f64, f64, f64); 3] = [(1, 10.0, 60.0, 900.0), (2, 6.0, 55.0, 900.0), (3, 2.0, 50.0, 900.0)];
    const SEVENS: [(u8, f64, f64, f64); 5] = [
        (1, 10.0, 60.0, 900.0),
        (2, 8.0, 55.0, 900.0),
        (3, 6.0, 50.0, 900.0),
        (3, 9.0, 60.0, 900.0),
        (1, 10.0, 22.0, 900.0),
    ];
    const RUSH: [(u8, f64, f64, f64); 2] = [(3, 8.0, 60.0, 900.0), (2, 10.0, 60.0, 900.0)];
    match (kind, what) {
        (Kind::InsideRun, _) => &INSIDE,
        (Kind::SevenOnSeven, _) => &SEVENS,
        (Kind::OneOnOnes, _) => &RUSH,
        (_, 1) => &THIRD,
        (_, 2) => &RED,
        (_, 3) => &TWO_MIN,
        (_, 4) => &GOAL,
        (_, 5) => &BACKED,
        (_, 6) => &FOUR,
        _ => &BASE,
    }
}

/// Who is on the field for a group of snaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Unit {
    Ones,
    Twos,
    Young,
}

/// Who has the ball and who defends: a unit against itself, or the men who
/// dress against the scout team (`across::scouts`).
type Pair = [Unit; 2];

/// How a pair is kept beside its plays: 0 the ones, 1 the twos, 2 the young
/// players, then the ones' offense and defense against the scout team and
/// the twos'.
fn pair_code([off, def]: Pair) -> u8 {
    match (off, def) {
        (Unit::Ones, Unit::Young) => 3,
        (Unit::Young, Unit::Ones) => 4,
        (Unit::Twos, Unit::Young) => 5,
        (Unit::Young, Unit::Twos) => 6,
        _ => off as u8,
    }
}

/// Whether a kept play was a rep against the scout team.
fn against_scouts(code: u8) -> bool {
    code > 2
}

/// A pair's snaps, each with the entry of the week's snaps it came from.
type UnitSnaps = (Pair, Vec<PracticeSnap>, Vec<u16>);

/// The snaps for each unit, `cap` in all, spread by the week's periods,
/// each with the entry of `snaps` it came from. In an open career the
/// periods on the opponent's looks are run against the scout team, and on
/// the downs of a usual drive.
fn plan_snaps(snaps: &[TeamSnaps], cap: usize, open: bool, seed: u64) -> Vec<UnitSnaps> {
    let all = total(snaps);
    if all <= 0.0 || cap == 0 {
        return Vec::new();
    }
    let scale = (cap as f32 / all).min(1.0);
    let mut rng = Rng::new(seed as u32 ^ 0xBA77);
    let mut out: Vec<UnitSnaps> = Vec::new();
    for (j, &(kind, who, what, n)) in snaps.iter().enumerate() {
        let n = (n * scale).round() as usize;
        // Ones and twos split a period everyone works: about three of
        // every five reps go to the ones (proposed, not confirmed).
        use Unit::{Ones, Twos, Young};
        let split: &[(Pair, f64)] = match who {
            // The offense and the defense each meet their own scouts.
            _ if open && super::across::scouts(kind, who, what) => {
                &[([Ones, Young], 0.4), ([Young, Ones], 0.4), ([Twos, Young], 0.1), ([Young, Twos], 0.1)]
            }
            Who::All => &[([Ones, Ones], 0.6), ([Twos, Twos], 0.4)],
            Who::Ones => &[([Ones, Ones], 0.8), ([Twos, Twos], 0.2)],
            Who::Young => &[([Young, Young], 1.0)],
        };
        let run = match kind {
            Kind::InsideRun => Some(true),
            Kind::SevenOnSeven | Kind::OneOnOnes => Some(false),
            _ => None,
        };
        // A team period past base installs the week's plan: it is not one of
        // the situations of the same number.
        let table = spots(kind, if open && kind == Kind::Team { 0 } else { what });
        for &(unit, share) in split {
            let k = (n as f64 * share).round() as usize;
            if k == 0 {
                continue;
            }
            // A 7-on-7 runs with no line; a one-on-one period runs its two
            // stations side by side, a pass rush and a receiver's rep in
            // turn.
            let list: Vec<PracticeSnap> = (0..k)
                .map(|i| {
                    let &(down, togo, yl, half) = rng.pick(table);
                    let drill = match kind {
                        Kind::SevenOnSeven => Drill::Seven,
                        Kind::OneOnOnes if i % 2 == 0 => Drill::PassRush,
                        Kind::OneOnOnes => Drill::Routes,
                        _ => Drill::Team,
                    };
                    PracticeSnap { down, togo, yardline_100: yl, half_left: half, run, drill }
                })
                .collect();
            let tags = vec![j as u16; list.len()];
            match out.iter_mut().find(|x| x.0 == unit) {
                Some(x) => {
                    x.1.extend(list);
                    x.2.extend(tags);
                }
                None => out.push((unit, list, tags)),
            }
        }
    }
    out
}

/// What a week of battles gave: per player the engine's per-play grade sum
/// and plays graded, and the plays (for your team's one-on-one read).
#[derive(Default)]
pub struct Battles {
    pub lines: HashMap<u32, (f64, u32)>,
    pub plays: Vec<PlayRecord>,
    /// Beside each kept play: its unit (`pair_code`: 0 ones, 1 twos, 2
    /// young, more against the scout team) and the entry of the week's
    /// snaps it came from (`snaps_by_day`).
    pub tags: Vec<(u8, u16)>,
    pub snaps: u32,
    /// Growth from results, item 16 (behind its switch): each man's
    /// practice evidence, at `PRACTICE_RESULTS` of a game snap, a sampled
    /// snap standing for the week's snaps it samples.
    pub results: HashMap<u32, crate::results::Man>,
}

/// A practice snap's weight against a game snap (item 16: Cain's yes to
/// practice counting, 2026-11-08; the size proposed, not confirmed). A
/// starter's practice gives about six (FBS) to nine (NFL) times his
/// games' trials, so at a quarter his practice outweighed his games
/// (about 1.6 and 2.1 times) and big and rough seasons came two and a
/// half to three times as often (seed 80). A twentieth held on seeds 84-86,
/// but on the code after minor bug 283's refit (more reads on) and minor
/// bug 348's fix it lifted NFL starters' named big games 6.4 and 3.5
/// points over games alone (seeds 88 and 89). At a fortieth his practice
/// is 14% of an FBS starter's season of evidence and 18% of an NFL
/// starter's, and starters' named big games stay within 1 to 3 points of
/// games alone (seeds 89 and 90).
pub const PRACTICE_RESULTS: f64 = 0.025;
/// How much of a game snap a practice snap counts in what a man does
/// (`jobs::Log`, open careers): a starter's week of team snaps comes to a
/// little under his game (proposed, not confirmed).
pub const PRACTICE_JOBS: f64 = 0.25;

/// The men who practise with a unit: the ones are the team as it dresses,
/// the twos leave the starters out and the young players the backups too.
/// None when too few are left to field both sides.
fn unit_side<'a>(
    team: &'a GameTeam,
    unit: Unit,
    starters: &HashSet<u32>,
    backups: &HashSet<u32>,
) -> Option<Cow<'a, GameTeam>> {
    if unit == Unit::Ones {
        return Some(Cow::Borrowed(team));
    }
    let mut t = team.clone();
    let out_set: HashSet<u32> = if unit == Unit::Twos || team.players.len() < 70 {
        starters.clone()
    } else {
        starters.union(backups).copied().collect()
    };
    // Specialists stay: someone has to snap and hold.
    t.players.retain(|p| !out_set.contains(&p.id) || p.position.is_specialist());
    if t.players.len() < 24 {
        return None;
    }
    t.order.clear();
    Some(Cow::Owned(t))
}

fn unit_seed(seed: u64, pair: Pair) -> u64 {
    seed ^ u64::from(pair_code(pair)) << 40
}

/// Both sides of a pair (the second None when a unit works against itself),
/// or None when too few are left to field one. A roster too small for a
/// scout team gives its looks with the men it has.
fn pair_sides<'a>(
    team: &'a GameTeam,
    pair: Pair,
    starters: &HashSet<u32>,
    backups: &HashSet<u32>,
) -> Option<(Cow<'a, GameTeam>, Option<Cow<'a, GameTeam>>)> {
    let side = |u| unit_side(team, u, starters, backups);
    if against_scouts(pair_code(pair)) {
        let [off, def] = pair.map(|u| side(u).unwrap_or(Cow::Borrowed(team)));
        return Some((off, Some(def)));
    }
    Some((side(pair[0])?, None))
}

/// Everything that decided a week of your team's charted snaps, kept so a
/// period can be watched (training topic 8): the team as it practised, who
/// was in each unit and the seed. The week's plan is in its log.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PracticeFilm {
    /// The seat's level and team when it practised.
    pub cal: crate::calendar::Level,
    pub of: usize,
    pub team: GameTeam,
    pub level: Level,
    pub starters: Vec<u32>,
    pub backups: Vec<u32>,
    pub seed: u64,
    /// Whether the scout team gave the opponent's looks (an open career).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open: bool,
}

/// A week's charted snaps played again: every play in the order it ran,
/// with its unit (`pair_code`) and its frames.
#[derive(Default)]
pub struct Reel {
    pub plays: Vec<PlayRecord>,
    pub units: Vec<u8>,
    pub frames: Vec<Option<Vec<Frame>>>,
}

impl PracticeFilm {
    /// Packed small for keeping, as a game is (`ReplaySetup::pack`).
    pub fn pack(&self) -> Vec<u8> {
        let raw = rmp_serde::to_vec_named(self).unwrap_or_default();
        zstd::encode_all(&raw[..], 9).unwrap_or_default()
    }

    pub fn unpack(packed: &[u8]) -> Option<PracticeFilm> {
        let raw = zstd::decode_all(packed).ok()?;
        rmp_serde::from_slice(&raw).ok()
    }

    /// The week's charted snaps again, each with its frames when `record`
    /// is on: the same units, situations and seeds as `run`, so the same
    /// plays.
    pub fn play(&self, wk: &Week, record: bool) -> Reel {
        let starters: HashSet<u32> = self.starters.iter().copied().collect();
        let backups: HashSet<u32> = self.backups.iter().copied().collect();
        let mut out = Reel::default();
        for (pair, list, _) in plan_snaps(&team_snaps(wk), SEAT_CAP, self.open, self.seed) {
            let Some((off, def)) = pair_sides(&self.team, pair, &starters, &backups) else { continue };
            let def = def.as_ref().unwrap_or(&off);
            let (stats, frames) = practice_film(&off, def, self.level, &list, unit_seed(self.seed, pair), record);
            out.units.extend(std::iter::repeat_n(pair_code(pair), stats.plays.len()));
            out.plays.extend(stats.plays);
            out.frames.extend(frames);
        }
        out
    }
}

/// The most team snaps your staff charts in a week.
pub const SEAT_CAP: usize = 150;

/// Runs a week's battles for a team. `starters` and `backups` are player
/// ids by their role this week, `open` an open career's scout team.
#[allow(clippy::too_many_arguments)]
pub fn run(
    team: &GameTeam,
    level: Level,
    snaps: &[(Kind, Who, u8, f32)],
    cap: usize,
    starters: &HashSet<u32>,
    backups: &HashSet<u32>,
    keep_plays: bool,
    results: bool,
    open: bool,
    seed: u64,
) -> Battles {
    let mut out = Battles::default();
    // A sampled snap stands for the week's snaps it samples.
    let stand = if cap == 0 { 1.0 } else { (total(snaps) as f64 / cap as f64).max(1.0) };
    for (pair, list, tags) in plan_snaps(snaps, cap, open, seed) {
        let Some((off, def)) = pair_sides(team, pair, starters, backups) else { continue };
        let def = def.as_ref().unwrap_or(&off);
        let code = pair_code(pair);
        let stats = practice_snaps(&off, def, level, &list, unit_seed(seed, pair));
        // The offense and the defense meet their scouts on two fields at
        // once, so each works every snap of the period.
        let stand = if against_scouts(code) { 2.0 * stand } else { stand };
        if results {
            // The team against itself: the defense he faces is his own
            // team's (item 5 in practice).
            let w = (PRACTICE_RESULTS * stand) as f32;
            for (id, m) in crate::results::evidence(level, &stats, [&off, def], false) {
                let e = out.results.entry(id).or_default();
                e.practice = true;
                e.opp = m.opp;
                for (pos, c) in m.jobs {
                    let k = e.jobs.iter().position(|x| x.0 == pos).unwrap_or(e.jobs.len());
                    if k == e.jobs.len() {
                        e.jobs.push((pos, Default::default()));
                    }
                    e.jobs[k].1.add(&c, (PRACTICE_JOBS * stand) as f32);
                }
                for (r, n, s) in m.reads {
                    match e.reads.iter_mut().find(|x| x.0 == r) {
                        Some(x) => {
                            x.1 += w * n;
                            x.2 += w * s;
                        }
                        None => e.reads.push((r, w * n, w * s)),
                    }
                }
            }
        }
        if keep_plays {
            out.tags.extend(tags.iter().map(|&j| (code, j)));
        }
        // Winning against the scout team says little: those reps count for
        // what he learns, not for his practice grade (proposed, not
        // confirmed).
        absorb(&mut out, stats, keep_plays, !against_scouts(code));
    }
    out
}

fn absorb(out: &mut Battles, stats: GameStats, keep: bool, grade: bool) {
    out.snaps += stats.plays.len() as u32;
    for side in stats.players.iter().filter(|_| grade) {
        for (&id, l) in side {
            if l.graded == 0 {
                continue;
            }
            let e = out.lines.entry(id).or_insert((0.0, 0));
            e.0 += l.grade_sum;
            e.1 += l.graded;
        }
    }
    if keep {
        out.plays.extend(stats.plays);
    }
}

/// A grade from per-play grades the way a game grade is made (60 average,
/// fewer plays pulled toward it).
pub fn grade(sum: f64, n: u32) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let avg = sum / n as f64;
    let conf = (n as f64 / (n as f64 + 25.0)).sqrt();
    (60.0 + 95.0 * avg * conf).clamp(20.0, 99.9)
}

/// What the staff see of a week's grade against what the engine graded
/// (topic 8, "practice players and gamers"): practice has no crowd and no
/// game-to-game form, so an up-and-down player looks better on a Wednesday
/// than he plays on Saturday; a short fuse costs reps in the scuffles a
/// practice has; a happy player practices well and an unhappy one goes
/// through the motions (proposed, not confirmed: up to about 5 points at
/// the ends).
pub fn seen(engine: f64, p: &crate::player::Player, mood: f32) -> f64 {
    let g = &p.game;
    let bias = 0.25 * (10.0 - g.consistency) + 0.15 * (g.temperament - 10.0) + 2.0 * mood as f64;
    clamp(engine + bias, 1.0, 99.0)
}

/// His running practice grade takes the week's (the last few weeks count
/// most).
pub fn blend(old: u8, week: f64) -> u8 {
    let v = if old == 0 { week } else { 0.55 * old as f64 + 0.45 * week };
    clamp(v.round(), 1.0, 100.0) as u8
}

/// Your team's week of battles: every snap its plan gives (up to 150),
/// the grades into each man's practice grade and the block's grades, the
/// week's best and worst, the one-on-one battles and the practice read of
/// the designs being installed.
pub(crate) fn seat_battles(
    w: &mut World,
    st: &SeatTeam,
    pw: &PlannedWeek,
    roles: &HashMap<usize, Role>,
    seed: u64,
    log: &mut WeekLog,
) {
    let snaps = team_snaps(&pw.week);
    if total(&snaps) < 1.0 {
        return;
    }
    let Some((team, level)) = w.seat_practice_team() else { return };
    let mut starters = HashSet::new();
    let mut backups = HashSet::new();
    for (&i, &r) in roles {
        let id = w.people[i].player.id;
        match r {
            Role::Starter => {
                starters.insert(id);
            }
            Role::Backup => {
                backups.insert(id);
            }
            _ => {}
        }
    }
    // Practice counts as results where the world's own teams practise on
    // the engine (`world_battles`: college programs and NFL clubs), so your
    // high school or other-league team plays by the AI's rules.
    let engine_practice =
        w.seat.is_some_and(|s| matches!(s.level, crate::calendar::Level::College | crate::calendar::Level::Nfl));
    let practice_results = w.options.results.on && w.options.results.practice && engine_practice;
    let seed_week = seed ^ 0xBA7;
    let open = w.open_development();
    let b = run(&team, level, &snaps, SEAT_CAP, &starters, &backups, true, practice_results, open, seed_week);
    log.snaps = b.snaps;
    // The practice tape's tags (individual practice topic 9.2).
    crate::world::craft_work::book_plays(w, &b.plays, true);
    if practice_results {
        let ids: HashMap<u32, (usize, Option<crate::world::stories::TeamKey>)> =
            st.roster.iter().map(|&i| (w.people[i].player.id, (i, None))).collect();
        crate::results::world_game(w, level, b.results.clone(), &|id| ids.get(&id).copied());
    }
    let by_id: HashMap<u32, usize> = st.roster.iter().map(|&i| (w.people[i].player.id, i)).collect();
    let mut week: Vec<(u32, u8, u32)> = Vec::new();
    // In id order: the season's grades list keeps the same order on every
    // run (a hash map's order changed it).
    let mut lines: Vec<(u32, (f64, u32))> = b.lines.iter().map(|(&id, &v)| (id, v)).collect();
    lines.sort_unstable_by_key(|x| x.0);
    for (id, (sum, n)) in lines {
        let Some(&i) = by_id.get(&id) else { continue };
        let p = &mut w.people[i];
        let g = seen(grade(sum, n), &p.player, p.mood);
        p.player.train.grade = blend(p.player.train.grade, g);
        week.push((id, g.round() as u8, n));
        match w.training.grades.iter_mut().find(|x| x.0 == id) {
            Some(x) => {
                x.1 += sum as f32;
                x.2 = x.2.saturating_add(n.min(u16::MAX as u32) as u16);
            }
            None => w.training.grades.push((id, sum as f32, n.min(u16::MAX as u32) as u16)),
        }
    }
    week.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let enough: Vec<&(u32, u8, u32)> = week.iter().filter(|x| x.2 >= 6).collect();
    log.best = enough.iter().take(5).map(|x| (x.0, x.1)).collect();
    log.worst = enough.iter().rev().take(5).map(|x| (x.0, x.1)).collect();
    log.battles = battles(&b.plays);
    log.days = day_logs(w, level, &pw.week, &b, &by_id);
    if let Some((cal, of)) = w.seat_team() {
        let sorted = |v: &HashSet<u32>| {
            let mut v: Vec<u32> = v.iter().copied().collect();
            v.sort_unstable();
            v
        };
        let film = PracticeFilm {
            cal,
            of,
            team: team.clone(),
            level,
            starters: sorted(&starters),
            backups: sorted(&backups),
            seed: seed_week,
            open,
        };
        log.film = film.pack();
    }
    design_reads(w, &team, level, pw, seed);
}

/// Each charted snap's day (0 Monday; `u8::MAX` for none): the snaps of
/// one entry and unit, in the order they ran, dealt to its days by their
/// share of its reps.
pub fn deal_days(tags: &[(u8, u16)], by_day: &[[f32; 7]]) -> Vec<u8> {
    let mut day_of = vec![u8::MAX; tags.len()];
    let mut groups: Vec<((u8, u16), Vec<usize>)> = Vec::new();
    for (k, &t) in tags.iter().enumerate() {
        match groups.iter_mut().find(|g| g.0 == t) {
            Some(g) => g.1.push(k),
            None => groups.push((t, vec![k])),
        }
    }
    for ((_, j), list) in &groups {
        let Some(shares) = by_day.get(*j as usize) else { continue };
        for (d, cut) in split(list.len(), shares).into_iter().enumerate() {
            for &k in &list[cut] {
                day_of[k] = d as u8;
            }
        }
    }
    day_of
}

/// `n` snaps in the order they ran, dealt to shares: each share's run of
/// them. Nothing is dealt when no share has a rep.
fn split(n: usize, shares: &[f32]) -> Vec<std::ops::Range<usize>> {
    let all: f32 = shares.iter().sum();
    if all <= 0.0 {
        return vec![0..0; shares.len()];
    }
    let (mut cum, mut from) = (0.0f32, 0usize);
    shares
        .iter()
        .enumerate()
        .map(|(d, &s)| {
            cum += s;
            let to = if d + 1 == shares.len() { n } else { (((n as f32) * cum / all).round() as usize).min(n) };
            let cut = from.min(to)..to;
            from = from.max(to);
            cut
        })
        .collect()
}

/// Each charted snap's period in its day's plan (`u8::MAX` for none): the
/// day's snaps of one entry and unit (`deal_days`) dealt on to that day's
/// periods by their share of its reps, in the order they ran.
pub fn deal_periods(tags: &[(u8, u16)], day_of: &[u8], from: &[Vec<Share>]) -> Vec<u8> {
    let mut out = vec![u8::MAX; tags.len()];
    let mut groups: Vec<((u8, u16, u8), Vec<usize>)> = Vec::new();
    for (k, (&(unit, j), &day)) in tags.iter().zip(day_of).enumerate() {
        match groups.iter_mut().find(|g| g.0 == (unit, j, day)) {
            Some(g) => g.1.push(k),
            None => groups.push(((unit, j, day), vec![k])),
        }
    }
    for ((_, j, day), list) in &groups {
        let Some(shares) = from.get(*j as usize) else { continue };
        let of: Vec<&Share> = shares.iter().filter(|x| x.day == *day).collect();
        let sizes: Vec<f32> = of.iter().map(|x| x.snaps).collect();
        for (x, cut) in of.iter().zip(split(list.len(), &sizes)) {
            for &k in &list[cut] {
                out[k] = x.period;
            }
        }
    }
    out
}

/// The offense against the defense on these snaps.
pub fn line_of(plays: &[&PlayRecord]) -> DayLine {
    // A one-on-one is no down: it counts in its own line (`ones_of`). A
    // 7-on-7's coverage sack at the horn is no sack.
    let downs: Vec<&PlayRecord> = plays.iter().copied().filter(|r| !one_on_one(r)).collect();
    DayLine {
        snaps: downs.len().min(u16::MAX as usize) as u16,
        won: downs.iter().filter(|r| r.on_schedule()).count() as u16,
        touchdowns: downs.iter().filter(|r| r.touchdown && !r.turnover).count().min(255) as u8,
        big: downs.iter().filter(|r| r.yards >= 20.0).count().min(255) as u8,
        takeaways: downs.iter().filter(|r| r.turnover).count().min(255) as u8,
        sacks: downs.iter().filter(|r| r.kind == PlayType::Sack && r.drill != Drill::Seven.code()).count().min(255)
            as u8,
    }
}

/// A rep of one man against one man (a one-on-one period's two stations).
fn one_on_one(r: &PlayRecord) -> bool {
    r.drill == Drill::PassRush.code() || r.drill == Drill::Routes.code()
}

/// The one-on-ones' own line: pass-rush reps and those the blocker held up
/// on, then receivers' reps and those he caught. A flag before the snap is
/// no rep.
pub fn ones_of(plays: &[&PlayRecord]) -> [u16; 4] {
    let mut v = [0u16; 4];
    for r in plays.iter().filter(|r| r.kind != PlayType::NoPlay) {
        if r.drill == Drill::PassRush.code() {
            v[0] += 1;
            v[1] += r.blocks.first().is_some_and(|b| b.3) as u16;
        } else if r.drill == Drill::Routes.code() {
            v[2] += 1;
            v[3] += r.complete as u16;
        }
    }
    v
}

/// The reps these snaps gave each concept family, in the families' order.
/// A kneel, a spike and a flag before the snap are no rep.
pub fn family_reps(plays: &[&PlayRecord]) -> Vec<FamilyReps> {
    let mut out: Vec<FamilyReps> = Vec::new();
    let mut add = |family: u8, won: bool, busts: usize| {
        let k = match out.iter().position(|x| x.family == family) {
            Some(k) => k,
            None => {
                out.push(FamilyReps { family, ..Default::default() });
                out.len() - 1
            }
        };
        let x = &mut out[k];
        x.reps += 1;
        x.won += won as u16;
        x.busts += busts as u16;
    };
    for r in plays {
        let [Some(o), Some(d)] = r.families.map(|f| f.checked_sub(1)) else { continue };
        // A one-on-one runs no concept.
        if matches!(r.kind, PlayType::NoPlay | PlayType::Kneel | PlayType::Spike) || one_on_one(r) {
            continue;
        }
        let busts = |side: usize| r.busts.iter().filter(|id| r.on_field[side].contains(id)).count();
        let won = r.on_schedule();
        add(o, won, busts(0));
        add(if r.kind == PlayType::Run { Family::Front as u8 } else { d }, !won, busts(1));
        if r.blitz {
            add(Family::Pressure as u8, !won, 0);
        }
    }
    out.sort_by_key(|x| x.family);
    out
}

/// Who graded out on these snaps, best first, made the way the week's
/// grades are: every man with `least` graded snaps or more.
fn graded(w: &World, level: Level, plays: &[&PlayRecord], by_id: &HashMap<u32, usize>, least: u32) -> Vec<(u32, u8)> {
    let mut stats = GameStats { level: Some(level), ..Default::default() };
    for r in plays {
        stats.book(r);
    }
    let mut sums: HashMap<u32, (f64, u32)> = HashMap::new();
    for side in &stats.players {
        for (&id, l) in side {
            if l.graded > 0 {
                let e = sums.entry(id).or_insert((0.0, 0));
                e.0 += l.grade_sum;
                e.1 += l.graded;
            }
        }
    }
    let mut v: Vec<(u32, u8)> = sums
        .into_iter()
        .filter(|x| x.1.1 >= least)
        .filter_map(|(id, (sum, n))| {
            let p = &w.people[*by_id.get(&id)?];
            Some((id, seen(grade(sum, n), &p.player, p.mood).round() as u8))
        })
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

/// The first three and the last three of a graded list, nobody twice.
fn ends(graded: &[(u32, u8)]) -> [Vec<(u32, u8)>; 2] {
    let best: Vec<(u32, u8)> = graded.iter().take(3).copied().collect();
    let worst = graded.iter().rev().take(3).filter(|x| !best.contains(x)).copied().collect();
    [best, worst]
}

/// One period's summary from its charted snaps (`idx`, their places in the
/// week's). A period is short, so three graded snaps make a grade and two
/// reps a one-on-one (proposed, not confirmed). Against the scout team
/// nobody is graded.
fn period_log(
    w: &World,
    level: Level,
    at: u8,
    idx: &[usize],
    all: &[PlayRecord],
    by_id: &HashMap<u32, usize>,
    scouts: bool,
) -> PeriodLog {
    let plays: Vec<&PlayRecord> = idx.iter().map(|&k| &all[k]).collect();
    let [best, worst] = if scouts { Default::default() } else { ends(&graded(w, level, &plays, by_id, 3)) };
    let mut fights = pairs(plays.iter().copied(), 2);
    fights.truncate(5);
    let mut busts: Vec<(u32, u8)> = Vec::new();
    for &id in plays.iter().flat_map(|r| &r.busts) {
        match busts.iter_mut().find(|x| x.0 == id) {
            Some(x) => x.1 = x.1.saturating_add(1),
            None => busts.push((id, 1)),
        }
    }
    busts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    PeriodLog {
        at,
        line: line_of(&plays),
        best,
        worst,
        battles: fights,
        busts,
        families: family_reps(&plays),
        ones: ones_of(&plays),
        plays: idx.iter().map(|&k| k as u16).collect(),
    }
}

/// What each practice gave back (topic 8, "read its summary"): the week's
/// charted snaps go back to the days they were practised. Each entry of
/// the week's snaps runs as one draw across its days, so its snaps are
/// dealt to those days by their share of its reps, unit by unit, in the
/// order they ran. Only reads what the week already played: the grades,
/// the depth chart and growth are the week's, as before.
fn day_logs(w: &World, level: Level, wk: &Week, b: &Battles, by_id: &HashMap<u32, usize>) -> Vec<DayLog> {
    if b.tags.len() != b.plays.len() || b.plays.is_empty() {
        return Vec::new();
    }
    let (snaps, by_day) = snaps_by_day(wk);
    let day_of = deal_days(&b.tags, &by_day);
    let period_of = deal_periods(&b.tags, &day_of, &snaps_by_period(wk).1);
    let mut out = Vec::new();
    for d in 0..7u8 {
        let idx: Vec<usize> = (0..b.plays.len()).filter(|&k| day_of[k] == d).collect();
        if idx.is_empty() {
            continue;
        }
        let plays: Vec<&PlayRecord> = idx.iter().map(|&k| &b.plays[k]).collect();
        let scrim: Vec<&PlayRecord> = idx
            .iter()
            .filter(|&&k| snaps.get(b.tags[k].1 as usize).is_some_and(|x| x.0 == Kind::Scrimmage))
            .map(|&k| &b.plays[k])
            .collect();
        let scout = |k: usize| against_scouts(b.tags[k].0);
        let own: Vec<&PlayRecord> = idx.iter().filter(|&&k| !scout(k)).map(|&k| &b.plays[k]).collect();
        let [best, worst] = ends(&graded(w, level, &own, by_id, 4));
        let mut fights = battles(plays.iter().copied());
        fights.truncate(6);
        let mut periods = Vec::new();
        for at in 0..wk.days[d as usize].periods.len() as u8 {
            let of: Vec<usize> = idx.iter().copied().filter(|&k| period_of[k] == at).collect();
            if !of.is_empty() {
                periods.push(period_log(w, level, at, &of, &b.plays, by_id, scout(of[0])));
            }
        }
        out.push(DayLog {
            day: d,
            team: line_of(&plays),
            scrimmage: (!scrim.is_empty()).then(|| line_of(&scrim)),
            best,
            worst,
            battles: fights,
            periods,
        });
    }
    out
}

/// The one-on-ones of the week's snaps: blocker against rusher, receiver
/// against his man. (a, b, a's wins, b's wins), the most-repped first.
pub fn battles<'a>(plays: impl IntoIterator<Item = &'a PlayRecord>) -> Vec<(u32, u32, u8, u8)> {
    pairs(plays, 3)
}

/// The one-on-ones with `least` reps or more.
fn pairs<'a>(plays: impl IntoIterator<Item = &'a PlayRecord>, least: u32) -> Vec<(u32, u32, u8, u8)> {
    let mut m: HashMap<(u32, u32), (u32, u32)> = HashMap::new();
    let mut add = |win: u32, lose: u32| {
        let (k, first) = if win < lose { ((win, lose), true) } else { ((lose, win), false) };
        let e = m.entry(k).or_insert((0, 0));
        if first {
            e.0 += 1;
        } else {
            e.1 += 1;
        }
    };
    for r in plays {
        for blk in r.blockers() {
            for def in r.blocked_men() {
                // One battle a snap, his own blocks only: a double team is
                // no one-on-one.
                let mut on = r.blocks.iter().filter(|b| b.0 == blk && b.1 == def).peekable();
                if on.peek().is_some() {
                    if on.all(|b| r.block_held(b)) { add(blk, def) } else { add(def, blk) }
                }
            }
        }
        if let (Some(t), Some(d)) = (r.target, r.defender) {
            if r.complete { add(t, d) } else { add(d, t) }
        }
    }
    let mut v: Vec<(u32, u32, u8, u8)> = m
        .into_iter()
        .filter(|(_, (a, b))| a + b >= least)
        .map(|((x, y), (a, b))| {
            let (a, b) = (a.min(255) as u8, b.min(255) as u8);
            if a >= b { (x, y, a, b) } else { (y, x, b, a) }
        })
        .collect();
    // order-ok: two men have one row, so the pair tells any two rows apart.
    v.sort_by(|a, b| (b.2 as u32 + b.3 as u32).cmp(&(a.2 as u32 + a.3 as u32)).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)));
    v.truncate(16);
    v
}

/// The designs in this week's install run against the scout team's looks
/// (plays and tactics 8.6): a few snaps each team period day, read with
/// their noise.
fn design_reads(w: &mut World, team: &GameTeam, level: Level, pw: &PlannedWeek, seed: u64) {
    use crate::game::playbook::{Coverage, DefCall, DefPersonnel, Pressure};
    let days =
        pw.week.days.iter().filter(|d| d.periods.iter().any(|p| p.kind.offense_against_defense())).count() as u32;
    if days == 0 {
        return;
    }
    let looks = [
        DefCall::new(DefPersonnel::Base, Coverage::Cover3, Pressure::Four),
        DefCall::new(DefPersonnel::Nickel, Coverage::Cover1, Pressure::LbBlitz),
        DefCall::new(DefPersonnel::Nickel, Coverage::Cover4, Pressure::Four),
        DefCall::new(DefPersonnel::Base, Coverage::Cover2, Pressure::Four),
        DefCall::new(DefPersonnel::Nickel, Coverage::Cover3Match, Pressure::Simulated),
    ];
    if w.training.design_ids.len() != w.training.designs.len() {
        w.training.register_designs();
    }
    for k in 0..w.training.designs.len() {
        if !w.training.designs[k].installing {
            continue;
        }
        let Some(&concept) = w.training.design_ids.get(k) else { continue };
        let formation = w.training.designs[k].design.formation;
        let r = crate::game::designer::practice(
            concept,
            formation,
            team,
            team,
            &looks,
            2 * days,
            level,
            seed ^ (k as u64) << 32 ^ 0xDE51,
        );
        let d = &mut w.training.designs[k];
        d.read = Some(match d.read.take() {
            Some(old) => {
                let n = old.snaps + r.snaps;
                crate::game::designer::PracticeRead {
                    snaps: n,
                    yards: (old.yards * old.snaps as f64 + r.yards * r.snaps as f64) / n.max(1) as f64,
                    completions: old.completions + r.completions,
                }
            }
            None => r,
        });
    }
}

/// Snaps a sampled AI team runs in a week (proposed, not confirmed: enough
/// to move a depth chart over a camp, few enough that a world's Monday
/// stays quick).
pub fn ai_cap(block: Block) -> usize {
    match block {
        Block::Camp => 24,
        Block::Spring => 16,
        Block::Season | Block::Postseason => 8,
        Block::Otas | Block::Phase2 => 6,
        _ => 0,
    }
}

/// A team the world samples this week: its game team, level, the week's
/// team snaps and how many to run.
pub(crate) struct AiTeam {
    pub team: GameTeam,
    pub level: Level,
    pub snaps: Vec<(Kind, Who, u8, f32)>,
    pub cap: usize,
}

/// Every college and NFL team's sampled battles (not your team's): the
/// grades into each man's practice grade.
pub(crate) fn world_battles(w: &mut World, teams: Vec<(Vec<usize>, AiTeam)>, seed: u64) {
    let practice_results = w.options.results.on && w.options.results.practice;
    let open = w.open_development();
    let people = &w.people;
    #[allow(clippy::type_complexity)]
    let results: Vec<(Vec<(usize, u8)>, Level, HashMap<u32, crate::results::Man>, HashMap<u32, usize>)> = teams
        .par_iter()
        .enumerate()
        .map(|(k, (roster, t))| {
            let mut starters = HashSet::new();
            let mut backups = HashSet::new();
            for &i in roster {
                let p = &people[i];
                match Role::of(p.player.position, p.last_role) {
                    Role::Starter => {
                        starters.insert(p.player.id);
                    }
                    Role::Backup => {
                        backups.insert(p.player.id);
                    }
                    _ => {}
                }
            }
            let mut b = run(
                &t.team,
                t.level,
                &t.snaps,
                t.cap,
                &starters,
                &backups,
                false,
                practice_results,
                open,
                seed ^ (k as u64) << 16,
            );
            let by_id: HashMap<u32, usize> = roster.iter().map(|&i| (people[i].player.id, i)).collect();
            let grades = b
                .lines
                .iter()
                .filter(|(_, (_, n))| *n >= 2)
                .filter_map(|(id, &(sum, n))| {
                    let &i = by_id.get(id)?;
                    let p = &people[i];
                    Some((i, blend(p.player.train.grade, seen(grade(sum, n), &p.player, p.mood))))
                })
                .collect();
            let ev = std::mem::take(&mut b.results);
            (grades, t.level, ev, if practice_results { by_id } else { HashMap::new() })
        })
        .collect();
    for (v, level, ev, by_id) in results {
        for (i, g) in v {
            w.people[i].player.train.grade = g;
        }
        if !ev.is_empty() {
            crate::results::world_game(w, level, ev, &|id| by_id.get(&id).map(|&i| (i, None)));
        }
    }
}

/// The fitted model's slope: practice grade points per overall point
/// above his position group's average on his team, and the spread of a
/// sampled week's grade around it (fitted on the college battles of a
/// small world by `training_check`; proposed, not confirmed).
pub const FIT_SLOPE: f64 = 0.55;
pub const FIT_SPREAD: f64 = 6.0;

/// High school teams other than yours (choice 3): their practice grades
/// come from the model fitted to the engine, by each player's rating
/// against his position group at his school, with a sampled week's noise.
/// `snaps` is each school's sampled snaps this week (0: no team work).
pub(crate) fn school_grades(w: &mut World, snaps: &[usize], seed: u64) {
    let schools = &w.high_schools;
    let people = &w.people;
    let grades: Vec<Vec<(usize, u8)>> = schools
        .par_iter()
        .enumerate()
        .map(|(h, s)| {
            let n = snaps.get(h).copied().unwrap_or(0);
            if n == 0 || w.seat_school() == Some(h) {
                return Vec::new();
            }
            let mut by_pos: HashMap<crate::positions::Position, (f64, u32)> = HashMap::new();
            for &i in &s.roster {
                let p = &people[i].player;
                let e = by_pos.entry(p.position).or_insert((0.0, 0));
                e.0 += p.overall();
                e.1 += 1;
            }
            // A player's share of the team snaps: about half of them.
            let share = (n as f64 * 0.5).max(1.0);
            let spread = FIT_SPREAD * (12.0 / share).sqrt();
            s.roster
                .iter()
                .map(|&i| {
                    let person = &people[i];
                    let p = &person.player;
                    let (sum, k) = by_pos[&p.position];
                    let rel = p.overall() - sum / k as f64;
                    let noise = crate::world::season::key_normal(seed ^ h as u64, p.id as u64);
                    let g = 60.0 + FIT_SLOPE * rel + spread * noise;
                    (i, blend(p.train.grade, seen(g.clamp(20.0, 99.9), p, person.mood)))
                })
                .collect()
        })
        .collect();
    for v in grades {
        for (i, g) in v {
            w.people[i].player.train.grade = g;
        }
    }
}
