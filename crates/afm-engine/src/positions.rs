//! Positions, what each one needs, and how a player's overall at a position is computed.

use std::sync::LazyLock;

use crate::attributes::{ATTRIBUTE_COUNT, Attr, Attributes};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Position {
    QB,
    RB,
    WR,
    TE,
    OT,
    IOL,
    EDGE,
    DT,
    LB,
    CB,
    S,
    K,
    P,
    /// Long snapper (fix list 1.7): his snapping trait is his job.
    LS,
}

pub const POSITION_COUNT: usize = 14;

impl Position {
    pub const ALL: [Position; POSITION_COUNT] = [
        Position::QB,
        Position::RB,
        Position::WR,
        Position::TE,
        Position::OT,
        Position::IOL,
        Position::EDGE,
        Position::DT,
        Position::LB,
        Position::CB,
        Position::S,
        Position::K,
        Position::P,
        Position::LS,
    ];

    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        ["QB", "RB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S", "K", "P", "LS"][self as usize]
    }

    pub fn profile(self) -> &'static PositionProfile {
        &POSITION_PROFILES[self as usize]
    }

    /// Kickers, punters and long snappers.
    #[inline]
    pub fn is_specialist(self) -> bool {
        matches!(self, Position::K | Position::P | Position::LS)
    }

    /// Kickers and punters: the specialists judged by their leg.
    #[inline]
    pub fn kicks(self) -> bool {
        matches!(self, Position::K | Position::P)
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

pub struct PositionProfile {
    /// Relative importance of each attribute to the position's overall rating.
    pub weights: &'static [(Attr, f64)],
    /// Attribute shape of an elite player at the position. Ceilings are drawn by
    /// scaling this shape to the player's talent, so a great guard is strong and
    /// slow while a great corner is fast and light. Unlisted attributes are 45.
    pub elite_shape: &'static [(Attr, f64)],
    /// Years added to the decline age of what he has learned (quarterbacks
    /// and specialists last longer).
    pub aging_offset: f64,
    /// Years added to the decline age of his body (`Attr::fades_with_body`).
    /// Set on real careers (`data/real-world/nfl_ageing.json`): a back's
    /// legs go when a receiver's do, and what his carries take comes on top
    /// (`wear`). Until 2026-12-26 they went a year and a half sooner.
    pub body_aging_offset: f64,
    /// Relative chance of injury per season (1 = league average).
    pub injury_risk: f64,
    /// Share of high school players listed at the position.
    pub share: f64,
}

const DEFAULT_SHAPE: f64 = 45.0;

use Attr::*;

/// Indexed by `Position`. Weights follow what real scouts grade at each
/// position (the SIS critical and positional factors, team grading sheets,
/// Brandt, Gabriel); each player also carries the few traits every position
/// grades (football IQ, discipline, concentration, toughness, motor,
/// competitiveness). Proposed, not confirmed: the numbers themselves.
pub const POSITION_PROFILES: [PositionProfile; POSITION_COUNT] = [
    // QB
    PositionProfile {
        weights: &[
            (ShortAccuracy, 2.0),
            (MediumAccuracy, 2.0),
            (DeepAccuracy, 1.2),
            (Touch, 0.8),
            (ArmStrength, 2.2),
            (QuickRelease, 1.0),
            (Footwork, 0.8),
            (ThrowOnMove, 0.8),
            (PocketPresence, 2.0),
            (Decisions, 2.5),
            (FootballIq, 1.5),
            (PlayRecognition, 1.5),
            (Anticipation, 1.2),
            (Composure, 1.5),
            (EyeManipulation, 0.6),
            (BallHandling, 0.4),
            (BallSecurity, 0.3),
            (Communication, 0.3),
            (Concentration, 0.3),
            (Speed, 0.4),
            (Agility, 0.3),
            (Elusiveness, 0.2),
        ],
        elite_shape: &[
            (ShortAccuracy, 96.0),
            (MediumAccuracy, 95.0),
            (DeepAccuracy, 92.0),
            (Touch, 92.0),
            (ArmStrength, 94.0),
            (QuickRelease, 92.0),
            (Footwork, 92.0),
            (ThrowOnMove, 88.0),
            (PocketPresence, 95.0),
            (Decisions, 96.0),
            (FootballIq, 96.0),
            (PlayRecognition, 94.0),
            (Anticipation, 94.0),
            (Composure, 95.0),
            (EyeManipulation, 90.0),
            (BallHandling, 88.0),
            (BallSecurity, 72.0),
            (Communication, 90.0),
            (Concentration, 90.0),
            (Discipline, 75.0),
            (Toughness, 82.0),
            (Motor, 60.0),
            (Competitiveness, 85.0),
            (Physicality, 50.0),
            (Speed, 72.0),
            (Acceleration, 74.0),
            (Agility, 75.0),
            (Strength, 60.0),
            (Balance, 72.0),
            (Flexibility, 70.0),
            (Jumping, 60.0),
            (Stamina, 80.0),
            (BallCarrierVision, 70.0),
            (Elusiveness, 68.0),
            (LegDrive, 50.0),
        ],
        aging_offset: 3.0,
        body_aging_offset: 1.5,
        injury_risk: 0.7,
        share: 0.06,
    },
    // RB
    PositionProfile {
        weights: &[
            (Speed, 2.5),
            (Acceleration, 2.5),
            (Agility, 2.0),
            (Balance, 2.0),
            (Flexibility, 0.4),
            (Elusiveness, 2.5),
            (BallCarrierVision, 3.0),
            (LegDrive, 1.5),
            (BallSecurity, 1.5),
            (Strength, 0.8),
            (Catching, 1.0),
            (BallTracking, 0.2),
            (RouteRunning, 0.5),
            (PassBlocking, 0.6),
            (FootballIq, 0.8),
            (Decisions, 0.2),
            (Toughness, 0.6),
            (Concentration, 0.3),
            (Competitiveness, 0.3),
            (Motor, 0.3),
            (Discipline, 0.2),
            (Stamina, 0.4),
        ],
        elite_shape: &[
            (Speed, 94.0),
            (Acceleration, 95.0),
            (Agility, 95.0),
            (Balance, 94.0),
            (Flexibility, 88.0),
            (Elusiveness, 95.0),
            (BallCarrierVision, 94.0),
            (LegDrive, 92.0),
            (BallSecurity, 92.0),
            (Strength, 82.0),
            (Catching, 80.0),
            (BallTracking, 72.0),
            (RouteRunning, 72.0),
            (PassBlocking, 72.0),
            (ContestedCatch, 60.0),
            (BodyControl, 75.0),
            (Release, 60.0),
            (BlockingInSpace, 60.0),
            (Anchor, 60.0),
            (HandUse, 55.0),
            (FootballIq, 85.0),
            (Decisions, 78.0),
            (Anticipation, 70.0),
            (PlayRecognition, 62.0),
            (Toughness, 90.0),
            (Concentration, 78.0),
            (Competitiveness, 88.0),
            (Motor, 82.0),
            (Discipline, 70.0),
            (Composure, 75.0),
            (Physicality, 78.0),
            (Communication, 50.0),
            (Jumping, 80.0),
            (Stamina, 85.0),
        ],
        aging_offset: -2.5,
        body_aging_offset: 0.0,
        injury_risk: 1.4,
        share: 0.09,
    },
    // WR
    PositionProfile {
        weights: &[
            (Catching, 3.0),
            (RouteRunning, 3.0),
            (Release, 1.5),
            (Speed, 2.5),
            (Acceleration, 1.8),
            (Agility, 1.2),
            (BallTracking, 1.5),
            (ContestedCatch, 1.2),
            (BodyControl, 1.0),
            (Jumping, 0.6),
            (Elusiveness, 0.8),
            (BallCarrierVision, 0.4),
            (Balance, 0.4),
            (Flexibility, 0.4),
            (BallSecurity, 0.3),
            (BlockingInSpace, 0.4),
            (FootballIq, 1.0),
            (Concentration, 0.6),
            (Competitiveness, 0.4),
            (Toughness, 0.3),
            (Motor, 0.2),
            (Discipline, 0.2),
            (Stamina, 0.3),
        ],
        elite_shape: &[
            (Catching, 95.0),
            (RouteRunning, 95.0),
            (Release, 93.0),
            (Speed, 95.0),
            (Acceleration, 94.0),
            (Agility, 93.0),
            (BallTracking, 94.0),
            (ContestedCatch, 92.0),
            (BodyControl, 93.0),
            (Jumping, 90.0),
            (Elusiveness, 88.0),
            (BallCarrierVision, 82.0),
            (Balance, 85.0),
            (Flexibility, 88.0),
            (BallSecurity, 80.0),
            (BlockingInSpace, 70.0),
            (LegDrive, 65.0),
            (Strength, 62.0),
            (FootballIq, 88.0),
            (Anticipation, 75.0),
            (PlayRecognition, 72.0),
            (Decisions, 70.0),
            (Concentration, 90.0),
            (Competitiveness, 88.0),
            (Toughness, 80.0),
            (Motor, 78.0),
            (Discipline, 72.0),
            (Composure, 80.0),
            (Physicality, 60.0),
            (Stamina, 85.0),
        ],
        aging_offset: 0.0,
        body_aging_offset: 0.0,
        injury_risk: 1.0,
        share: 0.15,
    },
    // TE
    PositionProfile {
        weights: &[
            (Catching, 2.2),
            (RouteRunning, 1.6),
            (RunBlocking, 2.0),
            (BlockingInSpace, 0.8),
            (PassBlocking, 0.8),
            (HandUse, 0.6),
            (Anchor, 0.3),
            (Strength, 1.4),
            (Speed, 1.2),
            (Acceleration, 0.6),
            (Agility, 0.4),
            (Balance, 0.5),
            (ContestedCatch, 0.8),
            (Release, 0.6),
            (BallTracking, 0.5),
            (BodyControl, 0.4),
            (LegDrive, 0.3),
            (FootballIq, 1.0),
            (Concentration, 0.4),
            (Toughness, 0.5),
            (Physicality, 0.3),
            (Competitiveness, 0.3),
            (Motor, 0.3),
            (Discipline, 0.3),
            (Stamina, 0.3),
        ],
        elite_shape: &[
            (Catching, 92.0),
            (RouteRunning, 88.0),
            (RunBlocking, 88.0),
            (BlockingInSpace, 84.0),
            (PassBlocking, 82.0),
            (HandUse, 84.0),
            (Anchor, 80.0),
            (Strength, 86.0),
            (Speed, 84.0),
            (Acceleration, 84.0),
            (Agility, 80.0),
            (Balance, 86.0),
            (Flexibility, 72.0),
            (ContestedCatch, 90.0),
            (Release, 82.0),
            (BallTracking, 86.0),
            (BodyControl, 84.0),
            (LegDrive, 84.0),
            (BallSecurity, 78.0),
            (Elusiveness, 65.0),
            (BallCarrierVision, 72.0),
            (FootballIq, 90.0),
            (PlayRecognition, 70.0),
            (Anticipation, 72.0),
            (Decisions, 70.0),
            (Concentration, 86.0),
            (Toughness, 88.0),
            (Physicality, 85.0),
            (Competitiveness, 86.0),
            (Motor, 82.0),
            (Discipline, 74.0),
            (Composure, 78.0),
            (Jumping, 82.0),
            (Stamina, 85.0),
        ],
        aging_offset: 0.5,
        body_aging_offset: 0.5,
        injury_risk: 1.1,
        share: 0.06,
    },
    // OT
    PositionProfile {
        weights: &[
            (PassBlocking, 3.5),
            (RunBlocking, 2.0),
            (HandUse, 1.6),
            (Anchor, 1.4),
            (Strength, 1.6),
            (Balance, 1.0),
            (Flexibility, 0.8),
            (Agility, 1.0),
            (Acceleration, 0.4),
            (BlockingInSpace, 0.6),
            (FootballIq, 1.2),
            (Discipline, 0.6),
            (Concentration, 0.5),
            (Toughness, 0.3),
            (Physicality, 0.3),
            (Competitiveness, 0.3),
            (Motor, 0.3),
            (Stamina, 0.3),
        ],
        elite_shape: &[
            (PassBlocking, 96.0),
            (RunBlocking, 92.0),
            (HandUse, 94.0),
            (Anchor, 94.0),
            (Strength, 94.0),
            (Balance, 92.0),
            (Flexibility, 82.0),
            (Agility, 76.0),
            (Acceleration, 72.0),
            (Speed, 58.0),
            (BlockingInSpace, 82.0),
            (ShotgunSnap, 55.0),
            (FootballIq, 92.0),
            (PlayRecognition, 75.0),
            (Anticipation, 80.0),
            (Communication, 70.0),
            (Discipline, 85.0),
            (Concentration, 88.0),
            (Composure, 80.0),
            (Toughness, 86.0),
            (Physicality, 88.0),
            (Competitiveness, 86.0),
            (Motor, 82.0),
            (Stamina, 85.0),
        ],
        aging_offset: 1.5,
        body_aging_offset: 1.5,
        injury_risk: 0.9,
        share: 0.09,
    },
    // IOL
    PositionProfile {
        weights: &[
            (RunBlocking, 3.2),
            (PassBlocking, 2.4),
            (Anchor, 1.8),
            (HandUse, 1.5),
            (Strength, 2.0),
            (Balance, 1.0),
            (Flexibility, 0.4),
            (Agility, 0.4),
            (Acceleration, 0.3),
            (BlockingInSpace, 0.8),
            (FootballIq, 1.4),
            (Communication, 0.4),
            (Discipline, 0.5),
            (Concentration, 0.4),
            (Physicality, 0.4),
            (Toughness, 0.3),
            (Competitiveness, 0.3),
            (Motor, 0.3),
            (Stamina, 0.3),
        ],
        elite_shape: &[
            (RunBlocking, 96.0),
            (PassBlocking, 92.0),
            (Anchor, 95.0),
            (HandUse, 93.0),
            (Strength, 96.0),
            (Balance, 92.0),
            (Flexibility, 74.0),
            (Agility, 68.0),
            (Acceleration, 66.0),
            (Speed, 55.0),
            (BlockingInSpace, 82.0),
            (ShotgunSnap, 72.0),
            (LongSnapping, 50.0),
            (FootballIq, 92.0),
            (PlayRecognition, 78.0),
            (Anticipation, 80.0),
            (Communication, 85.0),
            (Discipline, 86.0),
            (Concentration, 88.0),
            (Composure, 80.0),
            (Physicality, 92.0),
            (Toughness, 88.0),
            (Competitiveness, 86.0),
            (Motor, 84.0),
            (Stamina, 85.0),
        ],
        aging_offset: 1.5,
        body_aging_offset: 1.5,
        injury_risk: 0.9,
        share: 0.13,
    },
    // EDGE
    PositionProfile {
        weights: &[
            (PowerRush, 2.2),
            (FinesseRush, 2.4),
            (HandUse, 1.4),
            (BlockShedding, 1.8),
            (Anchor, 0.6),
            (Acceleration, 2.2),
            (Speed, 1.5),
            (Flexibility, 1.6),
            (Strength, 1.2),
            (Agility, 0.6),
            (Balance, 0.5),
            (Tackling, 1.0),
            (Pursuit, 0.6),
            (Traffic, 0.2),
            (ZoneCoverage, 0.2),
            (PlayRecognition, 1.0),
            (Anticipation, 0.8),
            (FootballIq, 0.4),
            (Motor, 1.0),
            (Discipline, 0.4),
            (Competitiveness, 0.4),
            (Toughness, 0.3),
            (Physicality, 0.3),
            (Stamina, 0.4),
        ],
        elite_shape: &[
            (PowerRush, 94.0),
            (FinesseRush, 95.0),
            (HandUse, 93.0),
            (BlockShedding, 92.0),
            (Anchor, 85.0),
            (Acceleration, 93.0),
            (Speed, 86.0),
            (Flexibility, 92.0),
            (Strength, 88.0),
            (Agility, 82.0),
            (Balance, 86.0),
            (Tackling, 86.0),
            (Pursuit, 86.0),
            (Traffic, 75.0),
            (ZoneCoverage, 60.0),
            (Blitzing, 60.0),
            (PlayRecognition, 88.0),
            (Anticipation, 90.0),
            (FootballIq, 82.0),
            (Concentration, 80.0),
            (Composure, 75.0),
            (Motor, 92.0),
            (Discipline, 78.0),
            (Competitiveness, 90.0),
            (Toughness, 86.0),
            (Physicality, 88.0),
            (Stamina, 82.0),
        ],
        aging_offset: 0.0,
        body_aging_offset: 0.0,
        injury_risk: 1.0,
        share: 0.08,
    },
    // DT
    PositionProfile {
        weights: &[
            (BlockShedding, 2.6),
            (Anchor, 2.2),
            (Strength, 2.4),
            (PowerRush, 1.6),
            (FinesseRush, 1.0),
            (HandUse, 1.6),
            (Acceleration, 1.0),
            (Agility, 0.4),
            (Balance, 0.6),
            (Flexibility, 0.3),
            (Tackling, 1.0),
            (Traffic, 0.6),
            (Pursuit, 0.3),
            (PlayRecognition, 1.0),
            (Anticipation, 0.6),
            (FootballIq, 0.4),
            (Motor, 0.8),
            (Physicality, 0.4),
            (Discipline, 0.3),
            (Toughness, 0.3),
            (Competitiveness, 0.3),
            (Stamina, 0.4),
        ],
        elite_shape: &[
            (BlockShedding, 95.0),
            (Anchor, 96.0),
            (Strength, 97.0),
            (PowerRush, 92.0),
            (FinesseRush, 86.0),
            (HandUse, 93.0),
            (Acceleration, 80.0),
            (Speed, 66.0),
            (Agility, 66.0),
            (Balance, 90.0),
            (Flexibility, 70.0),
            (Tackling, 86.0),
            (Traffic, 86.0),
            (Pursuit, 76.0),
            (PlayRecognition, 88.0),
            (Anticipation, 86.0),
            (FootballIq, 84.0),
            (Concentration, 80.0),
            (Composure, 75.0),
            (Motor, 90.0),
            (Physicality, 92.0),
            (Discipline, 78.0),
            (Toughness, 88.0),
            (Competitiveness, 88.0),
            (Stamina, 78.0),
        ],
        aging_offset: 0.5,
        body_aging_offset: 0.5,
        injury_risk: 1.0,
        share: 0.08,
    },
    // LB
    PositionProfile {
        weights: &[
            (Tackling, 2.4),
            (PlayRecognition, 2.4),
            (Pursuit, 1.4),
            (Traffic, 1.2),
            (BlockShedding, 1.0),
            (Anchor, 0.3),
            (HandUse, 0.4),
            (ZoneCoverage, 1.4),
            (ManCoverage, 0.6),
            (Blitzing, 0.6),
            (Disguise, 0.2),
            (ContestedCatch, 0.2),
            (BallTracking, 0.2),
            (Speed, 1.5),
            (Acceleration, 0.8),
            (Agility, 0.6),
            (Strength, 0.6),
            (Balance, 0.3),
            (Flexibility, 0.3),
            (FootballIq, 1.4),
            (Anticipation, 0.8),
            (Communication, 0.6),
            (Decisions, 0.4),
            (Discipline, 0.5),
            (Concentration, 0.3),
            (Motor, 0.6),
            (Physicality, 0.5),
            (Toughness, 0.4),
            (Competitiveness, 0.4),
            (Stamina, 0.4),
        ],
        elite_shape: &[
            (Tackling, 95.0),
            (PlayRecognition, 95.0),
            (Pursuit, 92.0),
            (Traffic, 92.0),
            (BlockShedding, 86.0),
            (Anchor, 80.0),
            (HandUse, 82.0),
            (ZoneCoverage, 86.0),
            (ManCoverage, 76.0),
            (Blitzing, 86.0),
            (Disguise, 78.0),
            (ContestedCatch, 70.0),
            (BallTracking, 72.0),
            (PowerRush, 70.0),
            (FinesseRush, 68.0),
            (Catching, 65.0),
            (Speed, 88.0),
            (Acceleration, 88.0),
            (Agility, 84.0),
            (Strength, 82.0),
            (Balance, 85.0),
            (Flexibility, 76.0),
            (Jumping, 78.0),
            (FootballIq, 94.0),
            (Anticipation, 92.0),
            (Communication, 90.0),
            (Decisions, 86.0),
            (Composure, 80.0),
            (Discipline, 86.0),
            (Concentration, 85.0),
            (Motor, 92.0),
            (Physicality, 92.0),
            (Toughness, 90.0),
            (Competitiveness, 90.0),
            (Stamina, 88.0),
        ],
        aging_offset: 0.0,
        body_aging_offset: 0.0,
        injury_risk: 1.1,
        share: 0.1,
    },
    // CB
    PositionProfile {
        weights: &[
            (ManCoverage, 2.6),
            (ZoneCoverage, 1.8),
            (Press, 1.2),
            (Speed, 2.5),
            (Acceleration, 1.4),
            (Agility, 1.4),
            (Flexibility, 1.0),
            (Balance, 0.3),
            (Jumping, 0.5),
            (BallTracking, 0.8),
            (ContestedCatch, 1.0),
            (Catching, 0.3),
            (Disguise, 0.4),
            (Tackling, 0.6),
            (Pursuit, 0.3),
            (Blitzing, 0.1),
            (PlayRecognition, 1.0),
            (Anticipation, 1.0),
            (FootballIq, 0.6),
            (Composure, 0.4),
            (Discipline, 0.5),
            (Concentration, 0.4),
            (Competitiveness, 0.4),
            (Toughness, 0.2),
            (Motor, 0.2),
            (Physicality, 0.2),
            (Stamina, 0.3),
        ],
        elite_shape: &[
            (ManCoverage, 96.0),
            (ZoneCoverage, 92.0),
            (Press, 92.0),
            (Speed, 96.0),
            (Acceleration, 95.0),
            (Agility, 95.0),
            (Flexibility, 95.0),
            (Balance, 86.0),
            (Jumping, 90.0),
            (BallTracking, 92.0),
            (ContestedCatch, 90.0),
            (Catching, 78.0),
            (Disguise, 86.0),
            (Tackling, 76.0),
            (Pursuit, 84.0),
            (Blitzing, 72.0),
            (Traffic, 60.0),
            (Strength, 60.0),
            (Elusiveness, 75.0),
            (BallCarrierVision, 72.0),
            (BallSecurity, 65.0),
            (PlayRecognition, 90.0),
            (Anticipation, 92.0),
            (FootballIq, 88.0),
            (Decisions, 80.0),
            (Composure, 90.0),
            (Discipline, 82.0),
            (Concentration, 88.0),
            (Competitiveness, 90.0),
            (Toughness, 76.0),
            (Motor, 80.0),
            (Physicality, 72.0),
            (Stamina, 88.0),
        ],
        aging_offset: -0.5,
        body_aging_offset: -0.5,
        injury_risk: 1.0,
        share: 0.1,
    },
    // S
    PositionProfile {
        weights: &[
            (ZoneCoverage, 2.2),
            (ManCoverage, 1.0),
            (Press, 0.3),
            (Disguise, 0.8),
            (PlayRecognition, 2.0),
            (Anticipation, 1.0),
            (Tackling, 1.6),
            (Pursuit, 1.0),
            (Traffic, 0.3),
            (Blitzing, 0.3),
            (BallTracking, 0.8),
            (ContestedCatch, 0.6),
            (Speed, 2.0),
            (Acceleration, 0.8),
            (Agility, 0.6),
            (Flexibility, 0.4),
            (Balance, 0.3),
            (Jumping, 0.3),
            (FootballIq, 1.0),
            (Communication, 0.6),
            (Decisions, 0.3),
            (Discipline, 0.4),
            (Concentration, 0.3),
            (Motor, 0.4),
            (Physicality, 0.4),
            (Toughness, 0.3),
            (Competitiveness, 0.3),
            (Stamina, 0.3),
        ],
        elite_shape: &[
            (ZoneCoverage, 95.0),
            (ManCoverage, 85.0),
            (Press, 78.0),
            (Disguise, 92.0),
            (PlayRecognition, 95.0),
            (Anticipation, 94.0),
            (Tackling, 88.0),
            (Pursuit, 92.0),
            (Traffic, 80.0),
            (Blitzing, 82.0),
            (BallTracking, 92.0),
            (ContestedCatch, 88.0),
            (Catching, 72.0),
            (Speed, 92.0),
            (Acceleration, 92.0),
            (Agility, 88.0),
            (Flexibility, 86.0),
            (Balance, 86.0),
            (Jumping, 86.0),
            (Strength, 70.0),
            (FootballIq, 92.0),
            (Communication, 90.0),
            (Decisions, 88.0),
            (Composure, 85.0),
            (Discipline, 86.0),
            (Concentration, 86.0),
            (Motor, 88.0),
            (Physicality, 88.0),
            (Toughness, 86.0),
            (Competitiveness, 88.0),
            (Stamina, 88.0),
        ],
        aging_offset: -0.5,
        body_aging_offset: -0.5,
        injury_risk: 1.0,
        share: 0.08,
    },
    // K: the mind is the rest of the job (Raichel, topic 7: "Anyone can kick
    // a ball 50 yards. the mental is the rest").
    PositionProfile {
        weights: &[
            (KickPower, 3.5),
            (ShortKickAccuracy, 2.4),
            (LongKickAccuracy, 2.4),
            (KickTrajectory, 0.8),
            (KickoffTechnique, 1.0),
            (GetOff, 0.5),
            (Composure, 2.2),
            (Concentration, 0.6),
        ],
        elite_shape: &[
            (KickPower, 96.0),
            (ShortKickAccuracy, 97.0),
            (LongKickAccuracy, 95.0),
            (KickTrajectory, 92.0),
            (KickoffTechnique, 92.0),
            (GetOff, 92.0),
            (Composure, 92.0),
            (Concentration, 90.0),
            (PuntPower, 60.0),
            (PuntPlacement, 50.0),
            (FootballIq, 60.0),
            (Discipline, 70.0),
            (Competitiveness, 70.0),
            (Toughness, 50.0),
            (Motor, 40.0),
            (Physicality, 30.0),
            (Tackling, 35.0),
            (Speed, 55.0),
            (Strength, 45.0),
        ],
        // Kick power and accuracy already decline late (from 36 and 37), so specialists need little extra.
        aging_offset: 2.0,
        body_aging_offset: 1.5,
        injury_risk: 0.25,
        share: 0.02,
    },
    // P
    PositionProfile {
        weights: &[
            (PuntPower, 3.5),
            (PuntPlacement, 2.6),
            (GetOff, 1.2),
            (Composure, 1.6),
            (Concentration, 0.6),
            (Catching, 0.4),
        ],
        elite_shape: &[
            (PuntPower, 97.0),
            (PuntPlacement, 94.0),
            (GetOff, 92.0),
            (Composure, 90.0),
            (Concentration, 90.0),
            (Catching, 80.0),
            (KickPower, 70.0),
            (KickoffTechnique, 65.0),
            (ShortKickAccuracy, 55.0),
            (LongKickAccuracy, 50.0),
            (KickTrajectory, 50.0),
            (FootballIq, 60.0),
            (Discipline, 70.0),
            (Competitiveness, 70.0),
            (Toughness, 50.0),
            (Motor, 40.0),
            (Physicality, 30.0),
            (Tackling, 35.0),
            (Speed, 55.0),
            (Strength, 45.0),
        ],
        aging_offset: 2.0,
        body_aging_offset: 1.5,
        injury_risk: 0.25,
        share: 0.02,
    },
    // Long snapper (fix list 1.7). The snap is three quarters of his rating
    // (snapping camps grade the snap first, then size and coverage); he
    // blocks on punts and kicks, then covers. Nobody is created or placed
    // here (share 0): high school snappers play another position, and
    // colleges list them as snappers at signing day, so no elite shape.
    // Aging and injury follow the other specialists.
    PositionProfile {
        weights: &[
            (LongSnapping, 9.0),
            (Strength, 0.8),
            (PassBlocking, 0.8),
            (Anchor, 0.3),
            (Speed, 0.6),
            (Tackling, 0.5),
            (FootballIq, 0.3),
            (Concentration, 0.3),
            (Composure, 0.4),
        ],
        elite_shape: &[],
        aging_offset: 2.0,
        body_aging_offset: 1.5,
        injury_risk: 0.25,
        share: 0.0,
    },
];

/// The lower body's share of a position's strength (physical study item
/// 4b; proposed, not confirmed): the anchor, the drive block, the push and
/// the run after contact are the legs, the hand fight, the press and the
/// stiff arm the upper body.
pub fn lower_share(pos: Position) -> f64 {
    match pos {
        Position::RB | Position::IOL | Position::DT => 0.6,
        Position::OT | Position::LB => 0.55,
        Position::WR | Position::CB => 0.4,
        _ => 0.5,
    }
}

struct Derived {
    /// Normalised weights per position, dense over every attribute.
    weights: [[f64; ATTRIBUTE_COUNT]; POSITION_COUNT],
    elite_shape: [Attributes; POSITION_COUNT],
    elite_shape_overall: [f64; POSITION_COUNT],
    /// The attributes that count at each position, with their weights.
    counts: Vec<Vec<(usize, f64)>>,
}

// Precomputed because overall ratings are evaluated millions of times in a cohort simulation.
static DERIVED: LazyLock<Derived> = LazyLock::new(|| {
    let mut weights = [[0.0; ATTRIBUTE_COUNT]; POSITION_COUNT];
    let mut elite_shape = [Attributes::filled(DEFAULT_SHAPE); POSITION_COUNT];
    let mut elite_shape_overall = [0.0; POSITION_COUNT];
    for pos in Position::ALL {
        let p = pos.profile();
        let total: f64 = p.weights.iter().map(|(_, w)| w).sum();
        for &(a, w) in p.weights {
            weights[pos.index()][a.index()] = w / total;
        }
        // Strength's weight splits between the upper and lower body (item 4b).
        let st = weights[pos.index()][Attr::Strength.index()];
        let low = lower_share(pos);
        weights[pos.index()][Attr::Strength.index()] = st * (1.0 - low);
        weights[pos.index()][Attr::LowerBody.index()] = st * low;
        for &(a, v) in p.elite_shape {
            elite_shape[pos.index()].set(a, v);
        }
        let es = elite_shape[pos.index()].get(Attr::Strength);
        elite_shape[pos.index()].set(Attr::LowerBody, es);
    }
    for pos in Position::ALL {
        elite_shape_overall[pos.index()] = dot(&weights[pos.index()], &elite_shape[pos.index()]);
    }
    let counts = weights.iter().map(|w| w.iter().copied().enumerate().filter(|x| x.1 != 0.0).collect()).collect();
    Derived { weights, elite_shape, elite_shape_overall, counts }
});

#[inline]
fn dot(w: &[f64; ATTRIBUTE_COUNT], a: &Attributes) -> f64 {
    let mut sum = 0.0;
    for i in 0..ATTRIBUTE_COUNT {
        sum += w[i] * a.at(i);
    }
    sum
}

/// Position overall: weighted mean of the attributes that matter at the position.
#[inline]
pub fn overall_for(position: Position, attrs: &Attributes) -> f64 {
    let d = &*DERIVED;
    let w = &d.weights[position.index()];
    // Only the ones that count, in their order: the same sum as over all 67.
    let mut sum = 0.0;
    for &(i, x) in &d.counts[position.index()] {
        sum += x * attrs.at(i);
    }
    // The strength pair is stored with its fat top (the bench, the line's
    // physics), but it counts in an overall on the thin top like every other
    // rating (physical study items 3 and 17), so a 130-strength man isn't
    // rated a better tackle by four points: without it, drafted men ended
    // their careers at tackle 19% of the time (real 8%).
    for a in [Attr::Strength, Attr::LowerBody] {
        let v = attrs.get(a);
        if v > crate::athlete::TOP_KNEE {
            sum += w[a.index()] * (crate::athlete::thin_top(v) - v);
        }
    }
    sum
}

/// Normalised weight of an attribute at a position (0 if it doesn't count).
#[inline]
pub fn weight(position: Position, attr: Attr) -> f64 {
    DERIVED.weights[position.index()][attr.index()]
}

pub fn elite_shape_value(position: Position, attr: Attr) -> f64 {
    DERIVED.elite_shape[position.index()].get(attr)
}

/// Overall an "elite shape" player would have; used to scale talent into ceilings.
pub fn elite_shape_overall(position: Position) -> f64 {
    DERIVED.elite_shape_overall[position.index()]
}

/// Weight of an attribute as listed in the position profile, before normalising (0 if unlisted).
pub fn raw_weight(position: Position, attr: Attr) -> f64 {
    position.profile().weights.iter().find(|(a, _)| *a == attr).map_or(0.0, |(_, w)| *w)
}
