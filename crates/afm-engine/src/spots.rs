//! Depth-chart spots (fix list topic 3): the real spots inside each listed
//! position. A team lists a left and a right tackle, guards and a center, a
//! nose tackle, a middle and outside linebackers, a slot corner, a free and
//! a strong safety, and a fullback. Every player is rated at each spot of
//! his group from his attributes; a staff sets its spots each spring, and a
//! man asked to play a spot he has never been listed at plays below his
//! rating there (3.3). The spot leans are proposed, not confirmed.

use crate::attributes::Attr::{self, *};
use crate::attributes::Attributes;
use crate::player::Player;
use crate::positions::{Position, overall_for};
use crate::same::Same;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
pub enum Spot {
    #[default]
    QB,
    RB,
    FB,
    WR,
    TE,
    LT,
    RT,
    G,
    C,
    EDGE,
    DT,
    NT,
    MLB,
    OLB,
    CB,
    NB,
    FS,
    SS,
    K,
    P,
    LS,
    /// The strong-side linebacker (linebacker proposal L1, 2026-11-07): his
    /// own job beside the Will (`OLB`), added last so saved spots keep
    /// their bits.
    SAM,
}

pub const SPOT_COUNT: usize = 22;

impl Spot {
    pub const ALL: [Spot; SPOT_COUNT] = [
        Spot::QB,
        Spot::RB,
        Spot::FB,
        Spot::WR,
        Spot::TE,
        Spot::LT,
        Spot::RT,
        Spot::G,
        Spot::C,
        Spot::EDGE,
        Spot::DT,
        Spot::NT,
        Spot::MLB,
        Spot::OLB,
        Spot::CB,
        Spot::NB,
        Spot::FS,
        Spot::SS,
        Spot::K,
        Spot::P,
        Spot::LS,
        Spot::SAM,
    ];

    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        [
            "QB", "RB", "FB", "WR", "TE", "LT", "RT", "G", "C", "EDGE", "DT", "NT", "MLB", "OLB", "CB", "NB", "FS",
            "SS", "K", "P", "LS", "SAM",
        ][self as usize]
    }

    /// The listed position this spot belongs to.
    pub fn position(self) -> Position {
        use Position as P;
        match self {
            Spot::QB => P::QB,
            Spot::RB | Spot::FB => P::RB,
            Spot::WR => P::WR,
            Spot::TE => P::TE,
            Spot::LT | Spot::RT => P::OT,
            Spot::G | Spot::C => P::IOL,
            Spot::EDGE => P::EDGE,
            Spot::DT | Spot::NT => P::DT,
            Spot::MLB | Spot::OLB | Spot::SAM => P::LB,
            Spot::CB | Spot::NB => P::CB,
            Spot::FS | Spot::SS => P::S,
            Spot::K => P::K,
            Spot::P => P::P,
            Spot::LS => P::LS,
        }
    }

    #[inline]
    pub fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// The spots of a listed position.
pub fn spots_of(pos: Position) -> &'static [Spot] {
    use Position as P;
    match pos {
        P::QB => &[Spot::QB],
        P::RB => &[Spot::RB, Spot::FB],
        P::WR => &[Spot::WR],
        P::TE => &[Spot::TE],
        P::OT => &[Spot::LT, Spot::RT],
        P::IOL => &[Spot::G, Spot::C],
        P::EDGE => &[Spot::EDGE],
        P::DT => &[Spot::DT, Spot::NT],
        P::LB => &[Spot::MLB, Spot::OLB, Spot::SAM],
        P::CB => &[Spot::CB, Spot::NB],
        P::S => &[Spot::FS, Spot::SS],
        P::K => &[Spot::K],
        P::P => &[Spot::P],
        P::LS => &[Spot::LS],
    }
}

/// The position groups of 3.1: a player is listed only inside his own group
/// (OL takes tackles, guards and centers; DL ends and tackles; DB corners
/// and safeties).
pub fn group(pos: Position) -> u8 {
    use Position as P;
    match pos {
        P::QB => 0,
        P::RB => 1,
        P::WR => 2,
        P::TE => 3,
        P::OT | P::IOL => 4,
        P::EDGE | P::DT => 5,
        P::LB => 6,
        P::CB | P::S => 7,
        P::K => 8,
        P::P => 9,
        P::LS => 10,
    }
}

