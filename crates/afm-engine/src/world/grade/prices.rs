//! What a grade goes for. One point is not worth the same at every position,
//! so a grade is priced by its place: the k-th best man at a position goes
//! about where the k-th man there really goes (`data/draft_grade/places.json`,
//! `first_places.json` for a class nobody filmed: real drafts 2012 to 2025,
//! moved until whole drafts in the game come out there). Which grade the
//! k-th best man of a typical class has is learned from this career's own
//! drafts, the last few and the one at hand, so prices follow the world they
//! are in and a strong class still looks strong. The trial worlds' typical
//! class says a little beside them. Proposed, not confirmed.

use super::board::number_at;
use super::formula::{position_named, price_on};
use crate::positions::{POSITION_COUNT, Position};
use crate::same::Same;
use crate::world::World;
use crate::world::season::key_normal;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

/// How much the trial worlds' typical class says beside one class of this
/// career: whole worlds stood up to 3 points off it, classes of one world
/// about a point apart.
const TRIALS_SAY: f64 = 1.0 / 3.0;
/// How many of the career's last drafts say what a typical class is.
const CLASSES: usize = 5;
/// How far a club's own board misses a man, in grade points, for a man seen
/// most of the way (`pro::scouts::read_shown`), and how many such boards the
/// class is put in order on.
const OWN: f64 = 1.5;
const BOARDS: u64 = 8;

/// One class: at each position the grades of its best man, its second best
/// and so on down to the last place that has a price, as a club's own board
/// shows them.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Graded {
    pub year: i32,
    /// Whether its seasons were filmed (`Table::film`); the two tables stand
    /// on scales of their own.
    pub filmed: bool,
    pub best: Vec<Vec<f32>>,
}

/// What this career's classes looked like on the boards.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Market {
    /// The coming draft's class, as far as anyone knows who is in it.
    #[serde(default)]
    pub now: Option<Graded>,
    /// The last drafts', the newest first.
    #[serde(default)]
    pub before: Vec<Graded>,
}

impl Market {
    pub fn is_empty(&self) -> bool {
        self.now.is_none() && self.before.is_empty()
    }

    /// The draft is over: its class joins the ones that say what a typical
    /// one is.
    pub(super) fn close(&mut self) {
        if let Some(c) = self.now.take() {
            self.before.insert(0, c);
            self.before.truncate(CLASSES);
        }
    }
}

/// What the game ships for one of the two tables, by position: the log of
/// the pick each place goes at, and the grades of the trial worlds' typical
/// class at those places.
#[derive(Clone, Debug)]
pub struct Typical {
    pub places: Vec<Vec<f64>>,
    pub best: Vec<Vec<f64>>,
}

#[derive(Clone, Debug)]
pub struct Shipped {
    pub film: Typical,
    pub book: Typical,
}

/// The four files, by name, from wherever they are read.
pub(crate) fn shipped_from(file: impl Fn(&str) -> String) -> Shipped {
    let lists = |name: &str| {
        let raw: BTreeMap<String, Vec<f64>> = serde_json::from_str(&file(name)).expect("a list a position");
        let mut out = vec![Vec::new(); POSITION_COUNT];
        for (name, v) in raw {
            out[position_named(&name).expect("a position's name").index()] = v;
        }
        out
    };
    let one = |places: &str, best: &str| Typical { places: lists(places), best: lists(best) };
    Shipped { film: one("places.json", "typical.json"), book: one("first_places.json", "first_typical.json") }
}

/// What a check tries in place of what is shipped (`debug::try_prices`).
#[cfg(feature = "debug")]
pub(crate) static TRY: std::sync::RwLock<Option<Arc<Shipped>>> = std::sync::RwLock::new(None);

pub(crate) fn shipped() -> Arc<Shipped> {
    #[cfg(feature = "debug")]
    if let Some(s) = TRY.read().ok().and_then(|t| t.clone()) {
        return s;
    }
    static T: OnceLock<Arc<Shipped>> = OnceLock::new();
    T.get_or_init(|| {
        Arc::new(shipped_from(|name| {
            match name {
                "places.json" => include_str!("../../../data/draft_grade/places.json"),
                "typical.json" => include_str!("../../../data/draft_grade/typical.json"),
                "first_places.json" => include_str!("../../../data/draft_grade/first_places.json"),
                _ => include_str!("../../../data/draft_grade/first_typical.json"),
            }
            .to_string()
        }))
    })
    .clone()
}

impl Shipped {
    fn of(&self, filmed: bool) -> &Typical {
        if filmed { &self.film } else { &self.book }
    }
}

/// The grades of a class's best men at each position. Each man counts by
/// how likely he is to be in it (1 for a man who is) and by how much of a
/// full-size country the world plays.
pub(super) fn best(w: &World, filmed: bool, men: &[(Position, u32, f64, f64, f64)]) -> Vec<Vec<f32>> {
    let shipped = shipped();
    let typical = shipped.of(filmed);
    let seed = w.options.seed as u64 ^ 0x9A7E;
    let full = 1.0 / w.options.scale.max(1e-6);
    let mut out = vec![Vec::new(); POSITION_COUNT];
    for pos in Position::ALL {
        let places = typical.places[pos.index()].len();
        let here: Vec<_> = men.iter().filter(|m| m.0 == pos).collect();
        if places == 0 || here.is_empty() {
            continue;
        }
        let mut sum = vec![0.0; places];
        for b in 0..BOARDS {
            let mut v: Vec<(f64, f64, u32)> = here
                .iter()
                .map(|&&(_, id, g, unsure, there)| {
                    (g + OWN * unsure * key_normal(seed ^ b << 40, id as u64), there * full, id)
                })
                .collect();
            v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.2.cmp(&b.2)));
            let (mut k, mut men) = (0, 0.0);
            for &(g, n, _) in &v {
                men += n;
                while k < places && men >= k as f64 + 0.5 {
                    sum[k] += g;
                    k += 1;
                }
            }
            // A class with fewer men than places: nobody is there, and the
            // next one would be a little worse than the last.
            let last = v.last().map_or(0.0, |x| x.0);
            for (j, s) in sum[k..].iter_mut().enumerate() {
                *s += last - 0.15 * (j + 1) as f64;
            }
        }
        out[pos.index()] = sum.into_iter().map(|s| (s / BOARDS as f64) as f32).collect();
    }
    out
}

