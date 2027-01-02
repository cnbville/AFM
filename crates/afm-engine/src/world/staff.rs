//! Staffs, the coaching carousel, and the yearly update of every program's
//! prestige, grades and NIL collective (topics 3, 7 and 8).

use crate::same::Same;
use std::collections::{BTreeMap, HashMap, HashSet};

use super::coach::{
    Coach, CoachTier, Employer, Group, HiringNeeds, Job, Role, Seen, Stint, candidate_score, generate_coach,
    hiring_needs, seen_at,
};
use super::data::{self, AcademicTier, Division};
use super::ethnicity::{CoachPool, Ethnicity, coach_ethnicity, hiring_bias};
use super::former::Want;
use super::news::{self, Channel, NewsItem, NewsKind};
use super::program::{self, GRADE_COUNT, GradeCat, NilTrend};
use super::{Stage, World, names};
use crate::player::PlayingTime;
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::{Rng, clamp};

use super::front_office::{market, school, your_deal};

pub mod calls;
pub mod deals;
pub(crate) mod hot_seat;
pub mod interim;
mod midseason;
pub mod moves;
pub use midseason::SeatRead;
#[cfg(test)]
pub(crate) use midseason::fire_nfl_head;
#[cfg(test)]
pub(crate) use midseason::hs_fire;
pub(crate) mod pay;
pub mod place;
pub(crate) mod review;
pub mod roads;
pub mod side_read;
pub mod teachers;
pub(crate) mod trees;
pub(crate) mod trust;

/// The coaches the hiring searches walk (world speed lane): those not
/// retired when the list was last taken, and every coach added since. A
/// coach never comes back from retirement and coaches are only ever added
/// at the end, so a walk of these meets every coach a filter on `!retired`
/// keeps, in the same order as a walk of every coach: the searches read the
/// same names, only without the retired ones of every past year. Not saved;
/// an empty list walks every coach.
#[derive(Clone, Debug, Default)]
pub(crate) struct LiveCoaches {
    upto: usize,
    ids: Vec<usize>,
}

/// Takes the list again (`LiveCoaches`).
pub(crate) fn note_live(w: &mut World) {
    let ids = w.coaches.iter().enumerate().filter(|(_, c)| !c.retired).map(|(k, _)| k).collect();
    w.live_coaches = LiveCoaches { upto: w.coaches.len(), ids };
}

/// The coaches not retired, and perhaps a few who retired since the list
/// was taken, in id order (`LiveCoaches`): only for walks that skip the
/// retired themselves.
pub(crate) fn live(w: &World) -> impl Iterator<Item = &Coach> + '_ {
    let upto = w.live_coaches.upto.min(w.coaches.len());
    w.live_coaches
        .ids
        .iter()
        .take_while(move |&&c| c < upto)
        .map(move |&c| &w.coaches[c])
        .chain(w.coaches[upto..].iter())
}

/// The live coaches who pass `keep`, by index, in the order `live` walks
/// them, the test run on all cores (world speed lane). `keep` only reads.
pub(crate) fn live_where(w: &World, keep: impl Fn(&Coach) -> bool + Sync) -> Vec<usize> {
    use rayon::prelude::*;
    let upto = w.live_coaches.upto.min(w.coaches.len());
    // The ids are in index order, so `live`'s take-while is this prefix.
    let ids = &w.live_coaches.ids;
    let cut = ids.partition_point(|&c| c < upto);
    let mut out: Vec<usize> =
        ids[..cut].par_iter().with_min_len(1024).copied().filter(|&c| keep(&w.coaches[c])).collect();
    let tail: Vec<usize> =
        (upto..w.coaches.len()).into_par_iter().with_min_len(1024).filter(|&c| keep(&w.coaches[c])).collect();
    out.extend(tail);
    out
}

pub(crate) fn tier_of(d: Division) -> CoachTier {
    match d {
        Division::FBS => CoachTier::Fbs,
        Division::FCS => CoachTier::Fcs,
        Division::D2 | Division::NAIA | Division::D3 | Division::JUCO => CoachTier::SmallCollege,
    }
}

/// Where a division sits on the coaching ladder, top first (the
/// small-college market lane): the FBS, the FCS, Division II, then the NAIA
/// and Division III side by side, then the junior colleges. A head job's
/// list calls head coaches from its own rung's division and the rung
/// below, and a coordinator's head coaches from the rung below. Real moves
/// run so: Division II hires sitting head coaches from Division II, the
/// NAIA, Division III and junior colleges; Division III hires them from
/// Division III, the NAIA and junior colleges; the NAIA almost never hires
/// one (2 of 48 named hires in 2023-2025; `coach_changes_lower.json`). The
/// enum's order stacked the NAIA over Division III, so 86-91% of the
/// world's Division III head coaches who left went to NAIA head jobs.
pub(crate) fn ladder(d: Division) -> u8 {
    match d {
        Division::FBS => 0,
        Division::FCS => 1,
        Division::D2 => 2,
        Division::NAIA | Division::D3 => 3,
        Division::JUCO => 4,
    }
}

/// The level an employer's coaches work at as the trade reads it: the
/// other leagues as FCS (coach standing reads the résumé; proposed, not
/// confirmed).
pub(crate) fn employer_tier(w: &World, e: Employer) -> CoachTier {
    match e {
        Employer::HighSchool(_) => CoachTier::HighSchool,
        Employer::College(p) => tier_of(w.programs[p].division),
        Employer::Nfl(_) => CoachTier::Nfl,
        Employer::Other(_) => CoachTier::Fcs,
    }
}

/// How the trade sees work at an employer (`coach::Seen`).
pub(crate) fn employer_seen(w: &World, e: Employer) -> Seen {
    seen_at(employer_tier(w, e))
}

/// Where a coach's standing was built (coach standing reads the résumé):
/// each season he worked at a level moves it toward that level's `Seen` as
/// his standing itself moves, a head coach's at 0.3 a season and anyone
/// else's at 0.15, so a high school coach in his first college job is
/// still read mostly as a high school man. The other leagues leave it
/// where it was (their seasons don't move a standing). None for a man
/// with no job on record.
pub(crate) fn earned(w: &World, c: usize) -> Option<Seen> {
    let co = &w.coaches[c];
    let cy = cycle_year(w);
    let add = |s: &mut Option<Seen>, e: Employer, seasons: i32, head: bool| {
        if matches!(e, Employer::Other(_)) {
            return;
        }
        let at = employer_seen(w, e);
        let Some(now) = s.as_mut() else {
            *s = Some(at);
            return;
        };
        let k = 1.0 - (1.0f64 - if head { 0.3 } else { 0.15 }).same_powi(seasons.max(0));
        now.typical += k * (at.typical - now.typical);
        now.shows += k * (at.shows - now.shows);
    };
    let mut s = None;
    let mut junior = co.junior.map(|j| (j.since, j.until.unwrap_or(cy), j.employer));
    for st in &co.history {
        if let Some((since, until, e)) = junior.filter(|j| j.0 <= st.from) {
            add(&mut s, e, until - since, false);
            junior = None;
        }
        add(&mut s, st.employer, (st.to - st.from).max(1), st.role == Role::HeadCoach);
    }
    if let Some(j) = co.job {
        if let Some((since, until, e)) = junior.filter(|x| x.0 <= j.since) {
            add(&mut s, e, until - since, false);
            junior = None;
        }
        add(&mut s, j.employer, cy - j.since, j.role == Role::HeadCoach);
    }
    if let Some((since, until, e)) = junior {
        add(&mut s, e, until - since, false);
    }
    s
}

/// The level of his latest work, the one his last seasons' form comes from
/// (the other leagues aside): his job, his off-field post, else his last
/// job on record.
fn last_seen(w: &World, c: usize) -> Option<Seen> {
    let co = &w.coaches[c];
    let at = |e: Employer| (!matches!(e, Employer::Other(_))).then(|| employer_seen(w, e));
    co.job
        .and_then(|j| at(j.employer))
        .or_else(|| co.junior_now().and_then(|j| at(j.employer)))
        .or_else(|| co.history.iter().rev().find_map(|st| at(st.employer)))
}

/// A coach's standing as a reader at a level sees him (coach standing
/// reads the résumé): the trade's own standing at FBS and the NFL; below
/// them, a man who made his name there is read by that level's own view
/// of him (a high school athletic director reads a state title coach as
/// the state does), and a man from above by the trade's. A man with no
/// job on record is read as one of the reader's own.
pub(crate) fn standing_by(w: &World, c: usize, reader: Seen) -> f64 {
    let rep = w.coaches[c].reputation;
    if reader.shows >= 1.0 {
        return rep;
    }
    earned(w, c).unwrap_or(reader).read_by(rep, reader.shows)
}

/// His standing as high schools see him (`standing_by`): a strong head
/// coach is one by his state's lights.
pub(crate) fn hs_standing(w: &World, c: usize) -> f64 {
    standing_by(w, c, seen_at(CoachTier::HighSchool))
}

/// His standing as the people at an employer see him (`standing_by`).
pub(crate) fn standing_at(w: &World, c: usize, e: Employer) -> f64 {
    standing_by(w, c, employer_seen(w, e))
}

/// His standing as your seat's level sees him, for the screens: the
/// trade's own at FBS and the NFL; at a lower level, as that level's
/// people see him (a high school's staff page reads its men as high
/// schools do). With no seat, the trade's.
pub fn seen_by_you(w: &World, c: usize) -> f64 {
    match w.your_coach().and_then(|y| y.job) {
        Some(j) => standing_at(w, c, j.employer),
        None => w.coaches[c].reputation,
    }
}

/// His standing as his own level sees him: how he sees himself.
pub(crate) fn own_standing(w: &World, c: usize) -> f64 {
    let rep = w.coaches[c].reputation;
    earned(w, c).map_or(rep, |s| s.local(rep))
}

/// The share of his last seasons' form a reader at a level sees, 0-1:
/// all of it from his own level or above, the share his last level shows
/// against the reader's below it (a great year at a high school reaches
/// an FBS search at three tenths).
fn form_by(w: &World, c: usize, reader: Seen) -> f64 {
    let last = last_seen(w, c).unwrap_or(reader);
    if last.shows >= reader.shows { 1.0 } else { last.shows / reader.shows }
}

/// The last season booked at an employer: none for another league's club,
/// whose seasons nobody reads against expectation.
fn booked(w: &World, e: Employer) -> Option<i32> {
    match e {
        Employer::College(p) => w.programs[p].seasons.last().map(|s| s.year),
        Employer::HighSchool(h) => w.high_schools[h].seasons.last().map(|s| s.year),
        Employer::Nfl(_) => w.nfl_seasons.last().map(|s| s.year),
        Employer::Other(_) => None,
    }
}

/// How many seasons he has coached in the job he holds, the last one booked
/// among them: 0 until his first is over. None for a man out of work and in
/// another league.
fn seasons_here(w: &World, c: usize) -> Option<usize> {
    let job = w.coaches[c].job?;
    Some((booked(w, job.employer)? - job.first_season() + 1).max(0) as usize)
}

/// His results against expectation over the last three seasons booked, the
/// newest first, as a search counts them: what he has done lately in the
/// job he holds. The seasons before it got him the job and are in his
/// standing; counted again, the year that made a man a head coach in
/// December sold him to the next school a year later. A man between jobs
/// shows his last results where they fall, so two seasons out he has one of
/// the three left. 0 for a season with none, and for another league's.
pub(crate) fn lately(w: &World, c: usize) -> [f64; 3] {
    let co = &w.coaches[c];
    // How many of his newest results count, and how many seasons were
    // booked after the newest.
    let (count, since) = match co.job {
        Some(_) => (seasons_here(w, c).unwrap_or(0), 0),
        None if co.junior_now().is_some() => (3, 0),
        None => (3, co.history.iter().rev().find_map(|s| Some(booked(w, s.employer)? - s.to)).unwrap_or(0)),
    };
    let mut seen = [0.0; 3];
    for (r, at) in co.recent.iter().rev().take(count).zip(since.max(0) as usize..3) {
        seen[at] = *r;
    }
    seen
}

/// What a search at a level sees of him (`Coach::hiring_buzz_seen`): his
/// standing and what he has done lately ([`lately`]), as that level reads
/// them.
pub(crate) fn buzz_by(w: &World, c: usize, name: f64, reader: Seen) -> f64 {
    w.coaches[c].hiring_buzz_seen(name, standing_by(w, c, reader), form_by(w, c, reader), lately(w, c))
}

/// The version of coaches' standing a world keeps (`World::standing_rev`):
/// 1 since standing reads the résumé.
pub(crate) const STANDING_REV: u8 = 1;

/// A file from before standing read the résumé kept each coach's standing
/// as his own level saw it: each one goes on the trade's one scale from
/// where it was built (`earned`).
pub(crate) fn standing_after_load(w: &mut World) {
    let up: Vec<(usize, f64)> = (0..w.coaches.len())
        .filter_map(|c| earned(w, c).filter(|s| s.shows < 1.0).map(|s| (c, s.up(w.coaches[c].reputation))))
        .collect();
    for (c, r) in up {
        w.coaches[c].reputation = clamp(r, 1.0, 20.0);
    }
}

/// A moment moves a coach's standing by `by` points as his own level
/// would see it: on the trade's scale, as far as the trade sees his level
/// (coach standing reads the résumé).
pub(crate) fn nudge_standing(w: &mut World, c: usize, by: f64) {
    let shows = match w.coaches[c].job {
        Some(j) => employer_seen(w, j.employer).shows,
        None => earned(w, c).map_or(1.0, |s| s.shows),
    };
    let co = &mut w.coaches[c];
    co.reputation = clamp(co.reputation + if shows >= 1.0 { by } else { by * shows }, 1.0, 20.0);
}

/// The key a coach's birthday is drawn from (keyed, no stream consumed).
pub(crate) fn coach_born_key(seed: u32, id: usize) -> u64 {
    super::born_key(seed, id as u32) ^ 0x0C0A_C400
}

fn new_coach(w: &mut World, tier: CoachTier, age: u32, pool: CoachPool) -> usize {
    new_coach_for(w, tier, age, pool, Want::default())
}

/// A new coach (C11): most played in college (C2), and those come from the
/// world's own former players who went into coaching, the ones his job's
/// head coach coached first; the rest, and everyone before the world's
/// records hold a man of his age, are made up with a playing past drawn
/// from the real shares.
fn new_coach_for(w: &mut World, tier: CoachTier, age: u32, pool: CoachPool, want: Want) -> usize {
    // A high school's pool is the state's teachers (minor bug 242): his
    // group comes first, and a former player who fits is one of that group.
    let want = match pool {
        CoachPool::HighSchool(_) => Want { ethnicity: Some(coach_ethnicity(pool, w.year, age, &mut w.rng)), ..want },
        _ => want,
    };
    let played = want.nfl == Some(true) || w.rng.chance(super::former::college_share(tier));
    let found = if played { super::former::draw(w, tier, age, want) } else { None };
    let id = match found {
        Some(k) => super::former::to_coach(w, k, tier),
        None => {
            let id = w.coaches.len();
            let ethnicity = match want.ethnicity {
                Some(e) => e,
                None => coach_ethnicity(pool, w.year, age, &mut w.rng),
            };
            let name = names::person_name(ethnicity, w.year - age as i32, &mut w.rng);
            let pro = want.nfl.filter(|&x| x);
            let mut c = super::coach::generate_coach_as(id, name, ethnicity, tier, age, pro, &mut w.rng);
            c.born = crate::calendar::born::birth_date(coach_born_key(w.options.seed, id), age, coach_age_season(w));
            // His name reads his standing as his own level sees it.
            let local = seen_at(tier).local(c.reputation);
            match super::former::made_up(w, &c, tier, played) {
                Some(p) => super::former::apply(&mut c, p, w.year, local),
                None => {
                    c.fame = 2.0;
                    c.renown = (0.5 * local).max(2.0);
                }
            }
            w.coaches.push(c);
            id
        }
    };
    // Sportsmanship from a keyed draw, so the world's own stream is untouched
    // (spread like the other personality traits; proposed, not confirmed).
    let c = &mut w.coaches[id];
    c.sportsmanship =
        clamp(10.0 + 3.5 * super::season::key_normal(w.options.seed as u64 ^ 0x5B0C, id as u64), 1.0, 20.0);
    c.systems = super::systems::draw(id, c.came_up, c.measured().scheme, w.options.seed as u64);
    super::option_staff::grew_up(w, id, want);
    id
}

/// How much a search reads a candidate's name rather than his standing
/// (C10): a small school's athletic director hires a name, a big
/// program's hires a coaching résumé, an NFL owner and other coaches read
/// standing (proposed, not confirmed: 0.75 less the job's size for a
/// college head job, 0.1 to 0.6; half for a high school head job; 0.2 in
/// the other leagues; none for assistants and the NFL).
pub(crate) fn name_weight(w: &World, e: Employer, role: Role) -> f64 {
    if role != Role::HeadCoach {
        return 0.0;
    }
    match e {
        Employer::College(p) => clamp(0.75 - super::folk::facts::job_size(w, super::folk::Team::College(p)), 0.1, 0.6),
        Employer::HighSchool(_) => 0.5,
        Employer::Other(_) => 0.2,
        Employer::Nfl(_) => 0.0,
    }
}

/// A new high school coach of the world's in a state (update 2, lane 2:
/// your assistant who takes a head job).
pub(crate) fn new_hs_coach(w: &mut World, state: usize, age: u32) -> usize {
    new_coach(w, CoachTier::HighSchool, age, CoachPool::HighSchool(state))
}

/// The state a job is in (an NFL team has none here).
fn employer_state(w: &World, e: Employer) -> Option<usize> {
    match e {
        Employer::HighSchool(s) => Some(w.high_schools[s].state),
        Employer::College(p) => Some(w.programs[p].state),
        Employer::Nfl(_) | Employer::Other(_) => None,
    }
}

/// The state a job is in, for the talks (a big move, C53).
pub(crate) fn state_of(w: &World, e: Employer) -> Option<usize> {
    employer_state(w, e)
}

/// The NFL staff jobs the world tracks: head coach and the two coordinators.
fn nfl_roles() -> [Role; 3] {
    [Role::HeadCoach, Role::OffensiveCoordinator, Role::DefensiveCoordinator]
}

/// The coach in an NFL staff slot.
fn nfl_slot(team: &crate::league::Team, role: Role) -> Option<usize> {
    match role {
        Role::HeadCoach => team.head_coach,
        Role::OffensiveCoordinator => team.oc,
        Role::DefensiveCoordinator => team.dc,
        Role::PositionCoach(_) => None,
    }
}

pub(crate) fn hire(w: &mut World, coach: usize, employer: Employer, role: Role) {
    let year = w.year;
    if w.coaches[coach].home_state.is_none() {
        // His family roots (11.13): most coaches start out near home
        // (proposed, not confirmed: half); the rest grew up wherever the
        // country's players do.
        let home = match employer_state(w, employer) {
            Some(s) if w.rng.chance(0.5) => s,
            _ => {
                let shares: Vec<(usize, f64)> = w.states.iter().enumerate().map(|(i, s)| (i, s.class_share)).collect();
                w.rng.weighted(&shares)
            }
        };
        w.coaches[coach].home_state = Some(home);
    }
    if role == Role::HeadCoach {
        super::sports_act::filled(w, employer);
    }
    let since = season_label(w, employer);
    // A coach of color hired away from an NFL coordinator job to be a head
    // coach earns his old team the diversity picks (2020 resolution).
    if let (Employer::Nfl(_), Role::HeadCoach) = (employer, role)
        && w.coaches[coach].ethnicity != super::ethnicity::Ethnicity::White
    {
        let last = w.coaches[coach].job.map(|j| (j.employer, j.role, j.since)).or_else(|| {
            w.coaches[coach].history.last().filter(|s| s.to >= year - 1).map(|s| (s.employer, s.role, s.from))
        });
        if let Some((Employer::Nfl(old), Role::OffensiveCoordinator | Role::DefensiveCoordinator, from)) = last {
            super::pro::trades::note_diversity_hire(w, old, (year - from).max(0) as u32);
        }
    }
    // A year out, a desk on television or your retirement ends with a job.
    w.coaches[coach].end_road();
    // A new job comes with a new deal: the old one stayed with the old job.
    if w.coaches[coach].deal().is_some() {
        w.coaches[coach].contract = None;
    }
    let first = first_season(w, employer, since);
    w.coaches[coach].job = Some(Job { employer, role, since, first });
    // A decision you left open about him (an interview) is settled: he has a job.
    super::folk::settle_calls(w, coach);
    super::folk::staffing::sign(w, coach);
    w.coaches[coach].wins = 0;
    w.coaches[coach].losses = 0;
    w.coaches[coach].titles = 0;
    // His junior post ends with his first full-time job (C36).
    if let Some(j) = w.coaches[coach].junior.as_mut()
        && j.until.is_none()
    {
        j.until = Some(year);
    }
    match employer {
        // A high school keeps its head coach and coordinators as coaches of
        // the world; its position coaches are teachers, never a head coach's
        // seat (`hs_assistants`).
        Employer::HighSchool(s) => match role {
            Role::OffensiveCoordinator => w.high_schools[s].oc = Some(coach),
            Role::DefensiveCoordinator => w.high_schools[s].dc = Some(coach),
            Role::HeadCoach => w.high_schools[s].coach = Some(coach),
            Role::PositionCoach(_) => {}
        },
        Employer::College(p) => {
            let prog = &mut w.programs[p];
            match role {
                Role::HeadCoach => prog.head_coach = Some(coach),
                Role::OffensiveCoordinator => prog.oc = Some(coach),
                Role::DefensiveCoordinator => prog.dc = Some(coach),
                Role::PositionCoach(g) => prog.position_coaches[g as usize] = Some(coach),
            }
            // A recruit reads the new man on his own record (lanes RW1, RW2).
            super::room_read::staff_changed(w, p);
            if role == Role::HeadCoach {
                super::dev_gap::head_changed(w, p);
            }
        }
        Employer::Nfl(t) => {
            let team = &mut w.nfl[t];
            match role {
                Role::HeadCoach => team.head_coach = Some(coach),
                Role::OffensiveCoordinator => team.oc = Some(coach),
                Role::DefensiveCoordinator => team.dc = Some(coach),
                Role::PositionCoach(_) => {}
            }
        }
        Employer::Other(f) => super::pro::other::seat(w, f, role, coach),
    }
    // A college head coach signs a contract (trial 4 topic 4): paid by the
    // job, a little more for a bigger name as the school sees him.
    if role == Role::HeadCoach
        && let Employer::College(p) = employer
    {
        let contract = hire_contract(w, coach, p, since);
        w.coaches[coach].contract = Some(contract);
    }
    // An NFL head coach signs one too (realism audit item 6): five years,
    // all of it owed if he's fired.
    if role == Role::HeadCoach
        && let Employer::Nfl(t) = employer
    {
        w.coaches[coach].contract = Some(pay::nfl_contract(w, coach, t, since));
    }
    // What he owed the school he left is paid by his new one.
    deals::hired(w, coach, employer, role);
    // An assistant hired under a head coach joins his tree, at every level.
    trees::joins(w, coach, employer, role);
    // His program's late coaching-change window (minor bug 88) opens five
    // days after his hire. Yours too, kept as your players' window once
    // your seat has moved (`takeover::later_window`): a career's first job
    // opens its own (`takeover::begin`; you are no one's hire yet then).
    let mut yours = None;
    // From the 2026 cycle only a hire made between 2 January and 30 June
    // gives one (`hire_window_days`): the players of a later hire use the
    // January window.
    if role == Role::HeadCoach
        && let Employer::College(p) = employer
        && let Some(k) = w.late_windows.iter().position(|x| x.0 == p && x.1.is_none())
    {
        let open = w.today.add(5);
        match hire_window_days(w) {
            None => {
                w.late_windows.remove(k);
            }
            Some(days) if market::is_you(w, coach) => {
                w.late_windows.remove(k);
                yours = Some((p, open, open.add(days - 1)));
            }
            Some(days) => w.late_windows[k].1 = Some((open, open.add(days - 1))),
        }
    }
    // A head coach hired before the season starts coaches its games: the
    // interim named at a summer exit (`summer_exits`) steps back. One hired
    // during the season leaves its last games to the interim.
    if role == Role::HeadCoach
        && let Employer::College(p) = employer
    {
        w.programs[p].summer_interim = None;
        w.programs[p].fired_interim = None;
        if !w.college.as_ref().is_some_and(|cs| cs.started && !cs.finished) {
            w.programs[p].sideline = None;
        }
    }
    // Your seat follows your job; anyone else's hire may be news to you.
    if market::is_you(w, coach) {
        market::hired(w, employer, role);
        if let Some(x) = yours {
            super::folk::takeover::later_window(w, x);
        }
    } else {
        market::someone_hired(w, coach, employer, role);
    }
    // The stories about his new team's staff move on today (sanity check
    // J3): a search answered, a raided staff filled.
    crate::world::storylines::decided::staff(w, employer);
    // The commits he recruited at his old school decide (talk direction
    // item 19).
    super::follow_recruiter::hired(w, coach, employer);
    // A coordinator at your high school is on your staff list.
    super::hs_assistants::on_hired(w, coach, employer, role);
}

/// A college head coach's contract on his hire (trial 4 topic 4), from
/// the season label he is hired under: paid by the job, a little more for
/// a bigger name as the school sees him, for the program's usual length.
pub(crate) fn hire_contract(w: &World, coach: usize, p: usize, since: i32) -> super::coach::Contract {
    let employer = Employer::College(p);
    let pay = salary(w, employer, Role::HeadCoach) * (0.8 + 0.4 * standing_at(w, coach, employer) / 20.0);
    let years = contract_years(w, p);
    deals::deal(w, coach, employer, Role::HeadCoach, pay, since + years, years)
}

/// Ends a coach's current job and records the stint.
pub(crate) fn leave(w: &mut World, coach: usize, why: &'static str) {
    // The commits he recruited weigh following him (talk direction item 19).
    if why == "left for another job" {
        super::follow_recruiter::leaving(w, coach);
    }
    // The games he led this season are his; one who coaches his team through
    // its last game has them all when it ends.
    let stays = matches!(why, "retired" | "stepped away, burned out") && !market::is_you(w, coach);
    let college = w.coaches[coach].job.is_some_and(|j| matches!(j.employer, Employer::College(_)));
    if !(stays && college) {
        super::led::leaves(w, coach);
    }
    let Some(job) = w.coaches[coach].job.take() else { return };
    // The men who said yes to him listen to a Headhunter now.
    super::ten::headhunter::coach_left(w, job.employer, job.role);
    // A hot seat ends with the job.
    hot_seat::clear(w, coach);
    let to = season_label(w, job.employer);
    // A decision you left open about him (keeping or letting him go) is settled: he is out.
    super::folk::settle_calls(w, coach);
    // His deal ends with the job: he is owed the rest of it, or owes some of
    // it himself (`staff::deals`).
    if let Some(k) = w.coaches[coach].deal().copied() {
        deals::ended(w, coach, job.employer, job.role, &k, why);
        w.coaches[coach].contract = None;
    }
    let c = &mut w.coaches[coach];
    // Who calls the plays is settled anew in the next job.
    c.calls = Default::default();
    c.history.push(Stint {
        employer: job.employer,
        role: job.role,
        from: job.since,
        to,
        wins: c.wins,
        losses: c.losses,
        titles: c.titles,
        ended: why,
    });
    match job.employer {
        Employer::HighSchool(s) => {
            let hs = &mut w.high_schools[s];
            for slot in [&mut hs.coach, &mut hs.oc, &mut hs.dc] {
                if *slot == Some(coach) {
                    *slot = None;
                }
            }
            // Your coordinator leaves your staff list with the job.
            super::hs_assistants::on_left(w, coach, job.employer, why);
        }
        Employer::College(p) => {
            let prog = &mut w.programs[p];
            for slot in
                [&mut prog.head_coach, &mut prog.oc, &mut prog.dc].into_iter().chain(prog.position_coaches.iter_mut())
            {
                if *slot == Some(coach) {
                    *slot = None;
                }
            }
            super::room_read::staff_changed(w, p);
            if job.role == Role::HeadCoach {
                super::dev_gap::head_changed(w, p);
                // His searches for assistants end with him: the next head
                // coach picks his own staff, and the open seats wait for him
                // (Cain 2026-12-09; `waits_for_head`, `open_his_seats`).
                w.searches.retain(|s| s.opening.employer != job.employer || s.opening.role == Role::HeadCoach);
                let again = w.programs[p].hc_changed == cycle_year(w);
                w.programs[p].hc_changed = cycle_year(w);
                // His players lean toward the portal the day he goes, and a
                // departure after the cycle's window opened gets its own
                // (minor bug 88). A second change in a cycle moves no one again.
                // From the 2026 cycle a second change waits for its own
                // hire's day too (`hire_window_days`).
                if !again {
                    super::college::coach_gone(w, p, coach);
                    late_window_due(w, p);
                } else if w.changes.rules(cycle_year(w)).transfer == crate::calendar::rules::TransferRule::January {
                    late_window_due(w, p);
                }
                // A stand-in out his suspension is the interim now: the
                // suspension is the man's, and left with him.
                // His team still has games this season: a coach retiring or
                // stepping away coaches them, otherwise an interim does
                // (part B 38, 45).
                let in_season = w.college.as_ref().is_some_and(|cs| cs.started && !cs.finished);
                if in_season && w.programs[p].sideline.is_none() {
                    w.programs[p].sideline = if stays { Some(coach) } else { interim(w, p) };
                }
            } else if w.programs[p].sideline == Some(coach) {
                // The interim himself gone (let go at the takeover, or hired
                // away): the next best of the staff takes the games.
                let next = interim(w, p);
                w.programs[p].sideline = next;
                super::infractions::suspension::pass_games(w, p, coach, next);
            }
        }
        Employer::Nfl(t) => {
            let team = &mut w.nfl[t];
            for slot in [&mut team.head_coach, &mut team.oc, &mut team.dc] {
                if *slot == Some(coach) {
                    *slot = None;
                }
            }
            // Your club's interim gone (the Jan 1 start): the other
            // coordinator takes the games, or you do with none.
            let mine = |tk: &super::folk::takeover::Takeover| {
                tk.team == Some(super::folk::Team::Nfl(t)) && tk.interim == Some(coach)
            };
            if w.folk.takeover.as_ref().is_some_and(mine) {
                let next = super::folk::takeover::nfl_coordinator(w, t);
                if let Some(tk) = w.folk.takeover.as_mut() {
                    tk.interim = next;
                }
            }
        }
        Employer::Other(f) => super::pro::other::unseat(w, f, coach),
    }
    // The players close to him feel it (coach and player bonds, section 8).
    super::folk::bonds::coach_left(w, coach, job.employer);
    if market::is_you(w, coach) {
        market::left(w, why, Some(job));
    } else {
        market::mate_left(w, coach, job);
    }
    // A fired head coach of the world's weighs a year off (`roads`).
    if why.starts_with("fired") && job.role == Role::HeadCoach {
        roads::after_firing(w, coach, job.employer);
    }
    // His stories there move on today, on how he went (sanity check J3):
    // fired, resigned, left for another job.
    crate::world::storylines::decided::staff(w, job.employer);
}

/// Every college staff job: head coach, coordinators and the position coaches.
pub(crate) fn college_roles() -> impl Iterator<Item = Role> {
    [Role::HeadCoach, Role::OffensiveCoordinator, Role::DefensiveCoordinator]
        .into_iter()
        .chain(Group::ALL.into_iter().map(Role::PositionCoach))
}

/// The coach in a college staff slot.
pub(crate) fn slot(prog: &program::Program, role: Role) -> Option<usize> {
    match role {
        Role::HeadCoach => prog.head_coach,
        Role::OffensiveCoordinator => prog.oc,
        Role::DefensiveCoordinator => prog.dc,
        Role::PositionCoach(g) => prog.position_coaches[g as usize],
    }
}

/// Fills every job when the world is created.
pub(crate) fn staff_everyone(w: &mut World) {
    for p in 0..w.programs.len() {
        // A program with no team this year or next has no staff yet.
        if !w.programs[p].plays(w.year) && !w.programs[p].plays(w.year + 1) {
            continue;
        }
        let tier = tier_of(w.programs[p].division);
        for role in college_roles() {
            let (lo, pool) = match role {
                Role::HeadCoach => (38, CoachPool::CollegeHead1990),
                Role::PositionCoach(_) => (26, CoachPool::CollegeAssistant1990),
                _ => (30, CoachPool::CollegeAssistant1990),
            };
            let age = w.rng.int(lo, 62) as u32;
            let c = new_coach(w, tier, age, pool);
            if let Role::PositionCoach(_) = role {
                // Position coaches sit a rung below coordinators (as far as
                // the trade sees the level).
                let coach = &mut w.coaches[c];
                coach.reputation = clamp(coach.reputation - 1.5 * seen_at(tier).shows, 1.0, 20.0);
            }
            hire(w, c, Employer::College(p), role);
            let since = w.year - w.rng.int(0, 6);
            // A backdated start: the first season follows it (first 0
            // reads since + 1).
            let j = w.coaches[c].job.as_mut().unwrap();
            j.since = since;
            j.first = 0;
            if role == Role::HeadCoach {
                w.programs[p].hc_changed = since;
                // A contract signed when he was hired, or renewed since.
                let years = contract_years(w, p);
                let mut through = since + years;
                if through <= w.year {
                    through = w.year + w.rng.int(1, years);
                }
                if let Some(k) = w.coaches[c].contract.as_mut() {
                    k.through = through;
                }
            }
        }
    }
    ensure_ads(w);
    for s in 0..w.high_schools.len() {
        let age = w.rng.int(28, 62) as u32;
        let c = new_coach(w, CoachTier::HighSchool, age, CoachPool::HighSchool(w.high_schools[s].state));
        // Powerhouses already have strong staffs.
        if w.high_schools[s].prestige > 0.75 {
            for t in w.coaches[c].ratings_mut().into_iter().flat_map(|r| r.teaching.iter_mut()) {
                *t = clamp(*t + 3.0, 1.0, 20.0);
            }
            let lift = 4.0 * seen_at(CoachTier::HighSchool).shows;
            w.coaches[c].reputation = clamp(w.coaches[c].reputation + lift, 1.0, 20.0);
        }
        hire(w, c, Employer::HighSchool(s), Role::HeadCoach);
        // Its coordinators (C37).
        for role in [Role::OffensiveCoordinator, Role::DefensiveCoordinator] {
            let age = w.rng.int(24, 60) as u32;
            let c = new_hs_coordinator(w, s, role, age);
            let j = w.coaches[c].job.as_mut().unwrap();
            j.since = w.year - w.rng.int(0, 8);
            j.first = 0;
        }
    }
    // NFL staffs: a head coach and two coordinators per team that plays (11.12).
    let year = w.year;
    for t in super::franchise::active_teams_in(w, year) {
        for role in nfl_roles() {
            let (lo, pool) = match role {
                Role::HeadCoach => (38, CoachPool::NflHeadStart),
                _ => (32, CoachPool::CollegeAssistant1990),
            };
            let age = w.rng.int(lo, 64) as u32;
            let c = new_coach(w, CoachTier::Nfl, age, pool);
            hire(w, c, Employer::Nfl(t), role);
            let j = w.coaches[c].job.as_mut().unwrap();
            j.since = w.year - w.rng.int(0, 6);
            j.first = 0;
        }
    }
    fill_juniors(w);
    set_nfl_coaching(w);
}

