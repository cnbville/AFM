//! What every program's own staff makes of the men in the portal (the final
//! college pass, piece 29).
//!
//! The portal's market was built on one public read of each man's season,
//! the same number at every school the day he entered. Only your staff
//! worked for its reads (`scouting::portal_tape`, lane J11): no AI staff had
//! to find the hours for a man, and none could misjudge one.
//!
//! Now every staff works the portal as yours does, by the same functions. On
//! the nights staffs are at the tape (`portal_tape::works`) its personnel
//! people and its position coaches watch the men it could use, the best for
//! its own room first and the ones a better school will take last, as many as
//! their hours allow (`portal_tape::hours`). What a look shows follows the
//! eye of the man who watched and how much of him there is on tape
//! (`file::now_read`, the read your own file is made of). The staff sets that
//! against his season, which everyone can see; the surer of the two counts for
//! more, and a man who has never played in college is mostly what his tape
//! says (`weigh`).
//!
//! The grade decides the rest (`suitors`): whether the staff goes after him,
//! the role it has for him and what it bids. For a man's first days
//! (`CALL_DAYS`) staffs call on what everyone can see; a staff that hasn't
//! watched him by then lets him go, unless it has a tie to him. So a rushed
//! read can be wrong, two staffs seldom agree, and the school that wins a man
//! is often the one that liked him best.
//!
//! Sizes proposed, not confirmed.

use crate::same::Same;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use rayon::prelude::*;

use super::{NATIONAL, PortalMarket, Why, competition_discount, counted_rosters, goes, in_reach, plays_far_down};
use super::{portal_left, sits_by_level, transfer_level};
use crate::calendar::Date;
use crate::positions::{POSITION_COUNT, Position};
use crate::world::coach::Group;
use crate::world::data::{DIVISION_COUNT, Division};
use crate::world::scouting::file::{Norms, Reader, now_read};
use crate::world::scouting::footage::{Footage, footage};
use crate::world::scouting::portal_tape::{self, Listed, PASS_SD};
use crate::world::scouting::readers::{self, RawLook, Staff};
use crate::world::scouting::{Kind, dept};
use crate::world::{Stage, World};

/// How many days staffs call an entrant on what everyone can see of him.
/// After them only a staff that has watched him is still after him. The
/// first men in decide on their third day.
pub(crate) const CALL_DAYS: i32 = 3;

/// How far a college season may read from what a man is, in rating points
/// (measured on seed 421's portal of January 2027, `portal_check`: 3.0,
/// however much he played).
const SEASON_OFF: f64 = 3.0;

/// The same for a man who has never played in college, read by what men of
/// his stars showed first (`nil_bid::Unproven`; measured there: 5.1).
const UNPROVEN_OFF: f64 = 5.0;

/// How far a point a man clears a better level's bar by puts him down a
/// staff's list: he will have better offers.
const LEAVES: f64 = 2.0;

/// What a tie to him (a deal his people made, a coach he follows, a friend's
/// call) puts him up the list, in rating points: his tape goes first.
const TIE: f64 = 30.0;

/// The most nights a save from before this file catches up on
/// (`after_load`).
const CATCH_UP: i32 = 12;

/// Trials only (`AFM_PORTAL_TAPE`): `off` leaves every AI staff on the
/// public read, as before; `film` grades him by the tape alone.
#[derive(Clone, Copy, PartialEq)]
enum Arm {
    Off,
    Film,
    Weighed,
}

static ARM: LazyLock<Arm> = LazyLock::new(|| match std::env::var("AFM_PORTAL_TAPE").as_deref() {
    Ok("off") => Arm::Off,
    Ok("film") => Arm::Film,
    _ => Arm::Weighed,
});

/// What a program's staff has on an entrant from his tape.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct File {
    pub(super) id: u32,
    /// Who watched him first and the day he did (`readers`' codes).
    first: (u32, Date),
    /// The second look, his position coach's as a rule.
    second: Option<(u32, Date)>,
    /// What the staff makes of him, as a season's play at his old school's
    /// level, and how far off it may be.
    pub(super) grade: f32,
    sd: f32,
}

