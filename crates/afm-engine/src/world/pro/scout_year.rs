//! The scouting year on its real days (`docs/design/nfl-ground.md`, lane
//! NF1), for all 32 clubs: the spring meetings open the next class in May,
//! the area scouts film their lists in June and July, the school calls run
//! from mid August to the end of November, the cross-checks from November
//! to mid December, and the spring's workouts, second looks and top-30
//! visits a few a week from the first pro day to the deadline.
//!
//! The work is what it was when a fall landed in one evening: the same
//! calls, second looks and visits, now each on its own day. A summer film
//! look and the fall call it leads to are one report (`folded`), so no club
//! knows more on draft morning than before.
//!
//! The plan (`ScoutYear`) books by post, not by man: a scout hired in
//! January takes over the week his post had booked. The days, weeks and
//! shares are Claude's, proposed, not confirmed.

use crate::same::Same;
use std::collections::HashSet;

use super::scouts::{self, DC, GM, HC, Look, LookKind, OC, Role, Scout};
use crate::calendar::{Date, Weekday, YearDates};
use crate::world::coach::Group;
use crate::world::data::Division;
use crate::world::scouting::own::{self as own_side, Service};
use crate::world::scouting::predraft;
use crate::world::scouting::public::Window;
use crate::world::scouting::readers;
use crate::world::{Stage, World};

/// The scouting year of one draft: what is planned and what is done.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ScoutYear {
    /// The draft it leads to.
    pub draft: i32,
    /// The spring lists of rising seniors, by player id, sorted: National,
    /// BLESTO, and a club's own from last December's read.
    lists: [Vec<u32>; 3],
    /// What an unlisted senior must look like (`scouts::FallList`), read
    /// again each Monday of the calls.
    bars: (f64, f64),
    /// What each rising senior has done as a board number, by player id,
    /// while the combined draft grade is on: what a scout's eye starts from.
    /// Read with the bars.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    records: Vec<(u32, f64)>,
    /// Each area scout's calls, set on August 1.
    routes: Vec<Route>,
    /// Single looks with their day, in the order they were booked.
    booked: Vec<Booked>,
    /// Who has had each second look, by club: the fall's, then the spring's.
    picked: Vec<Picked>,
    summer: bool,
    routed: bool,
    /// Weeks of cross-checks and of the spring already booked.
    fall_weeks: u8,
    spring_weeks: u8,
    /// The draft just held, until the next class opens: on its last evening
    /// the clubs already work toward the next one.
    #[serde(default)]
    pub(crate) held: i32,
}

impl ScoutYear {
    /// The days between a draft and the next class's opening.
    pub(crate) fn after(draft: i32) -> ScoutYear {
        ScoutYear { held: draft, ..Default::default() }
    }
}

/// An area scout's fall: the schools in the order he gets to them.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Route {
    club: u8,
    scout: u8,
    stops: Vec<u16>,
    /// The booked days gone by, and the stops made.
    days: u16,
    made: u16,
    /// Days he spent on your assignments, each a call he won't make.
    away: u16,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Booked {
    date: Date,
    id: u32,
    club: u8,
    who: u8,
    kind: LookKind,
    /// A visit from your own list, called off if you take him off it.
    #[serde(default)]
    listed: bool,
}

/// The players each job at a club has picked this fall or this spring.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct Picked {
    national: Vec<u32>,
    second: Vec<u32>,
    director: Vec<u32>,
    gm: Vec<u32>,
    coordinators: Vec<u32>,
    coach: Vec<u32>,
    visits: Vec<u32>,
}

/// The first and last day of the fall's school calls (real: schools open
/// practice to scouts from August camp to Thanksgiving week).
const CALLS: ((u32, u32), (u32, u32)) = ((8, 15), (11, 29));
/// The fall's cross-checks run six weeks from the first Monday on or after
/// November 9.
const CROSS_START: (u32, u32) = (11, 9);
const CROSS_WEEKS: usize = 6;
/// How many of a club's own list get each second look: a national scout, a
/// second opinion, the director; in spring also the GM, the coordinators
/// and the head coach.
const FALL: [usize; 3] = [150, 60, 80];
const SPRING: [usize; 3] = [100, 40, 60];
const SPRING_GM: usize = 40;
const SPRING_COORDINATORS: usize = 100;
const SPRING_COACH: usize = 30;