/// What grades go for in this world today.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Prices {
    /// By position: the grade of the typical class's k-th best man, and the
    /// log of the pick he goes at.
    curves: Vec<Vec<[f64; 2]>>,
}

impl Prices {
    pub fn of(w: &World) -> Prices {
        let shipped = shipped();
        let market = &w.draft_film.market;
        let filmed = market.now.as_ref().or(market.before.first()).map_or(w.draft_film.has_film(), |c| c.filmed);
        let classes: Vec<&Graded> = market.now.iter().chain(&market.before).filter(|c| c.filmed == filmed).collect();
        let trials = shipped.of(filmed);
        let curves = (0..POSITION_COUNT)
            .map(|p| {
                let rows = trials.places[p].iter().enumerate().filter_map(|(k, &y)| {
                    let (mut sum, mut n) = trials.best[p].get(k).map_or((0.0, 0.0), |g| (TRIALS_SAY * g, TRIALS_SAY));
                    for g in classes.iter().filter_map(|c| c.best.get(p)?.get(k)) {
                        sum += f64::from(*g);
                        n += 1.0;
                    }
                    (n > 0.0).then(|| [sum / n, y])
                });
                rows.collect()
            })
            .collect();
        Prices { curves }
    }

    /// A grade as a board number: men at every position on one scale, each
    /// where men with his grade at his position really go.
    pub fn number(&self, pos: Position, grade: f64) -> f64 {
        number_at(price_on(&self.curves[pos.index()], grade).expect("a price at every position"))
    }

    /// The pick men with this grade at the position go at.
    pub fn pick(&self, pos: Position, grade: f64) -> Option<f64> {
        price_on(&self.curves[pos.index()], grade).map(f64::same_exp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prices(filmed: bool) -> Prices {
        let options =
            crate::world::WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() };
        let mut w = World::empty(options);
        w.draft_film.market.now = Some(Graded { year: 2037, filmed, best: vec![Vec::new(); POSITION_COUNT] });
        Prices::of(&w)
    }

    #[test]
    fn a_better_grade_is_never_a_lower_number() {
        for filmed in [true, false] {
            let p = prices(filmed);
            for pos in Position::ALL {
                let mut last = f64::NEG_INFINITY;
                for k in 0..300 {
                    let g = 50.0 + 0.1 * f64::from(k);
                    let n = p.number(pos, g);
                    assert!(n >= last, "{pos} at {g:.1}: {n:.2} after {last:.2}");
                    last = n;
                }
            }
        }
    }

    #[test]
    fn a_class_counts_its_men_by_how_likely_they_are_in_it() {
        let options =
            crate::world::WorldOptions { scale: 1.0, history_years: 0, start_year: 2037, ..Default::default() };
        let mut w = World::empty(crate::world::WorldOptions { scale: 0.001, ..options.clone() });
        w.options.scale = 1.0;
        let men = |there: f64| -> Vec<(Position, u32, f64, f64, f64)> {
            (0..40).map(|k| (Position::QB, k, 70.0 - 0.5 * f64::from(k), 0.0, there)).collect()
        };
        let all = best(&w, false, &men(1.0));
        let half = best(&w, false, &men(0.5));
        let qb = Position::QB.index();
        // Where each man is in half the time, two and a half men are there
        // by the fifth name: he is the class's third best.
        assert_eq!(all[qb][0], 70.0);
        assert_eq!(all[qb][4], half[qb][2]);
        assert!(half[qb].windows(2).all(|x| x[1] <= x[0]));
    }

    #[test]
    fn a_better_place_never_goes_later_in_the_files() {
        for t in [&shipped().film, &shipped().book] {
            for pos in Position::ALL {
                let (y, g) = (&t.places[pos.index()], &t.best[pos.index()]);
                assert_eq!(y.len(), g.len(), "{pos}");
                assert!(y.windows(2).all(|x| x[0] <= x[1]), "{pos}: a place goes before a better one");
                assert!(g.windows(2).all(|x| x[0] >= x[1]), "{pos}: the grades of the places");
            }
        }
    }

    /// The record alone never makes a long snapper a pick: a club that sees
    /// more in one and needs him takes him late, about every other draft
    /// (`grade_check picks`).
    #[test]
    fn a_long_snapper_is_a_late_flyer() {
        for filmed in [true, false] {
            let p = prices(filmed);
            let best = shipped().of(filmed).best[Position::LS.index()][0];
            let pick = p.pick(Position::LS, best).expect("a price");
            assert!((250.0..700.0).contains(&pick), "the best of a class is worth pick {pick:.0}");
        }
    }
}