impl PortalMarket {
    /// Whether the staffs have had a night at the tape since the portal
    /// opened (an older save's haven't until it loads).
    pub(super) fn worked(&self) -> bool {
        !self.files.is_empty()
    }

    /// What program `j`'s staff makes of entrant `id` once it has watched
    /// him: his play at his old school's level.
    pub(super) fn own(&self, j: usize, id: u32) -> Option<f64> {
        let v = self.files.get(j)?;
        v.binary_search_by_key(&id, |f| f.id).ok().map(|x| v[x].grade as f64)
    }
}

/// The seasons a new staff gets of the `left` he has: one fewer when he sits
/// out his first there.
pub(super) fn gets(left: u32, sits: bool) -> u32 {
    left - (sits as u32).min(left)
}

/// An entrant as every staff has him before its own tape.
struct Man {
    i: usize,
    id: u32,
    /// The school he leaves.
    c: usize,
    from: Division,
    pos: Position,
    k: usize,
    group: Group,
    why: Why,
    serious: bool,
    /// His season as everyone reads it and how far off that may be.
    play: f64,
    off: f64,
    left: u32,
    /// Where he would sit out his first season (`would_sit`), by division.
    sits: [bool; DIVISION_COUNT],
    /// He would play on two levels down (`plays_far_down`).
    down: bool,
    /// A junior college can still play him.
    juco: bool,
    /// How far he clears what each of Division I's levels holds out for.
    clears: [f64; 3],
    foot: Footage,
    norms: Norms,
    numbers: Vec<RawLook>,
}

/// The men in the pool on day `d`, by id.
fn pool(w: &World, mk: &PortalMarket, d: Date) -> Vec<Man> {
    let mut v: Vec<Man> = w
        .portal_pending
        .par_iter()
        .filter_map(|&i| {
            let p = &w.people[i];
            let (e, c) = (p.cal.portal?, p.college?);
            if p.stage != Stage::College || e.on_hold() || e.entered > d {
                return None;
            }
            let from = w.programs[c].division;
            let pos = p.player.position;
            let (k, left) = (pos.index(), portal_left(w, mk, i));
            let play = crate::world::nil_bid::market_read(w, p, &mk.unproven);
            let foot = footage(w, i);
            let sits = sits_by_level(w, p);
            let clears = NATIONAL.map(|level| {
                let there = if level == Division::FCS as usize { Division::FCS } else { Division::FBS };
                mk.clears(
                    level,
                    k,
                    play - competition_discount(from) + competition_discount(there),
                    gets(left, sits[there as usize]),
                )
            });
            Some(Man {
                i,
                id: p.player.id,
                c,
                from,
                pos,
                k,
                group: Group::of(pos),
                why: Why::from_reason(e.why),
                serious: mk.serious.contains(&i),
                play,
                off: if crate::world::nil_bid::shown(w, p).is_some() { SEASON_OFF } else { UNPROVEN_OFF },
                left,
                sits,
                down: plays_far_down(w, mk.label, i),
                juco: crate::world::eligibility::juco_open(p),
                clears,
                foot,
                norms: readers::norms(w, readers::Staff::Program(c), i),
                numbers: readers::numbers_looks(w, i),
            })
        })
        .collect();
    v.sort_by_key(|m| m.id);
    v.dedup_by_key(|m| m.id);
    v
}

/// What the staffs' night reads besides the men themselves.
struct Night<'a> {
    w: &'a World,
    mk: &'a PortalMarket,
    pool: &'a [Man],
    /// Each program's men and signees against its roster limit.
    counted: &'a [usize],
    /// Entrants with a tie to a program: a bought head start or a friend's
    /// placement, a coach he follows, a call that made its staff look.
    ties: &'a HashSet<(u32, usize)>,
    d: Date,
    /// The part of the day's tape watched, from and to.
    part: (f64, f64),
}