/// The fall's first and last day of school calls.
pub(crate) fn calls(season: i32) -> (Date, Date) {
    (Date::ymd(season, CALLS.0.0, CALLS.0.1), Date::ymd(season, CALLS.1.0, CALLS.1.1))
}

/// The day the next class opens at the clubs: the spring meetings, from the
/// second Monday after the draft (real: National and BLESTO meet in May).
pub(crate) fn opens(last_draft: Date) -> Date {
    last_draft.add(2).on_or_after(Weekday::Mon).add(7)
}

/// Whether the clubs film the coming class on this day of the summer: June,
/// and the last weeks of July after the break.
pub(crate) fn summer_film(d: Date) -> bool {
    let (_, m, day) = d.parts();
    (m == 6 && day >= 2) || (m == 7 && day >= 20)
}

/// Whether a scout can be sent to a campus: from the first of the fall's
/// calls through December. The rest of the year he works from film.
pub(crate) fn campus(d: Date) -> bool {
    let (_, m, day) = d.parts();
    m >= 9 || (m, day) >= CALLS.0
}

/// Whether the clubs' files are open on the coming draft's class today:
/// from the spring meetings on.
pub(crate) fn open(w: &World) -> bool {
    w.scouting.nfl_year.draft == scouts::coming_draft(w)
}

/// Whether a summer film look is part of a school call he has made since:
/// a scout's film before his call and the call itself are one report.
pub(crate) fn folded(l: &Look, looks: &[Look]) -> bool {
    in_summer(l.kind == LookKind::Film, l.date)
        && looks.iter().any(|x| x.who == l.who && x.kind == LookKind::School && leads_to(l.date, x.date))
}

/// A film look from the spring meetings to the end of July.
pub(crate) fn in_summer(film: bool, d: Date) -> bool {
    film && matches!(d.month(), 5..=7)
}

/// Whether a summer look and a school call are the same scouting year's.
pub(crate) fn leads_to(summer: Date, call: Date) -> bool {
    call > summer && call.0 - summer.0 < 220
}

fn weekdays(from: Date, to: Date) -> Vec<Date> {
    (from.0..=to.0).map(Date).filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun)).collect()
}

/// Day `j` of `n` spread evenly over `days`.
fn spread(days: &[Date], j: usize, n: usize) -> Date {
    days[(j * days.len() / n.max(1)).min(days.len() - 1)]
}

/// The day's work (called each day with the scouting work, for every club).
pub(crate) fn day(w: &mut World, d: Date) {
    if w.clubs.is_empty() || w.nfl.is_empty() {
        return;
    }
    let draft = scouts::coming_draft(w);
    let season = draft - 1;
    if w.scouting.nfl_year.draft != draft {
        let last = if w.year == season { w.dates.draft[2].date } else { YearDates::new(season).draft[2].date };
        if d < opens(last) {
            return;
        }
        begin(w, draft, last);
    }
    if !w.scouting.nfl_year.summer && d >= Date::ymd(season, 6, 2) {
        w.scouting.nfl_year.summer = true;
        summer(w, season);
    }
    if !w.scouting.nfl_year.routed && d >= Date::ymd(season, 8, 1) {
        w.scouting.nfl_year.routed = true;
        routes(w);
    }
    if w.scouting.nfl_year.routed {
        school_calls(w, season, d);
        while (w.scouting.nfl_year.fall_weeks as usize) < CROSS_WEEKS {
            let k = w.scouting.nfl_year.fall_weeks as usize;
            let monday = Date::ymd(season, CROSS_START.0, CROSS_START.1).on_or_after(Weekday::Mon).add(7 * k as i32);
            if d < monday {
                break;
            }
            w.scouting.nfl_year.fall_weeks += 1;
            if k == 0 {
                w.scouting.nfl_year.picked.clear();
            }
            fall_week(w, monday, k);
        }
    }
    if w.year == draft {
        let weeks = spring_mondays(w);
        while (w.scouting.nfl_year.spring_weeks as usize) < weeks.len() {
            let k = w.scouting.nfl_year.spring_weeks as usize;
            if d < weeks[k] {
                break;
            }
            w.scouting.nfl_year.spring_weeks += 1;
            if k == 0 {
                w.scouting.nfl_year.picked.clear();
            }
            spring_week(w, weeks[k], k, weeks.len());
        }
        if d == w.dates.top30_deadline {
            last_visits(w, d);
        }
    }
    land(w, d);
}

