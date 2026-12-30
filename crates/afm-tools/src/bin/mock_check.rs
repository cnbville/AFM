//! How well the public reads the coming draft (thread "Match mock drafts to
//! club boards", 2026-12-23): a world played on through its drafts, games on
//! the stand-in, with each spring's last mock drafts and big boards, the
//! December projected rounds and the advisory grades read against the picks
//! the clubs then made, beside real mocks, boards and grades
//! (`data/real-world/mock_accuracy.json`), and who came out early beside the
//! NFL's lists.
//! Usage: mock_check <world file> [drafts] [out.csv]
//! (4 drafts by default; the csv has a row for every declared prospect). The
//! report is printed after each draft on all of them so far. A world that
//! stands in July reads its first draft the April after.
//!
//! `mock_check <world file> gap <last day YYYY-MM-DD> [out.csv]` reads where
//! the mocks have a man beside his public rank, every Friday to that day or
//! draft morning: how many places apart by date and position, and the widest
//! (the csv has a row for every man a desk mocks). About 6 minutes from
//! 1 January to the draft on a full-size world.

use afm_engine::same::Same;
use std::collections::{BTreeMap, HashMap};

use afm_engine::calendar::Weekday;
use afm_engine::positions::{POSITION_COUNT, Position};
use afm_engine::world::eligibility::{division_of, exhausted_after};
use afm_engine::world::scouting::{board, public};
use afm_engine::world::{Stage, World};

/// What was said of a man before the draft.
#[derive(Clone, Copy)]
struct Said {
    round: u32,
    advisory: Option<u8>,
    early: bool,
}

struct Man {
    id: u32,
    pos: Position,
    grade: f64,
    score: f64,
    december: Option<Said>,
    /// The projected round on draft morning.
    round: u32,
    /// His pick, its round and his club, if one took him.
    went: Option<(u32, u32, usize)>,
}

/// A desk's last mock against the picks: first-rounders named, with the
/// right club, exact picks, within three, of how many.
#[derive(Default, Clone, Copy)]
struct Mock {
    named: usize,
    club: usize,
    exact: usize,
    near: usize,
}

struct Draft {
    year: i32,
    first: usize,
    men: Vec<Man>,
    mocks: Vec<(String, Mock)>,
    /// The first-round positions the mocks gave.
    mocked: [usize; POSITION_COUNT],
    /// Each desk's board and the consensus: hits in the top 32, 50 and 100.
    boards: Vec<(String, [Option<usize>; 3])>,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let file = args.get(1).expect("mock_check <world file> [drafts] [out.csv]");
    let drafts: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let t0 = std::time::Instant::now();
    let mut w = afm_engine::save::open_world(std::path::Path::new(file)).expect("read the world");
    w.options.engine_from = Some(2100);
    println!("{file}: {}", w.today);
    if args.get(2).is_some_and(|a| a == "gap") {
        let last = args.get(3).expect("the last day, YYYY-MM-DD");
        return gaps(&mut w, last, args.get(4).map(String::as_str));
    }
    let mut said: HashMap<u32, Said> = HashMap::new();
    let mut out: Vec<Draft> = Vec::new();
    while out.len() < drafts {
        // The reads and the advisory grades are out by Christmas.
        if w.today.parts().1 == 12 && w.today.parts().2 == 24 {
            said = w
                .people
                .iter()
                .filter(|p| matches!(p.stage, Stage::College | Stage::Declared))
                .filter_map(|p| {
                    let r = p.cal.draft_read?;
                    let early = !exhausted_after(p, division_of(p, &w.programs), w.year);
                    Some((p.player.id, Said { round: r.round, advisory: p.cal.advisory, early }))
                })
                .collect();
        }
        if w.today == w.dates.draft[0].date && !said.is_empty() && out.last().is_none_or(|d| d.year != w.year) {
            let d = eve(&w, &said);
            println!("{}: {} declared", w.today, d.0.men.len());
            let end = w.dates.draft[2].date;
            while w.today <= end {
                w.advance_day();
            }
            out.push(score(&w, d));
            println!("\n# After {} drafts", out.len());
            mocks(&out);
            boards(&out);
            rounds(&out);
            advisory(&out);
            positions(&out);
            entrants(&w, &out);
            println!("\n{:.0} s in", t0.elapsed().as_secs_f64());
        }
        w.advance_day();
    }
    if let Some(path) = args.get(3) {
        let mut s = String::from("year,id,pos,grade,score,dec_round,advisory,early,round,pick,went_round,club\n");
        for d in &out {
            for m in &d.men {
                let (dec, adv, early) =
                    m.december.map_or((0, 0, 0), |x| (x.round, x.advisory.unwrap_or(0), u8::from(x.early)));
                let (pick, round, club) = m.went.map_or((0, 0, -1), |x| (x.0, x.1, x.2 as i64));
                s += &format!(
                    "{},{},{},{:.3},{:.3},{dec},{adv},{early},{},{pick},{round},{club}\n",
                    d.year,
                    m.id,
                    m.pos.name(),
                    m.grade,
                    m.score,
                    m.round
                );
            }
        }
        std::fs::write(path, s).expect("write the csv");
    }
    println!("\ndone in {:.0} s", t0.elapsed().as_secs_f64());
}

