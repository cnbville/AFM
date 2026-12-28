//! AI staffs on every national channel (national recruiting NR15,
//! `docs/design/national-recruiting.md`): the people who bring a name from
//! away from home work for the computer's staffs by the same rules as for
//! yours, so a kid far from a school's own ground is found by whoever his
//! people know, whoever he reaches out to and whoever stood on his field.
//!
//! What builds standing with his high school coach is a contact on the
//! AI's own ties (`ai::contact`), on a few days a year (`day`):
//! - an old player or a man of a coach's tree who coaches high school calls
//!   the man he played for (NR3), on 1 September and 1 February;
//! - a player from another state, back from home, brings his old school's
//!   name to the coach he is closest to (NR5), in January and in summer;
//! - the head coaches talk in the convention's hallway, and each Division I
//!   staff in its own spring clinic (NR8).
//!
//! What a staff hears about one kid is read when a board is built, never
//! stored (`Heard`):
//! - the school whose June camp he went to, and the staffs who worked a
//!   satellite camp there with a man in his group (NR9, NR10);
//! - the staffs his 7v7 director and his trainer played for or whose coach
//!   coached them, off their sheets (NR6);
//! - the staffs with his junior college's players on the roster (NR4);
//! - the best numbers off each posted combine sheet, which every Division I
//!   staff reads (NR11);
//! - the Division I schools he sends his film (NR7, `scouting::reach`).
//!
//! The coordinator's map (NR1) and the national schools (NR2) are the
//! areas' plan, `ai::plan`.
//!
//! The satellite camps (NR10) run by the seat's rule book, worth and money
//! (`scouting::satellite`): each staff picks its areas on 1 May, and one
//! host holds one day, so the staffs who go to the same host share its
//! crowd, as the real mega camps do.
//!
//! Every size is the build's pick, proposed, not confirmed. Every draw is
//! keyed: nothing here touches the world's random stream.

use crate::same::Same;
use std::collections::{HashMap, HashSet};

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use super::ai::{self, LIST_DAYS};
use super::areas;
use super::movers;
use super::people::{self, Who};
use super::staff::pull::Everyone;
use super::standing::Level;
use super::week::road;
use crate::calendar::{Date, Weekday};
use crate::world::coach::{Employer, Group};
use crate::world::data::Division;
use crate::world::former::Life;
use crate::world::scouting::dept::Look;
use crate::world::scouting::{camp, combines, satellite};
use crate::world::times::At;
use crate::world::{Person, Stage, World, geo};

/// A staff that has seen a kid on its own field or heard of him from a man
/// it knows weighs an early offer as if it knew his coach this well (0-1;
/// Known is half, `ai::knows`).
pub const HEARD: f64 = 0.6;
/// The high school coaches each man on a staff talks with at its spring
/// clinic.
pub const CLINIC_TALKS: usize = 2;
/// The coaches a head coach talks with in the convention's hallway (the
/// seat's hour, `scenes::coaches::AFCA_HALL`).
pub const HALL: usize = 8;

/// One satellite camp an AI staff works.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Satellite {
    /// The school whose campus it is on.
    pub host: u32,
    pub date: Date,
    pub prog: u32,
    /// The Ground area it is for.
    pub area: u16,
    /// The position groups its men there coach (a bit each,
    /// `Group as usize`).
    pub groups: u16,
    /// How many men it sent.
    pub men: u8,
}

/// Division I: the staffs that hold camps and work the national channels.
fn division_one(w: &World, prog: usize) -> bool {
    matches!(w.programs[prog].division, Division::FBS | Division::FCS)
}

/// The college a coach works for now, when the AI plays it.
fn ai_job(w: &World, coach: u32) -> Option<usize> {
    match w.coaches.get(coach as usize)?.job?.employer {
        Employer::College(p) if ai::ai_program(w, p) => Some(p),
        _ => None,
    }
}

// --- The days -------------------------------------------------------------------------------

