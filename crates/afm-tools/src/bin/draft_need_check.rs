//! Logic lane L4's draft measure (`docs/design/staff-urgency.md`, "NFL front
//! offices"): each club's draft reads its coaches' calls ("sign or draft a
//! man over him") as real clubs' needs do, without bending the draft away
//! from real ones. One small world on the stand-in, played on to each draft
//! morning, where that morning's draft is made twice on the same boards from
//! the same morning: once with every club hearing its coaches and once with
//! none, as clubs drafted before (`afm_engine::debug::draft_ab`). The
//! world's own clock then makes the draft as it stands, the calls heard.
//!
//! Prints the jobs the coaches wanted filled; the picks that changed; the
//! picks that filled a job the coaches wanted filled, by round; the starters'
//! jobs the draft answered; the positions by round against the real drafts
//! of 2000-2025; how far clubs went past the public order; a club's second
//! man at one position in rounds 1-3; examples; and that the world's own
//! draft is the one with the calls heard.
//! With `demand` it compares the boards' scale instead (2026-12-22): the
//! same morning's draft on the places clubs have to fill (`league::demand`)
//! against each position lined up on its own entrants, as boards read before,
//! with the class's own mix, each position's share of the openings and the
//! real drafts (`draft_demand.json`).
//! Usage: draft_need_check [scale] [history_years] [seed] [drafts]
//! (defaults 0.25, 1, 557, 6), or
//! draft_need_check demand <world file> [drafts] (a full-size world, games on
//! the stand-in; the Draft check workflow runs it on a published world), or
//! draft_need_check demand new [drafts] [scale] [history_years] [seed]
//! (defaults 6, 0.25, 1, 709: a small world built first)

use afm_engine::same::Same;
use std::collections::{BTreeMap, HashMap};

use afm_engine::debug::{ArmPick, DraftAb, draft_ab};
use afm_engine::positions::{POSITION_COUNT, Position};
use afm_engine::world::{World, WorldOptions};

/// The real drafts' positions by round, 2000-2025.
const REAL: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/real-world/draft_positions_2000_2025.csv"));

/// Round 1, rounds 2-3 and rounds 4-7.
const BANDS: [&str; 3] = ["round 1", "rounds 2-3", "rounds 4-7"];

fn band(round: u32) -> usize {
    match round {
        1 => 0,
        2 | 3 => 1,
        _ => 2,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("demand") {
        let file = args.get(2).map_or("new", String::as_str);
        let num = |k: usize, d: f64| args.get(k).and_then(|s| s.parse().ok()).unwrap_or(d);
        let w = if file == "new" {
            World::new(WorldOptions {
                seed: num(6, 709.0) as u32,
                scale: num(4, 0.25),
                history_years: num(5, 1.0) as u32,
                engine_from: Some(2100),
                ..Default::default()
            })
        } else {
            afm_engine::save::read_world(std::path::Path::new(file)).expect("read the world")
        };
        return demand(file, w, num(3, if file == "new" { 6.0 } else { 4.0 }) as usize);
    }
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.25);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(557);
    let drafts: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(6);
    let t0 = std::time::Instant::now();
    let mut w =
        World::new(WorldOptions { seed, scale, history_years: years, engine_from: Some(2100), ..Default::default() });
    println!(
        "world: scale {scale}, {years} years of history, seed {seed}, built in {:.0} s",
        t0.elapsed().as_secs_f64()
    );
    let mut all: Vec<(i32, DraftAb)> = Vec::new();
    // The world's own draft against the one made with the calls heard: the
    // same man to the same club, of the picks.
    let (mut same, mut made) = (0usize, 0usize);
    let mut waiting: Option<usize> = None;
    for _ in 0..(drafts + 1) * 400 {
        if all.len() < drafts && waiting.is_none() && w.draft_run.is_none() && w.today == w.dates.draft[0].date {
            let t = std::time::Instant::now();
            let ab = draft_ab(&mut w);
            let year = w.draft_run.as_ref().map_or(w.year, |r| r.year);
            println!(
                "{year} draft: {} picks, {} jobs called, made twice in {:.1} s ({:.0} s in)",
                ab.on.len(),
                ab.calls.len(),
                t.elapsed().as_secs_f64(),
                t0.elapsed().as_secs_f64()
            );
            all.push((year, ab));
            waiting = Some(all.len() - 1);
        }
        w.advance_day();
        if let Some(k) = waiting
            && w.draft_run.is_none()
            && w.today > w.dates.draft[2].date
        {
            let (year, ab) = &all[k];
            let took: HashMap<usize, usize> = w
                .people
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let (y, _, _, t) = p.pro.as_ref()?.draft?;
                    (y == *year).then_some((i, t))
                })
                .collect();
            same += ab.on.iter().filter(|x| took.get(&x.i) == Some(&x.club)).count();
            made += ab.on.len();
            waiting = None;
            if all.len() >= drafts {
                break;
            }
        }
    }
    if all.is_empty() {
        println!("no draft reached");
        return;
    }
    calls(&w, &all);
    changed(&all);
    filled(&all);
    answered(&all);
    positions(&all);
    reach(&all);
    doubles(&all);
    examples(&w, &all);
    println!("\n## The world's own draft");
    println!("{same} of {made} picks the same man to the same club as the draft with the calls heard");
    println!("\ndone in {:.0} s", t0.elapsed().as_secs_f64());
}

