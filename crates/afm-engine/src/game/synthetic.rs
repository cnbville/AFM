//! Synthetic teams for tools and the development checks (topic 10): a
//! roster at a level's typical strength, built from the same player model.

use super::roster::*;
use crate::attributes::{ATTRIBUTE_COUNT, Attr, MIN_RATING, RATING_BOUND};
use crate::craft::CRAFT_COUNT;
use crate::player::{Level, ProspectOptions, generate_prospect, talent_from_z};
use crate::positions::{POSITION_COUNT, Position, overall_for};
use crate::rng::{Rng, clamp};

/// Typical overall of a starter and of a backup at each level, from the
/// player model's own calibration (`calibrate`: NFL seasons average about
/// 76; high school seniors about 32, the best few hundred about 50).
pub fn level_strength(level: Level) -> (f64, f64) {
    match level {
        Level::NFL => (77.0, 69.0),
        Level::FBS => (63.0, 54.0),
        Level::FCS => (55.0, 47.0),
        Level::HS => (42.0, 33.0),
        _ => (50.0, 42.0),
    }
}

/// Where the world's NFL starters sit against `level_strength` by position:
/// trial 8's depth charts in its last year (2045, the 67 attributes), each
/// position's starters' average over FBS starters' (trial 8 finding 6; it
/// was trial 7's 2025 charts moved by the class checks, with the offensive
/// line well above the world's). The engine is tuned on rosters like the
/// world's (trial 7 finding 1). Proposed, not confirmed.
fn nfl_offset(pos: Position) -> f64 {
    match pos {
        Position::QB => 6.9,
        Position::RB => 3.1,
        Position::WR => 3.2,
        Position::TE => 2.7,
        Position::OT => 5.3,
        Position::IOL => 2.9,
        Position::EDGE => 3.8,
        Position::DT => 1.9,
        Position::LB => 3.2,
        Position::CB => 3.6,
        Position::S => 2.9,
        Position::K => 5.1,
        Position::P => 0.8,
        Position::LS => 0.0,
    }
}

/// The talent draw (z) that gives a player this overall ceiling.
pub fn z_for(talent: f64) -> f64 {
    let (mut lo, mut hi) = (-4.0, 6.0);
    for _ in 0..50 {
        let m = 0.5 * (lo + hi);
        if talent_from_z(m) < talent { lo = m } else { hi = m }
    }
    0.5 * (lo + hi)
}

/// How many of each position a roster carries. Above high school a team
/// dresses a long snapper (fix list 1.7); a high school team snaps with a
/// player from another position.
pub fn roster_counts(level: Level) -> [(Position, usize); POSITION_COUNT] {
    let big = level != Level::HS;
    [
        (Position::QB, if big { 3 } else { 2 }),
        (Position::RB, if big { 4 } else { 3 }),
        (Position::WR, if big { 6 } else { 4 }),
        (Position::TE, if big { 3 } else { 2 }),
        (Position::OT, if big { 4 } else { 3 }),
        (Position::IOL, if big { 5 } else { 4 }),
        (Position::EDGE, if big { 4 } else { 3 }),
        (Position::DT, if big { 4 } else { 3 }),
        (Position::LB, if big { 5 } else { 3 }),
        (Position::CB, if big { 5 } else { 3 }),
        (Position::S, if big { 4 } else { 2 }),
        (Position::K, 1),
        (Position::P, 1),
        (Position::LS, if big { 1 } else { 0 }),
    ]
}

/// A synthetic team. `quality` shifts every player's rating (a good team +3,
/// a bad one -3).
pub fn synthetic_team(name: &str, level: Level, quality: f64, scheme: OffScheme, seed: u32) -> GameTeam {
    synthetic_team_people(name, level, quality, scheme, seed).0
}

