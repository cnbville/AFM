//! The combined draft grade checked on a draft morning (2026-12-25; `world::grade`, how it works in
//! `docs/reference/how-it-works/draft.md`, "The combined draft grade"). A
//! draft morning's world comes from `observed_check morning <world> <out> on`.
//!
//! `grade_check scores <world>`: the public boards' numbers by rank as the
//! file has them, and how much of the season being played is on film.
//! `grade_check board <world> [men]`: the class as the grade has it: the
//! best men with their parts, how far the clubs are from the record and from
//! each other, and who goes where.
//! `grade_check rows <world> <out.csv>`: every man of the class, his level,
//! what his grade is made of and what he hides, for working on the weights.
//! `grade_check levels <out.json> <games> <world>...`: the average FCS team
//! against the average team of every other college level on the match engine,
//! neutral field, random pairs: how many points a game apart the levels stand
//! (`data/draft_grade/levels.json`, `world::grade::season::under_fcs`), each
//! world counting the same.
//! `grade_check relevel <world> <out>`: a filmed world with its teams'
//! strengths read again at today's distances between the levels.
//! `grade_check hidden <world> [drafts]`: the hidden numbers of every college
//! man dealt out again among them: how far any grade, board or pick moves
//! (none may).
//! `grade_check receiver <world> [men] [drafts]`: ordinary receivers of the
//! draft conversation given one season where only the touchdowns change, and
//! where they go.
//! `grade_check picks <world> [drafts] [on|off]`: who goes in each round by
//! position beside the real drafts, and how good the men taken turn out by
//! the game's own rating (which nobody in the draft may read).
//! `grade_check history <world>`: the world's own past drafts by the level of
//! the school (as it plays today) beside the real ones.
//! `grade_check market <world> <out folder> [turns] [sets] [drafts]`: settles
//! what each place at a position goes for (`data/draft_grade/places.json`):
//! whole drafts are made, each place moves until the k-th man at a position
//! goes where the k-th man there really goes, and the class's own best men
//! are written as the typical ones (the filmed table's or the first
//! draft's, whichever read the class). Each set of drafts draws what
//! everybody gets wrong again. `AFM_PLACES=<folder>` runs any mode on such a
//! folder's prices instead of the shipped ones.
//! `grade_check average <out folder> <market folder>...`: the prices and
//! typical classes of several such folders as one, so no single class's luck
//! at a position sets them.
//! `grade_check skills <out.json> <morning>...`: learns what a man's record
//! says of each of his skills (`data/draft_grade/skills.json`,
//! `world::grade::skills`) on draft mornings, each world counting the same.
//! A set of lines no morning here speaks to stays as `<out.json>` has it:
//! run it on mornings read from the stat book and on filmed ones.
//! `grade_check film <world> <out> [on|off] [reload]`: a world from the
//! summer played to ten days after its next draft with every game on the
//! engine: what the season's film gives the class, prints of everybody's
//! ratings on the way (the same with the switch on and off until December)
//! and, with `reload`, a save and a load in October, in February, during the
//! draft and after it. `AFM_NO_HS=1` keeps high school games on the stand-in,
//! `AFM_OPEN=1` plays it as an Open development career (a high school seat).
use afm_engine::calendar::Date;
use afm_engine::debug::{
    ArmPick, GradeRow, Shipped, Typical, deal_hidden, draft_class, draft_film_share, draft_prices, draft_replays,
    draft_store, give_receiver, grade_rows, prices_from, try_prices,
};
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::data::Division;
use afm_engine::world::observed::red_flags;
use afm_engine::world::scouting::file::injury_record;
use afm_engine::world::scouting::own::{Service, service_grade};
use afm_engine::world::{Stage, World};
use std::collections::BTreeMap;
use std::path::Path;

fn read(path: &str) -> World {
    afm_engine::save::read_world(Path::new(path)).expect("read the world")
}

fn seeds(n: u32) -> Vec<u32> {
    (0..n).map(|k| 7919 + 104_729 * k).collect()
}

/// Real picks a draft by position and round, 2006 to 2025.
const REAL: [(Position, [f64; 7]); 14] = [
    (Position::QB, [3.2, 0.8, 1.4, 1.5, 1.2, 1.9, 1.6]),
    (Position::RB, [1.4, 2.4, 2.9, 4.3, 3.6, 4.4, 3.6]),
    (Position::WR, [4.1, 4.7, 4.4, 4.6, 3.8, 5.1, 4.9]),
    (Position::TE, [1.0, 2.1, 2.6, 2.8, 2.1, 1.8, 2.4]),
    (Position::OT, [3.9, 2.1, 2.3, 1.9, 1.9, 2.1, 2.4]),
    (Position::IOL, [2.4, 3.2, 4.6, 4.2, 3.6, 5.1, 4.0]),
    (Position::EDGE, [4.9, 4.0, 4.5, 3.1, 3.4, 2.6, 4.1]),
    (Position::DT, [3.2, 3.1, 4.1, 3.6, 3.6, 3.9, 3.6]),
    (Position::LB, [2.1, 2.1, 3.7, 3.7, 5.2, 3.6, 3.8]),
    (Position::CB, [4.0, 3.9, 3.9, 3.8, 5.0, 4.6, 4.9]),
    (Position::S, [1.5, 3.3, 3.1, 3.5, 2.8, 3.6, 2.9]),
    (Position::K, [0.0; 7]),
    (Position::P, [0.0; 7]),
    (Position::LS, [0.0; 7]),
];