/// The channels' days, each evening with the rest of the AI's ground.
pub(crate) fn day(w: &mut World, d: Date) {
    let (y, m, day) = d.parts();
    if (m, day) == (9, 1) || (m, day) == (2, 1) {
        tree(w, d);
    }
    if d == w.dates.spring_semester || d == w.dates.summer_workouts.0 {
        from_away(w, d);
    }
    if d == super::scenes::coaches::afca_day(y) {
        convention(w, d);
    }
    if matches!(m, 2..=5) {
        clinics(w, d);
    }
    if (m, day) == (5, 1) {
        plan_satellites(w, w.dates.season);
    }
}

/// The high school head coaches who played for a man on an AI staff call
/// him (NR3).
fn tree(w: &mut World, d: Date) {
    let mut calls: Vec<(usize, u32, u32)> = Vec::new();
    for f in &w.formers.list {
        let Some(c) = f.coach else { continue };
        let Some((h, _)) = people::coach_school(w, c as usize) else { continue };
        if people::head_coach_of(w, h) != Some(Who::Coach(c)) {
            continue;
        }
        for &m in &f.coached_by {
            if let Some(p) = ai_job(w, m) {
                calls.push((p, m, c));
            }
        }
    }
    for (prog, man, c) in calls {
        ai::old_player(w, man, c, d);
        ai::contact(w, prog, man as usize, c, true, d);
    }
}

/// The players from other states are back from home: the ones who speak up
/// (`from_away::SPEAKS`, by the bond with the coach they are closest to and
/// their mood) bring their old school's name to him, and he calls its head
/// coach (NR5).
fn from_away(w: &mut World, d: Date) {
    let wr: &World = w;
    let calls: Vec<(usize, u32, u32)> = (0..wr.programs.len())
        .into_par_iter()
        .filter(|&prog| ai::ai_program(wr, prog))
        .flat_map_iter(|prog| {
            wr.programs[prog].roster.iter().filter_map(move |&i| {
                let p = wr.people.get(i)?;
                if p.stage != Stage::College || p.college != Some(prog) || p.cal.portal.is_some() {
                    return None;
                }
                if !super::from_away::from_away(wr, prog, i) {
                    return None;
                }
                let Some(Who::Coach(c)) = people::head_coach_of(wr, p.hs) else { return None };
                let id = p.player.id;
                let (step, man) = super::from_away::best_bond(wr, prog, id)?;
                let mood = (1.0 + f64::from(p.mood)).clamp(0.0, 1.0);
                let chance = super::from_away::SPEAKS[step as usize] * mood;
                (super::unit(wr.options.seed, &[0x9A5F, u64::from(id), d.0 as u64]) < chance).then_some((prog, man, c))
            })
        })
        .collect();
    for (prog, man, c) in calls {
        ai::contact(w, prog, man as usize, c, true, d);
    }
}

/// The AFCA convention's hallway (NR8): each Division I head coach talks
/// with the high school coaches there who know him best, then the ones who
/// walk up.
fn convention(w: &mut World, d: Date) {
    let came = super::scenes::coaches::away_crowd(w, super::scenes::coaches::Away::National, d);
    let wr: &World = w;
    let talks: Vec<(usize, usize, u32)> = (0..wr.programs.len())
        .into_par_iter()
        .filter(|&prog| ai::ai_program(wr, prog) && division_one(wr, prog))
        .filter_map(|prog| wr.programs[prog].head_coach.map(|h| (prog, h)))
        .flat_map_iter(|(prog, h)| {
            let mut v: Vec<(Level, f64, u32)> = came
                .iter()
                .filter_map(|&who| match who {
                    Who::Coach(c) => {
                        let pts = [people::Holder::Program(prog as u32), people::Holder::Coach(h as u32)]
                            .into_iter()
                            .filter_map(|x| wr.ground.ai.get(who, x).map(|t| t.points))
                            .fold(0.0, f32::max);
                        let u = super::unit(wr.options.seed, &[0xAFCB, u64::from(c), prog as u64, d.0 as u64]);
                        Some((Level::of(pts), u, c))
                    }
                    _ => None,
                })
                .collect();
            v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.same_cmp(&b.1)).then(a.2.cmp(&b.2)));
            v.truncate(HALL);
            v.into_iter().map(move |x| (prog, h, x.2))
        })
        .collect();
    for (prog, h, c) in talks {
        ai::contact(w, prog, h, c, true, d);
    }
}

