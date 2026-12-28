//! A recruiting class's rank, the one formula every page, goal and news
//! line reads (final college pass, piece 9): the way 247Sports ranks one.
//!
//! - **The score** (`score`): each recruit's composite rating on the 100
//!   scale counts from 70 up, the bottom of the scale, so an unrated man
//!   adds nothing; the best man counts whole and each one after a little
//!   less, on a bell curve ten places wide. Real classes put through it
//!   (247's ratings, class of 2024) give Alabama 327.5 points; a 247 page
//!   listed it at 328.97. Counting the whole rating, as the game did, paid
//!   70 points for every body: Air Force's 31 men of 2022 came 32nd in the
//!   country, and count from 70 come 82nd.
//! - **Who counts** (`school_of`): everyone committed to the class, signed
//!   with it or already on campus with it in January, on scholarship. No
//!   walk-ons and no kickers, punters or long snappers.
//! - **Which day** (`scores`): the class signing next as it stands today; a
//!   class that has signed as the services left it on national signing day
//!   (`Program::class_scores`).
//!
//! Below the FCS nearly every man is unrated, so those classes stand by
//! their size (`A_MAN`), as they did.

use crate::same::Same;
use std::collections::{BTreeMap, HashMap};

use super::program::Program;
use super::scouting::services;
use super::{Person, Stage, World};

/// The bottom of the composite scale, where a recruit's points start.
const FLOOR: f64 = 70.0;
/// The bell curve's width, in places down the class: about how far apart
/// real teams' numbers of commits are (9.8 in the class of 2024).
const PLACES: f64 = 10.0;
/// What a man adds whatever his rating: enough to order two classes of
/// unrated men by size and never enough to show.
const A_MAN: f64 = 1e-4;
/// A coach's classes against the ones before him: this share is a full
/// swing either way (`swing`).
const FULL_SWING: f64 = 0.25;
/// The least a class is read against in `swing`, about one four-star, so a
/// small college's one rated signee isn't a full swing.
const LEAST_CLASS: f64 = 20.0;

/// The version of the kept scores (`World::class_rank_rev`): a file saved
/// on the old scale reads 0 and works its classes out again on load.
pub(crate) const CLASS_RANK_REV: u8 = 1;

/// Values best first, the first counting whole and each one after a little
/// less.
pub(crate) fn weighed(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| b.same_cmp(a));
    v.iter().enumerate().map(|(n, x)| x * (-((n as f64).same_powi(2)) / (2.0 * PLACES * PLACES)).same_exp()).sum()
}

/// A class's points from its men's composite ratings (0.70 to 1.00).
pub fn score(ratings: impl IntoIterator<Item = f64>) -> f64 {
    let v: Vec<f64> = ratings.into_iter().map(|r| (100.0 * r - FLOOR).max(0.0)).collect();
    A_MAN * v.len() as f64 + weighed(v)
}

/// The program a person's class went to: his signing, else his commitment,
/// else his first college once enrolled. No walk-ons.
pub(crate) fn school_of(p: &Person) -> Option<usize> {
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => match (p.cal.signed.as_ref(), p.cal.commit) {
            (Some(s), _) => (!s.walk_on).then_some(s.program),
            (None, c) => c.filter(|c| !c.2).map(|c| c.0),
        },
        // Walking on where he first enrolled (a later school's walk-on
        // place says nothing about the class he came in with).
        _ if p.walk_on && p.path.len() <= 1 => None,
        _ => p.path.first().copied().or(p.college),
    }
}

/// One man of a class.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Man {
    pub id: u32,
    pub stars: u8,
    /// His composite rating (0.70 to 1.00).
    pub rating: f64,
    /// Signed or on campus, not only committed.
    pub signed: bool,
}

/// Every program's men in a class today, read from the people.
pub(crate) fn men(w: &World, class: i32) -> BTreeMap<usize, Vec<Man>> {
    let listed: HashMap<u32, (u32, f64)> =
        services::class_ranks(w, class).map(|c| services::composite(w, c)).unwrap_or_default();
    let mut by: BTreeMap<usize, Vec<Man>> = BTreeMap::new();
    for (_, p) in w.people_where(|r| {
        use super::scan::Row;
        r.class_of == class
            && !r.position.is_specialist()
            && (!matches!(r.stage, Stage::HighSchool | Stage::PrepSchool)
                || r.signed != Row::NONE
                || r.commit != Row::NONE)
    }) {
        if p.class_of != class || p.player.position.is_specialist() {
            continue;
        }
        let Some(j) = school_of(p).filter(|&j| j < w.programs.len()) else { continue };
        by.entry(j).or_default().push(Man {
            id: p.player.id,
            stars: p.stars,
            rating: listed.get(&p.player.id).map_or(services::star_rating(p.stars), |x| x.1),
            signed: p.cal.signed.is_some() || !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool),
        });
    }
    by
}

/// Best first; two alike in the programs' order.
fn ordered(mut v: Vec<(f64, usize)>) -> Vec<(f64, usize)> {
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    v
}

