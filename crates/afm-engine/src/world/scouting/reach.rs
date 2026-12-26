//! The kids who reach out to you (national recruiting NR7,
//! `docs/design/national-recruiting.md`, "NR7: the kids who reach out to
//! you"): every week kids who want your school send their film, from
//! everywhere, more of them the bigger your name and most of them far below
//! your level. Your personnel staff skims what it has time for, reads each
//! kid two ways by its eye (his film today and what he'll be: the
//! developer's loop's reads, lane DL1), and flags the ones that clear your
//! level's floor by your instruction: the best now, or projection (`sort`:
//! each staffer's best up to his full tapes, the department's best five a
//! week). A flagged kid's full tape is watched (a film look in his file),
//! he goes on your leads, and the week's flags land on your desk in one
//! letter.
//!
//! Who reaches out (`chances`, `weekly`): a high school kid of the next two
//! classes who hopes to play in college (his film's place in his class), as
//! much as his ambition and his family's means let him, less once other
//! schools recruit him and never once he's yours or signed. He spreads a
//! set number of contacts a week (`CONTACTS`) over the schools he wants: by
//! level, the levels he reads himself at, well above where his film is
//! (`SELF_READ`, `aim`), Division I most and junior colleges least
//! (`appeal`); within a level, by each school's name and how near it is,
//! the small levels nearer to home (`local`); and a share to the national
//! names he dreams of (`DREAM`), the biggest names taking most of it. Your
//! share is your school's
//! weight among its division's schools as his state sees them, so a kid
//! sends the same number of contacts wherever he lives. Film comes in the
//! mail before 2008, as online links from 2008 (the film rules' year,
//! `dept::college_day`) and by social messages too from 2012 (`era`), most
//! in the winter after the season (`MONTH`).
//!
//! Every AI staff in Division I hears from the same kids by the same read
//! (national recruiting NR15): `written` what a kid has sent by a day,
//! `Shares` each school's part of it. Every size here is the build's pick,
//! proposed, not confirmed.

use rayon::prelude::*;

use super::Kind;
use super::dept::{self, Look};
use super::readers::{self, PERSONNEL, Personnel};
use crate::calendar::Date;
use crate::world::data::DIVISION_COUNT;
use crate::world::desk::Head;
use crate::world::folk::tips;
use crate::world::folk::voice::{Facts, Pen, Speaker};
use crate::world::ground::{leads, projection};
use crate::world::season::{key_normal, key_uniform};
use crate::world::{Division, Person, Stage, World, geo, recruiting};

/// Contacts a kid who hopes to play in college sends a week in a middle
/// month of the online era, at a middle ambition and his whole hope:
/// about 50 schools over his last two years in high school (`CLASS`), what
/// recruiting advice tells a kid to send.
pub const CONTACTS: f64 = 0.5;
/// How much each of the next two classes reaches out: the next class
/// (junior spring to senior fall) fully, the one after (sophomore spring
/// to junior fall) a little under half as much.
pub const CLASS: [f64; 2] = [1.0, 0.45];
/// A kid hopes to play in college by his film's place in his class: none
/// below the 30th percentile, fully from the 70th.
pub const HOPE: (f64, f64) = (0.3, 0.7);
/// Kids read themselves higher than their film: at a share of their class
/// this many times smaller (the top 20% of a class reads itself in the top
/// 5%).
pub const SELF_READ: f64 = 4.0;
/// How far below a level a kid still aims at it: at `1 + AIM_REACH` times
/// its share of a class he aims at it half as much.
pub const AIM_REACH: f64 = 4.0;
/// The least a level he reads himself above gets of him.
pub const AIM_FLOOR: f64 = 0.05;
/// The share of a kid's contacts that go to the national names he dreams
/// of at an ambition of 10 (twice as much at 20), at most `DREAM_MAX`.
pub const DREAM: f64 = 0.3;
pub const DREAM_MAX: f64 = 0.5;
/// A nameless school's weight in a kid's want, against 1 for its level's
/// biggest name.
pub const NAME_FLOOR: f64 = 0.3;
/// The least a school far from home weighs in his want, against 1 next
/// door.
pub const FAR: f64 = 0.05;
/// From 2012 this share of the kids who reach out send a social message,
/// the rest an email.
pub const SOCIAL: f64 = 0.4;
/// By month, January first: most in the winter after the season, when the
/// new film is cut, least in August's camp.
pub const MONTH: [f64; 12] = [1.3, 1.3, 1.1, 1.0, 1.0, 0.9, 0.8, 0.7, 0.8, 0.9, 1.0, 1.2];
/// Tapes one staffer skims a week at a work rate of 10 (about a minute
/// each, on top of his own week): 0.6 + 0.04 × work of it.
pub const SKIM: f64 = 250.0;
/// Full tapes a staffer watches a week for the kids he flags (about 40
/// minutes each).
pub const FULL_TAPES: usize = 2;
/// The most kids your department passes you a week: its best by claim and
/// read (the head of it sends one shortlist).
pub const FLAG_MAX: usize = 5;
/// A reel is his best plays cut together: the skim misses by this much a
/// full read's miss (`projection::miss`).
pub const REEL: f64 = 1.25;
/// Weeks the department screen keeps.
pub const WEEKS: usize = 26;