/// The spring's weeks: each Monday from the first pro day to the top-30
/// deadline.
fn spring_mondays(w: &World) -> Vec<Date> {
    let mut v = Vec::new();
    let mut m = w.dates.pro_days.0.on_or_after(Weekday::Mon);
    while m <= w.dates.top30_deadline {
        v.push(m);
        m = m.add(7);
    }
    v
}

/// The spring lists by player id, sorted: the two services' and the clubs'
/// own.
fn lists_from(w: &World, fl: &scouts::FallList) -> [Vec<u32>; 3] {
    let slots = scouts::draft_slots(w);
    let ids = |s: HashSet<usize>| {
        let mut v: Vec<u32> = s.into_iter().map(|i| w.people[i].player.id).collect();
        v.sort_unstable();
        v
    };
    [
        ids(scouts::service_list(w, fl, slots, Service::National)),
        ids(scouts::service_list(w, fl, slots, Service::Blesto)),
        ids(fl.on_list.clone()),
    ]
}

/// The combined draft grade takes over (`grade::start`): the lists the
/// scouts work from this year are drawn again from what the men have done.
/// Once the calls are under way or the season is over, the routes and the
/// looks stand.
pub(crate) fn lists_again(w: &mut World) {
    if w.scouting.nfl_year.draft != scouts::coming_draft(w) {
        return;
    }
    let fl = scouts::fall_list(w);
    let lists = lists_from(w, &fl);
    let records = by_id(w, fl.shown.clone().unwrap_or_default());
    let y = &mut w.scouting.nfl_year;
    (y.lists, y.bars, y.records) = (lists, (fl.bar, fl.bar24), records);
}

/// The class opens: a department in every club, the services' lists and the
/// clubs' own, and at the spring meetings each area scout's own names, the
/// ones no service lists. A save from before the year ran day by day picks
/// it up here: what its clubs have already filed is not done twice.
fn begin(w: &mut World, draft: i32, last_draft: Date) {
    scouts::staff(w, false, draft);
    let fl = scouts::fall_list(w);
    let lists = lists_from(w, &fl);
    let mut y = ScoutYear {
        draft,
        lists,
        bars: (fl.bar, fl.bar24),
        records: by_id(w, fl.shown.clone().unwrap_or_default()),
        ..Default::default()
    };
    let mine = w.seat.and_then(|s| s.nfl_team);
    let filed = |w: &World, kind: LookKind| {
        w.clubs.iter().enumerate().any(|(t, c)| {
            Some(t) != mine && c.files.values().flatten().any(|l| l.kind == kind && l.who < GM && l.date > last_draft)
        })
    };
    // The fall already landed, or its season is over.
    if w.year == draft || filed(w, LookKind::School) {
        y.summer = true;
        y.routed = true;
        y.fall_weeks = CROSS_WEEKS as u8;
    }
    if w.year == draft && w.today > w.dates.top30_deadline {
        y.spring_weeks = u8::MAX;
    }
    let fresh = !y.routed;
    w.scouting.nfl_year = y;
    if fresh {
        meetings(w, &fl, last_draft);
    }
}

/// The spring meetings: from the day the class opens to Memorial Day each
/// area scout brings the seniors his own eye and people put on the radar
/// that his club's list doesn't have.
fn meetings(w: &mut World, fl: &scouts::FallList, last_draft: Date) {
    let days = weekdays(opens(last_draft), Date::last_weekday(last_draft.year(), 5, Weekday::Mon).add(-1));
    let mut out = Vec::new();
    for (t, k, stops) in all_routes(w, fl) {
        let s = &w.clubs[t].scouts[k as usize];
        let list = list_of(w, t);
        let mut seen = HashSet::new();
        let own: Vec<usize> = stops
            .iter()
            .filter(|&&c| seen.insert(c))
            .flat_map(|&c| fl.seniors[c].iter().copied())
            .filter(|&i| {
                list.binary_search(&w.people[i].player.id).is_err()
                    && scouts::own_name(w, s, i, w.scouting.nfl_year.bars)
            })
            .collect();
        let n = own.len();
        for (j, i) in own.into_iter().enumerate() {
            out.push(book(w, spread(&days, j, n), i, t, k, LookKind::Film));
        }
    }
    w.scouting.nfl_year.booked.extend(out);
}