/// A synthetic team with its players as people (trial tooling: a check that
/// changes a body needs his whole body, not only what the game reads). The
/// team is the same as `synthetic_team`'s.
pub fn synthetic_team_people(
    name: &str,
    level: Level,
    quality: f64,
    scheme: OffScheme,
    seed: u32,
) -> (GameTeam, Vec<crate::player::Player>) {
    let mut rng = Rng::new(seed);
    // The long snapper draws from his own stream, so the rest of the team
    // is the same as before he was added.
    let mut ls_rng = Rng::new(seed ^ 0x4C53_0000);
    let (starter, backup) = level_strength(level);
    let mut raw = Vec::new();
    let mut id = seed.wrapping_mul(1000) & 0x7FFF_FFFF;
    for (pos, n) in roster_counts(level) {
        let starters = starters(pos);
        for k in 0..n {
            let r = if pos == Position::LS { &mut ls_rng } else { &mut rng };
            let shift = if level == Level::NFL { nfl_offset(pos) } else { 0.0 };
            let base = shift + if k < starters { starter } else { backup - 2.0 * (k - starters) as f64 };
            let target = clamp(base + quality + r.normal(0.0, 4.5), 20.0, 97.0);
            id += 1;
            let mut p = generate_prospect(
                r,
                ProspectOptions { id: Some(id), position: Some(pos), age: Some(14), talent_z: Some(z_for(target)) },
            );
            // Grown into his body and skills for the level.
            let age = match level {
                Level::HS => 16 + (k % 2) as u32,
                Level::NFL => 24 + (k % 6) as u32,
                _ => 19 + (k % 4) as u32,
            };
            p.age = age;
            // His flaws and tools grown through those years too (individual
            // practice), not a raw 14-year-old's.
            p.craft = Default::default();
            crate::craft::ensure(&mut p);
            let share = match level {
                Level::HS => 0.86,
                Level::NFL => 1.0,
                _ => 0.95,
            };
            for a in Attr::ALL {
                p.attributes.set(a, clamp(p.ceilings.get(a) * share, MIN_RATING, RATING_BOUND));
            }
            // A snapper is as good as his snap: set it so his rating fits the level.
            if pos == Position::LS {
                let w = crate::positions::weight(Position::LS, Attr::LongSnapping);
                let rest = overall_for(Position::LS, &p.attributes) - w * p.attributes.get(Attr::LongSnapping);
                p.attributes.set(Attr::LongSnapping, clamp((target - rest) / w, MIN_RATING, RATING_BOUND));
            }
            // Habits at the level's spread (tendencies topic 3.2).
            p.tend = crate::tendencies::Tendencies::at_level(
                id,
                level,
                &p.ceilings,
                p.body.weight,
                p.body.height,
                &p.personality,
            );
            let exp = match level {
                Level::NFL => 2.0 + (k % 6) as f64,
                _ => 1.0 + (k % 3) as f64,
            };
            let know = match level {
                Level::NFL => 0.92,
                Level::HS => 0.8,
                _ => 0.86,
            };
            raw.push((p, know, exp));
        }
    }
    // The staff sets its spots (fix list topic 3).
    finish_team(name, level, raw, &mut rng, seed, scheme)
}

