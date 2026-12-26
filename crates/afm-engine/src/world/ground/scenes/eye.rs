//! What your eye catches in person (the developer's loop, lane DL2,
//! `docs/design/developer-loop.md`, "DL2: you notice what's there").
//!
//! Each place on Ground shows its own things:
//!
//! - the weight room: strength, lower body, work ethic, how the others
//!   follow him;
//! - practice: motor, blocking, hands, toughness, taking coaching;
//! - your camp's stations: agility, footwork, hands;
//! - the one-on-one pit: hand use, press, release, routes;
//! - coaching a group yourself: how fast he fixes a coaching point (his
//!   learning aptitude) and his knack for his group's technique, or in an
//!   open career, where neither exists, how he takes coaching and works;
//! - your man's night call: what that man rates highest of what his day
//!   showed him.
//!
//! **Which one:** the thing where the kid stands out most against his
//! class at his position, among those the place shows (`pick`). A body or
//! technique rating is read against the high school kids of his class and
//! position this year (`Marks`), a trait on its own 1-20 scale (sd 3.5),
//! aptitude and a knack as the z they are drawn as. Nothing shows when
//! nothing about him stands out (`STANDS_OUT`).
//!
//! **Whether you catch it:** the built notice roll (`super::notice`) with
//! that thing's subtlety, so a mental trait is harder to catch than a body
//! one (`Seen::subtle`: the film room's own for a rating).
//!
//! **Coaching a group** reads his aptitude and his knack through your eye:
//! his z plus a miss of 1.5 − 0.05 × eye (0.5 to 1.5), the miss a staff's
//! first read of a knack has (`progression::project_clue`); a slow learner
//! or a kid with no feel for it shows too (`GROUP_READ`).
//!
//! **The line:** each thing its own lines in the line bank
//! (`data/lines/ground.txt`, `ground.eye.*`), never one fixed sentence.
//! What you caught is kept (`Noticed`, on `Ground.noticed`) for the lead
//! card; a rating you caught is a catch in your file too
//! (`film::there::caught`).
//!
//! Every size here is the build's pick, proposed, not confirmed.

use std::collections::HashMap;

use crate::attributes::Attr;
use crate::calendar::Date;
use crate::positions::Position;
use crate::progression::Kind as KnackKind;
use crate::rng::clamp;
use crate::world::folk::scene::{self as fscene, Scene};
use crate::world::folk::voice::{Facts, Speaker};
use crate::world::season::key_normal;
use crate::world::{Stage, World};

/// A place on Ground your eye works in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Place {
    WeightRoom,
    Practice,
    Stations,
    OneOnOnes,
    Group,
    NightCall,
}

impl Place {
    /// What the place can show.
    pub fn shows(self) -> &'static [Seen] {
        use Seen::*;
        match self {
            Place::WeightRoom => &[Strength, LowerBody, WorkEthic, Following],
            Place::Practice => &[Motor, Blocking, Hands, Toughness, TakesCoaching],
            Place::Stations => &[Agility, Footwork, Hands],
            Place::OneOnOnes => &[HandUse, Press, Release, Routes],
            Place::Group => &[Learns, Knack],
            // A road day's: the weight room, and practice when it's on
            // (`night_shows`).
            Place::NightCall => &[Strength, LowerBody, WorkEthic, Following],
        }
    }

    /// The body ratings your own eye takes in on a kid it caught here, as a
    /// look in person (`film::there::watch`, rolled per rating): the weight
    /// room his strength, the stations his movement.
    pub fn watched(self) -> &'static [Attr] {
        match self {
            Place::WeightRoom => &[Attr::Strength, Attr::LowerBody],
            Place::Stations => &[Attr::Agility, Attr::Acceleration, Attr::Speed],
            _ => &[],
        }
    }

    /// "in the weight room", for the lead card.
    pub fn words(self) -> &'static str {
        match self {
            Place::WeightRoom => "in the weight room",
            Place::Practice => "at practice",
            Place::Stations => "at your camp's stations",
            Place::OneOnOnes => "in the one-on-one pit",
            Place::Group => "coaching his group at your camp",
            Place::NightCall => "on the road",
        }
    }
}

