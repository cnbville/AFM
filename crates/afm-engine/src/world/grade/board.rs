//! The public's read of a class and each club's own, from the grade
//! (`cards::Past`). The record is the same for everybody. What the film
//! flatters or hides, everybody gets wrong together ([`SHARED`]); what one
//! desk or one club gets wrong is its own. Nothing here knows a rating: a
//! misread is drawn from a key, never from how far a read is from the
//! truth. Every size is proposed, not confirmed.

use super::cards::Past;
use super::draft_day;
use super::formula::{Grade, M, Table, points};
use super::prices::{Graded, Prices, best};
use crate::game::roster::{OffScheme, Shell};
use crate::positions::{POSITION_COUNT, Position};
use crate::same::Same;
use crate::world::early_entry;
use crate::world::red_flags;
use crate::world::season::key_normal;
use crate::world::systems::Installed;
use crate::world::{DraftParts, DraftRead, Stage, World};
use rayon::prelude::*;
use std::collections::HashMap;

/// What everyone gets wrong about a man, in grade points, for a man seen
/// [`SEEN`] of the way: the media and all 32 clubs alike.
const SHARED: f64 = 1.0;
/// What the public boards get wrong on top (the clubs' own is in
/// `pro::scouts::read_shown`).
const MEDIA: f64 = 1.0;
/// How much of a man (`Grade::seen`) the misreads' sizes are for; one seen
/// less is misread more, by how far such men land from their grades.
const SEEN: f64 = 0.75;

// --- Board numbers --------------------------------------------------------------------------

/// Where a man goes as the number every board of the game shows: (pick,
/// number), about the numbers the public's and the clubs' boards had at those
/// picks before.
const MARKS: [(f64, f64); 10] = [
    (1.0, 88.0),
    (5.0, 85.0),
    (10.0, 83.0),
    (32.0, 78.5),
    (64.0, 76.0),
    (100.0, 74.0),
    (160.0, 72.0),
    (257.0, 70.0),
    (500.0, 67.3),
    (1000.0, 64.3),
];

/// The board number of the log of a pick. A better man than the first pick
/// goes on past it.
pub(crate) fn number_at(log_pick: f64) -> f64 {
    let at = |k: usize| (MARKS[k].0.same_ln(), MARKS[k].1);
    let k = (1..MARKS.len() - 1).find(|&k| log_pick <= at(k).0).unwrap_or(MARKS.len() - 1);
    let ((x0, y0), (x1, y1)) = (at(k - 1), at(k));
    y0 + (y1 - y0) * (log_pick - x0) / (x1 - x0)
}

/// The log of the pick a board number stands for.
pub(crate) fn log_pick(number: f64) -> f64 {
    let at = |k: usize| (MARKS[k].0.same_ln(), MARKS[k].1);
    let k = (1..MARKS.len() - 1).find(|&k| number >= at(k).1).unwrap_or(MARKS.len() - 1);
    let ((x0, y0), (x1, y1)) = (at(k - 1), at(k));
    x0 + (x1 - x0) * (number - y0) / (y1 - y0)
}

/// How much of a club's need for a man, in the need's points, moves him on
/// its board, in logs of the pick: a need of 3 takes him about a third
/// earlier than he goes.
const NEED: f64 = 0.145;

/// What a man is worth to a club, as a board number: his own, moved by the
/// club's `need` for his position in points and by `later`, in logs of the
/// pick.
pub(crate) fn for_club(number: f64, need: f64, later: f64) -> f64 {
    number_at(log_pick(number) - super::size("NEED", NEED) * need + later)
}

// --- The class ------------------------------------------------------------------------------

/// What anyone can make of one man.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Shown {
    pub grade: Grade,
    /// What everybody gets wrong about him, in grade points.
    pub shared: f64,
    /// How much further a read of him misses than one of a man seen
    /// [`SEEN`] of the way.
    pub unsure: f64,
    /// His height, weight and forty against the class at his position, in
    /// spreads: big is up, fast is up; 0 for what nobody measured.
    pub size: f64,
    pub speed: f64,
    /// What he does better on film, the first or the second of the two ways
    /// his position is played (`ways`), in grade points: the first is up.
    pub way: f64,
}