/// Depth spots, game players and a staff for a team's players, each with
/// what he knows of the playbook and his seasons of games.
pub fn finish_team(
    name: &str,
    level: Level,
    mut raw: Vec<(crate::player::Player, f64, f64)>,
    rng: &mut Rng,
    seed: u32,
    scheme: OffScheme,
) -> (GameTeam, Vec<crate::player::Player>) {
    let spots = crate::spots::choose_spots(&raw.iter().map(|r| &r.0).collect::<Vec<_>>());
    let subs = crate::spots::sub_safeties(&raw.iter().map(|r| &r.0).collect::<Vec<_>>());
    for (r, s) in raw.iter_mut().zip(spots) {
        crate::spots::set_spot(&mut r.0, s);
    }
    for j in subs {
        raw[j].0.spots_played |= crate::spots::Spot::NB.bit();
    }
    let players: Vec<GamePlayer> = raw.iter().map(|(p, know, exp)| GamePlayer::from_player(p, *know, *exp)).collect();
    // The staff sizes its weekly plan to its players (T6.2).
    let aware = players.iter().map(|p| p.a(Attr::FootballIq)).sum::<f64>() / players.len().max(1) as f64;
    // Play callers like the level's own: the world's coordinators read and
    // adapt at about a point under its head coaches (a 15-season world at a
    // quarter's scale, seed 2026: NFL 14.4, FBS 14.1, FCS 12.0, high school
    // 9.9, before their system fit), and at 10 the test staffs trusted the
    // coaches' table of what beats what half as much (minor bug 135).
    let norm = super::rules::coach_norm(level) - 1.0;
    let staff = Staff {
        offense: Caller::new(
            clamp(rng.normal(norm, 2.5), 1.0, 20.0),
            clamp(rng.normal(norm, 2.5), 1.0, 20.0),
            clamp(rng.normal(10.0, 3.0), 1.0, 20.0),
        ),
        defense: Caller::new(
            clamp(rng.normal(norm, 2.5), 1.0, 20.0),
            clamp(rng.normal(norm, 2.5), 1.0, 20.0),
            clamp(rng.normal(10.0, 3.0), 1.0, 20.0),
        ),
        // Head coaches like the level's own (minor bug 140).
        game_management: clamp(rng.normal(super::rules::coach_norm(level), 2.5), 1.0, 20.0),
        strictness: clamp(rng.normal(10.0, 3.0), 1.0, 20.0),
        off_scheme: scheme,
        front: if rng.chance(0.35) { Front::ThreeFour } else { Front::FourThree },
        shell: *rng.pick(&[Shell::Cover3, Shell::Quarters, Shell::ManPressure, Shell::Cover2]),
        playbook: 1.0,
        // From its own stream so the draws above keep their values.
        sportsmanship: clamp(Rng::new(seed ^ 0x5BD1_E995).normal(10.0, 3.5), 1.0, 20.0),
        nickel: super::roster::nickel_habit(Rng::new(seed ^ 0x2545_F491).normal(0.0, 1.0)),
        dime: Rng::new(seed ^ 0x6C8E_9CF5).normal(0.0, 1.0),
        kick_lean: Rng::new(seed ^ 0x1F3D_5B79).normal(0.0, 1.0),
        head: None,
        year: 2026,
        film_study: 10.0,
        install: absorb(aware).clamp(0.35, 1.0),
        style: Default::default(),
        guide: Default::default(),
        // Own streams, so the draws above keep their values.
        motivation: clamp(Rng::new(seed ^ 0x40C1_7A11).normal(10.0, 3.0), 1.0, 20.0),
        temper: clamp(Rng::new(seed ^ 0x7E3B_0D21).normal(10.0, 3.5), 1.0, 20.0),
    };
    // The head coach's guidelines (update 2, G2), from their own stream so
    // the draws above keep their values.
    let mut staff = staff;
    staff.guide = super::guide::draw(
        &mut Rng::new(seed ^ 0x6A1D_E5E7),
        level != Level::NFL,
        staff.off_scheme,
        staff.shell,
        staff.defense.aggressiveness,
    );
    (GameTeam::new(name.to_string(), players, staff), raw.into_iter().map(|r| r.0).collect())
}

/// A player read from a world trial's export (`tools/rosters/`): his
/// position, ratings and tendencies. What the export leaves out (his body
/// and hidden traits) comes from a prospect drawn at that position.
pub struct RatedPlayer {
    pub position: Position,
    pub attrs: crate::attributes::Attributes,
    pub tend: [f64; crate::tendencies::TEND_COUNT],
}

/// A team built from exported players, for checking the engine on a
/// world's own rosters without running the world (trial tooling).
pub fn team_from_ratings(name: &str, level: Level, list: &[RatedPlayer], scheme: OffScheme, seed: u32) -> GameTeam {
    let mut rng = Rng::new(seed);
    let mut id = seed.wrapping_mul(1000) & 0x7FFF_FFFF;
    let mut raw = Vec::new();
    for (k, rp) in list.iter().enumerate() {
        id += 1;
        let target = overall_for(rp.position, &rp.attrs);
        let mut p = generate_prospect(
            &mut rng,
            ProspectOptions { id: Some(id), position: Some(rp.position), age: Some(14), talent_z: Some(z_for(target)) },
        );
        p.age = 19 + (k % 4) as u32;
        p.craft = Default::default();
        crate::craft::ensure(&mut p);
        p.attributes = rp.attrs;
        p.ceilings = rp.attrs;
        p.tend.v = rp.tend.map(|x| x as f32);
        p.tend.was = rp.tend.map(|x| x as f32);
        raw.push((p, 0.86, 1.0 + (k % 3) as f64));
    }
    finish_team(name, level, raw, &mut rng, seed, scheme).0
}