/// How well a coach runs one side of the ball, 1-20: his teaching there and his scheme.
pub(crate) fn side_quality(c: &Coach, offense: bool) -> f64 {
    let a = c.measured();
    let groups: Vec<f64> = Group::ALL
        .iter()
        .filter(|g| g.offense() == offense && **g != Group::Specialists)
        .map(|&g| c.teaching(g))
        .collect();
    0.7 * groups.iter().sum::<f64>() / groups.len() as f64 + 0.3 * a.scheme
}

/// What NFL team `t`'s staff teaches its players, 1-20: its staff rating. On
/// your team your own part in it is the league's typical man's, since your
/// Player Development counts on its own (`ten::usual`).
pub(crate) fn nfl_teaching(w: &World, t: usize) -> f64 {
    let all = w.nfl[t].coaching;
    match w.nfl[t].head_coach.map(|h| &w.coaches[h]).filter(|c| c.ten().is_some()) {
        Some(you) => {
            let own = you.head_coach_value() - super::ten::measured_head(CoachTier::Nfl);
            clamp(all - 0.5 * own, 1.0, 20.0)
        }
        None => all,
    }
}

/// The pro league's staff rating for each world team, 1-20, from its named
/// coaches (11.12): the head coach counts half, each coordinator a quarter on
/// his side of the ball (proposed, not confirmed).
pub(crate) fn set_nfl_coaching(w: &mut World) {
    let year = w.year;
    for t in 0..w.nfl.len() {
        let team = &w.nfl[t];
        let Some(h) = team.head_coach else { continue };
        let side = |c: Option<usize>, off: bool| c.map_or(11.0, |c| side_quality(&w.coaches[c], off));
        let q = 0.5 * w.coaches[h].head_coach_value() + 0.25 * side(team.oc, true) + 0.25 * side(team.dc, false);
        let since = w.coaches[h].job.map_or(year, |j| j.since);
        w.nfl[t].coaching = clamp(q, 1.0, 20.0);
        w.nfl[t].staff_years = (year - since).max(0) as u32;
    }
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Opening {
    pub(crate) employer: Employer,
    pub(crate) role: Role,
    pub(crate) prestige: f64,
}

pub(crate) fn employer_prestige(w: &World, e: Employer) -> f64 {
    match e {
        Employer::HighSchool(s) => w.high_schools[s].prestige * 0.35,
        Employer::College(p) => {
            let base = match w.programs[p].division {
                Division::FBS => 0.55,
                Division::FCS => 0.35,
                Division::D2 => 0.25,
                // Side by side on the ladder (`ladder`): their pay is
                // alike and real head coaches move between them both ways
                // (Roosevelt to Illinois Wesleyan, 2024).
                Division::NAIA => 0.2,
                Division::D3 => 0.2,
                Division::JUCO => 0.2,
            };
            base + 0.45 * w.programs[p].prestige
        }
        Employer::Nfl(_) => 1.0,
        Employer::Other(f) => super::pro::other::prestige(f),
    }
}

/// Rung bonus of a role on the coaching ladder, for comparing jobs.
fn rung(role: Role) -> f64 {
    match role {
        Role::HeadCoach => 0.1,
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => 0.05,
        Role::PositionCoach(_) => 0.0,
    }
}

/// A coach who has stayed (note 1): five or more seasons here and no
/// history of leaving for other jobs (or a loyal nature). Whether he won
/// here is not read on its own: his titles here and his goodwill bank are
/// already in the firing read, and the vote of confidence reads what they
/// bought him there (`review::Read::without_goodwill`).
fn stayed(w: &World, c: usize, tenure: i32) -> bool {
    let coach = &w.coaches[c];
    let chased = coach.history.iter().filter(|s| s.ended == "left for another job").count();
    tenure >= 5 && (chased == 0 || (chased == 1 && coach.personality.loyalty >= 13.0))
}

fn college_news(w: &mut World, p: usize, coaches: &[usize], kind: NewsKind, text: String) {
    if w.recording {
        let item = story(w, kind, Some(p), None, coaches, text);
        w.news.push(item);
    }
}

/// A news desk story with its names linked (L2): the program or NFL club
/// it is about and the coaches it names.
fn story(w: &World, kind: NewsKind, p: Option<usize>, t: Option<usize>, coaches: &[usize], text: String) -> NewsItem {
    use crate::calendar::Link;
    let mut item = NewsItem {
        date: None,
        at: None,
        year: w.year,
        kind,
        channel: Channel::News,
        program: p,
        text,
        refs: Vec::new(),
    };
    for &c in coaches {
        item = item.link(Link::Coach(c as u32), &w.coaches[c].name);
    }
    if let Some(p) = p {
        item = item.link(Link::Program(p as u32), w.program_name(p));
    }
    if let Some(t) = t {
        item = item.link(Link::Club(t as u32), w.nfl[t].name);
    }
    item
}

/// A high school coach so dominant that colleges notice (note 5): a state
/// title in one of his last two seasons and almost no losses. Only his own
/// seasons count, never his predecessor's.
fn hs_buzz(w: &World, c: usize) -> bool {
    let coach = &w.coaches[c];
    let Some(Job { employer: Employer::HighSchool(s), .. }) = coach.job else { return false };
    let seasons: Vec<_> = w.high_schools[s].seasons.iter().rev().take(2).filter(|x| x.coach == Some(c)).collect();
    let title = seasons.iter().any(|x| x.state_title);
    let (wins, games) = seasons.iter().fold((0, 0), |a, x| (a.0 + x.wins, a.1 + x.wins + x.losses));
    title && games > 0 && wins as f64 / games as f64 >= 0.9
}

/// What a job pays a year, in that year's dollars: the line in 2024 dollars
/// (`line_2024`) and how coaches' pay has moved since (`pay::year_index`).
/// Everything priced off it (a deal, an offer, a market read, a buyout) is
/// in the dollars of the year it was struck, as the books are.
pub(crate) fn salary(w: &World, e: Employer, role: Role) -> f64 {
    match e {
        // The teaching salary and the stipend (`school::coach_pay`).
        Employer::HighSchool(s) => super::front_office::school::coach_pay(w, s, role),
        _ => line_2024(w, e, role) * pay::year_index(w.year),
    }
}

/// What a head coach in another league is paid in a season, for its pages.
pub fn other_league_head(franchise: usize, year: i32) -> f64 {
    super::pro::other::salary(franchise, Role::HeadCoach, year) * pay::year_index(year)
}

/// A job's pay line a year in 2024 dollars (11.13). Claude's reading of
/// 2024-25 pay (USA Today's college salary database, NFL reporting), proposed,
/// not confirmed: each level's range runs from its poorest program to its
/// richest, by what the athletic department earns (realism audit item 9 on
/// the seed 321 world: placed by prestige, a Group of 5 school paid its head
/// coach 2.5 to 4 times real). NFL teams pay by owner, and the NFL paid about
/// twice what college did in the 1990s, until top college pay caught up by
/// the mid-2010s.
fn line_2024(w: &World, e: Employer, role: Role) -> f64 {
    let pick = |r: [(f64, f64); 3]| match role {
        Role::HeadCoach => r[0],
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => r[1],
        Role::PositionCoach(_) => r[2],
    };
    let ((lo, hi), x, era) = match e {
        Employer::HighSchool(s) => return super::front_office::school::coach_pay(w, s, role),
        Employer::College(p) => {
            let range = match w.programs[p].division {
                Division::FBS => [(0.6e6, 12.0e6), (0.25e6, 2.5e6), (0.15e6, 1.0e6)],
                Division::FCS => [(0.15e6, 0.7e6), (0.08e6, 0.25e6), (0.05e6, 0.12e6)],
                Division::D2 => [(0.07e6, 0.2e6), (0.045e6, 0.09e6), (0.035e6, 0.06e6)],
                Division::NAIA => [(0.06e6, 0.15e6), (0.04e6, 0.07e6), (0.03e6, 0.05e6)],
                // Many Division III assistants are part-time or graduate assistants.
                Division::D3 => [(0.05e6, 0.13e6), (0.035e6, 0.06e6), (0.02e6, 0.04e6)],
                Division::JUCO => [(0.05e6, 0.12e6), (0.04e6, 0.07e6), (0.03e6, 0.05e6)],
            };
            (pick(range), money_place(w, p), 1.0)
        }
        Employer::Nfl(t) => {
            let owner = (w.nfl[t].owner - 1.0) / 19.0;
            let era = clamp(1.0 + 0.035 * (2024 - w.year) as f64, 1.0, 2.0);
            (pick([(5.0e6, 14.0e6), (1.2e6, 4.0e6), (0.5e6, 1.2e6)]), owner, era)
        }
        Employer::Other(f) => {
            let x = super::pro::other::salary(f, role, w.year);
            ((x, x), 0.0, 1.0)
        }
    };
    lo * (hi / lo).same_powf(clamp(x, 0.0, 1.0)) * era
}

/// Where a college sits on its level's pay line, 0-1: what its athletic
/// department earns a year in today's dollars (its books' income less the
/// university's support, `finance::college::earned`), on a log scale from
/// the level's poorest program to its richest (`PAY_MONEY`). Real pay
/// follows the money: a MAC school earns about a sixth of what an SEC
/// school does and pays its head coach about a ninth. Before the books
/// first open (a new world's first staffs) the program's prestige stands in.
fn money_place(w: &World, p: usize) -> f64 {
    let Some(d) = w.finance.college.get(p).filter(|d| d.budget.year != 0) else {
        return w.programs[p].prestige;
    };
    let earned = super::finance::college::earned(&d.budget, d) / super::finance::data::college_index(d.budget.year);
    let (lo, hi) = PAY_MONEY[w.programs[p].division as usize];
    (earned.max(1.0) / lo).same_ln() / (hi / lo).same_ln()
}

/// Each level's two ends of its pay line in earned money a year, today's
/// dollars (FBS, FCS, Division II, NAIA, Division III, junior colleges, in
/// `Division` order), fitted on the seed 331 world's books (2025) so its
/// conferences' head coaches land on real 2024 pay: at FBS pay grows a
/// little faster than the money (USA Today: the SEC's $7.5M on about $175M
/// earned, the MAC's $0.8M and the Sun Belt's $1.0M on about $30M). The FBS
/// ends were moved from $19-290M to $30-303M when the Group of 5's books
/// were spread by conference name (realism audit item 10, seed 381: the
/// American earns about $52M, the MAC $30M), so the MAC and the Sun Belt
/// keep their pay and the American's rises; to $24.6-332M when the Group of
/// 5's income came down to real (2026-12-24: the middle school from $36M
/// earned to $30M), so the middle school of each half of the FBS keeps its
/// pay. Proposed, not confirmed.
const PAY_MONEY: [(f64, f64); 6] =
    [(24.6e6, 332.0e6), (5.0e6, 25.0e6), (0.7e6, 7.0e6), (0.3e6, 3.0e6), (0.4e6, 5.0e6), (0.8e6, 15.0e6)];

/// How hot a name is (11.11): what a search committee and the press can see.
/// His reputation with recency bias, and how far his last three seasons beat
/// what his rosters should have won (program fortunes item 6, Cain
/// 2026-11-24): a Group of 5 coach going 11-2 with a 7-5 roster tops the
/// list, the champion's coordinator with an average record of his own
/// doesn't. Before, the employer's prestige and its titles made the heat,
/// so the dynasty's own staff led every big search. A title counts through
/// what it does to his standing (item 7). Proposed, not confirmed: 6 points
/// a season's worth of wins above the roster.
const HOT_ABOVE: f64 = 6.0;

/// How hot a name is to a search at a level (`reader`, coach standing
/// reads the résumé): his standing and his results as that level sees
/// them (`buzz_by`, `form_by`).
pub(crate) fn hotness(w: &World, c: usize, reader: Seen) -> f64 {
    let coach = &w.coaches[c];
    let form = form_by(w, c, reader);
    let shown = lately(w, c);
    let mut h = coach.hiring_buzz_seen(0.0, standing_by(w, c, reader), form, shown);
    let Some(job) = coach.job else { return h };
    match job.employer {
        Employer::College(_) | Employer::Nfl(_) => h += form * HOT_ABOVE * shown.iter().sum::<f64>(),
        // A winner in another league is a name (Marc Trestman's Grey Cups).
        Employer::Other(f) => {
            let ws = w.others.teams.get(f).and_then(|t| t.win_share.last().copied()).unwrap_or(0.5) as f64;
            let there = employer_seen(w, job.employer).shows;
            let seen = if there >= reader.shows { 1.0 } else { there / reader.shows };
            h += seen * (4.0 * (ws - 0.5) + if coach.titles > 0 { 1.5 } else { 0.0 });
        }
        Employer::HighSchool(_) => {}
    }
    h
}

/// The `k` hottest names on a list to a search at a level, hottest first.
fn hottest(w: &World, list: &[usize], k: usize, reader: Seen) -> Vec<usize> {
    hottest_by(w, list, k, reader, None)
}

/// [`hottest`] for a college head search at ladder rung `rung`: a man's
/// heat from a lower rung of the same trade level reaches it at
/// [`rung_share`], as his name does on its list.
fn hottest_by(w: &World, list: &[usize], k: usize, reader: Seen, rung: Option<u8>) -> Vec<usize> {
    if k == 0 {
        return Vec::new();
    }
    let heat = |c: usize| {
        let h = hotness(w, c, reader);
        rung.map_or(h, |r| reader.typical + rung_share(w, c, reader, r) * (h - reader.typical))
    };
    let mut ranked: Vec<(f64, usize)> = list.iter().map(|&c| (heat(c), c)).collect();
    let by = |a: &(f64, usize), b: &(f64, usize)| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1));
    // Only the top k need sorting.
    if ranked.len() > k {
        ranked.select_nth_unstable_by(k - 1, by);
        ranked.truncate(k);
    }
    ranked.sort_by(by);
    ranked.into_iter().map(|x| x.1).collect()
}

/// The roster a head coach would leave (11.13), 0-1: 1 when a young core of
/// starters is coming back, 0 when the starters are mostly leaving.
fn young_core(w: &World, p: usize) -> f64 {
    let (mut young, mut starters) = (0.0, 0.0);
    for &i in &w.programs[p].roster {
        let person = &w.people[i];
        if person.last_role == Some(PlayingTime::Starter) {
            starters += 1.0;
            if person.college_seasons <= 2 {
                young += 1.0;
            }
        }
    }
    if starters == 0.0 { 0.0 } else { clamp((young / starters - 0.3) / 0.4, 0.0, 1.0) }
}

/// National titles a college head coach has won in his current job (A6),
/// at any level: what wears on him and lets him walk away on top.
fn national_titles_here(w: &World, c: usize) -> u32 {
    titles_here(w, c, false)
}

/// His national titles in this head job won in FBS (minor bug 298): what an
/// NFL owner and his own NFL ambition read. Real clubs hire off FBS titles
/// (A6: Saban, Meyer, Harbaugh), not FCS or Division II ones (North Dakota
/// State's Bohl, Klieman and Entz went to FBS jobs, none to the NFL). A
/// season's own level counts; an older file without it reads today's.
fn fbs_titles_here(w: &World, c: usize) -> u32 {
    titles_here(w, c, true)
}

fn titles_here(w: &World, c: usize, fbs_only: bool) -> u32 {
    let Some(job) = w.coaches[c].job else { return 0 };
    let Employer::College(p) = job.employer else { return 0 };
    if job.role != Role::HeadCoach {
        return 0;
    }
    let prog = &w.programs[p];
    prog.seasons
        .iter()
        .filter(|s| s.year >= job.since && s.coach == Some(c) && s.national_title)
        .filter(|s| !fbs_only || s.division.unwrap_or(prog.division) == Division::FBS)
        .count() as u32
}

/// A short name for an employer in a story line.
fn employer_title(w: &World, e: Employer) -> String {
    match e {
        Employer::HighSchool(h) => format!("{} High School", w.high_schools[h].name),
        Employer::College(p) => w.programs[p].name(w.options.names).to_string(),
        Employer::Nfl(t) => format!("the {}", w.nfl[t].name),
        Employer::Other(f) => format!("the {}", super::pro::other::name(f, w.year)),
    }
}

/// Whether he has coached in the NFL (or, with `nfl` false, in college).
pub(crate) fn has_coached(c: &Coach, nfl: bool) -> bool {
    let at = |e: Employer| if nfl { matches!(e, Employer::Nfl(_)) } else { matches!(e, Employer::College(_)) };
    c.history.iter().any(|s| at(s.employer)) || c.job.is_some_and(|j| at(j.employer))
}

/// How high a job sits: the NFL 0, the FBS 1, the FCS 2, smaller colleges
/// 3, high schools 4; the other leagues stand apart.
fn level_rank(w: &World, e: Employer) -> Option<u8> {
    match e {
        Employer::Nfl(_) => Some(0),
        Employer::College(p) => Some(match w.programs[p].division {
            Division::FBS => 1,
            Division::FCS => 2,
            _ => 3,
        }),
        Employer::HighSchool(_) => Some(4),
        Employer::Other(_) => None,
    }
}

/// What a move across the country costs to uproot, in the prestige points an
/// offer is weighed in (11.13): a pull at it is a coin flip whether he takes
/// the move seriously. A nearer job costs less of it, by the miles
/// (`moves::cost`).
pub(crate) const OFFER_BAR: f64 = 0.03;

/// The spread of the parts of a move the world doesn't keep (his wife's
/// read of the town, the athletic director across the table, the
/// facilities tour, a friend on the staff): one standard deviation of
/// them, about one part he does weigh (going home is 0.03, his family's
/// pull 0.005-0.04). Proposed, not confirmed (the offer bar lane,
/// 2026-12-10).
pub(crate) const OFFER_SPREAD: f64 = 0.02;

/// The chance a move whose pull the world reads at `pull` clears `bar`
/// ([`OFFER_BAR`] at its distance) once what the world doesn't keep is
/// added: half at the bar, about 7% a whole bar below it (a pull of 0 from
/// across the country), about 98% two spreads over it, nothing a clear step
/// down. A real man near indifference leans, he doesn't jump (the offer bar
/// lane: the cliff at 0.03 turned whole 35-50% chances on any small part,
/// `docs/trials/cl7-family-moves.md`).
pub(crate) fn over_bar(pull: f64, bar: f64) -> f64 {
    super::power::phi((pull - bar) / OFFER_SPREAD)
}

/// How likely an average man is to take a move across the country his pull
/// clears, before what it is worth to him (proposed, not confirmed). A job
/// nearer his house sits between this and [`STAY_HOME`] by what the move
/// costs him (`moves::cost`).
const MOVES_AWAY: f64 = 0.35;

/// A coach weighs an offer (11.13): the job itself, the money, the NFL pull,
/// the roster he would leave, his age, his roots and his seat. Each part is
/// noteworthy and none decides alone. The move has to clear what it costs
/// to uproot ([`OFFER_BAR`]), less for a job he can drive to (`moves`), on a
/// smooth fall for what the world doesn't keep ([`over_bar`]), then his
/// ambition and loyalty decide.
/// Returns why he takes it, in plain words, or None.
///
/// Sizes (proposed, not confirmed), in prestige points: doubling his pay is
/// worth 0.035; a first head job 0.12 (0.18 for the most ambitious); the NFL
/// +0.04 for the most ambitious, -0.04 for the least, and a gifted recruiter
/// gives up his edge (-0.02); a young core coming back -0.03; -0.003 a year
/// of age past 52 and -0.0015 a season settled (to 12); going home +0.03,
/// leaving home -0.02; a hot seat up to +0.03.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn weigh_offer(w: &mut World, c: usize, o: Opening) -> Option<String> {
    weigh_offer_at(w, c, o, 0).map(|x| x.0)
}

/// [`weigh_offer`] for the man at `rank` on the search's list: his answer
/// and the pay he signs for (the search's offer, or its last bid against
/// his school's counter; realism audit item 6).
pub(crate) fn weigh_offer_at(w: &mut World, c: usize, o: Opening, rank: usize) -> Option<(String, f64)> {
    if !free_to_move(w, c, o) {
        return None;
    }
    let coach = &w.coaches[c];
    let Some(job) = coach.job else {
        // Out of work: he takes it.
        let why = coach.history.last().map_or(String::new(), |s| {
            let how = if s.ended.starts_with("fired") { "fired" } else { "let go" };
            format!("out of work since he was {how}")
        });
        return Some((why, pay::offer(w, c, o.employer, o.role, rank)));
    };
    let mut offer = pay::offer(w, c, o.employer, o.role, rank);
    let (mut parts, money_part) = pull_parts(w, c, o, job, offer, Eye::His);
    let pull: f64 = parts.iter().map(|p| p.0).sum();
    let p = &coach.personality;
    let (ambition, loyalty) = (p.ambition, p.loyalty);
    // A bigger job on his own staff is no move: he uproots nobody, and
    // loyalty speaks for it, not against it (promotions from within).
    let home = job.employer == o.employer;
    // What the move costs him by the miles from his house: a job across
    // town leaves his school, one past a drive his house too.
    let cost = moves::cost(moves::uproots(w, c, o.employer));
    let chance_at = |pull: f64| {
        let base = if home {
            STAY_HOME + 0.03 * (loyalty - 10.0)
        } else {
            STAY_HOME - (STAY_HOME - MOVES_AWAY) * cost - 0.03 * (loyalty - 10.0)
        };
        let chance = clamp(base + 0.04 * (ambition - 10.0) + 1.5 * pull, 0.05, 0.95);
        // Near the bar he leans: what the world doesn't keep can carry a
        // move just under it or sink one just over it (`over_bar`).
        if home { chance } else { chance * over_bar(pull, OFFER_BAR * cost) }
    };
    // The coach life world measure's log (`family_check`), recording only.
    let noted = super::folk::coach_life::logging_offers();
    let note = |w: &World, roll: f64, said: &str| {
        if noted {
            super::folk::coach_life::note_offer(w, "offer", c, o.employer, o.role, pull, &chance_at, Some(roll), said);
        }
    };
    let chance = chance_at(pull);
    let u = w.rng.next();
    if u >= chance {
        note(w, u, "no");
        return None;
    }
    // He means to go: his school can counter, and the two bid until one
    // can't (realism audit item 6). He weighs the last bid against what
    // he'd make staying, on the same roll.
    if !home && let Some((last, stay)) = pay::auction(w, c, offer, o.employer, o.role) {
        let money = 0.05 * (last / stay).same_ln();
        let pull = pull - parts[money_part].0 + money;
        parts[money_part].0 = money;
        if u >= chance_at(pull) {
            note(w, u, "kept");
            pay::kept_by_counter(w, c, stay, o);
            return None;
        }
        offer = last;
    }
    note(w, u, "yes");
    // Why, in plain words: the two biggest pulls.
    parts.sort_by(|x, y| y.0.same_cmp(&x.0));
    let why: Vec<String> = parts.into_iter().filter(|x| x.0 > 0.01 && !x.1.is_empty()).take(2).map(|x| x.1).collect();
    Some((if why.is_empty() { "a fresh start".to_string() } else { why.join(" and ") }, offer))
}

/// Whether a man can take a job this cycle at all: what everyone in the
/// trade knows, so a search doesn't call him ([`interest`]) and his own
/// answer reads the same ([`weigh_offer`]). A man in a job can't when he
/// was hired this cycle, is out on his doctor's orders or his NFL team is
/// still in the playoffs; a man out of work can't when he stepped away for
/// his health since the last season, or was let go from an FBS or NFL staff
/// since then and the job is two levels down.
fn free_to_move(w: &World, c: usize, o: Opening) -> bool {
    let coach = &w.coaches[c];
    let Some(job) = coach.job else {
        // A man who stepped away for his health since the last season sits
        // out the carousels until the next one (coach life lane CL7).
        if coach.history.last().is_some_and(|s| s.ended == super::folk::you::STEPPED_AWAY && s.to >= cycle_year(w)) {
            return false;
        }
        // He is taking the season off, on television or at home (`roads`).
        if roads::sitting_out(w, c) {
            return false;
        }
        // A man let go from an FBS or NFL staff since the last season holds
        // out for a job near his level (minor bug 252): he waits on an
        // analyst post or the next search rather than drop two levels.
        // From the next carousel he takes what comes.
        if let Some(s) = coach.history.last()
            && s.to >= cycle_year(w)
            && let (Some(was), Some(now)) = (level_rank(w, s.employer), level_rank(w, o.employer))
            && was <= 1
            && now >= was + 2
        {
            return false;
        }
        return true;
    };
    // Hired this cycle (a college job in December, say): he stays put
    // through the NFL and high school carousels that follow.
    if job.since == w.year {
        return false;
    }
    // Out on his doctor's orders, he isn't taking calls (coach life lane
    // CL7).
    if super::folk::coach_life::out(w, c) {
        return false;
    }
    // A coach whose team is still in the playoffs can't take a job until it
    // is out (T9): the Super Bowl teams' staffs are hired after the game.
    if let Employer::Nfl(t) = job.employer
        && w.nfl_season
            .as_ref()
            .is_some_and(|s| s.booked && s.champion.is_none() && s.alive.iter().any(|a| a.contains(&t)))
    {
        return false;
    }
    true
}

/// Who reads a move's pull (searches that read interest).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Eye {
    /// The man himself, weighing an offer: every part, his own ambition,
    /// and the words for why.
    His,
    /// A search before it calls him: only what the trade sees from outside,
    /// his ambition read as the typical man's, no words.
    Search,
}

/// What a head coach's seat at its hottest adds to an offer his assistant
/// weighs (the head coach's own way out weighs 0.03; proposed, not
/// confirmed).
const STAFF_SEAT: f64 = 0.025;

/// What his first year in the chair weighs against another job for a head
/// coach: a year ago he signed a class, hired a staff and gave them all his
/// word, and the price of getting him out of his deal is at its highest.
/// Every search knows it, so few call. Real FBS head coaches who won in
/// their first season left for another FBS head job half as often as
/// settled men off the same record (6 of 135 in 2010-2025, where the settled
/// men's rates give 11.5). Proposed, not confirmed: sized on three full-size
/// winters (`docs/trials/head-coach-careers.md`).
const FIRST_YEAR: f64 = 0.10;

/// The parts of the pull of opening `o` at `offer` for man `c` in `job`
/// (11.13), as `eye` reads them, and where the money's part is among them.
/// A search sees the job against his own by level, prestige, rung and pay,
/// a first head job, the NFL's pull, the roster he'd leave, a high school
/// dynasty, his age and years settled, his roots and his seat; it doesn't
/// see his family, his mood on your staff, how his head coach talks to him
/// or his own ambitions, and reads his ambition as the typical man's (10).
/// For him the parts come in the order they always have, so his answer
/// reads the same.
fn pull_parts(w: &World, c: usize, o: Opening, job: Job, offer: f64, eye: Eye) -> (Vec<(f64, String)>, usize) {
    let his = eye == Eye::His;
    let say = |s: &str| if his { s.to_string() } else { String::new() };
    let coach = &w.coaches[c];
    let ambition = if his { coach.personality.ambition } else { 10.0 };
    let a = (ambition - 10.0) / 10.0;
    let mut parts: Vec<(f64, String)> = Vec::new();
    // The job: a bigger program, or a step up the ladder.
    let been_head = coach
        .history
        .iter()
        .map(|s| (s.employer, s.role))
        .chain(std::iter::once((job.employer, job.role)))
        .any(|(e, r)| r == Role::HeadCoach && !matches!(e, Employer::HighSchool(_)));
    let first_head = o.role == Role::HeadCoach && !been_head && !matches!(o.employer, Employer::HighSchool(_));
    // A step up the ladder is worth what it is to him (C29, C44, the same
    // rule as your offers): ambition, and youth on the way to the NFL
    // (proposed, not confirmed: scaled so a 50-year-old average man reads
    // it about as before).
    let up = rung(o.role) - rung(job.role);
    let worth = if up > 0.0 { super::folk::hiring::promotion_worth(ambition, coach.age) / 0.75 } else { 1.0 };
    let gain = o.prestige - employer_prestige(w, job.employer) + up * worth;
    let to_nfl = matches!(o.employer, Employer::Nfl(_));
    let from_nfl = matches!(job.employer, Employer::Nfl(_));
    let label = if !his {
        String::new()
    } else if to_nfl && !from_nfl {
        "the step up to the NFL".to_string()
    } else if o.prestige > employer_prestige(w, job.employer) + 0.02 {
        "a bigger program".to_string()
    } else if rung(o.role) > rung(job.role) && !first_head {
        format!("a step up to {}", o.role.name())
    } else {
        String::new()
    };
    parts.push((gain, label));
    if first_head {
        parts.push((FIRST_HEAD * (1.0 + 0.5 * a), say("his first head job")));
    }
    // The chair he'd give up (the small-college market lane): a head coach
    // weighs his own program as a coordinator weighs getting one, so taking
    // an assistant's job costs him what a first head job is worth to the
    // man who gets it. Real head coaches seldom step back to coordinator
    // while their seat is safe: of the FCS head coaches hired elsewhere in
    // 2012-2025 about one in a season in seventy went to an assistant's job,
    // a Division II one about one in fifty-five (`coach_changes_lower.json`
    // and the season pages' reasons); the world sent four to six times as
    // many on the old 0.05 between the rungs alone. A high school head
    // coach's move to a college staff is the usual road up and has no
    // first head job to weigh against it, so it isn't read here.
    let in_chair = job.role == Role::HeadCoach && !matches!(job.employer, Employer::HighSchool(_));
    if in_chair && o.role != Role::HeadCoach {
        parts.push((-FIRST_HEAD * (1.0 + 0.5 * a), String::new()));
    }
    // The money (realism audit item 6): the search's offer against what he
    // makes now, his own deal, raised by the market and his results.
    let now = super::folk::hiring::pay_now(w, c).max(1.0);
    let money_part = parts.len();
    parts.push((0.05 * (offer / now).same_ln(), say("a big raise")));
    // The NFL: the top of the profession for the ambitious. A gifted
    // recruiter gives up his edge there; an NFL man who hates recruiting stays.
    let recruiter = (coach.measured().recruiting - 10.0) / 10.0;
    if to_nfl && !from_nfl {
        parts.push((0.04 * a - 0.02 * recruiter, say("the NFL, where he always wanted to coach")));
        // A national champion has nothing left to prove in college; the
        // NFL is the test left (A6: Saban after the 2003 title, Carroll
        // after two, Harbaugh after the 2023 one).
        let won = fbs_titles_here(w, c).min(2) as f64;
        if won > 0.0 {
            parts.push((0.03 * won, say("nothing left to prove in college")));
        }
    } else if from_nfl && !to_nfl {
        parts.push((0.02 * recruiter, say("a return to the college game")));
    }
    // The roster he leaves: a young core coming back keeps a head coach.
    if job.role == Role::HeadCoach
        && let Employer::College(p) = job.employer
    {
        parts.push((-0.03 * young_core(w, p), String::new()));
    }
    // His first year in the chair.
    if in_chair && o.employer != job.employer && seasons_here(w, c).is_some_and(|n| n <= 1) {
        parts.push((-FIRST_YEAR, String::new()));
    }
    let tenure = (w.year - job.since).clamp(0, 12) as f64;
    if let Employer::HighSchool(h) = job.employer
        && job.role == Role::HeadCoach
    {
        // A high school head coach who wins his state stays (minor bug
        // 129): the dynasties keep their coach for decades (Bruce Rollinson
        // at Mater Dei 1989-2021, Bob Ladouceur at De La Salle 1979-2012).
        // Each title there in his last three seasons, to two, weighs 0.15
        // against a move (proposed, not confirmed).
        let won = w.high_schools[h].seasons.iter().rev().take(3);
        let won = won.filter(|s| s.coach == Some(c) && s.state_title).count().min(2);
        parts.push((-0.15 * won as f64, String::new()));
    }
    // An older coach and a man long in his job move less (his own roots;
    // his family's weigh below), by what the move costs him: a job he can
    // drive to keeps most of them. A bigger job at home moves nobody.
    let away = if o.employer == job.employer { 0.0 } else { moves::uproots(w, c, o.employer) };
    let roots = if o.employer == job.employer { 0.0 } else { moves::cost(away) };
    parts.push((roots * -0.003 * (coach.age as f64 - 52.0).max(0.0) - roots * 0.0015 * tenure, String::new()));
    // His family on a move past a drive from his house (coach life lane
    // CL7): a teenager's last years of high school, a wife who has built a life
    // here or whose work doesn't move, a household still settling in,
    // children who live with their mother. His own to weigh.
    if his && w.career.as_ref().is_none_or(|k| k.coach != c) {
        parts.extend(super::folk::coach_life::family_pull(w, c, o.employer));
    }
    // Family roots: going home pulls; leaving home costs. Where he is from
    // is no secret. A job across a state line he can drive to is neither.
    let (here, there) = (employer_state(w, job.employer), employer_state(w, o.employer));
    if let Some(home) = coach.home_state {
        if there == Some(home) && here != Some(home) {
            let why = if his { format!("a chance to go home to {}", w.states[home].code) } else { String::new() };
            parts.push((0.03 * away, why));
        } else if here == Some(home) && there != Some(home) {
            parts.push((-0.02 * away, String::new()));
        }
    }
    if his {
        // Your assistant overruled again and again listens (SK29).
        let over = super::front_office::chain::overruled_recent(w, c);
        if over > 2 {
            parts.push((0.015 * (over - 2).min(4) as f64, "a head coach who keeps overruling him".to_string()));
        }
        // His mood on your staff (Ground lane G10): a happy man stays, an
        // unhappy one listens.
        if let Some((by, why)) = super::ground::staff::offer_pull(w, c) {
            parts.push((by, why));
        }
        // His trust in his head coach, and in an old one who is calling
        // (people gap 7): a man who has stopped trusting him listens, one
        // who believes in him stays. How his head coach talks to him and
        // his guys (coach voice) is part of it.
        if trust::on() {
            parts.extend(trust::pull(w, c, o.employer));
        } else if let Some((by, why)) = super::folk::persona::manner::offer_pull(w, c) {
            parts.push((by, why));
        }
    }
    // A seat getting hot: a way out before he is pushed (his own read of
    // it, `hot_seat::feel`, from the record everyone sees).
    if job.role == Role::HeadCoach {
        let heat = hot_seat::feel(w, c);
        parts.push((0.03 * heat, say("a way out before his seat got hot")));
    }
    // His head coach's seat (lane PB3): men on a staff whose job is in doubt
    // look around before the whole building is let go.
    if his && job.role != Role::HeadCoach {
        let head = super::folk::Team::from_employer(job.employer).head_coach(w);
        if let Some(h) = head.filter(|&h| h != c) {
            let hot = hot_seat::feel(w, h);
            parts.push((STAFF_SEAT * hot, say("his head coach's job is in doubt")));
        }
    }
    // His own ambitions (update 2, G5): a homecoming, a revenge shot, a
    // coach who means to retire where he is.
    if his && w.career.as_ref().is_none_or(|k| k.coach != c) {
        parts.extend(super::legacy::ambitions::ai_pulls(w, c, o.employer, job));
    }
    (parts, money_part)
}

/// How likely an average man is to take a bigger job on his own staff,
/// before what it is worth to him: some coordinators don't want to run a
/// program (proposed, not confirmed).
const STAY_HOME: f64 = 0.75;

/// What a first head job is worth to the man who gets it, in the prestige
/// points an offer is weighed in, before his ambition (11.13; proposed, not
/// confirmed): and what giving one up costs the man who has it.
const FIRST_HEAD: f64 = 0.12;

/// A clear step down, as a search reads it (searches that read interest):
/// a move whose pull sits this far under the bar, three spreads, where under
/// 0.2% of men take a move seriously (`over_bar`). Proposed, not confirmed.
const CALL_FLOOR: f64 = 3.0 * OFFER_SPREAD;

