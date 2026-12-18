//! Real gaps, not ranks (recruit weights lane RW2, item 2 of
//! `docs/design/recruit-weights.md`, agreed by Cain 2026-12-17).
//!
//! The development part of a school's appeal reads the program's pro
//! pipeline and its head coach. Before this lane each was a rank inside the
//! division (55 to 99 for every FBS school, `staff::update_programs`), so a
//! school with 4 picks a year read well above one with 3, and one with 12
//! read barely above one with 8. Now each is read as a gap against the
//! level's typical program, in the level's own spread:
//!
//! - **The pipeline**: the round-weighted picks of the last four drafts (3 a
//!   first-rounder, 2 a second or third, 1 later; a new head coach's own
//!   picks from his last job count half, `fortunes::pipeline`), with the
//!   trophy hall's lift, as picks a year.
//! - **The head coach**: his standing as his school's level reads his
//!   résumé (`staff::standing_at`), the same input the coaches' grade
//!   ranked.
//!
//! Each is how many of the level's spreads it sits from the level's mean,
//! [`SCALE_SDS`] of them the end of the scale (-1 to 1), so 12 picks a year
//! against a typical 3 is a big gap and 4 against 3 a small one, and past
//! the end the very top schools read alike: a program can't pull further
//! ahead of the other national powers by piling up picks (Cain's guard: big,
//! but never game-breaking; no hoarding). A level where nobody is drafted
//! reads its pipeline as typical for everyone, where the ranks spread its
//! schools by the order they were listed.
//!
//! The read sits on each program (`Program::dev_gap`) and is read again
//! after each season's grades (`update_programs`), the day after each draft
//! and for a program's whole level when its head coach comes or goes. Every
//! size is proposed, not confirmed, until the world measure (lane RW4).

use crate::world::coach::Employer;
use crate::world::data::Division;
use crate::world::program::Program;
use crate::world::{Person, World};

/// The development part's middle: the typical program's read, where the
/// ranks put a program halfway down its division (55 to 99, 0.77).
pub const DEV_MID: f64 = 0.77;
/// How far the end of the scale sits from the middle on the development
/// part's 0-1 scale. The ranks' own half range was 0.22 (0.99 against
/// 0.77); at 0.4 the top of both reads about one spread of a recruit's own
/// feel for a campus above the typical program (Cain: "big"), and on the
/// seed 421 world the class of 2027's five-stars still went to 26 schools
/// and the top 10 classes held 41% of the blue chips, as at 0.22 and as
/// with the ranks (Cain's guard: no hoarding). Proposed, not confirmed.
pub const DEV_SPAN: f64 = 0.4;
/// Standard deviations from the level's mean that read as the end of the
/// scale (as the room he joins reads its men, `room_read::SCALE_SDS`).
/// Proposed, not confirmed.
pub const SCALE_SDS: f64 = 2.0;
/// The pipeline's share of the read; the head coach has the rest.
pub const PIPELINE_SHARE: f64 = 0.5;
/// The fewest programs at a level for its typical program to be read.
const MIN_PROGRAMS: usize = 5;

/// The version of the programs' gap reads (`World::dev_gap_rev`): a file
/// saved before lane RW2 reads 0 and reads every program once when it
/// loads.
pub(crate) const DEV_GAP_REV: u8 = 1;

/// The measure's switch: `AFM_DEV_GAP=off` reads the division ranks, the
/// world before this lane, and a number reads the gaps at that span in
/// place of [`DEV_SPAN`] (for the A/B measure only).
fn span() -> Option<f64> {
    static SPAN: std::sync::LazyLock<Option<f64>> = std::sync::LazyLock::new(|| match std::env::var("AFM_DEV_GAP") {
        Ok(v) if v == "off" => None,
        Ok(v) => Some(v.parse().unwrap_or(DEV_SPAN)),
        Err(_) => Some(DEV_SPAN),
    });
    *SPAN
}

/// Program `j`'s raw reads: (round-weighted picks a year, the head coach's
/// standing as the school's level reads him, if it has one).
fn raw(w: &World, j: usize, drafts: i32) -> (f64, Option<f64>) {
    let p = &w.programs[j];
    let picks = super::fortunes::pipeline(w, j, drafts) * super::capital::rooms::pitch_lift(p) / 4.0;
    let coach = p.head_coach.map(|c| super::staff::standing_at(w, c, Employer::College(j)));
    (picks, coach)
}

fn mean_sd(v: &[f64]) -> (f64, f64) {
    if v.len() < 2 {
        return (v.first().copied().unwrap_or(0.0), 0.0);
    }
    let m = v.iter().sum::<f64>() / v.len() as f64;
    let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() - 1) as f64;
    (m, var.sqrt())
}

/// A value's place against the level, -1 to 1: its spreads from the mean
/// over [`SCALE_SDS`]. A level with no spread reads everyone as typical.
fn gap(v: f64, (mean, sd): (f64, f64)) -> f64 {
    if sd < 1e-6 { 0.0 } else { ((v - mean) / sd / SCALE_SDS).clamp(-1.0, 1.0) }
}

