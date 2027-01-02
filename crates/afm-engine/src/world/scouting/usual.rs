//! The usual man a rating is read beside, by level and position, for the
//! words your staff and the tape use.
//!
//! Every position has its own usual man in every rating: the usual NFL
//! starting tackle's Footwork sits far under a receiver's, a quarterback's
//! Composure far over a tackle's. One mark a level for every position told a
//! coach only where a man lines up. So nothing here lumps positions.
//!
//! **A skill or a body rating** says how good he is, so it is read beside
//! the men your staff sets him against at his position (`yard`, `Mark`):
//! - a man who plays, the starters: your level's for a coach there, the ones
//!   the Attributes tab's marks come from (`world::norms`);
//! - a boy a college staff recruits, the class its level signs, and a
//!   college man a club watches, the class the draft picks from: as many of
//!   the best at his position as the level has starting jobs there, once the
//!   levels above have theirs (`Yard::Recruits`, `Yard::Draft`). Beside the
//!   usual high school starter nearly every skill of a five-star is a
//!   standout, which tells a coach nothing about him.
//!
//! A standout is the best tenth or so of them.
//!
//! **What a man is like** (Cain's personality answer 6, 26 December 2026):
//! his effort, discipline, toughness, composure, concentration,
//! competitiveness and physicality (`LIKE`). Better players also play
//! harder, calmer and cleaner: over a world's men at one level and position
//! each of these climbs about three quarters of a point with each point of
//! overall, as straight at the top as at the bottom. Read beside the men as
//! good as he is (`Line`), a rating tells what his grade doesn't: of two men
//! with one grade, who runs when the play goes away from him, who keeps his
//! head, who draws the flags.
//!
//! **What stands out in him**, his best and his worst for a report's words,
//! is every rating beside the men at his position as good as he is
//! (`beside`): a tackle's worst is his feet when they are bad for a tackle
//! like him, not because he is a tackle.
//!
//! The world's own men set all of it, read again each week, since where a
//! level sits drifts with the world. It only picks words and answers the
//! film room's questions: no game, grade, board or growth reads it.

use std::sync::{Arc, Mutex};

use rayon::prelude::*;

use super::film::words;
use crate::attributes::{ATTRIBUTE_COUNT, Attr};
use crate::game::roster::starters;
use crate::player::Level;
use crate::positions::Position;
use crate::same::Same;
use crate::world::grade::skills::all_yours;
use crate::world::norms::{self, Pool};
use crate::world::pro::other;
use crate::world::scouting::public;
use crate::world::scouting::readers::{self, Staff};
use crate::world::{Person, Stage, World, division_level};

const LEVELS: usize = 5;
const SPOTS: usize = Position::ALL.len();
/// The ratings that say what a man is like, not what he is taught.
const LIKE: [Attr; 7] = [
    Attr::Motor,
    Attr::Discipline,
    Attr::Toughness,
    Attr::Composure,
    Attr::Concentration,
    Attr::Competitiveness,
    Attr::Physicality,
];
/// Whether a rating says what a man is like.
#[cfg(feature = "debug")]
pub(crate) fn is_like(a: Attr) -> bool {
    LIKE.contains(&a)
}

/// Fewer men than this at a level and position are read with the position's
/// men at every level (a small world's small colleges). The NFL's 32
/// kickers stand on their own.
const ENOUGH: f64 = 25.0;
/// The fewest starters a skill is read beside, as the Attributes tab's
/// marks (`norms`); a small world with fewer reads the level's one mark.
const STARTERS: usize = 12;

/// The men a skill is read beside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Yard {
    /// High school starters: a graduating class's, or every class's.
    Class(i32),
    School,
    Fbs,
    Fcs,
    Small,
    Nfl,
    /// Another pro league's (`pro::other`).
    League(u8),
    /// The boys of a graduating class a college level signs (`norms::tier`).
    Recruits(i32, u8),
    /// The men in the coming draft an NFL club could come home with.
    Draft,
}