/// The jobs each club's coaches wanted filled on draft morning: starters'
/// jobs and places in the two-deep, by position, with the share of clubs
/// calling one.
fn calls(w: &World, all: &[(i32, DraftAb)]) {
    println!("\n## The jobs the coaches wanted filled, draft mornings");
    let n = all.len() as f64;
    let clubs = w.nfl.len().max(1) as f64;
    let (mut s, mut d) = ([0usize; POSITION_COUNT], [0usize; POSITION_COUNT]);
    let mut per: Vec<usize> = Vec::new();
    for (_, ab) in all {
        let mut by: HashMap<usize, usize> = HashMap::new();
        for c in &ab.calls {
            if c.starter {
                s[c.pos.index()] += 1;
            } else {
                d[c.pos.index()] += 1;
            }
            *by.entry(c.club).or_default() += 1;
        }
        per.extend((0..w.nfl.len()).map(|t| by.get(&t).copied().unwrap_or(0)));
    }
    per.sort_unstable();
    let total: usize = per.iter().sum();
    println!(
        "a club a draft: {:.1} jobs (median {}, most {}), {:.1} of them starters'",
        total as f64 / per.len().max(1) as f64,
        per[per.len() / 2],
        per.last().copied().unwrap_or(0),
        s.iter().sum::<usize>() as f64 / n / clubs
    );
    println!("pos    starters' jobs a draft  two-deep a draft   (all clubs)");
    for p in Position::ALL {
        let k = p.index();
        if s[k] + d[k] == 0 {
            continue;
        }
        println!("{:<5}  {:>22.1}  {:>16.1}", p.name(), s[k] as f64 / n, d[k] as f64 / n);
    }
}

/// The picks that went another way when the clubs heard their coaches.
fn changed(all: &[(i32, DraftAb)]) {
    println!("\n## Picks that changed with the calls heard");
    let mut by = [(0usize, 0usize, 0usize); 3];
    for (_, ab) in all {
        for (a, b) in ab.on.iter().zip(&ab.off) {
            let x = &mut by[band(a.round)];
            x.0 += 1;
            x.1 += usize::from(a.i != b.i);
            x.2 += usize::from(a.i != b.i && a.pos != b.pos);
        }
    }
    println!("band         picks  another man  another position");
    for (k, x) in by.iter().enumerate() {
        println!("{:<11}  {:>5}  {:>10.0}%  {:>15.0}%", BANDS[k], x.0, pct(x.1, x.0), pct(x.2, x.0));
    }
}