/// A man in a desk's latest mock: his earliest pick there and his public
/// rank, both from 1.
struct Apart {
    rank: usize,
    spot: public::MockSpot,
    pos: Position,
    name: String,
}

impl Apart {
    fn places(&self) -> usize {
        self.rank.abs_diff(self.spot.first as usize)
    }
}

/// Every Friday to `last` or draft morning: the mocked men's public ranks
/// beside their picks.
fn gaps(w: &mut World, last: &str, csv: Option<&str>) {
    let mut rows = String::from("date,id,name,pos,rank,first,last,desks,of\n");
    println!("{:<11} {:>4} {:>7} {:>5} {:>4} {:>4} {:>4}", "", "men", "median", "90th", "max", ">50", ">100");
    loop {
        let draft = w.today == w.dates.draft[0].date;
        let day = w.today.to_string();
        if w.today.weekday() == Weekday::Fri || draft {
            let ranks = board::public_ranks(w);
            let mut v: Vec<(u32, Apart)> = public::mock_spots(w)
                .into_iter()
                .filter_map(|(id, spot)| {
                    let p = &w.people[w.person_at(id)?];
                    let pos = p.cal.pro_position.unwrap_or(p.player.position);
                    Some((id, Apart { rank: ranks.get(&id)? + 1, spot, pos, name: p.name.clone() }))
                })
                .collect();
            v.sort_by_key(|(id, a)| (std::cmp::Reverse(a.places()), *id));
            for (id, a) in &v {
                let s = a.spot;
                rows += &format!(
                    "{day},{id},{},{},{},{},{},{},{}\n",
                    a.name,
                    a.pos.name(),
                    a.rank,
                    s.first,
                    s.last,
                    s.desks,
                    s.of
                );
            }
            if !v.is_empty() {
                let at = |share: f64| v[((v.len() - 1) as f64 * (1.0 - share)).round() as usize].1.places();
                let over = |n: usize| v.iter().filter(|x| x.1.places() > n).count();
                println!(
                    "{day:<11} {:>4} {:>7} {:>5} {:>4} {:>4} {:>4}",
                    v.len(),
                    at(0.5),
                    at(0.9),
                    at(1.0),
                    over(50),
                    over(100)
                );
                for (_, a) in v.iter().take(4) {
                    let (s, pos) = (a.spot, a.pos.name());
                    println!("    {} {pos}: public {}, mocked {} by {} of {}", a.name, a.rank, s.text(), s.desks, s.of);
                }
                let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
                v.iter().for_each(|x| by.entry(x.1.pos.name()).or_default().push(x.1.places()));
                let by: Vec<String> = by
                    .iter()
                    .map(|(k, g)| format!("{k} {:.0} ({})", g.iter().sum::<usize>() as f64 / g.len() as f64, g.len()))
                    .collect();
                println!("    places apart on average (men): {}", by.join(", "));
            }
        }
        if draft || day.as_str() >= last {
            break;
        }
        w.advance_day();
    }
    if let Some(path) = csv {
        std::fs::write(path, rows).expect("write the csv");
    }
}