/// The men of a class as their records show them, and what grades go for.
pub(crate) struct Class {
    men: HashMap<usize, Shown>,
    pub prices: Prices,
    /// How many of them the film graded (`Table::film`).
    filmed: usize,
}

/// The two ways a position's job is played, as the film tells them apart: a
/// lineman's pass sets and run blocks, a corner's or safety's man coverage
/// and the rest, a quarterback's deep ball and quick game, a receiver who
/// beats his man and one who is schemed open.
fn ways(pos: Position) -> Option<(&'static [M], &'static [M])> {
    use Position::*;
    Some(match pos {
        OT | IOL => (&[M::PassBlock, M::PressureAllowed], &[M::RunBlock, M::RunBlockWins]),
        CB | S => (&[M::ManClosed, M::TargetsSaved], &[M::RunGrade, M::CatchStopped, M::Tackles]),
        QB => (&[M::CpDeep, M::AirYards], &[M::CpShort, M::QuickThrow]),
        WR => (&[M::ManOpen, M::Contested], &[M::YardsRoute, M::EpaRoute]),
        _ => return None,
    })
}

/// How far a club's systems lean to the first way (1) or the second (-1).
fn leans(pos: Position, inst: &Installed) -> f64 {
    use Position::*;
    match pos {
        OT | IOL => match inst.offense() {
            OffScheme::AirRaid => 1.0,
            OffScheme::WestCoast => 0.5,
            OffScheme::SpreadOption => 0.0,
            OffScheme::WideZone => -0.3,
            OffScheme::PowerGap => -0.8,
            OffScheme::WingT | OffScheme::Option => -1.0,
        },
        CB | S => match inst.shell() {
            Shell::ManPressure => 1.0,
            Shell::Quarters => 0.0,
            Shell::Cover3 => -0.4,
            Shell::Cover2 => -0.8,
        },
        QB => match inst.offense() {
            OffScheme::WestCoast => -1.0,
            OffScheme::AirRaid | OffScheme::SpreadOption => -0.3,
            OffScheme::WideZone | OffScheme::PowerGap | OffScheme::WingT | OffScheme::Option => 0.7,
        },
        WR => match inst.offense() {
            OffScheme::PowerGap | OffScheme::WideZone => 0.7,
            OffScheme::WestCoast | OffScheme::WingT | OffScheme::Option => 0.0,
            OffScheme::AirRaid | OffScheme::SpreadOption => -0.7,
        },
        _ => 0.0,
    }
}

/// How a man fits what a club runs, from what he does on film (-1 to 1).
/// None where his position plays the same everywhere or his film doesn't
/// tell the two ways apart.
pub(crate) fn fit(pos: Position, man: &Shown, inst: &Installed) -> Option<f64> {
    ways(pos)?;
    (man.way != 0.0).then(|| (man.way / 3.0).clamp(-1.0, 1.0) * leans(pos, inst))
}

