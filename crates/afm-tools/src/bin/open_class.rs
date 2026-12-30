//! The national class of an open career beside a standard one: the same
//! boys, once with the hidden ceilings a standard career draws and once with
//! the start their past gives them and no ceiling on what they learn
//! (`afm_engine::roots`, `training::lived`).
//!
//! Usage: `cargo run --release --bin open_class -- [size] [seed]`
//! (250000 and "open-class").

use afm_engine::same::Same;
use std::collections::{BTreeMap, HashMap};

use afm_engine::attributes::{Attr, AttributeGroup, Attributes};
use afm_engine::career::{CohortOptions, CohortResult, watch_cohort};
use afm_engine::open_learning::{drilled, lived};
use afm_engine::player::Level;
use afm_engine::positions::{Position, weight};
use afm_tools::stats::{correlation, is_drafted, mean, quantile, summarize};

const SIX: [Attr; 6] =
    [Attr::Motor, Attr::Toughness, Attr::Physicality, Attr::Competitiveness, Attr::Composure, Attr::Discipline];
const LEVELS: [&str; 3] = ["HS", "college", "NFL"];

/// A player before one of his seasons.
struct Row {
    id: u32,
    position: Position,
    overall: f64,
    /// What his spot's coaches drill, and his body, by what counts there.
    skills: f64,
    body: f64,
    six: [f64; 6],
    /// How good he is taken to be in his prime (the hidden number of a
    /// standard class), and how that moved since the year before.
    prime: f64,
    moved: Option<f64>,
    /// Where he plays: the FBS and the colleges below it are one level here.
    level: Level,
    /// What he gained since his last season, if that was at the same spot
    /// and level.
    gained: Option<f64>,
    /// He plays another spot than as a high school senior.
    switched: bool,
    /// The age he began at (open careers).
    began: Option<u32>,
}

fn average(position: Position, ratings: &Attributes, of: fn(Attr) -> bool) -> f64 {
    let (mut sum, mut all) = (0.0, 0.0);
    for a in Attr::ALL.into_iter().filter(|&a| of(a)) {
        let w = weight(position, a);
        sum += w * ratings.get(a);
        all += w;
    }
    sum / f64::max(all, 1e-9)
}

/// The FBS by years out of high school: everybody, the men who would start
/// for a season's best, and how old the first round is.
fn juniors(name: &str, rows: &Rows, last: &HashMap<u32, u32>, result: &CohortResult, size: usize) {
    let best = (15.0 * size as f64 / 250_000.0).round() as usize;
    println!("\n{name}, FBS: out  men   all    sd  up | best {best} a spot: now  up  ready(best ten)");
    let mut top: BTreeMap<Position, Vec<(f64, u32)>> = BTreeMap::new();
    for age in 19..=23 {
        let Some(now) = rows.get(&(1, age)) else { continue };
        let now: Vec<&Row> = now.iter().filter(|r| r.level == Level::FBS).collect();
        let o: Vec<f64> = now.iter().map(|r| r.overall).collect();
        let g: Vec<f64> = now.iter().filter_map(|r| r.gained).collect();
        let (mut up, mut lvl, mut ten) = (vec![], vec![], vec![]);
        for p in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
            let mut men: Vec<&&Row> = now.iter().filter(|r| r.position == p).collect();
            men.sort_by(|a, b| b.overall.total_cmp(&a.overall));
            ten.extend(men.iter().take(best * 2 / 3).map(|r| r.overall));
            top.entry(p).or_default().extend(men.iter().take(best).map(|r| (r.overall, age - 18)));
            // By where he stood a year ago, so luck this year isn't in it.
            men.retain(|r| r.gained.is_some());
            men.sort_by(|a, b| (b.overall - b.gained.unwrap()).total_cmp(&(a.overall - a.gained.unwrap())));
            up.extend(men.iter().take(best).filter_map(|r| r.gained));
            lvl.extend(men.iter().take(best).map(|r| r.overall));
        }
        println!(
            "{:<14} {} {:6} {:5.2} {:5.2} {:5.2} | {:5.2} {:5.2} {:5.2}",
            "", age - 18, now.len(), mean(&o), sd(&o), mean(&g), mean(&lvl), mean(&up), mean(&ten)
        );
    }
    let mut n = [0.0; 7];
    for men in top.values_mut() {
        men.sort_by(|a, b| b.0.total_cmp(&a.0));
        men.iter().take(best).for_each(|m| n[m.1.min(6) as usize] += 1.0);
    }
    let all: f64 = n.iter().sum();
    println!("  season's best by years out (1..5): {:?}", n[1..6].iter().map(|x| (1000.0 * x / all).round() / 10.0).collect::<Vec<_>>());
    for (what, to) in [("round one", 32), ("rounds 1-2", 64), ("whole draft", 300)] {
        let mut n = [0.0; 8];
        let mut good = vec![];
        for r in result.records.iter().filter(|r| r.draft_pick.is_some_and(|p| p <= to)) {
            if let Some(&age) = last.get(&r.player.id) {
                n[(age - 17).min(7) as usize] += 1.0;
            }
            if let Some(o) = result_rookie(rows, r.player.id) { good.push(o) }
        }
        let all: f64 = n.iter().sum();
        println!("  {what}: {:?} rookies {:.1}", n[2..7].iter().map(|x| (1000.0 * x / all).round() / 10.0).collect::<Vec<_>>(), mean(&good));
    }
}

