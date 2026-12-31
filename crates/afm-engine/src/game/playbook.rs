//! The playbook (topic 3): personnel, formations, routes, pass and run
//! concepts, fronts, coverages and pressures. A play is a full set of
//! assignments; the battles come out of them.

use super::first_look::Look;
use super::geom::{V2, WIDTH, v2, width};
use super::option::Order;

/// Offensive spots on one snap. Linemen are left tackle to right tackle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ORole {
    QB,
    RB,
    FB,
    /// Split end, on the weak side.
    X,
    /// Flanker, on the strong side.
    Z,
    Slot,
    Slot2,
    TE,
    TE2,
    TE3,
    LT,
    LG,
    C,
    RG,
    RT,
    /// The fifth receiver of a CFL set (the inside slotback), added after
    /// the American roles so saved plays keep their numbers.
    Slot3,
}

impl ORole {
    pub fn is_line(self) -> bool {
        matches!(self, ORole::LT | ORole::LG | ORole::C | ORole::RG | ORole::RT)
    }
    pub fn is_receiver(self) -> bool {
        matches!(
            self,
            ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3 | ORole::TE | ORole::TE2 | ORole::TE3
        )
    }
    pub fn is_back(self) -> bool {
        matches!(self, ORole::RB | ORole::FB)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Personnel {
    /// 1 back, 1 tight end, 3 receivers.
    P11,
    P12,
    P21,
    P10,
    P22,
    P13,
    /// The CFL's sets (12 a side, X7): one back and five receivers, one back
    /// with a tight end and four receivers, two backs and four receivers.
    Cfl10,
    Cfl11,
    Cfl21,
    /// Arena football's (8 a side): a fullback and three receivers, or a
    /// fullback, an end on the line and two receivers.
    Arena,
    ArenaTe,
    /// The flexbone (option offense lane OP1): a fullback behind the
    /// quarterback (the `RB` spot, the dive), two slotbacks off the tackles
    /// (`Slot` on the strong side, `Slot2` on the weak) and two split ends.
    Flex,
}

impl Personnel {
    pub fn roles(self) -> &'static [ORole] {
        use ORole::*;
        match self {
            Personnel::P11 => &[RB, X, Z, Slot, TE],
            Personnel::P12 => &[RB, X, Z, TE, TE2],
            Personnel::P21 => &[RB, FB, X, Z, TE],
            Personnel::P10 => &[RB, X, Z, Slot, Slot2],
            Personnel::P22 => &[RB, FB, X, TE, TE2],
            Personnel::P13 => &[RB, X, TE, TE2, TE3],
            Personnel::Cfl10 => &[RB, X, Z, Slot, Slot2, Slot3],
            Personnel::Cfl11 => &[RB, X, Z, Slot, Slot2, TE],
            Personnel::Cfl21 => &[RB, FB, X, Z, Slot, Slot2],
            Personnel::Arena => &[RB, X, Z, Slot],
            Personnel::ArenaTe => &[RB, X, Z, TE],
            Personnel::Flex => &[RB, X, Z, Slot, Slot2],
        }
    }
    pub fn name(self) -> &'static str {
        [
            "11",
            "12",
            "21",
            "10",
            "22",
            "13",
            "5 receivers",
            "tight end and 4 receivers",
            "two backs",
            "3 receivers",
            "end and 2 receivers",
            "flexbone",
        ][self as usize]
    }
    /// The American group a name on the play log stands for.
    pub fn of_name(name: &str) -> Option<Personnel> {
        use Personnel::*;
        [P11, P12, P21, P10, P22, P13].into_iter().find(|p| p.name() == name)
    }
    /// The American grouping a set reads as on film and in the tables: the
    /// looks a defense keys on are the same (one back and spread sets, a
    /// tight end, two backs).
    pub fn base(self) -> Personnel {
        match self {
            Personnel::Cfl10 | Personnel::Arena => Personnel::P10,
            Personnel::Cfl11 | Personnel::ArenaTe => Personnel::P11,
            Personnel::Cfl21 => Personnel::P21,
            p => p,
        }
    }
    /// The set a league plays for the grouping a play caller asked for:
    /// the CFL's twelfth man is a fifth receiver (a tight end or fullback
    /// in heavier sets), arena football has a fullback and three receivers
    /// (an end on the line for short yardage).
    pub fn for_players(self, players: u8) -> Personnel {
        match players {
            12 => match self {
                Personnel::P10 | Personnel::P11 => Personnel::Cfl10,
                Personnel::P12 | Personnel::P13 => Personnel::Cfl11,
                Personnel::P21 | Personnel::P22 => Personnel::Cfl21,
                p => p,
            },
            8 => match self {
                Personnel::P12 | Personnel::P13 | Personnel::P22 | Personnel::P21 => Personnel::ArenaTe,
                Personnel::P10 | Personnel::P11 => Personnel::Arena,
                p => p,
            },
            _ => self,
        }
    }
    pub fn wide_receivers(self) -> usize {
        // The flexbone's slotbacks are backs: a defense answers its two
        // split ends.
        if self == Personnel::Flex {
            return 2;
        }
        self.roles().iter().filter(|r| matches!(r, ORole::X | ORole::Z | ORole::Slot | ORole::Slot2)).count()
    }
    /// The group's fit to a call that leans `h` toward the run's looks
    /// (lane SF2): h to the power of how far the group's look leans to the
    /// run against 11 personnel, as receivers traded for blockers. 10
    /// personnel -1, 12 and 21 1.25, 13 1.75 and 22 2.75, sized on the real
    /// fit at the NFL's typical play caller (`calling::Groups::of`). The
    /// play caller fits his group to his call by it; worked out without
    /// `powf`, which every call would pay for.
    pub fn heavy_fit(self, h: f64) -> f64 {
        let q = h.sqrt().sqrt();
        match self.base() {
            Personnel::P10 => 1.0 / h,
            Personnel::P12 | Personnel::P21 => h * q,
            Personnel::P13 => h * h.sqrt() * q,
            Personnel::P22 => h * h * h.sqrt() * q,
            _ => 1.0,
        }
    }
    /// The man is in this group: the CFL's fifth receiver stands in for
    /// the tight end in a set without one.
    pub fn has(self, r: ORole) -> bool {
        let roles = self.roles();
        roles.contains(&r) || r == ORole::TE && roles.contains(&ORole::Slot3)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Backfield {
    UnderCenter,
    Shotgun,
    Pistol,
}

/// How the receivers stand (plays and tactics topic 1): two by two, three to
/// one side, a bunch (three in a cluster, which picks man defenders), a
/// stack (one behind the other), empty (the back split out) or a wing (a
/// tight end or back off the line outside the end man).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Set {
    Doubles,
    Trips,
    Bunch,
    Stack,
    Empty,
    Wing,
}

pub const SET_COUNT: usize = 6;

impl Set {
    pub fn name(self) -> &'static str {
        ["doubles", "trips", "bunch", "stack", "empty", "wing"][self as usize]
    }
}

/// Motion before the snap (topic 3.1): a jet man crossing at speed, an
/// orbit behind the quarterback, a receiver moving across the formation, or
/// a late shift of the strength.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Motion {
    None,
    Jet,
    Orbit,
    Across,
    Shift,
    /// The option's tail motion (lane OP1): the slotback away from the play
    /// comes back behind the quarterback at the snap, the pitch man on the
    /// triple option and the runner on the rocket toss.
    Tail,
}

