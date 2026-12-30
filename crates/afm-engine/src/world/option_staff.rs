//! Who runs the option (option offense, lane OP2;
//! `docs/design/option-offense.md`).
//!
//! The option belongs to coaches before it belongs to schools. A coach
//! comes from it (`systems::Systems::option` set) when he
//!
//! - was on the staff of a school that ran it when the world's history
//!   begins ([`RAN_IT`], sourced; [`start`]),
//! - played offense for, or started coaching at, a program that runs it
//!   ([`grew_up`]), or
//! - coached it so long that he knows it better than any other offense,
//!   about seven years ([`a_year_on`]).
//!
//! He runs it where he is hired to: at an academy and at a program that
//! runs it already, always; anywhere else only when the school lets him
//! bring it ([`brings_it`]), as Georgia Tech let Paul Johnson and as
//! Arizona's players would not have Ken Niumatalolo's. Nobody else puts it
//! in: the common coach knows it only a little, and no staff weighs it as
//! it weighs the five common offenses (`systems::weigh`).
//!
//! The academies look for option coaches first ([`edge`], [`men`]) and can
//! still hire someone else, who then runs his own offense, as Army did
//! from 2000 to 2007. Another school that runs it looks for one when its
//! head coach left on his own ([`KEEPS`]), as Georgia Southern did after
//! Paul Johnson; after a firing it wants a change. The rest doubt an option
//! coach a little: his offense scares off passers and receivers.
//!
//! How a staff plays it is its coach's own ([`Flavor`]): how much from
//! under center and from the gun, which moved with the times, and how much
//! out of the Wing-T.
//!
//! Every size here is proposed, not confirmed.

use super::coach::{Coach, Employer, Group, Role};
use super::former::Want as Hiring;
use super::program::Program;
use super::season::key_uniform;
use super::staff::slot;
use super::systems::{Kind, OPTION, OPTION_SLOT, SLOTS, Systems};
use super::{World, ncaa};
use crate::game::OffScheme;
use crate::game::guide::{Firm, Guidelines};
use crate::game::option::Mix;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;

/// How a coach who comes from the option plays it, kept for his career.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Flavor {
    /// How far he leans to the gun, 0 (under center) to 1 (the gun and the
    /// pistol), against the option coaches of his time ([`gun_share`]).
    pub gun: f64,
    /// The share of his offense that comes out of the Wing-T's book.
    pub wing: f64,
}

/// A school that ran the option, the first and the last season its staff
/// did, and the share of it that was the Wing-T's.
struct Ran {
    school: &'static str,
    from: i32,
    to: i32,
    wing: f64,
}

const fn ran(school: &'static str, from: i32, to: i32, wing: f64) -> Ran {
    Ran { school, from, to, wing }
}

/// Still running it (2026).
const NOW: i32 = i32::MAX;

/// The schools that ran the option, by season (sources in
/// `docs/design/option-offense.md`, "OP2 built"): whose staffs know it when
/// a world begins and when its recorded history does ([`start`]). A 30-year
/// history is recorded from 1996, after a spin-up from 1984. Schools of the
/// smaller divisions are here so far as a source names their years; more of
/// them ran it.
const RAN_IT: &[Ran] = &[
    ran("Air Force", 1980, NOW, 0.0),
    ran("Army", 1984, 1999, 0.0),
    ran("Army", 2008, NOW, 0.0),
    ran("Navy", 1995, 2023, 0.0),
    ran("Navy", 2024, NOW, 0.35),
    ran("Nebraska", 1980, 2003, 0.0),
    ran("Rice", 1994, 2005, 0.0),
    ran("Ohio", 1995, 2000, 0.0),
    ran("New Mexico State", 1997, 2004, 0.0),
    ran("Notre Dame", 1998, 2001, 0.0),
    ran("Georgia Tech", 2008, 2018, 0.0),
    ran("Georgia Southern", 1982, 2005, 0.0),
    ran("Georgia Southern", 2010, 2021, 0.0),
    ran("New Mexico", 2012, 2018, 0.0),
    ran("The Citadel", 1987, 1999, 0.0),
    ran("The Citadel", 2010, 2022, 0.0),
    ran("Wofford", 1988, 2017, 0.25),
    ran("Western Kentucky", 1990, 2002, 0.0),
    ran("Portland State", 1996, 1996, 0.0),
    ran("VMI", 2008, 2009, 0.0),
    ran("Cal Poly", 2001, 2019, 0.0),
    ran("Kennesaw State", 2015, 2023, 0.0),
    ran("Carson-Newman", 1980, 2016, 0.0),
    ran("Harding", 2007, NOW, 0.0),
];