/// The men program `j` has a use for and could get, best first, as its
/// people's list for the tape: who would make its room and clear what
/// schools like it hold out for (the same bars its call reads, `suitors`),
/// on its own grade where it has one, else on his season, given the benefit
/// of the doubt that read leaves.
fn listed(n: &Night, j: usize, files: &[File]) -> Vec<Listed> {
    let (w, mk) = (n.w, n.mk);
    let prog = &w.programs[j];
    let d = prog.division;
    let limit = crate::world::ncaa::roster_limits(prog, mk.season).0;
    let level = transfer_level(prog, w.year);
    let better = NATIONAL.iter().position(|&x| x == level).unwrap_or(NATIONAL.len());
    let deep = if n.counted[j] + 5 <= limit { 3 } else { 2 };
    let mut v: Vec<(f64, Listed)> = n
        .pool
        .iter()
        .filter_map(|m| {
            if m.c == j || (d == Division::JUCO && !m.juco) {
                return None;
            }
            let file = files.binary_search_by_key(&m.id, |f| f.id).ok().map(|x| &files[x]);
            let (grade, sd) = file.map_or((m.play, m.off), |f| (f.grade as f64, f.sd as f64));
            let play = grade - competition_discount(m.from) + competition_discount(d);
            let two = deep * prog.installed.places(m.pos).starters;
            let over = mk.makes(j, m.k, play, two).min(mk.clears(level, m.k, play, gets(m.left, m.sits[d as usize])));
            let tie = n.ties.contains(&(m.id, j));
            if !tie {
                let far = d as usize >= m.from as usize + 2 && !m.down && m.why != Why::Dismissed;
                let starts = play >= mk.medians[d as usize][m.k];
                if over + PASS_SD * sd < 0.0
                    || far
                    || !goes(m.why, m.from, d, m.serious, starts)
                    || !in_reach(w, j, m.i, m.c)
                {
                    return None;
                }
            }
            if m.left < 2 && m.sits[d as usize] {
                return None;
            }
            let gone = m.clears[..better].iter().fold(0.0, |a: f64, &x| a.max(x));
            let rank = over.min(TIE) - LEAVES * gone + if tie { TIE } else { 0.0 };
            Some((rank, Listed { id: m.id, group: m.group, worth: true, seen: file.is_some() }))
        })
        .collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.id.cmp(&b.1.id)));
    v.into_iter().map(|x| x.1).collect()
}

/// Program `j`'s night at the tape: its people watch, each man at most
/// twice, and the staff grades the men it watched. Gives its files, without
/// the men who have left the pool.
fn night_at(n: &Night, j: usize) -> Vec<File> {
    let (w, mk) = (n.w, n.mk);
    let man = |id: u32| n.pool.binary_search_by_key(&id, |m| m.id).ok().map(|x| &n.pool[x]);
    let mut files: Vec<File> =
        mk.files.get(j).map_or_else(Vec::new, |v| v.iter().filter(|f| man(f.id).is_some()).cloned().collect());
    let prog = &w.programs[j];
    let staff = Staff::Program(j);
    // Your own staff's looks are in your file (`portal_tape::watch`). The
    // service academies take no transfers, a school without football next
    // fall signs nobody, and a roster past its limit has no place to give.
    if readers::seat_staff(w) == Some(staff)
        || !crate::world::ncaa::takes_transfers(prog)
        || !prog.plays(mk.season)
        || n.counted[j] > crate::world::ncaa::roster_limits(prog, mk.season).0
    {
        return files;
    }
    let list = listed(n, j, &files);
    if list.is_empty() {
        return files;
    }
    let people = readers::personnel(w, j);
    let by = |id: u32, who: u32| {
        files.binary_search_by_key(&id, |f| f.id).is_ok_and(|x| files[x].second.is_some() || files[x].first.0 == who)
    };
    let looks = portal_tape::hours(w, j, &people, &list, &by, n.part);
    let mut seen: Vec<u32> = Vec::with_capacity(looks.len());
    for (who, id) in looks {
        match files.binary_search_by_key(&id, |f| f.id) {
            Ok(x) => files[x].second = Some((who, n.d)),
            Err(x) => files.insert(x, File { id, first: (who, n.d), second: None, grade: 0.0, sd: 0.0 }),
        }
        seen.push(id);
    }
    seen.sort_unstable();
    seen.dedup();
    // The numbers are on every man the staff looks at, where it has someone
    // to run them (`readers::evidence`).
    let numbers = readers::has_analytics(w, staff);
    let mut cast: HashMap<(u32, usize), Option<Reader>> = HashMap::new();
    for id in seen {
        let (Some(m), Ok(x)) = (man(id), files.binary_search_by_key(&id, |f| f.id)) else { continue };
        let f = &mut files[x];
        let mut raw: Vec<RawLook> = vec![(f.first.0, Kind::PortalFilm, f.first.1)];
        raw.extend(f.second.map(|(who, on)| (who, Kind::PortalFilm, on)));
        if numbers {
            raw.extend(m.numbers.iter().copied());
        }
        let group = m.group as usize;
        let (readers, looks, _) = readers::assemble(raw, |who| {
            cast.entry((who, group)).or_insert_with(|| readers::reader(w, staff, who, group)).clone()
        });
        let film = now_read(w, m.i, &m.foot, &readers, &looks, &m.norms);
        let (grade, sd) = weigh((m.play, m.off), (film.0 + mk.form(m.from, m.k), film.1));
        (f.grade, f.sd) = (grade as f32, sd as f32);
    }
    files
}