/// The picks that filled a job the club's coaches wanted filled, by round,
/// with the calls heard and with none (the same calls, unheard).
fn filled(all: &[(i32, DraftAb)]) {
    println!("\n## Picks at a job the coaches wanted filled");
    println!("band         heard: starter  two-deep   none heard: starter  two-deep");
    for (k, name) in BANDS.iter().enumerate() {
        let on: Vec<&ArmPick> = all.iter().flat_map(|x| &x.1.on).filter(|p| band(p.round) == k).collect();
        let off: Vec<&ArmPick> = all.iter().flat_map(|x| &x.1.off).filter(|p| band(p.round) == k).collect();
        let share = |v: &[&ArmPick], open: u8| pct(v.iter().filter(|p| p.open == open).count(), v.len());
        println!(
            "{name:<11}  {:>13.0}%  {:>8.0}%   {:>17.0}%  {:>8.0}%",
            share(&on, 2),
            share(&on, 1),
            share(&off, 2),
            share(&off, 1)
        );
    }
}

/// The starters' jobs the coaches wanted filled that the club drafted a man
/// at, by the round of its first man there.
fn answered(all: &[(i32, DraftAb)]) {
    println!("\n## Starters' jobs the draft answered");
    let mut rows = Vec::new();
    for (name, on) in [("heard", true), ("none heard", false)] {
        let (mut jobs, mut got) = (0usize, [0usize; 3]);
        for (_, ab) in all {
            let picks = if on { &ab.on } else { &ab.off };
            let mut open: BTreeMap<(usize, usize), usize> = BTreeMap::new();
            for c in ab.calls.iter().filter(|c| c.starter) {
                *open.entry((c.club, c.pos.index())).or_default() += 1;
                jobs += 1;
            }
            for p in picks {
                if let Some(n) = open.get_mut(&(p.club, p.pos.index()))
                    && *n > 0
                {
                    *n -= 1;
                    got[band(p.round)] += 1;
                }
            }
        }
        rows.push((name, jobs, got));
    }
    println!("             jobs  round 1  rounds 2-3  rounds 4-7  not drafted");
    for (name, jobs, got) in rows {
        let left = jobs - got.iter().sum::<usize>();
        println!(
            "{name:<11}  {jobs:>5}  {:>6.0}%  {:>9.0}%  {:>9.0}%  {:>10.0}%",
            pct(got[0], jobs),
            pct(got[1], jobs),
            pct(got[2], jobs),
            pct(left, jobs)
        );
    }
}

/// The positions by round, heard and none heard, against the real drafts.
fn positions(all: &[(i32, DraftAb)]) {
    println!("\n## Positions by round against the real drafts of 2000-2025 (% of picks)");
    let real = real_bands();
    for (k, name) in BANDS.iter().enumerate() {
        let count = |on: bool| {
            let mut c = [0usize; POSITION_COUNT];
            let mut n = 0;
            for (_, ab) in all {
                for p in if on { &ab.on } else { &ab.off } {
                    if band(p.round) == k {
                        c[p.pos.index()] += 1;
                        n += 1;
                    }
                }
            }
            (c, n)
        };
        let (on, n) = count(true);
        let (off, _) = count(false);
        println!("{name} ({n} picks)");
        println!("  pos   heard  none heard  real");
        for p in Position::ALL {
            let i = p.index();
            let r = real[k].get(p.name()).copied().unwrap_or(0.0);
            if on[i] + off[i] == 0 && r == 0.0 {
                continue;
            }
            println!("  {:<4}  {:>5.1}  {:>10.1}  {:>4.1}", p.name(), pct(on[i], n), pct(off[i], n), r);
        }
    }
}

