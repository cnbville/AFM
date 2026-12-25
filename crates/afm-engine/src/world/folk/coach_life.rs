//! AI coaches' lives (coach life lane CL7, `docs/design/coach-life.md`,
//! answer 5; Cain, 2026-12-05: "agree on all"): the parts of a coach's
//! life that change the world run for every AI head coach and coordinator
//! on the same rules as yours (`you.rs`), with his drawn family
//! (`life::family`) and never a stored partner, to save memory on an 8 GB
//! Mac.
//!
//! - **Stress** (`Strain`, kept on his working part): where it settles is
//!   your rule (`you::settles`): the job's weight by level and role, more
//!   in season, losing, and his seat going hot (his last two seasons
//!   against what was expected and a seat gone hot in public: the boss's
//!   faith in an AI man). It moves 30% of the way a week, a loss adds 0.06
//!   and a win takes 0.03 off, and his household eases it or weighs on it
//!   as yours does (`you::stress_step`, `you::home_pull`).
//! - **Health** (`health_week`): the weekly roll reads the stress he has
//!   carried over the last 12 weeks, his age and his temper (you have no
//!   hidden traits; he does): a few days off, weeks of leave, or his
//!   doctor's warning, in your shares (`you::health_risk`,
//!   `you::episode_kind`). Out, his staff's best man has his games and the
//!   other coordinator or the head coach calls his side (`you::away`,
//!   `you::head_for`, `season::play_caller`).
//! - **The warning** (`warning`): a few days in the hospital, then he
//!   decides as a man of his age and makeup would, the people at home in
//!   the room: the rest of the season off, coaching on, or stepping down
//!   (`staff::step_away_coach`).
//! - **His household** (`household`): his drawn family, and how his moves
//!   have treated it, replayed from his stints on your household's sizes
//!   (`market::move_family`: a move costs it 0.2, 0.15 more with a teenager
//!   at home and 0.15 less going home; each year in one place gives 0.06
//!   back). The house moves when a job is past a drive from it, in the same
//!   state too (`staff::moves`).
//! - **His family on a move** (`family_pull`): a teenager's last years of
//!   high school, a wife whose work doesn't move or who has built a life
//!   where they are, a household still settling in, children who live with
//!   their mother, each by the miles: nothing for a job he can drive to.
//!   Read by every offer he weighs (`staff::weigh_offer`, a
//!   new head coach bringing his staff, your own offers in
//!   `hiring::weigh`).
//!
//! Nothing here reads or moves a coach's ratings. Every size is Claude's,
//! proposed, not confirmed, unless a source is named.

use super::Team;
use super::you;
use super::your_people::{self as yp, Work};
use crate::calendar::{Date, Loudness};
use crate::rng::Rng;
use crate::world::World;
use crate::world::coach::{Coach, Employer, Job, Role};
use crate::world::data::Division;
use crate::world::staff::moves;

/// An AI coach's stress (lane CL7), kept on his working part
/// (`coach::Work::strain`): the reading, the last weeks' readings for the
/// stress he has carried, and his team's record at the last turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Strain {
    /// Set once his first week turned.
    pub set: bool,
    /// 0-1: how much the job weighs on him.
    pub stress: f32,
    /// The last `you::BUILT_WEEKS` readings as each week ended, in 250ths,
    /// as a ring: the first `filled` hold readings, `next` is the oldest
    /// once it is full.
    pub weeks: [u8; you::BUILT_WEEKS],
    pub filled: u8,
    pub next: u8,
    /// The team the record below is his team's at (a job change starts
    /// it again).
    pub at: Option<Employer>,
    /// His team's season record at the last turn (wins, losses).
    pub seen: (u8, u8),
    /// His team's games two turns back: a game since then is a game in the
    /// last two weeks (in season, as yours reads it).
    pub before: u8,
}

impl Strain {
    /// The stress he has carried (lane CL5's rule): the kept weeks'
    /// readings and today's, averaged.
    pub fn carried(&self) -> f32 {
        let n = self.filled as usize;
        let past: f32 = self.weeks[..n].iter().map(|&x| x as f32 / 250.0).sum();
        (past + self.stress) / (n + 1) as f32
    }

