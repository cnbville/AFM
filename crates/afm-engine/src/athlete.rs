//! Athlete-first player creation (section 3, topic 5.2).
//!
//! A 14-year-old is an athlete before he is a position. Creation draws his
//! body first (height and build, from the real combine pooled over the
//! positions high schools field), then his athletic traits from that body
//! plus his own explosiveness, then skill leanings (arm, hands, toughness,
//! cover instincts, a kicking leg, football IQ) that have nothing to do with
//! any position. Only then does a coach place him, by what he sees and what
//! his roster needs. Positions keep changing as he grows and as college and
//! pro staffs look at him.
//!
//! Talent still sets how good he can become at the spot that suits him best,
//! so the calibrated talent model (five-star and draft rates) carries over.
//! At a spot that suits him less, he is worse: a kid with a quarterback's arm
//! stuck at safety, or a safety's eye wasted at receiver.

use crate::attributes::{ATTRIBUTE_PROFILES, Attr, AttributeGroup, Attributes, MIN_RATING, RATING_BOUND};
use crate::body::{Body, combine_size};
use crate::player::{Level, Player};
use crate::positions::{POSITION_COUNT, Position, elite_shape_value, overall_for, weight};
use crate::same::Same;
use std::sync::LazyLock;

use crate::rng::{Rng, clamp};

/// Positions on the field, kickers aside: their bodies set the athletic
/// profile a body tends to come with.
const FIELD: [Position; 11] = [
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
];

/// The positions a coach places a boy at: all but long snapper. High school
/// snappers play another position; colleges list them as snappers at
/// signing day (fix list 1.7).
const PLACED: [Position; 13] = [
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
];

const PHYSICAL: [Attr; 8] = [
    Attr::Speed,
    Attr::Acceleration,
    Attr::Agility,
    Attr::Strength,
    Attr::Balance,
    Attr::Flexibility,
    Attr::Jumping,
    Attr::Stamina,
];

/// How much the lower and upper body's own parts go together (physical
/// study item 4b; proposed, not confirmed: bench and squat strength go
/// together about 0.7 to 0.8 among trained athletes, McGuigan and
/// Winchester 2008).
pub const LOWER_TIE: f64 = 0.75;

/// The lower body's own part given the upper body's (`upper`, drawn at
/// spread `sd`): tied at `LOWER_TIE`, the rest drawn on a stream keyed to
/// what is already drawn, so no other draw in the generator moves.
pub(crate) fn lower_with(upper: f64, sd: f64, key: u32) -> f64 {
    let z = Rng::new(key ^ (upper as f32).same_bits() ^ 0x10B0_D1E5).normal(0.0, 1.0);
    LOWER_TIE * upper + (1.0 - LOWER_TIE * LOWER_TIE).sqrt() * sd * z
}

/// Standard normal cumulative distribution (Abramowitz and Stegun 7.1.26).
pub fn phi(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.3275911 * x.abs() / std::f64::consts::SQRT_2);
    let poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    let erf = 1.0 - poly * (-x * x / 2.0).same_exp();
    if x >= 0.0 { 0.5 * (1.0 + erf) } else { 0.5 * (1.0 - erf) }
}

/// A skill leaning on the elite-shape scale (about 40 to 97). Most kids sit
/// near 60; a strong natural gift (two standard deviations) reaches the mid 90s.
fn leaning(z: f64) -> f64 {
    38.0 + 59.0 * phi(1.2 * (z - 0.3))
}

/// How much a body looks like the typical body at a position, from the real
/// combine: 1 at the position's average, falling off with distance.
fn body_likeness(height: f64, weight: f64, pos: Position) -> f64 {
    let (hm, hs, wm, ws) = combine_size(pos);
    let dh = (height - hm) / hs;
    let dw = (weight - wm) / ws;
    (-0.5 * (dh * dh + dw * dw)).same_exp()
}

/// The inches talent moved a boy's height by until 2026-12-22, whatever his
/// spot: a man made at a level (`body::adult_body`, the test leagues) still
/// takes them, and a file from before reads its frames' heights back with
/// them (`frame_height_after_load`).
pub(crate) fn talent_inches(talent: f64) -> f64 {
    0.7 * clamp((talent - 72.0) / 12.0, -2.5, 0.5) * 1.6
}

/// The talent at 14 from which his height says nothing about how good he
/// is. Football sorts by size on the way up: a boy too short for his spot
/// stops at high school or a small college, so lower levels are shorter
/// and their heights run wider. Once a man is tall enough to play college
/// football at his spot, more inches make him no better a prospect (real
/// drafted men, log of the pick an inch: tackles −0.03, safeties 0.00;
/// `data/real-world/level_heights.json`), and what his height is worth is
/// what it does on the field. Talent is drawn first here, so the sorting is
/// written from its side: below this line a boy is short of his frame.
/// Sized with `SHORT_BY` on 32 classes of 250,000. Proposed, not confirmed.
const TALL_ENOUGH_FROM: f64 = 60.0;

/// How many inches a typical high school player (talent 45) is short of a
/// draft prospect at each spot: listed varsity seniors on 93 real rosters
/// against drafted men's combine heights, less half an inch for the
/// listing (`level_heights.json`). Kickers and punters, whom rosters rarely list on
/// their own, take a small gap. Proposed, not confirmed. Order:
/// `Position::ALL`.
const SHORT_BY: [f64; POSITION_COUNT] = [4.2, 1.8, 2.3, 3.7, 4.3, 4.4, 3.5, 3.8, 2.4, 1.8, 2.9, 2.0, 2.0, 2.0];

/// How much that differs from boy to boy, as a share of it: some low-level
/// players have a draft prospect's height and lack the rest.
const SHORT_VARIES: f64 = 0.5;

/// The share of a draft prospect's weight a typical 14-year-old doesn't
/// have in him yet, whatever his talent: the pounds his programs put on him
/// as he turns into a college and pro player (`development::weight_room_pace`).
/// Linemen gain most of all. What his age still has to fill comes on top
/// (`body::body_now`). Sized so high school seniors weigh what rosters list
/// (`data/real-world/hs_weights.json`, listings run a few pounds over:
/// receivers 165 lb, linebackers 194, safeties 162, linemen 237, defensive
/// tackles 229) and the ESPN 300's boys are near their college weight.
/// Proposed, not confirmed.
const BOY_SHARE: f64 = 0.14;
const BOY_SHARE_LINE: f64 = 0.21;

/// The potential from which a man's program feeds him to a draft prospect's
/// weight. Below it he fills out to the level he can play at, down to a
/// boy's share at 45. It sits under nearly every drafted man, so among them
/// the better one isn't the heavier one, as at the real draft (log of the
/// pick a 10 lb: linebackers −0.04, corners −0.03, defensive tackles
/// −0.01). Proposed, not confirmed.
const FULL_WEIGHT_FROM: f64 = 69.0;

fn boy_share(pos: Position) -> f64 {
    match pos {
        Position::OT | Position::IOL | Position::DT => BOY_SHARE_LINE,
        _ => BOY_SHARE,
    }
}

/// The share of a draft prospect's weight a man of this potential doesn't
/// carry.
pub(crate) fn level_share(pos: Position, potential: f64) -> f64 {
    boy_share(pos) * clamp((FULL_WEIGHT_FROM - potential) / (FULL_WEIGHT_FROM - 45.0), 0.0, 1.1)
}

/// The frame a boy grows into, as if he were a draft prospect: about three in
/// ten have a lineman's build (the share of linemen on real rosters), the
/// rest are lean, with height and weight tied together. The heights are
/// tuned so grown heights by position match the real ones (update 3, A18:
/// FBS against 2025 rosters, drafted players against the combine; were 75.9
/// and 73.1).
fn draw_frame(rng: &mut Rng) -> (f64, f64) {
    let h = rng.normal(0.0, 1.0);
    if rng.chance(0.29) {
        (76.4 + 1.5 * h, 311.0 + 4.0 * h + rng.normal(0.0, 15.0))
    } else {
        (73.5 + 2.1 * h, 220.0 + 26.0 * (0.55 * h + 0.83 * rng.normal(0.0, 1.0)))
    }
}

/// The heavy side of a tackle's, guard's or defensive tackle's weight
/// against its light side (item 10): real linemen's heavy tail runs long
/// (0.41% of FBS and FCS listings at 350+, drafted tackles' heaviest 1%
/// 365 lb). It widens his weight once his spot is chosen (`fitted_frame`),
/// not his frame, so who becomes a lineman and where stays as drawn. The
/// placement's weight program takes a heavy boy 60% of the way back (at
/// most 25 lb), so it takes this much to leave real's tail. Proposed, not
/// confirmed: sized on `body_sizes` (1.6 at all three until talent stopped
/// setting a boy's weight, 2026-12-22, which had made the better linemen
/// the heavier ones).
fn heavy_side(pos: Position) -> Option<f64> {
    match pos {
        Position::OT => Some(2.4),
        Position::IOL => Some(2.1),
        Position::DT => Some(2.6),
        _ => None,
    }
}

/// The widest body a boy can be drawn with (physical study item 9: no
/// creation limits inside what people are). Real combine men run 64 to 82
/// in and up to 384 lb, real rosters list men past 400.
pub const HEIGHT_RANGE: (f64, f64) = (58.0, 88.0);
pub const WEIGHT_RANGE: (f64, f64) = (120.0, 480.0);

/// Each position's size fit at creation, after his spot is chosen
/// (physical study items 14 and 15, and the rest of the real combine's
/// heights and weights): (inches added, the extra height spread's sd,
/// pounds added, the weight spread's scale about the combine's mean; for
/// tackles, guards and defensive tackles only on the light side, the heavy
/// side taking `heavy_side`).
/// Without it the spots that share a frame squeeze each other's sizes:
/// receivers' heights ran sd 1.51 (real 2.26) with no 5'8 man in a
/// thousand drafts (real 3.7%), and receivers 7.6 lb, corners 3.5 and
/// safeties 2.2 heavy. Fitted on `body_sizes` (four 250,000 classes,
/// drafted men against the combine 2000-2026); the pounds and spreads again on
/// 2026-12-22, when talent stopped setting a boy's weight: 32 classes'
/// drafted men a spot weigh within 3 lb of the real mean, and the inches and
/// height spreads the same day, when talent stopped setting his height.
/// Proposed, not confirmed.
pub const SIZE_FIT: [(f64, f64, f64, f64); POSITION_COUNT] = [
    (0.2, 0.6, -4.0, 1.12),    // QB
    (0.13, 1.1, 8.0, 1.6),     // RB
    (-0.69, 2.0, -11.0, 1.33), // WR
    (0.14, 0.65, 15.0, 1.4),   // TE
    (-0.24, 0.65, 0.0, 1.25),  // OT
    (0.3, 0.8, 1.0, 0.78),     // IOL
    (-0.15, 0.8, 11.0, 1.15),  // EDGE
    (-0.4, 0.8, -10.0, 1.45),  // DT
    (-0.68, 1.75, 8.0, 1.75),  // LB
    (0.11, 1.17, -4.5, 0.95),  // CB
    (0.06, 1.8, -12.0, 0.8),   // S
    (0.0, 0.0, 0.0, 1.0),      // K
    (0.0, 0.0, 0.0, 1.0),      // P
    (0.0, 0.0, 0.0, 1.0),      // LS
];

/// His grown height, and his frame's height as a draft prospect at his spot
/// (what the placement reads): the frame after his spot's size fit
/// (`SIZE_FIT`), less what a boy who tops out below college football is
/// short of it (`SHORT_BY`). Two boys at `TALL_ENOUGH_FROM` or better with
/// the same frame are as tall whatever their talent. Both draws are on a
/// stream keyed by his frame, so no other draw moves.
fn fitted_height(natural: Position, fh: f64, fw: f64, talent: f64) -> (f64, f64) {
    let (fit_h, extra, _, _) = SIZE_FIT[natural.index()];
    let mut r = Rng::new(fh.same_bits() as u32 ^ (fw.same_bits() >> 20) as u32 ^ 0x51_2E5F);
    let frame = fh + fit_h + r.normal(0.0, extra);
    let below = clamp((TALL_ENOUGH_FROM - talent) / (TALL_ENOUGH_FROM - 45.0), 0.0, 1.3);
    let short = SHORT_BY[natural.index()] * below * r.normal(1.0, SHORT_VARIES).max(0.0);
    (clamp(frame - short, HEIGHT_RANGE.0, HEIGHT_RANGE.1), frame)
}

