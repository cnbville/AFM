//! The men of the test league (`league.rs`): national classes of the class
//! sim, each man seen as he goes into a season at each level, kept on disk.
//!
//! A class takes about 12 seconds on 4 cores and a league needs men from
//! many, so each one is grown once and read back by every tool after. The
//! files sit in the temp folder (`AFM_LEAGUE_STORE` another one; `off` keeps
//! none), in a folder named after the code that grows men (`build.rs`) and
//! after a small class grown on the spot. So a change of how men grow, or a
//! switch for a trial, never reads another engine's men, and a change of how
//! games play reads the same men again.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use afm_engine::career::{CohortOptions, watch_cohort};
use afm_engine::player::{Level, Player, PlayingTime};

/// A man of a class: himself going into a season, his overall and his
/// seasons at the level.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Man {
    pub player: Player,
    pub overall: f64,
    pub seasons: u32,
}

/// The five levels, as the stores and `league.rs`'s charts order them.
pub(crate) const LEVELS: [Level; 5] = [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL];

pub(crate) fn slot(level: Level) -> usize {
    LEVELS.iter().position(|&l| l == level).expect("one of the five levels")
}

/// Boys in a class: a national one, so each college level and the pros get
/// a real class's share.
const BOYS: usize = 250_000;

/// How many classes a level's leagues draw from.
///
/// All leagues draw from the same ones, so with few classes their luck is
/// every league's. A class sends some 330 men to the NFL, a handful of them
/// starting passers or tackles: on two classes the NFL's passes moved by 0.18
/// yards and its sacks by 0.39 a team game (one standard deviation) from one
/// pair of classes to another, twice what two leagues on one pair differ by.
/// Sixteen times the men leave a quarter of that. A college level gets
/// thousands of men from a class, and one class there moved little past luck
/// (0.05 yards a pass and 0.08 sacks at FBS), so a few are enough.
fn classes(level: Level) -> u32 {
    match level {
        Level::NFL => 32,
        _ => 4,
    }
}

/// The classes the leagues of this run draw from. `AFM_LEAGUE_FIRST=<n>`
/// starts at another class and `AFM_LEAGUE_CLASSES=<n>` takes another number
/// of them, so a baseline can play leagues that share no man
/// (`tools/engine-baseline/baseline.py`).
pub(crate) fn bank(level: Level) -> std::ops::Range<u32> {
    let var = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u32>().ok());
    let first = var("AFM_LEAGUE_FIRST").unwrap_or(0);
    first..first + var("AFM_LEAGUE_CLASSES").unwrap_or(classes(level)).max(1)
}

/// One man in this many is kept: a class has a million seasons in high
/// school, where each boy counts in one of his four, and more in the small
/// colleges than a league has a use for.
fn keep(level: Level) -> u32 {
    match level {
        Level::HS => 20,
        Level::SmallCollege => 3,
        _ => 1,
    }
}

/// Class `c`'s men at a level.
pub(crate) fn class_men(level: Level, c: u32, open: bool) -> Vec<Man> {
    let Some(dir) = store(open) else { return grow(c, open).swap_remove(slot(level)) };
    let file = |k: usize| dir.join(format!("{}{c}-{k}.msgpack", if open { "open" } else { "class" }));
    let read = |f: &Path| rmp_serde::from_slice(&std::fs::read(f).ok()?).ok();
    if let Some(men) = read(&file(slot(level))) {
        return men;
    }
    let mut all = grow(c, open);
    for (k, men) in all.iter().enumerate().filter(|&(k, _)| k == slot(level) || c < classes(LEVELS[k])) {
        // Written beside and moved into place: tests grow the same class at
        // the same time.
        let part = dir.join(format!("{}-{c}-{k}.part", std::process::id()));
        let done = rmp_serde::to_vec(men).ok().is_some_and(|b| std::fs::write(&part, b).is_ok());
        if !done || std::fs::rename(&part, file(k)).is_err() {
            let _ = std::fs::remove_file(&part);
        }
    }
    all.swap_remove(slot(level))
}