/// Keeps the inbox's draws apart from every other keyed draw.
const SALT: u64 = 0x4EAC_0007;

/// The Monday letter's parts in the line bank (`reached_out.txt`).
pub const PARTS: [&str; 6] = [
    "scouting.reach.open",
    "scouting.reach.sent.mail",
    "scouting.reach.sent.email",
    "scouting.reach.sent.message",
    "scouting.reach.claim",
    "scouting.reach.close",
];

/// How a kid's film came.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Channel {
    /// A tape in the mail (before 2008).
    Mail,
    /// An email with his online film.
    Email,
    /// A social message with his film.
    Message,
}

/// A kid your staff flagged.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Flag {
    pub kid: u32,
    /// The staffer who flagged him (reader code).
    pub who: u32,
    /// His claim: 0 worth a look, 1 can play for you, 2 a sure thing.
    pub claim: u8,
    /// Flagged on what he'll be, not what he is.
    pub projected: bool,
    pub channel: Channel,
}

/// One week of kids who reached out (the department screen's rows).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Week {
    /// The Monday the week's film was sorted.
    pub date: Date,
    /// Kids who reached out in the week, and how.
    pub came: u32,
    pub mail: u32,
    pub email: u32,
    pub message: u32,
    /// Kids your staff got through, and the ones of those it already had
    /// tape of.
    pub skimmed: u32,
    pub known: u32,
    /// Kids who cleared your level's floor on the skim, and the ones the
    /// staff had the time to watch in full and flag.
    pub cleared: u32,
    pub flagged: Vec<Flag>,
    /// What they sorted for.
    pub look: Look,
    /// Staffers who sorted (the free ones: not on an assignment).
    pub sorters: u8,
}

/// A level's share of a class (`tips::bar`).
fn share(d: Division) -> f64 {
    1.0 - tips::bar(false, tips::rank(d))
}

/// How hard a kid aims at a level from where he reads himself on it: `q`
/// is his share of his class over the level's, read up by `SELF_READ`.
/// Below 1 he reads himself above it, and leans to the level above, except
/// at the top. Above 1 he reaches up to it, less the further it is.
pub fn aim(q: f64, top: bool) -> f64 {
    if q <= 1.0 { if top { 1.0 } else { q.max(AIM_FLOOR) } } else { 1.0 / (1.0 + ((q - 1.0) / AIM_REACH).powi(2)) }
}

/// How much a kid's film goes to a level he reads himself at: the levels
/// everyone knows most, least to the NAIA and to a junior college, which a
/// kid comes to late, after signing day, more than he sends it his film.
fn appeal(d: Division) -> f64 {
    match d {
        Division::FBS => 1.0,
        Division::FCS => 0.9,
        Division::D2 | Division::D3 => 0.8,
        Division::NAIA => 0.5,
        Division::JUCO => 0.4,
    }
}

/// How local each level's contacts are: miles read this many times longer
/// in a kid's closeness curve (FBS as `recruiting::closeness` reads them,
/// Division III twice as long).
fn local(d: Division) -> f64 {
    match d {
        Division::FBS => 1.0,
        Division::FCS => 1.3,
        Division::D2 => 1.6,
        Division::NAIA | Division::JUCO => 1.8,
        Division::D3 => 2.0,
    }
}

/// A school's weight in a kid's want inside its level: its name and how
/// near it is.
fn want(name: f64, miles: f64, d: Division) -> f64 {
    (NAME_FLOOR + (1.0 - NAME_FLOOR) * name) * (FAR + (1.0 - FAR) * recruiting::closeness(miles * local(d)))
}

/// A school's weight among the national names a kid dreams of: its level
/// (the national stage) and its name, steeply, so the biggest names take
/// most of it, nearer a little more.
fn dream(stage: f64, name: f64, miles: f64) -> f64 {
    stage.powi(3) * name.powi(6) * (0.4 + 0.6 * recruiting::closeness(miles))
}

/// Film came by mail before 2008, as online film from 2008 and by social
/// messages too from 2012, which brought more kids.
pub fn era(year: i32) -> f64 {
    if year < 2008 {
        0.35
    } else if year < 2012 {
        1.0
    } else {
        1.4
    }
}