/// June and July: each area scout films the listed men at the schools on
/// his route, the biggest programs first, with a real break in July.
fn summer(w: &mut World, season: i32) {
    let fl = scouts::fall_list(w);
    let mut days = weekdays(Date::ymd(season, 6, 2), Date::ymd(season, 7, 31));
    days.retain(|&d| summer_film(d));
    let mut out = Vec::new();
    for (t, k, stops) in all_routes(w, &fl) {
        let list = list_of(w, t);
        let mut seen = HashSet::new();
        let men: Vec<usize> = stops
            .iter()
            .filter(|&&c| seen.insert(c))
            .flat_map(|&c| fl.seniors[c].iter().copied())
            .filter(|&i| list.binary_search(&w.people[i].player.id).is_ok())
            .collect();
        let n = men.len();
        for (j, i) in men.into_iter().enumerate() {
            out.push(book(w, spread(&days, j, n), i, t, k, LookKind::Film));
        }
    }
    w.scouting.nfl_year.booked.extend(out);
}

fn book(w: &World, date: Date, i: usize, t: usize, who: u8, kind: LookKind) -> Booked {
    Booked { date, id: w.people[i].player.id, club: t as u8, who, kind, listed: false }
}

/// The spring list a club works from: its service's, or its own.
pub(crate) fn list_of(w: &World, t: usize) -> &[u32] {
    let y = &w.scouting.nfl_year;
    match own_side::service_of(w, t) {
        Service::National => &y.lists[0],
        Service::Blesto => &y.lists[1],
        _ => &y.lists[2],
    }
}

/// Records by player id, in id order, for [`record`].
fn by_id(w: &World, records: std::collections::HashMap<usize, f64>) -> Vec<(u32, f64)> {
    let mut v: Vec<(u32, f64)> = records.into_iter().map(|(i, x)| (w.people[i].player.id, x)).collect();
    v.sort_unstable_by_key(|x| x.0);
    v
}

/// What a rising senior has done, as a board number, as the clubs last read
/// it. None while the combined draft grade is off, and for a man out of the
/// class.
pub(crate) fn record(w: &World, id: u32) -> Option<f64> {
    let v = &w.scouting.nfl_year.records;
    v.binary_search_by_key(&id, |x| x.0).ok().map(|k| v[k].1)
}

pub(crate) fn bars(w: &World) -> (f64, f64) {
    w.scouting.nfl_year.bars
}

/// Every area scout's fall by club: his place and his schools, the biggest
/// draw first. The main schools' second calls come from the middle of his
/// fall on.
fn all_routes(w: &World, fl: &scouts::FallList) -> Vec<(usize, u8, Vec<usize>)> {
    let by_region: Vec<Vec<usize>> = (0..scouts::REGIONS).map(|r| scouts::region_schools(w, fl, r)).collect();
    let mut out = Vec::new();
    for t in scouts::clubs(w) {
        let member = matches!(own_side::service_of(w, t), Service::National | Service::Blesto);
        let men = &w.clubs[t].scouts;
        let areas = men.iter().filter(|s| s.role == Role::Area).count().max(1);
        let last_area = men.iter().rposition(|s| s.role == Role::Area);
        for (k, s) in men.iter().enumerate() {
            if s.role != Role::Area {
                continue;
            }
            // A member club lends one area scout to its service for part
            // of the fall (proposed, not confirmed).
            let lent = if member && Some(k) == last_area { 0.6 } else { 1.0 };
            let regions = scouts::covers(s.region, areas);
            let calls = scouts::fall_calls(s, &regions, member, lent);
            let schools = his_schools(w, fl, &by_region, men, s, &regions, areas);
            out.push((t, k as u8, scouts::visit_list(&schools, &fl.count, calls)));
        }
    }
    out
}

/// The programs an area scout covers, by their draw.
fn his_schools(
    w: &World,
    fl: &scouts::FallList,
    by_region: &[Vec<usize>],
    men: &[Scout],
    s: &Scout,
    regions: &[u8],
    areas: usize,
) -> Vec<usize> {
    let mut schools: Vec<usize> = Vec::new();
    for &r in regions {
        // A split region's schools alternate between its men.
        let share: Vec<u8> = men
            .iter()
            .filter(|x| x.role == Role::Area && scouts::covers(x.region, areas).contains(&r))
            .map(|x| x.region)
            .collect();
        let rank = share.iter().filter(|&&m| m < s.region).count();
        let n = share.len().max(1);
        schools.extend(by_region[r as usize].iter().enumerate().filter(|(j, _)| j % n == rank).map(|(_, &c)| c));
    }
    schools.sort_by(|&a, &b| fl.pull[b].same_cmp(&fl.pull[a]).then(a.cmp(&b)));
    // A scout who distrusts small schools gets to fewer of them.
    if s.bias == scouts::Bias::SmallSchools {
        schools.sort_by_key(|&c| w.programs[c].division != Division::FBS);
    }
    schools
}

