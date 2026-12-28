//! Your June camp by your name (national recruiting NR9,
//! `docs/design/national-recruiting.md`, "NR9: your camp by your name"):
//! any high school kid may sign up for your one-day camp, not only your
//! board, so its crowd is your name, his family's money and his distance.
//! A big name draws kids from most of the country; a small one draws its
//! own corner of the state. Every camper is measured and timed that day,
//! your position coaches watch the walk-ups in their groups, and the ones
//! they stop for come to you in one letter as leads.
//!
//! Who comes (`odds`): a kid has the June camps his family and his standing
//! give him (`times::camps_wanted`), and he spreads them over the schools
//! that hold camps (FBS and FCS, and yours), each read from his own town:
//! how near it is, a big name's pull reaching further (`near`), what the
//! trip costs his family (`far`), and its name (`draw`). What the name is
//! worth to him depends on who he is (`standing`). A kid the services rate
//! chases the biggest names (`STEEP`). A kid nobody has rated goes to be
//! found, and a coach who could take him counts for more than a famous one
//! who won't look his way, so the small school down the road is nearly as
//! good a day as the giant beside it (`STEEP_UNKNOWN`). A school that wants
//! him weighs `WANTED` times as much, yours when he is on your board,
//! theirs when they offered him; a kid committed elsewhere mostly stays
//! away. Your share of his camps is your weight over the sum.
//!
//! How many days (`plan`): a staff can coach so many kids in a day
//! (`SEATS`), so a school with more sign-ups than its two Saturdays hold
//! opens more dates, as the big ones do (Ohio State four to nine one-day
//! camps a June, Penn State three to six). You run the Saturdays, your
//! staff the rest. A kid comes to one of them; a kid you invited comes to
//! your next Saturday whatever the draw.
//!
//! The same read sizes a satellite camp your staff works at another
//! school's campus (lane NR10, `satellite`): a `Site` in place of your
//! campus, with your name counted by the part of your staff there.
//!
//! Every other school's camps fill by the same read (national recruiting
//! NR15): on a June day a kid who goes to a camp picks the school by its
//! name, its miles, the trip's cost and who wants him (`June`, for
//! `times::camps`), and the satellite camps AI staffs work draw theirs as
//! yours does (`guests`). Every size here is the build's pick, proposed,
//! not confirmed.

use crate::same::Same;
use rayon::prelude::*;

use super::dept::{self, Look};
use super::readers::{self, COACH, PERSONNEL, Staff};
use super::{Kind, reach};
use crate::calendar::Date;
use crate::numbers::num;
use crate::world::coach::Group;
use crate::world::desk::Head;
use crate::world::folk::voice::Speaker;
use crate::world::folk::{facts, tips};
use crate::world::ground::standing::{self, Contact};
use crate::world::ground::{leads, people, projection};
use crate::world::program::Program;
use crate::world::season::key_uniform;
use crate::world::{Person, Stage, World, geo, recruiting, times};

/// The head coach's own name in a camp's draw; the rest is the program's
/// prestige (as your clinic's, lane NR8).
pub const COACH_NAME: f64 = 0.4;
/// How steeply a kid the services rate chooses the bigger name, and one
/// nobody has rated.
pub const STEEP: f64 = 1.5;
pub const STEEP_UNKNOWN: f64 = 0.5;
/// The stars at which a kid shops by the name alone.
pub const RATED: f64 = 4.0;
/// Miles at which a school's pull has halved, from a nameless school's to
/// the biggest name's; it falls with the cube of the miles past that, so
/// most of a crowd is local and the rest comes a few from each state.
pub const HALF: (f64, f64) = (50.0, 150.0);
/// A trip up to this many miles is a day's drive any family can make; past
/// the second it is a flight, which only money pays for.
pub const TRIP: (f64, f64) = (250.0, 600.0);
/// How many times as much a school that offered him weighs in his choice (a
/// recruit camps where he is wanted), and yours when he is on your board and
/// your staff has asked him to come.
pub const OFFERED: f64 = 30.0;
pub const WANTED: f64 = 6.0;
/// How much a kid committed to one school still weighs another's camp.
pub const COMMITTED: f64 = 0.15;
/// The most likely any kid is to come in a June.
pub const MOST: f64 = 0.9;
/// The kids a staff can teach, time and watch in a one-day camp, and the
/// most one-day camps a school holds in a June.
pub const SEATS: f64 = 450.0;
pub const MOST_DAYS: usize = 8;
/// The dates your staff adds, in days from the second Saturday, the first
/// one first: the Wednesdays, the Sunday and the Friday around your two,
/// then the day after each.
const MORE: [i32; MOST_DAYS - 2] = [4, -3, -6, 6, 1, 8];
/// Kids one position coach flags off a camp day, the most the letter names,
/// and the fewest when a June of many camps shares two Saturdays' worth.
pub const FLAGS_EACH: usize = 2;
pub const FLAGS: usize = 8;
const FLAGS_LEAST: usize = 3;
/// Walk-ups from one school that bring their coach along (the kids on your
/// board always count as a contact with theirs).
pub const BROUGHT: usize = 3;
/// How many campers you can take in yourself in an hour at the stations, a
/// period at the one-on-one pit, and in a group you coach.
pub const STATIONS_SEEN: usize = 150;
pub const PIT_SEEN: usize = 60;
pub const GROUP_SEEN: usize = 24;