/// His frame's weight after his spot's size fit (`SIZE_FIT`), as a draft
/// prospect's.
fn fitted_frame(natural: Position, fw: f64) -> f64 {
    let (_, _, fit_w, scale) = SIZE_FIT[natural.index()];
    let wm = combine_size(natural).2;
    let w = lb_weight(natural, fw + fit_w);
    // A lineman's heavy side runs long (item 10).
    let heavy = heavy_side(natural).filter(|_| w > wm);
    wm + heavy.unwrap_or(scale) * (w - wm)
}

/// The weight a frame (as a draft prospect's) plays at in a spot, at a
/// draft prospect's level.
pub fn playing_weight(frame: f64, pos: Position) -> f64 {
    let (_, _, wm, ws) = combine_size(pos);
    if pos == Position::LS {
        // A long snapper plays at a snapper's weight, cutting or adding to
        // it (real FBS and NFL snappers: about 6'2", 235-250 lb).
        clamp(frame, LS_MIN_WEIGHT, LS_MAX_WEIGHT)
    } else if pos.is_specialist() {
        // Kickers and punters weigh what real ones do (update 3, A19: NFL
        // kickers 194 lb, punters 213, where the frame alone made them 224
        // and 225): the combine's spread at his spot, keeping how big his
        // frame runs among lean builds.
        clamp(wm + ws * (frame - 220.0) / 26.0, wm - 2.5 * ws, wm + 2.5 * ws)
    } else {
        placed_weight(frame, wm)
    }
}

/// Tens of pounds he plays over his spot's combine weight, at a draft
/// prospect's level.
fn size_z(natural: Position, fw: f64) -> f64 {
    (playing_weight(fitted_frame(natural, fw), natural) - combine_size(natural).2) / 10.0
}

/// What drives him, as he is drawn: two standard normals his personality
/// shares with his ratings.
#[derive(Clone, Copy)]
pub(crate) struct Will {
    /// His will to win, under Competitiveness, Toughness and Motor.
    pub compete: f64,
    /// How hard he goes on the field, the most of his Motor.
    pub effort: f64,
}

/// The athlete's shape: what each attribute would be if he became an elite
/// player, before talent scales it. Returns the shape, the frame, his will
/// (`Will`, which his personality shares) and his
/// explosiveness (a standard normal: his own speed and burst roll).
fn draw_shape(rng: &mut Rng) -> (Attributes, (f64, f64), Will, f64, [f64; 3]) {
    use Attr::*;
    let (fh, fw) = draw_frame(rng);
    let mut shape = Attributes::filled(45.0);

    // Athletic profile from the body: blend what bodies like his are like at
    // the combine, then add his own explosiveness, hips and strength.
    let likeness: Vec<(Position, f64)> =
        FIELD.iter().map(|&p| (p, body_likeness(fh, fw, p) * p.profile().share + 1e-9)).collect();
    let total: f64 = likeness.iter().map(|(_, l)| l).sum();
    for a in PHYSICAL {
        shape.set(a, likeness.iter().map(|&(p, l)| l * elite_shape_value(p, a)).sum::<f64>() / total);
    }
    let frame_parts = FRAME_PARTS.map(|a| shape.get(a));
    let explosive = rng.normal(0.0, 1.0);
    shape.add(Speed, 4.0 * explosive + rng.normal(0.0, 3.0));
    shape.add(Acceleration, 4.0 * explosive + rng.normal(0.0, 3.0));
    shape.add(Jumping, 4.0 * explosive + rng.normal(0.0, 3.0));
    shape.add(Agility, 2.5 * explosive + rng.normal(0.0, 3.5));
    let own_strength = rng.normal(0.0, 5.0);
    shape.add(Strength, own_strength);
    // The lower body moves with the upper mostly, but men differ (physical
    // study item 4b), on its own stream so no other draw moves.
    shape.set(LowerBody, shape.get(Strength) - own_strength + lower_with(own_strength, 5.0, fh.same_bits() as u32));
    shape.add(Stamina, rng.normal(0.0, 5.0));
    // Balance and bend are their own gifts (proposed, not confirmed: about
    // as spread as agility).
    shape.add(Balance, 1.5 * explosive + rng.normal(0.0, 4.0));
    shape.add(Flexibility, 1.0 * explosive + rng.normal(0.0, 5.0));

    // Skill leanings, independent of the body: a gift that shows in several
    // attributes gets a shared draw, mixed with each attribute's own. The
    // gifts follow what scouts see together: an arm, ball placement, a
    // passer's mechanics and his feel; hands, routes, tracking and body
    // control; a lineman's hands and his power; cover instincts; a leg; the
    // mind (football IQ, recognition, the snap, decisions, poise, focus,
    // self-control, leading); and the will to compete under it all.
    let mut z = || rng.normal(0.0, 1.0);
    let (arm, place, mech, feel, hands, route) = (z(), z(), z(), z(), z(), z());
    let (ball, elude, power, block, feet, tough) = (z(), z(), z(), z(), z(), z());
    let (tackle, shed, rush, cover, mirror, leg) = (z(), z(), z(), z(), z(), z());
    let (kick_touch, iq, recog, aware, vision, poise) = (z(), z(), z(), z(), z(), z());
    let (track, body, hand, snap, compete, engine) = (z(), z(), z(), z(), z(), z());
    let (focus, disc, lead, hit, antic, decide) = (z(), z(), z(), z(), z(), z());
    let (punt_leg, punt_touch, split) = (z(), z(), z());
    let mix = |parts: &[(f64, f64)]| {
        let norm = parts.iter().map(|(w, _)| w * w).sum::<f64>().sqrt();
        parts.iter().map(|(w, x)| w * x).sum::<f64>() / norm
    };
    shape.set(ArmStrength, leaning(arm));
    shape.set(ShortAccuracy, leaning(mix(&[(0.3, arm), (0.9, place)])));
    shape.set(MediumAccuracy, leaning(mix(&[(0.45, arm), (0.85, place)])));
    shape.set(DeepAccuracy, leaning(mix(&[(0.7, arm), (0.7, place)])));
    shape.set(Touch, leaning(mix(&[(0.8, place), (0.5, feel)])));
    shape.set(ThrowOnMove, leaning(mix(&[(0.6, place), (0.5, arm), (0.5, explosive)])));
    shape.set(QuickRelease, leaning(mix(&[(0.7, mech), (0.5, arm)])));
    shape.set(Footwork, leaning(mix(&[(0.8, mech), (0.5, feet)])));
    shape.set(PocketPresence, leaning(mix(&[(0.7, feel), (0.5, poise)])));
    shape.set(BallHandling, leaning(mix(&[(0.6, mech), (0.6, hands)])));
    shape.set(EyeManipulation, leaning(mix(&[(0.7, feel), (0.6, iq)])));
    shape.set(BallSecurity, leaning(mix(&[(0.6, ball), (0.8, tough)])));
    shape.set(BallCarrierVision, leaning(vision));
    shape.set(Elusiveness, leaning(mix(&[(0.85, elude), (0.4, explosive)])));
    shape.set(LegDrive, leaning(mix(&[(0.7, power), (0.5, tough), (0.3, compete)])));
    shape.set(Catching, leaning(hands));
    shape.set(ContestedCatch, leaning(mix(&[(0.6, hands), (0.5, compete), (0.4, power)])));
    shape.set(BallTracking, leaning(mix(&[(0.7, track), (0.5, hands)])));
    shape.set(BodyControl, leaning(mix(&[(0.7, body), (0.5, explosive)])));
    shape.set(RouteRunning, leaning(mix(&[(0.5, hands), (0.85, route)])));
    shape.set(Release, leaning(mix(&[(0.7, route), (0.4, hand), (0.4, explosive)])));
    shape.set(PassBlocking, leaning(mix(&[(0.75, block), (0.55, feet)])));
    shape.set(RunBlocking, leaning(mix(&[(0.65, block), (0.6, tough)])));
    shape.set(BlockingInSpace, leaning(mix(&[(0.6, block), (0.6, feet), (0.3, explosive)])));
    shape.set(HandUse, leaning(mix(&[(0.7, hand), (0.4, block), (0.4, rush)])));
    shape.set(Anchor, leaning(mix(&[(0.7, power), (0.5, block), (0.3, tough)])));
    shape.set(PowerRush, leaning(mix(&[(0.7, rush), (0.6, power)])));
    shape.set(FinesseRush, leaning(mix(&[(0.8, rush), (0.4, explosive), (0.3, hand)])));
    shape.set(BlockShedding, leaning(mix(&[(0.6, tough), (0.8, shed)])));
    shape.set(ManCoverage, leaning(mix(&[(0.8, cover), (0.6, mirror)])));
    shape.set(ZoneCoverage, leaning(mix(&[(0.7, cover), (0.7, recog)])));
    shape.set(Press, leaning(mix(&[(0.6, mirror), (0.5, power), (0.4, hand)])));
    shape.set(Disguise, leaning(mix(&[(0.6, cover), (0.7, iq)])));
    shape.set(Tackling, leaning(mix(&[(0.7, tough), (0.7, tackle)])));
    shape.set(Pursuit, leaning(mix(&[(0.7, tackle), (0.6, recog), (0.3, engine)])));
    shape.set(Blitzing, leaning(mix(&[(0.6, rush), (0.6, recog), (0.3, explosive)])));
    shape.set(Traffic, leaning(mix(&[(0.6, shed), (0.6, recog), (0.4, body)])));
    // A real kicking leg is rarer than any other gift.
    // A real leg comes with a kicker's or punter's body: lean, and taller for
    // punting's longer lever (item 7; proposed, not confirmed).
    let kick_body = body_likeness(fh, fw, Position::K).max(body_likeness(fh, fw, Position::P));
    shape.set(KickPower, leaning(leg + 0.8 * (kick_body - 0.4) - 0.4));
    // One kicker is lethal short, another long (Raichel, topic 7): one base
    // and a lean, with a big leg helping from distance.
    shape.set(ShortKickAccuracy, leaning(mix(&[(0.2, leg), (0.9, kick_touch)]) - 0.4 + 0.3 * split));
    shape.set(LongKickAccuracy, leaning(mix(&[(0.55, leg), (0.75, kick_touch)]) - 0.4 - 0.3 * split));
    shape.set(KickTrajectory, leaning(mix(&[(0.6, kick_touch), (0.6, leg)]) - 0.4));
    shape.set(KickoffTechnique, leaning(mix(&[(0.5, leg), (0.7, kick_touch)]) - 0.4));
    let punt = mix(&[(0.7, leg), (0.7, punt_leg)]);
    shape.set(PuntPower, leaning(punt + 0.8 * (kick_body - 0.4) - 0.4));
    shape.set(PuntPlacement, leaning(mix(&[(0.4, punt), (0.8, punt_touch)]) - 0.4));
    shape.set(GetOff, leaning(mix(&[(0.6, kick_touch), (0.5, mech)]) - 0.4));
    // Long snapping is a rare, taught knack; most centers never learn it.
    shape.set(LongSnapping, leaning(snap - 0.6));
    shape.set(ShotgunSnap, leaning(mix(&[(0.6, snap), (0.6, hands)])));
    shape.set(FootballIq, leaning(mix(&[(0.75, iq), (0.65, aware)])));
    shape.set(PlayRecognition, leaning(mix(&[(0.75, iq), (0.65, recog)])));
    shape.set(Anticipation, leaning(mix(&[(0.6, iq), (0.5, recog), (0.5, antic)])));
    shape.set(Decisions, leaning(mix(&[(0.6, iq), (0.5, poise), (0.5, decide)])));
    shape.set(Composure, leaning(poise));
    shape.set(Concentration, leaning(mix(&[(0.8, focus), (0.4, poise)])));
    shape.set(Discipline, leaning(mix(&[(0.8, disc), (0.4, iq)])));
    shape.set(Communication, leaning(mix(&[(0.6, iq), (0.7, lead)])));
    shape.set(Toughness, leaning(mix(&[(0.8, tough), (0.5, compete)])));
    shape.set(Motor, leaning(mix(&[(0.8, engine), (0.5, compete)])));
    shape.set(Competitiveness, leaning(compete));
    shape.set(Physicality, leaning(mix(&[(0.6, hit), (0.5, tough), (0.4, compete)])));
    (shape, (fh, fw), Will { compete, effort: engine }, explosive, frame_parts)
}