/// What the option is worth to its own coach in the spring install, in
/// points a game: as much as a firm head coach's guideline
/// (`guide::install_bonus`). It is his offense, not one he picks for this
/// year's men.
const OWN_OFFENSE: f64 = 6.0;

/// The chance a school that doesn't run the option lets a coach from it
/// bring it: at the smallest programs, and what the biggest take off it.
/// BYU's offer to Ken Niumatalolo in 2015 reportedly came with strings on
/// his offense, and Arizona's players spoke out against it in 2018; New
/// Mexico, Georgia Tech and Kennesaw State hired a man to run it.
const BRINGS: (f64, f64) = (0.45, 0.35);

/// What an academy's search for a head coach gives a man from the option,
/// and any option program's search for its offensive coordinator, in the
/// points of a candidate's score (`staff::fill_opening`; a spread of the
/// names on its list is about 3): most of them hire one. Of the academies'
/// 16 head coaches hired since 1979, 12 ran it.
const FIRST: f64 = 6.0;
/// The share of it a search for an offensive position coach gives him, and
/// a coordinator who doesn't come from it but knows it well enough to run.
const FIRST_ROOM: f64 = 0.4;
const FIRST_KNOWS: f64 = 0.5;
/// What any other program that runs the option gives him in its search for
/// a head coach when the last one left on his own: it wants to carry on
/// with what he built (`staff::carry_on`), and its players were signed for
/// this offense. Of the 22 changes of head coach at the table's other
/// schools from 1997 to 2025, 8 of the 15 after a man who left on his own
/// kept the option, and 1 of the 7 after one who was let go.
const KEEPS: f64 = 4.0;
/// What a school that doesn't run it takes off him in its search for a head
/// coach or an offensive coordinator.
const DOUBT: f64 = 1.5;
/// The names an option program's search adds to its list: the best-regarded
/// men from the option who could take the job.
pub(crate) const NAMES: usize = 12;

/// What an option head coach adds to his read of a holdover on offense who
/// comes from it, and takes off a coordinator who doesn't know it, when he
/// settles his new staff (`staff::staff_worth`'s points); a head coach with
/// his own offense takes the same off a coordinator from the option.
const HIS_OWN: f64 = 2.5;

/// The share of new coaches who take the option as their own offense: a man
/// who played offense in it, and one who starts out on an option staff.
const PLAYED_IT: f64 = 0.5;
const STARTED_IN_IT: f64 = 0.5;
/// How much of what he doesn't know of an offense a year of coaching it
/// teaches him, as a year under a head coach who knows it does
/// (`systems::learn_from`), and the share a year takes of what he knows of
/// one he no longer coaches.
const LEARNS: f64 = 0.15;
const FORGETS: f64 = 0.05;

/// The share of option coaches who mix in the Wing-T, and the share of
/// their offense it takes: the least, and how much more it can be.
const WING_COACHES: f64 = 0.2;
const WING: (f64, f64) = (0.2, 0.25);

/// The seed of one of his keyed draws.
fn key(w: &World, k: u64) -> u64 {
    w.options.seed as u64 ^ 0x0F71_0A00 ^ k << 32
}

