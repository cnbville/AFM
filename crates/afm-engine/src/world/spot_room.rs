//! The room at his spot, read against him (room read lane RR1, items 1 to 4
//! and 6 of `docs/design/room-read.md`, agreed by Cain 2026-12-19).
//!
//! A family doesn't count heads. It asks who of the men coming back is
//! better than its son. So every man who stays is read the way the public
//! sees him, the recruit the same way, and the room is how many of them
//! stand ahead of him:
//!
//! - **A man who has played in college** reads as his last season showed
//!   (`nil_bid::season_read`, the read the portal and the NIL market use),
//!   at his school's own level: a man who played it somewhere else moves
//!   by the step between the two (`recruiting::competition_discount`).
//! - **A recruit, or a man yet to play in college**, reads as his high
//!   school film plus what men of his stars added to theirs in their first
//!   college season ([`Lift`], read from the world's own freshmen the day
//!   after each draft); his place among the kids of his stars moves it.
//! - **How far a man stands ahead** is a chance, not a yes or no: two
//!   public reads are only so sharp ([`SHARP`]), so an even man counts half
//!   and one far behind counts nothing.
//!
//! From those chances come the odds he starts (fewer men ahead than
//! starting places) and the odds he has a real role (fewer than the places
//! that play), and the fact's own size ([`Room::size`]). Eight receivers
//! with none near him is an open room; one quarterback who is better is a
//! shut one.
//!
//! Everything about the room reads this: the fact sheet's `Room` and
//! `QbRivals`, belief in a promise and whether you could have backed it
//! (`folk::pledge`), the hard truth about his place (`pitch::place_shut`),
//! what AI head coaches promise (`folk::ai_promise`) and a quarterback's
//! rivals on signing day (`recruiting::RosterView`). The rest of his
//! decision reads it from lane RR2. No rating anywhere: only what shows.
//! Every size here is proposed, not confirmed.

use std::collections::HashMap;

use super::data::Division;
use super::folk::facts;
use super::nil_bid::season_read;
use super::recruiting::{competition_discount, film_raw, hs_played, recruiting_stars};
use super::{Person, Stage, World};
use crate::player::Level;
use crate::positions::Position;

/// How sharp two public reads are against each other, in rating points: a
/// man this far ahead is ahead 73 times in 100, twice as far 88. A man's
/// next season strays 5 points from the read and a boy's first college
/// season 4.7 (a small world, seed 733), so the gap between the two strays
/// 6.9, which is this scale. Proposed, not confirmed.
pub const SHARP: f64 = 3.8;
/// What a college man adds to his last season by next fall: after his first
/// year there, and after each later one (3.1 and 1.9 on seed 733).
pub const FIRST_YEAR: f64 = 3.0;
pub const MAN_YEAR: f64 = 2.0;
/// What each high school year still to come adds to a boy's film, over the
/// men he'll join (signing day's 3 points a year against `MAN_YEAR`).
pub const BOY_YEAR: f64 = 1.0;
/// The way is clear for him when he starts at least this often: the odds
/// from which a start is a promise you can back (`honest::BACKED`).
/// Proposed, not confirmed.
pub const CLEAR: f64 = 0.8;
/// A quarterback counts as a rival from this chance of being ahead of him.
/// Proposed, not confirmed.
pub const RIVAL: f64 = 0.3;
/// The fewest first-year men of a star group its lift is read from.
const LIFT_MIN: usize = 20;

/// What a first college season showed over the high school film before it,
/// by stars (0 to 5), read from the world's own freshmen. All zero: none
/// read yet, and [`LIFT_START`] stands in.
pub type Lift = [f32; 6];

/// The lift before the world's first read (a new world's first year, a
/// small test world): what FBS men's first seasons showed over their film
/// on seed 733, the few five-stars at the four-stars'.
const LIFT_START: Lift = [-1.4, -1.0, -0.6, -0.5, 0.0, 0.0];

/// The version of [`Lift`] (`World::first_lift_rev`): a file saved before
/// lane RR1 reads 0 and reads it once when it loads.
pub(crate) const LIFT_REV: u8 = 1;