impl Yard {
    fn pool(self) -> Option<Pool> {
        let hs = |grade| Pool::Hs { state: None, class: None, grade };
        Some(match self {
            Yard::Class(y) => hs(y),
            Yard::School => hs(0),
            Yard::Fbs => Pool::College(0),
            Yard::Fcs => Pool::College(1),
            Yard::Small => Pool::College(2),
            Yard::Nfl => Pool::Nfl,
            Yard::League(_) | Yard::Recruits(..) | Yard::Draft => return None,
        })
    }

    /// The level's one mark, for a world too small to show a position's own.
    fn bare(self) -> Mark {
        let mark = words::level_mark(match self {
            Yard::Class(_) | Yard::School | Yard::Recruits(..) => Stage::HighSchool,
            Yard::Nfl => Stage::Pro,
            _ => Stage::College,
        });
        Mark { rating: mark, spread: words::BAND }
    }
}

/// The usual man's rating there, and how far those men sit apart in it.
#[derive(Clone, Copy, Debug)]
struct Mark {
    rating: f64,
    spread: f64,
}

/// What men of a level at a position are like, by how good they are.
#[derive(Clone, Copy, Debug)]
struct Line {
    /// The usual man's rating at `at` overall, and how it climbs from there.
    rating: f64,
    at: f64,
    climb: f64,
    /// How far men as good as each other sit apart.
    spread: f64,
}

impl Line {
    /// The usual man's rating among men of `overall`.
    fn usual(&self, overall: f64) -> f64 {
        self.rating + self.climb * (overall - self.at)
    }
}

/// The week's yardsticks, each by position and rating.
struct Lines {
    /// By level (`Level`'s order).
    men: Vec<[[Line; ATTRIBUTE_COUNT]; SPOTS]>,
    marks: Vec<(Yard, [[Mark; ATTRIBUTE_COUNT]; SPOTS])>,
}

/// The yardsticks of the week they were read in, for the staff they were
/// read by. Not saved.
#[derive(Default)]
pub(crate) struct Memo(Mutex<Option<(When, Arc<Lines>)>>);

type When = (i32, Option<Staff>);

/// Sums for one line: men, overall, the rating and their products.
type Sums = [f64; 6];
type Table = Vec<[[Sums; ATTRIBUTE_COUNT]; SPOTS]>;

fn add(a: &mut Sums, b: &Sums) {
    a.iter_mut().zip(b).for_each(|(x, y)| *x += y);
}

/// The line through `s`, or None for too few men.
fn fit(s: &Sums) -> Option<Line> {
    let [n, x, y, xx, xy, yy] = *s;
    if n < ENOUGH {
        return None;
    }
    let (at, rating) = (x / n, y / n);
    let (vx, vy, c) = (xx / n - at * at, yy / n - rating * rating, xy / n - at * rating);
    let climb = if vx > 1.0 { c / vx } else { 0.0 };
    Some(Line { rating, at, climb, spread: (vy - climb * c).max(0.0).sqrt().max(1.0) })
}

/// The level a man plays or played at; a man between teams reads with the
/// level he is looking for a place in.
fn level(w: &World, p: &Person) -> Level {
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => Level::HS,
        Stage::College | Stage::Declared => p.college.map_or(Level::FBS, |c| division_level(w.programs[c].division)),
        _ => Level::NFL,
    }
}

/// Your level's own starters: the bar "at our level".
pub(crate) fn ours(w: &World) -> Option<Yard> {
    Some(match readers::seat_staff(w)? {
        Staff::Club(_) => Yard::Nfl,
        Staff::League(t) => Yard::League(other::league_of(t)),
        Staff::Program(p) => match norms::tier(w.programs[p].division) {
            0 => Yard::Fbs,
            1 => Yard::Fcs,
            _ => Yard::Small,
        },
        Staff::School(_) => Yard::School,
    })
}