impl Motion {
    /// Every motion (not `None`).
    pub const ALL: [Motion; 5] = [Motion::Jet, Motion::Orbit, Motion::Across, Motion::Shift, Motion::Tail];
    pub fn name(self) -> &'static str {
        ["", "jet motion", "orbit motion", "motion across", "shift", "tail motion"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Formation {
    pub personnel: Personnel,
    pub backfield: Backfield,
    pub set: Set,
    /// +1: strength to the offense's left (higher y), -1: to the right.
    pub strength: f64,
    pub motion: Motion,
}

impl Formation {
    /// A plain two-by-two look with no motion.
    pub fn plain(personnel: Personnel, backfield: Backfield, strength: f64) -> Formation {
        Formation { personnel, backfield, set: Set::Doubles, strength, motion: Motion::None }
    }
    /// Three receivers to the strength.
    pub fn trips(&self) -> bool {
        matches!(self.set, Set::Trips | Set::Bunch)
    }
    /// The man who goes in motion: the slot, else the flanker.
    pub fn motion_man(&self) -> Option<ORole> {
        if self.motion == Motion::None {
            return None;
        }
        let roles = self.personnel.roles();
        if self.motion == Motion::Tail {
            return Some(if roles.contains(&ORole::Slot2) { ORole::Slot2 } else { ORole::Slot });
        }
        if self.motion == Motion::Orbit || self.motion == Motion::Shift {
            return roles.iter().copied().find(|r| matches!(r, ORole::TE)).or(Some(ORole::Z));
        }
        roles.iter().copied().find(|r| *r == ORole::Slot).or(Some(ORole::Z))
    }
    /// A key for the look the defense sees (tendencies, topic 7): personnel,
    /// backfield and set.
    pub fn look(&self) -> usize {
        // The flexbone's looks come after the American groups', so a season's
        // film from before it keeps its places.
        let row = if self.personnel == Personnel::Flex { 6 } else { self.personnel.base() as usize };
        (row * 3 + self.backfield as usize) * SET_COUNT + self.set as usize
    }
    /// The side the tail man comes from (`Motion::Tail`), +1 the offense's
    /// left: the option goes the other way.
    pub fn tail_side(&self) -> f64 {
        if self.personnel.roles().contains(&ORole::Slot2) { -self.strength } else { self.strength }
    }
}

pub const LOOK_COUNT: usize = LOOK_GROUPS.len() * 3 * SET_COUNT;

/// The groups the looks run over, in `Formation::look`'s order.
pub const LOOK_GROUPS: [Personnel; 7] =
    [Personnel::P11, Personnel::P12, Personnel::P21, Personnel::P10, Personnel::P22, Personnel::P13, Personnel::Flex];

/// Where a receiver lines up wide on a side, from the sideline in.
fn wide_y(side: f64, ball_y: f64, from_sideline: f64) -> f64 {
    // On another league's field the splits keep their share of the width
    // (the CFL's 65 yards spread them, arena's 28 squeeze them).
    let w = width();
    let from_sideline = if w == WIDTH { from_sideline } else { from_sideline * w / WIDTH };
    let y = if side > 0.0 { w - from_sideline } else { from_sideline };
    // Never closer to the ball than 7 yards.
    if side > 0.0 { y.max(ball_y + 7.0) } else { y.min(ball_y - 7.0) }
}

/// Alignment of every spot: offsets from the ball, x back from the line.
/// Motion is settled before this: an "across" man already stands on his new
/// side, a jet man is caught mid-motion behind the line.
pub fn align(f: &Formation, role: ORole, los: f64, ball_y: f64) -> V2 {
    let s = f.strength;
    let at = |dx: f64, dy: f64| v2(los + dx, ball_y + dy);
    // The jet man at the snap: a step behind the line, just short of the
    // ball, at full speed across (an orbit man is behind the quarterback).
    if f.motion_man() == Some(role) {
        match f.motion {
            Motion::Jet if f.backfield == Backfield::UnderCenter => return at(-1.6, 2.2 * s),
            // With the quarterback in the gun he runs on a path in front of
            // him, further from the ball at the snap (first downs,
            // 2026-12-31: real jet men have it 3.6 yards deep a second after
            // the snap; proposed, not confirmed).
            Motion::Jet => return at(-3.3, 3.2 * s),
            Motion::Orbit if role != ORole::TE => return at(-6.5, -1.5 * s),
            // The tail man at the snap: behind the tackle he came from, on
            // his way across behind the quarterback.
            Motion::Tail => {
                return at(if f.backfield == Backfield::UnderCenter { -5.0 } else { -6.2 }, 2.4 * f.tail_side());
            }
            _ => {}
        }
    }
    // The flexbone: the fullback four and a half yards behind the ball, the
    // slotbacks a step outside and behind the tackles.
    if f.personnel == Personnel::Flex {
        match role {
            ORole::RB if f.backfield != Backfield::Shotgun => {
                return at(if f.backfield == Backfield::Pistol { -6.4 } else { -4.6 }, 0.0);
            }
            ORole::Slot => return at(-1.6, 4.3 * s),
            ORole::Slot2 => return at(-1.6, -4.3 * s),
            _ => {}
        }
    }
    // A bunch: the point man on the line about eight yards outside the
    // ball, two more a yard and a half behind on either side of him. The
    // third man is the second slot, else the tight end (detached).
    if f.set == Set::Bunch {
        let third = if f.personnel.roles().contains(&ORole::Slot2) { ORole::Slot2 } else { ORole::TE };
        let py = ball_y + s * 8.5;
        match role {
            ORole::Slot => return v2(los - 0.8, py),
            ORole::Z => return v2(los - 2.3, py + 1.4 * s),
            r if r == third => return v2(los - 2.3, py - 1.4 * s),
            _ => {}
        }
    }
    // A stack: the slot directly behind the flanker, who is on the line
    // unless a tight end is attached on his side (`off_line`).
    if f.set == Set::Stack && role == ORole::Slot {
        return v2(los - 2.6, wide_y(s, ball_y, 11.0));
    }
    if f.set == Set::Stack && role == ORole::Z {
        return v2(los - off_line(f, s, 0.8), wide_y(s, ball_y, 11.0));
    }
    // Empty: the back splits out to the weak slot.
    if f.set == Set::Empty && role == ORole::RB {
        let x = wide_y(-s, ball_y, 9.0);
        return v2(los - 1.0, ball_y + 0.5 * (x - ball_y));
    }
    // A wing: the second tight end (or the fullback) a step outside and
    // behind the first.
    if f.set == Set::Wing && matches!(role, ORole::TE2 | ORole::FB) {
        let roles = f.personnel.roles();
        let wing = if roles.contains(&ORole::TE2) { ORole::TE2 } else { ORole::FB };
        if role == wing {
            return at(-1.3, 5.6 * s);
        }
    }
    match role {
        ORole::C => at(-0.4, 0.0),
        ORole::LG => at(-0.6, 1.4),
        ORole::RG => at(-0.6, -1.4),
        ORole::LT => at(-0.8, 2.8),
        ORole::RT => at(-0.8, -2.8),
        ORole::QB => match f.backfield {
            Backfield::UnderCenter => at(-1.0, 0.0),
            Backfield::Shotgun => at(-5.0, 0.0),
            Backfield::Pistol => at(-4.0, 0.0),
        },
        ORole::RB => match f.backfield {
            Backfield::UnderCenter => at(-7.0, 0.0),
            Backfield::Shotgun => at(-5.0, -1.5 * s),
            Backfield::Pistol => at(-6.8, 0.0),
        },
        ORole::FB => at(-4.5, 0.0),
        ORole::TE => at(-0.8, 4.3 * s),
        ORole::TE2 => {
            if f.personnel == Personnel::P13 {
                at(-1.5, 5.5 * s)
            } else {
                at(-0.8, -4.3 * s)
            }
        }
        ORole::TE3 => at(-0.8, -4.3 * s),
        ORole::Z => v2(los - 1.2, wide_y(s, ball_y, 9.0)),
        ORole::X => v2(los - off_line(f, -s, 0.8), wide_y(-s, ball_y, 9.0)),
        ORole::Slot => {
            let z = wide_y(s, ball_y, 9.0);
            v2(los - 1.0, ball_y + 0.45 * (z - ball_y) + 2.0 * s)
        }
        // The CFL's fifth receiver: a tight slot inside the strong slotback.
        ORole::Slot3 => {
            let z = wide_y(s, ball_y, 9.0);
            v2(los - 1.0, ball_y + 0.22 * (z - ball_y) + 1.5 * s)
        }
        ORole::Slot2 => {
            if f.trips() {
                let z = wide_y(s, ball_y, 9.0);
                v2(los - 1.0, ball_y + 0.75 * (z - ball_y))
            } else {
                let x = wide_y(-s, ball_y, 9.0);
                v2(los - 1.0, ball_y + 0.5 * (x - ball_y) - 2.0 * s)
            }
        }
    }
}

/// How far off the line a split receiver lines up on a side (`side`, the
/// strength's sign or its opposite): his own depth (`own`, on the line),
/// else a step off it when a tight end is attached on that side. Only the
/// end men of the line and the backs are eligible (`designer::legal`), so
/// an attached tight end who runs a route must be the end man, as in real
/// two-tight-end sets with both ends attached, whose receivers both line up
/// off the ball. Before, the split end stood on the line outside 12 and
/// 22's second tight end and 13's third, and the flanker atop a stack
/// outside the tight end, who all ran routes from a covered spot.
fn off_line(f: &Formation, side: f64, own: f64) -> f64 {
    let attached = f.personnel.roles().iter().any(|&e| {
        matches!(e, ORole::TE | ORole::TE2 | ORole::TE3) && {
            let p = align(f, e, 0.0, 0.0);
            p.x >= -0.9 && p.y.abs() < 5.0 && p.y * side > 0.0
        }
    });
    if attached { 1.2 } else { own }
}

/// Routes (topic 3). Depths in yards past the line.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Route {
    Block,
    /// Block first; release to a checkdown if nobody comes.
    CheckRelease,
    Go,
    Fade,
    Seam,
    Slant,
    Out(f64),
    In(f64),
    Curl(f64),
    Hitch(f64),
    Comeback(f64),
    Post(f64),
    Corner(f64),
    Flat,
    Wheel,
    Drag,
    /// Find the hole in the zone at this depth.
    Sit(f64),
    Swing,
    Screen,
    Bubble,
    /// A receiver screen: a step back and inside, behind linemen who release.
    Tunnel,
    /// The back's angle route: out for two steps, then back inside.
    Angle,
}

impl Route {
    pub fn name(self) -> &'static str {
        match self {
            Route::Block => "block",
            Route::CheckRelease => "check-release",
            Route::Go => "go",
            Route::Fade => "fade",
            Route::Seam => "seam",
            Route::Slant => "slant",
            Route::Out(_) => "out",
            Route::In(_) => "dig",
            Route::Curl(_) => "curl",
            Route::Hitch(_) => "hitch",
            Route::Comeback(_) => "comeback",
            Route::Post(_) => "post",
            Route::Corner(_) => "corner",
            Route::Flat => "flat",
            Route::Wheel => "wheel",
            Route::Drag => "drag",
            Route::Sit(_) => "sit",
            Route::Swing => "swing",
            Route::Screen | Route::Tunnel => "screen",
            Route::Bubble => "bubble",
            Route::Angle => "angle",
        }
    }