impl Class {
    /// Every one of `people` (places in the people list) as his record shows
    /// him for the draft of `draft_year`.
    pub fn of(w: &World, people: &[usize], draft_year: i32) -> Class {
        let past = Past::of(w);
        let day = draft_day(draft_year);
        let seed = w.options.seed as u64 ^ (draft_year as u64) << 32;
        let rows: Vec<(usize, Shown, [Option<f64>; 3], bool)> = people
            .par_iter()
            .map(|&i| {
                let p = &w.people[i];
                let (card, table) = past.card(p, day);
                let grade = super::formula::grade(&card, table).expect("weights at every position");
                let sure = table.unsure(SEEN);
                let unsure = if sure > 0.0 { grade.unsure / sure } else { 1.0 };
                let shared =
                    crate::tune::get("SHARED", SHARED) * unsure * key_normal(seed ^ 0x5EE4, p.player.id as u64);
                let [mut a, mut b] = [0.0; 2];
                if let Some((first, second)) = ways(p.player.position) {
                    for (m, v) in points(&card, table) {
                        if first.contains(&m) {
                            a += v;
                        } else if second.contains(&m) {
                            b += v;
                        }
                    }
                }
                let marks = [super::formula::HEIGHT, super::formula::WEIGHT, super::formula::FORTY];
                let shown = Shown { grade, shared, unsure, size: 0.0, speed: 0.0, way: a - b };
                (i, shown, marks.map(|k| card.tests[k]), std::ptr::eq(table, Table::film()))
            })
            .collect();
        // The class at each position, for what stands out about a man's body.
        let mut sums = [[[0.0f64; 3]; 3]; POSITION_COUNT];
        for (i, _, marks, _) in &rows {
            let s = &mut sums[w.people[*i].player.position.index()];
            for (t, x) in s.iter_mut().zip(marks) {
                if let Some(x) = x {
                    t[0] += 1.0;
                    t[1] += x;
                    t[2] += x * x;
                }
            }
        }
        let filmed = rows.iter().filter(|r| r.3).count();
        let men = rows
            .into_iter()
            .map(|(i, mut shown, marks, _)| {
                let s = &sums[w.people[i].player.position.index()];
                let z = |k: usize| {
                    let ([n, y, yy], Some(x)) = (s[k], marks[k]) else { return 0.0 };
                    let mean = y / n;
                    let sd = (yy / n - mean * mean).max(0.0).sqrt();
                    if n < 8.0 || sd <= 0.0 { 0.0 } else { ((x - mean) / sd).clamp(-1.5, 1.5) }
                };
                shown.size = 0.5 * (z(0) + z(1));
                shown.speed = -z(2);
                (i, shown)
            })
            .collect();
        Class { men, prices: Prices::of(w), filmed }
    }

    pub fn get(&self, i: usize) -> Shown {
        self.men.get(&i).copied().unwrap_or(Shown { unsure: 1.0, ..Default::default() })
    }

    /// The board number his record comes to, with what everyone gets wrong
    /// about him and nobody's own miss.
    pub fn number(&self, w: &World, i: usize) -> f64 {
        let (p, s) = (&w.people[i], self.get(i));
        slid(self.prices.number(p.player.position, s.grade.grade + s.shared), red_flags::cost(p))
    }
}

/// A board number moved down by what his record costs him, in logs of the
/// pick. The grade says how good he is, and trouble doesn't change that: it
/// changes where he goes.
pub(crate) fn slid(number: f64, cost: f64) -> f64 {
    if cost == 0.0 { number } else { number_at(log_pick(number) + cost) }
}

/// The public's read of one man.
pub(crate) struct Row {
    /// His place in the people list.
    pub i: usize,
    /// His grade, its board number and the round it projects to.
    pub read: DraftRead,
    /// What the grade is made of.
    pub parts: DraftParts,
    /// Where he would go among the men who will be in the draft, on its scale
    /// (1.0 the top pick, 8.0 just past the last), and the chance he is in it
    /// (`early_entry::open::places`).
    pub place: f64,
    there: f64,
}

/// The public's read of `people` for the draft of `draft_year`, best first.
fn public(w: &World, class: &Class, people: &[usize], draft_year: i32) -> Vec<Row> {
    let seed = w.options.seed as u64 ^ (draft_year as u64) << 32;
    let slots = crate::world::recruiting::read_slots(w);
    let mut rows: Vec<(usize, DraftRead, DraftParts)> = people
        .iter()
        .map(|&i| {
            let p = &w.people[i];
            let s = class.get(i);
            let media = MEDIA * s.unsure * key_normal(seed ^ 0x3ED1A, p.player.id as u64);
            let grade = s.grade.grade + s.shared + media;
            let [made, room, tests] = [s.grade.parts.production(), s.grade.parts.age, s.grade.parts.tests];
            let score = slid(class.prices.number(p.player.position, grade), red_flags::cost(p));
            let read = DraftRead { grade, score, round: 8 };
            let parts = DraftParts {
                film: (grade - made - room - tests) as f32,
                made: made as f32,
                room: room as f32,
                tests: tests as f32,
            };
            (i, read, parts)
        })
        .collect();
    rows.sort_by(|a, b| b.1.score.same_cmp(&a.1.score).then(a.0.cmp(&b.0)));
    let places = early_entry::open::places(w, rows.iter().map(|r| r.0), draft_year, slots as f64);
    rows.into_iter()
        .zip(places)
        .map(|((i, read, parts), (place, there))| {
            let ahead = ((place - 1.0) / 7.0 * slots as f64).round() as usize;
            let round = if ahead < slots { crate::career::draft_round(ahead as u32 + 1, slots as u32) } else { 8 };
            Row { i, read: DraftRead { round, ..read }, parts, place, there }
        })
        .collect()
}