/// The men your staff reads a man's skills beside: a boy it could sign
/// beside the class its level signs, a man it could draft beside the class
/// in the draft, a man of its own level or one it could bring in beside its
/// level's starters, anybody else beside the starters where he plays.
fn yard(w: &World, p: &Person) -> Yard {
    let ours = ours(w);
    match (level(w, p), ours) {
        (Level::HS, Some(Yard::Fbs)) => Yard::Recruits(p.class_of, 0),
        (Level::HS, Some(Yard::Fcs)) => Yard::Recruits(p.class_of, 1),
        (Level::HS, Some(Yard::Small)) => Yard::Recruits(p.class_of, 2),
        (Level::HS, _) => Yard::Class(p.class_of),
        (Level::NFL, Some(y @ Yard::League(_))) => y,
        (Level::NFL, _) => Yard::Nfl,
        (_, Some(Yard::Nfl)) => Yard::Draft,
        (_, Some(y @ (Yard::Fbs | Yard::Fcs | Yard::Small))) => y,
        (Level::FBS, _) => Yard::Fbs,
        (Level::FCS, _) => Yard::Fcs,
        (Level::SmallCollege, _) => Yard::Small,
    }
}

/// A man who plays somewhere today.
fn plays(p: &Person) -> bool {
    match p.stage {
        Stage::HighSchool => true,
        Stage::College => p.college.is_some(),
        Stage::Pro => p.pro.as_ref().is_some_and(|c| c.team.is_some()),
        _ => false,
    }
}

fn read(w: &World) -> Lines {
    let (men, marks) = rayon::join(|| lines(w), || marks(w));
    Lines { men, marks }
}

/// What men are like by how good they are, at each level and position.
fn lines(w: &World) -> Vec<[[Line; ATTRIBUTE_COUNT]; SPOTS]> {
    const PART: usize = 65536;
    let empty = || -> Table { vec![[[[0.0; 6]; ATTRIBUTE_COUNT]; SPOTS]; LEVELS] };
    // Whole parts added up in the people's own order: one world, one line.
    let parts: Vec<Table> = w
        .people
        .par_chunks(PART)
        .map(|people| {
            let mut t = empty();
            for p in people.iter().filter(|p| plays(p)) {
                let x = p.player.overall();
                let at = &mut t[level(w, p) as usize][p.player.position.index()];
                for (s, a) in at.iter_mut().zip(Attr::ALL) {
                    let y = p.player.attributes.get(a);
                    add(s, &[1.0, x, y, x * x, x * y, y * y]);
                }
            }
            t
        })
        .collect();
    let mut sums = empty();
    for part in &parts {
        for (a, b) in sums.iter_mut().flatten().flatten().zip(part.iter().flatten().flatten()) {
            add(a, b);
        }
    }
    // A position hardly anybody plays anywhere reads the level's one mark.
    let bare = |l: usize| {
        let m = match l {
            0 => Yard::School,
            4 => Yard::Nfl,
            _ => Yard::Fbs,
        }
        .bare();
        Line { rating: m.rating, at: m.rating, climb: 0.0, spread: m.spread }
    };
    let everywhere = |k: usize, a: usize| {
        let mut all = [0.0; 6];
        sums.iter().for_each(|l| add(&mut all, &l[k][a]));
        fit(&all)
    };
    (0..LEVELS)
        .map(|l| {
            std::array::from_fn(|k| {
                std::array::from_fn(|a| fit(&sums[l][k][a]).or_else(|| everywhere(k, a)).unwrap_or_else(|| bare(l)))
            })
        })
        .collect()
}