/// A staff's grade of him from his season and its tape of him, each a read
/// and how far off it may be: the surer one counts for more.
fn weigh(season: (f64, f64), film: (f64, f64)) -> (f64, f64) {
    if *ARM == Arm::Film {
        return film;
    }
    let (a, b) = (season.1 * season.1, film.1 * film.1);
    let share = a / (a + b).max(1e-9);
    (season.0 + share * (film.0 - season.0), (share * b).sqrt())
}

/// Every program's answer to `f` on day `d`, over a part of its hours.
fn each<T: Send>(
    w: &World,
    mk: &PortalMarket,
    d: Date,
    part: (f64, f64),
    f: impl Fn(&Night, usize) -> T + Sync,
) -> Vec<T> {
    let pool = pool(w, mk, d);
    let mut ties: HashSet<(u32, usize)> = crate::world::folk::backchannel::bonds(w).into_keys().collect();
    ties.extend(w.coach_follows.iter().map(|f| (f.0, f.1)));
    ties.extend(crate::world::ground::favors::looked(w));
    let counted = counted_rosters(w, mk.season);
    let n = Night { w, mk, pool: &pool, counted: &counted, ties: &ties, d, part };
    (0..w.programs.len()).into_par_iter().map(|j| f(&n, j)).collect()
}

/// The staffs' work on day `d`, over a part of its hours (from and to: 0 to
/// 1 is a day's).
fn work(w: &mut World, d: Date, part: (f64, f64)) {
    if *ARM == Arm::Off {
        return;
    }
    let Some(mut mk) = w.portal_market.take() else { return };
    mk.files = each(w, &mk, d, part, night_at);
    w.portal_market = Some(mk);
}

/// Every AI staff's night at the portal's tape (`scouting::day`).
pub(crate) fn night(w: &mut World, d: Date) {
    if w.portal_market.is_some() && portal_tape::works(w, d) {
        work(w, d, portal_tape::night_part(w, d));
    }
}

/// A part of the opening day at the AI's staffs, through the afternoon as
/// yours watch it (`portal_day::step`).
pub(crate) fn slice(w: &mut World, d: Date, part: (f64, f64)) {
    work(w, d, part);
}

/// A save from before every staff kept its own reads (2026-12-25), with men
/// in the portal: the nights since the first of them entered are worked at
/// once.
pub(crate) fn after_load(w: &mut World) {
    if w.portal_market.as_ref().is_none_or(PortalMarket::worked) {
        return;
    }
    let entered = w.portal_pending.iter().filter_map(|&i| w.people[i].cal.portal);
    let first = entered.filter(|e| !e.on_hold() && e.entered < w.today).map(|e| e.entered).min();
    if let Some(first) = first {
        work(w, w.today.add(-1), (0.0, first.days_to(w.today).min(CATCH_UP) as f64));
    }
}

