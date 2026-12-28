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
//! A man counts as staying when he still has a season left the fall the
//! recruit arrives ([`left_at`]), and each counts over the recruit's first
//! seasons by the share of them he'll still be there ([`Room::years`]).
//!
//! Everything about the room reads this: the fact sheet's `Room` and
//! `QbRivals`, belief in a promise and whether you could have backed it
//! (`folk::pledge`), the hard truth about his place (`pitch::place_shut`),
//! what AI head coaches promise (`folk::ai_promise`), and from lane RR2
//! his choice of school ([`open`]): the early race and the race page
//! (`recruiting::utility_fit`, `six_parts`), the staff's case
//! (`case::backing`), signing day and the portal (`recruiting::RosterView`,
//! read once for every program). His own read of a room carries how sure
//! of himself he is ([`felt`], [`sure`]); what you could back and what a
//! staff promises read the public's ([`room`]). No rating anywhere: only
//! what shows. Every size here is proposed, not confirmed.

use super::data::Division;
use super::nil_bid::season_read;
use super::recruiting::{competition_discount, film_raw, hs_played, recruiting_stars};
use super::{Person, Stage, World};
use crate::player::Level;
use crate::positions::Position;
use crate::same::Same;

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
            v.sort_by(|a, b| a.same_cmp(b));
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
    if p.stars == 0 {
        return s as f64;
    }
    // While the world stands still (`recruiting::PaidScope`) a class's order
    // is read once; otherwise his own place in it, the same read.
    let at = match super::recruiting::kept_places(w, p.class_of, |all| all.get(&p.player.id).copied()) {
        Some(at) => {
            if w.paid_memo.check {
                assert_eq!(at, place_among(w, p), "kept place among his stars, {}", p.player.id);
            }
            at
        }
        None => place_among(w, p),
    };
    let Some((over, under)) = at else { return s as f64 };
    let (over, under) = (over as f64, under as f64);
    s as f64 + 0.5 - (over + 0.5) / (over + under + 1.0)
}

/// The kids of his stars listed over him and under him in his class's
/// national order; None when it doesn't list him. The order runs by stars,
/// so his group is the stretch around him (a kid who has left the world
/// breaks no stretch).
pub(crate) fn place_among(w: &World, p: &Person) -> Option<(u32, u32)> {
    let ranks = super::scouting::services::class_ranks(w, p.class_of)?;
    let k = ranks.ids.iter().position(|&id| id == p.player.id)?;
    let same = |id: &&u32| super::scouting::place(w, **id).is_none_or(|i| w.people[i].stars == p.stars);
    let over = ranks.ids[..k].iter().rev().take_while(same).count();
    let under = ranks.ids[k + 1..].iter().take_while(same).count();
    Some((over as u32, under as u32))
}

/// Every listed kid's [`place_among`] in a class's order, by id, read in one
/// walk of the list.
pub(crate) type Places = std::collections::HashMap<u32, (u32, u32)>;

pub(crate) fn places_among(w: &World, class_of: i32) -> Places {
    let Some(ranks) = super::scouting::services::class_ranks(w, class_of) else { return Places::new() };
    let stars: Vec<Option<u8>> =
        ranks.ids.iter().map(|&id| super::scouting::place(w, id).map(|i| w.people[i].stars)).collect();
    // How many in a row before each kid, along the list, have his stars (or
    // are gone): the places since the last kid of any other stars.
    let run = |along: &mut dyn Iterator<Item = usize>| -> Vec<u32> {
        let mut out = vec![0; stars.len()];
        // By stars: the step after the last kid with them.
        let mut last = [0u32; 6];
        for (step, k) in along.enumerate() {
            let Some(s) = stars[k] else { continue };
            let wall = last.iter().enumerate().filter(|&(x, _)| x != s as usize).map(|(_, &at)| at).max();
            out[k] = step as u32 - wall.unwrap_or(0);
            last[s as usize] = step as u32 + 1;
        }
        out
    };
    let over = run(&mut (0..stars.len()));
    let under = run(&mut (0..stars.len()).rev());
    let mut all = Places::with_capacity(stars.len());
    for (k, &id) in ranks.ids.iter().enumerate().filter(|&(k, _)| stars[k].is_some()) {
        all.entry(id).or_insert((over[k], under[k]));
    }
    all
}

