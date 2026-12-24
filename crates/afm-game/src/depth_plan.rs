//! Plan ahead on the depth chart (Cain, 2026-11-13): your own private chart
//! for each of the next three falls, a reminder of who you have starting
//! when you recruit. Nothing in the game reads it: no player, recruit, talk,
//! promise or AI team ever sees it, and it is not part of the world or the
//! save file. It is one small file beside the save, `name.afmplan`, the way
//! the notebook is `name.afmnotes`. Before a career's first save it sits in
//! `depthplan/unsaved.afmplan` in the game folder and moves beside the save
//! when you save; how it follows the career from there is `papers.rs`. Every
//! change is written at once, so a plan is never lost with the days you
//! didn't save.
//!
//! What it holds: for a fall and a position, the men in the position's order
//! (every spot's starter, then every spot's second man, then every spot's
//! third, as the live depth list reads), with a hole where nobody is
//! planned. A position you haven't touched in that fall has no entry and
//! follows your chart now (`lane_squadboards/plan.rs`). A fall that has come
//! stays in the file: an earlier save of the career still has it ahead.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::papers::Kind;

/// The file beside a save.
const EXT: &str = "afmplan";
const VERSION: u32 = 1;
/// How the file follows the career (`papers.rs`).
pub const KIND: Kind = Kind { ext: EXT, dir: "depthplan", join };

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Plan {
    #[serde(default)]
    pub version: u32,
    /// Fall -> position name -> the position's cells (a player id, or none).
    #[serde(default)]
    pub years: BTreeMap<String, BTreeMap<String, Vec<Option<u32>>>>,
}

impl Plan {
    pub fn get(&self, fall: i32, pos: &str) -> Option<&Vec<Option<u32>>> {
        self.years.get(&fall.to_string())?.get(pos)
    }

    pub fn set(&mut self, fall: i32, pos: &str, cells: Vec<Option<u32>>) {
        self.years.entry(fall.to_string()).or_default().insert(pos.to_string(), cells);
    }

    /// Gives positions back to your chart now in one fall.
    pub fn clear(&mut self, fall: i32, positions: &[&str]) {
        let key = fall.to_string();
        if let Some(y) = self.years.get_mut(&key) {
            for p in positions {
                y.remove(*p);
            }
            if y.is_empty() {
                self.years.remove(&key);
            }
        }
    }

    /// Whether any of these positions is yours in this fall.
    pub fn has_any(&self, fall: i32, positions: &[&str]) -> bool {
        self.years.get(&fall.to_string()).is_some_and(|y| positions.iter().any(|p| y.contains_key(*p)))
    }
}

// --- The file ----------------------------------------------------------------------------------

/// The plan at a path; none there is an empty one. A file that can't be
/// read is put aside as `.broken` (never overwritten) and the plan starts
/// empty.
pub fn read(path: &Path) -> Plan {
    let Ok(bytes) = std::fs::read(path) else { return Plan::default() };
    match serde_json::from_slice::<Plan>(&bytes) {
        Ok(mut p) => {
            p.version = VERSION;
            p
        }
        Err(e) => {
            eprintln!("depth plan: {} could not be read ({e}); kept as .broken", path.display());
            let _ = std::fs::rename(path, path.with_extension(format!("{EXT}.broken")));
            Plan::default()
        }
    }
}

/// Written whole to `name.partial` and renamed over the old file, so a
/// stopped game never leaves half a plan. An empty plan removes the file.
pub fn write(path: &Path, plan: &Plan) -> Result<(), String> {
    if plan.years.is_empty() {
        let _ = std::fs::remove_file(path);
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Could not write your plan: {e}"))?;
    }
    let mut p = plan.clone();
    p.version = VERSION;
    let bytes = serde_json::to_vec_pretty(&p).map_err(|e| e.to_string())?;
    let part = path.with_extension(format!("{EXT}.partial"));
    std::fs::write(&part, bytes).map_err(|e| format!("Could not write your plan: {e}"))?;
    std::fs::rename(&part, path).map_err(|e| format!("Could not write your plan: {e}"))
}

/// The positions planned in `from` that `into` has no plan for join it; one
/// planned in both follows the file written last.
fn join(into: &Path, from: &Path, newer: bool) -> Result<(), String> {
    let mut plan = read(into);
    for (fall, positions) in read(from).years {
        let ours = plan.years.entry(fall).or_default();
        for (pos, cells) in positions {
            if newer || !ours.contains_key(&pos) {
                ours.insert(pos, cells);
            }
        }
    }
    plan.years.retain(|_, y| !y.is_empty());
    write(into, &plan)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    fn temp() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!(
            "afm-depthplan-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn cells_keep_their_holes_and_come_back() {
        let d = temp();
        let p = d.join("a.afmplan");
        assert_eq!(read(&p), Plan::default(), "no file is an empty plan");
        let mut plan = Plan::default();
        plan.set(2028, "QB", vec![Some(7), None, Some(9)]);
        plan.set(2028, "RB", vec![None]);
        plan.set(2029, "QB", vec![Some(1), Some(2), Some(3)]);
        write(&p, &plan).unwrap();
        let back = read(&p);
        assert_eq!(back.get(2028, "QB"), Some(&vec![Some(7), None, Some(9)]));
        assert!(back.has_any(2029, &["QB"]) && !back.has_any(2029, &["RB"]));
        // Giving positions back removes them, and the empty year with them.
        let mut b = back;
        b.clear(2028, &["QB", "RB"]);
        assert!(b.get(2028, "QB").is_none() && !b.years.contains_key("2028"));
        b.clear(2029, &["QB"]);
        write(&p, &b).unwrap();
        assert!(!p.exists(), "an empty plan leaves no file");
    }

    #[test]
    fn a_broken_file_is_kept_and_the_plan_starts_empty() {
        let d = temp();
        let p = d.join("a.afmplan");
        std::fs::write(&p, "not json").unwrap();
        assert!(read(&p).years.is_empty());
        assert!(d.join("a.afmplan.broken").exists() && !p.exists());
    }

    #[test]
    fn a_second_plan_joins_and_the_last_written_wins() {
        let d = temp();
        let (a, b) = (d.join("a.afmplan"), d.join("b.afmplan"));
        let (mut one, mut two) = (Plan::default(), Plan::default());
        one.set(2028, "QB", vec![Some(1)]);
        two.set(2028, "QB", vec![Some(2)]);
        two.set(2029, "RB", vec![Some(3)]);
        write(&b, &two).unwrap();
        for (newer, qb) in [(false, 1), (true, 2)] {
            write(&a, &one).unwrap();
            join(&a, &b, newer).unwrap();
            assert_eq!(read(&a).get(2028, "QB"), Some(&vec![Some(qb)]));
            assert_eq!(read(&a).get(2029, "RB"), Some(&vec![Some(3)]));
        }
        let _ = std::fs::remove_dir_all(d);
    }
}