/// What a spot asks beyond its position's overall: the left tackle's feet
/// and bend against speed rushers, the right tackle's run game, the guard's
/// anchor and pulls, the center's calls and shotgun snap, the free safety's
/// range, the strong safety's run support, the nickel's quickness, the nose
/// tackle's size and anchor. The linebackers' jobs have no list: what they
/// ask is measured on the games (`Measured`).
fn lean(spot: Spot) -> &'static [(Attr, f64)] {
    match spot {
        Spot::RB => &[(BallCarrierVision, 0.3), (Elusiveness, 0.3), (Speed, 0.25), (Balance, 0.15)],
        Spot::LT => &[(PassBlocking, 0.4), (Agility, 0.2), (Flexibility, 0.15), (HandUse, 0.15), (Speed, 0.1)],
        Spot::RT => &[(RunBlocking, 0.4), (Strength, 0.25), (PassBlocking, 0.2), (Anchor, 0.15)],
        Spot::G => &[(RunBlocking, 0.35), (Strength, 0.3), (Anchor, 0.25), (BlockingInSpace, 0.1)],
        Spot::C => &[
            (FootballIq, 0.25),
            (Communication, 0.25),
            (ShotgunSnap, 0.2),
            (RunBlocking, 0.1),
            (PassBlocking, 0.1),
            (Agility, 0.1),
        ],
        Spot::DT => &[(Acceleration, 0.35), (FinesseRush, 0.2), (PowerRush, 0.15), (Agility, 0.15), (HandUse, 0.15)],
        Spot::NT => &[(Anchor, 0.4), (Strength, 0.35), (BlockShedding, 0.25)],
        Spot::CB => &[(Speed, 0.35), (ManCoverage, 0.35), (Press, 0.15), (Jumping, 0.15)],
        Spot::NB => &[
            (Agility, 0.35),
            (Acceleration, 0.25),
            (ManCoverage, 0.15),
            (Anticipation, 0.1),
            (Tackling, 0.1),
            (Blitzing, 0.05),
        ],
        Spot::FS => {
            &[(Speed, 0.35), (ZoneCoverage, 0.3), (PlayRecognition, 0.15), (BallTracking, 0.1), (Communication, 0.1)]
        }
        Spot::SS => &[(Tackling, 0.35), (PlayRecognition, 0.25), (Strength, 0.15), (Traffic, 0.15), (Physicality, 0.1)],
        _ => &[],
    }
}

/// How much a spot's lean moves the rating, per point of lean above his
/// group's other spot.
pub(crate) const LEAN: f64 = 0.35;

/// Rating points of Speed a pound of body costs at the same Speed rating:
/// the forty's weight term over its speed term (`body::forty`, 0.0033 /
/// 0.0124, Speed's 0.75 share), so the read below is his true speed.
pub(crate) const SPEED_PER_LB: f64 = 0.0033 / (0.0124 * 0.75);

/// A staff reads the body as one input when it names a job (corner C1,
/// safety A; Cain 2026-11-07: the coach picks, nothing forces it): his true
/// speed where the job asks for range (the outside corner, the free
/// safety), his size where it asks him to take on blocks and hit (the
/// strong safety, the slot corner who blitzes and tackles), height outside where the deep balls go. Each lean's Speed is
/// read as true speed about the job's typical weight. The sizes are
/// proposed, not confirmed; the real check is the AI's picks across a
/// league (`ab_check`, the job rows).
pub(crate) fn lean_value(spot: Spot, a: &Attributes, weight: f64, height: f64) -> f64 {
    let pivot = match spot {
        Spot::CB | Spot::NB => 195.0,
        Spot::FS | Spot::SS => 207.0,
        _ => weight,
    };
    let v: f64 = lean(spot)
        .iter()
        .map(|&(x, w)| w * if x == Speed { a.get(x) - SPEED_PER_LB * (weight - pivot) } else { a.get(x) })
        .sum();
    let size = |per_lb: f64| (50.0 + per_lb * (weight - pivot)).clamp(1.0, 99.0);
    match spot {
        // A nose tackle's size: 330 pounds counts like a 90.
        Spot::NT => 0.8 * v + 0.2 * ((weight - 240.0) / 1.0).clamp(20.0, 99.0),
        Spot::SS => 0.85 * v + 0.15 * size(2.5),
        Spot::NB => 0.9 * v + 0.1 * size(2.5),
        Spot::CB => 0.9 * v + 0.1 * (50.0 + 6.0 * (height - 71.0)).clamp(1.0, 99.0),
        _ => v,
    }
}