/// What a search makes of a name before it calls him (searches that read
/// interest).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Interest {
    /// Not called: he can't come this cycle ([`free_to_move`]), or the job
    /// is a clear step down for him and his seat isn't hot.
    No,
    /// He'd listen: a job about level with his own, or one below it with
    /// his seat hot.
    Listens,
    /// A step up for him: he is out of work, or the move clears what it
    /// costs him to uproot ([`OFFER_BAR`], by the miles) as the search reads
    /// it.
    StepUp,
}

/// How a college or NFL search reads man `c`'s interest in its opening
/// before it calls him (searches that read interest, Cain 2026-12-10,
/// `docs/trials/sitting-head-coaches.md`), as athletic directors, owners
/// and search firms do through his agent and what the trade knows: the
/// pull he'd weigh at the search's best offer, on the parts a search can
/// see ([`pull_parts`] with [`Eye::Search`]: the job against his own by
/// level, prestige, rung and pay, his age and years settled, his roots, the
/// roster he'd leave and his seat). Real searches call the men a job is a
/// step up for (Cignetti from James Madison to Indiana and Sumrall from
/// Troy to Tulane in 2023, then Tulane to Florida in 2025,
/// `coach_moves.json`); a sitting head coach at a bigger program, for whom
/// the job is a step down, isn't on the phone unless his seat is hot.
pub(crate) fn interest(w: &World, c: usize, o: Opening) -> Interest {
    if !free_to_move(w, c, o) {
        return Interest::No;
    }
    let Some(job) = w.coaches[c].job else { return Interest::StepUp };
    let offer = pay::offer(w, c, o.employer, o.role, 0);
    let read: f64 = pull_parts(w, c, o, job, offer, Eye::Search).0.iter().map(|p| p.0).sum();
    // What the move costs him by the miles is no secret either.
    let bar = OFFER_BAR * moves::cost(moves::uproots(w, c, o.employer));
    if read >= bar {
        Interest::StepUp
    } else if read >= bar - CALL_FLOOR || hot_seat::on(w, c) {
        Interest::Listens
    } else {
        Interest::No
    }
}

/// The names on `list` a search for `o` calls, in their order (searches
/// that read interest): (every man it would call, the men among them the
/// job is a step up for). The reads run on all cores; each only reads.
fn callable(w: &World, list: &[usize], o: Opening) -> (Vec<usize>, Vec<usize>) {
    use rayon::prelude::*;
    let reads: Vec<Interest> = list.par_iter().with_min_len(64).map(|&c| interest(w, c, o)).collect();
    let calls = list.iter().zip(&reads).filter(|x| *x.1 != Interest::No).map(|x| *x.0).collect();
    let up = list.iter().zip(&reads).filter(|x| *x.1 == Interest::StepUp).map(|x| *x.0).collect();
    (calls, up)
}

/// A coach under 60 who steps away (11.15): his health, likelier with age,
/// or burnout, likelier the longer he has carried a high-pressure job and the
/// more intense he is (proposed, not confirmed: health 0.08% a year at 40,
/// 0.55% at 59; burnout 0.8% a year after ten seasons in the biggest head
/// jobs, a coordinator carrying 40% of that pressure).
fn early_exit(w: &mut World, c: usize, job: Job) -> Option<&'static str> {
    let coach = &w.coaches[c];
    let age = coach.age as f64;
    let health = 0.0008 + 0.00025 * (age - 40.0).max(0.0);
    let pressure = employer_prestige(w, job.employer) * if job.role == Role::HeadCoach { 1.0 } else { 0.4 };
    let intensity = 1.0 + 0.04 * (coach.personality.temper - 10.0);
    let tenure = (w.year - job.since).clamp(0, 15) as f64;
    // Each title raises the bar he is judged by (A6: Meyer stepped away
    // after two titles in four years, Stoops at 56 after 18 seasons).
    let expectations = 1.0 + 0.5 * national_titles_here(w, c).min(3) as f64;
    let burnout = 0.008 * pressure * pressure * (tenure / 10.0) * intensity * expectations;
    let roll = w.rng.next();
    if roll < health {
        Some("retired for his health")
    } else if roll < health + burnout {
        Some("stepped away, burned out")
    } else {
        None
    }
}

fn seasons_text(n: i32) -> String {
    if n == 1 { "1 season".to_string() } else { format!("{n} seasons") }
}

/// The story line when a head coach retires or steps away.
fn retirement_news(w: &mut World, c: usize, job: Job, why: &str) {
    if !w.recording || job.role != Role::HeadCoach {
        return;
    }
    let year = w.year;
    let (name, age, seasons) = (w.coaches[c].name.clone(), w.coaches[c].age, seasons_text(year - job.since));
    let at = employer_title(w, job.employer);
    let text = match why {
        "retired for his health" | super::folk::you::STEPPED_AWAY => {
            format!("Head coach {name} steps down at {at} at {age} for health reasons, after {seasons}.")
        }
        "stepped away, burned out" => {
            format!("Head coach {name} steps away from coaching at {age}, worn out after {seasons} at {at}.")
        }
        "walked away on top" => {
            format!("Head coach {name} walks away on top at {age}, a champion after {seasons} at {at}.")
        }
        roads::DECLINED => {
            format!("{name} turns down the head coaching job at {at} after a season as the interim.")
        }
        roads::RESIGNED => format!("Head coach {name} resigns at {at} after {seasons}."),
        _ => format!("Head coach {name} retires at {age} after {seasons} at {at}."),
    };
    match job.employer {
        Employer::College(p) => {
            w.programs[p].story.push((year, format!("Head coach {name} {why} at {age}.")));
            college_news(w, p, &[c], NewsKind::CoachLeft, text);
        }
        Employer::Nfl(t) => {
            let item = story(w, NewsKind::CoachLeft, None, Some(t), &[c], text);
            w.news.push(item);
        }
        Employer::HighSchool(_) | Employer::Other(_) => {}
    }
}

/// The story line when a head coach leaves for another job, with why.
fn departure_news(w: &mut World, c: usize, job: Job, o: Opening, why: &str) {
    if !w.recording || job.role != Role::HeadCoach {
        return;
    }
    let year = w.year;
    let name = w.coaches[c].name.clone();
    let dest = employer_title(w, o.employer);
    let role = if o.role == Role::HeadCoach { String::new() } else { format!(" as {}", o.role.name()) };
    let seasons = seasons_text(year - job.since);
    let at = employer_title(w, job.employer);
    let text = format!("Head coach {name} leaves {at} for {dest}{role} after {seasons} ({why}).");
    match job.employer {
        Employer::College(p) => {
            w.programs[p].story.push((year, format!("Head coach {name} left for {dest}{role} ({why}).")));
            college_news(w, p, &[c], NewsKind::CoachLeft, text);
        }
        Employer::Nfl(t) => {
            let item = story(w, NewsKind::CoachLeft, None, Some(t), &[c], text);
            w.news.push(item);
        }
        Employer::HighSchool(_) | Employer::Other(_) => {}
    }
}

/// A head job is settled with a man who finishes another team's season
/// first, as the college sports law has it: news at both schools.
fn agreed_news(w: &mut World, c: usize, e: Employer) {
    let Employer::College(p) = e else { return };
    if !w.recording {
        return;
    }
    let new = w.programs[p].name(w.options.names).to_string();
    let name = w.coaches[c].name.clone();
    let old = w.coaches[c].job.map(|j| j.employer).or(w.coaches[c].history.last().map(|s| s.employer));
    let Some(Employer::College(q)) = old else { return };
    let at = w.programs[q].name(w.options.names).to_string();
    let text = if w.coaches[c].job.is_some() {
        format!("{name} agrees to be {new}'s next head coach. By law he stays at {at} until its season is over.")
    } else {
        format!(
            "{name} agrees to be {new}'s next head coach. By law he starts once {at}'s season is over: he was on its staff this year."
        )
    };
    w.programs[p].story.push((w.year, format!("Agreed with {name} to be head coach once {at}'s season is over.")));
    college_news(w, p, &[c], NewsKind::CoachHired, text);
    if let Some(job) = w.coaches[c].job {
        let what = crate::text::upper_first(job.role.name());
        let text = format!("{what} {name} leaves {at} for {new} once the season is over. He coaches every game left.");
        // Not "left" yet: talks read that as a man who is gone.
        college_news(w, q, &[c], NewsKind::CoachSeat, text);
    }
}

/// NFL owners judge the season against the club's bar (lane PB2,
/// `staff/review.rs`): the heat the coach's goodwill bank doesn't cover,
/// what he had, his season in the job and his Super Bowls here, on the
/// college fit shifted for the NFL (`review::NFL_SHIFT`), times the owner's
/// hurry; a new owner gives the coach he found no first-season grace. A
/// coach who keeps his job judges each coordinator on his own side, and his
/// own heat on the bar falls on the weaker one (lane PB5, `side_read`).
/// Proposed, not confirmed; sized for about 6-8 openings a year (real
/// 2015-2025 about 7).
fn nfl_firing(w: &mut World, c: usize, t: usize, tenure: i32, openings: &mut Vec<Opening>) {
    // An interim head coach from the season is kept or moved on from
    // (realism audit item 7).
    if midseason::interim_review(w, c, t, openings) {
        return;
    }
    let ws = &w.nfl[t].win_share;
    let n = ws.len();
    let last = if n >= 1 { ws[n - 1] } else { 0.5 };
    // What you said in public is on the bar you're judged by (`bar::lift`).
    // A new owner did not hire the coach he found (logic lane L1): in his
    // first two seasons he reads him harder and gives him no grace.
    let first = w.coaches[c].job.map_or(w.year, |j| j.first_season());
    let fresh = super::pro::owners::not_his(w, t, w.year, first);
    let mut push = super::pro::owners::NOT_HIS * fresh;
    // A coordinator you kept when he wanted him gone (`folk::owner_press`).
    let you = market::is_you(w, c);
    if you {
        push += super::folk::owner_press::settled(w, t);
    }
    // The season against the club's bar (lane PB2, `staff/review.rs`).
    let Some(job) = w.coaches[c].job else { return };
    let mut judged = review::nfl(w, c, t, job, push);
    judged.fresh = fresh;
    let hurry = hot_seat::owner_hurry(w, t);
    let p = clamp(judged.chance(review::NFL_SHIFT) * hurry, 0.0, 0.9);
    if w.rng.chance(p) {
        if market::spared(w, c, "fired") {
            return;
        }
        nfl_fired(w, c, t, tenure, "");
        openings.push(Opening { employer: Employer::Nfl(t), role: Role::HeadCoach, prestige: 1.0 });
        // His coordinators stay under contract until the club has its next
        // head coach, who decides on them (`nfl_staff_review`), so the search
        // can hire one of them.
    } else {
        // Kept after a year that nearly cost him the job: he starts the
        // next season on the hot seat, in public.
        hot_seat::carry(w, c, Employer::Nfl(t), p, false);
        pay::nfl_kept(w, c, last, judged.over());
        // Your staff is yours to fire: the owner can only press you on one
        // of your coordinators.
        if you {
            super::folk::owner_press::black_monday(w, t, judged.read, p);
            return;
        }
        // His coordinators, each on his own side (lane PB5, `side_read`).
        let hot = hot_seat::on(w, c);
        let eye = side_read::eye_spread(w.coaches[c].evaluation());
        let head_first = job.first_season();
        let loyalty = w.coaches[c].personality.loyalty;
        for role in [Role::OffensiveCoordinator, Role::DefensiveCoordinator] {
            let Some(a) = nfl_slot(&w.nfl[t], role) else { continue };
            let Some(theirs) = w.coaches[a].job.filter(|j| w.year - j.since >= 1) else { continue };
            let side = side_read::side_of(role).unwrap_or(0);
            let first = theirs.first_season();
            let reads: Vec<f64> = w
                .nfl_seasons
                .iter()
                .filter(|x| x.team == t && x.year >= first)
                .filter_map(|x| x.sides.map(|v| f64::from(v[side])))
                .collect();
            let seen = side_read::two_seasons(&reads).map(|r| r + w.rng.normal(0.0, eye));
            let ties =
                side_read::Ties { holdover: first < head_first, his_tree: w.coaches[a].mentor == Some(c), loyalty };
            let p = clamp(side_read::let_go(seen, judged.read, hot, ties), 0.0, 0.6);
            if w.rng.chance(p) && !market::spared(w, a, "fired") {
                leave(w, a, "fired");
                openings.push(Opening { employer: Employer::Nfl(t), role, prestige: 1.0 });
            }
        }
    }
}

/// An NFL owner fires his head coach after the season, in the news; `more`
/// is the news's last words.
fn nfl_fired(w: &mut World, c: usize, t: usize, tenure: i32, more: &str) {
    leave(w, c, "fired");
    w.coaches[c].recent.clear();
    if w.recording {
        let games = if w.year >= 2021 { 17.0 } else { 16.0 };
        let wins = (w.nfl[t].win_share.last().copied().unwrap_or(0.5) * games).round();
        let text = format!(
            "The {} fire head coach {} after {}, the last one {wins}-{}.{more}",
            w.nfl[t].name,
            w.coaches[c].name,
            seasons_text(tenure),
            games - wins
        );
        let item = story(w, NewsKind::CoachFired, None, Some(t), &[c], text);
        w.news.push(item);
    }
}

/// Your owner lets you go because you wouldn't change coordinator `a`
/// (`folk::owner_press`), days after Black Monday: the search finds the
/// empty seat as it does one from the season. False when you keep the job.
pub(crate) fn nfl_fire_over_staff(w: &mut World, t: usize, a: usize) -> bool {
    let Some(c) = w.nfl[t].head_coach.filter(|&c| market::is_you(w, c)) else { return false };
    let Some(job) = w.coaches[c].job else { return false };
    if market::spared(w, c, "fired") {
        return false;
    }
    let role = w.coaches[a].job.map_or("coordinator", |j| j.role.name());
    let more = format!(" He wouldn't let {role} {} go, as the owner wanted.", w.coaches[a].name);
    let more = super::pronoun::coach(w, c).say(&more);
    nfl_fired(w, c, t, w.year - job.since, &more);
    set_nfl_coaching(w);
    true
}

/// The coaching carousel: firings (with recency bias), "prove it" extensions,
/// retirements, and hiring in order of prestige, where every move opens
/// another job. Coaches climb a ladder: high school, position coach,
/// coordinator, head coach (note 5).
pub(crate) fn carousel(w: &mut World, scope: Scope) {
    let year = w.year;
    note_live(w);
    // The market read before the reviews and searches (realism audit item 6).
    if matches!(scope, Scope::College | Scope::NflFirings) {
        pay::refresh(w);
    }
    // The NCAA rules first: a show-cause order opens a job (11.6).
    if scope == Scope::College {
        super::ncaa::enforcement(w);
        w.moved_cycle = super::sports_act::spoken_for(w).collect();
        ensure_ads(w);
    }
    let mut openings: Vec<Opening> = Vec::new();
    // --- Retirements, firings and extensions -------------------------------------
    for c in 0..w.coaches.len() {
        if scope == Scope::NflHires {
            break;
        }
        let Some(job) = w.coaches[c].job else { continue };
        if !scope.covers(job.employer) {
            continue;
        }
        // A staff whose school is dropping football is let go with the program.
        if let Employer::College(p) = job.employer
            && !w.programs[p].plays(cycle_year(w) + 1)
        {
            continue;
        }
        let age = w.coaches[c].age;
        // You retire when you choose to: your health never ends your career.
        // A serious health scare this year pushes anyone else toward the door
        // (section 6, coaches' lives).
        let you = market::is_you(w, c);
        let scare = if you { 0.0 } else { super::folk::life::retire_push(w, c) };
        let retire =
            !you && age >= 60 && w.rng.chance(clamp(0.04 + 0.03 * (age as f64 - 60.0) + scare * 0.5, 0.0, 1.0));
        // Before 60, his health or burnout (11.15).
        let early = if age < 60 && !you {
            early_exit(w, c, job)
                .or_else(|| (scare > 0.0 && w.rng.chance(0.25 * scare)).then_some("retired for his health"))
        } else {
            None
        };
        // A coach who has won it all more than once can walk away on top in
        // his late fifties (A6: Osborne at 60 after three titles in four
        // years, Stoops at 56): 2% a year a title, to three. Keyed, so the
        // world's shared stream doesn't move.
        let on_top = !you && !retire && early.is_none() && (55..60).contains(&age) && {
            let won = national_titles_here(w, c);
            let key = ((c as u64) << 16) | (year as u64 & 0xFFFF);
            won >= 2 && super::season::key_uniform(w.options.seed as u64 ^ 0xA6_70B, key) < 0.02 * won.min(3) as f64
        };
        let early = if on_top { Some("walked away on top") } else { early };
        if retire || early.is_some() {
            let why = early.unwrap_or("retired");
            leave(w, c, why);
            w.coaches[c].retired = true;
            let prestige = employer_prestige(w, job.employer);
            // A high school's coordinators are replaced by its head coach
            // after the carousel (`hs_staff_year`), not by a search.
            if !(matches!(job.employer, Employer::HighSchool(_)) && job.role != Role::HeadCoach) {
                openings.push(Opening { employer: job.employer, role: job.role, prestige });
            }
            retirement_news(w, c, job, why);
            if job.role == Role::HeadCoach
                && let Employer::College(p) = job.employer
            {
                super::recruiting::decommit_after_firing(w, p);
            }
            continue;
        }
        if job.role != Role::HeadCoach {
            continue;
        }
        let tenure = year - job.since;
        match job.employer {
            Employer::Nfl(t) => nfl_firing(w, c, t, tenure, &mut openings),
            Employer::College(p) => college_review(w, c, p, job, &mut openings),
            Employer::HighSchool(s) => hs_review(w, c, s, tenure, &mut openings),
            // The other leagues' owners review at their own season's end.
            Employer::Other(_) => {}
        }
    }
    if scope == Scope::College {
        ad_turnover(w);
    }
    if scope == Scope::NflFirings {
        set_nfl_coaching(w);
        return;
    }
    // Empty seats from earlier years too. A program starting football hires
    // its staff in the year before its first season.
    let cy = cycle_year(w);
    for p in 0..w.programs.len() {
        if scope != Scope::College {
            break;
        }
        if !w.programs[p].plays(cy + 1) && !w.programs[p].plays(cy + 2) {
            continue;
        }
        let pr = employer_prestige(w, Employer::College(p));
        for role in college_roles() {
            if slot(&w.programs[p], role).is_none()
                && !openings.iter().any(|o| o.employer == Employer::College(p) && o.role == role)
            {
                openings.push(Opening { employer: Employer::College(p), role, prestige: pr });
            }
        }
    }
    for t in 0..w.nfl.len() {
        if scope != Scope::NflHires {
            break;
        }
        // Hires are for next season: a franchise joining then hires now (the
        // Panthers' Capers in January 1995), one going dark doesn't.
        if !super::franchise::active_in(w, t, w.year + 1) {
            continue;
        }
        for role in nfl_roles() {
            if nfl_slot(&w.nfl[t], role).is_none()
                && !openings.iter().any(|o| o.employer == Employer::Nfl(t) && o.role == role)
            {
                openings.push(Opening { employer: Employer::Nfl(t), role, prestige: 1.0 });
            }
        }
    }
    for s in 0..w.high_schools.len() {
        if scope != Scope::HighSchool {
            break;
        }
        if w.high_schools[s].coach.is_none() && !openings.iter().any(|o| o.employer == Employer::HighSchool(s)) {
            let pr = employer_prestige(w, Employer::HighSchool(s));
            openings.push(Opening { employer: Employer::HighSchool(s), role: Role::HeadCoach, prestige: pr });
        }
    }
    let buzz = buzz_list(w);
    let mut moved: HashSet<usize> = HashSet::new();
    hire_all(w, openings, &mut moved, &buzz);
    set_nfl_coaching(w);
}

/// The other leagues' empty seats filled through the market before a
/// season (final build X7): their coaches come from, and go back to, the
/// NFL's and the colleges' pools.
pub(crate) fn fill_others(w: &mut World, jobs: Vec<(Employer, Role)>) {
    if jobs.is_empty() {
        return;
    }
    let queue: Vec<Opening> = jobs
        .into_iter()
        .map(|(employer, role)| Opening { employer, role, prestige: employer_prestige(w, employer) })
        .collect();
    note_live(w);
    let buzz = buzz_list(w);
    let mut moved: HashSet<usize> = HashSet::new();
    hire_all(w, queue, &mut moved, &buzz);
    set_nfl_coaching(w);
}

/// High school coaches with college buzz (note 5).
fn buzz_list(w: &World) -> Vec<usize> {
    w.high_schools.iter().filter_map(|s| s.coach).filter(|&c| hs_buzz(w, c)).collect()
}

/// Fills openings, best jobs first. A college opening becomes a search that
/// decides on its own day (part D 18); an NFL or high school job is filled
/// at once. Every job a hire leaves behind joins the queue.
fn hire_all(w: &mut World, mut queue: Vec<Opening>, moved: &mut HashSet<usize>, buzz: &[usize]) {
    let mut guard = 0;
    while !queue.is_empty() && guard < 200_000 {
        guard += 1;
        queue.sort_by(|a, b| (a.prestige + rung(a.role)).same_cmp(&(b.prestige + rung(b.role))));
        let o = queue.pop().unwrap();
        if matches!(o.employer, Employer::College(_)) {
            schedule_search(w, o);
        } else {
            fill_opening(w, o, moved, buzz, &mut queue);
        }
    }
}

/// A college coaching search under way (part D 18): it decides on its own day.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Search {
    opening: Opening,
    decide_on: crate::calendar::Date,
}

impl World {
    /// Whether a college head coach search is under way at this program
    /// (the job stays empty until the search decides; part D 18).
    pub fn head_search_open(&self, p: usize) -> bool {
        self.searches.iter().any(|s| s.opening.employer == Employer::College(p) && s.opening.role == Role::HeadCoach)
    }

    /// The day a college head coach search under way decides.
    pub(crate) fn head_search_due(&self, p: usize) -> Option<crate::calendar::Date> {
        self.searches
            .iter()
            .find(|s| s.opening.employer == Employer::College(p) && s.opening.role == Role::HeadCoach)
            .map(|s| s.decide_on)
    }
}

/// Starts a college search. Lengths (proposed, not confirmed, from real
/// searches): an FBS head job 4-22 days (2-10 after the regular season),
/// FCS 10-35 (5-21 after it), smaller colleges 14-45,
/// a coordinator 7-30, a position coach 10-40. A head job opened by an
/// in-season firing is filled after the regular season, like real ones.
pub(crate) fn schedule_search(w: &mut World, o: Opening) {
    let Employer::College(p) = o.employer else { return };
    if w.searches.iter().any(|s| s.opening.employer == o.employer && s.opening.role == o.role) {
        return;
    }
    // An assistant's seat with no head coach over it starts no search: it
    // waits for the new head coach, whose arrival opens it (Cain 2026-12-09).
    if waits_for_head(w, o.employer, o.role) {
        return;
    }
    // After the regular season a head search is a sprint: signees, the
    // portal and a staff to hire can't wait (real January chains: Michigan
    // 2 days in 2024, Washington 2, Arizona 5, San Jose State 4).
    let late = w.today >= w.dates.fbs_regular_end || w.today < w.dates.spring_practice.0;
    let (lo, hi) = match (o.role, w.programs[p].division) {
        (Role::HeadCoach, Division::FBS) if late => (2, 10),
        (Role::HeadCoach, Division::FCS) if late => (5, 21),
        (Role::HeadCoach, Division::FBS) => (4, 22),
        (Role::HeadCoach, Division::FCS) => (10, 35),
        (Role::HeadCoach, _) => (14, 45),
        (Role::OffensiveCoordinator | Role::DefensiveCoordinator, _) => (7, 30),
        (Role::PositionCoach(_), _) => (10, 40),
    };
    let mut decide_on = w.today.add(w.rng.int(lo, hi));
    let y = &w.dates;
    if o.role == Role::HeadCoach && w.today >= y.fall_camp && w.today < y.fbs_regular_end {
        decide_on = y.fbs_regular_end.add(w.rng.int(1, 12));
    }
    w.searches.push(Search { opening: o, decide_on });
}

/// A head search at a program whose interim coaches the season (a summer
/// exit's): fall camp's forced decisions leave it to its own day.
fn interim_search(w: &World, o: Opening) -> bool {
    matches!(o.employer, Employer::College(p) if o.role == Role::HeadCoach
        && w.programs[p].head_coach.is_none()
        && w.programs[p].sideline.is_some())
}

/// The searches that decide today (part D 18), best jobs first. With
/// `force` every search still open decides now (fall camp: no team starts a
/// season without a staff).
pub(crate) fn college_searches_day(w: &mut World, force: bool) {
    let mut rounds = 0;
    note_live(w);
    while !w.searches.is_empty() && rounds < 50 {
        rounds += 1;
        let today = w.today;
        // A head search after a summer exit waits for its own day even at
        // fall camp: its interim coaches the games (`summer_exits`).
        // A head job promised to a man the college sports law holds waits
        // for his season's end, and is his the next morning.
        let (mut due, later): (Vec<Search>, Vec<Search>) = std::mem::take(&mut w.searches).into_iter().partition(|s| {
            let o = s.opening;
            if super::sports_act::promised(w, o.employer, o.role) {
                !super::sports_act::waits(w, o.employer, o.role)
            } else {
                s.decide_on <= today || (force && !interim_search(w, o))
            }
        });
        w.searches = later;
        if due.is_empty() {
            return;
        }
        due.sort_by(|a, b| {
            (b.opening.prestige + rung(b.opening.role)).same_cmp(&(a.opening.prestige + rung(a.opening.role)))
        });
        let buzz = buzz_list(w);
        let mut moved = std::mem::take(&mut w.moved_cycle);
        let mut queue = Vec::new();
        for s in due {
            let Employer::College(p) = s.opening.employer else { continue };
            // Filled another way already (an assistant promoted to a head job).
            if slot(&w.programs[p], s.opening.role).is_some() {
                continue;
            }
            fill_opening(w, s.opening, &mut moved, &buzz, &mut queue);
        }
        hire_all(w, queue, &mut moved, &buzz);
        w.moved_cycle = moved;
        set_nfl_coaching(w);
        if !force {
            return;
        }
    }
}

/// One opening filled: the search's list, each name weighing the offer,
/// the promotion or young assistant when nobody says yes, the news. A new
/// college head coach then picks his staff.
/// A coordinator search's weight on his play calling, per point above the
/// middle, read with noise (program fortunes item 8): a 16 caller against an
/// 11 is worth 3 points, about what a teaching gap of six points on his side
/// is (proposed, not confirmed).
const CALL_WEIGHT: f64 = 0.6;

/// In-state searches: how many of the best-known coaches in the school's own
/// state a head search and a coordinator search call (proposed, not
/// confirmed).
const NEAR_HEAD: usize = 4;
const NEAR_COORD: usize = 3;
/// What a college search gives a man who knows its state, in the score's
/// points, when he coaches there now and his recruiting ties cover it
/// (proposed, not confirmed). Sized on the FBS head coach hires of 2021-2025,
/// 8.4% from another school in the same state (`coach_moves.json`): on seed
/// 563's small world 4.4% before, 10.5% at 1.0 and 1.3, 12.8% at 2.0
/// (`docs/trials/in-state-searches.md`).
pub(crate) const NEAR_EDGE: f64 = 1.0;

/// A head search's weight on a man's record as a head coach (head coaching
/// experience, Cain 2026-12-13): an athletic director or owner hires a man
/// who has run a program (hired a staff, handled the boosters and the
/// press, won) before one who hasn't, so 49% of new FBS head coaches in
/// 2021-2025 were head coaches (`coach_moves.json`). In the score's points,
/// full once his head seasons as the search sees them are many: what having
/// been a head coach is worth, and each win share above .500 (proposed, not
/// confirmed; sized on seed 529, `docs/trials/head-coaching-experience.md`).
const HEAD_EXP: f64 = 3.0;
const HEAD_WIN: f64 = 10.0;
/// Each year since a head job ended counts this much less (an athletic
/// director reads his last jobs first), and a record is read against a
/// season's worth of .500 (12 games) so a short stint says little.
const HEAD_FADE: f64 = 0.85;
const HEAD_PRIOR_GAMES: f64 = 12.0;

/// A rung down the college ladder inside one of the trade's levels
/// (Division III or the NAIA to a Division II search, a junior college to a
/// Division III or NAIA one): a head search sees this share of a man's work
/// there each rung, his head record, his name and his heat, as an FBS
/// search sees an FCS head record. The trade reads the small colleges as
/// one level, but an athletic director knows a Division III program gives
/// no scholarships. Division II hired about 7% of its head coaches from
/// sitting Division III and NAIA head coaches in 2022-2025 (the Wikipedia
/// season pages `coach_changes_lower.json` reads), the world 65% when it
/// read them as its own. Proposed, not confirmed.
const RUNG: f64 = 0.49;

/// How much of a man's name and heat a college head search at ladder rung
/// `rung` sees when he works at a lower rung of the same trade level:
/// [`RUNG`] a rung. One elsewhere.
pub(crate) fn rung_share(w: &World, c: usize, reader: Seen, rung: u8) -> f64 {
    let co = &w.coaches[c];
    let at = co.job.map(|j| j.employer).or_else(|| co.history.last().map(|s| s.employer));
    match at {
        Some(e @ Employer::College(q)) if employer_seen(w, e).shows == reader.shows => {
            RUNG.same_powi(ladder(w.programs[q].division).saturating_sub(rung) as i32)
        }
        _ => 1.0,
    }
}

/// What his record as a head coach is worth to a head search at a level
/// (`reader`), in the score's points. Every head job he held and holds
/// counts, each as far as the search sees its level and fading by the
/// years since it ended. A head job at the search's level or above counts
/// in full, one below it at the square of the share the trade sees of that
/// level against the search's own (an FCS record at 0.49 to an FBS search,
/// a Division II one at 0.2): an athletic director discounts wins against
/// lesser teams more than the trade's standing does. At 0.7, FCS head
/// coaches took 14% of new FBS head jobs on seed 529 (real 9%), at 0.49
/// 10% (proposed, not confirmed). An NFL or other-league owner reads only
/// pro head jobs: owners doubt that college success carries over (11.11),
/// which the score's doubt already prices.
/// Zero for a man who has never been a head coach.
/// For a college search, `rung` is its ladder rung ([`ladder`]): a head job
/// at a lower rung on the trade's same level counts at [`RUNG`] a rung.
pub(crate) fn head_record_by(w: &World, c: usize, reader: Seen, rung: Option<u8>, pro_only: bool) -> f64 {
    let co = &w.coaches[c];
    let cy = cycle_year(w);
    let (mut seasons, mut seen, mut wins, mut games) = (0.0, 0.0, 0.0, 0.0);
    let mut add = |e: Employer, from: i32, to: i32, won: u32, lost: u32| {
        if pro_only && !matches!(e, Employer::Nfl(_) | Employer::Other(_)) {
            return;
        }
        let shows = employer_seen(w, e).shows;
        let shows = if shows >= reader.shows {
            match (rung, e) {
                (Some(r), Employer::College(q)) if shows == reader.shows => {
                    RUNG.same_powi(ladder(w.programs[q].division).saturating_sub(r) as i32)
                }
                _ => 1.0,
            }
        } else {
            (shows / reader.shows).same_powi(2)
        };
        let fade = HEAD_FADE.same_powi((cy - to).max(0));
        let n = ((to - from).max(0) as f64).max(((won + lost) as f64 / 12.0).min(1.0));
        seasons += fade * n;
        seen += fade * n * shows;
        wins += fade * won as f64;
        games += fade * (won + lost) as f64;
    };
    for s in co.history.iter().filter(|s| s.role == Role::HeadCoach) {
        add(s.employer, s.from, s.to, s.wins, s.losses);
    }
    if let Some(j) = co.job.filter(|j| j.role == Role::HeadCoach) {
        add(j.employer, j.since, cy, co.wins, co.losses);
    }
    if seasons <= 0.0 {
        return 0.0;
    }
    // How far the search sees his head seasons, and how sure it is of them.
    let level = seen / seasons;
    let sure = seasons / (seasons + 2.0);
    let share = (wins + 0.5 * HEAD_PRIOR_GAMES) / (games + HEAD_PRIOR_GAMES);
    level * sure * (HEAD_EXP + HEAD_WIN * (share - 0.5))
}

/// What a team's own man is worth to its head search beyond what he'd be to
/// anyone else's (promotions from within; proposed, not confirmed, sized on
/// `head_coach_promotions.json`). The athletic director or the owner and the
/// players have watched his work every day, where every other name is a
/// reputation (a high school's search reads its own state's coaches, whom it
/// knows about as well).
const KNOWN_HERE: f64 = 2.25;

/// What it costs a man who has only run a room: he has never run a side of
/// the ball, let alone a program. A fifth of the real promotions below the
/// FBS were position coaches or associate head coaches.
const SIDE_FIRST: f64 = 4.75;

/// The share of [`SIDE_FIRST`] a man who has only run a room pays at
/// another school's head search: his own school has watched every week what
/// he hasn't run, where an outside search reads a room at a bigger program
/// on his résumé. Sized on Division II's real hires of 2022-2025, about one
/// in five of them a position coach from a level or two up (Navy's
/// offensive line coach, Georgia's special teams coordinator, Rice's
/// receivers coach). Proposed, not confirmed.
const SIDE_AWAY_SHARE: f64 = 0.5;

/// What a team whose head coach left on his own puts on carrying on with the
/// men who built it with him. A team that let its head coach go wants a
/// change. Real promotions after a firing against after a coach who left:
/// the FBS 7% and 22%, the FCS 3% and 29%, Division II 9% and 35%, Division
/// III 26% and 38%, the NFL 14% and 40%.
const CARRY_ON: f64 = 2.25;

/// What a man adds to his read in a head search at `e`: the work its own
/// people have watched ([`KNOWN_HERE`]) and its wish to carry on (`carry`,
/// [`carry_on`]) for one of its own men, and for any man who has only run a
/// room, on its staff or another's, the side he has never run
/// ([`SIDE_FIRST`]).
pub(crate) fn at_home(w: &World, c: usize, e: Employer, carry: f64) -> f64 {
    let Some(job) = w.coaches[c].job else { return 0.0 };
    let side = if matches!(job.role, Role::PositionCoach(_)) { SIDE_FIRST } else { 0.0 };
    if job.employer != e {
        return -SIDE_AWAY_SHARE * side;
    }
    let known = if matches!(e, Employer::HighSchool(_)) { 0.0 } else { KNOWN_HERE };
    known + carry - side
}

/// What one of its own coordinators has on an outsider in a head search
/// ([`at_home`]).
pub(crate) fn known_here(w: &World, e: Employer) -> f64 {
    if matches!(e, Employer::HighSchool(_)) { 0.0 } else { KNOWN_HERE + carry_on(w, e) }
}

/// How much a head search wants to carry on with its own ([`CARRY_ON`]):
/// nothing when the last head coach was let go.
pub(crate) fn carry_on(w: &World, e: Employer) -> f64 {
    if last_head(w, e).is_some_and(on_his_own) { CARRY_ON } else { 0.0 }
}