/// How a kid's film comes in a year, by a uniform draw `u`: a tape in the
/// mail before 2008, an email with his online film from 2008, and from
/// 2012 a social message for `SOCIAL` of them.
pub fn channel(year: i32, u: f64) -> Channel {
    if year < 2008 {
        Channel::Mail
    } else if year >= 2012 && u < SOCIAL {
        Channel::Message
    } else {
        Channel::Email
    }
}

/// Each state's sum of the schools' weights in a division and among the
/// dream names, read from the state's center: your share of a kid's
/// contacts is your weight over his state's sum.
struct Tables {
    level: Vec<[f64; DIVISION_COUNT]>,
    dream: Vec<f64>,
}

fn tables(w: &World) -> Tables {
    let year = w.year;
    let schools: Vec<(usize, (f64, f64))> = w
        .programs
        .iter()
        .enumerate()
        .filter(|(_, p)| p.plays(year))
        .map(|(j, p)| (j, geo::campus(p.state, &p.city)))
        .collect();
    let mut level = vec![[0.0; DIVISION_COUNT]; geo::STATE_CENTERS.len()];
    let mut dreams = vec![0.0; geo::STATE_CENTERS.len()];
    for (s, &(_, lat, lon)) in geo::STATE_CENTERS.iter().enumerate() {
        for &(j, at) in &schools {
            let p = &w.programs[j];
            let miles = geo::miles_between((lat, lon), at);
            level[s][p.division as usize] += want(p.prestige_rel, miles, p.division);
            dreams[s] += dream(recruiting::bond_standing(p, year), p.prestige_rel, miles);
        }
    }
    Tables { level, dream: dreams }
}

/// Each Division I program's share of a kid's contacts, from each Ground
/// area: among its own level's schools, and among the names he dreams of
/// (national recruiting NR15; `chances` reads yours from his town).
pub(crate) struct Shares {
    areas: usize,
    /// (its level's share, the dream's share), by program then area.
    of: Vec<(f32, f32)>,
}

/// What a kid has sent so far: contacts by level, and to the names he
/// dreams of.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Written {
    level: [f32; DIVISION_COUNT],
    dream: f32,
}

impl Written {
    pub(crate) fn level(&self, div: Division) -> f32 {
        self.level[div as usize]
    }

    pub(crate) fn dream(&self) -> f32 {
        self.dream
    }
}

impl Shares {
    pub(crate) fn read(w: &World) -> Shares {
        let year = w.year;
        let table = crate::world::ground::areas::table();
        let areas = table.len();
        let rows: Vec<Vec<(f64, f64)>> = w
            .programs
            .par_iter()
            .map(|p| {
                if !p.plays(year) {
                    return vec![(0.0, 0.0); areas];
                }
                let campus = geo::campus(p.state, &p.city);
                let stage = recruiting::bond_standing(p, year);
                table
                    .iter()
                    .map(|a| {
                        let miles = geo::miles_between(a.center, campus);
                        (want(p.prestige_rel, miles, p.division), dream(stage, p.prestige_rel, miles))
                    })
                    .collect()
            })
            .collect();
        let mut level = vec![[0.0f64; DIVISION_COUNT]; areas];
        let mut dreams = vec![0.0f64; areas];
        for (p, row) in w.programs.iter().zip(&rows) {
            for (a, x) in row.iter().enumerate() {
                level[a][p.division as usize] += x.0;
                dreams[a] += x.1;
            }
        }
        let part = |x: f64, all: f64| if all > 0.0 { (x / all) as f32 } else { 0.0 };
        let mut of = Vec::with_capacity(areas * rows.len());
        for (p, row) in w.programs.iter().zip(&rows) {
            of.extend(
                row.iter().enumerate().map(|(a, x)| (part(x.0, level[a][p.division as usize]), part(x.1, dreams[a]))),
            );
        }
        Shares { areas, of }
    }

    /// Whether a kid from `area` has sent a program his film by now, from
    /// what he has sent its level (`Written::level`) and the names he dreams
    /// of (`Written::dream`); `draw` is his own uniform draw for the program.
    pub(crate) fn sends(&self, prog: usize, area: usize, level: f32, dream: f32, draw: f64) -> bool {
        let contacts = self.contacts(prog, area, level, dream);
        // The chance is never more than the contacts he expects to make, so
        // most kids are settled without the exponential.
        draw < contacts + 1e-9 && draw < reached(contacts)
    }

