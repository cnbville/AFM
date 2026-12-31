//! The NFL clubs' scouting year measured (NFL Ground lane NF1): what lands
//! in all 32 clubs' files month by month, and what they hold on draft
//! morning, so a change to the year is proved look for look.
//!
//! Usage: scout_year_check play <world file> <out folder> [draft year]
//!   plays a world on (games on the stand-in) to a draft's morning, the next
//!   one unless named, and prints the looks by kind and month, the slowest
//!   days, each club's looks by kind on the coming class on draft morning,
//!   and what `DRAFTS` drafts from that morning come to: positions by round
//!   and trades. Writes `looks.csv` (every look: club, player id, who by his
//!   key, kind, date), `boards.csv` (each club's grade of each man) and
//!   `morning.afmworld`, the morning itself.
//! scout_year_check compare <folder before> <folder after>
//!   reads two such folders beside each other: looks a club by kind, how many
//!   (man, looker, kind) are in both, and how far the clubs' grades and the
//!   order of their boards moved.

use afm_engine::same::Same;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use afm_engine::debug::{draft_nights, draft_replays};
use afm_engine::world::World;
use afm_engine::world::franchise::active_teams_in;
use afm_engine::world::pro::scouts::Look;

const DRAFTS: u32 = 20;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("play") => play(&a[2], Path::new(&a[3]), a.get(4).and_then(|s| s.parse().ok())),
        Some("compare") => compare(Path::new(&a[2]), Path::new(&a[3])),
        _ => eprintln!("scout_year_check play <world file> <out folder> [draft year] | compare <before> <after>"),
    }
}

/// Who looked, by name: a scout's own key, or the code of the rest.
fn who(w: &World, t: usize, l: &Look) -> String {
    match w.clubs[t].scout(l.who) {
        Some(s) => format!("{:?}:{:x}", s.role, s.key),
        None => format!("code:{}", l.who),
    }
}

fn play(file: &str, out: &Path, year: Option<i32>) {
    std::fs::create_dir_all(out).expect("make the folder");
    let t0 = Instant::now();
    let mut w = afm_engine::save::open_world(Path::new(file)).expect("read the world");
    w.options.engine_from = Some(2100);
    println!("read in {:.0} s, {}", t0.elapsed().as_secs_f64(), w.today);
    let mut days: Vec<(f64, String)> = Vec::new();
    let mut held: HashMap<(usize, u32), usize> = HashMap::new();
    let mut by_month: BTreeMap<(i32, u32), BTreeMap<String, usize>> = BTreeMap::new();
    loop {
        let day = w.today;
        let s = Instant::now();
        w.advance_day();
        days.push((s.elapsed().as_secs_f64(), day.to_string()));
        // What the day added to the files (a look keeps its place in them).
        let (y, m, _) = day.parts();
        let mut now: HashMap<(usize, u32), usize> = HashMap::new();
        for (t, c) in w.clubs.iter().enumerate() {
            for (&id, v) in &c.files {
                let had = held.get(&(t, id)).copied().unwrap_or(0).min(v.len());
                for l in &v[had..] {
                    *by_month.entry((y, m)).or_default().entry(format!("{:?}", l.kind)).or_default() += 1;
                }
                now.insert((t, id), v.len());
            }
        }
        held = now;
        if w.today.day() == 1 {
            println!("{} {:.0} s", w.today, t0.elapsed().as_secs_f64());
        }
        if w.today == w.dates.draft[0].date && year.is_none_or(|y| y == w.year) {
            break;
        }
    }
    let n = active_teams_in(&w, w.year).len().max(1) as f64;
    println!("\nlooks filed a club, by the month they went in:");
    for ((y, m), k) in &by_month {
        let words: Vec<String> = k.iter().map(|(k, v)| format!("{k} {:.1}", *v as f64 / n)).collect();
        println!("  {y}-{m:02}  {}", words.join(", "));
    }
    let total: f64 = days.iter().map(|d| d.0).sum();
    println!("\n{} days in {total:.0} s", days.len());
    days.sort_by(|a, b| b.0.same_cmp(&a.0));
    for (s, d) in days.iter().take(12) {
        println!("  {d}: {s:.1} s");
    }
    afm_engine::save::write_world(&w, &out.join("morning.afmworld"), "Draft morning", "scout_year_check", None)
        .expect("write the morning");
    morning(&mut w, out);
}