/// The usual starters: every high school class's, each level's, and each
/// other pro league's with teams in the world.
fn marks(w: &World) -> Vec<(Yard, Marks)> {
    crate::world::grade::skills::read_everyone(w);
    let mut yards = vec![Yard::School, Yard::Fbs, Yard::Fcs, Yard::Small, Yard::Nfl];
    let boys = w.high_schools.iter().flat_map(|s| &s.roster).filter_map(|&i| w.people.get(i));
    let mut classes: Vec<i32> = boys.filter(|p| p.stage == Stage::HighSchool).map(|p| p.class_of).collect();
    classes.sort_unstable();
    classes.dedup();
    yards.extend(classes.iter().copied().map(Yard::Class));
    let mut leagues: Vec<u8> =
        (0..w.others.teams.len()).filter(|&t| !w.others.teams[t].roster.is_empty()).map(other::league_of).collect();
    leagues.sort_unstable();
    leagues.dedup();
    yards.extend(leagues.into_iter().map(Yard::League));
    let mut out: Vec<_> =
        yards.into_par_iter().map(|y| (y, std::array::from_fn(|k| mark(w, y, Position::ALL[k])))).collect();
    out.extend(classes.par_iter().flat_map_iter(|&c| signed(w, c)).collect::<Vec<_>>());
    out.push((Yard::Draft, drafted(w)));
    out
}

type Marks = [[Mark; ATTRIBUTE_COUNT]; SPOTS];

/// Men by position, the best at each first.
fn ranked<'a>(w: &World, men: impl Iterator<Item = &'a usize>) -> [Vec<usize>; SPOTS] {
    let mut at: [Vec<(f64, usize)>; SPOTS] = Default::default();
    men.for_each(|&i| at[w.people[i].player.position.index()].push((w.people[i].player.overall(), i)));
    at.map(|mut v| {
        v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        v.into_iter().map(|x| x.1).collect()
    })
}

/// The boys of a class each college level signs: as many at a position as
/// the level has starting jobs there, the best to the FBS, the next to the
/// FCS, the next to the small colleges. A level left with too few reads
/// beside the whole class.
fn signed(w: &World, class: i32) -> [(Yard, Marks); 3] {
    let boys: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].class_of == class && level(w, &w.people[i]) == Level::HS).collect();
    let at = ranked(w, boys.iter());
    let mut teams = [0usize; 3];
    w.programs.iter().filter(|p| p.plays(w.year)).for_each(|p| teams[norms::tier(p.division) as usize] += 1);
    std::array::from_fn(|t| {
        let marks = std::array::from_fn(|k| {
            let (all, jobs) = (&at[k], starters(Position::ALL[k]));
            let from = (teams[..t].iter().sum::<usize>() * jobs).min(all.len());
            let to = (from + teams[t] * jobs).min(all.len());
            let men = if to - from < STARTERS { &all[..] } else { &all[from..to] };
            of_men(w, men, Yard::Recruits(class, t as u8))
        });
        (Yard::Recruits(class, t as u8), marks)
    })
}

/// The coming draft's men a club could come home with, drafted or signed
/// after it: as many at a position as the league has starting jobs there.
fn drafted(w: &World) -> Marks {
    let year = public::draft_year(w);
    let men: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Declared || (p.stage == Stage::College && p.college.is_some() && public::senior(p, year))
        })
        .collect();
    let at = ranked(w, men.iter());
    let clubs = (0..w.clubs.len()).filter(|&t| crate::world::franchise::active_in(w, t, w.year)).count();
    std::array::from_fn(|k| {
        let n = clubs * starters(Position::ALL[k]);
        of_men(w, &at[k][..n.min(at[k].len())], Yard::Draft)
    })
}

/// The usual starter at a position on a yard, rating by rating.
fn mark(w: &World, y: Yard, pos: Position) -> [Mark; ATTRIBUTE_COUNT] {
    let men = match (y, y.pool()) {
        (Yard::League(k), _) => (0..w.others.teams.len())
            .filter(|&t| other::league_of(t) == k)
            .flat_map(|t| {
                let roster: Vec<usize> = w.others.teams[t].roster.iter().map(|&i| i as usize).collect();
                norms::starters_of(w, &roster, Stage::Pro, pos)
            })
            .collect(),
        (_, Some(pool)) => norms::starters_in(w, pool, pos),
        _ => Vec::new(),
    };
    of_men(w, &men, y)
}