type Mocks = Vec<(String, Vec<u32>)>;

/// Draft morning: the class with its reads, the last mocks and boards, and
/// the club on each slot.
fn eve(w: &World, said: &HashMap<u32, Said>) -> (Draft, Mocks, Mocks, Vec<(usize, u32)>) {
    let men = w
        .people
        .iter()
        .filter(|p| p.stage == Stage::Declared)
        .filter_map(|p| {
            let r = p.cal.draft_read?;
            Some(Man {
                id: p.player.id,
                pos: p.cal.pro_position.unwrap_or(p.player.position),
                grade: r.grade,
                score: r.score,
                december: said.get(&p.player.id).copied(),
                round: r.round,
                went: None,
            })
        })
        .collect();
    let s = &w.scouting.public;
    let name = |k: u8| w.scouting.desks.get(k as usize).map_or(String::new(), |d| d.outlet.clone());
    let mocks = s.mocks.iter().map(|m| (name(m.0), m.2.clone())).collect();
    let mut boards: Mocks = s.boards.iter().map(|m| (name(m.0), m.2.clone())).collect();
    boards.push(("Consensus".into(), public::consensus(w).unwrap_or_default()));
    let slots = board::coming_slots(w);
    let first = slots.iter().filter(|s| s.1 == 1).count();
    let d = Draft { year: w.year, first, men, mocks: Vec::new(), mocked: [0; POSITION_COUNT], boards: Vec::new() };
    (d, mocks, boards, slots)
}

/// The draft made: every read against the picks.
fn score(w: &World, (mut d, mocks, boards, slots): (Draft, Mocks, Mocks, Vec<(usize, u32)>)) -> Draft {
    let went: HashMap<u32, (u32, u32, usize)> = w
        .people
        .iter()
        .filter_map(|p| {
            let (y, round, pick, t) = p.pro.as_ref()?.draft?;
            (y == d.year).then_some((p.player.id, (pick, round, t)))
        })
        .collect();
    for m in &mut d.men {
        m.went = went.get(&m.id).copied();
    }
    let pos: HashMap<u32, Position> = d.men.iter().map(|m| (m.id, m.pos)).collect();
    for (name, ids) in mocks {
        let mut m = Mock::default();
        for (k, id) in ids.iter().take(d.first).enumerate() {
            if let Some(p) = pos.get(id) {
                d.mocked[p.index()] += 1;
            }
            let Some(&(pick, round, club)) = went.get(id) else { continue };
            m.named += usize::from(round == 1);
            m.club += usize::from(round == 1 && slots.get(k).is_some_and(|s| s.0 == club));
            m.exact += usize::from(pick as usize == k + 1);
            m.near += usize::from(pick.abs_diff(k as u32 + 1) <= 3);
        }
        d.mocks.push((name, m));
    }
    for (name, ids) in boards {
        let hits = [32, 50, 100].map(|n| {
            (ids.len() >= n)
                .then(|| ids.iter().take(n).filter(|id| went.get(id).is_some_and(|x| x.0 as usize <= n)).count())
        });
        d.boards.push((name, hits));
    }
    d
}

fn mocks(all: &[Draft]) {
    println!("\n## The last mocks (first round; real median 2026: 37 of 96 points, about 25 named)");
    println!("year  desk                  named  right club  points of 96  exact pick  within 3");
    let mut sum = [0.0f64; 5];
    let mut n = 0.0;
    for d in all {
        for (name, m) in &d.mocks {
            let full = 32.0 / d.first.max(1) as f64;
            let v = [m.named, m.club, m.named + 2 * m.club, m.exact, m.near].map(|x| x as f64 * full);
            println!(
                "{}  {name:<20}  {:>5.1}  {:>10.1}  {:>12.1}  {:>10.1}  {:>8.1}",
                d.year, v[0], v[1], v[2], v[3], v[4]
            );
            sum.iter_mut().zip(v).for_each(|(s, x)| *s += x);
            n += 1.0;
        }
    }
    let v = sum.map(|x| x / f64::max(n, 1.0));
    println!("all   {:<20}  {:>5.1}  {:>10.1}  {:>12.1}  {:>10.1}  {:>8.1}", "", v[0], v[1], v[2], v[3], v[4]);
}