/// The scores of `men`, best first.
pub(crate) fn scored(men: &BTreeMap<usize, Vec<Man>>) -> Vec<(f64, usize)> {
    ordered(men.iter().map(|(&j, v)| (score(v.iter().map(|m| m.rating)), j)).collect())
}

/// A class as the services left it on its last signing day, best first
/// (empty before one).
pub fn kept(w: &World, class: i32) -> Vec<(f64, usize)> {
    let of = |p: &Program| p.class_scores.iter().rev().find(|x| x.0 == class).map(|x| x.1);
    ordered(w.programs.iter().enumerate().filter_map(|(j, p)| Some((of(p)?, j))).collect())
}

/// Every program's class score for a class, best first: a class that has
/// had its national signing day as the services left it, the ones still to
/// sign as they stand today.
pub fn scores(w: &World, class: i32) -> Vec<(f64, usize)> {
    if class < super::recruiting::next_class(w) {
        let v = kept(w, class);
        if !v.is_empty() {
            return v;
        }
    }
    scored(&men(w, class))
}

/// Where a program's class stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// In its division, 1 the best; None with nobody in the class.
    pub rank: Option<u32>,
    /// The programs its division fields.
    pub of: usize,
    pub conf_rank: Option<u32>,
    pub conf_of: usize,
}

/// A program's place among some programs' classes (1 the best), None with
/// no class.
pub fn among(scores: &[(f64, usize)], prog: usize, keep: impl Fn(usize) -> bool) -> Option<u32> {
    scores.iter().filter(|x| keep(x.1)).position(|x| x.1 == prog).map(|k| k as u32 + 1)
}

/// A program's class in its division and in its conference.
pub fn place(w: &World, scores: &[(f64, usize)], prog: usize) -> Place {
    let me = &w.programs[prog];
    let div = |j: usize| w.programs[j].division == me.division;
    let conf = |j: usize| w.programs[j].conference == me.conference;
    let fielded = |keep: &dyn Fn(usize) -> bool| {
        (0..w.programs.len()).filter(|&j| keep(j) && w.programs[j].plays(w.year)).count()
    };
    Place {
        rank: among(scores, prog, div),
        of: fielded(&div),
        conf_rank: among(scores, prog, conf),
        conf_of: fielded(&conf),
    }
}

/// A coach's classes against the three before him, -1 to 1 (None without
/// both): `since` is the year he was hired, `year` the last class to read.
pub(crate) fn swing(prog: &Program, since: i32, year: i32) -> Option<f64> {
    let avg = |lo: i32, hi: i32| {
        let v: Vec<f64> = prog.class_scores.iter().filter(|x| x.0 >= lo && x.0 <= hi).map(|x| x.1).collect();
        (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
    };
    let (his, before) = (avg(since + 1, year)?, avg(since - 2, since)?);
    Some(((his - before) / before.max(LEAST_CLASS) / FULL_SWING).clamp(-1.0, 1.0))
}

/// Keeps a class's scores with its programs; February's replace December's.
pub(crate) fn keep(w: &mut World, class: i32, scores: &[(f64, usize)]) {
    for &(score, j) in scores {
        let list = &mut w.programs[j].class_scores;
        match list.last_mut() {
            Some(last) if last.0 == class => last.1 = score,
            _ => list.push((class, score)),
        }
    }
}

/// A file from before this formula kept its classes on the old scale, which
/// can't be read beside a new one: each is worked out again from its men,
/// the classes the services still list on their ratings and the older ones
/// on the classes file's stars (Division I). An older class below that,
/// whose men are gone, is dropped.
pub(crate) fn after_load(w: &mut World) {
    if w.class_rank_rev >= CLASS_RANK_REV {
        return;
    }
    w.class_rank_rev = CLASS_RANK_REV;
    let years: std::collections::BTreeSet<i32> =
        w.programs.iter().flat_map(|p| p.class_scores.iter().map(|x| x.0)).collect();
    let mut again: HashMap<(usize, i32), f64> = HashMap::new();
    let mut old: BTreeMap<(usize, i32), Vec<f64>> = BTreeMap::new();
    for s in &w.tally_classes().signees {
        if s.pos.is_none_or(|p| !p.is_specialist()) {
            old.entry((s.program as usize, s.class)).or_default().push(services::star_rating(s.stars));
        }
    }
    again.extend(old.into_iter().map(|(k, v)| (k, score(v))));
    for &class in &years {
        let listed = services::class_ranks(w, class).is_some();
        if !listed && class < w.year - 3 {
            continue;
        }
        for (s, j) in scored(&men(w, class)) {
            // The classes file knows the men who have left, the services'
            // list each man's rating.
            if listed || !again.contains_key(&(j, class)) {
                again.insert((j, class), s);
            }
        }
    }
    for (j, p) in w.programs.iter_mut().enumerate() {
        p.class_scores.retain_mut(|x| match again.get(&(j, x.0)) {
            Some(&s) => {
                x.1 = s;
                true
            }
            None => false,
        });
    }
}