/// August 1: the fall's routes are set from the rosters as they stand.
fn routes(w: &mut World) {
    let fl = scouts::fall_list(w);
    // Days your scouts have already spent on your assignments this fall (a
    // save from before the calls had their days).
    let from = calls(w.scouting.nfl_year.draft - 1).0;
    let mine = w.seat.and_then(|s| s.nfl_team);
    let spent = |t: usize, k: u8| {
        if Some(t) != mine {
            return 0;
        }
        let days: HashSet<Date> = w.clubs[t]
            .files
            .values()
            .flatten()
            .filter(|l| l.who == k && l.date >= from && l.date < w.today)
            .map(|l| l.date)
            .collect();
        days.len() as u16
    };
    let routes = all_routes(w, &fl)
        .into_iter()
        .map(|(t, k, stops)| Route {
            club: t as u8,
            scout: k,
            stops: in_order(&stops).into_iter().map(|c| c as u16).collect(),
            days: 0,
            made: 0,
            away: spent(t, k),
        })
        .collect();
    w.scouting.nfl_year.routes = routes;
}

/// The order he gets to them: each school's first call by its draw, the
/// second calls worked in between from the middle of the fall.
fn in_order(stops: &[usize]) -> Vec<usize> {
    let mut seen = HashSet::new();
    let (first, second): (Vec<usize>, Vec<usize>) = stops.iter().partition(|&&c| seen.insert(c));
    let half = first.len() / 2;
    let mut out = first[..half].to_vec();
    let (rest, m) = (&first[half..], second.len());
    let mut at = 0;
    for (j, &c) in rest.iter().enumerate() {
        while at < m && at * rest.len() <= j * m {
            out.push(second[at]);
            at += 1;
        }
        out.push(c);
    }
    out.extend(&second[at..]);
    out
}

/// The day's school calls. Each day one of your area scouts spends on your
/// assignments is a call he doesn't make: the end of his route goes.
fn school_calls(w: &mut World, season: i32, d: Date) {
    let (from, to) = calls(season);
    if d < from || w.scouting.nfl_year.routes.iter().all(|r| r.days as usize >= r.stops.len()) {
        return;
    }
    if d.weekday() == Weekday::Mon {
        if crate::world::grade::on(w) {
            let window = Window::of(w);
            let men = (0..w.people.len())
                .filter(|&i| w.people[i].stage == Stage::College && window.listed(w, i))
                .collect::<Vec<_>>();
            w.scouting.nfl_year.records = by_id(w, scouts::records(w, &men));
        }
        w.scouting.nfl_year.bars = scouts::list_bars(w, &w.scouting.nfl_year.lists[2]);
    }
    let days = weekdays(from, to);
    let bars = w.scouting.nfl_year.bars;
    let window = Window::of(w);
    let mut plan = std::mem::take(&mut w.scouting.nfl_year.routes);
    let mine = w.seat.and_then(|s| s.nfl_team);
    let away: HashSet<u8> = match mine.and_then(|t| w.clubs.get(t)) {
        Some(c) => c.files.values().flatten().filter(|l| l.date == d && l.who < GM).map(|l| l.who).collect(),
        None => HashSet::new(),
    };
    let mut looks: Vec<(usize, u32, Look)> = Vec::new();
    for r in plan.iter_mut() {
        let (t, k) = (r.club as usize, r.scout);
        if Some(t) == mine && away.contains(&k) {
            r.away += 1;
        }
        let n = r.stops.len();
        while (r.days as usize) < n {
            let date = spread(&days, r.days as usize, n);
            if date > d {
                break;
            }
            r.days += 1;
            if r.away > 0 {
                r.away -= 1;
                continue;
            }
            let c = r.stops[r.made as usize] as usize;
            r.made += 1;
            let Some(s) = w.clubs[t].scouts.get(k as usize) else { continue };
            for i in scouts::called_on(w, &window, s, c, list_of(w, t), bars) {
                looks.push((t, w.people[i].player.id, Look { who: k, kind: LookKind::School, date }));
            }
        }
    }
    w.scouting.nfl_year.routes = plan;
    scouts::file_all(w, looks);
}