/// The last season he showed in college, as the market reads it, at the
/// level of a school in `here`. None for a man yet to play there, though
/// his high school season may still be the last on his file.
fn shown_at(w: &World, p: &Person, here: Division) -> Option<f64> {
    let rows = &p.player.history;
    let (level, play) = match rows.last() {
        Some(h) if h.level.is_college() && h.performance.get().is_some() => (h.level, season_read(w, p)?),
        _ => rows.iter().rev().filter(|h| h.level.is_college()).find_map(|h| Some((h.level, h.performance.get()?)))?,
    };
    // The step from the level he played it at to the school's: the small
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
    read_in(w, p, p.college.map(|c| w.programs[c].division))
}

/// [`read`] at program `j`'s level: a man at another school read as he
/// would show at `j` (a transfer weighing a school a level up or down is
/// set against its men at their own level).
pub fn read_for(w: &World, p: &Person, j: usize) -> f64 {
    read_in(w, p, Some(w.programs[j].division))
}

fn read_in(w: &World, p: &Person, here: Option<Division>) -> f64 {
    if p.stage == Stage::College {
        let year = if p.college_seasons <= 1 { FIRST_YEAR } else { MAN_YEAR };
        let shown = here.and_then(|d| shown_at(w, p, d));
        return year + shown.unwrap_or_else(|| film(w, p) + lift(w, recruiting_stars(p) as f64));
    }
    let years = (p.class_of - w.dates.season - 1).clamp(0, 3) as f64;
    film(w, p) + lift(w, standing(w, p)) + BOY_YEAR * years
}

/// How sure of himself he is (room read item 7): a competitive kid reads
/// himself up to [`SURE`] points better against the men in the room, so he
/// shrugs off a close rival, and an unsure one as far worse, so he fears
/// him. Only his own read of a room: the room itself, what you could back
/// and what a staff promises read him as the public does.
pub fn sure(p: &Person) -> f64 {
    SURE * ((p.player.personality.competitiveness - 10.5) / 9.5).clamp(-1.0, 1.0)
}

/// How far the surest and the least sure kid move his own read, in rating
/// points: an even man ahead of him 40 times in 100 for the surest (half
/// of [`SHARP`] would be 37). Proposed, not confirmed.
pub const SURE: f64 = 1.5;

/// The season he would first play at a college: a recruit his class's
/// fall, a man in college the next season not yet counted.
pub fn arrival(w: &World, p: &Person) -> i32 {
    let next = super::eligibility::next_season(w);
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => p.class_of.max(next),
        _ => next,
    }
}

/// The seasons a man in college will still be at his school from season
/// `arrival` on, three at most: what he has left there now
/// (`eligibility::seasons_here`), less the seasons he plays before then.
/// 0 when he will be gone before it (out of seasons, or in the portal).
pub fn left_at(w: &World, q: &Person, arrival: i32) -> u8 {
    if q.stage != Stage::College || q.cal.portal.is_some() {
        return 0;
    }
    seasons_from(w, q, arrival, super::eligibility::seasons_here)
}

/// The seasons of `left` that remain from season `arrival` on, three at
/// most.
fn seasons_from(w: &World, q: &Person, arrival: i32, left: fn(&Person, Division, i32) -> u32) -> u8 {
    use super::eligibility as el;
    let next = el::next_season(w);
    let now = left(q, el::division_of(q, &w.programs), next);
    now.saturating_sub((arrival - next).max(0) as u32).min(3) as u8
}

/// The seasons he weighs a room over (`Room::years`): a recruit his first
/// three, a man in college the seasons he has left, wherever he is headed,
/// three at most.
pub fn horizon(w: &World, p: &Person) -> u8 {
    match p.stage {
        Stage::College => seasons_from(w, p, arrival(w, p), super::eligibility::seasons_left).clamp(1, 3),
        _ => 3,
    }
}