/// The Division I staffs' spring clinics (NR8): each on one Saturday of
/// five around the seat's clinic week, its crowd drawn by the name and the
/// miles as yours is, and each man on the staff talks with a few. A coach
/// is at one clinic a Saturday.
fn clinics(w: &mut World, d: Date) {
    if d.weekday() != Weekday::Sat {
        return;
    }
    let Some(mid) = super::scenes::coaches::clinic_day(w, 0, d) else { return };
    // The Saturdays from two weeks before the seat's Friday to two after.
    let week = mid.days_to(d);
    if !(-13..=15).contains(&week) {
        return;
    }
    let slot = (week + 13).div_euclid(7) as u64;
    let year = d.year() as u64;
    let seed = w.options.seed;
    let wr: &World = w;
    let heads: Vec<(u32, (f64, f64))> = wr
        .high_schools
        .iter()
        .enumerate()
        .filter_map(|(h, s)| s.coach.map(|c| (c as u32, areas::school_place(wr, h))))
        .collect();
    let drawn: Vec<(usize, Vec<usize>, Vec<u32>)> = (0..wr.programs.len())
        .into_par_iter()
        .filter(|&prog| ai::ai_program(wr, prog) && division_one(wr, prog))
        .filter(|&prog| super::key(&[seed as u64, 0xC11D, prog as u64, year]) % 5 == slot)
        .map(|prog| {
            let men = road::men(wr, prog);
            let reach = super::scenes::coaches::clinic_miles(camp::draw(wr, &wr.programs[prog]));
            let home = areas::campus(wr, prog);
            let mut pool: Vec<(f64, u32)> = heads
                .iter()
                .filter_map(|&(c, at)| {
                    let pull = (-geo::miles_between(home, at) / reach).same_exp();
                    if pull < 1e-4 {
                        return None;
                    }
                    let u = super::unit(seed, &[0xC11C, u64::from(c), prog as u64, year]).max(1e-12);
                    Some((u.same_ln() / pull, c))
                })
                .collect();
            pool.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
            // Twice as many as it talks with: some are at another clinic.
            pool.truncate(2 * CLINIC_TALKS * men.len());
            (prog, men, pool.into_iter().map(|x| x.1).collect())
        })
        .collect();
    let mut there: HashSet<u32> = HashSet::new();
    for (prog, men, pool) in drawn {
        let mut k = 0;
        for c in pool {
            if k >= CLINIC_TALKS * men.len() {
                break;
            }
            if there.insert(c) {
                ai::contact(w, prog, men[k % men.len()], c, true, d);
                k += 1;
            }
        }
    }
}

// --- The satellite camps --------------------------------------------------------------------

/// The share of staffs that worked camps away from home in a June. Before
/// 2014 it was a few programs' habit (Oklahoma and Oklahoma State worked
/// camps in Dallas and Houston for about ten years, and smaller schools far
/// from talent); Penn State in 2014 and Michigan's tour in 2015 made it
/// everyone's by June 2016. The same programs are always first.
pub fn habit(season: i32) -> f64 {
    match season {
        ..=2012 => 0.1,
        2013 => 0.2,
        2014 => 0.35,
        2015 => 0.6,
        _ => 1.0,
    }
}

