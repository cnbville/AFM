//! What trouble in college costs a man in the draft, and how many men have
//! it on their record (thread "Make college suspensions cost realistic
//! picks", 2026-12-28).
//!
//! `flag_check count <world>`: the college men's records by kind: how many
//! have been in trouble, sat games or were sent off, for everyone in the FBS
//! and for the men at the top of the coming draft's public reads.
//! `flag_check cost <draft morning world> [drafts]`: men with clean records
//! at every stretch of the board are given one kind of trouble at a time and
//! that morning's draft is made again and again (`drafts` calls of the
//! night, 6), beside the same drafts with them clean: where they go, how many
//! picks later, how many more go undrafted. A morning is written by
//! `observed_check morning` (`AFM_OPEN=1` for an Open development career).
//! `flag_check rows <draft morning world>`: every man with trouble among the
//! first 400 on the public's board, with his record's lines.
use afm_engine::debug::{ArmPick, draft_replays, plant_trouble};
use afm_engine::player::DevelopmentEvent as Ev;
use afm_engine::same::Same;
use afm_engine::world::data::Division;
use afm_engine::world::{Person, Stage, World};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

/// Trouble as it is planted: its name here, what happened, games, sent off,
/// seasons ago.
type Trouble = (&'static str, &'static [(&'static str, u8, bool, usize)]);
const TROUBLES: [Trouble; 9] = [
    ("an arrest, no games", &[("an arrest", 0, false, 0)]),
    ("team rules, 1 game", &[("a team rules violation", 1, false, 0)]),
    ("a DUI, 1 game", &[("a DUI", 1, false, 0)]),
    ("the same three seasons ago", &[("a DUI", 1, false, 2)]),
    ("a fight, 2 games", &[("an arrest after a fight", 2, false, 0)]),
    ("a failed test, 4 games", &[("a failed drug test", 4, false, 0)]),
    ("a benefits case, 4 games", &[("an NCAA benefits case", 4, false, 0)]),
    ("a DUI and a fight", &[("a DUI", 1, false, 1), ("an arrest after a fight", 2, false, 0)]),
    ("sent off for theft", &[("a theft case", 0, true, 1)]),
];
/// The stretches of the public's board the men are taken from, by rank.
const PARTS: [(usize, usize); 6] = [(1, 16), (17, 40), (41, 80), (81, 130), (131, 190), (191, 257)];
/// Of the clean men one in this many has the trouble in any one draft.
const APART: usize = 6;
/// Where an undrafted man counts as going.
const UNDRAFTED: f64 = 300.0;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = Instant::now();
    let mut w = afm_engine::save::open_world(Path::new(&a[2])).expect("read the world");
    eprintln!("read in {:.0} s, {:?}, open {}", t.elapsed().as_secs_f64(), w.today, w.open_development());
    match a[1].as_str() {
        "count" => count(&w),
        "rows" => rows(&w),
        "cost" => cost(&mut w, a.get(3).and_then(|x| x.parse().ok()).unwrap_or(6), t),
        x => panic!("no {x}"),
    }
}

fn has(p: &Person, e: Ev) -> bool {
    p.player.history.iter().any(|h| h.level.is_college() && h.events.has(e))
}

/// His record's lines, from college on.
fn lines(p: &Person) -> Vec<&str> {
    let first = p.player.history.iter().find(|h| h.level.is_college()).map_or(99, |h| h.age);
    let age = |n: &str| {
        let at = n.find(" at ")? + 4;
        n[at..].split(|c: char| !c.is_ascii_digit()).next()?.parse::<u32>().ok()
    };
    p.notes
        .iter()
        .map(String::as_str)
        .filter(|n| {
            (n.starts_with("Off-field trouble")
                || n.starts_with("Suspended")
                || n.starts_with("Dismissed")
                || n.starts_with("Ruled ineligible"))
                && age(n).is_none_or(|a| a >= first)
        })
        .collect()
}

/// The public's board, best first.
fn public(w: &World) -> Vec<usize> {
    let mut v: Vec<(usize, f64)> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::Declared || w.people[i].stage == Stage::College)
        .filter_map(|i| w.people[i].cal.draft_read.map(|r| (i, r.score)))
        .collect();
    v.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    if v.iter().any(|&(i, _)| w.people[i].stage == Stage::Declared) {
        v.retain(|&(i, _)| w.people[i].stage == Stage::Declared);
    }
    v.into_iter().map(|x| x.0).collect()
}

fn count(w: &World) {
    let fbs = |p: &Person| p.college.is_some_and(|c| w.programs[c].division == Division::FBS);
    let all: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::College && fbs(&w.people[i])).collect();
    let top = public(w);
    let groups: [(&str, Vec<usize>); 5] = [
        ("FBS, everyone", all.clone()),
        ("FBS, third season on", all.into_iter().filter(|&i| seasons(&w.people[i]) >= 3).collect()),
        ("public's first 100", top.iter().copied().take(100).collect()),
        ("public's first 257", top.iter().copied().take(257).collect()),
        ("public's next 257", top.iter().copied().skip(257).take(257).collect()),
    ];
    for (name, men) in groups {
        let n = men.len().max(1) as f64;
        let pct = |f: &dyn Fn(&Person) -> bool| 100.0 * men.iter().filter(|&&i| f(&w.people[i])).count() as f64 / n;
        println!(
            "{name} ({}): in trouble {:.1}%, a suspension on his row {:.1}%, sent off {:.1}%, either twice or more {:.1}%, NCAA or grades {:.1}%",
            men.len(),
            pct(&|p| !lines(p).is_empty()),
            pct(&|p| has(p, Ev::Suspended)),
            pct(&|p| has(p, Ev::Dismissed)),
            pct(&|p| p
                .player
                .history
                .iter()
                .filter(|h| h.level.is_college() && (h.events.has(Ev::Suspended) || h.events.has(Ev::Dismissed)))
                .count()
                > 1),
            pct(&|p| lines(p).iter().any(|n| n.starts_with("Ruled"))),
        );
        let mut by: BTreeMap<String, u32> = BTreeMap::new();
        for &i in &men {
            for l in lines(&w.people[i]) {
                let l: String = l.trim_end_matches('.').chars().collect();
                let words: Vec<&str> = l.split(' ').collect();
                let k = words.iter().position(|x| *x == "at").unwrap_or(0);
                let mut out = words.clone();
                if k > 0 && k + 1 < out.len() {
                    out.drain(k..k + 2);
                }
                let mut s = out.join(" ");
                if s.starts_with("Suspended for the season") {
                    s = "Suspended for the season".into();
                } else if s.starts_with("Dismissed for") {
                    s = "Dismissed (yearly roll)".into();
                }
                *by.entry(s).or_default() += 1;
            }
        }
        let mut by: Vec<_> = by.into_iter().collect();
        by.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        for (k, c) in by.iter().take(24) {
            println!("    {:5.2}%  {k}", 100.0 * *c as f64 / n);
        }
    }
}