/// Every program at `level` read against the level's typical program, with
/// the drafts through `drafts`.
fn read_level(w: &mut World, level: Division, drafts: i32) {
    let ids: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == level).collect();
    if ids.len() < MIN_PROGRAMS {
        for &j in &ids {
            w.programs[j].dev_gap = [0.0; 2];
        }
        return;
    }
    let raws: Vec<(f64, Option<f64>)> = ids.iter().map(|&j| raw(w, j, drafts)).collect();
    let picks: Vec<f64> = raws.iter().map(|r| r.0).collect();
    let coaches: Vec<f64> = raws.iter().filter_map(|r| r.1).collect();
    let (pn, cn) = (mean_sd(&picks), mean_sd(&coaches));
    for (k, &j) in ids.iter().enumerate() {
        let (p, c) = raws[k];
        // An empty head coach's seat reads as the level's typical man.
        w.programs[j].dev_gap = [gap(p, pn) as f32, c.map_or(0.0, |c| gap(c, cn)) as f32];
    }
}

/// The last draft held: this year's once its last day is past.
fn drafts_through(w: &World) -> i32 {
    if w.today >= w.dates.draft[2].date { w.year } else { w.year - 1 }
}

/// Every program at every level.
pub(crate) fn refresh(w: &mut World) {
    let drafts = drafts_through(w);
    for d in Division::ALL {
        read_level(w, d, drafts);
    }
}

/// After the season's grades (`staff::update_programs`, the season's year
/// as `w.year`): the drafts through that season's own.
pub(crate) fn after_season(w: &mut World) {
    let drafts = w.year;
    for d in Division::ALL {
        read_level(w, d, drafts);
    }
}

/// College program `j`'s head coach came or went: its level read again, so
/// a recruit reads the new man on his résumé the day he is hired.
pub(crate) fn head_changed(w: &mut World, j: usize) {
    if j >= w.programs.len() || w.dev_gap_rev < DEV_GAP_REV {
        return;
    }
    let drafts = drafts_through(w);
    read_level(w, w.programs[j].division, drafts);
}

/// A world from before this lane reads every program once.
pub(crate) fn after_load(w: &mut World) {
    if w.dev_gap_rev < DEV_GAP_REV {
        refresh(w);
        w.dev_gap_rev = DEV_GAP_REV;
    }
}

/// The program's pipeline and head coach as the development part of its
/// appeal reads them, 0 to 1: [`DEV_MID`] for the level's typical program,
/// [`DEV_SPAN`] either way at the end of the scale. With
/// `AFM_DEV_GAP=off`, the division ranks as before.
pub fn base(prog: &Program) -> f64 {
    let Some(span) = span() else {
        let g = |c: crate::world::program::GradeCat| prog.grades[c as usize] / 100.0;
        return (g(crate::world::program::GradeCat::ProPipeline) + g(crate::world::program::GradeCat::CoachPrestige))
            / 2.0;
    };
    let [pipe, coach] = prog.dev_gap.map(f64::from);
    DEV_MID + span * (PIPELINE_SHARE * pipe + (1.0 - PIPELINE_SHARE) * coach)
}

/// The whole development part a recruit or transfer reads at a program:
/// the pipeline and head coach ([`base`]), its record with kids rated like
/// him at his group (`developer::pull`) and the room he joins
/// (`room_read::pull`).
pub fn development(p: &Person, prog: &Program) -> f64 {
    base(prog) + super::developer::pull(p, prog) + super::room_read::pull(p, prog)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pipeline at a level like FBS's: most programs with a few picks a
    /// year, a handful of national powers far above.
    fn fbs_like() -> (f64, f64) {
        let mut v = vec![0.5, 1.0, 1.5, 2.0, 2.0, 2.5, 3.0, 3.0, 3.0, 3.5, 4.0, 4.0, 5.0, 6.0, 8.0, 12.0, 15.0, 20.0];
        v.extend([2.0; 20]);
        mean_sd(&v)
    }

    #[test]
    fn a_big_gap_reads_big_and_a_small_one_small() {
        let n = fbs_like();
        // 12 picks a year against 3 is most of the scale; 4 against 3 a
        // sliver of it.
        let big = gap(12.0, n) - gap(3.0, n);
        let small = gap(4.0, n) - gap(3.0, n);
        assert!(big > 0.6, "{big}");
        assert!(small < 0.15 && small > 0.0, "{small}");
        assert!(big > 6.0 * small);
    }

    #[test]
    fn the_very_top_reads_alike() {
        let n = fbs_like();
        // Past the end of the scale more picks add nothing: no hoarding.
        assert_eq!(gap(20.0, n), 1.0);
        assert_eq!(gap(40.0, n), 1.0);
        assert!(gap(0.0, n) > -1.0);
    }

    #[test]
    fn a_level_nobody_drafts_from_reads_typical() {
        let n = mean_sd(&[0.0; 30]);
        assert_eq!(gap(0.0, n), 0.0);
    }
}
