//! Satellite camps (national recruiting NR10,
//! `docs/design/national-recruiting.md`, "NR10: satellite camps"): in June
//! your staff works a one-day camp at another school's campus in a talent
//! area your own camp doesn't reach, a guest beside the host's staff. Any
//! kid near it may come, drawn by your name as far as your men there carry
//! it, and
//! every camper is measured and timed on the host's gates. The men you send
//! coach their own groups, read the walk-ups there by their own eye, and
//! the ones they stop for come to you in one letter that night as leads.
//!
//! The rule book (`rule`), as real college football's has run:
//! - Before June 2016 the SEC and the ACC kept their coaches to camps in
//!   their own state or within 50 miles of campus; every other conference's
//!   could work any camp, anywhere, in two 15-day windows in June and July.
//! - The NCAA banned satellite camps on 8 April 2016 and its Board rescinded
//!   the ban on 28 April; the ACC dropped its own ban the same day and the
//!   SEC at the end of May, so June 2016 was open to everyone.
//! - From the April 2017 package a staff works camps on 10 days of its
//!   choosing in June and July, its own camps included, and only on a
//!   college's campus or at facilities it uses for practice or games (no
//!   more camps at high schools or a third party's site). The game reads it
//!   from June 2017 (proposed, not confirmed: the package's other parts took
//!   effect by 1 August 2017).
//!
//! Your staff plans them on 1 May with your own camp dates (`plan`): the
//! areas the coordinator's map reads best (NR1, `pull::read`) past where
//! your own camp draws, a host in each, a weekday each, and the men. You
//! can add one for any area and drop any (`add`, `drop`).
//!
//! AI staffs work them by the same rules (`ground::channels`, NR15). Every
//! size here is the build's pick, proposed, not confirmed.

use crate::same::Same;
use serde::{Deserialize, Serialize};

use super::camp::{self, Site};
use super::readers::{self, COACH, PERSONNEL, Staff};
use super::{Kind, dept};
use crate::calendar::{Date, Weekday};
use crate::numbers::num;
use crate::world::coach::Group;
use crate::world::data::Division;
use crate::world::desk::Head;
use crate::world::folk::Team;
use crate::world::ground::{areas, leads, staff::beats, staff::pull};
use crate::world::{World, geo};

/// An area's center this far from your campus or nearer is your own
/// camp's to draw: the biggest name's pull halves at 150 miles (`camp::HALF`).
pub const SAT_MILES: f64 = 150.0;
/// The most miles from an area's center to its host's campus.
pub const HOST_MILES: f64 = 60.0;
/// An area is worth a day away when what your own camp leaves of it is
/// worth this part of the best area on the coordinator's map.
pub const WORTH: f64 = 0.3;
/// The most satellite camps your staff plans in a June, and the men it
/// sends to each: a coordinator's pair (Penn State two or three a June,
/// 2024-25; Michigan more than 30 events in 2016, before the 10-day rule).
pub const MOST: usize = 3;
pub const MEN: usize = 2;
/// The last day of June a satellite camp is held: the official visits'
/// weekends and the summer dead period take the rest.
pub(crate) const LAST_DAY: u32 = 25;
/// Keeps the satellite's draws apart from your own camp's.
const SALT: u64 = 0x5A7E_0010;

/// One satellite camp your staff works.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Satellite {
    /// The program it is for (yours).
    pub program: u32,
    pub date: Date,
    /// The school whose campus it is on.
    pub host: u32,
    /// The Ground area it is for.
    pub area: u16,
    /// The coaches you send (coach indexes), the lead first.
    pub men: Vec<u32>,
    /// You added it yourself; else your staff planned it.
    #[serde(default)]
    pub by_you: bool,
    /// After the day: the kids who came and the ones your men stopped for.
    #[serde(default)]
    pub done: Option<(u32, u32)>,
}

/// What the rule book lets a program's staff do at other schools' camps in
/// a June.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    /// It may work a camp far from campus at all.
    pub away: bool,
    /// Camp days in June and July, its own camps included.
    pub days: usize,
    /// Only on a college's campus.
    pub campus_only: bool,
}

/// The rule book for a June (see the module's notes).
pub fn rule(season: i32, conference: &str) -> Rule {
    match season {
        ..=2015 => Rule { away: !matches!(conference, "SEC" | "ACC"), days: 30, campus_only: false },
        2016 => Rule { away: true, days: 30, campus_only: false },
        _ => Rule { away: true, days: 10, campus_only: true },
    }
}

/// The rule for your program this June.
fn rule_for(w: &World, prog: usize, season: i32) -> Rule {
    rule(season, &w.programs[prog].conference)
}