    /// Waypoints from the receiver's start, as (downfield, outside) pairs,
    /// and whether he settles at the end (true) or keeps running.
    pub fn shape(self) -> (&'static [(f64, f64)], bool) {
        match self {
            Route::Block | Route::CheckRelease | Route::Screen => (&[], true),
            Route::Go => (&[(45.0, 1.5)], false),
            Route::Fade => (&[(3.0, 1.0), (40.0, 4.0)], false),
            Route::Seam => (&[(45.0, -1.0)], false),
            // The slant breaks at about thirty degrees off the line: real
            // NFL slants are caught 6.2 yards past it (NGS 2023-2025, nflverse
            // participation), the old forty-five-degree slant at 12.
            Route::Slant => (&[(2.0, 0.0), (6.2, -7.0), (9.2, -14.0)], false),
            Route::Out(_) => (&[(0.0, 0.0), (0.0, 10.0), (4.0, 11.0)], false),
            Route::In(_) => (&[(0.0, 0.0), (0.0, -20.0)], false),
            Route::Curl(_) => (&[(0.0, 0.0), (-2.0, -1.5)], true),
            Route::Hitch(_) => (&[(0.0, 0.0), (-1.0, 0.0)], true),
            Route::Comeback(_) => (&[(0.0, 0.0), (-3.0, 3.0)], true),
            Route::Post(_) => (&[(0.0, 0.0), (16.0, -16.0)], false),
            Route::Corner(_) => (&[(0.0, 0.0), (14.0, 11.0)], false),
            // Flat along the line, then he sits down in it: a real receiver
            // is a yard deep and five out after two seconds and seven out half a
            // second later, and catches it at the line (0.0 air yards over
            // 1,047 throws, 3% past 5; NFL tracking 2022,
            // `data/real-world/ball_flight.json`). It drifted to 4 yards and
            // turned up the sideline, so it was caught 7 yards downfield (the
            // completions lane, 2026-12-29).
            Route::Flat => (&[(1.0, 9.0)], true),
            Route::Wheel => (&[(1.0, 4.0), (4.0, 8.0), (40.0, 9.0)], false),
            Route::Drag => (&[(2.5, 0.0), (3.5, -30.0)], false),
            Route::Sit(_) => (&[(0.0, 0.0)], true),
            Route::Swing => (&[(0.5, 4.0), (2.0, 8.0)], true),
            Route::Bubble => (&[(-1.2, 3.0), (-1.8, 6.0), (-1.6, 9.5), (10.0, 10.5)], false),
            Route::Tunnel => (&[(-1.5, -1.5), (-1.0, -5.0)], true),
            Route::Angle => (&[(1.0, 3.0), (2.0, 4.0), (5.0, 0.5), (6.5, -6.0)], false),
        }
    }

    /// The stem depth for routes that take one.
    pub fn depth(self) -> f64 {
        match self {
            Route::Out(d)
            | Route::In(d)
            | Route::Curl(d)
            | Route::Hitch(d)
            | Route::Comeback(d)
            | Route::Post(d)
            | Route::Corner(d)
            | Route::Sit(d) => d,
            _ => 0.0,
        }
    }

    /// How far past the line the route takes him, its deepest waypoint: a
    /// go or a seam 45 yards, a fade or a wheel 40, a post 16 past its stem
    /// and a corner 14, a dig, curl or sit its stem, a flat a yard.
    /// The staff reads it to line its fastest
    /// receiver up where the call's deepest route runs (`DEEP_REACH`).
    pub fn reach(self) -> f64 {
        let d = self.depth();
        self.shape().0.iter().map(|w| d + w.0).fold(d, f64::max)
    }

    /// Absolute waypoints from a start point; `out` is +1 when outside is
    /// toward higher y.
    pub fn points(self, start: V2, los: f64, out: f64) -> (Vec<V2>, bool) {
        let (shape, settle) = self.shape();
        (shape.iter().map(|&w| self.at(start, los, out, w)).collect(), settle)
    }

    /// Where the route finishes from a start point (the last of `points`),
    /// or the start for a route with no waypoints.
    pub fn end(self, start: V2, los: f64, out: f64) -> V2 {
        self.shape().0.last().map_or(start, |&w| self.at(start, los, out, w))
    }

    /// One waypoint of the shape from a start point.
    fn at(self, start: V2, los: f64, out: f64, (dx, dy): (f64, f64)) -> V2 {
        let d = self.depth();
        let x = if d > 0.0 { los + d + dx } else { start.x + 1.0 + dx };
        // Receivers keep room to work at the sideline, as they are coached
        // to (two and a half yards; it was one, and outs ended on the line).
        v2(x, (start.y + dy * out).clamp(2.5, width() - 2.5))
    }