/// What the games pay a linebacker at each of his jobs (the Will's fixes,
/// item 3, 2026-12-27; `fit_check backers`, `docs/match-engine.md`, "Each
/// linebacker job's rating from the games"): the points a snap his side
/// saves for each point of each rating, inch and pound, with only the
/// linebackers changed, as shares of what a point on every rating saves.
/// So a job's rating is in the same points as his overall, and it says how
/// good he is on a snap he plays there. The file is made by the tool, never
/// by hand, and not by the nightly value tables: new ratings change who
/// plays, so a table the game reads at once would never come to rest.
/// The weights are proposed, not confirmed.
const SPOT_VALUES_CSV: &str = include_str!("../data/spot_values.csv");

/// A job's measured rating.
struct Measured {
    /// Each rating's share, adding up to 1.
    weights: Vec<(Attr, f64)>,
    /// Rating points an inch and a pound of body are worth there.
    per_inch: f64,
    per_lb: f64,
    /// Where the scale sits: the typical linebacker's rating at the job is
    /// his overall.
    base: f64,
    /// What a rating point at the job is worth over a game: a snap's worth
    /// times the snaps the job is on the field, the Mike's as 1.
    worth: f64,
}

impl Measured {
    fn rating(&self, a: &Attributes, weight: f64, height: f64) -> f64 {
        let skill: f64 = self.weights.iter().map(|&(x, w)| w * a.get(x)).sum();
        self.base + self.per_inch * height + self.per_lb * weight + skill
    }
}

/// The measured ratings of the linebackers' jobs (None at any other spot).
fn measured(spot: Spot) -> Option<&'static Measured> {
    static T: std::sync::OnceLock<Vec<Option<Measured>>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut out: Vec<Option<Measured>> = (0..SPOT_COUNT).map(|_| None).collect();
        for line in SPOT_VALUES_CSV.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split(',').map(str::trim).collect();
            let spot = Spot::ALL.into_iter().find(|s| s.name() == f[0]).expect("a spot of the game");
            let v: f64 = f[2].parse().expect("a number");
            let m = out[spot.index()].get_or_insert(Measured {
                weights: Vec::new(),
                per_inch: 0.0,
                per_lb: 0.0,
                base: 0.0,
                worth: 1.0,
            });
            match f[1] {
                "Height" => m.per_inch = v,
                "Weight" => m.per_lb = v,
                "base" => m.base = v,
                "worth" => m.worth = v,
                name => {
                    let x = Attr::ALL.into_iter().find(|x| format!("{x:?}") == name).expect("a rating of the game");
                    m.weights.push((x, v));
                }
            }
        }
        out
    })[spot.index()]
    .as_ref()
}

/// What a rating point at a job is worth against his position's other jobs
/// when a staff seats its starters: a 4-3's Sam comes off for the nickel
/// back and plays about a quarter of the snaps, so the best man never goes
/// there because he is a point better at it. 1 where nothing is measured.
pub fn job_worth(spot: Spot) -> f64 {
    measured(spot).map_or(1.0, |m| m.worth)
}