    /// Keeps this week's reading.
    pub(crate) fn keep(&mut self) {
        self.weeks[self.next as usize] = (self.stress.clamp(0.0, 1.0) * 250.0).round() as u8;
        self.next = (self.next + 1) % you::BUILT_WEEKS as u8;
        self.filled = (self.filled + 1).min(you::BUILT_WEEKS as u8);
    }
}

// ---------------------------------------------------------------------------
// Sizes (Claude's, proposed, not confirmed).

/// The warning: his chance of stepping down at 50, a year older or younger
/// (`STEP_AGE`), with the people at home in the room (`STEP_HOME`), and
/// ambition's pull the other way (`STEP_DRIVE`, at an ambition of 20 or 0).
pub const STEP_BASE: f64 = 0.12;
pub const STEP_AGE: f64 = 0.015;
pub const STEP_HOME: f64 = 0.08;
pub const STEP_DRIVE: f64 = 0.1;
/// Of the rest, the share who take the rest of the season off (more for a
/// man of little ambition); the others coach on.
pub const REST_SHARE: f64 = 0.55;
/// Coaching on against his doctor's advice weighs on him.
pub const COACH_ON: f32 = 0.05;
/// A few days in the hospital first (as yours: chest pains, home 5 days).
pub const HOSPITAL_DAYS: i32 = 5;

/// What his family weighs on a move that takes it from its house
/// (`staff::moves`, all of it from 75 miles), in the prestige points an offer is weighed in (`staff::weigh_offer`): a child
/// at home who'd be a junior or senior in high school, a sophomore, one
/// starting high school; a wife who has lived there four years or
/// more (`ROOTED_YEARS`); her work that doesn't move (`Work::travels`); a
/// household not settled since the last move (its mood under
/// `UNSETTLED_MOOD`); his children living with their mother. Sized
/// against an offer's money: the hardest of them about what a 50% raise
/// is worth to him (0.05 x ln 1.5), all of them together about doubling
/// his pay.
pub const TEEN_LAST: f64 = 0.02;
pub const TEEN_SOPHOMORE: f64 = 0.012;
pub const TEEN_START: f64 = 0.006;
pub const ROOTED: f64 = 0.008;
pub const ROOTED_YEARS: i32 = 4;
pub const WORK_STAYS: f64 = 0.008;
pub const UNSETTLED: f64 = 0.004;
pub const UNSETTLED_MOOD: f32 = 0.4;
pub const KIDS_AWAY: f64 = 0.006;

/// A single father's children, on lane CL2's shares (`your_people::custody`:
/// a father has them home 14% of the time, shared 30%, with their mother
/// 56%).
const FATHER_HOME: f64 = 0.14;
const FATHER_SHARED: f64 = 0.30;

// ---------------------------------------------------------------------------
// Who carries it.

/// An AI head coach or coordinator in a job: the men whose absence the
/// games read (the weekly roll's men since topic 13).
fn carries(co: &Coach, c: usize, you: Option<usize>) -> Option<Job> {
    if Some(c) == you {
        return None;
    }
    let job = co.job?;
    matches!(job.role, Role::HeadCoach | Role::OffensiveCoordinator | Role::DefensiveCoordinator).then_some(job)
}

/// AI coach `c` is out on his doctor's orders today (`Lives::out`).
pub(crate) fn out(w: &World, c: usize) -> bool {
    let today = w.today;
    w.folk.life.out.iter().any(|x| x.0 as usize == c && x.1 > today)
}

/// The day an AI coach out on his doctor's orders is back, if he is out.
pub fn back_on(w: &World, c: usize) -> Option<Date> {
    let today = w.today;
    w.folk.life.out.iter().find(|x| x.0 as usize == c && x.1 > today).map(|x| x.1)
}

// ---------------------------------------------------------------------------
// His household.

/// The state his family lives in for a job in `year`: a college's or a high
/// school's, an NFL club's in that year's era (a franchise that moved);
/// none for another league's club, whose coaches keep the family home and
/// go for the season (`market::family_words`).
fn place(w: &World, e: Employer, year: i32) -> Option<usize> {
    match e {
        Employer::Nfl(t) => {
            let code = crate::world::franchise::era_in(w, t, year)?.state;
            w.states.iter().position(|s| *s.code == *code)
        }
        Employer::Other(_) => None,
        e => crate::world::staff::state_of(w, e),
    }
}

