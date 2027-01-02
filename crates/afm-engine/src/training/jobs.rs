//! What a man does on the field is what he becomes: the ground an open
//! career stands on, and what drives a player's growth (Cain, 2026-12-26,
//! D17: "it's the groundwork of the entire "no ceiling" aspect"). Every snap
//! he plays gives him one or more kinds of work (`Job`), the losing reps and
//! the ones away from the ball too, and each kind works on its own skills
//! (`teaches`). What he did lately, games and the week's team snaps (`Log`),
//! stands beside what his staff's system asks of the usual man at his spot,
//! and against what the usual man of his level does: that decides how much
//! each skill gets of what he is taught (`Uses`). Only the drills his whole
//! room does together are the same for everybody (`SAME`).
//!
//! More of the same work adds less and less, and a call, a touchdown or a
//! win alone earns nothing. What the usual man learns in a year is the size
//! of it all (`open_learning`): a man asked for more than him learns more, and
//! one the ball never finds learns less. His coaches, his own hours, his age
//! and his snaps work on what his plays teach, with a focus on top. Open
//! careers only.

mod last_season;
#[cfg(test)]
mod tests;

use crate::attributes::{ATTRIBUTE_COUNT, Attr};
use crate::game::GamePlayer;
use crate::game::playbook::Family;
use crate::game::sim::Move;
use crate::game::stats::{PlayRecord, PlayType};
use crate::open_learning::taught_at;
use crate::player::{Level, Player};
use crate::positions::{POSITION_COUNT, Position};
use crate::same::Same;
use crate::world::systems::{Installed, offense};
use crate::world::{Stage, World};
use rayon::prelude::*;
use std::sync::LazyLock;

/// One kind of work a snap gives a man.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Job {
    /// Every dropback: his feet, his eyes and the choice.
    Dropback,
    ShortThrow,
    MediumThrow,
    DeepThrow,
    PlayAction,
    /// A dropback with a rusher on him.
    Pressured,
    OnTheMove,
    /// A quarterback's own run, called or not.
    OwnRun,
    /// A run where he reads a defender or can throw it.
    OptionRead,
    Handoff,
    InsideRun,
    OutsideRun,
    /// A run with two yards or less to go.
    ShortYardage,
    /// Out in the pattern: against man coverage, and against zone.
    ManRoute,
    ZoneRoute,
    /// The ball thrown his way.
    Target,
    DeepTarget,
    /// A throw to him with a defender within a yard.
    Contested,
    /// With the ball in the open field: after a catch, on a sweep or a
    /// return.
    OpenField,
    /// A pass block, the bull rush and the quick moves he met on it.
    PassSet,
    MetPower,
    MetSpeed,
    ZoneBlock,
    GapBlock,
    /// A block in the open: a pull or a reach to the edge, a screen, a
    /// receiver's block.
    SpaceBlock,
    /// A tight end's run block on the line.
    InlineBlock,
    Rush,
    PowerMove,
    SpeedMove,
    /// Two blockers on him.
    Doubled,
    /// On the field against a run.
    RunSnap,
    /// Taking on a block against the run.
    TakeOn,
    Tackle,
    /// A lineman dropping into coverage.
    Drop,
    ManCover,
    ZoneCover,
    Blitz,
    /// The throw came at the man he had.
    BallInAir,
    ShortKick,
    LongKick,
    Kickoff,
    /// A punt from his own side with the field open, and one to pin them.
    OpenPunt,
    PinPunt,
}

/// The most kinds of work any spot has.
pub const JOBS: usize = 10;

/// The kinds of work each spot does, by `Position::index`. A long snapper
/// has one, so nothing sets two of them apart. A player's log keeps them in
/// this order (`Log::done`): add new ones at a list's end.
pub fn jobs_at(pos: Position) -> &'static [Job] {
    use Job::*;
    use Position as P;
    match pos {
        P::QB => &[
            Dropback,
            ShortThrow,
            MediumThrow,
            DeepThrow,
            PlayAction,
            Pressured,
            OnTheMove,
            OwnRun,
            OptionRead,
            Handoff,
        ],
        P::RB => &[InsideRun, OutsideRun, ShortYardage, ManRoute, ZoneRoute, Target, OpenField, PassSet],
        P::WR => &[ManRoute, ZoneRoute, Target, DeepTarget, Contested, OpenField, SpaceBlock],
        P::TE => {
            &[ManRoute, ZoneRoute, Target, DeepTarget, Contested, OpenField, SpaceBlock, InlineBlock, PassSet, MetPower]
        }
        P::OT | P::IOL => &[PassSet, MetPower, MetSpeed, ZoneBlock, GapBlock, SpaceBlock],
        P::EDGE | P::DT => &[Rush, PowerMove, SpeedMove, Doubled, RunSnap, TakeOn, Tackle, Drop],
        // A corner learns nothing about beating a block from the ones he takes
        // on, but each is a hit (`contact`).
        P::LB | P::CB | P::S => &[RunSnap, TakeOn, Tackle, ManCover, ZoneCover, Blitz, BallInAir],
        P::K => &[ShortKick, LongKick, Kickoff],
        P::P => &[OpenPunt, PinPunt],
        P::LS => &[],
    }
}