/// The typical men at a level, measured on teams built like a world's
/// (`data/typical_men.csv`; `league_check typical` in afm-tools writes it
/// from the test league, whose men come out of the class sim a world runs
/// on, on a world's depth charts). A read added for a within-level slope
/// (the A/B tests, minor bugs 274-289) reads a player against this, so the
/// level's typical player plays as before and only how much players differ
/// changes: a read centred on NFL players moved FBS passing 0.35 yards an
/// attempt and NFL sacks 0.2 a team game.
///
/// Until 2026-12-23 these were the mean of 64 teams scaled off one elite
/// shape a position: the right overall on the wrong body and skills.
pub struct Typical {
    /// The typical dressed player at each position: his mean rating in
    /// every attribute, over the men a team dresses (`roster_counts`).
    attrs: Vec<[f64; ATTRIBUTE_COUNT]>,
    /// His mean height, weight and arm length.
    body: Vec<(f64, f64, f64)>,
    /// The mean hitter read of the men listed at free and strong safety
    /// (`scrimmage::hitter`): staffs list the hitter at strong safety, so
    /// he reads heavier than the free safety.
    hit: [f64; 2],
    /// The typical starter: the mean rating of the men each depth chart
    /// starts at the position (`roster::starters`), the men most snaps go
    /// to. A new within-level slope that should leave a level's totals
    /// where they were sits about him (minor bug 283: about the dressed
    /// player, a slope that is steeper than the old one lifts or sinks
    /// every starting lineup, since starters rate above the dressed mean).
    start: Vec<[f64; ATTRIBUTE_COUNT]>,
    /// The typical starter's flaws and tools (individual practice): the
    /// mean rating points of each at the position, 0 for the men without
    /// it. The engine reads a man's own against it, so a level plays as it
    /// did and only how men differ changes.
    craft: Vec<[f64; CRAFT_COUNT]>,
    /// The typical man at each of a position's first three places on the
    /// depth chart (lane SF10): his mean ratings and weight, so the
    /// roster's read of a team's second tight end or nickel corner sits
    /// about the level's typical second tight end or nickel corner
    /// (`roster_fit::reference`).
    at: Vec<[Man; 3]>,
    /// The typical fullback: the back or tight end past the first whom the
    /// staff would seat there (`Side::pick_fb`), his ratings and weight.
    fb: Man,
}

/// A typical man's ratings and weight.
type Man = ([f64; ATTRIBUTE_COUNT], f64);

pub(crate) const TYPICAL_CSV: &str = include_str!("../../data/typical_men.csv");

/// The rows a position has in the file, in this order, then the men who are
/// no position's own: the fullback and the two safety jobs' hitter reads.
const TYPICAL_ROWS: [&str; 5] = ["dressed", "starter", "first", "second", "third"];

static TYPICAL: std::sync::LazyLock<Vec<Typical>> =
    std::sync::LazyLock::new(|| LEVELS.into_iter().map(|l| Typical::parse(TYPICAL_CSV, l)).collect());

/// The levels a typical man is kept for, in `level_slot`'s order.
pub const LEVELS: [Level; 5] = [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL];

impl Typical {
    /// A typical man at every position before anyone is measured there (a
    /// high school team dresses no long snapper).
    fn blank() -> Typical {
        let attrs = vec![[60.0; ATTRIBUTE_COUNT]; POSITION_COUNT];
        let body: Vec<_> = Position::ALL.iter().map(|&p| crate::links::combine_mean(p)).collect();
        let at = Position::ALL.iter().map(|p| [(attrs[p.index()], body[p.index()].1); 3]).collect();
        let fb = (attrs[0], body[Position::RB.index()].1);
        Typical {
            start: attrs.clone(),
            craft: vec![[0.0; CRAFT_COUNT]; POSITION_COUNT],
            attrs,
            body,
            hit: [0.0; 2],
            at,
            fb,
        }
    }