/// Reads the lift from the men whose first college season was the last one
/// played: its play over their last high school season's. A
/// star group with too few men steps up from the one below as that one did.
pub(crate) fn refresh(w: &mut World) {
    let mut by: [Vec<f64>; 6] = Default::default();
    for p in w.people.iter().filter(|p| p.stage == Stage::College) {
        let Some([.., hs, first]) = p.player.history.get(..) else { continue };
        if hs.level.is_college() || !first.level.is_college() {
            continue;
        }
        if let (Some(film), Some(play)) = (hs.performance.get(), first.performance.get()) {
            by[recruiting_stars(p).min(5) as usize].push(play - film);
        }
    }
    if by.iter().all(|v| v.len() < LIFT_MIN) {
        return;
    }
    let mut lift = LIFT_START;
    for (s, v) in by.iter_mut().enumerate() {
        if v.len() >= LIFT_MIN {
            v.sort_by(|a, b| a.total_cmp(b));
            lift[s] = v[v.len() / 2] as f32;
        } else if s > 0 {
            lift[s] = lift[s - 1] + (LIFT_START[s] - LIFT_START[s - 1]);
        }
    }
    w.first_lift = lift;
}

/// A world from before this lane reads the lift once.
pub(crate) fn after_load(w: &mut World) {
    if w.first_lift_rev < LIFT_REV {
        refresh(w);
        w.first_lift_rev = LIFT_REV;
    }
}

/// The lift at a place on the star scale (3.5: the best of the three-stars,
/// 2.5 the last of them), straight between the groups' middles.
fn lift(w: &World, stars: f64) -> f64 {
    let t = if w.first_lift == Lift::default() { &LIFT_START } else { &w.first_lift };
    let x = stars.clamp(0.0, 5.0);
    let k = (x as usize).min(4);
    t[k] as f64 + (x - k as f64) * (t[k + 1] - t[k]) as f64
}

/// Where the services have him: his stars, moved up to half a star by his
/// place among the kids of his stars in the class's national order.
fn standing(w: &World, p: &Person) -> f64 {
    let s = recruiting_stars(p);
    let Some(ranks) = super::scouting::services::class_ranks(w, p.class_of).filter(|_| p.stars > 0) else {
        return s as f64;
    };
    let Some(k) = ranks.ids.iter().position(|&id| id == p.player.id) else { return s as f64 };
    // The order runs by stars, so his group is the stretch around him (a
    // kid who has left the world breaks no stretch).
    let same = |id: &&u32| super::scouting::place(w, **id).is_none_or(|i| w.people[i].stars == p.stars);
    let over = ranks.ids[..k].iter().rev().take_while(same).count() as f64;
    let under = ranks.ids[k + 1..].iter().take_while(same).count() as f64;
    s as f64 + 0.5 - (over + 0.5) / (over + under + 1.0)
}

/// The last season he showed in college, as the market reads it, at his
/// school's own level. None for a man yet to play there, though his high
/// school season may still be the last on his file.
fn shown(w: &World, p: &Person) -> Option<f64> {
    let rows = &p.player.history;
    let (level, play) = match rows.last() {
        Some(h) if h.level.is_college() && h.performance.get().is_some() => (h.level, season_read(w, p)?),
        _ => rows.iter().rev().filter(|h| h.level.is_college()).find_map(|h| Some((h.level, h.performance.get()?)))?,
    };
    let here = w.programs[p.college?].division;
    // The step from the level he played it at to his school's: the small
    // colleges share one level on a man's file.
    let from = match level {
        Level::FBS => Division::FBS,
        Level::FCS => Division::FCS,
        _ if matches!(here, Division::FBS | Division::FCS) => Division::D2,
        _ => here,
    };
    Some(play - competition_discount(from) + competition_discount(here))
}

/// His last high school season on film.
fn film(w: &World, p: &Person) -> f64 {
    if p.stage == Stage::HighSchool && !p.player.position.kicks() {
        return film_raw(p, &hs_played(w));
    }
    let rows = &p.player.history;
    rows.iter()
        .rev()
        .filter(|h| !h.level.is_college())
        .find_map(|h| h.performance.get())
        .or(p.last_performance.get())
        .unwrap_or(p.player.overall())
}

/// What the public expects of him next fall (a recruit: his first fall),
/// at his school's level: a man in college from what he showed there,
/// anyone else from his film and his stars.
pub fn read(w: &World, p: &Person) -> f64 {
    if p.stage == Stage::College {
        let year = if p.college_seasons <= 1 { FIRST_YEAR } else { MAN_YEAR };
        return year + shown(w, p).unwrap_or_else(|| film(w, p) + lift(w, recruiting_stars(p) as f64));
    }
    let years = (p.class_of - w.dates.season - 1).clamp(0, 3) as f64;
    film(w, p) + lift(w, standing(w, p)) + BOY_YEAR * years
}