/// The physicals whose frame part (the body blend in `draw_shape`) is
/// turned about each spot's mean once his spot is chosen: strength, feet
/// and bend. Order of `draw_shape`'s frame parts. Balance keeps its frame
/// part: no test reads it apart from the rest, so nothing real sizes it.
const FRAME_PARTS: [Attr; 3] = [Attr::Strength, Attr::Agility, Attr::Flexibility];

/// The mean of each frame part (`FRAME_PARTS`) among the boys whose best
/// spot is each position: the point the pull inside a spot turns about, so
/// each spot's mean stays as drawn.
static FRAME_MEANS: LazyLock<[[f64; 3]; POSITION_COUNT]> = LazyLock::new(|| {
    let mut rng = Rng::new("athlete-frame-strength");
    let (mut sum, mut n) = ([[0.0; 3]; POSITION_COUNT], [0.0; POSITION_COUNT]);
    for _ in 0..40_000 {
        let (shape, frame, _, _, parts) = draw_shape(&mut rng);
        let k = best_fit(&shape, frame).0.index();
        for (s, v) in sum[k].iter_mut().zip(parts) {
            *s += v;
        }
        n[k] += 1.0;
    }
    std::array::from_fn(|k| sum[k].map(|s| if n[k] > 0.0 { s / n[k] } else { 0.0 }))
});

/// The mean and spread of `Will::effort` among the boys whose best spot is
/// each position. A spot that asks for Motor or Pursuit draws the boys who
/// go hard, and his work ethic is tied to how hard he goes for his spot
/// (`player::WORKS_AS_HE_PLAYS`), so no spot gets harder workers by it.
static EFFORT_MEANS: LazyLock<[(f64, f64); POSITION_COUNT]> = LazyLock::new(|| {
    let mut rng = Rng::new("athlete-effort");
    let mut sums = [(0.0, 0.0, 0.0); POSITION_COUNT];
    for _ in 0..40_000 {
        let (shape, frame, will, _, _) = draw_shape(&mut rng);
        let s = &mut sums[best_fit(&shape, frame).0.index()];
        *s = (s.0 + 1.0, s.1 + will.effort, s.2 + will.effort * will.effort);
    }
    sums.map(|(n, x, xx)| {
        // Nobody's best spot is long snapper.
        if n < 50.0 {
            return (0.0, 1.0);
        }
        let mean: f64 = x / n;
        (mean, (xx / n - mean * mean).sqrt())
    })
});

/// Whether a leaning is the boy's own, with no body in it: every skill and
/// mental leaning but a kicking or punting leg, which comes with a kicker's
/// or punter's body (item 7).
fn own_leaning(a: Attr) -> bool {
    ATTRIBUTE_PROFILES[a.index()].group != crate::attributes::AttributeGroup::Physical
        && !matches!(a, Attr::KickPower | Attr::PuntPower)
}

/// The frame's tilt on each leaning among the boys whose best spot is each
/// position: the frame's mean height and weight there and each leaning's
/// slopes on them (two-predictor least squares on 60,000 boys).
struct Tilt {
    mean: (f64, f64),
    slope: [(f64, f64); crate::attributes::ATTRIBUTE_COUNT],
    /// The slopes of what his frame puts in the physical ratings the spot
    /// counts, besides speed, burst and strength, as overall points of his
    /// shape (`frame_physicals`).
    body: (f64, f64),
}

/// The physical ratings his spot counts whose frame part is his frame's
/// own: speed and burst come in `speed_base`, strength for his size in
/// `strength_for_size`, and his feet and bend for his size in
/// `feet_for_size` (each turned about his spot's mean, `FRAME_PARTS`).
fn frame_physical(natural: Position, a: Attr) -> bool {
    weight(natural, a) > 0.0
        && ATTRIBUTE_PROFILES[a.index()].group == AttributeGroup::Physical
        && !matches!(a, Attr::Speed | Attr::Acceleration | Attr::Strength | Attr::LowerBody)
        && !FRAME_PARTS.contains(&a)
}

static FRAME_TILT: LazyLock<Vec<Tilt>> = LazyLock::new(|| {
    let mut rng = Rng::new("athlete-frame-tilt");
    let mut rows: Vec<Vec<(f64, f64, Attributes)>> = (0..POSITION_COUNT).map(|_| Vec::new()).collect();
    for _ in 0..60_000 {
        let (shape, frame, _, _, _) = draw_shape(&mut rng);
        let k = best_fit(&shape, frame).0.index();
        rows[k].push((frame.0, frame.1, shape));
    }
    rows.iter()
        .enumerate()
        .map(|(k, r)| {
            let n = r.len().max(1) as f64;
            let (mh, mw) = (r.iter().map(|x| x.0).sum::<f64>() / n, r.iter().map(|x| x.1).sum::<f64>() / n);
            let (mut hh, mut ww, mut hw) = (0.0, 0.0, 0.0);
            for &(h, w, _) in r {
                hh += (h - mh) * (h - mh);
                ww += (w - mw) * (w - mw);
                hw += (h - mh) * (w - mw);
            }
            let det = hh * ww - hw * hw;
            let slope = std::array::from_fn(|i| {
                let a = Attr::ALL[i];
                if r.len() < 200 || det <= 0.0 || !own_leaning(a) {
                    return (0.0, 0.0);
                }
                let my = r.iter().map(|x| x.2.get(a)).sum::<f64>() / n;
                let (mut hy, mut wy) = (0.0, 0.0);
                for (h, w, s) in r {
                    hy += (h - mh) * (s.get(a) - my);
                    wy += (w - mw) * (s.get(a) - my);
                }
                ((hy * ww - wy * hw) / det, (wy * hh - hy * hw) / det)
            });
            let pos = Position::ALL[k];
            let phys = |s: &Attributes| {
                Attr::ALL.iter().filter(|&&a| frame_physical(pos, a)).map(|&a| weight(pos, a) * s.get(a)).sum::<f64>()
            };
            let body = if r.len() < 200 || det <= 0.0 {
                (0.0, 0.0)
            } else {
                let my = r.iter().map(|x| phys(&x.2)).sum::<f64>() / n;
                let (mut hy, mut wy) = (0.0, 0.0);
                for (h, w, s) in r {
                    hy += (h - mh) * (phys(s) - my);
                    wy += (w - mw) * (phys(s) - my);
                }
                ((hy * ww - wy * hw) / det, (wy * hh - hy * hw) / det)
            };
            Tilt { mean: (mh, mw), slope, body }
        })
        .collect()
});

/// His leanings are his own (`draw_shape`), but the spot that suits him
/// reads them beside his frame, so among the boys at one spot a heavier
/// frame came with the leanings that keep a heavier man off the next
/// heavier spot: an edge built like a tackle stays an edge only if he
/// anchors and sheds less and drops and reads more than a tackle's skills
/// would have him, a light one only if he covers less than a linebacker.
/// At the same overall the generator gave a 27 lb heavier FBS edge 6.4
/// less Anchor and 3.6 more Zone Coverage, backwards from real football,
/// where the heavier end is the run defender and the lighter the one who
/// drops. The tilt each spot's frame put on each leaning is taken back, so
/// inside his spot his leanings say nothing of his frame; the spot each
/// boy suits and each spot's mean leanings are as drawn.
fn untilt(shape: &mut Attributes, natural: Position, (fh, fw): (f64, f64)) {
    let t = &FRAME_TILT[natural.index()];
    let (dh, dw) = (fh - t.mean.0, fw - t.mean.1);
    for (i, &(bh, bw)) in t.slope.iter().enumerate() {
        shape.add(Attr::ALL[i], -(bh * dh + bw * dw));
    }
}

/// How much one standard deviation of talent is worth in rating points
/// (`player::talent_from_z`, below its tail).
const TALENT_SD: f64 = 6.5;

/// How widely speed for his size varies among boys with the same build, in
/// rating points (speed update S1, S11; proposed, not confirmed: set so
/// quarterbacks and linemen, whose spots barely read speed, keep the real
/// combine's spread of about 0.18 s).
const SPEED_SD: f64 = 13.0;

/// How much of a class's talent spread is left among the FBS players he is
/// judged against for "no lean" (speed update S1: the fastest tenth at a
/// position, half of them below the position's skills): the variance of
/// talent above about the top 2.5% of a class, against the whole class.
const FBS_TALENT_SHARE: f64 = 0.13;

/// What boys built like a position's players run for their size on
/// average, before anyone picks them, as the 0.75 speed + 0.25
/// acceleration mix of the forty (speed update S11, S12). Set so each
/// position's drafted players run the real combine's average forty
/// (2000-2025, `data/real-world/combine_by_position.csv`), measured over
/// eight classes with the `positions` tool: a spot that reads speed picks
/// its fastest on the way to the draft, so its boys start slower than its
/// pros run. Kickers and punters run like real kickers and punters
/// (4.91). Quarterbacks stay about 0.05 s slower than the combine: the
/// fastest boys with an arm suit receiver or safety better. Refit by the
/// speed lane (2026-11-17, `speed_levels`, eight classes) so each
/// position's drafted average held when speed stopped drifting with the
/// yearly drive and the fast end thinned (`thin_roll`). Order:
/// `Position::ALL`.
const SPEED_MIX: [f64; 14] = [61.0, 44.0, 47.9, 42.2, 40.0, 37.7, 42.5, 38.0, 32.5, 35.1, 50.2, 46.3, 50.8, 45.0];

/// How much his speed roll leans toward his talent at a spot whose overall
/// counts speed and burst at `share`: enough that among FBS players, the
/// ones a staff judges speed and skills against, speed says nothing about
/// his skills (Cain 2026-10-25: "No lean"). A spot that barely reads speed
/// barely leans (quarterbacks 0.25, tackles 0.32); a receiver's leans most
/// (0.89), since speed is a fifth of what makes him a receiver.
fn speed_lean(share: f64) -> f64 {
    if share <= 0.0 {
        return 0.0;
    }
    let (a, v) = (share * SPEED_SD, FBS_TALENT_SHARE);
    let b = TALENT_SD * v;
    clamp((-b + (b * b + 4.0 * a * a * (1.0 - v)).sqrt()) / (2.0 * a * (1.0 - v)), 0.0, 0.95)
}

/// Where a speed roll starts to thin, in sds, how much each sd past it
/// counts, and the least lean a spot needs for it (the speed lane,
/// physical study item 2: real speed tails are thinner than a bell). At a
/// spot that reads speed, football talent leans his roll up, and with no
/// end to it the best receivers, corners and backs ran 4.2s far more often
/// than real ones: drafted men at 4.30 or faster 4.0 a draft, real 1.27.
/// Past the knee each further sd of roll counts for `SPEED_THIN` of one, with
/// no top, so a freak still runs a 4.2. Quarterbacks and linemen, whose
/// rolls are mostly their own explosiveness, keep the bell: their fast men
/// were already as common as real ones (300+ lb at 4.95 or faster). Fitted
/// with `speed_levels`. Proposed, not confirmed.
const SPEED_KNEE: f64 = 2.5;
const SPEED_THIN: f64 = 0.4;
const THIN_LEAN: f64 = 0.6;

fn thin_roll(r: f64, lean: f64) -> f64 {
    if lean < THIN_LEAN || r <= SPEED_KNEE { r } else { SPEED_KNEE + SPEED_THIN * (r - SPEED_KNEE) }
}

fn speed_mix(pos: Position) -> f64 {
    SPEED_MIX[pos.index()]
}

/// A body's speed for his size and his burst against it, as the mean of
/// the positions whose bodies look like his (weighted as in `draw_shape`).
/// Kickers and punters run like real kickers and punters (S12). The lead
/// is how much more burst than top speed his kind of body has, from the
/// positions' elite shapes: big men get off the ball better than they run.
fn speed_base(frame: (f64, f64), natural: Position) -> (f64, f64) {
    if matches!(natural, Position::K | Position::P) {
        return (speed_mix(natural), 0.0);
    }
    let (mut mix, mut lead, mut total) = (0.0, 0.0, 0.0);
    for p in FIELD {
        let l = body_likeness(frame.0, frame.1, p) * p.profile().share + 1e-9;
        mix += l * speed_mix(p);
        lead += l * (elite_shape_value(p, Attr::Acceleration) - elite_shape_value(p, Attr::Speed));
        total += l;
    }
    (mix / total, lead / total)
}