/// Keeps the camp's draws apart from every other keyed draw.
const SALT: u64 = 0xCA4B_0009;

/// The one-day camps you run: the second and third Saturdays of June.
pub fn days(season: i32) -> [Date; 2] {
    crate::world::ground::week::beat::camp_days(season)
}

/// The dates a June's sign-ups need: your two Saturdays, and one more for
/// each further `SEATS` kids expected.
pub fn dates_for(expected: f64, season: i32) -> Vec<Date> {
    let two = days(season);
    let n = ((expected / SEATS).ceil() as usize).clamp(2, MOST_DAYS);
    let mut v: Vec<Date> = two.into_iter().chain(MORE.iter().take(n - 2).map(|&k| two[0].add(k))).collect();
    v.sort_unstable();
    v
}

/// The dates your staff opened this June (`plan`), once it has.
fn opened(w: &World, prog: usize, season: i32) -> Option<&Vec<Date>> {
    let (p, v) = w.scouting.dept.camps.as_ref()?;
    (*p as usize == prog && v.first().is_some_and(|d| d.year() == season)).then_some(v)
}

pub(crate) fn planned(w: &World, prog: usize, season: i32) -> bool {
    opened(w, prog, season).is_some()
}

/// Your camp dates this June: the ones your staff opened, or your two
/// Saturdays.
pub fn dates(w: &World, prog: usize, season: i32) -> Vec<Date> {
    opened(w, prog, season).cloned().unwrap_or_else(|| days(season).to_vec())
}

/// The camps your staff runs without you this June, first to last.
pub fn staff_days(w: &World, prog: usize, season: i32) -> Vec<Date> {
    let two = days(season);
    dates(w, prog, season).into_iter().filter(|d| !two.contains(d)).collect()
}

/// Camp sign-up opens (1 May): your staff opens the June dates its
/// sign-ups need, and keeps to them.
pub(crate) fn plan(w: &mut World, prog: usize, season: i32) {
    let expected: f64 = odds(w, prog, season).iter().map(|x| x.1).sum();
    w.scouting.dept.camps = Some((prog as u32, dates_for(expected, season)));
}

/// How big a name a camp has (0-1): the program's prestige and its head
/// coach's own name.
pub fn draw(w: &World, p: &Program) -> f64 {
    let coach = p.head_coach.and_then(|c| w.coaches.get(c)).map_or(0.0, |c| c.name_value() / 20.0);
    (1.0 - COACH_NAME) * p.prestige.clamp(0.0, 1.0) + COACH_NAME * coach.clamp(0.0, 1.0)
}

/// A school's pull over the miles: half as much at `HALF`, further out the
/// bigger the name.
pub(crate) fn near(draw: f64, miles: f64) -> f64 {
    let half = HALF.0 + (HALF.1 - HALF.0) * draw;
    1.0 / (1.0 + (miles / half).same_powi(3))
}

/// The part of a trip money has to pay for: none of a day's drive, all of
/// a flight.
fn far(miles: f64) -> f64 {
    ((miles - TRIP.0) / (TRIP.1 - TRIP.0)).clamp(0.0, 1.0)
}

/// A camp's weight in a kid's choice, by what any family can reach and what
/// only money reaches: to a rated kid, and to one nobody has rated.
#[derive(Clone, Copy, Default)]
struct Pull {
    rated: (f64, f64),
    unknown: (f64, f64),
}

impl Pull {
    fn plus(self, o: Pull, times: f64) -> Pull {
        let sum = |a: (f64, f64), b: (f64, f64)| (a.0 + times * b.0, a.1 + times * b.1);
        Pull { rated: sum(self.rated, o.rated), unknown: sum(self.unknown, o.unknown) }
    }

    /// What it weighs to a family with this money (rated, unknown).
    fn to(self, money: f64) -> (f64, f64) {
        (self.rated.0 + self.rated.1 * money, self.unknown.0 + self.unknown.1 * money)
    }
}

fn weigh(draw: f64, miles: f64) -> Pull {
    let (name, near, far) = (draw.max(0.02), near(draw, miles), far(miles));
    let split = |v: f64| (v * near * (1.0 - far), v * near * far);
    Pull { rated: split(name.same_powf(STEEP)), unknown: split(name.same_powf(STEEP_UNKNOWN)) }
}

/// How far a kid shops by the name (0-1): the stars the services gave him.
fn standing(p: &Person) -> f64 {
    (p.stars as f64 / RATED).clamp(0.0, 1.0)
}

/// Every other school that holds camps, as the kids of each town see it.
struct Hosts {
    /// Each program that holds camps: its name and its campus.
    of: Vec<Option<(f64, (f64, f64))>>,
    /// Each high school's place, and after them each state's center.
    places: Vec<(f64, f64)>,
    /// Each different town among the places, and each place's.
    towns: Vec<(f64, f64)>,
    town: Vec<usize>,
    /// Each town's sum over the hosts.
    sum: Vec<Pull>,
    schools: usize,
}

impl Hosts {
    /// The place a kid lives in.
    fn home(&self, p: &Person) -> usize {
        if p.hs < self.schools { p.hs } else { self.schools + p.home_state.min(geo::STATE_CENTERS.len() - 1) }
    }
}