/// A thing your eye can catch about a kid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Seen {
    Strength,
    LowerBody,
    WorkEthic,
    Following,
    Motor,
    Blocking,
    Hands,
    Toughness,
    TakesCoaching,
    Agility,
    Footwork,
    HandUse,
    Press,
    Release,
    Routes,
    /// How fast he fixes a coaching point: his learning aptitude.
    Learns,
    /// His knack for his group's technique (`knack_kind`).
    Knack,
}

impl Seen {
    pub const ALL: [Seen; 17] = [
        Seen::Strength,
        Seen::LowerBody,
        Seen::WorkEthic,
        Seen::Following,
        Seen::Motor,
        Seen::Blocking,
        Seen::Hands,
        Seen::Toughness,
        Seen::TakesCoaching,
        Seen::Agility,
        Seen::Footwork,
        Seen::HandUse,
        Seen::Press,
        Seen::Release,
        Seen::Routes,
        Seen::Learns,
        Seen::Knack,
    ];

    /// The rating it is, when it is one.
    pub fn attr(self) -> Option<Attr> {
        Some(match self {
            Seen::Strength => Attr::Strength,
            Seen::LowerBody => Attr::LowerBody,
            Seen::Motor => Attr::Motor,
            Seen::Blocking => Attr::RunBlocking,
            Seen::Hands => Attr::Catching,
            Seen::Toughness => Attr::Toughness,
            Seen::Agility => Attr::Agility,
            Seen::Footwork => Attr::Footwork,
            Seen::HandUse => Attr::HandUse,
            Seen::Press => Attr::Press,
            Seen::Release => Attr::Release,
            Seen::Routes => Attr::RouteRunning,
            Seen::WorkEthic | Seen::Following | Seen::TakesCoaching | Seen::Learns | Seen::Knack => return None,
        })
    }

    /// Its part of the bank: `ground.eye.<key>`.
    pub fn key(self) -> &'static str {
        match self {
            Seen::Strength => "strength",
            Seen::LowerBody => "lower_body",
            Seen::WorkEthic => "work_ethic",
            Seen::Following => "following",
            Seen::Motor => "motor",
            Seen::Blocking => "blocking",
            Seen::Hands => "hands",
            Seen::Toughness => "toughness",
            Seen::TakesCoaching => "coaching",
            Seen::Agility => "agility",
            Seen::Footwork => "footwork",
            Seen::HandUse => "hand_use",
            Seen::Press => "press",
            Seen::Release => "release",
            Seen::Routes => "routes",
            Seen::Learns => "learns",
            Seen::Knack => "knack",
        }
    }

    /// In a few words, for the lead card.
    pub fn words(self) -> &'static str {
        match self {
            Seen::Strength => "strength",
            Seen::LowerBody => "lower body",
            Seen::WorkEthic => "work ethic",
            Seen::Following => "the others follow him",
            Seen::Motor => "motor",
            Seen::Blocking => "blocking",
            Seen::Hands => "hands",
            Seen::Toughness => "toughness",
            Seen::TakesCoaching => "takes coaching",
            Seen::Agility => "agility",
            Seen::Footwork => "footwork",
            Seen::HandUse => "hand use",
            Seen::Press => "press",
            Seen::Release => "release",
            Seen::Routes => "routes",
            Seen::Learns => "how fast he learns",
            Seen::Knack => "a feel for the technique",
        }
    }

    /// How hard it is to see, 0-1: a rating's is the film room's own
    /// (`film::words::subtle`); work ethic and how the others follow him
    /// show over an hour (0.45); taking coaching, how fast he learns and a
    /// knack only in what he does with a point (0.7).
    pub fn subtle(self) -> f64 {
        match self.attr() {
            Some(a) => crate::world::scouting::film::words::subtle(a),
            None => match self {
                Seen::WorkEthic | Seen::Following => 0.45,
                _ => 0.7,
            },
        }
    }

    /// Whether it means anything at his position.
    pub fn applies(self, pos: Position) -> bool {
        use Position::*;
        let specialist = matches!(pos, K | P | LS);
        match self {
            Seen::Blocking => matches!(pos, RB | WR | TE | OT | IOL),
            Seen::Hands | Seen::Routes => matches!(pos, RB | WR | TE),
            Seen::Footwork => matches!(pos, QB | OT | IOL | LB | CB | S),
            Seen::HandUse => matches!(pos, TE | OT | IOL | EDGE | DT),
            Seen::Press => matches!(pos, CB | S),
            Seen::Release => matches!(pos, WR | TE),
            Seen::Motor => !specialist && pos != QB,
            Seen::Toughness | Seen::Knack => !specialist,
            _ => true,
        }
    }
}