/// The pick the k-th man at a position goes at, the middle of the drafts of
/// 2012 to 2025; the places after the last one mostly go undrafted.
const SLOTS: [(Position, &[f64]); 14] = [
    (Position::QB, &[1.0, 4.0, 13.5, 39.0, 77.5, 108.0, 130.5, 169.0, 189.0, 218.0, 238.0]),
    (
        Position::RB,
        &[
            17.0, 33.0, 44.5, 63.5, 73.5, 85.0, 96.0, 106.0, 114.0, 122.5, 127.5, 136.0, 151.0, 159.5, 170.5, 179.0,
            193.5, 199.5, 213.5, 219.0, 239.5, 249.0,
        ],
    ),
    (
        Position::WR,
        &[
            8.0, 14.0, 18.5, 23.0, 36.0, 45.0, 52.0, 58.5, 67.5, 69.0, 76.0, 86.5, 94.0, 100.5, 106.5, 110.0, 128.0,
            137.5, 144.5, 154.5, 163.5, 172.5, 188.5, 190.5, 204.0, 207.0, 210.0, 221.5, 228.0, 239.0, 247.0, 249.0,
        ],
    ),
    (Position::TE, &[23.0, 47.5, 58.5, 84.0, 94.5, 106.0, 119.0, 131.0, 137.5, 155.0, 169.5, 209.0, 220.5, 249.0]),
    (
        Position::OT,
        &[6.0, 10.0, 13.5, 28.0, 43.5, 54.5, 73.0, 91.0, 108.0, 126.5, 141.5, 157.0, 190.5, 207.5, 211.5, 228.5, 242.5],
    ),
    (
        Position::IOL,
        &[
            14.5, 26.0, 36.5, 43.5, 56.0, 63.0, 72.0, 77.0, 85.5, 94.5, 102.5, 109.5, 119.0, 127.5, 141.0, 144.5,
            151.0, 159.5, 168.0, 184.0, 191.5, 205.0, 212.5, 225.5, 228.0, 232.5, 242.0, 252.0,
        ],
    ),
    (
        Position::EDGE,
        &[
            3.0, 10.0, 18.0, 21.5, 28.5, 38.5, 43.5, 49.0, 59.5, 66.0, 76.0, 84.0, 91.5, 103.5, 118.5, 131.0, 136.0,
            156.5, 169.0, 178.0, 180.0, 186.0, 217.5, 225.0, 229.0, 246.0,
        ],
    ),
    (
        Position::DT,
        &[
            10.0, 14.0, 28.0, 36.0, 49.0, 52.0, 58.5, 81.5, 83.5, 95.0, 101.0, 112.5, 122.0, 136.0, 155.5, 157.5,
            178.5, 192.0, 197.5, 201.5, 212.0, 223.0, 233.0, 243.5, 248.0,
        ],
    ),
    (
        Position::LB,
        &[
            19.5, 29.0, 43.0, 57.0, 67.5, 77.5, 90.0, 102.5, 116.0, 118.0, 127.5, 143.0, 144.5, 161.0, 168.5, 176.0,
            183.5, 189.5, 199.5, 213.5, 225.0, 232.5, 245.0, 251.0,
        ],
    ),
    (
        Position::CB,
        &[
            8.0, 15.0, 22.0, 25.5, 34.0, 43.5, 50.5, 58.0, 67.5, 75.5, 86.5, 100.5, 106.0, 118.0, 132.5, 138.0, 143.5,
            150.5, 159.0, 164.5, 176.0, 185.5, 196.5, 206.0, 213.0, 229.5, 237.0, 244.0, 249.5,
        ],
    ),
    (
        Position::S,
        &[
            19.5, 33.5, 40.0, 53.5, 65.0, 79.0, 96.0, 100.5, 110.0, 118.5, 127.5, 139.5, 151.0, 166.0, 187.5, 194.5,
            208.5, 223.0, 229.5, 252.0,
        ],
    ),
    // The specialists' are averages of the logs, 2006 to 2025, with a year
    // without a k-th man at `UNDRAFTED`: one more or less is a draft's luck.
    (Position::K, &[158.0, 215.3, 272.0]),
    (Position::P, &[165.0, 222.4, 273.8]),
    (Position::LS, &[266.8, 303.2]),
];

/// Where a man nobody drafts counts as going.
const UNDRAFTED: f64 = 308.0;

const RANKS: [usize; 25] =
    [1, 2, 3, 5, 8, 10, 15, 20, 32, 48, 64, 80, 100, 130, 160, 200, 257, 300, 350, 400, 500, 650, 800, 1000, 1500];

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |k: usize, d: u32| a.get(k).and_then(|s| s.parse().ok()).unwrap_or(d);
    let t0 = std::time::Instant::now();
    if let Ok(folder) = std::env::var("AFM_PLACES") {
        try_prices(Some(prices_from(Path::new(&folder))));
    }
    if a[1] == "average" {
        average(&a[2], &a[3..]);
        return;
    }
    if a[1] == "skills" {
        skills(&a[2], &a[3..]);
        eprintln!("done by {:.0} s", t0.elapsed().as_secs_f64());
        return;
    }
    if a[1] == "levels" {
        levels(&a[2], arg(3, 2_000) as usize, &a[4..]);
        return;
    }
    let mut w = read(&a[2]);
    eprintln!("read by {:.0} s", t0.elapsed().as_secs_f64());
    match a[1].as_str() {
        "scores" => {
            scores(&w);
            // The boards of draft morning by rank, the switch as asked.
            w.options.observed_draft = a.get(3).is_some_and(|x| x == "on");
            draft_replays(&mut w, &[]);
            let run = w.draft_run.as_ref().expect("a draft set up");
            println!("draft morning: rank, the pool's number, the middle club's board");
            let boards: Vec<Vec<f64>> = run
                .boards
                .iter()
                .filter(|b| !b.grade.is_empty())
                .map(|b| {
                    let mut v: Vec<f64> = b.grade.values().copied().collect();
                    v.sort_by(|a, b| b.same_cmp(a));
                    v
                })
                .collect();
            for k in RANKS {
                let at: Vec<f64> = boards.iter().filter_map(|v| v.get(k - 1).copied()).collect();
                if let Some(p) = run.pool.get(k - 1) {
                    println!("rank {k:>5}: {:.2}  {:.2}", p.1, mean(&at));
                }
            }
        }
        "board" => {
            w.options.observed_draft = true;
            let rows = grade_rows(&mut w);
            board(&w, &rows, arg(3, 40) as usize);
        }
        "rows" => {
            w.options.observed_draft = true;
            let rows = grade_rows(&mut w);
            write_rows(&w, &rows, &a[3]);
        }
        "relevel" => {
            afm_engine::debug::relevel(&mut w);
            afm_engine::save::write_world(&w, Path::new(&a[3]), "Draft morning", "grade_check", None).expect("write");
        }
        "hidden" => hidden(&mut w, arg(3, 3)),
        "receiver" => receiver(&a[2], w, arg(3, 5) as usize, arg(4, 3)),
        "picks" => {
            w.options.observed_draft = a.get(4).is_none_or(|x| x != "off");
            let (_, nights) = draft_replays(&mut w, &seeds(arg(3, 20)));
            picks(&w, &nights);
            winners(&w, &nights);
        }
        "history" => history(&w),
        "market" => market(&mut w, &a[3], arg(4, 5), arg(5, 3), arg(6, 4)),
        "film" => film(w, &a[3], a.get(4).is_none_or(|x| x != "off"), a.get(5).is_some_and(|x| x == "reload")),
        _ => eprintln!(
            "grade_check scores | board | rows | levels | relevel | hidden | receiver | picks | history | market | average | skills | film <world>"
        ),
    }
    eprintln!("done by {:.0} s", t0.elapsed().as_secs_f64());
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

fn spread(v: &[f64]) -> f64 {
    let m = mean(v);
    (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len().max(1) as f64).sqrt()
}

fn scores(w: &World) {
    let mut v: Vec<f64> = w
        .people
        .iter()
        .filter(|p| p.stage == Stage::Declared)
        .filter_map(|p| p.cal.draft_read.map(|r| r.score))
        .collect();
    v.sort_by(|a, b| b.same_cmp(a));
    if let Some(share) = draft_film_share(w) {
        println!("{:.1}% of the season's dropbacks are on film", 100.0 * share);
    }
    // One man's grade as a player page asks for it, with everybody's film
    // worked out for him alone.
    let senior = |i: &usize| {
        let p = &w.people[*i];
        p.stage == Stage::College && w.year + 1 - p.class_of >= 4 && p.cal.draft_read.is_some()
    };
    if let Some(i) = (0..w.people.len()).find(senior) {
        let t = std::time::Instant::now();
        let g = service_grade(w, Service::National, i);
        println!("one senior's grade from a scouting service: {g:?} in {:.0} ms", 1000.0 * t.elapsed().as_secs_f64());
    }
    println!("{} men on the public board", v.len());
    for k in RANKS {
        if let Some(x) = v.get(k - 1) {
            println!("rank {k:>5}: {x:.2}");
        }
    }
}