/// The mean of the frame's speed mix (`speed_base`) and of the frame's
/// weight among the boys whose best spot is each position: the point his
/// speed for his size turns about inside a spot, so each spot's mean speed
/// stays as drawn at every talent.
static FRAME_SPEED: LazyLock<[(f64, f64); POSITION_COUNT]> = LazyLock::new(|| {
    let mut rng = Rng::new("athlete-frame-speed");
    let (mut sum, mut n) = ([(0.0, 0.0); POSITION_COUNT], [0.0; POSITION_COUNT]);
    for _ in 0..40_000 {
        let (shape, frame, _, _, _) = draw_shape(&mut rng);
        let k = best_fit(&shape, frame).0;
        sum[k.index()].0 += speed_base(frame, k).0;
        sum[k.index()].1 += frame.1;
        n[k.index()] += 1.0;
    }
    std::array::from_fn(|k| if n[k] > 0.0 { (sum[k].0 / n[k], sum[k].1 / n[k]) } else { (SPEED_MIX[k], 0.0) })
});

/// Speed-and-burst rating points (the forty's 0.75 speed + 0.25 burst mix)
/// a man has for each 10 lb he plays at over his spot's typical frame (the
/// forty by weight lane, 2026-12-20; sized again 2026-12-22, when talent at
/// 14 stopped setting a boy's weight). Sized so the drafted men of 32
/// classes of 250,000 run what the real combine's heavier men run
/// (nflverse 2005-2025, `data/real-world/forty_weight.json`, read by
/// `bench_check`). The forty already reads his mass on its own (0.033 s a
/// 10 lb, `body::forty_weight`); where real heavier men run slower than
/// that a heavier man is slower for his size, and at receiver and safety,
/// where they run about as fast as lighter men, quicker. Drafted men's
/// forty per 10 lb at the same slot, engine (real): QB 0.047 (0.053), RB
/// 0.031 (0.031), WR 0.018 (0.018), TE 0.064 (0.069), OT 0.056 (0.058),
/// IOL 0.043 (0.055), EDGE 0.053 (0.051), DT 0.070 (0.060), LB 0.050
/// (0.044), CB 0.029 (0.021), S 0.015 (0.007). Until 2026-12-22 the sizes
/// ran two to five times the slopes they gave (LB -9.0), because a better
/// prospect was drawn both heavier and faster and the draft mixed the two.
/// No top or floor. Proposed, not confirmed. Order: `Position::ALL`.
pub const SPEED_FOR_SIZE: [f64; POSITION_COUNT] =
    [-0.4, 0.0, 1.0, -6.3, -1.8, -1.4, -2.2, -3.8, -2.0, 0.2, 4.6, 0.0, 0.0, 0.0];

/// His speed for his size at his spot. The frame's blend of what bodies
/// like his run (`speed_base`) rightly sets each spot's speed, but inside
/// one spot it read his frame's likeness to the other spots, so a heavier
/// linebacker or defensive tackle looked more like a lighter, faster spot's
/// body: drafted linebackers ran 0.010 s slower per 10 lb at the same slot
/// (real 0.044), defensive tackles 0.012 (real 0.060), safeties 0.023
/// (real 0.007). Inside his spot his speed for his size now comes from the
/// weight his frame plays at against his spot's typical frame
/// (`SPEED_FOR_SIZE`), about the spot's mean, so a spot's speed doesn't
/// move with talent either. Kickers, punters and snappers keep theirs.
fn speed_for_size(mix: f64, natural: Position, fw: f64) -> f64 {
    if matches!(natural, Position::K | Position::P | Position::LS) {
        return mix;
    }
    let k = SPEED_FOR_SIZE[natural.index()];
    let (mean_mix, mean_fw) = FRAME_SPEED[natural.index()];
    mean_mix + k * (size_z(natural, fw) - size_z(natural, mean_fw))
}

/// The z-score behind a talent (`player::talent_from_z` inverted).
fn talent_z(talent: f64) -> f64 {
    let knee = 45.0 + TALENT_SD * 1.6;
    if talent <= knee {
        (talent - 45.0) / TALENT_SD
    } else {
        1.6 + (-TALENT_SD + (TALENT_SD * TALENT_SD + 11.0 * (talent - knee)).sqrt()) / 5.5
    }
}

/// How a staff weighs a fit at each position against the others. A coach
/// judges a boy against what players at each position usually look like, and
/// positions that blend many skills (linebacker, safety, tight end) rarely
/// show one standout trait the way a receiver's hands or a lineman's size do.
/// These factors are set once, from a large sample of athletes, so that the
/// spots athletes suit best come out in the real shares of high school
/// rosters. They describe how coaches compare, not any one player.
static FIT_SCALE: LazyLock<[f64; POSITION_COUNT]> = LazyLock::new(|| {
    let mut rng = Rng::new("athlete-fit-calibration");
    let sample: Vec<[f64; POSITION_COUNT]> = (0..40_000)
        .map(|_| {
            let (shape, (h, w), _, _, _) = draw_shape(&mut rng);
            Position::ALL.map(|p| overall_for(p, &shape) * (1.0 - misfit(h, w, p)))
        })
        .collect();
    let total: f64 = Position::ALL.iter().map(|&p| roster_need(p)).sum();
    let mut scale = [1.0; POSITION_COUNT];
    for _ in 0..300 {
        let mut count = [0.0; POSITION_COUNT];
        for row in &sample {
            count[argmax_scaled(row, &scale)] += 1.0;
        }
        for pos in PLACED {
            let k = pos.index();
            let target = roster_need(pos) / total;
            let actual = (count[k] / sample.len() as f64).max(1e-4);
            scale[k] *= clamp(0.2 * (target / actual).same_ln(), -0.004, 0.004).same_exp();
        }
    }
    scale
});

fn argmax_scaled(row: &[f64; POSITION_COUNT], scale: &[f64; POSITION_COUNT]) -> usize {
    PLACED
        .iter()
        .map(|p| p.index())
        .max_by(|&a, &b| (row[a] * scale[a]).same_cmp(&(row[b] * scale[b])))
        .expect("positions")
}

/// The position a shape suits best, and his overall there.
fn best_fit(shape: &Attributes, frame: (f64, f64)) -> (Position, f64) {
    let row = Position::ALL.map(|p| overall_for(p, shape) * (1.0 - misfit(frame.0, frame.1, p)));
    let k = argmax_scaled(&row, &FIT_SCALE);
    (Position::ALL[k], overall_for(Position::ALL[k], shape))
}

/// Ceilings, his body, his natural position and his will (against the boys
/// of that spot) for a new athlete of the given talent. Talent is how
/// good he can become at the spot that suits him best.
pub(crate) fn create(rng: &mut Rng, talent: f64) -> (Attributes, Body, Position, Will) {
    let (mut shape, (fh, fw), mut will, explosive, frame_parts) = draw_shape(rng);
    let (natural, fit) = best_fit(&shape, (fh, fw));
    // Inside his spot his frame no longer sets his strength (the strength
    // draw lane, 2026-12-20). The frame's likeness to each spot's elite
    // shape chose his spot, but inside one spot a heavier frame looked more
    // like the next heavier spot's and drew its strength: drafted edges
    // benched 2.0 more reps per 10 lb (real 0.81), the line 1.5 (real
    // 0.45). Real heavier men at one spot bench more mostly by their mass,
    // which the bench and the engine read on their own; his strength for
    // his size comes in `strength_for_size`. Each spot keeps its mean.
    let means = FRAME_MEANS[natural.index()];
    let d = means[0] - frame_parts[0];
    shape.add(Attr::Strength, d);
    shape.add(Attr::LowerBody, d);
    // His feet and bend the same way (the bend by size lane, 2026-12-21):
    // inside his spot they come back to the spot's mean, and his size sets
    // them in `feet_for_size`.
    for i in [1, 2] {
        shape.add(FRAME_PARTS[i], means[i] - frame_parts[i]);
    }
    untilt(&mut shape, natural, (fh, fw));
    // Talent is his overall at his best spot. The skills that spot needs rise
    // together, each about his talent as his leanings say.
    // Everything else scales with talent the way his leanings say.
    let scale = talent / fit;
    // Physical study item 21: the old "94 rule" squeezed an elite's key
    // skills together so none passed 94 (a 99 wall's leftover). Real
    // first-rounders' profiles are no more even than anyone's, so his
    // leanings spread at every talent; the thin top and the shift below
    // keep his overall at his talent.
    let spread = 0.5 * scale;
    // Speed and burst are his own roll, not his football talent's (speed
    // update S1, S2): his explosiveness on top of what bodies like his run.
    // A spot that reads speed counts it in his talent, so there his roll
    // leans toward his talent and his skills carry the rest, with no lean
    // left between speed and skills among the players who make it.
    let speed_share = weight(natural, Attr::Speed) + weight(natural, Attr::Acceleration);
    let lean = speed_lean(speed_share);
    let roll = thin_roll(lean * talent_z(talent) + (1.0 - lean * lean).sqrt() * explosive, lean);
    let (mix, lead) = speed_base((fh, fw), natural);
    let mix = speed_for_size(mix, natural, fw);
    let speed = mix - 0.25 * lead + SPEED_SD * roll;
    let accel = mix + 0.75 * lead + SPEED_SD * roll;
    let mut base = Attributes::default();
    for a in Attr::ALL {
        let v = match a {
            Attr::Speed => speed,
            Attr::Acceleration => accel,
            _ if weight(natural, a) > 0.0 => talent + (shape.get(a) - fit) * spread,
            _ => shape.get(a) * scale,
        };
        base.set(a, v);
    }
    // What his frame takes off his overall against his spot's typical
    // frame, in his speed and burst and in his other physical ratings, is
    // made up where his body plays (`body_make_up`); the rest, his own roll
    // and the thin top, by every skill alike below.
    if speed_share < 1.0 {
        let t = &FRAME_TILT[natural.index()];
        // The typical frame runs through the same speed for size as he
        // does, so what he is slower by is his size's, not a gap between
        // the spot's mean blend and the blend at its mean frame (a constant
        // that made up every tackle's overall in technique).
        let (mix0, lead0) = speed_base(t.mean, natural);
        let mix0 = speed_for_size(mix0, natural, t.mean.1);
        let slower = weight(natural, Attr::Speed) * ((mix0 - mix) - 0.25 * (lead0 - lead))
            + weight(natural, Attr::Acceleration) * ((mix0 - mix) + 0.75 * (lead0 - lead));
        let (dh, dw) = (fh - t.mean.0, fw - t.mean.1);
        let framed = spread * (t.body.0 * dh + t.body.1 * dw);
        body_make_up(&mut base, natural, slower - framed);
    }
    // His skills make up what his speed doesn't, so his overall there is his
    // talent, read after the thin top (a key past the knee counts for less,
    // so an elite's skills carry a little more to make it up).
    if speed_share < 1.0 {
        for _ in 0..8 {
            let mut thinned = base;
            thin_tops(&mut thinned);
            let short = (talent - overall_for(natural, &thinned)) / (1.0 - speed_share);
            if short.abs() < 0.01 {
                break;
            }
            for a in Attr::ALL {
                if weight(natural, a) > 0.0 && !matches!(a, Attr::Speed | Attr::Acceleration) {
                    base.add(a, short);
                }
            }
        }
    }
    // His body ties to his leanings at safety and linebacker (safety
    // proposal D, linebacker L3; Cain's yes 2026-11-07): a heavier man leans
    // to hitting (and a slower linebacker too), a lighter or faster one to
    // range and coverage, at the same overall.
    body_lean(&mut base, natural, talent, fw, roll);
    strength_for_size(&mut base, natural, talent, fw);
    feet_for_size(&mut base, natural, talent, fw);
    let mut ceilings = Attributes::default();
    let mut strength_noise = 0.0;
    for a in Attr::ALL {
        if a == Attr::LowerBody {
            continue;
        }
        let n = rng.normal(0.0, 4.0);
        if a == Attr::Strength {
            strength_noise = n;
        }
        ceilings.set(a, clamp(base.get(a) + n, MIN_RATING, RATING_BOUND));
    }
    let n = lower_with(strength_noise, 4.0, base.get(Attr::LowerBody).same_bits() as u32);
    ceilings.set(Attr::LowerBody, clamp(base.get(Attr::LowerBody) + n, MIN_RATING, RATING_BOUND));
    best_spot(natural, &mut ceilings, |_| true);
    let (height, frame_height) = fitted_height(natural, fh, fw, talent);
    let frame = fitted_frame(natural, fw);
    let weight = clamp(playing_weight(frame, natural) * (1.0 - boy_share(natural)), WEIGHT_RANGE.0, WEIGHT_RANGE.1);
    let mut body = Body::grown(natural, height, weight, rng);
    body.frame_weight = frame;
    body.frame_height = frame_height;
    thin_tops(&mut ceilings);
    let (mean, sd) = EFFORT_MEANS[natural.index()];
    will.effort = (will.effort - mean) / sd;
    (ceilings, body, natural, will)
}