/// His rating at a spot, in the position's rating points.
pub fn spot_rating(spot: Spot, a: &Attributes, weight: f64, height: f64) -> f64 {
    match spot {
        // The fullback is a blocker who catches: half a tight end's game,
        // half lead blocking.
        Spot::FB => {
            let lead = 0.35 * a.get(BlockingInSpace)
                + 0.15 * a.get(RunBlocking)
                + 0.15 * a.get(Strength)
                + 0.1 * a.get(Anchor)
                + 0.05 * a.get(LegDrive)
                + 0.2 * a.get(Catching);
            0.5 * overall_for(Position::TE, a) + 0.5 * lead
        }
        Spot::MLB | Spot::OLB | Spot::SAM => measured(spot).map_or(0.0, |m| m.rating(a, weight, height)),
        _ => {
            let pos = spot.position();
            let base = overall_for(pos, a);
            let sibs: Vec<Spot> = spots_of(pos).iter().copied().filter(|&s| s != spot && s != Spot::FB).collect();
            if sibs.is_empty() || lean(spot).is_empty() {
                return base;
            }
            let other = sibs.iter().map(|&s| lean_value(s, a, weight, height)).sum::<f64>() / sibs.len() as f64;
            base + LEAN * (lean_value(spot, a, weight, height) - other) / 2.0
        }
    }
}

/// His rating at every spot, in `Spot::ALL` order: `spot_rating` at each,
/// with each position's overall and each spot's lean worked out once (world
/// speed lane). The same sums in the same order, so the same numbers; keep
/// it in step with `spot_rating`.
pub fn spot_ratings(a: &Attributes, weight: f64, height: f64) -> [f64; SPOT_COUNT] {
    let mut overall = [0.0; crate::positions::POSITION_COUNT];
    for pos in Position::ALL {
        overall[pos.index()] = overall_for(pos, a);
    }
    let lv = Spot::ALL.map(|s| lean_value(s, a, weight, height));
    Spot::ALL.map(|spot| match spot {
        // The fullback, as `spot_rating`.
        Spot::FB => {
            let lead = 0.35 * a.get(BlockingInSpace)
                + 0.15 * a.get(RunBlocking)
                + 0.15 * a.get(Strength)
                + 0.1 * a.get(Anchor)
                + 0.05 * a.get(LegDrive)
                + 0.2 * a.get(Catching);
            0.5 * overall[Position::TE.index()] + 0.5 * lead
        }
        Spot::MLB | Spot::OLB | Spot::SAM => spot_rating(spot, a, weight, height),
        _ => {
            let pos = spot.position();
            let base = overall[pos.index()];
            // His group's other spots, as `spot_rating` lists them (few
            // spots, so no list is built).
            let mut sibs = [spot; 3];
            let mut n = 0;
            for &s in spots_of(pos) {
                if s != spot && s != Spot::FB {
                    sibs[n] = s;
                    n += 1;
                }
            }
            if n == 0 || lean(spot).is_empty() {
                return base;
            }
            let other = sibs[..n].iter().map(|&s| lv[s.index()]).sum::<f64>() / n as f64;
            base + LEAN * (lv[spot.index()] - other) / 2.0
        }
    })
}

/// Rating points a man listed at `from` loses at a spot he has never been
/// listed at (3.3): footwork from the other side, and at center the snap
/// and the line calls, at middle linebacker the defensive calls. Interior
/// tackles move between the nose and the three-technique freely, safeties
/// nearly so (proposed, not confirmed).
pub fn fill_in(spot: Spot, from: Spot) -> f64 {
    match (spot, from) {
        (Spot::DT, Spot::NT) | (Spot::NT, Spot::DT) => 0.0,
        (Spot::FS, Spot::SS) | (Spot::SS, Spot::FS) => 1.5,
        // The Sam and the Will share the outside backer's reads; the Sam
        // takes on the tight end and the edge (proposed, not confirmed).
        (Spot::SAM, Spot::OLB) | (Spot::OLB, Spot::SAM) => 1.5,
        (Spot::C, _) => 6.0,
        (Spot::MLB, _) => 4.0,
        (Spot::QB | Spot::K | Spot::P | Spot::LS, _) => 8.0,
        _ => 3.0,
    }
}