/// A world played on, each draft morning's draft made on the old
/// scale and the new.
fn demand(file: &str, mut w: World, drafts: usize) {
    let t0 = std::time::Instant::now();
    w.options.engine_from = Some(2100);
    println!("{file}: {}", w.today);
    let real = afm_tools::stats::real_draft_shares();
    let share = |v: &[usize; POSITION_COUNT]| {
        let n = v.iter().sum::<usize>().max(1) as f64;
        v.map(|x| 100.0 * x as f64 / n)
    };
    let mut total = [[[0usize; POSITION_COUNT]; 3]; 2];
    let (mut class, mut open) = ([0usize; POSITION_COUNT], [0.0f64; POSITION_COUNT]);
    let mut years: Vec<[[f64; POSITION_COUNT]; 2]> = Vec::new();
    while years.len() < drafts {
        if w.draft_run.is_none() && w.today == w.dates.draft[0].date {
            let need = afm_engine::league::demand(&w.nfl);
            let arms = afm_engine::debug::draft_scales(&mut w);
            for &(i, _) in &w.draft_run.as_ref().expect("the draft is set up").pool {
                class[w.people[i].player.position.index()] += 1;
            }
            let mut year = [[0usize; POSITION_COUNT]; 2];
            for (a, picks) in arms.iter().enumerate() {
                for p in picks {
                    total[a][band(p.round)][p.pos.index()] += 1;
                    year[a][p.pos.index()] += 1;
                }
            }
            for (o, n) in open.iter_mut().zip(need) {
                *o += 100.0 * n / drafts as f64;
            }
            println!("{}: {} picks ({:.0} s in)", w.today, arms[1].len(), t0.elapsed().as_secs_f64());
            for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
                let k = pos.index();
                println!(
                    "  {:<4} old {:>3}  new {:>3}  openings {:>4.1}%",
                    pos.name(),
                    year[0][k],
                    year[1][k],
                    100.0 * need[k]
                );
            }
            years.push(year.map(|y| share(&y)));
            w.advance_day();
        }
        w.advance_day();
    }
    println!("\n## All {} drafts (% of picks)", years.len());
    println!("pos   class  openings |  old   new  real | old by round (1, 2-3, 4-7)  new by round");
    let class = share(&class);
    let sum = |a: usize| {
        let mut v = [0usize; POSITION_COUNT];
        total[a].iter().for_each(|b| v.iter_mut().zip(b).for_each(|(x, y)| *x += y));
        share(&v)
    };
    let (old, new) = (sum(0), sum(1));
    let mut gap = [0.0; 2];
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        let (k, r) = (pos.index(), 100.0 * real[pos.index()]);
        gap[0] += (old[k] - r).abs();
        gap[1] += (new[k] - r).abs();
        let rounds = |a: usize| total[a].map(|b| format!("{:>5.1}", share(&b)[k])).join(" ");
        println!(
            "{:<4}  {:>5.1}  {:>8.1} | {:>4.1}  {:>4.1}  {:>4.1} | {}          {}",
            pos.name(),
            class[k],
            open[k],
            old[k],
            new[k],
            r,
            rounds(0),
            rounds(1)
        );
    }
    println!(
        "summed gap to real: old {:.1} points, new {:.1}; done in {:.0} s",
        gap[0],
        gap[1],
        t0.elapsed().as_secs_f64()
    );
}

/// How far each pick went past the public order: the man's place on it
/// against the pick, in the world's own picks.
fn reach(all: &[(i32, DraftAb)]) {
    println!("\n## Past the public order (his place on it minus the pick; + went early)");
    println!("band         heard: mean  median  10+ early   none heard: mean  median  10+ early");
    for (k, name) in BANDS.iter().enumerate() {
        let read = |on: bool| {
            let mut v: Vec<f64> = all
                .iter()
                .flat_map(|x| if on { &x.1.on } else { &x.1.off })
                .filter(|p| band(p.round) == k)
                .map(|p| p.public.map_or(500.0, |r| (r + 1) as f64) - p.pick as f64)
                .collect();
            v.sort_by(f64::same_cmp);
            let mean = v.iter().sum::<f64>() / v.len().max(1) as f64;
            let med = v.get(v.len() / 2).copied().unwrap_or(0.0);
            let far = pct(v.iter().filter(|&&x| x >= 10.0).count(), v.len());
            (mean, med, far)
        };
        let (a, b) = (read(true), read(false));
        println!("{name:<11}  {:>11.1}  {:>6.0}  {:>8.0}%   {:>16.1}  {:>6.0}  {:>8.0}%", a.0, a.1, a.2, b.0, b.1, b.2);
    }
}