/// The skills a kind of work trains, and how much of each beside the others.
/// Every one is a skill the engine reads on such a snap, as the film shows
/// it (`film::tape`). One a man's spot isn't taught counts nothing.
/// Proposed, not confirmed: the shares.
pub fn teaches(job: Job) -> &'static [(Attr, f64)] {
    use Attr::*;
    use Job::*;
    match job {
        Dropback => &[
            (Footwork, 1.0),
            (PlayRecognition, 1.0),
            (Decisions, 1.0),
            (PocketPresence, 0.4),
            (EyeManipulation, 0.5),
            (Anticipation, 0.4),
            (BallHandling, 0.1),
        ],
        ShortThrow => &[(ShortAccuracy, 1.0), (QuickRelease, 1.0), (Touch, 0.2), (Anticipation, 0.4)],
        MediumThrow => &[(MediumAccuracy, 1.0), (Anticipation, 1.0), (Touch, 0.5), (QuickRelease, 0.4)],
        DeepThrow => &[(DeepAccuracy, 1.0), (Touch, 1.5), (EyeManipulation, 1.0), (Anticipation, 0.4)],
        PlayAction => &[(BallHandling, 1.0), (EyeManipulation, 0.5), (Footwork, 0.3)],
        Pressured => &[(PocketPresence, 1.0), (Decisions, 0.4), (Footwork, 0.4), (BallSecurity, 0.2)],
        OnTheMove => &[(ThrowOnMove, 1.0)],
        OwnRun => &[(BallCarrierVision, 1.0), (Elusiveness, 1.0), (LegDrive, 1.0), (BallSecurity, 1.0)],
        OptionRead => &[(BallHandling, 1.0), (Decisions, 0.5), (PlayRecognition, 0.4)],
        Handoff => &[(BallHandling, 0.5)],
        InsideRun => &[(BallCarrierVision, 1.0), (LegDrive, 1.0), (BallSecurity, 1.0), (Elusiveness, 0.4)],
        OutsideRun => &[(BallCarrierVision, 1.0), (Elusiveness, 1.0), (BallSecurity, 1.0), (LegDrive, 0.3)],
        ShortYardage => &[(LegDrive, 1.0)],
        ManRoute => &[(RouteRunning, 1.0), (Release, 1.0), (HandUse, 0.4)],
        ZoneRoute => &[(RouteRunning, 1.0), (Release, 0.3)],
        // A short ball is on him at once. A long one hangs over two seconds
        // and he has to find it over his shoulder.
        Target => &[(Catching, 1.0), (BallTracking, 0.25), (RouteRunning, 0.5)],
        DeepTarget => &[(BallTracking, 1.6), (BodyControl, 0.6)],
        Contested => &[(ContestedCatch, 1.0), (BodyControl, 1.0)],
        OpenField => &[(Elusiveness, 1.0), (BallCarrierVision, 0.7), (BallSecurity, 1.0), (LegDrive, 0.3)],
        PassSet => &[(PassBlocking, 1.0), (HandUse, 0.4)],
        MetPower => &[(Anchor, 1.0), (HandUse, 0.2)],
        MetSpeed => &[(HandUse, 0.6), (PassBlocking, 0.3)],
        ZoneBlock => &[(RunBlocking, 1.0), (BlockingInSpace, 0.4), (HandUse, 0.4)],
        GapBlock => &[(RunBlocking, 1.0), (Anchor, 0.5), (HandUse, 0.4)],
        SpaceBlock => &[(BlockingInSpace, 1.0), (RunBlocking, 0.5), (HandUse, 0.3), (LegDrive, 0.3)],
        InlineBlock => &[(RunBlocking, 1.0), (LegDrive, 1.0), (HandUse, 0.6), (BlockingInSpace, 0.3), (Anchor, 0.3)],
        // Half of a rusher's craft is in every rush he makes: the get-off, the
        // hands and the move he sets the other one up with. The game's
        // rushers stay with their best move more than real ones do (an edge
        // bull rushes on 1% to 60% of his rushes, a real one on about 13% to
        // 34%), so the moves alone would have told them too far apart.
        Rush => &[(Anticipation, 1.0), (PowerRush, 0.5), (FinesseRush, 0.5), (HandUse, 0.4), (PlayRecognition, 0.3)],
        PowerMove => &[(PowerRush, 1.0), (HandUse, 0.4)],
        SpeedMove => &[(FinesseRush, 1.0), (HandUse, 0.4)],
        Doubled => &[(Anchor, 1.0)],
        RunSnap => &[(PlayRecognition, 1.0), (Pursuit, 1.0), (Traffic, 0.7)],
        TakeOn => &[(BlockShedding, 1.0), (Anchor, 0.7), (HandUse, 0.5), (Traffic, 0.5)],
        Tackle => &[(Tackling, 1.0), (Pursuit, 0.5), (Traffic, 0.3)],
        Drop => &[(ZoneCoverage, 1.0), (PlayRecognition, 0.3)],
        ManCover => &[(ManCoverage, 1.0), (Press, 1.0), (Anticipation, 0.6)],
        ZoneCover => &[(ZoneCoverage, 1.0), (PlayRecognition, 0.7), (Anticipation, 0.8), (Disguise, 1.0), (Press, 0.1)],
        Blitz => &[(Blitzing, 1.0), (Disguise, 0.5), (HandUse, 0.5)],
        BallInAir => &[(ContestedCatch, 1.0), (BallTracking, 1.0), (Catching, 1.0), (Anticipation, 0.5)],
        ShortKick => &[(ShortKickAccuracy, 1.0), (KickTrajectory, 1.0), (GetOff, 1.0)],
        LongKick => &[(LongKickAccuracy, 1.0), (KickTrajectory, 1.0), (GetOff, 1.0)],
        Kickoff => &[(KickoffTechnique, 1.0)],
        // The snap comes to a punter's hands standing still: a tenth of what
        // a target asks of a receiver's.
        OpenPunt => &[(GetOff, 1.0), (PuntPlacement, 0.6), (Catching, 0.1)],
        PinPunt => &[(PuntPlacement, 1.4), (GetOff, 0.6), (Catching, 0.06)],
    }
}

