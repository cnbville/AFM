//! One ranking for the Data section (sanity check seed 402, lane V1).
//!
//! Every rank a Data page shows, and every list or pick it makes by a
//! number out of rows whose order isn't fixed, goes through here, so a
//! page reads the same each time it is drawn. Rows go best first by their
//! number and, where numbers tie, by a fixed key (the team, player or coach
//! id), never by the order they were gathered in: a hash map hands its rows
//! out in a new order every time the game starts and every time a page
//! builds one, and the Coaches page ranked its talent that way, so tied
//! teams swapped ranks across a save and reload. Other screens' lists made
//! out of a hash map use it too (the game page, the NFL scouting coverage).
//!
//! A rank is one more than the rows strictly better, so rows that tie
//! share it (1, 2, 2, 4), the way the stat sites count and the people
//! tally's unit ranks already did. Rounding noise in a sum or an average
//! is not a difference (`TIE`).

use afm_engine::same::Same;
use std::cmp::Ordering;

/// How far apart two numbers must be to rank apart, as a share of the
/// larger (and never under this much): a sum or average worked out two
/// ways may differ in its last digits.
const TIE: f64 = 1e-9;

/// Whether `x` and `v` are the same number for a rank.
pub(crate) fn same(x: f64, v: f64) -> bool {
    (x - v).abs() <= TIE * x.abs().max(v.abs()).max(1.0)
}

/// Whether `x` ranks ahead of `v` (`up`: higher is better).
fn ahead(x: f64, v: f64, up: bool) -> bool {
    !same(x, v) && if up { x > v } else { x < v }
}

/// Best first by the number, then by the key (rising): a total order,
/// whatever order the rows came in.
fn cmp<T, K: Ord>(a: &T, b: &T, up: bool, num: &impl Fn(&T) -> f64, key: &impl Fn(&T) -> K) -> Ordering {
    let (x, y) = (num(a), num(b));
    let o = if up { y.same_cmp(&x) } else { x.same_cmp(&y) };
    o.then_with(|| key(a).cmp(&key(b)))
}

/// A number's rank among a pool's numbers: one more than those strictly
/// better (`up`: higher is better), so a tie shares the better place.
pub(crate) fn rank_in(pool: impl IntoIterator<Item = f64>, v: f64, up: bool) -> usize {
    1 + pool.into_iter().filter(|&x| ahead(x, v, up)).count()
}

/// Puts rows best first by their number (`up`: higher is better), and
/// rows whose numbers tie by their key, rising.
pub(crate) fn order<T, K: Ord>(rows: &mut [T], up: bool, num: impl Fn(&T) -> f64, key: impl Fn(&T) -> K) {
    rows.sort_by(|a, b| cmp(a, b, up, &num, &key));
}

/// Each row's rank in rows already in rank order (`order`, or a list kept
/// in order, as the record books are): a row that ties the row above it
/// shares its rank.
pub(crate) fn ranks<T>(rows: &[T], num: impl Fn(&T) -> f64) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::with_capacity(rows.len());
    for (i, r) in rows.iter().enumerate() {
        let tie = i > 0 && same(num(&rows[i - 1]), num(r));
        out.push(if tie { out[i - 1] } else { i + 1 });
    }
    out
}

/// Rows in rank order, each with its rank (`order`, then `ranks`).
pub(crate) fn ranked<T, K: Ord>(
    mut rows: Vec<T>,
    up: bool,
    num: impl Fn(&T) -> f64,
    key: impl Fn(&T) -> K,
) -> Vec<(usize, T)> {
    order(&mut rows, up, &num, key);
    let r = ranks(&rows, &num);
    r.into_iter().zip(rows).collect()
}

/// The best of some rows (the first in `order`): a tie goes to the lowest
/// key, never to whichever row came last.
pub(crate) fn best<T, K: Ord>(
    rows: impl IntoIterator<Item = T>,
    up: bool,
    num: impl Fn(&T) -> f64,
    key: impl Fn(&T) -> K,
) -> Option<T> {
    rows.into_iter().min_by(|a, b| cmp(a, b, up, &num, &key))
}

/// Each number's rank for a correlation (1 the lowest), numbers that tie
/// sharing the middle of the places they span (two tied for 2nd and 3rd
/// are 2.5 each), so the order the rows came in never moves it.
pub(crate) fn mid_ranks(v: &[f64]) -> Vec<f64> {
    let mut idx: Vec<usize> = (0..v.len()).collect();
    idx.sort_by(|&a, &b| v[a].same_cmp(&v[b]));
    let mut out = vec![0.0; v.len()];
    let mut i = 0;
    while i < idx.len() {
        let mut j = i + 1;
        while j < idx.len() && same(v[idx[j]], v[idx[i]]) {
            j += 1;
        }
        // Places i + 1 to j: their middle.
        let mid = (i + j + 1) as f64 / 2.0;
        for &k in &idx[i..j] {
            out[k] = mid;
        }
        i = j;
    }
    out
}