fn write_rows(w: &World, rows: &[GradeRow], out: &str) {
    let mut t = String::from(
        "world,id,pos,level,rank,grade,film,stats,schools,playing,awards,age,tests,seen,unsure,overall,at24\n",
    );
    for r in rows {
        let p = r.grade.parts;
        let level = w.people[r.i].college.map_or("none".to_string(), |c| format!("{:?}", w.programs[c].division));
        t += &format!("{},{},{},{level},{},{:.2}", w.options.seed, r.id, r.pos, r.rank, r.grade.grade);
        for x in [p.film, p.stats, p.level, p.playing, p.awards, p.age, p.tests, r.grade.seen, r.grade.unsure] {
            t += &format!(",{x:.3}");
        }
        let him = &w.people[r.i].player;
        t += &format!(",{:.2},{:.2}\n", r.overall, afm_engine::debug::at_24(him));
    }
    std::fs::write(out, t).expect("write the rows");
}

/// How far the levels below the FCS stand under it, over several worlds.
fn levels(out: &str, games: usize, worlds: &[String]) {
    let mut sum: BTreeMap<&'static str, (f64, f64)> = BTreeMap::new();
    for path in worlds {
        println!("{path}");
        for (d, gap) in level_gaps(&read(path), games) {
            let s = sum.entry(d.name()).or_default();
            *s = (s.0 + gap, s.1 + 1.0);
        }
    }
    let file: BTreeMap<&str, f64> = sum.iter().map(|(d, (s, n))| (*d, (s / n * 10.0).round() / 10.0)).collect();
    std::fs::write(out, serde_json::to_string_pretty(&file).expect("json") + "\n").expect("write the levels");
    println!("{file:?}");
}

/// One world's levels below the FCS, in points a game under it, from final
/// scores alone (and the FBS printed beside them).
fn level_gaps(w: &World, games: usize) -> Vec<(Division, f64)> {
    use afm_engine::game::{GameTeam, flow::quick_game};
    use rayon::prelude::*;
    let teams = |d: Division| -> Vec<GameTeam> {
        let at = (0..w.programs.len()).filter(|&p| w.programs[p].division == d);
        let mut t: Vec<GameTeam> = at.filter_map(|p| w.debug_season_team(p)).collect();
        afm_tools::ab::own_league(&mut t, afm_engine::world::division_level(d));
        t
    };
    let fcs = teams(Division::FCS);
    let mut gaps = Vec::new();
    println!("the average FCS team against the average team of a level, points a game (a margin counts to 28)");
    for d in Division::ALL.into_iter().filter(|&d| d != Division::FCS) {
        let other = teams(d);
        if fcs.is_empty() || other.is_empty() {
            continue;
        }
        let level = afm_engine::world::division_level(if d == Division::FBS { d } else { Division::FCS });
        let margins: Vec<f64> = (0..games)
            .into_par_iter()
            .map(|k| {
                let (a, b) = (&fcs[k % fcs.len()], &other[k * 7919 % other.len()]);
                let seed = 0x5EED_0000 + k as u64;
                let (h, v) = if k % 2 == 0 { (a, b) } else { (b, a) };
                let score = quick_game(h, v, level, seed).stats.score;
                let m = f64::from(score[0]) - f64::from(score[1]);
                if k % 2 == 0 { m } else { -m }
            })
            .collect();
        let cut: Vec<f64> = margins.iter().map(|m| m.clamp(-28.0, 28.0)).collect();
        let sd =
            (margins.iter().map(|m| m * m).sum::<f64>() / margins.len() as f64 - mean(&margins).same_powi(2)).sqrt();
        println!(
            "  {:<5} {:+.1} ({:+.1} uncut, ±{:.1}), {} teams, the FCS wins {:.0}%",
            d.name(),
            mean(&cut),
            mean(&margins),
            2.0 * sd / (margins.len() as f64).sqrt(),
            other.len(),
            100.0 * margins.iter().filter(|m| **m > 0.0).count() as f64 / margins.len() as f64
        );
        if d != Division::FBS {
            gaps.push((d, mean(&cut)));
        }
    }
    gaps
}

/// Whether men from smaller schools turn out as good as their grades: each
/// one's hidden overall (which nobody in the draft may read) beside FBS men
/// at his position with his grade, give or take a point, for the men within
/// a round or two of being drafted. Above zero the grade has them too low.
fn small_schools(w: &World, rows: &[GradeRow]) {
    println!("\nsmaller schools' men against FBS men of the same grade: how many, and how much better they are");
    for (name, fcs) in [("FCS", true), ("below", false)] {
        let mut line = format!("{name:<6}");
        let mut all = Vec::new();
        for pos in Position::ALL {
            let here: Vec<&GradeRow> = rows.iter().filter(|r| r.pos == pos).collect();
            let is = |r: &GradeRow, of: &dyn Fn(Division) -> bool| {
                w.people[r.i].college.is_some_and(|c| of(w.programs[c].division))
            };
            let small =
                |d: Division| if fcs { d == Division::FCS } else { !matches!(d, Division::FBS | Division::FCS) };
            let gaps: Vec<f64> = here
                .iter()
                .filter(|r| r.rank <= 700 && is(r, &small))
                .filter_map(|r| {
                    let like: Vec<f64> = here
                        .iter()
                        .filter(|x| is(x, &|d| d == Division::FBS) && (x.grade.grade - r.grade.grade).abs() <= 1.0)
                        .map(|x| x.overall)
                        .collect();
                    (like.len() >= 3).then(|| r.overall - mean(&like))
                })
                .collect();
            line += &format!("  {pos} {} {:+.1}", gaps.len(), if gaps.is_empty() { 0.0 } else { mean(&gaps) });
            all.extend(gaps);
        }
        println!("{line}  all {} {:+.2}", all.len(), if all.is_empty() { 0.0 } else { mean(&all) });
    }
    // The best of them by the hidden overall, and what their grades are made of.
    let mut best: Vec<&GradeRow> = rows
        .iter()
        .filter(|r| {
            let d = w.people[r.i].college.map(|c| w.programs[c].division);
            d.is_some_and(|d| !matches!(d, Division::FBS | Division::FCS))
        })
        .collect();
    best.sort_by(|a, b| b.overall.same_cmp(&a.overall));
    println!("the best men from below the FCS: overall, rank, grade (film, stats, level, playing, age, tests)");
    for r in best.iter().take(14) {
        let p = r.grade.parts;
        println!(
            "  {:<5} {:.1} {:>5} {:.1} ({:+.1} {:+.1} {:+.1} {:+.1} {:+.1} {:+.1}) {}",
            r.pos.to_string(),
            r.overall,
            r.rank,
            r.grade.grade,
            p.film,
            p.stats,
            p.level,
            p.playing,
            p.age,
            p.tests,
            w.people[r.i].college.map_or(String::new(), |c| format!("{:?}", w.programs[c].division)),
        );
    }
}

