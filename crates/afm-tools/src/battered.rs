//! A battered passer (Gen 2 D07): what the dropback after a sack or a hit as
//! he threw looks like, read the way the real plays were (nflverse 2006 to
//! 2025): within the same passer, the same defense, down and distance, with
//! the score, the clock and the field taken out, the three dropbacks before
//! and after beside each other, and errors by game and passer.

use afm_engine::game::GameResult;
use afm_engine::game::stats::PlayType;
use afm_engine::same::Same;

/// One dropback.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    /// The game and the passer: one run of dropbacks.
    pub run: u64,
    pub passer: u32,
    pub defense: usize,
    pub quarter: u8,
    pub down: u8,
    pub togo: f64,
    pub to_goal: f64,
    pub lead: f64,
    pub half: f64,
    pub kind: PlayType,
    pub screen: bool,
    pub air: f64,
    pub ttt: f64,
    /// A hit as he threw.
    pub hit: bool,
}

/// Every dropback of these games; `sides` gives each game's two teams.
pub fn rows(results: &[GameResult], sides: &[(usize, usize)]) -> Vec<Row> {
    let mut out = Vec::new();
    for (g, r) in results.iter().enumerate() {
        for p in &r.stats.plays {
            if p.nullified || p.down == 0 || !matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble) {
                continue;
            }
            let Some(passer) = p.passer else { continue };
            let o = p.offense.min(1);
            let call = p.call.to_lowercase();
            out.push(Row {
                run: (g as u64) << 32 | passer as u64,
                passer,
                defense: [sides[g].1, sides[g].0][o],
                quarter: p.quarter,
                down: p.down,
                togo: p.togo,
                to_goal: p.yardline_100,
                lead: (p.score[o] - p.score[1 - o]).clamp(-21, 21) as f64,
                half: p.clock + if p.quarter % 2 == 1 { 900.0 } else { 0.0 },
                kind: p.kind,
                screen: ["screen", "bubble", "tunnel"].iter().any(|s| call.contains(s)),
                air: p.air_yards,
                ttt: p.time_to_throw,
                hit: p.kind == PlayType::Pass && !p.hits.is_empty(),
            });
        }
    }
    // Each passer's dropbacks together, in the order he had them.
    out.sort_by_key(|r| r.run);
    out
}

/// A size and its error.
pub type Size = (f64, f64);

/// What one thing does after a sack and after a hit as he threw.
#[derive(Clone, Copy, Debug)]
pub struct Effect {
    pub what: &'static str,
    /// The dropback after, the second and the third.
    pub sack: [Size; 3],
    pub hit: [Size; 3],
    pub rows: usize,
}

const WHAT: [&str; 7] = [
    "throws travel (yards)",
    "the same without screens",
    "throws of 20 yards and more (points)",
    "the ball comes out (seconds)",
    "the same without screens",
    "screens (points)",
    "he scrambles (points)",
];

/// Real NFL passers on the next dropback: after a sack, after a hit.
const REAL: [[Option<Size>; 2]; 7] = [
    [Some((-0.60, 0.08)), Some((-0.25, 0.08))],
    [Some((-0.56, 0.21)), Some((-0.11, 0.18))],
    [Some((-1.7, 0.28)), Some((-0.7, 0.24))],
    [Some((-0.056, 0.012)), Some((-0.033, 0.010))],
    [Some((-0.040, 0.020)), None],
    [Some((2.1, 0.55)), Some((0.0, 0.5))],
    [Some((-0.6, 0.3)), Some((0.0, 0.3))],
];

/// The bands the build holds after a sack (the plan's first test).
pub const BANDS: [(usize, f64, f64); 4] = [(0, -0.85, -0.35), (2, -2.4, -1.0), (3, -0.08, -0.03), (5, 1.0, 3.5)];