/// Why the last head coach here left, as his record says it. An interim's
/// spell doesn't count: the man before him is the one the team lost.
pub(crate) fn last_head(w: &World, e: Employer) -> Option<&'static str> {
    let stint = |c: usize| {
        w.coaches[c].history.iter().rev().find(|s| {
            s.employer == e
                && s.role == Role::HeadCoach
                && !s.ended.contains("interim")
                && s.ended != REPLACED_BEFORE_A_GAME
        })
    };
    let newest = |ids: &mut dyn Iterator<Item = usize>| ids.filter_map(stint).max_by_key(|s| s.to).map(|s| s.ended);
    // The men who coached its last seasons; every coach for a team with no
    // season of its own yet.
    let lately = match e {
        Employer::College(p) => newest(&mut w.programs[p].seasons.iter().rev().take(3).filter_map(|s| s.coach)),
        Employer::HighSchool(s) => {
            return newest(&mut w.high_schools[s].seasons.iter().rev().take(3).filter_map(|s| s.coach));
        }
        _ => None,
    };
    lately.or_else(|| newest(&mut (0..w.coaches.len())))
}

/// Whether a head coach left of his own accord: another job, retirement,
/// his health or his family, a resignation.
fn on_his_own(ended: &str) -> bool {
    ["left for", "hired by", "promoted", "retired", "resigned", "stepped away", "walked away"]
        .iter()
        .any(|w| ended.starts_with(w))
}

/// How well a man knows a state's football, 0-1 (in-state searches): half
/// for coaching there now (or last, when he is between jobs), where its
/// athletic director, boosters and press have watched him; half for his
/// recruiting ties to its high schools, built from the players he coached
/// out of them (`Work::ties`), on a curve where 1.5 full ties read 0.63.
/// A man who grew up there adds a little on top (proposed, not confirmed).
pub(crate) fn knows_state(w: &World, c: usize, state: usize) -> f64 {
    let co = &w.coaches[c];
    let at = co.job.map(|j| j.employer).or_else(|| co.history.last().map(|s| s.employer));
    knew_state(w, c, at, state)
}

/// The same for a man whose last work is at `at` (before the job he has just
/// taken).
pub(crate) fn knew_state(w: &World, c: usize, at: Option<Employer>, state: usize) -> f64 {
    let co = &w.coaches[c];
    let here = if at.and_then(|e| employer_state(w, e)) == Some(state) { 1.0 } else { 0.0 };
    let ties = co.ties_at(|h| w.high_schools[h].state == state);
    let home = if co.home_state == Some(state) { 0.15 } else { 0.0 };
    (0.5 * here + 0.5 * (1.0 - (-ties / 1.5).same_exp()) + home).min(1.0)
}

/// Whether an employer and a coach parted this cycle or last: it let him
/// go, or he walked out on it. Neither calls the other so soon, for any
/// job there, whatever he has done since. A man who left for another job or
/// moved up parted with nobody, and one on its staff now is back.
pub(crate) fn parted(w: &World, c: usize, e: Employer) -> bool {
    let co = &w.coaches[c];
    if co.job.is_some_and(|j| j.employer == e) {
        return false;
    }
    let left = |why: &str| ["left for", "hired by", "promoted", "named interim"].iter().any(|x| why.starts_with(x));
    co.history.iter().rev().find(|s| s.employer == e).is_some_and(|s| s.to >= cycle_year(w) - 1 && !left(s.ended))
}

/// Whether a staff seat waits for its team's next head coach (Cain
/// 2026-12-09): an athletic director or an owner doesn't hire coordinators
/// and position coaches for a head coach he hasn't hired yet. A seat that
/// opens while the head job is empty stays open, the assistants still
/// under contract stay until the new man decides on them, and his arrival
/// opens the searches (`open_his_seats`). A high school's head coach picks
/// his coordinators after its carousel (`hs_staff_year`).
pub(crate) fn waits_for_head(w: &World, e: Employer, r: Role) -> bool {
    r != Role::HeadCoach && holder(w, e, Role::HeadCoach).is_none()
}

/// A new head coach's open seats, after he has brought his own men and
/// decided on the holdovers: each becomes his search (a college's) or his
/// hire (a club's), unless one is already under way or queued.
fn open_his_seats(w: &World, e: Employer, queue: &mut Vec<Opening>) {
    let roles: Vec<Role> = match e {
        Employer::College(_) => college_roles().skip(1).collect(),
        Employer::Nfl(_) | Employer::Other(_) => vec![Role::OffensiveCoordinator, Role::DefensiveCoordinator],
        Employer::HighSchool(_) => return,
    };
    let prestige = employer_prestige(w, e);
    for role in roles {
        let searching = w.searches.iter().any(|s| s.opening.employer == e && s.opening.role == role);
        if open_slot(w, e, role) && !searching && !queue.iter().any(|q| q.employer == e && q.role == role) {
            queue.push(Opening { employer: e, role, prestige });
        }
    }
}

fn fill_opening(w: &mut World, o: Opening, moved: &mut HashSet<usize>, buzz: &[usize], queue: &mut Vec<Opening>) {
    // A seat whose head coach is gone waits for the next one, also when its
    // search was under way (Cain 2026-12-09): nobody hires his staff for him.
    if waits_for_head(w, o.employer, o.role) {
        return;
    }
    // Yours from the day your school year or your team's season ends
    // (`market::Signed`), or promised to a man who finishes his season first.
    if market::held(w, o.employer, o.role) || super::sports_act::waits(w, o.employer, o.role) {
        return;
    }
    let agreed = super::sports_act::starts(w, o.employer, o.role);
    // Your head coach promised you the first call on it.
    if super::ground::staff::desk::first_call(w, o.employer, o.role) {
        market::offer(w, o.employer, o.role, o.prestige, 0);
        return;
    }
    let year = w.year;
    // One of your own high school assistants can be the school's pick
    // (update 2, G2): he takes the job and joins your tree.
    if let Employer::HighSchool(s) = o.employer
        && o.role == Role::HeadCoach
        && let Some(i) = super::legacy::tree::assistant_pick(w, s)
        && let Some(c) = super::legacy::tree::promote_assistant(w, i)
    {
        moved.insert(c);
        hire(w, c, o.employer, o.role);
        return;
    }
    // A head coach promotes his own off-field man in that room when he
    // rates him ready (minor bug 252): he has watched him work every day,
    // so his read is close, and the bar is the level's position coaches in
    // that room. Support staff were 20-25% of FBS on-field hires in 2023-25
    // (247Sports and CBS Sports audits), most of them promoted at home.
    if let (Employer::College(p), Role::PositionCoach(g)) = (o.employer, o.role)
        && market::me(w).is_none_or(|m| w.coaches[m].job.is_none_or(|j| j.employer != o.employer))
        && !roads::your_post(w, o.employer, o.role)
        && let Some(c) = ready_at_home(w, p, g, moved)
    {
        moved.insert(c);
        hire(w, c, o.employer, o.role);
        return;
    }
    // A summer exit's interim or an in-season firing's: the athletic
    // director decides on him first, from his games, as he does on yours
    // (`interim::ai_review`). Kept, the tag comes off; passed over, the
    // search goes outside without him.
    let call = if agreed.is_some() { None } else { interim::ai_review(w, o, moved) };
    // A man who agreed weeks ago starts today: nobody else is called.
    let kept = agreed.as_ref().map(|a| a.coach).or(call.filter(|x| x.1).map(|x| x.0));
    let passed = call.filter(|x| !x.1).map(|x| x.0);
    let fresh = w.coaches.len();
    let mut candidates = if kept.is_some() { Vec::new() } else { candidate_pool(w, o, moved, buzz) };
    candidates.retain(|&c| Some(c) != passed);
    // Nobody rehires the man he parted with this cycle or last, and nor does
    // your old school you (`market::candidate`).
    candidates.retain(|&c| !parted(w, c, o.employer));
    // You are on the list when you put your name in or the job is the kind
    // you let it be known you want; never otherwise (lane 10).
    let me = market::me(w);
    if let Some(m) = me {
        candidates.retain(|&c| c != m);
        if kept.is_none() && !moved.contains(&m) && market::candidate(w, o.employer, o.role) {
            candidates.push(m);
        }
    }
    let mut my_rng = me.map(|_| market::rng(w, o.employer, o.role));
    let my_bonus = market::bonus(w, o.employer, o.role);
    let (needs_prestige, is_hs) = match o.employer {
        Employer::HighSchool(s) => (w.high_schools[s].prestige, true),
        Employer::College(p) => (w.programs[p].prestige, false),
        Employer::Nfl(_) => (1.0, false),
        Employer::Other(f) => (super::pro::other::prestige(f), false),
    };
    let nfl = matches!(o.employer, Employer::Nfl(_) | Employer::Other(_));
    // An NFL team doesn't recruit and is its own exposure: it pays for teaching.
    let needs = if nfl {
        HiringNeeds { network: 0.0, teaching: 0.6, recruiting: 0.0, name: 0.0 }
    } else {
        hiring_needs(needs_prestige, is_hs)
    };
    let needs = HiringNeeds { name: name_weight(w, o.employer, o.role), ..needs };
    let hiring_hc = match o.employer {
        Employer::College(p) if o.role != Role::HeadCoach => w.programs[p].head_coach,
        Employer::Nfl(t) if o.role != Role::HeadCoach => w.nfl[t].head_coach,
        Employer::Other(f) if o.role != Role::HeadCoach => super::pro::other::head_coach(w, f),
        _ => None,
    };
    // Nobody sees a coach's teaching directly (note 15B). A school reads
    // it from film and calls, sharper with a well-connected staff, and
    // adds what it can see: how his players grew and moved up.
    let net = match hiring_hc {
        Some(h) => w.coaches[h].contacts,
        None => 6.0 + 10.0 * needs_prestige,
    };
    let read_sd = clamp(3.5 - 0.15 * (net - 10.0), 1.5, 5.0);
    // A coordinator's play calling is read through the hiring head coach's
    // eye (program fortunes item 8, Cain 2026-11-24): his eye for players
    // and his own feel for calling a game, so a good one hires the 16 play
    // caller over the 11 with the bigger network and a poor one still
    // misses sometimes. With no head coach the search reads like its
    // network (proposed, not confirmed: half his eye, half his calling).
    let call_sd = match hiring_hc {
        Some(h) => {
            let eye = 0.5 * w.coaches[h].evaluation() + 0.5 * w.coaches[h].calling();
            clamp(3.5 - 0.15 * (eye - 10.0), 1.5, 5.0)
        }
        None => read_sd,
    };
    let fbs_assistant = o.role != Role::HeadCoach
        && matches!(o.employer, Employer::College(p) if w.programs[p].division == Division::FBS);
    let near_state = match o.employer {
        Employer::College(p) => Some(w.programs[p].state),
        _ => None,
    };
    // Each man's standing and form as this search's level sees them (coach
    // standing reads the résumé).
    let reader = employer_seen(w, o.employer);
    let carry = if o.role == Role::HeadCoach { carry_on(w, o.employer) } else { 0.0 };
    let search_rung = match o.employer {
        Employer::College(p) => Some(ladder(w.programs[p].division)),
        _ => None,
    };
    let buzzes: Vec<f64> = candidates
        .iter()
        .map(|&c| {
            let buzz = buzz_by(w, c, needs.name, reader);
            match search_rung {
                Some(r) if o.role == Role::HeadCoach => {
                    reader.typical + rung_share(w, c, reader, r) * (buzz - reader.typical)
                }
                _ => buzz,
            }
        })
        .collect();
    let mut scored: Vec<(usize, f64)> = candidates
        .into_iter()
        .zip(buzzes)
        .map(|(c, buzz)| {
            // Your read comes from your own stream, so no world draw moves.
            let rng: &mut Rng = match my_rng.as_mut() {
                Some(r) if Some(c) == me => r,
                _ => &mut w.rng,
            };
            let mut s = candidate_score(&w.coaches[c], buzz, needs, rng);
            let coach = &w.coaches[c];
            let seen = |g: Group, rng: &mut Rng| {
                let u = coach.units[g as usize];
                coach.teaching(g) - 10.0
                    + rng.normal(0.0, read_sd)
                    + 2.5 * u.growth_read()
                    + 0.8 * (1.0 + u.moved_up).same_ln()
            };
            match o.role {
                // A coordinator hire is judged on his side of the ball.
                Role::OffensiveCoordinator | Role::DefensiveCoordinator => {
                    // The club's own position coach, the first the search
                    // draws, knows its players and scheme (minor bug 244).
                    if matches!(o.employer, Employer::Nfl(_)) && c == fresh && coach.history.is_empty() {
                        s += 3.0;
                    }
                    let off = o.role == Role::OffensiveCoordinator;
                    let side: f64 = Group::ALL
                        .iter()
                        .filter(|g| g.offense() == off && **g != Group::Specialists)
                        .map(|&g| seen(g, rng))
                        .sum::<f64>()
                        / 4.0;
                    s += 0.5 * side;
                    s += CALL_WEIGHT * (coach.calling() + rng.normal(0.0, call_sd) - 10.0);
                    if coach.came_up.offense() != off {
                        s -= 1.0;
                    }
                }
                // A position coach is judged on teaching his group, and on
                // whether he came up coaching it or his record there stands out.
                Role::PositionCoach(g) => {
                    s += 0.8 * seen(g, rng);
                    // His own off-field man works the room every day: the
                    // head coach knows his work, and he knows the players,
                    // the scheme and the recruits (minor bug 252).
                    if coach.junior_now().is_some_and(|j| j.employer == o.employer) {
                        s += 2.0;
                    }
                    let u = coach.units[g as usize];
                    if coach.came_up == g {
                        s += 0.6;
                    } else if coach.came_up.offense() != g.offense() && u.growth_read() < 0.3 && u.moved_up < 2.0 {
                        s -= 1.5;
                    }
                }
                Role::HeadCoach => {
                    // Committees rarely hand a first head job to a man near
                    // retirement, and prefer coaches in their prime.
                    let age = coach.age as f64;
                    let been_head = coach.history.iter().any(|h| h.role == Role::HeadCoach)
                        || coach.job.is_some_and(|j| j.role == Role::HeadCoach);
                    s -= 0.5 * (age - 58.0).max(0.0);
                    if !been_head {
                        s -= 0.8 * (age - 54.0).max(0.0);
                    }
                    // A man who has run a program, and won, before one who
                    // hasn't (head coaching experience). A high school's
                    // search reads its own way, as before.
                    if !is_hs {
                        s += head_record_by(w, c, reader, search_rung, nfl);
                    }
                }
            }
            // Each world doubts the other's record (11.11, 11.12): NFL owners
            // doubt that college success carries over (a different game, no
            // recruiting edge); a college search doubts a man with no
            // recruiting ties (proposed, not confirmed: 4 and 2 points for a
            // head job, half for a coordinator job).
            let head = if o.role == Role::HeadCoach { 1.0 } else { 0.5 };
            if nfl && !has_coached(coach, true) {
                // A national champion has shown he can build and run a team:
                // owners doubt him less (A6; Saban, Meyer and Harbaugh were
                // hired off college titles). 1.5 points a title, to two.
                let champ = if o.role == Role::HeadCoach { fbs_titles_here(w, c).min(2) as f64 } else { 0.0 };
                let doubt = if o.role == Role::HeadCoach { 1.6 } else { 1.5 };
                s -= (4.0 - 1.5 * champ) * doubt;
            } else if !nfl && !is_hs && !has_coached(coach, false) && !matches!(o.role, Role::PositionCoach(_)) {
                s -= 2.0 * head;
            }
            // An FBS staff hires the men its own game knows (minor bug 252).
            if fbs_assistant {
                let top = |e: Employer| match e {
                    Employer::College(q) => w.programs[q].division == Division::FBS,
                    Employer::Nfl(_) => true,
                    _ => false,
                };
                let known = coach.history.iter().any(|h| top(h.employer))
                    || coach.job.is_some_and(|j| top(j.employer))
                    || coach.junior_now().is_some_and(|j| top(j.employer));
                if !known {
                    s -= 2.0;
                }
            }
            // A college search weighs a man who knows its state (in-state
            // searches): its recruiting is in his ties, and its athletic
            // director, boosters and press know his work. An NFL club and a
            // high school (whose pool is its state already) don't.
            if let Some(st) = near_state {
                s += NEAR_EDGE * knows_state(w, c, st);
            }
            // A high school's pool is its state already, so it weighs a man
            // who lives near it the same way: the principal and the parents
            // know his teams, and he knows the town, its youth league and
            // its middle school (local high school hires).
            if is_hs {
                s += NEAR_EDGE * (1.0 - moves::uproots(w, c, o.employer));
            }
            // The program's own men in a head search: the athletic
            // director and the players have watched their work every day,
            // and they know the roster, the class just signed and the
            // campus (`at_home`).
            if o.role == Role::HeadCoach {
                s += at_home(w, c, o.employer, carry);
            }
            // Head coaches hire from their own tree (note 2: how the gap travels).
            if hiring_hc.is_some() && w.coaches[c].mentor == hiring_hc {
                s += OWN_TREE;
            }
            // A service academy looks for the men who run the option first,
            // as an option program does for its offense and to carry on;
            // other schools doubt them (option offense OP2).
            s += super::option_staff::edge(w, c, o.employer, o.role, carry);
            // The committee bias falls hardest on head jobs, offensive
            // coordinators and the quarterback and line rooms, least on the
            // other position coaches (minor bugs 161 and 243). Real FBS staffs
            // around 2015 (FootballScoop): offensive line coaches 2.3% Black,
            // defensive backs 55%, defensive line 48%, linebackers 21%,
            // running backs and receivers over half of color, offensive
            // coordinators 10 of 142; in 2022 position coaches 44% Black,
            // offensive coordinators 7-9%, defensive over 20% (trial 4 topic
            // 9). An offensive coordinator's search weighs it above a head
            // job's: his pool is the position coaches, a head job's the
            // coordinators. The rung weights are proposed, not confirmed.
            if !is_hs {
                let rung = match o.role {
                    Role::HeadCoach => 1.0,
                    Role::OffensiveCoordinator => 1.4,
                    // The NFL's defensive coordinators are its head coaches'
                    // road (9 of 21 Black head coaches of the Rooney Rule era
                    // came from one; Penn/ASU): at 0.8 the league read 1-7
                    // of color a season in 2005-18 and 1.9-4.1 head coaches
                    // of color, at 0.55 7-15 and 6.0 and 5.9 (real about 6).
                    // Once its searches also called its own position coaches
                    // and the men let go who wait as analysts (minor bug
                    // 244), 0.55 read 1-6 a season, so 0.3.
                    Role::DefensiveCoordinator if matches!(o.employer, Employer::Nfl(_)) => 0.3,
                    Role::DefensiveCoordinator => 0.8,
                    Role::PositionCoach(Group::QB) => 1.5,
                    Role::PositionCoach(Group::OL) => 2.0,
                    Role::PositionCoach(Group::Specialists) => 0.5,
                    Role::PositionCoach(_) => 0.0,
                };
                // A head job has its own weight (minor bugs 127 and 148),
                // set against the real head coaches: in the NFL about 3 of 31
                // of color around 2000, then about a fifth after the Rooney
                // Rule (2003) made every search interview one (9 of 32 in
                // 2024); at FBS about 12% Black since the 2010s (16 of 134 in
                // 2024, CBS Sports). The weights are proposed, not confirmed.
                let head = match (o.employer, o.role) {
                    (Employer::Nfl(_), Role::HeadCoach) if year >= 2003 => 0.05,
                    (Employer::Nfl(_), Role::HeadCoach) => 0.3,
                    (_, Role::HeadCoach) => 0.85,
                    _ => 1.0,
                };
                s -= rung * head * hiring_bias(w.coaches[c].ethnicity, year, needs_prestige);
            }
            if Some(c) == me {
                s += my_bonus;
            }
            (c, s)
        })
        .collect();
    // The Rooney Rule (2003): every NFL head search interviews a candidate
    // of color, and the interview shows the owner what a read from afar
    // misses (minor bug 244: DuBois 2016 found the rule raised the chance a
    // minority candidate filled a head job; without it the world hired 9-19
    // of about 105 of color in 2003-18, real about 19). The best-regarded
    // one gains a point (proposed, not confirmed).
    if matches!(o.employer, Employer::Nfl(_))
        && o.role == Role::HeadCoach
        && year >= 2003
        && let Some(k) = (0..scored.len())
            .filter(|&i| w.coaches[scored[i].0].ethnicity != Ethnicity::White && Some(scored[i].0) != me)
            .max_by(|&a, &b| scored[a].1.same_cmp(&scored[b].1))
    {
        scored[k].1 += 1.0;
    }
    scored.sort_by(|a, b| b.1.same_cmp(&a.1));
    let mut hired = kept;
    let mut why = match &agreed {
        Some(a) => a.why.clone(),
        None if kept.is_some() => interim::KEPT.to_string(),
        None => String::new(),
    };
    // A search works down its list: when the first names say no, the
    // school calls the next ones (proposed, not confirmed: 20 calls).
    // Each one weighs the offer his own way (11.13).
    let mut price = agreed.as_ref().and_then(|a| a.price);
    for (rank, &(c, _)) in scored.iter().take(20).enumerate() {
        // You are their pick: the job waits for your answer, unless getting
        // you out of your deal leaves too little for your pay.
        if Some(c) == me {
            if market::too_dear(w, o.employer, o.role, rank) {
                continue;
            }
            market::offer(w, o.employer, o.role, o.prestige, rank);
            return;
        }
        // One of your men (Ground lane G10): his answer once you've had
        // your chance to counter; the job waits for it.
        if let Some(ans) = super::ground::staff::carousel::courted_answer(w, c, o.employer, o.role) {
            match ans {
                Some((reason, pay)) => {
                    hired = Some(c);
                    why = reason;
                    price = Some(pay);
                    break;
                }
                None => continue,
            }
        }
        if let Some((reason, pay)) = weigh_offer_at(w, c, o, rank) {
            if super::ground::staff::carousel::courting(w, c, o.employer, o.role, o.prestige, &reason, pay) {
                return;
            }
            hired = Some(c);
            why = reason;
            price = Some(pay);
            break;
        }
    }
    // Nobody outside said yes to a head job: the school or team promotes
    // its own coordinator, the better-regarded one (an interim who stays).
    if hired.is_none() && o.role == Role::HeadCoach && !is_hs {
        let own = match o.employer {
            Employer::College(p) => [w.programs[p].oc, w.programs[p].dc],
            Employer::Nfl(t) => [w.nfl[t].oc, w.nfl[t].dc],
            Employer::Other(f) => [
                super::pro::other::slot(w, f, Role::OffensiveCoordinator),
                super::pro::other::slot(w, f, Role::DefensiveCoordinator),
            ],
            Employer::HighSchool(_) => [None, None],
        };
        // With no coordinator on the staff, its position coaches.
        let mut own: Vec<Option<usize>> = own.to_vec();
        if own.iter().all(|c| c.is_none())
            && let Employer::College(p) = o.employer
        {
            own.extend(college_roles().skip(3).map(|role| slot(&w.programs[p], role)));
        }
        hired = own
            .into_iter()
            .flatten()
            .filter(|c| !moved.contains(c))
            .filter(|&c| !super::folk::you::away(w, c))
            .filter(|&c| Some(c) != me || market::would_hear(w, o.employer, o.role))
            .max_by(|&a, &b| standing_by(w, a, reader).same_cmp(&standing_by(w, b, reader)));
        why = "the names outside said no".to_string();
        if hired.is_some() && hired == me {
            market::offer(w, o.employer, o.role, o.prestige, 0);
            return;
        }
        price = hired.map(|c| pay::offer(w, c, o.employer, o.role, 19));
    }
    // The college sports law: he can't be anyone else's head coach before
    // his own team's season is over. The job is his; he starts then.
    if let Some(c) = hired
        && let Some(until) = super::sports_act::coach_held_until(w, c, o.employer, o.role)
    {
        moved.insert(c);
        agreed_news(w, c, o.employer);
        super::sports_act::agree(w, c, o.employer, price, why);
        w.searches.push(Search { opening: o, decide_on: until });
        return;
    }
    let left = hired.and_then(|c| w.coaches[c].job);
    let c = match hired {
        Some(c) => {
            if let Some(job) = w.coaches[c].job {
                leave(w, c, "left for another job");
                let prestige = employer_prestige(w, job.employer);
                queue.push(Opening { employer: job.employer, role: job.role, prestige });
                if job.employer != o.employer {
                    departure_news(w, c, job, o, &why);
                }
                if job.role == Role::HeadCoach
                    && let Employer::College(q) = job.employer
                {
                    let reopened = super::recruiting::decommit_after_firing(w, q);
                    super::follow_recruiter::head_left(w, c, q, reopened);
                }
            }
            c
        }
        None => {
            // Nobody suitable said yes: promote a young assistant.
            why = if o.role == Role::HeadCoach {
                "a long-time assistant's first head job, after the names on the list said no".to_string()
            } else {
                String::new()
            };
            let tier = match o.employer {
                Employer::HighSchool(_) => CoachTier::HighSchool,
                Employer::College(p) => tier_of(w.programs[p].division),
                Employer::Nfl(_) => CoachTier::Nfl,
                Employer::Other(_) => CoachTier::Fcs,
            };
            // A head job goes to a long-time assistant; assistant jobs go younger.
            let (lo, hi) = match (o.role, o.employer) {
                (Role::HeadCoach, Employer::College(_)) => (36, 52),
                (Role::HeadCoach, Employer::Nfl(_)) => (40, 55),
                (_, Employer::Nfl(_)) => (34, 50),
                (Role::PositionCoach(_), _) => (25, 36),
                _ => (28, 40),
            };
            let age = w.rng.int(lo, hi) as u32;
            // The same committee bias decides which long-time assistant gets a head job.
            let pool = if let Employer::HighSchool(h) = o.employer {
                CoachPool::HighSchool(w.high_schools[h].state)
            } else if o.role == Role::HeadCoach
                && w.rng.chance(1.0 - (-hiring_bias(Ethnicity::Black, year, needs_prestige) / 3.0).same_exp())
            {
                CoachPool::CollegeHead1990
            } else {
                CoachPool::Entering
            };
            // A former player in coaching of the world's own (C11), the
            // hiring head coach's own first; the committee's biased draw
            // keeps its made-up pool, as calibrated (`hiring_bias`).
            let c = if pool == CoachPool::CollegeHead1990 {
                new_coach(w, tier, age, pool)
            } else {
                let group = match o.role {
                    Role::PositionCoach(g) => Some(g),
                    _ => None,
                };
                let want = Want { state: employer_state(w, o.employer), hc: hiring_hc, group, ..Want::default() };
                new_coach_for(w, tier, age, pool, want)
            };
            // A few points below the level's coaches as it sees them.
            let drop = (if matches!(o.role, Role::PositionCoach(_)) { 3.0 } else { 2.0 }) * seen_at(tier).shows;
            w.coaches[c].reputation = clamp(w.coaches[c].reputation - drop, 1.0, 20.0);
            c
        }
    };
    moved.insert(c);
    let from_job = w.coaches[c].history.last().map(|s| (s.employer, s.role));
    let price = price.unwrap_or_else(|| pay::offer(w, c, o.employer, o.role, 19));
    hire(w, c, o.employer, o.role);
    // He signs for the price the search paid (realism audit item 6).
    if !matches!(o.employer, Employer::HighSchool(_) | Employer::Other(_)) {
        pay::set(w, c, price);
        deals::offset_told(w, c);
    }
    // The NFL position coaches the search called and passed over stay in
    // their jobs, which the world doesn't keep (minor bug 244).
    if matches!(o.employer, Employer::Nfl(_)) && o.role != Role::HeadCoach {
        for k in fresh..w.coaches.len() {
            let co = &mut w.coaches[k];
            if k != c && co.job.is_none() && co.history.is_empty() && co.junior.is_none() {
                co.retired = true;
            }
        }
    }
    // A college head coach who moved to another college head job: the
    // players he is close to may follow him (minor bug 86).
    if let (
        Some(Job { employer: Employer::College(a), role: Role::HeadCoach, .. }),
        Employer::College(b),
        Role::HeadCoach,
    ) = (left, o.employer, o.role)
        && a != b
        && !market::is_you(w, c)
    {
        super::recruiting::follow_coach(w, a, b, c);
    }
    // An assistant who moved to another college: the players close to him
    // may follow too (coach and player bonds).
    if let (Some(Job { employer: Employer::College(a), role: from_role, .. }), Employer::College(b)) =
        (left, o.employer)
        && a != b
        && from_role != Role::HeadCoach
        && !market::is_you(w, c)
    {
        super::recruiting::follow_assistant(w, a, b, c);
    }
    // Where he came from, and why he came (11.13).
    let from = from_job.map_or("a new coach".to_string(), |(e, _)| match e {
        e if e == o.employer => "promoted from his own staff".to_string(),
        Employer::College(q) => format!("from {}", w.programs[q].name(w.options.names)),
        Employer::HighSchool(h) => format!("from {} High School football", w.high_schools[h].name),
        Employer::Nfl(u) => format!("from the {}", w.nfl[u].name),
        Employer::Other(u) => format!("from the {}", super::pro::other::name(u, year)),
    });
    let from = if why.is_empty() { from } else { format!("{from}: {why}") };
    if w.logging() {
        w.log_why(super::wlog::Why::Search {
            employer: o.employer,
            role: o.role,
            prestige: o.prestige,
            read_sd,
            called: scored.iter().take(20).copied().collect(),
            hired: Some(c),
            why: from.clone(),
        });
    }
    if w.recording
        && let Employer::Nfl(t) = o.employer
        && o.role == Role::HeadCoach
    {
        let text = format!("The {} hire {} as head coach ({from}).", w.nfl[t].name, w.coaches[c].name);
        let item = story(w, NewsKind::CoachHired, None, Some(t), &[c], text);
        w.news.push(item);
    }
    if w.recording
        && let Employer::College(p) = o.employer
        && (o.role == Role::HeadCoach || matches!(from_job, Some((Employer::HighSchool(_), _))))
    {
        let name = w.programs[p].name(w.options.names).to_string();
        let coach = &w.coaches[c];
        if o.role == Role::HeadCoach {
            let line = format!("Hired head coach {} ({from}).", coach.name);
            w.programs[p].story.push((year, line));
        }
        let coach = &w.coaches[c];
        let text = if o.role == Role::HeadCoach {
            format!("{name} hires {} ({from}).", coach.name)
        } else {
            format!("{name} hires {} as {} ({from}).", coach.name, o.role.name())
        };
        let item = story(w, NewsKind::CoachHired, Some(p), None, &[c], text);
        w.news.push(item);
    }
    // A new head coach usually brings his own coordinators and many of his
    // own position coaches; one promoted from the staff keeps more of it.
    if o.role == Role::HeadCoach
        && let Employer::College(p) = o.employer
    {
        let promoted = from_job.is_some_and(|(e, _)| e == o.employer);
        // His staff from the head job he left comes along (minor bug 252):
        // of 20 staffs whose head coach left for a Power 5 job since 2010,
        // five assistants followed him on average, the next head coach kept
        // two and two were left out (Winston-Salem Journal via
        // FootballScoop). Each of his men in a role there follows him into
        // it, the man in it here making way; a step down in program draws
        // fewer (proposed, not confirmed: 55% and 35%).
        let followed = bring_his_staff(w, c, p, moved, queue);
        // He keeps a man only when he rates him above the best man he could
        // bring (program fortunes item 5, Cain 2026-11-24). Before, 40% of
        // coordinators and 50% of position coaches stayed whoever they
        // were, so a staff the program paid for outlasted every head coach.
        // He sees each holdover work in person, so his read is close (his
        // eye for players and his own feel for a game); the man he could
        // bring is the best one a program like this can draw: the top of
        // the men in that seat at his level's programs no bigger than this
        // one (proposed, not confirmed: the 85th percentile, his read's
        // spread 1 to 3.5 points). A head coach promoted from the staff
        // values that the man already knows his players and his system
        // (proposed, not confirmed: 1.5 points).
        let eye = 0.5 * w.coaches[c].evaluation() + 0.5 * w.coaches[c].calling();
        let sd = if promoted { 1.0 } else { clamp(2.25 - 0.125 * (eye - 10.0), 1.0, 3.5) };
        let known = if promoted { KEEP_KNOWN } else { 0.0 };
        for role in college_roles().skip(1) {
            if followed.contains(&role) {
                continue;
            }
            let Some(a) = slot(&w.programs[p], role) else { continue };
            if a == c {
                continue;
            }
            let keep = if Some(a) == me {
                // You: kept as before, more when he coached you or worked with you.
                let base: f64 = match (promoted, role) {
                    (true, _) => 0.75,
                    (false, Role::PositionCoach(_)) => 0.5,
                    _ => 0.4,
                };
                let chance = base.max(market::known_by(w, c).map_or(0.0, |k| 0.45 + 0.5 * k));
                w.rng.chance(chance)
            } else {
                let read = staff_worth(&w.coaches[a], role)
                    + known
                    + super::option_staff::keeps(w, c, a, role)
                    + w.rng.normal(0.0, sd);
                read > could_bring(w, p, role)
            };
            if !keep && !market::spared(w, a, "let go by the new staff") {
                leave(w, a, "let go by the new staff");
                let prestige = employer_prestige(w, o.employer);
                queue.push(Opening { employer: o.employer, role, prestige });
            }
        }
    }
    // A new NFL head coach usually brings his own coordinators too.
    if o.role == Role::HeadCoach
        && let Employer::Nfl(t) = o.employer
    {
        let keep = if from_job.is_some_and(|(e, _)| e == o.employer) { NFL_KEEP_PROMOTED } else { NFL_KEEP };
        nfl_staff_review(w, t, keep, queue);
    }
    // The seats that opened while the head job was empty are his now.
    if o.role == Role::HeadCoach {
        open_his_seats(w, o.employer, queue);
    }
}

/// How often a new NFL head coach keeps each coordinator he finds, and one
/// promoted from among them his fellow coordinator (proposed, not confirmed).
const NFL_KEEP: f64 = 0.3;
const NFL_KEEP_PROMOTED: f64 = 0.6;

/// A new NFL head coach's coordinators: the men in the seats when he
/// arrives, each kept with chance `keep`. They stay under contract until
/// then, so the club's search can hire one of them.
fn nfl_staff_review(w: &mut World, t: usize, keep: f64, queue: &mut Vec<Opening>) {
    for role in [Role::OffensiveCoordinator, Role::DefensiveCoordinator] {
        if let Some(a) = nfl_slot(&w.nfl[t], role)
            && !w.rng.chance(keep)
            && !market::spared(w, a, "let go by the new staff")
        {
            leave(w, a, "let go by the new staff");
            queue.push(Opening { employer: Employer::Nfl(t), role, prestige: 1.0 });
        }
    }
}

/// What a promoted head coach adds to his read of a holdover who already
/// knows his players and system (program fortunes item 5; proposed, not
/// confirmed).
const KEEP_KNOWN: f64 = 1.5;

/// Where in the men a program like this can draw the best one a new head
/// coach could bring sits (program fortunes item 5; proposed, not confirmed).
const BRING_SHARE: f64 = 0.85;

/// What a man is worth to a head coach in a seat, 1-20 (program fortunes
/// item 5): a coordinator his side's teaching and scheme with his play
/// calling, a position coach his teaching of the room with his recruiting
/// (proposed, not confirmed: 60/40 and 75/25).
pub(crate) fn staff_worth(c: &Coach, role: Role) -> f64 {
    let a = c.measured();
    match role {
        Role::OffensiveCoordinator => 0.6 * side_quality(c, true) + 0.4 * c.calling(),
        Role::DefensiveCoordinator => 0.6 * side_quality(c, false) + 0.4 * c.calling(),
        Role::PositionCoach(g) => 0.75 * c.teaching(g) + 0.25 * a.recruiting,
        Role::HeadCoach => a.head_coach_value(),
    }
}

