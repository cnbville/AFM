//! Your coordinator's map by talent and pull (national recruiting NR1,
//! `docs/design/national-recruiting.md`): what each of Ground's areas is
//! worth to your program when he splits the map among your men.
//!
//! An area is worth the talent its schools sent out in the last four
//! classes at the positions your class needs, each kid at your level's
//! weight for his stars (`ai::TALENT`, the AI's own weighting), times your
//! pull there: the chance a kid of his stars from there takes you over the
//! school he'd usually sign with at your level. His read of you is his own
//! (`recruiting::utility_fit`'s parts at the typical kid's wants): your
//! level and name against that school's, the miles on his own closeness
//! curve against the usual 295, home for an in-state kid (fading for a
//! blue chip the country courts), your pipeline at his school, and your
//! footprint in his state, now one part of the pull, no longer a gate. A
//! flight costs what it costs: half its first day to the airport here, and
//! the week's road money for the fare (`beats::propose`).
//!
//! `read` is your seat's; every AI staff reads the map by the same parts
//! (`Everyone`, national recruiting NR15).
//! Every size is the build's pick, proposed, not confirmed, unless it
//! names a real source.

use crate::positions::POSITION_COUNT;
use crate::same::Same;
use crate::world::World;
use crate::world::data::Division;
use crate::world::ground::people;
use crate::world::ground::standing::{self, Level};
use crate::world::ground::{ai, areas};
use crate::world::recruiting;

/// Real FBS signees 2021-25 (12,460 placed by their rosters' hometowns,
/// sportsdataverse `cfb_recruits` matched to cfbfastR rosters): the median
/// signed 295 miles from home, and 34% stayed in their home state. The
/// school a kid usually signs with is that far, and that often his own
/// state's.
pub const TYPICAL_MILES: f64 = 295.0;
pub const IN_STATE: f64 = 0.34;
/// How far apart kids read the same program, in the recruit's own units:
/// their wants differ, and each has his own feel for a school (about 0.07
/// either way, `front_office::college::hs_bar`). Proposed, not confirmed.
pub const SPREAD: f64 = 0.1;
/// What your whole footprint in a state adds to your pull there (your
/// staff knows its coaches, its kids know your name): about the step from
/// a middle FBS name to the top one. Proposed, not confirmed.
pub const FOOT_PULL: f64 = 0.05;
/// What a pipeline at his school is worth to a kid (`recruiting::utility_fit`).
const PIPELINE: f64 = 0.12;
/// The offers from power programs outside his state a kid of each star
/// count holds, for how much home still pulls him (`recruiting::home_fade`):
/// none up to two stars, one for a three-star, about four for a four-star,
/// about ten for a five-star. Proposed, not confirmed.
const AWAY_OFFERS: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 4.0, 10.0];
/// A position your class needs none of still counts this much against its
/// share of the talent (the class after it), and the one it needs most at
/// most this much. Proposed, not confirmed.
pub const POS_FLOOR: f64 = 0.25;
pub const POS_CAP: f64 = 3.0;
/// The plan's units: the old map's, a home area's whole pull (1.6) on a
/// sixtieth of its talent.
const SCALE: f64 = 1.6 / 60.0;
/// A flight's trip: its first day goes half to the airport (`week::road`),
/// so over a three-day trip a far area gives five sixths of the schools a
/// drive would.
pub const TRIP_DAYS: f64 = 3.0;

/// The coordinator's read of every area for your program.
#[derive(Clone, Debug, Default)]
pub struct Read {
    /// Each area's talent at your class's needs times your pull, a flight's
    /// time to the airport taken off, in the plan's units.
    pub value: Vec<f64>,
    /// Each area's signees at your level in the last class.
    pub signees: Vec<u32>,
    /// Each national power school as its own node (national recruiting
    /// NR2): (school, its talent at your class's needs times your pull, in
    /// the plan's units with a flight's airport time taken off, its signees
    /// at your level in the last class).
    pub powers: Vec<(usize, f64, u32)>,
}

/// One kid of the last four classes.
struct Kid {
    hs: usize,
    stars: u8,
    pos: usize,
    class_of: i32,
    /// The program he signed with.
    signed: Option<usize>,
}

