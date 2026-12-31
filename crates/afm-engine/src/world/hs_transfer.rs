//! HS3, every boy can transfer (`docs/design/high-school-differences.md`).
//!
//! Real high school transfers have a handful of causes, and every boy can
//! have one, not only a standout:
//!
//! - **His family moves.** A family move (`background::LifeEvent::FamilyMove`,
//!   rolled each February with the year's life events) lands most families
//!   near home, some elsewhere in the state and some in another state, as
//!   the Census's movers do. A new home outside his school's area puts him
//!   at the zone school there (`family_moves`).
//! - **A stronger program pulls him.** The better he is against his class,
//!   the more football steers his family, as it did at 14 (HS2,
//!   `school_choice`): a private school within a daily drive, another public
//!   school in his town, or a move into a stronger zone. The pull reaches
//!   every boy by his standing (`school_choice::football_weight`), so most
//!   of it is still the best boys'.
//! - **He is stuck behind a starter.** A boy who won't start next fall, and
//!   would start at a school he can reach, may leave to play: most of all as
//!   a senior, or behind a starter his own age or younger, little while the
//!   man ahead of him is a senior.
//! - **His coach leaves.** A new head coach unsettles a room, and a starter
//!   may follow his old coach to his new school when it is within reach.
//! - **Trouble.** A boy suspended last season may start over at another
//!   school nearby.
//! - **A ruling.** A boy the state association holds out at his new school
//!   into the fall mostly goes back to the one he left
//!   (`infractions::association`).
//! - **A rough home.** A boy may go to live with family elsewhere in his
//!   state (rare).
//!
//! Each state's rule (`high_school::TransferRule`) decides who sits, and
//! the sit cuts the pull of a move that isn't a family's. The boarding
//! academies (`recruiting::boarding_intake`), homesick boarders and the
//! private powers' hunts (SK67) are as before. Keyed draws only, so the
//! world's stream doesn't move. Every size here is proposed, not confirmed,
//! until HS5 measures the world against the states' counts (Georgia 1.28%
//! of athletes a year, Texas about 1.7%, Indiana about 2.6%).

use crate::same::Same;
use std::collections::{HashMap, HashSet};

use rayon::prelude::*;

use super::coach::Employer;
use super::geo;
use super::high_school::pool_weight;
use super::recruiting::{SIT_WEIGHT, boarding, move_in_chance};
use super::school_choice::{self, DRIVE_MILES, MIN_GAIN, MOVE_MILES, football_name, football_weight};
use super::season::{key_normal, key_uniform};
use super::{Stage, World};
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::rng::clamp;

// --- Family moves ------------------------------------------------------------------

/// Where a family's move takes it: inside its own area (the Census's movers
/// inside their county, about 64%), elsewhere in its state (about 18%) or to
/// another state (about 18%, moves abroad counted here).
pub const MOVE_NEAR: f64 = 0.64;
pub const MOVE_IN_STATE: f64 = 0.18;
/// Miles from the old home that still count as the same area.
pub const NEAR_MILES: f64 = 25.0;
/// A move inside the area that keeps him in his school's attendance zone
/// (families with a teenager look for a house near his school).
pub const KEEP_ZONE: f64 = 0.6;
/// A boy with his senior season left whose family moves away who stays
/// behind with family or friends to finish at his school.
pub const STAY_BEHIND: f64 = 0.5;
/// How distance thins a move to another state: a state this many miles
/// away draws half the families its size would (real interstate moves lean
/// to the nearby states).
pub const STATE_MILES: f64 = 400.0;