/// Your new program's staff keeps what it has seen of the portal: its looks
/// go to your file with the job (`portal_tape::after_load`).
pub(crate) fn hand_over(w: &mut World, prog: usize) {
    let Some(files) = w.portal_market.as_mut().and_then(|mk| mk.files.get_mut(prog)).map(std::mem::take) else {
        return;
    };
    for f in files {
        for (who, on) in [Some(f.first), f.second].into_iter().flatten() {
            dept::file(w, f.id, who, Kind::PortalFilm, on);
        }
    }
}

/// How far a starter's season reads from what he is today, the middle one at
/// each division and spot (`pairs`: division, spot, his play less his
/// rating): it puts what a tape shows on the scale the rooms are read on.
pub(super) fn form(pairs: impl Iterator<Item = (Division, usize, f64)>) -> Vec<[f32; POSITION_COUNT]> {
    let mut v: Vec<[Vec<f64>; POSITION_COUNT]> = vec![Default::default(); crate::world::data::DIVISION_COUNT];
    for (d, k, x) in pairs {
        v[d as usize][k].push(x);
    }
    v.iter_mut()
        .map(|spots| {
            std::array::from_fn(|k| {
                spots[k].sort_by(f64::same_cmp);
                spots[k].get(spots[k].len() / 2).map_or(0.0, |&x| x as f32)
            })
        })
        .collect()
}

/// Trial tooling (`debug::portal_men`).
#[cfg(feature = "debug")]
pub(crate) fn men(w: &World) -> Vec<crate::debug::PortalMan> {
    let Some(mk) = w.portal_market.as_ref() else { return Vec::new() };
    pool(w, mk, w.today)
        .par_iter()
        .map(|m| crate::debug::PortalMan {
            person: m.i,
            play: m.play,
            off: m.off,
            truth: w.people[m.i].player.overall() + mk.form(m.from, m.k),
            reads: mk
                .files
                .iter()
                .enumerate()
                .filter_map(|(j, v)| {
                    let f = &v[v.binary_search_by_key(&m.id, |f| f.id).ok()?];
                    Some((j, f.grade as f64, f.sd as f64, 1 + f.second.is_some() as u8))
                })
                .collect(),
        })
        .collect()
}

/// Trial tooling (`debug::portal_lists`): each program's men worth a tape
/// today and how many of them nobody there has watched.
#[cfg(feature = "debug")]
pub(crate) fn lists(w: &World) -> Vec<(usize, usize)> {
    let Some(mk) = w.portal_market.as_ref() else { return Vec::new() };
    each(w, mk, w.today, (0.0, 1.0), |n, j| {
        let v = listed(n, j, mk.files.get(j).map_or(&[][..], |v| &v[..]));
        (v.len(), v.iter().filter(|x| !x.seen).count())
    })
}

/// Tests: what program `j`'s staff has on entrant `id`: its grade and who
/// watched him.
#[cfg(test)]
pub(crate) fn watched(w: &World, j: usize, id: u32) -> Option<(f64, Vec<u32>)> {
    let v = w.portal_market.as_ref()?.files.get(j)?;
    let f = &v[v.binary_search_by_key(&id, |f| f.id).ok()?];
    Some((f.grade as f64, [Some(f.first), f.second].into_iter().flatten().map(|x| x.0).collect()))
}

/// Tests: another grade of entrant `id` at program `j`.
#[cfg(test)]
pub(crate) fn regrade(w: &mut World, j: usize, id: u32, grade: f64) {
    let v = &mut w.portal_market.as_mut().unwrap().files[j];
    let x = v.binary_search_by_key(&id, |f| f.id).unwrap();
    v[x].grade = grade as f32;
}

/// Tests: the market as a save from before this file holds it.
#[cfg(test)]
pub(crate) fn forget(w: &mut World) {
    let mk = w.portal_market.as_mut().unwrap();
    (mk.files, mk.form) = (Vec::new(), Vec::new());
}