/// A coach's household as the world draws it (lane CL7): his drawn family
/// (`life::family`), where his children live, his wife's work, and how
/// his moves have treated them, replayed from his stints.
#[derive(Clone, Debug, Default)]
pub struct Household {
    pub married: bool,
    /// His children's birth years.
    pub kids: Vec<i32>,
    /// A single father's children live with him all or half the time.
    pub with_him: bool,
    /// 0-1: how the household feels about where it is (your household's
    /// rules: `FamilyLife::mood`).
    pub mood: f32,
    /// The state the family lives in, the job its house is near, and the
    /// year it came there.
    pub state: Option<usize>,
    pub near: Option<Employer>,
    pub since: i32,
    /// The times his work moved the family.
    pub moves: u32,
    /// His wife's work, when she works.
    pub work: Option<Work>,
}

impl Household {
    /// A child born in `born` lives at home in `year`: 18 or under, his
    /// and his wife's or with him all or half the time.
    pub fn at_home(&self, born: i32, year: i32) -> bool {
        (0..=18).contains(&(year - born)) && (self.married || self.with_him)
    }
    /// Someone lives with him in `year`: his wife, or a child at home.
    pub fn lives_with(&self, year: i32) -> bool {
        self.married || self.kids.iter().any(|&b| self.at_home(b, year))
    }
}

/// His wife and children as the year `year` had them: married from the
/// age his drawn family says (before 30 at 45%, from 30 at 84%), and the
/// children born by then.
fn married_in(w: &World, c: usize, year: i32) -> bool {
    let co = &w.coaches[c];
    let age = co.age as i32 - (w.year - year);
    let u = super::roll(w, 0xFA111 ^ c as u64, 1);
    u < if age >= 30 { 0.84 } else { 0.45 }
}

/// The state a job in `year` keeps his family in (the world measure reads
/// it): a college's or a high school's, an NFL club's in that year's era;
/// none for another league's club.
pub fn family_state(w: &World, e: Employer, year: i32) -> Option<usize> {
    place(w, e, year)
}

/// His household now (lane CL7).
pub fn household(w: &World, c: usize) -> Household {
    let (married, kids) = super::life::family(w, c);
    let co = &w.coaches[c];
    let mut r = Rng::new((super::roll(w, 0xC17_0000 ^ c as u64, 7) * u32::MAX as f64) as u32);
    // A single father's children (lane CL2's custody shares).
    let u = r.next();
    let with_him = u < FATHER_HOME + FATHER_SHARED;
    // His wife at work (lane CL2: 70% of wives work) and what she does.
    let work = if yp::works(true, &mut r) { Some(yp::work_for(true, &mut r)) } else { None };
    let mut h =
        Household { married, kids, with_him, mood: 0.62, state: None, near: None, since: w.year, moves: 0, work };
    // Each house his work moved the family to (`moves::houses`). Another
    // league's season doesn't move it (`market::family_words`).
    let home = co.home_state;
    moves::houses(w, c, |house| {
        let (to, from) = (Some(house.spot.state), house.since);
        if h.state.is_none() {
            // The first place: settled at home, else just moved.
            h.mood = if home.is_none() || to == home { 0.62 } else { 0.5 };
        } else {
            // Years in one place settle a household.
            let years = from - h.since;
            if years > 0 {
                h.mood = (h.mood + 0.06 * years as f32).min(0.95);
            }
            // A move costs a household that moves: more with a teenager at
            // home, less going home.
            let had = married_in(w, c, from) || h.kids.iter().any(|&b| b <= from && h.at_home(b, from));
            if had {
                let teen = h.kids.iter().any(|&b| (14..=17).contains(&(from - b)) && h.at_home(b, from));
                let going_home = home.is_some() && to == home && h.state != home;
                h.mood = (h.mood - 0.2 - if teen { 0.15 } else { 0.0 } + if going_home { 0.15 } else { 0.0 })
                    .clamp(0.05, 1.0);
                h.moves += 1;
            }
        }
        h.state = to;
        h.near = Some(house.job);
        h.since = from;
    });
    let years = w.year - h.since;
    if years > 0 {
        h.mood = (h.mood + 0.06 * years as f32).min(0.95);
    }
    h
}

