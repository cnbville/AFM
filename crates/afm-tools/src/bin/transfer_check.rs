//! High school transfers (high school differences lane HS3,
//! `docs/design/high-school-differences.md`): builds a world's schools with
//! four fresh classes and no history (HS1's pool and HS2's choice at 14),
//! then plays one year's family moves (February) and summer transfers
//! (June) and prints the share of boys aged 15 to 17 who changed school,
//! by reason and in Georgia, Texas and Indiana, against the states' counts
//! (Georgia 1.28% of athletes a year, Texas about 1.7%, Indiana about 2.6%).
//! Then where each class's best are after the summer against the ESPN
//! 300 of the class of 2026 (38 schools with two or more holding 90 of
//! 300, at most 6 at one school; the real ones had three summers).
//! A fresh world has no last season, so moves after a coach's change or a
//! suspension, and a backup's soreness, don't show here.
//! Usage: transfer_check [scale] [seed]

use afm_engine::same::Same;
use afm_engine::world::{Person, Stage, World, WorldOptions};
use std::collections::{BTreeSet, HashMap};

const REASONS: [(&str, &str); 7] = [
    ("family move", "his family moved to"),
    ("to play (buried)", "buried on"),
    ("followed his coach", "following his old head coach"),
    ("fresh start", "fresh start"),
    ("rough home", "rough home"),
    ("boarding academy", "left home to board"),
    ("stronger program", "transferred from"),
];

fn reason(n: &str) -> Option<usize> {
    if !n.contains("transferred from") {
        return None;
    }
    REASONS.iter().position(|r| n.contains(r.1))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.25);
    let seed: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(503);
    let mut w = World::empty(WorldOptions { seed, scale, history_years: 0, start_year: 2030, ..Default::default() });
    for age in [17, 16, 15, 14] {
        w.add_class_aged(age);
    }
    let before: Vec<usize> = w.people.iter().map(|p| p.hs).collect();
    let notes: Vec<usize> = w.people.iter().map(|p| p.notes.len()).collect();
    let season = w.year - 1;
    let family = afm_engine::debug::hs_transfer_year(&mut w, season);
    year(&w, &before, &notes, family);
    top(&w, scale, "after one summer");
}

fn year(w: &World, before: &[usize], notes: &[usize], family: usize) {
    let mut by = [0usize; 7];
    let (mut boys, mut moved, mut sits, mut move_ins) = (0usize, 0usize, 0usize, 0usize);
    let mut states: HashMap<&str, (usize, usize)> = HashMap::new();
    for (i, p) in w.people.iter().enumerate().take(before.len()) {
        if p.stage != Stage::HighSchool || !(15..=17).contains(&p.school_age()) {
            continue;
        }
        boys += 1;
        let code = w.states[w.high_schools[before[i]].state].code.as_str();
        let e = states.entry(code).or_default();
        e.0 += 1;
        let new: Vec<&String> = p.notes[notes[i]..].iter().collect();
        let mut any = false;
        let boarded = new.iter().any(|n| n.contains("left home to board"));
        for n in &new {
            if let Some(k) = reason(n).map(|k| if boarded { 5 } else { k }) {
                by[k] += 1;
                any = true;
                sits += n.contains("sit out") as usize;
                move_ins += n.contains("moving into its district") as usize;
            }
        }
        if any || p.hs != before[i] {
            moved += 1;
            e.1 += 1;
        }
    }
    let pct = |x: usize| 100.0 * x as f64 / boys.max(1) as f64;
    println!("One year, {boys} boys aged 15-17 ({} schools):", w.high_schools.len());
    println!("  changed school: {:.2}% (family moves {family})", pct(moved));
    for (k, r) in REASONS.iter().enumerate() {
        println!("    {:<20} {:>6}  {:.2}%", r.0, by[k], pct(by[k]));
    }
    println!("  sat out part of a season: {sits}; families who moved in to play at once: {move_ins}");
    for code in ["GA", "TX", "IN", "CA", "FL", "OH"] {
        if let Some((n, m)) = states.get(code) {
            println!("  {code}: {:.2}% of {n}", 100.0 * *m as f64 / (*n).max(1) as f64);
        }
    }
}

fn top(w: &World, scale: f64, when: &str) {
    let n = ((300.0 * scale).round() as usize).max(10);
    let hs: Vec<&Person> = w.people.iter().filter(|p| p.stage == Stage::HighSchool).collect();
    let classes: BTreeSet<i32> = hs.iter().map(|p| p.class_of).collect();
    let k = classes.len() as f64;
    let (mut two, mut on_two, mut most, mut private, mut moved) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for c in classes {
        let mut best: Vec<&Person> = hs.iter().copied().filter(|p| p.class_of == c).collect();
        best.sort_by(|a, b| {
            afm_engine::debug::original_potential(&b.player).same_cmp(&afm_engine::debug::original_potential(&a.player))
        });
        best.truncate(n);
        let mut at: HashMap<usize, usize> = HashMap::new();
        for p in &best {
            *at.entry(p.hs).or_default() += 1;
        }
        two += at.values().filter(|&&v| v >= 2).count() as f64 / k;
        on_two += at.values().filter(|&&v| v >= 2).sum::<usize>() as f64 / k;
        most += *at.values().max().unwrap_or(&0) as f64 / k;
        private += best.iter().filter(|p| w.high_schools[p.hs].private).count() as f64 / best.len() as f64 / k;
        moved +=
            best.iter().filter(|p| p.notes.iter().any(|x| reason(x).is_some())).count() as f64 / best.len() as f64 / k;
    }
    println!(
        "Top {n} a class {when}: {two:.1} schools with two or more holding {on_two:.1}; most at one {most:.1}; private {private:.3}; transferred {moved:.3}"
    );
}