fn board(w: &World, rows: &[GradeRow], n: usize) {
    let mut v: Vec<&GradeRow> = rows.iter().collect();
    v.sort_by_key(|r| r.rank);
    println!(
        "rank pos    number  grade   film stats level playing awards age  tests  seen unsure shared  (public read) name"
    );
    for r in v.iter().take(n) {
        let p = r.grade.parts;
        println!(
            "{:>4} {:<5} {:>6.1} {:>6.1}  {:>+5.1} {:>+5.1} {:>+5.1} {:>+5.1} {:>+5.1} {:>+5.1} {:>+5.1}  {:.2} {:.2} {:>+5.1}  {:.1} {}, {:?}",
            r.rank,
            r.pos.to_string(),
            r.number,
            r.grade.grade,
            p.film,
            p.stats,
            p.level,
            p.playing,
            p.awards,
            p.age,
            p.tests,
            r.grade.seen,
            r.grade.unsure,
            r.shared,
            r.read.score,
            w.people[r.i].name,
            w.people[r.i].college.map(|c| w.programs[c].real_name.clone()).unwrap_or_default(),
        );
    }
    println!("\npublic board: numbers by rank");
    for k in [1, 5, 10, 20, 32, 64, 100, 160, 257, 400, 700, 1000] {
        if let Some(r) = v.get(k - 1) {
            println!("rank {k:>5}: {:.1}", r.read.score);
        }
    }
    // How far the clubs are from the record they all read, and from each
    // other, by the public's order.
    println!("\npublic rank   clubs' miss of the record   clubs apart on one man   seen   (board numbers)");
    for (lo, hi) in [(1, 32), (33, 100), (101, 257), (258, 600)] {
        let band: Vec<&&GradeRow> = v.iter().filter(|r| (lo..=hi).contains(&r.rank)).collect();
        let miss: Vec<f64> = band.iter().flat_map(|r| r.clubs.iter().flatten().map(|c| c - r.number)).collect();
        let apart: Vec<f64> =
            band.iter().map(|r| spread(&r.clubs.iter().flatten().copied().collect::<Vec<_>>())).collect();
        let seen: Vec<f64> = band.iter().map(|r| r.grade.seen).collect();
        println!(
            "{lo:>4}-{hi:<4}  mean {:+.2} spread {:.2}      {:.2}      {:.2}",
            mean(&miss),
            spread(&miss),
            mean(&apart),
            mean(&seen)
        );
    }
    small_schools(w, rows);
    println!("\nmen by position in the public's first 32, 100 and 257");
    for pos in Position::ALL {
        let c = |n: usize| v.iter().take(n).filter(|r| r.pos == pos).count();
        println!("{:<5} {:>3} {:>3} {:>3}", pos.to_string(), c(32), c(100), c(257));
    }
}

fn hidden(w: &mut World, drafts: u32) {
    w.options.observed_draft = true;
    let one = |w: &mut World| {
        let rows = grade_rows(w);
        w.draft_run = None;
        let (_, nights) = draft_replays(w, &seeds(drafts));
        w.draft_run = None;
        (rows, nights)
    };
    let (rows, nights) = one(w);
    let old: BTreeMap<usize, f64> = rows.iter().map(|r| (r.i, r.overall)).collect();
    let size: Vec<_> = w.people.iter().map(|p| afm_engine::body::body_now(&p.player)).collect();
    let dealt = deal_hidden(w, 853);
    let mut resized = 0;
    for (p, was) in w.people.iter_mut().zip(&size) {
        let now = afm_engine::body::body_now(&p.player);
        resized += usize::from(now.weight != was.weight || now.height != was.height);
        p.player.body.height *= was.height / now.height;
        p.player.body.weight *= was.weight / now.weight;
    }
    println!("{resized} men's visible size had moved with it and was put back");
    let (again, others) = one(w);
    let new: BTreeMap<usize, &GradeRow> = again.iter().map(|r| (r.i, r)).collect();
    let mut most = [0.0f64; 5];
    let mut off = 0;
    for r in &rows {
        let n = new[&r.i];
        off += usize::from(r.off != n.off);
        let far = |a: &[Option<f64>], b: &[Option<f64>]| {
            a.iter()
                .zip(b)
                .map(|x| match x {
                    (Some(a), Some(b)) => (a - b).abs(),
                    (None, None) => 0.0,
                    _ => f64::INFINITY,
                })
                .fold(0.0, f64::max)
        };
        let moved = [
            (r.grade.grade - n.grade.grade).abs(),
            (r.read.score - n.read.score).abs(),
            far(&r.clubs, &n.clubs),
            far(&r.boards, &n.boards),
            (old[&r.i] - n.overall).abs(),
        ];
        for (m, x) in most.iter_mut().zip(moved) {
            *m = m.max(x);
        }
    }
    println!("{dealt} men's hidden numbers dealt out again, {} men in the class", rows.len());
    println!(
        "the most any of these moved: the grade {}, the public board {}, a club's read {}, a club's board {} (the hidden overall {:.1})",
        most[0], most[1], most[2], most[3], most[4]
    );
    println!("men another club would no longer draft at all, or draft again: {off}");
    let key = |d: &[ArmPick]| d.iter().map(|p| (p.pick, p.club, p.i)).collect::<Vec<_>>();
    for (k, (a, b)) in nights.iter().zip(&others).enumerate() {
        let (a, b) = (key(a), key(b));
        let first = a.iter().zip(&b).position(|(x, y)| x != y);
        let same = a.iter().zip(&b).filter(|(x, y)| x == y).count();
        println!(
            "draft {k}: {} picks, {same} the same{}",
            a.len(),
            first.map_or(String::new(), |f| format!(", the first other one is pick {}", a[f].0))
        );
        if let Some(f) = first {
            let say = |p: &ArmPick| format!("club {} took {} ({}): {}", p.club, p.i, p.pos, p.why);
            println!("  before: {}\n  after:  {}", say(&nights[k][f]), say(&others[k][f]));
        }
    }
}