/// What his family weighs on a job at `to` (lane CL7), in prestige points,
/// with why in words, by how much of its life the move uproots
/// (`moves::uproots`): nothing when the job doesn't move the family (he can
/// drive to it, another league's season, or he is out of work and wants
/// one).
pub(crate) fn family_pull(w: &World, c: usize, to: Employer) -> Vec<(f64, String)> {
    if !pull_on() {
        return Vec::new();
    }
    family_parts(w, c, to)
}

/// [`family_pull`] whatever the measure's switch says.
fn family_parts(w: &World, c: usize, to: Employer) -> Vec<(f64, String)> {
    let co = &w.coaches[c];
    if co.job.is_none() || matches!(to, Employer::Other(_)) {
        return Vec::new();
    }
    let u = moves::uproots(w, c, to);
    if u <= 0.0 || place(w, to, w.year).is_none() {
        return Vec::new();
    }
    let h = household(w, c);
    let year = w.year;
    let mut out = Vec::new();
    // The child at home closest to graduating, if one is in high school or
    // starts it in the fall (the move comes in the summer).
    let teen =
        h.kids.iter().filter(|&&b| h.at_home(b, year)).map(|&b| year - b).filter(|a| (14..=17).contains(a)).max();
    match teen {
        Some(16 | 17) => out.push((
            -TEEN_LAST,
            format!("he has a {} in high school", if teen == Some(16) { "junior" } else { "senior" }),
        )),
        Some(15) => out.push((-TEEN_SOPHOMORE, "he has a sophomore in high school".to_string())),
        Some(_) => out.push((-TEEN_START, "a child of his starts high school in the fall".to_string())),
        None => {}
    }
    if h.married {
        if year - h.since >= ROOTED_YEARS {
            // Their town when the job is in the same state, else the state.
            let state = h.state.and_then(|s| w.states.get(s)).map(|s| super::facts::state_name(&s.code).to_string());
            let town = h.near.filter(|_| h.state == place(w, to, year)).and_then(|e| moves::town(w, e, h.since));
            let place = town.or(state).unwrap_or_else(|| "their town".into());
            out.push((-ROOTED, format!("his wife has built a life in {place}")));
        }
        if h.work.is_some_and(|j| !j.travels()) {
            out.push((-WORK_STAYS, "his wife's work doesn't move".to_string()));
        }
        if h.mood < UNSETTLED_MOOD && h.moves > 0 {
            out.push((-UNSETTLED, "his family hasn't settled since the last move".to_string()));
        }
    } else if !h.with_him && h.kids.iter().any(|&b| (0..=17).contains(&(year - b))) {
        out.push((-KIDS_AWAY, "a move puts him farther from his children".to_string()));
    }
    for part in &mut out {
        part.0 *= u;
    }
    out
}

// ---------------------------------------------------------------------------
// Stress.

/// His team's season record now: this season's games, while it is the
/// season under way or once it is done.
fn season_record(w: &World, e: Employer) -> (u32, u32) {
    let r = match e {
        Employer::College(p) => w.college.as_ref().and_then(|s| s.results.get(p)).map(|r| (r.wins, r.losses)),
        Employer::Nfl(t) => {
            w.nfl_season.as_ref().filter(|s| s.started).and_then(|s| Some((*s.wins.get(t)?, *s.losses.get(t)?)))
        }
        Employer::HighSchool(s) => w.hs_season.as_ref().and_then(|h| h.results.get(s)).map(|r| (r.wins, r.losses)),
        Employer::Other(f) => crate::world::pro::other::record_of(w, f)
            .filter(|(y, _)| *y == w.year)
            .map(|(_, r)| (r.w as u32, r.l as u32)),
    };
    r.unwrap_or((0, 0))
}