    pub fn blocks(self) -> bool {
        matches!(self, Route::Block)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Drop {
    /// Three-step or catch-and-throw from the gun.
    Quick,
    /// Five-step.
    Medium,
    /// Seven-step or a long play-action fake.
    Deep,
    /// Boot or rollout away from the run fake.
    Boot,
    /// Fake a drop, let the rush through, dump it to the back.
    Screen,
    /// Catch the snap and throw at once to a receiver running wide.
    Bubble,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Protection {
    /// Five linemen, the back checks before releasing.
    Standard,
    /// Six: the back stays in.
    Six,
    /// Seven: back and tight end stay in (shot plays).
    Max,
}

pub struct PassConcept {
    pub name: &'static str,
    pub drop: Drop,
    pub protection: Protection,
    pub play_action: bool,
    pub routes: &'static [(ORole, Route)],
    /// The quarterback's progression, first read first.
    pub reads: &'static [ORole],
    /// Shorter list on goal-line and short yardage.
    pub depth: PassDepth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PassDepth {
    Screen,
    Quick,
    Medium,
    Deep,
}

use ORole::*;
use Route::*;

pub const PASS_CONCEPTS: &[PassConcept] = &[
    PassConcept {
        name: "slant-flat",
        drop: Drop::Quick,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Slant), (Z, Slant), (Slot, Flat), (Slot2, Slant), (TE, Slant), (TE2, Flat)],
        reads: &[Z, X, Slot, TE, RB],
        depth: PassDepth::Quick,
    },
    PassConcept {
        name: "stick",
        drop: Drop::Quick,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Go), (Z, Go), (Slot, Sit(6.0)), (Slot2, Hitch(6.0)), (TE, Flat), (TE2, Sit(6.0))],
        reads: &[Slot, TE, Slot2, X, RB],
        depth: PassDepth::Quick,
    },
    PassConcept {
        name: "hitches",
        drop: Drop::Quick,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Hitch(6.0)), (Z, Hitch(6.0)), (Slot, Seam), (Slot2, Seam), (TE, Sit(5.0)), (TE2, Flat)],
        reads: &[X, Z, Slot, TE, RB],
        depth: PassDepth::Quick,
    },
    PassConcept {
        name: "mesh",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Corner(11.0)), (Z, Go), (Slot, Drag), (TE, Drag), (Slot2, Drag), (TE2, Sit(8.0))],
        reads: &[Slot, TE, X, Slot2, RB],
        depth: PassDepth::Medium,
    },
    PassConcept {
        name: "smash",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[
            (X, Hitch(6.0)),
            (Z, Hitch(6.0)),
            (Slot, Corner(11.0)),
            (Slot2, Corner(11.0)),
            (TE, Sit(9.0)),
            (TE2, Flat),
        ],
        reads: &[Slot, Z, Slot2, X, TE, RB],
        depth: PassDepth::Medium,
    },
    PassConcept {
        name: "flood",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(Z, Go), (Slot, Flat), (TE, Out(11.0)), (X, In(14.0)), (Slot2, Out(11.0)), (TE2, Flat)],
        reads: &[TE, Slot, X, RB],
        depth: PassDepth::Medium,
    },
    PassConcept {
        name: "curl-flat",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Curl(12.0)), (Z, Curl(12.0)), (Slot, Flat), (Slot2, Flat), (TE, Sit(9.0)), (TE2, Out(5.0))],
        reads: &[Z, X, Slot, TE, RB],
        depth: PassDepth::Medium,
    },
    PassConcept {
        name: "dagger",
        drop: Drop::Deep,
        protection: Protection::Six,
        play_action: false,
        routes: &[(Slot, Seam), (Z, In(16.0)), (X, Go), (TE, Sit(7.0)), (Slot2, In(16.0)), (TE2, Out(6.0))],
        reads: &[Z, Slot, X, TE],
        depth: PassDepth::Deep,
    },
    PassConcept {
        name: "four verticals",
        drop: Drop::Deep,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Go), (Z, Go), (Slot, Seam), (Slot2, Seam), (TE, Seam), (TE2, Out(5.0))],
        reads: &[Slot, Slot2, TE, Z, X, RB],
        depth: PassDepth::Deep,
    },
    PassConcept {
        name: "Y-cross",
        drop: Drop::Deep,
        protection: Protection::Six,
        play_action: false,
        routes: &[(TE, In(15.0)), (Z, Post(14.0)), (X, Go), (Slot, Comeback(15.0)), (Slot2, Curl(12.0)), (TE2, Flat)],
        reads: &[TE, Z, Slot, X],
        depth: PassDepth::Deep,
    },
    PassConcept {
        name: "play-action shot",
        drop: Drop::Deep,
        protection: Protection::Max,
        play_action: true,
        routes: &[(Z, Post(14.0)), (X, In(16.0)), (Slot, Go), (TE, Corner(12.0)), (Slot2, Go), (TE2, Block)],
        reads: &[Z, TE, X, Slot],
        depth: PassDepth::Deep,
    },
    PassConcept {
        name: "play-action boot",
        drop: Drop::Boot,
        protection: Protection::Standard,
        play_action: true,
        routes: &[
            (TE, Flat),
            (X, Comeback(14.0)),
            (Z, Corner(12.0)),
            (Slot, Drag),
            (Slot2, In(12.0)),
            (TE2, Drag),
            (FB, Flat),
        ],
        reads: &[TE, FB, Z, X, Slot],
        depth: PassDepth::Medium,
    },
    PassConcept {
        name: "play-action dig",
        drop: Drop::Medium,
        protection: Protection::Six,
        play_action: true,
        routes: &[(X, In(14.0)), (Z, Go), (Slot, Sit(10.0)), (TE, Post(10.0)), (Slot2, In(12.0)), (TE2, Flat)],
        reads: &[X, TE, Slot, Z],
        depth: PassDepth::Medium,
    },
    PassConcept {
        name: "RB screen",
        drop: Drop::Screen,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Go), (Z, Go), (Slot, Go), (Slot2, Go), (TE, Seam), (RB, Screen)],
        reads: &[RB],
        depth: PassDepth::Screen,
    },
    PassConcept {
        name: "bubble screen",
        drop: Drop::Bubble,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(Slot, Bubble), (Z, Block), (X, Hitch(5.0)), (Slot2, Bubble), (TE, Block)],
        reads: &[Slot, Slot2],
        depth: PassDepth::Screen,
    },
    // Speed outs: the quick out, the most thrown route in the real NFL
    // (about one target in six under 10 air yards). Outside receivers break
    // flat at four yards; the slot sits over the ball (proposed, not
    // confirmed: the full play library is a later section).
    PassConcept {
        name: "speed outs",
        drop: Drop::Quick,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Out(4.0)), (Z, Out(4.0)), (Slot, Sit(6.0)), (Slot2, Out(4.0)), (TE, Seam), (TE2, Flat)],
        reads: &[Z, X, Slot, TE, RB],
        depth: PassDepth::Quick,
    },
    PassConcept {
        name: "fades",
        drop: Drop::Quick,
        protection: Protection::Six,
        play_action: false,
        routes: &[(X, Fade), (Z, Fade), (Slot, Slant), (TE, Slant), (Slot2, Slant), (TE2, Flat)],
        reads: &[X, Z, Slot, TE],
        depth: PassDepth::Quick,
    },
    // The library from real playbooks (plays and tactics topic 1). Drive:
    // a receiver's shallow cross with the tight end's dig behind it, the
    // West Coast staple. (It had the two the wrong way round until lane D06,
    // 2026-12-26: real receivers run 67% of the shallow crosses read first.)
    PassConcept {
        name: "drive",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(Z, Drag), (TE, In(12.0)), (X, Go), (Slot, Sit(6.0)), (Slot2, Out(8.0)), (TE2, Flat)],
        reads: &[Z, TE, Slot, RB],
        depth: PassDepth::Medium,
    },
    // Shallow cross: the split end drags under a dig and a clear-out.
    PassConcept {
        name: "shallow cross",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Drag), (TE, In(10.0)), (Z, Go), (Slot, Sit(7.0)), (Slot2, Corner(12.0)), (TE2, Flat)],
        reads: &[X, TE, Slot, RB],
        depth: PassDepth::Medium,
    },
    // Levels: two in-breakers at two depths stretch a hook defender.
    PassConcept {
        name: "levels",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(Slot, In(5.0)), (Z, In(12.0)), (X, Go), (TE, Flat), (Slot2, In(5.0)), (TE2, Sit(5.0))],
        reads: &[Z, Slot, TE, RB],
        depth: PassDepth::Medium,
    },
    // Spacing: five men sit in the windows of the underneath zones.
    PassConcept {
        name: "spacing",
        drop: Drop::Quick,
        protection: Protection::Standard,
        play_action: false,
        routes: &[
            (X, Hitch(5.0)),
            (Z, Hitch(5.0)),
            (Slot, Sit(5.0)),
            (TE, Sit(5.0)),
            (Slot2, Sit(5.0)),
            (TE2, Flat),
            (RB, Flat),
        ],
        reads: &[Slot, TE, RB, Z],
        depth: PassDepth::Quick,
    },
    // Snag: the outside man sits inside at five, the slot runs a corner,
    // the tight end the flat: a triangle on the flat defender.
    PassConcept {
        name: "snag",
        drop: Drop::Quick,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(Z, Sit(5.0)), (Slot, Corner(10.0)), (TE, Flat), (X, Slant), (Slot2, Flat), (TE2, Sit(5.0))],
        reads: &[Slot, Z, TE, X, RB],
        depth: PassDepth::Quick,
    },
    // Mills: a post over a dig, built to beat quarters.
    PassConcept {
        name: "mills",
        drop: Drop::Deep,
        protection: Protection::Six,
        play_action: false,
        routes: &[(Z, Post(12.0)), (Slot, In(14.0)), (X, Go), (TE, Sit(7.0)), (Slot2, In(14.0)), (TE2, Flat)],
        reads: &[Z, Slot, TE],
        depth: PassDepth::Deep,
    },
    // Y-option: the tight end works against his defender's leverage.
    PassConcept {
        name: "Y-option",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(TE, Sit(7.0)), (X, Go), (Z, Out(12.0)), (Slot, Curl(10.0)), (Slot2, Seam), (TE2, Flat)],
        reads: &[TE, Slot, Z, RB],
        depth: PassDepth::Medium,
    },
    // Texas: the back's angle route under a seam and an out. The play is
    // named for his route and he is read first, then the seam (lane D06).
    PassConcept {
        name: "Texas",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(RB, Angle), (TE, Seam), (Slot, Out(10.0)), (Z, Go), (X, In(12.0)), (Slot2, Seam)],
        reads: &[RB, TE, X, Slot],
        depth: PassDepth::Medium,
    },
    // Slot wheel: the slot wheels up the sideline under a post; it beats
    // man coverage.
    PassConcept {
        name: "slot wheel",
        drop: Drop::Medium,
        protection: Protection::Six,
        play_action: false,
        routes: &[(Slot, Wheel), (Z, Post(10.0)), (X, In(12.0)), (TE, Sit(6.0)), (Slot2, Slant), (TE2, Flat)],
        reads: &[Slot, Z, X, TE],
        depth: PassDepth::Medium,
    },
    // Tunnel screen: the flanker steps back and comes inside behind the
    // releasing linemen.
    PassConcept {
        name: "tunnel screen",
        drop: Drop::Screen,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(Z, Tunnel), (Slot, Block), (X, Go), (Slot2, Go), (TE, Seam)],
        reads: &[Z],
        depth: PassDepth::Screen,
    },
    // The pass halves of run-pass options (RPO): the quarterback reads one
    // defender at the mesh and throws only if he steps up for the run.
    PassConcept {
        name: "RPO glance",
        drop: Drop::Bubble,
        protection: Protection::Standard,
        play_action: true,
        routes: &[(X, Post(5.0)), (Z, Post(5.0)), (Slot, Bubble), (Slot2, Bubble), (TE, Block)],
        reads: &[X, Z],
        depth: PassDepth::Quick,
    },
    PassConcept {
        name: "RPO bubble",
        drop: Drop::Bubble,
        protection: Protection::Standard,
        play_action: true,
        routes: &[(Slot, Bubble), (Z, Block), (X, Block), (Slot2, Bubble), (TE, Block)],
        reads: &[Slot, Slot2],
        depth: PassDepth::Screen,
    },
    PassConcept {
        name: "RPO slant",
        drop: Drop::Bubble,
        protection: Protection::Standard,
        play_action: true,
        routes: &[(X, Slant), (Z, Slant), (Slot, Flat), (Slot2, Slant), (TE, Block)],
        reads: &[Z, Slot, X, Slot2],
        depth: PassDepth::Quick,
    },
    // The tight end's screen: he blocks down, lets his man go and slips out
    // behind the line, with the guards in front of him.
    PassConcept {
        name: "TE screen",
        drop: Drop::Screen,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Go), (Z, Block), (Slot, Block), (Slot2, Go), (TE, Screen)],
        reads: &[TE],
        depth: PassDepth::Screen,
    },
];

/// The same play with the slot receiver on the inside route it looks at
/// first, and the tight end on the slot's job (lane D06, `OffCall::inside`).
/// The library always gave the crossing route to the tight end, so he was
/// read first on 29 to 36 of 100 throws (real 23); real staffs hand it to the
/// man who runs it best: receivers run 66% of the deep crosses the passer
/// throws his first look to, 52% of the quick outs, and on the boot he looks
/// at the crosser about as often as at the tight end in the flat (FTN
/// charting with nflverse, 2022-25).
const TURNED: &[PassConcept] = &[
    PassConcept {
        name: "flood",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(Z, Go), (TE, Flat), (Slot, Out(11.0)), (X, In(14.0)), (Slot2, Out(11.0)), (TE2, Flat)],
        reads: &[Slot, TE, X, RB],
        depth: PassDepth::Medium,
    },
    PassConcept {
        name: "Y-cross",
        drop: Drop::Deep,
        protection: Protection::Six,
        play_action: false,
        routes: &[(Slot, In(15.0)), (Z, Post(14.0)), (X, Go), (TE, Flat), (Slot2, Curl(12.0)), (TE2, Flat)],
        reads: &[Slot, Z, TE, X],
        depth: PassDepth::Deep,
    },
    PassConcept {
        name: "Y-option",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(Slot, Sit(7.0)), (X, Go), (Z, Out(12.0)), (TE, Curl(10.0)), (Slot2, Seam), (TE2, Flat)],
        reads: &[Slot, TE, Z, RB],
        depth: PassDepth::Medium,
    },
    // The boot's routes stay: he looks at the crosser first, then the flat.
    PassConcept {
        name: "play-action boot",
        drop: Drop::Boot,
        protection: Protection::Standard,
        play_action: true,
        routes: &[
            (TE, Flat),
            (X, Comeback(14.0)),
            (Z, Corner(12.0)),
            (Slot, Drag),
            (Slot2, In(12.0)),
            (TE2, Drag),
            (FB, Flat),
        ],
        reads: &[Slot, TE, Z, X],
        depth: PassDepth::Medium,
    },
    // A tight end better for his position than the receivers are for theirs is
    // looked at first like a great receiver is (`first_look::turn_chance`): a
    // star tight end's extra first looks come on every route (FTN charting,
    // 2022-25: digs 2.7 times as many as the usual tight end's, slants 2.1,
    // drags 2.0, hitches 1.7, outs 1.4), and he leads 12.5 of 100 real NFL
    // teams in targets (nflverse, 2022-24). On these three he and the slot
    // receiver trade routes; on `TE_FIRST` he is read first on his own.
    PassConcept {
        name: "stick",
        drop: Drop::Quick,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(X, Go), (Z, Go), (TE, Sit(6.0)), (Slot2, Hitch(6.0)), (Slot, Flat), (TE2, Sit(6.0))],
        reads: &[TE, Slot, Slot2, X, RB],
        depth: PassDepth::Quick,
    },
    PassConcept {
        name: "smash",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[
            (X, Hitch(6.0)),
            (Z, Hitch(6.0)),
            (TE, Corner(11.0)),
            (Slot2, Corner(11.0)),
            (Slot, Sit(9.0)),
            (TE2, Flat),
        ],
        reads: &[TE, Z, Slot2, X, Slot, RB],
        depth: PassDepth::Medium,
    },
    PassConcept {
        name: "snag",
        drop: Drop::Quick,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(Z, Sit(5.0)), (TE, Corner(10.0)), (Slot, Flat), (X, Slant), (Slot2, Flat), (TE2, Sit(5.0))],
        reads: &[TE, Z, Slot, X, RB],
        depth: PassDepth::Quick,
    },
    // Drive with the tight end on the drag, as it is drawn for him.
    PassConcept {
        name: "drive",
        drop: Drop::Medium,
        protection: Protection::Standard,
        play_action: false,
        routes: &[(TE, Drag), (Z, In(12.0)), (X, Go), (Slot, Sit(6.0)), (Slot2, Out(8.0)), (TE2, Flat)],
        reads: &[TE, Z, Slot, RB],
        depth: PassDepth::Medium,
    },
];