fn result_rookie(rows: &Rows, id: u32) -> Option<f64> {
    (21..=25).find_map(|a| rows.get(&(2, a))?.iter().find(|r| r.id == id).map(|r| r.overall))
}

type Rows = BTreeMap<(usize, u32), Vec<Row>>;

fn play(opts: CohortOptions) -> (Rows, CohortResult, HashMap<u32, u32>) {
    let mut college: HashMap<u32, u32> = HashMap::new();
    let mut rows = Rows::new();
    let mut last: HashMap<u32, f64> = HashMap::new();
    let mut was: HashMap<u32, (Level, Position, f64)> = HashMap::new();
    let mut senior: HashMap<u32, Position> = HashMap::new();
    let result = watch_cohort(opts, &mut |look| {
        let p = look.player;
        let level = match look.level {
            Level::HS => 0,
            Level::NFL => 2,
            _ => 1,
        };
        if level == 1 {
            college.insert(p.id, p.age);
        }
        let prime = afm_engine::debug::expected(p);
        if (level, p.age) == (0, 17) {
            senior.insert(p.id, p.position);
        }
        let now = (look.level, p.position, p.overall());
        let before = was.insert(p.id, now).filter(|b| (b.0, b.1) == (now.0, now.1));
        rows.entry((level, p.age)).or_default().push(Row {
            id: p.id,
            level: look.level,
            gained: before.map(|b| now.2 - b.2),
            position: p.position,
            overall: p.overall(),
            skills: average(p.position, &p.attributes, drilled),
            body: average(p.position, &p.attributes, |a| a.profile().group == AttributeGroup::Physical),
            six: SIX.map(|a| p.attributes.get(a)),
            prime,
            moved: last.insert(p.id, prime).map(|before| prime - before),
            switched: senior.get(&p.id).is_some_and(|&spot| spot != p.position),
            began: p.learning.map(|l| l.past()).filter(|x| x.known()).map(|x| x.began()),
        });
    });
    (rows, result, college)
}

fn column(rows: &[Row], of: impl Fn(&Row) -> f64) -> Vec<f64> {
    rows.iter().map(of).collect()
}

/// The same against the average of his position, whose jobs ask for
/// different bodies and skills.
fn at_his_spot(rows: &[Row], of: impl Fn(&Row) -> f64) -> Vec<f64> {
    let mut spots: BTreeMap<Position, (f64, f64)> = BTreeMap::new();
    for r in rows {
        let s = spots.entry(r.position).or_default();
        *s = (s.0 + of(r), s.1 + 1.0);
    }
    rows.iter()
        .map(|r| {
            let (sum, n) = spots[&r.position];
            of(r) - sum / n
        })
        .collect()
}

fn sd(xs: &[f64]) -> f64 {
    let m = mean(xs);
    (xs.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / xs.len() as f64).sqrt()
}

/// The two classes by level and age: who is there, how good he is, how far
/// apart they are, and how much skills and body meet in one man at his
/// position.
fn ages(arms: &[(&str, Rows, CohortResult)]) {
    println!("level age class          n | overall   sd   p90   p99 1/1000  best | skills   sd  body  together");
    let keys: Vec<_> = arms[0].1.keys().copied().filter(|k| arms[0].1[k].len() >= 200).collect();
    for k in &keys {
        for (name, rows, _) in arms {
            let Some(rows) = rows.get(k) else { continue };
            let (o, s, b) = (column(rows, |r| r.overall), column(rows, |r| r.skills), column(rows, |r| r.body));
            println!(
                "{:<7} {:>2} {name:<8} {:>6} | {:7.2} {:4.1} {:5.1} {:5.1} {:6.1} {:5.1} | {:6.2} {:4.1} {:5.1} {:9.2}",
                LEVELS[k.0],
                k.1,
                rows.len(),
                mean(&o),
                sd(&o),
                quantile(&o, 0.9),
                quantile(&o, 0.99),
                quantile(&o, 0.999),
                quantile(&o, 1.0),
                mean(&s),
                sd(&s),
                mean(&b),
                correlation(&at_his_spot(rows, |r| r.skills), &at_his_spot(rows, |r| r.body)),
            );
        }
    }
    println!(
        "\nThe six no drill moves (mean, and how far apart)\nlevel age class   {}",
        SIX.map(|a| format!("{a:?}")).join("  ")
    );
    for k in &keys {
        for (name, rows, _) in arms {
            let Some(rows) = rows.get(k) else { continue };
            let cells = SIX.iter().enumerate().map(|(i, a)| {
                let xs = column(rows, |r| r.six[i]);
                format!("{:>w$}", format!("{:.1}/{:.1}", mean(&xs), sd(&xs)), w = format!("{a:?}").len())
            });
            println!("{:<7} {:>2} {name:<8} {}", LEVELS[k.0], k.1, cells.collect::<Vec<_>>().join("  "));
        }
    }
}