/// Spearman's rank correlation of two orders: the correlation of their
/// `mid_ranks`, as the stat books take it when places tie. None when
/// either side is all one number.
pub(crate) fn spearman(pairs: &[(f64, f64)]) -> Option<f64> {
    let a = mid_ranks(&pairs.iter().map(|x| x.0).collect::<Vec<_>>());
    let b = mid_ranks(&pairs.iter().map(|x| x.1).collect::<Vec<_>>());
    let n = pairs.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(&b) {
        ab += (x - ma) * (y - mb);
        aa += (x - ma) * (x - ma);
        bb += (y - mb) * (y - mb);
    }
    (aa > 0.0 && bb > 0.0).then(|| ab / (aa * bb).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ties_share_a_rank_and_keep_one_order_whatever_order_they_came_in() {
        // Teams 7, 3 and 5 tie on 3.0 stars; 9 has more, 1 fewer.
        let rows = vec![(7u32, 3.0), (1, 2.5), (3, 3.0), (9, 4.0), (5, 3.0)];
        let mut flipped = rows.clone();
        flipped.reverse();
        let a = ranked(rows, true, |x| x.1, |x| x.0);
        let b = ranked(flipped, true, |x| x.1, |x| x.0);
        assert_eq!(a, b, "the order the rows came in changes nothing");
        let got: Vec<(usize, u32)> = a.iter().map(|(r, x)| (*r, x.0)).collect();
        assert_eq!(got, [(1, 9), (2, 3), (2, 5), (2, 7), (5, 1)]);
        // Lower is better: the fewest points allowed first.
        let low = ranked(vec![(2u32, 21.0), (1, 14.0), (3, 21.0)], false, |x| x.1, |x| x.0);
        let got: Vec<(usize, u32)> = low.iter().map(|(r, x)| (*r, x.0)).collect();
        assert_eq!(got, [(1, 1), (2, 2), (2, 3)]);
    }

    #[test]
    fn a_number_ranks_after_only_those_strictly_better() {
        let pool = [4.0, 3.0, 3.0, 2.5];
        assert_eq!(rank_in(pool, 3.0, true), 2);
        assert_eq!(rank_in(pool, 4.0, true), 1);
        assert_eq!(rank_in(pool, 2.5, false), 1);
        // Rounding noise is a tie, not a place.
        assert_eq!(rank_in([0.1 + 0.2, 0.3], 0.3, true), 1);
        assert!(same(0.1 + 0.2, 0.3) && !same(0.3, 0.31));
    }

    #[test]
    fn the_best_of_a_tie_is_the_lowest_key() {
        let rows = [("zone", 5.0), ("man", 5.0), ("blitz", 2.0)];
        assert_eq!(best(rows, true, |x| x.1, |x| x.0), Some(("man", 5.0)));
        assert_eq!(best(rows.iter().rev().copied(), true, |x| x.1, |x| x.0), Some(("man", 5.0)));
        assert_eq!(best(rows, false, |x| x.1, |x| x.0), Some(("blitz", 2.0)));
        assert_eq!(best(Vec::<(&str, f64)>::new(), true, |x| x.1, |x| x.0), None);
    }

    #[test]
    fn a_correlation_reads_tied_places_by_their_middle() {
        assert_eq!(mid_ranks(&[10.0, 20.0, 20.0, 5.0]), [2.0, 3.5, 3.5, 1.0]);
        // The same pairs in any order give the same correlation.
        let pairs = [(1.0, 2.0), (2.0, 2.0), (3.0, 1.0), (1.0, 3.0), (4.0, 4.0), (2.0, 1.0)];
        let mut back = pairs;
        back.reverse();
        let (a, b) = (spearman(&pairs).unwrap(), spearman(&back).unwrap());
        assert!((a - b).abs() < 1e-12, "{a} against {b}");
        let line: Vec<(f64, f64)> = (0..12).map(|k| (k as f64, 2.0 * k as f64)).collect();
        assert!((spearman(&line).unwrap() - 1.0).abs() < 1e-12);
        assert_eq!(spearman(&[(1.0, 3.0), (2.0, 3.0)]), None);
    }
}