/// The draft morning's files and boards, and the drafts made from it.
fn morning(w: &mut World, out: &Path) {
    let mut csv = std::io::BufWriter::new(std::fs::File::create(out.join("looks.csv")).expect("looks.csv"));
    writeln!(csv, "club,id,who,kind,date").unwrap();
    for (t, c) in w.clubs.iter().enumerate() {
        let mut ids: Vec<u32> = c.files.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            for l in &c.files[&id] {
                writeln!(csv, "{t},{id},{},{:?},{}", who(w, t, l), l.kind, l.date).unwrap();
            }
        }
    }
    drop(csv);
    let seeds: Vec<u32> = (0..DRAFTS).map(|k| 7919 + 104_729 * k).collect();
    let (slots, drafts) = draft_replays(w, &seeds);
    let run = w.draft_run.clone().expect("the draft is set up");
    let mut csv = std::io::BufWriter::new(std::fs::File::create(out.join("boards.csv")).expect("boards.csv"));
    writeln!(csv, "club,id,pos,public,grade").unwrap();
    let mut filed = 0;
    for (t, b) in run.boards.iter().enumerate() {
        filed += b.filed;
        for &(i, _) in &run.pool {
            if let Some(g) = b.grade.get(&i) {
                let p = &w.people[i].player;
                writeln!(csv, "{t},{},{},{},{g:.3}", p.id, p.position, run.public_rank.get(&i).map_or(0, |r| r + 1))
                    .unwrap();
            }
        }
    }
    drop(csv);
    println!("\nmen on file a club on draft morning: {:.0}", filed as f64 / run.boards.len().max(1) as f64);
    println!("\nposition, picks a draft by round ({DRAFTS} drafts, {slots} picks):");
    let mut by: BTreeMap<String, [f64; 8]> = BTreeMap::new();
    for p in drafts.iter().flatten() {
        let e = by.entry(p.pos.to_string()).or_default();
        e[(p.round as usize).clamp(1, 7)] += 1.0 / DRAFTS as f64;
        e[0] += 1.0 / DRAFTS as f64;
    }
    for (pos, r) in &by {
        let words: Vec<String> = r[1..].iter().map(|x| format!("{x:.1}")).collect();
        println!("  {pos:4} {:5.1}  {}", r[0], words.join(" "));
    }
    let nights = draft_nights(w, &seeds);
    let mut trades = [0.0; 8];
    for t in nights.iter().flatten() {
        trades[(t.round as usize).clamp(1, 7)] += 1.0 / DRAFTS as f64;
        trades[0] += 1.0 / DRAFTS as f64;
    }
    let words: Vec<String> = trades[1..].iter().map(|x| format!("{x:.1}")).collect();
    println!("\ntrades a draft {:.1}, by round {}", trades[0], words.join(" "));
}

type Row = (usize, u32, String, String);

/// A folder's looks, a summer film look and the fall call by the same scout
/// that follows counted once, as the clubs read them (`scout_year::folded`).
fn rows(dir: &Path) -> Vec<(Row, String)> {
    let text = std::fs::read_to_string(dir.join("looks.csv")).expect("looks.csv");
    let mut v: Vec<(Row, String)> = text
        .lines()
        .skip(1)
        .map(|l| {
            let c: Vec<&str> = l.split(',').collect();
            ((c[0].parse().unwrap(), c[1].parse().unwrap(), c[2].into(), c[3].into()), c[4].into())
        })
        .collect();
    let mut calls: HashMap<(usize, u32, String), String> = HashMap::new();
    for ((t, id, who, _), date) in v.iter().filter(|x| x.0.3 == "School") {
        let at = calls.entry((*t, *id, who.clone())).or_default();
        if *date > *at {
            at.clone_from(date);
        }
    }
    let summer = |d: &str| ["-05-", "-06-", "-07-"].iter().any(|m| d.contains(m));
    let all = v.len();
    v.retain(|((t, id, who, kind), date)| {
        !(kind == "Film" && summer(date) && calls.get(&(*t, *id, who.clone())).is_some_and(|c| c > date))
    });
    let left = v.iter().filter(|x| x.0.3 == "Film" && summer(&x.1)).count();
    println!("{}: {} summer looks part of a call, {left} with no call after", dir.display(), all - v.len());
    v
}