fn receiver(path: &str, w: World, men: usize, drafts: u32) {
    let mut w = w;
    w.options.observed_draft = true;
    let rows = grade_rows(&mut w);
    let mut wr: Vec<&GradeRow> = rows
        .iter()
        .filter(|r| r.pos == Position::WR)
        .filter(|r| w.people[r.i].college.is_some_and(|c| w.programs[c].division == Division::FBS))
        .collect();
    // Among the men in the draft conversation (twice as many as go), the
    // ones closest to its middle in everything one season doesn't touch.
    wr.sort_by(|a, b| b.grade.grade.same_cmp(&a.grade.grade).then(a.i.cmp(&b.i)));
    wr.truncate(64);
    let rest = |r: &GradeRow| r.grade.parts.tests + r.grade.parts.level + r.grade.parts.age;
    let mut all: Vec<f64> = wr.iter().map(|r| rest(r)).collect();
    all.sort_by(f64::same_cmp);
    let Some(&middle) = all.get(all.len() / 2) else { return };
    let off = |r: &GradeRow| (rest(r) - middle).abs() + r.shared.abs();
    wr.sort_by(|a, b| off(a).same_cmp(&off(b)).then(a.i.cmp(&b.i)));
    // His record is clean: the clubs' doctors and the red flags are theirs.
    let record = |r: &GradeRow| (injury_record(&w.people[r.i]), red_flags(&w.people[r.i]));
    if std::env::var("AFM_ANY_MAN").is_err() {
        wr.retain(|r| record(r) == (0.0, 0.0));
    }
    for r in wr.iter().take(men) {
        let (hurt, trouble) = record(r);
        println!("{}: injuries {hurt:.2} on the doctors' scale, red flags {trouble:.2}", w.people[r.i].name);
    }
    let picked: Vec<usize> = wr.iter().take(men).map(|r| r.i).collect();
    println!(
        "{} ordinary receivers of the draft conversation (tests, team and age {middle:+.1} in all, the public's shared miss small)",
        picked.len()
    );
    drop(w);
    for (name, td, award) in [
        ("5 touchdowns", 5, None),
        ("19 touchdowns", 19, None),
        ("50 touchdowns, no award", 50, None),
        ("50 touchdowns and the receiver award", 50, Some("Biletnikoff Award")),
        ("50 touchdowns and the Heisman", 50, Some("Heisman Trophy")),
    ] {
        let mut w = read(path);
        w.options.observed_draft = true;
        for &i in &picked {
            give_receiver(&mut w, i, td, award);
        }
        let rows = grade_rows(&mut w);
        w.draft_run = None;
        let him: Vec<&GradeRow> = rows.iter().filter(|r| picked.contains(&r.i)).collect();
        let grades: Vec<f64> = him.iter().map(|r| r.grade.grade).collect();
        let mut ranks: Vec<usize> = him.iter().map(|r| r.rank).collect();
        ranks.sort_unstable();
        let parts = |f: fn(&afm_engine::world::grade::Parts) -> f64| {
            mean(&him.iter().map(|r| f(&r.grade.parts)).collect::<Vec<_>>())
        };
        let (_, nights) = draft_replays(&mut w, &seeds(drafts));
        let mut at: Vec<u32> = Vec::new();
        for d in &nights {
            for i in &picked {
                at.push(d.iter().find(|p| p.i == *i).map_or(999, |p| p.pick));
            }
        }
        at.sort_unstable();
        let say = |p: u32| if p == 999 { "undrafted".to_string() } else { p.to_string() };
        println!(
            "{name}: grade {:.1}, public rank {:?}; goes {} to {} (middle {}), first round {} of {}",
            mean(&grades),
            ranks,
            say(at[0]),
            say(at[at.len() - 1]),
            say(at[at.len() / 2]),
            at.iter().filter(|&&p| p <= 32).count(),
            at.len()
        );
        println!(
            "    of it film {:+.1}, line {:+.1}, tests {:+.1}, team and level {:+.1}, playing time {:+.1}, age {:+.1}, awards {:+.1}",
            parts(|p| p.film),
            parts(|p| p.stats),
            parts(|p| p.tests),
            parts(|p| p.level),
            parts(|p| p.playing),
            parts(|p| p.age),
            parts(|p| p.awards)
        );
    }
}

/// Real picks from FCS schools by draft, 2012 to 2025 (nflverse's picks, each
/// school at its level that season).
const REAL_FCS: [u32; 14] = [16, 20, 20, 17, 20, 17, 19, 14, 6, 5, 20, 10, 11, 8];

fn history(w: &World) {
    let mut by: BTreeMap<i32, [u32; 3]> = BTreeMap::new();
    for p in &w.programs {
        let k = match p.division {
            Division::FBS => 0,
            Division::FCS => 1,
            _ => 2,
        };
        for &(year, _) in &p.draft_picks {
            by.entry(year).or_default()[k] += 1;
        }
    }
    println!("draft   FBS   FCS  below   real FCS");
    for (y, [fbs, fcs, below]) in by {
        let real = usize::try_from(y - 2012).ok().and_then(|k| REAL_FCS.get(k));
        println!("{y}  {fbs:>5} {fcs:>5} {below:>6}   {}", real.map_or(String::new(), |x| x.to_string()));
    }
}