    /// The typical men of a league's teams.
    pub fn measure(level: Level, league: &[GameTeam]) -> Typical {
        let mut out = Typical::blank();
        let margin = if level == Level::HS { 4.0 } else { 99.0 };
        let charts: Vec<Depth> = league.iter().map(|t| depth_chart(t, margin)).collect();
        // The men at a position on each chart, the first `n` of its own.
        let men_at = |pos: Position, n: usize| -> Vec<&GamePlayer> {
            let own = |t: &'_ GameTeam, i: usize| t.players[i].position == pos;
            league
                .iter()
                .zip(&charts)
                .flat_map(|(t, d)| d.list(pos).iter().filter(move |&&i| own(t, i)).take(n).map(move |&i| &t.players[i]))
                .collect()
        };
        let mean = |men: &[&GamePlayer], f: &dyn Fn(&GamePlayer) -> f64| {
            men.iter().map(|p| f(p)).sum::<f64>() / men.len() as f64
        };
        let ratings = |men: &[&GamePlayer]| -> [f64; ATTRIBUTE_COUNT] {
            let mut v = [0.0; ATTRIBUTE_COUNT];
            for a in Attr::ALL {
                v[a.index()] = mean(men, &|p| p.a(a));
            }
            v
        };
        for (pos, dressed) in roster_counts(level) {
            let k = pos.index();
            let men = men_at(pos, dressed);
            if men.is_empty() {
                continue;
            }
            out.attrs[k] = ratings(&men);
            out.body[k] = (mean(&men, &|p| p.height), mean(&men, &|p| p.weight), mean(&men, &|p| p.arm));
            // Whoever starts there, a two-way man too.
            let first: Vec<&GamePlayer> = league
                .iter()
                .zip(&charts)
                .flat_map(|(t, d)| d.list(pos).iter().take(starters(pos)).map(move |&i| &t.players[i]))
                .collect();
            out.start[k] = ratings(&first);
            for c in crate::craft::Craft::ALL {
                out.craft[k][c.index()] = mean(&first, &|p| p.craft.pts(c, 0.0));
            }
            for (place, slot) in out.at[k].iter_mut().enumerate() {
                let there: Vec<&GamePlayer> = league
                    .iter()
                    .zip(&charts)
                    .filter_map(|(t, d)| d.list(pos).get(place).map(|&i| &t.players[i]))
                    .collect();
                let there = if there.is_empty() { &men } else { &there };
                *slot = (ratings(there), mean(there, &|p| p.weight));
            }
        }
        let s = Position::S.index();
        let safeties = men_at(Position::S, 4);
        for (slot, spot) in out.hit.iter_mut().zip([crate::spots::Spot::FS, crate::spots::Spot::SS]) {
            let men: Vec<&GamePlayer> = safeties.iter().copied().filter(|p| p.spot == spot).collect();
            if !men.is_empty() {
                *slot = mean(&men, &|p| super::scrimmage::hit_read(p, &|a| out.attrs[s][a.index()], out.body[s].1));
            }
        }
        let fullback = crate::spots::Spot::FB.index();
        let fbs: Vec<&GamePlayer> = league
            .iter()
            .zip(&charts)
            .filter_map(|(t, d)| {
                d.list(Position::RB)
                    .iter()
                    .skip(1)
                    .chain(d.list(Position::TE).iter().skip(1))
                    .map(|&i| &t.players[i])
                    .max_by(|a, b| a.spot_r[fullback].total_cmp(&b.spot_r[fullback]))
            })
            .collect();
        if !fbs.is_empty() {
            out.fb = (ratings(&fbs), mean(&fbs, &|p| p.weight));
        }
        out
    }

    /// The file's first line.
    pub fn header() -> String {
        let mut h = "level,position,man,height,weight,arm,hitter".to_string();
        for a in Attr::ALL {
            h += &format!(",{a:?}");
        }
        for c in crate::craft::Craft::ALL {
            h += &format!(",{c:?}");
        }
        h + "\n"
    }