/// How often a kind of work is a collision at a spot: every carry, block,
/// tackle, take-on and rush is one, and four of five snaps under pressure.
/// A starter's come to 0.67 a snap for an FBS back, 0.50 for a receiver,
/// 0.92 for a tackle and 1.02 for an edge when every hit of a game is
/// counted (272 NFL and 260 FBS games), and these give the same to about
/// 0.05. A lineman who pulls hits one man, so his block counts it.
pub fn contact(pos: Position, job: Job) -> f64 {
    use Job::*;
    match job {
        SpaceBlock if matches!(pos, Position::OT | Position::IOL) => 0.0,
        OwnRun | InsideRun | OutsideRun | OpenField | PassSet | ZoneBlock | GapBlock | InlineBlock | SpaceBlock
        | Rush | TakeOn | Tackle | Blitz => 1.0,
        Pressured => 0.8,
        _ => 0.0,
    }
}

/// How a page says it: "short throws", "runs between the tackles".
pub fn name(job: Job) -> &'static str {
    use Job::*;
    match job {
        Dropback => "dropbacks",
        ShortThrow => "short throws",
        MediumThrow => "intermediate throws",
        DeepThrow => "deep throws",
        PlayAction => "play action",
        Pressured => "dropbacks under pressure",
        OnTheMove => "throws on the move",
        OwnRun => "his own runs",
        OptionRead => "option reads and RPOs",
        Handoff => "handoffs",
        InsideRun => "runs between the tackles",
        OutsideRun => "runs to the outside",
        ShortYardage => "short yardage",
        ManRoute => "routes against man",
        ZoneRoute => "routes against zone",
        Target => "targets",
        DeepTarget => "deep targets",
        Contested => "contested targets",
        OpenField => "the ball in the open field",
        PassSet => "pass blocks",
        MetPower => "bull rushes met",
        MetSpeed => "quick rushes met",
        ZoneBlock => "zone run blocks",
        GapBlock => "gap run blocks",
        SpaceBlock => "blocks in space",
        InlineBlock => "run blocks on the line",
        Rush => "pass rushes",
        PowerMove => "power rushes",
        SpeedMove => "speed and finesse rushes",
        Doubled => "double teams",
        RunSnap => "run snaps",
        TakeOn => "run blocks taken on",
        Tackle => "tackles tried",
        Drop => "drops into coverage",
        ManCover => "man coverage",
        ZoneCover => "zone coverage",
        Blitz => "blitzes",
        BallInAir => "throws at his man",
        ShortKick => "short kicks",
        LongKick => "long field goals",
        Kickoff => "kickoffs",
        OpenPunt => "open-field punts",
        PinPunt => "punts to pin them",
    }
}

/// The part of a game a spot plays: 0 the offense, 1 the defense, 2 the kicks
/// and 3 the punts.
pub fn part(pos: Position) -> usize {
    match pos {
        Position::P => 3,
        _ if pos.is_specialist() => 2,
        _ => usize::from(!offense(pos)),
    }
}

/// The part of a game a kind of work is done in (`part`), the returns with
/// the offense.
fn part_of(job: Job) -> usize {
    match job as u8 {
        j if j >= Job::OpenPunt as u8 => 3,
        j if j >= Job::ShortKick as u8 => 2,
        j => usize::from(j >= Job::Rush as u8),
    }
}

/// The spot a man plays in a part of the game (`part`): his own in his, and
/// in another the kicker's, the punter's, or the one he fits best on that
/// side of the ball, where his staff puts him when he plays both ways
/// (`game::roster::depth_chart`).
pub fn spot(p: &GamePlayer, there: usize) -> Position {
    if part(p.position) == there {
        return p.position;
    }
    let fits = |a: &Position, b: &Position| p.overall_at(*a).same_cmp(&p.overall_at(*b));
    let all = Position::ALL.into_iter().filter(|&x| part(x) == there && x != Position::LS);
    all.max_by(fits).unwrap_or(p.position)
}