/// The chance the public has a man who reads `him` ahead of one who reads
/// `me`: a half when they are even.
pub fn ahead(him: f64, me: f64) -> f64 {
    1.0 / (1.0 + ((me - him) / SHARP).same_exp())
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
    /// And the seasons from his arrival each will still be there, three
    /// at most (`left_at`).
    pub left: Vec<u8>,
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

    /// The room over his first `h` seasons (room read lane RR2): each man
    /// counts by his chance of being ahead times the share of those
    /// seasons he will still be there, so a senior ahead of him is one
    /// season in his way, not his whole road. What his choice of school
    /// weighs (`open`), as a quarterback's rivals always were.
    pub fn years(&self, h: u8) -> Room {
        let h = h.max(1);
        let men = self.men.iter().zip(&self.left).map(|(&x, &l)| x * l.min(h) as f64 / h as f64).collect();
        Room { men, ..self.clone() }
    }

    /// The room on the school grades' own scale, 55 to 99 of 100
    /// (`staff::update_programs`): what it reads as in his choice in the
    /// playing-time grade's place, so every term his appeal weighs keeps
    /// its size and only what is read changed. 0.99 with nobody ahead.
    pub fn as_grade(&self) -> f64 {
        GRADE_LOW + (GRADE_HIGH - GRADE_LOW) * self.size()
    }

    /// What the room is worth to him on signing day's own term
    /// (`recruiting::RosterView::fit`), -1 to 1: 1 when he starts, 0 when
    /// he plays but doesn't start, -1 when he doesn't play.
    pub fn worth(&self) -> f64 {
        let o = self.odds();
        o.start + o.role - 1.0
    }
}

/// `from_men(..)` as he weighs it on signing day, `years(h).worth()`: the
/// same number without building the room, for the millions of offers a
/// signing stage reads.
pub(crate) fn worth_over(pos: Position, starters: usize, men: &[(f64, u8, usize)], who: usize, me: f64, h: u8) -> f64 {
    let playing = playing(pos, starters);
    // Most spots play six men at most.
    const MOST: usize = 12;
    if playing > MOST || starters > playing {
        return from_men(pos, starters, men, who, me).years(h).worth();
    }
    // `fewer` for the places that play; the starting places are its first.
    let mut at = [0.0; MOST + 1];
    at[0] = 1.0;
    for p in over(men, who, me, h) {
        for k in (1..=playing).rev() {
            at[k] = at[k] * (1.0 - p) + at[k - 1] * p;
        }
        at[0] = at[0] * (1.0 - p) + 0.0 * p;
    }
    let below = |n: usize| at[..n].iter().sum::<f64>().clamp(0.0, 1.0);
    below(starters) + below(playing) - 1.0
}

/// `from_men(..)` as his choice weighs it, `years(h).as_grade()`, without
/// building the room.
pub(crate) fn grade_over(starters: usize, men: &[(f64, u8, usize)], who: usize, me: f64, h: u8) -> f64 {
    let n = starters as f64;
    GRADE_LOW + (GRADE_HIGH - GRADE_LOW) * (n / (n + over(men, who, me, h).sum::<f64>()))
}

/// Each man's chance of being ahead of him over his first `h` seasons
/// (`Room::years`), himself aside.
fn over(men: &[(f64, u8, usize)], who: usize, me: f64, h: u8) -> impl Iterator<Item = f64> + '_ {
    let h = h.max(1);
    men.iter().filter(move |m| m.2 != who).map(move |&(x, l, _)| ahead(x, me) * l.min(h) as f64 / h as f64)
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

/// The room at `i`'s spot at college program `j`, read against him as the
/// public sees the two.
pub fn room(w: &World, i: usize, j: usize) -> Room {
    let me = read_for(w, &w.people[i], j);
    room_against(w, i, j, me)
}

/// The room as he reads it himself: [`room`] with his own sureness
/// ([`sure`]). What he says about it and what his choice weighs.
pub fn felt(w: &World, i: usize, j: usize) -> Room {
    room_against(w, i, j, me(w, i, j))
}