/// The usual one of these men, rating by rating.
fn of_men(w: &World, men: &[usize], y: Yard) -> [Mark; ATTRIBUTE_COUNT] {
    if men.len() < STARTERS {
        return [y.bare(); ATTRIBUTE_COUNT];
    }
    let n = men.len() as f64;
    // As his own rating is read: at a club that drafts by the record, what
    // the record says of each (`grade::skills::yours`), which keeps closer
    // to the usual man than the men themselves do.
    let each: Vec<_> = men.iter().map(|&i| all_yours(w, i)).collect();
    std::array::from_fn(|a| {
        let mean = each.iter().map(|r| r[a]).sum::<f64>() / n;
        let var = each.iter().map(|r| (r[a] - mean) * (r[a] - mean)).sum::<f64>() / n;
        Mark { rating: mean, spread: var.sqrt().max(1.0) }
    })
}

fn week(w: &World) -> Arc<Lines> {
    let when = (w.today.0.div_euclid(7), readers::seat_staff(w));
    let memo = || w.usual_men.0.lock().unwrap_or_else(|e| e.into_inner());
    let kept = memo().as_ref().filter(|x| x.0 == when).map(|x| x.1.clone());
    // Read with the lock let go: it is worked out on every core.
    kept.unwrap_or_else(|| {
        let l = Arc::new(read(w));
        *memo() = Some((when, l.clone()));
        l
    })
}

/// The men at his level and position by how good they are, in a rating.
fn line(w: &World, p: &Person, a: Attr) -> Line {
    week(w).men[level(w, p) as usize][p.player.position.index()][a.index()]
}

/// The usual man at a position on a yard, in a skill or a body rating.
fn usual(w: &World, y: Yard, pos: Position, a: Attr) -> Mark {
    let lines = week(w);
    let on = |y: Yard| lines.marks.iter().find(|x| x.0 == y).map(|x| x.1[pos.index()][a.index()]);
    // A class with nobody left at the high schools (a man at a prep school)
    // reads beside the oldest there.
    let oldest = || lines.marks.iter().filter_map(|x| if let Yard::Class(c) = x.0 { Some(c) } else { None }).min();
    let instead = || match y {
        Yard::Class(_) => on(Yard::Class(oldest()?)),
        Yard::Recruits(_, t) => on(Yard::Recruits(oldest()?, t)),
        _ => None,
    };
    on(y).or_else(instead).unwrap_or_else(|| y.bare())
}

/// How far a rating is over the usual one among the men at his level and
/// position as good as `overall`, in rating points: what stands out in him.
pub fn beside(w: &World, p: &Person, overall: f64, a: Attr, rating: f64) -> f64 {
    rating - line(w, p, a).usual(overall)
}

/// How far a rating clears the usual one, in rating points: what a man is
/// like (`LIKE`) over the men as good as `overall`, a skill or a body rating
/// over the usual starter at his position on `y`.
pub(crate) fn clears(w: &World, y: Yard, p: &Person, overall: f64, a: Attr, rating: f64) -> f64 {
    if LIKE.contains(&a) { beside(w, p, overall, a, rating) } else { rating - usual(w, y, p.player.position, a).rating }
}

/// How far over the usual man's a rating a look shows is, in spreads
/// (`words::band_at`): what a man is like beside the men as good as he is
/// (`overall`), a skill or a body rating beside the men your staff sets him
/// against at his position (`yard`).
pub(crate) fn over_usual(w: &World, p: &Person, overall: f64, a: Attr, rating: f64) -> f64 {
    if LIKE.contains(&a) {
        let l = line(w, p, a);
        (rating - l.usual(overall)) / l.spread
    } else {
        let m = usual(w, yard(w, p), p.player.position, a);
        (rating - m.rating) / m.spread
    }
}

/// The same for the man in front of you.
pub(crate) fn stands(w: &World, p: &Person, a: Attr, rating: f64) -> f64 {
    over_usual(w, p, p.player.overall(), a, rating)
}