/// A one-day camp your staff works away from your campus (lane NR10,
/// `satellite`): where it is, the name it draws by (yours), the part of
/// your staff there and the school that holds it.
pub(super) struct Site {
    pub campus: (f64, f64),
    pub draw: f64,
    /// The part of your camp's staff there (`satellite::presence`).
    pub presence: f64,
    pub host: usize,
}

fn hosts(w: &World, prog: usize) -> Hosts {
    let year = w.year;
    let of: Vec<Option<(f64, (f64, f64))>> = w
        .programs
        .iter()
        .enumerate()
        .map(|(j, p)| {
            (j != prog && times::camp_host_ok(p) && p.plays(year)).then(|| (draw(w, p), geo::campus(p.state, &p.city)))
        })
        .collect();
    let schools = w.high_schools.len();
    let places: Vec<(f64, f64)> = w
        .high_schools
        .iter()
        .map(|h| geo::place(h.state, &h.town))
        .chain(geo::STATE_CENTERS.iter().map(|&(_, lat, lon)| (lat, lon)))
        .collect();
    // Schools of one town read the same, so each place is summed once.
    let bits = |a: (f64, f64)| (a.0.same_bits(), a.1.same_bits());
    let mut towns: Vec<(f64, f64)> = places.clone();
    towns.sort_unstable_by_key(|&a| bits(a));
    towns.dedup_by_key(|a| bits(*a));
    let sums: Vec<Pull> = towns
        .par_iter()
        .map(|&t| {
            of.iter().flatten().fold(Pull::default(), |s, &(dr, c)| s.plus(weigh(dr, geo::miles_between(t, c)), 1.0))
        })
        .collect();
    // Every place is one of the towns.
    let town = places.iter().map(|&a| towns.partition_point(|&t| bits(t) < bits(a))).collect();
    Hosts { of, places, towns, town, sum: sums, schools }
}

/// Everyone who may come to your camps this June, with his chance of
/// coming at all (people index, chance; in person order). The sum is the
/// June's expected crowd over all your dates, short of the kids you invited.
pub fn odds(w: &World, prog: usize, season: i32) -> Vec<(usize, f64)> {
    let mut board = dept::watch(w, prog);
    board.sort_unstable();
    odds_with(w, prog, season, &board, None)
}

/// Everyone who may come to a satellite camp your staff works (lane NR10),
/// with his chance of coming that day: the kids near the host, drawn by
/// your name as far as your men there carry it, against every school's camps and
/// your own Saturdays.
pub(super) fn odds_at(w: &World, prog: usize, season: i32, site: &Site) -> Vec<(usize, f64)> {
    let mut board = dept::watch(w, prog);
    board.sort_unstable();
    odds_with(w, prog, season, &board, Some(site))
}

/// How much a school weighs with him by what it has done for him: its
/// offer, your board, or his commitment somewhere else.
fn warmth(q: &Person, prog: usize, on_board: bool) -> f64 {
    let yours = q.cal.offers.contains(&prog) || q.cal.early_offers.iter().any(|o| o.0 == prog);
    match q.cal.commit {
        Some((j, _, _)) if j != prog => COMMITTED,
        Some(_) => OFFERED,
        None if yours => OFFERED,
        None if on_board => WANTED,
        None => 1.0,
    }
}

fn odds_with(w: &World, prog: usize, season: i32, board: &[usize], site: Option<&Site>) -> Vec<(usize, f64)> {
    let p = &w.programs[prog];
    let mine = draw(w, p);
    let hosts = hosts(w, prog);
    let campus = geo::campus(p.state, &p.city);
    // Your camp from each place, and the satellite camp.
    let ours: Vec<Pull> = hosts.places.iter().map(|&a| weigh(mine, geo::miles_between(a, campus))).collect();
    let away: Vec<Pull> = match site {
        Some(s) => hosts
            .places
            .iter()
            .map(|&a| Pull::default().plus(weigh(s.draw, geo::miles_between(a, s.campus)), s.presence))
            .collect(),
        None => Vec::new(),
    };
    w.people
        .par_iter()
        .enumerate()
        .with_min_len(4096)
        .filter_map(|(i, q)| {
            let on_board = board.binary_search(&i).is_ok();
            let camps = times::june_camps(q, season).or_else(|| {
                // A kicker or a snapper on your board comes with the rest
                // of it; the others have their own camps.
                (on_board && q.stage == Stage::HighSchool).then(|| times::camps_wanted(q, 1.0))
            })?;
            let money = q.bg.money.clamp(0.0, 1.0);
            let home = hosts.home(q);
            let warm = warmth(q, prog, on_board);
            let mut them = hosts.sum[hosts.town[home]];
            let mut asked: Vec<usize> = q.cal.offers.clone();
            asked.extend(q.cal.early_offers.iter().map(|o| o.0));
            asked.sort_unstable();
            asked.dedup();
            for (dr, c) in asked.into_iter().filter_map(|j| hosts.of.get(j).copied().flatten()) {
                them = them.plus(weigh(dr, geo::miles_between(hosts.places[home], c)), OFFERED - 1.0);
            }
            // Yours already, he has little to look for anywhere else.
            let others = if q.cal.commit.is_some_and(|c| c.0 == prog) { COMMITTED } else { 1.0 };
            let (us, them) = (ours[home].to(money), them.to(money));
            let rated = standing(q);
            let share = match site {
                None => {
                    let part = |us: f64, them: f64| warm * us / (warm * us + others * them).max(1e-12);
                    rated * part(us.0, them.0) + (1.0 - rated) * part(us.1, them.1)
                }
                Some(s) => {
                    // The host's offer or commitment warms him to its camp as
                    // yours does; your own Saturdays still compete for him.
                    let here = match q.cal.commit {
                        Some((j, _, _)) if j == prog || j == s.host => OFFERED,
                        Some(_) => COMMITTED,
                        None => warm.max(warmth(q, s.host, false)),
                    };
                    let sat = away[home].to(money);
                    let part =
                        |sat: f64, us: f64, them: f64| here * sat / (here * sat + warm * us + others * them).max(1e-12);
                    rated * part(sat.0, us.0, them.0) + (1.0 - rated) * part(sat.1, us.1, them.1)
                }
            };
            let chance = (1.0 - (-camps * share).same_exp()).min(MOST);
            (chance > 1e-6).then_some((i, chance))
        })
        .collect()
}