/// The plays a star tight end is read first on with his own route, the rest
/// of the order as it is drawn (`first_look::turn_chance`).
const TE_FIRST: [&str; 9] = [
    "slant-flat",
    "hitches",
    "mesh",
    "curl-flat",
    "four verticals",
    "play-action dig",
    "fades",
    "shallow cross",
    "spacing",
];

/// Each library play's other way of being drawn (`turned`), by its number.
static OTHER_WAY: std::sync::LazyLock<Vec<Option<&'static PassConcept>>> = std::sync::LazyLock::new(|| {
    PASS_CONCEPTS
        .iter()
        .map(|c| {
            if let Some(t) = TURNED.iter().find(|t| t.name == c.name) {
                return Some(t);
            }
            if !TE_FIRST.contains(&c.name) {
                return None;
            }
            let rest = c.reads.iter().copied().filter(|&r| r != ORole::TE);
            let reads: Vec<ORole> = std::iter::once(ORole::TE).chain(rest).collect();
            let t = PassConcept {
                name: c.name,
                drop: c.drop,
                protection: c.protection,
                play_action: c.play_action,
                routes: c.routes,
                reads: Vec::leak(reads),
                depth: c.depth,
            };
            Some(&*Box::leak(Box::new(t)))
        })
        .collect()
});

/// Play `i` drawn its other way: with the slot receiver on the inside route
/// it looks at first in the tight end's place, or with a star tight end read
/// first. None for a play that always looks at the same place first.
pub fn turned(i: usize) -> Option<&'static PassConcept> {
    OTHER_WAY.get(i).copied().flatten()
}

/// Play `i` can be drawn its other way with a tight end on the field, and a
/// slot receiver or not (`slot`): where the two trade routes it takes both.
pub fn can_turn(i: usize, slot: bool, end: bool) -> bool {
    let trades = |c: &PassConcept| TURNED.iter().any(|t| t.name == c.name) && c.name != "drive";
    end && turned(i).is_some_and(|c| slot || !trades(c))
}

/// Play `i` as this call draws it (`OffCall::inside`).
pub fn drawn(i: usize, inside: bool) -> &'static PassConcept {
    inside.then(|| turned(i)).flatten().unwrap_or_else(|| pass_concept(i))
}

/// The pass halves of RPOs are called only inside an RPO.
pub fn is_rpo_half(c: &PassConcept) -> bool {
    c.name.starts_with("RPO")
}

/// A concept that can carry the run fake as a tag (scheme-fit item 3):
/// every dropback concept but the RPO halves and the play-action concepts,
/// which fake already. Screens too (real NFL 2022-2025: 27% of screens come
/// off a run fake, FTN charting).
pub fn takes_fake(c: &PassConcept) -> bool {
    !c.play_action && !is_rpo_half(c)
}

/// A concept's index by name.
/// Plays built in the designer (topic 8), numbered after the library.
static DESIGNED: std::sync::RwLock<Vec<&'static PassConcept>> = std::sync::RwLock::new(Vec::new());

/// A pass concept by number: the library's, then designed plays.
pub fn pass_concept(i: usize) -> &'static PassConcept {
    if i < PASS_CONCEPTS.len() {
        &PASS_CONCEPTS[i]
    } else {
        DESIGNED.read().map(|d| d[i - PASS_CONCEPTS.len()]).unwrap_or(&PASS_CONCEPTS[0])
    }
}

/// Adds a designed play to the playbook and returns its number. Designs
/// are few and live for the whole run, so each is kept for good.
pub fn register_concept(c: PassConcept) -> usize {
    let mut d = DESIGNED.write().unwrap_or_else(|e| e.into_inner());
    d.push(Box::leak(Box::new(c)));
    PASS_CONCEPTS.len() + d.len() - 1
}

pub fn concept(name: &str) -> usize {
    PASS_CONCEPTS.iter().position(|c| c.name == name).unwrap_or(0)
}

/// A designed play's number by the name the call ends with (the Data
/// section's charting files it under its library look, `film_concept`).
pub fn designed_named(call: &str) -> Option<usize> {
    let d = DESIGNED.read().ok()?;
    d.iter().position(|c| !c.name.is_empty() && call.ends_with(c.name)).map(|k| PASS_CONCEPTS.len() + k)
}

/// The library concept a play is filed under on the other side's film
/// (update 3, F28). A library play is itself; a designed play is read as
/// the library concept it looks most like: the same route by the same
/// man counts most, the same route by anyone half, then the drop, play
/// action, depth and protection.
pub fn film_concept(i: usize) -> usize {
    if i < PASS_CONCEPTS.len() {
        return i;
    }
    let d = pass_concept(i);
    let kind = std::mem::discriminant::<Route>;
    let score = |c: &PassConcept| -> f64 {
        let mut s = 0.0;
        for &(o, r) in d.routes.iter().filter(|x| !x.1.blocks()) {
            if c.routes.iter().any(|&(co, cr)| co == o && kind(&cr) == kind(&r)) {
                s += 2.0;
            } else if c.routes.iter().any(|&(_, cr)| kind(&cr) == kind(&r)) {
                s += 1.0;
            }
        }
        s += (c.drop == d.drop) as u8 as f64
            + 2.0 * (c.play_action == d.play_action) as u8 as f64
            + (c.depth == d.depth) as u8 as f64
            + 0.5 * (c.protection == d.protection) as u8 as f64;
        s
    };
    let mut best = (0, f64::NEG_INFINITY);
    for (k, c) in PASS_CONCEPTS.iter().enumerate().filter(|(_, c)| !is_rpo_half(c)) {
        let s = score(c);
        if s > best.1 {
            best = (k, s);
        }
    }
    best.0
}

/// A route for a role in a concept; unlisted roles block or check-release.
pub fn route_for(c: &PassConcept, role: ORole) -> Route {
    if let Some(&(_, r)) = c.routes.iter().find(|(o, _)| *o == role) {
        return r;
    }
    // The CFL's fifth receiver runs the tight end's route in a set without
    // one (the inside man's seam, sit or flat), else the second slot's.
    if role == Slot3 {
        let te = c.routes.iter().find(|(o, _)| *o == TE).or_else(|| c.routes.iter().find(|(o, _)| *o == Slot2));
        return te.map_or(Seam, |&(_, r)| if r.blocks() { Seam } else { r });
    }
    match role {
        RB => match c.protection {
            Protection::Standard => CheckRelease,
            _ => Block,
        },
        TE | TE2 | TE3 | FB => match c.protection {
            Protection::Max => Block,
            _ => {
                if role == TE {
                    Sit(6.0)
                } else {
                    Block
                }
            }
        },
        r if r.is_line() => Block,
        _ => Go,
    }
}

/// The group's tight ends past the first, in the order they take the jobs
/// of the receivers it lacks (lane SF2, item 2).
pub(crate) fn extra_ends(p: Personnel) -> &'static [ORole] {
    match p {
        Personnel::P13 => &[TE2, TE3],
        Personnel::P12 | Personnel::P22 => &[TE2],
        _ => &[],
    }
}