/// The most a skill can give way to `best_spot`, in rating points times its
/// share of the other spot's overall.
const SPOT_CUT: f64 = 200.0;

/// His best spot is his best spot: where another position would rate him
/// higher, the skills only that position uses give way until it doesn't,
/// each by what that position asks of it, the least change that does it.
/// Only skills: the body is his own, and elusiveness is rated for his size
/// (update 3, A2), so a Sewell keeps his moves. A skill a spot barely reads
/// barely gives way (`SPOT_CUT`): until 2026-12-25 every such skill lost the
/// same points with no end to it, and a corner's overall holds 1% of hands
/// and 2% of composure, so one point of overall over cost a safety 30 of
/// each. 89% of a world's FBS safeties and 54% of its NFL ones had hands of
/// 1 to 12, and so did tight ends' vision, tackles' communication and
/// linebackers' press. `only` picks the skills that may give way.
fn best_spot(natural: Position, ceilings: &mut Attributes, only: impl Fn(Attr) -> bool) {
    let best = overall_for(natural, ceilings) * 0.95;
    let mut taken = Attributes::filled(0.0);
    for _ in 0..3 {
        for q in PLACED {
            let excess = overall_for(q, ceilings) - best;
            if q == natural || excess <= 0.0 {
                continue;
            }
            let own: Vec<(Attr, f64)> = Attr::ALL
                .iter()
                .filter(|&&a| {
                    weight(natural, a) == 0.0
                        && weight(q, a) > 0.0
                        && a != Attr::Elusiveness
                        && ATTRIBUTE_PROFILES[a.index()].group != AttributeGroup::Physical
                        && only(a)
                })
                .map(|&a| (a, weight(q, a)))
                .collect();
            if own.is_empty() {
                continue;
            }
            let square: f64 = own.iter().map(|(_, w)| w * w).sum();
            for (a, w) in own {
                let cut = (excess / square * w).min((SPOT_CUT * w - taken.get(a)).max(0.0));
                taken.add(a, cut);
                ceilings.set(a, (ceilings.get(a) - cut).max(MIN_RATING));
            }
        }
    }
}

/// The mean of the best spot's overall in the boys' shapes (`best_fit`)
/// among the boys whose best spot is each position: what talent is read
/// against as it scales a shape (`create`).
static TYPICAL_FIT: LazyLock<[f64; POSITION_COUNT]> = LazyLock::new(|| {
    let mut rng = Rng::new("athlete-typical-fit");
    let (mut sum, mut n) = ([0.0; POSITION_COUNT], [0.0; POSITION_COUNT]);
    for _ in 0..20_000 {
        let (shape, frame, _, _, _) = draw_shape(&mut rng);
        let (k, fit) = best_fit(&shape, frame);
        sum[k.index()] += fit;
        n[k.index()] += 1.0;
    }
    let all = sum.iter().sum::<f64>() / n.iter().sum::<f64>();
    std::array::from_fn(|k| if n[k] > 100.0 { sum[k] / n[k] } else { all })
});

/// What a man has of a skill he gave up as a boy (`development::unrelated`),
/// as a share of its ceiling: FBS linemen and linebackers have 0.38 to 0.45 of
/// their composure's (`positions`).
const GIVEN_UP: f64 = 0.4;

/// A man from a file saved when `best_spot` took whole skills: each skill
/// below what any boy of his talent is drawn with is drawn again as his own
/// (his id sets it), gives way as a new boy's does, and he has as much of
/// it today as he has of the skills his spot uses.
pub(crate) fn skills_after_load(p: &mut Player) {
    if p.position.is_specialist() {
        return;
    }
    let scale = p.original_potential / TYPICAL_FIT[p.position.index()];
    // `leaning`'s low end, less three spreads of the ceiling's own draw.
    let least = 38.0 * scale - 12.0;
    let mut rng = Rng::new(p.id.wrapping_mul(0x9E37_79B9) ^ 0x4A4D_5EED);
    let mut back = Vec::new();
    let (mut have, mut of) = (0.0, 0.0);
    for a in Attr::ALL {
        let z = rng.normal(0.0, 1.0);
        let skill = ATTRIBUTE_PROFILES[a.index()].group != AttributeGroup::Physical
            && a != Attr::Elusiveness
            && a.category() != crate::attributes::Category::KickingAndSnapping;
        if skill && p.ceilings.get(a) < least {
            back.push(a);
            p.ceilings.set(a, thin_top(leaning(z) * scale));
        } else if skill && weight(p.position, a) > 0.0 {
            have += p.attributes.get(a);
            of += p.ceilings.get(a);
        }
    }
    if back.is_empty() || of <= 0.0 {
        return;
    }
    best_spot(p.position, &mut p.ceilings, |a| back.contains(&a));
    for a in back {
        let given_up = crate::development::unrelated(p.position, a, false);
        let share = if given_up { GIVEN_UP } else { clamp(have / of, 0.0, 1.0) };
        let now = p.attributes.get(a);
        p.attributes.set(a, (p.ceilings.get(a) * share).max(now));
    }
}

/// Where a rating or ceiling starts to thin out, and how fast it thins
/// past it (physical study items 1, 17 and 18, Cain 2026-11-15: no 99
/// wall, a thin top). With the wall gone the draw and the growth ran to
/// 130-150 (`top_check`, eight classes). Past the knee each point of draw
/// counts for less, on a log curve with no top, so a freak still stands
/// out but 100+ is about as rare as a 4.25 forty: a drafted man's key skill
/// past 100 about 0.1 to 0.7 a draft (real 4.25 forties 0.19). Strength and
/// lower body keep a fat top (item 3). Proposed, not confirmed.
pub const TOP_KNEE: f64 = 95.0;
pub const TOP_ROOM: f64 = 3.0;

/// A value past the knee, thinned (`TOP_KNEE`).
pub fn thin_top(v: f64) -> f64 {
    let (k, r) = (TOP_KNEE, TOP_ROOM);
    if v <= k { v } else { k + r * (1.0 + (v - k) / r).same_ln() }
}

/// The draw a thinned value stands for (`thin_top` undone).
pub fn raw_top(v: f64) -> f64 {
    let (k, r) = (TOP_KNEE, TOP_ROOM);
    if v <= k { v } else { k + r * (((v - k) / r).same_exp() - 1.0) }
}

/// A rating or ceiling that moved from `start` to `end`: a rise past the
/// knee is taken on the draw's scale and thinned back, so it counts for
/// less the nearer he is to the top, as at creation (physical study items 1
/// and 17). A fall, or a rise that stays under the knee, is as it was.
pub fn top_up(start: f64, end: f64) -> f64 {
    if end <= start || end <= TOP_KNEE {
        return end;
    }
    thin_top(raw_top(start) + (end - start))
}

/// `top_up` for one attribute: the strength pair keeps its fat top (item 3)
/// and moves as it was.
pub fn top_up_attr(a: Attr, start: f64, end: f64) -> f64 {
    if matches!(a, Attr::Strength | Attr::LowerBody) { end } else { top_up(start, end) }
}

/// Raises (or lowers) one ceiling by `d` through `top_up_attr`.
pub fn move_ceiling(c: &mut Attributes, a: Attr, d: f64) {
    let was = c.get(a);
    c.set(a, top_up_attr(a, was, was + d));
}

/// Every ceiling but the strength pair through `thin_top`.
pub fn thin_tops(c: &mut Attributes) {
    for a in Attr::ALL {
        if !matches!(a, Attr::Strength | Attr::LowerBody) {
            c.set(a, thin_top(c.get(a)));
        }
    }
}

/// A linebacker plays near the combine's weight (bug 310): a frame far off
/// it carries less of the gap, so a heavy, slow linebacker isn't a
/// defensive end's body.
fn lb_weight(natural: Position, w: f64) -> f64 {
    if natural != Position::LB {
        return w;
    }
    let wm = combine_size(Position::LB).2;
    wm + LB_WEIGHT_SPREAD * (w - wm)
}

/// The share of a linebacker frame's distance from the combine's weight he
/// keeps: half brings the generator's spread from 20 lb to 9 (real 10), its
/// heavy men (over 245) from 259 to 250 lb (real 253) and its slow ones
/// (over 4.82) from 253 to 242 (real 245). Proposed, not confirmed.
const LB_WEIGHT_SPREAD: f64 = 0.5;

/// Rating points moved from range to hitting per ten pounds over the
/// combine's weight: safeties 0.73, linebackers 1.33, and 1.5 more per sd of a
/// linebacker's speed roll under the mean (D, L3). Proposed, not confirmed:
/// sized so the generator's heavy and slow men match the real raw slopes on
/// run tackles, stops and catch rate allowed. Since the strength draw lane
/// (2026-12-20) the hitting side is the tackling and the punch, not the
/// strength pair: a heavier man's strength comes from `STRENGTH_FOR_SIZE`,
/// sized on the real combine's bench. Were 2 and 3 until the frame's tilt
/// on the leanings came off (`untilt`, 2026-12-20): that tilt had worked
/// against the lean (a heavy safety had to out-cover a linebacker to stay
/// a safety), so the lean was sized on top of it; then 1.2 and 2, until
/// his body's make-up went on what a heavier man wins with
/// (`body_make_up`, 2026-12-21), which moves part of the trade itself.
/// 0.73 and 1.33 keep the net trade from range to hitting the sizes were
/// fitted on: Tackling less Zone Coverage at the same overall, a 10 lb
/// heavier safety 2.22 points (fitted 2.23), a linebacker 3.82 (3.81).
const LEAN_S: f64 = 0.73;
const LEAN_LB: f64 = 1.33;
const LEAN_LB_SLOW: f64 = 1.5;

/// The body-to-leaning tie at safety and linebacker (D, L3): rating points
/// moved from range to hitting per ten pounds over the combine's weight at
/// his position (and per sd of speed roll under the mean at linebacker),
/// with his overall there kept at his talent.
fn body_lean(base: &mut Attributes, natural: Position, talent: f64, fw: f64, roll: f64) {
    let (hit, range): (&[Attr], &[Attr]) = match natural {
        Position::S => (&[Attr::Tackling, Attr::Physicality], &[Attr::ZoneCoverage, Attr::ManCoverage, Attr::Pursuit]),
        Position::LB => {
            (&[Attr::Tackling, Attr::BlockShedding], &[Attr::ZoneCoverage, Attr::ManCoverage, Attr::Pursuit])
        }
        _ => return,
    };
    let z = size_z(natural, fw);
    let x = match natural {
        Position::S => LEAN_S * z,
        _ => LEAN_LB * z - LEAN_LB_SLOW * roll,
    };
    let x = clamp(x, -12.0, 12.0);
    for &a in hit {
        base.add(a, x);
    }
    for &a in range {
        base.add(a, -x);
    }
    hold_overall(base, natural, talent);
}

/// Strength and lower-body rating points a man has for each 10 lb he plays
/// at over his spot's combine weight, at the same overall (the strength
/// draw lane, 2026-12-20; sized again 2026-12-22, when talent at 14 stopped
/// setting a boy's weight). Sized so the drafted men of 32 classes of
/// 250,000 bench what the real combine's heavier men bench at the same
/// draft slot (nflverse 2005-2025, `data/real-world/bench_weight.json`,
/// read by `bench_check`): the bench reads his mass on its own (0.73 reps a
/// 10 lb), so where real heavier men bench less than their mass gives (the
/// line, tight ends, edges, quarterbacks) a heavier man is a little weaker
/// for his size, and where they bench more (backs, receivers, corners,
/// safeties) a little stronger. Drafted men's reps per 10 lb at the same
/// slot, engine (real): QB 0.46 (raw 0.79, 18 men at the same slot), RB
/// 0.90 (0.89), WR 1.03 (1.12), TE 0.58 (0.44), OT 0.60 (0.43), IOL 0.21
/// (0.41), EDGE 0.63 (0.78), DT 0.64 (0.58), LB 0.95 (0.89), CB 1.17
/// (1.05), S 1.46 (1.79), each within about 2 of its noise (0.17) of real.
/// The linebackers' and safeties' strength used to come from the body lean
/// (`body_lean`), sized on run tackles; it comes from here now. No top or
/// floor: a freak's size and strength are his own. Proposed, not
/// confirmed. Order: `Position::ALL`.
pub const STRENGTH_FOR_SIZE: [f64; POSITION_COUNT] =
    [-0.3, 1.2, 1.4, -1.4, -1.4, -1.0, -1.3, -0.1, 1.0, 1.3, 2.9, 0.0, 0.0, 0.0];