/// The best man a new head coach at `p` could bring to a seat (program
/// fortunes item 5): the `BRING_SHARE` point of the men in that seat at his
/// division's other programs no bigger than this one, for whom the job is a
/// step up or sideways. The smallest programs draw little better than they
/// have.
fn could_bring(w: &World, p: usize, role: Role) -> f64 {
    let div = w.programs[p].division;
    let here = w.programs[p].prestige + 0.02;
    let mut worth: Vec<f64> = w
        .programs
        .iter()
        .enumerate()
        .filter(|&(q, prog)| q != p && prog.division == div && prog.prestige <= here)
        .filter_map(|(_, prog)| slot(prog, role))
        .map(|a| staff_worth(&w.coaches[a], role))
        .collect();
    if worth.is_empty() {
        return 0.0;
    }
    let k = ((worth.len() - 1) as f64 * BRING_SHARE).round() as usize;
    let (_, v, _) = worth.select_nth_unstable_by(k, |a, b| a.same_cmp(b));
    *v
}

/// A high school's principal and boosters judge the coach's season against
/// the school's bar (lane PB2, `staff/review.rs`), with a state title never
/// read as a failure.
fn hs_review(w: &mut World, c: usize, s: usize, tenure: i32, openings: &mut Vec<Opening>) {
    // Your own school decides on the people you answer to: the principal's
    // and the athletic director's trust, built through the year.
    if market::is_you(w, c) {
        if school::verdict(w, tenure) && !market::spared(w, c, "stipend not renewed") {
            leave(w, c, "stipend not renewed");
            w.coaches[c].recent.clear();
            market::kept_teaching(w, s);
            let prestige = employer_prestige(w, Employer::HighSchool(s));
            openings.push(Opening { employer: Employer::HighSchool(s), role: Role::HeadCoach, prestige });
        } else {
            // Renewed: the school has backed you, and the fall's talk is over.
            hot_seat::carry(w, c, Employer::HighSchool(s), 0.0, false);
        }
        return;
    }
    // An in-season firing's interim: the principal decides on him from his
    // own games (`interim::hs_call`).
    if interim::hs_call(w, c, s, openings) {
        return;
    }
    // He decides first: a teacher can retire on his pension, move into
    // administration or go back to teaching (`staff/teachers.rs`).
    if let Some(job) = w.coaches[c].job
        && let Some(why) = teachers::leaves(w, c, s, job)
    {
        leave(w, c, why);
        teachers::after(w, c, why);
        let prestige = employer_prestige(w, Employer::HighSchool(s));
        openings.push(Opening { employer: Employer::HighSchool(s), role: Role::HeadCoach, prestige });
        return;
    }
    // The season against the school's bar (lane PB2, `staff/review.rs`),
    // with the stories around him in season shares.
    let Some(job) = w.coaches[c].job else { return };
    let push = super::storylines::effects::review_push(w, c);
    let judged = review::hs(w, c, s, job, push);
    let mut p = judged.chance(review::HS_SHIFT).min(0.85);
    // A state title is the season a school hopes for: whatever the
    // expectation, the principal doesn't read it as a failure (minor bug 129).
    if w.high_schools[s].seasons.last().is_some_and(|x| x.state_title && x.coach == Some(c)) {
        p = 0.0;
    }
    // What the state association ruled on him this year (infractions lane
    // IF7): a title doesn't answer for that.
    p = (p + super::infractions::association::cause(w, c)).min(0.85);
    if !w.rng.chance(p) {
        // Kept: after a close call he starts the next season on the hot seat.
        hot_seat::carry(w, c, Employer::HighSchool(s), p, false);
        return;
    }
    leave(w, c, "fired");
    w.coaches[c].recent.clear();
    let prestige = employer_prestige(w, Employer::HighSchool(s));
    openings.push(Opening { employer: Employer::HighSchool(s), role: Role::HeadCoach, prestige });
}

/// How quick an FBS board is to fire, after the season and during it (minor
/// bug 124): set so about 17.6% of FBS programs start a season with a new head
/// coach, as they really did in 2000-2025 (`college_people.json`), and a
/// finished run lasts a median four seasons. Proposed, not confirmed.
const FBS_FIRE: f64 = 0.7;

/// What firing head coach `c` costs program `p` in `year`: his buyout, and
/// the money it would come from (the athletic budget and the boosters'
/// collective). The review reads them (`college_review`), and so does your
/// boss's leverage in a talk (leverage lane LV5).
pub(crate) fn fire_cost(w: &World, p: usize, c: usize, year: i32) -> (f64, f64) {
    let prog = &w.programs[p];
    let buyout = if expired(w, c, year) { 0.0 } else { deals::owed(w, c) };
    let money = super::finance::college::athletic_budget(w, p).unwrap_or_else(|| athletic_budget(prog))
        + prog.collective.boosters();
    (buyout, money)
}

/// Whether a head coach's deal runs out with this season: letting it go is
/// no firing, and nothing is owed.
fn expired(w: &World, c: usize, year: i32) -> bool {
    deals::of(w, c).is_some_and(|k| k.through <= year)
}

/// A buyout against a fifth of the money it comes from: past about 0.2 a
/// school fires less readily (`college_review`).
pub(crate) fn fire_share(buyout: f64, money: f64) -> f64 {
    buyout / (0.2 * money).max(1.0)
}

/// The athletic director's review of his head coach after the regular
/// season (trial 4 topic 4; lane PB2 of `docs/design/program-bar.md`).
/// Proposed, not confirmed, except where a size comes from the real fit:
/// - The season against the program's bar (`staff/review.rs`): the heat his
///   goodwill bank doesn't cover, what he had (his wins over the roster's
///   expectation), his season in the job, his titles here, the big games and
///   his progress in years 1-3, through the AD's own read error (0.02-0.1
///   of a season), on the logistic fit to real FBS athletic directors after
///   the regular season (`data/real-world/coach_heat.json`).
/// - Direction is part of progress: the roster's strength against the one
///   he inherited (4 rating points is a full swing) and his recruiting
///   classes against the three before him (25% better is a full swing).
/// - The AD's hurry (his patience), a new AD who did not hire him, the
///   level (FCS 0.79, smaller colleges 1.15 of the FBS) and the buyout: a
///   school fires less readily when the buyout is a big share of its
///   athletic budget and boosters' money.
/// - Nobody fires a coach whose team still plays for a title.
/// - A coach who stayed (five seasons or more, rarely left a job) and whom
///   his titles and goodwill here kept, after a season under the bar
///   without them, gets a vote of confidence and a prove-it year (note 1):
///   the next review reads the down year's heat on top of the season's
///   (`review::PROVE_IT`, fitted on real FBS coaches kept after a hot
///   season), so a second season under the bar is a real risk, not a
///   sure firing. It comes out of the coaches
///   the fit keeps, so his record here counts once. A coach near the end
///   of his contract after a good year gets a new one.
/// - A deal that runs out is the same call as a firing, read through the
///   same fit with nothing owed (the buyout is 0, so the boss's full
///   chance): the fit's firings include the real deals not renewed
///   (`coach_heat.py` counts them as forced out), and a kept coach is
///   renewed, as real schools extend the coaches they keep rather than
///   carry a lame duck (FBS 2010-2025: one head coach of 188 forced out was
///   a deal not renewed, Doc Holliday at Marshall after the 2020 season).
fn college_review(w: &mut World, c: usize, p: usize, job: Job, openings: &mut Vec<Opening>) {
    // You as the interim head coach of a summer takeover: the athletic
    // director decides on the job from your season (summer start, item 2).
    if interim::review(w, c, p, openings) {
        return;
    }
    let year = w.year;
    let tenure = year - job.since;
    let contending = super::college::title_ahead(w, p);
    let prog = &w.programs[p];
    let division = prog.division;
    let (judgement, ad_since) = prog.ad.as_ref().map_or((10.0, i32::MIN), |a| (a.judgement, a.since));
    let coach = &w.coaches[c];
    let n = coach.recent.len();
    let here = (tenure.max(0) as usize).min(n);
    let last = if here >= 1 { coach.recent[n - 1] } else { 0.0 };
    let before = if here >= 2 { coach.recent[n - 2] } else { 0.0 };
    let mine: Vec<&program::ProgramSeason> = prog.seasons.iter().filter(|s| s.year > job.since).collect();
    let (w2, g2) = mine.iter().rev().take(2).fold((0, 0), |a, s| (a.0 + s.wins, a.1 + s.wins + s.losses));
    let wp2 = if g2 > 0 { w2 as f64 / g2 as f64 } else { 0.5 };
    let wp_last = mine.last().map_or(0.5, |s| s.wins as f64 / (s.wins + s.losses).max(1) as f64);
    let title = mine.last().is_some_and(|s| s.conference_title || s.national_title);
    // Direction: the roster's strength against the one he inherited, and his
    // classes against the three before him.
    let base = prog.seasons.iter().rev().find(|s| s.year <= job.since).map(|s| s.strength);
    let roster_dir = match (base, mine.last()) {
        (Some(b), Some(s)) => clamp((s.strength - b) / 4.0, -1.0, 1.0),
        _ => 0.0,
    };
    let class_dir = super::class_rank::swing(prog, job.since, year).unwrap_or(0.0);
    let direction = 0.5 * roster_dir + 0.5 * class_dir;
    let (buyout, money) = fire_cost(w, p, c, year);
    let expired = expired(w, c, year);
    // The athletic director's own read error, in season shares.
    let sd = clamp(0.06 - 0.003 * (judgement - 10.0), 0.02, 0.1);
    let error = review::ERROR_HEAT * w.rng.normal(0.0, sd);
    // Your own boss's trust in you and last year's goals (section 6) and
    // the stories around him (S4), in season shares. What you said in
    // public is on the bar itself (`bar::lift`).
    let push = super::folk::boss::review_push(w, c) + super::storylines::effects::review_push(w, c);
    // The season against the program's bar (lane PB2): the heat his
    // goodwill bank doesn't cover, what he had, his season in the job, his
    // titles here, the big games and his progress, read as the real
    // athletic directors did (`staff/review.rs`).
    let mut judged = review::college(w, c, p, job, push, error, direction);
    // His prove-it year (note 1): the season he was backed after weighs on
    // this one's read (`review::PROVE_IT`), through the same fit.
    let proving_now = w.coaches[c].prove_it == Some(year - 1);
    if proving_now {
        let before = w.bars.college.get(p).and_then(|b| b.heat_of(c, year - 1)).unwrap_or(0.0);
        judged.pressed = 1.0 - (-before.max(0.0) / review::HEAT_SCALE).same_exp();
    }
    let read = judged.read;
    let bar = judged.bar.unwrap_or(0.0);
    let mut boss = review::level_share(division) * hot_seat::ad_hurry(w, p);
    if ad_since > job.since && year - ad_since <= 3 {
        boss *= review::NEW_AD;
    }
    boss *= clamp(1.2 - fire_share(buyout, money), 0.15, 1.0);
    let chance = |r: &review::Read| if contending { 0.0 } else { (r.chance(0.0) * boss).min(0.85) };
    let p_fire = chance(&judged);
    // The same season with nothing built here (no titles, an empty bank):
    // the share between the two is the coaches his record with this
    // program kept (the vote of confidence below).
    let bare = judged.without_goodwill();
    let p_bare = chance(&bare).max(p_fire);
    // A "prove it" year ends at this review either way: the fit reads it
    // with the down year's pressure on it, so a season under the bar is a
    // real risk (real FBS: about one in four of the coaches kept after a
    // hot season went after a second one) and one at or over it all but
    // clears him. The bar, not the record alone: 7-5 can cost him where
    // the bar is a playoff and save him where it is a bowl now and then.
    let mut fire = false;
    let mut why = "fired";
    // An outside review of how he treats his players (coach voice, AI
    // coaches on the same rules): a pattern ends it for cause.
    if super::folk::persona::manner::for_cause(w, c, p) {
        fire = true;
        why = "fired for cause";
    }
    w.coaches[c].prove_it = None;
    if !fire {
        // One draw: under the fit's chance he is fired. Between it and the
        // chance he would have had with nothing built here, it was his
        // titles and goodwill with this program that kept him, so a coach
        // who stayed gets an extension and a vote of confidence with a
        // prove-it year (note 1). The vote comes out of the coaches the fit
        // keeps, never out of those it fires, so his record here counts
        // once; and only after a season under the bar without that record.
        let roll = w.rng.next();
        if roll < p_fire {
            fire = true;
            if proving_now {
                why = "fired after his prove-it year";
            } else if expired {
                // His deal ran out: the school's call not to renew it is the
                // same call as a firing, with nothing owed.
                why = "not retained when his contract ran out";
            }
        } else if roll < p_bare && bare.read >= review::UNDER_READ && stayed(w, c, tenure) {
            w.coaches[c].prove_it = Some(year);
            let name = w.programs[p].name(w.options.names).to_string();
            let coach_name = w.coaches[c].name.clone();
            college_news(
                w,
                p,
                &[c],
                NewsKind::CoachExtended,
                format!(
                    "{name} backs head coach {coach_name} with a vote of confidence after a down year: next season is his to turn it around."
                ),
            );
        }
    }
    if w.logging() {
        let outcome = match () {
            _ if fire => why,
            _ if w.coaches[c].prove_it == Some(year) => "extended with a prove-it year",
            _ => "kept",
        };
        w.log_why(super::wlog::Why::Review {
            coach: c,
            program: p,
            tenure,
            last,
            before,
            win_pct_two: wp2,
            win_pct_last: wp_last,
            title,
            roster_direction: roster_dir,
            class_direction: class_dir,
            buyout,
            money,
            expired,
            contending,
            read,
            bar,
            mark: judged.mark,
            bank: judged.bank,
            heat: judged.heat,
            fire_chance: p_fire,
            outcome,
        });
    }
    // The no-fire override keeps you: an expired deal then renews below.
    if fire && market::spared(w, c, why) {
        fire = false;
    }
    // Kept: on a prove-it year, or after a close call, he starts the next
    // season on the hot seat; otherwise the athletic director has backed
    // him (`hot_seat::carry`).
    if !fire {
        let proving = w.coaches[c].prove_it == Some(year);
        hot_seat::carry(w, c, job.employer, if proving { 1.0 } else { p_fire }, proving);
    }
    if fire {
        leave(w, c, why);
        w.coaches[c].recent.clear();
        let prestige = employer_prestige(w, job.employer);
        openings.push(Opening { employer: job.employer, role: Role::HeadCoach, prestige });
        let name = w.programs[p].name(w.options.names).to_string();
        let coach_name = w.coaches[c].name.clone();
        let seasons = news::count(tenure as u64, "season");
        let text = match why {
            "fired" if buyout >= 1.0e6 => format!(
                "{name} fires head coach {coach_name} after {seasons}; the buyout is about {}.",
                crate::numbers::money_said(buyout)
            ),
            "fired" => format!("{name} fires head coach {coach_name} after {seasons}."),
            "not retained when his contract ran out" => {
                format!("{name} lets head coach {coach_name}'s contract run out after {seasons}.")
            }
            "fired for cause" => format!(
                "{name} fires head coach {coach_name} for cause after an outside review of how his program treats its players."
            ),
            _ => format!(
                "{name} fires head coach {coach_name} after {} prove-it season ({seasons} in all).",
                crate::world::pronoun::coach(w, c).his()
            ),
        };
        college_news(w, p, &[c], NewsKind::CoachFired, text);
        super::recruiting::decommit_after_firing(w, p);
        return;
    }
    // He keeps his job and reshapes his staff (minor bug 263).
    // Not while his team still plays for a title, and not after a season
    // the program didn't play (a build year or a dark span).
    if matches!(division, Division::FBS | Division::FCS)
        && tenure >= 1
        && !contending
        && w.programs[p].fields_games(year)
        && !market::is_you(w, c)
    {
        staff_review(w, p, c, read, openings);
    }
    // A new contract: after a good year with two seasons or fewer left, or
    // when it runs out; and a hot name the market prices well over his pay
    // is extended early, before someone comes calling (realism audit item
    // 6: Smart's 2022 and 2024 deals). The new pay is his market read, at
    // least 5% more, never past what the school can pay.
    //
    // His standing decides the deal: after a season under the program's
    // bar (the read past what his goodwill here covered) a school extends
    // only a deal that runs out, by a year or two at the same pay so he
    // isn't a lame duck, and holds back the early extension a good record
    // would have brought (`kept_term`).
    let Some(k) = w.coaches[c].contract else { return };
    // A good year is one over the program's bar (lane PB3): nine wins earn a
    // new deal where a bowl is a good year and not where the playoff is the
    // bar. A breakthrough earns it whatever is left on the old one.
    let over = judged.over();
    let good = over.map_or(last > 0.03 || wp_last >= 0.6, |x| x >= pay::REWARD_OVER) || title;
    let leap = over.is_some_and(|x| x >= pay::BREAKTHROUGH);
    let under = read >= review::UNDER_READ;
    let early = good && !under && (k.through - year <= 2 || leap || pay::underpaid(w, c, k.salary));
    if early || expired {
        let full = contract_years(w, p);
        let through = if under { year + kept_term(read, full) } else { (year + full).max(k.through) };
        let salary = if good && !under { pay::renewed(w, c, k.salary, 1.05) } else { k.salary };
        let raise = salary / k.salary.max(1.0);
        let new = super::coach::Contract { through, salary, ..k };
        // Yours lies on a table first: you sign it or talk about it.
        if your_deal::home::offered(w, c, your_deal::why_kept(expired), new) {
            return;
        }
        w.coaches[c].contract = Some(new);
        super::folk::boss_moments::deal_moved(w, c, k);
        if division == Division::FBS && raise > 1.0 {
            extended_news(w, c, through);
        }
    }
}

/// An FBS head coach's new deal is a story.
pub(crate) fn extended_news(w: &mut World, c: usize, through: i32) {
    let Some(job) = w.coaches[c].job.filter(|j| j.role == Role::HeadCoach) else { return };
    let Employer::College(p) = job.employer else { return };
    if w.programs[p].division != Division::FBS {
        return;
    }
    let name = w.programs[p].name(w.options.names).to_string();
    let coach_name = w.coaches[c].name.clone();
    college_news(
        w,
        p,
        &[c],
        NewsKind::CoachExtended,
        format!("{name} extends head coach {coach_name}'s contract through the {through} season."),
    );
}

/// A kept head coach's look at his staff after the season (minor bug 263).
/// Each coordinator is judged on his own side of the ball and each position
/// coach on his own room (lane PB5, `staff::side_read`): his read against
/// what his men should do over his last two seasons in the seat (a side's
/// play against its men; a room's growth against the men its age, with its
/// side's play), seen through the head coach's eye, the head coach's heat on
/// the program's bar falling on the weaker ones, his hot seat, and who the
/// man is to him. No flat chance, and no hidden rating read: what the head
/// coach sees is the stats, the tape and his men's growth. A man in his
/// first season stays.
fn staff_review(w: &mut World, p: usize, head: usize, heat: f64, openings: &mut Vec<Opening>) {
    let year = w.year;
    let hot = hot_seat::on(w, head);
    let staff: Vec<(Role, usize)> =
        college_roles().skip(1).filter_map(|r| slot(&w.programs[p], r).map(|a| (r, a))).collect();
    if staff.is_empty() {
        return;
    }
    let head_first = w.coaches[head].job.map_or(year, |j| j.first_season());
    let eye = side_read::eye_spread(w.coaches[head].evaluation());
    let loyalty = w.coaches[head].personality.loyalty;
    // Every man is weighed; when more are marked than he lets go in a year,
    // the weakest go first.
    let mut marked: Vec<(Role, usize, f64)> = Vec::new();
    for (role, a) in staff {
        let Some(job) = w.coaches[a].job else { continue };
        if year - job.since < 1 {
            continue;
        }
        // Your August verdict at the assistant seat (Ground lane G10).
        let desk = super::ground::staff::desk::review_factor(w, a);
        let first = job.first_season();
        let his = w.programs[p].seasons.iter().filter(|x| x.year >= first && x.year <= year);
        let (reads, cut): (Vec<f64>, _) = match role {
            Role::PositionCoach(g) => (his.filter_map(|x| side_read::room_read(x, g)).collect(), side_read::ROOM),
            _ => {
                let side = side_read::side_of(role).unwrap_or(0);
                (his.filter_map(|x| x.sides.map(|v| f64::from(v[side]))).collect(), side_read::COORDINATOR)
            }
        };
        let seen = side_read::two_seasons(&reads).map(|r| r + w.rng.normal(0.0, eye));
        let ties =
            side_read::Ties { holdover: first < head_first, his_tree: w.coaches[a].mentor == Some(head), loyalty };
        let chance = side_read::let_go_at(&cut, seen, heat, hot, ties) * desk;
        if w.rng.chance(clamp(chance, 0.0, 0.6)) {
            marked.push((role, a, -seen.unwrap_or(0.0)));
        }
    }
    // However many are marked go (realism audit item 12, Cain 2026-11-15:
    // the old cap of four a year is gone), the weakest first.
    marked.sort_by(|x, y| y.2.same_cmp(&x.2));
    for (role, a, _) in marked {
        if market::spared(w, a, "let go by the head coach") {
            continue;
        }
        leave(w, a, "let go by the head coach");
        let prestige = employer_prestige(w, Employer::College(p));
        openings.push(Opening { employer: Employer::College(p), role, prestige });
    }
}

/// In-season firings (part B 38): on the Sundays from late September to
/// mid-November an athletic director (every level since realism audit item
/// 8, the FBS most) can fire a coach in at least his
/// second season whose team has collapsed (five or more games, 30% or
/// worse, well under the roster) after a bad year before or a prove-it
/// extension. Proposed, not confirmed: a quarter chance each Sunday, half
/// in his second season, more at a big program, less with a big buyout,
/// and 0.4 before 2010 (in-season firings grew common in the 2010s), all
/// times `FBS_FIRE`.
pub(crate) fn in_season_firings(w: &mut World) {
    if !w.recording {
        return;
    }
    // The athletic directors' reads first: a seat that goes hot today is a
    // week from a firing.
    hot_seat::college_week(w);
    let Some(cs) = w.college.as_ref() else { return };
    if !cs.started || cs.finished {
        return;
    }
    let year = w.year;
    let era = if year < 2010 { 0.4 } else { 1.0 };
    let mut fired = Vec::new();
    for p in 0..w.programs.len() {
        let prog = &w.programs[p];
        // A suspended man's program has its head coach: he can be let go.
        if super::infractions::suspension::interim_hire(w, p).is_some() {
            continue;
        }
        // Every level fires in season now (realism audit item 8), the
        // smaller ones far less: less money riding on the season, and a
        // buyout no smaller for it.
        let level = FBS_FIRE * review::in_season_share(prog.division);
        let Some(c) = prog.head_coach else { continue };
        let Some(job) = w.coaches[c].job else { continue };
        let tenure = year - job.since;
        // The games he led: a stand-in's aren't his to answer for (`led`).
        let t = super::led::own(w, Employer::College(p), c);
        let games = f64::from(t.games());
        if tenure < 2 || t.games() < 5 || t.won() / games > 0.3 || t.surplus() / games > -0.15 {
            continue;
        }
        // Only from a seat public a week or more (`hot_seat::ripe`).
        if !hot_seat::ripe(w, c) {
            continue;
        }
        let (buyout, money) = fire_cost(w, p, c, year);
        let afford = clamp(1.2 - fire_share(buyout, money), 0.15, 1.0);
        let chance = level * 0.35 * afford * era * (0.6 + 0.8 * prog.prestige) * if tenure == 2 { 0.5 } else { 1.0 };
        fired.push((p, c, chance));
    }
    let mut gone = Vec::new();
    for (p, c, chance) in fired {
        if w.rng.chance(chance) && !market::spared(w, c, "fired during the season") {
            fire_in_season(w, p, c);
            gone.push(p);
        }
    }
    // Then the assistants: a head coach whose season is going wrong fires a
    // coordinator or a position coach (realism audit item 8).
    midseason::college_assistants(w, &gone);
}

/// A college head coach's chance of leaving between spring ball and the
/// season (summer start question 12): real FBS loses about one a year in
/// that stretch (Petrino 2012, Briles 2016, Stoops and Freeze 2017,
/// Fitzgerald 2023 among them), one program in about 130. The same rate at
/// every level (proposed, not confirmed).
pub(crate) const SUMMER_EXIT: f64 = 1.0 / 130.0;

/// Summer exits (summer start, lane SS2): each day from the spring game to
/// a week before fall camp, the head coaches whose keyed day it is may
/// leave, mostly fired for cause after a scandal, else a resignation, a
/// retirement, his health or his family (`summer_why`). The athletic
/// director names the staff's best coordinator the interim head coach for
/// the season, and the search waits for the regular season's end, as real
/// summer exits went (Fickell, Withers, Cubit, Luke, Braun). A man whose
/// makeup is a poor sport is likelier to go for cause.
pub(crate) fn summer_exits(w: &mut World) {
    if !w.recording {
        return;
    }
    let y = &w.dates;
    let (first, last) = (y.spring_game.add(1), y.fall_camp.add(-6));
    let d = w.today;
    if d < first || d > last {
        return;
    }
    let span = first.days_to(last) + 1;
    let seed = w.options.seed as u64 ^ 0x5E3E_0000_0000 ^ ((w.year as u64) << 20);
    let mut gone = Vec::new();
    for p in 0..w.programs.len() {
        let Some(c) = w.programs[p].head_coach else { continue };
        if !w.programs[p].plays(w.year) || market::is_you(w, c) || w.programs[p].sideline.is_some() {
            continue;
        }
        let day = (super::season::key_uniform(seed ^ 1, p as u64) * span as f64) as i32;
        if first.add(day) != d {
            continue;
        }
        let chance = SUMMER_EXIT * (0.45 + 0.55 * cause_lean(w, c));
        if super::season::key_uniform(seed ^ 2, ((p as u64) << 24) ^ c as u64) < chance {
            gone.push((p, c));
        }
    }
    for (p, c) in gone {
        let why = summer_why(w, c);
        if !market::spared(w, c, why) {
            summer_exit(w, p, c, why);
        }
    }
}

/// One summer exit: head coach `c` of program `p` leaves for `why`, the
/// staff's best coordinator takes the season as the interim, and the head
/// search waits for the regular season's end (`summer_exits`).
pub(crate) fn summer_exit(w: &mut World, p: usize, c: usize, why: &'static str) {
    let interim = interim(w, p);
    summer_leave(w, p, c, why, interim);
    w.programs[p].sideline = interim;
    w.programs[p].summer_interim = interim;
    let prestige = employer_prestige(w, Employer::College(p));
    let opening = Opening { employer: Employer::College(p), role: Role::HeadCoach, prestige };
    match interim {
        Some(_)
            if !w
                .searches
                .iter()
                .any(|s| s.opening.employer == opening.employer && s.opening.role == Role::HeadCoach) =>
        {
            let decide_on = w.dates.fbs_regular_end.add(w.rng.int(1, 12));
            w.searches.push(Search { opening, decide_on });
        }
        Some(_) => {}
        None => schedule_search(w, opening),
    }
    // In the windows era the change opens his players' window at once
    // (the rule of the day: 30 days from the change); from the 2026
    // cycle they wait for the hire, and a hire after 30 June opens none.
    if let Some(days) = hire_window_days(w)
        && let Some(k) = w.late_windows.iter().position(|x| x.0 == p && x.1.is_none())
        && w.changes.rules(cycle_year(w)).transfer == crate::calendar::rules::TransferRule::Windows
    {
        let open = w.today.add(5);
        w.late_windows[k].1 = Some((open, open.add(days - 1)));
    }
}

/// How much a head coach's makeup leans toward an exit for cause, around 1:
/// a poor sport twice the typical man's, a fine one a third of it.
fn cause_lean(w: &World, c: usize) -> f64 {
    clamp(1.0 + 0.15 * (10.0 - w.coaches[c].sportsmanship), 0.35, 2.0)
}

/// Why a head coach leaves in the summer (summer start, lane SS2), from the
/// real mix: most were fired or resigned after a scandal (Tressel, Davis,
/// Petrino, Beckman, Briles, Freeze, Fitzgerald), a few retired (Stoops) or
/// stepped away for their health or family; an older man retires more
/// often, a poor sport goes for cause more often (proposed, not confirmed).
pub(crate) fn summer_why(w: &World, c: usize) -> &'static str {
    let co = &w.coaches[c];
    let lean = cause_lean(w, c);
    let old = if co.age >= 63 { 3.0 } else { 1.0 };
    let mix = [
        (SUMMER_FOR_CAUSE, 0.5 * lean),
        (SUMMER_RESIGNED, 0.22 * lean),
        (SUMMER_RETIRED, 0.1 * old),
        (SUMMER_HEALTH, 0.1 * if co.age >= 55 { 1.5 } else { 1.0 }),
        (SUMMER_FAMILY, 0.08),
    ];
    let total: f64 = mix.iter().map(|x| x.1).sum();
    let seed = w.options.seed as u64 ^ 0x5E3F_0000_0000 ^ ((w.year as u64) << 20);
    let mut r = super::season::key_uniform(seed, c as u64) * total;
    for (why, wt) in mix {
        if r < wt {
            return why;
        }
        r -= wt;
    }
    SUMMER_FAMILY
}

/// The summer exits' reasons, as a stint's end reads.
pub(crate) const SUMMER_FOR_CAUSE: &str = "fired for cause";
pub(crate) const SUMMER_RESIGNED: &str = "resigned";
pub(crate) const SUMMER_RETIRED: &str = "retired";
pub(crate) const SUMMER_HEALTH: &str = super::folk::you::STEPPED_AWAY;
pub(crate) const SUMMER_FAMILY: &str = "stepped away for his family";

/// A summer exit itself: the job ends for its reason (a man fired for cause
/// or who walked away is owed no buyout; a plain firing's lands on the
/// books), the news says why and names the interim, and the commits weigh
/// reopening as after any change.
fn summer_leave(w: &mut World, p: usize, c: usize, why: &'static str, interim: Option<usize>) {
    let tenure = w.year - w.coaches[c].job.map_or(w.year, |j| j.since);
    leave(w, c, why);
    if why.starts_with("fired") {
        w.coaches[c].recent.clear();
    }
    if why == SUMMER_RETIRED && !market::is_you(w, c) {
        w.coaches[c].retired = true;
    }
    let name = w.programs[p].name(w.options.names).to_string();
    let coach_name = w.coaches[c].name.clone();
    let seasons = news::count(tenure.max(1) as u64, "season");
    let lead = match why {
        SUMMER_FOR_CAUSE => {
            format!("{name} fires head coach {coach_name} for cause after {seasons}, weeks before fall camp.")
        }
        SUMMER_RESIGNED => format!("{name} head coach {coach_name} resigns after {seasons}, weeks before fall camp."),
        SUMMER_RETIRED => format!("{name} head coach {coach_name} retires after {seasons}, weeks before fall camp."),
        SUMMER_HEALTH => format!("{name} head coach {coach_name} steps away for his health, weeks before fall camp."),
        SUMMER_FAMILY => {
            format!("{name} head coach {coach_name} steps away to be with his family, weeks before fall camp.")
        }
        _ => format!("{name} and head coach {coach_name} part ways after {seasons}."),
    };
    let rest = match interim {
        Some(i) => {
            let role = w.coaches[i].job.map_or("assistant".to_string(), |j| j.role.name().to_string());
            format!(" {} ({role}) is the interim head coach for the season.", w.coaches[i].name)
        }
        None => String::new(),
    };
    let kind = if why.starts_with("fired") { NewsKind::CoachFired } else { NewsKind::CoachLeft };
    let named: Vec<usize> = std::iter::once(c).chain(interim).collect();
    college_news(w, p, &named, kind, format!("{lead}{rest}"));
    if w.recording {
        let line = format!("Head coach {coach_name} {why} in the summer.");
        w.programs[p].story.push((w.year, line));
    }
    super::recruiting::decommit_after_firing(w, p);
}

/// The NFL's firings during the season (realism audit items 7 and 8): the
/// Mondays after week 4 through the next-to-last week (`midseason::nfl_week`).
pub(crate) fn nfl_in_season(w: &mut World) {
    midseason::nfl_week(w);
}

/// High school firings during the season (realism audit item 8): the fall
/// Mondays from the fifth game on (`midseason::hs_week`).
pub(crate) fn hs_in_season(w: &mut World) {
    midseason::hs_week(w);
}

/// A college head coach who goes before the season is judged takes its games
/// so far with him: his standing and his name here, his record as he leaves
/// (`led::leaves`). Returns the season as he leaves it; None with no game
/// played, or once it is judged.
fn settle_games(w: &mut World, p: usize, c: usize) -> Option<super::season::TeamResult> {
    let e = Employer::College(p);
    let cs = w.college.as_ref().filter(|cs| cs.started && !cs.finished)?;
    let t = cs.results.get(p)?.clone();
    let kept = super::led::on_record(w, e, cs.year);
    if t.games() == 0 || cs.credited[p] != (kept.wins, kept.losses) {
        return None;
    }
    let his = super::led::vs_expectation(w, e, cs.year, c, (&t).into());
    let seen = employer_seen(w, e);
    w.coaches[c].season_reputation(his, 0.0, true, seen);
    Some(t)
}

/// The interim of a head coach who left during the season, with the team as
/// he found it: the athletic director decides on him from his own games when
/// the search comes due (`interim::ai_review`).
fn fired_interim(w: &mut World, p: usize, t: &super::season::TeamResult) {
    let season = w.year;
    w.programs[p].fired_interim = w.programs[p].sideline.map(|i| program::FiredInterim {
        coach: i,
        season,
        wins: t.wins,
        losses: t.losses,
        expected: t.expected,
    });
}

pub(crate) fn fire_in_season(w: &mut World, p: usize, c: usize) {
    let year = w.year;
    let own = super::led::own(w, Employer::College(p), c);
    let Some(t) = settle_games(w, p, c) else { return };
    let tenure = year - w.coaches[c].job.map_or(year, |j| j.since);
    let buyout = deals::owed(w, c);
    leave(w, c, "fired during the season");
    w.coaches[c].recent.clear();
    fired_interim(w, p, &t);
    let prestige = employer_prestige(w, Employer::College(p));
    schedule_search(w, Opening { employer: Employer::College(p), role: Role::HeadCoach, prestige });
    let name = w.programs[p].name(w.options.names).to_string();
    let coach_name = w.coaches[c].name.clone();
    let interim = w.programs[p].sideline.map_or("an assistant".to_string(), |i| {
        let role = w.coaches[i].job.map_or("assistant".to_string(), |j| j.role.name().to_string());
        format!("{} ({role})", w.coaches[i].name)
    });
    let money = if buyout >= 1.0e6 {
        format!(" The buyout is about {}.", crate::numbers::money_said(buyout))
    } else {
        String::new()
    };
    let named: Vec<usize> = std::iter::once(c).chain(w.programs[p].sideline).collect();
    college_news(
        w,
        p,
        &named,
        NewsKind::CoachFired,
        format!(
            "{name} fires head coach {coach_name} {} games into {} {} season ({}-{}). {interim} is the interim head coach.{money}",
            t.games(),
            crate::world::pronoun::coach(w, c).his(),
            ordinal(tenure.max(1) as u32),
            own.wins,
            own.losses
        ),
    );
    if w.recording {
        let line = format!("Fired head coach {coach_name} during the season ({}-{}).", own.wins, own.losses);
        w.programs[p].story.push((year, line));
    }
    super::recruiting::decommit_after_firing(w, p);
}

