//! An AI staff makes room for a transfer by pushing a commitment off (the
//! January portal's follow-up to lane J15, 2026-12-07, under Cain's
//! proxy). Since the portal's room counts a school's unsigned
//! commitments (`counts::commit_place`, `recruiting::counted_rosters`), a
//! roster its commitments fill takes no transfer. Real staffs do sometimes
//! tell a low commitment there is no place after all once a clearly
//! better transfer at his spot wants to come ("grayshirt or go"): a few a
//! cycle at the portal-heavy programs, never most of a class.
//!
//! Who does it, from what the staff reads and who its head coach is,
//! never a flat rule:
//! - its roster is at its limit exactly, commitments in: one push frees
//!   one place, so a roster already over has none to give;
//! - the transfer would start for it (much less often if he would only
//!   rotate, never for depth), more so the better he plays against the
//!   level's starters (his edge);
//! - the commitment is its weakest at his spot by its own grade, and that
//!   grade sits well below the class it is signing (Cain's yes, 2026-12-10:
//!   a staff never loses a better kid to keep a worse one). The grade is
//!   the head coach's eye on what the kid is now and what he will be,
//!   weighed as the January room weighs a recruit against a transfer
//!   (`recruiting::jan_worth`: what he gives the staff a season while he is
//!   there), never his stars: below the FBS most commitments are unrated,
//!   and an unrated kid is not the weakest by default;
//! - its head coach's makeup: temper, ambition and a hot seat push, loyalty
//!   holds;
//! - the tie the kid has with it (how long he has been committed, his
//!   visits), his home state and his high school's pipeline hold it back,
//!   since that coach and that town will hear of it.
//!
//! Telling him is lane J16's "no place" call (`class_places::no_place`,
//! `Told::Transfer`): his high school's pipeline cools as on signing day, a
//! three-star or better makes the news, and the pull is rivals' material
//! with every recruit for a few weeks (`college::pull_story`, as your own
//! pull of a commitment). He reopens his recruitment and decides at a
//! signing date.
//!
//! Every size here is Claude's pick under Cain's proxy: proposed, not
//! confirmed, and not yet measured on a world.

use crate::same::Same;
use rayon::prelude::*;

use super::season::{key_normal, key_uniform};
use super::{CommitTiming, World};
use crate::player::PlayingTime;

/// The chance a staff pushes its weakest commitment off for a transfer who
/// would start for it, before the read of each side and its head coach.
const PUSH_BASE: f64 = 0.2;

/// A transfer who would only rotate is worth a commitment this much as
/// often as one who would start. One who would sit is never worth one.
const ROTATION_NEED: f64 = 0.25;

/// Each point the transfer plays over the level's median starter at his
/// spot lifts the push by this share (his edge), within [0.5, 2].
const EDGE_WEIGHT: f64 = 0.1;

/// A gap a staff trusts its own eye on: this many of its grade's errors
/// (`grade_err`). The commitment's grade must sit at least one such step
/// below the class he is in (the mean grade of its commitments and signees
/// holding a place, by the same eye), so two kids it can't tell apart are
/// never one pushed for the other's sake; at a head coach of 10 in
/// evaluating a step is about 4.7 points. The push's chance grows with the
/// gap, half at one step to double at four.
const CLEAR_GAP: f64 = 2.0;

/// A ceiling is harder to read than film: the eye errs this much more on it.
const CEILING_READ: f64 = 1.5;

/// A kid from the program's own state holds this much of the push: the
/// staff lives with those high school coaches.
const HOME_HOLD: f64 = 0.6;

/// How the staff's eye errs on a commitment it is weighing, for a head
/// coach of 10 at evaluating (smaller for a better one).
const READ_SD: f64 = 2.5;

/// One commitment not yet signed that holds a place next fall.
#[derive(Clone, Copy, Debug)]
struct Commit {
    person: usize,
    pos: usize,
    /// The staff's grade of him (`grade`).
    grade: f64,
}

/// Program `j`'s grade of recruit `p`: its head coach's eye (`sd`, how far
/// it errs: `eye_sd`) on what he is now and on his ceiling, weighed as the January
/// room weighs a recruit against a transfer (`recruiting::jan_worth`). The
/// same program and kid always get the same grade.
fn grade(w: &World, j: usize, p: &super::Person, sd: f64) -> f64 {
    let seed = w.options.seed as u64 ^ ((j as u64) << 24);
    let id = p.player.id as u64;
    let now = p.player.overall() + sd * key_normal(seed ^ 0xC0_44_17, id);
    let ceiling = p.player.outlook() + CEILING_READ * sd * key_normal(seed ^ 0xCE_11_96, id);
    super::recruiting::jan_worth(now, ceiling)
}

/// How far program `j`'s eye errs on what a recruit is now, by its head
/// coach's evaluating. Yours is your Evaluation, one point a ninth of it
/// around an FBS head coach's usual 11 (`ten::sizes::misread`).
fn eye_sd(w: &World, j: usize) -> f64 {
    let Some(c) = w.programs[j].head_coach.map(|c| &w.coaches[c]) else { return READ_SD };
    match c.ten() {
        Some(t) => {
            let at = super::ten::sizes::misread;
            (READ_SD * 0.9 * at(t.evaluation) / at(11.0)).clamp(0.3, 5.0)
        }
        None => (READ_SD * (1.0 - 0.05 * (c.evaluation() - 10.0))).clamp(0.8, 4.0),
    }
}