/// The one day a school hosts other staffs in a June: a Tuesday, Wednesday
/// or Thursday up to the 25th, its own each year.
pub fn host_day(w: &World, host: usize, season: i32) -> Date {
    let days: Vec<Date> = (1..=satellite::LAST_DAY)
        .map(|d| Date::ymd(season, 6, d))
        .filter(|d| matches!(d.weekday(), Weekday::Tue | Weekday::Wed | Weekday::Thu))
        .collect();
    let u = super::unit(w.options.seed, &[0x5A7E, host as u64, season as u64]);
    days[((u * days.len() as f64) as usize).min(days.len() - 1)]
}

/// Every AI staff picks its satellite camps for June (1 May), by the seat's
/// own rules: its conference's rule book, the areas it values most past its
/// own camp's reach (`satellite::WORTH`, `SAT_MILES`), a host in each, two
/// men, and flights as three weeks' road money pays for.
fn plan_satellites(w: &mut World, season: i32) {
    let table = areas::table();
    let stars = ai::area_stars(w);
    let read = Everyone::read(w);
    let hosts: Vec<Option<usize>> =
        (0..table.len() as u16).into_par_iter().map(|a| satellite::host_for(w, usize::MAX, a)).collect();
    let wr: &World = w;
    let mut new: Vec<Satellite> = (0..wr.programs.len())
        .into_par_iter()
        .filter(|&prog| ai::ai_program(wr, prog) && division_one(wr, prog))
        .filter(|&prog| satellite::rule(season, &wr.programs[prog].conference).away)
        .filter(|&prog| super::unit(wr.options.seed, &[0x5A7F, prog as u64]) < habit(season))
        .flat_map_iter(|prog| {
            let campus = areas::campus(wr, prog);
            let draw = camp::draw(wr, &wr.programs[prog]);
            let value: Vec<f64> =
                (0..table.len()).map(|a| read.worth(wr, prog, &stars[a], table[a].state, table[a].center)).collect();
            let best = value.iter().copied().fold(0.0, f64::max);
            let mut cands: Vec<(f64, usize, usize)> = (0..table.len())
                .filter_map(|a| {
                    let miles = geo::miles_between(campus, table[a].center);
                    let x = value[a] * (1.0 - camp::near(draw, miles));
                    let host = hosts[a]?;
                    (miles > satellite::SAT_MILES && best > 0.0 && x >= satellite::WORTH * best && host != prog)
                        .then_some((x, a, host))
                })
                .collect();
            cands.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
            let mut flights = 3 * road::purse(wr, prog, &[]).flights as usize;
            let mut out: Vec<Satellite> = Vec::new();
            for (_, a, host) in cands {
                if out.len() >= satellite::MOST {
                    break;
                }
                let date = host_day(wr, host, season);
                if out.iter().any(|s| s.host as usize == host || s.date == date) {
                    continue;
                }
                let men = men_for(wr, prog, a as u16, season);
                if men.is_empty() {
                    break;
                }
                if areas::trip(campus, table[a].center).flight() {
                    if flights < men.len() {
                        continue;
                    }
                    flights -= men.len();
                }
                let groups = satellite::groups(wr, prog, &men)
                    .iter()
                    .enumerate()
                    .filter(|x| x.1.is_some())
                    .fold(0u16, |s, x| s | 1 << x.0);
                out.push(Satellite {
                    host: host as u32,
                    date,
                    prog: prog as u32,
                    area: a as u16,
                    groups,
                    men: men.len() as u8,
                });
            }
            out
        })
        .collect();
    let sats = &mut w.ground.ai.satellites;
    sats.retain(|s| s.date.year() >= season - 2 && s.date.year() < season);
    sats.append(&mut new);
    sats.sort_unstable();
}