/// The technique kind a position's knack is read on when you coach his
/// group (`progression::Kind`).
pub fn knack_kind(pos: Position) -> Option<KnackKind> {
    use Position::*;
    Some(match pos {
        QB => KnackKind::Passing,
        RB | WR | TE => KnackKind::Routes,
        OT | IOL => KnackKind::Blocking,
        EDGE | DT => KnackKind::Rushing,
        LB => KnackKind::Tackling,
        CB | S => KnackKind::Coverage,
        K | P | LS => return None,
    })
}

/// A kid stands out when his best thing a place shows is this far above
/// his class at his position (about his class's top fifth).
pub const STANDS_OUT: f64 = 0.85;

/// Coaching a group: your read of his aptitude or knack shows when it is
/// this far from the middle either way.
pub const GROUP_READ: f64 = 1.0;

/// The miss on one look at a hidden read, by the eye (1-20): 1.5 − 0.05 ×
/// eye, 0.5 to 1.5 (`progression::project_clue` after its first weeks).
pub fn read_miss(eye: f64) -> f64 {
    clamp(1.5 - 0.05 * eye, 0.5, 1.5)
}

/// The ratings read against his class (`Marks`).
const MARKED: [Attr; 12] = [
    Attr::Strength,
    Attr::LowerBody,
    Attr::Motor,
    Attr::RunBlocking,
    Attr::Catching,
    Attr::Toughness,
    Attr::Agility,
    Attr::Footwork,
    Attr::HandUse,
    Attr::Press,
    Attr::Release,
    Attr::RouteRunning,
];

/// Each marked rating's mean and spread among the high school kids of a
/// class at a position, for the day (not saved).
#[derive(Clone, Debug, Default)]
pub(crate) struct Marks {
    day: Option<Date>,
    by: HashMap<(i32, u8, u8), (f32, f32)>,
}

fn marks(w: &mut World) -> &Marks {
    let d = w.today;
    if w.ground.marks.day != Some(d) {
        let mut sums: HashMap<(i32, u8, u8), (f64, f64, f64)> = HashMap::new();
        for q in &w.people {
            if !matches!(q.stage, Stage::HighSchool | Stage::PrepSchool) {
                continue;
            }
            let pos = q.player.position as u8;
            for a in MARKED {
                let v = q.player.attributes.get(a);
                let x = sums.entry((q.class_of, pos, a.index() as u8)).or_default();
                x.0 += 1.0;
                x.1 += v;
                x.2 += v * v;
            }
        }
        let by = sums
            .into_iter()
            .filter(|(_, x)| x.0 >= 5.0)
            .map(|(k, (n, s, ss))| {
                let m = s / n;
                (k, (m as f32, ((ss / n - m * m).max(0.0)).sqrt() as f32))
            })
            .collect();
        w.ground.marks = Marks { day: Some(d), by };
    }
    &w.ground.marks
}

/// Where a kid stands on one thing against his class at his position (a z).
pub(crate) fn z(w: &mut World, i: usize, s: Seen) -> Option<f64> {
    let (pos, class_of) = (w.people.get(i)?.player.position, w.people[i].class_of);
    if !s.applies(pos) {
        return None;
    }
    if let Some(a) = s.attr() {
        let v = w.people[i].player.attributes.get(a);
        let &(m, sd) = marks(w).by.get(&(class_of, pos as u8, a.index() as u8))?;
        return (sd > 0.5).then_some((v - m as f64) / sd as f64);
    }
    let p = &w.people[i].player;
    let trait_z = |v: f64| (v - 10.0) / 3.5;
    Some(match s {
        Seen::WorkEthic => trait_z(p.personality.work_ethic),
        Seen::TakesCoaching => trait_z(p.personality.coachability),
        Seen::Following => trait_z(p.personality.traits.leadership as f64),
        Seen::Learns => {
            if p.personality.traits.aptitude == 0 {
                return None;
            }
            p.personality.traits.aptitude_z()
        }
        Seen::Knack => {
            if !p.prog.drawn {
                return None;
            }
            crate::progression::knack(p, knack_kind(pos)?)
        }
        _ => return None,
    })
}