/// What everybody expects of the men of each age, and how that moved in a
/// year for the same men: a forecast that is right on average stays put.
fn expected(arms: &[(&str, Rows, CohortResult)]) {
    println!("\nIn his prime (expected, a year's move for the same men)\nlevel age class    expected  moved");
    for k in arms[0].1.keys().filter(|k| arms[0].1[k].len() >= 200) {
        for (name, rows, _) in arms {
            let Some(rows) = rows.get(k) else { continue };
            let moved: Vec<f64> = rows.iter().filter_map(|r| r.moved).collect();
            let moved = if moved.is_empty() { String::new() } else { format!("{:+.2}", mean(&moved)) };
            println!("{:<7} {:>2} {name:<8} {:8.2} {moved:>6}", LEVELS[k.0], k.1, mean(&column(rows, |r| r.prime)));
        }
    }
}

/// How many of each age are as good as the standard class's best 1 in 100
/// and 1 in 1,000, over everyone there.
fn best(standard: &Rows, open: &Rows) {
    println!("\nAs good as the standard class's best (open for every 100 standard)\nlevel   age  1 in 100  1 in 1000");
    for (k, rows) in standard.iter().filter(|(_, r)| r.len() >= 1000) {
        let Some(theirs) = open.get(k) else { continue };
        let xs = column(rows, |r| r.overall);
        let over = |rows: &[Row], bar: f64| rows.iter().filter(|r| r.overall >= bar).count() as f64;
        let share = |q: f64| {
            let bar = quantile(&xs, q);
            100.0 * over(theirs, bar) / over(rows, bar)
        };
        println!("{:<7} {:>3} {:9.0} {:10.0}", LEVELS[k.0], k.1, share(0.99), share(0.999));
    }
}

/// The share of men at each position, out of high school and drafted.
fn positions(arms: &[(&str, Rows, CohortResult)]) {
    println!(
        "\nPositions in percent (senior year, drafted)\nspot   {}",
        arms.iter().map(|a| format!("{:>14}", a.0)).collect::<String>()
    );
    for p in Position::ALL {
        let cells = arms.iter().map(|(_, rows, result)| {
            let seniors = &rows[&(0, 17)];
            let drafted: Vec<_> = result.records.iter().filter(|r| is_drafted(r)).collect();
            let hs = seniors.iter().filter(|r| r.position == p).count() as f64 / seniors.len() as f64;
            let pros = drafted.iter().filter(|r| r.player.position == p).count() as f64 / drafted.len() as f64;
            format!("{:>7.1}{:>7.1}", 100.0 * hs, 100.0 * pros)
        });
        println!("{:<7}{}", format!("{p:?}"), cells.collect::<String>());
    }
}

/// Every spot in the two classes, standard then open: what a year adds to
/// the same men there at each level, how good they are, and what a high
/// school's boys are expected to become.
fn spots(arms: &[(&str, Rows, CohortResult)]) {
    println!(
        "\nBy spot (standard, open)\nspot  a year adds: HS         FBS   below FBS         NFL | overall: HS    FBS, 21    NFL, 25 | expected of HS boys"
    );
    let at = |rows: &Rows, p: Position, of: &dyn Fn(&Row) -> Option<f64>| {
        mean(&rows.values().flatten().filter(|r| r.position == p).filter_map(of).collect::<Vec<_>>())
    };
    let gain = |level: fn(Level) -> bool| move |r: &Row| r.gained.filter(|_| level(r.level));
    for p in Position::ALL {
        let cells = |of: &dyn Fn(&Row) -> Option<f64>, digits: usize| {
            let [a, b] = [0, 1].map(|k| at(&arms[k].1, p, of));
            if digits == 2 { format!("{a:+5.2} {b:+5.2}") } else { format!("{a:4.1} {b:4.1}") }
        };
        let there = |rows: &Rows, key: (usize, u32), level: Level| {
            let men: Vec<f64> =
                rows[&key].iter().filter(|r| r.position == p && r.level == level).map(|r| r.overall).collect();
            mean(&men)
        };
        let good = |key, level| {
            let [a, b] = [0, 1].map(|k| there(&arms[k].1, key, level));
            format!("{a:4.1} {b:4.1}")
        };
        println!(
            "{:<5} {} {} {} {} | {}  {}  {} | {}",
            format!("{p:?}"),
            cells(&gain(|l| l == Level::HS), 2),
            cells(&gain(|l| l == Level::FBS), 2),
            cells(&gain(|l| matches!(l, Level::FCS | Level::SmallCollege)), 2),
            cells(&gain(|l| l == Level::NFL), 2),
            cells(&|r| (r.level == Level::HS).then_some(r.overall), 1),
            good((1, 21), Level::FBS),
            good((2, 25), Level::NFL),
            cells(&|r| (r.level == Level::HS).then_some(r.prime), 1),
        );
    }
}