/// A satellite camp's place and pull (`camp::Site`): the host's campus,
/// your name, and the part of your staff that works it. A kid comes to it
/// to be seen by your men, so your name counts by the share of the staff
/// you'd have at your own camp who are there (`presence`): two men of
/// eleven are a guest's table at another school's camp, not your camp. The
/// host's own campers, who come for the host, are not read (its offers
/// still warm a kid to its campus, `camp::odds_at`).
fn site(w: &World, s: &Satellite) -> Site {
    let host = s.host as usize;
    let h = &w.programs[host];
    let prog = s.program as usize;
    Site {
        campus: geo::campus(h.state, &h.city),
        draw: camp::draw(w, &w.programs[prog]),
        presence: presence(w, prog, s.men.len()),
        host,
    }
}

/// The part of your camp's staff a satellite camp has (0-1): its men over
/// your on-field coaches (the head coach, the coordinators and the position
/// coaches), a staff counted as five at least. Proposed, not confirmed.
pub fn presence(w: &World, prog: usize, men: usize) -> f64 {
    let p = &w.programs[prog];
    let mut staff: Vec<usize> = [p.head_coach, p.oc, p.dc].into_iter().flatten().collect();
    staff.extend(p.position_coaches.iter().flatten());
    staff.sort_unstable();
    staff.dedup();
    (men as f64 / staff.len().max(5) as f64).clamp(0.0, 1.0)
}

/// The school that would hold your camp in an area: the nearest college
/// outside the power conferences within `HOST_MILES` of its center (a
/// Group of Five, FCS or Division II or III school's campus, as Kennesaw
/// State, Georgia State, Wayne State and Valdosta State have been).
pub fn host_for(w: &World, prog: usize, area: u16) -> Option<usize> {
    let c = areas::area(area).center;
    let year = w.year;
    (0..w.programs.len())
        .filter(|&j| j != prog)
        .filter(|&j| {
            let p = &w.programs[j];
            p.plays(year)
                && !p.power_conference(year)
                && matches!(p.division, Division::FBS | Division::FCS | Division::D2 | Division::D3)
        })
        .map(|j| (geo::miles_between(c, areas::campus(w, j)), j))
        .filter(|x| x.0 <= HOST_MILES)
        .min_by(|a, b| a.0.same_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|x| x.1)
}

/// What an area is worth for a satellite camp: the coordinator's read of
/// it (talent at your class's needs times your pull, NR1) times the part
/// your own camp doesn't reach. None inside `SAT_MILES`.
fn worth(w: &World, prog: usize, read: &pull::Read, area: u16) -> Option<f64> {
    let miles = geo::miles_between(areas::campus(w, prog), areas::area(area).center);
    if miles <= SAT_MILES {
        return None;
    }
    let draw = camp::draw(w, &w.programs[prog]);
    Some(read.value.get(area as usize).copied().unwrap_or(0.0) * (1.0 - camp::near(draw, miles)))
}

/// Every area worth a satellite camp with a host in it, best first: (area,
/// host, worth).
pub fn candidates(w: &World, prog: usize) -> Vec<(u16, usize, f64)> {
    let read = pull::read(w, prog);
    let best = read.value.iter().copied().fold(0.0, f64::max);
    let mut v: Vec<(u16, usize, f64)> = (0..areas::table().len() as u16)
        .filter_map(|a| {
            let x = worth(w, prog, &read, a)?;
            (best > 0.0 && x >= WORTH * best).then_some(())?;
            Some((a, host_for(w, prog, a)?, x))
        })
        .collect();
    v.sort_by(|a, b| b.2.same_cmp(&a.2).then(a.0.cmp(&b.0)));
    v
}

/// This June's satellite camps for your program, first to last.
pub fn this_june(w: &World, prog: usize, season: i32) -> Vec<&Satellite> {
    let mut v: Vec<&Satellite> =
        w.scouting.dept.satellites.iter().filter(|s| s.program as usize == prog && s.date.year() == season).collect();
    v.sort_by_key(|s| s.date);
    v
}

/// The camp days the rule book leaves you this June after your own camps
/// and the satellites planned.
pub fn days_left(w: &World, prog: usize, season: i32) -> usize {
    let r = rule_for(w, prog, season);
    r.days.saturating_sub(camp::dates(w, prog, season).len() + this_june(w, prog, season).len())
}