/// A club's second man at one position in rounds 1-3 of one draft.
fn doubles(all: &[(i32, DraftAb)]) {
    println!("\n## A club's second man at one position in rounds 1-3");
    for (name, on) in [("heard", true), ("none heard", false)] {
        let (mut twice, mut picks) = (0usize, 0usize);
        for (_, ab) in all {
            let mut seen: HashMap<(usize, usize), usize> = HashMap::new();
            for p in (if on { &ab.on } else { &ab.off }).iter().filter(|p| p.round <= 3) {
                picks += 1;
                let n = seen.entry((p.club, p.pos.index())).or_default();
                twice += usize::from(*n > 0);
                *n += 1;
            }
        }
        println!("{name:<11} {twice} of {picks} picks ({:.1}%)", pct(twice, picks));
    }
}

/// The first picks whose club drafted for its coaches' call, beside the
/// man it took with none heard.
fn examples(w: &World, all: &[(i32, DraftAb)]) {
    println!("\n## Examples: picks made for the coaches' call");
    let mut n = 0;
    for (year, ab) in all {
        for (a, b) in ab.on.iter().zip(&ab.off) {
            if a.i == b.i || !a.why.starts_with("their coaches wanted") {
                continue;
            }
            let club = &w.nfl[a.club].name;
            println!(
                "{year} pick {} (round {}), the {club}: {} ({}, public {}): {}\n    with none heard: {} ({}, public {})",
                a.pick,
                a.round,
                w.people[a.i].name,
                a.pos.name(),
                place(a.public),
                a.why,
                w.people[b.i].name,
                b.pos.name(),
                place(b.public),
            );
            n += 1;
            if n >= 12 {
                return;
            }
        }
    }
}

fn place(r: Option<usize>) -> String {
    r.map_or("unranked".into(), |r| format!("{}", r + 1))
}

fn pct(a: usize, b: usize) -> f64 {
    if b == 0 { 0.0 } else { 100.0 * a as f64 / b as f64 }
}

/// The real positions' shares for round 1, rounds 2-3 (their picks added)
/// and rounds 4-7.
fn real_bands() -> [HashMap<String, f64>; 3] {
    let mut lines = REAL.lines();
    let head: Vec<&str> = lines.next().unwrap_or("").split(',').collect();
    let mut rows: HashMap<&str, (f64, Vec<f64>)> = HashMap::new();
    for l in lines {
        let f: Vec<&str> = l.split(',').collect();
        let picks: f64 = f.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        rows.insert(f[0], (picks, f.iter().skip(3).map(|s| s.parse().unwrap_or(0.0)).collect()));
    }
    let names: Vec<String> = head.iter().skip(3).map(|h| h.trim_start_matches("pct_").to_string()).collect();
    let mix = |parts: &[&str]| -> HashMap<String, f64> {
        let total: f64 = parts.iter().filter_map(|b| rows.get(b)).map(|r| r.0).sum();
        names
            .iter()
            .enumerate()
            .map(|(k, n)| {
                let v: f64 =
                    parts.iter().filter_map(|b| rows.get(b)).map(|r| r.0 * r.1.get(k).copied().unwrap_or(0.0)).sum();
                (n.clone(), v / total.max(1.0))
            })
            .collect()
    };
    [mix(&["round_1"]), mix(&["round_2", "round_3"]), mix(&["rounds_4_7"])]
}