/// Reads the dropbacks. The columns: a sack 1, 2 and 3 dropbacks ago, a hit
/// the same, both 1 to 3 dropbacks ahead (nothing may show there), then the
/// situation.
pub fn read(rows: &[Row]) -> Vec<Effect> {
    const K: usize = 19;
    let n = rows.len();
    let at = |i: usize, by: i64| -> Option<&Row> {
        let j = usize::try_from(i as i64 + by).ok()?;
        rows.get(j).filter(|r| r.run == rows[i].run)
    };
    let sack = |r: &Row| (r.kind == PlayType::Sack) as u8 as f64;
    let whole: Vec<usize> = (0..n).filter(|&i| at(i, -3).is_some() && at(i, 3).is_some()).collect();
    let cell = |r: &Row| {
        let d = [1.5, 3.5, 6.5, 9.5, 10.5, 15.5].iter().filter(|&&x| r.togo > x).count();
        r.down as usize * 10 + d
    };
    let x = |i: usize| -> [f64; K] {
        let r = &rows[i];
        let mut v = [0.0; K];
        for k in 0..3 {
            let (back, on) = (at(i, -(k as i64) - 1).unwrap(), at(i, k as i64 + 1).unwrap());
            (v[k], v[3 + k]) = (sack(back), back.hit as u8 as f64);
            (v[6 + k], v[9 + k]) = (sack(on), on.hit as u8 as f64);
        }
        v[12] = r.togo;
        v[13] = r.to_goal;
        v[14] = r.lead;
        v[15] = r.half;
        for q in 2..=4 {
            v[14 + q as usize] = (r.quarter == q) as u8 as f64;
        }
        v
    };
    (0..WHAT.len())
        .map(|w| {
            let y = |r: &Row| -> Option<f64> {
                let clean = r.kind == PlayType::Pass && !r.hit;
                let unhit = r.kind != PlayType::Sack && !r.hit;
                match w {
                    0 => clean.then_some(r.air),
                    1 => (clean && !r.screen).then_some(r.air),
                    2 => clean.then_some(100.0 * (r.air >= 19.5) as u8 as f64),
                    3 => clean.then_some(r.ttt),
                    4 => (clean && !r.screen).then_some(r.ttt),
                    5 => Some(100.0 * r.screen as u8 as f64),
                    _ => unhit.then_some(100.0 * (r.kind == PlayType::Scramble) as u8 as f64),
                }
            };
            let used: Vec<(usize, f64)> = whole.iter().filter_map(|&i| y(&rows[i]).map(|v| (i, v))).collect();
            // His own means, the defense's and the down's, out of the size
            // and every column, a few times round.
            let mut m: Vec<[f64; K + 1]> = used
                .iter()
                .map(|&(i, v)| {
                    let mut z = [0.0; K + 1];
                    z[..K].copy_from_slice(&x(i));
                    z[K] = v;
                    z
                })
                .collect();
            let numbered = |of: &dyn Fn(&Row) -> u64| -> (Vec<usize>, usize) {
                let mut ids: Vec<u64> = used.iter().map(|&(i, _)| of(&rows[i])).collect();
                let each = ids.clone();
                ids.sort_unstable();
                ids.dedup();
                (each.iter().map(|k| ids.binary_search(k).unwrap()).collect(), ids.len())
            };
            let groups =
                [numbered(&|r| r.passer as u64), numbered(&|r| r.defense as u64), numbered(&|r| cell(r) as u64)];
            for _ in 0..4 {
                for (g, count) in &groups {
                    let mut sum = vec![[0.0; K + 1]; *count];
                    let mut size = vec![0.0; *count];
                    for (z, &k) in m.iter().zip(g) {
                        size[k] += 1.0;
                        (0..=K).for_each(|c| sum[k][c] += z[c]);
                    }
                    for (z, &k) in m.iter_mut().zip(g) {
                        (0..=K).for_each(|c| z[c] -= sum[k][c] / size[k]);
                    }
                }
            }
            let (b, inv) = solve::<K, { K + 1 }>(&m);
            // Errors by game and passer.
            let (runs, count) = numbered(&|r| r.run);
            let mut s = vec![[0.0; K]; count];
            for (z, &k) in m.iter().zip(&runs) {
                let e = z[K] - (0..K).map(|c| z[c] * b[c]).sum::<f64>();
                (0..K).for_each(|c| s[k][c] += z[c] * e);
            }
            let size = |c: usize| -> Size {
                let v: f64 = s.iter().map(|q| (0..K).map(|j| inv[c][j] * q[j]).sum::<f64>().same_powi(2)).sum();
                (b[c], v.sqrt())
            };
            Effect {
                what: WHAT[w],
                sack: [size(0), size(1), size(2)],
                hit: [size(3), size(4), size(5)],
                rows: used.len(),
            }
        })
        .collect()
}