/// The men who play another spot than as high school seniors: how many, and
/// how far their skills and their overall stand from the others' at the spot.
fn switched(arms: &[(&str, Rows, CohortResult)]) {
    println!("\nNew spot since high school (percent; skills and overall against the others there)\nlevel age class");
    for k in [(1, 18), (1, 19), (1, 20), (1, 21), (2, 24)] {
        for (name, rows, _) in arms {
            let Some(rows) = rows.get(&k) else { continue };
            let (skills, overall) = (at_his_spot(rows, |r| r.skills), at_his_spot(rows, |r| r.overall));
            let of = |xs: &[f64], new: bool| {
                mean(&rows.iter().zip(xs).filter(|(r, _)| r.switched == new).map(|(_, &x)| x).collect::<Vec<_>>())
            };
            println!(
                "{:<7} {:>2} {name:<8} {:5.1} {:+6.2} {:+6.2}",
                LEVELS[k.0],
                k.1,
                100.0 * rows.iter().filter(|r| r.switched).count() as f64 / rows.len() as f64,
                of(&skills, true) - of(&skills, false),
                of(&overall, true) - of(&overall, false),
            );
        }
    }
}

/// The open class by the age each began, wherever he still plays.
fn began(rows: &Rows) {
    println!("\nOpen: skills by the age he began (share of the freshmen)\nage     5-7  8-9  10-11  12-13  14");
    let group = |b: u32| match b {
        0..=7 => 0,
        8..=9 => 1,
        10..=11 => 2,
        12..=13 => 3,
        _ => 4,
    };
    let split = |k: (usize, u32)| {
        let mut g: [Vec<f64>; 5] = Default::default();
        for r in &rows[&k] {
            if let Some(b) = r.began {
                g[group(b)].push(r.skills);
            }
        }
        g
    };
    let all = rows[&(0, 14)].len() as f64;
    println!("share  {}", split((0, 14)).map(|g| format!("{:5.1}", 100.0 * g.len() as f64 / all)).join(" "));
    for k in [(0, 14), (0, 15), (0, 16), (0, 17), (1, 19), (1, 21), (2, 24)] {
        println!("{:<7}{}  {}", k.1, split(k).map(|g| format!("{:5.1}", mean(&g))).join(" "), LEVELS[k.0]);
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let size: usize = args.next().map_or(250_000, |s| s.replace('_', "").parse().expect("size must be a number"));
    let seed = args.next().unwrap_or_else(|| "open-class".to_string());
    if args.next().is_some_and(|x| x == "juniors") {
        if std::env::var("AFM_TUNE").is_err() {
            let (rows, result, last) = play(CohortOptions::new(size, seed.clone()));
            juniors("standard", &rows, &last, &result, size);
        }
        let (rows, result, last) = play(CohortOptions::new(size, seed).open());
        juniors("open", &rows, &last, &result, size);
        println!("  drafted by stars {:?}", summarize(&result).drafted_share_by_stars);
        println!("  seasons {:?}", summarize(&result).nfl.season_overall);
        return;
    }
    let standard = play(CohortOptions::new(size, seed.clone()));
    let open = play(CohortOptions::new(size, seed).open());
    let arms = [("standard", standard.0, standard.1), ("open", open.0, open.1)];
    ages(&arms);
    expected(&arms);
    best(&arms[0].1, &arms[1].1);
    positions(&arms);
    spots(&arms);
    began(&arms[1].1);
    switched(&arms);
    for (name, _, result) in &arms {
        let s = summarize(result);
        println!(
            "\n{name}: drafted {:.1}% of FBS signees' class, by stars {:?}\n  shares of the draft {:?}\n  rookies {:?}, first-rounders from outside the top 50: {}\n  seasons {:?}",
            100.0 * s.rates.drafted,
            s.draft_rate_by_stars,
            s.drafted_share_by_stars,
            s.draft.rookie_overall,
            s.draft.first_rounders_outside_top50,
            s.nfl.season_overall,
        );
    }
    debug_assert!(SIX.iter().all(|&a| lived(a)));
}