/// Grows class `c` from 14 to its last season: its men at every level.
fn grow(c: u32, open: bool) -> Vec<Vec<Man>> {
    let class = CohortOptions::new(BOYS, format!("test-league-{c}").as_str());
    watch(if open { class.open() } else { class }, &keep)
}

fn watch(class: CohortOptions, keep: &dyn Fn(Level) -> u32) -> Vec<Vec<Man>> {
    let mut out: Vec<Vec<Man>> = LEVELS.iter().map(|_| Vec::new()).collect();
    watch_cohort(class, &mut |l| {
        // High school varsities dress few freshmen; nobody else sits a
        // whole season out and dresses.
        let plays = match l.level {
            Level::HS => (l.player.id / keep(l.level)) % 4 == l.seasons % 4,
            _ => !matches!(l.role, PlayingTime::Unsigned | PlayingTime::PracticeSquad),
        };
        if plays && l.player.id % keep(l.level) == 0 {
            let overall = l.player.overall();
            out[slot(l.level)].push(Man { player: l.player.clone(), overall, seasons: l.seasons });
        }
    });
    out
}

/// Boys in the class grown to know the engine by: enough for some drafted
/// men and their whole careers, in about a second.
const PRINT_BOYS: usize = 20_000;

/// The folder of this engine's classes, or none (`AFM_LEAGUE_STORE=off`, or
/// a folder that can't be made).
fn store(open: bool) -> Option<&'static PathBuf> {
    static STORES: [OnceLock<Option<PathBuf>>; 2] = [OnceLock::new(), OnceLock::new()];
    let find = || {
        let root = match std::env::var("AFM_LEAGUE_STORE") {
            Ok(v) if v == "off" => return None,
            Ok(v) => PathBuf::from(v),
            Err(_) => std::env::temp_dir().join("afm-test-league"),
        };
        let class = CohortOptions::new(PRINT_BOYS, "test-league-print");
        let small = print(&watch(if open { class.open() } else { class }, &|_| 1));
        let dir = root.join(format!("{}-{small:016x}", env!("AFM_GROWTH_HASH")));
        std::fs::create_dir_all(&dir).ok()?;
        sweep(&root, &dir);
        Some(dir)
    };
    STORES[open as usize].get_or_init(find).as_ref()
}

/// Every number of a class in one.
fn print(men: &[Vec<Man>]) -> u64 {
    let bytes = rmp_serde::to_vec(men).expect("a class packs");
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// Older engines' classes go: all but the three folders written last. Only
/// folders with a store's name: `AFM_LEAGUE_STORE` may name one with other
/// things in it.
fn sweep(root: &Path, now: &Path) {
    let ours = |p: &Path| {
        p.file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.split_once('-'))
            .is_some_and(|(a, b)| [a, b].iter().all(|x| x.len() == 16 && x.bytes().all(|c| c.is_ascii_hexdigit())))
    };
    let mut old: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path() != now && ours(&e.path()))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    old.sort();
    let keep = old.len().saturating_sub(3);
    for (_, p) in old.into_iter().take(keep) {
        let _ = std::fs::remove_dir_all(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_class_read_back_is_the_class_grown() {
        let grown = watch(CohortOptions::new(4_000, "read-back"), &|_| 1);
        assert!(grown.iter().take(4).all(|men| !men.is_empty()));
        let bytes = rmp_serde::to_vec(&grown).unwrap();
        let read: Vec<Vec<Man>> = rmp_serde::from_slice(&bytes).unwrap();
        assert!(read == grown, "a man changed on the way through the store");
        assert_eq!(print(&read), print(&grown));
    }

    #[test]
    fn the_pros_come_from_many_classes() {
        assert!(bank(Level::NFL).len() >= 24);
        assert!(LEVELS.iter().all(|&l| bank(l).len() >= 4));
    }
}