/// The weekdays a satellite camp can take this June: Tuesday to Thursday
/// from the first of June to the 25th, not one of your own camp dates or a
/// satellite's already.
pub fn free_dates(w: &World, prog: usize, season: i32) -> Vec<Date> {
    let own = camp::dates(w, prog, season);
    let taken: Vec<Date> = this_june(w, prog, season).iter().map(|s| s.date).collect();
    (1..=LAST_DAY)
        .map(|d| Date::ymd(season, 6, d))
        .filter(|d| matches!(d.weekday(), Weekday::Tue | Weekday::Wed | Weekday::Thu))
        .filter(|d| !own.contains(d) && !taken.contains(d) && *d > w.today)
        .collect()
}

/// The flights your road money pays for over June's weeks (`road::purse`),
/// less the ones the satellites planned take.
fn flights_left(w: &World, prog: usize, season: i32) -> usize {
    let weeks = 3;
    let all = weeks * crate::world::ground::week::road::purse(w, prog, &[]).flights as usize;
    let used: usize = this_june(w, prog, season)
        .iter()
        .filter(|s| areas::trip_to_area(w, prog, s.area).flight())
        .map(|s| s.men.len())
        .sum();
    all.saturating_sub(used)
}

/// The men your staff sends to an area: its man on the map (or the one who
/// recruits its state), then the position coaches whose groups hold the
/// most kids on your board there, then the rest of the position coaches in
/// group order.
pub fn men_for(w: &World, prog: usize, area: u16, most: usize) -> Vec<u32> {
    let p = &w.programs[prog];
    let mut men: Vec<usize> = Vec::new();
    let a = areas::area(area);
    if let Some(m) = beats::on_area(w, prog, area).first().copied().or_else(|| dept::area_coach(w, prog, a.state as u8))
    {
        men.push(m);
    }
    let mut groups = vec![0usize; Group::ALL.len()];
    let by = areas::schools_by_area(w);
    let schools = by.get(area as usize).cloned().unwrap_or_default();
    for i in dept::watch(w, prog) {
        if schools.contains(&w.people[i].hs) {
            groups[Group::of(w.people[i].player.position) as usize] += 1;
        }
    }
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by(|&x, &y| groups[y].cmp(&groups[x]).then(x.cmp(&y)));
    for g in order {
        if let Some(c) = p.position_coaches[g]
            && !men.contains(&c)
        {
            men.push(c);
        }
    }
    let you = readers::you(w);
    men.retain(|&c| Some(c) != you);
    men.truncate(most);
    men.into_iter().map(|c| c as u32).collect()
}

/// Camp sign-up opens (1 May): your staff plans this June's satellite
/// camps, after your own dates (`camp::plan`). The ones you added stay.
pub(crate) fn plan(w: &mut World, prog: usize, season: i32) {
    w.scouting.dept.satellites.retain(|s| s.date.year() >= season && (s.by_you || s.date.year() > season));
    if !rule_for(w, prog, season).away {
        return;
    }
    let cands = candidates(w, prog);
    for (area, host, _) in cands {
        if this_june(w, prog, season).len() >= MOST || days_left(w, prog, season) == 0 {
            break;
        }
        if this_june(w, prog, season).iter().any(|s| s.area == area || s.host as usize == host) {
            continue;
        }
        let flies = areas::trip_to_area(w, prog, area).flight();
        if flies && flights_left(w, prog, season) < MEN {
            continue;
        }
        let Some(&date) = free_dates(w, prog, season).first() else { break };
        let men = men_for(w, prog, area, MEN);
        if men.is_empty() {
            break;
        }
        w.scouting.dept.satellites.push(Satellite {
            program: prog as u32,
            date,
            host: host as u32,
            area,
            men,
            by_you: false,
            done: None,
        });
    }
}

/// You add a satellite camp for an area: its host, the first free weekday
/// and your staff's men for it.
pub fn add(w: &mut World, area: u16) -> Result<String, String> {
    let Some(Staff::Program(prog)) = readers::seat_staff(w) else {
        return Err("Satellite camps are a college staff's.".into());
    };
    Team::to_run(w, "Where the staff works camps")?;
    let season = w.dates.season;
    if !rule_for(w, prog, season).away {
        return Err("Your conference keeps its coaches to camps in your state or within 50 miles.".into());
    }
    if w.today > Date::ymd(season, 6, LAST_DAY) {
        return Err("This June's camps are over.".into());
    }
    if (area as usize) >= areas::table().len() {
        return Err("No such area.".into());
    }
    if this_june(w, prog, season).iter().any(|s| s.area == area && s.done.is_none()) {
        return Err("Your staff already works a camp there this June.".into());
    }
    if days_left(w, prog, season) == 0 {
        return Err(format!(
            "The rule book gives you {} camp days in June and July, and your camps take them all.",
            rule_for(w, prog, season).days
        ));
    }
    let host = host_for(w, prog, area).ok_or("No college in that area holds a camp you could work.")?;
    let date = *free_dates(w, prog, season).first().ok_or("No weekday is free for it this June.")?;
    let men = men_for(w, prog, area, MEN);
    if men.is_empty() {
        return Err("You have no coach to send.".into());
    }
    let words = format!(
        "{} at {} ({}) on {}.",
        names(w, &men),
        w.program_name(host),
        areas::area(area).name,
        crate::calendar::date_words(date)
    );
    w.scouting.dept.satellites.push(Satellite {
        program: prog as u32,
        date,
        host: host as u32,
        area,
        men,
        by_you: true,
        done: None,
    });
    Ok(words)
}