/// The last four classes' kids, as `standing::talents` reads them: the
/// people and the alumni who left.
fn kids(w: &World) -> impl Iterator<Item = Kid> + '_ {
    let (first, last) = (w.year - 3, w.year);
    let people = w.people.iter().filter(move |q| q.class_of >= first && q.class_of <= last).map(|q| Kid {
        hs: q.hs,
        stars: q.stars,
        pos: q.player.position.index(),
        class_of: q.class_of,
        signed: q.path.first().copied().or(q.cal.signed.filter(|s| !s.walk_on).map(|s| s.program)),
    });
    let alumni = w
        .alumni
        .iter()
        .rev()
        .take_while(move |a| a.class_of >= first - 4)
        .filter(move |a| a.class_of >= first && a.class_of <= last)
        .map(|a| Kid {
            hs: a.high_school,
            stars: a.stars,
            pos: a.position.index(),
            class_of: a.class_of,
            signed: a.colleges.first().copied(),
        });
    people.chain(alumni)
}

/// The class that signed last.
fn last_class(w: &World) -> i32 {
    crate::world::front_office::college::next_class(w) - 1
}

/// The typical kid of the last four classes and how he reads each program.
struct Typical {
    /// Each program's level and name as he reads them (and as a 5-star does).
    ln: Vec<[f64; 2]>,
    /// His want to play close to home, and his pull to stay in his state as
    /// that want carries it (recruit weights lane RW3).
    close: f64,
    stay: f64,
}

fn typical_kid(w: &World) -> Typical {
    let year = w.year;
    let (mut sum, mut k) = ([0.0f64; 4], 0.0f64);
    for q in w.people.iter().filter(|q| q.class_of >= year - 3 && q.class_of <= year) {
        let x = &q.family.decider_wants;
        sum[0] += x.prestige;
        sum[1] += x.development;
        sum[2] += x.close_to_home;
        sum[3] += q.stay_home * recruiting::home_ties(x.close_to_home);
        k += 1.0;
    }
    // Without people, the draws' own means (`background`, `World::add_class`).
    let typical = |i: usize, or: f64| if k > 0.0 { sum[i] / k } else { or };
    let (prestige, development) = (typical(0, 0.2), typical(1, 0.2));
    let ln = w
        .programs
        .iter()
        .map(|q| {
            let r = |five| recruiting::level_name_pull(q, year, prestige, development, five);
            [r(false), r(true)]
        })
        .collect();
    Typical { ln, close: typical(2, 0.16), stay: typical(3, 0.14) }
}

/// How much home still pulls a kid of each star count.
fn fades() -> [f64; 6] {
    std::array::from_fn(|s| recruiting::home_fade(AWAY_OFFERS[s]))
}

/// What the miles are worth to a program over the school a kid usually
/// signs with (`TYPICAL_MILES` away, `IN_STATE` of them in his state), in
/// his own units: his want to be near home and his pull to his state
/// (`home` 1 inside it), and the bond a staff builds with a kid it can
/// drive to (`recruiting::NEAR_BOND`). Without the bond the map read a kid
/// 2,000 miles off as nearly as winnable as one 600 away, and the West's
/// staffs flew to Georgia, where they rarely win (lane RW4). It fades with
/// the rest of home for a blue chip, who is worth a flight.
fn near_pull(close: f64, stay: f64, miles: f64, home: f64) -> f64 {
    let (bond, own_state) = recruiting::NEAR_BOND;
    (close + bond) * (recruiting::closeness(miles) - recruiting::closeness(TYPICAL_MILES))
        + (stay + own_state) * (home - IN_STATE)
}

/// The chance a kid takes a school that reads this much better to him than
/// the one he'd usually sign with.
fn chance(better: f64) -> f64 {
    1.0 / (1.0 + (-better / SPREAD).same_exp())
}

/// What a trip leaves of its days once a flight's half day at the airport
/// is off.
fn airport(t: areas::Trip) -> f64 {
    if t.flight() { 1.0 - 0.5 / TRIP_DAYS } else { 1.0 }
}

/// Every AI staff's read of the map at once (national recruiting NR15), by
/// the same parts as your coordinator's: the talent of the last four
/// classes at the staff's level, by stars, times the program's pull there
/// (its level and name, the miles from the area's middle to its campus,
/// home and its footprint), and a flight's time to the airport.
pub(crate) struct Everyone {
    ln: Vec<[f64; 2]>,
    close: f64,
    stay: f64,
    fade: [f64; 6],
    /// What the school a kid of each star count usually signs with is worth
    /// to him, by talent class.
    them: [[f64; 6]; 4],
}