/// Who comes to your one-day camp on a camp day (people indexes): your
/// board first, then the kids you invited to fill their blanks (Ground lane
/// G4), then the ones who signed up on their own. Keyed, so the camp's
/// scene in the morning (lane G5) sees the same campers the day's looks get
/// that night.
pub(crate) fn campers(w: &World, prog: usize, d: Date) -> Vec<usize> {
    crowd(w, prog, d, None)
}

/// Who comes to a satellite camp your staff works on its day (lane NR10):
/// your board first, then the rest, keyed as your own camp's crowd is.
pub(super) fn campers_at(w: &World, prog: usize, d: Date, site: &Site) -> Vec<usize> {
    crowd(w, prog, d, Some(site))
}

fn crowd(w: &World, prog: usize, d: Date, site: Option<&Site>) -> Vec<usize> {
    let season = d.year();
    let board = dept::watch(w, prog);
    let mut sorted = board.clone();
    sorted.sort_unstable();
    let key = readers::staff_key(Staff::Program(prog))
        ^ SALT
        ^ (season as u64) << 40
        ^ site.map_or(0, |s| 0x5A7E_0000 ^ (s.host as u64) << 20 ^ d.0 as u64);
    let dates = match site {
        Some(_) => vec![d],
        None => dates(w, prog, season),
    };
    let yours = site.is_none() && days(season).contains(&d);
    // A kid at another school's camp today can't be at yours too.
    let june = June::read(w, Some(prog));
    let came: Vec<usize> = odds_with(w, prog, season, &sorted, site)
        .into_iter()
        .filter(|&(i, chance)| {
            let q = &w.people[i];
            let id = q.player.id as u64;
            key_uniform(key, id) < chance
                && dates[((key_uniform(key ^ 0x5A7, id) * dates.len() as f64) as usize).min(dates.len() - 1)] == d
                && !at_yours(w, q.player.id, season)
                && times::camp_host(w, q, d, &june).is_none()
        })
        .map(|x| x.0)
        .collect();
    let invited: Vec<usize> = w
        .scouting
        .dept
        .asks
        .iter()
        .filter(|a| yours && a.1 == Kind::Camp)
        .filter_map(|a| super::place(w, a.0))
        .filter(|&i| w.people[i].stage == Stage::HighSchool)
        .collect();
    let mut out: Vec<usize> =
        board.into_iter().filter(|i| came.binary_search(i).is_ok() || invited.contains(i)).collect();
    for i in invited {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    let known: std::collections::HashSet<usize> = out.iter().copied().collect();
    out.extend(came.into_iter().filter(|i| !known.contains(i)));
    out
}

/// The schools that hold June camps, as a kid chooses between them on a day
/// he goes to one (`times::camp_host`): your own left out, whose crowd is
/// yours.
pub(crate) struct June {
    hosts: Vec<Rival>,
}

struct Rival {
    prog: usize,
    campus: (f64, f64),
    /// Its pull's half distance, and what its name is worth to a rated kid
    /// and to one nobody has rated (`weigh`'s parts).
    half: f64,
    rated: f64,
    unknown: f64,
}

impl June {
    pub(crate) fn read(w: &World, yours: Option<usize>) -> June {
        let hosts = w
            .programs
            .iter()
            .enumerate()
            .filter(|(j, p)| Some(*j) != yours && times::camp_host_ok(p) && p.plays(w.year))
            .map(|(prog, p)| {
                let draw = draw(w, p);
                let name = draw.max(0.02);
                Rival {
                    prog,
                    campus: geo::campus(p.state, &p.city),
                    half: HALF.0 + (HALF.1 - HALF.0) * draw,
                    rated: name.same_powf(STEEP),
                    unknown: name.same_powf(STEEP_UNKNOWN),
                }
            })
            .collect();
        June { hosts }
    }

    /// The school he picks: `how` says whether he shops by the name today
    /// (a kid the services rate, by his stars), `which` which one, two draws
    /// from 0 to 1. None when no school is near enough to weigh anything.
    pub(crate) fn pick(&self, w: &World, p: &Person, how: f64, which: f64) -> Option<usize> {
        let home = recruiting::home_place(&w.high_schools, p.hs, p.home_state);
        let money = p.bg.money.clamp(0.0, 1.0);
        let by_name = how < standing(p);
        let mut sum = 0.0;
        let run: Vec<f64> = self
            .hosts
            .iter()
            .map(|h| {
                let miles = geo::miles_between(home, h.campus);
                let near = 1.0 / (1.0 + (miles / h.half).same_powi(3));
                let far = far(miles);
                let trip = (1.0 - far) + far * money;
                let name = if by_name { h.rated } else { h.unknown };
                sum += name * near * trip * warmth(p, h.prog, false);
                sum
            })
            .collect();
        if sum <= 0.0 {
            return None;
        }
        let k = run.partition_point(|&s| s <= which * sum);
        self.hosts.get(k).map(|h| h.prog)
    }
}

/// The satellite camps at one host on a day: the AI staffs who work it, each
/// with the part of its own camp's staff it sent (`satellite::presence`).
pub(crate) struct Guests {
    pub host: usize,
    pub staffs: Vec<(usize, f64)>,
}

/// What one more staff at a shared camp is worth to a kid beside the
/// stronger names there (`rank` from 0): he has one day and one line at his
/// position's drills, so the second name gets half the look at him the
/// first does and the tenth a tenth. A field with 90 staffs on it draws a
/// few times what one with four does, not 20 times: Mercer's mega camp had
/// about 1,400 kids for more than 90 schools (41NBC). Proposed, not
/// confirmed.
fn one_day(rank: usize) -> f64 {
    1.0 / (rank + 1) as f64
}

/// Who comes to the day's satellite camps (people index, host), in person
/// order: the read of `odds_at` with every guest's name in the site's pull,
/// against every school's own camp. A kid at a camp already today stays
/// there, and he goes to one site at most.
pub(crate) fn guests(w: &World, d: Date, sites: &[Guests]) -> Vec<(usize, usize)> {
    let season = d.year();
    let hosts = hosts(w, usize::MAX);
    // Each site's pull from each town: its staffs by the name they bring,
    // each worth less to a kid than the one before (`one_day`).
    let draws: Vec<Vec<(usize, f64, f64)>> = sites
        .iter()
        .map(|s| {
            let mut v: Vec<(usize, f64, f64)> =
                s.staffs.iter().map(|&(j, there)| (j, draw(w, &w.programs[j]), there)).collect();
            v.sort_by(|a, b| (b.1 * b.2).same_cmp(&(a.1 * a.2)).then(a.0.cmp(&b.0)));
            v.iter().enumerate().map(|(r, &(j, dr, there))| (j, dr, there * one_day(r))).collect()
        })
        .collect();
    let at: Vec<(f64, f64)> = sites
        .iter()
        .map(|s| {
            let h = &w.programs[s.host];
            geo::campus(h.state, &h.city)
        })
        .collect();
    let pull: Vec<Vec<Pull>> = (0..sites.len())
        .map(|k| {
            hosts
                .towns
                .par_iter()
                .map(|&t| {
                    let miles = geo::miles_between(t, at[k]);
                    draws[k].iter().fold(Pull::default(), |s, &(_, dr, there)| s.plus(weigh(dr, miles), there))
                })
                .collect()
        })
        .collect();
    let key = w.options.seed as u64 ^ SALT ^ 0x4E15_0000 ^ (d.0 as u64) << 24;
    w.people
        .par_iter()
        .enumerate()
        .with_min_len(4096)
        .filter_map(|(i, q)| {
            let camps = times::june_camps(q, season)?;
            if w.times.of(q.player.id).last().is_some_and(|t| t.date == d) {
                return None;
            }
            let money = q.bg.money.clamp(0.0, 1.0);
            let home = hosts.home(q);
            let town = hosts.town[home];
            let mut asked: Vec<usize> = q.cal.offers.clone();
            asked.extend(q.cal.early_offers.iter().map(|o| o.0));
            asked.sort_unstable();
            asked.dedup();
            let mut them = hosts.sum[town];
            for (dr, c) in asked.iter().filter_map(|&j| hosts.of.get(j).copied().flatten()) {
                them = them.plus(weigh(dr, geo::miles_between(hosts.places[home], c)), OFFERED - 1.0);
            }
            let them = them.to(money);
            let rated = standing(q);
            for (k, s) in sites.iter().enumerate() {
                let mut us = pull[k][town];
                // A staff there that offered him, or has his word, is why he
                // comes; the host's offer warms him to the whole camp.
                for &(j, dr, there) in &draws[k] {
                    let warm = warmth(q, j, false);
                    if warm > 1.0 {
                        let miles = geo::miles_between(hosts.places[home], at[k]);
                        us = us.plus(weigh(dr, miles), there * (warm - 1.0));
                    }
                }
                let here = match q.cal.commit {
                    Some((j, _, _)) if j != s.host && !s.staffs.iter().any(|x| x.0 == j) => COMMITTED,
                    Some(_) => 1.0,
                    None => warmth(q, s.host, false),
                };
                let us = us.to(money);
                let part = |us: f64, them: f64| here * us / (here * us + them).max(1e-12);
                let share = rated * part(us.0, them.0) + (1.0 - rated) * part(us.1, them.1);
                let chance = (1.0 - (-camps * share).same_exp()).min(MOST);
                if key_uniform(key ^ (s.host as u64) << 4, q.player.id as u64) < chance {
                    return Some((i, s.host));
                }
            }
            None
        })
        .collect()
}

/// Whether he has been to your camp this June already.
pub(super) fn at_yours(w: &World, id: u32, season: i32) -> bool {
    w.scouting.dept.looks.get(&id).is_some_and(|v| v.iter().any(|l| l.kind == Kind::Camp && l.date.year() == season))
}

/// A kid your position coach stopped for.
pub(super) struct Flag {
    pub i: usize,
    pub who: u32,
    pub read: reach::Read,
}

/// Your camp day: every camper measured, timed and looked at by his
/// position coach; your coaches' eyes on the walk-ups; one letter.
pub(crate) fn day(w: &mut World, prog: usize, d: Date) {
    // The crowd you stood in this morning, when you ran the camp yourself:
    // an offer you made on the spot changes nobody's day.
    let there = &w.scouting.film.there;
    let morning = there.camps.iter().chain(there.camp.iter()).find(|c| c.date == d);
    let kids: Vec<usize> = match morning {
        Some(c) => c.campers.iter().filter_map(|&id| super::place(w, id)).collect(),
        None => campers(w, prog, d),
    };
    if kids.is_empty() {
        return;
    }
    let board: std::collections::HashSet<usize> = dept::watch(w, prog).into_iter().collect();
    let asked: Vec<u32> = w.scouting.dept.asks.iter().filter(|a| a.1 == Kind::Camp).map(|a| a.0).collect();
    let hc = w.programs[prog].head_coach;
    let you = readers::you(w);
    let mut walk_ups: Vec<(usize, u32)> = Vec::new();
    let mut ours = 0;
    for &i in &kids {
        let q = &w.people[i];
        let (id, kicker) = (q.player.id, q.player.position.is_specialist());
        let man = dept::evaluator_for(w, prog, i).or(hc);
        if !kicker {
            times::your_camp(w, i, prog, d);
        }
        if board.contains(&i) || asked.contains(&id) || leads::lead(w, id).is_some_and(|l| l.live()) {
            ours += 1;
            dept::add(w, id, man.map_or(PERSONNEL, |c| COACH + c as u32), Kind::Camp, d);
            w.scouting.dept.asks.retain(|a| a.0 != id || a.1 != Kind::Camp);
        } else {
            // A walk-up in a group with no coach of its own: your personnel
            // staff watch him, since you can't be at every station.
            let who = man.filter(|&c| you != Some(c)).map_or(PERSONNEL, |c| COACH + c as u32);
            dept::file(w, id, who, Kind::Camp, d);
            walk_ups.push((i, who));
        }
    }
    coaches(w, prog, &walk_ups, d);
    let flags = watch_walk_ups(w, prog, &walk_ups, d);
    letter(w, prog, d, &kids, ours, walk_ups.len(), &flags);
}

/// The high school coaches who came along with their walk-ups: an event
/// with each.
pub(super) fn coaches(w: &mut World, prog: usize, walk_ups: &[(usize, u32)], d: Date) {
    if standing::seat_program(w) != Some(prog) {
        return;
    }
    let mut by: std::collections::BTreeMap<usize, (usize, u32)> = std::collections::BTreeMap::new();
    for &(i, who) in walk_ups {
        by.entry(w.people[i].hs).or_insert((0, who)).0 += 1;
    }
    for (h, (n, who)) in by {
        if n >= BROUGHT
            && let Some(c) = people::head_coach_of(w, h)
        {
            let man = (who >= COACH).then(|| (who - COACH) as usize);
            standing::contact(w, prog, man, c, Contact::Event(1.0), 1.0, d);
        }
    }
}

/// Your position coaches watch the walk-ups in their groups, each by his
/// own eye against your level's floor and by your department's instruction
/// (the best now, or projection), and stop for their best `FLAGS_EACH`. A
/// day in shorts shows less than a season's film (`reach::REEL`).
fn watch_walk_ups(w: &mut World, prog: usize, walk_ups: &[(usize, u32)], d: Date) -> Vec<Flag> {
    // More camps in a June are more of the same sign-ups, not more finds.
    let camps = dates(w, prog, d.year()).len();
    let most = (2 * FLAGS / camps).clamp(FLAGS_LEAST, FLAGS);
    watch_groups(w, prog, walk_ups, d, most)
}

/// Each walk-up read by the man whose code he carries, the best
/// `FLAGS_EACH` of each group kept and the best `most` of the day.
pub(super) fn watch_groups(w: &mut World, prog: usize, walk_ups: &[(usize, u32)], d: Date, most: usize) -> Vec<Flag> {
    leads::classes(w);
    let look = w.scouting.dept.reach_look;
    let level = tips::rank(w.programs[prog].division);
    let played = recruiting::hs_played(w);
    let mut out: Vec<Flag> = Vec::new();
    for g in 0..Group::ALL.len() {
        let mine: Vec<(usize, u32)> = walk_ups
            .iter()
            .copied()
            .filter(|x| Group::of(w.people[x.0].player.position) as usize == g)
            .filter(|x| {
                let p = &w.people[x.0];
                !p.player.position.is_specialist() && leads::end_of(w, prog, p, d).is_none()
            })
            .collect();
        let Some(&(_, who)) = mine.first() else { continue };
        let Some(r) = readers::reader(w, Staff::Program(prog), who, g) else { continue };
        let eye = reach::Eye { key: r.key, judge: r.judge, potential: r.potential };
        let ww = &*w;
        let mut v: Vec<Flag> = mine
            .par_iter()
            .filter_map(|&(i, who)| reach::read_one(ww, eye, i, look, level, &played).map(|read| Flag { i, who, read }))
            .collect();
        v.sort_by(|a, b| order(look, a, b));
        v.truncate(FLAGS_EACH);
        out.extend(v);
    }
    out.sort_by(|a, b| order(look, a, b));
    out.truncate(most);
    out
}

/// The best first: on projection the projections, then by claim and read.
pub(super) fn order(look: Look, a: &Flag, b: &Flag) -> std::cmp::Ordering {
    let first = |r: &reach::Read| (look == Look::Projection && r.projected) as u8;
    first(&b.read)
        .cmp(&first(&a.read))
        .then(b.read.claim.cmp(&a.read.claim))
        .then(b.read.at.same_cmp(&a.read.at))
        .then(a.i.cmp(&b.i))
}

/// The state he plays high school football in, or lives in.
pub(super) fn state_of(w: &World, p: &Person) -> usize {
    w.high_schools.get(p.hs).map_or(p.home_state, |h| h.state)
}

/// How many states a camp's campers came from, and the furthest.
pub fn from_states(w: &World, prog: usize, ids: impl Iterator<Item = u32>) -> (usize, Option<usize>) {
    let mut seen = std::collections::BTreeSet::new();
    for id in ids {
        if let Some(i) = super::place(w, id) {
            seen.insert(state_of(w, &w.people[i]));
        }
    }
    let home = w.programs[prog].state;
    let furthest = seen
        .iter()
        .copied()
        .filter(|&s| s != home)
        .max_by(|&a, &b| geo::miles(home, a).same_cmp(&geo::miles(home, b)).then(b.cmp(&a)));
    (seen.len(), furthest)
}

/// "from 23 states", "from Ohio" when they are all from one.
pub fn from_words(w: &World, prog: usize, ids: &[u32]) -> String {
    let (n, _) = from_states(w, prog, ids.iter().copied());
    if n == 1 {
        let home = ids.first().and_then(|&id| super::place(w, id)).map(|i| state_of(w, &w.people[i]));
        return home.map_or(String::new(), |s| format!("from {}", facts::state_name(&w.states[s].code)));
    }
    format!("from {n} states")
}

/// The kids at your camp you can take in yourself in the time you have:
/// every one when the crowd is small enough; else a keyed part of it,
/// the kids you already work first when you stand where your staff puts
/// them (`known`).
pub(crate) fn in_sight(w: &World, ids: &[u32], most: usize, salt: u64, known: bool) -> Vec<u32> {
    if ids.len() <= most {
        return ids.to_vec();
    }
    let key = w.options.seed as u64 ^ SALT ^ salt ^ (w.today.0 as u64) << 24;
    let mut v: Vec<(bool, f64, u32)> =
        ids.iter().map(|&id| (known && !matters(w, id), key_uniform(key, id as u64), id)).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.same_cmp(&b.1)).then(a.2.cmp(&b.2)));
    v.truncate(most);
    v.into_iter().map(|x| x.2).collect()
}