/// A family move this February for each of `movers` (high schoolers whose
/// family moved in this year's life events, `World::life_events`): a new
/// home near the old one, elsewhere in the state or in another state, and
/// the zone school there. Most moves near home keep his zone school
/// (`KEEP_ZONE`); a boy at a private school stays while the family is
/// near; a boarder stays at his academy; a senior in his last term
/// finishes where he is, and a junior often stays behind for his senior
/// season (`STAY_BEHIND`). The
/// state's rule frees a bona fide move (`move_exempt`). Returns how many
/// changed school.
pub(crate) fn family_moves(w: &mut World, movers: &[usize], season: i32) -> usize {
    if movers.is_empty() {
        return 0;
    }
    let seed = w.options.seed as u64 ^ 0x4A53_0000 ^ ((season as u64) << 32);
    // The high schoolers in each state, for where the movers from other
    // states go.
    let mut boys = vec![0.0f64; w.states.len()];
    for p in &w.people {
        if p.stage == Stage::HighSchool {
            boys[w.high_schools[p.hs].state.min(w.states.len() - 1)] += 1.0;
        }
    }
    let mut moves: Vec<(usize, usize)> = Vec::new();
    for &i in movers {
        let p = &w.people[i];
        // His last term: he finishes where he is.
        if p.stage != Stage::HighSchool || p.class_of <= season + 1 {
            continue;
        }
        let cur = &w.high_schools[p.hs];
        if boarding(cur) {
            continue;
        }
        let id = p.player.id as u64;
        let s = cur.state;
        let home = geo::place(s, &cur.town);
        let r = key_uniform(seed ^ 1, id);
        let pick = key_uniform(seed ^ 2, id);
        let to = if r < MOVE_NEAR {
            // A private school's family keeps it; most local moves stay in zone.
            if cur.private || key_uniform(seed ^ 4, id) < KEEP_ZONE {
                continue;
            }
            let at = p.hs;
            zone_school(w, s, pick, |h| {
                h != at && geo::miles_between(home, geo::place(s, &w.high_schools[h].town)) <= NEAR_MILES
            })
        } else if p.class_of == season + 2 && key_uniform(seed ^ 5, id) < STAY_BEHIND {
            // His senior season at his own school.
            continue;
        } else if r < MOVE_NEAR + MOVE_IN_STATE {
            zone_school(w, s, pick, |h| geo::miles_between(home, geo::place(s, &w.high_schools[h].town)) > NEAR_MILES)
        } else {
            // Another state, by its boys and its distance.
            let weights: Vec<f64> = (0..w.states.len())
                .map(|t| {
                    if t == s || w.states[t].schools.is_empty() {
                        0.0
                    } else {
                        boys[t] / (1.0 + geo::miles(s, t) / STATE_MILES)
                    }
                })
                .collect();
            let Some(t) = weighted(&weights, key_uniform(seed ^ 3, id)) else { continue };
            zone_school(w, t, pick, |_| true)
        };
        if let Some(to) = to.filter(|&to| to != w.people[i].hs) {
            moves.push((i, to));
        }
    }
    for &(i, to) in &moves {
        let st = w.high_schools[to].state;
        let rule = w.states[st].transfer;
        let town = w.high_schools[to].town.clone();
        let code = w.states[st].code.clone();
        let from = w.school_name(w.people[i].hs).to_string();
        let name = w.school_name(to).to_string();
        let first = w.people[i].hs_transfers == 0;
        let sit = if rule.move_exempt || (rule.free_once && first) { 0.0 } else { rule.sit_out };
        let age = w.people[i].player.age;
        let line = format!(
            "At {age} his family moved to {town}, {code}, and he transferred from {from} to {name}{}.",
            sat(sit, &code)
        );
        enroll(w, i, to, sit, line);
        w.people[i].home_state = st;
    }
    w.kept_talents_stale();
    moves.len()
}

/// A public school (the zone schools; the boarding academies left out) of
/// state `s` that `near` allows, drawn by its enrollment as a family's new
/// home would be (HS1's pool).
fn zone_school(w: &World, s: usize, u: f64, near: impl Fn(usize) -> bool) -> Option<usize> {
    let list: Vec<usize> = w.states[s]
        .schools
        .iter()
        .copied()
        .filter(|&h| {
            let hs = &w.high_schools[h];
            !hs.private && !boarding(hs) && near(h)
        })
        .collect();
    let weights: Vec<f64> = list.iter().map(|&h| pool_weight(w.high_schools[h].enrollment)).collect();
    weighted(&weights, u).map(|k| list[k])
}

/// The index `u` (0-1) lands on in `weights`, by their sizes.
fn weighted(weights: &[f64], u: f64) -> Option<usize> {
    let total: f64 = weights.iter().sum();
    if total <= 0.0 {
        return None;
    }
    let mut x = u * total;
    for (k, &v) in weights.iter().enumerate() {
        if x < v {
            return Some(k);
        }
        x -= v;
    }
    weights.iter().rposition(|&v| v > 0.0)
}