fn seasons(p: &Person) -> usize {
    p.player.history.iter().filter(|h| h.level.is_college()).count()
}

fn rows(w: &World) {
    for (k, i) in public(w).into_iter().take(400).enumerate() {
        let p = &w.people[i];
        if !lines(p).is_empty() || has(p, Ev::Suspended) || has(p, Ev::Dismissed) {
            println!("{:4} {} {} {:?}", k + 1, p.name, p.player.position, lines(p));
        }
    }
}

/// Where each man went, a log of the pick a draft.
fn went(nights: &[Vec<ArmPick>]) -> impl Fn(usize) -> (f64, f64) + '_ {
    let mut at: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    for p in nights.iter().flatten() {
        at.entry(p.i).or_default().push(p.pick);
    }
    let n = nights.len() as f64;
    move |i| {
        let v = at.get(&i).map_or(&[][..], |v| v);
        let out = n - v.len() as f64;
        ((v.iter().map(|&x| (x as f64).same_ln()).sum::<f64>() + out * UNDRAFTED.same_ln()) / n, out / n)
    }
}

fn cost(w: &mut World, drafts: u32, t: Instant) {
    let seeds: Vec<u32> = (0..drafts).map(|k| 7919 + 104_729 * k).collect();
    // The first set-up moves men to their pro positions, so it goes first.
    draft_replays(w, &seeds[..1]);
    let board = public(w);
    let clean = |w: &World, i: usize| {
        let p = &w.people[i];
        lines(p).is_empty() && !has(p, Ev::Suspended) && !has(p, Ev::Dismissed) && seasons(p) >= 3
    };
    let men: Vec<Vec<usize>> = PARTS
        .iter()
        .map(|&(lo, hi)| (lo..=hi).filter_map(|r| board.get(r - 1).copied()).filter(|&i| clean(w, i)).collect())
        .collect();
    let (slots, base) = draft_replays(w, &seeds);
    let was = went(&base);
    println!("{slots} picks, {drafts} calls of the night an arm; the men clean:");
    for ((lo, hi), m) in PARTS.iter().zip(&men) {
        let (l, u) = mean(m, &was);
        println!(
            "  public's {lo} to {hi}: {} men, about pick {:.0}, undrafted {:.0}%",
            m.len(),
            l.same_exp(),
            100.0 * u
        );
    }
    eprintln!("clean by {:.0} s", t.elapsed().as_secs_f64());
    println!("{:28} {}", "trouble", PARTS.map(|(lo, hi)| format!("{:>22}", format!("{lo}-{hi}"))).join(""));
    for (name, what) in TROUBLES {
        let mut now: Vec<(f64, f64, f64)> = vec![(0.0, 0.0, 0.0); PARTS.len()];
        for g in 0..APART {
            let picked: Vec<(usize, usize)> = men
                .iter()
                .enumerate()
                .flat_map(|(k, m)| m.iter().skip(g).step_by(APART).map(move |&i| (k, i)))
                .collect();
            let kept: Vec<_> = picked.iter().map(|&(_, i)| keep(&w.people[i])).collect();
            for &(_, i) in &picked {
                for &(kind, games, off, ago) in what {
                    assert!(plant_trouble(w, i, kind, games, off, ago), "no season {ago} back");
                }
            }
            let (_, nights) = draft_replays(w, &seeds);
            let at = went(&nights);
            for &(k, i) in &picked {
                let (l, u) = at(i);
                now[k].0 += l - was(i).0;
                now[k].1 += u - was(i).1;
                now[k].2 += 1.0;
            }
            for (&(_, i), x) in picked.iter().zip(kept) {
                back(&mut w.people[i], x);
            }
        }
        let cells: Vec<String> = now
            .iter()
            .zip(&men)
            .map(|(&(l, u, n), m)| {
                let from = mean(m, &was).0;
                let to = from + l / n.max(1.0);
                format!(
                    "{:>22}",
                    format!(
                        "x{:.2} {:.0}>{:.0} +{:.0}%",
                        (l / n.max(1.0)).same_exp(),
                        from.same_exp(),
                        to.same_exp(),
                        100.0 * u / n.max(1.0)
                    )
                )
            })
            .collect();
        println!("{name:28} {}", cells.join(""));
        eprintln!("{name} by {:.0} s", t.elapsed().as_secs_f64());
    }
    println!("(x: how many times his pick; from > to: about where such a man goes; +%: more of them undrafted)");
}

fn mean(m: &[usize], at: &impl Fn(usize) -> (f64, f64)) -> (f64, f64) {
    let n = m.len().max(1) as f64;
    let s = m.iter().map(|&i| at(i)).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    (s.0 / n, s.1 / n)
}

type Kept = (Vec<String>, Vec<afm_engine::player::Events>, Option<afm_engine::world::DraftRead>);

fn keep(p: &Person) -> Kept {
    (p.notes.clone(), p.player.history.iter().map(|h| h.events).collect(), p.cal.draft_read)
}

fn back(p: &mut Person, k: Kept) {
    p.notes = k.0;
    for (h, e) in p.player.history.iter_mut().zip(k.1) {
        h.events = e;
    }
    p.cal.draft_read = k.2;
}