fn ordinal(n: u32) -> String {
    let suffix = match (n % 10, n % 100) {
        (1, x) if x != 11 => "st",
        (2, x) if x != 12 => "nd",
        (3, x) if x != 13 => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// The interim head coach: the staff's best-regarded coordinator, else its
/// best-regarded position coach; never a man out on his doctor's orders
/// (coach life CL7). With games of the season still to play, only a man who
/// coached that season: one hired in December for next season (by the new
/// head coach or the athletic director) never takes the bowl, so a staff
/// with nobody left from its season has no interim and its head coach
/// coaches the games left.
pub(crate) fn interim(w: &World, p: usize) -> Option<usize> {
    let prog = &w.programs[p];
    let season = w.college.as_ref().filter(|cs| cs.started && !cs.finished).map(|cs| cs.year);
    let coached = |c: usize| season.is_none_or(|y| w.coaches[c].job.is_some_and(|j| j.first_season() <= y));
    let best = |list: &mut dyn Iterator<Item = usize>| {
        list.filter(|&c| !super::folk::you::away(w, c) && coached(c))
            .max_by(|&a, &b| w.coaches[a].reputation.same_cmp(&w.coaches[b].reputation))
    };
    best(&mut [prog.oc, prog.dc].into_iter().flatten())
        .or_else(|| best(&mut prog.position_coaches.iter().copied().flatten()))
}

/// A college head coach left after his cycle's coaching-change window
/// opened (five days after the Sunday after rivalry week): his program gets
/// a window of its own, five days after its new hire, in the eras that have
/// these windows (minor bug 88). Your own hire opens yours (takeover T-B).
///
/// From the 2026 cycle (the 2025 season's offseason) there is no window for
/// the cycle's carousel: every head coach change waits for its hire, and
/// the hire's date decides whether it opens one (`hire_window_days`).
fn late_window_due(w: &mut World, p: usize) {
    use crate::calendar::rules::TransferRule;
    let cy = cycle_year(w);
    let due = match w.changes.rules(cy).transfer {
        TransferRule::Windows => {
            let dates =
                if w.dates.season == cy { Some(&w.dates) } else { w.prev_dates.as_ref().filter(|y| y.season == cy) };
            dates.is_some_and(|y| w.today > y.fbs_regular_end.add(6))
        }
        TransferRule::January => true,
        _ => false,
    };
    if due && !w.late_windows.iter().any(|x| x.0 == p) {
        w.late_windows.push((p, None));
    }
}

/// The days of the coaching-change window a head coach hired today opens
/// for his players, by the rule in force on the hire's day (summer start
/// gap 2 and question 13): 30 in the windows era (seasons 2022-2024, so a
/// hire in July 2025 still falls under it); from the 2026 cycle 15, and
/// only for a hire made between 2 January and 30 June (the NCAA's guidance
/// of October 2025: a hire on 25 November waits for the January window);
/// none before the windows.
pub(crate) fn hire_window_days(w: &World) -> Option<i32> {
    use crate::calendar::rules::TransferRule;
    match w.changes.rules(cycle_year(w)).transfer {
        TransferRule::Windows => Some(30),
        TransferRule::January => {
            let (d, y) = (w.today, w.today.year());
            use crate::calendar::Date;
            (d >= Date::ymd(y, 1, 2) && d <= Date::ymd(y, 6, 30)).then_some(15)
        }
        TransferRule::Permission | TransferRule::OpenPortal => None,
    }
}

/// The carousel cycle a college job change belongs to: a search that runs
/// past the Super Bowl into February still counts as last season's (tenure
/// counts seasons coached).
pub(crate) fn cycle_year(w: &World) -> i32 {
    if w.today < w.dates.fall_camp { w.year - 1 } else { w.year }
}

/// The season a job starts or ends on (minor bug 128): the carousel's
/// cycle, so a man who moves between the Super Bowl and fall camp closes
/// his old job with the season he last coached, the same year his new job
/// begins (`to` of the old equals `since` of the new), whatever the level.
/// The other leagues play on their own calendars: their label is the last
/// of the league's seasons to kick off by today, so a coach whose spring team
/// folds at the next camp closes with the season he coached, and a man hired
/// at that camp starts from it (minor bug 172: the calendar year gave such a
/// coach two seasons' overlap with his next job, 2013-2015 and 2014-2017).
fn season_label(w: &World, e: Employer) -> i32 {
    match e {
        Employer::Other(f) => {
            let y = w.today.year();
            let k = super::pro::other::league_of(f);
            match super::pro::other::format(k, y) {
                Some(x) if w.today >= x.start => y,
                Some(_) => y - 1,
                None if super::pro::other::format(k, y - 1).is_some() => y - 1,
                None => w.year,
            }
        }
        _ => cycle_year(w),
    }
}

/// The first season a man hired today coaches (minor bug 33): the label's
/// next season for an offseason hire, the label's own for one who joins
/// while the season is under way (fall camp to the end of the regular
/// season; for the other leagues, from kickoff to the end of their weeks).
fn first_season(w: &World, e: Employer, since: i32) -> i32 {
    let d = w.today;
    let during = match e {
        Employer::Other(f) => {
            let k = super::pro::other::league_of(f);
            super::pro::other::format(k, since).is_some_and(|x| d >= x.start && d <= x.start.add(7 * x.games as i32))
        }
        Employer::Nfl(_) => w.dates.season == since && d >= w.dates.fall_camp && d < w.dates.black_monday,
        _ => w.dates.season == since && d >= w.dates.fall_camp && d <= w.dates.fbs_regular_end,
    };
    if during { since } else { since + 1 }
}

/// The first season a man hired by `e` today would coach there.
pub(crate) fn first_season_at(w: &World, e: Employer) -> i32 {
    first_season(w, e, season_label(w, e))
}

/// The seasons a kept college head coach's new deal runs after a season
/// under the program's bar, from the read past his goodwill here: the
/// coming season and one more, or two more when the read sits low on the
/// fit's bend (under 0.5, a read of about 0.28 or less; proposed, not
/// confirmed), never past the program's usual term. Real schools add a
/// year or two to a coach they keep through a down year rather than carry
/// a lame duck or hand him a full new deal: Arizona gave Mike Stoops two
/// more years after a 6-16 start (2005-06), Stony Brook extended Chuck
/// Priore at the end of his last contract year, the program's worst season
/// (2022); and the customary one-year extension is withheld after a down
/// year with the pay kept (Wisconsin, Luke Fickell after 4-8 in 2025).
pub(crate) fn kept_term(read: f64, full: i32) -> i32 {
    let hot = 1.0 - (-read.max(0.0) / review::HEAT_SCALE).same_exp();
    let added = if hot < KEPT_HOT { 2 } else { 1 };
    (1 + added).min(full.max(1))
}

/// Where a kept coach's read past his goodwill turns his new deal from two
/// added seasons to one, on the fit's bend (proposed, not confirmed).
const KEPT_HOT: f64 = 0.5;

/// A head coach's contract length in seasons (proposed, not confirmed, from
/// real contracts): six at the biggest FBS programs, five at most of the
/// rest, four at the smallest and at FCS, three in Division II, two at a
/// junior college.
fn contract_years(w: &World, p: usize) -> i32 {
    let prog = &w.programs[p];
    match prog.division {
        Division::FBS if prog.prestige > 0.6 => 6,
        Division::FBS if prog.prestige > 0.35 => 5,
        Division::FBS | Division::FCS => 4,
        Division::D2 | Division::NAIA | Division::D3 => 3,
        Division::JUCO => 2,
    }
}

/// The share of the unpaid contract owed on a firing (proposed, not
/// confirmed): 70% at the biggest programs, 50% elsewhere in FBS, 30% FCS,
/// 20% Division II, 10% junior colleges; buyouts grew from a fifth of that
/// in 1990 to all of it by 2015.
fn buyout_share(w: &World, p: usize) -> f64 {
    let prog = &w.programs[p];
    let base = match prog.division {
        Division::FBS if prog.prestige > 0.45 => 0.7,
        Division::FBS => 0.5,
        Division::FCS => 0.3,
        Division::D2 | Division::NAIA => 0.2,
        Division::D3 | Division::JUCO => 0.1,
    };
    base * buyout_era(w.year)
}

/// How far coaches' buyouts had grown by a year: a fifth of today's share
/// in 1990, all of it by 2015.
fn buyout_era(year: i32) -> f64 {
    clamp((year - 1990) as f64 / 25.0, 0.2, 1.0)
}

/// A program's athletic budget a year, every sport, as its books spend it
/// (this money year's costs, `finance::college::athletic_budget`). The
/// people screens and the readers below take their money from the books so
/// they agree with the money screens and move with them (realism audit
/// items 9 and 10: the readers used a guess by prestige). Before the books
/// first open (a new world's first staffs) the guess stands in.
pub fn program_budget(w: &World, p: usize) -> f64 {
    super::finance::college::athletic_budget(w, p).unwrap_or_else(|| athletic_budget(&w.programs[p]))
}

/// The same budget in today's dollars, for the readers that weigh it
/// against sizes fitted on today's money (the boss's read of his money,
/// the analysts' count, the NCAA revenue share's pot): a 1995 school
/// reads like a 2025 one that spends as much against its time.
pub fn budget_today(w: &World, p: usize) -> f64 {
    super::finance::college::athletic_budget_today(w, p).unwrap_or_else(|| athletic_budget(&w.programs[p]))
}

/// What a program's department earns a year in today's dollars, off its
/// books (`finance::college::earned`): the pot the revenue share is paid
/// from. Before the books open, the guess stands in at its usual share.
pub fn program_earned(w: &World, p: usize) -> f64 {
    super::finance::college::earned_today(w, p).unwrap_or_else(|| 0.55 * athletic_budget(&w.programs[p]))
}

/// The guess before a program has books (proposed, not confirmed, from the
/// Knight Commission and USA Today finance data): FBS $30-250 million, FCS
/// $8-35 million, Division II $3-10 million, junior colleges $1-3 million,
/// by prestige.
fn athletic_budget(prog: &program::Program) -> f64 {
    let (lo, hi): (f64, f64) = match prog.division {
        Division::FBS => (30.0e6, 250.0e6),
        Division::FCS => (8.0e6, 35.0e6),
        Division::D2 => (3.0e6, 10.0e6),
        Division::NAIA => (2.0e6, 8.0e6),
        Division::D3 => (1.5e6, 6.0e6),
        Division::JUCO => (1.0e6, 3.0e6),
    };
    lo * (hi / lo).same_powf(clamp(prog.prestige, 0.0, 1.0))
}

/// The share of a division's athletic directors who are women: the NCAA's
/// 2023-24 counts (57 in Division I, 74 in Division II, 145 in Division III)
/// over its schools, with the FBS's own 10 of 131 (TIDES, 2022) and the
/// rest of Division I for the FCS; the NAIA and junior colleges as
/// Division II. A decade before, Division I had 58% fewer, so a year before
/// 2024 reads less, back to 60% of today's share in 1995 (proposed, not
/// confirmed).
pub(crate) fn ad_women(division: Division, year: i32) -> f64 {
    let now = match division {
        Division::FBS => 0.08,
        Division::FCS => 0.2,
        Division::D2 | Division::NAIA | Division::JUCO => 0.24,
        Division::D3 => 0.34,
    };
    now * (0.6 + 0.4 * clamp((year - 1995) as f64 / 29.0, 0.0, 1.0))
}

/// A new athletic director (proposed, not confirmed: judgement and patience
/// spread like a coach's traits; about four in five white and one in seven
/// Black, as among Division I ADs in the 2020s). A woman by her division's
/// real share (`ad_women`), drawn on a key of the program and the year so
/// the world's own draws stay as they were.
fn new_ad(w: &mut World, p: usize, since: i32) -> program::AthleticDirector {
    let ethnicity = w.rng.weighted(&[
        (Ethnicity::White, 0.80),
        (Ethnicity::Black, 0.14),
        (Ethnicity::Hispanic, 0.03),
        // The Asian share cut into its groups in place, so the draw for every other group is unchanged.
        (Ethnicity::EastAsian, 0.02 * super::ethnicity::ASIAN_SPLIT[0]),
        (Ethnicity::SoutheastAsian, 0.02 * super::ethnicity::ASIAN_SPLIT[1]),
        (Ethnicity::SouthAsian, 0.02 * super::ethnicity::ASIAN_SPLIT[2]),
        (Ethnicity::Polynesian, 0.01),
    ]);
    let age = w.rng.int(38, 62);
    let name = names::person_name(ethnicity, w.year - age, &mut w.rng);
    let judgement = clamp(w.rng.normal(10.0, 3.5), 1.0, 20.0);
    let patience = clamp(w.rng.normal(10.0, 3.5), 1.0, 20.0);
    let key = (p as u64) << 32 ^ (since as u64) << 8 ^ w.year as u64;
    let seed = w.options.seed as u64 ^ 0xAD_5E00;
    let she = super::season::key_uniform(seed, key) < ad_women(w.programs[p].division, w.year);
    let name = if she {
        let mut r = Rng::new((super::season::key_uniform(seed ^ 1, key) * u32::MAX as f64) as u32);
        super::folk::cast::as_woman(&name, ethnicity, w.year - age, &mut r)
    } else {
        name
    };
    program::AthleticDirector { name, judgement, patience, since, she }
}

fn ensure_ads(w: &mut World) {
    for p in 0..w.programs.len() {
        if w.programs[p].ad.is_none() {
            let since = w.year - w.rng.int(0, 8);
            let ad = new_ad(w, p, since);
            w.programs[p].ad = Some(ad);
        }
    }
}

/// Athletic directors move on too (proposed, not confirmed): 6% a year,
/// up to 18% when the program's prestige slid over four years, 4% more
/// after ten years in the job.
fn ad_turnover(w: &mut World) {
    for p in 0..w.programs.len() {
        let Some(ad) = w.programs[p].ad.as_ref() else { continue };
        let tenure = w.year - ad.since;
        let hist = &w.programs[p].prestige_history;
        let slide = if hist.len() >= 5 {
            clamp((hist[hist.len() - 5].1 - hist[hist.len() - 1].1) / 0.04, 0.0, 1.0)
        } else {
            0.0
        };
        let chance = 0.06 + 0.12 * slide + if tenure > 10 { 0.04 } else { 0.0 };
        if w.rng.chance(chance) {
            let year = w.year;
            let ad = new_ad(w, p, year);
            // The man who just offered you the job for good sees it through.
            let yours = super::folk::Team::run(w) == Some(super::folk::Team::College(p));
            if yours && super::folk::boss_moments::offer(w).is_some() {
                continue;
            }
            if w.recording && w.programs[p].division == Division::FBS {
                let line = format!("Named {} athletic director.", ad.name);
                w.programs[p].story.push((year, line));
            }
            let old = w.programs[p].ad.replace(ad);
            if let Some(old) = old.filter(|_| yours) {
                super::folk::boss_moments::new_boss(w, &old.name);
            }
        }
    }
}

/// Which carousel runs: college jobs the Sunday after rivalry week, NFL jobs
/// on Black Monday, high school jobs in late January. A move can open a job
/// at any level, and that job is filled the same day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Scope {
    College,
    /// Black Monday: NFL firings and retirements; the seats stay open.
    NflFirings,
    /// After the conference title games: the open NFL seats are filled.
    NflHires,
    HighSchool,
}

impl Scope {
    fn covers(self, e: Employer) -> bool {
        matches!(
            (self, e),
            (Scope::College, Employer::College(_))
                | (Scope::NflFirings | Scope::NflHires, Employer::Nfl(_))
                | (Scope::HighSchool, Employer::HighSchool(_))
        )
    }
}

/// The season coaches' whole-year ages count in today. Everyone ages a year
/// on the high school carousel day (`age_coaches`, 20 January), before the
/// football year turns after the Super Bowl, so a coach made between the two
/// already counts his age in the coming season (minor bug 167: 263 coaches
/// hired in that window showed an age a year behind their birth date).
pub(crate) fn coach_age_season(w: &World) -> i32 {
    // Coaches age at the end of January 20 (`age_coaches` runs after that
    // day's carousel and staff moves), so a coach made that day still
    // counts the old season, or the day's aging would add a second year.
    if w.today > crate::calendar::Date::ymd(w.year + 1, 1, 20) { w.year + 1 } else { w.year }
}

/// Everyone ages a year once the carousels are done; assistants learn from
/// their head coach.
pub(crate) fn age_coaches(w: &mut World) {
    for c in 0..w.coaches.len() {
        if w.coaches[c].retired {
            continue;
        }
        let head = match w.coaches[c].job {
            Some(Job { employer: Employer::College(p), role, .. }) if role != Role::HeadCoach => {
                w.programs[p].head_coach
            }
            Some(Job { employer: Employer::Nfl(t), role, .. }) if role != Role::HeadCoach => w.nfl[t].head_coach,
            Some(Job { employer: Employer::HighSchool(h), role, .. }) if role != Role::HeadCoach => {
                w.high_schools[h].coach
            }
            None => w.coaches[c].junior_now().and_then(|j| match j.employer {
                Employer::College(p) => w.programs[p].head_coach,
                Employer::Nfl(t) => w.nfl[t].head_coach,
                _ => None,
            }),
            _ => None,
        };
        let mentor = head.map(|h| (w.coaches[h].measured(), w.coaches[h].contacts));
        let mut rng = w.rng.fork();
        w.coaches[c].age_one_year(mentor.as_ref().map(|m| (&m.0, m.1)), &mut rng);
        // His head coach's systems rub off on him (S2).
        if let Some(h) = head {
            let hs = w.coaches[h].systems;
            super::systems::learn_from(&mut w.coaches[c].systems, &hs);
        }
        super::option_staff::a_year_on(w, c, head);
        // Schools remember recent work best.
        for u in w.coaches[c].units.iter_mut() {
            u.fade(0.85);
        }
        // Recruiting ties fade unless impact players keep them alive.
        w.coaches[c].ties.retain(|_, t| {
            *t *= 0.9;
            *t > 0.02
        });
        roads::fade(w, c);
        if w.coaches[c].job.is_none() && w.coaches[c].age > 66 && !market::is_you(w, c) {
            w.coaches[c].retired = true;
        }
    }
    set_nfl_coaching(w);
}

/// The yearly TIDES-style count of FBS head coaches by ethnicity (note 2).
pub(crate) fn diversity_report(w: &mut World) {
    let mut counts = [0u32; super::ethnicity::ETHNICITY_COUNT];
    let mut total = 0;
    for p in w.programs.iter().filter(|p| p.division == Division::FBS) {
        if let Some(c) = p.head_coach {
            counts[w.coaches[c].ethnicity as usize] += 1;
            total += 1;
        }
    }
    let parts: Vec<String> = Ethnicity::ALL
        .iter()
        .filter(|&&e| e != Ethnicity::White && counts[e as usize] > 0)
        .map(|&e| format!("{} {}", counts[e as usize], e.name()))
        .collect();
    let of_color = total - counts[Ethnicity::White as usize];
    let text = format!(
        "Diversity report: {of_color} of {total} FBS head coaches are coaches of color ({}).",
        if parts.is_empty() { "none".to_string() } else { parts.join(", ") }
    );
    let item = story(w, NewsKind::DiversityReport, None, None, &[], text);
    w.news.push(item);
}

/// Out-of-work coaches who held a head job, or a coordinator job (on the
/// opening's side, or either for a head job), at `div` or above or in the
/// NFL within the last three seasons (minor bug 124).
fn out_of_work(w: &World, role: Role, div: Division, moved: &HashSet<usize>) -> Vec<usize> {
    if matches!(role, Role::PositionCoach(_)) {
        return Vec::new();
    }
    let cy = cycle_year(w);
    let level = |e: Employer| match e {
        Employer::College(q) => ladder(w.programs[q].division) <= ladder(div),
        Employer::Nfl(_) => true,
        _ => false,
    };
    // An analyst between jobs is still a name every search knows, and a man
    // on television is one for as long as he is on it (Jon Gruden's nine
    // years, Herm Edwards's nine).
    live_where(w, |c| {
        c.job.is_none()
            && !c.retired
            && c.age < 66
            && c.history.iter().rev().take_while(|s| s.to >= cy - 3 || roads::on_air(w, c.id)).any(|s| {
                level(s.employer)
                    && match s.role {
                        Role::HeadCoach => {
                            role == Role::HeadCoach || c.came_up.offense() == role.offense().unwrap_or(true)
                        }
                        Role::OffensiveCoordinator | Role::DefensiveCoordinator => {
                            role == Role::HeadCoach || s.role == role
                        }
                        Role::PositionCoach(_) => false,
                    }
            })
            && !moved.contains(&c.id)
            && !barred(w, c.id)
    })
}

/// Who a search looks at for an opening.
/// Under an NCAA show-cause order: no college will hire him (11.6).
fn barred(w: &World, c: usize) -> bool {
    w.coaches[c].show_cause.is_some_and(|until| until >= w.year)
}

/// The program's own off-field man in a room the head coach rates ready
/// for it (minor bug 252): his read of the man's teaching there (SD 1, a
/// season of daily work) against the level's position coaches in that
/// room, less a margin (proposed, not confirmed).
pub(crate) fn ready_at_home(w: &mut World, p: usize, g: Group, moved: &HashSet<usize>) -> Option<usize> {
    let div = w.programs[p].division;
    let (mut sum, mut n) = (0.0, 0.0);
    for q in 0..w.programs.len() {
        if w.programs[q].division == div
            && let Some(c) = w.programs[q].position_coaches[g as usize]
        {
            sum += w.coaches[c].teaching(g);
            n += 1.0;
        }
    }
    if n == 0.0 {
        return None;
    }
    let bar = sum / n - 1.5;
    let own: Vec<usize> = live_where(w, |c| {
        c.junior_now().is_some_and(|j| j.employer == Employer::College(p) && j.group == g)
            && !c.retired
            && !moved.contains(&c.id)
            && !market::is_you(w, c.id)
    });
    let mut best: Option<(usize, f64)> = None;
    for c in own {
        let read = w.coaches[c].teaching(g) + w.rng.normal(0.0, 1.0);
        if read >= bar && best.is_none_or(|b| read > b.1) {
            best = Some((c, read));
        }
    }
    best.map(|b| b.0)
}

/// His men from the college head job he just left follow a new head coach
/// to `p` (minor bug 252). Returns the roles they took.
pub(crate) fn bring_his_staff(
    w: &mut World,
    hc: usize,
    p: usize,
    moved: &mut HashSet<usize>,
    queue: &mut Vec<Opening>,
) -> Vec<Role> {
    let mut took = Vec::new();
    let Some(q) = his_old_program(w, Employer::College(p)) else { return took };
    if w.coaches[hc].job.is_none_or(|j| j.role != Role::HeadCoach) || market::is_you(w, hc) {
        return took;
    }
    let up = employer_prestige(w, Employer::College(p)) >= employer_prestige(w, Employer::College(q)) - 0.02;
    let share = if up { 0.55 } else { 0.35 };
    for role in college_roles().skip(1) {
        let Some(f) = slot(&w.programs[q], role) else { continue };
        if moved.contains(&f) || market::is_you(w, f) {
            continue;
        }
        // His family weighs on following him as on any move (coach life
        // lane CL7), at the size a pull has on an offer's chance.
        let family: f64 = super::folk::coach_life::family_pull(w, f, Employer::College(p)).iter().map(|x| x.0).sum();
        // A man goes where he trusts the head coach (people gap 7).
        let share =
            if trust::on() { share + trust::FOLLOW * (trust::in_head(w, f, hc) - trust::TYPICAL) } else { share };
        let yes = w.rng.chance(clamp(share + 1.5 * family, 0.05, 0.95));
        if super::folk::coach_life::logging_offers() {
            let chance = |x: f64| clamp(x, 0.05, 0.95);
            let said = if yes { "yes" } else { "no" };
            super::folk::coach_life::note_offer(w, "follow", f, Employer::College(p), role, share, &chance, None, said);
        }
        if !yes {
            continue;
        }
        // The man in that seat here makes way, unless it's you (you stay
        // unless the new man lets you go, as before) or the override spares him.
        if let Some(a) = slot(&w.programs[p], role) {
            if market::is_you(w, a) || market::spared(w, a, "let go by the new staff") {
                continue;
            }
            leave(w, a, "let go by the new staff");
        }
        leave(w, f, "left for another job");
        let prestige = employer_prestige(w, Employer::College(q));
        queue.push(Opening { employer: Employer::College(q), role, prestige });
        moved.insert(f);
        hire(w, f, Employer::College(p), role);
        took.push(role);
    }
    took
}

/// The staff a college head coach hired this cycle just left, when he came
/// from another college head job (minor bug 252): most of a new head
/// coach's staff comes with him (Lincoln Riley brought most of his Oklahoma
/// staff to USC in 2021, Mario Cristobal his Oregon men to Miami).
fn his_old_program(w: &World, e: Employer) -> Option<usize> {
    let Employer::College(p) = e else { return None };
    let hc = w.programs[p].head_coach?;
    let h = &w.coaches[hc];
    let cy = cycle_year(w);
    if h.job.is_none_or(|j| j.since != cy) {
        return None;
    }
    match h.history.last() {
        Some(s) if s.to >= cy - 1 && s.role == Role::HeadCoach => match s.employer {
            Employer::College(q) if q != p => Some(q),
            _ => None,
        },
        _ => None,
    }
}

/// A high school head coach's school this much bigger than yours
/// (`employer_prestige`) is a job its man wouldn't leave for yours.
/// Proposed, not confirmed.
const NAMES_STEP: f64 = 0.05;

/// The names a search for head coach `c`'s job would call who are hotter
/// than him (`hotness`, every name read as that search reads it, his job's
/// level's eyes) and would take it: your boss's way out in a talk
/// (leverage lane LV5), from the searches' own lists (`candidate_pool`).
/// At a college: head coaches at his level or a level down, his level's
/// coordinators, an FBS job also the NFL's coordinators, and men out of
/// work who held a job like it (`out_of_work`). At the NFL: every
/// coordinator, its own head coaches out of work and the FBS head coaches.
/// A college or NFL name counts when the job is a step up for him as the
/// search reads it (`interest`, searches that read interest). At a high
/// school: the state's other head coaches whose school is no bigger. Their
/// count and the hottest two, hottest first. None for a man who isn't a
/// head coach, or in another league.
pub(crate) fn hotter_names(w: &World, c: usize) -> Option<(usize, Vec<usize>)> {
    let job = w.coaches.get(c)?.job?;
    if job.role != Role::HeadCoach {
        return None;
    }
    let ours = employer_prestige(w, job.employer);
    let no_bigger = |e: Employer| employer_prestige(w, e) <= ours + NAMES_STEP;
    let mut list: Vec<usize> = Vec::new();
    match job.employer {
        Employer::College(p) => {
            let div = w.programs[p].division;
            for (q, prog) in w.programs.iter().enumerate() {
                if q == p || !prog.plays(w.year) {
                    continue;
                }
                let same = prog.division == div;
                let below = ladder(prog.division) == ladder(div) + 1;
                if let Some(h) = prog.head_coach
                    && (same || below)
                {
                    list.push(h);
                }
                if same {
                    list.extend([prog.oc, prog.dc].into_iter().flatten());
                }
            }
            if div == Division::FBS {
                list.extend(w.nfl.iter().flat_map(|t| [t.oc, t.dc]).flatten());
            }
            list.extend(out_of_work(w, Role::HeadCoach, div, &HashSet::new()));
            list.retain(|&k| !barred(w, k));
        }
        Employer::Nfl(_) => {
            list.extend(w.nfl.iter().flat_map(|t| [t.oc, t.dc]).flatten());
            list.extend(live_where(w, |x| {
                x.job.is_none()
                    && !x.retired
                    && x.age < 66
                    && x.history.iter().any(|s| matches!(s.employer, Employer::Nfl(_)) && s.role == Role::HeadCoach)
            }));
            list.extend(w.programs.iter().filter(|p| p.division == Division::FBS).filter_map(|p| p.head_coach));
        }
        Employer::HighSchool(s) => {
            let state = w.high_schools[s].state;
            list.extend(
                w.states[state]
                    .schools
                    .iter()
                    .filter(|&&h| h != s && no_bigger(Employer::HighSchool(h)))
                    .filter_map(|&h| w.high_schools[h].coach),
            );
        }
        Employer::Other(_) => return None,
    }
    list.retain(|&k| k != c);
    list.sort_unstable();
    list.dedup();
    // A college or NFL search reads each name's interest before it calls
    // him: only the men his job would be a step up for would take it.
    if matches!(job.employer, Employer::College(_) | Employer::Nfl(_)) {
        let o = Opening { employer: job.employer, role: Role::HeadCoach, prestige: ours };
        list = callable(w, &list, o).1;
    }
    // Every name as the search for his job would see it (`employer_seen`),
    // his own too.
    let reader = employer_seen(w, job.employer);
    let mine = hotness(w, c, reader);
    let hotter: Vec<usize> = list.into_iter().filter(|&k| hotness(w, k, reader) > mine).collect();
    Some((hotter.len(), hottest(w, &hotter, 2, reader)))
}

pub(crate) fn candidate_pool(w: &mut World, o: Opening, moved: &HashSet<usize>, buzz: &[usize]) -> Vec<usize> {
    let mut pool: Vec<usize> = Vec::new();
    // Names are hot as this search's level sees them (coach standing reads
    // the résumé).
    let reader = employer_seen(w, o.employer);
    let sample = |w: &mut World, list: &[usize], k: usize, pool: &mut Vec<usize>| {
        if list.is_empty() {
            return;
        }
        for _ in 0..k {
            pool.push(list[w.rng.int(0, list.len() as i32 - 1) as usize]);
        }
    };
    match o.employer {
        Employer::College(p) => {
            let div = w.programs[p].division;
            let mut list: Vec<usize> = Vec::new();
            let fits = |role: Role, same: bool, below: bool, above: bool| -> bool {
                match (o.role, role) {
                    // A coordinator a level down rarely jumps straight to a
                    // head job; head coaches there do (note 5).
                    (Role::HeadCoach, Role::HeadCoach) => same || below,
                    // The assistants a level up take the head jobs below
                    // them: an FCS coordinator or an FBS position coach
                    // runs his own program a level down (Division II
                    // 2022-2025 hired The Citadel's and Gardner-Webb's
                    // offensive coordinators, Navy's offensive line coach
                    // and Georgia's special teams coordinator). About half
                    // its outside assistants came from a level or two up,
                    // and about four in ten of those had only run a room.
                    (Role::HeadCoach, Role::PositionCoach(_)) => above,
                    (Role::HeadCoach, _) => same || above,
                    // Coordinators come from coordinators, head coaches a level
                    // down, and position coaches on that side of the ball.
                    (Role::OffensiveCoordinator | Role::DefensiveCoordinator, Role::HeadCoach) => below,
                    (Role::OffensiveCoordinator | Role::DefensiveCoordinator, _) => {
                        (same || below || above) && role.offense() == o.role.offense()
                    }
                    // Position coaches move sideways, up from a level down, or
                    // down from a level up into a coordinator job's shadow.
                    (Role::PositionCoach(g), Role::PositionCoach(h)) => g == h && (same || below || above),
                    (Role::PositionCoach(g), Role::OffensiveCoordinator | Role::DefensiveCoordinator) => {
                        below && role.offense() == Some(g.offense())
                    }
                    (Role::PositionCoach(_), Role::HeadCoach) => false,
                }
            };
            // Only the slots that can fit at some level are looked at (world
            // speed lane): `fits` only ever asks for a level, never against
            // one, so a slot that fits at none of them fits nowhere.
            let roles: Vec<Role> = college_roles().filter(|&role| fits(role, true, true, true)).collect();
            let state = w.programs[p].state;
            let mut near: Vec<usize> = Vec::new();
            for q in 0..w.programs.len() {
                if q == p {
                    continue;
                }
                let qd = w.programs[q].division;
                let same = qd == div;
                // One level down: FCS head coaches move up to FBS (Cignetti at JMU).
                let below = ladder(qd) == ladder(div) + 1;
                let above = ladder(qd) + 1 == ladder(div);
                if !(same || below || above) {
                    continue;
                }
                let prog = &w.programs[q];
                for &role in &roles {
                    let Some(c) = slot(prog, role) else { continue };
                    if fits(role, same, below, above) && !moved.contains(&c) && !barred(w, c) {
                        list.push(c);
                        if prog.state == state {
                            near.push(c);
                        }
                    }
                }
            }
            // The short list (11.11): for a head or coordinator job, the
            // hottest names that fit come first (proposed, not confirmed: 15
            // for a head job, 10 for a coordinator job). The random draw
            // still brings lesser-known names.
            let short = match o.role {
                Role::HeadCoach => 15,
                Role::OffensiveCoordinator | Role::DefensiveCoordinator => 10,
                Role::PositionCoach(_) => 0,
            };
            // What each name would make of the job (searches that read
            // interest, Cain 2026-12-10): a man for whom it is a clear step
            // down isn't called unless his seat is hot, and a head job's
            // short lists take their hottest names only from the men it is
            // a step up for (head coaches at smaller programs and a level
            // down, coordinators, NFL coordinators), not from the hottest
            // men in the trade, most of whom sit in bigger jobs.
            let head = o.role == Role::HeadCoach;
            let head_rung = head.then(|| ladder(div));
            let (list, up) = callable(w, &list, o);
            let (near, near_up) = callable(w, &near, o);
            pool.extend(hottest_by(w, if head { &up } else { &list }, short, reader, head_rung));
            // The names in its own state (in-state searches): the athletic
            // director, the boosters and the state's press see these men
            // up close every fall, so a head or coordinator search calls the
            // best-known of them whatever the national list says (Joey
            // McGuire Baylor to Texas Tech, Sonny Dykes SMU to TCU, Troy
            // Taylor Sacramento State to Stanford). Proposed, not confirmed:
            // the 4 hottest for a head job, 3 for a coordinator job.
            let near_k = match o.role {
                Role::HeadCoach => NEAR_HEAD,
                Role::OffensiveCoordinator | Role::DefensiveCoordinator => NEAR_COORD,
                Role::PositionCoach(_) => 0,
            };
            pool.extend(hottest_by(w, if head { &near_up } else { &near }, near_k, reader, head_rung));
            sample(w, &list, 40, &mut pool);
            // Out-of-work head coaches and coordinators (minor bug 124): a
            // fired head coach is a name every search knows, not one in a
            // random draw of the unemployed (Rich Rodriguez, Mike Leach,
            // Butch Davis and Hugh Freeze got FBS head jobs again after a
            // year or more out). The hottest who held a job like it, at this
            // level or above, in the last three seasons (five, proposed, not
            // confirmed).
            let out = callable(w, &out_of_work(w, o.role, div, moved), o).0;
            pool.extend(hottest_by(w, &out, 5, reader, head_rung));
            // A service academy's head search, an option program's that
            // wants to carry on and its search for its coordinator call the
            // men who run the option by name, whatever the national list
            // says (option offense OP2).
            if super::option_staff::calls_them(w, o.employer, o.role) {
                let men: Vec<usize> = super::option_staff::men(w, o.employer, o.role)
                    .into_iter()
                    .filter(|&c| !moved.contains(&c) && !barred(w, c))
                    .collect();
                let men = callable(w, &men, o).0;
                pool.extend(hottest_by(w, &men, super::option_staff::NAMES, reader, head_rung));
            }
            // The school's own coordinators: every real head search looks at
            // its own men (Lincoln Riley at Oklahoma in 2017, Ryan Day at
            // Ohio State in 2018, Marcus Freeman at Notre Dame in 2021), and
            // they read the school as well as anyone (`knows_state`). Before,
            // they came in only once every name outside had said no.
            // His position coaches are on the list too: a fifth of the real
            // small colleges' promotions, and Dabo Swinney at Clemson in
            // 2008, went to a man who had never run a side (`SIDE_FIRST`).
            if head {
                let own: Vec<usize> = college_roles()
                    .skip(1)
                    .filter_map(|role| slot(&w.programs[p], role))
                    .filter(|&c| !moved.contains(&c) && !barred(w, c))
                    .collect();
                pool.extend(callable(w, &own, o).0);
            }
            // A big head job also calls the hottest NFL coordinators (proposed: 3)
            // it is a step up for.
            if o.role == Role::HeadCoach && div == Division::FBS {
                let nfl: Vec<usize> = w
                    .nfl
                    .iter()
                    .flat_map(|t| [t.oc, t.dc])
                    .flatten()
                    .filter(|&c| !moved.contains(&c) && !barred(w, c))
                    .collect();
                let nfl = callable(w, &nfl, o).1;
                pool.extend(hottest(w, &nfl, 3, reader));
            }
            // High school coaches: the top ones get small-college head jobs; a
            // dominant one can jump to a college staff at any level (Gus Malzahn).
            let hs_head = o.role == Role::HeadCoach && matches!(div, Division::D2 | Division::JUCO);
            if hs_head {
                let hs: Vec<usize> = w
                    .high_schools
                    .iter()
                    .filter(|s| s.prestige > 0.7)
                    .filter_map(|s| s.coach)
                    .filter(|c| !moved.contains(c))
                    .collect();
                let hs = callable(w, &hs, o).0;
                sample(w, &hs, 6, &mut pool);
            }
            if o.role != Role::HeadCoach || div != Division::FBS {
                let free_buzz: Vec<usize> = buzz.iter().copied().filter(|c| !moved.contains(c)).collect();
                let free_buzz = callable(w, &free_buzz, o).0;
                sample(w, &free_buzz, 3, &mut pool);
            }
            // Position coaches also come from strong high school staffs and ex-pros.
            if let Role::PositionCoach(g) = o.role {
                let state = w.programs[p].state;
                let hs: Vec<usize> = w.states[state]
                    .schools
                    .iter()
                    .filter_map(|&h| w.high_schools[h].coach)
                    .filter(|&c| {
                        // Seen as a candidate if he came up on that side of the
                        // ball or his players at that spot stood out (note 15B).
                        let coach = &w.coaches[c];
                        let u = coach.units[g as usize];
                        !moved.contains(&c)
                            && ((coach.came_up.offense() == g.offense() && u.growth_read() > 0.15) || u.moved_up >= 1.5)
                    })
                    .collect();
                // Rarely straight to FBS (minor bug 243): of 570 FBS on-field
                // job changes in 2021-22, 12 came from high schools (2.1%;
                // 247Sports via FootballScoop), where one search in five
                // looking at a single high school head coach reads 3-4%
                // (proposed, not confirmed). A smaller college looks wider.
                let (k_hs, k_co) =
                    if div == Division::FBS { if w.rng.chance(0.2) { (1, 0) } else { (0, 0) } } else { (4, 2) };
                if k_hs > 0 {
                    let hs = callable(w, &hs, o).0;
                    sample(w, &hs, k_hs, &mut pool);
                }
                // High school coordinators on that side (C37), and the
                // juniors who work with that room: the program's own first
                // (C36).
                let hs_coords: Vec<usize> = w.states[state]
                    .schools
                    .iter()
                    .filter_map(|&h| if g.offense() { w.high_schools[h].oc } else { w.high_schools[h].dc })
                    .filter(|&c| !moved.contains(&c) && w.coaches[c].units[g as usize].growth_read() > 0.1)
                    .collect();
                if k_co > 0 {
                    let hs_coords = callable(w, &hs_coords, o).0;
                    sample(w, &hs_coords, k_co, &mut pool);
                }
                let near = |e: Employer| match e {
                    Employer::College(q) => ladder(w.programs[q].division) <= ladder(div) + 1,
                    Employer::Nfl(_) => true,
                    _ => false,
                };
                let (own, other) = live_where(w, |c| {
                    c.junior_now().is_some_and(|j| j.group == g && near(j.employer))
                        && !c.retired
                        && !moved.contains(&c.id)
                })
                .into_iter()
                .filter_map(|c| w.coaches[c].junior_now().map(|j| (c, j.employer)))
                .partition::<Vec<(usize, Employer)>, _>(|(_, e)| *e == Employer::College(p));
                let own: Vec<usize> = own.into_iter().map(|x| x.0).collect();
                pool.extend(callable(w, &own, o).0);
                let other: Vec<usize> = other.into_iter().map(|x| x.0).collect();
                let other = callable(w, &other, o).0;
                sample(w, &other, 3, &mut pool);
                // The three best-regarded men let go from that room at this
                // level since the last season (an FBS search also the
                // NFL's): a name every search there knows (minor bug 252;
                // proposed, not confirmed).
                let cy = cycle_year(w);
                let out: Vec<usize> = live_where(w, |c| {
                    c.job.is_none()
                        && !c.retired
                        && c.age < 66
                        && c.history.last().is_some_and(|s| {
                            s.to >= cy - 1
                                && s.role == Role::PositionCoach(g)
                                && match s.employer {
                                    Employer::College(q) => w.programs[q].division == div,
                                    Employer::Nfl(_) => div == Division::FBS,
                                    _ => false,
                                }
                        })
                        && !moved.contains(&c.id)
                        && !barred(w, c.id)
                });
                let out = callable(w, &out, o).0;
                pool.extend(hottest(w, &out, 3, reader));
                if w.rng.chance(0.12) {
                    let tier = tier_of(div);
                    let age = w.rng.int(27, 38) as u32;
                    // A former pro of the world's own (C11): one this head
                    // coach coached first, else one from the state.
                    let want = Want {
                        state: Some(state),
                        hc: w.programs[p].head_coach,
                        group: Some(g),
                        nfl: Some(true),
                        ethnicity: None,
                    };
                    let c = new_coach_for(w, tier, age, CoachPool::Entering, want);
                    let coach = &mut w.coaches[c];
                    coach.contacts = clamp(coach.contacts + w.rng.range(3.0, 6.0), 1.0, 20.0);
                    coach.reputation = clamp(coach.reputation - seen_at(tier).shows, 1.0, 20.0);
                    pool.push(c);
                }
            }
        }
        Employer::HighSchool(s) => {
            let state = w.high_schools[s].state;
            let list: Vec<(usize, usize)> = w.states[state]
                .schools
                .iter()
                .filter(|&&h| h != s)
                .filter_map(|&h| w.high_schools[h].coach.map(|c| (h, c)))
                .filter(|x| !moved.contains(&x.1))
                .collect();
            // Who hears of the job and puts in for it: half from the schools
            // a drive away, half from the state (local high school hires).
            let spots = w.school_spots();
            let near = |h: usize| moves::miles(spots[s], spots[h]) <= moves::HOUSE_MOVES;
            let split = |list: Vec<(usize, usize)>| -> (Vec<usize>, Vec<usize>) {
                let all: Vec<usize> = list.iter().map(|x| x.1).collect();
                let close: Vec<usize> = list.into_iter().filter(|x| near(x.0)).map(|x| x.1).collect();
                (if close.is_empty() { all.clone() } else { close }, all)
            };
            let (close, all) = split(list);
            sample(w, &close, 10, &mut pool);
            sample(w, &all, 10, &mut pool);
            // Coordinators move up (C37): the school's own first, then the
            // state's.
            let own: Vec<usize> = [w.high_schools[s].oc, w.high_schools[s].dc]
                .into_iter()
                .flatten()
                .filter(|c| !moved.contains(c))
                .collect();
            pool.extend(own);
            let coords: Vec<(usize, usize)> = w.states[state]
                .schools
                .iter()
                .filter(|&&h| h != s)
                .flat_map(|&h| [w.high_schools[h].oc, w.high_schools[h].dc].into_iter().flatten().map(move |c| (h, c)))
                .filter(|x| !moved.contains(&x.1))
                .collect();
            let (close, all) = split(coords);
            sample(w, &close, 4, &mut pool);
            sample(w, &all, 4, &mut pool);
            // An ex-pro looking for his first job: knowledge and network, less
            // teaching (1.5). Rare (minor bug 242): about 130 former NFL
            // players were high school head coaches in 2026 of some 14,000
            // (USA Today; ESPN counted 169 in 2021), under 1%. At one search
            // in four, 43% of the world's head coaches were ex-pros. One
            // search in a hundred, proposed, not confirmed.
            if w.rng.chance(0.01) {
                let age = w.rng.int(30, 45) as u32;
                let want = Want { state: Some(state), nfl: Some(true), ..Want::default() };
                let c = new_coach_for(w, CoachTier::HighSchool, age, CoachPool::Entering, want);
                let coach = &mut w.coaches[c];
                coach.contacts = clamp(coach.contacts + w.rng.range(4.0, 8.0), 1.0, 20.0);
                coach.personality.ambition = clamp(coach.personality.ambition + 3.0, 1.0, 20.0);
                coach.reputation = clamp(coach.reputation + 2.0 * seen_at(CoachTier::HighSchool).shows, 1.0, 20.0);
                pool.push(c);
            }
        }
        Employer::Nfl(t) => {
            // NFL coordinators: any of them for a head job, the same side of the
            // ball elsewhere for a coordinator job (11.12).
            // Each name is read before the club calls him, as a college
            // search reads them (searches that read interest): a clear step
            // down isn't called, and a head job's hottest college and
            // other-league names are men it is a step up for.
            let head = o.role == Role::HeadCoach;
            let side = o.role.offense();
            let mut coords: Vec<usize> = Vec::new();
            for (u, team) in w.nfl.iter().enumerate() {
                for (r, c) in [(Role::OffensiveCoordinator, team.oc), (Role::DefensiveCoordinator, team.dc)] {
                    if let Some(c) = c
                        && (head || (u != t && r.offense() == side))
                        && !moved.contains(&c)
                    {
                        coords.push(c);
                    }
                }
            }
            pool.extend(callable(w, &coords, o).0);
            // Out-of-work NFL coaches: former head coaches, and coordinators on that side.
            let out = live_where(w, |c| {
                c.job.is_none()
                    && !c.retired
                    && c.age < 66
                    && c.history.iter().any(|s| {
                        matches!(s.employer, Employer::Nfl(_))
                            && (s.role == Role::HeadCoach || (!head && s.role.offense() == side))
                    })
                    && !moved.contains(&c.id)
            });
            pool.extend(callable(w, &out, o).0);
            // The hottest college names: FBS head coaches for a head job, FBS
            // coordinators on that side for a coordinator job (proposed: 8 and 5).
            let college: Vec<usize> = w
                .programs
                .iter()
                .filter(|p| p.division == Division::FBS)
                .filter_map(|p| match o.role {
                    Role::OffensiveCoordinator => p.oc,
                    Role::DefensiveCoordinator => p.dc,
                    _ => p.head_coach,
                })
                .filter(|c| !moved.contains(c))
                .collect();
            let (calls, up) = callable(w, &college, o);
            pool.extend(hottest(w, if head { &up } else { &calls }, if head { 8 } else { 5 }, reader));
            // A winner in another league (Marc Trestman from the CFL to the
            // Bears in 2013; proposed: the two hottest head coaches there).
            if head {
                let other: Vec<usize> = (0..super::pro::other::FRANCHISES)
                    .filter_map(|f| super::pro::other::head_coach(w, f))
                    .filter(|c| !moved.contains(c) && !barred(w, *c))
                    .collect();
                let other = callable(w, &other, o).1;
                pool.extend(hottest(w, &other, 2, reader));
            }
            // The league's position coaches (minor bug 244): most NFL
            // coordinators are promoted from them, the club's own first
            // (a quarterbacks coach to coordinator, a secondary coach to
            // defensive coordinator). The world doesn't keep them, so the
            // search draws the ones it calls, each from the room most
            // coordinators come up through on that side.
            if !head && let Some(off) = side {
                for _ in 0..4 {
                    let rooms: &[(Group, f64)] = if off {
                        &[(Group::QB, 0.45), (Group::Receivers, 0.3), (Group::OL, 0.15), (Group::RB, 0.1)]
                    } else {
                        &[(Group::DB, 0.4), (Group::LB, 0.35), (Group::DL, 0.25)]
                    };
                    let g = w.rng.weighted(rooms);
                    let age = w.rng.int(34, 54) as u32;
                    let want =
                        Want { state: None, hc: w.nfl[t].head_coach, group: Some(g), nfl: None, ethnicity: None };
                    let c = new_coach_for(w, CoachTier::Nfl, age, CoachPool::Entering, want);
                    let coach = &mut w.coaches[c];
                    coach.came_up = g;
                    coach.reputation = clamp(coach.reputation - 1.5, 1.0, 20.0);
                    pool.push(c);
                }
            }
        }
        Employer::Other(f) => {
            // The league's own coordinators and head coaches, out-of-work NFL
            // and college coaches (Bob Stoops in the XFL), FBS and FCS
            // coordinators and FCS head coaches for a head job; the same
            // side of the ball for a coordinator job.
            let head = o.role == Role::HeadCoach;
            let side = o.role.offense();
            let k = super::pro::other::league_of(f);
            for g in 0..super::pro::other::FRANCHISES {
                if g == f || super::pro::other::league_of(g) != k {
                    continue;
                }
                for r in [Role::OffensiveCoordinator, Role::DefensiveCoordinator] {
                    if let Some(c) = super::pro::other::slot(w, g, r)
                        && (head || r.offense() == side)
                        && !moved.contains(&c)
                    {
                        pool.push(c);
                    }
                }
            }
            pool.extend(live_where(w, |c| {
                c.job.is_none()
                    && !c.retired
                    && c.age < 68
                    && c.history.iter().any(|s| {
                        matches!(s.employer, Employer::Nfl(_) | Employer::College(_) | Employer::Other(_))
                            && (s.role == Role::HeadCoach || (!head && s.role.offense() == side))
                    })
                    && !moved.contains(&c.id)
            }));
            let college: Vec<usize> = w
                .programs
                .iter()
                .filter(|p| matches!(p.division, Division::FBS | Division::FCS))
                .flat_map(|p| match o.role {
                    Role::OffensiveCoordinator => vec![p.oc],
                    Role::DefensiveCoordinator => vec![p.dc],
                    _ if p.division == Division::FCS => vec![p.head_coach, p.oc, p.dc],
                    _ => vec![p.oc, p.dc],
                })
                .flatten()
                .filter(|c| !moved.contains(c) && !barred(w, *c))
                .collect();
            pool.extend(hottest(w, &college, if head { 8 } else { 6 }, reader));
            sample(w, &college, 10, &mut pool);
        }
    }
    // Unemployed coaches still looking. A former college head coach doesn't
    // take a high school job, and a high school hires a man who last worked
    // in its state: its coaches teach there, on the state's certificate
    // (minor bug 242).
    let hs_state = match o.employer {
        Employer::HighSchool(s) => Some(w.high_schools[s].state),
        _ => None,
    };
    // A public school's coaches teach there: a man who has only coached in
    // college holds no teaching certificate (minor bug 242).
    let public = match o.employer {
        Employer::HighSchool(s) => !w.high_schools[s].private,
        _ => false,
    };
    let free: Vec<usize> = live(w)
        .filter(|c| c.job.is_none() && !c.retired && c.age < 66 && !c.history.is_empty())
        .filter(|c| !roads::sitting_out(w, c.id))
        .filter(|c| {
            hs_state.is_none()
                || (!c.history.iter().any(|s| {
                    s.role == Role::HeadCoach
                        && matches!(s.employer, Employer::College(p) if matches!(w.programs[p].division, Division::FBS | Division::FCS))
                }) && c.history.last().and_then(|s| employer_state(w, s.employer)) == hs_state
                    && (!public || c.history.iter().any(|s| matches!(s.employer, Employer::HighSchool(_)))))
        })
        .map(|c| c.id)
        .filter(|c| !moved.contains(c))
        .take(400)
        .collect();
    // A college or NFL search knows which of them hold out for a job near
    // their level (searches that read interest).
    let free =
        if matches!(o.employer, Employer::College(_) | Employer::Nfl(_)) { callable(w, &free, o).0 } else { free };
    sample(w, &free, 8, &mut pool);
    pool.sort_unstable();
    pool.dedup();
    pool
}

/// How far a returning holder above the level's typical starter at his
/// spot shuts a job to a newcomer: 4 points above leaves it about a quarter
/// open, 4 below about three quarters (proposed, not confirmed).
pub(crate) const HOLD_SPREAD: f64 = 4.0;

/// One program's playing time read (Cain 2026-11-15, "play time ranked low
/// on a 2-10 team"): for every starting spot at every position, the player
/// who holds it next fall (the room's best returners, best first) against
/// the level's typical starter at that position (`norm`). A spot with no
/// returner is open; a holder at the typical starter's level leaves it
/// half open; a better one shuts it, a weaker one opens it. The mean over
/// the starting spots its offense and defense play (`places`), kickers
/// aside. `rooms` holds each position's returners' overalls, best first.
pub(crate) fn open_spots(
    rooms: &[Vec<f64>; POSITION_COUNT],
    norm: &[f64; POSITION_COUNT],
    places: impl Fn(Position) -> crate::league::DepthSlots,
) -> f64 {
    let (mut sum, mut spots) = (0.0f64, 0.0f64);
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        let k = pos.index();
        for slot in 0..places(pos).starters {
            sum += rooms[k].get(slot).map_or(1.0, |&o| 1.0 / (1.0 + ((o - norm[k]) / HOLD_SPREAD).same_exp()));
            spots += 1.0;
        }
    }
    sum / spots.max(1.0)
}