/// A club's next school call at a program: the area scout and the day. None
/// before the routes are set, and once he has no call left there.
pub(crate) fn next_call(w: &World, t: usize, school: usize) -> Option<(u8, Date)> {
    let y = &w.scouting.nfl_year;
    let (from, to) = calls(y.draft - 1);
    let days = weekdays(from, to);
    let hits = y.routes.iter().filter(|r| r.club as usize == t).filter_map(|r| {
        let left = r.stops.get(r.made as usize..)?;
        // The days your assignments took come off the end of his route.
        let day = (r.days + r.away) as usize + left.iter().position(|&c| c as usize == school)?;
        (day < r.stops.len()).then(|| (r.scout, spread(&days, day, r.stops.len())))
    });
    hits.min_by_key(|h| (h.1, h.0))
}

/// A club's own list today, best first, by player id.
fn own_lists(w: &World) -> Vec<Vec<u32>> {
    scouts::reads(w, &scouts::filed(w))
        .into_iter()
        .map(|r| {
            let mut v: Vec<(usize, f64)> = r.into_iter().map(|(i, x)| (i, x.grade)).collect();
            v.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
            v.into_iter().map(|(i, _)| w.people[i].player.id).collect()
        })
        .collect()
}

/// The next men on a list for a job, up to `most` so far.
fn next<'a>(list: &'a [u32], had: &'a [u32], most: usize) -> Vec<u32> {
    let left = most.saturating_sub(had.len());
    list.iter().copied().filter(|id| !had.contains(id)).take(left).collect()
}

/// The share of `total` due by the end of week `k` of `n`.
fn due(total: usize, k: usize, n: usize) -> usize {
    (total * (k + 1)).div_ceil(n.max(1)).min(total)
}

/// A week of the fall's cross-checks: the national scouts and the director
/// on the top of the club's own list as it stands this Monday, and a second
/// opinion on men a national has seen, from another national or from an
/// area scout who swaps areas for the week.
fn fall_week(w: &mut World, monday: Date, k: usize) {
    let lists = own_lists(w);
    let days = weekdays(monday, monday.add(4));
    w.scouting.nfl_year.picked.resize(w.clubs.len(), Picked::default());
    for t in scouts::clubs(w) {
        let mut p = std::mem::take(&mut w.scouting.nfl_year.picked[t]);
        let mut out = Vec::new();
        second_looks(w, t, &lists[t], &mut p, FALL, (k, CROSS_WEEKS), true, &days, &mut out);
        w.scouting.nfl_year.picked[t] = p;
        w.scouting.nfl_year.booked.extend(out);
    }
}

#[allow(clippy::too_many_arguments)]
fn second_looks(
    w: &World,
    t: usize,
    list: &[u32],
    p: &mut Picked,
    [nat, nat2, dir]: [usize; 3],
    (k, n): (usize, usize),
    swap: bool,
    days: &[Date],
    out: &mut Vec<Booked>,
) {
    let men = &w.clubs[t].scouts;
    let nats = scouts::nationals(men);
    let club = t as u8;
    if !nats.is_empty() {
        // Second opinions come a week behind the first.
        if k > 0 && nats.len() >= 2 {
            let seen: Vec<u32> = list.iter().copied().filter(|id| p.national.contains(id)).collect();
            let v = next(&seen, &p.second, due(nat2, k - 1, n - 1));
            let m = v.len();
            for (j, id) in v.into_iter().enumerate() {
                let first = first_look(w, t, id, &nats);
                let turn = p.second.len();
                let other = if swap && turn % 2 == 1 { swapped(w, t, id, turn / 2) } else { None };
                let who = other.unwrap_or_else(|| {
                    let rest: Vec<u8> = nats.iter().copied().filter(|&x| Some(x) != first).collect();
                    rest[turn % rest.len()]
                });
                p.second.push(id);
                out.push(Booked { date: spread(days, j, m), id, club, who, kind: LookKind::CrossCheck, listed: false });
            }
        }
        let v = next(list, &p.national, due(nat, k, n));
        let m = v.len();
        for (j, id) in v.into_iter().enumerate() {
            let who = nats[p.national.len() % nats.len()];
            p.national.push(id);
            out.push(Booked { date: spread(days, j, m), id, club, who, kind: LookKind::CrossCheck, listed: false });
        }
    }
    let v = next(list, &p.director, due(dir, k, n));
    let m = v.len();
    let who = scouts::director(men);
    for (j, id) in v.into_iter().enumerate() {
        p.director.push(id);
        out.push(Booked { date: spread(days, j, m), id, club, who, kind: LookKind::Director, listed: false });
    }
}