fn picks(w: &World, nights: &[Vec<ArmPick>]) {
    let n = nights.len() as f64;
    println!(
        "pos     r1  (real)    r2  (real)    r3  (real)    r4  (real)    r5  (real)    r6  (real)    r7  (real)    all  (real)"
    );
    for (pos, real) in REAL {
        let mut line = format!("{:<5}", pos.to_string());
        let mut all = 0.0;
        for (k, x) in real.iter().enumerate() {
            let c = nights.iter().flatten().filter(|p| p.pos == pos && p.round == k as u32 + 1).count() as f64 / n;
            all += c;
            line += &format!(" {c:>5.1} ({x:>4.1}) ");
        }
        let real = match pos {
            Position::K => 2.15,
            Position::P => 1.96,
            Position::LS => 0.45,
            _ => real.iter().sum::<f64>(),
        };
        println!("{line} {all:>5.1} ({real:>4.1})");
    }
    let level = |of: &dyn Fn(Division) -> bool| {
        let men = nights.iter().flatten().filter(|p| w.people[p.i].college.is_some_and(|t| of(w.programs[t].division)));
        men.count() as f64 / n
    };
    println!(
        "\nby level of his school (real 2012-2025): FBS {:.1} (237.6), FCS {:.1} (14.5, 9.7 since 2023), below {:.1} (4.1)",
        level(&|d| d == Division::FBS),
        level(&|d| d == Division::FCS),
        level(&|d| !matches!(d, Division::FBS | Division::FCS))
    );
    // The same number of men a position by the game's own ratings: today's
    // and what he may grow into at 24. Whether the classes or the grade
    // bring the small schools' men.
    let class: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Declared).collect();
    let small = |i: usize| {
        w.people[i].college.map_or(2, |t| match w.programs[t].division {
            Division::FBS => 0,
            Division::FCS => 1,
            _ => 2,
        })
    };
    let mut by_rating = [[0.0f64; 3]; 2];
    println!("FCS men by position: taken a draft, and among as many best men by the hidden overall and at 24");
    for pos in Position::ALL {
        let all = nights.iter().flatten().filter(|p| p.pos == pos).count() as f64 / n;
        let fcs = nights.iter().flatten().filter(|p| p.pos == pos && small(p.i) == 1).count() as f64 / n;
        let mut line = format!("  {pos}: {fcs:.1} of {all:.1}");
        for (k, by) in by_rating.iter_mut().enumerate() {
            let mut v: Vec<(f64, usize)> = class
                .iter()
                .filter(|&&i| w.people[i].player.position == pos)
                .map(|&i| {
                    let x = &w.people[i].player;
                    (if k == 0 { x.overall() } else { afm_engine::debug::at_24(x) }, i)
                })
                .collect();
            v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
            let mut here = [0.0; 3];
            for (_, i) in v.iter().take(all.round() as usize) {
                here[small(*i)] += 1.0;
            }
            line += &format!(", {:.0}", here[1]);
            for (a, b) in by.iter_mut().zip(here) {
                *a += b;
            }
        }
        println!("{line}");
    }
    println!(
        "  all: by the overall FCS {:.0}, below {:.0}; at 24 FCS {:.0}, below {:.0}",
        by_rating[0][1], by_rating[0][2], by_rating[1][1], by_rating[1][2]
    );
    // The men from below the FCS who go, beside the others taken at their
    // position in round 6 or 7: whether the clubs are right about them.
    let mut below: BTreeMap<usize, f64> = BTreeMap::new();
    for p in nights.iter().flatten().filter(|p| small(p.i) == 2) {
        *below.entry(p.i).or_default() += 1.0 / n;
    }
    let mut below: Vec<(usize, f64)> = below.into_iter().collect();
    below.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("men from below the FCS: how often taken, overall (others' at his position in rounds 6 and 7)");
    for &(i, share) in below.iter().take(25) {
        let p = &w.people[i];
        let late: Vec<f64> = nights
            .iter()
            .flatten()
            .filter(|x| x.pos == p.player.position && x.round >= 6 && small(x.i) < 2)
            .map(|x| w.people[x.i].player.overall())
            .collect();
        println!(
            "  {} {} ({}): {share:.2}, {:.1} ({:.1})",
            p.player.position,
            p.name,
            p.college.map_or("no college", |t| w.programs[t].division.name()),
            p.player.overall(),
            mean(&late)
        );
    }
    // How good the men of each round are by the game's own rating, against
    // everybody's at their positions; nobody in the draft may read it.
    let mut line = "\nmean overall of the men taken, by round:".to_string();
    for r in 1..=7u32 {
        let v: Vec<f64> =
            nights.iter().flatten().filter(|p| p.round == r).map(|p| w.people[p.i].player.overall()).collect();
        line += &format!(" {:.1}", mean(&v));
    }
    println!("{line}");
    let public: Vec<f64> = nights
        .iter()
        .map(|d| d.iter().filter(|p| p.round == 1 && p.public.is_some_and(|k| k < 32)).count() as f64)
        .collect();
    println!("of the public's first 32, {:.1} went in the first round", mean(&public));
    let sure: Vec<f64> =
        nights.iter().flatten().filter(|p| p.round == 1).filter_map(|p| p.public).map(|k| k as f64 + 1.0).collect();
    println!("the public's rank of a first-round pick, on average: {:.0}", mean(&sure));
    // The first-rounders nobody outside that club saw coming.
    let mut far: BTreeMap<usize, Vec<&ArmPick>> = BTreeMap::new();
    for p in nights.iter().flatten().filter(|p| p.round == 1 && p.public.is_none_or(|k| k >= 60)) {
        far.entry(p.i).or_default().push(p);
    }
    let all: usize = far.values().map(Vec::len).sum();
    println!("first-rounders the public had 61st or lower: {:.1} a draft", all as f64 / n);
    let mut far: Vec<_> = far.into_iter().collect();
    far.sort_by_key(|(i, p)| (std::cmp::Reverse(p.len()), *i));
    for (i, p) in far.iter().take(12) {
        let picks: Vec<u32> = p.iter().map(|x| x.pick).collect();
        let rank = p[0].public.map_or("not on it".to_string(), |k| (k + 1).to_string());
        println!("  {} ({}), public {rank}, picks {picks:?}: {}", w.people[*i].name, p[0].pos, p[0].why);
    }
}

/// Where the men of the class who won a national award last season went
/// (real first-rounders among them: 91% of Heisman winners, 62% of the
/// others).
fn winners(w: &World, nights: &[Vec<ArmPick>]) {
    let won = |i: usize| w.stats.honors.get(&w.people[i].player.id).map_or(&[][..], |h| &h.awards);
    let class: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Declared).collect();
    let Some(last) = class.iter().flat_map(|&i| won(i)).map(|a| a.0).max() else { return };
    println!("\naward winners of {last} in the class: the pick they went at over the drafts (999 undrafted)");
    for &i in &class {
        let names: Vec<&str> = won(i)
            .iter()
            .filter(|a| a.0 == last && (a.1 == "Heisman Trophy" || a.1.ends_with("Award") || a.1.ends_with("Trophy")))
            .map(|a| a.1)
            .collect();
        if names.is_empty() {
            continue;
        }
        let mut at: Vec<u32> = nights.iter().map(|d| d.iter().find(|p| p.i == i).map_or(999, |p| p.pick)).collect();
        at.sort_unstable();
        println!(
            "{} ({}), {}: {} to {}, middle {}, first round {} of {}",
            w.people[i].name,
            w.people[i].player.position,
            names.join(" and "),
            at[0],
            at[at.len() - 1],
            at[at.len() / 2],
            at.iter().filter(|&&p| p <= 32).count(),
            at.len()
        );
    }
}

/// The nearest list that never falls: a stretch that does is levelled at its
/// middle.
fn climbing(v: &mut [f64]) {
    let mut runs: Vec<(f64, usize)> = Vec::new();
    for &x in v.iter() {
        runs.push((x, 1));
        while let [.., (a, n), (b, m)] = runs[..]
            && a > b
        {
            runs.truncate(runs.len() - 2);
            runs.push(((a * n as f64 + b * m as f64) / (n + m) as f64, n + m));
        }
    }
    let level = runs.into_iter().flat_map(|(x, n)| std::iter::repeat_n(x, n));
    for (v, x) in v.iter_mut().zip(level) {
        *v = x;
    }
}