/// Least squares on the rows (`K` columns, then the size): the fit and the
/// inverse of the columns' products.
fn solve<const K: usize, const N: usize>(m: &[[f64; N]]) -> ([f64; K], [[f64; K]; K]) {
    let mut a = vec![vec![0.0; 2 * K]; K];
    let mut xy = [0.0; K];
    for z in m {
        for i in 0..K {
            xy[i] += z[i] * z[K];
            for j in 0..K {
                a[i][j] += z[i] * z[j];
            }
        }
    }
    for (i, r) in a.iter_mut().enumerate() {
        r[K + i] = 1.0;
        // A column with nothing in it (a down nobody played) stays at zero.
        r[i] += 1e-9;
    }
    for i in 0..K {
        let p = (i..K).max_by(|&x, &y| a[x][i].abs().same_cmp(&a[y][i].abs())).unwrap();
        a.swap(i, p);
        let d = a[i][i];
        a[i].iter_mut().for_each(|v| *v /= d);
        let row = a[i].clone();
        for (k, r) in a.iter_mut().enumerate() {
            let f = r[i];
            if k != i && f != 0.0 {
                r.iter_mut().zip(&row).for_each(|(v, x)| *v -= f * x);
            }
        }
    }
    let mut inv = [[0.0; K]; K];
    let mut b = [0.0; K];
    for i in 0..K {
        for j in 0..K {
            inv[i][j] = a[i][K + j];
            b[i] += inv[i][j] * xy[j];
        }
    }
    (b, inv)
}

/// `AFM_BATTERED=1`: the read beside the real plays, and what a level's
/// passers take in a game.
pub fn print(rows: &[Row], games: usize) {
    let count = |f: &dyn Fn(&&Row) -> bool| rows.iter().filter(f).count() as f64;
    let (sacks, hits) = (count(&|r| r.kind == PlayType::Sack), count(&|r| r.hit));
    let team = 2.0 * games.max(1) as f64;
    println!("\n=== A battered passer (AFM_BATTERED) ===");
    println!(
        "{} dropbacks; a team's passers take {:.2} sacks and {:.2} hits as they throw a game (real NFL 5.5 together)",
        rows.len(),
        sacks / team,
        hits / team
    );
    println!("{:38} {:>17} {:>17} {:>17} | real, next one", "after a sack", "next", "second", "third");
    let show = |s: Size| format!("{:+.3} ({:.3})", s.0, s.1);
    let real = |s: Option<Size>| s.map_or(String::new(), show);
    let read = read(rows);
    for (k, e) in read.iter().enumerate() {
        println!(
            "{:38} {:>17} {:>17} {:>17} | {}",
            e.what,
            show(e.sack[0]),
            show(e.sack[1]),
            show(e.sack[2]),
            real(REAL[k][0])
        );
    }
    println!("after a hit as he threw");
    for (k, e) in read.iter().enumerate() {
        println!(
            "{:38} {:>17} {:>17} {:>17} | {}",
            e.what,
            show(e.hit[0]),
            show(e.hit[1]),
            show(e.hit[2]),
            real(REAL[k][1])
        );
    }
    for (k, lo, hi) in BANDS {
        let v = read[k].sack[0].0;
        let word = if (lo..=hi).contains(&v) { "inside" } else { "OUTSIDE" };
        println!("  after a sack, {}: {v:+.3}, {word} {lo} to {hi}", WHAT[k]);
    }
}