/// The campers in the group you coach yourself: the kids you work first,
/// then as many of the rest as one group holds.
pub(crate) fn your_group(w: &World, campers: &[u32], g: Group) -> Vec<u32> {
    let all: Vec<u32> = campers
        .iter()
        .copied()
        .filter(|&id| super::place(w, id).is_some_and(|i| Group::of(w.people[i].player.position) == g))
        .collect();
    let mut v = in_sight(w, &all, GROUP_SEEN, 0x6C0A, true);
    v.sort_unstable();
    v
}

/// A kid you already work: a live lead, your offer, or three stars.
pub fn matters(w: &World, id: u32) -> bool {
    leads::lead(w, id).is_some_and(|l| l.live())
        || super::place(w, id).is_some_and(|i| {
            let p = &w.people[i];
            p.stars >= 3 || matches!(readers::seat_staff(w), Some(Staff::Program(c)) if p.cal.offers.contains(&c))
        })
}

/// The night's letter from the man who runs your camp: how many came and
/// from where, and the walk-ups your coaches stopped for, each a lead with
/// his measured size and his laser forty.
fn letter(w: &mut World, prog: usize, d: Date, kids: &[usize], ours: usize, walked: usize, flags: &[Flag]) {
    if w.career.is_none() {
        return;
    }
    let staff = readers::personnel(w, prog);
    let Some(s) = staff.first() else { return };
    let (name, job, key) = (s.name.clone(), s.job, s.key ^ SALT);
    let ids: Vec<u32> = kids.iter().map(|&i| w.people[i].player.id).collect();
    let (states, furthest) = from_states(w, prog, ids.iter().copied());
    let n = kids.len();
    let mut open = format!(
        "{} {} came to camp today {}",
        num(n as i64),
        if n == 1 { "kid" } else { "kids" },
        from_words(w, prog, &ids)
    );
    if states > 2
        && let Some(f) = furthest
    {
        open.push_str(&format!(", as far as {}", facts::state_name(&w.states[f].code)));
    }
    open.push('.');
    if ours > 0 && walked > 0 {
        open.push_str(&format!(
            " {} {} on our board or our leads; {} signed up on {} own.",
            num(ours as i64),
            if ours == 1 { "was" } else { "were" },
            num(walked as i64),
            if walked == 1 { "his" } else { "their" }
        ));
    } else if walked == 0 {
        open.push_str(" All of them were on our board or our leads.");
    } else {
        open.push_str(" All of them signed up on their own.");
    }
    open.push_str(" Every one is measured and timed.");
    if !days(d.year()).contains(&d) {
        open.push_str(" The staff ran this one; the Saturdays are yours.");
    }
    let mut body = vec![open];
    let on_leads = leads::seat(w) == Some(prog);
    let found = flag_lines(w, prog, d, flags, (&name, key), leads::How::Camp, &mut body);
    let subject = match found.len() {
        0 => {
            if walked > 0 {
                body.push("Our coaches worked every group. Nobody who walked up stood out at our level.".into());
            }
            format!("Camp: {} kids {}", num(n as i64), from_words(w, prog, &ids))
        }
        1 => {
            if on_leads {
                body.push("He's on your leads.".into());
            }
            format!("Camp: {} kids, and one to look at", num(n as i64))
        }
        k => {
            if on_leads {
                body.push("They're on your leads.".into());
            }
            format!("Camp: {} kids, and {k} to look at", num(n as i64))
        }
    };
    let mut m = crate::world::storylines::credit::mail(
        w,
        &format!("nr9camp{}", d.0),
        Head::Email,
        name.clone(),
        crate::text::upper_first(job),
        subject,
    );
    m.body = body;
    m.sign = name;
    m.keys = 1 << 2;
    m.about = found.first().map(|&id| (0, id));
    m.count = n as u32;
    m.ids = found;
    m.minute = 18 * 60 + 30;
    crate::world::storylines::credit::send(w, m);
}