/// The sit-out's words on his note.
fn sat(sit: f64, code: &str) -> String {
    if sit > 0.0 {
        format!(" and had to sit out part of the season under {code}'s transfer rule")
    } else {
        String::new()
    }
}

/// He enrolls at `to`: his school, its resources on his record, the sit
/// the rule gives him, a clean slate there, his note.
pub(crate) fn enroll(w: &mut World, i: usize, to: usize, sit: f64, line: String) {
    let resources = w.high_schools[to].resources;
    let today = w.today;
    let p = &mut w.people[i];
    p.move_school(to, today);
    p.bg.school_resources = resources;
    p.sit_out = sit;
    p.hs_transfers = p.hs_transfers.saturating_add(1);
    // A suspension was at his old school.
    p.on_notice = false;
    p.note(line);
    w.note_talent(i);
}

// --- The summer's transfers ----------------------------------------------------------

/// The staff and families' eye on a boy of 15 to 17: the noise on his
/// standing against his class, in standard deviations (he has played
/// varsity, so it is sharper than the youth coaches' at 13).
pub const SEEN_NOISE: f64 = 0.25;
/// The pull of a stronger program, as `school_choice`'s choice at 14 but
/// on a boy already settled at a school.
pub const UP_RATE: f64 = 1.5;
/// A boy stuck behind a starter, who would start at a school he can reach.
pub const BURIED_RATE: f64 = 0.06;
/// Stuck only for a year, behind a senior: he mostly waits his turn.
pub const BEHIND_SENIOR: f64 = 0.25;
/// A starter who follows his old head coach to a school within reach.
pub const FOLLOW_RATE: f64 = 0.06;
/// A new head coach unsettles the room: the other pulls grow by this.
pub const NEW_COACH_LIFT: f64 = 1.5;
/// A boy suspended last season who starts over at another school nearby.
pub const TROUBLE_RATE: f64 = 0.15;
/// A boy from a rough home who goes to live with family elsewhere in his state.
pub const ESCAPE_RATE: f64 = 0.015;
/// The most any one boy's football reasons take him in a summer.
pub const CAP: f64 = 0.4;
/// The football moves a school takes in one summer: its staff's room for
/// newcomers and the snaps it can promise (and one boy who leaves to play
/// at each position).
pub const SUMMER_ROOM: usize = 4;

/// Why a boy moves this summer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// A stronger program's pull.
    Up,
    /// A national power out of state takes one of his state's very best.
    National,
    /// A private power that hunted him (SK67).
    Hunted,
    /// Stuck behind a starter, to play.
    Buried,
    /// After his old head coach, to his new school.
    Follow,
    /// After a suspension, a fresh start.
    Trouble,
    /// Away from a rough home, to family.
    Escape,
    /// Ruled ineligible where he moved, home to his old school, where he can
    /// play (infractions lane IF7).
    Ruled,
}

/// One boy's move this summer: who, where, why, whether the family moves
/// with him, whether it is to another state, and his standing (the best
/// boys' families are first for a school's room).
pub(crate) struct Move {
    pub(crate) i: usize,
    pub(crate) to: usize,
    pub(crate) why: Why,
    pub(crate) family: bool,
    pub(crate) out_of_state: bool,
    seen: f64,
}

/// The share of boys held out at their new school who go home (proposed,
/// not confirmed).
const RULED_HOME: f64 = 0.65;

/// A school a boy could reach, as `school_choice` weighs it: by a daily
/// drive to a private school, inside his own town, or by a family move.
struct Reach {
    school: usize,
    /// The chance his family takes this road at all.
    route: f64,
    /// How far it is for his family, 0-1 (the share of its reach).
    far: f64,
    /// The family moves into its zone.
    moves: bool,
}