    /// The contacts a kid from `area` expects to have made with a program by
    /// now (none for one nobody from there writes to).
    fn contacts(&self, prog: usize, area: usize, level: f32, dream: f32) -> f64 {
        let at = prog * self.areas + area.min(self.areas - 1);
        self.of.get(at).map_or(0.0, |&(to_level, to_dream)| f64::from(level * to_level + dream * to_dream))
    }

    /// The chance a kid from `area` has sent a program his film by now.
    #[cfg(test)]
    pub(crate) fn chance(&self, prog: usize, area: usize, level: f32, dream: f32) -> f64 {
        reached(self.contacts(prog, area, level, dream))
    }
}

/// The chance of at least one contact when he expects this many.
fn reached(contacts: f64) -> f64 {
    1.0 - (-contacts).exp()
}

/// What a kid of the class signing after season `season` has sent by day
/// `d`: his junior fall at `CLASS`'s younger share, then every week since
/// February. `r` is his film's place in his class from the top (0-1).
pub(crate) fn written(q: &Person, r: f64, season: i32, d: Date) -> Written {
    let year = d.year();
    let weeks = 52.0 * CLASS[1] + (Date::ymd(season, 2, 1).days_to(d).max(0) as f64 / 7.0).min(56.0) * CLASS[0];
    let hope = ((1.0 - r - HOPE.0) / (HOPE.1 - HOPE.0)).clamp(0.0, 1.0);
    let ambition = f64::from(q.player.personality.traits.ambition);
    let money = q.bg.money.clamp(0.0, 1.0);
    let means = if year < 2008 { 0.4 + 0.6 * money } else { 0.8 + 0.2 * money };
    let all = CONTACTS * era(year) * weeks * hope * (0.5 + ambition / 20.0) * means;
    let r = r.max(0.0005);
    let mut level = [0.0f64; DIVISION_COUNT];
    for dv in Division::ALL {
        level[dv as usize] = appeal(dv) * aim(r / (share(dv) * SELF_READ), dv == Division::FBS);
    }
    let total: f64 = level.iter().sum::<f64>().max(1e-9);
    let dreams = (DREAM * ambition / 10.0).min(DREAM_MAX);
    Written { level: level.map(|x| (all * (1.0 - dreams) * x / total) as f32), dream: (all * dreams) as f32 }
}

/// A kid who reached out this week: his place in the world's people and
/// how.
#[derive(Clone, Copy, Debug)]
pub struct Sender {
    pub i: usize,
    pub channel: Channel,
}

/// Each kid who may reach out to your program in the week before Monday
/// `d`, with his chance that week (people index, chance): a high school
/// kid of the next two classes who hopes to play in college, not yet
/// signed and not yours already. The sum is the week's expected count.
pub fn chances(w: &mut World, prog: usize, d: Date) -> Vec<(usize, f64)> {
    // The day's class tables (DL1's): each class's film and ceilings.
    leads::classes(w);
    let w = &*w;
    let season = w.dates.season;
    let year = d.year();
    let p = &w.programs[prog];
    let div = p.division;
    let tab = tables(w);
    let played = recruiting::hs_played(w);
    let campus = geo::campus(p.state, &p.city);
    // Your campus from each high school's town.
    let miles: Vec<f64> = (0..w.high_schools.len())
        .map(|h| geo::miles_between(recruiting::home_place(&w.high_schools, h, w.high_schools[h].state), campus))
        .collect();
    let stage = recruiting::bond_standing(p, year);
    let base = CONTACTS * era(year) * MONTH[(d.parts().1 as usize).clamp(1, 12) - 1];
    let shares: Vec<(Division, f64)> = Division::ALL.iter().map(|&dv| (dv, share(dv))).collect();
    let mail = year < 2008;
    let by = &w.ground.classes.by;
    w.people
        .par_iter()
        .enumerate()
        .filter_map(|(i, q)| {
            if !matches!(q.stage, Stage::HighSchool | Stage::PrepSchool) || q.player.age < 15 {
                return None;
            }
            let k = q.class_of - season - 1;
            if !(0..2).contains(&k) || q.cal.signed.is_some() {
                return None;
            }
            // Ours already: he has no need to send us his film.
            if q.cal.offers.contains(&prog)
                || q.cal.visits.iter().any(|v| v.0 == prog)
                || q.cal.commit.is_some_and(|c| c.0 == prog)
            {
                return None;
            }
            let pct = leads::percentile(by, q.class_of, recruiting::film_raw(q, &played));
            let hope = ((pct - HOPE.0) / (HOPE.1 - HOPE.0)).clamp(0.0, 1.0);
            if hope <= 0.0 {
                return None;
            }
            // Other schools on him: an offer or a commitment and he needs us less.
            let offers =
                q.cal.offers.len() + q.cal.early_offers.iter().filter(|o| !q.cal.offers.contains(&o.0)).count();
            let wanted = if q.cal.commit.is_some() { 0.15 } else { 1.0 } / (1.0 + 0.6 * offers as f64);
            let ambition = q.player.personality.traits.ambition as f64;
            let drive = 0.5 + ambition / 20.0;
            let money = q.bg.money.clamp(0.0, 1.0);
            let means = if mail { 0.4 + 0.6 * money } else { 0.8 + 0.2 * money };
            // His aim, level by level: where he reads himself.
            let r = (1.0 - pct).max(0.0005);
            let mut total = 0.0;
            let mut ours = 0.0;
            for &(dv, s) in &shares {
                let a = appeal(dv) * aim(r / (s * SELF_READ), dv == Division::FBS);
                total += a;
                if dv == div {
                    ours = a;
                }
            }
            let st = q.home_state.min(tab.level.len() - 1);
            let m = miles.get(q.hs).copied().unwrap_or(1500.0);
            let level_sum = tab.level[st][div as usize];
            let mine = if level_sum > 0.0 { (want(p.prestige_rel, m, div) / level_sum).min(1.0) } else { 0.0 };
            let dreamt =
                if tab.dream[st] > 0.0 { (dream(stage, p.prestige_rel, m) / tab.dream[st]).min(1.0) } else { 0.0 };
            let dreams = (DREAM * ambition / 10.0).min(DREAM_MAX);
            let chance = base
                * CLASS[k as usize]
                * hope
                * drive
                * means
                * wanted
                * ((1.0 - dreams) * (ours / total.max(1e-9)) * mine + dreams * dreamt);
            (chance > 0.0).then_some((i, chance.min(0.9)))
        })
        .collect()
}