/// What a play gave everyone on it, by the spot each plays in that part of
/// the game (`spot`). Only reads the record. The work counts whether it went
/// well or not.
pub fn read(r: &PlayRecord, spot: &dyn Fn(u32, usize) -> Option<Position>, put: &mut dyn FnMut(u32, Job)) {
    use Job::*;
    use Position as P;
    if r.nullified {
        return;
    }
    let dropback = matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble);
    if dropback || r.kind == PlayType::Run {
        let family = |f: Family| r.families[0] == f as u8 + 1;
        let gap = crate::world::tally::expect::run_gap(&r.call);
        for &id in &r.on_field[0] {
            let Some(pos) = spot(id, 0) else { continue };
            let route = if r.coverage_man { ManRoute } else { ZoneRoute };
            match pos {
                P::QB if dropback => {
                    put(id, Dropback);
                    if r.kind == PlayType::Pass && !r.throw_away && r.passer == Some(id) && r.air_yards.is_finite() {
                        put(
                            id,
                            if r.air_yards < 10.0 {
                                ShortThrow
                            } else if r.air_yards < 20.0 {
                                MediumThrow
                            } else {
                                DeepThrow
                            },
                        );
                    }
                    if r.play_action {
                        put(id, PlayAction);
                    }
                    if r.pressured {
                        put(id, Pressured);
                    }
                    if r.moving {
                        put(id, OnTheMove);
                    }
                    if r.kind == PlayType::Scramble && r.carrier == Some(id) {
                        put(id, OwnRun);
                    }
                }
                P::QB => {
                    if r.option.is_some() || family(Family::Option) || family(Family::Rpo) {
                        put(id, OptionRead);
                    }
                    put(id, if r.carrier == Some(id) { OwnRun } else { Handoff });
                }
                P::OT | P::IOL if dropback => {
                    put(id, PassSet);
                    for (job, power) in [(MetPower, true), (MetSpeed, false)] {
                        let met = |d: u32| r.rush_moves.iter().any(|x| x.0 == d && (x.1 == Move::Power) == power);
                        if r.blocks.iter().chain(&r.help).any(|b| b.0 == id && b.2 && met(b.1)) {
                            put(id, job);
                        }
                    }
                    if family(Family::Screen) || r.block_rep(id, false).is_some() {
                        put(id, SpaceBlock);
                    }
                }
                P::OT | P::IOL => {
                    put(id, if family(Family::Gap) { GapBlock } else { ZoneBlock });
                    if matches!(gap, 0 | 4) {
                        put(id, SpaceBlock);
                    }
                }
                P::RB | P::WR | P::TE if dropback => {
                    if r.target == Some(id) {
                        put(id, route);
                        put(id, Target);
                        if r.air_yards >= 20.0 {
                            put(id, DeepTarget);
                        }
                        if r.separation < 1.0 {
                            put(id, Contested);
                        }
                        if r.complete {
                            put(id, OpenField);
                        }
                    } else if r.block_rep(id, true).is_some() {
                        put(id, PassSet);
                        let bull = |d: u32| r.rush_moves.iter().any(|x| x.0 == d && x.1 == Move::Power);
                        if r.blocks.iter().chain(&r.help).any(|b| b.0 == id && b.2 && bull(b.1)) {
                            put(id, MetPower);
                        }
                    } else if r.block_rep(id, false).is_some() {
                        put(id, SpaceBlock);
                    } else {
                        put(id, route);
                    }
                }
                P::RB if r.carrier == Some(id) => {
                    put(id, if matches!(gap, 0 | 4) { OutsideRun } else { InsideRun });
                    if r.togo <= 2.0 || r.yardline_100 <= 2.0 {
                        put(id, ShortYardage);
                    }
                }
                P::WR | P::TE if r.carrier == Some(id) => put(id, OpenField),
                P::TE => put(id, InlineBlock),
                P::WR if r.block_rep(id, false).is_some() => put(id, SpaceBlock),
                _ => {}
            }
        }
        let rushers = if dropback { r.rushers() } else { Vec::new() };
        for (k, &id) in r.on_field[1].iter().enumerate() {
            let Some(pos) = spot(id, 1) else { continue };
            let bit = |bits: u16| k < 16 && bits >> k & 1 == 1;
            let line = matches!(pos, P::EDGE | P::DT);
            if !dropback {
                put(id, RunSnap);
                if r.blocks.iter().any(|b| b.1 == id && !b.2) {
                    put(id, TakeOn);
                }
            } else if rushers.contains(&id) {
                put(id, if line { Rush } else { Blitz });
                for (job, power) in [(PowerMove, true), (SpeedMove, false)] {
                    if line && r.rush_moves.iter().any(|x| x.0 == id && (x.1 == Move::Power) == power) {
                        put(id, job);
                    }
                }
                if bit(r.doubles) {
                    put(id, Doubled);
                }
            } else {
                put(
                    id,
                    if line {
                        Drop
                    } else if bit(r.in_man) {
                        ManCover
                    } else {
                        ZoneCover
                    },
                );
                if r.defender == Some(id) || r.pbu == Some(id) || r.interceptor == Some(id) {
                    put(id, BallInAir);
                }
            }
        }
    }
    match r.kind {
        PlayType::FieldGoal | PlayType::ExtraPoint => {
            let long = r.kind == PlayType::FieldGoal && r.kick_distance >= 40.0;
            if let Some(k) = r.kicker {
                put(k, if long { LongKick } else { ShortKick });
            }
        }
        PlayType::Kickoff | PlayType::Punt => {
            if let Some(k) = r.kicker {
                put(
                    k,
                    if r.kind == PlayType::Kickoff {
                        Kickoff
                    } else if r.yardline_100 > 60.0 {
                        OpenPunt
                    } else {
                        PinPunt
                    },
                );
            }
            if let Some(id) = r.returner.filter(|_| !r.fair_catch && !r.touchback) {
                put(id, OpenField);
            }
        }
        _ => {}
    }
    for &id in r.tackled_by() {
        put(id, Tackle);
    }
    for &(id, _) in &r.missed_tackles {
        put(id, Tackle);
    }
}

/// One man's work in some plays, each kind counted in snaps, and the snaps
/// it came from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Count {
    pub done: [f32; JOBS],
    pub snaps: f32,
}

impl Count {
    pub fn add(&mut self, other: &Count, times: f32) {
        for (a, b) in self.done.iter_mut().zip(other.done) {
            *a += b * times;
        }
        self.snaps += other.snaps * times;
    }
}

/// Everybody's work in a game or a practice, in the order they first
/// appear in it, by the spot he did it at (`spot`). A man who plays both
/// ways, or kicks too, has one of each, with the snaps he took there.
pub fn count(plays: &[PlayRecord], spot: &dyn Fn(u32, usize) -> Option<Position>) -> Vec<(u32, Position, Count)> {
    let mut out: Vec<(u32, Position, Count)> = Vec::new();
    let mut at: std::collections::HashMap<(u32, usize), usize> = std::collections::HashMap::new();
    for r in plays.iter().filter(|r| !r.nullified) {
        let mut put = |id: u32, part: usize, job: Option<Job>| {
            let k = *at.entry((id, part)).or_insert(usize::MAX);
            let k = if k == usize::MAX {
                let Some(pos) = spot(id, part) else { return };
                out.push((id, pos, Count::default()));
                at.insert((id, part), out.len() - 1);
                out.len() - 1
            } else {
                k
            };
            let (_, pos, c) = &mut out[k];
            match job {
                None => c.snaps += 1.0,
                Some(job) => {
                    if let Some(j) = jobs_at(*pos).iter().position(|&x| x == job) {
                        c.done[j] += 1.0;
                    }
                }
            }
        };
        if matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble) {
            for (side, ids) in r.on_field.iter().enumerate() {
                ids.iter().for_each(|&id| put(id, side, None));
            }
        } else if let Some(k) = r.kicker {
            put(k, if r.kind == PlayType::Punt { 3 } else { 2 }, None);
        }
        read(r, spot, &mut |id, job| put(id, part_of(job), Some(job)));
    }
    out.retain(|x| x.2.snaps > 0.0);
    out
}