/// Where he reads himself against program `j`'s men: the public's read at
/// its level and his own sureness.
pub fn me(w: &World, i: usize, j: usize) -> f64 {
    let p = &w.people[i];
    read_for(w, p, j) + sure(p)
}

/// What the room at `j` is to him in his choice of school (room read item
/// 5): the room as he reads it ([`felt`]) over the seasons he weighs
/// ([`horizon`]), as a fact's size on the school grades' scale
/// ([`Room::as_grade`]). It takes the school-wide playing-time grade's
/// place in his appeal, on the race page and in the staff's case.
pub fn open(w: &World, i: usize, j: usize) -> f64 {
    felt(w, i, j).years(horizon(w, &w.people[i])).as_grade()
}

/// The school grades' scale (`Room::as_grade`).
pub const GRADE_LOW: f64 = 0.55;
pub const GRADE_HIGH: f64 = 0.99;

fn room_against(w: &World, i: usize, j: usize, me: f64) -> Room {
    let pos = w.people[i].player.position;
    // While the world stands still (`recruiting::PaidScope`) the men are
    // read once a program; otherwise here, the same reads.
    let starters = w.programs[j].installed.places(pos).starters;
    let fresh = || room_of(w, i, starters, &men_in(w, j, Some(pos))[0], me);
    let Some(kept) = super::recruiting::kept_men(w, j, |men| room_of(w, i, starters, &men[pos.index()], me)) else {
        return fresh();
    };
    if w.paid_memo.check {
        assert_eq!(kept, fresh(), "kept room, {j} {i} {:?}", w.today);
        w.paid_memo.checked[2].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    kept
}

/// One program's men as [`men_in`] reads them, by position: each man's
/// read, his seasons left and his place in the people.
pub(crate) type Men = Box<[Vec<(f64, u8, usize)>]>;

/// Program `j`'s men in college as the public reads them, by position (or
/// only at `only`): each man's read, his seasons left from next season (0
/// in the portal) and his place in the people, in roster order.
pub(crate) fn men_in(w: &World, j: usize, only: Option<Position>) -> Men {
    use super::eligibility as el;
    let next = el::next_season(w);
    let mut v = vec![Vec::new(); if only.is_some() { 1 } else { crate::positions::POSITION_COUNT }];
    for &k in &w.programs[j].roster {
        let q = &w.people[k];
        let pos = q.player.position;
        if q.stage != Stage::College || only.is_some_and(|o| o != pos) {
            continue;
        }
        let left = if q.cal.portal.is_some() {
            0
        } else {
            el::seasons_here(q, el::division_of(q, &w.programs), next).min(u8::MAX as u32) as u8
        };
        v[if only.is_some() { 0 } else { pos.index() }].push((read(w, q), left, k));
    }
    v.into_boxed_slice()
}

/// The room at `i`'s spot from the men there (`men_in`), against `me`, for
/// the `starters` its offense plays (`Installed::places`).
fn room_of(w: &World, i: usize, starters: usize, men: &[(f64, u8, usize)], me: f64) -> Room {
    let pos = w.people[i].player.position;
    let mut r = Room { starters, playing: playing(pos, starters), ..Room::default() };
    let next = super::eligibility::next_season(w);
    let gone = (arrival(w, &w.people[i]) - next).max(0) as u32;
    for &(x, now, k) in men {
        if k == i {
            continue;
        }
        let left = (now as u32).saturating_sub(gone).min(3) as u8;
        if left == 0 {
            r.leaving += 1;
        } else {
            r.staying += 1;
            r.men.push(ahead(x, me));
            r.left.push(left);
        }
    }
    r
}

/// A room from men already read (each man's public read, his seasons from
/// the arrival and his place in the people; `recruiting::RosterView`),
/// against `me`, without `who`, for the `starters` its offense plays.
pub(crate) fn from_men(pos: Position, starters: usize, men: &[(f64, u8, usize)], who: usize, me: f64) -> Room {
    let mut r = Room { starters, playing: playing(pos, starters), ..Room::default() };
    for &(x, left, _) in men.iter().filter(|m| m.2 != who) {
        r.staying += 1;
        r.men.push(ahead(x, me));
        r.left.push(left);
    }
    r
}