/// The kids who reached out to your program in the week before Monday
/// `d`, in the order their film came in, and how. Keyed: the same world
/// gives the same kids.
pub fn weekly(w: &mut World, prog: usize, d: Date) -> Vec<Sender> {
    let chances = chances(w, prog, d);
    let year = d.year();
    let key = w.options.seed as u64 ^ SALT ^ ((prog as u64) << 24) ^ ((d.0 as u64) << 36);
    let people = &w.people;
    let mut out: Vec<(f64, Sender)> = chances
        .into_par_iter()
        .filter_map(|(i, chance)| {
            let id = people[i].player.id as u64;
            if key_uniform(key, id) >= chance {
                return None;
            }
            let channel = channel(year, key_uniform(key ^ 0x50C1, id));
            // The order the film came in.
            Some((key_uniform(key ^ 0x0DE5, id), Sender { i, channel }))
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.i.cmp(&b.1.i)));
    out.into_iter().map(|x| x.1).collect()
}

/// The film a staffer has the time to skim a week.
pub fn skims(s: &Personnel) -> usize {
    (SKIM * (0.6 + 0.04 * s.work)).round().max(0.0) as usize
}

/// Whether your file has tape of him already.
pub(crate) fn filmed(w: &World, id: u32) -> bool {
    w.scouting.dept.looks.get(&id).is_some_and(|v| {
        v.iter().any(|l| {
            matches!(l.kind, Kind::HsFilm | Kind::Film | Kind::SideFilm | Kind::CollegeFilm | Kind::PortalFilm)
        })
    })
}

/// A staffer's read of a kid's reel.
#[derive(Clone, Debug)]
pub(crate) struct Read {
    /// 0 worth a look, 1 can play for you, 2 a sure thing.
    pub claim: u8,
    /// On what he'll be, not what he is.
    pub projected: bool,
    /// On what he'll be, and his film alone didn't clear the floor.
    pub raw: bool,
    /// Where the claim's read places him in his class (the order).
    pub at: f64,
    /// On what he'll be: the true reasons (lane DL1).
    pub why: Vec<projection::Why>,
}

/// A staffer's read of a kid's reel against your level, by your
/// instruction: on the best now his film alone; on projection the better
/// of his film and what he'll be (lane DL1's two reads), a projection only
/// with a true reason to give. None when it doesn't clear the floor.
pub(crate) fn sort_one(w: &World, s: &Personnel, i: usize, look: Look, level: u8, played: &[f64]) -> Option<Read> {
    read_one(w, Eye { key: s.key, judge: s.judge, potential: s.potential }, i, look, level, played)
}

/// The eye that reads a kid: whose it is, and how well he judges what a kid
/// is and what he'll be (1-20).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Eye {
    pub key: u64,
    pub judge: f64,
    pub potential: f64,
}