/// The kids your coaches stopped for, a line each in the letter, and each
/// a lead (`how`) when you work Ground: who he is, his measured size and
/// laser forty, his offers and the coach's claim. The ids, in order.
pub(super) fn flag_lines(
    w: &mut World,
    prog: usize,
    d: Date,
    flags: &[Flag],
    (name, key): (&str, u64),
    how: leads::How,
    body: &mut Vec<String>,
) -> Vec<u32> {
    let name = name.to_string();
    let on_leads = leads::seat(w) == Some(prog);
    let mut found: Vec<u32> = Vec::new();
    for (k, f) in flags.iter().enumerate() {
        let i = f.i;
        let r = readers::reader(w, Staff::Program(prog), f.who, Group::of(w.people[i].player.position) as usize);
        let man = r.as_ref().map_or_else(|| name.clone(), |r| r.name.clone());
        let voice = Speaker { key: key ^ f.who as u64, tags: vec!["coach", "college"] };
        let note = f.read.projected.then(|| {
            projection::words(w, i, &f.read.why, f.read.raw, &voice, false, key ^ ((d.0 as u64) << 20) ^ k as u64)
        });
        let p = &w.people[i];
        let id = p.player.id;
        let b = crate::body::body_now(&p.player);
        let (h, lb) = (crate::body::height_text(b.height.round()), b.weight.round());
        let t = reach::forty(w, id).filter(|x| x.1).map(|x| x.0);
        let mut said = match t {
            Some(t) => format!("Measured {h}, {lb} lb, and ran a {t:.2} on the laser."),
            None => format!("Measured {h}, {lb} lb."),
        };
        said.push(' ');
        said.push_str(&offers_words(p));
        if let Some(t) = note {
            said.push(' ');
            said.push_str(&t);
        }
        said.push_str(&format!(" {}.", tips::CLAIMS[f.read.claim.min(2) as usize]));
        body.push(format!(
            "{link} ({pos}, {school}, {state}, {class}), {man}'s group: {said}",
            link = crate::world::folk::player_link(w, i),
            pos = p.player.position,
            school = w.school_name(p.hs),
            state = w.states[state_of(w, p)].code,
            class = leads::class_name(w, p.class_of),
        ));
        found.push(id);
        if on_leads {
            let lead = leads::Lead {
                kid: id,
                since: d,
                how,
                from: None,
                tipper: Some(man),
                man: leads::man_for(w, prog, i),
                level: 0,
                said,
                height: Some(b.height as f32),
                forty: t,
                clock: Some(leads::Clock::Laser),
                claim: Some(f.read.claim),
                projected: f.read.projected,
                news: Vec::new(),
                word: None,
                dropped: false,
                closed: None,
                again: None,
            };
            leads::add(w, lead);
        }
    }
    found
}

/// Who has offered him, in a few words.
pub(super) fn offers_words(p: &Person) -> String {
    let n = p.cal.offers.len() + p.cal.early_offers.iter().filter(|o| !p.cal.offers.contains(&o.0)).count();
    match n {
        0 => "No offers.".into(),
        1 => "One offer.".into(),
        n => format!("{n} offers."),
    }
}