fn boards(all: &[Draft]) {
    println!("\n## The last big boards (share of the top N who went in the first N picks; real consensus about 80%)");
    let mut by: std::collections::BTreeMap<String, [(usize, usize); 3]> = Default::default();
    for d in all {
        for (name, hits) in &d.boards {
            let e = by.entry(name.clone()).or_default();
            for (k, h) in hits.iter().enumerate() {
                if let Some(h) = h {
                    e[k].0 += h;
                    e[k].1 += [32, 50, 100][k];
                }
            }
        }
    }
    println!("board                 top 32  top 50  top 100");
    for (name, v) in by {
        let s = v.map(|(a, b)| if b == 0 { "     -".into() } else { format!("{:>5.0}%", pct(a, b)) });
        println!("{name:<20}  {}  {}  {}", s[0], s[1], s[2]);
    }
}

/// Projected rounds against the round a man went in.
fn rounds(all: &[Draft]) {
    for (title, dec) in [("December's projected round", true), ("The projected round on draft morning", false)] {
        println!("\n## {title} (rows) and the round he went in (columns; share of the row, declared men)");
        println!("read    men     R1   R2   R3   R4   R5   R6   R7  none");
        for r in 1..=8u32 {
            let row: Vec<&Man> = all
                .iter()
                .flat_map(|d| &d.men)
                .filter(|m| if dec { m.december.is_some_and(|x| x.round == r) } else { m.round == r })
                .collect();
            let share = |c: u32| pct(row.iter().filter(|m| m.went.map_or(8, |x| x.1) == c).count(), row.len());
            let cells: Vec<String> = (1..=8).map(|c| format!("{:>4.0}", share(c))).collect();
            println!("{:<6} {:>5}  {}", if r == 8 { "none".into() } else { r.to_string() }, row.len(), cells.join(" "));
        }
    }
}

/// The advisory committee's word against the draft: of the men it graded in
/// the first or second round who came out, those taken in the first two.
fn advisory(all: &[Draft]) {
    println!("\n## The advisory committee's grades (declared men it graded)");
    println!("grade   men  went in it or sooner  by the end of round 2  undrafted");
    for g in 1..=8u8 {
        let row: Vec<&Man> = all
            .iter()
            .flat_map(|d| &d.men)
            .filter(|m| m.december.is_some_and(|x| x.early && x.advisory == Some(g)))
            .collect();
        if row.is_empty() {
            continue;
        }
        let by = |r: u32| pct(row.iter().filter(|m| m.went.is_some_and(|x| x.1 <= r)).count(), row.len());
        println!(
            "{g:<5}  {:>4}  {:>19.0}%  {:>20.0}%  {:>8.0}%",
            row.len(),
            by(g as u32),
            by(2),
            pct(row.iter().filter(|m| m.went.is_none()).count(), row.len())
        );
    }
    println!("(real, 2014-2024: 188 of 214 graded in the first two rounds went there, 88%; 2012-14: a first 74%)");
}