/// How far a staff's whole grade of a recruit errs (`grade`): the error on
/// what he is now and, a larger one, on his ceiling, weighed as the grade
/// weighs them (a ceiling read under his film counts as film, so this is
/// the most it errs).
fn grade_err(sd: f64) -> f64 {
    let road = super::recruiting::JAN_ROAD;
    (((1.0 - road) * sd).same_powi(2) + (road * CEILING_READ * sd).same_powi(2)).sqrt()
}

/// Every program's commitments holding a place next fall, and its class's
/// grades, read once a portal day (or once for your staff's read of one
/// entrant's race).
pub(crate) struct Held {
    by_program: Vec<Vec<Commit>>,
    /// Each program's class arriving next fall: (sum of its grades, men),
    /// the commitments and signees holding a place.
    class: Vec<(f64, u32)>,
}

impl Held {
    /// The commitments and the classes arriving in `season` (the portal's).
    pub(crate) fn of(w: &World, season: i32) -> Held {
        let pn = w.programs.len();
        let eyes: Vec<f64> = (0..pn).map(|j| eye_sd(w, j)).collect();
        let rows: Vec<(usize, f64, Option<Commit>)> = w
            .people
            .par_iter()
            .enumerate()
            .with_min_len(4096)
            .filter_map(|(i, p)| {
                if p.cal.commit.is_none() && p.cal.signed.is_none() {
                    return None;
                }
                if let Some(j) = super::counts::signee_place(w, p, season) {
                    return Some((j, grade(w, j, p, eyes[j]), None));
                }
                let j = super::counts::commit_place(w, p, season)?;
                let g = grade(w, j, p, eyes[j]);
                Some((j, g, Some(Commit { person: i, pos: p.player.position.index(), grade: g })))
            })
            .collect();
        let mut held = Held { by_program: vec![Vec::new(); pn], class: vec![(0.0, 0); pn] };
        for (j, g, c) in rows {
            held.class[j].0 += g;
            held.class[j].1 += 1;
            if let Some(c) = c {
                held.by_program[j].push(c);
            }
        }
        held
    }

    /// The commitment program `j`'s staff pushes off for entrant `i`, who
    /// would have `role` there and plays `edge` points over the level's
    /// median starter at his spot, if it does (the module's read). None
    /// for your own program: a pull there is yours to make on the desk.
    /// The same pair always gets the same answer, so your staff's read of
    /// his race and his decision day agree.
    pub(crate) fn pushes(&self, w: &World, j: usize, i: usize, role: PlayingTime, edge: f64) -> Option<usize> {
        if super::front_office::program(w) == Some(j) {
            return None;
        }
        let need = match role {
            PlayingTime::Starter => 1.0,
            PlayingTime::Rotation => ROTATION_NEED,
            _ => return None,
        };
        let t = &w.people[i];
        let k = t.player.position.index();
        let c = self
            .by_program
            .get(j)?
            .iter()
            .filter(|c| c.pos == k)
            .min_by(|a, b| a.grade.same_cmp(&b.grade).then(a.person.cmp(&b.person)))?;
        // An interim staff doesn't break a commitment for a transfer.
        let head = w.programs[j].head_coach?;
        let (sum, n) = self.class[j];
        let steps = (sum / n.max(1) as f64 - c.grade) / (CLEAR_GAP * grade_err(eye_sd(w, j)));
        if steps < 1.0 {
            return None;
        }
        let kid = &w.people[c.person];
        let chance = PUSH_BASE
            * need
            * (1.0 + EDGE_WEIGHT * edge).clamp(0.5, 2.0)
            * (0.5 * steps).min(2.0)
            * lets_go(w, j, head, c.person);
        let key = ((t.player.id as u64) << 32) | kid.player.id as u64;
        (key_uniform(w.options.seed as u64 ^ 0x09A5_50FF ^ ((j as u64) << 40), key) < chance).then_some(c.person)
    }

    /// Takes a pushed commitment out of the day's read.
    pub(crate) fn remove(&mut self, j: usize, person: usize) {
        if let Some(v) = self.by_program.get_mut(j)
            && let Some(at) = v.iter().position(|c| c.person == person)
        {
            let c = v.remove(at);
            self.class[j].0 -= c.grade;
            self.class[j].1 -= 1;
        }
    }
}