/// You call off a satellite camp still ahead.
pub fn drop(w: &mut World, date: Date) -> Result<String, String> {
    let Some(Staff::Program(prog)) = readers::seat_staff(w) else {
        return Err("Satellite camps are a college staff's.".into());
    };
    Team::to_run(w, "Where the staff works camps")?;
    let k = w
        .scouting
        .dept
        .satellites
        .iter()
        .position(|s| s.program as usize == prog && s.date == date && s.done.is_none() && s.date > w.today)
        .ok_or("No satellite camp ahead on that day.")?;
    let s = w.scouting.dept.satellites.remove(k);
    Ok(format!("Called off: {} on {}.", w.program_name(s.host as usize), crate::calendar::date_words(s.date)))
}

/// The coaches' names: "Reed and Hudson".
pub fn names(w: &World, men: &[u32]) -> String {
    let v: Vec<String> =
        men.iter().filter_map(|&c| w.coaches.get(c as usize)).map(|c| last(&c.name).to_string()).collect();
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]),
    }
}

fn last(name: &str) -> &str {
    crate::world::names::surname_of(name)
}

/// The kids expected at a satellite camp (people index, chance), for the
/// screens and the measure.
pub fn expected(w: &World, s: &Satellite) -> Vec<(usize, f64)> {
    camp::odds_at(w, s.program as usize, s.date.year(), &site(w, s))
}

/// The groups each man coaches at the camp: his own room's, and for a man
/// with no room of his own (a coordinator, the head coach) the groups no
/// other man there covers. (man, groups).
pub(crate) fn groups(w: &World, prog: usize, men: &[u32]) -> Vec<Option<u32>> {
    let p = &w.programs[prog];
    let mut by: Vec<Option<u32>> =
        (0..Group::ALL.len()).map(|g| p.position_coaches[g].map(|c| c as u32).filter(|c| men.contains(c))).collect();
    let free: Vec<u32> = men.iter().copied().filter(|m| !by.contains(&Some(*m))).collect();
    if !free.is_empty() {
        for (k, slot) in by.iter_mut().filter(|s| s.is_none()).enumerate() {
            *slot = Some(free[k % free.len()]);
        }
    }
    by
}

/// A satellite camp's day: every camper measured and timed on the host's
/// gates, the kids you work seen by your men, the walk-ups in your men's
/// groups read by their eyes, one letter.
pub(crate) fn day(w: &mut World, prog: usize, d: Date) {
    let todays: Vec<Satellite> = w
        .scouting
        .dept
        .satellites
        .iter()
        .filter(|s| s.program as usize == prog && s.date == d && s.done.is_none())
        .cloned()
        .collect();
    for s in todays {
        let (n, flagged) = one(w, prog, &s, d);
        if let Some(x) = w.scouting.dept.satellites.iter_mut().find(|x| x.program == s.program && x.date == d) {
            x.done = Some((n as u32, flagged as u32));
        }
    }
}