    /// The typical men as the file's rows at a level.
    pub fn rows(&self, level: Level) -> String {
        let num = |v: Option<f64>, d: usize| v.map_or(String::new(), |v| format!("{v:.d$}"));
        let mut out = String::new();
        let mut row = |pos: &str,
                       man: &str,
                       (h, w, a): (Option<f64>, Option<f64>, Option<f64>),
                       hit: Option<f64>,
                       attrs: Option<&[f64; ATTRIBUTE_COUNT]>,
                       craft: Option<&[f64; CRAFT_COUNT]>| {
            let mut cells = vec![format!("{level:?}"), pos.to_string(), man.to_string()];
            cells.extend([num(h, 2), num(w, 1), num(a, 2), num(hit, 3)]);
            cells.extend((0..ATTRIBUTE_COUNT).map(|k| num(attrs.map(|v| v[k]), 1)));
            cells.extend((0..CRAFT_COUNT).map(|k| num(craft.map(|v| v[k]), 2)));
            out += &cells.join(",");
            out += "\n";
        };
        for (pos, n) in roster_counts(level) {
            if n == 0 {
                continue;
            }
            let k = pos.index();
            let name = format!("{pos:?}");
            let (h, w, a) = self.body[k];
            row(&name, "dressed", (Some(h), Some(w), Some(a)), None, Some(&self.attrs[k]), None);
            row(&name, "starter", (None, None, None), None, Some(&self.start[k]), Some(&self.craft[k]));
            for (man, slot) in TYPICAL_ROWS[2..].iter().zip(&self.at[k]) {
                row(&name, man, (None, Some(slot.1), None), None, Some(&slot.0), None);
            }
        }
        row("FB", "fullback", (None, Some(self.fb.1), None), None, Some(&self.fb.0), None);
        row("FS", "hitter", (None, None, None), Some(self.hit[0]), None, None);
        row("SS", "hitter", (None, None, None), Some(self.hit[1]), None, None);
        out
    }

    /// A level's typical men from the file.
    pub fn parse(csv: &str, level: Level) -> Typical {
        let mut out = Typical::blank();
        let mut lines = csv.lines();
        let head: Vec<&str> = lines.next().unwrap_or("").split(',').collect();
        let col = |name: &str| head.iter().position(|h| *h == name).unwrap_or_else(|| panic!("typical men: no {name}"));
        let attr_cols: Vec<usize> = Attr::ALL.iter().map(|a| col(&format!("{a:?}"))).collect();
        let craft_cols: Vec<usize> = crate::craft::Craft::ALL.iter().map(|c| col(&format!("{c:?}"))).collect();
        let (height, weight, arm, hitter) = (col("height"), col("weight"), col("arm"), col("hitter"));
        let name = format!("{level:?}");
        for line in lines {
            let cells: Vec<&str> = line.split(',').collect();
            if cells[0] != name {
                continue;
            }
            let num = |c: usize| cells[c].parse::<f64>().unwrap_or_else(|_| panic!("typical men: {line}"));
            let ratings = || std::array::from_fn(|k| num(attr_cols[k]));
            match (cells[1], cells[2]) {
                ("FB", _) => out.fb = (ratings(), num(weight)),
                ("FS", _) => out.hit[0] = num(hitter),
                ("SS", _) => out.hit[1] = num(hitter),
                (pos, man) => {
                    let k = Position::ALL.iter().find(|p| format!("{p:?}") == pos).expect("a position").index();
                    match TYPICAL_ROWS.iter().position(|r| *r == man).expect("a typical man") {
                        0 => {
                            out.attrs[k] = ratings();
                            out.body[k] = (num(height), num(weight), num(arm));
                        }
                        1 => {
                            out.start[k] = ratings();
                            out.craft[k] = std::array::from_fn(|c| num(craft_cols[c]));
                        }
                        d => out.at[k][d - 2] = (ratings(), num(weight)),
                    }
                }
            }
        }
        out
    }
}