/// `sort_one` by anyone's eye (your position coaches at camp, `camp`).
pub(crate) fn read_one(w: &World, s: Eye, i: usize, look: Look, level: u8, played: &[f64]) -> Option<Read> {
    let q = &w.people[i];
    let id = q.player.id as u64;
    let key = s.key ^ SALT;
    let c = &w.ground.classes;
    let film = recruiting::film_raw(q, played) + REEL * projection::miss(s.judge) * key_normal(key, id);
    let film_pct = leads::percentile(&c.by, q.class_of, film);
    let now = tips::claim_at(film_pct, false, level);
    let on_film = |claim: u8| Read { claim, projected: false, raw: false, at: film_pct, why: Vec::new() };
    if look == Look::Now {
        return now.map(on_film);
    }
    let will =
        projection::ceiling(q, played) + REEL * projection::miss(s.potential) * key_normal(key ^ projection::SALT, id);
    let will_pct = leads::percentile(&c.ceil, q.class_of, will);
    let (claim, projected) = tips::two_way(film_pct, will_pct, false, level)?;
    if !projected {
        return Some(on_film(claim));
    }
    // A projection needs a true reason to give (lane DL1).
    let why = projection::why(w, i, s.potential, key);
    if why.is_empty() {
        return now.map(on_film);
    }
    Some(Read { claim, projected: true, raw: now.is_none(), at: will_pct, why })
}

/// Monday: the week's kids who reached out, sorted by your staff (`sort`).
pub(crate) fn monday(w: &mut World, prog: usize, d: Date) {
    let senders = weekly(w, prog, d);
    let left = sort(w, prog, d, &senders);
    // The time they have left goes to your leads' reels (`ground::pile`).
    crate::world::ground::pile::monday(w, prog, d, &left);
}

/// The week's film, skimmed by your free personnel staffers, each up to
/// what he has time for, in the order it came in; the kids who clear your
/// level's floor by your instruction, each staffer's best up to his full
/// tapes, are flagged: a film look in the file, a lead, and one letter.
/// Gives back each free staffer's place with the reels he still has time
/// to skim and the full tapes he has left.
pub(crate) fn sort(w: &mut World, prog: usize, d: Date, senders: &[Sender]) -> Vec<(usize, usize, usize)> {
    leads::classes(w);
    let staff = readers::personnel(w, prog);
    let n = staff.len() as u32;
    let away: Vec<u32> = w
        .scouting
        .dept
        .assignments
        .iter()
        .filter(|a| (PERSONNEL..PERSONNEL + n).contains(&a.who))
        .map(|a| a.who)
        // A staffer on a database sweep today skims no letters.
        .chain(super::sweep::busy(&w.scouting.dept, d))
        .collect();
    let free: Vec<usize> = (0..staff.len()).filter(|&k| !away.contains(&(PERSONNEL + k as u32))).collect();
    let look = w.scouting.dept.reach_look;
    let level = tips::rank(w.programs[prog].division);
    let played = recruiting::hs_played(w);
    let count = |c: Channel| senders.iter().filter(|s| s.channel == c).count() as u32;
    let mut week = Week {
        date: d,
        came: senders.len() as u32,
        mail: count(Channel::Mail),
        email: count(Channel::Email),
        message: count(Channel::Message),
        skimmed: 0,
        known: 0,
        cleared: 0,
        flagged: Vec::new(),
        look,
        sorters: free.len() as u8,
    };
    // Each free staffer skims in turn, up to his week's time.
    let mut left: Vec<usize> = free.iter().map(|&k| skims(&staff[k])).collect();
    let mut cleared: Vec<Vec<(Read, usize, Channel)>> = vec![Vec::new(); free.len()];
    let mut turn = 0usize;
    for s in senders {
        let Some(f) = (0..free.len()).map(|x| (turn + x) % free.len()).find(|&f| left[f] > 0) else { break };
        turn = f + 1;
        left[f] -= 1;
        week.skimmed += 1;
        if filmed(w, w.people[s.i].player.id) {
            week.known += 1;
            continue;
        }
        if let Some(r) = sort_one(w, &staff[free[f]], s.i, look, level, &played) {
            week.cleared += 1;
            cleared[f].push((r, s.i, s.channel));
        }
    }
    // Each staffer's best, up to the full tapes he has time for: on
    // projection the projections first.
    let mut picks: Vec<(usize, Flag, Read)> = Vec::new();
    for (f, mut v) in cleared.into_iter().enumerate() {
        let first = |r: &Read| (look == Look::Projection && r.projected) as u8;
        v.sort_by(|a, b| {
            first(&b.0)
                .cmp(&first(&a.0))
                .then(b.0.claim.cmp(&a.0.claim))
                .then(b.0.at.total_cmp(&a.0.at))
                .then(a.1.cmp(&b.1))
        });
        for (r, i, channel) in v.into_iter().take(FULL_TAPES) {
            let flag = Flag {
                kid: w.people[i].player.id,
                who: PERSONNEL + free[f] as u32,
                claim: r.claim,
                projected: r.projected,
                channel,
            };
            picks.push((i, flag, r));
        }
    }
    // The department's shortlist: its best by claim and read.
    picks.sort_by(|a, b| {
        let first = |r: &Read| (look == Look::Projection && r.projected) as u8;
        first(&b.2)
            .cmp(&first(&a.2))
            .then(b.2.claim.cmp(&a.2.claim))
            .then(b.2.at.total_cmp(&a.2.at))
            .then(a.0.cmp(&b.0))
    });
    picks.truncate(FLAG_MAX);
    let time: Vec<(usize, usize, usize)> = free
        .iter()
        .zip(&left)
        .map(|(&k, &l)| {
            let flagged = picks.iter().filter(|x| x.1.who == PERSONNEL + k as u32).count();
            (k, l, FULL_TAPES.saturating_sub(flagged))
        })
        .collect();
    for (_, flag, _) in &picks {
        // His full tape, watched: a film look in your file.
        dept::add(w, flag.kid, flag.who, Kind::HsFilm, d);
    }
    week.flagged = picks.iter().map(|x| x.1).collect();
    if !picks.is_empty() {
        letter(w, prog, d, &staff, &week, &picks);
    }
    let v = &mut w.scouting.dept.reached;
    v.push(week);
    if v.len() > WEEKS {
        let cut = v.len() - WEEKS;
        v.drain(..cut);
    }
    time
}