/// The schools within reach of a boy at school `cur` whose family has
/// `money`, wants him near home `close` (0-1) and gets `aid` from a private
/// school: every other school of his state a family could choose.
fn reachable(w: &World, opts: &[school_choice::Choice], cur: usize, money: f64, close: f64, aid: f64) -> Vec<Reach> {
    let zone = &w.high_schools[cur];
    let home = geo::place(zone.state, &zone.town);
    let near = 0.5 + 3.0 * close;
    let mut out = Vec::new();
    for o in opts {
        if o.school == cur {
            continue;
        }
        let same_town = o.town == zone.town;
        let (route, reach, moves) = if o.private {
            (0.35 + 0.65 * money.max(aid), DRIVE_MILES, false)
        } else if same_town {
            (0.7, DRIVE_MILES, false)
        } else {
            (move_in_chance(money), MOVE_MILES, true)
        };
        let far = if same_town { 0.0 } else { geo::miles_between(home, o.place) / reach * near };
        if far >= 1.0 {
            continue;
        }
        out.push(Reach { school: o.school, route, far, moves });
    }
    out
}

/// Each school's roster next fall, the boys who stay (`class_of` past
/// `year`): read once a summer, since every boy weighs his room at every
/// school he could reach.
struct Rooms(Vec<Vec<Stays>>);

struct Stays {
    ovr: f64,
    who: u32,
    pos: Position,
    /// He is still there the fall after next.
    after: bool,
}

impl Rooms {
    fn read(w: &World, year: i32) -> Rooms {
        let stays = |&i: &usize| {
            let q = &w.people[i];
            (q.stage == Stage::HighSchool && q.class_of > year).then(|| Stays {
                ovr: q.player.overall(),
                who: i as u32,
                pos: q.player.position,
                after: q.class_of > year + 1,
            })
        };
        Rooms(w.high_schools.par_iter().map(|h| h.roster.iter().filter_map(stays).collect()).collect())
    }

    /// The men at `pos` on school `h`'s roster next fall better than `ovr`,
    /// himself (`i`) aside, and how many of them stay past next fall.
    fn ahead(&self, h: usize, i: usize, pos: Position, ovr: f64) -> (usize, usize) {
        let better = |q: &&Stays| q.pos == pos && q.ovr > ovr && q.who as usize != i;
        self.0[h].iter().filter(better).fold((0, 0), |(next, after), q| (next + 1, after + usize::from(q.after)))
    }
}