/// How readily head coach `head` of program `j` lets commitment `kid` go for
/// a better man (1 for a middling coach and a kid with no tie): the coach's
/// makeup, then what the kid's tie, his home state and his high school's
/// pipeline would cost.
fn lets_go(w: &World, j: usize, head: usize, kid: usize) -> f64 {
    let pers = &w.coaches[head].personality;
    let unit = |x: f64| ((x - 10.0) / 10.0).clamp(-1.0, 1.0);
    let hot = super::staff::hot_seat::unsure(w, head);
    let lean = (0.3 * unit(pers.temper) + 0.3 * unit(pers.ambition) + if hot { 0.35 } else { 0.0 }
        - 0.4 * unit(pers.loyalty))
    .clamp(-1.0, 1.0);
    let (kid, prog) = (&w.people[kid], &w.programs[j]);
    let tie = super::recruiting::signee_tie(kid, j, w.today);
    let home = if kid.home_state == prog.state { HOME_HOLD } else { 1.0 };
    let pipe = prog.hs_pipeline.get(&kid.hs).map_or(0.0, |x| x.0);
    (1.0 + lean) * (1.0 - 0.5 * tie) * home * (1.0 - 0.5 * pipe.clamp(0.0, 1.0))
}

/// What a staff's word to commitment `kid` is worth on its own board on a
/// signing day, in film standard deviations: how far better a man who comes
/// for a place must be before it goes to him and not to the kid. [`WORD_SD`]
/// for a middling head coach and a kid with no tie, more for a loyal coach, a
/// kid who has been his for long and has been on campus, one from the
/// program's own state or from a high school it signs from (`lets_go`). Until
/// 2026-12-27 it was [`MOST_WORD`] for everyone, which no recruit beats: a
/// class its commitments had filled by August stayed shut, and a four-star
/// who took his time, far over the last man of a hundred classes, signed with
/// a junior college. Yours stands at the most: your commitments are yours to
/// let go.
pub(crate) fn word_kept(w: &World, j: usize, kid: usize) -> f64 {
    match w.programs[j].head_coach {
        Some(head) if super::front_office::program(w) != Some(j) => (WORD_SD / lets_go(w, j, head, kid)).min(MOST_WORD),
        _ => MOST_WORD,
    }
}

/// See [`word_kept`] (proposed, not confirmed): about five of a board's
/// errors on one recruit, a gap no staff mistakes.
const WORD_SD: f64 = 2.0;

/// The most a staff's word is worth, and what it is worth to every staff
/// before the signing days: nobody new reads this far over a man it holds.
pub(crate) const MOST_WORD: f64 = 5.0;

/// The steps by which a recruit reads over a commitment at his spot, on the
/// staff's own board: a step is two of its board's errors on one recruit
/// (`BOARD_ERR`, by the head coach's evaluating).
fn upgrade_steps(w: &World, j: usize, gap: f64) -> f64 {
    gap / (CLEAR_GAP * BOARD_ERR * eye_sd(w, j) / READ_SD)
}

/// How far a staff's board misreads a recruit, in its eval points, for a
/// head coach of 10 at evaluating (`recruiting`'s boards: 3.5 on film and on
/// the projection, 0.6 and 0.4 of each).
const BOARD_ERR: f64 = 2.5;

/// Whether a recruit `gap` board points better is one the staff can tell
/// from the commitment it holds.
pub(crate) fn clear_upgrade(w: &World, j: usize, gap: f64) -> bool {
    upgrade_steps(w, j, gap) >= 1.0
}

/// Whether program `j`'s staff drops commitment `kid` before signing day
/// for recruit `better`, who reads `gap` board points over him and wants to
/// come: the transfer push's rule (`pushes`) for a recruit. The same pair
/// always gets the same answer, so a staff that kept him keeps him.
pub(crate) fn moves_on(w: &World, j: usize, kid: usize, better: usize, gap: f64) -> bool {
    let Some(head) = w.programs[j].head_coach else { return false };
    let chance = PUSH_BASE * (0.5 * upgrade_steps(w, j, gap)).min(2.0) * lets_go(w, j, head, kid);
    let key = ((w.people[better].player.id as u64) << 32) | w.people[kid].player.id as u64;
    key_uniform(w.options.seed as u64 ^ 0x0B37_7E40 ^ ((j as u64) << 40), key) < chance
}

/// Program `j`'s staff tells commitment `kid` there is no place after all:
/// it took `transfer` at his spot. It is J16's "no place" call
/// (`class_places::no_place`, `Told::Transfer`): his offer and commitment
/// go, his high school's pipeline cools as on signing day, a three-star or
/// better makes the news; the pull is rivals' material for a few weeks
/// (`pull_story`), and he decides again at a signing date. False if he is
/// no longer committed there unsigned.
pub(crate) fn push_off(w: &mut World, j: usize, kid: usize, transfer: usize) -> bool {
    use super::front_office::{class_places, college};
    let p = &w.people[kid];
    if p.cal.signed.is_some() || p.cal.commit.is_none_or(|c| c.0 != j) {
        return false;
    }
    let stars = super::recruiting::recruiting_stars(p);
    let early = w.dates.early_signing.is_some_and(|e| w.today < e);
    class_places::no_place(w, kid, j, w.today, class_places::Told::Transfer);
    let tname = w.people[transfer].name.clone();
    let p = &mut w.people[kid];
    p.cal.commit_timing = Some(if early { CommitTiming::Early } else { CommitTiming::Late });
    p.note(format!("The transfer was {tname}."));
    w.log.commits_pushed += 1;
    college::pull_story(w, j, stars);
    true
}