fn market(w: &mut World, out: &str, turns: u32, sets: u32, drafts: u32) {
    w.options.observed_draft = true;
    let own = w.options.seed;
    let mut prices = draft_prices();
    let one = |w: &mut World, k: u32| {
        w.options.seed = own ^ (k + 1).wrapping_mul(0x9E37_79B1);
        w.draft_run = None;
        let s: Vec<u32> = (0..drafts).map(|d| 7919 + 104_729 * (k * drafts + d)).collect();
        draft_replays(w, &s).1
    };
    // The class's own best men, by the clubs' boards on a few draws.
    let mut filmed = false;
    let mut best = Vec::new();
    for k in 0..sets {
        w.options.seed = own ^ (k + 1).wrapping_mul(0x9E37_79B1);
        w.draft_run = None;
        draft_replays(w, &[]);
        let class = draft_class(w).expect("the class was read");
        filmed = class.filmed;
        best.resize(class.best.len(), Vec::new());
        for (b, c) in best.iter_mut().zip(&class.best) {
            b.resize(c.len(), 0.0);
            for (x, g) in b.iter_mut().zip(c) {
                *x += f64::from(*g) / f64::from(sets);
            }
        }
    }
    let table = |p: &mut Shipped| -> Typical { if filmed { p.film.clone() } else { p.book.clone() } };
    let put = |p: &mut Shipped, t: Typical| if filmed { p.film = t } else { p.book = t };
    let mut t = Typical { best, ..table(&mut prices) };
    let mut kept: Vec<Vec<Vec<f64>>> = Vec::new();
    for turn in 0..=turns {
        if turn == turns {
            // The last turns together, without one turn's luck at one place.
            for (p, y) in t.places.iter_mut().enumerate() {
                for k in 0..y.len() {
                    y[k] = mean(&kept.iter().rev().take(3).map(|v| v[p][k]).collect::<Vec<_>>());
                }
                let raw = y.clone();
                for k in 3..y.len().saturating_sub(2) {
                    y[k] = (raw[k - 2] + 2.0 * raw[k - 1] + 3.0 * raw[k] + 2.0 * raw[k + 1] + raw[k + 2]) / 9.0;
                }
                climbing(y);
            }
        }
        put(&mut prices, t.clone());
        try_prices(Some(prices.clone()));
        let nights: Vec<Vec<ArmPick>> = (0..sets).flat_map(|z| one(w, turn * sets + z)).collect();
        println!("\n== after {turn} turns, {} drafts ==", nights.len());
        picks(w, &nights);
        let mut off = 0.0;
        for (pos, slots) in SLOTS {
            let y = &mut t.places[pos.index()];
            let n = (slots.len() + 3).min(y.len());
            let gap: Vec<f64> = (0..n)
                .map(|k| {
                    let real = slots.get(k).map_or(UNDRAFTED, |&x| x).same_ln();
                    let got: Vec<f64> = nights
                        .iter()
                        .map(|d| {
                            d.iter().filter(|p| p.pos == pos).nth(k).map_or(UNDRAFTED, |p| f64::from(p.pick)).same_ln()
                        })
                        .collect();
                    real - mean(&got)
                })
                .collect();
            off += gap.iter().take(slots.len()).map(|x| x.abs()).sum::<f64>();
            // A specialist who goes late or not at all hardly moves the logs:
            // his places take longer steps.
            let step = if turn < 3 { 0.7 } else { 0.4 } * if slots.len() < 4 { 2.5 } else { 1.0 };
            for (k, y) in y.iter_mut().enumerate() {
                let near: Vec<f64> = (0..5).map(|j| gap[(k.min(n - 1) + j).saturating_sub(2).min(n - 1)]).collect();
                *y += step * mean(&near);
            }
            climbing(y);
        }
        let places: usize = SLOTS.iter().map(|x| x.1.len()).sum();
        println!("the k-th man off by {:.0}% of his pick on average", 100.0 * (off / places as f64).same_exp() - 100.0);
        kept.push(t.places.clone());
    }
    w.options.seed = own;
    write_prices(out, &prices);
}

fn write_prices(out: &str, prices: &Shipped) {
    std::fs::create_dir_all(out).expect("the out folder");
    let write = |name: &str, all: &[Vec<f64>], digits: f64| {
        let rows: Vec<String> = SLOTS
            .iter()
            .map(|(pos, _)| {
                let v: Vec<String> =
                    all[pos.index()].iter().map(|x| format!("{}", (x * digits).round() / digits)).collect();
                format!("  \"{pos}\": [{}]", v.join(", "))
            })
            .collect();
        std::fs::write(Path::new(out).join(name), format!("{{\n{}\n}}\n", rows.join(",\n"))).expect("write");
    };
    write("places.json", &prices.film.places, 1000.0);
    write("typical.json", &prices.film.best, 100.0);
    write("first_places.json", &prices.book.places, 1000.0);
    write("first_typical.json", &prices.book.best, 100.0);
}

fn average(out: &str, folders: &[String]) {
    let all: Vec<Shipped> = folders.iter().map(|f| prices_from(Path::new(f))).collect();
    let mid = |of: &dyn Fn(&Shipped) -> Vec<Vec<f64>>| -> Vec<Vec<f64>> {
        let v: Vec<Vec<Vec<f64>>> = all.iter().map(of).collect();
        (0..v[0].len())
            .map(|p| {
                let long = v.iter().map(|x| x[p].len()).min().unwrap_or(0);
                (0..long).map(|k| mean(&v.iter().map(|x| x[p][k]).collect::<Vec<_>>())).collect()
            })
            .collect()
    };
    let mut one = all[0].clone();
    one.film = Typical { places: mid(&|x| x.film.places.clone()), best: mid(&|x| x.film.best.clone()) };
    one.book = Typical { places: mid(&|x| x.book.places.clone()), best: mid(&|x| x.book.best.clone()) };
    write_prices(out, &one);
}

/// Everybody's ratings, ceilings and place in life folded into one number.
fn everybody(w: &World) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for p in &w.people {
        (p.player.id, format!("{:?}", p.stage), p.college).hash(&mut h);
        for x in p.player.attributes.values().chain(afm_engine::debug::ceilings(&p.player).values()) {
            x.same_bits().hash(&mut h);
        }
    }
    h.finish()
}

fn film(mut w: World, out: &str, on: bool, reload: bool) {
    let t0 = std::time::Instant::now();
    if on && std::env::var("AFM_OPEN").is_ok() {
        afm_engine::debug::open_career(&mut w);
    }
    w.options.observed_draft = on;
    w.options.engine_from = None;
    let high_schools = w.options.hs_engine_years;
    if std::env::var("AFM_NO_HS").is_ok() {
        // Their first engine season a hundred years on.
        w.options.hs_engine_years = Some((-100i32) as u32);
    }
    println!("from {:?}, scale {}, switch {}", w.today, w.options.scale, if on { "on" } else { "off" });
    let year = w.today.year();
    let mut stops = vec![
        (Date::ymd(year, 9, 1), false),
        (Date::ymd(year, 10, 15), true),
        (Date::ymd(year, 12, 1), false),
        (Date::ymd(year + 1, 1, 2), false),
        (Date::ymd(year + 1, 2, 10), true),
    ];
    let again = |w: World, when: &str| -> World {
        if !reload {
            return w;
        }
        let temp = format!("{out}.temp");
        let (people, store) = (everybody(&w), draft_store(&w).clone());
        afm_engine::save::write_world(&w, Path::new(&temp), "A stop", "grade_check", None).expect("write");
        drop(w);
        let w = read(&temp);
        std::fs::remove_file(&temp).expect("remove the stop");
        assert_eq!(people, everybody(&w), "the people come back the same");
        assert!(store == *draft_store(&w), "the draft's film comes back the same");
        println!("saved and loaded {when} on {:?}: the film, the test days and the prices came back the same", w.today);
        w
    };
    let mut morning = false;
    let mut half = false;
    loop {
        if let Some(k) = stops.iter().position(|s| w.today >= s.0) {
            let (_, save) = stops.remove(k);
            println!("{:?}: everybody {:016x} ({:.0} s)", w.today, everybody(&w), t0.elapsed().as_secs_f64());
            if let Some(share) = draft_film_share(&w) {
                println!("  {:.1}% of the season's dropbacks are on film", 100.0 * share);
            }
            if save {
                w = again(w, "along the way");
            }
        }
        if !morning && w.year == year + 1 && w.today == w.dates.draft[0].date {
            morning = true;
            println!(
                "draft morning {:?}: everybody {:016x} ({:.0} s)",
                w.today,
                everybody(&w),
                t0.elapsed().as_secs_f64()
            );
            let held = std::mem::replace(&mut w.options.hs_engine_years, high_schools);
            afm_engine::save::write_world(&w, Path::new(out), "Draft morning", "grade_check", None).expect("write");
            w.options.hs_engine_years = held;
        }
        if morning && !half && w.draft_run.as_ref().is_some_and(|r| r.next > 1) {
            half = true;
            w = again(w, "during the draft");
        }
        if morning && w.today >= w.dates.draft[2].date.add(10) {
            break;
        }
        w.advance_day();
    }
    println!(
        "ten days after the draft {:?}: everybody {:016x} ({:.0} s)",
        w.today,
        everybody(&w),
        t0.elapsed().as_secs_f64()
    );
    let w = again(w, "after the draft");
    let signed = w
        .people
        .iter()
        .filter(|p| p.pro.as_ref().is_some_and(|c| c.contract.as_ref().is_some_and(|k| k.signed == w.year)))
        .count();
    println!("{signed} men signed this year");
}