/// A player's own work lately, kept with him once he has some: what he did
/// this week counts in full and a season ago about a third.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Log {
    /// The spot he did it at: a new spot starts a new log.
    pub(super) at: Position,
    done: [f32; JOBS],
    snaps: f32,
    /// The same for each spot he plays in another part of the game (`part`),
    /// for one who plays both ways or kicks too (`Second`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    also: Option<Box<Log>>,
}

/// What a week takes off the log: after a football year a fifth is left.
const FADES: f32 = 0.97;
/// How many of his own snaps weigh as much as what his staff's system asks
/// of the usual man at his spot: a starter's two games. A man who hasn't
/// played yet practices what the system asks of him. Proposed, not
/// confirmed.
pub const SYSTEM_SNAPS: f64 = 120.0;

impl Log {
    /// Books what he did at his own spot, `pos`.
    pub fn book(log: &mut Option<Box<Log>>, pos: Position, c: &Count) {
        Log::book_at(log, pos, pos, c);
    }

    /// Books what a man whose spot is `own` did at `pos`: there, or in
    /// another part of the game.
    pub fn book_at(log: &mut Option<Box<Log>>, own: Position, pos: Position, c: &Count) {
        if c.snaps <= 0.0 || jobs_at(pos).is_empty() || pos != own && part(pos) == part(own) {
            return;
        }
        let mut l = Log::own(log, own);
        while l.at != pos {
            l = l.also.get_or_insert_with(|| Log::new(pos));
        }
        for (a, b) in l.done.iter_mut().zip(c.done) {
            *a += b;
        }
        l.snaps += c.snaps;
    }

    fn new(at: Position) -> Box<Log> {
        Box::new(Log { at, done: [0.0; JOBS], snaps: 0.0, also: None })
    }

    /// His log with the spot he plays now in front. One who moves to a spot
    /// he already played too goes on from what he did there.
    fn own(log: &mut Option<Box<Log>>, pos: Position) -> &mut Box<Log> {
        if log.as_ref().is_none_or(|l| l.at != pos) {
            let (mut own, mut rest) = (Log::new(pos), log.take());
            while let Some(mut l) = rest {
                rest = l.also.take();
                if l.at == pos {
                    l.also = own.also.take();
                    own = l;
                } else if part(l.at) != part(pos) {
                    l.also = own.also.take();
                    own.also = Some(l);
                }
            }
            *log = Some(own);
        }
        log.as_mut().expect("just made")
    }

    /// A week goes by. An old log worth less than a few snaps goes.
    pub fn week(log: &mut Option<Box<Log>>) {
        if let Some(l) = log {
            Log::week(&mut l.also);
            l.done.iter_mut().for_each(|x| *x *= FADES);
            l.snaps *= FADES;
            if l.snaps < 4.0 {
                *log = l.also.take();
            }
        }
    }

    /// What he did at each spot he plays.
    fn spots(&self) -> impl Iterator<Item = &Log> {
        std::iter::successors(Some(self), |l| l.also.as_deref())
    }

    /// What he did at `pos`.
    fn at(&self, pos: Position) -> Option<&Log> {
        self.spots().find(|l| l.at == pos)
    }

    /// What a man at `pos` did in the other parts of the game.
    fn across(&self, pos: Position) -> impl Iterator<Item = &Log> {
        self.spots().filter(move |l| part(l.at) != part(pos))
    }

    pub fn snaps(&self) -> f64 {
        f64::from(self.snaps)
    }

    /// How many times as often a snap as the usual man there he used a skill
    /// at this spot. 0 for one the spot doesn't use.
    fn times(&self, level: Level, a: Attr) -> f64 {
        let done = self.done.map(f64::from);
        let usual = &MIX.skills[level as usize * POSITION_COUNT + self.at.index()][0];
        let mut work = trains(self.at, &done, self.snaps()).zip(usual);
        work.find(|((of, _), _)| *of == a).map_or(0.0, |((_, his), &usual)| if usual > 0.0 { his / usual } else { 0.0 })
    }

    /// Each kind of work and how often he did it a snap.
    pub fn shares(&self) -> impl Iterator<Item = (Job, f64)> + '_ {
        let n = f64::from(self.snaps).max(1.0);
        jobs_at(self.at).iter().zip(self.done).map(move |(&j, x)| (j, f64::from(x) / n))
    }
}

/// One man's part of his team's practice, for `deal`.
pub struct Rep {
    pub pos: Position,
    pub count: Count,
    /// How often he does each kind of work beside the usual man (`role`).
    pub role: [f64; JOBS],
}

/// How many times as often as the `usual` man a man does each kind of work
/// at `pos`, by his log. 1 all round before he has played.
pub fn role(pos: Position, log: Option<&Log>, usual: &[f64; JOBS]) -> [f64; JOBS] {
    let log = log.and_then(|l| l.at(pos));
    std::array::from_fn(|j| {
        let (done, snaps) = log.map_or((0.0, 0.0), |l| (f64::from(l.done[j]), l.snaps()));
        if usual[j] > 0.0 { (SYSTEM_SNAPS * usual[j] + done) / ((SYSTEM_SNAPS + snaps) * usual[j]) } else { 1.0 }
    })
}