/// The chance the public has a man who reads `him` ahead of one who reads
/// `me`: a half when they are even.
pub fn ahead(him: f64, me: f64) -> f64 {
    1.0 / (1.0 + ((me - him) / SHARP).exp())
}

/// The odds a room gives him, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Odds {
    /// He starts: fewer men ahead of him than starting places.
    pub start: f64,
    /// He has a real role: fewer ahead of him than places that play.
    pub role: f64,
}

impl Odds {
    /// The same odds as a man who misreads the room by `x` sees them.
    pub fn stray(self, x: f64) -> Odds {
        Odds { start: (self.start + x).clamp(0.0, 1.0), role: (self.role + x).clamp(0.0, 1.0) }
    }
}

/// The room at his spot against him.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Room {
    /// Men at the spot who will still be there when he arrives, and who
    /// won't.
    pub staying: usize,
    pub leaving: usize,
    /// Starting places at the spot, and places that play.
    pub starters: usize,
    pub playing: usize,
    /// Each staying man's chance of being ahead of him.
    pub men: Vec<f64>,
}

impl Room {
    /// The men who have shown more than he has: more likely ahead than not.
    pub fn ahead(&self) -> usize {
        self.men.iter().filter(|&&x| x > 0.5).count()
    }

    /// His odds of a start and of a real role here.
    pub fn odds(&self) -> Odds {
        Odds { start: fewer(&self.men, self.starters), role: fewer(&self.men, self.playing) }
    }

    /// The room as a fact's size: the starting places against them and the
    /// men ahead of him, 1 with nobody ahead, a half with as many ahead as
    /// there are places.
    pub fn size(&self) -> f64 {
        let n = self.starters as f64;
        n / (n + self.men.iter().sum::<f64>())
    }

    /// Nobody he can see keeps him from starting.
    pub fn clear(&self) -> bool {
        self.odds().start >= CLEAR
    }

    /// As many men ahead of him as there are starting places.
    pub fn shut(&self) -> bool {
        self.ahead() >= self.starters
    }
}

/// The chance that fewer than `n` of the men finish ahead of him.
fn fewer(men: &[f64], n: usize) -> f64 {
    // `at[k]`: exactly k of the men read so far are ahead.
    let mut at = vec![0.0; n + 1];
    at[0] = 1.0;
    for &p in men {
        for k in (0..=n).rev() {
            let from = if k > 0 { at[k - 1] } else { 0.0 };
            at[k] = at[k] * (1.0 - p) + from * p;
        }
    }
    at[..n].iter().sum::<f64>().clamp(0.0, 1.0)
}

/// Places that play at a spot: the two-deep, or the one man at the spots
/// where a backup sits.
fn playing(pos: Position, starters: usize) -> usize {
    match pos {
        Position::QB | Position::K | Position::P | Position::LS => starters,
        _ => 2 * starters,
    }
}

/// The room at `i`'s spot at college program `j`, read against him.
pub fn room(w: &World, i: usize, j: usize) -> Room {
    let pos = w.people[i].player.position;
    let me = read(w, &w.people[i]);
    let starters = crate::game::roster::starters(pos).max(1);
    let mut r = Room { starters, playing: playing(pos, starters), ..Room::default() };
    for &k in &w.programs[j].roster {
        let q = &w.people[k];
        if k == i || q.player.position != pos || q.stage != Stage::College {
            continue;
        }
        if q.cal.portal.is_some() || facts::leaving(w, k) {
            r.leaving += 1;
        } else {
            r.staying += 1;
            r.men.push(ahead(read(w, q), me));
        }
    }
    r
}

/// The share of a quarterback's first three seasons a man in the room will
/// still be there: a classmate or this year's freshman all three, a junior
/// one, a senior none.
pub fn seasons_shared(q: &Person, season: i32) -> f64 {
    (5 - super::eligibility::school_year(q, season)).clamp(0, 3) as f64 / 3.0
}

/// The public read (`read`) of every college quarterback and every one
/// signing by class `sign_year`, for signing day: read once before the
/// class signs, by his place in the people.
pub(crate) fn quarterbacks(w: &World, sign_year: i32) -> HashMap<usize, f64> {
    w.people
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            p.player.position == Position::QB
                && match p.stage {
                    Stage::College => true,
                    Stage::HighSchool | Stage::PrepSchool => p.class_of <= sign_year,
                    _ => false,
                }
        })
        .map(|(i, p)| (i, read(w, p)))
        .collect()
}