/// The receiver whose place a tight end past the first takes in a
/// concept (lane SF2, item 2): the concept's reads in order, each receiver
/// the group lacks going to the next of its extra tight ends (the second,
/// then the third) that the concept doesn't read already. Real offenses
/// give their second and third tight ends the slot's and the flanker's
/// places: 2024 NFL, tight ends draw 33% of the targets in 12 personnel,
/// the second on the field 43% of them, and 56% in 13 (nflverse with FTN
/// charting). Seven-man protection keeps them in, a screen keeps its own
/// men, and a receiver who blocks or runs a receiver's screen (the bubble,
/// the tunnel) leaves no place to take.
pub(crate) fn stand_in(c: &PassConcept, p: Personnel, te: ORole) -> Option<ORole> {
    // Only the group's extra tight ends take a place (every call asks this
    // of all eleven men, so the others leave at once).
    if c.protection == Protection::Max || c.depth == PassDepth::Screen || !extra_ends(p).contains(&te) {
        return None;
    }
    let mut ends = extra_ends(p).iter().filter(|e| !c.reads.contains(e));
    for &r in c.reads {
        if p.has(r) || !matches!(r, X | Z | Slot | Slot2) {
            continue;
        }
        if matches!(route_for(c, r), Block | CheckRelease | Bubble | Tunnel | Screen) {
            continue;
        }
        match ends.next() {
            Some(&e) if e == te => return Some(r),
            Some(_) => {}
            None => return None,
        }
    }
    None
}

/// The concept's own route for the second tight end, when it takes him
/// into the pattern: the job the library draws for a heavy set's extra
/// tight end, mostly the flat.
fn own_route(c: &PassConcept) -> Option<Route> {
    c.routes.iter().find(|x| x.0 == TE2).map(|x| x.1).filter(|r| !matches!(r, Block | CheckRelease))
}

/// The man lines up on the strong side of the ball in this formation,
/// before any motion.
fn strong_side(f: &Formation, role: ORole) -> bool {
    let mid = width() / 2.0;
    let still = Formation { motion: Motion::None, ..*f };
    (align(&still, role, 0.0, mid).y - mid) * f.strength > 0.0
}

/// What the group's routes read of the formation (`route_in`): its set,
/// for a group whose extra tight ends take missing receivers' places (12,
/// 13 and 22 personnel), else nothing. The routes read where the men line
/// up before any motion, the same on either strength, so a group's set
/// names them: 22's second tight end runs the flanker's route from the
/// wing and his own from inline across the ball. The call's memo keys
/// third down's weights on it (`sticks_depth` reads the routes).
pub(crate) fn route_set(f: &Formation) -> u8 {
    if extra_ends(f.personnel).is_empty() { 0 } else { f.set as u8 + 1 }
}

/// A man's route in a pass concept as his group lines up (lane SF2, item
/// 2). A tight end past the first who takes a missing receiver's place
/// (`stand_in`) runs that receiver's route, except in four cases, where he
/// runs the concept's own job for the second tight end (`own_route`)
/// instead, when it draws him one (Texas doesn't):
/// - The first of them in an inside place (the slot's or the second
///   slot's) keeps that route only when it is a tight end's own (the seam,
///   the corner, the drag: real playbooks' Y-seam, Y-corner and mesh).
/// - A man who lines up across the ball from the outside receiver whose
///   place he takes (the flanker's, for an inline tight end on the weak
///   side) never runs his route: it is drawn for the other side of the
///   play, the flood's corner on a bootleg that rolls away from him, and
///   the library's job for a weak-side tight end is his own (the drag back
///   across into the roll).
/// - A man across the ball from the inside place he takes keeps its route
///   only when it works from either side: the seam, the drag, or a route
///   the concept draws in both inside places (smash's two corners, the
///   hitches' two seams). Snag's corner belongs to the triangle on the
///   slot's side, so a weak-side tight end standing in for the slot runs
///   his own job, not a corner away from it.
/// - A borrowed route that would finish within three yards of another
///   receiver's (`lands_on`, the designer's rule that one defender covers
///   both): the 13 group's second tight end, on the wing beside the first,
///   ran the flanker's slant a yard and a half from the tight end's slant,
///   and the flanker's hitch on top of the tight end's sit.
///
/// The places follow the concept's reads, so in 13 personnel, which lacks
/// the flanker too, the second tight end takes the flanker's place in some
/// concepts and the slot's in others, and the third the next. Real second
/// and third tight ends run short: 2024 NFL, 6.3 air yards a target for
/// the second in 12 personnel (the first 7.0), 6.5 and 4.5 for the second
/// and third in 13 (7.6), a third of their targets quick outs and flats,
/// and a fifth corners, digs and seams (nflverse with FTN charting).
/// Everyone else as `route_for`.
pub fn route_in(c: &PassConcept, f: &Formation, role: ORole) -> Route {
    let p = f.personnel;
    if c.drop == Drop::Bubble && c.depth == PassDepth::Screen {
        // The bubble goes to the man inside, and everyone outside him blocks.
        if role == X && !f.trips() && p.has(Slot2) || role == Slot2 && f.trips() && p.has(Slot) {
            return Block;
        }
    }
    let Some(r) = stand_in(c, p, role) else { return route_for(c, role) };
    let theirs = route_for(c, r);
    let Some(own) = own_route(c) else { return theirs };
    let across = strong_side(f, role) != strong_side(f, r);
    let swap = if matches!(r, X | Z) {
        across
    } else {
        let inside = |e: ORole| stand_in(c, p, e).is_some_and(|x| matches!(x, Slot | Slot2));
        let first = extra_ends(p).iter().take_while(|e| **e != role).all(|e| !inside(*e));
        let mirror = if r == Slot { Slot2 } else { Slot };
        let both_sides = matches!(theirs, Seam | Drag) || c.routes.iter().any(|x| x.0 == mirror && x.1 == theirs);
        first && !matches!(theirs, Seam | Corner(_) | Drag) || across && !both_sides
    };
    if swap || lands_on(c, f, role, theirs) { own } else { theirs }
}

/// The borrowed route would finish within three yards of another
/// receiver's, as the group lines up before any motion (the designer's
/// rule, `designer::review`: one defender covers both). The backs and the
/// extra tight ends don't count: the backs' routes are checkdowns, and the
/// concept's own jobs for the extra tight ends are drawn beside the others.
fn lands_on(c: &PassConcept, f: &Formation, role: ORole, route: Route) -> bool {
    let mid = width() / 2.0;
    let still = Formation { motion: Motion::None, ..*f };
    let end = |o: ORole, r: Route| {
        let s = align(&still, o, 0.0, mid);
        r.end(s, 0.0, if s.y >= mid { 1.0 } else { -1.0 })
    };
    let mine = end(role, route);
    f.personnel.roles().iter().any(|&o| {
        matches!(o, X | Z | Slot | Slot2 | TE) && {
            let r = route_for(c, o);
            !matches!(r, Block | CheckRelease | Screen) && end(o, r).dist(mine) < 3.0
        }
    })
}

/// A pass concept's reads as the group lines up (lane SF2, item 2): the
/// concept's own order, a tight end past the first read where the receiver
/// whose place he takes would be. Before, no concept read the second or
/// third tight end.
pub fn reads_in(c: &PassConcept, f: &Formation) -> Vec<ORole> {
    reads_of(c, f.personnel).collect()
}

/// `reads_in` one read at a time, for a caller who wants only the first
/// few (third down's check of the routes that reach the sticks).
pub(crate) fn reads_of(c: &PassConcept, p: Personnel) -> impl Iterator<Item = ORole> + '_ {
    c.reads.iter().filter_map(move |&r| {
        if p.has(r) { Some(r) } else { extra_ends(p).iter().copied().find(|&e| stand_in(c, p, e) == Some(r)) }
    })
}

/// Every library concept's bit in `readable_library`: a group whose mask
/// is this can run them all.
pub const LIBRARY_ALL: u64 = u64::MAX >> (64 - PASS_CONCEPTS.len());

/// The group can run the concept: one of its reads is on the field
/// (`reads_in`).
pub fn readable(c: &PassConcept, f: &Formation) -> bool {
    if c.depth == PassDepth::Screen {
        // A screen goes to the man it is drawn for.
        return c.reads.first().is_some_and(|r| f.personnel.has(*r));
    }
    c.reads.iter().any(|r| f.personnel.has(*r))
        || extra_ends(f.personnel).iter().any(|e| stand_in(c, f.personnel, *e).is_some())
}