/// The public reads everyone who could be in the draft of `draft_year`: what
/// the class looks like sets the prices (`Prices`), and the prices put its
/// men in order. A man who hasn't said counts in the class by the chance he
/// goes, and the round he hears counts only the men who will be there.
pub(crate) fn read(w: &mut World, people: &[usize], draft_year: i32) -> Vec<Row> {
    let mut class = Class::of(w, people, draft_year);
    let sure = |w: &World, i: usize| {
        w.people[i].stage == Stage::Declared
            || crate::world::recruiting::exhausted(&w.people[i], &w.programs, draft_year)
    };
    let known = people.iter().all(|&i| sure(w, i));
    let mut there: HashMap<usize, f64> = people.iter().map(|&i| (i, if sure(w, i) { 1.0 } else { 0.2 })).collect();
    let mut turns = if known { 1 } else { 4 };
    loop {
        let men: Vec<_> = people
            .iter()
            .map(|&i| {
                let (p, s) = (&w.people[i], class.get(i));
                (p.player.position, p.player.id, s.grade.grade + s.shared, s.unsure, there[&i])
            })
            .collect();
        // Most of a list plays below the FCS, where nobody films a season.
        let filmed = 10 * class.filmed > people.len();
        w.draft_film.market.now = Some(Graded { year: draft_year, filmed, best: best(w, filmed, &men) });
        class.prices = Prices::of(w);
        let rows = public(w, &class, people, draft_year);
        turns -= 1;
        if turns == 0 {
            return rows;
        }
        for x in rows {
            there.insert(x.i, x.there);
        }
    }
}

/// Everyone the public has a read on, read by his record: the day the
/// combined grade takes over (`grade::start`). What he plans to do stays.
pub(crate) fn read_again(w: &mut World) {
    let people: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].cal.draft_read.is_some()).collect();
    let year = crate::world::pro::scouts::coming_draft(w);
    super::tested_before(w, &people);
    let rows = read(w, &people, year);
    set(w, rows);
}

/// The reads go on their men, and the desks' next boards read them.
fn set(w: &mut World, rows: Vec<Row>) {
    for x in rows {
        let cal = &mut w.people[x.i].cal;
        cal.draft_read = Some(x.read);
        cal.draft_parts = Some(x.parts);
        cal.pro_position = None;
    }
    w.scouting.public.reading = None;
}

/// The public reads the men who are in the draft again: once the class is
/// set, and as each of their test days comes in.
pub(crate) fn read_class(w: &mut World) {
    let people: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::Declared && w.people[i].cal.draft_read.is_some())
        .collect();
    let year = crate::world::pro::scouts::coming_draft(w);
    super::tested_before(w, &people);
    let rows = read(w, &people, year);
    set(w, rows);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_and_its_pick_are_two_sides_of_one_scale() {
        for (pick, n) in MARKS {
            assert!((number_at(f64::same_ln(pick)) - n).abs() < 1e-9);
        }
        for k in 0..200 {
            let pick = 0.5 * 1.045f64.same_powi(k);
            assert!((log_pick(number_at(pick.same_ln())) - pick.same_ln()).abs() < 1e-9, "pick {pick:.1}");
        }
    }

    #[test]
    fn a_need_moves_a_man_up_and_a_set_quarterback_moves_him_down() {
        let n = number_at(f64::same_ln(40.0));
        assert!((for_club(n, 0.0, 0.0) - n).abs() < 1e-9);
        assert!(for_club(n, 3.0, 0.0) > n);
        assert!(for_club(n, -1.5, 0.0) < n);
        assert!(for_club(n, 0.0, 1.5) < n);
        // The same need moves the 200th man of a class as many times over as
        // the 40th.
        let up = |pick: f64| (log_pick(for_club(number_at(pick.same_ln()), 2.0, 0.0)) - pick.same_ln()).same_exp();
        assert!((up(40.0) - up(200.0)).abs() < 1e-9);
    }
}