/// A team's practice, dealt out by role: what its periods ran at a spot
/// stays what it was, and each man there gets of it what he does on
/// Saturday or Sunday. The back who runs inside takes the inside runs and
/// the one who catches the targets, whoever lined up first when the practice
/// ran. `team` is one team's men in a fixed order.
pub fn deal(team: &mut [Rep]) {
    for pos in Position::ALL {
        for j in 0..jobs_at(pos).len() {
            let there = |r: &&Rep| r.pos == pos;
            let ran: f64 = team.iter().filter(there).map(|r| f64::from(r.count.done[j])).sum();
            let asks: f64 = team.iter().filter(there).map(|r| f64::from(r.count.snaps) * r.role[j]).sum();
            if ran > 0.0 && asks > 0.0 {
                for r in team.iter_mut().filter(|r| r.pos == pos) {
                    r.count.done[j] = (ran * f64::from(r.count.snaps) * r.role[j] / asks) as f32;
                }
            }
        }
    }
}

/// Which systems a man's side can run: the offense's, or the defense's
/// front with its shell.
pub const SYSTEMS: usize = 8;

/// A side's system as a player keeps it (`FocusHistory::system`): 0 unknown.
pub fn system(pos: Position, off: crate::game::OffScheme, front: crate::game::Front, shell: crate::game::Shell) -> u8 {
    if pos.is_specialist() {
        0
    } else if offense(pos) {
        1 + off as u8
    } else {
        1 + 4 * front as u8 + shell as u8
    }
}

/// A skill, and how much of it each kind of work at a spot trains.
type Trained = (Attr, [f64; JOBS]);

/// The skills of a spot that some kind of work there trains, with each kind's
/// share, so a snap's work reads in one pass. The rest of what a spot is
/// taught (football IQ, talking on the field) comes with every snap.
/// Physicality stands beside them, by the hits (`contact`): no drill moves
/// it, his plays do (`lived`).
static TRAINED: LazyLock<[Vec<Trained>; POSITION_COUNT]> = LazyLock::new(|| {
    Position::ALL.map(|pos| {
        let row = |a: Attr| {
            let mut by = [0.0; JOBS];
            for (x, &job) in by.iter_mut().zip(jobs_at(pos)) {
                *x = match a {
                    Attr::Physicality => contact(pos, job),
                    _ => teaches(job).iter().find(|t| t.0 == a).map_or(0.0, |t| t.1),
                };
            }
            by.iter().any(|&x| x > 0.0).then_some((a, by))
        };
        Attr::ALL.into_iter().filter(|&a| a == Attr::Physicality || taught_at(pos, a)).filter_map(row).collect()
    })
});

/// The skills a spot's work trains, and how much of each a snap of `done`
/// gave.
pub fn trains(pos: Position, done: &[f64; JOBS], snaps: f64) -> impl Iterator<Item = (Attr, f64)> {
    let n = snaps.max(1.0);
    TRAINED[pos.index()].iter().map(move |(a, by)| (*a, done.iter().zip(by).map(|(d, t)| d * t).sum::<f64>() / n))
}

/// The levels as `data/job_mix.csv` and the table read from it order them.
const LEVELS: [Level; 5] = [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL];

/// What the usual man does, by level and spot: how often a snap he does each
/// kind of work, and the work a snap that teaches each skill what a usual
/// year does. The second stands for each system too: what its staff asks of
/// the usual man there. Read on seasons of the test league (`job_mix fit`,
/// which writes the file), so that the regulars of a level learn as much of
/// every skill as when everybody learned the same: one more, one less.
struct Mix {
    jobs: [[[f64; JOBS]; POSITION_COUNT]; 5],
    /// By level, spot and system (0 the level's usual), in `TRAINED`'s order.
    skills: Vec<[Vec<f64>; SYSTEMS + 1]>,
}

static MIX: LazyLock<Mix> = LazyLock::new(|| {
    let mut m = Mix {
        jobs: [[[0.0; JOBS]; POSITION_COUNT]; 5],
        skills: vec![std::array::from_fn(|_| Vec::new()); 5 * POSITION_COUNT],
    };
    for line in include_str!("../../data/job_mix.csv").lines().skip(1).filter(|l| !l.is_empty()) {
        let mut it = line.split(',');
        let mut at = |place: &dyn Fn(&str) -> Option<usize>| it.next().and_then(place).expect("a job mix row's place");
        let level = at(&|x| LEVELS.iter().position(|l| l.name() == x));
        let pos = at(&|x| Position::ALL.iter().position(|p| p.name() == x));
        let system = at(&|x| x.parse().ok());
        let jobs = it.next() == Some("jobs");
        let of = |name: &str| {
            let cell = it.clone().find_map(|x| x.split_once('=').filter(|c| c.0 == name));
            cell.map_or(0.0, |c| c.1.parse().expect("a job mix number"))
        };
        if jobs {
            for (x, job) in m.jobs[level][pos].iter_mut().zip(jobs_at(Position::ALL[pos])) {
                *x = of(&format!("{job:?}"));
            }
        } else {
            let row = TRAINED[pos].iter().map(|(a, _)| of(&format!("{a:?}"))).collect();
            m.skills[level * POSITION_COUNT + pos][system] = row;
        }
    }
    // A system nobody at the level runs asks what the usual one does.
    for rows in &mut m.skills {
        let usual = rows[0].clone();
        rows[1..].iter_mut().filter(|r| r.is_empty()).for_each(|r| r.clone_from(&usual));
    }
    m
});

/// How often a snap the usual man of a level does each kind of work.
pub fn usual(level: Level, pos: Position) -> &'static [f64; JOBS] {
    &MIX.jobs[level as usize][pos.index()]
}

/// How much each skill gets of what he is taught, by how much what he does
/// uses it: 1 what the usual man of his level and spot learns, nothing for
/// one he never uses and up to `MOST` for one he uses all the time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Uses([f32; ATTRIBUTE_COUNT]);

impl Default for Uses {
    fn default() -> Self {
        Uses([1.0; ATTRIBUTE_COUNT])
    }
}