/// The share of his snaps an option coach takes from the gun in a season:
/// nearly none for anyone in the 1990s' wishbones and flexbones; from the
/// middle of the 2000s the gun and the pistol came in (Air Force from 2007,
/// New Mexico, Georgia Southern from 2014, Army and Navy in 2023), and by
/// the 2020s the typical man plays about half from it.
fn gun_share(lean: f64, year: i32) -> f64 {
    let modern = clamp((year - 2005) as f64 / 18.0, 0.0, 1.0);
    let old = 0.1 * lean;
    old + ((0.15 + 0.75 * lean) - old) * modern
}

/// His flavor from his own keyed draws.
fn flavor(w: &World, c: usize) -> Flavor {
    let u = |k: u64| key_uniform(key(w, 1), (c as u64) << 8 | k);
    let wing = if u(2) < WING_COACHES { WING.0 + WING.1 * u(3) } else { 0.0 };
    Flavor { gun: u(1), wing }
}

/// Whether he comes from the option: it is his offense.
pub fn from_it(w: &World, c: usize) -> bool {
    w.coaches[c].systems.option.is_some()
}

/// Whether a program ran the option last (what its staff has installed).
pub fn runs_it(prog: &Program) -> bool {
    prog.installed.off == OPTION
}

/// Whether a coach from the option runs it at this program: an academy and
/// a program that runs it already want it; any other school decides when it
/// hires him ([`BRINGS`]), and the answer stands.
fn brings_it(w: &World, c: usize, prog: &Program) -> bool {
    if !from_it(w, c) {
        return false;
    }
    if ncaa::service_academy(prog) || runs_it(prog) {
        return true;
    }
    let big = clamp(prog.prestige_rel.max(prog.prestige), 0.0, 1.0);
    key_uniform(key(w, 2), (c as u64) << 24 | prog.id as u64) < BRINGS.0 - BRINGS.1 * big
}

/// Whether a head coach wants the option at his college job.
pub(crate) fn wants_it(w: &World, head: usize) -> bool {
    match w.coaches[head].job {
        Some(j) if j.role == Role::HeadCoach => match j.employer {
            Employer::College(p) => brings_it(w, head, &w.programs[p]),
            _ => false,
        },
        _ => false,
    }
}

/// Whether a coach came up on offense: he has an offense of his own.
fn offense_man(c: &Coach) -> bool {
    c.came_up.offense() && c.came_up != Group::Specialists
}

/// Whether a head coach leaves the offense to the option's men: an
/// academy's, when he came up on defense or special teams and doesn't come
/// from the option himself. The job comes with an offense and he has none
/// of his own to put in (Navy's Brian Newberry in 2023).
pub(crate) fn leaves_it(w: &World, head: usize) -> bool {
    match w.coaches[head].job {
        Some(j) if j.role == Role::HeadCoach => match j.employer {
            Employer::College(p) => {
                ncaa::service_academy(&w.programs[p]) && !offense_man(&w.coaches[head]) && !from_it(w, head)
            }
            _ => false,
        },
        _ => false,
    }
}

/// Whether a program looks for option coaches to run its offense: its head
/// coach comes from the option, or he is an academy's who leaves the
/// offense to them ([`leaves_it`]).
pub(crate) fn seeks_it(w: &World, p: usize) -> bool {
    match w.programs[p].head_coach {
        Some(h) => wants_it(w, h) || leaves_it(w, h),
        None => ncaa::service_academy(&w.programs[p]),
    }
}

/// What the option is worth to the man who installs the offense beyond his
/// read of it for these men ([`OWN_OFFENSE`]); 0 when it isn't his, when
/// the school won't have it, or when his head coach asks for another.
pub(crate) fn own_bonus(w: &World, prog: &Program, c: usize, guide: &Guidelines) -> f64 {
    let other = guide.system.to.is_some_and(|s| s != OffScheme::Option) && guide.system.firm != Firm::Theirs;
    if !other && brings_it(w, c, prog) { OWN_OFFENSE } else { 0.0 }
}