/// The library concepts the group can run (`readable`), one bit a concept,
/// worked out once a group: the play caller reads it on every pass call.
pub fn readable_library(p: Personnel) -> u64 {
    static MASKS: [std::sync::OnceLock<u64>; 16] = [const { std::sync::OnceLock::new() }; 16];
    *MASKS[p as usize].get_or_init(|| {
        let f = Formation::plain(p, Backfield::Shotgun, 1.0);
        PASS_CONCEPTS.iter().enumerate().filter(|(_, c)| readable(c, &f)).fold(0, |m, (i, _)| m | (1 << i))
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum RunConcept {
    InsideZone,
    OutsideZone,
    Power,
    Counter,
    Draw,
    Sneak,
    /// Inside zone with the quarterback reading the backside end.
    ZoneRead,
    Toss,
    /// Wing-T buck sweep: both guards pull.
    BuckSweep,
    /// Downhill double teams with no puller, the back reading the Mike.
    Duo,
    /// The playside defensive tackle is left alone and trapped by the
    /// backside guard.
    Trap,
    /// The fullback leads on the linebacker in the hole.
    Iso,
    /// The jet motion man takes the handoff at full speed to the edge.
    JetSweep,
    /// The quarterback carries on power, the back leads.
    QbPower,
    /// The quarterback attacks the edge and pitches off the end man.
    SpeedOption,
    /// Dive, keep or pitch off two defenders (wing-T, flexbone).
    TripleOption,
    /// The fullback's dive read off the first lineman past the center, the
    /// quarterback keeping it inside behind the playside slotback (lane OP1).
    Midline,
    /// The tail motion man takes a pitch on the run to the edge (lane OP1).
    RocketToss,
}

pub const RUN_CONCEPTS: [RunConcept; 18] = [
    RunConcept::InsideZone,
    RunConcept::OutsideZone,
    RunConcept::Power,
    RunConcept::Counter,
    RunConcept::Draw,
    RunConcept::Sneak,
    RunConcept::ZoneRead,
    RunConcept::Toss,
    RunConcept::BuckSweep,
    RunConcept::Duo,
    RunConcept::Trap,
    RunConcept::Iso,
    RunConcept::JetSweep,
    RunConcept::QbPower,
    RunConcept::SpeedOption,
    RunConcept::TripleOption,
    RunConcept::Midline,
    RunConcept::RocketToss,
];

/// Where the triple option's dive aims, in yards from the center toward the
/// play: the outside hip of the playside guard (the inside veer).
pub const DIVE_AIM: f64 = 2.0;

impl RunConcept {
    /// The option's reads leave men unblocked on the playside for the
    /// quarterback (lane OP1): the triple option and the midline.
    pub fn read_front(self) -> bool {
        matches!(self, RunConcept::TripleOption | RunConcept::Midline)
    }
    pub fn name(self) -> &'static str {
        match self {
            RunConcept::InsideZone => "inside zone",
            RunConcept::OutsideZone => "outside zone",
            RunConcept::Power => "power",
            RunConcept::Counter => "counter",
            RunConcept::Draw => "draw",
            RunConcept::Sneak => "QB sneak",
            RunConcept::ZoneRead => "zone read",
            RunConcept::Toss => "toss",
            RunConcept::BuckSweep => "buck sweep",
            RunConcept::Duo => "duo",
            RunConcept::Trap => "trap",
            RunConcept::Iso => "iso",
            RunConcept::JetSweep => "jet sweep",
            RunConcept::QbPower => "QB power",
            RunConcept::SpeedOption => "speed option",
            RunConcept::TripleOption => "triple option",
            RunConcept::Midline => "midline option",
            RunConcept::RocketToss => "rocket toss",
        }
    }
    /// The quarterback carries (or may).
    pub fn qb_run(self) -> bool {
        matches!(self, RunConcept::Sneak | RunConcept::QbPower)
    }
    /// Gap schemes: linemen down-block and someone pulls or leads.
    pub fn gap_scheme(self) -> bool {
        matches!(
            self,
            RunConcept::Power
                | RunConcept::Counter
                | RunConcept::BuckSweep
                | RunConcept::Trap
                | RunConcept::Iso
                | RunConcept::QbPower
                | RunConcept::Duo
        )
    }
    /// Where the back aims, in yards from the center toward the play side,
    /// and whether the scheme pulls a backside guard (gap schemes).
    /// The pace a back presses the line at, yards per second: zone runs
    /// patient, gap runs downhill, sneaks at full speed (0).
    /// Proposed, not confirmed (Claude's reading of NGS time to the line,
    /// about 2.8 s from the snap).
    /// Slow to the hole, fast through it: about two thirds of what it was
    /// (backs reached the line 0.7 s before the real Next Gen time; with
    /// the later handoff they reach it at about 2.55 s, real 2.76;
    /// proposed, not confirmed).
    pub fn press(self) -> f64 {
        match self {
            RunConcept::InsideZone | RunConcept::ZoneRead | RunConcept::OutsideZone => 4.1,
            RunConcept::Power | RunConcept::Counter | RunConcept::BuckSweep => 4.7,
            RunConcept::Duo | RunConcept::Trap | RunConcept::Iso => 4.55,
            // The quarterback keeps from the snap behind his pullers; the
            // Next Gen time is the backs' (at 4.55 QB power gained 0.7 a
            // carry on the test teams).
            RunConcept::QbPower => 7.0,
            RunConcept::Draw => 3.9,
            RunConcept::Sneak | RunConcept::RocketToss => 0.0,
            // Real tosses go wide at 6.1 yards a second and cross the line
            // 3.5 s after the snap, jet sweeps at 7.3 and 3.2 s. At full
            // speed ours were round the end before the defense could run
            // there: 10.2 yards a toss (real 4.4 in the NFL; first downs,
            // 2026-12-31; proposed, not confirmed).
            RunConcept::Toss => 6.0,
            RunConcept::JetSweep => 7.0,
            RunConcept::SpeedOption => 0.0,
            // The dive hits at full speed off the quarterback's ride.
            RunConcept::TripleOption | RunConcept::Midline => 0.0,
        }
    }

    pub fn aim(self) -> (f64, u8) {
        match self {
            RunConcept::InsideZone | RunConcept::ZoneRead => (1.8, 0),
            RunConcept::OutsideZone => (5.5, 0),
            RunConcept::Power => (2.8, 1),
            RunConcept::Counter => (3.0, 2),
            RunConcept::Draw => (0.8, 0),
            RunConcept::Sneak => (0.4, 0),
            RunConcept::Toss => (8.0, 0),
            RunConcept::BuckSweep => (6.5, 2),
            RunConcept::Duo => (1.2, 0),
            RunConcept::Trap => (0.9, 1),
            RunConcept::Iso => (1.0, 0),
            RunConcept::JetSweep => (11.0, 0),
            RunConcept::QbPower => (2.6, 1),
            RunConcept::SpeedOption => (7.5, 0),
            RunConcept::TripleOption => (DIVE_AIM, 0),
            RunConcept::Midline => (0.3, 0),
            RunConcept::RocketToss => (9.5, 0),
        }
    }

    /// The family of concepts a player learns it with (topic 4).
    pub fn family(self) -> Family {
        match self {
            RunConcept::InsideZone | RunConcept::Duo | RunConcept::Draw | RunConcept::Sneak => Family::InsideZone,
            RunConcept::OutsideZone | RunConcept::Toss | RunConcept::JetSweep | RunConcept::RocketToss => {
                Family::OutsideZone
            }
            RunConcept::Power
            | RunConcept::Counter
            | RunConcept::BuckSweep
            | RunConcept::Trap
            | RunConcept::Iso
            | RunConcept::QbPower => Family::Gap,
            RunConcept::ZoneRead | RunConcept::SpeedOption | RunConcept::TripleOption | RunConcept::Midline => {
                Family::Option
            }
        }
    }
}

/// Concept families (topic 4.1): players learn parts, not plays, and what
/// they know of a family carries to every play built from it and across
/// systems that share it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Family {
    InsideZone,
    OutsideZone,
    Gap,
    Option,
    Rpo,
    Quick,
    Dropback,
    PlayAction,
    Screen,
    /// Defense: the front's fits, single-high and two-high zones, man, and
    /// pressures with stunts.
    Front,
    SingleHigh,
    TwoHigh,
    Man,
    Pressure,
}

pub const FAMILY_COUNT: usize = 14;

impl Family {
    pub const ALL: [Family; FAMILY_COUNT] = [
        Family::InsideZone,
        Family::OutsideZone,
        Family::Gap,
        Family::Option,
        Family::Rpo,
        Family::Quick,
        Family::Dropback,
        Family::PlayAction,
        Family::Screen,
        Family::Front,
        Family::SingleHigh,
        Family::TwoHigh,
        Family::Man,
        Family::Pressure,
    ];
    pub fn name(self) -> &'static str {
        [
            "inside zone",
            "outside zone",
            "gap runs",
            "option",
            "RPOs",
            "quick game",
            "dropback",
            "play action",
            "screens",
            "front and fits",
            "single-high zone",
            "two-high zone",
            "man",
            "pressures and stunts",
        ][self as usize]
    }
    pub fn offense(self) -> bool {
        (self as usize) < Family::Front as usize
    }
}

/// The family of a pass concept.
pub fn pass_family(c: &PassConcept) -> Family {
    faked_family(c, false)
}

/// The family of a pass concept thrown off a run fake or not (minor bug
/// 412): a faked throw is play action whatever its routes (a faked flood is
/// play action, not a flood), as a screen stays a screen, like the
/// library's own play-action concepts.
pub fn faked_family(c: &PassConcept, fake: bool) -> Family {
    if is_rpo_half(c) {
        Family::Rpo
    } else if c.depth == PassDepth::Screen {
        Family::Screen
    } else if c.play_action || fake {
        Family::PlayAction
    } else if c.depth == PassDepth::Quick {
        Family::Quick
    } else {
        Family::Dropback
    }
}