/// What one look caught.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Catch {
    pub seen: Seen,
    /// Where he truly stands on it (a z against his class).
    pub z: f64,
    /// The eye's read of it (a z).
    pub read: f64,
}

/// The thing a place shows where he stands out most, and his z on it.
pub(crate) fn pick(w: &mut World, i: usize, shows: &[Seen]) -> Option<(Seen, f64)> {
    let mut best: Option<(Seen, f64)> = None;
    for &s in shows {
        if let Some(v) = z(w, i, s)
            && best.is_none_or(|b| v > b.1)
        {
            best = Some((s, v));
        }
    }
    best
}

/// What a night call's man saw on his road day: the weight room, and
/// practice when high schools practice (April, May and the fall).
pub(crate) fn night_shows(w: &World) -> Vec<Seen> {
    let mut v = Place::WeightRoom.shows().to_vec();
    if matches!(w.today.parts().1, 4 | 5 | 8..=11) {
        v.extend_from_slice(Place::Practice.shows());
    }
    v
}

/// One look at a kid at a place, on an eye (1-20) and a tiredness:
/// which thing stands out, and whether the eye catches it. Keyed by
/// `parts`, so a scene rolls the same.
pub(crate) fn look(w: &mut World, i: usize, place: Place, eye: f64, tired: f64, parts: &[u64]) -> Option<Catch> {
    let id = w.people.get(i)?.player.id as u64;
    let miss = read_miss(eye);
    let noise = |k: usize| miss * key_normal(super::super::key(parts) ^ 0xE7E5, id ^ (k as u64) << 40);
    let open = w.open_development();
    let shows: Vec<Seen> = match place {
        Place::NightCall => night_shows(w),
        // Nobody learns faster by nature in an open career, so his group
        // shows how he behaves: whether he does what he's told and how he
        // works, which moves his own hours (`training/hours.rs`).
        Place::Group if open => vec![Seen::TakesCoaching, Seen::WorkEthic],
        _ => place.shows().to_vec(),
    };
    let c = match place {
        // Coaching his group: both reads through your eye, the one furthest
        // from the middle, high or low.
        Place::Group => {
            let mut best: Option<Catch> = None;
            for (k, &s) in shows.iter().enumerate() {
                let Some(z) = z(w, i, s) else { continue };
                let read = z + noise(k);
                let far = |r: f64| if open { r } else { r.abs() };
                if best.is_none_or(|b| far(read) > far(b.read)) {
                    best = Some(Catch { seen: s, z, read });
                }
            }
            best.filter(|c| c.read >= GROUP_READ || !open && c.read <= -GROUP_READ)?
        }
        // Your man names what he rates highest: his own read of each.
        Place::NightCall => {
            let mut best: Option<Catch> = None;
            for (k, &s) in shows.iter().enumerate() {
                let Some(z) = z(w, i, s) else { continue };
                let read = z + noise(k);
                if best.is_none_or(|b| read > b.read) {
                    best = Some(Catch { seen: s, z, read });
                }
            }
            best.filter(|c| c.read >= STANDS_OUT)?
        }
        _ => {
            let (s, z) = pick(w, i, &shows)?;
            if z < STANDS_OUT {
                return None;
            }
            Catch { seen: s, z, read: z + noise(Seen::ALL.iter().position(|&x| x == s).unwrap_or(0)) }
        }
    };
    super::notice(w, eye, c.seen.subtle(), tired, parts).then_some(c)
}

/// The bank part for a catch: `ground.eye.<thing>`, or its `_low` part for
/// a slow learner or no feel for it.
pub fn part(c: &Catch) -> String {
    if c.read < 0.0 { format!("ground.eye.{}_low", c.seen.key()) } else { format!("ground.eye.{}", c.seen.key()) }
}

/// The line for a catch, from the bank in the speaker's voice: `name` as
/// the line should call him.
pub(crate) fn say(w: &mut World, s: &Scene, i: usize, c: &Catch, name: &str, who: &Speaker) -> String {
    let pos = w.people[i].player.position;
    let what = knack_kind(pos).map_or("the technique", |k| k.name());
    let class = crate::world::ground::leads::class_name(w, w.people[i].class_of);
    let f = Facts::new().with("name", name).with("what", what).with("class", class);
    let fallback = format!("{name}: {}.", if c.read < 0.0 { "slow to pick it up" } else { c.seen.words() });
    let k = w.people[i].player.id as u64 ^ (c.seen as u64) << 32;
    fscene::bank_line(w, s, k, &part(c), who, &f, &fallback)
}