/// The flavor of the man whose offense a program's option is: the one who
/// installed it, else the head coach, else the coordinator; None when none
/// of them comes from it.
fn owners(w: &World, prog: &Program) -> Option<Flavor> {
    let men = [prog.installed.by[Kind::Offense as usize], prog.head_coach, prog.oc];
    men.into_iter().flatten().find_map(|c| w.coaches[c].systems.option)
}

/// How the program's staff plays the option this season, by the flavor of
/// the man whose offense it is; a staff without a man from it plays the
/// typical one.
pub(crate) fn mix(w: &World, prog: &Program) -> Mix {
    if !runs_it(prog) {
        return Mix::default();
    }
    let f = owners(w, prog).unwrap_or(Flavor { gun: 0.5, wing: 0.0 });
    Mix { gun: gun_share(f.gun, w.year), wing: f.wing }
}

/// What a coach who doesn't come from the option knows of it: little, a
/// better scheme man more (`systems::draw`).
pub(crate) fn a_little(id: usize, scheme: f64, seed: u64) -> f64 {
    clamp(0.03 + 0.12 * key_uniform(seed ^ 0x0F71_0A03, id as u64) + 0.015 * (scheme - 10.0), 0.0, 0.3)
}

/// How well a man from the option knows it.
fn knows_it(w: &World, c: usize) -> f64 {
    0.88 + 0.12 * key_uniform(key(w, 4), c as u64)
}

/// The option as the offense a coach came up in: he knows it as his own,
/// and the common offense he was drawn with as his second, well enough to
/// run it.
fn came_from(w: &mut World, c: usize, f: Flavor) {
    let know = knows_it(w, c);
    let second = 0.5 + 0.25 * key_uniform(key(w, 5), c as u64);
    let s = &mut w.coaches[c].systems;
    for &k in Kind::Offense.common() {
        s.know[k] = s.know[k].min(second);
    }
    s.know[OPTION_SLOT] = know;
    s.option = Some(f);
}

/// The option learned by a man with an offense of his own: from now on it
/// is his, known no worse than any other.
fn learned(w: &mut World, c: usize, f: Flavor) {
    let know = knows_it(w, c);
    let s = &mut w.coaches[c].systems;
    let best = Kind::Offense.common().iter().map(|&k| s.know[k]).fold(0.0, f64::max);
    s.know[OPTION_SLOT] = know.max(best);
    s.option = Some(f);
}

/// A common offense as his own in the option's place, the one he knows
/// best: he has run it all along.
fn never_had(w: &mut World, c: usize) {
    let (scheme, seed) = (w.coaches[c].measured().scheme, w.options.seed as u64);
    let best = usual(&w.coaches[c].systems);
    let s = &mut w.coaches[c].systems;
    s.know[best] = s.know[best].max(s.know[OPTION_SLOT]);
    s.know[OPTION_SLOT] = a_little(c, scheme, seed);
    s.option = None;
}

/// The common offense a coach knows best.
fn usual(s: &Systems) -> usize {
    Kind::Offense.common().iter().copied().max_by(|&a, &b| s.know[a].same_cmp(&s.know[b])).unwrap_or(0)
}

/// The men who teach a program's offense: its head coach, its coordinator
/// and its offensive position coaches.
fn offense_staff(prog: &Program) -> Vec<usize> {
    let rooms = Group::ALL.into_iter().filter(|g| g.offense() && *g != Group::Specialists).map(Role::PositionCoach);
    [Role::HeadCoach, Role::OffensiveCoordinator].into_iter().chain(rooms).filter_map(|r| slot(prog, r)).collect()
}

/// The Wing-T's share at a school that ran the option in a season; None
/// when it didn't.
fn ran_in(prog: &Program, year: i32) -> Option<f64> {
    RAN_IT.iter().find(|r| r.school == prog.real_name && (r.from..=r.to).contains(&year)).map(|r| r.wing)
}

/// The schools of the table (tests: each is a program of the world).
#[cfg(test)]
pub(crate) fn schools() -> impl Iterator<Item = &'static str> {
    RAN_IT.iter().map(|r| r.school)
}