/// The summer's moves for the boys aged 15 to 17 in `by_state` (by state)
/// not already `taken` by an academy. Decided on all cores on keyed draws,
/// then each school's room goes to the best boys first.
pub(crate) fn summer(
    w: &World,
    by_state: &[Vec<usize>],
    hunted: &HashMap<u32, usize>,
    taken: &HashSet<usize>,
) -> Vec<Move> {
    let year = w.year;
    // Whom a ruling still holds out well into next season.
    let fall = Date::ymd(year, 9, 15);
    let seed = w.options.seed as u64 ^ 0x4A53_5500 ^ ((year as u64) << 32);
    // What each state's schools offer a family, and its standings by age.
    let opts: Vec<Vec<school_choice::Choice>> =
        (0..w.states.len()).into_par_iter().map(|s| school_choice::options(w, s)).collect();
    let mut standing: Vec<[(f64, f64); 3]> = vec![[(0.0, 1.0); 3]; by_state.len()];
    let mut top: Vec<f64> = vec![f64::MAX; by_state.len()];
    for (s, list) in by_state.iter().enumerate() {
        for (k, age) in (15..=17u32).enumerate() {
            let ovr: Vec<f64> = list
                .iter()
                .filter(|&&i| w.people[i].school_age() == age)
                .map(|&i| w.people[i].player.overall())
                .collect();
            if ovr.len() >= 2 {
                let m = ovr.iter().sum::<f64>() / ovr.len() as f64;
                let sd = (ovr.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / ovr.len() as f64).sqrt();
                standing[s][k] = (m, sd.max(1e-6));
            }
        }
        top[s] = list.iter().map(|&i| w.people[i].player.overall()).fold(f64::MIN, f64::max);
    }
    let nationals: Vec<usize> = w.high_schools.iter().filter(|h| h.national && !boarding(h)).map(|h| h.id).collect();
    // A new head coach this fall, and where last fall's coach went.
    let new_coach = |h: usize| -> (bool, Option<usize>) {
        let hs = &w.high_schools[h];
        let Some(last) = hs.seasons.last().and_then(|x| x.coach) else { return (false, None) };
        if hs.coach == Some(last) {
            return (false, None);
        }
        let went = w.coaches.get(last).and_then(|c| c.job).and_then(|j| match j.employer {
            Employer::HighSchool(to) if to != h && w.high_schools[to].coach == Some(last) => Some(to),
            _ => None,
        });
        (true, went)
    };
    let rooms = Rooms::read(w, year);
    let list: Vec<usize> = by_state.iter().flatten().copied().filter(|i| !taken.contains(i)).collect();
    let mut found: Vec<Move> = list
        .par_iter()
        .with_min_len(1024)
        .filter_map(|&i| {
            let p = &w.people[i];
            let cur = p.hs;
            let school = &w.high_schools[cur];
            let s = school.state;
            let id = p.player.id as u64;
            let ovr = p.player.overall();
            let age = p.school_age().clamp(15, 17);
            let (m, sd) = standing[p.home_state.min(standing.len() - 1)][(age - 15) as usize];
            let seen = (ovr - m) / sd + SEEN_NOISE * key_normal(seed ^ 1, id);
            let draw = |k: u64| key_uniform(seed ^ (k << 8), id);
            let rule_at = |h: usize| w.states[w.high_schools[h].state].transfer;
            let first = p.hs_transfers == 0;
            // The share of next season he would sit at `h`, the chance a
            // family moves in to free him, and the pull a sit leaves.
            let sits = |h: usize, moves: bool| -> (f64, f64) {
                let rule = rule_at(h);
                let sit = if rule.free_once && first { 0.0 } else { rule.sit_out };
                if moves {
                    return (if rule.move_exempt { 0.0 } else { sit }, 1.0);
                }
                let move_in = if sit > 0.0 && rule.move_exempt { move_in_chance(p.bg.money) } else { 0.0 };
                (sit * (1.0 - move_in), move_in)
            };
            let make = |to: usize, why: Why, family: bool, out_of_state: bool| {
                Some(Move { i, to, why, family, out_of_state, seen })
            };
            // What holds him: a settled home, and a strong head coach.
            let mut hold = 1.0 - 0.45 * p.bg.home_stability;
            if let Some(c) = school.coach {
                let coach = &w.coaches[c];
                if coach.measured().relationships >= 13.0 && super::staff::hs_standing(w, c) >= 11.0 {
                    hold *= 0.35;
                }
            }
            let fire = 1.0 + (p.player.personality.competitiveness - 10.0) * 0.04;
            let (coach_new, coach_went) = new_coach(cur);
            let unsettled = if coach_new { NEW_COACH_LIFT } else { 1.0 };
            // A boarder's moves are the academy's and his homesickness.
            if boarding(school) {
                return None;
            }
            // The association holds him out into the fall: he goes home,
            // where he can play.
            if let Some(b) = w.infractions.held.boy(p.player.id, cur, fall)
                && let Some(home) = b.from
                && w.high_schools[home].state == s
                && draw(15) < RULED_HOME
            {
                return make(home, Why::Ruled, false, false);
            }
            // Trouble: a fresh start at a school nearby.
            if p.cal.trouble && draw(1) < TROUBLE_RATE * (1.0 - 0.3 * p.bg.home_stability) {
                let home = geo::place(s, &school.town);
                let to = zone_school(w, s, draw(2), |h| {
                    h != cur && geo::miles_between(home, geo::place(s, &w.high_schools[h].town)) <= NEAR_MILES
                });
                if let Some(to) = to {
                    let (_, move_in) = sits(to, false);
                    return make(to, Why::Trouble, draw(3) < move_in, false);
                }
            }
            // A rough home: he goes to live with family in his state.
            if p.bg.safety < 0.3
                && p.bg.home_stability < 0.35
                && draw(4) < ESCAPE_RATE
                && let Some(to) = zone_school(w, s, draw(5), |h| h != cur)
            {
                return make(to, Why::Escape, draw(6) < 0.5, false);
            }
            let reach = || reachable(w, &opts[s], cur, p.bg.money, p.family.decider_wants.close_to_home, 0.0);
            // A starter follows his old coach to his new school.
            if let Some(to) = coach_went
                && p.last_role == Some(PlayingTime::Starter)
                && let Some(r) = reach().into_iter().find(|r| r.school == to)
            {
                let (sit, move_in) = sits(to, r.moves);
                let chance = FOLLOW_RATE * r.route * (1.0 - r.far) * hold * fire * (1.0 - SIT_WEIGHT * sit);
                if draw(7) < chance {
                    return make(to, Why::Follow, r.moves || draw(8) < move_in, false);
                }
            }
            // Stuck behind a starter: to a school he can reach where he
            // would start, the best of them.
            let pos = p.player.position;
            let starters = crate::league::depth_slots(pos).starters;
            let (next, after) = rooms.ahead(cur, i, pos, ovr);
            if next >= starters {
                let senior = p.class_of == year + 1;
                let push = if senior || after >= starters { 1.0 } else { BEHIND_SENIOR };
                let sore = match p.last_role {
                    Some(PlayingTime::Backup) => 1.3,
                    _ => 1.0,
                };
                let best = reach()
                    .into_iter()
                    .filter(|r| rooms.ahead(r.school, usize::MAX, pos, ovr).0 < starters)
                    .map(|r| {
                        let name = football_name(w, r.school);
                        (r.route * (1.0 - r.far) * (0.5 + name), r)
                    })
                    .max_by(|a, b| a.0.same_cmp(&b.0).then(b.1.school.cmp(&a.1.school)));
                if let Some((_, r)) = best {
                    let (sit, move_in) = sits(r.school, r.moves);
                    let chance = BURIED_RATE
                        * push
                        * sore
                        * unsettled
                        * r.route
                        * (1.0 - r.far)
                        * hold
                        * fire
                        * (1.0 - SIT_WEIGHT * sit);
                    if draw(9) < clamp(chance, 0.0, CAP) {
                        return make(r.school, Why::Buried, r.moves || draw(10) < move_in, false);
                    }
                }
            }
            // A stronger program's pull, by his standing.
            let weight = football_weight(p, seen);
            let hunter = hunted.get(&p.player.id).copied().filter(|&h| h != cur && !boarding(&w.high_schools[h]));
            if weight <= 0.0 && hunter.is_none() {
                return None;
            }
            let cur_name = football_name(w, cur);
            // One of his state's very best: a national power out of state.
            let national = ovr >= top[p.home_state.min(top.len() - 1)] - 2.0 && draw(11) < 0.15;
            let aid = clamp(0.3 * (seen - school_choice::FOOTBALL_FROM), 0.0, 0.8);
            let mut best: Option<(f64, usize, bool, bool)> = None;
            if let Some(h) = hunter {
                let out = w.high_schools[h].state != s;
                best = Some(((football_name(w, h) - cur_name).max(MIN_GAIN), h, out, out));
            } else if national && !nationals.is_empty() {
                let pool: Vec<usize> = nationals.iter().copied().filter(|&h| w.high_schools[h].state != s).collect();
                if !pool.is_empty() {
                    let h = pool[(draw(12) * pool.len() as f64) as usize % pool.len()];
                    best = Some(((football_name(w, h) - cur_name).max(MIN_GAIN), h, true, true));
                }
            }
            if best.is_none() {
                let opts_here = reachable(w, &opts[s], cur, p.bg.money, p.family.decider_wants.close_to_home, aid);
                best = opts_here
                    .into_iter()
                    .filter_map(|r| {
                        let gain = football_name(w, r.school) - cur_name;
                        (gain >= MIN_GAIN).then(|| {
                            let noise = (0.3 * key_normal(seed ^ 2 ^ ((r.school as u64) << 20), id)).same_exp();
                            (gain * r.route * (1.0 - r.far) * noise, r.school, r.moves, false)
                        })
                    })
                    .max_by(|a, b| a.0.same_cmp(&b.0).then(b.1.cmp(&a.1)));
            }
            let (appeal, to, moves, out) = best?;
            let dest = &w.high_schools[to];
            // A hunted boy is courted whatever his family's own lean.
            let weight = if hunter == Some(to) { weight.max(0.3) } else { weight };
            let mut pull = UP_RATE * weight * appeal * hold * fire * unsettled;
            if w.states[s].hs_nil || (out && w.states[dest.state].hs_nil) {
                pull *= 1.4;
            }
            // A crowded room at his position there.
            if rooms.ahead(to, usize::MAX, pos, ovr).0 >= starters {
                pull *= 0.5;
            }
            // A year of the hunter's courting.
            if hunter == Some(to) {
                pull *= 1.8;
            }
            let (sit, move_in) = if out {
                let rule = rule_at(to);
                (if rule.move_exempt { 0.0 } else { rule.sit_out }, 1.0)
            } else {
                sits(to, moves)
            };
            pull *= 1.0 - SIT_WEIGHT * sit;
            if draw(13) < clamp(pull, 0.0, CAP) {
                let why = if hunter == Some(to) {
                    Why::Hunted
                } else if out {
                    Why::National
                } else {
                    Why::Up
                };
                return make(to, why, out || moves || draw(14) < move_in, out);
            }
            None
        })
        .collect();
    // The best boys' families are first for a school's room; a family's own
    // reasons (trouble, a rough home) take no football room.
    found.sort_by(|a, b| b.seen.same_cmp(&a.seen).then(a.i.cmp(&b.i)));
    // A boy who leaves to play takes the one starting place he saw there.
    let mut room: HashMap<usize, usize> = HashMap::new();
    let mut spots: HashSet<(usize, Position)> = HashSet::new();
    found.retain(|m| {
        if matches!(m.why, Why::Trouble | Why::Escape | Why::Ruled) {
            return true;
        }
        if m.why == Why::Buried && !spots.insert((m.to, w.people[m.i].player.position)) {
            return false;
        }
        let r = room.entry(m.to).or_insert(SUMMER_ROOM);
        if *r == 0 {
            return false;
        }
        *r -= 1;
        true
    });
    found.sort_by_key(|m| m.i);
    found
}