/// The national scout who saw him last.
fn first_look(w: &World, t: usize, id: u32, nats: &[u8]) -> Option<u8> {
    let f = w.clubs[t].files.get(&id)?;
    f.iter().rev().find(|l| l.kind == LookKind::CrossCheck && nats.contains(&l.who)).map(|l| l.who)
}

/// An area scout from another part of the country, the next in turn.
fn swapped(w: &World, t: usize, id: u32, turn: usize) -> Option<u8> {
    let men = &w.clubs[t].scouts;
    let region = scouts::region_of(w.programs[w.people[w.person_at(id)?].college?].state);
    let areas = men.iter().filter(|s| s.role == Role::Area).count();
    let away: Vec<u8> = (0..men.len())
        .filter(|&k| men[k].role == Role::Area && !scouts::covers(men[k].region, areas).contains(&region))
        .map(|k| k as u8)
        .collect();
    if away.is_empty() { None } else { Some(away[turn % away.len()]) }
}

/// A week of the spring: the final cross-checks, the GM's own looks at the
/// very top, the coaches' film and a few top-30 visits, each club's from
/// its own list as the pro days and the combine have left it.
fn spring_week(w: &mut World, monday: Date, k: usize, n: usize) {
    let lists = own_lists(w);
    let days = weekdays(monday, monday.add(4).min(w.dates.top30_deadline));
    let order = crate::world::nfl_year::draft_order(w);
    w.scouting.nfl_year.picked.resize(w.clubs.len(), Picked::default());
    for t in scouts::clubs(w) {
        let list = &lists[t];
        let mut p = std::mem::take(&mut w.scouting.nfl_year.picked[t]);
        let mut out = Vec::new();
        second_looks(w, t, list, &mut p, SPRING, (k, n), false, &days, &mut out);
        let club = t as u8;
        let mut job = |had: &mut Vec<u32>, total: usize, kind: LookKind, who: &dyn Fn(u32) -> u8| {
            let v = next(list, had, due(total, k, n));
            let m = v.len();
            for (j, id) in v.into_iter().enumerate() {
                had.push(id);
                out.push(Booked { date: spread(&days, j, m), id, club, who: who(id), kind, listed: false });
            }
        };
        job(&mut p.gm, SPRING_GM, LookKind::Gm, &|_| GM);
        job(&mut p.coordinators, SPRING_COORDINATORS, LookKind::Coach, &|id| {
            let pos = w.person_at(id).map_or(crate::positions::Position::QB, |i| w.people[i].player.position);
            if Group::of(pos) as usize <= Group::OL as usize { OC } else { DC }
        });
        job(&mut p.coach, SPRING_COACH, LookKind::Coach, &|_| HC);
        // Visits for players near its first pick: from about ten places
        // above it to two rounds below. At your club the names on your
        // list go first and your staff fills the places left.
        let first = order.as_ref().and_then(|o| o.iter().position(|&x| x == t)).unwrap_or(16);
        let staff = list.iter().copied().skip(first.saturating_sub(10));
        let v = predraft::visits(w, t, &p.visits, staff, (k, n));
        let m = v.len();
        for (j, id) in v.into_iter().enumerate() {
            invite(w, t, id, spread(&days, j, m), &mut p.visits, &mut out);
        }
        w.scouting.nfl_year.picked[t] = p;
        w.scouting.nfl_year.booked.extend(out);
    }
}

/// An invitation to visit takes one of the club's 30 places; a top
/// prospect's camp turns some of them down.
fn invite(w: &World, t: usize, id: u32, date: Date, had: &mut Vec<u32>, out: &mut Vec<Booked>) {
    had.push(id);
    if w.person_at(id).is_some_and(|i| !predraft::declines(w, i, t)) {
        let listed = predraft::seat_list(w, t, predraft::LIST_VISIT).contains(&id);
        out.push(Booked { date, id, club: t as u8, who: GM, kind: LookKind::Visit, listed });
    }
}

/// The deadline: the names you put on your visit list since Monday come in
/// today, while you have places.
fn last_visits(w: &mut World, d: Date) {
    let Some(t) = readers::seat_front_office(w).filter(|&t| t < w.scouting.nfl_year.picked.len()) else { return };
    let mut had = std::mem::take(&mut w.scouting.nfl_year.picked[t].visits);
    let mut out = Vec::new();
    for id in predraft::visits(w, t, &had, std::iter::empty(), (0, 1)) {
        invite(w, t, id, d, &mut had, &mut out);
    }
    w.scouting.nfl_year.picked[t].visits = had;
    w.scouting.nfl_year.booked.extend(out);
}