/// Puts the option where it really was this season: the schools that ran it
/// have it in, taught by men who come from it, and every other college has
/// another offense in, the one its men know. It is set before the world's
/// first season, and again when its recorded history begins
/// (`World::start_recording`), whatever the spin-up's searches made of it.
/// From then on it moves with the coaches.
pub(crate) fn start(w: &mut World) {
    for p in 0..w.programs.len() {
        let wing = ran_in(&w.programs[p], w.year);
        if wing.is_some() {
            w.programs[p].installed.off = OPTION;
        }
        for c in offense_staff(&w.programs[p]) {
            let his = from_it(w, c);
            match wing {
                Some(wing) => {
                    let f = Flavor { wing, ..flavor(w, c) };
                    if his {
                        w.coaches[c].systems.option = Some(f);
                    } else {
                        came_from(w, c, f);
                    }
                }
                None if his || w.coaches[c].systems.know[OPTION_SLOT] >= 0.5 => never_had(w, c),
                None => {}
            }
        }
        if wing.is_none() && runs_it(&w.programs[p]) {
            let prog = &w.programs[p];
            let man = prog.installed.by[Kind::Offense as usize].or(prog.head_coach).or(prog.oc);
            w.programs[p].installed.off = man.map_or(0, |c| usual(&w.coaches[c].systems));
        }
    }
}

/// A new coach (his `Systems` just drawn): one who played offense in the
/// option, or who starts out on an option staff's offense, takes it as his
/// own as often as not.
pub(crate) fn grew_up(w: &mut World, c: usize, hired: Hiring) {
    let coach = &w.coaches[c];
    if !offense_man(coach) {
        return;
    }
    let played = coach.played.is_some_and(|p| {
        Group::of(p.pos).offense() && p.college.is_some_and(|q| w.programs.get(q).is_some_and(runs_it))
    });
    let room = hired.group.is_none_or(|g| g.offense() && g != Group::Specialists);
    let starts = room && hired.hc.is_some_and(|h| wants_it(w, h));
    let chance = if played { PLAYED_IT } else { 0.0 } + if starts { STARTED_IN_IT } else { 0.0 };
    if chance > 0.0 && key_uniform(key(w, 6), c as u64) < chance {
        let f = flavor(w, c);
        came_from(w, c, f);
    }
}

/// A year on the job (`staff::age_coaches`, after what he learned from his
/// head coach; a man hired since the season waits for his first there).
/// Coaches adapt to where they are: a man on offense at a program that runs
/// the option learns it, by coaching it when his head coach can't teach it
/// to him, and one from the option at a program that runs something else
/// learns that; the offense he no longer coaches fades. The one he knows
/// best is his: the option taken up is played the way his head coach plays
/// it.
pub(crate) fn a_year_on(w: &mut World, c: usize, head: Option<usize>) {
    let coach = &w.coaches[c];
    let Some(job) = coach.job.filter(|j| j.first_season() <= w.year) else { return };
    let Employer::College(p) = job.employer else { return };
    let prog = &w.programs[p];
    let (here, his) = (runs_it(prog), coach.systems.option.is_some());
    let learns = if here { !his && offense_man(coach) } else { his && !ncaa::service_academy(prog) };
    if !learns {
        return;
    }
    let runs = prog.installed.slot(Kind::Offense);
    let taught = head.is_some_and(|h| w.coaches[h].systems.know[runs] >= 0.5);
    let way = head.and_then(|h| w.coaches[h].systems.option).or_else(|| owners(w, prog));
    let way = way.unwrap_or_else(|| flavor(w, c));
    let s = &mut w.coaches[c].systems;
    if !taught {
        s.know[runs] += LEARNS * (1.0 - s.know[runs]);
    }
    for &k in Kind::Offense.slots() {
        if (k == OPTION_SLOT) != here {
            s.know[k] *= 1.0 - FORGETS;
        }
    }
    let common = Kind::Offense.common().iter().map(|&k| s.know[k]).fold(0.0, f64::max);
    s.option = match s.option {
        None if s.know[OPTION_SLOT] >= common => Some(way),
        Some(_) if common >= s.know[OPTION_SLOT] => None,
        as_before => as_before,
    };
}