/// His team's season opens within two weeks (your rule's "plays in the
/// next two weeks"): its level's first game, or its state's for a high
/// school. Another league's teams read only the games they played.
fn opener_near(w: &World, e: Employer, d: Date) -> bool {
    let first = match e {
        Employer::College(_) => w.dates.cfb_weeks.first().copied(),
        Employer::Nfl(_) => Some(w.dates.nfl_kickoff),
        Employer::HighSchool(s) => w
            .hs_season
            .as_ref()
            .and_then(|h| h.states.get(w.high_schools[s].state))
            .and_then(|st| st.weeks.first().copied()),
        Employer::Other(_) => None,
    };
    first.is_some_and(|f| f >= d && d.days_to(f) <= 14)
}

/// An NFL club still alive in the playoffs.
fn nfl_alive(w: &World, e: Employer) -> bool {
    let Employer::Nfl(t) = e else { return false };
    w.nfl_season.as_ref().is_some_and(|s| s.booked && s.champion.is_none() && s.alive.iter().any(|a| a.contains(&t)))
}

/// His seat (the boss's faith in an AI man): how he reads it himself
/// (`hot_seat::feel`), and whether it has gone hot in public
/// (`hot_seat::on`, the one store every reader asks).
fn seat(w: &World, c: usize, _job: Job) -> (f32, bool) {
    let s = crate::world::staff::hot_seat::feel(w, c) as f32;
    (s, crate::world::staff::hot_seat::on(w, c))
}

/// Sunday night: every AI head coach's and coordinator's week turns on
/// your rules (`you::week_turns`): his team's results, the season, his
/// seat and his household move his stress, and the week is kept.
pub(crate) fn week(w: &mut World, d: Date) {
    use rayon::prelude::*;
    let you = w.career.as_ref().map(|k| k.coach);
    let year = w.year;
    let turns: Vec<(usize, Strain)> = (0..w.coaches.len())
        .into_par_iter()
        .with_min_len(512)
        .filter_map(|c| {
            let co = &w.coaches[c];
            let job = carries(co, c, you)?;
            let mut s = co.strain;
            let rec = season_record(w, job.employer);
            let games = rec.0 + rec.1;
            let seen = (s.seen.0 as u32, s.seen.1 as u32);
            // His first turn, or his first at a new team: the record is
            // only where his next week's results start from.
            let first = !s.set || s.at != Some(job.employer);
            // A new season: last turn's record was the old one.
            let fresh = !first && games < seen.0 + seen.1;
            let (w0, l0) = if first {
                rec
            } else if fresh {
                (0, 0)
            } else {
                seen
            };
            let before = if first {
                games
            } else if fresh {
                0
            } else {
                s.before as u32
            };
            let season = games > before || opener_near(w, job.employer, d) || nfl_alive(w, job.employer);
            let (faith, hot) = seat(w, c, job);
            let target = you::settles(w, job, season, rec, faith, hot, out(w, c));
            let h = household(w, c);
            let pull = you::home_pull(h.mood, !h.lives_with(year));
            if s.set {
                s.stress = you::stress_step(s.stress, target, pull, rec.0.saturating_sub(w0), rec.1.saturating_sub(l0));
            } else {
                s.set = true;
                s.stress = target;
            }
            s.keep();
            s.before = if first {
                games
            } else if fresh {
                0
            } else {
                seen.0 + seen.1
            }
            .min(255) as u8;
            s.at = Some(job.employer);
            s.seen = (rec.0.min(255) as u8, rec.1.min(255) as u8);
            Some((c, s))
        })
        .collect();
    for (c, s) in turns {
        w.coaches[c].strain = s;
    }
}

/// The stress he has carried, for the roll: the kept weeks and today's,
/// or before his first week turned (a world from before this lane) the
/// job's own weight.
pub(crate) fn carried(w: &World, co: &Coach, job: Job) -> f32 {
    if co.strain.set { co.strain.carried() } else { you::job_weight(w, job.employer) * you::role_share(job.role) }
}

// ---------------------------------------------------------------------------
// Health.