/// A college man outside the public's class counts this much beside one in
/// it: the files are for the draft.
const OUTSIDE: f64 = 0.2;
/// The most facts one line reads, the men (counted by weight) it takes for
/// each, and the least a fact must add of what the line has to explain.
const LINE_FACTS: usize = 8;
const MEN_A_FACT: f64 = 25.0;
const LEAST_ADD: f64 = 0.004;

/// Learns the lines of `world::grade::skills` (the file's head).
fn skills(out: &str, mornings: &[String]) {
    use afm_engine::attributes::Attr;
    use afm_engine::debug::{SkillRow, skill_facts, skill_rows};
    use afm_engine::world::grade::skills::{LATER, Line, Lines, NOW, Sets};
    use rayon::prelude::*;
    let mut rows: Vec<SkillRow> = Vec::new();
    for m in mornings {
        let mut w = read(m);
        w.options.observed_draft = true;
        assert!(w.open_development(), "{m} is no Open development career: make it with AFM_OPEN=1");
        let r = skill_rows(&mut w);
        eprintln!("{m}: {} rows", r.len());
        rows.extend(r);
    }
    let mut sets: Sets = std::fs::read_to_string(out)
        .ok()
        .map(|s| serde_json::from_str(&s).expect("the lines so far"))
        .unwrap_or_default();
    let facts = skill_facts();
    let names: Vec<String> = Attr::ALL.iter().map(|a| format!("{a:?}")).chain([NOW.into(), LATER.into()]).collect();
    let mut groups: BTreeMap<(&str, usize), Vec<&SkillRow>> = BTreeMap::new();
    for r in &rows {
        groups.entry((r.set, r.pos.index())).or_default().push(r);
    }
    println!(
        "set, position: men in the class and outside; the overall's spread in the class and how far a record misses it; the same in his prime; the middle miss of the ratings"
    );
    let learned: Vec<_> = groups
        .par_iter()
        .map(|(&(set, _), men)| {
            let lines: Vec<Line> = (0..names.len()).into_par_iter().map(|t| line(men, t, &facts)).collect();
            (set, men, lines)
        })
        .collect();
    for (set, men, lines) in learned {
        let class: Vec<&&SkillRow> = men.iter().filter(|r| r.class).collect();
        let of = |t: usize| spread(&class.iter().map(|r| r.truth[t]).collect::<Vec<_>>());
        let n = names.len();
        let mut miss: Vec<f64> = lines[..n - 2].iter().map(|l| l.miss).collect();
        miss.sort_by(f64::same_cmp);
        println!(
            "{set:<13} {:<4} {:>5} {:>6}   now {:.1} missed by {:.1}   prime {:.1} missed by {:.1}   ratings {:.1}",
            format!("{:?}", men[0].pos),
            class.len(),
            men.len() - class.len(),
            of(n - 2),
            lines[n - 2].miss,
            of(n - 1),
            lines[n - 1].miss,
            miss[miss.len() / 2],
        );
        let all: Lines = names.iter().cloned().zip(lines).collect();
        sets.entry(set.to_string()).or_default().insert(format!("{:?}", men[0].pos), all);
    }
    std::fs::write(out, serde_json::to_string(&sets).expect("lines as text") + "\n").expect("write the lines");
}

/// One line: facts join one at a time, the one that explains most first,
/// weighed anew together each time.
fn line(men: &[&afm_engine::debug::SkillRow], t: usize, names: &[&str]) -> afm_engine::world::grade::skills::Line {
    let n = names.len();
    let weight = |r: &afm_engine::debug::SkillRow| if r.class { 1.0 } else { OUTSIDE };
    let all: f64 = men.iter().map(|r| weight(r)).sum();
    let start = men.iter().map(|r| weight(r) * r.truth[t]).sum::<f64>() / all;
    let typical: Vec<f64> = (0..n)
        .map(|k| {
            let (x, m) = men
                .iter()
                .filter_map(|r| Some((r.facts[k]?, weight(r))))
                .fold((0.0, 0.0), |a, (x, m)| (a.0 + m * x, a.1 + m));
            x / f64::max(m, 1e-9)
        })
        .collect();
    // The sums of products of every fact and the rating (the last place),
    // each about its typical; what nobody measured is the typical man's.
    let mut a = vec![vec![0.0f64; n + 1]; n + 1];
    let mut x = vec![0.0; n + 1];
    for r in men {
        for k in 0..n {
            x[k] = r.facts[k].map_or(0.0, |v| v - typical[k]);
        }
        x[n] = r.truth[t] - start;
        for i in 0..=n {
            let m = weight(r) * x[i];
            for j in 0..=n {
                a[i][j] += m * x[j];
            }
        }
    }
    let own: Vec<f64> = (0..n).map(|k| a[k][k]).collect();
    let whole = a[n][n].max(1e-9);
    let mut on: Vec<usize> = Vec::new();
    while on.len() < LINE_FACTS.min((all / MEN_A_FACT) as usize) {
        // A fact the others nearly say already is left out.
        let best = (0..n)
            .filter(|k| !on.contains(k) && own[*k] > 1e-6 * all && a[*k][*k] > 0.1 * own[*k])
            .map(|k| (k, a[k][n] * a[k][n] / a[k][k]))
            .max_by(|x, y| x.1.same_cmp(&y.1).then(y.0.cmp(&x.0)));
        let Some((k, _)) = best.filter(|b| b.1 >= LEAST_ADD * whole) else { break };
        // The sweep that takes fact `k` into the line.
        let d = a[k][k];
        for i in 0..=n {
            if i == k {
                continue;
            }
            let b = a[i][k] / d;
            for j in 0..=n {
                if j != k {
                    let by = a[k][j];
                    a[i][j] -= b * by;
                }
            }
            a[i][k] = -b;
        }
        for (j, x) in a[k].iter_mut().enumerate() {
            if j != k {
                *x /= d;
            }
        }
        a[k][k] = 1.0 / d;
        on.push(k);
    }
    let free = f64::max(all - on.len() as f64 - 1.0, 1.0);
    let short = |x: f64| format!("{x:.3e}").parse::<f64>().expect("a number");
    afm_engine::world::grade::skills::Line {
        start: short(start),
        miss: short((a[n][n].max(0.0) / free).sqrt()),
        on: on.iter().map(|&k| (names[k].to_string(), short(a[k][n]), short(typical[k]))).collect(),
    }
}