/// Whether he has led another of the three academies. They play each other
/// every year, and none of the men who led one since 1979 had led another.
fn led_a_rival(w: &World, coach: &Coach, p: usize) -> bool {
    let led = |e: Employer, r: Role| {
        r == Role::HeadCoach && matches!(e, Employer::College(q) if q != p && ncaa::service_academy(&w.programs[q]))
    };
    coach.job.is_some_and(|j| led(j.employer, j.role)) || coach.history.iter().any(|s| led(s.employer, s.role))
}

/// What a college search gives or takes off a candidate for the option
/// (`staff::fill_opening`, in its points): an academy's search for a head
/// coach, and an option program's for its offense's coaches, put the men
/// who come from it first, an academy not one who led a rival; another
/// program that runs it wants a head coach from it when the last one left
/// on his own (`carry`, `staff::carry_on`); other schools doubt a head
/// coach or a coordinator from it.
pub(crate) fn edge(w: &World, c: usize, e: Employer, role: Role, carry: f64) -> f64 {
    let Employer::College(p) = e else { return 0.0 };
    let prog = &w.programs[p];
    let his = from_it(w, c);
    match role {
        Role::HeadCoach if ncaa::service_academy(prog) => {
            if his && !led_a_rival(w, &w.coaches[c], p) {
                FIRST
            } else {
                0.0
            }
        }
        Role::HeadCoach if his && carry > 0.0 && runs_it(prog) => KEEPS,
        Role::OffensiveCoordinator if seeks_it(w, p) => {
            if his {
                FIRST
            } else if w.coaches[c].systems.know[OPTION_SLOT] >= 0.5 {
                FIRST * FIRST_KNOWS
            } else {
                0.0
            }
        }
        Role::PositionCoach(g) if his && g.offense() && g != Group::Specialists && seeks_it(w, p) => FIRST * FIRST_ROOM,
        Role::HeadCoach | Role::OffensiveCoordinator if his && !runs_it(prog) => -DOUBT,
        _ => 0.0,
    }
}

/// What a new head coach adds to his read of a man on his offense he finds
/// at the job (`staff::fill_opening`, the staff he settles): one from the
/// option keeps men from it and wants a coordinator who knows it; one with
/// his own offense doesn't keep a coordinator from the option.
pub(crate) fn keeps(w: &World, head: usize, a: usize, role: Role) -> f64 {
    let his = from_it(w, a);
    match role {
        Role::OffensiveCoordinator if wants_it(w, head) => {
            if his {
                HIS_OWN
            } else if w.coaches[a].systems.know[OPTION_SLOT] >= 0.5 {
                0.0
            } else {
                -HIS_OWN
            }
        }
        Role::PositionCoach(g) if g.offense() && his && wants_it(w, head) => 0.5 * HIS_OWN,
        Role::OffensiveCoordinator if his && offense_man(&w.coaches[head]) => -HIS_OWN,
        _ => 0.0,
    }
}

/// Whether this search calls the trade's option coaches by name
/// (`staff::candidate_pool`): an academy's for a head coach, another option
/// program's when the last one left on his own, and an option program's for
/// its coordinator.
pub(crate) fn calls_them(w: &World, e: Employer, role: Role) -> bool {
    let Employer::College(p) = e else { return false };
    match role {
        Role::HeadCoach => {
            let prog = &w.programs[p];
            ncaa::service_academy(prog) || runs_it(prog) && super::staff::carry_on(w, e) > 0.0
        }
        Role::OffensiveCoordinator => seeks_it(w, p),
        _ => false,
    }
}