/// Friday: the weekly roll for every AI head coach and coordinator not out
/// already (topic 13's rules, as yours: `you::health_week`), on the stress
/// he has carried, his age and his temper.
pub(crate) fn health_week(w: &mut World, d: Date) {
    use rayon::prelude::*;
    let you = w.career.as_ref().map(|k| k.coach);
    // Keyed rolls: found on all cores, in coach order (world speed lane).
    let hits: Vec<(usize, u8)> = (0..w.coaches.len())
        .into_par_iter()
        .with_min_len(1024)
        .filter_map(|c| {
            let co = &w.coaches[c];
            let job = carries(co, c, you)?;
            if out(w, c) {
                return None;
            }
            let stress = carried(w, co, job) as f64;
            let temper = (co.personality.temper - 10.0).max(0.0) / 10.0;
            let risk = you::health_risk(co.age as f64, stress) + 0.002 * temper;
            if super::roll(w, 0xC0A1 ^ d.0 as u64, c as u64) >= risk / 52.0 {
                return None;
            }
            let u = super::roll(w, 0xC0A2 ^ d.0 as u64, c as u64);
            Some((c, you::episode_kind(u, stress)))
        })
        .collect();
    for (c, kind) in hits {
        episode(w, c, d, kind);
    }
}

/// An AI coach's episode (`you::episode_kind`): 0 a few days off, 1 weeks
/// of leave, 2 his doctor's warning.
pub(crate) fn episode(w: &mut World, c: usize, d: Date, kind: u8) {
    let age = w.coaches[c].age;
    match kind {
        0 => log(w, c, d, "was hospitalized with exhaustion and missed a few days", Some(d.add(5)), false),
        1 => {
            let days = 28 + (super::roll(w, 0xC0A3 ^ d.0 as u64, c as u64) * 28.0) as i32;
            let what = if age >= 50 { "is on medical leave after a heart procedure" } else { "is on medical leave" };
            log(w, c, d, what, Some(d.add(days)), false);
        }
        _ => warning(w, c, d),
    }
}

/// His doctor's warning: chest pains put him in the hospital for a few
/// days, and the doctor tells him the job is putting his health at risk.
/// He answers as a man of his age and makeup would (`answer`). Any answer
/// is serious: it moves him toward retiring at the season's end
/// (`life::retire_push`).
fn warning(w: &mut World, c: usize, d: Date) {
    let Some(job) = w.coaches[c].job else { return };
    let co = &w.coaches[c];
    let home = household(w, c).lives_with(w.year);
    let u = super::roll(w, 0xC0A4 ^ d.0 as u64, c as u64);
    match answer(co.age, co.personality.ambition, home, u) {
        Answer::StepDown => {
            log(w, c, d, "was in the hospital with chest pains and stepped away for his health", None, true);
            crate::world::staff::step_away_coach(w, c);
        }
        Answer::Rest => {
            let back = season_rest(w, job.employer, d);
            log(
                w,
                c,
                d,
                "was in the hospital with chest pains and is taking the rest of the season off",
                Some(back),
                true,
            );
        }
        Answer::CoachOn => {
            let s = &mut w.coaches[c].strain;
            s.stress = (s.stress + COACH_ON).min(0.98);
            let back = d.add(HOSPITAL_DAYS);
            log(
                w,
                c,
                d,
                "was in the hospital with chest pains and is coaching on against his doctor's advice",
                Some(back),
                true,
            );
        }
    }
}

/// What a man does with his doctor's warning (your three answers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    StepDown,
    Rest,
    CoachOn,
}

/// His answer, from a uniform `u` (proposed, not confirmed): stepping down
/// likelier with age (`STEP_BASE` at 50, `STEP_AGE` a year) and with the
/// people at home in the room (`STEP_HOME`), less likely the more he wants
/// to climb (`STEP_DRIVE`); of the rest, `REST_SHARE` (more with less
/// ambition) take the rest of the season off, and the others coach on and
/// carry it.
pub fn answer(age: u32, ambition: f64, home: bool, u: f64) -> Answer {
    let drive = (ambition - 10.0) / 10.0;
    let step = (STEP_BASE + STEP_AGE * (age as f64 - 50.0) + if home { STEP_HOME } else { 0.0 } - STEP_DRIVE * drive)
        .clamp(0.05, 0.85);
    let rest = (1.0 - step) * (REST_SHARE - 0.2 * drive).clamp(0.2, 0.8);
    if u < step {
        Answer::StepDown
    } else if u < step + rest {
        Answer::Rest
    } else {
        Answer::CoachOn
    }
}