/// The part of a practice week that is the same for every man of a room:
/// the drills his position does together, a quarter of the coached minutes
/// of the usual weeks (`plan::neutral`: 15% to 34% by the time of year).
/// Everything else he learns follows what he does. A starter's games come on
/// top, so for him it is a fifth. Proposed, not confirmed.
pub const SAME: f64 = 0.25;

/// The most a skill can get, against what the usual man's work gives it, by
/// `worth`. The research's curve (`docs/design/gen-2/development.md`, E1)
/// had 2 here: it counted a season's plays, where a passer could throw one
/// call four times as often. A man's use is read a snap here, so more plays
/// of the same kind already buy nothing, and every point past 70 already
/// costs more (`open_learning`): at 2 a back thrown to six times as often as
/// another came out three points better at catching after three seasons,
/// less than half of what one focus gives. At 4 a man's role moves the
/// skills it is about as far as a focus does, 12 points against 11 after
/// three years as a college starter (`tests`,
/// `his_role_moves_him_as_far_as_a_focus`). To a pro in his middle twenties
/// one more usual man's use of a skill is worth 0.9 points a year then, where
/// twenty years of real ones say 1.7, give or take 3.1
/// (`docs/trials/playstyle-growth.md`). Proposed, not confirmed.
pub const MOST: f64 = 4.0;

/// What using a skill `x` times as much as the usual man teaches of it.
/// Nothing comes of never using it, half the plays teach a bit more than
/// half, twice the plays 1.6 times as much and four times the plays 2.3.
pub fn worth(x: f64) -> f64 {
    MOST * x / (MOST - 1.0 + x)
}

/// What a man's work teaches him of a skill: his plays, and the practice
/// week with the drills everybody at his spot does in it (`SAME`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lesson {
    pub practice: f64,
    pub games: f64,
}

/// What a man learns from what he does: his staff's system and what he did
/// lately, a snap of it against the usual man's. What he does at another
/// spot, against the usual man there, comes on top for the skills both use.
pub fn uses(level: Level, pos: Position, system: u8, log: Option<&Log>) -> Uses {
    let mut out = Uses::default();
    if !counts() {
        return out;
    }
    let rows = &MIX.skills[level as usize * POSITION_COUNT + pos.index()];
    let (usual, asked) = (&rows[0], rows.get(usize::from(system)).unwrap_or(&rows[0]));
    let (mut done, mut snaps) = ([0.0; JOBS], 0.0);
    if let Some(l) = log.and_then(|l| l.at(pos)) {
        (done, snaps) = (l.done.map(f64::from), l.snaps());
    }
    // As much of it as he plays there for every snap at his own spot, and all
    // of it at most.
    let across = |a: Attr| {
        let there = log.into_iter().flat_map(|l| l.across(pos));
        there.map(|l| l.times(level, a) * (l.snaps() / snaps.max(1.0)).min(1.0)).sum::<f64>()
    };
    // How often he hits somebody goes by all his snaps: `lived` counts the
    // ones he takes at both spots.
    let every_snap = |own: f64| {
        let n = SYSTEM_SNAPS + snaps;
        let there = log.into_iter().flat_map(|l| l.across(pos)).filter(|l| !l.at.is_specialist());
        let (hits, all) = there
            .fold((own * n, n), |(h, all), l| (h + l.times(level, Attr::Physicality) * l.snaps(), all + l.snaps()));
        hits / all
    };
    for (k, (a, his)) in trains(pos, &done, 1.0).enumerate() {
        let (Some(&usual), Some(&asked)) = (usual.get(k), asked.get(k)) else { return out };
        if usual > 0.0 {
            let own = (SYSTEM_SNAPS * asked + his) / (SYSTEM_SNAPS + snaps);
            let own = own / usual;
            let x = if a == Attr::Physicality { every_snap(own) } else { own + across(a) };
            out.0[a.index()] = worth(x) as f32;
        }
    }
    out
}

/// The measure's switch: `AFM_PLAYSTYLE=off` teaches every man of a spot the
/// same, whatever he does on the field, to read the league beside it.
/// Tooling only.
fn counts() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var("AFM_PLAYSTYLE").map_or(true, |v| v != "off"));
    *ON
}

impl Uses {
    /// 1 as much as the usual man of his level and spot.
    pub fn of(&self, a: Attr) -> f64 {
        f64::from(self.0[a.index()])
    }

    /// How many times as often as the usual man he uses it (`worth` the
    /// other way round).
    pub fn times(&self, a: Attr) -> f64 {
        let u = self.of(a);
        u * (MOST - 1.0) / (MOST - u)
    }

    pub fn lesson(&self, a: Attr) -> Lesson {
        let games = self.of(a);
        Lesson { practice: SAME + (1.0 - SAME) * games, games }
    }

    /// His own, at his level, under his staff's system. All 1 outside an
    /// open career.
    pub fn read(p: &Player) -> Uses {
        match p.learning {
            Some(l) => uses(level_now(p).unwrap_or(Level::HS), p.position, l.system(), p.jobs.as_deref()),
            None => Uses::default(),
        }
    }
}

/// Another spot a man also plays: a small high school's best athletes on
/// both sides of the ball, its receiver who kicks, and the rare college man
/// who starts at corner and at receiver. It teaches him what his own spot
/// doesn't.
#[derive(Clone, Copy, Debug)]
pub struct Second {
    pub pos: Position,
    uses: Uses,
    /// Of all the snaps he took lately, the part he took there.
    pub part: f64,
    /// The same of his snaps from scrimmage, the ones a game's lessons are
    /// counted by (`training::reps_land`). Nothing for kicks: a kicker's
    /// games add nothing to his year.
    pub games: f64,
    /// How much of that room's practice he gets: as much as he plays there
    /// for every snap at his own spot, and all of it at most. A team whose
    /// men play both ways runs its offense and then its defense.
    practice: f64,
}