/// Positions in the first round and among the draftable reads, against the
/// clubs' own picks and the real drafts.
fn positions(all: &[Draft]) {
    println!("\n## Positions (% of the men)");
    println!("pos   mocked R1  picked R1 | read R1-2  picked R1-2 | read R1-7  picked R1-7  real R1-7");
    let real = afm_tools::stats::real_draft_shares();
    let count = |f: &dyn Fn(&Man) -> bool| {
        let mut v = [0usize; POSITION_COUNT];
        for m in all.iter().flat_map(|d| &d.men).filter(|m| f(m)) {
            v[m.pos.index()] += 1;
        }
        let n = v.iter().sum::<usize>();
        v.map(|x| pct(x, n))
    };
    let mut mocked = [0usize; POSITION_COUNT];
    all.iter().for_each(|d| mocked.iter_mut().zip(d.mocked).for_each(|(a, b)| *a += b));
    let n = mocked.iter().sum::<usize>();
    let mocked = mocked.map(|x| pct(x, n));
    // The best reads left in the class, as many as the clubs picked.
    let mut top: HashMap<(i32, u32), usize> = HashMap::new();
    for d in all {
        let mut v: Vec<(f64, u32)> = d.men.iter().map(|m| (m.score, m.id)).collect();
        v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (k, x) in v.iter().enumerate() {
            top.insert((d.year, x.1), k + 1);
        }
    }
    let year: HashMap<u32, i32> = all.iter().flat_map(|d| d.men.iter().map(|m| (m.id, d.year))).collect();
    let rank = |m: &Man| top[&(year[&m.id], m.id)];
    let picks: HashMap<i32, usize> =
        all.iter().map(|d| (d.year, d.men.iter().filter(|m| m.went.is_some()).count())).collect();
    let two: HashMap<i32, usize> =
        all.iter().map(|d| (d.year, d.men.iter().filter(|m| m.went.is_some_and(|x| x.1 <= 2)).count())).collect();
    let went1 = count(&|m| m.went.is_some_and(|x| x.1 == 1));
    let read2 = count(&|m| rank(m) <= two[&year[&m.id]]);
    let went2 = count(&|m| m.went.is_some_and(|x| x.1 <= 2));
    let read7 = count(&|m| rank(m) <= picks[&year[&m.id]]);
    let went7 = count(&|m| m.went.is_some());
    let mut gap = [0.0; 3];
    for pos in Position::ALL {
        let k = pos.index();
        gap[0] += (mocked[k] - went1[k]).abs();
        gap[1] += (read2[k] - went2[k]).abs();
        gap[2] += (read7[k] - went7[k]).abs();
        println!(
            "{:<4}  {:>9.1}  {:>9.1} | {:>9.1}  {:>11.1} | {:>9.1}  {:>11.1}  {:>9.1}",
            pos.name(),
            mocked[k],
            went1[k],
            read2[k],
            went2[k],
            read7[k],
            went7[k],
            100.0 * real[k]
        );
    }
    println!(
        "summed gap to the clubs' picks: {:.1} mocked, {:.1} in two rounds, {:.1} in seven",
        gap[0], gap[1], gap[2]
    );
}

/// Who came out early, by December round, and where they went.
fn entrants(w: &World, all: &[Draft]) {
    println!("\n## Early entrants (real: 128 in 2021, 100, 82, about 59, 70 and 63 in 2026)");
    println!("draft  declared  withdrew  net  undrafted  by December round (declared/read, 8 = none)");
    for l in w.log_history.iter().filter(|l| all.iter().any(|d| d.year == l.year + 1)) {
        let by: Vec<String> = l.entry_by_round.iter().map(|r| format!("{}/{}", r[1], r[0])).collect();
        println!(
            "{}  {:>8}  {:>8}  {:>3}  {:>9}  {}",
            l.year + 1,
            l.declared,
            l.withdrew,
            l.declared as i64 - l.withdrew as i64,
            l.early_drafted[7],
            by.join(" ")
        );
    }
    let mut by = [[0usize; 2]; POSITION_COUNT];
    for m in all.iter().flat_map(|d| &d.men).filter(|m| m.december.is_some_and(|x| x.early)) {
        by[m.pos.index()][0] += 1;
        by[m.pos.index()][1] += usize::from(m.went.is_some());
    }
    let v: Vec<String> =
        Position::ALL.into_iter().map(|p| format!("{} {}/{}", p.name(), by[p.index()][1], by[p.index()][0])).collect();
    println!("by position (drafted/came out): {}", v.join(", "));
}

fn pct(a: usize, b: usize) -> f64 {
    100.0 * a as f64 / b.max(1) as f64
}