/// The day the rest of his season ends (your rule, `you::season_rest`):
/// in season, the day after his level's regular season (or, once that is
/// over, its last title game); out of season, two months.
fn season_rest(w: &World, e: Employer, d: Date) -> Date {
    let y = &w.dates;
    let (regular, last) = match e {
        Employer::College(p) => match w.programs[p].division {
            Division::FBS => (Some(y.fbs_regular_end), Some(y.title_game)),
            Division::FCS => (Some(y.fcs_regular_end), y.fcs_rounds.last().copied()),
            Division::JUCO => (
                Some(y.juco_regular_end),
                crate::world::college::division_rounds(y, Division::JUCO, true).last().copied(),
            ),
            d => (Some(y.d2_regular_end), crate::world::college::division_rounds(y, d, false).last().copied()),
        },
        Employer::Nfl(_) => (y.nfl_weeks.last().copied(), Some(y.super_bowl)),
        Employer::HighSchool(s) => {
            let st = w.hs_season.as_ref().and_then(|h| h.states.get(w.high_schools[s].state));
            (st.and_then(|x| x.weeks.last().copied()), st.map(|x| x.finals))
        }
        Employer::Other(_) => (None, None),
    };
    let started = w.dates.fall_camp <= d;
    match (regular, last) {
        (Some(r), _) if started && d <= r => r.add(1),
        (_, Some(l)) if started && d <= l => l.add(1),
        _ => d.add(56),
    }
}

/// An episode in the world's health log (and, when he is out, in who is
/// out); your inbox has it when he is on your staff, with who has the
/// games while your head coach is out.
fn log(w: &mut World, c: usize, d: Date, what: &str, back: Option<Date>, serious: bool) {
    w.folk.life.health.push(super::life::Episode { coach: c, date: d, what: what.into(), back, serious });
    if let Some(b) = back {
        w.folk.life.out.retain(|x| x.0 as usize != c);
        w.folk.life.out.push((c as u32, b));
    }
    let year = w.year;
    match w.folk.life.years.iter_mut().find(|y| y.0 == year) {
        Some(y) => y.3 += 1,
        None => w.folk.life.years.push((year, 0, 0, 1)),
    }
    let team = super::facts::team_of_coach(w, c);
    if team.is_none() || team != Team::seat(w) {
        return;
    }
    let name = w.coaches[c].name.clone();
    let head = w.coaches[c].job.filter(|j| j.role == Role::HeadCoach).map(|j| j.employer);
    let who = match head {
        Some(e) if back.is_some() => you::head_for(w, e, Some(c)).filter(|&s| s != c).map_or_else(
            || " The staff has the team's games.".to_string(),
            |s| format!(" {} has the team's games.", w.coaches[s].name),
        ),
        _ => String::new(),
    };
    let when = back.map_or(String::new(), |b| format!(" He's back on {}.", crate::calendar::date_text(b)));
    let text = format!("{name} {what}.{when}{who}");
    super::post_mine(w, d, Loudness::Medium, false, "people: health", &text);
}

// ---------------------------------------------------------------------------
// The world measure (tooling only: `family_check`).

/// The measure's switch: `AFM_FAMILY_PULL=off` leaves every move as it was
/// before this lane (the before arm of the world measure).
fn pull_on() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("AFM_FAMILY_PULL").map_or(true, |v| v != "off"));
    *ON
}

/// The measure's log: with `AFM_OFFER_LOG` naming a file, every offer an AI
/// coach in a job weighs and every man deciding whether to follow a new head
/// coach is a row there, with what his family weighs on it whether the
/// switch applied it or not. Recording only: the world never reads it.
static OFFER_LOG: std::sync::LazyLock<Option<std::sync::Mutex<std::fs::File>>> = std::sync::LazyLock::new(|| {
    use std::io::Write;
    let mut f = std::fs::File::create(std::env::var_os("AFM_OFFER_LOG")?).ok()?;
    let head = "kind,year,coach,age,from_level,from_role,from_state,to_level,to_role,to_state,\
                family,parts,applied,rest,p_with,p_without,roll,said,trust\n";
    f.write_all(head.as_bytes()).ok()?;
    Some(std::sync::Mutex::new(f))
});