/// The men from the option who could take a job: for a head job, head
/// coaches, offensive coordinators and out-of-work men who held such a job,
/// at an academy none who led a rival; for a coordinator's, coordinators and
/// offensive position coaches.
pub(crate) fn men(w: &World, e: Employer, role: Role) -> Vec<usize> {
    let academy = match e {
        Employer::College(p) if role == Role::HeadCoach => Some(p).filter(|&p| ncaa::service_academy(&w.programs[p])),
        _ => None,
    };
    super::staff::live_where(w, |c| {
        if c.systems.option.is_none() || c.retired || c.yours.is_some() {
            return false;
        }
        if academy.is_some_and(|p| led_a_rival(w, c, p)) {
            return false;
        }
        let (at, last) = match c.job {
            Some(j) => (Some(j.employer), j.role),
            None => match c.history.last() {
                Some(s) => (None, s.role),
                None => return false,
            },
        };
        let college = at.is_none_or(|x| matches!(x, Employer::College(_)));
        let fits = match role {
            Role::HeadCoach => matches!(last, Role::HeadCoach | Role::OffensiveCoordinator),
            _ => match last {
                Role::OffensiveCoordinator => true,
                Role::PositionCoach(g) => g.offense() && g != Group::Specialists,
                _ => false,
            },
        };
        // A head search has the school's own staff on its list already.
        college && fits && (at != Some(e) || role != Role::HeadCoach)
    })
}

/// The version of the option's coaches a world keeps (`World::option_rev`).
pub(crate) const REV: u8 = 1;

/// A file from before staffs could run the option. Every coach knows a
/// little of it, the fit scores read it against the college players of
/// today, and the three academies' staffs learn it: they put it in at the
/// next spring install, at the normal cost of learning a new offense. If
/// you coach an academy your offense stays: your staff can offer it at the
/// install meeting (`systems::spring_install` never puts it in for you).
pub(crate) fn after_load(w: &mut World) {
    let seed = w.options.seed as u64;
    for c in 0..w.coaches.len() {
        if w.coaches[c].retired || w.coaches[c].systems.know[OPTION_SLOT] > 0.0 {
            continue;
        }
        let scheme = w.coaches[c].measured().scheme;
        w.coaches[c].systems.know[OPTION_SLOT] = a_little(c, scheme, seed);
    }
    let fresh = super::systems::system_norms(w);
    for (kept, now) in w.system_norms.iter_mut().zip(fresh) {
        kept.score[OPTION_SLOT] = now.score[OPTION_SLOT];
    }
    let me = super::front_office::market::me(w);
    for p in 0..w.programs.len() {
        if !ncaa::service_academy(&w.programs[p]) || runs_it(&w.programs[p]) {
            continue;
        }
        let wing = ran_in(&w.programs[p], w.year).unwrap_or(0.0);
        for c in offense_staff(&w.programs[p]) {
            if Some(c) != me {
                let f = Flavor { wing, ..flavor(w, c) };
                learned(w, c, f);
            }
        }
    }
}

/// How an option program's squad differs from the typical college one by
/// position, as a share of it: more backs and linemen, fewer receivers and
/// half the tight ends. Real squads, 2009-2025 (36 academy seasons against
/// 2,280 others, a squad of 120): backs 14.1 against 9.2, receivers 13.0
/// against 16.5, tight ends 3.9 against 7.3, linemen 23.0 against 19.4,
/// quarterbacks 4.9 against 5.5; Georgia Tech's under Paul Johnson the same
/// way (`docs/research/option/squads.py`).
fn squad_share(pos: Position) -> f64 {
    match pos {
        Position::QB => 0.9,
        Position::RB => 1.55,
        Position::WR => 0.8,
        Position::TE => 0.5,
        Position::OT | Position::IOL => 1.12,
        _ => 1.0,
    }
}

/// The men a program's staff wants at a position on a real squad
/// (`athlete::college_roster`), by the offense it runs.
pub(crate) fn squad(prog: &Program, pos: Position) -> f64 {
    let typical = crate::athlete::college_roster(pos);
    if runs_it(prog) { typical * squad_share(pos) } else { typical }
}

const _: () = assert!(OPTION_SLOT == SLOTS - 1);