/// What your eye (or your man's) caught about a kid, kept for his lead
/// card, newest last.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Noticed {
    pub kid: u32,
    pub date: Date,
    pub place: Place,
    pub seen: Seen,
    /// Your man when it was his eye (None: yours).
    pub by: Option<u32>,
    /// The eye's read of it (a z against his class): the lead card says it
    /// in words, never the number.
    pub read: f32,
    pub line: String,
}

/// Noticed things kept.
pub const KEEP: usize = 400;

/// Keeps a catch; a rating your own eye caught is a catch in your file
/// too, the way a practice in person is (`film::there::caught`).
pub(crate) fn keep(w: &mut World, i: usize, place: Place, c: &Catch, by: Option<u32>, line: &str) {
    let id = w.people[i].player.id;
    let d = w.today;
    if by.is_none()
        && let Some(a) = c.seen.attr()
    {
        crate::world::scouting::film::there::caught(w, id, a, 0xD12E ^ place as u64);
    }
    let v = &mut w.ground.noticed;
    v.retain(|n| !(n.kid == id && n.place == place && n.seen == c.seen && n.date == d));
    v.push(Noticed { kid: id, date: d, place, seen: c.seen, by, read: c.read as f32, line: line.to_string() });
    if v.len() > KEEP {
        v.remove(0);
    }
}

/// What was noticed about a kid, newest first.
pub fn of(w: &World, kid: u32) -> Vec<&Noticed> {
    let mut v: Vec<&Noticed> = w.ground.noticed.iter().filter(|n| n.kid == kid).collect();
    v.reverse();
    v
}

/// A read in words for the lead card: "stands out", "well above his class",
/// or for a group read "learns fast", "slow to pick it up".
pub fn read_words(n: &Noticed) -> &'static str {
    match (n.seen, n.read) {
        (Seen::Learns, r) if r < 0.0 => "slow to pick a point up",
        (Seen::Learns, r) if r >= 1.8 => "fixes a point on the next rep",
        (Seen::Learns, _) => "learns fast",
        (Seen::Knack, r) if r < 0.0 => "no feel for it yet",
        (Seen::Knack, r) if r >= 1.8 => "a natural at it",
        (Seen::Knack, _) => "a feel for it",
        (_, r) if r >= 1.8 => "the best of his class you've seen",
        _ => "stands out in his class",
    }
}

/// Who looks in a `scan`: the coach (credited with a lead he finds) and
/// whether it is your own eye (else his, kept as his).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Looker {
    pub man: Option<u32>,
    pub yours: bool,
    pub eye: f64,
    pub tired: f64,
}

/// One pass of an eye over kids at a place: up to `max` catches, each
/// kept; a kid nobody of yours has becomes a lead found in person when
/// `leads` names where ("in the weight room"). Returns (kid id, line, new
/// lead).
#[allow(clippy::too_many_arguments)]
pub(crate) fn scan(
    w: &mut World,
    s: &Scene,
    place: Place,
    kids: &[usize],
    by: Looker,
    leads: Option<&str>,
    salt: u64,
    max: usize,
) -> Vec<(u32, String, bool)> {
    let d = w.today;
    let you = Speaker::you(w);
    let mut out = Vec::new();
    for &i in kids {
        let id = w.people[i].player.id;
        let Some(c) = look(w, i, place, by.eye, by.tired, &[salt, id as u64, d.0 as u64]) else { continue };
        let name = w.people[i].name.clone();
        let line = say(w, s, i, &c, &name, &you);
        keep(w, i, place, &c, if by.yours { None } else { by.man }, &line);
        if by.yours && !place.watched().is_empty() {
            crate::world::scouting::film::there::watch(w, id, place.watched(), salt ^ 0x1);
        }
        let new = match leads {
            Some(at) => crate::world::ground::leads::seen(
                w,
                by.man,
                id,
                d,
                format!("{} {at}: {line}", if by.yours { "You saw him yourself" } else { "Your man saw him" }),
            ),
            None => false,
        };
        out.push((id, line, new));
        if out.len() >= max {
            break;
        }
    }
    out
}