/// A backup `y` takes a starter's place in a depth order whose first
/// `slots` entries name spots (`board_jobs`): the spot of `s0` when he
/// holds one, else of `last` (the starter who would have sat), else the
/// last named spot. Nobody else moves, and the man he replaces becomes the
/// first backup. With no named spots, or fewer men than spots, he goes to
/// the top. An order where he already holds a spot comes back as it was.
pub fn start_at(mut order: Vec<u32>, slots: usize, y: u32, s0: u32, last: Option<u32>) -> Vec<u32> {
    if order.iter().take(slots).any(|&i| i == y) {
        return order;
    }
    order.retain(|&i| i != y);
    if slots == 0 || order.len() < slots {
        order.insert(0, y);
        return order;
    }
    let held = |id: u32| order.iter().take(slots).position(|&i| i == id);
    let k = held(s0).or_else(|| last.and_then(held)).unwrap_or(slots - 1);
    let out = std::mem::replace(&mut order[k], y);
    order.insert(slots, out);
    order
}

/// The spots a man listed at `pos` from another position would play: its
/// base spots, where its starters line up and its backups come on. At
/// corner only the outside spot: the nickel comes on with a package, and
/// the package picks a corner or a safety his staff taught it, whoever
/// plays it better that snap (`game/flow.rs`, `lineup`). A fullback is
/// listed among the backs only when he is one.
pub fn base_spots(pos: Position) -> &'static [Spot] {
    match pos {
        Position::CB => &[Spot::CB],
        Position::RB => &[Spot::RB],
        p => spots_of(p),
    }
}

/// The spots a staff lists its starters at, by position, best player first.
pub fn starter_spots(pos: Position) -> &'static [Spot] {
    use Position as P;
    match pos {
        P::OT => &[Spot::LT, Spot::RT],
        P::IOL => &[Spot::C, Spot::G, Spot::G],
        P::DT => &[Spot::DT, Spot::NT],
        P::LB => &[Spot::MLB, Spot::SAM, Spot::OLB],
        P::CB => &[Spot::CB, Spot::CB, Spot::NB],
        P::S => &[Spot::FS, Spot::SS],
        _ => &[],
    }
}

/// The jobs your base board names, by depth order (section 8's Defense
/// board: SAM, MIKE, WILL; the two corners, then the third corner as the
/// nickel; FS, SS). Your order names the job; the engine keeps it
/// (linebacker L1, 2026-11-07). The line too (playtest bug 12,
/// 2026-11-13): the Offense board's LT, RT and LG, C, RG, so the man you
/// put at left tackle plays left tackle (`game/flow.rs`, `line_slots`).
pub fn board_jobs(pos: Position) -> &'static [Spot] {
    use Position as P;
    match pos {
        P::OT => &[Spot::LT, Spot::RT],
        P::IOL => &[Spot::G, Spot::C, Spot::G],
        P::LB => &[Spot::SAM, Spot::MLB, Spot::OLB],
        P::CB => &[Spot::CB, Spot::CB, Spot::NB],
        P::S => &[Spot::FS, Spot::SS],
        _ => &[],
    }
}

/// The positions whose men are named to a job on defense and kept there
/// on game day (L1, C1): linebackers, corners, safeties. Every staff names
/// them, yours from your order. The line is named only by your order.
pub fn named_jobs(pos: Position) -> bool {
    matches!(pos, Position::LB | Position::CB | Position::S)
}

/// The spot whose demands a man at `spot` faces: with a left-handed
/// quarterback the right tackle guards the blind side, so he is rated as a
/// left tackle and the left tackle as a right tackle.
pub fn blind_side(spot: Spot, lefty: bool) -> Spot {
    match spot {
        Spot::LT if lefty => Spot::RT,
        Spot::RT if lefty => Spot::LT,
        s => s,
    }
}

/// A staff sets its spots (each spring, and for a new roster): the starters
/// at each position go to the spots that suit them best together, a spot
/// counted by what it is worth over a game (`job_worth`), every backup to his own best spot. Returns each player's spot, in order; the
/// caller lists him there (`set_spot`), and a spot once listed stays
/// familiar.
pub fn choose_spots(players: &[&Player]) -> Vec<Spot> {
    choose_spots_by(players, &|i| players[i].overall())
}