/// His strength for his size at his spot (`STRENGTH_FOR_SIZE`), by the
/// weight his spot's program puts him at, his overall there kept.
fn strength_for_size(base: &mut Attributes, natural: Position, talent: f64, fw: f64) {
    let k = STRENGTH_FOR_SIZE[natural.index()];
    if k == 0.0 {
        return;
    }
    let x = k * size_z(natural, fw);
    base.add(Attr::Strength, x);
    base.add(Attr::LowerBody, x);
    hold_overall(base, natural, talent);
}

/// Agility points a man has for each 10 lb he plays at over his spot's
/// combine weight, at the same overall (the bend by size lane, 2026-12-21).
/// Before it his frame's likeness to the next heavier spot's elite shape and the
/// make-up at his overall gave a heavier man at one spot about a point a
/// 10 lb more Agility and Flexibility, so heavier linemen ran the 3-cone
/// and the shuttle nearly as fast as light ones: drafted tackles 0.031 s
/// slower a 10 lb in the 3-cone at the same overall (real 0.114 at the same
/// slot), guards and centers 0.024 (0.099), defensive tackles 0.032
/// (0.103), tight ends 0.052 (0.079). The drills read his weight on their
/// own (`body.rs`, `Drills::means`), so the real slope sets how quick a
/// heavier man is for his size. Sized with `BEND_FOR_SIZE` on 32 classes of
/// 250,000 so the drafted men run the real combine's 3-cone and 20-yard
/// shuttle a 10 lb at the same draft slot (nflverse 2005-2025,
/// `data/real-world/agility_weight.json`, read by `agility_check`). At the
/// same slot, drafted men's 3-cone and shuttle seconds a 10 lb, engine
/// (real), sized again 2026-12-22 when talent at 14 stopped setting a boy's
/// weight: QB 0.079 and 0.057 (0.062 and 0.050), RB 0.039 and 0.031 (0.042
/// and 0.033), WR 0.034 and 0.020 (0.031 and 0.019), TE 0.085 and 0.059
/// (0.079 and 0.052), OT 0.124 and 0.084 (0.114 and 0.074), IOL 0.099 and
/// 0.064 (0.099 and 0.066), EDGE 0.076 and 0.045 (0.068 and 0.040), DT
/// 0.106 and 0.066 (0.103 and 0.060), LB 0.054 and 0.035 (0.037 and
/// 0.024), CB 0.022 and 0.014 (0.016 and 0.013), S 0.047 and 0.029 (0.026
/// and 0.020); each position's mean as before. No top or floor. Proposed,
/// not confirmed. Order: `Position::ALL`.
pub const FEET_FOR_SIZE: [f64; POSITION_COUNT] =
    [-1.5, 0.4, 2.0, -2.0, -5.5, -2.1, 0.7, -2.0, 2.8, 3.0, 3.5, 0.0, 0.0, 0.0];

/// Flexibility points a man has for each 10 lb he plays at over his spot's
/// combine weight, at the same overall: the 3-cone's bend once `FEET_FOR_SIZE` sets the
/// shuttle's feet (the bend by size lane). Proposed, not confirmed. Order:
/// `Position::ALL`.
pub const BEND_FOR_SIZE: [f64; POSITION_COUNT] =
    [0.6, 1.8, 1.4, -1.0, -2.0, -2.0, -0.3, -2.3, 2.5, 3.2, 3.0, 0.0, 0.0, 0.0];

/// His feet and bend for his size at his spot (`FEET_FOR_SIZE`,
/// `BEND_FOR_SIZE`), by the weight his spot's program puts him at, his
/// overall there kept.
fn feet_for_size(base: &mut Attributes, natural: Position, talent: f64, fw: f64) {
    let (ka, kf) = (FEET_FOR_SIZE[natural.index()], BEND_FOR_SIZE[natural.index()]);
    if ka == 0.0 && kf == 0.0 {
        return;
    }
    let z = size_z(natural, fw);
    base.add(Attr::Agility, ka * z);
    base.add(Attr::Flexibility, kf * z);
    // His skills make up what his feet and bend moved, on the technique his
    // body plays with (`body_make_up`).
    hold_overall(base, natural, talent);
}

/// His skills make up what a body lean moved, so his overall at his spot
/// stays his talent (`body_make_up`).
fn hold_overall(base: &mut Attributes, natural: Position, talent: f64) {
    body_make_up(base, natural, talent - overall_for(natural, base));
}

/// The skills that run on quickness and range: covering, chasing, the
/// finesse rush, routes and the release, making men miss, blocking in
/// space. A heavier, slower man at a spot is not the better cover man or
/// route runner for it.
fn range_skill(a: Attr) -> bool {
    use Attr::*;
    matches!(
        a,
        ZoneCoverage | ManCoverage | Pursuit | FinesseRush | RouteRunning | Release | Elusiveness | BlockingInSpace
    )
}

/// Overall points his body costs him (or gives him) at his spot, made up
/// on the technique his body plays with (the make-up lane, 2026-12-21):
/// every technical skill his spot counts but the quickness and range ones
/// (`range_skill`), none on his mind or his body. A man heavier and slower
/// than his spot's typical man is held at his talent by what a heavier man
/// wins with, the power rush, the shed, the anchor, the run block, the
/// tackle, the press, the contested ball, his hands; a lighter, faster one
/// carries less of them. Before, the make-up went on every rating his spot
/// counts alike, so a 10 lb heavier edge drew 0.17 more Zone Coverage, 0.24
/// more Finesse Rush, 0.25 more Pursuit and Motor and 0.23 more
/// Flexibility at the same overall, and a heavier tight end 0.36 more
/// Route Running; now the edge draws about 0.75 more Power Rush, Block
/// Shedding, Anchor, Hand Use and Tackling and nothing more of the rest,
/// the tight end 0.85 more Run Blocking, Pass Blocking and Catching
/// (`weight_skills`). Real heavier men at one spot at the same draft slot stop
/// more runs at the line (edges +3% a 10 lb, linebackers +4%, safeties
/// +13%), miss fewer tackles (linebackers -6%, corners -5%) and give up
/// more catches in coverage (linebackers +1.2%) (`ab_real.json`, held at
/// the pick).
fn body_make_up(base: &mut Attributes, natural: Position, points: f64) {
    let plays = |a: Attr| {
        weight(natural, a) > 0.0 && ATTRIBUTE_PROFILES[a.index()].group == AttributeGroup::Technical && !range_skill(a)
    };
    let total: f64 = Attr::ALL.iter().filter(|&&a| plays(a)).map(|&a| weight(natural, a)).sum();
    if total <= 0.0 {
        return;
    }
    for a in Attr::ALL {
        if plays(a) {
            base.add(a, points / total);
        }
    }
}

/// How sharp a staff's eye for a player's real position is, 0-1: a high
/// school coach with little time sees less than a college staff, and NFL
/// scouts see the most.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Eye {
    /// Share of the read that comes from where he is headed rather than what he is now.
    pub insight: f64,
    /// Misreads in rating points, attribute by attribute.
    pub noise: f64,
    /// Which staff is looking: each staff misreads a player its own way.
    pub staff: u32,
}

impl Eye {
    /// A coach's eye from his 1-20 skill (teaching and scheme).
    pub fn coach(skill: f64) -> Eye {
        let s = clamp(skill / 20.0, 0.0, 1.0);
        Eye { insight: 0.25 + 0.5 * s, noise: 7.0 - 5.0 * s, staff: 0 }
    }
    /// The same eye belonging to a particular staff.
    pub fn staff(self, staff: u32) -> Eye {
        Eye { staff, ..self }
    }
    pub const NFL_SCOUTS: Eye = Eye { insight: 0.65, noise: 2.5, staff: 0x4E46_4C00 };
}

/// What a staff thinks each attribute will become. Staffs read where a player
/// is headed with errors that depend on their eye and on how much film he
/// has, and an early bloomer's body fools the less sharp ones: at 15 a boy
/// who matured early looks faster and stronger than he will be next to his
/// peers, and a late bloomer looks smaller than he is.
fn perceived(p: &Player, eye: Eye) -> Attributes {
    // A staff's misread of a player sticks: the same staff sees him the same way next year.
    let mut misread = Rng::new(p.id.wrapping_mul(0x9E37_79B9) ^ eye.staff);
    let age = p.age as f64;
    // Older players have more film: every staff reads them better.
    let noise = eye.noise * clamp(1.0 - 0.1 * (age - 14.0), 0.5, 1.0);
    let bloom_shows = (1.0 - eye.insight) * clamp((19.0 - age) / 5.0, 0.0, 1.0);
    let mut out = p.outlook_ratings();
    for a in Attr::ALL {
        let physical = ATTRIBUTE_PROFILES[a.index()].group == crate::attributes::AttributeGroup::Physical;
        let illusion = if physical { -3.0 * p.bloom * bloom_shows } else { 0.0 };
        out.set(a, out.get(a) + illusion + misread.normal(0.0, noise));
    }
    out
}

/// How badly a frame misfits a position, as a share of his rating there:
/// nobody puts a 5'9" boy at tackle. Weight can move about 25 pounds with a
/// weight program, height can't. Measured on the frame he'd have as a draft
/// prospect, against the real combine. Coaches start to mind height half a
/// spread from the position's average (update 3, A18; was a whole spread,
/// which left backs and safeties tall and interior linemen short).
fn misfit(height: f64, weight: f64, pos: Position) -> f64 {
    let (hm, hs, wm, ws) = combine_size(pos);
    let h = (height - hm) / hs;
    let w = ((weight - wm).abs() - 25.0).max(0.0) / ws;
    let over = |z: f64, band: f64| (z.abs() - band).max(0.0);
    clamp(0.04 * over(h, 0.5).same_powi(2) + 0.04 * over(w, 1.0).same_powi(2), 0.0, 0.5)
}

fn player_misfit(p: &Player, pos: Position) -> f64 {
    misfit(p.body.frame_height, p.body.frame_weight, pos)
}

/// The height of a frame from before 2026-12-22, when it wasn't kept: how
/// tall he is less the inches his talent at 14 moved him by. How tall he is
/// today stays.
pub(crate) fn frame_height_after_load(p: &mut Player) {
    p.body.frame_height = p.body.height - talent_inches(p.original_potential);
}

/// What a boy of a given promise usually shows at each spot in an open
/// career, against the average spot, in rating points. A staff there goes by
/// what he can do today and what he will learn (`outlook::ratings`), and at
/// 14 that is not the same yardstick everywhere: a passer's reads and touch
/// are the furthest from done, while a runner's legs already show. Judged on
/// one yardstick, boys with an arm were lined up at running back and tight
/// end (4.0 of 100 high school seniors were quarterbacks, 5.8 in a standard
/// career). Coaches know what a 14-year-old quarterback looks like, so each
/// spot has its own, as `FIT_SCALE` gives it at creation: set on a class of
/// 250,000, once with every boy used like most men at his spot and once with
/// a role for each of them, so that the spots come out in a standard career's
/// shares on the average of the two, and again on the same class when skills
/// were linked to what they stand on (`carry`). A kicker's and a punter's shares don't
/// answer to it. Proposed, not confirmed.
const OPEN_FIT: [f64; POSITION_COUNT] =
    [-3.1, 1.7, -0.95, -0.45, 0.05, -0.3, -0.75, -0.7, -0.9, -0.45, -1.35, 0.0, 0.1, 0.0];

/// How well he fits each position as a staff sees him, in rating points.
pub fn fits(p: &Player, eye: Eye) -> [f64; POSITION_COUNT] {
    fits_as(p, perceived(p, eye), |_, _| ())
}

/// How he rates at every spot by where he is headed, his frame's misfit
/// taken off: what every staff's read of him is an error around (`fits`).
pub(crate) fn rates_at(p: &Player) -> [f64; POSITION_COUNT] {
    fits_as(p, p.outlook_ratings(), |_, _| ())
}