/// Who has taken one of a club's 30 visits this spring: in already, booked
/// this week, or turned the club down.
pub fn invited(w: &World, t: usize) -> &[u32] {
    let y = &w.scouting.nfl_year;
    if w.year != y.draft || y.spring_weeks == 0 {
        return &[];
    }
    y.picked.get(t).map_or(&[], |p| &p.visits)
}

/// The underclassmen who are in the draft for good (January): nobody had
/// them on a spring list, so the area scout of each one's school writes him
/// up from film over the next two weeks, and the top names get a
/// cross-check in the week after.
pub(crate) fn underclassmen(w: &mut World) {
    if w.clubs.is_empty() || w.nfl.is_empty() {
        return;
    }
    let draft = scouts::coming_draft(w);
    if w.scouting.nfl_year.draft != draft {
        let last = YearDates::new(draft - 1).draft[2].date;
        begin(w, draft, last);
    }
    let today = w.today;
    let film = weekdays(today.add(1), today.add(14));
    let again = weekdays(today.add(15), today.add(21));
    let under: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Declared && !crate::world::scouting::public::senior(p, draft) && p.college.is_some()
        })
        .collect();
    let mut out = Vec::new();
    for t in scouts::clubs(w) {
        let nats = scouts::nationals(&w.clubs[t].scouts);
        let top: Vec<usize> =
            under.iter().copied().filter(|&i| w.people[i].cal.draft_read.is_some_and(|r| r.round <= 3)).collect();
        for (j, &i) in under.iter().enumerate() {
            let region = scouts::region_of(w.programs[w.people[i].college.unwrap()].state);
            if let Some(a) = scouts::area_scout(&w.clubs[t].scouts, region) {
                out.push(book(w, spread(&film, j, under.len()), i, t, a, LookKind::Film));
            }
        }
        for (j, &i) in top.iter().enumerate().filter(|_| !nats.is_empty()) {
            out.push(book(w, spread(&again, j, top.len()), i, t, nats[j % nats.len()], LookKind::CrossCheck));
        }
    }
    w.scouting.nfl_year.booked.extend(out);
}

/// Files every booked look whose day has come, on the men still in the
/// class. One of your scouts away on your assignment films nobody else
/// that day, and a visit from your own list is off once you take him off it.
fn land(w: &mut World, d: Date) {
    if w.scouting.nfl_year.booked.iter().all(|b| b.date > d) {
        return;
    }
    let all = std::mem::take(&mut w.scouting.nfl_year.booked);
    let (due, later): (Vec<Booked>, Vec<Booked>) = all.into_iter().partition(|b| b.date <= d);
    w.scouting.nfl_year.booked = later;
    let window = Window::of(w);
    let mine = w.seat.and_then(|s| s.nfl_team);
    let away: HashSet<u8> = match mine.and_then(|t| w.clubs.get(t)) {
        Some(c) => c.files.values().flatten().filter(|l| l.date == d && l.who < GM).map(|l| l.who).collect(),
        None => HashSet::new(),
    };
    // Visits you called off give their places back.
    let off: Vec<u32> = match mine {
        Some(t) => {
            let list = predraft::seat_list(w, t, predraft::LIST_VISIT);
            due.iter().filter(|b| b.listed && !list.contains(&b.id)).map(|b| b.id).collect()
        }
        None => Vec::new(),
    };
    if let Some(p) = mine.and_then(|t| w.scouting.nfl_year.picked.get_mut(t)) {
        p.visits.retain(|id| !off.contains(id));
    }
    let looks: Vec<(usize, u32, Look)> = due
        .into_iter()
        .filter(|b| !(b.listed && off.contains(&b.id)))
        .filter(|b| w.person_at(b.id).is_some_and(|i| window.listed(w, i)))
        .filter(|b| {
            let summer = in_summer(b.kind == LookKind::Film, b.date);
            !(summer && mine == Some(b.club as usize) && b.date == d && away.contains(&b.who))
        })
        .map(|b| (b.club as usize, b.id, Look { who: b.who, kind: b.kind, date: b.date }))
        .collect();
    scouts::file_all(w, looks);
}