/// [`choose_spots`] for a staff that goes by its own word on each man
/// (`seen`, by his place in `players`), not his rating: an NFL club's in an
/// open career.
pub fn choose_spots_by(players: &[&Player], seen: &dyn Fn(usize) -> f64) -> Vec<Spot> {
    let mut out: Vec<Spot> = players.iter().map(|p| p.spot).collect();
    // A left-handed starter's blind side is his right: the best pass
    // protector plays right tackle (Tua's Dolphins, Young's 49ers).
    let lefty = players
        .iter()
        .filter(|p| p.position == Position::QB)
        .max_by(|a, b| a.overall().same_cmp(&b.overall()))
        .is_some_and(|q| q.body.left_handed);
    let r = |p: &Player, s: Spot| spot_rating(blind_side(s, lefty), &p.attributes, p.body.weight, p.body.height);
    for pos in Position::ALL {
        let mut idx: Vec<usize> = (0..players.len()).filter(|&i| players[i].position == pos).collect();
        if idx.is_empty() {
            continue;
        }
        idx.sort_by(|&a, &b| seen(b).same_cmp(&seen(a)));
        let spots = starter_spots(pos);
        let k = spots.len().min(idx.len());
        let mut done = 0;
        if k > 1 {
            let order = best_order(&idx[..k], spots, &|i, s| job_worth(s) * r(players[i], s));
            for (j, i) in order.into_iter().enumerate() {
                if let Some(i) = i {
                    out[i] = spots[j];
                }
            }
            done = k;
        }
        for &i in &idx[done..] {
            // A fullback is a fullback only when he's clearly one.
            let v = |s: Spot| r(players[i], s) - if s == Spot::FB { 5.0 } else { 0.0 };
            out[i] = spots_of(pos).iter().copied().max_by(|&a, &b| v(a).same_cmp(&v(b))).unwrap_or(spots_of(pos)[0]);
        }
    }
    out
}

/// List him at a spot; the spot stays familiar.
pub fn set_spot(p: &mut Player, s: Spot) {
    p.spot = s;
    p.spots_played |= s.bit();
}

/// The safeties a staff teaches the nickel as well as their own spot when
/// it sets its spots (realism audit item 3, who makes the tackle): the
/// third and fourth by overall, the men its five- and six-back packages
/// bring on when one fits the job better than a corner (`game/flow.rs`,
/// `lineup`). Their places in `players`.
pub fn sub_safeties(players: &[&Player]) -> Vec<usize> {
    sub_safeties_by(players, &|i| players[i].overall())
}

/// [`sub_safeties`] by the staff's own word on each man (`choose_spots_by`).
pub fn sub_safeties_by(players: &[&Player], seen: &dyn Fn(usize) -> f64) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..players.len()).filter(|&i| players[i].position == Position::S).collect();
    idx.sort_by(|&a, &b| seen(b).same_cmp(&seen(a)));
    idx.into_iter().skip(2).take(2).collect()
}

/// The best way to put `list` at `spots` (at most one man a spot): for
/// each spot, in order, the man who plays it. Every arrangement is tried
/// (at most 5 men); ties keep the given order.
pub fn best_order(list: &[usize], spots: &[Spot], value: &dyn Fn(usize, Spot) -> f64) -> Vec<Option<usize>> {
    struct Search<'a> {
        list: &'a [usize],
        spots: &'a [Spot],
        value: &'a dyn Fn(usize, Spot) -> f64,
        out: Vec<Option<usize>>,
        best: (f64, Vec<Option<usize>>),
    }
    impl Search<'_> {
        fn go(&mut self, j: usize, total: f64) {
            if j == self.list.len().min(self.spots.len()) {
                if total > self.best.0 {
                    self.best = (total, self.out.clone());
                }
                return;
            }
            for k in 0..self.spots.len() {
                if self.out[k].is_none() {
                    let v = (self.value)(self.list[j], self.spots[k]);
                    self.out[k] = Some(self.list[j]);
                    self.go(j + 1, total + v);
                    self.out[k] = None;
                }
            }
        }
    }
    let m = spots.len();
    let mut s = Search { list, spots, value, out: vec![None; m], best: (f64::MIN, vec![None; m]) };
    s.go(0, 0.0);
    s.best.1
}