fn one(w: &mut World, prog: usize, s: &Satellite, d: Date) -> (usize, usize) {
    let host = s.host as usize;
    let st = site(w, s);
    let kids = camp::campers_at(w, prog, d, &st);
    if kids.is_empty() {
        letter(w, prog, s, d, &kids, 0, 0, &[]);
        return (0, 0);
    }
    let board: std::collections::HashSet<usize> = dept::watch(w, prog).into_iter().collect();
    let by = groups(w, prog, &s.men);
    let lead = s.men.first().map_or(PERSONNEL, |&c| COACH + c);
    let mut walk_ups: Vec<(usize, u32)> = Vec::new();
    let mut watched: Vec<(usize, u32)> = Vec::new();
    let mut ours = 0;
    for &i in &kids {
        let q = &w.people[i];
        let (id, kicker) = (q.player.id, q.player.position.is_specialist());
        if !kicker {
            crate::world::times::satellite_camp(w, i, host, d);
        }
        let man = by[Group::of(w.people[i].player.position) as usize].map(|c| COACH + c);
        if board.contains(&i) || leads::lead(w, id).is_some_and(|l| l.live()) {
            ours += 1;
            dept::add(w, id, man.unwrap_or(lead), Kind::Camp, d);
        } else {
            walk_ups.push((i, man.unwrap_or(lead)));
            if let Some(m) = man {
                dept::file(w, id, m, Kind::Camp, d);
                watched.push((i, m));
            }
        }
    }
    camp::coaches(w, prog, &walk_ups, d);
    let most = (camp::FLAGS_EACH * s.men.len()).min(camp::FLAGS);
    let flags = camp::watch_groups(w, prog, &watched, d, most);
    letter(w, prog, s, d, &kids, ours, walk_ups.len(), &flags);
    (kids.len(), flags.len())
}

/// The night's letter from the man who led it: where, how many came and
/// from where, how many were yours and how many nobody has offered, then
/// the kids your men stopped for, each a lead.
#[allow(clippy::too_many_arguments)]
fn letter(
    w: &mut World,
    prog: usize,
    s: &Satellite,
    d: Date,
    kids: &[usize],
    ours: usize,
    walked: usize,
    flags: &[camp::Flag],
) {
    if w.career.is_none() {
        return;
    }
    let lead = s.men.first().and_then(|&c| w.coaches.get(c as usize));
    let staff = readers::personnel(w, prog);
    let (name, job) = match lead {
        Some(c) => (c.name.clone(), readers::college_job(w, prog, s.men[0] as usize)),
        None => match staff.first() {
            Some(p) => (p.name.clone(), crate::text::upper_first(p.job).to_string()),
            None => return,
        },
    };
    let key = readers::staff_key(Staff::Program(prog)) ^ SALT ^ s.host as u64;
    let host = w.program_name(s.host as usize).to_string();
    let place = areas::area(s.area).name;
    let ids: Vec<u32> = kids.iter().map(|&i| w.people[i].player.id).collect();
    let n = kids.len();
    let mut open = format!(
        "We worked {host}'s camp in {place} today: {} {} measured and timed {}.",
        num(n as i64),
        if n == 1 { "kid" } else { "kids" },
        camp::from_words(w, prog, &ids)
    );
    if n == 0 {
        open = format!("We worked {host}'s camp in {place} today. Nobody came out who interests us.");
    }
    if s.men.len() > 1 {
        open.push_str(&format!(" {} worked it.", names(w, &s.men)));
    }
    if ours > 0 {
        open.push_str(&format!(
            " {} {} on our board or our leads.",
            num(ours as i64),
            if ours == 1 { "was" } else { "were" }
        ));
    }
    let nobody = kids
        .iter()
        .filter(|&&i| {
            let c = &w.people[i].cal;
            c.offers.is_empty() && c.early_offers.is_empty()
        })
        .count();
    if walked > 0 && nobody == n && n > 1 {
        open.push_str(" None of them has an offer from anyone.");
    } else if walked > 0 && nobody > 0 {
        open.push_str(&format!(
            " {} of them {} no offer from anyone.",
            num(nobody as i64),
            if nobody == 1 { "has" } else { "have" }
        ));
    }
    let mut body = vec![open];
    let found = camp::flag_lines(w, prog, d, flags, (&name, key), leads::How::Satellite, &mut body);
    let on_leads = leads::seat(w) == Some(prog);
    let subject = match found.len() {
        0 => {
            if walked > 0 {
                body.push("Nobody who walked up in our groups stood out at our level.".into());
            }
            format!("Satellite camp: {} kids at {host}", num(n as i64))
        }
        k => {
            if on_leads {
                body.push(if k == 1 { "He's on your leads." } else { "They're on your leads." }.into());
            }
            format!(
                "Satellite camp: {} kids at {host}, and {} to look at",
                num(n as i64),
                if k == 1 { "one".to_string() } else { k.to_string() }
            )
        }
    };
    let mut m =
        crate::world::storylines::credit::mail(w, &format!("nr10camp{}", d.0), Head::Email, name.clone(), job, subject);
    m.body = body;
    m.sign = name;
    m.keys = 1 << 2;
    m.about = found.first().map(|&id| (0, id));
    m.count = n as u32;
    m.ids = found;
    m.minute = 19 * 60;
    crate::world::storylines::credit::send(w, m);
}