/// The same for a man who has a spot: what a staff weighing a move counts
/// on. A college staff knows what his legs are worth among the men there
/// (`legs_there`), and in an open career every staff knows he would be
/// taught what the new job asks and his own never did (`new_job`).
fn fits_moved(p: &Player, eye: Eye) -> [f64; POSITION_COUNT] {
    let level = p.train.ctx(p, None, None).level;
    fits_as(p, perceived(p, eye), |pos, seen| {
        if pos.is_specialist() {
            return;
        }
        if p.learning.is_some() && pos != p.position {
            crate::new_job::Move::new(p.position, pos, level).in_time(seen);
        }
        if level != Level::HS {
            legs_there(p, pos, level, seen);
        }
    })
}

/// His speed, burst and feet as they play at a spot whose usual man is
/// lighter. All three are rated for his size: an edge rusher of 236 lb with
/// a Speed of 77 runs his forty like a receiver of 186 lb with 64
/// (`body::forty_weight`), and he cuts slower than the same Agility does at
/// a lighter weight (`game::roster::GamePlayer::cut`). A staff that carried
/// the ratings over as they stood made receivers of edge rushers: 9 of 100
/// moves on a settled career, where real rosters have 0.1
/// (`docs/trials/position-switches.md`). He is weighed as he would play
/// after a year in that spot's program, a third of the way to its weight.
/// Being lighter than the usual man gives him nothing back here: what he
/// lacks in mass isn't in his ratings either. A high school coach reads the
/// ratings as they stand, since `OPEN_FIT` sets how many boys play each spot
/// on that read.
fn legs_there(p: &Player, pos: Position, level: Level, seen: &mut Attributes) {
    let aim = program_weight(pos, p.outlook(), p.body.frame_weight);
    let year = crate::development::weight_room_pace(false, 10.0, 0.0);
    let weight = p.body.weight + year * (aim - p.body.weight);
    let usual = crate::game::synthetic::typical_body(level, pos).1;
    if weight <= usual {
        return;
    }
    let slower = (crate::body::forty_weight(weight) - crate::body::forty_weight(usual)) / FORTY_POINT;
    seen.add(Attr::Speed, -slower);
    seen.add(Attr::Acceleration, -slower);
    let point = if seen.get(Attr::Agility) >= 60.0 { 0.004 } else { 0.0022 };
    seen.add(Attr::Agility, -0.002 * (weight - usual) / point);
}

/// Seconds of a forty in a point of Speed and Acceleration
/// (`game::roster::GamePlayer::forty`).
const FORTY_POINT: f64 = 0.0124;

/// How well he fits each position on these ratings, with what `taught` adds
/// to them there.
fn fits_as(p: &Player, seen: Attributes, taught: impl Fn(Position, &mut Attributes)) -> [f64; POSITION_COUNT] {
    let mut out = [0.0; POSITION_COUNT];
    for pos in Position::ALL {
        let mut there = seen;
        taught(pos, &mut there);
        let usual = if p.learning.is_some() { OPEN_FIT[pos.index()] } else { 0.0 };
        out[pos.index()] = (overall_for(pos, &there) - usual) * (1.0 - player_misfit(p, pos));
    }
    out
}

/// Moves a player to a position: his weight follows the position's (a
/// receiver turned tight end eats, a tight end turned tackle eats more) within
/// what his frame allows, and his card records the change.
pub fn set_position(p: &mut Player, pos: Position) {
    // Already there by his card and where he plays. A man whose card says
    // one spot and who plays another is still moved (realism audit item 3:
    // an athlete from another sport was put at his sport's spot without his
    // card, so the move back to where his body fits never took and he
    // played out of position for life; a save's men like him move at their
    // staff's next look).
    let listed = p.position_history.last().map(|h| h.1) == Some(pos);
    if listed && p.position == pos {
        return;
    }
    // Rust from poor prep took his old position's technique: it comes back
    // before he moves.
    crate::training::prep::unrust(p);
    // The spot his weight was last set for.
    let from = p.position_history.last().map(|h| h.1);
    p.position = pos;
    if !listed {
        p.position_history.reserve_exact(1);
        p.position_history.push((p.age, pos));
    }
    // His spot at the new position: where he suits best (a staff sets the
    // whole room's spots each spring).
    let s = crate::spots::spots_of(pos)
        .iter()
        .copied()
        .filter(|&s| s != crate::spots::Spot::FB)
        .max_by(|&a, &b| {
            let r = |s| crate::spots::spot_rating(s, &p.attributes, p.body.weight, p.body.height);
            r(a).same_cmp(&r(b))
        })
        .unwrap_or(crate::spots::spots_of(pos)[0]);
    p.spot = s;
    p.spots_played |= s.bit();
    // His weight follows the spot's, and he keeps what his program has put
    // on him. A college man shows up at what he weighs, and the new spot's
    // program takes it from there, a third of the way a year
    // (`development::weight_room_room`): an edge rusher moved to receiver
    // used to be 20 lb lighter the same day, as fast as before for his size.
    // So does everyone in an open career. A high school boy of a standard
    // career moves by what his frame plays at there against here: he is
    // still growing, and the draft's bodies are set on it.
    let frame = p.body.frame_weight;
    let to = playing_weight(frame, pos);
    p.body.weight = match from {
        _ if pos == Position::LS => to,
        Some(_) if p.learning.is_some() || p.train.level() != Level::HS => p.body.weight,
        Some(from) => p.body.weight * to / playing_weight(frame, from),
        None => to * (1.0 - boy_share(pos)),
    };
    // The new spot's technique he never learned (individual practice).
    crate::craft::moved(p);
}

/// The weight his spot's program aims at: what his frame plays at there, at
/// the level of his potential.
pub fn program_weight(pos: Position, potential: f64, frame_weight: f64) -> f64 {
    playing_weight(frame_weight, pos) * (1.0 - level_share(pos, potential))
}

/// Takes the talent out of a frame from before 2026-12-22, when talent at
/// 14 set a boy's pounds (about 1.5 lb a point under 78) and his frame's
/// weight was kept with them.
pub(crate) fn frame_after_load(p: &mut Player) {
    let size = clamp((p.original_potential - 72.0) / 12.0, -2.5, 0.5);
    p.body.frame_weight -= (0.3 + 1.3 * size) * 14.0;
}

/// The frame weight behind a grown man's weight at his spot and potential
/// (`program_weight` undone), for a man made grown (`body::adult_body`) or
/// a projection. `left` is the share of the way from a typical boy's weight
/// his program still has to go.
pub(crate) fn frame_behind(pos: Position, potential: f64, left: f64, weight: f64) -> f64 {
    let (_, _, wm, ws) = combine_size(pos);
    let level = level_share(pos, potential);
    let share = level + left * (boy_share(pos) - level).max(0.0);
    let w = weight / (1.0 - share);
    if pos == Position::LS {
        w
    } else if pos.is_specialist() {
        220.0 + 26.0 * (w - wm) / ws
    } else {
        let d = w - wm;
        wm + clamp(d / 0.4, d - 30.0, d + 25.0)
    }
}

/// Where a position's weight program puts a frame when he moves there:
/// 60% of the way to the position's weight, at most 25 lb off or 30 lb on.
pub fn placed_weight(frame: f64, target: f64) -> f64 {
    frame + clamp(0.6 * (target - frame), -25.0, 30.0)
}

/// The weights a long snapper plays at (real FBS and NFL rosters: 220-265
/// lb, most 235-250).
pub const LS_MIN_WEIGHT: f64 = 220.0;
pub const LS_MAX_WEIGHT: f64 = 265.0;

/// Within a family of spots, staffs put the better athlete at the harder
/// one: the best lineman plays tackle, the best pass rusher the edge, the
/// best cover man corner. As a share of a player's fit.
fn premium(pos: Position) -> f64 {
    match pos {
        Position::OT | Position::EDGE => 0.015,
        Position::CB => 0.01,
        _ => 0.0,
    }
}

/// Real shares of high school players by position: what a high school's
/// roster needs.
fn roster_need(pos: Position) -> f64 {
    pos.profile().share
}

/// Real players per FBS roster by position, 2022-24 (fix list topic 1:
/// ESPN rosters with CFBD recruiting links, about 134 teams a year). A staff
/// scales them to its own roster limit, signs its classes to them
/// (`recruiting::class_plan`) and weighs its room against them on every
/// look at a man's spot (`college_open`). FCS rosters carry the same shares
/// within half a point (`scripts/roster_counts.py`, 2022-25). The data lists
/// most linemen and backs only as OL, DL or DB; the teams that list the
/// exact spot carry 48% tackles among linemen, 52% edges in the front and
/// 46% corners in the secondary, which splits the groups (proposed, not
/// confirmed).
pub(crate) fn college_roster(pos: Position) -> f64 {
    match pos {
        Position::QB => 5.8,
        Position::RB => 8.5,
        Position::WR => 16.2,
        Position::TE => 7.4,
        Position::OT => 19.5 * 0.48,
        Position::IOL => 19.5 * 0.52,
        Position::EDGE => 17.5 * 0.52,
        Position::DT => 17.5 * 0.48,
        Position::LB => 14.6,
        Position::CB => 22.2 * 0.46,
        Position::S => 22.2 * 0.54,
        Position::K => 3.5,
        Position::P => 2.0,
        Position::LS => 2.5,
    }
}

/// What a room's places do to a spot, as a share of a player's fit, for
/// `open` places still open there in boys of one class (negative when the
/// room is over): an open spot pulls a little, by how open it is, to half
/// a boy's pull at most; an overfilled one pushes harder. The head coach's
/// placement of a class weighs it, and so does every later fresh look
/// (`better_position_in`), so a staff doesn't undo its own placement.
pub fn room_pull(open: f64) -> f64 {
    if open > 0.0 { 0.08 * open.min(1.0) } else { 0.12 * open }
}

/// Each spot's open places in boys of one class, for a room holding
/// `filled` men at each position across `classes` classes of `class` boys:
/// what one class should bring there (its share of the roster) less what
/// the room has, per class. Counts must leave the player himself out.
pub fn open_places(filled: &[f64; POSITION_COUNT], class: f64, classes: f64) -> [f64; POSITION_COUNT] {
    open_against(filled, class, classes, &Position::ALL.map(roster_need))
}

/// `open_places` on a college roster, which carries its positions in other
/// shares than a high school's (`college_roster`): fewer backs, more
/// linebackers and safeties. Read against the high schools' shares, every
/// college staff saw places open at back that its own recruiting had no use
/// for, and filled them with receivers. `squad` is the men this staff wants
/// by position (`option_staff::squad`).
pub(crate) fn college_open(
    filled: &[f64; POSITION_COUNT],
    class: f64,
    classes: f64,
    squad: &[f64; POSITION_COUNT],
) -> [f64; POSITION_COUNT] {
    open_against(filled, class, classes, squad)
}

/// `open_places` against a room's own places by position (`shares` need
/// not add to one).
fn open_against(
    filled: &[f64; POSITION_COUNT],
    class: f64,
    classes: f64,
    shares: &[f64; POSITION_COUNT],
) -> [f64; POSITION_COUNT] {
    let total: f64 = shares.iter().sum();
    let classes = classes.max(1.0);
    Position::ALL.map(|q| shares[q.index()] / total * class - filled[q.index()] / classes)
}

/// `college_open` for a pool that stands in for many teams' rooms (a level's
/// signees in the class sim): each spot's share of the pool read as one
/// class of `class` boys, leaving the man himself out at `here`.
pub fn pool_open(filled: &[f64; POSITION_COUNT], here: Option<Position>, class: f64) -> [f64; POSITION_COUNT] {
    pool_against(filled, here, class, &Position::ALL.map(college_roster))
}

fn pool_against(
    filled: &[f64; POSITION_COUNT],
    here: Option<Position>,
    class: f64,
    shares: &[f64; POSITION_COUNT],
) -> [f64; POSITION_COUNT] {
    let mut f = *filled;
    if let Some(q) = here {
        f[q.index()] -= 1.0;
    }
    let n: f64 = f.iter().sum();
    open_against(&f, class, n / class, shares)
}

/// The room pro scouts list a draft's men against: a club's 53, each
/// position's places on its roster (`league::depth_slots`), with the men
/// they have listed read as one class of `class` (leaving the man himself
/// out at `here`). Pro scouts list a man where he would play on Sundays,
/// and a club's room is not a college's: about as many edge rushers,
/// defensive tackles and linebackers as guards and centers.
pub fn pro_open(filled: &[f64; POSITION_COUNT], here: Option<Position>, class: f64) -> [f64; POSITION_COUNT] {
    let places = Position::ALL.map(|q| crate::league::depth_slots(q).roster as f64);
    pool_against(filled, here, class, &places)
}