/// What he says he runs: his newest laser forty at a camp or a showcase,
/// else his newest forty by hand.
pub(crate) fn forty(w: &World, id: u32) -> Option<(f32, bool)> {
    w.times.forty_out(id).map(|t| (t.secs, t.timed == crate::world::times::Timed::Laser))
}

/// A number as words, for the bank ("three").
fn words(n: usize) -> String {
    const W: [&str; 13] =
        ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    W.get(n).map_or_else(|| n.to_string(), |s| s.to_string())
}

/// A claim in the bank's words.
fn claim_fact(c: u8) -> &'static str {
    match c {
        0 => "look",
        1 => "play",
        _ => "sure",
    }
}

/// The week's letter: from the staffer who flagged the most, each flagged
/// kid linked with his size, how his film came, his numbers and why he
/// was flagged; every one a lead.
fn letter(w: &mut World, prog: usize, d: Date, staff: &[Personnel], week: &Week, picks: &[(usize, Flag, Read)]) {
    // The one who writes: the staffer with the most flags, the first on ties.
    let mut by: Vec<(u32, usize)> = Vec::new();
    for (_, f, _) in picks {
        match by.iter_mut().find(|x| x.0 == f.who) {
            Some(x) => x.1 += 1,
            None => by.push((f.who, 1)),
        }
    }
    by.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let writer = (by[0].0 - PERSONNEL) as usize;
    let (name, job, key) = (staff[writer].name.clone(), staff[writer].job, staff[writer].key);
    let voice = Speaker { key: key ^ SALT, tags: vec!["personnel", "college"] };
    let seed = key ^ SALT ^ ((d.0 as u64) << 20);
    // Each projection in its own words (lane DL1), before the pen.
    let notes: Vec<Option<String>> = picks
        .iter()
        .enumerate()
        .map(|(k, (i, f, r))| {
            f.projected.then(|| projection::words(w, *i, &r.why, r.raw, &voice, false, seed ^ k as u64))
        })
        .collect();
    let on_leads = leads::seat(w) == Some(prog);
    let n = picks.len();
    let many = if n > 1 { "yes" } else { "no" };
    let mut pen = Pen::take(w, seed);
    let read = if week.skimmed >= week.came { "all of them".to_string() } else { format!("{} of them", week.skimmed) };
    let open_facts = Facts::new()
        .with("came", week.came.to_string())
        .with("read", read.clone())
        .with("n", words(n))
        .with("many", many);
    let open = pen.part("scouting.reach.open", &voice, &open_facts).unwrap_or_else(|| {
        format!(
            "{} kids reached out to us this week. We got through {read}, and {} {} worth your time.",
            week.came,
            words(n),
            if n == 1 { "is" } else { "are" }
        )
    });
    let mut body = vec![open];
    let mut lines: Vec<(u32, String, String)> = Vec::new();
    for (k, (i, f, r)) in picks.iter().enumerate() {
        let p = &w.people[*i];
        let (h, lb) = super::file::listed(&p.player);
        let school = w.school_name(p.hs).to_string();
        let state = w.high_schools.get(p.hs).and_then(|s| w.states.get(s.state)).map_or("", |s| s.code.as_str());
        let class = leads::class_name(w, p.class_of);
        let link = crate::world::folk::player_link(w, *i);
        let sent_key = match f.channel {
            Channel::Mail => "scouting.reach.sent.mail",
            Channel::Email => "scouting.reach.sent.email",
            Channel::Message => "scouting.reach.sent.message",
        };
        let sent = pen.part(sent_key, &voice, &Facts::new()).unwrap_or_else(|| {
            match f.channel {
                Channel::Mail => "He mailed us a tape.",
                Channel::Email => "He emailed us his film.",
                Channel::Message => "He messaged us his film.",
            }
            .to_string()
        });
        let mut said = vec![sent];
        if let Some((t, laser)) = forty(w, p.player.id) {
            said.push(if laser {
                format!("He's run a {t:.2} on the laser.")
            } else {
                format!("He says he runs a {t:.2}, by hand.")
            });
        }
        let told = r.why.iter().any(|x| matches!(x, projection::Why::Sport(_)));
        if !told && let Some(does) = p.sports.does() {
            said.push(format!("He {does} too."));
        }
        if let Some(t) = &notes[k] {
            said.push(t.clone());
        }
        let claim_facts =
            Facts::new().with("claim", claim_fact(f.claim)).with("projected", if f.projected { "yes" } else { "no" });
        said.push(
            pen.part("scouting.reach.claim", &voice, &claim_facts)
                .unwrap_or_else(|| format!("{}.", crate::world::folk::tips::CLAIMS[f.claim.min(2) as usize])),
        );
        let said = said.join(" ");
        let text = format!(
            "{link} ({}, {}, {} lb, {school}{}, {class}): {said}",
            p.player.position,
            crate::body::height_text(h.round()),
            lb.round(),
            if state.is_empty() { String::new() } else { format!(", {state}") },
        );
        lines.push((p.player.id, text, said));
    }
    let close_facts = Facts::new().with("many", many).with("leads", if on_leads { "yes" } else { "no" });
    let close = pen.part("scouting.reach.close", &voice, &close_facts).unwrap_or_else(|| {
        match (n > 1, on_leads) {
            (true, true) => "Their full tape is in their files now, and they're on your leads.",
            (true, false) => "Their full tape is in their files now.",
            (false, true) => "His full tape is in his file now, and he's on your leads.",
            (false, false) => "His full tape is in his file now.",
        }
        .to_string()
    });
    pen.put(w);
    // Every flagged kid a lead: he reached out, and your staffer flagged him.
    if on_leads {
        for ((i, f, _), (_, _, said)) in picks.iter().zip(&lines) {
            let (h, _) = super::file::listed(&w.people[*i].player);
            let lead = leads::Lead {
                kid: f.kid,
                since: d,
                how: leads::How::Reached,
                from: None,
                tipper: Some(staff[(f.who - PERSONNEL) as usize].name.clone()),
                // The man who works him: the area man for his state, else
                // his position coach (as Ground's own leads, `leads::man_for`).
                man: dept::recruiter_for(w, prog, *i).or_else(|| dept::evaluator_for(w, prog, *i)).map(|c| c as u32),
                level: 0,
                said: said.clone(),
                height: Some(h as f32),
                // His laser time is his word; a hand time settles at camp.
                forty: forty(w, f.kid).filter(|x| x.1).map(|x| x.0),
                clock: Some(leads::Clock::Laser),
                claim: Some(f.claim),
                projected: f.projected,
                news: Vec::new(),
                word: None,
                dropped: false,
                closed: None,
                again: None,
            };
            leads::add(w, lead);
        }
    }
    let first = name.split_whitespace().next().unwrap_or("").to_string();
    body.extend(lines.iter().map(|x| x.1.clone()));
    body.push(format!("{close} {first}"));
    let ids: Vec<u32> = lines.iter().map(|x| x.0).collect();
    let subject = if n == 1 {
        "From the inbox: a kid worth a look".to_string()
    } else {
        format!("From the inbox: {n} kids worth a look")
    };
    let mut m = crate::world::storylines::credit::mail(
        w,
        &format!("nr7reach{}", d.0),
        Head::Email,
        name.clone(),
        crate::text::upper_first(job),
        subject,
    );
    m.body = body;
    m.sign = name;
    m.keys = 1 << 2;
    m.about = Some((0, ids[0]));
    // The badge: the week's kids, of which the letter names the few.
    m.count = week.came;
    m.ids = ids;
    m.minute = 10 * 60 + (writer as u16 % 4) * 10;
    crate::world::storylines::credit::send(w, m);
}