impl Everyone {
    pub(crate) fn read(w: &World) -> Everyone {
        let Typical { ln, close, stay } = typical_kid(w);
        let mut tier = [[(0.0f64, 0.0f64); 6]; 4];
        for kid in kids(w) {
            let s = (kid.stars as usize).min(5);
            if let Some(q) = kid.signed.and_then(|j| w.programs.get(j)) {
                let t = &mut tier[ai::class_of(q.division)][s];
                t.0 += ln[q.id][usize::from(s == 5)];
                t.1 += 1.0;
            }
        }
        let mut all = [[(0.0f64, 0.0f64); 2]; 4];
        for (j, q) in w.programs.iter().enumerate().filter(|x| x.1.plays(w.year)) {
            for (five, a) in all[ai::class_of(q.division)].iter_mut().enumerate() {
                a.0 += ln[j][five];
                a.1 += 1.0;
            }
        }
        let them = std::array::from_fn(|c| {
            std::array::from_fn(|s| {
                let (sum, n) = if tier[c][s].1 > 0.0 { tier[c][s] } else { all[c][usize::from(s == 5)] };
                if n > 0.0 { sum / n } else { 0.0 }
            })
        });
        Everyone { ln, close, stay, fade: fades(), them }
    }

    /// What a place's kids are worth to a program: `stars` its recruits of
    /// the last four classes by stars, `at` where it is.
    pub(crate) fn worth(&self, w: &World, prog: usize, stars: &[f64; 6], state: usize, at: (f64, f64)) -> f64 {
        let p = &w.programs[prog];
        let class = ai::class_of(p.division);
        let miles = recruiting::campus_miles(at, p);
        let home = if state == p.state { 1.0 } else { 0.0 };
        let near = near_pull(self.close, self.stay, miles, home);
        let foot = FOOT_PULL * p.footprint[state.min(50)];
        let sum: f64 = (0..6)
            .filter(|&s| stars[s] > 0.0)
            .map(|s| {
                let name = self.ln[prog][usize::from(s == 5)] - self.them[class][s];
                stars[s] * f64::from(ai::talent_weight(class, s as u8)) * chance(name + self.fade[s] * near + foot)
            })
            .sum();
        sum * airport(areas::trip(at, areas::campus(w, prog)))
    }
}

/// Every area's worth to your program (the plan's value before the
/// board's need there).
pub fn read(w: &World, prog: usize) -> Read {
    let n = areas::table().len();
    let p = &w.programs[prog];
    let level = ai::class_of(p.division);
    let year = w.year;
    let Typical { ln, close, stay } = typical_kid(w);
    // Who signs each star count at your level, the talent at each
    // position, and the last class's signees by area.
    let mut tier = [(0.0f64, 0.0f64); 6];
    let mut pool = [0.0f64; POSITION_COUNT];
    let mut signees = vec![0u32; n];
    let mut power_signees: std::collections::HashMap<usize, u32> = std::collections::HashMap::new();
    let last = last_class(w);
    for kid in kids(w) {
        let s = (kid.stars as usize).min(5);
        pool[kid.pos.min(POSITION_COUNT - 1)] += f64::from(ai::talent_weight(level, kid.stars));
        let Some(j) = kid.signed.filter(|&j| j < w.programs.len()) else { continue };
        let q = &w.programs[j];
        if ai::class_of(q.division) == level {
            tier[s].0 += ln[j][usize::from(s == 5)];
            tier[s].1 += 1.0;
        }
        if q.division == p.division
            && kid.class_of == last
            && let Some(h) = w.high_schools.get(kid.hs)
        {
            signees[h.ground_area as usize] += 1;
            if h.national {
                *power_signees.entry(kid.hs).or_default() += 1;
            }
        }
    }
    // A star count nobody at your level signed reads your level's typical
    // program.
    let at_level: Vec<usize> = (0..w.programs.len())
        .filter(|&j| ai::class_of(w.programs[j].division) == level && w.programs[j].plays(year))
        .collect();
    let mean = |five: usize| {
        if at_level.is_empty() {
            ln[prog][five]
        } else {
            at_level.iter().map(|&j| ln[j][five]).sum::<f64>() / at_level.len() as f64
        }
    };
    let typical_school = [mean(0), mean(1)];
    let name: [f64; 6] = std::array::from_fn(|s| {
        let five = usize::from(s == 5);
        let them = if tier[s].1 > 0.0 { tier[s].0 / tier[s].1 } else { typical_school[five] };
        ln[prog][five] - them
    });
    let fade = fades();
    // The positions your class needs, against their share of the talent.
    let need = crate::world::front_office::college::outlook(w, prog).need;
    let need_all: usize = need.iter().sum();
    let pool_all: f64 = pool.iter().sum();
    let pos_w: [f64; POSITION_COUNT] = std::array::from_fn(|i| {
        if need_all == 0 || pool_all <= 0.0 || pool[i] <= 0.0 {
            return 1.0;
        }
        let share = need[i] as f64 / need_all as f64;
        (share / (pool[i] / pool_all)).clamp(POS_FLOOR, POS_CAP)
    });
    // Each school's part of the pull: the miles and home (fading by his
    // stars), then your pipeline there and your footprint in its state.
    let parts: Vec<(f64, f64)> = w
        .high_schools
        .iter()
        .enumerate()
        .map(|(h, s)| {
            let miles = recruiting::campus_miles(recruiting::home_place(&w.high_schools, h, s.state), p);
            let home = if s.state == p.state { 1.0 } else { 0.0 };
            let near = near_pull(close, stay, miles, home);
            let pipe = p.hs_pipeline.get(&h).map_or(0.0, |x| x.0);
            (near, PIPELINE * pipe + FOOT_PULL * p.footprint[s.state.min(50)])
        })
        .collect();
    let mut value = vec![0.0f64; n];
    let mut power: std::collections::HashMap<usize, f64> = std::collections::HashMap::new();
    for kid in kids(w) {
        let Some(&(near, ties)) = parts.get(kid.hs) else { continue };
        let s = (kid.stars as usize).min(5);
        let pull = chance(name[s] + fade[s] * near + ties);
        let weight = f64::from(ai::talent_weight(level, kid.stars)) * pos_w[kid.pos.min(POSITION_COUNT - 1)];
        let school = &w.high_schools[kid.hs];
        value[school.ground_area as usize] += weight * pull;
        if school.national {
            *power.entry(kid.hs).or_default() += weight * pull;
        }
    }
    let trips: Vec<f64> = (0..n).map(|a| airport(areas::trip_to_area(w, prog, a as u16))).collect();
    for (a, v) in value.iter_mut().enumerate() {
        *v *= SCALE * trips[a];
    }
    let mut powers: Vec<(usize, f64, u32)> = (0..w.high_schools.len())
        .filter(|&h| w.high_schools[h].national)
        .map(|h| {
            let v = power.get(&h).copied().unwrap_or(0.0) * SCALE * trips[w.high_schools[h].ground_area as usize];
            (h, v, power_signees.get(&h).copied().unwrap_or(0))
        })
        .collect();
    powers.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    Read { value, signees, powers }
}