/// The family of an offensive call.
pub fn call_family(k: PlayKind) -> Family {
    match k {
        PlayKind::Run(r) => r.family(),
        PlayKind::Pass(i) => pass_family(pass_concept(i)),
        PlayKind::Rpo(..) => Family::Rpo,
        _ => Family::Quick,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum PlayKind {
    Run(RunConcept),
    Pass(usize),
    /// A run-pass option: the run, and the quick throw the quarterback
    /// pulls to if the read defender steps up (college linemen may be three
    /// yards downfield on it, NFL linemen one).
    Rpo(RunConcept, usize),
    Kneel,
    Spike,
}

impl PlayKind {
    pub fn is_run(self) -> bool {
        matches!(self, PlayKind::Run(_))
    }
    pub fn is_pass(self) -> bool {
        matches!(self, PlayKind::Pass(_))
    }
}

/// The offense's call.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OffCall {
    pub formation: Formation,
    pub kind: PlayKind,
    /// +1: run to the offense's left (higher y), -1 to the right.
    pub dir: f64,
    /// Hurry-up tempo.
    pub tempo: bool,
    /// The second play of a "kill" call (topic 3.3): the quarterback picks
    /// one of the two at the line.
    pub alt: Option<PlayKind>,
    /// Why the caller chose it (topic 6.6), in a few words.
    #[serde(deserialize_with = "crate::save::leaked")]
    pub why: crate::save::Text,
    /// A run fake before the throw (scheme-fit item 3): any dropback
    /// concept can carry it (Cain, 2026-11-17), mostly from under center.
    /// The library's own play-action concepts always fake.
    #[serde(default)]
    pub fake: bool,
    /// A Hail Mary on a half's last snap (engine gaps item 15): every
    /// receiver floods the end zone, the passer buys time and throws it up
    /// among them.
    #[serde(default)]
    pub hail: bool,
    /// The last play from too far out for a Hail Mary (engine gaps item
    /// 16): a catch, then laterals until a man breaks free or is caught.
    #[serde(default)]
    pub laterals: bool,
    /// Your order on an option (option offense lane OP3): the quarterback
    /// gives, keeps or pitches it without reading anybody. None lets him
    /// read it, as every AI staff does. Read it through `ordered`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<Order>,
    /// The first look named on the call (lane D06, `first_look`): the man the
    /// passer looks at first, or whoever a corner covers. None: as drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
    /// The play is drawn its other way (`turned`): the slot receiver on the
    /// inside route it looks at first, or a star tight end read first. The
    /// staff settles it from the men on the field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inside: bool,
}

impl OffCall {
    pub fn new(formation: Formation, kind: PlayKind, dir: f64, tempo: bool) -> OffCall {
        OffCall {
            formation,
            kind,
            dir,
            tempo,
            alt: None,
            why: "",
            fake: false,
            hail: false,
            laterals: false,
            order: None,
            look: None,
            inside: false,
        }
    }
    /// The pass this call runs, as it is drawn for it (`drawn`).
    pub fn pass(&self) -> Option<&'static PassConcept> {
        match self.kind {
            PlayKind::Pass(i) | PlayKind::Rpo(_, i) => Some(drawn(i, self.inside)),
            _ => None,
        }
    }
    /// The order the play can take: a check at the line to another play
    /// leaves the old one's behind.
    pub fn ordered(&self) -> Option<Order> {
        match self.kind {
            PlayKind::Run(rc) => self.order.filter(|o| super::option::orders(rc).contains(o)),
            _ => None,
        }
    }
    /// A throw off a run fake: the tag, or a play-action concept.
    pub fn play_action(&self) -> bool {
        match self.kind {
            PlayKind::Pass(i) => self.fake || pass_concept(i).play_action,
            _ => false,
        }
    }
    /// The concept family this call counts as for the film, the ideas that
    /// spread, a new idea's surprise and how well a man knows his job: a
    /// throw off a run fake is play action (minor bug 412).
    pub fn family(&self) -> Family {
        match self.kind {
            PlayKind::Pass(i) => faked_family(pass_concept(i), self.fake),
            k => call_family(k),
        }
    }
    pub fn describe(&self) -> String {
        let m = self.formation.motion;
        let pre = if m == Motion::None { String::new() } else { format!("{}, ", m.name()) };
        let body = match self.kind {
            PlayKind::Run(r) => format!("{} {}", r.name(), if self.dir > 0.0 { "left" } else { "right" }),
            PlayKind::Pass(i) if self.fake && !pass_concept(i).play_action => {
                format!("play-action {}", pass_concept(i).name)
            }
            PlayKind::Pass(i) => pass_concept(i).name.to_string(),
            PlayKind::Rpo(r, i) => format!("{} with {}", r.name(), pass_concept(i).name),
            PlayKind::Kneel => "kneel".into(),
            PlayKind::Spike => "spike".into(),
        };
        let order = self.ordered().map_or(String::new(), |o| format!("ordered {}, ", o.name()));
        format!("{pre}{order}{body}")
    }
}

/// The motion a call's words open with ("jet motion, inside zone left"),
/// "none" without one.
pub fn motion_in(call: &str) -> &'static str {
    Motion::ALL.into_iter().map(Motion::name).find(|m| call.contains(&format!("{m}, "))).unwrap_or("none")
}

/// A call's words without the motion and the order in front: the play.
pub fn play_in(call: &str) -> &str {
    let mut c = call;
    for m in Motion::ALL.into_iter().map(Motion::name) {
        c = c.strip_prefix(m).and_then(|x| x.strip_prefix(", ")).unwrap_or(c);
    }
    for o in Order::ALL {
        c = c.strip_prefix("ordered ").and_then(|x| x.strip_prefix(o.name())?.strip_prefix(", ")).unwrap_or(c);
    }
    c
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Coverage {
    Cover0,
    Cover1,
    Cover2,
    Tampa2,
    Cover3,
    Cover4,
    Cover2Man,
    Cover6,
    /// Cover 1 with a robber: a safety or linebacker sits in the middle
    /// hole at ten yards instead of taking the tight end.
    Cover1Robber,
    /// Pattern-matching Cover 3: the curl-flat defenders carry the second
    /// receiver up the seam and the corners carry the first.
    Cover3Match,
}

pub const COVERAGE_COUNT: usize = 10;

impl Coverage {
    pub const ALL: [Coverage; COVERAGE_COUNT] = [
        Coverage::Cover0,
        Coverage::Cover1,
        Coverage::Cover2,
        Coverage::Tampa2,
        Coverage::Cover3,
        Coverage::Cover4,
        Coverage::Cover2Man,
        Coverage::Cover6,
        Coverage::Cover1Robber,
        Coverage::Cover3Match,
    ];
    pub fn name(self) -> &'static str {
        [
            "Cover 0",
            "Cover 1",
            "Cover 2",
            "Tampa 2",
            "Cover 3",
            "Cover 4",
            "2-man",
            "Cover 6",
            "Cover 1 robber",
            "Cover 3 match",
        ][self as usize]
    }
    pub fn is_man(self) -> bool {
        matches!(self, Coverage::Cover0 | Coverage::Cover1 | Coverage::Cover2Man | Coverage::Cover1Robber)
    }
    /// Deep safeties.
    pub fn high(self) -> u8 {
        match self {
            Coverage::Cover0 => 0,
            Coverage::Cover1 | Coverage::Cover3 | Coverage::Cover1Robber | Coverage::Cover3Match => 1,
            _ => 2,
        }
    }
    /// The family a defender learns it with (topic 4).
    pub fn family(self) -> Family {
        if self.is_man() {
            Family::Man
        } else if self.high() == 2 {
            Family::TwoHigh
        } else {
            Family::SingleHigh
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DefPersonnel {
    Base,
    Nickel,
    Dime,
    GoalLine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Pressure {
    /// Four rushers.
    Four,
    /// A linebacker blitzes.
    LbBlitz,
    /// A corner or safety blitzes.
    DbBlitz,
    /// Two linebackers through the A gaps.
    DoubleA,
    /// Four rushers, but a linebacker comes and a lineman drops.
    Simulated,
    /// A fire zone: five rushers (a linebacker and a nickel or safety, an
    /// end dropping), three deep and three under behind it.
    FireZone,
}

impl Pressure {
    pub fn extra(self) -> u8 {
        match self {
            Pressure::Four | Pressure::Simulated => 0,
            Pressure::LbBlitz | Pressure::DbBlitz | Pressure::FireZone => 1,
            Pressure::DoubleA => 2,
        }
    }
    pub fn name(self) -> &'static str {
        ["four-man rush", "linebacker blitz", "DB blitz", "double-A blitz", "simulated pressure", "fire zone"]
            [self as usize]
    }
}

/// Where the defensive line lines up (topic 1: each lineman in a real
/// technique). Over: the three-technique to the strength; under: to the
/// weak side, the strong end tight; wide: the ends outside the tight end
/// (wide nine); odd: a nose on the center and five-techniques; tite: a nose
/// and two four-i's (closes the B gaps against inside runs); bear: the
/// center and both guards covered, so nobody climbs free.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FrontLook {
    Over,
    Under,
    Wide,
    Odd,
    Tite,
    Bear,
}

impl FrontLook {
    pub fn name(self) -> &'static str {
        ["over", "under", "wide nine", "odd", "tite", "bear"][self as usize]
    }
}

/// A line stunt (topic 1): the tackle crashes out and the end loops in
/// (T-E), the end crashes in and the tackle loops out (E-T), or the two
/// tackles twist. A line that passes it off cleanly stops it; one that
/// doesn't leaves the looper free.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Stunt {
    None,
    TackleEnd,
    EndTackle,
    Twist,
}

impl Stunt {
    pub fn name(self) -> &'static str {
        ["", "T-E stunt", "E-T stunt", "tackle twist"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DefCall {
    pub personnel: DefPersonnel,
    pub coverage: Coverage,
    pub pressure: Pressure,
    /// Safeties rotate after the snap from the shell they showed.
    pub disguise: bool,
    pub front: FrontLook,
    pub stunt: Stunt,
    /// A linebacker spies a running quarterback (topic 5.4).
    pub spy: bool,
    /// The strong safety walks down into the box (`answers::box_chance`).
    /// Only a call that brings him down has him to walk down: `loaded`.
    #[serde(default)]
    pub down: bool,
}

impl DefCall {
    pub fn new(personnel: DefPersonnel, coverage: Coverage, pressure: Pressure) -> DefCall {
        DefCall {
            personnel,
            coverage,
            pressure,
            disguise: false,
            front: FrontLook::Over,
            stunt: Stunt::None,
            spy: false,
            down: false,
        }
    }
    /// An extra man in the box: the strong safety, in a one-high look the
    /// defense shows as it is.
    pub fn loaded(&self) -> bool {
        self.down && self.coverage.high() < 2 && !self.disguise
    }
    pub fn describe(&self) -> String {
        let mut s = format!("{}, {}", self.coverage.name(), self.pressure.name());
        if self.stunt != Stunt::None {
            s.push_str(&format!(", {}", self.stunt.name()));
        }
        if self.spy {
            s.push_str(", QB spy");
        }
        s
    }
}