/// The men a staff sends to a satellite camp: its man on the area, then its
/// position coaches in turn, another pair in each area.
fn men_for(w: &World, prog: usize, area: u16, season: i32) -> Vec<u32> {
    let p = &w.programs[prog];
    let mut men: Vec<u32> =
        ai::beats_of(w, prog).iter().filter(|b| b.areas.contains(&area)).map(|b| b.man).take(1).collect();
    let mut rest: Vec<(f64, u32)> = p
        .position_coaches
        .iter()
        .flatten()
        .map(|&c| (super::unit(w.options.seed, &[0x5A80, c as u64, area as u64, season as u64]), c as u32))
        .collect();
    rest.sort_by(|a, b| a.0.same_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_, c) in rest {
        if !men.contains(&c) {
            men.push(c);
        }
    }
    men.truncate(satellite::MEN);
    men
}

/// The satellite camps AI staffs work on a day, by host.
fn today(w: &World, d: Date) -> Vec<(usize, Vec<Satellite>)> {
    let mut out: Vec<(usize, Vec<Satellite>)> = Vec::new();
    for s in w.ground.ai.satellites.iter().filter(|s| s.date == d) {
        match out.last_mut() {
            Some((h, v)) if *h == s.host as usize => v.push(*s),
            _ => out.push((s.host as usize, vec![*s])),
        }
    }
    out
}

/// A June day's satellite camps: the kids who come are measured and timed
/// on the host's gates, and every staff there has seen the ones in its
/// men's groups (`Heard`).
pub(crate) fn satellites_day(w: &mut World, d: Date) {
    let sites: Vec<camp::Guests> = today(w, d)
        .into_iter()
        .map(|(host, v)| camp::Guests {
            host,
            staffs: v
                .iter()
                .map(|s| {
                    let prog = s.prog as usize;
                    (prog, satellite::presence(w, prog, s.men as usize))
                })
                .collect(),
        })
        .collect();
    if sites.is_empty() {
        return;
    }
    for (i, host) in camp::guests(w, d, &sites) {
        crate::world::times::satellite_camp(w, i, host, d);
    }
}

// --- What a staff hears about one kid ---------------------------------------------------------

