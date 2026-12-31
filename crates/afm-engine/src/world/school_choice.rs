//! HS2, the family picks his school at 14 (`docs/design/high-school-differences.md`).
//!
//! A new boy is first drawn to the school he would attend for every reason
//! but football: his zone school, or the private school his family chose
//! for its faith, academics or money (HS1, `World::add_class_aged`). Then
//! his family weighs football. What it sees is what the youth coaches see
//! at 13: his overall against his class, read with their eye's noise, never
//! his hidden potential. The better he looks, the more the family's
//! ambition and his own drive make football part of the choice; the
//! school's football name (its prestige, and a famous coach's name) pulls,
//! and money, the drive to school, the family's ties and a strong coach at
//! the zone school hold him. The routes a family has are the real ones:
//!
//! - a private school within a daily drive, with aid that grows with his
//!   standing;
//! - another public school in his own town, as a big district's choice,
//!   magnet and open seats allow;
//! - a move into a stronger school's zone in the region, which takes money.
//!
//! The best boys' families choose first, and each school has room for only
//! so many over its class as drawn (`ROOM_SHARE`, `ROOM_MIN`): a private
//! school's seats, and the snaps a staff can promise before a crowded room
//! sends the next family to its second choice.
//!
//! The boarding academies recruit their own classes on class day
//! (`recruiting::boarding_freshmen`) and the private powers' hunts read the
//! same boys from January (`hunt::ai`); a boy already at a power is no
//! longer theirs to chase. His first enrollment is no transfer, so no
//! state's sit-out applies. Keyed draws only, so the world's stream doesn't
//! move. Every size here is proposed, not confirmed, until HS5 measures the
//! world against the ESPN 300's schools (`data/real-world/hs_top_recruits.json`).

use super::background::drive;
use super::geo;
use super::recruiting::{boarding, move_in_chance};
use super::season::{key_normal, key_uniform};
use super::{Person, World};
use crate::rng::clamp;
use crate::same::Same;

/// The youth coaches' eye on a 13-year-old: the noise on his standing, in
/// his class's standard deviations.
pub const SEEN_NOISE: f64 = 0.4;
/// The standing (standard deviations above his class, as seen) from which
/// football starts to steer the choice: about the top eighth.
pub const FOOTBALL_FROM: f64 = 1.2;
/// Miles a family drives a boy to school each day (the zone town to the
/// school's town).
pub const DRIVE_MILES: f64 = 40.0;
/// Miles a family moves inside its region for a school's zone.
pub const MOVE_MILES: f64 = 60.0;
/// The football choice's overall rate.
pub const CHOICE_RATE: f64 = 6.0;
/// The most likely any one family is to leave its zone school for football.
pub const CHOICE_CAP: f64 = 0.6;
/// The room a school has for boys who choose it, over its class as drawn:
/// a private school's seats, and the snaps its staff can promise a family
/// before a crowded room sends the next one elsewhere. A school takes at
/// most `ROOM_MIN` plus `ROOM_SHARE` of its drawn class.
pub const ROOM_SHARE: f64 = 0.6;
pub const ROOM_MIN: usize = 2;
/// The schools a family weighs, best first, when the first has no room.
const PICKS: usize = 4;
/// The least gain in football name worth a change of school.
pub const MIN_GAIN: f64 = 0.02;
/// How a family reads a school's prestige as a football name: to this
/// power, so a powerhouse (0.8 or more) stands far above a good program
/// (0.5), as its exposure, schedule and record of college players do. A
/// straight read spread the best boys over too many good schools (on a
/// fresh full-size world, 15.5 schools with two of a class's top 300
/// against 23.8 at the cube; real 38 with transfers and IMG's classes).
pub const NAME_BEND: f64 = 3.0;