/// The summer's moves made: each boy at his new school with his note, the
/// state's rule on his sit, the family's new state when it moved there.
pub(crate) fn apply(w: &mut World, moves: Vec<Move>) {
    for m in moves {
        let i = m.i;
        let from = w.people[i].hs;
        let from_name = w.school_name(from).to_string();
        let to_name = w.school_name(m.to).to_string();
        let st = w.high_schools[m.to].state;
        let rule = w.states[st].transfer;
        let code = w.states[st].code.clone();
        let p = &w.people[i];
        let first = p.hs_transfers == 0;
        // Back where he was eligible before the move the ruling undid.
        let sit = if m.why == Why::Ruled || (m.family && rule.move_exempt) || (rule.free_once && first) {
            0.0
        } else {
            rule.sit_out
        };
        let age = p.player.age;
        let kind = if w.high_schools[m.to].is_powerhouse() { "powerhouse " } else { "" };
        let moved_in = m.family && !m.out_of_state;
        let coach = w.high_schools[m.to].coach.map(|c| w.coaches[c].name.clone()).unwrap_or_default();
        let s = sat(sit, &code);
        let line = match m.why {
            Why::Buried => {
                format!(
                    "At {age}, buried on {from_name}'s depth chart, he transferred from {from_name} to {to_name} to play{s}."
                )
            }
            Why::Follow => format!(
                "At {age} he transferred from {from_name} to {to_name}, following his old head coach, {coach}{s}."
            ),
            Why::Trouble => {
                format!(
                    "At {age}, after his suspension, he transferred from {from_name} to {to_name} for a fresh start{s}."
                )
            }
            Why::Escape => format!(
                "At {age} he transferred from {from_name} to {to_name} to get away from a rough home situation{s}."
            ),
            Why::Ruled => {
                format!("At {age}, ruled ineligible at {from_name}, he went back to {to_name}, where he can play.")
            }
            _ if moved_in => format!(
                "At {age} he transferred from {from_name} to {kind}{to_name}, his family moving into its district so he could play at once."
            ),
            _ => format!("At {age} he transferred from {from_name} to {kind}{to_name}{s}."),
        };
        // A coach who talked him into it, a family "in the district" on
        // paper only (infractions lane IF2).
        let why = match m.why {
            Why::Up => crate::world::infractions::acts::HsWhy::Up,
            Why::National => crate::world::infractions::acts::HsWhy::National,
            Why::Hunted => crate::world::infractions::acts::HsWhy::Hunted,
            Why::Follow => crate::world::infractions::acts::HsWhy::Follow,
            _ => crate::world::infractions::acts::HsWhy::Other,
        };
        crate::world::infractions::acts::hs_moved(w, i, from, m.to, why, m.family, m.out_of_state);
        enroll(w, i, m.to, sit, line);
        if m.family {
            w.people[i].home_state = st;
        }
    }
}