impl Second {
    /// None for a man who plays one way, and outside an open career.
    pub fn read(p: &Player) -> Vec<Second> {
        let Some(log) = p.learning.and(p.jobs.as_deref()) else { return Vec::new() };
        let level = level_now(p).unwrap_or(Level::HS);
        let own = log.at(p.position).map_or(0.0, Log::snaps);
        let from_scrimmage = |l: &Log| if l.at.is_specialist() { 0.0 } else { l.snaps() };
        let all = |of: &dyn Fn(&Log) -> f64| {
            log.at(p.position).into_iter().chain(log.across(p.position)).map(of).sum::<f64>().max(1.0)
        };
        let (snaps, scrimmage) = (all(&Log::snaps), all(&from_scrimmage));
        let read = |l: &Log| Second {
            pos: l.at,
            uses: uses(level, l.at, 0, Some(l)),
            part: l.snaps() / snaps,
            games: from_scrimmage(l) / scrimmage,
            practice: (l.snaps() / own.max(1.0)).min(1.0),
        };
        log.across(p.position).map(read).collect()
    }

    /// How often he does each thing there.
    pub fn uses(&self) -> &Uses {
        &self.uses
    }

    /// The skills he learns only there, and how much of each: the snaps he
    /// takes there, and his part of that room's practice.
    pub fn lessons(&self, own: Position) -> impl Iterator<Item = (Attr, Lesson)> + '_ {
        let only = move |a: &Attr| taught_at(self.pos, *a) && !taught_at(own, *a);
        Attr::ALL.into_iter().filter(only).map(|a| {
            let games = self.uses.of(a);
            (a, Lesson { practice: games * self.practice(), games })
        })
    }

    /// His part of that room's days, for what they teach him and for what
    /// time takes from it: as much as he plays there, without the drills the
    /// room does together (`SAME`), since he does his own room's.
    pub fn practice(&self) -> f64 {
        (1.0 - SAME) * self.practice
    }
}

/// A man's playstyle as his page tells it: his kinds of work, how many of a
/// hundred snaps had each and what it is for the usual man of his level, the
/// ones he does most against that man first, and how much of each skill they
/// teach him (1 as much as the usual man learns), most first.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    /// The snaps behind it, games in full and practice at its part. None yet
    /// and he learns what his staff's system asks of his spot.
    pub snaps: f64,
    /// The other spots he plays, and how many of a hundred snaps he takes at
    /// each.
    pub also: Vec<(Position, f64)>,
    pub work: Vec<(Job, f64, f64)>,
    pub skills: Vec<(Attr, f64)>,
}

/// None outside an open career, and for a spot with one kind of work.
pub fn style(p: &Player) -> Option<Style> {
    let level = level_now(p).filter(|_| p.learning.is_some() && !jobs_at(p.position).is_empty())?;
    let log = p.jobs.as_deref().and_then(|l| l.at(p.position));
    let mut work: Vec<(Job, f64, f64)> = log
        .into_iter()
        .flat_map(|l| l.shares().zip(usual(level, p.position)))
        .map(|((job, his), usual)| (job, 100.0 * his, 100.0 * usual))
        .collect();
    work.sort_by(|a, b| (b.1 - b.2).same_cmp(&(a.1 - a.2)));
    let uses = Uses::read(p);
    let mut skills: Vec<(Attr, f64)> =
        trains(p.position, &[0.0; JOBS], 1.0).map(|(a, _)| (a, uses.lesson(a).practice)).collect();
    skills.sort_by(|a, b| b.1.same_cmp(&a.1));
    let also = Second::read(p).iter().map(|s| (s.pos, 100.0 * s.part)).collect();
    Some(Style { snaps: log.map_or(0.0, Log::snaps), also, work, skills })
}

/// Where he plays: this football year, or between two of them the last.
/// None for a boy before his first.
pub fn level_now(p: &Player) -> Option<Level> {
    if p.train.pending() { Some(p.train.level()) } else { p.history.last().map(|y| y.level) }
}

/// The day an open career starts: every college and NFL player has what he
/// did in his last seasons behind him, and his staff's system in front.
pub(crate) fn open_day(w: &mut World) {
    last_season::remember(w);
    meet_systems(w);
}

/// Every Monday each man of an open career has his staff's system in front
/// of him: what his practice asks before he has played a snap in it. A man
/// with no team keeps the last one's. A career from before players kept a
/// log gets its last seasons here, and so does one from the few builds of
/// 26 December 2026 that set a season's games beside a whole year's work,
/// practices too: whole spots began those short.
pub(crate) fn meet_systems(w: &mut World) {
    if w.career.as_ref().is_some_and(|c| !c.logs_begun) {
        last_season::remember(w);
    }
    let of = |i: &Installed| (i.offense(), i.front(), i.shell());
    let schools: Vec<_> = (0..w.high_schools.len())
        .into_par_iter()
        .map(|h| of(&crate::world::hs_year::school_install(w, h, false)))
        .collect();
    let own = w.seat_school().and_then(|h| Some((h, of(&w.plans.hs_install?.1))));
    let (people, programs, clubs) = (&mut w.people, &w.programs, &w.clubs);
    people.par_iter_mut().for_each(|p| {
        let runs = match p.stage {
            Stage::HighSchool | Stage::PrepSchool => {
                own.filter(|x| x.0 == p.hs).map(|x| x.1).or_else(|| schools.get(p.hs).copied())
            }
            Stage::College => p.college.map(|c| of(&programs[c].installed)),
            Stage::Pro => p.pro.as_ref().and_then(|c| clubs.get(c.team?)).map(|c| of(&c.installed)),
            _ => None,
        };
        if let (Some(l), Some((off, front, shell))) = (p.player.learning.as_mut(), runs) {
            l.set_system(system(p.player.position, off, front, shell));
        }
    });
}