/// Every program's playing time read at the year-end book (`open_spots`).
/// Next fall's room is today's roster without the players who are going:
/// out of eligibility after `season`, declared for the draft, or in the
/// portal. The typical starter is this season's, each level's mean of its
/// programs' starters by position. Before 2026-11-15 the grade counted
/// only the share of starters in their third season or later, less a
/// hundredth of team strength, so a losing team that started underclassmen
/// read as having no openings at all.
fn openings(w: &World, season: i32) -> Vec<f64> {
    let n = w.programs.len();
    let mut all = vec![[(); POSITION_COUNT].map(|_| Vec::<f64>::new()); n];
    let mut back = vec![[(); POSITION_COUNT].map(|_| Vec::<f64>::new()); n];
    for (j, prog) in w.programs.iter().enumerate() {
        for &i in &prog.roster {
            let p = &w.people[i];
            if p.stage != Stage::College || p.college != Some(j) {
                continue;
            }
            let (k, o) = (p.player.position.index(), p.player.overall());
            all[j][k].push(o);
            if p.cal.portal.is_none() && !super::eligibility::exhausted_after(p, prog.division, season) {
                back[j][k].push(o);
            }
        }
        for v in all[j].iter_mut().chain(back[j].iter_mut()) {
            v.sort_by(|a, b| b.same_cmp(a));
        }
    }
    let mut sums = [[(0.0f64, 0.0f64); POSITION_COUNT]; data::DIVISION_COUNT];
    for (j, prog) in w.programs.iter().enumerate() {
        for pos in Position::ALL {
            let v = &all[j][pos.index()];
            let s = crate::game::roster::starters(pos).min(v.len());
            if s > 0 {
                let e = &mut sums[prog.division as usize][pos.index()];
                e.0 += v[..s].iter().sum::<f64>() / s as f64;
                e.1 += 1.0;
            }
        }
    }
    let norm = sums.map(|d| d.map(|(t, c)| if c > 0.0 { t / c } else { 0.0 }));
    (0..n)
        .map(|j| {
            let prog = &w.programs[j];
            open_spots(&back[j], &norm[prog.division as usize], |pos| prog.installed.places(pos))
        })
        .collect()
}

/// Prestige, grades, NIL and footprints after the season (topic 7, 8, 4).
pub(crate) fn update_programs(w: &mut World, results: &[super::season::TeamResult]) {
    let year = w.year;
    // Booster payments for the class just signed, and the season's record.
    super::ncaa::after_signing(w);
    // Conference strength: the average prestige of the members.
    // Keyed by level too: the D3 and FBS conferences can share a name.
    let mut conf: BTreeMap<(Division, String), (f64, f64)> = BTreeMap::new();
    for p in w.programs.iter() {
        let e = conf.entry((p.division, p.conference.clone())).or_insert((0.0, 0.0));
        e.0 += p.prestige;
        e.1 += 1.0;
    }
    let conf_strength =
        |p: &program::Program| conf.get(&(p.division, p.conference.clone())).map_or(0.3, |(s, n)| s / n);

    // Raw values per grade, then graded within each division.
    let n = w.programs.len();
    let mut raw = vec![[0.0f64; GRADE_COUNT]; n];
    // Playing time: how open next fall's depth chart is to a newcomer.
    let open = openings(w, year);
    // Each season read against who the program played (Cain 2026-12-09):
    // the share of its division its results say it would beat.
    let shares = if w.recording { super::schedule_share::season(w, year) } else { vec![None; n] };
    for i in 0..n {
        let t = &results[i];
        let win = if t.games() > 0 { t.win_pct() } else { 0.5 };
        let share = shares[i].filter(|_| t.games() > 0);
        // As his program's own level sees him (its prestige already reads
        // the level's place; coach standing reads the résumé).
        let hc_rep = w.programs[i].head_coach.map_or(8.0, |c| standing_at(w, c, Employer::College(i)));
        let mut rng = w.rng.fork();
        let recording = w.recording;
        let past = year < w.options.start_year;
        let p = &mut w.programs[i];
        // In the world's past a school with its real buildings reads them
        // (facilities lane item 1, `buildings`); from the handover on, the
        // world's own model below runs for everyone.
        let real = if past { super::buildings::number(p, year) } else { None };
        let scale = match p.division {
            Division::FBS => 1.0,
            Division::FCS => 0.45,
            Division::D2 => 0.25,
            Division::NAIA => 0.2,
            Division::D3 => 0.15,
            Division::JUCO => 0.15,
        };
        let season_score =
            program::season_score(p.division, share.unwrap_or(win), t.conference_title, t.national_title);
        if w.recording {
            // The season's record keeps its share for the lived half.
            if let Some(s) = p.seasons.iter_mut().rev().find(|s| s.year == year) {
                s.share = share;
            }
            // Recent results build slowly and don't max out (11.10): a season
            // counts for a quarter, so the last four carry about two-thirds
            // (a recruit's high school years), and a title season counts more
            // than a plain 12-1 one (proposed, not confirmed).
            p.recent = 0.75 * p.recent + 0.25 * season_score;
            // The all-time part is built by titles; recent form only seeps
            // in slowly (note 15C). An older file's starts from its name.
            if p.legacy <= 0.0 {
                p.legacy = p.tradition;
            }
            p.legacy = clamp(
                0.995 * p.legacy
                    + 0.005 * p.recent
                    + if t.national_title { 0.03 } else { 0.0 }
                    + if t.conference_title { 0.004 } else { 0.0 },
                0.0,
                1.0,
            );
            // The name a recruit reads is half that and half the results
            // he has lived through (program fortunes item 1, Cain
            // 2026-11-24): Nebraska's 1990s fade from a 2026 recruit's
            // read, and an Oregon run without a title builds a name.
            let now = (t.games() > 0).then_some(season_score);
            p.tradition = clamp(
                (1.0 - program::LIVED_SHARE) * p.legacy + program::LIVED_SHARE * program::lived(p, year, now),
                0.0,
                1.0,
            );
            p.fans = 0.93 * p.fans + 0.07 * program::crowd_drawn(p);
            let nil_share = clamp((p.collective.boosters() / 25.0e6).sqrt(), 0.0, 1.0);
            let fac_target = clamp(scale * (0.3 + 0.4 * p.fans) + 0.3 * nil_share, 0.0, 1.0);
            // Facilities move in steps (note 15C): buildings age a little each
            // year, and a project lands when the money and the will line up.
            if real.is_none() {
                // Once the rooms live they age on their own (Capital lane
                // C2, CP22: `capital::rooms::age`).
                if !p.campus.live {
                    p.facilities = (p.facilities - 0.006).max(0.02);
                }
                let gap = fac_target - p.facilities;
                let booster = p.collective.big_booster.is_some();
                let chance = clamp(0.03 + 0.6 * gap.max(0.0) + if booster { 0.05 } else { 0.0 }, 0.0, 0.4);
                // Before recorded history a project lands at once; in recorded
                // years the books run real projects (later extras topic 1,
                // `finance::college`). The draws stay so nothing else moves.
                if gap > 0.02 && rng.chance(chance) {
                    let step = clamp(gap + rng.range(0.0, 0.08), 0.04, 0.2);
                    let _booster_paid = booster && rng.chance(0.6);
                    if !recording {
                        p.facilities = clamp(p.facilities + step, 0.02, 1.0);
                    }
                }
            }
        }
        if let Some(f) = real {
            p.facilities = f;
        }
        p.prestige = program::prestige_of(p, hc_rep, conf_strength(p));
    }
    // The rooms follow the year's number in the world's past (Capital lane
    // C2, `capital::rooms::sync`).
    super::capital::rooms::sync(w);
    for division in Division::ALL {
        // A fixed yardstick (11.9): the division leader's prestige when
        // recorded history began, so the leader no longer always reads 1.0.
        // The spin-up years before it still measure against the leader.
        let level = || w.programs.iter().filter(|p| p.division == division);
        let top = level().map(|p| p.prestige).fold(0.01, f64::max);
        let start = level().map(|p| p.prestige_start).fold(0.0, f64::max);
        let yardstick = if start > 0.0 { start } else { top };
        for p in w.programs.iter_mut().filter(|p| p.division == division) {
            p.prestige_rel = p.prestige / yardstick;
        }
    }
    // Recruits read facilities with the projects under way (item 2).
    let (fac_reads, building) = facilities_reads(w);
    for i in 0..n {
        let t = &results[i];
        let win = if t.games() > 0 { t.win_pct() } else { 0.5 };
        // Ranked within his division, as its level sees him.
        let hc_rep = w.programs[i].head_coach.map_or(8.0, |c| standing_at(w, c, Employer::College(i)));
        // The head coach's own record counts in his school's pitch
        // (program fortunes item 2, Cain 2026-11-24): the picks his staffs
        // developed and his wins above his rosters, wherever he coached.
        let picks = super::fortunes::pipeline(w, i, year);
        let head_record = w.programs[i].head_coach.map_or(0.0, |c| super::fortunes::head_record(w, c, year));
        let p = &mut w.programs[i];
        let academics = match p.academic_tier {
            AcademicTier::Aau => 0.9,
            AcademicTier::R1 => 0.7,
            AcademicTier::R2 => 0.5,
            AcademicTier::Other => 0.3,
        } + if p.conference == "Ivy" { 0.4 } else { 0.0 };
        let titles_recent: f64 = p.seasons.iter().rev().take(2).filter(|s| s.conference_title).count() as f64;
        raw[i][GradeCat::Academics as usize] = academics;
        // The trophy hall and NFL wall sharpen the pipeline and tradition
        // pitch (Capital lane C2, CP17).
        let pitch = super::capital::rooms::pitch_lift(p);
        raw[i][GradeCat::ProPipeline as usize] = picks * pitch;
        raw[i][GradeCat::PlayingTime as usize] = open[i];
        raw[i][GradeCat::Tradition as usize] = p.tradition * pitch;
        raw[i][GradeCat::TitleChances as usize] = 0.02 * t.strength
            + (0.6 * titles_recent + win + super::fortunes::HEAD_RECORD * head_record) * conf_strength(p);
        raw[i][GradeCat::CoachPrestige as usize] = hc_rep;
        raw[i][GradeCat::Facilities as usize] = fac_reads[i];
        // Before NIL the grade reads the booster base, the money that becomes NIL.
        raw[i][GradeCat::Nil as usize] =
            if super::ncaa::nil_era(year) { p.collective.budget } else { p.collective.boosters() };
        raw[i][GradeCat::BrandExposure as usize] =
            0.6 * p.fans + 0.2 * p.tradition + if p.power_conference(year) { 0.2 } else { 0.0 };
        raw[i][GradeCat::ConferenceStrength as usize] = conf_strength(p);
        raw[i][GradeCat::StadiumAtmosphere as usize] = (p.crowd_seats() as f64).sqrt()
            * (0.5 + p.fans)
            * (0.7 + 0.3 * p.recent)
            * super::capital::rooms::atmosphere_lift(p);
        raw[i][GradeCat::CampusLife as usize] = (p.enrollment as f64).same_ln() + 0.3 * academics;
    }
    // The commitments' lifts come off while the grades move from their own
    // reads, and go back on after (GR44).
    super::following::strip(w);
    for division in Division::ALL {
        let ids: Vec<usize> = (0..n).filter(|&i| w.programs[i].division == division).collect();
        for cat in GradeCat::ALL {
            let mut sorted: Vec<(f64, usize)> = ids.iter().map(|&i| (raw[i][cat as usize], i)).collect();
            sorted.sort_by(|a, b| a.0.same_cmp(&b.0));
            let m = sorted.len().max(2) - 1;
            for (rank, &(_, i)) in sorted.iter().enumerate() {
                let target = 55.0 + 44.0 * rank as f64 / m as f64;
                let p = &mut w.programs[i];
                let k = cat as usize;
                p.last_grades[k] = p.grades[k];
                // A project under way holds the facilities grade where the
                // finished building puts it (item 2); a fall still creeps.
                let rise_now = cat == GradeCat::Facilities && building[i] && target > p.grades[k];
                p.grades[k] = if w.recording && !rise_now {
                    program::move_grade(p.grades[k], target, cat.speed(), false)
                } else {
                    target
                };
            }
        }
    }

    let today = w.today;
    super::following::day(w, today);
    // The pipeline and the head coach as gaps against the level (lane RW2).
    super::dev_gap::after_season(w);

    // --- NIL collectives and their warnings -------------------------------------------
    // The fever lifts the collective's money too, once the drives live
    // (Capital lane C3, CP9).
    let fevers = if super::capital::live(w) { super::capital::fever::all(w) } else { vec![0.0; w.programs.len()] };
    for i in 0..n {
        let win = if results[i].games() > 0 { results[i].win_pct() } else { 0.5 };
        let before = w.programs[i].collective.boosters();
        let mut rng: Rng = w.rng.fork();
        let athletic = program_earned(w, i);
        let heat = w.bars.college.get(i).and_then(|b| b.seasons.last()).filter(|m| m.year == year);
        let heat = heat.and_then(|m| m.heat).map_or(0.0, |h| hot_seat::bent(f64::from(h)));
        let walk = super::folk::boss::booster_push(w, i) + program::BOOSTER_HEAT * heat;
        let level = program::update_collective(
            &mut w.programs[i],
            win,
            year + 1,
            walk,
            fevers[i],
            athletic,
            &w.changes,
            &mut rng,
        );
        let p = &w.programs[i];
        // Collectives exist from July 2021 (11.5).
        if w.recording && level > 0 && p.division != Division::JUCO && super::ncaa::nil_era(year) {
            let change = (p.collective.boosters() / before.max(1.0) - 1.0) * 100.0;
            let name = p.name(w.options.names).to_string();
            let booster_left = p.collective.trend == NilTrend::BoosterLeft;
            w.news.extend(news::nil_warnings(year, i, &name, level, booster_left, change));
        }
    }
    // The college sports law's retention fund and cap, once it is signed.
    super::sports_act::settle(w, year + 1);
    // Where the power programs can't take every signee, by this season's
    // conferences (minor bug 104).
    w.overflow = super::overflow_by_state(&w.programs, year);
    for p in w.programs.iter_mut() {
        program::fade_pipelines(p, year);
        program::rebuild_footprint(p, &w.overflow, year);
        if w.recording {
            p.grade_history.push((year, p.grades));
            p.prestige_history.push((year, p.prestige));
        }
    }
}

/// Each program's facilities as recruits read them, and whether it has a
/// project under way (facilities lane item 2, Cain 2026-11-08): what stands
/// plus what its open projects add when they open. A project pulls
/// recruits from the day ground breaks, not years after it opens (Huml,
/// Pifer, Towle and Rode 2019: Power 5 classes rose in the two years before
/// a facility opened, not after).
pub fn facilities_reads(w: &World) -> (Vec<f64>, Vec<bool>) {
    let n = w.programs.len();
    let mut add = vec![0.0f64; n];
    let mut building = vec![false; n];
    for x in w.finance.projects.iter() {
        if let super::finance::Owner::College(p) = x.owner
            && p < n
            && x.kind == super::finance::ProjectKind::Facility
            && !x.done
        {
            add[p] += x.step as f64;
            // Seats and suites alone (a step of nothing) pull no recruits.
            building[p] |= x.step > 0.0;
        }
    }
    let reads = (0..n).map(|p| clamp(w.programs[p].facilities + add[p], 0.0, 1.0)).collect();
    (reads, building)
}

/// Ground breaks on a facility project: the facilities grade moves at once
/// to where the finished building will put it among the program's level
/// (the same 55-99 ranking as the yearly book, `update_programs`). It never
/// falls on the news; a fall still creeps at the steady pace.
pub fn facilities_grade_now(w: &mut World, p: usize) {
    if !w.recording || p >= w.programs.len() {
        return;
    }
    let (reads, _) = facilities_reads(w);
    let division = w.programs[p].division;
    let mut sorted: Vec<(f64, usize)> =
        (0..w.programs.len()).filter(|&i| w.programs[i].division == division).map(|i| (reads[i], i)).collect();
    sorted.sort_by(|a, b| a.0.same_cmp(&b.0));
    let m = sorted.len().max(2) - 1;
    if let Some(rank) = sorted.iter().position(|&(_, i)| i == p) {
        let target = 55.0 + 44.0 * rank as f64 / m as f64;
        let k = GradeCat::Facilities as usize;
        let g = &mut w.programs[p].grades[k];
        *g = g.max(target);
    }
}

/// What schools can see of each coach's teaching (note 15B): this year's
/// growth of every player he coached, against all players at the same level
/// and age. A high school head coach teaches every group; in college the
/// position coach counts most, then the coordinator, then the head coach.
/// One player's year: his group, his (level, age) cohort, his growth and the
/// coaches credited with their weights.
type TeachingRow = (usize, Group, (u8, u32), f64, [(Option<usize>, f64); 3]);

pub(crate) fn credit_teaching(w: &mut World) {
    if !w.recording {
        return;
    }
    let mut rows: Vec<TeachingRow> = Vec::new();
    let mut norm: BTreeMap<(u8, u32), (f64, f64)> = BTreeMap::new();
    // Your own team's players, for the season book (update 2, Q3): a pro
    // club's growth is read against the league's players his age too.
    let seat = super::folk::Team::seat(w);
    for (k, p) in w.people.iter().enumerate() {
        let Some(h) = p.player.history.last() else { continue };
        if h.age + 1 != p.player.age || h.performance.is_none() {
            continue;
        }
        let group = Group::of(h.position);
        let staff = match p.stage {
            Stage::HighSchool => [(w.high_schools[p.hs].coach, 1.0), (None, 0.0), (None, 0.0)],
            Stage::College => {
                let prog = &w.programs[p.college.unwrap_or(0)];
                let coord = if group.offense() { prog.oc } else { prog.dc };
                [(prog.position_coaches[group as usize], 1.0), (coord, 0.5), (prog.head_coach, 0.25)]
            }
            Stage::Pro if matches!(seat, Some(super::folk::Team::Nfl(_))) => [(None, 0.0), (None, 0.0), (None, 0.0)],
            _ => continue,
        };
        let key = (h.level as u8, h.age);
        let delta = h.overall - h.overall_start;
        let e = norm.entry(key).or_default();
        e.0 += delta;
        e.1 += 1.0;
        rows.push((k, group, key, delta, staff));
    }
    let mut grown: Vec<(usize, u8, f64)> = Vec::new();
    for (k, group, key, delta, staff) in rows {
        let (sum, n) = norm[&key];
        let residual = delta - sum / n;
        for (c, wt) in staff {
            if let Some(c) = c {
                let u = &mut w.coaches[c].units[group as usize];
                u.growth += wt * residual;
                u.seasons += wt;
            }
        }
        grown.push((k, group as u8, residual));
    }
    if w.career.is_some() {
        super::staff_read::note_season(w, &grown);
    }
}