/// Each area's signees at your level in the last class (`Read::signees`
/// alone: the metro trip's line).
pub fn signees(w: &World, prog: usize) -> Vec<u32> {
    let div = w.programs[prog].division;
    let last = last_class(w);
    let mut out = vec![0u32; areas::table().len()];
    for k in kids(w).filter(|k| k.class_of == last) {
        if k.signed.and_then(|j| w.programs.get(j)).is_some_and(|q| q.division == div)
            && let Some(h) = w.high_schools.get(k.hs)
        {
            out[h.ground_area as usize] += 1;
        }
    }
    out
}

/// A level in a sentence's words: "FBS", "Division II", "junior college".
fn level_words(d: Division, season: i32) -> &'static str {
    match d {
        Division::NAIA => "NAIA",
        Division::JUCO => "junior college",
        _ => crate::world::program::division_era_name(d, season),
    }
}

/// "22 of last year's FBS signees came from there".
pub fn signees_words(w: &World, prog: usize, n: u32) -> String {
    let lv = level_words(w.programs[prog].division, w.dates.season);
    match n {
        0 => format!("none of last year's {lv} signees came from there"),
        1 => format!("one of last year's {lv} signees came from there"),
        n => format!("{n} of last year's {lv} signees came from there"),
    }
}

/// Your staff's standing with an area's head coaches in words: "we're
/// Known with two head coaches", "we're Trusted with one head coach and
/// Known with three", "nobody there knows us yet".
pub fn standing_words(w: &World, prog: usize, area: u16) -> String {
    let mut by = [0usize; 4];
    for h in (0..w.high_schools.len()).filter(|&h| w.high_schools[h].ground_area == area) {
        if let Some(who) = people::head_coach_of(w, h) {
            by[standing::level(w, prog, who) as usize] += 1;
        }
    }
    let parts: Vec<String> = [Level::Home, Level::Trusted, Level::Known]
        .into_iter()
        .filter(|&l| by[l as usize] > 0)
        .enumerate()
        .map(|(i, l)| {
            let c = by[l as usize];
            let n = crate::world::folk::count_words(c);
            if i == 0 {
                format!("{} with {n} {}", l.name(), if c == 1 { "head coach" } else { "head coaches" })
            } else {
                format!("{} with {n}", l.name())
            }
        })
        .collect();
    match parts.len() {
        0 => "nobody there knows us yet".into(),
        1 => format!("we're {}", parts[0]),
        k => format!("we're {} and {}", parts[..k - 1].join(", "), parts[k - 1]),
    }
}