/// Boys in a college class: the FBS limit of 25 signees a year. A pool
/// read as one class (`pool_open`, `pro_open`) uses it (proposed, not
/// confirmed).
pub const COLLEGE_CLASS: f64 = 25.0;

/// A room with nobody missing or over: a look that weighs fit alone.
pub const NO_ROOM: [f64; POSITION_COUNT] = [0.0; POSITION_COUNT];

/// A head coach places one incoming class on his roster: his best athletes
/// first, each where he fits best, weighed against what the roster still needs
/// and what each spot is worth.
pub fn place_class(players: &mut [&mut Player], eye: Eye) {
    if players.is_empty() {
        return;
    }
    let n = players.len() as f64;
    let total_share: f64 = Position::ALL.iter().map(|&p| roster_need(p)).sum();
    let target: Vec<f64> = Position::ALL.iter().map(|&p| roster_need(p) / total_share * n).collect();
    // Each read is keyed by the player and the staff: on all cores, in
    // order (world speed lane).
    use rayon::prelude::*;
    let fit: Vec<[f64; POSITION_COUNT]> = players.par_iter().with_min_len(64).map(|p| fits(p, eye)).collect();
    let best: Vec<f64> = fit.iter().map(|f| PLACED.iter().map(|q| f[q.index()]).fold(f64::MIN, f64::max)).collect();
    let mut order: Vec<usize> = (0..players.len()).collect();
    order.sort_by(|&a, &b| best[b].same_cmp(&best[a]));
    let mut filled = [0.0; POSITION_COUNT];
    for i in order {
        let scale = best[i].abs().max(1.0);
        // Kickers and punters are found, not converted, here as in
        // `better_position`: only a boy built as one (his natural spot, set
        // when he is made) is listed there. A back or receiver with a leg
        // plays his own spot and punts on the side when his team has no
        // punter (the game gives the ball to the best leg). Coaches had been
        // filling open kicking spots with their best athletes, and colleges
        // then recruited them as specialists: in a half-size seed 7 world 33
        // of 39 Black college kickers and punters had been built as backs,
        // receivers, linebackers or linemen (minor bug 165).
        let leg = players[i].position.kicks();
        let pick = PLACED
            .iter()
            .copied()
            .filter(|q| leg || !q.kicks())
            .max_by(|&a, &b| {
                let score = |pos: Position| {
                    let k = pos.index();
                    let open = target[k] - filled[k];
                    // An open spot pulls a little, by how open it is; an
                    // overfilled one pushes harder. A class is a quarter
                    // of a roster, so a spot's share of 18 boys is a
                    // fraction (tackles 1.5): with a flat pull to half a
                    // boy open and no push until half a boy over, each
                    // spot rounded to whole boys, which sent tackles to
                    // two a class (11-12% of freshmen against a real 8.5%)
                    // and left guards and centers at two of 2.2 (proposed,
                    // not confirmed).
                    fit[i][k] / scale + room_pull(open) + premium(pos)
                };
                score(a).same_cmp(&score(b))
            })
            .expect("positions");
        filled[pick.index()] += 1.0;
        // His first real position: where he'd suit by nature was never on a depth chart.
        players[i].position_history.clear();
        set_position(players[i], pick);
    }
}

/// How many times the usual margin it takes to move a man back to a spot he
/// was moved from (proposed, not confirmed).
pub(crate) const BACK: f64 = 3.0;

/// A staff takes a fresh look at where a player fits and moves him when
/// another spot is clearly better: growth, a new staff or the pros' needs.
/// `margin` is how much better the new spot must look, as a share of his
/// current fit (switching costs a staff something, so they need to be sure).
/// Returns the position he moved from.
pub fn reconsider(p: &mut Player, eye: Eye, margin: f64) -> Option<Position> {
    reconsider_in(p, eye, margin, &NO_ROOM)
}

/// `reconsider` on a team: each spot also weighs the room's open places
/// (`open_places`, leaving him out), as the class's placement did.
pub fn reconsider_in(p: &mut Player, eye: Eye, margin: f64, open: &[f64; POSITION_COUNT]) -> Option<Position> {
    let to = better_position_in(p, eye, margin, open)?;
    let from = p.position;
    set_position(p, to);
    Some(from)
}

/// Where a staff would move a player on a fresh look, without moving him
/// (see `reconsider`).
pub fn better_position(p: &Player, eye: Eye, margin: f64) -> Option<Position> {
    better_position_in(p, eye, margin, &NO_ROOM)
}

/// `better_position` for a man on a team: each spot weighs the room's open
/// places too (`room_pull`), the way the head coach placed his class. A
/// fresh look that weighed fit alone undid the placement's balance at the
/// first spring: the best fit of most big boys is tackle or edge, so a
/// guard or tackle placed for the room moved out the next year, and the
/// class sim's 15-year-olds went from 11.5% tackles to 13.8% (real
/// rosters 8.5%), guards and centers from 10.9% to 8.8% (12.3%) and
/// defensive tackles from 7.3% to 5.8% (7.5%), which the draft then took
/// in the same shares.
pub fn better_position_in(p: &Player, eye: Eye, margin: f64, open: &[f64; POSITION_COUNT]) -> Option<Position> {
    SpotLook::of(p, eye)?.move_to(margin, BACK * margin, open, None).map(|(pos, _)| pos)
}

/// One staff's read of a man at every spot, before the room's places: what
/// `better_position_in` weighs, kept so a staff settling a whole room
/// (`settle_room`) reads him once.
struct SpotLook {
    here: Position,
    /// His fit at each spot as a share of his best, with what the spot is
    /// worth.
    fit: [f64; POSITION_COUNT],
    /// The spots he has been moved from.
    been: [bool; POSITION_COUNT],
    /// How good he looks at each spot, to stand beside the men there.
    reads: [f64; POSITION_COUNT],
}

/// What a man's place in line is worth to a staff settling its room, as a
/// share of his fit: this much at a spot where he would start, and less the
/// more men stand ahead of him there (`Line::chance`). Real staffs move the
/// men who don't play: 4 of 100 returning starters change position group a
/// year, 6 of the second string, 8 of the third and 12 of the men below it
/// (ESPN rosters and box scores, 2024 to 2026,
/// `data/real-world/position_moves.json`). Until 2026-12-30 they never read
/// who was ahead of him, so once a class had been looked at nothing gave
/// them a reason to look again, and a settled career moved 3 of 100 a year
/// (real 4.6 to 6.3). High school coaches still don't. Proposed, not
/// confirmed.
pub const IN_LINE: f64 = 0.2;

/// Who stands ahead of whom at each spot, for a staff that weighs it.
pub struct Line<'a> {
    /// Starters at each spot in its system.
    pub starters: [f64; POSITION_COUNT],
    /// Seasons each man it may move still has here.
    pub left: &'a [f64],
}

impl Line<'_> {
    /// How much of a starter's place man `i` sees at `q` in the time he has:
    /// all of it with fewer men ahead of him than start there, half with
    /// twice as many. A better man who leaves before he does stands in his
    /// way only for the years he is here.
    fn chance(&self, i: usize, q: Position, looks: &[Option<SpotLook>]) -> f64 {
        let k = q.index();
        let Some(him) = &looks[i] else { return 0.0 };
        let ahead: f64 = looks
            .iter()
            .enumerate()
            .filter_map(|(j, l)| Some((j, l.as_ref()?)))
            .filter(|&(j, l)| j != i && l.here == q && l.reads[k] > him.reads[k])
            .map(|(j, _)| (self.left[j] / self.left[i]).min(1.0))
            .sum();
        (self.starters[k] / (ahead + 1.0)).min(1.0)
    }
}

impl SpotLook {
    /// None for kickers and snappers: they are found, not converted.
    fn of(p: &Player, eye: Eye) -> Option<SpotLook> {
        if p.position.is_specialist() {
            return None;
        }
        let raw = fits_moved(p, eye);
        let scale = PLACED.iter().map(|q| raw[q.index()]).fold(1.0, f64::max);
        let mut been = [false; POSITION_COUNT];
        for &(_, q) in &p.position_history {
            been[q.index()] = true;
        }
        let fit = Position::ALL.map(|q| raw[q.index()] / scale + premium(q));
        Some(SpotLook { here: p.position, fit, been, reads: raw })
    }

    /// The spot he should move to with `open` places in the room (himself
    /// left out), and by how much it beats what a move takes. `chance` is
    /// how much of a starter's place he would see at a spot, for a staff
    /// that weighs who is ahead of him (`Line`).
    fn move_to(
        &self,
        margin: f64,
        back: f64,
        open: &[f64; POSITION_COUNT],
        chance: Option<&dyn Fn(Position) -> f64>,
    ) -> Option<(Position, f64)> {
        // Spots are weighed the way the head coach placed him: fit, what the
        // spot is worth and the room's open places.
        let at = |q: Position| {
            let fit = self.fit[q.index()] + room_pull(open[q.index()]);
            match chance {
                Some(chance) if !q.is_specialist() => fit + IN_LINE * chance(q),
                _ => fit,
            }
        };
        let (pos, best) = PLACED.iter().map(|&q| (q, at(q))).max_by(|a, b| a.1.same_cmp(&b.1)).expect("positions");
        // Nobody moves a regular to kicker late.
        if pos == self.here || pos.is_specialist() {
            return None;
        }
        // A staff almost never moves a man back where he came from (fix list
        // 3.9): that takes `back`, not `margin`.
        let over = best - at(self.here) - if self.been[pos.index()] { back } else { margin };
        (over > 0.0).then_some((pos, over))
    }
}

/// A staff settles its whole room on one look: it makes its clearest move,
/// reads the room again and goes on until no move is worth it. `counts` is
/// the room as it stands, `men` who may move, `open` the room's places for
/// a man with the others counted (himself left out) and `keeps` how many
/// each spot never goes under (its two-deep). Each man moves once at most.
/// `margin` is what a move takes, and `back` what a move to a spot he was
/// moved from takes (`BACK` times the usual margin). With a `line` it also
/// weighs who is ahead of each man.
/// Every man used to read the room as it stood before anyone moved, so one
/// open place at back drew every receiver who fit it at once, and the rule
/// against moving a man back held them there.
pub fn settle_room(
    men: &[&Player],
    counts: &[u32; POSITION_COUNT],
    eye: Eye,
    (margin, back): (f64, f64),
    open: impl Fn(&[f64; POSITION_COUNT]) -> [f64; POSITION_COUNT],
    keeps: impl Fn(Position) -> usize,
    line: Option<&Line>,
) -> Vec<(usize, Position)> {
    let mut looks: Vec<Option<SpotLook>> = men.iter().map(|p| SpotLook::of(p, eye)).collect();
    let mut moved = vec![false; men.len()];
    let mut counts = *counts;
    let mut moves = Vec::new();
    loop {
        // The room each man reads is the same for every man at his spot.
        let mut rooms: [Option<[f64; POSITION_COUNT]>; POSITION_COUNT] = [None; POSITION_COUNT];
        for q in Position::ALL {
            let k = q.index();
            if counts[k] as usize > keeps(q) {
                let mut filled = counts.map(f64::from);
                filled[k] -= 1.0;
                rooms[k] = Some(open(&filled));
            }
        }
        let mut next: Option<(usize, Position, f64)> = None;
        let all = &looks;
        for (i, look) in looks.iter().enumerate() {
            let Some(look) = look.as_ref().filter(|_| !moved[i]) else { continue };
            let Some(room) = &rooms[look.here.index()] else { continue };
            let seen = line.map(|l| move |q: Position| l.chance(i, q, all));
            let chance = seen.as_ref().map(|f| f as &dyn Fn(Position) -> f64);
            if let Some((to, over)) = look.move_to(margin, back, room, chance)
                && next.is_none_or(|(_, _, best)| over > best)
            {
                next = Some((i, to, over));
            }
        }
        let Some((i, to, _)) = next else { break };
        let him = looks[i].as_mut().expect("he was read");
        let from = std::mem::replace(&mut him.here, to);
        moved[i] = true;
        counts[from.index()] -= 1;
        counts[to.index()] += 1;
        moves.push((i, to));
    }
    moves
}