/// The programs whose men saw a kid at a June camp in the last recruiting
/// year: the schools he camped at, and the AI staffs who worked one of
/// those camps with a man in his group. Sorted, each once.
pub fn camped(w: &World, p: &Person, today: Date) -> Vec<u16> {
    let sats = &w.ground.ai.satellites;
    let group = 1u16 << Group::of(p.player.position) as usize;
    let mut out: Vec<u16> = Vec::new();
    let mut last = None;
    for t in w.times.of(p.player.id) {
        let At::Camp(host) = t.at else { continue };
        if t.date.days_to(today) > LIST_DAYS || last == Some((host, t.date)) {
            continue;
        }
        last = Some((host, t.date));
        out.push(host);
        let from = sats.partition_point(|s| (s.host, s.date) < (host as u32, t.date));
        out.extend(
            sats[from..]
                .iter()
                .take_while(|s| s.host == host as u32 && s.date == t.date)
                .filter(|s| s.groups & group != 0)
                .map(|s| s.prog as u16),
        );
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// What every staff's people have heard, read once for a signing stage.
pub struct Heard {
    today: Date,
    /// The programs told about a kid by a man off the field (his 7v7
    /// director, his trainer, his junior college's coach), by person index.
    told: HashMap<usize, Vec<u16>>,
    /// The kids at the top of a posted combine sheet.
    sheet: HashSet<usize>,
}

impl Heard {
    pub fn read(w: &World, today: Date) -> Heard {
        let mut told: HashMap<usize, Vec<u16>> = HashMap::new();
        sheets(w, &mut told);
        junior_colleges(w, &mut told);
        Heard { today, told, sheet: posted(w, today) }
    }

    /// The programs that know a kid, sorted: who saw him camp, and who was
    /// told.
    pub fn of(&self, w: &World, i: usize) -> Vec<u16> {
        let mut v = camped(w, &w.people[i], self.today);
        if let Some(t) = self.told.get(&i) {
            v.extend(t);
            v.sort_unstable();
            v.dedup();
        }
        v
    }

    /// His numbers stood out on a posted combine sheet.
    pub fn posted(&self, i: usize) -> bool {
        self.sheet.contains(&i)
    }
}

/// The 7v7 directors' and trainers' sheets (NR6): each goes to the college
/// he played for and to the men who coached him, wherever they work now.
fn sheets(w: &World, told: &mut HashMap<usize, Vec<u16>>) {
    let men: Vec<(Who, Vec<u16>)> = w
        .formers
        .list
        .iter()
        .filter_map(|f| {
            let who = match f.life {
                Life::Camp => Who::SevenOnSeven(f.id),
                Life::Trainer => Who::Trainer(f.id),
                _ => return None,
            };
            let mut v: Vec<u16> = f.colleges.iter().map(|c| c.0).collect();
            v.extend(f.coached_by.iter().filter_map(|&m| ai_job(w, m)).map(|p| p as u16));
            v.sort_unstable();
            v.dedup();
            (!v.is_empty()).then_some((who, v))
        })
        .collect();
    let list: Vec<Who> = men.iter().map(|m| m.0).collect();
    let mut kids = people::kids_of(w, &list);
    for (who, to) in men {
        let Some(mut v) = kids.remove(&who) else { continue };
        v.sort_by_key(|&i| (std::cmp::Reverse(w.people[i].stars), w.people[i].player.id));
        v.truncate(super::circuit::SHEET);
        for i in v {
            told.entry(i).or_default().extend(&to);
        }
    }
}

/// A junior college coach calls the staffs his players went to (NR4): the
/// ones his standing with them reaches Known.
fn junior_colleges(w: &World, told: &mut HashMap<usize, Vec<u16>>) {
    let juco = |j: usize| w.programs.get(j).is_some_and(|p| p.division == Division::JUCO);
    // Each program with a junior college's players on its roster.
    let pairs: Vec<(usize, u16)> = (0..w.programs.len())
        .into_par_iter()
        .filter(|&prog| w.programs[prog].plays(w.year) && !juco(prog))
        .flat_map_iter(|prog| {
            let mut from: Vec<usize> = w.programs[prog]
                .roster
                .iter()
                .filter_map(|&i| w.people.get(i))
                .flat_map(|q| q.path.iter().copied().filter(|&j| juco(j)))
                .collect();
            from.sort_unstable();
            from.dedup();
            from.into_iter()
                .filter(move |&j| movers::pipeline_points(w, prog, j) >= Level::Known.floor())
                .map(move |j| (j, prog as u16))
        })
        .collect();
    let mut to: HashMap<usize, Vec<u16>> = HashMap::new();
    for (j, prog) in pairs {
        to.entry(j).or_default().push(prog);
    }
    for j in (0..w.programs.len()).filter(|&j| juco(j)) {
        let Some(v) = to.get(&j) else { continue };
        for &i in &w.programs[j].roster {
            if w.people.get(i).is_some_and(|q| q.college == Some(j) && movers::mover(w, q)) {
                told.entry(i).or_default().extend(v);
            }
        }
    }
}

/// The kids whose numbers top a posted combine sheet of the last
/// recruiting year (NR11): the ones a personnel staff pulls film on.
fn posted(w: &World, today: Date) -> HashSet<usize> {
    let mut by_day: std::collections::BTreeMap<Date, Vec<usize>> = Default::default();
    for (&id, marks) in &w.times.marks {
        let Some(i) = crate::world::folk::person(w, id) else { continue };
        for m in marks.iter().filter(|m| m.date.days_to(today) <= LIST_DAYS) {
            by_day.entry(m.date).or_default().push(i);
        }
    }
    let days: Vec<(Date, Vec<usize>)> = by_day.into_iter().collect();
    days.par_iter()
        .flat_map_iter(|(d, kids)| combines::sheet_order(w, kids, *d, Look::Now).into_iter().take(combines::FILM))
        .collect()
}