/// Why a man a team hired after its last season leaves the day your career
/// starts there as its head coach (`held_for_you`).
pub(crate) const LET_GO_FOR_YOU: &str = "let go before the new head coach arrived";
/// Why a head coach a team hired after its last season leaves the day your
/// career starts there: it hired you instead, and owes him nothing.
pub(crate) const REPLACED_BEFORE_A_GAME: &str = "replaced before he coached a game";

/// Whether a man joined team `e` from outside after its last season ended
/// (Cain 2026-12-09): his job there began after the season (`Job::first`,
/// so a backdated starting staff never counts) and he wasn't on its staff
/// that season, in another seat or a junior post.
fn joined_since_the_season(w: &World, c: usize, e: Employer) -> bool {
    let cy = cycle_year(w);
    let co = &w.coaches[c];
    let Some(job) = co.job else { return false };
    if job.employer != e || job.first <= cy {
        return false;
    }
    let was_here = co.history.last().is_some_and(|s| s.employer == e && s.to >= cy)
        || co.junior.as_ref().is_some_and(|j| j.employer == e && j.until.is_some_and(|u| u >= cy));
    !was_here
}

/// The jobs your new team holds for you (Cain 2026-12-09: "postpone the
/// new hiring to when i start"). Your career's start is the team's change
/// of head coach, which a real school makes when its season ends, and no
/// staff job is filled between the old coach leaving and the new one's
/// start. So every man the team brought in from outside since its last
/// season (a head coach hired in December, the men he brought and anyone
/// hired under him or by the athletic director) leaves before you arrive,
/// with nothing owed by you, and his seat is yours to fill; the team's
/// searches under way end. The men who coached its last season stay until
/// you decide on them. A college or NFL team: a high school's coordinators
/// move on at your start anyway, and the other leagues aren't hired into
/// this way.
///
/// A start after spring ball (the summer start, `docs/design/summer-start.md`
/// gap 1) is no season's change: the head job empties the day you arrive,
/// and the men the old coach hired in the winter coached spring ball with
/// the players, so they are the holdovers you keep or let go, as at any
/// takeover. Only his searches end.
fn held_for_you(w: &mut World, e: Employer) {
    let roles: Vec<Role> = match e {
        Employer::College(_) => college_roles().collect(),
        Employer::Nfl(_) => nfl_roles().to_vec(),
        _ => return,
    };
    w.searches.retain(|s| s.opening.employer != e);
    if after_spring_ball(w) {
        return;
    }
    // The assistants first, so an interim for games still to play is one of
    // the men who coached them.
    for role in roles.into_iter().rev() {
        let Some(c) = holder(w, e, role) else { continue };
        if !joined_since_the_season(w, c, e) {
            continue;
        }
        leave(w, c, if role == Role::HeadCoach { REPLACED_BEFORE_A_GAME } else { LET_GO_FOR_YOU });
    }
}

/// Whether today falls between the start of this football year's spring
/// practice and the end of its regular season: a head coach change then is
/// no change between seasons, so the staff hired in the winter has already
/// coached the players (`held_for_you`).
pub(crate) fn after_spring_ball(w: &World) -> bool {
    w.today >= w.dates.spring_practice.0 && w.today <= w.dates.fbs_regular_end
}

/// You take a head coaching job (section 8, topic 2): the coach you replace
/// leaves into the market like any fired coach, you join the world as a
/// coach on the same scale as every other, with your ratings, reputation
/// and style, and his staff stays under contract until you decide; the
/// jobs the team filled from outside since its last season are held for
/// you (`held_for_you`).
/// Returns your coach id.
pub fn take_seat(w: &mut World, you: &super::seat::You, employer: Employer) -> usize {
    take_seat_as(w, you, Some(employer), Role::HeadCoach)
}

/// The same for any start (lane 10): a head job, an assistant's job (the
/// man who held it is let go into the market) or none at all.
pub fn take_seat_as(w: &mut World, you: &super::seat::You, employer: Option<Employer>, role: Role) -> usize {
    take_seat_with(w, you, employer, role, None)
}

/// The same, with the summer exit's reason for the man you replace already
/// read (the career's start reads it before it mixes the world's seed, so
/// the setup page's file and the takeover say the same).
pub(crate) fn take_seat_with(
    w: &mut World,
    you: &super::seat::You,
    employer: Option<Employer>,
    role: Role,
    exit: Option<&'static str>,
) -> usize {
    let tier = match employer {
        Some(Employer::HighSchool(_)) => CoachTier::HighSchool,
        Some(Employer::College(p)) => tier_of(w.programs[p].division),
        Some(Employer::Nfl(_)) | Some(Employer::Other(_)) => CoachTier::Nfl,
        None if you.ex_pro => CoachTier::Nfl,
        None => CoachTier::HighSchool,
    };
    if let Some(e) = employer
        && role == Role::HeadCoach
    {
        held_for_you(w, e);
    }
    if let Some(e) = employer
        && let Some(c) = holder(w, e, role)
    {
        // A college head coach who leaves between spring ball and the season
        // goes for a summer exit's reason (summer start, lane SS2): the
        // press and his buyout read it.
        let summer = role == Role::HeadCoach && interim::summer_takeover(w, e);
        if let (true, Employer::College(p)) = (summer, e) {
            let why = exit.unwrap_or_else(|| summer_why(w, c));
            summer_leave(w, p, c, why, None);
        } else {
            leave(w, c, if role == Role::HeadCoach { "fired" } else { "let go by the new staff" });
        }
    }
    let id = w.coaches.len();
    let mut c = generate_coach(id, you.name.clone(), you.ethnicity, tier, you.age, &mut w.rng);
    c.born = you.born;
    c.skill = super::coach::Skill::Yours(you.ability);
    c.contacts = you.contacts;
    // Your standing from your road, as the trade sees work at your level
    // (coach standing reads the résumé): the same standing where you start.
    c.reputation = seen_at(tier).up(you.reputation);
    c.renown = if you.renown > 0.0 { you.renown } else { (0.5 * you.reputation).max(2.0) };
    c.ex_pro = you.ex_pro;
    // What you played (C11): your position, how good you were, your
    // last season from your age; the college is set from your alma mater.
    if let Some(grade) = you.played {
        let g = you.came_up.unwrap_or(Group::LB);
        let pos = crate::positions::Position::ALL
            .iter()
            .copied()
            .find(|&p| Group::of(p) == g)
            .unwrap_or(crate::positions::Position::LB);
        let years = match grade {
            super::former::STAR => 11,
            super::former::PRO_BOWLER => 9,
            super::former::NFL_STARTER => 7,
            super::former::JOURNEYMAN => 4,
            _ => 0,
        };
        let last = (w.year - you.age as i32 + 22 + years).min(w.year - 1);
        let p = super::former::Played { pos, grade, div: Division::FBS as u8, college: None, last, former: None };
        c.fame = p.fame() * 0.99f64.same_powi((w.year - last).max(0));
        c.played = Some(p);
    } else {
        c.fame = 2.0;
    }
    c.home_state = Some(you.home_state);
    c.style_set = Some(you.style);
    c.yours = Some(you.yours);
    c.sportsmanship = 12.0;
    // You keep learning like any coach, to the edge of a long career.
    c.learning_ceiling = 20.0;
    // The position you played or the group you came up coaching (C5).
    if let Some(g) = you.came_up {
        c.came_up = g;
    }
    if let Role::PositionCoach(g) = role {
        c.came_up = g;
    }
    c.systems = super::systems::draw(id, c.came_up, c.measured().scheme, w.options.seed as u64);
    w.coaches.push(c);
    if let Some(e) = employer {
        hire(w, id, e, role);
    }
    // The school's coordinators are yours to keep or let go: they stay on
    // your staff from your first day (coaching careers gap 4,
    // `hs_assistants::held_over`).
    set_nfl_coaching(w);
    id
}

// ---------------------------------------------------------------------------
// Your side of the market (lane 10): the reads and moves `market` needs.
// ---------------------------------------------------------------------------

/// What a job pays a year: a high school job is the teaching salary and
/// the coaching stipend together.
pub(crate) fn pay_for(w: &World, e: Employer, r: Role) -> f64 {
    match e {
        Employer::HighSchool(s) => school::offer_pay(w, s),
        _ => salary(w, e, r),
    }
}

pub(crate) fn prestige_of(w: &World, e: Employer) -> f64 {
    employer_prestige(w, e)
}

/// Who holds a job now.
pub(crate) fn holder(w: &World, e: Employer, r: Role) -> Option<usize> {
    match e {
        Employer::HighSchool(s) => match r {
            Role::HeadCoach => w.high_schools[s].coach,
            Role::OffensiveCoordinator => w.high_schools[s].oc,
            Role::DefensiveCoordinator => w.high_schools[s].dc,
            Role::PositionCoach(_) => None,
        },
        Employer::College(p) => slot(&w.programs[p], r),
        Employer::Nfl(t) => nfl_slot(&w.nfl[t], r),
        Employer::Other(f) => super::pro::other::slot(w, f, r),
    }
}

/// Whether a job exists in the world and nobody holds it.
pub(crate) fn open_slot(w: &World, e: Employer, r: Role) -> bool {
    let real = match (e, r) {
        (Employer::HighSchool(_), Role::HeadCoach) => true,
        (Employer::HighSchool(_), _) => false,
        (Employer::Nfl(_), Role::PositionCoach(_)) => false,
        _ => true,
    };
    real && holder(w, e, r).is_none()
}

/// The college searches under way, with the day each decides.
pub(crate) fn searches(w: &World) -> Vec<(Employer, Role, crate::calendar::Date)> {
    w.searches
        .iter()
        .filter(|s| !super::sports_act::promised(w, s.opening.employer, s.opening.role))
        .map(|s| (s.opening.employer, s.opening.role, s.decide_on))
        .collect()
}

/// Seats nobody holds outside a search: a high school between carousels,
/// an NFL staff between its firing and its hire, a college staff job.
pub(crate) fn empty_seats(w: &World) -> Vec<(Employer, Role)> {
    let mut out = Vec::new();
    let cy = cycle_year(w);
    for p in 0..w.programs.len() {
        if !w.programs[p].plays(cy) && !w.programs[p].plays(cy + 1) {
            continue;
        }
        for role in college_roles() {
            if slot(&w.programs[p], role).is_none() {
                out.push((Employer::College(p), role));
            }
        }
    }
    for t in 0..w.nfl.len() {
        if !super::franchise::active_in(w, t, w.year) && !super::franchise::active_in(w, t, w.year + 1) {
            continue;
        }
        for role in nfl_roles() {
            if nfl_slot(&w.nfl[t], role).is_none() {
                out.push((Employer::Nfl(t), role));
            }
        }
    }
    for (s, school) in w.high_schools.iter().enumerate() {
        if school.coach.is_none() {
            out.push((Employer::HighSchool(s), Role::HeadCoach));
        }
    }
    // The other leagues' clubs playing this year or next (their carousel
    // fills the rest before camp).
    use super::pro::other as o;
    for k in 0..o::LEAGUE_COUNT as u8 {
        let mut teams = o::teams_in(k, w.year);
        teams.extend(o::teams_in(k, w.year + 1));
        teams.sort_unstable();
        teams.dedup();
        for fr in teams {
            for role in [Role::HeadCoach, Role::OffensiveCoordinator, Role::DefensiveCoordinator] {
                if o::slot(w, fr, role).is_none() {
                    out.push((Employer::Other(fr), role));
                }
            }
        }
    }
    out.retain(|&(e, r)| !market::offered(w, e, r) && !super::sports_act::promised(w, e, r));
    out
}

/// Fills a job now: the search works down its list without you.
pub(crate) fn fill_now(w: &mut World, e: Employer, r: Role, prestige: f64) {
    if !open_slot(w, e, r) {
        return;
    }
    let o = Opening { employer: e, role: r, prestige };
    let buzz = buzz_list(w);
    let mut moved = std::mem::take(&mut w.moved_cycle);
    let mut queue = Vec::new();
    fill_opening(w, o, &mut moved, &buzz, &mut queue);
    hire_all(w, queue, &mut moved, &buzz);
    w.moved_cycle = moved;
    set_nfl_coaching(w);
}

/// You take a job: you leave yours (it is filled the way any job is) and
/// start the new one.
pub(crate) fn take_job(w: &mut World, e: Employer, r: Role) {
    let Some(me) = market::me(w) else { return };
    let old = w.coaches[me].job;
    if old.is_some() {
        // What is settled at the old team is judged first (code oddity 29).
        super::folk::talks::leaving_for(w, super::folk::Team::from_employer(e));
        leave(w, me, "left for another job");
    }
    // A head job's searches end with your hire: its open seats are yours.
    if r == Role::HeadCoach {
        w.searches.retain(|s| s.opening.employer != e);
    }
    hire(w, me, e, r);
    w.moved_cycle.insert(me);
    if let Some(j) = old {
        market::passed_on(w, j.employer, j.role);
        let o = Opening { employer: j.employer, role: j.role, prestige: employer_prestige(w, j.employer) };
        let why = crate::world::pronoun::coach(w, me).say("his own choice");
        departure_news(w, me, j, Opening { employer: e, role: r, prestige: 0.0 }, &why);
        match j.employer {
            Employer::College(p) => {
                if j.role == Role::HeadCoach {
                    super::recruiting::decommit_after_firing(w, p);
                }
                schedule_search(w, o);
            }
            _ => fill_now(w, j.employer, j.role, o.prestige),
        }
    }
    set_nfl_coaching(w);
}

/// You step away from your job for your health (coach life CL1, your
/// doctor's push): your choice alone, never the world's.
pub(crate) fn step_away(w: &mut World) {
    let Some(me) = market::me(w) else { return };
    step_away_coach(w, me);
}

/// A coach steps away from his job for his health ([`roads::walk_away`]):
/// you by your own choice (coach life CL1), an AI coach after his doctor's
/// warning (lane CL7, `folk::coach_life`). An AI coach of 60 or more retires
/// for good; a younger one sits out the carousels until the next season
/// (`weigh_offer_at`) and comes back if a job wants him (Urban Meyer, who
/// stepped away in 2010 and was back in 2012; proposed, not confirmed).
pub(crate) fn step_away_coach(w: &mut World, c: usize) {
    if w.coaches[c].job.is_none() {
        return;
    }
    let done = !market::is_you(w, c) && w.coaches[c].age >= STEP_AWAY_RETIRES;
    roads::walk_away(w, c, super::folk::you::STEPPED_AWAY);
    if done {
        w.coaches[c].retired = true;
    }
}

/// The age from which an AI coach who steps away for his health retires
/// for good (lane CL7; the carousel's retirement age, proposed, not
/// confirmed).
pub const STEP_AWAY_RETIRES: u32 = 60;

// ---- Junior posts and high school coordinators (C36, C37) ----------------

/// A team's junior posts and how many of each (C36): a college's graduate
/// assistants (four at FBS and FCS, two below) and analysts (FBS two plus
/// one per $25M of budget, to twelve; one elsewhere); an NFL club's two
/// quality-control coaches. The counts are the drawn staffs' (proposed,
/// not confirmed).
pub(crate) fn junior_slots(w: &World, e: Employer) -> Vec<(super::coach::Post, usize)> {
    use super::coach::Post;
    match e {
        Employer::College(p) => {
            let prog = &w.programs[p];
            if !prog.plays(w.year) && !prog.plays(w.year + 1) {
                return Vec::new();
            }
            let fbs = prog.division == Division::FBS;
            let analysts = if fbs { (2.0 + budget_today(w, p) / 25.0e6).min(12.0) as usize } else { 1 };
            let gas = if fbs || prog.division == Division::FCS { 4 } else { 2 };
            vec![(Post::GradAssistant, gas), (Post::Analyst, analysts)]
        }
        // A club in its year before its first season (SK68) hires them too.
        Employer::Nfl(t)
            if super::franchise::active_in(w, t, w.year) || super::franchise::active_in(w, t, w.year + 1) =>
        {
            vec![(Post::QualityControl, 2)]
        }
        _ => Vec::new(),
    }
}

/// What a junior post pays a year, that year's dollars.
pub fn junior_pay(w: &World, e: Employer, post: super::coach::Post) -> f64 {
    use super::coach::Post;
    let top = match e {
        Employer::College(p) => matches!(w.programs[p].division, Division::FBS),
        _ => true,
    };
    let line = match post {
        Post::GradAssistant => {
            if top {
                25_000.0
            } else {
                15_000.0
            }
        }
        Post::Analyst => {
            if top {
                75_000.0
            } else {
                35_000.0
            }
        }
        Post::QualityControl => 100_000.0,
    };
    line * pay::year_index(w.year)
}

/// A new junior (C36): a young man a level below the job's coaches today,
/// often a former player just done (C11), with a learning ceiling that can
/// run well past where he starts (proposed, not confirmed: +1.5 on the
/// ceiling, give or take 1.5).
pub(crate) fn new_junior(w: &mut World, e: Employer, post: super::coach::Post, group: Option<Group>) -> usize {
    use super::coach::Post;
    let (tier, state, hc) = junior_tier(w, e);
    let (lo, hi) = match post {
        Post::GradAssistant => (22, 26),
        Post::Analyst => (24, 34),
        Post::QualityControl => (24, 31),
    };
    let age = w.rng.int(lo, hi) as u32;
    let want = Want { state, hc, group, ..Want::default() };
    let c = new_coach_for(w, tier, age, CoachPool::Entering, want);
    start_junior(w, c, e, post, group);
    c
}

/// The level a team's juniors are drawn at (a level below its coaches),
/// with its state and head coach for the former players it draws first.
fn junior_tier(w: &World, e: Employer) -> (CoachTier, Option<usize>, Option<usize>) {
    match e {
        Employer::College(p) => {
            let t = match w.programs[p].division {
                Division::FBS => CoachTier::Fcs,
                Division::FCS => CoachTier::SmallCollege,
                _ => CoachTier::HighSchool,
            };
            (t, Some(w.programs[p].state), w.programs[p].head_coach)
        }
        Employer::Nfl(t) => (CoachTier::Fbs, None, w.nfl[t].head_coach),
        _ => (CoachTier::HighSchool, None, None),
    }
}

/// A man new to coaching starts his junior post (C36): his learning
/// ceiling lifted, his name a few points lower than a coach's.
fn start_junior(w: &mut World, c: usize, e: Employer, post: super::coach::Post, group: Option<Group>) {
    use super::coach::Junior;
    let seed = w.options.seed as u64;
    let year = w.year;
    let shows = employer_seen(w, e).shows;
    let co = &mut w.coaches[c];
    let lift = 1.5 + 1.5 * super::season::key_normal(seed ^ 0x6A_C311, c as u64);
    co.learning_ceiling = clamp(co.learning_ceiling + lift, 1.0, 20.0);
    co.reputation = clamp(co.reputation - 4.0 * shows, 1.0, 20.0);
    let g = group.unwrap_or(co.came_up);
    co.junior = Some(Junior { employer: e, post, group: g, since: year, until: None });
}

/// A former player in coaching you hire into a junior post (C11, C36):
/// he becomes a coach the world keeps, at the level a new junior there is
/// drawn at.
pub(crate) fn former_junior(w: &mut World, k: usize, e: Employer, post: super::coach::Post, group: Group) -> usize {
    let (tier, _, _) = junior_tier(w, e);
    let c = super::former::to_coach(w, k, tier);
    start_junior(w, c, e, post, Some(group));
    c
}

/// A coach the world keeps you hire into a junior post (C36): he leaves
/// the job he has (or his junior post elsewhere) for it.
pub(crate) fn take_junior(w: &mut World, c: usize, e: Employer, post: super::coach::Post, group: Group) {
    use super::coach::Junior;
    if w.coaches[c].job.is_some() {
        leave(w, c, "left for another job");
    }
    let year = w.year;
    w.coaches[c].end_road();
    w.coaches[c].junior = Some(Junior { employer: e, post, group, since: year, until: None });
}

/// Ends a man's junior post today (you let him go): the players close to
/// him feel it, as they do any coach's leaving.
pub(crate) fn end_junior(w: &mut World, c: usize) {
    let year = w.year;
    let Some(j) = w.coaches[c].junior_now() else { return };
    if let Some(x) = w.coaches[c].junior.as_mut() {
        x.until = Some(year);
    }
    super::folk::bonds::coach_left(w, c, j.employer);
}

/// A team's junior posts still open (C36): its posts less the men in them.
pub fn junior_openings(w: &World, e: Employer) -> Vec<(super::coach::Post, usize)> {
    let held = juniors_of(w, e);
    junior_slots(w, e)
        .into_iter()
        .map(|(p, n)| {
            let have = held.iter().filter(|&&c| w.coaches[c].junior_now().is_some_and(|j| j.post == p)).count();
            (p, n.saturating_sub(have))
        })
        .filter(|x| x.1 > 0)
        .collect()
}

/// Fills every team's empty junior posts (C36).
pub(crate) fn fill_juniors(w: &mut World) {
    let mut have: HashMap<Employer, [usize; 3]> = HashMap::new();
    for c in live(w).filter(|c| !c.retired) {
        if let Some(j) = c.junior_now() {
            have.entry(j.employer).or_insert([0; 3])[j.post as usize] += 1;
        }
    }
    let teams: Vec<Employer> =
        (0..w.programs.len()).map(Employer::College).chain((0..w.nfl.len()).map(Employer::Nfl)).collect();
    for e in teams {
        for (post, n) in junior_slots(w, e) {
            let got = have.get(&e).map_or(0, |x| x[post as usize]);
            for _ in got..n {
                new_junior(w, e, post, None);
            }
        }
    }
}

/// A junior you let a new hire bring (C46, "an assistant he picks"): only
/// where a post is open or can be made. Returns whether he came.
pub(crate) fn bring_junior(w: &mut World, e: Employer, g: Group, boss: usize) -> bool {
    use super::coach::Post;
    let Some(post) = junior_slots(w, e).first().map(|x| x.0) else { return false };
    let c = new_junior(w, e, if matches!(e, Employer::Nfl(_)) { Post::QualityControl } else { post }, Some(g));
    w.coaches[c].mentor = Some(boss);
    true
}

/// The juniors on a team now.
pub fn juniors_of(w: &World, e: Employer) -> Vec<usize> {
    live(w).filter(|c| !c.retired && c.junior_now().is_some_and(|j| j.employer == e)).map(|c| c.id).collect()
}

/// The junior posts' year (C36), after the carousel: a graduate
/// assistant's two years end (an analyst post at home if one is open, else
/// he looks for a job); an analyst or quality-control coach moves on about
/// one year in six; a young man two years without a job leaves coaching;
/// empty posts fill (proposed, not confirmed: the rates).
fn junior_year(w: &mut World) {
    use super::coach::Post;
    let year = w.year;
    for c in 0..w.coaches.len() {
        let co = &w.coaches[c];
        if co.retired {
            continue;
        }
        if co.job.is_none()
            && co.junior_now().is_none()
            && co.age < 40
            && co.history.is_empty()
            && co.junior.is_some_and(|j| j.until.is_some_and(|u| year - u >= 2))
        {
            w.coaches[c].retired = true;
            continue;
        }
        let Some(j) = co.junior_now() else { continue };
        // A man you raised over his post's pay is that much less likely to
        // move on (proposed, not confirmed: the chance times his post's pay
        // over his).
        let kept = super::folk::staffing::junior_salary(w, c)
            .map_or(1.0, |s| (junior_pay(w, j.employer, j.post) / s.max(1.0)).min(1.0));
        let ends = match j.post {
            Post::GradAssistant => year - j.since >= 2,
            _ => {
                super::season::key_uniform(w.options.seed as u64 ^ 0x1A1_7EA2, (c as u64) << 16 ^ year as u64)
                    < 0.17 * kept
            }
        };
        // Your own post ends when you say so.
        if ends && !market::is_you(w, c) {
            w.coaches[c].junior.as_mut().unwrap().until = Some(year);
        }
    }
    // A finished graduate assistant stays on as an analyst where a post is open.
    let done: Vec<(usize, Employer, Group)> = live(w)
        .filter(|c| !c.retired && c.job.is_none())
        .filter_map(|c| {
            c.junior
                .filter(|j| j.until == Some(year) && j.post == Post::GradAssistant)
                .map(|j| (c.id, j.employer, j.group))
        })
        .collect();
    for (c, e, g) in done {
        let open = junior_slots(w, e).iter().find(|x| x.0 == Post::Analyst).map_or(0, |x| x.1);
        let have = juniors_of(w, e)
            .iter()
            .filter(|&&k| w.coaches[k].junior_now().is_some_and(|j| j.post == Post::Analyst))
            .count();
        if have < open && w.rng.chance(0.5) {
            w.coaches[c].junior =
                Some(super::coach::Junior { employer: e, post: Post::Analyst, group: g, since: year, until: None });
        }
    }
    analysts_from_the_street(w);
    fill_juniors(w);
}

/// Coaches let go from an FBS or NFL staff land off-field (minor bug 252):
/// the analyst posts at FBS programs are where most of them wait for the
/// next on-field job (Steve Sarkisian, Butch Jones and Mike Locksley were
/// Alabama analysts between jobs). The bigger programs call first, each
/// for the best-regarded man out of work since the last season, and he
/// takes it or waits (proposed, not confirmed: the chance he takes it).
pub(crate) fn analysts_from_the_street(w: &mut World) {
    use super::coach::Post;
    let year = w.year;
    let mine = market::me(w).and_then(|m| w.coaches[m].job.map(|j| j.employer));
    let mut free: Vec<usize> = live(w)
        .filter(|c| c.job.is_none() && c.junior_now().is_none() && !c.retired && c.age < 62)
        // A man on television, or taking the year off, has said no already.
        .filter(|c| !market::is_you(w, c.id) && !roads::on_air(w, c.id) && !roads::sitting_out(w, c.id))
        .filter(|c| {
            c.history.last().is_some_and(|s| {
                s.to >= year - 1
                    && match s.employer {
                        Employer::College(p) => w.programs[p].division == Division::FBS,
                        Employer::Nfl(_) => true,
                        _ => false,
                    }
            })
        })
        .map(|c| c.id)
        .collect();
    // Each decides once whether he'd take an off-field job this year.
    free.retain(|_| w.rng.chance(0.6));
    if free.is_empty() {
        return;
    }
    free.sort_by(|&a, &b| w.coaches[b].reputation.same_cmp(&w.coaches[a].reputation));
    let mut have: HashMap<usize, usize> = HashMap::new();
    for c in live(w).filter(|c| !c.retired) {
        if let Some(j) = c.junior_now()
            && j.post == Post::Analyst
            && let Employer::College(p) = j.employer
        {
            *have.entry(p).or_default() += 1;
        }
    }
    let mut programs: Vec<usize> = (0..w.programs.len())
        .filter(|&p| w.programs[p].division == Division::FBS && Some(Employer::College(p)) != mine)
        .collect();
    programs.sort_by(|&a, &b| w.programs[b].prestige.same_cmp(&w.programs[a].prestige));
    for p in programs {
        let open = junior_slots(w, Employer::College(p))
            .iter()
            .find(|x| x.0 == Post::Analyst)
            .map_or(0, |x| x.1)
            .saturating_sub(have.get(&p).copied().unwrap_or(0));
        for _ in 0..open {
            let c = free.remove(0);
            let g = match w.coaches[c].history.last().map(|s| s.role) {
                Some(Role::PositionCoach(g)) => g,
                _ => w.coaches[c].came_up,
            };
            w.coaches[c].junior = Some(super::coach::Junior {
                employer: Employer::College(p),
                post: Post::Analyst,
                group: g,
                since: year,
                until: None,
            });
            *have.entry(p).or_default() += 1;
            if free.is_empty() {
                return;
            }
        }
    }
}

/// A new high school coordinator (C37) at a school's level, a former
/// player from the state where the world has one.
pub(crate) fn new_hs_coordinator(w: &mut World, s: usize, role: Role, age: u32) -> usize {
    let state = w.high_schools[s].state;
    let off = role == Role::OffensiveCoordinator;
    let want = Want { state: Some(state), hc: w.high_schools[s].coach, ..Want::default() };
    let c = new_coach_for(w, CoachTier::HighSchool, age, CoachPool::HighSchool(state), want);
    // He came up on his side of the ball.
    if w.coaches[c].came_up.offense() != off {
        let co = &mut w.coaches[c];
        co.came_up = if off { Group::QB } else { Group::DB };
        let teaching = co.measured().teaching;
        let best = Group::ALL
            .iter()
            .copied()
            .filter(|g| g.offense() == off && *g != Group::Specialists)
            .max_by(|a, b| teaching[*a as usize].same_cmp(&teaching[*b as usize]));
        if let Some(b) = best {
            co.came_up = b;
        }
    }
    // A coordinator sits below the head coach in standing (as far as the
    // trade sees high schools).
    let co = &mut w.coaches[c];
    co.reputation = clamp(co.reputation - 1.5 * seen_at(CoachTier::HighSchool).shows, 1.0, 20.0);
    hire(w, c, Employer::HighSchool(s), role);
    c
}

/// A world file from before lane 18 (C36, C37): fill the junior posts and
/// every AI high school's coordinators, as a new world has them.
pub fn ensure_lane18(w: &mut World) {
    if w.coaches.iter().any(|c| c.junior.is_some()) {
        return;
    }
    let seat = w.seat_school();
    for s in 0..w.high_schools.len() {
        if Some(s) == seat || w.high_schools[s].coach.is_none() {
            continue;
        }
        for role in [Role::OffensiveCoordinator, Role::DefensiveCoordinator] {
            let have = if role == Role::OffensiveCoordinator { w.high_schools[s].oc } else { w.high_schools[s].dc };
            if have.is_none() {
                let age = w.rng.int(24, 60) as u32;
                let c = new_hs_coordinator(w, s, role, age);
                let j = w.coaches[c].job.as_mut().unwrap();
                j.since = w.year - w.rng.int(0, 8);
                j.first = 0;
            }
        }
    }
    fill_juniors(w);
}

/// What a head coach's search adds for a man of his own tree, in the points
/// a search scores men in (note 2; proposed, not confirmed).
const OWN_TREE: f64 = 1.5;

/// How often a high school head coach hires the coach out of work he likes
/// best, rather than a new man from his classrooms, and how often when that
/// coach learned under him (proposed, not confirmed).
const CALLS_FREE: f64 = 0.6;
const CALLS_HIS_OWN: f64 = 0.85;

/// The high school staffs' year (C37), after the carousel: a new head
/// coach keeps each coordinator half the time; about one coordinator in
/// twelve moves on; every empty seat is filled by the head coach from the
/// state's coaches out of work who coached that side at a high school or a
/// small college, else a new man (proposed, not confirmed: the rates). He
/// calls the men who live a drive away and the men who learned under him
/// first, as college and NFL head coaches call their own tree
/// ([`OWN_TREE`]), and the rest of the state when there are none. Your own
/// school's staff is yours.
pub(crate) fn hs_staff_year(w: &mut World) {
    let year = w.year;
    let seat = w.seat_school();
    let seed = w.options.seed as u64;
    // Your own staff's spring: who retires or steps away (coaching careers
    // gap 4); you hire for yourself.
    super::hs_assistants::year(w);
    for s in 0..w.high_schools.len() {
        if Some(s) == seat {
            continue;
        }
        let new_head = w.high_schools[s].coach.and_then(|c| w.coaches[c].job).is_some_and(|j| j.since >= year);
        for slot in [w.high_schools[s].oc, w.high_schools[s].dc].into_iter().flatten() {
            let u = super::season::key_uniform(seed ^ 0x0045_C00D, (slot as u64) << 16 ^ year as u64);
            if new_head && u < 0.5 {
                leave(w, slot, "let go by the new head coach");
            } else if u > 1.0 - 1.0 / 12.0 {
                // He teaches; he isn't another school's man this spring.
                leave(w, slot, "stepped away");
                teachers::after(w, slot, "stepped away");
            }
        }
    }
    // Who's out of work, by state, for the head coaches to call.
    let mut free: HashMap<usize, Vec<usize>> = HashMap::new();
    let looking = |c: &&Coach| c.job.is_none() && c.junior_now().is_none() && !c.retired && c.age < 62;
    for c in live(w).filter(looking).filter(|c| !roads::sitting_out(w, c.id)) {
        let last = c.history.last();
        let fits = last.is_some_and(|l| match l.employer {
            Employer::HighSchool(_) => true,
            Employer::College(p) => !matches!(w.programs[p].division, Division::FBS | Division::FCS),
            _ => false,
        });
        if fits && let Some(st) = last.and_then(|l| employer_state(w, l.employer)) {
            free.entry(st).or_default().push(c.id);
        }
    }
    for s in 0..w.high_schools.len() {
        if Some(s) == seat || w.high_schools[s].coach.is_none() {
            continue;
        }
        let state = w.high_schools[s].state;
        // A public school's coordinators teach there (minor bug 242): a man
        // who has only coached in college holds no teaching certificate.
        let public = !w.high_schools[s].private;
        for role in [Role::OffensiveCoordinator, Role::DefensiveCoordinator] {
            let empty = match role {
                Role::OffensiveCoordinator => w.high_schools[s].oc.is_none(),
                _ => w.high_schools[s].dc.is_none(),
            };
            if !empty {
                continue;
            }
            let off = role == Role::OffensiveCoordinator;
            // A school in your state may call one of your men first.
            if let Some(i) = super::hs_assistants::wanted(w, s, off) {
                super::hs_assistants::hired_away(w, i, s, off);
                continue;
            }
            let hc = w.high_schools[s].coach;
            let his_man = |w: &World, c: usize| w.coaches[c].mentor.is_some() && w.coaches[c].mentor == hc;
            let mut list: Vec<usize> = free.get(&state).map_or(Vec::new(), |list| {
                list.iter()
                    .copied()
                    .filter(|&c| w.coaches[c].job.is_none() && w.coaches[c].came_up.offense() == off)
                    .filter(|&c| {
                        !public || w.coaches[c].history.iter().any(|h| matches!(h.employer, Employer::HighSchool(_)))
                    })
                    .collect()
            });
            let first: Vec<usize> = list
                .iter()
                .copied()
                .filter(|&c| his_man(w, c) || !moves::moves_house(w, c, Employer::HighSchool(s)))
                .collect();
            if !first.is_empty() {
                list = first;
            }
            let pick = list.into_iter().max_by(|&a, &b| {
                // As a high school head coach sees him.
                let k = |c: usize| {
                    hs_standing(w, c)
                        + 3.0 * super::season::key_normal(seed ^ 0x45F1 ^ s as u64, c as u64)
                        + if his_man(w, c) { OWN_TREE } else { 0.0 }
                };
                k(a).same_cmp(&k(b)).then(b.cmp(&a))
            });
            let mine = pick.is_some_and(|c| his_man(w, c));
            match pick {
                Some(c) if w.rng.chance(if mine { CALLS_HIS_OWN } else { CALLS_FREE }) => {
                    if let Some(l) = free.get_mut(&state) {
                        l.retain(|&x| x != c);
                    }
                    hire(w, c, Employer::HighSchool(s), role);
                }
                _ => {
                    let age = w.rng.int(24, 50) as u32;
                    new_hs_coordinator(w, s, role, age);
                }
            }
        }
    }
    junior_year(w);
}