/// The measure's log is on.
pub(crate) fn logging_offers() -> bool {
    OFFER_LOG.is_some()
}

/// What the measure's log calls a family part.
fn part_tag(why: &str) -> &'static str {
    if why.contains("junior") || why.contains("senior") {
        "teen_last"
    } else if why.contains("sophomore") {
        "teen_soph"
    } else if why.contains("starts high school") {
        "teen_start"
    } else if why.contains("built a life") {
        "rooted"
    } else if why.contains("work") {
        "work"
    } else if why.contains("settled") {
        "unsettled"
    } else {
        "kids_away"
    }
}

/// A job's level and role in the measure's log.
fn level_tag(w: &World, e: Employer) -> &'static str {
    match e {
        Employer::College(p) => match w.programs[p].division {
            Division::FBS => "FBS",
            Division::FCS => "FCS",
            Division::D2 => "D2",
            Division::D3 => "D3",
            Division::NAIA => "NAIA",
            Division::JUCO => "JUCO",
        },
        Employer::Nfl(_) => "NFL",
        Employer::HighSchool(_) => "HS",
        Employer::Other(_) => "Other",
    }
}

fn role_tag(r: Role) -> &'static str {
    match r {
        Role::HeadCoach => "HC",
        Role::OffensiveCoordinator => "OC",
        Role::DefensiveCoordinator => "DC",
        Role::PositionCoach(_) => "PC",
    }
}

/// One row of the measure's log. `kind` is "offer" (`staff::weigh_offer`:
/// `pull` is what he weighed, the family in it when applied, and `chance`
/// turns a pull into his chance of yes, the fall at the bar in it) or "follow"
/// (`staff::bring_his_staff`: `pull` is the share without the family, read
/// at 1.5 times). `roll` is his roll when he had one.
#[allow(clippy::too_many_arguments)]
pub(crate) fn note_offer(
    w: &World,
    kind: &str,
    c: usize,
    to: Employer,
    role: Role,
    pull: f64,
    chance: &dyn Fn(f64) -> f64,
    roll: Option<f64>,
    said: &str,
) {
    use std::io::Write;
    let Some(log) = OFFER_LOG.as_ref() else { return };
    let co = &w.coaches[c];
    let Some(job) = co.job else { return };
    let parts = family_parts(w, c, to);
    let family: f64 = parts.iter().map(|p| p.0).sum();
    let tags: Vec<&str> = parts.iter().map(|p| part_tag(&p.1)).collect();
    let (rest, with, without) = if kind == "follow" {
        (pull, chance(pull + 1.5 * family), chance(pull))
    } else {
        let applied = pull_on() && w.career.as_ref().is_none_or(|k| k.coach != c);
        let rest = if applied { pull - family } else { pull };
        (rest, chance(rest + family), chance(rest))
    };
    // His trust in the head coach it turns on (people gap 7): his own on an
    // offer, the one he'd follow on a follow.
    let head = match kind {
        "follow" => crate::world::staff::holder(w, to, Role::HeadCoach),
        _ => crate::world::staff::trust::his_head(w, c),
    };
    let trust = head.map_or(f64::NAN, |h| crate::world::staff::trust::in_head(w, c, h));
    let code = |e: Employer| place(w, e, w.year).map_or("", |s| &*w.states[s].code);
    let row = format!(
        "{kind},{},{c},{},{},{},{},{},{},{},{family:.4},{},{},{rest:.4},{with:.4},{without:.4},{:.4},{said},{trust:.3}\n",
        w.year,
        co.age,
        level_tag(w, job.employer),
        role_tag(job.role),
        code(job.employer),
        level_tag(w, to),
        role_tag(role),
        code(to),
        tags.join(" "),
        u8::from(pull_on()),
        roll.unwrap_or(-1.0),
    );
    if let Ok(mut f) = log.lock() {
        let _ = f.write_all(row.as_bytes());
    }
}