thread_local! {
    /// Tests and tooling only (`choice_check`): classes added on this
    /// thread stay where they were drawn, for a before-and-after on the
    /// same boys. The game never sets it.
    pub static OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What a family weighs about one school it could choose.
pub(crate) struct Choice {
    pub(crate) school: usize,
    pub(crate) place: (f64, f64),
    pub(crate) town: String,
    pub(crate) name: f64,
    pub(crate) private: bool,
}

/// What each of the state's schools offers as a choice: its place, its
/// football name and whether it is private. The boarding academies are
/// left out: they recruit their own classes.
pub(crate) fn options(w: &World, s: usize) -> Vec<Choice> {
    w.states[s]
        .schools
        .iter()
        .filter(|&&h| !boarding(&w.high_schools[h]))
        .map(|&h| {
            let hs = &w.high_schools[h];
            Choice {
                school: h,
                place: geo::place(s, &hs.town),
                town: hs.town.clone(),
                name: football_name(w, h),
                private: hs.private,
            }
        })
        .collect()
}

/// A school's football name as a family sees it: its prestige to
/// `NAME_BEND`, lifted by a famous head coach's name as a transfer reads it.
pub fn football_name(w: &World, h: usize) -> f64 {
    let hs = &w.high_schools[h];
    hs.prestige.same_powf(NAME_BEND) * (1.0 + hs.coach.map_or(0.0, |c| w.coaches[c].name_pull(w.year) / 6.0))
}

/// How much football steers his family's choice: zero for most boys, and
/// growing with his standing as seen, the family's ambition, his drive and
/// what the family wants for him.
pub fn football_weight(p: &Person, seen: f64) -> f64 {
    let standing = (seen - FOOTBALL_FROM).max(0.0);
    if standing <= 0.0 {
        return 0.0;
    }
    let ambition = 0.5 + 0.5 * p.family.ambition / 10.0;
    let wants = &p.family.decider_wants;
    let aims = clamp(1.0 + 2.0 * (wants.development + wants.prestige - 1.0 / 3.0), 0.5, 1.8);
    standing * ambition * aims * (1.0 + 0.25 * drive(&p.player))
}

/// A family football steers: his standing as seen, his place, its pull and
/// its best few schools (appeal, school, a family move), best first.
type Family = (f64, usize, f64, Vec<(f64, usize, bool)>);

/// The choice for each boy of the class just added (`start..`): a few
/// leave the school they were drawn to for a stronger football school,
/// the best boys first, each to the best school in his family's eyes that
/// still has room.
/// Returns how many moved.
pub(crate) fn choose(w: &mut World, start: usize) -> usize {
    let n = w.people.len() - start;
    if OFF.with(|x| x.get()) {
        return 0;
    }
    if n < 2 {
        return 0;
    }
    // His standing against his class, as the youth coaches see it.
    let ovr: Vec<f64> = w.people[start..].iter().map(|p| p.player.overall()).collect();
    let mean = ovr.iter().sum::<f64>() / n as f64;
    let sd = (ovr.iter().map(|x| (x - mean).same_powi(2)).sum::<f64>() / n as f64).sqrt().max(1e-6);
    let seed = w.options.seed as u64 ^ 0x45C2_0000 ^ ((w.year as u64) << 32);
    // Each school's class as drawn, for the room it has for more.
    let mut room: Vec<usize> = vec![0; w.high_schools.len()];
    for p in &w.people[start..] {
        room[p.hs] += 1;
    }
    for r in room.iter_mut() {
        *r = ROOM_MIN + (ROOM_SHARE * *r as f64).round() as usize;
    }
    let mut by_state: Vec<Option<Vec<Choice>>> = (0..w.states.len()).map(|_| None).collect();
    // Each family football steers: how much, its chance's hold, and its
    // best few schools, best first.
    let mut families: Vec<Family> = Vec::new();
    for k in 0..n {
        let i = start + k;
        let p = &w.people[i];
        let id = p.player.id as u64;
        let seen = (ovr[k] - mean) / sd + SEEN_NOISE * key_normal(seed ^ 1, id);
        let weight = football_weight(p, seen);
        if weight <= 0.0 {
            continue;
        }
        let s = w.high_schools[p.hs].state;
        let list = by_state[s].get_or_insert_with(|| options(w, s));
        let zone = &w.high_schools[p.hs];
        let home = geo::place(s, &zone.town);
        let zone_name = football_name(w, p.hs);
        // A family that wants him near home counts the miles more.
        let near = 0.5 + 3.0 * p.family.decider_wants.close_to_home;
        // Aid for an athlete grows with how good he looks.
        let aid = clamp(0.3 * (seen - FOOTBALL_FROM), 0.0, 0.8);
        let mut picks: Vec<(f64, usize, bool)> = Vec::new();
        for o in list.iter() {
            let gain = o.name - zone_name;
            if o.school == p.hs || gain < MIN_GAIN {
                continue;
            }
            let miles = geo::miles_between(home, o.place);
            let same_town = o.town == zone.town;
            // The route: a daily drive to a private school, a district's
            // choice inside his town, or the family moves into its zone.
            let (route, reach, moved) = if o.private {
                (0.35 + 0.65 * p.bg.money.max(aid), DRIVE_MILES, false)
            } else if same_town {
                (0.7, DRIVE_MILES, false)
            } else {
                (move_in_chance(p.bg.money), MOVE_MILES, true)
            };
            let far = if same_town { 0.0 } else { miles / reach * near };
            if far >= 1.0 {
                continue;
            }
            let appeal = gain * route * (1.0 - far);
            picks.push((
                appeal * (0.3 * key_normal(seed ^ 2 ^ (o.school as u64) << 20, id)).same_exp(),
                o.school,
                moved,
            ));
        }
        if picks.is_empty() {
            continue;
        }
        picks.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        picks.truncate(PICKS);
        // What holds a family at its zone school: a settled home and a
        // strong coach there (as a transfer reads them).
        let mut hold = 1.0 - 0.45 * p.bg.home_stability;
        if let Some(c) = zone.coach {
            let coach = &w.coaches[c];
            if coach.measured().relationships >= 13.0 && super::staff::hs_standing(w, c) >= 11.0 {
                hold *= 0.5;
            }
        }
        families.push((seen, i, weight * hold, picks));
    }
    // The best boys' families choose first: a school's seats, and the
    // snaps it can promise, go to them.
    families.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut moves: Vec<(usize, usize, bool)> = Vec::new();
    for (_, i, pull, picks) in families {
        let Some(&(appeal, to, moved)) = picks.iter().find(|x| room[x.1] > 0) else { continue };
        let chance = clamp(CHOICE_RATE * pull * appeal, 0.0, CHOICE_CAP);
        if key_uniform(seed ^ 3, w.people[i].player.id as u64) < chance {
            room[to] -= 1;
            moves.push((i, to, moved));
        }
    }
    let year = w.year;
    for &(i, to, moved) in &moves {
        let zone = w.school_name(w.people[i].hs).to_string();
        let name = w.school_name(to).to_string();
        let resources = w.high_schools[to].resources;
        let private = w.high_schools[to].private;
        let today = w.today;
        let p = &mut w.people[i];
        p.move_school(to, today);
        p.bg.school_resources = resources;
        p.note(if moved {
            format!("{year}: his family moved into {name}'s zone for football; he would have gone to {zone}")
        } else if private {
            format!("{year}: his family chose {name} over {zone} for football")
        } else {
            format!("{year}: his family chose {name} over his zone school, {zone}, for football")
        });
        w.note_talent(i);
    }
    moves.len()
}