fn level_slot(level: Level) -> usize {
    match level {
        Level::HS => 0,
        Level::FBS => 1,
        Level::FCS => 2,
        Level::SmallCollege => 3,
        Level::NFL => 4,
    }
}

/// The typical rating in `a` of a player at `pos` at `level`.
pub fn typical(level: Level, pos: Position, a: Attr) -> f64 {
    TYPICAL[level_slot(level)].attrs[pos.index()][a.index()]
}

/// The typical starter's rating points in flaw or tool `c` at `pos` at
/// `level` (see `Typical`): signed, mostly a fraction of a point.
#[inline]
pub fn typical_craft(level: Level, pos: Position, c: crate::craft::Craft) -> f64 {
    TYPICAL[level_slot(level)].craft[pos.index()][c.index()]
}

/// The typical starter's rating in `a` at `pos` at `level` (see `Typical`).
pub fn typical_starter(level: Level, pos: Position, a: Attr) -> f64 {
    TYPICAL[level_slot(level)].start[pos.index()][a.index()]
}

/// The typical man's rating in `a` at place `depth` (0 the first, up to 2)
/// on a depth chart at `pos` at `level` (lane SF10), and his weight.
pub fn typical_at(
    level: Level,
    pos: Position,
    depth: usize,
) -> &'static ([f64; crate::attributes::ATTRIBUTE_COUNT], f64) {
    &TYPICAL[level_slot(level)].at[pos.index()][depth.min(2)]
}

/// The typical fullback's ratings and weight at `level` (lane SF10).
pub fn typical_fb(level: Level) -> &'static ([f64; crate::attributes::ATTRIBUTE_COUNT], f64) {
    &TYPICAL[level_slot(level)].fb
}

/// The typical height, weight and arm length (inches, pounds, inches) of a
/// player at `pos` at `level`.
pub fn typical_body(level: Level, pos: Position) -> (f64, f64, f64) {
    TYPICAL[level_slot(level)].body[pos.index()]
}

/// The mean hitter read of the men a level's staffs list at free safety
/// (`Spot::FS`) or strong safety (anything else), so a read can sit about
/// the job's typical man.
pub fn typical_hitter(level: Level, spot: crate::spots::Spot) -> f64 {
    TYPICAL[level_slot(level)].hit[if spot == crate::spots::Spot::FS { 0 } else { 1 }]
}

/// A league's worth of synthetic teams with a spread of quality and schemes.
pub fn synthetic_league(level: Level, n: usize, seed: u32) -> Vec<GameTeam> {
    synthetic_league_people(level, n, seed).into_iter().map(|t| t.0).collect()
}

/// The same league with each team's players as people (trial tooling).
pub fn synthetic_league_people(level: Level, n: usize, seed: u32) -> Vec<(GameTeam, Vec<crate::player::Player>)> {
    let mut rng = Rng::new(seed ^ 0xA5A5);
    let schemes: &[OffScheme] = match level {
        Level::HS => {
            &[OffScheme::SpreadOption, OffScheme::PowerGap, OffScheme::WingT, OffScheme::AirRaid, OffScheme::WestCoast]
        }
        Level::NFL => {
            &[OffScheme::WestCoast, OffScheme::WideZone, OffScheme::PowerGap, OffScheme::AirRaid, OffScheme::WestCoast]
        }
        _ => &[
            OffScheme::SpreadOption,
            OffScheme::AirRaid,
            OffScheme::WestCoast,
            OffScheme::PowerGap,
            OffScheme::WideZone,
        ],
    };
    (0..n)
        .map(|k| {
            // High school teams differ far more than college or pro ones (a
            // powerhouse against a small town's team): real high school
            // winners average a 26-point margin (MaxPreps, 5.2 million
            // games). A team's quality spreads 6 points there (A7).
            let q = rng.normal(0.0, if level == Level::HS { 6.0 } else { 2.5 });
            let s = *rng.pick(schemes);
            synthetic_team_people(&format!("Team {}", k + 1), level, q, s, seed.wrapping_add(k as u32 * 7919))
        })
        .collect()
}