fn boards(dir: &Path) -> HashMap<(usize, u32), f64> {
    let text = std::fs::read_to_string(dir.join("boards.csv")).expect("boards.csv");
    text.lines()
        .skip(1)
        .map(|l| {
            let c: Vec<&str> = l.split(',').collect();
            ((c[0].parse().unwrap(), c[1].parse().unwrap()), c[4].parse().unwrap())
        })
        .collect()
}

fn compare(a: &Path, b: &Path) {
    let (ra, rb) = (rows(a), rows(b));
    let clubs = ra.iter().map(|x| x.0.0).collect::<HashSet<_>>().len().max(1) as f64;
    let mut kinds: BTreeMap<&str, [usize; 4]> = BTreeMap::new();
    let count = |v: &[(Row, String)]| {
        let mut m: HashMap<Row, usize> = HashMap::new();
        for x in v {
            *m.entry(x.0.clone()).or_default() += 1;
        }
        m
    };
    let (ca, cb) = (count(&ra), count(&rb));
    // The man looked at, whoever looked.
    let men = |v: &[(Row, String)]| v.iter().map(|x| (x.0.0, x.0.1, x.0.3.clone())).collect::<HashSet<_>>();
    let (ma, mb) = (men(&ra), men(&rb));
    for (r, &n) in &ca {
        let e = kinds.entry(&r.3).or_default();
        e[0] += n;
        e[2] += n.min(cb.get(r).copied().unwrap_or(0));
    }
    for (r, &n) in &cb {
        kinds.entry(&r.3).or_default()[1] += n;
    }
    for (t, id, k) in &ma {
        if mb.contains(&(*t, *id, k.clone())) {
            kinds.entry(k).or_default()[3] += 1;
        }
    }
    println!("looks a club on draft morning: kind, before, after, the same man by the same looker, the same man");
    for (k, e) in &kinds {
        let men = ma.iter().filter(|x| x.2 == *k).count().max(1);
        println!(
            "  {k:10} {:7.1} {:7.1}   {:3.0}%  {:3.0}%",
            e[0] as f64 / clubs,
            e[1] as f64 / clubs,
            100.0 * e[2] as f64 / e[0].max(1) as f64,
            100.0 * e[3] as f64 / men as f64
        );
    }
    let (ba, bb) = (boards(a), boards(b));
    let mut d: Vec<f64> = ba.iter().filter_map(|(k, g)| bb.get(k).map(|h| h - g)).collect();
    d.sort_by(f64::same_cmp);
    let mean = d.iter().sum::<f64>() / d.len().max(1) as f64;
    let sd = (d.iter().map(|x| (x - mean).same_powi(2)).sum::<f64>() / d.len().max(1) as f64).sqrt();
    println!("\ngrades in both: {}, the change {mean:+.2} on average, sd {sd:.2}", d.len());
    let top = |m: &HashMap<(usize, u32), f64>, t: usize, n: usize| -> HashSet<u32> {
        let mut v: Vec<(f64, u32)> = m.iter().filter(|x| x.0.0 == t).map(|x| (*x.1, x.0.1)).collect();
        v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        v.into_iter().take(n).map(|x| x.1).collect()
    };
    let mut teams: Vec<usize> = ba.keys().map(|k| k.0).collect();
    teams.sort_unstable();
    teams.dedup();
    for n in [32, 100, 250] {
        let same: usize = teams.iter().map(|&t| top(&ba, t, n).intersection(&top(&bb, t, n)).count()).sum();
        println!("a club's top {n}: {:.0}% the same men", 100.0 * same as f64 / (n * teams.len().max(1)) as f64);
    }
}
